# Записи 911001–912000

[По модулям](README.md) · [Предыдущий том](symbols-0911.md) · [Следующий том](symbols-0913.md)

<a id="sym-911001"></a>

## UText3DStaticMeshesRenderer::OnUpdate

Plugins/VirtualProduction/Text3D/Source/Text3D/Private/Renderers/StaticMeshes/Text3DStaticMeshesRenderer.cpp, строка 83 · function

```
void UText3DStaticMeshesRenderer::OnUpdate(const UE::Text3D::Renderer::FUpdateParameters & InParameters)
```

AST с фрагментами · строки 83–288

```
85 Объявляет — const UText3DComponent* TextComponent = GetText3DComponent();
87 Если (!TextRoot)
89   Вызывает UE_LOGF(LogText3D, Warning, "Invalid root component for %ls renderer, cannot proceed!", *GetFriendlyName().ToString())
93 Если (InParameters.CurrentFlag == EText3DRendererFlags::Geometry)
95   Вызывает AllocateComponents(TextComponent->GetCharacterCount())
97   Объявляет — UWorld* const World = TextComponent->GetWorld();
99   Объявляет — const TArrayView<UPrimitiveComponent*> StaticMeshComponents = MakeArrayView(reinterpret_cast<UPrimitiveComponent**>(CharacterMeshes.GetData()), CharacterMeshes.Num());
101   Объявляет — const bool bShouldBulkReregister = World && !StaticMeshComponents.IsEmpty() && UE::Text3D::Private::RegisterStaticMeshesMode > 0 && !StaticMeshComponents.ContainsByPredicate([](UPrimitiveComponent* InComponent) { return !InComponent || !InComponent->IsRegistered(); });
109   Объявляет — const bool bShouldBatchAddMeshes = bShouldBulkReregister && UE::Text3D::Private::RegisterStaticMeshesMode == 1;
111   Объявляет — auto SetBulkReregister = [&StaticMeshComponents](bool bInNewValue) { for (UPrimitiveComponent* Component : StaticMeshComponents) { if (Component) { Component->bBulkReregister = bInNewValue; } } };
122   Если (bShouldBulkReregister)
124     Если (bShouldBatchAddMeshes)
126       Вызывает World->Scene->BatchRemovePrimitives(StaticMeshComponents)
127       Вызывает World->Scene->BatchReleasePrimitives(StaticMeshComponents)
129     Вызывает SetBulkReregister(true)
132   Объявляет — UText3DGeometryExtensionBase* const GeometryExtension = TextComponent->GetGeometryExtension();
133   Объявляет — const ECollisionEnabled::Type CollisionEnabled = GeometryExtension ? GeometryExtension->GetGlyphCollisionEnabled() : ECollisionEnabled::QueryAndPhysics;
135   Вызывает TextComponent->ForEachCharacter([this, CollisionEnabled](UText3DCharacterBase* InCharacter, uint16 InIndex, uint16 InCount) { if (CharacterMeshes.IsValidIndex(InIndex)) { if (UStaticMeshComponent* const StaticMeshComponent = CharacterMeshes[InIndex]) { StaticMeshComponent->bAlwaysCreatePhysicsState = false; StaticMeshComponent->SetCollisionEnabled(CollisionEnabled); if (const FText3DCachedMesh* CachedMesh = InCharacter->GetGlyphMesh()) { StaticMeshComponent->SetStaticMesh(CachedMesh->StaticMesh); } else { StaticMeshComponent->SetStaticMesh(nullptr); } } else { UE_LOGF(LogText3D, Warning, "Invalid component object for character %i", InIndex) } } else { UE_LOGF(LogText3D, Warning, "Invalid component index for character %i", InIndex) } })
163   Если (bShouldBulkReregister)
165     Если (bShouldBatchAddMeshes)
167       Вызывает World->Scene->BatchAddPrimitives(StaticMeshComponents)
169     Вызывает SetBulkReregister(false)
171   Вызывает RefreshBounds()
173 Иначе
173   Если (InParameters.CurrentFlag == EText3DRendererFlags::Layout)
175     Вызывает TRACE_CPUPROFILER_EVENT_SCOPE(UText3DStaticMeshesRenderer::OnUpdate_Layout)
177     Объявляет — const UText3DLayoutExtensionBase* LayoutExtension = TextComponent->GetLayoutExtension();
179     Вызывает TextRoot->SetRelativeScale3D(LayoutExtension->GetTextScale())
181     Вызывает TextComponent->ForEachCharacter([this](UText3DCharacterBase* InCharacter, uint16 InIndex, uint16 InCount) { constexpr bool bReset = false; const FTransform& CharacterTransform = InCharacter->GetTransform(bReset); if (CharacterMeshes.IsValidIndex(InIndex)) { if (UStaticMeshComponent* CharacterMeshComponent = CharacterMeshes[InIndex]) { // Group the movement updates into one FScopedMovementUpdate ScopedMovementUpdate(CharacterMeshComponent); CharacterMeshComponent->ResetRelativeTransform(); CharacterMeshComponent->SetRelativeTransform(CharacterTransform); } else { UE_LOGF(LogText3D, Warning, "Invalid component object for character %i", InIndex) } } else { UE_LOGF(LogText3D, Warning, "Invalid component index for character %i", InIndex) } })
206     Вызывает RefreshBounds()
208   Иначе
208     Если (InParameters.CurrentFlag == EText3DRendererFlags::Material)
210       Вызывает TRACE_CPUPROFILER_EVENT_SCOPE(UText3DStaticMeshesRenderer::OnUpdate_Material)
212       Объявляет — using namespace UE::Text3D::Material;
214       Объявляет — const UText3DMaterialExtensionBase* MaterialExtension = TextComponent->GetMaterialExtension();
216       Вызывает TextComponent->ForEachCharacter([this, MaterialExtension](UText3DCharacterBase* InCharacter, uint16 InIndex, uint16 InCount) { if (CharacterMeshes.IsValidIndex(InIndex)) { if (UStaticMeshComponent* CharacterMeshComponent = CharacterMeshes[InIndex]) { for (int32 GroupIndex = 0; GroupIndex < static_cast<int32>(EText3DGroupType::TypeCount); GroupIndex++) { const int32 MaterialIndex = CharacterMeshComponent->GetMaterialIndex(GetSlotNames()[GroupIndex]); if (MaterialIndex == INDEX_NONE) { continue; } const EText3DGroupType GroupType = static_cast<EText3DGroupType>(GroupIndex); const FName StyleTag = InCharacter->GetStyleTag(); FMaterialParameters Parameters; Parameters.Group = GroupType; Parameters.Tag = StyleTag; UMaterialInterface* Material = MaterialExtension->GetMaterial(Parameters); if (Material != CharacterMeshComponent->GetMaterial(MaterialIndex)) { CharacterMeshComponent->SetMaterial(MaterialIndex, Material); } } } else { UE_LOGF(LogText3D, Verbose, "Invalid component object for character %i", InIndex) } } else { UE_LOGF(LogText3D, Verbose, "Invalid component index for character %i", InIndex) } })
257     Иначе
257       Если (InParameters.CurrentFlag == EText3DRendererFlags::Visibility)
259         Вызывает TRACE_CPUPROFILER_EVENT_SCOPE(UText3DStaticMeshesRenderer::OnUpdate_Visibility)
261         Объявляет — const UText3DRenderingExtensionBase* RenderingExtension = TextComponent->GetRenderingExtension();
263         Вызывает TextComponent->ForEachCharacter([this, TextComponent, RenderingExtension](UText3DCharacterBase* InCharacter, uint16 InIndex, uint16 InCount) { if (CharacterMeshes.IsValidIndex(InIndex)) { if (UStaticMeshComponent* CharacterMeshComponent = CharacterMeshes[InIndex]) { CharacterMeshComponent->SetHiddenInGame(TextComponent->bHiddenInGame); CharacterMeshComponent->SetVisibility(TextComponent->GetVisibleFlag() && InCharacter->GetVisibility()); CharacterMeshComponent->SetCastShadow(RenderingExtension->GetTextCastShadow()); CharacterMeshComponent->SetCastHiddenShadow(RenderingExtension->GetTextCastHiddenShadow()); CharacterMeshComponent->SetAffectDynamicIndirectLighting(RenderingExtension->GetTextAffectDynamicIndirectLighting()); CharacterMeshComponent->SetAffectIndirectLightingWhileHidden(RenderingExtension->GetTextAffectIndirectLightingWhileHidden()); CharacterMeshComponent->SetHoldout(RenderingExtension->GetTextHoldout()); } else { UE_LOGF(LogText3D, Warning, "Invalid component object for character %i", InIndex) } } else { UE_LOGF(LogText3D, Warning, "Invalid component index for character %i", InIndex) } })
```

<a id="sym-911002"></a>

## UText3DStaticMeshesRenderer::OnUpdate::__anon9f7a9bd90102

Plugins/VirtualProduction/Text3D/Source/Text3D/Private/Renderers/StaticMeshes/Text3DStaticMeshesRenderer.cpp, строка 105 · function

```
UText3DStaticMeshesRenderer::OnUpdate::__anon9f7a9bd90102(UPrimitiveComponent* InComponent)
```

Лямбда AST · строки 105–107

```
104 Захват лямбды — []
106 Возвращает !InComponent || !InComponent->IsRegistered()
```

<a id="sym-911003"></a>

## UText3DStaticMeshesRenderer::OnUpdate::__anon9f7a9bd90202

Plugins/VirtualProduction/Text3D/Source/Text3D/Private/Renderers/StaticMeshes/Text3DStaticMeshesRenderer.cpp, строка 112 · function

```
UText3DStaticMeshesRenderer::OnUpdate::__anon9f7a9bd90202(bool bInNewValue)
```

Лямбда AST · строки 112–120

```
111 Захват лямбды — [&StaticMeshComponents]
113 Перебор — for (UPrimitiveComponent* Component : StaticMeshComponents)
115   Если (Component)
117     Записывает в Component->bBulkReregister значение bInNewValue
```

<a id="sym-911004"></a>

## UText3DStaticMeshesRenderer::OnUpdate::__anon9f7a9bd90302

Plugins/VirtualProduction/Text3D/Source/Text3D/Private/Renderers/StaticMeshes/Text3DStaticMeshesRenderer.cpp, строка 136 · function

```
UText3DStaticMeshesRenderer::OnUpdate::__anon9f7a9bd90302(UText3DCharacterBase* InCharacter, uint16 InIndex, uint16 InCount)
```

Лямбда AST с фрагментами · строки 136–161

```
135 Захват лямбды — [this, CollisionEnabled]
137 Если (CharacterMeshes.IsValidIndex(InIndex))
139   Если (UStaticMeshComponent* const StaticMeshComponent = CharacterMeshes[InIndex])
141     Записывает в StaticMeshComponent->bAlwaysCreatePhysicsState значение false
142     Вызывает StaticMeshComponent->SetCollisionEnabled(CollisionEnabled)
143     Если (const FText3DCachedMesh* CachedMesh = InCharacter->GetGlyphMesh())
145       Вызывает StaticMeshComponent->SetStaticMesh(CachedMesh->StaticMesh)
147     Иначе
149       Вызывает StaticMeshComponent->SetStaticMesh(nullptr)
152   Иначе
154     Вызывает UE_LOGF(LogText3D, Warning, "Invalid component object for character %i", InIndex)
157 Иначе
159   Вызывает UE_LOGF(LogText3D, Warning, "Invalid component index for character %i", InIndex)
```

<a id="sym-911005"></a>

## UText3DStaticMeshesRenderer::OnUpdate::__anon9f7a9bd90402

Plugins/VirtualProduction/Text3D/Source/Text3D/Private/Renderers/StaticMeshes/Text3DStaticMeshesRenderer.cpp, строка 182 · function

```
UText3DStaticMeshesRenderer::OnUpdate::__anon9f7a9bd90402(UText3DCharacterBase* InCharacter, uint16 InIndex, uint16 InCount)
```

Лямбда AST с фрагментами · строки 182–204

```
181 Захват лямбды — [this]
183 Объявляет — constexpr bool bReset = false;
184 Объявляет — const FTransform& CharacterTransform = InCharacter->GetTransform(bReset);
186 Если (CharacterMeshes.IsValidIndex(InIndex))
188   Если (UStaticMeshComponent* CharacterMeshComponent = CharacterMeshes[InIndex])
191     Объявляет — FScopedMovementUpdate ScopedMovementUpdate(CharacterMeshComponent);
192     Вызывает CharacterMeshComponent->ResetRelativeTransform()
193     Вызывает CharacterMeshComponent->SetRelativeTransform(CharacterTransform)
195   Иначе
197     Вызывает UE_LOGF(LogText3D, Warning, "Invalid component object for character %i", InIndex)
200 Иначе
202   Вызывает UE_LOGF(LogText3D, Warning, "Invalid component index for character %i", InIndex)
```

<a id="sym-911006"></a>

## UText3DStaticMeshesRenderer::OnUpdate::__anon9f7a9bd90502

Plugins/VirtualProduction/Text3D/Source/Text3D/Private/Renderers/StaticMeshes/Text3DStaticMeshesRenderer.cpp, строка 217 · function

```
UText3DStaticMeshesRenderer::OnUpdate::__anon9f7a9bd90502(UText3DCharacterBase* InCharacter, uint16 InIndex, uint16 InCount)
```

Лямбда AST с фрагментами · строки 217–255

```
216 Захват лямбды — [this, MaterialExtension]
218 Если (CharacterMeshes.IsValidIndex(InIndex))
220   Если (UStaticMeshComponent* CharacterMeshComponent = CharacterMeshes[InIndex])
222     Цикл — for (int32 GroupIndex = 0; GroupIndex < static_cast<int32>(EText3DGroupType::TypeCount); GroupIndex++)
224       Объявляет — const int32 MaterialIndex = CharacterMeshComponent->GetMaterialIndex(GetSlotNames()[GroupIndex]);
226       Если (MaterialIndex == INDEX_NONE)
228         Переходит к следующей итерации — continue;
231       Объявляет — const EText3DGroupType GroupType = static_cast<EText3DGroupType>(GroupIndex);
232       Объявляет — const FName StyleTag = InCharacter->GetStyleTag();
234       Объявляет — FMaterialParameters Parameters;
235       Записывает в Parameters.Group значение GroupType
236       Записывает в Parameters.Tag значение StyleTag
238       Объявляет — UMaterialInterface* Material = MaterialExtension->GetMaterial(Parameters);
240       Если (Material != CharacterMeshComponent->GetMaterial(MaterialIndex))
242         Вызывает CharacterMeshComponent->SetMaterial(MaterialIndex, Material)
246   Иначе
248     Вызывает UE_LOGF(LogText3D, Verbose, "Invalid component object for character %i", InIndex)
251 Иначе
253   Вызывает UE_LOGF(LogText3D, Verbose, "Invalid component index for character %i", InIndex)
```

<a id="sym-911007"></a>

## UText3DStaticMeshesRenderer::OnUpdate::__anon9f7a9bd90602

Plugins/VirtualProduction/Text3D/Source/Text3D/Private/Renderers/StaticMeshes/Text3DStaticMeshesRenderer.cpp, строка 264 · function

```
UText3DStaticMeshesRenderer::OnUpdate::__anon9f7a9bd90602(UText3DCharacterBase* InCharacter, uint16 InIndex, uint16 InCount)
```

Лямбда AST с фрагментами · строки 264–286

```
263 Захват лямбды — [this, TextComponent, RenderingExtension]
265 Если (CharacterMeshes.IsValidIndex(InIndex))
267   Если (UStaticMeshComponent* CharacterMeshComponent = CharacterMeshes[InIndex])
269     Вызывает CharacterMeshComponent->SetHiddenInGame(TextComponent->bHiddenInGame)
270     Вызывает CharacterMeshComponent->SetVisibility(TextComponent->GetVisibleFlag() && InCharacter->GetVisibility())
271     Вызывает CharacterMeshComponent->SetCastShadow(RenderingExtension->GetTextCastShadow())
272     Вызывает CharacterMeshComponent->SetCastHiddenShadow(RenderingExtension->GetTextCastHiddenShadow())
273     Вызывает CharacterMeshComponent->SetAffectDynamicIndirectLighting(RenderingExtension->GetTextAffectDynamicIndirectLighting())
274     Вызывает CharacterMeshComponent->SetAffectIndirectLightingWhileHidden(RenderingExtension->GetTextAffectIndirectLightingWhileHidden())
275     Вызывает CharacterMeshComponent->SetHoldout(RenderingExtension->GetTextHoldout())
277   Иначе
279     Вызывает UE_LOGF(LogText3D, Warning, "Invalid component object for character %i", InIndex)
282 Иначе
284   Вызывает UE_LOGF(LogText3D, Warning, "Invalid component index for character %i", InIndex)
```

<a id="sym-911008"></a>

## UText3DStaticMeshesRenderer::OnClear

Plugins/VirtualProduction/Text3D/Source/Text3D/Private/Renderers/StaticMeshes/Text3DStaticMeshesRenderer.cpp, строка 290 · function

```
void UText3DStaticMeshesRenderer::OnClear()
```

Передаёт управление AllocateComponents с аргументами 0. Сам вызов записан как отдельная инструкция.

AST · строки 290–293

```
292 Вызывает AllocateComponents(0)
```

<a id="sym-911009"></a>

## UText3DStaticMeshesRenderer::OnDestroy

Plugins/VirtualProduction/Text3D/Source/Text3D/Private/Renderers/StaticMeshes/Text3DStaticMeshesRenderer.cpp, строка 295 · function

```
void UText3DStaticMeshesRenderer::OnDestroy()
```

AST · строки 295–313

```
297 Вызывает AllocateComponents(0)
298 Вызывает CharacterMeshes.Reset()
300 Перебор — for (UStaticMeshComponent* MeshComponent : CharacterMeshesPool)
302   Если (MeshComponent)
304     Вызывает MeshComponent->DestroyComponent()
307 Вызывает CharacterMeshesPool.Reset()
309 Если (TextRoot)
311   Вызывает TextRoot->DestroyComponent()
```

<a id="sym-911010"></a>

## UText3DStaticMeshesRenderer::GetMeshType

Plugins/VirtualProduction/Text3D/Source/Text3D/Private/Renderers/StaticMeshes/Text3DStaticMeshesRenderer.cpp, строка 315 · function

```
EText3DMeshType UText3DStaticMeshesRenderer::GetMeshType() const
```

AST · строки 315–318

```
317 Возвращает EText3DMeshType::Static
```

<a id="sym-911011"></a>

## UText3DStaticMeshesRenderer::GetFriendlyName

Plugins/VirtualProduction/Text3D/Source/Text3D/Private/Renderers/StaticMeshes/Text3DStaticMeshesRenderer.cpp, строка 320 · function

```
FName UText3DStaticMeshesRenderer::GetFriendlyName() const
```

AST · строки 320–324

```
322 Объявляет — static const FName Name(TEXT("StaticMeshesRenderer"));
323 Возвращает Name
```

<a id="sym-911012"></a>

## UText3DStaticMeshesRenderer::OnCalculateBounds

Plugins/VirtualProduction/Text3D/Source/Text3D/Private/Renderers/StaticMeshes/Text3DStaticMeshesRenderer.cpp, строка 326 · function

```
FBox UText3DStaticMeshesRenderer::OnCalculateBounds() const
```

AST · строки 326–336

```
328 Объявляет — FBox Box(ForceInit);
330 Перебор — for (const UStaticMeshComponent* StaticMeshComponent : CharacterMeshes)
332   Обновляет Box операцией += с StaticMeshComponent->Bounds.GetBox()
335 Возвращает Box
```

<a id="sym-911013"></a>

## UText3DStaticMeshesRenderer::OnIterateManagedPrimitives

Plugins/VirtualProduction/Text3D/Source/Text3D/Private/Renderers/StaticMeshes/Text3DStaticMeshesRenderer.cpp, строка 338 · function

```
void UText3DStaticMeshesRenderer::OnIterateManagedPrimitives(TFunctionRef<void (TNotNull<const UPrimitiveComponent * >)> InFunc) const
```

AST · строки 338–347

```
340 Перебор — for (const UStaticMeshComponent* CharacterMesh : CharacterMeshes)
342   Если (CharacterMesh)
344     Вызывает InFunc(CharacterMesh)
```

<a id="sym-911014"></a>

## UText3DStaticMeshesRenderer::AllocateComponents

Plugins/VirtualProduction/Text3D/Source/Text3D/Private/Renderers/StaticMeshes/Text3DStaticMeshesRenderer.cpp, строка 349 · function

```
void UText3DStaticMeshesRenderer::AllocateComponents(int32 InCount)
```

AST · строки 349–447

```
351 Вызывает CharacterMeshes.RemoveAll([](const UStaticMeshComponent* InComponent) { return !InComponent; } )
357 Если (CharacterMeshes.Num() == InCount)
359   Завершает вызов без значения
362 Вызывает TRACE_CPUPROFILER_EVENT_SCOPE(UText3DStaticMeshesRenderer::AllocateComponents)
364 Вызывает CharacterMeshes.Reserve(InCount)
366 Объявляет — const int32 RemainingCharacterCount = CharacterMeshes.Num() - InCount;
368 Объявляет — const UText3DComponent* TextComponent = GetText3DComponent();
369 Объявляет — AActor* const Actor = TextComponent->GetOwner();
370 Если (!Actor)
372   Завершает вызов без значения
377 Объявляет — constexpr EObjectFlags PoolFlags = RF_Transient | RF_DuplicateTransient | RF_TextExportTransient;
379 Если (RemainingCharacterCount > 0)
381   Объявляет — FDetachmentTransformRules DetachmentRule = FDetachmentTransformRules::KeepRelativeTransform;
382   Записывает в DetachmentRule.bCallModify значение false
384   Цикл — for (int32 CharacterIndex = InCount; CharacterIndex < CharacterMeshes.Num(); CharacterIndex++)
386     Если (UStaticMeshComponent* MeshComponent = CharacterMeshes[CharacterIndex])
389       Записывает в MeshComponent->bAutoRegister значение false
390       Вызывает MeshComponent->DetachFromComponent(DetachmentRule)
391       Если (MeshComponent->IsRegistered())
393         Вызывает MeshComponent->UnregisterComponent()
395       Вызывает Actor->RemoveOwnedComponent(MeshComponent)
396       Вызывает Actor->RemoveInstanceComponent(MeshComponent)
398       Если (MeshComponent->GetOwner() == Actor)
400         Вызывает MeshComponent->SetFlags(PoolFlags)
401         Вызывает CharacterMeshesPool.Add(MeshComponent)
406 Иначе
406   Если (RemainingCharacterCount < 0)
408     Объявляет — const int32 RemainingCharacterCountPositive = FMath::Abs(RemainingCharacterCount);
409     Объявляет — const FName CharacterMeshName = TEXT("CharacterMesh");
411     Объявляет — UStaticMeshComponent* const Template = FindTemplate();
413     Цикл — for (int32 CharacterIndex = 0; CharacterIndex < RemainingCharacterCountPositive; ++CharacterIndex)
415       Объявляет — UStaticMeshComponent* MeshComponent = nullptr;
416       Цикл с условием — while (!CharacterMeshesPool.IsEmpty() && !MeshComponent)
418         Записывает в MeshComponent значение CharacterMeshesPool.Pop()
421       Если (!MeshComponent)
423         Объявляет — const FName MeshComponentName = MakeUniqueObjectName(this, UStaticMeshComponent::StaticClass(), CharacterMeshName);
426         Записывает в MeshComponent значение Template ? DuplicateObject<UStaticMeshComponent>(Template, this, MeshComponentName) : NewObject<UStaticMeshComponent>(this, MeshComponentName)
430         Записывает в MeshComponent->CreationMethod значение EComponentCreationMethod::Instance
433       Если (MeshComponent)
436         Записывает в MeshComponent->bAutoRegister значение true
437         Вызывает MeshComponent->ClearFlags(PoolFlags)
438         Вызывает Actor->AddOwnedComponent(MeshComponent)
439         Вызывает CharacterMeshes.Add(MeshComponent)
440         Вызывает MeshComponent->RegisterComponent()
441         Вызывает MeshComponent->AttachToComponent(TextRoot, FAttachmentTransformRules::SnapToTargetIncludingScale)
446 Вызывает CharacterMeshes.SetNum(InCount)
```

<a id="sym-911015"></a>

## UText3DStaticMeshesRenderer::AllocateComponents::__anon9f7a9bd90702

Plugins/VirtualProduction/Text3D/Source/Text3D/Private/Renderers/StaticMeshes/Text3DStaticMeshesRenderer.cpp, строка 352 · function

```
UText3DStaticMeshesRenderer::AllocateComponents::__anon9f7a9bd90702(const UStaticMeshComponent* InComponent)
```

Лямбда AST · строки 352–354

```
351 Захват лямбды — []
353 Возвращает !InComponent
```

<a id="sym-911016"></a>

## UText3DStaticMeshesRenderer::FindTemplate

Plugins/VirtualProduction/Text3D/Source/Text3D/Private/Renderers/StaticMeshes/Text3DStaticMeshesRenderer.cpp, строка 449 · function

```
UStaticMeshComponent * UText3DStaticMeshesRenderer::FindTemplate() const
```

AST · строки 449–472

```
451 Если (!GetDefault<UText3DProjectSettings>()->GetUseExistingCharactersAsTemplates())
453   Возвращает nullptr
456 Перебор — for (UStaticMeshComponent* CharacterMesh : CharacterMeshes)
458   Если (CharacterMesh)
460     Возвращает CharacterMesh
464 Перебор — for (UStaticMeshComponent* CharacterMesh : ReverseIterate(CharacterMeshesPool))
466   Если (CharacterMesh)
468     Возвращает CharacterMesh
471 Возвращает nullptr
```

<a id="sym-911017"></a>

## UText3DStaticMeshesRenderer::GetGlyphCount

Plugins/VirtualProduction/Text3D/Source/Text3D/Private/Renderers/StaticMeshes/Text3DStaticMeshesRenderer.cpp, строка 474 · function

```
int32 UText3DStaticMeshesRenderer::GetGlyphCount()
```

AST · строки 474–482

```
476 Если (!TextRoot)
478   Возвращает 0
481 Возвращает TextRoot->GetNumChildrenComponents()
```

<a id="sym-911018"></a>

## UText3DStaticMeshesRenderer::GetGlyphMeshComponent

Plugins/VirtualProduction/Text3D/Source/Text3D/Private/Renderers/StaticMeshes/Text3DStaticMeshesRenderer.cpp, строка 484 · function

```
UStaticMeshComponent * UText3DStaticMeshesRenderer::GetGlyphMeshComponent(int32 Index)
```

AST · строки 484–492

```
486 Если (!CharacterMeshes.IsValidIndex(Index))
488   Возвращает nullptr
491 Возвращает CharacterMeshes[Index]
```

<a id="sym-911019"></a>

## UText3DStaticMeshesRenderer::GetGlyphMeshComponents

Plugins/VirtualProduction/Text3D/Source/Text3D/Private/Renderers/StaticMeshes/Text3DStaticMeshesRenderer.cpp, строка 494 · function

```
const TArray<UStaticMeshComponent * > & UText3DStaticMeshesRenderer::GetGlyphMeshComponents()
```

Границы Ctags · строки 494–497

```
496 Возвращает CharacterMeshes
```

<a id="sym-911020"></a>

## UText3DStaticMeshesRenderer::ConvertToStaticMesh

Plugins/VirtualProduction/Text3D/Source/Text3D/Private/Renderers/StaticMeshes/Text3DStaticMeshesRenderer.cpp, строка 500 · function

```
void UText3DStaticMeshesRenderer::ConvertToStaticMesh()
```

AST с фрагментами · строки 500–520

```
502 Объявляет — const UText3DComponent* Text3DComponent = GetText3DComponent();
503 Если (!IsValid(Text3DComponent) || !IsValid(Text3DComponent->GetOwner()))
505   Завершает вызов без значения
508 Объявляет — const AActor* Owner = Text3DComponent->GetOwner();
509 Объявляет — FScopedSlowTask SlowTask(0.0f, LOCTEXT("ConvertToStaticMesh", "Converting Text3D to static mesh"));
510 Вызывает SlowTask.MakeDialog()
512 Если (UE::Text3D::Utilities::Conversion::ConvertToStaticMesh(Text3DComponent))
514   Вызывает UE_LOGF(LogText3D, Log, "%ls : ConvertToStaticMesh Completed", *Owner->GetActorNameOrLabel())
516 Иначе
518   Вызывает UE_LOGF(LogText3D, Warning, "%ls : ConvertToStaticMesh Failed", *Owner->GetActorNameOrLabel())
```

<a id="sym-911021"></a>

## UText3DStaticMeshesRenderer::OnDebugModeEnabled

Plugins/VirtualProduction/Text3D/Source/Text3D/Private/Renderers/StaticMeshes/Text3DStaticMeshesRenderer.cpp, строка 522 · function

```
void UText3DStaticMeshesRenderer::OnDebugModeEnabled()
```

AST · строки 522–526

```
524 Вызывает Super::OnDebugModeEnabled()
525 Вызывает SetDebugMode(true)
```

<a id="sym-911022"></a>

## UText3DStaticMeshesRenderer::OnDebugModeDisabled

Plugins/VirtualProduction/Text3D/Source/Text3D/Private/Renderers/StaticMeshes/Text3DStaticMeshesRenderer.cpp, строка 528 · function

```
void UText3DStaticMeshesRenderer::OnDebugModeDisabled()
```

AST · строки 528–532

```
530 Вызывает Super::OnDebugModeDisabled()
531 Вызывает SetDebugMode(false)
```

<a id="sym-911023"></a>

## UText3DStaticMeshesRenderer::PostRename

Plugins/VirtualProduction/Text3D/Source/Text3D/Private/Renderers/StaticMeshes/Text3DStaticMeshesRenderer.cpp, строка 535 · function

```
void UText3DStaticMeshesRenderer::PostRename(UObject * InOldOuter,const FName InOldName)
```

AST · строки 535–554

```
537 Вызывает Super::PostRename(InOldOuter, InOldName)
542 Объявляет — auto RenameComponent = [InOldOuter, this](UActorComponent* InComponent) { if (InComponent) { // Force trigger PostRename on the components as its one of the few places where the cached owner is updated InComponent->PostRename(InOldOuter, InComponent->GetFName()); } };
551 Вызывает RenameComponent(TextRoot)
552 Вызывает Algo::ForEach(CharacterMeshes, RenameComponent)
553 Вызывает Algo::ForEach(CharacterMeshesPool, RenameComponent)
```

<a id="sym-911024"></a>

## UText3DStaticMeshesRenderer::PostRename::__anon9f7a9bd90802

Plugins/VirtualProduction/Text3D/Source/Text3D/Private/Renderers/StaticMeshes/Text3DStaticMeshesRenderer.cpp, строка 543 · function

```
UText3DStaticMeshesRenderer::PostRename::__anon9f7a9bd90802(UActorComponent* InComponent)
```

Лямбда AST · строки 543–549

```
542 Захват лямбды — [InOldOuter, this]
544 Если (InComponent)
547   Вызывает InComponent->PostRename(InOldOuter, InComponent->GetFName())
```

<a id="sym-911025"></a>

## UText3DStaticMeshesRenderer::SetDebugMode

Plugins/VirtualProduction/Text3D/Source/Text3D/Private/Renderers/StaticMeshes/Text3DStaticMeshesRenderer.cpp, строка 557 · function

```
void UText3DStaticMeshesRenderer::SetDebugMode(bool bEnabled)
```

AST · строки 557–583

```
560 Объявляет — static bool bDebugModeEnabled = true;
562 Если (bDebugModeEnabled != bEnabled)
564   Записывает в bDebugModeEnabled значение bEnabled
566   Объявляет — FProperty* TextRootProperty = FindFProperty<FProperty>(UText3DStaticMeshesRenderer::StaticClass(), GET_MEMBER_NAME_CHECKED(UText3DStaticMeshesRenderer, TextRoot));
567   Объявляет — FArrayProperty* CharacterMeshesProperty = FindFProperty<FArrayProperty>(UText3DStaticMeshesRenderer::StaticClass(), GET_MEMBER_NAME_CHECKED(UText3DStaticMeshesRenderer, CharacterMeshes));
572   Если (bEnabled)
574     Вызывает TextRootProperty->SetPropertyFlags(CPF_Edit)
575     Вызывает CharacterMeshesProperty->SetPropertyFlags(CPF_Edit)
577   Иначе
579     Вызывает TextRootProperty->ClearPropertyFlags(CPF_Edit)
580     Вызывает CharacterMeshesProperty->ClearPropertyFlags(CPF_Edit)
```

<a id="sym-911026"></a>

## UText3DStaticMeshesRenderer::GetGlyphCount

Plugins/VirtualProduction/Text3D/Source/Text3D/Private/Renderers/StaticMeshes/Text3DStaticMeshesRenderer.h, строка 31 · prototype

```
int32 UText3DStaticMeshesRenderer::GetGlyphCount()
```

[Разбор связанной реализации](symbols-0912.md#sym-911017)

Комментарий исходника

```
Gets the number of font glyphs that are currently used
```

<a id="sym-911027"></a>

## UText3DStaticMeshesRenderer::GetGlyphMeshComponent

Plugins/VirtualProduction/Text3D/Source/Text3D/Private/Renderers/StaticMeshes/Text3DStaticMeshesRenderer.h, строка 35 · prototype

```
UStaticMeshComponent * UText3DStaticMeshesRenderer::GetGlyphMeshComponent(int32 Index)
```

[Разбор связанной реализации](symbols-0912.md#sym-911018)

Комментарий исходника

```
Gets the StaticMeshComponent of a glyph
```

<a id="sym-911028"></a>

## UText3DStaticMeshesRenderer::GetGlyphMeshComponents

Plugins/VirtualProduction/Text3D/Source/Text3D/Private/Renderers/StaticMeshes/Text3DStaticMeshesRenderer.h, строка 39 · prototype

```
const TArray<UStaticMeshComponent * > & UText3DStaticMeshesRenderer::GetGlyphMeshComponents()
```

[Разбор связанной реализации](symbols-0912.md#sym-911019)

Комментарий исходника

```
Gets all the glyph meshes
```

<a id="sym-911029"></a>

## UText3DStaticMeshesRenderer::ConvertToStaticMesh

Plugins/VirtualProduction/Text3D/Source/Text3D/Private/Renderers/StaticMeshes/Text3DStaticMeshesRenderer.h, строка 44 · prototype

```
void UText3DStaticMeshesRenderer::ConvertToStaticMesh()
```

[Разбор связанной реализации](symbols-0912.md#sym-911020)

Комментарий исходника

```
Converts the text to a single static mesh, this is an heavy operation
```

<a id="sym-911030"></a>

## UText3DStaticMeshesRenderer::OnCreate

Plugins/VirtualProduction/Text3D/Source/Text3D/Private/Renderers/StaticMeshes/Text3DStaticMeshesRenderer.h, строка 49 · prototype

```
void UText3DStaticMeshesRenderer::OnCreate()
```

[Разбор связанной реализации](symbols-0911.md#sym-911000)

Комментарий исходника

```
~ Begin UText3DRendererBase
```

<a id="sym-911031"></a>

## UText3DStaticMeshesRenderer::OnUpdate

Plugins/VirtualProduction/Text3D/Source/Text3D/Private/Renderers/StaticMeshes/Text3DStaticMeshesRenderer.h, строка 50 · prototype

```
void UText3DStaticMeshesRenderer::OnUpdate(const UE::Text3D::Renderer::FUpdateParameters & InParameters)
```

[Разбор связанной реализации](symbols-0912.md#sym-911001)

<a id="sym-911032"></a>

## UText3DStaticMeshesRenderer::OnClear

Plugins/VirtualProduction/Text3D/Source/Text3D/Private/Renderers/StaticMeshes/Text3DStaticMeshesRenderer.h, строка 51 · prototype

```
void UText3DStaticMeshesRenderer::OnClear()
```

[Разбор связанной реализации](symbols-0912.md#sym-911008)

<a id="sym-911033"></a>

## UText3DStaticMeshesRenderer::OnDestroy

Plugins/VirtualProduction/Text3D/Source/Text3D/Private/Renderers/StaticMeshes/Text3DStaticMeshesRenderer.h, строка 52 · prototype

```
void UText3DStaticMeshesRenderer::OnDestroy()
```

[Разбор связанной реализации](symbols-0912.md#sym-911009)

<a id="sym-911034"></a>

## UText3DStaticMeshesRenderer::GetMeshType

Plugins/VirtualProduction/Text3D/Source/Text3D/Private/Renderers/StaticMeshes/Text3DStaticMeshesRenderer.h, строка 53 · prototype

```
EText3DMeshType UText3DStaticMeshesRenderer::GetMeshType() const
```

[Разбор связанной реализации](symbols-0912.md#sym-911010)

<a id="sym-911035"></a>

## UText3DStaticMeshesRenderer::GetFriendlyName

Plugins/VirtualProduction/Text3D/Source/Text3D/Private/Renderers/StaticMeshes/Text3DStaticMeshesRenderer.h, строка 54 · prototype

```
FName UText3DStaticMeshesRenderer::GetFriendlyName() const
```

[Разбор связанной реализации](symbols-0912.md#sym-911011)

<a id="sym-911036"></a>

## UText3DStaticMeshesRenderer::OnCalculateBounds

Plugins/VirtualProduction/Text3D/Source/Text3D/Private/Renderers/StaticMeshes/Text3DStaticMeshesRenderer.h, строка 55 · prototype

```
FBox UText3DStaticMeshesRenderer::OnCalculateBounds() const
```

[Разбор связанной реализации](symbols-0912.md#sym-911012)

<a id="sym-911037"></a>

## UText3DStaticMeshesRenderer::OnIterateManagedPrimitives

Plugins/VirtualProduction/Text3D/Source/Text3D/Private/Renderers/StaticMeshes/Text3DStaticMeshesRenderer.h, строка 56 · prototype

```
void UText3DStaticMeshesRenderer::OnIterateManagedPrimitives(TFunctionRef<void (TNotNull<const UPrimitiveComponent * >)> InFunc) const
```

[Разбор связанной реализации](symbols-0912.md#sym-911013)

<a id="sym-911038"></a>

## UText3DStaticMeshesRenderer::OnDebugModeEnabled

Plugins/VirtualProduction/Text3D/Source/Text3D/Private/Renderers/StaticMeshes/Text3DStaticMeshesRenderer.h, строка 58 · prototype

```
void UText3DStaticMeshesRenderer::OnDebugModeEnabled()
```

[Разбор связанной реализации](symbols-0912.md#sym-911021)

<a id="sym-911039"></a>

## UText3DStaticMeshesRenderer::OnDebugModeDisabled

Plugins/VirtualProduction/Text3D/Source/Text3D/Private/Renderers/StaticMeshes/Text3DStaticMeshesRenderer.h, строка 59 · prototype

```
void UText3DStaticMeshesRenderer::OnDebugModeDisabled()
```

[Разбор связанной реализации](symbols-0912.md#sym-911022)

<a id="sym-911040"></a>

## UText3DStaticMeshesRenderer::PostRename

Plugins/VirtualProduction/Text3D/Source/Text3D/Private/Renderers/StaticMeshes/Text3DStaticMeshesRenderer.h, строка 64 · prototype

```
void UText3DStaticMeshesRenderer::PostRename(UObject * InOldOuter,const FName InOldName)
```

[Разбор связанной реализации](symbols-0912.md#sym-911023)

Комментарий исходника

```
~ Begin UObject
```

<a id="sym-911041"></a>

## UText3DStaticMeshesRenderer::AllocateComponents

Plugins/VirtualProduction/Text3D/Source/Text3D/Private/Renderers/StaticMeshes/Text3DStaticMeshesRenderer.h, строка 67 · prototype

```
void UText3DStaticMeshesRenderer::AllocateComponents(int32 InNewCharacterCount)
```

[Разбор связанной реализации](symbols-0912.md#sym-911014)

<a id="sym-911042"></a>

## UText3DStaticMeshesRenderer::FindTemplate

Plugins/VirtualProduction/Text3D/Source/Text3D/Private/Renderers/StaticMeshes/Text3DStaticMeshesRenderer.h, строка 73 · prototype

```
UStaticMeshComponent * UText3DStaticMeshesRenderer::FindTemplate() const
```

[Разбор связанной реализации](symbols-0912.md#sym-911016)

Комментарий исходника

```
If UText3DProjectSettings::UseExistingCharactersAsTemplates is enabled, finds the first valid existing mesh component to use as template
Otherwise this returns null and new character meshes will be default allocated.
```

<a id="sym-911043"></a>

## UText3DStaticMeshesRenderer::SetDebugMode

Plugins/VirtualProduction/Text3D/Source/Text3D/Private/Renderers/StaticMeshes/Text3DStaticMeshesRenderer.h, строка 76 · prototype

```
void UText3DStaticMeshesRenderer::SetDebugMode(bool bEnabled)
```

[Разбор связанной реализации](symbols-0912.md#sym-911025)

<a id="sym-911044"></a>

## UText3DRendererBase::BindDebugDelegate

Plugins/VirtualProduction/Text3D/Source/Text3D/Private/Renderers/Text3DRendererBase.cpp, строка 20 · function

```
void UText3DRendererBase::BindDebugDelegate()
```

AST · строки 20–26

```
22 Если (UText3DProjectSettings* Text3DSettings = UText3DProjectSettings::GetMutable())
24   Вызывает Text3DSettings->OnSettingChanged().AddUObject(this, &UText3DRendererBase::OnTextSettingsChanged)
```

<a id="sym-911045"></a>

## UText3DRendererBase::UnbindDebugDelegate

Plugins/VirtualProduction/Text3D/Source/Text3D/Private/Renderers/Text3DRendererBase.cpp, строка 28 · function

```
void UText3DRendererBase::UnbindDebugDelegate()
```

AST · строки 28–34

```
30 Если (UText3DProjectSettings* Text3DSettings = UText3DProjectSettings::GetMutable())
32   Вызывает Text3DSettings->OnSettingChanged().RemoveAll(this)
```

<a id="sym-911046"></a>

## UText3DRendererBase::OnTextSettingsChanged

Plugins/VirtualProduction/Text3D/Source/Text3D/Private/Renderers/Text3DRendererBase.cpp, строка 36 · function

```
void UText3DRendererBase::OnTextSettingsChanged(UObject * InSettings,FPropertyChangedEvent & InEvent)
```

AST · строки 36–42

```
38 Если (InEvent.GetMemberPropertyName() == UText3DProjectSettings::GetDebugModePropertyName())
40   Вызывает OnDebugModeChanged()
```

<a id="sym-911047"></a>

## UText3DRendererBase::OnDebugModeChanged

Plugins/VirtualProduction/Text3D/Source/Text3D/Private/Renderers/Text3DRendererBase.cpp, строка 44 · function

```
void UText3DRendererBase::OnDebugModeChanged()
```

AST · строки 44–57

```
46 Если (const UText3DProjectSettings* TextSettings = UText3DProjectSettings::Get())
48   Если (TextSettings->GetDebugMode())
50     Вызывает OnDebugModeEnabled()
52   Иначе
54     Вызывает OnDebugModeDisabled()
```

<a id="sym-911048"></a>

## UText3DRendererBase::GetText3DComponent

Plugins/VirtualProduction/Text3D/Source/Text3D/Private/Renderers/Text3DRendererBase.cpp, строка 60 · function

```
UText3DComponent * UText3DRendererBase::GetText3DComponent() const
```

AST · строки 60–63

```
62 Возвращает GetTypedOuter<UText3DComponent>()
```

<a id="sym-911049"></a>

## UText3DRendererBase::RefreshBounds

Plugins/VirtualProduction/Text3D/Source/Text3D/Private/Renderers/Text3DRendererBase.cpp, строка 65 · function

```
void UText3DRendererBase::RefreshBounds()
```

AST · строки 65–68

```
67 Записывает в CachedBounds значение OnCalculateBounds()
```

<a id="sym-911050"></a>

## UText3DRendererBase::Create

Plugins/VirtualProduction/Text3D/Source/Text3D/Private/Renderers/Text3DRendererBase.cpp, строка 70 · function

```
void UText3DRendererBase::Create()
```

AST с фрагментами · строки 70–94

```
72 Если (bInitialized)
74   Завершает вызов без значения
77 Объявляет — const UText3DComponent* Text3DComponent = GetText3DComponent();
78 Если (!IsValid(Text3DComponent))
80   Завершает вызов без значения
83 Вызывает OnCreate()
85 Ветка препроцессора — #if WITH_EDITOR
86   Вызывает BindDebugDelegate()
87   Вызывает OnDebugModeChanged()
90 Записывает в bInitialized значение true
92 Объявляет — const AActor* Owner = Text3DComponent->GetOwner();
93 Вызывает UE_LOGF(LogText3D, Verbose, "%ls : Text3DRenderer %ls Created", !!Owner ? *Owner->GetActorNameOrLabel() : TEXT("Invalid owner"), *GetFriendlyName().ToString())
```

<a id="sym-911051"></a>

## UText3DRendererBase::Update

Plugins/VirtualProduction/Text3D/Source/Text3D/Private/Renderers/Text3DRendererBase.cpp, строка 96 · function

```
void UText3DRendererBase::Update(const UE::Text3D::Renderer::FUpdateParameters & InParameters)
```

AST · строки 96–106

```
98 Если (bInitialized)
100   Объявляет — const UE::Text3D::FText3DBuildContext BuildContext(InParameters);
102   Вызывает UE::Text3D::BroadcastPreRendererUpdate(BuildContext)
103   Вызывает OnUpdate(InParameters)
104   Вызывает UE::Text3D::BroadcastPostRendererUpdate(BuildContext)
```

<a id="sym-911052"></a>

## UText3DRendererBase::Clear

Plugins/VirtualProduction/Text3D/Source/Text3D/Private/Renderers/Text3DRendererBase.cpp, строка 108 · function

```
void UText3DRendererBase::Clear()
```

AST с фрагментами · строки 108–126

```
110 Если (!bInitialized)
112   Завершает вызов без значения
115 Объявляет — const UText3DComponent* Text3DComponent = GetText3DComponent();
116 Если (!Text3DComponent)
118   Завершает вызов без значения
121 Вызывает OnClear()
122 Вызывает CachedBounds.Reset()
124 Объявляет — const AActor* Owner = Text3DComponent->GetOwner();
125 Вызывает UE_LOGF(LogText3D, Verbose, "%ls : Text3DRenderer %ls Cleared", !!Owner ? *Owner->GetActorNameOrLabel() : TEXT("Invalid owner"), *GetFriendlyName().ToString())
```

<a id="sym-911053"></a>

## UText3DRendererBase::Destroy

Plugins/VirtualProduction/Text3D/Source/Text3D/Private/Renderers/Text3DRendererBase.cpp, строка 128 · function

```
void UText3DRendererBase::Destroy()
```

AST с фрагментами · строки 128–152

```
130 Если (!bInitialized)
132   Завершает вызов без значения
135 Объявляет — const UText3DComponent* Text3DComponent = GetText3DComponent();
136 Если (!Text3DComponent)
138   Завершает вызов без значения
141 Вызывает OnDestroy()
142 Вызывает CachedBounds.Reset()
144 Ветка препроцессора — #if WITH_EDITOR
145   Вызывает UnbindDebugDelegate()
148 Записывает в bInitialized значение false
150 Объявляет — const AActor* Owner = Text3DComponent->GetOwner();
151 Вызывает UE_LOGF(LogText3D, Verbose, "%ls : Text3DRenderer %ls Destroyed", !!Owner ? *Owner->GetActorNameOrLabel() : TEXT("Invalid owner"), *GetFriendlyName().ToString())
```

<a id="sym-911054"></a>

## UText3DRendererBase::GetBounds

Plugins/VirtualProduction/Text3D/Source/Text3D/Private/Renderers/Text3DRendererBase.cpp, строка 154 · function

```
FBox UText3DRendererBase::GetBounds() const
```

AST · строки 154–162

```
156 Если (!CachedBounds.IsSet())
158   Возвращает FBox(ForceInitToZero)
161 Возвращает CachedBounds.GetValue()
```

<a id="sym-911055"></a>

## UText3DRendererBase::IterateManagedPrimitives

Plugins/VirtualProduction/Text3D/Source/Text3D/Private/Renderers/Text3DRendererBase.cpp, строка 164 · function

```
void UText3DRendererBase::IterateManagedPrimitives(TFunctionRef<void (TNotNull<const UPrimitiveComponent * >)> InFunc) const
```

Передаёт управление OnIterateManagedPrimitives с аргументами InFunc. Сам вызов записан как отдельная инструкция.

AST · строки 164–167

```
166 Вызывает OnIterateManagedPrimitives(InFunc)
```

<a id="sym-911056"></a>

## UText3DProjectSettings::Get

Plugins/VirtualProduction/Text3D/Source/Text3D/Private/Settings/Text3DProjectSettings.cpp, строка 40 · function

```
const UText3DProjectSettings * UText3DProjectSettings::Get()
```

AST · строки 40–43

```
42 Возвращает GetDefault<UText3DProjectSettings>()
```

<a id="sym-911057"></a>

## UText3DProjectSettings::GetMutable

Plugins/VirtualProduction/Text3D/Source/Text3D/Private/Settings/Text3DProjectSettings.cpp, строка 45 · function

```
UText3DProjectSettings * UText3DProjectSettings::GetMutable()
```

AST · строки 45–48

```
47 Возвращает GetMutableDefault<UText3DProjectSettings>()
```

<a id="sym-911058"></a>

## UText3DProjectSettings::GetDefaultMaterial

Plugins/VirtualProduction/Text3D/Source/Text3D/Private/Settings/Text3DProjectSettings.cpp, строка 50 · function

```
UMaterial * UText3DProjectSettings::GetDefaultMaterial() const
```

Возвращает результат DefaultMaterial.LoadSynchronous без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 50–53

```
52 Возвращает DefaultMaterial.LoadSynchronous()
```

<a id="sym-911059"></a>

## UText3DProjectSettings::GetDefaultStyleSet

Plugins/VirtualProduction/Text3D/Source/Text3D/Private/Settings/Text3DProjectSettings.cpp, строка 55 · function

```
UText3DStyleSet * UText3DProjectSettings::GetDefaultStyleSet() const
```

Возвращает результат DefaultStyleSet.LoadSynchronous без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 55–58

```
57 Возвращает DefaultStyleSet.LoadSynchronous()
```

<a id="sym-911060"></a>

## UText3DProjectSettings::GetFallbackFont

Plugins/VirtualProduction/Text3D/Source/Text3D/Private/Settings/Text3DProjectSettings.cpp, строка 60 · function

```
UFont * UText3DProjectSettings::GetFallbackFont() const
```

Возвращает результат FallbackFont.LoadSynchronous без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 60–63

```
62 Возвращает FallbackFont.LoadSynchronous()
```

<a id="sym-911061"></a>

## UText3DProjectSettings::GetFallbackFontFace

Plugins/VirtualProduction/Text3D/Source/Text3D/Private/Settings/Text3DProjectSettings.cpp, строка 65 · function

```
UFontFace * UText3DProjectSettings::GetFallbackFontFace() const
```

Возвращает результат FallbackFontFace.LoadSynchronous без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 65–68

```
67 Возвращает FallbackFontFace.LoadSynchronous()
```

<a id="sym-911062"></a>

## UText3DProjectSettings::GetFontDirectory

Plugins/VirtualProduction/Text3D/Source/Text3D/Private/Settings/Text3DProjectSettings.cpp, строка 70 · function

```
const FString & UText3DProjectSettings::GetFontDirectory() const
```

Границы Ctags · строки 70–73

```
72 Возвращает FontDirectory
```

<a id="sym-911063"></a>

## UText3DProjectSettings::GetBaseMaterial

Plugins/VirtualProduction/Text3D/Source/Text3D/Private/Settings/Text3DProjectSettings.cpp, строка 75 · function

```
UMaterial * UText3DProjectSettings::GetBaseMaterial(const FText3DMaterialKey & InKey) const
```

AST · строки 75–83

```
77 Если (const TSoftObjectPtr<UMaterial>* BaseMaterial = BaseMaterials.Find(InKey))
79   Возвращает BaseMaterial->LoadSynchronous()
82 Возвращает nullptr
```

<a id="sym-911064"></a>

## UText3DProjectSettings::SetScheduleFontFaceGlyphCleanup

Plugins/VirtualProduction/Text3D/Source/Text3D/Private/Settings/Text3DProjectSettings.cpp, строка 85 · function

```
void UText3DProjectSettings::SetScheduleFontFaceGlyphCleanup(bool bInEnabled)
```

AST · строки 85–87

```
86 Пустое тело функции.
```

<a id="sym-911065"></a>

## UText3DProjectSettings::GetScheduleFontFaceGlyphCleanup

Plugins/VirtualProduction/Text3D/Source/Text3D/Private/Settings/Text3DProjectSettings.cpp, строка 89 · function

```
bool UText3DProjectSettings::GetScheduleFontFaceGlyphCleanup() const
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 89–92

```
91 Возвращает false
```

<a id="sym-911066"></a>

## UText3DProjectSettings::SetFontFaceGlyphCleanupPeriod

Plugins/VirtualProduction/Text3D/Source/Text3D/Private/Settings/Text3DProjectSettings.cpp, строка 94 · function

```
void UText3DProjectSettings::SetFontFaceGlyphCleanupPeriod(float InValue)
```

AST · строки 94–96

```
95 Пустое тело функции.
```

<a id="sym-911067"></a>

## UText3DProjectSettings::GetFontFaceGlyphCleanupPeriod

Plugins/VirtualProduction/Text3D/Source/Text3D/Private/Settings/Text3DProjectSettings.cpp, строка 98 · function

```
float UText3DProjectSettings::GetFontFaceGlyphCleanupPeriod() const
```

AST · строки 98–101

```
100 Возвращает 0.f
```

<a id="sym-911068"></a>

## UText3DProjectSettings::SetFontFaceGlyphCleanupDelay

Plugins/VirtualProduction/Text3D/Source/Text3D/Private/Settings/Text3DProjectSettings.cpp, строка 103 · function

```
void UText3DProjectSettings::SetFontFaceGlyphCleanupDelay(float InDelay)
```

Выполняет присваивание FontFaceGlyphCleanupDelay из InDelay. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 103–106

```
105 Записывает в FontFaceGlyphCleanupDelay значение InDelay
```

<a id="sym-911069"></a>

## UText3DProjectSettings::UText3DProjectSettings

Plugins/VirtualProduction/Text3D/Source/Text3D/Private/Settings/Text3DProjectSettings.cpp, строка 108 · function

```
UText3DProjectSettings::UText3DProjectSettings()
```

AST · строки 108–141

```
109 Инициализирует — : ForceDisableTextCollision(false)
112 Записывает в CategoryName значение TEXT("Text3D")
113 Записывает в SectionName значение TEXT("Text3D")
116 Записывает в DefaultMaterial значение TSoftObjectPtr<UMaterial>(FSoftObjectPath(TEXT("/Engine/BasicShapes/BasicShapeMaterial.BasicShapeMaterial")))
119 Записывает в FallbackFont значение TSoftObjectPtr<UFont>(FSoftObjectPath(TEXT("/Engine/EngineFonts/Roboto.Roboto")))
120 Записывает в FallbackFontFace значение TSoftObjectPtr<UFontFace>(FSoftObjectPath(TEXT("/Engine/EngineFonts/Faces/DroidSansFallback.DroidSansFallback")))
121 Записывает в FontDirectory значение TEXT("/Game/SystemFonts/")
124 Объявляет — constexpr bool bIsMaterialUnlit = true;
127 Вызывает AddMaterial(FText3DMaterialKey(EText3DMaterialBlendMode::Opaque, !bIsMaterialUnlit) , TSoftObjectPtr<UMaterial>(FSoftObjectPath(TEXT("/Text3D/Materials/M_Text3DOpaqueLit.M_Text3DOpaqueLit"))))
131 Вызывает AddMaterial(FText3DMaterialKey(EText3DMaterialBlendMode::Opaque, bIsMaterialUnlit) , TSoftObjectPtr<UMaterial>(FSoftObjectPath(TEXT("/Text3D/Materials/M_Text3DOpaqueUnlit.M_Text3DOpaqueUnlit"))))
135 Вызывает AddMaterial(FText3DMaterialKey(EText3DMaterialBlendMode::Translucent, !bIsMaterialUnlit) , TSoftObjectPtr<UMaterial>(FSoftObjectPath(TEXT("/Text3D/Materials/M_Text3DTranslucentLit.M_Text3DTranslucentLit"))))
139 Вызывает AddMaterial(FText3DMaterialKey(EText3DMaterialBlendMode::Translucent, bIsMaterialUnlit) , TSoftObjectPtr<UMaterial>(FSoftObjectPath(TEXT("/Text3D/Materials/M_Text3DTranslucentUnlit.M_Text3DTranslucentUnlit"))))
```

<a id="sym-911070"></a>

## UText3DProjectSettings::PostInitProperties

Plugins/VirtualProduction/Text3D/Source/Text3D/Private/Settings/Text3DProjectSettings.cpp, строка 143 · function

```
void UText3DProjectSettings::PostInitProperties()
```

AST · строки 143–147

```
145 Вызывает Super::PostInitProperties()
146 Вызывает ForceDisableTextCollision.store(bForceDisableTextCollision, std::memory_order_relaxed)
```

<a id="sym-911071"></a>

## UText3DProjectSettings::AddMaterial

Plugins/VirtualProduction/Text3D/Source/Text3D/Private/Settings/Text3DProjectSettings.cpp, строка 149 · function

```
void UText3DProjectSettings::AddMaterial(FText3DMaterialKey && InKey,TSoftObjectPtr<UMaterial> && InMaterial)
```

Передаёт управление BaseMaterials.Emplace с аргументами InKey, InMaterial. Сам вызов записан как отдельная инструкция.

AST · строки 149–152

```
151 Вызывает BaseMaterials.Emplace(InKey, InMaterial)
```

<a id="sym-911072"></a>

## UText3DProjectSettings::PostEditChangeProperty

Plugins/VirtualProduction/Text3D/Source/Text3D/Private/Settings/Text3DProjectSettings.cpp, строка 155 · function

```
void UText3DProjectSettings::PostEditChangeProperty(struct FPropertyChangedEvent & InChangeEvent)
```

AST · строки 155–185

```
157 Вызывает Super::PostEditChangeProperty(InChangeEvent)
159 Объявляет — static const TSet<FName> PropertyNames { GET_MEMBER_NAME_CHECKED(UText3DProjectSettings, DefaultMaterial), GET_MEMBER_NAME_CHECKED(UText3DProjectSettings, FallbackFont), GET_MEMBER_NAME_CHECKED(UText3DProjectSettings, FallbackFontFace), GET_MEMBER_NAME_CHECKED(UText3DProjectSettings, FontDirectory), GET_MEMBER_NAME_CHECKED(UText3DProjectSettings, FavoriteFonts), GET_MEMBER_NAME_CHECKED(UText3DProjectSettings, bShowOnlyMonospaced), GET_MEMBER_NAME_CHECKED(UText3DProjectSettings, bShowOnlyBold), GET_MEMBER_NAME_CHECKED(UText3DProjectSettings, bShowOnlyItalic), GET_MEMBER_NAME_CHECKED(UText3DProjectSettings, bDebugMode), GET_MEMBER_NAME_CHECKED(UText3DProjectSettings, FontFaceGlyphCleanupDelay), GET_MEMBER_NAME_CHECKED(UText3DProjectSettings, bUseExistingCharactersAsTemplates), };
174 Объявляет — const FName MemberName = InChangeEvent.GetMemberPropertyName();
176 Если (MemberName == GET_MEMBER_NAME_CHECKED(UText3DProjectSettings, bForceDisableTextCollision))
178   Вызывает ForceDisableTextCollision.store(bForceDisableTextCollision, std::memory_order_relaxed)
179   Вызывает Save()
181 Иначе
181   Если (PropertyNames.Contains(MemberName))
183     Вызывает Save()
```

<a id="sym-911073"></a>

## UText3DProjectSettings::GetFavoriteFonts

Plugins/VirtualProduction/Text3D/Source/Text3D/Private/Settings/Text3DProjectSettings.cpp, строка 187 · function

```
TConstArrayView<FString> UText3DProjectSettings::GetFavoriteFonts() const
```

AST · строки 187–190

```
189 Возвращает FavoriteFonts
```

<a id="sym-911074"></a>

## UText3DProjectSettings::GetShowOnlyMonospaced

Plugins/VirtualProduction/Text3D/Source/Text3D/Private/Settings/Text3DProjectSettings.cpp, строка 192 · function

```
bool UText3DProjectSettings::GetShowOnlyMonospaced() const
```

AST · строки 192–195

```
194 Возвращает bShowOnlyMonospaced
```

<a id="sym-911075"></a>

## UText3DProjectSettings::GetShowOnlyBold

Plugins/VirtualProduction/Text3D/Source/Text3D/Private/Settings/Text3DProjectSettings.cpp, строка 197 · function

```
bool UText3DProjectSettings::GetShowOnlyBold() const
```

AST · строки 197–200

```
199 Возвращает bShowOnlyBold
```

<a id="sym-911076"></a>

## UText3DProjectSettings::GetShowOnlyItalic

Plugins/VirtualProduction/Text3D/Source/Text3D/Private/Settings/Text3DProjectSettings.cpp, строка 202 · function

```
bool UText3DProjectSettings::GetShowOnlyItalic() const
```

AST · строки 202–205

```
204 Возвращает bShowOnlyItalic
```

<a id="sym-911077"></a>

## UText3DProjectSettings::AddFavoriteFont

Plugins/VirtualProduction/Text3D/Source/Text3D/Private/Settings/Text3DProjectSettings.cpp, строка 207 · function

```
void UText3DProjectSettings::AddFavoriteFont(const FString & InFontName)
```

AST · строки 207–213

```
209 Если (FavoriteFonts.AddUnique(InFontName) == FavoriteFonts.Num() - 1)
211   Вызывает Save()
```

<a id="sym-911078"></a>

## UText3DProjectSettings::RemoveFavoriteFont

Plugins/VirtualProduction/Text3D/Source/Text3D/Private/Settings/Text3DProjectSettings.cpp, строка 215 · function

```
void UText3DProjectSettings::RemoveFavoriteFont(const FString & InFontName)
```

AST · строки 215–221

```
217 Если (FavoriteFonts.Remove(InFontName) > 0)
219   Вызывает Save()
```

<a id="sym-911079"></a>

## UText3DProjectSettings::SetShowOnlyMonospaced

Plugins/VirtualProduction/Text3D/Source/Text3D/Private/Settings/Text3DProjectSettings.cpp, строка 223 · function

```
void UText3DProjectSettings::SetShowOnlyMonospaced(bool bInShowOnlyMonospaced)
```

AST · строки 223–230

```
225 Если (bShowOnlyMonospaced != bInShowOnlyMonospaced)
227   Записывает в bShowOnlyMonospaced значение bInShowOnlyMonospaced
228   Вызывает Save()
```

<a id="sym-911080"></a>

## UText3DProjectSettings::SetShowOnlyBold

Plugins/VirtualProduction/Text3D/Source/Text3D/Private/Settings/Text3DProjectSettings.cpp, строка 232 · function

```
void UText3DProjectSettings::SetShowOnlyBold(bool bInShowOnlyBold)
```

AST · строки 232–239

```
234 Если (bShowOnlyBold != bInShowOnlyBold)
236   Записывает в bShowOnlyBold значение bInShowOnlyBold
237   Вызывает Save()
```

<a id="sym-911081"></a>

## UText3DProjectSettings::SetShowOnlyItalic

Plugins/VirtualProduction/Text3D/Source/Text3D/Private/Settings/Text3DProjectSettings.cpp, строка 241 · function

```
void UText3DProjectSettings::SetShowOnlyItalic(bool bInShowOnlyItalic)
```

AST · строки 241–248

```
243 Если (bShowOnlyItalic != bInShowOnlyItalic)
245   Записывает в bShowOnlyItalic значение bInShowOnlyItalic
246   Вызывает Save()
```

<a id="sym-911082"></a>

## UText3DProjectSettings::GetDebugModePropertyName

Plugins/VirtualProduction/Text3D/Source/Text3D/Private/Settings/Text3DProjectSettings.cpp, строка 250 · function

```
FName UText3DProjectSettings::GetDebugModePropertyName()
```

Возвращает результат GET_MEMBER_NAME_CHECKED с аргументами UText3DProjectSettings, bDebugMode. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 250–253

```
252 Возвращает GET_MEMBER_NAME_CHECKED(UText3DProjectSettings, bDebugMode)
```

<a id="sym-911083"></a>

## UText3DProjectSettings::GetDefaultMaterialPropertyName

Plugins/VirtualProduction/Text3D/Source/Text3D/Private/Settings/Text3DProjectSettings.cpp, строка 255 · function

```
FName UText3DProjectSettings::GetDefaultMaterialPropertyName()
```

Возвращает результат GET_MEMBER_NAME_CHECKED с аргументами UText3DProjectSettings, DefaultMaterial. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 255–258

```
257 Возвращает GET_MEMBER_NAME_CHECKED(UText3DProjectSettings, DefaultMaterial)
```

<a id="sym-911084"></a>

## UText3DProjectSettings::GetDebugMode

Plugins/VirtualProduction/Text3D/Source/Text3D/Private/Settings/Text3DProjectSettings.cpp, строка 260 · function

```
bool UText3DProjectSettings::GetDebugMode() const
```

AST · строки 260–263

```
262 Возвращает bDebugMode
```

<a id="sym-911085"></a>

## UText3DProjectSettings::ShouldForceDisableTextCollision

Plugins/VirtualProduction/Text3D/Source/Text3D/Private/Settings/Text3DProjectSettings.cpp, строка 266 · function

```
bool UText3DProjectSettings::ShouldForceDisableTextCollision() const
```

Возвращает результат ForceDisableTextCollision.load с аргументами std::memory_order_relaxed. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 266–269

```
268 Возвращает ForceDisableTextCollision.load(std::memory_order_relaxed)
```

<a id="sym-911086"></a>

## UText3DProjectSettings::OpenEditorSettingsWindow

Plugins/VirtualProduction/Text3D/Source/Text3D/Private/Settings/Text3DProjectSettings.cpp, строка 272 · function

```
void UText3DProjectSettings::OpenEditorSettingsWindow() const
```

AST · строки 272–278

```
274 Если (ISettingsModule* SettingsModule = FModuleManager::GetModulePtr<ISettingsModule>(TEXT("Settings")))
276   Вызывает SettingsModule->ShowViewer(GetContainerName(), GetCategoryName(), GetSectionName())
```

<a id="sym-911087"></a>

## UText3DProjectSettings::Save

Plugins/VirtualProduction/Text3D/Source/Text3D/Private/Settings/Text3DProjectSettings.cpp, строка 280 · function

```
void UText3DProjectSettings::Save()
```

AST · строки 280–286

```
282 Вызывает SaveConfig()
284 Объявляет — FPropertyChangedEvent Event(nullptr);
285 Вызывает SettingsChangedDelegate.Broadcast(this, Event)
```

<a id="sym-911088"></a>

## UText3DStyleBase::PostEditChangeProperty

Plugins/VirtualProduction/Text3D/Source/Text3D/Private/Styles/Text3DStyleBase.cpp, строка 12 · function

```
void UText3DStyleBase::PostEditChangeProperty(FPropertyChangedEvent & InPropertyChangedEvent)
```

AST · строки 12–32

```
14 Вызывает Super::PostEditChangeProperty(InPropertyChangedEvent)
16 Объявляет — const FName MemberProperty = InPropertyChangedEvent.GetMemberPropertyName();
18 Если (MemberProperty == GET_MEMBER_NAME_CHECKED(UText3DStyleBase, Font))
20   Вызывает OnFontChanged()
22 Иначе
22   Если (MemberProperty == GET_MEMBER_NAME_CHECKED(UText3DStyleBase, StyleName) || MemberProperty == GET_MEMBER_NAME_CHECKED(UText3DStyleBase, bOverrideFont) || MemberProperty == GET_MEMBER_NAME_CHECKED(UText3DStyleBase, FontTypeface) || MemberProperty == GET_MEMBER_NAME_CHECKED(UText3DStyleBase, bOverrideFontSize) || MemberProperty == GET_MEMBER_NAME_CHECKED(UText3DStyleBase, FontSize) || MemberProperty == GET_MEMBER_NAME_CHECKED(UText3DStyleBase, bOverrideFrontColor) || MemberProperty == GET_MEMBER_NAME_CHECKED(UText3DStyleBase, FrontColor))
30     Вызывает OnStylePropertiesChanged()
```

<a id="sym-911089"></a>

## UText3DStyleBase::UText3DStyleBase

Plugins/VirtualProduction/Text3D/Source/Text3D/Private/Styles/Text3DStyleBase.cpp, строка 35 · function

```
UText3DStyleBase::UText3DStyleBase()
```

AST · строки 35–42

```
37 Если (const UText3DProjectSettings* Text3DSettings = UText3DProjectSettings::Get())
39   Записывает в Font значение Text3DSettings->GetFallbackFont()
40   Вызывает OnFontChanged()
```

<a id="sym-911090"></a>

## UText3DStyleBase::SetStyleName

Plugins/VirtualProduction/Text3D/Source/Text3D/Private/Styles/Text3DStyleBase.cpp, строка 44 · function

```
void UText3DStyleBase::SetStyleName(FName InName)
```

AST · строки 44–53

```
46 Если (InName == StyleName)
48   Завершает вызов без значения
51 Записывает в StyleName значение InName
52 Вызывает OnStylePropertiesChanged()
```

<a id="sym-911091"></a>

## UText3DStyleBase::SetOverrideFont

Plugins/VirtualProduction/Text3D/Source/Text3D/Private/Styles/Text3DStyleBase.cpp, строка 55 · function

```
void UText3DStyleBase::SetOverrideFont(bool bInOverride)
```

AST · строки 55–64

```
57 Если (bOverrideFont == bInOverride)
59   Завершает вызов без значения
62 Записывает в bOverrideFont значение bInOverride
63 Вызывает OnStylePropertiesChanged()
```

<a id="sym-911092"></a>

## UText3DStyleBase::SetFont

Plugins/VirtualProduction/Text3D/Source/Text3D/Private/Styles/Text3DStyleBase.cpp, строка 66 · function

```
void UText3DStyleBase::SetFont(UFont * InFont)
```

AST · строки 66–75

```
68 Если (InFont == Font)
70   Завершает вызов без значения
73 Записывает в Font значение InFont
74 Вызывает OnFontChanged()
```

<a id="sym-911093"></a>

## UText3DStyleBase::SetFontTypeface

Plugins/VirtualProduction/Text3D/Source/Text3D/Private/Styles/Text3DStyleBase.cpp, строка 77 · function

```
void UText3DStyleBase::SetFontTypeface(FName InTypeface)
```

AST · строки 77–91

```
79 Если (InTypeface == FontTypeface)
81   Завершает вызов без значения
84 Если (!GetTypefaceNames().Contains(InTypeface))
86   Завершает вызов без значения
89 Записывает в FontTypeface значение InTypeface
90 Вызывает OnStylePropertiesChanged()
```

<a id="sym-911094"></a>

## UText3DStyleBase::SetOverrideFontSize

Plugins/VirtualProduction/Text3D/Source/Text3D/Private/Styles/Text3DStyleBase.cpp, строка 93 · function

```
void UText3DStyleBase::SetOverrideFontSize(bool bInOverride)
```

AST · строки 93–102

```
95 Если (bOverrideFontSize == bInOverride)
97   Завершает вызов без значения
100 Записывает в bOverrideFontSize значение bInOverride
101 Вызывает OnStylePropertiesChanged()
```

<a id="sym-911095"></a>

## UText3DStyleBase::SetFontSize

Plugins/VirtualProduction/Text3D/Source/Text3D/Private/Styles/Text3DStyleBase.cpp, строка 104 · function

```
void UText3DStyleBase::SetFontSize(float InSize)
```

AST · строки 104–114

```
106 Записывает в InSize значение FMath::Max(InSize, 0.1f)
107 Если (FMath::IsNearlyEqual(FontSize, InSize))
109   Завершает вызов без значения
112 Записывает в FontSize значение InSize
113 Вызывает OnStylePropertiesChanged()
```

<a id="sym-911096"></a>

## UText3DStyleBase::SetOverrideFrontColor

Plugins/VirtualProduction/Text3D/Source/Text3D/Private/Styles/Text3DStyleBase.cpp, строка 116 · function

```
void UText3DStyleBase::SetOverrideFrontColor(bool bInOverride)
```

AST · строки 116–125

```
118 Если (bOverrideFrontColor == bInOverride)
120   Завершает вызов без значения
123 Записывает в bOverrideFrontColor значение bInOverride
124 Вызывает OnStylePropertiesChanged()
```

<a id="sym-911097"></a>

## UText3DStyleBase::SetFrontColor

Plugins/VirtualProduction/Text3D/Source/Text3D/Private/Styles/Text3DStyleBase.cpp, строка 127 · function

```
void UText3DStyleBase::SetFrontColor(FLinearColor InColor)
```

AST · строки 127–136

```
129 Если (FrontColor.Equals(InColor))
131   Завершает вызов без значения
134 Записывает в FrontColor значение InColor
135 Вызывает OnStylePropertiesChanged()
```

<a id="sym-911098"></a>

## UText3DStyleBase::ConfigureStyle

Plugins/VirtualProduction/Text3D/Source/Text3D/Private/Styles/Text3DStyleBase.cpp, строка 138 · function

```
void UText3DStyleBase::ConfigureStyle(FTextBlockStyle & OutStyle) const
```

AST · строки 138–158

```
140 Если (bOverrideFont)
142   Объявляет — FSlateFontInfo FontInfo(Font, OutStyle.Font.Size);
143   Записывает в FontInfo.CompositeFont значение Font && Font->GetCompositeFont() ? MakeShared<FCompositeFont>(*Font->GetCompositeFont()) : FStyleDefaults::GetFontInfo().CompositeFont
144   Записывает в FontInfo.TypefaceFontName значение FontTypeface
145   Записывает в FontInfo.FontFallback значение EFontFallback::FF_NoFallback
146   Вызывает OutStyle.SetFont(FontInfo)
149 Если (bOverrideFontSize)
151   Вызывает OutStyle.SetFontSize(FontSize)
154 Если (bOverrideFrontColor)
156   Вызывает OutStyle.SetColorAndOpacity(FrontColor)
```

<a id="sym-911099"></a>

## UText3DStyleBase::OnStylePropertiesChanged

Plugins/VirtualProduction/Text3D/Source/Text3D/Private/Styles/Text3DStyleBase.cpp, строка 160 · function

```
void UText3DStyleBase::OnStylePropertiesChanged()
```

AST · строки 160–173

```
162 Если (!StyleName.IsNone())
164   Если (UText3DComponent* Text3DComponent = GetTypedOuter<UText3DComponent>())
166     Вызывает Text3DComponent->RequestUpdate(EText3DRendererFlags::All)
168   Иначе
168     Если (UText3DStyleSet* StyleSet = GetTypedOuter<UText3DStyleSet>())
170       Вызывает StyleSet->OnStyleSetPropertiesChanged()
```

<a id="sym-911100"></a>

## UText3DStyleBase::OnFontChanged

Plugins/VirtualProduction/Text3D/Source/Text3D/Private/Styles/Text3DStyleBase.cpp, строка 175 · function

```
void UText3DStyleBase::OnFontChanged()
```

AST · строки 175–183

```
177 Объявляет — const TArray<FName> Typefaces = GetTypefaceNames();
178 Если (!Typefaces.Contains(FontTypeface) && !Typefaces.IsEmpty())
180   Записывает в FontTypeface значение Typefaces[0]
182 Вызывает OnStylePropertiesChanged()
```

<a id="sym-911101"></a>

## UText3DStyleBase::GetTypefaceNames

Plugins/VirtualProduction/Text3D/Source/Text3D/Private/Styles/Text3DStyleBase.cpp, строка 185 · function

```
TArray<FName> UText3DStyleBase::GetTypefaceNames() const
```

AST · строки 185–198

```
187 Объявляет — TArray<FName> TypefaceNames;
189 Если (Font)
191   Перебор — for (const FTypefaceEntry& TypeFaceFont : GetAvailableTypefaces())
193     Вызывает TypefaceNames.Add(TypeFaceFont.Name)
197 Возвращает TypefaceNames
```

<a id="sym-911102"></a>

## UText3DStyleBase::GetAvailableTypefaces

Plugins/VirtualProduction/Text3D/Source/Text3D/Private/Styles/Text3DStyleBase.cpp, строка 200 · function

```
TArrayView<const FTypefaceEntry> UText3DStyleBase::GetAvailableTypefaces() const
```

AST · строки 200–211

```
202 Если (Font)
204   Если (const FCompositeFont* CompositeFont = Font->GetCompositeFont())
206     Возвращает CompositeFont->DefaultTypeface.Fonts
210 Возвращает {}
```

<a id="sym-911103"></a>

## UText3DStyleSet::PostEditChangeProperty

Plugins/VirtualProduction/Text3D/Source/Text3D/Private/Styles/Text3DStyleSet.cpp, строка 8 · function

```
void UText3DStyleSet::PostEditChangeProperty(FPropertyChangedEvent & InPropertyChangedEvent)
```

AST · строки 8–18

```
10 Вызывает Super::PostEditChangeProperty(InPropertyChangedEvent)
12 Объявляет — const FName MemberName = InPropertyChangedEvent.GetMemberPropertyName();
14 Если (MemberName == GET_MEMBER_NAME_CHECKED(UText3DStyleSet, Styles))
16   Вызывает OnStyleSetPropertiesChanged()
```

<a id="sym-911104"></a>

## UText3DStyleSet::OnStyleSetPropertiesChanged

Plugins/VirtualProduction/Text3D/Source/Text3D/Private/Styles/Text3DStyleSet.cpp, строка 21 · function

```
void UText3DStyleSet::OnStyleSetPropertiesChanged()
```

Передаёт управление OnStyleSetUpdatedDelegate.Broadcast с аргументами this. Сам вызов записан как отдельная инструкция.

AST · строки 21–24

```
23 Вызывает OnStyleSetUpdatedDelegate.Broadcast(this)
```

<a id="sym-911105"></a>

## UE::Text3D::Private::GetSceneViewExtension

Plugins/VirtualProduction/Text3D/Source/Text3D/Private/Subsystems/Text3DBuildSystem.cpp, строка 40 · function

```
TSharedRef<FText3DSceneViewExtension> UE::Text3D::Private::GetSceneViewExtension()
```

AST · строки 40–50

```
42 Объявляет — static TWeakPtr<FText3DSceneViewExtension> SceneViewExtensionWeak;
43 Объявляет — TSharedPtr<FText3DSceneViewExtension> SceneViewExtension = SceneViewExtensionWeak.Pin();
44 Если (!SceneViewExtension.IsValid())
46   Записывает в SceneViewExtension значение FSceneViewExtensions::NewExtension<FText3DSceneViewExtension>()
47   Записывает в SceneViewExtensionWeak значение SceneViewExtension
49 Возвращает SceneViewExtension.ToSharedRef()
```

<a id="sym-911106"></a>

## UText3DBuildSystem::UText3DBuildSystem

Plugins/VirtualProduction/Text3D/Source/Text3D/Private/Subsystems/Text3DBuildSystem.cpp, строка 54 · function

```
UText3DBuildSystem::UText3DBuildSystem()
```

AST · строки 54–57

```
55 Инициализирует — : FTickableGameObject(ETickableTickType::Never)
56 Пустое тело функции.
```

<a id="sym-911107"></a>

## UText3DBuildSystem::Get

Plugins/VirtualProduction/Text3D/Source/Text3D/Private/Subsystems/Text3DBuildSystem.cpp, строка 59 · function

```
UText3DBuildSystem * UText3DBuildSystem::Get(TNotNull<const UText3DComponent * > InComponent)
```

AST · строки 59–66

```
61 Если (const UWorld* const World = InComponent->GetWorld())
63   Возвращает World->GetSubsystem<UText3DBuildSystem>()
65 Возвращает nullptr
```

<a id="sym-911108"></a>

## UText3DBuildSystem::RequestTextBuild

Plugins/VirtualProduction/Text3D/Source/Text3D/Private/Subsystems/Text3DBuildSystem.cpp, строка 68 · function

```
void UText3DBuildSystem::RequestTextBuild(TNotNull<UText3DComponent * > InComponent,EText3DRendererFlags InFlags,bool bInImmediateUpdate)
```

AST · строки 68–170

```
70 Если (InFlags == EText3DRendererFlags::None)
72   Завершает вызов без значения
78 Объявляет — const bool bUseBlockingBuild = bInImmediateUpdate || InComponent->GetUseBlockingBuild();
80 Объявляет — UE::Text3D::FScopedLog ScopedLog;
81 Вызывает UE_LOGF(LogText3D, VeryVerbose, "%lsRequesting %ls text build for component '%ls'. Flags %0.2d" , ScopedLog.GetLogPrefix() , bUseBlockingBuild ? TEXT("BLOCKING") : TEXT("incremental") , *InComponent->GetReadableName() , static_cast<int32>(InFlags))
88 Объявляет — auto IsBuilderRelevant = [InComponent](const UE::Text3D::FTextBuilder& InBuilder)->bool { return InBuilder.GetComponent() == InComponent && !InBuilder.IsComplete(); };
95 Объявляет — auto AreBuilderFlagsCompatible = [InFlags, bInImmediateUpdate](const UE::Text3D::FTextBuilder& InBuilder)->bool { return !bInImmediateUpdate || InBuilder.GetFlags() == InFlags; };
102 Объявляет — UE::Text3D::FTextBuilder* Builder = nullptr;
103 Перебор — for (UE::Text3D::FTextBuilder& CandidateBuilder : TextBuilders)
105   Если (IsBuilderRelevant(CandidateBuilder))
111     Если (EnumHasAllFlags(InFlags, CandidateBuilder.GetFlags()))
113       Вызывает UE_LOGF(LogText3D, VeryVerbose, "%lsCanceling active builder '%ls'. A newer build request was made." , UE::Text3D::FScopedLog().GetLogPrefix() , *CandidateBuilder.GetDebugName())
116       Вызывает CandidateBuilder.CancelBuild()
117       Переходит к следующей итерации — continue;
120     Если (AreBuilderFlagsCompatible(CandidateBuilder) && EnumHasAllFlags(CandidateBuilder.GetFlags(), InFlags))
122       Вызывает UE_LOGF(LogText3D, VeryVerbose, "%lsFound candidate active builder '%ls'." , UE::Text3D::FScopedLog().GetLogPrefix() , *CandidateBuilder.GetDebugName())
125       Записывает в Builder значение &CandidateBuilder
126       Выходит из ближайшего цикла или switch — break;
132 Если (!Builder)
134   Перебор — for (UE::Text3D::FTextBuilder& CandidateBuilder : QueuedBuilders)
136     Если (IsBuilderRelevant(CandidateBuilder) && AreBuilderFlagsCompatible(CandidateBuilder))
138       Вызывает UE_LOGF(LogText3D, VeryVerbose, "%lsFound candidate queued builder '%ls'." , UE::Text3D::FScopedLog().GetLogPrefix() , *CandidateBuilder.GetDebugName())
141       Записывает в Builder значение &CandidateBuilder
142       Выходит из ближайшего цикла или switch — break;
147 Если (!Builder)
149   Записывает в Builder значение &QueuedBuilders.Emplace_GetRef(InComponent)
150   Вызывает UE_LOGF(LogText3D, VeryVerbose, "%lsNo candidate text builder was found. Queueing a new builder '%ls'" , UE::Text3D::FScopedLog().GetLogPrefix() , *Builder->GetDebugName())
155 Вызывает Builder->PrepareFlags(InFlags)
156 Вызывает Builder->SetUseBlockingBuild(bUseBlockingBuild)
158 Вызывает ConditionallyRegisterDelegates()
159 Вызывает SetTickableTickType(ETickableTickType::Always)
161 Если (bInImmediateUpdate)
163   Объявляет — const uint64 StartCycles = FPlatformTime::Cycles64();
164   Вызывает Builder->BlockingBuild()
165   Объявляет — const uint64 EndCycles = FPlatformTime::Cycles64();
168   Обновляет BudgetDeficit операцией += с (EndCycles - StartCycles)
```

<a id="sym-911109"></a>

## UText3DBuildSystem::RequestTextBuild::__anon533f59660102

Plugins/VirtualProduction/Text3D/Source/Text3D/Private/Subsystems/Text3DBuildSystem.cpp, строка 90 · function

```
bool UText3DBuildSystem::RequestTextBuild::__anon533f59660102(const UE::Text3D::FTextBuilder& InBuilder)
```

Лямбда AST · строки 90–92

```
89 Захват лямбды — [InComponent]
91 Возвращает InBuilder.GetComponent() == InComponent && !InBuilder.IsComplete()
```

<a id="sym-911110"></a>

## UText3DBuildSystem::RequestTextBuild::__anon533f59660202

Plugins/VirtualProduction/Text3D/Source/Text3D/Private/Subsystems/Text3DBuildSystem.cpp, строка 97 · function

```
bool UText3DBuildSystem::RequestTextBuild::__anon533f59660202(const UE::Text3D::FTextBuilder& InBuilder)
```

Лямбда AST · строки 97–99

```
96 Захват лямбды — [InFlags, bInImmediateUpdate]
98 Возвращает !bInImmediateUpdate || InBuilder.GetFlags() == InFlags
```

<a id="sym-911111"></a>

## UText3DBuildSystem::RemoveTextBuild

Plugins/VirtualProduction/Text3D/Source/Text3D/Private/Subsystems/Text3DBuildSystem.cpp, строка 172 · function

```
int32 UText3DBuildSystem::RemoveTextBuild(TNotNull<UText3DComponent * > InComponent)
```

AST · строки 172–186

```
174 Объявляет — auto IsMatchingComponent = [InComponent](const UE::Text3D::FTextBuilder& InTextBuilder) { return InTextBuilder.GetComponent() == InComponent; };
180 Объявляет — int32 RemovedCount = 0;
181 Обновляет RemovedCount операцией += с QueuedBuilders.RemoveAll(IsMatchingComponent)
182 Обновляет RemovedCount операцией += с TextBuilders.RemoveAll(IsMatchingComponent)
184 Вызывает UE_CLOGF(RemovedCount > 0, LogText3D, Verbose, "Removed '%ls' from %d builders", *InComponent->GetReadableName(), RemovedCount)
185 Возвращает RemovedCount
```

<a id="sym-911112"></a>

## UText3DBuildSystem::RemoveTextBuild::__anon533f59660302

Plugins/VirtualProduction/Text3D/Source/Text3D/Private/Subsystems/Text3DBuildSystem.cpp, строка 176 · function

```
UText3DBuildSystem::RemoveTextBuild::__anon533f59660302(const UE::Text3D::FTextBuilder& InTextBuilder)
```

Лямбда AST · строки 176–178

```
175 Захват лямбды — [InComponent]
177 Возвращает InTextBuilder.GetComponent() == InComponent
```

<a id="sym-911113"></a>

## UText3DBuildSystem::IncrementalTextBuild

Plugins/VirtualProduction/Text3D/Source/Text3D/Private/Subsystems/Text3DBuildSystem.cpp, строка 188 · function

```
void UText3DBuildSystem::IncrementalTextBuild()
```

AST с фрагментами · строки 188–286

```
190 Объявляет — using namespace UE::Text3D;
192 Вызывает TRACE_CPUPROFILER_EVENT_SCOPE(UText3DWorldSubsystem::TextIncrementalUpdate)
195 Если (!BeginFrameCycles.IsSet())
197   Завершает вызов без значения
200 Операция — ON_SCOPE_EXIT { // Invalidate the gotten frame cycles BeginFrameCycles.Reset(); }
206 Объявляет — UE::Text3D::FScopedLog ScopedLog;
207 Вызывает UE_LOGF(LogText3D, VeryVerbose, "%lsPerforming incremental Text3D build...", ScopedLog.GetLogPrefix())
209 Вызывает TextBuilders.Append(MoveTemp(QueuedBuilders))
210 Вызывает QueuedBuilders.Reset()
213 Вызывает TextBuilders.RemoveAll( [](const UE::Text3D::FTextBuilder& InBuilder) { UE_CLOGF(InBuilder.IsComplete(), LogText3D, VeryVerbose, "%lsRemoving finished builder '%ls'" , UE::Text3D::FScopedLog().GetLogPrefix() , *InBuilder.GetDebugName()); return InBuilder.IsComplete(); })
222 Если (!IsBuildingText())
224   Вызывает UE_LOGF(LogText3D, VeryVerbose, "%lsIncremental Text3D build finished. No more build jobs left.", UE::Text3D::FScopedLog().GetLogPrefix())
225   Вызывает TextBuilders.Empty()
226   Вызывает QueuedBuilders.Empty()
227   Вызывает SetTickableTickType(ETickableTickType::Never)
228   Завершает вызов без значения
231 Объявляет — UText3DEngineSubsystem* const TextSubsystem = UText3DEngineSubsystem::Get();
232 Если (!ensure(TextSubsystem))
234   Завершает вызов без значения
237 Объявляет — const uint64 CurrentCycles = FPlatformTime::Cycles64();
239 Объявляет — UE::Text3D::FTextBuilder::FUpdateParams Params;
240 Если (UE::Text3D::Private::CVarEnableBuildTimeBudget.GetValueOnGameThread())
242   Записывает в Params.BudgetEnd значение CurrentCycles + FPlatformTime::SecondsToCycles64(UE::Text3D::Private::CVarBuildTimeBudget.GetValueOnGameThread())
243   Если (*Params.BudgetEnd <= BudgetDeficit)
245     Записывает в *Params.BudgetEnd значение CurrentCycles
247   Иначе
249     Обновляет *Params.BudgetEnd операцией -= с BudgetDeficit
252 Записывает в BudgetDeficit значение 0
254 Записывает в Params.MaxStarvedFrames значение Private::CVarStarveFrameLimit.GetValueOnGameThread()
255 Записывает в Params.TempMaxUpdatePhase значение EBuildPhase::PrepareExtensions
257 Объявляет — const int32 GlyphMeshBuildCount = TextSubsystem->GetQueuedGlyphMeshBuildCount();
261 Перебор — for (UE::Text3D::FTextBuilder& Builder : TextBuilders)
263   Вызывает Builder.Update(Params)
266 Вызывает Params.TempMaxUpdatePhase.Reset()
269 Если (GlyphMeshBuildCount != TextSubsystem->GetQueuedGlyphMeshBuildCount() && Params.BudgetEnd.IsSet())
272   Объявляет — const double BuildBudgetPct = FMath::SafeDivide(static_cast<double>(FPlatformTime::Cycles64() - CurrentCycles), static_cast<double>(*Params.BudgetEnd - CurrentCycles));
273   Если (BuildBudgetPct >= Private::CVarBuildGlyphBudgetThreshold.GetValueOnGameThread())
275     Завершает вызов без значения
279 Вызывает TextSubsystem->ProcessBuildGlyphMeshes()
282 Перебор — for (UE::Text3D::FTextBuilder& Builder : TextBuilders)
284   Вызывает Builder.Update(Params)
```

<a id="sym-911114"></a>

## UText3DBuildSystem::IncrementalTextBuild::__anon533f59660402

Plugins/VirtualProduction/Text3D/Source/Text3D/Private/Subsystems/Text3DBuildSystem.cpp, строка 215 · function

```
UText3DBuildSystem::IncrementalTextBuild::__anon533f59660402(const UE::Text3D::FTextBuilder& InBuilder)
```

Лямбда AST · строки 215–220

```
214 Захват лямбды — []
216 Вызывает UE_CLOGF(InBuilder.IsComplete(), LogText3D, VeryVerbose, "%lsRemoving finished builder '%ls'" , UE::Text3D::FScopedLog().GetLogPrefix() , *InBuilder.GetDebugName())
219 Возвращает InBuilder.IsComplete()
```

<a id="sym-911115"></a>

## UText3DBuildSystem::BlockBuildTexts

Plugins/VirtualProduction/Text3D/Source/Text3D/Private/Subsystems/Text3DBuildSystem.cpp, строка 288 · function

```
void UText3DBuildSystem::BlockBuildTexts()
```

AST · строки 288–295

```
290 Вызывает TextBuilders.Append(MoveTemp(QueuedBuilders))
291 Вызывает QueuedBuilders.Empty()
293 Вызывает Algo::ForEach(TextBuilders, &UE::Text3D::FTextBuilder::BlockingBuild)
294 Вызывает TextBuilders.Empty()
```

<a id="sym-911116"></a>

## UText3DBuildSystem::IsBuildingText

Plugins/VirtualProduction/Text3D/Source/Text3D/Private/Subsystems/Text3DBuildSystem.cpp, строка 297 · function

```
bool UText3DBuildSystem::IsBuildingText() const
```

AST · строки 297–315

```
299 Если (!QueuedBuilders.IsEmpty() || !TextBuilders.IsEmpty())
301   Возвращает true
306 Объявляет — const UWorld* const World = GetWorld();
307 Перебор — for (const ULevel* Level : World->GetLevels())
309   Если (Level && !Level->bAreComponentsCurrentlyRegistered)
311     Возвращает true
314 Возвращает false
```

<a id="sym-911117"></a>

## UText3DBuildSystem::Initialize

Plugins/VirtualProduction/Text3D/Source/Text3D/Private/Subsystems/Text3DBuildSystem.cpp, строка 317 · function

```
void UText3DBuildSystem::Initialize(FSubsystemCollectionBase & InCollection)
```

AST · строки 317–335

```
319 Вызывает Super::Initialize(InCollection)
321 Записывает в SceneViewExtension значение UE::Text3D::Private::GetSceneViewExtension()
323 Ветка препроцессора — #if WITH_EDITOR
324   Вызывает FCoreUObjectDelegates::OnObjectsReplaced.AddWeakLambda(this, [this](const TMap<UObject*, UObject*>& InReplacementMap) { auto ReplaceObjects = [&InReplacementMap](UE::Text3D::FTextBuilder& InBuilder) { InBuilder.OnObjectsReplaced(InReplacementMap); }; Algo::ForEach(QueuedBuilders, ReplaceObjects); Algo::ForEach(TextBuilders, ReplaceObjects); })
```

<a id="sym-911118"></a>

## UText3DBuildSystem::Initialize::__anon533f59660502

Plugins/VirtualProduction/Text3D/Source/Text3D/Private/Subsystems/Text3DBuildSystem.cpp, строка 326 · function

```
UText3DBuildSystem::Initialize::__anon533f59660502(const TMap<UObject*, UObject*>& InReplacementMap)
```

Лямбда AST · строки 326–333

```
325 Захват лямбды — [this]
327 Объявляет — auto ReplaceObjects = [&InReplacementMap](UE::Text3D::FTextBuilder& InBuilder) { InBuilder.OnObjectsReplaced(InReplacementMap); };
331 Вызывает Algo::ForEach(QueuedBuilders, ReplaceObjects)
332 Вызывает Algo::ForEach(TextBuilders, ReplaceObjects)
```

<a id="sym-911119"></a>

## UText3DBuildSystem::Initialize::__anon533f59660502::__anon533f59660602

Plugins/VirtualProduction/Text3D/Source/Text3D/Private/Subsystems/Text3DBuildSystem.cpp, строка 328 · function

```
UText3DBuildSystem::Initialize::__anon533f59660502::__anon533f59660602(UE::Text3D::FTextBuilder& InBuilder)
```

Лямбда AST · строки 328–330

```
327 Захват лямбды — [&InReplacementMap]
329 Вызывает InBuilder.OnObjectsReplaced(InReplacementMap)
```

<a id="sym-911120"></a>

## UText3DBuildSystem::Deinitialize

Plugins/VirtualProduction/Text3D/Source/Text3D/Private/Subsystems/Text3DBuildSystem.cpp, строка 337 · function

```
void UText3DBuildSystem::Deinitialize()
```

AST · строки 337–345

```
339 Вызывает Super::Deinitialize()
340 Ветка препроцессора — #if WITH_EDITOR
341   Вызывает FCoreUObjectDelegates::OnObjectsReplaced.RemoveAll(this)
343 Вызывает UnregisterDelegates()
344 Вызывает SceneViewExtension.Reset()
```

<a id="sym-911121"></a>

## UText3DBuildSystem::DoesSupportWorldType

Plugins/VirtualProduction/Text3D/Source/Text3D/Private/Subsystems/Text3DBuildSystem.cpp, строка 347 · function

```
bool UText3DBuildSystem::DoesSupportWorldType(const EWorldType::Type InWorldType) const
```

Результат определяет оператор != для левого операнда InWorldType и правого операнда EWorldType::None.

AST · строки 347–350

```
349 Возвращает InWorldType != EWorldType::None
```

<a id="sym-911122"></a>

## UText3DBuildSystem::IsTickableInEditor

Plugins/VirtualProduction/Text3D/Source/Text3D/Private/Subsystems/Text3DBuildSystem.cpp, строка 352 · function

```
bool UText3DBuildSystem::IsTickableInEditor() const
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 352–355

```
354 Возвращает true
```

<a id="sym-911123"></a>

## UText3DBuildSystem::Tick

Plugins/VirtualProduction/Text3D/Source/Text3D/Private/Subsystems/Text3DBuildSystem.cpp, строка 357 · function

```
void UText3DBuildSystem::Tick(float InDeltaTime)
```

Передаёт управление IncrementalTextBuild без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 357–360

```
359 Вызывает IncrementalTextBuild()
```

<a id="sym-911124"></a>

## UText3DBuildSystem::GetStatId

Plugins/VirtualProduction/Text3D/Source/Text3D/Private/Subsystems/Text3DBuildSystem.cpp, строка 362 · function

```
TStatId UText3DBuildSystem::GetStatId() const
```

Передаёт управление RETURN_QUICK_DECLARE_CYCLE_STAT с аргументами UText3DBuildSystem, STATGROUP_Tickables. Сам вызов записан как отдельная инструкция.

AST · строки 362–365

```
364 Вызывает RETURN_QUICK_DECLARE_CYCLE_STAT(UText3DBuildSystem, STATGROUP_Tickables)
```

<a id="sym-911125"></a>

## UText3DBuildSystem::IsBuildInProgress

Plugins/VirtualProduction/Text3D/Source/Text3D/Private/Subsystems/Text3DBuildSystem.cpp, строка 367 · function

```
bool UText3DBuildSystem::IsBuildInProgress() const
```

Возвращает результат IsBuildingText без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 367–370

```
369 Возвращает IsBuildingText()
```

<a id="sym-911126"></a>

## UText3DBuildSystem::FlushBuilds

Plugins/VirtualProduction/Text3D/Source/Text3D/Private/Subsystems/Text3DBuildSystem.cpp, строка 372 · function

```
void UText3DBuildSystem::FlushBuilds()
```

Передаёт управление BlockBuildTexts без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 372–375

```
374 Вызывает BlockBuildTexts()
```

<a id="sym-911127"></a>

## UText3DBuildSystem::HidePrimitivesBeingBuilt

Plugins/VirtualProduction/Text3D/Source/Text3D/Private/Subsystems/Text3DBuildSystem.cpp, строка 377 · function

```
void UText3DBuildSystem::HidePrimitivesBeingBuilt(FSceneView & InSceneView) const
```

AST · строки 377–404

```
379 Объявляет — auto AddPendingBuildItem = [&InSceneView](const UE::Text3D::FTextBuilder& InBuilder) { // Only consider builders that are building geometry and during or past the renderer update stage. const bool bBuildingGeometryInProgress = EnumHasAnyFlags(InBuilder.GetFlags(), EText3DRendererFlags::Geometry) && InBuilder.GetPhase() >= UE::Text3D::EBuildPhase::RendererUpdate; if (!bBuildingGeometryInProgress) { return; } if (const UText3DComponent* const Component = InBuilder.GetComponent()) { if (const UText3DRendererBase* const TextRenderer = Component->GetTextRenderer()) { TextRenderer->IterateManagedPrimitives( [&InSceneView](TNotNull<const UPrimitiveComponent*> InComponent) { InSceneView.HiddenPrimitives.Add(InComponent->GetPrimitiveSceneId()); }); } } };
402 Вызывает Algo::ForEach(QueuedBuilders, AddPendingBuildItem)
403 Вызывает Algo::ForEach(TextBuilders, AddPendingBuildItem)
```

<a id="sym-911128"></a>

## UText3DBuildSystem::HidePrimitivesBeingBuilt::__anon533f59660702

Plugins/VirtualProduction/Text3D/Source/Text3D/Private/Subsystems/Text3DBuildSystem.cpp, строка 381 · function

```
UText3DBuildSystem::HidePrimitivesBeingBuilt::__anon533f59660702(const UE::Text3D::FTextBuilder& InBuilder)
```

Лямбда AST · строки 381–401

```
380 Захват лямбды — [&InSceneView]
383 Объявляет — const bool bBuildingGeometryInProgress = EnumHasAnyFlags(InBuilder.GetFlags(), EText3DRendererFlags::Geometry) && InBuilder.GetPhase() >= UE::Text3D::EBuildPhase::RendererUpdate;
386 Если (!bBuildingGeometryInProgress)
388   Завершает вызов без значения
390 Если (const UText3DComponent* const Component = InBuilder.GetComponent())
392   Если (const UText3DRendererBase* const TextRenderer = Component->GetTextRenderer())
394     Вызывает TextRenderer->IterateManagedPrimitives( [&InSceneView](TNotNull<const UPrimitiveComponent*> InComponent) { InSceneView.HiddenPrimitives.Add(InComponent->GetPrimitiveSceneId()); })
```

<a id="sym-911129"></a>

## UText3DBuildSystem::HidePrimitivesBeingBuilt::__anon533f59660702::__anon533f59660802

Plugins/VirtualProduction/Text3D/Source/Text3D/Private/Subsystems/Text3DBuildSystem.cpp, строка 396 · function

```
UText3DBuildSystem::HidePrimitivesBeingBuilt::__anon533f59660702::__anon533f59660802(TNotNull<const UPrimitiveComponent*> InComponent)
```

Лямбда AST · строки 396–398

```
395 Захват лямбды — [&InSceneView]
397 Вызывает InSceneView.HiddenPrimitives.Add(InComponent->GetPrimitiveSceneId())
```

<a id="sym-911130"></a>

## UText3DBuildSystem::ConditionallyRegisterDelegates

Plugins/VirtualProduction/Text3D/Source/Text3D/Private/Subsystems/Text3DBuildSystem.cpp, строка 406 · function

```
void UText3DBuildSystem::ConditionallyRegisterDelegates()
```

AST · строки 406–415

```
408 Если (!BeginFrameHandle.IsValid())
410   Записывает в BeginFrameHandle значение FCoreDelegates::OnBeginFrame.AddWeakLambda(this, [this] { BeginFrameCycles = FPlatformTime::Cycles64(); })
```

<a id="sym-911131"></a>

## UText3DBuildSystem::ConditionallyRegisterDelegates::__anon533f59660902

Plugins/VirtualProduction/Text3D/Source/Text3D/Private/Subsystems/Text3DBuildSystem.cpp, строка 411 · function

```
UText3DBuildSystem::ConditionallyRegisterDelegates::__anon533f59660902
```

Лямбда AST · строки 411–413

```
410 Захват лямбды — [this]
412 Записывает в BeginFrameCycles значение FPlatformTime::Cycles64()
```

<a id="sym-911132"></a>

## UText3DBuildSystem::UnregisterDelegates

Plugins/VirtualProduction/Text3D/Source/Text3D/Private/Subsystems/Text3DBuildSystem.cpp, строка 417 · function

```
void UText3DBuildSystem::UnregisterDelegates()
```

AST · строки 417–421

```
419 Вызывает FCoreDelegates::OnBeginFrame.Remove(BeginFrameHandle)
420 Вызывает BeginFrameHandle.Reset()
```

<a id="sym-911133"></a>

## UText3DBuildSystem::UText3DBuildSystem

Plugins/VirtualProduction/Text3D/Source/Text3D/Private/Subsystems/Text3DBuildSystem.h, строка 29 · prototype

```
UText3DBuildSystem::UText3DBuildSystem()
```

[Разбор связанной реализации](symbols-0912.md#sym-911106)

<a id="sym-911134"></a>

## UText3DBuildSystem::Get

Plugins/VirtualProduction/Text3D/Source/Text3D/Private/Subsystems/Text3DBuildSystem.h, строка 31 · prototype

```
UText3DBuildSystem * UText3DBuildSystem::Get(TNotNull<const UText3DComponent * > InComponent)
```

[Разбор связанной реализации](symbols-0912.md#sym-911107)

<a id="sym-911135"></a>

## UText3DBuildSystem::RequestTextBuild

Plugins/VirtualProduction/Text3D/Source/Text3D/Private/Subsystems/Text3DBuildSystem.h, строка 39 · prototype

```
void UText3DBuildSystem::RequestTextBuild(TNotNull<UText3DComponent * > InComponent,EText3DRendererFlags InFlags,bool bInBlockingBuild)
```

[Разбор связанной реализации](symbols-0912.md#sym-911108)

Комментарий исходника

```
Adds the text component to the queue of builders 
@param InComponent the component to request build for
@param InFlags the renderer flags for the build
@param bInBlockingBuild whether the build should be blocking (immediate) or incremental (deferred, across multiple frames)
```

<a id="sym-911136"></a>

## UText3DBuildSystem::RemoveTextBuild

Plugins/VirtualProduction/Text3D/Source/Text3D/Private/Subsystems/Text3DBuildSystem.h, строка 42 · prototype

```
int32 UText3DBuildSystem::RemoveTextBuild(TNotNull<UText3DComponent * > InComponent)
```

[Разбор связанной реализации](symbols-0912.md#sym-911111)

Комментарий исходника

```
Removes the builders that relate to the given component
```

<a id="sym-911137"></a>

## UText3DBuildSystem::IncrementalTextBuild

Plugins/VirtualProduction/Text3D/Source/Text3D/Private/Subsystems/Text3DBuildSystem.h, строка 45 · prototype

```
void UText3DBuildSystem::IncrementalTextBuild()
```

[Разбор связанной реализации](symbols-0912.md#sym-911113)

Комментарий исходника

```
Called on tick to process builders and call IncrementalBuild on them
```

<a id="sym-911138"></a>

## UText3DBuildSystem::BlockBuildTexts

Plugins/VirtualProduction/Text3D/Source/Text3D/Private/Subsystems/Text3DBuildSystem.h, строка 52 · prototype

```
void UText3DBuildSystem::BlockBuildTexts()
```

[Разбор связанной реализации](symbols-0912.md#sym-911115)

Комментарий исходника

```
Executes any remaining text builds with no time budget. 
Warning: This can cause a hitch and should only be used when the result is needed immediately regardless of hitch.
```

<a id="sym-911139"></a>

## UText3DBuildSystem::IsBuildingText

Plugins/VirtualProduction/Text3D/Source/Text3D/Private/Subsystems/Text3DBuildSystem.h, строка 56 · prototype

```
bool UText3DBuildSystem::IsBuildingText() const
```

[Разбор связанной реализации](symbols-0912.md#sym-911116)

Комментарий исходника

```
Returns true if there are Text3D components being built
```

<a id="sym-911140"></a>

## UText3DBuildSystem::Initialize

Plugins/VirtualProduction/Text3D/Source/Text3D/Private/Subsystems/Text3DBuildSystem.h, строка 60 · prototype

```
void UText3DBuildSystem::Initialize(FSubsystemCollectionBase & InCollection)
```

[Разбор связанной реализации](symbols-0912.md#sym-911117)

Комментарий исходника

```
~ Begin USubsystem
```

<a id="sym-911141"></a>

## UText3DBuildSystem::Deinitialize

Plugins/VirtualProduction/Text3D/Source/Text3D/Private/Subsystems/Text3DBuildSystem.h, строка 61 · prototype

```
void UText3DBuildSystem::Deinitialize()
```

[Разбор связанной реализации](symbols-0912.md#sym-911120)

<a id="sym-911142"></a>

## UText3DBuildSystem::DoesSupportWorldType

Plugins/VirtualProduction/Text3D/Source/Text3D/Private/Subsystems/Text3DBuildSystem.h, строка 65 · prototype

```
bool UText3DBuildSystem::DoesSupportWorldType(const EWorldType::Type InWorldType) const
```

[Разбор связанной реализации](symbols-0912.md#sym-911121)

Комментарий исходника

```
~ Begin UWorldSubsystem
```

<a id="sym-911143"></a>

## UText3DBuildSystem::IsTickableInEditor

Plugins/VirtualProduction/Text3D/Source/Text3D/Private/Subsystems/Text3DBuildSystem.h, строка 69 · prototype

```
bool UText3DBuildSystem::IsTickableInEditor() const
```

[Разбор связанной реализации](symbols-0912.md#sym-911122)

Комментарий исходника

```
~ Begin FTickableGameObject
```

<a id="sym-911144"></a>

## UText3DBuildSystem::Tick

Plugins/VirtualProduction/Text3D/Source/Text3D/Private/Subsystems/Text3DBuildSystem.h, строка 70 · prototype

```
void UText3DBuildSystem::Tick(float InDeltaTime)
```

[Разбор связанной реализации](symbols-0912.md#sym-911123)

<a id="sym-911145"></a>

## UText3DBuildSystem::GetStatId

Plugins/VirtualProduction/Text3D/Source/Text3D/Private/Subsystems/Text3DBuildSystem.h, строка 71 · prototype

```
TStatId UText3DBuildSystem::GetStatId() const
```

[Разбор связанной реализации](symbols-0912.md#sym-911124)

<a id="sym-911146"></a>

## UText3DBuildSystem::IsBuildInProgress

Plugins/VirtualProduction/Text3D/Source/Text3D/Private/Subsystems/Text3DBuildSystem.h, строка 75 · prototype

```
bool UText3DBuildSystem::IsBuildInProgress() const
```

[Разбор связанной реализации](symbols-0912.md#sym-911125)

Комментарий исходника

```
~ Begin IText3DBuildSystemInterface
```

<a id="sym-911147"></a>

## UText3DBuildSystem::FlushBuilds

Plugins/VirtualProduction/Text3D/Source/Text3D/Private/Subsystems/Text3DBuildSystem.h, строка 76 · prototype

```
void UText3DBuildSystem::FlushBuilds()
```

[Разбор связанной реализации](symbols-0912.md#sym-911126)

<a id="sym-911148"></a>

## UText3DBuildSystem::HidePrimitivesBeingBuilt

Plugins/VirtualProduction/Text3D/Source/Text3D/Private/Subsystems/Text3DBuildSystem.h, строка 77 · prototype

```
void UText3DBuildSystem::HidePrimitivesBeingBuilt(FSceneView & InSceneView) const
```

[Разбор связанной реализации](symbols-0912.md#sym-911127)

<a id="sym-911149"></a>

## UText3DBuildSystem::ConditionallyRegisterDelegates

Plugins/VirtualProduction/Text3D/Source/Text3D/Private/Subsystems/Text3DBuildSystem.h, строка 82 · prototype

```
void UText3DBuildSystem::ConditionallyRegisterDelegates()
```

[Разбор связанной реализации](symbols-0912.md#sym-911130)

Комментарий исходника

```
Registers the build delegates only if they haven't been registered yet
```

<a id="sym-911150"></a>

## UText3DBuildSystem::UnregisterDelegates

Plugins/VirtualProduction/Text3D/Source/Text3D/Private/Subsystems/Text3DBuildSystem.h, строка 85 · prototype

```
void UText3DBuildSystem::UnregisterDelegates()
```

[Разбор связанной реализации](symbols-0912.md#sym-911132)

Комментарий исходника

```
Unregisters the build delegates
```

<a id="sym-911151"></a>

## UText3DEngineSubsystem::Get

Plugins/VirtualProduction/Text3D/Source/Text3D/Private/Subsystems/Text3DEngineSubsystem.cpp, строка 44 · function

```
UText3DEngineSubsystem * UText3DEngineSubsystem::Get()
```

AST · строки 44–52

```
46 Если (GEngine)
48   Возвращает GEngine->GetEngineSubsystem<UText3DEngineSubsystem>()
51 Возвращает nullptr
```

<a id="sym-911152"></a>

## UText3DEngineSubsystem::Initialize

Plugins/VirtualProduction/Text3D/Source/Text3D/Private/Subsystems/Text3DEngineSubsystem.cpp, строка 54 · function

```
void UText3DEngineSubsystem::Initialize(FSubsystemCollectionBase & InCollection)
```

AST · строки 54–65

```
56 Вызывает Super::Initialize(InCollection)
58 Если (UText3DProjectSettings* Text3DSettings = UText3DProjectSettings::GetMutable())
60   Ветка препроцессора — #if WITH_EDITOR
61     Вызывает Text3DSettings->OnSettingChanged().AddUObject(this, &UText3DEngineSubsystem::OnText3DSettingsChanged)
63   Вызывает UpdateDefaultMaterial()
```

<a id="sym-911153"></a>

## UText3DEngineSubsystem::Deinitialize

Plugins/VirtualProduction/Text3D/Source/Text3D/Private/Subsystems/Text3DEngineSubsystem.cpp, строка 67 · function

```
void UText3DEngineSubsystem::Deinitialize()
```

AST · строки 67–78

```
69 Вызывает Super::Deinitialize()
70 Вызывает ClearCache()
72 Ветка препроцессора — #if WITH_EDITOR
73   Если (UText3DProjectSettings* Text3DSettings = UText3DProjectSettings::GetMutable())
75     Вызывает Text3DSettings->OnSettingChanged().RemoveAll(this)
```

<a id="sym-911154"></a>

## UText3DEngineSubsystem::Exec_Dev

Plugins/VirtualProduction/Text3D/Source/Text3D/Private/Subsystems/Text3DEngineSubsystem.cpp, строка 80 · function

```
bool UText3DEngineSubsystem::Exec_Dev(UWorld * InWorld,const TCHAR * InCmd,FOutputDevice & InAr)
```

AST · строки 80–126

```
82 Если (HasAllFlags(RF_ClassDefaultObject))
84   Возвращает false
87 Если (FParse::Command(&InCmd, TEXT("text3d")))
89   Если (FParse::Command(&InCmd, TEXT("cache")))
91     Если (FParse::Command(&InCmd, TEXT("show")))
93       Вызывает PrintCache()
94       Возвращает true
97     Если (FParse::Command(&InCmd, TEXT("cleanup")))
99       Если (bGlyphMeshBuildInProgress)
101         Вызывает UE_LOGF(LogText3D, Warning, "Cleanup failed. Text3D Engine Subsystem is currently building glyph meshes.")
103       Иначе
105         Вызывает CleanupCache(0)
107       Возвращает true
110     Если (FParse::Command(&InCmd, TEXT("clear")))
112       Если (bGlyphMeshBuildInProgress)
114         Вызывает UE_LOGF(LogText3D, Warning, "Clear cache failed. Text3D Engine Subsystem is currently building glyph meshes.")
116       Иначе
118         Вызывает ClearCache()
120       Возвращает true
125 Возвращает false
```

<a id="sym-911155"></a>

## UText3DEngineSubsystem::OnText3DSettingsChanged

Plugins/VirtualProduction/Text3D/Source/Text3D/Private/Subsystems/Text3DEngineSubsystem.cpp, строка 129 · function

```
void UText3DEngineSubsystem::OnText3DSettingsChanged(UObject * InObject,FPropertyChangedEvent & InPropertyChangedEvent)
```

AST · строки 129–135

```
131 Если (InPropertyChangedEvent.GetMemberPropertyName() == UText3DProjectSettings::GetDefaultMaterialPropertyName())
133   Вызывает UpdateDefaultMaterial()
```

<a id="sym-911156"></a>

## UText3DEngineSubsystem::UpdateDefaultMaterial

Plugins/VirtualProduction/Text3D/Source/Text3D/Private/Subsystems/Text3DEngineSubsystem.cpp, строка 138 · function

```
void UText3DEngineSubsystem::UpdateDefaultMaterial()
```

AST · строки 138–144

```
140 Если (const UText3DProjectSettings* Text3DSettings = UText3DProjectSettings::Get())
142   Записывает в CachedDefaultMaterial значение Text3DSettings->GetDefaultMaterial()
```

<a id="sym-911157"></a>

## UText3DEngineSubsystem::ScheduleCacheCleanup

Plugins/VirtualProduction/Text3D/Source/Text3D/Private/Subsystems/Text3DEngineSubsystem.cpp, строка 146 · function

```
void UText3DEngineSubsystem::ScheduleCacheCleanup()
```

AST · строки 146–169

```
149 Если (CacheCleanupDelegate.IsValid())
151   Завершает вызов без значения
154 Объявляет — const UText3DProjectSettings* const TextSettings = UText3DProjectSettings::Get();
155 Объявляет — const float CleanupDelay = TextSettings ? TextSettings->GetFontFaceGlyphCleanupDelay() : 5.f;
157 Вызывает UE_LOGF(LogText3D, Verbose, "Text3D Engine Subsystem cache cleanup requested.")
160 Если (CleanupDelay <= UE_SMALL_NUMBER && !bGlyphMeshBuildInProgress)
162   Вызывает CleanupCache(0.f)
164 Иначе
166   Записывает в CacheCleanupDelegate значение FTSTicker::GetCoreTicker() .AddTicker(FTickerDelegate::CreateUObject(this, &UText3DEngineSubsystem::CleanupCache), CleanupDelay)
```

<a id="sym-911158"></a>

## UText3DEngineSubsystem::GetDefaultMaterial

Plugins/VirtualProduction/Text3D/Source/Text3D/Private/Subsystems/Text3DEngineSubsystem.cpp, строка 171 · function

```
UMaterial * UText3DEngineSubsystem::GetDefaultMaterial() const
```

AST · строки 171–174

```
173 Возвращает CachedDefaultMaterial
```

<a id="sym-911159"></a>

## UText3DEngineSubsystem::CleanupCache

Plugins/VirtualProduction/Text3D/Source/Text3D/Private/Subsystems/Text3DEngineSubsystem.cpp, строка 176 · function

```
bool UText3DEngineSubsystem::CleanupCache(float)
```

AST · строки 176–215

```
178 Если (bGlyphMeshBuildInProgress)
181   Вызывает UE_LOGF(LogText3D, Verbose, "Text3D Engine Subsystem cache cleanup could not be performed while glyph mesh building in progress. Trying again next call.")
182   Возвращает true
185 Вызывает UE_LOGF(LogText3D, Verbose, "Text3D Engine Subsystem performing cache cleanup...")
189 Вызывает FTSTicker::RemoveTicker(CacheCleanupDelegate)
190 Вызывает CacheCleanupDelegate.Reset()
192 Объявляет — uint32 GlyphMeshCount = 0;
193 Объявляет — uint32 GlyphMeshRemoved = 0;
194 Объявляет — uint32 FontFaceRemoved = 0;
196 Цикл — for (TMap<uint32, FText3DFontFaceCache>::TIterator It(CachedFontFaces); It; ++It)
198   Объявляет — FText3DFontFaceCache& FontFace = It.Value();
199   Обновляет GlyphMeshRemoved операцией += с FontFace.CleanupCache()
200   Обновляет GlyphMeshCount операцией += с FontFace.GetCacheGlyphCount()
201   Если (!FontFace.IsValid() || FontFace.GetCacheGlyphCount() == 0)
203     Вызывает It.RemoveCurrent()
204     Операция — FontFaceRemoved++
208 Если (FontFaceRemoved > 0 || GlyphMeshRemoved > 0)
210   Вызывает UE_LOGF(LogText3D, Verbose, "Text3D Engine Subsystem cache cleanup completed : %i unused glyph(s) removed, %i remaining glyph(s), %i unused font face(s) removed, %i remaining font face(s)", GlyphMeshRemoved, GlyphMeshCount, FontFaceRemoved, CachedFontFaces.Num())
214 Возвращает false
```

<a id="sym-911160"></a>

## UText3DEngineSubsystem::PrintCache

Plugins/VirtualProduction/Text3D/Source/Text3D/Private/Subsystems/Text3DEngineSubsystem.cpp, строка 217 · function

```
void UText3DEngineSubsystem::PrintCache() const
```

AST · строки 217–224

```
219 Вызывает UE_LOGF(LogText3D, Log, "Text3D Engine Subsystem is currently caching %i fonts: ", CachedFontFaces.Num())
220 Перебор — for (const TPair<uint32, FText3DFontFaceCache>& CachedFont : CachedFontFaces)
222   Вызывает UE_LOGF(LogText3D, Log, "\t%ls", *CachedFont.Value.ToDebugString())
```

<a id="sym-911161"></a>

## UText3DEngineSubsystem::ClearCache

Plugins/VirtualProduction/Text3D/Source/Text3D/Private/Subsystems/Text3DEngineSubsystem.cpp, строка 226 · function

```
void UText3DEngineSubsystem::ClearCache()
```

Передаёт управление CachedFontFaces.Empty без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 226–229

```
228 Вызывает CachedFontFaces.Empty()
```

<a id="sym-911162"></a>

## UText3DEngineSubsystem::FindCachedFontFace

Plugins/VirtualProduction/Text3D/Source/Text3D/Private/Subsystems/Text3DEngineSubsystem.cpp, строка 231 · function

```
FText3DFontFaceCache * UText3DEngineSubsystem::FindCachedFontFace(uint32 InFontFaceHash)
```

Возвращает результат CachedFontFaces.Find с аргументами InFontFaceHash. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 231–234

```
233 Возвращает CachedFontFaces.Find(InFontFaceHash)
```

<a id="sym-911163"></a>

## UText3DEngineSubsystem::QueueBuildGlyphMeshes

Plugins/VirtualProduction/Text3D/Source/Text3D/Private/Subsystems/Text3DEngineSubsystem.cpp, строка 236 · function

```
void UText3DEngineSubsystem::QueueBuildGlyphMeshes(TArray<FText3DBuildGlyphMeshDesc> && InMeshDescs,const FGlyphMeshParameters & InGlyphMeshParameters)
```

AST · строки 236–249

```
238 Если (InMeshDescs.IsEmpty())
240   Завершает вызов без значения
243 Объявляет — const int32 GlyphParametersIndex = QueuedGlyphMeshParameters.Add(InGlyphMeshParameters);
244 Перебор — for (FText3DBuildGlyphMeshDesc& MeshDesc : InMeshDescs)
246   Записывает в MeshDesc.GlyphParametersIndex значение GlyphParametersIndex
248 Вызывает QueuedMeshDescs.Append(MoveTemp(InMeshDescs))
```

<a id="sym-911164"></a>

## UText3DEngineSubsystem::GetQueuedGlyphMeshBuildCount

Plugins/VirtualProduction/Text3D/Source/Text3D/Private/Subsystems/Text3DEngineSubsystem.cpp, строка 251 · function

```
int32 UText3DEngineSubsystem::GetQueuedGlyphMeshBuildCount() const
```

Возвращает результат QueuedMeshDescs.Num без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 251–254

```
253 Возвращает QueuedMeshDescs.Num()
```

<a id="sym-911165"></a>

## UText3DEngineSubsystem::ProcessBuildGlyphMeshes

Plugins/VirtualProduction/Text3D/Source/Text3D/Private/Subsystems/Text3DEngineSubsystem.cpp, строка 256 · function

```
void UText3DEngineSubsystem::ProcessBuildGlyphMeshes()
```

AST · строки 256–305

```
259 Если (QueuedMeshDescs.IsEmpty() && ensure(QueuedGlyphMeshParameters.IsEmpty()))
261   Завершает вызов без значения
264 Объявляет — TGuardValue<bool> BuildScope(bGlyphMeshBuildInProgress, true);
266 Объявляет — const TArray<FGlyphMeshParameters> GlyphParameters = MoveTemp(QueuedGlyphMeshParameters);
267 Вызывает QueuedGlyphMeshParameters.Reset()
269 Объявляет — const TArray<FText3DBuildGlyphMeshDesc> MeshDescs = MoveTemp(QueuedMeshDescs);
270 Вызывает QueuedMeshDescs.Reset()
272 Ветка препроцессора — #if WITH_FREETYPE
273   Вызывает TRACE_CPUPROFILER_EVENT_SCOPE(UText3DEngineSubsystem::BuildGlyphMeshes)
274   Объявляет — const FText3DFontFaceCache::FBuildGlyphMeshSharedDesc SharedParams { .TextSubsystem = this, .DefaultMaterial = GetDefaultMaterial(), };
281   Объявляет — constexpr EParallelForFlags ParallelForFlags = EParallelForFlags::Unbalanced;
283   Ветка препроцессора — #if USING_INSTRUMENTATION
284     Объявляет — UE::Sanitizer::RaceDetector::FRaceDetectorScope RaceDetectorScope(UE::Text3D::Private::GDetectRaceDuringBuild);
287   Вызывает ParallelFor(MeshDescs.Num(), [&SharedParams, &MeshDescs, &GlyphParameters](int32 InMeshDescIndex) { TRACE_CPUPROFILER_EVENT_SCOPE(UText3DEngineSubsystem::BuildGlyphMesh); const FText3DBuildGlyphMeshDesc& MeshDesc = MeshDescs[InMeshDescIndex]; if (FText3DFontFaceCache* FontFaceCache = SharedParams.TextSubsystem->FindCachedFontFace(MeshDesc.FontFace)) { const FText3DFontFaceCache::FBuildGlyphMeshInstanceDesc InstanceParams { .GlyphOutline = &MeshDesc.GlyphOutline, .GlyphMeshParameters = &GlyphParameters[MeshDesc.GlyphParametersIndex], .GlyphIndex = MeshDesc.GlyphIndex, }; FontFaceCache->BuildGlyphMesh(SharedParams, InstanceParams); } }, ParallelForFlags)
```

<a id="sym-911166"></a>

## UText3DEngineSubsystem::ProcessBuildGlyphMeshes::__anon95b11ed60102

Plugins/VirtualProduction/Text3D/Source/Text3D/Private/Subsystems/Text3DEngineSubsystem.cpp, строка 289 · function

```
UText3DEngineSubsystem::ProcessBuildGlyphMeshes::__anon95b11ed60102(int32 InMeshDescIndex)
```

Лямбда AST · строки 289–303

```
288 Захват лямбды — [&SharedParams, &MeshDescs, &GlyphParameters]
290 Вызывает TRACE_CPUPROFILER_EVENT_SCOPE(UText3DEngineSubsystem::BuildGlyphMesh)
291 Объявляет — const FText3DBuildGlyphMeshDesc& MeshDesc = MeshDescs[InMeshDescIndex];
293 Если (FText3DFontFaceCache* FontFaceCache = SharedParams.TextSubsystem->FindCachedFontFace(MeshDesc.FontFace))
295   Объявляет — const FText3DFontFaceCache::FBuildGlyphMeshInstanceDesc InstanceParams { .GlyphOutline = &MeshDesc.GlyphOutline, .GlyphMeshParameters = &GlyphParameters[MeshDesc.GlyphParametersIndex], .GlyphIndex = MeshDesc.GlyphIndex, };
301   Вызывает FontFaceCache->BuildGlyphMesh(SharedParams, InstanceParams)
```

<a id="sym-911167"></a>

## UText3DEngineSubsystem::FindOrAddCachedFontFace

Plugins/VirtualProduction/Text3D/Source/Text3D/Private/Subsystems/Text3DEngineSubsystem.cpp, строка 308 · function

```
FText3DFontFaceCache * UText3DEngineSubsystem::FindOrAddCachedFontFace(const TSharedPtr<FFreeTypeFace> & InFontFace)
```

AST · строки 308–328

```
310 Если (!InFontFace.IsValid() || !InFontFace->IsFaceValid())
312   Возвращает nullptr
315 Объявляет — const uint32 FontFaceHash = FText3DFontFaceCache::GetFontFaceHash(InFontFace);
317 Если (FontFaceHash == 0)
319   Возвращает nullptr
322 Объявляет — FText3DFontFaceCache& FontFaceCache = CachedFontFaces.FindOrAdd(FontFaceHash, FText3DFontFaceCache(InFontFace));
325 Вызывает FontFaceCache.UpdateFontFace(InFontFace)
327 Возвращает &FontFaceCache
```

<a id="sym-911168"></a>

## UText3DEngineSubsystem::FindCachedFontFace

Plugins/VirtualProduction/Text3D/Source/Text3D/Private/Subsystems/Text3DEngineSubsystem.cpp, строка 330 · function

```
FText3DFontFaceCache * UText3DEngineSubsystem::FindCachedFontFace(const TSharedPtr<FFreeTypeFace> & InFontFace)
```

AST · строки 330–344

```
332 Если (!InFontFace.IsValid() || !InFontFace->IsFaceValid())
334   Возвращает nullptr
337 Объявляет — const uint32 FontFaceHash = FText3DFontFaceCache::GetFontFaceHash(InFontFace);
338 Если (FontFaceHash == 0)
340   Возвращает nullptr
343 Возвращает CachedFontFaces.Find(FontFaceHash)
```

<a id="sym-911169"></a>

## FText3DFontFaceCache::GetFontFaceHash

Plugins/VirtualProduction/Text3D/Source/Text3D/Private/Subsystems/Text3DEngineSubsystem.cpp, строка 346 · function

```
uint32 FText3DFontFaceCache::GetFontFaceHash(const TSharedPtr<FFreeTypeFace> & InFontFace)
```

AST · строки 346–360

```
348 Если (const FT_Face Face = InFontFace->GetFace())
350   Если (Face->family_name != nullptr && Face->style_name != nullptr)
352     Объявляет — const FString FaceFamily(Face->family_name);
353     Объявляет — const FString FaceStyle(Face->style_name);
354     Объявляет — const int32 FaceIndex = Face->face_index;
355     Возвращает HashCombine(HashCombine(GetTypeHash(FaceFamily), GetTypeHash(FaceStyle)), FaceIndex)
359 Возвращает 0
```

<a id="sym-911170"></a>

## FText3DFontFaceCache::FText3DFontFaceCache

Plugins/VirtualProduction/Text3D/Source/Text3D/Private/Subsystems/Text3DEngineSubsystem.cpp, строка 362 · function

```
FText3DFontFaceCache::FText3DFontFaceCache(const TSharedPtr<FFreeTypeFace> & InFontFace)
```

AST · строки 362–366

```
363 Инициализирует — : FontFace(InFontFace) , FontFaceHash(GetFontFaceHash(InFontFace))
365 Пустое тело функции.
```

<a id="sym-911171"></a>

## FText3DFontFaceCache::UpdateFontFace

Plugins/VirtualProduction/Text3D/Source/Text3D/Private/Subsystems/Text3DEngineSubsystem.cpp, строка 368 · function

```
void FText3DFontFaceCache::UpdateFontFace(const TSharedPtr<FFreeTypeFace> & InFontFace)
```

Выполняет присваивание FontFace из InFontFace. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 368–371

```
370 Записывает в FontFace значение InFontFace
```

<a id="sym-911172"></a>

## FText3DFontFaceCache::PrepareCachedMesh

Plugins/VirtualProduction/Text3D/Source/Text3D/Private/Subsystems/Text3DEngineSubsystem.cpp, строка 375 · function

```
TOptional<FText3DBuildGlyphMeshDesc> FText3DFontFaceCache::PrepareCachedMesh(uint32 InGlyphIndex,const FGlyphMeshParameters & InParameters,bool & bOutAlreadyCached)
```

AST · строки 375–405

```
377 Записывает в bOutAlreadyCached значение false
379 Объявляет — const uint32 HashParameters = GetGlyphMeshHash(InGlyphIndex, InParameters);
380 Если (FText3DCachedMesh* CachedMesh = GlyphMeshes.Find(HashParameters))
382   Записывает в bOutAlreadyCached значение true
383   Возвращает {}
386 Объявляет — TOptional<UE::Text3D::FGlyphOutline> GlyphOutline = LoadGlyphOutline(InGlyphIndex);
387 Если (!GlyphOutline.IsSet())
389   Возвращает {}
392 Объявляет — FText3DCachedMesh& CachedMesh = GlyphMeshes.Add(HashParameters);
395 Если (const FT_Face Face = FontFace->GetFace())
397   Записывает в CachedMesh.FontFaceGlyphSize значение FVector2D(Face->size->metrics.x_ppem, Face->size->metrics.y_ppem)
400 Объявляет — FText3DBuildGlyphMeshDesc MeshDesc;
401 Записывает в MeshDesc.GlyphOutline значение MoveTemp(*GlyphOutline)
402 Записывает в MeshDesc.FontFace значение FontFace
403 Записывает в MeshDesc.GlyphIndex значение InGlyphIndex
404 Возвращает MeshDesc
```

<a id="sym-911173"></a>

## FText3DFontFaceCache::GetGlyphMeshHash

Plugins/VirtualProduction/Text3D/Source/Text3D/Private/Subsystems/Text3DEngineSubsystem.cpp, строка 408 · function

```
uint32 FText3DFontFaceCache::GetGlyphMeshHash(uint32 InGlyphIndex,const FGlyphMeshParameters & InParameters)
```

AST · строки 408–411

```
410 Возвращает HashCombine(GetTypeHash(InParameters), GetTypeHash(InGlyphIndex))
```

<a id="sym-911174"></a>

## FText3DFontFaceCache::BuildGlyphMesh

Plugins/VirtualProduction/Text3D/Source/Text3D/Private/Subsystems/Text3DEngineSubsystem.cpp, строка 414 · function

```
void FText3DFontFaceCache::BuildGlyphMesh(const FBuildGlyphMeshSharedDesc & InSharedParams,const FBuildGlyphMeshInstanceDesc & InInstanceParams)
```

AST с фрагментами · строки 414–487

```
416 Объявляет — TOptional<FText3DGlyphContourNode> RootNode;
418 Объявляет — FText3DGlyphLoader GlyphLoader;
419 Записывает в RootNode значение GlyphLoader.GenerateContourList(*InInstanceParams.GlyphOutline)
422 Если (!RootNode.IsSet() || RootNode->Children.IsEmpty())
424   Завершает вызов без значения
427 Объявляет — const FGlyphMeshParameters& GlyphMeshParameters = *InInstanceParams.GlyphMeshParameters;
429 Объявляет — const uint32 HashParameters = GetGlyphMeshHash(InInstanceParams.GlyphIndex, GlyphMeshParameters);
430 Объявляет — FText3DCachedMesh& CachedMesh = GlyphMeshes.FindChecked(HashParameters);
432 Объявляет — auto ClearAsyncFlags = [bIsInGameThread = IsInGameThread()](UObject* InObject) { if (!bIsInGameThread && InObject) { // OK to clear the async flags for the objects immediately because they have already been assigned directly to a UPROPERTY. InObject->AtomicallyClearInternalFlags(EInternalObjectFlags::Async); // Subobjects created under the object might still be marked as async. // E.g. for UStaticMesh these objects get created with async flag: // - BodySetup // - AssetImportData // - For HiResSourceModel: // - FStaticMeshSourceModel::StaticMeshDescriptionBulkData // - FStaticMeshSourceModel::StaticMeshDescriptionBulkData.PreallocatedMeshDescription // - For SourceModels: // - Only FStaticMeshSourceModel::StaticMeshDescriptionBulkData.PreallocatedMeshDescription // because the StaticMeshDescriptionBulkData has its async flag cleared in FStaticMeshSourceModel::CreateSubObjects. ForEachObjectWithOuter(InObject, [](UObject* InSubobject) { InSubobject->AtomicallyClearInternalFlags(EInternalObjectFlags::Async); } , EGetObjectsFlags::IncludeNestedObjects); } };
458 Объявляет — FGCScopeGuard ScopeGuard;
459 Операция — ON_SCOPE_EXIT { // Once finished, clear the async flags of the meshes and its subobjects ClearAsyncFlags(CachedMesh.StaticMesh)
463 Вызывает ClearAsyncFlags(CachedMesh.DynamicMesh)
```

<a id="sym-911175"></a>

## FText3DFontFaceCache::BuildGlyphMesh::__anon95b11ed60202

Plugins/VirtualProduction/Text3D/Source/Text3D/Private/Subsystems/Text3DEngineSubsystem.cpp, строка 433 · function

```
FText3DFontFaceCache::BuildGlyphMesh::__anon95b11ed60202(UObject* InObject)
```

Лямбда AST · строки 433–455

```
432 Захват лямбды — [bIsInGameThread = IsInGameThread()]
434 Если (!bIsInGameThread && InObject)
437   Вызывает InObject->AtomicallyClearInternalFlags(EInternalObjectFlags::Async)
449   Вызывает ForEachObjectWithOuter(InObject, [](UObject* InSubobject) { InSubobject->AtomicallyClearInternalFlags(EInternalObjectFlags::Async); } , EGetObjectsFlags::IncludeNestedObjects)
```

<a id="sym-911176"></a>

## FText3DFontFaceCache::BuildGlyphMesh::__anon95b11ed60202::__anon95b11ed60302

Plugins/VirtualProduction/Text3D/Source/Text3D/Private/Subsystems/Text3DEngineSubsystem.cpp, строка 450 · function

```
FText3DFontFaceCache::BuildGlyphMesh::__anon95b11ed60202::__anon95b11ed60302(UObject* InSubobject)
```

Лямбда AST · строки 450–452

```
449 Захват лямбды — []
451 Вызывает InSubobject->AtomicallyClearInternalFlags(EInternalObjectFlags::Async)
```

<a id="sym-911177"></a>

## FText3DFontFaceCache::FindGlyphMesh

Plugins/VirtualProduction/Text3D/Source/Text3D/Private/Subsystems/Text3DEngineSubsystem.cpp, строка 490 · function

```
const FText3DCachedMesh * FText3DFontFaceCache::FindGlyphMesh(uint32 InGlyphHash) const
```

Возвращает результат GlyphMeshes.Find с аргументами InGlyphHash. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 490–493

```
492 Возвращает GlyphMeshes.Find(InGlyphHash)
```

<a id="sym-911178"></a>

## FText3DFontFaceCache::FindGlyphMesh

Plugins/VirtualProduction/Text3D/Source/Text3D/Private/Subsystems/Text3DEngineSubsystem.cpp, строка 495 · function

```
FText3DCachedMesh * FText3DFontFaceCache::FindGlyphMesh(uint32 InGlyphHash)
```

Возвращает результат GlyphMeshes.Find с аргументами InGlyphHash. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 495–498

```
497 Возвращает GlyphMeshes.Find(InGlyphHash)
```

<a id="sym-911179"></a>

## FText3DFontFaceCache::CleanupCache

Plugins/VirtualProduction/Text3D/Source/Text3D/Private/Subsystems/Text3DEngineSubsystem.cpp, строка 500 · function

```
uint32 FText3DFontFaceCache::CleanupCache()
```

AST · строки 500–512

```
502 Объявляет — uint32 GlyphMeshRemoved = 0;
503 Цикл — for (TMap<uint32, FText3DCachedMesh>::TIterator It(GlyphMeshes); It; ++It)
505   Если (It->Value.RefCount == 0)
507     Вызывает It.RemoveCurrent()
508     Операция — GlyphMeshRemoved++
511 Возвращает GlyphMeshRemoved
```

<a id="sym-911180"></a>

## FText3DFontFaceCache::LoadGlyphOutline

Plugins/VirtualProduction/Text3D/Source/Text3D/Private/Subsystems/Text3DEngineSubsystem.cpp, строка 515 · function

```
TOptional<UE::Text3D::FGlyphOutline> FText3DFontFaceCache::LoadGlyphOutline(uint32 InGlyphIndex) const
```

AST · строки 515–537

```
517 Если (!FontFace)
519   Возвращает {}
522 Объявляет — const FT_Face Face = FontFace->GetFace();
523 Если (!Face)
525   Вызывает UE_LOGF(LogText3D, Error, "Failed to load font face glyph contours '%u %i' due to invalid face", FontFaceHash, InGlyphIndex)
526   Возвращает {}
529 Объявляет — const FT_Error Result = FT_Load_Glyph(Face, InGlyphIndex, FT_LOAD_DEFAULT);
530 Если (Result != 0 || !Face->glyph)
532   Вызывает UE_LOGF(LogText3D, Error, "Failed to load font face glyph contours '%u %i' with error code : %i", FontFaceHash, InGlyphIndex, Result)
533   Возвращает {}
536 Возвращает UE::Text3D::FGlyphOutline::MakeOutline(Face->glyph->outline)
```

<a id="sym-911181"></a>

## FText3DFontFaceCache::ToDebugString

Plugins/VirtualProduction/Text3D/Source/Text3D/Private/Subsystems/Text3DEngineSubsystem.cpp, строка 540 · function

```
FString FText3DFontFaceCache::ToDebugString() const
```

AST · строки 540–559

```
542 Ветка препроцессора — #if WITH_FREETYPE
543   Если (!IsValid())
545     Возвращает TEXT("(invalid font face cache)")
548   Объявляет — const FT_Face Face = FontFace->GetFace();
549   Возвращает FString::Printf(TEXT("Cached Font Face Family=%s Style=%s Index=%li Hash=%u Meshes=%i Usage=%i") , Face->family_name ? *FString(Face->family_name) : TEXT("(invalid)") , Face->style_name ? *FString(Face->style_name) : TEXT("(invalid)") , Face->face_index , FontFaceHash , GlyphMeshes.Num() , GetCacheRefCount())
556   Ветка препроцессора — #else
557     Возвращает FString()
```

<a id="sym-911182"></a>

## FText3DFontFaceCache::IsValid

Plugins/VirtualProduction/Text3D/Source/Text3D/Private/Subsystems/Text3DEngineSubsystem.cpp, строка 561 · function

```
bool FText3DFontFaceCache::IsValid() const
```

AST · строки 561–568

```
563 Ветка препроцессора — #if WITH_FREETYPE
564   Возвращает FontFace.IsValid() && FontFace->GetFace() != nullptr
565   Ветка препроцессора — #else
566     Возвращает false
```

<a id="sym-911183"></a>

## FText3DFontFaceCache::GetCacheRefCount

Plugins/VirtualProduction/Text3D/Source/Text3D/Private/Subsystems/Text3DEngineSubsystem.cpp, строка 570 · function

```
uint32 FText3DFontFaceCache::GetCacheRefCount() const
```

AST · строки 570–578

```
572 Объявляет — uint32 MeshCount = 0;
573 Перебор — for (const TPair<uint32, FText3DCachedMesh>& GlyphMeshPair : GlyphMeshes)
575   Обновляет MeshCount операцией += с GlyphMeshPair.Value.RefCount
577 Возвращает MeshCount
```

<a id="sym-911184"></a>

## FText3DFontFaceCache::GetCacheGlyphCount

Plugins/VirtualProduction/Text3D/Source/Text3D/Private/Subsystems/Text3DEngineSubsystem.cpp, строка 580 · function

```
uint32 FText3DFontFaceCache::GetCacheGlyphCount() const
```

Возвращает результат GlyphMeshes.Num без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 580–583

```
582 Возвращает GlyphMeshes.Num()
```

<a id="sym-911185"></a>

## FText3DFontFaceCache::GetFontFaceHash

Plugins/VirtualProduction/Text3D/Source/Text3D/Private/Subsystems/Text3DEngineSubsystem.h, строка 37 · prototype

```
uint32 FText3DFontFaceCache::GetFontFaceHash(const TSharedPtr<FFreeTypeFace> & InFontFace)
```

[Разбор связанной реализации](symbols-0912.md#sym-911169)

<a id="sym-911186"></a>

## FText3DFontFaceCache::GetGlyphMeshHash

Plugins/VirtualProduction/Text3D/Source/Text3D/Private/Subsystems/Text3DEngineSubsystem.h, строка 39 · prototype

```
uint32 FText3DFontFaceCache::GetGlyphMeshHash(uint32 InGlyphIndex,const FGlyphMeshParameters & InParameters)
```

[Разбор связанной реализации](symbols-0912.md#sym-911173)

<a id="sym-911187"></a>

## FText3DFontFaceCache::FText3DFontFaceCache

Plugins/VirtualProduction/Text3D/Source/Text3D/Private/Subsystems/Text3DEngineSubsystem.h, строка 41 · prototype

```
FText3DFontFaceCache::FText3DFontFaceCache()
```

Явное объявление · строки 41–41

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-911188"></a>

## FText3DFontFaceCache::FText3DFontFaceCache

Plugins/VirtualProduction/Text3D/Source/Text3D/Private/Subsystems/Text3DEngineSubsystem.h, строка 44 · prototype

```
FText3DFontFaceCache::FText3DFontFaceCache(const TSharedPtr<FFreeTypeFace> & InFontFace)
```

[Разбор связанной реализации](symbols-0912.md#sym-911170)

<a id="sym-911189"></a>

## FText3DFontFaceCache::UpdateFontFace

Plugins/VirtualProduction/Text3D/Source/Text3D/Private/Subsystems/Text3DEngineSubsystem.h, строка 45 · prototype

```
void FText3DFontFaceCache::UpdateFontFace(const TSharedPtr<FFreeTypeFace> & InFontFace)
```

[Разбор связанной реализации](symbols-0912.md#sym-911171)

<a id="sym-911190"></a>

## FText3DFontFaceCache::PrepareCachedMesh

Plugins/VirtualProduction/Text3D/Source/Text3D/Private/Subsystems/Text3DEngineSubsystem.h, строка 57 · prototype

```
TOptional<FText3DBuildGlyphMeshDesc> FText3DFontFaceCache::PrepareCachedMesh(uint32 InGlyphIndex,const FGlyphMeshParameters & InParameters,bool & bOutAlreadyCached)
```

[Разбор связанной реализации](symbols-0912.md#sym-911172)

Комментарий исходника

```
Loads the glyph contours and allocates the cached meshes the BuildGlyphMesh will be using (across multiple threads)
This happens in the game thread.
@param InGlyphIndex the glyph index to get the hash for
@param InParameters the mesh parameters for the glyph
@param bOutAlreadyCached is set to true if the glyph mesh is already cached
@return the glyph mesh desc if a new mesh was prepared. Unset otherwise (if already cached, or if glyph outline load failed).
```

<a id="sym-911191"></a>

## FText3DFontFaceCache::BuildGlyphMesh

Plugins/VirtualProduction/Text3D/Source/Text3D/Private/Subsystems/Text3DEngineSubsystem.h, строка 76 · prototype

```
void FText3DFontFaceCache::BuildGlyphMesh(const FBuildGlyphMeshSharedDesc & InSharedParams,const FBuildGlyphMeshInstanceDesc & InInstanceParams)
```

[Разбор связанной реализации](symbols-0912.md#sym-911174)

Комментарий исходника

```
Builds a glyph mesh and saves the mesh (static and optionally dynamic) to the cached mesh struct 
This is called from multiple threads.
```

<a id="sym-911192"></a>

## FText3DFontFaceCache::FindGlyphMesh

Plugins/VirtualProduction/Text3D/Source/Text3D/Private/Subsystems/Text3DEngineSubsystem.h, строка 79 · prototype

```
const FText3DCachedMesh * FText3DFontFaceCache::FindGlyphMesh(uint32 InGlyphHash) const
```

[Разбор связанной реализации](symbols-0912.md#sym-911177)

<a id="sym-911193"></a>

## FText3DFontFaceCache::FindGlyphMesh

Plugins/VirtualProduction/Text3D/Source/Text3D/Private/Subsystems/Text3DEngineSubsystem.h, строка 80 · prototype

```
FText3DCachedMesh * FText3DFontFaceCache::FindGlyphMesh(uint32 InGlyphHash)
```

[Разбор связанной реализации](symbols-0912.md#sym-911178)

<a id="sym-911194"></a>

## FText3DFontFaceCache::CleanupCache

Plugins/VirtualProduction/Text3D/Source/Text3D/Private/Subsystems/Text3DEngineSubsystem.h, строка 81 · prototype

```
uint32 FText3DFontFaceCache::CleanupCache()
```

[Разбор связанной реализации](symbols-0912.md#sym-911179)

<a id="sym-911195"></a>

## FText3DFontFaceCache::ToDebugString

Plugins/VirtualProduction/Text3D/Source/Text3D/Private/Subsystems/Text3DEngineSubsystem.h, строка 83 · prototype

```
FString FText3DFontFaceCache::ToDebugString() const
```

[Разбор связанной реализации](symbols-0912.md#sym-911181)

<a id="sym-911196"></a>

## FText3DFontFaceCache::IsValid

Plugins/VirtualProduction/Text3D/Source/Text3D/Private/Subsystems/Text3DEngineSubsystem.h, строка 84 · prototype

```
bool FText3DFontFaceCache::IsValid() const
```

[Разбор связанной реализации](symbols-0912.md#sym-911182)

<a id="sym-911197"></a>

## FText3DFontFaceCache::GetCacheRefCount

Plugins/VirtualProduction/Text3D/Source/Text3D/Private/Subsystems/Text3DEngineSubsystem.h, строка 85 · prototype

```
uint32 FText3DFontFaceCache::GetCacheRefCount() const
```

[Разбор связанной реализации](symbols-0912.md#sym-911183)

<a id="sym-911198"></a>

## FText3DFontFaceCache::GetCacheGlyphCount

Plugins/VirtualProduction/Text3D/Source/Text3D/Private/Subsystems/Text3DEngineSubsystem.h, строка 86 · prototype

```
uint32 FText3DFontFaceCache::GetCacheGlyphCount() const
```

[Разбор связанной реализации](symbols-0912.md#sym-911184)

<a id="sym-911199"></a>

## FText3DFontFaceCache::operator ==

Plugins/VirtualProduction/Text3D/Source/Text3D/Private/Subsystems/Text3DEngineSubsystem.h, строка 88 · function

```
bool FText3DFontFaceCache::operator ==(const FText3DFontFaceCache & InOther) const
```

Результат определяет оператор == для левого операнда FontFaceHash и правого операнда InOther.FontFaceHash.

AST · строки 88–91

```
90 Возвращает FontFaceHash == InOther.FontFaceHash
```

<a id="sym-911200"></a>

## FText3DFontFaceCache::operator !=

Plugins/VirtualProduction/Text3D/Source/Text3D/Private/Subsystems/Text3DEngineSubsystem.h, строка 93 · function

```
bool FText3DFontFaceCache::operator !=(const FText3DFontFaceCache & InOther) const
```

AST · строки 93–96

```
95 Возвращает !(*this == InOther)
```

<a id="sym-911201"></a>

## GetTypeHash

Plugins/VirtualProduction/Text3D/Source/Text3D/Private/Subsystems/Text3DEngineSubsystem.h, строка 98 · function

```
uint32 GetTypeHash(const FText3DFontFaceCache & InValue)
```

AST · строки 98–101

```
100 Возвращает InValue.FontFaceHash
```

<a id="sym-911202"></a>

## FText3DFontFaceCache::LoadGlyphOutline

Plugins/VirtualProduction/Text3D/Source/Text3D/Private/Subsystems/Text3DEngineSubsystem.h, строка 105 · prototype

```
TOptional<UE::Text3D::FGlyphOutline> FText3DFontFaceCache::LoadGlyphOutline(uint32 InGlyphIndex) const
```

[Разбор связанной реализации](symbols-0912.md#sym-911180)

<a id="sym-911203"></a>

## UText3DEngineSubsystem::Get

Plugins/VirtualProduction/Text3D/Source/Text3D/Private/Subsystems/Text3DEngineSubsystem.h, строка 126 · prototype

```
UText3DEngineSubsystem * UText3DEngineSubsystem::Get()
```

[Разбор связанной реализации](symbols-0912.md#sym-911151)

<a id="sym-911204"></a>

## UText3DEngineSubsystem::ScheduleCacheCleanup

Plugins/VirtualProduction/Text3D/Source/Text3D/Private/Subsystems/Text3DEngineSubsystem.h, строка 128 · prototype

```
void UText3DEngineSubsystem::ScheduleCacheCleanup()
```

[Разбор связанной реализации](symbols-0912.md#sym-911157)

<a id="sym-911205"></a>

## UText3DEngineSubsystem::GetDefaultMaterial

Plugins/VirtualProduction/Text3D/Source/Text3D/Private/Subsystems/Text3DEngineSubsystem.h, строка 131 · prototype

```
UMaterial * UText3DEngineSubsystem::GetDefaultMaterial() const
```

[Разбор связанной реализации](symbols-0912.md#sym-911158)

Комментарий исходника

```
Returns the default material for text meshes
```

<a id="sym-911206"></a>

## UText3DEngineSubsystem::FindOrAddCachedFontFace

Plugins/VirtualProduction/Text3D/Source/Text3D/Private/Subsystems/Text3DEngineSubsystem.h, строка 134 · prototype

```
FText3DFontFaceCache * UText3DEngineSubsystem::FindOrAddCachedFontFace(const TSharedPtr<FFreeTypeFace> & InFontFace)
```

[Разбор связанной реализации](symbols-0912.md#sym-911167)

<a id="sym-911207"></a>

## UText3DEngineSubsystem::FindCachedFontFace

Plugins/VirtualProduction/Text3D/Source/Text3D/Private/Subsystems/Text3DEngineSubsystem.h, строка 135 · prototype

```
FText3DFontFaceCache * UText3DEngineSubsystem::FindCachedFontFace(const TSharedPtr<FFreeTypeFace> & InFontFace)
```

[Разбор связанной реализации](symbols-0912.md#sym-911168)

<a id="sym-911208"></a>

## UText3DEngineSubsystem::FindCachedFontFace

Plugins/VirtualProduction/Text3D/Source/Text3D/Private/Subsystems/Text3DEngineSubsystem.h, строка 138 · prototype

```
FText3DFontFaceCache * UText3DEngineSubsystem::FindCachedFontFace(uint32 InFontFaceHash)
```

[Разбор связанной реализации](symbols-0912.md#sym-911162)

<a id="sym-911209"></a>

## UText3DEngineSubsystem::QueueBuildGlyphMeshes

Plugins/VirtualProduction/Text3D/Source/Text3D/Private/Subsystems/Text3DEngineSubsystem.h, строка 141 · prototype

```
void UText3DEngineSubsystem::QueueBuildGlyphMeshes(TArray<FText3DBuildGlyphMeshDesc> && InMeshDescs,const FGlyphMeshParameters & InGlyphMeshParameters)
```

[Разбор связанной реализации](symbols-0912.md#sym-911163)

Комментарий исходника

```
Adds the given mesh desc and glyph parameters to the queue
```

<a id="sym-911210"></a>

## UText3DEngineSubsystem::GetQueuedGlyphMeshBuildCount

Plugins/VirtualProduction/Text3D/Source/Text3D/Private/Subsystems/Text3DEngineSubsystem.h, строка 144 · prototype

```
int32 UText3DEngineSubsystem::GetQueuedGlyphMeshBuildCount() const
```

[Разбор связанной реализации](symbols-0912.md#sym-911164)

Комментарий исходника

```
Returns the number of glyph meshes pending build
```

<a id="sym-911211"></a>

## UText3DEngineSubsystem::ProcessBuildGlyphMeshes

Plugins/VirtualProduction/Text3D/Source/Text3D/Private/Subsystems/Text3DEngineSubsystem.h, строка 147 · prototype

```
void UText3DEngineSubsystem::ProcessBuildGlyphMeshes()
```

[Разбор связанной реализации](symbols-0912.md#sym-911165)

Комментарий исходника

```
Processes the queued mesh descs and glyph parameters across multiple threads
```

<a id="sym-911212"></a>

## UText3DEngineSubsystem::Initialize

Plugins/VirtualProduction/Text3D/Source/Text3D/Private/Subsystems/Text3DEngineSubsystem.h, строка 151 · prototype

```
void UText3DEngineSubsystem::Initialize(FSubsystemCollectionBase & InCollection)
```

[Разбор связанной реализации](symbols-0912.md#sym-911152)

Комментарий исходника

```
~Begin UEngineSubsystem
```

<a id="sym-911213"></a>

## UText3DEngineSubsystem::Deinitialize

Plugins/VirtualProduction/Text3D/Source/Text3D/Private/Subsystems/Text3DEngineSubsystem.h, строка 152 · prototype

```
void UText3DEngineSubsystem::Deinitialize()
```

[Разбор связанной реализации](symbols-0912.md#sym-911153)

<a id="sym-911214"></a>

## UText3DEngineSubsystem::Exec_Dev

Plugins/VirtualProduction/Text3D/Source/Text3D/Private/Subsystems/Text3DEngineSubsystem.h, строка 156 · prototype

```
bool UText3DEngineSubsystem::Exec_Dev(UWorld * InWorld,const TCHAR * InCmd,FOutputDevice & InAr)
```

[Разбор связанной реализации](symbols-0912.md#sym-911154)

Комментарий исходника

```
~Begin FSelfRegisteringExec
```

<a id="sym-911215"></a>

## UText3DEngineSubsystem::OnText3DSettingsChanged

Plugins/VirtualProduction/Text3D/Source/Text3D/Private/Subsystems/Text3DEngineSubsystem.h, строка 161 · prototype

```
void UText3DEngineSubsystem::OnText3DSettingsChanged(UObject * InObject,FPropertyChangedEvent & InPropertyChangedEvent)
```

[Разбор связанной реализации](symbols-0912.md#sym-911155)

Комментарий исходника

```
Called when the UText3DProjectSettings has changed
```

<a id="sym-911216"></a>

## UText3DEngineSubsystem::UpdateDefaultMaterial

Plugins/VirtualProduction/Text3D/Source/Text3D/Private/Subsystems/Text3DEngineSubsystem.h, строка 164 · prototype

```
void UText3DEngineSubsystem::UpdateDefaultMaterial()
```

[Разбор связанной реализации](symbols-0912.md#sym-911156)

Комментарий исходника

```
Updates the cached default material
```

<a id="sym-911217"></a>

## UText3DEngineSubsystem::CleanupCache

Plugins/VirtualProduction/Text3D/Source/Text3D/Private/Subsystems/Text3DEngineSubsystem.h, строка 166 · prototype

```
bool UText3DEngineSubsystem::CleanupCache(float)
```

[Разбор связанной реализации](symbols-0912.md#sym-911159)

<a id="sym-911218"></a>

## UText3DEngineSubsystem::PrintCache

Plugins/VirtualProduction/Text3D/Source/Text3D/Private/Subsystems/Text3DEngineSubsystem.h, строка 167 · prototype

```
void UText3DEngineSubsystem::PrintCache() const
```

[Разбор связанной реализации](symbols-0912.md#sym-911160)

<a id="sym-911219"></a>

## UText3DEngineSubsystem::ClearCache

Plugins/VirtualProduction/Text3D/Source/Text3D/Private/Subsystems/Text3DEngineSubsystem.h, строка 168 · prototype

```
void UText3DEngineSubsystem::ClearCache()
```

[Разбор связанной реализации](symbols-0912.md#sym-911161)

<a id="sym-911220"></a>

## AText3DActor::AText3DActor

Plugins/VirtualProduction/Text3D/Source/Text3D/Private/Text3DActor.cpp, строка 6 · function

```
AText3DActor::AText3DActor()
```

AST · строки 6–10

```
8 Записывает в Text3DComponent значение CreateDefaultSubobject<UText3DComponent>(TEXT("Text3DComponent"))
9 Записывает в RootComponent значение Text3DComponent
```

<a id="sym-911221"></a>

## AText3DActor::GetDefaultActorLabel

Plugins/VirtualProduction/Text3D/Source/Text3D/Private/Text3DActor.cpp, строка 13 · function

```
FString AText3DActor::GetDefaultActorLabel() const
```

Возвращает результат TEXT с аргументами "Text3DActor". Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 13–16

```
15 Возвращает TEXT("Text3DActor")
```

<a id="sym-911222"></a>

## UE::Text3D::Private::GetPhaseString

Plugins/VirtualProduction/Text3D/Source/Text3D/Private/Text3DBuilder.cpp, строка 16 · function

```
const TCHAR * UE::Text3D::Private::GetPhaseString(EBuildPhase InPhase)
```

AST · строки 16–30

```
18 Выбор ветви — switch (InPhase)
20   Ветка EBuildPhase::NotStarted
20     Возвращает TEXT("NotStarted")
21   Ветка EBuildPhase::PrepareExtensions
21     Возвращает TEXT("PrepareExtensions")
22   Ветка EBuildPhase::PreRendererUpdate
22     Возвращает TEXT("PreRendererUpdate")
23   Ветка EBuildPhase::RendererUpdate
23     Возвращает TEXT("RendererUpdate")
24   Ветка EBuildPhase::PostRendererUpdate
24     Возвращает TEXT("PostRendererUpdate")
25   Ветка EBuildPhase::Succeeded
25     Возвращает TEXT("Succeeded")
26   Ветка EBuildPhase::Canceled
26     Возвращает TEXT("Canceled")
28 Вызывает checkNoEntry()
29 Возвращает nullptr
```

<a id="sym-911223"></a>

## UE::Text3D::FTextBuilder::FTextBuilder

Plugins/VirtualProduction/Text3D/Source/Text3D/Private/Text3DBuilder.cpp, строка 34 · function

```
UE::Text3D::FTextBuilder::FTextBuilder(UText3DComponent * InComponent)
```

AST · строки 34–37

```
35 Инициализирует — : Component(InComponent)
36 Пустое тело функции.
```

<a id="sym-911224"></a>

## UE::Text3D::FTextBuilder::PrepareFlags

Plugins/VirtualProduction/Text3D/Source/Text3D/Private/Text3DBuilder.cpp, строка 39 · function

```
bool UE::Text3D::FTextBuilder::PrepareFlags(EText3DRendererFlags InFlags)
```

AST · строки 39–47

```
41 Если (IsInProgress())
43   Возвращает false
45 Вызывает EnumAddFlags(Flags, InFlags)
46 Возвращает true
```

<a id="sym-911225"></a>

## UE::Text3D::FTextBuilder::GetDebugName

Plugins/VirtualProduction/Text3D/Source/Text3D/Private/Text3DBuilder.cpp, строка 49 · function

```
FString UE::Text3D::FTextBuilder::GetDebugName() const
```

AST · строки 49–54

```
51 Возвращает FString::Printf(TEXT("%s (Status: %s)") , Component ? *Component->GetReadableName() : TEXT("(none)") , *GetDebugStatus())
```

<a id="sym-911226"></a>

## UE::Text3D::FTextBuilder::GetDebugStatus

Plugins/VirtualProduction/Text3D/Source/Text3D/Private/Text3DBuilder.cpp, строка 56 · function

```
FString UE::Text3D::FTextBuilder::GetDebugStatus() const
```

AST · строки 56–68

```
58 Если (IsInRenderingPhases())
60   Возвращает FString::Printf(TEXT("%s | Flags %0.2d | Current Flag %0.2d") , Private::GetPhaseString(Phase) , static_cast<int32>(Flags) , static_cast<int32>(CurrentFlag))
65 Возвращает FString::Printf(TEXT("%s | Flags %0.2d") , Private::GetPhaseString(Phase) , static_cast<int32>(Flags))
```

<a id="sym-911227"></a>

## UE::Text3D::FTextBuilder::IsInProgress

Plugins/VirtualProduction/Text3D/Source/Text3D/Private/Text3DBuilder.cpp, строка 70 · function

```
bool UE::Text3D::FTextBuilder::IsInProgress() const
```

AST · строки 70–73

```
72 Возвращает Phase != EBuildPhase::NotStarted && !IsComplete()
```

<a id="sym-911228"></a>

## UE::Text3D::FTextBuilder::IsComplete

Plugins/VirtualProduction/Text3D/Source/Text3D/Private/Text3DBuilder.cpp, строка 75 · function

```
bool UE::Text3D::FTextBuilder::IsComplete() const
```

AST · строки 75–79

```
77 Возвращает Phase == EBuildPhase::Succeeded || Phase == EBuildPhase::Canceled
```

<a id="sym-911229"></a>

## UE::Text3D::FTextBuilder::BlockingBuild

Plugins/VirtualProduction/Text3D/Source/Text3D/Private/Text3DBuilder.cpp, строка 81 · function

```
void UE::Text3D::FTextBuilder::BlockingBuild()
```

AST · строки 81–93

```
83 Вызывает TRACE_CPUPROFILER_EVENT_SCOPE(Text3D::BlockingBuild)
85 Объявляет — FScopedLog ScopedLog;
86 Вызывает UE_LOGF(LogText3D, VeryVerbose, "%lsPerforming BLOCKING build for '%ls'...", ScopedLog.GetLogPrefix(), *GetDebugName())
88 Записывает в bUseBlockingBuild значение true
89 Записывает в StarvedFrames значение 0
90 Вызывает BudgetEnd.Reset()
91 Вызывает TempPhaseLimit.Reset()
92 Вызывает BuildInternal()
```

<a id="sym-911230"></a>

## UE::Text3D::FTextBuilder::Update

Plugins/VirtualProduction/Text3D/Source/Text3D/Private/Text3DBuilder.cpp, строка 95 · function

```
void UE::Text3D::FTextBuilder::Update(const FUpdateParams & InParams)
```

AST · строки 95–146

```
97 Если (IsComplete())
99   Завершает вызов без значения
102 Если (Flags == EText3DRendererFlags::None)
104   Вызывает Finish()
105   Завершает вызов без значения
108 Если (GetUseBlockingBuild())
110   Вызывает BlockingBuild()
111   Завершает вызов без значения
114 Вызывает TRACE_CPUPROFILER_EVENT_SCOPE(Text3D::IncrementalBuild)
115 Записывает в BudgetEnd значение InParams.BudgetEnd
116 Записывает в TempPhaseLimit значение InParams.TempMaxUpdatePhase
118 Если (!IsWithinPhaseLimit())
121   Завершает вызов без значения
124 Если (InParams.bBuildTimeExceeded)
126   Если (StarvedFrames++ < InParams.MaxStarvedFrames)
128     Завершает вызов без значения
131   Вызывает UE_LOGF(LogText3D, VeryVerbose, "%lsIncremental build is out of budget but has starved for more than %d frames. Forcing build..." , FScopedLog().GetLogPrefix() , InParams.MaxStarvedFrames)
136 Объявляет — FScopedLog ScopedLog;
137 Вызывает UE_LOGF(LogText3D, VeryVerbose, "%lsPerforming incremental build for '%ls'...", ScopedLog.GetLogPrefix(), *GetDebugName())
138 Записывает в StarvedFrames значение 0
140 Объявляет — const EBuildResult Result = BuildInternal();
141 Если (Result == EBuildResult::OutOfBudget)
143   Вызывает UE_LOGF(LogText3D, VeryVerbose, "%lsBuild ran out of budget. Continuing next frame", FScopedLog().GetLogPrefix())
144   Записывает в InParams.bBuildTimeExceeded значение true
```

<a id="sym-911231"></a>

## UE::Text3D::FTextBuilder::CancelBuild

Plugins/VirtualProduction/Text3D/Source/Text3D/Private/Text3DBuilder.cpp, строка 148 · function

```
void UE::Text3D::FTextBuilder::CancelBuild()
```

AST · строки 148–155

```
150 Вызывает Component->CancelBuild()
152 Вызывает Extensions.Reset()
153 Записывает в ExtensionIndex значение INDEX_NONE
154 Записывает в Phase значение EBuildPhase::Canceled
```

<a id="sym-911232"></a>

## UE::Text3D::FTextBuilder::OnObjectsReplaced

Plugins/VirtualProduction/Text3D/Source/Text3D/Private/Text3DBuilder.cpp, строка 157 · function

```
void UE::Text3D::FTextBuilder::OnObjectsReplaced(const TMap<UObject *,UObject * > & InReplacementMap)
```

AST · строки 157–171

```
159 Если (UObject* const* TargetObject = InReplacementMap.Find(Component))
161   Записывает в Component значение Cast<UText3DComponent>(*TargetObject)
164 Перебор — for (FExtensionElement& Extension : Extensions)
166   Если (UObject* const* TargetObject = InReplacementMap.Find(Extension.Object))
168     Записывает в Extension.Object значение Cast<UText3DExtensionBase>(*TargetObject)
```

<a id="sym-911233"></a>

## UE::Text3D::FTextBuilder::AddReferencedObjects

Plugins/VirtualProduction/Text3D/Source/Text3D/Private/Text3DBuilder.cpp, строка 173 · function

```
void UE::Text3D::FTextBuilder::AddReferencedObjects(FReferenceCollector & InCollector)
```

AST · строки 173–181

```
175 Вызывает InCollector.AddReferencedObject(Component)
177 Перебор — for (FExtensionElement& Extension : Extensions)
179   Вызывает InCollector.AddReferencedObject(Extension.Object)
```

<a id="sym-911234"></a>

## UE::Text3D::FTextBuilder::IsInRenderingPhases

Plugins/VirtualProduction/Text3D/Source/Text3D/Private/Text3DBuilder.cpp, строка 183 · function

```
bool UE::Text3D::FTextBuilder::IsInRenderingPhases() const
```

AST · строки 183–187

```
185 Возвращает Phase >= EBuildPhase::PreRendererUpdate && Phase <= EBuildPhase::PostRendererUpdate
```

<a id="sym-911235"></a>

## UE::Text3D::FTextBuilder::BuildInternal

Plugins/VirtualProduction/Text3D/Source/Text3D/Private/Text3DBuilder.cpp, строка 189 · function

```
EBuildResult UE::Text3D::FTextBuilder::BuildInternal()
```

AST · строки 189–238

```
191 Вызывает UE_LOGF(LogText3D, VeryVerbose, "%lsPerforming Build. Current Status: %ls", FScopedLog().GetLogPrefix(), *GetDebugStatus())
193 Объявляет — EBuildResult Result;
195 Выбор ветви — switch (Phase)
197   Ветка EBuildPhase::NotStarted
198     Записывает в Result значение PrepareComponent()
199     Если (Extensions.IsEmpty())
201       Вызывает Finish()
202       Возвращает EBuildResult::BuildCompleted
204     Выходит из ближайшего цикла или switch — break;
206   Ветка EBuildPhase::PrepareExtensions
207     Записывает в Result значение PrepareExtensions()
208     Выходит из ближайшего цикла или switch — break;
210   Ветка EBuildPhase::PreRendererUpdate
211     Записывает в Result значение PreRendererUpdate()
212     Выходит из ближайшего цикла или switch — break;
214   Ветка EBuildPhase::RendererUpdate
215     Записывает в Result значение RendererUpdate()
216     Выходит из ближайшего цикла или switch — break;
218   Ветка EBuildPhase::PostRendererUpdate
219     Записывает в Result значение PostRendererUpdate()
220     Выходит из ближайшего цикла или switch — break;
222   Ветка EBuildPhase::Succeeded
223     Вызывает Finish()
224     Возвращает EBuildResult::BuildCompleted
226   Ветка default
227   Ветка EBuildPhase::Canceled
228     Вызывает CancelBuild()
229     Возвращает EBuildResult::BuildCompleted
233 Если (Result == EBuildResult::PhaseCompleted)
235   Возвращает Next()
237 Возвращает Result
```

<a id="sym-911236"></a>

## UE::Text3D::FTextBuilder::IsWithinPhaseLimit

Plugins/VirtualProduction/Text3D/Source/Text3D/Private/Text3DBuilder.cpp, строка 240 · function

```
bool UE::Text3D::FTextBuilder::IsWithinPhaseLimit() const
```

AST · строки 240–243

```
242 Возвращает !TempPhaseLimit.IsSet() || Phase <= *TempPhaseLimit
```

<a id="sym-911237"></a>

## UE::Text3D::FTextBuilder::IsWithinBudget

Plugins/VirtualProduction/Text3D/Source/Text3D/Private/Text3DBuilder.cpp, строка 245 · function

```
bool UE::Text3D::FTextBuilder::IsWithinBudget() const
```

AST · строки 245–251

```
248 Объявляет — const bool bWithinBudget = bSkipNextBudgetCheck || !BudgetEnd.IsSet() || FPlatformTime::Cycles64() <= *BudgetEnd;
249 Записывает в bSkipNextBudgetCheck значение false
250 Возвращает bWithinBudget
```

<a id="sym-911238"></a>

## UE::Text3D::FTextBuilder::IterateExtensions

Plugins/VirtualProduction/Text3D/Source/Text3D/Private/Text3DBuilder.cpp, строка 253 · function

```
EBuildResult UE::Text3D::FTextBuilder::IterateExtensions(TFunctionRef<bool (FExtensionElement &)> InFunc)
```

AST · строки 253–273

```
255 Тело цикла — do
257   Если (Extensions.IsValidIndex(ExtensionIndex))
259     Объявляет — FExtensionElement& Extension = Extensions[ExtensionIndex];
260     Записывает в Extension.bActive значение Extension.bActive && InFunc(Extension)
262     Записывает в bSkipNextBudgetCheck значение !Extension.bActive
263     Операция — ++ExtensionIndex
265   Иначе
267     Возвращает EBuildResult::PhaseCompleted
255 Условие продолжения — (IsWithinBudget())
272 Возвращает EBuildResult::OutOfBudget
```

<a id="sym-911239"></a>

## UE::Text3D::FTextBuilder::PrepareComponent

Plugins/VirtualProduction/Text3D/Source/Text3D/Private/Text3DBuilder.cpp, строка 275 · function

```
EBuildResult UE::Text3D::FTextBuilder::PrepareComponent()
```

AST · строки 275–322

```
277 Вызывает TRACE_CPUPROFILER_EVENT_SCOPE(Text3D::PrepareComponent)
279 Записывает в CurrentFlag значение 1
280 Вызывает Extensions.Reset()
282 Если (!Component->BeginBuild(&Flags))
284   Возвращает EBuildResult::BuildCompleted
290 Объявляет — TArray<UText3DExtensionBase*, TInlineAllocator<8>> DiscoveredExtensions;
291 Вызывает DiscoveredExtensions.Reset()
293 Вызывает Component->GatherExtensions(DiscoveredExtensions)
294 Если (DiscoveredExtensions.IsEmpty())
296   Возвращает EBuildResult::BuildCompleted
299 Вызывает Extensions.Reserve(DiscoveredExtensions.Num())
300 Перебор — for (UText3DExtensionBase* Extension : DiscoveredExtensions)
302   Объявляет — FExtensionElement& ExtensionElement = Extensions.AddDefaulted_GetRef();
303   Записывает в ExtensionElement.Object значение Extension
307 Вызывает Extensions.StableSort( [](const FExtensionElement& A, const FExtensionElement& B)->bool { return A.Object->GetUpdatePriority() < B.Object->GetUpdatePriority(); })
313 Записывает в FlagsLeft значение Flags
315 Перебор — for (FExtensionElement& Extension : Extensions)
317   Записывает в Extension.PreRendererFlagsLeft значение Flags
318   Записывает в Extension.PostRendererFlagsLeft значение Flags
321 Возвращает EBuildResult::PhaseCompleted
```

<a id="sym-911240"></a>

## UE::Text3D::FTextBuilder::PrepareComponent::__anon0d3db7670102

Plugins/VirtualProduction/Text3D/Source/Text3D/Private/Text3DBuilder.cpp, строка 309 · function

```
bool UE::Text3D::FTextBuilder::PrepareComponent::__anon0d3db7670102(const FExtensionElement& A, const FExtensionElement& B)
```

Лямбда AST · строки 309–311

```
308 Захват лямбды — []
310 Возвращает A.Object->GetUpdatePriority() < B.Object->GetUpdatePriority()
```

<a id="sym-911241"></a>

## UE::Text3D::FTextBuilder::PrepareExtensions

Plugins/VirtualProduction/Text3D/Source/Text3D/Private/Text3DBuilder.cpp, строка 324 · function

```
EBuildResult UE::Text3D::FTextBuilder::PrepareExtensions()
```

AST · строки 324–334

```
326 Вызывает TRACE_CPUPROFILER_EVENT_SCOPE(Text3D::PrepareExtensions)
328 Возвращает IterateExtensions( [Flags=Flags](FExtensionElement& InExtension) { InExtension.Object->PrepareBuild(Flags); return true; })
```

<a id="sym-911242"></a>

## UE::Text3D::FTextBuilder::PrepareExtensions::__anon0d3db7670202

Plugins/VirtualProduction/Text3D/Source/Text3D/Private/Text3DBuilder.cpp, строка 330 · function

```
UE::Text3D::FTextBuilder::PrepareExtensions::__anon0d3db7670202(FExtensionElement& InExtension)
```

Лямбда AST · строки 330–333

```
329 Захват лямбды — [Flags=Flags]
331 Вызывает InExtension.Object->PrepareBuild(Flags)
332 Возвращает true
```

<a id="sym-911243"></a>

## UE::Text3D::FTextBuilder::PreRendererUpdate

Plugins/VirtualProduction/Text3D/Source/Text3D/Private/Text3DBuilder.cpp, строка 336 · function

```
EBuildResult UE::Text3D::FTextBuilder::PreRendererUpdate()
```

AST · строки 336–359

```
338 Вызывает TRACE_CPUPROFILER_EVENT_SCOPE(Text3D::PreRendererUpdate)
340 Возвращает IterateExtensions( [this](FExtensionElement& InExtension) { const EText3DRendererFlags Flag = static_cast<EText3DRendererFlags>(CurrentFlag); if (!EnumHasAnyFlags(InExtension.PreRendererFlagsLeft, Flag)) { return true; } EnumRemoveFlags(InExtension.PreRendererFlagsLeft, Flag); const UE::Text3D::Renderer::FUpdateParameters Parameters { .UpdateFlags = Flags, .CurrentFlag = Flag, .bIsLastFlag = InExtension.PreRendererFlagsLeft == EText3DRendererFlags::None }; const EText3DExtensionResult Result = InExtension.Object->PreRendererUpdate(Parameters); return Result == EText3DExtensionResult::Active; })
```

<a id="sym-911244"></a>

## UE::Text3D::FTextBuilder::PreRendererUpdate::__anon0d3db7670302

Plugins/VirtualProduction/Text3D/Source/Text3D/Private/Text3DBuilder.cpp, строка 342 · function

```
UE::Text3D::FTextBuilder::PreRendererUpdate::__anon0d3db7670302(FExtensionElement& InExtension)
```

Лямбда AST · строки 342–358

```
341 Захват лямбды — [this]
343 Объявляет — const EText3DRendererFlags Flag = static_cast<EText3DRendererFlags>(CurrentFlag);
344 Если (!EnumHasAnyFlags(InExtension.PreRendererFlagsLeft, Flag))
346   Возвращает true
348 Вызывает EnumRemoveFlags(InExtension.PreRendererFlagsLeft, Flag)
350 Объявляет — const UE::Text3D::Renderer::FUpdateParameters Parameters { .UpdateFlags = Flags, .CurrentFlag = Flag, .bIsLastFlag = InExtension.PreRendererFlagsLeft == EText3DRendererFlags::None };
356 Объявляет — const EText3DExtensionResult Result = InExtension.Object->PreRendererUpdate(Parameters);
357 Возвращает Result == EText3DExtensionResult::Active
```

<a id="sym-911245"></a>

## UE::Text3D::FTextBuilder::RendererUpdate

Plugins/VirtualProduction/Text3D/Source/Text3D/Private/Text3DBuilder.cpp, строка 361 · function

```
EBuildResult UE::Text3D::FTextBuilder::RendererUpdate()
```

AST · строки 361–385

```
363 Если (!Component->TextRenderer)
365   Возвращает EBuildResult::PhaseCompleted
368 Вызывает TRACE_CPUPROFILER_EVENT_SCOPE(Text3D::RendererUpdate)
370 Объявляет — const EText3DRendererFlags Flag = static_cast<EText3DRendererFlags>(CurrentFlag);
371 Если (!EnumHasAnyFlags(FlagsLeft, Flag))
373   Возвращает EBuildResult::PhaseCompleted
375 Вызывает EnumRemoveFlags(FlagsLeft, Flag)
377 Объявляет — const UE::Text3D::Renderer::FUpdateParameters Parameters { .UpdateFlags = Flags, .CurrentFlag = Flag, .bIsLastFlag = FlagsLeft == EText3DRendererFlags::None };
383 Вызывает Component->TextRenderer->Update(Parameters)
384 Возвращает EBuildResult::PhaseCompleted
```

<a id="sym-911246"></a>

## UE::Text3D::FTextBuilder::PostRendererUpdate

Plugins/VirtualProduction/Text3D/Source/Text3D/Private/Text3DBuilder.cpp, строка 387 · function

```
EBuildResult UE::Text3D::FTextBuilder::PostRendererUpdate()
```

AST · строки 387–433

```
389 Вызывает TRACE_CPUPROFILER_EVENT_SCOPE(Text3D::PostRendererUpdate)
391 Объявляет — const EBuildResult Result = IterateExtensions( [this](FExtensionElement& InExtension) { const EText3DRendererFlags Flag = static_cast<EText3DRendererFlags>(CurrentFlag); if (!EnumHasAnyFlags(InExtension.PostRendererFlagsLeft, Flag)) { return true; } EnumRemoveFlags(InExtension.PostRendererFlagsLeft, Flag); const UE::Text3D::Renderer::FUpdateParameters Parameters { .UpdateFlags = Flags, .CurrentFlag = Flag, .bIsLastFlag = InExtension.PostRendererFlagsLeft == EText3DRendererFlags::None }; const EText3DExtensionResult Result = InExtension.Object->PostRendererUpdate(Parameters); return Result == EText3DExtensionResult::Active; });
411 Если (Result == EBuildResult::PhaseCompleted)
413   Объявляет — const uint8 BuildFlags = static_cast<uint8>(Flags);
414   Объявляет — const uint8 AllFlags = static_cast<uint8>(EText3DRendererFlags::All);
417   Тело цикла — do
419     Обновляет CurrentFlag операцией <<= с 1
422     Если (CurrentFlag > AllFlags)
424       Возвращает EBuildResult::PhaseCompleted
417   Условие продолжения — ((CurrentFlag & BuildFlags) == 0)
430   Записывает в Phase значение static_cast<EBuildPhase>(static_cast<uint8>(EBuildPhase::PreRendererUpdate) - 1)
432 Возвращает Result
```

<a id="sym-911247"></a>

## UE::Text3D::FTextBuilder::PostRendererUpdate::__anon0d3db7670402

Plugins/VirtualProduction/Text3D/Source/Text3D/Private/Text3DBuilder.cpp, строка 393 · function

```
UE::Text3D::FTextBuilder::PostRendererUpdate::__anon0d3db7670402(FExtensionElement& InExtension)
```

Лямбда AST · строки 393–409

```
392 Захват лямбды — [this]
394 Объявляет — const EText3DRendererFlags Flag = static_cast<EText3DRendererFlags>(CurrentFlag);
395 Если (!EnumHasAnyFlags(InExtension.PostRendererFlagsLeft, Flag))
397   Возвращает true
399 Вызывает EnumRemoveFlags(InExtension.PostRendererFlagsLeft, Flag)
401 Объявляет — const UE::Text3D::Renderer::FUpdateParameters Parameters { .UpdateFlags = Flags, .CurrentFlag = Flag, .bIsLastFlag = InExtension.PostRendererFlagsLeft == EText3DRendererFlags::None };
407 Объявляет — const EText3DExtensionResult Result = InExtension.Object->PostRendererUpdate(Parameters);
408 Возвращает Result == EText3DExtensionResult::Active
```

<a id="sym-911248"></a>

## UE::Text3D::FTextBuilder::Next

Plugins/VirtualProduction/Text3D/Source/Text3D/Private/Text3DBuilder.cpp, строка 435 · function

```
EBuildResult UE::Text3D::FTextBuilder::Next()
```

AST · строки 435–451

```
437 Записывает в ExtensionIndex значение 0
438 Записывает в Phase значение static_cast<EBuildPhase>(static_cast<uint8>(Phase) + 1)
440 Если (!IsWithinPhaseLimit())
442   Возвращает EBuildResult::PhaseCompleted
445 Если (IsWithinBudget())
447   Возвращает BuildInternal()
450 Возвращает EBuildResult::OutOfBudget
```

<a id="sym-911249"></a>

## UE::Text3D::FTextBuilder::Finish

Plugins/VirtualProduction/Text3D/Source/Text3D/Private/Text3DBuilder.cpp, строка 453 · function

```
void UE::Text3D::FTextBuilder::Finish()
```

AST · строки 453–463

```
455 Вызывает TRACE_CPUPROFILER_EVENT_SCOPE(Text3D::FinishBuild)
456 Вызывает Component->FinishBuild(Flags)
458 Вызывает Extensions.Reset()
459 Записывает в ExtensionIndex значение INDEX_NONE
460 Записывает в Phase значение EBuildPhase::Succeeded
462 Вызывает UE_LOGF(LogText3D, VeryVerbose, "%lsText3D Builder Finished.", FScopedLog().GetLogPrefix())
```

<a id="sym-911250"></a>

## UE::Text3D::FTextBuilder::FTextBuilder

Plugins/VirtualProduction/Text3D/Source/Text3D/Private/Text3DBuilder.h, строка 60 · prototype

```
UE::Text3D::FTextBuilder::FTextBuilder(UText3DComponent * InComponent)
```

[Разбор связанной реализации](symbols-0912.md#sym-911223)

<a id="sym-911251"></a>

## UE::Text3D::FTextBuilder::PrepareFlags

Plugins/VirtualProduction/Text3D/Source/Text3D/Private/Text3DBuilder.h, строка 66 · prototype

```
bool UE::Text3D::FTextBuilder::PrepareFlags(EText3DRendererFlags InFlags)
```

[Разбор связанной реализации](symbols-0912.md#sym-911224)

Комментарий исходника

```
Adds the given renderer flags to this builder. Should only be done for builders that have not started yet.
@return true if flags were added or false if nothing happened because the builder is already in progress.
```

<a id="sym-911252"></a>

## UE::Text3D::FTextBuilder::GetComponent

Plugins/VirtualProduction/Text3D/Source/Text3D/Private/Text3DBuilder.h, строка 68 · function

```
UText3DComponent * UE::Text3D::FTextBuilder::GetComponent() const
```

AST · строки 68–71

```
70 Возвращает Component
```

<a id="sym-911253"></a>

## UE::Text3D::FTextBuilder::GetFlags

Plugins/VirtualProduction/Text3D/Source/Text3D/Private/Text3DBuilder.h, строка 73 · function

```
EText3DRendererFlags UE::Text3D::FTextBuilder::GetFlags() const
```

AST · строки 73–76

```
75 Возвращает Flags
```

<a id="sym-911254"></a>

## UE::Text3D::FTextBuilder::GetPhase

Plugins/VirtualProduction/Text3D/Source/Text3D/Private/Text3DBuilder.h, строка 78 · function

```
EBuildPhase UE::Text3D::FTextBuilder::GetPhase() const
```

AST · строки 78–81

```
80 Возвращает Phase
```

<a id="sym-911255"></a>

## UE::Text3D::FTextBuilder::GetDebugName

Plugins/VirtualProduction/Text3D/Source/Text3D/Private/Text3DBuilder.h, строка 84 · prototype

```
FString UE::Text3D::FTextBuilder::GetDebugName() const
```

[Разбор связанной реализации](symbols-0912.md#sym-911225)

Комментарий исходника

```
Gets a debug string to identify the builder
```

<a id="sym-911256"></a>

## UE::Text3D::FTextBuilder::GetDebugStatus

Plugins/VirtualProduction/Text3D/Source/Text3D/Private/Text3DBuilder.h, строка 87 · prototype

```
FString UE::Text3D::FTextBuilder::GetDebugStatus() const
```

[Разбор связанной реализации](symbols-0912.md#sym-911226)

Комментарий исходника

```
Gets a debug string to identify the builder
```

<a id="sym-911257"></a>

## UE::Text3D::FTextBuilder::IsInProgress

Plugins/VirtualProduction/Text3D/Source/Text3D/Private/Text3DBuilder.h, строка 90 · prototype

```
bool UE::Text3D::FTextBuilder::IsInProgress() const
```

[Разбор связанной реализации](symbols-0912.md#sym-911227)

Комментарий исходника

```
Returns true if the builder is currently in progress (i.e. between not-started and completed)
```

<a id="sym-911258"></a>

## UE::Text3D::FTextBuilder::IsComplete

Plugins/VirtualProduction/Text3D/Source/Text3D/Private/Text3DBuilder.h, строка 93 · prototype

```
bool UE::Text3D::FTextBuilder::IsComplete() const
```

[Разбор связанной реализации](symbols-0912.md#sym-911228)

Комментарий исходника

```
Returns true if the builder has completed building the component
```

<a id="sym-911259"></a>

## UE::Text3D::FTextBuilder::GetUseBlockingBuild

Plugins/VirtualProduction/Text3D/Source/Text3D/Private/Text3DBuilder.h, строка 95 · function

```
bool UE::Text3D::FTextBuilder::GetUseBlockingBuild() const
```

AST · строки 95–98

```
97 Возвращает bUseBlockingBuild
```

<a id="sym-911260"></a>

## UE::Text3D::FTextBuilder::SetUseBlockingBuild

Plugins/VirtualProduction/Text3D/Source/Text3D/Private/Text3DBuilder.h, строка 100 · function

```
void UE::Text3D::FTextBuilder::SetUseBlockingBuild(bool bInUseBlockingBuild)
```

Выполняет присваивание bUseBlockingBuild из bInUseBlockingBuild. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 100–103

```
102 Записывает в bUseBlockingBuild значение bInUseBlockingBuild
```

<a id="sym-911261"></a>

## UE::Text3D::FTextBuilder::BlockingBuild

Plugins/VirtualProduction/Text3D/Source/Text3D/Private/Text3DBuilder.h, строка 106 · prototype

```
void UE::Text3D::FTextBuilder::BlockingBuild()
```

[Разбор связанной реализации](symbols-0912.md#sym-911229)

Комментарий исходника

```
Fully starts / resumes and finishes the build
```

<a id="sym-911262"></a>

## UE::Text3D::FTextBuilder::Update

Plugins/VirtualProduction/Text3D/Source/Text3D/Private/Text3DBuilder.h, строка 120 · prototype

```
void UE::Text3D::FTextBuilder::Update(const FUpdateParams & InParams)
```

[Разбор связанной реализации](symbols-0912.md#sym-911230)

Комментарий исходника

```
Builds the component every call with a budget end and update phase
```

<a id="sym-911263"></a>

## UE::Text3D::FTextBuilder::CancelBuild

Plugins/VirtualProduction/Text3D/Source/Text3D/Private/Text3DBuilder.h, строка 123 · prototype

```
void UE::Text3D::FTextBuilder::CancelBuild()
```

[Разбор связанной реализации](symbols-0912.md#sym-911231)

Комментарий исходника

```
Cancels the build
```

<a id="sym-911264"></a>

## UE::Text3D::FTextBuilder::OnObjectsReplaced

Plugins/VirtualProduction/Text3D/Source/Text3D/Private/Text3DBuilder.h, строка 126 · prototype

```
void UE::Text3D::FTextBuilder::OnObjectsReplaced(const TMap<UObject *,UObject * > & InReplacementMap)
```

[Разбор связанной реализации](symbols-0912.md#sym-911232)

Комментарий исходника

```
Called by the owning text world subsystem when object replacement has taken place
```

<a id="sym-911265"></a>

## UE::Text3D::FTextBuilder::AddReferencedObjects

Plugins/VirtualProduction/Text3D/Source/Text3D/Private/Text3DBuilder.h, строка 129 · prototype

```
void UE::Text3D::FTextBuilder::AddReferencedObjects(FReferenceCollector & InCollector)
```

[Разбор связанной реализации](symbols-0912.md#sym-911233)

Комментарий исходника

```
Called by the owning text world subsystem to gather objects referenced by this builder
```

<a id="sym-911266"></a>

## UE::Text3D::FTextBuilder::IsInRenderingPhases

Plugins/VirtualProduction/Text3D/Source/Text3D/Private/Text3DBuilder.h, строка 133 · prototype

```
bool UE::Text3D::FTextBuilder::IsInRenderingPhases() const
```

[Разбор связанной реализации](symbols-0912.md#sym-911234)

Комментарий исходника

```
Whether the builder is currently in rendering phases
```

<a id="sym-911267"></a>

## UE::Text3D::FTextBuilder::BuildInternal

Plugins/VirtualProduction/Text3D/Source/Text3D/Private/Text3DBuilder.h, строка 136 · prototype

```
EBuildResult UE::Text3D::FTextBuilder::BuildInternal()
```

[Разбор связанной реализации](symbols-0912.md#sym-911235)

Комментарий исходника

```
Calls the appropriate function depending on the current phase
```

<a id="sym-911268"></a>

## UE::Text3D::FTextBuilder::IsWithinPhaseLimit

Plugins/VirtualProduction/Text3D/Source/Text3D/Private/Text3DBuilder.h, строка 139 · prototype

```
bool UE::Text3D::FTextBuilder::IsWithinPhaseLimit() const
```

[Разбор связанной реализации](symbols-0912.md#sym-911236)

Комментарий исходника

```
Returns true if the current phase of the build is still less than or equal to the limit, or always true if no limit is set
```

<a id="sym-911269"></a>

## UE::Text3D::FTextBuilder::IsWithinBudget

Plugins/VirtualProduction/Text3D/Source/Text3D/Private/Text3DBuilder.h, строка 142 · prototype

```
bool UE::Text3D::FTextBuilder::IsWithinBudget() const
```

[Разбор связанной реализации](symbols-0912.md#sym-911237)

Комментарий исходника

```
Returns true if the current cycles is less than the budgeted end cycle or if no budget has been set at all
```

<a id="sym-911270"></a>

## UE::Text3D::FTextBuilder::IterateExtensions

Plugins/VirtualProduction/Text3D/Source/Text3D/Private/Text3DBuilder.h, строка 144 · prototype

```
EBuildResult UE::Text3D::FTextBuilder::IterateExtensions(TFunctionRef<bool (FExtensionElement &)> InFunc)
```

[Разбор связанной реализации](symbols-0912.md#sym-911238)

<a id="sym-911271"></a>

## UE::Text3D::FTextBuilder::PrepareComponent

Plugins/VirtualProduction/Text3D/Source/Text3D/Private/Text3DBuilder.h, строка 147 · prototype

```
EBuildResult UE::Text3D::FTextBuilder::PrepareComponent()
```

[Разбор связанной реализации](symbols-0912.md#sym-911239)

Комментарий исходника

```
Phase 1 - calls BeginBuild on the component and gathers the component's extensions
```

<a id="sym-911272"></a>

## UE::Text3D::FTextBuilder::PrepareExtensions

Plugins/VirtualProduction/Text3D/Source/Text3D/Private/Text3DBuilder.h, строка 150 · prototype

```
EBuildResult UE::Text3D::FTextBuilder::PrepareExtensions()
```

[Разбор связанной реализации](symbols-0912.md#sym-911241)

Комментарий исходника

```
Phase 2- calls PrepareBuild on the extensions
```

<a id="sym-911273"></a>

## UE::Text3D::FTextBuilder::PreRendererUpdate

Plugins/VirtualProduction/Text3D/Source/Text3D/Private/Text3DBuilder.h, строка 153 · prototype

```
EBuildResult UE::Text3D::FTextBuilder::PreRendererUpdate()
```

[Разбор связанной реализации](symbols-0912.md#sym-911243)

Комментарий исходника

```
Phase 3 - calls PreRendererUpdate on the extensions for a single renderer flag
```

<a id="sym-911274"></a>

## UE::Text3D::FTextBuilder::RendererUpdate

Plugins/VirtualProduction/Text3D/Source/Text3D/Private/Text3DBuilder.h, строка 156 · prototype

```
EBuildResult UE::Text3D::FTextBuilder::RendererUpdate()
```

[Разбор связанной реализации](symbols-0912.md#sym-911245)

Комментарий исходника

```
Phase 4 - calls Update on the component's renderer for a single renderer flag
```

<a id="sym-911275"></a>

## UE::Text3D::FTextBuilder::PostRendererUpdate

Plugins/VirtualProduction/Text3D/Source/Text3D/Private/Text3DBuilder.h, строка 163 · prototype

```
EBuildResult UE::Text3D::FTextBuilder::PostRendererUpdate()
```

[Разбор связанной реализации](symbols-0912.md#sym-911246)

Комментарий исходника

```
Phase 5 - calls PostRendererUpdate on the extensions for a single renderer flag 
Once this phase finishes, the next available renderer flag is gotten and if available, build loops back to Phase 3.
If there's no available renderer flag left the build finishes.
```

<a id="sym-911276"></a>

## UE::Text3D::FTextBuilder::Next

Plugins/VirtualProduction/Text3D/Source/Text3D/Private/Text3DBuilder.h, строка 166 · prototype

```
EBuildResult UE::Text3D::FTextBuilder::Next()
```

[Разбор связанной реализации](symbols-0912.md#sym-911248)

Комментарий исходника

```
Called to move onto the next phase
```

<a id="sym-911277"></a>

## UE::Text3D::FTextBuilder::Finish

Plugins/VirtualProduction/Text3D/Source/Text3D/Private/Text3DBuilder.h, строка 169 · prototype

```
void UE::Text3D::FTextBuilder::Finish()
```

[Разбор связанной реализации](symbols-0912.md#sym-911249)

Комментарий исходника

```
Called when the build has completed
```

<a id="sym-911278"></a>

## UText3DComponent::UText3DComponent

Plugins/VirtualProduction/Text3D/Source/Text3D/Private/Text3DComponent.cpp, строка 41 · function

```
UText3DComponent::UText3DComponent()
```

AST · строки 41–66

```
43 Объявляет — const UText3DProjectSettings* Settings = UText3DProjectSettings::Get();
45 Записывает в Font значение Settings->GetFallbackFont()
46 Вызывает RefreshTypeface()
48 Записывает в Text значение LOCTEXT("DefaultText", "Text")
51 Записывает в TextRendererClass значение UText3DStaticMeshesRenderer::StaticClass()
54 Записывает в TokenExtension значение CreateDefaultSubobject<UText3DTokenExtensionBase, UText3DDefaultTokenExtension>(TEXT("TemplateExtension"))
55 Записывает в StyleExtension значение CreateDefaultSubobject<UText3DStyleExtensionBase, UText3DDefaultStyleExtension>(TEXT("StyleExtension"))
56 Записывает в MaterialExtension значение CreateDefaultSubobject<UText3DMaterialExtensionBase, UText3DDefaultMaterialExtension>(TEXT("MaterialExtension"))
57 Записывает в GeometryExtension значение CreateDefaultSubobject<UText3DGeometryExtensionBase, UText3DDefaultGeometryExtension>(TEXT("GeometryExtension"))
58 Записывает в LayoutExtension значение CreateDefaultSubobject<UText3DLayoutExtensionBase, UText3DDefaultLayoutExtension>(TEXT("LayoutExtension"))
59 Записывает в RenderingExtension значение CreateDefaultSubobject<UText3DRenderingExtensionBase, UText3DDefaultRenderingExtension>(TEXT("RenderingExtension"))
60 Записывает в CharacterExtension значение CreateDefaultSubobject<UText3DCharacterExtensionBase, UText3DDefaultCharacterExtension>(TEXT("CharacterExtension"))
62 Если (!IsTemplate(RF_ClassDefaultObject))
64   Вызывает TransformUpdated.AddUObject(this, &UText3DComponent::OnComponentTransformed)
```

<a id="sym-911279"></a>

## UText3DComponent::OnComponentCreated

Plugins/VirtualProduction/Text3D/Source/Text3D/Private/Text3DComponent.cpp, строка 68 · function

```
void UText3DComponent::OnComponentCreated()
```

AST · строки 68–76

```
70 Вызывает Super::OnComponentCreated()
71 Если (TextRenderer)
73   Вызывает TextRenderer->Create()
75 Вызывает RequestUpdate(EText3DRendererFlags::All)
```

<a id="sym-911280"></a>

## UText3DComponent::OnComponentDestroyed

Plugins/VirtualProduction/Text3D/Source/Text3D/Private/Text3DComponent.cpp, строка 78 · function

```
void UText3DComponent::OnComponentDestroyed(bool bInDestroyingHierarchy)
```

AST · строки 78–99

```
80 Вызывает Super::OnComponentDestroyed(bInDestroyingHierarchy)
82 Если (UText3DBuildSystem* BuildSystem = UText3DBuildSystem::Get(this))
84   Вызывает BuildSystem->RemoveTextBuild(this)
87 Если (GUndo)
89   Если (TextRenderer)
91     Вызывает TextRenderer->Modify()
92     Вызывает TextRenderer->Clear()
93     Вызывает TextRenderer->Destroy()
94     Записывает в TextRenderer значение nullptr
98 Вызывает TransformUpdated.RemoveAll(this)
```

<a id="sym-911281"></a>

## UText3DComponent::PostLoad

Plugins/VirtualProduction/Text3D/Source/Text3D/Private/Text3DComponent.cpp, строка 101 · function

```
void UText3DComponent::PostLoad()
```

AST · строки 101–109

```
103 Вызывает Super::PostLoad()
104 Вызывает RefreshTypeface()
107 Объявляет — const bool bImmediateUpdate = false;
108 Вызывает RequestUpdate(EText3DRendererFlags::All, bImmediateUpdate)
```

<a id="sym-911282"></a>

## UText3DComponent::RequestUpdate

Plugins/VirtualProduction/Text3D/Source/Text3D/Private/Text3DComponent.cpp, строка 111 · function

```
void UText3DComponent::RequestUpdate(EText3DRendererFlags InFlags,bool bInImmediateUpdate)
```

AST · строки 111–127

```
113 Если (InFlags != EText3DRendererFlags::None && !IsTemplate(RF_ClassDefaultObject))
115   Если (IsRegistered())
117     Если (UText3DBuildSystem* const BuildSystem = UText3DBuildSystem::Get(this))
119       Вызывает BuildSystem->RequestTextBuild(this, InFlags, bInImmediateUpdate)
122   Иначе
124     Вызывает EnumAddFlags(PreRegisterUpdateFlags, InFlags)
```

<a id="sym-911283"></a>

## UText3DComponent::GetTypeFaceIndex

Plugins/VirtualProduction/Text3D/Source/Text3D/Private/Text3DComponent.cpp, строка 129 · function

```
int32 UText3DComponent::GetTypeFaceIndex() const
```

AST · строки 129–148

```
131 Объявляет — int32 TypefaceIndex = INDEX_NONE;
133 Если (Font)
135   Объявляет — TArrayView<const FTypefaceEntry> Fonts = GetAvailableTypefaces();
137   Цикл — for (int32 Index = 0; Index < Fonts.Num(); Index++)
139     Если (Typeface == Fonts[Index].Name)
141       Записывает в TypefaceIndex значение Index
142       Выходит из ближайшего цикла или switch — break;
147 Возвращает TypefaceIndex
```

<a id="sym-911284"></a>

## UText3DComponent::GetTypeFaceEntry

Plugins/VirtualProduction/Text3D/Source/Text3D/Private/Text3DComponent.cpp, строка 150 · function

```
const FTypefaceEntry * UText3DComponent::GetTypeFaceEntry() const
```

AST · строки 150–166

```
152 Если (Font)
154   Объявляет — TArrayView<const FTypefaceEntry> Fonts = GetAvailableTypefaces();
156   Цикл — for (int32 Index = 0; Index < Fonts.Num(); Index++)
158     Если (Typeface == Fonts[Index].Name)
160       Возвращает &Fonts[Index]
165 Возвращает nullptr
```

<a id="sym-911285"></a>

## UText3DComponent::IsTypefaceAvailable

Plugins/VirtualProduction/Text3D/Source/Text3D/Private/Text3DComponent.cpp, строка 168 · function

```
bool UText3DComponent::IsTypefaceAvailable(FName InTypeface) const
```

AST · строки 168–179

```
170 Перебор — for (const FTypefaceEntry& TypefaceElement : GetAvailableTypefaces())
172   Если (InTypeface == TypefaceElement.Name)
174     Возвращает true
178 Возвращает false
```

<a id="sym-911286"></a>

## UText3DComponent::GetAvailableTypefaces

Plugins/VirtualProduction/Text3D/Source/Text3D/Private/Text3DComponent.cpp, строка 181 · function

```
TArrayView<const FTypefaceEntry> UText3DComponent::GetAvailableTypefaces() const
```

AST · строки 181–192

```
183 Если (Font)
185   Если (const FCompositeFont* CompositeFont = Font->GetCompositeFont())
187     Возвращает CompositeFont->DefaultTypeface.Fonts
191 Возвращает {}
```

<a id="sym-911287"></a>

## UText3DComponent::RefreshTypeface

Plugins/VirtualProduction/Text3D/Source/Text3D/Private/Text3DComponent.cpp, строка 194 · function

```
void UText3DComponent::RefreshTypeface()
```

AST · строки 194–217

```
196 Если (Font)
198   Объявляет — TArrayView<const FTypefaceEntry> Fonts = GetAvailableTypefaces();
199   Цикл — for (int32 Index = 0; Index < Fonts.Num(); Index++)
201     Если (Typeface == Fonts[Index].Name)
204       Завершает вызов без значения
208   Если (!Fonts.IsEmpty())
210     Записывает в Typeface значение Fonts[0].Name
212   Иначе
214     Записывает в Typeface значение TEXT("")
```

<a id="sym-911288"></a>

## UText3DComponent::UpdateStatistics

Plugins/VirtualProduction/Text3D/Source/Text3D/Private/Text3DComponent.cpp, строка 219 · function

```
void UText3DComponent::UpdateStatistics()
```

AST · строки 219–250

```
221 Записывает в Statistics значение FText3DStatistics()
223 Объявляет — const FString WordString = GetFormattedText().ToString();
225 Объявляет — const FRegexPattern WordPattern(TEXT("\\S+"));
226 Объявляет — FRegexMatcher Matcher(WordPattern, WordString);
228 Объявляет — int32 PreviousEndIndex = 0;
229 Объявляет — int32 WhitespaceCount = 0;
231 Цикл с условием — while (Matcher.FindNext())
233   Объявляет — const FString Word = Matcher.GetCaptureGroup(0);
235   Если (!Word.IsEmpty())
237     Объявляет — FText3DWordStatistics& WordStatistics = Statistics.Words.Add_GetRef(FText3DWordStatistics());
238     Объявляет — const int32 MatchBegin = Matcher.GetMatchBeginning();
239     Объявляет — const int32 MatchEnd = Matcher.GetMatchEnding();
241     Записывает в WordStatistics.ActualRange значение FTextRange(MatchBegin, MatchEnd)
243     Обновляет WhitespaceCount операцией += с MatchBegin - PreviousEndIndex
245     Записывает в WordStatistics.RenderRange значение FTextRange(MatchBegin - WhitespaceCount, MatchEnd - WhitespaceCount)
247     Записывает в PreviousEndIndex значение MatchEnd
```

<a id="sym-911289"></a>

## UText3DComponent::OnComponentTransformed

Plugins/VirtualProduction/Text3D/Source/Text3D/Private/Text3DComponent.cpp, строка 252 · function

```
void UText3DComponent::OnComponentTransformed(USceneComponent *,EUpdateTransformFlags,ETeleportType)
```

AST · строки 252–271

```
258 Объявляет — const bool bIsZeroScaled = FMath::IsNearlyZero(GetComponentScale().GetMin(), UE_KINDA_SMALL_NUMBER);
260 Если (bIsZeroScaled)
262   Записывает в bZeroScaled значение true
266 Если (bZeroScaled && !bIsZeroScaled)
268   Вызывает RequestUpdate(EText3DRendererFlags::Layout | EText3DRendererFlags::Material)
269   Записывает в bZeroScaled значение false
```

<a id="sym-911290"></a>

## UText3DComponent::IsCompiledFromBlueprint

Plugins/VirtualProduction/Text3D/Source/Text3D/Private/Text3DComponent.cpp, строка 273 · function

```
bool UText3DComponent::IsCompiledFromBlueprint() const
```

AST · строки 273–289

```
275 Цикл — for (const UObject* Object = this; Object != nullptr && Object->GetOuter(); Object = Object->GetOuter())
277   Если (Object->GetClass()->HasAllClassFlags(CLASS_CompiledFromBlueprint))
279     Возвращает true
282   Если (Object->IsA<AActor>())
284     Выходит из ближайшего цикла или switch — break;
288 Возвращает false
```

<a id="sym-911291"></a>

## UText3DComponent::OnRegister

Plugins/VirtualProduction/Text3D/Source/Text3D/Private/Text3DComponent.cpp, строка 291 · function

```
void UText3DComponent::OnRegister()
```

AST · строки 291–295

```
293 Вызывает Super::OnRegister()
294 Вызывает RequestUpdate(PreRegisterUpdateFlags)
```

<a id="sym-911292"></a>

## UText3DComponent::OnUnregister

Plugins/VirtualProduction/Text3D/Source/Text3D/Private/Text3DComponent.cpp, строка 297 · function

```
void UText3DComponent::OnUnregister()
```

Передаёт управление Super::OnUnregister без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 297–300

```
299 Вызывает Super::OnUnregister()
```

<a id="sym-911293"></a>

## UText3DComponent::PostApplyToComponent

Plugins/VirtualProduction/Text3D/Source/Text3D/Private/Text3DComponent.cpp, строка 302 · function

```
void UText3DComponent::PostApplyToComponent()
```

AST · строки 302–306

```
304 Вызывает Super::PostApplyToComponent()
305 Вызывает RequestUpdate(EText3DRendererFlags::All)
```

<a id="sym-911294"></a>

## UText3DComponent::GetComponentInstanceData

Plugins/VirtualProduction/Text3D/Source/Text3D/Private/Text3DComponent.cpp, строка 308 · function

```
TStructOnScope<FActorComponentInstanceData> UText3DComponent::GetComponentInstanceData() const
```

AST · строки 308–311

```
310 Возвращает MakeStructOnScope<FActorComponentInstanceData, FText3DComponentInstanceData>(this)
```

<a id="sym-911295"></a>

## UText3DComponent::Serialize

Plugins/VirtualProduction/Text3D/Source/Text3D/Private/Text3DComponent.cpp, строка 313 · function

```
void UText3DComponent::Serialize(FArchive & InArchive)
```

AST с фрагментами · строки 313–372

```
315 Вызывает InArchive.UsingCustomVersion(FText3DComponentVersion::GUID)
317 Вызывает Super::Serialize(InArchive)
319 Объявляет — const int32 Version = InArchive.CustomVer(FText3DComponentVersion::GUID);
321 Если (Version < FText3DComponentVersion::LatestVersion)
323   Вызывает UE_LOGF(LogText3D, Log, "Text3D : Migrating from %i to %i version", Version, FText3DComponentVersion::LatestVersion)
325   Если (Version < FText3DComponentVersion::Extensions)
327     Ветка препроцессора — #if WITH_EDITORONLY_DATA
328       Вложенное определение — PRAGMA_DISABLE_DEPRECATION_WARNINGS
338       Если (UText3DDefaultGeometryExtension* DefaultGeometryExtension = GetCastedGeometryExtension<UText3DDefaultGeometryExtension>())
340         Вызывает DefaultGeometryExtension->SetExtrude(Extrude_DEPRECATED)
341         Вызывает DefaultGeometryExtension->SetBevel(Bevel_DEPRECATED)
342         Вызывает DefaultGeometryExtension->SetBevelType(BevelType_DEPRECATED)
343         Вызывает DefaultGeometryExtension->SetBevelSegments(BevelSegments_DEPRECATED)
344         Вызывает DefaultGeometryExtension->SetUseOutline(bOutline_DEPRECATED)
345         Вызывает DefaultGeometryExtension->SetOutline(OutlineExpand_DEPRECATED)
348       Если (UText3DDefaultLayoutExtension* DefaultLayoutExtension = GetCastedLayoutExtension<UText3DDefaultLayoutExtension>())
350         Вызывает DefaultLayoutExtension->SetHorizontalAlignment(HorizontalAlignment_DEPRECATED)
351         Вызывает DefaultLayoutExtension->SetVerticalAlignment(VerticalAlignment_DEPRECATED)
352         Вызывает DefaultLayoutExtension->SetTracking(Kerning_DEPRECATED)
353         Вызывает DefaultLayoutExtension->SetLineSpacing(LineSpacing_DEPRECATED)
354         Вызывает DefaultLayoutExtension->SetWordSpacing(WordSpacing_DEPRECATED)
355         Вызывает DefaultLayoutExtension->SetUseMaxWidth(bHasMaxWidth_DEPRECATED)
356         Вызывает DefaultLayoutExtension->SetMaxWidth(MaxWidth_DEPRECATED)
357         Вызывает DefaultLayoutExtension->SetMaxWidthBehavior(MaxWidthHandling_DEPRECATED)
358         Вызывает DefaultLayoutExtension->SetUseMaxHeight(bHasMaxHeight_DEPRECATED)
359         Вызывает DefaultLayoutExtension->SetMaxHeight(MaxHeight_DEPRECATED)
360         Вызывает DefaultLayoutExtension->SetScaleProportionally(bScaleProportionally_DEPRECATED)
363       Если (UText3DDefaultRenderingExtension* DefaultRenderingExtension = GetCastedRenderingExtension<UText3DDefaultRenderingExtension>())
365         Вызывает DefaultRenderingExtension->SetCastShadow(bCastShadow_DEPRECATED)
368       Операция — PRAGMA_ENABLE_DEPRECATION_WARNINGS
```

<a id="sym-911296"></a>

## UText3DComponent::PostEditImport

Plugins/VirtualProduction/Text3D/Source/Text3D/Private/Text3DComponent.cpp, строка 374 · function

```
void UText3DComponent::PostEditImport()
```

AST · строки 374–378

```
376 Вызывает Super::PostEditImport()
377 Вызывает RequestUpdate(EText3DRendererFlags::All)
```

<a id="sym-911297"></a>

## UText3DComponent::PostDuplicate

Plugins/VirtualProduction/Text3D/Source/Text3D/Private/Text3DComponent.cpp, строка 380 · function

```
void UText3DComponent::PostDuplicate(bool bDuplicateForPIE)
```

AST · строки 380–384

```
382 Вызывает Super::PostDuplicate(bDuplicateForPIE)
383 Вызывает RequestUpdate(EText3DRendererFlags::All)
```

<a id="sym-911298"></a>

## UText3DComponent::PostCDOCompiled

Plugins/VirtualProduction/Text3D/Source/Text3D/Private/Text3DComponent.cpp, строка 387 · function

```
void UText3DComponent::PostCDOCompiled(const FPostCDOCompiledContext & InContext)
```

Передаёт управление Super::PostCDOCompiled с аргументами InContext. Сам вызов записан как отдельная инструкция.

AST · строки 387–390

```
389 Вызывает Super::PostCDOCompiled(InContext)
```

<a id="sym-911299"></a>

## UText3DComponent::PostEditChangeProperty

Plugins/VirtualProduction/Text3D/Source/Text3D/Private/Text3DComponent.cpp, строка 392 · function

```
void UText3DComponent::PostEditChangeProperty(FPropertyChangedEvent & PropertyChangedEvent)
```

AST · строки 392–429

```
394 Вызывает Super::PostEditChangeProperty(PropertyChangedEvent)
396 Объявляет — const FName MemberPropertyName = PropertyChangedEvent.GetMemberPropertyName();
398 Объявляет — static const TSet<FName> FontPropertyNames { GET_MEMBER_NAME_CHECKED(UText3DComponent, Font), GET_MEMBER_NAME_CHECKED(UText3DComponent, Typeface) };
404 Объявляет — static const TSet<FName> TextPropertyNames { GET_MEMBER_NAME_CHECKED(UText3DComponent, Text), GET_MEMBER_NAME_CHECKED(UText3DComponent, bEnforceUpperCase), GET_MEMBER_NAME_CHECKED(UText3DComponent, FontSize) };
411 Если (MemberPropertyName == GET_MEMBER_NAME_CHECKED(UText3DComponent, TextRendererClass))
413   Вызывает OnTextRendererClassChanged()
415 Иначе
415   Если (TextPropertyNames.Contains(MemberPropertyName))
417     Вызывает OnTextChanged()
419   Иначе
419     Если (FontPropertyNames.Contains(MemberPropertyName))
421       Вызывает OnFontPropertiesChanged()
423     Иначе
423       Если (MemberPropertyName == GET_MEMBER_NAME_CHECKED(UText3DComponent, LayoutEffects))
425         Объявляет — EText3DRendererFlags Flags = EText3DRendererFlags::Layout;
426         Вызывает EnumAddFlags(Flags, EText3DRendererFlags::Material)
427         Вызывает RequestUpdate(Flags)
```

<a id="sym-911300"></a>

## UText3DComponent::PostTransacted

Plugins/VirtualProduction/Text3D/Source/Text3D/Private/Text3DComponent.cpp, строка 431 · function

```
void UText3DComponent::PostTransacted(const FTransactionObjectEvent & TransactionEvent)
```

AST · строки 431–439

```
433 Вызывает Super::PostTransacted(TransactionEvent)
435 Если (TransactionEvent.GetEventType() == ETransactionObjectEventType::UndoRedo)
437   Вызывает RequestUpdate(EText3DRendererFlags::All)
```

<a id="sym-911301"></a>

## UText3DComponent::SetFontByName

Plugins/VirtualProduction/Text3D/Source/Text3D/Private/Text3DComponent.cpp, строка 441 · function

```
void UText3DComponent::SetFontByName(const FString & InFontName)
```

AST · строки 441–450

```
443 Если (OnResolveFontByNameDelegate.IsBound())
445   Если (UFont* ResolvedFont = OnResolveFontByNameDelegate.Execute(InFontName))
447     Вызывает SetFont(ResolvedFont)
```

<a id="sym-911302"></a>

## UText3DComponent::ForceUpdateText

Plugins/VirtualProduction/Text3D/Source/Text3D/Private/Text3DComponent.cpp, строка 452 · function

```
void UText3DComponent::ForceUpdateText()
```

AST · строки 452–457

```
454 Объявляет — const FText PrevText = GetText();
455 Вызывает SetText(FText::GetEmpty())
456 Вызывает SetText(PrevText)
```

<a id="sym-911303"></a>

## UText3DComponent::OpenProjectSettings

Plugins/VirtualProduction/Text3D/Source/Text3D/Private/Text3DComponent.cpp, строка 459 · function

```
void UText3DComponent::OpenProjectSettings()
```

AST · строки 459–465

```
461 Если (const UText3DProjectSettings* TextSettings = UText3DProjectSettings::Get())
463   Вызывает TextSettings->OpenEditorSettingsWindow()
```

<a id="sym-911304"></a>

## UText3DComponent::GetFormattedText

Plugins/VirtualProduction/Text3D/Source/Text3D/Private/Text3DComponent.cpp, строка 468 · function

```
const FText & UText3DComponent::GetFormattedText() const
```

Границы Ctags · строки 468–476

```
470 Если (const UText3DTokenExtensionBase* Extension = GetTokenExtension())
472   Возвращает Extension->GetFormattedText()
475 Возвращает Text
```

<a id="sym-911305"></a>

## UText3DComponent::SetText

Plugins/VirtualProduction/Text3D/Source/Text3D/Private/Text3DComponent.cpp, строка 478 · function

```
void UText3DComponent::SetText(const FText & Value)
```

AST · строки 478–487

```
480 Если (Text.EqualTo(Value))
482   Завершает вызов без значения
485 Записывает в Text значение Value
486 Вызывает OnTextChanged()
```

<a id="sym-911306"></a>

## UText3DComponent::SetEnforceUpperCase

Plugins/VirtualProduction/Text3D/Source/Text3D/Private/Text3DComponent.cpp, строка 489 · function

```
void UText3DComponent::SetEnforceUpperCase(bool bInEnforceUpperCase)
```

AST · строки 489–498

```
491 Если (bEnforceUpperCase == bInEnforceUpperCase)
493   Завершает вызов без значения
496 Записывает в bEnforceUpperCase значение bInEnforceUpperCase
497 Вызывает OnTextChanged()
```

<a id="sym-911307"></a>

## UText3DComponent::SetFont

Plugins/VirtualProduction/Text3D/Source/Text3D/Private/Text3DComponent.cpp, строка 500 · function

```
void UText3DComponent::SetFont(UFont * InFont)
```

AST · строки 500–509

```
502 Если (!InFont || Font == InFont)
504   Завершает вызов без значения
507 Записывает в Font значение InFont
508 Вызывает OnFontPropertiesChanged()
```

<a id="sym-911308"></a>

## UText3DComponent::SetFontSize

Plugins/VirtualProduction/Text3D/Source/Text3D/Private/Text3DComponent.cpp, строка 511 · function

```
void UText3DComponent::SetFontSize(float InSize)
```

AST · строки 511–521

```
513 Записывает в InSize значение FMath::Max(0.1, InSize)
514 Если (FMath::IsNearlyEqual(InSize, FontSize))
516   Завершает вызов без значения
519 Записывает в FontSize значение InSize
520 Вызывает OnFontPropertiesChanged()
```

<a id="sym-911309"></a>

## UText3DComponent::GetFontSize

Plugins/VirtualProduction/Text3D/Source/Text3D/Private/Text3DComponent.cpp, строка 523 · function

```
float UText3DComponent::GetFontSize() const
```

AST · строки 523–526

```
525 Возвращает FontSize
```

<a id="sym-911310"></a>

## UText3DComponent::SetHasOutline

Plugins/VirtualProduction/Text3D/Source/Text3D/Private/Text3DComponent.cpp, строка 528 · function

```
void UText3DComponent::SetHasOutline(const bool bValue)
```

AST · строки 528–534

```
530 Если (UText3DDefaultGeometryExtension* DefaultGeometryExtension = GetCastedGeometryExtension<UText3DDefaultGeometryExtension>())
532   Вызывает DefaultGeometryExtension->SetUseOutline(bValue)
```

<a id="sym-911311"></a>

## UText3DComponent::SetOutlineExpand

Plugins/VirtualProduction/Text3D/Source/Text3D/Private/Text3DComponent.cpp, строка 536 · function

```
void UText3DComponent::SetOutlineExpand(const float Value)
```

AST · строки 536–542

```
538 Если (UText3DDefaultGeometryExtension* DefaultGeometryExtension = GetCastedGeometryExtension<UText3DDefaultGeometryExtension>())
540   Вызывает DefaultGeometryExtension->SetOutline(Value)
```

<a id="sym-911312"></a>

## UText3DComponent::SetExtrude

Plugins/VirtualProduction/Text3D/Source/Text3D/Private/Text3DComponent.cpp, строка 544 · function

```
void UText3DComponent::SetExtrude(const float Value)
```

AST · строки 544–550

```
546 Если (UText3DDefaultGeometryExtension* DefaultGeometryExtension = GetCastedGeometryExtension<UText3DDefaultGeometryExtension>())
548   Вызывает DefaultGeometryExtension->SetExtrude(Value)
```

<a id="sym-911313"></a>

## UText3DComponent::SetBevel

Plugins/VirtualProduction/Text3D/Source/Text3D/Private/Text3DComponent.cpp, строка 552 · function

```
void UText3DComponent::SetBevel(const float Value)
```

AST · строки 552–558

```
554 Если (UText3DDefaultGeometryExtension* DefaultGeometryExtension = GetCastedGeometryExtension<UText3DDefaultGeometryExtension>())
556   Вызывает DefaultGeometryExtension->SetBevel(Value)
```

<a id="sym-911314"></a>

## UText3DComponent::SetBevelType

Plugins/VirtualProduction/Text3D/Source/Text3D/Private/Text3DComponent.cpp, строка 560 · function

```
void UText3DComponent::SetBevelType(const EText3DBevelType Value)
```

AST · строки 560–566

```
562 Если (UText3DDefaultGeometryExtension* DefaultGeometryExtension = GetCastedGeometryExtension<UText3DDefaultGeometryExtension>())
564   Вызывает DefaultGeometryExtension->SetBevelType(Value)
```

<a id="sym-911315"></a>

## UText3DComponent::SetBevelSegments

Plugins/VirtualProduction/Text3D/Source/Text3D/Private/Text3DComponent.cpp, строка 568 · function

```
void UText3DComponent::SetBevelSegments(const int32 Value)
```

AST · строки 568–574

```
570 Если (UText3DDefaultGeometryExtension* DefaultGeometryExtension = GetCastedGeometryExtension<UText3DDefaultGeometryExtension>())
572   Вызывает DefaultGeometryExtension->SetBevelSegments(Value)
```

<a id="sym-911316"></a>

## UText3DComponent::GetBackMaterial

Plugins/VirtualProduction/Text3D/Source/Text3D/Private/Text3DComponent.cpp, строка 576 · function

```
UMaterialInterface * UText3DComponent::GetBackMaterial() const
```

AST · строки 576–586

```
578 Если (MaterialExtension)
580   Объявляет — UE::Text3D::Material::FMaterialParameters Parameters;
581   Записывает в Parameters.Group значение EText3DGroupType::Back
582   Возвращает MaterialExtension->GetMaterial(Parameters)
585 Возвращает nullptr
```

<a id="sym-911317"></a>

## UText3DComponent::GetExtrudeMaterial

Plugins/VirtualProduction/Text3D/Source/Text3D/Private/Text3DComponent.cpp, строка 588 · function

```
UMaterialInterface * UText3DComponent::GetExtrudeMaterial() const
```

AST · строки 588–598

```
590 Если (MaterialExtension)
592   Объявляет — UE::Text3D::Material::FMaterialParameters Parameters;
593   Записывает в Parameters.Group значение EText3DGroupType::Extrude
594   Возвращает MaterialExtension->GetMaterial(Parameters)
597 Возвращает nullptr
```

<a id="sym-911318"></a>

## UText3DComponent::GetBevelMaterial

Plugins/VirtualProduction/Text3D/Source/Text3D/Private/Text3DComponent.cpp, строка 600 · function

```
UMaterialInterface * UText3DComponent::GetBevelMaterial() const
```

AST · строки 600–610

```
602 Если (MaterialExtension)
604   Объявляет — UE::Text3D::Material::FMaterialParameters Parameters;
605   Записывает в Parameters.Group значение EText3DGroupType::Bevel
606   Возвращает MaterialExtension->GetMaterial(Parameters)
609 Возвращает nullptr
```

<a id="sym-911319"></a>

## UText3DComponent::GetFrontMaterial

Plugins/VirtualProduction/Text3D/Source/Text3D/Private/Text3DComponent.cpp, строка 612 · function

```
UMaterialInterface * UText3DComponent::GetFrontMaterial() const
```

AST · строки 612–622

```
614 Если (MaterialExtension)
616   Объявляет — UE::Text3D::Material::FMaterialParameters Parameters;
617   Записывает в Parameters.Group значение EText3DGroupType::Front
618   Возвращает MaterialExtension->GetMaterial(Parameters)
621 Возвращает nullptr
```

<a id="sym-911320"></a>

## UText3DComponent::SetFrontMaterial

Plugins/VirtualProduction/Text3D/Source/Text3D/Private/Text3DComponent.cpp, строка 624 · function

```
void UText3DComponent::SetFrontMaterial(UMaterialInterface * Value)
```

AST · строки 624–632

```
626 Если (MaterialExtension)
628   Объявляет — UE::Text3D::Material::FMaterialParameters Parameters;
629   Записывает в Parameters.Group значение EText3DGroupType::Front
630   Возвращает MaterialExtension->SetMaterial(Parameters, Value)
```

<a id="sym-911321"></a>

## UText3DComponent::SetBevelMaterial

Plugins/VirtualProduction/Text3D/Source/Text3D/Private/Text3DComponent.cpp, строка 634 · function

```
void UText3DComponent::SetBevelMaterial(UMaterialInterface * Value)
```

AST · строки 634–642

```
636 Если (MaterialExtension)
638   Объявляет — UE::Text3D::Material::FMaterialParameters Parameters;
639   Записывает в Parameters.Group значение EText3DGroupType::Bevel
640   Возвращает MaterialExtension->SetMaterial(Parameters, Value)
```

<a id="sym-911322"></a>

## UText3DComponent::SetExtrudeMaterial

Plugins/VirtualProduction/Text3D/Source/Text3D/Private/Text3DComponent.cpp, строка 644 · function

```
void UText3DComponent::SetExtrudeMaterial(UMaterialInterface * Value)
```

AST · строки 644–652

```
646 Если (MaterialExtension)
648   Объявляет — UE::Text3D::Material::FMaterialParameters Parameters;
649   Записывает в Parameters.Group значение EText3DGroupType::Extrude
650   Возвращает MaterialExtension->SetMaterial(Parameters, Value)
```

<a id="sym-911323"></a>

## UText3DComponent::SetBackMaterial

Plugins/VirtualProduction/Text3D/Source/Text3D/Private/Text3DComponent.cpp, строка 654 · function

```
void UText3DComponent::SetBackMaterial(UMaterialInterface * Value)
```

AST · строки 654–662

```
656 Если (MaterialExtension)
658   Объявляет — UE::Text3D::Material::FMaterialParameters Parameters;
659   Записывает в Parameters.Group значение EText3DGroupType::Back
660   Возвращает MaterialExtension->SetMaterial(Parameters, Value)
```

<a id="sym-911324"></a>

## UText3DComponent::GetKerning

Plugins/VirtualProduction/Text3D/Source/Text3D/Private/Text3DComponent.cpp, строка 664 · function

```
float UText3DComponent::GetKerning() const
```

AST · строки 664–672

```
666 Если (const UText3DDefaultLayoutExtension* DefaultLayoutExtension = GetCastedLayoutExtension<UText3DDefaultLayoutExtension>())
668   Возвращает DefaultLayoutExtension->GetTracking()
671 Возвращает 0.f
```

<a id="sym-911325"></a>

## UText3DComponent::GetTextRenderer

Plugins/VirtualProduction/Text3D/Source/Text3D/Private/Text3DComponent.cpp, строка 674 · function

```
UText3DRendererBase * UText3DComponent::GetTextRenderer() const
```

AST · строки 674–677

```
676 Возвращает TextRenderer
```

<a id="sym-911326"></a>

## UText3DComponent::GetTextRenderer

Plugins/VirtualProduction/Text3D/Source/Text3D/Private/Text3DComponent.cpp, строка 679 · function

```
UText3DRendererBase * UText3DComponent::GetTextRenderer(TSubclassOf<UText3DRendererBase> InRendererClass) const
```

AST · строки 679–687

```
681 Если (!TextRenderer || !InRendererClass.Get())
683   Возвращает nullptr
686 Возвращает TextRenderer->IsA(InRendererClass.Get()) ? TextRenderer : nullptr
```

<a id="sym-911327"></a>

## UText3DComponent::GetTokenExtension

Plugins/VirtualProduction/Text3D/Source/Text3D/Private/Text3DComponent.cpp, строка 689 · function

```
UText3DTokenExtensionBase * UText3DComponent::GetTokenExtension(TSubclassOf<UText3DTokenExtensionBase> InExtensionClass)
```

AST · строки 689–697

```
691 Если (!TokenExtension || !InExtensionClass.Get())
693   Возвращает nullptr
696 Возвращает TokenExtension->IsA(InExtensionClass.Get()) ? TokenExtension : nullptr
```

<a id="sym-911328"></a>

## UText3DComponent::GetStyleExtension

Plugins/VirtualProduction/Text3D/Source/Text3D/Private/Text3DComponent.cpp, строка 699 · function

```
UText3DStyleExtensionBase * UText3DComponent::GetStyleExtension(TSubclassOf<UText3DStyleExtensionBase> InExtensionClass)
```

AST · строки 699–707

```
701 Если (!StyleExtension || !InExtensionClass.Get())
703   Возвращает nullptr
706 Возвращает StyleExtension->IsA(InExtensionClass.Get()) ? StyleExtension : nullptr
```

<a id="sym-911329"></a>

## UText3DComponent::GetLayoutExtension

Plugins/VirtualProduction/Text3D/Source/Text3D/Private/Text3DComponent.cpp, строка 709 · function

```
UText3DLayoutExtensionBase * UText3DComponent::GetLayoutExtension(TSubclassOf<UText3DLayoutExtensionBase> InExtensionClass)
```

AST · строки 709–717

```
711 Если (!LayoutExtension || !InExtensionClass.Get())
713   Возвращает nullptr
716 Возвращает LayoutExtension->IsA(InExtensionClass.Get()) ? LayoutExtension : nullptr
```

<a id="sym-911330"></a>

## UText3DComponent::GetMaterialExtension

Plugins/VirtualProduction/Text3D/Source/Text3D/Private/Text3DComponent.cpp, строка 719 · function

```
UText3DMaterialExtensionBase * UText3DComponent::GetMaterialExtension(TSubclassOf<UText3DMaterialExtensionBase> InExtensionClass)
```

AST · строки 719–727

```
721 Если (!MaterialExtension || !InExtensionClass.Get())
723   Возвращает nullptr
726 Возвращает MaterialExtension->IsA(InExtensionClass.Get()) ? MaterialExtension : nullptr
```

<a id="sym-911331"></a>

## UText3DComponent::GetGeometryExtension

Plugins/VirtualProduction/Text3D/Source/Text3D/Private/Text3DComponent.cpp, строка 729 · function

```
UText3DGeometryExtensionBase * UText3DComponent::GetGeometryExtension(TSubclassOf<UText3DGeometryExtensionBase> InExtensionClass)
```

AST · строки 729–737

```
731 Если (!GeometryExtension || !InExtensionClass.Get())
733   Возвращает nullptr
736 Возвращает GeometryExtension->IsA(InExtensionClass.Get()) ? GeometryExtension : nullptr
```

<a id="sym-911332"></a>

## UText3DComponent::GetRenderingExtension

Plugins/VirtualProduction/Text3D/Source/Text3D/Private/Text3DComponent.cpp, строка 739 · function

```
UText3DRenderingExtensionBase * UText3DComponent::GetRenderingExtension(TSubclassOf<UText3DRenderingExtensionBase> InExtensionClass)
```

AST · строки 739–747

```
741 Если (!RenderingExtension || !InExtensionClass.Get())
743   Возвращает nullptr
746 Возвращает RenderingExtension->IsA(InExtensionClass.Get()) ? RenderingExtension : nullptr
```

<a id="sym-911333"></a>

## UText3DComponent::GetLayoutEffects

Plugins/VirtualProduction/Text3D/Source/Text3D/Private/Text3DComponent.cpp, строка 749 · function

```
TArray<UText3DLayoutEffectBase * > UText3DComponent::GetLayoutEffects(TSubclassOf<UText3DLayoutEffectBase> InEffectClass)
```

AST · строки 749–768

```
751 Объявляет — TArray<UText3DLayoutEffectBase*> Effects;
753 Если (!InEffectClass.Get())
755   Возвращает Effects
758 Вызывает Effects.Reserve(LayoutEffects.Num())
759 Перебор — for (UText3DLayoutEffectBase* LayoutEffect : LayoutEffects)
761   Если (LayoutEffect && LayoutEffect->IsA(InEffectClass))
763     Вызывает Effects.Add(LayoutEffect)
767 Возвращает Effects
```

<a id="sym-911334"></a>

## UText3DComponent::GetCharacterCount

Plugins/VirtualProduction/Text3D/Source/Text3D/Private/Text3DComponent.cpp, строка 770 · function

```
uint16 UText3DComponent::GetCharacterCount() const
```

Возвращает результат CharacterExtension->GetCharacterCount без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 770–773

```
772 Возвращает CharacterExtension->GetCharacterCount()
```

<a id="sym-911335"></a>

## UText3DComponent::GetCharacter

Plugins/VirtualProduction/Text3D/Source/Text3D/Private/Text3DComponent.cpp, строка 775 · function

```
UText3DCharacterBase * UText3DComponent::GetCharacter(uint16 InCharacterIndex) const
```

Возвращает результат CharacterExtension->GetCharacter с аргументами InCharacterIndex. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 775–778

```
777 Возвращает CharacterExtension->GetCharacter(InCharacterIndex)
```

<a id="sym-911336"></a>

## UText3DComponent::ForEachCharacter

Plugins/VirtualProduction/Text3D/Source/Text3D/Private/Text3DComponent.cpp, строка 780 · function

```
void UText3DComponent::ForEachCharacter(const TFunctionRef<void (UText3DCharacterBase *,uint16,uint16)> & InFunctor) const
```

AST · строки 780–787

```
782 Объявляет — const uint16 TotalCount = GetCharacterCount();
783 Перебор — for (TConstEnumerateRef<UText3DCharacterBase*> CharacterRef : EnumerateRange(CharacterExtension->GetCharacters()))
785   Вызывает InFunctor(*CharacterRef, CharacterRef.GetIndex(), TotalCount)
```

<a id="sym-911337"></a>

## UText3DComponent::SetKerning

Plugins/VirtualProduction/Text3D/Source/Text3D/Private/Text3DComponent.cpp, строка 789 · function

```
void UText3DComponent::SetKerning(const float Value)
```

AST · строки 789–795

```
791 Если (UText3DDefaultLayoutExtension* DefaultLayoutExtension = GetCastedLayoutExtension<UText3DDefaultLayoutExtension>())
793   Вызывает DefaultLayoutExtension->SetTracking(Value)
```

<a id="sym-911338"></a>

## UText3DComponent::GetLineSpacing

Plugins/VirtualProduction/Text3D/Source/Text3D/Private/Text3DComponent.cpp, строка 797 · function

```
float UText3DComponent::GetLineSpacing() const
```

AST · строки 797–805

```
799 Если (const UText3DDefaultLayoutExtension* DefaultLayoutExtension = GetCastedLayoutExtension<UText3DDefaultLayoutExtension>())
801   Возвращает DefaultLayoutExtension->GetLineSpacing()
804 Возвращает 0.f
```

<a id="sym-911339"></a>

## UText3DComponent::SetLineSpacing

Plugins/VirtualProduction/Text3D/Source/Text3D/Private/Text3DComponent.cpp, строка 807 · function

```
void UText3DComponent::SetLineSpacing(const float Value)
```

AST · строки 807–813

```
809 Если (UText3DDefaultLayoutExtension* DefaultLayoutExtension = GetCastedLayoutExtension<UText3DDefaultLayoutExtension>())
811   Вызывает DefaultLayoutExtension->SetLineSpacing(Value)
```

<a id="sym-911340"></a>

## UText3DComponent::GetWordSpacing

Plugins/VirtualProduction/Text3D/Source/Text3D/Private/Text3DComponent.cpp, строка 815 · function

```
float UText3DComponent::GetWordSpacing() const
```

AST · строки 815–823

```
817 Если (const UText3DDefaultLayoutExtension* DefaultLayoutExtension = GetCastedLayoutExtension<UText3DDefaultLayoutExtension>())
819   Возвращает DefaultLayoutExtension->GetWordSpacing()
822 Возвращает 0.f
```

<a id="sym-911341"></a>

## UText3DComponent::SetWordSpacing

Plugins/VirtualProduction/Text3D/Source/Text3D/Private/Text3DComponent.cpp, строка 825 · function

```
void UText3DComponent::SetWordSpacing(const float Value)
```

AST · строки 825–831

```
827 Если (UText3DDefaultLayoutExtension* DefaultLayoutExtension = GetCastedLayoutExtension<UText3DDefaultLayoutExtension>())
829   Вызывает DefaultLayoutExtension->SetWordSpacing(Value)
```

<a id="sym-911342"></a>

## UText3DComponent::GetHorizontalAlignment

Plugins/VirtualProduction/Text3D/Source/Text3D/Private/Text3DComponent.cpp, строка 833 · function

```
EText3DHorizontalTextAlignment UText3DComponent::GetHorizontalAlignment() const
```

AST · строки 833–841

```
835 Если (const UText3DDefaultLayoutExtension* DefaultLayoutExtension = GetCastedLayoutExtension<UText3DDefaultLayoutExtension>())
837   Возвращает DefaultLayoutExtension->GetHorizontalAlignment()
840 Возвращает EText3DHorizontalTextAlignment::Left
```

<a id="sym-911343"></a>

## UText3DComponent::SetHorizontalAlignment

Plugins/VirtualProduction/Text3D/Source/Text3D/Private/Text3DComponent.cpp, строка 843 · function

```
void UText3DComponent::SetHorizontalAlignment(const EText3DHorizontalTextAlignment Value)
```

AST · строки 843–849

```
845 Если (UText3DDefaultLayoutExtension* DefaultLayoutExtension = GetCastedLayoutExtension<UText3DDefaultLayoutExtension>())
847   Вызывает DefaultLayoutExtension->SetHorizontalAlignment(Value)
```

<a id="sym-911344"></a>

## UText3DComponent::GetVerticalAlignment

Plugins/VirtualProduction/Text3D/Source/Text3D/Private/Text3DComponent.cpp, строка 851 · function

```
EText3DVerticalTextAlignment UText3DComponent::GetVerticalAlignment() const
```

AST · строки 851–859

```
853 Если (const UText3DDefaultLayoutExtension* DefaultLayoutExtension = GetCastedLayoutExtension<UText3DDefaultLayoutExtension>())
855   Возвращает DefaultLayoutExtension->GetVerticalAlignment()
858 Возвращает EText3DVerticalTextAlignment::FirstLine
```

<a id="sym-911345"></a>

## UText3DComponent::SetVerticalAlignment

Plugins/VirtualProduction/Text3D/Source/Text3D/Private/Text3DComponent.cpp, строка 861 · function

```
void UText3DComponent::SetVerticalAlignment(const EText3DVerticalTextAlignment Value)
```

AST · строки 861–867

```
863 Если (UText3DDefaultLayoutExtension* DefaultLayoutExtension = GetCastedLayoutExtension<UText3DDefaultLayoutExtension>())
865   Вызывает DefaultLayoutExtension->SetVerticalAlignment(Value)
```

<a id="sym-911346"></a>

## UText3DComponent::HasMaxWidth

Plugins/VirtualProduction/Text3D/Source/Text3D/Private/Text3DComponent.cpp, строка 869 · function

```
bool UText3DComponent::HasMaxWidth() const
```

AST · строки 869–877

```
871 Если (const UText3DDefaultLayoutExtension* DefaultLayoutExtension = GetCastedLayoutExtension<UText3DDefaultLayoutExtension>())
873   Возвращает DefaultLayoutExtension->GetUseMaxWidth()
876 Возвращает false
```

<a id="sym-911347"></a>

## UText3DComponent::SetHasMaxWidth

Plugins/VirtualProduction/Text3D/Source/Text3D/Private/Text3DComponent.cpp, строка 879 · function

```
void UText3DComponent::SetHasMaxWidth(const bool Value)
```

AST · строки 879–885

```
881 Если (UText3DDefaultLayoutExtension* DefaultLayoutExtension = GetCastedLayoutExtension<UText3DDefaultLayoutExtension>())
883   Вызывает DefaultLayoutExtension->SetUseMaxWidth(Value)
```

<a id="sym-911348"></a>

## UText3DComponent::GetMaxWidth

Plugins/VirtualProduction/Text3D/Source/Text3D/Private/Text3DComponent.cpp, строка 887 · function

```
float UText3DComponent::GetMaxWidth() const
```

AST · строки 887–895

```
889 Если (const UText3DDefaultLayoutExtension* DefaultLayoutExtension = GetCastedLayoutExtension<UText3DDefaultLayoutExtension>())
891   Возвращает DefaultLayoutExtension->GetMaxWidth()
894 Возвращает 0.f
```

<a id="sym-911349"></a>

## UText3DComponent::SetMaxWidth

Plugins/VirtualProduction/Text3D/Source/Text3D/Private/Text3DComponent.cpp, строка 897 · function

```
void UText3DComponent::SetMaxWidth(const float Value)
```

AST · строки 897–903

```
899 Если (UText3DDefaultLayoutExtension* DefaultLayoutExtension = GetCastedLayoutExtension<UText3DDefaultLayoutExtension>())
901   Вызывает DefaultLayoutExtension->SetMaxWidth(Value)
```

<a id="sym-911350"></a>

## UText3DComponent::GetMaxWidthHandling

Plugins/VirtualProduction/Text3D/Source/Text3D/Private/Text3DComponent.cpp, строка 905 · function

```
EText3DMaxWidthHandling UText3DComponent::GetMaxWidthHandling() const
```

AST · строки 905–913

```
907 Если (const UText3DDefaultLayoutExtension* DefaultLayoutExtension = GetCastedLayoutExtension<UText3DDefaultLayoutExtension>())
909   Возвращает DefaultLayoutExtension->GetMaxWidthBehavior()
912 Возвращает EText3DMaxWidthHandling::Scale
```

<a id="sym-911351"></a>

## UText3DComponent::SetMaxWidthHandling

Plugins/VirtualProduction/Text3D/Source/Text3D/Private/Text3DComponent.cpp, строка 915 · function

```
void UText3DComponent::SetMaxWidthHandling(const EText3DMaxWidthHandling Value)
```

AST · строки 915–921

```
917 Если (UText3DDefaultLayoutExtension* DefaultLayoutExtension = GetCastedLayoutExtension<UText3DDefaultLayoutExtension>())
919   Вызывает DefaultLayoutExtension->SetMaxWidthBehavior(Value)
```

<a id="sym-911352"></a>

## UText3DComponent::HasMaxHeight

Plugins/VirtualProduction/Text3D/Source/Text3D/Private/Text3DComponent.cpp, строка 923 · function

```
bool UText3DComponent::HasMaxHeight() const
```

AST · строки 923–931

```
925 Если (const UText3DDefaultLayoutExtension* DefaultLayoutExtension = GetCastedLayoutExtension<UText3DDefaultLayoutExtension>())
927   Возвращает DefaultLayoutExtension->GetUseMaxHeight()
930 Возвращает false
```

<a id="sym-911353"></a>

## UText3DComponent::SetHasMaxHeight

Plugins/VirtualProduction/Text3D/Source/Text3D/Private/Text3DComponent.cpp, строка 933 · function

```
void UText3DComponent::SetHasMaxHeight(const bool Value)
```

AST · строки 933–939

```
935 Если (UText3DDefaultLayoutExtension* DefaultLayoutExtension = GetCastedLayoutExtension<UText3DDefaultLayoutExtension>())
937   Вызывает DefaultLayoutExtension->SetUseMaxHeight(Value)
```

<a id="sym-911354"></a>

## UText3DComponent::GetMaxHeight

Plugins/VirtualProduction/Text3D/Source/Text3D/Private/Text3DComponent.cpp, строка 941 · function

```
float UText3DComponent::GetMaxHeight() const
```

AST · строки 941–949

```
943 Если (const UText3DDefaultLayoutExtension* DefaultLayoutExtension = GetCastedLayoutExtension<UText3DDefaultLayoutExtension>())
945   Возвращает DefaultLayoutExtension->GetMaxHeight()
948 Возвращает 0.f
```

<a id="sym-911355"></a>

## UText3DComponent::SetMaxHeight

Plugins/VirtualProduction/Text3D/Source/Text3D/Private/Text3DComponent.cpp, строка 951 · function

```
void UText3DComponent::SetMaxHeight(const float Value)
```

AST · строки 951–957

```
953 Если (UText3DDefaultLayoutExtension* DefaultLayoutExtension = GetCastedLayoutExtension<UText3DDefaultLayoutExtension>())
955   Вызывает DefaultLayoutExtension->SetMaxHeight(Value)
```

<a id="sym-911356"></a>

## UText3DComponent::ScalesProportionally

Plugins/VirtualProduction/Text3D/Source/Text3D/Private/Text3DComponent.cpp, строка 959 · function

```
bool UText3DComponent::ScalesProportionally() const
```

AST · строки 959–967

```
961 Если (const UText3DDefaultLayoutExtension* DefaultLayoutExtension = GetCastedLayoutExtension<UText3DDefaultLayoutExtension>())
963   Возвращает DefaultLayoutExtension->GetScalesProportionally()
966 Возвращает false
```

<a id="sym-911357"></a>

## UText3DComponent::SetScaleProportionally

Plugins/VirtualProduction/Text3D/Source/Text3D/Private/Text3DComponent.cpp, строка 969 · function

```
void UText3DComponent::SetScaleProportionally(const bool Value)
```

AST · строки 969–975

```
971 Если (UText3DDefaultLayoutExtension* DefaultLayoutExtension = GetCastedLayoutExtension<UText3DDefaultLayoutExtension>())
973   Вызывает DefaultLayoutExtension->SetScaleProportionally(Value)
```

<a id="sym-911358"></a>

## UText3DComponent::CastsShadow

Plugins/VirtualProduction/Text3D/Source/Text3D/Private/Text3DComponent.cpp, строка 977 · function

```
bool UText3DComponent::CastsShadow() const
```

AST · строки 977–985

```
979 Если (RenderingExtension)
981   Возвращает RenderingExtension->GetTextCastShadow()
984 Возвращает false
```

<a id="sym-911359"></a>

## UText3DComponent::SetCastShadow

Plugins/VirtualProduction/Text3D/Source/Text3D/Private/Text3DComponent.cpp, строка 987 · function

```
void UText3DComponent::SetCastShadow(bool NewCastShadow)
```

AST · строки 987–993

```
989 Если (UText3DDefaultRenderingExtension* DefaultRenderingExtension = GetCastedRenderingExtension<UText3DDefaultRenderingExtension>())
991   Вызывает DefaultRenderingExtension->SetCastShadow(NewCastShadow)
```

<a id="sym-911360"></a>

## UText3DComponent::SetTypeface

Plugins/VirtualProduction/Text3D/Source/Text3D/Private/Text3DComponent.cpp, строка 995 · function

```
void UText3DComponent::SetTypeface(const FName InTypeface)
```

AST · строки 995–1004

```
997 Если (Typeface == InTypeface || !IsTypefaceAvailable(InTypeface))
999   Завершает вызов без значения
1002 Записывает в Typeface значение InTypeface
1003 Вызывает OnFontPropertiesChanged()
```

<a id="sym-911361"></a>

## UText3DComponent::SetTextRendererClass

Plugins/VirtualProduction/Text3D/Source/Text3D/Private/Text3DComponent.cpp, строка 1006 · function

```
void UText3DComponent::SetTextRendererClass(const TSubclassOf<UText3DRendererBase> & InClass)
```

AST · строки 1006–1016

```
1008 Если (!TextRendererClass.Get() || TextRendererClass == InClass)
1011   Завершает вызов без значения
1014 Записывает в TextRendererClass значение InClass
1015 Вызывает OnTextRendererClassChanged()
```

<a id="sym-911362"></a>

## UText3DComponent::OnTextRendererClassChanged

Plugins/VirtualProduction/Text3D/Source/Text3D/Private/Text3DComponent.cpp, строка 1018 · function

```
void UText3DComponent::OnTextRendererClassChanged()
```

AST · строки 1018–1087

```
1020 Если (IsTemplate(RF_ClassDefaultObject))
1022   Завершает вызов без значения
1025 Если (TextRenderer && TextRenderer->GetClass() == TextRendererClass && TextRenderer->GetOuter() == this)
1027   Завершает вызов без значения
1030 Если (!TextRendererClass)
1032   Если (TextRenderer)
1034     Записывает в TextRendererClass значение TextRenderer->GetClass()
1036   Иначе
1038     Записывает в TextRendererClass значение UText3DStaticMeshesRenderer::StaticClass()
1042 Объявляет — const UText3DRendererBase* RendererCDO = TextRendererClass->GetDefaultObject<UText3DRendererBase>();
1044 Если (!RendererCDO)
1046   Завершает вызов без значения
1049 Объявляет — FName OldRendererName = NAME_None;
1051 Объявляет — auto TrashObject = [](UObject* InObject) { if (!InObject) { return; } UPackage* const TransientPackage = GetTransientPackage(); const FString UniqueObjectName = MakeUniqueObjectName(TransientPackage, InObject->GetClass(), InObject->GetFName()).ToString(); InObject->Rename(*UniqueObjectName, TransientPackage, REN_DontCreateRedirectors|REN_NonTransactional|REN_DoNotDirty); InObject->MarkAsGarbage(); InObject = nullptr; };
1064 Если (TextRenderer)
1066   Записывает в OldRendererName значение TextRenderer->GetFriendlyName()
1068   Вызывает TextRenderer->Clear()
1069   Вызывает TextRenderer->Destroy()
1070   Вызывает TrashObject(TextRenderer)
1071   Записывает в TextRenderer значение nullptr
1074 Объявляет — const FName RendererName = RendererCDO->GetFriendlyName();
1077 Вызывает TrashObject(FindObject<UText3DRendererBase>(this, RendererName.ToString()))
1078 Записывает в TextRenderer значение NewObject<UText3DRendererBase>(this, TextRendererClass.Get(), RendererName, RF_Public)
1080 Объявляет — const AActor* ContextActor = GetOwner();
1081 Вызывает UE_LOGF(LogText3D, Log, "%ls : Text3D renderer changed : old %ls - new %ls", !!ContextActor ? *ContextActor->GetActorNameOrLabel() : TEXT("Invalid owner"), *OldRendererName.ToString(), *TextRenderer->GetFriendlyName().ToString())
1083 Если (!bIsUpdatingText)
1085   Вызывает RequestUpdate(EText3DRendererFlags::All)
```

<a id="sym-911363"></a>

## UText3DComponent::OnTextRendererClassChanged::__anona01ed0730102

Plugins/VirtualProduction/Text3D/Source/Text3D/Private/Text3DComponent.cpp, строка 1052 · function

```
UText3DComponent::OnTextRendererClassChanged::__anona01ed0730102(UObject* InObject)
```

Лямбда AST · строки 1052–1062

```
1051 Захват лямбды — []
1053 Если (!InObject)
1055   Завершает вызов без значения
1057 Объявляет — UPackage* const TransientPackage = GetTransientPackage();
1058 Объявляет — const FString UniqueObjectName = MakeUniqueObjectName(TransientPackage, InObject->GetClass(), InObject->GetFName()).ToString();
1059 Вызывает InObject->Rename(*UniqueObjectName, TransientPackage, REN_DontCreateRedirectors|REN_NonTransactional|REN_DoNotDirty)
1060 Вызывает InObject->MarkAsGarbage()
1061 Записывает в InObject значение nullptr
```

<a id="sym-911364"></a>

## UText3DComponent::OnTextChanged

Plugins/VirtualProduction/Text3D/Source/Text3D/Private/Text3DComponent.cpp, строка 1089 · function

```
void UText3DComponent::OnTextChanged()
```

Передаёт управление RequestUpdate с аргументами EText3DRendererFlags::All. Сам вызов записан как отдельная инструкция.

AST · строки 1089–1092

```
1091 Вызывает RequestUpdate(EText3DRendererFlags::All)
```

<a id="sym-911365"></a>

## UText3DComponent::OnFontPropertiesChanged

Plugins/VirtualProduction/Text3D/Source/Text3D/Private/Text3DComponent.cpp, строка 1094 · function

```
void UText3DComponent::OnFontPropertiesChanged()
```

AST · строки 1094–1098

```
1096 Вызывает RefreshTypeface()
1097 Вызывает RequestUpdate(EText3DRendererFlags::All)
```

<a id="sym-911366"></a>

## UText3DComponent::GetTypefaceNames

Plugins/VirtualProduction/Text3D/Source/Text3D/Private/Text3DComponent.cpp, строка 1100 · function

```
TArray<FName> UText3DComponent::GetTypefaceNames() const
```

AST · строки 1100–1113

```
1102 Объявляет — TArray<FName> TypefaceNames;
1104 Если (Font)
1106   Перебор — for (const FTypefaceEntry& TypeFaceFont : GetAvailableTypefaces())
1108     Вызывает TypefaceNames.Add(TypeFaceFont.Name)
1112 Возвращает TypefaceNames
```

<a id="sym-911367"></a>

## UText3DComponent::GatherExtensions

Plugins/VirtualProduction/Text3D/Source/Text3D/Private/Text3DComponent.cpp, строка 1115 · function

```
bool UText3DComponent::GatherExtensions(TAdderReserverRef<UText3DExtensionBase * > OutExtensions) const
```

AST с фрагментами · строки 1115–1179

```
1118 Если (!TokenExtension)
1120   Вызывает UE_LOGF(LogText3D, Warning, "Invalid Text3D Token extension, cannot proceed !")
1121   Возвращает false
1124 Если (!StyleExtension)
1126   Вызывает UE_LOGF(LogText3D, Warning, "Invalid Text3D Style extension, cannot proceed !")
1127   Возвращает false
1130 Если (!CharacterExtension)
1132   Вызывает UE_LOGF(LogText3D, Warning, "Invalid Text3D Character extension, cannot proceed !")
1133   Возвращает false
1136 Если (!GeometryExtension)
1138   Вызывает UE_LOGF(LogText3D, Warning, "Invalid Text3D Geometry extension, cannot proceed !")
1139   Возвращает false
1142 Если (!LayoutExtension)
1144   Вызывает UE_LOGF(LogText3D, Warning, "Invalid Text3D Layout extension, cannot proceed !")
1145   Возвращает false
1148 Если (!MaterialExtension)
1150   Вызывает UE_LOGF(LogText3D, Warning, "Invalid Text3D Material extension, cannot proceed !")
1151   Возвращает false
1154 Если (!RenderingExtension)
1156   Вызывает UE_LOGF(LogText3D, Warning, "Invalid Text3D Rendering extension, cannot proceed !")
1157   Возвращает false
1160 Вызывает OutExtensions.Reserve(7 + LayoutEffects.Num())
1161 Вызывает OutExtensions.Add(TokenExtension)
1162 Вызывает OutExtensions.Add(StyleExtension)
1163 Вызывает OutExtensions.Add(CharacterExtension)
1164 Вызывает OutExtensions.Add(GeometryExtension)
1165 Вызывает OutExtensions.Add(LayoutExtension)
1166 Вызывает OutExtensions.Add(MaterialExtension)
1167 Вызывает OutExtensions.Add(RenderingExtension)
1170 Перебор — for (UText3DLayoutEffectBase* LayoutEffect : LayoutEffects)
1172   Если (LayoutEffect)
1174     Вызывает OutExtensions.Add(LayoutEffect)
1178 Возвращает true
```

<a id="sym-911368"></a>

## UText3DComponent::BeginBuild

Plugins/VirtualProduction/Text3D/Source/Text3D/Private/Text3DComponent.cpp, строка 1181 · function

```
bool UText3DComponent::BeginBuild(TNotNull<EText3DRendererFlags * > InOutFlags)
```

AST · строки 1181–1223

```
1183 Записывает в bIsUpdatingText значение true
1184 Вызывает TextPreUpdateDelegate.Broadcast(this, *InOutFlags)
1188 Если (*InOutFlags == EText3DRendererFlags::Material)
1190   Возвращает true
1193 Если (!TextRenderer || TextRenderer->GetClass() != TextRendererClass || TextRenderer->GetOuter() != this)
1195   Вызывает OnTextRendererClassChanged()
1196   Если (!TextRenderer)
1198     Вызывает UE_LOGF(LogText3D, Warning, "Text3D renderer is not valid, cannot proceed")
1199     Возвращает false
1203 Если (!Font)
1205   Если (const UText3DProjectSettings* Text3DSettings = UText3DProjectSettings::Get())
1207     Записывает в Font значение Text3DSettings->GetFallbackFont()
1210   Если (!Font)
1212     Вызывает UE_LOGF(LogText3D, Warning, "Font object is not valid, Fallback font is not defined in project settings, cannot proceed")
1213     Возвращает false
1217 Если (!TextRenderer->IsInitialized())
1219   Вызывает TextRenderer->Create()
1220   Записывает в *InOutFlags значение EText3DRendererFlags::All
1222 Возвращает true
```

<a id="sym-911369"></a>

## UText3DComponent::FinishBuild

Plugins/VirtualProduction/Text3D/Source/Text3D/Private/Text3DComponent.cpp, строка 1225 · function

```
void UText3DComponent::FinishBuild(EText3DRendererFlags InFlags)
```

AST · строки 1225–1242

```
1227 Если (EnumHasAnyFlags(InFlags,EText3DRendererFlags::Geometry))
1229   Вызывает UpdateStatistics()
1230   Вызывает TextGeneratedNativeDelegate.Broadcast()
1231   Вызывает TextGeneratedDelegate.Broadcast()
1234 Если (EnumHasAnyFlags(InFlags,EText3DRendererFlags::Visibility))
1236   Вызывает MarkRenderStateDirty()
1239 Вызывает EnumRemoveFlags(PreRegisterUpdateFlags, InFlags)
1240 Вызывает TextPostUpdateDelegate.Broadcast(this, InFlags)
1241 Записывает в bIsUpdatingText значение false
```

<a id="sym-911370"></a>

## UText3DComponent::CancelBuild

Plugins/VirtualProduction/Text3D/Source/Text3D/Private/Text3DComponent.cpp, строка 1244 · function

```
void UText3DComponent::CancelBuild()
```

Выполняет присваивание bIsUpdatingText из false. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 1244–1247

```
1246 Записывает в bIsUpdatingText значение false
```

<a id="sym-911371"></a>

## UText3DComponent::SetUseBlockingBuild

Plugins/VirtualProduction/Text3D/Source/Text3D/Private/Text3DComponent.cpp, строка 1249 · function

```
void UText3DComponent::SetUseBlockingBuild(bool bInUseBlockingBuild)
```

Выполняет присваивание bUseBlockingBuild из bInUseBlockingBuild. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 1249–1252

```
1251 Записывает в bUseBlockingBuild значение bInUseBlockingBuild
```

<a id="sym-911372"></a>

## UText3DComponent::OnVisibilityChanged

Plugins/VirtualProduction/Text3D/Source/Text3D/Private/Text3DComponent.cpp, строка 1254 · function

```
void UText3DComponent::OnVisibilityChanged()
```

AST · строки 1254–1259

```
1256 Вызывает Super::OnVisibilityChanged()
1258 Вызывает RequestUpdate(EText3DRendererFlags::Visibility)
```

<a id="sym-911373"></a>

## UText3DComponent::OnHiddenInGameChanged

Plugins/VirtualProduction/Text3D/Source/Text3D/Private/Text3DComponent.cpp, строка 1261 · function

```
void UText3DComponent::OnHiddenInGameChanged()
```

AST · строки 1261–1266

```
1263 Вызывает Super::OnHiddenInGameChanged()
1265 Вызывает RequestUpdate(EText3DRendererFlags::Visibility)
```

<a id="sym-911374"></a>

## UText3DComponent::FormatText

Plugins/VirtualProduction/Text3D/Source/Text3D/Private/Text3DComponent.cpp, строка 1268 · function

```
void UText3DComponent::FormatText(FText & InOutText) const
```

AST · строки 1268–1274

```
1270 Если (bEnforceUpperCase)
1272   Записывает в InOutText значение InOutText.ToUpper()
```

<a id="sym-911375"></a>

## UText3DComponent::GetBounds

Plugins/VirtualProduction/Text3D/Source/Text3D/Private/Text3DComponent.cpp, строка 1276 · function

```
void UText3DComponent::GetBounds(FVector & Origin,FVector & BoxExtent) const
```

AST · строки 1276–1286

```
1278 Объявляет — FBox Box(ForceInit);
1280 Если (TextRenderer)
1282   Записывает в Box значение TextRenderer->GetBounds()
1285 Вызывает Box.GetCenterAndExtents(Origin, BoxExtent)
```

<a id="sym-911376"></a>

## UText3DComponent::GetBounds

Plugins/VirtualProduction/Text3D/Source/Text3D/Private/Text3DComponent.cpp, строка 1288 · function

```
FBox UText3DComponent::GetBounds() const
```

AST · строки 1288–1296

```
1290 Если (TextRenderer)
1292   Возвращает TextRenderer->GetBounds()
1295 Возвращает FBox(ForceInit)
```

<a id="sym-911377"></a>

## FText3DComponentInstanceData::FText3DComponentInstanceData

Plugins/VirtualProduction/Text3D/Source/Text3D/Private/Text3DComponentInstanceData.cpp, строка 17 · function

```
FText3DComponentInstanceData::FText3DComponentInstanceData(const UText3DComponent * InSourceComponent)
```

AST · строки 17–29

```
18 Инициализирует — : FActorComponentInstanceData(InSourceComponent)
20 Записывает в TextRenderer значение InSourceComponent->GetTextRenderer()
21 Записывает в CharacterExtension значение InSourceComponent->GetCharacterExtension()
22 Записывает в GeometryExtension значение InSourceComponent->GetGeometryExtension()
23 Записывает в LayoutExtension значение InSourceComponent->GetLayoutExtension()
24 Записывает в MaterialExtension значение InSourceComponent->GetMaterialExtension()
25 Записывает в RenderingExtension значение InSourceComponent->GetRenderingExtension()
26 Записывает в StyleExtension значение InSourceComponent->GetStyleExtension()
27 Записывает в TokenExtension значение InSourceComponent->GetTokenExtension()
28 Записывает в LayoutEffects значение InSourceComponent->GetLayoutEffects()
```

<a id="sym-911378"></a>

## FText3DComponentInstanceData::ContainsData

Plugins/VirtualProduction/Text3D/Source/Text3D/Private/Text3DComponentInstanceData.cpp, строка 31 · function

```
bool FText3DComponentInstanceData::ContainsData() const
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 31–34

```
33 Возвращает true
```

<a id="sym-911379"></a>

## FText3DComponentInstanceData::ApplyToComponent

Plugins/VirtualProduction/Text3D/Source/Text3D/Private/Text3DComponentInstanceData.cpp, строка 36 · function

```
void FText3DComponentInstanceData::ApplyToComponent(UActorComponent * InComponent,const ECacheApplyPhase InCacheApplyPhase)
```

AST · строки 36–86

```
38 Вызывает Super::ApplyToComponent(InComponent, InCacheApplyPhase)
40 Объявляет — UText3DComponent* const Component = CastChecked<UText3DComponent>(InComponent);
42 Записывает в Component->TextRenderer значение TextRenderer
43 Записывает в Component->CharacterExtension значение CharacterExtension
44 Записывает в Component->GeometryExtension значение GeometryExtension
45 Записывает в Component->LayoutExtension значение LayoutExtension
46 Записывает в Component->MaterialExtension значение MaterialExtension
47 Записывает в Component->RenderingExtension значение RenderingExtension
48 Записывает в Component->StyleExtension значение StyleExtension
49 Записывает в Component->TokenExtension значение TokenExtension
50 Записывает в Component->LayoutEffects значение LayoutEffects
52 Объявляет — UObject* const TransientPackage = GetTransientPackage();
55 Объявляет — auto PatchObject = [Component, TransientPackage](UObject* InObject) { // The object is outered to the old component. Rename it to be outered to this new one if (InObject && InObject->GetOuter() != Component) { // discard any existing object that has the name of the object so that there's no collision if (UObject* ExistingObject = StaticFindObject(UObject::StaticClass(), Component, *InObject->GetName())) { const FName UniqueName = MakeUniqueObjectName(TransientPackage, ExistingObject->GetClass(), *(TEXT("TRASH_") + ExistingObject->GetName())); ExistingObject->Rename(*UniqueName.ToString(), TransientPackage, REN_DoNotDirty | REN_DontCreateRedirectors | REN_NonTransactional); ExistingObject->MarkAsGarbage(); } InObject->Rename(nullptr, Component, REN_DoNotDirty | REN_DontCreateRedirectors | REN_NonTransactional); } };
71 Вызывает PatchObject(Component->TextRenderer)
72 Вызывает PatchObject(Component->CharacterExtension)
73 Вызывает PatchObject(Component->GeometryExtension)
74 Вызывает PatchObject(Component->LayoutExtension)
75 Вызывает PatchObject(Component->MaterialExtension)
76 Вызывает PatchObject(Component->RenderingExtension)
77 Вызывает PatchObject(Component->StyleExtension)
78 Вызывает PatchObject(Component->TokenExtension)
79 Вызывает Algo::ForEach(Component->LayoutEffects, PatchObject)
82 Если (Component->TextRenderer)
84   Записывает в Component->TextRenderer->bInitialized значение false
```

<a id="sym-911380"></a>

## FText3DComponentInstanceData::ApplyToComponent::__anon3a86c6e20102

Plugins/VirtualProduction/Text3D/Source/Text3D/Private/Text3DComponentInstanceData.cpp, строка 56 · function

```
FText3DComponentInstanceData::ApplyToComponent::__anon3a86c6e20102(UObject* InObject)
```

Лямбда AST · строки 56–69

```
55 Захват лямбды — [Component, TransientPackage]
58 Если (InObject && InObject->GetOuter() != Component)
61   Если (UObject* ExistingObject = StaticFindObject(UObject::StaticClass(), Component, *InObject->GetName()))
63     Объявляет — const FName UniqueName = MakeUniqueObjectName(TransientPackage, ExistingObject->GetClass(), *(TEXT("TRASH_") + ExistingObject->GetName()));
64     Вызывает ExistingObject->Rename(*UniqueName.ToString(), TransientPackage, REN_DoNotDirty | REN_DontCreateRedirectors | REN_NonTransactional)
65     Вызывает ExistingObject->MarkAsGarbage()
67   Вызывает InObject->Rename(nullptr, Component, REN_DoNotDirty | REN_DontCreateRedirectors | REN_NonTransactional)
```

<a id="sym-911381"></a>

## FText3DComponentInstanceData::AddReferencedObjects

Plugins/VirtualProduction/Text3D/Source/Text3D/Private/Text3DComponentInstanceData.cpp, строка 88 · function

```
void FText3DComponentInstanceData::AddReferencedObjects(FReferenceCollector & InCollector)
```

AST · строки 88–100

```
90 Вызывает FActorComponentInstanceData::AddReferencedObjects(InCollector)
91 Вызывает InCollector.AddReferencedObject(TextRenderer)
92 Вызывает InCollector.AddReferencedObject(CharacterExtension)
93 Вызывает InCollector.AddReferencedObject(GeometryExtension)
94 Вызывает InCollector.AddReferencedObject(LayoutExtension)
95 Вызывает InCollector.AddReferencedObject(MaterialExtension)
96 Вызывает InCollector.AddReferencedObject(RenderingExtension)
97 Вызывает InCollector.AddReferencedObject(StyleExtension)
98 Вызывает InCollector.AddReferencedObject(TokenExtension)
99 Вызывает InCollector.AddReferencedObjects(LayoutEffects)
```

<a id="sym-911382"></a>

## FText3DComponentInstanceData::FText3DComponentInstanceData

Plugins/VirtualProduction/Text3D/Source/Text3D/Private/Text3DComponentInstanceData.h, строка 24 · prototype

```
FText3DComponentInstanceData::FText3DComponentInstanceData()
```

Явное объявление · строки 24–24

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-911383"></a>

## FText3DComponentInstanceData::FText3DComponentInstanceData

Plugins/VirtualProduction/Text3D/Source/Text3D/Private/Text3DComponentInstanceData.h, строка 25 · prototype

```
FText3DComponentInstanceData::FText3DComponentInstanceData(const UText3DComponent * InSourceComponent)
```

[Разбор связанной реализации](symbols-0912.md#sym-911377)

<a id="sym-911384"></a>

## FText3DComponentInstanceData::ContainsData

Plugins/VirtualProduction/Text3D/Source/Text3D/Private/Text3DComponentInstanceData.h, строка 28 · prototype

```
bool FText3DComponentInstanceData::ContainsData() const
```

[Разбор связанной реализации](symbols-0912.md#sym-911378)

Комментарий исходника

```
~ Begin FActorComponentInstanceData
```

<a id="sym-911385"></a>

## FText3DComponentInstanceData::ApplyToComponent

Plugins/VirtualProduction/Text3D/Source/Text3D/Private/Text3DComponentInstanceData.h, строка 29 · prototype

```
void FText3DComponentInstanceData::ApplyToComponent(UActorComponent * InComponent,const ECacheApplyPhase InCacheApplyPhase)
```

[Разбор связанной реализации](symbols-0912.md#sym-911379)

<a id="sym-911386"></a>

## FText3DComponentInstanceData::AddReferencedObjects

Plugins/VirtualProduction/Text3D/Source/Text3D/Private/Text3DComponentInstanceData.h, строка 30 · prototype

```
void FText3DComponentInstanceData::AddReferencedObjects(FReferenceCollector & InCollector)
```

[Разбор связанной реализации](symbols-0912.md#sym-911381)

<a id="sym-911387"></a>

## UE::Text3D::Private::GetPreRendererUpdateDelegate

Plugins/VirtualProduction/Text3D/Source/Text3D/Private/Text3DDelegates.cpp, строка 10 · function

```
TMulticastDelegate<void (const FText3DBuildContext &)> & UE::Text3D::Private::GetPreRendererUpdateDelegate()
```

Границы Ctags · строки 10–14

```
12 Объявляет — static TMulticastDelegate<void(const FText3DBuildContext&)> StaticDelegate;
13 Возвращает StaticDelegate
```

<a id="sym-911388"></a>

## UE::Text3D::Private::GetPostRendererUpdateDelegate

Plugins/VirtualProduction/Text3D/Source/Text3D/Private/Text3DDelegates.cpp, строка 16 · function

```
TMulticastDelegate<void (const FText3DBuildContext &)> & UE::Text3D::Private::GetPostRendererUpdateDelegate()
```

Границы Ctags · строки 16–20

```
18 Объявляет — static TMulticastDelegate<void(const FText3DBuildContext&)> StaticDelegate;
19 Возвращает StaticDelegate
```

<a id="sym-911389"></a>

## UE::Text3D::FText3DBuildContext::FText3DBuildContext

Plugins/VirtualProduction/Text3D/Source/Text3D/Private/Text3DDelegates.cpp, строка 24 · function

```
UE::Text3D::FText3DBuildContext::FText3DBuildContext(const Renderer::FUpdateParameters & InUpdateParameters)
```

AST · строки 24–27

```
25 Инициализирует — : UpdateFlags(InUpdateParameters.UpdateFlags)
26 Пустое тело функции.
```

<a id="sym-911390"></a>

## UE::Text3D::BroadcastPreRendererUpdate

Plugins/VirtualProduction/Text3D/Source/Text3D/Private/Text3DDelegates.cpp, строка 29 · function

```
void UE::Text3D::BroadcastPreRendererUpdate(const FText3DBuildContext & InBuildContext)
```

AST · строки 29–32

```
31 Вызывает Private::GetPreRendererUpdateDelegate().Broadcast(InBuildContext)
```

<a id="sym-911391"></a>

## UE::Text3D::BroadcastPostRendererUpdate

Plugins/VirtualProduction/Text3D/Source/Text3D/Private/Text3DDelegates.cpp, строка 34 · function

```
void UE::Text3D::BroadcastPostRendererUpdate(const FText3DBuildContext & InBuildContext)
```

AST · строки 34–37

```
36 Вызывает Private::GetPostRendererUpdateDelegate().Broadcast(InBuildContext)
```

<a id="sym-911392"></a>

## UE::Text3D::OnText3DPreRendererUpdate

Plugins/VirtualProduction/Text3D/Source/Text3D/Private/Text3DDelegates.cpp, строка 39 · function

```
TMulticastDelegateRegistration<void (const FText3DBuildContext &)> & UE::Text3D::OnText3DPreRendererUpdate()
```

Возвращает результат Private::GetPreRendererUpdateDelegate без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

Границы Ctags · строки 39–42

```
41 Возвращает Private::GetPreRendererUpdateDelegate()
```

<a id="sym-911393"></a>

## UE::Text3D::OnText3DPostRendererUpdate

Plugins/VirtualProduction/Text3D/Source/Text3D/Private/Text3DDelegates.cpp, строка 44 · function

```
TMulticastDelegateRegistration<void (const FText3DBuildContext &)> & UE::Text3D::OnText3DPostRendererUpdate()
```

Возвращает результат Private::GetPostRendererUpdateDelegate без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

Границы Ctags · строки 44–47

```
46 Возвращает Private::GetPostRendererUpdateDelegate()
```

<a id="sym-911394"></a>

## UE::Text3D::Material::GetSlotNames

Plugins/VirtualProduction/Text3D/Source/Text3D/Private/Text3DInternalTypes.cpp, строка 10 · function

```
TConstArrayView<FName> UE::Text3D::Material::GetSlotNames()
```

AST · строки 10–19

```
12 Объявляет — static const TArray<FName> SlotNames = { TEXT("Front"), TEXT("Bevel"), TEXT("Extrude"), TEXT("Back"), };
18 Возвращает SlotNames
```

<a id="sym-911395"></a>

## UE::Text3D::Material::GetSlotNames

Plugins/VirtualProduction/Text3D/Source/Text3D/Private/Text3DInternalTypes.h, строка 11 · prototype

```
TConstArrayView<FName> UE::Text3D::Material::GetSlotNames()
```

[Разбор связанной реализации](symbols-0912.md#sym-911394)

<a id="sym-911396"></a>

## DEFINE_LOG_CATEGORY

Plugins/VirtualProduction/Text3D/Source/Text3D/Private/Text3DModule.cpp, строка 8 · prototype

```
DEFINE_LOG_CATEGORY(LogText3D)
```

[Одноимённые определения макроса](macros.md#macro-422)

<a id="sym-911397"></a>

## IMPLEMENT_MODULE

Plugins/VirtualProduction/Text3D/Source/Text3D/Private/Text3DModule.cpp, строка 10 · prototype

```
IMPLEMENT_MODULE(FText3DModule,Text3D)
```

[Одноимённые определения макроса](macros.md#macro-656)

<a id="sym-911398"></a>

## FText3DModule::FText3DModule

Plugins/VirtualProduction/Text3D/Source/Text3D/Private/Text3DModule.cpp, строка 12 · function

```
FText3DModule::FText3DModule()
```

AST · строки 12–17

```
14 Ветка препроцессора — #if WITH_FREETYPE
15   Записывает в FreeTypeLib значение nullptr
```

<a id="sym-911399"></a>

## FText3DModule::StartupModule

Plugins/VirtualProduction/Text3D/Source/Text3D/Private/Text3DModule.cpp, строка 19 · function

```
void FText3DModule::StartupModule()
```

AST · строки 19–27

```
22 Вызывает FModuleManager::Get().LoadModule(TEXT("GeometryMask"))
24 Ветка препроцессора — #if WITH_FREETYPE
25   Вызывает FT_Init_FreeType(&FreeTypeLib)
```

<a id="sym-911400"></a>

## FText3DModule::ShutdownModule

Plugins/VirtualProduction/Text3D/Source/Text3D/Private/Text3DModule.cpp, строка 29 · function

```
void FText3DModule::ShutdownModule()
```

AST · строки 29–35

```
31 Ветка препроцессора — #if WITH_FREETYPE
32   Вызывает FT_Done_FreeType(FreeTypeLib)
33   Записывает в FreeTypeLib значение nullptr
```

<a id="sym-911401"></a>

## FText3DModule::GetFreeTypeLibrary

Plugins/VirtualProduction/Text3D/Source/Text3D/Private/Text3DModule.cpp, строка 38 · function

```
FT_Library FText3DModule::GetFreeTypeLibrary()
```

AST · строки 38–42

```
40 Объявляет — const FText3DModule& Instance = FModuleManager::LoadModuleChecked<FText3DModule>("Text3D");
41 Возвращает Instance.FreeTypeLib
```

<a id="sym-911402"></a>

## FText3DModule::FText3DModule

Plugins/VirtualProduction/Text3D/Source/Text3D/Private/Text3DModule.h, строка 28 · prototype

```
FText3DModule::FText3DModule()
```

[Разбор связанной реализации](symbols-0912.md#sym-911398)

<a id="sym-911403"></a>

## FText3DModule::StartupModule

Plugins/VirtualProduction/Text3D/Source/Text3D/Private/Text3DModule.h, строка 31 · prototype

```
void FText3DModule::StartupModule()
```

[Разбор связанной реализации](symbols-0912.md#sym-911399)

Комментарий исходника

```
~ Begin IModuleInterface
```

<a id="sym-911404"></a>

## FText3DModule::ShutdownModule

Plugins/VirtualProduction/Text3D/Source/Text3D/Private/Text3DModule.h, строка 32 · prototype

```
void FText3DModule::ShutdownModule()
```

[Разбор связанной реализации](symbols-0912.md#sym-911400)

<a id="sym-911405"></a>

## FText3DModule::GetFreeTypeLibrary

Plugins/VirtualProduction/Text3D/Source/Text3D/Private/Text3DModule.h, строка 36 · prototype

```
FT_Library FText3DModule::GetFreeTypeLibrary()
```

[Разбор связанной реализации](symbols-0912.md#sym-911401)

<a id="sym-911406"></a>

## UE::Text3D::FText3DSceneViewExtension::SetupView

Plugins/VirtualProduction/Text3D/Source/Text3D/Private/Text3DSceneViewExtension.cpp, строка 20 · function

```
void UE::Text3D::FText3DSceneViewExtension::SetupView(FSceneViewFamily & InViewFamily,FSceneView & InView)
```

AST · строки 20–30

```
22 Если (!InViewFamily.Scene)
24   Завершает вызов без значения
26 Если (const IText3DBuildSystemInterface* const BuildSystem = Utilities::FindBuildSystem(InViewFamily.Scene->GetWorld()))
28   Вызывает BuildSystem->HidePrimitivesBeingBuilt(InView)
```

<a id="sym-911407"></a>

## UE::Text3D::FText3DSceneViewExtension::IsActiveThisFrame_Internal

Plugins/VirtualProduction/Text3D/Source/Text3D/Private/Text3DSceneViewExtension.cpp, строка 32 · function

```
bool UE::Text3D::FText3DSceneViewExtension::IsActiveThisFrame_Internal(const FSceneViewExtensionContext & InContext) const
```

AST · строки 32–42

```
34 Объявляет — const bool bEnabled = Private::CVarHidePrimitivesWhileBuilding.GetValueOnGameThread();
35 Если (!bEnabled)
37   Возвращает false
40 Объявляет — const IText3DBuildSystemInterface* const BuildSystem = Utilities::FindBuildSystem(InContext.GetWorld());
41 Возвращает BuildSystem && BuildSystem->IsBuildInProgress()
```

<a id="sym-911408"></a>

## UE::Text3D::FText3DSceneViewExtension::FText3DSceneViewExtension

Plugins/VirtualProduction/Text3D/Source/Text3D/Private/Text3DSceneViewExtension.h, строка 14 · function

```
UE::Text3D::FText3DSceneViewExtension::FText3DSceneViewExtension(const FAutoRegister & InAutoRegister)
```

AST · строки 14–17

```
15 Инициализирует — : FSceneViewExtensionBase(InAutoRegister)
16 Пустое тело функции.
```

<a id="sym-911409"></a>

## UE::Text3D::FText3DSceneViewExtension::SetupView

Plugins/VirtualProduction/Text3D/Source/Text3D/Private/Text3DSceneViewExtension.h, строка 21 · prototype

```
void UE::Text3D::FText3DSceneViewExtension::SetupView(FSceneViewFamily & InViewFamily,FSceneView & InView)
```

[Разбор связанной реализации](symbols-0912.md#sym-911406)

Комментарий исходника

```
~ Begin FSceneViewExtensionBase
```

<a id="sym-911410"></a>

## UE::Text3D::FText3DSceneViewExtension::IsActiveThisFrame_Internal

Plugins/VirtualProduction/Text3D/Source/Text3D/Private/Text3DSceneViewExtension.h, строка 22 · prototype

```
bool UE::Text3D::FText3DSceneViewExtension::IsActiveThisFrame_Internal(const FSceneViewExtensionContext & Context) const
```

[Разбор связанной реализации](symbols-0912.md#sym-911407)

<a id="sym-911411"></a>

## UE::Text3D::Geometry::FCachedFontFaceGlyphHandle::FCachedFontFaceGlyphHandle

Plugins/VirtualProduction/Text3D/Source/Text3D/Private/Text3DTypes.cpp, строка 9 · function

```
UE::Text3D::Geometry::FCachedFontFaceGlyphHandle::FCachedFontFaceGlyphHandle(const FText3DFontFaceCache & InFontFaceCache,uint32 InGlyphIndex,const FGlyphMeshParameters & InGlyphMeshParameters)
```

AST · строки 9–27

```
11 Записывает в GlyphIndex значение InGlyphIndex
12 Записывает в FontFaceHash значение GetTypeHash(InFontFaceCache)
13 Записывает в GlyphMeshHash значение FText3DFontFaceCache::GetGlyphMeshHash(InGlyphIndex, InGlyphMeshParameters)
15 Если (FText3DCachedMesh* CachedMesh = Resolve())
17   Операция — CachedMesh->RefCount++
19 Иначе
21   Вызывает UE_LOGF(LogText3D, Warning, "Constructed glyph handle does not point to a valid entry! No ref counting will occur. Glyph Index: %d, Font Face Hash: %u, Glyph Mesh Hash: %u. Font Face: %ls" , GlyphIndex , FontFaceHash , GlyphMeshHash , *InFontFaceCache.ToDebugString())
```

<a id="sym-911412"></a>

## UE::Text3D::Geometry::FCachedFontFaceGlyphHandle::FCachedFontFaceGlyphHandle

Plugins/VirtualProduction/Text3D/Source/Text3D/Private/Text3DTypes.cpp, строка 29 · function

```
UE::Text3D::Geometry::FCachedFontFaceGlyphHandle::FCachedFontFaceGlyphHandle(const FCachedFontFaceGlyphHandle & InOther)
```

AST · строки 29–32

```
31 Записывает в *this значение InOther
```

<a id="sym-911413"></a>

## UE::Text3D::Geometry::FCachedFontFaceGlyphHandle::FCachedFontFaceGlyphHandle

Plugins/VirtualProduction/Text3D/Source/Text3D/Private/Text3DTypes.cpp, строка 34 · function

```
UE::Text3D::Geometry::FCachedFontFaceGlyphHandle::FCachedFontFaceGlyphHandle(FCachedFontFaceGlyphHandle && InOther)
```

AST · строки 34–37

```
36 Записывает в *this значение MoveTemp(InOther)
```

<a id="sym-911414"></a>

## UE::Text3D::Geometry::FCachedFontFaceGlyphHandle::~FCachedFontFaceGlyphHandle

Plugins/VirtualProduction/Text3D/Source/Text3D/Private/Text3DTypes.cpp, строка 39 · function

```
UE::Text3D::Geometry::FCachedFontFaceGlyphHandle::~FCachedFontFaceGlyphHandle()
```

Передаёт управление Unset без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 39–42

```
41 Вызывает Unset()
```

<a id="sym-911415"></a>

## UE::Text3D::Geometry::FCachedFontFaceGlyphHandle::operator =

Plugins/VirtualProduction/Text3D/Source/Text3D/Private/Text3DTypes.cpp, строка 44 · function

```
FCachedFontFaceGlyphHandle & UE::Text3D::Geometry::FCachedFontFaceGlyphHandle::operator =(const FCachedFontFaceGlyphHandle & InOther)
```

Границы Ctags · строки 44–58

```
46 Если (this != &InOther)
48   Вызывает Unset()
49   Записывает в FontFaceHash значение InOther.FontFaceHash
50   Записывает в GlyphIndex значение InOther.GlyphIndex
51   Записывает в GlyphMeshHash значение InOther.GlyphMeshHash
52   Если (FText3DCachedMesh* CachedMesh = Resolve())
54     Операция — CachedMesh->RefCount++
57 Возвращает *this
```

<a id="sym-911416"></a>

## UE::Text3D::Geometry::FCachedFontFaceGlyphHandle::operator =

Plugins/VirtualProduction/Text3D/Source/Text3D/Private/Text3DTypes.cpp, строка 60 · function

```
FCachedFontFaceGlyphHandle & UE::Text3D::Geometry::FCachedFontFaceGlyphHandle::operator =(FCachedFontFaceGlyphHandle && InOther)
```

Границы Ctags · строки 60–73

```
62 Если (this != &InOther)
64   Вызывает Unset()
65   Записывает в FontFaceHash значение InOther.FontFaceHash
66   Записывает в GlyphIndex значение InOther.GlyphIndex
67   Записывает в GlyphMeshHash значение InOther.GlyphMeshHash
68   Записывает в InOther.FontFaceHash значение 0
69   Записывает в InOther.GlyphIndex значение 0
70   Записывает в InOther.GlyphMeshHash значение 0
72 Возвращает *this
```

<a id="sym-911417"></a>

## UE::Text3D::Geometry::FCachedFontFaceGlyphHandle::Unset

Plugins/VirtualProduction/Text3D/Source/Text3D/Private/Text3DTypes.cpp, строка 75 · function

```
void UE::Text3D::Geometry::FCachedFontFaceGlyphHandle::Unset()
```

AST · строки 75–88

```
77 Если (FText3DCachedMesh* CachedMesh = Resolve())
79   Если (CachedMesh->RefCount == 0 || --CachedMesh->RefCount == 0)
81     Вызывает UText3DEngineSubsystem::Get()->ScheduleCacheCleanup()
85 Записывает в FontFaceHash значение 0
86 Записывает в GlyphMeshHash значение 0
87 Записывает в GlyphIndex значение 0
```

<a id="sym-911418"></a>

## UE::Text3D::Geometry::FCachedFontFaceGlyphHandle::Resolve

Plugins/VirtualProduction/Text3D/Source/Text3D/Private/Text3DTypes.cpp, строка 90 · function

```
const FText3DCachedMesh * UE::Text3D::Geometry::FCachedFontFaceGlyphHandle::Resolve() const
```

AST · строки 90–107

```
92 Если (IsValid())
94   Если (UText3DEngineSubsystem* Text3DSubsystem = UText3DEngineSubsystem::Get())
96     Если (const FText3DFontFaceCache* CachedFontFace = Text3DSubsystem->FindCachedFontFace(FontFaceHash))
98       Если (const FText3DCachedMesh* CachedMesh = CachedFontFace->FindGlyphMesh(GlyphMeshHash))
100         Возвращает CachedMesh
106 Возвращает nullptr
```

<a id="sym-911419"></a>

## UE::Text3D::Geometry::FCachedFontFaceGlyphHandle::Resolve

Plugins/VirtualProduction/Text3D/Source/Text3D/Private/Text3DTypes.cpp, строка 109 · function

```
FText3DCachedMesh * UE::Text3D::Geometry::FCachedFontFaceGlyphHandle::Resolve()
```

AST · строки 109–126

```
111 Если (IsValid())
113   Если (UText3DEngineSubsystem* Text3DSubsystem = UText3DEngineSubsystem::Get())
115     Если (FText3DFontFaceCache* CachedFontFace = Text3DSubsystem->FindCachedFontFace(FontFaceHash))
117       Если (FText3DCachedMesh* CachedMesh = CachedFontFace->FindGlyphMesh(GlyphMeshHash))
119         Возвращает CachedMesh
125 Возвращает nullptr
```

<a id="sym-911420"></a>

## UText3DTokenBase::PostEditChangeProperty

Plugins/VirtualProduction/Text3D/Source/Text3D/Private/Tokens/Text3DTokenBase.cpp, строка 8 · function

```
void UText3DTokenBase::PostEditChangeProperty(FPropertyChangedEvent & InPropertyChangedEvent)
```

AST · строки 8–19

```
10 Вызывает Super::PostEditChangeProperty(InPropertyChangedEvent)
12 Объявляет — const FName MemberName = InPropertyChangedEvent.GetMemberPropertyName();
14 Если (MemberName == GET_MEMBER_NAME_CHECKED(UText3DTokenBase, TokenName) || MemberName == GET_MEMBER_NAME_CHECKED(UText3DTokenBase, Content))
17   Вызывает OnTokenPropertiesChanged()
```

<a id="sym-911421"></a>

## UText3DTokenBase::SetTokenName

Plugins/VirtualProduction/Text3D/Source/Text3D/Private/Tokens/Text3DTokenBase.cpp, строка 22 · function

```
void UText3DTokenBase::SetTokenName(FName InName)
```

AST · строки 22–31

```
24 Если (InName == TokenName)
26   Завершает вызов без значения
29 Записывает в TokenName значение InName
30 Вызывает OnTokenPropertiesChanged()
```

<a id="sym-911422"></a>

## UText3DTokenBase::SetContent

Plugins/VirtualProduction/Text3D/Source/Text3D/Private/Tokens/Text3DTokenBase.cpp, строка 33 · function

```
void UText3DTokenBase::SetContent(const FText & InContent)
```

AST · строки 33–42

```
35 Если (InContent.EqualTo(Content))
37   Завершает вызов без значения
40 Записывает в Content значение InContent
41 Вызывает OnTokenPropertiesChanged()
```

<a id="sym-911423"></a>

## UText3DTokenBase::OnTokenPropertiesChanged

Plugins/VirtualProduction/Text3D/Source/Text3D/Private/Tokens/Text3DTokenBase.cpp, строка 44 · function

```
void UText3DTokenBase::OnTokenPropertiesChanged()
```

AST · строки 44–53

```
46 Если (!TokenName.IsNone())
48   Если (UText3DComponent* Text3DComponent = GetTypedOuter<UText3DComponent>())
50     Вызывает Text3DComponent->RequestUpdate(EText3DRendererFlags::All)
```

<a id="sym-911424"></a>

## UText3DTokenBase::CollectTokens

Plugins/VirtualProduction/Text3D/Source/Text3D/Private/Tokens/Text3DTokenBase.cpp, строка 55 · function

```
void UText3DTokenBase::CollectTokens(FFormatNamedArguments & InNamedArguments)
```

AST · строки 55–67

```
57 Если (!TokenName.IsNone())
59   Объявляет — const FString TokenPattern = TokenName.ToString();
60   Объявляет — const FString EscapeTokenPattern = FString::Printf(TEXT("\\%s\\"), *TokenPattern);
61   Объявляет — const FString EscapeTokenMarker = FString::Printf(TEXT("{%s}"), *TokenPattern);
64   Вызывает InNamedArguments.Add(*EscapeTokenPattern, FText::FromString(EscapeTokenMarker))
65   Вызывает InNamedArguments.Add(*TokenPattern, Content)
```

<a id="sym-911425"></a>

## UE::Text3D::FScopedLog::FScopedLog

Plugins/VirtualProduction/Text3D/Source/Text3D/Private/Utilities/Text3DScopedLog.cpp, строка 20 · function

```
UE::Text3D::FScopedLog::FScopedLog()
```

AST · строки 20–23

```
22 Операция — ++Private::ScopeLevel
```

<a id="sym-911426"></a>

## UE::Text3D::FScopedLog::~FScopedLog

Plugins/VirtualProduction/Text3D/Source/Text3D/Private/Utilities/Text3DScopedLog.cpp, строка 25 · function

```
UE::Text3D::FScopedLog::~FScopedLog()
```

AST · строки 25–28

```
27 Операция — --Private::ScopeLevel
```

<a id="sym-911427"></a>

## UE::Text3D::FScopedLog::GetLogPrefix

Plugins/VirtualProduction/Text3D/Source/Text3D/Private/Utilities/Text3DScopedLog.cpp, строка 30 · function

```
const TCHAR * UE::Text3D::FScopedLog::GetLogPrefix() const
```

AST · строки 30–44

```
32 Если (Private::ScopeLevel <= 0)
34   Объявляет — static TPair<uint64, FString> CachedFrameCounter(0, FString());
35   Если (CachedFrameCounter.Key != GFrameCounter)
37     Записывает в CachedFrameCounter.Value значение FString::Printf(TEXT("[%llu] "), GFrameCounter)
39   Возвращает *CachedFrameCounter.Value
41 Объявляет — constexpr int32 NumSpacesPerScopeLevel = 3;
43 Возвращает FCString::Spc(Private::ScopeLevel * NumSpacesPerScopeLevel)
```

<a id="sym-911428"></a>

## UE::Text3D::FScopedLog::FScopedLog

Plugins/VirtualProduction/Text3D/Source/Text3D/Private/Utilities/Text3DScopedLog.h, строка 17 · prototype

```
UE::Text3D::FScopedLog::FScopedLog()
```

[Разбор связанной реализации](symbols-0912.md#sym-911425)

<a id="sym-911429"></a>

## UE::Text3D::FScopedLog::~FScopedLog

Plugins/VirtualProduction/Text3D/Source/Text3D/Private/Utilities/Text3DScopedLog.h, строка 18 · prototype

```
UE::Text3D::FScopedLog::~FScopedLog()
```

[Разбор связанной реализации](symbols-0912.md#sym-911426)

<a id="sym-911430"></a>

## UE::Text3D::FScopedLog::GetLogPrefix

Plugins/VirtualProduction/Text3D/Source/Text3D/Private/Utilities/Text3DScopedLog.h, строка 20 · prototype

```
const TCHAR * UE::Text3D::FScopedLog::GetLogPrefix() const
```

[Разбор связанной реализации](symbols-0912.md#sym-911427)

<a id="sym-911431"></a>

## UE::Text3D::Utilities::FindBuildSystem

Plugins/VirtualProduction/Text3D/Source/Text3D/Private/Utilities/Text3DUtilities.cpp, строка 38 · function

```
THIRD_PARTY_INCLUDES_START THIRD_PARTY_INCLUDES_END IText3DBuildSystemInterface * UE::Text3D::Utilities::FindBuildSystem(const UObject * InWorldContextObject)
```

Границы Ctags · строки 38–49

```
40 Если (!GEngine)
42   Возвращает nullptr
44 Если (const UWorld* const World = GEngine->GetWorldFromContextObject(InWorldContextObject, EGetWorldErrorMode::LogAndReturnNull))
46   Возвращает World->GetSubsystem<UText3DBuildSystem>()
48 Возвращает nullptr
```

<a id="sym-911432"></a>

## UE::Text3D::Utilities::Font::GetSanitizeFontName

Plugins/VirtualProduction/Text3D/Source/Text3D/Private/Utilities/Text3DUtilities.cpp, строка 51 · function

```
bool UE::Text3D::Utilities::Font::GetSanitizeFontName(const UFont * InFont,FString & OutFontName)
```

Границы Ctags · строки 51–60

```
53 Если (GetFontName(InFont, OutFontName))
55   Вызывает SanitizeFontName(OutFontName)
56   Возвращает true
59 Возвращает false
```

<a id="sym-911433"></a>

## UE::Text3D::Utilities::Font::GetFontName

Plugins/VirtualProduction/Text3D/Source/Text3D/Private/Utilities/Text3DUtilities.cpp, строка 62 · function

```
bool UE::Text3D::Utilities::Font::GetFontName(const UFont * InFont,FString & OutFontName)
```

Границы Ctags · строки 62–93

```
64 Если (!IsValid(InFont))
66   Возвращает false
69 Объявляет — FString FontAssetName;
70 Объявляет — FString FontImportName = InFont->ImportOptions.FontName;
72 Если (InFont->GetFName() == NAME_None)
74   Записывает в FontAssetName значение InFont->LegacyFontName.ToString()
76 Иначе
78   Записывает в FontAssetName значение InFont->GetName()
83 Если (FontAssetName.Contains(TEXT("Roboto")) || FontImportName == TEXT("Arial"))
85   Записывает в OutFontName значение FontAssetName
87 Иначе
89   Записывает в OutFontName значение FontImportName
92 Возвращает !OutFontName.IsEmpty()
```

<a id="sym-911434"></a>

## UE::Text3D::Utilities::Font::SanitizeFontName

Plugins/VirtualProduction/Text3D/Source/Text3D/Private/Utilities/Text3DUtilities.cpp, строка 95 · function

```
void UE::Text3D::Utilities::Font::SanitizeFontName(FString & InOutFontName)
```

Границы Ctags · строки 95–115

```
100 Объявляет — const TCHAR* InvalidObjectChar = INVALID_OBJECTNAME_CHARACTERS;
101 Цикл с условием — while (*InvalidObjectChar)
103   Вызывает InOutFontName.ReplaceCharInline(*InvalidObjectChar, TCHAR(' '), ESearchCase::CaseSensitive)
104   Операция — ++InvalidObjectChar
107 Объявляет — const TCHAR* InvalidPackageChar = INVALID_LONGPACKAGE_CHARACTERS;
108 Цикл с условием — while (*InvalidPackageChar)
110   Вызывает InOutFontName.ReplaceCharInline(*InvalidPackageChar, TCHAR(' '), ESearchCase::CaseSensitive)
111   Операция — ++InvalidPackageChar
114 Вызывает InOutFontName.RemoveSpacesInline()
```

<a id="sym-911435"></a>

## UE::Text3D::Utilities::Font::GetFontStyle

Plugins/VirtualProduction/Text3D/Source/Text3D/Private/Utilities/Text3DUtilities.cpp, строка 117 · function

```
bool UE::Text3D::Utilities::Font::GetFontStyle(const UFont * InFont,EText3DFontStyleFlags & OutFontStyleFlags)
```

Границы Ctags с фрагментами · строки 117–195

```
119 Ветка препроцессора — #if WITH_FREETYPE
120   Если (!IsValid(InFont))
122     Возвращает false
125   Объявляет — const FCompositeFont* const CompositeFont = InFont->GetCompositeFont();
126   Если (!CompositeFont || CompositeFont->DefaultTypeface.Fonts.IsEmpty())
128     Возвращает false
131   Записывает в OutFontStyleFlags значение EText3DFontStyleFlags::None
133   Перебор — for (const FTypefaceEntry& TypefaceEntry : CompositeFont->DefaultTypeface.Fonts)
135     Объявляет — const FFontFaceDataConstPtr FaceData = TypefaceEntry.Font.GetFontFaceData();
137     Если (FaceData.IsValid() && FaceData->HasData() && FaceData->GetData().Num() > 0)
139       Объявляет — const TArray<uint8> Data = FaceData->GetData();
141       Объявляет — FT_Face FreeTypeFace = nullptr;
142       Объявляет — const FT_Error Error = FT_New_Memory_Face(FText3DModule::GetFreeTypeLibrary(), Data.GetData(), Data.Num(), 0, &FreeTypeFace);
143       Если (Error)
146         Вызывает ensureAlwaysMsgf(FreeTypeFace == nullptr, TEXT("FT_New_Memory_Face failed but also returned a non-null FT_Face. This is unexpected and may leak memory!"))
147         Записывает в FreeTypeFace значение nullptr
150       Если (FreeTypeFace)
152         Если (FreeTypeFace->style_flags & FT_STYLE_FLAG_ITALIC)
154           Вызывает EnumAddFlags(OutFontStyleFlags, EText3DFontStyleFlags::Italic)
157         Если (FreeTypeFace->style_flags & FT_STYLE_FLAG_BOLD)
159           Вызывает EnumAddFlags(OutFontStyleFlags, EText3DFontStyleFlags::Bold)
162         Если (FreeTypeFace->style_flags & FT_FACE_FLAG_FIXED_WIDTH)
164           Вызывает EnumAddFlags(OutFontStyleFlags, EText3DFontStyleFlags::Monospace)
167         Вызывает FT_Done_Face(FreeTypeFace)
173   Объявляет — int32 Height;
175   Объявляет — int32 SpaceWidth;
176   Вызывает InFont->GetStringHeightAndWidth(TEXT(" "), Height, SpaceWidth)
178   Объявляет — int32 LWidth;
179   Вызывает InFont->GetStringHeightAndWidth(TEXT("l"), Height, LWidth)
181   Объявляет — int32 WWidth;
182   Вызывает InFont->GetStringHeightAndWidth(TEXT("W"), Height, WWidth)
184   Если ((SpaceWidth == LWidth) && (SpaceWidth == WWidth))
186     Вызывает EnumAddFlags(OutFontStyleFlags, EText3DFontStyleFlags::Monospace)
190   Возвращает true
191   Ветка препроцессора — #else
192     Вызывает UE_LOGF(LogText3D, Warning, "FreeType is not available, cannot proceed without it")
193     Возвращает false
```

<a id="sym-911436"></a>

## UE::Text3D::Utilities::Font::GetFontStyle

Plugins/VirtualProduction/Text3D/Source/Text3D/Private/Utilities/Text3DUtilities.cpp, строка 197 · function

```
bool UE::Text3D::Utilities::Font::GetFontStyle(const FText3DFontFamily & InFontFamily,EText3DFontStyleFlags & OutFontStyleFlags)
```

Границы Ctags с фрагментами · строки 197–241

```
199 Записывает в OutFontStyleFlags значение EText3DFontStyleFlags::None
201 Ветка препроцессора — #if WITH_FREETYPE
202   Если (InFontFamily.FontFacePaths.IsEmpty())
204     Возвращает false
207   Перебор — for (const TPair<FString, FString>& FontFace : InFontFamily.FontFacePaths)
209     Если (FPaths::FileExists(FontFace.Value))
211       Объявляет — FT_Face FreeTypeFace;
212       Вызывает FT_New_Face(FText3DModule::GetFreeTypeLibrary(), TCHAR_TO_ANSI(*FontFace.Value), 0, &FreeTypeFace)
214       Если (FreeTypeFace)
216         Если (FreeTypeFace->style_flags & FT_STYLE_FLAG_ITALIC)
218           Вызывает EnumAddFlags(OutFontStyleFlags, EText3DFontStyleFlags::Italic)
221         Если (FreeTypeFace->style_flags & FT_STYLE_FLAG_BOLD)
223           Вызывает EnumAddFlags(OutFontStyleFlags, EText3DFontStyleFlags::Bold)
226         Если (FreeTypeFace->style_flags & FT_FACE_FLAG_FIXED_WIDTH)
228           Вызывает EnumAddFlags(OutFontStyleFlags, EText3DFontStyleFlags::Monospace)
231         Вызывает FT_Done_Face(FreeTypeFace)
236   Возвращает true
237   Ветка препроцессора — #else
238     Вызывает UE_LOGF(LogText3D, Warning, "FreeType is not available, cannot proceed without it")
239     Возвращает false
```

<a id="sym-911437"></a>

## UE::Text3D::Utilities::Font::GetFontFaces

Plugins/VirtualProduction/Text3D/Source/Text3D/Private/Utilities/Text3DUtilities.cpp, строка 243 · function

```
bool UE::Text3D::Utilities::Font::GetFontFaces(const UFont * InFont,TArray<UFontFace * > & OutFontFaces)
```

Границы Ctags · строки 243–261

```
245 Вызывает OutFontFaces.Empty()
247 Если (!IsValid(InFont))
249   Возвращает false
252 Перебор — for (const FTypefaceEntry& TypefaceEntry : InFont->GetCompositeFont()->DefaultTypeface.Fonts)
254   Если (const UFontFace* FontFace = Cast<UFontFace>(TypefaceEntry.Font.GetFontFaceAsset()))
256     Вызывает OutFontFaces.Add(const_cast<UFontFace*>(FontFace))
260 Возвращает !OutFontFaces.IsEmpty()
```

<a id="sym-911438"></a>

## UE::Text3D::Utilities::Conversion::PickAssetPath

Plugins/VirtualProduction/Text3D/Source/Text3D/Private/Utilities/Text3DUtilities.cpp, строка 264 · function

```
bool UE::Text3D::Utilities::Conversion::PickAssetPath(const FString & InDefaultPath,FString & OutPickedPath)
```

Границы Ctags · строки 264–278

```
266 Объявляет — TSharedPtr<SDlgPickPath> DialogWidget = SNew(SDlgPickPath) .Title(LOCTEXT("PickAssetsLocation", "Choose Asset(s) Location")) .DefaultPath(FText::FromString(InDefaultPath));
270 Если (DialogWidget->ShowModal() != EAppReturnType::Ok)
272   Записывает в OutPickedPath значение TEXT("")
273   Возвращает false
276 Записывает в OutPickedPath значение DialogWidget->GetPath().ToString() + TEXT("/")
277 Возвращает true
```

<a id="sym-911439"></a>

## UE::Text3D::Utilities::Conversion::ConvertToStaticMesh

Plugins/VirtualProduction/Text3D/Source/Text3D/Private/Utilities/Text3DUtilities.cpp, строка 280 · function

```
AStaticMeshActor * UE::Text3D::Utilities::Conversion::ConvertToStaticMesh(const UText3DComponent * InComponent)
```

Границы Ctags · строки 280–365

```
282 Объявляет — AStaticMeshActor* NewActor = nullptr;
284 Если (!IsValid(InComponent))
286   Возвращает NewActor
289 Объявляет — UWorld* World = InComponent->GetWorld();
290 Объявляет — AActor* Owner = InComponent->GetOwner();
292 Если (!IsValid(World) || !IsValid(Owner) || Owner->bIsEditorPreviewActor )
297   Возвращает NewActor
300 Объявляет — const UPackage* CurrentPackage = InComponent->GetPackage();
301 Объявляет — FString PackagePath;
302 Если (!CurrentPackage || !PickAssetPath(CurrentPackage->GetLoadedPath().GetPackageName(), PackagePath))
304   Возвращает NewActor
307 Объявляет — const FString AssetPath = PackagePath + Owner->GetActorNameOrLabel() + TEXT("_Merged_") + FString::FromInt(Owner->GetUniqueID());
309 Объявляет — TArray<UPrimitiveComponent*> PrimitiveComponents;
310 Вызывает Owner->GetComponents(PrimitiveComponents)
312 Если (PrimitiveComponents.IsEmpty())
314   Возвращает NewActor
317 Объявляет — const IMeshMergeUtilities& MeshMergeUtilities = FModuleManager::Get().LoadModuleChecked<IMeshMergeModule>("MeshMergeUtilities").GetUtilities();
318 Объявляет — FMeshMergingSettings MergeSettings;
319 Записывает в MergeSettings.bBakeVertexDataToMesh значение false
320 Записывает в MergeSettings.bMergeMaterials значение false
321 Записывает в MergeSettings.bMergeEquivalentMaterials значение false
322 Записывает в MergeSettings.bUseVertexDataForBakingMaterial значение false
323 Объявляет — TArray<UObject*> OutObjects;
324 Объявляет — FVector OutLocation;
325 Вызывает MeshMergeUtilities.MergeComponentsToStaticMesh(PrimitiveComponents, nullptr, MergeSettings, nullptr, nullptr, AssetPath, OutObjects, OutLocation, 1.f, false)
327 Если (OutObjects.IsEmpty())
329   Возвращает NewActor
332 Объявляет — UStaticMesh* Mesh = Cast<UStaticMesh>(OutObjects[0]);
334 Если (!Mesh)
336   Возвращает NewActor
339 Объявляет — const UText3DProjectSettings* Text3DSettings = UText3DProjectSettings::Get();
340 Цикл — for (int32 Index = 0; Index < Mesh->GetStaticMaterials().Num(); Index++)
342   Вызывает Mesh->SetMaterial(Index, Text3DSettings->GetDefaultMaterial())
346 Объявляет — FActorSpawnParameters SpawnParameters;
347 Записывает в SpawnParameters.Owner значение Owner
348 Записывает в SpawnParameters.ObjectFlags значение Owner->GetFlags()
349 Записывает в SpawnParameters.bTemporaryEditorActor значение false
351 Объявляет — const FTransform& Transform = InComponent->GetComponentTransform();
352 Записывает в NewActor значение World->SpawnActor<AStaticMeshActor>(AStaticMeshActor::StaticClass(), Transform, SpawnParameters)
354 Если (!NewActor)
356   Возвращает NewActor
359 Вызывает NewActor->SetMobility(EComponentMobility::Movable)
361 Объявляет — UStaticMeshComponent* StaticMeshComponent = NewActor->GetStaticMeshComponent();
362 Вызывает StaticMeshComponent->SetStaticMesh(Mesh)
364 Возвращает NewActor
```

<a id="sym-911440"></a>

## UText3DCharacterBase::GetRelativeLocationPropertyName

Plugins/VirtualProduction/Text3D/Source/Text3D/Public/Characters/Text3DCharacterBase.h, строка 20 · prototype

```
FName UText3DCharacterBase::GetRelativeLocationPropertyName()
```

[Разбор связанной реализации](symbols-0911.md#sym-910400)

<a id="sym-911441"></a>

## UText3DCharacterBase::GetRelativeRotationPropertyName

Plugins/VirtualProduction/Text3D/Source/Text3D/Public/Characters/Text3DCharacterBase.h, строка 21 · prototype

```
FName UText3DCharacterBase::GetRelativeRotationPropertyName()
```

[Разбор связанной реализации](symbols-0911.md#sym-910401)

<a id="sym-911442"></a>

## UText3DCharacterBase::GetRelativeScalePropertyName

Plugins/VirtualProduction/Text3D/Source/Text3D/Public/Characters/Text3DCharacterBase.h, строка 22 · prototype

```
FName UText3DCharacterBase::GetRelativeScalePropertyName()
```

[Разбор связанной реализации](symbols-0911.md#sym-910402)

<a id="sym-911443"></a>

## UText3DCharacterBase::GetVisiblePropertyName

Plugins/VirtualProduction/Text3D/Source/Text3D/Public/Characters/Text3DCharacterBase.h, строка 23 · prototype

```
FName UText3DCharacterBase::GetVisiblePropertyName()
```

[Разбор связанной реализации](symbols-0911.md#sym-910403)

<a id="sym-911444"></a>

## UText3DCharacterBase::GetTransform

Plugins/VirtualProduction/Text3D/Source/Text3D/Public/Characters/Text3DCharacterBase.h, строка 25 · prototype

```
FTransform & UText3DCharacterBase::GetTransform(bool bInReset)
```

[Разбор связанной реализации](symbols-0911.md#sym-910404)

<a id="sym-911445"></a>

## UText3DCharacterBase::SetCharacter

Plugins/VirtualProduction/Text3D/Source/Text3D/Public/Characters/Text3DCharacterBase.h, строка 28 · function

```
void UText3DCharacterBase::SetCharacter(const FString & InCharacter)
```

Выполняет присваивание Character из InCharacter. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 28–31

```
30 Записывает в Character значение InCharacter
```

<a id="sym-911446"></a>

## UText3DCharacterBase::GetCharacter

Plugins/VirtualProduction/Text3D/Source/Text3D/Public/Characters/Text3DCharacterBase.h, строка 33 · function

```
const FString & UText3DCharacterBase::GetCharacter() const
```

Границы Ctags · строки 33–36

```
35 Возвращает Character
```

<a id="sym-911447"></a>

## UText3DCharacterBase::GetFontFaceGlyphHandle

Plugins/VirtualProduction/Text3D/Source/Text3D/Public/Characters/Text3DCharacterBase.h, строка 39 · prototype

```
const UE::Text3D::Geometry::FCachedFontFaceGlyphHandle & UText3DCharacterBase::GetFontFaceGlyphHandle() const
```

[Разбор связанной реализации](symbols-0911.md#sym-910405)

<a id="sym-911448"></a>

## UText3DCharacterBase::SetFontFaceGlyphHandle

Plugins/VirtualProduction/Text3D/Source/Text3D/Public/Characters/Text3DCharacterBase.h, строка 40 · prototype

```
void UText3DCharacterBase::SetFontFaceGlyphHandle(const UE::Text3D::Geometry::FCachedFontFaceGlyphHandle & InHandle)
```

[Разбор связанной реализации](symbols-0911.md#sym-910406)

<a id="sym-911449"></a>

## UText3DCharacterBase::SetStyleTag

Plugins/VirtualProduction/Text3D/Source/Text3D/Public/Characters/Text3DCharacterBase.h, строка 42 · prototype

```
void UText3DCharacterBase::SetStyleTag(FName InStyle)
```

[Разбор связанной реализации](symbols-0911.md#sym-910407)

<a id="sym-911450"></a>

## UText3DCharacterBase::GetStyleTag

Plugins/VirtualProduction/Text3D/Source/Text3D/Public/Characters/Text3DCharacterBase.h, строка 43 · function

```
FName UText3DCharacterBase::GetStyleTag() const
```

AST · строки 43–46

```
45 Возвращает StyleTag
```

<a id="sym-911451"></a>

## UText3DCharacterBase::GetGlyphIndex

Plugins/VirtualProduction/Text3D/Source/Text3D/Public/Characters/Text3DCharacterBase.h, строка 48 · prototype

```
uint32 UText3DCharacterBase::GetGlyphIndex() const
```

[Разбор связанной реализации](symbols-0911.md#sym-910408)

<a id="sym-911452"></a>

## UText3DCharacterBase::GetGlyphMesh

Plugins/VirtualProduction/Text3D/Source/Text3D/Public/Characters/Text3DCharacterBase.h, строка 49 · prototype

```
const FText3DCachedMesh * UText3DCharacterBase::GetGlyphMesh() const
```

[Разбор связанной реализации](symbols-0911.md#sym-910409)

<a id="sym-911453"></a>

## UText3DCharacterBase::GetGlyphMeshBoundsAndOffset

Plugins/VirtualProduction/Text3D/Source/Text3D/Public/Characters/Text3DCharacterBase.h, строка 50 · prototype

```
void UText3DCharacterBase::GetGlyphMeshBoundsAndOffset(FBox & OutBounds,FVector & OutOffset) const
```

[Разбор связанной реализации](symbols-0911.md#sym-910410)

<a id="sym-911454"></a>

## UText3DCharacterBase::SetRelativeLocation

Plugins/VirtualProduction/Text3D/Source/Text3D/Public/Characters/Text3DCharacterBase.h, строка 53 · prototype

```
void UText3DCharacterBase::SetRelativeLocation(const FVector & InLocation)
```

[Разбор связанной реализации](symbols-0911.md#sym-910411)

<a id="sym-911455"></a>

## UText3DCharacterBase::GetRelativeLocation

Plugins/VirtualProduction/Text3D/Source/Text3D/Public/Characters/Text3DCharacterBase.h, строка 54 · function

```
const FVector & UText3DCharacterBase::GetRelativeLocation() const
```

Границы Ctags · строки 54–57

```
56 Возвращает RelativeLocation
```

<a id="sym-911456"></a>

## UText3DCharacterBase::SetRelativeRotation

Plugins/VirtualProduction/Text3D/Source/Text3D/Public/Characters/Text3DCharacterBase.h, строка 60 · prototype

```
void UText3DCharacterBase::SetRelativeRotation(const FRotator & InRotation)
```

[Разбор связанной реализации](symbols-0911.md#sym-910412)

<a id="sym-911457"></a>

## UText3DCharacterBase::GetRelativeRotation

Plugins/VirtualProduction/Text3D/Source/Text3D/Public/Characters/Text3DCharacterBase.h, строка 61 · function

```
const FRotator & UText3DCharacterBase::GetRelativeRotation() const
```

Границы Ctags · строки 61–64

```
63 Возвращает RelativeRotation
```

<a id="sym-911458"></a>

## UText3DCharacterBase::SetRelativeScale

Plugins/VirtualProduction/Text3D/Source/Text3D/Public/Characters/Text3DCharacterBase.h, строка 67 · prototype

```
void UText3DCharacterBase::SetRelativeScale(const FVector & InScale)
```

[Разбор связанной реализации](symbols-0911.md#sym-910413)

<a id="sym-911459"></a>

## UText3DCharacterBase::GetRelativeScale

Plugins/VirtualProduction/Text3D/Source/Text3D/Public/Characters/Text3DCharacterBase.h, строка 68 · function

```
const FVector & UText3DCharacterBase::GetRelativeScale() const
```

Границы Ctags · строки 68–71

```
70 Возвращает RelativeScale
```

<a id="sym-911460"></a>

## UText3DCharacterBase::SetVisibility

Plugins/VirtualProduction/Text3D/Source/Text3D/Public/Characters/Text3DCharacterBase.h, строка 74 · prototype

```
void UText3DCharacterBase::SetVisibility(bool bInVisibility)
```

[Разбор связанной реализации](symbols-0911.md#sym-910414)

<a id="sym-911461"></a>

## UText3DCharacterBase::GetVisibility

Plugins/VirtualProduction/Text3D/Source/Text3D/Public/Characters/Text3DCharacterBase.h, строка 75 · function

```
bool UText3DCharacterBase::GetVisibility() const
```

AST · строки 75–78

```
77 Возвращает bVisible
```

<a id="sym-911462"></a>

## UText3DCharacterBase::GetCharacterKerning

Plugins/VirtualProduction/Text3D/Source/Text3D/Public/Characters/Text3DCharacterBase.h, строка 81 · function

```
float UText3DCharacterBase::GetCharacterKerning() const
```

AST · строки 81–84

```
83 Возвращает 0.f
```

<a id="sym-911463"></a>

## UText3DCharacterBase::ResetCharacterState

Plugins/VirtualProduction/Text3D/Source/Text3D/Public/Characters/Text3DCharacterBase.h, строка 87 · prototype

```
void UText3DCharacterBase::ResetCharacterState()
```

[Разбор связанной реализации](symbols-0911.md#sym-910415)

Комментарий исходника

```
Reset properties to their initial state when character is recycled
```

<a id="sym-911464"></a>

## UText3DCharacterBase::PostEditUndo

Plugins/VirtualProduction/Text3D/Source/Text3D/Public/Characters/Text3DCharacterBase.h, строка 92 · prototype

```
void UText3DCharacterBase::PostEditUndo()
```

[Разбор связанной реализации](symbols-0911.md#sym-910416)

<a id="sym-911465"></a>

## UText3DCharacterBase::PostEditChangeProperty

Plugins/VirtualProduction/Text3D/Source/Text3D/Public/Characters/Text3DCharacterBase.h, строка 93 · prototype

```
void UText3DCharacterBase::PostEditChangeProperty(FPropertyChangedEvent & InEvent)
```

[Разбор связанной реализации](symbols-0911.md#sym-910417)

<a id="sym-911466"></a>

## UText3DCharacterBase::OnCharacterDataChanged

Plugins/VirtualProduction/Text3D/Source/Text3D/Public/Characters/Text3DCharacterBase.h, строка 97 · prototype

```
void UText3DCharacterBase::OnCharacterDataChanged(EText3DRendererFlags InFlags) const
```

[Разбор связанной реализации](symbols-0911.md#sym-910418)

<a id="sym-911467"></a>

## UText3DCharacterTransform::UText3DCharacterTransform

Plugins/VirtualProduction/Text3D/Source/Text3D/Public/Characters/Text3DCharacterTransform.h, строка 23 · prototype

```
UText3DCharacterTransform::UText3DCharacterTransform()
```

[Разбор связанной реализации](symbols-0911.md#sym-910419)

<a id="sym-911468"></a>

## UText3DCharacterTransform::GetLocationEnabled

Plugins/VirtualProduction/Text3D/Source/Text3D/Public/Characters/Text3DCharacterTransform.h, строка 25 · function

```
bool UText3DCharacterTransform::GetLocationEnabled() const
```

AST · строки 25–28

```
27 Возвращает bLocationEnabled
```

<a id="sym-911469"></a>

## UText3DCharacterTransform::GetLocationProgress

Plugins/VirtualProduction/Text3D/Source/Text3D/Public/Characters/Text3DCharacterTransform.h, строка 30 · function

```
float UText3DCharacterTransform::GetLocationProgress() const
```

AST · строки 30–33

```
32 Возвращает LocationProgress
```

<a id="sym-911470"></a>

## UText3DCharacterTransform::GetLocationOrder

Plugins/VirtualProduction/Text3D/Source/Text3D/Public/Characters/Text3DCharacterTransform.h, строка 35 · function

```
EText3DCharacterEffectOrder UText3DCharacterTransform::GetLocationOrder() const
```

AST · строки 35–38

```
37 Возвращает LocationOrder
```

<a id="sym-911471"></a>

## UText3DCharacterTransform::GetLocationRange

Plugins/VirtualProduction/Text3D/Source/Text3D/Public/Characters/Text3DCharacterTransform.h, строка 40 · function

```
float UText3DCharacterTransform::GetLocationRange() const
```

AST · строки 40–43

```
42 Возвращает LocationRange
```

<a id="sym-911472"></a>

## UText3DCharacterTransform::GetLocationDistance

Plugins/VirtualProduction/Text3D/Source/Text3D/Public/Characters/Text3DCharacterTransform.h, строка 45 · function

```
FVector UText3DCharacterTransform::GetLocationDistance() const
```

AST · строки 45–48

```
47 Возвращает LocationDistance
```

<a id="sym-911473"></a>

## UText3DCharacterTransform::GetRotationEnabled

Plugins/VirtualProduction/Text3D/Source/Text3D/Public/Characters/Text3DCharacterTransform.h, строка 50 · function

```
bool UText3DCharacterTransform::GetRotationEnabled() const
```

AST · строки 50–53

```
52 Возвращает bRotateEnabled
```

<a id="sym-911474"></a>

## UText3DCharacterTransform::GetRotationProgress

Plugins/VirtualProduction/Text3D/Source/Text3D/Public/Characters/Text3DCharacterTransform.h, строка 55 · function

```
float UText3DCharacterTransform::GetRotationProgress() const
```

AST · строки 55–58

```
57 Возвращает RotateProgress
```

<a id="sym-911475"></a>

## UText3DCharacterTransform::GetRotationOrder

Plugins/VirtualProduction/Text3D/Source/Text3D/Public/Characters/Text3DCharacterTransform.h, строка 60 · function

```
EText3DCharacterEffectOrder UText3DCharacterTransform::GetRotationOrder() const
```

AST · строки 60–63

```
62 Возвращает RotateOrder
```

<a id="sym-911476"></a>

## UText3DCharacterTransform::GetRotationRange

Plugins/VirtualProduction/Text3D/Source/Text3D/Public/Characters/Text3DCharacterTransform.h, строка 65 · function

```
float UText3DCharacterTransform::GetRotationRange() const
```

AST · строки 65–68

```
67 Возвращает RotateRange
```

<a id="sym-911477"></a>

## UText3DCharacterTransform::GetRotationBegin

Plugins/VirtualProduction/Text3D/Source/Text3D/Public/Characters/Text3DCharacterTransform.h, строка 70 · function

```
FRotator UText3DCharacterTransform::GetRotationBegin() const
```

AST · строки 70–73

```
72 Возвращает RotateBegin
```

<a id="sym-911478"></a>

## UText3DCharacterTransform::GetRotationEnd

Plugins/VirtualProduction/Text3D/Source/Text3D/Public/Characters/Text3DCharacterTransform.h, строка 75 · function

```
FRotator UText3DCharacterTransform::GetRotationEnd() const
```

AST · строки 75–78

```
77 Возвращает RotateEnd
```

<a id="sym-911479"></a>

## UText3DCharacterTransform::GetScaleEnabled

Plugins/VirtualProduction/Text3D/Source/Text3D/Public/Characters/Text3DCharacterTransform.h, строка 80 · function

```
bool UText3DCharacterTransform::GetScaleEnabled() const
```

AST · строки 80–83

```
82 Возвращает bScaleEnabled
```

<a id="sym-911480"></a>

## UText3DCharacterTransform::GetScaleProgress

Plugins/VirtualProduction/Text3D/Source/Text3D/Public/Characters/Text3DCharacterTransform.h, строка 85 · function

```
float UText3DCharacterTransform::GetScaleProgress() const
```

AST · строки 85–88

```
87 Возвращает ScaleProgress
```

<a id="sym-911481"></a>

## UText3DCharacterTransform::GetScaleOrder

Plugins/VirtualProduction/Text3D/Source/Text3D/Public/Characters/Text3DCharacterTransform.h, строка 90 · function

```
EText3DCharacterEffectOrder UText3DCharacterTransform::GetScaleOrder() const
```

AST · строки 90–93

```
92 Возвращает ScaleOrder
```

<a id="sym-911482"></a>

## UText3DCharacterTransform::GetScaleRange

Plugins/VirtualProduction/Text3D/Source/Text3D/Public/Characters/Text3DCharacterTransform.h, строка 95 · function

```
float UText3DCharacterTransform::GetScaleRange() const
```

AST · строки 95–98

```
97 Возвращает ScaleRange
```

<a id="sym-911483"></a>

## UText3DCharacterTransform::GetScaleBegin

Plugins/VirtualProduction/Text3D/Source/Text3D/Public/Characters/Text3DCharacterTransform.h, строка 100 · function

```
FVector UText3DCharacterTransform::GetScaleBegin() const
```

AST · строки 100–103

```
102 Возвращает ScaleBegin
```

<a id="sym-911484"></a>

## UText3DCharacterTransform::GetScaleEnd

Plugins/VirtualProduction/Text3D/Source/Text3D/Public/Characters/Text3DCharacterTransform.h, строка 105 · function

```
FVector UText3DCharacterTransform::GetScaleEnd() const
```

AST · строки 105–108

```
107 Возвращает ScaleEnd
```

<a id="sym-911485"></a>

## UText3DCharacterTransform::SetLocationEnabled

Plugins/VirtualProduction/Text3D/Source/Text3D/Public/Characters/Text3DCharacterTransform.h, строка 113 · prototype

```
void UText3DCharacterTransform::SetLocationEnabled(bool bEnabled)
```

[Разбор связанной реализации](symbols-0911.md#sym-910420)

<a id="sym-911486"></a>

## UText3DCharacterTransform::SetLocationProgress

Plugins/VirtualProduction/Text3D/Source/Text3D/Public/Characters/Text3DCharacterTransform.h, строка 116 · prototype

```
void UText3DCharacterTransform::SetLocationProgress(float Progress)
```

[Разбор связанной реализации](symbols-0911.md#sym-910421)

<a id="sym-911487"></a>

## UText3DCharacterTransform::SetLocationOrder

Plugins/VirtualProduction/Text3D/Source/Text3D/Public/Characters/Text3DCharacterTransform.h, строка 119 · prototype

```
void UText3DCharacterTransform::SetLocationOrder(EText3DCharacterEffectOrder Order)
```

[Разбор связанной реализации](symbols-0911.md#sym-910422)

<a id="sym-911488"></a>

## UText3DCharacterTransform::SetLocationRange

Plugins/VirtualProduction/Text3D/Source/Text3D/Public/Characters/Text3DCharacterTransform.h, строка 122 · prototype

```
void UText3DCharacterTransform::SetLocationRange(float Range)
```

[Разбор связанной реализации](symbols-0911.md#sym-910423)

<a id="sym-911489"></a>

## UText3DCharacterTransform::SetLocationDistance

Plugins/VirtualProduction/Text3D/Source/Text3D/Public/Characters/Text3DCharacterTransform.h, строка 125 · prototype

```
void UText3DCharacterTransform::SetLocationDistance(FVector Distance)
```

[Разбор связанной реализации](symbols-0911.md#sym-910424)

<a id="sym-911490"></a>

## UText3DCharacterTransform::SetRotateEnabled

Plugins/VirtualProduction/Text3D/Source/Text3D/Public/Characters/Text3DCharacterTransform.h, строка 130 · prototype

```
void UText3DCharacterTransform::SetRotateEnabled(bool bEnabled)
```

[Разбор связанной реализации](symbols-0911.md#sym-910431)

<a id="sym-911491"></a>

## UText3DCharacterTransform::SetRotateProgress

Plugins/VirtualProduction/Text3D/Source/Text3D/Public/Characters/Text3DCharacterTransform.h, строка 133 · prototype

```
void UText3DCharacterTransform::SetRotateProgress(float Progress)
```

[Разбор связанной реализации](symbols-0911.md#sym-910432)

<a id="sym-911492"></a>

## UText3DCharacterTransform::SetRotateOrder

Plugins/VirtualProduction/Text3D/Source/Text3D/Public/Characters/Text3DCharacterTransform.h, строка 136 · prototype

```
void UText3DCharacterTransform::SetRotateOrder(EText3DCharacterEffectOrder Order)
```

[Разбор связанной реализации](symbols-0911.md#sym-910433)

<a id="sym-911493"></a>

## UText3DCharacterTransform::SetRotateRange

Plugins/VirtualProduction/Text3D/Source/Text3D/Public/Characters/Text3DCharacterTransform.h, строка 139 · prototype

```
void UText3DCharacterTransform::SetRotateRange(float Range)
```

[Разбор связанной реализации](symbols-0911.md#sym-910434)

<a id="sym-911494"></a>

## UText3DCharacterTransform::SetRotateBegin

Plugins/VirtualProduction/Text3D/Source/Text3D/Public/Characters/Text3DCharacterTransform.h, строка 142 · prototype

```
void UText3DCharacterTransform::SetRotateBegin(FRotator Value)
```

[Разбор связанной реализации](symbols-0911.md#sym-910435)

<a id="sym-911495"></a>

## UText3DCharacterTransform::SetRotateEnd

Plugins/VirtualProduction/Text3D/Source/Text3D/Public/Characters/Text3DCharacterTransform.h, строка 145 · prototype

```
void UText3DCharacterTransform::SetRotateEnd(FRotator Value)
```

[Разбор связанной реализации](symbols-0911.md#sym-910436)

<a id="sym-911496"></a>

## UText3DCharacterTransform::SetScaleEnabled

Plugins/VirtualProduction/Text3D/Source/Text3D/Public/Characters/Text3DCharacterTransform.h, строка 150 · prototype

```
void UText3DCharacterTransform::SetScaleEnabled(bool bEnabled)
```

[Разбор связанной реализации](symbols-0911.md#sym-910425)

<a id="sym-911497"></a>

## UText3DCharacterTransform::SetScaleProgress

Plugins/VirtualProduction/Text3D/Source/Text3D/Public/Characters/Text3DCharacterTransform.h, строка 153 · prototype

```
void UText3DCharacterTransform::SetScaleProgress(float Progress)
```

[Разбор связанной реализации](symbols-0911.md#sym-910426)

<a id="sym-911498"></a>

## UText3DCharacterTransform::SetScaleOrder

Plugins/VirtualProduction/Text3D/Source/Text3D/Public/Characters/Text3DCharacterTransform.h, строка 156 · prototype

```
void UText3DCharacterTransform::SetScaleOrder(EText3DCharacterEffectOrder Order)
```

[Разбор связанной реализации](symbols-0911.md#sym-910427)

<a id="sym-911499"></a>

## UText3DCharacterTransform::SetScaleRange

Plugins/VirtualProduction/Text3D/Source/Text3D/Public/Characters/Text3DCharacterTransform.h, строка 159 · prototype

```
void UText3DCharacterTransform::SetScaleRange(float Range)
```

[Разбор связанной реализации](symbols-0911.md#sym-910428)

<a id="sym-911500"></a>

## UText3DCharacterTransform::SetScaleBegin

Plugins/VirtualProduction/Text3D/Source/Text3D/Public/Characters/Text3DCharacterTransform.h, строка 162 · prototype

```
void UText3DCharacterTransform::SetScaleBegin(FVector Value)
```

[Разбор связанной реализации](symbols-0911.md#sym-910429)

<a id="sym-911501"></a>

## UText3DCharacterTransform::SetScaleEnd

Plugins/VirtualProduction/Text3D/Source/Text3D/Public/Characters/Text3DCharacterTransform.h, строка 165 · prototype

```
void UText3DCharacterTransform::SetScaleEnd(FVector Value)
```

[Разбор связанной реализации](symbols-0911.md#sym-910430)

<a id="sym-911502"></a>

## UText3DCharacterTransform::GetText3DComponent

Plugins/VirtualProduction/Text3D/Source/Text3D/Public/Characters/Text3DCharacterTransform.h, строка 168 · prototype

```
UText3DComponent * UText3DCharacterTransform::GetText3DComponent() const
```

[Разбор связанной реализации](symbols-0911.md#sym-910437)

<a id="sym-911503"></a>

## UText3DCharacterTransform::GetText3DLayoutTransformEffect

Plugins/VirtualProduction/Text3D/Source/Text3D/Public/Characters/Text3DCharacterTransform.h, строка 169 · prototype

```
UText3DLayoutTransformEffect * UText3DCharacterTransform::GetText3DLayoutTransformEffect() const
```

[Разбор связанной реализации](symbols-0911.md#sym-910438)

<a id="sym-911504"></a>

## UText3DCharacterTransform::OnComponentCreated

Plugins/VirtualProduction/Text3D/Source/Text3D/Public/Characters/Text3DCharacterTransform.h, строка 172 · prototype

```
void UText3DCharacterTransform::OnComponentCreated()
```

[Разбор связанной реализации](symbols-0911.md#sym-910439)

Комментарий исходника

```
~ Begin UActorComponent
```

<a id="sym-911505"></a>

## UText3DCharacterTransform::PostLoad

Plugins/VirtualProduction/Text3D/Source/Text3D/Public/Characters/Text3DCharacterTransform.h, строка 176 · prototype

```
void UText3DCharacterTransform::PostLoad()
```

[Разбор связанной реализации](symbols-0911.md#sym-910440)

Комментарий исходника

```
~ Begin UObject
```

<a id="sym-911506"></a>

## UText3DCharacterTransform::PrintDeprecationLog

Plugins/VirtualProduction/Text3D/Source/Text3D/Public/Characters/Text3DCharacterTransform.h, строка 179 · prototype

```
void UText3DCharacterTransform::PrintDeprecationLog() const
```

[Разбор связанной реализации](symbols-0911.md#sym-910441)

<a id="sym-911507"></a>

## UText3DDefaultCharacter::GetKerningPropertyName

Plugins/VirtualProduction/Text3D/Source/Text3D/Public/Characters/Text3DDefaultCharacter.h, строка 16 · prototype

```
FName UText3DDefaultCharacter::GetKerningPropertyName()
```

[Разбор связанной реализации](symbols-0911.md#sym-910442)

<a id="sym-911508"></a>

## UText3DDefaultCharacter::SetKerning

Plugins/VirtualProduction/Text3D/Source/Text3D/Public/Characters/Text3DDefaultCharacter.h, строка 18 · prototype

```
void UText3DDefaultCharacter::SetKerning(float InKerning)
```

[Разбор связанной реализации](symbols-0911.md#sym-910443)

<a id="sym-911509"></a>

## UText3DDefaultCharacter::GetKerning

Plugins/VirtualProduction/Text3D/Source/Text3D/Public/Characters/Text3DDefaultCharacter.h, строка 19 · function

```
float UText3DDefaultCharacter::GetKerning() const
```

AST · строки 19–22

```
21 Возвращает Kerning
```

<a id="sym-911510"></a>

## UText3DDefaultCharacter::PostEditChangeProperty

Plugins/VirtualProduction/Text3D/Source/Text3D/Public/Characters/Text3DDefaultCharacter.h, строка 27 · prototype

```
void UText3DDefaultCharacter::PostEditChangeProperty(FPropertyChangedEvent & InEvent)
```

[Разбор связанной реализации](symbols-0911.md#sym-910444)

<a id="sym-911511"></a>

## UText3DDefaultCharacter::GetCharacterKerning

Plugins/VirtualProduction/Text3D/Source/Text3D/Public/Characters/Text3DDefaultCharacter.h, строка 32 · prototype

```
float UText3DDefaultCharacter::GetCharacterKerning() const
```

[Разбор связанной реализации](symbols-0911.md#sym-910445)

Комментарий исходника

```
~ Begin UText3DCharacterBase
```

<a id="sym-911512"></a>

## UText3DDefaultCharacter::ResetCharacterState

Plugins/VirtualProduction/Text3D/Source/Text3D/Public/Characters/Text3DDefaultCharacter.h, строка 33 · prototype

```
void UText3DDefaultCharacter::ResetCharacterState()
```

[Разбор связанной реализации](symbols-0911.md#sym-910446)

<a id="sym-911513"></a>

## UText3DCharacterExtensionBase::GetCharacterCount

Plugins/VirtualProduction/Text3D/Source/Text3D/Public/Extensions/Text3DCharacterExtensionBase.h, строка 19 · function

```
uint16 UText3DCharacterExtensionBase::GetCharacterCount() const
```

AST · строки 19–22

```
21 Возвращает 0
```

<a id="sym-911514"></a>

## UText3DCharacterExtensionBase::GetCharacter

Plugins/VirtualProduction/Text3D/Source/Text3D/Public/Extensions/Text3DCharacterExtensionBase.h, строка 25 · function

```
UText3DCharacterBase * UText3DCharacterExtensionBase::GetCharacter(uint16 InCharacter) const
```

Возвращает пустой указатель при каждом вызове этой реализации.

AST · строки 25–28

```
27 Возвращает nullptr
```

<a id="sym-911515"></a>

## UText3DCharacterExtensionBase::GetCharacters

Plugins/VirtualProduction/Text3D/Source/Text3D/Public/Extensions/Text3DCharacterExtensionBase.h, строка 31 · function

```
TConstArrayView<UText3DCharacterBase * > UText3DCharacterExtensionBase::GetCharacters() const
```

AST · строки 31–34

```
33 Возвращает {}
```

<a id="sym-911516"></a>

## UText3DCharacterExtensionBase::AllocateCharacters

Plugins/VirtualProduction/Text3D/Source/Text3D/Public/Extensions/Text3DCharacterExtensionBase.h, строка 37 · function

```
void UText3DCharacterExtensionBase::AllocateCharacters(uint16 InCount)
```

AST · строки 37–37

```
37 Пустое тело функции.
```

<a id="sym-911517"></a>

## UText3DDefaultCharacterExtension::GetCharacterCount

Plugins/VirtualProduction/Text3D/Source/Text3D/Public/Extensions/Text3DDefaultCharacterExtension.h, строка 17 · prototype

```
uint16 UText3DDefaultCharacterExtension::GetCharacterCount() const
```

[Разбор связанной реализации](symbols-0911.md#sym-910447)

Комментарий исходника

```
~ Begin UText3DGeometryExtensionBase
```

<a id="sym-911518"></a>

## UText3DDefaultCharacterExtension::GetCharacter

Plugins/VirtualProduction/Text3D/Source/Text3D/Public/Extensions/Text3DDefaultCharacterExtension.h, строка 18 · prototype

```
UText3DCharacterBase * UText3DDefaultCharacterExtension::GetCharacter(uint16 InCharacter) const
```

[Разбор связанной реализации](symbols-0911.md#sym-910448)

<a id="sym-911519"></a>

## UText3DDefaultCharacterExtension::GetCharacters

Plugins/VirtualProduction/Text3D/Source/Text3D/Public/Extensions/Text3DDefaultCharacterExtension.h, строка 19 · prototype

```
TConstArrayView<UText3DCharacterBase * > UText3DDefaultCharacterExtension::GetCharacters() const
```

[Разбор связанной реализации](symbols-0911.md#sym-910449)

<a id="sym-911520"></a>

## UText3DDefaultCharacterExtension::AllocateCharacters

Plugins/VirtualProduction/Text3D/Source/Text3D/Public/Extensions/Text3DDefaultCharacterExtension.h, строка 20 · prototype

```
void UText3DDefaultCharacterExtension::AllocateCharacters(uint16 InCount)
```

[Разбор связанной реализации](symbols-0911.md#sym-910450)

<a id="sym-911521"></a>

## UText3DDefaultCharacterExtension::PostLoad

Plugins/VirtualProduction/Text3D/Source/Text3D/Public/Extensions/Text3DDefaultCharacterExtension.h, строка 24 · prototype

```
void UText3DDefaultCharacterExtension::PostLoad()
```

[Разбор связанной реализации](symbols-0911.md#sym-910451)

Комментарий исходника

```
~ Begin UObject
```

<a id="sym-911522"></a>

## UText3DDefaultCharacterExtension::AllocateTextCharacters

Plugins/VirtualProduction/Text3D/Source/Text3D/Public/Extensions/Text3DDefaultCharacterExtension.h, строка 28 · prototype

```
void UText3DDefaultCharacterExtension::AllocateTextCharacters(uint16 InCharacterCount)
```

[Разбор связанной реализации](symbols-0911.md#sym-910452)

Комментарий исходника

```
Allocate character data by using pool or creating new object
```

<a id="sym-911523"></a>

## UText3DDefaultGeometryExtension::GetExtrude

Plugins/VirtualProduction/Text3D/Source/Text3D/Public/Extensions/Text3DDefaultGeometryExtension.h, строка 16 · function

```
float UText3DDefaultGeometryExtension::GetExtrude() const
```

AST · строки 16–19

```
18 Возвращает Extrude
```

<a id="sym-911524"></a>

## UText3DDefaultGeometryExtension::SetExtrude

Plugins/VirtualProduction/Text3D/Source/Text3D/Public/Extensions/Text3DDefaultGeometryExtension.h, строка 23 · prototype

```
void UText3DDefaultGeometryExtension::SetExtrude(const float Value)
```

[Разбор связанной реализации](symbols-0911.md#sym-910460)

Комментарий исходника

```
Set the text extrusion size and signal the primitives to be rebuilt
```

<a id="sym-911525"></a>

## UText3DDefaultGeometryExtension::GetBevel

Plugins/VirtualProduction/Text3D/Source/Text3D/Public/Extensions/Text3DDefaultGeometryExtension.h, строка 27 · function

```
float UText3DDefaultGeometryExtension::GetBevel() const
```

AST · строки 27–30

```
29 Возвращает Bevel
```

<a id="sym-911526"></a>

## UText3DDefaultGeometryExtension::SetBevel

Plugins/VirtualProduction/Text3D/Source/Text3D/Public/Extensions/Text3DDefaultGeometryExtension.h, строка 34 · prototype

```
void UText3DDefaultGeometryExtension::SetBevel(const float Value)
```

[Разбор связанной реализации](symbols-0911.md#sym-910461)

Комментарий исходника

```
Set the 3d bevel value
```

<a id="sym-911527"></a>

## UText3DDefaultGeometryExtension::GetBevelType

Plugins/VirtualProduction/Text3D/Source/Text3D/Public/Extensions/Text3DDefaultGeometryExtension.h, строка 38 · function

```
EText3DBevelType UText3DDefaultGeometryExtension::GetBevelType() const
```

AST · строки 38–41

```
40 Возвращает BevelType
```

<a id="sym-911528"></a>

## UText3DDefaultGeometryExtension::SetBevelType

Plugins/VirtualProduction/Text3D/Source/Text3D/Public/Extensions/Text3DDefaultGeometryExtension.h, строка 45 · prototype

```
void UText3DDefaultGeometryExtension::SetBevelType(const EText3DBevelType Value)
```

[Разбор связанной реализации](symbols-0911.md#sym-910462)

Комментарий исходника

```
Set the 3d bevel type
```

<a id="sym-911529"></a>

## UText3DDefaultGeometryExtension::GetBevelSegments

Plugins/VirtualProduction/Text3D/Source/Text3D/Public/Extensions/Text3DDefaultGeometryExtension.h, строка 49 · function

```
int32 UText3DDefaultGeometryExtension::GetBevelSegments() const
```

AST · строки 49–52

```
51 Возвращает BevelSegments
```

<a id="sym-911530"></a>

## UText3DDefaultGeometryExtension::SetBevelSegments

Plugins/VirtualProduction/Text3D/Source/Text3D/Public/Extensions/Text3DDefaultGeometryExtension.h, строка 56 · prototype

```
void UText3DDefaultGeometryExtension::SetBevelSegments(const int32 Value)
```

[Разбор связанной реализации](symbols-0911.md#sym-910463)

Комментарий исходника

```
Set the amount of segments that will be used to tessellate the Bevel
```

<a id="sym-911531"></a>

## UText3DDefaultGeometryExtension::GetUseOutline

Plugins/VirtualProduction/Text3D/Source/Text3D/Public/Extensions/Text3DDefaultGeometryExtension.h, строка 60 · function

```
bool UText3DDefaultGeometryExtension::GetUseOutline() const
```

AST · строки 60–63

```
62 Возвращает bUseOutline
```

<a id="sym-911532"></a>

## UText3DDefaultGeometryExtension::SetUseOutline

Plugins/VirtualProduction/Text3D/Source/Text3D/Public/Extensions/Text3DDefaultGeometryExtension.h, строка 67 · prototype

```
void UText3DDefaultGeometryExtension::SetUseOutline(const bool bValue)
```

[Разбор связанной реализации](symbols-0911.md#sym-910454)

Комментарий исходника

```
Set whether an outline is applied.
```

<a id="sym-911533"></a>

## UText3DDefaultGeometryExtension::GetOutline

Plugins/VirtualProduction/Text3D/Source/Text3D/Public/Extensions/Text3DDefaultGeometryExtension.h, строка 71 · function

```
float UText3DDefaultGeometryExtension::GetOutline() const
```

AST · строки 71–74

```
73 Возвращает Outline
```

<a id="sym-911534"></a>

## UText3DDefaultGeometryExtension::SetOutline

Plugins/VirtualProduction/Text3D/Source/Text3D/Public/Extensions/Text3DDefaultGeometryExtension.h, строка 78 · prototype

```
void UText3DDefaultGeometryExtension::SetOutline(const float Value)
```

[Разбор связанной реализации](symbols-0911.md#sym-910455)

Комментарий исходника

```
Set the outline width.
```

<a id="sym-911535"></a>

## UText3DDefaultGeometryExtension::SetOutlineType

Plugins/VirtualProduction/Text3D/Source/Text3D/Public/Extensions/Text3DDefaultGeometryExtension.h, строка 81 · prototype

```
void UText3DDefaultGeometryExtension::SetOutlineType(EText3DOutlineType InType)
```

[Разбор связанной реализации](symbols-0911.md#sym-910456)

<a id="sym-911536"></a>

## UText3DDefaultGeometryExtension::GetOutlineType

Plugins/VirtualProduction/Text3D/Source/Text3D/Public/Extensions/Text3DDefaultGeometryExtension.h, строка 84 · function

```
EText3DOutlineType UText3DDefaultGeometryExtension::GetOutlineType() const
```

AST · строки 84–87

```
86 Возвращает OutlineType
```

<a id="sym-911537"></a>

## UText3DDefaultGeometryExtension::SetPivotHAlignment

Plugins/VirtualProduction/Text3D/Source/Text3D/Public/Extensions/Text3DDefaultGeometryExtension.h, строка 90 · prototype

```
void UText3DDefaultGeometryExtension::SetPivotHAlignment(EText3DHorizontalTextAlignment InPivot)
```

[Разбор связанной реализации](symbols-0911.md#sym-910457)

<a id="sym-911538"></a>

## UText3DDefaultGeometryExtension::GetPivotHAlignment

Plugins/VirtualProduction/Text3D/Source/Text3D/Public/Extensions/Text3DDefaultGeometryExtension.h, строка 92 · function

```
EText3DHorizontalTextAlignment UText3DDefaultGeometryExtension::GetPivotHAlignment() const
```

AST · строки 92–95

```
94 Возвращает PivotHAlignment
```

<a id="sym-911539"></a>

## UText3DDefaultGeometryExtension::SetPivotVAlignment

Plugins/VirtualProduction/Text3D/Source/Text3D/Public/Extensions/Text3DDefaultGeometryExtension.h, строка 98 · prototype

```
void UText3DDefaultGeometryExtension::SetPivotVAlignment(EText3DVerticalTextAlignment InPivot)
```

[Разбор связанной реализации](symbols-0911.md#sym-910458)

<a id="sym-911540"></a>

## UText3DDefaultGeometryExtension::GetPivotVAlignment

Plugins/VirtualProduction/Text3D/Source/Text3D/Public/Extensions/Text3DDefaultGeometryExtension.h, строка 100 · function

```
EText3DVerticalTextAlignment UText3DDefaultGeometryExtension::GetPivotVAlignment() const
```

AST · строки 100–103

```
102 Возвращает PivotVAlignment
```

<a id="sym-911541"></a>

## UText3DDefaultGeometryExtension::SetCollisionEnabled

Plugins/VirtualProduction/Text3D/Source/Text3D/Public/Extensions/Text3DDefaultGeometryExtension.h, строка 106 · prototype

```
void UText3DDefaultGeometryExtension::SetCollisionEnabled(ECollisionEnabled::Type InCollisionEnabled)
```

[Разбор связанной реализации](symbols-0911.md#sym-910459)

<a id="sym-911542"></a>

## UText3DDefaultGeometryExtension::GetCollisionEnabled

Plugins/VirtualProduction/Text3D/Source/Text3D/Public/Extensions/Text3DDefaultGeometryExtension.h, строка 109 · function

```
ECollisionEnabled::Type UText3DDefaultGeometryExtension::GetCollisionEnabled() const
```

AST · строки 109–112

```
111 Возвращает CollisionEnabled
```

<a id="sym-911543"></a>

## UText3DDefaultGeometryExtension::PostInitProperties

Plugins/VirtualProduction/Text3D/Source/Text3D/Public/Extensions/Text3DDefaultGeometryExtension.h, строка 116 · prototype

```
void UText3DDefaultGeometryExtension::PostInitProperties()
```

[Разбор связанной реализации](symbols-0911.md#sym-910464)

Комментарий исходника

```
~ Begin UObject
```

<a id="sym-911544"></a>

## UText3DDefaultGeometryExtension::PostEditUndo

Plugins/VirtualProduction/Text3D/Source/Text3D/Public/Extensions/Text3DDefaultGeometryExtension.h, строка 118 · prototype

```
void UText3DDefaultGeometryExtension::PostEditUndo()
```

[Разбор связанной реализации](symbols-0911.md#sym-910465)

<a id="sym-911545"></a>

## UText3DDefaultGeometryExtension::PostEditChangeProperty

Plugins/VirtualProduction/Text3D/Source/Text3D/Public/Extensions/Text3DDefaultGeometryExtension.h, строка 119 · prototype

```
void UText3DDefaultGeometryExtension::PostEditChangeProperty(FPropertyChangedEvent & InEvent)
```

[Разбор связанной реализации](symbols-0911.md#sym-910466)

<a id="sym-911546"></a>

## UText3DDefaultGeometryExtension::GetGlyphHAlignment

Plugins/VirtualProduction/Text3D/Source/Text3D/Public/Extensions/Text3DDefaultGeometryExtension.h, строка 124 · prototype

```
EText3DHorizontalTextAlignment UText3DDefaultGeometryExtension::GetGlyphHAlignment() const
```

[Разбор связанной реализации](symbols-0911.md#sym-910467)

Комментарий исходника

```
~ Begin UText3DGeometryExtensionBase
```

<a id="sym-911547"></a>

## UText3DDefaultGeometryExtension::GetGlyphVAlignment

Plugins/VirtualProduction/Text3D/Source/Text3D/Public/Extensions/Text3DDefaultGeometryExtension.h, строка 125 · prototype

```
EText3DVerticalTextAlignment UText3DDefaultGeometryExtension::GetGlyphVAlignment() const
```

[Разбор связанной реализации](symbols-0911.md#sym-910468)

<a id="sym-911548"></a>

## UText3DDefaultGeometryExtension::GetGlyphCollisionEnabled

Plugins/VirtualProduction/Text3D/Source/Text3D/Public/Extensions/Text3DDefaultGeometryExtension.h, строка 126 · prototype

```
ECollisionEnabled::Type UText3DDefaultGeometryExtension::GetGlyphCollisionEnabled() const
```

[Разбор связанной реализации](symbols-0911.md#sym-910469)

<a id="sym-911549"></a>

## UText3DDefaultGeometryExtension::GetGlyphMeshParameters

Plugins/VirtualProduction/Text3D/Source/Text3D/Public/Extensions/Text3DDefaultGeometryExtension.h, строка 127 · prototype

```
const FGlyphMeshParameters * UText3DDefaultGeometryExtension::GetGlyphMeshParameters() const
```

[Разбор связанной реализации](symbols-0911.md#sym-910470)

<a id="sym-911550"></a>

## UText3DDefaultGeometryExtension::PrepareBuild

Plugins/VirtualProduction/Text3D/Source/Text3D/Public/Extensions/Text3DDefaultGeometryExtension.h, строка 131 · prototype

```
void UText3DDefaultGeometryExtension::PrepareBuild(EText3DRendererFlags InUpdateFlags)
```

[Разбор связанной реализации](symbols-0911.md#sym-910471)

Комментарий исходника

```
~ Begin UText3DExtensionBase
```

<a id="sym-911551"></a>

## UText3DDefaultGeometryExtension::PreRendererUpdate

Plugins/VirtualProduction/Text3D/Source/Text3D/Public/Extensions/Text3DDefaultGeometryExtension.h, строка 132 · prototype

```
EText3DExtensionResult UText3DDefaultGeometryExtension::PreRendererUpdate(const UE::Text3D::Renderer::FUpdateParameters & InParameters)
```

[Разбор связанной реализации](symbols-0911.md#sym-910472)

<a id="sym-911552"></a>

## UText3DDefaultGeometryExtension::PostRendererUpdate

Plugins/VirtualProduction/Text3D/Source/Text3D/Public/Extensions/Text3DDefaultGeometryExtension.h, строка 133 · prototype

```
EText3DExtensionResult UText3DDefaultGeometryExtension::PostRendererUpdate(const UE::Text3D::Renderer::FUpdateParameters & InParameters)
```

[Разбор связанной реализации](symbols-0911.md#sym-910473)

<a id="sym-911553"></a>

## UText3DDefaultGeometryExtension::OnGeometryOptionsChanged

Plugins/VirtualProduction/Text3D/Source/Text3D/Public/Extensions/Text3DDefaultGeometryExtension.h, строка 136 · prototype

```
void UText3DDefaultGeometryExtension::OnGeometryOptionsChanged()
```

[Разбор связанной реализации](symbols-0911.md#sym-910474)

<a id="sym-911554"></a>

## UText3DDefaultGeometryExtension::OnCollisionEnabledChanged

Plugins/VirtualProduction/Text3D/Source/Text3D/Public/Extensions/Text3DDefaultGeometryExtension.h, строка 137 · prototype

```
void UText3DDefaultGeometryExtension::OnCollisionEnabledChanged()
```

[Разбор связанной реализации](symbols-0911.md#sym-910475)

<a id="sym-911555"></a>

## UText3DDefaultGeometryExtension::GetMaxBevel

Plugins/VirtualProduction/Text3D/Source/Text3D/Public/Extensions/Text3DDefaultGeometryExtension.h, строка 139 · prototype

```
float UText3DDefaultGeometryExtension::GetMaxBevel() const
```

[Разбор связанной реализации](symbols-0911.md#sym-910476)

<a id="sym-911556"></a>

## UText3DDefaultGeometryExtension::GetPivotOffset

Plugins/VirtualProduction/Text3D/Source/Text3D/Public/Extensions/Text3DDefaultGeometryExtension.h, строка 140 · prototype

```
FVector UText3DDefaultGeometryExtension::GetPivotOffset() const
```

[Разбор связанной реализации](symbols-0911.md#sym-910477)

<a id="sym-911557"></a>

## UText3DDefaultLayoutExtension::GetUseMaxWidthPropertyName

Plugins/VirtualProduction/Text3D/Source/Text3D/Public/Extensions/Text3DDefaultLayoutExtension.h, строка 23 · prototype

```
FName UText3DDefaultLayoutExtension::GetUseMaxWidthPropertyName()
```

[Разбор связанной реализации](symbols-0911.md#sym-910478)

<a id="sym-911558"></a>

## UText3DDefaultLayoutExtension::GetUseMaxHeightPropertyName

Plugins/VirtualProduction/Text3D/Source/Text3D/Public/Extensions/Text3DDefaultLayoutExtension.h, строка 24 · prototype

```
FName UText3DDefaultLayoutExtension::GetUseMaxHeightPropertyName()
```

[Разбор связанной реализации](symbols-0911.md#sym-910479)

<a id="sym-911559"></a>

## UText3DDefaultLayoutExtension::GetMaxHeightPropertyName

Plugins/VirtualProduction/Text3D/Source/Text3D/Public/Extensions/Text3DDefaultLayoutExtension.h, строка 25 · prototype

```
FName UText3DDefaultLayoutExtension::GetMaxHeightPropertyName()
```

[Разбор связанной реализации](symbols-0911.md#sym-910480)

<a id="sym-911560"></a>

## UText3DDefaultLayoutExtension::GetMaxWidthPropertyName

Plugins/VirtualProduction/Text3D/Source/Text3D/Public/Extensions/Text3DDefaultLayoutExtension.h, строка 26 · prototype

```
FName UText3DDefaultLayoutExtension::GetMaxWidthPropertyName()
```

[Разбор связанной реализации](symbols-0911.md#sym-910481)

<a id="sym-911561"></a>

## UText3DDefaultLayoutExtension::GetScaleProportionallyPropertyName

Plugins/VirtualProduction/Text3D/Source/Text3D/Public/Extensions/Text3DDefaultLayoutExtension.h, строка 27 · prototype

```
FName UText3DDefaultLayoutExtension::GetScaleProportionallyPropertyName()
```

[Разбор связанной реализации](symbols-0911.md#sym-910482)

<a id="sym-911562"></a>

## UText3DDefaultLayoutExtension::GetTracking

Plugins/VirtualProduction/Text3D/Source/Text3D/Public/Extensions/Text3DDefaultLayoutExtension.h, строка 31 · function

```
float UText3DDefaultLayoutExtension::GetTracking() const
```

AST · строки 31–34

```
33 Возвращает Tracking
```

<a id="sym-911563"></a>

## UText3DDefaultLayoutExtension::SetTracking

Plugins/VirtualProduction/Text3D/Source/Text3D/Public/Extensions/Text3DDefaultLayoutExtension.h, строка 38 · prototype

```
void UText3DDefaultLayoutExtension::SetTracking(const float Value)
```

[Разбор связанной реализации](symbols-0911.md#sym-910483)

Комментарий исходника

```
Set the tracking value and signal the primitives to be rebuilt
```

<a id="sym-911564"></a>

## UText3DDefaultLayoutExtension::GetLineSpacing

Plugins/VirtualProduction/Text3D/Source/Text3D/Public/Extensions/Text3DDefaultLayoutExtension.h, строка 42 · function

```
float UText3DDefaultLayoutExtension::GetLineSpacing() const
```

AST · строки 42–45

```
44 Возвращает LineSpacing
```

<a id="sym-911565"></a>

## UText3DDefaultLayoutExtension::SetLineSpacing

Plugins/VirtualProduction/Text3D/Source/Text3D/Public/Extensions/Text3DDefaultLayoutExtension.h, строка 49 · prototype

```
void UText3DDefaultLayoutExtension::SetLineSpacing(const float Value)
```

[Разбор связанной реализации](symbols-0911.md#sym-910484)

Комментарий исходника

```
Set the line spacing value and signal the primitives to be rebuilt
```

<a id="sym-911566"></a>

## UText3DDefaultLayoutExtension::GetWordSpacing

Plugins/VirtualProduction/Text3D/Source/Text3D/Public/Extensions/Text3DDefaultLayoutExtension.h, строка 53 · function

```
float UText3DDefaultLayoutExtension::GetWordSpacing() const
```

AST · строки 53–56

```
55 Возвращает WordSpacing
```

<a id="sym-911567"></a>

## UText3DDefaultLayoutExtension::SetWordSpacing

Plugins/VirtualProduction/Text3D/Source/Text3D/Public/Extensions/Text3DDefaultLayoutExtension.h, строка 60 · prototype

```
void UText3DDefaultLayoutExtension::SetWordSpacing(const float Value)
```

[Разбор связанной реализации](symbols-0911.md#sym-910485)

Комментарий исходника

```
Set the word spacing value and signal the primitives to be rebuilt
```

<a id="sym-911568"></a>

## UText3DDefaultLayoutExtension::GetHorizontalAlignment

Plugins/VirtualProduction/Text3D/Source/Text3D/Public/Extensions/Text3DDefaultLayoutExtension.h, строка 64 · function

```
EText3DHorizontalTextAlignment UText3DDefaultLayoutExtension::GetHorizontalAlignment() const
```

AST · строки 64–67

```
66 Возвращает HorizontalAlignment
```

<a id="sym-911569"></a>

## UText3DDefaultLayoutExtension::SetHorizontalAlignment

Plugins/VirtualProduction/Text3D/Source/Text3D/Public/Extensions/Text3DDefaultLayoutExtension.h, строка 71 · prototype

```
void UText3DDefaultLayoutExtension::SetHorizontalAlignment(const EText3DHorizontalTextAlignment value)
```

[Разбор связанной реализации](symbols-0911.md#sym-910486)

Комментарий исходника

```
Set the horizontal alignment value and signal the primitives to be rebuilt
```

<a id="sym-911570"></a>

## UText3DDefaultLayoutExtension::GetVerticalAlignment

Plugins/VirtualProduction/Text3D/Source/Text3D/Public/Extensions/Text3DDefaultLayoutExtension.h, строка 75 · function

```
EText3DVerticalTextAlignment UText3DDefaultLayoutExtension::GetVerticalAlignment() const
```

AST · строки 75–78

```
77 Возвращает VerticalAlignment
```

<a id="sym-911571"></a>

## UText3DDefaultLayoutExtension::SetVerticalAlignment

Plugins/VirtualProduction/Text3D/Source/Text3D/Public/Extensions/Text3DDefaultLayoutExtension.h, строка 82 · prototype

```
void UText3DDefaultLayoutExtension::SetVerticalAlignment(const EText3DVerticalTextAlignment value)
```

[Разбор связанной реализации](symbols-0911.md#sym-910487)

Комментарий исходника

```
Set the vertical alignment and signal the primitives to be rebuilt
```

<a id="sym-911572"></a>

## UText3DDefaultLayoutExtension::GetUseMaxWidth

Plugins/VirtualProduction/Text3D/Source/Text3D/Public/Extensions/Text3DDefaultLayoutExtension.h, строка 86 · function

```
bool UText3DDefaultLayoutExtension::GetUseMaxWidth() const
```

AST · строки 86–89

```
88 Возвращает bUseMaxWidth
```

<a id="sym-911573"></a>

## UText3DDefaultLayoutExtension::SetUseMaxWidth

Plugins/VirtualProduction/Text3D/Source/Text3D/Public/Extensions/Text3DDefaultLayoutExtension.h, строка 93 · prototype

```
void UText3DDefaultLayoutExtension::SetUseMaxWidth(const bool Value)
```

[Разбор связанной реализации](symbols-0911.md#sym-910488)

Комментарий исходника

```
Enable / Disable a Maximum Width
```

<a id="sym-911574"></a>

## UText3DDefaultLayoutExtension::GetMaxWidth

Plugins/VirtualProduction/Text3D/Source/Text3D/Public/Extensions/Text3DDefaultLayoutExtension.h, строка 97 · function

```
float UText3DDefaultLayoutExtension::GetMaxWidth() const
```

AST · строки 97–100

```
99 Возвращает MaxWidth
```

<a id="sym-911575"></a>

## UText3DDefaultLayoutExtension::SetMaxWidth

Plugins/VirtualProduction/Text3D/Source/Text3D/Public/Extensions/Text3DDefaultLayoutExtension.h, строка 104 · prototype

```
void UText3DDefaultLayoutExtension::SetMaxWidth(const float Value)
```

[Разбор связанной реализации](symbols-0911.md#sym-910489)

Комментарий исходника

```
Set the Maximum Width - If width is larger, mesh will scale down to fit MaxWidth value
```

<a id="sym-911576"></a>

## UText3DDefaultLayoutExtension::GetMaxWidthBehavior

Plugins/VirtualProduction/Text3D/Source/Text3D/Public/Extensions/Text3DDefaultLayoutExtension.h, строка 108 · function

```
EText3DMaxWidthHandling UText3DDefaultLayoutExtension::GetMaxWidthBehavior() const
```

AST · строки 108–111

```
110 Возвращает MaxWidthBehavior
```

<a id="sym-911577"></a>

## UText3DDefaultLayoutExtension::SetMaxWidthBehavior

Plugins/VirtualProduction/Text3D/Source/Text3D/Public/Extensions/Text3DDefaultLayoutExtension.h, строка 115 · prototype

```
void UText3DDefaultLayoutExtension::SetMaxWidthBehavior(const EText3DMaxWidthHandling Value)
```

[Разбор связанной реализации](symbols-0911.md#sym-910490)

Комментарий исходника

```
Set the Maximum Width Handling - Whether to wrap before scaling when the text size reaches the max width
```

<a id="sym-911578"></a>

## UText3DDefaultLayoutExtension::GetUseMaxHeight

Plugins/VirtualProduction/Text3D/Source/Text3D/Public/Extensions/Text3DDefaultLayoutExtension.h, строка 119 · function

```
bool UText3DDefaultLayoutExtension::GetUseMaxHeight() const
```

AST · строки 119–122

```
121 Возвращает bUseMaxHeight
```

<a id="sym-911579"></a>

## UText3DDefaultLayoutExtension::SetUseMaxHeight

Plugins/VirtualProduction/Text3D/Source/Text3D/Public/Extensions/Text3DDefaultLayoutExtension.h, строка 126 · prototype

```
void UText3DDefaultLayoutExtension::SetUseMaxHeight(const bool Value)
```

[Разбор связанной реализации](symbols-0911.md#sym-910491)

Комментарий исходника

```
Enable / Disable a Maximum Height
```

<a id="sym-911580"></a>

## UText3DDefaultLayoutExtension::GetMaxHeight

Plugins/VirtualProduction/Text3D/Source/Text3D/Public/Extensions/Text3DDefaultLayoutExtension.h, строка 130 · function

```
float UText3DDefaultLayoutExtension::GetMaxHeight() const
```

AST · строки 130–133

```
132 Возвращает MaxHeight
```

<a id="sym-911581"></a>

## UText3DDefaultLayoutExtension::SetMaxHeight

Plugins/VirtualProduction/Text3D/Source/Text3D/Public/Extensions/Text3DDefaultLayoutExtension.h, строка 137 · prototype

```
void UText3DDefaultLayoutExtension::SetMaxHeight(const float Value)
```

[Разбор связанной реализации](symbols-0911.md#sym-910492)

Комментарий исходника

```
Set the Maximum Height - If height is larger, mesh will scale down to fit MaxHeight value
```

<a id="sym-911582"></a>

## UText3DDefaultLayoutExtension::GetScalesProportionally

Plugins/VirtualProduction/Text3D/Source/Text3D/Public/Extensions/Text3DDefaultLayoutExtension.h, строка 141 · function

```
bool UText3DDefaultLayoutExtension::GetScalesProportionally() const
```

AST · строки 141–144

```
143 Возвращает bScaleProportionally
```

<a id="sym-911583"></a>

## UText3DDefaultLayoutExtension::SetScaleProportionally

Plugins/VirtualProduction/Text3D/Source/Text3D/Public/Extensions/Text3DDefaultLayoutExtension.h, строка 148 · prototype

```
void UText3DDefaultLayoutExtension::SetScaleProportionally(const bool Value)
```

[Разбор связанной реализации](symbols-0911.md#sym-910493)

Комментарий исходника

```
Set if the mesh should scale proportionally when Max Width/Height is set
```

<a id="sym-911584"></a>

## UText3DDefaultLayoutExtension::GetTextShapingMethod

Plugins/VirtualProduction/Text3D/Source/Text3D/Public/Extensions/Text3DDefaultLayoutExtension.h, строка 152 · function

```
ETextShapingMethod UText3DDefaultLayoutExtension::GetTextShapingMethod() const
```

AST · строки 152–155

```
154 Возвращает TextShapingMethod
```

<a id="sym-911585"></a>

## UText3DDefaultLayoutExtension::SetTextShapingMethod

Plugins/VirtualProduction/Text3D/Source/Text3D/Public/Extensions/Text3DDefaultLayoutExtension.h, строка 159 · prototype

```
void UText3DDefaultLayoutExtension::SetTextShapingMethod(ETextShapingMethod InTextShapingMethod)
```

[Разбор связанной реализации](symbols-0911.md#sym-910494)

Комментарий исходника

```
Set the method to shape text
```

<a id="sym-911586"></a>

## UText3DDefaultLayoutExtension::PostEditUndo

Plugins/VirtualProduction/Text3D/Source/Text3D/Public/Extensions/Text3DDefaultLayoutExtension.h, строка 164 · prototype

```
void UText3DDefaultLayoutExtension::PostEditUndo()
```

[Разбор связанной реализации](symbols-0911.md#sym-910504)

<a id="sym-911587"></a>

## UText3DDefaultLayoutExtension::PostEditChangeProperty

Plugins/VirtualProduction/Text3D/Source/Text3D/Public/Extensions/Text3DDefaultLayoutExtension.h, строка 165 · prototype

```
void UText3DDefaultLayoutExtension::PostEditChangeProperty(FPropertyChangedEvent & InEvent)
```

[Разбор связанной реализации](symbols-0911.md#sym-910505)

<a id="sym-911588"></a>

## UText3DDefaultLayoutExtension::GetTextHeight

Plugins/VirtualProduction/Text3D/Source/Text3D/Public/Extensions/Text3DDefaultLayoutExtension.h, строка 170 · prototype

```
float UText3DDefaultLayoutExtension::GetTextHeight() const
```

[Разбор связанной реализации](symbols-0911.md#sym-910495)

Комментарий исходника

```
~ Begin UText3DLayoutExtensionBase
```

<a id="sym-911589"></a>

## UText3DDefaultLayoutExtension::GetTextScale

Plugins/VirtualProduction/Text3D/Source/Text3D/Public/Extensions/Text3DDefaultLayoutExtension.h, строка 171 · prototype

```
FVector UText3DDefaultLayoutExtension::GetTextScale() const
```

[Разбор связанной реализации](symbols-0911.md#sym-910496)

<a id="sym-911590"></a>

## UText3DDefaultLayoutExtension::GetLineLocation

Plugins/VirtualProduction/Text3D/Source/Text3D/Public/Extensions/Text3DDefaultLayoutExtension.h, строка 172 · prototype

```
FVector UText3DDefaultLayoutExtension::GetLineLocation(int32 LineIndex) const
```

[Разбор связанной реализации](symbols-0911.md#sym-910503)

<a id="sym-911591"></a>

## UText3DDefaultLayoutExtension::PrepareBuild

Plugins/VirtualProduction/Text3D/Source/Text3D/Public/Extensions/Text3DDefaultLayoutExtension.h, строка 176 · prototype

```
void UText3DDefaultLayoutExtension::PrepareBuild(EText3DRendererFlags InUpdateFlags)
```

[Разбор связанной реализации](symbols-0911.md#sym-910497)

Комментарий исходника

```
~ Begin UText3DExtensionBase
```

<a id="sym-911592"></a>

## UText3DDefaultLayoutExtension::PreRendererUpdate

Plugins/VirtualProduction/Text3D/Source/Text3D/Public/Extensions/Text3DDefaultLayoutExtension.h, строка 177 · prototype

```
EText3DExtensionResult UText3DDefaultLayoutExtension::PreRendererUpdate(const UE::Text3D::Renderer::FUpdateParameters & InParameters)
```

[Разбор связанной реализации](symbols-0911.md#sym-910498)

<a id="sym-911593"></a>

## UText3DDefaultLayoutExtension::PostRendererUpdate

Plugins/VirtualProduction/Text3D/Source/Text3D/Public/Extensions/Text3DDefaultLayoutExtension.h, строка 178 · prototype

```
EText3DExtensionResult UText3DDefaultLayoutExtension::PostRendererUpdate(const UE::Text3D::Renderer::FUpdateParameters & InParameters)
```

[Разбор связанной реализации](symbols-0911.md#sym-910501)

<a id="sym-911594"></a>

## UText3DDefaultLayoutExtension::CalculateTextScale

Plugins/VirtualProduction/Text3D/Source/Text3D/Public/Extensions/Text3DDefaultLayoutExtension.h, строка 181 · prototype

```
void UText3DDefaultLayoutExtension::CalculateTextScale()
```

[Разбор связанной реализации](symbols-0911.md#sym-910502)

<a id="sym-911595"></a>

## UText3DDefaultLayoutExtension::OnLayoutOptionsChanged

Plugins/VirtualProduction/Text3D/Source/Text3D/Public/Extensions/Text3DDefaultLayoutExtension.h, строка 182 · prototype

```
void UText3DDefaultLayoutExtension::OnLayoutOptionsChanged()
```

[Разбор связанной реализации](symbols-0911.md#sym-910506)

<a id="sym-911596"></a>

## UText3DDefaultLayoutExtension::OnTextShapingMethodChanged

Plugins/VirtualProduction/Text3D/Source/Text3D/Public/Extensions/Text3DDefaultLayoutExtension.h, строка 183 · prototype

```
void UText3DDefaultLayoutExtension::OnTextShapingMethodChanged()
```

[Разбор связанной реализации](symbols-0911.md#sym-910507)

<a id="sym-911597"></a>

## UText3DDefaultMaterialExtension::SetStyle

Plugins/VirtualProduction/Text3D/Source/Text3D/Public/Extensions/Text3DDefaultMaterialExtension.h, строка 19 · prototype

```
void UText3DDefaultMaterialExtension::SetStyle(EText3DMaterialStyle InStyle)
```

[Разбор связанной реализации](symbols-0911.md#sym-910508)

<a id="sym-911598"></a>

## UText3DDefaultMaterialExtension::GetStyle

Plugins/VirtualProduction/Text3D/Source/Text3D/Public/Extensions/Text3DDefaultMaterialExtension.h, строка 22 · function

```
EText3DMaterialStyle UText3DDefaultMaterialExtension::GetStyle() const
```

AST · строки 22–25

```
24 Возвращает Style
```

<a id="sym-911599"></a>

## UText3DDefaultMaterialExtension::SetFrontColor

Plugins/VirtualProduction/Text3D/Source/Text3D/Public/Extensions/Text3DDefaultMaterialExtension.h, строка 28 · prototype

```
void UText3DDefaultMaterialExtension::SetFrontColor(const FLinearColor & InColor)
```

[Разбор связанной реализации](symbols-0911.md#sym-910509)

<a id="sym-911600"></a>

## UText3DDefaultMaterialExtension::GetFrontColor

Plugins/VirtualProduction/Text3D/Source/Text3D/Public/Extensions/Text3DDefaultMaterialExtension.h, строка 31 · function

```
const FLinearColor & UText3DDefaultMaterialExtension::GetFrontColor() const
```

Границы Ctags · строки 31–34

```
33 Возвращает FrontColor
```

<a id="sym-911601"></a>

## UText3DDefaultMaterialExtension::SetBackColor

Plugins/VirtualProduction/Text3D/Source/Text3D/Public/Extensions/Text3DDefaultMaterialExtension.h, строка 37 · prototype

```
void UText3DDefaultMaterialExtension::SetBackColor(const FLinearColor & InColor)
```

[Разбор связанной реализации](symbols-0911.md#sym-910510)

<a id="sym-911602"></a>

## UText3DDefaultMaterialExtension::GetBackColor

Plugins/VirtualProduction/Text3D/Source/Text3D/Public/Extensions/Text3DDefaultMaterialExtension.h, строка 40 · function

```
const FLinearColor & UText3DDefaultMaterialExtension::GetBackColor() const
```

Границы Ctags · строки 40–43

```
42 Возвращает BackColor
```

<a id="sym-911603"></a>

## UText3DDefaultMaterialExtension::SetExtrudeColor

Plugins/VirtualProduction/Text3D/Source/Text3D/Public/Extensions/Text3DDefaultMaterialExtension.h, строка 46 · prototype

```
void UText3DDefaultMaterialExtension::SetExtrudeColor(const FLinearColor & InColor)
```

[Разбор связанной реализации](symbols-0911.md#sym-910511)

<a id="sym-911604"></a>

## UText3DDefaultMaterialExtension::GetExtrudeColor

Plugins/VirtualProduction/Text3D/Source/Text3D/Public/Extensions/Text3DDefaultMaterialExtension.h, строка 49 · function

```
const FLinearColor & UText3DDefaultMaterialExtension::GetExtrudeColor() const
```

Границы Ctags · строки 49–52

```
51 Возвращает ExtrudeColor
```

<a id="sym-911605"></a>

## UText3DDefaultMaterialExtension::SetBevelColor

Plugins/VirtualProduction/Text3D/Source/Text3D/Public/Extensions/Text3DDefaultMaterialExtension.h, строка 55 · prototype

```
void UText3DDefaultMaterialExtension::SetBevelColor(const FLinearColor & InColor)
```

[Разбор связанной реализации](symbols-0911.md#sym-910512)

<a id="sym-911606"></a>

## UText3DDefaultMaterialExtension::GetBevelColor

Plugins/VirtualProduction/Text3D/Source/Text3D/Public/Extensions/Text3DDefaultMaterialExtension.h, строка 58 · function

```
const FLinearColor & UText3DDefaultMaterialExtension::GetBevelColor() const
```

Границы Ctags · строки 58–61

```
60 Возвращает BevelColor
```

<a id="sym-911607"></a>

## UText3DDefaultMaterialExtension::SetGradientColorA

Plugins/VirtualProduction/Text3D/Source/Text3D/Public/Extensions/Text3DDefaultMaterialExtension.h, строка 64 · prototype

```
void UText3DDefaultMaterialExtension::SetGradientColorA(const FLinearColor & InColor)
```

[Разбор связанной реализации](symbols-0911.md#sym-910513)

<a id="sym-911608"></a>

## UText3DDefaultMaterialExtension::GetGradientColorA

Plugins/VirtualProduction/Text3D/Source/Text3D/Public/Extensions/Text3DDefaultMaterialExtension.h, строка 67 · function

```
const FLinearColor & UText3DDefaultMaterialExtension::GetGradientColorA() const
```

Границы Ctags · строки 67–70

```
69 Возвращает GradientColorA
```

<a id="sym-911609"></a>

## UText3DDefaultMaterialExtension::SetGradientColorB

Plugins/VirtualProduction/Text3D/Source/Text3D/Public/Extensions/Text3DDefaultMaterialExtension.h, строка 73 · prototype

```
void UText3DDefaultMaterialExtension::SetGradientColorB(const FLinearColor & InColor)
```

[Разбор связанной реализации](symbols-0911.md#sym-910514)

<a id="sym-911610"></a>

## UText3DDefaultMaterialExtension::GetGradientColorB

Plugins/VirtualProduction/Text3D/Source/Text3D/Public/Extensions/Text3DDefaultMaterialExtension.h, строка 76 · function

```
const FLinearColor & UText3DDefaultMaterialExtension::GetGradientColorB() const
```

Границы Ctags · строки 76–79

```
78 Возвращает GradientColorB
```

<a id="sym-911611"></a>

## UText3DDefaultMaterialExtension::SetGradientSmoothness

Plugins/VirtualProduction/Text3D/Source/Text3D/Public/Extensions/Text3DDefaultMaterialExtension.h, строка 82 · prototype

```
void UText3DDefaultMaterialExtension::SetGradientSmoothness(float InGradientSmoothness)
```

[Разбор связанной реализации](symbols-0911.md#sym-910515)

<a id="sym-911612"></a>

## UText3DDefaultMaterialExtension::GetGradientSmoothness

Plugins/VirtualProduction/Text3D/Source/Text3D/Public/Extensions/Text3DDefaultMaterialExtension.h, строка 85 · function

```
float UText3DDefaultMaterialExtension::GetGradientSmoothness() const
```

AST · строки 85–88

```
87 Возвращает GradientSmoothness
```

<a id="sym-911613"></a>

## UText3DDefaultMaterialExtension::SetGradientOffset

Plugins/VirtualProduction/Text3D/Source/Text3D/Public/Extensions/Text3DDefaultMaterialExtension.h, строка 91 · prototype

```
void UText3DDefaultMaterialExtension::SetGradientOffset(float InGradientOffset)
```

[Разбор связанной реализации](symbols-0911.md#sym-910516)

<a id="sym-911614"></a>

## UText3DDefaultMaterialExtension::GetGradientOffset

Plugins/VirtualProduction/Text3D/Source/Text3D/Public/Extensions/Text3DDefaultMaterialExtension.h, строка 94 · function

```
float UText3DDefaultMaterialExtension::GetGradientOffset() const
```

AST · строки 94–97

```
96 Возвращает GradientOffset
```

<a id="sym-911615"></a>

## UText3DDefaultMaterialExtension::SetGradientRotation

Plugins/VirtualProduction/Text3D/Source/Text3D/Public/Extensions/Text3DDefaultMaterialExtension.h, строка 100 · prototype

```
void UText3DDefaultMaterialExtension::SetGradientRotation(float InGradientRotation)
```

[Разбор связанной реализации](symbols-0911.md#sym-910517)

<a id="sym-911616"></a>

## UText3DDefaultMaterialExtension::GetGradientRotation

Plugins/VirtualProduction/Text3D/Source/Text3D/Public/Extensions/Text3DDefaultMaterialExtension.h, строка 103 · function

```
float UText3DDefaultMaterialExtension::GetGradientRotation() const
```

AST · строки 103–106

```
105 Возвращает GradientRotation
```

<a id="sym-911617"></a>

## UText3DDefaultMaterialExtension::SetTextureAsset

Plugins/VirtualProduction/Text3D/Source/Text3D/Public/Extensions/Text3DDefaultMaterialExtension.h, строка 109 · prototype

```
void UText3DDefaultMaterialExtension::SetTextureAsset(UTexture2D * InTextureAsset)
```

[Разбор связанной реализации](symbols-0911.md#sym-910518)

<a id="sym-911618"></a>

## UText3DDefaultMaterialExtension::GetTextureAsset

Plugins/VirtualProduction/Text3D/Source/Text3D/Public/Extensions/Text3DDefaultMaterialExtension.h, строка 112 · function

```
UTexture2D * UText3DDefaultMaterialExtension::GetTextureAsset() const
```

AST · строки 112–115

```
114 Возвращает TextureAsset
```

<a id="sym-911619"></a>

## UText3DDefaultMaterialExtension::SetTextureTiling

Plugins/VirtualProduction/Text3D/Source/Text3D/Public/Extensions/Text3DDefaultMaterialExtension.h, строка 118 · prototype

```
void UText3DDefaultMaterialExtension::SetTextureTiling(const FVector2D & InTextureTiling)
```

[Разбор связанной реализации](symbols-0911.md#sym-910519)

<a id="sym-911620"></a>

## UText3DDefaultMaterialExtension::GetTextureTiling

Plugins/VirtualProduction/Text3D/Source/Text3D/Public/Extensions/Text3DDefaultMaterialExtension.h, строка 121 · function

```
const FVector2D & UText3DDefaultMaterialExtension::GetTextureTiling() const
```

Границы Ctags · строки 121–124

```
123 Возвращает TextureTiling
```

<a id="sym-911621"></a>

## UText3DDefaultMaterialExtension::SetBlendMode

Plugins/VirtualProduction/Text3D/Source/Text3D/Public/Extensions/Text3DDefaultMaterialExtension.h, строка 127 · prototype

```
void UText3DDefaultMaterialExtension::SetBlendMode(EText3DMaterialBlendMode InBlendMode)
```

[Разбор связанной реализации](symbols-0911.md#sym-910520)

<a id="sym-911622"></a>

## UText3DDefaultMaterialExtension::GetBlendMode

Plugins/VirtualProduction/Text3D/Source/Text3D/Public/Extensions/Text3DDefaultMaterialExtension.h, строка 130 · function

```
EText3DMaterialBlendMode UText3DDefaultMaterialExtension::GetBlendMode() const
```

AST · строки 130–133

```
132 Возвращает BlendMode
```

<a id="sym-911623"></a>

## UText3DDefaultMaterialExtension::SetIsUnlit

Plugins/VirtualProduction/Text3D/Source/Text3D/Public/Extensions/Text3DDefaultMaterialExtension.h, строка 136 · prototype

```
void UText3DDefaultMaterialExtension::SetIsUnlit(bool bInIsUnlit)
```

[Разбор связанной реализации](symbols-0911.md#sym-910521)

<a id="sym-911624"></a>

## UText3DDefaultMaterialExtension::GetIsUnlit

Plugins/VirtualProduction/Text3D/Source/Text3D/Public/Extensions/Text3DDefaultMaterialExtension.h, строка 139 · function

```
bool UText3DDefaultMaterialExtension::GetIsUnlit() const
```

AST · строки 139–142

```
141 Возвращает bIsUnlit
```

<a id="sym-911625"></a>

## UText3DDefaultMaterialExtension::SetOpacity

Plugins/VirtualProduction/Text3D/Source/Text3D/Public/Extensions/Text3DDefaultMaterialExtension.h, строка 145 · prototype

```
void UText3DDefaultMaterialExtension::SetOpacity(float InOpacity)
```

[Разбор связанной реализации](symbols-0911.md#sym-910522)

<a id="sym-911626"></a>

## UText3DDefaultMaterialExtension::GetOpacity

Plugins/VirtualProduction/Text3D/Source/Text3D/Public/Extensions/Text3DDefaultMaterialExtension.h, строка 148 · function

```
float UText3DDefaultMaterialExtension::GetOpacity() const
```

AST · строки 148–151

```
150 Возвращает Opacity
```

<a id="sym-911627"></a>

## UText3DDefaultMaterialExtension::SetUseMask

Plugins/VirtualProduction/Text3D/Source/Text3D/Public/Extensions/Text3DDefaultMaterialExtension.h, строка 154 · prototype

```
void UText3DDefaultMaterialExtension::SetUseMask(bool bInUseMask)
```

[Разбор связанной реализации](symbols-0911.md#sym-910523)

<a id="sym-911628"></a>

## UText3DDefaultMaterialExtension::GetUseMask

Plugins/VirtualProduction/Text3D/Source/Text3D/Public/Extensions/Text3DDefaultMaterialExtension.h, строка 157 · function

```
bool UText3DDefaultMaterialExtension::GetUseMask() const
```

AST · строки 157–160

```
159 Возвращает bUseMask
```

<a id="sym-911629"></a>

## UText3DDefaultMaterialExtension::SetMaskOffset

Plugins/VirtualProduction/Text3D/Source/Text3D/Public/Extensions/Text3DDefaultMaterialExtension.h, строка 163 · prototype

```
void UText3DDefaultMaterialExtension::SetMaskOffset(float InMaskOffset)
```

[Разбор связанной реализации](symbols-0911.md#sym-910524)

<a id="sym-911630"></a>

## UText3DDefaultMaterialExtension::GetMaskOffset

Plugins/VirtualProduction/Text3D/Source/Text3D/Public/Extensions/Text3DDefaultMaterialExtension.h, строка 166 · function

```
float UText3DDefaultMaterialExtension::GetMaskOffset() const
```

AST · строки 166–169

```
168 Возвращает MaskOffset
```

<a id="sym-911631"></a>

## UText3DDefaultMaterialExtension::SetMaskSmoothness

Plugins/VirtualProduction/Text3D/Source/Text3D/Public/Extensions/Text3DDefaultMaterialExtension.h, строка 172 · prototype

```
void UText3DDefaultMaterialExtension::SetMaskSmoothness(float InMaskSmoothness)
```

[Разбор связанной реализации](symbols-0911.md#sym-910525)

<a id="sym-911632"></a>

## UText3DDefaultMaterialExtension::GetMaskSmoothness

Plugins/VirtualProduction/Text3D/Source/Text3D/Public/Extensions/Text3DDefaultMaterialExtension.h, строка 175 · function

```
float UText3DDefaultMaterialExtension::GetMaskSmoothness() const
```

AST · строки 175–178

```
177 Возвращает MaskSmoothness
```

<a id="sym-911633"></a>

## UText3DDefaultMaterialExtension::SetMaskRotation

Plugins/VirtualProduction/Text3D/Source/Text3D/Public/Extensions/Text3DDefaultMaterialExtension.h, строка 181 · prototype

```
void UText3DDefaultMaterialExtension::SetMaskRotation(float InMaskRotation)
```

[Разбор связанной реализации](symbols-0911.md#sym-910526)

<a id="sym-911634"></a>

## UText3DDefaultMaterialExtension::GetMaskRotation

Plugins/VirtualProduction/Text3D/Source/Text3D/Public/Extensions/Text3DDefaultMaterialExtension.h, строка 184 · function

```
float UText3DDefaultMaterialExtension::GetMaskRotation() const
```

AST · строки 184–187

```
186 Возвращает MaskRotation
```

<a id="sym-911635"></a>

## UText3DDefaultMaterialExtension::SetUseSingleMaterial

Plugins/VirtualProduction/Text3D/Source/Text3D/Public/Extensions/Text3DDefaultMaterialExtension.h, строка 190 · prototype

```
void UText3DDefaultMaterialExtension::SetUseSingleMaterial(bool bInUse)
```

[Разбор связанной реализации](symbols-0911.md#sym-910527)

<a id="sym-911636"></a>

## UText3DDefaultMaterialExtension::GetUseSingleMaterial

Plugins/VirtualProduction/Text3D/Source/Text3D/Public/Extensions/Text3DDefaultMaterialExtension.h, строка 193 · function

```
bool UText3DDefaultMaterialExtension::GetUseSingleMaterial() const
```

AST · строки 193–196

```
195 Возвращает bUseSingleMaterial
```

<a id="sym-911637"></a>

## UText3DDefaultMaterialExtension::SetFrontMaterial

Plugins/VirtualProduction/Text3D/Source/Text3D/Public/Extensions/Text3DDefaultMaterialExtension.h, строка 199 · prototype

```
void UText3DDefaultMaterialExtension::SetFrontMaterial(UMaterialInterface * InMaterial)
```

[Разбор связанной реализации](symbols-0911.md#sym-910528)

<a id="sym-911638"></a>

## UText3DDefaultMaterialExtension::GetFrontMaterial

Plugins/VirtualProduction/Text3D/Source/Text3D/Public/Extensions/Text3DDefaultMaterialExtension.h, строка 202 · function

```
UMaterialInterface * UText3DDefaultMaterialExtension::GetFrontMaterial() const
```

AST · строки 202–205

```
204 Возвращает FrontMaterial
```

<a id="sym-911639"></a>

## UText3DDefaultMaterialExtension::SetBevelMaterial

Plugins/VirtualProduction/Text3D/Source/Text3D/Public/Extensions/Text3DDefaultMaterialExtension.h, строка 208 · prototype

```
void UText3DDefaultMaterialExtension::SetBevelMaterial(UMaterialInterface * InMaterial)
```

[Разбор связанной реализации](symbols-0911.md#sym-910529)

<a id="sym-911640"></a>

## UText3DDefaultMaterialExtension::GetBevelMaterial

Plugins/VirtualProduction/Text3D/Source/Text3D/Public/Extensions/Text3DDefaultMaterialExtension.h, строка 211 · function

```
UMaterialInterface * UText3DDefaultMaterialExtension::GetBevelMaterial() const
```

AST · строки 211–214

```
213 Возвращает BevelMaterial
```

<a id="sym-911641"></a>

## UText3DDefaultMaterialExtension::SetExtrudeMaterial

Plugins/VirtualProduction/Text3D/Source/Text3D/Public/Extensions/Text3DDefaultMaterialExtension.h, строка 217 · prototype

```
void UText3DDefaultMaterialExtension::SetExtrudeMaterial(UMaterialInterface * InMaterial)
```

[Разбор связанной реализации](symbols-0911.md#sym-910530)

<a id="sym-911642"></a>

## UText3DDefaultMaterialExtension::GetExtrudeMaterial

Plugins/VirtualProduction/Text3D/Source/Text3D/Public/Extensions/Text3DDefaultMaterialExtension.h, строка 220 · function

```
UMaterialInterface * UText3DDefaultMaterialExtension::GetExtrudeMaterial() const
```

AST · строки 220–223

```
222 Возвращает ExtrudeMaterial
```

<a id="sym-911643"></a>

## UText3DDefaultMaterialExtension::SetBackMaterial

Plugins/VirtualProduction/Text3D/Source/Text3D/Public/Extensions/Text3DDefaultMaterialExtension.h, строка 226 · prototype

```
void UText3DDefaultMaterialExtension::SetBackMaterial(UMaterialInterface * InMaterial)
```

[Разбор связанной реализации](symbols-0911.md#sym-910531)

<a id="sym-911644"></a>

## UText3DDefaultMaterialExtension::GetBackMaterial

Plugins/VirtualProduction/Text3D/Source/Text3D/Public/Extensions/Text3DDefaultMaterialExtension.h, строка 229 · function

```
UMaterialInterface * UText3DDefaultMaterialExtension::GetBackMaterial() const
```

AST · строки 229–232

```
231 Возвращает BackMaterial
```

<a id="sym-911645"></a>

## UText3DDefaultMaterialExtension::GetGradientDirection

Plugins/VirtualProduction/Text3D/Source/Text3D/Public/Extensions/Text3DDefaultMaterialExtension.h, строка 234 · prototype

```
FVector UText3DDefaultMaterialExtension::GetGradientDirection() const
```

[Разбор связанной реализации](symbols-0911.md#sym-910555)

<a id="sym-911646"></a>

## UText3DDefaultMaterialExtension::PreCacheMaterials

Plugins/VirtualProduction/Text3D/Source/Text3D/Public/Extensions/Text3DDefaultMaterialExtension.h, строка 236 · prototype

```
void UText3DDefaultMaterialExtension::PreCacheMaterials()
```

[Разбор связанной реализации](symbols-0911.md#sym-910556)

<a id="sym-911647"></a>

## UText3DDefaultMaterialExtension::PostLoad

Plugins/VirtualProduction/Text3D/Source/Text3D/Public/Extensions/Text3DDefaultMaterialExtension.h, строка 239 · prototype

```
void UText3DDefaultMaterialExtension::PostLoad()
```

[Разбор связанной реализации](symbols-0911.md#sym-910557)

Комментарий исходника

```
~ Begin UObject
```

<a id="sym-911648"></a>

## UText3DDefaultMaterialExtension::PostInitProperties

Plugins/VirtualProduction/Text3D/Source/Text3D/Public/Extensions/Text3DDefaultMaterialExtension.h, строка 240 · prototype

```
void UText3DDefaultMaterialExtension::PostInitProperties()
```

[Разбор связанной реализации](symbols-0911.md#sym-910558)

<a id="sym-911649"></a>

## UText3DDefaultMaterialExtension::PostDuplicate

Plugins/VirtualProduction/Text3D/Source/Text3D/Public/Extensions/Text3DDefaultMaterialExtension.h, строка 241 · prototype

```
void UText3DDefaultMaterialExtension::PostDuplicate(bool bInDuplicateForPIE)
```

[Разбор связанной реализации](symbols-0911.md#sym-910559)

<a id="sym-911650"></a>

## UText3DDefaultMaterialExtension::PostEditChangeProperty

Plugins/VirtualProduction/Text3D/Source/Text3D/Public/Extensions/Text3DDefaultMaterialExtension.h, строка 243 · prototype

```
void UText3DDefaultMaterialExtension::PostEditChangeProperty(FPropertyChangedEvent & InEvent)
```

[Разбор связанной реализации](symbols-0911.md#sym-910560)

<a id="sym-911651"></a>

## UText3DDefaultMaterialExtension::PostEditUndo

Plugins/VirtualProduction/Text3D/Source/Text3D/Public/Extensions/Text3DDefaultMaterialExtension.h, строка 244 · prototype

```
void UText3DDefaultMaterialExtension::PostEditUndo()
```

[Разбор связанной реализации](symbols-0911.md#sym-910561)

<a id="sym-911652"></a>

## UText3DDefaultMaterialExtension::PreRendererUpdate

Plugins/VirtualProduction/Text3D/Source/Text3D/Public/Extensions/Text3DDefaultMaterialExtension.h, строка 249 · prototype

```
EText3DExtensionResult UText3DDefaultMaterialExtension::PreRendererUpdate(const UE::Text3D::Renderer::FUpdateParameters & InParameters)
```

[Разбор связанной реализации](symbols-0911.md#sym-910532)

Комментарий исходника

```
~ Begin UText3DExtensionBase
```

<a id="sym-911653"></a>

## UText3DDefaultMaterialExtension::PostRendererUpdate

Plugins/VirtualProduction/Text3D/Source/Text3D/Public/Extensions/Text3DDefaultMaterialExtension.h, строка 250 · prototype

```
EText3DExtensionResult UText3DDefaultMaterialExtension::PostRendererUpdate(const UE::Text3D::Renderer::FUpdateParameters & InParameters)
```

[Разбор связанной реализации](symbols-0911.md#sym-910533)

<a id="sym-911654"></a>

## UText3DDefaultMaterialExtension::SetMaterial

Plugins/VirtualProduction/Text3D/Source/Text3D/Public/Extensions/Text3DDefaultMaterialExtension.h, строка 254 · prototype

```
void UText3DDefaultMaterialExtension::SetMaterial(const UE::Text3D::Material::FMaterialParameters & InParameters,UMaterialInterface * InMaterial)
```

[Разбор связанной реализации](symbols-0911.md#sym-910534)

Комментарий исходника

```
~ Begin UText3DMaterialExtensionBase
```

<a id="sym-911655"></a>

## UText3DDefaultMaterialExtension::GetMaterial

Plugins/VirtualProduction/Text3D/Source/Text3D/Public/Extensions/Text3DDefaultMaterialExtension.h, строка 255 · prototype

```
UMaterialInterface * UText3DDefaultMaterialExtension::GetMaterial(const UE::Text3D::Material::FMaterialParameters & InParameters) const
```

[Разбор связанной реализации](symbols-0911.md#sym-910536)

<a id="sym-911656"></a>

## UText3DDefaultMaterialExtension::RegisterMaterialOverride

Plugins/VirtualProduction/Text3D/Source/Text3D/Public/Extensions/Text3DDefaultMaterialExtension.h, строка 256 · prototype

```
void UText3DDefaultMaterialExtension::RegisterMaterialOverride(FName InTag)
```

[Разбор связанной реализации](symbols-0911.md#sym-910551)

<a id="sym-911657"></a>

## UText3DDefaultMaterialExtension::UnregisterMaterialOverride

Plugins/VirtualProduction/Text3D/Source/Text3D/Public/Extensions/Text3DDefaultMaterialExtension.h, строка 257 · prototype

```
void UText3DDefaultMaterialExtension::UnregisterMaterialOverride(FName InTag)
```

[Разбор связанной реализации](symbols-0911.md#sym-910552)

<a id="sym-911658"></a>

## UText3DDefaultMaterialExtension::ForEachMaterial

Plugins/VirtualProduction/Text3D/Source/Text3D/Public/Extensions/Text3DDefaultMaterialExtension.h, строка 258 · prototype

```
void UText3DDefaultMaterialExtension::ForEachMaterial(TFunctionRef<bool (const UE::Text3D::Material::FMaterialParameters &,UMaterialInterface *)> InFunctor) const
```

[Разбор связанной реализации](symbols-0911.md#sym-910554)

<a id="sym-911659"></a>

## UText3DDefaultMaterialExtension::GetMaterialCount

Plugins/VirtualProduction/Text3D/Source/Text3D/Public/Extensions/Text3DDefaultMaterialExtension.h, строка 259 · prototype

```
int32 UText3DDefaultMaterialExtension::GetMaterialCount() const
```

[Разбор связанной реализации](symbols-0911.md#sym-910538)

<a id="sym-911660"></a>

## UText3DDefaultMaterialExtension::GetMaterialNames

Plugins/VirtualProduction/Text3D/Source/Text3D/Public/Extensions/Text3DDefaultMaterialExtension.h, строка 260 · prototype

```
void UText3DDefaultMaterialExtension::GetMaterialNames(TArray<FName> & OutNames) const
```

[Разбор связанной реализации](symbols-0911.md#sym-910539)

<a id="sym-911661"></a>

## UText3DDefaultMaterialExtension::FindOrAdd

Plugins/VirtualProduction/Text3D/Source/Text3D/Public/Extensions/Text3DDefaultMaterialExtension.h, строка 264 · prototype

```
UMaterialInstanceDynamic * UText3DDefaultMaterialExtension::FindOrAdd(EText3DGroupType InGroup,FName InTag=NAME_None)
```

[Разбор связанной реализации](symbols-0911.md#sym-910541)

<a id="sym-911662"></a>

## UText3DDefaultMaterialExtension::Find

Plugins/VirtualProduction/Text3D/Source/Text3D/Public/Extensions/Text3DDefaultMaterialExtension.h, строка 265 · prototype

```
UMaterialInstanceDynamic * UText3DDefaultMaterialExtension::Find(EText3DGroupType InGroup,FName InTag=NAME_None) const
```

[Разбор связанной реализации](symbols-0911.md#sym-910542)

<a id="sym-911663"></a>

## UText3DDefaultMaterialExtension::SetVectorParameter

Plugins/VirtualProduction/Text3D/Source/Text3D/Public/Extensions/Text3DDefaultMaterialExtension.h, строка 266 · prototype

```
void UText3DDefaultMaterialExtension::SetVectorParameter(TConstArrayView<UMaterialInstanceDynamic * > InMaterials,FName InKey,FVector InValue)
```

[Разбор связанной реализации](symbols-0911.md#sym-910543)

<a id="sym-911664"></a>

## UText3DDefaultMaterialExtension::SetVectorParameter

Plugins/VirtualProduction/Text3D/Source/Text3D/Public/Extensions/Text3DDefaultMaterialExtension.h, строка 267 · prototype

```
void UText3DDefaultMaterialExtension::SetVectorParameter(TConstArrayView<UMaterialInstanceDynamic * > InMaterials,FName InKey,FLinearColor InValue)
```

[Разбор связанной реализации](symbols-0911.md#sym-910544)

<a id="sym-911665"></a>

## UText3DDefaultMaterialExtension::SetScalarParameter

Plugins/VirtualProduction/Text3D/Source/Text3D/Public/Extensions/Text3DDefaultMaterialExtension.h, строка 268 · prototype

```
void UText3DDefaultMaterialExtension::SetScalarParameter(TConstArrayView<UMaterialInstanceDynamic * > InMaterials,FName InKey,float InValue)
```

[Разбор связанной реализации](symbols-0911.md#sym-910545)

<a id="sym-911666"></a>

## UText3DDefaultMaterialExtension::SetTextureParameter

Plugins/VirtualProduction/Text3D/Source/Text3D/Public/Extensions/Text3DDefaultMaterialExtension.h, строка 269 · prototype

```
void UText3DDefaultMaterialExtension::SetTextureParameter(TConstArrayView<UMaterialInstanceDynamic * > InMaterials,FName InKey,UTexture * InValue)
```

[Разбор связанной реализации](symbols-0911.md#sym-910546)

<a id="sym-911667"></a>

## UText3DDefaultMaterialExtension::OnMaterialOptionsChanged

Plugins/VirtualProduction/Text3D/Source/Text3D/Public/Extensions/Text3DDefaultMaterialExtension.h, строка 270 · prototype

```
void UText3DDefaultMaterialExtension::OnMaterialOptionsChanged()
```

[Разбор связанной реализации](symbols-0911.md#sym-910547)

<a id="sym-911668"></a>

## UText3DDefaultMaterialExtension::OnCustomMaterialChanged

Plugins/VirtualProduction/Text3D/Source/Text3D/Public/Extensions/Text3DDefaultMaterialExtension.h, строка 271 · prototype

```
void UText3DDefaultMaterialExtension::OnCustomMaterialChanged()
```

[Разбор связанной реализации](symbols-0911.md#sym-910548)

<a id="sym-911669"></a>

## UText3DDefaultMaterialExtension::ClearParameterValues

Plugins/VirtualProduction/Text3D/Source/Text3D/Public/Extensions/Text3DDefaultMaterialExtension.h, строка 274 · prototype

```
void UText3DDefaultMaterialExtension::ClearParameterValues()
```

[Разбор связанной реализации](symbols-0911.md#sym-910549)

Комментарий исходника

```
Clears the parameter values of all materials that are MIDs in this extension
```

<a id="sym-911670"></a>

## UText3DDefaultRenderingExtension::GetCastShadow

Plugins/VirtualProduction/Text3D/Source/Text3D/Public/Extensions/Text3DDefaultRenderingExtension.h, строка 18 · function

```
bool UText3DDefaultRenderingExtension::GetCastShadow() const
```

AST · строки 18–21

```
20 Возвращает bCastShadow
```

<a id="sym-911671"></a>

## UText3DDefaultRenderingExtension::SetCastShadow

Plugins/VirtualProduction/Text3D/Source/Text3D/Public/Extensions/Text3DDefaultRenderingExtension.h, строка 25 · prototype

```
void UText3DDefaultRenderingExtension::SetCastShadow(bool bInCastShadow)
```

[Разбор связанной реализации](symbols-0911.md#sym-910562)

Комментарий исходника

```
Set the value of CastShadow.
```

<a id="sym-911672"></a>

## UText3DDefaultRenderingExtension::GetCastHiddenShadow

Plugins/VirtualProduction/Text3D/Source/Text3D/Public/Extensions/Text3DDefaultRenderingExtension.h, строка 29 · function

```
bool UText3DDefaultRenderingExtension::GetCastHiddenShadow() const
```

AST · строки 29–32

```
31 Возвращает bCastHiddenShadow
```

<a id="sym-911673"></a>

## UText3DDefaultRenderingExtension::SetCastHiddenShadow

Plugins/VirtualProduction/Text3D/Source/Text3D/Public/Extensions/Text3DDefaultRenderingExtension.h, строка 36 · prototype

```
void UText3DDefaultRenderingExtension::SetCastHiddenShadow(bool bInCastShadow)
```

[Разбор связанной реализации](symbols-0911.md#sym-910563)

Комментарий исходника

```
Set the value of CastHiddenShadow.
```

<a id="sym-911674"></a>

## UText3DDefaultRenderingExtension::GetAffectDynamicIndirectLighting

Plugins/VirtualProduction/Text3D/Source/Text3D/Public/Extensions/Text3DDefaultRenderingExtension.h, строка 40 · function

```
bool UText3DDefaultRenderingExtension::GetAffectDynamicIndirectLighting() const
```

AST · строки 40–43

```
42 Возвращает bAffectDynamicIndirectLighting
```

<a id="sym-911675"></a>

## UText3DDefaultRenderingExtension::SetAffectDynamicIndirectLighting

Plugins/VirtualProduction/Text3D/Source/Text3D/Public/Extensions/Text3DDefaultRenderingExtension.h, строка 47 · prototype

```
void UText3DDefaultRenderingExtension::SetAffectDynamicIndirectLighting(bool bInValue)
```

[Разбор связанной реализации](symbols-0911.md#sym-910564)

Комментарий исходника

```
Set the value of AffectDynamicIndirectLighting.
```

<a id="sym-911676"></a>

## UText3DDefaultRenderingExtension::GetAffectIndirectLightingWhileHidden

Plugins/VirtualProduction/Text3D/Source/Text3D/Public/Extensions/Text3DDefaultRenderingExtension.h, строка 51 · function

```
bool UText3DDefaultRenderingExtension::GetAffectIndirectLightingWhileHidden() const
```

AST · строки 51–54

```
53 Возвращает bAffectIndirectLightingWhileHidden
```

<a id="sym-911677"></a>

## UText3DDefaultRenderingExtension::SetAffectIndirectLightingWhileHidden

Plugins/VirtualProduction/Text3D/Source/Text3D/Public/Extensions/Text3DDefaultRenderingExtension.h, строка 58 · prototype

```
void UText3DDefaultRenderingExtension::SetAffectIndirectLightingWhileHidden(bool bInValue)
```

[Разбор связанной реализации](symbols-0911.md#sym-910565)

Комментарий исходника

```
Set the value of AffectIndirectLightingWhileHidden.
```

<a id="sym-911678"></a>

## UText3DDefaultRenderingExtension::GetHoldout

Plugins/VirtualProduction/Text3D/Source/Text3D/Public/Extensions/Text3DDefaultRenderingExtension.h, строка 62 · function

```
bool UText3DDefaultRenderingExtension::GetHoldout() const
```

AST · строки 62–65

```
64 Возвращает bHoldout
```

<a id="sym-911679"></a>

## UText3DDefaultRenderingExtension::SetHoldout

Plugins/VirtualProduction/Text3D/Source/Text3D/Public/Extensions/Text3DDefaultRenderingExtension.h, строка 69 · prototype

```
void UText3DDefaultRenderingExtension::SetHoldout(bool bInHoldout)
```

[Разбор связанной реализации](symbols-0911.md#sym-910566)

Комментарий исходника

```
Set the value of Holdout.
```

<a id="sym-911680"></a>

## UText3DDefaultRenderingExtension::PostEditUndo

Plugins/VirtualProduction/Text3D/Source/Text3D/Public/Extensions/Text3DDefaultRenderingExtension.h, строка 74 · prototype

```
void UText3DDefaultRenderingExtension::PostEditUndo()
```

[Разбор связанной реализации](symbols-0911.md#sym-910567)

<a id="sym-911681"></a>

## UText3DDefaultRenderingExtension::PostEditChangeProperty

Plugins/VirtualProduction/Text3D/Source/Text3D/Public/Extensions/Text3DDefaultRenderingExtension.h, строка 75 · prototype

```
void UText3DDefaultRenderingExtension::PostEditChangeProperty(FPropertyChangedEvent & InEvent)
```

[Разбор связанной реализации](symbols-0911.md#sym-910568)

<a id="sym-911682"></a>

## UText3DDefaultRenderingExtension::GetTextCastShadow

Plugins/VirtualProduction/Text3D/Source/Text3D/Public/Extensions/Text3DDefaultRenderingExtension.h, строка 80 · prototype

```
bool UText3DDefaultRenderingExtension::GetTextCastShadow() const
```

[Разбор связанной реализации](symbols-0911.md#sym-910569)

Комментарий исходника

```
~ Begin UText3DRenderingExtensionBase
```

<a id="sym-911683"></a>

## UText3DDefaultRenderingExtension::GetTextCastHiddenShadow

Plugins/VirtualProduction/Text3D/Source/Text3D/Public/Extensions/Text3DDefaultRenderingExtension.h, строка 81 · prototype

```
bool UText3DDefaultRenderingExtension::GetTextCastHiddenShadow() const
```

[Разбор связанной реализации](symbols-0911.md#sym-910570)

<a id="sym-911684"></a>

## UText3DDefaultRenderingExtension::GetTextAffectDynamicIndirectLighting

Plugins/VirtualProduction/Text3D/Source/Text3D/Public/Extensions/Text3DDefaultRenderingExtension.h, строка 82 · prototype

```
bool UText3DDefaultRenderingExtension::GetTextAffectDynamicIndirectLighting() const
```

[Разбор связанной реализации](symbols-0911.md#sym-910571)

<a id="sym-911685"></a>

## UText3DDefaultRenderingExtension::GetTextAffectIndirectLightingWhileHidden

Plugins/VirtualProduction/Text3D/Source/Text3D/Public/Extensions/Text3DDefaultRenderingExtension.h, строка 83 · prototype

```
bool UText3DDefaultRenderingExtension::GetTextAffectIndirectLightingWhileHidden() const
```

[Разбор связанной реализации](symbols-0911.md#sym-910572)

<a id="sym-911686"></a>

## UText3DDefaultRenderingExtension::GetTextHoldout

Plugins/VirtualProduction/Text3D/Source/Text3D/Public/Extensions/Text3DDefaultRenderingExtension.h, строка 84 · prototype

```
bool UText3DDefaultRenderingExtension::GetTextHoldout() const
```

[Разбор связанной реализации](symbols-0911.md#sym-910573)

<a id="sym-911687"></a>

## UText3DDefaultRenderingExtension::OnRenderingOptionsChanged

Plugins/VirtualProduction/Text3D/Source/Text3D/Public/Extensions/Text3DDefaultRenderingExtension.h, строка 87 · prototype

```
void UText3DDefaultRenderingExtension::OnRenderingOptionsChanged()
```

[Разбор связанной реализации](symbols-0911.md#sym-910574)

<a id="sym-911688"></a>

## UText3DDefaultStyleExtension::UText3DDefaultStyleExtension

Plugins/VirtualProduction/Text3D/Source/Text3D/Public/Extensions/Text3DDefaultStyleExtension.h, строка 20 · prototype

```
UText3DDefaultStyleExtension::UText3DDefaultStyleExtension()
```

[Разбор связанной реализации](symbols-0911.md#sym-910575)

<a id="sym-911689"></a>

## UText3DDefaultStyleExtension::SetStyleSet

Plugins/VirtualProduction/Text3D/Source/Text3D/Public/Extensions/Text3DDefaultStyleExtension.h, строка 23 · prototype

```
void UText3DDefaultStyleExtension::SetStyleSet(UText3DStyleSet * InStyleSet)
```

[Разбор связанной реализации](symbols-0911.md#sym-910576)

<a id="sym-911690"></a>

## UText3DDefaultStyleExtension::GetStyleSet

Plugins/VirtualProduction/Text3D/Source/Text3D/Public/Extensions/Text3DDefaultStyleExtension.h, строка 26 · function

```
UText3DStyleSet * UText3DDefaultStyleExtension::GetStyleSet() const
```

AST · строки 26–29

```
28 Возвращает StyleSet
```

<a id="sym-911691"></a>

## UText3DDefaultStyleExtension::PostEditUndo

Plugins/VirtualProduction/Text3D/Source/Text3D/Public/Extensions/Text3DDefaultStyleExtension.h, строка 34 · prototype

```
void UText3DDefaultStyleExtension::PostEditUndo()
```

[Разбор связанной реализации](symbols-0911.md#sym-910577)

<a id="sym-911692"></a>

## UText3DDefaultStyleExtension::PostEditChangeProperty

Plugins/VirtualProduction/Text3D/Source/Text3D/Public/Extensions/Text3DDefaultStyleExtension.h, строка 35 · prototype

```
void UText3DDefaultStyleExtension::PostEditChangeProperty(FPropertyChangedEvent & InPropertyChangedEvent)
```

[Разбор связанной реализации](symbols-0911.md#sym-910578)

<a id="sym-911693"></a>

## UText3DDefaultStyleExtension::GetDefaultStyle

Plugins/VirtualProduction/Text3D/Source/Text3D/Public/Extensions/Text3DDefaultStyleExtension.h, строка 40 · prototype

```
TSharedPtr<FTextBlockStyle> UText3DDefaultStyleExtension::GetDefaultStyle() const
```

[Разбор связанной реализации](symbols-0911.md#sym-910579)

Комментарий исходника

```
~ Begin UText3DStyleExtensionBase
```

<a id="sym-911694"></a>

## UText3DDefaultStyleExtension::GetCustomStyles

Plugins/VirtualProduction/Text3D/Source/Text3D/Public/Extensions/Text3DDefaultStyleExtension.h, строка 41 · prototype

```
TSharedPtr<FSlateStyleSet> UText3DDefaultStyleExtension::GetCustomStyles() const
```

[Разбор связанной реализации](symbols-0911.md#sym-910580)

<a id="sym-911695"></a>

## UText3DDefaultStyleExtension::GetStyle

Plugins/VirtualProduction/Text3D/Source/Text3D/Public/Extensions/Text3DDefaultStyleExtension.h, строка 42 · prototype

```
UText3DStyleBase * UText3DDefaultStyleExtension::GetStyle(FName InStyle) const
```

[Разбор связанной реализации](symbols-0911.md#sym-910581)

<a id="sym-911696"></a>

## UText3DDefaultStyleExtension::PrepareBuild

Plugins/VirtualProduction/Text3D/Source/Text3D/Public/Extensions/Text3DDefaultStyleExtension.h, строка 46 · prototype

```
void UText3DDefaultStyleExtension::PrepareBuild(EText3DRendererFlags InUpdateFlags)
```

[Разбор связанной реализации](symbols-0911.md#sym-910583)

Комментарий исходника

```
~ Begin UText3DExtensionBase
```

<a id="sym-911697"></a>

## UText3DDefaultStyleExtension::PreRendererUpdate

Plugins/VirtualProduction/Text3D/Source/Text3D/Public/Extensions/Text3DDefaultStyleExtension.h, строка 47 · prototype

```
EText3DExtensionResult UText3DDefaultStyleExtension::PreRendererUpdate(const UE::Text3D::Renderer::FUpdateParameters & InParameters)
```

[Разбор связанной реализации](symbols-0911.md#sym-910584)

<a id="sym-911698"></a>

## UText3DDefaultStyleExtension::PostRendererUpdate

Plugins/VirtualProduction/Text3D/Source/Text3D/Public/Extensions/Text3DDefaultStyleExtension.h, строка 48 · prototype

```
EText3DExtensionResult UText3DDefaultStyleExtension::PostRendererUpdate(const UE::Text3D::Renderer::FUpdateParameters & InParameters)
```

[Разбор связанной реализации](symbols-0911.md#sym-910585)

<a id="sym-911699"></a>

## UText3DDefaultStyleExtension::OnStyleSetUpdated

Plugins/VirtualProduction/Text3D/Source/Text3D/Public/Extensions/Text3DDefaultStyleExtension.h, строка 51 · prototype

```
void UText3DDefaultStyleExtension::OnStyleSetUpdated(UText3DStyleSet * InStyleSet)
```

[Разбор связанной реализации](symbols-0911.md#sym-910586)

<a id="sym-911700"></a>

## UText3DDefaultStyleExtension::OnStyleSetChanged

Plugins/VirtualProduction/Text3D/Source/Text3D/Public/Extensions/Text3DDefaultStyleExtension.h, строка 52 · prototype

```
void UText3DDefaultStyleExtension::OnStyleSetChanged()
```

[Разбор связанной реализации](symbols-0911.md#sym-910587)

<a id="sym-911701"></a>

## UText3DDefaultTokenExtension::PostEditUndo

Plugins/VirtualProduction/Text3D/Source/Text3D/Public/Extensions/Text3DDefaultTokenExtension.h, строка 19 · prototype

```
void UText3DDefaultTokenExtension::PostEditUndo()
```

[Разбор связанной реализации](symbols-0911.md#sym-910588)

<a id="sym-911702"></a>

## UText3DDefaultTokenExtension::PostEditChangeProperty

Plugins/VirtualProduction/Text3D/Source/Text3D/Public/Extensions/Text3DDefaultTokenExtension.h, строка 20 · prototype

```
void UText3DDefaultTokenExtension::PostEditChangeProperty(FPropertyChangedEvent & InPropertyChangedEvent)
```

[Разбор связанной реализации](symbols-0911.md#sym-910589)

<a id="sym-911703"></a>

## UText3DDefaultTokenExtension::GetFormattedText

Plugins/VirtualProduction/Text3D/Source/Text3D/Public/Extensions/Text3DDefaultTokenExtension.h, строка 25 · prototype

```
const FText & UText3DDefaultTokenExtension::GetFormattedText() const
```

[Разбор связанной реализации](symbols-0911.md#sym-910590)

Комментарий исходника

```
~ Begin UText3DTokenExtensionBase
```

<a id="sym-911704"></a>

## UText3DDefaultTokenExtension::PrepareBuild

Plugins/VirtualProduction/Text3D/Source/Text3D/Public/Extensions/Text3DDefaultTokenExtension.h, строка 29 · prototype

```
void UText3DDefaultTokenExtension::PrepareBuild(EText3DRendererFlags InUpdateFlags)
```

[Разбор связанной реализации](symbols-0911.md#sym-910591)

Комментарий исходника

```
~ Begin UText3DExtensionBase
```

<a id="sym-911705"></a>

## UText3DDefaultTokenExtension::PreRendererUpdate

Plugins/VirtualProduction/Text3D/Source/Text3D/Public/Extensions/Text3DDefaultTokenExtension.h, строка 30 · prototype

```
EText3DExtensionResult UText3DDefaultTokenExtension::PreRendererUpdate(const UE::Text3D::Renderer::FUpdateParameters & InParameters)
```

[Разбор связанной реализации](symbols-0911.md#sym-910592)

<a id="sym-911706"></a>

## UText3DDefaultTokenExtension::PostRendererUpdate

Plugins/VirtualProduction/Text3D/Source/Text3D/Public/Extensions/Text3DDefaultTokenExtension.h, строка 31 · prototype

```
EText3DExtensionResult UText3DDefaultTokenExtension::PostRendererUpdate(const UE::Text3D::Renderer::FUpdateParameters & InParameters)
```

[Разбор связанной реализации](symbols-0911.md#sym-910593)

<a id="sym-911707"></a>

## FText3DRange::FText3DRange

Plugins/VirtualProduction/Text3D/Source/Text3D/Public/Extensions/Text3DEffectExtensionBase.h, строка 13 · prototype

```
FText3DRange::FText3DRange()
```

Явное объявление · строки 13–13

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-911708"></a>

## FText3DRange::FText3DRange

Plugins/VirtualProduction/Text3D/Source/Text3D/Public/Extensions/Text3DEffectExtensionBase.h, строка 14 · function

```
FText3DRange::FText3DRange(uint16 InStartIndex,uint16 InCount)
```

AST · строки 14–18

```
15 Инициализирует — : StartIndex(InStartIndex) , Count(InCount)
17 Пустое тело функции.
```

<a id="sym-911709"></a>

## FText3DRange::IsUnbound

Plugins/VirtualProduction/Text3D/Source/Text3D/Public/Extensions/Text3DEffectExtensionBase.h, строка 20 · function

```
bool FText3DRange::IsUnbound() const
```

AST · строки 20–23

```
22 Возвращает IsStartUnbound() && IsEndUnbound()
```

<a id="sym-911710"></a>

## FText3DRange::IsEndUnbound

Plugins/VirtualProduction/Text3D/Source/Text3D/Public/Extensions/Text3DEffectExtensionBase.h, строка 25 · function

```
bool FText3DRange::IsEndUnbound() const
```

Результат определяет оператор == для левого операнда Count и правого операнда Unbound.

AST · строки 25–28

```
27 Возвращает Count == Unbound
```

<a id="sym-911711"></a>

## FText3DRange::IsStartUnbound

Plugins/VirtualProduction/Text3D/Source/Text3D/Public/Extensions/Text3DEffectExtensionBase.h, строка 30 · function

```
bool FText3DRange::IsStartUnbound() const
```

Результат определяет оператор == для левого операнда StartIndex и правого операнда Unbound.

AST · строки 30–33

```
32 Возвращает StartIndex == Unbound
```

<a id="sym-911712"></a>

## FText3DRange::IsInRange

Plugins/VirtualProduction/Text3D/Source/Text3D/Public/Extensions/Text3DEffectExtensionBase.h, строка 35 · function

```
bool FText3DRange::IsInRange(uint16 InIndex) const
```

AST · строки 35–41

```
37 Возвращает IsUnbound() || (IsStartUnbound() && InIndex < Count) || (IsEndUnbound() && InIndex >= StartIndex) || (InIndex >= StartIndex && InIndex <= (StartIndex + Count))
```

<a id="sym-911713"></a>

## UText3DEffectExtensionBase::UText3DEffectExtensionBase

Plugins/VirtualProduction/Text3D/Source/Text3D/Public/Extensions/Text3DEffectExtensionBase.h, строка 54 · function

```
UText3DEffectExtensionBase::UText3DEffectExtensionBase()
```

AST · строки 54–56

```
55 Инициализирует — : UText3DExtensionBase()
56 Пустое тело функции.
```

<a id="sym-911714"></a>

## UText3DEffectExtensionBase::UText3DEffectExtensionBase

Plugins/VirtualProduction/Text3D/Source/Text3D/Public/Extensions/Text3DEffectExtensionBase.h, строка 58 · function

```
UText3DEffectExtensionBase::UText3DEffectExtensionBase(uint16 InPriority)
```

AST · строки 58–60

```
59 Инициализирует — : UText3DExtensionBase(InPriority)
60 Пустое тело функции.
```

<a id="sym-911715"></a>

## UText3DEffectExtensionBase::PreRendererUpdate

Plugins/VirtualProduction/Text3D/Source/Text3D/Public/Extensions/Text3DEffectExtensionBase.h, строка 64 · prototype

```
EText3DExtensionResult UText3DEffectExtensionBase::PreRendererUpdate(const UE::Text3D::Renderer::FUpdateParameters & InParameters)
```

[Разбор связанной реализации](symbols-0911.md#sym-910594)

Комментарий исходника

```
~ Begin UText3DExtensionBase
```

<a id="sym-911716"></a>

## UText3DEffectExtensionBase::PostRendererUpdate

Plugins/VirtualProduction/Text3D/Source/Text3D/Public/Extensions/Text3DEffectExtensionBase.h, строка 65 · prototype

```
EText3DExtensionResult UText3DEffectExtensionBase::PostRendererUpdate(const UE::Text3D::Renderer::FUpdateParameters & InParameters)
```

[Разбор связанной реализации](symbols-0911.md#sym-910595)

<a id="sym-911717"></a>

## UText3DEffectExtensionBase::GetTargetRange

Plugins/VirtualProduction/Text3D/Source/Text3D/Public/Extensions/Text3DEffectExtensionBase.h, строка 68 · function

```
FText3DRange UText3DEffectExtensionBase::GetTargetRange() const
```

Возвращает результат FText3DRange без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 68–71

```
70 Возвращает FText3DRange()
```

<a id="sym-911718"></a>

## UText3DEffectExtensionBase::ApplyEffect

Plugins/VirtualProduction/Text3D/Source/Text3D/Public/Extensions/Text3DEffectExtensionBase.h, строка 73 · function

```
void UText3DEffectExtensionBase::ApplyEffect(uint32 InCharacterIndex,uint32 InCharacterCount)
```

AST · строки 73–75

```
74 Пустое тело функции.
```

<a id="sym-911719"></a>

## UText3DExtensionBase::UText3DExtensionBase

Plugins/VirtualProduction/Text3D/Source/Text3D/Public/Extensions/Text3DExtensionBase.h, строка 31 · function

```
UText3DExtensionBase::UText3DExtensionBase()
```

AST · строки 31–33

```
32 Инициализирует — : UText3DExtensionBase(0)
33 Пустое тело функции.
```

<a id="sym-911720"></a>

## UText3DExtensionBase::UText3DExtensionBase

Plugins/VirtualProduction/Text3D/Source/Text3D/Public/Extensions/Text3DExtensionBase.h, строка 35 · function

```
UText3DExtensionBase::UText3DExtensionBase(uint16 InPriority)
```

AST · строки 35–37

```
36 Инициализирует — : UpdatePriority(InPriority)
37 Пустое тело функции.
```

<a id="sym-911721"></a>

## UText3DExtensionBase::PrepareBuild

Plugins/VirtualProduction/Text3D/Source/Text3D/Public/Extensions/Text3DExtensionBase.h, строка 40 · function

```
void UText3DExtensionBase::PrepareBuild(EText3DRendererFlags InUpdateFlags)
```

AST · строки 40–42

```
41 Пустое тело функции.
```

<a id="sym-911722"></a>

## UText3DExtensionBase::PreRendererUpdate

Plugins/VirtualProduction/Text3D/Source/Text3D/Public/Extensions/Text3DExtensionBase.h, строка 45 · function

```
EText3DExtensionResult UText3DExtensionBase::PreRendererUpdate(const UE::Text3D::Renderer::FUpdateParameters & InParameters)
```

AST · строки 45–48

```
47 Возвращает EText3DExtensionResult::Finished
```

<a id="sym-911723"></a>

## UText3DExtensionBase::PostRendererUpdate

Plugins/VirtualProduction/Text3D/Source/Text3D/Public/Extensions/Text3DExtensionBase.h, строка 51 · function

```
EText3DExtensionResult UText3DExtensionBase::PostRendererUpdate(const UE::Text3D::Renderer::FUpdateParameters & InParameters)
```

AST · строки 51–54

```
53 Возвращает EText3DExtensionResult::Finished
```

<a id="sym-911724"></a>

## UText3DExtensionBase::GetUpdatePriority

Plugins/VirtualProduction/Text3D/Source/Text3D/Public/Extensions/Text3DExtensionBase.h, строка 57 · function

```
uint16 UText3DExtensionBase::GetUpdatePriority() const
```

AST · строки 57–60

```
59 Возвращает UpdatePriority
```

<a id="sym-911725"></a>

## UText3DExtensionBase::GetText3DComponent

Plugins/VirtualProduction/Text3D/Source/Text3D/Public/Extensions/Text3DExtensionBase.h, строка 62 · prototype

```
UText3DComponent * UText3DExtensionBase::GetText3DComponent() const
```

[Разбор связанной реализации](symbols-0911.md#sym-910597)

<a id="sym-911726"></a>

## UText3DExtensionBase::RequestUpdate

Plugins/VirtualProduction/Text3D/Source/Text3D/Public/Extensions/Text3DExtensionBase.h, строка 65 · prototype

```
void UText3DExtensionBase::RequestUpdate(EText3DRendererFlags InFlags,bool bInImmediateUpdate=false) const
```

[Разбор связанной реализации](symbols-0911.md#sym-910596)

<a id="sym-911727"></a>

## UText3DGeometryExtensionBase::UText3DGeometryExtensionBase

Plugins/VirtualProduction/Text3D/Source/Text3D/Public/Extensions/Text3DGeometryExtensionBase.h, строка 23 · function

```
UText3DGeometryExtensionBase::UText3DGeometryExtensionBase()
```

AST · строки 23–25

```
24 Инициализирует — : UText3DExtensionBase(UE::Text3D::Priority::Geometry)
25 Пустое тело функции.
```

<a id="sym-911728"></a>

## UText3DGeometryExtensionBase::FindOrLoadGlyphMesh

Plugins/VirtualProduction/Text3D/Source/Text3D/Public/Extensions/Text3DGeometryExtensionBase.h, строка 29 · function

```
const FText3DCachedMesh * UText3DGeometryExtensionBase::FindOrLoadGlyphMesh(UText3DCharacterBase * InCharacter) const
```

Возвращает пустой указатель при каждом вызове этой реализации.

AST · строки 29–32

```
31 Возвращает nullptr
```

<a id="sym-911729"></a>

## UText3DGeometryExtensionBase::GetGlyphHAlignment

Plugins/VirtualProduction/Text3D/Source/Text3D/Public/Extensions/Text3DGeometryExtensionBase.h, строка 34 · function

```
EText3DHorizontalTextAlignment UText3DGeometryExtensionBase::GetGlyphHAlignment() const
```

AST · строки 34–37

```
36 Возвращает EText3DHorizontalTextAlignment::Left
```

<a id="sym-911730"></a>

## UText3DGeometryExtensionBase::GetGlyphVAlignment

Plugins/VirtualProduction/Text3D/Source/Text3D/Public/Extensions/Text3DGeometryExtensionBase.h, строка 39 · function

```
EText3DVerticalTextAlignment UText3DGeometryExtensionBase::GetGlyphVAlignment() const
```

AST · строки 39–42

```
41 Возвращает EText3DVerticalTextAlignment::Bottom
```

<a id="sym-911731"></a>

## UText3DGeometryExtensionBase::GetGlyphCollisionEnabled

Plugins/VirtualProduction/Text3D/Source/Text3D/Public/Extensions/Text3DGeometryExtensionBase.h, строка 44 · function

```
ECollisionEnabled::Type UText3DGeometryExtensionBase::GetGlyphCollisionEnabled() const
```

AST · строки 44–47

```
46 Возвращает ECollisionEnabled::QueryAndPhysics
```

<a id="sym-911732"></a>

## UText3DGeometryExtensionBase::GetGlyphMeshParameters

Plugins/VirtualProduction/Text3D/Source/Text3D/Public/Extensions/Text3DGeometryExtensionBase.h, строка 49 · function

```
const FGlyphMeshParameters * UText3DGeometryExtensionBase::GetGlyphMeshParameters() const
```

Возвращает пустой указатель при каждом вызове этой реализации.

AST · строки 49–52

```
51 Возвращает nullptr
```

<a id="sym-911733"></a>

## UText3DLayoutEffectBase::UText3DLayoutEffectBase

Plugins/VirtualProduction/Text3D/Source/Text3D/Public/Extensions/Text3DLayoutEffectBase.h, строка 15 · function

```
UText3DLayoutEffectBase::UText3DLayoutEffectBase()
```

AST · строки 15–17

```
16 Инициализирует — : UText3DEffectExtensionBase(UE::Text3D::Priority::Effect)
17 Пустое тело функции.
```

<a id="sym-911734"></a>

## UText3DLayoutExtensionBase::UText3DLayoutExtensionBase

Plugins/VirtualProduction/Text3D/Source/Text3D/Public/Extensions/Text3DLayoutExtensionBase.h, строка 18 · function

```
UText3DLayoutExtensionBase::UText3DLayoutExtensionBase()
```

AST · строки 18–20

```
19 Инициализирует — : UText3DExtensionBase(UE::Text3D::Priority::Layout)
20 Пустое тело функции.
```

<a id="sym-911735"></a>

## UText3DLayoutExtensionBase::GetTextHeight

Plugins/VirtualProduction/Text3D/Source/Text3D/Public/Extensions/Text3DLayoutExtensionBase.h, строка 22 · function

```
float UText3DLayoutExtensionBase::GetTextHeight() const
```

AST · строки 22–25

```
24 Возвращает 0.f
```

<a id="sym-911736"></a>

## UText3DLayoutExtensionBase::GetTextScale

Plugins/VirtualProduction/Text3D/Source/Text3D/Public/Extensions/Text3DLayoutExtensionBase.h, строка 27 · function

```
FVector UText3DLayoutExtensionBase::GetTextScale() const
```

AST · строки 27–30

```
29 Возвращает FVector::OneVector
```

<a id="sym-911737"></a>

## UText3DLayoutExtensionBase::GetLineLocation

Plugins/VirtualProduction/Text3D/Source/Text3D/Public/Extensions/Text3DLayoutExtensionBase.h, строка 32 · function

```
FVector UText3DLayoutExtensionBase::GetLineLocation(int32 LineIndex) const
```

AST · строки 32–35

```
34 Возвращает FVector::ZeroVector
```

<a id="sym-911738"></a>

## UText3DLayoutTransformEffect::SetLocationEnabled

Plugins/VirtualProduction/Text3D/Source/Text3D/Public/Extensions/Text3DLayoutTransformEffect.h, строка 19 · prototype

```
void UText3DLayoutTransformEffect::SetLocationEnabled(bool bEnabled)
```

[Разбор связанной реализации](symbols-0911.md#sym-910598)

<a id="sym-911739"></a>

## UText3DLayoutTransformEffect::GetLocationEnabled

Plugins/VirtualProduction/Text3D/Source/Text3D/Public/Extensions/Text3DLayoutTransformEffect.h, строка 21 · function

```
bool UText3DLayoutTransformEffect::GetLocationEnabled() const
```

AST · строки 21–24

```
23 Возвращает bLocationEnabled
```

<a id="sym-911740"></a>

## UText3DLayoutTransformEffect::SetLocationProgress

Plugins/VirtualProduction/Text3D/Source/Text3D/Public/Extensions/Text3DLayoutTransformEffect.h, строка 27 · prototype

```
void UText3DLayoutTransformEffect::SetLocationProgress(float Progress)
```

[Разбор связанной реализации](symbols-0911.md#sym-910599)

<a id="sym-911741"></a>

## UText3DLayoutTransformEffect::GetLocationProgress

Plugins/VirtualProduction/Text3D/Source/Text3D/Public/Extensions/Text3DLayoutTransformEffect.h, строка 29 · function

```
float UText3DLayoutTransformEffect::GetLocationProgress() const
```

AST · строки 29–32

```
31 Возвращает LocationProgress
```

<a id="sym-911742"></a>

## UText3DLayoutTransformEffect::SetLocationOrder

Plugins/VirtualProduction/Text3D/Source/Text3D/Public/Extensions/Text3DLayoutTransformEffect.h, строка 35 · prototype

```
void UText3DLayoutTransformEffect::SetLocationOrder(EText3DCharacterEffectOrder Order)
```

[Разбор связанной реализации](symbols-0911.md#sym-910600)

<a id="sym-911743"></a>

## UText3DLayoutTransformEffect::GetLocationOrder

Plugins/VirtualProduction/Text3D/Source/Text3D/Public/Extensions/Text3DLayoutTransformEffect.h, строка 37 · function

```
EText3DCharacterEffectOrder UText3DLayoutTransformEffect::GetLocationOrder() const
```

AST · строки 37–40

```
39 Возвращает LocationOrder
```

<a id="sym-911744"></a>

## UText3DLayoutTransformEffect::SetLocationBegin

Plugins/VirtualProduction/Text3D/Source/Text3D/Public/Extensions/Text3DLayoutTransformEffect.h, строка 43 · prototype

```
void UText3DLayoutTransformEffect::SetLocationBegin(const FVector & InBegin)
```

[Разбор связанной реализации](symbols-0911.md#sym-910601)

<a id="sym-911745"></a>

## UText3DLayoutTransformEffect::GetLocationBegin

Plugins/VirtualProduction/Text3D/Source/Text3D/Public/Extensions/Text3DLayoutTransformEffect.h, строка 45 · function

```
FVector UText3DLayoutTransformEffect::GetLocationBegin() const
```

AST · строки 45–48

```
47 Возвращает LocationBegin
```

<a id="sym-911746"></a>

## UText3DLayoutTransformEffect::SetLocationEnd

Plugins/VirtualProduction/Text3D/Source/Text3D/Public/Extensions/Text3DLayoutTransformEffect.h, строка 51 · prototype

```
void UText3DLayoutTransformEffect::SetLocationEnd(const FVector & InEnd)
```

[Разбор связанной реализации](symbols-0911.md#sym-910602)

<a id="sym-911747"></a>

## UText3DLayoutTransformEffect::GetLocationEnd

Plugins/VirtualProduction/Text3D/Source/Text3D/Public/Extensions/Text3DLayoutTransformEffect.h, строка 53 · function

```
FVector UText3DLayoutTransformEffect::GetLocationEnd() const
```

AST · строки 53–56

```
55 Возвращает LocationEnd
```

<a id="sym-911748"></a>

## UText3DLayoutTransformEffect::SetLocationEaseCurve

Plugins/VirtualProduction/Text3D/Source/Text3D/Public/Extensions/Text3DLayoutTransformEffect.h, строка 59 · prototype

```
void UText3DLayoutTransformEffect::SetLocationEaseCurve(UCurveFloat * InEaseCurve)
```

[Разбор связанной реализации](symbols-0911.md#sym-910603)

<a id="sym-911749"></a>

## UText3DLayoutTransformEffect::GetLocationEaseCurve

Plugins/VirtualProduction/Text3D/Source/Text3D/Public/Extensions/Text3DLayoutTransformEffect.h, строка 61 · function

```
UCurveFloat * UText3DLayoutTransformEffect::GetLocationEaseCurve() const
```

AST · строки 61–64

```
63 Возвращает LocationEaseCurve
```

<a id="sym-911750"></a>

## UText3DLayoutTransformEffect::SetLocationStagger

Plugins/VirtualProduction/Text3D/Source/Text3D/Public/Extensions/Text3DLayoutTransformEffect.h, строка 67 · prototype

```
void UText3DLayoutTransformEffect::SetLocationStagger(bool bInStagger)
```

[Разбор связанной реализации](symbols-0911.md#sym-910604)

<a id="sym-911751"></a>

## UText3DLayoutTransformEffect::GetLocationStagger

Plugins/VirtualProduction/Text3D/Source/Text3D/Public/Extensions/Text3DLayoutTransformEffect.h, строка 69 · function

```
bool UText3DLayoutTransformEffect::GetLocationStagger() const
```

AST · строки 69–72

```
71 Возвращает bLocationStagger
```

<a id="sym-911752"></a>

## UText3DLayoutTransformEffect::SetRotationEnabled

Plugins/VirtualProduction/Text3D/Source/Text3D/Public/Extensions/Text3DLayoutTransformEffect.h, строка 75 · prototype

```
void UText3DLayoutTransformEffect::SetRotationEnabled(bool bEnabled)
```

[Разбор связанной реализации](symbols-0911.md#sym-910612)

<a id="sym-911753"></a>

## UText3DLayoutTransformEffect::GetRotationEnabled

Plugins/VirtualProduction/Text3D/Source/Text3D/Public/Extensions/Text3DLayoutTransformEffect.h, строка 77 · function

```
bool UText3DLayoutTransformEffect::GetRotationEnabled() const
```

AST · строки 77–80

```
79 Возвращает bRotationEnabled
```

<a id="sym-911754"></a>

## UText3DLayoutTransformEffect::SetRotationProgress

Plugins/VirtualProduction/Text3D/Source/Text3D/Public/Extensions/Text3DLayoutTransformEffect.h, строка 83 · prototype

```
void UText3DLayoutTransformEffect::SetRotationProgress(float Progress)
```

[Разбор связанной реализации](symbols-0911.md#sym-910613)

<a id="sym-911755"></a>

## UText3DLayoutTransformEffect::GetRotationProgress

Plugins/VirtualProduction/Text3D/Source/Text3D/Public/Extensions/Text3DLayoutTransformEffect.h, строка 85 · function

```
float UText3DLayoutTransformEffect::GetRotationProgress() const
```

AST · строки 85–88

```
87 Возвращает RotationProgress
```

<a id="sym-911756"></a>

## UText3DLayoutTransformEffect::SetRotationOrder

Plugins/VirtualProduction/Text3D/Source/Text3D/Public/Extensions/Text3DLayoutTransformEffect.h, строка 91 · prototype

```
void UText3DLayoutTransformEffect::SetRotationOrder(EText3DCharacterEffectOrder Order)
```

[Разбор связанной реализации](symbols-0911.md#sym-910614)

<a id="sym-911757"></a>

## UText3DLayoutTransformEffect::GetRotationOrder

Plugins/VirtualProduction/Text3D/Source/Text3D/Public/Extensions/Text3DLayoutTransformEffect.h, строка 93 · function

```
EText3DCharacterEffectOrder UText3DLayoutTransformEffect::GetRotationOrder() const
```

AST · строки 93–96

```
95 Возвращает RotationOrder
```

<a id="sym-911758"></a>

## UText3DLayoutTransformEffect::SetRotationBegin

Plugins/VirtualProduction/Text3D/Source/Text3D/Public/Extensions/Text3DLayoutTransformEffect.h, строка 99 · prototype

```
void UText3DLayoutTransformEffect::SetRotationBegin(const FRotator & Value)
```

[Разбор связанной реализации](symbols-0911.md#sym-910615)

<a id="sym-911759"></a>

## UText3DLayoutTransformEffect::GetRotationBegin

Plugins/VirtualProduction/Text3D/Source/Text3D/Public/Extensions/Text3DLayoutTransformEffect.h, строка 101 · function

```
FRotator UText3DLayoutTransformEffect::GetRotationBegin() const
```

AST · строки 101–104

```
103 Возвращает RotationBegin
```

<a id="sym-911760"></a>

## UText3DLayoutTransformEffect::SetRotationEnd

Plugins/VirtualProduction/Text3D/Source/Text3D/Public/Extensions/Text3DLayoutTransformEffect.h, строка 107 · prototype

```
void UText3DLayoutTransformEffect::SetRotationEnd(const FRotator & Value)
```

[Разбор связанной реализации](symbols-0911.md#sym-910616)

<a id="sym-911761"></a>

## UText3DLayoutTransformEffect::GetRotationEnd

Plugins/VirtualProduction/Text3D/Source/Text3D/Public/Extensions/Text3DLayoutTransformEffect.h, строка 109 · function

```
FRotator UText3DLayoutTransformEffect::GetRotationEnd() const
```

AST · строки 109–112

```
111 Возвращает RotationEnd
```

<a id="sym-911762"></a>

## UText3DLayoutTransformEffect::SetRotationEaseCurve

Plugins/VirtualProduction/Text3D/Source/Text3D/Public/Extensions/Text3DLayoutTransformEffect.h, строка 115 · prototype

```
void UText3DLayoutTransformEffect::SetRotationEaseCurve(UCurveFloat * InEaseCurve)
```

[Разбор связанной реализации](symbols-0911.md#sym-910617)

<a id="sym-911763"></a>

## UText3DLayoutTransformEffect::GetRotationEaseCurve

Plugins/VirtualProduction/Text3D/Source/Text3D/Public/Extensions/Text3DLayoutTransformEffect.h, строка 117 · function

```
UCurveFloat * UText3DLayoutTransformEffect::GetRotationEaseCurve() const
```

AST · строки 117–120

```
119 Возвращает RotationEaseCurve
```

<a id="sym-911764"></a>

## UText3DLayoutTransformEffect::SetRotationStagger

Plugins/VirtualProduction/Text3D/Source/Text3D/Public/Extensions/Text3DLayoutTransformEffect.h, строка 123 · prototype

```
void UText3DLayoutTransformEffect::SetRotationStagger(bool bInStagger)
```

[Разбор связанной реализации](symbols-0911.md#sym-910618)

<a id="sym-911765"></a>

## UText3DLayoutTransformEffect::GetRotationStagger

Plugins/VirtualProduction/Text3D/Source/Text3D/Public/Extensions/Text3DLayoutTransformEffect.h, строка 125 · function

```
bool UText3DLayoutTransformEffect::GetRotationStagger() const
```

AST · строки 125–128

```
127 Возвращает bRotationStagger
```

<a id="sym-911766"></a>

## UText3DLayoutTransformEffect::SetScaleEnabled

Plugins/VirtualProduction/Text3D/Source/Text3D/Public/Extensions/Text3DLayoutTransformEffect.h, строка 131 · prototype

```
void UText3DLayoutTransformEffect::SetScaleEnabled(bool bEnabled)
```

[Разбор связанной реализации](symbols-0911.md#sym-910605)

<a id="sym-911767"></a>

## UText3DLayoutTransformEffect::GetScaleEnabled

Plugins/VirtualProduction/Text3D/Source/Text3D/Public/Extensions/Text3DLayoutTransformEffect.h, строка 133 · function

```
bool UText3DLayoutTransformEffect::GetScaleEnabled() const
```

AST · строки 133–136

```
135 Возвращает bScaleEnabled
```

<a id="sym-911768"></a>

## UText3DLayoutTransformEffect::SetScaleProgress

Plugins/VirtualProduction/Text3D/Source/Text3D/Public/Extensions/Text3DLayoutTransformEffect.h, строка 139 · prototype

```
void UText3DLayoutTransformEffect::SetScaleProgress(float Progress)
```

[Разбор связанной реализации](symbols-0911.md#sym-910606)

<a id="sym-911769"></a>

## UText3DLayoutTransformEffect::GetScaleProgress

Plugins/VirtualProduction/Text3D/Source/Text3D/Public/Extensions/Text3DLayoutTransformEffect.h, строка 141 · function

```
float UText3DLayoutTransformEffect::GetScaleProgress() const
```

AST · строки 141–144

```
143 Возвращает ScaleProgress
```

<a id="sym-911770"></a>

## UText3DLayoutTransformEffect::SetScaleOrder

Plugins/VirtualProduction/Text3D/Source/Text3D/Public/Extensions/Text3DLayoutTransformEffect.h, строка 147 · prototype

```
void UText3DLayoutTransformEffect::SetScaleOrder(EText3DCharacterEffectOrder Order)
```

[Разбор связанной реализации](symbols-0911.md#sym-910607)

<a id="sym-911771"></a>

## UText3DLayoutTransformEffect::GetScaleOrder

Plugins/VirtualProduction/Text3D/Source/Text3D/Public/Extensions/Text3DLayoutTransformEffect.h, строка 149 · function

```
EText3DCharacterEffectOrder UText3DLayoutTransformEffect::GetScaleOrder() const
```

AST · строки 149–152

```
151 Возвращает ScaleOrder
```

<a id="sym-911772"></a>

## UText3DLayoutTransformEffect::SetScaleBegin

Plugins/VirtualProduction/Text3D/Source/Text3D/Public/Extensions/Text3DLayoutTransformEffect.h, строка 155 · prototype

```
void UText3DLayoutTransformEffect::SetScaleBegin(const FVector & Value)
```

[Разбор связанной реализации](symbols-0911.md#sym-910608)

<a id="sym-911773"></a>

## UText3DLayoutTransformEffect::GetScaleBegin

Plugins/VirtualProduction/Text3D/Source/Text3D/Public/Extensions/Text3DLayoutTransformEffect.h, строка 157 · function

```
FVector UText3DLayoutTransformEffect::GetScaleBegin() const
```

AST · строки 157–160

```
159 Возвращает ScaleBegin
```

<a id="sym-911774"></a>

## UText3DLayoutTransformEffect::SetScaleEnd

Plugins/VirtualProduction/Text3D/Source/Text3D/Public/Extensions/Text3DLayoutTransformEffect.h, строка 163 · prototype

```
void UText3DLayoutTransformEffect::SetScaleEnd(const FVector & Value)
```

[Разбор связанной реализации](symbols-0911.md#sym-910609)

<a id="sym-911775"></a>

## UText3DLayoutTransformEffect::GetScaleEnd

Plugins/VirtualProduction/Text3D/Source/Text3D/Public/Extensions/Text3DLayoutTransformEffect.h, строка 165 · function

```
FVector UText3DLayoutTransformEffect::GetScaleEnd() const
```

AST · строки 165–168

```
167 Возвращает ScaleEnd
```

<a id="sym-911776"></a>

## UText3DLayoutTransformEffect::SetScaleEaseCurve

Plugins/VirtualProduction/Text3D/Source/Text3D/Public/Extensions/Text3DLayoutTransformEffect.h, строка 171 · prototype

```
void UText3DLayoutTransformEffect::SetScaleEaseCurve(UCurveFloat * InEaseCurve)
```

[Разбор связанной реализации](symbols-0911.md#sym-910610)

<a id="sym-911777"></a>

## UText3DLayoutTransformEffect::GetScaleEaseCurve

Plugins/VirtualProduction/Text3D/Source/Text3D/Public/Extensions/Text3DLayoutTransformEffect.h, строка 173 · function

```
UCurveFloat * UText3DLayoutTransformEffect::GetScaleEaseCurve() const
```

AST · строки 173–176

```
175 Возвращает ScaleEaseCurve
```

<a id="sym-911778"></a>

## UText3DLayoutTransformEffect::SetScaleStagger

Plugins/VirtualProduction/Text3D/Source/Text3D/Public/Extensions/Text3DLayoutTransformEffect.h, строка 179 · prototype

```
void UText3DLayoutTransformEffect::SetScaleStagger(bool bInStagger)
```

[Разбор связанной реализации](symbols-0911.md#sym-910611)

<a id="sym-911779"></a>

## UText3DLayoutTransformEffect::GetScaleStagger

Plugins/VirtualProduction/Text3D/Source/Text3D/Public/Extensions/Text3DLayoutTransformEffect.h, строка 181 · function

```
bool UText3DLayoutTransformEffect::GetScaleStagger() const
```

AST · строки 181–184

```
183 Возвращает bScaleStagger
```

<a id="sym-911780"></a>

## UText3DLayoutTransformEffect::UText3DLayoutTransformEffect

Plugins/VirtualProduction/Text3D/Source/Text3D/Public/Extensions/Text3DLayoutTransformEffect.h, строка 187 · prototype

```
UText3DLayoutTransformEffect::UText3DLayoutTransformEffect()
```

[Разбор связанной реализации](symbols-0911.md#sym-910619)

<a id="sym-911781"></a>

## UText3DLayoutTransformEffect::PostEditUndo

Plugins/VirtualProduction/Text3D/Source/Text3D/Public/Extensions/Text3DLayoutTransformEffect.h, строка 191 · prototype

```
void UText3DLayoutTransformEffect::PostEditUndo()
```

[Разбор связанной реализации](symbols-0911.md#sym-910620)

<a id="sym-911782"></a>

## UText3DLayoutTransformEffect::PostEditChangeProperty

Plugins/VirtualProduction/Text3D/Source/Text3D/Public/Extensions/Text3DLayoutTransformEffect.h, строка 192 · prototype

```
void UText3DLayoutTransformEffect::PostEditChangeProperty(FPropertyChangedEvent & InEvent)
```

[Разбор связанной реализации](symbols-0911.md#sym-910621)

<a id="sym-911783"></a>

## UText3DLayoutTransformEffect::ApplyEffect

Plugins/VirtualProduction/Text3D/Source/Text3D/Public/Extensions/Text3DLayoutTransformEffect.h, строка 197 · prototype

```
void UText3DLayoutTransformEffect::ApplyEffect(uint32 InGlyphIndex,uint32 InGlyphCount)
```

[Разбор связанной реализации](symbols-0911.md#sym-910623)

Комментарий исходника

```
~ Begin UText3DTransformExtensionBase
```

<a id="sym-911784"></a>

## UText3DLayoutTransformEffect::OnTransformOptionsChanged

Plugins/VirtualProduction/Text3D/Source/Text3D/Public/Extensions/Text3DLayoutTransformEffect.h, строка 200 · prototype

```
void UText3DLayoutTransformEffect::OnTransformOptionsChanged()
```

[Разбор связанной реализации](symbols-0911.md#sym-910622)

<a id="sym-911785"></a>

## UText3DLayoutTransformEffect::GetEffectPosition

Plugins/VirtualProduction/Text3D/Source/Text3D/Public/Extensions/Text3DLayoutTransformEffect.h, строка 202 · prototype

```
int32 UText3DLayoutTransformEffect::GetEffectPosition(int32 Index,int32 Total,EText3DCharacterEffectOrder Order) const
```

[Разбор связанной реализации](symbols-0911.md#sym-910624)

<a id="sym-911786"></a>

## UText3DLayoutTransformEffect::CalculateEffect

Plugins/VirtualProduction/Text3D/Source/Text3D/Public/Extensions/Text3DLayoutTransformEffect.h, строка 203 · prototype

```
float UText3DLayoutTransformEffect::CalculateEffect(int32 InIndex,int32 InTotal,EText3DCharacterEffectOrder InOrder,float InProgress,const UCurveFloat * InEaseCurve,bool bInStagger) const
```

[Разбор связанной реализации](symbols-0911.md#sym-910625)

<a id="sym-911787"></a>

## UText3DMaterialExtensionBase::UText3DMaterialExtensionBase

Plugins/VirtualProduction/Text3D/Source/Text3D/Public/Extensions/Text3DMaterialExtensionBase.h, строка 18 · function

```
UText3DMaterialExtensionBase::UText3DMaterialExtensionBase()
```

AST · строки 18–20

```
19 Инициализирует — : UText3DExtensionBase(UE::Text3D::Priority::Material)
20 Пустое тело функции.
```

<a id="sym-911788"></a>

## UText3DMaterialExtensionBase::SetMaterial

Plugins/VirtualProduction/Text3D/Source/Text3D/Public/Extensions/Text3DMaterialExtensionBase.h, строка 24 · function

```
void UText3DMaterialExtensionBase::SetMaterial(EText3DGroupType InGroup,UMaterialInterface * InMaterial)
```

AST · строки 24–29

```
26 Объявляет — UE::Text3D::Material::FMaterialParameters Parameters;
27 Записывает в Parameters.Group значение InGroup
28 Вызывает SetMaterial(Parameters, InMaterial)
```

<a id="sym-911789"></a>

## UText3DMaterialExtensionBase::GetMaterial

Plugins/VirtualProduction/Text3D/Source/Text3D/Public/Extensions/Text3DMaterialExtensionBase.h, строка 33 · function

```
UMaterialInterface * UText3DMaterialExtensionBase::GetMaterial(EText3DGroupType InGroup) const
```

AST · строки 33–38

```
35 Объявляет — UE::Text3D::Material::FMaterialParameters Parameters;
36 Записывает в Parameters.Group значение InGroup
37 Возвращает GetMaterial(Parameters)
```

<a id="sym-911790"></a>

## UText3DMaterialExtensionBase::SetMaterial

Plugins/VirtualProduction/Text3D/Source/Text3D/Public/Extensions/Text3DMaterialExtensionBase.h, строка 41 · function

```
void UText3DMaterialExtensionBase::SetMaterial(const UE::Text3D::Material::FMaterialParameters & InParameters,UMaterialInterface * InMaterial)
```

AST · строки 41–44

```
42 Пустое тело функции.
```

<a id="sym-911791"></a>

## UText3DMaterialExtensionBase::GetMaterial

Plugins/VirtualProduction/Text3D/Source/Text3D/Public/Extensions/Text3DMaterialExtensionBase.h, строка 47 · function

```
UMaterialInterface * UText3DMaterialExtensionBase::GetMaterial(const UE::Text3D::Material::FMaterialParameters & InParameters) const
```

Возвращает пустой указатель при каждом вызове этой реализации.

AST · строки 47–50

```
49 Возвращает nullptr
```

<a id="sym-911792"></a>

## UText3DMaterialExtensionBase::RegisterMaterialOverride

Plugins/VirtualProduction/Text3D/Source/Text3D/Public/Extensions/Text3DMaterialExtensionBase.h, строка 53 · function

```
void UText3DMaterialExtensionBase::RegisterMaterialOverride(FName InTag)
```

AST · строки 53–55

```
54 Пустое тело функции.
```

<a id="sym-911793"></a>

## UText3DMaterialExtensionBase::UnregisterMaterialOverride

Plugins/VirtualProduction/Text3D/Source/Text3D/Public/Extensions/Text3DMaterialExtensionBase.h, строка 58 · function

```
void UText3DMaterialExtensionBase::UnregisterMaterialOverride(FName InTag)
```

AST · строки 58–60

```
59 Пустое тело функции.
```

<a id="sym-911794"></a>

## UText3DMaterialExtensionBase::ForEachMaterial

Plugins/VirtualProduction/Text3D/Source/Text3D/Public/Extensions/Text3DMaterialExtensionBase.h, строка 63 · function

```
void UText3DMaterialExtensionBase::ForEachMaterial(TFunctionRef<bool (const UE::Text3D::Material::FMaterialParameters &,UMaterialInterface *)> InFunctor) const
```

AST · строки 63–65

```
64 Пустое тело функции.
```

<a id="sym-911795"></a>

## UText3DMaterialExtensionBase::GetMaterialCount

Plugins/VirtualProduction/Text3D/Source/Text3D/Public/Extensions/Text3DMaterialExtensionBase.h, строка 68 · function

```
int32 UText3DMaterialExtensionBase::GetMaterialCount() const
```

AST · строки 68–71

```
70 Возвращает 0
```

<a id="sym-911796"></a>

## UText3DMaterialExtensionBase::GetMaterialNames

Plugins/VirtualProduction/Text3D/Source/Text3D/Public/Extensions/Text3DMaterialExtensionBase.h, строка 74 · function

```
void UText3DMaterialExtensionBase::GetMaterialNames(TArray<FName> & OutNames) const
```

AST · строки 74–76

```
75 Пустое тело функции.
```

<a id="sym-911797"></a>

## UText3DRenderingExtensionBase::UText3DRenderingExtensionBase

Plugins/VirtualProduction/Text3D/Source/Text3D/Public/Extensions/Text3DRenderingExtensionBase.h, строка 16 · function

```
UText3DRenderingExtensionBase::UText3DRenderingExtensionBase()
```

AST · строки 16–18

```
17 Инициализирует — : UText3DExtensionBase(UE::Text3D::Priority::Rendering)
18 Пустое тело функции.
```

<a id="sym-911798"></a>

## UText3DRenderingExtensionBase::GetTextCastShadow

Plugins/VirtualProduction/Text3D/Source/Text3D/Public/Extensions/Text3DRenderingExtensionBase.h, строка 20 · function

```
bool UText3DRenderingExtensionBase::GetTextCastShadow() const
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 20–23

```
22 Возвращает true
```

<a id="sym-911799"></a>

## UText3DRenderingExtensionBase::GetTextCastHiddenShadow

Plugins/VirtualProduction/Text3D/Source/Text3D/Public/Extensions/Text3DRenderingExtensionBase.h, строка 25 · function

```
bool UText3DRenderingExtensionBase::GetTextCastHiddenShadow() const
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 25–28

```
27 Возвращает false
```

<a id="sym-911800"></a>

## UText3DRenderingExtensionBase::GetTextAffectDynamicIndirectLighting

Plugins/VirtualProduction/Text3D/Source/Text3D/Public/Extensions/Text3DRenderingExtensionBase.h, строка 30 · function

```
bool UText3DRenderingExtensionBase::GetTextAffectDynamicIndirectLighting() const
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 30–33

```
32 Возвращает false
```

<a id="sym-911801"></a>

## UText3DRenderingExtensionBase::GetTextAffectIndirectLightingWhileHidden

Plugins/VirtualProduction/Text3D/Source/Text3D/Public/Extensions/Text3DRenderingExtensionBase.h, строка 35 · function

```
bool UText3DRenderingExtensionBase::GetTextAffectIndirectLightingWhileHidden() const
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 35–38

```
37 Возвращает false
```

<a id="sym-911802"></a>

## UText3DRenderingExtensionBase::GetTextHoldout

Plugins/VirtualProduction/Text3D/Source/Text3D/Public/Extensions/Text3DRenderingExtensionBase.h, строка 40 · function

```
bool UText3DRenderingExtensionBase::GetTextHoldout() const
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 40–43

```
42 Возвращает false
```

<a id="sym-911803"></a>

## UText3DStyleExtensionBase::UText3DStyleExtensionBase

Plugins/VirtualProduction/Text3D/Source/Text3D/Public/Extensions/Text3DStyleExtensionBase.h, строка 22 · function

```
UText3DStyleExtensionBase::UText3DStyleExtensionBase()
```

AST · строки 22–24

```
23 Инициализирует — : UText3DExtensionBase(UE::Text3D::Priority::Style)
24 Пустое тело функции.
```

<a id="sym-911804"></a>

## UText3DStyleExtensionBase::GetDefaultStyle

Plugins/VirtualProduction/Text3D/Source/Text3D/Public/Extensions/Text3DStyleExtensionBase.h, строка 27 · function

```
TSharedPtr<FTextBlockStyle> UText3DStyleExtensionBase::GetDefaultStyle() const
```

Возвращает пустой указатель при каждом вызове этой реализации.

AST · строки 27–30

```
29 Возвращает nullptr
```

<a id="sym-911805"></a>

## UText3DStyleExtensionBase::GetCustomStyles

Plugins/VirtualProduction/Text3D/Source/Text3D/Public/Extensions/Text3DStyleExtensionBase.h, строка 33 · function

```
TSharedPtr<FSlateStyleSet> UText3DStyleExtensionBase::GetCustomStyles() const
```

Возвращает пустой указатель при каждом вызове этой реализации.

AST · строки 33–36

```
35 Возвращает nullptr
```

<a id="sym-911806"></a>

## UText3DStyleExtensionBase::GetStyle

Plugins/VirtualProduction/Text3D/Source/Text3D/Public/Extensions/Text3DStyleExtensionBase.h, строка 39 · function

```
UText3DStyleBase * UText3DStyleExtensionBase::GetStyle(FName InStyleName) const
```

Возвращает пустой указатель при каждом вызове этой реализации.

AST · строки 39–42

```
41 Возвращает nullptr
```

<a id="sym-911807"></a>

## UText3DTokenExtensionBase::UText3DTokenExtensionBase

Plugins/VirtualProduction/Text3D/Source/Text3D/Public/Extensions/Text3DTokenExtensionBase.h, строка 16 · function

```
UText3DTokenExtensionBase::UText3DTokenExtensionBase()
```

AST · строки 16–18

```
17 Инициализирует — : UText3DExtensionBase(UE::Text3D::Priority::Token)
18 Пустое тело функции.
```

<a id="sym-911808"></a>

## UText3DTokenExtensionBase::GetFormattedText

Plugins/VirtualProduction/Text3D/Source/Text3D/Public/Extensions/Text3DTokenExtensionBase.h, строка 21 · function

```
const FText & UText3DTokenExtensionBase::GetFormattedText() const
```

Возвращает результат FText::GetEmpty без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

Границы Ctags · строки 21–24

```
23 Возвращает FText::GetEmpty()
```

<a id="sym-911809"></a>

## IText3DBuildSystemInterface::IsBuildInProgress

Plugins/VirtualProduction/Text3D/Source/Text3D/Public/IText3DBuildSystem.h, строка 22 · prototype

```
bool IText3DBuildSystemInterface::IsBuildInProgress() const
```

Явное объявление · строки 22–22

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-911810"></a>

## IText3DBuildSystemInterface::FlushBuilds

Plugins/VirtualProduction/Text3D/Source/Text3D/Public/IText3DBuildSystem.h, строка 28 · prototype

```
void IText3DBuildSystemInterface::FlushBuilds()
```

Явное объявление · строки 28–28

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-911811"></a>

## IText3DBuildSystemInterface::HidePrimitivesBeingBuilt

Plugins/VirtualProduction/Text3D/Source/Text3D/Public/IText3DBuildSystem.h, строка 31 · prototype

```
void IText3DBuildSystemInterface::HidePrimitivesBeingBuilt(FSceneView & InSceneView) const
```

Явное объявление · строки 31–31

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-911812"></a>

## UText3DRendererBase::Create

Plugins/VirtualProduction/Text3D/Source/Text3D/Public/Renderers/Text3DRendererBase.h, строка 24 · prototype

```
void UText3DRendererBase::Create()
```

[Разбор связанной реализации](symbols-0912.md#sym-911050)

Комментарий исходника

```
Allocate renderer resources
```

<a id="sym-911813"></a>

## UText3DRendererBase::Update

Plugins/VirtualProduction/Text3D/Source/Text3D/Public/Renderers/Text3DRendererBase.h, строка 27 · prototype

```
void UText3DRendererBase::Update(const UE::Text3D::Renderer::FUpdateParameters & InParameters)
```

[Разбор связанной реализации](symbols-0912.md#sym-911051)

Комментарий исходника

```
Update rendering state
```

<a id="sym-911814"></a>

## UText3DRendererBase::Clear

Plugins/VirtualProduction/Text3D/Source/Text3D/Public/Renderers/Text3DRendererBase.h, строка 30 · prototype

```
void UText3DRendererBase::Clear()
```

[Разбор связанной реализации](symbols-0912.md#sym-911052)

Комментарий исходника

```
Clears the active rendering state
```

<a id="sym-911815"></a>

## UText3DRendererBase::Destroy

Plugins/VirtualProduction/Text3D/Source/Text3D/Public/Renderers/Text3DRendererBase.h, строка 33 · prototype

```
void UText3DRendererBase::Destroy()
```

[Разбор связанной реализации](symbols-0912.md#sym-911053)

Комментарий исходника

```
Cleanup renderer resources
```

<a id="sym-911816"></a>

## UText3DRendererBase::GetBounds

Plugins/VirtualProduction/Text3D/Source/Text3D/Public/Renderers/Text3DRendererBase.h, строка 36 · prototype

```
FBox UText3DRendererBase::GetBounds() const
```

[Разбор связанной реализации](symbols-0912.md#sym-911054)

Комментарий исходника

```
Get cached bounds from last update
```

<a id="sym-911817"></a>

## UText3DRendererBase::IterateManagedPrimitives

Plugins/VirtualProduction/Text3D/Source/Text3D/Public/Renderers/Text3DRendererBase.h, строка 39 · prototype

```
void UText3DRendererBase::IterateManagedPrimitives(TFunctionRef<void (TNotNull<const UPrimitiveComponent * >)> InFunc) const
```

[Разбор связанной реализации](symbols-0912.md#sym-911055)

Комментарий исходника

```
Calls the given functor for every primitive the renderer implementation manages
```

<a id="sym-911818"></a>

## UText3DRendererBase::GetMeshType

Plugins/VirtualProduction/Text3D/Source/Text3D/Public/Renderers/Text3DRendererBase.h, строка 42 · prototype

```
EText3DMeshType UText3DRendererBase::GetMeshType() const
```

Явное объявление · строки 42–42

```
Объявление использует PURE_VIRTUAL. При CHECK_PUREVIRTUALS макрос разворачивается в = 0. В другой конфигурации базовое тело вызывает LowLevelFatalError и содержит переданные дополнительные выражения. Определения — Source/Runtime/Core/Public/Misc/CoreMiscDefines.h:99–103.
```

<a id="sym-911819"></a>

## UText3DRendererBase::GetFriendlyName

Plugins/VirtualProduction/Text3D/Source/Text3D/Public/Renderers/Text3DRendererBase.h, строка 45 · prototype

```
FName UText3DRendererBase::GetFriendlyName() const
```

Явное объявление · строки 45–45

```
Объявление использует PURE_VIRTUAL. При CHECK_PUREVIRTUALS макрос разворачивается в = 0. В другой конфигурации базовое тело вызывает LowLevelFatalError и содержит переданные дополнительные выражения. Определения — Source/Runtime/Core/Public/Misc/CoreMiscDefines.h:99–103.
```

<a id="sym-911820"></a>

## UText3DRendererBase::IsInitialized

Plugins/VirtualProduction/Text3D/Source/Text3D/Public/Renderers/Text3DRendererBase.h, строка 48 · function

```
bool UText3DRendererBase::IsInitialized() const
```

AST · строки 48–51

```
50 Возвращает bInitialized
```

<a id="sym-911821"></a>

## UText3DRendererBase::OnCreate

Plugins/VirtualProduction/Text3D/Source/Text3D/Public/Renderers/Text3DRendererBase.h, строка 55 · prototype

```
void UText3DRendererBase::OnCreate()
```

Явное объявление · строки 55–55

```
Объявление использует PURE_VIRTUAL. При CHECK_PUREVIRTUALS макрос разворачивается в = 0. В другой конфигурации базовое тело вызывает LowLevelFatalError и содержит переданные дополнительные выражения. Определения — Source/Runtime/Core/Public/Misc/CoreMiscDefines.h:99–103.
```

<a id="sym-911822"></a>

## UText3DRendererBase::OnUpdate

Plugins/VirtualProduction/Text3D/Source/Text3D/Public/Renderers/Text3DRendererBase.h, строка 58 · prototype

```
void UText3DRendererBase::OnUpdate(const UE::Text3D::Renderer::FUpdateParameters & InParameters)
```

Явное объявление · строки 58–58

```
Объявление использует PURE_VIRTUAL. При CHECK_PUREVIRTUALS макрос разворачивается в = 0. В другой конфигурации базовое тело вызывает LowLevelFatalError и содержит переданные дополнительные выражения. Определения — Source/Runtime/Core/Public/Misc/CoreMiscDefines.h:99–103.
```

<a id="sym-911823"></a>

## UText3DRendererBase::OnClear

Plugins/VirtualProduction/Text3D/Source/Text3D/Public/Renderers/Text3DRendererBase.h, строка 61 · prototype

```
void UText3DRendererBase::OnClear()
```

Явное объявление · строки 61–61

```
Объявление использует PURE_VIRTUAL. При CHECK_PUREVIRTUALS макрос разворачивается в = 0. В другой конфигурации базовое тело вызывает LowLevelFatalError и содержит переданные дополнительные выражения. Определения — Source/Runtime/Core/Public/Misc/CoreMiscDefines.h:99–103.
```

<a id="sym-911824"></a>

## UText3DRendererBase::OnDestroy

Plugins/VirtualProduction/Text3D/Source/Text3D/Public/Renderers/Text3DRendererBase.h, строка 64 · prototype

```
void UText3DRendererBase::OnDestroy()
```

Явное объявление · строки 64–64

```
Объявление использует PURE_VIRTUAL. При CHECK_PUREVIRTUALS макрос разворачивается в = 0. В другой конфигурации базовое тело вызывает LowLevelFatalError и содержит переданные дополнительные выражения. Определения — Source/Runtime/Core/Public/Misc/CoreMiscDefines.h:99–103.
```

<a id="sym-911825"></a>

## UText3DRendererBase::OnCalculateBounds

Plugins/VirtualProduction/Text3D/Source/Text3D/Public/Renderers/Text3DRendererBase.h, строка 67 · prototype

```
FBox UText3DRendererBase::OnCalculateBounds() const
```

Явное объявление · строки 67–67

```
Объявление использует PURE_VIRTUAL. При CHECK_PUREVIRTUALS макрос разворачивается в = 0. В другой конфигурации базовое тело вызывает LowLevelFatalError и содержит переданные дополнительные выражения. Определения — Source/Runtime/Core/Public/Misc/CoreMiscDefines.h:99–103.
```

<a id="sym-911826"></a>

## UText3DRendererBase::OnIterateManagedPrimitives

Plugins/VirtualProduction/Text3D/Source/Text3D/Public/Renderers/Text3DRendererBase.h, строка 70 · function

```
void UText3DRendererBase::OnIterateManagedPrimitives(TFunctionRef<void (TNotNull<const UPrimitiveComponent * >)> InFunc) const
```

AST · строки 70–72

```
71 Пустое тело функции.
```

<a id="sym-911827"></a>

## UText3DRendererBase::BindDebugDelegate

Plugins/VirtualProduction/Text3D/Source/Text3D/Public/Renderers/Text3DRendererBase.h, строка 75 · prototype

```
void UText3DRendererBase::BindDebugDelegate()
```

[Разбор связанной реализации](symbols-0912.md#sym-911044)

<a id="sym-911828"></a>

## UText3DRendererBase::UnbindDebugDelegate

Plugins/VirtualProduction/Text3D/Source/Text3D/Public/Renderers/Text3DRendererBase.h, строка 76 · prototype

```
void UText3DRendererBase::UnbindDebugDelegate()
```

[Разбор связанной реализации](symbols-0912.md#sym-911045)

<a id="sym-911829"></a>

## UText3DRendererBase::OnTextSettingsChanged

Plugins/VirtualProduction/Text3D/Source/Text3D/Public/Renderers/Text3DRendererBase.h, строка 77 · prototype

```
void UText3DRendererBase::OnTextSettingsChanged(UObject * InSettings,FPropertyChangedEvent & InEvent)
```

[Разбор связанной реализации](symbols-0912.md#sym-911046)

<a id="sym-911830"></a>

## UText3DRendererBase::OnDebugModeChanged

Plugins/VirtualProduction/Text3D/Source/Text3D/Public/Renderers/Text3DRendererBase.h, строка 78 · prototype

```
void UText3DRendererBase::OnDebugModeChanged()
```

[Разбор связанной реализации](symbols-0912.md#sym-911047)

<a id="sym-911831"></a>

## UText3DRendererBase::OnDebugModeEnabled

Plugins/VirtualProduction/Text3D/Source/Text3D/Public/Renderers/Text3DRendererBase.h, строка 81 · function

```
void UText3DRendererBase::OnDebugModeEnabled()
```

AST · строки 81–81

```
81 Пустое тело функции.
```

<a id="sym-911832"></a>

## UText3DRendererBase::OnDebugModeDisabled

Plugins/VirtualProduction/Text3D/Source/Text3D/Public/Renderers/Text3DRendererBase.h, строка 84 · function

```
void UText3DRendererBase::OnDebugModeDisabled()
```

AST · строки 84–84

```
84 Пустое тело функции.
```

<a id="sym-911833"></a>

## UText3DRendererBase::GetText3DComponent

Plugins/VirtualProduction/Text3D/Source/Text3D/Public/Renderers/Text3DRendererBase.h, строка 87 · prototype

```
UText3DComponent * UText3DRendererBase::GetText3DComponent() const
```

[Разбор связанной реализации](symbols-0912.md#sym-911048)

<a id="sym-911834"></a>

## UText3DRendererBase::RefreshBounds

Plugins/VirtualProduction/Text3D/Source/Text3D/Public/Renderers/Text3DRendererBase.h, строка 90 · prototype

```
void UText3DRendererBase::RefreshBounds()
```

[Разбор связанной реализации](symbols-0912.md#sym-911049)

Комментарий исходника

```
Recalculates bounds when a layout or geometry change happened
```

<a id="sym-911835"></a>

## UText3DProjectSettings::Get

Plugins/VirtualProduction/Text3D/Source/Text3D/Public/Settings/Text3DProjectSettings.h, строка 25 · prototype

```
const UText3DProjectSettings * UText3DProjectSettings::Get()
```

[Разбор связанной реализации](symbols-0912.md#sym-911056)

<a id="sym-911836"></a>

## UText3DProjectSettings::GetMutable

Plugins/VirtualProduction/Text3D/Source/Text3D/Public/Settings/Text3DProjectSettings.h, строка 26 · prototype

```
UText3DProjectSettings * UText3DProjectSettings::GetMutable()
```

[Разбор связанной реализации](symbols-0912.md#sym-911057)

<a id="sym-911837"></a>

## UText3DProjectSettings::GetDebugModePropertyName

Plugins/VirtualProduction/Text3D/Source/Text3D/Public/Settings/Text3DProjectSettings.h, строка 29 · prototype

```
FName UText3DProjectSettings::GetDebugModePropertyName()
```

[Разбор связанной реализации](symbols-0912.md#sym-911082)

<a id="sym-911838"></a>

## UText3DProjectSettings::GetDefaultMaterialPropertyName

Plugins/VirtualProduction/Text3D/Source/Text3D/Public/Settings/Text3DProjectSettings.h, строка 30 · prototype

```
FName UText3DProjectSettings::GetDefaultMaterialPropertyName()
```

[Разбор связанной реализации](symbols-0912.md#sym-911083)

<a id="sym-911839"></a>

## UText3DProjectSettings::UText3DProjectSettings

Plugins/VirtualProduction/Text3D/Source/Text3D/Public/Settings/Text3DProjectSettings.h, строка 65 · prototype

```
UText3DProjectSettings::UText3DProjectSettings()
```

[Разбор связанной реализации](symbols-0912.md#sym-911069)

<a id="sym-911840"></a>

## UText3DProjectSettings::GetDefaultMaterial

Plugins/VirtualProduction/Text3D/Source/Text3D/Public/Settings/Text3DProjectSettings.h, строка 67 · prototype

```
UMaterial * UText3DProjectSettings::GetDefaultMaterial() const
```

[Разбор связанной реализации](symbols-0912.md#sym-911058)

<a id="sym-911841"></a>

## UText3DProjectSettings::GetDefaultStyleSet

Plugins/VirtualProduction/Text3D/Source/Text3D/Public/Settings/Text3DProjectSettings.h, строка 68 · prototype

```
UText3DStyleSet * UText3DProjectSettings::GetDefaultStyleSet() const
```

[Разбор связанной реализации](symbols-0912.md#sym-911059)

<a id="sym-911842"></a>

## UText3DProjectSettings::GetFallbackFont

Plugins/VirtualProduction/Text3D/Source/Text3D/Public/Settings/Text3DProjectSettings.h, строка 69 · prototype

```
UFont * UText3DProjectSettings::GetFallbackFont() const
```

[Разбор связанной реализации](symbols-0912.md#sym-911060)

<a id="sym-911843"></a>

## UText3DProjectSettings::GetFallbackFontFace

Plugins/VirtualProduction/Text3D/Source/Text3D/Public/Settings/Text3DProjectSettings.h, строка 70 · prototype

```
UFontFace * UText3DProjectSettings::GetFallbackFontFace() const
```

[Разбор связанной реализации](symbols-0912.md#sym-911061)

<a id="sym-911844"></a>

## UText3DProjectSettings::GetFontDirectory

Plugins/VirtualProduction/Text3D/Source/Text3D/Public/Settings/Text3DProjectSettings.h, строка 71 · prototype

```
const FString & UText3DProjectSettings::GetFontDirectory() const
```

[Разбор связанной реализации](symbols-0912.md#sym-911062)

<a id="sym-911845"></a>

## UText3DProjectSettings::GetBaseMaterial

Plugins/VirtualProduction/Text3D/Source/Text3D/Public/Settings/Text3DProjectSettings.h, строка 73 · prototype

```
UMaterial * UText3DProjectSettings::GetBaseMaterial(const FText3DMaterialKey & InKey) const
```

[Разбор связанной реализации](symbols-0912.md#sym-911063)

<a id="sym-911846"></a>

## UText3DProjectSettings::SetScheduleFontFaceGlyphCleanup

Plugins/VirtualProduction/Text3D/Source/Text3D/Public/Settings/Text3DProjectSettings.h, строка 76 · prototype

```
void UText3DProjectSettings::SetScheduleFontFaceGlyphCleanup(bool bInEnabled)
```

[Разбор связанной реализации](symbols-0912.md#sym-911064)

<a id="sym-911847"></a>

## UText3DProjectSettings::GetScheduleFontFaceGlyphCleanup

Plugins/VirtualProduction/Text3D/Source/Text3D/Public/Settings/Text3DProjectSettings.h, строка 79 · prototype

```
bool UText3DProjectSettings::GetScheduleFontFaceGlyphCleanup() const
```

[Разбор связанной реализации](symbols-0912.md#sym-911065)

<a id="sym-911848"></a>

## UText3DProjectSettings::SetFontFaceGlyphCleanupPeriod

Plugins/VirtualProduction/Text3D/Source/Text3D/Public/Settings/Text3DProjectSettings.h, строка 82 · prototype

```
void UText3DProjectSettings::SetFontFaceGlyphCleanupPeriod(float InValue)
```

[Разбор связанной реализации](symbols-0912.md#sym-911066)

<a id="sym-911849"></a>

## UText3DProjectSettings::GetFontFaceGlyphCleanupPeriod

Plugins/VirtualProduction/Text3D/Source/Text3D/Public/Settings/Text3DProjectSettings.h, строка 85 · prototype

```
float UText3DProjectSettings::GetFontFaceGlyphCleanupPeriod() const
```

[Разбор связанной реализации](symbols-0912.md#sym-911067)

<a id="sym-911850"></a>

## UText3DProjectSettings::SetFontFaceGlyphCleanupDelay

Plugins/VirtualProduction/Text3D/Source/Text3D/Public/Settings/Text3DProjectSettings.h, строка 88 · prototype

```
void UText3DProjectSettings::SetFontFaceGlyphCleanupDelay(float InDelay)
```

[Разбор связанной реализации](symbols-0912.md#sym-911068)

Комментарий исходника

```
Sets the amount of time, in seconds, to wait before a cleanup happens after a mesh becomes unused
```

<a id="sym-911851"></a>

## UText3DProjectSettings::GetFontFaceGlyphCleanupDelay

Plugins/VirtualProduction/Text3D/Source/Text3D/Public/Settings/Text3DProjectSettings.h, строка 91 · function

```
float UText3DProjectSettings::GetFontFaceGlyphCleanupDelay() const
```

AST · строки 91–94

```
93 Возвращает FontFaceGlyphCleanupDelay
```

<a id="sym-911852"></a>

## UText3DProjectSettings::OpenEditorSettingsWindow

Plugins/VirtualProduction/Text3D/Source/Text3D/Public/Settings/Text3DProjectSettings.h, строка 97 · prototype

```
void UText3DProjectSettings::OpenEditorSettingsWindow() const
```

[Разбор связанной реализации](symbols-0912.md#sym-911086)

<a id="sym-911853"></a>

## UText3DProjectSettings::GetFavoriteFonts

Plugins/VirtualProduction/Text3D/Source/Text3D/Public/Settings/Text3DProjectSettings.h, строка 98 · prototype

```
TConstArrayView<FString> UText3DProjectSettings::GetFavoriteFonts() const
```

[Разбор связанной реализации](symbols-0912.md#sym-911073)

<a id="sym-911854"></a>

## UText3DProjectSettings::GetShowOnlyMonospaced

Plugins/VirtualProduction/Text3D/Source/Text3D/Public/Settings/Text3DProjectSettings.h, строка 99 · prototype

```
bool UText3DProjectSettings::GetShowOnlyMonospaced() const
```

[Разбор связанной реализации](symbols-0912.md#sym-911074)

<a id="sym-911855"></a>

## UText3DProjectSettings::GetShowOnlyBold

Plugins/VirtualProduction/Text3D/Source/Text3D/Public/Settings/Text3DProjectSettings.h, строка 100 · prototype

```
bool UText3DProjectSettings::GetShowOnlyBold() const
```

[Разбор связанной реализации](symbols-0912.md#sym-911075)

<a id="sym-911856"></a>

## UText3DProjectSettings::GetShowOnlyItalic

Plugins/VirtualProduction/Text3D/Source/Text3D/Public/Settings/Text3DProjectSettings.h, строка 101 · prototype

```
bool UText3DProjectSettings::GetShowOnlyItalic() const
```

[Разбор связанной реализации](symbols-0912.md#sym-911076)

<a id="sym-911857"></a>

## UText3DProjectSettings::AddFavoriteFont

Plugins/VirtualProduction/Text3D/Source/Text3D/Public/Settings/Text3DProjectSettings.h, строка 103 · prototype

```
void UText3DProjectSettings::AddFavoriteFont(const FString & InFontName)
```

[Разбор связанной реализации](symbols-0912.md#sym-911077)

<a id="sym-911858"></a>

## UText3DProjectSettings::RemoveFavoriteFont

Plugins/VirtualProduction/Text3D/Source/Text3D/Public/Settings/Text3DProjectSettings.h, строка 104 · prototype

```
void UText3DProjectSettings::RemoveFavoriteFont(const FString & InFontName)
```

[Разбор связанной реализации](symbols-0912.md#sym-911078)

<a id="sym-911859"></a>

## UText3DProjectSettings::SetShowOnlyMonospaced

Plugins/VirtualProduction/Text3D/Source/Text3D/Public/Settings/Text3DProjectSettings.h, строка 105 · prototype

```
void UText3DProjectSettings::SetShowOnlyMonospaced(bool InShowOnlyMonospaced)
```

[Разбор связанной реализации](symbols-0912.md#sym-911079)

<a id="sym-911860"></a>

## UText3DProjectSettings::SetShowOnlyBold

Plugins/VirtualProduction/Text3D/Source/Text3D/Public/Settings/Text3DProjectSettings.h, строка 106 · prototype

```
void UText3DProjectSettings::SetShowOnlyBold(bool InShowOnlyBold)
```

[Разбор связанной реализации](symbols-0912.md#sym-911080)

<a id="sym-911861"></a>

## UText3DProjectSettings::SetShowOnlyItalic

Plugins/VirtualProduction/Text3D/Source/Text3D/Public/Settings/Text3DProjectSettings.h, строка 107 · prototype

```
void UText3DProjectSettings::SetShowOnlyItalic(bool InShowOnlyItalic)
```

[Разбор связанной реализации](symbols-0912.md#sym-911081)

<a id="sym-911862"></a>

## UText3DProjectSettings::GetDebugMode

Plugins/VirtualProduction/Text3D/Source/Text3D/Public/Settings/Text3DProjectSettings.h, строка 109 · prototype

```
bool UText3DProjectSettings::GetDebugMode() const
```

[Разбор связанной реализации](symbols-0912.md#sym-911084)

<a id="sym-911863"></a>

## UText3DProjectSettings::ShouldForceDisableTextCollision

Plugins/VirtualProduction/Text3D/Source/Text3D/Public/Settings/Text3DProjectSettings.h, строка 113 · prototype

```
bool UText3DProjectSettings::ShouldForceDisableTextCollision() const
```

[Разбор связанной реализации](symbols-0912.md#sym-911085)

Комментарий исходника

```
Returns whether Text3D collision should be forced disabled
```

<a id="sym-911864"></a>

## UText3DProjectSettings::GetUseExistingCharactersAsTemplates

Plugins/VirtualProduction/Text3D/Source/Text3D/Public/Settings/Text3DProjectSettings.h, строка 115 · function

```
bool UText3DProjectSettings::GetUseExistingCharactersAsTemplates() const
```

AST · строки 115–118

```
117 Возвращает bUseExistingCharactersAsTemplates
```

<a id="sym-911865"></a>

## UText3DProjectSettings::AddMaterial

Plugins/VirtualProduction/Text3D/Source/Text3D/Public/Settings/Text3DProjectSettings.h, строка 121 · prototype

```
void UText3DProjectSettings::AddMaterial(FText3DMaterialKey && InKey,TSoftObjectPtr<UMaterial> && InMaterial)
```

[Разбор связанной реализации](symbols-0912.md#sym-911071)

<a id="sym-911866"></a>

## UText3DProjectSettings::PostInitProperties

Plugins/VirtualProduction/Text3D/Source/Text3D/Public/Settings/Text3DProjectSettings.h, строка 124 · prototype

```
void UText3DProjectSettings::PostInitProperties()
```

[Разбор связанной реализации](symbols-0912.md#sym-911070)

Комментарий исходника

```
~ Begin UObject
```

<a id="sym-911867"></a>

## UText3DProjectSettings::PostEditChangeProperty

Plugins/VirtualProduction/Text3D/Source/Text3D/Public/Settings/Text3DProjectSettings.h, строка 126 · prototype

```
void UText3DProjectSettings::PostEditChangeProperty(FPropertyChangedEvent & InChangeEvent)
```

[Разбор связанной реализации](symbols-0912.md#sym-911072)

<a id="sym-911868"></a>

## UText3DProjectSettings::Save

Plugins/VirtualProduction/Text3D/Source/Text3D/Public/Settings/Text3DProjectSettings.h, строка 131 · prototype

```
void UText3DProjectSettings::Save()
```

[Разбор связанной реализации](symbols-0912.md#sym-911087)

<a id="sym-911869"></a>

## UText3DStyleBase::UText3DStyleBase

Plugins/VirtualProduction/Text3D/Source/Text3D/Public/Styles/Text3DStyleBase.h, строка 22 · prototype

```
UText3DStyleBase::UText3DStyleBase()
```

[Разбор связанной реализации](symbols-0912.md#sym-911089)

<a id="sym-911870"></a>

## UText3DStyleBase::SetStyleName

Plugins/VirtualProduction/Text3D/Source/Text3D/Public/Styles/Text3DStyleBase.h, строка 25 · prototype

```
void UText3DStyleBase::SetStyleName(FName InName)
```

[Разбор связанной реализации](symbols-0912.md#sym-911090)

<a id="sym-911871"></a>

## UText3DStyleBase::GetStyleName

Plugins/VirtualProduction/Text3D/Source/Text3D/Public/Styles/Text3DStyleBase.h, строка 28 · function

```
FName UText3DStyleBase::GetStyleName() const
```

AST · строки 28–31

```
30 Возвращает StyleName
```

<a id="sym-911872"></a>

## UText3DStyleBase::SetOverrideFont

Plugins/VirtualProduction/Text3D/Source/Text3D/Public/Styles/Text3DStyleBase.h, строка 34 · prototype

```
void UText3DStyleBase::SetOverrideFont(bool bInOverride)
```

[Разбор связанной реализации](symbols-0912.md#sym-911091)

<a id="sym-911873"></a>

## UText3DStyleBase::GetOverrideFont

Plugins/VirtualProduction/Text3D/Source/Text3D/Public/Styles/Text3DStyleBase.h, строка 37 · function

```
bool UText3DStyleBase::GetOverrideFont() const
```

AST · строки 37–40

```
39 Возвращает bOverrideFont
```

<a id="sym-911874"></a>

## UText3DStyleBase::SetFont

Plugins/VirtualProduction/Text3D/Source/Text3D/Public/Styles/Text3DStyleBase.h, строка 43 · prototype

```
void UText3DStyleBase::SetFont(UFont * InFont)
```

[Разбор связанной реализации](symbols-0912.md#sym-911092)

<a id="sym-911875"></a>

## UText3DStyleBase::GetFont

Plugins/VirtualProduction/Text3D/Source/Text3D/Public/Styles/Text3DStyleBase.h, строка 46 · function

```
UFont * UText3DStyleBase::GetFont() const
```

AST · строки 46–49

```
48 Возвращает Font
```

<a id="sym-911876"></a>

## UText3DStyleBase::SetFontTypeface

Plugins/VirtualProduction/Text3D/Source/Text3D/Public/Styles/Text3DStyleBase.h, строка 52 · prototype

```
void UText3DStyleBase::SetFontTypeface(FName InTypeface)
```

[Разбор связанной реализации](symbols-0912.md#sym-911093)

<a id="sym-911877"></a>

## UText3DStyleBase::GetFontTypeface

Plugins/VirtualProduction/Text3D/Source/Text3D/Public/Styles/Text3DStyleBase.h, строка 55 · function

```
FName UText3DStyleBase::GetFontTypeface() const
```

AST · строки 55–58

```
57 Возвращает FontTypeface
```

<a id="sym-911878"></a>

## UText3DStyleBase::SetOverrideFontSize

Plugins/VirtualProduction/Text3D/Source/Text3D/Public/Styles/Text3DStyleBase.h, строка 61 · prototype

```
void UText3DStyleBase::SetOverrideFontSize(bool bInOverride)
```

[Разбор связанной реализации](symbols-0912.md#sym-911094)

<a id="sym-911879"></a>

## UText3DStyleBase::GetOverrideFontSize

Plugins/VirtualProduction/Text3D/Source/Text3D/Public/Styles/Text3DStyleBase.h, строка 64 · function

```
bool UText3DStyleBase::GetOverrideFontSize() const
```

AST · строки 64–67

```
66 Возвращает bOverrideFontSize
```

<a id="sym-911880"></a>

## UText3DStyleBase::SetFontSize

Plugins/VirtualProduction/Text3D/Source/Text3D/Public/Styles/Text3DStyleBase.h, строка 70 · prototype

```
void UText3DStyleBase::SetFontSize(float InSize)
```

[Разбор связанной реализации](symbols-0912.md#sym-911095)

<a id="sym-911881"></a>

## UText3DStyleBase::GetFontSize

Plugins/VirtualProduction/Text3D/Source/Text3D/Public/Styles/Text3DStyleBase.h, строка 73 · function

```
float UText3DStyleBase::GetFontSize() const
```

AST · строки 73–76

```
75 Возвращает FontSize
```

<a id="sym-911882"></a>

## UText3DStyleBase::SetOverrideFrontColor

Plugins/VirtualProduction/Text3D/Source/Text3D/Public/Styles/Text3DStyleBase.h, строка 79 · prototype

```
void UText3DStyleBase::SetOverrideFrontColor(bool bInOverride)
```

[Разбор связанной реализации](symbols-0912.md#sym-911096)

<a id="sym-911883"></a>

## UText3DStyleBase::GetOverrideFrontColor

Plugins/VirtualProduction/Text3D/Source/Text3D/Public/Styles/Text3DStyleBase.h, строка 82 · function

```
bool UText3DStyleBase::GetOverrideFrontColor() const
```

AST · строки 82–85

```
84 Возвращает bOverrideFrontColor
```

<a id="sym-911884"></a>

## UText3DStyleBase::SetFrontColor

Plugins/VirtualProduction/Text3D/Source/Text3D/Public/Styles/Text3DStyleBase.h, строка 88 · prototype

```
void UText3DStyleBase::SetFrontColor(FLinearColor InColor)
```

[Разбор связанной реализации](symbols-0912.md#sym-911097)

<a id="sym-911885"></a>

## UText3DStyleBase::GetFrontColor

Plugins/VirtualProduction/Text3D/Source/Text3D/Public/Styles/Text3DStyleBase.h, строка 91 · function

```
FLinearColor UText3DStyleBase::GetFrontColor() const
```

AST · строки 91–94

```
93 Возвращает FrontColor
```

<a id="sym-911886"></a>

## UText3DStyleBase::ConfigureStyle

Plugins/VirtualProduction/Text3D/Source/Text3D/Public/Styles/Text3DStyleBase.h, строка 97 · prototype

```
void UText3DStyleBase::ConfigureStyle(FTextBlockStyle & OutStyle) const
```

[Разбор связанной реализации](symbols-0912.md#sym-911098)

Комментарий исходника

```
Sets the proper values on the text block style
```

<a id="sym-911887"></a>

## UText3DStyleBase::PostEditChangeProperty

Plugins/VirtualProduction/Text3D/Source/Text3D/Public/Styles/Text3DStyleBase.h, строка 102 · prototype

```
void UText3DStyleBase::PostEditChangeProperty(FPropertyChangedEvent & InPropertyChangedEvent)
```

[Разбор связанной реализации](symbols-0912.md#sym-911088)

<a id="sym-911888"></a>

## UText3DStyleBase::OnStylePropertiesChanged

Plugins/VirtualProduction/Text3D/Source/Text3D/Public/Styles/Text3DStyleBase.h, строка 106 · prototype

```
void UText3DStyleBase::OnStylePropertiesChanged()
```

[Разбор связанной реализации](symbols-0912.md#sym-911099)

<a id="sym-911889"></a>

## UText3DStyleBase::OnFontChanged

Plugins/VirtualProduction/Text3D/Source/Text3D/Public/Styles/Text3DStyleBase.h, строка 107 · prototype

```
void UText3DStyleBase::OnFontChanged()
```

[Разбор связанной реализации](symbols-0912.md#sym-911100)

<a id="sym-911890"></a>

## UText3DStyleBase::GetTypefaceNames

Plugins/VirtualProduction/Text3D/Source/Text3D/Public/Styles/Text3DStyleBase.h, строка 110 · prototype

```
TArray<FName> UText3DStyleBase::GetTypefaceNames() const
```

[Разбор связанной реализации](symbols-0912.md#sym-911101)

<a id="sym-911891"></a>

## UText3DStyleBase::GetAvailableTypefaces

Plugins/VirtualProduction/Text3D/Source/Text3D/Public/Styles/Text3DStyleBase.h, строка 111 · prototype

```
TArrayView<const FTypefaceEntry> UText3DStyleBase::GetAvailableTypefaces() const
```

[Разбор связанной реализации](symbols-0912.md#sym-911102)

<a id="sym-911892"></a>

## UText3DStyleSet::DECLARE_MULTICAST_DELEGATE_OneParam

Plugins/VirtualProduction/Text3D/Source/Text3D/Public/Styles/Text3DStyleSet.h, строка 19 · function

```
UText3DStyleSet::DECLARE_MULTICAST_DELEGATE_OneParam(FOnStyleSetUpdated,UText3DStyleSet *)
```

Границы Ctags · строки 19–24

```
23 Возвращает OnStyleSetUpdatedDelegate
```

<a id="sym-911893"></a>

## UText3DStyleSet::GetStyles

Plugins/VirtualProduction/Text3D/Source/Text3D/Public/Styles/Text3DStyleSet.h, строка 26 · function

```
TConstArrayView<TObjectPtr<UText3DStyleBase>> UText3DStyleSet::GetStyles() const
```

AST · строки 26–29

```
28 Возвращает Styles
```

<a id="sym-911894"></a>

## UText3DStyleSet::PostEditChangeProperty

Plugins/VirtualProduction/Text3D/Source/Text3D/Public/Styles/Text3DStyleSet.h, строка 36 · prototype

```
void UText3DStyleSet::PostEditChangeProperty(FPropertyChangedEvent & InPropertyChangedEvent)
```

[Разбор связанной реализации](symbols-0912.md#sym-911103)

<a id="sym-911895"></a>

## UText3DStyleSet::OnStyleSetPropertiesChanged

Plugins/VirtualProduction/Text3D/Source/Text3D/Public/Styles/Text3DStyleSet.h, строка 40 · prototype

```
void UText3DStyleSet::OnStyleSetPropertiesChanged()
```

[Разбор связанной реализации](symbols-0912.md#sym-911104)

<a id="sym-911896"></a>

## AText3DActor::AText3DActor

Plugins/VirtualProduction/Text3D/Source/Text3D/Public/Text3DActor.h, строка 16 · prototype

```
AText3DActor::AText3DActor()
```

[Разбор связанной реализации](symbols-0912.md#sym-911220)

<a id="sym-911897"></a>

## AText3DActor::GetText3DComponent

Plugins/VirtualProduction/Text3D/Source/Text3D/Public/Text3DActor.h, строка 19 · function

```
UText3DComponent * AText3DActor::GetText3DComponent() const
```

AST · строки 19–22

```
21 Возвращает Text3DComponent
```

<a id="sym-911898"></a>

## AText3DActor::GetDefaultActorLabel

Plugins/VirtualProduction/Text3D/Source/Text3D/Public/Text3DActor.h, строка 26 · prototype

```
FString AText3DActor::GetDefaultActorLabel() const
```

[Разбор связанной реализации](symbols-0912.md#sym-911221)

<a id="sym-911899"></a>

## UText3DComponent::UText3DComponent

Plugins/VirtualProduction/Text3D/Source/Text3D/Public/Text3DComponent.h, строка 43 · prototype

```
UText3DComponent::UText3DComponent()
```

[Разбор связанной реализации](symbols-0912.md#sym-911278)

<a id="sym-911900"></a>

## UText3DComponent::DECLARE_DYNAMIC_MULTICAST_DELEGATE

Plugins/VirtualProduction/Text3D/Source/Text3D/Public/Text3DComponent.h, строка 48 · prototype

```
UText3DComponent::DECLARE_DYNAMIC_MULTICAST_DELEGATE(FTextGenerated)
```

Явное объявление · строки 48–48

```
Объявляет многоадресный делегат. Аргументы объявления — (FTextGenerated). Вызов макроса создаёт тип; выполнение привязанных обработчиков происходит при обращении к экземпляру делегата.
Source/Runtime/Core/Public/Delegates/DelegateCombinations.h:38  UE_PRIVATE_DECLARE_DYNAMIC_MULTICAST_DELEGATE(DelegateName, void())
```

<a id="sym-911901"></a>

## UText3DComponent::DECLARE_MULTICAST_DELEGATE

Plugins/VirtualProduction/Text3D/Source/Text3D/Public/Text3DComponent.h, строка 53 · prototype

```
UText3DComponent::DECLARE_MULTICAST_DELEGATE(FTextGeneratedNative)
```

Явное объявление · строки 53–53

```
Объявляет многоадресный делегат. Аргументы объявления — (FTextGeneratedNative). Вызов макроса создаёт тип; выполнение привязанных обработчиков происходит при обращении к экземпляру делегата.
Source/Runtime/Core/Public/Delegates/DelegateCombinations.h:23  UE_PRIVATE_DECLARE_MULTICAST_DELEGATE(DelegateName, void())
```

<a id="sym-911902"></a>

## UText3DComponent::OnTextGenerated

Plugins/VirtualProduction/Text3D/Source/Text3D/Public/Text3DComponent.h, строка 54 · function

```
FTextGeneratedNative::RegistrationType & UText3DComponent::OnTextGenerated()
```

Границы Ctags · строки 54–57

```
56 Возвращает TextGeneratedNativeDelegate
```

<a id="sym-911903"></a>

## UText3DComponent::DECLARE_MULTICAST_DELEGATE_TwoParams

Plugins/VirtualProduction/Text3D/Source/Text3D/Public/Text3DComponent.h, строка 59 · prototype

```
UText3DComponent::DECLARE_MULTICAST_DELEGATE_TwoParams(FTextUpdated,UText3DComponent *,EText3DRendererFlags)
```

Явное объявление · строки 59–59

```
Объявляет многоадресный делегат. Аргументы объявления — (FTextUpdated,UText3DComponent *,EText3DRendererFlags). Вызов макроса создаёт тип; выполнение привязанных обработчиков происходит при обращении к экземпляру делегата.
Source/Runtime/Core/Public/Delegates/DelegateCombinations.h:58  UE_PRIVATE_DECLARE_MULTICAST_DELEGATE(DelegateName, void(Param1Type, Param2Type))
```

<a id="sym-911904"></a>

## UText3DComponent::OnTextPostUpdate

Plugins/VirtualProduction/Text3D/Source/Text3D/Public/Text3DComponent.h, строка 60 · function

```
FTextUpdated::RegistrationType & UText3DComponent::OnTextPostUpdate()
```

Границы Ctags · строки 60–63

```
62 Возвращает TextPostUpdateDelegate
```

<a id="sym-911905"></a>

## UText3DComponent::OnTextPreUpdate

Plugins/VirtualProduction/Text3D/Source/Text3D/Public/Text3DComponent.h, строка 65 · function

```
FTextUpdated::RegistrationType & UText3DComponent::OnTextPreUpdate()
```

Границы Ctags · строки 65–68

```
67 Возвращает TextPreUpdateDelegate
```

<a id="sym-911906"></a>

## UText3DComponent::GetText

Plugins/VirtualProduction/Text3D/Source/Text3D/Public/Text3DComponent.h, строка 72 · function

```
const FText & UText3DComponent::GetText() const
```

Границы Ctags · строки 72–75

```
74 Возвращает Text
```

<a id="sym-911907"></a>

## UText3DComponent::SetText

Plugins/VirtualProduction/Text3D/Source/Text3D/Public/Text3DComponent.h, строка 79 · prototype

```
void UText3DComponent::SetText(const FText & Value)
```

[Разбор связанной реализации](symbols-0912.md#sym-911305)

Комментарий исходника

```
Set the text value and signal the primitives to be rebuilt
```

<a id="sym-911908"></a>

## UText3DComponent::GetFormattedText

Plugins/VirtualProduction/Text3D/Source/Text3D/Public/Text3DComponent.h, строка 86 · prototype

```
const FText & UText3DComponent::GetFormattedText() const
```

[Разбор связанной реализации](symbols-0912.md#sym-911304)

Комментарий исходника

```
Returns the Text property, after being formatted by the FormatText virtual function.
If FormatText is not overriden, the return FText will be the same as the Text property.
```

<a id="sym-911909"></a>

## UText3DComponent::SetEnforceUpperCase

Plugins/VirtualProduction/Text3D/Source/Text3D/Public/Text3DComponent.h, строка 89 · prototype

```
void UText3DComponent::SetEnforceUpperCase(bool bInEnforceUpperCase)
```

[Разбор связанной реализации](symbols-0912.md#sym-911306)

<a id="sym-911910"></a>

## UText3DComponent::GetEnforceUpperCase

Plugins/VirtualProduction/Text3D/Source/Text3D/Public/Text3DComponent.h, строка 92 · function

```
bool UText3DComponent::GetEnforceUpperCase() const
```

AST · строки 92–95

```
94 Возвращает bEnforceUpperCase
```

<a id="sym-911911"></a>

## UText3DComponent::GetFont

Plugins/VirtualProduction/Text3D/Source/Text3D/Public/Text3DComponent.h, строка 99 · function

```
UFont * UText3DComponent::GetFont() const
```

AST · строки 99–102

```
101 Возвращает Font
```

<a id="sym-911912"></a>

## UText3DComponent::SetFont

Plugins/VirtualProduction/Text3D/Source/Text3D/Public/Text3DComponent.h, строка 106 · prototype

```
void UText3DComponent::SetFont(UFont * InFont)
```

[Разбор связанной реализации](symbols-0912.md#sym-911307)

Комментарий исходника

```
Set the text font and signal the primitives to be rebuilt
```

<a id="sym-911913"></a>

## UText3DComponent::SetFontSize

Plugins/VirtualProduction/Text3D/Source/Text3D/Public/Text3DComponent.h, строка 110 · prototype

```
void UText3DComponent::SetFontSize(float InSize)
```

[Разбор связанной реализации](symbols-0912.md#sym-911308)

Комментарий исходника

```
Set the text font size
```

<a id="sym-911914"></a>

## UText3DComponent::GetFontSize

Plugins/VirtualProduction/Text3D/Source/Text3D/Public/Text3DComponent.h, строка 113 · prototype

```
float UText3DComponent::GetFontSize() const
```

[Разбор связанной реализации](symbols-0912.md#sym-911309)

<a id="sym-911915"></a>

## UText3DComponent::SetHasOutline

Plugins/VirtualProduction/Text3D/Source/Text3D/Public/Text3DComponent.h, строка 117 · prototype

```
void UText3DComponent::SetHasOutline(const bool bValue)
```

[Разбор связанной реализации](symbols-0912.md#sym-911310)

Комментарий исходника

```
Set whether an outline is applied.
```

<a id="sym-911916"></a>

## UText3DComponent::SetOutlineExpand

Plugins/VirtualProduction/Text3D/Source/Text3D/Public/Text3DComponent.h, строка 121 · prototype

```
void UText3DComponent::SetOutlineExpand(const float Value)
```

[Разбор связанной реализации](symbols-0912.md#sym-911311)

Комментарий исходника

```
Set the outline width.
```

<a id="sym-911917"></a>

## UText3DComponent::SetExtrude

Plugins/VirtualProduction/Text3D/Source/Text3D/Public/Text3DComponent.h, строка 125 · prototype

```
void UText3DComponent::SetExtrude(const float Value)
```

[Разбор связанной реализации](symbols-0912.md#sym-911312)

Комментарий исходника

```
Set the text extrusion size and signal the primitives to be rebuilt
```

<a id="sym-911918"></a>

## UText3DComponent::SetBevel

Plugins/VirtualProduction/Text3D/Source/Text3D/Public/Text3DComponent.h, строка 129 · prototype

```
void UText3DComponent::SetBevel(const float Value)
```

[Разбор связанной реализации](symbols-0912.md#sym-911313)

Комментарий исходника

```
Set the 3d bevel value
```

<a id="sym-911919"></a>

## UText3DComponent::SetBevelType

Plugins/VirtualProduction/Text3D/Source/Text3D/Public/Text3DComponent.h, строка 133 · prototype

```
void UText3DComponent::SetBevelType(const EText3DBevelType Value)
```

[Разбор связанной реализации](symbols-0912.md#sym-911314)

Комментарий исходника

```
Set the 3d bevel type
```

<a id="sym-911920"></a>

## UText3DComponent::SetBevelSegments

Plugins/VirtualProduction/Text3D/Source/Text3D/Public/Text3DComponent.h, строка 137 · prototype

```
void UText3DComponent::SetBevelSegments(const int32 Value)
```

[Разбор связанной реализации](symbols-0912.md#sym-911315)

Комментарий исходника

```
Set the amount of segments that will be used to tessellate the Bevel
```

<a id="sym-911921"></a>

## UText3DComponent::GetFrontMaterial

Plugins/VirtualProduction/Text3D/Source/Text3D/Public/Text3DComponent.h, строка 140 · prototype

```
UMaterialInterface * UText3DComponent::GetFrontMaterial() const
```

[Разбор связанной реализации](symbols-0912.md#sym-911319)

Комментарий исходника

```
Get the text front material
```

<a id="sym-911922"></a>

## UText3DComponent::SetFrontMaterial

Plugins/VirtualProduction/Text3D/Source/Text3D/Public/Text3DComponent.h, строка 144 · prototype

```
void UText3DComponent::SetFrontMaterial(UMaterialInterface * Value)
```

[Разбор связанной реализации](symbols-0912.md#sym-911320)

Комментарий исходника

```
Set the text front material
```

<a id="sym-911923"></a>

## UText3DComponent::GetBevelMaterial

Plugins/VirtualProduction/Text3D/Source/Text3D/Public/Text3DComponent.h, строка 147 · prototype

```
UMaterialInterface * UText3DComponent::GetBevelMaterial() const
```

[Разбор связанной реализации](symbols-0912.md#sym-911318)

Комментарий исходника

```
Get the text bevel material
```

<a id="sym-911924"></a>

## UText3DComponent::SetBevelMaterial

Plugins/VirtualProduction/Text3D/Source/Text3D/Public/Text3DComponent.h, строка 151 · prototype

```
void UText3DComponent::SetBevelMaterial(UMaterialInterface * Value)
```

[Разбор связанной реализации](symbols-0912.md#sym-911321)

Комментарий исходника

```
Set the text bevel material
```

<a id="sym-911925"></a>

## UText3DComponent::GetExtrudeMaterial

Plugins/VirtualProduction/Text3D/Source/Text3D/Public/Text3DComponent.h, строка 154 · prototype

```
UMaterialInterface * UText3DComponent::GetExtrudeMaterial() const
```

[Разбор связанной реализации](symbols-0912.md#sym-911317)

Комментарий исходника

```
Get the text extrude material
```

<a id="sym-911926"></a>

## UText3DComponent::SetExtrudeMaterial

Plugins/VirtualProduction/Text3D/Source/Text3D/Public/Text3DComponent.h, строка 158 · prototype

```
void UText3DComponent::SetExtrudeMaterial(UMaterialInterface * Value)
```

[Разбор связанной реализации](symbols-0912.md#sym-911322)

Комментарий исходника

```
Set the text extrude material
```

<a id="sym-911927"></a>

## UText3DComponent::GetBackMaterial

Plugins/VirtualProduction/Text3D/Source/Text3D/Public/Text3DComponent.h, строка 161 · prototype

```
UMaterialInterface * UText3DComponent::GetBackMaterial() const
```

[Разбор связанной реализации](symbols-0912.md#sym-911316)

Комментарий исходника

```
Get the text back material
```

<a id="sym-911928"></a>

## UText3DComponent::SetBackMaterial

Plugins/VirtualProduction/Text3D/Source/Text3D/Public/Text3DComponent.h, строка 165 · prototype

```
void UText3DComponent::SetBackMaterial(UMaterialInterface * Value)
```

[Разбор связанной реализации](symbols-0912.md#sym-911323)

Комментарий исходника

```
Set the text back material
```

<a id="sym-911929"></a>

## UText3DComponent::GetKerning

Plugins/VirtualProduction/Text3D/Source/Text3D/Public/Text3DComponent.h, строка 168 · prototype

```
float UText3DComponent::GetKerning() const
```

[Разбор связанной реализации](symbols-0912.md#sym-911324)

Комментарий исходника

```
Get the kerning value and signal the primitives to be rebuilt
```

<a id="sym-911930"></a>

## UText3DComponent::SetKerning

Plugins/VirtualProduction/Text3D/Source/Text3D/Public/Text3DComponent.h, строка 172 · prototype

```
void UText3DComponent::SetKerning(const float Value)
```

[Разбор связанной реализации](symbols-0912.md#sym-911337)

Комментарий исходника

```
Set the kerning value and signal the primitives to be rebuilt
```

<a id="sym-911931"></a>

## UText3DComponent::GetLineSpacing

Plugins/VirtualProduction/Text3D/Source/Text3D/Public/Text3DComponent.h, строка 175 · prototype

```
float UText3DComponent::GetLineSpacing() const
```

[Разбор связанной реализации](symbols-0912.md#sym-911338)

Комментарий исходника

```
Get the line spacing value and signal the primitives to be rebuilt
```

<a id="sym-911932"></a>

## UText3DComponent::SetLineSpacing

Plugins/VirtualProduction/Text3D/Source/Text3D/Public/Text3DComponent.h, строка 179 · prototype

```
void UText3DComponent::SetLineSpacing(const float Value)
```

[Разбор связанной реализации](symbols-0912.md#sym-911339)

Комментарий исходника

```
Set the line spacing value and signal the primitives to be rebuilt
```

<a id="sym-911933"></a>

## UText3DComponent::GetWordSpacing

Plugins/VirtualProduction/Text3D/Source/Text3D/Public/Text3DComponent.h, строка 182 · prototype

```
float UText3DComponent::GetWordSpacing() const
```

[Разбор связанной реализации](symbols-0912.md#sym-911340)

Комментарий исходника

```
Get the word spacing value and signal the primitives to be rebuilt
```

<a id="sym-911934"></a>

## UText3DComponent::SetWordSpacing

Plugins/VirtualProduction/Text3D/Source/Text3D/Public/Text3DComponent.h, строка 186 · prototype

```
void UText3DComponent::SetWordSpacing(const float Value)
```

[Разбор связанной реализации](symbols-0912.md#sym-911341)

Комментарий исходника

```
Set the word spacing value and signal the primitives to be rebuilt
```

<a id="sym-911935"></a>

## UText3DComponent::GetHorizontalAlignment

Plugins/VirtualProduction/Text3D/Source/Text3D/Public/Text3DComponent.h, строка 189 · prototype

```
EText3DHorizontalTextAlignment UText3DComponent::GetHorizontalAlignment() const
```

[Разбор связанной реализации](symbols-0912.md#sym-911342)

Комментарий исходника

```
Get the horizontal alignment value and signal the primitives to be rebuilt
```

<a id="sym-911936"></a>

## UText3DComponent::SetHorizontalAlignment

Plugins/VirtualProduction/Text3D/Source/Text3D/Public/Text3DComponent.h, строка 193 · prototype

```
void UText3DComponent::SetHorizontalAlignment(const EText3DHorizontalTextAlignment value)
```

[Разбор связанной реализации](symbols-0912.md#sym-911343)

Комментарий исходника

```
Set the horizontal alignment value and signal the primitives to be rebuilt
```

<a id="sym-911937"></a>

## UText3DComponent::GetVerticalAlignment

Plugins/VirtualProduction/Text3D/Source/Text3D/Public/Text3DComponent.h, строка 196 · prototype

```
EText3DVerticalTextAlignment UText3DComponent::GetVerticalAlignment() const
```

[Разбор связанной реализации](symbols-0912.md#sym-911344)

Комментарий исходника

```
Get the vertical alignment and signal the primitives to be rebuilt
```

<a id="sym-911938"></a>

## UText3DComponent::SetVerticalAlignment

Plugins/VirtualProduction/Text3D/Source/Text3D/Public/Text3DComponent.h, строка 200 · prototype

```
void UText3DComponent::SetVerticalAlignment(const EText3DVerticalTextAlignment value)
```

[Разбор связанной реализации](symbols-0912.md#sym-911345)

Комментарий исходника

```
Set the vertical alignment and signal the primitives to be rebuilt
```

<a id="sym-911939"></a>

## UText3DComponent::HasMaxWidth

Plugins/VirtualProduction/Text3D/Source/Text3D/Public/Text3DComponent.h, строка 203 · prototype

```
bool UText3DComponent::HasMaxWidth() const
```

[Разбор связанной реализации](symbols-0912.md#sym-911346)

Комментарий исходника

```
Whether a maximum width is specified
```

<a id="sym-911940"></a>

## UText3DComponent::SetHasMaxWidth

Plugins/VirtualProduction/Text3D/Source/Text3D/Public/Text3DComponent.h, строка 207 · prototype

```
void UText3DComponent::SetHasMaxWidth(const bool Value)
```

[Разбор связанной реализации](symbols-0912.md#sym-911347)

Комментарий исходника

```
Enable / Disable a Maximum Width
```

<a id="sym-911941"></a>

## UText3DComponent::GetMaxWidth

Plugins/VirtualProduction/Text3D/Source/Text3D/Public/Text3DComponent.h, строка 210 · prototype

```
float UText3DComponent::GetMaxWidth() const
```

[Разбор связанной реализации](symbols-0912.md#sym-911348)

Комментарий исходника

```
Get the Maximum Width - If width is larger, mesh will scale down to fit MaxWidth value
```

<a id="sym-911942"></a>

## UText3DComponent::SetMaxWidth

Plugins/VirtualProduction/Text3D/Source/Text3D/Public/Text3DComponent.h, строка 214 · prototype

```
void UText3DComponent::SetMaxWidth(const float Value)
```

[Разбор связанной реализации](symbols-0912.md#sym-911349)

Комментарий исходника

```
Set the Maximum Width - If width is larger, mesh will scale down to fit MaxWidth value
```

<a id="sym-911943"></a>

## UText3DComponent::GetMaxWidthHandling

Plugins/VirtualProduction/Text3D/Source/Text3D/Public/Text3DComponent.h, строка 217 · prototype

```
EText3DMaxWidthHandling UText3DComponent::GetMaxWidthHandling() const
```

[Разбор связанной реализации](symbols-0912.md#sym-911350)

Комментарий исходника

```
Get the Maximum Width Handling - Whether to wrap before scaling when the text size reaches the max width
```

<a id="sym-911944"></a>

## UText3DComponent::SetMaxWidthHandling

Plugins/VirtualProduction/Text3D/Source/Text3D/Public/Text3DComponent.h, строка 221 · prototype

```
void UText3DComponent::SetMaxWidthHandling(const EText3DMaxWidthHandling Value)
```

[Разбор связанной реализации](symbols-0912.md#sym-911351)

Комментарий исходника

```
Set the Maximum Width Handling - Whether to wrap before scaling when the text size reaches the max width
```

<a id="sym-911945"></a>

## UText3DComponent::HasMaxHeight

Plugins/VirtualProduction/Text3D/Source/Text3D/Public/Text3DComponent.h, строка 224 · prototype

```
bool UText3DComponent::HasMaxHeight() const
```

[Разбор связанной реализации](symbols-0912.md#sym-911352)

Комментарий исходника

```
Whether a maximum height is specified
```

<a id="sym-911946"></a>

## UText3DComponent::SetHasMaxHeight

Plugins/VirtualProduction/Text3D/Source/Text3D/Public/Text3DComponent.h, строка 228 · prototype

```
void UText3DComponent::SetHasMaxHeight(const bool Value)
```

[Разбор связанной реализации](symbols-0912.md#sym-911353)

Комментарий исходника

```
Enable / Disable a Maximum Height
```

<a id="sym-911947"></a>

## UText3DComponent::GetMaxHeight

Plugins/VirtualProduction/Text3D/Source/Text3D/Public/Text3DComponent.h, строка 231 · prototype

```
float UText3DComponent::GetMaxHeight() const
```

[Разбор связанной реализации](symbols-0912.md#sym-911354)

Комментарий исходника

```
Get the Maximum Height - If height is larger, mesh will scale down to fit MaxHeight value
```

<a id="sym-911948"></a>

## UText3DComponent::SetMaxHeight

Plugins/VirtualProduction/Text3D/Source/Text3D/Public/Text3DComponent.h, строка 235 · prototype

```
void UText3DComponent::SetMaxHeight(const float Value)
```

[Разбор связанной реализации](symbols-0912.md#sym-911355)

Комментарий исходника

```
Set the Maximum Height - If height is larger, mesh will scale down to fit MaxHeight value
```

<a id="sym-911949"></a>

## UText3DComponent::ScalesProportionally

Plugins/VirtualProduction/Text3D/Source/Text3D/Public/Text3DComponent.h, строка 238 · prototype

```
bool UText3DComponent::ScalesProportionally() const
```

[Разбор связанной реализации](symbols-0912.md#sym-911356)

Комментарий исходника

```
Get if the mesh should scale proportionally when Max Width/Height is set
```

<a id="sym-911950"></a>

## UText3DComponent::SetScaleProportionally

Plugins/VirtualProduction/Text3D/Source/Text3D/Public/Text3DComponent.h, строка 242 · prototype

```
void UText3DComponent::SetScaleProportionally(const bool Value)
```

[Разбор связанной реализации](symbols-0912.md#sym-911357)

Комментарий исходника

```
Set if the mesh should scale proportionally when Max Width/Height is set
```

<a id="sym-911951"></a>

## UText3DComponent::CastsShadow

Plugins/VirtualProduction/Text3D/Source/Text3D/Public/Text3DComponent.h, строка 245 · prototype

```
bool UText3DComponent::CastsShadow() const
```

[Разбор связанной реализации](symbols-0912.md#sym-911358)

Комментарий исходника

```
Get the value of CastShadow.
```

<a id="sym-911952"></a>

## UText3DComponent::SetCastShadow

Plugins/VirtualProduction/Text3D/Source/Text3D/Public/Text3DComponent.h, строка 249 · prototype

```
void UText3DComponent::SetCastShadow(bool NewCastShadow)
```

[Разбор связанной реализации](symbols-0912.md#sym-911359)

Комментарий исходника

```
Set the value of CastShadow.
```

<a id="sym-911953"></a>

## UText3DComponent::GetBounds

Plugins/VirtualProduction/Text3D/Source/Text3D/Public/Text3DComponent.h, строка 253 · prototype

```
void UText3DComponent::GetBounds(FVector & Origin,FVector & BoxExtent) const
```

[Разбор связанной реализации](symbols-0912.md#sym-911375)

Комментарий исходника

```
Get whole text rendered bounds
```

<a id="sym-911954"></a>

## UText3DComponent::GetBounds

Plugins/VirtualProduction/Text3D/Source/Text3D/Public/Text3DComponent.h, строка 256 · prototype

```
FBox UText3DComponent::GetBounds() const
```

[Разбор связанной реализации](symbols-0912.md#sym-911376)

Комментарий исходника

```
Get whole text rendered bounds
```

<a id="sym-911955"></a>

## UText3DComponent::GetTypeface

Plugins/VirtualProduction/Text3D/Source/Text3D/Public/Text3DComponent.h, строка 260 · function

```
FName UText3DComponent::GetTypeface() const
```

AST · строки 260–263

```
262 Возвращает Typeface
```

<a id="sym-911956"></a>

## UText3DComponent::SetTypeface

Plugins/VirtualProduction/Text3D/Source/Text3D/Public/Text3DComponent.h, строка 267 · prototype

```
void UText3DComponent::SetTypeface(const FName InTypeface)
```

[Разбор связанной реализации](symbols-0912.md#sym-911360)

Комментарий исходника

```
Set the typeface
```

<a id="sym-911957"></a>

## UText3DComponent::RefreshTypeface

Plugins/VirtualProduction/Text3D/Source/Text3D/Public/Text3DComponent.h, строка 269 · prototype

```
void UText3DComponent::RefreshTypeface()
```

[Разбор связанной реализации](symbols-0912.md#sym-911287)

<a id="sym-911958"></a>

## UText3DComponent::SetTextRendererClass

Plugins/VirtualProduction/Text3D/Source/Text3D/Public/Text3DComponent.h, строка 272 · prototype

```
void UText3DComponent::SetTextRendererClass(const TSubclassOf<UText3DRendererBase> & InClass)
```

[Разбор связанной реализации](symbols-0912.md#sym-911361)

<a id="sym-911959"></a>

## UText3DComponent::GetTextRendererClass

Plugins/VirtualProduction/Text3D/Source/Text3D/Public/Text3DComponent.h, строка 275 · function

```
TSubclassOf<UText3DRendererBase> UText3DComponent::GetTextRendererClass() const
```

AST · строки 275–278

```
277 Возвращает TextRendererClass
```

<a id="sym-911960"></a>

## UText3DComponent::GetStatistics

Plugins/VirtualProduction/Text3D/Source/Text3D/Public/Text3DComponent.h, строка 280 · function

```
const FText3DStatistics & UText3DComponent::GetStatistics() const
```

Границы Ctags · строки 280–283

```
282 Возвращает Statistics
```

<a id="sym-911961"></a>

## UText3DComponent::RequestUpdate

Plugins/VirtualProduction/Text3D/Source/Text3D/Public/Text3DComponent.h, строка 285 · prototype

```
void UText3DComponent::RequestUpdate(EText3DRendererFlags InFlags,bool bInImmediateUpdate=false)
```

[Разбор связанной реализации](symbols-0912.md#sym-911282)

<a id="sym-911962"></a>

## UText3DComponent::GetTypeFaceIndex

Plugins/VirtualProduction/Text3D/Source/Text3D/Public/Text3DComponent.h, строка 287 · prototype

```
int32 UText3DComponent::GetTypeFaceIndex() const
```

[Разбор связанной реализации](symbols-0912.md#sym-911283)

<a id="sym-911963"></a>

## UText3DComponent::GetTypeFaceEntry

Plugins/VirtualProduction/Text3D/Source/Text3D/Public/Text3DComponent.h, строка 289 · prototype

```
const FTypefaceEntry * UText3DComponent::GetTypeFaceEntry() const
```

[Разбор связанной реализации](symbols-0912.md#sym-911284)

<a id="sym-911964"></a>

## UText3DComponent::GetTextRenderer

Plugins/VirtualProduction/Text3D/Source/Text3D/Public/Text3DComponent.h, строка 291 · prototype

```
UText3DRendererBase * UText3DComponent::GetTextRenderer() const
```

[Разбор связанной реализации](symbols-0912.md#sym-911325)

<a id="sym-911965"></a>

## UText3DComponent::GetTextRenderer

Plugins/VirtualProduction/Text3D/Source/Text3D/Public/Text3DComponent.h, строка 294 · prototype

```
UText3DRendererBase * UText3DComponent::GetTextRenderer(TSubclassOf<UText3DRendererBase> InRendererClass) const
```

[Разбор связанной реализации](symbols-0912.md#sym-911326)

<a id="sym-911966"></a>

## UText3DComponent::GetTokenExtension

Plugins/VirtualProduction/Text3D/Source/Text3D/Public/Text3DComponent.h, строка 297 · prototype

```
UText3DTokenExtensionBase * UText3DComponent::GetTokenExtension(TSubclassOf<UText3DTokenExtensionBase> InExtensionClass)
```

[Разбор связанной реализации](symbols-0912.md#sym-911327)

<a id="sym-911967"></a>

## UText3DComponent::GetTokenExtension

Plugins/VirtualProduction/Text3D/Source/Text3D/Public/Text3DComponent.h, строка 299 · function

```
UText3DTokenExtensionBase * UText3DComponent::GetTokenExtension() const
```

AST · строки 299–302

```
301 Возвращает TokenExtension
```

<a id="sym-911968"></a>

## UText3DComponent::GetCastedTokenExtension

Plugins/VirtualProduction/Text3D/Source/Text3D/Public/Text3DComponent.h, строка 305 · function

```
T * UText3DComponent::GetCastedTokenExtension() const
```

AST · строки 305–308

```
307 Возвращает Cast<T>(TokenExtension)
```

<a id="sym-911969"></a>

## UText3DComponent::GetStyleExtension

Plugins/VirtualProduction/Text3D/Source/Text3D/Public/Text3DComponent.h, строка 311 · prototype

```
UText3DStyleExtensionBase * UText3DComponent::GetStyleExtension(TSubclassOf<UText3DStyleExtensionBase> InExtensionClass)
```

[Разбор связанной реализации](symbols-0912.md#sym-911328)

<a id="sym-911970"></a>

## UText3DComponent::GetStyleExtension

Plugins/VirtualProduction/Text3D/Source/Text3D/Public/Text3DComponent.h, строка 313 · function

```
UText3DStyleExtensionBase * UText3DComponent::GetStyleExtension() const
```

AST · строки 313–316

```
315 Возвращает StyleExtension
```

<a id="sym-911971"></a>

## UText3DComponent::GetCastedStyleExtension

Plugins/VirtualProduction/Text3D/Source/Text3D/Public/Text3DComponent.h, строка 319 · function

```
T * UText3DComponent::GetCastedStyleExtension() const
```

AST · строки 319–322

```
321 Возвращает Cast<T>(StyleExtension)
```

<a id="sym-911972"></a>

## UText3DComponent::GetLayoutExtension

Plugins/VirtualProduction/Text3D/Source/Text3D/Public/Text3DComponent.h, строка 325 · prototype

```
UText3DLayoutExtensionBase * UText3DComponent::GetLayoutExtension(TSubclassOf<UText3DLayoutExtensionBase> InExtensionClass)
```

[Разбор связанной реализации](symbols-0912.md#sym-911329)

<a id="sym-911973"></a>

## UText3DComponent::GetLayoutExtension

Plugins/VirtualProduction/Text3D/Source/Text3D/Public/Text3DComponent.h, строка 327 · function

```
UText3DLayoutExtensionBase * UText3DComponent::GetLayoutExtension() const
```

AST · строки 327–330

```
329 Возвращает LayoutExtension
```

<a id="sym-911974"></a>

## UText3DComponent::GetCastedLayoutExtension

Plugins/VirtualProduction/Text3D/Source/Text3D/Public/Text3DComponent.h, строка 333 · function

```
T * UText3DComponent::GetCastedLayoutExtension() const
```

AST · строки 333–336

```
335 Возвращает Cast<T>(LayoutExtension)
```

<a id="sym-911975"></a>

## UText3DComponent::GetMaterialExtension

Plugins/VirtualProduction/Text3D/Source/Text3D/Public/Text3DComponent.h, строка 339 · prototype

```
UText3DMaterialExtensionBase * UText3DComponent::GetMaterialExtension(TSubclassOf<UText3DMaterialExtensionBase> InExtensionClass)
```

[Разбор связанной реализации](symbols-0912.md#sym-911330)

<a id="sym-911976"></a>

## UText3DComponent::GetMaterialExtension

Plugins/VirtualProduction/Text3D/Source/Text3D/Public/Text3DComponent.h, строка 341 · function

```
UText3DMaterialExtensionBase * UText3DComponent::GetMaterialExtension() const
```

AST · строки 341–344

```
343 Возвращает MaterialExtension
```

<a id="sym-911977"></a>

## UText3DComponent::GetCastedMaterialExtension

Plugins/VirtualProduction/Text3D/Source/Text3D/Public/Text3DComponent.h, строка 347 · function

```
T * UText3DComponent::GetCastedMaterialExtension() const
```

AST · строки 347–350

```
349 Возвращает Cast<T>(MaterialExtension)
```

<a id="sym-911978"></a>

## UText3DComponent::GetGeometryExtension

Plugins/VirtualProduction/Text3D/Source/Text3D/Public/Text3DComponent.h, строка 353 · prototype

```
UText3DGeometryExtensionBase * UText3DComponent::GetGeometryExtension(TSubclassOf<UText3DGeometryExtensionBase> InExtensionClass)
```

[Разбор связанной реализации](symbols-0912.md#sym-911331)

<a id="sym-911979"></a>

## UText3DComponent::GetGeometryExtension

Plugins/VirtualProduction/Text3D/Source/Text3D/Public/Text3DComponent.h, строка 355 · function

```
UText3DGeometryExtensionBase * UText3DComponent::GetGeometryExtension() const
```

AST · строки 355–358

```
357 Возвращает GeometryExtension
```

<a id="sym-911980"></a>

## UText3DComponent::GetCastedGeometryExtension

Plugins/VirtualProduction/Text3D/Source/Text3D/Public/Text3DComponent.h, строка 361 · function

```
T * UText3DComponent::GetCastedGeometryExtension() const
```

AST · строки 361–364

```
363 Возвращает Cast<T>(GeometryExtension)
```

<a id="sym-911981"></a>

## UText3DComponent::GetRenderingExtension

Plugins/VirtualProduction/Text3D/Source/Text3D/Public/Text3DComponent.h, строка 367 · prototype

```
UText3DRenderingExtensionBase * UText3DComponent::GetRenderingExtension(TSubclassOf<UText3DRenderingExtensionBase> InExtensionClass)
```

[Разбор связанной реализации](symbols-0912.md#sym-911332)

<a id="sym-911982"></a>

## UText3DComponent::GetRenderingExtension

Plugins/VirtualProduction/Text3D/Source/Text3D/Public/Text3DComponent.h, строка 369 · function

```
UText3DRenderingExtensionBase * UText3DComponent::GetRenderingExtension() const
```

AST · строки 369–372

```
371 Возвращает RenderingExtension
```

<a id="sym-911983"></a>

## UText3DComponent::GetCastedRenderingExtension

Plugins/VirtualProduction/Text3D/Source/Text3D/Public/Text3DComponent.h, строка 375 · function

```
T * UText3DComponent::GetCastedRenderingExtension() const
```

AST · строки 375–378

```
377 Возвращает Cast<T>(RenderingExtension)
```

<a id="sym-911984"></a>

## UText3DComponent::GetLayoutEffects

Plugins/VirtualProduction/Text3D/Source/Text3D/Public/Text3DComponent.h, строка 381 · prototype

```
TArray<UText3DLayoutEffectBase * > UText3DComponent::GetLayoutEffects(TSubclassOf<UText3DLayoutEffectBase> InEffectClass)
```

[Разбор связанной реализации](symbols-0912.md#sym-911333)

<a id="sym-911985"></a>

## UText3DComponent::GetLayoutEffects

Plugins/VirtualProduction/Text3D/Source/Text3D/Public/Text3DComponent.h, строка 383 · function

```
TConstArrayView<UText3DLayoutEffectBase * > UText3DComponent::GetLayoutEffects() const
```

AST · строки 383–386

```
385 Возвращает LayoutEffects
```

<a id="sym-911986"></a>

## UText3DComponent::GetCharacterExtension

Plugins/VirtualProduction/Text3D/Source/Text3D/Public/Text3DComponent.h, строка 388 · function

```
UText3DCharacterExtensionBase * UText3DComponent::GetCharacterExtension() const
```

AST · строки 388–391

```
390 Возвращает CharacterExtension
```

<a id="sym-911987"></a>

## UText3DComponent::GetCastedCharacterExtension

Plugins/VirtualProduction/Text3D/Source/Text3D/Public/Text3DComponent.h, строка 394 · function

```
T * UText3DComponent::GetCastedCharacterExtension() const
```

AST · строки 394–397

```
396 Возвращает Cast<T>(CharacterExtension)
```

<a id="sym-911988"></a>

## UText3DComponent::GetCharacterCount

Plugins/VirtualProduction/Text3D/Source/Text3D/Public/Text3DComponent.h, строка 399 · prototype

```
uint16 UText3DComponent::GetCharacterCount() const
```

[Разбор связанной реализации](symbols-0912.md#sym-911334)

<a id="sym-911989"></a>

## UText3DComponent::GetCharacter

Plugins/VirtualProduction/Text3D/Source/Text3D/Public/Text3DComponent.h, строка 401 · prototype

```
UText3DCharacterBase * UText3DComponent::GetCharacter(uint16 InCharacterIndex) const
```

[Разбор связанной реализации](symbols-0912.md#sym-911335)

<a id="sym-911990"></a>

## UText3DComponent::GetCastedCharacter

Plugins/VirtualProduction/Text3D/Source/Text3D/Public/Text3DComponent.h, строка 404 · function

```
T * UText3DComponent::GetCastedCharacter(uint16 InCharacterIndex) const
```

AST · строки 404–407

```
406 Возвращает Cast<T>(GetCharacter(InCharacterIndex))
```

<a id="sym-911991"></a>

## UText3DComponent::ForEachCharacter

Plugins/VirtualProduction/Text3D/Source/Text3D/Public/Text3DComponent.h, строка 409 · prototype

```
void UText3DComponent::ForEachCharacter(const TFunctionRef<void (UText3DCharacterBase *,uint16,uint16)> & InFunctor) const
```

[Разбор связанной реализации](symbols-0912.md#sym-911336)

<a id="sym-911992"></a>

## UText3DComponent::ForEachCastedCharacter

Plugins/VirtualProduction/Text3D/Source/Text3D/Public/Text3DComponent.h, строка 412 · function

```
void UText3DComponent::ForEachCastedCharacter(const TFunctionRef<void (T *,uint16,uint16)> & InFunctor) const
```

AST · строки 412–418

```
414 Вызывает ForEachCharacter([&InFunctor](UText3DCharacterBase* InCharacter, uint16 InCharacterIndex, uint16 InCharacterCount) { InFunctor(Cast<T>(InCharacter), InCharacterIndex, InCharacterCount); })
```

<a id="sym-911993"></a>

## UText3DComponent::ForEachCastedCharacter::__anon8bd03edc0102

Plugins/VirtualProduction/Text3D/Source/Text3D/Public/Text3DComponent.h, строка 415 · function

```
UText3DComponent::ForEachCastedCharacter::__anon8bd03edc0102(UText3DCharacterBase* InCharacter, uint16 InCharacterIndex, uint16 InCharacterCount)
```

Лямбда AST · строки 415–417

```
414 Захват лямбды — [&InFunctor]
416 Вызывает InFunctor(Cast<T>(InCharacter), InCharacterIndex, InCharacterCount)
```

<a id="sym-911994"></a>

## UText3DComponent::GatherExtensions

Plugins/VirtualProduction/Text3D/Source/Text3D/Public/Text3DComponent.h, строка 421 · prototype

```
bool UText3DComponent::GatherExtensions(TAdderReserverRef<UText3DExtensionBase * > OutExtensions) const
```

[Разбор связанной реализации](symbols-0912.md#sym-911367)

Комментарий исходника

```
Retrieves all the extensions for this component (not sorted)
```

<a id="sym-911995"></a>

## UText3DComponent::BeginBuild

Plugins/VirtualProduction/Text3D/Source/Text3D/Public/Text3DComponent.h, строка 424 · prototype

```
bool UText3DComponent::BeginBuild(TNotNull<EText3DRendererFlags * > InOutFlags)
```

[Разбор связанной реализации](symbols-0912.md#sym-911368)

Комментарий исходника

```
Prepares the component for a build
```

<a id="sym-911996"></a>

## UText3DComponent::FinishBuild

Plugins/VirtualProduction/Text3D/Source/Text3D/Public/Text3DComponent.h, строка 427 · prototype

```
void UText3DComponent::FinishBuild(EText3DRendererFlags InFlags)
```

[Разбор связанной реализации](symbols-0912.md#sym-911369)

Комментарий исходника

```
Called when the text has finished building
```

<a id="sym-911997"></a>

## UText3DComponent::CancelBuild

Plugins/VirtualProduction/Text3D/Source/Text3D/Public/Text3DComponent.h, строка 430 · prototype

```
void UText3DComponent::CancelBuild()
```

[Разбор связанной реализации](symbols-0912.md#sym-911370)

Комментарий исходника

```
Called when the build is cancelled
```

<a id="sym-911998"></a>

## UText3DComponent::GetUseBlockingBuild

Plugins/VirtualProduction/Text3D/Source/Text3D/Public/Text3DComponent.h, строка 438 · function

```
bool UText3DComponent::GetUseBlockingBuild() const
```

AST · строки 438–441

```
440 Возвращает bUseBlockingBuild
```

<a id="sym-911999"></a>

## UText3DComponent::SetUseBlockingBuild

Plugins/VirtualProduction/Text3D/Source/Text3D/Public/Text3DComponent.h, строка 449 · prototype

```
void UText3DComponent::SetUseBlockingBuild(bool bInUseBlockingBuild)
```

[Разбор связанной реализации](symbols-0912.md#sym-911371)

Комментарий исходника

```
Set whether to use blocking builds.
If true, the builds are blocking (non-incrementally). Otherwise builds are done incrementally. 
When true, this does not mean that the build will be executed immediately, just that when it does execute, it will be performed non-incrementally (i.e. finish in that same frame).
```

<a id="sym-912000"></a>

## UText3DComponent::OnVisibilityChanged

Plugins/VirtualProduction/Text3D/Source/Text3D/Public/Text3DComponent.h, строка 454 · prototype

```
void UText3DComponent::OnVisibilityChanged()
```

[Разбор связанной реализации](symbols-0912.md#sym-911372)

Комментарий исходника

```
Intercept and propagate a change on this component to all children.
```

