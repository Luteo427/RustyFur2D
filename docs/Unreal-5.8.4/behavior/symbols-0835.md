# Записи 834001–835000

[По модулям](README.md) · [Предыдущий том](symbols-0834.md) · [Следующий том](symbols-0836.md)

<a id="sym-834001"></a>

## UAvaMask2DReadModifier::OnRenderStateUpdated

Plugins/VirtualProduction/Avalanche/Source/AvalancheMask/Private/Mask2D/AvaMask2DReadModifier.cpp, строка 135 · function

```
void UAvaMask2DReadModifier::OnRenderStateUpdated(AActor * InActor,UActorComponent * InComponent)
```

AST · строки 135–172

```
137 Вызывает Super::OnRenderStateUpdated(InActor, InComponent)
139 Если (!CanMarkModifierDirty())
141   Завершает вызов без значения
144 Объявляет — const UActorModifierCoreBase* MaskModifier = UE::ActorModifierCore::Utilities::FindFirstActorModifierByClass(InActor, UAvaMask2DBaseModifier::StaticClass());
147 Если (MaskModifier != this)
149   Завершает вызов без значения
152 Объявляет — const UE::Ava::FMaterialBridge* const MaterialBridge = UE::Ava::FMaterialBridgeRegistry::Get().GetMaterialBridge(UE::Ava::FConstDataView(InComponent));
153 Если (!MaterialBridge)
155   Завершает вызов без значения
158 Объявляет — bool bHasMaterials = false;
160 Вызывает MaterialBridge->AccessSlots(UE::Ava::FMaterialBridgeReadSlotContext(InComponent), [&bHasMaterials](const UE::Ava::FMaterialBridgeReadSlotContext&, const UE::Ava::FMaterialBridgeReadSlot& InSlot)->UE::Ava::EControlFlow { bHasMaterials = true; return UE::Ava::EControlFlow::Break; } , /*Options*/{})
168 Если (bHasMaterials)
170   Вызывает MarkModifierDirty()
```

<a id="sym-834002"></a>

## UAvaMask2DReadModifier::OnRenderStateUpdated::__anon624055540202

Plugins/VirtualProduction/Avalanche/Source/AvalancheMask/Private/Mask2D/AvaMask2DReadModifier.cpp, строка 162 · function

```
UE::Ava::EControlFlow UAvaMask2DReadModifier::OnRenderStateUpdated::__anon624055540202(const UE::Ava::FMaterialBridgeReadSlotContext&, const UE::Ava::FMaterialBridgeReadSlot& InSlot)
```

Лямбда AST · строки 162–165

```
161 Захват лямбды — [&bHasMaterials]
163 Записывает в bHasMaterials значение true
164 Возвращает UE::Ava::EControlFlow::Break
```

<a id="sym-834003"></a>

## UAvaMask2DReadModifier::OnRenderStateUpdated::__anon624055540302

Plugins/VirtualProduction/Avalanche/Source/AvalancheMask/Private/Mask2D/AvaMask2DReadModifier.cpp, строка 166 · function

```
UE::Ava::EControlFlow{}, UAvaMask2DReadModifier::OnRenderStateUpdated::__anon624055540302(const UE::Ava::FMaterialBridgeReadSlotContext&, const UE::Ava::FMaterialBridgeReadSlot& InSlot)
```

Реализация для этой записи пока не установлена.

[Разбор неоднозначной записи по координатам](../Неоднозначные-определения.md#sym-834003)

<a id="sym-834004"></a>

## UAvaMask2DReadModifier::RemoveFromActor

Plugins/VirtualProduction/Avalanche/Source/AvalancheMask/Private/Mask2D/AvaMask2DReadModifier.cpp, строка 174 · function

```
void UAvaMask2DReadModifier::RemoveFromActor(AActor * InActor)
```

AST · строки 174–185

```
176 Вызывает Super::RemoveFromActor(InActor)
178 Вызывает MaterialContainerStates.Remove(InActor)
180 Вызывает MaterialStates.RemoveAll( [InActor](const FAvaMask2DMaterialMaskState& InState) { return InState.TopmostMaterialContainer == InActor; })
```

<a id="sym-834005"></a>

## UAvaMask2DReadModifier::RemoveFromActor::__anon624055540402

Plugins/VirtualProduction/Avalanche/Source/AvalancheMask/Private/Mask2D/AvaMask2DReadModifier.cpp, строка 182 · function

```
UAvaMask2DReadModifier::RemoveFromActor::__anon624055540402(const FAvaMask2DMaterialMaskState& InState)
```

Лямбда AST · строки 182–184

```
181 Захват лямбды — [InActor]
183 Возвращает InState.TopmostMaterialContainer == InActor
```

<a id="sym-834006"></a>

## UAvaMask2DReadModifier::GetBlendMode

Plugins/VirtualProduction/Avalanche/Source/AvalancheMask/Private/Mask2D/AvaMask2DReadModifier.cpp, строка 187 · function

```
EBlendMode UAvaMask2DReadModifier::GetBlendMode() const
```

AST · строки 187–190

```
189 Возвращает bUseBlur || bUseFeathering ? EBlendMode::BLEND_Translucent : EBlendMode::BLEND_Masked
```

<a id="sym-834007"></a>

## UAvaMask2DReadModifier::ApplyRead

Plugins/VirtualProduction/Avalanche/Source/AvalancheMask/Private/Mask2D/AvaMask2DReadModifier.cpp, строка 192 · function

```
bool UAvaMask2DReadModifier::ApplyRead(TNotNull<UObject * > InMaterialContainer,TConstArrayView<TNotNull<const UGeometryMaskCanvas * >> InCanvases)
```

AST · строки 192–282

```
194 Если (InCanvases.IsEmpty())
196   Возвращает true
199 Объявляет — const UE::Ava::FMaterialBridge* const MaterialBridge = UE::Ava::FMaterialBridgeRegistry::Get().GetMaterialBridge(UE::Ava::FConstDataView(InMaterialContainer));
200 Если (!MaterialBridge)
203   Возвращает true
206 Объявляет — const TSharedPtr<FGeometryMaskCanvasSharedData> CanvasSharedData = InCanvases[0]->GetSharedData();
207 Если (!ensure(CanvasSharedData.IsValid()))
209   Возвращает true
213 Объявляет — const FVector2f ViewportPadding = CanvasSharedData->TextureSize == FIntPoint::ZeroValue ? FVector2f::Zero() : FVector2f::One() - (FVector2f(CanvasSharedData->TextureSize + CanvasSharedData->ViewportPadding) / CanvasSharedData->TextureSize);
217 Объявляет — FAvaMask2DMaskState MaskedState;
219 Ветка препроцессора — #if WITH_EDITOR
220   Записывает в MaskedState.OutputProcessor значение GetDefault<UAvaMaskSettings>()->GetMaterialFunction()
222 Записывает в MaskedState.MaterialParameters.BlendMode значение GetBlendMode()
223 Записывает в MaskedState.MaterialParameters.BaseOpacity значение BaseOpacity
224 Записывает в MaskedState.MaterialParameters.bInvert значение bInverted
225 Записывает в MaskedState.MaterialParameters.Padding значение ViewportPadding
226 Записывает в MaskedState.MaterialParameters.bApplyFeathering значение bUseFeathering
227 Записывает в MaskedState.MaterialParameters.OuterFeatherRadius значение OuterFeatherRadius
228 Записывает в MaskedState.MaterialParameters.InnerFeatherRadius значение InnerFeatherRadius
229 Записывает в MaskedState.MaterialParameters.RenderTarget значение InCanvases[0]->GetRenderTarget()
232 Цикл — for (int32 Index = 0; Index < MaxCanvasCount; ++Index)
234   Объявляет — float& MaskIndexComponent = MaskedState.MaterialParameters.MaskIndices.Component(Index);
235   Если (InCanvases.IsValidIndex(Index) && ensure(InCanvases[Index]->GetRenderTarget() == MaskedState.MaterialParameters.RenderTarget))
237     Объявляет — const int16 SliceIndex = InCanvases[Index]->GetRenderTargetSliceIndex();
238     Записывает в MaskIndexComponent значение static_cast<float>(SliceIndex)
240   Иначе
242     Записывает в MaskIndexComponent значение -1.f
246 Объявляет — TSet<TObjectKey<UPrimitiveComponent>> DirtiedComponentKeys;
248 Вызывает MaterialBridge->AccessSlots(UE::Ava::FMaterialBridgeWriteSlotContext(InMaterialContainer) , [This=this, &MaskedState, &DirtiedComponentKeys](const UE::Ava::FMaterialBridgeWriteSlotContext& InContext, UE::Ava::FMaterialBridgeWriteSlot& InSlot)->UE::Ava::EControlFlow { if (This->ApplyMaskState(InContext, InSlot, MaskedState)) { UObject* const MaterialContainer = InContext.GetMaterialContainerObject(); check(MaterialContainer); // ApplyMask succeeded. MaterialContainer should be valid. UPrimitiveComponent* Component = Cast<UPrimitiveComponent>(MaterialContainer); if (!Component) { Component = MaterialContainer->GetTypedOuter<UPrimitiveComponent>(); } // Components that are already marked render state dirty will not get the RenderStateDirty delegate called. // Systems like cloners rely on this event to correctly update their materials. if (Component && Component->IsRenderStateDirty()) { DirtiedComponentKeys.Add(Component); } } return UE::Ava::EControlFlow::Continue; } , /*Options*/{})
272 Объявляет — UE::ActorModifierCore::FRenderStateDirtyReasonScope Scope(UE::ActorModifierCore::ERenderStateDirtyReason::Material);
273 Перебор — for (TObjectKey<UPrimitiveComponent> DirtiedComponentKey : DirtiedComponentKeys)
275   Если (UPrimitiveComponent* DirtiedComponent = DirtiedComponentKey.ResolveObjectPtr())
277     Вызывает UActorComponent::MarkRenderStateDirtyEvent.Broadcast(*DirtiedComponent)
281 Возвращает true
```

<a id="sym-834008"></a>

## UAvaMask2DReadModifier::ApplyRead::__anon624055540502

Plugins/VirtualProduction/Avalanche/Source/AvalancheMask/Private/Mask2D/AvaMask2DReadModifier.cpp, строка 250 · function

```
UE::Ava::EControlFlow UAvaMask2DReadModifier::ApplyRead::__anon624055540502(const UE::Ava::FMaterialBridgeWriteSlotContext& InContext, UE::Ava::FMaterialBridgeWriteSlot& InSlot)
```

Лямбда AST · строки 250–269

```
249 Захват лямбды — [This=this, &MaskedState, &DirtiedComponentKeys]
251 Если (This->ApplyMaskState(InContext, InSlot, MaskedState))
253   Объявляет — UObject* const MaterialContainer = InContext.GetMaterialContainerObject();
254   Вызывает check(MaterialContainer)
256   Объявляет — UPrimitiveComponent* Component = Cast<UPrimitiveComponent>(MaterialContainer);
257   Если (!Component)
259     Записывает в Component значение MaterialContainer->GetTypedOuter<UPrimitiveComponent>()
263   Если (Component && Component->IsRenderStateDirty())
265     Вызывает DirtiedComponentKeys.Add(Component)
268 Возвращает UE::Ava::EControlFlow::Continue
```

<a id="sym-834009"></a>

## UAvaMask2DReadModifier::ApplyRead::__anon624055540602

Plugins/VirtualProduction/Avalanche/Source/AvalancheMask/Private/Mask2D/AvaMask2DReadModifier.cpp, строка 270 · function

```
UE::Ava::EControlFlow{}, UAvaMask2DReadModifier::ApplyRead::__anon624055540602(const UE::Ava::FMaterialBridgeWriteSlotContext& InContext, UE::Ava::FMaterialBridgeWriteSlot& InSlot)
```

Реализация для этой записи пока не установлена.

[Разбор неоднозначной записи по координатам](../Неоднозначные-определения.md#sym-834009)

<a id="sym-834010"></a>

## UAvaMask2DReadModifier::ApplyMaskState

Plugins/VirtualProduction/Avalanche/Source/AvalancheMask/Private/Mask2D/AvaMask2DReadModifier.cpp, строка 284 · function

```
bool UAvaMask2DReadModifier::ApplyMaskState(const UE::Ava::FMaterialBridgeWriteSlotContext & InContext,UE::Ava::FMaterialBridgeWriteSlot & InSlot,const FAvaMask2DMaskState & InMaskState)
```

AST · строки 284–329

```
286 Объявляет — UE::ActorModifierCore::FRenderStateDirtyReasonScope Scope(UE::ActorModifierCore::ERenderStateDirtyReason::Material);
290 Объявляет — FAvaMaterialBridgeBlendModeFeature BlendModeFeature;
291 Записывает в BlendModeFeature.BlendMode значение GetBlendMode()
292 Вызывает InSlot.RequestFeature(BlendModeFeature)
294 Объявляет — UMaterialInterface* const SlotMaterial = InSlot.GetMaterial() ? InSlot.GetMaterial() : UAvaMaskSubsystem::StaticGetDefaultMaskMaterial();
295 Если (!SlotMaterial)
297   Возвращает false
300 Объявляет — UObject* const MaterialContainer = InContext.GetMaterialContainerObject();
301 Если (!ensure(MaterialContainer))
303   Возвращает false
306 Объявляет — UMaterialInstanceDynamic* MID = Cast<UMaterialInstanceDynamic>(SlotMaterial);
307 Если (!MID)
310   Записывает в MID значение UMaterialInstanceDynamic::Create(SlotMaterial, MaterialContainer)
315 Объявляет — const UObject* const TopmostContainer = InContext.GetTopmostContext().GetMaterialContainerObject();
316 Объявляет — const UObject* const TopmostContainerOuter = TopmostContainer ? TopmostContainer->GetOuter() : nullptr;
318 Объявляет — const FAvaMask2DMaterialSlotId SlotId(MaterialContainer->GetPathName(TopmostContainerOuter), InSlot.GetSlotId(), SlotMaterial);
320 Если (FAvaMask2DMaterialMaskState* MaterialState = MaterialStates.FindByKey(SlotId))
322   Записывает в MaterialState->MaterialWeak значение MID
326 Вызывает InSlot.SetMaterial(MID)
327 Вызывает InMaskState.Apply(MID)
328 Возвращает true
```

<a id="sym-834011"></a>

## UAvaMask2DReadModifier::ApplyRead

Plugins/VirtualProduction/Avalanche/Source/AvalancheMask/Private/Mask2D/AvaMask2DReadModifier.cpp, строка 331 · function

```
bool UAvaMask2DReadModifier::ApplyRead(AActor * InActor,FAvaMask2DActorData & InActorData)
```

AST с фрагментами · строки 331–337

```
333 Объявляет — FText FailReason;
334 Объявляет — PRAGMA_DISABLE_DEPRECATION_WARNINGS return ApplyRead(InActor, InActorData, FailReason);
336 Операция — PRAGMA_ENABLE_DEPRECATION_WARNINGS
```

<a id="sym-834012"></a>

## UAvaMask2DReadModifier::ApplyRead

Plugins/VirtualProduction/Avalanche/Source/AvalancheMask/Private/Mask2D/AvaMask2DReadModifier.cpp, строка 339 · function

```
bool UAvaMask2DReadModifier::ApplyRead(AActor * InActor,FAvaMask2DActorData & InActorData,FText & OutFailReason)
```

AST · строки 339–350

```
341 Если (InActor)
343   Если (UGeometryMaskCanvas* Canvas = GetCurrentCanvas())
345     Возвращает ApplyRead(InActor, { Canvas })
349 Возвращает true
```

<a id="sym-834013"></a>

## UAvaMask2DReadModifier::ForEachUsedCanvasName

Plugins/VirtualProduction/Avalanche/Source/AvalancheMask/Private/Mask2D/AvaMask2DReadModifier.cpp, строка 352 · function

```
bool UAvaMask2DReadModifier::ForEachUsedCanvasName(TFunctionRef<bool (FName)> InFunc) const
```

AST · строки 352–368

```
354 Если (!Super::ForEachUsedCanvasName(InFunc))
356   Возвращает false
359 Перебор — for (FName AdditionalChannel : AdditionalChannels)
361   Если (!InFunc(AdditionalChannel))
363     Возвращает false
367 Возвращает true
```

<a id="sym-834014"></a>

## UAvaMask2DReadModifier::OnModifierCDOSetup

Plugins/VirtualProduction/Avalanche/Source/AvalancheMask/Private/Mask2D/AvaMask2DReadModifier.cpp, строка 370 · function

```
void UAvaMask2DReadModifier::OnModifierCDOSetup(FActorModifierCoreMetadata & InMetadata)
```

AST · строки 370–382

```
372 Вызывает Super::OnModifierCDOSetup(InMetadata)
374 Вызывает InMetadata.SetName(TEXT("MaskRead"))
375 Вызывает InMetadata.SetCategory(TEXT("Rendering"))
376 Вызывает InMetadata.DisallowAfter(TEXT("MaskWrite"))
377 Вызывает InMetadata.DisallowBefore(TEXT("MaskWrite"))
378 Ветка препроцессора — #if WITH_EDITOR
379   Вызывает InMetadata.SetDisplayName(LOCTEXT("ModifierDisplayName", "Masked Layer (Output)"))
380   Вызывает InMetadata.SetDescription(LOCTEXT("ModifierDescription", "Reads from a canvas texture and uses it on materials"))
```

<a id="sym-834015"></a>

## UAvaMask2DReadModifier::OnModifierEnabled

Plugins/VirtualProduction/Avalanche/Source/AvalancheMask/Private/Mask2D/AvaMask2DReadModifier.cpp, строка 384 · function

```
void UAvaMask2DReadModifier::OnModifierEnabled(EActorModifierCoreEnableReason InReason)
```

AST · строки 384–392

```
386 Вызывает Super::OnModifierEnabled(InReason)
388 Ветка препроцессора — #if WITH_EDITOR
389   Вызывает UMaterial::OnMaterialCompilationFinished().AddUObject(this, &UAvaMask2DReadModifier::OnMaterialCompiled)
390   Вызывает FEditorDelegates::EndPIE.AddUObject(this, &UAvaMask2DReadModifier::OnPIEEnded)
```

<a id="sym-834016"></a>

## UAvaMask2DReadModifier::OnModifierDisabled

Plugins/VirtualProduction/Avalanche/Source/AvalancheMask/Private/Mask2D/AvaMask2DReadModifier.cpp, строка 394 · function

```
void UAvaMask2DReadModifier::OnModifierDisabled(EActorModifierCoreDisableReason InReason)
```

AST · строки 394–402

```
396 Вызывает Super::OnModifierDisabled(InReason)
398 Ветка препроцессора — #if WITH_EDITOR
399   Вызывает UMaterial::OnMaterialCompilationFinished().RemoveAll(this)
400   Вызывает FEditorDelegates::EndPIE.RemoveAll(this)
```

<a id="sym-834017"></a>

## UAvaMask2DReadModifier::SavePreState

Plugins/VirtualProduction/Avalanche/Source/AvalancheMask/Private/Mask2D/AvaMask2DReadModifier.cpp, строка 404 · function

```
void UAvaMask2DReadModifier::SavePreState()
```

AST · строки 404–421

```
406 Вызывает Super::SavePreState()
408 Вызывает ForEachActor<AActor>( [This=this](AActor* InActor) { const UActorModifierCoreBase* MaskModifier = UE::ActorModifierCore::Utilities::FindFirstActorModifierByClass(InActor, UAvaMask2DBaseModifier::StaticClass()); // If first modifier in the hierarchy is not this modifier, then skip actor if (MaskModifier == This) { This->StoreActorState(InActor); } return true; } , EActorModifierCoreLookup::SelfAndAllChildren)
```

<a id="sym-834018"></a>

## UAvaMask2DReadModifier::SavePreState::__anon624055540702

Plugins/VirtualProduction/Avalanche/Source/AvalancheMask/Private/Mask2D/AvaMask2DReadModifier.cpp, строка 410 · function

```
UAvaMask2DReadModifier::SavePreState::__anon624055540702(AActor* InActor)
```

Лямбда AST · строки 410–419

```
409 Захват лямбды — [This=this]
411 Объявляет — const UActorModifierCoreBase* MaskModifier = UE::ActorModifierCore::Utilities::FindFirstActorModifierByClass(InActor, UAvaMask2DBaseModifier::StaticClass());
414 Если (MaskModifier == This)
416   Вызывает This->StoreActorState(InActor)
418 Возвращает true
```

<a id="sym-834019"></a>

## UAvaMask2DReadModifier::RestorePreState

Plugins/VirtualProduction/Avalanche/Source/AvalancheMask/Private/Mask2D/AvaMask2DReadModifier.cpp, строка 423 · function

```
void UAvaMask2DReadModifier::RestorePreState()
```

AST · строки 423–454

```
425 Вызывает Super::RestorePreState()
428 Объявляет — TMap<TObjectPtr<UObject>, TInstancedStruct<FAvaMaterialContainerState>> OldContainerStateData = (MaterialContainerStates);
429 Вызывает MaterialContainerStates.Reset()
431 Перебор — for (TPair<TObjectPtr<UObject>, TInstancedStruct<FAvaMaterialContainerState>>& Pair : OldContainerStateData)
433   Если (!Pair.Key)
435     Переходит к следующей итерации — continue;
438   Объявляет — const UE::Ava::FMaterialBridge* const MaterialBridge = UE::Ava::FMaterialBridgeRegistry::Get().GetMaterialBridge(UE::Ava::FConstDataView(Pair.Key));
441   Если (ensureMsgf(MaterialBridge, TEXT("Could not find a valid material bridge for actor of type '%s'!"), *GetNameSafe(Pair.Key->GetClass())))
443     Объявляет — UE::ActorModifierCore::FRenderStateDirtyReasonScope Scope(UE::ActorModifierCore::ERenderStateDirtyReason::Material);
444     Вызывает MaterialBridge->ApplyState(UE::Ava::FMaterialBridgeApplyStateContext(Pair.Key), Pair.Value, /*Options*/{})
449 Перебор — for (const FAvaMask2DMaterialMaskState& MaterialState : MaterialStates)
451   Вызывает MaterialState.Apply()
453 Вызывает MaterialStates.Reset()
```

<a id="sym-834020"></a>

## UAvaMask2DReadModifier::StoreActorState

Plugins/VirtualProduction/Avalanche/Source/AvalancheMask/Private/Mask2D/AvaMask2DReadModifier.cpp, строка 456 · function

```
void UAvaMask2DReadModifier::StoreActorState(AActor * InActor)
```

AST · строки 456–497

```
458 Объявляет — const UE::Ava::FMaterialBridge* const MaterialBridge = UE::Ava::FMaterialBridgeRegistry::Get().GetMaterialBridge(UE::Ava::FConstDataView(InActor));
461 Если (!ensureMsgf(MaterialBridge, TEXT("Could not find a valid material bridge for actor of type '%s'!"), *GetNameSafe(InActor->GetClass())))
463   Завершает вызов без значения
466 Объявляет — TInstancedStruct<FAvaMaterialContainerState>* MaterialContainerState = MaterialContainerStates.Find(InActor);
467 Если (!MaterialContainerState)
470   Записывает в MaterialContainerState значение &MaterialContainerStates.Add(InActor)
471   Вызывает MaterialBridge->StoreState(UE::Ava::FMaterialBridgeStoreStateContext(InActor), MaterialContainerState, /*Options*/{})
474 Вызывает MaterialBridge->AccessSlots(UE::Ava::FMaterialBridgeReadSlotContext(InActor), [&MaterialStates = MaterialStates, InActor](const UE::Ava::FMaterialBridgeReadSlotContext& InContext, const UE::Ava::FMaterialBridgeReadSlot& InSlot)->UE::Ava::EControlFlow { const UObject* const MaterialContainer = InContext.GetMaterialContainerObject(); if (!MaterialContainer) { return UE::Ava::EControlFlow::Continue; } const FAvaMask2DMaterialSlotId SlotId(MaterialContainer->GetPathName(InActor->GetOuter()), InSlot.GetSlotId(), InSlot.GetMaterial()); FAvaMask2DMaterialMaskState* MaterialState = MaterialStates.FindByKey(SlotId); if (!MaterialState) { // only call store on new states MaterialState = &MaterialStates.Emplace_GetRef(SlotId); MaterialState->MaterialWeak = Cast<UMaterialInstanceDynamic>(InSlot.GetMaterial()); MaterialState->TopmostMaterialContainer = InActor; MaterialState->Store(); } return UE::Ava::EControlFlow::Continue; } , /*Options*/{})
```

<a id="sym-834021"></a>

## UAvaMask2DReadModifier::StoreActorState::__anon624055540802

Plugins/VirtualProduction/Avalanche/Source/AvalancheMask/Private/Mask2D/AvaMask2DReadModifier.cpp, строка 476 · function

```
UE::Ava::EControlFlow UAvaMask2DReadModifier::StoreActorState::__anon624055540802(const UE::Ava::FMaterialBridgeReadSlotContext& InContext, const UE::Ava::FMaterialBridgeReadSlot& InSlot)
```

Лямбда AST · строки 476–495

```
475 Захват лямбды — [&MaterialStates = MaterialStates, InActor]
477 Объявляет — const UObject* const MaterialContainer = InContext.GetMaterialContainerObject();
478 Если (!MaterialContainer)
480   Возвращает UE::Ava::EControlFlow::Continue
483 Объявляет — const FAvaMask2DMaterialSlotId SlotId(MaterialContainer->GetPathName(InActor->GetOuter()), InSlot.GetSlotId(), InSlot.GetMaterial());
485 Объявляет — FAvaMask2DMaterialMaskState* MaterialState = MaterialStates.FindByKey(SlotId);
486 Если (!MaterialState)
489   Записывает в MaterialState значение &MaterialStates.Emplace_GetRef(SlotId)
490   Записывает в MaterialState->MaterialWeak значение Cast<UMaterialInstanceDynamic>(InSlot.GetMaterial())
491   Записывает в MaterialState->TopmostMaterialContainer значение InActor
492   Вызывает MaterialState->Store()
494 Возвращает UE::Ava::EControlFlow::Continue
```

<a id="sym-834022"></a>

## UAvaMask2DReadModifier::StoreActorState::__anon624055540902

Plugins/VirtualProduction/Avalanche/Source/AvalancheMask/Private/Mask2D/AvaMask2DReadModifier.cpp, строка 496 · function

```
UE::Ava::EControlFlow{}, UAvaMask2DReadModifier::StoreActorState::__anon624055540902(const UE::Ava::FMaterialBridgeReadSlotContext& InContext, const UE::Ava::FMaterialBridgeReadSlot& InSlot)
```

Реализация для этой записи пока не установлена.

[Разбор неоднозначной записи по координатам](../Неоднозначные-определения.md#sym-834022)

<a id="sym-834023"></a>

## UAvaMask2DReadModifier::OnBaseOpacityChanged

Plugins/VirtualProduction/Avalanche/Source/AvalancheMask/Private/Mask2D/AvaMask2DReadModifier.cpp, строка 499 · function

```
void UAvaMask2DReadModifier::OnBaseOpacityChanged()
```

Передаёт управление MarkModifierDirty без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 499–502

```
501 Вызывает MarkModifierDirty()
```

<a id="sym-834024"></a>

## UAvaMask2DReadModifier::OnAdditionalChannelsChanged

Plugins/VirtualProduction/Avalanche/Source/AvalancheMask/Private/Mask2D/AvaMask2DReadModifier.cpp, строка 504 · function

```
void UAvaMask2DReadModifier::OnAdditionalChannelsChanged()
```

Передаёт управление MarkModifierDirty без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 504–507

```
506 Вызывает MarkModifierDirty()
```

<a id="sym-834025"></a>

## UAvaMask2DReadModifier::SetupMaskComponent

Plugins/VirtualProduction/Avalanche/Source/AvalancheMask/Private/Mask2D/AvaMask2DReadModifier.cpp, строка 509 · function

```
void UAvaMask2DReadModifier::SetupMaskComponent(UActorComponent * InComponent)
```

AST · строки 509–511

```
510 Пустое тело функции.
```

<a id="sym-834026"></a>

## UAvaMask2DReadModifier::SetupMaskReadComponent

Plugins/VirtualProduction/Avalanche/Source/AvalancheMask/Private/Mask2D/AvaMask2DReadModifier.cpp, строка 513 · function

```
void UAvaMask2DReadModifier::SetupMaskReadComponent(IGeometryMaskReadInterface * InMaskReader)
```

AST · строки 513–515

```
514 Пустое тело функции.
```

<a id="sym-834027"></a>

## UAvaMask2DWriteModifier::UAvaMask2DWriteModifier

Plugins/VirtualProduction/Avalanche/Source/AvalancheMask/Private/Mask2D/AvaMask2DWriteModifier.cpp, строка 26 · function

```
UAvaMask2DWriteModifier::UAvaMask2DWriteModifier()
```

AST · строки 26–29

```
28 Записывает в MaskWriter значение UE::GeometryMask::FMaskWriter::Create()
```

<a id="sym-834028"></a>

## UAvaMask2DWriteModifier::PostEditChangeProperty

Plugins/VirtualProduction/Avalanche/Source/AvalancheMask/Private/Mask2D/AvaMask2DWriteModifier.cpp, строка 32 · function

```
void UAvaMask2DWriteModifier::PostEditChangeProperty(FPropertyChangedEvent & InPropertyChangedEvent)
```

AST · строки 32–37

```
34 Вызывает Super::PostEditChangeProperty(InPropertyChangedEvent)
36 Вызывает UAvaMask2DWriteModifier::PropertyChangeDispatcher.OnPropertyChanged(this, InPropertyChangedEvent)
```

<a id="sym-834029"></a>

## UAvaMask2DWriteModifier::Apply

Plugins/VirtualProduction/Avalanche/Source/AvalancheMask/Private/Mask2D/AvaMask2DWriteModifier.cpp, строка 40 · function

```
void UAvaMask2DWriteModifier::Apply()
```

AST · строки 40–63

```
42 Вызывает Super::Apply()
43 Вызывает MaskActors.Reset()
45 Если (UGeometryMaskCanvas* Canvas = GetCurrentCanvas())
47   Вызывает ForEachActor<AActor>( [This=this, Canvas](AActor* InActor) { const UActorModifierCoreBase* MaskModifier = UE::ActorModifierCore::Utilities::FindFirstActorModifierByClass(InActor, UAvaMask2DBaseModifier::StaticClass()); // If first modifier in the hierarchy is not this modifier, then skip actor if (MaskModifier == This) { This->ApplyWrite(InActor); } return true; } , EActorModifierCoreLookup::SelfAndAllChildren)
62 Вызывает Next()
```

<a id="sym-834030"></a>

## UAvaMask2DWriteModifier::Apply::__anon3fd2c2430102

Plugins/VirtualProduction/Avalanche/Source/AvalancheMask/Private/Mask2D/AvaMask2DWriteModifier.cpp, строка 49 · function

```
UAvaMask2DWriteModifier::Apply::__anon3fd2c2430102(AActor* InActor)
```

Лямбда AST · строки 49–58

```
48 Захват лямбды — [This=this, Canvas]
50 Объявляет — const UActorModifierCoreBase* MaskModifier = UE::ActorModifierCore::Utilities::FindFirstActorModifierByClass(InActor, UAvaMask2DBaseModifier::StaticClass());
53 Если (MaskModifier == This)
55   Вызывает This->ApplyWrite(InActor)
57 Возвращает true
```

<a id="sym-834031"></a>

## UAvaMask2DWriteModifier::OnRenderStateUpdated

Plugins/VirtualProduction/Avalanche/Source/AvalancheMask/Private/Mask2D/AvaMask2DWriteModifier.cpp, строка 65 · function

```
void UAvaMask2DWriteModifier::OnRenderStateUpdated(AActor * InActor,UActorComponent * InComponent)
```

AST · строки 65–82

```
67 Вызывает Super::OnRenderStateUpdated(InActor, InComponent)
69 Если (!CanMarkModifierDirty())
71   Завершает вызов без значения
74 Объявляет — const UActorModifierCoreBase* MaskModifier = UE::ActorModifierCore::Utilities::FindFirstActorModifierByClass(InActor, UAvaMask2DBaseModifier::StaticClass());
77 Если (MaskModifier == this)
79   Вызывает RemoveFromActor(InActor)
80   Вызывает MarkModifierDirty()
```

<a id="sym-834032"></a>

## UAvaMask2DWriteModifier::ApplyWrite

Plugins/VirtualProduction/Avalanche/Source/AvalancheMask/Private/Mask2D/AvaMask2DWriteModifier.cpp, строка 84 · function

```
bool UAvaMask2DWriteModifier::ApplyWrite(TNotNull<AActor * > InActor)
```

AST · строки 84–92

```
87 Если (ActorSupportsMaskReadWrite(InActor))
89   Вызывает MaskActors.Add(InActor)
91 Возвращает true
```

<a id="sym-834033"></a>

## UAvaMask2DWriteModifier::ApplyWrite

Plugins/VirtualProduction/Avalanche/Source/AvalancheMask/Private/Mask2D/AvaMask2DWriteModifier.cpp, строка 94 · function

```
bool UAvaMask2DWriteModifier::ApplyWrite(AActor * InActor,FAvaMask2DActorData & InActorData)
```

AST · строки 94–104

```
96 Если (InActor)
98   Если (UGeometryMaskCanvas* Canvas = GetCurrentCanvas())
100     Возвращает ApplyWrite(InActor)
103 Возвращает true
```

<a id="sym-834034"></a>

## UAvaMask2DWriteModifier::SetWriteOperation

Plugins/VirtualProduction/Avalanche/Source/AvalancheMask/Private/Mask2D/AvaMask2DWriteModifier.cpp, строка 106 · function

```
void UAvaMask2DWriteModifier::SetWriteOperation(const EGeometryMaskCompositeOperation InWriteOperation)
```

AST · строки 106–113

```
108 Если (WriteOperation != InWriteOperation)
110   Записывает в WriteOperation значение InWriteOperation
111   Вызывает OnWriteOperationChanged()
```

<a id="sym-834035"></a>

## UAvaMask2DWriteModifier::OnModifierCDOSetup

Plugins/VirtualProduction/Avalanche/Source/AvalancheMask/Private/Mask2D/AvaMask2DWriteModifier.cpp, строка 115 · function

```
void UAvaMask2DWriteModifier::OnModifierCDOSetup(FActorModifierCoreMetadata & InMetadata)
```

AST · строки 115–127

```
117 Вызывает Super::OnModifierCDOSetup(InMetadata)
119 Вызывает InMetadata.SetName(TEXT("MaskWrite"))
120 Вызывает InMetadata.SetCategory(TEXT("Rendering"))
121 Вызывает InMetadata.DisallowAfter(TEXT("MaskRead"))
122 Вызывает InMetadata.DisallowBefore(TEXT("MaskRead"))
123 Ветка препроцессора — #if WITH_EDITOR
124   Вызывает InMetadata.SetDisplayName(LOCTEXT("ModifierDisplayName", "Mask Layer (Input)"))
125   Вызывает InMetadata.SetDescription(LOCTEXT("ModifierDescription", "Writes to a canvas texture used by the masked layer in materials"))
```

<a id="sym-834036"></a>

## UAvaMask2DWriteModifier::OnModifierEnabled

Plugins/VirtualProduction/Avalanche/Source/AvalancheMask/Private/Mask2D/AvaMask2DWriteModifier.cpp, строка 129 · function

```
void UAvaMask2DWriteModifier::OnModifierEnabled(EActorModifierCoreEnableReason InReason)
```

AST · строки 129–133

```
131 Вызывает Super::OnModifierEnabled(InReason)
132 Вызывает TryResolveCanvas()
```

<a id="sym-834037"></a>

## UAvaMask2DWriteModifier::OnModifierDisabled

Plugins/VirtualProduction/Avalanche/Source/AvalancheMask/Private/Mask2D/AvaMask2DWriteModifier.cpp, строка 135 · function

```
void UAvaMask2DWriteModifier::OnModifierDisabled(EActorModifierCoreDisableReason InReason)
```

AST · строки 135–139

```
137 Вызывает Super::OnModifierDisabled(InReason)
138 Вызывает ResetCanvas()
```

<a id="sym-834038"></a>

## UAvaMask2DWriteModifier::SetupMaskComponent

Plugins/VirtualProduction/Avalanche/Source/AvalancheMask/Private/Mask2D/AvaMask2DWriteModifier.cpp, строка 141 · function

```
void UAvaMask2DWriteModifier::SetupMaskComponent(UActorComponent * InComponent)
```

AST · строки 141–154

```
143 Если (!InComponent)
145   Завершает вызов без значения
148 Если (IGeometryMaskWriteInterface* Writer = Cast<IGeometryMaskWriteInterface>(InComponent))
150   Вызывает SetupMaskWriteComponent(Writer)
153 Вызывает Super::SetupMaskComponent(InComponent)
```

<a id="sym-834039"></a>

## UAvaMask2DWriteModifier::OnCanvasSet

Plugins/VirtualProduction/Avalanche/Source/AvalancheMask/Private/Mask2D/AvaMask2DWriteModifier.cpp, строка 156 · function

```
void UAvaMask2DWriteModifier::OnCanvasSet(TNotNull<UGeometryMaskCanvas * > InCanvas)
```

Передаёт управление InCanvas->AddWriter с аргументами this. Сам вызов записан как отдельная инструкция.

AST · строки 156–159

```
158 Вызывает InCanvas->AddWriter(this)
```

<a id="sym-834040"></a>

## UAvaMask2DWriteModifier::OnCanvasReset

Plugins/VirtualProduction/Avalanche/Source/AvalancheMask/Private/Mask2D/AvaMask2DWriteModifier.cpp, строка 161 · function

```
void UAvaMask2DWriteModifier::OnCanvasReset()
```

AST · строки 161–167

```
163 Если (UGeometryMaskCanvas* Canvas = CanvasWeak.Get())
165   Вызывает Canvas->RemoveWriter(this)
```

<a id="sym-834041"></a>

## UAvaMask2DWriteModifier::RemoveFromActor

Plugins/VirtualProduction/Avalanche/Source/AvalancheMask/Private/Mask2D/AvaMask2DWriteModifier.cpp, строка 169 · function

```
void UAvaMask2DWriteModifier::RemoveFromActor(AActor * InActor)
```

AST · строки 169–173

```
171 Вызывает Super::RemoveFromActor(InActor)
172 Вызывает MaskActors.Remove(InActor)
```

<a id="sym-834042"></a>

## UAvaMask2DWriteModifier::IsMaskWriterEnabled

Plugins/VirtualProduction/Avalanche/Source/AvalancheMask/Private/Mask2D/AvaMask2DWriteModifier.cpp, строка 175 · function

```
bool UAvaMask2DWriteModifier::IsMaskWriterEnabled() const
```

AST · строки 175–178

```
177 Возвращает IsModifierEnabled() && CanvasWeak.IsValid()
```

<a id="sym-834043"></a>

## UAvaMask2DWriteModifier::GetParameters

Plugins/VirtualProduction/Avalanche/Source/AvalancheMask/Private/Mask2D/AvaMask2DWriteModifier.cpp, строка 180 · function

```
const FGeometryMaskWriteParameters & UAvaMask2DWriteModifier::GetParameters() const
```

Границы Ctags · строки 180–183

```
182 Возвращает Parameters
```

<a id="sym-834044"></a>

## UAvaMask2DWriteModifier::SetParameters

Plugins/VirtualProduction/Avalanche/Source/AvalancheMask/Private/Mask2D/AvaMask2DWriteModifier.cpp, строка 185 · function

```
void UAvaMask2DWriteModifier::SetParameters(FGeometryMaskWriteParameters & InParameters)
```

AST · строки 185–202

```
187 Записывает в Parameters значение InParameters
189 Объявляет — UGeometryMaskCanvas* Canvas = CanvasWeak.Get();
192 Если (Canvas && Canvas->GetFName() != InParameters.CanvasName)
194   Вызывает ResetCanvas()
198 Если (!CanvasWeak.IsValid())
200   Вызывает TryResolveCanvas()
```

<a id="sym-834045"></a>

## UAvaMask2DWriteModifier::DrawToCanvas

Plugins/VirtualProduction/Avalanche/Source/AvalancheMask/Private/Mask2D/AvaMask2DWriteModifier.cpp, строка 204 · function

```
void UAvaMask2DWriteModifier::DrawToCanvas(FCanvas * InCanvas)
```

AST · строки 204–224

```
206 Если (IsModifierEnabled())
208   Записывает в Parameters.CanvasName значение Channel
209   Записывает в Parameters.OperationType значение WriteOperation
211   Объявляет — UE::GeometryMask::FMaskWriter::FDrawParams DrawParams { .Canvas = InCanvas, .Parameters = &Parameters, .bWriteWhenHidden = true, };
218   Перебор — for (AActor* Actor : MaskActors)
220     Записывает в DrawParams.Actor значение Actor
221     Вызывает MaskWriter->DrawToCanvas(DrawParams)
```

<a id="sym-834046"></a>

## UAvaMask2DWriteModifier::OnSetCanvas

Plugins/VirtualProduction/Avalanche/Source/AvalancheMask/Private/Mask2D/AvaMask2DWriteModifier.cpp, строка 226 · function

```
FOnGeometryMaskSetCanvasNativeDelegate & UAvaMask2DWriteModifier::OnSetCanvas()
```

Границы Ctags · строки 226–229

```
228 Возвращает OnSetCanvasDelegate
```

<a id="sym-834047"></a>

## UAvaMask2DWriteModifier::GetMaskWriter

Plugins/VirtualProduction/Avalanche/Source/AvalancheMask/Private/Mask2D/AvaMask2DWriteModifier.cpp, строка 231 · function

```
UE::GeometryMask::FMaskWriter * UAvaMask2DWriteModifier::GetMaskWriter()
```

Возвращает результат MaskWriter.Get без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 231–234

```
233 Возвращает MaskWriter.Get()
```

<a id="sym-834048"></a>

## UAvaMask2DWriteModifier::SetupMaskWriteComponent

Plugins/VirtualProduction/Avalanche/Source/AvalancheMask/Private/Mask2D/AvaMask2DWriteModifier.cpp, строка 236 · function

```
void UAvaMask2DWriteModifier::SetupMaskWriteComponent(IGeometryMaskWriteInterface * InMaskWriter)
```

AST · строки 236–246

```
238 Если (const UGeometryMaskCanvas* Canvas = GetCurrentCanvas())
241   Объявляет — FGeometryMaskWriteParameters WriteParameters = InMaskWriter->GetParameters();
242   Записывает в WriteParameters.CanvasName значение Channel
244   Вызывает InMaskWriter->SetParameters(WriteParameters)
```

<a id="sym-834049"></a>

## UAvaMask2DWriteModifier::OnWriteOperationChanged

Plugins/VirtualProduction/Avalanche/Source/AvalancheMask/Private/Mask2D/AvaMask2DWriteModifier.cpp, строка 248 · function

```
void UAvaMask2DWriteModifier::OnWriteOperationChanged()
```

Передаёт управление MarkModifierDirty без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 248–251

```
250 Вызывает MarkModifierDirty()
```

<a id="sym-834050"></a>

## UE::AvaMask::Private::GetMICOutputPath

Plugins/VirtualProduction/Avalanche/Source/AvalancheMask/Private/Materials/AvaMaskMaterialFactory.cpp, строка 27 · function

```
FString UE::AvaMask::Private::GetMICOutputPath(const TObjectPtr<UMaterialInterface> & InMaterial,const EBlendMode InBlendMode,FString & OutShortName)
```

AST · строки 27–66

```
29 Объявляет — FString CurrentPath = InMaterial.GetPackage()->GetName();
30 Объявляет — const EBlendMode CurrentBlendMode = InMaterial->GetBlendMode();
31 Объявляет — const FString CurrentBlendModeStr = UE::AvaMask::Internal::GetBlendModeString(CurrentBlendMode);
33 Объявляет — FString OutputPath;
34 Объявляет — FString OutputBlendModeStr = UE::AvaMask::Internal::GetBlendModeString(InBlendMode);
36 Объявляет — FString MountPoint, PackagePath, ShortName;
39 Объявляет — static FString GeneratedMaterialPath = UE::AvaMask::Internal::GetGeneratedMaterialPath();
40 Если (CurrentPath.StartsWith(GeneratedMaterialPath))
42   Записывает в OutputPath значение CurrentPath
45   Вызывает OutputPath.RemoveFromEnd(CurrentBlendModeStr)
48   Обновляет OutputPath операцией += с OutputBlendModeStr
50 Иначе
52   Вызывает FPackageName::SplitLongPackageName(CurrentPath, MountPoint, PackagePath, OutShortName)
54   Записывает в OutputPath значение FString::Printf( TEXT("%s%s%s%s_%s"), *GeneratedMaterialPath, *MountPoint.RightChop(1), *PackagePath, *OutShortName, *OutputBlendModeStr)
63 Вызывает FPackageName::SplitLongPackageName(OutputPath, MountPoint, PackagePath, OutShortName)
65 Возвращает OutputPath
```

<a id="sym-834051"></a>

## UAvaMaskMaterialFactory::GetSupportedMaterialClass

Plugins/VirtualProduction/Avalanche/Source/AvalancheMask/Private/Materials/AvaMaskMaterialFactory.cpp, строка 69 · function

```
TSubclassOf<UMaterialInterface> UAvaMaskMaterialFactory::GetSupportedMaterialClass() const
```

Возвращает результат UMaterial::StaticClass без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 69–72

```
71 Возвращает UMaterial::StaticClass()
```

<a id="sym-834052"></a>

## UAvaMaskMaterialFactory::CreateMID

Plugins/VirtualProduction/Avalanche/Source/AvalancheMask/Private/Materials/AvaMaskMaterialFactory.cpp, строка 74 · function

```
UMaterialInstanceDynamic * UAvaMaskMaterialFactory::CreateMID(UObject * InOuter,const TObjectPtr<UMaterialInterface> & InParentMaterial,const EBlendMode InBlendMode) const
```

AST · строки 74–97

```
79 Объявляет — const EBlendMode TargetBlendMode = UE::AvaMask::Internal::GetTargetBlendMode(InParentMaterial->GetBlendMode(), InBlendMode);
80 Объявляет — const bool bHasRequestedBlendMode = InParentMaterial->GetBlendMode() == TargetBlendMode;
81 Если (!bHasRequestedBlendMode)
83   Объявляет — UMaterialInstanceConstant* MaterialInstanceConstant = GetDefault<UAvaMaskMaterialInstanceConstantFactory>() ->CreateMIC(InOuter, InParentMaterial, TargetBlendMode);
87   Если (!MaterialInstanceConstant)
89     Возвращает nullptr
92   Возвращает GetDefault<UAvaMaskMaterialInstanceConstantFactory>() ->CreateMID(InOuter, MaterialInstanceConstant, TargetBlendMode)
96 Возвращает UMaterialInstanceDynamic::Create(InParentMaterial, InOuter)
```

<a id="sym-834053"></a>

## UAvaMaskMaterialInstanceConstantFactory::GetSupportedMaterialClass

Plugins/VirtualProduction/Avalanche/Source/AvalancheMask/Private/Materials/AvaMaskMaterialFactory.cpp, строка 99 · function

```
TSubclassOf<UMaterialInterface> UAvaMaskMaterialInstanceConstantFactory::GetSupportedMaterialClass() const
```

Возвращает результат UMaterialInstanceConstant::StaticClass без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 99–102

```
101 Возвращает UMaterialInstanceConstant::StaticClass()
```

<a id="sym-834054"></a>

## UAvaMaskMaterialInstanceConstantFactory::CreateMID

Plugins/VirtualProduction/Avalanche/Source/AvalancheMask/Private/Materials/AvaMaskMaterialFactory.cpp, строка 104 · function

```
UMaterialInstanceDynamic * UAvaMaskMaterialInstanceConstantFactory::CreateMID(UObject * InOuter,const TObjectPtr<UMaterialInterface> & InParentMaterial,const EBlendMode InBlendMode) const
```

AST · строки 104–127

```
109 Объявляет — const EBlendMode TargetBlendMode = UE::AvaMask::Internal::GetTargetBlendMode(InParentMaterial->GetBlendMode(), InBlendMode);
110 Объявляет — const bool bHasRequestedBlendMode = InParentMaterial->GetBlendMode() == TargetBlendMode;
111 Если (!bHasRequestedBlendMode)
114   Объявляет — UMaterialInstanceConstant* MIC = CreateMIC(InOuter, InParentMaterial, TargetBlendMode);
117   Если (!MIC)
119     Возвращает nullptr
123   Возвращает UMaterialInstanceDynamic::Create(MIC, InOuter)
126 Возвращает UMaterialInstanceDynamic::Create(InParentMaterial, InOuter)
```

<a id="sym-834055"></a>

## UAvaMaskMaterialInstanceConstantFactory::CreateMIC

Plugins/VirtualProduction/Avalanche/Source/AvalancheMask/Private/Materials/AvaMaskMaterialFactory.cpp, строка 129 · function

```
UMaterialInstanceConstant * UAvaMaskMaterialInstanceConstantFactory::CreateMIC(UObject * InOuter,const TObjectPtr<UMaterialInterface> & InParentMaterial,const EBlendMode InBlendMode) const
```

AST с фрагментами · строки 129–193

```
134 Объявляет — const EBlendMode TargetBlendMode = UE::AvaMask::Internal::GetTargetBlendMode(InParentMaterial->GetBlendMode(), InBlendMode);
136 Объявляет — FString ShortName;
137 Объявляет — FString OutputPath = UE::AvaMask::Private::GetMICOutputPath(InParentMaterial, TargetBlendMode, ShortName);
139 Если (UMaterialInstanceConstant* MIC = LoadObject<UMaterialInstanceConstant>(nullptr, *OutputPath))
141   Ветка препроцессора — #if WITH_EDITOR
142     Вызывает MIC->UpdateCachedData()
144   Возвращает MIC
147 Ветка препроцессора — #if WITH_EDITOR
148   Объявляет — FString FailureReason;
149   Записывает в OutputPath значение EditorScriptingHelpers::ConvertAnyPathToObjectPath(OutputPath, FailureReason)
150   Объявляет — const FAssetRegistryModule& AssetRegistryModule = FModuleManager::LoadModuleChecked<FAssetRegistryModule>("AssetRegistry");
151   Если (const FAssetData AssetData = AssetRegistryModule.Get().GetAssetByObjectPath(FSoftObjectPath(OutputPath)); AssetData.IsValid())
154     Вызывает UE_LOGF(LogAvaMask, Warning, "Failed to load MIC at path '%ls' but the asset itself exists.", *OutputPath)
155     Возвращает nullptr
159 Ветка препроцессора — #if WITH_EDITOR
161   Объявляет — IAssetTools& AssetTools = FModuleManager::Get().LoadModuleChecked<FAssetToolsModule>("AssetTools").Get();
163   Объявляет — UMaterialInstanceConstantFactoryNew* Factory = NewObject<UMaterialInstanceConstantFactoryNew>();
164   Записывает в Factory->InitialParent значение InParentMaterial
166   Объявляет — UMaterialInstanceConstant* MIC = Cast<UMaterialInstanceConstant>( AssetTools.CreateAsset( ShortName, FPackageName::GetLongPackagePath(OutputPath), UMaterialInstanceConstant::StaticClass(), Factory));
173   Записывает в MIC->BasePropertyOverrides.bOverride_BlendMode значение true
174   Записывает в MIC->BasePropertyOverrides.BlendMode значение TargetBlendMode
175   Записывает в MIC->BlendMode значение TargetBlendMode
177   Вызывает MIC->UpdateCachedData()
181   Объявляет — FEditorFileUtils::FPromptForCheckoutAndSaveParams SaveParams;
182   Записывает в SaveParams.bCheckDirty значение true
183   Записывает в SaveParams.bPromptToSave значение false
184   Вызывает FEditorFileUtils::PromptForCheckoutAndSave({ MIC->GetOutermost() }, SaveParams)
187   Возвращает MIC
189   Ветка препроцессора — #else
190     Вызывает UE_LOGF(LogAvaMask, Warning, "Can't create a MaterialInstanceConstant at runtime, ensure this is done at edit time first.")
191     Возвращает nullptr
```

<a id="sym-834056"></a>

## UAvaMaskMaterialInstanceDynamicFactory::GetSupportedMaterialClass

Plugins/VirtualProduction/Avalanche/Source/AvalancheMask/Private/Materials/AvaMaskMaterialFactory.cpp, строка 195 · function

```
TSubclassOf<UMaterialInterface> UAvaMaskMaterialInstanceDynamicFactory::GetSupportedMaterialClass() const
```

Возвращает результат UMaterialInstanceDynamic::StaticClass без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 195–198

```
197 Возвращает UMaterialInstanceDynamic::StaticClass()
```

<a id="sym-834057"></a>

## UAvaMaskMaterialInstanceDynamicFactory::CreateMID

Plugins/VirtualProduction/Avalanche/Source/AvalancheMask/Private/Materials/AvaMaskMaterialFactory.cpp, строка 200 · function

```
UMaterialInstanceDynamic * UAvaMaskMaterialInstanceDynamicFactory::CreateMID(UObject * InOuter,const TObjectPtr<UMaterialInterface> & InParentMaterial,const EBlendMode InBlendMode) const
```

AST · строки 200–220

```
205 Объявляет — const EBlendMode TargetBlendMode = UE::AvaMask::Internal::GetTargetBlendMode(InParentMaterial->GetBlendMode(), InBlendMode);
206 Объявляет — const bool bHasRequestedBlendMode = InParentMaterial->GetBlendMode() == TargetBlendMode;
207 Если (!bHasRequestedBlendMode)
210   Объявляет — UMaterialInterface* ParentAsset = UE::AvaMask::Internal::GetNonTransientParentMaterial(Cast<UMaterialInstance>(InParentMaterial));
213   Объявляет — UMaterialInstanceDynamic* MID = GetDefault<UAvaMaskMaterialInstanceConstantFactory>()->CreateMID(InOuter, ParentAsset, TargetBlendMode);
214   Вызывает MID->CopyInterpParameters(Cast<UMaterialInstance>(InParentMaterial))
215   Возвращает MID
219 Возвращает DuplicateObject<UMaterialInstanceDynamic>(Cast<UMaterialInstanceDynamic>(InParentMaterial), InOuter ? InOuter : InParentMaterial->GetOuter())
```

<a id="sym-834058"></a>

## UAvaMaskDesignedMaterialFactory::GetSupportedMaterialClass

Plugins/VirtualProduction/Avalanche/Source/AvalancheMask/Private/Materials/AvaMaskMaterialFactory.cpp, строка 222 · function

```
TSubclassOf<UMaterialInterface> UAvaMaskDesignedMaterialFactory::GetSupportedMaterialClass() const
```

Возвращает результат UDynamicMaterialInstance::StaticClass без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 222–225

```
224 Возвращает UDynamicMaterialInstance::StaticClass()
```

<a id="sym-834059"></a>

## UAvaMaskDesignedMaterialFactory::CreateMID

Plugins/VirtualProduction/Avalanche/Source/AvalancheMask/Private/Materials/AvaMaskMaterialFactory.cpp, строка 227 · function

```
UMaterialInstanceDynamic * UAvaMaskDesignedMaterialFactory::CreateMID(UObject * InOuter,const TObjectPtr<UMaterialInterface> & InParentMaterial,const EBlendMode InBlendMode) const
```

AST · строки 227–238

```
232 Если (UDynamicMaterialInstance* DesignedMaterial = Cast<UDynamicMaterialInstance>(InParentMaterial.Get()))
234   Возвращает DesignedMaterial
237 Возвращает nullptr
```

<a id="sym-834060"></a>

## UAvaMaskMaterialFactory::GetSupportedMaterialClass

Plugins/VirtualProduction/Avalanche/Source/AvalancheMask/Private/Materials/AvaMaskMaterialFactory.h, строка 40 · prototype

```
TSubclassOf<UMaterialInterface> UAvaMaskMaterialFactory::GetSupportedMaterialClass() const
```

[Разбор связанной реализации](symbols-0835.md#sym-834051)

<a id="sym-834061"></a>

## UAvaMaskMaterialFactory::CreateMID

Plugins/VirtualProduction/Avalanche/Source/AvalancheMask/Private/Materials/AvaMaskMaterialFactory.h, строка 41 · prototype

```
UMaterialInstanceDynamic * UAvaMaskMaterialFactory::CreateMID(UObject * InOuter,const TObjectPtr<UMaterialInterface> & InParentMaterial,const EBlendMode InBlendMode) const
```

[Разбор связанной реализации](symbols-0835.md#sym-834052)

<a id="sym-834062"></a>

## UAvaMaskMaterialInstanceConstantFactory::GetSupportedMaterialClass

Plugins/VirtualProduction/Avalanche/Source/AvalancheMask/Private/Materials/AvaMaskMaterialFactory.h, строка 52 · prototype

```
TSubclassOf<UMaterialInterface> UAvaMaskMaterialInstanceConstantFactory::GetSupportedMaterialClass() const
```

[Разбор связанной реализации](symbols-0835.md#sym-834053)

<a id="sym-834063"></a>

## UAvaMaskMaterialInstanceConstantFactory::CreateMID

Plugins/VirtualProduction/Avalanche/Source/AvalancheMask/Private/Materials/AvaMaskMaterialFactory.h, строка 53 · prototype

```
UMaterialInstanceDynamic * UAvaMaskMaterialInstanceConstantFactory::CreateMID(UObject * InOuter,const TObjectPtr<UMaterialInterface> & InParentMaterial,const EBlendMode InBlendMode) const
```

[Разбор связанной реализации](symbols-0835.md#sym-834054)

<a id="sym-834064"></a>

## UAvaMaskMaterialInstanceConstantFactory::CreateMIC

Plugins/VirtualProduction/Avalanche/Source/AvalancheMask/Private/Materials/AvaMaskMaterialFactory.h, строка 54 · prototype

```
UMaterialInstanceConstant * UAvaMaskMaterialInstanceConstantFactory::CreateMIC(UObject * InOuter,const TObjectPtr<UMaterialInterface> & InParentMaterial,const EBlendMode InBlendMode) const
```

[Разбор связанной реализации](symbols-0835.md#sym-834055)

<a id="sym-834065"></a>

## UAvaMaskMaterialInstanceDynamicFactory::GetSupportedMaterialClass

Plugins/VirtualProduction/Avalanche/Source/AvalancheMask/Private/Materials/AvaMaskMaterialFactory.h, строка 65 · prototype

```
TSubclassOf<UMaterialInterface> UAvaMaskMaterialInstanceDynamicFactory::GetSupportedMaterialClass() const
```

[Разбор связанной реализации](symbols-0835.md#sym-834056)

<a id="sym-834066"></a>

## UAvaMaskMaterialInstanceDynamicFactory::CreateMID

Plugins/VirtualProduction/Avalanche/Source/AvalancheMask/Private/Materials/AvaMaskMaterialFactory.h, строка 66 · prototype

```
UMaterialInstanceDynamic * UAvaMaskMaterialInstanceDynamicFactory::CreateMID(UObject * InOuter,const TObjectPtr<UMaterialInterface> & InParentMaterial,const EBlendMode InBlendMode) const
```

[Разбор связанной реализации](symbols-0835.md#sym-834057)

<a id="sym-834067"></a>

## UAvaMaskDesignedMaterialFactory::GetSupportedMaterialClass

Plugins/VirtualProduction/Avalanche/Source/AvalancheMask/Private/Materials/AvaMaskMaterialFactory.h, строка 77 · prototype

```
TSubclassOf<UMaterialInterface> UAvaMaskDesignedMaterialFactory::GetSupportedMaterialClass() const
```

[Разбор связанной реализации](symbols-0835.md#sym-834058)

<a id="sym-834068"></a>

## UAvaMaskDesignedMaterialFactory::CreateMID

Plugins/VirtualProduction/Avalanche/Source/AvalancheMask/Private/Materials/AvaMaskMaterialFactory.h, строка 78 · prototype

```
UMaterialInstanceDynamic * UAvaMaskDesignedMaterialFactory::CreateMID(UObject * InOuter,const TObjectPtr<UMaterialInterface> & InParentMaterial,const EBlendMode InBlendMode) const
```

[Разбор связанной реализации](symbols-0835.md#sym-834059)

<a id="sym-834069"></a>

## UAvaMaskMaterialInstanceProvider::FindOrAddMID

Plugins/VirtualProduction/Avalanche/Source/AvalancheMask/Private/Materials/AvaMaskMaterialInstanceSubsystem.cpp, строка 12 · function

```
UMaterialInstanceDynamic * UAvaMaskMaterialInstanceProvider::FindOrAddMID(UMaterialInterface * InParentMaterial,const uint32 & InInstanceKey,const EBlendMode InBlendMode)
```

AST с фрагментами · строки 12–70

```
17 Если (!ensureMsgf(InParentMaterial, TEXT("ParentMaterial was invalid.")))
19   Возвращает nullptr
22 Объявляет — FAvaMaskMaterialPermutations* MaterialPermutations = MaterialInstanceCache.Find(InParentMaterial);
23 Если (!MaterialPermutations)
25   Записывает в MaterialPermutations значение &MaterialInstanceCache.Add(InParentMaterial, { InParentMaterial, {} })
27 Вызывает check(MaterialPermutations)
29 Если (const TWeakObjectPtr<UMaterialInstanceDynamic>* WeakMaterialInstance = MaterialPermutations->Instances.Find(InInstanceKey))
31   Если (WeakMaterialInstance->IsValid())
33     Возвращает WeakMaterialInstance->Get()
39 Если (UAvaMaskMaterialInstanceProvider* Parent = ParentProvider.Get())
41   Если (UMaterialInstanceDynamic* ResultFromParentProvider = Parent->FindOrAddMID(InParentMaterial, InInstanceKey))
44     Вызывает MaterialPermutations->Instances.Emplace(InInstanceKey, DuplicateObject(ResultFromParentProvider, this))
45     Возвращает ResultFromParentProvider
49 Если (MaterialInstanceFactories.IsEmpty())
51   Вызывает UE_LOGF(LogAvaMask, Warning, "No MID found for the given key, and MaterialInstanceFactories is empty. Returning nullptr.")
52   Возвращает nullptr
56 Объявляет — UMaterialInstanceDynamic* MaterialInstance = nullptr;
57 Если (const TObjectPtr<UAvaMaskMaterialFactoryBase>* MaterialInstanceFactory = MaterialInstanceFactories.Find(InParentMaterial->GetClass()))
59   Записывает в MaterialInstance значение (*MaterialInstanceFactory)->CreateMID(this, InParentMaterial, InBlendMode)
61 Иначе
63   Вызывает UE_LOGF(LogAvaMask, Warning, "No UAvaMaskMaterialFactory was found for class '%ls', using UMaterialInstanceDynamic::Create", *InParentMaterial->StaticClass()->GetName())
64   Записывает в MaterialInstance значение UMaterialInstanceDynamic::Create(InParentMaterial, this)
67 Вызывает MaterialPermutations->Instances.Emplace(InInstanceKey, MaterialInstance)
69 Возвращает MaterialInstance
```

<a id="sym-834070"></a>

## UAvaMaskMaterialInstanceProvider::SetParent

Plugins/VirtualProduction/Avalanche/Source/AvalancheMask/Private/Materials/AvaMaskMaterialInstanceSubsystem.cpp, строка 72 · function

```
void UAvaMaskMaterialInstanceProvider::SetParent(UAvaMaskMaterialInstanceProvider * InParentProvider)
```

Выполняет присваивание ParentProvider из InParentProvider. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 72–75

```
74 Записывает в ParentProvider значение InParentProvider
```

<a id="sym-834071"></a>

## UAvaMaskMaterialInstanceProvider::SetFactories

Plugins/VirtualProduction/Avalanche/Source/AvalancheMask/Private/Materials/AvaMaskMaterialInstanceSubsystem.cpp, строка 77 · function

```
void UAvaMaskMaterialInstanceProvider::SetFactories(const TMap<TSubclassOf<UMaterialInterface>,TObjectPtr<UAvaMaskMaterialFactoryBase>> & InFactories)
```

Выполняет присваивание MaterialInstanceFactories из InFactories. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 77–80

```
79 Записывает в MaterialInstanceFactories значение InFactories
```

<a id="sym-834072"></a>

## UAvaMaskMaterialInstanceWorldSubsystem::Initialize

Plugins/VirtualProduction/Avalanche/Source/AvalancheMask/Private/Materials/AvaMaskMaterialInstanceSubsystem.cpp, строка 82 · function

```
void UAvaMaskMaterialInstanceWorldSubsystem::Initialize(FSubsystemCollectionBase & Collection)
```

AST · строки 82–90

```
84 Вызывает Super::Initialize(Collection)
86 Записывает в MaterialInstanceEngineSubsystem значение GEngine->GetEngineSubsystem<UAvaMaskMaterialInstanceSubsystem>()
88 Записывает в MaterialInstanceProvider значение NewObject<UAvaMaskMaterialInstanceProvider>(this)
89 Вызывает MaterialInstanceProvider->SetParent(MaterialInstanceEngineSubsystem->GetMaterialInstanceProvider())
```

<a id="sym-834073"></a>

## UAvaMaskMaterialInstanceWorldSubsystem::GetMaterialInstanceProvider

Plugins/VirtualProduction/Avalanche/Source/AvalancheMask/Private/Materials/AvaMaskMaterialInstanceSubsystem.cpp, строка 92 · function

```
UAvaMaskMaterialInstanceProvider * UAvaMaskMaterialInstanceWorldSubsystem::GetMaterialInstanceProvider() const
```

AST · строки 92–95

```
94 Возвращает MaterialInstanceProvider
```

<a id="sym-834074"></a>

## UAvaMaskMaterialInstanceSubsystem::Initialize

Plugins/VirtualProduction/Avalanche/Source/AvalancheMask/Private/Materials/AvaMaskMaterialInstanceSubsystem.cpp, строка 97 · function

```
void UAvaMaskMaterialInstanceSubsystem::Initialize(FSubsystemCollectionBase & Collection)
```

AST · строки 97–104

```
99 Вызывает Super::Initialize(Collection)
101 Записывает в MaterialInstanceProvider значение NewObject<UAvaMaskMaterialInstanceProvider>(this)
103 Вызывает FindMaterialFactories()
```

<a id="sym-834075"></a>

## UAvaMaskMaterialInstanceSubsystem::GetMaterialInstanceProvider

Plugins/VirtualProduction/Avalanche/Source/AvalancheMask/Private/Materials/AvaMaskMaterialInstanceSubsystem.cpp, строка 106 · function

```
UAvaMaskMaterialInstanceProvider * UAvaMaskMaterialInstanceSubsystem::GetMaterialInstanceProvider() const
```

AST · строки 106–109

```
108 Возвращает MaterialInstanceProvider
```

<a id="sym-834076"></a>

## UAvaMaskMaterialInstanceSubsystem::ClearCached

Plugins/VirtualProduction/Avalanche/Source/AvalancheMask/Private/Materials/AvaMaskMaterialInstanceSubsystem.cpp, строка 111 · function

```
void UAvaMaskMaterialInstanceSubsystem::ClearCached()
```

Передаёт управление MaterialInstanceProvider->MaterialInstanceCache.Reset без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 111–114

```
113 Вызывает MaterialInstanceProvider->MaterialInstanceCache.Reset()
```

<a id="sym-834077"></a>

## UAvaMaskMaterialInstanceSubsystem::FindMaterialFactories

Plugins/VirtualProduction/Avalanche/Source/AvalancheMask/Private/Materials/AvaMaskMaterialInstanceSubsystem.cpp, строка 116 · function

```
void UAvaMaskMaterialInstanceSubsystem::FindMaterialFactories()
```

AST с фрагментами · строки 116–137

```
118 Объявляет — TMap<TSubclassOf<UMaterialInterface>, TObjectPtr<UAvaMaskMaterialFactoryBase>> MaterialInstanceFactories;
119 Вызывает MaterialInstanceFactories.Reserve(16)
121 Перебор — for (const UClass* Class : TObjectRange<UClass>())
123   Если (Class->IsChildOf(UAvaMaskMaterialFactoryBase::StaticClass()) && !Class->HasAnyClassFlags(CLASS_Deprecated | CLASS_Abstract | CLASS_NotPlaceable) #if WITH_EDITOR && Class->ClassGeneratedBy == nullptr #endif )
130     Объявляет — UAvaMaskMaterialFactoryBase* FactoryCDO = Class->GetDefaultObject<UAvaMaskMaterialFactoryBase>();
131     Объявляет — TSubclassOf<UMaterialInterface> SupportedMaterialClass = FactoryCDO->GetSupportedMaterialClass();
132     Вызывает MaterialInstanceFactories.Emplace(SupportedMaterialClass, FactoryCDO)
136 Вызывает MaterialInstanceProvider->SetFactories(MaterialInstanceFactories)
```

<a id="sym-834078"></a>

## FAvaMask2DComponentMaterialPath::operator ==

Plugins/VirtualProduction/Avalanche/Source/AvalancheMask/Public/AvaMaskTypes.h, строка 27 · function

```
bool FAvaMask2DComponentMaterialPath::operator ==(const FAvaMask2DComponentMaterialPath & Other) const
```

AST · строки 27–30

```
29 Возвращает (Component == Other.Component) && (SlotIdx == Other.SlotIdx)
```

<a id="sym-834079"></a>

## GetTypeHash

Plugins/VirtualProduction/Avalanche/Source/AvalancheMask/Public/AvaMaskTypes.h, строка 33 · function

```
uint32 GetTypeHash(const FAvaMask2DComponentMaterialPath & MaterialPath)
```

AST · строки 33–36

```
35 Возвращает HashCombineFast(GetTypeHash(MaterialPath.Component), GetTypeHash(MaterialPath.SlotIdx))
```

<a id="sym-834080"></a>

## FAvaMask2DMaterialParameters::FAvaMask2DMaterialParameters

Plugins/VirtualProduction/Avalanche/Source/AvalancheMask/Public/AvaMaskTypes.h, строка 45 · prototype

```
PRAGMA_DISABLE_DEPRECATION_WARNINGS FAvaMask2DMaterialParameters::FAvaMask2DMaterialParameters()
```

Явное объявление · строки 45–45

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-834081"></a>

## FAvaMask2DMaterialParameters::FAvaMask2DMaterialParameters

Plugins/VirtualProduction/Avalanche/Source/AvalancheMask/Public/AvaMaskTypes.h, строка 46 · prototype

```
FAvaMask2DMaterialParameters::FAvaMask2DMaterialParameters(const FAvaMask2DMaterialParameters &)
```

Явное объявление · строки 46–46

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-834082"></a>

## FAvaMask2DMaterialParameters::FAvaMask2DMaterialParameters

Plugins/VirtualProduction/Avalanche/Source/AvalancheMask/Public/AvaMaskTypes.h, строка 47 · prototype

```
FAvaMask2DMaterialParameters::FAvaMask2DMaterialParameters(FAvaMask2DMaterialParameters &&)
```

Явное объявление · строки 47–47

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-834083"></a>

## FAvaMask2DMaterialParameters::operator =

Plugins/VirtualProduction/Avalanche/Source/AvalancheMask/Public/AvaMaskTypes.h, строка 48 · prototype

```
FAvaMask2DMaterialParameters & FAvaMask2DMaterialParameters::operator =(const FAvaMask2DMaterialParameters &)
```

Явное объявление · строки 48–48

```
Оператор задан по умолчанию. Компилятор формирует соответствующую специальную операцию для полей и базовых классов по правилам C++.
```

<a id="sym-834084"></a>

## FAvaMask2DMaterialParameters::operator =

Plugins/VirtualProduction/Avalanche/Source/AvalancheMask/Public/AvaMaskTypes.h, строка 49 · prototype

```
FAvaMask2DMaterialParameters & FAvaMask2DMaterialParameters::operator =(FAvaMask2DMaterialParameters &&)
```

Явное объявление · строки 49–49

```
Оператор задан по умолчанию. Компилятор формирует соответствующую специальную операцию для полей и базовых классов по правилам C++.
```

<a id="sym-834085"></a>

## FAvaMask2DMaterialParameters::HasSameParameters

Plugins/VirtualProduction/Avalanche/Source/AvalancheMask/Public/AvaMaskTypes.h, строка 52 · prototype

```
PRAGMA_ENABLE_DEPRECATION_WARNINGS bool FAvaMask2DMaterialParameters::HasSameParameters(const FAvaMask2DMaterialParameters & InOther) const
```

[Разбор связанной реализации](symbols-0834.md#sym-833468)

<a id="sym-834086"></a>

## FAvaMask2DMaterialParameters::ApplyToMID

Plugins/VirtualProduction/Avalanche/Source/AvalancheMask/Public/AvaMaskTypes.h, строка 106 · prototype

```
bool FAvaMask2DMaterialParameters::ApplyToMID(UMaterialInstanceDynamic * InMaterial) const
```

[Разбор связанной реализации](symbols-0834.md#sym-833469)

Комментарий исходника

```
Applies the current values of this struct to the given material parameters. Returns true if successful.
```

<a id="sym-834087"></a>

## FAvaMask2DMaterialParameters::StoreFromMaterial

Plugins/VirtualProduction/Avalanche/Source/AvalancheMask/Public/AvaMaskTypes.h, строка 109 · prototype

```
bool FAvaMask2DMaterialParameters::StoreFromMaterial(const UMaterialInterface * InMaterial)
```

[Разбор связанной реализации](symbols-0834.md#sym-833470)

Комментарий исходника

```
Set current values of the given material and stores it in the member variables of this struct. Returns true if successful.
```

<a id="sym-834088"></a>

## UAvaMask2DBaseModifier::PostEditChangeProperty

Plugins/VirtualProduction/Avalanche/Source/AvalancheMask/Public/Mask2D/AvaMask2DBaseModifier.h, строка 69 · prototype

```
UE_API void UAvaMask2DBaseModifier::PostEditChangeProperty(FPropertyChangedEvent & InPropertyChangedEvent)
```

[Разбор связанной реализации](symbols-0834.md#sym-833950)

<a id="sym-834089"></a>

## UAvaMask2DBaseModifier::UseParentChannel

Plugins/VirtualProduction/Avalanche/Source/AvalancheMask/Public/Mask2D/AvaMask2DBaseModifier.h, строка 73 · function

```
bool UAvaMask2DBaseModifier::UseParentChannel() const
```

AST · строки 73–76

```
75 Возвращает bUseParentChannel
```

<a id="sym-834090"></a>

## UAvaMask2DBaseModifier::SetUseParentChannel

Plugins/VirtualProduction/Avalanche/Source/AvalancheMask/Public/Mask2D/AvaMask2DBaseModifier.h, строка 77 · prototype

```
UE_API void UAvaMask2DBaseModifier::SetUseParentChannel(const bool bInUseParentChannel)
```

[Разбор связанной реализации](symbols-0834.md#sym-833934)

<a id="sym-834091"></a>

## UAvaMask2DBaseModifier::GetChannel

Plugins/VirtualProduction/Avalanche/Source/AvalancheMask/Public/Mask2D/AvaMask2DBaseModifier.h, строка 79 · prototype

```
UE_API const FName UAvaMask2DBaseModifier::GetChannel() const
```

[Разбор связанной реализации](symbols-0834.md#sym-833935)

<a id="sym-834092"></a>

## UAvaMask2DBaseModifier::SetChannel

Plugins/VirtualProduction/Avalanche/Source/AvalancheMask/Public/Mask2D/AvaMask2DBaseModifier.h, строка 80 · prototype

```
UE_API void UAvaMask2DBaseModifier::SetChannel(FName InChannel)
```

[Разбор связанной реализации](symbols-0834.md#sym-833936)

<a id="sym-834093"></a>

## UAvaMask2DBaseModifier::IsInverted

Plugins/VirtualProduction/Avalanche/Source/AvalancheMask/Public/Mask2D/AvaMask2DBaseModifier.h, строка 82 · function

```
bool UAvaMask2DBaseModifier::IsInverted() const
```

AST · строки 82–85

```
84 Возвращает bInverted
```

<a id="sym-834094"></a>

## UAvaMask2DBaseModifier::SetIsInverted

Plugins/VirtualProduction/Avalanche/Source/AvalancheMask/Public/Mask2D/AvaMask2DBaseModifier.h, строка 86 · prototype

```
UE_API void UAvaMask2DBaseModifier::SetIsInverted(const bool bInInvert)
```

[Разбор связанной реализации](symbols-0834.md#sym-833937)

<a id="sym-834095"></a>

## UAvaMask2DBaseModifier::UseBlur

Plugins/VirtualProduction/Avalanche/Source/AvalancheMask/Public/Mask2D/AvaMask2DBaseModifier.h, строка 88 · function

```
bool UAvaMask2DBaseModifier::UseBlur() const
```

AST · строки 88–91

```
90 Возвращает bUseBlur
```

<a id="sym-834096"></a>

## UAvaMask2DBaseModifier::UseBlur

Plugins/VirtualProduction/Avalanche/Source/AvalancheMask/Public/Mask2D/AvaMask2DBaseModifier.h, строка 92 · prototype

```
UE_API void UAvaMask2DBaseModifier::UseBlur(bool bInUseBlur)
```

[Разбор связанной реализации](symbols-0834.md#sym-833938)

<a id="sym-834097"></a>

## UAvaMask2DBaseModifier::GetBlurStrength

Plugins/VirtualProduction/Avalanche/Source/AvalancheMask/Public/Mask2D/AvaMask2DBaseModifier.h, строка 94 · function

```
float UAvaMask2DBaseModifier::GetBlurStrength() const
```

AST · строки 94–97

```
96 Возвращает BlurStrength
```

<a id="sym-834098"></a>

## UAvaMask2DBaseModifier::SetBlurStrength

Plugins/VirtualProduction/Avalanche/Source/AvalancheMask/Public/Mask2D/AvaMask2DBaseModifier.h, строка 98 · prototype

```
UE_API void UAvaMask2DBaseModifier::SetBlurStrength(float InBlurStrength)
```

[Разбор связанной реализации](symbols-0834.md#sym-833939)

<a id="sym-834099"></a>

## UAvaMask2DBaseModifier::UseFeathering

Plugins/VirtualProduction/Avalanche/Source/AvalancheMask/Public/Mask2D/AvaMask2DBaseModifier.h, строка 100 · function

```
bool UAvaMask2DBaseModifier::UseFeathering() const
```

AST · строки 100–103

```
102 Возвращает bUseFeathering
```

<a id="sym-834100"></a>

## UAvaMask2DBaseModifier::UseFeathering

Plugins/VirtualProduction/Avalanche/Source/AvalancheMask/Public/Mask2D/AvaMask2DBaseModifier.h, строка 104 · prototype

```
UE_API void UAvaMask2DBaseModifier::UseFeathering(bool bInUseFeathering)
```

[Разбор связанной реализации](symbols-0834.md#sym-833940)

<a id="sym-834101"></a>

## UAvaMask2DBaseModifier::GetOuterFeatherRadius

Plugins/VirtualProduction/Avalanche/Source/AvalancheMask/Public/Mask2D/AvaMask2DBaseModifier.h, строка 106 · function

```
int32 UAvaMask2DBaseModifier::GetOuterFeatherRadius() const
```

AST · строки 106–109

```
108 Возвращает OuterFeatherRadius
```

<a id="sym-834102"></a>

## UAvaMask2DBaseModifier::SetOuterFeatherRadius

Plugins/VirtualProduction/Avalanche/Source/AvalancheMask/Public/Mask2D/AvaMask2DBaseModifier.h, строка 110 · prototype

```
UE_API void UAvaMask2DBaseModifier::SetOuterFeatherRadius(int32 InFeatherRadius)
```

[Разбор связанной реализации](symbols-0834.md#sym-833941)

<a id="sym-834103"></a>

## UAvaMask2DBaseModifier::GetInnerFeatherRadius

Plugins/VirtualProduction/Avalanche/Source/AvalancheMask/Public/Mask2D/AvaMask2DBaseModifier.h, строка 112 · function

```
int32 UAvaMask2DBaseModifier::GetInnerFeatherRadius() const
```

AST · строки 112–115

```
114 Возвращает InnerFeatherRadius
```

<a id="sym-834104"></a>

## UAvaMask2DBaseModifier::SetInnerFeatherRadius

Plugins/VirtualProduction/Avalanche/Source/AvalancheMask/Public/Mask2D/AvaMask2DBaseModifier.h, строка 116 · prototype

```
UE_API void UAvaMask2DBaseModifier::SetInnerFeatherRadius(int32 InFeatherRadius)
```

[Разбор связанной реализации](symbols-0834.md#sym-833942)

<a id="sym-834105"></a>

## UAvaMask2DBaseModifier::GenerateUniqueMaskName

Plugins/VirtualProduction/Avalanche/Source/AvalancheMask/Public/Mask2D/AvaMask2DBaseModifier.h, строка 119 · prototype

```
UE_API FName UAvaMask2DBaseModifier::GenerateUniqueMaskName() const
```

[Разбор связанной реализации](symbols-0834.md#sym-833963)

Комментарий исходника

```
Utility to generate a unique mask name based on the associated Actor
```

<a id="sym-834106"></a>

## UAvaMask2DBaseModifier::FindMaskModifierOnActor

Plugins/VirtualProduction/Avalanche/Source/AvalancheMask/Public/Mask2D/AvaMask2DBaseModifier.h, строка 122 · prototype

```
UE_API UAvaMask2DBaseModifier * UAvaMask2DBaseModifier::FindMaskModifierOnActor(const AActor * InActor)
```

[Разбор связанной реализации](symbols-0834.md#sym-833964)

Комментарий исходника

```
Utility to find an existing modifier on the provided actor or it's parent
```

<a id="sym-834107"></a>

## UAvaMask2DBaseModifier::ForEachUsedCanvasName

Plugins/VirtualProduction/Avalanche/Source/AvalancheMask/Public/Mask2D/AvaMask2DBaseModifier.h, строка 126 · prototype

```
UE_API bool UAvaMask2DBaseModifier::ForEachUsedCanvasName(TFunctionRef<bool (FName)> InFunc) const
```

[Разбор связанной реализации](symbols-0834.md#sym-833965)

Комментарий исходника

```
~ Begin IGeometryMaskClient
```

<a id="sym-834108"></a>

## UAvaMask2DBaseModifier::OnModifierCDOSetup

Plugins/VirtualProduction/Avalanche/Source/AvalancheMask/Public/Mask2D/AvaMask2DBaseModifier.h, строка 130 · prototype

```
UE_API void UAvaMask2DBaseModifier::OnModifierCDOSetup(FActorModifierCoreMetadata & InMetadata)
```

[Разбор связанной реализации](symbols-0834.md#sym-833966)

Комментарий исходника

```
~ Begin UActorModifierCoreBase
```

<a id="sym-834109"></a>

## UAvaMask2DBaseModifier::OnModifierAdded

Plugins/VirtualProduction/Avalanche/Source/AvalancheMask/Public/Mask2D/AvaMask2DBaseModifier.h, строка 131 · prototype

```
UE_API void UAvaMask2DBaseModifier::OnModifierAdded(EActorModifierCoreEnableReason InReason)
```

[Разбор связанной реализации](symbols-0834.md#sym-833951)

<a id="sym-834110"></a>

## UAvaMask2DBaseModifier::OnModifierRemoved

Plugins/VirtualProduction/Avalanche/Source/AvalancheMask/Public/Mask2D/AvaMask2DBaseModifier.h, строка 132 · prototype

```
UE_API void UAvaMask2DBaseModifier::OnModifierRemoved(EActorModifierCoreDisableReason InReason)
```

[Разбор связанной реализации](symbols-0834.md#sym-833952)

<a id="sym-834111"></a>

## UAvaMask2DBaseModifier::OnModifiedActorTransformed

Plugins/VirtualProduction/Avalanche/Source/AvalancheMask/Public/Mask2D/AvaMask2DBaseModifier.h, строка 133 · prototype

```
UE_API void UAvaMask2DBaseModifier::OnModifiedActorTransformed()
```

[Разбор связанной реализации](symbols-0834.md#sym-833954)

<a id="sym-834112"></a>

## UAvaMask2DBaseModifier::RestorePreState

Plugins/VirtualProduction/Avalanche/Source/AvalancheMask/Public/Mask2D/AvaMask2DBaseModifier.h, строка 134 · prototype

```
UE_API void UAvaMask2DBaseModifier::RestorePreState()
```

[Разбор связанной реализации](symbols-0834.md#sym-833955)

<a id="sym-834113"></a>

## UAvaMask2DBaseModifier::Apply

Plugins/VirtualProduction/Avalanche/Source/AvalancheMask/Public/Mask2D/AvaMask2DBaseModifier.h, строка 135 · prototype

```
UE_API void UAvaMask2DBaseModifier::Apply()
```

[Разбор связанной реализации](symbols-0834.md#sym-833956)

<a id="sym-834114"></a>

## UAvaMask2DBaseModifier::OnSceneTreeTrackedActorParentChanged

Plugins/VirtualProduction/Avalanche/Source/AvalancheMask/Public/Mask2D/AvaMask2DBaseModifier.h, строка 139 · prototype

```
UE_API void UAvaMask2DBaseModifier::OnSceneTreeTrackedActorParentChanged(int32 InIdx,const TArray<TWeakObjectPtr<AActor>> & InPreviousParentActor,const TArray<TWeakObjectPtr<AActor>> & InNewParentActor)
```

[Разбор связанной реализации](symbols-0834.md#sym-833960)

Комментарий исходника

```
~ Begin IAvaSceneTreeUpdateModifierExtension
```

<a id="sym-834115"></a>

## UAvaMask2DBaseModifier::OnSceneTreeTrackedActorChildrenChanged

Plugins/VirtualProduction/Avalanche/Source/AvalancheMask/Public/Mask2D/AvaMask2DBaseModifier.h, строка 140 · prototype

```
UE_API void UAvaMask2DBaseModifier::OnSceneTreeTrackedActorChildrenChanged(int32 InIdx,const TSet<TWeakObjectPtr<AActor>> & InPreviousChildrenActors,const TSet<TWeakObjectPtr<AActor>> & InNewChildrenActors)
```

[Разбор связанной реализации](symbols-0834.md#sym-833961)

<a id="sym-834116"></a>

## UAvaMask2DBaseModifier::OnRenderStateUpdated

Plugins/VirtualProduction/Avalanche/Source/AvalancheMask/Public/Mask2D/AvaMask2DBaseModifier.h, строка 144 · prototype

```
UE_API void UAvaMask2DBaseModifier::OnRenderStateUpdated(AActor * InActor,UActorComponent * InComponent)
```

[Разбор связанной реализации](symbols-0834.md#sym-833962)

Комментарий исходника

```
~ Begin IAvaRenderStateUpdateExtension
```

<a id="sym-834117"></a>

## UAvaMask2DBaseModifier::SaveActorPreState

Plugins/VirtualProduction/Avalanche/Source/AvalancheMask/Public/Mask2D/AvaMask2DBaseModifier.h, строка 148 · prototype

```
UE_API void UAvaMask2DBaseModifier::SaveActorPreState(AActor * InActor,FAvaMask2DActorData & InActorData)
```

[Разбор связанной реализации](symbols-0834.md#sym-833957)

<a id="sym-834118"></a>

## UAvaMask2DBaseModifier::RestoreActorPreState

Plugins/VirtualProduction/Avalanche/Source/AvalancheMask/Public/Mask2D/AvaMask2DBaseModifier.h, строка 151 · prototype

```
UE_API void UAvaMask2DBaseModifier::RestoreActorPreState(AActor * InActor,FAvaMask2DActorData & InActorData)
```

[Разбор связанной реализации](symbols-0834.md#sym-833958)

<a id="sym-834119"></a>

## UAvaMask2DBaseModifier::OnUseParentChannelChanged

Plugins/VirtualProduction/Avalanche/Source/AvalancheMask/Public/Mask2D/AvaMask2DBaseModifier.h, строка 153 · prototype

```
UE_API void UAvaMask2DBaseModifier::OnUseParentChannelChanged()
```

[Разбор связанной реализации](symbols-0834.md#sym-833976)

<a id="sym-834120"></a>

## UAvaMask2DBaseModifier::OnChannelChanged

Plugins/VirtualProduction/Avalanche/Source/AvalancheMask/Public/Mask2D/AvaMask2DBaseModifier.h, строка 154 · prototype

```
UE_API void UAvaMask2DBaseModifier::OnChannelChanged()
```

[Разбор связанной реализации](symbols-0834.md#sym-833973)

<a id="sym-834121"></a>

## UAvaMask2DBaseModifier::OnInvertedChanged

Plugins/VirtualProduction/Avalanche/Source/AvalancheMask/Public/Mask2D/AvaMask2DBaseModifier.h, строка 155 · prototype

```
UE_API void UAvaMask2DBaseModifier::OnInvertedChanged()
```

[Разбор связанной реализации](symbols-0834.md#sym-833974)

<a id="sym-834122"></a>

## UAvaMask2DBaseModifier::OnBlurChanged

Plugins/VirtualProduction/Avalanche/Source/AvalancheMask/Public/Mask2D/AvaMask2DBaseModifier.h, строка 156 · prototype

```
UE_API void UAvaMask2DBaseModifier::OnBlurChanged()
```

[Разбор связанной реализации](symbols-0834.md#sym-833943)

<a id="sym-834123"></a>

## UAvaMask2DBaseModifier::OnFeatherChanged

Plugins/VirtualProduction/Avalanche/Source/AvalancheMask/Public/Mask2D/AvaMask2DBaseModifier.h, строка 157 · prototype

```
UE_API void UAvaMask2DBaseModifier::OnFeatherChanged()
```

[Разбор связанной реализации](symbols-0834.md#sym-833944)

<a id="sym-834124"></a>

## UAvaMask2DBaseModifier::OnCanvasChanged

Plugins/VirtualProduction/Avalanche/Source/AvalancheMask/Public/Mask2D/AvaMask2DBaseModifier.h, строка 158 · prototype

```
UE_API void UAvaMask2DBaseModifier::OnCanvasChanged()
```

[Разбор связанной реализации](symbols-0834.md#sym-833945)

<a id="sym-834125"></a>

## UAvaMask2DBaseModifier::UpdateCanvas

Plugins/VirtualProduction/Avalanche/Source/AvalancheMask/Public/Mask2D/AvaMask2DBaseModifier.h, строка 160 · prototype

```
UE_API void UAvaMask2DBaseModifier::UpdateCanvas()
```

[Разбор связанной реализации](symbols-0834.md#sym-833946)

<a id="sym-834126"></a>

## UAvaMask2DBaseModifier::CanvasParamsToLocal

Plugins/VirtualProduction/Avalanche/Source/AvalancheMask/Public/Mask2D/AvaMask2DBaseModifier.h, строка 166 · prototype

```
UE_API void UAvaMask2DBaseModifier::CanvasParamsToLocal(bool bInResolveCanvas=true)
```

[Разбор связанной реализации](symbols-0834.md#sym-833947)

Комментарий исходника

```
Stores specific properties on the canvas locally. 
@param bInResolveCanvas whether to resolve canvas if the cached one is not valid
```

<a id="sym-834127"></a>

## UAvaMask2DBaseModifier::LocalParamsToCanvas

Plugins/VirtualProduction/Avalanche/Source/AvalancheMask/Public/Mask2D/AvaMask2DBaseModifier.h, строка 169 · prototype

```
UE_API void UAvaMask2DBaseModifier::LocalParamsToCanvas()
```

[Разбор связанной реализации](symbols-0834.md#sym-833948)

Комментарий исходника

```
Apply locally stored parameters to the canvas.
```

<a id="sym-834128"></a>

## UAvaMask2DBaseModifier::SetupChannelName

Plugins/VirtualProduction/Avalanche/Source/AvalancheMask/Public/Mask2D/AvaMask2DBaseModifier.h, строка 171 · prototype

```
UE_API void UAvaMask2DBaseModifier::SetupChannelName()
```

[Разбор связанной реализации](symbols-0834.md#sym-833975)

<a id="sym-834129"></a>

## UAvaMask2DBaseModifier::SetupMaskComponent

Plugins/VirtualProduction/Avalanche/Source/AvalancheMask/Public/Mask2D/AvaMask2DBaseModifier.h, строка 172 · prototype

```
UE_API void UAvaMask2DBaseModifier::SetupMaskComponent(UActorComponent * InComponent)
```

[Разбор связанной реализации](symbols-0834.md#sym-833971)

<a id="sym-834130"></a>

## UAvaMask2DBaseModifier::RemoveFromActor

Plugins/VirtualProduction/Avalanche/Source/AvalancheMask/Public/Mask2D/AvaMask2DBaseModifier.h, строка 173 · prototype

```
UE_API void UAvaMask2DBaseModifier::RemoveFromActor(AActor * InActor)
```

[Разбор связанной реализации](symbols-0834.md#sym-833972)

<a id="sym-834131"></a>

## UAvaMask2DBaseModifier::OnMaskSetCanvas

Plugins/VirtualProduction/Avalanche/Source/AvalancheMask/Public/Mask2D/AvaMask2DBaseModifier.h, строка 176 · prototype

```
UE_API void UAvaMask2DBaseModifier::OnMaskSetCanvas(const UGeometryMaskCanvas * InCanvas,AActor * InActor)
```

[Разбор связанной реализации](symbols-0834.md#sym-833977)

<a id="sym-834132"></a>

## UAvaMask2DBaseModifier::FindOrAddMaskComponent

Plugins/VirtualProduction/Avalanche/Source/AvalancheMask/Public/Mask2D/AvaMask2DBaseModifier.h, строка 178 · prototype

```
UE_API UActorComponent * UAvaMask2DBaseModifier::FindOrAddMaskComponent(TSubclassOf<UActorComponent> InComponentClass,AActor * InActor)
```

[Разбор связанной реализации](symbols-0834.md#sym-833967)

<a id="sym-834133"></a>

## UAvaMask2DBaseModifier::FindOrAddMaskComponent

Plugins/VirtualProduction/Avalanche/Source/AvalancheMask/Public/Mask2D/AvaMask2DBaseModifier.h, строка 181 · function

```
InComponentClass * UAvaMask2DBaseModifier::FindOrAddMaskComponent(AActor * InActor)
```

AST · строки 181–184

```
183 Возвращает Cast<InComponentClass>(FindOrAddMaskComponent(InComponentClass::StaticClass(), InActor))
```

<a id="sym-834134"></a>

## UAvaMask2DBaseModifier::ActorSupportsMaskReadWrite

Plugins/VirtualProduction/Avalanche/Source/AvalancheMask/Public/Mask2D/AvaMask2DBaseModifier.h, строка 186 · prototype

```
UE_API bool UAvaMask2DBaseModifier::ActorSupportsMaskReadWrite(const AActor * InActor)
```

[Разбор связанной реализации](symbols-0834.md#sym-833968)

<a id="sym-834135"></a>

## UAvaMask2DBaseModifier::TryResolveParentChannel

Plugins/VirtualProduction/Avalanche/Source/AvalancheMask/Public/Mask2D/AvaMask2DBaseModifier.h, строка 189 · prototype

```
UE_API bool UAvaMask2DBaseModifier::TryResolveParentChannel()
```

[Разбор связанной реализации](symbols-0834.md#sym-833969)

Комментарий исходника

```
Returns true if parent channel was found
```

<a id="sym-834136"></a>

## UAvaMask2DBaseModifier::GetGeometryMaskWorldSubsystem

Plugins/VirtualProduction/Avalanche/Source/AvalancheMask/Public/Mask2D/AvaMask2DBaseModifier.h, строка 192 · prototype

```
UGeometryMaskWorldSubsystem * UAvaMask2DBaseModifier::GetGeometryMaskWorldSubsystem(const ULevel ** OutLevel=nullptr) const
```

[Разбор связанной реализации](symbols-0834.md#sym-833970)

Комментарий исходника

```
Returns world subsystem and, optionally, the level for this modifier
```

<a id="sym-834137"></a>

## UAvaMask2DBaseModifier::TryResolveCanvas

Plugins/VirtualProduction/Avalanche/Source/AvalancheMask/Public/Mask2D/AvaMask2DBaseModifier.h, строка 194 · prototype

```
UE_API void UAvaMask2DBaseModifier::TryResolveCanvas()
```

[Разбор связанной реализации](symbols-0834.md#sym-833978)

<a id="sym-834138"></a>

## UAvaMask2DBaseModifier::TryResolveCanvasTexture

Plugins/VirtualProduction/Avalanche/Source/AvalancheMask/Public/Mask2D/AvaMask2DBaseModifier.h, строка 197 · prototype

```
UE_API UTexture * UAvaMask2DBaseModifier::TryResolveCanvasTexture(AActor * InActor,FAvaMask2DActorData & InActorData)
```

[Разбор связанной реализации](symbols-0834.md#sym-833979)

<a id="sym-834139"></a>

## UAvaMask2DBaseModifier::GetObjectHandleSubsystem

Plugins/VirtualProduction/Avalanche/Source/AvalancheMask/Public/Mask2D/AvaMask2DBaseModifier.h, строка 200 · prototype

```
UE_API UAvaObjectHandleSubsystem * UAvaMask2DBaseModifier::GetObjectHandleSubsystem()
```

[Разбор связанной реализации](symbols-0834.md#sym-833980)

<a id="sym-834140"></a>

## UAvaMask2DBaseModifier::GetMaterialInstanceSubsystem

Plugins/VirtualProduction/Avalanche/Source/AvalancheMask/Public/Mask2D/AvaMask2DBaseModifier.h, строка 202 · prototype

```
UE_API UAvaMaskMaterialInstanceSubsystem * UAvaMask2DBaseModifier::GetMaterialInstanceSubsystem()
```

[Разбор связанной реализации](symbols-0834.md#sym-833981)

<a id="sym-834141"></a>

## UAvaMask2DBaseModifier::GetCurrentCanvas

Plugins/VirtualProduction/Avalanche/Source/AvalancheMask/Public/Mask2D/AvaMask2DBaseModifier.h, строка 208 · prototype

```
UE_API UGeometryMaskCanvas * UAvaMask2DBaseModifier::GetCurrentCanvas(bool bInResolveCanvas=true)
```

[Разбор связанной реализации](symbols-0834.md#sym-833982)

Комментарий исходника

```
Returns or resolves the currently referenced canvas. 
@param bInResolveCanvas whether to resolve for a new canvas if the cached canvas is not valid
```

<a id="sym-834142"></a>

## UAvaMask2DBaseModifier::OnMaterialsChanged

Plugins/VirtualProduction/Avalanche/Source/AvalancheMask/Public/Mask2D/AvaMask2DBaseModifier.h, строка 211 · prototype

```
UE_API void UAvaMask2DBaseModifier::OnMaterialsChanged(UObject * InMaterialOwner,const TArray<TSharedPtr<IAvaMaskMaterialHandle>> & InMaterialHandles)
```

[Разбор связанной реализации](symbols-0834.md#sym-833983)

<a id="sym-834143"></a>

## UAvaMask2DBaseModifier::RestoreActors

Plugins/VirtualProduction/Avalanche/Source/AvalancheMask/Public/Mask2D/AvaMask2DBaseModifier.h, строка 215 · prototype

```
UE_API void UAvaMask2DBaseModifier::RestoreActors()
```

[Разбор связанной реализации](symbols-0834.md#sym-833984)

Комментарий исходника

```
Restores modified actors to their original state and clears cache data
```

<a id="sym-834144"></a>

## UAvaMask2DBaseModifier::ResetCanvas

Plugins/VirtualProduction/Avalanche/Source/AvalancheMask/Public/Mask2D/AvaMask2DBaseModifier.h, строка 218 · prototype

```
UE_API void UAvaMask2DBaseModifier::ResetCanvas()
```

[Разбор связанной реализации](symbols-0834.md#sym-833985)

Комментарий исходника

```
Called to reset the canvas. Calls OnCanvasReset
```

<a id="sym-834145"></a>

## UAvaMask2DBaseModifier::OnCanvasSet

Plugins/VirtualProduction/Avalanche/Source/AvalancheMask/Public/Mask2D/AvaMask2DBaseModifier.h, строка 221 · function

```
void UAvaMask2DBaseModifier::OnCanvasSet(TNotNull<UGeometryMaskCanvas * > InCanvas)
```

AST · строки 221–223

```
222 Пустое тело функции.
```

<a id="sym-834146"></a>

## UAvaMask2DBaseModifier::OnCanvasReset

Plugins/VirtualProduction/Avalanche/Source/AvalancheMask/Public/Mask2D/AvaMask2DBaseModifier.h, строка 226 · function

```
void UAvaMask2DBaseModifier::OnCanvasReset()
```

AST · строки 226–228

```
227 Пустое тело функции.
```

<a id="sym-834147"></a>

## UAvaMask2DBaseModifier::VisualizeMask

Plugins/VirtualProduction/Avalanche/Source/AvalancheMask/Public/Mask2D/AvaMask2DBaseModifier.h, строка 232 · prototype

```
UE_API void UAvaMask2DBaseModifier::VisualizeMask()
```

[Разбор связанной реализации](symbols-0834.md#sym-833949)

<a id="sym-834148"></a>

## FAvaMask2DMaskState::FAvaMask2DMaskState

Plugins/VirtualProduction/Avalanche/Source/AvalancheMask/Public/Mask2D/AvaMask2DMaskState.h, строка 20 · prototype

```
FAvaMask2DMaskState::FAvaMask2DMaskState()
```

Явное объявление · строки 20–20

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-834149"></a>

## FAvaMask2DMaskState::Apply

Plugins/VirtualProduction/Avalanche/Source/AvalancheMask/Public/Mask2D/AvaMask2DMaskState.h, строка 23 · prototype

```
void FAvaMask2DMaskState::Apply(UMaterialInstanceDynamic * InMaterial) const
```

[Разбор связанной реализации](symbols-0834.md#sym-833986)

Комментарий исходника

```
Applies this state to the given material
```

<a id="sym-834150"></a>

## FAvaMask2DMaskState::Store

Plugins/VirtualProduction/Avalanche/Source/AvalancheMask/Public/Mask2D/AvaMask2DMaskState.h, строка 26 · prototype

```
void FAvaMask2DMaskState::Store(UMaterialInstanceDynamic * InMaterial)
```

[Разбор связанной реализации](symbols-0834.md#sym-833987)

Комментарий исходника

```
Stores the given material's mask state
```

<a id="sym-834151"></a>

## FAvaMask2DMaterialSlotId::FAvaMask2DMaterialSlotId

Plugins/VirtualProduction/Avalanche/Source/AvalancheMask/Public/Mask2D/AvaMask2DMaskState.h, строка 45 · prototype

```
FAvaMask2DMaterialSlotId::FAvaMask2DMaterialSlotId()
```

Явное объявление · строки 45–45

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-834152"></a>

## FAvaMask2DMaterialSlotId::FAvaMask2DMaterialSlotId

Plugins/VirtualProduction/Avalanche/Source/AvalancheMask/Public/Mask2D/AvaMask2DMaskState.h, строка 47 · prototype

```
FAvaMask2DMaterialSlotId::FAvaMask2DMaterialSlotId(FString && InMaterialContainerPath,const FAvaMaterialBridgeSlotId & InSlotId,const UMaterialInterface * InMaterial)
```

[Разбор связанной реализации](symbols-0834.md#sym-833988)

<a id="sym-834153"></a>

## FAvaMask2DMaterialSlotId::operator ==

Plugins/VirtualProduction/Avalanche/Source/AvalancheMask/Public/Mask2D/AvaMask2DMaskState.h, строка 49 · prototype

```
bool FAvaMask2DMaterialSlotId::operator ==(const FAvaMask2DMaterialSlotId & InOther) const
```

[Разбор связанной реализации](symbols-0834.md#sym-833989)

<a id="sym-834154"></a>

## FAvaMask2DMaterialMaskState::FAvaMask2DMaterialMaskState

Plugins/VirtualProduction/Avalanche/Source/AvalancheMask/Public/Mask2D/AvaMask2DMaskState.h, строка 73 · prototype

```
FAvaMask2DMaterialMaskState::FAvaMask2DMaterialMaskState()
```

Явное объявление · строки 73–73

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-834155"></a>

## FAvaMask2DMaterialMaskState::FAvaMask2DMaterialMaskState

Plugins/VirtualProduction/Avalanche/Source/AvalancheMask/Public/Mask2D/AvaMask2DMaskState.h, строка 75 · prototype

```
FAvaMask2DMaterialMaskState::FAvaMask2DMaterialMaskState(const FAvaMask2DMaterialSlotId & InSlotId)
```

[Разбор связанной реализации](symbols-0834.md#sym-833990)

<a id="sym-834156"></a>

## FAvaMask2DMaterialMaskState::operator ==

Plugins/VirtualProduction/Avalanche/Source/AvalancheMask/Public/Mask2D/AvaMask2DMaskState.h, строка 77 · prototype

```
bool FAvaMask2DMaterialMaskState::operator ==(const FAvaMask2DMaterialSlotId & InSlotId) const
```

[Разбор связанной реализации](symbols-0834.md#sym-833991)

<a id="sym-834157"></a>

## FAvaMask2DMaterialMaskState::Apply

Plugins/VirtualProduction/Avalanche/Source/AvalancheMask/Public/Mask2D/AvaMask2DMaskState.h, строка 80 · prototype

```
void FAvaMask2DMaterialMaskState::Apply() const
```

[Разбор связанной реализации](symbols-0834.md#sym-833992)

Комментарий исходника

```
Applies the mask state to the material
```

<a id="sym-834158"></a>

## FAvaMask2DMaterialMaskState::Store

Plugins/VirtualProduction/Avalanche/Source/AvalancheMask/Public/Mask2D/AvaMask2DMaskState.h, строка 83 · prototype

```
void FAvaMask2DMaterialMaskState::Store()
```

[Разбор связанной реализации](symbols-0834.md#sym-833993)

Комментарий исходника

```
Stores the material's mask state
```

<a id="sym-834159"></a>

## FAvaMask2DMaterialMaskState::IsDependentOf

Plugins/VirtualProduction/Avalanche/Source/AvalancheMask/Public/Mask2D/AvaMask2DMaskState.h, строка 86 · prototype

```
bool FAvaMask2DMaterialMaskState::IsDependentOf(UMaterialInterface * InMaterial) const
```

[Разбор связанной реализации](symbols-0834.md#sym-833994)

Комментарий исходника

```
Determines whether this material is dependent of the given material interface
```

<a id="sym-834160"></a>

## UAvaMask2DReadModifier::PostEditChangeProperty

Plugins/VirtualProduction/Avalanche/Source/AvalancheMask/Public/Mask2D/AvaMask2DReadModifier.h, строка 54 · prototype

```
UE_API void UAvaMask2DReadModifier::PostEditChangeProperty(FPropertyChangedEvent & InPropertyChangedEvent)
```

[Разбор связанной реализации](symbols-0834.md#sym-833996)

<a id="sym-834161"></a>

## UAvaMask2DReadModifier::GetBaseOpacity

Plugins/VirtualProduction/Avalanche/Source/AvalancheMask/Public/Mask2D/AvaMask2DReadModifier.h, строка 58 · function

```
float UAvaMask2DReadModifier::GetBaseOpacity() const
```

AST · строки 58–61

```
60 Возвращает BaseOpacity
```

<a id="sym-834162"></a>

## UAvaMask2DReadModifier::SetBaseOpacity

Plugins/VirtualProduction/Avalanche/Source/AvalancheMask/Public/Mask2D/AvaMask2DReadModifier.h, строка 62 · prototype

```
UE_API void UAvaMask2DReadModifier::SetBaseOpacity(float InBaseOpacity)
```

[Разбор связанной реализации](symbols-0834.md#sym-833995)

<a id="sym-834163"></a>

## UAvaMask2DReadModifier::ForEachUsedCanvasName

Plugins/VirtualProduction/Avalanche/Source/AvalancheMask/Public/Mask2D/AvaMask2DReadModifier.h, строка 66 · prototype

```
UE_API bool UAvaMask2DReadModifier::ForEachUsedCanvasName(TFunctionRef<bool (FName)> InFunc) const
```

[Разбор связанной реализации](symbols-0835.md#sym-834013)

Комментарий исходника

```
~ Begin IGeometryMaskClient
```

<a id="sym-834164"></a>

## UAvaMask2DReadModifier::OnModifierCDOSetup

Plugins/VirtualProduction/Avalanche/Source/AvalancheMask/Public/Mask2D/AvaMask2DReadModifier.h, строка 70 · prototype

```
UE_API void UAvaMask2DReadModifier::OnModifierCDOSetup(FActorModifierCoreMetadata & InMetadata)
```

[Разбор связанной реализации](symbols-0835.md#sym-834014)

Комментарий исходника

```
~ Begin UActorModifierCoreBase
```

<a id="sym-834165"></a>

## UAvaMask2DReadModifier::OnModifierEnabled

Plugins/VirtualProduction/Avalanche/Source/AvalancheMask/Public/Mask2D/AvaMask2DReadModifier.h, строка 71 · prototype

```
UE_API void UAvaMask2DReadModifier::OnModifierEnabled(EActorModifierCoreEnableReason InReason)
```

[Разбор связанной реализации](symbols-0835.md#sym-834015)

<a id="sym-834166"></a>

## UAvaMask2DReadModifier::OnModifierDisabled

Plugins/VirtualProduction/Avalanche/Source/AvalancheMask/Public/Mask2D/AvaMask2DReadModifier.h, строка 72 · prototype

```
UE_API void UAvaMask2DReadModifier::OnModifierDisabled(EActorModifierCoreDisableReason InReason)
```

[Разбор связанной реализации](symbols-0835.md#sym-834016)

<a id="sym-834167"></a>

## UAvaMask2DReadModifier::SavePreState

Plugins/VirtualProduction/Avalanche/Source/AvalancheMask/Public/Mask2D/AvaMask2DReadModifier.h, строка 73 · prototype

```
UE_API void UAvaMask2DReadModifier::SavePreState()
```

[Разбор связанной реализации](symbols-0835.md#sym-834017)

<a id="sym-834168"></a>

## UAvaMask2DReadModifier::RestorePreState

Plugins/VirtualProduction/Avalanche/Source/AvalancheMask/Public/Mask2D/AvaMask2DReadModifier.h, строка 74 · prototype

```
UE_API void UAvaMask2DReadModifier::RestorePreState()
```

[Разбор связанной реализации](symbols-0835.md#sym-834019)

<a id="sym-834169"></a>

## UAvaMask2DReadModifier::Apply

Plugins/VirtualProduction/Avalanche/Source/AvalancheMask/Public/Mask2D/AvaMask2DReadModifier.h, строка 75 · prototype

```
UE_API void UAvaMask2DReadModifier::Apply()
```

[Разбор связанной реализации](symbols-0834.md#sym-834000)

<a id="sym-834170"></a>

## UAvaMask2DReadModifier::OnRenderStateUpdated

Plugins/VirtualProduction/Avalanche/Source/AvalancheMask/Public/Mask2D/AvaMask2DReadModifier.h, строка 79 · prototype

```
UE_API void UAvaMask2DReadModifier::OnRenderStateUpdated(AActor * InActor,UActorComponent * InComponent)
```

[Разбор связанной реализации](symbols-0835.md#sym-834001)

Комментарий исходника

```
~ Begin UAvaMask2DBaseModifier
```

<a id="sym-834171"></a>

## UAvaMask2DReadModifier::RemoveFromActor

Plugins/VirtualProduction/Avalanche/Source/AvalancheMask/Public/Mask2D/AvaMask2DReadModifier.h, строка 80 · prototype

```
UE_API void UAvaMask2DReadModifier::RemoveFromActor(AActor * InActor)
```

[Разбор связанной реализации](symbols-0835.md#sym-834004)

<a id="sym-834172"></a>

## UAvaMask2DReadModifier::GetBlendMode

Plugins/VirtualProduction/Avalanche/Source/AvalancheMask/Public/Mask2D/AvaMask2DReadModifier.h, строка 84 · prototype

```
UE_API EBlendMode UAvaMask2DReadModifier::GetBlendMode() const
```

[Разбор связанной реализации](symbols-0835.md#sym-834006)

Комментарий исходника

```
Get target blend mode dependent on modifier settings.
```

<a id="sym-834173"></a>

## UAvaMask2DReadModifier::OnBaseOpacityChanged

Plugins/VirtualProduction/Avalanche/Source/AvalancheMask/Public/Mask2D/AvaMask2DReadModifier.h, строка 86 · prototype

```
UE_API void UAvaMask2DReadModifier::OnBaseOpacityChanged()
```

[Разбор связанной реализации](symbols-0835.md#sym-834023)

<a id="sym-834174"></a>

## UAvaMask2DReadModifier::OnAdditionalChannelsChanged

Plugins/VirtualProduction/Avalanche/Source/AvalancheMask/Public/Mask2D/AvaMask2DReadModifier.h, строка 87 · prototype

```
UE_API void UAvaMask2DReadModifier::OnAdditionalChannelsChanged()
```

[Разбор связанной реализации](symbols-0835.md#sym-834024)

<a id="sym-834175"></a>

## UAvaMask2DReadModifier::SetupMaskComponent

Plugins/VirtualProduction/Avalanche/Source/AvalancheMask/Public/Mask2D/AvaMask2DReadModifier.h, строка 90 · prototype

```
UE_API void UAvaMask2DReadModifier::SetupMaskComponent(UActorComponent * InComponent)
```

[Разбор связанной реализации](symbols-0835.md#sym-834025)

<a id="sym-834176"></a>

## UAvaMask2DReadModifier::SetupMaskReadComponent

Plugins/VirtualProduction/Avalanche/Source/AvalancheMask/Public/Mask2D/AvaMask2DReadModifier.h, строка 93 · prototype

```
UE_API void UAvaMask2DReadModifier::SetupMaskReadComponent(IGeometryMaskReadInterface * InMaskReader)
```

[Разбор связанной реализации](symbols-0835.md#sym-834026)

<a id="sym-834177"></a>

## UAvaMask2DReadModifier::ApplyRead

Plugins/VirtualProduction/Avalanche/Source/AvalancheMask/Public/Mask2D/AvaMask2DReadModifier.h, строка 95 · prototype

```
UE_API bool UAvaMask2DReadModifier::ApplyRead(TNotNull<UObject * > InMaterialContainer,TConstArrayView<TNotNull<const UGeometryMaskCanvas * >> InCanvases)
```

[Разбор связанной реализации](symbols-0835.md#sym-834007)

<a id="sym-834178"></a>

## UAvaMask2DReadModifier::ApplyMaskState

Plugins/VirtualProduction/Avalanche/Source/AvalancheMask/Public/Mask2D/AvaMask2DReadModifier.h, строка 97 · prototype

```
bool UAvaMask2DReadModifier::ApplyMaskState(const UE::Ava::FMaterialBridgeWriteSlotContext & InContext,UE::Ava::FMaterialBridgeWriteSlot & InSlot,const FAvaMask2DMaskState & InMaskState)
```

[Разбор связанной реализации](symbols-0835.md#sym-834010)

<a id="sym-834179"></a>

## UAvaMask2DReadModifier::ApplyRead

Plugins/VirtualProduction/Avalanche/Source/AvalancheMask/Public/Mask2D/AvaMask2DReadModifier.h, строка 100 · prototype

```
UE_API bool UAvaMask2DReadModifier::ApplyRead(AActor * InActor,FAvaMask2DActorData & InActorData)
```

[Разбор связанной реализации](symbols-0835.md#sym-834011)

<a id="sym-834180"></a>

## UAvaMask2DReadModifier::ApplyRead

Plugins/VirtualProduction/Avalanche/Source/AvalancheMask/Public/Mask2D/AvaMask2DReadModifier.h, строка 103 · prototype

```
UE_API bool UAvaMask2DReadModifier::ApplyRead(AActor * InActor,FAvaMask2DActorData & InActorData,FText & OutFailReason)
```

[Разбор связанной реализации](symbols-0835.md#sym-834012)

<a id="sym-834181"></a>

## UAvaMask2DReadModifier::StoreActorState

Plugins/VirtualProduction/Avalanche/Source/AvalancheMask/Public/Mask2D/AvaMask2DReadModifier.h, строка 106 · prototype

```
void UAvaMask2DReadModifier::StoreActorState(AActor * InActor)
```

[Разбор связанной реализации](symbols-0835.md#sym-834020)

Комментарий исходника

```
Stores the container and material states for a given actor
```

<a id="sym-834182"></a>

## UAvaMask2DReadModifier::OnMaterialCompiled

Plugins/VirtualProduction/Avalanche/Source/AvalancheMask/Public/Mask2D/AvaMask2DReadModifier.h, строка 129 · prototype

```
void UAvaMask2DReadModifier::OnMaterialCompiled(UMaterialInterface * InMaterial)
```

[Разбор связанной реализации](symbols-0834.md#sym-833997)

<a id="sym-834183"></a>

## UAvaMask2DReadModifier::OnPIEEnded

Plugins/VirtualProduction/Avalanche/Source/AvalancheMask/Public/Mask2D/AvaMask2DReadModifier.h, строка 130 · prototype

```
void UAvaMask2DReadModifier::OnPIEEnded(bool bInIsSimulating)
```

[Разбор связанной реализации](symbols-0834.md#sym-833999)

<a id="sym-834184"></a>

## UAvaMask2DWriteModifier::UAvaMask2DWriteModifier

Plugins/VirtualProduction/Avalanche/Source/AvalancheMask/Public/Mask2D/AvaMask2DWriteModifier.h, строка 50 · prototype

```
UE_API UAvaMask2DWriteModifier::UAvaMask2DWriteModifier()
```

[Разбор связанной реализации](symbols-0835.md#sym-834027)

<a id="sym-834185"></a>

## UAvaMask2DWriteModifier::GetWriteOperation

Plugins/VirtualProduction/Avalanche/Source/AvalancheMask/Public/Mask2D/AvaMask2DWriteModifier.h, строка 52 · function

```
EGeometryMaskCompositeOperation UAvaMask2DWriteModifier::GetWriteOperation() const
```

AST · строки 52–55

```
54 Возвращает WriteOperation
```

<a id="sym-834186"></a>

## UAvaMask2DWriteModifier::SetWriteOperation

Plugins/VirtualProduction/Avalanche/Source/AvalancheMask/Public/Mask2D/AvaMask2DWriteModifier.h, строка 56 · prototype

```
UE_API void UAvaMask2DWriteModifier::SetWriteOperation(const EGeometryMaskCompositeOperation InWriteOperation)
```

[Разбор связанной реализации](symbols-0835.md#sym-834034)

<a id="sym-834187"></a>

## UAvaMask2DWriteModifier::PostEditChangeProperty

Plugins/VirtualProduction/Avalanche/Source/AvalancheMask/Public/Mask2D/AvaMask2DWriteModifier.h, строка 61 · prototype

```
UE_API void UAvaMask2DWriteModifier::PostEditChangeProperty(FPropertyChangedEvent & InPropertyChangedEvent)
```

[Разбор связанной реализации](symbols-0835.md#sym-834028)

<a id="sym-834188"></a>

## UAvaMask2DWriteModifier::OnModifierCDOSetup

Plugins/VirtualProduction/Avalanche/Source/AvalancheMask/Public/Mask2D/AvaMask2DWriteModifier.h, строка 66 · prototype

```
UE_API void UAvaMask2DWriteModifier::OnModifierCDOSetup(FActorModifierCoreMetadata & InMetadata)
```

[Разбор связанной реализации](symbols-0835.md#sym-834035)

Комментарий исходника

```
~ Begin UActorModifierCoreBase
```

<a id="sym-834189"></a>

## UAvaMask2DWriteModifier::OnModifierEnabled

Plugins/VirtualProduction/Avalanche/Source/AvalancheMask/Public/Mask2D/AvaMask2DWriteModifier.h, строка 67 · prototype

```
UE_API void UAvaMask2DWriteModifier::OnModifierEnabled(EActorModifierCoreEnableReason InReason)
```

[Разбор связанной реализации](symbols-0835.md#sym-834036)

<a id="sym-834190"></a>

## UAvaMask2DWriteModifier::OnModifierDisabled

Plugins/VirtualProduction/Avalanche/Source/AvalancheMask/Public/Mask2D/AvaMask2DWriteModifier.h, строка 68 · prototype

```
UE_API void UAvaMask2DWriteModifier::OnModifierDisabled(EActorModifierCoreDisableReason InReason)
```

[Разбор связанной реализации](symbols-0835.md#sym-834037)

<a id="sym-834191"></a>

## UAvaMask2DWriteModifier::Apply

Plugins/VirtualProduction/Avalanche/Source/AvalancheMask/Public/Mask2D/AvaMask2DWriteModifier.h, строка 69 · prototype

```
UE_API void UAvaMask2DWriteModifier::Apply()
```

[Разбор связанной реализации](symbols-0835.md#sym-834029)

<a id="sym-834192"></a>

## UAvaMask2DWriteModifier::OnRenderStateUpdated

Plugins/VirtualProduction/Avalanche/Source/AvalancheMask/Public/Mask2D/AvaMask2DWriteModifier.h, строка 73 · prototype

```
UE_API void UAvaMask2DWriteModifier::OnRenderStateUpdated(AActor * InActor,UActorComponent * InComponent)
```

[Разбор связанной реализации](symbols-0835.md#sym-834031)

Комментарий исходника

```
~ Begin UAvaMask2DBaseModifier
```

<a id="sym-834193"></a>

## UAvaMask2DWriteModifier::SetupMaskComponent

Plugins/VirtualProduction/Avalanche/Source/AvalancheMask/Public/Mask2D/AvaMask2DWriteModifier.h, строка 74 · prototype

```
UE_API void UAvaMask2DWriteModifier::SetupMaskComponent(UActorComponent * InComponent)
```

[Разбор связанной реализации](symbols-0835.md#sym-834038)

<a id="sym-834194"></a>

## UAvaMask2DWriteModifier::OnCanvasSet

Plugins/VirtualProduction/Avalanche/Source/AvalancheMask/Public/Mask2D/AvaMask2DWriteModifier.h, строка 75 · prototype

```
UE_API void UAvaMask2DWriteModifier::OnCanvasSet(TNotNull<UGeometryMaskCanvas * > InCanvas)
```

[Разбор связанной реализации](symbols-0835.md#sym-834039)

<a id="sym-834195"></a>

## UAvaMask2DWriteModifier::OnCanvasReset

Plugins/VirtualProduction/Avalanche/Source/AvalancheMask/Public/Mask2D/AvaMask2DWriteModifier.h, строка 76 · prototype

```
UE_API void UAvaMask2DWriteModifier::OnCanvasReset()
```

[Разбор связанной реализации](symbols-0835.md#sym-834040)

<a id="sym-834196"></a>

## UAvaMask2DWriteModifier::RemoveFromActor

Plugins/VirtualProduction/Avalanche/Source/AvalancheMask/Public/Mask2D/AvaMask2DWriteModifier.h, строка 77 · prototype

```
UE_API void UAvaMask2DWriteModifier::RemoveFromActor(AActor * InActor)
```

[Разбор связанной реализации](symbols-0835.md#sym-834041)

<a id="sym-834197"></a>

## UAvaMask2DWriteModifier::IsMaskWriterEnabled

Plugins/VirtualProduction/Avalanche/Source/AvalancheMask/Public/Mask2D/AvaMask2DWriteModifier.h, строка 81 · prototype

```
UE_API bool UAvaMask2DWriteModifier::IsMaskWriterEnabled() const
```

[Разбор связанной реализации](symbols-0835.md#sym-834042)

Комментарий исходника

```
~ Begin IGeometryMaskWriteInterface
```

<a id="sym-834198"></a>

## UAvaMask2DWriteModifier::GetParameters

Plugins/VirtualProduction/Avalanche/Source/AvalancheMask/Public/Mask2D/AvaMask2DWriteModifier.h, строка 82 · prototype

```
UE_API const FGeometryMaskWriteParameters & UAvaMask2DWriteModifier::GetParameters() const
```

[Разбор связанной реализации](symbols-0835.md#sym-834043)

<a id="sym-834199"></a>

## UAvaMask2DWriteModifier::SetParameters

Plugins/VirtualProduction/Avalanche/Source/AvalancheMask/Public/Mask2D/AvaMask2DWriteModifier.h, строка 83 · prototype

```
UE_API void UAvaMask2DWriteModifier::SetParameters(FGeometryMaskWriteParameters & InParameters)
```

[Разбор связанной реализации](symbols-0835.md#sym-834044)

<a id="sym-834200"></a>

## UAvaMask2DWriteModifier::DrawToCanvas

Plugins/VirtualProduction/Avalanche/Source/AvalancheMask/Public/Mask2D/AvaMask2DWriteModifier.h, строка 84 · prototype

```
UE_API void UAvaMask2DWriteModifier::DrawToCanvas(FCanvas * InCanvas)
```

[Разбор связанной реализации](symbols-0835.md#sym-834045)

<a id="sym-834201"></a>

## UAvaMask2DWriteModifier::OnSetCanvas

Plugins/VirtualProduction/Avalanche/Source/AvalancheMask/Public/Mask2D/AvaMask2DWriteModifier.h, строка 85 · prototype

```
UE_API FOnGeometryMaskSetCanvasNativeDelegate & UAvaMask2DWriteModifier::OnSetCanvas()
```

[Разбор связанной реализации](symbols-0835.md#sym-834046)

<a id="sym-834202"></a>

## UAvaMask2DWriteModifier::GetMaskWriter

Plugins/VirtualProduction/Avalanche/Source/AvalancheMask/Public/Mask2D/AvaMask2DWriteModifier.h, строка 86 · prototype

```
UE_API UE::GeometryMask::FMaskWriter * UAvaMask2DWriteModifier::GetMaskWriter()
```

[Разбор связанной реализации](symbols-0835.md#sym-834047)

<a id="sym-834203"></a>

## UAvaMask2DWriteModifier::OnWriteOperationChanged

Plugins/VirtualProduction/Avalanche/Source/AvalancheMask/Public/Mask2D/AvaMask2DWriteModifier.h, строка 89 · prototype

```
UE_API void UAvaMask2DWriteModifier::OnWriteOperationChanged()
```

[Разбор связанной реализации](symbols-0835.md#sym-834049)

<a id="sym-834204"></a>

## UAvaMask2DWriteModifier::SetupMaskWriteComponent

Plugins/VirtualProduction/Avalanche/Source/AvalancheMask/Public/Mask2D/AvaMask2DWriteModifier.h, строка 90 · prototype

```
UE_API void UAvaMask2DWriteModifier::SetupMaskWriteComponent(IGeometryMaskWriteInterface * InMaskWriter)
```

[Разбор связанной реализации](symbols-0835.md#sym-834048)

<a id="sym-834205"></a>

## UAvaMask2DWriteModifier::ApplyWrite

Plugins/VirtualProduction/Avalanche/Source/AvalancheMask/Public/Mask2D/AvaMask2DWriteModifier.h, строка 92 · prototype

```
UE_API bool UAvaMask2DWriteModifier::ApplyWrite(TNotNull<AActor * > InActor)
```

[Разбор связанной реализации](symbols-0835.md#sym-834032)

<a id="sym-834206"></a>

## UAvaMask2DWriteModifier::ApplyWrite

Plugins/VirtualProduction/Avalanche/Source/AvalancheMask/Public/Mask2D/AvaMask2DWriteModifier.h, строка 95 · prototype

```
UE_API bool UAvaMask2DWriteModifier::ApplyWrite(AActor * InActor,FAvaMask2DActorData & InActorData)
```

[Разбор связанной реализации](symbols-0835.md#sym-834033)

<a id="sym-834207"></a>

## FAvaMaskEditorCommands::RegisterCommands

Plugins/VirtualProduction/Avalanche/Source/AvalancheMaskEditor/Private/AvaMaskEditorCommands.cpp, строка 7 · function

```
void FAvaMaskEditorCommands::RegisterCommands()
```

AST · строки 7–43

```
9 Вызывает UI_COMMAND( ShowVisualizeMasks, "ShowVisualizeMasks", "Visualize Masks", EUserInterfaceActionType::Button, FInputChord())
16 Вызывает UI_COMMAND( ToggleMaskMode, "ToggleMaskMode", "Toggle Mask Mode", EUserInterfaceActionType::ToggleButton, FInputChord())
23 Вызывает UI_COMMAND( ToggleShowAllMasks, "ToggleShowAllMasks", "Show all Mask objects", EUserInterfaceActionType::ToggleButton, FInputChord())
30 Вызывает UI_COMMAND( ToggleIsolateMask, "Toggle Isolate Mask", "Isolate selected mask", EUserInterfaceActionType::ToggleButton, FInputChord())
37 Вызывает UI_COMMAND( ToggleEnableMask, "ToggleEnableMask", "Toggle masks on/off", EUserInterfaceActionType::ToggleButton, FInputChord())
```

<a id="sym-834208"></a>

## FAvaMaskEditorCommands::FAvaMaskEditorCommands

Plugins/VirtualProduction/Avalanche/Source/AvalancheMaskEditor/Private/AvaMaskEditorCommands.h, строка 13 · function

```
FAvaMaskEditorCommands::FAvaMaskEditorCommands()
```

AST · строки 13–20

```
14 Инициализирует — : TCommands<FAvaMaskEditorCommands>( TEXT("AvaMaskEditor"), LOCTEXT("MotionDesignMaskEditor", "Motion Design Masking"), NAME_None, FAvaMaskEditorStyle::Get().GetStyleSetName())
19 Пустое тело функции.
```

<a id="sym-834209"></a>

## FAvaMaskEditorCommands::RegisterCommands

Plugins/VirtualProduction/Avalanche/Source/AvalancheMaskEditor/Private/AvaMaskEditorCommands.h, строка 22 · prototype

```
void FAvaMaskEditorCommands::RegisterCommands()
```

[Разбор связанной реализации](symbols-0835.md#sym-834207)

<a id="sym-834210"></a>

## DEFINE_LOG_CATEGORY

Plugins/VirtualProduction/Avalanche/Source/AvalancheMaskEditor/Private/AvaMaskEditorLog.cpp, строка 5 · prototype

```
DEFINE_LOG_CATEGORY(LogAvaMaskEditor)
```

[Одноимённые определения макроса](macros.md#macro-422)

<a id="sym-834211"></a>

## DECLARE_LOG_CATEGORY_EXTERN

Plugins/VirtualProduction/Avalanche/Source/AvalancheMaskEditor/Private/AvaMaskEditorLog.h, строка 7 · prototype

```
DECLARE_LOG_CATEGORY_EXTERN(LogAvaMaskEditor,Log,All)
```

[Одноимённые определения макроса](macros.md#macro-328)

<a id="sym-834212"></a>

## UAvaMaskEditorMode::EM_MotionDesignMaskEditorModeId

Plugins/VirtualProduction/Avalanche/Source/AvalancheMaskEditor/Private/AvaMaskEditorMode.cpp, строка 36 · prototype

```
const FEditorModeID UAvaMaskEditorMode::EM_MotionDesignMaskEditorModeId(UE::AvaMaskEditor::MotionDesignMaskEditorModeName)
```

Реализация для этой записи пока не установлена.

<a id="sym-834213"></a>

## UAvaMaskEditorMode::UAvaMaskEditorMode

Plugins/VirtualProduction/Avalanche/Source/AvalancheMaskEditor/Private/AvaMaskEditorMode.cpp, строка 38 · function

```
UAvaMaskEditorMode::UAvaMaskEditorMode()
```

AST · строки 38–44

```
40 Записывает в Info значение FEditorModeInfo(UAvaMaskEditorMode::EM_MotionDesignMaskEditorModeId, LOCTEXT("MotionDesignMaskEditorModeName", "MotionDesign Mask Editor Mode"), FSlateIcon(), false)
```

<a id="sym-834214"></a>

## UAvaMaskEditorMode::Enter

Plugins/VirtualProduction/Avalanche/Source/AvalancheMaskEditor/Private/AvaMaskEditorMode.cpp, строка 46 · function

```
void UAvaMaskEditorMode::Enter()
```

AST · строки 46–189

```
48 Вызывает UEdMode::Enter()
50 Если (GEditor && GEngine)
52   Объявляет — UTypedElementSelectionSet* SelectionSet = GetModeManager()->GetSelectedActors()->GetElementSelectionSet();
53   Вызывает SelectionSet->OnChanged().AddUObject(this, &UAvaMaskEditorMode::OnSelectionChanged)
55   Записывает в WeakLastSelectedActor значение SelectionSet->GetTopSelectedObject<AActor>()
56   Записывает в WeakActorSelectionSet значение SelectionSet
58   Записывает в OnActorSpawnedHandle значение GetWorld()->AddOnActorSpawnedHandler(FOnActorSpawned::FDelegate::CreateUObject(this, &UAvaMaskEditorMode::OnActorSpawned))
60   Вызывает GEngine->OnLevelActorAdded().AddUObject(this, &UAvaMaskEditorMode::OnActorSpawned)
63 Перебор — for (AActor* Actor : TActorRange<AActor>(GetWorld()))
65   Если (Actor->FindComponentByInterface(UGeometryMaskWriteInterface::StaticClass()))
67     Вызывает WeakMaskWriterActors.Add(Actor)
68     Если (UAvaGizmoComponent* GizmoComponent = Actor->GetComponentByClass<UAvaGizmoComponent>())
70       Вызывает GizmoComponent->SetVisibleInEditor(true)
75 Объявляет — const FLevelEditorModule& LevelEditorModule = FModuleManager::GetModuleChecked<FLevelEditorModule>("LevelEditor");
76 Если (TSharedPtr<ILevelEditor> LevelEditor = LevelEditorModule.GetFirstLevelEditor())
78   Объявляет — FText DisplayText = LOCTEXT("MaskViewMode", "Mask View");
80   Объявляет — TSharedPtr<SWidget> ToolWidget = nullptr;
82   Объявляет — static FName ToolkitOverlayMenuName = UE::AvaMaskEditor::Internal::ToolkitOverlayMenuName;
83   Объявляет — UToolMenu* Menu = UToolMenus::Get()->ExtendMenu(ToolkitOverlayMenuName);
84   Вызывает Menu->SetStyleSet(&FAvaMaskEditorStyle::Get())
85   Записывает в Menu->StyleName значение TEXT("AvaMaskEditor.ViewportOverlayToolbar")
87   Объявляет — FToolMenuSection& Section = Menu->FindOrAddSection(TEXT("Default"));
89   Объявляет — FToolMenuEntry& Entry = Section.AddEntry(FToolMenuEntry::InitToolBarButton(FAvaMaskEditorCommands::Get().ToggleShowAllMasks));
90   Вызывает Entry.Icon.Set(FSlateIcon(FAvaMaskEditorStyle::Get().GetStyleSetName(), TEXT("AvaMaskEditor.ToggleShowAllMasks")))
94   Объявляет — FToolMenuEntry& Entry = Section.AddEntry(FToolMenuEntry::InitToolBarButton(FAvaMaskEditorCommands::Get().ToggleEnableMask));
95   Вызывает Entry.Icon.Set(FSlateIcon(FAvaMaskEditorStyle::Get().GetStyleSetName(), TEXT("AvaMaskEditor.ToggleDisableMask")))
99   Объявляет — FToolMenuEntry& Entry = Section.AddEntry(FToolMenuEntry::InitToolBarButton(FAvaMaskEditorCommands::Get().ToggleIsolateMask));
100   Вызывает Entry.Icon.Set(FSlateIcon(FAvaMaskEditorStyle::Get().GetStyleSetName(), TEXT("AvaMaskEditor.ToggleIsolateMask")))
104   Записывает в ToolWidget значение UToolMenus::Get()->GenerateWidget(Menu)
108   Операция — SAssignNew(ViewportOverlayWidget, SOverlay) +SOverlay::Slot(-2) [ SAssignNew(CanvasPreviewWidget, SGeometryMaskCanvasPreview) .Visibility(EVisibility::HitTestInvisible) .Opacity(0.5f) ] +SOverlay::Slot() [ SNew(SHorizontalBox) +SHorizontalBox::Slot() .HAlign(HAlign_Center) .VAlign(VAlign_Bottom) .Padding(FMargin(0.0f, 0.0f, 0.f, 15.f)) [ SNew(SBorder) .BorderImage(FAppStyle::Get().GetBrush(TEXT("EditorViewport.OverlayBrush"))) .Padding(8.f) [ SNew(SHorizontalBox) +SHorizontalBox::Slot() .AutoWidth() .VAlign(VAlign_Center) .Padding(FMargin(0.f, 0.f, 8.f, 0.f)) [ SNew(SImage) .Image(FAvaMaskEditorStyle::Get().GetBrush(TEXT("AvaMaskEditor.ToggleMaskMode"))) ] +SHorizontalBox::Slot() .AutoWidth() .VAlign(VAlign_Center) .Padding(FMargin(0.f, 0.f, 8.f, 0.f)) [ SNew(STextBlock) .Text(DisplayText) ] +SHorizontalBox::Slot() .AutoWidth() .Padding(FMargin(2.0, 0.f, 0.f, 0.f)) [ SNew(SButton) .ButtonStyle(FAppStyle::Get(), TEXT("PrimaryButton")) .TextStyle(FAppStyle::Get(), TEXT("DialogButtonText")) .Text(LOCTEXT("ExitEdit", "Exit")) .ToolTipText(LOCTEXT("ExitTooltip", "Exit Mask Mode")) .HAlign(HAlign_Center) .VAlign(VAlign_Center) .OnClicked_Lambda([EditorModeManager = GetModeManager()]() { EditorModeManager->DeactivateMode(UAvaMaskEditorMode::EM_MotionDesignMaskEditorModeId); return FReply::Handled(); }) ] ] ] ]
168   Объявляет — const TSharedRef<SWidget> ViewportOverlayWidgetRef = ViewportOverlayWidget.ToSharedRef();
169   Вызывает ViewportOverlayWidgetRef->SetTag(TEXT("AvaMaskOverlayWidget"))
171   Вызывает LevelEditor->AddViewportOverlayWidget(ViewportOverlayWidgetRef)
173   Если (const TSharedPtr<SOverlay> ParentOverlay = StaticCastSharedPtr<SOverlay>(ViewportOverlayWidget->GetParentWidget()); ParentOverlay.IsValid())
177     Вызывает ParentOverlay->RemoveSlot(ViewportOverlayWidgetRef)
180     Операция — ParentOverlay->AddSlot(-2) [ ViewportOverlayWidgetRef ]
187   Вызывает OnSelectionChanged(WeakActorSelectionSet.Get())
```

<a id="sym-834215"></a>

## UAvaMaskEditorMode::Enter::__anon450042550102

Plugins/VirtualProduction/Avalanche/Source/AvalancheMaskEditor/Private/AvaMaskEditorMode.cpp, строка 159 · function

```
UAvaMaskEditorMode::Enter::__anon450042550102()
```

Лямбда AST · строки 159–162

```
158 Захват лямбды — [EditorModeManager = GetModeManager()]
160 Вызывает EditorModeManager->DeactivateMode(UAvaMaskEditorMode::EM_MotionDesignMaskEditorModeId)
161 Возвращает FReply::Handled()
```

<a id="sym-834216"></a>

## UAvaMaskEditorMode::Exit

Plugins/VirtualProduction/Avalanche/Source/AvalancheMaskEditor/Private/AvaMaskEditorMode.cpp, строка 191 · function

```
void UAvaMaskEditorMode::Exit()
```

AST · строки 191–231

```
193 Если (GEditor && GEngine)
195   Перебор — for (TWeakObjectPtr<AActor>& WeakActor : WeakMaskWriterActors)
197     Если (const AActor* Actor = WeakActor.Get())
199       Если (UAvaGizmoComponent* GizmoComponent = Actor->GetComponentByClass<UAvaGizmoComponent>())
201         Вызывает GizmoComponent->SetVisibleInEditor(false)
207   Если (UTypedElementSelectionSet* SelectionSet = WeakActorSelectionSet.Get())
209     Вызывает SelectionSet->OnChanged().RemoveAll(this)
212   Если (ViewportOverlayWidget.IsValid())
214     Объявляет — const FLevelEditorModule& LevelEditorModule = FModuleManager::GetModuleChecked<FLevelEditorModule>("LevelEditor");
215     Если (TSharedPtr<ILevelEditor> LevelEditor = LevelEditorModule.GetFirstLevelEditor())
217       Вызывает LevelEditor->RemoveViewportOverlayWidget(ViewportOverlayWidget.ToSharedRef())
221   Записывает в WeakLastSelectedActor значение nullptr
222   Вызывает WeakMaskWriterActors.Reset()
223   Вызывает WeakActorSelectionSet.Reset()
225   Вызывает GetWorld()->RemoveOnActorSpawnedHandler(OnActorSpawnedHandle)
227   Вызывает GEngine->OnLevelActorAdded().RemoveAll(this)
230 Вызывает UEdMode::Exit()
```

<a id="sym-834217"></a>

## UAvaMaskEditorMode::UsesToolkits

Plugins/VirtualProduction/Avalanche/Source/AvalancheMaskEditor/Private/AvaMaskEditorMode.cpp, строка 233 · function

```
bool UAvaMaskEditorMode::UsesToolkits() const
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 233–236

```
235 Возвращает false
```

<a id="sym-834218"></a>

## UAvaMaskEditorMode::CreateToolkit

Plugins/VirtualProduction/Avalanche/Source/AvalancheMaskEditor/Private/AvaMaskEditorMode.cpp, строка 238 · function

```
void UAvaMaskEditorMode::CreateToolkit()
```

AST · строки 238–241

```
239 Пустое тело функции.
```

<a id="sym-834219"></a>

## UAvaMaskEditorMode::ModeTick

Plugins/VirtualProduction/Avalanche/Source/AvalancheMaskEditor/Private/AvaMaskEditorMode.cpp, строка 243 · function

```
void UAvaMaskEditorMode::ModeTick(float DeltaTime)
```

Передаёт управление Super::ModeTick с аргументами DeltaTime. Сам вызов записан как отдельная инструкция.

AST · строки 243–246

```
245 Вызывает Super::ModeTick(DeltaTime)
```

<a id="sym-834220"></a>

## UAvaMaskEditorMode::IsCompatibleWith

Plugins/VirtualProduction/Avalanche/Source/AvalancheMaskEditor/Private/AvaMaskEditorMode.cpp, строка 248 · function

```
bool UAvaMaskEditorMode::IsCompatibleWith(FEditorModeID OtherModeID) const
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 248–251

```
250 Возвращает true
```

<a id="sym-834221"></a>

## UAvaMaskEditorMode::GetActorToParentTo

Plugins/VirtualProduction/Avalanche/Source/AvalancheMaskEditor/Private/AvaMaskEditorMode.cpp, строка 253 · function

```
AActor * UAvaMaskEditorMode::GetActorToParentTo() const
```

AST · строки 253–267

```
255 Если (AActor* LastSelectedActor = WeakLastSelectedActor.Get())
257   Возвращает LastSelectedActor
260 Объявляет — USelection* SelectedActors = GetModeManager()->GetSelectedActors();
261 Если (SelectedActors->Num() > 0)
263   Возвращает SelectedActors->GetTop<AActor>()
266 Возвращает nullptr
```

<a id="sym-834222"></a>

## UAvaMaskEditorMode::OnSelectionChanged

Plugins/VirtualProduction/Avalanche/Source/AvalancheMaskEditor/Private/AvaMaskEditorMode.cpp, строка 269 · function

```
void UAvaMaskEditorMode::OnSelectionChanged(const UTypedElementSelectionSet * InSelectionSet)
```

AST · строки 269–317

```
271 Если (InSelectionSet)
273   Вызывает PreviewCanvasId.ResetToNone()
275   Если (const UTypedElementSelectionSet* SelectionSet = WeakActorSelectionSet.Get())
277     Объявляет — TArray<UObject*> AllSelected = SelectionSet->GetSelectedObjects();
278     Записывает в WeakLastSelectedActor значение SelectionSet->GetTopSelectedObject<AActor>()
279     Если (const AActor* FirstActor = SelectionSet->GetTopSelectedObject<AActor>())
281       Записывает в SelectedMaskModifier значение UAvaMask2DBaseModifier::FindMaskModifierOnActor(FirstActor)
282       Если (SelectedMaskModifier.IsValid())
284         Объявляет — UGeometryMaskCanvas* const MaskCanvas = GetCanvasReferencedByActor(FirstActor);
285         Записывает в SelectedMaskCanvas значение MaskCanvas
286         Если (MaskCanvas)
288           Перебор — for (const TWeakObjectPtr<AActor>& WeakWriterActor : WeakMaskWriterActors)
290             Если (const AActor* WriterActor = WeakWriterActor.Get())
292               Если (const IGeometryMaskWriteInterface* WriterObject = WriterActor->FindComponentByInterface<IGeometryMaskWriteInterface>())
294                 Если (UAvaGizmoComponent* GizmoComponent = WriterActor->GetComponentByClass<UAvaGizmoComponent>())
296                   Объявляет — FName WriterCanvasName = WriterObject->GetParameters().CanvasName;
297                   Вызывает GizmoComponent->SetsStencil(WriterCanvasName == MaskCanvas->GetCanvasName())
298                   Вызывает GizmoComponent->SetStencilId(WriterCanvasName != MaskCanvas->GetCanvasName() ? 0 : 150)
303           Записывает в PreviewCanvasId значение MaskCanvas->GetCanvasId()
307     Иначе
310       Записывает в SelectedMaskModifier значение nullptr
311       Записывает в SelectedMaskCanvas значение nullptr
315   Вызывает UpdatePreviewWidget()
```

<a id="sym-834223"></a>

## UAvaMaskEditorMode::GetCanvasReferencedByActor

Plugins/VirtualProduction/Avalanche/Source/AvalancheMaskEditor/Private/AvaMaskEditorMode.cpp, строка 319 · function

```
UGeometryMaskCanvas * UAvaMaskEditorMode::GetCanvasReferencedByActor(const AActor * InActor)
```

AST · строки 319–339

```
321 Объявляет — FName CanvasName = NAME_None;
322 Если (const IGeometryMaskWriteInterface* WriteComponent = InActor->FindComponentByInterface<IGeometryMaskWriteInterface>())
324   Объявляет — const FGeometryMaskWriteParameters WriteComponentParameters = WriteComponent->GetParameters();
325   Записывает в CanvasName значение WriteComponentParameters.CanvasName
327 Иначе
327   Если (const IGeometryMaskReadInterface* ReadComponent = InActor->FindComponentByInterface<IGeometryMaskReadInterface>())
329     Объявляет — const FGeometryMaskReadParameters ReadComponentParameters = ReadComponent->GetParameters();
330     Записывает в CanvasName значение ReadComponentParameters.CanvasName
333 Если (UGeometryMaskCanvas* Canvas = GetWorld()->GetSubsystem<UGeometryMaskWorldSubsystem>()->GetNamedCanvas(InActor->GetLevel(), CanvasName))
335   Возвращает Canvas
338 Возвращает nullptr
```

<a id="sym-834224"></a>

## UAvaMaskEditorMode::UpdatePreviewWidget

Plugins/VirtualProduction/Avalanche/Source/AvalancheMaskEditor/Private/AvaMaskEditorMode.cpp, строка 341 · function

```
void UAvaMaskEditorMode::UpdatePreviewWidget()
```

AST · строки 341–347

```
343 Если (CanvasPreviewWidget.IsValid())
345   Вызывает CanvasPreviewWidget->SetCanvasId(PreviewCanvasId)
```

<a id="sym-834225"></a>

## UAvaMaskEditorMode::OnActorSpawned

Plugins/VirtualProduction/Avalanche/Source/AvalancheMaskEditor/Private/AvaMaskEditorMode.cpp, строка 349 · function

```
void UAvaMaskEditorMode::OnActorSpawned(AActor * InActor)
```

AST · строки 349–358

```
351 Если (CanMaskSelected(WeakLastSelectedActor.Get()))
353   Если (AddMaskToSelected({InActor}))
355     Вызывает UpdatePreviewWidget()
```

<a id="sym-834226"></a>

## UAvaMaskEditorMode::AddMaskToSelected

Plugins/VirtualProduction/Avalanche/Source/AvalancheMaskEditor/Private/AvaMaskEditorMode.cpp, строка 360 · function

```
bool UAvaMaskEditorMode::AddMaskToSelected(const TArray<AActor * > & InMaskingActors)
```

AST · строки 360–397

```
364 Объявляет — AActor* ParentActor = GetActorToParentTo();
366 Объявляет — UAvaMask2DReadModifier* ParentMaskReadModifier = FindOrAddMaskModifier<UAvaMask2DReadModifier>(ParentActor);
367 Если (!ParentMaskReadModifier)
369   Возвращает false
372 Объявляет — const UGeometryMaskCanvas* ParentCanvas = GetCanvasReferencedByActor(ParentActor);
373 Объявляет — const FName ChannelName = ParentMaskReadModifier->GetChannel();
375 Перебор — for (AActor* PlacedActor : InMaskingActors)
378   Вызывает PlacedActor->AttachToActor(ParentActor, FAttachmentTransformRules::KeepWorldTransform)
381   Если (UAvaMask2DWriteModifier* MaskWriteModifier = FindOrAddMaskModifier<UAvaMask2DWriteModifier>(PlacedActor))
383     Вызывает MaskWriteModifier->SetChannel(ChannelName)
384     Вызывает MaskWriteModifier->SetUseParentChannel(true)
387     Если (UGeometryMaskWorldSubsystem* Subsystem = GetWorld()->GetSubsystem<UGeometryMaskWorldSubsystem>())
389       Вызывает Subsystem->RemoveWithoutWriters()
392     Записывает в PreviewCanvasId значение FGeometryMaskCanvasId(ParentActor->GetLevel(), ChannelName)
396 Возвращает true
```

<a id="sym-834227"></a>

## UAvaMaskEditorMode::FindOrAddMaskModifier

Plugins/VirtualProduction/Avalanche/Source/AvalancheMaskEditor/Private/AvaMaskEditorMode.cpp, строка 399 · function

```
UAvaMask2DBaseModifier * UAvaMaskEditorMode::FindOrAddMaskModifier(AActor * InActor,const TSubclassOf<UAvaMask2DBaseModifier> & InMaskModifierType)
```

AST · строки 399–441

```
401 Если (const UActorModifierCoreSubsystem* ModifierSubsystem = UActorModifierCoreSubsystem::Get())
403   Объявляет — UActorModifierCoreStack* ModifierStack = ModifierSubsystem->GetActorModifierStack(InActor);
404   Если (!ModifierStack)
406     Записывает в ModifierStack значение ModifierSubsystem->AddActorModifierStack(InActor)
409   Объявляет — const FName MaskModifierName = GetDefault<UActorModifierCoreBase>(InMaskModifierType)->GetModifierName();
411   Объявляет — TArray<UAvaMask2DBaseModifier*> FoundModifiers;
412   Если (UActorModifierCoreBase* FoundModifier = ModifierStack->FindModifier(InMaskModifierType))
414     Возвращает Cast<UAvaMask2DBaseModifier>(FoundModifier)
417   Объявляет — FActorModifierCoreStackInsertOp InsertOp;
418   Записывает в InsertOp.NewModifierName значение MaskModifierName
420   Объявляет — UAvaMask2DBaseModifier* MaskModifier = Cast<UAvaMask2DBaseModifier>(ModifierSubsystem->InsertModifier(ModifierStack, InsertOp));
421   Если (!MaskModifier)
423     Если (InsertOp.FailReason)
425       Вызывает UE_LOGF(LogAvaMaskEditor, Error, "Error inserting Mask modifier: %ls", *InsertOp.FailReason->ToString())
427     Иначе
429       Вызывает UE_LOGF(LogAvaMaskEditor, Error, "Error inserting Mask modifier.")
432   Иначе
434     Вызывает MaskModifier->SetChannel(MaskModifier->GenerateUniqueMaskName())
437   Возвращает MaskModifier
440 Возвращает nullptr
```

<a id="sym-834228"></a>

## UAvaMaskEditorMode::CanMaskSelected

Plugins/VirtualProduction/Avalanche/Source/AvalancheMaskEditor/Private/AvaMaskEditorMode.cpp, строка 443 · function

```
bool UAvaMaskEditorMode::CanMaskSelected(AActor * InSelectedActor)
```

AST · строки 443–488

```
445 Объявляет — auto CanMaskActor = [](AActor* InActor) { if (const UActorModifierCoreSubsystem* ModifierSubsystem = UActorModifierCoreSubsystem::Get()) { const FName MaskReadModifierName = ModifierSubsystem->GetRegisteredModifierName(UAvaMask2DReadModifier::StaticClass()); if (const UActorModifierCoreStack* ExistingModifierStack = ModifierSubsystem->GetActorModifierStack(InActor)) { // Can't double-mask, and can't apply a mask to this object if it's itself being masked if (ExistingModifierStack->ContainsModifier(UAvaMask2DReadModifier::StaticClass()) || ExistingModifierStack->ContainsModifier(UAvaMask2DWriteModifier::StaticClass())) { return true; } } const TSet<FName> AllowedModifiers = ModifierSubsystem->GetAllowedModifiers(InActor); if (AllowedModifiers.Contains(MaskReadModifierName)) { return true; } } return false; };
472 Если (InSelectedActor)
474   Возвращает CanMaskActor(InSelectedActor)
478 Объявляет — USelection* SelectedActors = GetModeManager()->GetSelectedActors();
481 Если (SelectedActors->Num() != 1)
483   Возвращает false
486 Объявляет — AActor* SelectedActor = SelectedActors->GetTop<AActor>();
487 Возвращает CanMaskActor(SelectedActor)
```

<a id="sym-834229"></a>

## UAvaMaskEditorMode::CanMaskSelected::__anon450042550202

Plugins/VirtualProduction/Avalanche/Source/AvalancheMaskEditor/Private/AvaMaskEditorMode.cpp, строка 446 · function

```
UAvaMaskEditorMode::CanMaskSelected::__anon450042550202(AActor* InActor)
```

Лямбда AST · строки 446–469

```
445 Захват лямбды — []
447 Если (const UActorModifierCoreSubsystem* ModifierSubsystem = UActorModifierCoreSubsystem::Get())
449   Объявляет — const FName MaskReadModifierName = ModifierSubsystem->GetRegisteredModifierName(UAvaMask2DReadModifier::StaticClass());
451   Если (const UActorModifierCoreStack* ExistingModifierStack = ModifierSubsystem->GetActorModifierStack(InActor))
454     Если (ExistingModifierStack->ContainsModifier(UAvaMask2DReadModifier::StaticClass()) || ExistingModifierStack->ContainsModifier(UAvaMask2DWriteModifier::StaticClass()))
457       Возвращает true
461   Объявляет — const TSet<FName> AllowedModifiers = ModifierSubsystem->GetAllowedModifiers(InActor);
462   Если (AllowedModifiers.Contains(MaskReadModifierName))
464     Возвращает true
468 Возвращает false
```

<a id="sym-834230"></a>

## UAvaMaskEditorMode::UAvaMaskEditorMode

Plugins/VirtualProduction/Avalanche/Source/AvalancheMaskEditor/Private/AvaMaskEditorMode.h, строка 24 · prototype

```
UAvaMaskEditorMode::UAvaMaskEditorMode()
```

[Разбор связанной реализации](symbols-0835.md#sym-834213)

<a id="sym-834231"></a>

## UAvaMaskEditorMode::~UAvaMaskEditorMode

Plugins/VirtualProduction/Avalanche/Source/AvalancheMaskEditor/Private/AvaMaskEditorMode.h, строка 25 · prototype

```
UAvaMaskEditorMode::~UAvaMaskEditorMode()
```

Явное объявление · строки 25–25

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-834232"></a>

## UAvaMaskEditorMode::Enter

Plugins/VirtualProduction/Avalanche/Source/AvalancheMaskEditor/Private/AvaMaskEditorMode.h, строка 28 · prototype

```
void UAvaMaskEditorMode::Enter()
```

[Разбор связанной реализации](symbols-0835.md#sym-834214)

Комментарий исходника

```
Begin UEdMode
```

<a id="sym-834233"></a>

## UAvaMaskEditorMode::Exit

Plugins/VirtualProduction/Avalanche/Source/AvalancheMaskEditor/Private/AvaMaskEditorMode.h, строка 29 · prototype

```
void UAvaMaskEditorMode::Exit()
```

[Разбор связанной реализации](symbols-0835.md#sym-834216)

<a id="sym-834234"></a>

## UAvaMaskEditorMode::UsesToolkits

Plugins/VirtualProduction/Avalanche/Source/AvalancheMaskEditor/Private/AvaMaskEditorMode.h, строка 30 · prototype

```
bool UAvaMaskEditorMode::UsesToolkits() const
```

[Разбор связанной реализации](symbols-0835.md#sym-834217)

<a id="sym-834235"></a>

## UAvaMaskEditorMode::CreateToolkit

Plugins/VirtualProduction/Avalanche/Source/AvalancheMaskEditor/Private/AvaMaskEditorMode.h, строка 31 · prototype

```
void UAvaMaskEditorMode::CreateToolkit()
```

[Разбор связанной реализации](symbols-0835.md#sym-834218)

<a id="sym-834236"></a>

## UAvaMaskEditorMode::ModeTick

Plugins/VirtualProduction/Avalanche/Source/AvalancheMaskEditor/Private/AvaMaskEditorMode.h, строка 32 · prototype

```
void UAvaMaskEditorMode::ModeTick(float DeltaTime)
```

[Разбор связанной реализации](symbols-0835.md#sym-834219)

<a id="sym-834237"></a>

## UAvaMaskEditorMode::IsCompatibleWith

Plugins/VirtualProduction/Avalanche/Source/AvalancheMaskEditor/Private/AvaMaskEditorMode.h, строка 34 · prototype

```
bool UAvaMaskEditorMode::IsCompatibleWith(FEditorModeID OtherModeID) const
```

[Разбор связанной реализации](symbols-0835.md#sym-834220)

<a id="sym-834238"></a>

## UAvaMaskEditorMode::IsOperationSupportedForCurrentAsset

Plugins/VirtualProduction/Avalanche/Source/AvalancheMaskEditor/Private/AvaMaskEditorMode.h, строка 37 · function

```
bool UAvaMaskEditorMode::IsOperationSupportedForCurrentAsset(EAssetOperation InOperation) const
```

Результат определяет оператор == для левого операнда InOperation и правого операнда EAssetOperation::Save.

AST · строки 37–37

```
37 Возвращает InOperation == EAssetOperation::Save
```

<a id="sym-834239"></a>

## UAvaMaskEditorMode::OnSelectionChanged

Plugins/VirtualProduction/Avalanche/Source/AvalancheMaskEditor/Private/AvaMaskEditorMode.h, строка 41 · prototype

```
void UAvaMaskEditorMode::OnSelectionChanged(const UTypedElementSelectionSet * InSelectionSet)
```

[Разбор связанной реализации](symbols-0835.md#sym-834222)

<a id="sym-834240"></a>

## UAvaMaskEditorMode::GetCanvasReferencedByActor

Plugins/VirtualProduction/Avalanche/Source/AvalancheMaskEditor/Private/AvaMaskEditorMode.h, строка 42 · prototype

```
UGeometryMaskCanvas * UAvaMaskEditorMode::GetCanvasReferencedByActor(const AActor * InActor)
```

[Разбор связанной реализации](symbols-0835.md#sym-834223)

<a id="sym-834241"></a>

## UAvaMaskEditorMode::UpdatePreviewWidget

Plugins/VirtualProduction/Avalanche/Source/AvalancheMaskEditor/Private/AvaMaskEditorMode.h, строка 43 · prototype

```
void UAvaMaskEditorMode::UpdatePreviewWidget()
```

[Разбор связанной реализации](symbols-0835.md#sym-834224)

<a id="sym-834242"></a>

## UAvaMaskEditorMode::GetActorToParentTo

Plugins/VirtualProduction/Avalanche/Source/AvalancheMaskEditor/Private/AvaMaskEditorMode.h, строка 63 · prototype

```
AActor * UAvaMaskEditorMode::GetActorToParentTo() const
```

[Разбор связанной реализации](symbols-0835.md#sym-834221)

<a id="sym-834243"></a>

## UAvaMaskEditorMode::OnActorSpawned

Plugins/VirtualProduction/Avalanche/Source/AvalancheMaskEditor/Private/AvaMaskEditorMode.h, строка 65 · prototype

```
void UAvaMaskEditorMode::OnActorSpawned(AActor * InActor)
```

[Разбор связанной реализации](symbols-0835.md#sym-834225)

<a id="sym-834244"></a>

## UAvaMaskEditorMode::AddMaskToSelected

Plugins/VirtualProduction/Avalanche/Source/AvalancheMaskEditor/Private/AvaMaskEditorMode.h, строка 67 · prototype

```
bool UAvaMaskEditorMode::AddMaskToSelected(const TArray<AActor * > & InMaskingActors)
```

[Разбор связанной реализации](symbols-0835.md#sym-834226)

<a id="sym-834245"></a>

## UAvaMaskEditorMode::FindOrAddMaskModifier

Plugins/VirtualProduction/Avalanche/Source/AvalancheMaskEditor/Private/AvaMaskEditorMode.h, строка 69 · prototype

```
UAvaMask2DBaseModifier * UAvaMaskEditorMode::FindOrAddMaskModifier(AActor * InActor,const TSubclassOf<UAvaMask2DBaseModifier> & InMaskModifierType)
```

[Разбор связанной реализации](symbols-0835.md#sym-834227)

<a id="sym-834246"></a>

## UAvaMaskEditorMode::FindOrAddMaskModifier

Plugins/VirtualProduction/Avalanche/Source/AvalancheMaskEditor/Private/AvaMaskEditorMode.h, строка 73 · function

```
MaskModifierType * UAvaMaskEditorMode::FindOrAddMaskModifier(AActor * InActor)
```

AST · строки 73–76

```
75 Возвращает Cast<MaskModifierType>(FindOrAddMaskModifier(InActor, MaskModifierType::StaticClass()))
```

<a id="sym-834247"></a>

## UAvaMaskEditorMode::CanMaskSelected

Plugins/VirtualProduction/Avalanche/Source/AvalancheMaskEditor/Private/AvaMaskEditorMode.h, строка 79 · prototype

```
bool UAvaMaskEditorMode::CanMaskSelected(AActor * InSelectedActor=nullptr)
```

[Разбор связанной реализации](symbols-0835.md#sym-834228)

Комментарий исходника

```
Uses USelection if SelectedActor not specified.
```

<a id="sym-834248"></a>

## FAvalancheMaskEditorModule::StartupModule

Plugins/VirtualProduction/Avalanche/Source/AvalancheMaskEditor/Private/AvaMaskEditorModule.cpp, строка 23 · function

```
void FAvalancheMaskEditorModule::StartupModule()
```

AST · строки 23–46

```
27 Объявляет — FPropertyEditorModule& PropertyModule = FModuleManager::GetModuleChecked<FPropertyEditorModule>("PropertyEditor");
29 Объявляет — FOnGetDetailCustomizationInstance MaskCustomization = FOnGetDetailCustomizationInstance::CreateStatic(&FAvaMask2DModifierDetails::MakeInstance);
30 Вызывает PropertyModule.RegisterCustomClassLayout(UAvaMask2DReadModifier::StaticClass()->GetFName(), MaskCustomization)
31 Вызывает PropertyModule.RegisterCustomClassLayout(UAvaMask2DWriteModifier::StaticClass()->GetFName(), MaskCustomization)
33 Вызывает PropertyModule.NotifyCustomizationModuleChanged()
36 Если (FMediaPlateEditorModule* EditorModule = FModuleManager::LoadModulePtr<FMediaPlateEditorModule>("MediaPlateEditor"))
38   Вызывает EditorModule->OnGetMediaPlateMaterialAssetPaths().AddRaw(this, &FAvalancheMaskEditorModule::OnGetMediaPlateMaterialAssetPaths)
41 Вызывает FAvaMaskEditorCommands::Register()
43 Записывает в CommandList значение MakeShared<FUICommandList>()
45 Вызывает UToolMenus::RegisterStartupCallback(FSimpleMulticastDelegate::FDelegate::CreateRaw(this, &FAvalancheMaskEditorModule::RegisterMenus))
```

<a id="sym-834249"></a>

## FAvalancheMaskEditorModule::ShutdownModule

Plugins/VirtualProduction/Avalanche/Source/AvalancheMaskEditor/Private/AvaMaskEditorModule.cpp, строка 48 · function

```
void FAvalancheMaskEditorModule::ShutdownModule()
```

AST · строки 48–70

```
51 Если (FModuleManager::Get().IsModuleLoaded(TEXT("PropertyEditor")))
53   Если (FPropertyEditorModule* PropertyModule = FModuleManager::GetModulePtr<FPropertyEditorModule>("PropertyEditor"))
55     Вызывает PropertyModule->UnregisterCustomClassLayout(UAvaMask2DReadModifier::StaticClass()->GetFName())
56     Вызывает PropertyModule->UnregisterCustomClassLayout(UAvaMask2DWriteModifier::StaticClass()->GetFName())
57     Вызывает PropertyModule->NotifyCustomizationModuleChanged()
61 Если (FMediaPlateEditorModule* EditorModule = FModuleManager::GetModulePtr<FMediaPlateEditorModule>("MediaPlateEditor"))
63   Вызывает EditorModule->OnGetMediaPlateMaterialAssetPaths().RemoveAll(this)
66 Вызывает UToolMenus::UnRegisterStartupCallback(this)
67 Вызывает UToolMenus::UnregisterOwner(this)
69 Вызывает FAvaMaskEditorCommands::Unregister()
```

<a id="sym-834250"></a>

## FAvalancheMaskEditorModule::GetCommandList

Plugins/VirtualProduction/Avalanche/Source/AvalancheMaskEditor/Private/AvaMaskEditorModule.cpp, строка 72 · function

```
TSharedPtr<FUICommandList> FAvalancheMaskEditorModule::GetCommandList() const
```

AST · строки 72–75

```
74 Возвращает CommandList
```

<a id="sym-834251"></a>

## FAvalancheMaskEditorModule::ToggleEditorMode

Plugins/VirtualProduction/Avalanche/Source/AvalancheMaskEditor/Private/AvaMaskEditorModule.cpp, строка 77 · function

```
void FAvalancheMaskEditorModule::ToggleEditorMode()
```

AST · строки 77–80

```
79 Вызывает GLevelEditorModeTools().ActivateMode(UAvaMaskEditorMode::EM_MotionDesignMaskEditorModeId, true)
```

<a id="sym-834252"></a>

## FAvalancheMaskEditorModule::GetStatusBarWidgetMenuContent

Plugins/VirtualProduction/Avalanche/Source/AvalancheMaskEditor/Private/AvaMaskEditorModule.cpp, строка 82 · function

```
TSharedRef<SWidget> FAvalancheMaskEditorModule::GetStatusBarWidgetMenuContent()
```

AST · строки 82–104

```
84 Объявляет — UToolMenus* ToolMenus = UToolMenus::Get();
86 Объявляет — static const FName MenuName = TEXT("AvaMaskEditor.StatusBar");
87 Объявляет — UToolMenu* ContextMenu = ToolMenus->FindMenu(MenuName);
88 Если (!ContextMenu)
90   Записывает в ContextMenu значение ToolMenus->RegisterMenu(MenuName, NAME_None, EMultiBoxType::Menu)
91   Объявляет — FToolMenuSection& Section = ContextMenu->AddSection(TEXT("Mask"));
92   Вызывает Section.AddEntry(FToolMenuEntry::InitMenuEntryWithCommandList( FAvaMaskEditorCommands::Get().ShowVisualizeMasks, GetCommandList(), LOCTEXT("ShowVisualizeMasks", "Visualize Masks")))
98 Если (!ContextMenu)
100   Возвращает SNullWidget::NullWidget
103 Возвращает ToolMenus->GenerateWidget(ContextMenu)
```

<a id="sym-834253"></a>

## FAvalancheMaskEditorModule::OnToggleMaskModeClicked

Plugins/VirtualProduction/Avalanche/Source/AvalancheMaskEditor/Private/AvaMaskEditorModule.cpp, строка 106 · function

```
FReply FAvalancheMaskEditorModule::OnToggleMaskModeClicked()
```

AST · строки 106–113

```
108 Вызывает check(CommandList.IsValid())
110 Возвращает GetCommandList()->ExecuteAction(FAvaMaskEditorCommands::Get().ToggleMaskMode.ToSharedRef()) ? FReply::Handled() : FReply::Unhandled()
```

<a id="sym-834254"></a>

## FAvalancheMaskEditorModule::OnGetMediaPlateMaterialAssetPaths

Plugins/VirtualProduction/Avalanche/Source/AvalancheMaskEditor/Private/AvaMaskEditorModule.cpp, строка 115 · function

```
void FAvalancheMaskEditorModule::OnGetMediaPlateMaterialAssetPaths(TArray<FName> & OutAssetPaths)
```

AST · строки 115–119

```
118 Вызывает OutAssetPaths.AddUnique(FName("/Avalanche/MaskResources/MediaPlate"))
```

<a id="sym-834255"></a>

## FAvalancheMaskEditorModule::RegisterMenus

Plugins/VirtualProduction/Avalanche/Source/AvalancheMaskEditor/Private/AvaMaskEditorModule.cpp, строка 121 · function

```
void FAvalancheMaskEditorModule::RegisterMenus()
```

AST · строки 121–185

```
124 Объявляет — FToolMenuOwnerScoped OwnerScoped(this);
127 Объявляет — UToolMenu* Menu = UToolMenus::Get()->ExtendMenu("LevelEditor.MainMenu.Window");
129 Объявляет — FToolMenuSection& Section = Menu->FindOrAddSection("WindowLayout");
130 Вызывает Section.AddMenuEntryWithCommandList(FAvaMaskEditorCommands::Get().ToggleMaskMode, CommandList)
136 Объявляет — static FName ToolkitOverlayMenuName = UE::AvaMaskEditor::Internal::ToolkitOverlayMenuName;
138 Объявляет — FToolMenuContext MenuContext(CommandList);
140 Объявляет — UToolMenu* Menu = UToolMenus::Get()->RegisterMenu(ToolkitOverlayMenuName, NAME_None, EMultiBoxType::ToolBar, false);
141 Записывает в Menu->Context значение MenuContext
145 Объявляет — UToolMenu* ToolbarMenu = UToolMenus::Get()->ExtendMenu(TEXT("AvalancheLevelViewport.StatusBar"));
147 Объявляет — FToolMenuSection& Section = ToolbarMenu->FindOrAddSection("ModeToggles");
149 Объявляет — static const FButtonStyle* Style = &FAppStyle::Get().GetWidgetStyle<FButtonStyle>("SimpleButton");
150 Объявляет — static const FMargin Margin = FMargin(1.0f, 2.0f, 1.0f, 2.0f);
151 Объявляет — static const FVector2D ImageSize = FVector2D(16.0f, 16.0f);
153 Объявляет — TSharedRef<SWidget> MaskStatusBarWidget = SNew(SAvaMultiComboButton) .ButtonStyle(Style) .ContentPadding(Margin) .ToolTipText(FAvaMaskEditorCommands::Get().ToggleMaskMode->GetDescription()) .HasDownArrow(false) .OnGetMenuContent(FOnGetContent::CreateRaw(this, &FAvalancheMaskEditorModule::GetStatusBarWidgetMenuContent)) .OnButtonClicked(FOnClicked::CreateRaw(this, &FAvalancheMaskEditorModule::OnToggleMaskModeClicked)) .ButtonContent() [ SNew(SOverlay) + SOverlay::Slot() .Padding(0.f, 0.f, ImageSize.X - 1.f, 0.f) [ SNew(SImage) .Image(FSlateIcon(FAvaMaskEditorStyle::Get().GetStyleSetName(), TEXT("AvaMaskEditor.ToggleMaskMode.Small")).GetIcon()) .DesiredSizeOverride(ImageSize) ] + SOverlay::Slot() .Padding(ImageSize.X - 1.f, 0.f, 0.f, 0.f) [ SNew(SImage) .Image(FAppStyle::Get().GetBrush("Icons.ChevronDown")) .DesiredSizeOverride(ImageSize) .ColorAndOpacity(FSlateColor(FLinearColor(0.5f, 0.5f, 0.5f, 1.f))) ] ];
181 Вызывает Section.AddEntry(FToolMenuEntry::InitWidget(TEXT("AvaMaskEditor.StatusBar.Toggle"), MaskStatusBarWidget, FText::GetEmpty(), true))
```

<a id="sym-834256"></a>

## FAvalancheMaskEditorModule::StartupModule

Plugins/VirtualProduction/Avalanche/Source/AvalancheMaskEditor/Private/AvaMaskEditorModule.h, строка 18 · prototype

```
void FAvalancheMaskEditorModule::StartupModule()
```

[Разбор связанной реализации](symbols-0835.md#sym-834248)

Комментарий исходника

```
~Begin IModuleInterface
```

<a id="sym-834257"></a>

## FAvalancheMaskEditorModule::ShutdownModule

Plugins/VirtualProduction/Avalanche/Source/AvalancheMaskEditor/Private/AvaMaskEditorModule.h, строка 19 · prototype

```
void FAvalancheMaskEditorModule::ShutdownModule()
```

[Разбор связанной реализации](symbols-0835.md#sym-834249)

<a id="sym-834258"></a>

## FAvalancheMaskEditorModule::GetCommandList

Plugins/VirtualProduction/Avalanche/Source/AvalancheMaskEditor/Private/AvaMaskEditorModule.h, строка 22 · prototype

```
TSharedPtr<FUICommandList> FAvalancheMaskEditorModule::GetCommandList() const
```

[Разбор связанной реализации](symbols-0835.md#sym-834250)

<a id="sym-834259"></a>

## FAvalancheMaskEditorModule::RegisterMenus

Plugins/VirtualProduction/Avalanche/Source/AvalancheMaskEditor/Private/AvaMaskEditorModule.h, строка 25 · prototype

```
void FAvalancheMaskEditorModule::RegisterMenus()
```

[Разбор связанной реализации](symbols-0835.md#sym-834255)

<a id="sym-834260"></a>

## FAvalancheMaskEditorModule::ToggleEditorMode

Plugins/VirtualProduction/Avalanche/Source/AvalancheMaskEditor/Private/AvaMaskEditorModule.h, строка 26 · prototype

```
void FAvalancheMaskEditorModule::ToggleEditorMode()
```

[Разбор связанной реализации](symbols-0835.md#sym-834251)

<a id="sym-834261"></a>

## FAvalancheMaskEditorModule::GetStatusBarWidgetMenuContent

Plugins/VirtualProduction/Avalanche/Source/AvalancheMaskEditor/Private/AvaMaskEditorModule.h, строка 28 · prototype

```
TSharedRef<SWidget> FAvalancheMaskEditorModule::GetStatusBarWidgetMenuContent()
```

[Разбор связанной реализации](symbols-0835.md#sym-834252)

<a id="sym-834262"></a>

## FAvalancheMaskEditorModule::OnToggleMaskModeClicked

Plugins/VirtualProduction/Avalanche/Source/AvalancheMaskEditor/Private/AvaMaskEditorModule.h, строка 29 · prototype

```
FReply FAvalancheMaskEditorModule::OnToggleMaskModeClicked()
```

[Разбор связанной реализации](symbols-0835.md#sym-834253)

<a id="sym-834263"></a>

## FAvalancheMaskEditorModule::OnGetMediaPlateMaterialAssetPaths

Plugins/VirtualProduction/Avalanche/Source/AvalancheMaskEditor/Private/AvaMaskEditorModule.h, строка 30 · prototype

```
void FAvalancheMaskEditorModule::OnGetMediaPlateMaterialAssetPaths(TArray<FName> & OutAssetPaths)
```

[Разбор связанной реализации](symbols-0835.md#sym-834254)

<a id="sym-834264"></a>

## FAvaMaskSceneViewExtension::FAvaMaskSceneViewExtension

Plugins/VirtualProduction/Avalanche/Source/AvalancheMaskEditor/Private/AvaMaskEditorSVE.cpp, строка 21 · function

```
FAvaMaskSceneViewExtension::FAvaMaskSceneViewExtension(const FAutoRegister & AutoRegister,UWorld * InWorld)
```

AST · строки 21–27

```
24 Инициализирует — : FWorldSceneViewExtension(AutoRegister, InWorld)
26 Записывает в PostProcessMaterial значение FString(UE::AvaMask::Private::SceneViewPostProcessMaterialPath)
```

<a id="sym-834265"></a>

## FAvaMaskSceneViewExtension::SetupView

Plugins/VirtualProduction/Avalanche/Source/AvalancheMaskEditor/Private/AvaMaskEditorSVE.cpp, строка 29 · function

```
void FAvaMaskSceneViewExtension::SetupView(FSceneViewFamily & InViewFamily,FSceneView & InView)
```

AST с фрагментами · строки 29–48

```
34 Если (GetDefault<URendererSettings>()->CustomDepthStencil != ECustomDepthStencil::EnabledWithStencil)
36   Вызывает UE_LOGF(LogAvaMaskEditor, Warning, "The Mask overlay requires CustomDepth to be \"EnabledWithStencil\" in Project Settings.")
38 Иначе
40   Объявляет — FPostProcessSettings PostProcessSettings = InView.FinalPostProcessSettings;
41   Если (UMaterialInterface* BlendableMaterial = PostProcessMaterial.LoadSynchronous())
43     Записывает в PostProcessMaterialMID значение UMaterialInstanceDynamic::Create(BlendableMaterial, GetTransientPackage())
44     Вызывает PostProcessSettings.AddBlendable(PostProcessMaterialMID, 1.0f)
46   Вызывает InView.OverridePostProcessSettings(PostProcessSettings, 1.0f)
```

<a id="sym-834266"></a>

## FAvaMaskSceneViewExtension::BeginRenderViewFamily

Plugins/VirtualProduction/Avalanche/Source/AvalancheMaskEditor/Private/AvaMaskEditorSVE.cpp, строка 50 · function

```
void FAvaMaskSceneViewExtension::BeginRenderViewFamily(FSceneViewFamily & InViewFamily)
```

AST · строки 50–52

```
51 Пустое тело функции.
```

<a id="sym-834267"></a>

## FAvaMaskSceneViewExtension::IsActiveThisFrame_Internal

Plugins/VirtualProduction/Avalanche/Source/AvalancheMaskEditor/Private/AvaMaskEditorSVE.cpp, строка 54 · function

```
bool FAvaMaskSceneViewExtension::IsActiveThisFrame_Internal(const FSceneViewExtensionContext & Context) const
```

AST · строки 54–85

```
56 Объявляет — bool bIsActive = FWorldSceneViewExtension::IsActiveThisFrame_Internal(Context);
57 Если (!bIsActive)
59   Возвращает false
62 Если (GEditor)
64   Если (GEditor->IsSimulatingInEditor())
66     Записывает в bIsActive значение GetWorld()->WorldType == EWorldType::Editor
68   Иначе
68     Если (GEditor->PlayWorld)
70       Записывает в bIsActive значение GetWorld()->WorldType == EWorldType::PIE
72     Иначе
74       Записывает в bIsActive значение GetWorld()->WorldType == EWorldType::Editor
78 Если (bIsActive)
81   Записывает в bIsActive значение GLevelEditorModeTools().IsModeActive(UAvaMaskEditorMode::EM_MotionDesignMaskEditorModeId)
84 Возвращает bIsActive
```

<a id="sym-834268"></a>

## FAvaMaskSceneViewExtension::AddReferencedObjects

Plugins/VirtualProduction/Avalanche/Source/AvalancheMaskEditor/Private/AvaMaskEditorSVE.cpp, строка 87 · function

```
void FAvaMaskSceneViewExtension::AddReferencedObjects(FReferenceCollector & InCollector)
```

Передаёт управление InCollector.AddReferencedObject с аргументами PostProcessMaterialMID. Сам вызов записан как отдельная инструкция.

AST · строки 87–90

```
89 Вызывает InCollector.AddReferencedObject(PostProcessMaterialMID)
```

<a id="sym-834269"></a>

## FAvaMaskSceneViewExtension::GetReferencerName

Plugins/VirtualProduction/Avalanche/Source/AvalancheMaskEditor/Private/AvaMaskEditorSVE.cpp, строка 92 · function

```
FString FAvaMaskSceneViewExtension::GetReferencerName() const
```

Возвращает результат TEXT с аргументами "FAvaMaskSceneViewExtension". Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 92–95

```
94 Возвращает TEXT("FAvaMaskSceneViewExtension")
```

<a id="sym-834270"></a>

## FAvaMaskSceneViewExtension::FAvaMaskSceneViewExtension

Plugins/VirtualProduction/Avalanche/Source/AvalancheMaskEditor/Private/AvaMaskEditorSVE.h, строка 14 · prototype

```
FAvaMaskSceneViewExtension::FAvaMaskSceneViewExtension(const FAutoRegister & AutoRegister,UWorld * InWorld)
```

[Разбор связанной реализации](symbols-0835.md#sym-834264)

<a id="sym-834271"></a>

## FAvaMaskSceneViewExtension::SetupView

Plugins/VirtualProduction/Avalanche/Source/AvalancheMaskEditor/Private/AvaMaskEditorSVE.h, строка 17 · prototype

```
void FAvaMaskSceneViewExtension::SetupView(FSceneViewFamily & InViewFamily,FSceneView & InView)
```

[Разбор связанной реализации](symbols-0835.md#sym-834265)

Комментарий исходника

```
~Begin ISceneViewExtension
```

<a id="sym-834272"></a>

## FAvaMaskSceneViewExtension::BeginRenderViewFamily

Plugins/VirtualProduction/Avalanche/Source/AvalancheMaskEditor/Private/AvaMaskEditorSVE.h, строка 18 · prototype

```
void FAvaMaskSceneViewExtension::BeginRenderViewFamily(FSceneViewFamily & InViewFamily)
```

[Разбор связанной реализации](symbols-0835.md#sym-834266)

<a id="sym-834273"></a>

## FAvaMaskSceneViewExtension::IsActiveThisFrame_Internal

Plugins/VirtualProduction/Avalanche/Source/AvalancheMaskEditor/Private/AvaMaskEditorSVE.h, строка 19 · prototype

```
bool FAvaMaskSceneViewExtension::IsActiveThisFrame_Internal(const FSceneViewExtensionContext & Context) const
```

[Разбор связанной реализации](symbols-0835.md#sym-834267)

<a id="sym-834274"></a>

## FAvaMaskSceneViewExtension::AddReferencedObjects

Plugins/VirtualProduction/Avalanche/Source/AvalancheMaskEditor/Private/AvaMaskEditorSVE.h, строка 23 · prototype

```
void FAvaMaskSceneViewExtension::AddReferencedObjects(FReferenceCollector & InCollector)
```

[Разбор связанной реализации](symbols-0835.md#sym-834268)

Комментарий исходника

```
~Begin FGCObject Interface
```

<a id="sym-834275"></a>

## FAvaMaskSceneViewExtension::GetReferencerName

Plugins/VirtualProduction/Avalanche/Source/AvalancheMaskEditor/Private/AvaMaskEditorSVE.h, строка 24 · prototype

```
FString FAvaMaskSceneViewExtension::GetReferencerName() const
```

[Разбор связанной реализации](symbols-0835.md#sym-834269)

<a id="sym-834276"></a>

## FAvaMaskEditorStyle::FAvaMaskEditorStyle

Plugins/VirtualProduction/Avalanche/Source/AvalancheMaskEditor/Private/AvaMaskEditorStyle.cpp, строка 13 · function

```
FAvaMaskEditorStyle::FAvaMaskEditorStyle()
```

AST · строки 13–49

```
14 Инициализирует — : FSlateStyleSet(TEXT("AvaMaskEditor"))
16 Объявляет — const FVector2D Icon16x16(16.0f, 16.0f);
17 Объявляет — const FVector2D Icon20x20(20.0f, 20.0f);
19 Объявляет — const TSharedPtr<IPlugin> Plugin = IPluginManager::Get().FindPlugin(UE_PLUGIN_NAME);
20 Вызывает check(Plugin.IsValid())
22 Вызывает SetContentRoot(Plugin->GetBaseDir() / TEXT("Resources"))
24 Вызывает Set("AvaMaskEditor.ToggleMaskMode.Small", new IMAGE_BRUSH_SVG(TEXT("Icons/MaskIcons/Mode_On"), Icon16x16))
25 Вызывает Set("AvaMaskEditor.ToggleMaskMode", new IMAGE_BRUSH_SVG(TEXT("Icons/MaskIcons/Mode_On"), Icon20x20))
26 Вызывает Set("AvaMaskEditor.ToggleShowAllMasks", new IMAGE_BRUSH_SVG(TEXT("Icons/MaskIcons/Disable"), Icon20x20))
27 Вызывает Set("AvaMaskEditor.ToggleDisableMask", new IMAGE_BRUSH_SVG(TEXT("Icons/MaskIcons/Disable"), Icon20x20))
28 Вызывает Set("AvaMaskEditor.ToggleIsolateMask", new IMAGE_BRUSH_SVG(TEXT("Icons/MaskIcons/Disable"), Icon20x20))
31 Объявляет — FToolBarStyle ViewportOverlayToolbarStyle = FAppStyle::Get().GetWidgetStyle<FToolBarStyle>(TEXT("AssetEditorToolbar"));
33 Вызывает ViewportOverlayToolbarStyle.SetButtonPadding( FMargin(0.0f, 0.0f))
34 Вызывает ViewportOverlayToolbarStyle.SetCheckBoxPadding( FMargin(0.0f, 0.0f))
35 Вызывает ViewportOverlayToolbarStyle.SetComboButtonPadding( FMargin(0.0f, 0.0f))
36 Вызывает ViewportOverlayToolbarStyle.SetIndentedBlockPadding(FMargin(0.0f, 0.0f))
37 Вызывает ViewportOverlayToolbarStyle.SetBlockPadding( FMargin(0.0f, 0.0f))
38 Вызывает ViewportOverlayToolbarStyle.SetSeparatorPadding( FMargin(0.0f, 0.0f))
39 Записывает в ViewportOverlayToolbarStyle.bShowLabels значение false
40 Вызывает ViewportOverlayToolbarStyle.SetBackground(FSlateColorBrush(FStyleColors::Transparent))
41 Вызывает ViewportOverlayToolbarStyle.SetBackgroundPadding(0)
42 Вызывает ViewportOverlayToolbarStyle.SetButtonPadding(0)
43 Вызывает ViewportOverlayToolbarStyle.SetCheckBoxPadding(0)
45 Вызывает Set("AvaMaskEditor.ViewportOverlayToolbar", ViewportOverlayToolbarStyle)
48 Вызывает FSlateStyleRegistry::RegisterSlateStyle(*this)
```

<a id="sym-834277"></a>

## FAvaMaskEditorStyle::~FAvaMaskEditorStyle

Plugins/VirtualProduction/Avalanche/Source/AvalancheMaskEditor/Private/AvaMaskEditorStyle.cpp, строка 51 · function

```
FAvaMaskEditorStyle::~FAvaMaskEditorStyle()
```

Передаёт управление FSlateStyleRegistry::UnRegisterSlateStyle с аргументами *this. Сам вызов записан как отдельная инструкция.

AST · строки 51–54

```
53 Вызывает FSlateStyleRegistry::UnRegisterSlateStyle(*this)
```

<a id="sym-834278"></a>

## FAvaMaskEditorStyle::Get

Plugins/VirtualProduction/Avalanche/Source/AvalancheMaskEditor/Private/AvaMaskEditorStyle.h, строка 10 · function

```
FAvaMaskEditorStyle & FAvaMaskEditorStyle::Get()
```

Границы Ctags · строки 10–14

```
12 Объявляет — static FAvaMaskEditorStyle Instance;
13 Возвращает Instance
```

<a id="sym-834279"></a>

## FAvaMaskEditorStyle::FAvaMaskEditorStyle

Plugins/VirtualProduction/Avalanche/Source/AvalancheMaskEditor/Private/AvaMaskEditorStyle.h, строка 16 · prototype

```
FAvaMaskEditorStyle::FAvaMaskEditorStyle()
```

[Разбор связанной реализации](symbols-0835.md#sym-834276)

<a id="sym-834280"></a>

## UAvaMaskEditorWorldSubsystem::Initialize

Plugins/VirtualProduction/Avalanche/Source/AvalancheMaskEditor/Private/AvaMaskEditorSubsystem.cpp, строка 15 · function

```
void UAvaMaskEditorWorldSubsystem::Initialize(FSubsystemCollectionBase & Collection)
```

AST · строки 15–22

```
17 Вызывает Super::Initialize(Collection)
19 Объявляет — UWorld* World = GetWorld();
21 Записывает в SceneViewExtension значение FSceneViewExtensions::NewExtension<FAvaMaskSceneViewExtension>(World)
```

<a id="sym-834281"></a>

## UAvaMaskEditorSubsystem::Initialize

Plugins/VirtualProduction/Avalanche/Source/AvalancheMaskEditor/Private/AvaMaskEditorSubsystem.cpp, строка 24 · function

```
void UAvaMaskEditorSubsystem::Initialize(FSubsystemCollectionBase & Collection)
```

AST · строки 24–63

```
27 Объявляет — const TSharedPtr<FUICommandList> CommandList = FModuleManager::Get().LoadModuleChecked<FAvalancheMaskEditorModule>(UE_MODULE_NAME).GetCommandList();
29 Вызывает CommandList->MapAction( FAvaMaskEditorCommands::Get().ShowVisualizeMasks, FExecuteAction::CreateUObject(this, &UAvaMaskEditorSubsystem::ShowVisualizeMasks), FCanExecuteAction())
34 Вызывает CommandList->MapAction( FAvaMaskEditorCommands::Get().ToggleMaskMode, FExecuteAction::CreateUObject(this, &UAvaMaskEditorSubsystem::ToggleEditorMode), FCanExecuteAction(), FIsActionChecked::CreateUObject(this, &UAvaMaskEditorSubsystem::IsEditorModeActive), FIsActionButtonVisible())
41 Вызывает CommandList->MapAction( FAvaMaskEditorCommands::Get().ToggleShowAllMasks, FExecuteAction::CreateUObject(this, &UAvaMaskEditorSubsystem::ToggleShowAllMasks), FCanExecuteAction(), FIsActionChecked::CreateUObject(this, &UAvaMaskEditorSubsystem::IsShowingAllMasks), FIsActionButtonVisible())
48 Вызывает CommandList->MapAction( FAvaMaskEditorCommands::Get().ToggleIsolateMask, FExecuteAction::CreateUObject(this, &UAvaMaskEditorSubsystem::ToggleIsolateSelectedMask), FCanExecuteAction(), FIsActionChecked::CreateUObject(this, &UAvaMaskEditorSubsystem::IsIsolatingSelectedMask), FIsActionButtonVisible())
55 Вызывает CommandList->MapAction( FAvaMaskEditorCommands::Get().ToggleEnableMask, FExecuteAction::CreateUObject(this, &UAvaMaskEditorSubsystem::ToggleEnableSelectedMask), FCanExecuteAction(), FIsActionChecked::CreateUObject(this, &UAvaMaskEditorSubsystem::IsSelectedMaskEnabled), FIsActionButtonVisible())
62 Вызывает Super::Initialize(Collection)
```

<a id="sym-834282"></a>

## UAvaMaskEditorSubsystem::Deinitialize

Plugins/VirtualProduction/Avalanche/Source/AvalancheMaskEditor/Private/AvaMaskEditorSubsystem.cpp, строка 65 · function

```
void UAvaMaskEditorSubsystem::Deinitialize()
```

Передаёт управление Super::Deinitialize без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 65–68

```
67 Вызывает Super::Deinitialize()
```

<a id="sym-834283"></a>

## UAvaMaskEditorSubsystem::ShowVisualizeMasks

Plugins/VirtualProduction/Avalanche/Source/AvalancheMaskEditor/Private/AvaMaskEditorSubsystem.cpp, строка 70 · function

```
void UAvaMaskEditorSubsystem::ShowVisualizeMasks()
```

AST · строки 70–74

```
72 Объявляет — static constexpr const TCHAR* Cmd = TEXT("GeometryMask.Visualize");
73 Вызывает GEngine->Exec(nullptr, Cmd)
```

<a id="sym-834284"></a>

## UAvaMaskEditorSubsystem::ToggleEditorMode

Plugins/VirtualProduction/Avalanche/Source/AvalancheMaskEditor/Private/AvaMaskEditorSubsystem.cpp, строка 76 · function

```
void UAvaMaskEditorSubsystem::ToggleEditorMode()
```

AST · строки 76–79

```
78 Вызывает GLevelEditorModeTools().ActivateMode(UAvaMaskEditorMode::EM_MotionDesignMaskEditorModeId, true)
```

<a id="sym-834285"></a>

## UAvaMaskEditorSubsystem::IsEditorModeActive

Plugins/VirtualProduction/Avalanche/Source/AvalancheMaskEditor/Private/AvaMaskEditorSubsystem.cpp, строка 81 · function

```
bool UAvaMaskEditorSubsystem::IsEditorModeActive()
```

AST · строки 81–84

```
83 Возвращает GLevelEditorModeTools().IsModeActive(UAvaMaskEditorMode::EM_MotionDesignMaskEditorModeId)
```

<a id="sym-834286"></a>

## UAvaMaskEditorSubsystem::ToggleShowAllMasks

Plugins/VirtualProduction/Avalanche/Source/AvalancheMaskEditor/Private/AvaMaskEditorSubsystem.cpp, строка 86 · function

```
void UAvaMaskEditorSubsystem::ToggleShowAllMasks()
```

AST · строки 86–88

```
87 Пустое тело функции.
```

<a id="sym-834287"></a>

## UAvaMaskEditorSubsystem::IsShowingAllMasks

Plugins/VirtualProduction/Avalanche/Source/AvalancheMaskEditor/Private/AvaMaskEditorSubsystem.cpp, строка 90 · function

```
bool UAvaMaskEditorSubsystem::IsShowingAllMasks()
```

AST · строки 90–93

```
92 Возвращает bIsShowingAllMasks
```

<a id="sym-834288"></a>

## UAvaMaskEditorSubsystem::ToggleIsolateSelectedMask

Plugins/VirtualProduction/Avalanche/Source/AvalancheMaskEditor/Private/AvaMaskEditorSubsystem.cpp, строка 95 · function

```
void UAvaMaskEditorSubsystem::ToggleIsolateSelectedMask()
```

AST · строки 95–97

```
96 Пустое тело функции.
```

<a id="sym-834289"></a>

## UAvaMaskEditorSubsystem::IsIsolatingSelectedMask

Plugins/VirtualProduction/Avalanche/Source/AvalancheMaskEditor/Private/AvaMaskEditorSubsystem.cpp, строка 99 · function

```
bool UAvaMaskEditorSubsystem::IsIsolatingSelectedMask()
```

AST · строки 99–102

```
101 Возвращает bIsIsolatingSelectedMask
```

<a id="sym-834290"></a>

## UAvaMaskEditorSubsystem::ToggleEnableSelectedMask

Plugins/VirtualProduction/Avalanche/Source/AvalancheMaskEditor/Private/AvaMaskEditorSubsystem.cpp, строка 104 · function

```
void UAvaMaskEditorSubsystem::ToggleEnableSelectedMask()
```

AST · строки 104–106

```
105 Пустое тело функции.
```

<a id="sym-834291"></a>

## UAvaMaskEditorSubsystem::IsSelectedMaskEnabled

Plugins/VirtualProduction/Avalanche/Source/AvalancheMaskEditor/Private/AvaMaskEditorSubsystem.cpp, строка 108 · function

```
bool UAvaMaskEditorSubsystem::IsSelectedMaskEnabled()
```

AST · строки 108–111

```
110 Возвращает bIsSelectedMaskEnabled
```

<a id="sym-834292"></a>

## UAvaMaskEditorWorldSubsystem::Initialize

Plugins/VirtualProduction/Avalanche/Source/AvalancheMaskEditor/Private/AvaMaskEditorSubsystem.h, строка 25 · prototype

```
void UAvaMaskEditorWorldSubsystem::Initialize(FSubsystemCollectionBase & Collection)
```

[Разбор связанной реализации](symbols-0835.md#sym-834280)

Комментарий исходника

```
~Begin USubsystem
```

<a id="sym-834293"></a>

## UAvaMaskEditorSubsystem::Initialize

Plugins/VirtualProduction/Avalanche/Source/AvalancheMaskEditor/Private/AvaMaskEditorSubsystem.h, строка 40 · prototype

```
void UAvaMaskEditorSubsystem::Initialize(FSubsystemCollectionBase & Collection)
```

[Разбор связанной реализации](symbols-0835.md#sym-834281)

Комментарий исходника

```
~Begin UEditorSubsystem
```

<a id="sym-834294"></a>

## UAvaMaskEditorSubsystem::Deinitialize

Plugins/VirtualProduction/Avalanche/Source/AvalancheMaskEditor/Private/AvaMaskEditorSubsystem.h, строка 41 · prototype

```
void UAvaMaskEditorSubsystem::Deinitialize()
```

[Разбор связанной реализации](symbols-0835.md#sym-834282)

<a id="sym-834295"></a>

## UAvaMaskEditorSubsystem::ShowVisualizeMasks

Plugins/VirtualProduction/Avalanche/Source/AvalancheMaskEditor/Private/AvaMaskEditorSubsystem.h, строка 45 · prototype

```
void UAvaMaskEditorSubsystem::ShowVisualizeMasks()
```

[Разбор связанной реализации](symbols-0835.md#sym-834283)

<a id="sym-834296"></a>

## UAvaMaskEditorSubsystem::ToggleEditorMode

Plugins/VirtualProduction/Avalanche/Source/AvalancheMaskEditor/Private/AvaMaskEditorSubsystem.h, строка 47 · prototype

```
void UAvaMaskEditorSubsystem::ToggleEditorMode()
```

[Разбор связанной реализации](symbols-0835.md#sym-834284)

<a id="sym-834297"></a>

## UAvaMaskEditorSubsystem::IsEditorModeActive

Plugins/VirtualProduction/Avalanche/Source/AvalancheMaskEditor/Private/AvaMaskEditorSubsystem.h, строка 48 · prototype

```
bool UAvaMaskEditorSubsystem::IsEditorModeActive()
```

[Разбор связанной реализации](symbols-0835.md#sym-834285)

<a id="sym-834298"></a>

## UAvaMaskEditorSubsystem::ToggleShowAllMasks

Plugins/VirtualProduction/Avalanche/Source/AvalancheMaskEditor/Private/AvaMaskEditorSubsystem.h, строка 50 · prototype

```
void UAvaMaskEditorSubsystem::ToggleShowAllMasks()
```

[Разбор связанной реализации](symbols-0835.md#sym-834286)

<a id="sym-834299"></a>

## UAvaMaskEditorSubsystem::IsShowingAllMasks

Plugins/VirtualProduction/Avalanche/Source/AvalancheMaskEditor/Private/AvaMaskEditorSubsystem.h, строка 51 · prototype

```
bool UAvaMaskEditorSubsystem::IsShowingAllMasks()
```

[Разбор связанной реализации](symbols-0835.md#sym-834287)

<a id="sym-834300"></a>

## UAvaMaskEditorSubsystem::ToggleIsolateSelectedMask

Plugins/VirtualProduction/Avalanche/Source/AvalancheMaskEditor/Private/AvaMaskEditorSubsystem.h, строка 53 · prototype

```
void UAvaMaskEditorSubsystem::ToggleIsolateSelectedMask()
```

[Разбор связанной реализации](symbols-0835.md#sym-834288)

<a id="sym-834301"></a>

## UAvaMaskEditorSubsystem::IsIsolatingSelectedMask

Plugins/VirtualProduction/Avalanche/Source/AvalancheMaskEditor/Private/AvaMaskEditorSubsystem.h, строка 54 · prototype

```
bool UAvaMaskEditorSubsystem::IsIsolatingSelectedMask()
```

[Разбор связанной реализации](symbols-0835.md#sym-834289)

<a id="sym-834302"></a>

## UAvaMaskEditorSubsystem::ToggleEnableSelectedMask

Plugins/VirtualProduction/Avalanche/Source/AvalancheMaskEditor/Private/AvaMaskEditorSubsystem.h, строка 56 · prototype

```
void UAvaMaskEditorSubsystem::ToggleEnableSelectedMask()
```

[Разбор связанной реализации](symbols-0835.md#sym-834290)

<a id="sym-834303"></a>

## UAvaMaskEditorSubsystem::IsSelectedMaskEnabled

Plugins/VirtualProduction/Avalanche/Source/AvalancheMaskEditor/Private/AvaMaskEditorSubsystem.h, строка 57 · prototype

```
bool UAvaMaskEditorSubsystem::IsSelectedMaskEnabled()
```

[Разбор связанной реализации](symbols-0835.md#sym-834291)

<a id="sym-834304"></a>

## FAvaMask2DModifierDetails::CustomizeDetails

Plugins/VirtualProduction/Avalanche/Source/AvalancheMaskEditor/Private/Details/AvaMask2DModifierDetails.cpp, строка 12 · function

```
void FAvaMask2DModifierDetails::CustomizeDetails(IDetailLayoutBuilder & InDetailBuilder)
```

AST · строки 12–72

```
14 Объявляет — IDetailCategoryBuilder& MaskCategory = InDetailBuilder.EditCategory(TEXT("Mask2D"));
15 Вызывает MaskCategory.SetIsEmpty(true)
17 Объявляет — TFunction<TSharedPtr<IPropertyHandle>(const TSharedPtr<IPropertyHandle>&)> GetInnerRootHandle;
18 Записывает в GetInnerRootHandle значение [&GetInnerRootHandle](const TSharedPtr<IPropertyHandle>& InPropertyHandle) { uint32 NumChildren; InPropertyHandle->GetNumChildren(NumChildren); if (NumChildren == 1) { return GetInnerRootHandle(InPropertyHandle->GetChildHandle(0)); } // No children, or more than one, so return self as the "last valid" handle return InPropertyHandle; }
33 Объявляет — IDetailCategoryBuilder& EffectsCategory = InDetailBuilder.EditCategory(TEXT("Effects"));
35 Объявляет — static const FName CanvasPropertyPath = TEXT("CanvasWeak");
36 Объявляет — TSharedRef<IPropertyHandle> CanvasPropertyHandle = InDetailBuilder.GetProperty(CanvasPropertyPath, UAvaMask2DBaseModifier::StaticClass());
38 Вызывает EffectsCategory.InitiallyCollapsed(false)
39 Вызывает EffectsCategory.SetSortOrder(MaskCategory.GetSortOrder() + 1)
41 Если (CanvasPropertyHandle->IsValidHandle())
43   Вызывает CanvasPropertyHandle->MarkHiddenByCustomization()
45   Объявляет — static TArray<FName, TInlineAllocator<3>> CanvasExcludePropertyNames = { TEXT("CanvasName"), TEXT("CanvasResource"), TEXT("ColorChannel") };
51   Объявляет — const TSharedPtr<IPropertyHandle> CanvasInnerHandle = GetInnerRootHandle(CanvasPropertyHandle);
53   Объявляет — uint32 NumChildren = 0;
54   Если (CanvasInnerHandle->GetNumChildren(NumChildren) == FPropertyAccess::Success)
56     Цикл — for (uint32 ChildIdx = 0; ChildIdx < NumChildren; ++ChildIdx)
58       Объявляет — TSharedPtr<IPropertyHandle> ChildHandle = CanvasInnerHandle->GetChildHandle(ChildIdx);
59       Если (!ensure(ChildHandle->GetProperty()))
61         Переходит к следующей итерации — continue;
64       Если (!CanvasExcludePropertyNames.Contains(ChildHandle->GetProperty()->NamePrivate))
66         Вызывает EffectsCategory.AddProperty(ChildHandle)
```

<a id="sym-834305"></a>

## FAvaMask2DModifierDetails::CustomizeDetails::__anon5f1e26690102

Plugins/VirtualProduction/Avalanche/Source/AvalancheMaskEditor/Private/Details/AvaMask2DModifierDetails.cpp, строка 19 · function

```
FAvaMask2DModifierDetails::CustomizeDetails::__anon5f1e26690102(const TSharedPtr<IPropertyHandle>& InPropertyHandle)
```

Лямбда AST · строки 19–29

```
18 Захват лямбды — [&GetInnerRootHandle]
20 Объявляет — uint32 NumChildren;
21 Вызывает InPropertyHandle->GetNumChildren(NumChildren)
22 Если (NumChildren == 1)
24   Возвращает GetInnerRootHandle(InPropertyHandle->GetChildHandle(0))
28 Возвращает InPropertyHandle
```

<a id="sym-834306"></a>

## FAvaMask2DModifierDetails::MakeInstance

Plugins/VirtualProduction/Avalanche/Source/AvalancheMaskEditor/Private/Details/AvaMask2DModifierDetails.h, строка 12 · function

```
TSharedRef<IDetailCustomization> FAvaMask2DModifierDetails::MakeInstance()
```

AST · строки 12–15

```
14 Возвращает MakeShared<FAvaMask2DModifierDetails>()
```

<a id="sym-834307"></a>

## FAvaMask2DModifierDetails::CustomizeDetails

Plugins/VirtualProduction/Avalanche/Source/AvalancheMaskEditor/Private/Details/AvaMask2DModifierDetails.h, строка 17 · prototype

```
void FAvaMask2DModifierDetails::CustomizeDetails(IDetailLayoutBuilder & InDetailBuilder)
```

[Разбор связанной реализации](symbols-0835.md#sym-834304)

<a id="sym-834308"></a>

## UE::Ava::FMaterialCacheHelper::FMaterialKey::operator ==

Plugins/VirtualProduction/Avalanche/Source/AvalancheMaterial/Internal/MaterialCache/AvaMaterialCacheHelper.h, строка 33 · function

```
bool UE::Ava::FMaterialCacheHelper::FMaterialKey::operator ==(const FMaterialKey & InOther) const
```

AST · строки 33–36

```
35 Возвращает Material == InOther.Material && ShaderProfile == InOther.ShaderProfile
```

<a id="sym-834309"></a>

## UE::Ava::FMaterialCacheHelper::GetTypeHash

Plugins/VirtualProduction/Avalanche/Source/AvalancheMaterial/Internal/MaterialCache/AvaMaterialCacheHelper.h, строка 37 · function

```
uint32 UE::Ava::FMaterialCacheHelper::GetTypeHash(const FMaterialKey & InKey)
```

AST · строки 37–40

```
39 Возвращает HashCombineFast(GetTypeHash(InKey.Material), GetTypeHash(InKey.ShaderProfile))
```

<a id="sym-834310"></a>

## UE::Ava::FMaterialCacheHelper::Get

Plugins/VirtualProduction/Avalanche/Source/AvalancheMaterial/Internal/MaterialCache/AvaMaterialCacheHelper.h, строка 62 · prototype

```
UE_API FMaterialCacheHelper & UE::Ava::FMaterialCacheHelper::Get()
```

[Разбор связанной реализации](symbols-0835.md#sym-834415)

<a id="sym-834311"></a>

## UE::Ava::FMaterialCacheHelper::RequestCacheMaterials

Plugins/VirtualProduction/Avalanche/Source/AvalancheMaterial/Internal/MaterialCache/AvaMaterialCacheHelper.h, строка 70 · prototype

```
UE_API bool UE::Ava::FMaterialCacheHelper::RequestCacheMaterials(const UObject * InObject,FName InShaderProfile=NAME_None)
```

[Разбор связанной реализации](symbols-0835.md#sym-834416)

Комментарий исходника

```
Caches the materials in the given object.
@param InObject the object to gather materials for via the material bridge api
@param InShaderProfile the shader profile to use for caching shaders. If none, it will cache via UMaterial::CacheShaders
@return true if materials were gathered for the object, false otherwise. (e.g. if object's materials were already gathered, or no material bridge found)
```

<a id="sym-834312"></a>

## UE::Ava::FMaterialCacheHelper::Tick

Plugins/VirtualProduction/Avalanche/Source/AvalancheMaterial/Internal/MaterialCache/AvaMaterialCacheHelper.h, строка 73 · prototype

```
UE_API void UE::Ava::FMaterialCacheHelper::Tick()
```

[Разбор связанной реализации](symbols-0835.md#sym-834417)

Комментарий исходника

```
Processes materials pending completion with a limited time budget
```

<a id="sym-834313"></a>

## UE::Ava::FMaterialCacheHelper::IsCaching

Plugins/VirtualProduction/Avalanche/Source/AvalancheMaterial/Internal/MaterialCache/AvaMaterialCacheHelper.h, строка 76 · prototype

```
UE_API bool UE::Ava::FMaterialCacheHelper::IsCaching() const
```

[Разбор связанной реализации](symbols-0835.md#sym-834418)

Комментарий исходника

```
Returns true if there are still any materials being cached
```

<a id="sym-834314"></a>

## UE::Ava::FMaterialCacheHelper::IsCaching

Plugins/VirtualProduction/Avalanche/Source/AvalancheMaterial/Internal/MaterialCache/AvaMaterialCacheHelper.h, строка 79 · prototype

```
UE_API bool UE::Ava::FMaterialCacheHelper::IsCaching(const UObject * InObject) const
```

[Разбор связанной реализации](symbols-0835.md#sym-834419)

Комментарий исходника

```
Returns true if there are materials from the given object that are still being cached
```

<a id="sym-834315"></a>

## UE::Ava::FMaterialCacheHelper::DumpMaterials

Plugins/VirtualProduction/Avalanche/Source/AvalancheMaterial/Internal/MaterialCache/AvaMaterialCacheHelper.h, строка 82 · prototype

```
UE_API void UE::Ava::FMaterialCacheHelper::DumpMaterials()
```

[Разбор связанной реализации](symbols-0835.md#sym-834420)

Комментарий исходника

```
Dumps all the materials that are still being processed (i.e. still incomplete) to the output log
```

<a id="sym-834316"></a>

## UE::Ava::FMaterialCacheHelper::AddReferencedObjects

Plugins/VirtualProduction/Avalanche/Source/AvalancheMaterial/Internal/MaterialCache/AvaMaterialCacheHelper.h, строка 85 · prototype

```
void UE::Ava::FMaterialCacheHelper::AddReferencedObjects(FReferenceCollector & InCollector)
```

[Разбор связанной реализации](symbols-0835.md#sym-834422)

Комментарий исходника

```
~ Begin FGCObject
```

<a id="sym-834317"></a>

## UE::Ava::FMaterialCacheHelper::GetReferencerName

Plugins/VirtualProduction/Avalanche/Source/AvalancheMaterial/Internal/MaterialCache/AvaMaterialCacheHelper.h, строка 86 · prototype

```
FString UE::Ava::FMaterialCacheHelper::GetReferencerName() const
```

[Разбор связанной реализации](symbols-0835.md#sym-834423)

<a id="sym-834318"></a>

## UE::Ava::FMaterialCacheHelper::IsCachingMaterial

Plugins/VirtualProduction/Avalanche/Source/AvalancheMaterial/Internal/MaterialCache/AvaMaterialCacheHelper.h, строка 91 · prototype

```
bool UE::Ava::FMaterialCacheHelper::IsCachingMaterial(const FMaterialKey & InMaterialKey) const
```

[Разбор связанной реализации](symbols-0835.md#sym-834424)

Комментарий исходника

```
Returns true if the material is still being cached
```

<a id="sym-834319"></a>

## UE::Ava::FMaterialCacheHelper::Reset

Plugins/VirtualProduction/Avalanche/Source/AvalancheMaterial/Internal/MaterialCache/AvaMaterialCacheHelper.h, строка 94 · prototype

```
void UE::Ava::FMaterialCacheHelper::Reset()
```

[Разбор связанной реализации](symbols-0835.md#sym-834425)

Комментарий исходника

```
Resets the object and material map
```

<a id="sym-834320"></a>

## UE::Ava::FMaterialCacheHelper::RegisterTick

Plugins/VirtualProduction/Avalanche/Source/AvalancheMaterial/Internal/MaterialCache/AvaMaterialCacheHelper.h, строка 97 · prototype

```
void UE::Ava::FMaterialCacheHelper::RegisterTick()
```

[Разбор связанной реализации](symbols-0835.md#sym-834426)

Комментарий исходника

```
Registers the tick function to get called every frame
```

<a id="sym-834321"></a>

## UE::Ava::FMaterialCacheHelper::UnregisterTick

Plugins/VirtualProduction/Avalanche/Source/AvalancheMaterial/Internal/MaterialCache/AvaMaterialCacheHelper.h, строка 100 · prototype

```
void UE::Ava::FMaterialCacheHelper::UnregisterTick()
```

[Разбор связанной реализации](symbols-0835.md#sym-834428)

Комментарий исходника

```
Unregisters the tick function from being called every frame
```

<a id="sym-834322"></a>

## UE::Ava::FMaterialCacheHelper::ProcessPendingObjects

Plugins/VirtualProduction/Avalanche/Source/AvalancheMaterial/Internal/MaterialCache/AvaMaterialCacheHelper.h, строка 103 · prototype

```
void UE::Ava::FMaterialCacheHelper::ProcessPendingObjects()
```

[Разбор связанной реализации](symbols-0835.md#sym-834429)

Комментарий исходника

```
Processes subobjects that did not have its materials gathered
```

<a id="sym-834323"></a>

## UE::Ava::FMaterialCacheHelper::ProcessMaterialsPendingCache

Plugins/VirtualProduction/Avalanche/Source/AvalancheMaterial/Internal/MaterialCache/AvaMaterialCacheHelper.h, строка 106 · prototype

```
void UE::Ava::FMaterialCacheHelper::ProcessMaterialsPendingCache()
```

[Разбор связанной реализации](symbols-0835.md#sym-834430)

Комментарий исходника

```
Caches as many queued materials as the time budget allows
```

<a id="sym-834324"></a>

## UE::Ava::FMaterialCacheHelper::ProcessMaterialsCaching

Plugins/VirtualProduction/Avalanche/Source/AvalancheMaterial/Internal/MaterialCache/AvaMaterialCacheHelper.h, строка 109 · prototype

```
void UE::Ava::FMaterialCacheHelper::ProcessMaterialsCaching()
```

[Разбор связанной реализации](symbols-0835.md#sym-834431)

Комментарий исходника

```
Checks the status on materials that are being cached, and removes from the map once they're complete
```

<a id="sym-834325"></a>

## UE::Ava::FMaterialCacheHelper::RemoveCompletedMaterials

Plugins/VirtualProduction/Avalanche/Source/AvalancheMaterial/Internal/MaterialCache/AvaMaterialCacheHelper.h, строка 112 · prototype

```
void UE::Ava::FMaterialCacheHelper::RemoveCompletedMaterials()
```

[Разбор связанной реализации](symbols-0835.md#sym-834432)

Комментарий исходника

```
Removes the complete materials from the objects' IncompleteMaterials set
```

<a id="sym-834326"></a>

## UE::Ava::FMaterialCacheHelper::ProcessShadersCompiling

Plugins/VirtualProduction/Avalanche/Source/AvalancheMaterial/Internal/MaterialCache/AvaMaterialCacheHelper.h, строка 115 · prototype

```
void UE::Ava::FMaterialCacheHelper::ProcessShadersCompiling()
```

[Разбор связанной реализации](symbols-0835.md#sym-834433)

Комментарий исходника

```
Process async results if shader is compiling
```

<a id="sym-834327"></a>

## UE::Ava::FMaterialCacheHelper::GatherMaterialData

Plugins/VirtualProduction/Avalanche/Source/AvalancheMaterial/Internal/MaterialCache/AvaMaterialCacheHelper.h, строка 121 · prototype

```
bool UE::Ava::FMaterialCacheHelper::GatherMaterialData(const UObject * InObject,FObjectData & InObjectData,FName InShaderProfile)
```

[Разбор связанной реализации](symbols-0835.md#sym-834434)

Комментарий исходника

```
Gathers the material data for an object
returns true if a material bridge was found for the object and visited its materials
```

<a id="sym-834328"></a>

## DECLARE_LOG_CATEGORY_EXTERN

Plugins/VirtualProduction/Avalanche/Source/AvalancheMaterial/Internal/MaterialCache/AvaMaterialCacheLog.h, строка 7 · prototype

```
DECLARE_LOG_CATEGORY_EXTERN(LogAvaMaterialCache,Log,All)
```

[Одноимённые определения макроса](macros.md#macro-328)

<a id="sym-834329"></a>

## FAvaShaderCombination::FAvaShaderCombination

Plugins/VirtualProduction/Avalanche/Source/AvalancheMaterial/Internal/MaterialCache/AvaMaterialCacheSettings.h, строка 50 · prototype

```
FAvaShaderCombination::FAvaShaderCombination()
```

Явное объявление · строки 50–50

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-834330"></a>

## FAvaShaderCombination::FAvaShaderCombination

Plugins/VirtualProduction/Avalanche/Source/AvalancheMaterial/Internal/MaterialCache/AvaMaterialCacheSettings.h, строка 52 · function

```
FAvaShaderCombination::FAvaShaderCombination(FName InVertexFactorType,TConstArrayView<FName> InPipelineTypes,TConstArrayView<FName> InShaderTypes)
```

AST · строки 52–57

```
53 Инициализирует — : VertexFactoryType(InVertexFactorType) , PipelineTypes(InPipelineTypes) , ShaderTypes(InShaderTypes)
56 Пустое тело функции.
```

<a id="sym-834331"></a>

## UAvaMaterialCacheSettings::UAvaMaterialCacheSettings

Plugins/VirtualProduction/Avalanche/Source/AvalancheMaterial/Internal/MaterialCache/AvaMaterialCacheSettings.h, строка 94 · prototype

```
UAvaMaterialCacheSettings::UAvaMaterialCacheSettings()
```

[Разбор связанной реализации](symbols-0835.md#sym-834439)

<a id="sym-834332"></a>

## UAvaMaterialCacheSettings::GetRealtimeProfile

Plugins/VirtualProduction/Avalanche/Source/AvalancheMaterial/Internal/MaterialCache/AvaMaterialCacheSettings.h, строка 96 · function

```
FName UAvaMaterialCacheSettings::GetRealtimeProfile() const
```

AST · строки 96–99

```
98 Возвращает RealtimeProfile
```

<a id="sym-834333"></a>

## UAvaMaterialCacheSettings::GetOfflineProfile

Plugins/VirtualProduction/Avalanche/Source/AvalancheMaterial/Internal/MaterialCache/AvaMaterialCacheSettings.h, строка 101 · function

```
FName UAvaMaterialCacheSettings::GetOfflineProfile() const
```

AST · строки 101–104

```
103 Возвращает OfflineProfile
```

<a id="sym-834334"></a>

## UAvaMaterialCacheSettings::FindResolvedShaderProfile

Plugins/VirtualProduction/Avalanche/Source/AvalancheMaterial/Internal/MaterialCache/AvaMaterialCacheSettings.h, строка 107 · prototype

```
const UE::Ava::FResolvedShaderProfile * UAvaMaterialCacheSettings::FindResolvedShaderProfile(FName InProfileName) const
```

[Разбор связанной реализации](symbols-0835.md#sym-834440)

Комментарий исходника

```
Finds the resolved shader profile for a given profile name
```

<a id="sym-834335"></a>

## UAvaMaterialCacheSettings::PostInitProperties

Plugins/VirtualProduction/Avalanche/Source/AvalancheMaterial/Internal/MaterialCache/AvaMaterialCacheSettings.h, строка 111 · prototype

```
void UAvaMaterialCacheSettings::PostInitProperties()
```

[Разбор связанной реализации](symbols-0835.md#sym-834441)

Комментарий исходника

```
~ Begin UObject
```

<a id="sym-834336"></a>

## UAvaMaterialCacheSettings::PostReloadConfig

Plugins/VirtualProduction/Avalanche/Source/AvalancheMaterial/Internal/MaterialCache/AvaMaterialCacheSettings.h, строка 112 · prototype

```
void UAvaMaterialCacheSettings::PostReloadConfig(FProperty * InPropertyThatWasLoaded)
```

[Разбор связанной реализации](symbols-0835.md#sym-834442)

<a id="sym-834337"></a>

## UAvaMaterialCacheSettings::PostEditChangeProperty

Plugins/VirtualProduction/Avalanche/Source/AvalancheMaterial/Internal/MaterialCache/AvaMaterialCacheSettings.h, строка 114 · prototype

```
void UAvaMaterialCacheSettings::PostEditChangeProperty(FPropertyChangedEvent & InPropertyChangedEvent)
```

[Разбор связанной реализации](symbols-0835.md#sym-834443)

<a id="sym-834338"></a>

## UAvaMaterialCacheSettings::RegisterDefaultShaderProfile

Plugins/VirtualProduction/Avalanche/Source/AvalancheMaterial/Internal/MaterialCache/AvaMaterialCacheSettings.h, строка 120 · prototype

```
void UAvaMaterialCacheSettings::RegisterDefaultShaderProfile()
```

[Разбор связанной реализации](symbols-0835.md#sym-834444)

Комментарий исходника

```
Add the built-in shader profiles
```

<a id="sym-834339"></a>

## UAvaMaterialCacheSettings::ResolveShaderProfiles

Plugins/VirtualProduction/Avalanche/Source/AvalancheMaterial/Internal/MaterialCache/AvaMaterialCacheSettings.h, строка 123 · prototype

```
void UAvaMaterialCacheSettings::ResolveShaderProfiles()
```

[Разбор связанной реализации](symbols-0835.md#sym-834445)

Комментарий исходника

```
Resolves all the registered shader profiles to its type pointers
```

<a id="sym-834340"></a>

## UAvaMaterialCacheSettings::ResolveShaderProfile

Plugins/VirtualProduction/Avalanche/Source/AvalancheMaterial/Internal/MaterialCache/AvaMaterialCacheSettings.h, строка 126 · prototype

```
void UAvaMaterialCacheSettings::ResolveShaderProfile(const FAvaShaderProfile & InShaderProfile,TMap<FName,FHashedName> & InOutHashedNames)
```

[Разбор связанной реализации](symbols-0835.md#sym-834446)

Комментарий исходника

```
Resolves a single shader profile to its type pointers
```

<a id="sym-834341"></a>

## DEFINE_LOG_CATEGORY

Plugins/VirtualProduction/Avalanche/Source/AvalancheMaterial/Private/AvaMaterialModule.cpp, строка 14 · prototype

```
DEFINE_LOG_CATEGORY(LogAvaMaterialBridge)
```

[Одноимённые определения макроса](macros.md#macro-422)

<a id="sym-834342"></a>

## IMPLEMENT_MODULE

Plugins/VirtualProduction/Avalanche/Source/AvalancheMaterial/Private/AvaMaterialModule.cpp, строка 16 · function

```
IMPLEMENT_MODULE(FAvaMaterialModule,AvalancheMaterial)
```

Границы Ctags · строки 16–30

```
21 Объявляет — constexpr uint32 DefaultPriority = 0;
24 Объявляет — UE::Ava::FMaterialBridgeRegistry& MaterialBridgeRegistry = UE::Ava::FMaterialBridgeRegistry::GetMutable();
25 Вызывает MaterialBridgeRegistry.Register<UE::Ava::FLevelMaterialBridge>(DefaultPriority)
26 Вызывает MaterialBridgeRegistry.Register<UE::Ava::FActorMaterialBridge>(DefaultPriority)
27 Вызывает MaterialBridgeRegistry.Register<UE::Ava::FPrimitiveComponentMaterialBridge>(DefaultPriority)
28 Вызывает MaterialBridgeRegistry.Register<UE::Ava::FDecalComponentMaterialBridge>(DefaultPriority)
29 Вызывает MaterialBridgeRegistry.Register<UE::Ava::FStaticMeshMaterialBridge>(DefaultPriority)
```

<a id="sym-834343"></a>

## FAvaMaterialModule::StartupModule

Plugins/VirtualProduction/Avalanche/Source/AvalancheMaterial/Private/AvaMaterialModule.h, строка 11 · prototype

```
void FAvaMaterialModule::StartupModule()
```

Комментарий исходника

```
~ Begin IModuleInterface
```

<a id="sym-834344"></a>

## UE::Ava::FMaterialBridge::Initialize

Plugins/VirtualProduction/Avalanche/Source/AvalancheMaterial/Private/MaterialBridge/AvaMaterialBridge.cpp, строка 13 · function

```
void UE::Ava::FMaterialBridge::Initialize(uint32 InPriority)
```

AST · строки 13–18

```
15 Записывает в BridgedType значение OnGetBridgedType()
16 Записывает в ContainerStateType значение OnGetContainerStateType()
17 Записывает в Priority значение InPriority
```

<a id="sym-834345"></a>

## UE::Ava::FMaterialBridge::GetBridgedType

Plugins/VirtualProduction/Avalanche/Source/AvalancheMaterial/Private/MaterialBridge/AvaMaterialBridge.cpp, строка 20 · function

```
const UStruct * UE::Ava::FMaterialBridge::GetBridgedType() const
```

AST · строки 20–23

```
22 Возвращает BridgedType
```

<a id="sym-834346"></a>

## UE::Ava::FMaterialBridge::GetPriority

Plugins/VirtualProduction/Avalanche/Source/AvalancheMaterial/Private/MaterialBridge/AvaMaterialBridge.cpp, строка 25 · function

```
uint32 UE::Ava::FMaterialBridge::GetPriority() const
```

AST · строки 25–28

```
27 Возвращает Priority
```

<a id="sym-834347"></a>

## UE::Ava::FMaterialBridge::IsMaterialContainerSupported

Plugins/VirtualProduction/Avalanche/Source/AvalancheMaterial/Private/MaterialBridge/AvaMaterialBridge.cpp, строка 30 · function

```
bool UE::Ava::FMaterialBridge::IsMaterialContainerSupported(FConstDataView InMaterialContainer) const
```

AST · строки 30–37

```
32 Если (InMaterialContainer.IsValidFor(BridgedType))
34   Возвращает OnIsMaterialContainerSupported(InMaterialContainer)
36 Возвращает false
```

<a id="sym-834348"></a>

## UE::Ava::FMaterialBridge::AccessSlots

Plugins/VirtualProduction/Avalanche/Source/AvalancheMaterial/Private/MaterialBridge/AvaMaterialBridge.cpp, строка 39 · function

```
EControlFlow UE::Ava::FMaterialBridge::AccessSlots(const FReadSlotContext & InContext,TFunctionRef<EControlFlow (const FReadSlotContext &,const FReadSlot &)> InFunc,const FReadSlotOptions & InOptions) const
```

AST · строки 39–46

```
41 Если (InContext.MaterialContainer.IsValidFor(BridgedType))
43   Возвращает OnAccessSlots(InContext, InFunc, InOptions)
45 Возвращает EControlFlow::Continue
```

<a id="sym-834349"></a>

## UE::Ava::FMaterialBridge::AccessSlots

Plugins/VirtualProduction/Avalanche/Source/AvalancheMaterial/Private/MaterialBridge/AvaMaterialBridge.cpp, строка 48 · function

```
EControlFlow UE::Ava::FMaterialBridge::AccessSlots(const FWriteSlotContext & InContext,TFunctionRef<EControlFlow (const FWriteSlotContext &,FWriteSlot &)> InFunc,const FWriteSlotOptions & InOptions) const
```

AST · строки 48–55

```
50 Если (InContext.MaterialContainer.IsValidFor(BridgedType))
52   Возвращает OnAccessSlots(InContext, InFunc, InOptions)
54 Возвращает EControlFlow::Continue
```

<a id="sym-834350"></a>

## UE::Ava::FMaterialBridge::CanCreateContainerState

Plugins/VirtualProduction/Avalanche/Source/AvalancheMaterial/Private/MaterialBridge/AvaMaterialBridge.cpp, строка 57 · function

```
bool UE::Ava::FMaterialBridge::CanCreateContainerState() const
```

AST · строки 57–60

```
59 Возвращает !!ContainerStateType
```

<a id="sym-834351"></a>

## UE::Ava::FMaterialBridge::CreateContainerState

Plugins/VirtualProduction/Avalanche/Source/AvalancheMaterial/Private/MaterialBridge/AvaMaterialBridge.cpp, строка 62 · function

```
TInstancedStruct<FAvaMaterialContainerState> UE::Ava::FMaterialBridge::CreateContainerState() const
```

AST · строки 62–69

```
64 Если (CanCreateContainerState())
66   Возвращает TInstancedStruct<FAvaMaterialContainerState>(ContainerStateType)
68 Возвращает TInstancedStruct<FAvaMaterialContainerState>()
```

<a id="sym-834352"></a>

## UE::Ava::FMaterialBridge::ApplyState

Plugins/VirtualProduction/Avalanche/Source/AvalancheMaterial/Private/MaterialBridge/AvaMaterialBridge.cpp, строка 71 · function

```
bool UE::Ava::FMaterialBridge::ApplyState(const FApplyStateContext & InContext,TConstStructView<FAvaMaterialContainerState> InContainerState,const FApplyStateOptions & InOptions) const
```

AST · строки 71–79

```
73 Если (InContainerState.IsValid() && InContainerState.GetScriptStruct() == ContainerStateType)
75   Вызывает OnApplyState(InContext, InContainerState, InOptions)
76   Возвращает true
78 Возвращает false
```

<a id="sym-834353"></a>

## UE::Ava::FMaterialBridge::StoreState

Plugins/VirtualProduction/Avalanche/Source/AvalancheMaterial/Private/MaterialBridge/AvaMaterialBridge.cpp, строка 81 · function

```
bool UE::Ava::FMaterialBridge::StoreState(const FStoreStateContext & InContext,TNotNull<TInstancedStruct<FAvaMaterialContainerState> * > InOutContainerState,const FStoreStateOptions & InOptions) const
```

AST · строки 81–98

```
83 Если (!InOutContainerState->IsValid() || InOutContainerState->GetScriptStruct() != ContainerStateType)
85   Объявляет — TInstancedStruct<FAvaMaterialContainerState> NewContainerState = CreateContainerState();
86   Если (!NewContainerState.IsValid())
88     Вызывает UE_LOGF(LogAvaMaterialBridge, Verbose, "Material Container State (Type: '%ls') for Material Bridge (Bridged Type: '%ls') could not be created." , *GetNameSafe(ContainerStateType) , *GetNameSafe(BridgedType))
91     Возвращает false
94   Записывает в *InOutContainerState значение MoveTemp(NewContainerState)
97 Возвращает StoreState(InContext, *InOutContainerState, InOptions)
```

<a id="sym-834354"></a>

## UE::Ava::FMaterialBridge::StoreState

Plugins/VirtualProduction/Avalanche/Source/AvalancheMaterial/Private/MaterialBridge/AvaMaterialBridge.cpp, строка 100 · function

```
bool UE::Ava::FMaterialBridge::StoreState(const FStoreStateContext & InContext,TStructView<FAvaMaterialContainerState> InContainerState,const FStoreStateOptions & InOptions) const
```

AST · строки 100–108

```
102 Если (InContainerState.IsValid() && InContainerState.GetScriptStruct() == ContainerStateType)
104   Вызывает OnStoreState(InContext, InContainerState, InOptions)
105   Возвращает true
107 Возвращает false
```

<a id="sym-834355"></a>

## UE::Ava::FMaterialBridgeRegistry::Get

Plugins/VirtualProduction/Avalanche/Source/AvalancheMaterial/Private/MaterialBridge/AvaMaterialBridgeRegistry.cpp, строка 9 · function

```
const FMaterialBridgeRegistry & UE::Ava::FMaterialBridgeRegistry::Get()
```

Возвращает результат GetMutable без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

Границы Ctags · строки 9–12

```
11 Возвращает GetMutable()
```

<a id="sym-834356"></a>

## UE::Ava::FMaterialBridgeRegistry::GetMutable

Plugins/VirtualProduction/Avalanche/Source/AvalancheMaterial/Private/MaterialBridge/AvaMaterialBridgeRegistry.cpp, строка 14 · function

```
FMaterialBridgeRegistry & UE::Ava::FMaterialBridgeRegistry::GetMutable()
```

Границы Ctags · строки 14–18

```
16 Объявляет — static FMaterialBridgeRegistry MaterialBridgeRegistry;
17 Возвращает MaterialBridgeRegistry
```

<a id="sym-834357"></a>

## UE::Ava::FMaterialBridgeRegistry::GetMaterialBridge

Plugins/VirtualProduction/Avalanche/Source/AvalancheMaterial/Private/MaterialBridge/AvaMaterialBridgeRegistry.cpp, строка 20 · function

```
const FMaterialBridge * UE::Ava::FMaterialBridgeRegistry::GetMaterialBridge(FConstDataView InMaterialContainer) const
```

AST · строки 20–42

```
22 Если (!InMaterialContainer.IsValid())
24   Возвращает nullptr
26 Перебор — for (const UStruct* Struct : InMaterialContainer.GetStruct()->GetSuperStructIterator())
28   Объявляет — const TArray<TUniquePtr<FMaterialBridge>>* MaterialBridges = RegisteredMaterialBridges.Find(Struct);
29   Если (!MaterialBridges)
31     Переходит к следующей итерации — continue;
33   Перебор — for (const TUniquePtr<FMaterialBridge>& MaterialBridge : *MaterialBridges)
35     Если (MaterialBridge.IsValid() && MaterialBridge->IsMaterialContainerSupported(InMaterialContainer))
37       Возвращает MaterialBridge.Get()
41 Возвращает nullptr
```

<a id="sym-834358"></a>

## UE::Ava::FMaterialBridgeRegistry::RegisterInternal

Plugins/VirtualProduction/Avalanche/Source/AvalancheMaterial/Private/MaterialBridge/AvaMaterialBridgeRegistry.cpp, строка 44 · function

```
void UE::Ava::FMaterialBridgeRegistry::RegisterInternal(TUniquePtr<UE::Ava::FMaterialBridge> && InMaterialBridge,uint32 InPriority)
```

AST · строки 44–68

```
46 Если (!ensureMsgf(UObjectInitialized(), TEXT("Cannot register Material Bridges. UObject system not initialized!")))
48   Завершает вызов без значения
51 Вызывает InMaterialBridge->Initialize(InPriority)
53 Объявляет — const UStruct* const BridgedType = InMaterialBridge->GetBridgedType();
54 Если (!ensureMsgf(BridgedType, TEXT("Cannot register Material Bridge with a null bridged type!")))
56   Завершает вызов без значения
59 Объявляет — TArray<TUniquePtr<FMaterialBridge>>& MaterialBridges = RegisteredMaterialBridges.FindOrAdd(BridgedType);
60 Вызывает MaterialBridges.Add(MoveTemp(InMaterialBridge))
63 Вызывает MaterialBridges.StableSort( [](const TUniquePtr<FMaterialBridge>& A, const TUniquePtr<FMaterialBridge>& B) { return A->GetPriority() > B->GetPriority(); })
```

<a id="sym-834359"></a>

## UE::Ava::FMaterialBridgeRegistry::RegisterInternal::__anoncee1b4190102

Plugins/VirtualProduction/Avalanche/Source/AvalancheMaterial/Private/MaterialBridge/AvaMaterialBridgeRegistry.cpp, строка 65 · function

```
UE::Ava::FMaterialBridgeRegistry::RegisterInternal::__anoncee1b4190102(const TUniquePtr<FMaterialBridge>& A, const TUniquePtr<FMaterialBridge>& B)
```

Лямбда AST · строки 65–67

```
64 Захват лямбды — []
66 Возвращает A->GetPriority() > B->GetPriority()
```

<a id="sym-834360"></a>

## UE::Ava::Private::ForEachBridgedComponent

Plugins/VirtualProduction/Avalanche/Source/AvalancheMaterial/Private/MaterialBridge/Common/AvaActorMaterialBridge.cpp, строка 15 · function

```
EControlFlow UE::Ava::Private::ForEachBridgedComponent(const AActor & InActor,TNotNull<const FMaterialBridgeRegistry * > InRegistry,TFunctionRef<EControlFlow (TNotNull<UActorComponent * >,TNotNull<const FMaterialBridge * >)> InFunc)
```

AST · строки 15–35

```
17 Объявляет — EControlFlow ControlFlow = EControlFlow::Continue;
19 Объявляет — constexpr bool bIncludeFromChildActors = true;
21 Вызывает InActor.ForEachComponent(bIncludeFromChildActors, [&ControlFlow, &InFunc, &InRegistry](UActorComponent* InComponent) { if (!InComponent || ControlFlow != EControlFlow::Continue) { return; } if (const FMaterialBridge* MaterialBridge = InRegistry->GetMaterialBridge(FConstDataView(InComponent))) { ControlFlow = InFunc(InComponent, MaterialBridge); } })
34 Возвращает ControlFlow
```

<a id="sym-834361"></a>

## UE::Ava::Private::ForEachBridgedComponent::__anon89f595d10102

Plugins/VirtualProduction/Avalanche/Source/AvalancheMaterial/Private/MaterialBridge/Common/AvaActorMaterialBridge.cpp, строка 23 · function

```
UE::Ava::Private::ForEachBridgedComponent::__anon89f595d10102(UActorComponent* InComponent)
```

Лямбда AST · строки 23–32

```
22 Захват лямбды — [&ControlFlow, &InFunc, &InRegistry]
24 Если (!InComponent || ControlFlow != EControlFlow::Continue)
26   Завершает вызов без значения
28 Если (const FMaterialBridge* MaterialBridge = InRegistry->GetMaterialBridge(FConstDataView(InComponent)))
30   Записывает в ControlFlow значение InFunc(InComponent, MaterialBridge)
```

<a id="sym-834362"></a>

## FAvaActorMaterialContainerStateComponent::SetComponent

Plugins/VirtualProduction/Avalanche/Source/AvalancheMaterial/Private/MaterialBridge/Common/AvaActorMaterialBridge.cpp, строка 39 · function

```
void FAvaActorMaterialContainerStateComponent::SetComponent(UActorComponent * InComponent)
```

AST · строки 39–51

```
41 Если (InComponent)
43   Записывает в ComponentWeak значение InComponent
44   Записывает в Path значение InComponent->GetPathName(InComponent->GetOwner())
46 Иначе
48   Вызывает ComponentWeak.Reset()
49   Вызывает Path.Reset()
```

<a id="sym-834363"></a>

## FAvaActorMaterialContainerStateComponent::ResolveComponent

Plugins/VirtualProduction/Avalanche/Source/AvalancheMaterial/Private/MaterialBridge/Common/AvaActorMaterialBridge.cpp, строка 53 · function

```
UActorComponent * FAvaActorMaterialContainerStateComponent::ResolveComponent(const AActor * InActor) const
```

AST · строки 53–72

```
55 Объявляет — UActorComponent* Component = ComponentWeak.Get();
56 Если (Component || !InActor)
58   Возвращает Component
61 Если (Path.IsEmpty())
63   Записывает в Component значение InActor->GetRootComponent()
65 Иначе
67   Записывает в Component значение FindObject<UActorComponent>(const_cast<AActor*>(InActor), *Path)
70 Записывает в ComponentWeak значение Component
71 Возвращает Component
```

<a id="sym-834364"></a>

## UE::Ava::FActorMaterialBridge::OnGetBridgedType

Plugins/VirtualProduction/Avalanche/Source/AvalancheMaterial/Private/MaterialBridge/Common/AvaActorMaterialBridge.cpp, строка 77 · function

```
const UStruct * UE::Ava::FActorMaterialBridge::OnGetBridgedType() const
```

Возвращает результат AActor::StaticClass без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 77–80

```
79 Возвращает AActor::StaticClass()
```

<a id="sym-834365"></a>

## UE::Ava::FActorMaterialBridge::OnAccessSlots

Plugins/VirtualProduction/Avalanche/Source/AvalancheMaterial/Private/MaterialBridge/Common/AvaActorMaterialBridge.cpp, строка 82 · function

```
EControlFlow UE::Ava::FActorMaterialBridge::OnAccessSlots(const FReadSlotContext & InContext,TFunctionRef<EControlFlow (const FReadSlotContext &,const FReadSlot &)> InFunc,const FReadSlotOptions & InOptions) const
```

AST · строки 82–92

```
84 Объявляет — const AActor& Actor = InContext.MaterialContainer.Get<const AActor>();
86 Возвращает Private::ForEachBridgedComponent(Actor, InOptions.MaterialBridgeRegistry, [&InContext, &InFunc, &InOptions](TNotNull<UActorComponent*> InComponent, TNotNull<const FMaterialBridge*> InMaterialBridge)->EControlFlow { return InMaterialBridge->AccessSlots(FReadSlotContext(InComponent, &InContext), InFunc, InOptions); })
```

<a id="sym-834366"></a>

## UE::Ava::FActorMaterialBridge::OnAccessSlots::__anon89f595d10202

Plugins/VirtualProduction/Avalanche/Source/AvalancheMaterial/Private/MaterialBridge/Common/AvaActorMaterialBridge.cpp, строка 88 · function

```
EControlFlow UE::Ava::FActorMaterialBridge::OnAccessSlots::__anon89f595d10202(TNotNull<UActorComponent*> InComponent, TNotNull<const FMaterialBridge*> InMaterialBridge)
```

Лямбда AST · строки 88–90

```
87 Захват лямбды — [&InContext, &InFunc, &InOptions]
89 Возвращает InMaterialBridge->AccessSlots(FReadSlotContext(InComponent, &InContext), InFunc, InOptions)
```

<a id="sym-834367"></a>

## UE::Ava::FActorMaterialBridge::OnAccessSlots

Plugins/VirtualProduction/Avalanche/Source/AvalancheMaterial/Private/MaterialBridge/Common/AvaActorMaterialBridge.cpp, строка 94 · function

```
EControlFlow UE::Ava::FActorMaterialBridge::OnAccessSlots(const FWriteSlotContext & InContext,TFunctionRef<EControlFlow (const FWriteSlotContext &,FWriteSlot &)> InFunc,const FWriteSlotOptions & InOptions) const
```

AST · строки 94–103

```
96 Объявляет — const AActor& Actor = InContext.MaterialContainer.Get<const AActor>();
98 Возвращает Private::ForEachBridgedComponent(Actor, InOptions.MaterialBridgeRegistry, [&InContext, &InFunc, &InOptions](TNotNull<UActorComponent*> InComponent, TNotNull<const FMaterialBridge*> InMaterialBridge)->EControlFlow { return InMaterialBridge->AccessSlots(FWriteSlotContext(InComponent, &InContext), InFunc, InOptions); })
```

<a id="sym-834368"></a>

## UE::Ava::FActorMaterialBridge::OnAccessSlots::__anon89f595d10302

Plugins/VirtualProduction/Avalanche/Source/AvalancheMaterial/Private/MaterialBridge/Common/AvaActorMaterialBridge.cpp, строка 100 · function

```
EControlFlow UE::Ava::FActorMaterialBridge::OnAccessSlots::__anon89f595d10302(TNotNull<UActorComponent*> InComponent, TNotNull<const FMaterialBridge*> InMaterialBridge)
```

Лямбда AST · строки 100–102

```
99 Захват лямбды — [&InContext, &InFunc, &InOptions]
101 Возвращает InMaterialBridge->AccessSlots(FWriteSlotContext(InComponent, &InContext), InFunc, InOptions)
```

<a id="sym-834369"></a>

## UE::Ava::FActorMaterialBridge::OnGetContainerStateType

Plugins/VirtualProduction/Avalanche/Source/AvalancheMaterial/Private/MaterialBridge/Common/AvaActorMaterialBridge.cpp, строка 105 · function

```
TSubScriptStructOf<FAvaMaterialContainerState> UE::Ava::FActorMaterialBridge::OnGetContainerStateType() const
```

Возвращает результат FContainerState::StaticStruct без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 105–108

```
107 Возвращает FContainerState::StaticStruct()
```

<a id="sym-834370"></a>

## UE::Ava::FActorMaterialBridge::OnApplyState

Plugins/VirtualProduction/Avalanche/Source/AvalancheMaterial/Private/MaterialBridge/Common/AvaActorMaterialBridge.cpp, строка 110 · function

```
void UE::Ava::FActorMaterialBridge::OnApplyState(const FApplyStateContext & InContext,TConstStructView<FAvaMaterialContainerState> InContainerState,const FApplyStateOptions & InOptions) const
```

AST · строки 110–133

```
112 Объявляет — const AActor& Actor = InContext.MaterialContainer.Get<const AActor>();
113 Объявляет — const FContainerState& ContainerState = InContainerState.Get<FContainerState>();
116 Перебор — for (const FAvaActorMaterialContainerStateComponent& ComponentData : ContainerState.Components)
118   Объявляет — UActorComponent* const Component = ComponentData.ResolveComponent(&Actor);
119   Если (!Component)
121     Переходит к следующей итерации — continue;
124   Объявляет — const FMaterialBridge* const MaterialBridge = InOptions.MaterialBridgeRegistry->GetMaterialBridge(FConstDataView(Component));
125   Если (!MaterialBridge)
127     Переходит к следующей итерации — continue;
130   Объявляет — FApplyStateContext ApplyContext(Component, &InContext);
131   Вызывает MaterialBridge->ApplyState(ApplyContext, ComponentData.ContainerState, InOptions)
```

<a id="sym-834371"></a>

## UE::Ava::FActorMaterialBridge::OnStoreState

Plugins/VirtualProduction/Avalanche/Source/AvalancheMaterial/Private/MaterialBridge/Common/AvaActorMaterialBridge.cpp, строка 135 · function

```
void UE::Ava::FActorMaterialBridge::OnStoreState(const FStoreStateContext & InContext,TStructView<FAvaMaterialContainerState> InContainerState,const FStoreStateOptions & InOptions) const
```

AST · строки 135–155

```
137 Объявляет — const AActor& Actor = InContext.MaterialContainer.Get<const AActor>();
139 Объявляет — FContainerState& ContainerState = InContainerState.Get<FContainerState>();
140 Вызывает ContainerState.Components.Reset()
142 Вызывает Private::ForEachBridgedComponent(Actor, InOptions.MaterialBridgeRegistry, [&InContext, &InOptions, &ContainerState](TNotNull<UActorComponent*> InComponent, TNotNull<const FMaterialBridge*> InMaterialBridge)->EControlFlow { FAvaActorMaterialContainerStateComponent ComponentData; ComponentData.SetComponent(InComponent); FStoreStateContext StoreContext(InComponent, &InContext); if (InMaterialBridge->StoreState(StoreContext, &ComponentData.ContainerState, InOptions)) { ContainerState.Components.Add(MoveTemp(ComponentData)); } return EControlFlow::Continue; })
```

<a id="sym-834372"></a>

## UE::Ava::FActorMaterialBridge::OnStoreState::__anon89f595d10402

Plugins/VirtualProduction/Avalanche/Source/AvalancheMaterial/Private/MaterialBridge/Common/AvaActorMaterialBridge.cpp, строка 144 · function

```
EControlFlow UE::Ava::FActorMaterialBridge::OnStoreState::__anon89f595d10402(TNotNull<UActorComponent*> InComponent, TNotNull<const FMaterialBridge*> InMaterialBridge)
```

Лямбда AST · строки 144–154

```
143 Захват лямбды — [&InContext, &InOptions, &ContainerState]
145 Объявляет — FAvaActorMaterialContainerStateComponent ComponentData;
146 Вызывает ComponentData.SetComponent(InComponent)
148 Объявляет — FStoreStateContext StoreContext(InComponent, &InContext);
149 Если (InMaterialBridge->StoreState(StoreContext, &ComponentData.ContainerState, InOptions))
151   Вызывает ContainerState.Components.Add(MoveTemp(ComponentData))
153 Возвращает EControlFlow::Continue
```

<a id="sym-834373"></a>

## UE::Ava::FDecalComponentMaterialBridge::OnGetBridgedType

Plugins/VirtualProduction/Avalanche/Source/AvalancheMaterial/Private/MaterialBridge/Common/AvaDecalComponentMaterialBridge.cpp, строка 16 · function

```
const UStruct * UE::Ava::FDecalComponentMaterialBridge::OnGetBridgedType() const
```

Возвращает результат UDecalComponent::StaticClass без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 16–19

```
18 Возвращает UDecalComponent::StaticClass()
```

<a id="sym-834374"></a>

## UE::Ava::FDecalComponentMaterialBridge::OnAccessSlots

Plugins/VirtualProduction/Avalanche/Source/AvalancheMaterial/Private/MaterialBridge/Common/AvaDecalComponentMaterialBridge.cpp, строка 21 · function

```
EControlFlow UE::Ava::FDecalComponentMaterialBridge::OnAccessSlots(const FReadSlotContext & InContext,TFunctionRef<EControlFlow (const FReadSlotContext &,const FReadSlot &)> InFunc,const FReadSlotOptions & InOptions) const
```

AST · строки 21–27

```
23 Объявляет — const UDecalComponent& Component = InContext.MaterialContainer.Get<const UDecalComponent>();
25 Объявляет — const FReadSlot Slot(Component.GetDecalMaterial(), FSlotId(0));
26 Возвращает InFunc(InContext, Slot)
```

<a id="sym-834375"></a>

## UE::Ava::FDecalComponentMaterialBridge::OnAccessSlots

Plugins/VirtualProduction/Avalanche/Source/AvalancheMaterial/Private/MaterialBridge/Common/AvaDecalComponentMaterialBridge.cpp, строка 29 · function

```
EControlFlow UE::Ava::FDecalComponentMaterialBridge::OnAccessSlots(const FWriteSlotContext & InContext,TFunctionRef<EControlFlow (const FWriteSlotContext &,FWriteSlot &)> InFunc,const FWriteSlotOptions & InOptions) const
```

AST · строки 29–42

```
31 Объявляет — UDecalComponent& Component = InContext.MaterialContainer.GetMutable<UDecalComponent>();
33 Объявляет — FWriteSlot Slot(Component.GetDecalMaterial(), FSlotId(0));
35 Объявляет — const EControlFlow ControlFlow = InFunc(InContext, Slot);
37 Если (Component.GetDecalMaterial() != Slot.GetMaterial())
39   Вызывает Component.SetDecalMaterial(Slot.GetMaterial())
41 Возвращает ControlFlow
```

<a id="sym-834376"></a>

## UE::Ava::FDecalComponentMaterialBridge::OnGetContainerStateType

Plugins/VirtualProduction/Avalanche/Source/AvalancheMaterial/Private/MaterialBridge/Common/AvaDecalComponentMaterialBridge.cpp, строка 44 · function

```
TSubScriptStructOf<FAvaMaterialContainerState> UE::Ava::FDecalComponentMaterialBridge::OnGetContainerStateType() const
```

Возвращает результат FContainerState::StaticStruct без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 44–47

```
46 Возвращает FContainerState::StaticStruct()
```

<a id="sym-834377"></a>

## UE::Ava::FDecalComponentMaterialBridge::OnApplyState

Plugins/VirtualProduction/Avalanche/Source/AvalancheMaterial/Private/MaterialBridge/Common/AvaDecalComponentMaterialBridge.cpp, строка 49 · function

```
void UE::Ava::FDecalComponentMaterialBridge::OnApplyState(const FApplyStateContext & InContext,TConstStructView<FAvaMaterialContainerState> InContainerState,const FApplyStateOptions & InOptions) const
```

AST · строки 49–55

```
51 Объявляет — UDecalComponent& Component = InContext.MaterialContainer.GetMutable<UDecalComponent>();
53 Объявляет — const FContainerState& ContainerState = InContainerState.Get<FContainerState>();
54 Вызывает Component.SetDecalMaterial(ContainerState.DecalMaterial)
```

<a id="sym-834378"></a>

## UE::Ava::FDecalComponentMaterialBridge::OnStoreState

Plugins/VirtualProduction/Avalanche/Source/AvalancheMaterial/Private/MaterialBridge/Common/AvaDecalComponentMaterialBridge.cpp, строка 57 · function

```
void UE::Ava::FDecalComponentMaterialBridge::OnStoreState(const FStoreStateContext & InContext,TStructView<FAvaMaterialContainerState> InContainerState,const FStoreStateOptions & InOptions) const
```

AST · строки 57–63

```
59 Объявляет — const UDecalComponent& Component = InContext.MaterialContainer.Get<const UDecalComponent>();
61 Объявляет — FContainerState& ContainerState = InContainerState.Get<FContainerState>();
62 Записывает в ContainerState.DecalMaterial значение Component.GetDecalMaterial()
```

<a id="sym-834379"></a>

## UE::Ava::FLevelMaterialBridge::OnGetBridgedType

Plugins/VirtualProduction/Avalanche/Source/AvalancheMaterial/Private/MaterialBridge/Common/AvaLevelMaterialBridge.cpp, строка 13 · function

```
const UStruct * UE::Ava::FLevelMaterialBridge::OnGetBridgedType() const
```

Возвращает результат ULevel::StaticClass без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 13–16

```
15 Возвращает ULevel::StaticClass()
```

<a id="sym-834380"></a>

## UE::Ava::FLevelMaterialBridge::OnAccessSlots

Plugins/VirtualProduction/Avalanche/Source/AvalancheMaterial/Private/MaterialBridge/Common/AvaLevelMaterialBridge.cpp, строка 18 · function

```
EControlFlow UE::Ava::FLevelMaterialBridge::OnAccessSlots(const FReadSlotContext & InContext,TFunctionRef<EControlFlow (const FReadSlotContext &,const FReadSlot &)> InFunc,const FReadSlotOptions & InOptions) const
```

AST · строки 18–35

```
20 Объявляет — const ULevel& Level = InContext.MaterialContainer.Get<const ULevel>();
22 Перебор — for (AActor* Actor : Level.Actors)
24   Если (const FMaterialBridge* MaterialBridge = InOptions.MaterialBridgeRegistry->GetMaterialBridge(FConstDataView(Actor)))
26     Объявляет — const EControlFlow ControlFlow = MaterialBridge->AccessSlots(FReadSlotContext(Actor, &InContext), InFunc, InOptions);
27     Если (ControlFlow == EControlFlow::Break)
29       Возвращает EControlFlow::Break
34 Возвращает EControlFlow::Continue
```

<a id="sym-834381"></a>

## UE::Ava::FLevelMaterialBridge::OnAccessSlots

Plugins/VirtualProduction/Avalanche/Source/AvalancheMaterial/Private/MaterialBridge/Common/AvaLevelMaterialBridge.cpp, строка 37 · function

```
EControlFlow UE::Ava::FLevelMaterialBridge::OnAccessSlots(const FWriteSlotContext & InContext,TFunctionRef<EControlFlow (const FWriteSlotContext &,FWriteSlot &)> InFunc,const FWriteSlotOptions & InOptions) const
```

AST · строки 37–54

```
39 Объявляет — const ULevel& Level = InContext.MaterialContainer.Get<const ULevel>();
41 Перебор — for (AActor* Actor : Level.Actors)
43   Если (const FMaterialBridge* MaterialBridge = InOptions.MaterialBridgeRegistry->GetMaterialBridge(FConstDataView(Actor)))
45     Объявляет — const EControlFlow ControlFlow = MaterialBridge->AccessSlots(FWriteSlotContext(Actor, &InContext), InFunc, InOptions);
46     Если (ControlFlow == EControlFlow::Break)
48       Возвращает EControlFlow::Break
53 Возвращает EControlFlow::Continue
```

<a id="sym-834382"></a>

## UE::Ava::FPrimitiveComponentMaterialBridge::OnGetBridgedType

Plugins/VirtualProduction/Avalanche/Source/AvalancheMaterial/Private/MaterialBridge/Common/AvaPrimitiveComponentMaterialBridge.cpp, строка 16 · function

```
const UStruct * UE::Ava::FPrimitiveComponentMaterialBridge::OnGetBridgedType() const
```

Возвращает результат UPrimitiveComponent::StaticClass без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 16–19

```
18 Возвращает UPrimitiveComponent::StaticClass()
```

<a id="sym-834383"></a>

## UE::Ava::FPrimitiveComponentMaterialBridge::OnAccessSlots

Plugins/VirtualProduction/Avalanche/Source/AvalancheMaterial/Private/MaterialBridge/Common/AvaPrimitiveComponentMaterialBridge.cpp, строка 21 · function

```
EControlFlow UE::Ava::FPrimitiveComponentMaterialBridge::OnAccessSlots(const FReadSlotContext & InContext,TFunctionRef<EControlFlow (const FReadSlotContext &,const FReadSlot &)> InFunc,const FReadSlotOptions & InOptions) const
```

AST · строки 21–35

```
23 Объявляет — const UPrimitiveComponent& Component = InContext.MaterialContainer.Get<const UPrimitiveComponent>();
25 Цикл — for (int32 MaterialIndex = 0; MaterialIndex < Component.GetNumMaterials(); ++MaterialIndex)
27   Объявляет — const FReadSlot Slot(Component.GetMaterial(MaterialIndex), FSlotId(MaterialIndex));
28   Если (InFunc(InContext, Slot) == EControlFlow::Break)
30     Возвращает EControlFlow::Break
34 Возвращает EControlFlow::Continue
```

<a id="sym-834384"></a>

## UE::Ava::FPrimitiveComponentMaterialBridge::OnAccessSlots

Plugins/VirtualProduction/Avalanche/Source/AvalancheMaterial/Private/MaterialBridge/Common/AvaPrimitiveComponentMaterialBridge.cpp, строка 37 · function

```
EControlFlow UE::Ava::FPrimitiveComponentMaterialBridge::OnAccessSlots(const FWriteSlotContext & InContext,TFunctionRef<EControlFlow (const FWriteSlotContext &,FWriteSlot &)> InFunc,const FWriteSlotOptions & InOptions) const
```

AST · строки 37–56

```
39 Объявляет — UPrimitiveComponent& Component = InContext.MaterialContainer.GetMutable<UPrimitiveComponent>();
41 Цикл — for (int32 MaterialIndex = 0; MaterialIndex < Component.GetNumMaterials(); ++MaterialIndex)
43   Объявляет — FWriteSlot Slot(Component.GetMaterial(MaterialIndex), FSlotId(MaterialIndex));
44   Объявляет — const EControlFlow ControlFlow = InFunc(InContext, Slot);
46   Если (Component.GetMaterial(MaterialIndex) != Slot.GetMaterial())
48     Вызывает Component.SetMaterial(MaterialIndex, Slot.GetMaterial())
50   Если (ControlFlow == EControlFlow::Break)
52     Возвращает EControlFlow::Break
55 Возвращает EControlFlow::Continue
```

<a id="sym-834385"></a>

## UE::Ava::FPrimitiveComponentMaterialBridge::OnGetContainerStateType

Plugins/VirtualProduction/Avalanche/Source/AvalancheMaterial/Private/MaterialBridge/Common/AvaPrimitiveComponentMaterialBridge.cpp, строка 58 · function

```
TSubScriptStructOf<FAvaMaterialContainerState> UE::Ava::FPrimitiveComponentMaterialBridge::OnGetContainerStateType() const
```

Возвращает результат FContainerState::StaticStruct без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 58–61

```
60 Возвращает FContainerState::StaticStruct()
```

<a id="sym-834386"></a>

## UE::Ava::FPrimitiveComponentMaterialBridge::OnApplyState

Plugins/VirtualProduction/Avalanche/Source/AvalancheMaterial/Private/MaterialBridge/Common/AvaPrimitiveComponentMaterialBridge.cpp, строка 63 · function

```
void UE::Ava::FPrimitiveComponentMaterialBridge::OnApplyState(const FApplyStateContext & InContext,TConstStructView<FAvaMaterialContainerState> InContainerState,const FApplyStateOptions & InOptions) const
```

AST · строки 63–73

```
65 Объявляет — UPrimitiveComponent& Component = InContext.MaterialContainer.GetMutable<UPrimitiveComponent>();
67 Объявляет — const FContainerState& ContainerState = InContainerState.Get<FContainerState>();
69 Перебор — for (TEnumerateRef<const TObjectPtr<UMaterialInterface>> Material : EnumerateRange(ContainerState.Materials))
71   Вызывает Component.SetMaterial(Material.GetIndex(), *Material)
```

<a id="sym-834387"></a>

## UE::Ava::FPrimitiveComponentMaterialBridge::OnStoreState

Plugins/VirtualProduction/Avalanche/Source/AvalancheMaterial/Private/MaterialBridge/Common/AvaPrimitiveComponentMaterialBridge.cpp, строка 75 · function

```
void UE::Ava::FPrimitiveComponentMaterialBridge::OnStoreState(const FStoreStateContext & InContext,TStructView<FAvaMaterialContainerState> InContainerState,const FStoreStateOptions & InOptions) const
```

AST · строки 75–86

```
77 Объявляет — const UPrimitiveComponent& Component = InContext.MaterialContainer.Get<const UPrimitiveComponent>();
78 Объявляет — FContainerState& ContainerState = InContainerState.Get<FContainerState>();
80 Вызывает ContainerState.Materials.SetNum(Component.GetNumMaterials())
82 Перебор — for (TEnumerateRef<TObjectPtr<UMaterialInterface>> Material : EnumerateRange(ContainerState.Materials))
84   Записывает в *Material значение Component.GetMaterial(Material.GetIndex())
```

<a id="sym-834388"></a>

## UE::Ava::FStaticMeshMaterialBridge::OnGetBridgedType

Plugins/VirtualProduction/Avalanche/Source/AvalancheMaterial/Private/MaterialBridge/Common/AvaStaticMeshMaterialBridge.cpp, строка 23 · function

```
const UStruct * UE::Ava::FStaticMeshMaterialBridge::OnGetBridgedType() const
```

Возвращает результат UStaticMesh::StaticClass без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 23–26

```
25 Возвращает UStaticMesh::StaticClass()
```

<a id="sym-834389"></a>

## UE::Ava::FStaticMeshMaterialBridge::OnAccessSlots

Plugins/VirtualProduction/Avalanche/Source/AvalancheMaterial/Private/MaterialBridge/Common/AvaStaticMeshMaterialBridge.cpp, строка 28 · function

```
EControlFlow UE::Ava::FStaticMeshMaterialBridge::OnAccessSlots(const FReadSlotContext & InContext,TFunctionRef<EControlFlow (const FReadSlotContext &,const FReadSlot &)> InFunc,const FReadSlotOptions & InOptions) const
```

AST · строки 28–68

```
30 Объявляет — const UStaticMesh& StaticMesh = InContext.MaterialContainer.Get<const UStaticMesh>();
35 Если (StaticMesh.IsCompiling() && InOptions.bTrySkipWaitOnContainerCompletion)
37   Если (InOptions.OnContainerPendingCompletion.IsBound())
39     Вызывает UE_LOGF(LogAvaMaterialBridge, Verbose, "Material Bridge could not visit materials of static mesh '%ls'. It is currently compiling.", *StaticMesh.GetName())
40     Возвращает InOptions.OnContainerPendingCompletion.Execute(InContext)
43   Вызывает UE_LOGF(LogAvaMaterialBridge, Warning, "Material Bridge could not visit materials of static mesh '%ls'. It is currently compiling.", *StaticMesh.GetName())
44   Возвращает EControlFlow::Continue
47 Перебор — for (TConstEnumerateRef<FStaticMaterial> StaticMaterial : EnumerateRange(StaticMesh.GetStaticMaterials()))
51   Объявляет — const FReadSlot Slot(StaticMaterial->MaterialInterface, FSlotId(Private::BaseSlot, StaticMaterial.GetIndex()));
52   Если (InFunc(InContext, Slot) == EControlFlow::Break)
54     Возвращает EControlFlow::Break
60   Объявляет — const FReadSlot Slot(StaticMaterial->OverlayMaterialInterface, FSlotId(Private::OverlaySlot, StaticMaterial.GetIndex()));
61   Если (InFunc(InContext, Slot) == EControlFlow::Break)
63     Возвращает EControlFlow::Break
67 Возвращает EControlFlow::Continue
```

<a id="sym-834390"></a>

## UE::Ava::FStaticMeshMaterialBridge::OnAccessSlots

Plugins/VirtualProduction/Avalanche/Source/AvalancheMaterial/Private/MaterialBridge/Common/AvaStaticMeshMaterialBridge.cpp, строка 70 · function

```
EControlFlow UE::Ava::FStaticMeshMaterialBridge::OnAccessSlots(const FWriteSlotContext & InContext,TFunctionRef<EControlFlow (const FWriteSlotContext &,FWriteSlot &)> InFunc,const FWriteSlotOptions & InOptions) const
```

AST с фрагментами · строки 70–130

```
72 Объявляет — UStaticMesh& StaticMesh = InContext.MaterialContainer.GetMutable<UStaticMesh>();
77 Если (StaticMesh.IsCompiling() && InOptions.bTrySkipWaitOnContainerCompletion)
79   Если (InOptions.OnContainerPendingCompletion.IsBound())
81     Вызывает UE_LOGF(LogAvaMaterialBridge, Verbose, "Material Bridge could not access material slots of static mesh '%ls'. Mesh is currently compiling.", *StaticMesh.GetName())
82     Возвращает InOptions.OnContainerPendingCompletion.Execute(InContext)
85   Вызывает UE_LOGF(LogAvaMaterialBridge, Warning, "Material Bridge could not access material slots of static mesh '%ls'. Mesh is currently compiling.", *StaticMesh.GetName())
86   Возвращает EControlFlow::Continue
89 Объявляет — TArray<FStaticMaterial> StaticMaterials = StaticMesh.GetStaticMaterials();
90 Если (StaticMaterials.IsEmpty())
92   Возвращает EControlFlow::Continue
95 Операция — ON_SCOPE_EXIT { StaticMesh.SetStaticMaterials(StaticMaterials); }
100 Перебор — for (TEnumerateRef<FStaticMaterial> StaticMaterial : EnumerateRange(StaticMaterials))
104   Объявляет — FWriteSlot Slot(StaticMaterial->MaterialInterface, FSlotId(Private::BaseSlot, StaticMaterial.GetIndex()));
106   Объявляет — const EControlFlow ControlFlow = InFunc(InContext, Slot);
107   Записывает в StaticMaterial->MaterialInterface значение Slot.GetMaterial()
109   Если (ControlFlow == EControlFlow::Break)
111     Возвращает EControlFlow::Break
117   Объявляет — FWriteSlot Slot(StaticMaterial->OverlayMaterialInterface, FSlotId(Private::OverlaySlot, StaticMaterial.GetIndex()));
119   Объявляет — const EControlFlow ControlFlow = InFunc(InContext, Slot);
120   Записывает в StaticMaterial->OverlayMaterialInterface значение Slot.GetMaterial()
122   Если (ControlFlow == EControlFlow::Break)
124     Возвращает EControlFlow::Break
129 Возвращает EControlFlow::Continue
```

<a id="sym-834391"></a>

## UE::Ava::FMaterialBridgeBaseOptions::FMaterialBridgeBaseOptions

Plugins/VirtualProduction/Avalanche/Source/AvalancheMaterial/Private/MaterialBridge/Context/AvaMaterialBridgeContext.cpp, строка 13 · function

```
UE::Ava::FMaterialBridgeBaseOptions::FMaterialBridgeBaseOptions()
```

AST · строки 13–16

```
14 Инициализирует — : MaterialBridgeRegistry(&FMaterialBridgeRegistry::Get())
15 Пустое тело функции.
```

<a id="sym-834392"></a>

## UE::Ava::TMaterialBridgeContext::TMaterialBridgeContext

Plugins/VirtualProduction/Avalanche/Source/AvalancheMaterial/Private/MaterialBridge/Context/AvaMaterialBridgeContext.cpp, строка 19 · function

```
UE::Ava::TMaterialBridgeContext::TMaterialBridgeContext(FDataViewType InMaterialContainer)
```

AST · строки 19–22

```
20 Инициализирует — : MaterialContainer(InMaterialContainer)
21 Пустое тело функции.
```

<a id="sym-834393"></a>

## UE::Ava::TMaterialBridgeContext::TMaterialBridgeContext

Plugins/VirtualProduction/Avalanche/Source/AvalancheMaterial/Private/MaterialBridge/Context/AvaMaterialBridgeContext.cpp, строка 25 · function

```
UE::Ava::TMaterialBridgeContext::TMaterialBridgeContext(FDataViewType InMaterialContainer,TNotNull<const InContextType * > InParentContext)
```

AST · строки 25–29

```
26 Инициализирует — : MaterialContainer(InMaterialContainer) , ParentContext(InParentContext)
28 Пустое тело функции.
```

<a id="sym-834394"></a>

## UE::Ava::TMaterialBridgeContext::TMaterialBridgeContext

Plugins/VirtualProduction/Avalanche/Source/AvalancheMaterial/Private/MaterialBridge/Context/AvaMaterialBridgeContext.cpp, строка 32 · function

```
UE::Ava::TMaterialBridgeContext::TMaterialBridgeContext(UObjectType * InMaterialContainer)
```

AST · строки 32–35

```
33 Инициализирует — : MaterialContainer(InMaterialContainer)
34 Пустое тело функции.
```

<a id="sym-834395"></a>

## UE::Ava::TMaterialBridgeContext::TMaterialBridgeContext

Plugins/VirtualProduction/Avalanche/Source/AvalancheMaterial/Private/MaterialBridge/Context/AvaMaterialBridgeContext.cpp, строка 38 · function

```
UE::Ava::TMaterialBridgeContext::TMaterialBridgeContext(UObjectType * InMaterialContainer,TNotNull<const InContextType * > InParentContext)
```

AST · строки 38–42

```
39 Инициализирует — : MaterialContainer(InMaterialContainer) , ParentContext(InParentContext)
41 Пустое тело функции.
```

<a id="sym-834396"></a>

## UE::Ava::TMaterialBridgeContext::GetTopmostContext

Plugins/VirtualProduction/Avalanche/Source/AvalancheMaterial/Private/MaterialBridge/Context/AvaMaterialBridgeContext.cpp, строка 45 · function

```
const InContextType & UE::Ava::TMaterialBridgeContext::GetTopmostContext() const
```

Границы Ctags · строки 45–53

```
47 Объявляет — const InContextType* TopmostContext = static_cast<const InContextType*>(this);
48 Цикл с условием — while (TopmostContext->ParentContext)
50   Записывает в TopmostContext значение TopmostContext->ParentContext
52 Возвращает *TopmostContext
```

<a id="sym-834397"></a>

## UE::Ava::TMaterialBridgeContext::GetMaterialContainerObject

Plugins/VirtualProduction/Avalanche/Source/AvalancheMaterial/Private/MaterialBridge/Context/AvaMaterialBridgeContext.cpp, строка 56 · function

```
TMaterialBridgeContext<InContextType>::UObjectType * UE::Ava::TMaterialBridgeContext::GetMaterialContainerObject() const
```

AST · строки 56–78

```
58 Если (bWithConstMaterialContainer)
60   Если (UObjectType* MaterialContainerObject = MaterialContainer.template GetPtr<UObjectType>())
62     Возвращает MaterialContainerObject
65 Иначе
67   Если (UObjectType* MaterialContainerObject = MaterialContainer.template GetMutablePtr<UObjectType>())
69     Возвращает MaterialContainerObject
73 Если (ParentContext)
75   Возвращает ParentContext->GetMaterialContainerObject()
77 Возвращает nullptr
```

<a id="sym-834398"></a>

## UE::Ava::FMaterialBridgeSlot::FMaterialBridgeSlot

Plugins/VirtualProduction/Avalanche/Source/AvalancheMaterial/Private/MaterialBridge/Slot/AvaMaterialBridgeSlot.cpp, строка 8 · function

```
UE::Ava::FMaterialBridgeSlot::FMaterialBridgeSlot(UMaterialInterface * InMaterial,const FSlotId & InSlotId)
```

AST · строки 8–12

```
9 Инициализирует — : Material(InMaterial) , SlotId(InSlotId)
11 Пустое тело функции.
```

<a id="sym-834399"></a>

## FAvaMaterialBridgeSlotId::FAvaMaterialBridgeSlotId

Plugins/VirtualProduction/Avalanche/Source/AvalancheMaterial/Private/MaterialBridge/Slot/AvaMaterialBridgeSlotId.cpp, строка 5 · function

```
FAvaMaterialBridgeSlotId::FAvaMaterialBridgeSlotId(int32 InSlotIndex)
```

AST · строки 5–8

```
6 Инициализирует — : Index(InSlotIndex)
7 Пустое тело функции.
```

<a id="sym-834400"></a>

## FAvaMaterialBridgeSlotId::FAvaMaterialBridgeSlotId

Plugins/VirtualProduction/Avalanche/Source/AvalancheMaterial/Private/MaterialBridge/Slot/AvaMaterialBridgeSlotId.cpp, строка 10 · function

```
FAvaMaterialBridgeSlotId::FAvaMaterialBridgeSlotId(FName InSlotName)
```

AST · строки 10–13

```
11 Инициализирует — : Name(InSlotName)
12 Пустое тело функции.
```

<a id="sym-834401"></a>

## FAvaMaterialBridgeSlotId::FAvaMaterialBridgeSlotId

Plugins/VirtualProduction/Avalanche/Source/AvalancheMaterial/Private/MaterialBridge/Slot/AvaMaterialBridgeSlotId.cpp, строка 15 · function

```
FAvaMaterialBridgeSlotId::FAvaMaterialBridgeSlotId(FName InSlotName,int32 InSlotIndex)
```

AST · строки 15–19

```
16 Инициализирует — : Name(InSlotName) , Index(InSlotIndex)
18 Пустое тело функции.
```

<a id="sym-834402"></a>

## FAvaMaterialBridgeSlotId::IsValid

Plugins/VirtualProduction/Avalanche/Source/AvalancheMaterial/Private/MaterialBridge/Slot/AvaMaterialBridgeSlotId.cpp, строка 21 · function

```
bool FAvaMaterialBridgeSlotId::IsValid() const
```

AST · строки 21–24

```
23 Возвращает Name != NAME_None || Index != INDEX_NONE
```

<a id="sym-834403"></a>

## UE::Ava::FMaterialBridgeWriteSlot::SetMaterial

Plugins/VirtualProduction/Avalanche/Source/AvalancheMaterial/Private/MaterialBridge/Slot/AvaMaterialBridgeWriteSlot.cpp, строка 8 · function

```
void UE::Ava::FMaterialBridgeWriteSlot::SetMaterial(UMaterialInterface * InMaterial)
```

AST · строки 8–15

```
10 Если (InMaterial != Material)
12   Вызывает SetMaterialInternal(InMaterial)
13   Вызывает OnMaterialChanged()
```

<a id="sym-834404"></a>

## UE::Ava::FMaterialBridgeWriteSlot::RequestFeature

Plugins/VirtualProduction/Avalanche/Source/AvalancheMaterial/Private/MaterialBridge/Slot/AvaMaterialBridgeWriteSlot.cpp, строка 17 · function

```
bool UE::Ava::FMaterialBridgeWriteSlot::RequestFeature(TConstStructView<FAvaMaterialBridgeFeature> InFeature)
```

AST · строки 17–24

```
19 Если (InFeature.IsValid())
21   Возвращает OnFeatureRequest(InFeature)
23 Возвращает false
```

<a id="sym-834405"></a>

## UE::Ava::FMaterialBridgeWriteSlot::SetMaterialInternal

Plugins/VirtualProduction/Avalanche/Source/AvalancheMaterial/Private/MaterialBridge/Slot/AvaMaterialBridgeWriteSlot.cpp, строка 26 · function

```
void UE::Ava::FMaterialBridgeWriteSlot::SetMaterialInternal(UMaterialInterface * InMaterial)
```

Выполняет присваивание Material из InMaterial. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 26–29

```
28 Записывает в Material значение InMaterial
```

<a id="sym-834406"></a>

## DEFINE_LOG_CATEGORY

Plugins/VirtualProduction/Avalanche/Source/AvalancheMaterial/Private/MaterialCache/AvaMaterialCacheHelper.cpp, строка 16 · prototype

```
DEFINE_LOG_CATEGORY(LogAvaMaterialCache)
```

[Одноимённые определения макроса](macros.md#macro-422)

<a id="sym-834407"></a>

## UE::Ava::Private::__anon94f5784e0102

Plugins/VirtualProduction/Avalanche/Source/AvalancheMaterial/Private/MaterialCache/AvaMaterialCacheHelper.cpp, строка 27 · function

```
UE::Ava::Private::__anon94f5784e0102
```

Лямбда AST · строки 27–29

```
26 Захват лямбды — []
28 Вызывает FMaterialCacheHelper::Get().DumpMaterials()
```

<a id="sym-834408"></a>

## UE::Ava::Private::ForEachMaterialResource

Plugins/VirtualProduction/Avalanche/Source/AvalancheMaterial/Private/MaterialCache/AvaMaterialCacheHelper.cpp, строка 47 · function

```
void UE::Ava::Private::ForEachMaterialResource(TNotNull<UMaterialInterface * > InMaterial,TFunctionRef<bool (FMaterialResource *)> InFunc)
```

AST · строки 47–65

```
49 Объявляет — const EMaterialQualityLevel::Type ActiveQualityLevel = GetCachedScalabilityCVars().MaterialQualityLevel;
50 Объявляет — uint32 FeatureLevelsToCompile = UMaterial::GetFeatureLevelsToCompileForAllMaterials();
52 Цикл с условием — while (FeatureLevelsToCompile != 0)
54   Объявляет — const ERHIFeatureLevel::Type FeatureLevel = static_cast<ERHIFeatureLevel::Type>(FBitSet::GetAndClearNextBit(FeatureLevelsToCompile));
55   Объявляет — const EShaderPlatform ShaderPlatform = GShaderPlatformForFeatureLevel[FeatureLevel];
59   Объявляет — FMaterialResource* CurrentResource = InMaterial->GetMaterialResource(ShaderPlatform, ActiveQualityLevel);
60   Если (ensure(CurrentResource) && !InFunc(CurrentResource))
62     Выходит из ближайшего цикла или switch — break;
```

<a id="sym-834409"></a>

## UE::Ava::Private::FindShaderProfile

Plugins/VirtualProduction/Avalanche/Source/AvalancheMaterial/Private/MaterialCache/AvaMaterialCacheHelper.cpp, строка 69 · function

```
const FResolvedShaderProfile * UE::Ava::Private::FindShaderProfile(FName InShaderProfile)
```

AST · строки 69–77

```
71 Если (const UAvaMaterialCacheSettings* MaterialCacheSettings = GetDefault<UAvaMaterialCacheSettings>())
73   Возвращает MaterialCacheSettings->FindResolvedShaderProfile(InShaderProfile)
75 Вызывает UE_LOGF(LogAvaMaterialCache, Verbose, "Shader Profile '%ls' not found in Material Cache Settings", *InShaderProfile.ToString())
76 Возвращает nullptr
```

<a id="sym-834410"></a>

## UE::Ava::Private::CacheMaterial

Plugins/VirtualProduction/Avalanche/Source/AvalancheMaterial/Private/MaterialCache/AvaMaterialCacheHelper.cpp, строка 80 · function

```
void UE::Ava::Private::CacheMaterial(TNotNull<UMaterialInterface * > InMaterial,TNotNull<const FResolvedShaderProfile * > InShaderProfile)
```

AST · строки 80–101

```
82 Вызывает UE_LOGF(LogAvaMaterialCache, VeryVerbose, "Caching Material '%ls'", *InMaterial->GetFullName())
84 Ветка препроцессора — #if WITH_EDITOR
85   Если (InShaderProfile->ProfileType == EAvaShaderProfileType::Specific)
87     Вызывает InMaterial->CacheShaders(EMaterialShaderPrecompileMode::None)
89     Вызывает ForEachMaterialResource(InMaterial, [InShaderProfile](FMaterialResource* InMaterialResource)->bool { InMaterialResource->CacheGivenTypes(InShaderProfile->VertexFactoryTypes, InShaderProfile->PipelineTypes, InShaderProfile->ShaderTypes); return true; // continue })
96     Завершает вызов без значения
100 Вызывает InMaterial->CacheShaders(EMaterialShaderPrecompileMode::Background)
```

<a id="sym-834411"></a>

## UE::Ava::Private::CacheMaterial::__anon94f5784e0202

Plugins/VirtualProduction/Avalanche/Source/AvalancheMaterial/Private/MaterialCache/AvaMaterialCacheHelper.cpp, строка 91 · function

```
bool UE::Ava::Private::CacheMaterial::__anon94f5784e0202(FMaterialResource* InMaterialResource)
```

Лямбда AST · строки 91–94

```
90 Захват лямбды — [InShaderProfile]
92 Вызывает InMaterialResource->CacheGivenTypes(InShaderProfile->VertexFactoryTypes, InShaderProfile->PipelineTypes, InShaderProfile->ShaderTypes)
93 Возвращает true
```

<a id="sym-834412"></a>

## UE::Ava::Private::IsMaterialComplete

Plugins/VirtualProduction/Avalanche/Source/AvalancheMaterial/Private/MaterialCache/AvaMaterialCacheHelper.cpp, строка 104 · function

```
bool UE::Ava::Private::IsMaterialComplete(TNotNull<UMaterialInterface * > InMaterial,TNotNull<const FResolvedShaderProfile * > InShaderProfile)
```

AST · строки 104–126

```
106 Ветка препроцессора — #if WITH_EDITOR
107   Если (InShaderProfile->ProfileType == EAvaShaderProfileType::Specific)
109     Объявляет — bool bIsComplete = true;
111     Вызывает ForEachMaterialResource(InMaterial, [&bIsComplete](FMaterialResource* InMaterialResource)->bool { if (InMaterialResource->IsCachingShaders()) { bIsComplete = false; return false; // break } return true; // continue })
122     Возвращает bIsComplete
125 Возвращает InMaterial->IsComplete()
```

<a id="sym-834413"></a>

## UE::Ava::Private::IsMaterialComplete::__anon94f5784e0302

Plugins/VirtualProduction/Avalanche/Source/AvalancheMaterial/Private/MaterialCache/AvaMaterialCacheHelper.cpp, строка 113 · function

```
bool UE::Ava::Private::IsMaterialComplete::__anon94f5784e0302(FMaterialResource* InMaterialResource)
```

Лямбда AST · строки 113–120

```
112 Захват лямбды — [&bIsComplete]
114 Если (InMaterialResource->IsCachingShaders())
116   Записывает в bIsComplete значение false
117   Возвращает false
119 Возвращает true
```

<a id="sym-834414"></a>

## UE::Ava::Private::GetCurrentTime

Plugins/VirtualProduction/Avalanche/Source/AvalancheMaterial/Private/MaterialCache/AvaMaterialCacheHelper.cpp, строка 128 · function

```
double UE::Ava::Private::GetCurrentTime()
```

Возвращает результат FPlatformTime::Seconds без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 128–131

```
130 Возвращает FPlatformTime::Seconds()
```

<a id="sym-834415"></a>

## UE::Ava::FMaterialCacheHelper::Get

Plugins/VirtualProduction/Avalanche/Source/AvalancheMaterial/Private/MaterialCache/AvaMaterialCacheHelper.cpp, строка 135 · function

```
FMaterialCacheHelper & UE::Ava::FMaterialCacheHelper::Get()
```

Границы Ctags · строки 135–139

```
137 Объявляет — static TSharedRef<FMaterialCacheHelper> MaterialCacheHelper = MakeShared<FMaterialCacheHelper>();
138 Возвращает *MaterialCacheHelper
```

<a id="sym-834416"></a>

## UE::Ava::FMaterialCacheHelper::RequestCacheMaterials

Plugins/VirtualProduction/Avalanche/Source/AvalancheMaterial/Private/MaterialCache/AvaMaterialCacheHelper.cpp, строка 141 · function

```
bool UE::Ava::FMaterialCacheHelper::RequestCacheMaterials(const UObject * InObject,FName InShaderProfile)
```

AST · строки 141–157

```
143 Если (!InObject || Objects.Contains(InObject))
145   Возвращает false
148 Объявляет — FObjectData ObjectData;
149 Если (!GatherMaterialData(InObject, ObjectData, InShaderProfile))
151   Возвращает false
154 Вызывает Objects.Add(InObject, MoveTemp(ObjectData))
155 Вызывает RegisterTick()
156 Возвращает true
```

<a id="sym-834417"></a>

## UE::Ava::FMaterialCacheHelper::Tick

Plugins/VirtualProduction/Avalanche/Source/AvalancheMaterial/Private/MaterialCache/AvaMaterialCacheHelper.cpp, строка 159 · function

```
void UE::Ava::FMaterialCacheHelper::Tick()
```

AST · строки 159–200

```
161 Если (bResetRequested)
163   Записывает в bResetRequested значение false
164   Вызывает Reset()
165   Завершает вызов без значения
168 Вызывает TRACE_CPUPROFILER_EVENT_SCOPE(FMaterialCacheHelper::Tick)
171 Записывает в PreTickFrameDuration значение (Private::GetCurrentTime() - BeginFrameTime)
174 Если (PreTickFrameDuration >= Private::CVarMaterialCacheFrameTimeStarveThreshold.GetValueOnGameThread())
176   Если (FramesStarved < Private::CVarMaterialCacheTickMaxStarveFrames.GetValueOnGameThread())
178     Операция — ++FramesStarved
179     Завершает вызов без значения
181   Вызывает UE_LOGF(LogAvaMaterialCache, Verbose, "FMaterialCacheHelper::Tick was starved for %d frames. Forcing tick...", FramesStarved)
184 Записывает в FramesStarved значение 0
185 Записывает в RemainingTimeBudget значение Private::CVarMaterialCacheTickTimeBudget.GetValueOnGameThread()
187 Вызывает ProcessPendingObjects()
188 Вызывает ProcessMaterialsPendingCache()
189 Вызывает ProcessMaterialsCaching()
191 Если (IsCaching())
193   Вызывает ProcessShadersCompiling()
194   Вызывает RemoveCompletedMaterials()
196 Иначе
198   Записывает в bResetRequested значение true
```

<a id="sym-834418"></a>

## UE::Ava::FMaterialCacheHelper::IsCaching

Plugins/VirtualProduction/Avalanche/Source/AvalancheMaterial/Private/MaterialCache/AvaMaterialCacheHelper.cpp, строка 202 · function

```
bool UE::Ava::FMaterialCacheHelper::IsCaching() const
```

AST · строки 202–219

```
205 Если (!MaterialsPendingCache.IsEmpty() || !MaterialsCaching.IsEmpty())
207   Возвращает true
211 Перебор — for (const TPair<FObjectKey, FObjectData>& Object : Objects)
213   Если (!Object.Value.PendingSubobjects.IsEmpty())
215     Возвращает true
218 Возвращает false
```

<a id="sym-834419"></a>

## UE::Ava::FMaterialCacheHelper::IsCaching

Plugins/VirtualProduction/Avalanche/Source/AvalancheMaterial/Private/MaterialCache/AvaMaterialCacheHelper.cpp, строка 221 · function

```
bool UE::Ava::FMaterialCacheHelper::IsCaching(const UObject * InObject) const
```

AST · строки 221–243

```
223 Объявляет — const FObjectData* ObjectData = Objects.Find(InObject);
224 Если (!ObjectData)
226   Возвращает false
230 Если (!ObjectData->PendingSubobjects.IsEmpty())
232   Возвращает true
235 Перебор — for (const FMaterialKey& MaterialKey : ObjectData->IncompleteMaterialKeys)
237   Если (IsCachingMaterial(MaterialKey))
239     Возвращает true
242 Возвращает false
```

<a id="sym-834420"></a>

## UE::Ava::FMaterialCacheHelper::DumpMaterials

Plugins/VirtualProduction/Avalanche/Source/AvalancheMaterial/Private/MaterialCache/AvaMaterialCacheHelper.cpp, строка 245 · function

```
void UE::Ava::FMaterialCacheHelper::DumpMaterials()
```

AST · строки 245–263

```
247 Объявляет — auto PrintLog = [](const TPair<FMaterialKey, FMaterialData>& InPair) { const FMaterialData& MaterialData = InPair.Value; UE_LOGF(LogAvaMaterialCache, Log, "\t%ls", MaterialData.Material ? *MaterialData.Material->GetFullName() : TEXT("(invalid)")); };
253 Вызывает UE_LOGF(LogAvaMaterialCache, Log, "--- Materials Pending Cache ------------------------------------")
254 Перебор — for (const TPair<FMaterialKey, FMaterialData>& Pair : MaterialsPendingCache)
256   Вызывает PrintLog(Pair)
258 Вызывает UE_LOGF(LogAvaMaterialCache, Log, "--- Materials Caching ------------------------------------------")
259 Перебор — for (const TPair<FMaterialKey, FMaterialData>& Pair : MaterialsCaching)
261   Вызывает PrintLog(Pair)
```

<a id="sym-834421"></a>

## UE::Ava::FMaterialCacheHelper::DumpMaterials::__anon94f5784e0402

Plugins/VirtualProduction/Avalanche/Source/AvalancheMaterial/Private/MaterialCache/AvaMaterialCacheHelper.cpp, строка 248 · function

```
UE::Ava::FMaterialCacheHelper::DumpMaterials::__anon94f5784e0402(const TPair<FMaterialKey, FMaterialData>& InPair)
```

Лямбда AST · строки 248–251

```
247 Захват лямбды — []
249 Объявляет — const FMaterialData& MaterialData = InPair.Value;
250 Вызывает UE_LOGF(LogAvaMaterialCache, Log, "\t%ls", MaterialData.Material ? *MaterialData.Material->GetFullName() : TEXT("(invalid)"))
```

<a id="sym-834422"></a>

## UE::Ava::FMaterialCacheHelper::AddReferencedObjects

Plugins/VirtualProduction/Avalanche/Source/AvalancheMaterial/Private/MaterialCache/AvaMaterialCacheHelper.cpp, строка 265 · function

```
void UE::Ava::FMaterialCacheHelper::AddReferencedObjects(FReferenceCollector & InCollector)
```

AST · строки 265–279

```
267 Перебор — for (TPair<FObjectKey, FObjectData>& Pair : Objects)
269   Вызывает InCollector.AddReferencedObjects(Pair.Value.PendingSubobjects)
271 Перебор — for (TPair<FMaterialKey, FMaterialData>& Pair : MaterialsPendingCache)
273   Вызывает InCollector.AddReferencedObject(Pair.Value.Material)
275 Перебор — for (TPair<FMaterialKey, FMaterialData>& Pair : MaterialsCaching)
277   Вызывает InCollector.AddReferencedObject(Pair.Value.Material)
```

<a id="sym-834423"></a>

## UE::Ava::FMaterialCacheHelper::GetReferencerName

Plugins/VirtualProduction/Avalanche/Source/AvalancheMaterial/Private/MaterialCache/AvaMaterialCacheHelper.cpp, строка 281 · function

```
FString UE::Ava::FMaterialCacheHelper::GetReferencerName() const
```

Возвращает результат TEXT с аргументами "UE::Ava::FMaterialCacheHelper". Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 281–284

```
283 Возвращает TEXT("UE::Ava::FMaterialCacheHelper")
```

<a id="sym-834424"></a>

## UE::Ava::FMaterialCacheHelper::IsCachingMaterial

Plugins/VirtualProduction/Avalanche/Source/AvalancheMaterial/Private/MaterialCache/AvaMaterialCacheHelper.cpp, строка 286 · function

```
bool UE::Ava::FMaterialCacheHelper::IsCachingMaterial(const FMaterialKey & InMaterialKey) const
```

AST · строки 286–289

```
288 Возвращает MaterialsPendingCache.Contains(InMaterialKey) || MaterialsCaching.Contains(InMaterialKey)
```

<a id="sym-834425"></a>

## UE::Ava::FMaterialCacheHelper::Reset

Plugins/VirtualProduction/Avalanche/Source/AvalancheMaterial/Private/MaterialCache/AvaMaterialCacheHelper.cpp, строка 291 · function

```
void UE::Ava::FMaterialCacheHelper::Reset()
```

AST · строки 291–297

```
293 Вызывает MaterialsPendingCache.Empty()
294 Вызывает MaterialsCaching.Empty()
295 Вызывает Objects.Empty()
296 Вызывает UnregisterTick()
```

<a id="sym-834426"></a>

## UE::Ava::FMaterialCacheHelper::RegisterTick

Plugins/VirtualProduction/Avalanche/Source/AvalancheMaterial/Private/MaterialCache/AvaMaterialCacheHelper.cpp, строка 299 · function

```
void UE::Ava::FMaterialCacheHelper::RegisterTick()
```

AST · строки 299–318

```
301 Записывает в bResetRequested значение false
303 Если (!BeginFrameHandle.IsValid())
308   Записывает в BeginFrameHandle значение FCoreDelegates::OnBeginFrame.AddSPLambda(this, [this] { BeginFrameTime = Private::GetCurrentTime(); })
314 Если (!EndFrameHandle.IsValid())
316   Записывает в EndFrameHandle значение FCoreDelegates::OnEndFrame.AddSP(this, &FMaterialCacheHelper::Tick)
```

<a id="sym-834427"></a>

## UE::Ava::FMaterialCacheHelper::RegisterTick::__anon94f5784e0502

Plugins/VirtualProduction/Avalanche/Source/AvalancheMaterial/Private/MaterialCache/AvaMaterialCacheHelper.cpp, строка 309 · function

```
UE::Ava::FMaterialCacheHelper::RegisterTick::__anon94f5784e0502
```

Лямбда AST · строки 309–311

```
308 Захват лямбды — [this]
310 Записывает в BeginFrameTime значение Private::GetCurrentTime()
```

<a id="sym-834428"></a>

## UE::Ava::FMaterialCacheHelper::UnregisterTick

Plugins/VirtualProduction/Avalanche/Source/AvalancheMaterial/Private/MaterialCache/AvaMaterialCacheHelper.cpp, строка 320 · function

```
void UE::Ava::FMaterialCacheHelper::UnregisterTick()
```

AST · строки 320–333

```
322 Если (BeginFrameHandle.IsValid())
324   Вызывает FCoreDelegates::OnBeginFrame.Remove(BeginFrameHandle)
325   Вызывает BeginFrameHandle.Reset()
328 Если (EndFrameHandle.IsValid())
330   Вызывает FCoreDelegates::OnEndFrame.Remove(EndFrameHandle)
331   Вызывает EndFrameHandle.Reset()
```

<a id="sym-834429"></a>

## UE::Ava::FMaterialCacheHelper::ProcessPendingObjects

Plugins/VirtualProduction/Avalanche/Source/AvalancheMaterial/Private/MaterialCache/AvaMaterialCacheHelper.cpp, строка 335 · function

```
void UE::Ava::FMaterialCacheHelper::ProcessPendingObjects()
```

AST · строки 335–387

```
337 Если (RemainingTimeBudget <= 0.f || Objects.IsEmpty())
339   Завершает вызов без значения
343 Объявляет — const double EndBudgetTime = Private::GetCurrentTime() + RemainingTimeBudget;
344 Объявляет — bool bTimeBudgetExceeded = false;
347 Объявляет — constexpr float PendingSubobjectCheckTime = 0.1f;
349 Перебор — for (TPair<FObjectKey, FObjectData>& Object : Objects)
351   Обновляет Object.Value.PendingSubobjectElapsedTime операцией += с PreTickFrameDuration
352   Если (Object.Value.PendingSubobjectElapsedTime < PendingSubobjectCheckTime)
354     Переходит к следующей итерации — continue;
356   Записывает в Object.Value.PendingSubobjectElapsedTime значение 0.f
361   Объявляет — TSet<TObjectPtr<const UObject>> PendingSubobjects = MoveTemp(Object.Value.PendingSubobjects);
362   Вызывает Object.Value.PendingSubobjects.Empty()
364   Цикл — for (TSet<TObjectPtr<const UObject>>::TIterator Iter(PendingSubobjects); Iter; ++Iter)
366     Вызывает GatherMaterialData(*Iter, Object.Value, Object.Value.ShaderProfile)
367     Вызывает Iter.RemoveCurrent()
370     Записывает в bTimeBudgetExceeded значение Private::GetCurrentTime() >= EndBudgetTime
371     Если (bTimeBudgetExceeded)
373       Вызывает UE_LOGF(LogAvaMaterialCache, Verbose, "FMaterialCacheHelper::Tick ran out of budget in ProcessPendingObjects. Time Budget: %f", RemainingTimeBudget)
374       Выходит из ближайшего цикла или switch — break;
379   Вызывает Object.Value.PendingSubobjects.Append(MoveTemp(PendingSubobjects))
380   Если (bTimeBudgetExceeded)
382     Выходит из ближайшего цикла или switch — break;
386 Записывает в RemainingTimeBudget значение EndBudgetTime - Private::GetCurrentTime()
```

<a id="sym-834430"></a>

## UE::Ava::FMaterialCacheHelper::ProcessMaterialsPendingCache

Plugins/VirtualProduction/Avalanche/Source/AvalancheMaterial/Private/MaterialCache/AvaMaterialCacheHelper.cpp, строка 389 · function

```
void UE::Ava::FMaterialCacheHelper::ProcessMaterialsPendingCache()
```

AST · строки 389–442

```
391 Если (RemainingTimeBudget <= 0.f)
393   Завершает вызов без значения
396 Вызывает TRACE_CPUPROFILER_EVENT_SCOPE(FMaterialCacheHelper::ProcessMaterialsPendingCache)
399 Объявляет — const double EndBudgetTime = Private::GetCurrentTime() + RemainingTimeBudget;
402 Объявляет — TOptional<FMaterialUpdateContext> UpdateContext;
404 Цикл — for (TMap<FMaterialKey, FMaterialData>::TIterator Iter(MaterialsPendingCache); Iter; ++Iter)
406   Объявляет — const FMaterialKey& MaterialKey = Iter.Key();
407   Объявляет — FMaterialData& MaterialData = Iter.Value();
409   Если (!MaterialData.Material)
411     Вызывает Iter.RemoveCurrent()
412     Переходит к следующей итерации — continue;
415   Объявляет — const FResolvedShaderProfile* ShaderProfile = Private::FindShaderProfile(MaterialKey.ShaderProfile);
416   Если (!ShaderProfile || ShaderProfile->ProfileType == EAvaShaderProfileType::SkipCaching)
418     Вызывает Iter.RemoveCurrent()
419     Переходит к следующей итерации — continue;
422   Если (!UpdateContext.IsSet())
424     Вызывает UpdateContext.Emplace(0)
426   Вызывает UpdateContext->AddMaterialInterface(MaterialData.Material)
427   Вызывает Private::CacheMaterial(MaterialData.Material, ShaderProfile)
429   Вызывает MaterialsCaching.Add(MaterialKey, MoveTemp(MaterialData))
430   Вызывает Iter.RemoveCurrent()
434   Если (Private::GetCurrentTime() >= EndBudgetTime)
436     Вызывает UE_LOGF(LogAvaMaterialCache, Verbose, "FMaterialCacheHelper::Tick ran out of budget in ProcessMaterials. Time Budget: %f", RemainingTimeBudget)
437     Выходит из ближайшего цикла или switch — break;
441 Записывает в RemainingTimeBudget значение EndBudgetTime - Private::GetCurrentTime()
```

<a id="sym-834431"></a>

## UE::Ava::FMaterialCacheHelper::ProcessMaterialsCaching

Plugins/VirtualProduction/Avalanche/Source/AvalancheMaterial/Private/MaterialCache/AvaMaterialCacheHelper.cpp, строка 444 · function

```
void UE::Ava::FMaterialCacheHelper::ProcessMaterialsCaching()
```

AST · строки 444–481

```
446 Если (RemainingTimeBudget <= 0.f)
448   Завершает вызов без значения
451 Вызывает TRACE_CPUPROFILER_EVENT_SCOPE(FMaterialCacheHelper::ProcessCachingMaterials)
454 Объявляет — const double StartTime = Private::GetCurrentTime();
456 Цикл — for (TMap<FMaterialKey, FMaterialData>::TIterator Iter(MaterialsCaching); Iter; ++Iter)
458   Объявляет — const FMaterialKey& MaterialKey = Iter.Key();
459   Объявляет — FMaterialData& MaterialData = Iter.Value();
461   Если (!MaterialData.Material)
463     Вызывает Iter.RemoveCurrent()
464     Переходит к следующей итерации — continue;
467   Объявляет — const FResolvedShaderProfile* ShaderProfile = Private::FindShaderProfile(MaterialKey.ShaderProfile);
468   Если (!ShaderProfile)
470     Вызывает Iter.RemoveCurrent()
471     Переходит к следующей итерации — continue;
474   Если (Private::IsMaterialComplete(MaterialData.Material, ShaderProfile))
476     Вызывает Iter.RemoveCurrent()
480 Обновляет RemainingTimeBudget операцией -= с (Private::GetCurrentTime() - StartTime)
```

<a id="sym-834432"></a>

## UE::Ava::FMaterialCacheHelper::RemoveCompletedMaterials

Plugins/VirtualProduction/Avalanche/Source/AvalancheMaterial/Private/MaterialCache/AvaMaterialCacheHelper.cpp, строка 483 · function

```
void UE::Ava::FMaterialCacheHelper::RemoveCompletedMaterials()
```

AST · строки 483–504

```
485 Если (RemainingTimeBudget <= 0.f)
487   Завершает вызов без значения
490 Объявляет — const double StartTime = Private::GetCurrentTime();
492 Перебор — for (TPair<FObjectKey, FObjectData>& Object : Objects)
494   Цикл — for (TSet<FMaterialKey>::TIterator MaterialKeyIter(Object.Value.IncompleteMaterialKeys); MaterialKeyIter; ++MaterialKeyIter)
496     Если (!IsCachingMaterial(*MaterialKeyIter))
498       Вызывает MaterialKeyIter.RemoveCurrent()
503 Обновляет RemainingTimeBudget операцией -= с (Private::GetCurrentTime() - StartTime)
```

<a id="sym-834433"></a>

## UE::Ava::FMaterialCacheHelper::ProcessShadersCompiling

Plugins/VirtualProduction/Avalanche/Source/AvalancheMaterial/Private/MaterialCache/AvaMaterialCacheHelper.cpp, строка 506 · function

```
void UE::Ava::FMaterialCacheHelper::ProcessShadersCompiling()
```

AST · строки 506–521

```
508 Если (RemainingTimeBudget <= 0.f || !GShaderCompilingManager || !GShaderCompilingManager->IsCompiling())
510   Завершает вызов без значения
513 Вызывает TRACE_CPUPROFILER_EVENT_SCOPE(FMaterialCacheHelper::ProcessShadersCompiling)
515 Объявляет — const double StartTime = Private::GetCurrentTime();
517 Объявляет — constexpr bool bBlockOnGlobalShaderCompletion = false;
518 Вызывает GShaderCompilingManager->ProcessAsyncResults(RemainingTimeBudget, bBlockOnGlobalShaderCompletion)
520 Обновляет RemainingTimeBudget операцией -= с (Private::GetCurrentTime() - StartTime)
```

<a id="sym-834434"></a>

## UE::Ava::FMaterialCacheHelper::GatherMaterialData

Plugins/VirtualProduction/Avalanche/Source/AvalancheMaterial/Private/MaterialCache/AvaMaterialCacheHelper.cpp, строка 523 · function

```
bool UE::Ava::FMaterialCacheHelper::GatherMaterialData(const UObject * InObject,FObjectData & InObjectData,FName InShaderProfile)
```

AST · строки 523–597

```
525 Если (!InObject)
527   Возвращает false
530 Вызывает TRACE_CPUPROFILER_EVENT_SCOPE(FMaterialCacheHelper::GatherMaterialData)
532 Объявляет — const FMaterialBridge* MaterialBridge = FMaterialBridgeRegistry::Get().GetMaterialBridge(FConstDataView(InObject));
533 Если (!MaterialBridge)
535   Вызывает UE_LOGF(LogAvaMaterialCache, VeryVerbose, "Object '%ls' (Class: %ls) does not have a valid bridge to cache materials!" , *InObject->GetName() , *GetNameSafe(InObject->GetClass()))
538   Возвращает false
541 Записывает в InObjectData.ShaderProfile значение InShaderProfile
543 Объявляет — auto AddIncompleteMaterial = [&MaterialsPendingCache = MaterialsPendingCache, &InObjectData, InShaderProfile](TNotNull<UMaterialInterface*> InMaterial) { FMaterialKey MaterialKey; MaterialKey.Material = InMaterial; MaterialKey.ShaderProfile = InShaderProfile; FMaterialData& MaterialData = MaterialsPendingCache.FindOrAdd(MaterialKey); MaterialData.Material = InMaterial; InObjectData.IncompleteMaterialKeys.Add(MaterialKey); };
556 Объявляет — FMaterialBridgeReadSlotOptions ReadSlotOptions;
557 Записывает в ReadSlotOptions.bTrySkipWaitOnContainerCompletion значение true
558 Вызывает ReadSlotOptions.OnContainerPendingCompletion.BindLambda([&InObjectData](const FMaterialBridgeReadSlotContext& InContext)->EControlFlow { if (const UObject* Container = InContext.MaterialContainer.GetPtr<const UObject>()) { InObjectData.PendingSubobjects.Add(Container); } else { ensureMsgf(0, TEXT("Container of type '%s' not supported for deferring material gather"), *GetNameSafe(InContext.MaterialContainer.GetStruct())); } return EControlFlow::Continue; })
572 Вызывает MaterialBridge->AccessSlots(FMaterialBridgeReadSlotContext(InObject), [&AddIncompleteMaterial](const FMaterialBridgeReadSlotContext& InContext, const FMaterialBridgeReadSlot& InSlot)->EControlFlow { UMaterialInterface* const SlotMaterial = InSlot.GetMaterial(); if (!SlotMaterial) { return EControlFlow::Continue; } UMaterial* const Material = SlotMaterial->GetMaterial(); // Add interface's material if it is different from the interface if (Material && Material != SlotMaterial && !Material->IsComplete()) { AddIncompleteMaterial(Material); } if (!SlotMaterial->IsComplete()) { AddIncompleteMaterial(SlotMaterial); } return EControlFlow::Continue; } , ReadSlotOptions)
596 Возвращает true
```

<a id="sym-834435"></a>

## UE::Ava::FMaterialCacheHelper::GatherMaterialData::__anon94f5784e0602

Plugins/VirtualProduction/Avalanche/Source/AvalancheMaterial/Private/MaterialCache/AvaMaterialCacheHelper.cpp, строка 545 · function

```
UE::Ava::FMaterialCacheHelper::GatherMaterialData::__anon94f5784e0602(TNotNull<UMaterialInterface*> InMaterial)
```

Лямбда AST · строки 545–553

```
544 Захват лямбды — [&MaterialsPendingCache = MaterialsPendingCache, &InObjectData, InShaderProfile]
546 Объявляет — FMaterialKey MaterialKey;
547 Записывает в MaterialKey.Material значение InMaterial
548 Записывает в MaterialKey.ShaderProfile значение InShaderProfile
550 Объявляет — FMaterialData& MaterialData = MaterialsPendingCache.FindOrAdd(MaterialKey);
551 Записывает в MaterialData.Material значение InMaterial
552 Вызывает InObjectData.IncompleteMaterialKeys.Add(MaterialKey)
```

<a id="sym-834436"></a>

## UE::Ava::FMaterialCacheHelper::GatherMaterialData::__anon94f5784e0702

Plugins/VirtualProduction/Avalanche/Source/AvalancheMaterial/Private/MaterialCache/AvaMaterialCacheHelper.cpp, строка 559 · function

```
EControlFlow UE::Ava::FMaterialCacheHelper::GatherMaterialData::__anon94f5784e0702(const FMaterialBridgeReadSlotContext& InContext)
```

Лямбда AST · строки 559–569

```
558 Захват лямбды — [&InObjectData]
560 Если (const UObject* Container = InContext.MaterialContainer.GetPtr<const UObject>())
562   Вызывает InObjectData.PendingSubobjects.Add(Container)
564 Иначе
566   Вызывает ensureMsgf(0, TEXT("Container of type '%s' not supported for deferring material gather"), *GetNameSafe(InContext.MaterialContainer.GetStruct()))
568 Возвращает EControlFlow::Continue
```

<a id="sym-834437"></a>

## UE::Ava::FMaterialCacheHelper::GatherMaterialData::__anon94f5784e0802

Plugins/VirtualProduction/Avalanche/Source/AvalancheMaterial/Private/MaterialCache/AvaMaterialCacheHelper.cpp, строка 574 · function

```
EControlFlow UE::Ava::FMaterialCacheHelper::GatherMaterialData::__anon94f5784e0802(const FMaterialBridgeReadSlotContext& InContext, const FMaterialBridgeReadSlot& InSlot)
```

Лямбда AST · строки 574–593

```
573 Захват лямбды — [&AddIncompleteMaterial]
575 Объявляет — UMaterialInterface* const SlotMaterial = InSlot.GetMaterial();
576 Если (!SlotMaterial)
578   Возвращает EControlFlow::Continue
581 Объявляет — UMaterial* const Material = SlotMaterial->GetMaterial();
584 Если (Material && Material != SlotMaterial && !Material->IsComplete())
586   Вызывает AddIncompleteMaterial(Material)
588 Если (!SlotMaterial->IsComplete())
590   Вызывает AddIncompleteMaterial(SlotMaterial)
592 Возвращает EControlFlow::Continue
```

<a id="sym-834438"></a>

## UE::Ava::Private::MakeDefaultShaderCombinations

Plugins/VirtualProduction/Avalanche/Source/AvalancheMaterial/Private/MaterialCache/AvaMaterialCacheSettings.cpp, строка 15 · function

```
TArray<FAvaShaderCombination> UE::Ava::Private::MakeDefaultShaderCombinations()
```

AST · строки 15–75

```
18 Объявляет — const FName LocalVertexFactory = TEXT("FLocalVertexFactory");
19 Объявляет — const FName NiagaraMeshVertexFactory = TEXT("FNiagaraMeshVertexFactory");
22 Объявляет — const FName StandardVelocityPipeline = TEXT("StandardVelocityPipeline");
23 Объявляет — const FName DepthPipeline = TEXT("DepthPipeline");
26 Объявляет — const FName BasePassVS = TEXT("TBasePassVSFNoLightMapPolicy");
27 Объявляет — const FName BasePassPS = TEXT("TBasePassPSFNoLightMapPolicy");
28 Объявляет — const FName NiagaraShader = TEXT("FNiagaraShader");
29 Объявляет — const FName MaterialCHS = TEXT("TMaterialCHSFNoLightMapPolicyFAnyHitShader");
30 Объявляет — const FName LumenCardVS = TEXT("FLumenCardVS");
31 Объявляет — const FName LumenCardPS = TEXT("FLumenCardPS");
32 Объявляет — const FName VelocityVS = TEXT("TVelocityVS<EVelocityPassMode::Velocity_Standard>");
33 Объявляет — const FName VelocityPS = TEXT("TVelocityPS<EVelocityPassMode::Velocity_Standard>");
34 Объявляет — const FName DepthOnlyVS = TEXT("TDepthOnlyVS<false>");
35 Объявляет — const FName DepthOnlyPS = TEXT("FDepthOnlyPS");
36 Объявляет — const FName ShadowDepthVS = TEXT("TShadowDepthVSCombined");
37 Объявляет — const FName ShadowDepthPS = TEXT("TShadowDepthPSCombined");
39 Возвращает { FAvaShaderCombination(LocalVertexFactory, { StandardVelocityPipeline, DepthPipeline, }, { BasePassVS, BasePassPS, NiagaraShader, MaterialCHS, LumenCardVS, LumenCardPS, VelocityVS, VelocityPS, DepthOnlyVS, DepthOnlyPS, ShadowDepthVS, ShadowDepthPS, } ), FAvaShaderCombination(NiagaraMeshVertexFactory, { StandardVelocityPipeline }, { BasePassVS, BasePassPS, ShadowDepthVS, ShadowDepthPS, VelocityVS, VelocityPS, } ) }
```

<a id="sym-834439"></a>

## UAvaMaterialCacheSettings::UAvaMaterialCacheSettings

Plugins/VirtualProduction/Avalanche/Source/AvalancheMaterial/Private/MaterialCache/AvaMaterialCacheSettings.cpp, строка 79 · function

```
UAvaMaterialCacheSettings::UAvaMaterialCacheSettings()
```

AST · строки 79–87

```
81 Записывает в RealtimeProfile значение UAvaMaterialCacheSettings::DefaultRealtimeProfile
82 Записывает в OfflineProfile значение UAvaMaterialCacheSettings::DefaultOfflineProfile
84 Записывает в CategoryName значение TEXT("Motion Design")
85 Записывает в SectionName значение TEXT("Material Cache")
86 Вызывает RegisterDefaultShaderProfile()
```

<a id="sym-834440"></a>

## UAvaMaterialCacheSettings::FindResolvedShaderProfile

Plugins/VirtualProduction/Avalanche/Source/AvalancheMaterial/Private/MaterialCache/AvaMaterialCacheSettings.cpp, строка 89 · function

```
const UE::Ava::FResolvedShaderProfile * UAvaMaterialCacheSettings::FindResolvedShaderProfile(FName InProfileName) const
```

Возвращает результат ResolvedShaderProfiles.Find с аргументами InProfileName. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 89–92

```
91 Возвращает ResolvedShaderProfiles.Find(InProfileName)
```

<a id="sym-834441"></a>

## UAvaMaterialCacheSettings::PostInitProperties

Plugins/VirtualProduction/Avalanche/Source/AvalancheMaterial/Private/MaterialCache/AvaMaterialCacheSettings.cpp, строка 94 · function

```
void UAvaMaterialCacheSettings::PostInitProperties()
```

AST · строки 94–98

```
96 Вызывает Super::PostInitProperties()
97 Вызывает ResolveShaderProfiles()
```

<a id="sym-834442"></a>

## UAvaMaterialCacheSettings::PostReloadConfig

Plugins/VirtualProduction/Avalanche/Source/AvalancheMaterial/Private/MaterialCache/AvaMaterialCacheSettings.cpp, строка 100 · function

```
void UAvaMaterialCacheSettings::PostReloadConfig(FProperty * InPropertyThatWasLoaded)
```

AST · строки 100–104

```
102 Вызывает Super::PostReloadConfig(InPropertyThatWasLoaded)
103 Вызывает ResolveShaderProfiles()
```

<a id="sym-834443"></a>

## UAvaMaterialCacheSettings::PostEditChangeProperty

Plugins/VirtualProduction/Avalanche/Source/AvalancheMaterial/Private/MaterialCache/AvaMaterialCacheSettings.cpp, строка 107 · function

```
void UAvaMaterialCacheSettings::PostEditChangeProperty(FPropertyChangedEvent & InPropertyChangedEvent)
```

AST · строки 107–115

```
109 Вызывает Super::PostEditChangeProperty(InPropertyChangedEvent)
111 Если (InPropertyChangedEvent.GetMemberPropertyName() == GET_MEMBER_NAME_CHECKED(UAvaMaterialCacheSettings, ShaderProfiles))
113   Вызывает ResolveShaderProfiles()
```

<a id="sym-834444"></a>

## UAvaMaterialCacheSettings::RegisterDefaultShaderProfile

Plugins/VirtualProduction/Avalanche/Source/AvalancheMaterial/Private/MaterialCache/AvaMaterialCacheSettings.cpp, строка 118 · function

```
void UAvaMaterialCacheSettings::RegisterDefaultShaderProfile()
```

AST · строки 118–135

```
120 Объявляет — const TArray<FAvaShaderCombination> DefaultShaderCombinations = UE::Ava::Private::MakeDefaultShaderCombinations();
122 Вызывает ShaderProfiles.Add( { .ProfileName = UAvaMaterialCacheSettings::DefaultRealtimeProfile, .ProfileType = EAvaShaderProfileType::Specific, .ShaderCombinations = DefaultShaderCombinations, })
129 Вызывает ShaderProfiles.Add( { .ProfileName = UAvaMaterialCacheSettings::DefaultOfflineProfile, .ProfileType = EAvaShaderProfileType::Specific, .ShaderCombinations = DefaultShaderCombinations, })
```

<a id="sym-834445"></a>

## UAvaMaterialCacheSettings::ResolveShaderProfiles

Plugins/VirtualProduction/Avalanche/Source/AvalancheMaterial/Private/MaterialCache/AvaMaterialCacheSettings.cpp, строка 137 · function

```
void UAvaMaterialCacheSettings::ResolveShaderProfiles()
```

AST · строки 137–148

```
139 Вызывает UE_LOGF(LogAvaMaterialCache, Verbose, "Resolving Shader Profiles")
141 Вызывает ResolvedShaderProfiles.Empty(ShaderProfiles.Num())
143 Объявляет — TMap<FName, FHashedName> HashedNames;
144 Перебор — for (const FAvaShaderProfile& ShaderProfile : ShaderProfiles)
146   Вызывает ResolveShaderProfile(ShaderProfile, HashedNames)
```

<a id="sym-834446"></a>

## UAvaMaterialCacheSettings::ResolveShaderProfile

Plugins/VirtualProduction/Avalanche/Source/AvalancheMaterial/Private/MaterialCache/AvaMaterialCacheSettings.cpp, строка 150 · function

```
void UAvaMaterialCacheSettings::ResolveShaderProfile(const FAvaShaderProfile & InShaderProfile,TMap<FName,FHashedName> & InOutHashedNames)
```

AST · строки 150–225

```
152 Если (ResolvedShaderProfiles.Contains(InShaderProfile.ProfileName))
154   Вызывает UE_LOGF(LogAvaMaterialCache, Verbose, "Shader Profile '%ls' already exists. New entry will be ignored.", *InShaderProfile.ProfileName.ToString())
155   Завершает вызов без значения
158 Объявляет — UE::Ava::FResolvedShaderProfile& ResolvedShaderProfile = ResolvedShaderProfiles.Add(InShaderProfile.ProfileName);
159 Записывает в ResolvedShaderProfile.ProfileType значение InShaderProfile.ProfileType
162 Объявляет — auto GetHashedName = [&InOutHashedNames](FName InName) { if (const FHashedName* HashedName = InOutHashedNames.Find(InName)) { return *HashedName; } return InOutHashedNames.Add(InName, InName); };
171 Объявляет — int32 ReserveCount = 0;
172 Перебор — for (const FAvaShaderCombination& ShaderCombination : InShaderProfile.ShaderCombinations)
174   Обновляет ReserveCount операцией += с ShaderCombination.PipelineTypes.Num()
175   Обновляет ReserveCount операцией += с ShaderCombination.ShaderTypes.Num()
179 Вызывает ResolvedShaderProfile.VertexFactoryTypes.Reserve(ReserveCount)
180 Вызывает ResolvedShaderProfile.PipelineTypes.Reserve(ReserveCount)
181 Вызывает ResolvedShaderProfile.ShaderTypes.Reserve(ReserveCount)
183 Перебор — for (const FAvaShaderCombination& ShaderCombination : InShaderProfile.ShaderCombinations)
185   Объявляет — const FVertexFactoryType* const VertexFactoryType = FVertexFactoryType::GetVFByName(GetHashedName(ShaderCombination.VertexFactoryType));
186   Если (!VertexFactoryType)
188     Вызывает UE_LOGF(LogAvaMaterialCache, Verbose, "Invalid Shader Config. Vertex Factory Type '%ls' was not found", *ShaderCombination.VertexFactoryType.ToString())
189     Переходит к следующей итерации — continue;
192   Перебор — for (FName PipelineTypeName : ShaderCombination.PipelineTypes)
194     Объявляет — const FShaderPipelineType* PipelineType = FShaderPipelineType::GetShaderPipelineTypeByName(GetHashedName(PipelineTypeName));
195     Если (!PipelineType)
197       Вызывает UE_LOGF(LogAvaMaterialCache, Verbose, "Invalid Shader Config. Pipeline Type '%ls' was found", *PipelineTypeName.ToString())
198       Переходит к следующей итерации — continue;
201     Вызывает ResolvedShaderProfile.VertexFactoryTypes.Add(VertexFactoryType)
202     Вызывает ResolvedShaderProfile.PipelineTypes.Add(PipelineType)
203     Вызывает ResolvedShaderProfile.ShaderTypes.Add(nullptr)
206   Перебор — for (FName ShaderTypeName : ShaderCombination.ShaderTypes)
208     Объявляет — const FShaderType* ShaderType = FindShaderTypeByName(GetHashedName(ShaderTypeName));
209     Если (!ShaderType)
211       Вызывает UE_LOGF(LogAvaMaterialCache, Verbose, "Invalid Shader Config. Shader Type '%ls' was not found", *ShaderTypeName.ToString())
212       Переходит к следующей итерации — continue;
215     Вызывает ResolvedShaderProfile.VertexFactoryTypes.Add(VertexFactoryType)
216     Вызывает ResolvedShaderProfile.PipelineTypes.Add(nullptr)
217     Вызывает ResolvedShaderProfile.ShaderTypes.Add(ShaderType)
221 Вызывает ensureMsgf(ResolvedShaderProfile.VertexFactoryTypes.Num() == ResolvedShaderProfile.PipelineTypes.Num() && ResolvedShaderProfile.VertexFactoryTypes.Num() == ResolvedShaderProfile.ShaderTypes.Num() , TEXT("Resolved Shader Profile '%s' unexpectedly has mismatched number of types.") , *InShaderProfile.ProfileName.ToString())
```

<a id="sym-834447"></a>

## UAvaMaterialCacheSettings::ResolveShaderProfile::__anonb801aeff0102

Plugins/VirtualProduction/Avalanche/Source/AvalancheMaterial/Private/MaterialCache/AvaMaterialCacheSettings.cpp, строка 163 · function

```
UAvaMaterialCacheSettings::ResolveShaderProfile::__anonb801aeff0102(FName InName)
```

Лямбда AST · строки 163–169

```
162 Захват лямбды — [&InOutHashedNames]
164 Если (const FHashedName* HashedName = InOutHashedNames.Find(InName))
166   Возвращает *HashedName
168 Возвращает InOutHashedNames.Add(InName, InName)
```

<a id="sym-834448"></a>

## UE::Ava::FMaterialBridge::~FMaterialBridge

Plugins/VirtualProduction/Avalanche/Source/AvalancheMaterial/Public/MaterialBridge/AvaMaterialBridge.h, строка 73 · prototype

```
UE::Ava::FMaterialBridge::~FMaterialBridge()
```

Явное объявление · строки 73–73

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-834449"></a>

## UE::Ava::FMaterialBridge::Initialize

Plugins/VirtualProduction/Avalanche/Source/AvalancheMaterial/Public/MaterialBridge/AvaMaterialBridge.h, строка 76 · prototype

```
void UE::Ava::FMaterialBridge::Initialize(uint32 InPriority)
```

[Разбор связанной реализации](symbols-0835.md#sym-834344)

Комментарий исходника

```
Initializes the bridge for use
```

<a id="sym-834450"></a>

## UE::Ava::FMaterialBridge::GetBridgedType

Plugins/VirtualProduction/Avalanche/Source/AvalancheMaterial/Public/MaterialBridge/AvaMaterialBridge.h, строка 79 · prototype

```
UE_API const UStruct * UE::Ava::FMaterialBridge::GetBridgedType() const
```

[Разбор связанной реализации](symbols-0835.md#sym-834345)

Комментарий исходника

```
Retrieves the type that this bridge supports
```

<a id="sym-834451"></a>

## UE::Ava::FMaterialBridge::GetPriority

Plugins/VirtualProduction/Avalanche/Source/AvalancheMaterial/Public/MaterialBridge/AvaMaterialBridge.h, строка 82 · prototype

```
uint32 UE::Ava::FMaterialBridge::GetPriority() const
```

[Разбор связанной реализации](symbols-0835.md#sym-834346)

Комментарий исходника

```
Get the priority of this bridge in relation to other bridges of the same bridged type
```

<a id="sym-834452"></a>

## UE::Ava::FMaterialBridge::IsMaterialContainerSupported

Plugins/VirtualProduction/Avalanche/Source/AvalancheMaterial/Public/MaterialBridge/AvaMaterialBridge.h, строка 89 · prototype

```
UE_API bool UE::Ava::FMaterialBridge::IsMaterialContainerSupported(FConstDataView InMaterialContainer) const
```

[Разбор связанной реализации](symbols-0835.md#sym-834347)

Комментарий исходника

```
Whether this Material Bridge supports the given Material Container.
@param InMaterialContainer a valid material container of the supported type of this material bridge.
@return true if this material bridge supports the container, false otherwise.
```

<a id="sym-834453"></a>

## UE::Ava::FMaterialBridge::AccessSlots

Plugins/VirtualProduction/Avalanche/Source/AvalancheMaterial/Public/MaterialBridge/AvaMaterialBridge.h, строка 98 · prototype

```
UE_API EControlFlow UE::Ava::FMaterialBridge::AccessSlots(const FReadSlotContext & InContext,TFunctionRef<EControlFlow (const FReadSlotContext &,const FReadSlot &)> InFunc,const FReadSlotOptions & InOptions) const
```

[Разбор связанной реализации](symbols-0835.md#sym-834348)

Комментарий исходника

```
Access the found material slots in the given context for read.
@param InContext the current context to access materials
@param InFunc function to call for each material slot accessed.
@param InOptions access options. see FMaterialBridgeReadSlotAccessOptions
@return the iteration result of AccessSlots.
```

<a id="sym-834454"></a>

## UE::Ava::FMaterialBridge::AccessSlots

Plugins/VirtualProduction/Avalanche/Source/AvalancheMaterial/Public/MaterialBridge/AvaMaterialBridge.h, строка 107 · prototype

```
UE_API EControlFlow UE::Ava::FMaterialBridge::AccessSlots(const FWriteSlotContext & InContext,TFunctionRef<EControlFlow (const FWriteSlotContext &,FWriteSlot &)> InFunc,const FWriteSlotOptions & InOptions) const
```

[Разбор связанной реализации](symbols-0835.md#sym-834349)

Комментарий исходника

```
Access the found material slots in the given context for write.
@param InContext the current context to access materials.
@param InFunc function to call for each material slot accessed.
@param InOptions access options. see FMaterialBridgeWriteSlotAccessOptions
@return the iteration result of AccessSlots.
```

<a id="sym-834455"></a>

## UE::Ava::FMaterialBridge::CanCreateContainerState

Plugins/VirtualProduction/Avalanche/Source/AvalancheMaterial/Public/MaterialBridge/AvaMaterialBridge.h, строка 110 · prototype

```
UE_API bool UE::Ava::FMaterialBridge::CanCreateContainerState() const
```

[Разбор связанной реализации](symbols-0835.md#sym-834350)

Комментарий исходника

```
Returns whether this material bridge supports container states
```

<a id="sym-834456"></a>

## UE::Ava::FMaterialBridge::CreateContainerState

Plugins/VirtualProduction/Avalanche/Source/AvalancheMaterial/Public/MaterialBridge/AvaMaterialBridge.h, строка 113 · prototype

```
UE_API TInstancedStruct<FAvaMaterialContainerState> UE::Ava::FMaterialBridge::CreateContainerState() const
```

[Разбор связанной реализации](symbols-0835.md#sym-834351)

Комментарий исходника

```
Creates a material container state instance that can be used for this material bridge
```

<a id="sym-834457"></a>

## UE::Ava::FMaterialBridge::ApplyState

Plugins/VirtualProduction/Avalanche/Source/AvalancheMaterial/Public/MaterialBridge/AvaMaterialBridge.h, строка 122 · prototype

```
UE_API bool UE::Ava::FMaterialBridge::ApplyState(const FApplyStateContext & InContext,TConstStructView<FAvaMaterialContainerState> InContainerState,const FApplyStateOptions & InOptions) const
```

[Разбор связанной реализации](symbols-0835.md#sym-834352)

Комментарий исходника

```
Applies the material container state to the context object.
@param InContext context used when applying the container state. see FMaterialBridgeApplyStateContext
@param InContainerState const view of the container state. Required to match the container state type of this bridge.
@param InOptions additional options to how apply should take place. see FMaterialBridgeApplyStateOptions
@return true if the container state was valid and was processed
```

<a id="sym-834458"></a>

## UE::Ava::FMaterialBridge::StoreState

Plugins/VirtualProduction/Avalanche/Source/AvalancheMaterial/Public/MaterialBridge/AvaMaterialBridge.h, строка 132 · prototype

```
UE_API bool UE::Ava::FMaterialBridge::StoreState(const FStoreStateContext & InContext,TNotNull<TInstancedStruct<FAvaMaterialContainerState> * > InOutContainerState,const FStoreStateOptions & InOptions) const
```

[Разбор связанной реализации](symbols-0835.md#sym-834353)

Комментарий исходника

```
Stores the state of the context object in the material container state
This overload initializes the container state if it is invalid.
@param InContext context used when storing the container state. see FMaterialBridgeStoreStateContext
@param InOutContainerState the instanced struct where the container state will be stored
@param InOptions additional options to how store should take place. see FMaterialBridgeStoreStateOptions
@return true if the container state was valid (or initialized to valid) and was processed
```

<a id="sym-834459"></a>

## UE::Ava::FMaterialBridge::StoreState

Plugins/VirtualProduction/Avalanche/Source/AvalancheMaterial/Public/MaterialBridge/AvaMaterialBridge.h, строка 141 · prototype

```
UE_API bool UE::Ava::FMaterialBridge::StoreState(const FStoreStateContext & InContext,TStructView<FAvaMaterialContainerState> InContainerState,const FStoreStateOptions & InOptions) const
```

[Разбор связанной реализации](symbols-0835.md#sym-834354)

Комментарий исходника

```
Stores the state of the context object in the material container state
@param InContext context used when storing the container state. see FMaterialBridgeStoreStateContext
@param InContainerState the container state to store to. Required to match the container state type of this bridge.
@param InOptions additional options to how store should take place. see FMaterialBridgeStoreStateOptions
@return true if the container state was valid and was processed
```

<a id="sym-834460"></a>

## UE::Ava::FMaterialBridge::OnGetBridgedType

Plugins/VirtualProduction/Avalanche/Source/AvalancheMaterial/Public/MaterialBridge/AvaMaterialBridge.h, строка 145 · prototype

```
const UStruct * UE::Ava::FMaterialBridge::OnGetBridgedType() const
```

Явное объявление · строки 145–145

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-834461"></a>

## UE::Ava::FMaterialBridge::OnIsMaterialContainerSupported

Plugins/VirtualProduction/Avalanche/Source/AvalancheMaterial/Public/MaterialBridge/AvaMaterialBridge.h, строка 148 · function

```
bool UE::Ava::FMaterialBridge::OnIsMaterialContainerSupported(FConstDataView InMaterialContainer) const
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 148–151

```
150 Возвращает true
```

<a id="sym-834462"></a>

## UE::Ava::FMaterialBridge::OnAccessSlots

Plugins/VirtualProduction/Avalanche/Source/AvalancheMaterial/Public/MaterialBridge/AvaMaterialBridge.h, строка 154 · function

```
EControlFlow UE::Ava::FMaterialBridge::OnAccessSlots(const FReadSlotContext & InContext,TFunctionRef<EControlFlow (const FReadSlotContext &,const FReadSlot &)> InFunc,const FReadSlotOptions & InOptions) const
```

AST · строки 154–157

```
156 Возвращает EControlFlow::Continue
```

<a id="sym-834463"></a>

## UE::Ava::FMaterialBridge::OnAccessSlots

Plugins/VirtualProduction/Avalanche/Source/AvalancheMaterial/Public/MaterialBridge/AvaMaterialBridge.h, строка 160 · function

```
EControlFlow UE::Ava::FMaterialBridge::OnAccessSlots(const FWriteSlotContext & InContext,TFunctionRef<EControlFlow (const FWriteSlotContext &,FWriteSlot &)> InFunc,const FWriteSlotOptions & InOptions) const
```

AST · строки 160–163

```
162 Возвращает EControlFlow::Continue
```

<a id="sym-834464"></a>

## UE::Ava::FMaterialBridge::OnGetContainerStateType

Plugins/VirtualProduction/Avalanche/Source/AvalancheMaterial/Public/MaterialBridge/AvaMaterialBridge.h, строка 166 · function

```
TSubScriptStructOf<FAvaMaterialContainerState> UE::Ava::FMaterialBridge::OnGetContainerStateType() const
```

AST · строки 166–169

```
168 Возвращает TSubScriptStructOf<FAvaMaterialContainerState>()
```

<a id="sym-834465"></a>

## UE::Ava::FMaterialBridge::OnApplyState

Plugins/VirtualProduction/Avalanche/Source/AvalancheMaterial/Public/MaterialBridge/AvaMaterialBridge.h, строка 172 · function

```
void UE::Ava::FMaterialBridge::OnApplyState(const FApplyStateContext & InContext,TConstStructView<FAvaMaterialContainerState> InContainerState,const FApplyStateOptions & InOptions) const
```

AST · строки 172–174

```
173 Пустое тело функции.
```

<a id="sym-834466"></a>

## UE::Ava::FMaterialBridge::OnStoreState

Plugins/VirtualProduction/Avalanche/Source/AvalancheMaterial/Public/MaterialBridge/AvaMaterialBridge.h, строка 177 · function

```
void UE::Ava::FMaterialBridge::OnStoreState(const FStoreStateContext & InContext,TStructView<FAvaMaterialContainerState> InContainerState,const FStoreStateOptions & InOptions) const
```

AST · строки 177–179

```
178 Пустое тело функции.
```

<a id="sym-834467"></a>

## DECLARE_LOG_CATEGORY_EXTERN

Plugins/VirtualProduction/Avalanche/Source/AvalancheMaterial/Public/MaterialBridge/AvaMaterialBridgeLog.h, строка 7 · prototype

```
DECLARE_LOG_CATEGORY_EXTERN(LogAvaMaterialBridge,Log,All)
```

[Одноимённые определения макроса](macros.md#macro-328)

<a id="sym-834468"></a>

## UE::Ava::FMaterialBridgeRegistry::Get

Plugins/VirtualProduction/Avalanche/Source/AvalancheMaterial/Public/MaterialBridge/AvaMaterialBridgeRegistry.h, строка 25 · prototype

```
UE_API const FMaterialBridgeRegistry & UE::Ava::FMaterialBridgeRegistry::Get()
```

[Разбор связанной реализации](symbols-0835.md#sym-834355)

<a id="sym-834469"></a>

## UE::Ava::FMaterialBridgeRegistry::GetMutable

Plugins/VirtualProduction/Avalanche/Source/AvalancheMaterial/Public/MaterialBridge/AvaMaterialBridgeRegistry.h, строка 26 · prototype

```
UE_API FMaterialBridgeRegistry & UE::Ava::FMaterialBridgeRegistry::GetMutable()
```

[Разбор связанной реализации](symbols-0835.md#sym-834356)

<a id="sym-834470"></a>

## UE::Ava::FMaterialBridgeRegistry::Register

Plugins/VirtualProduction/Avalanche/Source/AvalancheMaterial/Public/MaterialBridge/AvaMaterialBridgeRegistry.h, строка 29 · function

```
requires (UE::CDerivedFrom<InMaterialBridgeType,UE::Ava::FMaterialBridge>)void UE::Ava::FMaterialBridgeRegistry::Register(uint32 InPriority,InArgTypes &&...InArgs)
```

AST · строки 29–32

```
31 Вызывает this->RegisterInternal(MakeUnique<InMaterialBridgeType>(InArgs...), InPriority)
```

<a id="sym-834471"></a>

## UE::Ava::FMaterialBridgeRegistry::GetMaterialBridge

Plugins/VirtualProduction/Avalanche/Source/AvalancheMaterial/Public/MaterialBridge/AvaMaterialBridgeRegistry.h, строка 35 · prototype

```
UE_API const FMaterialBridge * UE::Ava::FMaterialBridgeRegistry::GetMaterialBridge(FConstDataView InMaterialContainer) const
```

[Разбор связанной реализации](symbols-0835.md#sym-834357)

Комментарий исходника

```
Tries to find the most relevant material bridge for a given material container, returning a null if object is invalid, or if a relevant material bridge was not found.
```

<a id="sym-834472"></a>

## UE::Ava::FMaterialBridgeRegistry::RegisterInternal

Plugins/VirtualProduction/Avalanche/Source/AvalancheMaterial/Public/MaterialBridge/AvaMaterialBridgeRegistry.h, строка 39 · prototype

```
UE_API void UE::Ava::FMaterialBridgeRegistry::RegisterInternal(TUniquePtr<UE::Ava::FMaterialBridge> && InMaterialBridge,uint32 InPriority)
```

[Разбор связанной реализации](symbols-0835.md#sym-834358)

Комментарий исходника

```
Initializes the material bridge and adds it to this registry
```

<a id="sym-834473"></a>

## FAvaActorMaterialContainerStateComponent::SetComponent

Plugins/VirtualProduction/Avalanche/Source/AvalancheMaterial/Public/MaterialBridge/Common/AvaActorMaterialBridge.h, строка 20 · prototype

```
UE_API void FAvaActorMaterialContainerStateComponent::SetComponent(UActorComponent * InComponent)
```

[Разбор связанной реализации](symbols-0835.md#sym-834362)

Комментарий исходника

```
Sets the main component of this material container state
```

<a id="sym-834474"></a>

## FAvaActorMaterialContainerStateComponent::ResolveComponent

Plugins/VirtualProduction/Avalanche/Source/AvalancheMaterial/Public/MaterialBridge/Common/AvaActorMaterialBridge.h, строка 23 · prototype

```
UE_API UActorComponent * FAvaActorMaterialContainerStateComponent::ResolveComponent(const AActor * InActor) const
```

[Разбор связанной реализации](symbols-0835.md#sym-834363)

Комментарий исходника

```
Tries to resolve component by first resolving the weak ptr, or else using the component path and the given actor
```

<a id="sym-834475"></a>

## UE::Ava::FActorMaterialBridge::OnGetBridgedType

Plugins/VirtualProduction/Avalanche/Source/AvalancheMaterial/Public/MaterialBridge/Common/AvaActorMaterialBridge.h, строка 59 · prototype

```
UE_API const UStruct * UE::Ava::FActorMaterialBridge::OnGetBridgedType() const
```

[Разбор связанной реализации](symbols-0835.md#sym-834364)

Комментарий исходника

```
~ Begin FMaterialBridge
```

<a id="sym-834476"></a>

## UE::Ava::FActorMaterialBridge::OnAccessSlots

Plugins/VirtualProduction/Avalanche/Source/AvalancheMaterial/Public/MaterialBridge/Common/AvaActorMaterialBridge.h, строка 60 · prototype

```
UE_API EControlFlow UE::Ava::FActorMaterialBridge::OnAccessSlots(const FReadSlotContext & InContext,TFunctionRef<EControlFlow (const FReadSlotContext &,const FReadSlot &)> InFunc,const FReadSlotOptions & InOptions) const
```

[Разбор связанной реализации](symbols-0835.md#sym-834365)

<a id="sym-834477"></a>

## UE::Ava::FActorMaterialBridge::OnAccessSlots

Plugins/VirtualProduction/Avalanche/Source/AvalancheMaterial/Public/MaterialBridge/Common/AvaActorMaterialBridge.h, строка 61 · prototype

```
UE_API EControlFlow UE::Ava::FActorMaterialBridge::OnAccessSlots(const FWriteSlotContext & InContext,TFunctionRef<EControlFlow (const FWriteSlotContext &,FWriteSlot &)> InFunc,const FWriteSlotOptions & InOptions) const
```

[Разбор связанной реализации](symbols-0835.md#sym-834367)

<a id="sym-834478"></a>

## UE::Ava::FActorMaterialBridge::OnGetContainerStateType

Plugins/VirtualProduction/Avalanche/Source/AvalancheMaterial/Public/MaterialBridge/Common/AvaActorMaterialBridge.h, строка 62 · prototype

```
UE_API TSubScriptStructOf<FAvaMaterialContainerState> UE::Ava::FActorMaterialBridge::OnGetContainerStateType() const
```

[Разбор связанной реализации](symbols-0835.md#sym-834369)

<a id="sym-834479"></a>

## UE::Ava::FActorMaterialBridge::OnApplyState

Plugins/VirtualProduction/Avalanche/Source/AvalancheMaterial/Public/MaterialBridge/Common/AvaActorMaterialBridge.h, строка 63 · prototype

```
UE_API void UE::Ava::FActorMaterialBridge::OnApplyState(const FApplyStateContext & InContext,TConstStructView<FAvaMaterialContainerState> InContainerState,const FApplyStateOptions & InOptions) const
```

[Разбор связанной реализации](symbols-0835.md#sym-834370)

<a id="sym-834480"></a>

## UE::Ava::FActorMaterialBridge::OnStoreState

Plugins/VirtualProduction/Avalanche/Source/AvalancheMaterial/Public/MaterialBridge/Common/AvaActorMaterialBridge.h, строка 64 · prototype

```
UE_API void UE::Ava::FActorMaterialBridge::OnStoreState(const FStoreStateContext & InContext,TStructView<FAvaMaterialContainerState> InContainerState,const FStoreStateOptions & InOptions) const
```

[Разбор связанной реализации](symbols-0835.md#sym-834371)

<a id="sym-834481"></a>

## UE::Ava::FDecalComponentMaterialBridge::OnGetBridgedType

Plugins/VirtualProduction/Avalanche/Source/AvalancheMaterial/Public/MaterialBridge/Common/AvaDecalComponentMaterialBridge.h, строка 35 · prototype

```
UE_API const UStruct * UE::Ava::FDecalComponentMaterialBridge::OnGetBridgedType() const
```

[Разбор связанной реализации](symbols-0835.md#sym-834373)

Комментарий исходника

```
~ Begin FMaterialBridge
```

<a id="sym-834482"></a>

## UE::Ava::FDecalComponentMaterialBridge::OnAccessSlots

Plugins/VirtualProduction/Avalanche/Source/AvalancheMaterial/Public/MaterialBridge/Common/AvaDecalComponentMaterialBridge.h, строка 36 · prototype

```
UE_API EControlFlow UE::Ava::FDecalComponentMaterialBridge::OnAccessSlots(const FReadSlotContext & InContext,TFunctionRef<EControlFlow (const FReadSlotContext &,const FReadSlot &)> InFunc,const FReadSlotOptions & InOptions) const
```

[Разбор связанной реализации](symbols-0835.md#sym-834374)

<a id="sym-834483"></a>

## UE::Ava::FDecalComponentMaterialBridge::OnAccessSlots

Plugins/VirtualProduction/Avalanche/Source/AvalancheMaterial/Public/MaterialBridge/Common/AvaDecalComponentMaterialBridge.h, строка 37 · prototype

```
UE_API EControlFlow UE::Ava::FDecalComponentMaterialBridge::OnAccessSlots(const FWriteSlotContext & InContext,TFunctionRef<EControlFlow (const FWriteSlotContext &,FWriteSlot &)> InFunc,const FWriteSlotOptions & InOptions) const
```

[Разбор связанной реализации](symbols-0835.md#sym-834375)

<a id="sym-834484"></a>

## UE::Ava::FDecalComponentMaterialBridge::OnGetContainerStateType

Plugins/VirtualProduction/Avalanche/Source/AvalancheMaterial/Public/MaterialBridge/Common/AvaDecalComponentMaterialBridge.h, строка 38 · prototype

```
UE_API TSubScriptStructOf<FAvaMaterialContainerState> UE::Ava::FDecalComponentMaterialBridge::OnGetContainerStateType() const
```

[Разбор связанной реализации](symbols-0835.md#sym-834376)

<a id="sym-834485"></a>

## UE::Ava::FDecalComponentMaterialBridge::OnApplyState

Plugins/VirtualProduction/Avalanche/Source/AvalancheMaterial/Public/MaterialBridge/Common/AvaDecalComponentMaterialBridge.h, строка 39 · prototype

```
UE_API void UE::Ava::FDecalComponentMaterialBridge::OnApplyState(const FApplyStateContext & InContext,TConstStructView<FAvaMaterialContainerState> InContainerState,const FApplyStateOptions & InOptions) const
```

[Разбор связанной реализации](symbols-0835.md#sym-834377)

<a id="sym-834486"></a>

## UE::Ava::FDecalComponentMaterialBridge::OnStoreState

Plugins/VirtualProduction/Avalanche/Source/AvalancheMaterial/Public/MaterialBridge/Common/AvaDecalComponentMaterialBridge.h, строка 40 · prototype

```
UE_API void UE::Ava::FDecalComponentMaterialBridge::OnStoreState(const FStoreStateContext & InContext,TStructView<FAvaMaterialContainerState> InContainerState,const FStoreStateOptions & InOptions) const
```

[Разбор связанной реализации](symbols-0835.md#sym-834378)

<a id="sym-834487"></a>

## UE::Ava::FLevelMaterialBridge::OnGetBridgedType

Plugins/VirtualProduction/Avalanche/Source/AvalancheMaterial/Public/MaterialBridge/Common/AvaLevelMaterialBridge.h, строка 22 · prototype

```
UE_API const UStruct * UE::Ava::FLevelMaterialBridge::OnGetBridgedType() const
```

[Разбор связанной реализации](symbols-0835.md#sym-834379)

Комментарий исходника

```
~ Begin FMaterialBridge
```

<a id="sym-834488"></a>

## UE::Ava::FLevelMaterialBridge::OnAccessSlots

Plugins/VirtualProduction/Avalanche/Source/AvalancheMaterial/Public/MaterialBridge/Common/AvaLevelMaterialBridge.h, строка 23 · prototype

```
UE_API EControlFlow UE::Ava::FLevelMaterialBridge::OnAccessSlots(const FReadSlotContext & InContext,TFunctionRef<EControlFlow (const FReadSlotContext &,const FReadSlot &)> InFunc,const FReadSlotOptions & InOptions) const
```

[Разбор связанной реализации](symbols-0835.md#sym-834380)

<a id="sym-834489"></a>

## UE::Ava::FLevelMaterialBridge::OnAccessSlots

Plugins/VirtualProduction/Avalanche/Source/AvalancheMaterial/Public/MaterialBridge/Common/AvaLevelMaterialBridge.h, строка 24 · prototype

```
UE_API EControlFlow UE::Ava::FLevelMaterialBridge::OnAccessSlots(const FWriteSlotContext & InContext,TFunctionRef<EControlFlow (const FWriteSlotContext &,FWriteSlot &)> InFunc,const FWriteSlotOptions & InOptions) const
```

[Разбор связанной реализации](symbols-0835.md#sym-834381)

<a id="sym-834490"></a>

## UE::Ava::FPrimitiveComponentMaterialBridge::OnGetBridgedType

Plugins/VirtualProduction/Avalanche/Source/AvalancheMaterial/Public/MaterialBridge/Common/AvaPrimitiveComponentMaterialBridge.h, строка 34 · prototype

```
UE_API const UStruct * UE::Ava::FPrimitiveComponentMaterialBridge::OnGetBridgedType() const
```

[Разбор связанной реализации](symbols-0835.md#sym-834382)

Комментарий исходника

```
~ Begin FMaterialBridge
```

<a id="sym-834491"></a>

## UE::Ava::FPrimitiveComponentMaterialBridge::OnAccessSlots

Plugins/VirtualProduction/Avalanche/Source/AvalancheMaterial/Public/MaterialBridge/Common/AvaPrimitiveComponentMaterialBridge.h, строка 35 · prototype

```
UE_API EControlFlow UE::Ava::FPrimitiveComponentMaterialBridge::OnAccessSlots(const FReadSlotContext & InContext,TFunctionRef<EControlFlow (const FReadSlotContext &,const FReadSlot &)> InFunc,const FReadSlotOptions & InOptions) const
```

[Разбор связанной реализации](symbols-0835.md#sym-834383)

<a id="sym-834492"></a>

## UE::Ava::FPrimitiveComponentMaterialBridge::OnAccessSlots

Plugins/VirtualProduction/Avalanche/Source/AvalancheMaterial/Public/MaterialBridge/Common/AvaPrimitiveComponentMaterialBridge.h, строка 36 · prototype

```
UE_API EControlFlow UE::Ava::FPrimitiveComponentMaterialBridge::OnAccessSlots(const FWriteSlotContext & InContext,TFunctionRef<EControlFlow (const FWriteSlotContext &,FWriteSlot &)> InFunc,const FWriteSlotOptions & InOptions) const
```

[Разбор связанной реализации](symbols-0835.md#sym-834384)

<a id="sym-834493"></a>

## UE::Ava::FPrimitiveComponentMaterialBridge::OnGetContainerStateType

Plugins/VirtualProduction/Avalanche/Source/AvalancheMaterial/Public/MaterialBridge/Common/AvaPrimitiveComponentMaterialBridge.h, строка 37 · prototype

```
UE_API TSubScriptStructOf<FAvaMaterialContainerState> UE::Ava::FPrimitiveComponentMaterialBridge::OnGetContainerStateType() const
```

[Разбор связанной реализации](symbols-0835.md#sym-834385)

<a id="sym-834494"></a>

## UE::Ava::FPrimitiveComponentMaterialBridge::OnApplyState

Plugins/VirtualProduction/Avalanche/Source/AvalancheMaterial/Public/MaterialBridge/Common/AvaPrimitiveComponentMaterialBridge.h, строка 38 · prototype

```
UE_API void UE::Ava::FPrimitiveComponentMaterialBridge::OnApplyState(const FApplyStateContext & InContext,TConstStructView<FAvaMaterialContainerState> InContainerState,const FApplyStateOptions & InOptions) const
```

[Разбор связанной реализации](symbols-0835.md#sym-834386)

<a id="sym-834495"></a>

## UE::Ava::FPrimitiveComponentMaterialBridge::OnStoreState

Plugins/VirtualProduction/Avalanche/Source/AvalancheMaterial/Public/MaterialBridge/Common/AvaPrimitiveComponentMaterialBridge.h, строка 39 · prototype

```
UE_API void UE::Ava::FPrimitiveComponentMaterialBridge::OnStoreState(const FStoreStateContext & InContext,TStructView<FAvaMaterialContainerState> InContainerState,const FStoreStateOptions & InOptions) const
```

[Разбор связанной реализации](symbols-0835.md#sym-834387)

<a id="sym-834496"></a>

## UE::Ava::FStaticMeshMaterialBridge::OnGetBridgedType

Plugins/VirtualProduction/Avalanche/Source/AvalancheMaterial/Public/MaterialBridge/Common/AvaStaticMeshMaterialBridge.h, строка 20 · prototype

```
UE_API const UStruct * UE::Ava::FStaticMeshMaterialBridge::OnGetBridgedType() const
```

[Разбор связанной реализации](symbols-0835.md#sym-834388)

Комментарий исходника

```
~ Begin FMaterialBridge
```

<a id="sym-834497"></a>

## UE::Ava::FStaticMeshMaterialBridge::OnAccessSlots

Plugins/VirtualProduction/Avalanche/Source/AvalancheMaterial/Public/MaterialBridge/Common/AvaStaticMeshMaterialBridge.h, строка 21 · prototype

```
UE_API EControlFlow UE::Ava::FStaticMeshMaterialBridge::OnAccessSlots(const FReadSlotContext & InContext,TFunctionRef<EControlFlow (const FReadSlotContext &,const FReadSlot &)> InFunc,const FReadSlotOptions & InOptions) const
```

[Разбор связанной реализации](symbols-0835.md#sym-834389)

<a id="sym-834498"></a>

## UE::Ava::FStaticMeshMaterialBridge::OnAccessSlots

Plugins/VirtualProduction/Avalanche/Source/AvalancheMaterial/Public/MaterialBridge/Common/AvaStaticMeshMaterialBridge.h, строка 22 · prototype

```
UE_API EControlFlow UE::Ava::FStaticMeshMaterialBridge::OnAccessSlots(const FWriteSlotContext & InContext,TFunctionRef<EControlFlow (const FWriteSlotContext &,FWriteSlot &)> InFunc,const FWriteSlotOptions & InOptions) const
```

[Разбор связанной реализации](symbols-0835.md#sym-834390)

<a id="sym-834499"></a>

## UE::Ava::FMaterialBridgeBaseOptions::FMaterialBridgeBaseOptions

Plugins/VirtualProduction/Avalanche/Source/AvalancheMaterial/Public/MaterialBridge/Context/AvaMaterialBridgeContext.h, строка 22 · prototype

```
UE_API UE::Ava::FMaterialBridgeBaseOptions::FMaterialBridgeBaseOptions()
```

[Разбор связанной реализации](symbols-0835.md#sym-834391)

<a id="sym-834500"></a>

## UE::Ava::TMaterialBridgeContext::TMaterialBridgeContext

Plugins/VirtualProduction/Avalanche/Source/AvalancheMaterial/Public/MaterialBridge/Context/AvaMaterialBridgeContext.h, строка 52 · prototype

```
UE::Ava::TMaterialBridgeContext::TMaterialBridgeContext()
```

Явное объявление · строки 52–52

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-834501"></a>

## UE::Ava::TMaterialBridgeContext::TMaterialBridgeContext

Plugins/VirtualProduction/Avalanche/Source/AvalancheMaterial/Public/MaterialBridge/Context/AvaMaterialBridgeContext.h, строка 54 · prototype

```
UE_API UE::Ava::TMaterialBridgeContext::TMaterialBridgeContext(FDataViewType InMaterialContainer)
```

[Разбор связанной реализации](symbols-0835.md#sym-834392)

<a id="sym-834502"></a>

## UE::Ava::TMaterialBridgeContext::TMaterialBridgeContext

Plugins/VirtualProduction/Avalanche/Source/AvalancheMaterial/Public/MaterialBridge/Context/AvaMaterialBridgeContext.h, строка 55 · prototype

```
UE_API UE::Ava::TMaterialBridgeContext::TMaterialBridgeContext(FDataViewType InMaterialContainer,TNotNull<const InContextType * > InParentContext)
```

[Разбор связанной реализации](symbols-0835.md#sym-834393)

<a id="sym-834503"></a>

## UE::Ava::TMaterialBridgeContext::TMaterialBridgeContext

Plugins/VirtualProduction/Avalanche/Source/AvalancheMaterial/Public/MaterialBridge/Context/AvaMaterialBridgeContext.h, строка 56 · prototype

```
UE_API UE::Ava::TMaterialBridgeContext::TMaterialBridgeContext(UObjectType * InMaterialContainer)
```

[Разбор связанной реализации](symbols-0835.md#sym-834394)

<a id="sym-834504"></a>

## UE::Ava::TMaterialBridgeContext::TMaterialBridgeContext

Plugins/VirtualProduction/Avalanche/Source/AvalancheMaterial/Public/MaterialBridge/Context/AvaMaterialBridgeContext.h, строка 57 · prototype

```
UE_API UE::Ava::TMaterialBridgeContext::TMaterialBridgeContext(UObjectType * InMaterialContainer,TNotNull<const InContextType * > InParentContext)
```

[Разбор связанной реализации](symbols-0835.md#sym-834395)

<a id="sym-834505"></a>

## UE::Ava::TMaterialBridgeContext::GetTopmostContext

Plugins/VirtualProduction/Avalanche/Source/AvalancheMaterial/Public/MaterialBridge/Context/AvaMaterialBridgeContext.h, строка 60 · prototype

```
UE_API const InContextType & UE::Ava::TMaterialBridgeContext::GetTopmostContext() const
```

[Разбор связанной реализации](symbols-0835.md#sym-834396)

Комментарий исходника

```
Gets the topmost slot context in the context chain
```

<a id="sym-834506"></a>

## UE::Ava::TMaterialBridgeContext::GetMaterialContainerObject

Plugins/VirtualProduction/Avalanche/Source/AvalancheMaterial/Public/MaterialBridge/Context/AvaMaterialBridgeContext.h, строка 63 · prototype

```
UE_API UObjectType * UE::Ava::TMaterialBridgeContext::GetMaterialContainerObject() const
```

[Разбор связанной реализации](symbols-0835.md#sym-834397)

Комментарий исходника

```
Gets the first material container that is a UObject
```

<a id="sym-834507"></a>

## UE::Ava::FMaterialBridgeSlot::FMaterialBridgeSlot

Plugins/VirtualProduction/Avalanche/Source/AvalancheMaterial/Public/MaterialBridge/Slot/AvaMaterialBridgeSlot.h, строка 22 · prototype

```
UE_API UE::Ava::FMaterialBridgeSlot::FMaterialBridgeSlot(UMaterialInterface * InMaterial,const FSlotId & InSlotId)
```

[Разбор связанной реализации](symbols-0835.md#sym-834398)

Комментарий исходника

```
Constructor for when a material slot is indexed
```

<a id="sym-834508"></a>

## UE::Ava::FMaterialBridgeSlot::~FMaterialBridgeSlot

Plugins/VirtualProduction/Avalanche/Source/AvalancheMaterial/Public/MaterialBridge/Slot/AvaMaterialBridgeSlot.h, строка 24 · prototype

```
UE::Ava::FMaterialBridgeSlot::~FMaterialBridgeSlot()
```

Явное объявление · строки 24–24

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-834509"></a>

## UE::Ava::FMaterialBridgeSlot::GetMaterial

Plugins/VirtualProduction/Avalanche/Source/AvalancheMaterial/Public/MaterialBridge/Slot/AvaMaterialBridgeSlot.h, строка 27 · function

```
UMaterialInterface * UE::Ava::FMaterialBridgeSlot::GetMaterial() const
```

AST · строки 27–30

```
29 Возвращает Material
```

<a id="sym-834510"></a>

## UE::Ava::FMaterialBridgeSlot::GetSlotId

Plugins/VirtualProduction/Avalanche/Source/AvalancheMaterial/Public/MaterialBridge/Slot/AvaMaterialBridgeSlot.h, строка 33 · function

```
const FSlotId & UE::Ava::FMaterialBridgeSlot::GetSlotId() const
```

Границы Ctags · строки 33–36

```
35 Возвращает SlotId
```

<a id="sym-834511"></a>

## FAvaMaterialBridgeSlotId::FAvaMaterialBridgeSlotId

Plugins/VirtualProduction/Avalanche/Source/AvalancheMaterial/Public/MaterialBridge/Slot/AvaMaterialBridgeSlotId.h, строка 15 · prototype

```
FAvaMaterialBridgeSlotId::FAvaMaterialBridgeSlotId()
```

Явное объявление · строки 15–15

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-834512"></a>

## FAvaMaterialBridgeSlotId::FAvaMaterialBridgeSlotId

Plugins/VirtualProduction/Avalanche/Source/AvalancheMaterial/Public/MaterialBridge/Slot/AvaMaterialBridgeSlotId.h, строка 18 · prototype

```
UE_API FAvaMaterialBridgeSlotId::FAvaMaterialBridgeSlotId(int32 InSlotIndex)
```

[Разбор связанной реализации](symbols-0835.md#sym-834399)

Комментарий исходника

```
Constructor for when a material slot can be identified by its index
```

<a id="sym-834513"></a>

## FAvaMaterialBridgeSlotId::FAvaMaterialBridgeSlotId

Plugins/VirtualProduction/Avalanche/Source/AvalancheMaterial/Public/MaterialBridge/Slot/AvaMaterialBridgeSlotId.h, строка 21 · prototype

```
UE_API FAvaMaterialBridgeSlotId::FAvaMaterialBridgeSlotId(FName InSlotName)
```

[Разбор связанной реализации](symbols-0835.md#sym-834400)

Комментарий исходника

```
Constructor for when a material slot can be identified by an FName
```

<a id="sym-834514"></a>

## FAvaMaterialBridgeSlotId::FAvaMaterialBridgeSlotId

Plugins/VirtualProduction/Avalanche/Source/AvalancheMaterial/Public/MaterialBridge/Slot/AvaMaterialBridgeSlotId.h, строка 24 · prototype

```
UE_API FAvaMaterialBridgeSlotId::FAvaMaterialBridgeSlotId(FName InSlotName,int32 InSlotIndex)
```

[Разбор связанной реализации](symbols-0835.md#sym-834401)

Комментарий исходника

```
Constructor for when a material slot can be identified by a name and index
```

<a id="sym-834515"></a>

## FAvaMaterialBridgeSlotId::IsValid

Plugins/VirtualProduction/Avalanche/Source/AvalancheMaterial/Public/MaterialBridge/Slot/AvaMaterialBridgeSlotId.h, строка 27 · prototype

```
UE_API bool FAvaMaterialBridgeSlotId::IsValid() const
```

[Разбор связанной реализации](symbols-0835.md#sym-834402)

Комментарий исходника

```
Whether the slot id is valid (i.e. not the defaults)
```

<a id="sym-834516"></a>

## FAvaMaterialBridgeSlotId::operator ==

Plugins/VirtualProduction/Avalanche/Source/AvalancheMaterial/Public/MaterialBridge/Slot/AvaMaterialBridgeSlotId.h, строка 29 · function

```
bool FAvaMaterialBridgeSlotId::operator ==(const FAvaMaterialBridgeSlotId & InOther) const
```

AST · строки 29–33

```
31 Возвращает Name == InOther.Name && Index == InOther.Index
```

<a id="sym-834517"></a>

## GetTypeHash

Plugins/VirtualProduction/Avalanche/Source/AvalancheMaterial/Public/MaterialBridge/Slot/AvaMaterialBridgeSlotId.h, строка 35 · function

```
uint32 GetTypeHash(const FAvaMaterialBridgeSlotId & InSlotId)
```

AST · строки 35–38

```
37 Возвращает HashCombineFast(GetTypeHash(InSlotId.Name), GetTypeHash(InSlotId.Index))
```

<a id="sym-834518"></a>

## UE::Ava::FMaterialBridgeWriteSlot::SetMaterial

Plugins/VirtualProduction/Avalanche/Source/AvalancheMaterial/Public/MaterialBridge/Slot/AvaMaterialBridgeWriteSlot.h, строка 22 · prototype

```
UE_API void UE::Ava::FMaterialBridgeWriteSlot::SetMaterial(UMaterialInterface * InMaterial)
```

[Разбор связанной реализации](symbols-0835.md#sym-834403)

Комментарий исходника

```
Sets the new material for the slot
```

<a id="sym-834519"></a>

## UE::Ava::FMaterialBridgeWriteSlot::RequestFeature

Plugins/VirtualProduction/Avalanche/Source/AvalancheMaterial/Public/MaterialBridge/Slot/AvaMaterialBridgeWriteSlot.h, строка 29 · prototype

```
UE_API bool UE::Ava::FMaterialBridgeWriteSlot::RequestFeature(TConstStructView<FAvaMaterialBridgeFeature> InFeature)
```

[Разбор связанной реализации](symbols-0835.md#sym-834404)

Комментарий исходника

```
Requests a feature for this material slot 
@param InFeature the feature to request
@return true if the feature was recognized by the slot
```

<a id="sym-834520"></a>

## UE::Ava::FMaterialBridgeWriteSlot::SetMaterialInternal

Plugins/VirtualProduction/Avalanche/Source/AvalancheMaterial/Public/MaterialBridge/Slot/AvaMaterialBridgeWriteSlot.h, строка 33 · prototype

```
UE_API void UE::Ava::FMaterialBridgeWriteSlot::SetMaterialInternal(UMaterialInterface * InMaterial)
```

[Разбор связанной реализации](symbols-0835.md#sym-834405)

Комментарий исходника

```
Sets the material property directly without calling the change notification
```

<a id="sym-834521"></a>

## UE::Ava::FMaterialBridgeWriteSlot::OnMaterialChanged

Plugins/VirtualProduction/Avalanche/Source/AvalancheMaterial/Public/MaterialBridge/Slot/AvaMaterialBridgeWriteSlot.h, строка 36 · function

```
void UE::Ava::FMaterialBridgeWriteSlot::OnMaterialChanged()
```

AST · строки 36–38

```
37 Пустое тело функции.
```

<a id="sym-834522"></a>

## UE::Ava::FMaterialBridgeWriteSlot::OnFeatureRequest

Plugins/VirtualProduction/Avalanche/Source/AvalancheMaterial/Public/MaterialBridge/Slot/AvaMaterialBridgeWriteSlot.h, строка 45 · function

```
bool UE::Ava::FMaterialBridgeWriteSlot::OnFeatureRequest(TConstStructView<FAvaMaterialBridgeFeature> InFeature)
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 45–48

```
47 Возвращает false
```

<a id="sym-834523"></a>

## UE::AvaMediaMessageUtils::GetSafeMessageSizeLimit

Plugins/VirtualProduction/Avalanche/Source/AvalancheMedia/Internal/AvaMediaMessageUtils.h, строка 14 · prototype

```
uint32 UE::AvaMediaMessageUtils::GetSafeMessageSizeLimit()
```

[Разбор связанной реализации](symbols-0835.md#sym-834711)

Комментарий исходника

```
Some of the message bus bridge have limitations to the size of the messages.
This function returns the current largest message size that can "safely" be sent
through the message bus without causing (known) issues.
```

<a id="sym-834524"></a>

## UE::AvaMediaRenderTargetUtils::CreateDefaultRenderTarget

Plugins/VirtualProduction/Avalanche/Source/AvalancheMedia/Internal/AvaMediaRenderTargetUtils.h, строка 17 · prototype

```
UTextureRenderTarget2D * UE::AvaMediaRenderTargetUtils::CreateDefaultRenderTarget(FName InBaseName)
```

[Разбор связанной реализации](symbols-0835.md#sym-834858)

Комментарий исходника

```
Creates a Render Target with default settings like bForceLinearGamma to be false.
```

<a id="sym-834525"></a>

## UE::AvaMediaRenderTargetUtils::UpdateRenderTarget

Plugins/VirtualProduction/Avalanche/Source/AvalancheMedia/Internal/AvaMediaRenderTargetUtils.h, строка 20 · prototype

```
void UE::AvaMediaRenderTargetUtils::UpdateRenderTarget(UTextureRenderTarget2D * InRenderTarget,const FIntPoint & InSize,EPixelFormat InFormat,const FLinearColor & InClearColor)
```

[Разбор связанной реализации](symbols-0835.md#sym-834860)

Комментарий исходника

```
Update the render target with the given parameters.
```

<a id="sym-834526"></a>

## UE::AvaMediaRenderTargetUtils::SetupRenderTargetGamma

Plugins/VirtualProduction/Avalanche/Source/AvalancheMedia/Internal/AvaMediaRenderTargetUtils.h, строка 26 · prototype

```
bool UE::AvaMediaRenderTargetUtils::SetupRenderTargetGamma(UTextureRenderTarget2D * InRenderTarget)
```

[Разбор связанной реализации](symbols-0835.md#sym-834859)

Комментарий исходника

```
Setup the render target gamma appropriately depending on the format.
@return true if the TargetGamma was modified, false otherwise.
```

<a id="sym-834527"></a>

## UE::AvaMediaRenderTargetUtils::GetRenderTargetSizeSafe

Plugins/VirtualProduction/Avalanche/Source/AvalancheMedia/Internal/AvaMediaRenderTargetUtils.h, строка 32 · prototype

```
FIntPoint UE::AvaMediaRenderTargetUtils::GetRenderTargetSizeSafe(const UTextureRenderTarget2D * InRenderTarget)
```

[Разбор связанной реализации](symbols-0835.md#sym-834861)

Комментарий исходника

```
Returns the size of the render target.
This version of the function doesn't ensure if the render target is not valid.
```

<a id="sym-834528"></a>

## UE::AvaMediaRenderTargetUtils::GetRenderTargetSize

Plugins/VirtualProduction/Avalanche/Source/AvalancheMedia/Internal/AvaMediaRenderTargetUtils.h, строка 38 · prototype

```
FIntPoint UE::AvaMediaRenderTargetUtils::GetRenderTargetSize(const UTextureRenderTarget2D * InRenderTarget)
```

[Разбор связанной реализации](symbols-0835.md#sym-834862)

Комментарий исходника

```
Returns the size of the render target.
An ensure will be fired if the render target is not valid.
```

<a id="sym-834529"></a>

## UE::AvaMediaRenderTargetUtils::IsFloatFormat

Plugins/VirtualProduction/Avalanche/Source/AvalancheMedia/Internal/AvaMediaRenderTargetUtils.h, строка 41 · prototype

```
bool UE::AvaMediaRenderTargetUtils::IsFloatFormat(const UTextureRenderTarget2D * InRenderTarget)
```

[Разбор связанной реализации](symbols-0835.md#sym-834864)

Комментарий исходника

```
Returns true if render target's format is floating point.
```

<a id="sym-834530"></a>

## UE::AvaMediaRenderTargetUtils::GetNumColorComponents

Plugins/VirtualProduction/Avalanche/Source/AvalancheMedia/Internal/AvaMediaRenderTargetUtils.h, строка 44 · prototype

```
int32 UE::AvaMediaRenderTargetUtils::GetNumColorComponents(EPixelFormat InFormat)
```

[Разбор связанной реализации](symbols-0835.md#sym-834866)

Комментарий исходника

```
Returns the number of color components for the given pixel format.
```

<a id="sym-834531"></a>

## UE::AvaMediaRenderTargetUtils::HasAlpha

Plugins/VirtualProduction/Avalanche/Source/AvalancheMedia/Internal/AvaMediaRenderTargetUtils.h, строка 47 · prototype

```
bool UE::AvaMediaRenderTargetUtils::HasAlpha(EPixelFormat InFormat)
```

[Разбор связанной реализации](symbols-0835.md#sym-834869)

Комментарий исходника

```
Returns true if the given format has an alpha channel.
```

<a id="sym-834532"></a>

## UE::AvaMediaRenderTargetUtils::GetNumColorChannelBits

Plugins/VirtualProduction/Avalanche/Source/AvalancheMedia/Internal/AvaMediaRenderTargetUtils.h, строка 53 · prototype

```
int32 UE::AvaMediaRenderTargetUtils::GetNumColorChannelBits(EPixelFormat InFormat)
```

[Разбор связанной реализации](symbols-0835.md#sym-834868)

Комментарий исходника

```
Returns the number of bits per color component (assuming all the same) for the given pixel format.
Known exceptions: PF_R5G6B5_UNORM, PF_FloatR11G11B10. But those are not render target formats.
```

<a id="sym-834533"></a>

## UE::AvaMediaRenderTargetUtils::GetNumAlphaChannelBits

Plugins/VirtualProduction/Avalanche/Source/AvalancheMedia/Internal/AvaMediaRenderTargetUtils.h, строка 56 · prototype

```
int32 UE::AvaMediaRenderTargetUtils::GetNumAlphaChannelBits(EPixelFormat InFormat)
```

[Разбор связанной реализации](symbols-0835.md#sym-834870)

Комментарий исходника

```
Returns the number of bits for the alpha channel.
```

<a id="sym-834534"></a>

## UE::AvaMediaSerializationUtils::SerializeObject

Plugins/VirtualProduction/Avalanche/Source/AvalancheMedia/Internal/AvaMediaSerializationUtils.h, строка 16 · prototype

```
void UE::AvaMediaSerializationUtils::SerializeObject(FStructuredArchiveFormatter & Formatter,UObject * InObject,const TFunction<bool (FProperty *)> & InShouldSkipProperty=TFunction<bool (FProperty *)> ())
```

[Разбор связанной реализации](symbols-0835.md#sym-834872)

Комментарий исходника

```
Serialize the given object with the given formatter.
```

<a id="sym-834535"></a>

## UE::AvaMediaSerializationUtils::JsonValueConversion::BytesToString

Plugins/VirtualProduction/Avalanche/Source/AvalancheMedia/Internal/AvaMediaSerializationUtils.h, строка 27 · prototype

```
void UE::AvaMediaSerializationUtils::JsonValueConversion::BytesToString(const TArray<uint8> & InValueAsBytes,FString & OutValueAsString)
```

[Разбор связанной реализации](symbols-0835.md#sym-834873)

Комментарий исходника

```
Converts a serialized value stored as raw bytes into a string. In place version.
```

<a id="sym-834536"></a>

## UE::AvaMediaSerializationUtils::JsonValueConversion::ValueToConstBytesView

Plugins/VirtualProduction/Avalanche/Source/AvalancheMedia/Internal/AvaMediaSerializationUtils.h, строка 30 · function

```
TArrayView<const uint8> UE::AvaMediaSerializationUtils::JsonValueConversion::ValueToConstBytesView(const FString & InValueAsString)
```

AST · строки 30–35

```
34 Возвращает TArrayView<const uint8>(reinterpret_cast<const uint8*>(*InValueAsString), InValueAsString.Len() * sizeof(TCHAR))
```

<a id="sym-834537"></a>

## FAvaBroadcastDevice::FAvaBroadcastDevice

Plugins/VirtualProduction/Avalanche/Source/AvalancheMedia/Internal/Broadcast/AvaBroadcastDevice.h, строка 14 · function

```
FAvaBroadcastDevice::FAvaBroadcastDevice(const FMediaIODevice & InDevice,const FName & InDeviceProviderName,const FString & InServerName)
```

AST · строки 14–19

```
15 Инициализирует — : Device(InDevice) , DeviceProviderName(InDeviceProviderName) , ServerName(InServerName)
18 Пустое тело функции.
```

<a id="sym-834538"></a>

## FAvaBroadcastDevice::IsValid

Plugins/VirtualProduction/Avalanche/Source/AvalancheMedia/Internal/Broadcast/AvaBroadcastDevice.h, строка 21 · function

```
bool FAvaBroadcastDevice::IsValid() const
```

AST · строки 21–24

```
23 Возвращает Device.DeviceName != NAME_None && Device.IsValid()
```

<a id="sym-834539"></a>

## FAvaBroadcastDevice::operator ==

Plugins/VirtualProduction/Avalanche/Source/AvalancheMedia/Internal/Broadcast/AvaBroadcastDevice.h, строка 26 · function

```
bool FAvaBroadcastDevice::operator ==(const FAvaBroadcastDevice & Other) const
```

AST · строки 26–31

```
28 Возвращает Device.DeviceName == Other.Device.DeviceName && Device.DeviceIdentifier == Other.Device.DeviceIdentifier && ServerName == Other.ServerName
```

<a id="sym-834540"></a>

## FAvaBroadcastDevice::GetDisplayNameText

Plugins/VirtualProduction/Avalanche/Source/AvalancheMedia/Internal/Broadcast/AvaBroadcastDevice.h, строка 33 · function

```
FText FAvaBroadcastDevice::GetDisplayNameText() const
```

AST · строки 33–37

```
35 Возвращает FText::Format(LOCTEXT("AvaMediaDeviceDisplayName", "{0}") , FText::FromName(Device.DeviceName))
```

<a id="sym-834541"></a>

## GetTypeHash

Plugins/VirtualProduction/Avalanche/Source/AvalancheMedia/Internal/Broadcast/AvaBroadcastDevice.h, строка 39 · function

```
uint32 GetTypeHash(const FAvaBroadcastDevice & InDevice)
```

AST · строки 39–45

```
41 Объявляет — uint32 Hash = GetTypeHash(InDevice.Device.DeviceName);
42 Записывает в Hash значение HashCombine(Hash, InDevice.Device.DeviceIdentifier)
43 Записывает в Hash значение HashCombine(Hash, GetTypeHash(InDevice.ServerName))
44 Возвращает Hash
```

<a id="sym-834542"></a>

## FAvaBroadcastDevice::GetDevice

Plugins/VirtualProduction/Avalanche/Source/AvalancheMedia/Internal/Broadcast/AvaBroadcastDevice.h, строка 47 · function

```
const FMediaIODevice & FAvaBroadcastDevice::GetDevice() const
```

Границы Ctags · строки 47–47

```
47 Возвращает Device
```

<a id="sym-834543"></a>

## FAvaBroadcastDevice::GetDeviceProviderName

Plugins/VirtualProduction/Avalanche/Source/AvalancheMedia/Internal/Broadcast/AvaBroadcastDevice.h, строка 48 · function

```
const FName & FAvaBroadcastDevice::GetDeviceProviderName() const
```

Границы Ctags · строки 48–48

```
48 Возвращает DeviceProviderName
```

<a id="sym-834544"></a>

## FAvaBroadcastDevice::GetServerName

Plugins/VirtualProduction/Avalanche/Source/AvalancheMedia/Internal/Broadcast/AvaBroadcastDevice.h, строка 49 · function

```
const FString & FAvaBroadcastDevice::GetServerName() const
```

Границы Ctags · строки 49–49

```
49 Возвращает ServerName
```

<a id="sym-834545"></a>

## FAvaBroadcastDeviceProviderData::PopulateFrom

Plugins/VirtualProduction/Avalanche/Source/AvalancheMedia/Internal/Broadcast/OutputDevices/AvaBroadcastDeviceProviderData.h, строка 69 · prototype

```
void FAvaBroadcastDeviceProviderData::PopulateFrom(const FName & InName,const IMediaIOCoreDeviceProvider * InDeviceProvider)
```

[Разбор связанной реализации](symbols-0836.md#sym-835082)

<a id="sym-834546"></a>

## FAvaBroadcastDeviceProviderData::ApplyServerName

Plugins/VirtualProduction/Avalanche/Source/AvalancheMedia/Internal/Broadcast/OutputDevices/AvaBroadcastDeviceProviderData.h, строка 70 · prototype

```
void FAvaBroadcastDeviceProviderData::ApplyServerName(const FString & InServerName)
```

[Разбор связанной реализации](symbols-0836.md#sym-835089)

<a id="sym-834547"></a>

## FAvaBroadcastDeviceProviderDataList::SaveToJson

Plugins/VirtualProduction/Avalanche/Source/AvalancheMedia/Internal/Broadcast/OutputDevices/AvaBroadcastDeviceProviderData.h, строка 85 · prototype

```
bool FAvaBroadcastDeviceProviderDataList::SaveToJson()
```

[Разбор связанной реализации](symbols-0836.md#sym-835092)

<a id="sym-834548"></a>

## FAvaBroadcastDeviceProviderDataList::SaveToXml

Plugins/VirtualProduction/Avalanche/Source/AvalancheMedia/Internal/Broadcast/OutputDevices/AvaBroadcastDeviceProviderData.h, строка 86 · prototype

```
bool FAvaBroadcastDeviceProviderDataList::SaveToXml()
```

[Разбор связанной реализации](symbols-0836.md#sym-835093)

<a id="sym-834549"></a>

## FAvaBroadcastDeviceProviderDataList::LoadFromJson

Plugins/VirtualProduction/Avalanche/Source/AvalancheMedia/Internal/Broadcast/OutputDevices/AvaBroadcastDeviceProviderData.h, строка 87 · prototype

```
bool FAvaBroadcastDeviceProviderDataList::LoadFromJson()
```

[Разбор связанной реализации](symbols-0836.md#sym-835094)

<a id="sym-834550"></a>

## FAvaBroadcastDeviceProviderDataList::Populate

Plugins/VirtualProduction/Avalanche/Source/AvalancheMedia/Internal/Broadcast/OutputDevices/AvaBroadcastDeviceProviderData.h, строка 88 · prototype

```
void FAvaBroadcastDeviceProviderDataList::Populate(const FString & InAssignedServerName)
```

[Разбор связанной реализации](symbols-0836.md#sym-835095)

<a id="sym-834551"></a>

## FAvaBroadcastOutputRootItem::UE_AVA_INHERITS_WITH_SUPER

Plugins/VirtualProduction/Avalanche/Source/AvalancheMedia/Internal/Broadcast/OutputDevices/AvaBroadcastOutputRootItem.h, строка 10 · prototype

```
FAvaBroadcastOutputRootItem::UE_AVA_INHERITS_WITH_SUPER(FAvaBroadcastOutputRootItem,FAvaBroadcastOutputTreeItem)
```

[Одноимённые определения макроса](macros.md#macro-1899)

<a id="sym-834552"></a>

## FAvaBroadcastOutputRootItem::FAvaBroadcastOutputRootItem

Plugins/VirtualProduction/Avalanche/Source/AvalancheMedia/Internal/Broadcast/OutputDevices/AvaBroadcastOutputRootItem.h, строка 12 · function

```
FAvaBroadcastOutputRootItem::FAvaBroadcastOutputRootItem()
```

AST · строки 12–14

```
13 Инициализирует — : Super(nullptr)
14 Пустое тело функции.
```

<a id="sym-834553"></a>

## FAvaBroadcastOutputRootItem::RefreshChildren

Plugins/VirtualProduction/Avalanche/Source/AvalancheMedia/Internal/Broadcast/OutputDevices/AvaBroadcastOutputRootItem.h, строка 17 · prototype

```
void FAvaBroadcastOutputRootItem::RefreshChildren(const FRefreshChildrenParams & InParams)
```

[Разбор связанной реализации](symbols-0836.md#sym-835329)

Комментарий исходника

```
~ Begin IAvaBroadcastOutputTreeItem
```

<a id="sym-834554"></a>

## FAvaBroadcastOutputRootItem::GetDisplayName

Plugins/VirtualProduction/Avalanche/Source/AvalancheMedia/Internal/Broadcast/OutputDevices/AvaBroadcastOutputRootItem.h, строка 19 · prototype

```
FText FAvaBroadcastOutputRootItem::GetDisplayName() const
```

[Разбор связанной реализации](symbols-0836.md#sym-835330)

<a id="sym-834555"></a>

## FAvaBroadcastOutputRootItem::GetIconBrush

Plugins/VirtualProduction/Avalanche/Source/AvalancheMedia/Internal/Broadcast/OutputDevices/AvaBroadcastOutputRootItem.h, строка 20 · prototype

```
const FSlateBrush * FAvaBroadcastOutputRootItem::GetIconBrush() const
```

[Разбор связанной реализации](symbols-0836.md#sym-835331)

<a id="sym-834556"></a>

## FAvaBroadcastOutputRootItem::GenerateRowWidget

Plugins/VirtualProduction/Avalanche/Source/AvalancheMedia/Internal/Broadcast/OutputDevices/AvaBroadcastOutputRootItem.h, строка 21 · prototype

```
TSharedPtr<SWidget> FAvaBroadcastOutputRootItem::GenerateRowWidget()
```

[Разбор связанной реализации](symbols-0836.md#sym-835332)

<a id="sym-834557"></a>

## FAvaBroadcastOutputRootItem::OnDragDetected

Plugins/VirtualProduction/Avalanche/Source/AvalancheMedia/Internal/Broadcast/OutputDevices/AvaBroadcastOutputRootItem.h, строка 22 · prototype

```
FReply FAvaBroadcastOutputRootItem::OnDragDetected(const FGeometry & MyGeometry,const FPointerEvent & MouseEvent)
```

[Разбор связанной реализации](symbols-0836.md#sym-835333)

<a id="sym-834558"></a>

## FAvaBroadcastOutputRootItem::AddMediaOutputToChannel

Plugins/VirtualProduction/Avalanche/Source/AvalancheMedia/Internal/Broadcast/OutputDevices/AvaBroadcastOutputRootItem.h, строка 23 · prototype

```
UMediaOutput * FAvaBroadcastOutputRootItem::AddMediaOutputToChannel(FName InTargetChannel,const FAvaBroadcastMediaOutputInfo & InOutputInfo)
```

[Разбор связанной реализации](symbols-0836.md#sym-835334)

<a id="sym-834559"></a>

## IAvaBroadcastOutputTreeItem::UE_AVA_INHERITS

Plugins/VirtualProduction/Avalanche/Source/AvalancheMedia/Internal/Broadcast/OutputDevices/AvaBroadcastOutputTreeItem.h, строка 23 · prototype

```
IAvaBroadcastOutputTreeItem::UE_AVA_INHERITS(IAvaBroadcastOutputTreeItem,IAvaTypeCastable)
```

[Одноимённые определения макроса](macros.md#macro-1898)

<a id="sym-834560"></a>

## IAvaBroadcastOutputTreeItem::GetDisplayName

Plugins/VirtualProduction/Avalanche/Source/AvalancheMedia/Internal/Broadcast/OutputDevices/AvaBroadcastOutputTreeItem.h, строка 25 · prototype

```
FText IAvaBroadcastOutputTreeItem::GetDisplayName() const
```

Явное объявление · строки 25–25

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-834561"></a>

## IAvaBroadcastOutputTreeItem::GetIconBrush

Plugins/VirtualProduction/Avalanche/Source/AvalancheMedia/Internal/Broadcast/OutputDevices/AvaBroadcastOutputTreeItem.h, строка 27 · prototype

```
const FSlateBrush * IAvaBroadcastOutputTreeItem::GetIconBrush() const
```

Явное объявление · строки 27–27

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-834562"></a>

## IAvaBroadcastOutputTreeItem::RefreshChildren

Plugins/VirtualProduction/Avalanche/Source/AvalancheMedia/Internal/Broadcast/OutputDevices/AvaBroadcastOutputTreeItem.h, строка 36 · prototype

```
void IAvaBroadcastOutputTreeItem::RefreshChildren(const FRefreshChildrenParams & InParams)
```

Явное объявление · строки 36–36

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-834563"></a>

## IAvaBroadcastOutputTreeItem::GenerateRowWidget

Plugins/VirtualProduction/Avalanche/Source/AvalancheMedia/Internal/Broadcast/OutputDevices/AvaBroadcastOutputTreeItem.h, строка 38 · prototype

```
TSharedPtr<SWidget> IAvaBroadcastOutputTreeItem::GenerateRowWidget()
```

Явное объявление · строки 38–38

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-834564"></a>

## IAvaBroadcastOutputTreeItem::GetParent

Plugins/VirtualProduction/Avalanche/Source/AvalancheMedia/Internal/Broadcast/OutputDevices/AvaBroadcastOutputTreeItem.h, строка 40 · prototype

```
const TWeakPtr<FAvaBroadcastOutputTreeItem> & IAvaBroadcastOutputTreeItem::GetParent() const
```

Явное объявление · строки 40–40

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-834565"></a>

## IAvaBroadcastOutputTreeItem::GetChildren

Plugins/VirtualProduction/Avalanche/Source/AvalancheMedia/Internal/Broadcast/OutputDevices/AvaBroadcastOutputTreeItem.h, строка 42 · prototype

```
const TArray<FAvaOutputTreeItemPtr> & IAvaBroadcastOutputTreeItem::GetChildren() const
```

Явное объявление · строки 42–42

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-834566"></a>

## IAvaBroadcastOutputTreeItem::OnDragDetected

Plugins/VirtualProduction/Avalanche/Source/AvalancheMedia/Internal/Broadcast/OutputDevices/AvaBroadcastOutputTreeItem.h, строка 44 · prototype

```
FReply IAvaBroadcastOutputTreeItem::OnDragDetected(const FGeometry & MyGeometry,const FPointerEvent & MouseEvent)
```

Явное объявление · строки 44–44

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-834567"></a>

## IAvaBroadcastOutputTreeItem::IsValidToDropInChannel

Plugins/VirtualProduction/Avalanche/Source/AvalancheMedia/Internal/Broadcast/OutputDevices/AvaBroadcastOutputTreeItem.h, строка 47 · prototype

```
bool IAvaBroadcastOutputTreeItem::IsValidToDropInChannel(FName InTargetChannelName)
```

Явное объявление · строки 47–47

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-834568"></a>

## IAvaBroadcastOutputTreeItem::AddMediaOutputToChannel

Plugins/VirtualProduction/Avalanche/Source/AvalancheMedia/Internal/Broadcast/OutputDevices/AvaBroadcastOutputTreeItem.h, строка 49 · prototype

```
UMediaOutput * IAvaBroadcastOutputTreeItem::AddMediaOutputToChannel(FName InTargetChannel,const FAvaBroadcastMediaOutputInfo & InOutputInfo)
```

Явное объявление · строки 49–49

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-834569"></a>

## IAvaBroadcastOutputTreeItem::DECLARE_DELEGATE_RetVal_OneParam

Plugins/VirtualProduction/Avalanche/Source/AvalancheMedia/Internal/Broadcast/OutputDevices/AvaBroadcastOutputTreeItem.h, строка 52 · prototype

```
IAvaBroadcastOutputTreeItem::DECLARE_DELEGATE_RetVal_OneParam(TSharedRef<FDragDropOperation>,FOnCreateDragDropOperation,const FAvaOutputTreeItemPtr &)
```

Явное объявление · строки 52–52

```
Объявляет одноадресный делегат. Аргументы объявления — (TSharedRef<FDragDropOperation>,FOnCreateDragDropOperation,const FAvaOutputTreeItemPtr &). Вызов макроса создаёт тип; выполнение привязанных обработчиков происходит при обращении к экземпляру делегата.
Source/Runtime/Core/Public/Delegates/DelegateCombinations.h:54  UE_PRIVATE_DECLARE_DELEGATE(DelegateName, ReturnValueType(Param1Type))
```

<a id="sym-834570"></a>

## FAvaBroadcastOutputTreeItem::UE_AVA_INHERITS

Plugins/VirtualProduction/Avalanche/Source/AvalancheMedia/Internal/Broadcast/OutputDevices/AvaBroadcastOutputTreeItem.h, строка 59 · prototype

```
FAvaBroadcastOutputTreeItem::UE_AVA_INHERITS(FAvaBroadcastOutputTreeItem,IAvaBroadcastOutputTreeItem)
```

[Одноимённые определения макроса](macros.md#macro-1898)

<a id="sym-834571"></a>

## FAvaBroadcastOutputTreeItem::FAvaBroadcastOutputTreeItem

Plugins/VirtualProduction/Avalanche/Source/AvalancheMedia/Internal/Broadcast/OutputDevices/AvaBroadcastOutputTreeItem.h, строка 61 · function

```
FAvaBroadcastOutputTreeItem::FAvaBroadcastOutputTreeItem(const TSharedPtr<FAvaBroadcastOutputTreeItem> & InParent)
```

AST · строки 61–64

```
62 Инициализирует — : ParentWeak(InParent)
63 Пустое тело функции.
```

<a id="sym-834572"></a>

## FAvaBroadcastOutputTreeItem::~FAvaBroadcastOutputTreeItem

Plugins/VirtualProduction/Avalanche/Source/AvalancheMedia/Internal/Broadcast/OutputDevices/AvaBroadcastOutputTreeItem.h, строка 67 · function

```
FAvaBroadcastOutputTreeItem::~FAvaBroadcastOutputTreeItem()
```

AST · строки 67–67

```
67 Пустое тело функции.
```

<a id="sym-834573"></a>

## FAvaBroadcastOutputTreeItem::GetParent

Plugins/VirtualProduction/Avalanche/Source/AvalancheMedia/Internal/Broadcast/OutputDevices/AvaBroadcastOutputTreeItem.h, строка 68 · prototype

```
const TWeakPtr<FAvaBroadcastOutputTreeItem> & FAvaBroadcastOutputTreeItem::GetParent() const
```

[Разбор связанной реализации](symbols-0836.md#sym-835352)

<a id="sym-834574"></a>

## FAvaBroadcastOutputTreeItem::GetChildren

Plugins/VirtualProduction/Avalanche/Source/AvalancheMedia/Internal/Broadcast/OutputDevices/AvaBroadcastOutputTreeItem.h, строка 69 · prototype

```
const TArray<FAvaOutputTreeItemPtr> & FAvaBroadcastOutputTreeItem::GetChildren() const
```

[Разбор связанной реализации](symbols-0836.md#sym-835353)

<a id="sym-834575"></a>

## FAvaBroadcastOutputTreeItem::OnDragDetected

Plugins/VirtualProduction/Avalanche/Source/AvalancheMedia/Internal/Broadcast/OutputDevices/AvaBroadcastOutputTreeItem.h, строка 70 · prototype

```
FReply FAvaBroadcastOutputTreeItem::OnDragDetected(const FGeometry & MyGeometry,const FPointerEvent & MouseEvent)
```

[Разбор связанной реализации](symbols-0836.md#sym-835354)

<a id="sym-834576"></a>

## FAvaBroadcastOutputTreeItem::IsValidToDropInChannel

Plugins/VirtualProduction/Avalanche/Source/AvalancheMedia/Internal/Broadcast/OutputDevices/AvaBroadcastOutputTreeItem.h, строка 71 · function

```
bool FAvaBroadcastOutputTreeItem::IsValidToDropInChannel(FName InTargetChannelName)
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 71–71

```
71 Возвращает true
```

<a id="sym-834577"></a>

## FAvaBroadcastOutputTreeItem::OnCreateDragDropOperation

Plugins/VirtualProduction/Avalanche/Source/AvalancheMedia/Internal/Broadcast/OutputDevices/AvaBroadcastOutputTreeItem.h, строка 72 · function

```
FOnCreateDragDropOperation & FAvaBroadcastOutputTreeItem::OnCreateDragDropOperation()
```

Границы Ctags · строки 72–72

```
72 Возвращает OnCreateDragDropOperationDelegate
```

<a id="sym-834578"></a>

## FAvaBroadcastOutputTreeItem::RefreshTree

Plugins/VirtualProduction/Avalanche/Source/AvalancheMedia/Internal/Broadcast/OutputDevices/AvaBroadcastOutputTreeItem.h, строка 76 · prototype

```
void FAvaBroadcastOutputTreeItem::RefreshTree(const FAvaOutputTreeItemPtr & InItem,const FRefreshChildrenParams & InParams)
```

[Разбор связанной реализации](symbols-0836.md#sym-835355)

Комментарий исходника

```
Calls RefreshChildren() on the tree of item.
```

<a id="sym-834579"></a>

## UE::AvaBroadcastOutputUtils::GetDeviceName

Plugins/VirtualProduction/Avalanche/Source/AvalancheMedia/Internal/Broadcast/OutputDevices/AvaBroadcastOutputUtils.h, строка 15 · prototype

```
FString UE::AvaBroadcastOutputUtils::GetDeviceName(const UMediaOutput * InMediaOutput)
```

[Разбор связанной реализации](symbols-0836.md#sym-835356)

Комментарий исходника

```
Get the device's name from the given MediaOutput.
```

<a id="sym-834580"></a>

## UE::AvaBroadcastOutputUtils::HasDeviceProviderName

Plugins/VirtualProduction/Avalanche/Source/AvalancheMedia/Internal/Broadcast/OutputDevices/AvaBroadcastOutputUtils.h, строка 18 · prototype

```
bool UE::AvaBroadcastOutputUtils::HasDeviceProviderName(const UClass * InMediaOutputClass)
```

[Разбор связанной реализации](symbols-0836.md#sym-835357)

Комментарий исходника

```
Returns true if the class has MediaIOCustomLayout meta data.
```

<a id="sym-834581"></a>

## UE::AvaBroadcastOutputUtils::GetDeviceProviderName

Plugins/VirtualProduction/Avalanche/Source/AvalancheMedia/Internal/Broadcast/OutputDevices/AvaBroadcastOutputUtils.h, строка 21 · prototype

```
FName UE::AvaBroadcastOutputUtils::GetDeviceProviderName(const UClass * InMediaOutputClass)
```

[Разбор связанной реализации](symbols-0836.md#sym-835358)

Комментарий исходника

```
Retrieves the device provider name from the MediaIOCustomLayout class meta data.
```

<a id="sym-834582"></a>

## UE::AvaBroadcastOutputUtils::GetDeviceProviderName

Plugins/VirtualProduction/Avalanche/Source/AvalancheMedia/Internal/Broadcast/OutputDevices/AvaBroadcastOutputUtils.h, строка 24 · prototype

```
FName UE::AvaBroadcastOutputUtils::GetDeviceProviderName(const UMediaOutput * InMediaOutput)
```

[Разбор связанной реализации](symbols-0836.md#sym-835359)

Комментарий исходника

```
Retrieves the device provider name from the MediaIOCustomLayout class meta data.
```

<a id="sym-834583"></a>

## UE::AvaBroadcastOutputUtils::IsGameViewportOutput

Plugins/VirtualProduction/Avalanche/Source/AvalancheMedia/Internal/Broadcast/OutputDevices/AvaBroadcastOutputUtils.h, строка 27 · prototype

```
bool UE::AvaBroadcastOutputUtils::IsGameViewportOutput(const UMediaOutput * InMediaOutput)
```

[Разбор связанной реализации](symbols-0836.md#sym-835360)

Комментарий исходника

```
Returns true if the given media output is a game viewport output.
```

<a id="sym-834584"></a>

## UE::AvaBroadcastOutputUtils::CreateMediaOutputData

Plugins/VirtualProduction/Avalanche/Source/AvalancheMedia/Internal/Broadcast/OutputDevices/AvaBroadcastOutputUtils.h, строка 30 · prototype

```
FAvaBroadcastOutputData UE::AvaBroadcastOutputUtils::CreateMediaOutputData(UMediaOutput * InMediaOutput)
```

[Разбор связанной реализации](symbols-0836.md#sym-835361)

Комментарий исходника

```
Serializes the given MediaOutput object into a FAvaBroadcastOutputData.
```

<a id="sym-834585"></a>

## UE::AvaBroadcastOutputUtils::CreateMediaOutput

Plugins/VirtualProduction/Avalanche/Source/AvalancheMedia/Internal/Broadcast/OutputDevices/AvaBroadcastOutputUtils.h, строка 33 · prototype

```
UMediaOutput * UE::AvaBroadcastOutputUtils::CreateMediaOutput(const FAvaBroadcastOutputData & InMediaOutputData,UObject * InOuter)
```

[Разбор связанной реализации](symbols-0836.md#sym-835362)

Комментарий исходника

```
Create a MediaOutput object from the given data.
```

<a id="sym-834586"></a>

## UE::AvaBroadcastRenderTargetMediaUtils::ClearRenderTarget

Plugins/VirtualProduction/Avalanche/Source/AvalancheMedia/Internal/Broadcast/OutputDevices/AvaBroadcastRenderTargetMediaUtils.h, строка 18 · prototype

```
void UE::AvaBroadcastRenderTargetMediaUtils::ClearRenderTarget(UTextureRenderTarget2D * InRenderTarget)
```

[Разбор связанной реализации](symbols-0836.md#sym-835392)

Комментарий исходника

```
Clears the given render target to it's specified clear color.
@remark called from the main thread.
```

<a id="sym-834587"></a>

## UE::AvaBroadcastRenderTargetMediaUtils::CopyTexture

Plugins/VirtualProduction/Avalanche/Source/AvalancheMedia/Internal/Broadcast/OutputDevices/AvaBroadcastRenderTargetMediaUtils.h, строка 25 · prototype

```
void UE::AvaBroadcastRenderTargetMediaUtils::CopyTexture(FRHICommandListImmediate & InRHICmdList,FTextureRHIRef InSourceTexture,FTextureRHIRef InDestTarget)
```

[Разбор связанной реализации](symbols-0836.md#sym-835394)

Комментарий исходника

```
Copy a texture from source to destination.
Handles different sizes, will rescale.
Handles different formats, will convert.
```

<a id="sym-834588"></a>

## UE::AvaBroadcastRenderTargetMediaUtils::ConvertTextureRGBGamma

Plugins/VirtualProduction/Avalanche/Source/AvalancheMedia/Internal/Broadcast/OutputDevices/AvaBroadcastRenderTargetMediaUtils.h, строка 28 · prototype

```
void UE::AvaBroadcastRenderTargetMediaUtils::ConvertTextureRGBGamma(FRHICommandListImmediate & InRHICmdList,FTextureRHIRef InSourceTexture,FTextureRHIRef InDestTarget,bool bInSrgbToLinear,float InGamma)
```

[Разбор связанной реализации](symbols-0836.md#sym-835399)

Комментарий исходника

```
Implementation of texture conversion from SCS_FinalColorSDR back to SCS_FinalToneCurveHDR.
```

<a id="sym-834589"></a>

## SAvaBroadcastCaptureImage::SLATE_BEGIN_ARGS

Plugins/VirtualProduction/Avalanche/Source/AvalancheMedia/Internal/Broadcast/OutputDevices/Slate/SAvaBroadcastCaptureImage.h, строка 16 · function

```
SAvaBroadcastCaptureImage::SLATE_BEGIN_ARGS(SAvaBroadcastCaptureImage)
```

AST · строки 16–19

```
17 Инициализирует — : _ImageArgs() , _EnableGammaCorrection(true)
19 Пустое тело функции.
```

<a id="sym-834590"></a>

## SAvaBroadcastCaptureImage::SLATE_ARGUMENT

Plugins/VirtualProduction/Avalanche/Source/AvalancheMedia/Internal/Broadcast/OutputDevices/Slate/SAvaBroadcastCaptureImage.h, строка 20 · prototype

```
SAvaBroadcastCaptureImage::SLATE_ARGUMENT(SImage::FArguments,ImageArgs)
```

[Одноимённые определения макроса](macros.md#macro-1803)

<a id="sym-834591"></a>

## SAvaBroadcastCaptureImage::OnPaint

Plugins/VirtualProduction/Avalanche/Source/AvalancheMedia/Internal/Broadcast/OutputDevices/Slate/SAvaBroadcastCaptureImage.h, строка 29 · prototype

```
int32 SAvaBroadcastCaptureImage::OnPaint(const FPaintArgs & Args,const FGeometry & AllottedGeometry,const FSlateRect & MyCullingRect,FSlateWindowElementList & OutDrawElements,int32 LayerId,const FWidgetStyle & InWidgetStyle,bool bParentEnabled) const
```

[Разбор связанной реализации](symbols-0836.md#sym-835415)

<a id="sym-834592"></a>

## FAvaMediaSynchronizedEventsFeature::Startup

Plugins/VirtualProduction/Avalanche/Source/AvalancheMedia/Internal/ModularFeature/AvaMediaSynchronizedEventsFeature.h, строка 10 · prototype

```
void FAvaMediaSynchronizedEventsFeature::Startup()
```

[Разбор связанной реализации](symbols-0836.md#sym-835453)

<a id="sym-834593"></a>

## FAvaMediaSynchronizedEventsFeature::Shutdown

Plugins/VirtualProduction/Avalanche/Source/AvalancheMedia/Internal/ModularFeature/AvaMediaSynchronizedEventsFeature.h, строка 12 · prototype

```
void FAvaMediaSynchronizedEventsFeature::Shutdown()
```

[Разбор связанной реализации](symbols-0836.md#sym-835454)

<a id="sym-834594"></a>

## FAvaMediaSynchronizedEventsFeature::Get

Plugins/VirtualProduction/Avalanche/Source/AvalancheMedia/Internal/ModularFeature/AvaMediaSynchronizedEventsFeature.h, строка 18 · prototype

```
IAvaMediaSynchronizedEventsFeature * FAvaMediaSynchronizedEventsFeature::Get()
```

[Разбор связанной реализации](symbols-0836.md#sym-835455)

Комментарий исходника

```
Returns currently selected implementation.
This function always returns a valid implementation.
```

<a id="sym-834595"></a>

## FAvaMediaSynchronizedEventsFeature::CreateDispatcher

Plugins/VirtualProduction/Avalanche/Source/AvalancheMedia/Internal/ModularFeature/AvaMediaSynchronizedEventsFeature.h, строка 23 · prototype

```
TSharedPtr<IAvaMediaSynchronizedEventDispatcher> FAvaMediaSynchronizedEventsFeature::CreateDispatcher(const FString & InSignature)
```

[Разбор связанной реализации](symbols-0836.md#sym-835456)

Комментарий исходника

```
Creates a new event dispatcher from the currently selected implementation.
```

<a id="sym-834596"></a>

## FAvaMediaSynchronizedEventsFeature::EnumerateImplementations

Plugins/VirtualProduction/Avalanche/Source/AvalancheMedia/Internal/ModularFeature/AvaMediaSynchronizedEventsFeature.h, строка 25 · prototype

```
void FAvaMediaSynchronizedEventsFeature::EnumerateImplementations(TFunctionRef<void (const IAvaMediaSynchronizedEventsFeature *)> InCallback)
```

[Разбор связанной реализации](symbols-0836.md#sym-835457)

<a id="sym-834597"></a>

## FAvaMediaSynchronizedEventsFeature::FindImplementation

Plugins/VirtualProduction/Avalanche/Source/AvalancheMedia/Internal/ModularFeature/AvaMediaSynchronizedEventsFeature.h, строка 33 · prototype

```
IAvaMediaSynchronizedEventsFeature * FAvaMediaSynchronizedEventsFeature::FindImplementation(FName InImplementation)
```

[Разбор связанной реализации](symbols-0836.md#sym-835458)

Комментарий исходника

```
Find the implementation with the given name.
The name can be "default", in which case it will automatically select the highest priority implementation.
If no implementation match the given name, it will return an internal "no sync" implementation.
This function always returns a valid implementation.
```

<a id="sym-834598"></a>

## FAvaMediaSynchronizedEventsFeature::GetInternalImplementation

Plugins/VirtualProduction/Avalanche/Source/AvalancheMedia/Internal/ModularFeature/AvaMediaSynchronizedEventsFeature.h, строка 36 · prototype

```
IAvaMediaSynchronizedEventsFeature * FAvaMediaSynchronizedEventsFeature::GetInternalImplementation()
```

[Разбор связанной реализации](symbols-0836.md#sym-835459)

<a id="sym-834599"></a>

## DECLARE_LOG_CATEGORY_EXTERN

Plugins/VirtualProduction/Avalanche/Source/AvalancheMedia/Internal/Playable/AvaPlayableRemoteControl.h, строка 9 · prototype

```
DECLARE_LOG_CATEGORY_EXTERN(LogAvaPlayableRemoteControl,Log,All)
```

[Одноимённые определения макроса](macros.md#macro-328)

<a id="sym-834600"></a>

## UE::AvaPlayableRemoteControl::HasReadAccess

Plugins/VirtualProduction/Avalanche/Source/AvalancheMedia/Internal/Playable/AvaPlayableRemoteControl.h, строка 36 · prototype

```
bool UE::AvaPlayableRemoteControl::HasReadAccess(const TSharedPtr<const FRemoteControlEntity> & InRemoteControlEntity,FString & OutErrorText)
```

[Разбор связанной реализации](symbols-0836.md#sym-835600)

Комментарий исходника

```
Returns true if the binding is valid and access to read the property.
```

<a id="sym-834601"></a>

## UE::AvaPlayableRemoteControl::HasWriteAccess

Plugins/VirtualProduction/Avalanche/Source/AvalancheMedia/Internal/Playable/AvaPlayableRemoteControl.h, строка 39 · prototype

```
bool UE::AvaPlayableRemoteControl::HasWriteAccess(const TSharedPtr<const FRemoteControlEntity> & InRemoteControlEntity,FString & OutErrorText)
```

[Разбор связанной реализации](symbols-0836.md#sym-835601)

Комментарий исходника

```
Returns true if the binding is valid and access to write the property.
```

<a id="sym-834602"></a>

## UE::AvaPlayableRemoteControl::GetValueOfEntity

Plugins/VirtualProduction/Avalanche/Source/AvalancheMedia/Internal/Playable/AvaPlayableRemoteControl.h, строка 42 · prototype

```
EAvaPlayableRemoteControlResult UE::AvaPlayableRemoteControl::GetValueOfEntity(const TSharedPtr<const FRemoteControlEntity> & InRemoteControlEntity,TArray<uint8> & OutValue)
```

[Разбор связанной реализации](symbols-0836.md#sym-835602)

Комментарий исходника

```
Gets the value (as bytes) of the given property (remote control entity). Returns true if the operation was successful, false otherwise.
```

<a id="sym-834603"></a>

## UE::AvaPlayableRemoteControl::GetValueOfEntity

Plugins/VirtualProduction/Avalanche/Source/AvalancheMedia/Internal/Playable/AvaPlayableRemoteControl.h, строка 43 · prototype

```
EAvaPlayableRemoteControlResult UE::AvaPlayableRemoteControl::GetValueOfEntity(const TSharedPtr<const FRemoteControlEntity> & InRemoteControlEntity,FString & OutValue)
```

[Разбор связанной реализации](symbols-0836.md#sym-835603)

<a id="sym-834604"></a>

## UE::AvaPlayableRemoteControl::SetValueOfEntity

Plugins/VirtualProduction/Avalanche/Source/AvalancheMedia/Internal/Playable/AvaPlayableRemoteControl.h, строка 46 · prototype

```
EAvaPlayableRemoteControlResult UE::AvaPlayableRemoteControl::SetValueOfEntity(const TSharedPtr<FRemoteControlEntity> & InRemoteControlEntity,const TArrayView<const uint8> & InValue)
```

[Разбор связанной реализации](symbols-0836.md#sym-835604)

Комментарий исходника

```
Set the value (as bytes) of the given property (remote control entity). Returns true if the operation was successful, false otherwise.
```

<a id="sym-834605"></a>

## UE::AvaPlayableRemoteControl::SetValueOfEntity

Plugins/VirtualProduction/Avalanche/Source/AvalancheMedia/Internal/Playable/AvaPlayableRemoteControl.h, строка 47 · prototype

```
EAvaPlayableRemoteControlResult UE::AvaPlayableRemoteControl::SetValueOfEntity(const TSharedPtr<FRemoteControlEntity> & InRemoteControlEntity,const FString & InValue)
```

[Разбор связанной реализации](symbols-0836.md#sym-835605)

<a id="sym-834606"></a>

## UE::AvaPlayableRemoteControl::GetValueOfController

Plugins/VirtualProduction/Avalanche/Source/AvalancheMedia/Internal/Playable/AvaPlayableRemoteControl.h, строка 50 · prototype

```
EAvaPlayableRemoteControlResult UE::AvaPlayableRemoteControl::GetValueOfController(URCVirtualPropertyBase * InController,TArray<uint8> & OutValue)
```

[Разбор связанной реализации](symbols-0836.md#sym-835606)

Комментарий исходника

```
Gets the value (as bytes) of the given controller. Returns true if the operation was successful, false otherwise.
```

<a id="sym-834607"></a>

## UE::AvaPlayableRemoteControl::GetValueOfController

Plugins/VirtualProduction/Avalanche/Source/AvalancheMedia/Internal/Playable/AvaPlayableRemoteControl.h, строка 51 · prototype

```
EAvaPlayableRemoteControlResult UE::AvaPlayableRemoteControl::GetValueOfController(URCVirtualPropertyBase * InController,FString & OutValue)
```

[Разбор связанной реализации](symbols-0836.md#sym-835607)

<a id="sym-834608"></a>

## UE::AvaPlayableRemoteControl::SetValueOfController

Plugins/VirtualProduction/Avalanche/Source/AvalancheMedia/Internal/Playable/AvaPlayableRemoteControl.h, строка 54 · prototype

```
EAvaPlayableRemoteControlResult UE::AvaPlayableRemoteControl::SetValueOfController(URCVirtualPropertyBase * InController,const TArrayView<const uint8> & InValue)
```

[Разбор связанной реализации](symbols-0836.md#sym-835608)

Комментарий исходника

```
Set the value (as bytes) of the given controller. Returns true if the operation was successful, false otherwise.
```

<a id="sym-834609"></a>

## UE::AvaPlayableRemoteControl::SetValueOfController

Plugins/VirtualProduction/Avalanche/Source/AvalancheMedia/Internal/Playable/AvaPlayableRemoteControl.h, строка 55 · prototype

```
EAvaPlayableRemoteControlResult UE::AvaPlayableRemoteControl::SetValueOfController(URCVirtualPropertyBase * InController,const FString & InValue)
```

[Разбор связанной реализации](symbols-0836.md#sym-835609)

<a id="sym-834610"></a>

## UE::AvaPlayableRemoteControl::SetValueOfController

Plugins/VirtualProduction/Avalanche/Source/AvalancheMedia/Internal/Playable/AvaPlayableRemoteControl.h, строка 56 · prototype

```
EAvaPlayableRemoteControlResult UE::AvaPlayableRemoteControl::SetValueOfController(URCVirtualPropertyBase * InController,const FString & InValue,bool bInBehaviorsEnabled)
```

[Разбор связанной реализации](symbols-0836.md#sym-835610)

<a id="sym-834611"></a>

## UE::AvaPlayableRemoteControl::Failed

Plugins/VirtualProduction/Avalanche/Source/AvalancheMedia/Internal/Playable/AvaPlayableRemoteControl.h, строка 58 · function

```
bool UE::AvaPlayableRemoteControl::Failed(EAvaPlayableRemoteControlResult InResult)
```

Результат определяет оператор < для левого операнда InResult и правого операнда EAvaPlayableRemoteControlResult::Completed.

AST · строки 58–62

```
61 Возвращает InResult < EAvaPlayableRemoteControlResult::Completed
```

<a id="sym-834612"></a>

## UE::AvaPlayableRemoteControl::EnumToString

Plugins/VirtualProduction/Avalanche/Source/AvalancheMedia/Internal/Playable/AvaPlayableRemoteControl.h, строка 64 · prototype

```
FString UE::AvaPlayableRemoteControl::EnumToString(EAvaPlayableRemoteControlResult InValue)
```

[Разбор связанной реализации](symbols-0836.md#sym-835611)

<a id="sym-834613"></a>

## UE::AvaPlayableRemoteControl::FScopedPushControllerBehavioursEnable::FScopedPushControllerBehavioursEnable

Plugins/VirtualProduction/Avalanche/Source/AvalancheMedia/Internal/Playable/AvaPlayableRemoteControl.h, строка 73 · prototype

```
UE::AvaPlayableRemoteControl::FScopedPushControllerBehavioursEnable::FScopedPushControllerBehavioursEnable(URCVirtualPropertyBase * InVirtualProperty,bool bInBehavioursEnabled)
```

[Разбор связанной реализации](symbols-0836.md#sym-835612)

<a id="sym-834614"></a>

## UE::AvaPlayableRemoteControl::FScopedPushControllerBehavioursEnable::~FScopedPushControllerBehavioursEnable

Plugins/VirtualProduction/Avalanche/Source/AvalancheMedia/Internal/Playable/AvaPlayableRemoteControl.h, строка 74 · prototype

```
UE::AvaPlayableRemoteControl::FScopedPushControllerBehavioursEnable::~FScopedPushControllerBehavioursEnable()
```

[Разбор связанной реализации](symbols-0836.md#sym-835613)

<a id="sym-834615"></a>

## FAvaPlaybackUtils::FlushPackageLoading

Plugins/VirtualProduction/Avalanche/Source/AvalancheMedia/Internal/Playback/AvaPlaybackUtils.h, строка 22 · prototype

```
void FAvaPlaybackUtils::FlushPackageLoading(UPackage * InPackage,bool bInResetLoaders=false)
```

[Разбор связанной реализации](symbols-0837.md#sym-836631)

Комментарий исходника

```
Flushes loaded packages so the client can write to the files.
```

<a id="sym-834616"></a>

## FAvaPlaybackUtils::IsPackageDeleted

Plugins/VirtualProduction/Avalanche/Source/AvalancheMedia/Internal/Playback/AvaPlaybackUtils.h, строка 29 · prototype

```
bool FAvaPlaybackUtils::IsPackageDeleted(const UPackage * InExistingPackage)
```

[Разбор связанной реализации](symbols-0837.md#sym-836632)

Комментарий исходника

```
Checks if the given packages has been deleted on disk.
@remark With Editor only.
@return true if the package was deleted, false if the package still exists on disk.
```

<a id="sym-834617"></a>

## FAvaPlaybackUtils::PurgePackages

Plugins/VirtualProduction/Avalanche/Source/AvalancheMedia/Internal/Playback/AvaPlaybackUtils.h, строка 34 · prototype

```
void FAvaPlaybackUtils::PurgePackages(const TArray<UPackage * > & InExistingPackages)
```

[Разбор связанной реализации](symbols-0837.md#sym-836634)

Комментарий исходника

```
Purge all the objects in memory owned by the given packages.
```

<a id="sym-834618"></a>

## FAvaPlaybackUtils::ReloadPackages

Plugins/VirtualProduction/Avalanche/Source/AvalancheMedia/Internal/Playback/AvaPlaybackUtils.h, строка 41 · prototype

```
bool FAvaPlaybackUtils::ReloadPackages(const TArray<UPackage * > & InExistingPackages)
```

[Разбор связанной реализации](symbols-0837.md#sym-836636)

Комментарий исходника

```
Reloads the given package.
@remark With Editor only.
@return true if the package was reloaded.
```

<a id="sym-834619"></a>

## FAvaPlaybackUtils::IsMapAsset

Plugins/VirtualProduction/Avalanche/Source/AvalancheMedia/Internal/Playback/AvaPlaybackUtils.h, строка 49 · prototype

```
bool FAvaPlaybackUtils::IsMapAsset(const FString & InPackageName)
```

[Разбор связанной реализации](symbols-0837.md#sym-836637)

Комментарий исходника

```
@brief Determines if the asset is a map by checking the file extension.
@remark The file must exist on disk.
@param InPackageName Package name.
@return true if the file on disk is a .umap file.
```

<a id="sym-834620"></a>

## FAvaPlaybackUtils::IsPlayableAsset

Plugins/VirtualProduction/Avalanche/Source/AvalancheMedia/Internal/Playback/AvaPlaybackUtils.h, строка 56 · prototype

```
bool FAvaPlaybackUtils::IsPlayableAsset(const FAssetData & InAssetData)
```

[Разбор связанной реализации](symbols-0837.md#sym-836638)

Комментарий исходника

```
@brief Determines if the asset is a playable (can be used as template) asset, using the asset class.
@param InAssetData Asset Data
@return true if the asset is an ava playable.
```

<a id="sym-834621"></a>

## UE::AvaPlayback::Utils::GetBriefFrameInfo

Plugins/VirtualProduction/Avalanche/Source/AvalancheMedia/Internal/Playback/AvaPlaybackUtils.h, строка 65 · prototype

```
FString UE::AvaPlayback::Utils::GetBriefFrameInfo()
```

[Разбор связанной реализации](symbols-0837.md#sym-836639)

Комментарий исходника

```
Returns a compactly formatted time stamp information for the current frame.
This is to used for logging and tracing.
```

<a id="sym-834622"></a>

## UE::AvaPlayback::Utils::StaticEnumToString

Plugins/VirtualProduction/Avalanche/Source/AvalancheMedia/Internal/Playback/AvaPlaybackUtils.h, строка 68 · function

```
FString UE::AvaPlayback::Utils::StaticEnumToString(InEnumType InValue)
```

AST · строки 68–71

```
70 Возвращает StaticEnum<InEnumType>()->GetNameStringByValue(static_cast<int64>(InValue))
```

<a id="sym-834623"></a>

## UE::AvaPlayback::Utils::StreamRenderAsset

Plugins/VirtualProduction/Avalanche/Source/AvalancheMedia/Internal/Playback/AvaPlaybackUtils.h, строка 77 · prototype

```
UStreamableRenderAsset * UE::AvaPlayback::Utils::StreamRenderAsset(UObject * InObject)
```

[Разбор связанной реализации](symbols-0837.md#sym-836640)

Комментарий исходника

```
Streams in the given object if it's a streamable asset.
returns a valid pointer to the object as a render asset if the asset was streamable
```

<a id="sym-834624"></a>

## UE::AvaPlayback::Utils::CacheObjectMaterials

Plugins/VirtualProduction/Avalanche/Source/AvalancheMedia/Internal/Playback/AvaPlaybackUtils.h, строка 84 · prototype

```
bool UE::AvaPlayback::Utils::CacheObjectMaterials(UObject * InObject,FName InShaderProfile)
```

[Разбор связанной реализации](symbols-0837.md#sym-836641)

Комментарий исходника

```
Caches the materials of the given object using the material bridge api
@param InObject the object to gather and cache materials for
@param InShaderProfile the shader profile to use for caching
```

<a id="sym-834625"></a>

## UE::AvaPlayback::Utils::FAsyncAssetLoader::ProcessLoadedObject

Plugins/VirtualProduction/Avalanche/Source/AvalancheMedia/Internal/Playback/AvaPlaybackUtils.h, строка 92 · prototype

```
void UE::AvaPlayback::Utils::FAsyncAssetLoader::ProcessLoadedObject(UObject * InObject,FName InShaderProfile)
```

[Разбор связанной реализации](symbols-0837.md#sym-836642)

<a id="sym-834626"></a>

## UE::AvaPlayback::Utils::FAsyncAssetLoader::BeginLoadingAssets

Plugins/VirtualProduction/Avalanche/Source/AvalancheMedia/Internal/Playback/AvaPlaybackUtils.h, строка 100 · prototype

```
void UE::AvaPlayback::Utils::FAsyncAssetLoader::BeginLoadingAssets(const TArray<FSoftObjectPath> & InAssetsToLoad)
```

[Разбор связанной реализации](symbols-0837.md#sym-836643)

Комментарий исходника

```
@brief Issue the async load command. Returns immediately.
@param InAssetsToLoad Assets to load.

The specified asset to load will added to the current set of pending assets.
```

<a id="sym-834627"></a>

## UE::AvaPlayback::Utils::FAsyncAssetLoader::IsLoadingCompleted

Plugins/VirtualProduction/Avalanche/Source/AvalancheMedia/Internal/Playback/AvaPlaybackUtils.h, строка 103 · prototype

```
bool UE::AvaPlayback::Utils::FAsyncAssetLoader::IsLoadingCompleted() const
```

[Разбор связанной реализации](symbols-0837.md#sym-836645)

Комментарий исходника

```
Returns true when all the requested assets have finished loading.
```

<a id="sym-834628"></a>

## UE::AvaPlayback::Utils::FAsyncAssetLoader::CleanupObjectsWithCompleteMaterials

Plugins/VirtualProduction/Avalanche/Source/AvalancheMedia/Internal/Playback/AvaPlaybackUtils.h, строка 106 · prototype

```
void UE::AvaPlayback::Utils::FAsyncAssetLoader::CleanupObjectsWithCompleteMaterials() const
```

[Разбор связанной реализации](symbols-0837.md#sym-836648)

Комментарий исходника

```
Removes objects that have all their materials completed
```

<a id="sym-834629"></a>

## UE::AvaPlayback::Utils::FAsyncAssetLoader::CleanupStreamingAssets

Plugins/VirtualProduction/Avalanche/Source/AvalancheMedia/Internal/Playback/AvaPlaybackUtils.h, строка 109 · prototype

```
void UE::AvaPlayback::Utils::FAsyncAssetLoader::CleanupStreamingAssets() const
```

[Разбор связанной реализации](symbols-0837.md#sym-836646)

Комментарий исходника

```
Removes streamable render assets that have fully been streamed in
```

<a id="sym-834630"></a>

## UE::AvaPlayback::Utils::FAsyncAssetLoader::AddReferencedObjects

Plugins/VirtualProduction/Avalanche/Source/AvalancheMedia/Internal/Playback/AvaPlaybackUtils.h, строка 112 · prototype

```
void UE::AvaPlayback::Utils::FAsyncAssetLoader::AddReferencedObjects(FReferenceCollector & InCollector)
```

[Разбор связанной реализации](symbols-0837.md#sym-836650)

Комментарий исходника

```
~ Begin FGCObject
```

<a id="sym-834631"></a>

## UE::AvaPlayback::Utils::FAsyncAssetLoader::GetReferencerName

Plugins/VirtualProduction/Avalanche/Source/AvalancheMedia/Internal/Playback/AvaPlaybackUtils.h, строка 113 · prototype

```
FString UE::AvaPlayback::Utils::FAsyncAssetLoader::GetReferencerName() const
```

[Разбор связанной реализации](symbols-0837.md#sym-836651)

<a id="sym-834632"></a>

## UE::AvaPlayback::Utils::FAsyncAssetLoader::DECLARE_MULTICAST_DELEGATE

Plugins/VirtualProduction/Avalanche/Source/AvalancheMedia/Internal/Playback/AvaPlaybackUtils.h, строка 117 · prototype

```
UE::AvaPlayback::Utils::FAsyncAssetLoader::DECLARE_MULTICAST_DELEGATE(FOnLoadingCompleted)
```

Явное объявление · строки 117–117

```
Объявляет многоадресный делегат. Аргументы объявления — (FOnLoadingCompleted). Вызов макроса создаёт тип; выполнение привязанных обработчиков происходит при обращении к экземпляру делегата.
Source/Runtime/Core/Public/Delegates/DelegateCombinations.h:23  UE_PRIVATE_DECLARE_MULTICAST_DELEGATE(DelegateName, void())
```

<a id="sym-834633"></a>

## UAvaPlaybackNodeLevelPlayer::UAvaPlaybackNodeLevelPlayer

Plugins/VirtualProduction/Avalanche/Source/AvalancheMedia/Internal/Playback/Nodes/AvaPlaybackNodeLevelPlayer.h, строка 19 · prototype

```
UAvaPlaybackNodeLevelPlayer::UAvaPlaybackNodeLevelPlayer()
```

[Разбор связанной реализации](symbols-0837.md#sym-836735)

<a id="sym-834634"></a>

## UAvaPlaybackNodeLevelPlayer::RefreshNode

Plugins/VirtualProduction/Avalanche/Source/AvalancheMedia/Internal/Playback/Nodes/AvaPlaybackNodeLevelPlayer.h, строка 21 · prototype

```
void UAvaPlaybackNodeLevelPlayer::RefreshNode(bool bDryRunGraph)
```

[Разбор связанной реализации](symbols-0837.md#sym-836736)

<a id="sym-834635"></a>

## UAvaPlaybackNodeLevelPlayer::PostLoad

Plugins/VirtualProduction/Avalanche/Source/AvalancheMedia/Internal/Playback/Nodes/AvaPlaybackNodeLevelPlayer.h, строка 22 · prototype

```
void UAvaPlaybackNodeLevelPlayer::PostLoad()
```

[Разбор связанной реализации](symbols-0837.md#sym-836737)

<a id="sym-834636"></a>

## UAvaPlaybackNodeLevelPlayer::GetAsset

Plugins/VirtualProduction/Avalanche/Source/AvalancheMedia/Internal/Playback/Nodes/AvaPlaybackNodeLevelPlayer.h, строка 24 · function

```
TSoftObjectPtr<UWorld> UAvaPlaybackNodeLevelPlayer::GetAsset() const
```

AST · строки 24–24

```
24 Возвращает LevelAsset
```

<a id="sym-834637"></a>

## UAvaPlaybackNodeLevelPlayer::SetAsset

Plugins/VirtualProduction/Avalanche/Source/AvalancheMedia/Internal/Playback/Nodes/AvaPlaybackNodeLevelPlayer.h, строка 25 · prototype

```
void UAvaPlaybackNodeLevelPlayer::SetAsset(const TSoftObjectPtr<UWorld> & InAsset)
```

[Разбор связанной реализации](symbols-0837.md#sym-836738)

<a id="sym-834638"></a>

## UAvaPlaybackNodeLevelPlayer::UpdateDisplayNameText

Plugins/VirtualProduction/Avalanche/Source/AvalancheMedia/Internal/Playback/Nodes/AvaPlaybackNodeLevelPlayer.h, строка 27 · prototype

```
void UAvaPlaybackNodeLevelPlayer::UpdateDisplayNameText()
```

[Разбор связанной реализации](symbols-0837.md#sym-836739)

<a id="sym-834639"></a>

## UAvaPlaybackNodeLevelPlayer::GetAssetPath

Plugins/VirtualProduction/Avalanche/Source/AvalancheMedia/Internal/Playback/Nodes/AvaPlaybackNodeLevelPlayer.h, строка 29 · function

```
const FSoftObjectPath & UAvaPlaybackNodeLevelPlayer::GetAssetPath() const
```

Возвращает результат LevelAsset.ToSoftObjectPath без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

Границы Ctags · строки 29–29

```
29 Возвращает LevelAsset.ToSoftObjectPath()
```

<a id="sym-834640"></a>

## UAvaPlaybackNodeLevelPlayer::GetAssetPtr

Plugins/VirtualProduction/Avalanche/Source/AvalancheMedia/Internal/Playback/Nodes/AvaPlaybackNodeLevelPlayer.h, строка 31 · prototype

```
FAvaSoftAssetPtr UAvaPlaybackNodeLevelPlayer::GetAssetPtr() const
```

[Разбор связанной реализации](symbols-0837.md#sym-836740)

<a id="sym-834641"></a>

## FAvaRundownManagedInstance::UE_AVA_INHERITS

Plugins/VirtualProduction/Avalanche/Source/AvalancheMedia/Internal/Rundown/AvaRundownManagedInstance.h, строка 20 · prototype

```
FAvaRundownManagedInstance::UE_AVA_INHERITS(FAvaRundownManagedInstance,IAvaTypeCastable)
```

[Одноимённые определения макроса](macros.md#macro-1898)

<a id="sym-834642"></a>

## FAvaRundownManagedInstance::FAvaRundownManagedInstance

Plugins/VirtualProduction/Avalanche/Source/AvalancheMedia/Internal/Rundown/AvaRundownManagedInstance.h, строка 22 · prototype

```
FAvaRundownManagedInstance::FAvaRundownManagedInstance(FAvaRundownManagedInstanceCache * InParentCache,const FSoftObjectPath & InAssetPath)
```

[Разбор связанной реализации](symbols-0838.md#sym-837073)

<a id="sym-834643"></a>

## FAvaRundownManagedInstance::IsValid

Plugins/VirtualProduction/Avalanche/Source/AvalancheMedia/Internal/Rundown/AvaRundownManagedInstance.h, строка 26 · function

```
bool FAvaRundownManagedInstance::IsValid() const
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 26–26

```
26 Возвращает false
```

<a id="sym-834644"></a>

## FAvaRundownManagedInstance::GetRemoteControlPreset

Plugins/VirtualProduction/Avalanche/Source/AvalancheMedia/Internal/Rundown/AvaRundownManagedInstance.h, строка 29 · function

```
URemoteControlPreset * FAvaRundownManagedInstance::GetRemoteControlPreset() const
```

Возвращает пустой указатель при каждом вызове этой реализации.

AST · строки 29–29

```
29 Возвращает nullptr
```

<a id="sym-834645"></a>

## FAvaRundownManagedInstance::GetDefaultRemoteControlValues

Plugins/VirtualProduction/Avalanche/Source/AvalancheMedia/Internal/Rundown/AvaRundownManagedInstance.h, строка 32 · function

```
const FAvaPlayableRemoteControlValues & FAvaRundownManagedInstance::GetDefaultRemoteControlValues() const
```

Границы Ctags · строки 32–32

```
32 Возвращает DefaultRemoteControlValues
```

<a id="sym-834646"></a>

## FAvaRundownManagedInstance::GetRemoteControlPresetInfo

Plugins/VirtualProduction/Avalanche/Source/AvalancheMedia/Internal/Rundown/AvaRundownManagedInstance.h, строка 35 · function

```
const FAvaPlayableRemoteControlPresetInfo & FAvaRundownManagedInstance::GetRemoteControlPresetInfo() const
```

Границы Ctags · строки 35–39

```
37 Возвращает RemoteControlPresetInfo && !RemoteControlPresetInfo->IsDirty() ? *RemoteControlPresetInfo : GetRemoteControlPresetInfoFromCache(GetRemoteControlPreset())
```

<a id="sym-834647"></a>

## FAvaRundownManagedInstance::GetSceneInterface

Plugins/VirtualProduction/Avalanche/Source/AvalancheMedia/Internal/Rundown/AvaRundownManagedInstance.h, строка 42 · function

```
IAvaSceneInterface * FAvaRundownManagedInstance::GetSceneInterface() const
```

Возвращает пустой указатель при каждом вызове этой реализации.

AST · строки 42–42

```
42 Возвращает nullptr
```

<a id="sym-834648"></a>

## FAvaRundownManagedInstance::GetSourceAssetPath

Plugins/VirtualProduction/Avalanche/Source/AvalancheMedia/Internal/Rundown/AvaRundownManagedInstance.h, строка 44 · function

```
const FSoftObjectPath & FAvaRundownManagedInstance::GetSourceAssetPath() const
```

Границы Ctags · строки 44–44

```
44 Возвращает SourceAssetPath
```

<a id="sym-834649"></a>

## FAvaRundownManagedInstance::SetCurrentRundownPageForEvents

Plugins/VirtualProduction/Avalanche/Source/AvalancheMedia/Internal/Rundown/AvaRundownManagedInstance.h, строка 47 · prototype

```
void FAvaRundownManagedInstance::SetCurrentRundownPageForEvents(UAvaRundown * InRundown,int32 InPageId)
```

[Разбор связанной реализации](symbols-0838.md#sym-837075)

Комментарий исходника

```
Set the current rundown page for routing controller events from this managed instance.
```

<a id="sym-834650"></a>

## FAvaRundownManagedInstance::GetRundownForEvents

Plugins/VirtualProduction/Avalanche/Source/AvalancheMedia/Internal/Rundown/AvaRundownManagedInstance.h, строка 50 · function

```
UAvaRundown * FAvaRundownManagedInstance::GetRundownForEvents() const
```

Возвращает результат RundownForEvents.Get без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 50–53

```
52 Возвращает RundownForEvents.Get()
```

<a id="sym-834651"></a>

## FAvaRundownManagedInstance::GetActivePageIdForEvents

Plugins/VirtualProduction/Avalanche/Source/AvalancheMedia/Internal/Rundown/AvaRundownManagedInstance.h, строка 56 · function

```
int32 FAvaRundownManagedInstance::GetActivePageIdForEvents() const
```

AST · строки 56–59

```
58 Возвращает ActivePageId
```

<a id="sym-834652"></a>

## FAvaRundownManagedInstance::GetRemoteControlPresetInfoFromCache

Plugins/VirtualProduction/Avalanche/Source/AvalancheMedia/Internal/Rundown/AvaRundownManagedInstance.h, строка 62 · prototype

```
FAvaPlayableRemoteControlPresetInfo & FAvaRundownManagedInstance::GetRemoteControlPresetInfoFromCache(URemoteControlPreset * InRemoteControlPreset) const
```

[Разбор связанной реализации](symbols-0838.md#sym-837077)

<a id="sym-834653"></a>

## FAvaRundownManagedInstance::InvalidateFromCache

Plugins/VirtualProduction/Avalanche/Source/AvalancheMedia/Internal/Rundown/AvaRundownManagedInstance.h, строка 63 · prototype

```
void FAvaRundownManagedInstance::InvalidateFromCache()
```

[Разбор связанной реализации](symbols-0838.md#sym-837076)

<a id="sym-834654"></a>

## FAvaRundownManagedInstance::RegisterSourceRemoteControlPresetDelegates

Plugins/VirtualProduction/Avalanche/Source/AvalancheMedia/Internal/Rundown/AvaRundownManagedInstance.h, строка 65 · prototype

```
void FAvaRundownManagedInstance::RegisterSourceRemoteControlPresetDelegates(URemoteControlPreset * InSourceRemoteControlPreset)
```

[Разбор связанной реализации](symbols-0838.md#sym-837078)

<a id="sym-834655"></a>

## FAvaRundownManagedInstance::UnregisterSourceRemoteControlPresetDelegates

Plugins/VirtualProduction/Avalanche/Source/AvalancheMedia/Internal/Rundown/AvaRundownManagedInstance.h, строка 66 · prototype

```
void FAvaRundownManagedInstance::UnregisterSourceRemoteControlPresetDelegates(URemoteControlPreset * InSourceRemoteControlPreset) const
```

[Разбор связанной реализации](symbols-0838.md#sym-837079)

<a id="sym-834656"></a>

## FAvaRundownManagedInstance::RegisterManagedRemoteControlPresetDelegates

Plugins/VirtualProduction/Avalanche/Source/AvalancheMedia/Internal/Rundown/AvaRundownManagedInstance.h, строка 67 · prototype

```
void FAvaRundownManagedInstance::RegisterManagedRemoteControlPresetDelegates(URemoteControlPreset * InManagedRemoteControlPreset)
```

[Разбор связанной реализации](symbols-0838.md#sym-837080)

<a id="sym-834657"></a>

## FAvaRundownManagedInstance::UnregisterManagedRemoteControlPresetDelegates

Plugins/VirtualProduction/Avalanche/Source/AvalancheMedia/Internal/Rundown/AvaRundownManagedInstance.h, строка 68 · prototype

```
void FAvaRundownManagedInstance::UnregisterManagedRemoteControlPresetDelegates(URemoteControlPreset * InManagedRemoteControlPreset) const
```

[Разбор связанной реализации](symbols-0838.md#sym-837081)

<a id="sym-834658"></a>

## FAvaRundownManagedInstance::OnSourceRemoteControlEntitiesExposed

Plugins/VirtualProduction/Avalanche/Source/AvalancheMedia/Internal/Rundown/AvaRundownManagedInstance.h, строка 70 · prototype

```
void FAvaRundownManagedInstance::OnSourceRemoteControlEntitiesExposed(URemoteControlPreset * InSourcePreset,const FGuid & InEntityId)
```

[Разбор связанной реализации](symbols-0838.md#sym-837082)

<a id="sym-834659"></a>

## FAvaRundownManagedInstance::OnSourceRemoteControlEntitiesUnexposed

Plugins/VirtualProduction/Avalanche/Source/AvalancheMedia/Internal/Rundown/AvaRundownManagedInstance.h, строка 71 · prototype

```
void FAvaRundownManagedInstance::OnSourceRemoteControlEntitiesUnexposed(URemoteControlPreset * InSourcePreset,const FGuid & InEntityId)
```

[Разбор связанной реализации](symbols-0838.md#sym-837083)

<a id="sym-834660"></a>

## FAvaRundownManagedInstance::OnSourceRemoteControlEntitiesUpdated

Plugins/VirtualProduction/Avalanche/Source/AvalancheMedia/Internal/Rundown/AvaRundownManagedInstance.h, строка 72 · prototype

```
void FAvaRundownManagedInstance::OnSourceRemoteControlEntitiesUpdated(URemoteControlPreset * InSourcePreset,const TSet<FGuid> & InModifiedEntities)
```

[Разбор связанной реализации](symbols-0838.md#sym-837084)

<a id="sym-834661"></a>

## FAvaRundownManagedInstance::OnSourceRemoteControlExposedPropertiesModified

Plugins/VirtualProduction/Avalanche/Source/AvalancheMedia/Internal/Rundown/AvaRundownManagedInstance.h, строка 73 · prototype

```
void FAvaRundownManagedInstance::OnSourceRemoteControlExposedPropertiesModified(URemoteControlPreset * InSourcePreset,const TSet<FGuid> & InModifiedProperties)
```

[Разбор связанной реализации](symbols-0838.md#sym-837085)

<a id="sym-834662"></a>

## FAvaRundownManagedInstance::OnSourceRemoteControlControllerAdded

Plugins/VirtualProduction/Avalanche/Source/AvalancheMedia/Internal/Rundown/AvaRundownManagedInstance.h, строка 74 · prototype

```
void FAvaRundownManagedInstance::OnSourceRemoteControlControllerAdded(URemoteControlPreset * InSourcePreset,const FName NewControllerName,const FGuid & InControllerId)
```

[Разбор связанной реализации](symbols-0838.md#sym-837086)

<a id="sym-834663"></a>

## FAvaRundownManagedInstance::OnSourceRemoteControlControllerRemoved

Plugins/VirtualProduction/Avalanche/Source/AvalancheMedia/Internal/Rundown/AvaRundownManagedInstance.h, строка 75 · prototype

```
void FAvaRundownManagedInstance::OnSourceRemoteControlControllerRemoved(URemoteControlPreset * InSourcePreset,const FGuid & InControllerId)
```

[Разбор связанной реализации](symbols-0838.md#sym-837087)

<a id="sym-834664"></a>

## FAvaRundownManagedInstance::OnSourceRemoteControlControllerRenamed

Plugins/VirtualProduction/Avalanche/Source/AvalancheMedia/Internal/Rundown/AvaRundownManagedInstance.h, строка 76 · prototype

```
void FAvaRundownManagedInstance::OnSourceRemoteControlControllerRenamed(URemoteControlPreset * InSourcePreset,const FName InOldLabel,const FName InNewLabel)
```

[Разбор связанной реализации](symbols-0838.md#sym-837088)

<a id="sym-834665"></a>

## FAvaRundownManagedInstance::OnSourceRemoteControlControllerModified

Plugins/VirtualProduction/Avalanche/Source/AvalancheMedia/Internal/Rundown/AvaRundownManagedInstance.h, строка 77 · prototype

```
void FAvaRundownManagedInstance::OnSourceRemoteControlControllerModified(URemoteControlPreset * InSourcePreset,const TSet<FGuid> & InModifiedControllerIds)
```

[Разбор связанной реализации](symbols-0838.md#sym-837089)

<a id="sym-834666"></a>

## FAvaRundownManagedInstance::OnManagedRemoteControlControllerModified

Plugins/VirtualProduction/Avalanche/Source/AvalancheMedia/Internal/Rundown/AvaRundownManagedInstance.h, строка 79 · prototype

```
void FAvaRundownManagedInstance::OnManagedRemoteControlControllerModified(URemoteControlPreset * InPreset,const TSet<FGuid> & InModifiedControllerIds)
```

[Разбор связанной реализации](symbols-0838.md#sym-837090)

<a id="sym-834667"></a>

## FAvaRundownManagedInstanceCache::FAvaRundownManagedInstanceCache

Plugins/VirtualProduction/Avalanche/Source/AvalancheMedia/Internal/Rundown/AvaRundownManagedInstanceCache.h, строка 26 · prototype

```
FAvaRundownManagedInstanceCache::FAvaRundownManagedInstanceCache()
```

[Разбор связанной реализации](symbols-0838.md#sym-837091)

<a id="sym-834668"></a>

## FAvaRundownManagedInstanceCache::~FAvaRundownManagedInstanceCache

Plugins/VirtualProduction/Avalanche/Source/AvalancheMedia/Internal/Rundown/AvaRundownManagedInstanceCache.h, строка 27 · prototype

```
FAvaRundownManagedInstanceCache::~FAvaRundownManagedInstanceCache()
```

[Разбор связанной реализации](symbols-0838.md#sym-837092)

<a id="sym-834669"></a>

## FAvaRundownManagedInstanceCache::GetOrLoadInstance

Plugins/VirtualProduction/Avalanche/Source/AvalancheMedia/Internal/Rundown/AvaRundownManagedInstanceCache.h, строка 33 · prototype

```
TSharedPtr<FAvaRundownManagedInstance> FAvaRundownManagedInstanceCache::GetOrLoadInstance(const FSoftObjectPath & InAssetPath)
```

[Разбор связанной реализации](symbols-0838.md#sym-837093)

Комментарий исходника

```
Retrieves elements from the cache or load a new one if not present.
If the cache size is exceeded, the oldest elements are going to be flushed.
```

<a id="sym-834670"></a>

## FAvaRundownManagedInstanceCache::InvalidateNoDelete

Plugins/VirtualProduction/Avalanche/Source/AvalancheMedia/Internal/Rundown/AvaRundownManagedInstanceCache.h, строка 39 · prototype

```
void FAvaRundownManagedInstanceCache::InvalidateNoDelete(const FSoftObjectPath & InAssetPath)
```

[Разбор связанной реализации](symbols-0838.md#sym-837094)

Комментарий исходника

```
Invalidates a cached entry without deleting it immediately.
It will be deleted and reloaded on the next access query.
```

<a id="sym-834671"></a>

## FAvaRundownManagedInstanceCache::Invalidate

Plugins/VirtualProduction/Avalanche/Source/AvalancheMedia/Internal/Rundown/AvaRundownManagedInstanceCache.h, строка 44 · prototype

```
void FAvaRundownManagedInstanceCache::Invalidate(const FSoftObjectPath & InAssetPath)
```

[Разбор связанной реализации](symbols-0838.md#sym-837095)

Комментарий исходника

```
Invalidates a cached entry. The entry may be deleted as a result.
```

<a id="sym-834672"></a>

## FAvaRundownManagedInstanceCache::DECLARE_MULTICAST_DELEGATE_OneParam

Plugins/VirtualProduction/Avalanche/Source/AvalancheMedia/Internal/Rundown/AvaRundownManagedInstanceCache.h, строка 50 · prototype

```
FAvaRundownManagedInstanceCache::DECLARE_MULTICAST_DELEGATE_OneParam(FOnEntryInvalidated,const FSoftObjectPath &)
```

Явное объявление · строки 50–50

```
Объявляет многоадресный делегат. Аргументы объявления — (FOnEntryInvalidated,const FSoftObjectPath &). Вызов макроса создаёт тип; выполнение привязанных обработчиков происходит при обращении к экземпляру делегата.
Source/Runtime/Core/Public/Delegates/DelegateCombinations.h:49  UE_PRIVATE_DECLARE_MULTICAST_DELEGATE(DelegateName, void(Param1Type))
```

<a id="sym-834673"></a>

## FAvaRundownManagedInstanceCache::GetMaximumCacheSize

Plugins/VirtualProduction/Avalanche/Source/AvalancheMedia/Internal/Rundown/AvaRundownManagedInstanceCache.h, строка 56 · prototype

```
int32 FAvaRundownManagedInstanceCache::GetMaximumCacheSize() const
```

[Разбор связанной реализации](symbols-0838.md#sym-837096)

Комментарий исходника

```
Get the maximum size of the cache beyond witch it will start flushing elements.
```

<a id="sym-834674"></a>

## FAvaRundownManagedInstanceCache::Flush

Plugins/VirtualProduction/Avalanche/Source/AvalancheMedia/Internal/Rundown/AvaRundownManagedInstanceCache.h, строка 61 · prototype

```
void FAvaRundownManagedInstanceCache::Flush(const FSoftObjectPath & InAssetPath)
```

[Разбор связанной реализации](symbols-0838.md#sym-837097)

Комментарий исходника

```
Flush specified entry from the cache.
```

<a id="sym-834675"></a>

## FAvaRundownManagedInstanceCache::Flush

Plugins/VirtualProduction/Avalanche/Source/AvalancheMedia/Internal/Rundown/AvaRundownManagedInstanceCache.h, строка 66 · prototype

```
void FAvaRundownManagedInstanceCache::Flush()
```

[Разбор связанной реализации](symbols-0838.md#sym-837098)

Комментарий исходника

```
Flush all unused entries from the cache.
```

<a id="sym-834676"></a>

## FAvaRundownManagedInstanceCache::TrimCache

Plugins/VirtualProduction/Avalanche/Source/AvalancheMedia/Internal/Rundown/AvaRundownManagedInstanceCache.h, строка 71 · prototype

```
void FAvaRundownManagedInstanceCache::TrimCache()
```

[Разбор связанной реализации](symbols-0838.md#sym-837100)

Комментарий исходника

```
Trim the cache elements that exceed the cache capacity according to LRU replacement policy.
```

<a id="sym-834677"></a>

## FAvaRundownManagedInstanceCache::FinishPendingActions

Plugins/VirtualProduction/Avalanche/Source/AvalancheMedia/Internal/Rundown/AvaRundownManagedInstanceCache.h, строка 77 · prototype

```
void FAvaRundownManagedInstanceCache::FinishPendingActions()
```

[Разбор связанной реализации](symbols-0838.md#sym-837101)

Комментарий исходника

```
Perform any pending actions, such has removing invalidated entries. This may lead to
objects being deleted.
```

<a id="sym-834678"></a>

## FAvaRundownManagedInstanceCache::GetManagedInstancesForPage

Plugins/VirtualProduction/Avalanche/Source/AvalancheMedia/Internal/Rundown/AvaRundownManagedInstanceCache.h, строка 85 · prototype

```
TArray<TSharedPtr<FAvaRundownManagedInstance>> FAvaRundownManagedInstanceCache::GetManagedInstancesForPage(const UAvaRundown * InRundown,const FAvaRundownPage & InPage)
```

[Разбор связанной реализации](symbols-0838.md#sym-837102)

Комментарий исходника

```
Utility function to get all the managed instances for a given page, including all sub-pages in case of a combo page. 
@param InRundown Rundown owning the current page.
@param InPage Page to get the assets from.
@return managed asset instances for the given page.
```

<a id="sym-834679"></a>

## FAvaRundownManagedInstanceCache::GetManagedHandlesForPage

Plugins/VirtualProduction/Avalanche/Source/AvalancheMedia/Internal/Rundown/AvaRundownManagedInstanceCache.h, строка 96 · prototype

```
FAvaRundownManagedInstanceHandles FAvaRundownManagedInstanceCache::GetManagedHandlesForPage(UAvaRundown * InRundown,const FAvaRundownPage & InPage)
```

[Разбор связанной реализации](symbols-0838.md#sym-837103)

Комментарий исходника

```
Utility function to acquire all the managed instances for a given page, including all sub-pages in case of a combo page.
This will register the given rundown page for controller events routing in the managed instances (potentially overriding
previous rundown or page).

@param InRundown Rundown owning the current page.
@param InPage Page to get the assets from.
@return managed asset instance handles for the given page.
```

<a id="sym-834680"></a>

## FAvaRundownManagedInstanceCache::RemovePendingInvalidatedPaths

Plugins/VirtualProduction/Avalanche/Source/AvalancheMedia/Internal/Rundown/AvaRundownManagedInstanceCache.h, строка 99 · prototype

```
void FAvaRundownManagedInstanceCache::RemovePendingInvalidatedPaths()
```

[Разбор связанной реализации](symbols-0838.md#sym-837104)

<a id="sym-834681"></a>

## FAvaRundownManagedInstanceCache::RemoveEntry

Plugins/VirtualProduction/Avalanche/Source/AvalancheMedia/Internal/Rundown/AvaRundownManagedInstanceCache.h, строка 100 · prototype

```
void FAvaRundownManagedInstanceCache::RemoveEntry(const FSoftObjectPath & InAssetPath)
```

[Разбор связанной реализации](symbols-0838.md#sym-837105)

<a id="sym-834682"></a>

## FAvaRundownManagedInstanceCache::RemoveEntries

Plugins/VirtualProduction/Avalanche/Source/AvalancheMedia/Internal/Rundown/AvaRundownManagedInstanceCache.h, строка 101 · prototype

```
void FAvaRundownManagedInstanceCache::RemoveEntries(TFunctionRef<bool (const FSoftObjectPath &,const TSharedPtr<FAvaRundownManagedInstance> &)> InRemovePredicate,bool bInNotify)
```

[Разбор связанной реализации](symbols-0838.md#sym-837106)

<a id="sym-834683"></a>

## FAvaRundownManagedInstanceCache::OnPackageSaved

Plugins/VirtualProduction/Avalanche/Source/AvalancheMedia/Internal/Rundown/AvaRundownManagedInstanceCache.h, строка 103 · prototype

```
void FAvaRundownManagedInstanceCache::OnPackageSaved(const FString & InPackageFileName,UPackage * InPackage,FObjectPostSaveContext InObjectSaveContext)
```

[Разбор связанной реализации](symbols-0838.md#sym-837107)

<a id="sym-834684"></a>

## FAvaRundownManagedInstanceCache::OnAvaSyncPackageModified

Plugins/VirtualProduction/Avalanche/Source/AvalancheMedia/Internal/Rundown/AvaRundownManagedInstanceCache.h, строка 104 · prototype

```
void FAvaRundownManagedInstanceCache::OnAvaSyncPackageModified(IAvaMediaSyncProvider * InAvaMediaSyncProvider,const FName & InPackageName)
```

[Разбор связанной реализации](symbols-0838.md#sym-837108)

<a id="sym-834685"></a>

## FAvaRundownManagedInstanceCache::OnAssetRemoved

Plugins/VirtualProduction/Avalanche/Source/AvalancheMedia/Internal/Rundown/AvaRundownManagedInstanceCache.h, строка 105 · prototype

```
void FAvaRundownManagedInstanceCache::OnAssetRemoved(const FAssetData & InAssetData)
```

[Разбор связанной реализации](symbols-0838.md#sym-837109)

<a id="sym-834686"></a>

## FAvaRundownManagedInstanceCache::OnPackageModified

Plugins/VirtualProduction/Avalanche/Source/AvalancheMedia/Internal/Rundown/AvaRundownManagedInstanceCache.h, строка 106 · prototype

```
void FAvaRundownManagedInstanceCache::OnPackageModified(const FName & InPackageName)
```

[Разбор связанной реализации](symbols-0838.md#sym-837110)

<a id="sym-834687"></a>

## FAvaRundownManagedInstanceCache::OnSettingChanged

Plugins/VirtualProduction/Avalanche/Source/AvalancheMedia/Internal/Rundown/AvaRundownManagedInstanceCache.h, строка 107 · prototype

```
void FAvaRundownManagedInstanceCache::OnSettingChanged(UObject *,struct FPropertyChangedEvent &)
```

[Разбор связанной реализации](symbols-0838.md#sym-837112)

<a id="sym-834688"></a>

## FAvaRundownManagedInstanceHandles::FAvaRundownManagedInstanceHandles

Plugins/VirtualProduction/Avalanche/Source/AvalancheMedia/Internal/Rundown/AvaRundownManagedInstanceHandle.h, строка 25 · prototype

```
FAvaRundownManagedInstanceHandles::FAvaRundownManagedInstanceHandles()
```

Явное объявление · строки 25–25

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-834689"></a>

## FAvaRundownManagedInstanceHandles::FAvaRundownManagedInstanceHandles

Plugins/VirtualProduction/Avalanche/Source/AvalancheMedia/Internal/Rundown/AvaRundownManagedInstanceHandle.h, строка 31 · prototype

```
UE_API FAvaRundownManagedInstanceHandles::FAvaRundownManagedInstanceHandles(const TArray<TSharedPtr<FAvaRundownManagedInstance>> & InInstances,UAvaRundown * InRundown,int32 InPageId)
```

[Разбор связанной реализации](symbols-0838.md#sym-837115)

Комментарий исходника

```
The constructor will register the given rundown page for controller events routing in the managed instances (potentially overriding
previous rundown or page).
```

<a id="sym-834690"></a>

## FAvaRundownManagedInstanceHandles::FAvaRundownManagedInstanceHandles

Plugins/VirtualProduction/Avalanche/Source/AvalancheMedia/Internal/Rundown/AvaRundownManagedInstanceHandle.h, строка 33 · prototype

```
FAvaRundownManagedInstanceHandles::FAvaRundownManagedInstanceHandles(const FAvaRundownManagedInstanceHandles & InOther)
```

Явное объявление · строки 33–33

```
Функция явно удалена (= delete). Использование выбранной перегрузки недопустимо.
```

<a id="sym-834691"></a>

## FAvaRundownManagedInstanceHandles::operator =

Plugins/VirtualProduction/Avalanche/Source/AvalancheMedia/Internal/Rundown/AvaRundownManagedInstanceHandle.h, строка 34 · prototype

```
FAvaRundownManagedInstanceHandles & FAvaRundownManagedInstanceHandles::operator =(const FAvaRundownManagedInstanceHandles & InOther)
```

Явное объявление · строки 34–34

```
Оператор явно удалён. Выражение, для которого разрешение перегрузки выбирает этот оператор, недопустимо.
```

<a id="sym-834692"></a>

## FAvaRundownManagedInstanceHandles::FAvaRundownManagedInstanceHandles

Plugins/VirtualProduction/Avalanche/Source/AvalancheMedia/Internal/Rundown/AvaRundownManagedInstanceHandle.h, строка 36 · function

```
FAvaRundownManagedInstanceHandles::FAvaRundownManagedInstanceHandles(FAvaRundownManagedInstanceHandles && InOther)
```

AST · строки 36–39

```
38 Записывает в *this значение MoveTemp(InOther)
```

<a id="sym-834693"></a>

## FAvaRundownManagedInstanceHandles::operator =

Plugins/VirtualProduction/Avalanche/Source/AvalancheMedia/Internal/Rundown/AvaRundownManagedInstanceHandle.h, строка 42 · prototype

```
UE_API FAvaRundownManagedInstanceHandles & FAvaRundownManagedInstanceHandles::operator =(FAvaRundownManagedInstanceHandles && InOther)
```

[Разбор связанной реализации](symbols-0838.md#sym-837117)

Комментарий исходника

```
Move operator handles unregistering instances if needed.
```

<a id="sym-834694"></a>

## FAvaRundownManagedInstanceHandles::~FAvaRundownManagedInstanceHandles

Plugins/VirtualProduction/Avalanche/Source/AvalancheMedia/Internal/Rundown/AvaRundownManagedInstanceHandle.h, строка 44 · function

```
FAvaRundownManagedInstanceHandles::~FAvaRundownManagedInstanceHandles()
```

Передаёт управление Reset без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 44–47

```
46 Вызывает Reset()
```

<a id="sym-834695"></a>

## FAvaRundownManagedInstanceHandles::IsEmpty

Plugins/VirtualProduction/Avalanche/Source/AvalancheMedia/Internal/Rundown/AvaRundownManagedInstanceHandle.h, строка 49 · function

```
bool FAvaRundownManagedInstanceHandles::IsEmpty() const
```

Возвращает результат Instances.IsEmpty без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 49–52

```
51 Возвращает Instances.IsEmpty()
```

<a id="sym-834696"></a>

## FAvaRundownManagedInstanceHandles::Num

Plugins/VirtualProduction/Avalanche/Source/AvalancheMedia/Internal/Rundown/AvaRundownManagedInstanceHandle.h, строка 54 · function

```
int32 FAvaRundownManagedInstanceHandles::Num() const
```

Возвращает результат Instances.Num без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 54–57

```
56 Возвращает Instances.Num()
```

<a id="sym-834697"></a>

## FAvaRundownManagedInstanceHandles::Reset

Plugins/VirtualProduction/Avalanche/Source/AvalancheMedia/Internal/Rundown/AvaRundownManagedInstanceHandle.h, строка 62 · prototype

```
UE_API void FAvaRundownManagedInstanceHandles::Reset()
```

[Разбор связанной реализации](symbols-0838.md#sym-837116)

Комментарий исходника

```
Unregisters the rundown from the instances (only if it hasn't been overriden already) and resets the array of instances.
```

<a id="sym-834698"></a>

## FAvaRundownPlaybackUtils::IsPageIdValid

Plugins/VirtualProduction/Avalanche/Source/AvalancheMedia/Internal/Rundown/AvaRundownPlaybackUtils.h, строка 11 · function

```
bool FAvaRundownPlaybackUtils::IsPageIdValid(int32 InPageId)
```

Результат определяет оператор != для левого операнда InPageId и правого операнда FAvaRundownPage::InvalidPageId.

AST · строки 11–14

```
13 Возвращает InPageId != FAvaRundownPage::InvalidPageId
```

<a id="sym-834699"></a>

## FAvaRundownPlaybackUtils::GetPageIdToPlayNext

Plugins/VirtualProduction/Avalanche/Source/AvalancheMedia/Internal/Rundown/AvaRundownPlaybackUtils.h, строка 16 · prototype

```
int32 FAvaRundownPlaybackUtils::GetPageIdToPlayNext(const UAvaRundown * InRundown,const FAvaRundownPageListReference & InPageListReference,bool bInPreview,FName InPreviewChannelName)
```

[Разбор связанной реализации](symbols-0838.md#sym-837265)

<a id="sym-834700"></a>

## FAvaRundownPlaybackUtils::GetPagesToTakeToProgram

Plugins/VirtualProduction/Avalanche/Source/AvalancheMedia/Internal/Rundown/AvaRundownPlaybackUtils.h, строка 18 · prototype

```
TArray<int32> FAvaRundownPlaybackUtils::GetPagesToTakeToProgram(const UAvaRundown * InRundown,const TArray<int32> & InSelectedPageIds,FName InPreviewChannel=NAME_None)
```

[Разбор связанной реализации](symbols-0838.md#sym-837266)

<a id="sym-834701"></a>

## FAvaRundownPlaybackUtils::AddTagHandleUnique

Plugins/VirtualProduction/Avalanche/Source/AvalancheMedia/Internal/Rundown/AvaRundownPlaybackUtils.h, строка 21 · function

```
void FAvaRundownPlaybackUtils::AddTagHandleUnique(TArray<FAvaTagHandle> & InTagHandles,const FAvaTagHandle & InTagHandleToAdd)
```

AST · строки 21–32

```
23 Объявляет — const bool bTagAlreadyAdded = InTagHandles.ContainsByPredicate([&InTagHandleToAdd](const FAvaTagHandle& InTagHandle) { return InTagHandle.MatchesExact(InTagHandleToAdd); // Exact math: Source and TagId. });
28 Если (!bTagAlreadyAdded)
30   Вызывает InTagHandles.Add(InTagHandleToAdd)
```

<a id="sym-834702"></a>

## FAvaRundownPlaybackUtils::AddTagHandleUnique::__anon262a3fb20102

Plugins/VirtualProduction/Avalanche/Source/AvalancheMedia/Internal/Rundown/AvaRundownPlaybackUtils.h, строка 24 · function

```
FAvaRundownPlaybackUtils::AddTagHandleUnique::__anon262a3fb20102(const FAvaTagHandle& InTagHandle)
```

Лямбда AST · строки 24–26

```
23 Захват лямбды — [&InTagHandleToAdd]
25 Возвращает InTagHandle.MatchesExact(InTagHandleToAdd)
```

<a id="sym-834703"></a>

## UE::AvaMedia::RundownSerializationUtils::SaveRundownToJson

Plugins/VirtualProduction/Avalanche/Source/AvalancheMedia/Internal/Rundown/AvaRundownSerializationUtils.h, строка 16 · prototype

```
bool UE::AvaMedia::RundownSerializationUtils::SaveRundownToJson(const UAvaRundown * InRundown,FArchive & InArchive,FText & OutErrorMessage)
```

[Разбор связанной реализации](symbols-0838.md#sym-837279)

<a id="sym-834704"></a>

## UE::AvaMedia::RundownSerializationUtils::SaveRundownToJson

Plugins/VirtualProduction/Avalanche/Source/AvalancheMedia/Internal/Rundown/AvaRundownSerializationUtils.h, строка 17 · prototype

```
bool UE::AvaMedia::RundownSerializationUtils::SaveRundownToJson(const UAvaRundown * InRundown,const TCHAR * InFilepath,FText & OutErrorMessage)
```

[Разбор связанной реализации](symbols-0838.md#sym-837280)

<a id="sym-834705"></a>

## UE::AvaMedia::RundownSerializationUtils::LoadRundownFromJson

Plugins/VirtualProduction/Avalanche/Source/AvalancheMedia/Internal/Rundown/AvaRundownSerializationUtils.h, строка 19 · prototype

```
bool UE::AvaMedia::RundownSerializationUtils::LoadRundownFromJson(UAvaRundown * InRundown,FArchive & InArchive,FText & OutErrorMessage)
```

[Разбор связанной реализации](symbols-0838.md#sym-837281)

<a id="sym-834706"></a>

## UE::AvaMedia::RundownSerializationUtils::LoadRundownFromJson

Plugins/VirtualProduction/Avalanche/Source/AvalancheMedia/Internal/Rundown/AvaRundownSerializationUtils.h, строка 20 · prototype

```
bool UE::AvaMedia::RundownSerializationUtils::LoadRundownFromJson(UAvaRundown * InRundown,const TCHAR * InFilepath,FText & OutErrorMessage)
```

[Разбор связанной реализации](symbols-0838.md#sym-837282)

<a id="sym-834707"></a>

## UE::AvaMedia::RundownSerializationUtils::SerializeRundownPageCommandToJsonString

Plugins/VirtualProduction/Avalanche/Source/AvalancheMedia/Internal/Rundown/AvaRundownSerializationUtils.h, строка 22 · prototype

```
bool UE::AvaMedia::RundownSerializationUtils::SerializeRundownPageCommandToJsonString(const FAvaRundownPageCommand * InRundownPageCommand,UStruct & InStruct,FString & OutString)
```

[Разбор связанной реализации](symbols-0838.md#sym-837283)

<a id="sym-834708"></a>

## UE::AvaMedia::RundownSerializationUtils::DeserializeRundownPageCommandFromJson

Plugins/VirtualProduction/Avalanche/Source/AvalancheMedia/Internal/Rundown/AvaRundownSerializationUtils.h, строка 23 · prototype

```
bool UE::AvaMedia::RundownSerializationUtils::DeserializeRundownPageCommandFromJson(FAvaRundownPageCommand * InRundownPageCommand,UStruct & InStruct,const FString & InString)
```

[Разбор связанной реализации](symbols-0838.md#sym-837284)

<a id="sym-834709"></a>

## FAvaRundownServerMediaOutputUtils::SerializeMediaOutput

Plugins/VirtualProduction/Avalanche/Source/AvalancheMedia/Internal/Rundown/AvaRundownServerMediaOutputUtils.h, строка 18 · prototype

```
FString FAvaRundownServerMediaOutputUtils::SerializeMediaOutput(const UMediaOutput * InMediaOutput)
```

[Разбор связанной реализации](symbols-0838.md#sym-837535)

<a id="sym-834710"></a>

## FAvaRundownServerMediaOutputUtils::EditMediaOutput

Plugins/VirtualProduction/Avalanche/Source/AvalancheMedia/Internal/Rundown/AvaRundownServerMediaOutputUtils.h, строка 19 · prototype

```
void FAvaRundownServerMediaOutputUtils::EditMediaOutput(UMediaOutput * InMediaOutput,const FString & InDeviceData)
```

[Разбор связанной реализации](symbols-0838.md#sym-837536)

<a id="sym-834711"></a>

## UE::AvaMediaMessageUtils::GetSafeMessageSizeLimit

Plugins/VirtualProduction/Avalanche/Source/AvalancheMedia/Private/AvaMediaMessageUtils.cpp, строка 5 · function

```
uint32 UE::AvaMediaMessageUtils::GetSafeMessageSizeLimit()
```

Границы Ctags · строки 5–13

```
11 Объявляет — static constexpr uint32 SafeDataSizeLimitForUdpSegmenter = 2 * 1024 * 1024;
12 Возвращает SafeDataSizeLimitForUdpSegmenter
```

<a id="sym-834712"></a>

## DEFINE_LOG_CATEGORY

Plugins/VirtualProduction/Avalanche/Source/AvalancheMedia/Private/AvaMediaModule.cpp, строка 26 · prototype

```
DEFINE_LOG_CATEGORY(LogAvaMedia)
```

[Одноимённые определения макроса](macros.md#macro-422)

<a id="sym-834713"></a>

## UE::AvaMediaModule::Private::IsPlaybackServerManuallyStarted

Plugins/VirtualProduction/Avalanche/Source/AvalancheMedia/Private/AvaMediaModule.cpp, строка 31 · function

```
bool UE::AvaMediaModule::Private::IsPlaybackServerManuallyStarted(FString & OutPlaybackServerName)
```

AST · строки 31–35

```
33 Возвращает FParse::Value(FCommandLine::Get(),TEXT("MotionDesignPlaybackServerStart="), OutPlaybackServerName) || FParse::Param(FCommandLine::Get(), TEXT("MotionDesignPlaybackServerStart"))
```

<a id="sym-834714"></a>

## UE::AvaMediaModule::Private::IsDisplayClusterNode

Plugins/VirtualProduction/Avalanche/Source/AvalancheMedia/Private/AvaMediaModule.cpp, строка 37 · function

```
bool UE::AvaMediaModule::Private::IsDisplayClusterNode(FString & OutDisplayClusterNodeName)
```

AST · строки 37–40

```
39 Возвращает FParse::Value(FCommandLine::Get(),TEXT("dc_node="), OutDisplayClusterNodeName)
```

<a id="sym-834715"></a>

## UE::AvaMediaModule::Private::IsRundownServerManuallyStarted

Plugins/VirtualProduction/Avalanche/Source/AvalancheMedia/Private/AvaMediaModule.cpp, строка 43 · function

```
bool UE::AvaMediaModule::Private::IsRundownServerManuallyStarted(FString & OutRundownServerName)
```

AST · строки 43–47

```
45 Возвращает FParse::Value(FCommandLine::Get(), TEXT("MotionDesignRundownServerStart="), OutRundownServerName) || FParse::Param(FCommandLine::Get(), TEXT("MotionDesignRundownServerStart"))
```

<a id="sym-834716"></a>

## FAvaMediaModule::FAvaMediaModule

Plugins/VirtualProduction/Avalanche/Source/AvalancheMedia/Private/AvaMediaModule.cpp, строка 50 · function

```
FAvaMediaModule::FAvaMediaModule()
```

AST · строки 50–52

```
51 Инициализирует — : BroadcastSettingsBridge(this)
52 Пустое тело функции.
```

<a id="sym-834717"></a>

## FAvaMediaModule::StartupModule

Plugins/VirtualProduction/Avalanche/Source/AvalancheMedia/Private/AvaMediaModule.cpp, строка 54 · function

```
void FAvaMediaModule::StartupModule()
```

AST с фрагментами · строки 54–192

```
56 Объявляет — using namespace UE::AvaMediaModule::Private;
58 Объявляет — const TSharedPtr<IPlugin> Plugin = IPluginManager::Get().FindPlugin(UE_PLUGIN_NAME);
59 Вызывает check(Plugin.IsValid())
61 Объявляет — const FString PluginShaderDir = FPaths::Combine(Plugin->GetBaseDir(), TEXT("Shaders"));
62 Вызывает AddShaderSourceDirectoryMapping(UE::AvaBroadcastRenderTargetMediaUtils::VirtualShaderMountPoint, PluginShaderDir)
64 Вызывает FAvaMediaSynchronizedEventsFeature::Startup()
66 Вызывает IMediaIOCoreModule::Get().RegisterDeviceProvider(&AvaDisplayDeviceProvider)
68 Вызывает ConsoleCmds.Add(IConsoleManager::Get().RegisterConsoleCommand( TEXT("MotionDesignPlaybackServer.Start"), TEXT("Starts the playback server. Arguments: [ServerName]\n") TEXT("ServerName\tSpecifies the server name. Will use computer name if left empty."), FConsoleCommandWithArgsDelegate::CreateRaw(this, &FAvaMediaModule::StartPlaybackServerCommand), ECVF_Default ))
75 Вызывает ConsoleCmds.Add(IConsoleManager::Get().RegisterConsoleCommand( TEXT("MotionDesignPlaybackServer.Stop"), TEXT("Stops the playback server."), FConsoleCommandWithArgsDelegate::CreateRaw(this, &FAvaMediaModule::StopPlaybackServerCommand), ECVF_Default ))
81 Вызывает ConsoleCmds.Add(IConsoleManager::Get().RegisterConsoleCommand( TEXT("MotionDesignPlaybackClient.Start"), TEXT("Starts the playback client. Arguments: [-Force]\n") TEXT("-Force\tStops playback server and force client to start."), FConsoleCommandWithArgsDelegate::CreateRaw(this, &FAvaMediaModule::StartPlaybackClientCommand), ECVF_Default ))
88 Вызывает ConsoleCmds.Add(IConsoleManager::Get().RegisterConsoleCommand( TEXT("MotionDesignPlaybackClient.Stop"), TEXT("Stops the playback client."), FConsoleCommandWithArgsDelegate::CreateRaw(this, &FAvaMediaModule::StopPlaybackClientCommand), ECVF_Default ))
94 Вызывает ConsoleCmds.Add(IConsoleManager::Get().RegisterConsoleCommand( TEXT("MotionDesignPlaybackLocalServer.Launch"), TEXT("Launches the local playback server."), FConsoleCommandWithArgsDelegate::CreateRaw(this, &FAvaMediaModule::LaunchLocalPlaybackServerCommand), ECVF_Default ))
100 Вызывает ConsoleCmds.Add(IConsoleManager::Get().RegisterConsoleCommand( TEXT("MotionDesignPlaybackLocalServer.Stop"), TEXT("Stops the local playback server."), FConsoleCommandWithArgsDelegate::CreateRaw(this, &FAvaMediaModule::StopLocalPlaybackServerCommand), ECVF_Default ))
106 Вызывает ConsoleCmds.Add(IConsoleManager::Get().RegisterConsoleCommand( TEXT("MotionDesignPlaybackHttpServer.Start"), TEXT("Starts the http playback server."), FConsoleCommandWithArgsDelegate::CreateRaw(this, &FAvaMediaModule::StartHttpPlaybackServerCommand), ECVF_Default ))
112 Вызывает ConsoleCmds.Add(IConsoleManager::Get().RegisterConsoleCommand( TEXT("MotionDesignPlaybackHttpServer.Stop"), TEXT("Stops the http playback server."), FConsoleCommandWithArgsDelegate::CreateRaw(this, &FAvaMediaModule::StopHttpPlaybackServerCommand), ECVF_Default ))
118 Вызывает ConsoleCmds.Add(IConsoleManager::Get().RegisterConsoleCommand( TEXT("MotionDesignRundownServer.Start"), TEXT("Starts the rundown server. Arguments: [ServerName]\n") TEXT("ServerName\tSpecifies the server name. Will use computer name if left empty."), FConsoleCommandWithArgsDelegate::CreateRaw(this, &FAvaMediaModule::StartRundownServerCommand), ECVF_Default ))
125 Вызывает ConsoleCmds.Add(IConsoleManager::Get().RegisterConsoleCommand( TEXT("MotionDesignRundownServer.Stop"), TEXT("Stops the rundown server."), FConsoleCommandWithArgsDelegate::CreateRaw(this, &FAvaMediaModule::StopRundownServerCommand), ECVF_Default ))
131 Вызывает ConsoleCmds.Add(IConsoleManager::Get().RegisterConsoleCommand( TEXT("MotionDesignPlaybackDevices.Save"), TEXT("Save Device Providers data. Arguments: [ServerName]\n") TEXT("ServerName\tSpecifies the server name. Will use computer name if left empty."), FConsoleCommandWithArgsDelegate::CreateRaw(this, &FAvaMediaModule::SaveDeviceProvidersCommand), ECVF_Default ))
138 Вызывает ConsoleCmds.Add(IConsoleManager::Get().RegisterConsoleCommand( TEXT("MotionDesignPlaybackDevices.Load"), TEXT("Load device providers."), FConsoleCommandWithArgsDelegate::CreateRaw(this, &FAvaMediaModule::LoadDeviceProvidersCommand), ECVF_Default ))
144 Вызывает ConsoleCmds.Add(IConsoleManager::Get().RegisterConsoleCommand( TEXT("MotionDesignPlaybackDevices.Unload"), TEXT("Load device providers."), FConsoleCommandWithArgsDelegate::CreateRaw(this, &FAvaMediaModule::UnloadDeviceProvidersCommand), ECVF_Default ))
150 Вызывает ConsoleCmds.Add(IConsoleManager::Get().RegisterConsoleCommand( TEXT("MotionDesignPlaybackDevices.List"), TEXT("List device providers."), FConsoleCommandWithArgsDelegate::CreateRaw(this, &FAvaMediaModule::ListDeviceProvidersCommand), ECVF_Default ))
156 Вызывает ConsoleCmds.Add(IConsoleManager::Get().RegisterConsoleCommand( TEXT("MotionDesignPlayback.Stat"), TEXT("Enable engine performance statistics. Same as 'stat' command but will affect Motion Design Playback outputs and propagate to connected servers."), FConsoleCommandWithArgsDelegate::CreateRaw(this, &FAvaMediaModule::HandleStatCommand), ECVF_Default ))
163 Вызывает FCoreDelegates::GetOnPostEngineInit().AddRaw(this, &FAvaMediaModule::PostEngineInit)
164 Вызывает FCoreDelegates::OnEnginePreExit.AddRaw(this, &FAvaMediaModule::EnginePreExit)
165 Ветка препроцессора — #if WITH_EDITOR
166   Вызывает FEditorDelegates::PrePIEEnded.AddRaw(this, &FAvaMediaModule::PrePIEEnded)
169 Объявляет — FString DummyServerName;
170 Если (IsPlaybackServerManuallyStarted(DummyServerName) || IsRundownServerManuallyStarted(DummyServerName))
174   Объявляет — static const FSlateThrottleManager & ThrottleManager = FSlateThrottleManager::Get();
175   Если (IConsoleVariable* AllowThrottling = IConsoleManager::Get().FindConsoleVariable(TEXT("Slate.bAllowThrottling")))
177     Вызывает AllowThrottling->Set(0)
178     Вызывает UE_LOGF(LogAvaMedia, Log, "Setting Slate.bAllowThrottling to false.")
182 Записывает в AvaMediaSync значение MakeUnique<FAvaMediaSync>()
186 Если (FParse::Param(FCommandLine::Get(), TEXT("DisableMotionDesignSync")))
188   Вызывает AvaMediaSync->SetFeatureEnabled(false)
191 Записывает в RemoteControlPresetInfoCache значение MakeShared<FAvaPlayableRemoteControlPresetInfoCache>()
```

<a id="sym-834718"></a>

## FAvaMediaModule::ShutdownModule

Plugins/VirtualProduction/Avalanche/Source/AvalancheMedia/Private/AvaMediaModule.cpp, строка 194 · function

```
void FAvaMediaModule::ShutdownModule()
```

AST · строки 194–217

```
196 Вызывает StopAllServices()
198 Вызывает FCoreDelegates::GetOnPostEngineInit().RemoveAll(this)
199 Вызывает FCoreDelegates::OnEnginePreExit.RemoveAll(this)
200 Ветка препроцессора — #if WITH_EDITOR
201   Вызывает FEditorDelegates::PrePIEEnded.RemoveAll(this)
204 Если (IMediaIOCoreModule::IsAvailable())
206   Вызывает IMediaIOCoreModule::Get().UnregisterDeviceProvider(&AvaDisplayDeviceProvider)
209 Перебор — for (IConsoleObject* ConsoleCmd : ConsoleCmds)
211   Вызывает IConsoleManager::Get().UnregisterConsoleObject(ConsoleCmd)
213 Вызывает ConsoleCmds.Empty()
215 Вызывает AvaMediaSync.Reset()
216 Вызывает FAvaMediaSynchronizedEventsFeature::Shutdown()
```

<a id="sym-834719"></a>

## FAvaMediaModule::StartPlaybackClient

Plugins/VirtualProduction/Avalanche/Source/AvalancheMedia/Private/AvaMediaModule.cpp, строка 219 · function

```
void FAvaMediaModule::StartPlaybackClient()
```

AST · строки 219–231

```
221 Объявляет — TArray<FString> CommandArgs;
224 Объявляет — const bool bIsEditorMode = GIsEditor && !IsRunningGame();
225 Если (bIsEditorMode)
227   Вызывает CommandArgs.Add(TEXT("-Force"))
230 Вызывает StartPlaybackClientCommand(CommandArgs)
```

<a id="sym-834720"></a>

## FAvaMediaModule::StopPlaybackClient

Plugins/VirtualProduction/Avalanche/Source/AvalancheMedia/Private/AvaMediaModule.cpp, строка 233 · function

```
void FAvaMediaModule::StopPlaybackClient()
```

Передаёт управление StopPlaybackClientCommand с аргументами {}. Сам вызов записан как отдельная инструкция.

AST · строки 233–236

```
235 Вызывает StopPlaybackClientCommand({})
```

<a id="sym-834721"></a>

## FAvaMediaModule::StartPlaybackServer

Plugins/VirtualProduction/Avalanche/Source/AvalancheMedia/Private/AvaMediaModule.cpp, строка 238 · function

```
void FAvaMediaModule::StartPlaybackServer(const FString & InPlaybackServerName)
```

Передаёт управление StartPlaybackServerCommand с аргументами {InPlaybackServerName}. Сам вызов записан как отдельная инструкция.

AST · строки 238–241

```
240 Вызывает StartPlaybackServerCommand({InPlaybackServerName})
```

<a id="sym-834722"></a>

## FAvaMediaModule::StopPlaybackServer

Plugins/VirtualProduction/Avalanche/Source/AvalancheMedia/Private/AvaMediaModule.cpp, строка 243 · function

```
void FAvaMediaModule::StopPlaybackServer()
```

Передаёт управление StopPlaybackServerCommand с аргументами {}. Сам вызов записан как отдельная инструкция.

AST · строки 243–246

```
245 Вызывает StopPlaybackServerCommand({})
```

<a id="sym-834723"></a>

## FAvaMediaModule::StartRundownServer

Plugins/VirtualProduction/Avalanche/Source/AvalancheMedia/Private/AvaMediaModule.cpp, строка 248 · function

```
void FAvaMediaModule::StartRundownServer(const FString & InRundownServerName)
```

Передаёт управление StartRundownServerCommand с аргументами {InRundownServerName}. Сам вызов записан как отдельная инструкция.

AST · строки 248–251

```
250 Вызывает StartRundownServerCommand({InRundownServerName})
```

<a id="sym-834724"></a>

## FAvaMediaModule::StopRundownServer

Plugins/VirtualProduction/Avalanche/Source/AvalancheMedia/Private/AvaMediaModule.cpp, строка 253 · function

```
void FAvaMediaModule::StopRundownServer()
```

Передаёт управление StopRundownServerCommand с аргументами {}. Сам вызов записан как отдельная инструкция.

AST · строки 253–256

```
255 Вызывает StopRundownServerCommand({})
```

<a id="sym-834725"></a>

## FAvaMediaModule::MakeDetachedRundownServer

Plugins/VirtualProduction/Avalanche/Source/AvalancheMedia/Private/AvaMediaModule.cpp, строка 258 · function

```
TSharedPtr<IAvaRundownServer> FAvaMediaModule::MakeDetachedRundownServer(const FString & InServerName)
```

AST · строки 258–264

```
260 Объявляет — const TSharedRef<FAvaRundownServer, ESPMode::ThreadSafe> DetachedRundownServer = MakeShared<FAvaRundownServer>();
261 Вызывает DetachedRundownServer->Init(InServerName)
262 Вызывает OnRundownServerStarted.Broadcast(DetachedRundownServer)
263 Возвращает DetachedRundownServer
```

<a id="sym-834726"></a>

## FAvaMediaModule::GetPlaybackClient

Plugins/VirtualProduction/Avalanche/Source/AvalancheMedia/Private/AvaMediaModule.cpp, строка 266 · function

```
IAvaPlaybackClient & FAvaMediaModule::GetPlaybackClient()
```

Границы Ctags · строки 266–275

```
268 Если (AvaPlaybackClient.IsValid())
270   Возвращает *AvaPlaybackClient
273 Объявляет — static FAvaPlaybackClientDummy DummyClient;
274 Возвращает DummyClient
```

<a id="sym-834727"></a>

## FAvaMediaModule::GetDeviceProvider

Plugins/VirtualProduction/Avalanche/Source/AvalancheMedia/Private/AvaMediaModule.cpp, строка 277 · function

```
const IMediaIOCoreDeviceProvider * FAvaMediaModule::GetDeviceProvider(FName InProviderName,const FMediaIOOutputConfiguration * InMediaIOOutputConfiguration) const
```

AST · строки 277–288

```
279 Если (AvaPlaybackClient.IsValid() && InMediaIOOutputConfiguration)
281   Объявляет — const FAvaBroadcastDeviceProviderWrapper* Wrapper = DeviceProviderProxyManager.GetDeviceProviderWrapper(InProviderName);
282   Если (Wrapper)
284     Возвращает Wrapper->GetProviderForDeviceName(InMediaIOOutputConfiguration->MediaConfiguration.MediaConnection.Device.DeviceName)
287 Возвращает IMediaIOCoreModule::Get().GetDeviceProvider(InProviderName)
```

<a id="sym-834728"></a>

## FAvaMediaModule::GetDeviceProvidersForServer

Plugins/VirtualProduction/Avalanche/Source/AvalancheMedia/Private/AvaMediaModule.cpp, строка 290 · function

```
TArray<const IMediaIOCoreDeviceProvider * > FAvaMediaModule::GetDeviceProvidersForServer(const FString & InServerName) const
```

AST · строки 290–300

```
292 Если (AvaPlaybackClient.IsValid())
294   Возвращает DeviceProviderProxyManager.GetDeviceProvidersForServer(InServerName)
296 Иначе
298   Возвращает TArray<const IMediaIOCoreDeviceProvider*>()
```

<a id="sym-834729"></a>

## FAvaMediaModule::GetServerNameForDevice

Plugins/VirtualProduction/Avalanche/Source/AvalancheMedia/Private/AvaMediaModule.cpp, строка 302 · function

```
FString FAvaMediaModule::GetServerNameForDevice(const FName & InDeviceProviderName,const FName & InDeviceName) const
```

AST · строки 302–328

```
306 Объявляет — FString FoundServerName = DeviceProviderProxyManager.FindServerNameForDevice(InDeviceProviderName, InDeviceName);
307 Если (!FoundServerName.IsEmpty())
309   Возвращает FoundServerName
314 Если (AvaPlaybackClient.IsValid())
316   Объявляет — const FString DeviceName = InDeviceName.ToString();
317   Объявляет — TArray<FString> ServerNames = AvaPlaybackClient->GetServerNames();
318   Перебор — for (const FString& ServerName : ServerNames)
320     Если (DeviceName.StartsWith(ServerName))
322       Возвращает ServerName
327 Возвращает FString()
```

<a id="sym-834730"></a>

## FAvaMediaModule::IsLocalDevice

Plugins/VirtualProduction/Avalanche/Source/AvalancheMedia/Private/AvaMediaModule.cpp, строка 330 · function

```
bool FAvaMediaModule::IsLocalDevice(const FName & InDeviceProviderName,const FName & InDeviceName) const
```

Возвращает результат DeviceProviderProxyManager.IsLocalDevice с аргументами InDeviceProviderName, InDeviceName. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 330–333

```
332 Возвращает DeviceProviderProxyManager.IsLocalDevice(InDeviceProviderName, InDeviceName)
```

<a id="sym-834731"></a>

## FAvaMediaModule::LaunchGameModeLocalPlaybackServer

Plugins/VirtualProduction/Avalanche/Source/AvalancheMedia/Private/AvaMediaModule.cpp, строка 335 · function

```
void FAvaMediaModule::LaunchGameModeLocalPlaybackServer()
```

AST · строки 335–362

```
338 Если (!IsPlaybackClientStarted())
341   Вызывает UE_LOGF(LogAvaMedia, Error, "Playback Client must be started prior to starting a local playback server.")
342   Завершает вызов без значения
350 Если (!LocalPlaybackServerProcess.IsValid())
352   Записывает в LocalPlaybackServerProcess значение FAvaPlaybackServerProcess::FindOrCreate(*AvaPlaybackClient)
355 Если (LocalPlaybackServerProcess.IsValid())
357   Если (!LocalPlaybackServerProcess->IsLaunched())
359     Вызывает LocalPlaybackServerProcess->Launch()
```

<a id="sym-834732"></a>

## FAvaMediaModule::StopGameModeLocalPlaybackServer

Plugins/VirtualProduction/Avalanche/Source/AvalancheMedia/Private/AvaMediaModule.cpp, строка 364 · function

```
void FAvaMediaModule::StopGameModeLocalPlaybackServer()
```

AST · строки 364–380

```
368 Если (!LocalPlaybackServerProcess.IsValid() && AvaPlaybackClient.IsValid())
370   Записывает в LocalPlaybackServerProcess значение FAvaPlaybackServerProcess::Find(*AvaPlaybackClient)
373 Если (LocalPlaybackServerProcess.IsValid() && LocalPlaybackServerProcess->IsLaunched())
375   Вызывает LocalPlaybackServerProcess->Stop()
376   Вызывает UE_LOGF(LogAvaMedia, Log, "Local playback server has been stopped.")
379 Вызывает LocalPlaybackServerProcess.Reset()
```

<a id="sym-834733"></a>

## FAvaMediaModule::IsGameModeLocalPlaybackServerLaunched

Plugins/VirtualProduction/Avalanche/Source/AvalancheMedia/Private/AvaMediaModule.cpp, строка 382 · function

```
bool FAvaMediaModule::IsGameModeLocalPlaybackServerLaunched() const
```

AST · строки 382–385

```
384 Возвращает LocalPlaybackServerProcess.IsValid() && LocalPlaybackServerProcess->IsLaunched()
```

<a id="sym-834734"></a>

## FAvaMediaModule::GetBroadcastSettings

Plugins/VirtualProduction/Avalanche/Source/AvalancheMedia/Private/AvaMediaModule.cpp, строка 387 · function

```
const IAvaBroadcastSettings & FAvaMediaModule::GetBroadcastSettings() const
```

Границы Ctags · строки 387–390

```
389 Возвращает BroadcastSettingsBridge
```

<a id="sym-834735"></a>

## FAvaMediaModule::GetAvaInstanceSettings

Plugins/VirtualProduction/Avalanche/Source/AvalancheMedia/Private/AvaMediaModule.cpp, строка 392 · function

```
const FAvaInstanceSettings & FAvaMediaModule::GetAvaInstanceSettings() const
```

Границы Ctags · строки 392–404

```
395 Если (AvaPlaybackServer.IsValid())
397   Если (const FAvaInstanceSettings* SettingsFromClient = AvaPlaybackServer->GetAvaInstanceSettings())
399     Возвращает *SettingsFromClient
403 Возвращает UAvaMediaSettings::Get().AvaInstanceSettings
```

<a id="sym-834736"></a>

## FAvaMediaModule::GetPlayableSettings

Plugins/VirtualProduction/Avalanche/Source/AvalancheMedia/Private/AvaMediaModule.cpp, строка 406 · function

```
const FAvaPlayableSettings & FAvaMediaModule::GetPlayableSettings() const
```

Границы Ctags · строки 406–418

```
409 Если (AvaPlaybackServer.IsValid())
411   Если (const FAvaPlayableSettings* SettingsFromClient = AvaPlaybackServer->GetPlayableSettings())
413     Возвращает *SettingsFromClient
417 Возвращает UAvaMediaSettings::Get().PlayableSettings
```

<a id="sym-834737"></a>

## FAvaMediaModule::IsLocalPlaybackManagerAvailable

Plugins/VirtualProduction/Avalanche/Source/AvalancheMedia/Private/AvaMediaModule.cpp, строка 420 · function

```
bool FAvaMediaModule::IsLocalPlaybackManagerAvailable() const
```

Возвращает результат LocalPlaybackManager.IsValid без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 420–423

```
422 Возвращает LocalPlaybackManager.IsValid()
```

<a id="sym-834738"></a>

## FAvaMediaModule::GetLocalPlaybackManager

Plugins/VirtualProduction/Avalanche/Source/AvalancheMedia/Private/AvaMediaModule.cpp, строка 425 · function

```
FAvaPlaybackManager & FAvaMediaModule::GetLocalPlaybackManager() const
```

Границы Ctags · строки 425–429

```
427 Вызывает check(LocalPlaybackManager.IsValid())
428 Возвращает *LocalPlaybackManager
```

<a id="sym-834739"></a>

## FAvaMediaModule::IsManagedInstanceCacheAvailable

Plugins/VirtualProduction/Avalanche/Source/AvalancheMedia/Private/AvaMediaModule.cpp, строка 431 · function

```
bool FAvaMediaModule::IsManagedInstanceCacheAvailable() const
```

Возвращает результат ManagedInstanceCache.IsValid без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 431–434

```
433 Возвращает ManagedInstanceCache.IsValid()
```

<a id="sym-834740"></a>

## FAvaMediaModule::GetManagedInstanceCache

Plugins/VirtualProduction/Avalanche/Source/AvalancheMedia/Private/AvaMediaModule.cpp, строка 436 · function

```
FAvaRundownManagedInstanceCache & FAvaMediaModule::GetManagedInstanceCache() const
```

Границы Ctags · строки 436–440

```
438 Вызывает check(ManagedInstanceCache.IsValid())
439 Возвращает *ManagedInstanceCache
```

<a id="sym-834741"></a>

## FAvaMediaModule::IsAvaMediaSyncProviderFeatureAvailable

Plugins/VirtualProduction/Avalanche/Source/AvalancheMedia/Private/AvaMediaModule.cpp, строка 442 · function

```
bool FAvaMediaModule::IsAvaMediaSyncProviderFeatureAvailable() const
```

AST · строки 442–445

```
444 Возвращает AvaMediaSync.IsValid() && AvaMediaSync->IsFeatureAvailable()
```

<a id="sym-834742"></a>

## FAvaMediaModule::GetAvaMediaSyncProvider

Plugins/VirtualProduction/Avalanche/Source/AvalancheMedia/Private/AvaMediaModule.cpp, строка 447 · function

```
IAvaMediaSyncProvider * FAvaMediaModule::GetAvaMediaSyncProvider() const
```

AST · строки 447–451

```
449 Вызывает check(AvaMediaSync.IsValid())
450 Возвращает AvaMediaSync->GetCurrentProvider()
```

<a id="sym-834743"></a>

## FAvaMediaModule::NotifyMapChangedEvent

Plugins/VirtualProduction/Avalanche/Source/AvalancheMedia/Private/AvaMediaModule.cpp, строка 453 · function

```
void FAvaMediaModule::NotifyMapChangedEvent(UWorld * InWorld,EAvaMediaMapChangeType InEventType)
```

Передаёт управление OnMapChangedEvent.Broadcast с аргументами InWorld, InEventType. Сам вызов записан как отдельная инструкция.

AST · строки 453–456

```
455 Вызывает OnMapChangedEvent.Broadcast(InWorld, InEventType)
```

<a id="sym-834744"></a>

## FAvaMediaModule::PostEngineInit

Plugins/VirtualProduction/Avalanche/Source/AvalancheMedia/Private/AvaMediaModule.cpp, строка 458 · function

```
void FAvaMediaModule::PostEngineInit()
```

AST · строки 458–545

```
460 Объявляет — using namespace UE::AvaMediaModule::Private;
462 Записывает в PlayableGroupSceneViewExtension значение FSceneViewExtensions::NewExtension<FAvaPlayableGroupSceneViewExtension>()
464 Вызывает ConditionalCreateLocalPlaybackManager()
465 Вызывает ConditionalCreateManagedInstanceCache()
468 Объявляет — const UAvaMediaSettings& Settings = UAvaMediaSettings::Get();
470 Ветка препроцессора — #if WITH_EDITOR
472   Вызывает FAvaBroadcastDeviceProviderRegistry::Get()
477 Объявляет — FString PlaybackServerName = Settings.PlaybackServerName;
478 Объявляет — const bool bIsServerManuallyStarted = IsPlaybackServerManuallyStarted(PlaybackServerName);
479 Объявляет — const bool bIsClientManuallyStarted = FParse::Param(FCommandLine::Get(), TEXT("MotionDesignPlaybackClientStart"));
481 Объявляет — FString DisplayClusterNode;
482 Если (IsDisplayClusterNode(DisplayClusterNode))
484   Если (PlaybackServerName.IsEmpty())
486     Записывает в PlaybackServerName значение FPlatformProcess::ComputerName()
488   Обновляет PlaybackServerName операцией += с FString::Printf(TEXT("_%s"), *DisplayClusterNode)
493 Объявляет — const bool bIsClientAutoStartSuppressed = FParse::Param(FCommandLine::Get(), TEXT("MotionDesignPlaybackClientSuppress"));
495 Объявляет — bool bShouldStartClient = bIsClientManuallyStarted || (Settings.bAutoStartPlaybackClient && !bIsClientAutoStartSuppressed && !IsRunningCommandlet());
496 Объявляет — bool bShouldStartServer = bIsServerManuallyStarted || (Settings.bAutoStartPlaybackServer && !IsRunningCommandlet());
498 Объявляет — const bool bIsGameMode = !GIsEditor || IsRunningGame();
507 Если (bShouldStartServer && bShouldStartClient)
509   Если (bIsGameMode)
511     Вызывает UE_LOGF(LogAvaMedia, Log, "Auto start of Playback Client has been suppressed in game mode in favor of Playback Server.")
512     Записывает в bShouldStartClient значение false
515   Иначе
517     Вызывает UE_LOGF(LogAvaMedia, Log, "Auto start of Playback Server has been suppressed in editor mode in favor of Playback Client.")
518     Записывает в bShouldStartServer значение false
522 Если (bShouldStartClient)
524   Вызывает StartPlaybackClientCommand({})
527 Если (bShouldStartServer)
529   Вызывает StartPlaybackServerCommand({PlaybackServerName})
533 Если (AvaPlaybackServer.IsValid() && Settings.bAutoStartWebServer)
535   Вызывает StartHttpPlaybackServerCommand({})
540 Объявляет — FString RundownServerName;
541 Если (IsRundownServerManuallyStarted(RundownServerName))
543   Вызывает StartRundownServerCommand({RundownServerName})
```

<a id="sym-834745"></a>

## FAvaMediaModule::EnginePreExit

Plugins/VirtualProduction/Avalanche/Source/AvalancheMedia/Private/AvaMediaModule.cpp, строка 547 · function

```
void FAvaMediaModule::EnginePreExit()
```

AST · строки 547–552

```
549 Вызывает StopAllServices()
551 Вызывает PlayableGroupSceneViewExtension.Reset()
```

<a id="sym-834746"></a>

## FAvaMediaModule::PrePIEEnded

Plugins/VirtualProduction/Avalanche/Source/AvalancheMedia/Private/AvaMediaModule.cpp, строка 554 · function

```
void FAvaMediaModule::PrePIEEnded(const bool)
```

AST · строки 554–561

```
557 Если (LocalPlaybackManager)
559   Вызывает LocalPlaybackManager->OnParentWorldBeginTearDown()
```

<a id="sym-834747"></a>

## FAvaMediaModule::StopAllServices

Plugins/VirtualProduction/Avalanche/Source/AvalancheMedia/Private/AvaMediaModule.cpp, строка 563 · function

```
void FAvaMediaModule::StopAllServices()
```

AST · строки 563–576

```
565 Вызывает StopRundownServerCommand({})
566 Вызывает StopPlaybackServerCommand({})
567 Вызывает StopPlaybackClientCommand({})
569 Если (LocalPlaybackManager)
571   Вызывает LocalPlaybackManager->StartShuttingDown()
572   Вызывает LocalPlaybackManager->StopAllPlaybacks(true)
574 Вызывает LocalPlaybackManager.Reset()
575 Вызывает ManagedInstanceCache.Reset()
```

<a id="sym-834748"></a>

## FAvaMediaModule::ConditionalCreateLocalPlaybackManager

Plugins/VirtualProduction/Avalanche/Source/AvalancheMedia/Private/AvaMediaModule.cpp, строка 578 · function

```
void FAvaMediaModule::ConditionalCreateLocalPlaybackManager()
```

AST · строки 578–584

```
580 Если (!LocalPlaybackManager)
582   Записывает в LocalPlaybackManager значение MakeShared<FAvaPlaybackManager>()
```

<a id="sym-834749"></a>

## FAvaMediaModule::ConditionalCreateManagedInstanceCache

Plugins/VirtualProduction/Avalanche/Source/AvalancheMedia/Private/AvaMediaModule.cpp, строка 586 · function

```
void FAvaMediaModule::ConditionalCreateManagedInstanceCache()
```

AST · строки 586–592

```
588 Если (!ManagedInstanceCache)
590   Записывает в ManagedInstanceCache значение MakeShared<FAvaRundownManagedInstanceCache>()
```

<a id="sym-834750"></a>

## FAvaMediaModule::StartRundownServerCommand

Plugins/VirtualProduction/Avalanche/Source/AvalancheMedia/Private/AvaMediaModule.cpp, строка 594 · function

```
void FAvaMediaModule::StartRundownServerCommand(const TArray<FString> & Args)
```

AST · строки 594–616

```
596 Если (RundownServer)
598   Вызывает UE_LOGF(LogAvaMedia, Log, "Rundown Server is already started.")
599   Завершает вызов без значения
603 Вызывает ConditionalCreateLocalPlaybackManager()
604 Вызывает ConditionalCreateManagedInstanceCache()
606 Записывает в RundownServer значение MakeShared<FAvaRundownServer>()
610 Вызывает RundownServer->RegisterConsoleCommands()
612 Вызывает RundownServer->Init(Args.Num() > 0 ? Args[0] : TEXT(""))
613 Вызывает OnRundownServerStarted.Broadcast(RundownServer)
615 Вызывает UE_LOGF(LogAvaMedia, Log, "Rundown Server Started.")
```

<a id="sym-834751"></a>

## FAvaMediaModule::StopRundownServerCommand

Plugins/VirtualProduction/Avalanche/Source/AvalancheMedia/Private/AvaMediaModule.cpp, строка 618 · function

```
void FAvaMediaModule::StopRundownServerCommand(const TArray<FString> & Args)
```

AST · строки 618–626

```
620 Если (RundownServer)
622   Вызывает UE_LOGF(LogAvaMedia, Log, "Stopping Rundown Server...")
623   Вызывает OnRundownServerStopping.Broadcast(RundownServer)
625 Вызывает RundownServer.Reset()
```

<a id="sym-834752"></a>

## FAvaMediaModule::StartPlaybackServerCommand

Plugins/VirtualProduction/Avalanche/Source/AvalancheMedia/Private/AvaMediaModule.cpp, строка 628 · function

```
void FAvaMediaModule::StartPlaybackServerCommand(const TArray<FString> & InArgs)
```

AST · строки 628–644

```
631 Если (AvaPlaybackClient)
633   Вызывает UE_LOGF(LogAvaMedia, Error, "A Playback Server can't be started in the same process as a Playback Client.")
634   Завершает вызов без значения
637 Если (!AvaPlaybackServer)
639   Записывает в AvaPlaybackServer значение MakeShared<FAvaPlaybackServer>()
640   Вызывает AvaPlaybackServer->Init(InArgs.Num() > 0 ? InArgs[0] : TEXT(""))
641   Вызывает OnAvaPlaybackServerStarted.Broadcast()
642   Вызывает UE_LOGF(LogAvaMedia, Log, "Playback Server Started")
```

<a id="sym-834753"></a>

## FAvaMediaModule::StopPlaybackServerCommand

Plugins/VirtualProduction/Avalanche/Source/AvalancheMedia/Private/AvaMediaModule.cpp, строка 646 · function

```
void FAvaMediaModule::StopPlaybackServerCommand(const TArray<FString> & InArgs)
```

AST · строки 646–656

```
648 Если (AvaPlaybackServer)
650   Вызывает AvaPlaybackServer->StartShuttingDown()
651   Вызывает AvaPlaybackServer->StopBroadcast()
652   Вызывает AvaPlaybackServer->StopPlaybacks()
653   Вызывает OnAvaPlaybackServerStopped.Broadcast()
655 Вызывает AvaPlaybackServer.Reset()
```

<a id="sym-834754"></a>

## FAvaMediaModule::StartPlaybackClientCommand

Plugins/VirtualProduction/Avalanche/Source/AvalancheMedia/Private/AvaMediaModule.cpp, строка 658 · function

```
void FAvaMediaModule::StartPlaybackClientCommand(const TArray<FString> & InArgs)
```

AST · строки 658–703

```
660 Если (AvaPlaybackClient)
662   Вызывает UE_LOGF(LogAvaMedia, Log, "Playback client already started.")
663   Завершает вызов без значения
666 Объявляет — bool bForce = false;
667 Перебор — for (const FString& Arg : InArgs)
669   Если (Arg.Compare(TEXT("-Force"), ESearchCase::IgnoreCase) == 0)
671     Записывает в bForce значение true
676 Если (AvaPlaybackServer)
678   Если (!bForce)
680     Вызывает UE_LOGF(LogAvaMedia, Error, "A playback client can't be started in the same process as a playback server.")
681     Завершает вызов без значения
684   Вызывает UE_LOGF(LogAvaMedia, Warning, "Playback server has been stopped in editor mode in favor of playback client.")
685   Вызывает StopPlaybackServer()
688   Объявляет — UAvaBroadcast& Broadcast = UAvaBroadcast::Get();
689   Вызывает Broadcast.LoadBroadcast()
690   Вызывает Broadcast.QueueNotifyChange(EAvaBroadcastChange::CurrentProfile)
693 Объявляет — using namespace UE::AvaPlaybackClient::Delegates;
694 Если (GetOnConnectionEvent().IsBoundToObject(this))
696   Вызывает GetOnConnectionEvent().AddRaw(this, &FAvaMediaModule::OnAvaPlaybackClientConnectionEvent)
699 Записывает в AvaPlaybackClient значение MakeShared<FAvaPlaybackClient>(this)
700 Вызывает AvaPlaybackClient->Init()
701 Вызывает OnAvaPlaybackClientStarted.Broadcast()
702 Вызывает UE_LOGF(LogAvaMedia, Log, "Playback client started")
```

<a id="sym-834755"></a>

## FAvaMediaModule::StopPlaybackClientCommand

Plugins/VirtualProduction/Avalanche/Source/AvalancheMedia/Private/AvaMediaModule.cpp, строка 705 · function

```
void FAvaMediaModule::StopPlaybackClientCommand(const TArray<FString> & InArgs)
```

AST · строки 705–713

```
707 Если (AvaPlaybackClient)
709   Вызывает OnAvaPlaybackClientStopped.Broadcast()
711 Вызывает AvaPlaybackClient.Reset()
712 Вызывает UE::AvaPlaybackClient::Delegates::GetOnConnectionEvent().RemoveAll(this)
```

<a id="sym-834756"></a>

## FAvaMediaModule::StartHttpPlaybackServerCommand

Plugins/VirtualProduction/Avalanche/Source/AvalancheMedia/Private/AvaMediaModule.cpp, строка 715 · function

```
void FAvaMediaModule::StartHttpPlaybackServerCommand(const TArray<FString> & InArgs)
```

AST · строки 715–739

```
717 Если (!AvaPlaybackServer.IsValid())
719   Вызывает UE_LOGF(LogAvaMedia, Error, "Playback Server must be started in order to start Http Playback Server.")
720   Завершает вызов без значения
723 Если (!AvaPlaybackHttpPlaybackServer)
725   Записывает в AvaPlaybackHttpPlaybackServer значение MakeShared<FAvaPlaybackHttpServer>()
727   Если (InArgs.Num() > 0)
733 Если (!AvaPlaybackHttpPlaybackServer->IsRunning())
735   Объявляет — const int32 Port = GetDefault<UAvaMediaSettings>()->HttpServerPort;
736   Вызывает AvaPlaybackHttpPlaybackServer->Start(AvaPlaybackServer, Port)
737   Вызывает UE_LOGF(LogAvaMedia, Log, "Http Playback Server Started")
```

<a id="sym-834757"></a>

## FAvaMediaModule::StopHttpPlaybackServerCommand

Plugins/VirtualProduction/Avalanche/Source/AvalancheMedia/Private/AvaMediaModule.cpp, строка 741 · function

```
void FAvaMediaModule::StopHttpPlaybackServerCommand(const TArray<FString> & InArgs)
```

Передаёт управление AvaPlaybackHttpPlaybackServer.Reset без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 741–744

```
743 Вызывает AvaPlaybackHttpPlaybackServer.Reset()
```

<a id="sym-834758"></a>

## FAvaMediaModule::SaveDeviceProvidersCommand

Plugins/VirtualProduction/Avalanche/Source/AvalancheMedia/Private/AvaMediaModule.cpp, строка 747 · function

```
void FAvaMediaModule::SaveDeviceProvidersCommand(const TArray<FString> & InArgs)
```

AST · строки 747–753

```
749 Объявляет — FAvaBroadcastDeviceProviderDataList OutProviders;
750 Вызывает OutProviders.Populate(InArgs.Num() > 0 ? InArgs[0] : FPlatformProcess::ComputerName())
751 Вызывает OutProviders.SaveToJson()
752 Вызывает OutProviders.SaveToXml()
```

<a id="sym-834759"></a>

## FAvaMediaModule::LoadDeviceProvidersCommand

Plugins/VirtualProduction/Avalanche/Source/AvalancheMedia/Private/AvaMediaModule.cpp, строка 755 · function

```
void FAvaMediaModule::LoadDeviceProvidersCommand(const TArray<FString> & InArgs)
```

Передаёт управление DeviceProviderProxyManager.TestInstall без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 755–758

```
757 Вызывает DeviceProviderProxyManager.TestInstall()
```

<a id="sym-834760"></a>

## FAvaMediaModule::UnloadDeviceProvidersCommand

Plugins/VirtualProduction/Avalanche/Source/AvalancheMedia/Private/AvaMediaModule.cpp, строка 760 · function

```
void FAvaMediaModule::UnloadDeviceProvidersCommand(const TArray<FString> & InArgs)
```

Передаёт управление DeviceProviderProxyManager.TestUninstall без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 760–763

```
762 Вызывает DeviceProviderProxyManager.TestUninstall()
```

<a id="sym-834761"></a>

## FAvaMediaModule::ListDeviceProvidersCommand

Plugins/VirtualProduction/Avalanche/Source/AvalancheMedia/Private/AvaMediaModule.cpp, строка 765 · function

```
void FAvaMediaModule::ListDeviceProvidersCommand(const TArray<FString> & InArgs)
```

Передаёт управление DeviceProviderProxyManager.ListAllProviders без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 765–768

```
767 Вызывает DeviceProviderProxyManager.ListAllProviders()
```

<a id="sym-834762"></a>

## FAvaMediaModule::HandleStatCommand

Plugins/VirtualProduction/Avalanche/Source/AvalancheMedia/Private/AvaMediaModule.cpp, строка 770 · function

```
void FAvaMediaModule::HandleStatCommand(const TArray<FString> & InArgs)
```

AST · строки 770–784

```
772 Если (InArgs.IsEmpty())
774   Вызывает UE_LOGF(LogAvaMedia, Error, "Stat Command: No arguments specified.")
775   Завершает вызов без значения
778 Объявляет — const bool bLocalCommandSucceeded = LocalPlaybackManager->HandleStatCommand(InArgs);
780 Если (AvaPlaybackClient.IsValid())
782   Вызывает AvaPlaybackClient->BroadcastStatCommand(InArgs[0], bLocalCommandSucceeded)
```

<a id="sym-834763"></a>

## FAvaMediaModule::OnAvaPlaybackClientConnectionEvent

Plugins/VirtualProduction/Avalanche/Source/AvalancheMedia/Private/AvaMediaModule.cpp, строка 786 · function

```
void FAvaMediaModule::OnAvaPlaybackClientConnectionEvent(IAvaPlaybackClient & InPlaybackClient,const UE::AvaPlaybackClient::Delegates::FConnectionEventArgs & InArgs)
```

AST · строки 786–807

```
789 Объявляет — using namespace UE::AvaPlaybackClient::Delegates;
791 Выбор ветви — switch (InArgs.Event)
793   Ветка EConnectionEvent::ServerConnected
794     Если (!IsGameModeLocalPlaybackServerLaunched() && IsPlaybackClientStarted())
796       Записывает в LocalPlaybackServerProcess значение FAvaPlaybackServerProcess::Find(*AvaPlaybackClient)
798     Выходит из ближайшего цикла или switch — break;
799   Ветка EConnectionEvent::ServerDisconnected
801     Если (LocalPlaybackServerProcess.IsValid() && !LocalPlaybackServerProcess->IsLaunched())
803       Вызывает LocalPlaybackServerProcess.Reset()
805     Выходит из ближайшего цикла или switch — break;
```

<a id="sym-834764"></a>

## FAvaMediaModule::FLocalBroadcastSettings::GetChannelClearColor

Plugins/VirtualProduction/Avalanche/Source/AvalancheMedia/Private/AvaMediaModule.cpp, строка 809 · function

```
const FLinearColor & FAvaMediaModule::FLocalBroadcastSettings::GetChannelClearColor() const
```

Границы Ctags · строки 809–812

```
811 Возвращает UAvaMediaSettings::Get().ChannelClearColor
```

<a id="sym-834765"></a>

## FAvaMediaModule::FLocalBroadcastSettings::GetDefaultPixelFormat

Plugins/VirtualProduction/Avalanche/Source/AvalancheMedia/Private/AvaMediaModule.cpp, строка 814 · function

```
EPixelFormat FAvaMediaModule::FLocalBroadcastSettings::GetDefaultPixelFormat() const
```

Границы Ctags · строки 814–817

```
816 Возвращает UAvaMediaSettings::Get().ChannelDefaultPixelFormat
```

<a id="sym-834766"></a>

## FAvaMediaModule::FLocalBroadcastSettings::GetDefaultResolution

Plugins/VirtualProduction/Avalanche/Source/AvalancheMedia/Private/AvaMediaModule.cpp, строка 819 · function

```
const FIntPoint & FAvaMediaModule::FLocalBroadcastSettings::GetDefaultResolution() const
```

Границы Ctags · строки 819–822

```
821 Возвращает UAvaMediaSettings::Get().ChannelDefaultResolution
```

<a id="sym-834767"></a>

## FAvaMediaModule::FLocalBroadcastSettings::IsDrawPlaceholderWidget

Plugins/VirtualProduction/Avalanche/Source/AvalancheMedia/Private/AvaMediaModule.cpp, строка 824 · function

```
bool FAvaMediaModule::FLocalBroadcastSettings::IsDrawPlaceholderWidget() const
```

Границы Ctags · строки 824–827

```
826 Возвращает UAvaMediaSettings::Get().bDrawPlaceholderWidget
```

<a id="sym-834768"></a>

## FAvaMediaModule::FLocalBroadcastSettings::GetPlaceholderWidgetClass

Plugins/VirtualProduction/Avalanche/Source/AvalancheMedia/Private/AvaMediaModule.cpp, строка 829 · function

```
const FSoftObjectPath & FAvaMediaModule::FLocalBroadcastSettings::GetPlaceholderWidgetClass() const
```

Границы Ctags · строки 829–832

```
831 Возвращает UAvaMediaSettings::Get().PlaceholderWidgetClass.ToSoftObjectPath()
```

<a id="sym-834769"></a>

## FAvaMediaModule::FBroadcastSettingsBridge::GetChannelClearColor

Plugins/VirtualProduction/Avalanche/Source/AvalancheMedia/Private/AvaMediaModule.cpp, строка 834 · function

```
const FLinearColor & FAvaMediaModule::FBroadcastSettingsBridge::GetChannelClearColor() const
```

Границы Ctags · строки 834–837

```
836 Возвращает GetSettings().GetChannelClearColor()
```

<a id="sym-834770"></a>

## FAvaMediaModule::FBroadcastSettingsBridge::GetDefaultPixelFormat

Plugins/VirtualProduction/Avalanche/Source/AvalancheMedia/Private/AvaMediaModule.cpp, строка 839 · function

```
EPixelFormat FAvaMediaModule::FBroadcastSettingsBridge::GetDefaultPixelFormat() const
```

Границы Ctags · строки 839–842

```
841 Возвращает GetSettings().GetDefaultPixelFormat()
```

<a id="sym-834771"></a>

## FAvaMediaModule::FBroadcastSettingsBridge::GetDefaultResolution

Plugins/VirtualProduction/Avalanche/Source/AvalancheMedia/Private/AvaMediaModule.cpp, строка 844 · function

```
const FIntPoint & FAvaMediaModule::FBroadcastSettingsBridge::GetDefaultResolution() const
```

Границы Ctags · строки 844–847

```
846 Возвращает GetSettings().GetDefaultResolution()
```

<a id="sym-834772"></a>

## FAvaMediaModule::FBroadcastSettingsBridge::IsDrawPlaceholderWidget

Plugins/VirtualProduction/Avalanche/Source/AvalancheMedia/Private/AvaMediaModule.cpp, строка 849 · function

```
bool FAvaMediaModule::FBroadcastSettingsBridge::IsDrawPlaceholderWidget() const
```

Границы Ctags · строки 849–852

```
851 Возвращает GetSettings().IsDrawPlaceholderWidget()
```

<a id="sym-834773"></a>

## FAvaMediaModule::FBroadcastSettingsBridge::GetPlaceholderWidgetClass

Plugins/VirtualProduction/Avalanche/Source/AvalancheMedia/Private/AvaMediaModule.cpp, строка 854 · function

```
const FSoftObjectPath & FAvaMediaModule::FBroadcastSettingsBridge::GetPlaceholderWidgetClass() const
```

Границы Ctags · строки 854–857

```
856 Возвращает GetSettings().GetPlaceholderWidgetClass()
```

<a id="sym-834774"></a>

## FAvaMediaModule::FBroadcastSettingsBridge::GetSettings

Plugins/VirtualProduction/Avalanche/Source/AvalancheMedia/Private/AvaMediaModule.cpp, строка 859 · function

```
const IAvaBroadcastSettings & FAvaMediaModule::FBroadcastSettingsBridge::GetSettings() const
```

Границы Ctags · строки 859–870

```
862 Если (ParentModule->AvaPlaybackServer.IsValid())
864   Если (const IAvaBroadcastSettings* SettingsFromClient = ParentModule->AvaPlaybackServer->GetBroadcastSettings())
866     Возвращает *SettingsFromClient
869 Возвращает ParentModule->LocalBroadcastSettings
```

<a id="sym-834775"></a>

## FAvaMediaModule::GetDeviceProviderProxyManager

Plugins/VirtualProduction/Avalanche/Source/AvalancheMedia/Private/AvaMediaModule.cpp, строка 872 · function

```
IAvaBroadcastDeviceProviderProxyManager & FAvaMediaModule::GetDeviceProviderProxyManager()
```

Границы Ctags · строки 872–875

```
874 Возвращает DeviceProviderProxyManager
```

<a id="sym-834776"></a>

## FAvaMediaModule::GetPlayableRemoteControlPresetInfoCache

Plugins/VirtualProduction/Avalanche/Source/AvalancheMedia/Private/AvaMediaModule.cpp, строка 877 · function

```
IAvaPlayableRemoteControlPresetInfoCache & FAvaMediaModule::GetPlayableRemoteControlPresetInfoCache() const
```

Границы Ctags · строки 877–880

```
879 Возвращает *RemoteControlPresetInfoCache
```

<a id="sym-834777"></a>

## FAvaMediaModule::FAvaMediaModule

Plugins/VirtualProduction/Avalanche/Source/AvalancheMedia/Private/AvaMediaModule.h, строка 25 · prototype

```
FAvaMediaModule::FAvaMediaModule()
```

[Разбор связанной реализации](symbols-0835.md#sym-834716)

<a id="sym-834778"></a>

## FAvaMediaModule::StartupModule

Plugins/VirtualProduction/Avalanche/Source/AvalancheMedia/Private/AvaMediaModule.h, строка 28 · prototype

```
void FAvaMediaModule::StartupModule()
```

[Разбор связанной реализации](symbols-0835.md#sym-834717)

Комментарий исходника

```
~ Begin IAvaMediaModule
```

<a id="sym-834779"></a>

## FAvaMediaModule::ShutdownModule

Plugins/VirtualProduction/Avalanche/Source/AvalancheMedia/Private/AvaMediaModule.h, строка 29 · prototype

```
void FAvaMediaModule::ShutdownModule()
```

[Разбор связанной реализации](symbols-0835.md#sym-834718)

<a id="sym-834780"></a>

## FAvaMediaModule::IsPlaybackClientStarted

Plugins/VirtualProduction/Avalanche/Source/AvalancheMedia/Private/AvaMediaModule.h, строка 30 · function

```
bool FAvaMediaModule::IsPlaybackClientStarted() const
```

Возвращает результат AvaPlaybackClient.IsValid без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 30–30

```
30 Возвращает AvaPlaybackClient.IsValid()
```

<a id="sym-834781"></a>

## FAvaMediaModule::StartPlaybackClient

Plugins/VirtualProduction/Avalanche/Source/AvalancheMedia/Private/AvaMediaModule.h, строка 31 · prototype

```
void FAvaMediaModule::StartPlaybackClient()
```

[Разбор связанной реализации](symbols-0835.md#sym-834719)

<a id="sym-834782"></a>

## FAvaMediaModule::StopPlaybackClient

Plugins/VirtualProduction/Avalanche/Source/AvalancheMedia/Private/AvaMediaModule.h, строка 32 · prototype

```
void FAvaMediaModule::StopPlaybackClient()
```

[Разбор связанной реализации](symbols-0835.md#sym-834720)

<a id="sym-834783"></a>

## FAvaMediaModule::IsPlaybackServerStarted

Plugins/VirtualProduction/Avalanche/Source/AvalancheMedia/Private/AvaMediaModule.h, строка 33 · function

```
bool FAvaMediaModule::IsPlaybackServerStarted() const
```

Возвращает результат AvaPlaybackServer.IsValid без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 33–33

```
33 Возвращает AvaPlaybackServer.IsValid()
```

<a id="sym-834784"></a>

## FAvaMediaModule::StartPlaybackServer

Plugins/VirtualProduction/Avalanche/Source/AvalancheMedia/Private/AvaMediaModule.h, строка 34 · prototype

```
void FAvaMediaModule::StartPlaybackServer(const FString & InPlaybackServerName)
```

[Разбор связанной реализации](symbols-0835.md#sym-834721)

<a id="sym-834785"></a>

## FAvaMediaModule::StopPlaybackServer

Plugins/VirtualProduction/Avalanche/Source/AvalancheMedia/Private/AvaMediaModule.h, строка 35 · prototype

```
void FAvaMediaModule::StopPlaybackServer()
```

[Разбор связанной реализации](symbols-0835.md#sym-834722)

<a id="sym-834786"></a>

## FAvaMediaModule::GetPlaybackClient

Plugins/VirtualProduction/Avalanche/Source/AvalancheMedia/Private/AvaMediaModule.h, строка 37 · prototype

```
IAvaPlaybackClient & FAvaMediaModule::GetPlaybackClient()
```

[Разбор связанной реализации](symbols-0835.md#sym-834726)

<a id="sym-834787"></a>

## FAvaMediaModule::GetPlaybackServer

Plugins/VirtualProduction/Avalanche/Source/AvalancheMedia/Private/AvaMediaModule.h, строка 38 · function

```
IAvaPlaybackServer * FAvaMediaModule::GetPlaybackServer() const
```

Возвращает результат AvaPlaybackServer.Get без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 38–38

```
38 Возвращает AvaPlaybackServer.Get()
```

<a id="sym-834788"></a>

## FAvaMediaModule::GetDeviceProvider

Plugins/VirtualProduction/Avalanche/Source/AvalancheMedia/Private/AvaMediaModule.h, строка 39 · prototype

```
const IMediaIOCoreDeviceProvider * FAvaMediaModule::GetDeviceProvider(FName InProviderName,const FMediaIOOutputConfiguration * InMediaIOOutputConfiguration) const
```

[Разбор связанной реализации](symbols-0835.md#sym-834727)

<a id="sym-834789"></a>

## FAvaMediaModule::GetDeviceProvidersForServer

Plugins/VirtualProduction/Avalanche/Source/AvalancheMedia/Private/AvaMediaModule.h, строка 40 · prototype

```
TArray<const IMediaIOCoreDeviceProvider * > FAvaMediaModule::GetDeviceProvidersForServer(const FString & InServerName) const
```

[Разбор связанной реализации](symbols-0835.md#sym-834728)

<a id="sym-834790"></a>

## FAvaMediaModule::GetServerNameForDevice

Plugins/VirtualProduction/Avalanche/Source/AvalancheMedia/Private/AvaMediaModule.h, строка 41 · prototype

```
FString FAvaMediaModule::GetServerNameForDevice(const FName & InDeviceProviderName,const FName & InDeviceName) const
```

[Разбор связанной реализации](symbols-0835.md#sym-834729)

<a id="sym-834791"></a>

## FAvaMediaModule::IsLocalDevice

Plugins/VirtualProduction/Avalanche/Source/AvalancheMedia/Private/AvaMediaModule.h, строка 42 · prototype

```
bool FAvaMediaModule::IsLocalDevice(const FName & InDeviceProviderName,const FName & InDeviceName) const
```

[Разбор связанной реализации](symbols-0835.md#sym-834730)

<a id="sym-834792"></a>

## FAvaMediaModule::LaunchGameModeLocalPlaybackServer

Plugins/VirtualProduction/Avalanche/Source/AvalancheMedia/Private/AvaMediaModule.h, строка 43 · prototype

```
void FAvaMediaModule::LaunchGameModeLocalPlaybackServer()
```

[Разбор связанной реализации](symbols-0835.md#sym-834731)

<a id="sym-834793"></a>

## FAvaMediaModule::StopGameModeLocalPlaybackServer

Plugins/VirtualProduction/Avalanche/Source/AvalancheMedia/Private/AvaMediaModule.h, строка 44 · prototype

```
void FAvaMediaModule::StopGameModeLocalPlaybackServer()
```

[Разбор связанной реализации](symbols-0835.md#sym-834732)

<a id="sym-834794"></a>

## FAvaMediaModule::IsGameModeLocalPlaybackServerLaunched

Plugins/VirtualProduction/Avalanche/Source/AvalancheMedia/Private/AvaMediaModule.h, строка 45 · prototype

```
bool FAvaMediaModule::IsGameModeLocalPlaybackServerLaunched() const
```

[Разбор связанной реализации](symbols-0835.md#sym-834733)

<a id="sym-834795"></a>

## FAvaMediaModule::GetBroadcastSettings

Plugins/VirtualProduction/Avalanche/Source/AvalancheMedia/Private/AvaMediaModule.h, строка 46 · prototype

```
const IAvaBroadcastSettings & FAvaMediaModule::GetBroadcastSettings() const
```

[Разбор связанной реализации](symbols-0835.md#sym-834734)

<a id="sym-834796"></a>

## FAvaMediaModule::GetAvaInstanceSettings

Plugins/VirtualProduction/Avalanche/Source/AvalancheMedia/Private/AvaMediaModule.h, строка 47 · prototype

```
const FAvaInstanceSettings & FAvaMediaModule::GetAvaInstanceSettings() const
```

[Разбор связанной реализации](symbols-0835.md#sym-834735)

<a id="sym-834797"></a>

## FAvaMediaModule::GetPlayableSettings

Plugins/VirtualProduction/Avalanche/Source/AvalancheMedia/Private/AvaMediaModule.h, строка 48 · prototype

```
const FAvaPlayableSettings & FAvaMediaModule::GetPlayableSettings() const
```

[Разбор связанной реализации](symbols-0835.md#sym-834736)

<a id="sym-834798"></a>

## FAvaMediaModule::IsLocalPlaybackManagerAvailable

Plugins/VirtualProduction/Avalanche/Source/AvalancheMedia/Private/AvaMediaModule.h, строка 49 · prototype

```
bool FAvaMediaModule::IsLocalPlaybackManagerAvailable() const
```

[Разбор связанной реализации](symbols-0835.md#sym-834737)

<a id="sym-834799"></a>

## FAvaMediaModule::GetLocalPlaybackManager

Plugins/VirtualProduction/Avalanche/Source/AvalancheMedia/Private/AvaMediaModule.h, строка 50 · prototype

```
FAvaPlaybackManager & FAvaMediaModule::GetLocalPlaybackManager() const
```

[Разбор связанной реализации](symbols-0835.md#sym-834738)

<a id="sym-834800"></a>

## FAvaMediaModule::IsManagedInstanceCacheAvailable

Plugins/VirtualProduction/Avalanche/Source/AvalancheMedia/Private/AvaMediaModule.h, строка 51 · prototype

```
bool FAvaMediaModule::IsManagedInstanceCacheAvailable() const
```

[Разбор связанной реализации](symbols-0835.md#sym-834739)

<a id="sym-834801"></a>

## FAvaMediaModule::GetManagedInstanceCache

Plugins/VirtualProduction/Avalanche/Source/AvalancheMedia/Private/AvaMediaModule.h, строка 52 · prototype

```
FAvaRundownManagedInstanceCache & FAvaMediaModule::GetManagedInstanceCache() const
```

[Разбор связанной реализации](symbols-0835.md#sym-834740)

<a id="sym-834802"></a>

## FAvaMediaModule::IsAvaMediaSyncProviderFeatureAvailable

Plugins/VirtualProduction/Avalanche/Source/AvalancheMedia/Private/AvaMediaModule.h, строка 53 · prototype

```
bool FAvaMediaModule::IsAvaMediaSyncProviderFeatureAvailable() const
```

[Разбор связанной реализации](symbols-0835.md#sym-834741)

<a id="sym-834803"></a>

## FAvaMediaModule::GetAvaMediaSyncProvider

Plugins/VirtualProduction/Avalanche/Source/AvalancheMedia/Private/AvaMediaModule.h, строка 54 · prototype

```
IAvaMediaSyncProvider * FAvaMediaModule::GetAvaMediaSyncProvider() const
```

[Разбор связанной реализации](symbols-0835.md#sym-834742)

<a id="sym-834804"></a>

## FAvaMediaModule::NotifyMapChangedEvent

Plugins/VirtualProduction/Avalanche/Source/AvalancheMedia/Private/AvaMediaModule.h, строка 55 · prototype

```
void FAvaMediaModule::NotifyMapChangedEvent(UWorld * InWorld,EAvaMediaMapChangeType InEventType)
```

[Разбор связанной реализации](symbols-0835.md#sym-834743)

<a id="sym-834805"></a>

## FAvaMediaModule::GetOnAvaMediaSyncProviderChanged

Plugins/VirtualProduction/Avalanche/Source/AvalancheMedia/Private/AvaMediaModule.h, строка 56 · function

```
FOnAvaMediaSyncProviderChanged & FAvaMediaModule::GetOnAvaMediaSyncProviderChanged()
```

Границы Ctags · строки 56–56

```
56 Возвращает OnAvaMediaSyncProviderChanged
```

<a id="sym-834806"></a>

## FAvaMediaModule::GetOnAvaMediaSyncPackageModified

Plugins/VirtualProduction/Avalanche/Source/AvalancheMedia/Private/AvaMediaModule.h, строка 57 · function

```
FOnAvaMediaSyncPackageModified & FAvaMediaModule::GetOnAvaMediaSyncPackageModified()
```

Границы Ctags · строки 57–57

```
57 Возвращает OnAvaMediaSyncPackageModified
```

<a id="sym-834807"></a>

## FAvaMediaModule::GetOnMapChangedEvent

Plugins/VirtualProduction/Avalanche/Source/AvalancheMedia/Private/AvaMediaModule.h, строка 58 · function

```
FOnMapChangedEvent & FAvaMediaModule::GetOnMapChangedEvent()
```

Границы Ctags · строки 58–58

```
58 Возвращает OnMapChangedEvent
```

<a id="sym-834808"></a>

## FAvaMediaModule::GetOnAvaPlaybackClientStarted

Plugins/VirtualProduction/Avalanche/Source/AvalancheMedia/Private/AvaMediaModule.h, строка 59 · function

```
FOnAvaPlaybackClientStarted & FAvaMediaModule::GetOnAvaPlaybackClientStarted()
```

Границы Ctags · строки 59–59

```
59 Возвращает OnAvaPlaybackClientStarted
```

<a id="sym-834809"></a>

## FAvaMediaModule::GetAvaPlaybackClientStopped

Plugins/VirtualProduction/Avalanche/Source/AvalancheMedia/Private/AvaMediaModule.h, строка 60 · function

```
FOnAvaPlaybackClientStopped & FAvaMediaModule::GetAvaPlaybackClientStopped()
```

Границы Ctags · строки 60–60

```
60 Возвращает OnAvaPlaybackClientStopped
```

<a id="sym-834810"></a>

## FAvaMediaModule::GetOnAvaPlaybackServerStarted

Plugins/VirtualProduction/Avalanche/Source/AvalancheMedia/Private/AvaMediaModule.h, строка 61 · function

```
FOnAvaPlaybackServerStarted & FAvaMediaModule::GetOnAvaPlaybackServerStarted()
```

Границы Ctags · строки 61–61

```
61 Возвращает OnAvaPlaybackServerStarted
```

<a id="sym-834811"></a>

## FAvaMediaModule::GetAvaPlaybackServerStopped

Plugins/VirtualProduction/Avalanche/Source/AvalancheMedia/Private/AvaMediaModule.h, строка 62 · function

```
FOnAvaPlaybackServerStopped & FAvaMediaModule::GetAvaPlaybackServerStopped()
```

Границы Ctags · строки 62–62

```
62 Возвращает OnAvaPlaybackServerStopped
```

<a id="sym-834812"></a>

## FAvaMediaModule::GetEditorViewportClientDelegate

Plugins/VirtualProduction/Avalanche/Source/AvalancheMedia/Private/AvaMediaModule.h, строка 63 · function

```
FGetEditorViewportClient & FAvaMediaModule::GetEditorViewportClientDelegate()
```

Границы Ctags · строки 63–63

```
63 Возвращает GetEditorViewportClient
```

<a id="sym-834813"></a>

## FAvaMediaModule::GetOnRundownServerStarted

Plugins/VirtualProduction/Avalanche/Source/AvalancheMedia/Private/AvaMediaModule.h, строка 64 · function

```
FOnRundownServerEvent & FAvaMediaModule::GetOnRundownServerStarted()
```

Границы Ctags · строки 64–64

```
64 Возвращает OnRundownServerStarted
```

<a id="sym-834814"></a>

## FAvaMediaModule::GetOnRundownServerStopping

Plugins/VirtualProduction/Avalanche/Source/AvalancheMedia/Private/AvaMediaModule.h, строка 65 · function

```
FOnRundownServerEvent & FAvaMediaModule::GetOnRundownServerStopping()
```

Границы Ctags · строки 65–65

```
65 Возвращает OnRundownServerStopping
```

<a id="sym-834815"></a>

## FAvaMediaModule::IsRundownServerStarted

Plugins/VirtualProduction/Avalanche/Source/AvalancheMedia/Private/AvaMediaModule.h, строка 66 · function

```
bool FAvaMediaModule::IsRundownServerStarted() const
```

Возвращает результат RundownServer.IsValid без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 66–66

```
66 Возвращает RundownServer.IsValid()
```

<a id="sym-834816"></a>

## FAvaMediaModule::StartRundownServer

Plugins/VirtualProduction/Avalanche/Source/AvalancheMedia/Private/AvaMediaModule.h, строка 67 · prototype

```
void FAvaMediaModule::StartRundownServer(const FString & InRundownServerName)
```

[Разбор связанной реализации](symbols-0835.md#sym-834723)

<a id="sym-834817"></a>

## FAvaMediaModule::StopRundownServer

Plugins/VirtualProduction/Avalanche/Source/AvalancheMedia/Private/AvaMediaModule.h, строка 68 · prototype

```
void FAvaMediaModule::StopRundownServer()
```

[Разбор связанной реализации](symbols-0835.md#sym-834724)

<a id="sym-834818"></a>

## FAvaMediaModule::GetRundownServer

Plugins/VirtualProduction/Avalanche/Source/AvalancheMedia/Private/AvaMediaModule.h, строка 69 · function

```
TSharedPtr<IAvaRundownServer> FAvaMediaModule::GetRundownServer() const
```

AST · строки 69–69

```
69 Возвращает RundownServer
```

<a id="sym-834819"></a>

## FAvaMediaModule::MakeDetachedRundownServer

Plugins/VirtualProduction/Avalanche/Source/AvalancheMedia/Private/AvaMediaModule.h, строка 70 · prototype

```
TSharedPtr<IAvaRundownServer> FAvaMediaModule::MakeDetachedRundownServer(const FString & InServerName)
```

[Разбор связанной реализации](symbols-0835.md#sym-834725)

<a id="sym-834820"></a>

## FAvaMediaModule::GetDeviceProviderProxyManager

Plugins/VirtualProduction/Avalanche/Source/AvalancheMedia/Private/AvaMediaModule.h, строка 71 · prototype

```
IAvaBroadcastDeviceProviderProxyManager & FAvaMediaModule::GetDeviceProviderProxyManager()
```

[Разбор связанной реализации](symbols-0835.md#sym-834775)

<a id="sym-834821"></a>

## FAvaMediaModule::GetPlayableRemoteControlPresetInfoCache

Plugins/VirtualProduction/Avalanche/Source/AvalancheMedia/Private/AvaMediaModule.h, строка 72 · prototype

```
IAvaPlayableRemoteControlPresetInfoCache & FAvaMediaModule::GetPlayableRemoteControlPresetInfoCache() const
```

[Разбор связанной реализации](symbols-0835.md#sym-834776)

<a id="sym-834822"></a>

## FAvaMediaModule::PostEngineInit

Plugins/VirtualProduction/Avalanche/Source/AvalancheMedia/Private/AvaMediaModule.h, строка 76 · prototype

```
void FAvaMediaModule::PostEngineInit()
```

[Разбор связанной реализации](symbols-0835.md#sym-834744)

<a id="sym-834823"></a>

## FAvaMediaModule::EnginePreExit

Plugins/VirtualProduction/Avalanche/Source/AvalancheMedia/Private/AvaMediaModule.h, строка 77 · prototype

```
void FAvaMediaModule::EnginePreExit()
```

[Разбор связанной реализации](symbols-0835.md#sym-834745)

<a id="sym-834824"></a>

## FAvaMediaModule::PrePIEEnded

Plugins/VirtualProduction/Avalanche/Source/AvalancheMedia/Private/AvaMediaModule.h, строка 78 · prototype

```
void FAvaMediaModule::PrePIEEnded(const bool)
```

[Разбор связанной реализации](symbols-0835.md#sym-834746)

<a id="sym-834825"></a>

## FAvaMediaModule::StopAllServices

Plugins/VirtualProduction/Avalanche/Source/AvalancheMedia/Private/AvaMediaModule.h, строка 79 · prototype

```
void FAvaMediaModule::StopAllServices()
```

[Разбор связанной реализации](symbols-0835.md#sym-834747)

<a id="sym-834826"></a>

## FAvaMediaModule::ConditionalCreateLocalPlaybackManager

Plugins/VirtualProduction/Avalanche/Source/AvalancheMedia/Private/AvaMediaModule.h, строка 80 · prototype

```
void FAvaMediaModule::ConditionalCreateLocalPlaybackManager()
```

[Разбор связанной реализации](symbols-0835.md#sym-834748)

<a id="sym-834827"></a>

## FAvaMediaModule::ConditionalCreateManagedInstanceCache

Plugins/VirtualProduction/Avalanche/Source/AvalancheMedia/Private/AvaMediaModule.h, строка 81 · prototype

```
void FAvaMediaModule::ConditionalCreateManagedInstanceCache()
```

[Разбор связанной реализации](symbols-0835.md#sym-834749)

<a id="sym-834828"></a>

## FAvaMediaModule::StartRundownServerCommand

Plugins/VirtualProduction/Avalanche/Source/AvalancheMedia/Private/AvaMediaModule.h, строка 84 · prototype

```
void FAvaMediaModule::StartRundownServerCommand(const TArray<FString> & Args)
```

[Разбор связанной реализации](symbols-0835.md#sym-834750)

Комментарий исходника

```
Command handlers
```

<a id="sym-834829"></a>

## FAvaMediaModule::StopRundownServerCommand

Plugins/VirtualProduction/Avalanche/Source/AvalancheMedia/Private/AvaMediaModule.h, строка 85 · prototype

```
void FAvaMediaModule::StopRundownServerCommand(const TArray<FString> & Args)
```

[Разбор связанной реализации](symbols-0835.md#sym-834751)

<a id="sym-834830"></a>

## FAvaMediaModule::StartPlaybackServerCommand

Plugins/VirtualProduction/Avalanche/Source/AvalancheMedia/Private/AvaMediaModule.h, строка 86 · prototype

```
void FAvaMediaModule::StartPlaybackServerCommand(const TArray<FString> & InArgs)
```

[Разбор связанной реализации](symbols-0835.md#sym-834752)

<a id="sym-834831"></a>

## FAvaMediaModule::StopPlaybackServerCommand

Plugins/VirtualProduction/Avalanche/Source/AvalancheMedia/Private/AvaMediaModule.h, строка 87 · prototype

```
void FAvaMediaModule::StopPlaybackServerCommand(const TArray<FString> & InArgs)
```

[Разбор связанной реализации](symbols-0835.md#sym-834753)

<a id="sym-834832"></a>

## FAvaMediaModule::StartPlaybackClientCommand

Plugins/VirtualProduction/Avalanche/Source/AvalancheMedia/Private/AvaMediaModule.h, строка 88 · prototype

```
void FAvaMediaModule::StartPlaybackClientCommand(const TArray<FString> & InArgs)
```

[Разбор связанной реализации](symbols-0835.md#sym-834754)

<a id="sym-834833"></a>

## FAvaMediaModule::StopPlaybackClientCommand

Plugins/VirtualProduction/Avalanche/Source/AvalancheMedia/Private/AvaMediaModule.h, строка 89 · prototype

```
void FAvaMediaModule::StopPlaybackClientCommand(const TArray<FString> & InArgs)
```

[Разбор связанной реализации](symbols-0835.md#sym-834755)

<a id="sym-834834"></a>

## FAvaMediaModule::LaunchLocalPlaybackServerCommand

Plugins/VirtualProduction/Avalanche/Source/AvalancheMedia/Private/AvaMediaModule.h, строка 90 · function

```
void FAvaMediaModule::LaunchLocalPlaybackServerCommand(const TArray<FString> & InArgs)
```

Передаёт управление LaunchGameModeLocalPlaybackServer без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 90–90

```
90 Вызывает LaunchGameModeLocalPlaybackServer()
```

<a id="sym-834835"></a>

## FAvaMediaModule::StopLocalPlaybackServerCommand

Plugins/VirtualProduction/Avalanche/Source/AvalancheMedia/Private/AvaMediaModule.h, строка 91 · function

```
void FAvaMediaModule::StopLocalPlaybackServerCommand(const TArray<FString> & InArgs)
```

Передаёт управление StopGameModeLocalPlaybackServer без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 91–91

```
91 Вызывает StopGameModeLocalPlaybackServer()
```

<a id="sym-834836"></a>

## FAvaMediaModule::StartHttpPlaybackServerCommand

Plugins/VirtualProduction/Avalanche/Source/AvalancheMedia/Private/AvaMediaModule.h, строка 93 · prototype

```
void FAvaMediaModule::StartHttpPlaybackServerCommand(const TArray<FString> & InArgs)
```

[Разбор связанной реализации](symbols-0835.md#sym-834756)

<a id="sym-834837"></a>

## FAvaMediaModule::StopHttpPlaybackServerCommand

Plugins/VirtualProduction/Avalanche/Source/AvalancheMedia/Private/AvaMediaModule.h, строка 94 · prototype

```
void FAvaMediaModule::StopHttpPlaybackServerCommand(const TArray<FString> & InArgs)
```

[Разбор связанной реализации](symbols-0835.md#sym-834757)

<a id="sym-834838"></a>

## FAvaMediaModule::SaveDeviceProvidersCommand

Plugins/VirtualProduction/Avalanche/Source/AvalancheMedia/Private/AvaMediaModule.h, строка 96 · prototype

```
void FAvaMediaModule::SaveDeviceProvidersCommand(const TArray<FString> & InArgs)
```

[Разбор связанной реализации](symbols-0835.md#sym-834758)

<a id="sym-834839"></a>

## FAvaMediaModule::LoadDeviceProvidersCommand

Plugins/VirtualProduction/Avalanche/Source/AvalancheMedia/Private/AvaMediaModule.h, строка 97 · prototype

```
void FAvaMediaModule::LoadDeviceProvidersCommand(const TArray<FString> & InArgs)
```

[Разбор связанной реализации](symbols-0835.md#sym-834759)

<a id="sym-834840"></a>

## FAvaMediaModule::UnloadDeviceProvidersCommand

Plugins/VirtualProduction/Avalanche/Source/AvalancheMedia/Private/AvaMediaModule.h, строка 98 · prototype

```
void FAvaMediaModule::UnloadDeviceProvidersCommand(const TArray<FString> & InArgs)
```

[Разбор связанной реализации](symbols-0835.md#sym-834760)

<a id="sym-834841"></a>

## FAvaMediaModule::ListDeviceProvidersCommand

Plugins/VirtualProduction/Avalanche/Source/AvalancheMedia/Private/AvaMediaModule.h, строка 99 · prototype

```
void FAvaMediaModule::ListDeviceProvidersCommand(const TArray<FString> & InArgs)
```

[Разбор связанной реализации](symbols-0835.md#sym-834761)

<a id="sym-834842"></a>

## FAvaMediaModule::HandleStatCommand

Plugins/VirtualProduction/Avalanche/Source/AvalancheMedia/Private/AvaMediaModule.h, строка 100 · prototype

```
void FAvaMediaModule::HandleStatCommand(const TArray<FString> & InArgs)
```

[Разбор связанной реализации](symbols-0835.md#sym-834762)

<a id="sym-834843"></a>

## FAvaMediaModule::OnAvaPlaybackClientConnectionEvent

Plugins/VirtualProduction/Avalanche/Source/AvalancheMedia/Private/AvaMediaModule.h, строка 103 · prototype

```
void FAvaMediaModule::OnAvaPlaybackClientConnectionEvent(IAvaPlaybackClient & InPlaybackClient,const UE::AvaPlaybackClient::Delegates::FConnectionEventArgs & InArgs)
```

[Разбор связанной реализации](symbols-0835.md#sym-834763)

Комментарий исходника

```
Event Handlers
```

<a id="sym-834844"></a>

## FAvaMediaModule::FLocalBroadcastSettings::~FLocalBroadcastSettings

Plugins/VirtualProduction/Avalanche/Source/AvalancheMedia/Private/AvaMediaModule.h, строка 121 · prototype

```
FAvaMediaModule::FLocalBroadcastSettings::~FLocalBroadcastSettings()
```

Явное объявление · строки 121–121

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-834845"></a>

## FAvaMediaModule::FLocalBroadcastSettings::GetChannelClearColor

Plugins/VirtualProduction/Avalanche/Source/AvalancheMedia/Private/AvaMediaModule.h, строка 124 · prototype

```
const FLinearColor & FAvaMediaModule::FLocalBroadcastSettings::GetChannelClearColor() const
```

[Разбор связанной реализации](symbols-0835.md#sym-834764)

Комментарий исходника

```
~ Begin IAvaBroadcastSettings
```

<a id="sym-834846"></a>

## FAvaMediaModule::FLocalBroadcastSettings::GetDefaultPixelFormat

Plugins/VirtualProduction/Avalanche/Source/AvalancheMedia/Private/AvaMediaModule.h, строка 125 · prototype

```
EPixelFormat FAvaMediaModule::FLocalBroadcastSettings::GetDefaultPixelFormat() const
```

[Разбор связанной реализации](symbols-0835.md#sym-834765)

<a id="sym-834847"></a>

## FAvaMediaModule::FLocalBroadcastSettings::GetDefaultResolution

Plugins/VirtualProduction/Avalanche/Source/AvalancheMedia/Private/AvaMediaModule.h, строка 126 · prototype

```
const FIntPoint & FAvaMediaModule::FLocalBroadcastSettings::GetDefaultResolution() const
```

[Разбор связанной реализации](symbols-0835.md#sym-834766)

<a id="sym-834848"></a>

## FAvaMediaModule::FLocalBroadcastSettings::IsDrawPlaceholderWidget

Plugins/VirtualProduction/Avalanche/Source/AvalancheMedia/Private/AvaMediaModule.h, строка 127 · prototype

```
bool FAvaMediaModule::FLocalBroadcastSettings::IsDrawPlaceholderWidget() const
```

[Разбор связанной реализации](symbols-0835.md#sym-834767)

<a id="sym-834849"></a>

## FAvaMediaModule::FLocalBroadcastSettings::GetPlaceholderWidgetClass

Plugins/VirtualProduction/Avalanche/Source/AvalancheMedia/Private/AvaMediaModule.h, строка 128 · prototype

```
const FSoftObjectPath & FAvaMediaModule::FLocalBroadcastSettings::GetPlaceholderWidgetClass() const
```

[Разбор связанной реализации](symbols-0835.md#sym-834768)

<a id="sym-834850"></a>

## FAvaMediaModule::FBroadcastSettingsBridge::FBroadcastSettingsBridge

Plugins/VirtualProduction/Avalanche/Source/AvalancheMedia/Private/AvaMediaModule.h, строка 141 · function

```
FAvaMediaModule::FBroadcastSettingsBridge::FBroadcastSettingsBridge(FAvaMediaModule * Module)
```

AST · строки 141–141

```
141 Инициализирует — : ParentModule(Module)
141 Пустое тело функции.
```

<a id="sym-834851"></a>

## FAvaMediaModule::FBroadcastSettingsBridge::~FBroadcastSettingsBridge

Plugins/VirtualProduction/Avalanche/Source/AvalancheMedia/Private/AvaMediaModule.h, строка 142 · prototype

```
FAvaMediaModule::FBroadcastSettingsBridge::~FBroadcastSettingsBridge()
```

Явное объявление · строки 142–142

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-834852"></a>

## FAvaMediaModule::FBroadcastSettingsBridge::GetChannelClearColor

Plugins/VirtualProduction/Avalanche/Source/AvalancheMedia/Private/AvaMediaModule.h, строка 145 · prototype

```
const FLinearColor & FAvaMediaModule::FBroadcastSettingsBridge::GetChannelClearColor() const
```

[Разбор связанной реализации](symbols-0835.md#sym-834769)

Комментарий исходника

```
~ Begin IAvaBroadcastSettings
```

<a id="sym-834853"></a>

## FAvaMediaModule::FBroadcastSettingsBridge::GetDefaultPixelFormat

Plugins/VirtualProduction/Avalanche/Source/AvalancheMedia/Private/AvaMediaModule.h, строка 146 · prototype

```
EPixelFormat FAvaMediaModule::FBroadcastSettingsBridge::GetDefaultPixelFormat() const
```

[Разбор связанной реализации](symbols-0835.md#sym-834770)

<a id="sym-834854"></a>

## FAvaMediaModule::FBroadcastSettingsBridge::GetDefaultResolution

Plugins/VirtualProduction/Avalanche/Source/AvalancheMedia/Private/AvaMediaModule.h, строка 147 · prototype

```
const FIntPoint & FAvaMediaModule::FBroadcastSettingsBridge::GetDefaultResolution() const
```

[Разбор связанной реализации](symbols-0835.md#sym-834771)

<a id="sym-834855"></a>

## FAvaMediaModule::FBroadcastSettingsBridge::IsDrawPlaceholderWidget

Plugins/VirtualProduction/Avalanche/Source/AvalancheMedia/Private/AvaMediaModule.h, строка 148 · prototype

```
bool FAvaMediaModule::FBroadcastSettingsBridge::IsDrawPlaceholderWidget() const
```

[Разбор связанной реализации](symbols-0835.md#sym-834772)

<a id="sym-834856"></a>

## FAvaMediaModule::FBroadcastSettingsBridge::GetPlaceholderWidgetClass

Plugins/VirtualProduction/Avalanche/Source/AvalancheMedia/Private/AvaMediaModule.h, строка 149 · prototype

```
const FSoftObjectPath & FAvaMediaModule::FBroadcastSettingsBridge::GetPlaceholderWidgetClass() const
```

[Разбор связанной реализации](symbols-0835.md#sym-834773)

<a id="sym-834857"></a>

## FAvaMediaModule::FBroadcastSettingsBridge::GetSettings

Plugins/VirtualProduction/Avalanche/Source/AvalancheMedia/Private/AvaMediaModule.h, строка 153 · prototype

```
const IAvaBroadcastSettings & FAvaMediaModule::FBroadcastSettingsBridge::GetSettings() const
```

[Разбор связанной реализации](symbols-0835.md#sym-834774)

<a id="sym-834858"></a>

## UE::AvaMediaRenderTargetUtils::CreateDefaultRenderTarget

Plugins/VirtualProduction/Avalanche/Source/AvalancheMedia/Private/AvaMediaRenderTargetUtils.cpp, строка 13 · function

```
UTextureRenderTarget2D * UE::AvaMediaRenderTargetUtils::CreateDefaultRenderTarget(FName InBaseName)
```

AST · строки 13–21

```
15 Объявляет — const FName TargetName = MakeUniqueObjectName(GetTransientPackage(), UTextureRenderTarget2D::StaticClass(), InBaseName);
16 Объявляет — UTextureRenderTarget2D* const RenderTarget = NewObject<UTextureRenderTarget2D>(GetTransientPackage(), TargetName);
18 Записывает в RenderTarget->bForceLinearGamma значение false
19 Записывает в RenderTarget->bAutoGenerateMips значение false
20 Возвращает RenderTarget
```

<a id="sym-834859"></a>

## UE::AvaMediaRenderTargetUtils::SetupRenderTargetGamma

Plugins/VirtualProduction/Avalanche/Source/AvalancheMedia/Private/AvaMediaRenderTargetUtils.cpp, строка 23 · function

```
bool UE::AvaMediaRenderTargetUtils::SetupRenderTargetGamma(UTextureRenderTarget2D * InRenderTarget)
```

AST · строки 23–42

```
29 Если (IsFloatFormat(InRenderTarget))
34   Объявляет — const float TargetGamma = GEngine ? GEngine->GetDisplayGamma() : 2.2f;
35   Если (InRenderTarget->TargetGamma != TargetGamma)
37     Записывает в InRenderTarget->TargetGamma значение TargetGamma
38     Возвращает true
41 Возвращает false
```

<a id="sym-834860"></a>

## UE::AvaMediaRenderTargetUtils::UpdateRenderTarget

Plugins/VirtualProduction/Avalanche/Source/AvalancheMedia/Private/AvaMediaRenderTargetUtils.cpp, строка 44 · function

```
void UE::AvaMediaRenderTargetUtils::UpdateRenderTarget(UTextureRenderTarget2D * InRenderTarget,const FIntPoint & InSize,EPixelFormat InFormat,const FLinearColor & InClearColor)
```

AST · строки 44–69

```
46 Вызывает check(InSize.X > 0 && InSize.Y > 0)
47 Вызывает check(InFormat != PF_Unknown)
49 Если (!ensure(InRenderTarget))
51   Завершает вызов без значения
54 Объявляет — bool bNeedInitFormat = InRenderTarget->OverrideFormat != InFormat || InRenderTarget->ClearColor != InClearColor;
57 Обновляет bNeedInitFormat операцией |= с SetupRenderTargetGamma(InRenderTarget)
59 Если (bNeedInitFormat)
61   Записывает в InRenderTarget->ClearColor значение InClearColor
62   Вызывает InRenderTarget->InitCustomFormat(InSize.X, InSize.Y, InFormat, InRenderTarget->bForceLinearGamma)
63   Вызывает InRenderTarget->UpdateResourceImmediate()
65 Иначе
67   Вызывает InRenderTarget->ResizeTarget(InSize.X, InSize.Y)
```

<a id="sym-834861"></a>

## UE::AvaMediaRenderTargetUtils::GetRenderTargetSizeSafe

Plugins/VirtualProduction/Avalanche/Source/AvalancheMedia/Private/AvaMediaRenderTargetUtils.cpp, строка 71 · function

```
FIntPoint UE::AvaMediaRenderTargetUtils::GetRenderTargetSizeSafe(const UTextureRenderTarget2D * InRenderTarget)
```

AST · строки 71–74

```
73 Возвращает InRenderTarget ? FIntPoint(InRenderTarget->SizeX, InRenderTarget->SizeY) : FIntPoint(0,0)
```

<a id="sym-834862"></a>

## UE::AvaMediaRenderTargetUtils::GetRenderTargetSize

Plugins/VirtualProduction/Avalanche/Source/AvalancheMedia/Private/AvaMediaRenderTargetUtils.cpp, строка 76 · function

```
FIntPoint UE::AvaMediaRenderTargetUtils::GetRenderTargetSize(const UTextureRenderTarget2D * InRenderTarget)
```

AST · строки 76–83

```
78 Если (ensure(IsValid(InRenderTarget)))
80   Возвращает FIntPoint(InRenderTarget->SizeX, InRenderTarget->SizeY)
82 Возвращает FIntPoint(0,0)
```

<a id="sym-834863"></a>

## UE::AvaMediaRenderTargetUtils::IsFloatFormat

Plugins/VirtualProduction/Avalanche/Source/AvalancheMedia/Private/AvaMediaRenderTargetUtils.cpp, строка 85 · function

```
bool UE::AvaMediaRenderTargetUtils::IsFloatFormat(ETextureRenderTargetFormat InFormat)
```

AST · строки 85–89

```
87 Возвращает InFormat == RTF_R16f || InFormat == RTF_RG16f || InFormat == RTF_RGBA16f || InFormat == RTF_R32f || InFormat == RTF_RG32f || InFormat == RTF_RGBA32f
```

<a id="sym-834864"></a>

## UE::AvaMediaRenderTargetUtils::IsFloatFormat

Plugins/VirtualProduction/Avalanche/Source/AvalancheMedia/Private/AvaMediaRenderTargetUtils.cpp, строка 91 · function

```
bool UE::AvaMediaRenderTargetUtils::IsFloatFormat(const UTextureRenderTarget2D * InRenderTarget)
```

AST · строки 91–104

```
93 Если (ensure(IsValid(InRenderTarget)))
95   Если (InRenderTarget->OverrideFormat != PF_Unknown)
98     Объявляет — const EPixelFormat Format = InRenderTarget->GetFormat();
99     Возвращает IsHDR(Format) || Format == PF_G16R16F || Format == PF_G32R32F || Format == PF_FloatR11G11B10
101   Возвращает IsFloatFormat(InRenderTarget->RenderTargetFormat)
103 Возвращает false
```

<a id="sym-834865"></a>

## UE::AvaMediaRenderTargetUtils::IsSingleChannelAlpha

Plugins/VirtualProduction/Avalanche/Source/AvalancheMedia/Private/AvaMediaRenderTargetUtils.cpp, строка 106 · function

```
bool UE::AvaMediaRenderTargetUtils::IsSingleChannelAlpha(EPixelFormat InFormat)
```

AST · строки 106–109

```
108 Возвращает (InFormat == PF_A1 || InFormat == PF_A8)
```

<a id="sym-834866"></a>

## UE::AvaMediaRenderTargetUtils::GetNumColorComponents

Plugins/VirtualProduction/Avalanche/Source/AvalancheMedia/Private/AvaMediaRenderTargetUtils.cpp, строка 111 · function

```
int32 UE::AvaMediaRenderTargetUtils::GetNumColorComponents(EPixelFormat InFormat)
```

AST · строки 111–123

```
113 Объявляет — const FPixelFormatInfo& FormatInfo = GPixelFormats[InFormat];
116 Если (IsSingleChannelAlpha(InFormat) || FormatInfo.Supported == false)
118   Возвращает 0
122 Возвращает (FormatInfo.NumComponents > 3) ? 3 : FormatInfo.NumComponents
```

<a id="sym-834867"></a>

## UE::AvaMediaRenderTargetUtils::GetNumBitsPerChannel

Plugins/VirtualProduction/Avalanche/Source/AvalancheMedia/Private/AvaMediaRenderTargetUtils.cpp, строка 129 · function

```
int32 UE::AvaMediaRenderTargetUtils::GetNumBitsPerChannel(EPixelFormat InFormat)
```

AST · строки 129–143

```
131 Объявляет — const FPixelFormatInfo& FormatInfo = GPixelFormats[InFormat];
132 Если (FormatInfo.Supported == false || FormatInfo.NumComponents == 0)
134   Возвращает 0
137 Объявляет — const int32 PixelsPerBlock = FormatInfo.BlockSizeX * FormatInfo.BlockSizeY * FormatInfo.BlockSizeZ;
138 Если (PixelsPerBlock == 0)
140   Возвращает 0
142 Возвращает 8 * FormatInfo.BlockBytes / (PixelsPerBlock * FormatInfo.NumComponents)
```

<a id="sym-834868"></a>

## UE::AvaMediaRenderTargetUtils::GetNumColorChannelBits

Plugins/VirtualProduction/Avalanche/Source/AvalancheMedia/Private/AvaMediaRenderTargetUtils.cpp, строка 146 · function

```
int32 UE::AvaMediaRenderTargetUtils::GetNumColorChannelBits(EPixelFormat InFormat)
```

AST · строки 146–161

```
150 Если (IsSingleChannelAlpha(InFormat))
152   Возвращает 0
155 Если (InFormat == PF_A2B10G10R10)
157   Возвращает 10
160 Возвращает GetNumBitsPerChannel(InFormat)
```

<a id="sym-834869"></a>

## UE::AvaMediaRenderTargetUtils::HasAlpha

Plugins/VirtualProduction/Avalanche/Source/AvalancheMedia/Private/AvaMediaRenderTargetUtils.cpp, строка 163 · function

```
bool UE::AvaMediaRenderTargetUtils::HasAlpha(EPixelFormat InFormat)
```

AST · строки 163–174

```
166 Если (IsSingleChannelAlpha(InFormat))
168   Возвращает true
172 Объявляет — const FPixelFormatInfo& FormatInfo = GPixelFormats[InFormat];
173 Возвращает FormatInfo.Supported == true && FormatInfo.NumComponents == 4
```

<a id="sym-834870"></a>

## UE::AvaMediaRenderTargetUtils::GetNumAlphaChannelBits

Plugins/VirtualProduction/Avalanche/Source/AvalancheMedia/Private/AvaMediaRenderTargetUtils.cpp, строка 177 · function

```
int32 UE::AvaMediaRenderTargetUtils::GetNumAlphaChannelBits(EPixelFormat InFormat)
```

AST · строки 177–186

```
180 Если (InFormat == PF_A2B10G10R10)
182   Возвращает 2
185 Возвращает HasAlpha(InFormat) ? GetNumBitsPerChannel(InFormat) : 0
```

<a id="sym-834871"></a>

## UE::AvaMediaSerializationUtils::Private::SerializeObject

Plugins/VirtualProduction/Avalanche/Source/AvalancheMedia/Private/AvaMediaSerializationUtils.cpp, строка 11 · function

```
void UE::AvaMediaSerializationUtils::Private::SerializeObject(FStructuredArchiveRecord & InRootRecord,UObject * InObject,const TFunction<bool (FProperty *)> & InShouldSkipProperty)
```

AST · строки 11–45

```
13 Если (!InObject)
15   Завершает вызов без значения
18 Объявляет — FStructuredArchiveRecord ObjectRecord = InRootRecord.EnterRecord(*InObject->GetName());
19 Объявляет — FArchive& UnderlyingArchive = InRootRecord.GetUnderlyingArchive();
21 Цикл — for (FProperty* Property = InObject->GetClass()->PropertyLink; Property; Property = Property->PropertyLinkNext)
23   Если (!Property || Property->HasAnyPropertyFlags(CPF_Transient) || (InShouldSkipProperty && InShouldSkipProperty(Property)))
25     Переходит к следующей итерации — continue;
28   Объявляет — FStructuredArchiveSlot PropertyField = ObjectRecord.EnterField(*Property->GetName());
30   Цикл — for (int32 Index = 0; Index < Property->ArrayDim; ++Index)
32     Объявляет — UObject* const Archetype = InObject->GetArchetype();
34     Объявляет — void* const Data = Property->ContainerPtrToValuePtr<void>(InObject, Index);
35     Объявляет — const void* const Defaults = Property->ContainerPtrToValuePtrForDefaults<void>(Archetype->GetClass(), Archetype, Index);
40     Объявляет — FSerializedPropertyScope SerializedProperty(UnderlyingArchive, Property);
41     Вызывает Property->SerializeItem(PropertyField, Data, Defaults)
```

<a id="sym-834872"></a>

## UE::AvaMediaSerializationUtils::SerializeObject

Plugins/VirtualProduction/Avalanche/Source/AvalancheMedia/Private/AvaMediaSerializationUtils.cpp, строка 48 · function

```
void UE::AvaMediaSerializationUtils::SerializeObject(FStructuredArchiveFormatter & InFormatter,UObject * InObject,const TFunction<bool (FProperty *)> & InShouldSkipProperty)
```

Границы Ctags · строки 48–56

```
50 Ветка препроцессора — #if WITH_TEXT_ARCHIVE_SUPPORT
51   Объявляет — FStructuredArchive StructuredArchive(InFormatter);
52   Объявляет — FStructuredArchiveRecord RootRecord = StructuredArchive.Open().EnterRecord();
53   Вызывает Private::SerializeObject(RootRecord, InObject, InShouldSkipProperty)
54   Вызывает StructuredArchive.Close()
```

<a id="sym-834873"></a>

## UE::AvaMediaSerializationUtils::JsonValueConversion::BytesToString

Plugins/VirtualProduction/Avalanche/Source/AvalancheMedia/Private/AvaMediaSerializationUtils.cpp, строка 58 · function

```
void UE::AvaMediaSerializationUtils::JsonValueConversion::BytesToString(const TArray<uint8> & InValueAsBytes,FString & OutValueAsString)
```

Границы Ctags · строки 58–73

```
61 Объявляет — const TCHAR* ValueAsChars = reinterpret_cast<const TCHAR*>(InValueAsBytes.GetData());
62 Объявляет — int32 SizeInChar = InValueAsBytes.Num() / sizeof(TCHAR);
66 Если (SizeInChar > 0 && ValueAsChars[SizeInChar-1] == 0)
68   Операция — --SizeInChar
71 Вызывает OutValueAsString.Reset(SizeInChar)
72 Вызывает OutValueAsString.AppendChars(ValueAsChars, SizeInChar)
```

<a id="sym-834874"></a>

## UAvaMediaSettings::UAvaMediaSettings

Plugins/VirtualProduction/Avalanche/Source/AvalancheMedia/Private/AvaMediaSettings.cpp, строка 12 · function

```
UAvaMediaSettings::UAvaMediaSettings()
```

AST · строки 12–20

```
14 Записывает в CategoryName значение TEXT("Motion Design")
15 Записывает в SectionName значение TEXT("Playback & Broadcast")
16 Записывает в PlayableSettings.SynchronizedEventsFeature.Implementation значение SynchronizedEventsFeatureSelection_Default.ToString()
19 Вызывает PlayableSettings.IgnoredControllerPostfix.Add(TEXT("__"))
```

<a id="sym-834875"></a>

## UAvaMediaSettings::GetSingletonInstance

Plugins/VirtualProduction/Avalanche/Source/AvalancheMedia/Private/AvaMediaSettings.cpp, строка 22 · function

```
UAvaMediaSettings * UAvaMediaSettings::GetSingletonInstance()
```

AST · строки 22–32

```
24 Объявляет — UAvaMediaSettings* DefaultSettings = GetMutableDefault<UAvaMediaSettings>();
25 Объявляет — static bool bInitialized = false;
26 Если (!bInitialized)
28   Записывает в bInitialized значение true
29   Вызывает DefaultSettings->SetFlags(RF_Transactional)
31 Возвращает DefaultSettings
```

<a id="sym-834876"></a>

## UAvaMediaSettings::ToLogVerbosity

Plugins/VirtualProduction/Avalanche/Source/AvalancheMedia/Private/AvaMediaSettings.cpp, строка 34 · function

```
ELogVerbosity::Type UAvaMediaSettings::ToLogVerbosity(EAvaMediaLogVerbosity InAvaMediaLogVerbosity)
```

AST · строки 34–57

```
36 Выбор ветви — switch (InAvaMediaLogVerbosity)
38   Ветка EAvaMediaLogVerbosity::NoLogging
39     Возвращает ELogVerbosity::NoLogging
40   Ветка EAvaMediaLogVerbosity::Fatal
41     Возвращает ELogVerbosity::Fatal
42   Ветка EAvaMediaLogVerbosity::Error
43     Возвращает ELogVerbosity::Error
44   Ветка EAvaMediaLogVerbosity::Warning
45     Возвращает ELogVerbosity::Warning
46   Ветка EAvaMediaLogVerbosity::Display
47     Возвращает ELogVerbosity::Display
48   Ветка EAvaMediaLogVerbosity::Log
49     Возвращает ELogVerbosity::Log
50   Ветка EAvaMediaLogVerbosity::Verbose
51     Возвращает ELogVerbosity::Verbose
52   Ветка EAvaMediaLogVerbosity::VeryVerbose
53     Возвращает ELogVerbosity::VeryVerbose
54   Ветка default
55     Возвращает ELogVerbosity::NoLogging
```

<a id="sym-834877"></a>

## UAvaMediaSettings::GenerateLocalPlaybackServerCommandLine

Plugins/VirtualProduction/Avalanche/Source/AvalancheMedia/Private/AvaMediaSettings.cpp, строка 59 · function

```
FString UAvaMediaSettings::GenerateLocalPlaybackServerCommandLine() const
```

AST · строки 59–104

```
61 Объявляет — const FAvaMediaLocalPlaybackServerSettings& Settings = LocalPlaybackServerSettings;
63 Объявляет — FString CommandLine;
64 Обновляет CommandLine операцией += с FString::Printf(TEXT("-game -windowed -ResX=%d -ResY=%d -messaging"), Settings.Resolution.X, Settings.Resolution.Y)
65 Если (Settings.bEnableLogConsole)
67   Обновляет CommandLine операцией += с TEXT(" -log")
69 Если (Settings.bDisablePython)
71   Обновляет CommandLine операцией += с TEXT(" -DisablePython")
75 Обновляет CommandLine операцией += с FString::Printf(TEXT(" -MotionDesignPlaybackServerStart=\"%s\""), *Settings.ServerName)
76 Обновляет CommandLine операцией += с TEXT(" -MotionDesignPlaybackClientSuppress")
77 Обновляет CommandLine операцией += с FString::Printf(TEXT(" -MotionDesignPlaybackServerLogReplication=%s"), ToString(UAvaMediaSettings::ToLogVerbosity(PlaybackServerLogReplicationVerbosity)))
80 Обновляет CommandLine операцией += с TEXT(" -NoStormSyncServerAutoStart")
82 Если (!Settings.ExtraCommandLineArguments.IsEmpty())
84   Обновляет CommandLine операцией += с TEXT(" ")
85   Обновляет CommandLine операцией += с Settings.ExtraCommandLineArguments
88 Объявляет — FString LogCommands;
89 Перебор — for (const FAvaPlaybackServerLoggingEntry& LoggingEntry : Settings.Logging)
91   Если (!LoggingEntry.Category.IsNone())
93     Обновляет LogCommands операцией += с FString::Printf(TEXT("%s%s %s"), LogCommands.IsEmpty() ? TEXT("") : TEXT(", "), *LoggingEntry.Category.ToString(), ToString(UAvaMediaSettings::ToLogVerbosity(LoggingEntry.VerbosityLevel)))
99 Если (!LogCommands.IsEmpty())
101   Обновляет CommandLine операцией += с FString::Printf(TEXT(" -LogCmds=\"%s\""), *LogCommands)
103 Возвращает CommandLine
```

<a id="sym-834878"></a>

## UAvaMediaSettings::PostInitProperties

Plugins/VirtualProduction/Avalanche/Source/AvalancheMedia/Private/AvaMediaSettings.cpp, строка 106 · function

```
void UAvaMediaSettings::PostInitProperties()
```

AST · строки 106–112

```
108 Вызывает Super::PostInitProperties()
109 Ветка препроцессора — #if WITH_EDITOR
110   Вызывает UpdateLocalPlaybackServerCommandLinePreview()
```

<a id="sym-834879"></a>

## UAvaMediaSettings::PostReloadConfig

Plugins/VirtualProduction/Avalanche/Source/AvalancheMedia/Private/AvaMediaSettings.cpp, строка 114 · function

```
void UAvaMediaSettings::PostReloadConfig(FProperty * InPropertyThatWasLoaded)
```

AST · строки 114–120

```
116 Вызывает Super::PostReloadConfig(InPropertyThatWasLoaded)
117 Ветка препроцессора — #if WITH_EDITOR
118   Вызывает UpdateLocalPlaybackServerCommandLinePreview()
```

<a id="sym-834880"></a>

## UAvaMediaSettings::PostEditChangeProperty

Plugins/VirtualProduction/Avalanche/Source/AvalancheMedia/Private/AvaMediaSettings.cpp, строка 123 · function

```
void UAvaMediaSettings::PostEditChangeProperty(FPropertyChangedEvent & InPropertyChangedEvent)
```

AST · строки 123–157

```
125 Вызывает Super::PostEditChangeProperty(InPropertyChangedEvent)
128 Если (InPropertyChangedEvent.MemberProperty->GetFName() == GET_MEMBER_NAME_CHECKED(UAvaMediaSettings, bAutoStartPlaybackClient))
130   Объявляет — IAvaMediaModule& AvaMediaModule = IAvaMediaModule::Get();
131   Если (bAutoStartPlaybackClient && !AvaMediaModule.IsPlaybackClientStarted())
133     Объявляет — const FText MessageText = LOCTEXT("StartPlaybackClientQuestion", "Do you want to start the playback client now?");
134     Объявляет — const EAppReturnType::Type Reply = FMessageDialog::Open(EAppMsgType::YesNo, EAppReturnType::Yes, MessageText);
136     Если (Reply == EAppReturnType::Yes)
138       Вызывает AvaMediaModule.StartPlaybackClient()
141   Иначе
141     Если (!bAutoStartPlaybackClient && AvaMediaModule.IsPlaybackClientStarted())
143       Объявляет — const FText MessageText = LOCTEXT("StopPlaybackClientQuestion", "Playback Client is currently running. Do you want to stop it now?");
144       Объявляет — const EAppReturnType::Type Reply = FMessageDialog::Open(EAppMsgType::YesNo, EAppReturnType::Yes, MessageText);
146       Если (Reply == EAppReturnType::Yes)
148         Вызывает AvaMediaModule.StopPlaybackClient()
153 Иначе
153   Если (InPropertyChangedEvent.MemberProperty->GetFName() == GET_MEMBER_NAME_CHECKED(UAvaMediaSettings, LocalPlaybackServerSettings))
155     Вызывает UpdateLocalPlaybackServerCommandLinePreview()
```

<a id="sym-834881"></a>

## UAvaMediaSettings::UpdateLocalPlaybackServerCommandLinePreview

Plugins/VirtualProduction/Avalanche/Source/AvalancheMedia/Private/AvaMediaSettings.cpp, строка 159 · function

```
void UAvaMediaSettings::UpdateLocalPlaybackServerCommandLinePreview()
```

AST · строки 159–162

```
161 Записывает в LocalPlaybackServerCommandLinePreview значение GenerateLocalPlaybackServerCommandLine()
```

<a id="sym-834882"></a>

## FAvaMediaStyle::FAvaMediaStyle

Plugins/VirtualProduction/Avalanche/Source/AvalancheMedia/Private/AvaMediaStyle.cpp, строка 9 · function

```
FAvaMediaStyle::FAvaMediaStyle()
```

AST · строки 9–24

```
10 Инициализирует — : FSlateStyleSet(TEXT("AvaMedia"))
12 Объявляет — const FVector2D Icon16x16(16.0f, 16.0f);
13 Объявляет — const FVector2D Icon200x200(200.f, 200.f);
15 Объявляет — const TSharedPtr<IPlugin> Plugin = IPluginManager::Get().FindPlugin(UE_PLUGIN_NAME);
16 Вызывает check(Plugin.IsValid())
18 Вызывает SetContentRoot(Plugin->GetBaseDir() / TEXT("Resources"))
20 Вызывает Set("AvaMedia.UnrealIcon", new IMAGE_BRUSH("Icons/MediaIcons/ue_logo", Icon200x200))
21 Вызывает Set("ClassIcon.AvaBroadcast", new IMAGE_BRUSH("Icons/MediaIcons/MediaOutput", Icon16x16))
23 Вызывает FSlateStyleRegistry::RegisterSlateStyle(*this)
```

<a id="sym-834883"></a>

## FAvaMediaStyle::~FAvaMediaStyle

Plugins/VirtualProduction/Avalanche/Source/AvalancheMedia/Private/AvaMediaStyle.cpp, строка 26 · function

```
FAvaMediaStyle::~FAvaMediaStyle()
```

Передаёт управление FSlateStyleRegistry::UnRegisterSlateStyle с аргументами *this. Сам вызов записан как отдельная инструкция.

AST · строки 26–29

```
28 Вызывает FSlateStyleRegistry::UnRegisterSlateStyle(*this)
```

<a id="sym-834884"></a>

## FAvaMediaStyle::Get

Plugins/VirtualProduction/Avalanche/Source/AvalancheMedia/Private/AvaMediaStyle.h, строка 10 · function

```
FAvaMediaStyle & FAvaMediaStyle::Get()
```

Границы Ctags · строки 10–14

```
12 Объявляет — static FAvaMediaStyle Instance;
13 Возвращает Instance
```

<a id="sym-834885"></a>

## FAvaMediaStyle::FAvaMediaStyle

Plugins/VirtualProduction/Avalanche/Source/AvalancheMedia/Private/AvaMediaStyle.h, строка 16 · prototype

```
FAvaMediaStyle::FAvaMediaStyle()
```

[Разбор связанной реализации](symbols-0835.md#sym-834882)

<a id="sym-834886"></a>

## DEFINE_LOG_CATEGORY

Plugins/VirtualProduction/Avalanche/Source/AvalancheMedia/Private/Broadcast/AvaBroadcast.cpp, строка 15 · prototype

```
DEFINE_LOG_CATEGORY(LogAvaBroadcast)
```

[Одноимённые определения макроса](macros.md#macro-422)

<a id="sym-834887"></a>

## UE::AvaBroadcast::Private::EnsureExtension

Plugins/VirtualProduction/Avalanche/Source/AvalancheMedia/Private/Broadcast/AvaBroadcast.cpp, строка 21 · function

```
FString UE::AvaBroadcast::Private::EnsureExtension(const FString & InFilename,const FString & InExtension)
```

AST · строки 21–30

```
23 Если (!FPaths::GetExtension(InFilename).Equals(InExtension, ESearchCase::IgnoreCase))
27   Возвращает InFilename + TEXT(".") + InExtension
29 Возвращает InFilename
```

<a id="sym-834888"></a>

## UE::AvaBroadcast::Private::GetConfigFilepath

Plugins/VirtualProduction/Avalanche/Source/AvalancheMedia/Private/Broadcast/AvaBroadcast.cpp, строка 32 · function

```
FString UE::AvaBroadcast::Private::GetConfigFilepath(const FString & InExtension)
```

AST · строки 32–46

```
34 Объявляет — FString BroadcastConfigName;
38 Если (!FParse::Value(FCommandLine::Get(),TEXT("MotionDesignBroadcastConfig="), BroadcastConfigName))
42   Объявляет — const bool bIsServerRunning = (IAvaMediaModule::IsModuleLoaded() && IAvaMediaModule::Get().IsPlaybackServerStarted());
43   Записывает в BroadcastConfigName значение bIsServerRunning ? TEXT("MotionDesignServerBroadcastConfig") : TEXT("MotionDesignBroadcastConfig")
45 Возвращает EnsureExtension(FPaths::ProjectConfigDir() / BroadcastConfigName, InExtension)
```

<a id="sym-834889"></a>

## UE::AvaBroadcast::Private::GetXmlSaveFilepath

Plugins/VirtualProduction/Avalanche/Source/AvalancheMedia/Private/Broadcast/AvaBroadcast.cpp, строка 48 · function

```
FString UE::AvaBroadcast::Private::GetXmlSaveFilepath()
```

AST · строки 48–51

```
50 Возвращает GetConfigFilepath(TEXT("xml"))
```

<a id="sym-834890"></a>

## UE::AvaBroadcast::Private::GetJsonSaveFilepath

Plugins/VirtualProduction/Avalanche/Source/AvalancheMedia/Private/Broadcast/AvaBroadcast.cpp, строка 53 · function

```
FString UE::AvaBroadcast::Private::GetJsonSaveFilepath()
```

AST · строки 53–56

```
55 Возвращает GetConfigFilepath(TEXT("json"))
```

<a id="sym-834891"></a>

## UAvaBroadcast::Get

Plugins/VirtualProduction/Avalanche/Source/AvalancheMedia/Private/Broadcast/AvaBroadcast.cpp, строка 60 · function

```
UAvaBroadcast & UAvaBroadcast::Get()
```

Границы Ctags · строки 60–83

```
62 Объявляет — static UAvaBroadcast* Broadcast = nullptr;
64 Если (!IsValid(Broadcast))
66   Объявляет — static const TCHAR* PackageName = TEXT("/Temp/AvaMedia/AvaBroadcast");
68   Объявляет — UPackage* const BroadcastPackage = CreatePackage(PackageName);
69   Вызывает BroadcastPackage->SetFlags(RF_Transient)
70   Вызывает BroadcastPackage->AddToRoot()
73   Записывает в Broadcast значение NewObject<UAvaBroadcast>(BroadcastPackage , TEXT("AvaBroadcast") , RF_Transactional | RF_Standalone)
77   Вызывает Broadcast->AddToRoot()
78   Вызывает Broadcast->LoadBroadcast()
81 Вызывает check(Broadcast)
82 Возвращает *Broadcast
```

<a id="sym-834892"></a>

## UAvaBroadcast::BeginDestroy

Plugins/VirtualProduction/Avalanche/Source/AvalancheMedia/Private/Broadcast/AvaBroadcast.cpp, строка 85 · function

```
void UAvaBroadcast::BeginDestroy()
```

AST · строки 85–92

```
87 Перебор — for (TPair<FName, FAvaBroadcastProfile>& Pair : Profiles)
89   Вызывает Pair.Value.BeginDestroy()
91 Вызывает Super::BeginDestroy()
```

<a id="sym-834893"></a>

## UAvaBroadcast::GetBroadcast

Plugins/VirtualProduction/Avalanche/Source/AvalancheMedia/Private/Broadcast/AvaBroadcast.cpp, строка 94 · function

```
UAvaBroadcast * UAvaBroadcast::GetBroadcast()
```

AST · строки 94–97

```
96 Возвращает &UAvaBroadcast::Get()
```

<a id="sym-834894"></a>

## UAvaBroadcast::StartBroadcast

Plugins/VirtualProduction/Avalanche/Source/AvalancheMedia/Private/Broadcast/AvaBroadcast.cpp, строка 99 · function

```
void UAvaBroadcast::StartBroadcast()
```

AST · строки 99–108

```
101 Если (IsBroadcastingAllChannels())
103   Завершает вызов без значения
106 Объявляет — FAvaBroadcastProfile& Profile = GetCurrentProfile();
107 Вызывает Profile.StartChannelBroadcast()
```

<a id="sym-834895"></a>

## UAvaBroadcast::StopBroadcast

Plugins/VirtualProduction/Avalanche/Source/AvalancheMedia/Private/Broadcast/AvaBroadcast.cpp, строка 110 · function

```
void UAvaBroadcast::StopBroadcast()
```

AST · строки 110–113

```
112 Вызывает GetCurrentProfile().StopChannelBroadcast()
```

<a id="sym-834896"></a>

## UAvaBroadcast::IsBroadcastingAnyChannel

Plugins/VirtualProduction/Avalanche/Source/AvalancheMedia/Private/Broadcast/AvaBroadcast.cpp, строка 115 · function

```
bool UAvaBroadcast::IsBroadcastingAnyChannel() const
```

AST · строки 115–118

```
117 Возвращает GetCurrentProfile().IsBroadcastingAnyChannel()
```

<a id="sym-834897"></a>

## UAvaBroadcast::IsBroadcastingAllChannels

Plugins/VirtualProduction/Avalanche/Source/AvalancheMedia/Private/Broadcast/AvaBroadcast.cpp, строка 120 · function

```
bool UAvaBroadcast::IsBroadcastingAllChannels() const
```

AST · строки 120–123

```
122 Возвращает GetCurrentProfile().IsBroadcastingAllChannels()
```

<a id="sym-834898"></a>

## UAvaBroadcast::ConditionalStartBroadcastChannel

Plugins/VirtualProduction/Avalanche/Source/AvalancheMedia/Private/Broadcast/AvaBroadcast.cpp, строка 125 · function

```
bool UAvaBroadcast::ConditionalStartBroadcastChannel(const FName & InChannelName)
```

AST · строки 125–141

```
127 Объявляет — FAvaBroadcastOutputChannel& Channel = GetCurrentProfile().GetChannelMutable(InChannelName);
128 Если (!Channel.IsValidChannel())
130   Вызывает UE_LOGF(LogAvaBroadcast, Error, "Start Broadcast failed: Channel \"%ls\" of Profile \"%ls\" is not valid.", *InChannelName.ToString(), *GetCurrentProfileName().ToString())
133   Возвращает false
136 Если (Channel.GetState() == EAvaBroadcastChannelState::Idle)
138   Вызывает Channel.StartChannelBroadcast()
140 Возвращает true
```

<a id="sym-834899"></a>

## UAvaBroadcast::GetProfileNames

Plugins/VirtualProduction/Avalanche/Source/AvalancheMedia/Private/Broadcast/AvaBroadcast.cpp, строка 144 · function

```
TArray<FName> UAvaBroadcast::GetProfileNames() const
```

AST · строки 144–149

```
146 Объявляет — TArray<FName> ProfileNames;
147 Вызывает Profiles.GetKeys(ProfileNames)
148 Возвращает ProfileNames
```

<a id="sym-834900"></a>

## UAvaBroadcast::GetProfiles

Plugins/VirtualProduction/Avalanche/Source/AvalancheMedia/Private/Broadcast/AvaBroadcast.cpp, строка 151 · function

```
const TMap<FName,FAvaBroadcastProfile> & UAvaBroadcast::GetProfiles() const
```

Границы Ctags · строки 151–154

```
153 Возвращает Profiles
```

<a id="sym-834901"></a>

## UAvaBroadcast::CreateProfile

Plugins/VirtualProduction/Avalanche/Source/AvalancheMedia/Private/Broadcast/AvaBroadcast.cpp, строка 156 · function

```
FName UAvaBroadcast::CreateProfile(FName InProfileName,bool bMakeCurrentProfile)
```

AST · строки 156–172

```
158 Если (InProfileName == NAME_None)
160   Объявляет — static const FText DefaultProfileName = LOCTEXT("DefaultProfileName", "Profile");
161   Записывает в InProfileName значение FName(DefaultProfileName.ToString(), 0)
164 Объявляет — FAvaBroadcastProfile& Profile = CreateProfileInternal(InProfileName);
166 Если (bMakeCurrentProfile)
168   Вызывает SetCurrentProfile(Profile.GetName())
171 Возвращает Profile.GetName()
```

<a id="sym-834902"></a>

## UAvaBroadcast::DuplicateProfile

Plugins/VirtualProduction/Avalanche/Source/AvalancheMedia/Private/Broadcast/AvaBroadcast.cpp, строка 174 · function

```
bool UAvaBroadcast::DuplicateProfile(FName InNewProfile,FName InTemplateProfile,bool bMakeCurrentProfile)
```

AST · строки 174–197

```
176 Объявляет — const FAvaBroadcastProfile* const TemplateProfile = Profiles.Find(InTemplateProfile);
178 Если (TemplateProfile)
180   Если (InNewProfile == NAME_None)
182     Записывает в InNewProfile значение InTemplateProfile
185   Объявляет — FAvaBroadcastProfile& Profile = CreateProfileInternal(InNewProfile);
186   Вызывает FAvaBroadcastProfile::CopyProfiles(*TemplateProfile, Profile)
188   Если (bMakeCurrentProfile)
190     Вызывает SetCurrentProfile(Profile.GetName())
193   Возвращает true
196 Возвращает false
```

<a id="sym-834903"></a>

## UAvaBroadcast::DuplicateCurrentProfile

Plugins/VirtualProduction/Avalanche/Source/AvalancheMedia/Private/Broadcast/AvaBroadcast.cpp, строка 199 · function

```
bool UAvaBroadcast::DuplicateCurrentProfile(FName InProfileName,bool bMakeCurrentProfile)
```

Возвращает результат DuplicateProfile с аргументами InProfileName, CurrentProfile, bMakeCurrentProfile. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 199–202

```
201 Возвращает DuplicateProfile(InProfileName, CurrentProfile, bMakeCurrentProfile)
```

<a id="sym-834904"></a>

## UAvaBroadcast::RemoveProfile

Plugins/VirtualProduction/Avalanche/Source/AvalancheMedia/Private/Broadcast/AvaBroadcast.cpp, строка 204 · function

```
bool UAvaBroadcast::RemoveProfile(FName InProfileName)
```

AST · строки 204–227

```
206 Объявляет — const bool bRemovingCurrentProfile = CurrentProfile == InProfileName;
207 Объявляет — const bool bIsLastRemainingProfile = Profiles.Num() == 1;
208 Объявляет — const bool bIsBroadcasting = IsBroadcastingAnyChannel();
211 Объявляет — const bool bCanRemoveProfile = !bIsLastRemainingProfile && !(bIsBroadcasting && bRemovingCurrentProfile);
213 Если (bCanRemoveProfile)
215   Объявляет — const int32 RemoveCount = Profiles.Remove(InProfileName);
218   Если (bRemovingCurrentProfile)
220     Записывает в CurrentProfile значение NAME_None
221     Вызывает EnsureValidCurrentProfile()
224   Возвращает RemoveCount > 0
226 Возвращает false
```

<a id="sym-834905"></a>

## UAvaBroadcast::CanRenameProfile

Plugins/VirtualProduction/Avalanche/Source/AvalancheMedia/Private/Broadcast/AvaBroadcast.cpp, строка 229 · function

```
bool UAvaBroadcast::CanRenameProfile(FName InProfileName,FName InNewProfileName,FText * OutErrorMessage) const
```

AST · строки 229–262

```
231 Если (InNewProfileName.IsNone())
233   Если (OutErrorMessage)
235     Записывает в *OutErrorMessage значение LOCTEXT("RenameError_ProfileNone", "Invalid profile name.")
237   Возвращает false
240 Если (Profiles.Contains(InNewProfileName))
242   Если (OutErrorMessage)
244     Записывает в *OutErrorMessage значение LOCTEXT("RenameError_ProfileExists", "Profile name already exists.")
246   Возвращает false
249 Объявляет — const bool bRenamingCurrentProfile = (CurrentProfile == InProfileName);
250 Объявляет — const bool bIsBroadcasting = IsBroadcastingAnyChannel();
252 Если (bIsBroadcasting && bRenamingCurrentProfile)
254   Если (OutErrorMessage)
256     Записывает в *OutErrorMessage значение LOCTEXT("RenameError_ProfileInUse", "Profile is currently Broadcasting Channels.")
258   Возвращает false
261 Возвращает true
```

<a id="sym-834906"></a>

## UAvaBroadcast::RenameProfile

Plugins/VirtualProduction/Avalanche/Source/AvalancheMedia/Private/Broadcast/AvaBroadcast.cpp, строка 264 · function

```
bool UAvaBroadcast::RenameProfile(FName InProfileName,FName InNewProfileName)
```

AST · строки 264–290

```
266 Если (CanRenameProfile(InProfileName, InNewProfileName))
268   Объявляет — FAvaBroadcastProfile Profile = MoveTemp(Profiles[InProfileName]);
269   Вызывает Profiles.Remove(InProfileName)
270   Вызывает Profile.SetProfileName(InNewProfileName)
271   Вызывает Profiles.Add(InNewProfileName, MoveTemp(Profile))
273   Если (CurrentProfile == InProfileName)
275     Записывает в CurrentProfile значение InNewProfileName
279   Перебор — for (TPair<FName, FName>& PinnedChannel : PinnedChannels)
281     Если (PinnedChannel.Value == InProfileName)
283       Записывает в PinnedChannel.Value значение InNewProfileName
287   Возвращает true
289 Возвращает false
```

<a id="sym-834907"></a>

## UAvaBroadcast::SetCurrentProfile

Plugins/VirtualProduction/Avalanche/Source/AvalancheMedia/Private/Broadcast/AvaBroadcast.cpp, строка 292 · function

```
bool UAvaBroadcast::SetCurrentProfile(FName InProfileName)
```

AST · строки 292–314

```
294 Объявляет — const bool bIsBroadcasting = IsBroadcastingAnyChannel();
297 Если (!bIsBroadcasting && CurrentProfile != InProfileName && Profiles.Contains(InProfileName))
299   Если (GetCurrentProfile().IsValidProfile())
302     Вызывает GetCurrentProfile().UpdateChannels(false)
305   Записывает в CurrentProfile значение InProfileName
308   Вызывает GetCurrentProfile().UpdateChannels(true)
310   Вызывает QueueNotifyChange(EAvaBroadcastChange::CurrentProfile)
311   Возвращает true
313 Возвращает false
```

<a id="sym-834908"></a>

## UAvaBroadcast::GetProfile

Plugins/VirtualProduction/Avalanche/Source/AvalancheMedia/Private/Broadcast/AvaBroadcast.cpp, строка 316 · function

```
FAvaBroadcastProfile & UAvaBroadcast::GetProfile(FName InProfileName)
```

Границы Ctags · строки 316–323

```
318 Если (Profiles.Contains(InProfileName))
320   Возвращает Profiles[InProfileName]
322 Возвращает FAvaBroadcastProfile::GetNullProfile()
```

<a id="sym-834909"></a>

## UAvaBroadcast::GetProfile

Plugins/VirtualProduction/Avalanche/Source/AvalancheMedia/Private/Broadcast/AvaBroadcast.cpp, строка 325 · function

```
const FAvaBroadcastProfile & UAvaBroadcast::GetProfile(FName InProfileName) const
```

Границы Ctags · строки 325–332

```
327 Если (Profiles.Contains(InProfileName))
329   Возвращает Profiles[InProfileName]
331 Возвращает FAvaBroadcastProfile::GetNullProfile()
```

<a id="sym-834910"></a>

## UAvaBroadcast::LoadBroadcast

Plugins/VirtualProduction/Avalanche/Source/AvalancheMedia/Private/Broadcast/AvaBroadcast.cpp, строка 334 · function

```
void UAvaBroadcast::LoadBroadcast()
```

AST · строки 334–373

```
336 Объявляет — using namespace UE::AvaBroadcast::Private;
338 Записывает в LoadedConfigFilepath значение GetJsonSaveFilepath()
339 Объявляет — bool bConfigLoaded = FAvaBroadcastSerialization::LoadBroadcastFromJson(LoadedConfigFilepath, this);
341 Ветка препроцессора — #if WITH_EDITOR
342   Если (!bConfigLoaded)
345     Записывает в LoadedConfigFilepath значение GetXmlSaveFilepath()
346     Записывает в bConfigLoaded значение FAvaBroadcastSerialization::LoadBroadcastFromXml(LoadedConfigFilepath, this)
350 Если (!bConfigLoaded)
352   Вызывает LoadedConfigFilepath.Reset()
356 Вызывает UpdateProfileNames()
358 Если (Profiles.Num() > 0)
360   Перебор — for (TPair<FName, FAvaBroadcastProfile>& Profile : Profiles)
362     Объявляет — const bool bIsProfileActive = (Profile.Key == CurrentProfile);
363     Вызывает Profile.Value.PostLoadProfile(bIsProfileActive, this)
366 Иначе
368   Вызывает CreateProfile(NAME_None, true)
369   Вызывает SaveBroadcast()
372 Вызывает EnsureValidCurrentProfile()
```

<a id="sym-834911"></a>

## UAvaBroadcast::SaveBroadcast

Plugins/VirtualProduction/Avalanche/Source/AvalancheMedia/Private/Broadcast/AvaBroadcast.cpp, строка 375 · function

```
void UAvaBroadcast::SaveBroadcast()
```

AST · строки 375–398

```
377 Объявляет — using namespace UE::AvaBroadcast::Private;
379 Объявляет — bool bIsBroadcastSaved = FAvaBroadcastSerialization::SaveBroadcastToJson(this, GetJsonSaveFilepath());
381 Ветка препроцессора — #if WITH_EDITOR
384   Если (!bIsBroadcastSaved)
386     Записывает в bIsBroadcastSaved значение FAvaBroadcastSerialization::SaveBroadcastToXml(this, GetXmlSaveFilepath())
390 Если (bIsBroadcastSaved)
392   Вызывает GetPackage()->SetDirtyFlag(false)
394 Иначе
396   Вызывает UE_LOGF(LogAvaBroadcast, Error, "Failed to save broadcast configuration.")
```

<a id="sym-834912"></a>

## UAvaBroadcast::GetBroadcastSaveFilepath

Plugins/VirtualProduction/Avalanche/Source/AvalancheMedia/Private/Broadcast/AvaBroadcast.cpp, строка 400 · function

```
FString UAvaBroadcast::GetBroadcastSaveFilepath() const
```

AST · строки 400–408

```
402 Если (!LoadedConfigFilepath.IsEmpty())
404   Возвращает LoadedConfigFilepath
407 Возвращает UE::AvaBroadcast::Private::GetJsonSaveFilepath()
```

<a id="sym-834913"></a>

## UAvaBroadcast::QueueNotifyChange

Plugins/VirtualProduction/Avalanche/Source/AvalancheMedia/Private/Broadcast/AvaBroadcast.cpp, строка 410 · function

```
void UAvaBroadcast::QueueNotifyChange(EAvaBroadcastChange InChange)
```

AST · строки 410–430

```
412 Если (InChange != EAvaBroadcastChange::None)
414   Объявляет — const bool bCreateAsyncTask = (QueuedBroadcastChanges == EAvaBroadcastChange::None);
415   Вызывает EnumAddFlags(QueuedBroadcastChanges, InChange)
417   Если (bCreateAsyncTask)
419     Объявляет — TWeakObjectPtr<UAvaBroadcast> ThisWeak(this);
420     Вызывает AsyncTask(ENamedThreads::GameThread, [ThisWeak]() { if (ThisWeak.IsValid()) { ThisWeak->OnBroadcastChanged.Broadcast(ThisWeak->QueuedBroadcastChanges); ThisWeak->QueuedBroadcastChanges = EAvaBroadcastChange::None; } })
```

<a id="sym-834914"></a>

## UAvaBroadcast::QueueNotifyChange::__anon41b7ee3f0102

Plugins/VirtualProduction/Avalanche/Source/AvalancheMedia/Private/Broadcast/AvaBroadcast.cpp, строка 421 · function

```
UAvaBroadcast::QueueNotifyChange::__anon41b7ee3f0102()
```

Лямбда AST · строки 421–427

```
420 Захват лямбды — [ThisWeak]
422 Если (ThisWeak.IsValid())
424   Вызывает ThisWeak->OnBroadcastChanged.Broadcast(ThisWeak->QueuedBroadcastChanges)
425   Записывает в ThisWeak->QueuedBroadcastChanges значение EAvaBroadcastChange::None
```

<a id="sym-834915"></a>

## UAvaBroadcast::AddChangeListener

Plugins/VirtualProduction/Avalanche/Source/AvalancheMedia/Private/Broadcast/AvaBroadcast.cpp, строка 432 · function

```
FDelegateHandle UAvaBroadcast::AddChangeListener(FOnAvaBroadcastChanged::FDelegate && InDelegate)
```

AST · строки 432–435

```
434 Возвращает OnBroadcastChanged.Add(MoveTemp(InDelegate))
```

<a id="sym-834916"></a>

## UAvaBroadcast::RemoveChangeListener

Plugins/VirtualProduction/Avalanche/Source/AvalancheMedia/Private/Broadcast/AvaBroadcast.cpp, строка 437 · function

```
void UAvaBroadcast::RemoveChangeListener(FDelegateHandle InDelegateHandle)
```

Передаёт управление OnBroadcastChanged.Remove с аргументами InDelegateHandle. Сам вызов записан как отдельная инструкция.

AST · строки 437–440

```
439 Вызывает OnBroadcastChanged.Remove(InDelegateHandle)
```

<a id="sym-834917"></a>

## UAvaBroadcast::RemoveChangeListener

Plugins/VirtualProduction/Avalanche/Source/AvalancheMedia/Private/Broadcast/AvaBroadcast.cpp, строка 442 · function

```
void UAvaBroadcast::RemoveChangeListener(FDelegateUserObjectConst InUserObject)
```

Передаёт управление OnBroadcastChanged.RemoveAll с аргументами InUserObject. Сам вызов записан как отдельная инструкция.

AST · строки 442–445

```
444 Вызывает OnBroadcastChanged.RemoveAll(InUserObject)
```

<a id="sym-834918"></a>

## UAvaBroadcast::GetChannelNameCount

Plugins/VirtualProduction/Avalanche/Source/AvalancheMedia/Private/Broadcast/AvaBroadcast.cpp, строка 447 · function

```
int32 UAvaBroadcast::GetChannelNameCount() const
```

Возвращает результат ChannelNames.Num без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 447–450

```
449 Возвращает ChannelNames.Num()
```

<a id="sym-834919"></a>

## UAvaBroadcast::GetChannelIndex

Plugins/VirtualProduction/Avalanche/Source/AvalancheMedia/Private/Broadcast/AvaBroadcast.cpp, строка 452 · function

```
int32 UAvaBroadcast::GetChannelIndex(FName InChannelName) const
```

Возвращает результат ChannelNames.Find с аргументами InChannelName. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 452–455

```
454 Возвращает ChannelNames.Find(InChannelName)
```

<a id="sym-834920"></a>

## UAvaBroadcast::GetChannelName

Plugins/VirtualProduction/Avalanche/Source/AvalancheMedia/Private/Broadcast/AvaBroadcast.cpp, строка 457 · function

```
FName UAvaBroadcast::GetChannelName(int32 ChannelIndex) const
```

AST · строки 457–464

```
459 Если (ChannelNames.IsValidIndex(ChannelIndex))
461   Возвращает ChannelNames[ChannelIndex]
463 Возвращает NAME_None
```

<a id="sym-834921"></a>

## UAvaBroadcast::GetOrAddChannelName

Plugins/VirtualProduction/Avalanche/Source/AvalancheMedia/Private/Broadcast/AvaBroadcast.cpp, строка 466 · function

```
FName UAvaBroadcast::GetOrAddChannelName(int32 ChannelIndex)
```

AST · строки 466–505

```
468 Если (ChannelIndex < 0)
470   Возвращает NAME_None
473 Если (ChannelIndex < ChannelNames.Num())
475   Возвращает ChannelNames[ChannelIndex]
481 Объявляет — TSet ChannelNamesSet(ChannelNames);
484 Объявляет — const int32 OldItemCount = ChannelNames.Num();
485 Вызывает ChannelNames.AddDefaulted(ChannelIndex - OldItemCount + 1)
486 Вызывает ChannelNamesSet.Reserve(ChannelNames.Num())
488 Объявляет — FName UniqueName = TEXT("Channel");
489 Объявляет — uint32 UniqueIndex = 1;
491 Цикл — for (int32 Index = OldItemCount; Index <= ChannelIndex; ++Index)
493   Тело цикла — do
495     Вызывает UniqueName.SetNumber(UniqueIndex++)
493   Условие продолжения — (ChannelNamesSet.Contains(UniqueName))
499   Вызывает ChannelNamesSet.Add(UniqueName)
500   Записывает в ChannelNames[Index] значение UniqueName
504 Возвращает ChannelNames[ChannelIndex]
```

<a id="sym-834922"></a>

## UAvaBroadcast::AddChannelName

Plugins/VirtualProduction/Avalanche/Source/AvalancheMedia/Private/Broadcast/AvaBroadcast.cpp, строка 507 · function

```
int32 UAvaBroadcast::AddChannelName(FName InChannelName)
```

Возвращает результат ChannelNames.AddUnique с аргументами InChannelName. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 507–510

```
509 Возвращает ChannelNames.AddUnique(InChannelName)
```

<a id="sym-834923"></a>

## UAvaBroadcast::BuildChannelIndices

Plugins/VirtualProduction/Avalanche/Source/AvalancheMedia/Private/Broadcast/AvaBroadcast.cpp, строка 512 · function

```
TArray<int32> UAvaBroadcast::BuildChannelIndices() const
```

AST · строки 512–524

```
514 Объявляет — TArray<int32> ChannelIndices;
515 Вызывает ChannelIndices.Reserve(ChannelNames.Num())
516 Перебор — for (const TPair<FName, FAvaBroadcastProfile>& Pair : Profiles)
518   Перебор — for (const FAvaBroadcastOutputChannel& Channel : Pair.Value.Channels)
520     Вызывает ChannelIndices.AddUnique(Channel.GetChannelIndex())
523 Возвращает ChannelIndices
```

<a id="sym-834924"></a>

## UAvaBroadcast::UpdateChannelNames

Plugins/VirtualProduction/Avalanche/Source/AvalancheMedia/Private/Broadcast/AvaBroadcast.cpp, строка 526 · function

```
void UAvaBroadcast::UpdateChannelNames()
```

AST · строки 526–586

```
541 Объявляет — TArray<int32> ChannelIndices = BuildChannelIndices();
542 Вызывает ChannelIndices.Sort()
545 Объявляет — TArray<FName> NewChannelNames;
546 Вызывает NewChannelNames.Reserve(ChannelIndices.Num())
547 Перебор — for (const int32 Index : ChannelIndices)
549   Вызывает NewChannelNames.Add(GetOrAddChannelName(Index))
552 Если (NewChannelNames == ChannelNames)
554   Завершает вызов без значения
558 Перебор — for (TPair<FName, FAvaBroadcastProfile>& Pair : Profiles)
560   Перебор — for (FAvaBroadcastOutputChannel& Channel : Pair.Value.Channels)
562     Вызывает Channel.SetChannelIndex(NewChannelNames.Find(Channel.GetChannelName()))
566 Объявляет — TArray<FName> RemovedNames;
567 Перебор — for (const FName& PreviousChannelName : ChannelNames)
569   Если (!NewChannelNames.Contains(PreviousChannelName))
571     Вызывает RemovedNames.Add(PreviousChannelName)
577 Записывает в ChannelNames значение NewChannelNames
581 Перебор — for (const FName& RemovedChannelName : RemovedNames)
583   Вызывает ChannelTypes.Remove(RemovedChannelName)
584   Вызывает PinnedChannels.Remove(RemovedChannelName)
```

<a id="sym-834925"></a>

## UAvaBroadcast::CanRenameChannel

Plugins/VirtualProduction/Avalanche/Source/AvalancheMedia/Private/Broadcast/AvaBroadcast.cpp, строка 588 · function

```
bool UAvaBroadcast::CanRenameChannel(FName InChannelName,FName InNewChannelName) const
```

AST · строки 588–592

```
590 Объявляет — FText ErrorMessage;
591 Возвращает CanRenameChannel(InChannelName, InNewChannelName, ErrorMessage)
```

<a id="sym-834926"></a>

## UAvaBroadcast::CanRenameChannel

Plugins/VirtualProduction/Avalanche/Source/AvalancheMedia/Private/Broadcast/AvaBroadcast.cpp, строка 594 · function

```
bool UAvaBroadcast::CanRenameChannel(FName InChannelName,FName InNewChannelName,FText & OutErrorMessage) const
```

AST · строки 594–632

```
596 Если (InNewChannelName.IsNone())
598   Записывает в OutErrorMessage значение LOCTEXT("RenameChannelError_None", "New name is not valid")
599   Возвращает false
602 Если (InChannelName == InNewChannelName)
604   Записывает в OutErrorMessage значение LOCTEXT("RenameChannelError_Unchanged", "The channel name is unchanged")
605   Возвращает false
608 Если (!ChannelNames.Contains(InChannelName))
610   Записывает в OutErrorMessage значение FText::Format(LOCTEXT("RenameChannelError_NoChannel", "The channel to rename '{0}' was not found."), FText::FromName(InChannelName))
611   Возвращает false
614 Если (ChannelNames.Contains(InNewChannelName))
616   Записывает в OutErrorMessage значение FText::Format(LOCTEXT("RenameChannelError_ExistingChannel", "A channel named '{0}' already exists."), FText::FromName(InNewChannelName))
617   Возвращает false
622 Если (InNewChannelName == UAvaRundown::GetDefaultPreviewChannelName())
624   Если (GetChannelType(InChannelName) != EAvaBroadcastChannelType::Preview)
626     Записывает в OutErrorMessage значение FText::Format(LOCTEXT("RenameChannelError_DefaultPreview", "'{0}' is a reserved name for default preview channels, but the channel type is not preview"), FText::FromName(InNewChannelName))
627     Возвращает false
631 Возвращает true
```

<a id="sym-834927"></a>

## UAvaBroadcast::RenameChannel

Plugins/VirtualProduction/Avalanche/Source/AvalancheMedia/Private/Broadcast/AvaBroadcast.cpp, строка 634 · function

```
bool UAvaBroadcast::RenameChannel(FName InChannelName,FName InNewChannelName)
```

AST · строки 634–638

```
636 Объявляет — FText ErrorMessage;
637 Возвращает RenameChannel(InChannelName, InNewChannelName, ErrorMessage)
```

<a id="sym-834928"></a>

## UAvaBroadcast::RenameChannel

Plugins/VirtualProduction/Avalanche/Source/AvalancheMedia/Private/Broadcast/AvaBroadcast.cpp, строка 640 · function

```
bool UAvaBroadcast::RenameChannel(FName InChannelName,FName InNewChannelName,FText & OutErrorMessage)
```

AST · строки 640–667

```
642 Если (CanRenameChannel(InChannelName, InNewChannelName, OutErrorMessage))
644   Объявляет — const int32 Index = GetChannelIndex(InChannelName);
645   Вызывает check(ChannelNames.IsValidIndex(Index))
647   Записывает в ChannelNames[Index] значение InNewChannelName
649   Если (const EAvaBroadcastChannelType* ExistingChannelType = ChannelTypes.Find(InChannelName))
651     Объявляет — const EAvaBroadcastChannelType ExistingChannelTypeCopy = *ExistingChannelType;
652     Вызывает ChannelTypes.Remove(InChannelName)
653     Вызывает ChannelTypes.Add(InNewChannelName, ExistingChannelTypeCopy)
656   Если (const FName* ExistingPinnedProfileName = PinnedChannels.Find(InChannelName))
658     Объявляет — const FName ExistingPinnedProfileNameCopy = *ExistingPinnedProfileName;
659     Вызывает PinnedChannels.Remove(InChannelName)
660     Вызывает PinnedChannels.Add(InNewChannelName, ExistingPinnedProfileNameCopy)
663   Вызывает QueueNotifyChange(EAvaBroadcastChange::ChannelRename)
664   Возвращает true
666 Возвращает false
```

<a id="sym-834929"></a>

## UAvaBroadcast::SetChannelType

Plugins/VirtualProduction/Avalanche/Source/AvalancheMedia/Private/Broadcast/AvaBroadcast.cpp, строка 669 · function

```
void UAvaBroadcast::SetChannelType(FName InChannelName,EAvaBroadcastChannelType InChannelType)
```

Передаёт управление ChannelTypes.Add с аргументами InChannelName, InChannelType. Сам вызов записан как отдельная инструкция.

AST · строки 669–672

```
671 Вызывает ChannelTypes.Add(InChannelName, InChannelType)
```

<a id="sym-834930"></a>

## UAvaBroadcast::GetChannelType

Plugins/VirtualProduction/Avalanche/Source/AvalancheMedia/Private/Broadcast/AvaBroadcast.cpp, строка 674 · function

```
EAvaBroadcastChannelType UAvaBroadcast::GetChannelType(FName InChannelName) const
```

AST · строки 674–679

```
676 Объявляет — const EAvaBroadcastChannelType* ChannelType = ChannelTypes.Find(InChannelName);
678 Возвращает ChannelType ? *ChannelType : EAvaBroadcastChannelType::Program
```

<a id="sym-834931"></a>

## UAvaBroadcast::PinChannel

Plugins/VirtualProduction/Avalanche/Source/AvalancheMedia/Private/Broadcast/AvaBroadcast.cpp, строка 681 · function

```
void UAvaBroadcast::PinChannel(FName InChannelName,FName InProfileName)
```

Передаёт управление PinnedChannels.Add с аргументами InChannelName, InProfileName. Сам вызов записан как отдельная инструкция.

AST · строки 681–684

```
683 Вызывает PinnedChannels.Add(InChannelName, InProfileName)
```

<a id="sym-834932"></a>

## UAvaBroadcast::UnpinChannel

Plugins/VirtualProduction/Avalanche/Source/AvalancheMedia/Private/Broadcast/AvaBroadcast.cpp, строка 686 · function

```
void UAvaBroadcast::UnpinChannel(FName InChannelName)
```

Передаёт управление PinnedChannels.Remove с аргументами InChannelName. Сам вызов записан как отдельная инструкция.

AST · строки 686–689

```
688 Вызывает PinnedChannels.Remove(InChannelName)
```

<a id="sym-834933"></a>

## UAvaBroadcast::GetPinnedChannelProfileName

Plugins/VirtualProduction/Avalanche/Source/AvalancheMedia/Private/Broadcast/AvaBroadcast.cpp, строка 691 · function

```
FName UAvaBroadcast::GetPinnedChannelProfileName(FName InChannelName) const
```

AST · строки 691–695

```
693 Объявляет — const FName* ProfileName = PinnedChannels.Find(InChannelName);
694 Возвращает ProfileName ? *ProfileName : NAME_None
```

<a id="sym-834934"></a>

## UAvaBroadcast::RebuildProfiles

Plugins/VirtualProduction/Avalanche/Source/AvalancheMedia/Private/Broadcast/AvaBroadcast.cpp, строка 697 · function

```
void UAvaBroadcast::RebuildProfiles()
```

AST · строки 697–704

```
699 Перебор — for (TPair<FName, FAvaBroadcastProfile>& Profile : Profiles)
701   Объявляет — const bool bIsProfileActive = Profile.Key == CurrentProfile;
702   Вызывает Profile.Value.UpdateChannels(bIsProfileActive)
```

<a id="sym-834935"></a>

## UAvaBroadcast::PostEditUndo

Plugins/VirtualProduction/Avalanche/Source/AvalancheMedia/Private/Broadcast/AvaBroadcast.cpp, строка 707 · function

```
void UAvaBroadcast::PostEditUndo()
```

AST · строки 707–716

```
709 Вызывает UObject::PostEditUndo()
710 Перебор — for (TPair<FName, FAvaBroadcastProfile>& Profile : Profiles)
712   Объявляет — const bool bIsProfileActive = Profile.Key == CurrentProfile;
713   Вызывает Profile.Value.UpdateChannels(bIsProfileActive)
715 Вызывает QueueNotifyChange(EAvaBroadcastChange::All)
```

<a id="sym-834936"></a>

## UAvaBroadcast::CreateProfileInternal

Plugins/VirtualProduction/Avalanche/Source/AvalancheMedia/Private/Broadcast/AvaBroadcast.cpp, строка 719 · function

```
FAvaBroadcastProfile & UAvaBroadcast::CreateProfileInternal(FName InProfileName)
```

Границы Ctags · строки 719–731

```
721 Объявляет — uint32 UniqueIndex = FMath::Max(1, InProfileName.GetNumber());
723 Цикл с условием — while (Profiles.Contains(InProfileName))
725   Вызывает InProfileName.SetNumber(++UniqueIndex)
726 Операция — ;
728 Объявляет — FAvaBroadcastProfile& Profile = Profiles.Add(InProfileName, {this, InProfileName});
729 Вызывает Profile.AddChannel()
730 Возвращает Profile
```

<a id="sym-834937"></a>

## UAvaBroadcast::EnsureValidCurrentProfile

Plugins/VirtualProduction/Avalanche/Source/AvalancheMedia/Private/Broadcast/AvaBroadcast.cpp, строка 733 · function

```
void UAvaBroadcast::EnsureValidCurrentProfile()
```

AST · строки 733–742

```
735 Если (CurrentProfile == NAME_None || !Profiles.Contains(CurrentProfile))
737   Если (!Profiles.IsEmpty())
739     Вызывает SetCurrentProfile(Profiles.begin()->Key)
```

<a id="sym-834938"></a>

## UAvaBroadcast::UpdateProfileNames

Plugins/VirtualProduction/Avalanche/Source/AvalancheMedia/Private/Broadcast/AvaBroadcast.cpp, строка 744 · function

```
void UAvaBroadcast::UpdateProfileNames()
```

AST · строки 744–750

```
746 Перебор — for (TPair<FName, FAvaBroadcastProfile>& Pair : Profiles)
748   Вызывает Pair.Value.SetProfileName(Pair.Key)
```

<a id="sym-834939"></a>

## UAvaBroadcastComponent::UAvaBroadcastComponent

Plugins/VirtualProduction/Avalanche/Source/AvalancheMedia/Private/Broadcast/AvaBroadcastComponent.cpp, строка 8 · function

```
UAvaBroadcastComponent::UAvaBroadcastComponent(const FObjectInitializer & ObjectInitializer)
```

AST · строки 8–12

```
9 Инициализирует — : Super(ObjectInitializer)
11 Записывает в bWantsInitializeComponent значение true
```

<a id="sym-834940"></a>

## UAvaBroadcastComponent::StartBroadcasting

Plugins/VirtualProduction/Avalanche/Source/AvalancheMedia/Private/Broadcast/AvaBroadcastComponent.cpp, строка 14 · function

```
bool UAvaBroadcastComponent::StartBroadcasting(FString & OutErrorMessage)
```

AST · строки 14–50

```
16 Вызывает UAvaBroadcast::Get().StartBroadcast()
19 Объявляет — const TArray<FAvaBroadcastOutputChannel*>& Channels = UAvaBroadcast::Get().GetCurrentProfile().GetChannels();
20 Перебор — for (const FAvaBroadcastOutputChannel* Channel : Channels)
22   Если (Channel->GetIssueSeverity() != EAvaBroadcastIssueSeverity::None)
24     Объявляет — FString OutputMessages;
25     Объявляет — const TArray<UMediaOutput*>& Outputs = Channel->GetMediaOutputs();
26     Перебор — for (const UMediaOutput* Output : Outputs)
28       Объявляет — const TArray<FString>& OutputIssueMessages = Channel->GetMediaOutputIssueMessages(Output);
29       Объявляет — const EAvaBroadcastIssueSeverity OutputSeverity = Channel->GetMediaOutputIssueSeverity(Channel->GetMediaOutputState(Output), Output);
30       Объявляет — const FString OutputIssue = StaticEnum<EAvaBroadcastIssueSeverity>()->GetDisplayValueAsText(OutputSeverity).ToString();
31       Перебор — for (const FString& OutputIssueMessage : OutputIssueMessages)
33         Обновляет OutputMessages операцией += с FString::Format(TEXT(" - Output {0}: {1}\n"),{OutputIssue,OutputIssueMessage})
37     Если (!OutputMessages.IsEmpty())
39       Обновляет OutErrorMessage операцией += с FString::Format(TEXT("{0} on Channel {1}: \n"), { StaticEnum<EAvaBroadcastIssueSeverity>()->GetDisplayValueAsText(Channel->GetIssueSeverity()).ToString(), Channel->GetChannelName().ToString()})
44     Обновляет OutErrorMessage операцией += с OutputMessages
49 Возвращает UAvaBroadcast::Get().IsBroadcastingAnyChannel()
```

<a id="sym-834941"></a>

## UAvaBroadcastComponent::StopBroadcasting

Plugins/VirtualProduction/Avalanche/Source/AvalancheMedia/Private/Broadcast/AvaBroadcastComponent.cpp, строка 52 · function

```
bool UAvaBroadcastComponent::StopBroadcasting()
```

AST · строки 52–56

```
54 Вызывает UAvaBroadcast::Get().StopBroadcast()
55 Возвращает true
```

<a id="sym-834942"></a>

## UAvaBroadcastComponent::InitializeComponent

Plugins/VirtualProduction/Avalanche/Source/AvalancheMedia/Private/Broadcast/AvaBroadcastComponent.cpp, строка 58 · function

```
void UAvaBroadcastComponent::InitializeComponent()
```

AST · строки 58–62

```
60 Вызывает Super::InitializeComponent()
61 Вызывает FWorldDelegates::OnWorldBeginTearDown.AddUObject(this, &UAvaBroadcastComponent::OnWorldBeginTearDown)
```

<a id="sym-834943"></a>

## UAvaBroadcastComponent::UninitializeComponent

Plugins/VirtualProduction/Avalanche/Source/AvalancheMedia/Private/Broadcast/AvaBroadcastComponent.cpp, строка 64 · function

```
void UAvaBroadcastComponent::UninitializeComponent()
```

AST · строки 64–68

```
66 Вызывает FWorldDelegates::OnWorldBeginTearDown.RemoveAll(this)
67 Вызывает Super::UninitializeComponent()
```

<a id="sym-834944"></a>

## UAvaBroadcastComponent::OnWorldBeginTearDown

Plugins/VirtualProduction/Avalanche/Source/AvalancheMedia/Private/Broadcast/AvaBroadcastComponent.cpp, строка 70 · function

```
void UAvaBroadcastComponent::OnWorldBeginTearDown(UWorld * InWorld)
```

AST · строки 70–76

```
72 Если (InWorld == GetWorld() && bStopBroadcastOnTearDown)
74   Вызывает UAvaBroadcast::Get().StopBroadcast()
```

<a id="sym-834945"></a>

## UAvaBroadcastComponent::UAvaBroadcastComponent

Plugins/VirtualProduction/Avalanche/Source/AvalancheMedia/Private/Broadcast/AvaBroadcastComponent.h, строка 19 · prototype

```
UAvaBroadcastComponent::UAvaBroadcastComponent(const FObjectInitializer & ObjectInitializer)
```

[Разбор связанной реализации](symbols-0835.md#sym-834939)

<a id="sym-834946"></a>

## UAvaBroadcastComponent::StartBroadcasting

Plugins/VirtualProduction/Avalanche/Source/AvalancheMedia/Private/Broadcast/AvaBroadcastComponent.h, строка 33 · prototype

```
bool UAvaBroadcastComponent::StartBroadcasting(FString & OutErrorMessage)
```

[Разбор связанной реализации](symbols-0835.md#sym-834940)

Комментарий исходника

```
Start broadcasting all channels.
Returns true on partial success, i.e. will be true even if some channels didn't start.
Outputs error messages related to outputs that caused problems.
```

<a id="sym-834947"></a>

## UAvaBroadcastComponent::StopBroadcasting

Plugins/VirtualProduction/Avalanche/Source/AvalancheMedia/Private/Broadcast/AvaBroadcastComponent.h, строка 39 · prototype

```
bool UAvaBroadcastComponent::StopBroadcasting()
```

[Разбор связанной реализации](symbols-0835.md#sym-834941)

Комментарий исходника

```
Stop broadcasting all channels.
```

<a id="sym-834948"></a>

## UAvaBroadcastComponent::InitializeComponent

Plugins/VirtualProduction/Avalanche/Source/AvalancheMedia/Private/Broadcast/AvaBroadcastComponent.h, строка 41 · prototype

```
void UAvaBroadcastComponent::InitializeComponent()
```

[Разбор связанной реализации](symbols-0835.md#sym-834942)

<a id="sym-834949"></a>

## UAvaBroadcastComponent::UninitializeComponent

Plugins/VirtualProduction/Avalanche/Source/AvalancheMedia/Private/Broadcast/AvaBroadcastComponent.h, строка 42 · prototype

```
void UAvaBroadcastComponent::UninitializeComponent()
```

[Разбор связанной реализации](symbols-0835.md#sym-834943)

<a id="sym-834950"></a>

## UAvaBroadcastComponent::OnWorldBeginTearDown

Plugins/VirtualProduction/Avalanche/Source/AvalancheMedia/Private/Broadcast/AvaBroadcastComponent.h, строка 45 · prototype

```
void UAvaBroadcastComponent::OnWorldBeginTearDown(UWorld * InWorld)
```

[Разбор связанной реализации](symbols-0835.md#sym-834944)

<a id="sym-834951"></a>

## UAvaBroadcastLibrary::GetChannelViewportSize

Plugins/VirtualProduction/Avalanche/Source/AvalancheMedia/Private/Broadcast/AvaBroadcastLibrary.cpp, строка 14 · function

```
FVector2D UAvaBroadcastLibrary::GetChannelViewportSize(const UObject * InWorldContextObject)
```

AST · строки 14–51

```
17 Если (InWorldContextObject && GEngine)
19   Если (const UWorld* World = GEngine->GetWorldFromContextObject(InWorldContextObject, EGetWorldErrorMode::LogAndReturnNull))
21     Если (const UGameInstance* GameInstance = World->GetGameInstance())
23       Если (const UGameViewportClient* ViewportClient = GameInstance->GetGameViewportClient())
25         Объявляет — FVector2d ViewportSize;
26         Вызывает ViewportClient->GetViewportSize(ViewportSize)
27         Возвращает ViewportSize
34 Если (const UAvaPlayable* Playable = UAvaPlayableLibrary::GetPlayable(InWorldContextObject))
36   Если (const UAvaPlayableGroup* PlayableGroup = Playable->GetPlayableGroup())
38     Объявляет — const FAvaBroadcastOutputChannel& Channel = UAvaBroadcast::Get().GetCurrentProfile().GetChannel(PlayableGroup->GetChannelName());
39     Если (Channel.IsValidChannel())
41       Если (const UTextureRenderTarget2D* RenderTarget = Channel.GetCurrentRenderTarget(/*bInFallbackToPlaceholder*/true))
43         Возвращает FVector2D(RenderTarget->SizeX, RenderTarget->SizeY)
45       Возвращает Channel.DetermineRenderTargetSize()
50 Возвращает FAvaBroadcastOutputChannel::GetDefaultMediaOutputSize(EAvaBroadcastChannelType::Program)
```

<a id="sym-834952"></a>

## UAvaBroadcastLibrary::GetChannelName

Plugins/VirtualProduction/Avalanche/Source/AvalancheMedia/Private/Broadcast/AvaBroadcastLibrary.cpp, строка 53 · function

```
FName UAvaBroadcastLibrary::GetChannelName(const UObject * InWorldContextObject)
```

AST · строки 53–63

```
55 Если (const UAvaPlayable* Playable = UAvaPlayableLibrary::GetPlayable(InWorldContextObject))
57   Если (const UAvaPlayableGroup* PlayableGroup = Playable->GetPlayableGroup())
59     Возвращает PlayableGroup->GetChannelName()
62 Возвращает NAME_None
```

<a id="sym-834953"></a>

## UAvaBroadcastLibrary::GetChannelStatus

Plugins/VirtualProduction/Avalanche/Source/AvalancheMedia/Private/Broadcast/AvaBroadcastLibrary.cpp, строка 65 · function

```
EAvaBroadcastChannelState UAvaBroadcastLibrary::GetChannelStatus(const FName InChannelName)
```

AST · строки 65–73

```
67 Объявляет — const FAvaBroadcastOutputChannel& Channel = UAvaBroadcast::Get().GetCurrentProfile().GetChannel(InChannelName);
68 Если (Channel.IsValidChannel())
70   Возвращает Channel.GetState()
72 Возвращает EAvaBroadcastChannelState::Offline
72 Операция — ;
```

<a id="sym-834954"></a>

## UAvaBroadcastLibrary::GetChannelType

Plugins/VirtualProduction/Avalanche/Source/AvalancheMedia/Private/Broadcast/AvaBroadcastLibrary.cpp, строка 75 · function

```
EAvaBroadcastChannelType UAvaBroadcastLibrary::GetChannelType(const FName InChannelName)
```

AST · строки 75–83

```
77 Объявляет — const FAvaBroadcastOutputChannel& Channel = UAvaBroadcast::Get().GetCurrentProfile().GetChannel(InChannelName);
78 Если (Channel.IsValidChannel())
80   Возвращает Channel.GetChannelType()
82 Возвращает EAvaBroadcastChannelType::Program
```

<a id="sym-834955"></a>

## FAvaBroadcastProfile::GetNullProfile

Plugins/VirtualProduction/Avalanche/Source/AvalancheMedia/Private/Broadcast/AvaBroadcastProfile.cpp, строка 9 · function

```
FAvaBroadcastProfile & FAvaBroadcastProfile::GetNullProfile()
```

Границы Ctags · строки 9–14

```
11 Объявляет — static FAvaBroadcastProfile NullProfile(nullptr, NAME_None);
13 Возвращает NullProfile
```

<a id="sym-834956"></a>

## FAvaBroadcastProfile::FAvaBroadcastProfile

Plugins/VirtualProduction/Avalanche/Source/AvalancheMedia/Private/Broadcast/AvaBroadcastProfile.cpp, строка 16 · function

```
FAvaBroadcastProfile::FAvaBroadcastProfile(UAvaBroadcast * InBroadcast,FName InProfileName)
```

AST · строки 16–20

```
17 Инициализирует — : ParentBroadcastWeak(InBroadcast) , ProfileName(InProfileName)
19 Пустое тело функции.
```

<a id="sym-834957"></a>

## FAvaBroadcastProfile::BeginDestroy

Plugins/VirtualProduction/Avalanche/Source/AvalancheMedia/Private/Broadcast/AvaBroadcastProfile.cpp, строка 22 · function

```
void FAvaBroadcastProfile::BeginDestroy()
```

AST · строки 22–30

```
24 Перебор — for (FAvaBroadcastOutputChannel& Channel : GetLocalChannels())
26   Вызывает Channel.ReleasePlaceholderResources()
27   Вызывает Channel.ReleaseOutputs()
28   Вызывает Channel.ReleasePlaceholderRenderTargets()
```

<a id="sym-834958"></a>

## FAvaBroadcastProfile::GetBroadcast

Plugins/VirtualProduction/Avalanche/Source/AvalancheMedia/Private/Broadcast/AvaBroadcastProfile.cpp, строка 32 · function

```
UAvaBroadcast & FAvaBroadcastProfile::GetBroadcast() const
```

Границы Ctags · строки 32–39

```
37 Объявляет — UAvaBroadcast* ParentBroadcast = ParentBroadcastWeak.Get();
38 Возвращает ensure(ParentBroadcast) ? *ParentBroadcast : UAvaBroadcast::Get()
```

<a id="sym-834959"></a>

## FAvaBroadcastProfile::SetProfileName

Plugins/VirtualProduction/Avalanche/Source/AvalancheMedia/Private/Broadcast/AvaBroadcastProfile.cpp, строка 41 · function

```
void FAvaBroadcastProfile::SetProfileName(FName InProfileName)
```

AST · строки 41–51

```
43 Если (ProfileName != InProfileName)
45   Записывает в ProfileName значение InProfileName
46   Перебор — for (FAvaBroadcastOutputChannel& Channel : Channels)
48     Вызывает Channel.SetProfileName(InProfileName)
```

<a id="sym-834960"></a>

## FAvaBroadcastProfile::CopyProfiles

Plugins/VirtualProduction/Avalanche/Source/AvalancheMedia/Private/Broadcast/AvaBroadcastProfile.cpp, строка 53 · function

```
void FAvaBroadcastProfile::CopyProfiles(const FAvaBroadcastProfile & InSourceProfile,FAvaBroadcastProfile & OutTargetProfile)
```

AST · строки 53–66

```
55 Вызывает OutTargetProfile.Channels.Empty(InSourceProfile.Channels.Num())
56 Перебор — for (const FAvaBroadcastOutputChannel& SourceChannel : InSourceProfile.Channels)
58   Объявляет — FAvaBroadcastOutputChannel& TargetChannel = OutTargetProfile.Channels.Add_GetRef(FAvaBroadcastOutputChannel(OutTargetProfile.GetName(), &OutTargetProfile.GetBroadcast()));
59   Вызывает TargetChannel.SetChannelIndex(SourceChannel.GetChannelIndex())
61   Вызывает FAvaBroadcastOutputChannel::DuplicateChannel(SourceChannel, TargetChannel)
65 Вызывает OutTargetProfile.UpdateChannels(false)
```

<a id="sym-834961"></a>

## FAvaBroadcastProfile::StartChannelBroadcast

Plugins/VirtualProduction/Avalanche/Source/AvalancheMedia/Private/Broadcast/AvaBroadcastProfile.cpp, строка 68 · function

```
bool FAvaBroadcastProfile::StartChannelBroadcast()
```

AST · строки 68–79

```
70 Объявляет — bool bBroadcastStarted = false;
71 Перебор — for (FAvaBroadcastOutputChannel* Channel : GetChannels())
73   Если (Channel->StartChannelBroadcast())
75     Записывает в bBroadcastStarted значение true
78 Возвращает bBroadcastStarted
```

<a id="sym-834962"></a>

## FAvaBroadcastProfile::StopChannelBroadcast

Plugins/VirtualProduction/Avalanche/Source/AvalancheMedia/Private/Broadcast/AvaBroadcastProfile.cpp, строка 81 · function

```
void FAvaBroadcastProfile::StopChannelBroadcast()
```

AST · строки 81–87

```
83 Перебор — for (FAvaBroadcastOutputChannel* Channel : GetChannels())
85   Вызывает Channel->StopChannelBroadcast()
```

<a id="sym-834963"></a>

## FAvaBroadcastProfile::IsBroadcastingAnyChannel

Plugins/VirtualProduction/Avalanche/Source/AvalancheMedia/Private/Broadcast/AvaBroadcastProfile.cpp, строка 89 · function

```
bool FAvaBroadcastProfile::IsBroadcastingAnyChannel() const
```

AST · строки 89–99

```
91 Перебор — for (const FAvaBroadcastOutputChannel* Channel : GetChannels())
93   Если (Channel->GetState() == EAvaBroadcastChannelState::Live)
95     Возвращает true
98 Возвращает false
```

<a id="sym-834964"></a>

## FAvaBroadcastProfile::IsBroadcastingAllChannels

Plugins/VirtualProduction/Avalanche/Source/AvalancheMedia/Private/Broadcast/AvaBroadcastProfile.cpp, строка 101 · function

```
bool FAvaBroadcastProfile::IsBroadcastingAllChannels() const
```

AST · строки 101–111

```
103 Перебор — for (const FAvaBroadcastOutputChannel* Channel : GetChannels())
105   Если (Channel->GetState() != EAvaBroadcastChannelState::Live)
107     Возвращает false
110 Возвращает !GetChannels().IsEmpty()
```

<a id="sym-834965"></a>

## FAvaBroadcastProfile::IsValidProfile

Plugins/VirtualProduction/Avalanche/Source/AvalancheMedia/Private/Broadcast/AvaBroadcastProfile.cpp, строка 113 · function

```
bool FAvaBroadcastProfile::IsValidProfile() const
```

AST · строки 113–116

```
115 Возвращает this != &FAvaBroadcastProfile::GetNullProfile() && !ProfileName.IsNone()
```

<a id="sym-834966"></a>

## UE::AvaBroadcastProfile::Private::ConditionalSetChannelIndex

Plugins/VirtualProduction/Avalanche/Source/AvalancheMedia/Private/Broadcast/AvaBroadcastProfile.cpp, строка 122 · function

```
void UE::AvaBroadcastProfile::Private::ConditionalSetChannelIndex(FAvaBroadcastOutputChannel & InChannel,int32 InIndex)
```

AST · строки 122–128

```
124 Если (InChannel.GetChannelIndex() == INDEX_NONE)
126   Вызывает InChannel.SetChannelIndex(InIndex)
```

<a id="sym-834967"></a>

## FAvaBroadcastProfile::PostLoadProfile

Plugins/VirtualProduction/Avalanche/Source/AvalancheMedia/Private/Broadcast/AvaBroadcastProfile.cpp, строка 131 · function

```
void FAvaBroadcastProfile::PostLoadProfile(bool bInIsProfileActive,UAvaBroadcast * InBroadcast)
```

AST · строки 131–142

```
133 Записывает в ParentBroadcastWeak значение InBroadcast
134 Объявляет — int32 Index = 0;
135 Перебор — for (FAvaBroadcastOutputChannel& Channel : Channels)
137   Вызывает UE::AvaBroadcastProfile::Private::ConditionalSetChannelIndex(Channel, Index++)
138   Вызывает Channel.PostLoadMediaOutputs(bInIsProfileActive, ProfileName, InBroadcast)
141 Вызывает ResolveChannels()
```

<a id="sym-834968"></a>

## FAvaBroadcastProfile::UpdateChannels

Plugins/VirtualProduction/Avalanche/Source/AvalancheMedia/Private/Broadcast/AvaBroadcastProfile.cpp, строка 144 · function

```
void FAvaBroadcastProfile::UpdateChannels(bool bInIsProfileActive)
```

AST · строки 144–159

```
146 Объявляет — int32 Index = 0;
147 Перебор — for (FAvaBroadcastOutputChannel& Channel : Channels)
149   Вызывает UE::AvaBroadcastProfile::Private::ConditionalSetChannelIndex(Channel, Index++)
152 Вызывает ResolveChannels()
155 Перебор — for (FAvaBroadcastOutputChannel* Channel : ResolvedChannels)
157   Вызывает Channel->UpdateChannelResources(bInIsProfileActive)
```

<a id="sym-834969"></a>

## FAvaBroadcastProfile::ResolveChannels

Plugins/VirtualProduction/Avalanche/Source/AvalancheMedia/Private/Broadcast/AvaBroadcastProfile.cpp, строка 161 · function

```
void FAvaBroadcastProfile::ResolveChannels()
```

AST · строки 161–175

```
163 Объявляет — const UAvaBroadcast& Broadcast = GetBroadcast();
164 Вызывает ResolvedChannels.Empty(Broadcast.GetChannelNameCount())
166 Цикл — for (int32 ChannelIndex = 0; ChannelIndex < Broadcast.GetChannelNameCount(); ++ChannelIndex)
168   Объявляет — const FName ChannelName = Broadcast.GetChannelName(ChannelIndex);
169   Объявляет — FAvaBroadcastOutputChannel& Channel = GetChannelMutable(ChannelName);
170   Если (Channel.IsValidChannel())
172     Вызывает ResolvedChannels.Add(&Channel)
```

<a id="sym-834970"></a>

## FAvaBroadcastProfile::AddChannel

Plugins/VirtualProduction/Avalanche/Source/AvalancheMedia/Private/Broadcast/AvaBroadcastProfile.cpp, строка 177 · function

```
FAvaBroadcastOutputChannel & FAvaBroadcastProfile::AddChannel(FName InChannelName)
```

Границы Ctags · строки 177–217

```
179 Объявляет — UAvaBroadcast& Broadcast = GetBroadcast();
181 Объявляет — int32 ChannelNameIndex;
182 Если (!InChannelName.IsNone())
186   Записывает в ChannelNameIndex значение Broadcast.AddChannelName(InChannelName)
188 Иначе
191   Объявляет — int32 LastChannelNameIndex = -1;
192   Перебор — for (const FAvaBroadcastOutputChannel& Channel : Channels)
194     Если (Channel.GetChannelIndex() > LastChannelNameIndex)
196       Записывает в LastChannelNameIndex значение Channel.GetChannelIndex()
200   Записывает в ChannelNameIndex значение LastChannelNameIndex + 1
203   Вызывает Broadcast.GetOrAddChannelName(ChannelNameIndex)
206 Объявляет — FAvaBroadcastOutputChannel& Channel = Channels.Add_GetRef(FAvaBroadcastOutputChannel(ProfileName, &GetBroadcast()));
207 Вызывает Channel.SetChannelIndex(ChannelNameIndex)
208 Вызывает Channel.UpdateChannelResources(Broadcast.GetCurrentProfileName() == GetName())
210 Вызывает Broadcast.UpdateChannelNames()
211 Вызывает ResolveChannels()
213 Вызывает Broadcast.QueueNotifyChange(EAvaBroadcastChange::ChannelGrid)
214 Вызывает Broadcast.GetOnChannelsListChanged().Broadcast(*this)
216 Возвращает Channel
```

<a id="sym-834971"></a>

## FAvaBroadcastProfile::RemoveChannel

Plugins/VirtualProduction/Avalanche/Source/AvalancheMedia/Private/Broadcast/AvaBroadcastProfile.cpp, строка 219 · function

```
bool FAvaBroadcastProfile::RemoveChannel(FName InChannelName)
```

AST · строки 219–259

```
221 Объявляет — UAvaBroadcast& Broadcast = GetBroadcast();
223 Объявляет — const int32 ChannelIndex = GetLocalChannelIndexInProfile(InChannelName);
225 Если (ChannelIndex == INDEX_NONE)
227   Вызывает UE_LOGF(LogAvaBroadcast, Error, "Can't remove channel \"%ls\" from profile \"%ls\", not found in profile.", *InChannelName.ToString(), *ProfileName.ToString())
230   Возвращает false
233 Если (!Channels.IsValidIndex(ChannelIndex))
235   Вызывает UE_LOGF(LogAvaBroadcast, Error, "Can't remove channel \"%ls\" (index %d) from profile \"%ls\": invalid index.", *InChannelName.ToString(), ChannelIndex, *ProfileName.ToString())
238   Возвращает false
241 Вызывает Channels.RemoveAt(ChannelIndex)
242 Вызывает Broadcast.UpdateChannelNames()
245 Если (Broadcast.GetPinnedChannelProfileName(InChannelName) == GetName())
247   Вызывает Broadcast.UnpinChannel(InChannelName)
248   Вызывает Broadcast.RebuildProfiles()
250 Иначе
253   Вызывает ResolveChannels()
256 Вызывает Broadcast.QueueNotifyChange(EAvaBroadcastChange::ChannelGrid)
257 Вызывает Broadcast.GetOnChannelsListChanged().Broadcast(*this)
258 Возвращает true
```

<a id="sym-834972"></a>

## FAvaBroadcastProfile::GetLocalChannelIndexInProfile

Plugins/VirtualProduction/Avalanche/Source/AvalancheMedia/Private/Broadcast/AvaBroadcastProfile.cpp, строка 261 · function

```
int32 FAvaBroadcastProfile::GetLocalChannelIndexInProfile(FName InChannelName) const
```

AST · строки 261–267

```
263 Возвращает Channels.IndexOfByPredicate([InChannelName](const FAvaBroadcastOutputChannel& InChannel) { return InChannel.GetChannelName() == InChannelName; })
```

<a id="sym-834973"></a>

## FAvaBroadcastProfile::GetLocalChannelIndexInProfile::__anon7fa20a900102

Plugins/VirtualProduction/Avalanche/Source/AvalancheMedia/Private/Broadcast/AvaBroadcastProfile.cpp, строка 264 · function

```
FAvaBroadcastProfile::GetLocalChannelIndexInProfile::__anon7fa20a900102(const FAvaBroadcastOutputChannel& InChannel)
```

Лямбда AST · строки 264–266

```
263 Захват лямбды — [InChannelName]
265 Возвращает InChannel.GetChannelName() == InChannelName
```

<a id="sym-834974"></a>

## FAvaBroadcastProfile::GetChannelIndexInProfile

Plugins/VirtualProduction/Avalanche/Source/AvalancheMedia/Private/Broadcast/AvaBroadcastProfile.cpp, строка 269 · function

```
int32 FAvaBroadcastProfile::GetChannelIndexInProfile(FName InChannelName) const
```

AST · строки 269–275

```
271 Возвращает ResolvedChannels.IndexOfByPredicate([InChannelName](const FAvaBroadcastOutputChannel* InChannel) { return InChannel->GetChannelName() == InChannelName; })
```

<a id="sym-834975"></a>

## FAvaBroadcastProfile::GetChannelIndexInProfile::__anon7fa20a900202

Plugins/VirtualProduction/Avalanche/Source/AvalancheMedia/Private/Broadcast/AvaBroadcastProfile.cpp, строка 272 · function

```
FAvaBroadcastProfile::GetChannelIndexInProfile::__anon7fa20a900202(const FAvaBroadcastOutputChannel* InChannel)
```

Лямбда AST · строки 272–274

```
271 Захват лямбды — [InChannelName]
273 Возвращает InChannel->GetChannelName() == InChannelName
```

<a id="sym-834976"></a>

## FAvaBroadcastProfile::GetLocalChannel

Plugins/VirtualProduction/Avalanche/Source/AvalancheMedia/Private/Broadcast/AvaBroadcastProfile.cpp, строка 277 · function

```
const FAvaBroadcastOutputChannel & FAvaBroadcastProfile::GetLocalChannel(FName InChannelName) const
```

Границы Ctags · строки 277–287

```
279 Объявляет — const int32 ChannelIndex = GetLocalChannelIndexInProfile(InChannelName);
281 Если (Channels.IsValidIndex(ChannelIndex))
283   Возвращает Channels[ChannelIndex]
286 Возвращает FAvaBroadcastOutputChannel::GetNullChannel()
```

<a id="sym-834977"></a>

## FAvaBroadcastProfile::GetLocalChannelMutable

Plugins/VirtualProduction/Avalanche/Source/AvalancheMedia/Private/Broadcast/AvaBroadcastProfile.cpp, строка 289 · function

```
FAvaBroadcastOutputChannel & FAvaBroadcastProfile::GetLocalChannelMutable(FName InChannelName)
```

Границы Ctags · строки 289–299

```
291 Объявляет — const int32 ChannelIndex = GetLocalChannelIndexInProfile(InChannelName);
293 Если (Channels.IsValidIndex(ChannelIndex))
295   Возвращает Channels[ChannelIndex]
298 Возвращает FAvaBroadcastOutputChannel::GetNullChannel()
```

<a id="sym-834978"></a>

## FAvaBroadcastProfile::GetChannel

Plugins/VirtualProduction/Avalanche/Source/AvalancheMedia/Private/Broadcast/AvaBroadcastProfile.cpp, строка 301 · function

```
const FAvaBroadcastOutputChannel & FAvaBroadcastProfile::GetChannel(FName InChannelName) const
```

Границы Ctags · строки 301–310

```
303 Объявляет — UAvaBroadcast& Broadcast = GetBroadcast();
304 Объявляет — const FName PinnedChannelProfileName = Broadcast.GetPinnedChannelProfileName(InChannelName);
305 Если (PinnedChannelProfileName != NAME_None)
307   Возвращает Broadcast.GetProfile(PinnedChannelProfileName).GetLocalChannel(InChannelName)
309 Возвращает GetLocalChannel(InChannelName)
```

<a id="sym-834979"></a>

## FAvaBroadcastProfile::GetChannelMutable

Plugins/VirtualProduction/Avalanche/Source/AvalancheMedia/Private/Broadcast/AvaBroadcastProfile.cpp, строка 312 · function

```
FAvaBroadcastOutputChannel & FAvaBroadcastProfile::GetChannelMutable(FName InChannelName)
```

Границы Ctags · строки 312–329

```
314 Объявляет — UAvaBroadcast& Broadcast = GetBroadcast();
315 Объявляет — const FName PinnedChannelProfileName = Broadcast.GetPinnedChannelProfileName(InChannelName);
316 Если (PinnedChannelProfileName != NAME_None)
318   Объявляет — const FAvaBroadcastProfile& PinnedProfile = Broadcast.GetProfile(PinnedChannelProfileName);
319   Если (PinnedProfile.IsValidProfile())
321     Возвращает Broadcast.GetProfile(PinnedChannelProfileName).GetLocalChannelMutable(InChannelName)
324   Вызывает UE_LOGF(LogAvaBroadcast, Error, "Can't find profile \"%ls\" for pinned channel \"%ls\". Using local channel instead.", *PinnedChannelProfileName.ToString(), *InChannelName.ToString())
328 Возвращает GetLocalChannelMutable(InChannelName)
```

<a id="sym-834980"></a>

## FAvaBroadcastProfile::GetOrAddChannel

Plugins/VirtualProduction/Avalanche/Source/AvalancheMedia/Private/Broadcast/AvaBroadcastProfile.cpp, строка 331 · function

```
FAvaBroadcastOutputChannel & FAvaBroadcastProfile::GetOrAddChannel(FName InChannelName)
```

Границы Ctags · строки 331–335

```
333 Объявляет — FAvaBroadcastOutputChannel& Channel = GetChannelMutable(InChannelName);
334 Возвращает Channel.IsValidChannel() ? Channel : AddChannel(InChannelName)
```

<a id="sym-834981"></a>

## FAvaBroadcastProfile::AddChannelMediaOutput

Plugins/VirtualProduction/Avalanche/Source/AvalancheMedia/Private/Broadcast/AvaBroadcastProfile.cpp, строка 337 · function

```
UMediaOutput * FAvaBroadcastProfile::AddChannelMediaOutput(FName InChannelName,const UClass * InMediaOutputClass,const FAvaBroadcastMediaOutputInfo & InOutputInfo)
```

AST · строки 337–345

```
339 Объявляет — FAvaBroadcastOutputChannel& Channel = GetChannelMutable(InChannelName);
340 Если (Channel.IsValidChannel())
342   Возвращает Channel.AddMediaOutput(InMediaOutputClass, InOutputInfo)
344 Возвращает nullptr
```

<a id="sym-834982"></a>

## FAvaBroadcastProfile::RemoveChannelMediaOutputs

Plugins/VirtualProduction/Avalanche/Source/AvalancheMedia/Private/Broadcast/AvaBroadcastProfile.cpp, строка 347 · function

```
int32 FAvaBroadcastProfile::RemoveChannelMediaOutputs(FName InChannelName,const TArray<UMediaOutput * > & InMediaOutputs)
```

AST · строки 347–360

```
349 Объявляет — FAvaBroadcastOutputChannel& Channel = GetChannelMutable(InChannelName);
350 Если (Channel.IsValidChannel())
352   Объявляет — int32 RemovedCount = 0;
353   Перебор — for (UMediaOutput* const MediaOutput : InMediaOutputs)
355     Обновляет RemovedCount операцией += с Channel.RemoveMediaOutput(MediaOutput)
357   Возвращает RemovedCount
359 Возвращает 0
```

<a id="sym-834983"></a>

## UE::AvaMedia::BroadcastSerialization::Private::FJsonObjectSerializerContext::ExportPropertyCallback

Plugins/VirtualProduction/Avalanche/Source/AvalancheMedia/Private/Broadcast/AvaBroadcastSerialization.cpp, строка 20 · function

```
TSharedPtr<FJsonValue> UE::AvaMedia::BroadcastSerialization::Private::FJsonObjectSerializerContext::ExportPropertyCallback(FProperty * InProperty,const void * InValue)
```

AST · строки 20–42

```
22 Объявляет — TSharedPtr<FJsonValue> Result = nullptr;
24 Если (const FObjectProperty* ObjectProperty = CastField<FObjectProperty>(InProperty))
26   Объявляет — const UObject* const Object = ObjectProperty->GetObjectPropertyValue_InContainer(InValue);
27   Если (IsValid(Object))
29     Объявляет — const TSoftObjectPtr<UClass> ObjectClass = Object->GetClass();
30     Объявляет — const TSharedPtr<FJsonObject> JsonObject = MakeShared<FJsonObject>();
32     Вызывает JsonObject->SetStringField(TEXT("Class"), ObjectClass.ToSoftObjectPath().ToString())
33     Вызывает JsonObject->SetStringField(TEXT("Name"), Object->GetName())
34     Вызывает JsonObject->SetStringField(TEXT("Flags"), FString::Printf(TEXT("%d"), static_cast<uint32>(Object->GetFlags())))
35     Вызывает JsonObject->SetObjectField(TEXT("Object"), SerializeToJson(Object))
37     Вызывает ReferencedObjects.Add(MakeShared<FJsonValueObject>(JsonObject))
41 Возвращает Result
```

<a id="sym-834984"></a>

## UE::AvaMedia::BroadcastSerialization::Private::FJsonObjectSerializerContext::SerializeToJson

Plugins/VirtualProduction/Avalanche/Source/AvalancheMedia/Private/Broadcast/AvaBroadcastSerialization.cpp, строка 44 · function

```
TSharedPtr<FJsonObject> UE::AvaMedia::BroadcastSerialization::Private::FJsonObjectSerializerContext::SerializeToJson(const UObject * InObject)
```

AST · строки 44–55

```
46 Объявляет — FJsonObjectConverter::CustomExportCallback CustomCB;
47 Вызывает CustomCB.BindRaw(this, &FJsonObjectSerializerContext::ExportPropertyCallback)
49 Объявляет — const TSharedPtr<FJsonObject> JsonObject = MakeShared<FJsonObject>();
50 Объявляет — constexpr int64 CheckFlags = 0;
51 Объявляет — constexpr int64 SkipFlags = 0;
52 Вызывает FJsonObjectConverter::UStructToJsonObject(InObject->GetClass(), InObject, JsonObject.ToSharedRef(), CheckFlags, SkipFlags, &CustomCB, EJsonObjectConversionFlags::SkipStandardizeCase)
54 Возвращает JsonObject
```

<a id="sym-834985"></a>

## UE::AvaMedia::BroadcastSerialization::Private::LoadReferencedObject

Plugins/VirtualProduction/Avalanche/Source/AvalancheMedia/Private/Broadcast/AvaBroadcastSerialization.cpp, строка 58 · function

```
UObject * UE::AvaMedia::BroadcastSerialization::Private::LoadReferencedObject(UObject * InRootObject,const TSharedPtr<FJsonObject> & InReferenceObject)
```

AST · строки 58–97

```
60 Объявляет — const FSoftObjectPath ClassPath(InReferenceObject->GetStringField(TEXT("Class")));
61 Объявляет — const TSoftObjectPtr<UClass> ClassPtr(ClassPath);
62 Объявляет — UClass* const ObjectClass = ClassPtr.LoadSynchronous();
64 Если (!ObjectClass)
66   Возвращает nullptr
69 Объявляет — const TSharedPtr<FJsonObject> JsonObjectData = InReferenceObject->GetObjectField(TEXT("Object"));
70 Если (!JsonObjectData)
72   Возвращает nullptr
75 Объявляет — const FString OriginalObjectName = InReferenceObject->GetStringField(TEXT("Name"));
79 Объявляет — UObject* NestedObject = static_cast<UObject*>(FindObjectWithOuter(InRootObject, ObjectClass, FName(OriginalObjectName)));
81 Если (!NestedObject)
84   Объявляет — const FString FlagsString = InReferenceObject->GetStringField(TEXT("Flags"));
85   Объявляет — const uint32 Flags = static_cast<uint32>(FCString::Atoi(*FlagsString));
86   Объявляет — const EObjectFlags ObjectFlags = static_cast<EObjectFlags>(Flags);
88   Записывает в NestedObject значение NewObject<UObject>(InRootObject, ObjectClass, FName(OriginalObjectName), ObjectFlags)
91 Если (!FJsonObjectConverter::JsonObjectToUStruct(JsonObjectData.ToSharedRef(), ObjectClass, NestedObject))
93   Возвращает nullptr
96 Возвращает NestedObject
```

<a id="sym-834986"></a>

## UE::AvaMedia::BroadcastSerialization::Private::FixupReferences

Plugins/VirtualProduction/Avalanche/Source/AvalancheMedia/Private/Broadcast/AvaBroadcastSerialization.cpp, строка 99 · prototype

```
void UE::AvaMedia::BroadcastSerialization::Private::FixupReferences(const TSharedPtr<FJsonValue> & InValue,const FString & InOldReference,const FString & InNewReference)
```

[Разбор связанной реализации](symbols-0835.md#sym-834991)

<a id="sym-834987"></a>

## UE::AvaMedia::BroadcastSerialization::Private::FixupReferences

Plugins/VirtualProduction/Avalanche/Source/AvalancheMedia/Private/Broadcast/AvaBroadcastSerialization.cpp, строка 101 · function

```
void UE::AvaMedia::BroadcastSerialization::Private::FixupReferences(const TArray<TSharedPtr<FJsonValue>> & InValues,const FString & InOldReference,const FString & InNewReference)
```

AST · строки 101–107

```
103 Перебор — for (const TSharedPtr<FJsonValue>& Value : InValues)
105   Вызывает FixupReferences(Value, InOldReference, InNewReference)
```

<a id="sym-834988"></a>

## UE::AvaMedia::BroadcastSerialization::Private::FixupReferences

Plugins/VirtualProduction/Avalanche/Source/AvalancheMedia/Private/Broadcast/AvaBroadcastSerialization.cpp, строка 109 · function

```
void UE::AvaMedia::BroadcastSerialization::Private::FixupReferences(const TSharedPtr<FJsonObject> & InJsonObject,const FString & InOldReference,const FString & InNewReference)
```

AST · строки 109–115

```
111 Перебор — for (TPair<FJsonObject::FStringType, TSharedPtr<FJsonValue>>& Value : InJsonObject->Values)
113   Вызывает FixupReferences(Value.Value, InOldReference, InNewReference)
```

<a id="sym-834989"></a>

## UE::AvaMedia::BroadcastSerialization::Private::FJsonStringFixupHelper::FJsonStringFixupHelper

Plugins/VirtualProduction/Avalanche/Source/AvalancheMedia/Private/Broadcast/AvaBroadcastSerialization.cpp, строка 121 · function

```
UE::AvaMedia::BroadcastSerialization::Private::FJsonStringFixupHelper::FJsonStringFixupHelper(const FString & InString)
```

AST · строки 121–121

```
121 Инициализирует — : FJsonValueString(InString)
121 Пустое тело функции.
```

<a id="sym-834990"></a>

## UE::AvaMedia::BroadcastSerialization::Private::FJsonStringFixupHelper::FixupString

Plugins/VirtualProduction/Avalanche/Source/AvalancheMedia/Private/Broadcast/AvaBroadcastSerialization.cpp, строка 123 · function

```
void UE::AvaMedia::BroadcastSerialization::Private::FJsonStringFixupHelper::FixupString(const FString & InOldReference,const FString & InNewReference)
```

AST · строки 123–129

```
125 Если (Value.Contains(InOldReference, ESearchCase::CaseSensitive))
127   Записывает в Value значение Value.Replace(*InOldReference, *InNewReference, ESearchCase::CaseSensitive)
```

<a id="sym-834991"></a>

## UE::AvaMedia::BroadcastSerialization::Private::FixupReferences

Plugins/VirtualProduction/Avalanche/Source/AvalancheMedia/Private/Broadcast/AvaBroadcastSerialization.cpp, строка 132 · function

```
void UE::AvaMedia::BroadcastSerialization::Private::FixupReferences(const TSharedPtr<FJsonValue> & InValue,const FString & InOldReference,const FString & InNewReference)
```

AST · строки 132–148

```
134 Выбор ветви — switch(InValue->Type)
136   Ветка EJson::String
137     Вызывает static_cast<FJsonStringFixupHelper*>(InValue.Get())->FixupString(InOldReference, InNewReference)
138     Выходит из ближайшего цикла или switch — break;
139   Ветка EJson::Array
140     Вызывает FixupReferences(InValue->AsArray(), InOldReference, InNewReference)
141     Выходит из ближайшего цикла или switch — break;
142   Ветка EJson::Object
143     Вызывает FixupReferences(InValue->AsObject(), InOldReference, InNewReference)
144     Выходит из ближайшего цикла или switch — break;
145   Ветка default
146     Выходит из ближайшего цикла или switch — break;
```

<a id="sym-834992"></a>

## UE::AvaMedia::BroadcastSerialization::Private::OnCustomImportJsonObjectValue

Plugins/VirtualProduction/Avalanche/Source/AvalancheMedia/Private/Broadcast/AvaBroadcastSerialization.cpp, строка 151 · function

```
bool UE::AvaMedia::BroadcastSerialization::Private::OnCustomImportJsonObjectValue(const TSharedPtr<FJsonValue> & InJsonValue,FProperty * InProperty,void * InValue)
```

AST · строки 151–182

```
153 Если (!InJsonValue.IsValid() || InJsonValue->Type != EJson::Object)
155   Возвращает false
158 Объявляет — const FObjectProperty* const ObjectProperty = CastField<FObjectProperty>(InProperty);
159 Если (!ObjectProperty)
161   Возвращает false
164 Объявляет — const TSharedPtr<FJsonObject> Object = InJsonValue->AsObject();
166 Объявляет — const FString ClassString = Object->GetStringField(TEXT("_ClassName"));
167 Если (ClassString.IsEmpty())
169   Вызывает ObjectProperty->SetObjectPropertyValue(InValue, nullptr)
170   Возвращает true
173 Объявляет — const UClass* const FoundClass = FPackageName::IsShortPackageName(ClassString) ? FindFirstObject<UClass>(*ClassString) : LoadClass<UObject>(nullptr, *ClassString);
174 Если (!FoundClass || FoundClass->HasAnyClassFlags(CLASS_Abstract))
176   Вызывает ObjectProperty->SetObjectPropertyValue(InValue, nullptr)
177   Возвращает true
181 Возвращает false
```

<a id="sym-834993"></a>

## FAvaBroadcastSerialization::SaveBroadcastToJson

Plugins/VirtualProduction/Avalanche/Source/AvalancheMedia/Private/Broadcast/AvaBroadcastSerialization.cpp, строка 185 · function

```
bool FAvaBroadcastSerialization::SaveBroadcastToJson(const UAvaBroadcast * InBroadcast,const FString & InFilename)
```

AST · строки 185–213

```
187 Объявляет — using namespace UE::AvaMedia::BroadcastSerialization::Private;
188 Объявляет — FJsonObjectSerializerContext SerializerContext;
190 Объявляет — const TSharedPtr<FJsonObject> JsonBroadcast = SerializerContext.SerializeToJson(InBroadcast);
192 Объявляет — const FSoftObjectPath BroadcastPath(InBroadcast);
194 Объявляет — const TSharedPtr<FJsonObject> JsonRoot = MakeShared<FJsonObject>();
195 Вызывает JsonRoot->SetStringField(TEXT("BroadcastPath"), BroadcastPath.ToString())
196 Вызывает JsonRoot->SetObjectField(TEXT("Broadcast"), JsonBroadcast)
197 Вызывает JsonRoot->SetArrayField(TEXT("ReferencedObjects"), SerializerContext.ReferencedObjects)
199 Объявляет — FString OutJsonString;
200 Объявляет — const TSharedRef<TJsonWriter<>> Writer = TJsonWriterFactory<>::Create(&OutJsonString);
201 Если (!FJsonSerializer::Serialize(JsonRoot.ToSharedRef(), Writer))
203   Возвращает false
206 Если (!FFileHelper::SaveStringToFile(OutJsonString, *InFilename))
208   Вызывает UE_LOGF(LogAvaBroadcast, Error, "Couldn't save data to file: %ls", *InFilename)
209   Возвращает false
212 Возвращает true
```

<a id="sym-834994"></a>

## FAvaBroadcastSerialization::LoadBroadcastFromJson

Plugins/VirtualProduction/Avalanche/Source/AvalancheMedia/Private/Broadcast/AvaBroadcastSerialization.cpp, строка 215 · function

```
bool FAvaBroadcastSerialization::LoadBroadcastFromJson(const FString & InFilename,UAvaBroadcast * OutBroadcast)
```

AST · строки 215–282

```
219 Если (!FPaths::FileExists(InFilename))
221   Вызывает UE_LOGF(LogAvaBroadcast, Log, "Json Configuration file \"%ls\" not found.", *InFilename)
222   Возвращает false
225 Объявляет — FString JsonText;
228 Если (!FFileHelper::LoadFileToString(JsonText, *InFilename))
230   Вызывает UE_LOGF(LogAvaBroadcast, Error, "Couldn't read file: %ls", *InFilename)
231   Возвращает false
234 Объявляет — TSharedPtr<FJsonObject> JsonRoot = MakeShared<FJsonObject>();
236 Объявляет — const TSharedRef<TJsonReader<TCHAR>> JsonReader = TJsonReaderFactory<TCHAR>::Create(JsonText);
237 Если (!FJsonSerializer::Deserialize(JsonReader, JsonRoot))
239   Вызывает UE_LOGF(LogAvaBroadcast, Error, "Couldn't parse json data from file: %ls", *InFilename)
240   Возвращает false
243 Объявляет — const TSharedPtr<FJsonObject> BroadcastJson = JsonRoot->GetObjectField(TEXT("Broadcast"));
244 Если (!BroadcastJson)
246   Возвращает false
249 Объявляет — using namespace UE::AvaMedia::BroadcastSerialization::Private;
251 Объявляет — const FSoftObjectPath BroadcastPath(OutBroadcast);
252 Объявляет — const FSoftObjectPath OrigBroadcastPath(JsonRoot->GetStringField(TEXT("BroadcastPath")));
254 Если (BroadcastPath != OrigBroadcastPath)
257   Вызывает FixupReferences(BroadcastJson, OrigBroadcastPath.ToString(), BroadcastPath.ToString())
260 Объявляет — TArray<TSharedPtr<FJsonValue>> ReferencedObjects = JsonRoot->GetArrayField(TEXT("ReferencedObjects"));
263 Вызывает Algo::Reverse(ReferencedObjects)
265 Перебор — for (TSharedPtr<FJsonValue> ReferenceObjectValue : ReferencedObjects)
267   Объявляет — const TSharedPtr<FJsonObject> ReferenceObject = ReferenceObjectValue.Get()->AsObject();
268   Если (BroadcastPath != OrigBroadcastPath)
270     Вызывает FixupReferences(ReferenceObject, OrigBroadcastPath.ToString(), BroadcastPath.ToString())
272   Вызывает LoadReferencedObject(OutBroadcast, ReferenceObject)
275 Объявляет — FJsonObjectConverter::CustomImportCallback CustomImporter;
276 Вызывает CustomImporter.BindStatic(&OnCustomImportJsonObjectValue)
278 Объявляет — constexpr int64 CheckFlags = 0;
279 Объявляет — constexpr int64 SkipFlags = 0;
280 Объявляет — constexpr bool bStrictMode = false;
281 Возвращает FJsonObjectConverter::JsonObjectToUStruct(BroadcastJson.ToSharedRef(), OutBroadcast->GetClass(), OutBroadcast, CheckFlags, SkipFlags, bStrictMode, /*FailReason*/nullptr, &CustomImporter)
```

<a id="sym-834995"></a>

## FAvaBroadcastSerialization::SaveBroadcastToXml

Plugins/VirtualProduction/Avalanche/Source/AvalancheMedia/Private/Broadcast/AvaBroadcastSerialization.cpp, строка 284 · function

```
bool FAvaBroadcastSerialization::SaveBroadcastToXml(UAvaBroadcast * InBroadcast,const FString & InFilename)
```

AST · строки 284–299

```
286 Объявляет — bool bIsBroadcastSaved = false;
287 Ветка препроцессора — #if WITH_EDITOR
288   Объявляет — const TUniquePtr<FArchive> FileWriter(IFileManager::Get().CreateFileWriter(*InFilename));
289   Если (FileWriter.IsValid())
291     Объявляет — FXmlArchiveOutputFormatter XmlOutput(*FileWriter);
292     Вызывает XmlOutput.SerializeObjectsInPlace(true)
293     Вызывает UE::AvaMediaSerializationUtils::SerializeObject(XmlOutput, InBroadcast)
294     Записывает в bIsBroadcastSaved значение XmlOutput.SaveDocumentToInnerArchive()
295     Вызывает FileWriter->Close()
298 Возвращает bIsBroadcastSaved
```

<a id="sym-834996"></a>

## FAvaBroadcastSerialization::LoadBroadcastFromXml

Plugins/VirtualProduction/Avalanche/Source/AvalancheMedia/Private/Broadcast/AvaBroadcastSerialization.cpp, строка 301 · function

```
bool FAvaBroadcastSerialization::LoadBroadcastFromXml(const FString & InFilename,UAvaBroadcast * OutBroadcast)
```

AST · строки 301–315

```
303 Объявляет — bool bIsBroadcastLoaded = false;
304 Ветка препроцессора — #if WITH_EDITOR
305   Объявляет — const TUniquePtr<FArchive> FileReader(IFileManager::Get().CreateFileReader(*InFilename));
306   Если (FileReader.IsValid())
308     Объявляет — FXmlArchiveInputFormatter InputFormatter(*FileReader, OutBroadcast);
309     Вызывает UE::AvaMediaSerializationUtils::SerializeObject(InputFormatter, OutBroadcast)
310     Вызывает FileReader->Close()
311     Записывает в bIsBroadcastLoaded значение true
314 Возвращает bIsBroadcastLoaded
```

<a id="sym-834997"></a>

## FAvaBroadcastSerialization::SaveBroadcastToJson

Plugins/VirtualProduction/Avalanche/Source/AvalancheMedia/Private/Broadcast/AvaBroadcastSerialization.h, строка 11 · prototype

```
bool FAvaBroadcastSerialization::SaveBroadcastToJson(const UAvaBroadcast * InBroadcast,const FString & InFilename)
```

[Разбор связанной реализации](symbols-0835.md#sym-834993)

<a id="sym-834998"></a>

## FAvaBroadcastSerialization::LoadBroadcastFromJson

Plugins/VirtualProduction/Avalanche/Source/AvalancheMedia/Private/Broadcast/AvaBroadcastSerialization.h, строка 12 · prototype

```
bool FAvaBroadcastSerialization::LoadBroadcastFromJson(const FString & InFilename,UAvaBroadcast * OutBroadcast)
```

[Разбор связанной реализации](symbols-0835.md#sym-834994)

<a id="sym-834999"></a>

## FAvaBroadcastSerialization::SaveBroadcastToXml

Plugins/VirtualProduction/Avalanche/Source/AvalancheMedia/Private/Broadcast/AvaBroadcastSerialization.h, строка 14 · prototype

```
bool FAvaBroadcastSerialization::SaveBroadcastToXml(UAvaBroadcast * InBroadcast,const FString & InFilename)
```

[Разбор связанной реализации](symbols-0835.md#sym-834995)

<a id="sym-835000"></a>

## FAvaBroadcastSerialization::LoadBroadcastFromXml

Plugins/VirtualProduction/Avalanche/Source/AvalancheMedia/Private/Broadcast/AvaBroadcastSerialization.h, строка 15 · prototype

```
bool FAvaBroadcastSerialization::LoadBroadcastFromXml(const FString & InFilename,UAvaBroadcast * OutBroadcast)
```

[Разбор связанной реализации](symbols-0835.md#sym-834996)

