# Записи 861001–862000

[По модулям](README.md) · [Предыдущий том](symbols-0861.md) · [Следующий том](symbols-0863.md)

<a id="sym-861001"></a>

## FCEClonerAttachmentGroupBehavior::OnActivation::__anon41d24d1f0402

Plugins/VirtualProduction/ClonerEffector/Source/ClonerEffector/Private/Cloner/Attachments/CEClonerAttachmentTreeBehavior.cpp, строка 52 · function

```
FCEClonerAttachmentGroupBehavior::OnActivation::__anon41d24d1f0402(UMaterialInterface* InMaterial)
```

Лямбда AST · строки 52–54

```
51 Захват лямбды — [this, &InTree]
53 Вызывает OnCheckMaterialChanged(InTree, InMaterial)
```

<a id="sym-861002"></a>

## FCEClonerAttachmentGroupBehavior::OnActivation::__anon41d24d1f0502

Plugins/VirtualProduction/ClonerEffector/Source/ClonerEffector/Private/Cloner/Attachments/CEClonerAttachmentTreeBehavior.cpp, строка 62 · function

```
FCEClonerAttachmentGroupBehavior::OnActivation::__anon41d24d1f0502(AActor* InActor)
```

Лямбда AST · строки 62–64

```
61 Захват лямбды — [this, &InTree]
63 Вызывает OnLevelHierarchyChanged(InTree, InActor)
```

<a id="sym-861003"></a>

## FCEClonerAttachmentGroupBehavior::OnActivation::__anon41d24d1f0602

Plugins/VirtualProduction/ClonerEffector/Source/ClonerEffector/Private/Cloner/Attachments/CEClonerAttachmentTreeBehavior.cpp, строка 71 · function

```
FCEClonerAttachmentGroupBehavior::OnActivation::__anon41d24d1f0602(AActor* InActor, const AActor* InParent)
```

Лямбда AST · строки 71–73

```
70 Захват лямбды — [this, &InTree]
72 Вызывает OnLevelHierarchyChanged(InTree, InActor)
```

<a id="sym-861004"></a>

## FCEClonerAttachmentGroupBehavior::OnActivation::__anon41d24d1f0702

Plugins/VirtualProduction/ClonerEffector/Source/ClonerEffector/Private/Cloner/Attachments/CEClonerAttachmentTreeBehavior.cpp, строка 76 · function

```
FCEClonerAttachmentGroupBehavior::OnActivation::__anon41d24d1f0702(AActor* InActor, const AActor* InParent)
```

Лямбда AST · строки 76–78

```
75 Захват лямбды — [this, &InTree]
77 Вызывает OnLevelHierarchyChanged(InTree, InActor)
```

<a id="sym-861005"></a>

## FCEClonerAttachmentGroupBehavior::OnDeactivation

Plugins/VirtualProduction/ClonerEffector/Source/ClonerEffector/Private/Cloner/Attachments/CEClonerAttachmentTreeBehavior.cpp, строка 83 · function

```
void FCEClonerAttachmentGroupBehavior::OnDeactivation(FCEClonerAttachmentTree & InTree)
```

AST · строки 83–117

```
85 Объявляет — const AActor* AttachmentRoot = InTree.GetAttachmentRoot();
87 Если (AttachmentRoot)
89   Если (const UWorld* World = AttachmentRoot->GetWorld())
91     Вызывает World->RemoveOnActorDestroyedHandler(WorldActorDestroyedDelegate)
95 Вызывает USceneComponent::MarkRenderStateDirtyEvent.RemoveAll(this)
97 Ветка препроцессора — #if WITH_EDITOR
98   Вызывает FCoreUObjectDelegates::OnObjectPropertyChanged.RemoveAll(this)
100   Вызывает UMaterial::OnMaterialCompilationFinished().RemoveAll(this)
102   Объявляет — UCEClonerSubsystem* ClonerSubsystem = UCEClonerSubsystem::Get();
103   Если (!!AttachmentRoot && !!ClonerSubsystem)
105     Если (const TSharedPtr<ICEClonerSceneTreeCustomResolver> CustomSceneTreeResolver = ClonerSubsystem->FindCustomLevelSceneTreeResolver(AttachmentRoot->GetLevel()))
107       Вызывает CustomSceneTreeResolver->OnActorHierarchyChanged().RemoveAll(this)
111   Если (GEngine)
113     Вызывает GEngine->OnLevelActorAttached().RemoveAll(this)
114     Вызывает GEngine->OnLevelActorDetached().RemoveAll(this)
```

<a id="sym-861006"></a>

## FCEClonerAttachmentGroupBehavior::GetOrderedChildrenActors

Plugins/VirtualProduction/ClonerEffector/Source/ClonerEffector/Private/Cloner/Attachments/CEClonerAttachmentTreeBehavior.cpp, строка 119 · function

```
void FCEClonerAttachmentGroupBehavior::GetOrderedChildrenActors(FCEClonerAttachmentTree & InTree,AActor * InActor,TArray<AActor * > & OutChildren) const
```

AST · строки 119–138

```
121 Объявляет — UCEClonerSubsystem* ClonerSubsystem = UCEClonerSubsystem::Get();
122 Если (!ClonerSubsystem)
124   Завершает вызов без значения
127 Объявляет — const TSharedPtr<ICEClonerSceneTreeCustomResolver> CustomSceneTreeResolver = ClonerSubsystem->FindCustomLevelSceneTreeResolver(InActor->GetLevel());
129 Если (!CustomSceneTreeResolver.IsValid() || !CustomSceneTreeResolver->GetDirectChildrenActor(InActor, OutChildren))
131   Вызывает InActor->GetAttachedActors(OutChildren, /** Reset */true, /** IncludeChildren */false)
134 Вызывает OutChildren.RemoveAll([](const AActor* InActor) { return !IsValid(InActor); })
```

<a id="sym-861007"></a>

## FCEClonerAttachmentGroupBehavior::GetOrderedChildrenActors::__anon41d24d1f0802

Plugins/VirtualProduction/ClonerEffector/Source/ClonerEffector/Private/Cloner/Attachments/CEClonerAttachmentTreeBehavior.cpp, строка 135 · function

```
FCEClonerAttachmentGroupBehavior::GetOrderedChildrenActors::__anon41d24d1f0802(const AActor* InActor)
```

Лямбда AST · строки 135–137

```
134 Захват лямбды — []
136 Возвращает !IsValid(InActor)
```

<a id="sym-861008"></a>

## FCEClonerAttachmentGroupBehavior::InvalidateMesh

Plugins/VirtualProduction/ClonerEffector/Source/ClonerEffector/Private/Cloner/Attachments/CEClonerAttachmentTreeBehavior.cpp, строка 140 · function

```
void FCEClonerAttachmentGroupBehavior::InvalidateMesh(FCEClonerAttachmentTree & InTree,AActor * InActor)
```

AST · строки 140–164

```
142 Ветка препроцессора — #if WITH_EDITOR
143   Если (!InActor)
145     Завершает вызов без значения
148   Если (const FCEClonerAttachmentItem* FoundItem = InTree.ItemAttachmentMap.Find(InActor))
150     Если (FoundItem->bRootItem || !FoundItem->ParentActor.IsValid())
152       Если (FCEClonerAttachmentRootItem* RootItem = InTree.RootItemAttachments.FindByKey(InActor))
154         Вызывает RootItem->Reset()
155         Записывает в InTree.bItemAttachmentsDirty значение true
158     Иначе
160       Вызывает InvalidateMesh(InTree, FoundItem->ParentActor.Get())
```

<a id="sym-861009"></a>

## FCEClonerAttachmentGroupBehavior::OnItemAttached

Plugins/VirtualProduction/ClonerEffector/Source/ClonerEffector/Private/Cloner/Attachments/CEClonerAttachmentTreeBehavior.cpp, строка 166 · function

```
void FCEClonerAttachmentGroupBehavior::OnItemAttached(FCEClonerAttachmentTree & InTree,FCEClonerAttachmentItem & InItem)
```

AST · строки 166–213

```
168 Если (AActor* Actor = InItem.ItemActor.Get())
170   Вызывает BindActorDelegates(InTree, Actor)
172   Ветка препроцессора — #if WITH_EDITOR
174     Если (InItem.bRootItem)
176       Объявляет — const TOptional<FVector> BakedMeshSize = InTree.GetRootCachedMeshSize(Actor);
179       Если (!BakedMeshSize.IsSet())
181         Записывает в InItem.MeshStatus значение ECEClonerAttachmentStatus::Outdated
182         Вызывает InvalidateMesh(InTree, Actor)
183         Вызывает InTree.DirtyItemAttachments.Add(Actor)
184         Вызывает InTree.MarkAttachmentOutdated()
185         Завершает вызов без значения
189       Вызывает FTSTicker::GetCoreTicker().AddTicker(FTickerDelegate::CreateSPLambda(this, [this, &InTree, BakedMeshSize, Actor](float)->bool { if (IsValid(Actor)) { const FVector AttachmentSize = InTree.GetAttachmentBounds(Actor, /** IncludeChildren */true).GetSize(); if (!BakedMeshSize->Equals(AttachmentSize, 1.f)) { const AActor* ClonerActor = InTree.GetAttachmentRoot(); UE::ClonerEffector::Utilities::ShowWarning(FText::Format( LOCTEXT("AttachmentCachedBoundsMismatch", "Cloner {0} : {1} cached size vs actor size mismatch, see logs"), FText::FromString(ClonerActor->GetActorNameOrLabel()), FText::FromString(Actor->GetActorNameOrLabel()))); UE_LOGF(LogCECloner, Warning, "%ls : %ls bounds mismatch, cached size (%ls) vs actor size (%ls), verify attached actor", *ClonerActor->GetActorNameOrLabel(), *Actor->GetActorNameOrLabel(), *BakedMeshSize->ToString(), *AttachmentSize.ToString()); } } return false; }))
```

<a id="sym-861010"></a>

## FCEClonerAttachmentGroupBehavior::OnItemAttached::__anon41d24d1f0902

Plugins/VirtualProduction/ClonerEffector/Source/ClonerEffector/Private/Cloner/Attachments/CEClonerAttachmentTreeBehavior.cpp, строка 190 · function

```
bool FCEClonerAttachmentGroupBehavior::OnItemAttached::__anon41d24d1f0902(float)
```

Лямбда AST · строки 190–209

```
189 Захват лямбды — [this, &InTree, BakedMeshSize, Actor]
191 Если (IsValid(Actor))
193   Объявляет — const FVector AttachmentSize = InTree.GetAttachmentBounds(Actor, /** IncludeChildren */true).GetSize();
195   Если (!BakedMeshSize->Equals(AttachmentSize, 1.f))
197     Объявляет — const AActor* ClonerActor = InTree.GetAttachmentRoot();
199     Вызывает UE::ClonerEffector::Utilities::ShowWarning(FText::Format( LOCTEXT("AttachmentCachedBoundsMismatch", "Cloner {0} : {1} cached size vs actor size mismatch, see logs"), FText::FromString(ClonerActor->GetActorNameOrLabel()), FText::FromString(Actor->GetActorNameOrLabel())))
204     Вызывает UE_LOGF(LogCECloner, Warning, "%ls : %ls bounds mismatch, cached size (%ls) vs actor size (%ls), verify attached actor", *ClonerActor->GetActorNameOrLabel(), *Actor->GetActorNameOrLabel(), *BakedMeshSize->ToString(), *AttachmentSize.ToString())
208 Возвращает false
```

<a id="sym-861011"></a>

## FCEClonerAttachmentGroupBehavior::OnItemDetached

Plugins/VirtualProduction/ClonerEffector/Source/ClonerEffector/Private/Cloner/Attachments/CEClonerAttachmentTreeBehavior.cpp, строка 215 · function

```
void FCEClonerAttachmentGroupBehavior::OnItemDetached(FCEClonerAttachmentTree & InTree,FCEClonerAttachmentItem & InItem)
```

AST · строки 215–221

```
217 Если (AActor* Actor = InItem.ItemActor.Get())
219   Вызывает UnbindActorDelegates(InTree, Actor)
```

<a id="sym-861012"></a>

## FCEClonerAttachmentGroupBehavior::UpdateMesh

Plugins/VirtualProduction/ClonerEffector/Source/ClonerEffector/Private/Cloner/Attachments/CEClonerAttachmentTreeBehavior.cpp, строка 223 · function

```
void FCEClonerAttachmentGroupBehavior::UpdateMesh(FCEClonerAttachmentTree & InTree,AActor * InActor)
```

Передаёт управление RefreshBakedMeshRootMaterials с аргументами InTree, InActor. Сам вызов записан как отдельная инструкция.

AST · строки 223–226

```
225 Вызывает RefreshBakedMeshRootMaterials(InTree, InActor)
```

<a id="sym-861013"></a>

## FCEClonerAttachmentFlatBehavior::GetOrderedChildrenActors

Plugins/VirtualProduction/ClonerEffector/Source/ClonerEffector/Private/Cloner/Attachments/CEClonerAttachmentTreeBehavior.cpp, строка 228 · function

```
void FCEClonerAttachmentFlatBehavior::GetOrderedChildrenActors(FCEClonerAttachmentTree & InTree,AActor * InActor,TArray<AActor * > & OutChildren) const
```

AST · строки 228–285

```
230 Если (InActor != InTree.GetAttachmentRoot())
232   Завершает вызов без значения
235 Объявляет — UCEClonerSubsystem* ClonerSubsystem = UCEClonerSubsystem::Get();
236 Если (!ClonerSubsystem)
238   Завершает вызов без значения
241 Объявляет — const TSharedPtr<ICEClonerSceneTreeCustomResolver> CustomSceneTreeResolver = ClonerSubsystem->FindCustomLevelSceneTreeResolver(InActor->GetLevel());
243 Если (CustomSceneTreeResolver.IsValid())
245   Объявляет — TFunction<void(AActor*)> AddOrderedChildrenActorsRecursively = [&AddOrderedChildrenActorsRecursively, &CustomSceneTreeResolver, &OutChildren](AActor* InActor) { TArray<AActor*> Children; CustomSceneTreeResolver->GetDirectChildrenActor(InActor, Children); for (AActor* ChildActor : Children) { if (!ChildActor) { continue; } TArray<UPrimitiveComponent*> PrimitiveComponents; ChildActor->GetComponents(PrimitiveComponents, /** IncludeChildrenActors */false); for (UPrimitiveComponent* PrimitiveComponent : PrimitiveComponents) { // Skip invalid component or ones without any geometry if (!!PrimitiveComponent && FCEMeshBuilder::HasAnyGeometry(PrimitiveComponent)) { OutChildren.Add(ChildActor); break; } } AddOrderedChildrenActorsRecursively(ChildActor); } };
274   Вызывает AddOrderedChildrenActorsRecursively(InActor)
276 Иначе
278   Вызывает InActor->GetAttachedActors(OutChildren, /** Reset */true, /** IncludeChildren */true)
281 Вызывает OutChildren.RemoveAll([](const AActor* InActor) { return !IsValid(InActor); })
```

<a id="sym-861014"></a>

## FCEClonerAttachmentFlatBehavior::GetOrderedChildrenActors::__anon41d24d1f0a02

Plugins/VirtualProduction/ClonerEffector/Source/ClonerEffector/Private/Cloner/Attachments/CEClonerAttachmentTreeBehavior.cpp, строка 246 · function

```
FCEClonerAttachmentFlatBehavior::GetOrderedChildrenActors::__anon41d24d1f0a02(AActor* InActor)
```

Лямбда AST · строки 246–272

```
245 Захват лямбды — [&AddOrderedChildrenActorsRecursively, &CustomSceneTreeResolver, &OutChildren]
247 Объявляет — TArray<AActor*> Children;
248 Вызывает CustomSceneTreeResolver->GetDirectChildrenActor(InActor, Children)
250 Перебор — for (AActor* ChildActor : Children)
252   Если (!ChildActor)
254     Переходит к следующей итерации — continue;
257   Объявляет — TArray<UPrimitiveComponent*> PrimitiveComponents;
258   Вызывает ChildActor->GetComponents(PrimitiveComponents, /** IncludeChildrenActors */false)
260   Перебор — for (UPrimitiveComponent* PrimitiveComponent : PrimitiveComponents)
263     Если (!!PrimitiveComponent && FCEMeshBuilder::HasAnyGeometry(PrimitiveComponent))
265       Вызывает OutChildren.Add(ChildActor)
266       Выходит из ближайшего цикла или switch — break;
270   Вызывает AddOrderedChildrenActorsRecursively(ChildActor)
```

<a id="sym-861015"></a>

## FCEClonerAttachmentFlatBehavior::GetOrderedChildrenActors::__anon41d24d1f0b02

Plugins/VirtualProduction/ClonerEffector/Source/ClonerEffector/Private/Cloner/Attachments/CEClonerAttachmentTreeBehavior.cpp, строка 282 · function

```
FCEClonerAttachmentFlatBehavior::GetOrderedChildrenActors::__anon41d24d1f0b02(const AActor* InActor)
```

Лямбда AST · строки 282–284

```
281 Захват лямбды — []
283 Возвращает !IsValid(InActor)
```

<a id="sym-861016"></a>

## FCEClonerAttachmentGroupBehavior::BindActorDelegates

Plugins/VirtualProduction/ClonerEffector/Source/ClonerEffector/Private/Cloner/Attachments/CEClonerAttachmentTreeBehavior.cpp, строка 287 · function

```
void FCEClonerAttachmentGroupBehavior::BindActorDelegates(FCEClonerAttachmentTree & InTree,AActor * InActor)
```

AST · строки 287–338

```
289 Если (!IsValid(InActor))
291   Завершает вызов без значения
294 Ветка препроцессора — #if WITH_EDITOR
296   Объявляет — TArray<UStaticMeshComponent*> StaticMeshComponents;
297   Вызывает InActor->GetComponents(StaticMeshComponents, false)
298   Перебор — for (UStaticMeshComponent* StaticMeshComponent : StaticMeshComponents)
300     Если (!StaticMeshComponent->OnStaticMeshChanged().IsBoundToObject(this))
302       Вызывает StaticMeshComponent->OnStaticMeshChanged().AddSPLambda(this, [this, &InTree, InActor](UStaticMeshComponent*) { OnMeshChanged(InTree, InActor); })
310   Объявляет — TArray<UDynamicMeshComponent*> DynamicMeshComponents;
311   Вызывает InActor->GetComponents(DynamicMeshComponents, false)
312   Перебор — for (UDynamicMeshComponent* DynamicMeshComponent : DynamicMeshComponents)
314     Если (!DynamicMeshComponent->OnMeshChanged.IsBoundToObject(this))
316       Вызывает DynamicMeshComponent->OnMeshChanged.AddSPLambda(this, [this, &InTree, InActor]() { OnMeshChanged(InTree, InActor); })
325 Объявляет — TArray<USceneComponent*> SceneComponents;
326 Объявляет — constexpr bool bIncludeChildren = false;
327 Вызывает InActor->GetComponents(SceneComponents, bIncludeChildren)
328 Перебор — for (USceneComponent* SceneComponent : SceneComponents)
330   Если (!SceneComponent->TransformUpdated.IsBoundToObject(this))
332     Вызывает SceneComponent->TransformUpdated.AddSPLambda(this, [this, &InTree](USceneComponent* InComponent, EUpdateTransformFlags InFlags, ETeleportType InTeleport) { OnComponentTransformed(InTree, InComponent, InFlags, InTeleport); })
```

<a id="sym-861017"></a>

## FCEClonerAttachmentGroupBehavior::BindActorDelegates::__anon41d24d1f0c02

Plugins/VirtualProduction/ClonerEffector/Source/ClonerEffector/Private/Cloner/Attachments/CEClonerAttachmentTreeBehavior.cpp, строка 303 · function

```
FCEClonerAttachmentGroupBehavior::BindActorDelegates::__anon41d24d1f0c02(UStaticMeshComponent*)
```

Лямбда AST · строки 303–305

```
302 Захват лямбды — [this, &InTree, InActor]
304 Вызывает OnMeshChanged(InTree, InActor)
```

<a id="sym-861018"></a>

## FCEClonerAttachmentGroupBehavior::BindActorDelegates::__anon41d24d1f0d02

Plugins/VirtualProduction/ClonerEffector/Source/ClonerEffector/Private/Cloner/Attachments/CEClonerAttachmentTreeBehavior.cpp, строка 317 · function

```
FCEClonerAttachmentGroupBehavior::BindActorDelegates::__anon41d24d1f0d02()
```

Лямбда AST · строки 317–319

```
316 Захват лямбды — [this, &InTree, InActor]
318 Вызывает OnMeshChanged(InTree, InActor)
```

<a id="sym-861019"></a>

## FCEClonerAttachmentGroupBehavior::BindActorDelegates::__anon41d24d1f0e02

Plugins/VirtualProduction/ClonerEffector/Source/ClonerEffector/Private/Cloner/Attachments/CEClonerAttachmentTreeBehavior.cpp, строка 333 · function

```
FCEClonerAttachmentGroupBehavior::BindActorDelegates::__anon41d24d1f0e02(USceneComponent* InComponent, EUpdateTransformFlags InFlags, ETeleportType InTeleport)
```

Лямбда AST · строки 333–335

```
332 Захват лямбды — [this, &InTree]
334 Вызывает OnComponentTransformed(InTree, InComponent, InFlags, InTeleport)
```

<a id="sym-861020"></a>

## FCEClonerAttachmentGroupBehavior::UnbindActorDelegates

Plugins/VirtualProduction/ClonerEffector/Source/ClonerEffector/Private/Cloner/Attachments/CEClonerAttachmentTreeBehavior.cpp, строка 340 · function

```
void FCEClonerAttachmentGroupBehavior::UnbindActorDelegates(FCEClonerAttachmentTree & InTree,AActor * InActor)
```

AST · строки 340–370

```
342 Если (!InActor)
344   Завершает вызов без значения
347 Ветка препроцессора — #if WITH_EDITOR
348   Объявляет — TArray<UStaticMeshComponent*> StaticMeshComponents;
349   Вызывает InActor->GetComponents(StaticMeshComponents, false)
350   Перебор — for (UStaticMeshComponent* StaticMeshComponent : StaticMeshComponents)
352     Вызывает StaticMeshComponent->OnStaticMeshChanged().RemoveAll(this)
355   Объявляет — TArray<UDynamicMeshComponent*> DynamicMeshComponents;
356   Вызывает InActor->GetComponents(DynamicMeshComponents, false)
357   Перебор — for (UDynamicMeshComponent* DynamicMeshComponent : DynamicMeshComponents)
359     Вызывает DynamicMeshComponent->OnMeshChanged.RemoveAll(this)
363 Объявляет — TArray<USceneComponent*> SceneComponents;
364 Объявляет — constexpr bool bIncludeChildren = false;
365 Вызывает InActor->GetComponents(SceneComponents, bIncludeChildren)
366 Перебор — for (USceneComponent* SceneComponent : SceneComponents)
368   Вызывает SceneComponent->TransformUpdated.RemoveAll(this)
```

<a id="sym-861021"></a>

## FCEClonerAttachmentGroupBehavior::OnComponentTransformed

Plugins/VirtualProduction/ClonerEffector/Source/ClonerEffector/Private/Cloner/Attachments/CEClonerAttachmentTreeBehavior.cpp, строка 372 · function

```
void FCEClonerAttachmentGroupBehavior::OnComponentTransformed(FCEClonerAttachmentTree & InTree,USceneComponent * InComponent,EUpdateTransformFlags InFlags,ETeleportType InTeleport)
```

AST · строки 372–434

```
374 Если (!InComponent || !InComponent->GetOwner() || InFlags == EUpdateTransformFlags::PropagateFromParent)
376   Завершает вызов без значения
379 Объявляет — AActor* Owner = InComponent->GetOwner();
381 Объявляет — FCEClonerAttachmentItem* Item = InTree.ItemAttachmentMap.Find(Owner);
383 Если (!Item || !Item->bSetupDone)
385   Завершает вызов без значения
388 Объявляет — const AActor* RootActor = InTree.FindRootActor(Owner);
390 Если (!RootActor)
392   Завершает вызов без значения
396 Если (RootActor == Owner && RootActor->GetRootComponent() == InComponent)
398   Записывает в InTree.bItemAttachmentsDirty значение true
399   Завершает вызов без значения
402 Объявляет — bool bComponentSupported = FCEMeshBuilder::IsComponentSupported(InComponent);
404 Если (!bComponentSupported)
406   Перебор — for (const TObjectPtr<USceneComponent>& ChildComponent : InComponent->GetAttachChildren())
408     Если (FCEMeshBuilder::IsComponentSupported(ChildComponent))
410       Записывает в bComponentSupported значение true
411       Выходит из ближайшего цикла или switch — break;
416 Если (!bComponentSupported)
418   Завершает вызов без значения
421 Объявляет — const AActor* ClonerActor = InTree.GetAttachmentRoot();
423 Если (!ClonerActor)
425   Завершает вызов без значения
428 Вызывает UE_LOGF(LogCECloner, Verbose, "%ls : Transform state changed for %ls", *ClonerActor->GetActorNameOrLabel(), *Owner->GetActorNameOrLabel())
430 Записывает в Item->MeshStatus значение ECEClonerAttachmentStatus::Outdated
431 Вызывает InvalidateMesh(InTree, Owner)
432 Вызывает InTree.DirtyItemAttachments.Add(Item->ItemActor)
433 Вызывает InTree.MarkAttachmentOutdated()
```

<a id="sym-861022"></a>

## FCEClonerAttachmentGroupBehavior::OnWorldActorDestroyed

Plugins/VirtualProduction/ClonerEffector/Source/ClonerEffector/Private/Cloner/Attachments/CEClonerAttachmentTreeBehavior.cpp, строка 436 · function

```
void FCEClonerAttachmentGroupBehavior::OnWorldActorDestroyed(FCEClonerAttachmentTree & InTree,AActor * InActor)
```

AST · строки 436–442

```
438 Если (InActor && InTree.ItemAttachmentMap.Contains(InActor))
440   Вызывает InTree.DetachItem(InActor)
```

<a id="sym-861023"></a>

## FCEClonerAttachmentGroupBehavior::OnMeshChanged

Plugins/VirtualProduction/ClonerEffector/Source/ClonerEffector/Private/Cloner/Attachments/CEClonerAttachmentTreeBehavior.cpp, строка 445 · function

```
void FCEClonerAttachmentGroupBehavior::OnMeshChanged(FCEClonerAttachmentTree & InTree,AActor * InActor)
```

AST · строки 445–472

```
447 Если (!InActor)
449   Завершает вызов без значения
452 Объявляет — const AActor* ClonerActor = InTree.GetAttachmentRoot();
454 Если (!ClonerActor)
456   Завершает вызов без значения
459 Объявляет — FCEClonerAttachmentItem* Item = InTree.ItemAttachmentMap.Find(InActor);
461 Если (!Item || !Item->bSetupDone || Item->MeshStatus == ECEClonerAttachmentStatus::Outdated)
463   Завершает вызов без значения
466 Вызывает UE_LOGF(LogCECloner, Verbose, "%ls : Detected mesh change for %ls", *ClonerActor->GetActorNameOrLabel(), *InActor->GetActorNameOrLabel())
468 Записывает в Item->MeshStatus значение ECEClonerAttachmentStatus::Outdated
469 Вызывает InvalidateMesh(InTree, InActor)
470 Вызывает InTree.DirtyItemAttachments.Add(Item->ItemActor)
471 Вызывает InTree.MarkAttachmentOutdated()
```

<a id="sym-861024"></a>

## FCEClonerAttachmentGroupBehavior::OnRenderStateDirty

Plugins/VirtualProduction/ClonerEffector/Source/ClonerEffector/Private/Cloner/Attachments/CEClonerAttachmentTreeBehavior.cpp, строка 474 · function

```
void FCEClonerAttachmentGroupBehavior::OnRenderStateDirty(FCEClonerAttachmentTree & InTree,UActorComponent & InComponent)
```

AST · строки 474–506

```
476 Объявляет — AActor* Owner = InComponent.GetOwner();
477 Объявляет — const AActor* ClonerActor = InTree.GetAttachmentRoot();
479 Если (!Owner || !ClonerActor || Owner->GetLevel() != ClonerActor->GetLevel())
481   Завершает вызов без значения
485 Если (!FCEMeshBuilder::IsComponentSupported(&InComponent))
487   Завершает вызов без значения
490 Объявляет — FCEClonerAttachmentItem* Item = InTree.ItemAttachmentMap.Find(Owner);
492 Если (!Item || !Item->bSetupDone || !Item->CheckBoundsChanged(/** CheckAndUpdate */false))
494   Завершает вызов без значения
497 Вызывает UE_LOGF(LogCECloner, Verbose, "%ls : Render state changed for %ls", *ClonerActor->GetActorNameOrLabel(), *Owner->GetActorNameOrLabel())
500 Вызывает BindActorDelegates(InTree, Owner)
502 Записывает в Item->MeshStatus значение ECEClonerAttachmentStatus::Outdated
503 Вызывает InvalidateMesh(InTree, Owner)
504 Вызывает InTree.DirtyItemAttachments.Add(Item->ItemActor)
505 Вызывает InTree.MarkAttachmentOutdated()
```

<a id="sym-861025"></a>

## FCEClonerAttachmentGroupBehavior::OnLevelHierarchyChanged

Plugins/VirtualProduction/ClonerEffector/Source/ClonerEffector/Private/Cloner/Attachments/CEClonerAttachmentTreeBehavior.cpp, строка 508 · function

```
void FCEClonerAttachmentGroupBehavior::OnLevelHierarchyChanged(FCEClonerAttachmentTree & InTree,AActor * InActor)
```

AST · строки 508–519

```
510 Если (IsValid(InActor))
512   Объявляет — const AActor* AttachmentRoot = InTree.GetAttachmentRoot();
514   Если (InTree.ItemAttachmentMap.Contains(InActor) || InActor->IsAttachedTo(AttachmentRoot))
516     Вызывает InTree.MarkAttachmentOutdated()
```

<a id="sym-861026"></a>

## FCEClonerAttachmentGroupBehavior::OnCheckMaterialChanged

Plugins/VirtualProduction/ClonerEffector/Source/ClonerEffector/Private/Cloner/Attachments/CEClonerAttachmentTreeBehavior.cpp, строка 522 · function

```
void FCEClonerAttachmentGroupBehavior::OnCheckMaterialChanged(FCEClonerAttachmentTree & InTree,UObject * InObject)
```

AST · строки 522–575

```
524 Если (!IsValid(InObject))
526   Завершает вызов без значения
529 Объявляет — const AActor* ClonerActor = InTree.GetAttachmentRoot();
531 Если (!ClonerActor)
533   Завершает вызов без значения
536 Объявляет — AActor* ActorChanged = Cast<AActor>(InObject);
537 Записывает в ActorChanged значение ActorChanged ? ActorChanged : InObject->GetTypedOuter<AActor>()
539 Если (!ActorChanged)
541   Завершает вызов без значения
544 Объявляет — FCEClonerAttachmentItem* AttachmentItem = InTree.ItemAttachmentMap.Find(ActorChanged);
546 Если (!AttachmentItem || !AttachmentItem->bSetupDone)
548   Завершает вызов без значения
551 Объявляет — TArray<TWeakObjectPtr<UMaterialInterface>> UnsupportedMaterials;
552 Если (AttachmentItem->CheckMaterialsChanged(/** Update */true, &UnsupportedMaterials))
555   Если (!UnsupportedMaterials.IsEmpty())
557     Если (UCEClonerSubsystem* ClonerSubsystem = UCEClonerSubsystem::Get())
559       Вызывает ClonerSubsystem->FireMaterialWarning(ClonerActor, ActorChanged, UnsupportedMaterials)
563   Вызывает UE_LOGF(LogCECloner, Verbose, "%ls : Detected material change for %ls", *ClonerActor->GetActorNameOrLabel(), *ActorChanged->GetActorNameOrLabel())
565   Если (AttachmentItem->MeshStatus == ECEClonerAttachmentStatus::Outdated)
567     Вызывает InvalidateMesh(InTree, ActorChanged)
568     Вызывает InTree.MarkAttachmentOutdated()
570   Иначе
572     Вызывает RefreshBakedMeshRootMaterials(InTree, ActorChanged)
```

<a id="sym-861027"></a>

## FCEClonerAttachmentGroupBehavior::RefreshBakedMeshRootMaterials

Plugins/VirtualProduction/ClonerEffector/Source/ClonerEffector/Private/Cloner/Attachments/CEClonerAttachmentTreeBehavior.cpp, строка 577 · function

```
void FCEClonerAttachmentGroupBehavior::RefreshBakedMeshRootMaterials(FCEClonerAttachmentTree & InTree,AActor * InActor)
```

AST · строки 577–621

```
579 Объявляет — FCEClonerAttachmentRootItem* RootItem = InTree.FindRootItem(InActor);
580 Если (!RootItem || !RootItem->MergedBakedMesh)
582   Завершает вызов без значения
585 Объявляет — TArray<const FCEClonerAttachmentItem*> AttachmentItems;
586 Вызывает InTree.GetAttachments(RootItem->RootActor.Get(), AttachmentItems, /** Recurse */true)
587 Если (AttachmentItems.IsEmpty())
589   Завершает вызов без значения
592 Объявляет — TArray<TWeakObjectPtr<UMaterialInterface>> RootMaterials;
593 Объявляет — TArray<FStaticMaterial>& StaticMaterials = RootItem->MergedBakedMesh->GetStaticMaterials();
595 Объявляет — int32 MaterialIndexOffset = 0;
596 Перебор — for (const FCEClonerAttachmentItem* AttachmentItem : AttachmentItems)
598   Если (!AttachmentItem)
600     Переходит к следующей итерации — continue;
603   Перебор — for (TConstEnumerateRef<TWeakObjectPtr<UMaterialInterface>> BakedMaterialWeak : EnumerateRange(AttachmentItem->BakedMaterials))
605     Если (UMaterialInterface* Material = BakedMaterialWeak->Get())
607       Объявляет — const int32 MaterialSlotIndex = MaterialIndexOffset + BakedMaterialWeak.GetIndex();
609       Если (StaticMaterials.IsValidIndex(MaterialSlotIndex))
611         Записывает в StaticMaterials[MaterialSlotIndex].MaterialInterface значение Material
617   Обновляет MaterialIndexOffset операцией += с AttachmentItem->BakedMaterials.Num()
620 Записывает в InTree.bItemAttachmentsDirty значение true
```

<a id="sym-861028"></a>

## ACEClonerActor::ACEClonerActor

Plugins/VirtualProduction/ClonerEffector/Source/ClonerEffector/Private/Cloner/CEClonerActor.cpp, строка 56 · function

```
ACEClonerActor::ACEClonerActor()
```

AST · строки 56–73

```
58 Вызывает SetCanBeDamaged(false)
59 Записывает в PrimaryActorTick.bCanEverTick значение false
61 Записывает в ClonerComponent значение CreateDefaultSubobject<UCEClonerComponent>(TEXT("AvaClonerComponent"))
62 Вызывает SetRootComponent(ClonerComponent)
64 Если (!IsTemplate())
66   Ветка препроцессора — #if WITH_EDITOR
67     Если (GEditor)
69       Вызывает GEditor->GetSelectedActors()->SelectionChangedEvent.AddUObject(this, &ACEClonerActor::OnEditorSelectionChanged)
```

<a id="sym-861029"></a>

## ACEClonerActor::SpawnDefaultActorAttached

Plugins/VirtualProduction/ClonerEffector/Source/ClonerEffector/Private/Cloner/CEClonerActor.cpp, строка 76 · function

```
void ACEClonerActor::SpawnDefaultActorAttached()
```

AST · строки 76–82

```
78 Если (GIsEditor && ClonerComponent && ClonerComponent->GetAttachmentCount() == 0)
80   Вызывает ClonerComponent->CreateDefaultActorAttached()
```

<a id="sym-861030"></a>

## ACEClonerActor::Serialize

Plugins/VirtualProduction/ClonerEffector/Source/ClonerEffector/Private/Cloner/CEClonerActor.cpp, строка 85 · function

```
void ACEClonerActor::Serialize(FArchive & InArchive)
```

AST · строки 85–97

```
87 Вызывает InArchive.UsingCustomVersion(FCEClonerActorVersion::GUID)
89 Вызывает Super::Serialize(InArchive)
91 Объявляет — const int32 Version = InArchive.CustomVer(FCEClonerActorVersion::GUID);
93 Если (Version < FCEClonerActorVersion::ComponentMigration)
95   Записывает в MigrateToVersion значение FCEClonerActorVersion::ComponentMigration
```

<a id="sym-861031"></a>

## ACEClonerActor::GetDefaultActorLabel

Plugins/VirtualProduction/ClonerEffector/Source/ClonerEffector/Private/Cloner/CEClonerActor.cpp, строка 100 · function

```
FString ACEClonerActor::GetDefaultActorLabel() const
```

AST · строки 100–103

```
102 Возвращает DefaultLabel
```

<a id="sym-861032"></a>

## ACEClonerActor::PostLoad

Plugins/VirtualProduction/ClonerEffector/Source/ClonerEffector/Private/Cloner/CEClonerActor.cpp, строка 106 · function

```
void ACEClonerActor::PostLoad()
```

AST · строки 106–111

```
108 Вызывает Super::PostLoad()
110 Вызывает MigrateDeprecatedProperties()
```

<a id="sym-861033"></a>

## ACEClonerActor::MigrateDeprecatedProperties

Plugins/VirtualProduction/ClonerEffector/Source/ClonerEffector/Private/Cloner/CEClonerActor.cpp, строка 113 · function

```
void ACEClonerActor::MigrateDeprecatedProperties()
```

AST с фрагментами · строки 113–357

```
115 Если (MigrateToVersion == INDEX_NONE)
117   Завершает вызов без значения
120 Вызывает UE_LOGF(LogCECloner, Warning, "%ls : Cloner migrating from version %i to latest %i, please re-save this asset", *GetActorNameOrLabel(), MigrateToVersion, FCEClonerActorVersion::LatestVersion)
122 Объявляет — PRAGMA_DISABLE_DEPRECATION_WARNINGS if (MigrateToVersion <= FCEClonerActorVersion::ComponentMigration)
126 Вызывает ClonerComponent->SetEnabled(bEnabled)
127 Вызывает ClonerComponent->SetSeed(Seed)
128 Вызывает ClonerComponent->SetColor(Color)
129 Вызывает ClonerComponent->SetLayoutName(LayoutName)
131 Ветка препроцессора — #if WITH_EDITOR
132   Вызывает ClonerComponent->SetVisualizerSpriteVisible(bVisualizerSpriteVisible)
135 Если (UCEClonerMeshRendererExtension* MeshRendererExtension = ClonerComponent->FindOrAddExtension<UCEClonerMeshRendererExtension>())
137   Вызывает MeshRendererExtension->SetVisualizeEffectors(bVisualizeEffectors)
138   Вызывает MeshRendererExtension->SetMeshRenderMode(MeshRenderMode)
139   Вызывает MeshRendererExtension->SetMeshFacingMode(MeshFacingMode)
140   Вызывает MeshRendererExtension->SetMeshCastShadows(bMeshCastShadows)
141   Вызывает MeshRendererExtension->SetDefaultMeshes(DefaultMeshes)
142   Вызывает MeshRendererExtension->SetUseOverrideMaterial(bUseOverrideMaterial)
143   Вызывает MeshRendererExtension->SetOverrideMaterial(OverrideMaterial)
146 Если (UCEClonerCollisionExtension* CollisionExtension = ClonerComponent->FindOrAddExtension<UCEClonerCollisionExtension>())
148   Вызывает CollisionExtension->SetSurfaceCollisionEnabled(bSurfaceCollisionEnabled)
149   Вызывает CollisionExtension->SetParticleCollisionEnabled(bParticleCollisionEnabled)
150   Вызывает CollisionExtension->SetCollisionVelocityEnabled(bCollisionVelocityEnabled)
151   Вызывает CollisionExtension->SetCollisionIterations(CollisionIterations)
152   Вызывает CollisionExtension->SetCollisionGridResolution(CollisionGridResolution)
153   Вызывает CollisionExtension->SetCollisionGridSize(CollisionGridSize)
154   Вызывает CollisionExtension->SetCollisionRadiusMode(CollisionRadiusMode)
155   Вызывает CollisionExtension->SetMassMin(MassMin)
156   Вызывает CollisionExtension->SetMassMax(MassMax)
159 Если (UCEClonerEmitterSpawnExtension* SpawnExtension = ClonerComponent->FindOrAddExtension<UCEClonerEmitterSpawnExtension>())
161   Вызывает SpawnExtension->SetSpawnLoopMode(SpawnLoopMode)
162   Вызывает SpawnExtension->SetSpawnLoopIterations(SpawnLoopIterations)
163   Вызывает SpawnExtension->SetSpawnLoopIterations(SpawnLoopInterval)
164   Вызывает SpawnExtension->SetSpawnBehaviorMode(SpawnBehaviorMode)
165   Вызывает SpawnExtension->SetSpawnRate(SpawnRate)
168 Если (UCEClonerLifetimeExtension* LifetimeExtension = ClonerComponent->FindOrAddExtension<UCEClonerLifetimeExtension>())
170   Вызывает LifetimeExtension->SetLifetimeEnabled(bLifetimeEnabled)
171   Вызывает LifetimeExtension->SetLifetimeMin(LifetimeMin)
172   Вызывает LifetimeExtension->SetLifetimeMax(LifetimeMax)
173   Вызывает LifetimeExtension->SetLifetimeScaleEnabled(bLifetimeScaleEnabled)
174   Вызывает LifetimeExtension->SetLifetimeScaleCurve(LifetimeScaleCurve)
177 Если (UCEClonerStepExtension* StepExtension = ClonerComponent->FindOrAddExtension<UCEClonerStepExtension>())
179   Вызывает StepExtension->SetDeltaStepEnabled(bDeltaStepEnabled)
180   Вызывает StepExtension->SetDeltaStepRotation(DeltaStepRotation)
181   Вызывает StepExtension->SetDeltaStepScale(DeltaStepScale)
184 Если (UCEClonerRangeExtension* RangeExtension = ClonerComponent->FindOrAddExtension<UCEClonerRangeExtension>())
186   Вызывает RangeExtension->SetRangeEnabled(bRangeEnabled)
187   Вызывает RangeExtension->SetRangeMirrored(false)
188   Вызывает RangeExtension->SetRangeOffsetMin(RangeOffsetMin)
189   Вызывает RangeExtension->SetRangeOffsetMax(RangeOffsetMax)
190   Вызывает RangeExtension->SetRangeRotationMin(RangeRotationMin)
191   Вызывает RangeExtension->SetRangeRotationMax(RangeRotationMax)
192   Вызывает RangeExtension->SetRangeScaleMin(RangeScaleMin)
193   Вызывает RangeExtension->SetRangeScaleMax(RangeScaleMax)
194   Вызывает RangeExtension->SetRangeScaleUniform(bRangeScaleUniform)
195   Вызывает RangeExtension->SetRangeScaleUniformMin(RangeScaleUniformMin)
196   Вызывает RangeExtension->SetRangeScaleUniformMax(RangeScaleUniformMax)
199 Если (UCEClonerProgressExtension* ProgressExtension = ClonerComponent->FindOrAddExtension<UCEClonerProgressExtension>())
201   Вызывает ProgressExtension->SetProgress(Progress)
202   Вызывает ProgressExtension->SetInvertProgress(bInvertProgress)
205 Если (UCEClonerEffectorExtension* EffectorExtension = ClonerComponent->FindOrAddExtension<UCEClonerEffectorExtension>())
207   Перебор — for (const TWeakObjectPtr<ACEEffectorActor>& EffectorWeak : EffectorsWeak)
209     Если (ACEEffectorActor* Effector = EffectorWeak.Get())
212       Вызывает Effector->RegisterToChannel()
213       Вызывает EffectorExtension->LinkEffector(Effector)
218 Перебор — for (const TPair<FName, TObjectPtr<UCEClonerLayoutBase>>& LayoutPair : LayoutInstances)
220   Если (UCEClonerGridLayout* PrevGridLayout = Cast<UCEClonerGridLayout>(LayoutPair.Value))
222     Если (UCEClonerGridLayout* GridLayout = ClonerComponent->FindOrAddLayout<UCEClonerGridLayout>())
224       Вызывает GridLayout->SetCountX(PrevGridLayout->GetCountX())
225       Вызывает GridLayout->SetCountY(PrevGridLayout->GetCountY())
226       Вызывает GridLayout->SetCountZ(PrevGridLayout->GetCountZ())
227       Вызывает GridLayout->SetSpacingX(PrevGridLayout->GetSpacingX())
228       Вызывает GridLayout->SetSpacingY(PrevGridLayout->GetSpacingY())
229       Вызывает GridLayout->SetSpacingZ(PrevGridLayout->GetSpacingZ())
230       Вызывает GridLayout->SetTwistAxis(PrevGridLayout->GetTwistAxis())
231       Вызывает GridLayout->SetTwistFactor(PrevGridLayout->GetTwistFactor() * 100)
234     Если (UCEClonerConstraintExtension* ConstraintExtension = ClonerComponent->FindOrAddExtension<UCEClonerConstraintExtension>())
236       Вызывает ConstraintExtension->SetConstraint(PrevGridLayout->GetConstraint())
237       Вызывает ConstraintExtension->SetInvertConstraint(PrevGridLayout->GetInvertConstraint())
238       Вызывает ConstraintExtension->SetSphereRadius(PrevGridLayout->GetSphereConstraint().Radius)
239       Вызывает ConstraintExtension->SetSphereCenter(PrevGridLayout->GetSphereConstraint().Center)
240       Вызывает ConstraintExtension->SetCylinderRadius(PrevGridLayout->GetCylinderConstraint().Radius)
241       Вызывает ConstraintExtension->SetCylinderHeight(PrevGridLayout->GetCylinderConstraint().Height)
242       Вызывает ConstraintExtension->SetCylinderCenter(PrevGridLayout->GetCylinderConstraint().Center)
243       Вызывает ConstraintExtension->SetTextureAsset(PrevGridLayout->GetTextureConstraint().Texture.Get())
244       Вызывает ConstraintExtension->SetTexturePlane(PrevGridLayout->GetTextureConstraint().Plane)
245       Вызывает ConstraintExtension->SetTextureSampleMode(PrevGridLayout->GetTextureConstraint().Channel)
246       Вызывает ConstraintExtension->SetTextureCompareMode(PrevGridLayout->GetTextureConstraint().CompareMode)
247       Вызывает ConstraintExtension->SetTextureThreshold(PrevGridLayout->GetTextureConstraint().Threshold)
250   Иначе
250     Если (UCEClonerLineLayout* PrevLineLayout = Cast<UCEClonerLineLayout>(LayoutPair.Value))
252       Если (UCEClonerLineLayout* LineLayout = ClonerComponent->FindOrAddLayout<UCEClonerLineLayout>())
254         Вызывает LineLayout->SetCount(PrevLineLayout->GetCount())
255         Вызывает LineLayout->SetSpacing(PrevLineLayout->GetSpacing())
256         Вызывает LineLayout->SetAxis(PrevLineLayout->GetAxis())
257         Вызывает LineLayout->SetDirection(PrevLineLayout->GetDirection())
258         Вызывает LineLayout->SetRotation(PrevLineLayout->GetRotation())
261     Иначе
261       Если (UCEClonerCircleLayout* PrevCircleLayout = Cast<UCEClonerCircleLayout>(LayoutPair.Value))
263         Если (UCEClonerCircleLayout* CircleLayout = ClonerComponent->FindOrAddLayout<UCEClonerCircleLayout>())
265           Вызывает CircleLayout->SetCount(PrevCircleLayout->GetCount())
266           Вызывает CircleLayout->SetRadius(PrevCircleLayout->GetRadius())
267           Вызывает CircleLayout->SetAngleStart(PrevCircleLayout->GetAngleStart())
268           Вызывает CircleLayout->SetAngleRatio(PrevCircleLayout->GetAngleRatio())
269           Вызывает CircleLayout->SetOrientMesh(PrevCircleLayout->GetOrientMesh())
270           Вызывает CircleLayout->SetPlane(PrevCircleLayout->GetPlane())
271           Вызывает CircleLayout->SetRotation(PrevCircleLayout->GetRotation())
272           Вызывает CircleLayout->SetScale(PrevCircleLayout->GetScale())
275       Иначе
275         Если (UCEClonerCylinderLayout* PrevCylinderLayout = Cast<UCEClonerCylinderLayout>(LayoutPair.Value))
277           Если (UCEClonerCylinderLayout* CylinderLayout = ClonerComponent->FindOrAddLayout<UCEClonerCylinderLayout>())
279             Вызывает CylinderLayout->SetBaseCount(PrevCylinderLayout->GetBaseCount())
280             Вызывает CylinderLayout->SetHeightCount(PrevCylinderLayout->GetHeightCount())
281             Вызывает CylinderLayout->SetHeight(PrevCylinderLayout->GetHeight())
282             Вызывает CylinderLayout->SetRadius(PrevCylinderLayout->GetRadius())
283             Вызывает CylinderLayout->SetAngleStart(PrevCylinderLayout->GetAngleStart())
284             Вызывает CylinderLayout->SetAngleRatio(PrevCylinderLayout->GetAngleRatio())
285             Вызывает CylinderLayout->SetOrientMesh(PrevCylinderLayout->GetOrientMesh())
286             Вызывает CylinderLayout->SetPlane(PrevCylinderLayout->GetPlane())
287             Вызывает CylinderLayout->SetRotation(PrevCylinderLayout->GetRotation())
288             Вызывает CylinderLayout->SetScale(PrevCylinderLayout->GetScale())
291         Иначе
291           Если (UCEClonerSphereUniformLayout* PrevSphereUniformLayout = Cast<UCEClonerSphereUniformLayout>(LayoutPair.Value))
293             Если (UCEClonerSphereUniformLayout* SphereLayout = ClonerComponent->FindOrAddLayout<UCEClonerSphereUniformLayout>())
295               Вызывает SphereLayout->SetCount(PrevSphereUniformLayout->GetCount())
296               Вызывает SphereLayout->SetRadius(PrevSphereUniformLayout->GetRadius())
297               Вызывает SphereLayout->SetRatio(PrevSphereUniformLayout->GetRatio())
298               Вызывает SphereLayout->SetOrientMesh(PrevSphereUniformLayout->GetOrientMesh())
299               Вызывает SphereLayout->SetRotation(PrevSphereUniformLayout->GetRotation())
300               Вызывает SphereLayout->SetScale(PrevSphereUniformLayout->GetScale())
303           Иначе
303             Если (UCEClonerHoneycombLayout* PrevHoneycombLayout = Cast<UCEClonerHoneycombLayout>(LayoutPair.Value))
305               Если (UCEClonerHoneycombLayout* HoneycombLayout = ClonerComponent->FindOrAddLayout<UCEClonerHoneycombLayout>())
307                 Вызывает HoneycombLayout->SetPlane(PrevHoneycombLayout->GetPlane())
308                 Вызывает HoneycombLayout->SetWidthCount(PrevHoneycombLayout->GetWidthCount())
309                 Вызывает HoneycombLayout->SetHeightCount(PrevHoneycombLayout->GetHeightCount())
310                 Вызывает HoneycombLayout->SetWidthOffset(PrevHoneycombLayout->GetWidthOffset())
311                 Вызывает HoneycombLayout->SetHeightOffset(PrevHoneycombLayout->GetHeightOffset())
312                 Вызывает HoneycombLayout->SetHeightSpacing(PrevHoneycombLayout->GetHeightSpacing())
313                 Вызывает HoneycombLayout->SetWidthSpacing(PrevHoneycombLayout->GetWidthSpacing())
314                 Вызывает HoneycombLayout->SetTwistAxis(PrevHoneycombLayout->GetTwistAxis())
315                 Вызывает HoneycombLayout->SetTwistFactor(PrevHoneycombLayout->GetTwistFactor() * 100)
318             Иначе
318               Если (UCEClonerMeshLayout* PrevMeshLayout = Cast<UCEClonerMeshLayout>(LayoutPair.Value))
320                 Если (UCEClonerMeshLayout* MeshLayout = ClonerComponent->FindOrAddLayout<UCEClonerMeshLayout>())
322                   Вызывает MeshLayout->SetCount(PrevMeshLayout->GetCount())
323                   Вызывает MeshLayout->SetAsset(PrevMeshLayout->GetAsset())
324                   Вызывает MeshLayout->SetSampleData(PrevMeshLayout->GetSampleData())
325                   Вызывает MeshLayout->SetSampleActorWeak(PrevMeshLayout->GetSampleActor())
328               Иначе
328                 Если (UCEClonerSplineLayout* PrevSplineLayout = Cast<UCEClonerSplineLayout>(LayoutPair.Value))
330                   Если (UCEClonerSplineLayout* SplineLayout = ClonerComponent->FindOrAddLayout<UCEClonerSplineLayout>())
332                     Вызывает SplineLayout->SetCount(PrevSplineLayout->GetCount())
333                     Вызывает SplineLayout->SetSplineActorWeak(PrevSplineLayout->GetSplineActor())
334                     Вызывает SplineLayout->SetOrientMesh(PrevSplineLayout->GetOrientMesh())
337                 Иначе
337                   Если (UCEClonerSphereRandomLayout* PrevSphereRandomLayout = Cast<UCEClonerSphereRandomLayout>(LayoutPair.Value))
339                     Если (UCEClonerSphereRandomLayout* SphereLayout = ClonerComponent->FindOrAddLayout<UCEClonerSphereRandomLayout>())
341                       Вызывает SphereLayout->SetCount(PrevSphereRandomLayout->GetCount())
342                       Вызывает SphereLayout->SetLatitude(PrevSphereRandomLayout->GetLatitude())
343                       Вызывает SphereLayout->SetLongitude(PrevSphereRandomLayout->GetLongitude())
344                       Вызывает SphereLayout->SetDistribution(PrevSphereRandomLayout->GetDistribution())
345                       Вызывает SphereLayout->SetRadius(PrevSphereRandomLayout->GetRadius())
346                       Вызывает SphereLayout->SetOrientMesh(PrevSphereRandomLayout->GetOrientMesh())
347                       Вызывает SphereLayout->SetRotation(PrevSphereRandomLayout->GetRotation())
348                       Вызывает SphereLayout->SetScale(PrevSphereRandomLayout->GetScale())
354 Объявляет — PRAGMA_ENABLE_DEPRECATION_WARNINGS MigrateToVersion = INDEX_NONE;
```

<a id="sym-861034"></a>

## ACEClonerActor::OnEditorSelectionChanged

Plugins/VirtualProduction/ClonerEffector/Source/ClonerEffector/Private/Cloner/CEClonerActor.cpp, строка 360 · function

```
void ACEClonerActor::OnEditorSelectionChanged(UObject * InSelection)
```

AST · строки 360–378

```
362 Если (const USelection* ActorSelection = Cast<USelection>(InSelection))
364   Если (ULevelEditorViewportSettings* ViewportSettings = GetMutableDefault<ULevelEditorViewportSettings>())
366     Если (ActorSelection->Num() == 1 && ActorSelection->GetSelectedObject(0) == this)
368       Записывает в UseSelectionOutline значение ViewportSettings->bUseSelectionOutline
369       Записывает в ViewportSettings->bUseSelectionOutline значение false
371     Иначе
371       Если (UseSelectionOutline.IsSet())
373         Записывает в ViewportSettings->bUseSelectionOutline значение UseSelectionOutline.GetValue()
374         Вызывает UseSelectionOutline.Reset()
```

<a id="sym-861035"></a>

## UE::ClonerEffector::Private::SanitizeBakedMeshBounds

Plugins/VirtualProduction/ClonerEffector/Source/ClonerEffector/Private/Cloner/CEClonerComponent.cpp, строка 46 · function

```
void UE::ClonerEffector::Private::SanitizeBakedMeshBounds(UStaticMesh * InMesh)
```

AST · строки 46–61

```
48 Если (!InMesh || InMesh->IsCompiling())
50   Завершает вызов без значения
53 Объявляет — FStaticMeshRenderData* RenderData = InMesh->GetRenderData();
54 Если (RenderData && RenderData->Bounds.ContainsNaN())
56   Вызывает UE_LOGF(LogCECloner, Log, "%ls : NaN bounds detected on baked mesh, resetting to zero bounds...", *InMesh->GetPathName())
58   Записывает в RenderData->Bounds значение FBoxSphereBounds(ForceInit)
59   Вызывает InMesh->CalculateExtendedBounds()
```

<a id="sym-861036"></a>

## UCEClonerComponent::UCEClonerComponent

Plugins/VirtualProduction/ClonerEffector/Source/ClonerEffector/Private/Cloner/CEClonerComponent.cpp, строка 71 · function

```
UCEClonerComponent::UCEClonerComponent()
```

AST · строки 71–110

```
72 Инициализирует — : UNiagaraComponent()
74 Записывает в CastShadow значение true
75 Записывает в bReceivesDecals значение true
76 Записывает в bAutoActivate значение true
77 Записывает в bHiddenInGame значение false
79 Ветка препроцессора — #if WITH_EDITOR
81   Вызывает SetIsVisualizationComponent(true)
84   Вызывает SetIgnoreBoundsForEditorFocus(true)
87 Записывает в bIsEditorOnly значение false
90 Ветка препроцессора — #if WITH_EDITORONLY_DATA
91   Записывает в bVisualizeComponent значение true
94 Если (!IsTemplate())
96   Вызывает UCEClonerSubsystem::OnClonerSetEnabled().AddUObject(this, &UCEClonerComponent::OnClonerSetEnabled)
99   Объявляет — const TArray<FName> LayoutNames = GetClonerLayoutNames();
100   Записывает в LayoutName значение !LayoutNames.IsEmpty() ? LayoutNames[0] : NAME_None
103   Объявляет — const TArray<FName> BehaviorNames = GetClonerTreeBehaviorNames();
104   Записывает в TreeBehaviorName значение !BehaviorNames.IsEmpty() ? BehaviorNames[0] : NAME_None
107   Вызывает ClonerTree.OnItemAttached().BindUObject(this, &UCEClonerComponent::OnTreeItemAttached)
108   Вызывает ClonerTree.OnItemDetached().BindUObject(this, &UCEClonerComponent::OnTreeItemDetached)
```

<a id="sym-861037"></a>

## UCEClonerComponent::PostInitProperties

Plugins/VirtualProduction/ClonerEffector/Source/ClonerEffector/Private/Cloner/CEClonerComponent.cpp, строка 112 · function

```
void UCEClonerComponent::PostInitProperties()
```

AST · строки 112–139

```
114 Вызывает Super::PostInitProperties()
116 Если (HasAnyFlags(RF_ClassDefaultObject))
120   Объявляет — constexpr ENiagaraTypeRegistryFlags MeshFlags = ENiagaraTypeRegistryFlags::AllowAnyVariable | ENiagaraTypeRegistryFlags::AllowParameter;
124   Вызывает FNiagaraTypeRegistry::Register(FNiagaraTypeDefinition(StaticEnum<ECEClonerMeshRenderMode>()), MeshFlags)
125   Вызывает FNiagaraTypeRegistry::Register(FNiagaraTypeDefinition(StaticEnum<ECEClonerGridConstraint>()), MeshFlags)
126   Вызывает FNiagaraTypeRegistry::Register(FNiagaraTypeDefinition(StaticEnum<ECEClonerPlane>()), MeshFlags)
127   Вызывает FNiagaraTypeRegistry::Register(FNiagaraTypeDefinition(StaticEnum<ECEClonerAxis>()), MeshFlags)
128   Вызывает FNiagaraTypeRegistry::Register(FNiagaraTypeDefinition(StaticEnum<ECEClonerEasing>()), MeshFlags)
129   Вызывает FNiagaraTypeRegistry::Register(FNiagaraTypeDefinition(StaticEnum<ECEClonerMeshAsset>()), MeshFlags)
130   Вызывает FNiagaraTypeRegistry::Register(FNiagaraTypeDefinition(StaticEnum<ECEClonerMeshSampleData>()), MeshFlags)
131   Вызывает FNiagaraTypeRegistry::Register(FNiagaraTypeDefinition(StaticEnum<ECEClonerEffectorType>()), MeshFlags)
132   Вызывает FNiagaraTypeRegistry::Register(FNiagaraTypeDefinition(StaticEnum<ECEClonerTextureSampleChannel>()), MeshFlags)
133   Вызывает FNiagaraTypeRegistry::Register(FNiagaraTypeDefinition(StaticEnum<ECEClonerCompareMode>()), MeshFlags)
134   Вызывает FNiagaraTypeRegistry::Register(FNiagaraTypeDefinition(StaticEnum<ECEClonerEffectorMode>()), MeshFlags)
135   Вызывает FNiagaraTypeRegistry::Register(FNiagaraTypeDefinition(StaticEnum<ECEClonerSpawnLoopMode>()), MeshFlags)
136   Вызывает FNiagaraTypeRegistry::Register(FNiagaraTypeDefinition(StaticEnum<ECEClonerSpawnBehaviorMode>()), MeshFlags)
137   Вызывает FNiagaraTypeRegistry::Register(FNiagaraTypeDefinition(StaticEnum<ECEClonerEffectorPushDirection>()), MeshFlags)
```

<a id="sym-861038"></a>

## UCEClonerComponent::PostLoad

Plugins/VirtualProduction/ClonerEffector/Source/ClonerEffector/Private/Cloner/CEClonerComponent.cpp, строка 141 · function

```
void UCEClonerComponent::PostLoad()
```

AST · строки 141–146

```
143 Вызывает Super::PostLoad()
145 Вызывает InitializeCloner()
```

<a id="sym-861039"></a>

## UCEClonerComponent::PreSave

Plugins/VirtualProduction/ClonerEffector/Source/ClonerEffector/Private/Cloner/CEClonerComponent.cpp, строка 149 · function

```
void UCEClonerComponent::PreSave(FObjectPreSaveContext InSaveContext)
```

AST · строки 149–175

```
151 Вызывает Super::PreSave(InSaveContext)
158 Объявляет — TArray<UStaticMesh*> CompilingMeshes;
159 Вызывает CompilingMeshes.Reserve(ClonerTree.RootItemAttachments.Num())
160 Перебор — for (const FCEClonerAttachmentRootItem& RootItem : ClonerTree.RootItemAttachments)
162   Если (UStaticMesh* BakedMesh = RootItem.MergedBakedMesh.Get(); BakedMesh && BakedMesh->IsCompiling())
164     Вызывает CompilingMeshes.Add(BakedMesh)
168 Если (!CompilingMeshes.IsEmpty())
170   Вызывает FStaticMeshCompilingManager::Get().FinishCompilation(CompilingMeshes)
174 Вызывает MarkRenderStateDirty()
```

<a id="sym-861040"></a>

## UCEClonerComponent::PreDuplicate

Plugins/VirtualProduction/ClonerEffector/Source/ClonerEffector/Private/Cloner/CEClonerComponent.cpp, строка 177 · function

```
void UCEClonerComponent::PreDuplicate(FObjectDuplicationParameters & InParams)
```

AST · строки 177–182

```
179 Вызывает Super::PreDuplicate(InParams)
181 Вызывает ForceUpdateCloner()
```

<a id="sym-861041"></a>

## UCEClonerComponent::PostDuplicate

Plugins/VirtualProduction/ClonerEffector/Source/ClonerEffector/Private/Cloner/CEClonerComponent.cpp, строка 184 · function

```
void UCEClonerComponent::PostDuplicate(bool bInPIE)
```

AST · строки 184–193

```
186 Вызывает SetAsset(nullptr)
188 Вызывает Super::PostDuplicate(bInPIE)
190 Вызывает RegisterTicker()
192 Вызывает ForceUpdateCloner()
```

<a id="sym-861042"></a>

## UCEClonerComponent::PostEditImport

Plugins/VirtualProduction/ClonerEffector/Source/ClonerEffector/Private/Cloner/CEClonerComponent.cpp, строка 195 · function

```
void UCEClonerComponent::PostEditImport()
```

AST · строки 195–204

```
197 Вызывает SetAsset(nullptr)
199 Вызывает Super::PostEditImport()
201 Вызывает RegisterTicker()
203 Вызывает ForceUpdateCloner()
```

<a id="sym-861043"></a>

## UCEClonerComponent::PostEditUndo

Plugins/VirtualProduction/ClonerEffector/Source/ClonerEffector/Private/Cloner/CEClonerComponent.cpp, строка 206 · function

```
void UCEClonerComponent::PostEditUndo()
```

AST · строки 206–214

```
208 Вызывает Super::PostEditUndo()
211 Вызывает RegisterTicker()
213 Вызывает ClonerTree.MarkAttachmentOutdated()
```

<a id="sym-861044"></a>

## UCEClonerComponent::PostEditChangeProperty

Plugins/VirtualProduction/ClonerEffector/Source/ClonerEffector/Private/Cloner/CEClonerComponent.cpp, строка 230 · function

```
void UCEClonerComponent::PostEditChangeProperty(FPropertyChangedEvent & InPropertyChangedEvent)
```

AST · строки 230–235

```
232 Вызывает Super::PostEditChangeProperty(InPropertyChangedEvent)
234 Вызывает PropertyChangeDispatcher.OnPropertyChanged(this, InPropertyChangedEvent)
```

<a id="sym-861045"></a>

## UCEClonerComponent::OnComponentCreated

Plugins/VirtualProduction/ClonerEffector/Source/ClonerEffector/Private/Cloner/CEClonerComponent.cpp, строка 238 · function

```
void UCEClonerComponent::OnComponentCreated()
```

AST · строки 238–243

```
240 Вызывает Super::OnComponentCreated()
242 Вызывает InitializeCloner()
```

<a id="sym-861046"></a>

## UCEClonerComponent::OnComponentDestroyed

Plugins/VirtualProduction/ClonerEffector/Source/ClonerEffector/Private/Cloner/CEClonerComponent.cpp, строка 245 · function

```
void UCEClonerComponent::OnComponentDestroyed(bool bInDestroyingHierarchy)
```

AST · строки 245–258

```
247 Вызывает Super::OnComponentDestroyed(bInDestroyingHierarchy)
249 Вызывает ClonerTree.Cleanup()
251 Вызывает FWorldDelegates::LevelAddedToWorld.RemoveAll(this)
253 Вызывает FTSTicker::RemoveTicker(ClonerTickerHandle)
254 Вызывает ClonerTickerHandle.Reset()
256 Вызывает FTSTicker::RemoveTicker(ConversionTickerHandle)
257 Вызывает ConversionTickerHandle.Reset()
```

<a id="sym-861047"></a>

## UCEClonerComponent::UpdateClonerRenderState

Plugins/VirtualProduction/ClonerEffector/Source/ClonerEffector/Private/Cloner/CEClonerComponent.cpp, строка 260 · function

```
void UCEClonerComponent::UpdateClonerRenderState()
```

AST · строки 260–282

```
268 Если (!GetAsset() || IsGarbageCollectingAndLockingUObjectHashTables() || bClonerMeshesUpdating || !ClonerTree.bItemAttachmentsDirty || ClonerTree.Status != ECEClonerAttachmentStatus::Updated)
274   Завершает вызов без значения
277 Ветка препроцессора — #if WITH_EDITOR
278   Вызывает UpdateDirtyMeshesAsync()
279   Ветка препроцессора — #else
280     Вызывает OnDirtyMeshesUpdated(true)
```

<a id="sym-861048"></a>

## UCEClonerComponent::GetActiveExtensionsPropertyName

Plugins/VirtualProduction/ClonerEffector/Source/ClonerEffector/Private/Cloner/CEClonerComponent.cpp, строка 285 · function

```
FName UCEClonerComponent::GetActiveExtensionsPropertyName()
```

Возвращает результат GET_MEMBER_NAME_CHECKED с аргументами UCEClonerComponent, ActiveExtensions. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 285–288

```
287 Возвращает GET_MEMBER_NAME_CHECKED(UCEClonerComponent, ActiveExtensions)
```

<a id="sym-861049"></a>

## UCEClonerComponent::GetActiveLayoutPropertyName

Plugins/VirtualProduction/ClonerEffector/Source/ClonerEffector/Private/Cloner/CEClonerComponent.cpp, строка 290 · function

```
FName UCEClonerComponent::GetActiveLayoutPropertyName()
```

Возвращает результат GET_MEMBER_NAME_CHECKED с аргументами UCEClonerComponent, ActiveLayout. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 290–293

```
292 Возвращает GET_MEMBER_NAME_CHECKED(UCEClonerComponent, ActiveLayout)
```

<a id="sym-861050"></a>

## UCEClonerComponent::GetLayoutNamePropertyName

Plugins/VirtualProduction/ClonerEffector/Source/ClonerEffector/Private/Cloner/CEClonerComponent.cpp, строка 295 · function

```
FName UCEClonerComponent::GetLayoutNamePropertyName()
```

Возвращает результат GET_MEMBER_NAME_CHECKED с аргументами UCEClonerComponent, LayoutName. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 295–298

```
297 Возвращает GET_MEMBER_NAME_CHECKED(UCEClonerComponent, LayoutName)
```

<a id="sym-861051"></a>

## UCEClonerComponent::UpdateDirtyMeshesAsync

Plugins/VirtualProduction/ClonerEffector/Source/ClonerEffector/Private/Cloner/CEClonerComponent.cpp, строка 300 · function

```
void UCEClonerComponent::UpdateDirtyMeshesAsync()
```

AST · строки 300–380

```
302 Если (bClonerMeshesUpdating)
304   Завершает вызов без значения
307 Записывает в bClonerMeshesUpdating значение true
309 Если (ConversionTickerHandle.IsValid())
311   Вызывает FTSTicker::RemoveTicker(ConversionTickerHandle)
314 Вызывает UE_LOGF(LogCECloner, Verbose, "%ls : Updating %i dirty actor meshes...", *GetOwner()->GetActorNameOrLabel(), ClonerTree.DirtyItemAttachments.Num())
316 Объявляет — const double StartTime = FPlatformTime::Seconds();
317 Объявляет — const int32 DirtyItemCount = ClonerTree.DirtyItemAttachments.Num();
318 Записывает в ConversionTickerHandle значение FTSTicker::GetCoreTicker().AddTicker(FTickerDelegate::CreateWeakLambda(this, [This = this, StartTime, DirtyItemCount](float InDelta)->bool { if (!This) { return false; } FGCScopeGuard GCGuard; const double StartTaskTime = FPlatformTime::Seconds(); { // update actor baked dynamic meshes for (TSet<TWeakObjectPtr<AActor>>::TIterator It(This->ClonerTree.DirtyItemAttachments); It; ++It) { const TWeakObjectPtr<AActor>& Attachment = *It; if (AActor* DirtyActor = Attachment.Get()) { This->UpdateActorDynamicMesh(DirtyActor); } It.RemoveCurrent(); if ((FPlatformTime::Seconds() - StartTaskTime) > InDelta) { // Continue next tick return true; } } } { // Update actors baked static mesh for (const FCEClonerAttachmentRootItem& RootItem : This->ClonerTree.RootItemAttachments) { const UStaticMesh* RootStaticMesh = RootItem.MergedBakedMesh.Get(); if (!RootStaticMesh) { if (AActor* RootActor = RootItem.RootActor.Get()) { This->UpdateActorStaticMesh(RootActor); } } if ((FPlatformTime::Seconds() - StartTaskTime) > InDelta) { // Continue next tick return true; } } } UE_LOGF(LogCECloner, Verbose, "%ls : Updated %i dirty actor meshes in %.3fs", *This->GetOwner()->GetActorNameOrLabel(), DirtyItemCount, FPlatformTime::Seconds() - StartTime); // update niagara asset This->OnDirtyMeshesUpdated(/** Success */true); // Stop return false; }) )
```

<a id="sym-861052"></a>

## UCEClonerComponent::UpdateDirtyMeshesAsync::__anon1efb1c1e0102

Plugins/VirtualProduction/ClonerEffector/Source/ClonerEffector/Private/Cloner/CEClonerComponent.cpp, строка 319 · function

```
bool UCEClonerComponent::UpdateDirtyMeshesAsync::__anon1efb1c1e0102(float InDelta)
```

Лямбда AST · строки 319–378

```
318 Захват лямбды — [This = this, StartTime, DirtyItemCount]
320 Если (!This)
322   Возвращает false
325 Объявляет — FGCScopeGuard GCGuard;
326 Объявляет — const double StartTaskTime = FPlatformTime::Seconds();
330 Цикл — for (TSet<TWeakObjectPtr<AActor>>::TIterator It(This->ClonerTree.DirtyItemAttachments); It; ++It)
332   Объявляет — const TWeakObjectPtr<AActor>& Attachment = *It;
334   Если (AActor* DirtyActor = Attachment.Get())
336     Вызывает This->UpdateActorDynamicMesh(DirtyActor)
339   Вызывает It.RemoveCurrent()
341   Если ((FPlatformTime::Seconds() - StartTaskTime) > InDelta)
344     Возвращает true
351 Перебор — for (const FCEClonerAttachmentRootItem& RootItem : This->ClonerTree.RootItemAttachments)
353   Объявляет — const UStaticMesh* RootStaticMesh = RootItem.MergedBakedMesh.Get();
355   Если (!RootStaticMesh)
357     Если (AActor* RootActor = RootItem.RootActor.Get())
359       Вызывает This->UpdateActorStaticMesh(RootActor)
363   Если ((FPlatformTime::Seconds() - StartTaskTime) > InDelta)
366     Возвращает true
371 Вызывает UE_LOGF(LogCECloner, Verbose, "%ls : Updated %i dirty actor meshes in %.3fs", *This->GetOwner()->GetActorNameOrLabel(), DirtyItemCount, FPlatformTime::Seconds() - StartTime)
374 Вызывает This->OnDirtyMeshesUpdated(/** Success */true)
377 Возвращает false
```

<a id="sym-861053"></a>

## UCEClonerComponent::UpdateActorDynamicMesh

Plugins/VirtualProduction/ClonerEffector/Source/ClonerEffector/Private/Cloner/CEClonerComponent.cpp, строка 382 · function

```
void UCEClonerComponent::UpdateActorDynamicMesh(AActor * InActor)
```

AST · строки 382–434

```
384 Если (!InActor)
386   Завершает вызов без значения
389 Объявляет — const AActor* ClonerActor = GetOwner();
391 Если (!ClonerActor)
393   Завершает вызов без значения
396 Объявляет — FCEClonerAttachmentItem* AttachmentItem = ClonerTree.ItemAttachmentMap.Find(InActor);
398 Если (!AttachmentItem || AttachmentItem->MeshStatus != ECEClonerAttachmentStatus::Outdated)
400   Завершает вызов без значения
403 Записывает в AttachmentItem->MeshStatus значение ECEClonerAttachmentStatus::Updating
405 Объявляет — UDynamicMesh* Mesh = NewObject<UDynamicMesh>();
406 Объявляет — TArray<TWeakObjectPtr<UMaterialInterface>> MeshMaterials;
408 Вызывает MeshBuilder.AppendActor(InActor, InActor->GetActorTransform())
409 Вызывает MeshBuilder.BuildDynamicMesh(Mesh, MeshMaterials)
410 Вызывает MeshBuilder.Reset()
412 Записывает в AttachmentItem->BakedMesh значение Mesh
414 Объявляет — TArray<TWeakObjectPtr<UMaterialInterface>> UnsetMaterials;
415 Объявляет — UMaterialInterface* DefaultMaterial = LoadObject<UMaterialInterface>(nullptr, UCEClonerEffectorSettings::DefaultMaterialPath);
416 Если (UE::ClonerEffector::Utilities::FilterSupportedMaterials(MeshMaterials, UnsetMaterials, DefaultMaterial))
418   Если (UCEClonerSubsystem* ClonerSubsystem = UCEClonerSubsystem::Get())
420     Вызывает ClonerSubsystem->FireMaterialWarning(ClonerActor, InActor, UnsetMaterials)
424 Записывает в AttachmentItem->BakedMaterials значение MoveTemp(MeshMaterials)
427 Если (AttachmentItem->MeshStatus == ECEClonerAttachmentStatus::Updating)
429   Записывает в AttachmentItem->MeshStatus значение ECEClonerAttachmentStatus::Updated
430   Вызывает ClonerTree.MarkCacheOutdated(InActor)
433 Вызывает UE_LOGF(LogCECloner, Verbose, "%ls : Updated actor dynamic mesh : %ls - %i", *ClonerActor->GetActorNameOrLabel(), *InActor->GetActorNameOrLabel(), Mesh->GetTriangleCount())
```

<a id="sym-861054"></a>

## UCEClonerComponent::UpdateActorStaticMesh

Plugins/VirtualProduction/ClonerEffector/Source/ClonerEffector/Private/Cloner/CEClonerComponent.cpp, строка 436 · function

```
void UCEClonerComponent::UpdateActorStaticMesh(AActor * InRootActor)
```

AST · строки 436–503

```
438 Если (!InRootActor)
440   Завершает вызов без значения
443 Объявляет — const AActor* ClonerActor = GetOwner();
445 Если (!ClonerActor)
447   Завершает вызов без значения
450 Объявляет — FCEClonerAttachmentRootItem* RootItem = ClonerTree.RootItemAttachments.FindByKey(InRootActor);
452 Если (!RootItem)
454   Завершает вызов без значения
457 Объявляет — const FCEClonerAttachmentItem* ActorAttachmentItem = ClonerTree.ItemAttachmentMap.Find(InRootActor);
459 Если (!ActorAttachmentItem)
461   Завершает вызов без значения
464 Объявляет — TArray<const FCEClonerAttachmentItem*> AttachmentItems;
465 Вызывает ClonerTree.GetAttachments(InRootActor, AttachmentItems, /** Recurse */true)
467 Объявляет — uint32 Hash = HashCombineFast(ClonerActor->GetUniqueID(), InRootActor->GetUniqueID());
468 Перебор — for (const FCEClonerAttachmentItem* AttachmentItem : AttachmentItems)
470   Если (!AttachmentItem)
472     Переходит к следующей итерации — continue;
475   Объявляет — const UDynamicMesh* BakedDynamicMesh = AttachmentItem->BakedMesh;
476   Если (!BakedDynamicMesh)
478     Переходит к следующей итерации — continue;
481   Записывает в Hash значение HashCombineFast(Hash, BakedDynamicMesh->GetUniqueID())
482   Вызывает MeshBuilder.AppendMesh(AttachmentItem->BakedMesh, AttachmentItem->BakedMaterials, AttachmentItem->ActorTransform)
487 Объявляет — const FName PreObjectName(FString::Printf(TEXT("LandscapeNaniteMesh_%i_%i"), Hash, AttachmentItems.Num()));
488 Объявляет — UStaticMesh* Mesh = NewObject<UStaticMesh>(GetTransientPackage(), PreObjectName);
491 Вызывает Mesh->OnPostMeshBuild().AddUObject(this, &UCEClonerComponent::OnActorStaticMeshPostBuild)
493 Объявляет — TArray<TWeakObjectPtr<UMaterialInterface>> MeshMaterials;
494 Записывает в ClonerTree.bItemAttachmentsDirty значение MeshBuilder.BuildStaticMesh(Mesh, MeshMaterials)
495 Вызывает MeshBuilder.Reset()
497 Записывает в RootItem->MergedBakedMesh значение Mesh
498 Ветка препроцессора — #if WITH_EDITORONLY_DATA
499   Записывает в RootItem->MeshSize значение ClonerTree.GetAttachmentBounds(InRootActor, /** IncludeChildren */true).GetSize()
502 Вызывает UE_LOGF(LogCECloner, Verbose, "%ls : Updated actor static mesh : %ls - %i - %i", *ClonerActor->GetActorNameOrLabel(), *InRootActor->GetActorNameOrLabel(), Mesh->GetNumTriangles(/** LOD */0), AttachmentItems.Num())
```

<a id="sym-861055"></a>

## UCEClonerComponent::OnActorStaticMeshPostBuild

Plugins/VirtualProduction/ClonerEffector/Source/ClonerEffector/Private/Cloner/CEClonerComponent.cpp, строка 505 · function

```
void UCEClonerComponent::OnActorStaticMeshPostBuild(UStaticMesh * InMesh)
```

AST · строки 505–516

```
507 Если (InMesh)
509   Вызывает InMesh->OnPostMeshBuild().RemoveAll(this)
510   Объявляет — const FName MeshName = MakeUniqueObjectName(this, UStaticMesh::StaticClass(), TEXT("ClonerMesh"));
511   Вызывает InMesh->Rename(*MeshName.ToString(), this, REN_NonTransactional | REN_DoNotDirty)
514   Вызывает UE::ClonerEffector::Private::SanitizeBakedMeshBounds(InMesh)
```

<a id="sym-861056"></a>

## UCEClonerComponent::OnDirtyMeshesUpdated

Plugins/VirtualProduction/ClonerEffector/Source/ClonerEffector/Private/Cloner/CEClonerComponent.cpp, строка 519 · function

```
void UCEClonerComponent::OnDirtyMeshesUpdated(bool bInSuccess)
```

AST · строки 519–529

```
521 Вызывает ConversionTickerHandle.Reset()
522 Записывает в bClonerMeshesUpdating значение false
525 Если (bInSuccess)
527   Вызывает UpdateClonerMeshes()
```

<a id="sym-861057"></a>

## UCEClonerComponent::GetPreloadDependencies

Plugins/VirtualProduction/ClonerEffector/Source/ClonerEffector/Private/Cloner/CEClonerComponent.cpp, строка 531 · function

```
void UCEClonerComponent::GetPreloadDependencies(TArray<UObject * > & OutDeps)
```

AST · строки 531–542

```
533 Вызывает Super::GetPreloadDependencies(OutDeps)
535 Перебор — for (const FCEClonerAttachmentRootItem& RootItem : ClonerTree.RootItemAttachments)
537   Если (UStaticMesh* BakedMesh = RootItem.MergedBakedMesh.Get())
539     Вызывает OutDeps.Add(BakedMesh)
```

<a id="sym-861058"></a>

## UCEClonerComponent::InitializeCloner

Plugins/VirtualProduction/ClonerEffector/Source/ClonerEffector/Private/Cloner/CEClonerComponent.cpp, строка 544 · function

```
void UCEClonerComponent::InitializeCloner()
```

AST · строки 544–584

```
546 Объявляет — AActor* Owner = GetOwner();
547 Если (bClonerInitialized || IsTemplate() || !Owner)
551   Завершает вызов без значения
554 Записывает в bClonerInitialized значение true
556 Ветка препроцессора — #if WITH_EDITOR
557   Если (GIsEditor)
559     Вызывает OnVisualizerSpriteVisibleChanged()
563   Если (Owner->bIsEditorPreviewActor)
565     Завершает вызов без значения
569 Вызывает ClonerTree.SetAttachmentRoot(Owner)
570 Вызывает OnTreeBehaviorNameChanged()
573 Если (const ULevel* Level = GetComponentLevel())
575   Если (!Level->IsPersistentLevel() && Level->HasAnyInternalFlags(EInternalObjectFlags_AsyncLoading))
577     Вызывает FWorldDelegates::LevelAddedToWorld.AddUObject(this, &UCEClonerComponent::OnLevelLoaded)
579   Иначе
581     Вызывает PostInitializeCloner()
```

<a id="sym-861059"></a>

## UCEClonerComponent::OnLevelLoaded

Plugins/VirtualProduction/ClonerEffector/Source/ClonerEffector/Private/Cloner/CEClonerComponent.cpp, строка 586 · function

```
void UCEClonerComponent::OnLevelLoaded(ULevel * InLevel,UWorld * InWorld)
```

AST · строки 586–598

```
588 Объявляет — const ULevel* Level = GetComponentLevel();
590 Если (!IsValid(Level) || Level != InLevel)
592   Завершает вызов без значения
595 Вызывает FWorldDelegates::LevelAddedToWorld.RemoveAll(this)
597 Вызывает PostInitializeCloner()
```

<a id="sym-861060"></a>

## UCEClonerComponent::PostInitializeCloner

Plugins/VirtualProduction/ClonerEffector/Source/ClonerEffector/Private/Cloner/CEClonerComponent.cpp, строка 600 · function

```
void UCEClonerComponent::PostInitializeCloner()
```

AST · строки 600–605

```
603 Вызывает RegisterTicker()
604 Вызывает OnClonerInitializedDelegate.Broadcast(this)
```

<a id="sym-861061"></a>

## UCEClonerComponent::RegisterTicker

Plugins/VirtualProduction/ClonerEffector/Source/ClonerEffector/Private/Cloner/CEClonerComponent.cpp, строка 607 · function

```
void UCEClonerComponent::RegisterTicker()
```

AST · строки 607–617

```
609 Если (!bClonerInitialized)
611   Завершает вызов без значения
615 Вызывает FTSTicker::RemoveTicker(ClonerTickerHandle)
616 Записывает в ClonerTickerHandle значение FTSTicker::GetCoreTicker().AddTicker(FTickerDelegate::CreateUObject(this, &UCEClonerComponent::TickCloner))
```

<a id="sym-861062"></a>

## UCEClonerComponent::CheckResourcesReady

Plugins/VirtualProduction/ClonerEffector/Source/ClonerEffector/Private/Cloner/CEClonerComponent.cpp, строка 619 · function

```
bool UCEClonerComponent::CheckResourcesReady()
```

AST · строки 619–648

```
621 Объявляет — const ULevel* Level = GetComponentLevel();
624 Если (!IsValid(Level) || Level->HasAnyInternalFlags(EInternalObjectFlags_AsyncLoading))
626   Возвращает false
630 Если (!ClonerTree.IsCacheAvailable(/** AllowInvalid */true))
632   Возвращает false
636 Перебор — for (const TObjectPtr<UCEClonerLayoutBase>& Layout : LayoutInstances)
638   Если (Layout && Layout->GetLayoutName() == LayoutName)
640     Если (Layout->GetSystem() && Layout->GetSystem()->HasAnyInternalFlags(EInternalObjectFlags_AsyncLoading))
642       Возвращает false
647 Возвращает true
```

<a id="sym-861063"></a>

## UCEClonerComponent::TickCloner

Plugins/VirtualProduction/ClonerEffector/Source/ClonerEffector/Private/Cloner/CEClonerComponent.cpp, строка 650 · function

```
bool UCEClonerComponent::TickCloner(float InDelta)
```

AST · строки 650–706

```
652 Если (!bClonerInitialized)
654   Возвращает false
657 Если (!bClonerResourcesReady)
659   Если (!CheckResourcesReady())
661     Возвращает true
664   Вызывает OnEnabledChanged()
665   Записывает в bClonerResourcesReady значение true
666   Ветка препроцессора — #if WITH_EDITOR
669     Перебор — for (const FCEClonerAttachmentRootItem& RootItem : ClonerTree.RootItemAttachments)
671       Вызывает UE::ClonerEffector::Private::SanitizeBakedMeshBounds(RootItem.MergedBakedMesh.Get())
676 Если (bEnabled)
679   Вызывает ClonerTree.UpdateAttachments()
680   Вызывает UpdateClonerRenderState()
683   Если (ActiveLayout && ActiveLayout->IsLayoutDirty())
685     Вызывает ActiveLayout->UpdateLayoutParameters()
689   Перебор — for (const TObjectPtr<UCEClonerExtensionBase>& ActiveExtension : ActiveExtensions)
691     Если (ActiveExtension && ActiveExtension->IsExtensionDirty())
693       Вызывает ActiveExtension->UpdateExtensionParameters()
698   Если (bNeedsRefresh)
700     Записывает в bNeedsRefresh значение false
701     Вызывает RequestClonerUpdate(/**Immediate*/true)
705 Возвращает true
```

<a id="sym-861064"></a>

## UCEClonerComponent::SetEnabled

Plugins/VirtualProduction/ClonerEffector/Source/ClonerEffector/Private/Cloner/CEClonerComponent.cpp, строка 708 · function

```
void UCEClonerComponent::SetEnabled(bool bInEnable)
```

AST · строки 708–717

```
710 Если (bInEnable == bEnabled)
712   Завершает вызов без значения
715 Записывает в bEnabled значение bInEnable
716 Вызывает OnEnabledChanged()
```

<a id="sym-861065"></a>

## UCEClonerComponent::SetSeed

Plugins/VirtualProduction/ClonerEffector/Source/ClonerEffector/Private/Cloner/CEClonerComponent.cpp, строка 719 · function

```
void UCEClonerComponent::SetSeed(int32 InSeed)
```

AST · строки 719–728

```
721 Если (InSeed == Seed)
723   Завершает вызов без значения
726 Записывает в Seed значение InSeed
727 Вызывает OnSeedChanged()
```

<a id="sym-861066"></a>

## UCEClonerComponent::SetColor

Plugins/VirtualProduction/ClonerEffector/Source/ClonerEffector/Private/Cloner/CEClonerComponent.cpp, строка 730 · function

```
void UCEClonerComponent::SetColor(const FLinearColor & InColor)
```

AST · строки 730–739

```
732 Если (InColor.Equals(Color))
734   Завершает вызов без значения
737 Записывает в Color значение InColor
738 Вызывает OnColorChanged()
```

<a id="sym-861067"></a>

## UCEClonerComponent::SetGlobalScale

Plugins/VirtualProduction/ClonerEffector/Source/ClonerEffector/Private/Cloner/CEClonerComponent.cpp, строка 741 · function

```
void UCEClonerComponent::SetGlobalScale(const FVector & InScale)
```

AST · строки 741–750

```
743 Если (GlobalScale.Equals(InScale))
745   Завершает вызов без значения
748 Записывает в GlobalScale значение InScale.ComponentMax(FVector(UE_KINDA_SMALL_NUMBER))
748 Операция — ;
749 Вызывает OnGlobalScaleChanged()
```

<a id="sym-861068"></a>

## UCEClonerComponent::SetGlobalRotation

Plugins/VirtualProduction/ClonerEffector/Source/ClonerEffector/Private/Cloner/CEClonerComponent.cpp, строка 752 · function

```
void UCEClonerComponent::SetGlobalRotation(const FRotator & InRotation)
```

AST · строки 752–761

```
754 Если (GlobalRotation.Equals(InRotation))
756   Завершает вызов без значения
759 Записывает в GlobalRotation значение InRotation
760 Вызывает OnGlobalRotationChanged()
```

<a id="sym-861069"></a>

## UCEClonerComponent::SetLayoutName

Plugins/VirtualProduction/ClonerEffector/Source/ClonerEffector/Private/Cloner/CEClonerComponent.cpp, строка 763 · function

```
void UCEClonerComponent::SetLayoutName(FName InLayoutName)
```

AST · строки 763–778

```
765 Если (LayoutName == InLayoutName)
767   Завершает вызов без значения
770 Объявляет — const TArray<FName> LayoutNames = GetClonerLayoutNames();
771 Если (!LayoutNames.Contains(InLayoutName))
773   Завершает вызов без значения
776 Записывает в LayoutName значение InLayoutName
777 Вызывает OnLayoutNameChanged()
```

<a id="sym-861070"></a>

## UCEClonerComponent::SetLayoutClass

Plugins/VirtualProduction/ClonerEffector/Source/ClonerEffector/Private/Cloner/CEClonerComponent.cpp, строка 780 · function

```
void UCEClonerComponent::SetLayoutClass(TSubclassOf<UCEClonerLayoutBase> InLayoutClass)
```

AST · строки 780–796

```
782 Если (!InLayoutClass.Get())
784   Завершает вызов без значения
787 Если (const UCEClonerSubsystem* ClonerSubsystem = UCEClonerSubsystem::Get())
789   Объявляет — const FName NewLayoutName = ClonerSubsystem->FindLayoutName(InLayoutClass);
791   Если (!NewLayoutName.IsNone())
793     Вызывает SetLayoutName(NewLayoutName)
```

<a id="sym-861071"></a>

## UCEClonerComponent::GetLayoutClass

Plugins/VirtualProduction/ClonerEffector/Source/ClonerEffector/Private/Cloner/CEClonerComponent.cpp, строка 798 · function

```
TSubclassOf<UCEClonerLayoutBase> UCEClonerComponent::GetLayoutClass() const
```

AST · строки 798–801

```
800 Возвращает ActiveLayout ? ActiveLayout->GetClass() : nullptr
```

<a id="sym-861072"></a>

## UCEClonerComponent::SetTreeBehaviorName

Plugins/VirtualProduction/ClonerEffector/Source/ClonerEffector/Private/Cloner/CEClonerComponent.cpp, строка 804 · function

```
void UCEClonerComponent::SetTreeBehaviorName(FName InBehaviorName)
```

AST · строки 804–819

```
806 Если (TreeBehaviorName == InBehaviorName)
808   Завершает вызов без значения
811 Объявляет — const TArray<FName> BehaviorNames = GetClonerTreeBehaviorNames();
812 Если (!BehaviorNames.Contains(InBehaviorName))
814   Завершает вызов без значения
817 Записывает в TreeBehaviorName значение InBehaviorName
818 Вызывает OnTreeBehaviorNameChanged()
```

<a id="sym-861073"></a>

## UCEClonerComponent::SetVisualizerSpriteVisible

Plugins/VirtualProduction/ClonerEffector/Source/ClonerEffector/Private/Cloner/CEClonerComponent.cpp, строка 821 · function

```
void UCEClonerComponent::SetVisualizerSpriteVisible(bool bInVisible)
```

AST · строки 821–830

```
823 Если (bVisualizerSpriteVisible == bInVisible)
825   Завершает вызов без значения
828 Записывает в bVisualizerSpriteVisible значение bInVisible
829 Вызывает OnVisualizerSpriteVisibleChanged()
```

<a id="sym-861074"></a>

## UCEClonerComponent::GetMeshCount

Plugins/VirtualProduction/ClonerEffector/Source/ClonerEffector/Private/Cloner/CEClonerComponent.cpp, строка 833 · function

```
int32 UCEClonerComponent::GetMeshCount() const
```

AST · строки 833–840

```
835 Если (const UNiagaraDataInterfaceArrayMesh* const MeshArrayDI = UE::ClonerEffector::FindMeshArrayDataInterface(const_cast<UCEClonerComponent*>(this)))
837   Возвращает MeshArrayDI->MeshData.Num()
839 Возвращает 0
```

<a id="sym-861075"></a>

## UCEClonerComponent::GetAttachmentCount

Plugins/VirtualProduction/ClonerEffector/Source/ClonerEffector/Private/Cloner/CEClonerComponent.cpp, строка 842 · function

```
int32 UCEClonerComponent::GetAttachmentCount() const
```

Возвращает результат ClonerTree.ItemAttachmentMap.Num без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 842–845

```
844 Возвращает ClonerTree.ItemAttachmentMap.Num()
```

<a id="sym-861076"></a>

## UCEClonerComponent::ForceUpdateCloner

Plugins/VirtualProduction/ClonerEffector/Source/ClonerEffector/Private/Cloner/CEClonerComponent.cpp, строка 848 · function

```
void UCEClonerComponent::ForceUpdateCloner()
```

AST · строки 848–854

```
850 Вызывает ClonerTree.MarkAttachmentOutdated()
851 Вызывает ClonerTree.UpdateAttachments()
852 Вызывает UpdateClonerRenderState()
853 Вызывает OnLayoutNameChanged()
```

<a id="sym-861077"></a>

## UCEClonerComponent::OpenClonerSettings

Plugins/VirtualProduction/ClonerEffector/Source/ClonerEffector/Private/Cloner/CEClonerComponent.cpp, строка 856 · function

```
void UCEClonerComponent::OpenClonerSettings()
```

AST · строки 856–862

```
858 Если (const UCEClonerEffectorSettings* ClonerSettings = GetDefault<UCEClonerEffectorSettings>())
860   Вызывает ClonerSettings->OpenEditorSettingsWindow()
```

<a id="sym-861078"></a>

## UCEClonerComponent::CreateDefaultActorAttached

Plugins/VirtualProduction/ClonerEffector/Source/ClonerEffector/Private/Cloner/CEClonerComponent.cpp, строка 864 · function

```
void UCEClonerComponent::CreateDefaultActorAttached()
```

AST · строки 864–926

```
866 Объявляет — const UCEClonerEffectorSettings* ClonerEffectorSettings = GetDefault<UCEClonerEffectorSettings>();
867 Если (!ClonerEffectorSettings || !ClonerEffectorSettings->GetSpawnDefaultActorAttached())
869   Завершает вызов без значения
873 Объявляет — UWorld* World = GetWorld();
874 Объявляет — AActor* Owner = GetOwner();
876 Если (!IsValid(World) || !IsValid(Owner) || Owner->bIsEditorPreviewActor)
880   Завершает вызов без значения
884 Объявляет — TArray<AActor*> AttachedActors;
885 Объявляет — constexpr bool bReset = true;
886 Объявляет — constexpr bool bRecursive = false;
887 Вызывает Owner->GetAttachedActors(AttachedActors, bReset, bRecursive)
889 Если (!AttachedActors.IsEmpty())
891   Завершает вызов без значения
894 Объявляет — UStaticMesh* DefaultStaticMesh = ClonerEffectorSettings->GetDefaultStaticMesh();
895 Объявляет — UMaterialInterface* DefaultMaterial = ClonerEffectorSettings->GetDefaultMaterial();
897 Если (!DefaultStaticMesh || !DefaultMaterial)
899   Завершает вызов без значения
902 Объявляет — FScopedTransaction Transaction(LOCTEXT("CreateDefaultActorAttached", "Create cloner default actor attached"), !GIsTransacting);
904 Вызывает Modify()
907 Объявляет — FActorSpawnParameters SpawnParameters;
908 Записывает в SpawnParameters.OverrideLevel значение Owner->GetLevel()
909 Записывает в SpawnParameters.ObjectFlags значение GetFlags() | RF_Transactional
910 Записывает в SpawnParameters.bTemporaryEditorActor значение false
912 Объявляет — const FVector ClonerLocation = GetComponentLocation();
913 Объявляет — const FRotator ClonerRotation = FRotator::ZeroRotator;
915 Если (AStaticMeshActor* DefaultActorAttached = World->SpawnActor<AStaticMeshActor>(ClonerLocation, ClonerRotation, SpawnParameters))
917   Объявляет — UStaticMeshComponent* StaticMeshComponent = DefaultActorAttached->GetStaticMeshComponent();
918   Вызывает StaticMeshComponent->SetStaticMesh(DefaultStaticMesh)
919   Вызывает StaticMeshComponent->SetMaterial(0, DefaultMaterial)
921   Вызывает DefaultActorAttached->SetMobility(EComponentMobility::Movable)
922   Вызывает DefaultActorAttached->AttachToActor(GetOwner(), FAttachmentTransformRules::KeepWorldTransform)
924   Вызывает FActorLabelUtilities::SetActorLabelUnique(DefaultActorAttached, TEXT("DefaultClone"))
```

<a id="sym-861079"></a>

## UCEClonerComponent::ConvertToStaticMesh

Plugins/VirtualProduction/ClonerEffector/Source/ClonerEffector/Private/Cloner/CEClonerComponent.cpp, строка 928 · function

```
void UCEClonerComponent::ConvertToStaticMesh()
```

AST с фрагментами · строки 928–946

```
930 Если (!IsValid(this) || !bEnabled)
932   Завершает вызов без значения
935 Объявляет — FScopedSlowTask SlowTask(0.0f, LOCTEXT("ConvertToStaticMesh", "Converting cloner to static mesh"));
936 Вызывает SlowTask.MakeDialog()
938 Если (UE::ClonerEffector::Conversion::ConvertClonerToStaticMesh(this))
940   Вызывает UE_LOGF(LogCECloner, Log, "%ls : ConvertToStaticMesh Completed", *GetOwner()->GetActorNameOrLabel())
942 Иначе
944   Вызывает UE_LOGF(LogCECloner, Warning, "%ls : ConvertToStaticMesh Failed", *GetOwner()->GetActorNameOrLabel())
```

<a id="sym-861080"></a>

## UCEClonerComponent::ConvertToDynamicMesh

Plugins/VirtualProduction/ClonerEffector/Source/ClonerEffector/Private/Cloner/CEClonerComponent.cpp, строка 948 · function

```
void UCEClonerComponent::ConvertToDynamicMesh()
```

AST с фрагментами · строки 948–966

```
950 Если (!IsValid(this) || !bEnabled)
952   Завершает вызов без значения
955 Объявляет — FScopedSlowTask SlowTask(0.0f, LOCTEXT("ConvertToDynamicMesh", "Converting cloner to dynamic mesh"));
956 Вызывает SlowTask.MakeDialog()
958 Если (UE::ClonerEffector::Conversion::ConvertClonerToDynamicMesh(this))
960   Вызывает UE_LOGF(LogCECloner, Log, "%ls : ConvertToDynamicMesh Completed", *GetOwner()->GetActorNameOrLabel())
962 Иначе
964   Вызывает UE_LOGF(LogCECloner, Warning, "%ls : ConvertToDynamicMesh Failed", *GetOwner()->GetActorNameOrLabel())
```

<a id="sym-861081"></a>

## UCEClonerComponent::ConvertToStaticMeshes

Plugins/VirtualProduction/ClonerEffector/Source/ClonerEffector/Private/Cloner/CEClonerComponent.cpp, строка 968 · function

```
void UCEClonerComponent::ConvertToStaticMeshes()
```

AST с фрагментами · строки 968–986

```
970 Если (!IsValid(this) || !bEnabled)
972   Завершает вызов без значения
975 Объявляет — FScopedSlowTask SlowTask(0.0f, LOCTEXT("ConvertToStaticMeshes", "Converting cloner to static meshes"));
976 Вызывает SlowTask.MakeDialog()
978 Если (!UE::ClonerEffector::Conversion::ConvertClonerToStaticMeshes(this).IsEmpty())
980   Вызывает UE_LOGF(LogCECloner, Log, "%ls : ConvertToStaticMeshes Completed", *GetOwner()->GetActorNameOrLabel())
982 Иначе
984   Вызывает UE_LOGF(LogCECloner, Warning, "%ls : ConvertToStaticMeshes Failed", *GetOwner()->GetActorNameOrLabel())
```

<a id="sym-861082"></a>

## UCEClonerComponent::ConvertToDynamicMeshes

Plugins/VirtualProduction/ClonerEffector/Source/ClonerEffector/Private/Cloner/CEClonerComponent.cpp, строка 988 · function

```
void UCEClonerComponent::ConvertToDynamicMeshes()
```

AST с фрагментами · строки 988–1006

```
990 Если (!IsValid(this) || !bEnabled)
992   Завершает вызов без значения
995 Объявляет — FScopedSlowTask SlowTask(0.0f, LOCTEXT("ConvertToDynamicMeshes", "Converting cloner to dynamic meshes"));
996 Вызывает SlowTask.MakeDialog()
998 Если (!UE::ClonerEffector::Conversion::ConvertClonerToDynamicMeshes(this).IsEmpty())
1000   Вызывает UE_LOGF(LogCECloner, Log, "%ls : ConvertToDynamicMeshes Completed", *GetOwner()->GetActorNameOrLabel())
1002 Иначе
1004   Вызывает UE_LOGF(LogCECloner, Warning, "%ls : ConvertToDynamicMeshes Failed", *GetOwner()->GetActorNameOrLabel())
```

<a id="sym-861083"></a>

## UCEClonerComponent::ConvertToInstancedStaticMeshes

Plugins/VirtualProduction/ClonerEffector/Source/ClonerEffector/Private/Cloner/CEClonerComponent.cpp, строка 1008 · function

```
void UCEClonerComponent::ConvertToInstancedStaticMeshes()
```

AST с фрагментами · строки 1008–1026

```
1010 Если (!IsValid(this) || !bEnabled)
1012   Завершает вызов без значения
1015 Объявляет — FScopedSlowTask SlowTask(0.0f, LOCTEXT("ConvertToInstancedStaticMeshes", "Converting cloner to instanced static meshes"));
1016 Вызывает SlowTask.MakeDialog()
1018 Если (!UE::ClonerEffector::Conversion::ConvertClonerToInstancedStaticMeshes(this).IsEmpty())
1020   Вызывает UE_LOGF(LogCECloner, Log, "%ls : ConvertToInstancedStaticMeshes Completed", *GetOwner()->GetActorNameOrLabel())
1022 Иначе
1024   Вызывает UE_LOGF(LogCECloner, Warning, "%ls : ConvertToInstancedStaticMeshes Failed", *GetOwner()->GetActorNameOrLabel())
```

<a id="sym-861084"></a>

## UCEClonerComponent::RequestClonerUpdate

Plugins/VirtualProduction/ClonerEffector/Source/ClonerEffector/Private/Cloner/CEClonerComponent.cpp, строка 1029 · function

```
void UCEClonerComponent::RequestClonerUpdate(bool bInImmediate)
```

AST · строки 1029–1047

```
1031 Если (!bEnabled)
1033   Завершает вызов без значения
1036 Если (bInImmediate)
1038   Записывает в bNeedsRefresh значение false
1040   Объявляет — FNiagaraUserRedirectionParameterStore& UserParameterStore = GetOverrideParameters();
1041   Вызывает UserParameterStore.PostGenericEditChange()
1043 Иначе
1045   Записывает в bNeedsRefresh значение true
```

<a id="sym-861085"></a>

## UCEClonerComponent::OnEnabledChanged

Plugins/VirtualProduction/ClonerEffector/Source/ClonerEffector/Private/Cloner/CEClonerComponent.cpp, строка 1049 · function

```
void UCEClonerComponent::OnEnabledChanged()
```

AST · строки 1049–1059

```
1051 Если (bEnabled)
1053   Вызывает OnClonerEnabled()
1055 Иначе
1057   Вызывает OnClonerDisabled()
```

<a id="sym-861086"></a>

## UCEClonerComponent::OnClonerEnabled

Plugins/VirtualProduction/ClonerEffector/Source/ClonerEffector/Private/Cloner/CEClonerComponent.cpp, строка 1061 · function

```
void UCEClonerComponent::OnClonerEnabled()
```

AST · строки 1061–1069

```
1063 Перебор — for (const TObjectPtr<UCEClonerExtensionBase>& ActiveExtension : ActiveExtensions)
1065   Вызывает ActiveExtension->ActivateExtension()
1068 Вызывает OnLayoutNameChanged()
```

<a id="sym-861087"></a>

## UCEClonerComponent::OnClonerDisabled

Plugins/VirtualProduction/ClonerEffector/Source/ClonerEffector/Private/Cloner/CEClonerComponent.cpp, строка 1071 · function

```
void UCEClonerComponent::OnClonerDisabled()
```

AST · строки 1071–1080

```
1073 Перебор — for (const TObjectPtr<UCEClonerExtensionBase>& ActiveExtension : ActiveExtensions)
1075   Вызывает ActiveExtension->DeactivateExtension()
1078 Вызывает DeactivateImmediate()
1079 Вызывает SetAsset(nullptr)
```

<a id="sym-861088"></a>

## UCEClonerComponent::OnClonerSetEnabled

Plugins/VirtualProduction/ClonerEffector/Source/ClonerEffector/Private/Cloner/CEClonerComponent.cpp, строка 1082 · function

```
void UCEClonerComponent::OnClonerSetEnabled(const UWorld * InWorld,bool bInEnabled,bool bInTransact)
```

AST · строки 1082–1095

```
1084 Если (GetWorld() == InWorld)
1086   Ветка препроцессора — #if WITH_EDITOR
1087     Если (bInTransact)
1089       Вызывает Modify()
1093   Вызывает SetEnabled(bInEnabled)
```

<a id="sym-861089"></a>

## UCEClonerComponent::OnSeedChanged

Plugins/VirtualProduction/ClonerEffector/Source/ClonerEffector/Private/Cloner/CEClonerComponent.cpp, строка 1097 · function

```
void UCEClonerComponent::OnSeedChanged()
```

AST · строки 1097–1107

```
1099 Если (!bEnabled)
1101   Завершает вызов без значения
1104 Вызывает SetRandomSeedOffset(Seed)
1106 Вызывает RequestClonerUpdate()
```

<a id="sym-861090"></a>

## UCEClonerComponent::OnColorChanged

Plugins/VirtualProduction/ClonerEffector/Source/ClonerEffector/Private/Cloner/CEClonerComponent.cpp, строка 1109 · function

```
void UCEClonerComponent::OnColorChanged()
```

AST · строки 1109–1112

```
1111 Вызывает SetColorParameter(TEXT("EffectorDefaultColor"), Color)
```

<a id="sym-861091"></a>

## UCEClonerComponent::OnGlobalScaleChanged

Plugins/VirtualProduction/ClonerEffector/Source/ClonerEffector/Private/Cloner/CEClonerComponent.cpp, строка 1114 · function

```
void UCEClonerComponent::OnGlobalScaleChanged()
```

AST · строки 1114–1118

```
1116 Записывает в GlobalScale значение GlobalScale.ComponentMax(FVector(UE_KINDA_SMALL_NUMBER))
1117 Записывает в ClonerTree.bItemAttachmentsDirty значение true
```

<a id="sym-861092"></a>

## UCEClonerComponent::OnGlobalRotationChanged

Plugins/VirtualProduction/ClonerEffector/Source/ClonerEffector/Private/Cloner/CEClonerComponent.cpp, строка 1120 · function

```
void UCEClonerComponent::OnGlobalRotationChanged()
```

Выполняет присваивание ClonerTree.bItemAttachmentsDirty из true. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 1120–1123

```
1122 Записывает в ClonerTree.bItemAttachmentsDirty значение true
```

<a id="sym-861093"></a>

## UCEClonerComponent::OnTreeBehaviorNameChanged

Plugins/VirtualProduction/ClonerEffector/Source/ClonerEffector/Private/Cloner/CEClonerComponent.cpp, строка 1125 · function

```
void UCEClonerComponent::OnTreeBehaviorNameChanged()
```

AST · строки 1125–1142

```
1127 Объявляет — const TArray<FName> BehaviorNames = GetClonerTreeBehaviorNames();
1130 Если (!BehaviorNames.Contains(TreeBehaviorName) && !BehaviorNames.IsEmpty())
1132   Записывает в TreeBehaviorName значение BehaviorNames[0]
1135 Если (const UCEClonerSubsystem* ClonerSubsystem = UCEClonerSubsystem::Get())
1137   Если (const TSharedPtr<ICEClonerAttachmentTreeBehavior> TreeBehavior = ClonerSubsystem->CreateAttachmentTreeBehavior(TreeBehaviorName))
1139     Вызывает ClonerTree.SetBehaviorImplementation(TreeBehavior.ToSharedRef())
```

<a id="sym-861094"></a>

## UCEClonerComponent::OnLayoutNameChanged

Plugins/VirtualProduction/ClonerEffector/Source/ClonerEffector/Private/Cloner/CEClonerComponent.cpp, строка 1144 · function

```
void UCEClonerComponent::OnLayoutNameChanged()
```

AST · строки 1144–1163

```
1146 Если (!bEnabled)
1148   Завершает вызов без значения
1151 Объявляет — const TArray<FName> LayoutNames = GetClonerLayoutNames();
1154 Если (!LayoutNames.Contains(LayoutName) && !LayoutNames.IsEmpty())
1156   Записывает в LayoutName значение LayoutNames[0]
1159 Объявляет — UCEClonerLayoutBase* NewActiveLayout = FindOrAddLayout(LayoutName);
1162 Вызывает SetClonerActiveLayout(NewActiveLayout)
```

<a id="sym-861095"></a>

## UCEClonerComponent::OnVisualizerSpriteVisibleChanged

Plugins/VirtualProduction/ClonerEffector/Source/ClonerEffector/Private/Cloner/CEClonerComponent.cpp, строка 1166 · function

```
void UCEClonerComponent::OnVisualizerSpriteVisibleChanged()
```

AST · строки 1166–1185

```
1168 Если (GetWorld() != nullptr)
1170   Если (UTexture2D* SpriteTexture = LoadObject<UTexture2D>(nullptr, SpriteTexturePath))
1172     Вызывает CreateSpriteComponent(SpriteTexture)
1174     Если (SpriteComponent)
1176       Если (SpriteComponent->Sprite != SpriteTexture)
1178         Вызывает SpriteComponent->SetSprite(SpriteTexture)
1181       Вызывает SpriteComponent->SetVisibility(bVisualizerSpriteVisible, /** PropagateToChildren */false)
```

<a id="sym-861096"></a>

## UCEClonerComponent::OnTreeItemAttached

Plugins/VirtualProduction/ClonerEffector/Source/ClonerEffector/Private/Cloner/CEClonerComponent.cpp, строка 1188 · function

```
void UCEClonerComponent::OnTreeItemAttached(AActor * InActor,FCEClonerAttachmentItem & InItem)
```

AST · строки 1188–1195

```
1190 Если (InActor)
1192   Вызывает UE::ClonerEffector::Utilities::SetActorVisibility(InActor, /** Visible */false)
1193   Вызывает OnClonerActorAttachedDelegate.Broadcast(this, InActor)
```

<a id="sym-861097"></a>

## UCEClonerComponent::OnTreeItemDetached

Plugins/VirtualProduction/ClonerEffector/Source/ClonerEffector/Private/Cloner/CEClonerComponent.cpp, строка 1197 · function

```
void UCEClonerComponent::OnTreeItemDetached(AActor * InActor,FCEClonerAttachmentItem & InItem)
```

AST · строки 1197–1204

```
1199 Если (InActor)
1201   Вызывает UE::ClonerEffector::Utilities::SetActorVisibility(InActor, /** Visible */true)
1202   Вызывает OnClonerActorDetachedDelegate.Broadcast(this, InActor)
```

<a id="sym-861098"></a>

## UCEClonerComponent::FindOrAddLayout

Plugins/VirtualProduction/ClonerEffector/Source/ClonerEffector/Private/Cloner/CEClonerComponent.cpp, строка 1206 · function

```
UCEClonerLayoutBase * UCEClonerComponent::FindOrAddLayout(TSubclassOf<UCEClonerLayoutBase> InClass)
```

AST · строки 1206–1223

```
1208 Объявляет — const UCEClonerSubsystem* Subsystem = UCEClonerSubsystem::Get();
1210 Если (!Subsystem)
1212   Возвращает nullptr
1215 Объявляет — const FName ClassLayoutName = Subsystem->FindLayoutName(InClass);
1217 Если (ClassLayoutName.IsNone())
1219   Возвращает nullptr
1222 Возвращает FindOrAddLayout(ClassLayoutName)
```

<a id="sym-861099"></a>

## UCEClonerComponent::FindOrAddLayout

Plugins/VirtualProduction/ClonerEffector/Source/ClonerEffector/Private/Cloner/CEClonerComponent.cpp, строка 1225 · function

```
UCEClonerLayoutBase * UCEClonerComponent::FindOrAddLayout(FName InLayoutName)
```

AST · строки 1225–1261

```
1227 Если (IsTemplate())
1229   Возвращает nullptr
1232 Объявляет — UCEClonerSubsystem* Subsystem = UCEClonerSubsystem::Get();
1233 Если (!Subsystem)
1235   Возвращает nullptr
1239 Объявляет — UCEClonerLayoutBase* NewActiveLayout = nullptr;
1240 Перебор — for (const TObjectPtr<UCEClonerLayoutBase>& LayoutInstance : LayoutInstances)
1242   Если (LayoutInstance && LayoutInstance->GetLayoutName() == InLayoutName)
1244     Записывает в NewActiveLayout значение LayoutInstance
1245     Выходит из ближайшего цикла или switch — break;
1250 Если (!NewActiveLayout)
1252   Записывает в NewActiveLayout значение Subsystem->CreateNewLayout(InLayoutName, this)
1254   Если (NewActiveLayout)
1256     Вызывает LayoutInstances.Add(NewActiveLayout)
1260 Возвращает NewActiveLayout
```

<a id="sym-861100"></a>

## UCEClonerComponent::FindOrAddExtension

Plugins/VirtualProduction/ClonerEffector/Source/ClonerEffector/Private/Cloner/CEClonerComponent.cpp, строка 1263 · function

```
UCEClonerExtensionBase * UCEClonerComponent::FindOrAddExtension(TSubclassOf<UCEClonerExtensionBase> InClass)
```

AST · строки 1263–1280

```
1265 Объявляет — const UCEClonerSubsystem* Subsystem = UCEClonerSubsystem::Get();
1267 Если (!Subsystem)
1269   Возвращает nullptr
1272 Объявляет — const FName ExtensionName = Subsystem->FindExtensionName(InClass);
1274 Если (ExtensionName.IsNone())
1276   Возвращает nullptr
1279 Возвращает FindOrAddExtension(ExtensionName)
```

<a id="sym-861101"></a>

## UCEClonerComponent::FindOrAddExtension

Plugins/VirtualProduction/ClonerEffector/Source/ClonerEffector/Private/Cloner/CEClonerComponent.cpp, строка 1282 · function

```
UCEClonerExtensionBase * UCEClonerComponent::FindOrAddExtension(FName InExtensionName)
```

AST · строки 1282–1309

```
1285 Объявляет — UCEClonerExtensionBase* NewActiveExtension = nullptr;
1286 Перебор — for (TObjectPtr<UCEClonerExtensionBase>& ExtensionInstance : ExtensionInstances)
1288   Если (ExtensionInstance && ExtensionInstance->GetExtensionName() == InExtensionName)
1290     Записывает в NewActiveExtension значение ExtensionInstance
1291     Выходит из ближайшего цикла или switch — break;
1296 Если (!NewActiveExtension)
1298   Объявляет — UCEClonerSubsystem* Subsystem = UCEClonerSubsystem::Get();
1299   Если (!Subsystem)
1301     Возвращает nullptr
1304   Записывает в NewActiveExtension значение Subsystem->CreateNewExtension(InExtensionName, this)
1305   Вызывает ExtensionInstances.Add(NewActiveExtension)
1308 Возвращает NewActiveExtension
```

<a id="sym-861102"></a>

## UCEClonerComponent::GetClonerLayoutNames

Plugins/VirtualProduction/ClonerEffector/Source/ClonerEffector/Private/Cloner/CEClonerComponent.cpp, строка 1311 · function

```
TArray<FName> UCEClonerComponent::GetClonerLayoutNames() const
```

AST · строки 1311–1321

```
1313 Объявляет — TArray<FName> LayoutNames;
1315 Если (const UCEClonerSubsystem* Subsystem = UCEClonerSubsystem::Get())
1317   Записывает в LayoutNames значение Subsystem->GetLayoutNames().Array()
1320 Возвращает LayoutNames
```

<a id="sym-861103"></a>

## UCEClonerComponent::GetClonerTreeBehaviorNames

Plugins/VirtualProduction/ClonerEffector/Source/ClonerEffector/Private/Cloner/CEClonerComponent.cpp, строка 1323 · function

```
TArray<FName> UCEClonerComponent::GetClonerTreeBehaviorNames() const
```

AST · строки 1323–1333

```
1325 Объявляет — TArray<FName> LayoutNames;
1327 Если (const UCEClonerSubsystem* Subsystem = UCEClonerSubsystem::Get())
1329   Записывает в LayoutNames значение Subsystem->GetAttachmentTreeBehaviorNames()
1332 Возвращает LayoutNames
```

<a id="sym-861104"></a>

## UCEClonerComponent::RefreshClonerMeshes

Plugins/VirtualProduction/ClonerEffector/Source/ClonerEffector/Private/Cloner/CEClonerComponent.cpp, строка 1335 · function

```
void UCEClonerComponent::RefreshClonerMeshes()
```

AST · строки 1335–1341

```
1337 Если (!bClonerMeshesUpdating && !ClonerTree.bItemAttachmentsDirty)
1339   Вызывает UpdateClonerMeshes()
```

<a id="sym-861105"></a>

## UCEClonerComponent::GetExtension

Plugins/VirtualProduction/ClonerEffector/Source/ClonerEffector/Private/Cloner/CEClonerComponent.cpp, строка 1343 · function

```
UCEClonerExtensionBase * UCEClonerComponent::GetExtension(TSubclassOf<UCEClonerExtensionBase> InExtensionClass) const
```

AST · строки 1343–1360

```
1345 Объявляет — const UCEClonerSubsystem* Subsystem = UCEClonerSubsystem::Get();
1347 Если (!Subsystem)
1349   Возвращает nullptr
1352 Объявляет — const FName ExtensionName = Subsystem->FindExtensionName(InExtensionClass.Get());
1354 Если (ExtensionName.IsNone())
1356   Возвращает nullptr
1359 Возвращает GetExtension(ExtensionName)
```

<a id="sym-861106"></a>

## UCEClonerComponent::GetExtension

Plugins/VirtualProduction/ClonerEffector/Source/ClonerEffector/Private/Cloner/CEClonerComponent.cpp, строка 1362 · function

```
UCEClonerExtensionBase * UCEClonerComponent::GetExtension(FName InExtensionName) const
```

AST · строки 1362–1373

```
1364 Перебор — for (const TObjectPtr<UCEClonerExtensionBase>& ExtensionInstance : ExtensionInstances)
1366   Если (ExtensionInstance && ExtensionInstance->GetExtensionName() == InExtensionName)
1368     Возвращает ExtensionInstance
1372 Возвращает nullptr
```

<a id="sym-861107"></a>

## UCEClonerComponent::GetClonerRootActors

Plugins/VirtualProduction/ClonerEffector/Source/ClonerEffector/Private/Cloner/CEClonerComponent.cpp, строка 1375 · function

```
TArray<AActor * > UCEClonerComponent::GetClonerRootActors() const
```

Возвращает результат ClonerTree.GetRootActors без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 1375–1378

```
1377 Возвращает ClonerTree.GetRootActors()
```

<a id="sym-861108"></a>

## UCEClonerComponent::OnActiveLayoutLoaded

Plugins/VirtualProduction/ClonerEffector/Source/ClonerEffector/Private/Cloner/CEClonerComponent.cpp, строка 1380 · function

```
void UCEClonerComponent::OnActiveLayoutLoaded(UCEClonerLayoutBase * InLayout,bool bInSuccess)
```

AST · строки 1380–1400

```
1382 Если (!InLayout)
1384   Завершает вызов без значения
1387 Вызывает InLayout->OnLayoutLoadedDelegate().RemoveAll(this)
1389 Если (!bInSuccess)
1391   Вызывает UE_LOGF(LogCECloner, Warning, "%ls : Cloner layout system failed to load %ls - %ls", *GetOwner()->GetActorNameOrLabel(), *InLayout->GetLayoutName().ToString(), *InLayout->GetLayoutAssetPath())
1392   Завершает вызов без значения
1395 Вызывает UE_LOGF(LogCECloner, Verbose, "%ls : Cloner layout system loaded %ls - %ls", *GetOwner()->GetActorNameOrLabel(), *InLayout->GetLayoutName().ToString(), *InLayout->GetLayoutAssetPath())
1397 Вызывает OnClonerLayoutLoadedDelegate.Broadcast(this, InLayout)
1399 Вызывает ActivateLayout(InLayout)
```

<a id="sym-861109"></a>

## UCEClonerComponent::ActivateLayout

Plugins/VirtualProduction/ClonerEffector/Source/ClonerEffector/Private/Cloner/CEClonerComponent.cpp, строка 1402 · function

```
void UCEClonerComponent::ActivateLayout(UCEClonerLayoutBase * InLayout)
```

AST · строки 1402–1432

```
1405 Если (!InLayout || !InLayout->IsLayoutLoaded())
1407   Завершает вызов без значения
1411 Если (LayoutName != InLayout->GetLayoutName())
1413   Завершает вызов без значения
1417 Если (ActiveLayout && ActiveLayout->IsLayoutActive())
1419   Вызывает ActiveLayout->DeactivateLayout()
1423 Вызывает InLayout->ActivateLayout()
1425 Записывает в ActiveLayout значение InLayout
1427 Вызывает UE_LOGF(LogCECloner, Verbose, "%ls : Cloner layout system changed %ls - %ls", *GetOwner()->GetActorNameOrLabel(), *InLayout->GetLayoutName().ToString(), *InLayout->GetLayoutAssetPath())
1429 Вызывает OnActiveLayoutChanged()
1431 Записывает в ClonerTree.bItemAttachmentsDirty значение true
```

<a id="sym-861110"></a>

## UCEClonerComponent::OnActiveLayoutChanged

Plugins/VirtualProduction/ClonerEffector/Source/ClonerEffector/Private/Cloner/CEClonerComponent.cpp, строка 1434 · function

```
void UCEClonerComponent::OnActiveLayoutChanged()
```

AST · строки 1434–1475

```
1436 Объявляет — UCEClonerLayoutBase* Layout = GetActiveLayout();
1437 Если (!Layout)
1439   Завершает вызов без значения
1442 Вызывает OnSeedChanged()
1443 Вызывает OnColorChanged()
1445 Вызывает Layout->MarkLayoutDirty()
1447 Объявляет — TSet<TObjectPtr<UCEClonerExtensionBase>> PrevActiveExtensions(ActiveExtensions);
1448 Вызывает ActiveExtensions.Empty()
1450 Перебор — for (const TSubclassOf<UCEClonerExtensionBase>& ExtensionClass : Layout->GetSupportedExtensions())
1452   Если (UCEClonerExtensionBase* Extension = FindOrAddExtension(ExtensionClass.Get()))
1454     Если (!PrevActiveExtensions.Contains(Extension))
1456       Вызывает Extension->ActivateExtension()
1459     Вызывает Extension->MarkExtensionDirty()
1461     Вызывает ActiveExtensions.Add(Extension)
1462     Вызывает PrevActiveExtensions.Remove(Extension)
1466 Перебор — for (const TObjectPtr<UCEClonerExtensionBase>& InactiveExtension : PrevActiveExtensions)
1468   Вызывает InactiveExtension->DeactivateExtension()
1471 Вызывает Algo::StableSort(ActiveExtensions, [](const TObjectPtr<UCEClonerExtensionBase>& InExtensionA, const TObjectPtr<UCEClonerExtensionBase>& InExtensionB) { return InExtensionA->GetExtensionPriority() > InExtensionB->GetExtensionPriority(); })
```

<a id="sym-861111"></a>

## UCEClonerComponent::OnActiveLayoutChanged::__anon1efb1c1e0202

Plugins/VirtualProduction/ClonerEffector/Source/ClonerEffector/Private/Cloner/CEClonerComponent.cpp, строка 1472 · function

```
UCEClonerComponent::OnActiveLayoutChanged::__anon1efb1c1e0202(const TObjectPtr<UCEClonerExtensionBase>& InExtensionA, const TObjectPtr<UCEClonerExtensionBase>& InExtensionB)
```

Лямбда AST · строки 1472–1474

```
1471 Захват лямбды — []
1473 Возвращает InExtensionA->GetExtensionPriority() > InExtensionB->GetExtensionPriority()
```

<a id="sym-861112"></a>

## UCEClonerComponent::UpdateClonerMeshes

Plugins/VirtualProduction/ClonerEffector/Source/ClonerEffector/Private/Cloner/CEClonerComponent.cpp, строка 1477 · function

```
void UCEClonerComponent::UpdateClonerMeshes()
```

AST · строки 1477–1578

```
1479 Объявляет — const AActor* ClonerActor = GetOwner();
1481 Если (!ClonerActor)
1483   Завершает вызов без значения
1486 Объявляет — const UNiagaraDataInterfaceArrayMesh* const MeshArrayDI = UE::ClonerEffector::FindMeshArrayDataInterface(this);
1487 Если (!MeshArrayDI)
1489   Завершает вызов без значения
1492 Объявляет — UNiagaraSystem* ActiveSystem = GetAsset();
1494 Если (!ActiveSystem || !ActiveLayout)
1496   Завершает вызов без значения
1499 Если (ActiveLayout->GetSystem() != ActiveSystem)
1501   Вызывает UE_LOGF(LogCECloner, Warning, "%ls : Invalid system for cloner layout", *ClonerActor->GetActorNameOrLabel())
1502   Завершает вызов без значения
1505 Объявляет — UNiagaraMeshRendererProperties* MeshRenderer = ActiveLayout->GetMeshRenderer();
1507 Если (!MeshRenderer)
1509   Вызывает UE_LOGF(LogCECloner, Warning, "%ls : Invalid mesh renderer for cloner system", *ClonerActor->GetActorNameOrLabel())
1510   Завершает вызов без значения
1513 Объявляет — TArray<FNiagaraMeshRendererMeshPropertiesBase> MeshData = MeshArrayDI->MeshData;
1514 Объявляет — bool bMeshChanged = MeshData.Num() != ClonerTree.RootItemAttachments.Num();
1516 Если (ClonerTree.bItemAttachmentsDirty)
1519   Вызывает MeshData.SetNum(ClonerTree.RootItemAttachments.Num())
1522   Перебор — for (TConstEnumerateRef<FCEClonerAttachmentRootItem> RootItem : EnumerateRange(ClonerTree.RootItemAttachments))
1524     Объявляет — FNiagaraMeshRendererMeshPropertiesBase& MeshProperties = MeshData[RootItem.GetIndex()];
1526     Объявляет — UStaticMesh* TargetStaticMesh = RootItem->MergedBakedMesh.Get();
1527     Если (TargetStaticMesh && TargetStaticMesh->GetNumTriangles(0) <= 0)
1529       Записывает в TargetStaticMesh значение nullptr
1531     Записывает в bMeshChanged значение bMeshChanged || MeshProperties.Mesh != TargetStaticMesh
1532     Записывает в MeshProperties.Mesh значение TargetStaticMesh
1534     Если (const AActor* RootActor = RootItem->RootActor.Get())
1536       Если (const USceneComponent* SceneComponent = RootActor->GetRootComponent())
1538         Объявляет — const FRotator TargetRotation = GlobalRotation + SceneComponent->GetRelativeRotation();
1539         Объявляет — const FVector TargetScale = GlobalScale * SceneComponent->GetRelativeScale3D();
1541         Записывает в bMeshChanged значение bMeshChanged || !MeshProperties.Rotation.Equals(TargetRotation) || !MeshProperties.Scale.Equals(TargetScale)
1545         Записывает в MeshProperties.Rotation значение TargetRotation
1546         Записывает в MeshProperties.Scale значение TargetScale
1551   Записывает в ClonerTree.bItemAttachmentsDirty значение !ClonerTree.DirtyItemAttachments.IsEmpty()
1554 Перебор — for (const TObjectPtr<UCEClonerExtensionBase>& ActiveExtension : ActiveExtensions)
1557   Обновляет bMeshChanged операцией |= с ActiveExtension->OnUpdateClonerMeshes(MeshData)
1560 Записывает в bMeshChanged значение bMeshChanged || ClonerTree.RootItemAttachments.Num() != MeshData.Num()
1561 Если (!bMeshChanged)
1563   Завершает вызов без значения
1566 Перебор — for (const TObjectPtr<UCEClonerExtensionBase>& ActiveExtension : ActiveExtensions)
1568   Вызывает ActiveExtension->OnClonerMeshesUpdated()
1571 Вызывает UE_LOGF(LogCECloner, Verbose, "%ls : Cloner mesh updated - %i cached meshes - %i rendered meshes", *ClonerActor->GetActorNameOrLabel(), ClonerTree.RootItemAttachments.Num(), MeshData.Num())
1574 Вызывает SetIntParameter(TEXT("MeshNum"), MeshData.Num())
1576 Вызывает UNiagaraDataInterfaceArrayMesh::SetNiagaraArrayMesh(this, UE::ClonerEffector::MeshArrayName, MeshData)
1577 Вызывает OnClonerMeshUpdatedDelegate.Broadcast(this)
```

<a id="sym-861113"></a>

## UCEClonerComponent::SetClonerActiveLayout

Plugins/VirtualProduction/ClonerEffector/Source/ClonerEffector/Private/Cloner/CEClonerComponent.cpp, строка 1580 · function

```
void UCEClonerComponent::SetClonerActiveLayout(UCEClonerLayoutBase * InLayout)
```

AST · строки 1580–1606

```
1582 Если (!InLayout)
1584   Завершает вызов без значения
1587 Объявляет — const AActor* ClonerActor = GetOwner();
1588 Если (!ClonerActor)
1590   Завершает вызов без значения
1593 Если (!InLayout->IsLayoutLoaded())
1595   Если (!InLayout->OnLayoutLoadedDelegate().IsBoundToObject(this))
1597     Вызывает InLayout->OnLayoutLoadedDelegate().AddUObject(this, &UCEClonerComponent::OnActiveLayoutLoaded)
1600   Вызывает InLayout->LoadLayout()
1602   Завершает вызов без значения
1605 Вызывает ActivateLayout(InLayout)
```

<a id="sym-861114"></a>

## UCEClonerCollisionExtension::UCEClonerCollisionExtension

Plugins/VirtualProduction/ClonerEffector/Source/ClonerEffector/Private/Cloner/Extensions/CEClonerCollisionExtension.cpp, строка 15 · function

```
UCEClonerCollisionExtension::UCEClonerCollisionExtension()
```

AST · строки 15–20

```
16 Инициализирует — : UCEClonerExtensionBase( TEXT("Collisions") , 0 )
20 Пустое тело функции.
```

<a id="sym-861115"></a>

## UCEClonerCollisionExtension::SetSurfaceCollisionEnabled

Plugins/VirtualProduction/ClonerEffector/Source/ClonerEffector/Private/Cloner/Extensions/CEClonerCollisionExtension.cpp, строка 22 · function

```
void UCEClonerCollisionExtension::SetSurfaceCollisionEnabled(bool bInSurfaceCollisionEnabled)
```

AST · строки 22–31

```
24 Если (bSurfaceCollisionEnabled == bInSurfaceCollisionEnabled)
26   Завершает вызов без значения
29 Записывает в bSurfaceCollisionEnabled значение bInSurfaceCollisionEnabled
30 Вызывает MarkExtensionDirty()
```

<a id="sym-861116"></a>

## UCEClonerCollisionExtension::SetParticleCollisionEnabled

Plugins/VirtualProduction/ClonerEffector/Source/ClonerEffector/Private/Cloner/Extensions/CEClonerCollisionExtension.cpp, строка 33 · function

```
void UCEClonerCollisionExtension::SetParticleCollisionEnabled(bool bInParticleCollisionEnabled)
```

AST · строки 33–42

```
35 Если (bParticleCollisionEnabled == bInParticleCollisionEnabled)
37   Завершает вызов без значения
40 Записывает в bParticleCollisionEnabled значение bInParticleCollisionEnabled
41 Вызывает MarkExtensionDirty()
```

<a id="sym-861117"></a>

## UCEClonerCollisionExtension::SetCollisionVelocityEnabled

Plugins/VirtualProduction/ClonerEffector/Source/ClonerEffector/Private/Cloner/Extensions/CEClonerCollisionExtension.cpp, строка 44 · function

```
void UCEClonerCollisionExtension::SetCollisionVelocityEnabled(bool bInCollisionVelocityEnabled)
```

AST · строки 44–53

```
46 Если (bCollisionVelocityEnabled == bInCollisionVelocityEnabled)
48   Завершает вызов без значения
51 Записывает в bCollisionVelocityEnabled значение bInCollisionVelocityEnabled
52 Вызывает MarkExtensionDirty()
```

<a id="sym-861118"></a>

## UCEClonerCollisionExtension::SetCollisionIterations

Plugins/VirtualProduction/ClonerEffector/Source/ClonerEffector/Private/Cloner/Extensions/CEClonerCollisionExtension.cpp, строка 55 · function

```
void UCEClonerCollisionExtension::SetCollisionIterations(int32 InCollisionIterations)
```

AST · строки 55–65

```
57 Записывает в InCollisionIterations значение FMath::Max(InCollisionIterations, 1)
58 Если (CollisionIterations == InCollisionIterations)
60   Завершает вызов без значения
63 Записывает в CollisionIterations значение InCollisionIterations
64 Вызывает MarkExtensionDirty()
```

<a id="sym-861119"></a>

## UCEClonerCollisionExtension::SetCollisionGridResolution

Plugins/VirtualProduction/ClonerEffector/Source/ClonerEffector/Private/Cloner/Extensions/CEClonerCollisionExtension.cpp, строка 67 · function

```
void UCEClonerCollisionExtension::SetCollisionGridResolution(int32 InCollisionGridResolution)
```

AST · строки 67–77

```
69 Записывает в InCollisionGridResolution значение FMath::Max(InCollisionGridResolution, 1)
70 Если (CollisionGridResolution == InCollisionGridResolution)
72   Завершает вызов без значения
75 Записывает в CollisionGridResolution значение InCollisionGridResolution
76 Вызывает MarkExtensionDirty()
```

<a id="sym-861120"></a>

## UCEClonerCollisionExtension::SetCollisionGridSize

Plugins/VirtualProduction/ClonerEffector/Source/ClonerEffector/Private/Cloner/Extensions/CEClonerCollisionExtension.cpp, строка 79 · function

```
void UCEClonerCollisionExtension::SetCollisionGridSize(const FVector & InCollisionGridSize)
```

AST · строки 79–89

```
81 Объявляет — const FVector NewCollisionGridSize = InCollisionGridSize.ComponentMax(FVector::ZeroVector);
82 Если (CollisionGridSize.Equals(NewCollisionGridSize))
84   Завершает вызов без значения
87 Записывает в CollisionGridSize значение NewCollisionGridSize
88 Вызывает MarkExtensionDirty()
```

<a id="sym-861121"></a>

## UCEClonerCollisionExtension::SetCollisionRadiusMode

Plugins/VirtualProduction/ClonerEffector/Source/ClonerEffector/Private/Cloner/Extensions/CEClonerCollisionExtension.cpp, строка 91 · function

```
void UCEClonerCollisionExtension::SetCollisionRadiusMode(ECEClonerCollisionRadiusMode InMode)
```

AST · строки 91–100

```
93 Если (CollisionRadiusMode == InMode)
95   Завершает вызов без значения
98 Записывает в CollisionRadiusMode значение InMode
99 Вызывает MarkExtensionDirty()
```

<a id="sym-861122"></a>

## UCEClonerCollisionExtension::SetMassMin

Plugins/VirtualProduction/ClonerEffector/Source/ClonerEffector/Private/Cloner/Extensions/CEClonerCollisionExtension.cpp, строка 102 · function

```
void UCEClonerCollisionExtension::SetMassMin(float InMassMin)
```

AST · строки 102–112

```
104 Записывает в InMassMin значение FMath::Max(InMassMin, 1)
105 Если (FMath::IsNearlyEqual(MassMin, InMassMin))
107   Завершает вызов без значения
110 Записывает в MassMin значение InMassMin
111 Вызывает MarkExtensionDirty()
```

<a id="sym-861123"></a>

## UCEClonerCollisionExtension::SetMassMax

Plugins/VirtualProduction/ClonerEffector/Source/ClonerEffector/Private/Cloner/Extensions/CEClonerCollisionExtension.cpp, строка 114 · function

```
void UCEClonerCollisionExtension::SetMassMax(float InMassMax)
```

AST · строки 114–124

```
116 Записывает в InMassMax значение FMath::Max(InMassMax, 1)
117 Если (FMath::IsNearlyEqual(MassMax, InMassMax))
119   Завершает вызов без значения
122 Записывает в MassMax значение InMassMax
123 Вызывает MarkExtensionDirty()
```

<a id="sym-861124"></a>

## UCEClonerCollisionExtension::OnExtensionParametersChanged

Plugins/VirtualProduction/ClonerEffector/Source/ClonerEffector/Private/Cloner/Extensions/CEClonerCollisionExtension.cpp, строка 126 · function

```
void UCEClonerCollisionExtension::OnExtensionParametersChanged(UCEClonerComponent * InComponent)
```

AST · строки 126–194

```
128 Вызывает Super::OnExtensionParametersChanged(InComponent)
130 Записывает в MassMin значение FMath::Clamp(MassMin, 1, MassMax)
131 Записывает в MassMax значение FMath::Max(MassMax, MassMin)
133 Вызывает InComponent->SetBoolParameter(TEXT("SurfaceCollisionEnabled"), bSurfaceCollisionEnabled)
134 Вызывает InComponent->SetIntParameter(TEXT("CollisionIterations"), bParticleCollisionEnabled ? CollisionIterations : 0)
135 Вызывает InComponent->SetBoolParameter(TEXT("CollisionVelocityEnabled"), bParticleCollisionEnabled ? bCollisionVelocityEnabled : false)
136 Вызывает InComponent->SetIntParameter(TEXT("CollisionGridResolution"), CollisionGridResolution)
137 Вызывает InComponent->SetVectorParameter(TEXT("CollisionGridSize"), CollisionGridSize)
138 Вызывает InComponent->SetFloatParameter(TEXT("MassMin"), MassMin)
139 Вызывает InComponent->SetFloatParameter(TEXT("MassMax"), MassMax)
142 Вызывает CollisionRadii.SetNum(InComponent->GetMeshCount())
144 Если (const UNiagaraDataInterfaceArrayMesh* const MeshArrayDI = UE::ClonerEffector::FindMeshArrayDataInterface(InComponent))
146   Если (CollisionRadiusMode != ECEClonerCollisionRadiusMode::Manual)
148     Цикл — for (int32 Idx = 0; Idx < CollisionRadii.Num(); Idx++)
150       Объявляет — const FNiagaraMeshRendererMeshPropertiesBase& MeshProperties = MeshArrayDI->MeshData[Idx];
151       Объявляет — FBoxSphereBounds MeshBounds(ForceInitToZero);
152       Объявляет — const FTransform BoundTransform(MeshProperties.Rotation, MeshProperties.PivotOffset, MeshProperties.Scale);
154       Если (MeshProperties.Mesh)
156         Записывает в MeshBounds значение MeshProperties.Mesh->GetBounds().TransformBy(BoundTransform)
159       Выбор ветви — switch (CollisionRadiusMode)
161         Ветка ECEClonerCollisionRadiusMode::MinExtent
162           Записывает в CollisionRadii[Idx] значение MeshBounds.BoxExtent.GetMin()
163           Выходит из ближайшего цикла или switch — break;
164         Ветка ECEClonerCollisionRadiusMode::MaxExtent
165           Записывает в CollisionRadii[Idx] значение MeshBounds.BoxExtent.GetMax()
166           Выходит из ближайшего цикла или switch — break;
167         Ветка default
168         Ветка ECEClonerCollisionRadiusMode::ExtentLength
169           Записывает в CollisionRadii[Idx] значение MeshBounds.SphereRadius
170           Выходит из ближайшего цикла или switch — break;
175   Объявляет — const FNiagaraUserRedirectionParameterStore& ExposedParameters = InComponent->GetOverrideParameters();
177   Объявляет — static const FNiagaraVariable CollisionRadiiVar(FNiagaraTypeDefinition(UNiagaraDataInterfaceArrayFloat::StaticClass()), TEXT("CollisionRadii"));
179   Если (UNiagaraDataInterfaceArrayFloat* CollisionRadiiDI = Cast<UNiagaraDataInterfaceArrayFloat>(ExposedParameters.GetDataInterface(CollisionRadiiVar)))
181     Записывает в CollisionRadiiDI->GetArrayReference() значение CollisionRadii
185 Ветка препроцессора — #if WITH_EDITOR
186   Если (ShouldInitVisualizerComponent(InComponent) && InitVisualizerComponent())
188     Вызывает CollisionVisualizerComponent->SetVisibility(bParticleCollisionEnabled && bPreviewCollisionGrid)
190     Вызывает CollisionVisualizerComponent->SetWorldScale3D(CollisionGridSize / 100.f)
191     Вызывает CollisionVisualizerMaterial->SetScalarParameterValue(TEXT("GridTile"), CollisionGridResolution)
```

<a id="sym-861125"></a>

## UCEClonerCollisionExtension::OnClonerMeshesUpdated

Plugins/VirtualProduction/ClonerEffector/Source/ClonerEffector/Private/Cloner/Extensions/CEClonerCollisionExtension.cpp, строка 196 · function

```
void UCEClonerCollisionExtension::OnClonerMeshesUpdated()
```

AST · строки 196–201

```
198 Вызывает Super::OnClonerMeshesUpdated()
200 Вызывает MarkExtensionDirty()
```

<a id="sym-861126"></a>

## UCEClonerCollisionExtension::OnExtensionDeactivated

Plugins/VirtualProduction/ClonerEffector/Source/ClonerEffector/Private/Cloner/Extensions/CEClonerCollisionExtension.cpp, строка 203 · function

```
void UCEClonerCollisionExtension::OnExtensionDeactivated()
```

AST · строки 203–210

```
205 Вызывает Super::OnExtensionDeactivated()
207 Ветка препроцессора — #if WITH_EDITOR
208   Вызывает DestroyVisualizerComponent()
```

<a id="sym-861127"></a>

## UCEClonerCollisionExtension::ShouldInitVisualizerComponent

Plugins/VirtualProduction/ClonerEffector/Source/ClonerEffector/Private/Cloner/Extensions/CEClonerCollisionExtension.cpp, строка 214 · function

```
bool UCEClonerCollisionExtension::ShouldInitVisualizerComponent(TNotNull<const UCEClonerComponent * > InComponent) const
```

AST · строки 214–218

```
216 Объявляет — const UWorld* World = InComponent->GetWorld();
217 Возвращает World && (World->WorldType == EWorldType::Editor || World->WorldType == EWorldType::EditorPreview)
```

<a id="sym-861128"></a>

## UCEClonerCollisionExtension::InitVisualizerComponent

Plugins/VirtualProduction/ClonerEffector/Source/ClonerEffector/Private/Cloner/Extensions/CEClonerCollisionExtension.cpp, строка 220 · function

```
bool UCEClonerCollisionExtension::InitVisualizerComponent()
```

AST · строки 220–274

```
222 Если (CollisionVisualizerComponent)
224   Возвращает !!CollisionVisualizerMaterial
227 Объявляет — UCEClonerComponent* ClonerComponent = GetClonerComponent();
229 Если (!ClonerComponent)
231   Возвращает false
234 Объявляет — AActor* ClonerActor = ClonerComponent->GetOwner();
236 Если (!ClonerActor)
238   Возвращает false
241 Записывает в CollisionVisualizerComponent значение NewObject<UStaticMeshComponent>( ClonerActor , UStaticMeshComponent::StaticClass() , MakeUniqueObjectName(ClonerActor, UStaticMeshComponent::StaticClass(), TEXT("ClonerCollisionVisualizerComponent")) , RF_Transient)
247 Вызывает CollisionVisualizerComponent->OnComponentCreated()
248 Вызывает CollisionVisualizerComponent->SetupAttachment(ClonerComponent)
249 Вызывает CollisionVisualizerComponent->RegisterComponent()
251 Вызывает CollisionVisualizerComponent->SetIsVisualizationComponent(true)
252 Вызывает CollisionVisualizerComponent->SetHiddenInGame(true)
253 Вызывает CollisionVisualizerComponent->SetCastShadow(false)
254 Вызывает CollisionVisualizerComponent->SetCollisionEnabled(ECollisionEnabled::Type::NoCollision)
257 Если (UStaticMesh* CubeMesh = LoadObject<UStaticMesh>(nullptr, TEXT("/Script/Engine.StaticMesh'/Engine/BasicShapes/Cube.Cube'")))
259   Вызывает CollisionVisualizerComponent->SetStaticMesh(CubeMesh)
263 Если (UMaterialInterface* VisualizerMaterial = LoadObject<UMaterialInterface>(nullptr, TEXT("/Script/Engine.Material'/ClonerEffector/Materials/M_ClonerGrid.M_ClonerGrid'")))
265   Записывает в CollisionVisualizerMaterial значение UMaterialInstanceDynamic::Create( VisualizerMaterial, CollisionVisualizerComponent )
270   Вызывает CollisionVisualizerComponent->SetMaterial(0, CollisionVisualizerMaterial)
273 Возвращает !!CollisionVisualizerMaterial
```

<a id="sym-861129"></a>

## UCEClonerCollisionExtension::DestroyVisualizerComponent

Plugins/VirtualProduction/ClonerEffector/Source/ClonerEffector/Private/Cloner/Extensions/CEClonerCollisionExtension.cpp, строка 276 · function

```
void UCEClonerCollisionExtension::DestroyVisualizerComponent()
```

AST · строки 276–288

```
278 Если (!CollisionVisualizerComponent)
280   Завершает вызов без значения
283 Вызывает CollisionVisualizerComponent->DestroyComponent()
284 Записывает в CollisionVisualizerComponent значение nullptr
286 Вызывает CollisionVisualizerMaterial->MarkAsGarbage()
287 Записывает в CollisionVisualizerMaterial значение nullptr
```

<a id="sym-861130"></a>

## UCEClonerCollisionExtension::PostEditChangeProperty

Plugins/VirtualProduction/ClonerEffector/Source/ClonerEffector/Private/Cloner/Extensions/CEClonerCollisionExtension.cpp, строка 306 · function

```
void UCEClonerCollisionExtension::PostEditChangeProperty(FPropertyChangedEvent & InPropertyChangedEvent)
```

AST · строки 306–311

```
308 Вызывает Super::PostEditChangeProperty(InPropertyChangedEvent)
310 Вызывает PropertyChangeDispatcher.OnPropertyChanged(this, InPropertyChangedEvent)
```

<a id="sym-861131"></a>

## UCEClonerConstraintExtension::UCEClonerConstraintExtension

Plugins/VirtualProduction/ClonerEffector/Source/ClonerEffector/Private/Cloner/Extensions/CEClonerConstraintExtension.cpp, строка 10 · function

```
UCEClonerConstraintExtension::UCEClonerConstraintExtension()
```

AST · строки 10–15

```
11 Инициализирует — : UCEClonerExtensionBase( TEXT("Constraint") , 0 )
15 Пустое тело функции.
```

<a id="sym-861132"></a>

## UCEClonerConstraintExtension::SetConstraint

Plugins/VirtualProduction/ClonerEffector/Source/ClonerEffector/Private/Cloner/Extensions/CEClonerConstraintExtension.cpp, строка 17 · function

```
void UCEClonerConstraintExtension::SetConstraint(ECEClonerGridConstraint InConstraint)
```

AST · строки 17–26

```
19 Если (Constraint == InConstraint)
21   Завершает вызов без значения
24 Записывает в Constraint значение InConstraint
25 Вызывает MarkExtensionDirty()
```

<a id="sym-861133"></a>

## UCEClonerConstraintExtension::SetInvertConstraint

Plugins/VirtualProduction/ClonerEffector/Source/ClonerEffector/Private/Cloner/Extensions/CEClonerConstraintExtension.cpp, строка 28 · function

```
void UCEClonerConstraintExtension::SetInvertConstraint(bool bInInvertConstraint)
```

AST · строки 28–37

```
30 Если (bInvertConstraint == bInInvertConstraint)
32   Завершает вызов без значения
35 Записывает в bInvertConstraint значение bInInvertConstraint
36 Вызывает MarkExtensionDirty()
```

<a id="sym-861134"></a>

## UCEClonerConstraintExtension::SetSphereRadius

Plugins/VirtualProduction/ClonerEffector/Source/ClonerEffector/Private/Cloner/Extensions/CEClonerConstraintExtension.cpp, строка 39 · function

```
void UCEClonerConstraintExtension::SetSphereRadius(float InSphereRadius)
```

AST · строки 39–48

```
41 Если (FMath::IsNearlyEqual(SphereRadius, InSphereRadius))
43   Завершает вызов без значения
46 Записывает в SphereRadius значение InSphereRadius
47 Вызывает MarkExtensionDirty()
```

<a id="sym-861135"></a>

## UCEClonerConstraintExtension::SetSphereCenter

Plugins/VirtualProduction/ClonerEffector/Source/ClonerEffector/Private/Cloner/Extensions/CEClonerConstraintExtension.cpp, строка 50 · function

```
void UCEClonerConstraintExtension::SetSphereCenter(const FVector & InSphereCenter)
```

AST · строки 50–59

```
52 Если (SphereCenter.Equals(InSphereCenter))
54   Завершает вызов без значения
57 Записывает в SphereCenter значение InSphereCenter
58 Вызывает MarkExtensionDirty()
```

<a id="sym-861136"></a>

## UCEClonerConstraintExtension::SetCylinderRadius

Plugins/VirtualProduction/ClonerEffector/Source/ClonerEffector/Private/Cloner/Extensions/CEClonerConstraintExtension.cpp, строка 61 · function

```
void UCEClonerConstraintExtension::SetCylinderRadius(float InCylinderRadius)
```

AST · строки 61–70

```
63 Если (FMath::IsNearlyEqual(CylinderRadius, InCylinderRadius))
65   Завершает вызов без значения
68 Записывает в CylinderRadius значение InCylinderRadius
69 Вызывает MarkExtensionDirty()
```

<a id="sym-861137"></a>

## UCEClonerConstraintExtension::SetCylinderHeight

Plugins/VirtualProduction/ClonerEffector/Source/ClonerEffector/Private/Cloner/Extensions/CEClonerConstraintExtension.cpp, строка 72 · function

```
void UCEClonerConstraintExtension::SetCylinderHeight(float InCylinderHeight)
```

AST · строки 72–81

```
74 Если (FMath::IsNearlyEqual(CylinderHeight, InCylinderHeight))
76   Завершает вызов без значения
79 Записывает в CylinderHeight значение InCylinderHeight
80 Вызывает MarkExtensionDirty()
```

<a id="sym-861138"></a>

## UCEClonerConstraintExtension::SetCylinderCenter

Plugins/VirtualProduction/ClonerEffector/Source/ClonerEffector/Private/Cloner/Extensions/CEClonerConstraintExtension.cpp, строка 83 · function

```
void UCEClonerConstraintExtension::SetCylinderCenter(const FVector & InCylinderCenter)
```

AST · строки 83–92

```
85 Если (CylinderCenter.Equals(InCylinderCenter))
87   Завершает вызов без значения
90 Записывает в CylinderCenter значение InCylinderCenter
91 Вызывает MarkExtensionDirty()
```

<a id="sym-861139"></a>

## UCEClonerConstraintExtension::SetTextureAsset

Plugins/VirtualProduction/ClonerEffector/Source/ClonerEffector/Private/Cloner/Extensions/CEClonerConstraintExtension.cpp, строка 94 · function

```
void UCEClonerConstraintExtension::SetTextureAsset(UTexture * InTexture)
```

AST · строки 94–103

```
96 Если (TextureAsset == InTexture)
98   Завершает вызов без значения
101 Записывает в TextureAsset значение InTexture
102 Вызывает MarkExtensionDirty()
```

<a id="sym-861140"></a>

## UCEClonerConstraintExtension::SetTextureSampleMode

Plugins/VirtualProduction/ClonerEffector/Source/ClonerEffector/Private/Cloner/Extensions/CEClonerConstraintExtension.cpp, строка 105 · function

```
void UCEClonerConstraintExtension::SetTextureSampleMode(ECEClonerTextureSampleChannel InSampleMode)
```

AST · строки 105–114

```
107 Если (TextureSampleMode == InSampleMode)
109   Завершает вызов без значения
112 Записывает в TextureSampleMode значение InSampleMode
113 Вызывает MarkExtensionDirty()
```

<a id="sym-861141"></a>

## UCEClonerConstraintExtension::SetTexturePlane

Plugins/VirtualProduction/ClonerEffector/Source/ClonerEffector/Private/Cloner/Extensions/CEClonerConstraintExtension.cpp, строка 116 · function

```
void UCEClonerConstraintExtension::SetTexturePlane(ECEClonerPlane InPlane)
```

AST · строки 116–125

```
118 Если (TexturePlane == InPlane)
120   Завершает вызов без значения
123 Записывает в TexturePlane значение InPlane
124 Вызывает MarkExtensionDirty()
```

<a id="sym-861142"></a>

## UCEClonerConstraintExtension::SetTextureCompareMode

Plugins/VirtualProduction/ClonerEffector/Source/ClonerEffector/Private/Cloner/Extensions/CEClonerConstraintExtension.cpp, строка 127 · function

```
void UCEClonerConstraintExtension::SetTextureCompareMode(ECEClonerCompareMode InMode)
```

AST · строки 127–136

```
129 Если (TextureCompareMode == InMode)
131   Завершает вызов без значения
134 Записывает в TextureCompareMode значение InMode
135 Вызывает MarkExtensionDirty()
```

<a id="sym-861143"></a>

## UCEClonerConstraintExtension::SetTextureThreshold

Plugins/VirtualProduction/ClonerEffector/Source/ClonerEffector/Private/Cloner/Extensions/CEClonerConstraintExtension.cpp, строка 138 · function

```
void UCEClonerConstraintExtension::SetTextureThreshold(float InThreshold)
```

AST · строки 138–148

```
140 Записывает в InThreshold значение FMath::Max(0, InThreshold)
141 Если (FMath::IsNearlyEqual(TextureThreshold, InThreshold))
143   Завершает вызов без значения
146 Записывает в TextureThreshold значение InThreshold
147 Вызывает MarkExtensionDirty()
```

<a id="sym-861144"></a>

## UCEClonerConstraintExtension::SetTextureOffset

Plugins/VirtualProduction/ClonerEffector/Source/ClonerEffector/Private/Cloner/Extensions/CEClonerConstraintExtension.cpp, строка 150 · function

```
void UCEClonerConstraintExtension::SetTextureOffset(const FVector2D & InOffset)
```

AST · строки 150–159

```
152 Если (TextureOffset.Equals(InOffset))
154   Завершает вызов без значения
157 Записывает в TextureOffset значение InOffset
158 Вызывает MarkExtensionDirty()
```

<a id="sym-861145"></a>

## UCEClonerConstraintExtension::SetTextureRotation

Plugins/VirtualProduction/ClonerEffector/Source/ClonerEffector/Private/Cloner/Extensions/CEClonerConstraintExtension.cpp, строка 161 · function

```
void UCEClonerConstraintExtension::SetTextureRotation(float InRotation)
```

AST · строки 161–170

```
163 Если (FMath::IsNearlyEqual(TextureRotation, InRotation))
165   Завершает вызов без значения
168 Записывает в TextureRotation значение InRotation
169 Вызывает MarkExtensionDirty()
```

<a id="sym-861146"></a>

## UCEClonerConstraintExtension::SetTextureScale

Plugins/VirtualProduction/ClonerEffector/Source/ClonerEffector/Private/Cloner/Extensions/CEClonerConstraintExtension.cpp, строка 172 · function

```
void UCEClonerConstraintExtension::SetTextureScale(const FVector2D & InScale)
```

AST · строки 172–181

```
174 Если (TextureScale.Equals(InScale))
176   Завершает вызов без значения
179 Записывает в TextureScale значение InScale
180 Вызывает MarkExtensionDirty()
```

<a id="sym-861147"></a>

## UCEClonerConstraintExtension::SetTextureClamp

Plugins/VirtualProduction/ClonerEffector/Source/ClonerEffector/Private/Cloner/Extensions/CEClonerConstraintExtension.cpp, строка 183 · function

```
void UCEClonerConstraintExtension::SetTextureClamp(bool bInClamp)
```

AST · строки 183–192

```
185 Если (bTextureClamp == bInClamp)
187   Завершает вызов без значения
190 Записывает в bTextureClamp значение bInClamp
191 Вызывает MarkExtensionDirty()
```

<a id="sym-861148"></a>

## UCEClonerConstraintExtension::PostEditChangeProperty

Plugins/VirtualProduction/ClonerEffector/Source/ClonerEffector/Private/Cloner/Extensions/CEClonerConstraintExtension.cpp, строка 215 · function

```
void UCEClonerConstraintExtension::PostEditChangeProperty(FPropertyChangedEvent & InPropertyChangedEvent)
```

AST · строки 215–220

```
217 Вызывает Super::PostEditChangeProperty(InPropertyChangedEvent)
219 Вызывает PropertyChangeDispatcher.OnPropertyChanged(this, InPropertyChangedEvent)
```

<a id="sym-861149"></a>

## UCEClonerConstraintExtension::OnExtensionParametersChanged

Plugins/VirtualProduction/ClonerEffector/Source/ClonerEffector/Private/Cloner/Extensions/CEClonerConstraintExtension.cpp, строка 223 · function

```
void UCEClonerConstraintExtension::OnExtensionParametersChanged(UCEClonerComponent * InComponent)
```

AST · строки 223–270

```
225 Вызывает Super::OnExtensionParametersChanged(InComponent)
227 Объявляет — FNiagaraUserRedirectionParameterStore& ExposedParameters = InComponent->GetOverrideParameters();
228 Объявляет — static const FNiagaraVariable ConstraintVar(FNiagaraTypeDefinition(StaticEnum<ECEClonerGridConstraint>()), TEXT("Constraint"));
229 Вызывает ExposedParameters.SetParameterValue<int32>(static_cast<int32>(Constraint), ConstraintVar)
231 Вызывает InComponent->SetBoolParameter(TEXT("ConstraintInvert"), Constraint != ECEClonerGridConstraint::None ? bInvertConstraint : false)
234 Вызывает InComponent->SetVectorParameter(TEXT("ConstraintSphereCenter"), SphereCenter)
236 Вызывает InComponent->SetFloatParameter(TEXT("ConstraintSphereRadius"), SphereRadius)
239 Вызывает InComponent->SetVectorParameter(TEXT("ConstraintCylinderCenter"), CylinderCenter)
241 Вызывает InComponent->SetFloatParameter(TEXT("ConstraintCylinderHeight"), CylinderHeight)
243 Вызывает InComponent->SetFloatParameter(TEXT("ConstraintCylinderRadius"), CylinderRadius)
246 Объявляет — static const FNiagaraVariable ConstraintTextureSamplerVar(FNiagaraTypeDefinition(UNiagaraDataInterfaceTexture::StaticClass()), TEXT("ConstraintTextureSampler"));
247 Если (UNiagaraDataInterfaceTexture* TextureSamplerDI = Cast<UNiagaraDataInterfaceTexture>(ExposedParameters.GetDataInterface(ConstraintTextureSamplerVar)))
249   Вызывает TextureSamplerDI->SetTexture(TextureAsset.Get())
252 Объявляет — static const FNiagaraVariable ConstraintTexturePlaneVar(FNiagaraTypeDefinition(StaticEnum<ECEClonerPlane>()), TEXT("ConstraintTexturePlane"));
253 Вызывает ExposedParameters.SetParameterValue<int32>(static_cast<int32>(TexturePlane), ConstraintTexturePlaneVar)
255 Объявляет — static const FNiagaraVariable ConstraintTextureChannelVar(FNiagaraTypeDefinition(StaticEnum<ECEClonerTextureSampleChannel>()), TEXT("ConstraintTextureChannel"));
256 Вызывает ExposedParameters.SetParameterValue<int32>(static_cast<int32>(TextureSampleMode), ConstraintTextureChannelVar)
258 Объявляет — static const FNiagaraVariable ConstraintTextureCompareModeVar(FNiagaraTypeDefinition(StaticEnum<ECEClonerCompareMode>()), TEXT("ConstraintTextureCompareMode"));
259 Вызывает ExposedParameters.SetParameterValue<int32>(static_cast<int32>(TextureCompareMode), ConstraintTextureCompareModeVar)
261 Вызывает InComponent->SetFloatParameter(TEXT("ConstraintTextureThreshold"), FMath::Max(0, TextureThreshold))
263 Вызывает InComponent->SetVariableVec2(TEXT("ConstraintTextureOffset"), TextureOffset)
265 Вызывает InComponent->SetFloatParameter(TEXT("ConstraintTextureRotation"), TextureRotation)
267 Вызывает InComponent->SetVariableVec2(TEXT("ConstraintTextureScale"), TextureScale)
269 Вызывает InComponent->SetVariableBool(TEXT("ConstraintTextureClamp"), bTextureClamp)
```

<a id="sym-861150"></a>

## UCEClonerConstraintExtension::IsLayoutSupported

Plugins/VirtualProduction/ClonerEffector/Source/ClonerEffector/Private/Cloner/Extensions/CEClonerConstraintExtension.cpp, строка 272 · function

```
bool UCEClonerConstraintExtension::IsLayoutSupported(const UCEClonerLayoutBase * InLayout) const
```

AST · строки 272–275

```
274 Возвращает InLayout->IsA<UCEClonerGridLayout>()
```

<a id="sym-861151"></a>

## UCEClonerDisplacementExtension::UCEClonerDisplacementExtension

Plugins/VirtualProduction/ClonerEffector/Source/ClonerEffector/Private/Cloner/Extensions/CEClonerDisplacementExtension.cpp, строка 9 · function

```
UCEClonerDisplacementExtension::UCEClonerDisplacementExtension()
```

AST · строки 9–14

```
10 Инициализирует — : UCEClonerExtensionBase( TEXT("Displacement") , 0 )
14 Пустое тело функции.
```

<a id="sym-861152"></a>

## UCEClonerDisplacementExtension::SetDisplacementEnabled

Plugins/VirtualProduction/ClonerEffector/Source/ClonerEffector/Private/Cloner/Extensions/CEClonerDisplacementExtension.cpp, строка 16 · function

```
void UCEClonerDisplacementExtension::SetDisplacementEnabled(bool bInEnabled)
```

AST · строки 16–25

```
18 Если (bDisplacementEnabled == bInEnabled)
20   Завершает вызов без значения
23 Записывает в bDisplacementEnabled значение bInEnabled
24 Вызывает MarkExtensionDirty()
```

<a id="sym-861153"></a>

## UCEClonerDisplacementExtension::SetDisplacementInvert

Plugins/VirtualProduction/ClonerEffector/Source/ClonerEffector/Private/Cloner/Extensions/CEClonerDisplacementExtension.cpp, строка 27 · function

```
void UCEClonerDisplacementExtension::SetDisplacementInvert(bool bInInvert)
```

AST · строки 27–36

```
29 Если (bDisplacementInvert == bInInvert)
31   Завершает вызов без значения
34 Записывает в bDisplacementInvert значение bInInvert
35 Вызывает MarkExtensionDirty()
```

<a id="sym-861154"></a>

## UCEClonerDisplacementExtension::SetDisplacementOffsetMax

Plugins/VirtualProduction/ClonerEffector/Source/ClonerEffector/Private/Cloner/Extensions/CEClonerDisplacementExtension.cpp, строка 38 · function

```
void UCEClonerDisplacementExtension::SetDisplacementOffsetMax(const FVector & InMax)
```

AST · строки 38–47

```
40 Если (DisplacementOffsetMax.Equals(InMax))
42   Завершает вызов без значения
45 Записывает в DisplacementOffsetMax значение InMax
46 Вызывает MarkExtensionDirty()
```

<a id="sym-861155"></a>

## UCEClonerDisplacementExtension::SetDisplacementRotationMax

Plugins/VirtualProduction/ClonerEffector/Source/ClonerEffector/Private/Cloner/Extensions/CEClonerDisplacementExtension.cpp, строка 49 · function

```
void UCEClonerDisplacementExtension::SetDisplacementRotationMax(const FRotator & InMax)
```

AST · строки 49–58

```
51 Если (DisplacementRotationMax.Equals(InMax))
53   Завершает вызов без значения
56 Записывает в DisplacementRotationMax значение InMax
57 Вызывает MarkExtensionDirty()
```

<a id="sym-861156"></a>

## UCEClonerDisplacementExtension::SetDisplacementScaleMax

Plugins/VirtualProduction/ClonerEffector/Source/ClonerEffector/Private/Cloner/Extensions/CEClonerDisplacementExtension.cpp, строка 60 · function

```
void UCEClonerDisplacementExtension::SetDisplacementScaleMax(const FVector & InMax)
```

AST · строки 60–69

```
62 Если (DisplacementScaleMax.Equals(InMax))
64   Завершает вызов без значения
67 Записывает в DisplacementScaleMax значение InMax.ComponentMax(FVector(UE_KINDA_SMALL_NUMBER))
68 Вызывает MarkExtensionDirty()
```

<a id="sym-861157"></a>

## UCEClonerDisplacementExtension::SetDisplacementTextureAsset

Plugins/VirtualProduction/ClonerEffector/Source/ClonerEffector/Private/Cloner/Extensions/CEClonerDisplacementExtension.cpp, строка 71 · function

```
void UCEClonerDisplacementExtension::SetDisplacementTextureAsset(UTexture * InTexture)
```

AST · строки 71–80

```
73 Если (DisplacementTextureAsset == InTexture)
75   Завершает вызов без значения
78 Записывает в DisplacementTextureAsset значение InTexture
79 Вызывает MarkExtensionDirty()
```

<a id="sym-861158"></a>

## UCEClonerDisplacementExtension::SetDisplacementTextureSampleMode

Plugins/VirtualProduction/ClonerEffector/Source/ClonerEffector/Private/Cloner/Extensions/CEClonerDisplacementExtension.cpp, строка 82 · function

```
void UCEClonerDisplacementExtension::SetDisplacementTextureSampleMode(ECEClonerTextureSampleChannel InSampleMode)
```

AST · строки 82–91

```
84 Если (DisplacementTextureSampleMode == InSampleMode)
86   Завершает вызов без значения
89 Записывает в DisplacementTextureSampleMode значение InSampleMode
90 Вызывает MarkExtensionDirty()
```

<a id="sym-861159"></a>

## UCEClonerDisplacementExtension::SetDisplacementTexturePlane

Plugins/VirtualProduction/ClonerEffector/Source/ClonerEffector/Private/Cloner/Extensions/CEClonerDisplacementExtension.cpp, строка 93 · function

```
void UCEClonerDisplacementExtension::SetDisplacementTexturePlane(ECEClonerPlane InPlane)
```

AST · строки 93–102

```
95 Если (DisplacementTexturePlane == InPlane)
97   Завершает вызов без значения
100 Записывает в DisplacementTexturePlane значение InPlane
101 Вызывает MarkExtensionDirty()
```

<a id="sym-861160"></a>

## UCEClonerDisplacementExtension::SetDisplacementTextureOffset

Plugins/VirtualProduction/ClonerEffector/Source/ClonerEffector/Private/Cloner/Extensions/CEClonerDisplacementExtension.cpp, строка 104 · function

```
void UCEClonerDisplacementExtension::SetDisplacementTextureOffset(const FVector2D & InOffset)
```

AST · строки 104–113

```
106 Если (DisplacementTextureOffset.Equals(InOffset))
108   Завершает вызов без значения
111 Записывает в DisplacementTextureOffset значение InOffset
112 Вызывает MarkExtensionDirty()
```

<a id="sym-861161"></a>

## UCEClonerDisplacementExtension::SetDisplacementTextureRotation

Plugins/VirtualProduction/ClonerEffector/Source/ClonerEffector/Private/Cloner/Extensions/CEClonerDisplacementExtension.cpp, строка 115 · function

```
void UCEClonerDisplacementExtension::SetDisplacementTextureRotation(float InRotation)
```

AST · строки 115–124

```
117 Если (FMath::IsNearlyEqual(DisplacementTextureRotation, InRotation))
119   Завершает вызов без значения
122 Записывает в DisplacementTextureRotation значение InRotation
123 Вызывает MarkExtensionDirty()
```

<a id="sym-861162"></a>

## UCEClonerDisplacementExtension::SetDisplacementTextureScale

Plugins/VirtualProduction/ClonerEffector/Source/ClonerEffector/Private/Cloner/Extensions/CEClonerDisplacementExtension.cpp, строка 126 · function

```
void UCEClonerDisplacementExtension::SetDisplacementTextureScale(const FVector2D & InScale)
```

AST · строки 126–135

```
128 Если (DisplacementTextureScale.Equals(InScale))
130   Завершает вызов без значения
133 Записывает в DisplacementTextureScale значение InScale
134 Вызывает MarkExtensionDirty()
```

<a id="sym-861163"></a>

## UCEClonerDisplacementExtension::SetDisplacementTextureClamp

Plugins/VirtualProduction/ClonerEffector/Source/ClonerEffector/Private/Cloner/Extensions/CEClonerDisplacementExtension.cpp, строка 137 · function

```
void UCEClonerDisplacementExtension::SetDisplacementTextureClamp(bool bInClamp)
```

AST · строки 137–146

```
139 Если (bDisplacementTextureClamp == bInClamp)
141   Завершает вызов без значения
144 Записывает в bDisplacementTextureClamp значение bInClamp
145 Вызывает MarkExtensionDirty()
```

<a id="sym-861164"></a>

## UCEClonerDisplacementExtension::PostEditChangeProperty

Plugins/VirtualProduction/ClonerEffector/Source/ClonerEffector/Private/Cloner/Extensions/CEClonerDisplacementExtension.cpp, строка 165 · function

```
void UCEClonerDisplacementExtension::PostEditChangeProperty(FPropertyChangedEvent & InPropertyChangedEvent)
```

AST · строки 165–170

```
167 Вызывает Super::PostEditChangeProperty(InPropertyChangedEvent)
169 Вызывает PropertyChangeDispatcher.OnPropertyChanged(this, InPropertyChangedEvent)
```

<a id="sym-861165"></a>

## UCEClonerDisplacementExtension::OnExtensionParametersChanged

Plugins/VirtualProduction/ClonerEffector/Source/ClonerEffector/Private/Cloner/Extensions/CEClonerDisplacementExtension.cpp, строка 173 · function

```
void UCEClonerDisplacementExtension::OnExtensionParametersChanged(UCEClonerComponent * InComponent)
```

AST · строки 173–208

```
175 Вызывает Super::OnExtensionParametersChanged(InComponent)
177 Объявляет — FNiagaraUserRedirectionParameterStore& ExposedParameters = InComponent->GetOverrideParameters();
179 Вызывает InComponent->SetBoolParameter(TEXT("DisplacementEnabled"), bDisplacementEnabled)
181 Вызывает InComponent->SetBoolParameter(TEXT("DisplacementInvert"), bDisplacementInvert)
183 Вызывает InComponent->SetVectorParameter(TEXT("DisplacementOffsetMax"), DisplacementOffsetMax)
185 Вызывает InComponent->SetVectorParameter(TEXT("DisplacementRotationMax"), FVector(DisplacementRotationMax.Yaw, DisplacementRotationMax.Pitch, DisplacementRotationMax.Roll))
187 Вызывает InComponent->SetVectorParameter(TEXT("DisplacementScaleMax"), DisplacementScaleMax.ComponentMax(FVector(UE_KINDA_SMALL_NUMBER)))
189 Объявляет — static const FNiagaraVariable TextureVar(FNiagaraTypeDefinition(UNiagaraDataInterfaceTexture::StaticClass()), TEXT("DisplacementTexture"));
190 Если (UNiagaraDataInterfaceTexture* TextureSamplerDI = Cast<UNiagaraDataInterfaceTexture>(ExposedParameters.GetDataInterface(TextureVar)))
192   Вызывает TextureSamplerDI->SetTexture(DisplacementTextureAsset.Get())
195 Объявляет — static const FNiagaraVariable TexturePlaneVar(FNiagaraTypeDefinition(StaticEnum<ECEClonerPlane>()), TEXT("DisplacementTexturePlane"));
196 Вызывает ExposedParameters.SetParameterValue<int32>(static_cast<int32>(DisplacementTexturePlane), TexturePlaneVar)
198 Объявляет — static const FNiagaraVariable TextureChannelVar(FNiagaraTypeDefinition(StaticEnum<ECEClonerTextureSampleChannel>()), TEXT("DisplacementTextureChannel"));
199 Вызывает ExposedParameters.SetParameterValue<int32>(static_cast<int32>(DisplacementTextureSampleMode), TextureChannelVar)
201 Вызывает InComponent->SetVariableVec2(TEXT("DisplacementTextureOffset"), DisplacementTextureOffset)
203 Вызывает InComponent->SetFloatParameter(TEXT("DisplacementTextureRotation"), DisplacementTextureRotation)
205 Вызывает InComponent->SetVariableVec2(TEXT("DisplacementTextureScale"), DisplacementTextureScale)
207 Вызывает InComponent->SetVariableBool(TEXT("DisplacementTextureClamp"), bDisplacementTextureClamp)
```

<a id="sym-861166"></a>

## UCEClonerDisplacementExtension::IsLayoutSupported

Plugins/VirtualProduction/ClonerEffector/Source/ClonerEffector/Private/Cloner/Extensions/CEClonerDisplacementExtension.cpp, строка 210 · function

```
bool UCEClonerDisplacementExtension::IsLayoutSupported(const UCEClonerLayoutBase * InLayout) const
```

AST · строки 210–213

```
212 Возвращает InLayout->IsA<UCEClonerGridLayout>()
```

<a id="sym-861167"></a>

## UCEClonerEffectorExtension::GetEffectorActorsWeakName

Plugins/VirtualProduction/ClonerEffector/Source/ClonerEffector/Private/Cloner/Extensions/CEClonerEffectorExtension.cpp, строка 18 · function

```
FName UCEClonerEffectorExtension::GetEffectorActorsWeakName()
```

Возвращает результат GET_MEMBER_NAME_CHECKED с аргументами UCEClonerEffectorExtension, EffectorActorsWeak. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 18–21

```
20 Возвращает GET_MEMBER_NAME_CHECKED(UCEClonerEffectorExtension, EffectorActorsWeak)
```

<a id="sym-861168"></a>

## UCEClonerEffectorExtension::UCEClonerEffectorExtension

Plugins/VirtualProduction/ClonerEffector/Source/ClonerEffector/Private/Cloner/Extensions/CEClonerEffectorExtension.cpp, строка 24 · function

```
UCEClonerEffectorExtension::UCEClonerEffectorExtension()
```

AST · строки 24–29

```
25 Инициализирует — : UCEClonerExtensionBase( TEXT("Effector") , 0 )
29 Пустое тело функции.
```

<a id="sym-861169"></a>

## UCEClonerEffectorExtension::LinkEffector

Plugins/VirtualProduction/ClonerEffector/Source/ClonerEffector/Private/Cloner/Extensions/CEClonerEffectorExtension.cpp, строка 31 · function

```
bool UCEClonerEffectorExtension::LinkEffector(AActor * InEffectorActor)
```

AST · строки 31–47

```
33 Если (!IsValid(InEffectorActor) || EffectorActorsWeak.Contains(InEffectorActor) || !InEffectorActor->FindComponentByClass<UCEEffectorComponent>())
37   Возвращает false
40 Вызывает EffectorActorsWeak.Add(InEffectorActor)
42 Вызывает OnEffectorsChanged()
44 Вызывает UE_LOGF(LogCECloner, Verbose, "%ls : Effector %ls linked to Cloner", *GetClonerComponent()->GetOwner()->GetActorNameOrLabel(), *InEffectorActor->GetActorNameOrLabel())
46 Возвращает true
```

<a id="sym-861170"></a>

## UCEClonerEffectorExtension::UnlinkEffector

Plugins/VirtualProduction/ClonerEffector/Source/ClonerEffector/Private/Cloner/Extensions/CEClonerEffectorExtension.cpp, строка 49 · function

```
bool UCEClonerEffectorExtension::UnlinkEffector(AActor * InEffectorActor)
```

AST · строки 49–64

```
51 Если (!InEffectorActor)
53   Возвращает false
56 Если (EffectorActorsWeak.Remove(InEffectorActor) > 0)
58   Вызывает OnEffectorsChanged()
60   Вызывает UE_LOGF(LogCECloner, Verbose, "%ls : Effector %ls unlinked from Cloner", *GetClonerComponent()->GetOwner()->GetActorNameOrLabel(), *InEffectorActor->GetActorNameOrLabel())
63 Возвращает true
```

<a id="sym-861171"></a>

## UCEClonerEffectorExtension::IsEffectorLinked

Plugins/VirtualProduction/ClonerEffector/Source/ClonerEffector/Private/Cloner/Extensions/CEClonerEffectorExtension.cpp, строка 66 · function

```
bool UCEClonerEffectorExtension::IsEffectorLinked(const AActor * InEffectorActor) const
```

AST · строки 66–69

```
68 Возвращает InEffectorActor && EffectorActorsWeak.Contains(InEffectorActor)
```

<a id="sym-861172"></a>

## UCEClonerEffectorExtension::GetEffectorCount

Plugins/VirtualProduction/ClonerEffector/Source/ClonerEffector/Private/Cloner/Extensions/CEClonerEffectorExtension.cpp, строка 71 · function

```
int32 UCEClonerEffectorExtension::GetEffectorCount() const
```

Возвращает результат EffectorActorsWeak.Num без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 71–74

```
73 Возвращает EffectorActorsWeak.Num()
```

<a id="sym-861173"></a>

## UCEClonerEffectorExtension::OnExtensionActivated

Plugins/VirtualProduction/ClonerEffector/Source/ClonerEffector/Private/Cloner/Extensions/CEClonerEffectorExtension.cpp, строка 76 · function

```
void UCEClonerEffectorExtension::OnExtensionActivated()
```

AST · строки 76–82

```
78 Вызывает Super::OnExtensionActivated()
80 Вызывает UCEEffectorSubsystem::OnEffectorIdentifierChanged().RemoveAll(this)
81 Вызывает UCEEffectorSubsystem::OnEffectorIdentifierChanged().AddUObject(this, &UCEClonerEffectorExtension::OnEffectorIdentifierChanged)
```

<a id="sym-861174"></a>

## UCEClonerEffectorExtension::OnExtensionDeactivated

Plugins/VirtualProduction/ClonerEffector/Source/ClonerEffector/Private/Cloner/Extensions/CEClonerEffectorExtension.cpp, строка 84 · function

```
void UCEClonerEffectorExtension::OnExtensionDeactivated()
```

AST · строки 84–89

```
86 Вызывает Super::OnExtensionDeactivated()
88 Вызывает UCEEffectorSubsystem::OnEffectorIdentifierChanged().RemoveAll(this)
```

<a id="sym-861175"></a>

## UCEClonerEffectorExtension::OnExtensionParametersChanged

Plugins/VirtualProduction/ClonerEffector/Source/ClonerEffector/Private/Cloner/Extensions/CEClonerEffectorExtension.cpp, строка 91 · function

```
void UCEClonerEffectorExtension::OnExtensionParametersChanged(UCEClonerComponent * InComponent)
```

AST · строки 91–96

```
93 Вызывает Super::OnExtensionParametersChanged(InComponent)
95 Вызывает OnEffectorsChanged()
```

<a id="sym-861176"></a>

## UCEClonerEffectorExtension::OnEffectorIdentifierChanged

Plugins/VirtualProduction/ClonerEffector/Source/ClonerEffector/Private/Cloner/Extensions/CEClonerEffectorExtension.cpp, строка 98 · function

```
void UCEClonerEffectorExtension::OnEffectorIdentifierChanged(UCEEffectorComponent * InEffector,int32 InOldIdentifier,int32 InNewIdentifier)
```

AST · строки 98–116

```
100 Если (EffectorActorsWeak.Contains(InEffector->GetOwner()))
102   Вызывает OnEffectorsChanged()
104   Если (InOldIdentifier != INDEX_NONE && InNewIdentifier == INDEX_NONE)
106     Ветка препроцессора — #if WITH_EDITOR
107       Если (GUndo)
109         Вызывает Modify()
113     Вызывает EffectorActorsWeak.Remove(InEffector->GetOwner())
```

<a id="sym-861177"></a>

## UCEClonerEffectorExtension::OnEffectorsChanged

Plugins/VirtualProduction/ClonerEffector/Source/ClonerEffector/Private/Cloner/Extensions/CEClonerEffectorExtension.cpp, строка 118 · function

```
void UCEClonerEffectorExtension::OnEffectorsChanged()
```

AST · строки 118–204

```
120 Объявляет — UNiagaraComponent* Component = GetClonerComponent();
122 Если (!Component)
124   Завершает вызов без значения
127 Объявляет — const FNiagaraUserRedirectionParameterStore& ExposedParameters = Component->GetOverrideParameters();
129 Объявляет — static const FNiagaraVariable EffectorIndexDIVar(FNiagaraTypeDefinition(UNiagaraDataInterfaceArrayInt32::StaticClass()), TEXT("EffectorIndexArray"));
130 Объявляет — UNiagaraDataInterfaceArrayInt32* EffectorIndexArrayDI = Cast<UNiagaraDataInterfaceArrayInt32>(ExposedParameters.GetDataInterface(EffectorIndexDIVar));
132 Если (!EffectorIndexArrayDI)
134   Завершает вызов без значения
138 Объявляет — TSet<TWeakObjectPtr<UCEEffectorComponent>> SetEffectorsWeak;
139 Вызывает SetEffectorsWeak.Reserve(EffectorActorsWeak.Num())
141 Цикл — for (TArray<TWeakObjectPtr<AActor>>::TIterator It(EffectorActorsWeak); It; ++It)
143   Если (const AActor* EffectorActor = It->Get())
145     Объявляет — TArray<UCEEffectorComponent*> EffectorComponents;
146     Вызывает EffectorActor->GetComponents(EffectorComponents, /** Recurse */false)
148     Перебор — for (UCEEffectorComponent* EffectorComponent : EffectorComponents)
150       Если (EffectorComponent->GetChannelIdentifier() != INDEX_NONE)
152         Вызывает SetEffectorsWeak.Add(EffectorComponent)
159 Перебор — for (const TWeakObjectPtr<UCEEffectorComponent>& EffectorWeak : EffectorsInternalWeak.Difference(SetEffectorsWeak))
161   Если (UCEEffectorComponent* Effector = EffectorWeak.Get())
163     Вызывает Effector->OnClonerUnlinked(this)
168 Перебор — for (const TWeakObjectPtr<UCEEffectorComponent>& EffectorWeak : SetEffectorsWeak.Difference(EffectorsInternalWeak))
170   Если (UCEEffectorComponent* Effector = EffectorWeak.Get())
172     Вызывает Effector->OnClonerLinked(this)
176 Записывает в EffectorsInternalWeak значение SetEffectorsWeak
178 Объявляет — TArray<int32> EffectorIndexes;
179 Вызывает EffectorIndexes.Reserve(SetEffectorsWeak.Num())
181 Перебор — for (const TWeakObjectPtr<UCEEffectorComponent>& EffectorWeak : SetEffectorsWeak)
183   Если (const UCEEffectorComponent* Effector = EffectorWeak.Get())
185     Объявляет — const int32 ChannelIdentifier = Effector->GetChannelIdentifier();
187     Если (ChannelIdentifier != INDEX_NONE)
189       Вызывает EffectorIndexes.AddUnique(ChannelIdentifier)
194 Объявляет — TArray<int32>& EffectorIndexArray = EffectorIndexArrayDI->GetArrayReference();
195 Вызывает EffectorIndexArray.Empty(EffectorIndexes.Num())
197 Перебор — for (const int32 EffectorIndex : EffectorIndexes)
199   Вызывает EffectorIndexArray.Add(EffectorIndex)
203 Вызывает MarkExtensionDirty()
```

<a id="sym-861178"></a>

## UCEClonerEffectorExtension::OnEffectorActorsChanged

Plugins/VirtualProduction/ClonerEffector/Source/ClonerEffector/Private/Cloner/Extensions/CEClonerEffectorExtension.cpp, строка 206 · function

```
void UCEClonerEffectorExtension::OnEffectorActorsChanged()
```

AST · строки 206–220

```
208 Цикл — for (TArray<TWeakObjectPtr<AActor>>::TIterator It(EffectorActorsWeak); It; ++It)
210   Если (const AActor* EffectorActor = It->Get())
212     Если (!EffectorActor->FindComponentByClass<UCEEffectorComponent>())
214       Вызывает It.RemoveCurrent()
219 Вызывает OnEffectorsChanged()
```

<a id="sym-861179"></a>

## UCEClonerEffectorExtension::CreateLinkedEffector

Plugins/VirtualProduction/ClonerEffector/Source/ClonerEffector/Private/Cloner/Extensions/CEClonerEffectorExtension.cpp, строка 223 · function

```
void UCEClonerEffectorExtension::CreateLinkedEffector()
```

AST · строки 223–233

```
225 Объявляет — UCEClonerComponent* ClonerComponent = GetClonerComponent();
226 Объявляет — UCEClonerSubsystem* ClonerSubsystem = UCEClonerSubsystem::Get();
228 Если (ClonerComponent && ClonerSubsystem)
230   Объявляет — constexpr UCEClonerSubsystem::ECEClonerActionFlags Flags = UCEClonerSubsystem::ECEClonerActionFlags::All;
231   Вызывает ClonerSubsystem->CreateLinkedEffectors({ClonerComponent}, Flags)
```

<a id="sym-861180"></a>

## UCEClonerEffectorExtension::PostEditChangeProperty

Plugins/VirtualProduction/ClonerEffector/Source/ClonerEffector/Private/Cloner/Extensions/CEClonerEffectorExtension.cpp, строка 240 · function

```
void UCEClonerEffectorExtension::PostEditChangeProperty(FPropertyChangedEvent & InPropertyChangedEvent)
```

AST · строки 240–245

```
242 Вызывает Super::PostEditChangeProperty(InPropertyChangedEvent)
244 Вызывает PropertyChangeDispatcher.OnPropertyChanged(this, InPropertyChangedEvent)
```

<a id="sym-861181"></a>

## UCEClonerEffectorExtension::PostEditUndo

Plugins/VirtualProduction/ClonerEffector/Source/ClonerEffector/Private/Cloner/Extensions/CEClonerEffectorExtension.cpp, строка 247 · function

```
void UCEClonerEffectorExtension::PostEditUndo()
```

AST · строки 247–252

```
249 Вызывает Super::PostEditUndo()
251 Вызывает OnEffectorsChanged()
```

<a id="sym-861182"></a>

## UCEClonerEmitterSpawnExtension::UCEClonerEmitterSpawnExtension

Plugins/VirtualProduction/ClonerEffector/Source/ClonerEffector/Private/Cloner/Extensions/CEClonerEmitterSpawnExtension.cpp, строка 10 · function

```
UCEClonerEmitterSpawnExtension::UCEClonerEmitterSpawnExtension()
```

AST · строки 10–15

```
11 Инициализирует — : UCEClonerExtensionBase( TEXT("Spawn") , 0 )
15 Пустое тело функции.
```

<a id="sym-861183"></a>

## UCEClonerEmitterSpawnExtension::SetSpawnLoopMode

Plugins/VirtualProduction/ClonerEffector/Source/ClonerEffector/Private/Cloner/Extensions/CEClonerEmitterSpawnExtension.cpp, строка 17 · function

```
void UCEClonerEmitterSpawnExtension::SetSpawnLoopMode(ECEClonerSpawnLoopMode InMode)
```

AST · строки 17–26

```
19 Если (SpawnLoopMode == InMode)
21   Завершает вызов без значения
24 Записывает в SpawnLoopMode значение InMode
25 Вызывает MarkExtensionDirty()
```

<a id="sym-861184"></a>

## UCEClonerEmitterSpawnExtension::SetSpawnLoopIterations

Plugins/VirtualProduction/ClonerEffector/Source/ClonerEffector/Private/Cloner/Extensions/CEClonerEmitterSpawnExtension.cpp, строка 28 · function

```
void UCEClonerEmitterSpawnExtension::SetSpawnLoopIterations(int32 InIterations)
```

AST · строки 28–38

```
30 Записывает в InIterations значение FMath::Max(InIterations, 1)
31 Если (SpawnLoopIterations == InIterations)
33   Завершает вызов без значения
36 Записывает в SpawnLoopIterations значение InIterations
37 Вызывает MarkExtensionDirty()
```

<a id="sym-861185"></a>

## UCEClonerEmitterSpawnExtension::SetSpawnLoopInterval

Plugins/VirtualProduction/ClonerEffector/Source/ClonerEffector/Private/Cloner/Extensions/CEClonerEmitterSpawnExtension.cpp, строка 40 · function

```
void UCEClonerEmitterSpawnExtension::SetSpawnLoopInterval(float InInterval)
```

AST · строки 40–50

```
42 Записывает в InInterval значение FMath::Max(InInterval, 0.f)
43 Если (SpawnLoopInterval == InInterval)
45   Завершает вызов без значения
48 Записывает в SpawnLoopInterval значение InInterval
49 Вызывает MarkExtensionDirty()
```

<a id="sym-861186"></a>

## UCEClonerEmitterSpawnExtension::SetSpawnBehaviorMode

Plugins/VirtualProduction/ClonerEffector/Source/ClonerEffector/Private/Cloner/Extensions/CEClonerEmitterSpawnExtension.cpp, строка 52 · function

```
void UCEClonerEmitterSpawnExtension::SetSpawnBehaviorMode(ECEClonerSpawnBehaviorMode InMode)
```

AST · строки 52–61

```
54 Если (SpawnBehaviorMode == InMode)
56   Завершает вызов без значения
59 Записывает в SpawnBehaviorMode значение InMode
60 Вызывает MarkExtensionDirty()
```

<a id="sym-861187"></a>

## UCEClonerEmitterSpawnExtension::SetSpawnRate

Plugins/VirtualProduction/ClonerEffector/Source/ClonerEffector/Private/Cloner/Extensions/CEClonerEmitterSpawnExtension.cpp, строка 63 · function

```
void UCEClonerEmitterSpawnExtension::SetSpawnRate(float InRate)
```

AST · строки 63–73

```
65 Записывает в InRate значение FMath::Max(InRate, 0.f)
66 Если (SpawnRate == InRate)
68   Завершает вызов без значения
71 Записывает в SpawnRate значение InRate
72 Вызывает MarkExtensionDirty()
```

<a id="sym-861188"></a>

## UCEClonerEmitterSpawnExtension::SetSpawnMaxFrameCount

Plugins/VirtualProduction/ClonerEffector/Source/ClonerEffector/Private/Cloner/Extensions/CEClonerEmitterSpawnExtension.cpp, строка 75 · function

```
void UCEClonerEmitterSpawnExtension::SetSpawnMaxFrameCount(int32 InCount)
```

AST · строки 75–85

```
77 Записывает в InCount значение FMath::Clamp(InCount, 0, SpawnMaxTotalCount)
78 Если (SpawnMaxFrameCount == InCount)
80   Завершает вызов без значения
83 Записывает в SpawnMaxFrameCount значение InCount
84 Вызывает MarkExtensionDirty()
```

<a id="sym-861189"></a>

## UCEClonerEmitterSpawnExtension::SetSpawnMaxTotalCount

Plugins/VirtualProduction/ClonerEffector/Source/ClonerEffector/Private/Cloner/Extensions/CEClonerEmitterSpawnExtension.cpp, строка 87 · function

```
void UCEClonerEmitterSpawnExtension::SetSpawnMaxTotalCount(int32 InCount)
```

AST · строки 87–97

```
89 Записывает в InCount значение FMath::Max(InCount, 0)
90 Если (SpawnMaxTotalCount == InCount)
92   Завершает вызов без значения
95 Записывает в SpawnMaxTotalCount значение InCount
96 Вызывает MarkExtensionDirty()
```

<a id="sym-861190"></a>

## UCEClonerEmitterSpawnExtension::OnExtensionParametersChanged

Plugins/VirtualProduction/ClonerEffector/Source/ClonerEffector/Private/Cloner/Extensions/CEClonerEmitterSpawnExtension.cpp, строка 99 · function

```
void UCEClonerEmitterSpawnExtension::OnExtensionParametersChanged(UCEClonerComponent * InComponent)
```

AST · строки 99–131

```
101 Вызывает Super::OnExtensionParametersChanged(InComponent)
103 Объявляет — FNiagaraUserRedirectionParameterStore& ExposedParameters = InComponent->GetOverrideParameters();
105 Объявляет — const FNiagaraVariable SpawnLoopModeVar(FNiagaraTypeDefinition(StaticEnum<ECEClonerSpawnLoopMode>()), TEXT("SpawnLoopMode"));
106 Вызывает ExposedParameters.SetParameterValue<int32>(static_cast<int32>(SpawnLoopMode), SpawnLoopModeVar)
108 Вызывает InComponent->SetIntParameter(TEXT("SpawnLoopIterations"), SpawnLoopIterations)
110 Объявляет — const ECEClonerSpawnBehaviorMode BehaviorMode = SpawnLoopMode == ECEClonerSpawnLoopMode::Once ? ECEClonerSpawnBehaviorMode::Instant : SpawnBehaviorMode;
111 Объявляет — const FNiagaraVariable SpawnBehaviorModeVar(FNiagaraTypeDefinition(StaticEnum<ECEClonerSpawnBehaviorMode>()), TEXT("SpawnBehaviorMode"));
112 Вызывает ExposedParameters.SetParameterValue<int32>(static_cast<int32>(BehaviorMode), SpawnBehaviorModeVar)
114 Вызывает InComponent->SetFloatParameter(TEXT("SpawnLoopInterval"), BehaviorMode == ECEClonerSpawnBehaviorMode::Instant ? SpawnLoopInterval : 1.f)
116 Вызывает InComponent->SetFloatParameter(TEXT("SpawnRate"), SpawnRate)
118 Вызывает InComponent->SetIntParameter(TEXT("SpawnMaxFrameCount"), FMath::Clamp(SpawnMaxFrameCount, 0, SpawnMaxTotalCount))
120 Вызывает InComponent->SetIntParameter(TEXT("SpawnMaxTotalCount"), FMath::Max(SpawnMaxTotalCount, 0))
122 Ветка препроцессора — #if WITH_EDITOR
124   Если (SpawnLoopMode == ECEClonerSpawnLoopMode::Once && !bUseLocalSpace)
126     Записывает в bUseLocalSpace значение true
129   Вызывает OnLocalSpaceChanged()
```

<a id="sym-861191"></a>

## UCEClonerEmitterSpawnExtension::SetUseLocalSpace

Plugins/VirtualProduction/ClonerEffector/Source/ClonerEffector/Private/Cloner/Extensions/CEClonerEmitterSpawnExtension.cpp, строка 134 · function

```
void UCEClonerEmitterSpawnExtension::SetUseLocalSpace(bool bInLocalSpace)
```

AST · строки 134–143

```
136 Если (bUseLocalSpace == bInLocalSpace)
138   Завершает вызов без значения
141 Записывает в bUseLocalSpace значение bInLocalSpace
142 Вызывает MarkExtensionDirty()
```

<a id="sym-861192"></a>

## UCEClonerEmitterSpawnExtension::PostEditChangeProperty

Plugins/VirtualProduction/ClonerEffector/Source/ClonerEffector/Private/Cloner/Extensions/CEClonerEmitterSpawnExtension.cpp, строка 158 · function

```
void UCEClonerEmitterSpawnExtension::PostEditChangeProperty(FPropertyChangedEvent & InPropertyChangedEvent)
```

AST · строки 158–163

```
160 Вызывает Super::PostEditChangeProperty(InPropertyChangedEvent)
162 Вызывает PropertyChangeDispatcher.OnPropertyChanged(this, InPropertyChangedEvent)
```

<a id="sym-861193"></a>

## UCEClonerEmitterSpawnExtension::OnLocalSpaceChanged

Plugins/VirtualProduction/ClonerEffector/Source/ClonerEffector/Private/Cloner/Extensions/CEClonerEmitterSpawnExtension.cpp, строка 165 · function

```
void UCEClonerEmitterSpawnExtension::OnLocalSpaceChanged()
```

AST · строки 165–191

```
167 Объявляет — UCEClonerComponent* ClonerComponent = GetClonerComponent();
169 Если (!ClonerComponent)
171   Завершает вызов без значения
174 Объявляет — UNiagaraSystem* ClonerSystem = ClonerComponent->GetAsset();
176 Если (!ClonerSystem || ClonerSystem->GetNumEmitters() == 0)
178   Завершает вызов без значения
181 Объявляет — const FNiagaraEmitterHandle& EmitterHandle = ClonerSystem->GetEmitterHandle(0);
183 Если (FVersionedNiagaraEmitterData* EmitterData = EmitterHandle.GetEmitterData())
185   Если (EmitterData->bLocalSpace != bUseLocalSpace)
187     Записывает в EmitterData->bLocalSpace значение bUseLocalSpace
188     Вызывает ClonerSystem->RequestCompile(/** Force */false)
```

<a id="sym-861194"></a>

## UCEClonerExtensionBase::GetExtensionSection

Plugins/VirtualProduction/ClonerEffector/Source/ClonerEffector/Private/Cloner/Extensions/CEClonerExtensionBase.cpp, строка 9 · function

```
FCEExtensionSection UCEClonerExtensionBase::GetExtensionSection() const
```

AST · строки 9–12

```
11 Возвращает UE::ClonerEffector::EditorSection::GetExtensionSectionFromClass(GetClass())
```

<a id="sym-861195"></a>

## UCEClonerExtensionBase::UCEClonerExtensionBase

Plugins/VirtualProduction/ClonerEffector/Source/ClonerEffector/Private/Cloner/Extensions/CEClonerExtensionBase.cpp, строка 15 · function

```
UCEClonerExtensionBase::UCEClonerExtensionBase()
```

AST · строки 15–20

```
16 Инициализирует — : UCEClonerExtensionBase( NAME_None , 0 )
20 Пустое тело функции.
```

<a id="sym-861196"></a>

## UCEClonerExtensionBase::UCEClonerExtensionBase

Plugins/VirtualProduction/ClonerEffector/Source/ClonerEffector/Private/Cloner/Extensions/CEClonerExtensionBase.cpp, строка 22 · function

```
UCEClonerExtensionBase::UCEClonerExtensionBase(FName InExtensionName,int32 InExtensionPriority)
```

AST · строки 22–25

```
23 Инициализирует — : ExtensionName(InExtensionName) , ExtensionPriority(InExtensionPriority)
25 Пустое тело функции.
```

<a id="sym-861197"></a>

## UCEClonerExtensionBase::GetClonerComponent

Plugins/VirtualProduction/ClonerEffector/Source/ClonerEffector/Private/Cloner/Extensions/CEClonerExtensionBase.cpp, строка 27 · function

```
UCEClonerComponent * UCEClonerExtensionBase::GetClonerComponent() const
```

AST · строки 27–30

```
29 Возвращает GetTypedOuter<UCEClonerComponent>()
```

<a id="sym-861198"></a>

## UCEClonerExtensionBase::GetClonerComponentChecked

Plugins/VirtualProduction/ClonerEffector/Source/ClonerEffector/Private/Cloner/Extensions/CEClonerExtensionBase.cpp, строка 32 · function

```
UCEClonerComponent * UCEClonerExtensionBase::GetClonerComponentChecked() const
```

AST с фрагментами · строки 32–44

```
34 Объявляет — UCEClonerComponent* ClonerComponent = GetClonerComponent();
36 Если (IsValid(ClonerComponent))
38   Возвращает ClonerComponent
41 Вызывает checkf(false, TEXT("Cloner component is invalid"))
43 Возвращает nullptr
```

<a id="sym-861199"></a>

## UCEClonerExtensionBase::GetClonerLayout

Plugins/VirtualProduction/ClonerEffector/Source/ClonerEffector/Private/Cloner/Extensions/CEClonerExtensionBase.cpp, строка 46 · function

```
UCEClonerLayoutBase * UCEClonerExtensionBase::GetClonerLayout() const
```

AST · строки 46–54

```
48 Если (const UCEClonerComponent* ClonerComponent = GetClonerComponent())
50   Возвращает ClonerComponent->GetActiveLayout()
53 Возвращает nullptr
```

<a id="sym-861200"></a>

## UCEClonerExtensionBase::ActivateExtension

Plugins/VirtualProduction/ClonerEffector/Source/ClonerEffector/Private/Cloner/Extensions/CEClonerExtensionBase.cpp, строка 56 · function

```
void UCEClonerExtensionBase::ActivateExtension()
```

AST · строки 56–65

```
58 Если (!bExtensionActive)
60   Записывает в bExtensionActive значение true
61   Объявляет — const UCEClonerComponent* ClonerComponent = GetClonerComponentChecked();
62   Вызывает UE_LOGF(LogCECloner, Verbose, "%ls : Cloner extension activated %ls", *ClonerComponent->GetOwner()->GetActorNameOrLabel(), *GetExtensionName().ToString())
63   Вызывает OnExtensionActivated()
```

<a id="sym-861201"></a>

## UCEClonerExtensionBase::DeactivateExtension

Plugins/VirtualProduction/ClonerEffector/Source/ClonerEffector/Private/Cloner/Extensions/CEClonerExtensionBase.cpp, строка 67 · function

```
void UCEClonerExtensionBase::DeactivateExtension()
```

AST · строки 67–76

```
69 Если (bExtensionActive)
71   Записывает в bExtensionActive значение false
72   Объявляет — const UCEClonerComponent* ClonerComponent = GetClonerComponentChecked();
73   Вызывает UE_LOGF(LogCECloner, Verbose, "%ls : Cloner extension deactivated %ls", *ClonerComponent->GetOwner()->GetActorNameOrLabel(), *GetExtensionName().ToString())
74   Вызывает OnExtensionDeactivated()
```

<a id="sym-861202"></a>

## UCEClonerExtensionBase::UpdateExtensionParameters

Plugins/VirtualProduction/ClonerEffector/Source/ClonerEffector/Private/Cloner/Extensions/CEClonerExtensionBase.cpp, строка 78 · function

```
void UCEClonerExtensionBase::UpdateExtensionParameters()
```

AST · строки 78–101

```
80 Если (!IsExtensionActive())
82   Завершает вызов без значения
85 Если (UCEClonerComponent* ClonerComponent = GetClonerComponent())
87   Если (!ClonerComponent->GetEnabled())
89     Завершает вызов без значения
92   Вызывает OnExtensionParametersChanged(ClonerComponent)
94   Если (EnumHasAnyFlags(ExtensionStatus, ECEClonerSystemStatus::SimulationDirty))
96     Вызывает ClonerComponent->RequestClonerUpdate(/*Immediate*/false)
100 Записывает в ExtensionStatus значение ECEClonerSystemStatus::UpToDate
```

<a id="sym-861203"></a>

## UCEClonerExtensionBase::MarkExtensionDirty

Plugins/VirtualProduction/ClonerEffector/Source/ClonerEffector/Private/Cloner/Extensions/CEClonerExtensionBase.cpp, строка 103 · function

```
void UCEClonerExtensionBase::MarkExtensionDirty(bool bInUpdateCloner)
```

AST · строки 103–126

```
105 Если (!IsExtensionDirty())
108   Если (const UCEClonerComponent* ClonerComponent = GetClonerComponent())
110     Перебор — for (UCEClonerExtensionBase* ActiveExtension : ClonerComponent->GetActiveExtensions())
112       Если (ActiveExtension)
114         Вызывает ActiveExtension->OnExtensionDirtied(this)
120 Вызывает EnumAddFlags(ExtensionStatus, ECEClonerSystemStatus::ParametersDirty)
122 Если (bInUpdateCloner)
124   Вызывает EnumAddFlags(ExtensionStatus, ECEClonerSystemStatus::SimulationDirty)
```

<a id="sym-861204"></a>

## UCEClonerExtensionBase::IsExtensionDirty

Plugins/VirtualProduction/ClonerEffector/Source/ClonerEffector/Private/Cloner/Extensions/CEClonerExtensionBase.cpp, строка 128 · function

```
bool UCEClonerExtensionBase::IsExtensionDirty() const
```

Возвращает результат EnumHasAnyFlags с аргументами ExtensionStatus, ECEClonerSystemStatus::ParametersDirty. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 128–131

```
130 Возвращает EnumHasAnyFlags(ExtensionStatus, ECEClonerSystemStatus::ParametersDirty)
```

<a id="sym-861205"></a>

## UCEClonerExtensionBase::PostEditImport

Plugins/VirtualProduction/ClonerEffector/Source/ClonerEffector/Private/Cloner/Extensions/CEClonerExtensionBase.cpp, строка 133 · function

```
void UCEClonerExtensionBase::PostEditImport()
```

AST · строки 133–138

```
135 Вызывает Super::PostEditImport()
137 Вызывает MarkExtensionDirty()
```

<a id="sym-861206"></a>

## UCEClonerExtensionBase::PostEditUndo

Plugins/VirtualProduction/ClonerEffector/Source/ClonerEffector/Private/Cloner/Extensions/CEClonerExtensionBase.cpp, строка 141 · function

```
void UCEClonerExtensionBase::PostEditUndo()
```

AST · строки 141–146

```
143 Вызывает Super::PostEditUndo()
145 Вызывает MarkExtensionDirty()
```

<a id="sym-861207"></a>

## UCEClonerExtensionBase::OnExtensionPropertyChanged

Plugins/VirtualProduction/ClonerEffector/Source/ClonerEffector/Private/Cloner/Extensions/CEClonerExtensionBase.cpp, строка 149 · function

```
void UCEClonerExtensionBase::OnExtensionPropertyChanged()
```

Передаёт управление MarkExtensionDirty без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 149–152

```
151 Вызывает MarkExtensionDirty()
```

<a id="sym-861208"></a>

## UCEClonerLifetimeExtension::UCEClonerLifetimeExtension

Plugins/VirtualProduction/ClonerEffector/Source/ClonerEffector/Private/Cloner/Extensions/CEClonerLifetimeExtension.cpp, строка 12 · function

```
UCEClonerLifetimeExtension::UCEClonerLifetimeExtension()
```

AST · строки 12–20

```
13 Инициализирует — : UCEClonerExtensionBase( TEXT("Lifetime") , 0)
18 Вызывает LifetimeScaleCurve.AddKey(0, 1.f)
19 Вызывает LifetimeScaleCurve.AddKey(1, 0.f)
```

<a id="sym-861209"></a>

## UCEClonerLifetimeExtension::SetLifetimeEnabled

Plugins/VirtualProduction/ClonerEffector/Source/ClonerEffector/Private/Cloner/Extensions/CEClonerLifetimeExtension.cpp, строка 22 · function

```
void UCEClonerLifetimeExtension::SetLifetimeEnabled(bool bInEnabled)
```

AST · строки 22–31

```
24 Если (bLifetimeEnabled == bInEnabled)
26   Завершает вызов без значения
29 Записывает в bLifetimeEnabled значение bInEnabled
30 Вызывает MarkExtensionDirty()
```

<a id="sym-861210"></a>

## UCEClonerLifetimeExtension::SetLifetimeMin

Plugins/VirtualProduction/ClonerEffector/Source/ClonerEffector/Private/Cloner/Extensions/CEClonerLifetimeExtension.cpp, строка 33 · function

```
void UCEClonerLifetimeExtension::SetLifetimeMin(float InMin)
```

AST · строки 33–47

```
35 Если (LifetimeMin == InMin)
37   Завершает вызов без значения
40 Если (InMin < 0)
42   Завершает вызов без значения
45 Записывает в LifetimeMin значение InMin
46 Вызывает MarkExtensionDirty()
```

<a id="sym-861211"></a>

## UCEClonerLifetimeExtension::SetLifetimeMax

Plugins/VirtualProduction/ClonerEffector/Source/ClonerEffector/Private/Cloner/Extensions/CEClonerLifetimeExtension.cpp, строка 49 · function

```
void UCEClonerLifetimeExtension::SetLifetimeMax(float InMax)
```

AST · строки 49–63

```
51 Если (LifetimeMax == InMax)
53   Завершает вызов без значения
56 Если (InMax < 0)
58   Завершает вызов без значения
61 Записывает в LifetimeMax значение InMax
62 Вызывает MarkExtensionDirty()
```

<a id="sym-861212"></a>

## UCEClonerLifetimeExtension::SetLifetimeScaleEnabled

Plugins/VirtualProduction/ClonerEffector/Source/ClonerEffector/Private/Cloner/Extensions/CEClonerLifetimeExtension.cpp, строка 65 · function

```
void UCEClonerLifetimeExtension::SetLifetimeScaleEnabled(bool bInEnabled)
```

AST · строки 65–74

```
67 Если (bLifetimeScaleEnabled == bInEnabled)
69   Завершает вызов без значения
72 Записывает в bLifetimeScaleEnabled значение bInEnabled
73 Вызывает MarkExtensionDirty()
```

<a id="sym-861213"></a>

## UCEClonerLifetimeExtension::SetLifetimeScaleCurve

Plugins/VirtualProduction/ClonerEffector/Source/ClonerEffector/Private/Cloner/Extensions/CEClonerLifetimeExtension.cpp, строка 76 · function

```
void UCEClonerLifetimeExtension::SetLifetimeScaleCurve(UCurveFloat * InCurve)
```

AST · строки 76–84

```
78 Если (!IsValid(InCurve))
80   Завершает вызов без значения
83 Вызывает SetLifetimeScaleCurve(InCurve->FloatCurve)
```

<a id="sym-861214"></a>

## UCEClonerLifetimeExtension::SetLifetimeScaleCurve

Plugins/VirtualProduction/ClonerEffector/Source/ClonerEffector/Private/Cloner/Extensions/CEClonerLifetimeExtension.cpp, строка 86 · function

```
void UCEClonerLifetimeExtension::SetLifetimeScaleCurve(const FRichCurve & InCurve)
```

AST · строки 86–90

```
88 Записывает в LifetimeScaleCurve значение InCurve
89 Вызывает MarkExtensionDirty()
```

<a id="sym-861215"></a>

## UCEClonerLifetimeExtension::OnExtensionParametersChanged

Plugins/VirtualProduction/ClonerEffector/Source/ClonerEffector/Private/Cloner/Extensions/CEClonerLifetimeExtension.cpp, строка 92 · function

```
void UCEClonerLifetimeExtension::OnExtensionParametersChanged(UCEClonerComponent * InComponent)
```

AST · строки 92–128

```
94 Вызывает Super::OnExtensionParametersChanged(InComponent)
96 Записывает в LifetimeMin значение FMath::Max(0, LifetimeMin)
97 Записывает в LifetimeMax значение FMath::Max(LifetimeMin, LifetimeMax)
99 Вызывает InComponent->SetBoolParameter(TEXT("LifetimeEnabled"), bLifetimeEnabled)
101 Вызывает InComponent->SetFloatParameter(TEXT("LifetimeMin"), LifetimeMin)
103 Вызывает InComponent->SetFloatParameter(TEXT("LifetimeMax"), LifetimeMax)
105 Вызывает InComponent->SetBoolParameter(TEXT("LifetimeScaleEnabled"), bLifetimeEnabled && bLifetimeScaleEnabled)
107 Объявляет — FNiagaraUserRedirectionParameterStore& ExposedParameters = InComponent->GetOverrideParameters();
109 Объявляет — static const FNiagaraVariable LifetimeScaleCurveVar(FNiagaraTypeDefinition(UNiagaraDataInterfaceCurve::StaticClass()), TEXT("LifetimeScaleCurve"));
111 Ветка препроцессора — #if WITH_EDITOR
112   Если (UNiagaraDataInterfaceCurve* LifetimeCurve = LifetimeScaleCurveDIWeak.Get())
114     Вызывает LifetimeCurve->OnChanged().RemoveAll(this)
118 Если (UNiagaraDataInterfaceCurve* LifetimeScaleCurveDI = Cast<UNiagaraDataInterfaceCurve>(ExposedParameters.GetDataInterface(LifetimeScaleCurveVar)))
120   Записывает в LifetimeScaleCurveDIWeak значение LifetimeScaleCurveDI
121   Записывает в LifetimeScaleCurveDI->Curve значение LifetimeScaleCurve
123   Ветка препроцессора — #if WITH_EDITOR
124     Вызывает LifetimeScaleCurveDI->UpdateLUT()
125     Вызывает LifetimeScaleCurveDI->OnChanged().AddUObject(this, &UCEClonerLifetimeExtension::OnLifetimeScaleCurveChanged)
```

<a id="sym-861216"></a>

## UCEClonerLifetimeExtension::OnLifetimeScaleCurveChanged

Plugins/VirtualProduction/ClonerEffector/Source/ClonerEffector/Private/Cloner/Extensions/CEClonerLifetimeExtension.cpp, строка 130 · function

```
void UCEClonerLifetimeExtension::OnLifetimeScaleCurveChanged()
```

AST · строки 130–137

```
132 Если (const UNiagaraDataInterfaceCurve* LifetimeCurve = LifetimeScaleCurveDIWeak.Get())
134   Записывает в LifetimeScaleCurve значение LifetimeCurve->Curve
135   Вызывает MarkExtensionDirty()
```

<a id="sym-861217"></a>

## UCEClonerLifetimeExtension::PostEditChangeProperty

Plugins/VirtualProduction/ClonerEffector/Source/ClonerEffector/Private/Cloner/Extensions/CEClonerLifetimeExtension.cpp, строка 149 · function

```
void UCEClonerLifetimeExtension::PostEditChangeProperty(FPropertyChangedEvent & InPropertyChangedEvent)
```

AST · строки 149–154

```
151 Вызывает Super::PostEditChangeProperty(InPropertyChangedEvent)
153 Вызывает PropertyChangeDispatcher.OnPropertyChanged(this, InPropertyChangedEvent)
```

<a id="sym-861218"></a>

## UCEClonerMeshRendererExtension::UCEClonerMeshRendererExtension

Plugins/VirtualProduction/ClonerEffector/Source/ClonerEffector/Private/Cloner/Extensions/CEClonerMeshRendererExtension.cpp, строка 21 · function

```
UCEClonerMeshRendererExtension::UCEClonerMeshRendererExtension()
```

AST · строки 21–29

```
22 Инициализирует — : UCEClonerExtensionBase( TEXT("MeshRenderer") , 1)
27 Объявляет — static ConstructorHelpers::FObjectFinder<UMaterialInterface> DefaultMaterialFinder(UCEClonerEffectorSettings::DefaultMaterialPath);
28 Записывает в OverrideMaterial значение DefaultMaterialFinder.Object
```

<a id="sym-861219"></a>

## UCEClonerMeshRendererExtension::SetMeshRenderMode

Plugins/VirtualProduction/ClonerEffector/Source/ClonerEffector/Private/Cloner/Extensions/CEClonerMeshRendererExtension.cpp, строка 31 · function

```
void UCEClonerMeshRendererExtension::SetMeshRenderMode(ECEClonerMeshRenderMode InMode)
```

AST · строки 31–40

```
33 Если (InMode == MeshRenderMode)
35   Завершает вызов без значения
38 Записывает в MeshRenderMode значение InMode
39 Вызывает MarkExtensionDirty()
```

<a id="sym-861220"></a>

## UCEClonerMeshRendererExtension::SetMeshFacingMode

Plugins/VirtualProduction/ClonerEffector/Source/ClonerEffector/Private/Cloner/Extensions/CEClonerMeshRendererExtension.cpp, строка 42 · function

```
void UCEClonerMeshRendererExtension::SetMeshFacingMode(ENiagaraMeshFacingMode InMode)
```

AST · строки 42–51

```
44 Если (MeshFacingMode == InMode)
46   Завершает вызов без значения
49 Записывает в MeshFacingMode значение InMode
50 Вызывает OnOverrideMaterialOptionsChanged()
```

<a id="sym-861221"></a>

## UCEClonerMeshRendererExtension::SetMeshCastShadows

Plugins/VirtualProduction/ClonerEffector/Source/ClonerEffector/Private/Cloner/Extensions/CEClonerMeshRendererExtension.cpp, строка 53 · function

```
void UCEClonerMeshRendererExtension::SetMeshCastShadows(bool InbCastShadows)
```

AST · строки 53–62

```
55 Если (bMeshCastShadows == InbCastShadows)
57   Завершает вызов без значения
60 Записывает в bMeshCastShadows значение InbCastShadows
61 Вызывает OnOverrideMaterialOptionsChanged()
```

<a id="sym-861222"></a>

## UCEClonerMeshRendererExtension::SetDefaultMeshes

Plugins/VirtualProduction/ClonerEffector/Source/ClonerEffector/Private/Cloner/Extensions/CEClonerMeshRendererExtension.cpp, строка 64 · function

```
void UCEClonerMeshRendererExtension::SetDefaultMeshes(const TArray<TObjectPtr<UStaticMesh>> & InMeshes)
```

AST · строки 64–68

```
66 Записывает в DefaultMeshes значение InMeshes
67 Вызывает OnOverrideMaterialOptionsChanged()
```

<a id="sym-861223"></a>

## UCEClonerMeshRendererExtension::SetDefaultMeshes

Plugins/VirtualProduction/ClonerEffector/Source/ClonerEffector/Private/Cloner/Extensions/CEClonerMeshRendererExtension.cpp, строка 70 · function

```
void UCEClonerMeshRendererExtension::SetDefaultMeshes(const TArray<UStaticMesh * > & InMeshes)
```

AST · строки 70–80

```
72 Вызывает DefaultMeshes.Empty(InMeshes.Num())
74 Вызывает Algo::Transform(InMeshes, DefaultMeshes, [](UStaticMesh* InMesh)->TObjectPtr<UStaticMesh> { return InMesh; })
79 Вызывает OnOverrideMaterialOptionsChanged()
```

<a id="sym-861224"></a>

## UCEClonerMeshRendererExtension::SetDefaultMeshes::__anon9a98a1cb0102

Plugins/VirtualProduction/ClonerEffector/Source/ClonerEffector/Private/Cloner/Extensions/CEClonerMeshRendererExtension.cpp, строка 75 · function

```
TObjectPtr<UStaticMesh> UCEClonerMeshRendererExtension::SetDefaultMeshes::__anon9a98a1cb0102(UStaticMesh* InMesh)
```

Лямбда AST · строки 75–77

```
74 Захват лямбды — []
76 Возвращает InMesh
```

<a id="sym-861225"></a>

## UCEClonerMeshRendererExtension::GetDefaultMeshes

Plugins/VirtualProduction/ClonerEffector/Source/ClonerEffector/Private/Cloner/Extensions/CEClonerMeshRendererExtension.cpp, строка 82 · function

```
void UCEClonerMeshRendererExtension::GetDefaultMeshes(TArray<UStaticMesh * > & OutMeshes) const
```

AST · строки 82–89

```
84 Вызывает OutMeshes.Empty(DefaultMeshes.Num())
85 Вызывает Algo::Transform(DefaultMeshes, OutMeshes, [](const TObjectPtr<UStaticMesh>& InMesh)->UStaticMesh* { return InMesh; })
```

<a id="sym-861226"></a>

## UCEClonerMeshRendererExtension::GetDefaultMeshes::__anon9a98a1cb0202

Plugins/VirtualProduction/ClonerEffector/Source/ClonerEffector/Private/Cloner/Extensions/CEClonerMeshRendererExtension.cpp, строка 86 · function

```
UStaticMesh * UCEClonerMeshRendererExtension::GetDefaultMeshes::__anon9a98a1cb0202(const TObjectPtr<UStaticMesh>& InMesh)
```

Лямбда AST · строки 86–88

```
85 Захват лямбды — []
87 Возвращает InMesh
```

<a id="sym-861227"></a>

## UCEClonerMeshRendererExtension::SetVisualizeEffectors

Plugins/VirtualProduction/ClonerEffector/Source/ClonerEffector/Private/Cloner/Extensions/CEClonerMeshRendererExtension.cpp, строка 91 · function

```
void UCEClonerMeshRendererExtension::SetVisualizeEffectors(bool bInVisualize)
```

AST · строки 91–100

```
93 Если (bVisualizeEffectors == bInVisualize)
95   Завершает вызов без значения
98 Записывает в bVisualizeEffectors значение bInVisualize
99 Вызывает OnOverrideMaterialOptionsChanged()
```

<a id="sym-861228"></a>

## UCEClonerMeshRendererExtension::SetUseOverrideMaterial

Plugins/VirtualProduction/ClonerEffector/Source/ClonerEffector/Private/Cloner/Extensions/CEClonerMeshRendererExtension.cpp, строка 102 · function

```
void UCEClonerMeshRendererExtension::SetUseOverrideMaterial(bool bInOverride)
```

AST · строки 102–111

```
104 Если (bUseOverrideMaterial == bInOverride)
106   Завершает вызов без значения
109 Записывает в bUseOverrideMaterial значение bInOverride
110 Вызывает OnOverrideMaterialOptionsChanged()
```

<a id="sym-861229"></a>

## UCEClonerMeshRendererExtension::SetOverrideMaterial

Plugins/VirtualProduction/ClonerEffector/Source/ClonerEffector/Private/Cloner/Extensions/CEClonerMeshRendererExtension.cpp, строка 113 · function

```
void UCEClonerMeshRendererExtension::SetOverrideMaterial(UMaterialInterface * InMaterial)
```

AST · строки 113–122

```
115 Если (OverrideMaterial == InMaterial)
117   Завершает вызов без значения
120 Записывает в OverrideMaterial значение InMaterial
121 Вызывает OnOverrideMaterialOptionsChanged()
```

<a id="sym-861230"></a>

## UCEClonerMeshRendererExtension::SetSortTranslucentParticles

Plugins/VirtualProduction/ClonerEffector/Source/ClonerEffector/Private/Cloner/Extensions/CEClonerMeshRendererExtension.cpp, строка 124 · function

```
void UCEClonerMeshRendererExtension::SetSortTranslucentParticles(bool bInSort)
```

AST · строки 124–133

```
126 Если (bSortTranslucentParticles == bInSort)
128   Завершает вызов без значения
131 Записывает в bSortTranslucentParticles значение bInSort
132 Вызывает OnOverrideMaterialOptionsChanged()
```

<a id="sym-861231"></a>

## UCEClonerMeshRendererExtension::OnExtensionParametersChanged

Plugins/VirtualProduction/ClonerEffector/Source/ClonerEffector/Private/Cloner/Extensions/CEClonerMeshRendererExtension.cpp, строка 135 · function

```
void UCEClonerMeshRendererExtension::OnExtensionParametersChanged(UCEClonerComponent * InComponent)
```

AST · строки 135–142

```
137 Вызывает Super::OnExtensionParametersChanged(InComponent)
139 Объявляет — FNiagaraUserRedirectionParameterStore& ExposedParameters = InComponent->GetOverrideParameters();
140 Объявляет — static const FNiagaraVariable MeshModeVar(FNiagaraTypeDefinition(StaticEnum<ECEClonerMeshRenderMode>()), TEXT("MeshRenderMode"));
141 Вызывает ExposedParameters.SetParameterValue<int32>(static_cast<int32>(MeshRenderMode), MeshModeVar)
```

<a id="sym-861232"></a>

## UCEClonerMeshRendererExtension::GetClonerMeshesMaterialCount

Plugins/VirtualProduction/ClonerEffector/Source/ClonerEffector/Private/Cloner/Extensions/CEClonerMeshRendererExtension.cpp, строка 144 · function

```
int32 UCEClonerMeshRendererExtension::GetClonerMeshesMaterialCount() const
```

AST · строки 144–171

```
146 Объявляет — int32 MaterialCount = 0;
148 Объявляет — UCEClonerComponent* const ClonerComponent = GetClonerComponent();
149 Если (!ClonerComponent)
151   Возвращает MaterialCount
154 Объявляет — const UNiagaraDataInterfaceArrayMesh* const MeshArrayDI = UE::ClonerEffector::FindMeshArrayDataInterface(ClonerComponent);
155 Если (!MeshArrayDI)
157   Возвращает MaterialCount
160 Перебор — for (const FNiagaraMeshRendererMeshPropertiesBase& MeshProperties : MeshArrayDI->MeshData)
162   Если (!MeshProperties.Mesh)
164     Переходит к следующей итерации — continue;
167   Обновляет MaterialCount операцией += с MeshProperties.Mesh->GetNumSections(/** LOD */0)
170 Возвращает MaterialCount
```

<a id="sym-861233"></a>

## UCEClonerMeshRendererExtension::GetOverrideMeshesMaterials

Plugins/VirtualProduction/ClonerEffector/Source/ClonerEffector/Private/Cloner/Extensions/CEClonerMeshRendererExtension.cpp, строка 173 · function

```
TArray<FNiagaraMeshMaterialOverride> UCEClonerMeshRendererExtension::GetOverrideMeshesMaterials() const
```

AST · строки 173–198

```
175 Объявляет — TArray<FNiagaraMeshMaterialOverride> MaterialOverrides;
177 Объявляет — const bool bOverrideMaterial = bUseOverrideMaterial || bVisualizeEffectors;
179 Если (bOverrideMaterial)
182   Объявляет — const int32 MaterialCount = GetClonerMeshesMaterialCount();
183   Вызывает MaterialOverrides.Reserve(MaterialCount)
185   Объявляет — UMaterialInterface* OverrideMeshesMaterial = bVisualizeEffectors ? LoadObject<UMaterialInterface>(nullptr, UCEClonerEffectorSettings::DefaultMaterialPath) : OverrideMaterial.Get();
189   Цикл — for (int32 Index = 0; Index < MaterialCount; Index++)
191     Объявляет — FNiagaraMeshMaterialOverride MaterialOverride;
192     Записывает в MaterialOverride.ExplicitMat значение OverrideMeshesMaterial
193     Вызывает MaterialOverrides.Add(MaterialOverride)
197 Возвращает MaterialOverrides
```

<a id="sym-861234"></a>

## UCEClonerMeshRendererExtension::OnOverrideMaterialOptionsChanged

Plugins/VirtualProduction/ClonerEffector/Source/ClonerEffector/Private/Cloner/Extensions/CEClonerMeshRendererExtension.cpp, строка 200 · function

```
void UCEClonerMeshRendererExtension::OnOverrideMaterialOptionsChanged()
```

AST · строки 200–219

```
202 Объявляет — using namespace UE::ClonerEffector::Utilities;
204 Если (IsValid(OverrideMaterial) && !IsMaterialUsageFlagSet(OverrideMaterial))
206   Вызывает UE_LOGF(LogCECloner, Warning, "%ls : The override material (%ls) you wish to use does not have the required usage flag (bUsedWithNiagaraMeshParticles) to work with the cloner, enable the flag on the material and save the asset", *GetClonerComponent()->GetOwner()->GetActorNameOrLabel(), *OverrideMaterial->GetMaterial()->GetPathName())
208   Ветка препроцессора — #if WITH_EDITOR
209     Вызывает ShowWarning(FText::Format(GetMaterialWarningText(), 1))
212   Записывает в OverrideMaterial значение nullptr
215 Если (UCEClonerComponent* ClonerComponent = GetClonerComponent())
217   Вызывает ClonerComponent->RefreshClonerMeshes()
```

<a id="sym-861235"></a>

## UCEClonerMeshRendererExtension::OnUpdateClonerMeshes

Plugins/VirtualProduction/ClonerEffector/Source/ClonerEffector/Private/Cloner/Extensions/CEClonerMeshRendererExtension.cpp, строка 221 · function

```
bool UCEClonerMeshRendererExtension::OnUpdateClonerMeshes(TArray<FNiagaraMeshRendererMeshPropertiesBase> & InOutMeshes)
```

AST · строки 221–292

```
223 Вызывает Super::OnUpdateClonerMeshes(InOutMeshes)
225 Объявляет — UCEClonerComponent* const ClonerComponent = GetClonerComponent();
226 Если (!ClonerComponent)
228   Возвращает false
231 Объявляет — UCEClonerLayoutBase* const Layout = GetClonerLayout();
232 Если (!Layout)
234   Возвращает false
237 Объявляет — UNiagaraMeshRendererProperties* const MeshRenderer = Layout->GetMeshRenderer();
238 Если (!MeshRenderer)
240   Возвращает false
244 Вызывает MeshRenderer->Meshes.Empty()
245 Записывает в MeshRenderer->FacingMode значение MeshFacingMode
246 Записывает в MeshRenderer->bCastShadows значение bMeshCastShadows
247 Записывает в MeshRenderer->SortMode значение bSortTranslucentParticles ? ENiagaraSortMode::ViewDepth : ENiagaraSortMode::None
249 Объявляет — bool bMeshDataChanged = false;
252 Если (ClonerComponent->GetAttachmentCount() == 0)
254   Объявляет — const TArray<TObjectPtr<UStaticMesh>>& NewDefaultMeshes = GetDefaultMeshes();
256   Записывает в bMeshDataChanged значение InOutMeshes.Num() != NewDefaultMeshes.Num()
257   Вызывает InOutMeshes.SetNum(NewDefaultMeshes.Num())
259   Цикл — for (int32 MeshIndex = 0; MeshIndex < NewDefaultMeshes.Num(); MeshIndex++)
261     Объявляет — UStaticMesh* DefaultMesh = NewDefaultMeshes[MeshIndex].Get();
262     Если (DefaultMesh && DefaultMesh->GetNumTriangles(0) <= 0)
264       Записывает в DefaultMesh значение nullptr
267     Объявляет — FNiagaraMeshRendererMeshPropertiesBase& MeshProperties = InOutMeshes[MeshIndex];
269     Записывает в bMeshDataChanged значение bMeshDataChanged || MeshProperties.Mesh != DefaultMesh || !MeshProperties.Scale.Equals(ClonerComponent->GetGlobalScale()) || !MeshProperties.Rotation.Equals(ClonerComponent->GetGlobalRotation())
274     Записывает в MeshProperties.Mesh значение DefaultMesh
275     Записывает в MeshProperties.Scale значение ClonerComponent->GetGlobalScale()
276     Записывает в MeshProperties.Rotation значение ClonerComponent->GetGlobalRotation()
281 Объявляет — TArray<FNiagaraMeshMaterialOverride> OverrideMaterials = GetOverrideMeshesMaterials();
282 Объявляет — const bool bOverrideMaterials = bUseOverrideMaterial || bVisualizeEffectors;
284 Записывает в bMeshDataChanged значение bMeshDataChanged || MeshRenderer->bOverrideMaterials != bOverrideMaterials || MeshRenderer->OverrideMaterials != OverrideMaterials
288 Записывает в MeshRenderer->bOverrideMaterials значение bOverrideMaterials
289 Записывает в MeshRenderer->OverrideMaterials значение MoveTemp(OverrideMaterials)
291 Возвращает bMeshDataChanged
```

<a id="sym-861236"></a>

## UCEClonerMeshRendererExtension::PostTransacted

Plugins/VirtualProduction/ClonerEffector/Source/ClonerEffector/Private/Cloner/Extensions/CEClonerMeshRendererExtension.cpp, строка 308 · function

```
void UCEClonerMeshRendererExtension::PostTransacted(const FTransactionObjectEvent & InTransactionEvent)
```

AST · строки 308–340

```
310 Вызывает Super::PostTransacted(InTransactionEvent)
312 Если (InTransactionEvent.GetEventType() == ETransactionObjectEventType::UndoRedo)
314   Если (InTransactionEvent.GetChangedProperties().Contains(GET_MEMBER_NAME_CHECKED(UCEClonerMeshRendererExtension, DefaultMeshes)))
316     Если (UCEClonerComponent* ClonerComponent = GetClonerComponent())
319       Если (!ClonerComponent->IsActive())
321         Вызывает ClonerComponent->SetActiveFlag(true)
322         Вызывает FTSTicker::GetCoreTicker().AddTicker(FTickerDelegate::CreateWeakLambda(this, [this](float) { if (UCEClonerComponent* ClonerComponent = GetClonerComponent()) { ClonerComponent->RefreshClonerMeshes(); } return false; }))
333       Иначе
335         Вызывает ClonerComponent->DestroyInstanceNotComponent()
```

<a id="sym-861237"></a>

## UCEClonerMeshRendererExtension::PostTransacted::__anon9a98a1cb0302

Plugins/VirtualProduction/ClonerEffector/Source/ClonerEffector/Private/Cloner/Extensions/CEClonerMeshRendererExtension.cpp, строка 323 · function

```
UCEClonerMeshRendererExtension::PostTransacted::__anon9a98a1cb0302(float)
```

Лямбда AST · строки 323–330

```
322 Захват лямбды — [this]
324 Если (UCEClonerComponent* ClonerComponent = GetClonerComponent())
326   Вызывает ClonerComponent->RefreshClonerMeshes()
329 Возвращает false
```

<a id="sym-861238"></a>

## UCEClonerMeshRendererExtension::PostEditChangeProperty

Plugins/VirtualProduction/ClonerEffector/Source/ClonerEffector/Private/Cloner/Extensions/CEClonerMeshRendererExtension.cpp, строка 342 · function

```
void UCEClonerMeshRendererExtension::PostEditChangeProperty(FPropertyChangedEvent & InPropertyChangedEvent)
```

AST · строки 342–347

```
344 Вызывает Super::PostEditChangeProperty(InPropertyChangedEvent)
346 Вызывает PropertyChangeDispatcher.OnPropertyChanged(this, InPropertyChangedEvent)
```

<a id="sym-861239"></a>

## UCEClonerProgressExtension::UCEClonerProgressExtension

Plugins/VirtualProduction/ClonerEffector/Source/ClonerEffector/Private/Cloner/Extensions/CEClonerProgressExtension.cpp, строка 7 · function

```
UCEClonerProgressExtension::UCEClonerProgressExtension()
```

AST · строки 7–12

```
8 Инициализирует — : UCEClonerExtensionBase( TEXT("Progress") , 0 )
12 Пустое тело функции.
```

<a id="sym-861240"></a>

## UCEClonerProgressExtension::SetInvertProgress

Plugins/VirtualProduction/ClonerEffector/Source/ClonerEffector/Private/Cloner/Extensions/CEClonerProgressExtension.cpp, строка 14 · function

```
void UCEClonerProgressExtension::SetInvertProgress(bool bInInvertProgress)
```

AST · строки 14–23

```
16 Если (bInvertProgress == bInInvertProgress)
18   Завершает вызов без значения
21 Записывает в bInvertProgress значение bInInvertProgress
22 Вызывает MarkExtensionDirty()
```

<a id="sym-861241"></a>

## UCEClonerProgressExtension::SetProgress

Plugins/VirtualProduction/ClonerEffector/Source/ClonerEffector/Private/Cloner/Extensions/CEClonerProgressExtension.cpp, строка 25 · function

```
void UCEClonerProgressExtension::SetProgress(float InProgress)
```

AST · строки 25–36

```
27 Записывает в InProgress значение FMath::Clamp(InProgress, 0, 1)
29 Если (FMath::IsNearlyEqual(Progress, InProgress))
31   Завершает вызов без значения
34 Записывает в Progress значение InProgress
35 Вызывает MarkExtensionDirty()
```

<a id="sym-861242"></a>

## UCEClonerProgressExtension::OnExtensionParametersChanged

Plugins/VirtualProduction/ClonerEffector/Source/ClonerEffector/Private/Cloner/Extensions/CEClonerProgressExtension.cpp, строка 38 · function

```
void UCEClonerProgressExtension::OnExtensionParametersChanged(UCEClonerComponent * InComponent)
```

AST · строки 38–43

```
40 Вызывает Super::OnExtensionParametersChanged(InComponent)
42 Вызывает InComponent->SetFloatParameter(TEXT("ParticleProgress"), Progress * (bInvertProgress ? -1 : 1))
```

<a id="sym-861243"></a>

## UCEClonerProgressExtension::PostEditChangeProperty

Plugins/VirtualProduction/ClonerEffector/Source/ClonerEffector/Private/Cloner/Extensions/CEClonerProgressExtension.cpp, строка 53 · function

```
void UCEClonerProgressExtension::PostEditChangeProperty(FPropertyChangedEvent & InPropertyChangedEvent)
```

AST · строки 53–58

```
55 Вызывает Super::PostEditChangeProperty(InPropertyChangedEvent)
57 Вызывает PropertyChangeDispatcher.OnPropertyChanged(this, InPropertyChangedEvent)
```

<a id="sym-861244"></a>

## UCEClonerRangeExtension::UCEClonerRangeExtension

Plugins/VirtualProduction/ClonerEffector/Source/ClonerEffector/Private/Cloner/Extensions/CEClonerRangeExtension.cpp, строка 7 · function

```
UCEClonerRangeExtension::UCEClonerRangeExtension()
```

AST · строки 7–12

```
8 Инициализирует — : UCEClonerExtensionBase( TEXT("Range") , 0 )
12 Пустое тело функции.
```

<a id="sym-861245"></a>

## UCEClonerRangeExtension::SetRangeEnabled

Plugins/VirtualProduction/ClonerEffector/Source/ClonerEffector/Private/Cloner/Extensions/CEClonerRangeExtension.cpp, строка 14 · function

```
void UCEClonerRangeExtension::SetRangeEnabled(bool bInRangeEnabled)
```

AST · строки 14–23

```
16 Если (bRangeEnabled == bInRangeEnabled)
18   Завершает вызов без значения
21 Записывает в bRangeEnabled значение bInRangeEnabled
22 Вызывает MarkExtensionDirty()
```

<a id="sym-861246"></a>

## UCEClonerRangeExtension::SetRangeMirrored

Plugins/VirtualProduction/ClonerEffector/Source/ClonerEffector/Private/Cloner/Extensions/CEClonerRangeExtension.cpp, строка 25 · function

```
void UCEClonerRangeExtension::SetRangeMirrored(bool bInMirrored)
```

AST · строки 25–34

```
27 Если (bRangeMirrored == bInMirrored)
29   Завершает вызов без значения
32 Записывает в bRangeMirrored значение bInMirrored
33 Вызывает MarkExtensionDirty()
```

<a id="sym-861247"></a>

## UCEClonerRangeExtension::SetRangeOffsetMin

Plugins/VirtualProduction/ClonerEffector/Source/ClonerEffector/Private/Cloner/Extensions/CEClonerRangeExtension.cpp, строка 36 · function

```
void UCEClonerRangeExtension::SetRangeOffsetMin(const FVector & InRangeOffsetMin)
```

AST · строки 36–45

```
38 Если (RangeOffsetMin == InRangeOffsetMin)
40   Завершает вызов без значения
43 Записывает в RangeOffsetMin значение InRangeOffsetMin
44 Вызывает MarkExtensionDirty()
```

<a id="sym-861248"></a>

## UCEClonerRangeExtension::SetRangeOffsetMax

Plugins/VirtualProduction/ClonerEffector/Source/ClonerEffector/Private/Cloner/Extensions/CEClonerRangeExtension.cpp, строка 47 · function

```
void UCEClonerRangeExtension::SetRangeOffsetMax(const FVector & InRangeOffsetMax)
```

AST · строки 47–56

```
49 Если (RangeOffsetMax == InRangeOffsetMax)
51   Завершает вызов без значения
54 Записывает в RangeOffsetMax значение InRangeOffsetMax
55 Вызывает MarkExtensionDirty()
```

<a id="sym-861249"></a>

## UCEClonerRangeExtension::SetRangeRotationMin

Plugins/VirtualProduction/ClonerEffector/Source/ClonerEffector/Private/Cloner/Extensions/CEClonerRangeExtension.cpp, строка 58 · function

```
void UCEClonerRangeExtension::SetRangeRotationMin(const FRotator & InRangeRotationMin)
```

AST · строки 58–67

```
60 Если (RangeRotationMin == InRangeRotationMin)
62   Завершает вызов без значения
65 Записывает в RangeRotationMin значение InRangeRotationMin
66 Вызывает MarkExtensionDirty()
```

<a id="sym-861250"></a>

## UCEClonerRangeExtension::SetRangeRotationMax

Plugins/VirtualProduction/ClonerEffector/Source/ClonerEffector/Private/Cloner/Extensions/CEClonerRangeExtension.cpp, строка 69 · function

```
void UCEClonerRangeExtension::SetRangeRotationMax(const FRotator & InRangeRotationMax)
```

AST · строки 69–78

```
71 Если (RangeRotationMax == InRangeRotationMax)
73   Завершает вызов без значения
76 Записывает в RangeRotationMax значение InRangeRotationMax
77 Вызывает MarkExtensionDirty()
```

<a id="sym-861251"></a>

## UCEClonerRangeExtension::SetRangeScaleUniform

Plugins/VirtualProduction/ClonerEffector/Source/ClonerEffector/Private/Cloner/Extensions/CEClonerRangeExtension.cpp, строка 80 · function

```
void UCEClonerRangeExtension::SetRangeScaleUniform(bool bInRangeScaleUniform)
```

AST · строки 80–89

```
82 Если (bRangeScaleUniform == bInRangeScaleUniform)
84   Завершает вызов без значения
87 Записывает в bRangeScaleUniform значение bInRangeScaleUniform
88 Вызывает MarkExtensionDirty()
```

<a id="sym-861252"></a>

## UCEClonerRangeExtension::SetRangeScaleMin

Plugins/VirtualProduction/ClonerEffector/Source/ClonerEffector/Private/Cloner/Extensions/CEClonerRangeExtension.cpp, строка 91 · function

```
void UCEClonerRangeExtension::SetRangeScaleMin(const FVector & InRangeScaleMin)
```

AST · строки 91–100

```
93 Если (RangeScaleMin == InRangeScaleMin)
95   Завершает вызов без значения
98 Записывает в RangeScaleMin значение InRangeScaleMin
99 Вызывает MarkExtensionDirty()
```

<a id="sym-861253"></a>

## UCEClonerRangeExtension::SetRangeScaleMax

Plugins/VirtualProduction/ClonerEffector/Source/ClonerEffector/Private/Cloner/Extensions/CEClonerRangeExtension.cpp, строка 102 · function

```
void UCEClonerRangeExtension::SetRangeScaleMax(const FVector & InRangeScaleMax)
```

AST · строки 102–111

```
104 Если (RangeScaleMax == InRangeScaleMax)
106   Завершает вызов без значения
109 Записывает в RangeScaleMax значение InRangeScaleMax
110 Вызывает MarkExtensionDirty()
```

<a id="sym-861254"></a>

## UCEClonerRangeExtension::SetRangeScaleUniformMin

Plugins/VirtualProduction/ClonerEffector/Source/ClonerEffector/Private/Cloner/Extensions/CEClonerRangeExtension.cpp, строка 113 · function

```
void UCEClonerRangeExtension::SetRangeScaleUniformMin(float InRangeScaleUniformMin)
```

AST · строки 113–122

```
115 Если (RangeScaleUniformMin == InRangeScaleUniformMin)
117   Завершает вызов без значения
120 Записывает в RangeScaleUniformMin значение InRangeScaleUniformMin
121 Вызывает MarkExtensionDirty()
```

<a id="sym-861255"></a>

## UCEClonerRangeExtension::SetRangeScaleUniformMax

Plugins/VirtualProduction/ClonerEffector/Source/ClonerEffector/Private/Cloner/Extensions/CEClonerRangeExtension.cpp, строка 124 · function

```
void UCEClonerRangeExtension::SetRangeScaleUniformMax(float InRangeScaleUniformMax)
```

AST · строки 124–133

```
126 Если (RangeScaleUniformMax == InRangeScaleUniformMax)
128   Завершает вызов без значения
131 Записывает в RangeScaleUniformMax значение InRangeScaleUniformMax
132 Вызывает MarkExtensionDirty()
```

<a id="sym-861256"></a>

## UCEClonerRangeExtension::OnExtensionParametersChanged

Plugins/VirtualProduction/ClonerEffector/Source/ClonerEffector/Private/Cloner/Extensions/CEClonerRangeExtension.cpp, строка 135 · function

```
void UCEClonerRangeExtension::OnExtensionParametersChanged(UCEClonerComponent * InComponent)
```

AST · строки 135–175

```
137 Вызывает Super::OnExtensionParametersChanged(InComponent)
139 Если (bRangeMirrored)
141   Записывает в RangeOffsetMin значение -RangeOffsetMax
142   Записывает в RangeRotationMin значение -1 * RangeRotationMax
145 Записывает в RangeScaleUniformMin значение FMath::Clamp(RangeScaleUniformMin, UE_KINDA_SMALL_NUMBER, RangeScaleUniformMax)
146 Записывает в RangeScaleUniformMax значение FMath::Max3(RangeScaleUniformMin, RangeScaleUniformMax, UE_KINDA_SMALL_NUMBER)
148 Записывает в RangeScaleMin.X значение FMath::Clamp(RangeScaleMin.X, UE_KINDA_SMALL_NUMBER, RangeScaleMax.X)
149 Записывает в RangeScaleMin.Y значение FMath::Clamp(RangeScaleMin.Y, UE_KINDA_SMALL_NUMBER, RangeScaleMax.Y)
150 Записывает в RangeScaleMin.Z значение FMath::Clamp(RangeScaleMin.Z, UE_KINDA_SMALL_NUMBER, RangeScaleMax.Z)
152 Записывает в RangeScaleMax.X значение FMath::Max3<double>(RangeScaleMin.X, RangeScaleMax.X, UE_KINDA_SMALL_NUMBER)
153 Записывает в RangeScaleMax.Y значение FMath::Max3<double>(RangeScaleMin.Y, RangeScaleMax.Y, UE_KINDA_SMALL_NUMBER)
154 Записывает в RangeScaleMax.Z значение FMath::Max3<double>(RangeScaleMin.Z, RangeScaleMax.Z, UE_KINDA_SMALL_NUMBER)
156 Вызывает InComponent->SetBoolParameter(TEXT("RangeEnabled"), bRangeEnabled)
158 Вызывает InComponent->SetVectorParameter(TEXT("RangeOffsetMin"), RangeOffsetMin)
160 Вызывает InComponent->SetVectorParameter(TEXT("RangeOffsetMax"), RangeOffsetMax)
162 Вызывает InComponent->SetVariableQuat(TEXT("RangeRotationMin"), RangeRotationMin.Quaternion())
164 Вызывает InComponent->SetVariableQuat(TEXT("RangeRotationMax"), RangeRotationMax.Quaternion())
166 Вызывает InComponent->SetBoolParameter(TEXT("RangeScaleUniform"), bRangeScaleUniform)
168 Вызывает InComponent->SetVectorParameter(TEXT("RangeScaleMin"), RangeScaleMin)
170 Вызывает InComponent->SetVectorParameter(TEXT("RangeScaleMax"), RangeScaleMax)
172 Вызывает InComponent->SetFloatParameter(TEXT("RangeScaleUniformMin"), RangeScaleUniformMin)
174 Вызывает InComponent->SetFloatParameter(TEXT("RangeScaleUniformMax"), RangeScaleUniformMax)
```

<a id="sym-861257"></a>

## UCEClonerRangeExtension::PostEditChangeProperty

Plugins/VirtualProduction/ClonerEffector/Source/ClonerEffector/Private/Cloner/Extensions/CEClonerRangeExtension.cpp, строка 194 · function

```
void UCEClonerRangeExtension::PostEditChangeProperty(FPropertyChangedEvent & InPropertyChangedEvent)
```

AST · строки 194–199

```
196 Вызывает Super::PostEditChangeProperty(InPropertyChangedEvent)
198 Вызывает PropertyChangeDispatcher.OnPropertyChanged(this, InPropertyChangedEvent)
```

<a id="sym-861258"></a>

## UCEClonerStepExtension::UCEClonerStepExtension

Plugins/VirtualProduction/ClonerEffector/Source/ClonerEffector/Private/Cloner/Extensions/CEClonerStepExtension.cpp, строка 7 · function

```
UCEClonerStepExtension::UCEClonerStepExtension()
```

AST · строки 7–12

```
8 Инициализирует — : UCEClonerExtensionBase( TEXT("Step") , 0 )
12 Пустое тело функции.
```

<a id="sym-861259"></a>

## UCEClonerStepExtension::SetDeltaStepEnabled

Plugins/VirtualProduction/ClonerEffector/Source/ClonerEffector/Private/Cloner/Extensions/CEClonerStepExtension.cpp, строка 14 · function

```
void UCEClonerStepExtension::SetDeltaStepEnabled(bool bInEnabled)
```

AST · строки 14–23

```
16 Если (bDeltaStepEnabled == bInEnabled)
18   Завершает вызов без значения
21 Записывает в bDeltaStepEnabled значение bInEnabled
22 Вызывает MarkExtensionDirty()
```

<a id="sym-861260"></a>

## UCEClonerStepExtension::SetDeltaStepPosition

Plugins/VirtualProduction/ClonerEffector/Source/ClonerEffector/Private/Cloner/Extensions/CEClonerStepExtension.cpp, строка 25 · function

```
void UCEClonerStepExtension::SetDeltaStepPosition(const FVector & InPosition)
```

AST · строки 25–34

```
27 Если (InPosition.Equals(DeltaStepPosition))
29   Завершает вызов без значения
32 Записывает в DeltaStepPosition значение InPosition
33 Вызывает MarkExtensionDirty()
```

<a id="sym-861261"></a>

## UCEClonerStepExtension::SetDeltaStepRotation

Plugins/VirtualProduction/ClonerEffector/Source/ClonerEffector/Private/Cloner/Extensions/CEClonerStepExtension.cpp, строка 36 · function

```
void UCEClonerStepExtension::SetDeltaStepRotation(const FRotator & InRotation)
```

AST · строки 36–45

```
38 Если (InRotation.Equals(DeltaStepRotation))
40   Завершает вызов без значения
43 Записывает в DeltaStepRotation значение InRotation
44 Вызывает MarkExtensionDirty()
```

<a id="sym-861262"></a>

## UCEClonerStepExtension::SetDeltaStepScale

Plugins/VirtualProduction/ClonerEffector/Source/ClonerEffector/Private/Cloner/Extensions/CEClonerStepExtension.cpp, строка 47 · function

```
void UCEClonerStepExtension::SetDeltaStepScale(const FVector & InScale)
```

AST · строки 47–56

```
49 Если (InScale.Equals(DeltaStepScale))
51   Завершает вызов без значения
54 Записывает в DeltaStepScale значение InScale
55 Вызывает MarkExtensionDirty()
```

<a id="sym-861263"></a>

## UCEClonerStepExtension::OnExtensionParametersChanged

Plugins/VirtualProduction/ClonerEffector/Source/ClonerEffector/Private/Cloner/Extensions/CEClonerStepExtension.cpp, строка 58 · function

```
void UCEClonerStepExtension::OnExtensionParametersChanged(UCEClonerComponent * InComponent)
```

AST · строки 58–69

```
60 Вызывает Super::OnExtensionParametersChanged(InComponent)
62 Вызывает InComponent->SetBoolParameter(TEXT("DeltaStepEnabled"), bDeltaStepEnabled)
64 Вызывает InComponent->SetVectorParameter(TEXT("DeltaStepPosition"), DeltaStepPosition)
66 Вызывает InComponent->SetVectorParameter(TEXT("DeltaStepRotation"), FVector(DeltaStepRotation.Roll, DeltaStepRotation.Pitch, DeltaStepRotation.Yaw))
68 Вызывает InComponent->SetVectorParameter(TEXT("DeltaStepScale"), DeltaStepScale)
```

<a id="sym-861264"></a>

## UCEClonerStepExtension::PostEditChangeProperty

Plugins/VirtualProduction/ClonerEffector/Source/ClonerEffector/Private/Cloner/Extensions/CEClonerStepExtension.cpp, строка 81 · function

```
void UCEClonerStepExtension::PostEditChangeProperty(FPropertyChangedEvent & InPropertyChangedEvent)
```

AST · строки 81–86

```
83 Вызывает Super::PostEditChangeProperty(InPropertyChangedEvent)
85 Вызывает PropertyChangeDispatcher.OnPropertyChanged(this, InPropertyChangedEvent)
```

<a id="sym-861265"></a>

## UCEClonerTextureExtension::PostEditChangeProperty

Plugins/VirtualProduction/ClonerEffector/Source/ClonerEffector/Private/Cloner/Extensions/CEClonerTextureExtension.cpp, строка 26 · function

```
void UCEClonerTextureExtension::PostEditChangeProperty(FPropertyChangedEvent & InPropertyChangedEvent)
```

AST · строки 26–31

```
28 Вызывает Super::PostEditChangeProperty(InPropertyChangedEvent)
30 Вызывает PropertyChangeDispatcher.OnPropertyChanged(this, InPropertyChangedEvent)
```

<a id="sym-861266"></a>

## UCEClonerTextureExtension::UCEClonerTextureExtension

Plugins/VirtualProduction/ClonerEffector/Source/ClonerEffector/Private/Cloner/Extensions/CEClonerTextureExtension.cpp, строка 34 · function

```
UCEClonerTextureExtension::UCEClonerTextureExtension()
```

AST · строки 34–39

```
35 Инициализирует — : UCEClonerExtensionBase( TEXT("Texture") , 0 )
39 Пустое тело функции.
```

<a id="sym-861267"></a>

## UCEClonerTextureExtension::SetTextureEnabled

Plugins/VirtualProduction/ClonerEffector/Source/ClonerEffector/Private/Cloner/Extensions/CEClonerTextureExtension.cpp, строка 41 · function

```
void UCEClonerTextureExtension::SetTextureEnabled(bool bInEnabled)
```

AST · строки 41–50

```
43 Если (bTextureEnabled == bInEnabled)
45   Завершает вызов без значения
48 Записывает в bTextureEnabled значение bInEnabled
49 Вызывает MarkExtensionDirty()
```

<a id="sym-861268"></a>

## UCEClonerTextureExtension::SetTextureProvider

Plugins/VirtualProduction/ClonerEffector/Source/ClonerEffector/Private/Cloner/Extensions/CEClonerTextureExtension.cpp, строка 52 · function

```
void UCEClonerTextureExtension::SetTextureProvider(ECEClonerTextureProvider InProvider)
```

AST · строки 52–61

```
54 Если (TextureProvider == InProvider)
56   Завершает вызов без значения
59 Записывает в TextureProvider значение InProvider
60 Вызывает MarkExtensionDirty()
```

<a id="sym-861269"></a>

## UCEClonerTextureExtension::SetCustomTextureAsset

Plugins/VirtualProduction/ClonerEffector/Source/ClonerEffector/Private/Cloner/Extensions/CEClonerTextureExtension.cpp, строка 63 · function

```
void UCEClonerTextureExtension::SetCustomTextureAsset(UTexture * InTexture)
```

AST · строки 63–72

```
65 Если (CustomTextureAsset == InTexture)
67   Завершает вызов без значения
70 Записывает в CustomTextureAsset значение InTexture
71 Вызывает MarkExtensionDirty()
```

<a id="sym-861270"></a>

## UCEClonerTextureExtension::SetTextureUVProvider

Plugins/VirtualProduction/ClonerEffector/Source/ClonerEffector/Private/Cloner/Extensions/CEClonerTextureExtension.cpp, строка 74 · function

```
void UCEClonerTextureExtension::SetTextureUVProvider(ECEClonerTextureProvider InProvider)
```

AST · строки 74–83

```
76 Если (TextureUVProvider == InProvider)
78   Завершает вызов без значения
81 Записывает в TextureUVProvider значение InProvider
82 Вызывает MarkExtensionDirty()
```

<a id="sym-861271"></a>

## UCEClonerTextureExtension::SetCustomTextureUVPlane

Plugins/VirtualProduction/ClonerEffector/Source/ClonerEffector/Private/Cloner/Extensions/CEClonerTextureExtension.cpp, строка 85 · function

```
void UCEClonerTextureExtension::SetCustomTextureUVPlane(ECEClonerPlane InPlane)
```

AST · строки 85–94

```
87 Если (CustomTextureUVPlane == InPlane)
89   Завершает вызов без значения
92 Записывает в CustomTextureUVPlane значение InPlane
93 Вызывает MarkExtensionDirty()
```

<a id="sym-861272"></a>

## UCEClonerTextureExtension::SetCustomTextureUVOffset

Plugins/VirtualProduction/ClonerEffector/Source/ClonerEffector/Private/Cloner/Extensions/CEClonerTextureExtension.cpp, строка 96 · function

```
void UCEClonerTextureExtension::SetCustomTextureUVOffset(const FVector2D & InOffset)
```

AST · строки 96–105

```
98 Если (CustomTextureUVOffset.Equals(InOffset))
100   Завершает вызов без значения
103 Записывает в CustomTextureUVOffset значение InOffset
104 Вызывает MarkExtensionDirty()
```

<a id="sym-861273"></a>

## UCEClonerTextureExtension::SetCustomTextureUVRotation

Plugins/VirtualProduction/ClonerEffector/Source/ClonerEffector/Private/Cloner/Extensions/CEClonerTextureExtension.cpp, строка 107 · function

```
void UCEClonerTextureExtension::SetCustomTextureUVRotation(float InRotation)
```

AST · строки 107–116

```
109 Если (FMath::IsNearlyEqual(CustomTextureUVRotation, InRotation))
111   Завершает вызов без значения
114 Записывает в CustomTextureUVRotation значение InRotation
115 Вызывает MarkExtensionDirty()
```

<a id="sym-861274"></a>

## UCEClonerTextureExtension::SetCustomTextureUVScale

Plugins/VirtualProduction/ClonerEffector/Source/ClonerEffector/Private/Cloner/Extensions/CEClonerTextureExtension.cpp, строка 118 · function

```
void UCEClonerTextureExtension::SetCustomTextureUVScale(const FVector2D & InScale)
```

AST · строки 118–127

```
120 Если (CustomTextureUVScale.Equals(InScale))
122   Завершает вызов без значения
125 Записывает в CustomTextureUVScale значение InScale
126 Вызывает MarkExtensionDirty()
```

<a id="sym-861275"></a>

## UCEClonerTextureExtension::SetCustomTextureUVClamp

Plugins/VirtualProduction/ClonerEffector/Source/ClonerEffector/Private/Cloner/Extensions/CEClonerTextureExtension.cpp, строка 129 · function

```
void UCEClonerTextureExtension::SetCustomTextureUVClamp(bool bInClamp)
```

AST · строки 129–138

```
131 Если (bCustomTextureUVClamp == bInClamp)
133   Завершает вызов без значения
136 Записывает в bCustomTextureUVClamp значение bInClamp
137 Вызывает MarkExtensionDirty()
```

<a id="sym-861276"></a>

## UCEClonerTextureExtension::OnExtensionParametersChanged

Plugins/VirtualProduction/ClonerEffector/Source/ClonerEffector/Private/Cloner/Extensions/CEClonerTextureExtension.cpp, строка 140 · function

```
void UCEClonerTextureExtension::OnExtensionParametersChanged(UCEClonerComponent * InComponent)
```

AST · строки 140–219

```
142 Вызывает Super::OnExtensionParametersChanged(InComponent)
144 Объявляет — const UCEClonerLayoutBase* ActiveLayout = InComponent->GetActiveLayout();
146 Если (!ActiveLayout)
148   Завершает вызов без значения
151 Объявляет — UNiagaraMeshRendererProperties* MeshRenderer = ActiveLayout->GetMeshRenderer();
153 Если (!MeshRenderer)
155   Завершает вызов без значения
158 Объявляет — FNiagaraRendererMaterialScalarParameter* TextureEnabledParameter = MeshRenderer->MaterialParameters.ScalarParameters.FindByPredicate( [](const FNiagaraRendererMaterialScalarParameter& InMaterialParameter) { return InMaterialParameter.MaterialParameterName == TEXT("ClonerTextureEnabled"); } );
165 Если (!TextureEnabledParameter)
167   Записывает в TextureEnabledParameter значение &MeshRenderer->MaterialParameters.ScalarParameters.AddDefaulted_GetRef()
168   Записывает в TextureEnabledParameter->MaterialParameterName значение TEXT("ClonerTextureEnabled")
171 Записывает в TextureEnabledParameter->Value значение bTextureEnabled ? 1.0 : 0.0
173 Объявляет — FNiagaraRendererMaterialTextureParameter* MaterialTextureParameter = MeshRenderer->MaterialParameters.TextureParameters.FindByPredicate( [](const FNiagaraRendererMaterialTextureParameter& InMaterialParameter) { return InMaterialParameter.MaterialParameterName == TEXT("ClonerTexture"); } );
180 Если (!MaterialTextureParameter)
182   Записывает в MaterialTextureParameter значение &MeshRenderer->MaterialParameters.TextureParameters.AddDefaulted_GetRef()
183   Записывает в MaterialTextureParameter->MaterialParameterName значение TEXT("ClonerTexture")
186 Если (TextureProvider == ECEClonerTextureProvider::Constraint)
188   Если (const UCEClonerConstraintExtension* ConstraintExtension = InComponent->GetExtension<UCEClonerConstraintExtension>())
190     Записывает в MaterialTextureParameter->Texture значение ConstraintExtension->GetTextureAsset()
193 Иначе
193   Если (TextureProvider == ECEClonerTextureProvider::Displacement)
195     Если (const UCEClonerDisplacementExtension* DisplacementExtension = InComponent->GetExtension<UCEClonerDisplacementExtension>())
197       Записывает в MaterialTextureParameter->Texture значение DisplacementExtension->GetDisplacementTextureAsset()
200   Иначе
202     Записывает в MaterialTextureParameter->Texture значение CustomTextureAsset
205 Объявляет — FNiagaraUserRedirectionParameterStore& ExposedParameters = InComponent->GetOverrideParameters();
207 Вызывает InComponent->SetVariableInt(TEXT("TextureUVIndex"), static_cast<int32>(TextureUVProvider))
209 Объявляет — static const FNiagaraVariable TexturePlaneVar(FNiagaraTypeDefinition(StaticEnum<ECEClonerPlane>()), TEXT("CustomTextureUVPlane"));
210 Вызывает ExposedParameters.SetParameterValue<int32>(static_cast<int32>(CustomTextureUVPlane), TexturePlaneVar)
212 Вызывает InComponent->SetVariableVec2(TEXT("CustomTextureUVOffset"), CustomTextureUVOffset)
214 Вызывает InComponent->SetFloatParameter(TEXT("CustomTextureUVRotation"), CustomTextureUVRotation)
216 Вызывает InComponent->SetVariableVec2(TEXT("CustomTextureUVScale"), CustomTextureUVScale)
218 Вызывает InComponent->SetVariableBool(TEXT("CustomTextureUVClamp"), bCustomTextureUVClamp)
```

<a id="sym-861277"></a>

## UCEClonerTextureExtension::OnExtensionParametersChanged::__anon97d07fd80102

Plugins/VirtualProduction/ClonerEffector/Source/ClonerEffector/Private/Cloner/Extensions/CEClonerTextureExtension.cpp, строка 160 · function

```
UCEClonerTextureExtension::OnExtensionParametersChanged::__anon97d07fd80102(const FNiagaraRendererMaterialScalarParameter& InMaterialParameter)
```

Лямбда AST · строки 160–162

```
159 Захват лямбды — []
161 Возвращает InMaterialParameter.MaterialParameterName == TEXT("ClonerTextureEnabled")
```

<a id="sym-861278"></a>

## UCEClonerTextureExtension::OnExtensionParametersChanged::__anon97d07fd80202

Plugins/VirtualProduction/ClonerEffector/Source/ClonerEffector/Private/Cloner/Extensions/CEClonerTextureExtension.cpp, строка 175 · function

```
UCEClonerTextureExtension::OnExtensionParametersChanged::__anon97d07fd80202(const FNiagaraRendererMaterialTextureParameter& InMaterialParameter)
```

Лямбда AST · строки 175–177

```
174 Захват лямбды — []
176 Возвращает InMaterialParameter.MaterialParameterName == TEXT("ClonerTexture")
```

<a id="sym-861279"></a>

## UCEClonerTextureExtension::IsLayoutSupported

Plugins/VirtualProduction/ClonerEffector/Source/ClonerEffector/Private/Cloner/Extensions/CEClonerTextureExtension.cpp, строка 221 · function

```
bool UCEClonerTextureExtension::IsLayoutSupported(const UCEClonerLayoutBase * InLayout) const
```

AST · строки 221–224

```
223 Возвращает InLayout->IsA<UCEClonerGridLayout>()
```

<a id="sym-861280"></a>

## UCEClonerTextureExtension::OnExtensionDirtied

Plugins/VirtualProduction/ClonerEffector/Source/ClonerEffector/Private/Cloner/Extensions/CEClonerTextureExtension.cpp, строка 226 · function

```
void UCEClonerTextureExtension::OnExtensionDirtied(const UCEClonerExtensionBase * InExtension)
```

AST · строки 226–239

```
228 Если (TextureProvider == ECEClonerTextureProvider::Displacement || TextureProvider == ECEClonerTextureProvider::Constraint || TextureUVProvider == ECEClonerTextureProvider::Displacement || TextureUVProvider == ECEClonerTextureProvider::Constraint)
233   Если (InExtension->IsA<UCEClonerConstraintExtension>() || InExtension->IsA<UCEClonerDisplacementExtension>())
236     Вызывает MarkExtensionDirty()
```

<a id="sym-861281"></a>

## UCEClonerCircleLayout::SetCount

Plugins/VirtualProduction/ClonerEffector/Source/ClonerEffector/Private/Cloner/Layouts/CEClonerCircleLayout.cpp, строка 7 · function

```
void UCEClonerCircleLayout::SetCount(int32 InCount)
```

AST · строки 7–16

```
9 Если (Count == InCount)
11   Завершает вызов без значения
14 Записывает в Count значение InCount
15 Вызывает MarkLayoutDirty()
```

<a id="sym-861282"></a>

## UCEClonerCircleLayout::SetRingCount

Plugins/VirtualProduction/ClonerEffector/Source/ClonerEffector/Private/Cloner/Layouts/CEClonerCircleLayout.cpp, строка 18 · function

```
void UCEClonerCircleLayout::SetRingCount(int32 InCount)
```

AST · строки 18–28

```
20 Записывает в InCount значение FMath::Max(1, InCount)
21 Если (RingCount == InCount)
23   Завершает вызов без значения
26 Записывает в RingCount значение InCount
27 Вызывает MarkLayoutDirty()
```

<a id="sym-861283"></a>

## UCEClonerCircleLayout::SetRadius

Plugins/VirtualProduction/ClonerEffector/Source/ClonerEffector/Private/Cloner/Layouts/CEClonerCircleLayout.cpp, строка 30 · function

```
void UCEClonerCircleLayout::SetRadius(float InRadius)
```

AST · строки 30–39

```
32 Если (Radius == InRadius)
34   Завершает вызов без значения
37 Записывает в Radius значение InRadius
38 Вызывает MarkLayoutDirty()
```

<a id="sym-861284"></a>

## UCEClonerCircleLayout::SetAngleStart

Plugins/VirtualProduction/ClonerEffector/Source/ClonerEffector/Private/Cloner/Layouts/CEClonerCircleLayout.cpp, строка 41 · function

```
void UCEClonerCircleLayout::SetAngleStart(float InAngleStart)
```

AST · строки 41–50

```
43 Если (AngleStart == InAngleStart)
45   Завершает вызов без значения
48 Записывает в AngleStart значение InAngleStart
49 Вызывает MarkLayoutDirty()
```

<a id="sym-861285"></a>

## UCEClonerCircleLayout::SetAngleRatio

Plugins/VirtualProduction/ClonerEffector/Source/ClonerEffector/Private/Cloner/Layouts/CEClonerCircleLayout.cpp, строка 52 · function

```
void UCEClonerCircleLayout::SetAngleRatio(float InAngleRatio)
```

AST · строки 52–61

```
54 Если (AngleRatio == InAngleRatio)
56   Завершает вызов без значения
59 Записывает в AngleRatio значение InAngleRatio
60 Вызывает MarkLayoutDirty()
```

<a id="sym-861286"></a>

## UCEClonerCircleLayout::SetOrientMesh

Plugins/VirtualProduction/ClonerEffector/Source/ClonerEffector/Private/Cloner/Layouts/CEClonerCircleLayout.cpp, строка 63 · function

```
void UCEClonerCircleLayout::SetOrientMesh(bool bInOrientMesh)
```

AST · строки 63–72

```
65 Если (bOrientMesh == bInOrientMesh)
67   Завершает вызов без значения
70 Записывает в bOrientMesh значение bInOrientMesh
71 Вызывает MarkLayoutDirty()
```

<a id="sym-861287"></a>

## UCEClonerCircleLayout::SetPlane

Plugins/VirtualProduction/ClonerEffector/Source/ClonerEffector/Private/Cloner/Layouts/CEClonerCircleLayout.cpp, строка 74 · function

```
void UCEClonerCircleLayout::SetPlane(ECEClonerPlane InPlane)
```

AST · строки 74–83

```
76 Если (Plane == InPlane)
78   Завершает вызов без значения
81 Записывает в Plane значение InPlane
82 Вызывает MarkLayoutDirty()
```

<a id="sym-861288"></a>

## UCEClonerCircleLayout::SetRotation

Plugins/VirtualProduction/ClonerEffector/Source/ClonerEffector/Private/Cloner/Layouts/CEClonerCircleLayout.cpp, строка 85 · function

```
void UCEClonerCircleLayout::SetRotation(const FRotator & InRotation)
```

AST · строки 85–94

```
87 Если (Rotation == InRotation)
89   Завершает вызов без значения
92 Записывает в Rotation значение InRotation
93 Вызывает MarkLayoutDirty()
```

<a id="sym-861289"></a>

## UCEClonerCircleLayout::SetScale

Plugins/VirtualProduction/ClonerEffector/Source/ClonerEffector/Private/Cloner/Layouts/CEClonerCircleLayout.cpp, строка 96 · function

```
void UCEClonerCircleLayout::SetScale(const FVector & InScale)
```

AST · строки 96–105

```
98 Если (Scale == InScale)
100   Завершает вызов без значения
103 Записывает в Scale значение InScale
104 Вызывает MarkLayoutDirty()
```

<a id="sym-861290"></a>

## UCEClonerCircleLayout::PostEditChangeProperty

Plugins/VirtualProduction/ClonerEffector/Source/ClonerEffector/Private/Cloner/Layouts/CEClonerCircleLayout.cpp, строка 121 · function

```
void UCEClonerCircleLayout::PostEditChangeProperty(FPropertyChangedEvent & InPropertyChangedEvent)
```

AST · строки 121–126

```
123 Вызывает Super::PostEditChangeProperty(InPropertyChangedEvent)
125 Вызывает PropertyChangeDispatcher.OnPropertyChanged(this, InPropertyChangedEvent)
```

<a id="sym-861291"></a>

## UCEClonerCircleLayout::OnLayoutParametersChanged

Plugins/VirtualProduction/ClonerEffector/Source/ClonerEffector/Private/Cloner/Layouts/CEClonerCircleLayout.cpp, строка 129 · function

```
void UCEClonerCircleLayout::OnLayoutParametersChanged(UCEClonerComponent * InComponent)
```

AST · строки 129–163

```
131 Вызывает Super::OnLayoutParametersChanged(InComponent)
133 Вызывает InComponent->SetIntParameter(TEXT("CircleCount"), Count)
135 Вызывает InComponent->SetIntParameter(TEXT("CircleRingCount"), RingCount)
137 Вызывает InComponent->SetFloatParameter(TEXT("CircleRadius"), Radius)
139 Вызывает InComponent->SetFloatParameter(TEXT("CircleStart"), AngleStart)
141 Вызывает InComponent->SetFloatParameter(TEXT("CircleRatio"), AngleRatio)
143 Вызывает InComponent->SetBoolParameter(TEXT("MeshOrientAxisEnable"), bOrientMesh)
145 Объявляет — FVector CircleRotation(Rotation.Yaw, Rotation.Pitch, Rotation.Roll);
147 Если (Plane == ECEClonerPlane::XY)
149   Записывает в CircleRotation значение FVector(0)
151 Иначе
151   Если (Plane == ECEClonerPlane::YZ)
153     Записывает в CircleRotation значение FVector(0, 90, 0)
155   Иначе
155     Если (Plane == ECEClonerPlane::XZ)
157       Записывает в CircleRotation значение FVector(0, 0, 90)
160 Вызывает InComponent->SetVectorParameter(TEXT("CircleRotation"), CircleRotation)
162 Вызывает InComponent->SetVectorParameter(TEXT("CircleScale"), Scale)
```

<a id="sym-861292"></a>

## UCEClonerCylinderLayout::SetBaseCount

Plugins/VirtualProduction/ClonerEffector/Source/ClonerEffector/Private/Cloner/Layouts/CEClonerCylinderLayout.cpp, строка 7 · function

```
void UCEClonerCylinderLayout::SetBaseCount(int32 InBaseCount)
```

AST · строки 7–16

```
9 Если (BaseCount == InBaseCount)
11   Завершает вызов без значения
14 Записывает в BaseCount значение InBaseCount
15 Вызывает MarkLayoutDirty()
```

<a id="sym-861293"></a>

## UCEClonerCylinderLayout::SetHeightCount

Plugins/VirtualProduction/ClonerEffector/Source/ClonerEffector/Private/Cloner/Layouts/CEClonerCylinderLayout.cpp, строка 18 · function

```
void UCEClonerCylinderLayout::SetHeightCount(int32 InHeightCount)
```

AST · строки 18–27

```
20 Если (HeightCount == InHeightCount)
22   Завершает вызов без значения
25 Записывает в HeightCount значение InHeightCount
26 Вызывает MarkLayoutDirty()
```

<a id="sym-861294"></a>

## UCEClonerCylinderLayout::SetHeight

Plugins/VirtualProduction/ClonerEffector/Source/ClonerEffector/Private/Cloner/Layouts/CEClonerCylinderLayout.cpp, строка 29 · function

```
void UCEClonerCylinderLayout::SetHeight(float InHeight)
```

AST · строки 29–38

```
31 Если (Height == InHeight)
33   Завершает вызов без значения
36 Записывает в Height значение InHeight
37 Вызывает MarkLayoutDirty()
```

<a id="sym-861295"></a>

## UCEClonerCylinderLayout::SetRadius

Plugins/VirtualProduction/ClonerEffector/Source/ClonerEffector/Private/Cloner/Layouts/CEClonerCylinderLayout.cpp, строка 40 · function

```
void UCEClonerCylinderLayout::SetRadius(float InRadius)
```

AST · строки 40–49

```
42 Если (Radius == InRadius)
44   Завершает вызов без значения
47 Записывает в Radius значение InRadius
48 Вызывает MarkLayoutDirty()
```

<a id="sym-861296"></a>

## UCEClonerCylinderLayout::SetAngleStart

Plugins/VirtualProduction/ClonerEffector/Source/ClonerEffector/Private/Cloner/Layouts/CEClonerCylinderLayout.cpp, строка 51 · function

```
void UCEClonerCylinderLayout::SetAngleStart(float InAngleStart)
```

AST · строки 51–60

```
53 Если (AngleStart == InAngleStart)
55   Завершает вызов без значения
58 Записывает в AngleStart значение InAngleStart
59 Вызывает MarkLayoutDirty()
```

<a id="sym-861297"></a>

## UCEClonerCylinderLayout::SetAngleRatio

Plugins/VirtualProduction/ClonerEffector/Source/ClonerEffector/Private/Cloner/Layouts/CEClonerCylinderLayout.cpp, строка 62 · function

```
void UCEClonerCylinderLayout::SetAngleRatio(float InAngleRatio)
```

AST · строки 62–71

```
64 Если (AngleRatio == InAngleRatio)
66   Завершает вызов без значения
69 Записывает в AngleRatio значение InAngleRatio
70 Вызывает MarkLayoutDirty()
```

<a id="sym-861298"></a>

## UCEClonerCylinderLayout::SetOrientMesh

Plugins/VirtualProduction/ClonerEffector/Source/ClonerEffector/Private/Cloner/Layouts/CEClonerCylinderLayout.cpp, строка 73 · function

```
void UCEClonerCylinderLayout::SetOrientMesh(bool bInOrientMesh)
```

AST · строки 73–82

```
75 Если (bOrientMesh == bInOrientMesh)
77   Завершает вызов без значения
80 Записывает в bOrientMesh значение bInOrientMesh
81 Вызывает MarkLayoutDirty()
```

<a id="sym-861299"></a>

## UCEClonerCylinderLayout::SetPlane

Plugins/VirtualProduction/ClonerEffector/Source/ClonerEffector/Private/Cloner/Layouts/CEClonerCylinderLayout.cpp, строка 84 · function

```
void UCEClonerCylinderLayout::SetPlane(ECEClonerPlane InPlane)
```

AST · строки 84–93

```
86 Если (Plane == InPlane)
88   Завершает вызов без значения
91 Записывает в Plane значение InPlane
92 Вызывает MarkLayoutDirty()
```

<a id="sym-861300"></a>

## UCEClonerCylinderLayout::SetRotation

Plugins/VirtualProduction/ClonerEffector/Source/ClonerEffector/Private/Cloner/Layouts/CEClonerCylinderLayout.cpp, строка 95 · function

```
void UCEClonerCylinderLayout::SetRotation(const FRotator & InRotation)
```

AST · строки 95–104

```
97 Если (Rotation == InRotation)
99   Завершает вызов без значения
102 Записывает в Rotation значение InRotation
103 Вызывает MarkLayoutDirty()
```

<a id="sym-861301"></a>

## UCEClonerCylinderLayout::SetScale

Plugins/VirtualProduction/ClonerEffector/Source/ClonerEffector/Private/Cloner/Layouts/CEClonerCylinderLayout.cpp, строка 106 · function

```
void UCEClonerCylinderLayout::SetScale(const FVector & InScale)
```

AST · строки 106–115

```
108 Если (Scale == InScale)
110   Завершает вызов без значения
113 Записывает в Scale значение InScale
114 Вызывает MarkLayoutDirty()
```

<a id="sym-861302"></a>

## UCEClonerCylinderLayout::PostEditChangeProperty

Plugins/VirtualProduction/ClonerEffector/Source/ClonerEffector/Private/Cloner/Layouts/CEClonerCylinderLayout.cpp, строка 132 · function

```
void UCEClonerCylinderLayout::PostEditChangeProperty(FPropertyChangedEvent & InPropertyChangedEvent)
```

AST · строки 132–137

```
134 Вызывает Super::PostEditChangeProperty(InPropertyChangedEvent)
136 Вызывает PropertyChangeDispatcher.OnPropertyChanged(this, InPropertyChangedEvent)
```

<a id="sym-861303"></a>

## UCEClonerCylinderLayout::OnLayoutParametersChanged

Plugins/VirtualProduction/ClonerEffector/Source/ClonerEffector/Private/Cloner/Layouts/CEClonerCylinderLayout.cpp, строка 140 · function

```
void UCEClonerCylinderLayout::OnLayoutParametersChanged(UCEClonerComponent * InComponent)
```

AST · строки 140–176

```
142 Вызывает Super::OnLayoutParametersChanged(InComponent)
144 Вызывает InComponent->SetIntParameter(TEXT("CylinderBaseCount"), BaseCount)
146 Вызывает InComponent->SetIntParameter(TEXT("CylinderHeightCount"), HeightCount)
148 Вызывает InComponent->SetFloatParameter(TEXT("CylinderHeight"), Height)
150 Вызывает InComponent->SetFloatParameter(TEXT("CylinderRadius"), Radius)
152 Вызывает InComponent->SetFloatParameter(TEXT("CylinderRatio"), AngleRatio)
154 Вызывает InComponent->SetFloatParameter(TEXT("CylinderStart"), AngleStart)
156 Вызывает InComponent->SetBoolParameter(TEXT("MeshOrientAxisEnable"), bOrientMesh)
158 Объявляет — FVector CylinderRotation(Rotation.Yaw, Rotation.Pitch, Rotation.Roll);
160 Если (Plane == ECEClonerPlane::XY)
162   Записывает в CylinderRotation значение FVector(0)
164 Иначе
164   Если (Plane == ECEClonerPlane::YZ)
166     Записывает в CylinderRotation значение FVector(0, 90, 0)
168   Иначе
168     Если (Plane == ECEClonerPlane::XZ)
170       Записывает в CylinderRotation значение FVector(0, 0, 90)
173 Вызывает InComponent->SetVectorParameter(TEXT("CylinderRotation"), CylinderRotation)
175 Вызывает InComponent->SetVectorParameter(TEXT("CylinderScale"), Scale)
```

<a id="sym-861304"></a>

## UCEClonerFreePlacementLayout::PostEditChangeProperty

Plugins/VirtualProduction/ClonerEffector/Source/ClonerEffector/Private/Cloner/Layouts/CEClonerFreePlacementLayout.cpp, строка 13 · function

```
void UCEClonerFreePlacementLayout::PostEditChangeProperty(FPropertyChangedEvent & InPropertyChangedEvent)
```

AST · строки 13–18

```
15 Вызывает Super::PostEditChangeProperty(InPropertyChangedEvent)
17 Вызывает PropertyChangeDispatcher.OnPropertyChanged(this, InPropertyChangedEvent)
```

<a id="sym-861305"></a>

## UCEClonerFreePlacementLayout::OnLayoutActive

Plugins/VirtualProduction/ClonerEffector/Source/ClonerEffector/Private/Cloner/Layouts/CEClonerFreePlacementLayout.cpp, строка 21 · function

```
void UCEClonerFreePlacementLayout::OnLayoutActive()
```

AST · строки 21–40

```
23 Вызывает Super::OnLayoutActive()
25 Если (UCEClonerComponent* ClonerComponent = GetClonerComponent())
27   Вызывает UCEClonerComponent::OnClonerMeshUpdated().AddUObject(this, &UCEClonerFreePlacementLayout::OnClonerMeshUpdated)
29   Ветка препроцессора — #if WITH_EDITOR
30     Вызывает UCEClonerComponent::OnClonerActorAttached().AddUObject(this, &UCEClonerFreePlacementLayout::OnClonerActorAttached)
31     Вызывает UCEClonerComponent::OnClonerActorDetached().AddUObject(this, &UCEClonerFreePlacementLayout::OnClonerActorDetached)
34     Записывает в ClonerComponent->bSelectable значение false
37     Вызывает ApplyComponentsSettings()
```

<a id="sym-861306"></a>

## UCEClonerFreePlacementLayout::OnLayoutInactive

Plugins/VirtualProduction/ClonerEffector/Source/ClonerEffector/Private/Cloner/Layouts/CEClonerFreePlacementLayout.cpp, строка 42 · function

```
void UCEClonerFreePlacementLayout::OnLayoutInactive()
```

AST · строки 42–59

```
44 Вызывает Super::OnLayoutInactive()
46 Если (UCEClonerComponent* ClonerComponent = GetClonerComponent())
48   Вызывает UCEClonerComponent::OnClonerMeshUpdated().RemoveAll(this)
50   Ветка препроцессора — #if WITH_EDITOR
51     Вызывает UCEClonerComponent::OnClonerActorAttached().RemoveAll(this)
52     Вызывает UCEClonerComponent::OnClonerActorDetached().RemoveAll(this)
54     Записывает в ClonerComponent->bSelectable значение true
56     Вызывает RestoreComponentsSettings()
```

<a id="sym-861307"></a>

## UCEClonerFreePlacementLayout::OnLayoutParametersChanged

Plugins/VirtualProduction/ClonerEffector/Source/ClonerEffector/Private/Cloner/Layouts/CEClonerFreePlacementLayout.cpp, строка 61 · function

```
void UCEClonerFreePlacementLayout::OnLayoutParametersChanged(UCEClonerComponent * InComponent)
```

AST · строки 61–100

```
63 Вызывает Super::OnLayoutParametersChanged(InComponent)
65 Объявляет — const AActor* ClonerActor = GetClonerActor();
67 Если (!ClonerActor)
69   Завершает вызов без значения
72 Объявляет — const FNiagaraUserRedirectionParameterStore& ExposedParameters = InComponent->GetOverrideParameters();
74 Объявляет — static const FNiagaraVariable SpawnPositionsVar(FNiagaraTypeDefinition(UNiagaraDataInterfaceArrayFloat3::StaticClass()), TEXT("SpawnPositions"));
75 Объявляет — UNiagaraDataInterfaceArrayFloat3* PositionsDI = Cast<UNiagaraDataInterfaceArrayFloat3>(ExposedParameters.GetDataInterface(SpawnPositionsVar));
77 Если (!PositionsDI)
79   Завершает вызов без значения
82 Объявляет — const TArray<AActor*> RootActors = InComponent->GetClonerRootActors();
84 Объявляет — TArray<FVector3f>& Positions = PositionsDI->GetArrayReference();
85 Вызывает Positions.Empty(RootActors.Num())
88 Объявляет — const FTransform ClonerTransform = ClonerActor->GetActorTransform();
89 Перебор — for (const AActor* RootActor : RootActors)
91   Объявляет — FVector3f Position = FVector3f::ZeroVector;
93   Если (RootActor)
95     Записывает в Position значение FVector3f(RootActor->GetActorTransform().GetRelativeTransform(ClonerTransform).GetLocation())
98   Вызывает Positions.Add(Position)
```

<a id="sym-861308"></a>

## UCEClonerFreePlacementLayout::OnClonerMeshUpdated

Plugins/VirtualProduction/ClonerEffector/Source/ClonerEffector/Private/Cloner/Layouts/CEClonerFreePlacementLayout.cpp, строка 102 · function

```
void UCEClonerFreePlacementLayout::OnClonerMeshUpdated(UCEClonerComponent * InClonerComponent)
```

AST · строки 102–110

```
104 Если (InClonerComponent->GetActiveLayout() != this)
106   Завершает вызов без значения
109 Вызывает MarkLayoutDirty()
```

<a id="sym-861309"></a>

## UCEClonerFreePlacementLayout::OnClonerActorAttached

Plugins/VirtualProduction/ClonerEffector/Source/ClonerEffector/Private/Cloner/Layouts/CEClonerFreePlacementLayout.cpp, строка 113 · function

```
void UCEClonerFreePlacementLayout::OnClonerActorAttached(UCEClonerComponent * InClonerComponent,AActor * InActor)
```

AST · строки 113–121

```
115 Если (InClonerComponent->GetActiveLayout() != this)
117   Завершает вызов без значения
120 Вызывает ApplyComponentsSettings(InActor)
```

<a id="sym-861310"></a>

## UCEClonerFreePlacementLayout::OnClonerActorDetached

Plugins/VirtualProduction/ClonerEffector/Source/ClonerEffector/Private/Cloner/Layouts/CEClonerFreePlacementLayout.cpp, строка 123 · function

```
void UCEClonerFreePlacementLayout::OnClonerActorDetached(UCEClonerComponent * InClonerComponent,AActor * InActor)
```

AST · строки 123–131

```
125 Если (InClonerComponent->GetActiveLayout() != this)
127   Завершает вызов без значения
130 Вызывает RestoreComponentsSettings(InActor)
```

<a id="sym-861311"></a>

## UCEClonerFreePlacementLayout::ApplyComponentsSettings

Plugins/VirtualProduction/ClonerEffector/Source/ClonerEffector/Private/Cloner/Layouts/CEClonerFreePlacementLayout.cpp, строка 133 · function

```
void UCEClonerFreePlacementLayout::ApplyComponentsSettings()
```

AST · строки 133–149

```
135 Объявляет — const AActor* ClonerActor = GetClonerActor();
137 Если (!IsValid(ClonerActor))
139   Завершает вызов без значения
142 Объявляет — TArray<AActor*> AttachedActors;
143 Вызывает ClonerActor->GetAttachedActors(AttachedActors, /** Reset */true, /** IncludeChildren */true)
145 Перебор — for (AActor* AttachedActor : AttachedActors)
147   Вызывает ApplyComponentsSettings(AttachedActor)
```

<a id="sym-861312"></a>

## UCEClonerFreePlacementLayout::RestoreComponentsSettings

Plugins/VirtualProduction/ClonerEffector/Source/ClonerEffector/Private/Cloner/Layouts/CEClonerFreePlacementLayout.cpp, строка 151 · function

```
void UCEClonerFreePlacementLayout::RestoreComponentsSettings()
```

AST · строки 151–171

```
153 Объявляет — const AActor* ClonerActor = GetClonerActor();
155 Если (!IsValid(ClonerActor))
157   Завершает вызов без значения
160 Объявляет — TArray<AActor*> AttachedActors;
161 Вызывает ClonerActor->GetAttachedActors(AttachedActors, /** Reset */true, /** IncludeChildren */true)
163 Перебор — for (AActor* AttachedActor : AttachedActors)
165   Если (AttachedActor)
167     Вызывает AttachedActor->SetIsTemporarilyHiddenInEditor(true)
168     Вызывает RestoreComponentsSettings(AttachedActor)
```

<a id="sym-861313"></a>

## UCEClonerFreePlacementLayout::ApplyComponentsSettings

Plugins/VirtualProduction/ClonerEffector/Source/ClonerEffector/Private/Cloner/Layouts/CEClonerFreePlacementLayout.cpp, строка 173 · function

```
void UCEClonerFreePlacementLayout::ApplyComponentsSettings(AActor * InActor)
```

AST · строки 173–194

```
175 Если (!IsValid(InActor))
177   Завершает вызов без значения
180 Вызывает InActor->SetIsTemporarilyHiddenInEditor(false)
182 Объявляет — TArray<UPrimitiveComponent*> PrimitiveComponents;
183 Вызывает InActor->GetComponents(PrimitiveComponents)
185 Перебор — for (UPrimitiveComponent* PrimitiveComponent : PrimitiveComponents)
187   Если (PrimitiveComponent)
189     Вызывает PrimitiveComponent->SetRenderInMainPass(false)
190     Вызывает PrimitiveComponent->SetRenderInDepthPass(false)
191     Вызывает PrimitiveComponent->SetRenderCustomDepth(true)
```

<a id="sym-861314"></a>

## UCEClonerFreePlacementLayout::RestoreComponentsSettings

Plugins/VirtualProduction/ClonerEffector/Source/ClonerEffector/Private/Cloner/Layouts/CEClonerFreePlacementLayout.cpp, строка 196 · function

```
void UCEClonerFreePlacementLayout::RestoreComponentsSettings(AActor * InActor)
```

AST · строки 196–215

```
198 Если (!IsValid(InActor))
200   Завершает вызов без значения
203 Объявляет — TArray<UPrimitiveComponent*> PrimitiveComponents;
204 Вызывает InActor->GetComponents(PrimitiveComponents)
206 Перебор — for (UPrimitiveComponent* PrimitiveComponent : PrimitiveComponents)
208   Если (PrimitiveComponent)
210     Вызывает PrimitiveComponent->SetRenderInMainPass(true)
211     Вызывает PrimitiveComponent->SetRenderInDepthPass(true)
212     Вызывает PrimitiveComponent->SetRenderCustomDepth(false)
```

<a id="sym-861315"></a>

## UCEClonerGridLayout::SetCountX

Plugins/VirtualProduction/ClonerEffector/Source/ClonerEffector/Private/Cloner/Layouts/CEClonerGridLayout.cpp, строка 8 · function

```
void UCEClonerGridLayout::SetCountX(int32 InCountX)
```

AST · строки 8–17

```
10 Если (CountX == InCountX)
12   Завершает вызов без значения
15 Записывает в CountX значение InCountX
16 Вызывает MarkLayoutDirty()
```

<a id="sym-861316"></a>

## UCEClonerGridLayout::SetCountY

Plugins/VirtualProduction/ClonerEffector/Source/ClonerEffector/Private/Cloner/Layouts/CEClonerGridLayout.cpp, строка 19 · function

```
void UCEClonerGridLayout::SetCountY(int32 InCountY)
```

AST · строки 19–28

```
21 Если (CountY == InCountY)
23   Завершает вызов без значения
26 Записывает в CountY значение InCountY
27 Вызывает MarkLayoutDirty()
```

<a id="sym-861317"></a>

## UCEClonerGridLayout::SetCountZ

Plugins/VirtualProduction/ClonerEffector/Source/ClonerEffector/Private/Cloner/Layouts/CEClonerGridLayout.cpp, строка 30 · function

```
void UCEClonerGridLayout::SetCountZ(int32 InCountZ)
```

AST · строки 30–39

```
32 Если (CountZ == InCountZ)
34   Завершает вызов без значения
37 Записывает в CountZ значение InCountZ
38 Вызывает MarkLayoutDirty()
```

<a id="sym-861318"></a>

## UCEClonerGridLayout::SetSpacingX

Plugins/VirtualProduction/ClonerEffector/Source/ClonerEffector/Private/Cloner/Layouts/CEClonerGridLayout.cpp, строка 41 · function

```
void UCEClonerGridLayout::SetSpacingX(float InSpacingX)
```

AST · строки 41–50

```
43 Если (SpacingX == InSpacingX)
45   Завершает вызов без значения
48 Записывает в SpacingX значение InSpacingX
49 Вызывает MarkLayoutDirty()
```

<a id="sym-861319"></a>

## UCEClonerGridLayout::SetSpacingY

Plugins/VirtualProduction/ClonerEffector/Source/ClonerEffector/Private/Cloner/Layouts/CEClonerGridLayout.cpp, строка 52 · function

```
void UCEClonerGridLayout::SetSpacingY(float InSpacingY)
```

AST · строки 52–61

```
54 Если (SpacingY == InSpacingY)
56   Завершает вызов без значения
59 Записывает в SpacingY значение InSpacingY
60 Вызывает MarkLayoutDirty()
```

<a id="sym-861320"></a>

## UCEClonerGridLayout::SetSpacingZ

Plugins/VirtualProduction/ClonerEffector/Source/ClonerEffector/Private/Cloner/Layouts/CEClonerGridLayout.cpp, строка 63 · function

```
void UCEClonerGridLayout::SetSpacingZ(float InSpacingZ)
```

AST · строки 63–72

```
65 Если (SpacingZ == InSpacingZ)
67   Завершает вызов без значения
70 Записывает в SpacingZ значение InSpacingZ
71 Вызывает MarkLayoutDirty()
```

<a id="sym-861321"></a>

## UCEClonerGridLayout::SetTwistFactor

Plugins/VirtualProduction/ClonerEffector/Source/ClonerEffector/Private/Cloner/Layouts/CEClonerGridLayout.cpp, строка 74 · function

```
void UCEClonerGridLayout::SetTwistFactor(float InFactor)
```

AST · строки 74–83

```
76 Если (TwistFactor == InFactor)
78   Завершает вызов без значения
81 Записывает в TwistFactor значение InFactor
82 Вызывает MarkLayoutDirty()
```

<a id="sym-861322"></a>

## UCEClonerGridLayout::SetTwistAxis

Plugins/VirtualProduction/ClonerEffector/Source/ClonerEffector/Private/Cloner/Layouts/CEClonerGridLayout.cpp, строка 85 · function

```
void UCEClonerGridLayout::SetTwistAxis(ECEClonerAxis InAxis)
```

AST · строки 85–94

```
87 Если (TwistAxis == InAxis || InAxis == ECEClonerAxis::Custom)
89   Завершает вызов без значения
92 Записывает в TwistAxis значение InAxis
93 Вызывает MarkLayoutDirty()
```

<a id="sym-861323"></a>

## UCEClonerGridLayout::PostEditChangeProperty

Plugins/VirtualProduction/ClonerEffector/Source/ClonerEffector/Private/Cloner/Layouts/CEClonerGridLayout.cpp, строка 109 · function

```
void UCEClonerGridLayout::PostEditChangeProperty(FPropertyChangedEvent & InPropertyChangedEvent)
```

AST · строки 109–114

```
111 Вызывает Super::PostEditChangeProperty(InPropertyChangedEvent)
113 Вызывает PropertyChangeDispatcher.OnPropertyChanged(this, InPropertyChangedEvent)
```

<a id="sym-861324"></a>

## UCEClonerGridLayout::OnLayoutParametersChanged

Plugins/VirtualProduction/ClonerEffector/Source/ClonerEffector/Private/Cloner/Layouts/CEClonerGridLayout.cpp, строка 117 · function

```
void UCEClonerGridLayout::OnLayoutParametersChanged(UCEClonerComponent * InComponent)
```

AST · строки 117–134

```
119 Вызывает Super::OnLayoutParametersChanged(InComponent)
121 Вызывает InComponent->SetIntParameter(TEXT("GridCountX"), CountX)
123 Вызывает InComponent->SetIntParameter(TEXT("GridCountY"), CountY)
125 Вызывает InComponent->SetIntParameter(TEXT("GridCountZ"), CountZ)
127 Вызывает InComponent->SetVectorParameter(TEXT("GridSpacing"), FVector(SpacingX, SpacingY, SpacingZ))
129 Вызывает InComponent->SetFloatParameter(TEXT("TwistFactor"), TwistFactor / 100.f)
131 Объявляет — FNiagaraUserRedirectionParameterStore& ExposedParameters = InComponent->GetOverrideParameters();
132 Объявляет — static const FNiagaraVariable TwistAxisVar(FNiagaraTypeDefinition(StaticEnum<ENiagaraOrientationAxis>()), TEXT("TwistAxis"));
133 Вызывает ExposedParameters.SetParameterValue<int32>(static_cast<int32>(TwistAxis), TwistAxisVar)
```

<a id="sym-861325"></a>

## UCEClonerHoneycombLayout::SetPlane

Plugins/VirtualProduction/ClonerEffector/Source/ClonerEffector/Private/Cloner/Layouts/CEClonerHoneycombLayout.cpp, строка 8 · function

```
void UCEClonerHoneycombLayout::SetPlane(ECEClonerPlane InPlane)
```

AST · строки 8–22

```
10 Если (Plane == ECEClonerPlane::Custom)
12   Завершает вызов без значения
15 Если (Plane == InPlane)
17   Завершает вызов без значения
20 Записывает в Plane значение InPlane
21 Вызывает OnTwistAxisChanged()
```

<a id="sym-861326"></a>

## UCEClonerHoneycombLayout::SetWidthCount

Plugins/VirtualProduction/ClonerEffector/Source/ClonerEffector/Private/Cloner/Layouts/CEClonerHoneycombLayout.cpp, строка 24 · function

```
void UCEClonerHoneycombLayout::SetWidthCount(int32 InWidthCount)
```

AST · строки 24–33

```
26 Если (WidthCount == InWidthCount)
28   Завершает вызов без значения
31 Записывает в WidthCount значение InWidthCount
32 Вызывает MarkLayoutDirty()
```

<a id="sym-861327"></a>

## UCEClonerHoneycombLayout::SetHeightCount

Plugins/VirtualProduction/ClonerEffector/Source/ClonerEffector/Private/Cloner/Layouts/CEClonerHoneycombLayout.cpp, строка 35 · function

```
void UCEClonerHoneycombLayout::SetHeightCount(int32 InHeightCount)
```

AST · строки 35–44

```
37 Если (HeightCount == InHeightCount)
39   Завершает вызов без значения
42 Записывает в HeightCount значение InHeightCount
43 Вызывает MarkLayoutDirty()
```

<a id="sym-861328"></a>

## UCEClonerHoneycombLayout::SetWidthOffset

Plugins/VirtualProduction/ClonerEffector/Source/ClonerEffector/Private/Cloner/Layouts/CEClonerHoneycombLayout.cpp, строка 46 · function

```
void UCEClonerHoneycombLayout::SetWidthOffset(float InWidthOffset)
```

AST · строки 46–55

```
48 Если (WidthOffset == InWidthOffset)
50   Завершает вызов без значения
53 Записывает в WidthOffset значение InWidthOffset
54 Вызывает MarkLayoutDirty()
```

<a id="sym-861329"></a>

## UCEClonerHoneycombLayout::SetHeightOffset

Plugins/VirtualProduction/ClonerEffector/Source/ClonerEffector/Private/Cloner/Layouts/CEClonerHoneycombLayout.cpp, строка 57 · function

```
void UCEClonerHoneycombLayout::SetHeightOffset(float InHeightOffset)
```

AST · строки 57–66

```
59 Если (HeightOffset == InHeightOffset)
61   Завершает вызов без значения
64 Записывает в HeightOffset значение InHeightOffset
65 Вызывает MarkLayoutDirty()
```

<a id="sym-861330"></a>

## UCEClonerHoneycombLayout::SetHeightSpacing

Plugins/VirtualProduction/ClonerEffector/Source/ClonerEffector/Private/Cloner/Layouts/CEClonerHoneycombLayout.cpp, строка 68 · function

```
void UCEClonerHoneycombLayout::SetHeightSpacing(float InHeightSpacing)
```

AST · строки 68–77

```
70 Если (HeightSpacing == InHeightSpacing)
72   Завершает вызов без значения
75 Записывает в HeightSpacing значение InHeightSpacing
76 Вызывает MarkLayoutDirty()
```

<a id="sym-861331"></a>

## UCEClonerHoneycombLayout::SetWidthSpacing

Plugins/VirtualProduction/ClonerEffector/Source/ClonerEffector/Private/Cloner/Layouts/CEClonerHoneycombLayout.cpp, строка 79 · function

```
void UCEClonerHoneycombLayout::SetWidthSpacing(float InWidthSpacing)
```

AST · строки 79–88

```
81 Если (WidthSpacing == InWidthSpacing)
83   Завершает вызов без значения
86 Записывает в WidthSpacing значение InWidthSpacing
87 Вызывает MarkLayoutDirty()
```

<a id="sym-861332"></a>

## UCEClonerHoneycombLayout::SetTwistFactor

Plugins/VirtualProduction/ClonerEffector/Source/ClonerEffector/Private/Cloner/Layouts/CEClonerHoneycombLayout.cpp, строка 90 · function

```
void UCEClonerHoneycombLayout::SetTwistFactor(float InFactor)
```

AST · строки 90–99

```
92 Если (TwistFactor == InFactor)
94   Завершает вызов без значения
97 Записывает в TwistFactor значение InFactor
98 Вызывает MarkLayoutDirty()
```

<a id="sym-861333"></a>

## UCEClonerHoneycombLayout::SetTwistAxis

Plugins/VirtualProduction/ClonerEffector/Source/ClonerEffector/Private/Cloner/Layouts/CEClonerHoneycombLayout.cpp, строка 101 · function

```
void UCEClonerHoneycombLayout::SetTwistAxis(ECEClonerAxis InAxis)
```

AST · строки 101–110

```
103 Если (TwistAxis == InAxis || InAxis == ECEClonerAxis::Custom)
105   Завершает вызов без значения
108 Записывает в TwistAxis значение InAxis
109 Вызывает OnTwistAxisChanged()
```

<a id="sym-861334"></a>

## UCEClonerHoneycombLayout::PostEditChangeProperty

Plugins/VirtualProduction/ClonerEffector/Source/ClonerEffector/Private/Cloner/Layouts/CEClonerHoneycombLayout.cpp, строка 126 · function

```
void UCEClonerHoneycombLayout::PostEditChangeProperty(FPropertyChangedEvent & InPropertyChangedEvent)
```

AST · строки 126–131

```
128 Вызывает Super::PostEditChangeProperty(InPropertyChangedEvent)
130 Вызывает PropertyChangeDispatcher.OnPropertyChanged(this, InPropertyChangedEvent)
```

<a id="sym-861335"></a>

## UCEClonerHoneycombLayout::OnTwistAxisChanged

Plugins/VirtualProduction/ClonerEffector/Source/ClonerEffector/Private/Cloner/Layouts/CEClonerHoneycombLayout.cpp, строка 134 · function

```
void UCEClonerHoneycombLayout::OnTwistAxisChanged()
```

AST · строки 134–160

```
137 Если (Plane == ECEClonerPlane::XY)
139   Если (TwistAxis == ECEClonerAxis::Z)
141     Записывает в TwistAxis значение ECEClonerAxis::X
144 Иначе
144   Если (Plane == ECEClonerPlane::XZ)
146     Если (TwistAxis == ECEClonerAxis::Y)
148       Записывает в TwistAxis значение ECEClonerAxis::X
151   Иначе
151     Если (Plane == ECEClonerPlane::YZ)
153       Если (TwistAxis == ECEClonerAxis::X)
155         Записывает в TwistAxis значение ECEClonerAxis::Y
159 Вызывает MarkLayoutDirty()
```

<a id="sym-861336"></a>

## UCEClonerHoneycombLayout::OnLayoutParametersChanged

Plugins/VirtualProduction/ClonerEffector/Source/ClonerEffector/Private/Cloner/Layouts/CEClonerHoneycombLayout.cpp, строка 162 · function

```
void UCEClonerHoneycombLayout::OnLayoutParametersChanged(UCEClonerComponent * InComponent)
```

AST · строки 162–186

```
164 Вызывает Super::OnLayoutParametersChanged(InComponent)
166 Вызывает InComponent->SetIntParameter(TEXT("HoneycombWidthCount"), WidthCount)
168 Вызывает InComponent->SetIntParameter(TEXT("HoneycombHeightCount"), HeightCount)
170 Вызывает InComponent->SetFloatParameter(TEXT("HoneycombWidthOffset"), WidthOffset)
172 Вызывает InComponent->SetFloatParameter(TEXT("HoneycombHeightOffset"), HeightOffset)
174 Вызывает InComponent->SetFloatParameter(TEXT("HoneycombWidthSpacing"), WidthSpacing)
176 Вызывает InComponent->SetFloatParameter(TEXT("HoneycombHeightSpacing"), HeightSpacing)
178 Объявляет — FNiagaraUserRedirectionParameterStore& ExposedParameters = InComponent->GetOverrideParameters();
179 Объявляет — static const FNiagaraVariable HoneycombPlaneVar(FNiagaraTypeDefinition(StaticEnum<ECEClonerPlane>()), TEXT("HoneycombPlane"));
180 Вызывает ExposedParameters.SetParameterValue<int32>(static_cast<int32>(Plane), HoneycombPlaneVar)
182 Вызывает InComponent->SetFloatParameter(TEXT("TwistFactor"), TwistFactor / 100.f)
184 Объявляет — static const FNiagaraVariable TwistAxisVar(FNiagaraTypeDefinition(StaticEnum<ENiagaraOrientationAxis>()), TEXT("TwistAxis"));
185 Вызывает ExposedParameters.SetParameterValue<int32>(static_cast<int32>(TwistAxis), TwistAxisVar)
```

<a id="sym-861337"></a>

## UCEClonerLayoutBase::IsLayoutValid

Plugins/VirtualProduction/ClonerEffector/Source/ClonerEffector/Private/Cloner/Layouts/CEClonerLayoutBase.cpp, строка 35 · function

```
bool UCEClonerLayoutBase::IsLayoutValid() const
```

AST с фрагментами · строки 35–98

```
37 Если (LayoutName.IsNone() || LayoutAssetPath.IsEmpty())
39   Возвращает false
42 Объявляет — UCEClonerSubsystem* const ClonerSubsystem = UCEClonerSubsystem::Get();
43 Если (!ClonerSubsystem)
45   Возвращает false
48 Объявляет — const UNiagaraSystem* const TemplateNiagaraSystem = ClonerSubsystem->FindOrLoadTemplateNiagaraSystem(this);
49 Объявляет — const UNiagaraSystem* const BaseNiagaraSystem = ClonerSubsystem->FindOrLoadBaseNiagaraSystem();
51 Если (!TemplateNiagaraSystem || !BaseNiagaraSystem)
53   Вызывает UE_LOGF(LogCECloner, Warning, "Cloner layout %ls : Template system (%ls) or base system (%ls) is invalid", *LayoutName.ToString(), *LayoutAssetPath, LayoutBaseAssetPath)
54   Возвращает false
58 Объявляет — bool bIsSystemBasedOnBaseAsset = true;
61 Объявляет — TArray<FNiagaraVariable> TemplateSystemParameters;
62 Вызывает TemplateNiagaraSystem->GetExposedParameters().GetParameters(TemplateSystemParameters)
64 Объявляет — TArray<FNiagaraVariable> BaseSystemParameters;
65 Вызывает BaseNiagaraSystem->GetExposedParameters().GetParameters(BaseSystemParameters)
67 Перебор — for (const FNiagaraVariable& SystemParameter : BaseSystemParameters)
69   Если (!TemplateSystemParameters.Contains(SystemParameter))
71     Записывает в bIsSystemBasedOnBaseAsset значение false
72     Вызывает UE_LOGF(LogCECloner, Warning, "Cloner layout %ls : Template system (%ls) missing parameter (%ls) from base system (%ls)", *LayoutName.ToString(), *LayoutAssetPath, *SystemParameter.ToString(), LayoutBaseAssetPath)
73     Выходит из ближайшего цикла или switch — break;
78 Если (!bIsSystemBasedOnBaseAsset)
80   Вызывает UE_LOGF(LogCECloner, Warning, "Cloner layout %ls : Template system (%ls) is not based off base system (%ls)", *LayoutName.ToString(), *LayoutAssetPath, LayoutBaseAssetPath)
82 Ветка препроцессора — #if WITH_EDITOR
83   Операция — else { const FString LayoutSystemHash = GetLayoutHash()
87   Если (LayoutSystemHash.IsEmpty())
89     Вызывает UE_LOGF(LogCECloner, Warning, "Cloner layout %ls : Template system (%ls) hash could not be calculated", *LayoutName.ToString(), *LayoutAssetPath)
90     Возвращает false
93   Вызывает UE_LOGF(LogCECloner, Verbose, "Cloner layout %ls : Template system (%ls) hash is %ls", *LayoutName.ToString(), *LayoutAssetPath, *LayoutSystemHash)
94   Фрагмент с неоднозначным синтаксисом — }
97 Возвращает bIsSystemBasedOnBaseAsset
```

<a id="sym-861338"></a>

## UCEClonerLayoutBase::IsLayoutLoaded

Plugins/VirtualProduction/ClonerEffector/Source/ClonerEffector/Private/Cloner/Layouts/CEClonerLayoutBase.cpp, строка 100 · function

```
bool UCEClonerLayoutBase::IsLayoutLoaded() const
```

AST · строки 100–103

```
102 Возвращает !IsTemplate() && NiagaraSystem && MeshRenderer
```

<a id="sym-861339"></a>

## UCEClonerLayoutBase::LoadLayout

Plugins/VirtualProduction/ClonerEffector/Source/ClonerEffector/Private/Cloner/Layouts/CEClonerLayoutBase.cpp, строка 105 · function

```
void UCEClonerLayoutBase::LoadLayout()
```

AST с фрагментами · строки 105–192

```
107 Если (IsLayoutLoaded())
109   Завершает вызов без значения
113 Если (LoadRequestIdentifier != INDEX_NONE)
115   Завершает вызов без значения
119 Если (NiagaraSystem)
121   Если (IsSystemHashMatching())
123     Вызывает UE_LOGF(LogCECloner, Verbose, "%ls : Cloner layout %ls using cached system %ls", *GetClonerActor()->GetActorNameOrLabel(), *LayoutName.ToString(), *CachedSystemHash)
125     Вызывает CacheMeshRenderer()
126     Вызывает OnSystemLoaded()
127     Завершает вызов без значения
130   Объявляет — FString LayoutHash;
131   Ветка препроцессора — #if WITH_EDITOR
132     Записывает в LayoutHash значение GetLayoutHash()
135   Вызывает UE_LOGF(LogCECloner, Warning, "%ls : Cloner layout %ls skipping cached system %ls due to hash mismatch %ls", *GetClonerActor()->GetActorNameOrLabel(), *LayoutName.ToString(), *CachedSystemHash, *LayoutHash)
137   Вызывает NiagaraSystem->MarkAsGarbage()
138   Записывает в NiagaraSystem значение nullptr
140 Иначе
142   Вызывает CleanOwnedSystem()
145 Объявляет — const UCEClonerComponent* ClonerComponent = GetClonerComponent();
147 Если (!IsValid(ClonerComponent))
149   Завершает вызов без значения
152 Если (LayoutAssetPath.IsEmpty())
154   Завершает вызов без значения
158 Объявляет — FString MountedPath = LayoutAssetPath;
160 Объявляет — int32 FirstQuoteIndex;
161 Вызывает MountedPath.FindChar('\'', FirstQuoteIndex)
163 Объявляет — int32 LastQuoteIndex;
164 Вызывает MountedPath.FindLastChar('\'', LastQuoteIndex)
166 Если (FirstQuoteIndex != LastQuoteIndex)
168   Записывает в MountedPath значение MountedPath.Mid(FirstQuoteIndex + 1, LastQuoteIndex - FirstQuoteIndex - 1)
171 Записывает в MountedPath значение FPackageName::ObjectPathToPackageName(MountedPath)
174 Объявляет — FPackagePath LayoutPackagePath;
175 Вызывает FPackagePath::TryFromMountedName(MountedPath, LayoutPackagePath)
177 Объявляет — FPackagePath CustomPackagePath;
178 Вызывает FPackagePath::TryFromPackageName(TEXT("/Game/Temp/") + GetLayoutName().ToString() + TEXT("_") + FGuid::NewGuid().ToString(), CustomPackagePath)
179 Вызывает CustomPackagePath.SetHeaderExtension(EPackageExtension::Asset)
181 Вызывает UE_LOGF(LogCECloner, Verbose, "%ls : Cloner layout load requested %ls - Template system %ls - Package %ls", *GetClonerActor()->GetActorNameOrLabel(), *LayoutName.ToString(), *LayoutAssetPath, *CustomPackagePath.GetPackageFName().ToString())
183 Объявляет — FLoadPackageAsyncOptionalParams Params;
184 Записывает в Params.PackagePriority значение INT32_MAX
185 Записывает в Params.LoadFlags значение LOAD_Async | LOAD_MemoryReader | LOAD_DisableCompileOnLoad
186 Записывает в Params.CustomPackageName значение CustomPackagePath.GetPackageFName()
187 Записывает в Params.CompletionDelegate значение MakeUnique<FLoadPackageAsyncDelegate>(FLoadPackageAsyncDelegate::CreateUObject(this, &UCEClonerLayoutBase::OnSystemPackageLoaded))
189 Записывает в LoadRequestIdentifier значение LoadPackageAsync(LayoutPackagePath, MoveTemp(Params))
191 Вызывает BindCleanupDelegates()
```

<a id="sym-861340"></a>

## UCEClonerLayoutBase::UnloadLayout

Plugins/VirtualProduction/ClonerEffector/Source/ClonerEffector/Private/Cloner/Layouts/CEClonerLayoutBase.cpp, строка 194 · function

```
bool UCEClonerLayoutBase::UnloadLayout()
```

AST с фрагментами · строки 194–231

```
196 Если (!IsLayoutLoaded())
198   Возвращает false
202 Если (IsLayoutActive())
204   Возвращает false
207 Если (UCEClonerComponent* const ClonerComponent = GetClonerComponent())
209   Объявляет — const UNiagaraDataInterfaceArrayMesh* const MeshArrayDI = UE::ClonerEffector::FindMeshArrayDataInterface(ClonerComponent);
211   Если (MeshArrayDI && !MeshArrayDI->MeshData.IsEmpty())
213     Вызывает UNiagaraDataInterfaceArrayMesh::SetNiagaraArrayMesh(ClonerComponent, UE::ClonerEffector::MeshArrayName, {})
218 Вызывает MeshRenderer->Meshes.Empty()
219 Ветка препроцессора — #if WITH_EDITOR
220   Вызывает NiagaraSystem->KillAllActiveCompilations()
222 Вызывает NiagaraSystem->RemoveFromRoot()
224 Записывает в MeshRenderer значение nullptr
226 Вызывает UE_LOGF(LogCECloner, Verbose, "%ls : Cloner layout unloaded %ls", *GetClonerActor()->GetActorNameOrLabel(), *LayoutName.ToString())
228 Вызывает OnLayoutUnloaded()
230 Возвращает true
```

<a id="sym-861341"></a>

## UCEClonerLayoutBase::IsLayoutActive

Plugins/VirtualProduction/ClonerEffector/Source/ClonerEffector/Private/Cloner/Layouts/CEClonerLayoutBase.cpp, строка 233 · function

```
bool UCEClonerLayoutBase::IsLayoutActive() const
```

AST · строки 233–243

```
235 Объявляет — const UCEClonerComponent* Component = GetClonerComponent();
237 Если (!Component)
239   Возвращает false
242 Возвращает IsLayoutLoaded() && Component->GetAsset() == NiagaraSystem
```

<a id="sym-861342"></a>

## UCEClonerLayoutBase::ActivateLayout

Plugins/VirtualProduction/ClonerEffector/Source/ClonerEffector/Private/Cloner/Layouts/CEClonerLayoutBase.cpp, строка 245 · function

```
bool UCEClonerLayoutBase::ActivateLayout()
```

AST с фрагментами · строки 245–272

```
247 Если (IsLayoutActive())
249   Возвращает false
253 Если (!IsLayoutLoaded())
255   Возвращает false
258 Объявляет — UCEClonerComponent* ClonerComponent = GetClonerComponent();
260 Если (!ClonerComponent)
262   Возвращает false
265 Вызывает ClonerComponent->SetAsset(NiagaraSystem)
267 Вызывает UE_LOGF(LogCECloner, Verbose, "%ls : Cloner layout activated %ls", *GetClonerActor()->GetActorNameOrLabel(), *LayoutName.ToString())
269 Вызывает OnLayoutActive()
271 Возвращает true
```

<a id="sym-861343"></a>

## UCEClonerLayoutBase::DeactivateLayout

Plugins/VirtualProduction/ClonerEffector/Source/ClonerEffector/Private/Cloner/Layouts/CEClonerLayoutBase.cpp, строка 274 · function

```
bool UCEClonerLayoutBase::DeactivateLayout()
```

AST с фрагментами · строки 274–300

```
276 Если (!IsLayoutActive())
278   Возвращает false
281 Объявляет — UCEClonerComponent* ClonerComponent = GetClonerComponent();
283 Если (!ClonerComponent)
285   Возвращает false
288 Вызывает ClonerComponent->GetOverrideParameters().Empty(/** ClearBindings */true)
289 Вызывает ClonerComponent->SetAsset(nullptr)
291 Ветка препроцессора — #if WITH_EDITOR
292   Вызывает NiagaraSystem->KillAllActiveCompilations()
295 Вызывает UE_LOGF(LogCECloner, Verbose, "%ls : Cloner layout deactivated %ls", *GetClonerActor()->GetActorNameOrLabel(), *LayoutName.ToString())
297 Вызывает OnLayoutInactive()
299 Возвращает true
```

<a id="sym-861344"></a>

## UCEClonerLayoutBase::GetSupportedExtensions

Plugins/VirtualProduction/ClonerEffector/Source/ClonerEffector/Private/Cloner/Layouts/CEClonerLayoutBase.cpp, строка 302 · function

```
TSet<TSubclassOf<UCEClonerExtensionBase>> UCEClonerLayoutBase::GetSupportedExtensions() const
```

AST · строки 302–334

```
304 Объявляет — TSet<TSubclassOf<UCEClonerExtensionBase>> ExtensionSupported;
306 Если (const UCEClonerSubsystem* ClonerSubsystem = UCEClonerSubsystem::Get())
308   Перебор — for (const TSubclassOf<UCEClonerExtensionBase>& ExtensionClass : ClonerSubsystem->GetExtensionClasses())
310     Объявляет — const UCEClonerExtensionBase* Extension = ExtensionClass.GetDefaultObject();
312     Если (!Extension)
314       Переходит к следующей итерации — continue;
318     Если (!IsExtensionSupported(Extension))
320       Переходит к следующей итерации — continue;
324     Если (!Extension->IsLayoutSupported(this))
326       Переходит к следующей итерации — continue;
329     Вызывает ExtensionSupported.Add(ExtensionClass)
333 Возвращает ExtensionSupported
```

<a id="sym-861345"></a>

## UCEClonerLayoutBase::IsLayoutDirty

Plugins/VirtualProduction/ClonerEffector/Source/ClonerEffector/Private/Cloner/Layouts/CEClonerLayoutBase.cpp, строка 336 · function

```
bool UCEClonerLayoutBase::IsLayoutDirty() const
```

Возвращает результат EnumHasAnyFlags с аргументами LayoutStatus, ECEClonerSystemStatus::ParametersDirty. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 336–339

```
338 Возвращает EnumHasAnyFlags(LayoutStatus, ECEClonerSystemStatus::ParametersDirty)
```

<a id="sym-861346"></a>

## UCEClonerLayoutBase::PostEditImport

Plugins/VirtualProduction/ClonerEffector/Source/ClonerEffector/Private/Cloner/Layouts/CEClonerLayoutBase.cpp, строка 341 · function

```
void UCEClonerLayoutBase::PostEditImport()
```

AST · строки 341–350

```
343 Вызывает Super::PostEditImport()
347 Вызывает CleanOwnedSystem()
349 Вызывает MarkLayoutDirty()
```

<a id="sym-861347"></a>

## UCEClonerLayoutBase::PostLoad

Plugins/VirtualProduction/ClonerEffector/Source/ClonerEffector/Private/Cloner/Layouts/CEClonerLayoutBase.cpp, строка 352 · function

```
void UCEClonerLayoutBase::PostLoad()
```

AST · строки 352–371

```
354 Вызывает Super::PostLoad()
356 Если (CachedSystemHash.IsEmpty())
360   Вызывает CleanOwnedSystem()
363 Ветка препроцессора — #if WITH_EDITOR
364   Если (NiagaraSystem && !GIsEditor && UE::ClonerEffector::Private::CVarUpdateSystemAfterLoad.GetValueOnAnyThread())
368     Вызывает NiagaraSystem->UpdateSystemAfterLoad()
```

<a id="sym-861348"></a>

## UCEClonerLayoutBase::PostEditUndo

Plugins/VirtualProduction/ClonerEffector/Source/ClonerEffector/Private/Cloner/Layouts/CEClonerLayoutBase.cpp, строка 374 · function

```
void UCEClonerLayoutBase::PostEditUndo()
```

AST · строки 374–379

```
376 Вызывает Super::PostEditUndo()
378 Вызывает MarkLayoutDirty()
```

<a id="sym-861349"></a>

## UCEClonerLayoutBase::OnLayoutPropertyChanged

Plugins/VirtualProduction/ClonerEffector/Source/ClonerEffector/Private/Cloner/Layouts/CEClonerLayoutBase.cpp, строка 382 · function

```
void UCEClonerLayoutBase::OnLayoutPropertyChanged()
```

Передаёт управление MarkLayoutDirty без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 382–385

```
384 Вызывает MarkLayoutDirty()
```

<a id="sym-861350"></a>

## UCEClonerLayoutBase::OnSystemPackageLoaded

Plugins/VirtualProduction/ClonerEffector/Source/ClonerEffector/Private/Cloner/Layouts/CEClonerLayoutBase.cpp, строка 387 · function

```
void UCEClonerLayoutBase::OnSystemPackageLoaded(const FName & InName,UPackage * InPackage,EAsyncLoadingResult::Type InResult)
```

AST · строки 387–411

```
389 Записывает в NiagaraSystem значение InPackage ? Cast<UNiagaraSystem>(InPackage->FindAssetInPackage()) : nullptr
390 Записывает в LoadRequestIdentifier значение INDEX_NONE
392 Если (NiagaraSystem)
394   Вызывает InPackage->SetFlags(RF_Transient)
395   Вызывает NiagaraSystem->RemoveFromRoot()
396   Вызывает NiagaraSystem->ClearFlags(RF_Standalone | RF_Public | RF_Transient | RF_Transactional)
398   Объявляет — constexpr ERenameFlags RenameFlags = REN_NonTransactional | REN_DontCreateRedirectors | REN_AllowPackageLinkerMismatch;
399   Если (NiagaraSystem->Rename(nullptr, this, RenameFlags))
401     Ветка препроцессора — #if WITH_EDITOR
402       Записывает в CachedSystemHash значение GetLayoutHash()
404     Вызывает CacheMeshRenderer()
407   Вызывает InPackage->MarkAsGarbage()
410 Вызывает OnSystemLoaded()
```

<a id="sym-861351"></a>

## UCEClonerLayoutBase::OnSystemLoaded

Plugins/VirtualProduction/ClonerEffector/Source/ClonerEffector/Private/Cloner/Layouts/CEClonerLayoutBase.cpp, строка 413 · function

```
void UCEClonerLayoutBase::OnSystemLoaded()
```

AST с фрагментами · строки 413–430

```
415 Объявляет — const bool bLayoutLoaded = IsLayoutLoaded();
417 Если (bLayoutLoaded)
419   Вызывает UE_LOGF(LogCECloner, Verbose, "%ls : Cloner layout loaded %ls - Template system %ls", *GetClonerActor()->GetActorNameOrLabel(), *LayoutName.ToString(), *LayoutAssetPath)
421   Вызывает OnLayoutLoaded()
423 Иначе
425   Вызывает UE_LOGF(LogCECloner, Warning, "%ls : Cloner layout load failed %ls - Template system %ls", *GetClonerActor()->GetActorNameOrLabel(), *LayoutName.ToString(), *LayoutAssetPath)
428 Вызывает OnClonerLayoutLoadedDelegate.Broadcast(this, bLayoutLoaded)
429 Вызывает OnClonerLayoutLoadedDelegate.Clear()
```

<a id="sym-861352"></a>

## UCEClonerLayoutBase::CacheMeshRenderer

Plugins/VirtualProduction/ClonerEffector/Source/ClonerEffector/Private/Cloner/Layouts/CEClonerLayoutBase.cpp, строка 432 · function

```
void UCEClonerLayoutBase::CacheMeshRenderer()
```

AST · строки 432–453

```
434 Если (!NiagaraSystem)
436   Завершает вызов без значения
439 Перебор — for (FNiagaraEmitterHandle& SystemEmitterHandle : NiagaraSystem->GetEmitterHandles())
441   Если (const FVersionedNiagaraEmitterData* EmitterData = SystemEmitterHandle.GetEmitterData())
443     Перебор — for (UNiagaraRendererProperties* EmitterRenderer : EmitterData->GetRenderers())
445       Если (UNiagaraMeshRendererProperties* EmitterMeshRenderer = Cast<UNiagaraMeshRendererProperties>(EmitterRenderer))
447         Записывает в MeshRenderer значение EmitterMeshRenderer
448         Завершает вызов без значения
```

<a id="sym-861353"></a>

## UCEClonerLayoutBase::BindCleanupDelegates

Plugins/VirtualProduction/ClonerEffector/Source/ClonerEffector/Private/Cloner/Layouts/CEClonerLayoutBase.cpp, строка 455 · function

```
void UCEClonerLayoutBase::BindCleanupDelegates()
```

AST · строки 455–468

```
457 Вызывает UnbindCleanupDelegates()
459 Если (const UCEClonerComponent* ClonerComponent = GetClonerComponent())
461   Если (ULevel* ClonerLevel = ClonerComponent->GetComponentLevel())
463     Вызывает ClonerLevel->OnCleanupLevel.AddUObject(this, &UCEClonerLayoutBase::OnLevelCleanup)
466   Вызывает FWorldDelegates::OnWorldCleanup.AddUObject(this, &UCEClonerLayoutBase::OnWorldCleanup)
```

<a id="sym-861354"></a>

## UCEClonerLayoutBase::UnbindCleanupDelegates

Plugins/VirtualProduction/ClonerEffector/Source/ClonerEffector/Private/Cloner/Layouts/CEClonerLayoutBase.cpp, строка 470 · function

```
void UCEClonerLayoutBase::UnbindCleanupDelegates() const
```

AST · строки 470–481

```
472 Если (const UCEClonerComponent* ClonerComponent = GetClonerComponent())
474   Если (ULevel* ClonerLevel = ClonerComponent->GetComponentLevel())
476     Вызывает ClonerLevel->OnCleanupLevel.RemoveAll(this)
479   Вызывает FWorldDelegates::OnWorldCleanup.RemoveAll(this)
```

<a id="sym-861355"></a>

## UCEClonerLayoutBase::OnWorldCleanup

Plugins/VirtualProduction/ClonerEffector/Source/ClonerEffector/Private/Cloner/Layouts/CEClonerLayoutBase.cpp, строка 483 · function

```
void UCEClonerLayoutBase::OnWorldCleanup(UWorld * InWorld,bool bInSessionEnded,bool bInCleanupResources)
```

AST · строки 483–490

```
485 Объявляет — const AActor* Actor = GetClonerActor();
486 Если (bInCleanupResources && Actor && Actor->GetWorld() == InWorld)
488   Вызывает OnLevelCleanup()
```

<a id="sym-861356"></a>

## UCEClonerLayoutBase::OnLevelCleanup

Plugins/VirtualProduction/ClonerEffector/Source/ClonerEffector/Private/Cloner/Layouts/CEClonerLayoutBase.cpp, строка 492 · function

```
void UCEClonerLayoutBase::OnLevelCleanup()
```

AST с фрагментами · строки 492–504

```
494 Если (IsLayoutLoaded())
496   Вызывает UE_LOGF(LogCECloner, Verbose, "%ls : Cloner layout cleanup %ls", *GetClonerActor()->GetActorNameOrLabel(), *LayoutName.ToString())
498   Вызывает DeactivateLayout()
500   Вызывает UnloadLayout()
503 Вызывает UnbindCleanupDelegates()
```

<a id="sym-861357"></a>

## UCEClonerLayoutBase::CleanOwnedSystem

Plugins/VirtualProduction/ClonerEffector/Source/ClonerEffector/Private/Cloner/Layouts/CEClonerLayoutBase.cpp, строка 506 · function

```
void UCEClonerLayoutBase::CleanOwnedSystem() const
```

AST с фрагментами · строки 506–519

```
508 Объявляет — TArray<UObject*> OwnedObjects;
509 Вызывает GetObjectsWithOuter(this, OwnedObjects, EGetObjectsFlags::None)
511 Перебор — for (UObject* OwnedObject : OwnedObjects)
513   Если (OwnedObject && OwnedObject->IsA<UNiagaraSystem>())
515     Вызывает UE_LOGF(LogCECloner, Warning, "%ls : Cloner layout %ls cleaning owned system %ls", *GetClonerActor()->GetActorNameOrLabel(), *LayoutName.ToString(), *OwnedObject->GetName())
516     Вызывает OwnedObject->MarkAsGarbage()
```

<a id="sym-861358"></a>

## UCEClonerLayoutBase::GetLayoutHash

Plugins/VirtualProduction/ClonerEffector/Source/ClonerEffector/Private/Cloner/Layouts/CEClonerLayoutBase.cpp, строка 522 · function

```
FString UCEClonerLayoutBase::GetLayoutHash() const
```

AST · строки 522–538

```
524 Объявляет — FString LayoutHash;
526 Если (UCEClonerSubsystem* const ClonerSubsystem = UCEClonerSubsystem::Get())
528   Если (const UNiagaraSystem* const TemplateNiagaraSystem = ClonerSubsystem->FindOrLoadTemplateNiagaraSystem(this))
530     Если (UPackage* Package = TemplateNiagaraSystem->GetPackage())
532       Вызывает BytesToHex(Package->GetSavedHash().GetBytes(), sizeof(FIoHash::ByteArray), LayoutHash)
537 Возвращает LayoutHash
```

<a id="sym-861359"></a>

## UCEClonerLayoutBase::IsSystemHashMatching

Plugins/VirtualProduction/ClonerEffector/Source/ClonerEffector/Private/Cloner/Layouts/CEClonerLayoutBase.cpp, строка 541 · function

```
bool UCEClonerLayoutBase::IsSystemHashMatching() const
```

AST с фрагментами · строки 541–548

```
543 Возвращает !CachedSystemHash.IsEmpty()
544 Ветка препроцессора — #if WITH_EDITOR
545   Фрагмент с неоднозначным синтаксисом — && GetLayoutHash().Equals(CachedSystemHash)
547 Операция — ;
```

<a id="sym-861360"></a>

## UCEClonerLayoutBase::GetClonerComponent

Plugins/VirtualProduction/ClonerEffector/Source/ClonerEffector/Private/Cloner/Layouts/CEClonerLayoutBase.cpp, строка 550 · function

```
UCEClonerComponent * UCEClonerLayoutBase::GetClonerComponent() const
```

AST · строки 550–553

```
552 Возвращает GetTypedOuter<UCEClonerComponent>()
```

<a id="sym-861361"></a>

## UCEClonerLayoutBase::GetClonerActor

Plugins/VirtualProduction/ClonerEffector/Source/ClonerEffector/Private/Cloner/Layouts/CEClonerLayoutBase.cpp, строка 555 · function

```
AActor * UCEClonerLayoutBase::GetClonerActor() const
```

AST · строки 555–563

```
557 Если (const UCEClonerComponent* ClonerComponent = GetClonerComponent())
559   Возвращает ClonerComponent->GetOwner()
562 Возвращает nullptr
```

<a id="sym-861362"></a>

## UCEClonerLayoutBase::UpdateLayoutParameters

Plugins/VirtualProduction/ClonerEffector/Source/ClonerEffector/Private/Cloner/Layouts/CEClonerLayoutBase.cpp, строка 565 · function

```
void UCEClonerLayoutBase::UpdateLayoutParameters()
```

AST · строки 565–588

```
567 Если (!IsLayoutActive())
569   Завершает вызов без значения
572 Если (UCEClonerComponent* ClonerComponent = GetClonerComponent())
574   Если (!ClonerComponent->GetEnabled())
576     Завершает вызов без значения
579   Вызывает OnLayoutParametersChanged(ClonerComponent)
581   Если (EnumHasAnyFlags(LayoutStatus, ECEClonerSystemStatus::SimulationDirty))
583     Вызывает ClonerComponent->RequestClonerUpdate(/*Immediate*/false)
587 Записывает в LayoutStatus значение ECEClonerSystemStatus::UpToDate
```

<a id="sym-861363"></a>

## UCEClonerLayoutBase::MarkLayoutDirty

Plugins/VirtualProduction/ClonerEffector/Source/ClonerEffector/Private/Cloner/Layouts/CEClonerLayoutBase.cpp, строка 590 · function

```
void UCEClonerLayoutBase::MarkLayoutDirty(bool bInUpdateCloner)
```

AST · строки 590–598

```
592 Вызывает EnumAddFlags(LayoutStatus, ECEClonerSystemStatus::ParametersDirty)
594 Если (bInUpdateCloner)
596   Вызывает EnumAddFlags(LayoutStatus, ECEClonerSystemStatus::SimulationDirty)
```

<a id="sym-861364"></a>

## UCEClonerLineLayout::SetCount

Plugins/VirtualProduction/ClonerEffector/Source/ClonerEffector/Private/Cloner/Layouts/CEClonerLineLayout.cpp, строка 7 · function

```
void UCEClonerLineLayout::SetCount(int32 InCount)
```

AST · строки 7–16

```
9 Если (Count == InCount)
11   Завершает вызов без значения
14 Записывает в Count значение InCount
15 Вызывает MarkLayoutDirty()
```

<a id="sym-861365"></a>

## UCEClonerLineLayout::SetSpacing

Plugins/VirtualProduction/ClonerEffector/Source/ClonerEffector/Private/Cloner/Layouts/CEClonerLineLayout.cpp, строка 18 · function

```
void UCEClonerLineLayout::SetSpacing(float InSpacing)
```

AST · строки 18–27

```
20 Если (Spacing == InSpacing)
22   Завершает вызов без значения
25 Записывает в Spacing значение InSpacing
26 Вызывает MarkLayoutDirty()
```

<a id="sym-861366"></a>

## UCEClonerLineLayout::SetAxis

Plugins/VirtualProduction/ClonerEffector/Source/ClonerEffector/Private/Cloner/Layouts/CEClonerLineLayout.cpp, строка 29 · function

```
void UCEClonerLineLayout::SetAxis(ECEClonerAxis InAxis)
```

AST · строки 29–38

```
31 Если (Axis == InAxis)
33   Завершает вызов без значения
36 Записывает в Axis значение InAxis
37 Вызывает MarkLayoutDirty()
```

<a id="sym-861367"></a>

## UCEClonerLineLayout::SetDirection

Plugins/VirtualProduction/ClonerEffector/Source/ClonerEffector/Private/Cloner/Layouts/CEClonerLineLayout.cpp, строка 40 · function

```
void UCEClonerLineLayout::SetDirection(const FVector & InDirection)
```

AST · строки 40–49

```
42 Если (Direction == InDirection)
44   Завершает вызов без значения
47 Записывает в Direction значение InDirection
48 Вызывает MarkLayoutDirty()
```

<a id="sym-861368"></a>

## UCEClonerLineLayout::SetRotation

Plugins/VirtualProduction/ClonerEffector/Source/ClonerEffector/Private/Cloner/Layouts/CEClonerLineLayout.cpp, строка 51 · function

```
void UCEClonerLineLayout::SetRotation(const FRotator & InRotation)
```

AST · строки 51–60

```
53 Если (Rotation == InRotation)
55   Завершает вызов без значения
58 Записывает в Rotation значение InRotation
59 Вызывает MarkLayoutDirty()
```

<a id="sym-861369"></a>

## UCEClonerLineLayout::PostEditChangeProperty

Plugins/VirtualProduction/ClonerEffector/Source/ClonerEffector/Private/Cloner/Layouts/CEClonerLineLayout.cpp, строка 72 · function

```
void UCEClonerLineLayout::PostEditChangeProperty(FPropertyChangedEvent & InPropertyChangedEvent)
```

AST · строки 72–77

```
74 Вызывает Super::PostEditChangeProperty(InPropertyChangedEvent)
76 Вызывает PropertyChangeDispatcher.OnPropertyChanged(this, InPropertyChangedEvent)
```

<a id="sym-861370"></a>

## UCEClonerLineLayout::OnLayoutParametersChanged

Plugins/VirtualProduction/ClonerEffector/Source/ClonerEffector/Private/Cloner/Layouts/CEClonerLineLayout.cpp, строка 80 · function

```
void UCEClonerLineLayout::OnLayoutParametersChanged(UCEClonerComponent * InComponent)
```

AST · строки 80–109

```
82 Вызывает Super::OnLayoutParametersChanged(InComponent)
84 Вызывает InComponent->SetIntParameter(TEXT("LineCount"), Count)
86 Вызывает InComponent->SetFloatParameter(TEXT("LineSpacing"), Spacing)
88 Объявляет — FVector LineAxis;
89 Если (Axis == ECEClonerAxis::X)
91   Записывает в LineAxis значение FVector::XAxisVector
93 Иначе
93   Если (Axis == ECEClonerAxis::Y)
95     Записывает в LineAxis значение FVector::YAxisVector
97   Иначе
97     Если (Axis == ECEClonerAxis::Z)
99       Записывает в LineAxis значение FVector::ZAxisVector
101     Иначе
103       Записывает в LineAxis значение Direction.GetSafeNormal()
106 Вызывает InComponent->SetVectorParameter(TEXT("LineAxis"), LineAxis)
108 Вызывает InComponent->SetVectorParameter(TEXT("LineRotation"), FVector(Rotation.Roll, Rotation.Pitch, Rotation.Yaw))
```

<a id="sym-861371"></a>

## UCEClonerMeshLayout::GetSampleActorWeakName

Plugins/VirtualProduction/ClonerEffector/Source/ClonerEffector/Private/Cloner/Layouts/CEClonerMeshLayout.cpp, строка 13 · function

```
FName UCEClonerMeshLayout::GetSampleActorWeakName()
```

Возвращает результат GET_MEMBER_NAME_CHECKED с аргументами UCEClonerMeshLayout, SampleActorWeak. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 13–16

```
15 Возвращает GET_MEMBER_NAME_CHECKED(UCEClonerMeshLayout, SampleActorWeak)
```

<a id="sym-861372"></a>

## UCEClonerMeshLayout::GetAssetName

Plugins/VirtualProduction/ClonerEffector/Source/ClonerEffector/Private/Cloner/Layouts/CEClonerMeshLayout.cpp, строка 18 · function

```
FName UCEClonerMeshLayout::GetAssetName()
```

Возвращает результат GET_MEMBER_NAME_CHECKED с аргументами UCEClonerMeshLayout, Asset. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 18–21

```
20 Возвращает GET_MEMBER_NAME_CHECKED(UCEClonerMeshLayout, Asset)
```

<a id="sym-861373"></a>

## UCEClonerMeshLayout::SetCount

Plugins/VirtualProduction/ClonerEffector/Source/ClonerEffector/Private/Cloner/Layouts/CEClonerMeshLayout.cpp, строка 24 · function

```
void UCEClonerMeshLayout::SetCount(int32 InCount)
```

AST · строки 24–33

```
26 Если (Count == InCount)
28   Завершает вызов без значения
31 Записывает в Count значение InCount
32 Вызывает MarkLayoutDirty()
```

<a id="sym-861374"></a>

## UCEClonerMeshLayout::SetAsset

Plugins/VirtualProduction/ClonerEffector/Source/ClonerEffector/Private/Cloner/Layouts/CEClonerMeshLayout.cpp, строка 35 · function

```
void UCEClonerMeshLayout::SetAsset(ECEClonerMeshAsset InAsset)
```

AST · строки 35–44

```
37 Если (Asset == InAsset)
39   Завершает вызов без значения
42 Записывает в Asset значение InAsset
43 Вызывает MarkLayoutDirty()
```

<a id="sym-861375"></a>

## UCEClonerMeshLayout::SetSampleData

Plugins/VirtualProduction/ClonerEffector/Source/ClonerEffector/Private/Cloner/Layouts/CEClonerMeshLayout.cpp, строка 46 · function

```
void UCEClonerMeshLayout::SetSampleData(ECEClonerMeshSampleData InSampleData)
```

AST · строки 46–55

```
48 Если (SampleData == InSampleData)
50   Завершает вызов без значения
53 Записывает в SampleData значение InSampleData
54 Вызывает MarkLayoutDirty()
```

<a id="sym-861376"></a>

## UCEClonerMeshLayout::SetSampleActorWeak

Plugins/VirtualProduction/ClonerEffector/Source/ClonerEffector/Private/Cloner/Layouts/CEClonerMeshLayout.cpp, строка 57 · function

```
void UCEClonerMeshLayout::SetSampleActorWeak(const TWeakObjectPtr<AActor> & InSampleActor)
```

AST · строки 57–66

```
59 Если (SampleActorWeak == InSampleActor)
61   Завершает вызов без значения
64 Записывает в SampleActorWeak значение InSampleActor
65 Вызывает MarkLayoutDirty()
```

<a id="sym-861377"></a>

## UCEClonerMeshLayout::SetSampleActor

Plugins/VirtualProduction/ClonerEffector/Source/ClonerEffector/Private/Cloner/Layouts/CEClonerMeshLayout.cpp, строка 68 · function

```
void UCEClonerMeshLayout::SetSampleActor(AActor * InActor)
```

Передаёт управление SetSampleActorWeak с аргументами InActor. Сам вызов записан как отдельная инструкция.

AST · строки 68–71

```
70 Вызывает SetSampleActorWeak(InActor)
```

<a id="sym-861378"></a>

## UCEClonerMeshLayout::PostEditChangeProperty

Plugins/VirtualProduction/ClonerEffector/Source/ClonerEffector/Private/Cloner/Layouts/CEClonerMeshLayout.cpp, строка 82 · function

```
void UCEClonerMeshLayout::PostEditChangeProperty(FPropertyChangedEvent & InPropertyChangedEvent)
```

AST · строки 82–87

```
84 Вызывает Super::PostEditChangeProperty(InPropertyChangedEvent)
86 Вызывает PropertyChangeDispatcher.OnPropertyChanged(this, InPropertyChangedEvent)
```

<a id="sym-861379"></a>

## UCEClonerMeshLayout::OnLayoutParametersChanged

Plugins/VirtualProduction/ClonerEffector/Source/ClonerEffector/Private/Cloner/Layouts/CEClonerMeshLayout.cpp, строка 90 · function

```
void UCEClonerMeshLayout::OnLayoutParametersChanged(UCEClonerComponent * InComponent)
```

AST · строки 90–156

```
92 Вызывает Super::OnLayoutParametersChanged(InComponent)
94 Вызывает InComponent->SetIntParameter(TEXT("SampleMeshCount"), Count)
96 Объявляет — FNiagaraUserRedirectionParameterStore& ExposedParameters = InComponent->GetOverrideParameters();
98 Объявляет — static const FNiagaraVariable SampleMeshAssetVar(FNiagaraTypeDefinition(StaticEnum<ECEClonerMeshAsset>()), TEXT("SampleMeshAsset"));
99 Вызывает ExposedParameters.SetParameterValue<int32>(static_cast<int32>(Asset), SampleMeshAssetVar)
101 Объявляет — static const FNiagaraVariable SampleMeshDataVar(FNiagaraTypeDefinition(StaticEnum<ECEClonerMeshSampleData>()), TEXT("SampleMeshData"));
102 Вызывает ExposedParameters.SetParameterValue<int32>(static_cast<int32>(SampleData), SampleMeshDataVar)
104 Объявляет — static const FNiagaraVariable SampleMeshActorVar(FNiagaraTypeDefinition(UNiagaraDataInterfaceActorComponent::StaticClass()), TEXT("SampleMeshActor"));
105 Объявляет — UNiagaraDataInterfaceActorComponent* ActorMeshDI = Cast<UNiagaraDataInterfaceActorComponent>(ExposedParameters.GetDataInterface(SampleMeshActorVar));
108 Если (const USceneComponent* SceneComponent = SceneComponentWeak.Get())
110   Если (AActor* Actor = SceneComponent->GetOwner())
112     Вызывает Actor->OnDestroyed.RemoveAll(this)
115 Записывает в SceneComponentWeak значение nullptr
118 Объявляет — AActor* SampleActor = SampleActorWeak.Get();
119 Если (SampleActor && SampleActor->GetRootComponent())
121   Записывает в ActorMeshDI->SourceActor значение SampleActor
122   Вызывает SampleActor->OnDestroyed.AddUniqueDynamic(this, &UCEClonerMeshLayout::OnSampleActorDestroyed)
123   Записывает в SceneComponentWeak значение SampleActor->GetRootComponent()
125 Иначе
127   Вызывает SampleActorWeak.Reset()
128   Вызывает SceneComponentWeak.Reset()
131 Объявляет — static const FNiagaraVariable SampleMeshStaticVar(FNiagaraTypeDefinition(UNiagaraDataInterfaceStaticMesh::StaticClass()), TEXT("SampleMeshStatic"));
132 Объявляет — UNiagaraDataInterfaceStaticMesh* StaticMeshDI = Cast<UNiagaraDataInterfaceStaticMesh>(ExposedParameters.GetDataInterface(SampleMeshStaticVar));
133 Объявляет — UStaticMeshComponent* StaticMeshComponent = SampleActor ? SampleActor->FindComponentByClass<UStaticMeshComponent>() : nullptr;
135 Если (Asset == ECEClonerMeshAsset::StaticMesh && StaticMeshComponent)
137   Вызывает StaticMeshDI->SetSourceComponentFromBlueprints(StaticMeshComponent)
139 Иначе
141   Вызывает StaticMeshDI->SetSourceComponentFromBlueprints(nullptr)
144 Объявляет — static const FNiagaraVariable SampleMeshSkeletalVar(FNiagaraTypeDefinition(UNiagaraDataInterfaceSkeletalMesh::StaticClass()), TEXT("SampleMeshSkeletal"));
145 Объявляет — UNiagaraDataInterfaceSkeletalMesh* SkeletalMeshDI = Cast<UNiagaraDataInterfaceSkeletalMesh>(ExposedParameters.GetDataInterface(SampleMeshSkeletalVar));
146 Объявляет — USkeletalMeshComponent* SkeletalMeshComponent = SampleActor ? SampleActor->FindComponentByClass<USkeletalMeshComponent>() : nullptr;
148 Если (Asset == ECEClonerMeshAsset::SkeletalMesh && SkeletalMeshComponent)
150   Вызывает SkeletalMeshDI->SetSourceComponentFromBlueprints(SkeletalMeshComponent)
152 Иначе
154   Вызывает SkeletalMeshDI->SetSourceComponentFromBlueprints(nullptr)
```

<a id="sym-861380"></a>

## UCEClonerMeshLayout::OnSampleActorDestroyed

Plugins/VirtualProduction/ClonerEffector/Source/ClonerEffector/Private/Cloner/Layouts/CEClonerMeshLayout.cpp, строка 158 · function

```
void UCEClonerMeshLayout::OnSampleActorDestroyed(AActor * InDestroyedActor)
```

AST · строки 158–186

```
160 Объявляет — UCEClonerComponent* ClonerComponent = GetClonerComponent();
162 Если (!ClonerComponent)
164   Завершает вызов без значения
167 Объявляет — const FNiagaraUserRedirectionParameterStore& ExposedParameters = ClonerComponent->GetOverrideParameters();
169 Объявляет — static const FNiagaraVariable SampleMeshStaticVar(FNiagaraTypeDefinition(UNiagaraDataInterfaceStaticMesh::StaticClass()), TEXT("SampleMeshStatic"));
170 Если (UNiagaraDataInterfaceStaticMesh* StaticMeshDI = Cast<UNiagaraDataInterfaceStaticMesh>(ExposedParameters.GetDataInterface(SampleMeshStaticVar)))
172   Вызывает StaticMeshDI->Modify()
174   Вызывает StaticMeshDI->SetSourceComponentFromBlueprints(nullptr)
177 Объявляет — static const FNiagaraVariable SampleMeshSkeletalVar(FNiagaraTypeDefinition(UNiagaraDataInterfaceSkeletalMesh::StaticClass()), TEXT("SampleMeshSkeletal"));
178 Если (UNiagaraDataInterfaceSkeletalMesh* SkeletalMeshDI = Cast<UNiagaraDataInterfaceSkeletalMesh>(ExposedParameters.GetDataInterface(SampleMeshSkeletalVar)))
180   Вызывает SkeletalMeshDI->Modify()
182   Вызывает SkeletalMeshDI->SetSourceComponentFromBlueprints(nullptr)
185 Вызывает MarkLayoutDirty()
```

<a id="sym-861381"></a>

## UCEClonerSphereRandomLayout::SetCount

Plugins/VirtualProduction/ClonerEffector/Source/ClonerEffector/Private/Cloner/Layouts/CEClonerSphereRandomLayout.cpp, строка 7 · function

```
void UCEClonerSphereRandomLayout::SetCount(int32 InCount)
```

AST · строки 7–16

```
9 Если (Count == InCount)
11   Завершает вызов без значения
14 Записывает в Count значение InCount
15 Вызывает MarkLayoutDirty()
```

<a id="sym-861382"></a>

## UCEClonerSphereRandomLayout::SetRadius

Plugins/VirtualProduction/ClonerEffector/Source/ClonerEffector/Private/Cloner/Layouts/CEClonerSphereRandomLayout.cpp, строка 18 · function

```
void UCEClonerSphereRandomLayout::SetRadius(float InRadius)
```

AST · строки 18–27

```
20 Если (Radius == InRadius)
22   Завершает вызов без значения
25 Записывает в Radius значение InRadius
26 Вызывает MarkLayoutDirty()
```

<a id="sym-861383"></a>

## UCEClonerSphereRandomLayout::SetDistribution

Plugins/VirtualProduction/ClonerEffector/Source/ClonerEffector/Private/Cloner/Layouts/CEClonerSphereRandomLayout.cpp, строка 29 · function

```
void UCEClonerSphereRandomLayout::SetDistribution(float InDistribution)
```

AST · строки 29–43

```
31 Если (Distribution == InDistribution)
33   Завершает вызов без значения
36 Если (InDistribution < 0.f || InDistribution > 1.f)
38   Завершает вызов без значения
41 Записывает в Distribution значение InDistribution
42 Вызывает MarkLayoutDirty()
```

<a id="sym-861384"></a>

## UCEClonerSphereRandomLayout::SetLongitude

Plugins/VirtualProduction/ClonerEffector/Source/ClonerEffector/Private/Cloner/Layouts/CEClonerSphereRandomLayout.cpp, строка 45 · function

```
void UCEClonerSphereRandomLayout::SetLongitude(float InLongitude)
```

AST · строки 45–59

```
47 Если (Longitude == InLongitude)
49   Завершает вызов без значения
52 Если (InLongitude < 0.f || InLongitude > 1.f)
54   Завершает вызов без значения
57 Записывает в Longitude значение InLongitude
58 Вызывает MarkLayoutDirty()
```

<a id="sym-861385"></a>

## UCEClonerSphereRandomLayout::SetLatitude

Plugins/VirtualProduction/ClonerEffector/Source/ClonerEffector/Private/Cloner/Layouts/CEClonerSphereRandomLayout.cpp, строка 61 · function

```
void UCEClonerSphereRandomLayout::SetLatitude(float InLatitude)
```

AST · строки 61–75

```
63 Если (Latitude == InLatitude)
65   Завершает вызов без значения
68 Если (InLatitude < 0.f || InLatitude > 1.f)
70   Завершает вызов без значения
73 Записывает в Latitude значение InLatitude
74 Вызывает MarkLayoutDirty()
```

<a id="sym-861386"></a>

## UCEClonerSphereRandomLayout::SetOrientMesh

Plugins/VirtualProduction/ClonerEffector/Source/ClonerEffector/Private/Cloner/Layouts/CEClonerSphereRandomLayout.cpp, строка 77 · function

```
void UCEClonerSphereRandomLayout::SetOrientMesh(bool bInOrientMesh)
```

AST · строки 77–86

```
79 Если (bOrientMesh == bInOrientMesh)
81   Завершает вызов без значения
84 Записывает в bOrientMesh значение bInOrientMesh
85 Вызывает MarkLayoutDirty()
```

<a id="sym-861387"></a>

## UCEClonerSphereRandomLayout::SetRotation

Plugins/VirtualProduction/ClonerEffector/Source/ClonerEffector/Private/Cloner/Layouts/CEClonerSphereRandomLayout.cpp, строка 88 · function

```
void UCEClonerSphereRandomLayout::SetRotation(const FRotator & InRotation)
```

AST · строки 88–97

```
90 Если (Rotation == InRotation)
92   Завершает вызов без значения
95 Записывает в Rotation значение InRotation
96 Вызывает MarkLayoutDirty()
```

<a id="sym-861388"></a>

## UCEClonerSphereRandomLayout::SetScale

Plugins/VirtualProduction/ClonerEffector/Source/ClonerEffector/Private/Cloner/Layouts/CEClonerSphereRandomLayout.cpp, строка 99 · function

```
void UCEClonerSphereRandomLayout::SetScale(const FVector & InScale)
```

AST · строки 99–108

```
101 Если (Scale == InScale)
103   Завершает вызов без значения
106 Записывает в Scale значение InScale
107 Вызывает MarkLayoutDirty()
```

<a id="sym-861389"></a>

## UCEClonerSphereRandomLayout::PostEditChangeProperty

Plugins/VirtualProduction/ClonerEffector/Source/ClonerEffector/Private/Cloner/Layouts/CEClonerSphereRandomLayout.cpp, строка 123 · function

```
void UCEClonerSphereRandomLayout::PostEditChangeProperty(FPropertyChangedEvent & InPropertyChangedEvent)
```

AST · строки 123–128

```
125 Вызывает Super::PostEditChangeProperty(InPropertyChangedEvent)
127 Вызывает PropertyChangeDispatcher.OnPropertyChanged(this, InPropertyChangedEvent)
```

<a id="sym-861390"></a>

## UCEClonerSphereRandomLayout::OnLayoutParametersChanged

Plugins/VirtualProduction/ClonerEffector/Source/ClonerEffector/Private/Cloner/Layouts/CEClonerSphereRandomLayout.cpp, строка 131 · function

```
void UCEClonerSphereRandomLayout::OnLayoutParametersChanged(UCEClonerComponent * InComponent)
```

AST · строки 131–150

```
133 Вызывает Super::OnLayoutParametersChanged(InComponent)
135 Вызывает InComponent->SetIntParameter(TEXT("SphereCount"), Count)
137 Вызывает InComponent->SetFloatParameter(TEXT("SphereRadius"), Radius)
139 Вызывает InComponent->SetFloatParameter(TEXT("SphereDistribution"), Distribution)
141 Вызывает InComponent->SetFloatParameter(TEXT("SphereLongitude"), Longitude)
143 Вызывает InComponent->SetFloatParameter(TEXT("SphereLatitude"), Latitude)
145 Вызывает InComponent->SetBoolParameter(TEXT("MeshOrientAxisEnable"), bOrientMesh)
147 Вызывает InComponent->SetVectorParameter(TEXT("SphereRotation"), FVector(Rotation.Yaw, Rotation.Pitch, Rotation.Roll))
149 Вызывает InComponent->SetVectorParameter(TEXT("SphereScale"), Scale)
```

<a id="sym-861391"></a>

## UCEClonerSphereUniformLayout::SetCount

Plugins/VirtualProduction/ClonerEffector/Source/ClonerEffector/Private/Cloner/Layouts/CEClonerSphereUniformLayout.cpp, строка 7 · function

```
void UCEClonerSphereUniformLayout::SetCount(int32 InCount)
```

AST · строки 7–16

```
9 Если (Count == InCount)
11   Завершает вызов без значения
14 Записывает в Count значение InCount
15 Вызывает MarkLayoutDirty()
```

<a id="sym-861392"></a>

## UCEClonerSphereUniformLayout::SetRadius

Plugins/VirtualProduction/ClonerEffector/Source/ClonerEffector/Private/Cloner/Layouts/CEClonerSphereUniformLayout.cpp, строка 18 · function

```
void UCEClonerSphereUniformLayout::SetRadius(float InRadius)
```

AST · строки 18–27

```
20 Если (Radius == InRadius)
22   Завершает вызов без значения
25 Записывает в Radius значение InRadius
26 Вызывает MarkLayoutDirty()
```

<a id="sym-861393"></a>

## UCEClonerSphereUniformLayout::SetRatio

Plugins/VirtualProduction/ClonerEffector/Source/ClonerEffector/Private/Cloner/Layouts/CEClonerSphereUniformLayout.cpp, строка 29 · function

```
void UCEClonerSphereUniformLayout::SetRatio(float InRatio)
```

AST · строки 29–38

```
31 Если (Ratio == InRatio)
33   Завершает вызов без значения
36 Записывает в Ratio значение InRatio
37 Вызывает MarkLayoutDirty()
```

<a id="sym-861394"></a>

## UCEClonerSphereUniformLayout::SetOrientMesh

Plugins/VirtualProduction/ClonerEffector/Source/ClonerEffector/Private/Cloner/Layouts/CEClonerSphereUniformLayout.cpp, строка 40 · function

```
void UCEClonerSphereUniformLayout::SetOrientMesh(bool bInOrientMesh)
```

AST · строки 40–49

```
42 Если (bOrientMesh == bInOrientMesh)
44   Завершает вызов без значения
47 Записывает в bOrientMesh значение bInOrientMesh
48 Вызывает MarkLayoutDirty()
```

<a id="sym-861395"></a>

## UCEClonerSphereUniformLayout::SetRotation

Plugins/VirtualProduction/ClonerEffector/Source/ClonerEffector/Private/Cloner/Layouts/CEClonerSphereUniformLayout.cpp, строка 51 · function

```
void UCEClonerSphereUniformLayout::SetRotation(const FRotator & InRotation)
```

AST · строки 51–60

```
53 Если (Rotation == InRotation)
55   Завершает вызов без значения
58 Записывает в Rotation значение InRotation
59 Вызывает MarkLayoutDirty()
```

<a id="sym-861396"></a>

## UCEClonerSphereUniformLayout::SetScale

Plugins/VirtualProduction/ClonerEffector/Source/ClonerEffector/Private/Cloner/Layouts/CEClonerSphereUniformLayout.cpp, строка 62 · function

```
void UCEClonerSphereUniformLayout::SetScale(const FVector & InScale)
```

AST · строки 62–71

```
64 Если (Scale == InScale)
66   Завершает вызов без значения
69 Записывает в Scale значение InScale
70 Вызывает MarkLayoutDirty()
```

<a id="sym-861397"></a>

## UCEClonerSphereUniformLayout::PostEditChangeProperty

Plugins/VirtualProduction/ClonerEffector/Source/ClonerEffector/Private/Cloner/Layouts/CEClonerSphereUniformLayout.cpp, строка 84 · function

```
void UCEClonerSphereUniformLayout::PostEditChangeProperty(FPropertyChangedEvent & InPropertyChangedEvent)
```

AST · строки 84–89

```
86 Вызывает Super::PostEditChangeProperty(InPropertyChangedEvent)
88 Вызывает PropertyChangeDispatcher.OnPropertyChanged(this, InPropertyChangedEvent)
```

<a id="sym-861398"></a>

## UCEClonerSphereUniformLayout::OnLayoutParametersChanged

Plugins/VirtualProduction/ClonerEffector/Source/ClonerEffector/Private/Cloner/Layouts/CEClonerSphereUniformLayout.cpp, строка 92 · function

```
void UCEClonerSphereUniformLayout::OnLayoutParametersChanged(UCEClonerComponent * InComponent)
```

AST · строки 92–107

```
94 Вызывает Super::OnLayoutParametersChanged(InComponent)
96 Вызывает InComponent->SetIntParameter(TEXT("SphereCount"), Count)
98 Вызывает InComponent->SetFloatParameter(TEXT("SphereRadius"), Radius)
100 Вызывает InComponent->SetFloatParameter(TEXT("SphereRatio"), Ratio)
102 Вызывает InComponent->SetBoolParameter(TEXT("MeshOrientAxisEnable"), bOrientMesh)
104 Вызывает InComponent->SetVectorParameter(TEXT("SphereRotation"), FVector(Rotation.Yaw, Rotation.Pitch, Rotation.Roll))
106 Вызывает InComponent->SetVectorParameter(TEXT("SphereScale"), Scale)
```

<a id="sym-861399"></a>

## UCEClonerSplineLayout::GetSplineActorWeakName

Plugins/VirtualProduction/ClonerEffector/Source/ClonerEffector/Private/Cloner/Layouts/CEClonerSplineLayout.cpp, строка 16 · function

```
FName UCEClonerSplineLayout::GetSplineActorWeakName()
```

Возвращает результат GET_MEMBER_NAME_CHECKED с аргументами UCEClonerSplineLayout, SplineActorWeak. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 16–19

```
18 Возвращает GET_MEMBER_NAME_CHECKED(UCEClonerSplineLayout, SplineActorWeak)
```

<a id="sym-861400"></a>

## UCEClonerSplineLayout::SetCount

Plugins/VirtualProduction/ClonerEffector/Source/ClonerEffector/Private/Cloner/Layouts/CEClonerSplineLayout.cpp, строка 22 · function

```
void UCEClonerSplineLayout::SetCount(int32 InCount)
```

AST · строки 22–31

```
24 Если (Count == InCount)
26   Завершает вызов без значения
29 Записывает в Count значение InCount
30 Вызывает MarkLayoutDirty()
```

<a id="sym-861401"></a>

## UCEClonerSplineLayout::SetSplineActorWeak

Plugins/VirtualProduction/ClonerEffector/Source/ClonerEffector/Private/Cloner/Layouts/CEClonerSplineLayout.cpp, строка 33 · function

```
void UCEClonerSplineLayout::SetSplineActorWeak(const TWeakObjectPtr<AActor> & InSplineActor)
```

AST · строки 33–42

```
35 Если (SplineActorWeak == InSplineActor)
37   Завершает вызов без значения
40 Записывает в SplineActorWeak значение InSplineActor
41 Вызывает MarkLayoutDirty()
```

<a id="sym-861402"></a>

## UCEClonerSplineLayout::SetSplineActor

Plugins/VirtualProduction/ClonerEffector/Source/ClonerEffector/Private/Cloner/Layouts/CEClonerSplineLayout.cpp, строка 44 · function

```
void UCEClonerSplineLayout::SetSplineActor(AActor * InSplineActor)
```

Передаёт управление SetSplineActorWeak с аргументами InSplineActor. Сам вызов записан как отдельная инструкция.

AST · строки 44–47

```
46 Вызывает SetSplineActorWeak(InSplineActor)
```

<a id="sym-861403"></a>

## UCEClonerSplineLayout::SetOrientMesh

Plugins/VirtualProduction/ClonerEffector/Source/ClonerEffector/Private/Cloner/Layouts/CEClonerSplineLayout.cpp, строка 49 · function

```
void UCEClonerSplineLayout::SetOrientMesh(bool bInOrientMesh)
```

AST · строки 49–58

```
51 Если (bOrientMesh == bInOrientMesh)
53   Завершает вызов без значения
56 Записывает в bOrientMesh значение bInOrientMesh
57 Вызывает MarkLayoutDirty()
```

<a id="sym-861404"></a>

## UCEClonerSplineLayout::SpawnLinkedSplineActor

Plugins/VirtualProduction/ClonerEffector/Source/ClonerEffector/Private/Cloner/Layouts/CEClonerSplineLayout.cpp, строка 61 · function

```
void UCEClonerSplineLayout::SpawnLinkedSplineActor()
```

AST · строки 61–108

```
63 Объявляет — const UCEClonerComponent* ClonerComponent = GetClonerComponent();
65 Если (!IsValid(ClonerComponent))
67   Завершает вызов без значения
70 Объявляет — UWorld* ClonerWorld = ClonerComponent->GetWorld();
72 Если (!IsValid(ClonerWorld))
74   Завершает вызов без значения
77 Объявляет — FActorSpawnParameters Params;
78 Записывает в Params.bTemporaryEditorActor значение false
80 Объявляет — AActor* SpawnedSplineActor = ClonerWorld->SpawnActor<AActor>(FVector::ZeroVector, FRotator::ZeroRotator, Params);
82 Если (!SpawnedSplineActor)
84   Завершает вызов без значения
88 Объявляет — USplineComponent* const NewComponent = NewObject<USplineComponent>(SpawnedSplineActor , USplineComponent::StaticClass() , MakeUniqueObjectName(SpawnedSplineActor, USplineComponent::StaticClass(), TEXT("SplineComponent")) , RF_Transactional);
93 Вызывает SpawnedSplineActor->SetRootComponent(NewComponent)
96 Вызывает SpawnedSplineActor->AddInstanceComponent(NewComponent)
97 Вызывает NewComponent->OnComponentCreated()
98 Вызывает NewComponent->RegisterComponent()
101 Вызывает SpawnedSplineActor->RerunConstructionScripts()
103 Вызывает SpawnedSplineActor->SetActorLocation(ClonerComponent->GetComponentLocation())
104 Вызывает SpawnedSplineActor->SetActorRotation(ClonerComponent->GetComponentRotation())
106 Вызывает SetSplineActorWeak(SpawnedSplineActor)
107 Вызывает FActorLabelUtilities::RenameExistingActor(SpawnedSplineActor, TEXT("SplineActor"), true)
```

<a id="sym-861405"></a>

## UCEClonerSplineLayout::PostEditChangeProperty

Plugins/VirtualProduction/ClonerEffector/Source/ClonerEffector/Private/Cloner/Layouts/CEClonerSplineLayout.cpp, строка 117 · function

```
void UCEClonerSplineLayout::PostEditChangeProperty(FPropertyChangedEvent & InPropertyChangedEvent)
```

AST · строки 117–122

```
119 Вызывает Super::PostEditChangeProperty(InPropertyChangedEvent)
121 Вызывает PropertyChangeDispatcher.OnPropertyChanged(this, InPropertyChangedEvent)
```

<a id="sym-861406"></a>

## UCEClonerSplineLayout::OnLayoutActive

Plugins/VirtualProduction/ClonerEffector/Source/ClonerEffector/Private/Cloner/Layouts/CEClonerSplineLayout.cpp, строка 125 · function

```
void UCEClonerSplineLayout::OnLayoutActive()
```

AST · строки 125–130

```
127 Вызывает Super::OnLayoutActive()
129 Вызывает USceneComponent::MarkRenderStateDirtyEvent.AddUObject(this, &UCEClonerSplineLayout::OnSampleSplineRenderStateUpdated)
```

<a id="sym-861407"></a>

## UCEClonerSplineLayout::OnLayoutInactive

Plugins/VirtualProduction/ClonerEffector/Source/ClonerEffector/Private/Cloner/Layouts/CEClonerSplineLayout.cpp, строка 132 · function

```
void UCEClonerSplineLayout::OnLayoutInactive()
```

AST · строки 132–137

```
134 Вызывает Super::OnLayoutInactive()
136 Вызывает USceneComponent::MarkRenderStateDirtyEvent.RemoveAll(this)
```

<a id="sym-861408"></a>

## UCEClonerSplineLayout::OnLayoutParametersChanged

Plugins/VirtualProduction/ClonerEffector/Source/ClonerEffector/Private/Cloner/Layouts/CEClonerSplineLayout.cpp, строка 139 · function

```
void UCEClonerSplineLayout::OnLayoutParametersChanged(UCEClonerComponent * InComponent)
```

AST · строки 139–168

```
141 Вызывает Super::OnLayoutParametersChanged(InComponent)
143 Вызывает InComponent->SetIntParameter(TEXT("SampleSplineCount"), Count)
145 Объявляет — const FNiagaraUserRedirectionParameterStore& ExposedParameters = InComponent->GetOverrideParameters();
146 Объявляет — static const FNiagaraVariable SampleSplineVar(FNiagaraTypeDefinition(UNiagaraDataInterfaceSpline::StaticClass()), TEXT("SampleSpline"));
147 Объявляет — UNiagaraDataInterfaceSpline* SplineDI = Cast<UNiagaraDataInterfaceSpline>(ExposedParameters.GetDataInterface(SampleSplineVar));
149 Вызывает InComponent->SetBoolParameter(TEXT("MeshOrientAxisEnable"), bOrientMesh)
152 Если (AActor* PrevSplineActor = SplineDI->SoftSourceActor.Get())
154   Вызывает PrevSplineActor->OnDestroyed.RemoveAll(this)
157 Записывает в SplineDI->SoftSourceActor значение nullptr
160 Если (AActor* SplineActor = SplineActorWeak.Get())
162   Если (USplineComponent* SplineComponent = SplineActor->FindComponentByClass<USplineComponent>())
164     Записывает в SplineDI->SoftSourceActor значение SplineActor
165     Вызывает SplineActor->OnDestroyed.AddUniqueDynamic(this, &UCEClonerSplineLayout::OnSampleSplineDestroyed)
```

<a id="sym-861409"></a>

## UCEClonerSplineLayout::OnSampleSplineRenderStateUpdated

Plugins/VirtualProduction/ClonerEffector/Source/ClonerEffector/Private/Cloner/Layouts/CEClonerSplineLayout.cpp, строка 170 · function

```
void UCEClonerSplineLayout::OnSampleSplineRenderStateUpdated(UActorComponent & InComponent)
```

AST · строки 170–176

```
172 Если (SplineActorWeak.IsValid() && InComponent.GetOwner() == SplineActorWeak.Get())
174   Вызывает MarkLayoutDirty()
```

<a id="sym-861410"></a>

## UCEClonerSplineLayout::OnSampleSplineDestroyed

Plugins/VirtualProduction/ClonerEffector/Source/ClonerEffector/Private/Cloner/Layouts/CEClonerSplineLayout.cpp, строка 178 · function

```
void UCEClonerSplineLayout::OnSampleSplineDestroyed(AActor * InDestroyedActor)
```

Передаёт управление MarkLayoutDirty без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 178–181

```
180 Вызывает MarkLayoutDirty()
```

<a id="sym-861411"></a>

## DECLARE_LOG_CATEGORY_EXTERN

Plugins/VirtualProduction/ClonerEffector/Source/ClonerEffector/Private/Cloner/Logs/CEClonerLogs.h, строка 7 · prototype

```
DECLARE_LOG_CATEGORY_EXTERN(LogCECloner,Log,All)
```

[Одноимённые определения макроса](macros.md#macro-328)

<a id="sym-861412"></a>

## ACEEffectorActor::ACEEffectorActor

Plugins/VirtualProduction/ClonerEffector/Source/ClonerEffector/Private/Effector/CEEffectorActor.cpp, строка 42 · function

```
ACEEffectorActor::ACEEffectorActor()
```

AST · строки 42–67

```
44 Вызывает SetCanBeDamaged(false)
45 Записывает в PrimaryActorTick.bCanEverTick значение false
47 Записывает в EffectorComponent значение CreateDefaultSubobject<UCEEffectorComponent>(TEXT("AvaEffectorComponent"))
48 Вызывает SetRootComponent(EffectorComponent)
50 Ветка препроцессора — #if WITH_EDITOR
51   Если (GIsEditor && !HasAnyFlags(RF_ClassDefaultObject))
53     Объявляет — UDynamicMeshComponent* InnerVisualizerComponent = CreateEditorOnlyDefaultSubobject<UDynamicMeshComponent>(TEXT("InnerVisualizerComponent"));
54     Вызывает InnerVisualizerComponent->SetupAttachment(EffectorComponent)
55     Записывает в InnerVisualizerComponent->bIsEditorOnly значение true
56     Вызывает EffectorComponent->AddVisualizerComponent(InnerVisualizerComponent)
59   Если (GIsEditor && !HasAnyFlags(RF_ClassDefaultObject))
61     Объявляет — UDynamicMeshComponent* OuterVisualizerComponent = CreateEditorOnlyDefaultSubobject<UDynamicMeshComponent>(TEXT("OuterVisualizerComponent"));
62     Вызывает OuterVisualizerComponent->SetupAttachment(EffectorComponent)
63     Записывает в OuterVisualizerComponent->bIsEditorOnly значение true
64     Вызывает EffectorComponent->AddVisualizerComponent(OuterVisualizerComponent)
```

<a id="sym-861413"></a>

## ACEEffectorActor::GetDefaultActorLabel

Plugins/VirtualProduction/ClonerEffector/Source/ClonerEffector/Private/Effector/CEEffectorActor.cpp, строка 70 · function

```
FString ACEEffectorActor::GetDefaultActorLabel() const
```

AST · строки 70–73

```
72 Возвращает DefaultLabel
```

<a id="sym-861414"></a>

## ACEEffectorActor::Serialize

Plugins/VirtualProduction/ClonerEffector/Source/ClonerEffector/Private/Effector/CEEffectorActor.cpp, строка 76 · function

```
void ACEEffectorActor::Serialize(FArchive & InArchive)
```

AST · строки 76–88

```
78 Вызывает InArchive.UsingCustomVersion(FCEEffectorActorVersion::GUID)
80 Вызывает Super::Serialize(InArchive)
82 Объявляет — const int32 Version = InArchive.CustomVer(FCEEffectorActorVersion::GUID);
84 Если (Version < FCEEffectorActorVersion::ComponentMigration)
86   Записывает в MigrateToVersion значение FCEEffectorActorVersion::ComponentMigration
```

<a id="sym-861415"></a>

## ACEEffectorActor::PostLoad

Plugins/VirtualProduction/ClonerEffector/Source/ClonerEffector/Private/Effector/CEEffectorActor.cpp, строка 90 · function

```
void ACEEffectorActor::PostLoad()
```

AST · строки 90–95

```
92 Вызывает Super::PostLoad()
94 Вызывает MigrateDeprecatedProperties()
```

<a id="sym-861416"></a>

## ACEEffectorActor::MigrateDeprecatedProperties

Plugins/VirtualProduction/ClonerEffector/Source/ClonerEffector/Private/Effector/CEEffectorActor.cpp, строка 97 · function

```
void ACEEffectorActor::MigrateDeprecatedProperties()
```

AST с фрагментами · строки 97–234

```
99 Если (MigrateToVersion == INDEX_NONE)
101   Завершает вызов без значения
104 Вызывает UE_LOGF(LogCEEffector, Warning, "%ls : Effector migrating from version %i to latest %i, please re-save this asset", *GetActorNameOrLabel(), MigrateToVersion, FCEEffectorActorVersion::LatestVersion)
106 Объявляет — PRAGMA_DISABLE_DEPRECATION_WARNINGS if (MigrateToVersion <= FCEEffectorActorVersion::ComponentMigration)
110 Вызывает EffectorComponent->SetEnabled(bEnabled)
111 Вызывает EffectorComponent->SetMagnitude(Magnitude)
112 Вызывает EffectorComponent->SetColor(Color)
115 Объявляет — const TArray<FName> TypeNames = EffectorComponent->GetEffectorTypeNames();
116 Объявляет — const int32 TypeIndex = static_cast<int32>(Type);
117 Если (TypeNames.IsValidIndex(TypeIndex))
119   Вызывает EffectorComponent->SetTypeName(TypeNames[TypeIndex])
124 Объявляет — const TArray<FName> ModeNames = EffectorComponent->GetEffectorModeNames();
125 Объявляет — const int32 ModeIndex = static_cast<int32>(Mode);
126 Если (ModeNames.IsValidIndex(ModeIndex))
128   Вызывает EffectorComponent->SetModeName(ModeNames[ModeIndex])
132 Ветка препроцессора — #if WITH_EDITOR
133   Вызывает EffectorComponent->SetVisualizerComponentVisible(bVisualizerComponentVisible)
134   Вызывает EffectorComponent->SetVisualizerSpriteVisible(bVisualizerSpriteVisible)
137 Если (UCEEffectorSphereType* SphereExtension = EffectorComponent->FindOrAddExtension<UCEEffectorSphereType>())
139   Вызывает SphereExtension->SetInnerRadius(InnerRadius)
140   Вызывает SphereExtension->SetOuterRadius(OuterRadius)
141   Вызывает SphereExtension->SetInvertType(bInvertType)
142   Вызывает SphereExtension->SetEasing(Easing)
145 Если (UCEEffectorBoxType* BoxExtension = EffectorComponent->FindOrAddExtension<UCEEffectorBoxType>())
147   Вызывает BoxExtension->SetInnerExtent(InnerExtent)
148   Вызывает BoxExtension->SetOuterExtent(OuterExtent)
149   Вызывает BoxExtension->SetInvertType(bInvertType)
150   Вызывает BoxExtension->SetEasing(Easing)
153 Если (UCEEffectorPlaneType* PlaneExtension = EffectorComponent->FindOrAddExtension<UCEEffectorPlaneType>())
155   Вызывает PlaneExtension->SetPlaneSpacing(PlaneSpacing)
156   Вызывает PlaneExtension->SetInvertType(bInvertType)
157   Вызывает PlaneExtension->SetEasing(Easing)
160 Если (UCEEffectorRadialType* RadialExtension = EffectorComponent->FindOrAddExtension<UCEEffectorRadialType>())
162   Вызывает RadialExtension->SetRadialAngle(RadialAngle)
163   Вызывает RadialExtension->SetRadialMinRadius(RadialMinRadius)
164   Вызывает RadialExtension->SetRadialMaxRadius(RadialMaxRadius)
165   Вызывает RadialExtension->SetInvertType(bInvertType)
166   Вызывает RadialExtension->SetEasing(Easing)
169 Если (UCEEffectorTorusType* TorusExtension = EffectorComponent->FindOrAddExtension<UCEEffectorTorusType>())
171   Вызывает TorusExtension->SetTorusRadius(TorusRadius)
172   Вызывает TorusExtension->SetTorusInnerRadius(TorusInnerRadius)
173   Вызывает TorusExtension->SetTorusOuterRadius(TorusOuterRadius)
174   Вызывает TorusExtension->SetInvertType(bInvertType)
175   Вызывает TorusExtension->SetEasing(Easing)
178 Если (UCEEffectorOffsetMode* OffsetExtension = EffectorComponent->FindOrAddExtension<UCEEffectorOffsetMode>())
180   Вызывает OffsetExtension->SetOffset(Offset)
181   Вызывает OffsetExtension->SetScale(Scale)
182   Вызывает OffsetExtension->SetRotation(Rotation)
185 Если (UCEEffectorTargetMode* TargetExtension = EffectorComponent->FindOrAddExtension<UCEEffectorTargetMode>())
187   Вызывает TargetExtension->SetTargetActorWeak(TargetActorWeak)
190 Если (UCEEffectorProceduralMode* NoiseExtension = EffectorComponent->FindOrAddExtension<UCEEffectorProceduralMode>())
192   Вызывает NoiseExtension->SetLocationStrength(LocationStrength)
193   Вызывает NoiseExtension->SetRotationStrength(RotationStrength)
194   Вызывает NoiseExtension->SetScaleStrength(ScaleStrength)
195   Вызывает NoiseExtension->SetFrequency(Frequency)
196   Вызывает NoiseExtension->SetPan(Pan)
199 Если (UCEEffectorPushMode* PushExtension = EffectorComponent->FindOrAddExtension<UCEEffectorPushMode>())
201   Вызывает PushExtension->SetPushDirection(PushDirection)
202   Вызывает PushExtension->SetPushStrength(PushStrength)
205 Если (UCEEffectorForceEffect* ForceExtension = EffectorComponent->FindOrAddExtension<UCEEffectorForceEffect>())
207   Вызывает ForceExtension->SetForcesEnabled(bAttractionForceEnabled || bGravityForceEnabled || bOrientationForceEnabled || bVortexForceEnabled || bCurlNoiseForceEnabled)
209   Вызывает ForceExtension->SetAttractionForceEnabled(bAttractionForceEnabled)
210   Вызывает ForceExtension->SetAttractionForceFalloff(AttractionForceFalloff)
211   Вызывает ForceExtension->SetAttractionForceStrength(AttractionForceStrength)
213   Вызывает ForceExtension->SetGravityForceEnabled(bGravityForceEnabled)
214   Вызывает ForceExtension->SetGravityForceAcceleration(GravityForceAcceleration)
216   Вызывает ForceExtension->SetOrientationForceEnabled(bOrientationForceEnabled)
217   Вызывает ForceExtension->SetOrientationForceMin(OrientationForceMin)
218   Вызывает ForceExtension->SetOrientationForceMax(OrientationForceMax)
219   Вызывает ForceExtension->SetOrientationForceRate(OrientationForceRate)
221   Вызывает ForceExtension->SetVortexForceEnabled(bVortexForceEnabled)
222   Вызывает ForceExtension->SetVortexForceAmount(VortexForceAmount)
223   Вызывает ForceExtension->SetVortexForceAxis(VortexForceAxis)
225   Вызывает ForceExtension->SetCurlNoiseForceEnabled(bCurlNoiseForceEnabled)
226   Вызывает ForceExtension->SetCurlNoiseForceFrequency(CurlNoiseForceFrequency)
227   Вызывает ForceExtension->SetCurlNoiseForceStrength(CurlNoiseForceStrength)
231 Объявляет — PRAGMA_ENABLE_DEPRECATION_WARNINGS MigrateToVersion = INDEX_NONE;
```

<a id="sym-861417"></a>

## ACEEffectorActor::RegisterToChannel

Plugins/VirtualProduction/ClonerEffector/Source/ClonerEffector/Private/Effector/CEEffectorActor.cpp, строка 236 · function

```
void ACEEffectorActor::RegisterToChannel() const
```

AST · строки 236–242

```
238 Если (EffectorComponent)
240   Вызывает EffectorComponent->RegisterToChannel()
```

<a id="sym-861418"></a>

## UCEEffectorComponent::GetModeNamePropertyName

Plugins/VirtualProduction/ClonerEffector/Source/ClonerEffector/Private/Effector/CEEffectorComponent.cpp, строка 22 · function

```
FName UCEEffectorComponent::GetModeNamePropertyName()
```

Возвращает результат GET_MEMBER_NAME_CHECKED с аргументами UCEEffectorComponent, ModeName. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 22–25

```
24 Возвращает GET_MEMBER_NAME_CHECKED(UCEEffectorComponent, ModeName)
```

<a id="sym-861419"></a>

## UCEEffectorComponent::GetTypeNamePropertyName

Plugins/VirtualProduction/ClonerEffector/Source/ClonerEffector/Private/Effector/CEEffectorComponent.cpp, строка 27 · function

```
FName UCEEffectorComponent::GetTypeNamePropertyName()
```

Возвращает результат GET_MEMBER_NAME_CHECKED с аргументами UCEEffectorComponent, TypeName. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 27–30

```
29 Возвращает GET_MEMBER_NAME_CHECKED(UCEEffectorComponent, TypeName)
```

<a id="sym-861420"></a>

## UCEEffectorComponent::UCEEffectorComponent

Plugins/VirtualProduction/ClonerEffector/Source/ClonerEffector/Private/Effector/CEEffectorComponent.cpp, строка 33 · function

```
UCEEffectorComponent::UCEEffectorComponent()
```

AST · строки 33–55

```
35 Записывает в PrimaryComponentTick.bCanEverTick значение false
38 Ветка препроцессора — #if WITH_EDITORONLY_DATA
39   Записывает в bVisualizeComponent значение true
42 Если (!IsTemplate())
45   Объявляет — const TArray<FName> TypeNames = GetEffectorTypeNames();
46   Записывает в TypeName значение !TypeNames.IsEmpty() ? FName(TypeNames[0]) : NAME_None
49   Объявляет — const TArray<FName> ModeNames = GetEffectorModeNames();
50   Записывает в ModeName значение !ModeNames.IsEmpty() ? FName(ModeNames[0]) : NAME_None
52   Вызывает UCEEffectorSubsystem::OnEffectorSetEnabled().AddUObject(this, &UCEEffectorComponent::OnEffectorSetEnabled)
53   Вызывает TransformUpdated.AddUObject(this, &UCEEffectorComponent::OnTransformUpdated)
```

<a id="sym-861421"></a>

## UCEEffectorComponent::SetEnabled

Plugins/VirtualProduction/ClonerEffector/Source/ClonerEffector/Private/Effector/CEEffectorComponent.cpp, строка 57 · function

```
void UCEEffectorComponent::SetEnabled(bool bInEnable)
```

AST · строки 57–66

```
59 Если (bInEnable == bEnabled)
61   Завершает вызов без значения
64 Записывает в bEnabled значение bInEnable
65 Вызывает OnEnabledChanged()
```

<a id="sym-861422"></a>

## UCEEffectorComponent::SetMagnitude

Plugins/VirtualProduction/ClonerEffector/Source/ClonerEffector/Private/Effector/CEEffectorComponent.cpp, строка 68 · function

```
void UCEEffectorComponent::SetMagnitude(float InMagnitude)
```

AST · строки 68–79

```
70 Записывает в InMagnitude значение FMath::Clamp(InMagnitude, 0, 1)
72 Если (FMath::IsNearlyEqual(InMagnitude, Magnitude))
74   Завершает вызов без значения
77 Записывает в Magnitude значение InMagnitude
78 Вызывает OnEffectorOptionsChanged()
```

<a id="sym-861423"></a>

## UCEEffectorComponent::SetTypeName

Plugins/VirtualProduction/ClonerEffector/Source/ClonerEffector/Private/Effector/CEEffectorComponent.cpp, строка 81 · function

```
void UCEEffectorComponent::SetTypeName(FName InTypeName)
```

AST · строки 81–95

```
83 Если (TypeName.IsEqual(InTypeName))
85   Завершает вызов без значения
88 Если (!GetEffectorTypeNames().Contains(InTypeName))
90   Завершает вызов без значения
93 Записывает в TypeName значение InTypeName
94 Вызывает OnTypeNameChanged()
```

<a id="sym-861424"></a>

## UCEEffectorComponent::SetTypeClass

Plugins/VirtualProduction/ClonerEffector/Source/ClonerEffector/Private/Effector/CEEffectorComponent.cpp, строка 97 · function

```
void UCEEffectorComponent::SetTypeClass(TSubclassOf<UCEEffectorTypeBase> InTypeClass)
```

AST · строки 97–113

```
99 Если (!InTypeClass.Get())
101   Завершает вызов без значения
104 Если (const UCEEffectorSubsystem* EffectorSubsystem = UCEEffectorSubsystem::Get())
106   Объявляет — const FName ExtensionName = EffectorSubsystem->FindExtensionName(InTypeClass);
108   Если (!ExtensionName.IsNone())
110     Вызывает SetTypeName(ExtensionName)
```

<a id="sym-861425"></a>

## UCEEffectorComponent::GetTypeClass

Plugins/VirtualProduction/ClonerEffector/Source/ClonerEffector/Private/Effector/CEEffectorComponent.cpp, строка 115 · function

```
TSubclassOf<UCEEffectorTypeBase> UCEEffectorComponent::GetTypeClass() const
```

AST · строки 115–118

```
117 Возвращает ActiveType ? ActiveType->GetClass() : nullptr
```

<a id="sym-861426"></a>

## UCEEffectorComponent::SetModeName

Plugins/VirtualProduction/ClonerEffector/Source/ClonerEffector/Private/Effector/CEEffectorComponent.cpp, строка 120 · function

```
void UCEEffectorComponent::SetModeName(FName InModeName)
```

AST · строки 120–134

```
122 Если (ModeName.IsEqual(InModeName))
124   Завершает вызов без значения
127 Если (!GetEffectorModeNames().Contains(InModeName))
129   Завершает вызов без значения
132 Записывает в ModeName значение InModeName
133 Вызывает OnModeNameChanged()
```

<a id="sym-861427"></a>

## UCEEffectorComponent::SetModeClass

Plugins/VirtualProduction/ClonerEffector/Source/ClonerEffector/Private/Effector/CEEffectorComponent.cpp, строка 136 · function

```
void UCEEffectorComponent::SetModeClass(TSubclassOf<UCEEffectorModeBase> InModeClass)
```

AST · строки 136–152

```
138 Если (!InModeClass.Get())
140   Завершает вызов без значения
143 Если (const UCEEffectorSubsystem* EffectorSubsystem = UCEEffectorSubsystem::Get())
145   Объявляет — const FName ExtensionName = EffectorSubsystem->FindExtensionName(InModeClass);
147   Если (!ExtensionName.IsNone())
149     Вызывает SetModeName(ExtensionName)
```

<a id="sym-861428"></a>

## UCEEffectorComponent::GetModeClass

Plugins/VirtualProduction/ClonerEffector/Source/ClonerEffector/Private/Effector/CEEffectorComponent.cpp, строка 154 · function

```
TSubclassOf<UCEEffectorModeBase> UCEEffectorComponent::GetModeClass() const
```

AST · строки 154–157

```
156 Возвращает ActiveMode ? ActiveMode->GetClass() : nullptr
```

<a id="sym-861429"></a>

## UCEEffectorComponent::GetClonerExtensionsWeak

Plugins/VirtualProduction/ClonerEffector/Source/ClonerEffector/Private/Effector/CEEffectorComponent.cpp, строка 159 · function

```
TConstArrayView<TWeakObjectPtr<UCEClonerEffectorExtension>> UCEEffectorComponent::GetClonerExtensionsWeak() const
```

AST · строки 159–162

```
161 Возвращает ClonerExtensionsWeak
```

<a id="sym-861430"></a>

## UCEEffectorComponent::GetChannelData

Plugins/VirtualProduction/ClonerEffector/Source/ClonerEffector/Private/Effector/CEEffectorComponent.cpp, строка 164 · function

```
FCEClonerEffectorChannelData & UCEEffectorComponent::GetChannelData()
```

Границы Ctags · строки 164–167

```
166 Возвращает ChannelData
```

<a id="sym-861431"></a>

## UCEEffectorComponent::RegisterToChannel

Plugins/VirtualProduction/ClonerEffector/Source/ClonerEffector/Private/Effector/CEEffectorComponent.cpp, строка 169 · function

```
void UCEEffectorComponent::RegisterToChannel()
```

AST · строки 169–179

```
171 Если (IsValid(this) && ChannelData.GetIdentifier() == INDEX_NONE)
174   Если (UCEEffectorSubsystem* EffectorSubsystem = UCEEffectorSubsystem::Get())
176     Вызывает EffectorSubsystem->RegisterChannelEffector(this)
```

<a id="sym-861432"></a>

## UCEEffectorComponent::UnregisterFromChannel

Plugins/VirtualProduction/ClonerEffector/Source/ClonerEffector/Private/Effector/CEEffectorComponent.cpp, строка 181 · function

```
void UCEEffectorComponent::UnregisterFromChannel()
```

AST · строки 181–188

```
184 Если (UCEEffectorSubsystem* EffectorSubsystem = UCEEffectorSubsystem::Get())
186   Вызывает EffectorSubsystem->UnregisterChannelEffector(this)
```

<a id="sym-861433"></a>

## UCEEffectorComponent::GetChannelIdentifier

Plugins/VirtualProduction/ClonerEffector/Source/ClonerEffector/Private/Effector/CEEffectorComponent.cpp, строка 190 · function

```
int32 UCEEffectorComponent::GetChannelIdentifier() const
```

Возвращает результат ChannelData.GetIdentifier без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 190–193

```
192 Возвращает ChannelData.GetIdentifier()
```

<a id="sym-861434"></a>

## UCEEffectorComponent::OnTransformUpdated

Plugins/VirtualProduction/ClonerEffector/Source/ClonerEffector/Private/Effector/CEEffectorComponent.cpp, строка 195 · function

```
void UCEEffectorComponent::OnTransformUpdated(USceneComponent * InComponent,EUpdateTransformFlags InFlags,ETeleportType InTeleportType)
```

Передаёт управление OnEffectorOptionsChanged без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 195–198

```
197 Вызывает OnEffectorOptionsChanged()
```

<a id="sym-861435"></a>

## UCEEffectorComponent::OnClonerLinked

Plugins/VirtualProduction/ClonerEffector/Source/ClonerEffector/Private/Effector/CEEffectorComponent.cpp, строка 200 · function

```
void UCEEffectorComponent::OnClonerLinked(UCEClonerEffectorExtension * InCloner)
```

AST · строки 200–209

```
202 Если (!IsValid(InCloner) || ClonerExtensionsWeak.Contains(InCloner))
204   Завершает вызов без значения
207 Вызывает ClonerExtensionsWeak.Add(InCloner)
208 Вызывает OnEffectorOptionsChanged()
```

<a id="sym-861436"></a>

## UCEEffectorComponent::OnClonerUnlinked

Plugins/VirtualProduction/ClonerEffector/Source/ClonerEffector/Private/Effector/CEEffectorComponent.cpp, строка 211 · function

```
void UCEEffectorComponent::OnClonerUnlinked(UCEClonerEffectorExtension * InCloner)
```

AST · строки 211–219

```
213 Если (!IsValid(InCloner) || !ClonerExtensionsWeak.Contains(InCloner))
215   Завершает вызов без значения
218 Вызывает ClonerExtensionsWeak.Remove(InCloner)
```

<a id="sym-861437"></a>

## UCEEffectorComponent::GetActiveEffects

Plugins/VirtualProduction/ClonerEffector/Source/ClonerEffector/Private/Effector/CEEffectorComponent.cpp, строка 221 · function

```
void UCEEffectorComponent::GetActiveEffects(TArray<UCEEffectorEffectBase * > & OutEffects) const
```

Выполняет присваивание OutEffects из ActiveEffects. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 221–224

```
223 Записывает в OutEffects значение ActiveEffects
```

<a id="sym-861438"></a>

## UCEEffectorComponent::GetExtension

Plugins/VirtualProduction/ClonerEffector/Source/ClonerEffector/Private/Effector/CEEffectorComponent.cpp, строка 226 · function

```
UCEEffectorExtensionBase * UCEEffectorComponent::GetExtension(TSubclassOf<UCEEffectorExtensionBase> InExtensionClass) const
```

AST · строки 226–243

```
228 Объявляет — const UCEEffectorSubsystem* Subsystem = UCEEffectorSubsystem::Get();
230 Если (!Subsystem)
232   Возвращает nullptr
235 Объявляет — const FName ExtensionName = Subsystem->FindExtensionName(InExtensionClass.Get());
237 Если (ExtensionName.IsNone())
239   Возвращает nullptr
242 Возвращает GetExtension(ExtensionName)
```

<a id="sym-861439"></a>

## UCEEffectorComponent::GetExtension

Plugins/VirtualProduction/ClonerEffector/Source/ClonerEffector/Private/Effector/CEEffectorComponent.cpp, строка 245 · function

```
UCEEffectorExtensionBase * UCEEffectorComponent::GetExtension(FName InExtensionName) const
```

AST · строки 245–256

```
247 Перебор — for (const TObjectPtr<UCEEffectorExtensionBase>& ExtensionInstance : ExtensionInstances)
249   Если (ExtensionInstance && ExtensionInstance->GetExtensionName() == InExtensionName)
251     Возвращает ExtensionInstance
255 Возвращает nullptr
```

<a id="sym-861440"></a>

## UCEEffectorComponent::RequestClonerUpdate

Plugins/VirtualProduction/ClonerEffector/Source/ClonerEffector/Private/Effector/CEEffectorComponent.cpp, строка 258 · function

```
void UCEEffectorComponent::RequestClonerUpdate(bool bInImmediate)
```

AST · строки 258–283

```
260 Если (bInImmediate)
262   Перебор — for (const TWeakObjectPtr<UCEClonerEffectorExtension>& ClonerExtensionWeak : GetClonerExtensionsWeak())
264     Если (UCEClonerEffectorExtension* ClonerExtension = ClonerExtensionWeak.Get())
266       Вызывает ClonerExtension->MarkExtensionDirty(bInImmediate)
270 Иначе
272   Объявляет — TWeakObjectPtr<UCEEffectorComponent> ThisWeak(this);
273   Вызывает FTSTicker::GetCoreTicker().AddTicker(FTickerDelegate::CreateLambda([ThisWeak](float InDeltaTime) { if (UCEEffectorComponent* EffectorComponent = ThisWeak.Get()) { EffectorComponent->RequestClonerUpdate(true); } return false; }))
```

<a id="sym-861441"></a>

## UCEEffectorComponent::RequestClonerUpdate::__anond59a38940102

Plugins/VirtualProduction/ClonerEffector/Source/ClonerEffector/Private/Effector/CEEffectorComponent.cpp, строка 274 · function

```
UCEEffectorComponent::RequestClonerUpdate::__anond59a38940102(float InDeltaTime)
```

Лямбда AST · строки 274–281

```
273 Захват лямбды — [ThisWeak]
275 Если (UCEEffectorComponent* EffectorComponent = ThisWeak.Get())
277   Вызывает EffectorComponent->RequestClonerUpdate(true)
280 Возвращает false
```

<a id="sym-861442"></a>

## UCEEffectorComponent::OnComponentCreated

Plugins/VirtualProduction/ClonerEffector/Source/ClonerEffector/Private/Effector/CEEffectorComponent.cpp, строка 285 · function

```
void UCEEffectorComponent::OnComponentCreated()
```

AST · строки 285–290

```
287 Вызывает Super::OnComponentCreated()
289 Вызывает OnEffectorOptionsChanged()
```

<a id="sym-861443"></a>

## UCEEffectorComponent::OnComponentDestroyed

Plugins/VirtualProduction/ClonerEffector/Source/ClonerEffector/Private/Effector/CEEffectorComponent.cpp, строка 292 · function

```
void UCEEffectorComponent::OnComponentDestroyed(bool bDestroyingHierarchy)
```

AST · строки 292–297

```
294 Вызывает Super::OnComponentDestroyed(bDestroyingHierarchy)
296 Вызывает UnregisterFromChannel()
```

<a id="sym-861444"></a>

## UCEEffectorComponent::PostEditImport

Plugins/VirtualProduction/ClonerEffector/Source/ClonerEffector/Private/Effector/CEEffectorComponent.cpp, строка 299 · function

```
void UCEEffectorComponent::PostEditImport()
```

AST с фрагментами · строки 299–317

```
301 Вызывает Super::PostEditImport()
303 Если (AActor* Owner = GetOwner())
305   Перебор — for (const TWeakObjectPtr<UCEClonerEffectorExtension>& ClonerExtensionWeak : ClonerExtensionsWeak)
307     Если (UCEClonerEffectorExtension* ClonerExtension = ClonerExtensionWeak.Get())
309       Вызывает UE_LOGF(LogCEEffector, Log, "Linking effector %ls to cloner %ls after duplication", *Owner->GetActorNameOrLabel(), *ClonerExtension->GetClonerComponent()->GetOwner()->GetActorNameOrLabel())
311       Вызывает ClonerExtension->LinkEffector(Owner)
316 Вызывает OnEffectorOptionsChanged()
```

<a id="sym-861445"></a>

## UCEEffectorComponent::PostLoad

Plugins/VirtualProduction/ClonerEffector/Source/ClonerEffector/Private/Effector/CEEffectorComponent.cpp, строка 319 · function

```
void UCEEffectorComponent::PostLoad()
```

AST · строки 319–324

```
321 Вызывает Super::PostLoad()
323 Вызывает OnEffectorOptionsChanged()
```

<a id="sym-861446"></a>

## UCEEffectorComponent::PostDuplicate

Plugins/VirtualProduction/ClonerEffector/Source/ClonerEffector/Private/Effector/CEEffectorComponent.cpp, строка 326 · function

```
void UCEEffectorComponent::PostDuplicate(EDuplicateMode::Type InDuplicateMode)
```

AST · строки 326–331

```
328 Вызывает Super::PostDuplicate(InDuplicateMode)
330 Вызывает OnEffectorOptionsChanged()
```

<a id="sym-861447"></a>

## UCEEffectorComponent::ForceRefreshLinkedCloners

Plugins/VirtualProduction/ClonerEffector/Source/ClonerEffector/Private/Effector/CEEffectorComponent.cpp, строка 334 · function

```
void UCEEffectorComponent::ForceRefreshLinkedCloners()
```

Передаёт управление RequestClonerUpdate с аргументами true. Сам вызов записан как отдельная инструкция.

AST · строки 334–337

```
336 Вызывает RequestClonerUpdate(true)
```

<a id="sym-861448"></a>

## UCEEffectorComponent::PostEditChangeProperty

Plugins/VirtualProduction/ClonerEffector/Source/ClonerEffector/Private/Effector/CEEffectorComponent.cpp, строка 351 · function

```
void UCEEffectorComponent::PostEditChangeProperty(FPropertyChangedEvent & InPropertyChangedEvent)
```

AST · строки 351–356

```
353 Вызывает Super::PostEditChangeProperty(InPropertyChangedEvent)
355 Вызывает PropertyChangeDispatcher.OnPropertyChanged(this, InPropertyChangedEvent)
```

<a id="sym-861449"></a>

## UCEEffectorComponent::PostEditUndo

Plugins/VirtualProduction/ClonerEffector/Source/ClonerEffector/Private/Effector/CEEffectorComponent.cpp, строка 358 · function

```
void UCEEffectorComponent::PostEditUndo()
```

AST · строки 358–370

```
360 Вызывает Super::PostEditUndo()
362 Если (IsValid(this))
364   Вызывает OnEffectorOptionsChanged()
366 Иначе
368   Вызывает UnregisterFromChannel()
```

<a id="sym-861450"></a>

## UCEEffectorComponent::SetVisualizerComponentVisible

Plugins/VirtualProduction/ClonerEffector/Source/ClonerEffector/Private/Effector/CEEffectorComponent.cpp, строка 372 · function

```
void UCEEffectorComponent::SetVisualizerComponentVisible(bool bInVisible)
```

AST · строки 372–381

```
374 Если (bVisualizerComponentVisible == bInVisible)
376   Завершает вызов без значения
379 Записывает в bVisualizerComponentVisible значение bInVisible
380 Вызывает OnVisualizerOptionsChanged()
```

<a id="sym-861451"></a>

## UCEEffectorComponent::SetVisualizerSpriteVisible

Plugins/VirtualProduction/ClonerEffector/Source/ClonerEffector/Private/Effector/CEEffectorComponent.cpp, строка 383 · function

```
void UCEEffectorComponent::SetVisualizerSpriteVisible(bool bInVisible)
```

AST · строки 383–392

```
385 Если (bVisualizerSpriteVisible == bInVisible)
387   Завершает вызов без значения
390 Записывает в bVisualizerSpriteVisible значение bInVisible
391 Вызывает OnVisualizerOptionsChanged()
```

<a id="sym-861452"></a>

## UCEEffectorComponent::AddVisualizerComponent

Plugins/VirtualProduction/ClonerEffector/Source/ClonerEffector/Private/Effector/CEEffectorComponent.cpp, строка 394 · function

```
int32 UCEEffectorComponent::AddVisualizerComponent(UDynamicMeshComponent * InVisualizerComponent)
```

AST · строки 394–430

```
396 Если (!IsValid(InVisualizerComponent) || InVisualizerComponent->GetOwner() != GetOwner())
398   Возвращает INDEX_NONE
401 Объявляет — int32 Index = VisualizerComponentsWeak.Find(InVisualizerComponent);
403 Если (Index != INDEX_NONE)
405   Возвращает Index
408 Записывает в Index значение VisualizerComponentsWeak.Add(InVisualizerComponent)
410 Объявляет — UMaterialInstanceDynamic* DynamicVisualizerMaterial = VisualizerMaterialsWeak.IsValidIndex(Index) ? VisualizerMaterialsWeak[Index].Get() : nullptr;
412 Если (UMaterialInterface* VisualizerMaterial = LoadObject<UMaterialInterface>(nullptr, VisualizerMaterialPath))
414   Записывает в DynamicVisualizerMaterial значение UMaterialInstanceDynamic::Create( VisualizerMaterial, this )
420 Вызывает VisualizerMaterialsWeak.Add(DynamicVisualizerMaterial)
422 Вызывает InVisualizerComponent->SetHiddenInGame(true)
423 Вызывает InVisualizerComponent->SetTranslucentSortPriority(Index)
424 Ветка препроцессора — #if WITH_EDITOR
425   Вызывает InVisualizerComponent->SetIsVisualizationComponent(true)
427 Записывает в InVisualizerComponent->bIsEditorOnly значение true
429 Возвращает Index
```

<a id="sym-861453"></a>

## UCEEffectorComponent::UpdateVisualizer

Plugins/VirtualProduction/ClonerEffector/Source/ClonerEffector/Private/Effector/CEEffectorComponent.cpp, строка 432 · function

```
void UCEEffectorComponent::UpdateVisualizer(int32 InVisualizerIndex,TFunctionRef<void (UDynamicMesh *)> InMeshFunction) const
```

AST · строки 432–460

```
434 Объявляет — UDynamicMeshComponent* MeshComponent = VisualizerComponentsWeak.IsValidIndex(InVisualizerIndex) ? VisualizerComponentsWeak[InVisualizerIndex].Get() : nullptr;
436 Если (!IsValid(MeshComponent))
438   Завершает вызов без значения
441 Объявляет — UDynamicMesh* DynamicMesh = MeshComponent->GetDynamicMesh();
443 Вызывает DynamicMesh->EditMesh([](FDynamicMesh3& InMesh) { InMesh.Clear(); })
448 Если (bVisualizerComponentVisible)
450   Вызывает InMeshFunction(DynamicMesh)
453 Объявляет — UMaterialInstanceDynamic* VisualizerMaterial = VisualizerMaterialsWeak.IsValidIndex(InVisualizerIndex) ? VisualizerMaterialsWeak[InVisualizerIndex].Get() : nullptr;
456 Если (IsValid(VisualizerMaterial))
458   Вызывает MeshComponent->SetMaterial(0, VisualizerMaterial)
```

<a id="sym-861454"></a>

## UCEEffectorComponent::UpdateVisualizer::__anond59a38940202

Plugins/VirtualProduction/ClonerEffector/Source/ClonerEffector/Private/Effector/CEEffectorComponent.cpp, строка 444 · function

```
UCEEffectorComponent::UpdateVisualizer::__anond59a38940202(FDynamicMesh3& InMesh)
```

Лямбда AST · строки 444–446

```
443 Захват лямбды — []
445 Вызывает InMesh.Clear()
```

<a id="sym-861455"></a>

## UCEEffectorComponent::SetVisualizerColor

Plugins/VirtualProduction/ClonerEffector/Source/ClonerEffector/Private/Effector/CEEffectorComponent.cpp, строка 462 · function

```
void UCEEffectorComponent::SetVisualizerColor(int32 InVisualizerIndex,const FLinearColor & InColor)
```

AST · строки 462–472

```
464 Объявляет — UMaterialInstanceDynamic* VisualizerMaterial = VisualizerMaterialsWeak.IsValidIndex(InVisualizerIndex) ? VisualizerMaterialsWeak[InVisualizerIndex].Get() : nullptr;
466 Если (!IsValid(VisualizerMaterial))
468   Завершает вызов без значения
471 Вызывает VisualizerMaterial->SetVectorParameterValue(VisualizerColorName, InColor)
```

<a id="sym-861456"></a>

## UCEEffectorComponent::SetColor

Plugins/VirtualProduction/ClonerEffector/Source/ClonerEffector/Private/Effector/CEEffectorComponent.cpp, строка 475 · function

```
void UCEEffectorComponent::SetColor(const FLinearColor & InColor)
```

AST · строки 475–484

```
477 Если (Color.Equals(InColor))
479   Завершает вызов без значения
482 Записывает в Color значение InColor
483 Вызывает OnEffectorOptionsChanged()
```

<a id="sym-861457"></a>

## UCEEffectorComponent::OnEnabledChanged

Plugins/VirtualProduction/ClonerEffector/Source/ClonerEffector/Private/Effector/CEEffectorComponent.cpp, строка 486 · function

```
void UCEEffectorComponent::OnEnabledChanged()
```

AST · строки 486–496

```
488 Если (bEnabled)
490   Вызывает OnEffectorEnabled()
492 Иначе
494   Вызывает OnEffectorDisabled()
```

<a id="sym-861458"></a>

## UCEEffectorComponent::OnEffectorEnabled

Plugins/VirtualProduction/ClonerEffector/Source/ClonerEffector/Private/Effector/CEEffectorComponent.cpp, строка 498 · function

```
void UCEEffectorComponent::OnEffectorEnabled()
```

AST · строки 498–519

```
500 Если (ActiveType)
502   Вызывает ActiveType->ActivateExtension()
505 Если (ActiveMode)
507   Вызывает ActiveMode->ActivateExtension()
510 Перебор — for (const TObjectPtr<UCEEffectorEffectBase>& ActiveEffect : ActiveEffects)
512   Если (ActiveEffect)
514     Вызывает ActiveEffect->ActivateExtension()
518 Вызывает OnEffectorOptionsChanged()
```

<a id="sym-861459"></a>

## UCEEffectorComponent::OnEffectorDisabled

Plugins/VirtualProduction/ClonerEffector/Source/ClonerEffector/Private/Effector/CEEffectorComponent.cpp, строка 521 · function

```
void UCEEffectorComponent::OnEffectorDisabled()
```

AST · строки 521–546

```
523 Записывает в ChannelData.Magnitude значение 0.f
525 Если (ActiveType)
527   Вызывает ActiveType->DeactivateExtension()
530 Если (ActiveMode)
532   Вызывает ActiveMode->DeactivateExtension()
535 Перебор — for (const TObjectPtr<UCEEffectorEffectBase>& ActiveEffect : ActiveEffects)
537   Если (ActiveEffect)
539     Вызывает ActiveEffect->DeactivateExtension()
543 Ветка препроцессора — #if WITH_EDITOR
544   Вызывает OnVisualizerOptionsChanged()
```

<a id="sym-861460"></a>

## UCEEffectorComponent::OnEffectorSetEnabled

Plugins/VirtualProduction/ClonerEffector/Source/ClonerEffector/Private/Effector/CEEffectorComponent.cpp, строка 548 · function

```
void UCEEffectorComponent::OnEffectorSetEnabled(const UWorld * InWorld,bool bInEnabled,bool bInTransact)
```

AST · строки 548–561

```
550 Если (GetWorld() == InWorld)
552   Ветка препроцессора — #if WITH_EDITOR
553     Если (bInTransact)
555       Вызывает Modify()
559   Вызывает SetEnabled(bInEnabled)
```

<a id="sym-861461"></a>

## UCEEffectorComponent::OnEffectorOptionsChanged

Plugins/VirtualProduction/ClonerEffector/Source/ClonerEffector/Private/Effector/CEEffectorComponent.cpp, строка 563 · function

```
void UCEEffectorComponent::OnEffectorOptionsChanged()
```

AST · строки 563–585

```
565 Вызывает RegisterToChannel()
568 Записывает в ChannelData.Magnitude значение bEnabled ? GetMagnitude() : 0.f
569 Записывает в ChannelData.Color значение Color
572 Записывает в ChannelData.Location значение GetComponentLocation()
573 Записывает в ChannelData.Rotation значение GetComponentRotation().Quaternion()
574 Записывает в ChannelData.Scale значение GetComponentScale()
577 Вызывает OnTypeNameChanged()
580 Вызывает OnModeNameChanged()
582 Ветка препроцессора — #if WITH_EDITOR
583   Вызывает OnVisualizerOptionsChanged()
```

<a id="sym-861462"></a>

## UCEEffectorComponent::OnTypeNameChanged

Plugins/VirtualProduction/ClonerEffector/Source/ClonerEffector/Private/Effector/CEEffectorComponent.cpp, строка 587 · function

```
void UCEEffectorComponent::OnTypeNameChanged()
```

AST · строки 587–631

```
589 Объявляет — const TArray<FName> TypeNames = GetEffectorTypeNames();
592 Если (!TypeNames.Contains(TypeName) && !TypeNames.IsEmpty())
594   Записывает в TypeName значение TypeNames[0]
596   Перебор — for (const FName& ExtensionName : TypeNames)
598     Если (const UCEEffectorExtensionBase* ExtensionType = GetExtension(ExtensionName))
600       Если (ExtensionType->RedirectExtensionName(TypeName))
602         Записывает в TypeName значение ExtensionType->GetExtensionName()
603         Выходит из ближайшего цикла или switch — break;
609 Если (UCEEffectorTypeBase* Type = Cast<UCEEffectorTypeBase>(FindOrAddExtension(TypeName)))
611   Если (ActiveType != Type)
613     Если (ActiveType)
615       Вызывает ActiveType->DeactivateExtension()
618     Записывает в ActiveType значение Type
620     Если (ActiveType)
622       Вызывает ActiveType->ActivateExtension()
623       Вызывает ActiveType->UpdateExtensionParameters()
626   Иначе
628     Вызывает ActiveType->UpdateExtensionParameters()
```

<a id="sym-861463"></a>

## UCEEffectorComponent::OnModeNameChanged

Plugins/VirtualProduction/ClonerEffector/Source/ClonerEffector/Private/Effector/CEEffectorComponent.cpp, строка 633 · function

```
void UCEEffectorComponent::OnModeNameChanged()
```

AST · строки 633–679

```
635 Объявляет — const TArray<FName> ModeNames = GetEffectorModeNames();
638 Если (!ModeNames.Contains(ModeName) && !ModeNames.IsEmpty())
640   Записывает в ModeName значение ModeNames[0]
642   Перебор — for (const FName& ExtensionName : ModeNames)
644     Если (const UCEEffectorExtensionBase* ExtensionMode = GetExtension(ExtensionName))
646       Если (ExtensionMode->RedirectExtensionName(ModeName))
648         Записывает в ModeName значение ExtensionMode->GetExtensionName()
649         Выходит из ближайшего цикла или switch — break;
655 Если (UCEEffectorModeBase* Mode = Cast<UCEEffectorModeBase>(FindOrAddExtension(ModeName)))
657   Если (ActiveMode != Mode)
659     Если (ActiveMode)
661       Вызывает ActiveMode->DeactivateExtension()
664     Записывает в ActiveMode значение Mode
666     Если (ActiveMode)
668       Вызывает ActiveMode->ActivateExtension()
669       Вызывает ActiveMode->UpdateExtensionParameters()
672   Иначе
674     Вызывает ActiveMode->UpdateExtensionParameters()
678 Вызывает OnEffectsChanged()
```

<a id="sym-861464"></a>

## UCEEffectorComponent::OnEffectsChanged

Plugins/VirtualProduction/ClonerEffector/Source/ClonerEffector/Private/Effector/CEEffectorComponent.cpp, строка 681 · function

```
void UCEEffectorComponent::OnEffectsChanged()
```

AST · строки 681–714

```
683 Если (!ActiveMode)
685   Завершает вызов без значения
688 Объявляет — TArray<TObjectPtr<UCEEffectorEffectBase>> RemoveEffects = ActiveEffects;
690 Перебор — for (const TSubclassOf<UCEEffectorEffectBase>& SupportedEffect : ActiveMode->GetSupportedEffects())
692   Если (UCEEffectorEffectBase* Effect = Cast<UCEEffectorEffectBase>(FindOrAddExtension(SupportedEffect)))
694     Если (RemoveEffects.Remove(Effect) == 0)
696       Вызывает Effect->ActivateExtension()
698       Вызывает ActiveEffects.Add(Effect)
701     Вызывает Effect->UpdateExtensionParameters()
705 Перебор — for (const TObjectPtr<UCEEffectorEffectBase>& ActiveEffect : RemoveEffects)
707   Если (IsValid(ActiveEffect))
709     Вызывает ActiveEffect->DeactivateExtension()
711     Вызывает ActiveEffects.Remove(ActiveEffect)
```

<a id="sym-861465"></a>

## UCEEffectorComponent::OnVisualizerOptionsChanged

Plugins/VirtualProduction/ClonerEffector/Source/ClonerEffector/Private/Effector/CEEffectorComponent.cpp, строка 717 · function

```
void UCEEffectorComponent::OnVisualizerOptionsChanged()
```

AST · строки 717–750

```
720 Если (!GIsEditor)
722   Завершает вызов без значения
725 Перебор — for (const TWeakObjectPtr<UDynamicMeshComponent>& VisualizerComponentWeak : VisualizerComponentsWeak)
727   Если (UDynamicMeshComponent* VisualizerComponent = VisualizerComponentWeak.Get())
729     Вызывает VisualizerComponent->SetVisibility(bEnabled && bVisualizerComponentVisible, false)
733 Если (UTexture2D* SpriteTexture = LoadObject<UTexture2D>(nullptr, SpriteTexturePath))
735   Если (IsValid(GetWorld()))
737     Вызывает CreateSpriteComponent(SpriteTexture)
740   Если (IsValid(SpriteComponent))
742     Если (SpriteComponent->Sprite != SpriteTexture)
744       Вызывает SpriteComponent->SetSprite(SpriteTexture)
747     Вызывает SpriteComponent->SetVisibility(bVisualizerSpriteVisible, /** bPropagateToChildren */false)
```

<a id="sym-861466"></a>

## UCEEffectorComponent::GetEffectorTypeNames

Plugins/VirtualProduction/ClonerEffector/Source/ClonerEffector/Private/Effector/CEEffectorComponent.cpp, строка 753 · function

```
TArray<FName> UCEEffectorComponent::GetEffectorTypeNames() const
```

AST · строки 753–763

```
755 Объявляет — TArray<FName> TypeNames;
757 Если (const UCEEffectorSubsystem* EffectorSubsystem = UCEEffectorSubsystem::Get())
759   Записывает в TypeNames значение EffectorSubsystem->GetExtensionNames<UCEEffectorTypeBase>().Array()
762 Возвращает TypeNames
```

<a id="sym-861467"></a>

## UCEEffectorComponent::GetEffectorModeNames

Plugins/VirtualProduction/ClonerEffector/Source/ClonerEffector/Private/Effector/CEEffectorComponent.cpp, строка 765 · function

```
TArray<FName> UCEEffectorComponent::GetEffectorModeNames() const
```

AST · строки 765–775

```
767 Объявляет — TArray<FName> ModeNames;
769 Если (const UCEEffectorSubsystem* EffectorSubsystem = UCEEffectorSubsystem::Get())
771   Записывает в ModeNames значение EffectorSubsystem->GetExtensionNames<UCEEffectorModeBase>().Array()
774 Возвращает ModeNames
```

<a id="sym-861468"></a>

## UCEEffectorComponent::FindOrAddExtension

Plugins/VirtualProduction/ClonerEffector/Source/ClonerEffector/Private/Effector/CEEffectorComponent.cpp, строка 777 · function

```
UCEEffectorExtensionBase * UCEEffectorComponent::FindOrAddExtension(TSubclassOf<UCEEffectorExtensionBase> InClass)
```

AST · строки 777–794

```
779 Объявляет — const UCEEffectorSubsystem* Subsystem = UCEEffectorSubsystem::Get();
781 Если (!Subsystem)
783   Возвращает nullptr
786 Объявляет — const FName ExtensionName = Subsystem->FindExtensionName(InClass);
788 Если (ExtensionName.IsNone())
790   Возвращает nullptr
793 Возвращает FindOrAddExtension(ExtensionName)
```

<a id="sym-861469"></a>

## UCEEffectorComponent::FindOrAddExtension

Plugins/VirtualProduction/ClonerEffector/Source/ClonerEffector/Private/Effector/CEEffectorComponent.cpp, строка 796 · function

```
UCEEffectorExtensionBase * UCEEffectorComponent::FindOrAddExtension(FName InExtensionName)
```

AST · строки 796–823

```
799 Объявляет — UCEEffectorExtensionBase* NewActiveExtension = nullptr;
800 Перебор — for (TObjectPtr<UCEEffectorExtensionBase>& ExtensionInstance : ExtensionInstances)
802   Если (IsValid(ExtensionInstance) && ExtensionInstance->GetExtensionName() == InExtensionName)
804     Записывает в NewActiveExtension значение ExtensionInstance
805     Выходит из ближайшего цикла или switch — break;
810 Если (!NewActiveExtension)
812   Объявляет — UCEEffectorSubsystem* Subsystem = UCEEffectorSubsystem::Get();
813   Если (!Subsystem)
815     Возвращает nullptr
818   Записывает в NewActiveExtension значение Subsystem->CreateNewExtension(InExtensionName, this)
819   Вызывает ExtensionInstances.Add(NewActiveExtension)
822 Возвращает NewActiveExtension
```

<a id="sym-861470"></a>

## UCEEffectorExtensionBase::GetExtensionSection

Plugins/VirtualProduction/ClonerEffector/Source/ClonerEffector/Private/Effector/CEEffectorExtensionBase.cpp, строка 8 · function

```
FCEExtensionSection UCEEffectorExtensionBase::GetExtensionSection() const
```

AST · строки 8–11

```
10 Возвращает UE::ClonerEffector::EditorSection::GetExtensionSectionFromClass(GetClass())
```

<a id="sym-861471"></a>

## UCEEffectorExtensionBase::GetEffectorComponent

Plugins/VirtualProduction/ClonerEffector/Source/ClonerEffector/Private/Effector/CEEffectorExtensionBase.cpp, строка 14 · function

```
UCEEffectorComponent * UCEEffectorExtensionBase::GetEffectorComponent() const
```

AST · строки 14–17

```
16 Возвращает GetTypedOuter<UCEEffectorComponent>()
```

<a id="sym-861472"></a>

## UCEEffectorExtensionBase::UpdateExtensionParameters

Plugins/VirtualProduction/ClonerEffector/Source/ClonerEffector/Private/Effector/CEEffectorExtensionBase.cpp, строка 19 · function

```
void UCEEffectorExtensionBase::UpdateExtensionParameters(bool bInUpdateLinkedCloners)
```

AST · строки 19–40

```
21 Если (!IsExtensionActive())
23   Завершает вызов без значения
26 Если (UCEEffectorComponent* EffectorComponent = GetEffectorComponent())
28   Если (!EffectorComponent->GetEnabled())
30     Завершает вызов без значения
33   Вызывает OnExtensionParametersChanged(EffectorComponent)
35   Если (bInUpdateLinkedCloners)
37     Вызывает EffectorComponent->RequestClonerUpdate(/** Immediate */false)
```

<a id="sym-861473"></a>

## UCEEffectorExtensionBase::ActivateExtension

Plugins/VirtualProduction/ClonerEffector/Source/ClonerEffector/Private/Effector/CEEffectorExtensionBase.cpp, строка 42 · function

```
void UCEEffectorExtensionBase::ActivateExtension()
```

AST · строки 42–50

```
44 Если (!bExtensionActive)
46   Записывает в bExtensionActive значение true
47   Вызывает OnExtensionActivated()
48   Вызывает UpdateExtensionParameters()
```

<a id="sym-861474"></a>

## UCEEffectorExtensionBase::DeactivateExtension

Plugins/VirtualProduction/ClonerEffector/Source/ClonerEffector/Private/Effector/CEEffectorExtensionBase.cpp, строка 52 · function

```
void UCEEffectorExtensionBase::DeactivateExtension()
```

AST · строки 52–59

```
54 Если (bExtensionActive)
56   Записывает в bExtensionActive значение false
57   Вызывает OnExtensionDeactivated()
```

<a id="sym-861475"></a>

## UCEEffectorExtensionBase::PostEditImport

Plugins/VirtualProduction/ClonerEffector/Source/ClonerEffector/Private/Effector/CEEffectorExtensionBase.cpp, строка 61 · function

```
void UCEEffectorExtensionBase::PostEditImport()
```

AST · строки 61–66

```
63 Вызывает Super::PostEditImport()
65 Вызывает UpdateExtensionParameters()
```

<a id="sym-861476"></a>

## UCEEffectorExtensionBase::OnExtensionPropertyChanged

Plugins/VirtualProduction/ClonerEffector/Source/ClonerEffector/Private/Effector/CEEffectorExtensionBase.cpp, строка 68 · function

```
void UCEEffectorExtensionBase::OnExtensionPropertyChanged()
```

Передаёт управление UpdateExtensionParameters без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 68–71

```
70 Вызывает UpdateExtensionParameters()
```

<a id="sym-861477"></a>

## UCEEffectorDelayEffect::SetDelayEnabled

Plugins/VirtualProduction/ClonerEffector/Source/ClonerEffector/Private/Effector/Effects/CEEffectorDelayEffect.cpp, строка 7 · function

```
void UCEEffectorDelayEffect::SetDelayEnabled(bool bInEnabled)
```

AST · строки 7–16

```
9 Если (bDelayEnabled == bInEnabled)
11   Завершает вызов без значения
14 Записывает в bDelayEnabled значение bInEnabled
15 Вызывает UpdateExtensionParameters()
```

<a id="sym-861478"></a>

## UCEEffectorDelayEffect::SetDelayInDuration

Plugins/VirtualProduction/ClonerEffector/Source/ClonerEffector/Private/Effector/Effects/CEEffectorDelayEffect.cpp, строка 18 · function

```
void UCEEffectorDelayEffect::SetDelayInDuration(float InDuration)
```

AST · строки 18–28

```
20 Записывает в InDuration значение FMath::Max(InDuration, 0.f)
21 Если (FMath::IsNearlyEqual(DelayInDuration, InDuration))
23   Завершает вызов без значения
26 Записывает в DelayInDuration значение InDuration
27 Вызывает UpdateExtensionParameters()
```

<a id="sym-861479"></a>

## UCEEffectorDelayEffect::SetDelayOutDuration

Plugins/VirtualProduction/ClonerEffector/Source/ClonerEffector/Private/Effector/Effects/CEEffectorDelayEffect.cpp, строка 30 · function

```
void UCEEffectorDelayEffect::SetDelayOutDuration(float InDuration)
```

AST · строки 30–40

```
32 Записывает в InDuration значение FMath::Max(InDuration, 0.f)
33 Если (FMath::IsNearlyEqual(DelayOutDuration, InDuration))
35   Завершает вызов без значения
38 Записывает в DelayOutDuration значение InDuration
39 Вызывает UpdateExtensionParameters()
```

<a id="sym-861480"></a>

## UCEEffectorDelayEffect::SetDelaySpringFrequency

Plugins/VirtualProduction/ClonerEffector/Source/ClonerEffector/Private/Effector/Effects/CEEffectorDelayEffect.cpp, строка 42 · function

```
void UCEEffectorDelayEffect::SetDelaySpringFrequency(float InFrequency)
```

AST · строки 42–52

```
44 Записывает в InFrequency значение FMath::Max(InFrequency, 1.f)
45 Если (FMath::IsNearlyEqual(DelaySpringFrequency, InFrequency))
47   Завершает вызов без значения
50 Записывает в DelaySpringFrequency значение InFrequency
51 Вызывает UpdateExtensionParameters()
```

<a id="sym-861481"></a>

## UCEEffectorDelayEffect::SetDelaySpringFalloff

Plugins/VirtualProduction/ClonerEffector/Source/ClonerEffector/Private/Effector/Effects/CEEffectorDelayEffect.cpp, строка 54 · function

```
void UCEEffectorDelayEffect::SetDelaySpringFalloff(float InFalloff)
```

AST · строки 54–64

```
56 Записывает в InFalloff значение FMath::Max(InFalloff, 1.f)
57 Если (FMath::IsNearlyEqual(DelaySpringFalloff, InFalloff))
59   Завершает вызов без значения
62 Записывает в DelaySpringFalloff значение InFalloff
63 Вызывает UpdateExtensionParameters()
```

<a id="sym-861482"></a>

## UCEEffectorDelayEffect::PostEditChangeProperty

Plugins/VirtualProduction/ClonerEffector/Source/ClonerEffector/Private/Effector/Effects/CEEffectorDelayEffect.cpp, строка 75 · function

```
void UCEEffectorDelayEffect::PostEditChangeProperty(FPropertyChangedEvent & InPropertyChangedEvent)
```

AST · строки 75–80

```
77 Вызывает Super::PostEditChangeProperty(InPropertyChangedEvent)
79 Вызывает PropertyChangeDispatcher.OnPropertyChanged(this, InPropertyChangedEvent)
```

<a id="sym-861483"></a>

## UCEEffectorDelayEffect::UpdateEffectChannelData

Plugins/VirtualProduction/ClonerEffector/Source/ClonerEffector/Private/Effector/Effects/CEEffectorDelayEffect.cpp, строка 83 · function

```
void UCEEffectorDelayEffect::UpdateEffectChannelData(FCEClonerEffectorChannelData & InChannelData,bool bInEnabled)
```

AST · строки 83–101

```
85 Вызывает Super::UpdateEffectChannelData(InChannelData, bInEnabled)
87 Обновляет bInEnabled операцией &= с bDelayEnabled
89 Если (bInEnabled)
91   Записывает в InChannelData.DelayInDuration значение DelayInDuration
92   Записывает в InChannelData.DelayOutDuration значение DelayOutDuration
93   Записывает в InChannelData.DelaySpringFrequency значение DelaySpringFrequency * DelayOutDuration
94   Записывает в InChannelData.DelaySpringFalloff значение DelaySpringFalloff
96 Иначе
98   Записывает в InChannelData.DelayInDuration значение 0.f
99   Записывает в InChannelData.DelayOutDuration значение 0.f
```

<a id="sym-861484"></a>

## UCEEffectorEffectBase::OnExtensionParametersChanged

Plugins/VirtualProduction/ClonerEffector/Source/ClonerEffector/Private/Effector/Effects/CEEffectorEffectBase.cpp, строка 7 · function

```
void UCEEffectorEffectBase::OnExtensionParametersChanged(UCEEffectorComponent * InComponent)
```

AST · строки 7–12

```
9 Вызывает Super::OnExtensionParametersChanged(InComponent)
11 Вызывает UpdateEffectChannelData(InComponent->GetChannelData(), /** Enabled */true)
```

<a id="sym-861485"></a>

## UCEEffectorEffectBase::OnExtensionDeactivated

Plugins/VirtualProduction/ClonerEffector/Source/ClonerEffector/Private/Effector/Effects/CEEffectorEffectBase.cpp, строка 14 · function

```
void UCEEffectorEffectBase::OnExtensionDeactivated()
```

AST · строки 14–22

```
16 Вызывает Super::OnExtensionDeactivated()
18 Если (UCEEffectorComponent* EffectorComponent = GetEffectorComponent())
20   Вызывает UpdateEffectChannelData(EffectorComponent->GetChannelData(), /** Enabled */false)
```

<a id="sym-861486"></a>

## UCEEffectorForceEffect::SetForcesEnabled

Plugins/VirtualProduction/ClonerEffector/Source/ClonerEffector/Private/Effector/Effects/CEEffectorForceEffect.cpp, строка 8 · function

```
void UCEEffectorForceEffect::SetForcesEnabled(bool bInForcesEnabled)
```

AST · строки 8–17

```
10 Если (bForcesEnabled == bInForcesEnabled)
12   Завершает вызов без значения
15 Записывает в bForcesEnabled значение bInForcesEnabled
16 Вызывает UpdateExtensionParameters(/** UpdateCloners */ true)
```

<a id="sym-861487"></a>

## UCEEffectorForceEffect::SetAttractionForceStrength

Plugins/VirtualProduction/ClonerEffector/Source/ClonerEffector/Private/Effector/Effects/CEEffectorForceEffect.cpp, строка 19 · function

```
void UCEEffectorForceEffect::SetAttractionForceStrength(float InForceStrength)
```

AST · строки 19–28

```
21 Если (FMath::IsNearlyEqual(AttractionForceStrength, InForceStrength))
23   Завершает вызов без значения
26 Записывает в AttractionForceStrength значение InForceStrength
27 Вызывает UpdateExtensionParameters()
```

<a id="sym-861488"></a>

## UCEEffectorForceEffect::SetAttractionForceFalloff

Plugins/VirtualProduction/ClonerEffector/Source/ClonerEffector/Private/Effector/Effects/CEEffectorForceEffect.cpp, строка 30 · function

```
void UCEEffectorForceEffect::SetAttractionForceFalloff(float InForceFalloff)
```

AST · строки 30–39

```
32 Если (FMath::IsNearlyEqual(AttractionForceFalloff, InForceFalloff))
34   Завершает вызов без значения
37 Записывает в AttractionForceFalloff значение InForceFalloff
38 Вызывает UpdateExtensionParameters()
```

<a id="sym-861489"></a>

## UCEEffectorForceEffect::SetGravityForceEnabled

Plugins/VirtualProduction/ClonerEffector/Source/ClonerEffector/Private/Effector/Effects/CEEffectorForceEffect.cpp, строка 41 · function

```
void UCEEffectorForceEffect::SetGravityForceEnabled(bool bInForceEnabled)
```

AST · строки 41–50

```
43 Если (bGravityForceEnabled == bInForceEnabled)
45   Завершает вызов без значения
48 Записывает в bGravityForceEnabled значение bInForceEnabled
49 Вызывает UpdateExtensionParameters(/** UpdateCloners */ true)
```

<a id="sym-861490"></a>

## UCEEffectorForceEffect::SetGravityForceAcceleration

Plugins/VirtualProduction/ClonerEffector/Source/ClonerEffector/Private/Effector/Effects/CEEffectorForceEffect.cpp, строка 52 · function

```
void UCEEffectorForceEffect::SetGravityForceAcceleration(const FVector & InAcceleration)
```

AST · строки 52–61

```
54 Если (GravityForceAcceleration.Equals(InAcceleration))
56   Завершает вызов без значения
59 Записывает в GravityForceAcceleration значение InAcceleration
60 Вызывает UpdateExtensionParameters()
```

<a id="sym-861491"></a>

## UCEEffectorForceEffect::SetDragForceEnabled

Plugins/VirtualProduction/ClonerEffector/Source/ClonerEffector/Private/Effector/Effects/CEEffectorForceEffect.cpp, строка 63 · function

```
void UCEEffectorForceEffect::SetDragForceEnabled(bool bInEnabled)
```

AST · строки 63–72

```
65 Если (bDragForceEnabled == bInEnabled)
67   Завершает вызов без значения
70 Записывает в bDragForceEnabled значение bInEnabled
71 Вызывает UpdateExtensionParameters(/** UpdateCloners */ true)
```

<a id="sym-861492"></a>

## UCEEffectorForceEffect::SetDragForceLinear

Plugins/VirtualProduction/ClonerEffector/Source/ClonerEffector/Private/Effector/Effects/CEEffectorForceEffect.cpp, строка 74 · function

```
void UCEEffectorForceEffect::SetDragForceLinear(float InStrength)
```

AST · строки 74–83

```
76 Если (FMath::IsNearlyEqual(DragForceLinear, InStrength))
78   Завершает вызов без значения
81 Записывает в DragForceLinear значение InStrength
82 Вызывает UpdateExtensionParameters()
```

<a id="sym-861493"></a>

## UCEEffectorForceEffect::SetDragForceRotational

Plugins/VirtualProduction/ClonerEffector/Source/ClonerEffector/Private/Effector/Effects/CEEffectorForceEffect.cpp, строка 85 · function

```
void UCEEffectorForceEffect::SetDragForceRotational(float InStrength)
```

AST · строки 85–94

```
87 Если (FMath::IsNearlyEqual(DragForceRotational, InStrength))
89   Завершает вызов без значения
92 Записывает в DragForceRotational значение InStrength
93 Вызывает UpdateExtensionParameters()
```

<a id="sym-861494"></a>

## UCEEffectorForceEffect::SetVectorNoiseForceEnabled

Plugins/VirtualProduction/ClonerEffector/Source/ClonerEffector/Private/Effector/Effects/CEEffectorForceEffect.cpp, строка 96 · function

```
void UCEEffectorForceEffect::SetVectorNoiseForceEnabled(bool bInEnabled)
```

AST · строки 96–105

```
98 Если (bVectorNoiseForceEnabled == bInEnabled)
100   Завершает вызов без значения
103 Записывает в bVectorNoiseForceEnabled значение bInEnabled
104 Вызывает UpdateExtensionParameters(/** UpdateCloners */ true)
```

<a id="sym-861495"></a>

## UCEEffectorForceEffect::SetVectorNoiseForceAmount

Plugins/VirtualProduction/ClonerEffector/Source/ClonerEffector/Private/Effector/Effects/CEEffectorForceEffect.cpp, строка 107 · function

```
void UCEEffectorForceEffect::SetVectorNoiseForceAmount(float InAmount)
```

AST · строки 107–116

```
109 Если (FMath::IsNearlyEqual(VectorNoiseForceAmount, InAmount))
111   Завершает вызов без значения
114 Записывает в VectorNoiseForceAmount значение InAmount
115 Вызывает UpdateExtensionParameters()
```

<a id="sym-861496"></a>

## UCEEffectorForceEffect::SetOrientationForceEnabled

Plugins/VirtualProduction/ClonerEffector/Source/ClonerEffector/Private/Effector/Effects/CEEffectorForceEffect.cpp, строка 118 · function

```
void UCEEffectorForceEffect::SetOrientationForceEnabled(bool bInForceEnabled)
```

AST · строки 118–127

```
120 Если (bOrientationForceEnabled == bInForceEnabled)
122   Завершает вызов без значения
125 Записывает в bOrientationForceEnabled значение bInForceEnabled
126 Вызывает UpdateExtensionParameters(/** UpdateCloners */ true)
```

<a id="sym-861497"></a>

## UCEEffectorForceEffect::SetOrientationForceRate

Plugins/VirtualProduction/ClonerEffector/Source/ClonerEffector/Private/Effector/Effects/CEEffectorForceEffect.cpp, строка 129 · function

```
void UCEEffectorForceEffect::SetOrientationForceRate(float InForceOrientationRate)
```

AST · строки 129–138

```
131 Если (FMath::IsNearlyEqual(OrientationForceRate, InForceOrientationRate))
133   Завершает вызов без значения
136 Записывает в OrientationForceRate значение InForceOrientationRate
137 Вызывает UpdateExtensionParameters()
```

<a id="sym-861498"></a>

## UCEEffectorForceEffect::SetOrientationForceMin

Plugins/VirtualProduction/ClonerEffector/Source/ClonerEffector/Private/Effector/Effects/CEEffectorForceEffect.cpp, строка 140 · function

```
void UCEEffectorForceEffect::SetOrientationForceMin(const FVector & InForceOrientationMin)
```

AST · строки 140–149

```
142 Если (OrientationForceMin.Equals(InForceOrientationMin))
144   Завершает вызов без значения
147 Записывает в OrientationForceMin значение InForceOrientationMin
148 Вызывает UpdateExtensionParameters()
```

<a id="sym-861499"></a>

## UCEEffectorForceEffect::SetOrientationForceMax

Plugins/VirtualProduction/ClonerEffector/Source/ClonerEffector/Private/Effector/Effects/CEEffectorForceEffect.cpp, строка 151 · function

```
void UCEEffectorForceEffect::SetOrientationForceMax(const FVector & InForceOrientationMax)
```

AST · строки 151–160

```
153 Если (OrientationForceMax.Equals(InForceOrientationMax))
155   Завершает вызов без значения
158 Записывает в OrientationForceMax значение InForceOrientationMax
159 Вызывает UpdateExtensionParameters()
```

<a id="sym-861500"></a>

## UCEEffectorForceEffect::SetVortexForceEnabled

Plugins/VirtualProduction/ClonerEffector/Source/ClonerEffector/Private/Effector/Effects/CEEffectorForceEffect.cpp, строка 162 · function

```
void UCEEffectorForceEffect::SetVortexForceEnabled(bool bInForceEnabled)
```

AST · строки 162–171

```
164 Если (bVortexForceEnabled == bInForceEnabled)
166   Завершает вызов без значения
169 Записывает в bVortexForceEnabled значение bInForceEnabled
170 Вызывает UpdateExtensionParameters(/** UpdateCloners */ true)
```

<a id="sym-861501"></a>

## UCEEffectorForceEffect::SetVortexForceAmount

Plugins/VirtualProduction/ClonerEffector/Source/ClonerEffector/Private/Effector/Effects/CEEffectorForceEffect.cpp, строка 173 · function

```
void UCEEffectorForceEffect::SetVortexForceAmount(float InForceVortexAmount)
```

AST · строки 173–182

```
175 Если (FMath::IsNearlyEqual(VortexForceAmount, InForceVortexAmount))
177   Завершает вызов без значения
180 Записывает в VortexForceAmount значение InForceVortexAmount
181 Вызывает UpdateExtensionParameters()
```

<a id="sym-861502"></a>

## UCEEffectorForceEffect::SetVortexForceAxis

Plugins/VirtualProduction/ClonerEffector/Source/ClonerEffector/Private/Effector/Effects/CEEffectorForceEffect.cpp, строка 184 · function

```
void UCEEffectorForceEffect::SetVortexForceAxis(const FVector & InForceVortexAxis)
```

AST · строки 184–193

```
186 Если (VortexForceAxis.Equals(InForceVortexAxis))
188   Завершает вызов без значения
191 Записывает в VortexForceAxis значение InForceVortexAxis
192 Вызывает UpdateExtensionParameters()
```

<a id="sym-861503"></a>

## UCEEffectorForceEffect::SetCurlNoiseForceEnabled

Plugins/VirtualProduction/ClonerEffector/Source/ClonerEffector/Private/Effector/Effects/CEEffectorForceEffect.cpp, строка 195 · function

```
void UCEEffectorForceEffect::SetCurlNoiseForceEnabled(bool bInForceEnabled)
```

AST · строки 195–204

```
197 Если (bCurlNoiseForceEnabled == bInForceEnabled)
199   Завершает вызов без значения
202 Записывает в bCurlNoiseForceEnabled значение bInForceEnabled
203 Вызывает UpdateExtensionParameters(/** UpdateCloners */ true)
```

<a id="sym-861504"></a>

## UCEEffectorForceEffect::SetCurlNoiseForceStrength

Plugins/VirtualProduction/ClonerEffector/Source/ClonerEffector/Private/Effector/Effects/CEEffectorForceEffect.cpp, строка 206 · function

```
void UCEEffectorForceEffect::SetCurlNoiseForceStrength(float InForceCurlNoiseStrength)
```

AST · строки 206–215

```
208 Если (FMath::IsNearlyEqual(CurlNoiseForceStrength, InForceCurlNoiseStrength))
210   Завершает вызов без значения
213 Записывает в CurlNoiseForceStrength значение InForceCurlNoiseStrength
214 Вызывает UpdateExtensionParameters()
```

<a id="sym-861505"></a>

## UCEEffectorForceEffect::SetCurlNoiseForceFrequency

Plugins/VirtualProduction/ClonerEffector/Source/ClonerEffector/Private/Effector/Effects/CEEffectorForceEffect.cpp, строка 217 · function

```
void UCEEffectorForceEffect::SetCurlNoiseForceFrequency(float InForceCurlNoiseFrequency)
```

AST · строки 217–226

```
219 Если (FMath::IsNearlyEqual(CurlNoiseForceFrequency, InForceCurlNoiseFrequency))
221   Завершает вызов без значения
224 Записывает в CurlNoiseForceFrequency значение InForceCurlNoiseFrequency
225 Вызывает UpdateExtensionParameters()
```

<a id="sym-861506"></a>

## UCEEffectorForceEffect::SetAttractionForceEnabled

Plugins/VirtualProduction/ClonerEffector/Source/ClonerEffector/Private/Effector/Effects/CEEffectorForceEffect.cpp, строка 228 · function

```
void UCEEffectorForceEffect::SetAttractionForceEnabled(bool bInForceEnabled)
```

AST · строки 228–237

```
230 Если (bAttractionForceEnabled == bInForceEnabled)
232   Завершает вызов без значения
235 Записывает в bAttractionForceEnabled значение bInForceEnabled
236 Вызывает UpdateExtensionParameters(/** UpdateCloners */ true)
```

<a id="sym-861507"></a>

## UCEEffectorForceEffect::UpdateEffectChannelData

Plugins/VirtualProduction/ClonerEffector/Source/ClonerEffector/Private/Effector/Effects/CEEffectorForceEffect.cpp, строка 239 · function

```
void UCEEffectorForceEffect::UpdateEffectChannelData(FCEClonerEffectorChannelData & InChannelData,bool bInEnabled)
```

AST · строки 239–319

```
241 Вызывает Super::UpdateEffectChannelData(InChannelData, bInEnabled)
243 Обновляет bInEnabled операцией &= с bForcesEnabled
245 Если (bInEnabled && bOrientationForceEnabled)
247   Записывает в InChannelData.OrientationForceRate значение OrientationForceRate
248   Записывает в InChannelData.OrientationForceMin значение OrientationForceMin
249   Записывает в InChannelData.OrientationForceMax значение OrientationForceMax
251 Иначе
253   Записывает в InChannelData.OrientationForceRate значение 0.f
254   Записывает в InChannelData.OrientationForceMin значение FVector::ZeroVector
255   Записывает в InChannelData.OrientationForceMax значение FVector::ZeroVector
258 Если (bInEnabled && bVortexForceEnabled)
260   Записывает в InChannelData.VortexForceAmount значение VortexForceAmount
261   Записывает в InChannelData.VortexForceAxis значение VortexForceAxis
263 Иначе
265   Записывает в InChannelData.VortexForceAmount значение 0.f
266   Записывает в InChannelData.VortexForceAxis значение FVector::ZeroVector
269 Если (bInEnabled && bCurlNoiseForceEnabled)
271   Записывает в InChannelData.CurlNoiseForceStrength значение CurlNoiseForceStrength
272   Записывает в InChannelData.CurlNoiseForceFrequency значение CurlNoiseForceFrequency
274 Иначе
276   Записывает в InChannelData.CurlNoiseForceStrength значение 0.f
277   Записывает в InChannelData.CurlNoiseForceFrequency значение 0.f
280 Если (bInEnabled && bAttractionForceEnabled)
282   Записывает в InChannelData.AttractionForceStrength значение AttractionForceStrength
283   Записывает в InChannelData.AttractionForceFalloff значение AttractionForceFalloff
285 Иначе
287   Записывает в InChannelData.AttractionForceStrength значение 0.f
288   Записывает в InChannelData.AttractionForceFalloff значение 0.f
291 Если (bInEnabled && bGravityForceEnabled)
293   Записывает в InChannelData.GravityForceAcceleration значение GravityForceAcceleration
295 Иначе
297   Записывает в InChannelData.GravityForceAcceleration значение FVector::ZeroVector
300 Если (bInEnabled && bDragForceEnabled)
302   Записывает в InChannelData.DragForceLinear значение DragForceLinear
303   Записывает в InChannelData.DragForceRotational значение DragForceRotational
305 Иначе
307   Записывает в InChannelData.DragForceLinear значение 0.f
308   Записывает в InChannelData.DragForceRotational значение 0.f
311 Если (bInEnabled && bVectorNoiseForceEnabled)
313   Записывает в InChannelData.VectorNoiseForceAmount значение VectorNoiseForceAmount
315 Иначе
317   Записывает в InChannelData.VectorNoiseForceAmount значение 0.f
```

<a id="sym-861508"></a>

## UCEEffectorForceEffect::OnForceOptionsChanged

Plugins/VirtualProduction/ClonerEffector/Source/ClonerEffector/Private/Effector/Effects/CEEffectorForceEffect.cpp, строка 321 · function

```
void UCEEffectorForceEffect::OnForceOptionsChanged()
```

Передаёт управление UpdateExtensionParameters с аргументами /** UpdateCloners */ true. Сам вызов записан как отдельная инструкция.

AST · строки 321–324

```
323 Вызывает UpdateExtensionParameters(/** UpdateCloners */ true)
```

<a id="sym-861509"></a>

## UCEEffectorForceEffect::OnExtensionDeactivated

Plugins/VirtualProduction/ClonerEffector/Source/ClonerEffector/Private/Effector/Effects/CEEffectorForceEffect.cpp, строка 326 · function

```
void UCEEffectorForceEffect::OnExtensionDeactivated()
```

AST · строки 326–335

```
328 Вызывает Super::OnExtensionDeactivated()
331 Если (UCEEffectorComponent* EffectorComponent = GetEffectorComponent())
333   Вызывает EffectorComponent->RequestClonerUpdate(/** Immediate */false)
```

<a id="sym-861510"></a>

## UCEEffectorForceEffect::PostEditChangeProperty

Plugins/VirtualProduction/ClonerEffector/Source/ClonerEffector/Private/Effector/Effects/CEEffectorForceEffect.cpp, строка 364 · function

```
void UCEEffectorForceEffect::PostEditChangeProperty(FPropertyChangedEvent & InPropertyChangedEvent)
```

AST · строки 364–369

```
366 Вызывает Super::PostEditChangeProperty(InPropertyChangedEvent)
368 Вызывает PropertyChangeDispatcher.OnPropertyChanged(this, InPropertyChangedEvent)
```

<a id="sym-861511"></a>

## DECLARE_LOG_CATEGORY_EXTERN

Plugins/VirtualProduction/ClonerEffector/Source/ClonerEffector/Private/Effector/Logs/CEEffectorLogs.h, строка 7 · prototype

```
DECLARE_LOG_CATEGORY_EXTERN(LogCEEffector,Log,All)
```

[Одноимённые определения макроса](macros.md#macro-328)

<a id="sym-861512"></a>

## UCEEffectorCancelMode::IsEffectSupported

Plugins/VirtualProduction/ClonerEffector/Source/ClonerEffector/Private/Effector/Modes/CEEffectorCancelMode.cpp, строка 8 · function

```
bool UCEEffectorCancelMode::IsEffectSupported(TSubclassOf<UCEEffectorEffectBase> InEffectClass) const
```

AST · строки 8–11

```
10 Возвращает !(InEffectClass->IsChildOf<UCEEffectorDelayEffect>() || InEffectClass->IsChildOf<UCEEffectorForceEffect>())
```

<a id="sym-861513"></a>

## UCEEffectorCullMode::SetBehavior

Plugins/VirtualProduction/ClonerEffector/Source/ClonerEffector/Private/Effector/Modes/CEEffectorCullMode.cpp, строка 9 · function

```
void UCEEffectorCullMode::SetBehavior(ECEEffectorCullModeBehavior InBehavior)
```

AST · строки 9–18

```
11 Если (Behavior == InBehavior)
13   Завершает вызов без значения
16 Записывает в Behavior значение InBehavior
17 Вызывает OnBehaviorChanged()
```

<a id="sym-861514"></a>

## UCEEffectorCullMode::SetScale

Plugins/VirtualProduction/ClonerEffector/Source/ClonerEffector/Private/Effector/Modes/CEEffectorCullMode.cpp, строка 20 · function

```
void UCEEffectorCullMode::SetScale(const FVector & InScale)
```

AST · строки 20–31

```
22 Объявляет — const FVector NewScale = InScale.ComponentMax(FVector(UE_KINDA_SMALL_NUMBER));
24 Если (NewScale.Equals(Scale))
26   Завершает вызов без значения
29 Записывает в Scale значение NewScale
30 Вызывает UpdateExtensionParameters()
```

<a id="sym-861515"></a>

## UCEEffectorCullMode::OnExtensionParametersChanged

Plugins/VirtualProduction/ClonerEffector/Source/ClonerEffector/Private/Effector/Modes/CEEffectorCullMode.cpp, строка 33 · function

```
void UCEEffectorCullMode::OnExtensionParametersChanged(UCEEffectorComponent * InComponent)
```

AST · строки 33–43

```
35 Вызывает Super::OnExtensionParametersChanged(InComponent)
37 Объявляет — FCEClonerEffectorChannelData& ChannelData = InComponent->GetChannelData();
39 Записывает в ChannelData.LocationDelta значение FVector::ZeroVector
40 Записывает в ChannelData.RotationDelta значение FVector::ZeroVector
41 Записывает в ChannelData.ScaleDelta значение Scale.ComponentMax(FVector(UE_KINDA_SMALL_NUMBER))
42 Записывает в ChannelData.Frequency значение static_cast<float>(Behavior)
```

<a id="sym-861516"></a>

## UCEEffectorCullMode::PostInitProperties

Plugins/VirtualProduction/ClonerEffector/Source/ClonerEffector/Private/Effector/Modes/CEEffectorCullMode.cpp, строка 45 · function

```
void UCEEffectorCullMode::PostInitProperties()
```

AST · строки 45–59

```
47 Вызывает Super::PostInitProperties()
49 Если (HasAnyFlags(RF_ClassDefaultObject))
53   Объявляет — constexpr ENiagaraTypeRegistryFlags MeshFlags = ENiagaraTypeRegistryFlags::AllowAnyVariable | ENiagaraTypeRegistryFlags::AllowParameter;
57   Вызывает FNiagaraTypeRegistry::Register(FNiagaraTypeDefinition(StaticEnum<ECEEffectorCullModeBehavior>()), MeshFlags)
```

<a id="sym-861517"></a>

## UCEEffectorCullMode::OnBehaviorChanged

Plugins/VirtualProduction/ClonerEffector/Source/ClonerEffector/Private/Effector/Modes/CEEffectorCullMode.cpp, строка 61 · function

```
void UCEEffectorCullMode::OnBehaviorChanged()
```

Передаёт управление UpdateExtensionParameters с аргументами /** UpdateCloner */true. Сам вызов записан как отдельная инструкция.

AST · строки 61–64

```
63 Вызывает UpdateExtensionParameters(/** UpdateCloner */true)
```

<a id="sym-861518"></a>

## UCEEffectorCullMode::PostEditChangeProperty

Plugins/VirtualProduction/ClonerEffector/Source/ClonerEffector/Private/Effector/Modes/CEEffectorCullMode.cpp, строка 73 · function

```
void UCEEffectorCullMode::PostEditChangeProperty(FPropertyChangedEvent & InPropertyChangedEvent)
```

AST · строки 73–78

```
75 Вызывает Super::PostEditChangeProperty(InPropertyChangedEvent)
77 Вызывает PropertyChangeDispatcher.OnPropertyChanged(this, InPropertyChangedEvent)
```

<a id="sym-861519"></a>

## UCEEffectorModeBase::GetSupportedEffects

Plugins/VirtualProduction/ClonerEffector/Source/ClonerEffector/Private/Effector/Modes/CEEffectorModeBase.cpp, строка 10 · function

```
TSet<TSubclassOf<UCEEffectorEffectBase>> UCEEffectorModeBase::GetSupportedEffects() const
```

AST · строки 10–46

```
12 Объявляет — TSet<TSubclassOf<UCEEffectorEffectBase>> SupportedEffects;
14 Если (const UCEEffectorSubsystem* EffectorSubsystem = UCEEffectorSubsystem::Get())
16   Объявляет — TSubclassOf<UCEEffectorModeBase> ModeClass(GetClass());
18   Перебор — for (const TSubclassOf<UCEEffectorExtensionBase>& ExtensionClass : EffectorSubsystem->GetExtensionClasses(UCEEffectorEffectBase::StaticClass()))
20     Объявляет — TSubclassOf<UCEEffectorEffectBase> EffectClass(ExtensionClass);
22     Объявляет — const UCEEffectorEffectBase* Effect = EffectClass.GetDefaultObject();
24     Если (!Effect)
26       Переходит к следующей итерации — continue;
30     Если (!IsEffectSupported(EffectClass))
32       Переходит к следующей итерации — continue;
36     Если (!Effect->IsModeSupported(ModeClass))
38       Переходит к следующей итерации — continue;
41     Вызывает SupportedEffects.Add(EffectClass)
45 Возвращает SupportedEffects
```

<a id="sym-861520"></a>

## UCEEffectorModeBase::OnExtensionParametersChanged

Plugins/VirtualProduction/ClonerEffector/Source/ClonerEffector/Private/Effector/Modes/CEEffectorModeBase.cpp, строка 48 · function

```
void UCEEffectorModeBase::OnExtensionParametersChanged(UCEEffectorComponent * InComponent)
```

AST · строки 48–54

```
50 Вызывает Super::OnExtensionParametersChanged(InComponent)
52 Объявляет — FCEClonerEffectorChannelData& ChannelData = InComponent->GetChannelData();
53 Записывает в ChannelData.Mode значение static_cast<ECEClonerEffectorMode>(ModeIdentifier)
```

<a id="sym-861521"></a>

## UCEEffectorOffsetMode::SetOffset

Plugins/VirtualProduction/ClonerEffector/Source/ClonerEffector/Private/Effector/Modes/CEEffectorOffsetMode.cpp, строка 8 · function

```
void UCEEffectorOffsetMode::SetOffset(const FVector & InOffset)
```

AST · строки 8–17

```
10 Если (InOffset.Equals(Offset))
12   Завершает вызов без значения
15 Записывает в Offset значение InOffset
16 Вызывает UpdateExtensionParameters()
```

<a id="sym-861522"></a>

## UCEEffectorOffsetMode::SetRotation

Plugins/VirtualProduction/ClonerEffector/Source/ClonerEffector/Private/Effector/Modes/CEEffectorOffsetMode.cpp, строка 19 · function

```
void UCEEffectorOffsetMode::SetRotation(const FRotator & InRotation)
```

AST · строки 19–40

```
21 Если (InRotation.Equals(Rotation))
23   Завершает вызов без значения
26 Объявляет — constexpr float MinRotation = -180.f;
27 Если (InRotation.Pitch < MinRotation || InRotation.Roll < MinRotation || InRotation.Yaw < MinRotation)
29   Завершает вызов без значения
32 Объявляет — constexpr float MaxRotation = 180.f;
33 Если (InRotation.Pitch > MaxRotation || InRotation.Roll > MaxRotation || InRotation.Yaw > MaxRotation)
35   Завершает вызов без значения
38 Записывает в Rotation значение InRotation
39 Вызывает UpdateExtensionParameters()
```

<a id="sym-861523"></a>

## UCEEffectorOffsetMode::SetScale

Plugins/VirtualProduction/ClonerEffector/Source/ClonerEffector/Private/Effector/Modes/CEEffectorOffsetMode.cpp, строка 42 · function

```
void UCEEffectorOffsetMode::SetScale(const FVector & InScale)
```

AST · строки 42–53

```
44 Объявляет — const FVector NewScale = InScale.ComponentMax(FVector(UE_KINDA_SMALL_NUMBER));
46 Если (NewScale.Equals(Scale))
48   Завершает вызов без значения
51 Записывает в Scale значение NewScale
52 Вызывает UpdateExtensionParameters()
```

<a id="sym-861524"></a>

## UCEEffectorOffsetMode::OnExtensionParametersChanged

Plugins/VirtualProduction/ClonerEffector/Source/ClonerEffector/Private/Effector/Modes/CEEffectorOffsetMode.cpp, строка 55 · function

```
void UCEEffectorOffsetMode::OnExtensionParametersChanged(UCEEffectorComponent * InComponent)
```

AST · строки 55–63

```
57 Вызывает Super::OnExtensionParametersChanged(InComponent)
59 Объявляет — FCEClonerEffectorChannelData& ChannelData = InComponent->GetChannelData();
60 Записывает в ChannelData.LocationDelta значение Offset
61 Записывает в ChannelData.RotationDelta значение FVector(Rotation.Yaw, Rotation.Pitch, Rotation.Roll)
62 Записывает в ChannelData.ScaleDelta значение Scale.ComponentMax(FVector(UE_KINDA_SMALL_NUMBER))
```

<a id="sym-861525"></a>

## UCEEffectorOffsetMode::PostEditChangeProperty

Plugins/VirtualProduction/ClonerEffector/Source/ClonerEffector/Private/Effector/Modes/CEEffectorOffsetMode.cpp, строка 73 · function

```
void UCEEffectorOffsetMode::PostEditChangeProperty(FPropertyChangedEvent & InPropertyChangedEvent)
```

AST · строки 73–78

```
75 Вызывает Super::PostEditChangeProperty(InPropertyChangedEvent)
77 Вызывает PropertyChangeDispatcher.OnPropertyChanged(this, InPropertyChangedEvent)
```

<a id="sym-861526"></a>

## UCEEffectorProceduralMode::SetPattern

Plugins/VirtualProduction/ClonerEffector/Source/ClonerEffector/Private/Effector/Modes/CEEffectorProceduralMode.cpp, строка 9 · function

```
void UCEEffectorProceduralMode::SetPattern(ECEClonerEffectorProceduralPattern InPattern)
```

AST · строки 9–18

```
11 Если (InPattern == Pattern)
13   Завершает вызов без значения
16 Записывает в Pattern значение InPattern
17 Вызывает UpdateExtensionParameters()
```

<a id="sym-861527"></a>

## UCEEffectorProceduralMode::SetLocationStrength

Plugins/VirtualProduction/ClonerEffector/Source/ClonerEffector/Private/Effector/Modes/CEEffectorProceduralMode.cpp, строка 20 · function

```
void UCEEffectorProceduralMode::SetLocationStrength(const FVector & InStrength)
```

AST · строки 20–29

```
22 Если (LocationStrength.Equals(InStrength))
24   Завершает вызов без значения
27 Записывает в LocationStrength значение InStrength
28 Вызывает UpdateExtensionParameters()
```

<a id="sym-861528"></a>

## UCEEffectorProceduralMode::SetRotationStrength

Plugins/VirtualProduction/ClonerEffector/Source/ClonerEffector/Private/Effector/Modes/CEEffectorProceduralMode.cpp, строка 31 · function

```
void UCEEffectorProceduralMode::SetRotationStrength(const FRotator & InStrength)
```

AST · строки 31–40

```
33 Если (RotationStrength.Equals(InStrength))
35   Завершает вызов без значения
38 Записывает в RotationStrength значение InStrength
39 Вызывает UpdateExtensionParameters()
```

<a id="sym-861529"></a>

## UCEEffectorProceduralMode::SetScaleStrength

Plugins/VirtualProduction/ClonerEffector/Source/ClonerEffector/Private/Effector/Modes/CEEffectorProceduralMode.cpp, строка 42 · function

```
void UCEEffectorProceduralMode::SetScaleStrength(const FVector & InStrength)
```

AST · строки 42–51

```
44 Если (ScaleStrength.Equals(InStrength))
46   Завершает вызов без значения
49 Записывает в ScaleStrength значение InStrength
50 Вызывает UpdateExtensionParameters()
```

<a id="sym-861530"></a>

## UCEEffectorProceduralMode::SetPan

Plugins/VirtualProduction/ClonerEffector/Source/ClonerEffector/Private/Effector/Modes/CEEffectorProceduralMode.cpp, строка 53 · function

```
void UCEEffectorProceduralMode::SetPan(const FVector & InPan)
```

AST · строки 53–62

```
55 Если (Pan.Equals(InPan))
57   Завершает вызов без значения
60 Записывает в Pan значение InPan
61 Вызывает UpdateExtensionParameters()
```

<a id="sym-861531"></a>

## UCEEffectorProceduralMode::SetFrequency

Plugins/VirtualProduction/ClonerEffector/Source/ClonerEffector/Private/Effector/Modes/CEEffectorProceduralMode.cpp, строка 64 · function

```
void UCEEffectorProceduralMode::SetFrequency(float InFrequency)
```

AST · строки 64–75

```
66 Записывает в InFrequency значение FMath::Max(InFrequency, 0)
68 Если (FMath::IsNearlyEqual(Frequency, InFrequency))
70   Завершает вызов без значения
73 Записывает в Frequency значение InFrequency
74 Вызывает UpdateExtensionParameters()
```

<a id="sym-861532"></a>

## UCEEffectorProceduralMode::OnExtensionParametersChanged

Plugins/VirtualProduction/ClonerEffector/Source/ClonerEffector/Private/Effector/Modes/CEEffectorProceduralMode.cpp, строка 77 · function

```
void UCEEffectorProceduralMode::OnExtensionParametersChanged(UCEEffectorComponent * InComponent)
```

AST · строки 77–88

```
79 Вызывает Super::OnExtensionParametersChanged(InComponent)
81 Объявляет — FCEClonerEffectorChannelData& ChannelData = InComponent->GetChannelData();
82 Записывает в ChannelData.LocationDelta значение LocationStrength
83 Записывает в ChannelData.RotationDelta значение FVector(RotationStrength.Yaw, RotationStrength.Pitch, RotationStrength.Roll)
84 Записывает в ChannelData.ScaleDelta значение ScaleStrength
85 Записывает в ChannelData.Frequency значение Frequency
86 Записывает в ChannelData.Pan значение Pan
87 Записывает в ChannelData.Pattern значение Pattern
```

<a id="sym-861533"></a>

## UCEEffectorProceduralMode::RedirectExtensionName

Plugins/VirtualProduction/ClonerEffector/Source/ClonerEffector/Private/Effector/Modes/CEEffectorProceduralMode.cpp, строка 90 · function

```
bool UCEEffectorProceduralMode::RedirectExtensionName(FName InOldExtensionName) const
```

AST · строки 90–93

```
92 Возвращает InOldExtensionName.IsEqual(TEXT("Noise")) || Super::RedirectExtensionName(InOldExtensionName)
```

<a id="sym-861534"></a>

## UCEEffectorProceduralMode::PostInitProperties

Plugins/VirtualProduction/ClonerEffector/Source/ClonerEffector/Private/Effector/Modes/CEEffectorProceduralMode.cpp, строка 95 · function

```
void UCEEffectorProceduralMode::PostInitProperties()
```

AST · строки 95–109

```
97 Вызывает Super::PostInitProperties()
99 Если (HasAnyFlags(RF_ClassDefaultObject))
103   Объявляет — constexpr ENiagaraTypeRegistryFlags MeshFlags = ENiagaraTypeRegistryFlags::AllowAnyVariable | ENiagaraTypeRegistryFlags::AllowParameter;
107   Вызывает FNiagaraTypeRegistry::Register(FNiagaraTypeDefinition(StaticEnum<ECEClonerEffectorProceduralPattern>()), MeshFlags)
```

<a id="sym-861535"></a>

## UCEEffectorProceduralMode::PostEditChangeProperty

Plugins/VirtualProduction/ClonerEffector/Source/ClonerEffector/Private/Effector/Modes/CEEffectorProceduralMode.cpp, строка 122 · function

```
void UCEEffectorProceduralMode::PostEditChangeProperty(FPropertyChangedEvent & InPropertyChangedEvent)
```

AST · строки 122–127

```
124 Вызывает Super::PostEditChangeProperty(InPropertyChangedEvent)
126 Вызывает PropertyChangeDispatcher.OnPropertyChanged(this, InPropertyChangedEvent)
```

<a id="sym-861536"></a>

## UCEEffectorPushMode::SetPushDirection

Plugins/VirtualProduction/ClonerEffector/Source/ClonerEffector/Private/Effector/Modes/CEEffectorPushMode.cpp, строка 7 · function

```
void UCEEffectorPushMode::SetPushDirection(ECEClonerEffectorPushDirection InDirection)
```

AST · строки 7–16

```
9 Если (PushDirection == InDirection)
11   Завершает вызов без значения
14 Записывает в PushDirection значение InDirection
15 Вызывает UpdateExtensionParameters()
```

<a id="sym-861537"></a>

## UCEEffectorPushMode::SetPushStrength

Plugins/VirtualProduction/ClonerEffector/Source/ClonerEffector/Private/Effector/Modes/CEEffectorPushMode.cpp, строка 18 · function

```
void UCEEffectorPushMode::SetPushStrength(const FVector & InStrength)
```

AST · строки 18–27

```
20 Если (PushStrength.Equals(InStrength))
22   Завершает вызов без значения
25 Записывает в PushStrength значение InStrength
26 Вызывает UpdateExtensionParameters()
```

<a id="sym-861538"></a>

## UCEEffectorPushMode::OnExtensionParametersChanged

Plugins/VirtualProduction/ClonerEffector/Source/ClonerEffector/Private/Effector/Modes/CEEffectorPushMode.cpp, строка 29 · function

```
void UCEEffectorPushMode::OnExtensionParametersChanged(UCEEffectorComponent * InComponent)
```

AST · строки 29–38

```
31 Вызывает Super::OnExtensionParametersChanged(InComponent)
33 Объявляет — FCEClonerEffectorChannelData& ChannelData = InComponent->GetChannelData();
34 Записывает в ChannelData.LocationDelta значение PushStrength
35 Записывает в ChannelData.RotationDelta значение FVector::ZeroVector
36 Записывает в ChannelData.ScaleDelta значение FVector::OneVector
37 Записывает в ChannelData.Pan значение FVector(0, static_cast<float>(PushDirection), 0)
```

<a id="sym-861539"></a>

## UCEEffectorPushMode::PostEditChangeProperty

Plugins/VirtualProduction/ClonerEffector/Source/ClonerEffector/Private/Effector/Modes/CEEffectorPushMode.cpp, строка 47 · function

```
void UCEEffectorPushMode::PostEditChangeProperty(FPropertyChangedEvent & InPropertyChangedEvent)
```

AST · строки 47–52

```
49 Вызывает Super::PostEditChangeProperty(InPropertyChangedEvent)
51 Вызывает PropertyChangeDispatcher.OnPropertyChanged(this, InPropertyChangedEvent)
```

<a id="sym-861540"></a>

## UCEEffectorStepMode::SetStepPosition

Plugins/VirtualProduction/ClonerEffector/Source/ClonerEffector/Private/Effector/Modes/CEEffectorStepMode.cpp, строка 7 · function

```
void UCEEffectorStepMode::SetStepPosition(const FVector & InPosition)
```

AST · строки 7–16

```
9 Если (StepPosition.Equals(InPosition))
11   Завершает вызов без значения
14 Записывает в StepPosition значение InPosition
15 Вызывает UpdateExtensionParameters()
```

<a id="sym-861541"></a>

## UCEEffectorStepMode::SetStepRotation

Plugins/VirtualProduction/ClonerEffector/Source/ClonerEffector/Private/Effector/Modes/CEEffectorStepMode.cpp, строка 18 · function

```
void UCEEffectorStepMode::SetStepRotation(const FRotator & InRotation)
```

AST · строки 18–27

```
20 Если (StepRotation.Equals(InRotation))
22   Завершает вызов без значения
25 Записывает в StepRotation значение InRotation
26 Вызывает UpdateExtensionParameters()
```

<a id="sym-861542"></a>

## UCEEffectorStepMode::SetStepScale

Plugins/VirtualProduction/ClonerEffector/Source/ClonerEffector/Private/Effector/Modes/CEEffectorStepMode.cpp, строка 29 · function

```
void UCEEffectorStepMode::SetStepScale(const FVector & InScale)
```

AST · строки 29–40

```
31 Объявляет — const FVector NewScale = InScale.ComponentMax(FVector(UE_KINDA_SMALL_NUMBER));
33 Если (NewScale.Equals(StepScale))
35   Завершает вызов без значения
38 Записывает в StepScale значение NewScale
39 Вызывает UpdateExtensionParameters()
```

<a id="sym-861543"></a>

## UCEEffectorStepMode::PostEditChangeProperty

Plugins/VirtualProduction/ClonerEffector/Source/ClonerEffector/Private/Effector/Modes/CEEffectorStepMode.cpp, строка 50 · function

```
void UCEEffectorStepMode::PostEditChangeProperty(FPropertyChangedEvent & InPropertyChangedEvent)
```

AST · строки 50–55

```
52 Вызывает Super::PostEditChangeProperty(InPropertyChangedEvent)
54 Вызывает PropertyChangeDispatcher.OnPropertyChanged(this, InPropertyChangedEvent)
```

<a id="sym-861544"></a>

## UCEEffectorStepMode::OnExtensionParametersChanged

Plugins/VirtualProduction/ClonerEffector/Source/ClonerEffector/Private/Effector/Modes/CEEffectorStepMode.cpp, строка 58 · function

```
void UCEEffectorStepMode::OnExtensionParametersChanged(UCEEffectorComponent * InComponent)
```

AST · строки 58–66

```
60 Вызывает Super::OnExtensionParametersChanged(InComponent)
62 Объявляет — FCEClonerEffectorChannelData& ChannelData = InComponent->GetChannelData();
63 Записывает в ChannelData.LocationDelta значение StepPosition
64 Записывает в ChannelData.RotationDelta значение FVector(StepRotation.Yaw, StepRotation.Pitch, StepRotation.Roll)
65 Записывает в ChannelData.ScaleDelta значение StepScale.ComponentMax(FVector(UE_KINDA_SMALL_NUMBER))
```

<a id="sym-861545"></a>

## UCEEffectorTargetMode::SetTargetActor

Plugins/VirtualProduction/ClonerEffector/Source/ClonerEffector/Private/Effector/Modes/CEEffectorTargetMode.cpp, строка 9 · function

```
void UCEEffectorTargetMode::SetTargetActor(AActor * InTargetActor)
```

AST · строки 9–18

```
11 Если (InTargetActor == TargetActorWeak.Get())
13   Завершает вызов без значения
16 Записывает в TargetActorWeak значение InTargetActor
17 Вызывает OnTargetActorChanged()
```

<a id="sym-861546"></a>

## UCEEffectorTargetMode::SetTargetActorWeak

Plugins/VirtualProduction/ClonerEffector/Source/ClonerEffector/Private/Effector/Modes/CEEffectorTargetMode.cpp, строка 20 · function

```
void UCEEffectorTargetMode::SetTargetActorWeak(const TWeakObjectPtr<AActor> & InTargetActor)
```

AST · строки 20–23

```
22 Вызывает SetTargetActor(InTargetActor.Get())
```

<a id="sym-861547"></a>

## UCEEffectorTargetMode::OnTargetActorChanged

Plugins/VirtualProduction/ClonerEffector/Source/ClonerEffector/Private/Effector/Modes/CEEffectorTargetMode.cpp, строка 25 · function

```
void UCEEffectorTargetMode::OnTargetActorChanged()
```

AST · строки 25–64

```
27 Объявляет — UCEEffectorComponent* EffectorComponent = GetEffectorComponent();
28 Объявляет — AActor* TargetActor = TargetActorWeak.Get();
29 Объявляет — AActor* const InternalTargetActor = InternalTargetActorWeak.Get();
31 Если (TargetActor && TargetActor == InternalTargetActor)
33   Вызывает UpdateExtensionParameters()
34   Завершает вызов без значения
38 Если (InternalTargetActor && InternalTargetActor->GetRootComponent())
40   Вызывает InternalTargetActor->OnDestroyed.RemoveAll(this)
41   Вызывает InternalTargetActor->GetRootComponent()->TransformUpdated.RemoveAll(this)
42   Вызывает InternalTargetActorWeak.Reset()
46 Если (!TargetActor || !TargetActor->GetRootComponent())
48   Записывает в TargetActor значение EffectorComponent->GetOwner()
52 Если (TargetActor)
54   Вызывает TargetActor->GetRootComponent()->TransformUpdated.RemoveAll(this)
55   Вызывает TargetActor->GetRootComponent()->TransformUpdated.AddUObject(this, &UCEEffectorTargetMode::OnTargetActorTransformChanged)
57   Вызывает TargetActor->OnDestroyed.RemoveAll(this)
58   Вызывает TargetActor->OnDestroyed.AddUniqueDynamic(this, &UCEEffectorTargetMode::OnTargetActorDestroyed)
61 Записывает в TargetActorWeak значение TargetActor
62 Записывает в InternalTargetActorWeak значение TargetActor
63 Вызывает UpdateExtensionParameters()
```

<a id="sym-861548"></a>

## UCEEffectorTargetMode::OnTargetActorDestroyed

Plugins/VirtualProduction/ClonerEffector/Source/ClonerEffector/Private/Effector/Modes/CEEffectorTargetMode.cpp, строка 66 · function

```
void UCEEffectorTargetMode::OnTargetActorDestroyed(AActor * InActor)
```

AST · строки 66–75

```
68 Объявляет — const AActor* TargetActor = TargetActorWeak.Get();
70 Если (TargetActor == InActor)
72   Записывает в TargetActorWeak значение GetEffectorComponent()->GetOwner()
73   Вызывает OnTargetActorChanged()
```

<a id="sym-861549"></a>

## UCEEffectorTargetMode::OnTargetActorTransformChanged

Plugins/VirtualProduction/ClonerEffector/Source/ClonerEffector/Private/Effector/Modes/CEEffectorTargetMode.cpp, строка 77 · function

```
void UCEEffectorTargetMode::OnTargetActorTransformChanged(USceneComponent *,EUpdateTransformFlags,ETeleportType)
```

Передаёт управление UpdateExtensionParameters без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 77–80

```
79 Вызывает UpdateExtensionParameters()
```

<a id="sym-861550"></a>

## UCEEffectorTargetMode::OnExtensionParametersChanged

Plugins/VirtualProduction/ClonerEffector/Source/ClonerEffector/Private/Effector/Modes/CEEffectorTargetMode.cpp, строка 82 · function

```
void UCEEffectorTargetMode::OnExtensionParametersChanged(UCEEffectorComponent * InComponent)
```

AST · строки 82–93

```
84 Вызывает Super::OnExtensionParametersChanged(InComponent)
86 Если (const AActor* InternalTargetActor = InternalTargetActorWeak.Get())
88   Объявляет — FCEClonerEffectorChannelData& ChannelData = InComponent->GetChannelData();
89   Записывает в ChannelData.LocationDelta значение InternalTargetActor->GetActorLocation()
90   Записывает в ChannelData.RotationDelta значение FVector::ZeroVector
91   Записывает в ChannelData.ScaleDelta значение FVector::OneVector
```

<a id="sym-861551"></a>

## UCEEffectorTargetMode::OnExtensionDeactivated

Plugins/VirtualProduction/ClonerEffector/Source/ClonerEffector/Private/Effector/Modes/CEEffectorTargetMode.cpp, строка 95 · function

```
void UCEEffectorTargetMode::OnExtensionDeactivated()
```

AST · строки 95–106

```
97 Вызывает Super::OnExtensionDeactivated()
99 Если (AActor* InternalTargetActor = InternalTargetActorWeak.Get())
101   Вызывает InternalTargetActor->OnDestroyed.RemoveAll(this)
102   Вызывает InternalTargetActor->GetRootComponent()->TransformUpdated.RemoveAll(this)
104   Вызывает InternalTargetActorWeak.Reset()
```

<a id="sym-861552"></a>

## UCEEffectorTargetMode::OnExtensionActivated

Plugins/VirtualProduction/ClonerEffector/Source/ClonerEffector/Private/Effector/Modes/CEEffectorTargetMode.cpp, строка 108 · function

```
void UCEEffectorTargetMode::OnExtensionActivated()
```

AST · строки 108–113

```
110 Вызывает Super::OnExtensionActivated()
112 Вызывает OnTargetActorChanged()
```

<a id="sym-861553"></a>

## UCEEffectorTargetMode::PostEditChangeProperty

Plugins/VirtualProduction/ClonerEffector/Source/ClonerEffector/Private/Effector/Modes/CEEffectorTargetMode.cpp, строка 121 · function

```
void UCEEffectorTargetMode::PostEditChangeProperty(FPropertyChangedEvent & InPropertyChangedEvent)
```

AST · строки 121–126

```
123 Вызывает Super::PostEditChangeProperty(InPropertyChangedEvent)
125 Вызывает PropertyChangeDispatcher.OnPropertyChanged(this, InPropertyChangedEvent)
```

<a id="sym-861554"></a>

## UCEEffectorBoundType::SetInvertType

Plugins/VirtualProduction/ClonerEffector/Source/ClonerEffector/Private/Effector/Types/CEEffectorBoundType.cpp, строка 8 · function

```
void UCEEffectorBoundType::SetInvertType(bool bInInvert)
```

AST · строки 8–17

```
10 Если (bInvertType == bInInvert)
12   Завершает вызов без значения
15 Записывает в bInvertType значение bInInvert
16 Вызывает UpdateExtensionParameters()
```

<a id="sym-861555"></a>

## UCEEffectorBoundType::SetEasing

Plugins/VirtualProduction/ClonerEffector/Source/ClonerEffector/Private/Effector/Types/CEEffectorBoundType.cpp, строка 19 · function

```
void UCEEffectorBoundType::SetEasing(ECEClonerEasing InEasing)
```

AST · строки 19–28

```
21 Если (InEasing == Easing)
23   Завершает вызов без значения
26 Записывает в Easing значение InEasing
27 Вызывает UpdateExtensionParameters()
```

<a id="sym-861556"></a>

## UCEEffectorBoundType::OnExtensionParametersChanged

Plugins/VirtualProduction/ClonerEffector/Source/ClonerEffector/Private/Effector/Types/CEEffectorBoundType.cpp, строка 30 · function

```
void UCEEffectorBoundType::OnExtensionParametersChanged(UCEEffectorComponent * InComponent)
```

AST · строки 30–45

```
32 Вызывает Super::OnExtensionParametersChanged(InComponent)
34 Объявляет — FCEClonerEffectorChannelData& ChannelData = InComponent->GetChannelData();
35 Записывает в ChannelData.Easing значение Easing
36 Записывает в ChannelData.Magnitude значение bInvertType ? -InComponent->GetMagnitude() : InComponent->GetMagnitude()
38 Ветка препроцессора — #if WITH_EDITOR
39   Если (const UCEClonerEffectorSettings* ClonerEffectorSettings = GetDefault<UCEClonerEffectorSettings>())
41     Вызывает InComponent->SetVisualizerColor(0, bInvertType ? ClonerEffectorSettings->GetVisualizerOuterColor() : ClonerEffectorSettings->GetVisualizerInnerColor())
42     Вызывает InComponent->SetVisualizerColor(1, bInvertType ? ClonerEffectorSettings->GetVisualizerInnerColor() : ClonerEffectorSettings->GetVisualizerOuterColor())
```

<a id="sym-861557"></a>

## UCEEffectorBoundType::OnExtensionActivated

Plugins/VirtualProduction/ClonerEffector/Source/ClonerEffector/Private/Effector/Types/CEEffectorBoundType.cpp, строка 47 · function

```
void UCEEffectorBoundType::OnExtensionActivated()
```

AST · строки 47–57

```
49 Вызывает Super::OnExtensionActivated()
51 Ветка препроцессора — #if WITH_EDITOR
52   Если (UCEClonerEffectorSettings* ClonerEffectorSettings = GetMutableDefault<UCEClonerEffectorSettings>())
54     Вызывает ClonerEffectorSettings->OnSettingChanged().AddUObject(this, &UCEEffectorBoundType::OnEffectorDeveloperSettingsChanged)
```

<a id="sym-861558"></a>

## UCEEffectorBoundType::OnExtensionDeactivated

Plugins/VirtualProduction/ClonerEffector/Source/ClonerEffector/Private/Effector/Types/CEEffectorBoundType.cpp, строка 59 · function

```
void UCEEffectorBoundType::OnExtensionDeactivated()
```

AST · строки 59–69

```
61 Вызывает Super::OnExtensionDeactivated()
63 Ветка препроцессора — #if WITH_EDITOR
64   Если (UCEClonerEffectorSettings* ClonerEffectorSettings = GetMutableDefault<UCEClonerEffectorSettings>())
66     Вызывает ClonerEffectorSettings->OnSettingChanged().RemoveAll(this)
```

<a id="sym-861559"></a>

## UCEEffectorBoundType::PostEditChangeProperty

Plugins/VirtualProduction/ClonerEffector/Source/ClonerEffector/Private/Effector/Types/CEEffectorBoundType.cpp, строка 78 · function

```
void UCEEffectorBoundType::PostEditChangeProperty(FPropertyChangedEvent & InPropertyChangedEvent)
```

AST · строки 78–83

```
80 Вызывает Super::PostEditChangeProperty(InPropertyChangedEvent)
82 Вызывает PropertyChangeDispatcher.OnPropertyChanged(this, InPropertyChangedEvent)
```

<a id="sym-861560"></a>

## UCEEffectorBoundType::OnEffectorDeveloperSettingsChanged

Plugins/VirtualProduction/ClonerEffector/Source/ClonerEffector/Private/Effector/Types/CEEffectorBoundType.cpp, строка 85 · function

```
void UCEEffectorBoundType::OnEffectorDeveloperSettingsChanged(UObject * InSettings,FPropertyChangedEvent & InEvent)
```

Передаёт управление UpdateExtensionParameters без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 85–88

```
87 Вызывает UpdateExtensionParameters()
```

<a id="sym-861561"></a>

## UCEEffectorBoxType::SetInnerExtent

Plugins/VirtualProduction/ClonerEffector/Source/ClonerEffector/Private/Effector/Types/CEEffectorBoxType.cpp, строка 8 · function

```
void UCEEffectorBoxType::SetInnerExtent(const FVector & InExtent)
```

AST · строки 8–20

```
10 Объявляет — const FVector NewExtent = InExtent.ComponentMax(FVector::ZeroVector);
12 Если (NewExtent.Equals(InnerExtent))
14   Завершает вызов без значения
17 Записывает в InnerExtent значение NewExtent
18 Вызывает MarkVisualizerDirty(InnerVisualizerFlag | OuterVisualizerFlag)
19 Вызывает UpdateExtensionParameters()
```

<a id="sym-861562"></a>

## UCEEffectorBoxType::SetOuterExtent

Plugins/VirtualProduction/ClonerEffector/Source/ClonerEffector/Private/Effector/Types/CEEffectorBoxType.cpp, строка 22 · function

```
void UCEEffectorBoxType::SetOuterExtent(const FVector & InExtent)
```

AST · строки 22–34

```
24 Объявляет — const FVector NewExtent = InExtent.ComponentMax(InnerExtent);
26 Если (NewExtent.Equals(OuterExtent))
28   Завершает вызов без значения
31 Записывает в OuterExtent значение NewExtent
32 Вызывает MarkVisualizerDirty(InnerVisualizerFlag | OuterVisualizerFlag)
33 Вызывает UpdateExtensionParameters()
```

<a id="sym-861563"></a>

## UCEEffectorBoxType::OnExtensionParametersChanged

Plugins/VirtualProduction/ClonerEffector/Source/ClonerEffector/Private/Effector/Types/CEEffectorBoxType.cpp, строка 36 · function

```
void UCEEffectorBoxType::OnExtensionParametersChanged(UCEEffectorComponent * InComponent)
```

AST · строки 36–46

```
38 Вызывает Super::OnExtensionParametersChanged(InComponent)
40 Записывает в InnerExtent значение InnerExtent.ComponentMax(FVector::ZeroVector)
41 Записывает в OuterExtent значение OuterExtent.ComponentMax(InnerExtent)
43 Объявляет — FCEClonerEffectorChannelData& ChannelData = InComponent->GetChannelData();
44 Записывает в ChannelData.InnerExtent значение InnerExtent
45 Записывает в ChannelData.OuterExtent значение OuterExtent
```

<a id="sym-861564"></a>

## UCEEffectorBoxType::OnExtensionVisualizerDirty

Plugins/VirtualProduction/ClonerEffector/Source/ClonerEffector/Private/Effector/Types/CEEffectorBoxType.cpp, строка 48 · function

```
void UCEEffectorBoxType::OnExtensionVisualizerDirty(int32 InDirtyFlags)
```

AST · строки 48–69

```
50 Вызывает Super::OnExtensionVisualizerDirty(InDirtyFlags)
52 Если ((InDirtyFlags & InnerVisualizerFlag) != 0)
54   Вызывает UpdateVisualizer(InnerVisualizerFlag, [this](UDynamicMesh* InMesh) { constexpr FGeometryScriptPrimitiveOptions PrimitiveOptions; UGeometryScriptLibrary_MeshPrimitiveFunctions::AppendBox(InMesh, PrimitiveOptions, FTransform(FVector(0, 0, -InnerExtent.Z)), InnerExtent.X * 2, InnerExtent.Y * 2, InnerExtent.Z * 2); })
61 Если ((InDirtyFlags & OuterVisualizerFlag) != 0)
63   Вызывает UpdateVisualizer(OuterVisualizerFlag, [this](UDynamicMesh* InMesh) { constexpr FGeometryScriptPrimitiveOptions PrimitiveOptions; UGeometryScriptLibrary_MeshPrimitiveFunctions::AppendBox(InMesh, PrimitiveOptions, FTransform(FVector(0, 0, -OuterExtent.Z)), OuterExtent.X * 2, OuterExtent.Y * 2, OuterExtent.Z * 2); })
```

<a id="sym-861565"></a>

## UCEEffectorBoxType::OnExtensionVisualizerDirty::__anon6d06a5900102

Plugins/VirtualProduction/ClonerEffector/Source/ClonerEffector/Private/Effector/Types/CEEffectorBoxType.cpp, строка 55 · function

```
UCEEffectorBoxType::OnExtensionVisualizerDirty::__anon6d06a5900102(UDynamicMesh* InMesh)
```

Лямбда AST · строки 55–58

```
54 Захват лямбды — [this]
56 Объявляет — constexpr FGeometryScriptPrimitiveOptions PrimitiveOptions;
57 Вызывает UGeometryScriptLibrary_MeshPrimitiveFunctions::AppendBox(InMesh, PrimitiveOptions, FTransform(FVector(0, 0, -InnerExtent.Z)), InnerExtent.X * 2, InnerExtent.Y * 2, InnerExtent.Z * 2)
```

<a id="sym-861566"></a>

## UCEEffectorBoxType::OnExtensionVisualizerDirty::__anon6d06a5900202

Plugins/VirtualProduction/ClonerEffector/Source/ClonerEffector/Private/Effector/Types/CEEffectorBoxType.cpp, строка 64 · function

```
UCEEffectorBoxType::OnExtensionVisualizerDirty::__anon6d06a5900202(UDynamicMesh* InMesh)
```

Лямбда AST · строки 64–67

```
63 Захват лямбды — [this]
65 Объявляет — constexpr FGeometryScriptPrimitiveOptions PrimitiveOptions;
66 Вызывает UGeometryScriptLibrary_MeshPrimitiveFunctions::AppendBox(InMesh, PrimitiveOptions, FTransform(FVector(0, 0, -OuterExtent.Z)), OuterExtent.X * 2, OuterExtent.Y * 2, OuterExtent.Z * 2)
```

<a id="sym-861567"></a>

## UCEEffectorBoxType::PostEditChangeProperty

Plugins/VirtualProduction/ClonerEffector/Source/ClonerEffector/Private/Effector/Types/CEEffectorBoxType.cpp, строка 78 · function

```
void UCEEffectorBoxType::PostEditChangeProperty(FPropertyChangedEvent & InPropertyChangedEvent)
```

AST · строки 78–83

```
80 Вызывает Super::PostEditChangeProperty(InPropertyChangedEvent)
82 Вызывает PropertyChangeDispatcher.OnPropertyChanged(this, InPropertyChangedEvent)
```

<a id="sym-861568"></a>

## UCEEffectorBoxType::PreEditChange

Plugins/VirtualProduction/ClonerEffector/Source/ClonerEffector/Private/Effector/Types/CEEffectorBoxType.cpp, строка 91 · function

```
void UCEEffectorBoxType::PreEditChange(FEditPropertyChain & InPropertyChain)
```

AST · строки 91–98

```
93 Вызывает Super::PreEditChange(InPropertyChain)
95 Объявляет — FProperty* PropertyAboutToChange = InPropertyChain.GetActiveMemberNode()->GetValue();
96 Объявляет — FPropertyChangedEvent Event(PropertyAboutToChange, EPropertyChangeType::Unspecified);
97 Вызывает PrePropertyChangeDispatcher.OnPropertyChanged(this, Event)
```

<a id="sym-861569"></a>

## UCEEffectorPlaneType::SetPlaneSpacing

Plugins/VirtualProduction/ClonerEffector/Source/ClonerEffector/Private/Effector/Types/CEEffectorPlaneType.cpp, строка 8 · function

```
void UCEEffectorPlaneType::SetPlaneSpacing(float InSpacing)
```

AST · строки 8–20

```
10 Записывает в InSpacing значение FMath::Max(InSpacing, 0)
12 Если (FMath::IsNearlyEqual(InSpacing, PlaneSpacing))
14   Завершает вызов без значения
17 Записывает в PlaneSpacing значение InSpacing
18 Вызывает MarkVisualizerDirty(InnerVisualizerFlag | OuterVisualizerFlag)
19 Вызывает UpdateExtensionParameters()
```

<a id="sym-861570"></a>

## UCEEffectorPlaneType::OnExtensionParametersChanged

Plugins/VirtualProduction/ClonerEffector/Source/ClonerEffector/Private/Effector/Types/CEEffectorPlaneType.cpp, строка 22 · function

```
void UCEEffectorPlaneType::OnExtensionParametersChanged(UCEEffectorComponent * InComponent)
```

AST · строки 22–29

```
24 Вызывает Super::OnExtensionParametersChanged(InComponent)
26 Объявляет — FCEClonerEffectorChannelData& ChannelData = InComponent->GetChannelData();
27 Записывает в ChannelData.InnerExtent значение FVector::LeftVector
28 Записывает в ChannelData.OuterExtent значение FVector(PlaneSpacing)
```

<a id="sym-861571"></a>

## UCEEffectorPlaneType::OnExtensionVisualizerDirty

Plugins/VirtualProduction/ClonerEffector/Source/ClonerEffector/Private/Effector/Types/CEEffectorPlaneType.cpp, строка 31 · function

```
void UCEEffectorPlaneType::OnExtensionVisualizerDirty(int32 InDirtyFlags)
```

AST · строки 31–54

```
33 Вызывает Super::OnExtensionVisualizerDirty(InDirtyFlags)
35 Если ((InDirtyFlags & InnerVisualizerFlag) != 0)
37   Вызывает UpdateVisualizer(InnerVisualizerFlag, [this](UDynamicMesh* InMesh) { const FVector InnerPlane = FVector::LeftVector * FVector(-PlaneSpacing/2); constexpr FGeometryScriptPrimitiveOptions PrimitiveOptions; UGeometryScriptLibrary_MeshPrimitiveFunctions::AppendRectangleXY(InMesh, PrimitiveOptions, FTransform(FRotator(0, 0, 90), InnerPlane), 250, 250); })
45 Если ((InDirtyFlags & OuterVisualizerFlag) != 0)
47   Вызывает UpdateVisualizer(OuterVisualizerFlag, [this](UDynamicMesh* InMesh) { const FVector OuterPlane = FVector::LeftVector * FVector(PlaneSpacing/2); constexpr FGeometryScriptPrimitiveOptions PrimitiveOptions; UGeometryScriptLibrary_MeshPrimitiveFunctions::AppendRectangleXY(InMesh, PrimitiveOptions, FTransform(FRotator(0, 0, 90), OuterPlane), 500, 500); })
```

<a id="sym-861572"></a>

## UCEEffectorPlaneType::OnExtensionVisualizerDirty::__anona7f21e770102

Plugins/VirtualProduction/ClonerEffector/Source/ClonerEffector/Private/Effector/Types/CEEffectorPlaneType.cpp, строка 38 · function

```
UCEEffectorPlaneType::OnExtensionVisualizerDirty::__anona7f21e770102(UDynamicMesh* InMesh)
```

Лямбда AST · строки 38–42

```
37 Захват лямбды — [this]
39 Объявляет — const FVector InnerPlane = FVector::LeftVector * FVector(-PlaneSpacing/2);
40 Объявляет — constexpr FGeometryScriptPrimitiveOptions PrimitiveOptions;
41 Вызывает UGeometryScriptLibrary_MeshPrimitiveFunctions::AppendRectangleXY(InMesh, PrimitiveOptions, FTransform(FRotator(0, 0, 90), InnerPlane), 250, 250)
```

<a id="sym-861573"></a>

## UCEEffectorPlaneType::OnExtensionVisualizerDirty::__anona7f21e770202

Plugins/VirtualProduction/ClonerEffector/Source/ClonerEffector/Private/Effector/Types/CEEffectorPlaneType.cpp, строка 48 · function

```
UCEEffectorPlaneType::OnExtensionVisualizerDirty::__anona7f21e770202(UDynamicMesh* InMesh)
```

Лямбда AST · строки 48–52

```
47 Захват лямбды — [this]
49 Объявляет — const FVector OuterPlane = FVector::LeftVector * FVector(PlaneSpacing/2);
50 Объявляет — constexpr FGeometryScriptPrimitiveOptions PrimitiveOptions;
51 Вызывает UGeometryScriptLibrary_MeshPrimitiveFunctions::AppendRectangleXY(InMesh, PrimitiveOptions, FTransform(FRotator(0, 0, 90), OuterPlane), 500, 500)
```

<a id="sym-861574"></a>

## UCEEffectorPlaneType::PostEditChangeProperty

Plugins/VirtualProduction/ClonerEffector/Source/ClonerEffector/Private/Effector/Types/CEEffectorPlaneType.cpp, строка 62 · function

```
void UCEEffectorPlaneType::PostEditChangeProperty(FPropertyChangedEvent & InPropertyChangedEvent)
```

AST · строки 62–67

```
64 Вызывает Super::PostEditChangeProperty(InPropertyChangedEvent)
66 Вызывает PropertyChangeDispatcher.OnPropertyChanged(this, InPropertyChangedEvent)
```

<a id="sym-861575"></a>

## UCEEffectorPlaneType::PreEditChange

Plugins/VirtualProduction/ClonerEffector/Source/ClonerEffector/Private/Effector/Types/CEEffectorPlaneType.cpp, строка 74 · function

```
void UCEEffectorPlaneType::PreEditChange(FEditPropertyChain & InPropertyChain)
```

AST · строки 74–81

```
76 Вызывает Super::PreEditChange(InPropertyChain)
78 Объявляет — FProperty* PropertyAboutToChange = InPropertyChain.GetActiveMemberNode()->GetValue();
79 Объявляет — FPropertyChangedEvent Event(PropertyAboutToChange, EPropertyChangeType::Unspecified);
80 Вызывает PrePropertyChangeDispatcher.OnPropertyChanged(this, Event)
```

<a id="sym-861576"></a>

## UCEEffectorRadialType::SetRadialAngle

Plugins/VirtualProduction/ClonerEffector/Source/ClonerEffector/Private/Effector/Types/CEEffectorRadialType.cpp, строка 8 · function

```
void UCEEffectorRadialType::SetRadialAngle(float InAngle)
```

AST · строки 8–20

```
10 Записывает в InAngle значение FMath::Clamp(InAngle, 0, 360)
12 Если (FMath::IsNearlyEqual(InAngle, RadialAngle))
14   Завершает вызов без значения
17 Записывает в RadialAngle значение InAngle
18 Вызывает MarkVisualizerDirty(InnerVisualizerFlag | OuterVisualizerFlag)
19 Вызывает UpdateExtensionParameters()
```

<a id="sym-861577"></a>

## UCEEffectorRadialType::SetRadialMinRadius

Plugins/VirtualProduction/ClonerEffector/Source/ClonerEffector/Private/Effector/Types/CEEffectorRadialType.cpp, строка 22 · function

```
void UCEEffectorRadialType::SetRadialMinRadius(float InRadius)
```

AST · строки 22–34

```
24 Записывает в InRadius значение FMath::Max(0, InRadius)
26 Если (FMath::IsNearlyEqual(InRadius, RadialMinRadius))
28   Завершает вызов без значения
31 Записывает в RadialMinRadius значение InRadius
32 Вызывает MarkVisualizerDirty(InnerVisualizerFlag | OuterVisualizerFlag)
33 Вызывает UpdateExtensionParameters()
```

<a id="sym-861578"></a>

## UCEEffectorRadialType::SetRadialMaxRadius

Plugins/VirtualProduction/ClonerEffector/Source/ClonerEffector/Private/Effector/Types/CEEffectorRadialType.cpp, строка 36 · function

```
void UCEEffectorRadialType::SetRadialMaxRadius(float InRadius)
```

AST · строки 36–48

```
38 Записывает в InRadius значение FMath::Max(0, InRadius)
40 Если (FMath::IsNearlyEqual(InRadius, RadialMaxRadius))
42   Завершает вызов без значения
45 Записывает в RadialMaxRadius значение InRadius
46 Вызывает MarkVisualizerDirty(InnerVisualizerFlag | OuterVisualizerFlag)
47 Вызывает UpdateExtensionParameters()
```

<a id="sym-861579"></a>

## UCEEffectorRadialType::OnExtensionParametersChanged

Plugins/VirtualProduction/ClonerEffector/Source/ClonerEffector/Private/Effector/Types/CEEffectorRadialType.cpp, строка 50 · function

```
void UCEEffectorRadialType::OnExtensionParametersChanged(UCEEffectorComponent * InComponent)
```

AST · строки 50–60

```
52 Вызывает Super::OnExtensionParametersChanged(InComponent)
54 Записывает в RadialMinRadius значение FMath::Max(RadialMinRadius, 0.f)
55 Записывает в RadialMaxRadius значение FMath::Max(RadialMinRadius, RadialMaxRadius)
57 Объявляет — FCEClonerEffectorChannelData& ChannelData = InComponent->GetChannelData();
58 Записывает в ChannelData.InnerExtent значение FVector::RightVector
59 Записывает в ChannelData.OuterExtent значение FVector(RadialAngle, RadialMinRadius, RadialMaxRadius)
```

<a id="sym-861580"></a>

## UCEEffectorRadialType::OnExtensionVisualizerDirty

Plugins/VirtualProduction/ClonerEffector/Source/ClonerEffector/Private/Effector/Types/CEEffectorRadialType.cpp, строка 62 · function

```
void UCEEffectorRadialType::OnExtensionVisualizerDirty(int32 InDirtyFlags)
```

AST · строки 62–83

```
64 Вызывает Super::OnExtensionVisualizerDirty(InDirtyFlags)
66 Если ((InDirtyFlags & InnerVisualizerFlag) != 0)
68   Вызывает UpdateVisualizer(InnerVisualizerFlag, [this](UDynamicMesh* InMesh) { constexpr FGeometryScriptPrimitiveOptions PrimitiveOptions; UGeometryScriptLibrary_MeshPrimitiveFunctions::AppendDisc(InMesh, PrimitiveOptions, FTransform(FRotator(0, 90, 0)), RadialMaxRadius, 16, 0, 0, RadialAngle / 2, RadialMinRadius); })
75 Если ((InDirtyFlags & OuterVisualizerFlag) != 0)
77   Вызывает UpdateVisualizer(OuterVisualizerFlag, [this](UDynamicMesh* InMesh) { constexpr FGeometryScriptPrimitiveOptions PrimitiveOptions; UGeometryScriptLibrary_MeshPrimitiveFunctions::AppendDisc(InMesh, PrimitiveOptions, FTransform(FRotator(0, 90, 0)), RadialMaxRadius, 16, 0, RadialAngle / 2, RadialAngle, RadialMinRadius); })
```

<a id="sym-861581"></a>

## UCEEffectorRadialType::OnExtensionVisualizerDirty::__anon33e2f3740102

Plugins/VirtualProduction/ClonerEffector/Source/ClonerEffector/Private/Effector/Types/CEEffectorRadialType.cpp, строка 69 · function

```
UCEEffectorRadialType::OnExtensionVisualizerDirty::__anon33e2f3740102(UDynamicMesh* InMesh)
```

Лямбда AST · строки 69–72

```
68 Захват лямбды — [this]
70 Объявляет — constexpr FGeometryScriptPrimitiveOptions PrimitiveOptions;
71 Вызывает UGeometryScriptLibrary_MeshPrimitiveFunctions::AppendDisc(InMesh, PrimitiveOptions, FTransform(FRotator(0, 90, 0)), RadialMaxRadius, 16, 0, 0, RadialAngle / 2, RadialMinRadius)
```

<a id="sym-861582"></a>

## UCEEffectorRadialType::OnExtensionVisualizerDirty::__anon33e2f3740202

Plugins/VirtualProduction/ClonerEffector/Source/ClonerEffector/Private/Effector/Types/CEEffectorRadialType.cpp, строка 78 · function

```
UCEEffectorRadialType::OnExtensionVisualizerDirty::__anon33e2f3740202(UDynamicMesh* InMesh)
```

Лямбда AST · строки 78–81

```
77 Захват лямбды — [this]
79 Объявляет — constexpr FGeometryScriptPrimitiveOptions PrimitiveOptions;
80 Вызывает UGeometryScriptLibrary_MeshPrimitiveFunctions::AppendDisc(InMesh, PrimitiveOptions, FTransform(FRotator(0, 90, 0)), RadialMaxRadius, 16, 0, RadialAngle / 2, RadialAngle, RadialMinRadius)
```

<a id="sym-861583"></a>

## UCEEffectorRadialType::PostEditChangeProperty

Plugins/VirtualProduction/ClonerEffector/Source/ClonerEffector/Private/Effector/Types/CEEffectorRadialType.cpp, строка 93 · function

```
void UCEEffectorRadialType::PostEditChangeProperty(FPropertyChangedEvent & InPropertyChangedEvent)
```

AST · строки 93–98

```
95 Вызывает Super::PostEditChangeProperty(InPropertyChangedEvent)
97 Вызывает PropertyChangeDispatcher.OnPropertyChanged(this, InPropertyChangedEvent)
```

<a id="sym-861584"></a>

## UCEEffectorRadialType::PreEditChange

Plugins/VirtualProduction/ClonerEffector/Source/ClonerEffector/Private/Effector/Types/CEEffectorRadialType.cpp, строка 107 · function

```
void UCEEffectorRadialType::PreEditChange(FEditPropertyChain & InPropertyChain)
```

AST · строки 107–114

```
109 Вызывает Super::PreEditChange(InPropertyChain)
111 Объявляет — FProperty* PropertyAboutToChange = InPropertyChain.GetActiveMemberNode()->GetValue();
112 Объявляет — FPropertyChangedEvent Event(PropertyAboutToChange, EPropertyChangeType::Unspecified);
113 Вызывает PrePropertyChangeDispatcher.OnPropertyChanged(this, Event)
```

<a id="sym-861585"></a>

## UCEEffectorSphereType::SetOuterRadius

Plugins/VirtualProduction/ClonerEffector/Source/ClonerEffector/Private/Effector/Types/CEEffectorSphereType.cpp, строка 8 · function

```
void UCEEffectorSphereType::SetOuterRadius(float InRadius)
```

AST · строки 8–20

```
10 Записывает в InRadius значение FMath::Max(InRadius, InnerRadius)
12 Если (FMath::IsNearlyEqual(InRadius, OuterRadius))
14   Завершает вызов без значения
17 Записывает в OuterRadius значение InRadius
18 Вызывает MarkVisualizerDirty(InnerVisualizerFlag | OuterVisualizerFlag)
19 Вызывает UpdateExtensionParameters()
```

<a id="sym-861586"></a>

## UCEEffectorSphereType::SetInnerRadius

Plugins/VirtualProduction/ClonerEffector/Source/ClonerEffector/Private/Effector/Types/CEEffectorSphereType.cpp, строка 22 · function

```
void UCEEffectorSphereType::SetInnerRadius(float InRadius)
```

AST · строки 22–34

```
24 Записывает в InRadius значение FMath::Max(InRadius, 0)
26 Если (FMath::IsNearlyEqual(InRadius, InnerRadius))
28   Завершает вызов без значения
31 Записывает в InnerRadius значение InRadius
32 Вызывает MarkVisualizerDirty(InnerVisualizerFlag | OuterVisualizerFlag)
33 Вызывает UpdateExtensionParameters()
```

<a id="sym-861587"></a>

## UCEEffectorSphereType::OnExtensionParametersChanged

Plugins/VirtualProduction/ClonerEffector/Source/ClonerEffector/Private/Effector/Types/CEEffectorSphereType.cpp, строка 36 · function

```
void UCEEffectorSphereType::OnExtensionParametersChanged(UCEEffectorComponent * InComponent)
```

AST · строки 36–46

```
38 Вызывает Super::OnExtensionParametersChanged(InComponent)
40 Записывает в InnerRadius значение FMath::Max(InnerRadius, 0.f)
41 Записывает в OuterRadius значение FMath::Max(OuterRadius, InnerRadius)
43 Объявляет — FCEClonerEffectorChannelData& ChannelData = InComponent->GetChannelData();
44 Записывает в ChannelData.InnerExtent значение FVector::ZeroVector
45 Записывает в ChannelData.OuterExtent значение FVector(InnerRadius, OuterRadius, 0.f)
```

<a id="sym-861588"></a>

## UCEEffectorSphereType::OnExtensionVisualizerDirty

Plugins/VirtualProduction/ClonerEffector/Source/ClonerEffector/Private/Effector/Types/CEEffectorSphereType.cpp, строка 48 · function

```
void UCEEffectorSphereType::OnExtensionVisualizerDirty(int32 InDirtyFlags)
```

AST · строки 48–71

```
50 Вызывает Super::OnExtensionVisualizerDirty(InDirtyFlags)
52 Объявляет — constexpr FGeometryScriptPrimitiveOptions PrimitiveOptions;
53 Объявляет — constexpr int32 Phi = 20;
54 Объявляет — constexpr int32 Theta = 32;
56 Если ((InDirtyFlags & InnerVisualizerFlag) != 0)
58   Вызывает UpdateVisualizer(InnerVisualizerFlag, [this, &PrimitiveOptions, Phi, Theta](UDynamicMesh* InMesh) { UGeometryScriptLibrary_MeshPrimitiveFunctions::AppendSphereLatLong(InMesh, PrimitiveOptions, FTransform::Identity, InnerRadius, Phi, Theta); })
64 Если ((InDirtyFlags & OuterVisualizerFlag) != 0)
66   Вызывает UpdateVisualizer(OuterVisualizerFlag, [this, &PrimitiveOptions, Phi, Theta](UDynamicMesh* InMesh) { UGeometryScriptLibrary_MeshPrimitiveFunctions::AppendSphereLatLong(InMesh, PrimitiveOptions, FTransform::Identity, OuterRadius, Phi, Theta); })
```

<a id="sym-861589"></a>

## UCEEffectorSphereType::OnExtensionVisualizerDirty::__anond95be84e0102

Plugins/VirtualProduction/ClonerEffector/Source/ClonerEffector/Private/Effector/Types/CEEffectorSphereType.cpp, строка 59 · function

```
UCEEffectorSphereType::OnExtensionVisualizerDirty::__anond95be84e0102(UDynamicMesh* InMesh)
```

Лямбда AST · строки 59–61

```
58 Захват лямбды — [this, &PrimitiveOptions, Phi, Theta]
60 Вызывает UGeometryScriptLibrary_MeshPrimitiveFunctions::AppendSphereLatLong(InMesh, PrimitiveOptions, FTransform::Identity, InnerRadius, Phi, Theta)
```

<a id="sym-861590"></a>

## UCEEffectorSphereType::OnExtensionVisualizerDirty::__anond95be84e0202

Plugins/VirtualProduction/ClonerEffector/Source/ClonerEffector/Private/Effector/Types/CEEffectorSphereType.cpp, строка 67 · function

```
UCEEffectorSphereType::OnExtensionVisualizerDirty::__anond95be84e0202(UDynamicMesh* InMesh)
```

Лямбда AST · строки 67–69

```
66 Захват лямбды — [this, &PrimitiveOptions, Phi, Theta]
68 Вызывает UGeometryScriptLibrary_MeshPrimitiveFunctions::AppendSphereLatLong(InMesh, PrimitiveOptions, FTransform::Identity, OuterRadius, Phi, Theta)
```

<a id="sym-861591"></a>

## UCEEffectorSphereType::PostEditChangeProperty

Plugins/VirtualProduction/ClonerEffector/Source/ClonerEffector/Private/Effector/Types/CEEffectorSphereType.cpp, строка 80 · function

```
void UCEEffectorSphereType::PostEditChangeProperty(FPropertyChangedEvent & InPropertyChangedEvent)
```

AST · строки 80–85

```
82 Вызывает Super::PostEditChangeProperty(InPropertyChangedEvent)
84 Вызывает PropertyChangeDispatcher.OnPropertyChanged(this, InPropertyChangedEvent)
```

<a id="sym-861592"></a>

## UCEEffectorSphereType::PreEditChange

Plugins/VirtualProduction/ClonerEffector/Source/ClonerEffector/Private/Effector/Types/CEEffectorSphereType.cpp, строка 93 · function

```
void UCEEffectorSphereType::PreEditChange(FEditPropertyChain & InPropertyChain)
```

AST · строки 93–100

```
95 Вызывает Super::PreEditChange(InPropertyChain)
97 Объявляет — FProperty* PropertyAboutToChange = InPropertyChain.GetActiveMemberNode()->GetValue();
98 Объявляет — FPropertyChangedEvent Event(PropertyAboutToChange, EPropertyChangeType::Unspecified);
99 Вызывает PrePropertyChangeDispatcher.OnPropertyChanged(this, Event)
```

<a id="sym-861593"></a>

## UCEEffectorTorusType::SetTorusRadius

Plugins/VirtualProduction/ClonerEffector/Source/ClonerEffector/Private/Effector/Types/CEEffectorTorusType.cpp, строка 8 · function

```
void UCEEffectorTorusType::SetTorusRadius(float InRadius)
```

AST · строки 8–20

```
10 Записывает в InRadius значение FMath::Max(0, InRadius)
12 Если (FMath::IsNearlyEqual(InRadius, TorusRadius))
14   Завершает вызов без значения
17 Записывает в TorusRadius значение InRadius
18 Вызывает MarkVisualizerDirty(InnerVisualizerFlag | OuterVisualizerFlag)
19 Вызывает UpdateExtensionParameters()
```

<a id="sym-861594"></a>

## UCEEffectorTorusType::SetTorusInnerRadius

Plugins/VirtualProduction/ClonerEffector/Source/ClonerEffector/Private/Effector/Types/CEEffectorTorusType.cpp, строка 22 · function

```
void UCEEffectorTorusType::SetTorusInnerRadius(float InRadius)
```

AST · строки 22–34

```
24 Записывает в InRadius значение FMath::Max(0, InRadius)
26 Если (FMath::IsNearlyEqual(InRadius, TorusInnerRadius))
28   Завершает вызов без значения
31 Записывает в TorusInnerRadius значение InRadius
32 Вызывает MarkVisualizerDirty(InnerVisualizerFlag | OuterVisualizerFlag)
33 Вызывает UpdateExtensionParameters()
```

<a id="sym-861595"></a>

## UCEEffectorTorusType::SetTorusOuterRadius

Plugins/VirtualProduction/ClonerEffector/Source/ClonerEffector/Private/Effector/Types/CEEffectorTorusType.cpp, строка 36 · function

```
void UCEEffectorTorusType::SetTorusOuterRadius(float InRadius)
```

AST · строки 36–48

```
38 Записывает в InRadius значение FMath::Max(0, InRadius)
40 Если (FMath::IsNearlyEqual(InRadius, TorusOuterRadius))
42   Завершает вызов без значения
45 Записывает в TorusOuterRadius значение InRadius
46 Вызывает MarkVisualizerDirty(InnerVisualizerFlag | OuterVisualizerFlag)
47 Вызывает UpdateExtensionParameters()
```

<a id="sym-861596"></a>

## UCEEffectorTorusType::OnExtensionParametersChanged

Plugins/VirtualProduction/ClonerEffector/Source/ClonerEffector/Private/Effector/Types/CEEffectorTorusType.cpp, строка 50 · function

```
void UCEEffectorTorusType::OnExtensionParametersChanged(UCEEffectorComponent * InComponent)
```

AST · строки 50–61

```
52 Вызывает Super::OnExtensionParametersChanged(InComponent)
54 Записывает в TorusOuterRadius значение FMath::Min(TorusRadius, TorusOuterRadius)
55 Записывает в TorusInnerRadius значение FMath::Min(TorusInnerRadius, TorusOuterRadius)
56 Записывает в TorusOuterRadius значение FMath::Max(TorusInnerRadius, TorusOuterRadius)
58 Объявляет — FCEClonerEffectorChannelData& ChannelData = InComponent->GetChannelData();
59 Записывает в ChannelData.InnerExtent значение FVector::ZAxisVector
60 Записывает в ChannelData.OuterExtent значение FVector(TorusInnerRadius, TorusOuterRadius, TorusRadius)
```

<a id="sym-861597"></a>

## UCEEffectorTorusType::OnExtensionVisualizerDirty

Plugins/VirtualProduction/ClonerEffector/Source/ClonerEffector/Private/Effector/Types/CEEffectorTorusType.cpp, строка 63 · function

```
void UCEEffectorTorusType::OnExtensionVisualizerDirty(int32 InDirtyFlags)
```

AST · строки 63–87

```
65 Вызывает Super::OnExtensionVisualizerDirty(InDirtyFlags)
67 Объявляет — constexpr FGeometryScriptPrimitiveOptions PrimitiveOptions;
68 Объявляет — constexpr FGeometryScriptRevolveOptions RevolveOptions;
69 Объявляет — constexpr int32 MajorSteps = 32;
70 Объявляет — constexpr int32 MinorSteps = 16;
72 Если ((InDirtyFlags & InnerVisualizerFlag) != 0)
74   Вызывает UpdateVisualizer(InnerVisualizerFlag, [this, &PrimitiveOptions, &RevolveOptions, MajorSteps, MinorSteps](UDynamicMesh* InMesh) { UGeometryScriptLibrary_MeshPrimitiveFunctions::AppendTorus(InMesh, PrimitiveOptions, FTransform(FVector(0, 0, -TorusInnerRadius)), RevolveOptions, TorusRadius, TorusInnerRadius, MajorSteps, MinorSteps); })
80 Если ((InDirtyFlags & OuterVisualizerFlag) != 0)
82   Вызывает UpdateVisualizer(OuterVisualizerFlag, [this, &PrimitiveOptions, &RevolveOptions, MajorSteps, MinorSteps](UDynamicMesh* InMesh) { UGeometryScriptLibrary_MeshPrimitiveFunctions::AppendTorus(InMesh, PrimitiveOptions, FTransform(FVector(0, 0, -TorusOuterRadius)), RevolveOptions, TorusRadius, TorusOuterRadius, MajorSteps, MinorSteps); })
```

<a id="sym-861598"></a>

## UCEEffectorTorusType::OnExtensionVisualizerDirty::__anonce888be40102

Plugins/VirtualProduction/ClonerEffector/Source/ClonerEffector/Private/Effector/Types/CEEffectorTorusType.cpp, строка 75 · function

```
UCEEffectorTorusType::OnExtensionVisualizerDirty::__anonce888be40102(UDynamicMesh* InMesh)
```

Лямбда AST · строки 75–77

```
74 Захват лямбды — [this, &PrimitiveOptions, &RevolveOptions, MajorSteps, MinorSteps]
76 Вызывает UGeometryScriptLibrary_MeshPrimitiveFunctions::AppendTorus(InMesh, PrimitiveOptions, FTransform(FVector(0, 0, -TorusInnerRadius)), RevolveOptions, TorusRadius, TorusInnerRadius, MajorSteps, MinorSteps)
```

<a id="sym-861599"></a>

## UCEEffectorTorusType::OnExtensionVisualizerDirty::__anonce888be40202

Plugins/VirtualProduction/ClonerEffector/Source/ClonerEffector/Private/Effector/Types/CEEffectorTorusType.cpp, строка 83 · function

```
UCEEffectorTorusType::OnExtensionVisualizerDirty::__anonce888be40202(UDynamicMesh* InMesh)
```

Лямбда AST · строки 83–85

```
82 Захват лямбды — [this, &PrimitiveOptions, &RevolveOptions, MajorSteps, MinorSteps]
84 Вызывает UGeometryScriptLibrary_MeshPrimitiveFunctions::AppendTorus(InMesh, PrimitiveOptions, FTransform(FVector(0, 0, -TorusOuterRadius)), RevolveOptions, TorusRadius, TorusOuterRadius, MajorSteps, MinorSteps)
```

<a id="sym-861600"></a>

## UCEEffectorTorusType::PostEditChangeProperty

Plugins/VirtualProduction/ClonerEffector/Source/ClonerEffector/Private/Effector/Types/CEEffectorTorusType.cpp, строка 97 · function

```
void UCEEffectorTorusType::PostEditChangeProperty(FPropertyChangedEvent & InPropertyChangedEvent)
```

AST · строки 97–102

```
99 Вызывает Super::PostEditChangeProperty(InPropertyChangedEvent)
101 Вызывает PropertyChangeDispatcher.OnPropertyChanged(this, InPropertyChangedEvent)
```

<a id="sym-861601"></a>

## UCEEffectorTorusType::PreEditChange

Plugins/VirtualProduction/ClonerEffector/Source/ClonerEffector/Private/Effector/Types/CEEffectorTorusType.cpp, строка 111 · function

```
void UCEEffectorTorusType::PreEditChange(FEditPropertyChain & InPropertyChain)
```

AST · строки 111–118

```
113 Вызывает Super::PreEditChange(InPropertyChain)
115 Объявляет — FProperty* PropertyAboutToChange = InPropertyChain.GetActiveMemberNode()->GetValue();
116 Объявляет — FPropertyChangedEvent Event(PropertyAboutToChange, EPropertyChangeType::Unspecified);
117 Вызывает PrePropertyChangeDispatcher.OnPropertyChanged(this, Event)
```

<a id="sym-861602"></a>

## UCEEffectorTypeBase::OnExtensionParametersChanged

Plugins/VirtualProduction/ClonerEffector/Source/ClonerEffector/Private/Effector/Types/CEEffectorTypeBase.cpp, строка 7 · function

```
void UCEEffectorTypeBase::OnExtensionParametersChanged(UCEEffectorComponent * InComponent)
```

AST · строки 7–13

```
9 Вызывает Super::OnExtensionParametersChanged(InComponent)
11 Объявляет — FCEClonerEffectorChannelData& ChannelData = InComponent->GetChannelData();
12 Записывает в ChannelData.Type значение static_cast<ECEClonerEffectorType>(TypeIdentifier)
```

<a id="sym-861603"></a>

## UCEEffectorTypeBase::PostEditUndo

Plugins/VirtualProduction/ClonerEffector/Source/ClonerEffector/Private/Effector/Types/CEEffectorTypeBase.cpp, строка 16 · function

```
void UCEEffectorTypeBase::PostEditUndo()
```

AST · строки 16–23

```
18 Вызывает Super::PostEditUndo()
20 Вызывает UpdateExtensionParameters()
22 Вызывает MarkVisualizerDirty(InnerVisualizerFlag | OuterVisualizerFlag)
```

<a id="sym-861604"></a>

## UCEEffectorTypeBase::OnVisualizerPropertyChanged

Plugins/VirtualProduction/ClonerEffector/Source/ClonerEffector/Private/Effector/Types/CEEffectorTypeBase.cpp, строка 25 · function

```
void UCEEffectorTypeBase::OnVisualizerPropertyChanged()
```

Передаёт управление MarkVisualizerDirty с аргументами InnerVisualizerFlag | OuterVisualizerFlag. Сам вызов записан как отдельная инструкция.

AST · строки 25–28

```
27 Вызывает MarkVisualizerDirty(InnerVisualizerFlag | OuterVisualizerFlag)
```

<a id="sym-861605"></a>

## UCEEffectorTypeBase::OnVisualizerTick

Plugins/VirtualProduction/ClonerEffector/Source/ClonerEffector/Private/Effector/Types/CEEffectorTypeBase.cpp, строка 30 · function

```
bool UCEEffectorTypeBase::OnVisualizerTick(float InDeltaTime)
```

AST · строки 30–36

```
32 Вызывает OnExtensionVisualizerDirty(DirtyVisualizerFlags)
33 Записывает в DirtyVisualizerFlags значение 0
34 Вызывает VisualizerTickHandle.Reset()
35 Возвращает false
```

<a id="sym-861606"></a>

## UCEEffectorTypeBase::MarkVisualizerDirty

Plugins/VirtualProduction/ClonerEffector/Source/ClonerEffector/Private/Effector/Types/CEEffectorTypeBase.cpp, строка 39 · function

```
void UCEEffectorTypeBase::MarkVisualizerDirty(int32 InDirtyFlags)
```

AST · строки 39–53

```
41 Ветка препроцессора — #if WITH_EDITOR
42   Если (InDirtyFlags > 0)
44     Обновляет DirtyVisualizerFlags операцией |= с InDirtyFlags
46     Если (IsExtensionActive() && !VisualizerTickHandle.IsValid())
48       Объявляет — constexpr float Delay = 0.02f;
49       Записывает в VisualizerTickHandle значение FTSTicker::GetCoreTicker().AddTicker(FTickerDelegate::CreateUObject(this, &UCEEffectorTypeBase::OnVisualizerTick), Delay)
```

<a id="sym-861607"></a>

## UCEEffectorTypeBase::VisualizerFlagToIdentifier

Plugins/VirtualProduction/ClonerEffector/Source/ClonerEffector/Private/Effector/Types/CEEffectorTypeBase.cpp, строка 55 · function

```
int32 UCEEffectorTypeBase::VisualizerFlagToIdentifier(int32 InVisualizerFlag)
```

AST · строки 55–63

```
57 Если (InVisualizerFlag <= 0)
59   Возвращает INDEX_NONE
62 Возвращает FMath::FloorLog2(InVisualizerFlag)
```

<a id="sym-861608"></a>

## UCEEffectorTypeBase::UpdateVisualizer

Plugins/VirtualProduction/ClonerEffector/Source/ClonerEffector/Private/Effector/Types/CEEffectorTypeBase.cpp, строка 65 · function

```
void UCEEffectorTypeBase::UpdateVisualizer(int32 InVisualizerFlag,TFunctionRef<void (UDynamicMesh *)> InMeshFunction) const
```

AST · строки 65–73

```
67 Ветка препроцессора — #if WITH_EDITOR
68   Если (UCEEffectorComponent* EffectorComponent = GetEffectorComponent())
70     Вызывает EffectorComponent->UpdateVisualizer(VisualizerFlagToIdentifier(InVisualizerFlag), InMeshFunction)
```

<a id="sym-861609"></a>

## UCEEffectorTypeBase::OnExtensionActivated

Plugins/VirtualProduction/ClonerEffector/Source/ClonerEffector/Private/Effector/Types/CEEffectorTypeBase.cpp, строка 75 · function

```
void UCEEffectorTypeBase::OnExtensionActivated()
```

AST · строки 75–80

```
77 Вызывает Super::OnExtensionActivated()
79 Вызывает MarkVisualizerDirty(InnerVisualizerFlag | OuterVisualizerFlag)
```

<a id="sym-861610"></a>

## UCEEffectorUnboundType::OnExtensionVisualizerDirty

Plugins/VirtualProduction/ClonerEffector/Source/ClonerEffector/Private/Effector/Types/CEEffectorUnboundType.cpp, строка 5 · function

```
void UCEEffectorUnboundType::OnExtensionVisualizerDirty(int32 InDirtyFlags)
```

AST · строки 5–24

```
7 Вызывает Super::OnExtensionVisualizerDirty(InDirtyFlags)
9 Если ((InDirtyFlags & InnerVisualizerFlag) != 0)
11   Вызывает UpdateVisualizer(InnerVisualizerFlag, [this](UDynamicMesh* InMesh) { // add nothing to the mesh })
17 Если ((InDirtyFlags & OuterVisualizerFlag) != 0)
19   Вызывает UpdateVisualizer(OuterVisualizerFlag, [this](UDynamicMesh* InMesh) { // add nothing to the mesh })
```

<a id="sym-861611"></a>

## UCEEffectorUnboundType::OnExtensionVisualizerDirty::__anon8b222b020102

Plugins/VirtualProduction/ClonerEffector/Source/ClonerEffector/Private/Effector/Types/CEEffectorUnboundType.cpp, строка 12 · function

```
UCEEffectorUnboundType::OnExtensionVisualizerDirty::__anon8b222b020102(UDynamicMesh* InMesh)
```

Лямбда AST · строки 12–14

```
11 Захват лямбды — [this]
12 Пустое тело функции.
```

<a id="sym-861612"></a>

## UCEEffectorUnboundType::OnExtensionVisualizerDirty::__anon8b222b020202

Plugins/VirtualProduction/ClonerEffector/Source/ClonerEffector/Private/Effector/Types/CEEffectorUnboundType.cpp, строка 20 · function

```
UCEEffectorUnboundType::OnExtensionVisualizerDirty::__anon8b222b020202(UDynamicMesh* InMesh)
```

Лямбда AST · строки 20–22

```
19 Захват лямбды — [this]
20 Пустое тело функции.
```

<a id="sym-861613"></a>

## UCEClonerEffectorSettings::UCEClonerEffectorSettings

Plugins/VirtualProduction/ClonerEffector/Source/ClonerEffector/Private/Settings/CEClonerEffectorSettings.cpp, строка 15 · function

```
UCEClonerEffectorSettings::UCEClonerEffectorSettings()
```

AST · строки 15–22

```
17 Записывает в CategoryName значение TEXT("Motion Design")
18 Записывает в SectionName значение TEXT("Cloner & Effector")
20 Записывает в DefaultStaticMesh значение TSoftObjectPtr<UStaticMesh>(FSoftObjectPath(DefaultStaticMeshPath))
21 Записывает в DefaultMaterial значение TSoftObjectPtr<UMaterialInterface>(FSoftObjectPath(DefaultMaterialPath))
```

<a id="sym-861614"></a>

## UCEClonerEffectorSettings::GetDefaultStaticMesh

Plugins/VirtualProduction/ClonerEffector/Source/ClonerEffector/Private/Settings/CEClonerEffectorSettings.cpp, строка 24 · function

```
UStaticMesh * UCEClonerEffectorSettings::GetDefaultStaticMesh() const
```

Возвращает результат DefaultStaticMesh.LoadSynchronous без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 24–27

```
26 Возвращает DefaultStaticMesh.LoadSynchronous()
```

<a id="sym-861615"></a>

## UCEClonerEffectorSettings::GetDefaultMaterial

Plugins/VirtualProduction/ClonerEffector/Source/ClonerEffector/Private/Settings/CEClonerEffectorSettings.cpp, строка 29 · function

```
UMaterialInterface * UCEClonerEffectorSettings::GetDefaultMaterial() const
```

Возвращает результат DefaultMaterial.LoadSynchronous без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 29–32

```
31 Возвращает DefaultMaterial.LoadSynchronous()
```

<a id="sym-861616"></a>

## UCEClonerEffectorSettings::PostInitProperties

Plugins/VirtualProduction/ClonerEffector/Source/ClonerEffector/Private/Settings/CEClonerEffectorSettings.cpp, строка 34 · function

```
void UCEClonerEffectorSettings::PostInitProperties()
```

AST · строки 34–49

```
36 Вызывает Super::PostInitProperties()
38 Ветка препроцессора — #if WITH_EDITOR
39   Записывает в CVarTSRShadingRejectionFlickeringPeriod значение IConsoleManager::Get().FindConsoleVariable(TEXT("r.TSR.ShadingRejection.Flickering.Period"))
41   Если (CVarTSRShadingRejectionFlickeringPeriod)
43     Вызывает CVarTSRShadingRejectionFlickeringPeriod->OnChangedDelegate().RemoveAll(this)
44     Вызывает CVarTSRShadingRejectionFlickeringPeriod->OnChangedDelegate().AddUObject(this, &UCEClonerEffectorSettings::OnTSRShadingRejectionFlickeringPeriodChanged)
47   Вызывает OnReduceMotionGhostingChanged()
```

<a id="sym-861617"></a>

## UCEClonerEffectorSettings::OpenEditorSettingsWindow

Plugins/VirtualProduction/ClonerEffector/Source/ClonerEffector/Private/Settings/CEClonerEffectorSettings.cpp, строка 52 · function

```
void UCEClonerEffectorSettings::OpenEditorSettingsWindow() const
```

AST · строки 52–58

```
54 Если (ISettingsModule* SettingsModule = FModuleManager::GetModulePtr<ISettingsModule>(TEXT("Settings")))
56   Вызывает SettingsModule->ShowViewer(GetContainerName(), GetCategoryName(), GetSectionName())
```

<a id="sym-861618"></a>

## UCEClonerEffectorSettings::PostEditChangeProperty

Plugins/VirtualProduction/ClonerEffector/Source/ClonerEffector/Private/Settings/CEClonerEffectorSettings.cpp, строка 60 · function

```
void UCEClonerEffectorSettings::PostEditChangeProperty(FPropertyChangedEvent & InPropertyChangedEvent)
```

AST · строки 60–68

```
62 Если (InPropertyChangedEvent.GetMemberPropertyName() == GET_MEMBER_NAME_CHECKED(UCEClonerEffectorSettings, bReduceMotionGhosting))
64   Вызывает OnReduceMotionGhostingChanged()
67 Вызывает Super::PostEditChangeProperty(InPropertyChangedEvent)
```

<a id="sym-861619"></a>

## UCEClonerEffectorSettings::EnableNoFlicker

Plugins/VirtualProduction/ClonerEffector/Source/ClonerEffector/Private/Settings/CEClonerEffectorSettings.cpp, строка 70 · function

```
void UCEClonerEffectorSettings::EnableNoFlicker()
```

AST · строки 70–79

```
72 Если (IsNoFlickerEnabled())
74   Завершает вызов без значения
77 Записывает в PreviousCVarValue значение CVarTSRShadingRejectionFlickeringPeriod->GetInt()
78 Вызывает CVarTSRShadingRejectionFlickeringPeriod->Set(NoFlicker)
```

<a id="sym-861620"></a>

## UCEClonerEffectorSettings::DisableNoFlicker

Plugins/VirtualProduction/ClonerEffector/Source/ClonerEffector/Private/Settings/CEClonerEffectorSettings.cpp, строка 81 · function

```
void UCEClonerEffectorSettings::DisableNoFlicker()
```

AST · строки 81–96

```
83 Если (!IsNoFlickerEnabled())
85   Завершает вызов без значения
88 Если (PreviousCVarValue.IsSet())
90   Вызывает CVarTSRShadingRejectionFlickeringPeriod->Set(PreviousCVarValue.GetValue())
92 Иначе
94   Вызывает CVarTSRShadingRejectionFlickeringPeriod->Set(*CVarTSRShadingRejectionFlickeringPeriod->GetDefaultValue())
```

<a id="sym-861621"></a>

## UCEClonerEffectorSettings::IsNoFlickerEnabled

Plugins/VirtualProduction/ClonerEffector/Source/ClonerEffector/Private/Settings/CEClonerEffectorSettings.cpp, строка 98 · function

```
bool UCEClonerEffectorSettings::IsNoFlickerEnabled() const
```

AST · строки 98–106

```
100 Если (!CVarTSRShadingRejectionFlickeringPeriod)
102   Возвращает false
105 Возвращает CVarTSRShadingRejectionFlickeringPeriod->GetInt() == NoFlicker
```

<a id="sym-861622"></a>

## UCEClonerEffectorSettings::OnReduceMotionGhostingChanged

Plugins/VirtualProduction/ClonerEffector/Source/ClonerEffector/Private/Settings/CEClonerEffectorSettings.cpp, строка 108 · function

```
void UCEClonerEffectorSettings::OnReduceMotionGhostingChanged()
```

AST · строки 108–118

```
110 Если (bReduceMotionGhosting)
112   Вызывает EnableNoFlicker()
114 Иначе
116   Вызывает DisableNoFlicker()
```

<a id="sym-861623"></a>

## UCEClonerEffectorSettings::OnTSRShadingRejectionFlickeringPeriodChanged

Plugins/VirtualProduction/ClonerEffector/Source/ClonerEffector/Private/Settings/CEClonerEffectorSettings.cpp, строка 120 · function

```
void UCEClonerEffectorSettings::OnTSRShadingRejectionFlickeringPeriodChanged(IConsoleVariable * InCVar)
```

AST · строки 120–126

```
122 Если (InCVar == CVarTSRShadingRejectionFlickeringPeriod)
124   Записывает в bReduceMotionGhosting значение IsNoFlickerEnabled()
```

<a id="sym-861624"></a>

## UCEClonerEffectorSettings::GetVisualizerInnerColor

Plugins/VirtualProduction/ClonerEffector/Source/ClonerEffector/Private/Settings/CEClonerEffectorSettings.h, строка 24 · function

```
FLinearColor UCEClonerEffectorSettings::GetVisualizerInnerColor() const
```

AST · строки 24–27

```
26 Возвращает VisualizerInnerColor
```

<a id="sym-861625"></a>

## UCEClonerEffectorSettings::GetVisualizerOuterColor

Plugins/VirtualProduction/ClonerEffector/Source/ClonerEffector/Private/Settings/CEClonerEffectorSettings.h, строка 29 · function

```
FLinearColor UCEClonerEffectorSettings::GetVisualizerOuterColor() const
```

AST · строки 29–32

```
31 Возвращает VisualizerOuterColor
```

<a id="sym-861626"></a>

## UCEClonerEffectorSettings::GetSpawnDefaultActorAttached

Plugins/VirtualProduction/ClonerEffector/Source/ClonerEffector/Private/Settings/CEClonerEffectorSettings.h, строка 34 · function

```
bool UCEClonerEffectorSettings::GetSpawnDefaultActorAttached() const
```

AST · строки 34–37

```
36 Возвращает bSpawnDefaultActorAttached
```

<a id="sym-861627"></a>

## UCEClonerEffectorSettings::GetDefaultStaticMesh

Plugins/VirtualProduction/ClonerEffector/Source/ClonerEffector/Private/Settings/CEClonerEffectorSettings.h, строка 39 · prototype

```
UStaticMesh * UCEClonerEffectorSettings::GetDefaultStaticMesh() const
```

[Разбор связанной реализации](symbols-0862.md#sym-861614)

<a id="sym-861628"></a>

## UCEClonerEffectorSettings::GetDefaultMaterial

Plugins/VirtualProduction/ClonerEffector/Source/ClonerEffector/Private/Settings/CEClonerEffectorSettings.h, строка 41 · prototype

```
UMaterialInterface * UCEClonerEffectorSettings::GetDefaultMaterial() const
```

[Разбор связанной реализации](symbols-0862.md#sym-861615)

<a id="sym-861629"></a>

## UCEClonerEffectorSettings::GetReduceMotionGhosting

Plugins/VirtualProduction/ClonerEffector/Source/ClonerEffector/Private/Settings/CEClonerEffectorSettings.h, строка 44 · function

```
bool UCEClonerEffectorSettings::GetReduceMotionGhosting() const
```

AST · строки 44–47

```
46 Возвращает bReduceMotionGhosting
```

<a id="sym-861630"></a>

## UCEClonerEffectorSettings::OpenEditorSettingsWindow

Plugins/VirtualProduction/ClonerEffector/Source/ClonerEffector/Private/Settings/CEClonerEffectorSettings.h, строка 49 · prototype

```
void UCEClonerEffectorSettings::OpenEditorSettingsWindow() const
```

[Разбор связанной реализации](symbols-0862.md#sym-861617)

<a id="sym-861631"></a>

## UCEClonerEffectorSettings::UCEClonerEffectorSettings

Plugins/VirtualProduction/ClonerEffector/Source/ClonerEffector/Private/Settings/CEClonerEffectorSettings.h, строка 53 · prototype

```
UCEClonerEffectorSettings::UCEClonerEffectorSettings()
```

[Разбор связанной реализации](symbols-0862.md#sym-861613)

<a id="sym-861632"></a>

## UCEClonerEffectorSettings::PostInitProperties

Plugins/VirtualProduction/ClonerEffector/Source/ClonerEffector/Private/Settings/CEClonerEffectorSettings.h, строка 56 · prototype

```
void UCEClonerEffectorSettings::PostInitProperties()
```

[Разбор связанной реализации](symbols-0862.md#sym-861616)

Комментарий исходника

```
~ Begin UObject
```

<a id="sym-861633"></a>

## UCEClonerEffectorSettings::PostEditChangeProperty

Plugins/VirtualProduction/ClonerEffector/Source/ClonerEffector/Private/Settings/CEClonerEffectorSettings.h, строка 58 · prototype

```
void UCEClonerEffectorSettings::PostEditChangeProperty(FPropertyChangedEvent & InPropertyChangedEvent)
```

[Разбор связанной реализации](symbols-0862.md#sym-861618)

<a id="sym-861634"></a>

## UCEClonerEffectorSettings::EnableNoFlicker

Plugins/VirtualProduction/ClonerEffector/Source/ClonerEffector/Private/Settings/CEClonerEffectorSettings.h, строка 90 · prototype

```
void UCEClonerEffectorSettings::EnableNoFlicker()
```

[Разбор связанной реализации](symbols-0862.md#sym-861619)

<a id="sym-861635"></a>

## UCEClonerEffectorSettings::DisableNoFlicker

Plugins/VirtualProduction/ClonerEffector/Source/ClonerEffector/Private/Settings/CEClonerEffectorSettings.h, строка 91 · prototype

```
void UCEClonerEffectorSettings::DisableNoFlicker()
```

[Разбор связанной реализации](symbols-0862.md#sym-861620)

<a id="sym-861636"></a>

## UCEClonerEffectorSettings::IsNoFlickerEnabled

Plugins/VirtualProduction/ClonerEffector/Source/ClonerEffector/Private/Settings/CEClonerEffectorSettings.h, строка 92 · prototype

```
bool UCEClonerEffectorSettings::IsNoFlickerEnabled() const
```

[Разбор связанной реализации](symbols-0862.md#sym-861621)

<a id="sym-861637"></a>

## UCEClonerEffectorSettings::OnReduceMotionGhostingChanged

Plugins/VirtualProduction/ClonerEffector/Source/ClonerEffector/Private/Settings/CEClonerEffectorSettings.h, строка 94 · prototype

```
void UCEClonerEffectorSettings::OnReduceMotionGhostingChanged()
```

[Разбор связанной реализации](symbols-0862.md#sym-861622)

<a id="sym-861638"></a>

## UCEClonerEffectorSettings::OnTSRShadingRejectionFlickeringPeriodChanged

Plugins/VirtualProduction/ClonerEffector/Source/ClonerEffector/Private/Settings/CEClonerEffectorSettings.h, строка 95 · prototype

```
void UCEClonerEffectorSettings::OnTSRShadingRejectionFlickeringPeriodChanged(IConsoleVariable * InCVar)
```

[Разбор связанной реализации](symbols-0862.md#sym-861623)

<a id="sym-861639"></a>

## UCEClonerSubsystem::Get

Plugins/VirtualProduction/ClonerEffector/Source/ClonerEffector/Private/Subsystems/CEClonerSubsystem.cpp, строка 43 · function

```
UCEClonerSubsystem * UCEClonerSubsystem::Get()
```

AST · строки 43–51

```
45 Если (GEngine)
47   Возвращает GEngine->GetEngineSubsystem<UCEClonerSubsystem>()
50 Возвращает nullptr
```

<a id="sym-861640"></a>

## UCEClonerSubsystem::Initialize

Plugins/VirtualProduction/ClonerEffector/Source/ClonerEffector/Private/Subsystems/CEClonerSubsystem.cpp, строка 53 · function

```
void UCEClonerSubsystem::Initialize(FSubsystemCollectionBase & Collection)
```

AST · строки 53–89

```
55 Вызывает Super::Initialize(Collection)
58 Вызывает RegisterLayoutClass(UCEClonerGridLayout::StaticClass())
59 Вызывает RegisterLayoutClass(UCEClonerLineLayout::StaticClass())
60 Вызывает RegisterLayoutClass(UCEClonerCircleLayout::StaticClass())
61 Вызывает RegisterLayoutClass(UCEClonerCylinderLayout::StaticClass())
62 Вызывает RegisterLayoutClass(UCEClonerSphereUniformLayout::StaticClass())
63 Вызывает RegisterLayoutClass(UCEClonerHoneycombLayout::StaticClass())
64 Вызывает RegisterLayoutClass(UCEClonerMeshLayout::StaticClass())
65 Вызывает RegisterLayoutClass(UCEClonerSplineLayout::StaticClass())
66 Вызывает RegisterLayoutClass(UCEClonerSphereRandomLayout::StaticClass())
69 Вызывает ScanForRegistrableClasses()
73 Объявляет — TFunction<TSharedRef<ICEClonerAttachmentTreeBehavior>()> GroupImplCreator = []() { return MakeShared<FCEClonerAttachmentGroupBehavior>(); };
77 Вызывает RegisterAttachmentTreeBehavior(TEXT("Group"), GroupImplCreator)
79 Объявляет — TFunction<TSharedRef<ICEClonerAttachmentTreeBehavior>()> FlatImplCreator = []() { return MakeShared<FCEClonerAttachmentFlatBehavior>(); };
83 Вызывает RegisterAttachmentTreeBehavior(TEXT("Flat"), FlatImplCreator)
86 Вызывает OnSubsystemInitializedDelegate.Broadcast()
88 Вызывает FWorldDelegates::OnWorldCleanup.AddUObject(this, &UCEClonerSubsystem::OnWorldCleanup)
```

<a id="sym-861641"></a>

## UCEClonerSubsystem::Initialize::__anon6d7d38790102

Plugins/VirtualProduction/ClonerEffector/Source/ClonerEffector/Private/Subsystems/CEClonerSubsystem.cpp, строка 74 · function

```
UCEClonerSubsystem::Initialize::__anon6d7d38790102()
```

Лямбда AST · строки 74–76

```
73 Захват лямбды — []
75 Возвращает MakeShared<FCEClonerAttachmentGroupBehavior>()
```

<a id="sym-861642"></a>

## UCEClonerSubsystem::Initialize::__anon6d7d38790202

Plugins/VirtualProduction/ClonerEffector/Source/ClonerEffector/Private/Subsystems/CEClonerSubsystem.cpp, строка 80 · function

```
UCEClonerSubsystem::Initialize::__anon6d7d38790202()
```

Лямбда AST · строки 80–82

```
79 Захват лямбды — []
81 Возвращает MakeShared<FCEClonerAttachmentFlatBehavior>()
```

<a id="sym-861643"></a>

## UCEClonerSubsystem::Deinitialize

Plugins/VirtualProduction/ClonerEffector/Source/ClonerEffector/Private/Subsystems/CEClonerSubsystem.cpp, строка 91 · function

```
void UCEClonerSubsystem::Deinitialize()
```

AST · строки 91–96

```
93 Вызывает Super::Deinitialize()
95 Вызывает FWorldDelegates::OnWorldCleanup.RemoveAll(this)
```

<a id="sym-861644"></a>

## UCEClonerSubsystem::RegisterLayoutClass

Plugins/VirtualProduction/ClonerEffector/Source/ClonerEffector/Private/Subsystems/CEClonerSubsystem.cpp, строка 98 · function

```
bool UCEClonerSubsystem::RegisterLayoutClass(UClass * InClonerLayoutClass)
```

AST · строки 98–139

```
100 Если (!IsValid(InClonerLayoutClass))
102   Возвращает false
105 Если (!InClonerLayoutClass->IsChildOf(UCEClonerLayoutBase::StaticClass()) || InClonerLayoutClass->HasAnyClassFlags(CLASS_Abstract | CLASS_Deprecated | CLASS_NewerVersionExists))
108   Возвращает false
111 Если (IsLayoutClassRegistered(InClonerLayoutClass))
113   Возвращает false
116 Объявляет — const UCEClonerLayoutBase* CDO = InClonerLayoutClass->GetDefaultObject<UCEClonerLayoutBase>();
118 Если (!CDO)
120   Возвращает false
124 Если (!CDO->IsLayoutValid())
126   Возвращает false
130 Объявляет — const FName LayoutName = CDO->GetLayoutName();
131 Если (LayoutName.IsNone() || LayoutClasses.Contains(LayoutName))
133   Возвращает false
136 Вызывает LayoutClasses.Add(LayoutName, CDO->GetClass())
138 Возвращает true
```

<a id="sym-861645"></a>

## UCEClonerSubsystem::UnregisterLayoutClass

Plugins/VirtualProduction/ClonerEffector/Source/ClonerEffector/Private/Subsystems/CEClonerSubsystem.cpp, строка 141 · function

```
bool UCEClonerSubsystem::UnregisterLayoutClass(UClass * InClonerLayoutClass)
```

AST · строки 141–156

```
143 Если (!IsValid(InClonerLayoutClass))
145   Возвращает false
148 Объявляет — TSubclassOf<UCEClonerLayoutBase> LayoutClass(InClonerLayoutClass);
149 Если (const FName* LayoutName = LayoutClasses.FindKey(LayoutClass))
151   Вызывает LayoutClasses.Remove(*LayoutName)
152   Возвращает true
155 Возвращает false
```

<a id="sym-861646"></a>

## UCEClonerSubsystem::IsLayoutClassRegistered

Plugins/VirtualProduction/ClonerEffector/Source/ClonerEffector/Private/Subsystems/CEClonerSubsystem.cpp, строка 158 · function

```
bool UCEClonerSubsystem::IsLayoutClassRegistered(UClass * InClonerLayoutClass)
```

AST · строки 158–172

```
160 Если (!IsValid(InClonerLayoutClass))
162   Возвращает false
165 Объявляет — TSubclassOf<UCEClonerLayoutBase> LayoutClass(InClonerLayoutClass);
166 Если (const FName* LayoutName = LayoutClasses.FindKey(LayoutClass))
168   Возвращает true
171 Возвращает false
```

<a id="sym-861647"></a>

## UCEClonerSubsystem::RegisterExtensionClass

Plugins/VirtualProduction/ClonerEffector/Source/ClonerEffector/Private/Subsystems/CEClonerSubsystem.cpp, строка 174 · function

```
bool UCEClonerSubsystem::RegisterExtensionClass(UClass * InClass)
```

AST · строки 174–208

```
176 Если (!IsValid(InClass))
178   Возвращает false
181 Если (!InClass->IsChildOf(UCEClonerExtensionBase::StaticClass()) || InClass->HasAnyClassFlags(CLASS_Abstract | CLASS_Deprecated | CLASS_NewerVersionExists))
184   Возвращает false
187 Если (IsExtensionClassRegistered(InClass))
189   Возвращает false
192 Объявляет — const UCEClonerExtensionBase* CDO = InClass->GetDefaultObject<UCEClonerExtensionBase>();
194 Если (!CDO)
196   Возвращает false
199 Объявляет — const FName ExtensionName = CDO->GetExtensionName();
200 Если (ExtensionName.IsNone() || ExtensionClasses.Contains(ExtensionName))
202   Возвращает false
205 Вызывает ExtensionClasses.Add(ExtensionName, CDO->GetClass())
207 Возвращает true
```

<a id="sym-861648"></a>

## UCEClonerSubsystem::UnregisterExtensionClass

Plugins/VirtualProduction/ClonerEffector/Source/ClonerEffector/Private/Subsystems/CEClonerSubsystem.cpp, строка 210 · function

```
bool UCEClonerSubsystem::UnregisterExtensionClass(UClass * InClass)
```

AST · строки 210–225

```
212 Если (!IsValid(InClass))
214   Возвращает false
217 Объявляет — TSubclassOf<UCEClonerExtensionBase> ExtensionClass(InClass);
218 Если (const FName* ExtensionName = ExtensionClasses.FindKey(ExtensionClass))
220   Вызывает ExtensionClasses.Remove(*ExtensionName)
221   Возвращает true
224 Возвращает false
```

<a id="sym-861649"></a>

## UCEClonerSubsystem::IsExtensionClassRegistered

Plugins/VirtualProduction/ClonerEffector/Source/ClonerEffector/Private/Subsystems/CEClonerSubsystem.cpp, строка 227 · function

```
bool UCEClonerSubsystem::IsExtensionClassRegistered(UClass * InClass) const
```

AST · строки 227–236

```
229 Если (!IsValid(InClass))
231   Возвращает false
234 Объявляет — TSubclassOf<UCEClonerExtensionBase> ExtensionClass(InClass);
235 Возвращает !!ExtensionClasses.FindKey(ExtensionClass)
```

<a id="sym-861650"></a>

## UCEClonerSubsystem::GetExtensionNames

Plugins/VirtualProduction/ClonerEffector/Source/ClonerEffector/Private/Subsystems/CEClonerSubsystem.cpp, строка 238 · function

```
TSet<FName> UCEClonerSubsystem::GetExtensionNames() const
```

AST · строки 238–243

```
240 Объявляет — TArray<FName> ExtensionNames;
241 Вызывает ExtensionClasses.GenerateKeyArray(ExtensionNames)
242 Возвращает TSet<FName>(ExtensionNames)
```

<a id="sym-861651"></a>

## UCEClonerSubsystem::GetExtensionClasses

Plugins/VirtualProduction/ClonerEffector/Source/ClonerEffector/Private/Subsystems/CEClonerSubsystem.cpp, строка 245 · function

```
TSet<TSubclassOf<UCEClonerExtensionBase>> UCEClonerSubsystem::GetExtensionClasses() const
```

AST · строки 245–250

```
247 Объявляет — TArray<TSubclassOf<UCEClonerExtensionBase>> Extensions;
248 Вызывает ExtensionClasses.GenerateValueArray(Extensions)
249 Возвращает TSet<TSubclassOf<UCEClonerExtensionBase>>(Extensions)
```

<a id="sym-861652"></a>

## UCEClonerSubsystem::FindExtensionName

Plugins/VirtualProduction/ClonerEffector/Source/ClonerEffector/Private/Subsystems/CEClonerSubsystem.cpp, строка 252 · function

```
FName UCEClonerSubsystem::FindExtensionName(TSubclassOf<UCEClonerExtensionBase> InClass) const
```

AST · строки 252–260

```
254 Если (const FName* Key = ExtensionClasses.FindKey(InClass))
256   Возвращает *Key
259 Возвращает NAME_None
```

<a id="sym-861653"></a>

## UCEClonerSubsystem::CreateNewExtension

Plugins/VirtualProduction/ClonerEffector/Source/ClonerEffector/Private/Subsystems/CEClonerSubsystem.cpp, строка 262 · function

```
UCEClonerExtensionBase * UCEClonerSubsystem::CreateNewExtension(FName InExtensionName,UCEClonerComponent * InCloner)
```

AST · строки 262–277

```
264 Если (!IsValid(InCloner))
266   Возвращает nullptr
269 Объявляет — TSubclassOf<UCEClonerExtensionBase> const* ExtensionClass = ExtensionClasses.Find(InExtensionName);
271 Если (!ExtensionClass)
273   Возвращает nullptr
276 Возвращает NewObject<UCEClonerExtensionBase>(InCloner, ExtensionClass->Get(), NAME_None, RF_Transactional)
```

<a id="sym-861654"></a>

## UCEClonerSubsystem::SetClonersEnabled

Plugins/VirtualProduction/ClonerEffector/Source/ClonerEffector/Private/Subsystems/CEClonerSubsystem.cpp, строка 279 · function

```
void UCEClonerSubsystem::SetClonersEnabled(const TSet<UCEClonerComponent * > & InCloners,bool bInEnable,bool bInShouldTransact)
```

AST · строки 279–307

```
281 Если (InCloners.IsEmpty())
283   Завершает вызов без значения
286 Ветка препроцессора — #if WITH_EDITOR
287   Объявляет — const FText TransactionText = bInEnable ? LOCTEXT("SetClonersEnabled", "Cloners enabled") : LOCTEXT("SetClonersDisabled", "Cloners disabled");
291   Объявляет — FScopedTransaction Transaction(TransactionText, bInShouldTransact);
294 Перебор — for (UCEClonerComponent* Cloner : InCloners)
296   Если (!IsValid(Cloner))
298     Переходит к следующей итерации — continue;
301   Ветка препроцессора — #if WITH_EDITOR
302     Вызывает Cloner->Modify()
305   Вызывает Cloner->SetEnabled(bInEnable)
```

<a id="sym-861655"></a>

## UCEClonerSubsystem::SetLevelClonersEnabled

Plugins/VirtualProduction/ClonerEffector/Source/ClonerEffector/Private/Subsystems/CEClonerSubsystem.cpp, строка 309 · function

```
void UCEClonerSubsystem::SetLevelClonersEnabled(const UWorld * InWorld,bool bInEnable,bool bInShouldTransact)
```

AST · строки 309–325

```
311 Если (!IsValid(InWorld))
313   Завершает вызов без значения
316 Ветка препроцессора — #if WITH_EDITOR
317   Объявляет — const FText TransactionText = bInEnable ? LOCTEXT("SetLevelClonersEnabled", "Level cloners enabled") : LOCTEXT("SetLevelClonersDisabled", "Level cloners disabled");
321   Объявляет — FScopedTransaction Transaction(TransactionText, bInShouldTransact);
324 Вызывает OnClonerSetEnabledDelegate.Broadcast(InWorld, bInEnable, bInShouldTransact)
```

<a id="sym-861656"></a>

## UCEClonerSubsystem::ConvertCloners

Plugins/VirtualProduction/ClonerEffector/Source/ClonerEffector/Private/Subsystems/CEClonerSubsystem.cpp, строка 328 · function

```
void UCEClonerSubsystem::ConvertCloners(const TSet<UCEClonerComponent * > & InCloners,ECEClonerMeshConversion InMeshConversion)
```

AST · строки 328–369

```
330 Если (InCloners.IsEmpty())
332   Завершает вызов без значения
335 Объявляет — using namespace UE::ClonerEffector::Conversion;
337 Перебор — for (UCEClonerComponent* ClonerComponent : InCloners)
339   Если (!IsValid(ClonerComponent) || !ClonerComponent->GetEnabled())
341     Переходит к следующей итерации — continue;
344   Выбор ветви — switch(InMeshConversion)
346     Ветка ECEClonerMeshConversion::StaticMesh
347       Вызывает ClonerComponent->ConvertToStaticMesh()
348       Выходит из ближайшего цикла или switch — break;
350     Ветка ECEClonerMeshConversion::StaticMeshes
351       Вызывает ClonerComponent->ConvertToStaticMeshes()
352       Выходит из ближайшего цикла или switch — break;
354     Ветка ECEClonerMeshConversion::DynamicMesh
355       Вызывает ClonerComponent->ConvertToDynamicMesh()
356       Выходит из ближайшего цикла или switch — break;
358     Ветка ECEClonerMeshConversion::DynamicMeshes
359       Вызывает ClonerComponent->ConvertToDynamicMeshes()
360       Выходит из ближайшего цикла или switch — break;
362     Ветка ECEClonerMeshConversion::InstancedStaticMesh
363       Вызывает ClonerComponent->ConvertToInstancedStaticMeshes()
364       Выходит из ближайшего цикла или switch — break;
366     Ветка default
366       Операция — ;
```

<a id="sym-861657"></a>

## UCEClonerSubsystem::CreateLinkedEffectors

Plugins/VirtualProduction/ClonerEffector/Source/ClonerEffector/Private/Subsystems/CEClonerSubsystem.cpp, строка 372 · function

```
TArray<UCEEffectorComponent * > UCEClonerSubsystem::CreateLinkedEffectors(const TArray<UCEClonerComponent * > & InCloners,ECEClonerActionFlags InFlags,TFunctionRef<void (UCEEffectorComponent *)> InGenerator)
```

AST · строки 372–453

```
374 Объявляет — TArray<UCEEffectorComponent*> LinkedEffectors;
376 Если (InCloners.IsEmpty())
378   Возвращает LinkedEffectors
381 Вызывает LinkedEffectors.Reserve(InCloners.Num())
383 Ветка препроцессора — #if WITH_EDITOR
384   Объявляет — const bool bSelect = EnumHasAnyFlags(InFlags, ECEClonerActionFlags::ShouldSelect);
385   Объявляет — const bool bShouldTransact = EnumHasAnyFlags(InFlags, ECEClonerActionFlags::ShouldTransact);
387   Если (bSelect && GEditor)
389     Вызывает GEditor->SelectNone(/** Notify */false, /** DeselectBSP */true)
392   Объявляет — const FText TransactionText = FText::Format(LOCTEXT("CreateLinkedEffectors", "Create {0} linked effector(s)"), FText::AsNumber(InCloners.Num()));
393   Объявляет — FScopedTransaction Transaction(TransactionText, bShouldTransact && !GIsTransacting);
396 Перебор — for (const UCEClonerComponent* ClonerComponent : InCloners)
398   Если (!IsValid(ClonerComponent))
400     Переходит к следующей итерации — continue;
403   Объявляет — UWorld* ClonerWorld = ClonerComponent->GetWorld();
404   Если (!IsValid(ClonerWorld))
406     Переходит к следующей итерации — continue;
409   Объявляет — FActorSpawnParameters SpawnParameters;
410   Записывает в SpawnParameters.OverrideLevel значение ClonerComponent->GetComponentLevel()
411   Ветка препроцессора — #if WITH_EDITOR
412     Записывает в SpawnParameters.InitialActorLabel значение ACEEffectorActor::DefaultLabel
413     Записывает в SpawnParameters.ObjectFlags значение RF_Transactional
414     Записывает в SpawnParameters.bTemporaryEditorActor значение false
417   Объявляет — const FVector ClonerLocation = ClonerComponent->GetComponentLocation();
418   Объявляет — const FRotator ClonerRotation = ClonerComponent->GetComponentRotation();
420   Объявляет — ACEEffectorActor* EffectorActor = ClonerWorld->SpawnActor<ACEEffectorActor>(ACEEffectorActor::StaticClass(), ClonerLocation, ClonerRotation, SpawnParameters);
421   Если (!EffectorActor)
423     Переходит к следующей итерации — continue;
426   Если (UCEClonerEffectorExtension* EffectorExtension = ClonerComponent->GetExtension<UCEClonerEffectorExtension>())
428     Ветка препроцессора — #if WITH_EDITOR
429       Вызывает EffectorExtension->Modify()
432     Вызывает EffectorExtension->LinkEffector(EffectorActor)
435   Вызывает InGenerator(LinkedEffectors.Add_GetRef(EffectorActor->GetEffectorComponent()))
437   Ветка препроцессора — #if WITH_EDITOR
438     Если (bSelect && GEditor)
440       Вызывает GEditor->SelectActor(EffectorActor, /** Selected */true, /** Notify */true)
445 Ветка препроцессора — #if WITH_EDITOR
446   Если (LinkedEffectors.IsEmpty())
448     Вызывает Transaction.Cancel()
452 Возвращает LinkedEffectors
```

<a id="sym-861658"></a>

## UCEClonerSubsystem::CreateClonerWithActors

Plugins/VirtualProduction/ClonerEffector/Source/ClonerEffector/Private/Subsystems/CEClonerSubsystem.cpp, строка 455 · function

```
UCEClonerComponent * UCEClonerSubsystem::CreateClonerWithActors(UWorld * InWorld,const TSet<AActor * > & InActors,ECEClonerActionFlags InFlags)
```

AST · строки 455–527

```
457 Объявляет — UCEClonerComponent* NewCloner = nullptr;
459 Если (!IsValid(InWorld))
461   Возвращает NewCloner
464 Ветка препроцессора — #if WITH_EDITOR
465   Объявляет — const bool bSelect = EnumHasAnyFlags(InFlags, ECEClonerActionFlags::ShouldSelect);
466   Объявляет — const bool bShouldTransact = EnumHasAnyFlags(InFlags, ECEClonerActionFlags::ShouldTransact);
468   Объявляет — FScopedTransaction Transaction( LOCTEXT("CreateClonerWithActors", "Create cloner with actors attached"), bShouldTransact && !GIsTransacting );
474 Объявляет — FActorSpawnParameters Parameters;
475 Ветка препроцессора — #if WITH_EDITOR
476   Записывает в Parameters.InitialActorLabel значение ACEClonerActor::DefaultLabel
477   Записывает в Parameters.ObjectFlags значение RF_Transactional
478   Записывает в Parameters.bTemporaryEditorActor значение false
481 Если (ACEClonerActor* NewClonerActor = InWorld->SpawnActor<ACEClonerActor>(Parameters))
483   Записывает в NewCloner значение NewClonerActor->GetClonerComponent()
485   Если (!InActors.IsEmpty())
487     Объявляет — FVector NewAverageLocation;
489     Перебор — for (const AActor* Actor : InActors)
491       Если (IsValid(Actor))
493         Обновляет NewAverageLocation операцией += с Actor->GetActorLocation() / InActors.Num()
497     Вызывает NewClonerActor->SetActorLocation(NewAverageLocation)
499     Перебор — for (AActor* Actor : InActors)
501       Если (IsValid(Actor))
503         Ветка препроцессора — #if WITH_EDITOR
504           Вызывает Actor->Modify()
507         Если (USceneComponent* RootComponent = Actor->GetRootComponent())
509           Вызывает RootComponent->SetMobility(EComponentMobility::Type::Movable)
512         Вызывает Actor->AttachToActor(NewClonerActor, FAttachmentTransformRules::KeepWorldTransform)
517   Ветка препроцессора — #if WITH_EDITOR
518     Если (bSelect && GEditor)
520       Вызывает GEditor->SelectNone(/** SelectionChange */false, /** DeselectBSP */true)
521       Вызывает GEditor->SelectActor(NewClonerActor, /** Selected */true, /** Notify */true)
526 Возвращает NewCloner
```

<a id="sym-861659"></a>

## UCEClonerSubsystem::FireMaterialWarning

Plugins/VirtualProduction/ClonerEffector/Source/ClonerEffector/Private/Subsystems/CEClonerSubsystem.cpp, строка 529 · function

```
void UCEClonerSubsystem::FireMaterialWarning(const AActor * InClonerActor,const AActor * InContextActor,const TArray<TWeakObjectPtr<UMaterialInterface>> & InUnsetMaterials)
```

AST · строки 529–559

```
531 Если (!IsValid(InContextActor) || !IsValid(InClonerActor) || InUnsetMaterials.IsEmpty())
533   Завершает вызов без значения
536 Вызывает UE_LOGF(LogCECloner, Warning, "%ls : %i unsupported material(s) detected due to missing niagara usage flag (bUsedWithNiagaraMeshParticles) on actor (%ls), see logs below", *InClonerActor->GetActorNameOrLabel(), InUnsetMaterials.Num(), *InContextActor->GetActorNameOrLabel())
538 Перебор — for (const TWeakObjectPtr<UMaterialInterface>& UnsetMaterialWeak : InUnsetMaterials)
540   Если (UMaterialInterface* UnsetMaterial = UnsetMaterialWeak.Get())
542     Вызывает UE_LOGF(LogCECloner, Warning, "%ls : The following materials (%ls) on actor (%ls) does not have the usage flag (bUsedWithNiagaraMeshParticles) set to work with the cloner, set the flag and resave the asset to avoid this warning", *InClonerActor->GetActorNameOrLabel(), *UnsetMaterial->GetMaterial()->GetPathName(), *InContextActor->GetActorNameOrLabel())
546 Ветка препроцессора — #if WITH_EDITOR
547   Объявляет — using namespace UE::ClonerEffector::Utilities;
550   Объявляет — constexpr double MinNotificationElapsedTime = 5.0;
551   Объявляет — const double CurrentTime = FApp::GetCurrentTime();
553   Если (CurrentTime - LastNotificationTime > MinNotificationElapsedTime)
555     Записывает в LastNotificationTime значение CurrentTime
556     Вызывает ShowWarning(FText::Format(GetMaterialWarningText(), InUnsetMaterials.Num()))
```

<a id="sym-861660"></a>

## UCEClonerSubsystem::RegisterAttachmentTreeBehavior

Plugins/VirtualProduction/ClonerEffector/Source/ClonerEffector/Private/Subsystems/CEClonerSubsystem.cpp, строка 561 · function

```
bool UCEClonerSubsystem::RegisterAttachmentTreeBehavior(FName InName,TFunction<TSharedRef<ICEClonerAttachmentTreeBehavior> ()> & InCreator)
```

AST · строки 561–570

```
563 Если (!TreeBehaviorCreators.Contains(InName))
565   Вызывает TreeBehaviorCreators.Add(InName, InCreator)
566   Возвращает true
569 Возвращает false
```

<a id="sym-861661"></a>

## UCEClonerSubsystem::UnregisterAttachmentTreeBehavior

Plugins/VirtualProduction/ClonerEffector/Source/ClonerEffector/Private/Subsystems/CEClonerSubsystem.cpp, строка 572 · function

```
bool UCEClonerSubsystem::UnregisterAttachmentTreeBehavior(FName InName)
```

AST · строки 572–575

```
574 Возвращает TreeBehaviorCreators.Remove(InName) > 0
```

<a id="sym-861662"></a>

## UCEClonerSubsystem::GetAttachmentTreeBehaviorNames

Plugins/VirtualProduction/ClonerEffector/Source/ClonerEffector/Private/Subsystems/CEClonerSubsystem.cpp, строка 577 · function

```
TArray<FName> UCEClonerSubsystem::GetAttachmentTreeBehaviorNames() const
```

AST · строки 577–582

```
579 Объявляет — TArray<FName> TreeImplNames;
580 Вызывает TreeBehaviorCreators.GenerateKeyArray(TreeImplNames)
581 Возвращает TreeImplNames
```

<a id="sym-861663"></a>

## UCEClonerSubsystem::CreateAttachmentTreeBehavior

Plugins/VirtualProduction/ClonerEffector/Source/ClonerEffector/Private/Subsystems/CEClonerSubsystem.cpp, строка 584 · function

```
TSharedPtr<ICEClonerAttachmentTreeBehavior> UCEClonerSubsystem::CreateAttachmentTreeBehavior(FName InName) const
```

AST · строки 584–594

```
586 Объявляет — TSharedPtr<ICEClonerAttachmentTreeBehavior> TreeBehavior = nullptr;
588 Если (const TFunction<TSharedRef<ICEClonerAttachmentTreeBehavior>()>* BehaviorCreator = TreeBehaviorCreators.Find(InName))
590   Записывает в TreeBehavior значение (*BehaviorCreator)()
593 Возвращает TreeBehavior
```

<a id="sym-861664"></a>

## UCEClonerSubsystem::FindCustomLevelSceneTreeResolver

Plugins/VirtualProduction/ClonerEffector/Source/ClonerEffector/Private/Subsystems/CEClonerSubsystem.cpp, строка 596 · function

```
TSharedPtr<ICEClonerSceneTreeCustomResolver> UCEClonerSubsystem::FindCustomLevelSceneTreeResolver(ULevel * InLevel)
```

AST · строки 596–623

```
598 Объявляет — TSharedPtr<ICEClonerSceneTreeCustomResolver> Resolver = nullptr;
600 Если (!InLevel)
602   Возвращает Resolver
605 Если (const TSharedRef<ICEClonerSceneTreeCustomResolver>* CachedResolver = LevelCustomResolvers.Find(InLevel))
607   Записывает в Resolver значение *CachedResolver
610 Если (!Resolver.IsValid() && OnGetSceneTreeResolverDelegate.IsBound())
612   Записывает в Resolver значение OnGetSceneTreeResolverDelegate.Execute(InLevel)
614   Если (Resolver.IsValid())
616     Вызывает LevelCustomResolvers.Add(InLevel, Resolver.ToSharedRef())
617     Вызывает InLevel->OnCleanupLevel.AddUObject(this, &UCEClonerSubsystem::OnLevelCleanup, InLevel)
618     Вызывает Resolver->Activate()
622 Возвращает Resolver
```

<a id="sym-861665"></a>

## UCEClonerSubsystem::FindOrLoadTemplateNiagaraSystem

Plugins/VirtualProduction/ClonerEffector/Source/ClonerEffector/Private/Subsystems/CEClonerSubsystem.cpp, строка 625 · function

```
const UNiagaraSystem * UCEClonerSubsystem::FindOrLoadTemplateNiagaraSystem(const UCEClonerLayoutBase * InLayout)
```

AST · строки 625–638

```
627 Если (!InLayout)
629   Возвращает nullptr
632 Объявляет — TObjectPtr<UNiagaraSystem>& TemplateNiagaraSystem = TemplateNiagaraSystems.FindOrAdd(InLayout->GetLayoutName());
633 Если (!TemplateNiagaraSystem)
635   Записывает в TemplateNiagaraSystem значение LoadObject<UNiagaraSystem>(nullptr, *InLayout->GetLayoutAssetPath())
637 Возвращает TemplateNiagaraSystem
```

<a id="sym-861666"></a>

## UCEClonerSubsystem::FindOrLoadBaseNiagaraSystem

Plugins/VirtualProduction/ClonerEffector/Source/ClonerEffector/Private/Subsystems/CEClonerSubsystem.cpp, строка 640 · function

```
const UNiagaraSystem * UCEClonerSubsystem::FindOrLoadBaseNiagaraSystem()
```

AST · строки 640–647

```
642 Если (!BaseNiagaraSystem)
644   Записывает в BaseNiagaraSystem значение LoadObject<UNiagaraSystem>(nullptr, UCEClonerLayoutBase::LayoutBaseAssetPath)
646 Возвращает BaseNiagaraSystem
```

<a id="sym-861667"></a>

## UCEClonerSubsystem::GetLayoutNames

Plugins/VirtualProduction/ClonerEffector/Source/ClonerEffector/Private/Subsystems/CEClonerSubsystem.cpp, строка 649 · function

```
TSet<FName> UCEClonerSubsystem::GetLayoutNames() const
```

AST · строки 649–654

```
651 Объявляет — TArray<FName> LayoutNames;
652 Вызывает LayoutClasses.GenerateKeyArray(LayoutNames)
653 Возвращает TSet<FName>(LayoutNames)
```

<a id="sym-861668"></a>

## UCEClonerSubsystem::GetLayoutClasses

Plugins/VirtualProduction/ClonerEffector/Source/ClonerEffector/Private/Subsystems/CEClonerSubsystem.cpp, строка 656 · function

```
TSet<TSubclassOf<UCEClonerLayoutBase>> UCEClonerSubsystem::GetLayoutClasses() const
```

AST · строки 656–661

```
658 Объявляет — TArray<TSubclassOf<UCEClonerLayoutBase>> Layouts;
659 Вызывает LayoutClasses.GenerateValueArray(Layouts)
660 Возвращает TSet<TSubclassOf<UCEClonerLayoutBase>>(Layouts)
```

<a id="sym-861669"></a>

## UCEClonerSubsystem::FindLayoutName

Plugins/VirtualProduction/ClonerEffector/Source/ClonerEffector/Private/Subsystems/CEClonerSubsystem.cpp, строка 663 · function

```
FName UCEClonerSubsystem::FindLayoutName(TSubclassOf<UCEClonerLayoutBase> InLayoutClass) const
```

AST · строки 663–671

```
665 Если (const FName* Key = LayoutClasses.FindKey(InLayoutClass))
667   Возвращает *Key
670 Возвращает NAME_None
```

<a id="sym-861670"></a>

## UCEClonerSubsystem::FindLayoutClass

Plugins/VirtualProduction/ClonerEffector/Source/ClonerEffector/Private/Subsystems/CEClonerSubsystem.cpp, строка 673 · function

```
TSubclassOf<UCEClonerLayoutBase> UCEClonerSubsystem::FindLayoutClass(FName InLayoutName) const
```

AST · строки 673–681

```
675 Если (const TSubclassOf<UCEClonerLayoutBase>* Value = LayoutClasses.Find(InLayoutName))
677   Возвращает *Value
680 Возвращает TSubclassOf<UCEClonerLayoutBase>()
```

<a id="sym-861671"></a>

## UCEClonerSubsystem::CreateNewLayout

Plugins/VirtualProduction/ClonerEffector/Source/ClonerEffector/Private/Subsystems/CEClonerSubsystem.cpp, строка 683 · function

```
UCEClonerLayoutBase * UCEClonerSubsystem::CreateNewLayout(FName InLayoutName,UCEClonerComponent * InCloner)
```

AST · строки 683–698

```
685 Если (!IsValid(InCloner))
687   Возвращает nullptr
690 Объявляет — TSubclassOf<UCEClonerLayoutBase> const* LayoutClass = LayoutClasses.Find(InLayoutName);
692 Если (!LayoutClass)
694   Возвращает nullptr
697 Возвращает NewObject<UCEClonerLayoutBase>(InCloner, LayoutClass->Get())
```

<a id="sym-861672"></a>

## UCEClonerSubsystem::ScanForRegistrableClasses

Plugins/VirtualProduction/ClonerEffector/Source/ClonerEffector/Private/Subsystems/CEClonerSubsystem.cpp, строка 700 · function

```
void UCEClonerSubsystem::ScanForRegistrableClasses()
```

AST · строки 700–721

```
703 Объявляет — TArray<UClass*> DerivedLayoutClasses;
704 Вызывает GetDerivedClasses(UCEClonerLayoutBase::StaticClass(), DerivedLayoutClasses, true)
706 Перебор — for (UClass* LayoutClass : DerivedLayoutClasses)
708   Вызывает RegisterLayoutClass(LayoutClass)
713 Объявляет — TArray<UClass*> DerivedExtensionClasses;
714 Вызывает GetDerivedClasses(UCEClonerExtensionBase::StaticClass(), DerivedExtensionClasses, true)
716 Перебор — for (UClass* ExtensionClass : DerivedExtensionClasses)
718   Вызывает RegisterExtensionClass(ExtensionClass)
```

<a id="sym-861673"></a>

## UCEClonerSubsystem::OnLevelCleanup

Plugins/VirtualProduction/ClonerEffector/Source/ClonerEffector/Private/Subsystems/CEClonerSubsystem.cpp, строка 723 · function

```
void UCEClonerSubsystem::OnLevelCleanup(ULevel * InLevel)
```

AST · строки 723–731

```
725 Если (const TSharedRef<ICEClonerSceneTreeCustomResolver>* CustomResolver = LevelCustomResolvers.Find(InLevel))
727   Вызывает InLevel->OnCleanupLevel.RemoveAll(this)
728   Вызывает (*CustomResolver)->Deactivate()
729   Вызывает LevelCustomResolvers.Remove(InLevel)
```

<a id="sym-861674"></a>

## UCEClonerSubsystem::OnWorldCleanup

Plugins/VirtualProduction/ClonerEffector/Source/ClonerEffector/Private/Subsystems/CEClonerSubsystem.cpp, строка 733 · function

```
void UCEClonerSubsystem::OnWorldCleanup(UWorld * InWorld,bool,bool bInCleanupResources)
```

AST · строки 733–742

```
735 Если (bInCleanupResources)
737   Перебор — for (ULevel* Level : InWorld->GetLevels())
739     Вызывает OnLevelCleanup(Level)
```

<a id="sym-861675"></a>

## UCEEffectorSubsystem::Get

Plugins/VirtualProduction/ClonerEffector/Source/ClonerEffector/Private/Subsystems/CEEffectorSubsystem.cpp, строка 34 · function

```
UCEEffectorSubsystem * UCEEffectorSubsystem::Get()
```

AST · строки 34–42

```
36 Если (GEngine)
38   Возвращает GEngine->GetEngineSubsystem<UCEEffectorSubsystem>()
41 Возвращает nullptr
```

<a id="sym-861676"></a>

## UCEEffectorSubsystem::Initialize

Plugins/VirtualProduction/ClonerEffector/Source/ClonerEffector/Private/Subsystems/CEEffectorSubsystem.cpp, строка 44 · function

```
void UCEEffectorSubsystem::Initialize(FSubsystemCollectionBase & Collection)
```

AST · строки 44–80

```
46 Вызывает Super::Initialize(Collection)
49 Записывает в EffectorDataChannelAsset значение LoadObject<UNiagaraDataChannelAsset>(nullptr, DataChannelAssetPath)
51 Вызывает check(EffectorDataChannelAsset->Get())
54 Вызывает RegisterExtensionClass(UCEEffectorSphereType::StaticClass())
55 Вызывает RegisterExtensionClass(UCEEffectorPlaneType::StaticClass())
56 Вызывает RegisterExtensionClass(UCEEffectorBoxType::StaticClass())
57 Вызывает RegisterExtensionClass(UCEEffectorUnboundType::StaticClass())
58 Вызывает RegisterExtensionClass(UCEEffectorRadialType::StaticClass())
59 Вызывает RegisterExtensionClass(UCEEffectorTorusType::StaticClass())
62 Вызывает RegisterExtensionClass(UCEEffectorOffsetMode::StaticClass())
63 Вызывает RegisterExtensionClass(UCEEffectorTargetMode::StaticClass())
64 Вызывает RegisterExtensionClass(UCEEffectorProceduralMode::StaticClass())
65 Вызывает RegisterExtensionClass(UCEEffectorPushMode::StaticClass())
67 Вызывает ScanForRegistrableClasses()
69 Вызывает OnSubsystemInitializedDelegate.Broadcast()
71 Вызывает FWorldDelegates::OnWorldTickStart.AddWeakLambda(this, [this](UWorld* InWorld, ELevelTick InLevel, float InDelta) { const bool bValidWorld = (InWorld->IsGameWorld() || InWorld->IsEditorWorld()) && !InWorld->IsPreviewWorld(); if (bValidWorld && InLevel != LEVELTICK_TimeOnly) { UpdateEffectorChannel(InWorld); } })
```

<a id="sym-861677"></a>

## UCEEffectorSubsystem::Initialize::__anonaee9e6240102

Plugins/VirtualProduction/ClonerEffector/Source/ClonerEffector/Private/Subsystems/CEEffectorSubsystem.cpp, строка 72 · function

```
UCEEffectorSubsystem::Initialize::__anonaee9e6240102(UWorld* InWorld, ELevelTick InLevel, float InDelta)
```

Лямбда AST · строки 72–79

```
71 Захват лямбды — [this]
73 Объявляет — const bool bValidWorld = (InWorld->IsGameWorld() || InWorld->IsEditorWorld()) && !InWorld->IsPreviewWorld();
75 Если (bValidWorld && InLevel != LEVELTICK_TimeOnly)
77   Вызывает UpdateEffectorChannel(InWorld)
```

<a id="sym-861678"></a>

## UCEEffectorSubsystem::Deinitialize

Plugins/VirtualProduction/ClonerEffector/Source/ClonerEffector/Private/Subsystems/CEEffectorSubsystem.cpp, строка 82 · function

```
void UCEEffectorSubsystem::Deinitialize()
```

AST · строки 82–87

```
84 Вызывает Super::Deinitialize()
86 Вызывает FWorldDelegates::OnWorldTickStart.RemoveAll(this)
```

<a id="sym-861679"></a>

## UCEEffectorSubsystem::RegisterChannelEffector

Plugins/VirtualProduction/ClonerEffector/Source/ClonerEffector/Private/Subsystems/CEEffectorSubsystem.cpp, строка 89 · function

```
bool UCEEffectorSubsystem::RegisterChannelEffector(UCEEffectorComponent * InEffector)
```

AST · строки 89–112

```
91 Если (!IsValid(InEffector) || !InEffector->GetOwner())
93   Возвращает false
96 Объявляет — int32 EffectorIndex = EffectorsWeak.Find(InEffector);
98 Если (EffectorIndex == INDEX_NONE)
100   Записывает в EffectorIndex значение EffectorsWeak.Add(InEffector)
101   Вызывает UE_LOGF(LogCEEffector, Verbose, "%ls effector registered in channel %i", *InEffector->GetOwner()->GetActorNameOrLabel(), EffectorIndex)
104 Если (InEffector->GetChannelData().Identifier != EffectorIndex)
106   Объявляет — const int32 OldIdentifier = InEffector->GetChannelData().Identifier;
107   Записывает в InEffector->GetChannelData().Identifier значение EffectorIndex
108   Вызывает OnEffectorIdentifierChangedDelegate.Broadcast(InEffector, OldIdentifier, EffectorIndex)
111 Возвращает true
```

<a id="sym-861680"></a>

## UCEEffectorSubsystem::UnregisterChannelEffector

Plugins/VirtualProduction/ClonerEffector/Source/ClonerEffector/Private/Subsystems/CEEffectorSubsystem.cpp, строка 114 · function

```
bool UCEEffectorSubsystem::UnregisterChannelEffector(UCEEffectorComponent * InEffector)
```

AST · строки 114–133

```
116 Если (!InEffector || !InEffector->GetOwner())
118   Возвращает false
121 Объявляет — const bool bUnregistered = EffectorsWeak.Remove(InEffector) > 0;
123 Если (bUnregistered)
125   Вызывает UE_LOGF(LogCEEffector, Verbose, "%ls effector unregistered from channel", *InEffector->GetOwner()->GetActorNameOrLabel())
127   Объявляет — const int32 OldIdentifier = InEffector->GetChannelData().Identifier;
128   Записывает в InEffector->GetChannelData().Identifier значение INDEX_NONE
129   Вызывает OnEffectorIdentifierChangedDelegate.Broadcast(InEffector, OldIdentifier, InEffector->GetChannelData().Identifier)
132 Возвращает bUnregistered
```

<a id="sym-861681"></a>

## UCEEffectorSubsystem::GetEffectorByChannelIdentifier

Plugins/VirtualProduction/ClonerEffector/Source/ClonerEffector/Private/Subsystems/CEEffectorSubsystem.cpp, строка 135 · function

```
UCEEffectorComponent * UCEEffectorSubsystem::GetEffectorByChannelIdentifier(int32 InIdentifier) const
```

AST · строки 135–149

```
137 Если (EffectorsWeak.IsValidIndex(InIdentifier))
139   Если (UCEEffectorComponent* Effector = EffectorsWeak[InIdentifier].Get())
141     Если (Effector->GetChannelIdentifier() == InIdentifier)
143       Возвращает Effector
148 Возвращает nullptr
```

<a id="sym-861682"></a>

## UCEEffectorSubsystem::RegisterExtensionClass

Plugins/VirtualProduction/ClonerEffector/Source/ClonerEffector/Private/Subsystems/CEEffectorSubsystem.cpp, строка 151 · function

```
bool UCEEffectorSubsystem::RegisterExtensionClass(UClass * InClass)
```

AST · строки 151–186

```
153 Если (!IsValid(InClass))
155   Возвращает false
158 Если (!InClass->IsChildOf(UCEEffectorExtensionBase::StaticClass()) || InClass->HasAnyClassFlags(CLASS_Abstract | CLASS_Deprecated | CLASS_NewerVersionExists))
161   Возвращает false
164 Если (IsExtensionClassRegistered(InClass))
166   Возвращает false
169 Объявляет — const UCEEffectorExtensionBase* CDO = InClass->GetDefaultObject<UCEEffectorExtensionBase>();
171 Если (!CDO)
173   Возвращает false
176 Объявляет — const FName ExtensionName = CDO->GetExtensionName();
178 Если (ExtensionName.IsNone() || ExtensionClasses.Contains(ExtensionName))
180   Возвращает false
183 Вызывает ExtensionClasses.Add(ExtensionName, CDO->GetClass())
185 Возвращает true
```

<a id="sym-861683"></a>

## UCEEffectorSubsystem::UnregisterExtensionClass

Plugins/VirtualProduction/ClonerEffector/Source/ClonerEffector/Private/Subsystems/CEEffectorSubsystem.cpp, строка 188 · function

```
bool UCEEffectorSubsystem::UnregisterExtensionClass(UClass * InClass)
```

AST · строки 188–204

```
190 Если (!IsValid(InClass))
192   Возвращает false
195 Объявляет — TSubclassOf<UCEEffectorExtensionBase> ExtensionClass(InClass);
197 Если (const FName* ExtensionName = ExtensionClasses.FindKey(ExtensionClass))
199   Вызывает ExtensionClasses.Remove(*ExtensionName)
200   Возвращает true
203 Возвращает false
```

<a id="sym-861684"></a>

## UCEEffectorSubsystem::IsExtensionClassRegistered

Plugins/VirtualProduction/ClonerEffector/Source/ClonerEffector/Private/Subsystems/CEEffectorSubsystem.cpp, строка 206 · function

```
bool UCEEffectorSubsystem::IsExtensionClassRegistered(UClass * InClass) const
```

AST · строки 206–210

```
208 Объявляет — TSubclassOf<UCEEffectorExtensionBase> ExtensionClass(InClass);
209 Возвращает !!ExtensionClasses.FindKey(ExtensionClass)
```

<a id="sym-861685"></a>

## UCEEffectorSubsystem::GetExtensionNames

Plugins/VirtualProduction/ClonerEffector/Source/ClonerEffector/Private/Subsystems/CEEffectorSubsystem.cpp, строка 212 · function

```
TSet<FName> UCEEffectorSubsystem::GetExtensionNames(TSubclassOf<UCEEffectorExtensionBase> InExtensionClass) const
```

AST · строки 212–234

```
214 Объявляет — TSet<FName> ExtensionNames;
216 Объявляет — const FName ExtensionName = FindExtensionName(InExtensionClass);
218 Если (!ExtensionName.IsNone())
220   Вызывает ExtensionNames.Add(ExtensionName)
222 Иначе
224   Перебор — for (const TPair<FName, TSubclassOf<UCEEffectorExtensionBase>>& ExtensionPair : ExtensionClasses)
226     Если (ExtensionPair.Value && ExtensionPair.Value->IsChildOf(InExtensionClass))
228       Вызывает ExtensionNames.Add(ExtensionPair.Key)
233 Возвращает ExtensionNames
```

<a id="sym-861686"></a>

## UCEEffectorSubsystem::GetExtensionClasses

Plugins/VirtualProduction/ClonerEffector/Source/ClonerEffector/Private/Subsystems/CEEffectorSubsystem.cpp, строка 236 · function

```
TSet<TSubclassOf<UCEEffectorExtensionBase>> UCEEffectorSubsystem::GetExtensionClasses(TSubclassOf<UCEEffectorExtensionBase> InExtensionClass) const
```

AST · строки 236–258

```
238 Объявляет — TSet<TSubclassOf<UCEEffectorExtensionBase>> Extensions;
240 Если (!InExtensionClass.Get())
242   Возвращает Extensions
245 Вызывает Extensions.Empty(ExtensionClasses.Num())
247 Перебор — for (const TPair<FName, TSubclassOf<UCEEffectorExtensionBase>>& ExtensionPair : ExtensionClasses)
249   Если (ExtensionPair.Value && (ExtensionPair.Value == InExtensionClass || ExtensionPair.Value->IsChildOf(InExtensionClass)))
253     Вызывает Extensions.Add(ExtensionPair.Value)
257 Возвращает Extensions
```

<a id="sym-861687"></a>

## UCEEffectorSubsystem::FindExtensionName

Plugins/VirtualProduction/ClonerEffector/Source/ClonerEffector/Private/Subsystems/CEEffectorSubsystem.cpp, строка 260 · function

```
FName UCEEffectorSubsystem::FindExtensionName(TSubclassOf<UCEEffectorExtensionBase> InClass) const
```

AST · строки 260–268

```
262 Если (const FName* ExtensionName = ExtensionClasses.FindKey(InClass))
264   Возвращает *ExtensionName
267 Возвращает NAME_None
```

<a id="sym-861688"></a>

## UCEEffectorSubsystem::CreateNewExtension

Plugins/VirtualProduction/ClonerEffector/Source/ClonerEffector/Private/Subsystems/CEEffectorSubsystem.cpp, строка 270 · function

```
UCEEffectorExtensionBase * UCEEffectorSubsystem::CreateNewExtension(FName InExtensionName,UCEEffectorComponent * InEffector)
```

AST · строки 270–285

```
272 Если (!IsValid(InEffector))
274   Возвращает nullptr
277 Объявляет — TSubclassOf<UCEEffectorExtensionBase> const* ExtensionClass = ExtensionClasses.Find(InExtensionName);
279 Если (!ExtensionClass)
281   Возвращает nullptr
284 Возвращает NewObject<UCEEffectorExtensionBase>(InEffector, ExtensionClass->Get(), NAME_None, RF_Transactional)
```

<a id="sym-861689"></a>

## UCEEffectorSubsystem::SetEffectorsEnabled

Plugins/VirtualProduction/ClonerEffector/Source/ClonerEffector/Private/Subsystems/CEEffectorSubsystem.cpp, строка 287 · function

```
void UCEEffectorSubsystem::SetEffectorsEnabled(const TSet<UCEEffectorComponent * > & InEffectors,bool bInEnable,bool bInShouldTransact)
```

AST · строки 287–315

```
289 Если (InEffectors.IsEmpty())
291   Завершает вызов без значения
294 Ветка препроцессора — #if WITH_EDITOR
295   Объявляет — const FText TransactionText = bInEnable ? LOCTEXT("SetEffectorsEnabled", "Effectors enabled") : LOCTEXT("SetEffectorsDisabled", "Effectors disabled");
299   Объявляет — FScopedTransaction Transaction(TransactionText, bInShouldTransact);
302 Перебор — for (UCEEffectorComponent* Effector : InEffectors)
304   Если (!IsValid(Effector))
306     Переходит к следующей итерации — continue;
309   Ветка препроцессора — #if WITH_EDITOR
310     Вызывает Effector->Modify()
313   Вызывает Effector->SetEnabled(bInEnable)
```

<a id="sym-861690"></a>

## UCEEffectorSubsystem::SetLevelEffectorsEnabled

Plugins/VirtualProduction/ClonerEffector/Source/ClonerEffector/Private/Subsystems/CEEffectorSubsystem.cpp, строка 317 · function

```
void UCEEffectorSubsystem::SetLevelEffectorsEnabled(const UWorld * InWorld,bool bInEnable,bool bInShouldTransact)
```

AST · строки 317–333

```
319 Если (!IsValid(InWorld))
321   Завершает вызов без значения
324 Ветка препроцессора — #if WITH_EDITOR
325   Объявляет — const FText TransactionText = bInEnable ? LOCTEXT("SetLevelEffectorsEnabled", "Level effectors enabled") : LOCTEXT("SetLevelEffectorsDisabled", "Level effectors disabled");
329   Объявляет — FScopedTransaction Transaction(TransactionText, bInShouldTransact);
332 Вызывает OnEffectorSetEnabledDelegate.Broadcast(InWorld, bInEnable, bInShouldTransact)
```

<a id="sym-861691"></a>

## UCEEffectorSubsystem::UpdateEffectorChannel

Plugins/VirtualProduction/ClonerEffector/Source/ClonerEffector/Private/Subsystems/CEEffectorSubsystem.cpp, строка 335 · function

```
void UCEEffectorSubsystem::UpdateEffectorChannel(const UWorld * InWorld)
```

AST · строки 335–397

```
337 Если (!IsValid(InWorld) || !InWorld->IsInitialized() || InWorld->IsBeingCleanedUp() || EffectorsWeak.IsEmpty())
342   Завершает вызов без значения
346 Объявляет — TArray<UCEEffectorComponent*> WorldEffectors;
347 Вызывает Algo::TransformIf( EffectorsWeak, WorldEffectors, [InWorld](const TWeakObjectPtr<UCEEffectorComponent>& InEffectorWeak) { const UCEEffectorComponent* Effector = InEffectorWeak.Get(); return IsValid(Effector) && Effector->GetWorld() == InWorld; }, [](const TWeakObjectPtr<UCEEffectorComponent>& InEffectorWeak) { return InEffectorWeak.Get(); } )
361 Если (WorldEffectors.IsEmpty())
363   Завершает вызов без значения
367 Объявляет — static const FNiagaraDataChannelSearchParameters SearchParameters;
368 Объявляет — UNiagaraDataChannelWriter* ChannelWriter = UNiagaraDataChannelLibrary::WriteToNiagaraDataChannel(InWorld, EffectorDataChannelAsset.Get(), SearchParameters, WorldEffectors.Num(), true, true, true, UCEEffectorSubsystem::StaticClass()->GetName());
370 Если (!ChannelWriter)
372   Вызывает UE_LOGF(LogCEEffector, Warning, "Effector data channel writer is invalid")
373   Завершает вызов без значения
377 Объявляет — int32 EffectorIndex = 0;
378 Перебор — for (UCEEffectorComponent* Effector : WorldEffectors)
380   Объявляет — FCEClonerEffectorChannelData& ChannelData = Effector->GetChannelData();
382   Объявляет — const int32 PreviousIdentifier = ChannelData.Identifier;
383   Объявляет — const bool bIdentifierChanged = PreviousIdentifier != EffectorIndex;
386   Записывает в ChannelData.Identifier значение EffectorIndex++
389   Вызывает ChannelData.Write(ChannelWriter)
392   Если (bIdentifierChanged)
394     Вызывает OnEffectorIdentifierChangedDelegate.Broadcast(Effector, PreviousIdentifier, ChannelData.Identifier)
```

<a id="sym-861692"></a>

## UCEEffectorSubsystem::UpdateEffectorChannel::__anonaee9e6240202

Plugins/VirtualProduction/ClonerEffector/Source/ClonerEffector/Private/Subsystems/CEEffectorSubsystem.cpp, строка 351 · function

```
UCEEffectorSubsystem::UpdateEffectorChannel::__anonaee9e6240202(const TWeakObjectPtr<UCEEffectorComponent>& InEffectorWeak)
```

Лямбда AST · строки 351–354

```
350 Захват лямбды — [InWorld]
352 Объявляет — const UCEEffectorComponent* Effector = InEffectorWeak.Get();
353 Возвращает IsValid(Effector) && Effector->GetWorld() == InWorld
```

<a id="sym-861693"></a>

## UCEEffectorSubsystem::UpdateEffectorChannel::__anonaee9e6240302

Plugins/VirtualProduction/ClonerEffector/Source/ClonerEffector/Private/Subsystems/CEEffectorSubsystem.cpp, строка 356 · function

```
UCEEffectorSubsystem::UpdateEffectorChannel::__anonaee9e6240302(const TWeakObjectPtr<UCEEffectorComponent>& InEffectorWeak)
```

Лямбда AST · строки 356–358

```
355 Захват лямбды — []
357 Возвращает InEffectorWeak.Get()
```

<a id="sym-861694"></a>

## UCEEffectorSubsystem::ScanForRegistrableClasses

Plugins/VirtualProduction/ClonerEffector/Source/ClonerEffector/Private/Subsystems/CEEffectorSubsystem.cpp, строка 399 · function

```
void UCEEffectorSubsystem::ScanForRegistrableClasses()
```

AST · строки 399–408

```
401 Объявляет — TArray<UClass*> DerivedExtensionClasses;
402 Вызывает GetDerivedClasses(UCEEffectorExtensionBase::StaticClass(), DerivedExtensionClasses, true)
404 Перебор — for (UClass* ExtensionClass : DerivedExtensionClasses)
406   Вызывает RegisterExtensionClass(ExtensionClass)
```

<a id="sym-861695"></a>

## UCEEffectorSubsystem::GetStatId

Plugins/VirtualProduction/ClonerEffector/Source/ClonerEffector/Private/Subsystems/CEEffectorSubsystem.cpp, строка 410 · function

```
TStatId UCEEffectorSubsystem::GetStatId() const
```

Передаёт управление RETURN_QUICK_DECLARE_CYCLE_STAT с аргументами UCEEffectorSubsystem, STATGROUP_Tickables. Сам вызов записан как отдельная инструкция.

AST · строки 410–413

```
412 Вызывает RETURN_QUICK_DECLARE_CYCLE_STAT(UCEEffectorSubsystem, STATGROUP_Tickables)
```

<a id="sym-861696"></a>

## UCEEffectorSubsystem::Tick

Plugins/VirtualProduction/ClonerEffector/Source/ClonerEffector/Private/Subsystems/CEEffectorSubsystem.cpp, строка 415 · function

```
void UCEEffectorSubsystem::Tick(float InDeltaTime)
```

AST · строки 415–417

```
416 Пустое тело функции.
```

<a id="sym-861697"></a>

## UCEEffectorSubsystem::IsTickable

Plugins/VirtualProduction/ClonerEffector/Source/ClonerEffector/Private/Subsystems/CEEffectorSubsystem.cpp, строка 419 · function

```
bool UCEEffectorSubsystem::IsTickable() const
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 419–422

```
421 Возвращает false
```

<a id="sym-861698"></a>

## UE::ClonerEffector::Utilities::GetMaterialWarningText

Plugins/VirtualProduction/ClonerEffector/Source/ClonerEffector/Private/Utilities/CEClonerEffectorUtilities.cpp, строка 17 · function

```
const FText & UE::ClonerEffector::Utilities::GetMaterialWarningText()
```

Границы Ctags · строки 17–21

```
19 Объявляет — static const FText MaterialWarningText = LOCTEXT("MaterialsMissingUsageFlag", "Detected {0} material(s) with missing usage flag required to work properly with cloner (See logs)");
20 Возвращает MaterialWarningText
```

<a id="sym-861699"></a>

## UE::ClonerEffector::Utilities::ShowWarning

Plugins/VirtualProduction/ClonerEffector/Source/ClonerEffector/Private/Utilities/CEClonerEffectorUtilities.cpp, строка 23 · function

```
void UE::ClonerEffector::Utilities::ShowWarning(const FText & InWarning)
```

Границы Ctags · строки 23–34

```
25 Если (!InWarning.IsEmpty())
27   Объявляет — FNotificationInfo NotificationInfo(InWarning);
28   Записывает в NotificationInfo.ExpireDuration значение 10.f
29   Записывает в NotificationInfo.bFireAndForget значение true
30   Записывает в NotificationInfo.Image значение FAppStyle::GetBrush("Icons.WarningWithColor")
32   Вызывает FSlateNotificationManager::Get().AddNotification(NotificationInfo)
```

<a id="sym-861700"></a>

## UE::ClonerEffector::Utilities::IsMaterialDirtyable

Plugins/VirtualProduction/ClonerEffector/Source/ClonerEffector/Private/Utilities/CEClonerEffectorUtilities.cpp, строка 37 · function

```
bool UE::ClonerEffector::Utilities::IsMaterialDirtyable(const UMaterialInterface * InMaterial)
```

Границы Ctags · строки 37–51

```
39 Объявляет — const UMaterial* BaseMaterial = InMaterial->GetMaterial_Concurrent();
40 Объявляет — const FString ContentFolder = FPaths::ConvertRelativePathToFull(FPaths::ProjectContentDir());
42 Объявляет — const UPackage* MaterialPackage = BaseMaterial->GetPackage();
43 Объявляет — const FPackagePath& LoadedPath = MaterialPackage->GetLoadedPath();
44 Объявляет — const FString PackagePath = FPaths::ConvertRelativePathToFull(LoadedPath.GetLocalFullPath());
45 Объявляет — const FString MaterialPath = BaseMaterial->GetPathName();
47 Объявляет — const bool bTransientPackage = MaterialPackage == GetTransientPackage() || MaterialPath.StartsWith("/Temp/");
48 Объявляет — const bool bContentFolder = PackagePath.StartsWith(ContentFolder);
50 Возвращает bTransientPackage || bContentFolder
```

<a id="sym-861701"></a>

## UE::ClonerEffector::Utilities::IsMaterialUsageFlagSet

Plugins/VirtualProduction/ClonerEffector/Source/ClonerEffector/Private/Utilities/CEClonerEffectorUtilities.cpp, строка 53 · function

```
bool UE::ClonerEffector::Utilities::IsMaterialUsageFlagSet(const UMaterialInterface * InMaterial)
```

Границы Ctags · строки 53–61

```
55 Если (InMaterial)
57   Возвращает InMaterial->GetUsageByFlag(EMaterialUsage::MATUSAGE_NiagaraMeshParticles)
60 Возвращает false
```

<a id="sym-861702"></a>

## UE::ClonerEffector::Utilities::FilterSupportedMaterials

Plugins/VirtualProduction/ClonerEffector/Source/ClonerEffector/Private/Utilities/CEClonerEffectorUtilities.cpp, строка 63 · function

```
bool UE::ClonerEffector::Utilities::FilterSupportedMaterials(TArray<TWeakObjectPtr<UMaterialInterface>> & InMaterials,TArray<TWeakObjectPtr<UMaterialInterface>> & OutUnsetMaterials,UMaterialInterface * InDefaultMaterial)
```

Границы Ctags с фрагментами · строки 63–86

```
65 Вызывает check(InDefaultMaterial)
67 Вызывает OutUnsetMaterials.Reset(InMaterials.Num())
69 Цикл — for (int32 Index = 0; Index < InMaterials.Num(); Index++)
71   Объявляет — UMaterialInterface* PreviousMaterialInterface = InMaterials[Index].Get();
73   Объявляет — UMaterialInterface* NewMaterialInterface = PreviousMaterialInterface;
75   Если (FilterSupportedMaterial(NewMaterialInterface, InDefaultMaterial))
78     Вызывает OutUnsetMaterials.Add(PreviousMaterialInterface)
82   Записывает в InMaterials[Index] значение NewMaterialInterface
85 Возвращает OutUnsetMaterials.IsEmpty()
```

<a id="sym-861703"></a>

## UE::ClonerEffector::Utilities::FilterSupportedMaterial

Plugins/VirtualProduction/ClonerEffector/Source/ClonerEffector/Private/Utilities/CEClonerEffectorUtilities.cpp, строка 88 · function

```
bool UE::ClonerEffector::Utilities::FilterSupportedMaterial(UMaterialInterface * & InMaterial,UMaterialInterface * InDefaultMaterial)
```

Границы Ctags · строки 88–102

```
90 Если (InMaterial && !IsMaterialUsageFlagSet(InMaterial))
93   Если (!IsMaterialDirtyable(InMaterial))
95     Записывает в InMaterial значение InDefaultMaterial
98   Возвращает true
101 Возвращает false
```

<a id="sym-861704"></a>

## UE::ClonerEffector::Utilities::SetActorVisibility

Plugins/VirtualProduction/ClonerEffector/Source/ClonerEffector/Private/Utilities/CEClonerEffectorUtilities.cpp, строка 104 · function

```
void UE::ClonerEffector::Utilities::SetActorVisibility(AActor * InActor,bool bInVisibility,ECEClonerActorVisibility InTarget)
```

Границы Ctags · строки 104–122

```
106 Если (!InActor)
108   Завершает вызов без значения
111 Ветка препроцессора — #if WITH_EDITOR
112   Если (EnumHasAnyFlags(InTarget, ECEClonerActorVisibility::Editor))
114     Вызывает InActor->SetIsTemporarilyHiddenInEditor(!bInVisibility)
118 Если (EnumHasAnyFlags(InTarget, ECEClonerActorVisibility::Game))
120   Вызывает InActor->SetActorHiddenInGame(!bInVisibility)
```

<a id="sym-861705"></a>

## UE::ClonerEffector::Utilities::FindClonerActor

Plugins/VirtualProduction/ClonerEffector/Source/ClonerEffector/Private/Utilities/CEClonerEffectorUtilities.cpp, строка 124 · function

```
AActor * UE::ClonerEffector::Utilities::FindClonerActor(AActor * InActor)
```

Границы Ctags · строки 124–137

```
126 Если (!InActor)
128   Возвращает nullptr
131 Если (!!InActor->FindComponentByClass<UCEClonerComponent>())
133   Возвращает InActor
136 Возвращает FindClonerActor(InActor->GetAttachParentActor())
```

<a id="sym-861706"></a>

## FCEClonerLayoutLatentAction::FCEClonerLayoutLatentAction

Plugins/VirtualProduction/ClonerEffector/Source/ClonerEffector/Private/Utilities/CEClonerLayoutLatentAction.cpp, строка 10 · function

```
FCEClonerLayoutLatentAction::FCEClonerLayoutLatentAction(const FLatentActionInfo & InLatentInfo,UCEClonerComponent * InCloner,TSubclassOf<UCEClonerLayoutBase> InLayoutClass,bool & bOutSuccess,UCEClonerLayoutBase * & OutLayout)
```

AST · строки 10–20

```
11 Инициализирует — : ExecutionFunction(InLatentInfo.ExecutionFunction) , OutputLink(InLatentInfo.Linkage) , CallbackTarget(InLatentInfo.CallbackTarget) , bLayoutSet(false) , ClonerWeak(InCloner) , LayoutClass(InLayoutClass) , bSuccess(bOutSuccess) , Layout(OutLayout)
19 Пустое тело функции.
```

<a id="sym-861707"></a>

## FCEClonerLayoutLatentAction::~FCEClonerLayoutLatentAction

Plugins/VirtualProduction/ClonerEffector/Source/ClonerEffector/Private/Utilities/CEClonerLayoutLatentAction.cpp, строка 22 · function

```
FCEClonerLayoutLatentAction::~FCEClonerLayoutLatentAction()
```

AST · строки 22–25

```
24 Вызывает UCEClonerComponent::OnClonerLayoutLoaded().RemoveAll(this)
```

<a id="sym-861708"></a>

## FCEClonerLayoutLatentAction::GetDescription

Plugins/VirtualProduction/ClonerEffector/Source/ClonerEffector/Private/Utilities/CEClonerLayoutLatentAction.cpp, строка 28 · function

```
FString FCEClonerLayoutLatentAction::GetDescription() const
```

AST · строки 28–32

```
30 Объявляет — const UCEClonerComponent* Cloner = ClonerWeak.Get();
31 Возвращает FString::Printf(TEXT("Cloner %s layout %s loaded : %i"), Cloner ? *Cloner->GetName() : TEXT("Invalid"), *LayoutClass->GetName(), bSuccess)
```

<a id="sym-861709"></a>

## FCEClonerLayoutLatentAction::OnClonerLayoutLoaded

Plugins/VirtualProduction/ClonerEffector/Source/ClonerEffector/Private/Utilities/CEClonerLayoutLatentAction.cpp, строка 35 · function

```
void FCEClonerLayoutLatentAction::OnClonerLayoutLoaded(UCEClonerComponent * InClonerComponent,UCEClonerLayoutBase * InClonerLayoutBase) const
```

AST · строки 35–45

```
37 Если (InClonerComponent == ClonerWeak.Get())
39   Если (InClonerLayoutBase && InClonerLayoutBase->GetClass() == LayoutClass)
41     Записывает в Layout значение InClonerLayoutBase
42     Записывает в bSuccess значение true
```

<a id="sym-861710"></a>

## FCEClonerLayoutLatentAction::UpdateOperation

Plugins/VirtualProduction/ClonerEffector/Source/ClonerEffector/Private/Utilities/CEClonerLayoutLatentAction.cpp, строка 47 · function

```
void FCEClonerLayoutLatentAction::UpdateOperation(FLatentResponse & OutResponse)
```

AST · строки 47–79

```
49 Объявляет — UCEClonerComponent* Cloner = ClonerWeak.Get();
51 Если (Cloner && !bLayoutSet)
53   Записывает в bLayoutSet значение true
55   Если (Cloner->GetLayoutClass() != LayoutClass)
57     Вызывает UCEClonerComponent::OnClonerLayoutLoaded().AddRaw(this, &FCEClonerLayoutLatentAction::OnClonerLayoutLoaded)
59     Если (Cloner)
61       Вызывает Cloner->SetLayoutClass(LayoutClass)
64   Иначе
66     Вызывает OnClonerLayoutLoaded(Cloner, Cloner->GetActiveLayout())
70 Объявляет — bool bDone = bSuccess;
72 Если (!Cloner)
74   Записывает в bSuccess значение false
75   Записывает в bDone значение true
78 Вызывает OutResponse.FinishAndTriggerIf(bDone, ExecutionFunction, OutputLink, CallbackTarget)
```

<a id="sym-861711"></a>

## FCEClonerLayoutLatentAction::FCEClonerLayoutLatentAction

Plugins/VirtualProduction/ClonerEffector/Source/ClonerEffector/Private/Utilities/CEClonerLayoutLatentAction.h, строка 17 · prototype

```
FCEClonerLayoutLatentAction::FCEClonerLayoutLatentAction(const FLatentActionInfo & InLatentInfo,UCEClonerComponent * InCloner,TSubclassOf<UCEClonerLayoutBase> InLayoutClass,bool & bOutSuccess,UCEClonerLayoutBase * & OutLayout)
```

[Разбор связанной реализации](symbols-0862.md#sym-861706)

<a id="sym-861712"></a>

## FCEClonerLayoutLatentAction::~FCEClonerLayoutLatentAction

Plugins/VirtualProduction/ClonerEffector/Source/ClonerEffector/Private/Utilities/CEClonerLayoutLatentAction.h, строка 19 · prototype

```
FCEClonerLayoutLatentAction::~FCEClonerLayoutLatentAction()
```

[Разбор связанной реализации](symbols-0862.md#sym-861707)

<a id="sym-861713"></a>

## FCEClonerLayoutLatentAction::UpdateOperation

Plugins/VirtualProduction/ClonerEffector/Source/ClonerEffector/Private/Utilities/CEClonerLayoutLatentAction.h, строка 23 · prototype

```
void FCEClonerLayoutLatentAction::UpdateOperation(FLatentResponse & OutResponse)
```

[Разбор связанной реализации](symbols-0862.md#sym-861710)

Комментарий исходника

```
~ Begin FPendingLatentAction
```

<a id="sym-861714"></a>

## FCEClonerLayoutLatentAction::GetDescription

Plugins/VirtualProduction/ClonerEffector/Source/ClonerEffector/Private/Utilities/CEClonerLayoutLatentAction.h, строка 25 · prototype

```
FString FCEClonerLayoutLatentAction::GetDescription() const
```

[Разбор связанной реализации](symbols-0862.md#sym-861708)

<a id="sym-861715"></a>

## FCEClonerLayoutLatentAction::OnClonerLayoutLoaded

Plugins/VirtualProduction/ClonerEffector/Source/ClonerEffector/Private/Utilities/CEClonerLayoutLatentAction.h, строка 29 · prototype

```
void FCEClonerLayoutLatentAction::OnClonerLayoutLoaded(UCEClonerComponent * InClonerComponent,UCEClonerLayoutBase * InClonerLayoutBase) const
```

[Разбор связанной реализации](symbols-0862.md#sym-861709)

<a id="sym-861716"></a>

## UCEClonerLibrary::GetClonerLayoutClasses

Plugins/VirtualProduction/ClonerEffector/Source/ClonerEffector/Private/Utilities/CEClonerLibrary.cpp, строка 13 · function

```
void UCEClonerLibrary::GetClonerLayoutClasses(TSet<TSubclassOf<UCEClonerLayoutBase>> & OutLayoutClasses)
```

AST · строки 13–21

```
15 Вызывает OutLayoutClasses.Empty()
17 Если (const UCEClonerSubsystem* ClonerSubsystem = UCEClonerSubsystem::Get())
19   Записывает в OutLayoutClasses значение ClonerSubsystem->GetLayoutClasses()
```

<a id="sym-861717"></a>

## UCEClonerLibrary::GetClonerExtensionClasses

Plugins/VirtualProduction/ClonerEffector/Source/ClonerEffector/Private/Utilities/CEClonerLibrary.cpp, строка 23 · function

```
void UCEClonerLibrary::GetClonerExtensionClasses(TSet<TSubclassOf<UCEClonerExtensionBase>> & OutExtensionClasses)
```

AST · строки 23–31

```
25 Вызывает OutExtensionClasses.Empty()
27 Если (const UCEClonerSubsystem* ClonerSubsystem = UCEClonerSubsystem::Get())
29   Записывает в OutExtensionClasses значение ClonerSubsystem->GetExtensionClasses()
```

<a id="sym-861718"></a>

## UCEClonerLibrary::GetClonerLayoutName

Plugins/VirtualProduction/ClonerEffector/Source/ClonerEffector/Private/Utilities/CEClonerLibrary.cpp, строка 33 · function

```
bool UCEClonerLibrary::GetClonerLayoutName(TSubclassOf<UCEClonerLayoutBase> InLayoutClass,FName & OutLayoutName)
```

AST · строки 33–41

```
35 Если (const UCEClonerSubsystem* ClonerSubsystem = UCEClonerSubsystem::Get())
37   Записывает в OutLayoutName значение ClonerSubsystem->FindLayoutName(InLayoutClass)
40 Возвращает !OutLayoutName.IsNone()
```

<a id="sym-861719"></a>

## UCEClonerLibrary::GetClonerLayoutNames

Plugins/VirtualProduction/ClonerEffector/Source/ClonerEffector/Private/Utilities/CEClonerLibrary.cpp, строка 43 · function

```
bool UCEClonerLibrary::GetClonerLayoutNames(TSet<FName> & OutLayoutNames)
```

AST · строки 43–51

```
45 Если (const UCEClonerSubsystem* ClonerSubsystem = UCEClonerSubsystem::Get())
47   Записывает в OutLayoutNames значение ClonerSubsystem->GetLayoutNames()
50 Возвращает !OutLayoutNames.IsEmpty()
```

<a id="sym-861720"></a>

## UCEClonerLibrary::GetClonerLayoutClass

Plugins/VirtualProduction/ClonerEffector/Source/ClonerEffector/Private/Utilities/CEClonerLibrary.cpp, строка 53 · function

```
bool UCEClonerLibrary::GetClonerLayoutClass(FName InLayoutName,TSubclassOf<UCEClonerLayoutBase> & OutLayoutClass)
```

AST · строки 53–61

```
55 Если (const UCEClonerSubsystem* ClonerSubsystem = UCEClonerSubsystem::Get())
57   Записывает в OutLayoutClass значение ClonerSubsystem->FindLayoutClass(InLayoutName)
60 Возвращает !!OutLayoutClass.Get()
```

<a id="sym-861721"></a>

## UCEClonerLibrary::SetClonerLayoutByClass

Plugins/VirtualProduction/ClonerEffector/Source/ClonerEffector/Private/Utilities/CEClonerLibrary.cpp, строка 63 · function

```
void UCEClonerLibrary::SetClonerLayoutByClass(const UObject * InWorldContext,FLatentActionInfo InLatentInfo,UCEClonerComponent * InCloner,TSubclassOf<UCEClonerLayoutBase> InLayoutClass,bool & bOutSuccess,UCEClonerLayoutBase * & OutLayout)
```

AST · строки 63–74

```
65 Если (UWorld* World = GEngine->GetWorldFromContextObject(InWorldContext, EGetWorldErrorMode::LogAndReturnNull))
67   Объявляет — FLatentActionManager& LatentActionManager = World->GetLatentActionManager();
69   Если (!LatentActionManager.FindExistingAction<FCEClonerLayoutLatentAction>(InLatentInfo.CallbackTarget, InLatentInfo.UUID))
71     Вызывает LatentActionManager.AddNewAction(InLatentInfo.CallbackTarget, InLatentInfo.UUID, new FCEClonerLayoutLatentAction(InLatentInfo, InCloner, InLayoutClass, bOutSuccess, OutLayout))
```

<a id="sym-861722"></a>

## UCEClonerLibrary::SetClonerLayoutByName

Plugins/VirtualProduction/ClonerEffector/Source/ClonerEffector/Private/Utilities/CEClonerLibrary.cpp, строка 76 · function

```
void UCEClonerLibrary::SetClonerLayoutByName(const UObject * InWorldContext,FLatentActionInfo InLatentInfo,UCEClonerComponent * InCloner,FName InLayoutName,bool & bOutSuccess,UCEClonerLayoutBase * & OutLayout)
```

AST · строки 76–83

```
78 Объявляет — TSubclassOf<UCEClonerLayoutBase> LayoutClass;
79 Если (UCEClonerLibrary::GetClonerLayoutClass(InLayoutName, LayoutClass))
81   Вызывает UCEClonerLibrary::SetClonerLayoutByClass(InWorldContext, InLatentInfo, InCloner, LayoutClass, bOutSuccess, OutLayout)
```

<a id="sym-861723"></a>

## UCEEffectorLibrary::GetEffectorModeClasses

Plugins/VirtualProduction/ClonerEffector/Source/ClonerEffector/Private/Utilities/CEEffectorLibrary.cpp, строка 11 · function

```
void UCEEffectorLibrary::GetEffectorModeClasses(TSet<TSubclassOf<UCEEffectorModeBase>> & OutModeClasses)
```

AST · строки 11–22

```
13 Вызывает OutModeClasses.Empty()
15 Если (const UCEEffectorSubsystem* EffectorSubsystem = UCEEffectorSubsystem::Get())
17   Перебор — for (TSubclassOf<UCEEffectorExtensionBase> ModeClass : EffectorSubsystem->GetExtensionClasses<UCEEffectorModeBase>())
19     Вызывает OutModeClasses.Add(ModeClass.Get())
```

<a id="sym-861724"></a>

## UCEEffectorLibrary::GetEffectorTypeClasses

Plugins/VirtualProduction/ClonerEffector/Source/ClonerEffector/Private/Utilities/CEEffectorLibrary.cpp, строка 24 · function

```
void UCEEffectorLibrary::GetEffectorTypeClasses(TSet<TSubclassOf<UCEEffectorTypeBase>> & OutTypeClasses)
```

AST · строки 24–35

```
26 Вызывает OutTypeClasses.Empty()
28 Если (const UCEEffectorSubsystem* EffectorSubsystem = UCEEffectorSubsystem::Get())
30   Перебор — for (TSubclassOf<UCEEffectorExtensionBase> TypeClass : EffectorSubsystem->GetExtensionClasses<UCEEffectorTypeBase>())
32     Вызывает OutTypeClasses.Add(TypeClass.Get())
```

<a id="sym-861725"></a>

## UCEEffectorLibrary::GetEffectorTypeNames

Plugins/VirtualProduction/ClonerEffector/Source/ClonerEffector/Private/Utilities/CEEffectorLibrary.cpp, строка 37 · function

```
void UCEEffectorLibrary::GetEffectorTypeNames(TSet<FName> & OutTypeNames)
```

AST · строки 37–43

```
39 Если (const UCEEffectorSubsystem* EffectorSubsystem = UCEEffectorSubsystem::Get())
41   Записывает в OutTypeNames значение EffectorSubsystem->GetExtensionNames<UCEEffectorTypeBase>()
```

<a id="sym-861726"></a>

## UCEEffectorLibrary::GetEffectorEffectClasses

Plugins/VirtualProduction/ClonerEffector/Source/ClonerEffector/Private/Utilities/CEEffectorLibrary.cpp, строка 45 · function

```
void UCEEffectorLibrary::GetEffectorEffectClasses(TSet<TSubclassOf<UCEEffectorEffectBase>> & OutEffectClasses)
```

AST · строки 45–56

```
47 Вызывает OutEffectClasses.Empty()
49 Если (const UCEEffectorSubsystem* EffectorSubsystem = UCEEffectorSubsystem::Get())
51   Перебор — for (TSubclassOf<UCEEffectorExtensionBase> EffectClass : EffectorSubsystem->GetExtensionClasses<UCEEffectorEffectBase>())
53     Вызывает OutEffectClasses.Add(EffectClass.Get())
```

<a id="sym-861727"></a>

## FCEClonerEffectorChannelData::GetIdentifier

Plugins/VirtualProduction/ClonerEffector/Source/ClonerEffector/Public/CEClonerEffectorShared.h, строка 341 · function

```
int32 FCEClonerEffectorChannelData::GetIdentifier() const
```

AST · строки 341–344

```
343 Возвращает Identifier
```

<a id="sym-861728"></a>

## FCEClonerEffectorChannelData::Write

Plugins/VirtualProduction/ClonerEffector/Source/ClonerEffector/Public/CEClonerEffectorShared.h, строка 394 · prototype

```
void FCEClonerEffectorChannelData::Write(UNiagaraDataChannelWriter * InWriter) const
```

[Разбор связанной реализации](symbols-0861.md#sym-860954)

<a id="sym-861729"></a>

## FCEClonerEffectorChannelData::Read

Plugins/VirtualProduction/ClonerEffector/Source/ClonerEffector/Public/CEClonerEffectorShared.h, строка 395 · prototype

```
void FCEClonerEffectorChannelData::Read(const UNiagaraDataChannelReader * InReader)
```

[Разбор связанной реализации](symbols-0861.md#sym-860955)

<a id="sym-861730"></a>

## FCEExtensionSection::FCEExtensionSection

Plugins/VirtualProduction/ClonerEffector/Source/ClonerEffector/Public/CEClonerEffectorShared.h, строка 449 · function

```
FCEExtensionSection::FCEExtensionSection()
```

AST · строки 449–450

```
450 Пустое тело функции.
```

<a id="sym-861731"></a>

## FCEExtensionSection::FCEExtensionSection

Plugins/VirtualProduction/ClonerEffector/Source/ClonerEffector/Public/CEClonerEffectorShared.h, строка 452 · function

```
FCEExtensionSection::FCEExtensionSection(FName InSectionName,int32 InSectionOrder)
```

AST · строки 452–455

```
453 Инициализирует — : SectionName(InSectionName) , SectionOrder(InSectionOrder)
455 Пустое тело функции.
```

<a id="sym-861732"></a>

## UE::ClonerEffector::FindMeshArrayDataInterface

Plugins/VirtualProduction/ClonerEffector/Source/ClonerEffector/Public/CEClonerEffectorShared.h, строка 471 · prototype

```
UNiagaraDataInterfaceArrayMesh * UE::ClonerEffector::FindMeshArrayDataInterface(UCEClonerComponent * InClonerComponent)
```

[Разбор связанной реализации](symbols-0861.md#sym-860956)

Комментарий исходника

```
Finds the 'MeshArray' data interface in the given cloner
```

<a id="sym-861733"></a>

## UE::ClonerEffector::EditorSection::GetExtensionSectionFromClass

Plugins/VirtualProduction/ClonerEffector/Source/ClonerEffector/Public/CEClonerEffectorShared.h, строка 477 · prototype

```
FCEExtensionSection UE::ClonerEffector::EditorSection::GetExtensionSectionFromClass(UClass * InClass)
```

[Разбор связанной реализации](symbols-0861.md#sym-860957)

Комментарий исходника

```
Retrieves section metadata from class
```

<a id="sym-861734"></a>

## UE::ClonerEffector::Conversion::ConvertClonerToStaticMesh

Plugins/VirtualProduction/ClonerEffector/Source/ClonerEffector/Public/CEClonerEffectorShared.h, строка 484 · prototype

```
AStaticMeshActor * UE::ClonerEffector::Conversion::ConvertClonerToStaticMesh(UCEClonerComponent * InCloner)
```

[Разбор связанной реализации](symbols-0861.md#sym-860958)

Комментарий исходника

```
Convert a cloner to a single merged static mesh actor
```

<a id="sym-861735"></a>

## UE::ClonerEffector::Conversion::ConvertClonerToDynamicMesh

Plugins/VirtualProduction/ClonerEffector/Source/ClonerEffector/Public/CEClonerEffectorShared.h, строка 487 · prototype

```
ADynamicMeshActor * UE::ClonerEffector::Conversion::ConvertClonerToDynamicMesh(UCEClonerComponent * InCloner)
```

[Разбор связанной реализации](symbols-0861.md#sym-860959)

Комментарий исходника

```
Convert a cloner to a single merged dynamic mesh actor
```

<a id="sym-861736"></a>

## UE::ClonerEffector::Conversion::ConvertClonerToStaticMeshes

Plugins/VirtualProduction/ClonerEffector/Source/ClonerEffector/Public/CEClonerEffectorShared.h, строка 490 · prototype

```
TArray<AStaticMeshActor * > UE::ClonerEffector::Conversion::ConvertClonerToStaticMeshes(UCEClonerComponent * InCloner)
```

[Разбор связанной реализации](symbols-0861.md#sym-860960)

Комментарий исходника

```
Convert a cloner to multiple static mesh actors
```

<a id="sym-861737"></a>

## UE::ClonerEffector::Conversion::ConvertClonerToDynamicMeshes

Plugins/VirtualProduction/ClonerEffector/Source/ClonerEffector/Public/CEClonerEffectorShared.h, строка 493 · prototype

```
TArray<ADynamicMeshActor * > UE::ClonerEffector::Conversion::ConvertClonerToDynamicMeshes(UCEClonerComponent * InCloner)
```

[Разбор связанной реализации](symbols-0861.md#sym-860961)

Комментарий исходника

```
Convert a cloner to multiple dynamic mesh actors
```

<a id="sym-861738"></a>

## UE::ClonerEffector::Conversion::ConvertClonerToInstancedStaticMeshes

Plugins/VirtualProduction/ClonerEffector/Source/ClonerEffector/Public/CEClonerEffectorShared.h, строка 496 · prototype

```
TArray<AActor * > UE::ClonerEffector::Conversion::ConvertClonerToInstancedStaticMeshes(UCEClonerComponent * InCloner)
```

[Разбор связанной реализации](symbols-0861.md#sym-860962)

Комментарий исходника

```
Convert a cloner to multiple instanced static mesh actors
```

<a id="sym-861739"></a>

## UE::ClonerEffector::Conversion::CreateRootComponent

Plugins/VirtualProduction/ClonerEffector/Source/ClonerEffector/Public/CEClonerEffectorShared.h, строка 499 · prototype

```
UActorComponent * UE::ClonerEffector::Conversion::CreateRootComponent(AActor * InActor,TSubclassOf<USceneComponent> InComponentClass,const FTransform & InWorldTransform)
```

[Разбор связанной реализации](symbols-0861.md#sym-860963)

Комментарий исходника

```
Creates the root component for an actor
```

<a id="sym-861740"></a>

## UE::ClonerEffector::Conversion::PickAssetPath

Plugins/VirtualProduction/ClonerEffector/Source/ClonerEffector/Public/CEClonerEffectorShared.h, строка 503 · prototype

```
bool UE::ClonerEffector::Conversion::PickAssetPath(const FString & InDefaultPath,FString & OutPickedPath)
```

[Разбор связанной реализации](symbols-0861.md#sym-860964)

Комментарий исходника

```
Pick assets location
```

<a id="sym-861741"></a>

## UE::ClonerEffector::Conversion::CreateAssetPackage

Plugins/VirtualProduction/ClonerEffector/Source/ClonerEffector/Public/CEClonerEffectorShared.h, строка 506 · prototype

```
UObject * UE::ClonerEffector::Conversion::CreateAssetPackage(TSubclassOf<UObject> InAssetClass,const FString & InAssetPath)
```

[Разбор связанной реализации](symbols-0861.md#sym-860965)

Комментарий исходника

```
Create a specific asset in a package
```

<a id="sym-861742"></a>

## UE::ClonerEffector::Conversion::CreateAssetPackage

Plugins/VirtualProduction/ClonerEffector/Source/ClonerEffector/Public/CEClonerEffectorShared.h, строка 510 · function

```
InClass * UE::ClonerEffector::Conversion::CreateAssetPackage(const FString & InAssetPath)
```

AST · строки 510–513

```
512 Возвращает Cast<InClass>(CreateAssetPackage(InClass::StaticClass(), InAssetPath))
```

<a id="sym-861743"></a>

## TCEPropertyChangeDispatcher::TCEPropertyChangeDispatcher

Plugins/VirtualProduction/ClonerEffector/Source/ClonerEffector/Public/CEPropertyChangeDispatcher.h, строка 17 · function

```
TCEPropertyChangeDispatcher::TCEPropertyChangeDispatcher(std::initializer_list<TPairInitializer<const FName &,const FMemberFunctionType &>> InCallbacks)
```

AST · строки 17–19

```
18 Инициализирует — : PropertyChangedFunctions(InCallbacks)
19 Пустое тело функции.
```

<a id="sym-861744"></a>

## TCEPropertyChangeDispatcher::OnPropertyChanged

Plugins/VirtualProduction/ClonerEffector/Source/ClonerEffector/Public/CEPropertyChangeDispatcher.h, строка 21 · function

```
void TCEPropertyChangeDispatcher::OnPropertyChanged(InClassType * InObject,const FPropertyChangedEvent & InPropertyChangedEvent) const
```

AST · строки 21–29

```
23 Объявляет — const FName MemberName = InPropertyChangedEvent.GetMemberPropertyName();
25 Если (const FMemberFunctionType* CallbackFunction = PropertyChangedFunctions.Find(MemberName))
27   Вызывает ::Invoke(*CallbackFunction, InObject)
```

<a id="sym-861745"></a>

## GetTypeHash

Plugins/VirtualProduction/ClonerEffector/Source/ClonerEffector/Public/Cloner/Attachments/CEClonerAttachmentItem.h, строка 70 · function

```
uint32 GetTypeHash(const FCEClonerAttachmentItem & InItem)
```

Возвращает результат GetTypeHash с аргументами InItem.ItemActor. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 70–73

```
72 Возвращает GetTypeHash(InItem.ItemActor)
```

<a id="sym-861746"></a>

## FCEClonerAttachmentItem::operator ==

Plugins/VirtualProduction/ClonerEffector/Source/ClonerEffector/Public/Cloner/Attachments/CEClonerAttachmentItem.h, строка 75 · function

```
bool FCEClonerAttachmentItem::operator ==(const FCEClonerAttachmentItem & InOther) const
```

AST · строки 75–78

```
77 Возвращает ItemActor.Get() == InOther.ItemActor.Get()
```

<a id="sym-861747"></a>

## FCEClonerAttachmentItem::CheckBoundsChanged

Plugins/VirtualProduction/ClonerEffector/Source/ClonerEffector/Public/Cloner/Attachments/CEClonerAttachmentItem.h, строка 82 · prototype

```
bool FCEClonerAttachmentItem::CheckBoundsChanged(bool bInUpdate)
```

[Разбор связанной реализации](symbols-0861.md#sym-860968)

Комментарий исходника

```
Check this item bounds without recursing
```

<a id="sym-861748"></a>

## FCEClonerAttachmentItem::GetBakedMeshBounds

Plugins/VirtualProduction/ClonerEffector/Source/ClonerEffector/Public/Cloner/Attachments/CEClonerAttachmentItem.h, строка 85 · prototype

```
FBox FCEClonerAttachmentItem::GetBakedMeshBounds() const
```

[Разбор связанной реализации](symbols-0861.md#sym-860969)

Комментарий исходника

```
Calculate baked mesh bounds
```

<a id="sym-861749"></a>

## FCEClonerAttachmentItem::GetAttachmentBounds

Plugins/VirtualProduction/ClonerEffector/Source/ClonerEffector/Public/Cloner/Attachments/CEClonerAttachmentItem.h, строка 88 · prototype

```
FBox FCEClonerAttachmentItem::GetAttachmentBounds() const
```

[Разбор связанной реализации](symbols-0861.md#sym-860971)

Комментарий исходника

```
Get local attachment bounds
```

<a id="sym-861750"></a>

## FCEClonerAttachmentItem::CheckMaterialsChanged

Plugins/VirtualProduction/ClonerEffector/Source/ClonerEffector/Public/Cloner/Attachments/CEClonerAttachmentItem.h, строка 92 · prototype

```
bool FCEClonerAttachmentItem::CheckMaterialsChanged(bool bInUpdate,TArray<TWeakObjectPtr<UMaterialInterface>> * OutInvalidMaterials=nullptr)
```

[Разбор связанной реализации](symbols-0861.md#sym-860972)

Комментарий исходника

```
Check this item materials to ensure they are supported
```

<a id="sym-861751"></a>

## FCEClonerAttachmentRootItem::FCEClonerAttachmentRootItem

Plugins/VirtualProduction/ClonerEffector/Source/ClonerEffector/Public/Cloner/Attachments/CEClonerAttachmentRootItem.h, строка 20 · function

```
FCEClonerAttachmentRootItem::FCEClonerAttachmentRootItem()
```

AST · строки 20–21

```
21 Пустое тело функции.
```

<a id="sym-861752"></a>

## FCEClonerAttachmentRootItem::FCEClonerAttachmentRootItem

Plugins/VirtualProduction/ClonerEffector/Source/ClonerEffector/Public/Cloner/Attachments/CEClonerAttachmentRootItem.h, строка 23 · prototype

```
FCEClonerAttachmentRootItem::FCEClonerAttachmentRootItem(AActor * InActor)
```

[Разбор связанной реализации](symbols-0861.md#sym-860973)

<a id="sym-861753"></a>

## GetTypeHash

Plugins/VirtualProduction/ClonerEffector/Source/ClonerEffector/Public/Cloner/Attachments/CEClonerAttachmentRootItem.h, строка 25 · function

```
uint32 GetTypeHash(const FCEClonerAttachmentRootItem & InItem)
```

Возвращает результат GetTypeHash с аргументами InItem.RootActor. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 25–28

```
27 Возвращает GetTypeHash(InItem.RootActor)
```

<a id="sym-861754"></a>

## FCEClonerAttachmentRootItem::operator ==

Plugins/VirtualProduction/ClonerEffector/Source/ClonerEffector/Public/Cloner/Attachments/CEClonerAttachmentRootItem.h, строка 30 · function

```
bool FCEClonerAttachmentRootItem::operator ==(const FCEClonerAttachmentRootItem & InOther) const
```

AST · строки 30–33

```
32 Возвращает RootActor.IsValid() && RootActor.Get() == InOther.RootActor.Get()
```

<a id="sym-861755"></a>

## FCEClonerAttachmentRootItem::Reset

Plugins/VirtualProduction/ClonerEffector/Source/ClonerEffector/Public/Cloner/Attachments/CEClonerAttachmentRootItem.h, строка 35 · function

```
void FCEClonerAttachmentRootItem::Reset()
```

AST · строки 35–41

```
37 Записывает в MergedBakedMesh значение nullptr
38 Ветка препроцессора — #if WITH_EDITORONLY_DATA
39   Вызывает MeshSize.Reset()
```

<a id="sym-861756"></a>

## FCEClonerAttachmentTree::DECLARE_DELEGATE_TwoParams

Plugins/VirtualProduction/ClonerEffector/Source/ClonerEffector/Public/Cloner/Attachments/CEClonerAttachmentTree.h, строка 30 · function

```
FCEClonerAttachmentTree::DECLARE_DELEGATE_TwoParams(FOnAttachmentChanged,AActor *,FCEClonerAttachmentItem &)
```

Границы Ctags · строки 30–35

```
34 Возвращает OnItemAttachedDelegate
```

<a id="sym-861757"></a>

## FCEClonerAttachmentTree::OnItemDetached

Plugins/VirtualProduction/ClonerEffector/Source/ClonerEffector/Public/Cloner/Attachments/CEClonerAttachmentTree.h, строка 37 · function

```
FOnAttachmentChanged::RegistrationType & FCEClonerAttachmentTree::OnItemDetached()
```

Границы Ctags · строки 37–40

```
39 Возвращает OnItemDetachedDelegate
```

<a id="sym-861758"></a>

## FCEClonerAttachmentTree::SetAttachmentRoot

Plugins/VirtualProduction/ClonerEffector/Source/ClonerEffector/Public/Cloner/Attachments/CEClonerAttachmentTree.h, строка 43 · prototype

```
void FCEClonerAttachmentTree::SetAttachmentRoot(AActor * InActor)
```

[Разбор связанной реализации](symbols-0861.md#sym-860974)

Комментарий исходника

```
Sets tree attachment root to scan from
```

<a id="sym-861759"></a>

## FCEClonerAttachmentTree::GetAttachmentRoot

Plugins/VirtualProduction/ClonerEffector/Source/ClonerEffector/Public/Cloner/Attachments/CEClonerAttachmentTree.h, строка 46 · prototype

```
AActor * FCEClonerAttachmentTree::GetAttachmentRoot() const
```

[Разбор связанной реализации](symbols-0861.md#sym-860975)

Комментарий исходника

```
Gets tree attachment root
```

<a id="sym-861760"></a>

## FCEClonerAttachmentTree::SetBehaviorImplementation

Plugins/VirtualProduction/ClonerEffector/Source/ClonerEffector/Public/Cloner/Attachments/CEClonerAttachmentTree.h, строка 49 · prototype

```
void FCEClonerAttachmentTree::SetBehaviorImplementation(const TSharedRef<ICEClonerAttachmentTreeBehavior> & InImplementation)
```

[Разбор связанной реализации](symbols-0861.md#sym-860976)

Комментарий исходника

```
Set the behavior implementation to use
```

<a id="sym-861761"></a>

## FCEClonerAttachmentTree::Cleanup

Plugins/VirtualProduction/ClonerEffector/Source/ClonerEffector/Public/Cloner/Attachments/CEClonerAttachmentTree.h, строка 52 · prototype

```
void FCEClonerAttachmentTree::Cleanup()
```

[Разбор связанной реализации](symbols-0861.md#sym-860978)

Комментарий исходника

```
Performs cleanup before destruction
```

<a id="sym-861762"></a>

## FCEClonerAttachmentTree::MarkAttachmentOutdated

Plugins/VirtualProduction/ClonerEffector/Source/ClonerEffector/Public/Cloner/Attachments/CEClonerAttachmentTree.h, строка 55 · prototype

```
void FCEClonerAttachmentTree::MarkAttachmentOutdated()
```

[Разбор связанной реализации](symbols-0861.md#sym-860980)

Комментарий исходника

```
Marks the tree as outdated to perform an update
```

<a id="sym-861763"></a>

## FCEClonerAttachmentTree::MarkCacheOutdated

Plugins/VirtualProduction/ClonerEffector/Source/ClonerEffector/Public/Cloner/Attachments/CEClonerAttachmentTree.h, строка 58 · prototype

```
void FCEClonerAttachmentTree::MarkCacheOutdated(AActor * InActor)
```

[Разбор связанной реализации](symbols-0861.md#sym-860981)

Комментарий исходника

```
Marks the actor cache as outdated for an update
```

<a id="sym-861764"></a>

## FCEClonerAttachmentTree::UpdateAttachments

Plugins/VirtualProduction/ClonerEffector/Source/ClonerEffector/Public/Cloner/Attachments/CEClonerAttachmentTree.h, строка 64 · prototype

```
bool FCEClonerAttachmentTree::UpdateAttachments(bool bInReset=false)
```

[Разбор связанной реализации](symbols-0861.md#sym-860982)

Комментарий исходника

```
Triggers an update of the attachment tree to detect updated items
If reset is true, clears the attachment tree and rebuilds it otherwise diff update
```

<a id="sym-861765"></a>

## FCEClonerAttachmentTree::FindRootActor

Plugins/VirtualProduction/ClonerEffector/Source/ClonerEffector/Public/Cloner/Attachments/CEClonerAttachmentTree.h, строка 67 · prototype

```
AActor * FCEClonerAttachmentTree::FindRootActor(AActor * InActor)
```

[Разбор связанной реализации](symbols-0861.md#sym-860983)

Комментарий исходника

```
Finds root actor of an actor based on this tree hierarchy by climbing up
```

<a id="sym-861766"></a>

## FCEClonerAttachmentTree::FindRootItem

Plugins/VirtualProduction/ClonerEffector/Source/ClonerEffector/Public/Cloner/Attachments/CEClonerAttachmentTree.h, строка 70 · prototype

```
FCEClonerAttachmentRootItem * FCEClonerAttachmentTree::FindRootItem(AActor * InActor)
```

[Разбор связанной реализации](symbols-0861.md#sym-860984)

Комментарий исходника

```
Finds root item of an actor based on this tree hierarchy by climbing up
```

<a id="sym-861767"></a>

## FCEClonerAttachmentTree::GetRootActors

Plugins/VirtualProduction/ClonerEffector/Source/ClonerEffector/Public/Cloner/Attachments/CEClonerAttachmentTree.h, строка 73 · prototype

```
TArray<AActor * > FCEClonerAttachmentTree::GetRootActors() const
```

[Разбор связанной реализации](symbols-0861.md#sym-860985)

Комментарий исходника

```
Retrieves all root actors from this tree hierarchy
```

<a id="sym-861768"></a>

## FCEClonerAttachmentTree::ForEachAttachment

Plugins/VirtualProduction/ClonerEffector/Source/ClonerEffector/Public/Cloner/Attachments/CEClonerAttachmentTree.h, строка 76 · prototype

```
void FCEClonerAttachmentTree::ForEachAttachment(const TFunctionRef<bool (AActor *,FCEClonerAttachmentItem &)> & InFunctor)
```

[Разбор связанной реализации](symbols-0861.md#sym-860987)

Комментарий исходника

```
Traverses each attachment in tree, stops when false is returned
```

<a id="sym-861769"></a>

## FCEClonerAttachmentTree::DetachItem

Plugins/VirtualProduction/ClonerEffector/Source/ClonerEffector/Public/Cloner/Attachments/CEClonerAttachmentTree.h, строка 79 · prototype

```
void FCEClonerAttachmentTree::DetachItem(AActor * InActor)
```

[Разбор связанной реализации](symbols-0861.md#sym-860988)

Комментарий исходника

```
Detach an item from the tree
```

<a id="sym-861770"></a>

## FCEClonerAttachmentTree::IsCacheAvailable

Plugins/VirtualProduction/ClonerEffector/Source/ClonerEffector/Public/Cloner/Attachments/CEClonerAttachmentTree.h, строка 82 · prototype

```
bool FCEClonerAttachmentTree::IsCacheAvailable(bool bInAllowInvalid=true) const
```

[Разбор связанной реализации](symbols-0861.md#sym-860989)

Комментарий исходника

```
True if all root meshes are valid and usable
```

<a id="sym-861771"></a>

## FCEClonerAttachmentTree::GetAttachments

Plugins/VirtualProduction/ClonerEffector/Source/ClonerEffector/Public/Cloner/Attachments/CEClonerAttachmentTree.h, строка 85 · prototype

```
void FCEClonerAttachmentTree::GetAttachments(AActor * InActor,TArray<const FCEClonerAttachmentItem * > & OutAttachmentItems,bool bInRecurse) const
```

[Разбор связанной реализации](symbols-0861.md#sym-860990)

Комментарий исходника

```
Retrieves all attachments based on an actor
```

<a id="sym-861772"></a>

## FCEClonerAttachmentTree::GetAttachmentBounds

Plugins/VirtualProduction/ClonerEffector/Source/ClonerEffector/Public/Cloner/Attachments/CEClonerAttachmentTree.h, строка 88 · prototype

```
FBox FCEClonerAttachmentTree::GetAttachmentBounds(AActor * InActor,bool bInIncludeChildren) const
```

[Разбор связанной реализации](symbols-0861.md#sym-860991)

Комментарий исходника

```
Get the attachment bounds based on tree hierarchy
```

<a id="sym-861773"></a>

## FCEClonerAttachmentTree::GetRootCachedMeshSize

Plugins/VirtualProduction/ClonerEffector/Source/ClonerEffector/Public/Cloner/Attachments/CEClonerAttachmentTree.h, строка 92 · prototype

```
TOptional<FVector> FCEClonerAttachmentTree::GetRootCachedMeshSize(AActor * InActor) const
```

[Разбор связанной реализации](symbols-0861.md#sym-860992)

Комментарий исходника

```
Get cached size of root mesh, -1,-1,-1 when invalid
```

<a id="sym-861774"></a>

## FCEClonerAttachmentTree::UpdateAttachmentsInternal

Plugins/VirtualProduction/ClonerEffector/Source/ClonerEffector/Public/Cloner/Attachments/CEClonerAttachmentTree.h, строка 116 · prototype

```
bool FCEClonerAttachmentTree::UpdateAttachmentsInternal()
```

[Разбор связанной реализации](symbols-0861.md#sym-860993)

<a id="sym-861775"></a>

## FCEClonerAttachmentTree::UpdateAttachment

Plugins/VirtualProduction/ClonerEffector/Source/ClonerEffector/Public/Cloner/Attachments/CEClonerAttachmentTree.h, строка 117 · prototype

```
void FCEClonerAttachmentTree::UpdateAttachment(AActor * InActor,AActor * InParent,const FTransform & InActorTransform)
```

[Разбор связанной реализации](symbols-0861.md#sym-860994)

<a id="sym-861776"></a>

## FCEClonerAttachmentTree::DetachItem

Plugins/VirtualProduction/ClonerEffector/Source/ClonerEffector/Public/Cloner/Attachments/CEClonerAttachmentTree.h, строка 118 · prototype

```
void FCEClonerAttachmentTree::DetachItem(FCEClonerAttachmentItem & InItem)
```

[Разбор связанной реализации](symbols-0861.md#sym-860996)

<a id="sym-861777"></a>

## FCEClonerAttachmentTree::Reset

Plugins/VirtualProduction/ClonerEffector/Source/ClonerEffector/Public/Cloner/Attachments/CEClonerAttachmentTree.h, строка 121 · prototype

```
void FCEClonerAttachmentTree::Reset()
```

[Разбор связанной реализации](symbols-0861.md#sym-860979)

Комментарий исходника

```
Clears the whole tree
```

<a id="sym-861778"></a>

## ICEClonerAttachmentTreeBehavior::~ICEClonerAttachmentTreeBehavior

Plugins/VirtualProduction/ClonerEffector/Source/ClonerEffector/Public/Cloner/Attachments/CEClonerAttachmentTreeBehavior.h, строка 18 · prototype

```
ICEClonerAttachmentTreeBehavior::~ICEClonerAttachmentTreeBehavior()
```

Явное объявление · строки 18–18

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-861779"></a>

## ICEClonerAttachmentTreeBehavior::OnActivation

Plugins/VirtualProduction/ClonerEffector/Source/ClonerEffector/Public/Cloner/Attachments/CEClonerAttachmentTreeBehavior.h, строка 21 · prototype

```
void ICEClonerAttachmentTreeBehavior::OnActivation(FCEClonerAttachmentTree & InTree)
```

Явное объявление · строки 21–21

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-861780"></a>

## ICEClonerAttachmentTreeBehavior::OnDeactivation

Plugins/VirtualProduction/ClonerEffector/Source/ClonerEffector/Public/Cloner/Attachments/CEClonerAttachmentTreeBehavior.h, строка 24 · prototype

```
void ICEClonerAttachmentTreeBehavior::OnDeactivation(FCEClonerAttachmentTree & InTree)
```

Явное объявление · строки 24–24

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-861781"></a>

## ICEClonerAttachmentTreeBehavior::GetOrderedChildrenActors

Plugins/VirtualProduction/ClonerEffector/Source/ClonerEffector/Public/Cloner/Attachments/CEClonerAttachmentTreeBehavior.h, строка 27 · prototype

```
void ICEClonerAttachmentTreeBehavior::GetOrderedChildrenActors(FCEClonerAttachmentTree & InTree,AActor * InActor,TArray<AActor * > & OutChildren) const
```

Явное объявление · строки 27–27

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-861782"></a>

## ICEClonerAttachmentTreeBehavior::InvalidateMesh

Plugins/VirtualProduction/ClonerEffector/Source/ClonerEffector/Public/Cloner/Attachments/CEClonerAttachmentTreeBehavior.h, строка 30 · prototype

```
void ICEClonerAttachmentTreeBehavior::InvalidateMesh(FCEClonerAttachmentTree & InTree,AActor * InActor)
```

Явное объявление · строки 30–30

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-861783"></a>

## ICEClonerAttachmentTreeBehavior::UpdateMesh

Plugins/VirtualProduction/ClonerEffector/Source/ClonerEffector/Public/Cloner/Attachments/CEClonerAttachmentTreeBehavior.h, строка 33 · prototype

```
void ICEClonerAttachmentTreeBehavior::UpdateMesh(FCEClonerAttachmentTree & InTree,AActor * InActor)
```

Явное объявление · строки 33–33

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-861784"></a>

## ICEClonerAttachmentTreeBehavior::OnItemAttached

Plugins/VirtualProduction/ClonerEffector/Source/ClonerEffector/Public/Cloner/Attachments/CEClonerAttachmentTreeBehavior.h, строка 36 · prototype

```
void ICEClonerAttachmentTreeBehavior::OnItemAttached(FCEClonerAttachmentTree & InTree,FCEClonerAttachmentItem & InItem)
```

Явное объявление · строки 36–36

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-861785"></a>

## ICEClonerAttachmentTreeBehavior::OnItemDetached

Plugins/VirtualProduction/ClonerEffector/Source/ClonerEffector/Public/Cloner/Attachments/CEClonerAttachmentTreeBehavior.h, строка 39 · prototype

```
void ICEClonerAttachmentTreeBehavior::OnItemDetached(FCEClonerAttachmentTree & InTree,FCEClonerAttachmentItem & InItem)
```

Явное объявление · строки 39–39

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-861786"></a>

## FCEClonerAttachmentGroupBehavior::OnActivation

Plugins/VirtualProduction/ClonerEffector/Source/ClonerEffector/Public/Cloner/Attachments/CEClonerAttachmentTreeBehavior.h, строка 47 · prototype

```
void FCEClonerAttachmentGroupBehavior::OnActivation(FCEClonerAttachmentTree & InTree)
```

[Разбор связанной реализации](symbols-0861.md#sym-860997)

Комментарий исходника

```
~ Begin ICEClonerAttachmentImplementation
```

<a id="sym-861787"></a>

## FCEClonerAttachmentGroupBehavior::OnDeactivation

Plugins/VirtualProduction/ClonerEffector/Source/ClonerEffector/Public/Cloner/Attachments/CEClonerAttachmentTreeBehavior.h, строка 48 · prototype

```
void FCEClonerAttachmentGroupBehavior::OnDeactivation(FCEClonerAttachmentTree & InTree)
```

[Разбор связанной реализации](symbols-0862.md#sym-861005)

<a id="sym-861788"></a>

## FCEClonerAttachmentGroupBehavior::GetOrderedChildrenActors

Plugins/VirtualProduction/ClonerEffector/Source/ClonerEffector/Public/Cloner/Attachments/CEClonerAttachmentTreeBehavior.h, строка 49 · prototype

```
void FCEClonerAttachmentGroupBehavior::GetOrderedChildrenActors(FCEClonerAttachmentTree & InTree,AActor * InActor,TArray<AActor * > & OutChildren) const
```

[Разбор связанной реализации](symbols-0862.md#sym-861006)

<a id="sym-861789"></a>

## FCEClonerAttachmentGroupBehavior::InvalidateMesh

Plugins/VirtualProduction/ClonerEffector/Source/ClonerEffector/Public/Cloner/Attachments/CEClonerAttachmentTreeBehavior.h, строка 50 · prototype

```
void FCEClonerAttachmentGroupBehavior::InvalidateMesh(FCEClonerAttachmentTree & InTree,AActor * InActor)
```

[Разбор связанной реализации](symbols-0862.md#sym-861008)

<a id="sym-861790"></a>

## FCEClonerAttachmentGroupBehavior::OnItemAttached

Plugins/VirtualProduction/ClonerEffector/Source/ClonerEffector/Public/Cloner/Attachments/CEClonerAttachmentTreeBehavior.h, строка 51 · prototype

```
void FCEClonerAttachmentGroupBehavior::OnItemAttached(FCEClonerAttachmentTree & InTree,FCEClonerAttachmentItem & InItem)
```

[Разбор связанной реализации](symbols-0862.md#sym-861009)

<a id="sym-861791"></a>

## FCEClonerAttachmentGroupBehavior::OnItemDetached

Plugins/VirtualProduction/ClonerEffector/Source/ClonerEffector/Public/Cloner/Attachments/CEClonerAttachmentTreeBehavior.h, строка 52 · prototype

```
void FCEClonerAttachmentGroupBehavior::OnItemDetached(FCEClonerAttachmentTree & InTree,FCEClonerAttachmentItem & InItem)
```

[Разбор связанной реализации](symbols-0862.md#sym-861011)

<a id="sym-861792"></a>

## FCEClonerAttachmentGroupBehavior::UpdateMesh

Plugins/VirtualProduction/ClonerEffector/Source/ClonerEffector/Public/Cloner/Attachments/CEClonerAttachmentTreeBehavior.h, строка 53 · prototype

```
void FCEClonerAttachmentGroupBehavior::UpdateMesh(FCEClonerAttachmentTree & InTree,AActor * InActor)
```

[Разбор связанной реализации](symbols-0862.md#sym-861012)

<a id="sym-861793"></a>

## FCEClonerAttachmentGroupBehavior::BindActorDelegates

Plugins/VirtualProduction/ClonerEffector/Source/ClonerEffector/Public/Cloner/Attachments/CEClonerAttachmentTreeBehavior.h, строка 56 · prototype

```
void FCEClonerAttachmentGroupBehavior::BindActorDelegates(FCEClonerAttachmentTree & InTree,AActor * InActor)
```

[Разбор связанной реализации](symbols-0862.md#sym-861016)

<a id="sym-861794"></a>

## FCEClonerAttachmentGroupBehavior::UnbindActorDelegates

Plugins/VirtualProduction/ClonerEffector/Source/ClonerEffector/Public/Cloner/Attachments/CEClonerAttachmentTreeBehavior.h, строка 57 · prototype

```
void FCEClonerAttachmentGroupBehavior::UnbindActorDelegates(FCEClonerAttachmentTree & InTree,AActor * InActor)
```

[Разбор связанной реализации](symbols-0862.md#sym-861020)

<a id="sym-861795"></a>

## FCEClonerAttachmentGroupBehavior::OnComponentTransformed

Plugins/VirtualProduction/ClonerEffector/Source/ClonerEffector/Public/Cloner/Attachments/CEClonerAttachmentTreeBehavior.h, строка 60 · prototype

```
void FCEClonerAttachmentGroupBehavior::OnComponentTransformed(FCEClonerAttachmentTree & InTree,USceneComponent * InComponent,EUpdateTransformFlags InFlags,ETeleportType InTeleport)
```

[Разбор связанной реализации](symbols-0862.md#sym-861021)

Комментарий исходника

```
Called when the transform state of a cloned component changes
```

<a id="sym-861796"></a>

## FCEClonerAttachmentGroupBehavior::OnWorldActorDestroyed

Plugins/VirtualProduction/ClonerEffector/Source/ClonerEffector/Public/Cloner/Attachments/CEClonerAttachmentTreeBehavior.h, строка 63 · prototype

```
void FCEClonerAttachmentGroupBehavior::OnWorldActorDestroyed(FCEClonerAttachmentTree & InTree,AActor * InActor)
```

[Разбор связанной реализации](symbols-0862.md#sym-861022)

Комментарий исходника

```
Called when an actor in the world is destroyed
```

<a id="sym-861797"></a>

## FCEClonerAttachmentGroupBehavior::OnMeshChanged

Plugins/VirtualProduction/ClonerEffector/Source/ClonerEffector/Public/Cloner/Attachments/CEClonerAttachmentTreeBehavior.h, строка 67 · prototype

```
void FCEClonerAttachmentGroupBehavior::OnMeshChanged(FCEClonerAttachmentTree & InTree,AActor * InActor)
```

[Разбор связанной реализации](symbols-0862.md#sym-861023)

Комментарий исходника

```
Called when a mesh has changed in any cloned actors
```

<a id="sym-861798"></a>

## FCEClonerAttachmentGroupBehavior::OnRenderStateDirty

Plugins/VirtualProduction/ClonerEffector/Source/ClonerEffector/Public/Cloner/Attachments/CEClonerAttachmentTreeBehavior.h, строка 70 · prototype

```
void FCEClonerAttachmentGroupBehavior::OnRenderStateDirty(FCEClonerAttachmentTree & InTree,UActorComponent & InComponent)
```

[Разбор связанной реализации](symbols-0862.md#sym-861024)

Комментарий исходника

```
Called when the render state of a cloned component changes
```

<a id="sym-861799"></a>

## FCEClonerAttachmentGroupBehavior::OnLevelHierarchyChanged

Plugins/VirtualProduction/ClonerEffector/Source/ClonerEffector/Public/Cloner/Attachments/CEClonerAttachmentTreeBehavior.h, строка 73 · prototype

```
void FCEClonerAttachmentGroupBehavior::OnLevelHierarchyChanged(FCEClonerAttachmentTree & InTree,AActor * InActor)
```

[Разбор связанной реализации](symbols-0862.md#sym-861025)

Комментарий исходника

```
Called when a level actor hierarchy changes
```

<a id="sym-861800"></a>

## FCEClonerAttachmentGroupBehavior::OnCheckMaterialChanged

Plugins/VirtualProduction/ClonerEffector/Source/ClonerEffector/Public/Cloner/Attachments/CEClonerAttachmentTreeBehavior.h, строка 77 · prototype

```
void FCEClonerAttachmentGroupBehavior::OnCheckMaterialChanged(FCEClonerAttachmentTree & InTree,UObject * InObject)
```

[Разбор связанной реализации](symbols-0862.md#sym-861026)

Комментарий исходника

```
Called when material is done compiling and when property is changed to test whether material have changed
```

<a id="sym-861801"></a>

## FCEClonerAttachmentGroupBehavior::RefreshBakedMeshRootMaterials

Plugins/VirtualProduction/ClonerEffector/Source/ClonerEffector/Public/Cloner/Attachments/CEClonerAttachmentTreeBehavior.h, строка 80 · prototype

```
void FCEClonerAttachmentGroupBehavior::RefreshBakedMeshRootMaterials(FCEClonerAttachmentTree & InTree,AActor * InActor)
```

[Разбор связанной реализации](symbols-0862.md#sym-861027)

Комментарий исходника

```
Called to update all materials of a root actor baked mesh
```

<a id="sym-861802"></a>

## FCEClonerAttachmentFlatBehavior::GetOrderedChildrenActors

Plugins/VirtualProduction/ClonerEffector/Source/ClonerEffector/Public/Cloner/Attachments/CEClonerAttachmentTreeBehavior.h, строка 89 · prototype

```
void FCEClonerAttachmentFlatBehavior::GetOrderedChildrenActors(FCEClonerAttachmentTree & InTree,AActor * InActor,TArray<AActor * > & OutChildren) const
```

[Разбор связанной реализации](symbols-0862.md#sym-861013)

Комментарий исходника

```
~ Begin ICEClonerAttachmentImplementation
```

<a id="sym-861803"></a>

## ICEClonerSceneTreeCustomResolver::DECLARE_MULTICAST_DELEGATE_OneParam

Plugins/VirtualProduction/ClonerEffector/Source/ClonerEffector/Public/Cloner/Attachments/CEClonerSceneTreeCustomResolver.h, строка 17 · prototype

```
ICEClonerSceneTreeCustomResolver::DECLARE_MULTICAST_DELEGATE_OneParam(FOnActorHierarchyChanged,AActor *)
```

Явное объявление · строки 17–17

```
Объявляет многоадресный делегат. Аргументы объявления — (FOnActorHierarchyChanged,AActor *). Вызов макроса создаёт тип; выполнение привязанных обработчиков происходит при обращении к экземпляру делегата.
Source/Runtime/Core/Public/Delegates/DelegateCombinations.h:49  UE_PRIVATE_DECLARE_MULTICAST_DELEGATE(DelegateName, void(Param1Type))
```

<a id="sym-861804"></a>

## ICEClonerSceneTreeCustomResolver::Activate

Plugins/VirtualProduction/ClonerEffector/Source/ClonerEffector/Public/Cloner/Attachments/CEClonerSceneTreeCustomResolver.h, строка 19 · prototype

```
void ICEClonerSceneTreeCustomResolver::Activate()
```

Явное объявление · строки 19–19

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-861805"></a>

## ICEClonerSceneTreeCustomResolver::Deactivate

Plugins/VirtualProduction/ClonerEffector/Source/ClonerEffector/Public/Cloner/Attachments/CEClonerSceneTreeCustomResolver.h, строка 20 · prototype

```
void ICEClonerSceneTreeCustomResolver::Deactivate()
```

Явное объявление · строки 20–20

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-861806"></a>

## ICEClonerSceneTreeCustomResolver::GetDirectChildrenActor

Plugins/VirtualProduction/ClonerEffector/Source/ClonerEffector/Public/Cloner/Attachments/CEClonerSceneTreeCustomResolver.h, строка 21 · prototype

```
bool ICEClonerSceneTreeCustomResolver::GetDirectChildrenActor(AActor * InActor,TArray<AActor * > & OutActors) const
```

Явное объявление · строки 21–21

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-861807"></a>

## ICEClonerSceneTreeCustomResolver::OnActorHierarchyChanged

Plugins/VirtualProduction/ClonerEffector/Source/ClonerEffector/Public/Cloner/Attachments/CEClonerSceneTreeCustomResolver.h, строка 22 · prototype

```
FOnActorHierarchyChanged::RegistrationType & ICEClonerSceneTreeCustomResolver::OnActorHierarchyChanged()
```

Явное объявление · строки 22–22

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-861808"></a>

## ACEClonerActor::ACEClonerActor

Plugins/VirtualProduction/ClonerEffector/Source/ClonerEffector/Public/Cloner/CEClonerActor.h, строка 31 · prototype

```
ACEClonerActor::ACEClonerActor()
```

[Разбор связанной реализации](symbols-0862.md#sym-861028)

<a id="sym-861809"></a>

## ACEClonerActor::GetClonerComponent

Plugins/VirtualProduction/ClonerEffector/Source/ClonerEffector/Public/Cloner/CEClonerActor.h, строка 34 · function

```
UCEClonerComponent * ACEClonerActor::GetClonerComponent() const
```

AST · строки 34–37

```
36 Возвращает ClonerComponent
```

<a id="sym-861810"></a>

## ACEClonerActor::SpawnDefaultActorAttached

Plugins/VirtualProduction/ClonerEffector/Source/ClonerEffector/Public/Cloner/CEClonerActor.h, строка 41 · prototype

```
void ACEClonerActor::SpawnDefaultActorAttached()
```

[Разбор связанной реализации](symbols-0862.md#sym-861029)

Комментарий исходника

```
Sets whether to spawn and attach a default actor on creation. Only available in editor engine
```

<a id="sym-861811"></a>

## ACEClonerActor::Serialize

Plugins/VirtualProduction/ClonerEffector/Source/ClonerEffector/Public/Cloner/CEClonerActor.h, строка 46 · prototype

```
void ACEClonerActor::Serialize(FArchive & InArchive)
```

[Разбор связанной реализации](symbols-0862.md#sym-861030)

Комментарий исходника

```
~ Begin UObject
```

<a id="sym-861812"></a>

## ACEClonerActor::PostLoad

Plugins/VirtualProduction/ClonerEffector/Source/ClonerEffector/Public/Cloner/CEClonerActor.h, строка 47 · prototype

```
void ACEClonerActor::PostLoad()
```

[Разбор связанной реализации](symbols-0862.md#sym-861032)

<a id="sym-861813"></a>

## ACEClonerActor::GetDefaultActorLabel

Plugins/VirtualProduction/ClonerEffector/Source/ClonerEffector/Public/Cloner/CEClonerActor.h, строка 52 · prototype

```
FString ACEClonerActor::GetDefaultActorLabel() const
```

[Разбор связанной реализации](symbols-0862.md#sym-861031)

<a id="sym-861814"></a>

## ACEClonerActor::MigrateDeprecatedProperties

Plugins/VirtualProduction/ClonerEffector/Source/ClonerEffector/Public/Cloner/CEClonerActor.h, строка 57 · prototype

```
void ACEClonerActor::MigrateDeprecatedProperties()
```

[Разбор связанной реализации](symbols-0862.md#sym-861033)

<a id="sym-861815"></a>

## ACEClonerActor::OnEditorSelectionChanged

Plugins/VirtualProduction/ClonerEffector/Source/ClonerEffector/Public/Cloner/CEClonerActor.h, строка 61 · prototype

```
void ACEClonerActor::OnEditorSelectionChanged(UObject * InSelection)
```

[Разбор связанной реализации](symbols-0862.md#sym-861034)

Комментарий исходника

```
Hide outline selection when this cloner only is selected in viewport
```

<a id="sym-861816"></a>

## UCEClonerComponent::GetActiveExtensionsPropertyName

Plugins/VirtualProduction/ClonerEffector/Source/ClonerEffector/Public/Cloner/CEClonerComponent.h, строка 39 · prototype

```
FName UCEClonerComponent::GetActiveExtensionsPropertyName()
```

[Разбор связанной реализации](symbols-0862.md#sym-861048)

<a id="sym-861817"></a>

## UCEClonerComponent::GetActiveLayoutPropertyName

Plugins/VirtualProduction/ClonerEffector/Source/ClonerEffector/Public/Cloner/CEClonerComponent.h, строка 41 · prototype

```
FName UCEClonerComponent::GetActiveLayoutPropertyName()
```

[Разбор связанной реализации](symbols-0862.md#sym-861049)

<a id="sym-861818"></a>

## UCEClonerComponent::GetLayoutNamePropertyName

Plugins/VirtualProduction/ClonerEffector/Source/ClonerEffector/Public/Cloner/CEClonerComponent.h, строка 43 · prototype

```
FName UCEClonerComponent::GetLayoutNamePropertyName()
```

[Разбор связанной реализации](symbols-0862.md#sym-861050)

<a id="sym-861819"></a>

## UCEClonerComponent::OnClonerMeshUpdated

Plugins/VirtualProduction/ClonerEffector/Source/ClonerEffector/Public/Cloner/CEClonerComponent.h, строка 46 · function

```
FOnClonerMeshUpdated::RegistrationType & UCEClonerComponent::OnClonerMeshUpdated()
```

Границы Ctags · строки 46–49

```
48 Возвращает OnClonerMeshUpdatedDelegate
```

<a id="sym-861820"></a>

## UCEClonerComponent::OnClonerLayoutLoaded

Plugins/VirtualProduction/ClonerEffector/Source/ClonerEffector/Public/Cloner/CEClonerComponent.h, строка 51 · function

```
FOnClonerLayoutLoaded::RegistrationType & UCEClonerComponent::OnClonerLayoutLoaded()
```

Границы Ctags · строки 51–54

```
53 Возвращает OnClonerLayoutLoadedDelegate
```

<a id="sym-861821"></a>

## UCEClonerComponent::OnClonerInitialized

Plugins/VirtualProduction/ClonerEffector/Source/ClonerEffector/Public/Cloner/CEClonerComponent.h, строка 56 · function

```
FOnClonerInitialized::RegistrationType & UCEClonerComponent::OnClonerInitialized()
```

Границы Ctags · строки 56–59

```
58 Возвращает OnClonerInitializedDelegate
```

<a id="sym-861822"></a>

## UCEClonerComponent::OnClonerActorAttached

Plugins/VirtualProduction/ClonerEffector/Source/ClonerEffector/Public/Cloner/CEClonerComponent.h, строка 61 · function

```
FOnClonerAttachmentChanged::RegistrationType & UCEClonerComponent::OnClonerActorAttached()
```

Границы Ctags · строки 61–64

```
63 Возвращает OnClonerActorAttachedDelegate
```

<a id="sym-861823"></a>

## UCEClonerComponent::OnClonerActorDetached

Plugins/VirtualProduction/ClonerEffector/Source/ClonerEffector/Public/Cloner/CEClonerComponent.h, строка 66 · function

```
FOnClonerAttachmentChanged::RegistrationType & UCEClonerComponent::OnClonerActorDetached()
```

Границы Ctags · строки 66–69

```
68 Возвращает OnClonerActorDetachedDelegate
```

<a id="sym-861824"></a>

## UCEClonerComponent::UCEClonerComponent

Plugins/VirtualProduction/ClonerEffector/Source/ClonerEffector/Public/Cloner/CEClonerComponent.h, строка 71 · prototype

```
UCEClonerComponent::UCEClonerComponent()
```

[Разбор связанной реализации](symbols-0862.md#sym-861036)

<a id="sym-861825"></a>

## UCEClonerComponent::SetEnabled

Plugins/VirtualProduction/ClonerEffector/Source/ClonerEffector/Public/Cloner/CEClonerComponent.h, строка 74 · prototype

```
void UCEClonerComponent::SetEnabled(bool bInEnable)
```

[Разбор связанной реализации](symbols-0862.md#sym-861064)

<a id="sym-861826"></a>

## UCEClonerComponent::GetEnabled

Plugins/VirtualProduction/ClonerEffector/Source/ClonerEffector/Public/Cloner/CEClonerComponent.h, строка 77 · function

```
bool UCEClonerComponent::GetEnabled() const
```

AST · строки 77–80

```
79 Возвращает bEnabled
```

<a id="sym-861827"></a>

## UCEClonerComponent::SetSeed

Plugins/VirtualProduction/ClonerEffector/Source/ClonerEffector/Public/Cloner/CEClonerComponent.h, строка 83 · prototype

```
void UCEClonerComponent::SetSeed(int32 InSeed)
```

[Разбор связанной реализации](symbols-0862.md#sym-861065)

<a id="sym-861828"></a>

## UCEClonerComponent::GetSeed

Plugins/VirtualProduction/ClonerEffector/Source/ClonerEffector/Public/Cloner/CEClonerComponent.h, строка 86 · function

```
int32 UCEClonerComponent::GetSeed() const
```

AST · строки 86–89

```
88 Возвращает Seed
```

<a id="sym-861829"></a>

## UCEClonerComponent::SetColor

Plugins/VirtualProduction/ClonerEffector/Source/ClonerEffector/Public/Cloner/CEClonerComponent.h, строка 92 · prototype

```
void UCEClonerComponent::SetColor(const FLinearColor & InColor)
```

[Разбор связанной реализации](symbols-0862.md#sym-861066)

<a id="sym-861830"></a>

## UCEClonerComponent::GetColor

Plugins/VirtualProduction/ClonerEffector/Source/ClonerEffector/Public/Cloner/CEClonerComponent.h, строка 95 · function

```
const FLinearColor & UCEClonerComponent::GetColor() const
```

Границы Ctags · строки 95–98

```
97 Возвращает Color
```

<a id="sym-861831"></a>

## UCEClonerComponent::SetGlobalScale

Plugins/VirtualProduction/ClonerEffector/Source/ClonerEffector/Public/Cloner/CEClonerComponent.h, строка 101 · prototype

```
void UCEClonerComponent::SetGlobalScale(const FVector & InScale)
```

[Разбор связанной реализации](symbols-0862.md#sym-861067)

<a id="sym-861832"></a>

## UCEClonerComponent::GetGlobalScale

Plugins/VirtualProduction/ClonerEffector/Source/ClonerEffector/Public/Cloner/CEClonerComponent.h, строка 104 · function

```
const FVector & UCEClonerComponent::GetGlobalScale() const
```

Границы Ctags · строки 104–107

```
106 Возвращает GlobalScale
```

<a id="sym-861833"></a>

## UCEClonerComponent::SetGlobalRotation

Plugins/VirtualProduction/ClonerEffector/Source/ClonerEffector/Public/Cloner/CEClonerComponent.h, строка 110 · prototype

```
void UCEClonerComponent::SetGlobalRotation(const FRotator & InRotation)
```

[Разбор связанной реализации](symbols-0862.md#sym-861068)

<a id="sym-861834"></a>

## UCEClonerComponent::GetGlobalRotation

Plugins/VirtualProduction/ClonerEffector/Source/ClonerEffector/Public/Cloner/CEClonerComponent.h, строка 113 · function

```
const FRotator & UCEClonerComponent::GetGlobalRotation() const
```

Границы Ctags · строки 113–116

```
115 Возвращает GlobalRotation
```

<a id="sym-861835"></a>

## UCEClonerComponent::SetLayoutName

Plugins/VirtualProduction/ClonerEffector/Source/ClonerEffector/Public/Cloner/CEClonerComponent.h, строка 119 · prototype

```
void UCEClonerComponent::SetLayoutName(FName InLayoutName)
```

[Разбор связанной реализации](symbols-0862.md#sym-861069)

<a id="sym-861836"></a>

## UCEClonerComponent::GetLayoutName

Plugins/VirtualProduction/ClonerEffector/Source/ClonerEffector/Public/Cloner/CEClonerComponent.h, строка 122 · function

```
FName UCEClonerComponent::GetLayoutName() const
```

AST · строки 122–125

```
124 Возвращает LayoutName
```

<a id="sym-861837"></a>

## UCEClonerComponent::SetLayoutClass

Plugins/VirtualProduction/ClonerEffector/Source/ClonerEffector/Public/Cloner/CEClonerComponent.h, строка 128 · prototype

```
void UCEClonerComponent::SetLayoutClass(TSubclassOf<UCEClonerLayoutBase> InLayoutClass)
```

[Разбор связанной реализации](symbols-0862.md#sym-861070)

<a id="sym-861838"></a>

## UCEClonerComponent::GetLayoutClass

Plugins/VirtualProduction/ClonerEffector/Source/ClonerEffector/Public/Cloner/CEClonerComponent.h, строка 131 · prototype

```
TSubclassOf<UCEClonerLayoutBase> UCEClonerComponent::GetLayoutClass() const
```

[Разбор связанной реализации](symbols-0862.md#sym-861071)

<a id="sym-861839"></a>

## UCEClonerComponent::GetActiveLayout

Plugins/VirtualProduction/ClonerEffector/Source/ClonerEffector/Public/Cloner/CEClonerComponent.h, строка 134 · function

```
UCEClonerLayoutBase * UCEClonerComponent::GetActiveLayout() const
```

AST · строки 134–137

```
136 Возвращает ActiveLayout
```

<a id="sym-861840"></a>

## UCEClonerComponent::IsActiveLayout

Plugins/VirtualProduction/ClonerEffector/Source/ClonerEffector/Public/Cloner/CEClonerComponent.h, строка 142 · function

```
bool UCEClonerComponent::IsActiveLayout() const
```

AST · строки 142–150

```
144 Если (const UCEClonerLayoutBase* CurrentLayout = GetActiveLayout())
146   Возвращает CurrentLayout->GetClass() == InLayoutClass::StaticClass()
149 Возвращает false
```

<a id="sym-861841"></a>

## UCEClonerComponent::GetActiveLayout

Plugins/VirtualProduction/ClonerEffector/Source/ClonerEffector/Public/Cloner/CEClonerComponent.h, строка 155 · function

```
InLayoutClass * UCEClonerComponent::GetActiveLayout() const
```

AST · строки 155–158

```
157 Возвращает Cast<InLayoutClass>(GetActiveLayout())
```

<a id="sym-861842"></a>

## UCEClonerComponent::SetTreeBehaviorName

Plugins/VirtualProduction/ClonerEffector/Source/ClonerEffector/Public/Cloner/CEClonerComponent.h, строка 162 · prototype

```
void UCEClonerComponent::SetTreeBehaviorName(FName InBehaviorName)
```

[Разбор связанной реализации](symbols-0862.md#sym-861072)

<a id="sym-861843"></a>

## UCEClonerComponent::GetTreeBehaviorName

Plugins/VirtualProduction/ClonerEffector/Source/ClonerEffector/Public/Cloner/CEClonerComponent.h, строка 165 · function

```
FName UCEClonerComponent::GetTreeBehaviorName() const
```

AST · строки 165–168

```
167 Возвращает TreeBehaviorName
```

<a id="sym-861844"></a>

## UCEClonerComponent::SetVisualizerSpriteVisible

Plugins/VirtualProduction/ClonerEffector/Source/ClonerEffector/Public/Cloner/CEClonerComponent.h, строка 171 · prototype

```
void UCEClonerComponent::SetVisualizerSpriteVisible(bool bInVisible)
```

[Разбор связанной реализации](symbols-0862.md#sym-861073)

<a id="sym-861845"></a>

## UCEClonerComponent::GetVisualizerSpriteVisible

Plugins/VirtualProduction/ClonerEffector/Source/ClonerEffector/Public/Cloner/CEClonerComponent.h, строка 174 · function

```
bool UCEClonerComponent::GetVisualizerSpriteVisible() const
```

AST · строки 174–177

```
176 Возвращает bVisualizerSpriteVisible
```

<a id="sym-861846"></a>

## UCEClonerComponent::GetMeshCount

Plugins/VirtualProduction/ClonerEffector/Source/ClonerEffector/Public/Cloner/CEClonerComponent.h, строка 182 · prototype

```
int32 UCEClonerComponent::GetMeshCount() const
```

[Разбор связанной реализации](symbols-0862.md#sym-861074)

Комментарий исходника

```
Returns the number of meshes this cloner currently handles
```

<a id="sym-861847"></a>

## UCEClonerComponent::GetAttachmentCount

Plugins/VirtualProduction/ClonerEffector/Source/ClonerEffector/Public/Cloner/CEClonerComponent.h, строка 186 · prototype

```
int32 UCEClonerComponent::GetAttachmentCount() const
```

[Разбор связанной реализации](symbols-0862.md#sym-861075)

Комментарий исходника

```
Returns the number of root attachment currently on this cloner
```

<a id="sym-861848"></a>

## UCEClonerComponent::ForceUpdateCloner

Plugins/VirtualProduction/ClonerEffector/Source/ClonerEffector/Public/Cloner/CEClonerComponent.h, строка 191 · prototype

```
void UCEClonerComponent::ForceUpdateCloner()
```

[Разбор связанной реализации](symbols-0862.md#sym-861076)

Комментарий исходника

```
This will force an update of the cloner attachment tree
```

<a id="sym-861849"></a>

## UCEClonerComponent::OpenClonerSettings

Plugins/VirtualProduction/ClonerEffector/Source/ClonerEffector/Public/Cloner/CEClonerComponent.h, строка 195 · prototype

```
void UCEClonerComponent::OpenClonerSettings()
```

[Разбор связанной реализации](symbols-0862.md#sym-861077)

Комментарий исходника

```
Open project settings for cloner
```

<a id="sym-861850"></a>

## UCEClonerComponent::CreateDefaultActorAttached

Plugins/VirtualProduction/ClonerEffector/Source/ClonerEffector/Public/Cloner/CEClonerComponent.h, строка 199 · prototype

```
void UCEClonerComponent::CreateDefaultActorAttached()
```

[Разбор связанной реализации](symbols-0862.md#sym-861078)

Комментарий исходника

```
This will create a new default actor attached to this cloner if nothing is attached to this cloner
```

<a id="sym-861851"></a>

## UCEClonerComponent::ConvertToStaticMesh

Plugins/VirtualProduction/ClonerEffector/Source/ClonerEffector/Public/Cloner/CEClonerComponent.h, строка 203 · prototype

```
void UCEClonerComponent::ConvertToStaticMesh()
```

[Разбор связанной реализации](symbols-0862.md#sym-861079)

Комментарий исходника

```
Converts the cloner simulation into a single static mesh, this is a heavy operation
```

<a id="sym-861852"></a>

## UCEClonerComponent::ConvertToDynamicMesh

Plugins/VirtualProduction/ClonerEffector/Source/ClonerEffector/Public/Cloner/CEClonerComponent.h, строка 207 · prototype

```
void UCEClonerComponent::ConvertToDynamicMesh()
```

[Разбор связанной реализации](symbols-0862.md#sym-861080)

Комментарий исходника

```
Converts the cloner simulation into a single dynamic mesh, this is a heavy operation
```

<a id="sym-861853"></a>

## UCEClonerComponent::ConvertToStaticMeshes

Plugins/VirtualProduction/ClonerEffector/Source/ClonerEffector/Public/Cloner/CEClonerComponent.h, строка 211 · prototype

```
void UCEClonerComponent::ConvertToStaticMeshes()
```

[Разбор связанной реализации](symbols-0862.md#sym-861081)

Комментарий исходника

```
Converts the cloner simulation into static meshes, this is a heavy operation
```

<a id="sym-861854"></a>

## UCEClonerComponent::ConvertToDynamicMeshes

Plugins/VirtualProduction/ClonerEffector/Source/ClonerEffector/Public/Cloner/CEClonerComponent.h, строка 215 · prototype

```
void UCEClonerComponent::ConvertToDynamicMeshes()
```

[Разбор связанной реализации](symbols-0862.md#sym-861082)

Комментарий исходника

```
Converts the cloner simulation into dynamic meshes, this is a heavy operation
```

<a id="sym-861855"></a>

## UCEClonerComponent::ConvertToInstancedStaticMeshes

Plugins/VirtualProduction/ClonerEffector/Source/ClonerEffector/Public/Cloner/CEClonerComponent.h, строка 219 · prototype

```
void UCEClonerComponent::ConvertToInstancedStaticMeshes()
```

[Разбор связанной реализации](symbols-0862.md#sym-861083)

Комментарий исходника

```
Converts the cloner simulation into instanced static meshes, this is a heavy operation
```

<a id="sym-861856"></a>

## UCEClonerComponent::RequestClonerUpdate

Plugins/VirtualProduction/ClonerEffector/Source/ClonerEffector/Public/Cloner/CEClonerComponent.h, строка 223 · prototype

```
void UCEClonerComponent::RequestClonerUpdate(bool bInImmediate=false)
```

[Разбор связанной реализации](symbols-0862.md#sym-861084)

Комментарий исходника

```
Will force a system update to refresh user parameters
```

<a id="sym-861857"></a>

## UCEClonerComponent::RefreshClonerMeshes

Plugins/VirtualProduction/ClonerEffector/Source/ClonerEffector/Public/Cloner/CEClonerComponent.h, строка 226 · prototype

```
void UCEClonerComponent::RefreshClonerMeshes()
```

[Разбор связанной реализации](symbols-0862.md#sym-861104)

Комментарий исходника

```
Forces a refresh of the meshes used
```

<a id="sym-861858"></a>

## UCEClonerComponent::GetExtension

Plugins/VirtualProduction/ClonerEffector/Source/ClonerEffector/Public/Cloner/CEClonerComponent.h, строка 229 · function

```
InExtensionClass * UCEClonerComponent::GetExtension() const
```

AST · строки 229–232

```
231 Возвращает Cast<InExtensionClass>(GetExtension(InExtensionClass::StaticClass()))
```

<a id="sym-861859"></a>

## UCEClonerComponent::GetExtension

Plugins/VirtualProduction/ClonerEffector/Source/ClonerEffector/Public/Cloner/CEClonerComponent.h, строка 235 · prototype

```
UCEClonerExtensionBase * UCEClonerComponent::GetExtension(TSubclassOf<UCEClonerExtensionBase> InExtensionClass) const
```

[Разбор связанной реализации](symbols-0862.md#sym-861105)

<a id="sym-861860"></a>

## UCEClonerComponent::GetExtension

Plugins/VirtualProduction/ClonerEffector/Source/ClonerEffector/Public/Cloner/CEClonerComponent.h, строка 237 · prototype

```
UCEClonerExtensionBase * UCEClonerComponent::GetExtension(FName InExtensionName) const
```

[Разбор связанной реализации](symbols-0862.md#sym-861106)

<a id="sym-861861"></a>

## UCEClonerComponent::GetActiveExtensions

Plugins/VirtualProduction/ClonerEffector/Source/ClonerEffector/Public/Cloner/CEClonerComponent.h, строка 239 · function

```
TConstArrayView<TObjectPtr<UCEClonerExtensionBase>> UCEClonerComponent::GetActiveExtensions() const
```

AST · строки 239–242

```
241 Возвращает ActiveExtensions
```

<a id="sym-861862"></a>

## UCEClonerComponent::GetActiveExtensions

Plugins/VirtualProduction/ClonerEffector/Source/ClonerEffector/Public/Cloner/CEClonerComponent.h, строка 249 · function

```
void UCEClonerComponent::GetActiveExtensions(TArray<UCEClonerExtensionBase * > & OutExtensions) const
```

Выполняет присваивание OutExtensions из ActiveExtensions. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 249–252

```
251 Записывает в OutExtensions значение ActiveExtensions
```

<a id="sym-861863"></a>

## UCEClonerComponent::GetClonerRootActors

Plugins/VirtualProduction/ClonerEffector/Source/ClonerEffector/Public/Cloner/CEClonerComponent.h, строка 255 · prototype

```
TArray<AActor * > UCEClonerComponent::GetClonerRootActors() const
```

[Разбор связанной реализации](symbols-0862.md#sym-861107)

Комментарий исходника

```
Retrieve root actors in their respective order
```

<a id="sym-861864"></a>

## UCEClonerComponent::GetPreloadDependencies

Plugins/VirtualProduction/ClonerEffector/Source/ClonerEffector/Public/Cloner/CEClonerComponent.h, строка 274 · prototype

```
void UCEClonerComponent::GetPreloadDependencies(TArray<UObject * > & OutDeps)
```

[Разбор связанной реализации](symbols-0862.md#sym-861057)

Комментарий исходника

```
~ Begin UObject
```

<a id="sym-861865"></a>

## UCEClonerComponent::PostInitProperties

Plugins/VirtualProduction/ClonerEffector/Source/ClonerEffector/Public/Cloner/CEClonerComponent.h, строка 275 · prototype

```
void UCEClonerComponent::PostInitProperties()
```

[Разбор связанной реализации](symbols-0862.md#sym-861037)

<a id="sym-861866"></a>

## UCEClonerComponent::PostLoad

Plugins/VirtualProduction/ClonerEffector/Source/ClonerEffector/Public/Cloner/CEClonerComponent.h, строка 276 · prototype

```
void UCEClonerComponent::PostLoad()
```

[Разбор связанной реализации](symbols-0862.md#sym-861038)

<a id="sym-861867"></a>

## UCEClonerComponent::PreSave

Plugins/VirtualProduction/ClonerEffector/Source/ClonerEffector/Public/Cloner/CEClonerComponent.h, строка 278 · prototype

```
void UCEClonerComponent::PreSave(FObjectPreSaveContext InSaveContext)
```

[Разбор связанной реализации](symbols-0862.md#sym-861039)

<a id="sym-861868"></a>

## UCEClonerComponent::PreDuplicate

Plugins/VirtualProduction/ClonerEffector/Source/ClonerEffector/Public/Cloner/CEClonerComponent.h, строка 279 · prototype

```
void UCEClonerComponent::PreDuplicate(FObjectDuplicationParameters & InParams)
```

[Разбор связанной реализации](symbols-0862.md#sym-861040)

<a id="sym-861869"></a>

## UCEClonerComponent::PostDuplicate

Plugins/VirtualProduction/ClonerEffector/Source/ClonerEffector/Public/Cloner/CEClonerComponent.h, строка 280 · prototype

```
void UCEClonerComponent::PostDuplicate(bool bInPIE)
```

[Разбор связанной реализации](symbols-0862.md#sym-861041)

<a id="sym-861870"></a>

## UCEClonerComponent::PostEditImport

Plugins/VirtualProduction/ClonerEffector/Source/ClonerEffector/Public/Cloner/CEClonerComponent.h, строка 281 · prototype

```
void UCEClonerComponent::PostEditImport()
```

[Разбор связанной реализации](symbols-0862.md#sym-861042)

<a id="sym-861871"></a>

## UCEClonerComponent::PostEditUndo

Plugins/VirtualProduction/ClonerEffector/Source/ClonerEffector/Public/Cloner/CEClonerComponent.h, строка 282 · prototype

```
void UCEClonerComponent::PostEditUndo()
```

[Разбор связанной реализации](symbols-0862.md#sym-861043)

<a id="sym-861872"></a>

## UCEClonerComponent::PostEditChangeProperty

Plugins/VirtualProduction/ClonerEffector/Source/ClonerEffector/Public/Cloner/CEClonerComponent.h, строка 283 · prototype

```
void UCEClonerComponent::PostEditChangeProperty(FPropertyChangedEvent & InPropertyChangedEvent)
```

[Разбор связанной реализации](symbols-0862.md#sym-861044)

<a id="sym-861873"></a>

## UCEClonerComponent::OnComponentCreated

Plugins/VirtualProduction/ClonerEffector/Source/ClonerEffector/Public/Cloner/CEClonerComponent.h, строка 288 · prototype

```
void UCEClonerComponent::OnComponentCreated()
```

[Разбор связанной реализации](symbols-0862.md#sym-861045)

Комментарий исходника

```
~ Begin UActorComponent
```

<a id="sym-861874"></a>

## UCEClonerComponent::OnComponentDestroyed

Plugins/VirtualProduction/ClonerEffector/Source/ClonerEffector/Public/Cloner/CEClonerComponent.h, строка 289 · prototype

```
void UCEClonerComponent::OnComponentDestroyed(bool bInDestroyingHierarchy)
```

[Разбор связанной реализации](symbols-0862.md#sym-861046)

<a id="sym-861875"></a>

## UCEClonerComponent::UpdateDirtyMeshesAsync

Plugins/VirtualProduction/ClonerEffector/Source/ClonerEffector/Public/Cloner/CEClonerComponent.h, строка 294 · prototype

```
void UCEClonerComponent::UpdateDirtyMeshesAsync()
```

[Разбор связанной реализации](symbols-0862.md#sym-861051)

Комментарий исходника

```
Runs async update to rebuild dirty meshes
```

<a id="sym-861876"></a>

## UCEClonerComponent::UpdateActorDynamicMesh

Plugins/VirtualProduction/ClonerEffector/Source/ClonerEffector/Public/Cloner/CEClonerComponent.h, строка 297 · prototype

```
void UCEClonerComponent::UpdateActorDynamicMesh(AActor * InActor)
```

[Разбор связанной реализации](symbols-0862.md#sym-861053)

Комментарий исходника

```
Merges all primitive components from a single actor into a dynamic mesh
```

<a id="sym-861877"></a>

## UCEClonerComponent::UpdateActorStaticMesh

Plugins/VirtualProduction/ClonerEffector/Source/ClonerEffector/Public/Cloner/CEClonerComponent.h, строка 300 · prototype

```
void UCEClonerComponent::UpdateActorStaticMesh(AActor * InRootActor)
```

[Разбор связанной реализации](symbols-0862.md#sym-861054)

Комментарий исходника

```
Merges all actors dynamic meshes into a single static mesh
```

<a id="sym-861878"></a>

## UCEClonerComponent::OnActorStaticMeshPostBuild

Plugins/VirtualProduction/ClonerEffector/Source/ClonerEffector/Public/Cloner/CEClonerComponent.h, строка 303 · prototype

```
void UCEClonerComponent::OnActorStaticMeshPostBuild(UStaticMesh * InMesh)
```

[Разбор связанной реализации](symbols-0862.md#sym-861055)

Комментарий исходника

```
Called once static mesh is done building
```

<a id="sym-861879"></a>

## UCEClonerComponent::OnDirtyMeshesUpdated

Plugins/VirtualProduction/ClonerEffector/Source/ClonerEffector/Public/Cloner/CEClonerComponent.h, строка 306 · prototype

```
void UCEClonerComponent::OnDirtyMeshesUpdated(bool bInSuccess)
```

[Разбор связанной реализации](symbols-0862.md#sym-861056)

<a id="sym-861880"></a>

## UCEClonerComponent::UpdateClonerMeshes

Plugins/VirtualProduction/ClonerEffector/Source/ClonerEffector/Public/Cloner/CEClonerComponent.h, строка 309 · prototype

```
void UCEClonerComponent::UpdateClonerMeshes()
```

[Разбор связанной реализации](symbols-0862.md#sym-861112)

Комментарий исходника

```
Update niagara asset static meshes
```

<a id="sym-861881"></a>

## UCEClonerComponent::SetClonerActiveLayout

Plugins/VirtualProduction/ClonerEffector/Source/ClonerEffector/Public/Cloner/CEClonerComponent.h, строка 312 · prototype

```
void UCEClonerComponent::SetClonerActiveLayout(UCEClonerLayoutBase * InLayout)
```

[Разбор связанной реализации](symbols-0862.md#sym-861113)

Комментарий исходника

```
Sets the layout to use for this cloner simulation
```

<a id="sym-861882"></a>

## UCEClonerComponent::OnActiveLayoutLoaded

Plugins/VirtualProduction/ClonerEffector/Source/ClonerEffector/Public/Cloner/CEClonerComponent.h, строка 314 · prototype

```
void UCEClonerComponent::OnActiveLayoutLoaded(UCEClonerLayoutBase * InLayout,bool bInSuccess)
```

[Разбор связанной реализации](symbols-0862.md#sym-861108)

<a id="sym-861883"></a>

## UCEClonerComponent::ActivateLayout

Plugins/VirtualProduction/ClonerEffector/Source/ClonerEffector/Public/Cloner/CEClonerComponent.h, строка 316 · prototype

```
void UCEClonerComponent::ActivateLayout(UCEClonerLayoutBase * InLayout)
```

[Разбор связанной реализации](symbols-0862.md#sym-861109)

<a id="sym-861884"></a>

## UCEClonerComponent::OnActiveLayoutChanged

Plugins/VirtualProduction/ClonerEffector/Source/ClonerEffector/Public/Cloner/CEClonerComponent.h, строка 318 · prototype

```
void UCEClonerComponent::OnActiveLayoutChanged()
```

[Разбор связанной реализации](symbols-0862.md#sym-861110)

<a id="sym-861885"></a>

## UCEClonerComponent::InitializeCloner

Plugins/VirtualProduction/ClonerEffector/Source/ClonerEffector/Public/Cloner/CEClonerComponent.h, строка 374 · prototype

```
void UCEClonerComponent::InitializeCloner()
```

[Разбор связанной реализации](symbols-0862.md#sym-861058)

Комментарий исходника

```
Initiate and perform operation
```

<a id="sym-861886"></a>

## UCEClonerComponent::OnLevelLoaded

Plugins/VirtualProduction/ClonerEffector/Source/ClonerEffector/Public/Cloner/CEClonerComponent.h, строка 375 · prototype

```
void UCEClonerComponent::OnLevelLoaded(ULevel * InLevel,UWorld * InWorld)
```

[Разбор связанной реализации](symbols-0862.md#sym-861059)

<a id="sym-861887"></a>

## UCEClonerComponent::PostInitializeCloner

Plugins/VirtualProduction/ClonerEffector/Source/ClonerEffector/Public/Cloner/CEClonerComponent.h, строка 376 · prototype

```
void UCEClonerComponent::PostInitializeCloner()
```

[Разбор связанной реализации](symbols-0862.md#sym-861060)

<a id="sym-861888"></a>

## UCEClonerComponent::RegisterTicker

Plugins/VirtualProduction/ClonerEffector/Source/ClonerEffector/Public/Cloner/CEClonerComponent.h, строка 377 · prototype

```
void UCEClonerComponent::RegisterTicker()
```

[Разбор связанной реализации](symbols-0862.md#sym-861061)

<a id="sym-861889"></a>

## UCEClonerComponent::CheckResourcesReady

Plugins/VirtualProduction/ClonerEffector/Source/ClonerEffector/Public/Cloner/CEClonerComponent.h, строка 378 · prototype

```
bool UCEClonerComponent::CheckResourcesReady()
```

[Разбор связанной реализации](symbols-0862.md#sym-861062)

<a id="sym-861890"></a>

## UCEClonerComponent::TickCloner

Plugins/VirtualProduction/ClonerEffector/Source/ClonerEffector/Public/Cloner/CEClonerComponent.h, строка 379 · prototype

```
bool UCEClonerComponent::TickCloner(float InDelta)
```

[Разбор связанной реализации](symbols-0862.md#sym-861063)

<a id="sym-861891"></a>

## UCEClonerComponent::UpdateClonerRenderState

Plugins/VirtualProduction/ClonerEffector/Source/ClonerEffector/Public/Cloner/CEClonerComponent.h, строка 382 · prototype

```
void UCEClonerComponent::UpdateClonerRenderState()
```

[Разбор связанной реализации](symbols-0862.md#sym-861047)

Комментарий исходника

```
Called to trigger an update of cloner rendering state tree
```

<a id="sym-861892"></a>

## UCEClonerComponent::OnEnabledChanged

Plugins/VirtualProduction/ClonerEffector/Source/ClonerEffector/Public/Cloner/CEClonerComponent.h, строка 384 · prototype

```
void UCEClonerComponent::OnEnabledChanged()
```

[Разбор связанной реализации](symbols-0862.md#sym-861085)

<a id="sym-861893"></a>

## UCEClonerComponent::OnClonerEnabled

Plugins/VirtualProduction/ClonerEffector/Source/ClonerEffector/Public/Cloner/CEClonerComponent.h, строка 385 · prototype

```
void UCEClonerComponent::OnClonerEnabled()
```

[Разбор связанной реализации](symbols-0862.md#sym-861086)

<a id="sym-861894"></a>

## UCEClonerComponent::OnClonerDisabled

Plugins/VirtualProduction/ClonerEffector/Source/ClonerEffector/Public/Cloner/CEClonerComponent.h, строка 386 · prototype

```
void UCEClonerComponent::OnClonerDisabled()
```

[Разбор связанной реализации](symbols-0862.md#sym-861087)

<a id="sym-861895"></a>

## UCEClonerComponent::OnClonerSetEnabled

Plugins/VirtualProduction/ClonerEffector/Source/ClonerEffector/Public/Cloner/CEClonerComponent.h, строка 387 · prototype

```
void UCEClonerComponent::OnClonerSetEnabled(const UWorld * InWorld,bool bInEnabled,bool bInTransact)
```

[Разбор связанной реализации](symbols-0862.md#sym-861088)

<a id="sym-861896"></a>

## UCEClonerComponent::OnSeedChanged

Plugins/VirtualProduction/ClonerEffector/Source/ClonerEffector/Public/Cloner/CEClonerComponent.h, строка 389 · prototype

```
void UCEClonerComponent::OnSeedChanged()
```

[Разбор связанной реализации](symbols-0862.md#sym-861089)

<a id="sym-861897"></a>

## UCEClonerComponent::OnColorChanged

Plugins/VirtualProduction/ClonerEffector/Source/ClonerEffector/Public/Cloner/CEClonerComponent.h, строка 390 · prototype

```
void UCEClonerComponent::OnColorChanged()
```

[Разбор связанной реализации](symbols-0862.md#sym-861090)

<a id="sym-861898"></a>

## UCEClonerComponent::OnGlobalScaleChanged

Plugins/VirtualProduction/ClonerEffector/Source/ClonerEffector/Public/Cloner/CEClonerComponent.h, строка 391 · prototype

```
void UCEClonerComponent::OnGlobalScaleChanged()
```

[Разбор связанной реализации](symbols-0862.md#sym-861091)

<a id="sym-861899"></a>

## UCEClonerComponent::OnGlobalRotationChanged

Plugins/VirtualProduction/ClonerEffector/Source/ClonerEffector/Public/Cloner/CEClonerComponent.h, строка 392 · prototype

```
void UCEClonerComponent::OnGlobalRotationChanged()
```

[Разбор связанной реализации](symbols-0862.md#sym-861092)

<a id="sym-861900"></a>

## UCEClonerComponent::OnTreeBehaviorNameChanged

Plugins/VirtualProduction/ClonerEffector/Source/ClonerEffector/Public/Cloner/CEClonerComponent.h, строка 393 · prototype

```
void UCEClonerComponent::OnTreeBehaviorNameChanged()
```

[Разбор связанной реализации](symbols-0862.md#sym-861093)

<a id="sym-861901"></a>

## UCEClonerComponent::OnLayoutNameChanged

Plugins/VirtualProduction/ClonerEffector/Source/ClonerEffector/Public/Cloner/CEClonerComponent.h, строка 394 · prototype

```
void UCEClonerComponent::OnLayoutNameChanged()
```

[Разбор связанной реализации](symbols-0862.md#sym-861094)

<a id="sym-861902"></a>

## UCEClonerComponent::OnVisualizerSpriteVisibleChanged

Plugins/VirtualProduction/ClonerEffector/Source/ClonerEffector/Public/Cloner/CEClonerComponent.h, строка 397 · prototype

```
void UCEClonerComponent::OnVisualizerSpriteVisibleChanged()
```

[Разбор связанной реализации](symbols-0862.md#sym-861095)

<a id="sym-861903"></a>

## UCEClonerComponent::OnTreeItemAttached

Plugins/VirtualProduction/ClonerEffector/Source/ClonerEffector/Public/Cloner/CEClonerComponent.h, строка 400 · prototype

```
void UCEClonerComponent::OnTreeItemAttached(AActor * InActor,FCEClonerAttachmentItem & InItem)
```

[Разбор связанной реализации](symbols-0862.md#sym-861096)

<a id="sym-861904"></a>

## UCEClonerComponent::OnTreeItemDetached

Plugins/VirtualProduction/ClonerEffector/Source/ClonerEffector/Public/Cloner/CEClonerComponent.h, строка 401 · prototype

```
void UCEClonerComponent::OnTreeItemDetached(AActor * InActor,FCEClonerAttachmentItem & InItem)
```

[Разбор связанной реализации](symbols-0862.md#sym-861097)

<a id="sym-861905"></a>

## UCEClonerComponent::FindOrAddLayout

Plugins/VirtualProduction/ClonerEffector/Source/ClonerEffector/Public/Cloner/CEClonerComponent.h, строка 406 · function

```
InLayoutClass * UCEClonerComponent::FindOrAddLayout()
```

AST · строки 406–409

```
408 Возвращает Cast<InLayoutClass>(FindOrAddLayout(InLayoutClass::StaticClass()))
```

<a id="sym-861906"></a>

## UCEClonerComponent::FindOrAddLayout

Plugins/VirtualProduction/ClonerEffector/Source/ClonerEffector/Public/Cloner/CEClonerComponent.h, строка 412 · prototype

```
UCEClonerLayoutBase * UCEClonerComponent::FindOrAddLayout(TSubclassOf<UCEClonerLayoutBase> InClass)
```

[Разбор связанной реализации](symbols-0862.md#sym-861098)

Комментарий исходника

```
Find or add a layout by its class
```

<a id="sym-861907"></a>

## UCEClonerComponent::FindOrAddLayout

Plugins/VirtualProduction/ClonerEffector/Source/ClonerEffector/Public/Cloner/CEClonerComponent.h, строка 415 · prototype

```
UCEClonerLayoutBase * UCEClonerComponent::FindOrAddLayout(FName InLayoutName)
```

[Разбор связанной реализации](symbols-0862.md#sym-861099)

Комментарий исходника

```
Find or add a layout by its name
```

<a id="sym-861908"></a>

## UCEClonerComponent::FindOrAddExtension

Plugins/VirtualProduction/ClonerEffector/Source/ClonerEffector/Public/Cloner/CEClonerComponent.h, строка 420 · function

```
InExtensionClass * UCEClonerComponent::FindOrAddExtension()
```

AST · строки 420–423

```
422 Возвращает Cast<InExtensionClass>(FindOrAddExtension(InExtensionClass::StaticClass()))
```

<a id="sym-861909"></a>

## UCEClonerComponent::FindOrAddExtension

Plugins/VirtualProduction/ClonerEffector/Source/ClonerEffector/Public/Cloner/CEClonerComponent.h, строка 426 · prototype

```
UCEClonerExtensionBase * UCEClonerComponent::FindOrAddExtension(TSubclassOf<UCEClonerExtensionBase> InClass)
```

[Разбор связанной реализации](symbols-0862.md#sym-861100)

Комментарий исходника

```
Find or add an extension by its class
```

<a id="sym-861910"></a>

## UCEClonerComponent::FindOrAddExtension

Plugins/VirtualProduction/ClonerEffector/Source/ClonerEffector/Public/Cloner/CEClonerComponent.h, строка 429 · prototype

```
UCEClonerExtensionBase * UCEClonerComponent::FindOrAddExtension(FName InExtensionName)
```

[Разбор связанной реализации](symbols-0862.md#sym-861101)

Комментарий исходника

```
Find or add an extension by its name
```

<a id="sym-861911"></a>

## UCEClonerComponent::GetClonerLayoutNames

Plugins/VirtualProduction/ClonerEffector/Source/ClonerEffector/Public/Cloner/CEClonerComponent.h, строка 433 · prototype

```
TArray<FName> UCEClonerComponent::GetClonerLayoutNames() const
```

[Разбор связанной реализации](symbols-0862.md#sym-861102)

Комментарий исходника

```
Gets all layout names available
```

<a id="sym-861912"></a>

## UCEClonerComponent::GetClonerTreeBehaviorNames

Plugins/VirtualProduction/ClonerEffector/Source/ClonerEffector/Public/Cloner/CEClonerComponent.h, строка 437 · prototype

```
TArray<FName> UCEClonerComponent::GetClonerTreeBehaviorNames() const
```

[Разбор связанной реализации](symbols-0862.md#sym-861103)

Комментарий исходника

```
Gets all tree implementation names available
```

<a id="sym-861913"></a>

## UCEClonerCollisionExtension::UCEClonerCollisionExtension

Plugins/VirtualProduction/ClonerEffector/Source/ClonerEffector/Public/Cloner/Extensions/CEClonerCollisionExtension.h, строка 20 · prototype

```
UCEClonerCollisionExtension::UCEClonerCollisionExtension()
```

[Разбор связанной реализации](symbols-0862.md#sym-861114)

<a id="sym-861914"></a>

## UCEClonerCollisionExtension::SetSurfaceCollisionEnabled

Plugins/VirtualProduction/ClonerEffector/Source/ClonerEffector/Public/Cloner/Extensions/CEClonerCollisionExtension.h, строка 23 · prototype

```
void UCEClonerCollisionExtension::SetSurfaceCollisionEnabled(bool bInSurfaceCollisionEnabled)
```

[Разбор связанной реализации](symbols-0862.md#sym-861115)

<a id="sym-861915"></a>

## UCEClonerCollisionExtension::GetSurfaceCollisionEnabled

Plugins/VirtualProduction/ClonerEffector/Source/ClonerEffector/Public/Cloner/Extensions/CEClonerCollisionExtension.h, строка 26 · function

```
bool UCEClonerCollisionExtension::GetSurfaceCollisionEnabled() const
```

AST · строки 26–29

```
28 Возвращает bSurfaceCollisionEnabled
```

<a id="sym-861916"></a>

## UCEClonerCollisionExtension::SetParticleCollisionEnabled

Plugins/VirtualProduction/ClonerEffector/Source/ClonerEffector/Public/Cloner/Extensions/CEClonerCollisionExtension.h, строка 32 · prototype

```
void UCEClonerCollisionExtension::SetParticleCollisionEnabled(bool bInParticleCollisionEnabled)
```

[Разбор связанной реализации](symbols-0862.md#sym-861116)

<a id="sym-861917"></a>

## UCEClonerCollisionExtension::GetParticleCollisionEnabled

Plugins/VirtualProduction/ClonerEffector/Source/ClonerEffector/Public/Cloner/Extensions/CEClonerCollisionExtension.h, строка 35 · function

```
bool UCEClonerCollisionExtension::GetParticleCollisionEnabled() const
```

AST · строки 35–38

```
37 Возвращает bParticleCollisionEnabled
```

<a id="sym-861918"></a>

## UCEClonerCollisionExtension::SetCollisionVelocityEnabled

Plugins/VirtualProduction/ClonerEffector/Source/ClonerEffector/Public/Cloner/Extensions/CEClonerCollisionExtension.h, строка 41 · prototype

```
void UCEClonerCollisionExtension::SetCollisionVelocityEnabled(bool bInCollisionVelocityEnabled)
```

[Разбор связанной реализации](symbols-0862.md#sym-861117)

<a id="sym-861919"></a>

## UCEClonerCollisionExtension::GetCollisionVelocityEnabled

Plugins/VirtualProduction/ClonerEffector/Source/ClonerEffector/Public/Cloner/Extensions/CEClonerCollisionExtension.h, строка 44 · function

```
bool UCEClonerCollisionExtension::GetCollisionVelocityEnabled() const
```

AST · строки 44–47

```
46 Возвращает bCollisionVelocityEnabled
```

<a id="sym-861920"></a>

## UCEClonerCollisionExtension::SetCollisionIterations

Plugins/VirtualProduction/ClonerEffector/Source/ClonerEffector/Public/Cloner/Extensions/CEClonerCollisionExtension.h, строка 50 · prototype

```
void UCEClonerCollisionExtension::SetCollisionIterations(int32 InCollisionIterations)
```

[Разбор связанной реализации](symbols-0862.md#sym-861118)

<a id="sym-861921"></a>

## UCEClonerCollisionExtension::GetCollisionIterations

Plugins/VirtualProduction/ClonerEffector/Source/ClonerEffector/Public/Cloner/Extensions/CEClonerCollisionExtension.h, строка 53 · function

```
int32 UCEClonerCollisionExtension::GetCollisionIterations() const
```

AST · строки 53–56

```
55 Возвращает CollisionIterations
```

<a id="sym-861922"></a>

## UCEClonerCollisionExtension::SetCollisionGridResolution

Plugins/VirtualProduction/ClonerEffector/Source/ClonerEffector/Public/Cloner/Extensions/CEClonerCollisionExtension.h, строка 59 · prototype

```
void UCEClonerCollisionExtension::SetCollisionGridResolution(int32 InCollisionGridResolution)
```

[Разбор связанной реализации](symbols-0862.md#sym-861119)

<a id="sym-861923"></a>

## UCEClonerCollisionExtension::GetCollisionGridResolution

Plugins/VirtualProduction/ClonerEffector/Source/ClonerEffector/Public/Cloner/Extensions/CEClonerCollisionExtension.h, строка 62 · function

```
int32 UCEClonerCollisionExtension::GetCollisionGridResolution() const
```

AST · строки 62–65

```
64 Возвращает CollisionGridResolution
```

<a id="sym-861924"></a>

## UCEClonerCollisionExtension::SetCollisionGridSize

Plugins/VirtualProduction/ClonerEffector/Source/ClonerEffector/Public/Cloner/Extensions/CEClonerCollisionExtension.h, строка 68 · prototype

```
void UCEClonerCollisionExtension::SetCollisionGridSize(const FVector & InCollisionGridSize)
```

[Разбор связанной реализации](symbols-0862.md#sym-861120)

<a id="sym-861925"></a>

## UCEClonerCollisionExtension::GetCollisionGridSize

Plugins/VirtualProduction/ClonerEffector/Source/ClonerEffector/Public/Cloner/Extensions/CEClonerCollisionExtension.h, строка 71 · function

```
FVector UCEClonerCollisionExtension::GetCollisionGridSize() const
```

AST · строки 71–74

```
73 Возвращает CollisionGridSize
```

<a id="sym-861926"></a>

## UCEClonerCollisionExtension::SetCollisionRadiusMode

Plugins/VirtualProduction/ClonerEffector/Source/ClonerEffector/Public/Cloner/Extensions/CEClonerCollisionExtension.h, строка 77 · prototype

```
void UCEClonerCollisionExtension::SetCollisionRadiusMode(ECEClonerCollisionRadiusMode InMode)
```

[Разбор связанной реализации](symbols-0862.md#sym-861121)

<a id="sym-861927"></a>

## UCEClonerCollisionExtension::GetCollisionRadiusMode

Plugins/VirtualProduction/ClonerEffector/Source/ClonerEffector/Public/Cloner/Extensions/CEClonerCollisionExtension.h, строка 80 · function

```
ECEClonerCollisionRadiusMode UCEClonerCollisionExtension::GetCollisionRadiusMode() const
```

AST · строки 80–83

```
82 Возвращает CollisionRadiusMode
```

<a id="sym-861928"></a>

## UCEClonerCollisionExtension::GetCollisionRadii

Plugins/VirtualProduction/ClonerEffector/Source/ClonerEffector/Public/Cloner/Extensions/CEClonerCollisionExtension.h, строка 86 · function

```
const TArray<float> & UCEClonerCollisionExtension::GetCollisionRadii() const
```

Границы Ctags · строки 86–89

```
88 Возвращает CollisionRadii
```

<a id="sym-861929"></a>

## UCEClonerCollisionExtension::SetMassMin

Plugins/VirtualProduction/ClonerEffector/Source/ClonerEffector/Public/Cloner/Extensions/CEClonerCollisionExtension.h, строка 92 · prototype

```
void UCEClonerCollisionExtension::SetMassMin(float InMassMin)
```

[Разбор связанной реализации](symbols-0862.md#sym-861122)

<a id="sym-861930"></a>

## UCEClonerCollisionExtension::GetMassMin

Plugins/VirtualProduction/ClonerEffector/Source/ClonerEffector/Public/Cloner/Extensions/CEClonerCollisionExtension.h, строка 95 · function

```
float UCEClonerCollisionExtension::GetMassMin() const
```

AST · строки 95–98

```
97 Возвращает MassMin
```

<a id="sym-861931"></a>

## UCEClonerCollisionExtension::SetMassMax

Plugins/VirtualProduction/ClonerEffector/Source/ClonerEffector/Public/Cloner/Extensions/CEClonerCollisionExtension.h, строка 101 · prototype

```
void UCEClonerCollisionExtension::SetMassMax(float InMassMax)
```

[Разбор связанной реализации](symbols-0862.md#sym-861123)

<a id="sym-861932"></a>

## UCEClonerCollisionExtension::GetMassMax

Plugins/VirtualProduction/ClonerEffector/Source/ClonerEffector/Public/Cloner/Extensions/CEClonerCollisionExtension.h, строка 104 · function

```
float UCEClonerCollisionExtension::GetMassMax() const
```

AST · строки 104–107

```
106 Возвращает MassMax
```

<a id="sym-861933"></a>

## UCEClonerCollisionExtension::PostEditChangeProperty

Plugins/VirtualProduction/ClonerEffector/Source/ClonerEffector/Public/Cloner/Extensions/CEClonerCollisionExtension.h, строка 112 · prototype

```
void UCEClonerCollisionExtension::PostEditChangeProperty(FPropertyChangedEvent & InPropertyChangedEvent)
```

[Разбор связанной реализации](symbols-0862.md#sym-861130)

<a id="sym-861934"></a>

## UCEClonerCollisionExtension::OnExtensionDeactivated

Plugins/VirtualProduction/ClonerEffector/Source/ClonerEffector/Public/Cloner/Extensions/CEClonerCollisionExtension.h, строка 117 · prototype

```
void UCEClonerCollisionExtension::OnExtensionDeactivated()
```

[Разбор связанной реализации](symbols-0862.md#sym-861126)

Комментарий исходника

```
~ Begin UCEClonerExtensionBase
```

<a id="sym-861935"></a>

## UCEClonerCollisionExtension::OnExtensionParametersChanged

Plugins/VirtualProduction/ClonerEffector/Source/ClonerEffector/Public/Cloner/Extensions/CEClonerCollisionExtension.h, строка 118 · prototype

```
void UCEClonerCollisionExtension::OnExtensionParametersChanged(UCEClonerComponent * InComponent)
```

[Разбор связанной реализации](symbols-0862.md#sym-861124)

<a id="sym-861936"></a>

## UCEClonerCollisionExtension::OnClonerMeshesUpdated

Plugins/VirtualProduction/ClonerEffector/Source/ClonerEffector/Public/Cloner/Extensions/CEClonerCollisionExtension.h, строка 119 · prototype

```
void UCEClonerCollisionExtension::OnClonerMeshesUpdated()
```

[Разбор связанной реализации](symbols-0862.md#sym-861125)

<a id="sym-861937"></a>

## UCEClonerCollisionExtension::ShouldInitVisualizerComponent

Plugins/VirtualProduction/ClonerEffector/Source/ClonerEffector/Public/Cloner/Extensions/CEClonerCollisionExtension.h, строка 123 · prototype

```
bool UCEClonerCollisionExtension::ShouldInitVisualizerComponent(TNotNull<const UCEClonerComponent * > InComponent) const
```

[Разбор связанной реализации](symbols-0862.md#sym-861127)

<a id="sym-861938"></a>

## UCEClonerCollisionExtension::InitVisualizerComponent

Plugins/VirtualProduction/ClonerEffector/Source/ClonerEffector/Public/Cloner/Extensions/CEClonerCollisionExtension.h, строка 124 · prototype

```
bool UCEClonerCollisionExtension::InitVisualizerComponent()
```

[Разбор связанной реализации](symbols-0862.md#sym-861128)

<a id="sym-861939"></a>

## UCEClonerCollisionExtension::DestroyVisualizerComponent

Plugins/VirtualProduction/ClonerEffector/Source/ClonerEffector/Public/Cloner/Extensions/CEClonerCollisionExtension.h, строка 125 · prototype

```
void UCEClonerCollisionExtension::DestroyVisualizerComponent()
```

[Разбор связанной реализации](symbols-0862.md#sym-861129)

<a id="sym-861940"></a>

## UCEClonerConstraintExtension::UCEClonerConstraintExtension

Plugins/VirtualProduction/ClonerEffector/Source/ClonerEffector/Public/Cloner/Extensions/CEClonerConstraintExtension.h, строка 16 · prototype

```
UCEClonerConstraintExtension::UCEClonerConstraintExtension()
```

[Разбор связанной реализации](symbols-0862.md#sym-861131)

<a id="sym-861941"></a>

## UCEClonerConstraintExtension::SetConstraint

Plugins/VirtualProduction/ClonerEffector/Source/ClonerEffector/Public/Cloner/Extensions/CEClonerConstraintExtension.h, строка 19 · prototype

```
void UCEClonerConstraintExtension::SetConstraint(ECEClonerGridConstraint InConstraint)
```

[Разбор связанной реализации](symbols-0862.md#sym-861132)

<a id="sym-861942"></a>

## UCEClonerConstraintExtension::GetConstraint

Plugins/VirtualProduction/ClonerEffector/Source/ClonerEffector/Public/Cloner/Extensions/CEClonerConstraintExtension.h, строка 22 · function

```
ECEClonerGridConstraint UCEClonerConstraintExtension::GetConstraint() const
```

AST · строки 22–25

```
24 Возвращает Constraint
```

<a id="sym-861943"></a>

## UCEClonerConstraintExtension::SetInvertConstraint

Plugins/VirtualProduction/ClonerEffector/Source/ClonerEffector/Public/Cloner/Extensions/CEClonerConstraintExtension.h, строка 28 · prototype

```
void UCEClonerConstraintExtension::SetInvertConstraint(bool bInInvertConstraint)
```

[Разбор связанной реализации](symbols-0862.md#sym-861133)

<a id="sym-861944"></a>

## UCEClonerConstraintExtension::GetInvertConstraint

Plugins/VirtualProduction/ClonerEffector/Source/ClonerEffector/Public/Cloner/Extensions/CEClonerConstraintExtension.h, строка 31 · function

```
bool UCEClonerConstraintExtension::GetInvertConstraint() const
```

AST · строки 31–34

```
33 Возвращает bInvertConstraint
```

<a id="sym-861945"></a>

## UCEClonerConstraintExtension::SetSphereRadius

Plugins/VirtualProduction/ClonerEffector/Source/ClonerEffector/Public/Cloner/Extensions/CEClonerConstraintExtension.h, строка 37 · prototype

```
void UCEClonerConstraintExtension::SetSphereRadius(float InSphereRadius)
```

[Разбор связанной реализации](symbols-0862.md#sym-861134)

<a id="sym-861946"></a>

## UCEClonerConstraintExtension::GetSphereRadius

Plugins/VirtualProduction/ClonerEffector/Source/ClonerEffector/Public/Cloner/Extensions/CEClonerConstraintExtension.h, строка 40 · function

```
float UCEClonerConstraintExtension::GetSphereRadius() const
```

AST · строки 40–43

```
42 Возвращает SphereRadius
```

<a id="sym-861947"></a>

## UCEClonerConstraintExtension::SetSphereCenter

Plugins/VirtualProduction/ClonerEffector/Source/ClonerEffector/Public/Cloner/Extensions/CEClonerConstraintExtension.h, строка 46 · prototype

```
void UCEClonerConstraintExtension::SetSphereCenter(const FVector & InSphereCenter)
```

[Разбор связанной реализации](symbols-0862.md#sym-861135)

<a id="sym-861948"></a>

## UCEClonerConstraintExtension::GetSphereCenter

Plugins/VirtualProduction/ClonerEffector/Source/ClonerEffector/Public/Cloner/Extensions/CEClonerConstraintExtension.h, строка 49 · function

```
FVector UCEClonerConstraintExtension::GetSphereCenter() const
```

AST · строки 49–52

```
51 Возвращает SphereCenter
```

<a id="sym-861949"></a>

## UCEClonerConstraintExtension::SetCylinderRadius

Plugins/VirtualProduction/ClonerEffector/Source/ClonerEffector/Public/Cloner/Extensions/CEClonerConstraintExtension.h, строка 55 · prototype

```
void UCEClonerConstraintExtension::SetCylinderRadius(float InCylinderRadius)
```

[Разбор связанной реализации](symbols-0862.md#sym-861136)

<a id="sym-861950"></a>

## UCEClonerConstraintExtension::GetCylinderRadius

Plugins/VirtualProduction/ClonerEffector/Source/ClonerEffector/Public/Cloner/Extensions/CEClonerConstraintExtension.h, строка 58 · function

```
float UCEClonerConstraintExtension::GetCylinderRadius() const
```

AST · строки 58–61

```
60 Возвращает CylinderRadius
```

<a id="sym-861951"></a>

## UCEClonerConstraintExtension::SetCylinderHeight

Plugins/VirtualProduction/ClonerEffector/Source/ClonerEffector/Public/Cloner/Extensions/CEClonerConstraintExtension.h, строка 64 · prototype

```
void UCEClonerConstraintExtension::SetCylinderHeight(float InCylinderHeight)
```

[Разбор связанной реализации](symbols-0862.md#sym-861137)

<a id="sym-861952"></a>

## UCEClonerConstraintExtension::GetCylinderHeight

Plugins/VirtualProduction/ClonerEffector/Source/ClonerEffector/Public/Cloner/Extensions/CEClonerConstraintExtension.h, строка 67 · function

```
float UCEClonerConstraintExtension::GetCylinderHeight() const
```

AST · строки 67–70

```
69 Возвращает CylinderHeight
```

<a id="sym-861953"></a>

## UCEClonerConstraintExtension::SetCylinderCenter

Plugins/VirtualProduction/ClonerEffector/Source/ClonerEffector/Public/Cloner/Extensions/CEClonerConstraintExtension.h, строка 73 · prototype

```
void UCEClonerConstraintExtension::SetCylinderCenter(const FVector & InCylinderCenter)
```

[Разбор связанной реализации](symbols-0862.md#sym-861138)

<a id="sym-861954"></a>

## UCEClonerConstraintExtension::GetCylinderCenter

Plugins/VirtualProduction/ClonerEffector/Source/ClonerEffector/Public/Cloner/Extensions/CEClonerConstraintExtension.h, строка 76 · function

```
FVector UCEClonerConstraintExtension::GetCylinderCenter() const
```

AST · строки 76–79

```
78 Возвращает CylinderCenter
```

<a id="sym-861955"></a>

## UCEClonerConstraintExtension::SetTextureAsset

Plugins/VirtualProduction/ClonerEffector/Source/ClonerEffector/Public/Cloner/Extensions/CEClonerConstraintExtension.h, строка 82 · prototype

```
void UCEClonerConstraintExtension::SetTextureAsset(UTexture * InTexture)
```

[Разбор связанной реализации](symbols-0862.md#sym-861139)

<a id="sym-861956"></a>

## UCEClonerConstraintExtension::GetTextureAsset

Plugins/VirtualProduction/ClonerEffector/Source/ClonerEffector/Public/Cloner/Extensions/CEClonerConstraintExtension.h, строка 85 · function

```
UTexture * UCEClonerConstraintExtension::GetTextureAsset() const
```

AST · строки 85–88

```
87 Возвращает TextureAsset
```

<a id="sym-861957"></a>

## UCEClonerConstraintExtension::SetTextureSampleMode

Plugins/VirtualProduction/ClonerEffector/Source/ClonerEffector/Public/Cloner/Extensions/CEClonerConstraintExtension.h, строка 91 · prototype

```
void UCEClonerConstraintExtension::SetTextureSampleMode(ECEClonerTextureSampleChannel InSampleMode)
```

[Разбор связанной реализации](symbols-0862.md#sym-861140)

<a id="sym-861958"></a>

## UCEClonerConstraintExtension::GetTextureSampleMode

Plugins/VirtualProduction/ClonerEffector/Source/ClonerEffector/Public/Cloner/Extensions/CEClonerConstraintExtension.h, строка 94 · function

```
ECEClonerTextureSampleChannel UCEClonerConstraintExtension::GetTextureSampleMode() const
```

AST · строки 94–97

```
96 Возвращает TextureSampleMode
```

<a id="sym-861959"></a>

## UCEClonerConstraintExtension::SetTexturePlane

Plugins/VirtualProduction/ClonerEffector/Source/ClonerEffector/Public/Cloner/Extensions/CEClonerConstraintExtension.h, строка 100 · prototype

```
void UCEClonerConstraintExtension::SetTexturePlane(ECEClonerPlane InPlane)
```

[Разбор связанной реализации](symbols-0862.md#sym-861141)

<a id="sym-861960"></a>

## UCEClonerConstraintExtension::GetTexturePlane

Plugins/VirtualProduction/ClonerEffector/Source/ClonerEffector/Public/Cloner/Extensions/CEClonerConstraintExtension.h, строка 103 · function

```
ECEClonerPlane UCEClonerConstraintExtension::GetTexturePlane() const
```

AST · строки 103–106

```
105 Возвращает TexturePlane
```

<a id="sym-861961"></a>

## UCEClonerConstraintExtension::SetTextureCompareMode

Plugins/VirtualProduction/ClonerEffector/Source/ClonerEffector/Public/Cloner/Extensions/CEClonerConstraintExtension.h, строка 109 · prototype

```
void UCEClonerConstraintExtension::SetTextureCompareMode(ECEClonerCompareMode InMode)
```

[Разбор связанной реализации](symbols-0862.md#sym-861142)

<a id="sym-861962"></a>

## UCEClonerConstraintExtension::GetTextureCompareMode

Plugins/VirtualProduction/ClonerEffector/Source/ClonerEffector/Public/Cloner/Extensions/CEClonerConstraintExtension.h, строка 112 · function

```
ECEClonerCompareMode UCEClonerConstraintExtension::GetTextureCompareMode() const
```

AST · строки 112–115

```
114 Возвращает TextureCompareMode
```

<a id="sym-861963"></a>

## UCEClonerConstraintExtension::SetTextureThreshold

Plugins/VirtualProduction/ClonerEffector/Source/ClonerEffector/Public/Cloner/Extensions/CEClonerConstraintExtension.h, строка 118 · prototype

```
void UCEClonerConstraintExtension::SetTextureThreshold(float InThreshold)
```

[Разбор связанной реализации](symbols-0862.md#sym-861143)

<a id="sym-861964"></a>

## UCEClonerConstraintExtension::GetTextureThreshold

Plugins/VirtualProduction/ClonerEffector/Source/ClonerEffector/Public/Cloner/Extensions/CEClonerConstraintExtension.h, строка 121 · function

```
float UCEClonerConstraintExtension::GetTextureThreshold() const
```

AST · строки 121–124

```
123 Возвращает TextureThreshold
```

<a id="sym-861965"></a>

## UCEClonerConstraintExtension::SetTextureOffset

Plugins/VirtualProduction/ClonerEffector/Source/ClonerEffector/Public/Cloner/Extensions/CEClonerConstraintExtension.h, строка 127 · prototype

```
void UCEClonerConstraintExtension::SetTextureOffset(const FVector2D & InOffset)
```

[Разбор связанной реализации](symbols-0862.md#sym-861144)

<a id="sym-861966"></a>

## UCEClonerConstraintExtension::GetTextureOffset

Plugins/VirtualProduction/ClonerEffector/Source/ClonerEffector/Public/Cloner/Extensions/CEClonerConstraintExtension.h, строка 130 · function

```
FVector2D UCEClonerConstraintExtension::GetTextureOffset() const
```

AST · строки 130–133

```
132 Возвращает TextureOffset
```

<a id="sym-861967"></a>

## UCEClonerConstraintExtension::SetTextureRotation

Plugins/VirtualProduction/ClonerEffector/Source/ClonerEffector/Public/Cloner/Extensions/CEClonerConstraintExtension.h, строка 136 · prototype

```
void UCEClonerConstraintExtension::SetTextureRotation(float InRotation)
```

[Разбор связанной реализации](symbols-0862.md#sym-861145)

<a id="sym-861968"></a>

## UCEClonerConstraintExtension::GetTextureRotation

Plugins/VirtualProduction/ClonerEffector/Source/ClonerEffector/Public/Cloner/Extensions/CEClonerConstraintExtension.h, строка 139 · function

```
float UCEClonerConstraintExtension::GetTextureRotation() const
```

AST · строки 139–142

```
141 Возвращает TextureRotation
```

<a id="sym-861969"></a>

## UCEClonerConstraintExtension::SetTextureScale

Plugins/VirtualProduction/ClonerEffector/Source/ClonerEffector/Public/Cloner/Extensions/CEClonerConstraintExtension.h, строка 145 · prototype

```
void UCEClonerConstraintExtension::SetTextureScale(const FVector2D & InScale)
```

[Разбор связанной реализации](symbols-0862.md#sym-861146)

<a id="sym-861970"></a>

## UCEClonerConstraintExtension::GetTextureScale

Plugins/VirtualProduction/ClonerEffector/Source/ClonerEffector/Public/Cloner/Extensions/CEClonerConstraintExtension.h, строка 148 · function

```
FVector2D UCEClonerConstraintExtension::GetTextureScale() const
```

AST · строки 148–151

```
150 Возвращает TextureScale
```

<a id="sym-861971"></a>

## UCEClonerConstraintExtension::SetTextureClamp

Plugins/VirtualProduction/ClonerEffector/Source/ClonerEffector/Public/Cloner/Extensions/CEClonerConstraintExtension.h, строка 154 · prototype

```
void UCEClonerConstraintExtension::SetTextureClamp(bool bInClamp)
```

[Разбор связанной реализации](symbols-0862.md#sym-861147)

<a id="sym-861972"></a>

## UCEClonerConstraintExtension::GetTextureClamp

Plugins/VirtualProduction/ClonerEffector/Source/ClonerEffector/Public/Cloner/Extensions/CEClonerConstraintExtension.h, строка 157 · function

```
bool UCEClonerConstraintExtension::GetTextureClamp() const
```

AST · строки 157–160

```
159 Возвращает bTextureClamp
```

<a id="sym-861973"></a>

## UCEClonerConstraintExtension::PostEditChangeProperty

Plugins/VirtualProduction/ClonerEffector/Source/ClonerEffector/Public/Cloner/Extensions/CEClonerConstraintExtension.h, строка 165 · prototype

```
void UCEClonerConstraintExtension::PostEditChangeProperty(FPropertyChangedEvent & InPropertyChangedEvent)
```

[Разбор связанной реализации](symbols-0862.md#sym-861148)

<a id="sym-861974"></a>

## UCEClonerConstraintExtension::OnExtensionParametersChanged

Plugins/VirtualProduction/ClonerEffector/Source/ClonerEffector/Public/Cloner/Extensions/CEClonerConstraintExtension.h, строка 170 · prototype

```
void UCEClonerConstraintExtension::OnExtensionParametersChanged(UCEClonerComponent * InComponent)
```

[Разбор связанной реализации](symbols-0862.md#sym-861149)

Комментарий исходника

```
~ Begin UCEClonerExtensionBase
```

<a id="sym-861975"></a>

## UCEClonerConstraintExtension::IsLayoutSupported

Plugins/VirtualProduction/ClonerEffector/Source/ClonerEffector/Public/Cloner/Extensions/CEClonerConstraintExtension.h, строка 171 · prototype

```
bool UCEClonerConstraintExtension::IsLayoutSupported(const UCEClonerLayoutBase * InLayout) const
```

[Разбор связанной реализации](symbols-0862.md#sym-861150)

<a id="sym-861976"></a>

## UCEClonerDisplacementExtension::UCEClonerDisplacementExtension

Plugins/VirtualProduction/ClonerEffector/Source/ClonerEffector/Public/Cloner/Extensions/CEClonerDisplacementExtension.h, строка 16 · prototype

```
UCEClonerDisplacementExtension::UCEClonerDisplacementExtension()
```

[Разбор связанной реализации](symbols-0862.md#sym-861151)

<a id="sym-861977"></a>

## UCEClonerDisplacementExtension::SetDisplacementEnabled

Plugins/VirtualProduction/ClonerEffector/Source/ClonerEffector/Public/Cloner/Extensions/CEClonerDisplacementExtension.h, строка 19 · prototype

```
void UCEClonerDisplacementExtension::SetDisplacementEnabled(bool bInEnabled)
```

[Разбор связанной реализации](symbols-0862.md#sym-861152)

<a id="sym-861978"></a>

## UCEClonerDisplacementExtension::GetDisplacementEnabled

Plugins/VirtualProduction/ClonerEffector/Source/ClonerEffector/Public/Cloner/Extensions/CEClonerDisplacementExtension.h, строка 22 · function

```
bool UCEClonerDisplacementExtension::GetDisplacementEnabled() const
```

AST · строки 22–25

```
24 Возвращает bDisplacementEnabled
```

<a id="sym-861979"></a>

## UCEClonerDisplacementExtension::SetDisplacementInvert

Plugins/VirtualProduction/ClonerEffector/Source/ClonerEffector/Public/Cloner/Extensions/CEClonerDisplacementExtension.h, строка 28 · prototype

```
void UCEClonerDisplacementExtension::SetDisplacementInvert(bool bInInvert)
```

[Разбор связанной реализации](symbols-0862.md#sym-861153)

<a id="sym-861980"></a>

## UCEClonerDisplacementExtension::GetDisplacementInvert

Plugins/VirtualProduction/ClonerEffector/Source/ClonerEffector/Public/Cloner/Extensions/CEClonerDisplacementExtension.h, строка 31 · function

```
bool UCEClonerDisplacementExtension::GetDisplacementInvert() const
```

AST · строки 31–34

```
33 Возвращает bDisplacementInvert
```

<a id="sym-861981"></a>

## UCEClonerDisplacementExtension::SetDisplacementOffsetMax

Plugins/VirtualProduction/ClonerEffector/Source/ClonerEffector/Public/Cloner/Extensions/CEClonerDisplacementExtension.h, строка 37 · prototype

```
void UCEClonerDisplacementExtension::SetDisplacementOffsetMax(const FVector & InMax)
```

[Разбор связанной реализации](symbols-0862.md#sym-861154)

<a id="sym-861982"></a>

## UCEClonerDisplacementExtension::GetDisplacementOffsetMax

Plugins/VirtualProduction/ClonerEffector/Source/ClonerEffector/Public/Cloner/Extensions/CEClonerDisplacementExtension.h, строка 40 · function

```
const FVector & UCEClonerDisplacementExtension::GetDisplacementOffsetMax() const
```

Границы Ctags · строки 40–43

```
42 Возвращает DisplacementOffsetMax
```

<a id="sym-861983"></a>

## UCEClonerDisplacementExtension::SetDisplacementRotationMax

Plugins/VirtualProduction/ClonerEffector/Source/ClonerEffector/Public/Cloner/Extensions/CEClonerDisplacementExtension.h, строка 46 · prototype

```
void UCEClonerDisplacementExtension::SetDisplacementRotationMax(const FRotator & InMax)
```

[Разбор связанной реализации](symbols-0862.md#sym-861155)

<a id="sym-861984"></a>

## UCEClonerDisplacementExtension::GetDisplacementRotationMax

Plugins/VirtualProduction/ClonerEffector/Source/ClonerEffector/Public/Cloner/Extensions/CEClonerDisplacementExtension.h, строка 49 · function

```
const FRotator & UCEClonerDisplacementExtension::GetDisplacementRotationMax() const
```

Границы Ctags · строки 49–52

```
51 Возвращает DisplacementRotationMax
```

<a id="sym-861985"></a>

## UCEClonerDisplacementExtension::SetDisplacementScaleMax

Plugins/VirtualProduction/ClonerEffector/Source/ClonerEffector/Public/Cloner/Extensions/CEClonerDisplacementExtension.h, строка 55 · prototype

```
void UCEClonerDisplacementExtension::SetDisplacementScaleMax(const FVector & InMax)
```

[Разбор связанной реализации](symbols-0862.md#sym-861156)

<a id="sym-861986"></a>

## UCEClonerDisplacementExtension::GetDisplacementScaleMax

Plugins/VirtualProduction/ClonerEffector/Source/ClonerEffector/Public/Cloner/Extensions/CEClonerDisplacementExtension.h, строка 58 · function

```
const FVector & UCEClonerDisplacementExtension::GetDisplacementScaleMax() const
```

Границы Ctags · строки 58–61

```
60 Возвращает DisplacementScaleMax
```

<a id="sym-861987"></a>

## UCEClonerDisplacementExtension::SetDisplacementTextureAsset

Plugins/VirtualProduction/ClonerEffector/Source/ClonerEffector/Public/Cloner/Extensions/CEClonerDisplacementExtension.h, строка 64 · prototype

```
void UCEClonerDisplacementExtension::SetDisplacementTextureAsset(UTexture * InTexture)
```

[Разбор связанной реализации](symbols-0862.md#sym-861157)

<a id="sym-861988"></a>

## UCEClonerDisplacementExtension::GetDisplacementTextureAsset

Plugins/VirtualProduction/ClonerEffector/Source/ClonerEffector/Public/Cloner/Extensions/CEClonerDisplacementExtension.h, строка 67 · function

```
UTexture * UCEClonerDisplacementExtension::GetDisplacementTextureAsset() const
```

AST · строки 67–70

```
69 Возвращает DisplacementTextureAsset
```

<a id="sym-861989"></a>

## UCEClonerDisplacementExtension::SetDisplacementTextureSampleMode

Plugins/VirtualProduction/ClonerEffector/Source/ClonerEffector/Public/Cloner/Extensions/CEClonerDisplacementExtension.h, строка 73 · prototype

```
void UCEClonerDisplacementExtension::SetDisplacementTextureSampleMode(ECEClonerTextureSampleChannel InSampleMode)
```

[Разбор связанной реализации](symbols-0862.md#sym-861158)

<a id="sym-861990"></a>

## UCEClonerDisplacementExtension::GetDisplacementTextureSampleMode

Plugins/VirtualProduction/ClonerEffector/Source/ClonerEffector/Public/Cloner/Extensions/CEClonerDisplacementExtension.h, строка 76 · function

```
ECEClonerTextureSampleChannel UCEClonerDisplacementExtension::GetDisplacementTextureSampleMode() const
```

AST · строки 76–79

```
78 Возвращает DisplacementTextureSampleMode
```

<a id="sym-861991"></a>

## UCEClonerDisplacementExtension::SetDisplacementTexturePlane

Plugins/VirtualProduction/ClonerEffector/Source/ClonerEffector/Public/Cloner/Extensions/CEClonerDisplacementExtension.h, строка 82 · prototype

```
void UCEClonerDisplacementExtension::SetDisplacementTexturePlane(ECEClonerPlane InPlane)
```

[Разбор связанной реализации](symbols-0862.md#sym-861159)

<a id="sym-861992"></a>

## UCEClonerDisplacementExtension::GetDisplacementTexturePlane

Plugins/VirtualProduction/ClonerEffector/Source/ClonerEffector/Public/Cloner/Extensions/CEClonerDisplacementExtension.h, строка 85 · function

```
ECEClonerPlane UCEClonerDisplacementExtension::GetDisplacementTexturePlane() const
```

AST · строки 85–88

```
87 Возвращает DisplacementTexturePlane
```

<a id="sym-861993"></a>

## UCEClonerDisplacementExtension::SetDisplacementTextureOffset

Plugins/VirtualProduction/ClonerEffector/Source/ClonerEffector/Public/Cloner/Extensions/CEClonerDisplacementExtension.h, строка 91 · prototype

```
void UCEClonerDisplacementExtension::SetDisplacementTextureOffset(const FVector2D & InOffset)
```

[Разбор связанной реализации](symbols-0862.md#sym-861160)

<a id="sym-861994"></a>

## UCEClonerDisplacementExtension::GetDisplacementTextureOffset

Plugins/VirtualProduction/ClonerEffector/Source/ClonerEffector/Public/Cloner/Extensions/CEClonerDisplacementExtension.h, строка 94 · function

```
FVector2D UCEClonerDisplacementExtension::GetDisplacementTextureOffset() const
```

AST · строки 94–97

```
96 Возвращает DisplacementTextureOffset
```

<a id="sym-861995"></a>

## UCEClonerDisplacementExtension::SetDisplacementTextureRotation

Plugins/VirtualProduction/ClonerEffector/Source/ClonerEffector/Public/Cloner/Extensions/CEClonerDisplacementExtension.h, строка 100 · prototype

```
void UCEClonerDisplacementExtension::SetDisplacementTextureRotation(float InRotation)
```

[Разбор связанной реализации](symbols-0862.md#sym-861161)

<a id="sym-861996"></a>

## UCEClonerDisplacementExtension::GetDisplacementTextureRotation

Plugins/VirtualProduction/ClonerEffector/Source/ClonerEffector/Public/Cloner/Extensions/CEClonerDisplacementExtension.h, строка 103 · function

```
float UCEClonerDisplacementExtension::GetDisplacementTextureRotation() const
```

AST · строки 103–106

```
105 Возвращает DisplacementTextureRotation
```

<a id="sym-861997"></a>

## UCEClonerDisplacementExtension::SetDisplacementTextureScale

Plugins/VirtualProduction/ClonerEffector/Source/ClonerEffector/Public/Cloner/Extensions/CEClonerDisplacementExtension.h, строка 109 · prototype

```
void UCEClonerDisplacementExtension::SetDisplacementTextureScale(const FVector2D & InScale)
```

[Разбор связанной реализации](symbols-0862.md#sym-861162)

<a id="sym-861998"></a>

## UCEClonerDisplacementExtension::GetDisplacementTextureScale

Plugins/VirtualProduction/ClonerEffector/Source/ClonerEffector/Public/Cloner/Extensions/CEClonerDisplacementExtension.h, строка 112 · function

```
FVector2D UCEClonerDisplacementExtension::GetDisplacementTextureScale() const
```

AST · строки 112–115

```
114 Возвращает DisplacementTextureScale
```

<a id="sym-861999"></a>

## UCEClonerDisplacementExtension::SetDisplacementTextureClamp

Plugins/VirtualProduction/ClonerEffector/Source/ClonerEffector/Public/Cloner/Extensions/CEClonerDisplacementExtension.h, строка 118 · prototype

```
void UCEClonerDisplacementExtension::SetDisplacementTextureClamp(bool bInClamp)
```

[Разбор связанной реализации](symbols-0862.md#sym-861163)

<a id="sym-862000"></a>

## UCEClonerDisplacementExtension::GetDisplacementTextureClamp

Plugins/VirtualProduction/ClonerEffector/Source/ClonerEffector/Public/Cloner/Extensions/CEClonerDisplacementExtension.h, строка 121 · function

```
bool UCEClonerDisplacementExtension::GetDisplacementTextureClamp() const
```

AST · строки 121–124

```
123 Возвращает bDisplacementTextureClamp
```

