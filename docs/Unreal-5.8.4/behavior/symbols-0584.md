# Записи 583001–584000

[По модулям](README.md) · [Предыдущий том](symbols-0583.md) · [Следующий том](symbols-0585.md)

<a id="sym-583001"></a>

## FPCGPrimitiveDataVisualization::CollapseToDebugBasePointData

Plugins/PCG/Source/PCGEditor/Private/DataVisualizations/PCGVolumeDataVisualization.cpp, строка 24 · function

```
const UPCGBasePointData * FPCGPrimitiveDataVisualization::CollapseToDebugBasePointData(FPCGContext * Context,const UPCGData * Data) const
```

AST · строки 24–54

```
26 Объявляет — const UPCGSpatialData* SpatialData = Cast<UPCGSpatialData>(Data);
28 Если (!SpatialData)
30   Возвращает nullptr
35 Если (SpatialData->IsA<UPCGVolumeData>() || SpatialData->IsA<UPCGPrimitiveData>() || SpatialData->IsA<UPCGCollisionShapeData>() || SpatialData->IsA<UPCGCollisionWrapperData>())
37   Объявляет — const int32 NumPointsUpperBound = FMath::Max(1, GetDefault<UPCGEditorSettings>()->TargetNumPointsForDebug);
39   Объявляет — const FBox Bounds = SpatialData->GetBounds();
40   Объявляет — const double BoundsVolume = Bounds.GetVolume();
42   Объявляет — const double VoxelSize = FMath::Max(1.0, FMath::Pow(BoundsVolume / NumPointsUpperBound, 1.0 / 3.0));
44   Объявляет — PCGVolumeSampler::FVolumeSamplerParams SamplerParams;
45   Записывает в SamplerParams.VoxelSize значение FVector(VoxelSize, VoxelSize, VoxelSize)
46   Записывает в SamplerParams.Bounds значение Bounds
48   Возвращает PCGVolumeSampler::SampleVolume(Context, SpatialData, SamplerParams)
50 Иначе
52   Возвращает nullptr
```

<a id="sym-583002"></a>

## FPCGPrimitiveDataVisualization::GetViewportSetupFunc

Plugins/PCG/Source/PCGEditor/Private/DataVisualizations/PCGVolumeDataVisualization.cpp, строка 56 · function

```
FPCGSetupSceneFunc FPCGPrimitiveDataVisualization::GetViewportSetupFunc(const UPCGSettingsInterface * SettingsInterface,const UPCGData * Data) const
```

AST · строки 56–102

```
58 Возвращает [this, Data](FPCGSceneSetupParams& InOutParams) { check(InOutParams.Scene); check(InOutParams.EditorViewportClient); TArray<TObjectPtr<UPrimitiveComponent>> Components; TArray<FTransform> ComponentTransforms; GetComponentsAndTransforms(Data, Components, ComponentTransforms); if (Components.IsEmpty() || Components.Num() != ComponentTransforms.Num()) { return; } FBoxSphereBounds Bounds(EForceInit::ForceInit); bool bHasBounds = false; for(int Index = 0; Index < Components.Num(); ++Index) { TObjectPtr<UPrimitiveComponent> Component = Components[Index]; const FTransform& Transform = ComponentTransforms[Index]; if (GEditor->PreviewPlatform.GetEffectivePreviewFeatureLevel() <= ERHIFeatureLevel::ES3_1) { Component->SetMobility(EComponentMobility::Static); } InOutParams.ManagedResources.Add(Component); InOutParams.Scene->AddComponent(Component, Transform); if (bHasBounds) { Bounds = Bounds + Component->CalcBounds(Transform); } else { bHasBounds = true; Bounds = Component->CalcBounds(Transform); } } InOutParams.FocusBounds = Bounds; }
```

<a id="sym-583003"></a>

## FPCGPrimitiveDataVisualization::GetViewportSetupFunc::__anon37aec7160102

Plugins/PCG/Source/PCGEditor/Private/DataVisualizations/PCGVolumeDataVisualization.cpp, строка 59 · function

```
FPCGPrimitiveDataVisualization::GetViewportSetupFunc::__anon37aec7160102(FPCGSceneSetupParams& InOutParams)
```

Лямбда AST · строки 59–101

```
58 Захват лямбды — [this, Data]
60 Вызывает check(InOutParams.Scene)
61 Вызывает check(InOutParams.EditorViewportClient)
63 Объявляет — TArray<TObjectPtr<UPrimitiveComponent>> Components;
64 Объявляет — TArray<FTransform> ComponentTransforms;
66 Вызывает GetComponentsAndTransforms(Data, Components, ComponentTransforms)
68 Если (Components.IsEmpty() || Components.Num() != ComponentTransforms.Num())
70   Завершает вызов без значения
73 Объявляет — FBoxSphereBounds Bounds(EForceInit::ForceInit);
74 Объявляет — bool bHasBounds = false;
76 Цикл — for(int Index = 0; Index < Components.Num(); ++Index)
78   Объявляет — TObjectPtr<UPrimitiveComponent> Component = Components[Index];
79   Объявляет — const FTransform& Transform = ComponentTransforms[Index];
81   Если (GEditor->PreviewPlatform.GetEffectivePreviewFeatureLevel() <= ERHIFeatureLevel::ES3_1)
83     Вызывает Component->SetMobility(EComponentMobility::Static)
86   Вызывает InOutParams.ManagedResources.Add(Component)
87   Вызывает InOutParams.Scene->AddComponent(Component, Transform)
89   Если (bHasBounds)
91     Записывает в Bounds значение Bounds + Component->CalcBounds(Transform)
93   Иначе
95     Записывает в bHasBounds значение true
96     Записывает в Bounds значение Component->CalcBounds(Transform)
100 Записывает в InOutParams.FocusBounds значение Bounds
```

<a id="sym-583004"></a>

## FPCGPrimitiveDataVisualization::GetComponentsAndTransforms

Plugins/PCG/Source/PCGEditor/Private/DataVisualizations/PCGVolumeDataVisualization.cpp, строка 104 · function

```
void FPCGPrimitiveDataVisualization::GetComponentsAndTransforms(const UPCGData * InData,TArray<TObjectPtr<UPrimitiveComponent>> & OutComponents,TArray<FTransform> & OutComponentTransforms) const
```

AST · строки 104–121

```
106 Объявляет — const UPCGPrimitiveData* PrimitiveData = Cast<UPCGPrimitiveData>(InData);
108 Если (!PrimitiveData)
110   Завершает вызов без значения
113 Если (TStrongObjectPtr<UPrimitiveComponent> PrimitiveComponent = PrimitiveData->GetComponent().Pin())
115   Объявляет — TObjectPtr<UPCGCollisionVisComponent> VisComponent = NewObject<UPCGCollisionVisComponent>(GetTransientPackage(), NAME_None, RF_Transient);
116   Вызывает VisComponent->SetBodySetup(PrimitiveComponent->GetBodySetup())
118   Вызывает OutComponents.Add(VisComponent)
119   Вызывает OutComponentTransforms.Add(PrimitiveComponent->GetComponentToWorld())
```

<a id="sym-583005"></a>

## FPCGVolumeDataVisualization::GetComponentsAndTransforms

Plugins/PCG/Source/PCGEditor/Private/DataVisualizations/PCGVolumeDataVisualization.cpp, строка 123 · function

```
void FPCGVolumeDataVisualization::GetComponentsAndTransforms(const UPCGData * InData,TArray<TObjectPtr<UPrimitiveComponent>> & OutComponents,TArray<FTransform> & OutComponentTransforms) const
```

AST · строки 123–150

```
125 Объявляет — const UPCGVolumeData* VolumeData = Cast<UPCGVolumeData>(InData);
127 Если (!VolumeData)
129   Завершает вызов без значения
132 Если (FBodyInstance* Instance = VolumeData->VolumeBodyInstance)
134   Объявляет — TObjectPtr<UPCGCollisionVisComponent> VisComponent = NewObject<UPCGCollisionVisComponent>(GetTransientPackage(), NAME_None, RF_Transient);
135   Вызывает VisComponent->SetBodySetup(Instance->GetBodySetup())
137   Вызывает OutComponents.Add(VisComponent)
138   Вызывает OutComponentTransforms.Add(Instance->GetUnrealWorldTransform())
140 Иначе
143   Объявляет — UBoxComponent* BoxComponent = NewObject<UBoxComponent>(GetTransientPackage(), NAME_None, RF_Transient);
144   Вызывает BoxComponent->SetBoxExtent(VolumeData->Bounds.GetExtent())
145   Вызывает BoxComponent->SetSimulatePhysics(false)
147   Вызывает OutComponents.Add(BoxComponent)
148   Вызывает OutComponentTransforms.Add(FTransform(VolumeData->Bounds.GetCenter()))
```

<a id="sym-583006"></a>

## FPCGCollisionShapeDataVisualization::GetComponentsAndTransforms

Plugins/PCG/Source/PCGEditor/Private/DataVisualizations/PCGVolumeDataVisualization.cpp, строка 152 · function

```
void FPCGCollisionShapeDataVisualization::GetComponentsAndTransforms(const UPCGData * InData,TArray<TObjectPtr<UPrimitiveComponent>> & OutComponents,TArray<FTransform> & OutComponentTransforms) const
```

AST · строки 152–192

```
154 Объявляет — const UPCGCollisionShapeData* ShapeData = Cast<UPCGCollisionShapeData>(InData);
156 Если (!ShapeData)
158   Завершает вызов без значения
161 Объявляет — const FCollisionShape& Shape = ShapeData->Shape;
163 Если (Shape.IsLine())
165   Завершает вызов без значения
168 Если (Shape.IsSphere())
170   Объявляет — USphereComponent* SphereComponent = NewObject<USphereComponent>(GetTransientPackage(), NAME_None, RF_Transient);
171   Вызывает SphereComponent->SetSphereRadius(Shape.Sphere.Radius)
173   Вызывает OutComponents.Add(SphereComponent)
175 Иначе
175   Если (Shape.IsCapsule())
177     Объявляет — UCapsuleComponent* CapsuleComponent = NewObject<UCapsuleComponent>(GetTransientPackage(), NAME_None, RF_Transient);
178     Вызывает CapsuleComponent->SetCapsuleRadius(Shape.Capsule.Radius)
179     Вызывает CapsuleComponent->SetCapsuleHalfHeight(Shape.Capsule.HalfHeight)
181     Вызывает OutComponents.Add(CapsuleComponent)
183   Иначе
183     Если (Shape.IsBox())
185       Объявляет — UBoxComponent* BoxComponent = NewObject<UBoxComponent>(GetTransientPackage(), NAME_None, RF_Transient);
186       Вызывает BoxComponent->SetBoxExtent(FVector(Shape.Box.HalfExtentX, Shape.Box.HalfExtentY, Shape.Box.HalfExtentZ))
188       Вызывает OutComponents.Add(BoxComponent)
191 Вызывает OutComponentTransforms.Add(ShapeData->Transform)
```

<a id="sym-583007"></a>

## FPCGCollisionWrapperDataVisualization::GetComponentsAndTransforms

Plugins/PCG/Source/PCGEditor/Private/DataVisualizations/PCGVolumeDataVisualization.cpp, строка 194 · function

```
void FPCGCollisionWrapperDataVisualization::GetComponentsAndTransforms(const UPCGData * InData,TArray<TObjectPtr<UPrimitiveComponent>> & OutComponents,TArray<FTransform> & OutComponentTransforms) const
```

AST · строки 194–240

```
196 Объявляет — const UPCGCollisionWrapperData* WrapperData = Cast<UPCGCollisionWrapperData>(InData);
198 Если (!WrapperData || !WrapperData->CollisionWrapper.bInitialized)
200   Завершает вызов без значения
203 Объявляет — const FPCGCollisionWrapper& CollisionWrapper = WrapperData->CollisionWrapper;
204 Объявляет — TConstPCGValueRange<FTransform> Transforms = WrapperData->GetPointData()->GetConstTransformValueRange();
205 Объявляет — TConstPCGValueRange<FVector> BoundsMin = WrapperData->GetPointData()->GetConstBoundsMinValueRange();
206 Объявляет — TConstPCGValueRange<FVector> BoundsMax = WrapperData->GetPointData()->GetConstBoundsMaxValueRange();
209 Объявляет — UPCGCollisionVisComponent* VisComponent = NewObject<UPCGCollisionVisComponent>(GetTransientPackage(), NAME_None, RF_Transient);
211 Цикл — for (int Index = 0; Index < Transforms.Num(); ++Index)
213   Объявляет — const FTransform& Transform = Transforms[Index];
214   Объявляет — FBodyInstance* BodyInstance = CollisionWrapper.IndexToBodyInstance[Index] == INDEX_NONE ? nullptr : CollisionWrapper.BodyInstances[CollisionWrapper.IndexToBodyInstance[Index]];
215   Если (BodyInstance && BodyInstance->GetBodySetup())
217     Вызывает VisComponent->AddBodySetup(BodyInstance->GetBodySetup(), Transform)
219   Иначе
222     Объявляет — UBoxComponent* BoxComponent = NewObject<UBoxComponent>(GetTransientPackage(), NAME_None, RF_Transient);
224     Объявляет — const FVector Center = (BoundsMax[Index] + BoundsMin[Index]) * 0.5;
225     Объявляет — const FVector Extent = (BoundsMax[Index] - BoundsMin[Index]) * 0.5;
227     Вызывает BoxComponent->SetBoxExtent(Extent)
228     Вызывает BoxComponent->SetSimulatePhysics(false)
230     Вызывает OutComponents.Add(BoxComponent)
231     Вызывает OutComponentTransforms.Add(FTransform(Center) * Transform)
235 Если (!VisComponent->BodyTransforms.IsEmpty())
237   Вызывает OutComponents.Add(VisComponent)
238   Вызывает OutComponentTransforms.Add(FTransform::Identity)
```

<a id="sym-583008"></a>

## FPCGDeltaViewportExtensionRegistry::RegisterInternalExtension

Plugins/PCG/Source/PCGEditor/Private/DeltaViewportExtensions/PCGDeltaViewportExtension.cpp, строка 7 · function

```
void FPCGDeltaViewportExtensionRegistry::RegisterInternalExtension(const UScriptStruct * DeltaStruct,TUniquePtr<IPCGDeltaViewportExtension> Extension)
```

AST · строки 7–13

```
9 Если (ensureMsgf(!InternalRegistry.Find(DeltaStruct), TEXT("Cannot register multiple internal viewport extensions for the same struct type.")))
11   Вызывает InternalRegistry.Add(DeltaStruct, MoveTemp(Extension))
```

<a id="sym-583009"></a>

## FPCGDeltaViewportExtensionRegistry::UnregisterAllInternalExtensions

Plugins/PCG/Source/PCGEditor/Private/DeltaViewportExtensions/PCGDeltaViewportExtension.cpp, строка 15 · function

```
void FPCGDeltaViewportExtensionRegistry::UnregisterAllInternalExtensions()
```

Передаёт управление InternalRegistry.Empty без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 15–18

```
17 Вызывает InternalRegistry.Empty()
```

<a id="sym-583010"></a>

## FPCGDeltaViewportExtensionRegistry::RegisterExtension

Plugins/PCG/Source/PCGEditor/Private/DeltaViewportExtensions/PCGDeltaViewportExtension.cpp, строка 20 · function

```
void FPCGDeltaViewportExtensionRegistry::RegisterExtension(const UScriptStruct * DeltaStruct,TUniquePtr<IPCGDeltaViewportExtension> Extension)
```

AST · строки 20–26

```
22 Если (ensureMsgf(!ExternalRegistry.Find(DeltaStruct), TEXT("Cannot register multiple viewport extensions for the same struct type.")))
24   Вызывает ExternalRegistry.Add(DeltaStruct, MoveTemp(Extension))
```

<a id="sym-583011"></a>

## FPCGDeltaViewportExtensionRegistry::UnregisterExtension

Plugins/PCG/Source/PCGEditor/Private/DeltaViewportExtensions/PCGDeltaViewportExtension.cpp, строка 28 · function

```
void FPCGDeltaViewportExtensionRegistry::UnregisterExtension(const UScriptStruct * DeltaStruct)
```

Передаёт управление ExternalRegistry.Remove с аргументами DeltaStruct. Сам вызов записан как отдельная инструкция.

AST · строки 28–31

```
30 Вызывает ExternalRegistry.Remove(DeltaStruct)
```

<a id="sym-583012"></a>

## FPCGDeltaViewportExtensionRegistry::GetExtension

Plugins/PCG/Source/PCGEditor/Private/DeltaViewportExtensions/PCGDeltaViewportExtension.cpp, строка 33 · function

```
IPCGDeltaViewportExtension * FPCGDeltaViewportExtensionRegistry::GetExtension(const UScriptStruct * DeltaStruct) const
```

AST · строки 33–62

```
35 Объявляет — const UScriptStruct* Current = DeltaStruct;
36 Объявляет — const UScriptStruct* DeltaBaseStruct = FPCGDeltaBase::StaticStruct();
39 Цикл с условием — while (Current)
42   Если (const TUniquePtr<IPCGDeltaViewportExtension>* ExtensionPtr = ExternalRegistry.Find(Current))
44     Возвращает ExtensionPtr->Get()
47   Если (const TUniquePtr<IPCGDeltaViewportExtension>* ExtensionPtr = InternalRegistry.Find(Current))
49     Возвращает ExtensionPtr->Get()
53   Если (Current == DeltaBaseStruct)
55     Выходит из ближайшего цикла или switch — break;
58   Записывает в Current значение Cast<UScriptStruct>(Current->GetSuperStruct())
61 Возвращает nullptr
```

<a id="sym-583013"></a>

## FPCGDeltaViewportExtensionRegistry::GetRegisteredDeltaTypes

Plugins/PCG/Source/PCGEditor/Private/DeltaViewportExtensions/PCGDeltaViewportExtension.cpp, строка 64 · function

```
TArray<const UScriptStruct * > FPCGDeltaViewportExtensionRegistry::GetRegisteredDeltaTypes() const
```

AST · строки 64–83

```
66 Объявляет — TMap<const UScriptStruct*, int32> TypePriorities;
68 Перебор — for (const auto& [DeltaStruct, Extension] : InternalRegistry)
70   Вызывает TypePriorities.Add(DeltaStruct, Extension ? Extension->GetSortPriority() : std::numeric_limits<int32>::max())
73 Перебор — for (const auto& [DeltaStruct, Extension] : ExternalRegistry)
75   Вызывает TypePriorities.Add(DeltaStruct, Extension ? Extension->GetSortPriority() : std::numeric_limits<int32>::max())
78 Вызывает TypePriorities.ValueSort([](const int32 A, const int32 B) { return A < B; })
80 Объявляет — TArray<const UScriptStruct*> Result;
81 Вызывает TypePriorities.GenerateKeyArray(Result)
82 Возвращает Result
```

<a id="sym-583014"></a>

## FPCGDeltaViewportExtensionRegistry::GetRegisteredDeltaTypes::__anon3d2302540102

Plugins/PCG/Source/PCGEditor/Private/DeltaViewportExtensions/PCGDeltaViewportExtension.cpp, строка 78 · function

```
FPCGDeltaViewportExtensionRegistry::GetRegisteredDeltaTypes::__anon3d2302540102(const int32 A, const int32 B)
```

Лямбда AST · строки 78–78

```
78 Захват лямбды — []
78 Возвращает A < B
```

<a id="sym-583015"></a>

## PCG::DeltaViewportExtension::Helpers::GetMutableCollection

Plugins/PCG/Source/PCGEditor/Private/DeltaViewportExtensions/PCGDeltaViewportExtensionHelpers.cpp, строка 11 · function

```
FPCGDeltaCollection * PCG::DeltaViewportExtension::Helpers::GetMutableCollection(const FPCGDeltaViewportContext & Context)
```

Границы Ctags · строки 11–27

```
13 Объявляет — UPCGComponent* PCGComponent = Context.ActivePCGComponent.Get();
14 Если (!PCGComponent)
16   Возвращает nullptr
19 Объявляет — FPCGSourceDataContainer* DataContainer = PCGComponent->GetExecutionState().GetSourceDataContainer();
20 Если (!DataContainer)
22   Возвращает nullptr
25 Объявляет — FSharedStruct SharedStruct = DataContainer->GetMutable<FPCGDeltaCollection>(Context.ActiveStorageKey);
26 Возвращает SharedStruct.IsValid() ? SharedStruct.GetPtr<FPCGDeltaCollection>() : nullptr
```

<a id="sym-583016"></a>

## PCG::DeltaViewportExtension::Helpers::MarkComponentDirty

Plugins/PCG/Source/PCGEditor/Private/DeltaViewportExtensions/PCGDeltaViewportExtensionHelpers.cpp, строка 30 · function

```
void PCG::DeltaViewportExtension::Helpers::MarkComponentDirty(UPCGComponent * PCGComponent,FPCGSourceDataContainer * DataContainer)
```

Границы Ctags · строки 30–44

```
32 Если (DataContainer)
34   Вызывает DataContainer->MarkDirty()
37 Если (UPCGGraphInstance* GraphInstance = PCGComponent ? PCGComponent->GetGraphInstance() : nullptr)
39   Если (UPCGGraph* Graph = GraphInstance->GetMutablePCGGraph())
41     Вызывает Graph->ForceNotificationForEditor(EPCGChangeType::ExternalModification)
```

<a id="sym-583017"></a>

## PCG::DeltaViewportExtension::Helpers::GetMutableCollection

Plugins/PCG/Source/PCGEditor/Private/DeltaViewportExtensions/PCGDeltaViewportExtensionHelpers.h, строка 13 · prototype

```
FPCGDeltaCollection * PCG::DeltaViewportExtension::Helpers::GetMutableCollection(const FPCGDeltaViewportContext & Context)
```

[Разбор связанной реализации](symbols-0584.md#sym-583015)

Комментарий исходника

```
Returns the mutable delta collection for the context's active storage key, or nullptr if any step in the chain is invalid.
```

<a id="sym-583018"></a>

## PCG::DeltaViewportExtension::Helpers::MarkComponentDirty

Plugins/PCG/Source/PCGEditor/Private/DeltaViewportExtensions/PCGDeltaViewportExtensionHelpers.h, строка 16 · prototype

```
void PCG::DeltaViewportExtension::Helpers::MarkComponentDirty(UPCGComponent * PCGComponent,FPCGSourceDataContainer * DataContainer)
```

[Разбор связанной реализации](symbols-0584.md#sym-583016)

Комментарий исходника

```
Mark the PCG component and its source data container as dirty, then notify the graph editor.
```

<a id="sym-583019"></a>

## PCGPointDeletionDelta::RemoveInsertedInstance

Plugins/PCG/Source/PCGEditor/Private/DeltaViewportExtensions/PCGPointDeletionViewportExtension.cpp, строка 38 · function

```
ERemoveInsertedInstanceResult PCGPointDeletionDelta::RemoveInsertedInstance(FPCGDeltaCollection & Collection,const FPCGDeltaKey & Key,const int32 InstanceIndex)
```

AST · строки 38–62

```
40 Объявляет — TInstancedStruct<FPCGDeltaBase>* DeltaStruct = Collection.Find(Key);
41 Если (!DeltaStruct)
43   Возвращает ERemoveInsertedInstanceResult::NotFound
46 Объявляет — FPCGPointInsertionDelta* InsertionDelta = DeltaStruct->GetMutablePtr<FPCGPointInsertionDelta>();
47 Если (!InsertionDelta || !InsertionDelta->InsertedPoints.IsValidIndex(InstanceIndex))
49   Возвращает ERemoveInsertedInstanceResult::NotFound
53 Вызывает InsertionDelta->InsertedPoints.RemoveAt(InstanceIndex)
55 Если (InsertionDelta->InsertedPoints.IsEmpty())
57   Вызывает Collection.Remove(Key)
58   Возвращает ERemoveInsertedInstanceResult::RemovedDelta
61 Возвращает ERemoveInsertedInstanceResult::RemovedInstance
```

<a id="sym-583020"></a>

## FPCGPointDeletionViewportExtension::CreateWidget

Plugins/PCG/Source/PCGEditor/Private/DeltaViewportExtensions/PCGPointDeletionViewportExtension.cpp, строка 65 · function

```
TSharedRef<SWidget> FPCGPointDeletionViewportExtension::CreateWidget(FPCGDeltaViewportCallbacks Callbacks)
```

AST · строки 65–156

```
67 Записывает в CachedCallbacks значение MoveTemp(Callbacks)
68 Вызывает DeletionEntries.Empty()
70 Объявляет — TSharedRef<SVerticalBox> BaseBox = SNew(SVerticalBox) // Delete / Restore Selected button + SVerticalBox::Slot() .AutoHeight() .Padding(0.0f, 4.0f, 0.0f, 0.0f) [ SNew(SButton) .HAlign(HAlign_Center) .IsEnabled_Lambda([this]() -> bool { return CachedContext.bSelectionActive; }) .OnClicked_Lambda([this]() -> FReply { HandleDeletePressed(); return FReply::Handled(); }) [ SNew(STextBlock) .Text_Lambda([this]() -> FText { return IsSelectionDeletionDelta() ? LOCTEXT("RestoreSelectedButton", "Restore Selected") : LOCTEXT("DeleteSelectedButton", "Delete Selected"); }) .Font(FCoreStyle::GetDefaultFontStyle("Regular", 8)) ] ] // Deletions list section + SVerticalBox::Slot() .AutoHeight() .Padding(0.0f, 8.0f, 0.0f, 2.0f) [ SAssignNew(DeletionSection, SVerticalBox) .Visibility(EVisibility::Collapsed) // Header row: "Deletions" + "Restore All" + SVerticalBox::Slot() .AutoHeight() .Padding(0.0f, 0.0f, 0.0f, 4.0f) [ SNew(SHorizontalBox) + SHorizontalBox::Slot() .FillWidth(1.0f) .VAlign(VAlign_Center) [ SNew(STextBlock) .Text(LOCTEXT("DeletionsHeader", "Deletions")) .Font(FCoreStyle::GetDefaultFontStyle("Bold", 8)) ] + SHorizontalBox::Slot() .AutoWidth() .VAlign(VAlign_Center) [ SNew(SButton) .OnClicked_Lambda([this]() -> FReply { if (CachedCallbacks.RevertAllRestorableDeltas) { CachedCallbacks.RevertAllRestorableDeltas(); } RefreshLists(CachedContext); return FReply::Handled(); }) [ SNew(STextBlock) .Text(LOCTEXT("RestoreAllButton", "Restore All")) .Font(FCoreStyle::GetDefaultFontStyle("Regular", 8)) ] ] ] // Deletion list view + SVerticalBox::Slot() .AutoHeight() .MaxHeight(150.0f) [ SAssignNew(DeletionListView, SListView<TSharedPtr<FPCGPointDeletionDeltaEntry>>) .ListItemsSource(&DeletionEntries) .OnGenerateRow_Lambda([this](TSharedPtr<FPCGPointDeletionDeltaEntry> Entry, const TSharedRef<STableViewBase>& OwnerTable) -> TSharedRef<ITableRow> { return OnGenerateDeletionRow(Entry, OwnerTable); }) .SelectionMode(ESelectionMode::None) ] ];
155 Возвращает BaseBox
```

<a id="sym-583021"></a>

## FPCGPointDeletionViewportExtension::CreateWidget::__anon237f69480102

Plugins/PCG/Source/PCGEditor/Private/DeltaViewportExtensions/PCGPointDeletionViewportExtension.cpp, строка 79 · function

```
bool FPCGPointDeletionViewportExtension::CreateWidget::__anon237f69480102()
```

Лямбда AST · строки 79–81

```
78 Захват лямбды — [this]
80 Возвращает CachedContext.bSelectionActive
```

<a id="sym-583022"></a>

## FPCGPointDeletionViewportExtension::CreateWidget::__anon237f69480202

Plugins/PCG/Source/PCGEditor/Private/DeltaViewportExtensions/PCGPointDeletionViewportExtension.cpp, строка 83 · function

```
FReply FPCGPointDeletionViewportExtension::CreateWidget::__anon237f69480202()
```

Лямбда AST · строки 83–86

```
82 Захват лямбды — [this]
84 Вызывает HandleDeletePressed()
85 Возвращает FReply::Handled()
```

<a id="sym-583023"></a>

## FPCGPointDeletionViewportExtension::CreateWidget::__anon237f69480302

Plugins/PCG/Source/PCGEditor/Private/DeltaViewportExtensions/PCGPointDeletionViewportExtension.cpp, строка 90 · function

```
FText FPCGPointDeletionViewportExtension::CreateWidget::__anon237f69480302()
```

Лямбда AST · строки 90–94

```
89 Захват лямбды — [this]
91 Возвращает IsSelectionDeletionDelta() ? LOCTEXT("RestoreSelectedButton", "Restore Selected") : LOCTEXT("DeleteSelectedButton", "Delete Selected")
```

<a id="sym-583024"></a>

## FPCGPointDeletionViewportExtension::CreateWidget::__anon237f69480402

Plugins/PCG/Source/PCGEditor/Private/DeltaViewportExtensions/PCGPointDeletionViewportExtension.cpp, строка 125 · function

```
FReply FPCGPointDeletionViewportExtension::CreateWidget::__anon237f69480402()
```

Лямбда AST · строки 125–132

```
124 Захват лямбды — [this]
126 Если (CachedCallbacks.RevertAllRestorableDeltas)
128   Вызывает CachedCallbacks.RevertAllRestorableDeltas()
130 Вызывает RefreshLists(CachedContext)
131 Возвращает FReply::Handled()
```

<a id="sym-583025"></a>

## FPCGPointDeletionViewportExtension::CreateWidget::__anon237f69480502

Plugins/PCG/Source/PCGEditor/Private/DeltaViewportExtensions/PCGPointDeletionViewportExtension.cpp, строка 148 · function

```
TSharedRef<ITableRow> FPCGPointDeletionViewportExtension::CreateWidget::__anon237f69480502(TSharedPtr<FPCGPointDeletionDeltaEntry> Entry, const TSharedRef<STableViewBase>& OwnerTable)
```

Лямбда AST · строки 148–150

```
147 Захват лямбды — [this]
149 Возвращает OnGenerateDeletionRow(Entry, OwnerTable)
```

<a id="sym-583026"></a>

## FPCGPointDeletionViewportExtension::RefreshLists

Plugins/PCG/Source/PCGEditor/Private/DeltaViewportExtensions/PCGPointDeletionViewportExtension.cpp, строка 158 · function

```
void FPCGPointDeletionViewportExtension::RefreshLists(const FPCGDeltaViewportContext & Context)
```

AST · строки 158–218

```
160 Записывает в CachedContext значение Context
162 Объявляет — TArray<TSharedPtr<FPCGPointDeletionDeltaEntry>> NewEntries;
164 Если (UPCGComponent* PCGComponent = Context.ActivePCGComponent.Get())
166   Если (const FPCGSourceDataContainer* DataContainer = PCGComponent->GetExecutionState().GetSourceDataContainer())
168     Объявляет — const FConstSharedStruct SharedStruct = DataContainer->Get<FPCGDeltaCollection>(Context.ActiveStorageKey);
169     Если (const FPCGDeltaCollection* Collection = SharedStruct.IsValid() ? SharedStruct.GetPtr<const FPCGDeltaCollection>() : nullptr)
171       Вызывает Collection->ForEachDelta([&NewEntries](const FPCGDeltaKey& DeltaKey, const TInstancedStruct<FPCGDeltaBase>& DeltaValue) -> bool { if (const FPCGPointDeletionDelta* DeleteDelta = DeltaValue.GetPtr<FPCGPointDeletionDelta>()) { TSharedPtr<FPCGPointDeletionDeltaEntry> Entry = MakeShared<FPCGPointDeletionDeltaEntry>(); Entry->Key = DeltaKey; Entry->OriginalElementIndex = DeleteDelta->ElementIndex; Entry->Location = DeleteDelta->OriginalTransform.GetLocation(); NewEntries.Add(Entry); } return true; })
188 Объявляет — bool bListChanged = NewEntries.Num() != DeletionEntries.Num();
189 Если (!bListChanged)
191   Цикл — for (int32 i = 0; i < NewEntries.Num(); ++i)
193     Если (NewEntries[i]->Key != DeletionEntries[i]->Key)
195       Записывает в bListChanged значение true
196       Выходит из ближайшего цикла или switch — break;
199     Записывает в DeletionEntries[i]->Location значение NewEntries[i]->Location
203 Если (bListChanged)
205   Записывает в DeletionEntries значение MoveTemp(NewEntries)
207   Если (DeletionListView.IsValid())
209     Вызывает DeletionListView->RequestListRefresh()
213 Объявляет — const bool bHasDeletions = DeletionEntries.Num() > 0;
214 Если (DeletionSection.IsValid())
216   Вызывает DeletionSection->SetVisibility(bHasDeletions ? EVisibility::SelfHitTestInvisible : EVisibility::Collapsed)
```

<a id="sym-583027"></a>

## FPCGPointDeletionViewportExtension::RefreshLists::__anon237f69480602

Plugins/PCG/Source/PCGEditor/Private/DeltaViewportExtensions/PCGPointDeletionViewportExtension.cpp, строка 172 · function

```
bool FPCGPointDeletionViewportExtension::RefreshLists::__anon237f69480602(const FPCGDeltaKey& DeltaKey, const TInstancedStruct<FPCGDeltaBase>& DeltaValue)
```

Лямбда AST · строки 172–183

```
171 Захват лямбды — [&NewEntries]
173 Если (const FPCGPointDeletionDelta* DeleteDelta = DeltaValue.GetPtr<FPCGPointDeletionDelta>())
175   Объявляет — TSharedPtr<FPCGPointDeletionDeltaEntry> Entry = MakeShared<FPCGPointDeletionDeltaEntry>();
176   Записывает в Entry->Key значение DeltaKey
177   Записывает в Entry->OriginalElementIndex значение DeleteDelta->ElementIndex
178   Записывает в Entry->Location значение DeleteDelta->OriginalTransform.GetLocation()
179   Вызывает NewEntries.Add(Entry)
182 Возвращает true
```

<a id="sym-583028"></a>

## FPCGPointDeletionViewportExtension::GetDisplayColor

Plugins/PCG/Source/PCGEditor/Private/DeltaViewportExtensions/PCGPointDeletionViewportExtension.cpp, строка 220 · function

```
FLinearColor FPCGPointDeletionViewportExtension::GetDisplayColor(const bool bIsSelected) const
```

Выбирает возвращаемое выражение по условию bIsSelected. При истинном условии вычисляется PCGPointDeletionDelta::Constants::SelectedColor, при ложном — PCGPointDeletionDelta::Constants::NormalColor.

AST · строки 220–223

```
222 Возвращает bIsSelected ? PCGPointDeletionDelta::Constants::SelectedColor : PCGPointDeletionDelta::Constants::NormalColor
```

<a id="sym-583029"></a>

## FPCGPointDeletionViewportExtension::GetDisplayTransform

Plugins/PCG/Source/PCGEditor/Private/DeltaViewportExtensions/PCGPointDeletionViewportExtension.cpp, строка 225 · function

```
FTransform FPCGPointDeletionViewportExtension::GetDisplayTransform(const FTransform & SourceElementTransform,const FConstStructView DeltaStruct) const
```

AST · строки 225–233

```
227 Если (const FPCGPointDeletionDelta* DeleteDelta = DeltaStruct.GetPtr<const FPCGPointDeletionDelta>())
229   Возвращает DeleteDelta->OriginalTransform
232 Возвращает SourceElementTransform
```

<a id="sym-583030"></a>

## FPCGPointDeletionViewportExtension::MatchesSourceElement

Plugins/PCG/Source/PCGEditor/Private/DeltaViewportExtensions/PCGPointDeletionViewportExtension.cpp, строка 235 · function

```
bool FPCGPointDeletionViewportExtension::MatchesSourceElement(const FTransform & SourceElementTransform,const FConstStructView DeltaStruct,const double SpatialTolerance) const
```

AST · строки 235–263

```
237 Объявляет — const FPCGPointDeletionDelta* DeleteDelta = DeltaStruct.GetPtr<const FPCGPointDeletionDelta>();
238 Если (!DeleteDelta)
240   Возвращает false
243 Если (!CachedContext.NodeConfiguration)
245   Возвращает false
248 Объявляет — const FPCGDeltaKey SourceKey = PCG::DataOverride::Keys::FPCGCompositeTransformDeltaKey( SourceElementTransform, SpatialTolerance, CachedContext.NodeConfiguration->bSignaturePosition, CachedContext.NodeConfiguration->bSignatureRotation, CachedContext.NodeConfiguration->bSignatureScale);
255 Объявляет — const FPCGDeltaKey DeltaKey = PCG::DataOverride::Keys::FPCGCompositeTransformDeltaKey( DeleteDelta->OriginalTransform, SpatialTolerance, CachedContext.NodeConfiguration->bSignaturePosition, CachedContext.NodeConfiguration->bSignatureRotation, CachedContext.NodeConfiguration->bSignatureScale);
262 Возвращает SourceKey == DeltaKey
```

<a id="sym-583031"></a>

## FPCGPointDeletionViewportExtension::GetOriginalTransform

Plugins/PCG/Source/PCGEditor/Private/DeltaViewportExtensions/PCGPointDeletionViewportExtension.cpp, строка 265 · function

```
FTransform FPCGPointDeletionViewportExtension::GetOriginalTransform(const FConstStructView DeltaStruct) const
```

AST · строки 265–273

```
267 Если (const FPCGPointDeletionDelta* DeleteDelta = DeltaStruct.GetPtr<const FPCGPointDeletionDelta>())
269   Возвращает DeleteDelta->OriginalTransform
272 Возвращает FTransform::Identity
```

<a id="sym-583032"></a>

## FPCGPointDeletionViewportExtension::CollectRestorableKeys

Plugins/PCG/Source/PCGEditor/Private/DeltaViewportExtensions/PCGPointDeletionViewportExtension.cpp, строка 275 · function

```
void FPCGPointDeletionViewportExtension::CollectRestorableKeys(const FPCGDeltaCollection & Collection,TArray<FPCGDeltaKey> & OutKeys) const
```

AST · строки 275–286

```
277 Вызывает Collection.ForEachDelta([&OutKeys](const FPCGDeltaKey& DeltaKey, const TInstancedStruct<FPCGDeltaBase>& DeltaValue) -> bool { if (DeltaValue.GetPtr<FPCGPointDeletionDelta>()) { OutKeys.Add(DeltaKey); } return true; })
```

<a id="sym-583033"></a>

## FPCGPointDeletionViewportExtension::CollectRestorableKeys::__anon237f69480702

Plugins/PCG/Source/PCGEditor/Private/DeltaViewportExtensions/PCGPointDeletionViewportExtension.cpp, строка 278 · function

```
bool FPCGPointDeletionViewportExtension::CollectRestorableKeys::__anon237f69480702(const FPCGDeltaKey& DeltaKey, const TInstancedStruct<FPCGDeltaBase>& DeltaValue)
```

Лямбда AST · строки 278–285

```
277 Захват лямбды — [&OutKeys]
279 Если (DeltaValue.GetPtr<FPCGPointDeletionDelta>())
281   Вызывает OutKeys.Add(DeltaKey)
284 Возвращает true
```

<a id="sym-583034"></a>

## FPCGPointDeletionViewportExtension::HandleDeletePressed

Plugins/PCG/Source/PCGEditor/Private/DeltaViewportExtensions/PCGPointDeletionViewportExtension.cpp, строка 288 · function

```
void FPCGPointDeletionViewportExtension::HandleDeletePressed()
```

AST · строки 288–389

```
290 Если (!CachedContext.bSelectionActive || CachedContext.SelectionDeltaKey.Hash == 0)
292   Вызывает RefreshLists(CachedContext)
293   Завершает вызов без значения
296 Объявляет — UPCGComponent* PCGComponent = CachedContext.ActivePCGComponent.Get();
297 Если (!PCGComponent)
299   Вызывает RefreshLists(CachedContext)
300   Завершает вызов без значения
303 Объявляет — FPCGSourceDataContainer* DataContainer = PCGComponent->GetExecutionState().GetSourceDataContainer();
304 Если (!DataContainer)
306   Вызывает RefreshLists(CachedContext)
307   Завершает вызов без значения
310 Объявляет — FSharedStruct SharedStruct = DataContainer->GetMutable<FPCGDeltaCollection>(CachedContext.ActiveStorageKey);
311 Объявляет — FPCGDeltaCollection* Collection = SharedStruct.IsValid() ? SharedStruct.GetPtr<FPCGDeltaCollection>() : nullptr;
312 Если (!Collection)
314   Вызывает RefreshLists(CachedContext)
315   Завершает вызов без значения
318 Если (const TInstancedStruct<FPCGDeltaBase>* SelectedDelta = Collection->Find(CachedContext.SelectionDeltaKey))
320   Если (SelectedDelta->GetPtr<FPCGPointInsertionDelta>())
323     Если (CachedContext.SelectedElementIndex == INDEX_NONE)
325       Вызывает RefreshLists(CachedContext)
326       Завершает вызов без значения
329     Объявляет — FScopedTransaction Transaction(LOCTEXT("DeleteInsertedPoint", "PCG Manual Edit: Delete Inserted Point"));
330     Вызывает PCGComponent->Modify()
332     Вызывает PCGPointDeletionDelta::RemoveInsertedInstance(*Collection, CachedContext.SelectionDeltaKey, CachedContext.SelectedElementIndex)
334     Вызывает PCG::DeltaViewportExtension::Helpers::MarkComponentDirty(PCGComponent, DataContainer)
336     Если (CachedCallbacks.ClearSelection)
338       Вызывает CachedCallbacks.ClearSelection()
341     Вызывает RefreshLists(CachedContext)
343     Завершает вызов без значения
347 Если (IsSelectionDeletionDelta())
350   Если (CachedCallbacks.RevertDelta)
352     Вызывает CachedCallbacks.RevertDelta(CachedContext.SelectionDeltaKey)
355 Иначе
357   Объявляет — FScopedTransaction Transaction(LOCTEXT("CreateDeletionDelta", "PCG Manual Edit: Create Deletion"));
358   Вызывает PCGComponent->Modify()
360   Объявляет — FPCGPointDeletionDelta DeletionDelta;
361   Записывает в DeletionDelta.OriginalTransform значение CachedContext.SelectionTransform
362   Записывает в DeletionDelta.Bounds значение PCGComponent->GetTotalBounds()
363   Записывает в DeletionDelta.ElementIndex значение CachedContext.OriginalElementIndex
365   Если (!CachedContext.NodeConfiguration)
367     Завершает вызов без значения
370   Объявляет — const FPCGDeltaKey NewKey = PCG::DataOverride::Keys::FPCGCompositeTransformDeltaKey( CachedContext.SelectionTransform, CachedContext.NodeConfiguration->SignatureTolerance, CachedContext.NodeConfiguration->bSignaturePosition, CachedContext.NodeConfiguration->bSignatureRotation, CachedContext.NodeConfiguration->bSignatureScale, FPCGPointDeletionDelta::GetDeltaNameStatic());
378   Вызывает Collection->Add(NewKey, TInstancedStruct<FPCGPointDeletionDelta>::Make(MoveTemp(DeletionDelta)))
380   Вызывает PCG::DeltaViewportExtension::Helpers::MarkComponentDirty(PCGComponent, DataContainer)
382   Если (CachedCallbacks.ClearSelection)
384     Вызывает CachedCallbacks.ClearSelection()
388 Вызывает RefreshLists(CachedContext)
```

<a id="sym-583035"></a>

## FPCGPointDeletionViewportExtension::OnGenerateDeletionRow

Plugins/PCG/Source/PCGEditor/Private/DeltaViewportExtensions/PCGPointDeletionViewportExtension.cpp, строка 391 · function

```
TSharedRef<ITableRow> FPCGPointDeletionViewportExtension::OnGenerateDeletionRow(TSharedPtr<FPCGPointDeletionDeltaEntry> Entry,const TSharedRef<STableViewBase> & OwnerTable)
```

AST · строки 391–468

```
393 Объявляет — FPCGDeltaKey EntryKey = Entry->Key;
395 Возвращает SNew(STableRow<TSharedPtr<FPCGPointDeletionDeltaEntry>>, OwnerTable) [ SNew(SHorizontalBox) + SHorizontalBox::Slot() .AutoWidth() .VAlign(VAlign_Center) .Padding(4.0f, 1.0f, 2.0f, 1.0f) [ SNew(STextBlock) .Text(FText::AsNumber(Entry->OriginalElementIndex)) .Font(FCoreStyle::GetDefaultFontStyle("Regular", 7)) ] + SHorizontalBox::Slot() .FillWidth(1.0f) .VAlign(VAlign_Center) .Padding(2.0f, 1.0f) [ SNew(STextBlock) .Text(FText::Format(LOCTEXT("DeletionLocationFormat", "({0}, {1}, {2})"), FText::AsNumber(FMath::RoundToInt(Entry->Location.X)), FText::AsNumber(FMath::RoundToInt(Entry->Location.Y)), FText::AsNumber(FMath::RoundToInt(Entry->Location.Z)))) .Font(FCoreStyle::GetDefaultFontStyle("Regular", 7)) ] + SHorizontalBox::Slot() .AutoWidth() .VAlign(VAlign_Center) .Padding(2.0f, 0.0f) [ SNew(SButton) .ButtonStyle(FAppStyle::Get(), "SimpleButton") .ContentPadding(FMargin(1, 0)) .ToolTipText(LOCTEXT("SelectDeletionTooltip", "Select this deleted point")) .OnClicked_Lambda([this, EntryKey]() -> FReply { if (CachedCallbacks.SelectElement) { CachedCallbacks.SelectElement(EntryKey, INDEX_NONE); } return FReply::Handled(); }) [ SNew(SImage) .Image(FAppStyle::Get().GetBrush("Icons.Search")) .ColorAndOpacity(FSlateColor::UseForeground()) ] ] + SHorizontalBox::Slot() .AutoWidth() .VAlign(VAlign_Center) .Padding(2.0f, 0.0f) [ SNew(SButton) .ButtonStyle(FAppStyle::Get(), "SimpleButton") .ContentPadding(FMargin(1, 0)) .ToolTipText(LOCTEXT("RestoreButtonTooltip", "Restore this deleted point")) .OnClicked_Lambda([this, EntryKey]() -> FReply { if (CachedCallbacks.RevertDelta) { CachedCallbacks.RevertDelta(EntryKey); } RefreshLists(CachedContext); return FReply::Handled(); }) [ SNew(SImage) .Image(FAppStyle::Get().GetBrush("GenericCommands.Undo")) .ColorAndOpacity(FSlateColor::UseForeground()) ] ] ]
```

<a id="sym-583036"></a>

## FPCGPointDeletionViewportExtension::OnGenerateDeletionRow::__anon237f69480802

Plugins/PCG/Source/PCGEditor/Private/DeltaViewportExtensions/PCGPointDeletionViewportExtension.cpp, строка 429 · function

```
FReply FPCGPointDeletionViewportExtension::OnGenerateDeletionRow::__anon237f69480802()
```

Лямбда AST · строки 429–435

```
428 Захват лямбды — [this, EntryKey]
430 Если (CachedCallbacks.SelectElement)
432   Вызывает CachedCallbacks.SelectElement(EntryKey, INDEX_NONE)
434 Возвращает FReply::Handled()
```

<a id="sym-583037"></a>

## FPCGPointDeletionViewportExtension::OnGenerateDeletionRow::__anon237f69480902

Plugins/PCG/Source/PCGEditor/Private/DeltaViewportExtensions/PCGPointDeletionViewportExtension.cpp, строка 452 · function

```
FReply FPCGPointDeletionViewportExtension::OnGenerateDeletionRow::__anon237f69480902()
```

Лямбда AST · строки 452–460

```
451 Захват лямбды — [this, EntryKey]
453 Если (CachedCallbacks.RevertDelta)
455   Вызывает CachedCallbacks.RevertDelta(EntryKey)
457 Вызывает RefreshLists(CachedContext)
459 Возвращает FReply::Handled()
```

<a id="sym-583038"></a>

## FPCGPointDeletionViewportExtension::IsSelectionDeletionDelta

Plugins/PCG/Source/PCGEditor/Private/DeltaViewportExtensions/PCGPointDeletionViewportExtension.cpp, строка 470 · function

```
bool FPCGPointDeletionViewportExtension::IsSelectionDeletionDelta() const
```

AST · строки 470–498

```
472 Если (!CachedContext.bSelectionActive || CachedContext.SelectionDeltaKey.Hash == 0)
474   Возвращает false
477 Объявляет — UPCGComponent* PCGComponent = CachedContext.ActivePCGComponent.Get();
478 Если (!PCGComponent)
480   Возвращает false
483 Объявляет — const FPCGSourceDataContainer* DataContainer = PCGComponent->GetExecutionState().GetSourceDataContainer();
484 Если (!DataContainer)
486   Возвращает false
489 Объявляет — const FConstSharedStruct SharedStruct = DataContainer->Get<FPCGDeltaCollection>(CachedContext.ActiveStorageKey);
490 Объявляет — const FPCGDeltaCollection* Collection = SharedStruct.IsValid() ? SharedStruct.GetPtr<const FPCGDeltaCollection>() : nullptr;
491 Если (!Collection)
493   Возвращает false
496 Объявляет — const TInstancedStruct<FPCGDeltaBase>* Delta = Collection->Find(CachedContext.SelectionDeltaKey);
497 Возвращает Delta && Delta->GetPtr<FPCGPointDeletionDelta>() != nullptr
```

<a id="sym-583039"></a>

## FPCGPointDeletionViewportExtension::GetDisplayName

Plugins/PCG/Source/PCGEditor/Private/DeltaViewportExtensions/PCGPointDeletionViewportExtension.h, строка 24 · function

```
FText FPCGPointDeletionViewportExtension::GetDisplayName() const
```

Возвращает результат NSLOCTEXT с аргументами "PCGPointDeletionViewportExtension", "PointDeletionDisplayName", "Point Deletion". Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 24–24

```
24 Возвращает NSLOCTEXT("PCGPointDeletionViewportExtension", "PointDeletionDisplayName", "Point Deletion")
```

<a id="sym-583040"></a>

## FPCGPointDeletionViewportExtension::GetDeltaName

Plugins/PCG/Source/PCGEditor/Private/DeltaViewportExtensions/PCGPointDeletionViewportExtension.h, строка 25 · function

```
FName FPCGPointDeletionViewportExtension::GetDeltaName() const
```

Возвращает результат FPCGPointDeletionDelta::GetDeltaNameStatic без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 25–25

```
25 Возвращает FPCGPointDeletionDelta::GetDeltaNameStatic()
```

<a id="sym-583041"></a>

## FPCGPointDeletionViewportExtension::GetSortPriority

Plugins/PCG/Source/PCGEditor/Private/DeltaViewportExtensions/PCGPointDeletionViewportExtension.h, строка 26 · function

```
int32 FPCGPointDeletionViewportExtension::GetSortPriority() const
```

AST · строки 26–26

```
26 Возвращает 3
```

<a id="sym-583042"></a>

## FPCGPointDeletionViewportExtension::CreateWidget

Plugins/PCG/Source/PCGEditor/Private/DeltaViewportExtensions/PCGPointDeletionViewportExtension.h, строка 27 · prototype

```
TSharedRef<SWidget> FPCGPointDeletionViewportExtension::CreateWidget(FPCGDeltaViewportCallbacks Callbacks)
```

[Разбор связанной реализации](symbols-0584.md#sym-583020)

<a id="sym-583043"></a>

## FPCGPointDeletionViewportExtension::UpdateContext

Plugins/PCG/Source/PCGEditor/Private/DeltaViewportExtensions/PCGPointDeletionViewportExtension.h, строка 28 · function

```
void FPCGPointDeletionViewportExtension::UpdateContext(const FPCGDeltaViewportContext & Context)
```

Выполняет присваивание CachedContext из Context. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 28–28

```
28 Записывает в CachedContext значение Context
```

<a id="sym-583044"></a>

## FPCGPointDeletionViewportExtension::RefreshLists

Plugins/PCG/Source/PCGEditor/Private/DeltaViewportExtensions/PCGPointDeletionViewportExtension.h, строка 29 · prototype

```
void FPCGPointDeletionViewportExtension::RefreshLists(const FPCGDeltaViewportContext & Context)
```

[Разбор связанной реализации](symbols-0584.md#sym-583026)

<a id="sym-583045"></a>

## FPCGPointDeletionViewportExtension::GetKeyBindings

Plugins/PCG/Source/PCGEditor/Private/DeltaViewportExtensions/PCGPointDeletionViewportExtension.h, строка 30 · function

```
TArray<FPCGDeltaKeyBinding> FPCGPointDeletionViewportExtension::GetKeyBindings()
```

AST · строки 30–30

```
30 Возвращает {{EKeys::Delete, [this]() { HandleDeletePressed(); }}}
```

<a id="sym-583046"></a>

## FPCGPointDeletionViewportExtension::GetKeyBindings::__anone795a06d0102

Plugins/PCG/Source/PCGEditor/Private/DeltaViewportExtensions/PCGPointDeletionViewportExtension.h, строка 30 · function

```
FPCGPointDeletionViewportExtension::GetKeyBindings::__anone795a06d0102()
```

Лямбда AST · строки 30–30

```
30 Захват лямбды — [this]
30 Вызывает HandleDeletePressed()
```

<a id="sym-583047"></a>

## FPCGPointDeletionViewportExtension::GetDisplayColor

Plugins/PCG/Source/PCGEditor/Private/DeltaViewportExtensions/PCGPointDeletionViewportExtension.h, строка 31 · prototype

```
FLinearColor FPCGPointDeletionViewportExtension::GetDisplayColor(const bool bIsSelected) const
```

[Разбор связанной реализации](symbols-0584.md#sym-583028)

<a id="sym-583048"></a>

## FPCGPointDeletionViewportExtension::GetDisplayTransform

Plugins/PCG/Source/PCGEditor/Private/DeltaViewportExtensions/PCGPointDeletionViewportExtension.h, строка 32 · prototype

```
FTransform FPCGPointDeletionViewportExtension::GetDisplayTransform(const FTransform & SourceElementTransform,const FConstStructView DeltaStruct) const
```

[Разбор связанной реализации](symbols-0584.md#sym-583029)

<a id="sym-583049"></a>

## FPCGPointDeletionViewportExtension::MatchesSourceElement

Plugins/PCG/Source/PCGEditor/Private/DeltaViewportExtensions/PCGPointDeletionViewportExtension.h, строка 33 · prototype

```
bool FPCGPointDeletionViewportExtension::MatchesSourceElement(const FTransform & SourceElementTransform,const FConstStructView DeltaStruct,const double SpatialTolerance) const
```

[Разбор связанной реализации](symbols-0584.md#sym-583030)

<a id="sym-583050"></a>

## FPCGPointDeletionViewportExtension::UsesTRSGizmo

Plugins/PCG/Source/PCGEditor/Private/DeltaViewportExtensions/PCGPointDeletionViewportExtension.h, строка 34 · function

```
bool FPCGPointDeletionViewportExtension::UsesTRSGizmo() const
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 34–34

```
34 Возвращает false
```

<a id="sym-583051"></a>

## FPCGPointDeletionViewportExtension::GetOriginalTransform

Plugins/PCG/Source/PCGEditor/Private/DeltaViewportExtensions/PCGPointDeletionViewportExtension.h, строка 35 · prototype

```
FTransform FPCGPointDeletionViewportExtension::GetOriginalTransform(const FConstStructView DeltaStruct) const
```

[Разбор связанной реализации](symbols-0584.md#sym-583031)

<a id="sym-583052"></a>

## FPCGPointDeletionViewportExtension::CollectRestorableKeys

Plugins/PCG/Source/PCGEditor/Private/DeltaViewportExtensions/PCGPointDeletionViewportExtension.h, строка 36 · prototype

```
void FPCGPointDeletionViewportExtension::CollectRestorableKeys(const FPCGDeltaCollection & Collection,TArray<FPCGDeltaKey> & OutKeys) const
```

[Разбор связанной реализации](symbols-0584.md#sym-583032)

<a id="sym-583053"></a>

## FPCGPointDeletionViewportExtension::OnGenerateDeletionRow

Plugins/PCG/Source/PCGEditor/Private/DeltaViewportExtensions/PCGPointDeletionViewportExtension.h, строка 40 · prototype

```
TSharedRef<ITableRow> FPCGPointDeletionViewportExtension::OnGenerateDeletionRow(TSharedPtr<FPCGPointDeletionDeltaEntry> Entry,const TSharedRef<STableViewBase> & OwnerTable)
```

[Разбор связанной реализации](symbols-0584.md#sym-583035)

<a id="sym-583054"></a>

## FPCGPointDeletionViewportExtension::IsSelectionDeletionDelta

Plugins/PCG/Source/PCGEditor/Private/DeltaViewportExtensions/PCGPointDeletionViewportExtension.h, строка 43 · prototype

```
bool FPCGPointDeletionViewportExtension::IsSelectionDeletionDelta() const
```

[Разбор связанной реализации](symbols-0584.md#sym-583038)

Комментарий исходника

```
Returns true if the current selection points to a deletion delta in the collection.
```

<a id="sym-583055"></a>

## FPCGPointDeletionViewportExtension::HandleDeletePressed

Plugins/PCG/Source/PCGEditor/Private/DeltaViewportExtensions/PCGPointDeletionViewportExtension.h, строка 46 · prototype

```
void FPCGPointDeletionViewportExtension::HandleDeletePressed()
```

[Разбор связанной реализации](symbols-0584.md#sym-583034)

Комментарий исходника

```
Toggles deletion on the selected point: creates a deletion delta or restores an existing one.
```

<a id="sym-583056"></a>

## PCGPointInsertionDelta::Helpers::InsertNewPoint

Plugins/PCG/Source/PCGEditor/Private/DeltaViewportExtensions/PCGPointInsertionViewportExtension.cpp, строка 30 · function

```
FPCGPoint & PCGPointInsertionDelta::Helpers::InsertNewPoint(FPCGPointInsertionDelta & Delta,const FTransform & ParentTransform)
```

Границы Ctags · строки 30–36

```
32 Объявляет — FPCGPoint& NewPoint = Delta.InsertedPoints.Emplace_GetRef();
33 Записывает в NewPoint.Transform значение ParentTransform
34 Вызывает NewPoint.Transform.SetScale3D(FVector::OneVector)
35 Возвращает NewPoint
```

<a id="sym-583057"></a>

## FPCGPointInsertionViewportExtension::CreateWidget

Plugins/PCG/Source/PCGEditor/Private/DeltaViewportExtensions/PCGPointInsertionViewportExtension.cpp, строка 39 · function

```
TSharedRef<SWidget> FPCGPointInsertionViewportExtension::CreateWidget(FPCGDeltaViewportCallbacks Callbacks)
```

AST · строки 39–109

```
41 Записывает в CachedCallbacks значение MoveTemp(Callbacks)
42 Вызывает InsertionEntries.Empty()
44 Объявляет — TSharedRef<SVerticalBox> BaseBox = SNew(SVerticalBox) // Insert Point button + SVerticalBox::Slot() .AutoHeight() .Padding(0.0f, 4.0f, 0.0f, 0.0f) [ SNew(SButton) .HAlign(HAlign_Center) .OnClicked(FOnClicked::CreateRaw(this, &FPCGPointInsertionViewportExtension::OnInsertPointClicked)) [ SNew(STextBlock) .Text(LOCTEXT("InsertPointButton", "Insert Point")) .Font(FCoreStyle::GetDefaultFontStyle("Regular", 8)) ] ] // Insertions list section + SVerticalBox::Slot() .AutoHeight() .Padding(0.0f, 8.0f, 0.0f, 2.0f) [ SAssignNew(InsertionListSection, SVerticalBox) .Visibility(EVisibility::Collapsed) // Header row: "Insertions" + "Remove All" + SVerticalBox::Slot() .AutoHeight() .Padding(0.0f, 0.0f, 0.0f, 4.0f) [ SNew(SHorizontalBox) + SHorizontalBox::Slot() .FillWidth(1.0f) .VAlign(VAlign_Center) [ SNew(STextBlock) .Text(LOCTEXT("InsertionsHeader", "Insertions")) .Font(FCoreStyle::GetDefaultFontStyle("Bold", 8)) ] + SHorizontalBox::Slot() .AutoWidth() .VAlign(VAlign_Center) [ SNew(SButton) .OnClicked(FOnClicked::CreateRaw(this, &FPCGPointInsertionViewportExtension::OnRemoveAllClicked)) [ SNew(STextBlock) .Text(LOCTEXT("RemoveAllInsertionsButton", "Remove All")) .Font(FCoreStyle::GetDefaultFontStyle("Regular", 8)) ] ] ] // Insertion list view + SVerticalBox::Slot() .AutoHeight() .MaxHeight(150.0f) [ SAssignNew(InsertionListView, SListView<TSharedPtr<FPCGPointInsertionDeltaEntry>>) .ListItemsSource(&InsertionEntries) .OnGenerateRow_Lambda([this](TSharedPtr<FPCGPointInsertionDeltaEntry> Entry, const TSharedRef<STableViewBase>& OwnerTable) -> TSharedRef<ITableRow> { return OnGenerateInsertionRow(Entry, OwnerTable); }) .SelectionMode(ESelectionMode::None) ] ];
108 Возвращает BaseBox
```

<a id="sym-583058"></a>

## FPCGPointInsertionViewportExtension::CreateWidget::__anon77a36f4f0102

Plugins/PCG/Source/PCGEditor/Private/DeltaViewportExtensions/PCGPointInsertionViewportExtension.cpp, строка 101 · function

```
TSharedRef<ITableRow> FPCGPointInsertionViewportExtension::CreateWidget::__anon77a36f4f0102(TSharedPtr<FPCGPointInsertionDeltaEntry> Entry, const TSharedRef<STableViewBase>& OwnerTable)
```

Лямбда AST · строки 101–103

```
100 Захват лямбды — [this]
102 Возвращает OnGenerateInsertionRow(Entry, OwnerTable)
```

<a id="sym-583059"></a>

## FPCGPointInsertionViewportExtension::RefreshLists

Plugins/PCG/Source/PCGEditor/Private/DeltaViewportExtensions/PCGPointInsertionViewportExtension.cpp, строка 111 · function

```
void FPCGPointInsertionViewportExtension::RefreshLists(const FPCGDeltaViewportContext & Context)
```

AST · строки 111–177

```
113 Записывает в CachedContext значение Context
117 Объявляет — TArray<TSharedPtr<FPCGPointInsertionDeltaEntry>> NewEntries;
119 Если (UPCGComponent* PCGComponent = Context.ActivePCGComponent.Get())
121   Если (FPCGSourceDataContainer* DataContainer = PCGComponent->GetExecutionState().GetSourceDataContainer())
123     Объявляет — FConstSharedStruct SharedStruct = DataContainer->Get<FPCGDeltaCollection>(Context.ActiveStorageKey);
124     Если (const FPCGDeltaCollection* Collection = SharedStruct.IsValid() ? SharedStruct.GetPtr<const FPCGDeltaCollection>() : nullptr)
126       Вызывает Collection->ForEachDelta([&NewEntries](const FPCGDeltaKey& DeltaKey, const TInstancedStruct<FPCGDeltaBase>& DeltaValue) -> bool { if (const FPCGPointInsertionDelta* InsertDelta = DeltaValue.GetPtr<FPCGPointInsertionDelta>()) { for (int32 i = 0; i < InsertDelta->InsertedPoints.Num(); ++i) { TSharedPtr<FPCGPointInsertionDeltaEntry> Entry = MakeShared<FPCGPointInsertionDeltaEntry>(); Entry->DeltaKey = DeltaKey; Entry->Index = i; Entry->Location = InsertDelta->InsertedPoints[i].Transform.GetLocation(); NewEntries.Add(Entry); } } return true; })
146 Объявляет — bool bListChanged = NewEntries.Num() != InsertionEntries.Num();
147 Если (!bListChanged)
149   Цикл — for (int32 i = 0; i < NewEntries.Num(); ++i)
151     Если (NewEntries[i]->DeltaKey != InsertionEntries[i]->DeltaKey || NewEntries[i]->Index != InsertionEntries[i]->Index)
153       Записывает в bListChanged значение true
154       Выходит из ближайшего цикла или switch — break;
158     Записывает в InsertionEntries[i]->Location значение NewEntries[i]->Location
162 Если (bListChanged)
164   Записывает в InsertionEntries значение MoveTemp(NewEntries)
166   Если (InsertionListView.IsValid())
168     Вызывает InsertionListView->RequestListRefresh()
172 Объявляет — const bool bHasInsertions = InsertionEntries.Num() > 0;
173 Если (InsertionListSection.IsValid())
175   Вызывает InsertionListSection->SetVisibility(bHasInsertions ? EVisibility::SelfHitTestInvisible : EVisibility::Collapsed)
```

<a id="sym-583060"></a>

## FPCGPointInsertionViewportExtension::RefreshLists::__anon77a36f4f0202

Plugins/PCG/Source/PCGEditor/Private/DeltaViewportExtensions/PCGPointInsertionViewportExtension.cpp, строка 127 · function

```
bool FPCGPointInsertionViewportExtension::RefreshLists::__anon77a36f4f0202(const FPCGDeltaKey& DeltaKey, const TInstancedStruct<FPCGDeltaBase>& DeltaValue)
```

Лямбда AST · строки 127–140

```
126 Захват лямбды — [&NewEntries]
128 Если (const FPCGPointInsertionDelta* InsertDelta = DeltaValue.GetPtr<FPCGPointInsertionDelta>())
130   Цикл — for (int32 i = 0; i < InsertDelta->InsertedPoints.Num(); ++i)
132     Объявляет — TSharedPtr<FPCGPointInsertionDeltaEntry> Entry = MakeShared<FPCGPointInsertionDeltaEntry>();
133     Записывает в Entry->DeltaKey значение DeltaKey
134     Записывает в Entry->Index значение i
135     Записывает в Entry->Location значение InsertDelta->InsertedPoints[i].Transform.GetLocation()
136     Вызывает NewEntries.Add(Entry)
139 Возвращает true
```

<a id="sym-583061"></a>

## FPCGPointInsertionViewportExtension::GetDisplayColor

Plugins/PCG/Source/PCGEditor/Private/DeltaViewportExtensions/PCGPointInsertionViewportExtension.cpp, строка 179 · function

```
FLinearColor FPCGPointInsertionViewportExtension::GetDisplayColor(const bool bIsSelected) const
```

Выбирает возвращаемое выражение по условию bIsSelected. При истинном условии вычисляется PCGPointInsertionDelta::Constants::SelectedColor, при ложном — PCGPointInsertionDelta::Constants::NormalColor.

AST · строки 179–182

```
181 Возвращает bIsSelected ? PCGPointInsertionDelta::Constants::SelectedColor : PCGPointInsertionDelta::Constants::NormalColor
```

<a id="sym-583062"></a>

## FPCGPointInsertionViewportExtension::GetInsertedElements

Plugins/PCG/Source/PCGEditor/Private/DeltaViewportExtensions/PCGPointInsertionViewportExtension.cpp, строка 184 · function

```
void FPCGPointInsertionViewportExtension::GetInsertedElements(const FPCGDeltaCollection & Collection,TArray<FInsertedViewportElement> & OutElements) const
```

AST · строки 184–197

```
186 Вызывает Collection.ForEachDelta([&OutElements](const FPCGDeltaKey& DeltaKey, const TInstancedStruct<FPCGDeltaBase>& DeltaValue) -> bool { if (const FPCGPointInsertionDelta* InsertDelta = DeltaValue.GetPtr<FPCGPointInsertionDelta>()) { for (int32 Index = 0; Index < InsertDelta->InsertedPoints.Num(); ++Index) { OutElements.Add({DeltaKey, Index, InsertDelta->InsertedPoints[Index].Transform}); } } return true; })
```

<a id="sym-583063"></a>

## FPCGPointInsertionViewportExtension::GetInsertedElements::__anon77a36f4f0302

Plugins/PCG/Source/PCGEditor/Private/DeltaViewportExtensions/PCGPointInsertionViewportExtension.cpp, строка 187 · function

```
bool FPCGPointInsertionViewportExtension::GetInsertedElements::__anon77a36f4f0302(const FPCGDeltaKey& DeltaKey, const TInstancedStruct<FPCGDeltaBase>& DeltaValue)
```

Лямбда AST · строки 187–196

```
186 Захват лямбды — [&OutElements]
188 Если (const FPCGPointInsertionDelta* InsertDelta = DeltaValue.GetPtr<FPCGPointInsertionDelta>())
190   Цикл — for (int32 Index = 0; Index < InsertDelta->InsertedPoints.Num(); ++Index)
192     Вызывает OutElements.Add({DeltaKey, Index, InsertDelta->InsertedPoints[Index].Transform})
195 Возвращает true
```

<a id="sym-583064"></a>

## FPCGPointInsertionViewportExtension::OnAltDrag

Plugins/PCG/Source/PCGEditor/Private/DeltaViewportExtensions/PCGPointInsertionViewportExtension.cpp, строка 199 · function

```
int32 FPCGPointInsertionViewportExtension::OnAltDrag(FPCGDeltaCollection & Collection,const FTransform & SourceTransform,FPCGDeltaKey & OutDeltaKey) const
```

AST · строки 199–210

```
201 Объявляет — FPCGPointInsertionDelta* InsertionDelta = FindOrCreateInsertionDelta(&Collection, &OutDeltaKey);
202 Если (!InsertionDelta)
204   Возвращает INDEX_NONE
207 Вызывает PCGPointInsertionDelta::Helpers::InsertNewPoint(*InsertionDelta, SourceTransform)
209 Возвращает InsertionDelta->InsertedPoints.Num() - 1
```

<a id="sym-583065"></a>

## FPCGPointInsertionViewportExtension::ApplyGizmoTransform

Plugins/PCG/Source/PCGEditor/Private/DeltaViewportExtensions/PCGPointInsertionViewportExtension.cpp, строка 212 · function

```
bool FPCGPointInsertionViewportExtension::ApplyGizmoTransform(const FTransform & NewTransform,TInstancedStruct<FPCGDeltaBase> & DeltaStruct,const int32 ElementIndex) const
```

AST · строки 212–227

```
214 Объявляет — FPCGPointInsertionDelta* InsertDelta = DeltaStruct.GetMutablePtr<FPCGPointInsertionDelta>();
215 Если (!InsertDelta)
217   Возвращает false
220 Если (InsertDelta->InsertedPoints.IsValidIndex(ElementIndex))
222   Записывает в InsertDelta->InsertedPoints[ElementIndex].Transform значение NewTransform
223   Возвращает true
226 Возвращает false
```

<a id="sym-583066"></a>

## FPCGPointInsertionViewportExtension::GetOrCreateMutableCollection

Plugins/PCG/Source/PCGEditor/Private/DeltaViewportExtensions/PCGPointInsertionViewportExtension.cpp, строка 229 · function

```
FPCGDeltaCollection * FPCGPointInsertionViewportExtension::GetOrCreateMutableCollection(FPCGSourceDataContainer * DataContainer)
```

AST · строки 229–247

```
231 Объявляет — FSharedStruct SharedStruct = DataContainer->GetMutable<FPCGDeltaCollection>(CachedContext.ActiveStorageKey);
232 Объявляет — FPCGDeltaCollection* Collection = SharedStruct.IsValid() ? SharedStruct.GetPtr<FPCGDeltaCollection>() : nullptr;
234 Если (!Collection)
236   Объявляет — FPCGDeltaCollection NewCollection;
237   Записывает в NewCollection.Settings.KeyPolicy значение EPCGDataOverrideKeyPolicy::Spatial
238   Записывает в NewCollection.Settings.KeyTarget значение EPCGSpatialKeyTarget::Position
239   Записывает в NewCollection.Settings.SpatialTolerance значение PCG::DataOverride::Constants::SpatialToleranceDefault
240   Вызывает DataContainer->Store(CachedContext.ActiveStorageKey, NewCollection)
242   Записывает в SharedStruct значение DataContainer->GetMutable<FPCGDeltaCollection>(CachedContext.ActiveStorageKey)
243   Записывает в Collection значение SharedStruct.IsValid() ? SharedStruct.GetPtr<FPCGDeltaCollection>() : nullptr
246 Возвращает Collection
```

<a id="sym-583067"></a>

## FPCGPointInsertionViewportExtension::FindOrCreateInsertionDelta

Plugins/PCG/Source/PCGEditor/Private/DeltaViewportExtensions/PCGPointInsertionViewportExtension.cpp, строка 249 · function

```
FPCGPointInsertionDelta * FPCGPointInsertionViewportExtension::FindOrCreateInsertionDelta(FPCGDeltaCollection * Collection,FPCGDeltaKey * OutKey)
```

AST · строки 249–276

```
251 Объявляет — FPCGPointInsertionDelta* InsertionDelta = nullptr;
253 Вызывает Collection->ForEachDelta([&InsertionDelta, OutKey](const FPCGDeltaKey& IterKey, TInstancedStruct<FPCGDeltaBase>& DeltaValue) -> bool { InsertionDelta = DeltaValue.GetMutablePtr<FPCGPointInsertionDelta>(); if (InsertionDelta && OutKey) { *OutKey = IterKey; } return !InsertionDelta; })
264 Если (!InsertionDelta)
266   Объявляет — const FPCGDeltaKey NewKey(PCGInsertionConstants::DefaultInsertionKeyHash, FPCGPointInsertionDelta::GetDeltaNameStatic());
267   Объявляет — TInstancedStruct<FPCGDeltaBase>& AddedRef = Collection->Add_GetRef(NewKey, TInstancedStruct<FPCGPointInsertionDelta>::Make(FPCGPointInsertionDelta()));
268   Записывает в InsertionDelta значение AddedRef.GetMutablePtr<FPCGPointInsertionDelta>()
269   Если (OutKey)
271     Записывает в *OutKey значение NewKey
275 Возвращает InsertionDelta
```

<a id="sym-583068"></a>

## FPCGPointInsertionViewportExtension::FindOrCreateInsertionDelta::__anon77a36f4f0402

Plugins/PCG/Source/PCGEditor/Private/DeltaViewportExtensions/PCGPointInsertionViewportExtension.cpp, строка 254 · function

```
bool FPCGPointInsertionViewportExtension::FindOrCreateInsertionDelta::__anon77a36f4f0402(const FPCGDeltaKey& IterKey, TInstancedStruct<FPCGDeltaBase>& DeltaValue)
```

Лямбда AST · строки 254–262

```
253 Захват лямбды — [&InsertionDelta, OutKey]
255 Записывает в InsertionDelta значение DeltaValue.GetMutablePtr<FPCGPointInsertionDelta>()
256 Если (InsertionDelta && OutKey)
258   Записывает в *OutKey значение IterKey
261 Возвращает !InsertionDelta
```

<a id="sym-583069"></a>

## FPCGPointInsertionViewportExtension::OnInsertPointClicked

Plugins/PCG/Source/PCGEditor/Private/DeltaViewportExtensions/PCGPointInsertionViewportExtension.cpp, строка 278 · function

```
FReply FPCGPointInsertionViewportExtension::OnInsertPointClicked()
```

AST · строки 278–284

```
280 Вызывает AddInsertedElement()
281 Вызывает RefreshLists(CachedContext)
283 Возвращает FReply::Handled()
```

<a id="sym-583070"></a>

## FPCGPointInsertionViewportExtension::OnRemoveAllClicked

Plugins/PCG/Source/PCGEditor/Private/DeltaViewportExtensions/PCGPointInsertionViewportExtension.cpp, строка 286 · function

```
FReply FPCGPointInsertionViewportExtension::OnRemoveAllClicked()
```

AST · строки 286–292

```
288 Вызывает RemoveAllInsertedElements()
289 Вызывает RefreshLists(CachedContext)
291 Возвращает FReply::Handled()
```

<a id="sym-583071"></a>

## FPCGPointInsertionViewportExtension::HandleDeletePressed

Plugins/PCG/Source/PCGEditor/Private/DeltaViewportExtensions/PCGPointInsertionViewportExtension.cpp, строка 294 · function

```
void FPCGPointInsertionViewportExtension::HandleDeletePressed()
```

AST · строки 294–307

```
296 Если (CachedContext.bSelectionActive && CachedContext.SelectedElementIndex != INDEX_NONE)
298   Вызывает RemoveInsertedElement(CachedContext.SelectedElementIndex)
300   Если (CachedCallbacks.ClearSelection)
302     Вызывает CachedCallbacks.ClearSelection()
306 Вызывает RefreshLists(CachedContext)
```

<a id="sym-583072"></a>

## FPCGPointInsertionViewportExtension::AddInsertedElement

Plugins/PCG/Source/PCGEditor/Private/DeltaViewportExtensions/PCGPointInsertionViewportExtension.cpp, строка 309 · function

```
void FPCGPointInsertionViewportExtension::AddInsertedElement()
```

AST · строки 309–359

```
311 Объявляет — UPCGComponent* PCGComponent = CachedContext.ActivePCGComponent.Get();
312 Если (!PCGComponent)
314   Завершает вызов без значения
317 Объявляет — FPCGSourceDataContainer* DataContainer = PCGComponent->GetExecutionState().GetSourceDataContainer();
318 Если (!DataContainer)
320   Завершает вызов без значения
323 Объявляет — FScopedTransaction Transaction(LOCTEXT("AddInsertedElement", "PCG Manual Edit: Add Inserted Point"));
324 Вызывает PCGComponent->Modify()
326 Объявляет — FPCGDeltaCollection* Collection = GetOrCreateMutableCollection(DataContainer);
327 Если (!Collection)
329   Завершает вызов без значения
332 Объявляет — FPCGDeltaKey InsertionDeltaKey;
333 Объявляет — FPCGPointInsertionDelta* InsertionDelta = FindOrCreateInsertionDelta(Collection, &InsertionDeltaKey);
334 Если (!InsertionDelta)
336   Завершает вызов без значения
339 Объявляет — FTransform NewTransform = FTransform::Identity;
340 Если (CachedContext.bSelectionActive)
342   Записывает в NewTransform значение CachedContext.SelectionTransform
344 Иначе
344   Если (AActor* Owner = PCGComponent->GetOwner())
346     Записывает в NewTransform значение Owner->GetActorTransform()
349 Вызывает PCGPointInsertionDelta::Helpers::InsertNewPoint(*InsertionDelta, NewTransform)
351 Объявляет — const int32 NewElementIndex = InsertionDelta->InsertedPoints.Num() - 1;
353 Вызывает PCG::DeltaViewportExtension::Helpers::MarkComponentDirty(PCGComponent, DataContainer)
355 Если (CachedCallbacks.SelectElement)
357   Вызывает CachedCallbacks.SelectElement(InsertionDeltaKey, NewElementIndex)
```

<a id="sym-583073"></a>

## FPCGPointInsertionViewportExtension::UpdateInsertedElementLocation

Plugins/PCG/Source/PCGEditor/Private/DeltaViewportExtensions/PCGPointInsertionViewportExtension.cpp, строка 361 · function

```
void FPCGPointInsertionViewportExtension::UpdateInsertedElementLocation(const FPCGDeltaKey & DeltaKey,const int32 Index,const FVector & NewLocation)
```

AST · строки 361–402

```
363 Объявляет — UPCGComponent* PCGComponent = CachedContext.ActivePCGComponent.Get();
364 Если (!PCGComponent)
366   Завершает вызов без значения
369 Объявляет — FPCGSourceDataContainer* DataContainer = PCGComponent->GetExecutionState().GetSourceDataContainer();
370 Если (!DataContainer)
372   Завершает вызов без значения
375 Объявляет — FSharedStruct SharedStruct = DataContainer->GetMutable<FPCGDeltaCollection>(CachedContext.ActiveStorageKey);
376 Объявляет — FPCGDeltaCollection* Collection = SharedStruct.IsValid() ? SharedStruct.GetPtr<FPCGDeltaCollection>() : nullptr;
377 Если (!Collection)
379   Завершает вызов без значения
382 Объявляет — FScopedTransaction Transaction(LOCTEXT("UpdateInsertedElementLocation", "PCG Manual Edit: Update Inserted Point Location"));
383 Вызывает PCGComponent->Modify()
385 Если (TInstancedStruct<FPCGDeltaBase>* DeltaStruct = Collection->Find(DeltaKey))
387   Если (FPCGPointInsertionDelta* InsertDelta = DeltaStruct->GetMutablePtr<FPCGPointInsertionDelta>())
389     Если (InsertDelta->InsertedPoints.IsValidIndex(Index))
391       Вызывает InsertDelta->InsertedPoints[Index].Transform.SetLocation(NewLocation)
396 Вызывает PCG::DeltaViewportExtension::Helpers::MarkComponentDirty(PCGComponent, DataContainer)
398 Если (CachedCallbacks.SelectElement)
400   Вызывает CachedCallbacks.SelectElement(DeltaKey, Index)
```

<a id="sym-583074"></a>

## FPCGPointInsertionViewportExtension::RemoveInsertedElement

Plugins/PCG/Source/PCGEditor/Private/DeltaViewportExtensions/PCGPointInsertionViewportExtension.cpp, строка 404 · function

```
void FPCGPointInsertionViewportExtension::RemoveInsertedElement(int32 Index)
```

AST · строки 404–444

```
406 Объявляет — UPCGComponent* PCGComponent = CachedContext.ActivePCGComponent.Get();
407 Если (!PCGComponent)
409   Завершает вызов без значения
412 Объявляет — FPCGSourceDataContainer* DataContainer = PCGComponent->GetExecutionState().GetSourceDataContainer();
413 Если (!DataContainer)
415   Завершает вызов без значения
418 Объявляет — FSharedStruct SharedStruct = DataContainer->GetMutable<FPCGDeltaCollection>(CachedContext.ActiveStorageKey);
419 Объявляет — FPCGDeltaCollection* Collection = SharedStruct.IsValid() ? SharedStruct.GetPtr<FPCGDeltaCollection>() : nullptr;
420 Если (!Collection)
422   Завершает вызов без значения
425 Объявляет — FScopedTransaction Transaction(LOCTEXT("RemoveInsertedElement", "PCG Manual Edit: Remove Inserted Point"));
426 Вызывает PCGComponent->Modify()
428 Вызывает Collection->ForEachDelta([Index](const FPCGDeltaKey& Key, TInstancedStruct<FPCGDeltaBase>& DeltaValue) -> bool { if (FPCGPointInsertionDelta* InsertDelta = DeltaValue.GetMutablePtr<FPCGPointInsertionDelta>()) { if (InsertDelta->InsertedPoints.IsValidIndex(Index)) { InsertDelta->InsertedPoints.RemoveAt(Index); } return false; } return true; })
443 Вызывает PCG::DeltaViewportExtension::Helpers::MarkComponentDirty(PCGComponent, DataContainer)
```

<a id="sym-583075"></a>

## FPCGPointInsertionViewportExtension::RemoveInsertedElement::__anon77a36f4f0502

Plugins/PCG/Source/PCGEditor/Private/DeltaViewportExtensions/PCGPointInsertionViewportExtension.cpp, строка 429 · function

```
bool FPCGPointInsertionViewportExtension::RemoveInsertedElement::__anon77a36f4f0502(const FPCGDeltaKey& Key, TInstancedStruct<FPCGDeltaBase>& DeltaValue)
```

Лямбда AST · строки 429–441

```
428 Захват лямбды — [Index]
430 Если (FPCGPointInsertionDelta* InsertDelta = DeltaValue.GetMutablePtr<FPCGPointInsertionDelta>())
432   Если (InsertDelta->InsertedPoints.IsValidIndex(Index))
434     Вызывает InsertDelta->InsertedPoints.RemoveAt(Index)
437   Возвращает false
440 Возвращает true
```

<a id="sym-583076"></a>

## FPCGPointInsertionViewportExtension::RemoveAllInsertedElements

Plugins/PCG/Source/PCGEditor/Private/DeltaViewportExtensions/PCGPointInsertionViewportExtension.cpp, строка 446 · function

```
void FPCGPointInsertionViewportExtension::RemoveAllInsertedElements()
```

AST · строки 446–486

```
448 Объявляет — UPCGComponent* PCGComponent = CachedContext.ActivePCGComponent.Get();
449 Если (!PCGComponent)
451   Завершает вызов без значения
454 Объявляет — FPCGSourceDataContainer* DataContainer = PCGComponent->GetExecutionState().GetSourceDataContainer();
455 Если (!DataContainer)
457   Завершает вызов без значения
460 Объявляет — FSharedStruct SharedStruct = DataContainer->GetMutable<FPCGDeltaCollection>(CachedContext.ActiveStorageKey);
461 Объявляет — FPCGDeltaCollection* Collection = SharedStruct.IsValid() ? SharedStruct.GetPtr<FPCGDeltaCollection>() : nullptr;
462 Если (!Collection)
464   Завершает вызов без значения
467 Объявляет — FScopedTransaction Transaction(LOCTEXT("RemoveAllInsertedElements", "PCG Manual Edit: Remove All Inserted Points"));
468 Вызывает PCGComponent->Modify()
470 Объявляет — TArray<FPCGDeltaKey> InsertionKeys;
471 Вызывает Collection->ForEachDelta([&InsertionKeys](const FPCGDeltaKey& DeltaKey, const TInstancedStruct<FPCGDeltaBase>& DeltaValue) -> bool { if (DeltaValue.GetPtr<FPCGPointInsertionDelta>()) { InsertionKeys.Add(DeltaKey); } return true; })
480 Перебор — for (const FPCGDeltaKey& Key : InsertionKeys)
482   Вызывает Collection->Remove(Key)
485 Вызывает PCG::DeltaViewportExtension::Helpers::MarkComponentDirty(PCGComponent, DataContainer)
```

<a id="sym-583077"></a>

## FPCGPointInsertionViewportExtension::RemoveAllInsertedElements::__anon77a36f4f0602

Plugins/PCG/Source/PCGEditor/Private/DeltaViewportExtensions/PCGPointInsertionViewportExtension.cpp, строка 472 · function

```
bool FPCGPointInsertionViewportExtension::RemoveAllInsertedElements::__anon77a36f4f0602(const FPCGDeltaKey& DeltaKey, const TInstancedStruct<FPCGDeltaBase>& DeltaValue)
```

Лямбда AST · строки 472–478

```
471 Захват лямбды — [&InsertionKeys]
473 Если (DeltaValue.GetPtr<FPCGPointInsertionDelta>())
475   Вызывает InsertionKeys.Add(DeltaKey)
477 Возвращает true
```

<a id="sym-583078"></a>

## FPCGPointInsertionViewportExtension::OnInsertionComponentCommitted

Plugins/PCG/Source/PCGEditor/Private/DeltaViewportExtensions/PCGPointInsertionViewportExtension.cpp, строка 488 · function

```
void FPCGPointInsertionViewportExtension::OnInsertionComponentCommitted(const int32 EntryIndex,const int32 AxisIndex,const double NewValue)
```

AST · строки 488–499

```
490 Перебор — for (const TSharedPtr<FPCGPointInsertionDeltaEntry>& Entry : InsertionEntries)
492   Если (Entry && Entry->Index == EntryIndex)
494     Записывает в Entry->Location[AxisIndex] значение NewValue
495     Вызывает UpdateInsertedElementLocation(Entry->DeltaKey, EntryIndex, Entry->Location)
496     Завершает вызов без значения
```

<a id="sym-583079"></a>

## FPCGPointInsertionViewportExtension::OnGenerateInsertionRow

Plugins/PCG/Source/PCGEditor/Private/DeltaViewportExtensions/PCGPointInsertionViewportExtension.cpp, строка 501 · function

```
TSharedRef<ITableRow> FPCGPointInsertionViewportExtension::OnGenerateInsertionRow(TSharedPtr<FPCGPointInsertionDeltaEntry> Entry,const TSharedRef<STableViewBase> & OwnerTable)
```

AST · строки 501–585

```
503 Объявляет — TWeakPtr<FPCGPointInsertionDeltaEntry> WeakEntry = Entry;
504 Объявляет — int32 EntryIndex = Entry->Index;
506 Возвращает SNew(STableRow<TSharedPtr<FPCGPointInsertionDeltaEntry>>, OwnerTable) [ SNew(SHorizontalBox) + SHorizontalBox::Slot() .FillWidth(1.0f) .VAlign(VAlign_Center) .Padding(4.0f, 1.0f) [ SNew(SVectorSlider<double>, /*bIsRotator=*/false, /*InProperty=*/nullptr) .VisibleText_0_Lambda([WeakEntry]() -> FString { TSharedPtr<FPCGPointInsertionDeltaEntry> Pinned = WeakEntry.Pin(); return Pinned ? FString::SanitizeFloat(Pinned->Location.X) : FString(); }) .VisibleText_1_Lambda([WeakEntry]() -> FString { TSharedPtr<FPCGPointInsertionDeltaEntry> Pinned = WeakEntry.Pin(); return Pinned ? FString::SanitizeFloat(Pinned->Location.Y) : FString(); }) .VisibleText_2_Lambda([WeakEntry]() -> FString { TSharedPtr<FPCGPointInsertionDeltaEntry> Pinned = WeakEntry.Pin(); return Pinned ? FString::SanitizeFloat(Pinned->Location.Z) : FString(); }) .OnNumericCommitted_Box_0(SVectorSlider<double>::FOnNumericValueCommitted::CreateLambda( [this, EntryIndex](const double V, ETextCommit::Type) { OnInsertionComponentCommitted(EntryIndex, 0, V); })) .OnNumericCommitted_Box_1(SVectorSlider<double>::FOnNumericValueCommitted::CreateLambda( [this, EntryIndex](const double V, ETextCommit::Type) { OnInsertionComponentCommitted(EntryIndex, 1, V); })) .OnNumericCommitted_Box_2(SVectorSlider<double>::FOnNumericValueCommitted::CreateLambda( [this, EntryIndex](const double V, ETextCommit::Type) { OnInsertionComponentCommitted(EntryIndex, 2, V); })) ] + SHorizontalBox::Slot() .AutoWidth() .VAlign(VAlign_Center) .Padding(2.0f, 0.0f) [ SNew(SButton) .ButtonStyle(FAppStyle::Get(), "SimpleButton") .ContentPadding(FMargin(1, 0)) .ToolTipText(LOCTEXT("SelectInsertionTooltip", "Select this inserted point")) .OnClicked_Lambda([this, WeakEntry]() -> FReply { if (CachedCallbacks.SelectElement) { if (TSharedPtr<FPCGPointInsertionDeltaEntry> Pinned = WeakEntry.Pin()) { CachedCallbacks.SelectElement(Pinned->DeltaKey, Pinned->Index); } } return FReply::Handled(); }) [ SNew(SImage) .Image(FAppStyle::Get().GetBrush("Icons.Search")) .ColorAndOpacity(FSlateColor::UseForeground()) ] ] + SHorizontalBox::Slot() .AutoWidth() .VAlign(VAlign_Center) .Padding(2.0f, 0.0f) [ SNew(SButton) .ButtonStyle(FAppStyle::Get(), "SimpleButton") .ContentPadding(FMargin(1, 0)) .ToolTipText(LOCTEXT("RemoveInsertionTooltip", "Remove this inserted point")) .OnClicked_Lambda([this, EntryIndex]() -> FReply { RemoveInsertedElement(EntryIndex); RefreshLists(CachedContext); return FReply::Handled(); }) [ SNew(SImage) .Image(FAppStyle::Get().GetBrush("Icons.Delete")) .ColorAndOpacity(FSlateColor::UseForeground()) ] ] ]
```

<a id="sym-583080"></a>

## FPCGPointInsertionViewportExtension::OnGenerateInsertionRow::__anon77a36f4f0702

Plugins/PCG/Source/PCGEditor/Private/DeltaViewportExtensions/PCGPointInsertionViewportExtension.cpp, строка 516 · function

```
FString FPCGPointInsertionViewportExtension::OnGenerateInsertionRow::__anon77a36f4f0702()
```

Лямбда AST · строки 516–519

```
515 Захват лямбды — [WeakEntry]
517 Объявляет — TSharedPtr<FPCGPointInsertionDeltaEntry> Pinned = WeakEntry.Pin();
518 Возвращает Pinned ? FString::SanitizeFloat(Pinned->Location.X) : FString()
```

<a id="sym-583081"></a>

## FPCGPointInsertionViewportExtension::OnGenerateInsertionRow::__anon77a36f4f0802

Plugins/PCG/Source/PCGEditor/Private/DeltaViewportExtensions/PCGPointInsertionViewportExtension.cpp, строка 521 · function

```
FString FPCGPointInsertionViewportExtension::OnGenerateInsertionRow::__anon77a36f4f0802()
```

Лямбда AST · строки 521–524

```
520 Захват лямбды — [WeakEntry]
522 Объявляет — TSharedPtr<FPCGPointInsertionDeltaEntry> Pinned = WeakEntry.Pin();
523 Возвращает Pinned ? FString::SanitizeFloat(Pinned->Location.Y) : FString()
```

<a id="sym-583082"></a>

## FPCGPointInsertionViewportExtension::OnGenerateInsertionRow::__anon77a36f4f0902

Plugins/PCG/Source/PCGEditor/Private/DeltaViewportExtensions/PCGPointInsertionViewportExtension.cpp, строка 526 · function

```
FString FPCGPointInsertionViewportExtension::OnGenerateInsertionRow::__anon77a36f4f0902()
```

Лямбда AST · строки 526–529

```
525 Захват лямбды — [WeakEntry]
527 Объявляет — TSharedPtr<FPCGPointInsertionDeltaEntry> Pinned = WeakEntry.Pin();
528 Возвращает Pinned ? FString::SanitizeFloat(Pinned->Location.Z) : FString()
```

<a id="sym-583083"></a>

## FPCGPointInsertionViewportExtension::OnGenerateInsertionRow::__anon77a36f4f0a02

Plugins/PCG/Source/PCGEditor/Private/DeltaViewportExtensions/PCGPointInsertionViewportExtension.cpp, строка 531 · function

```
FPCGPointInsertionViewportExtension::OnGenerateInsertionRow::__anon77a36f4f0a02(const double V, ETextCommit::Type)
```

Лямбда AST · строки 531–531

```
531 Захват лямбды — [this, EntryIndex]
531 Вызывает OnInsertionComponentCommitted(EntryIndex, 0, V)
```

<a id="sym-583084"></a>

## FPCGPointInsertionViewportExtension::OnGenerateInsertionRow::__anon77a36f4f0b02

Plugins/PCG/Source/PCGEditor/Private/DeltaViewportExtensions/PCGPointInsertionViewportExtension.cpp, строка 533 · function

```
FPCGPointInsertionViewportExtension::OnGenerateInsertionRow::__anon77a36f4f0b02(const double V, ETextCommit::Type)
```

Лямбда AST · строки 533–533

```
533 Захват лямбды — [this, EntryIndex]
533 Вызывает OnInsertionComponentCommitted(EntryIndex, 1, V)
```

<a id="sym-583085"></a>

## FPCGPointInsertionViewportExtension::OnGenerateInsertionRow::__anon77a36f4f0c02

Plugins/PCG/Source/PCGEditor/Private/DeltaViewportExtensions/PCGPointInsertionViewportExtension.cpp, строка 535 · function

```
FPCGPointInsertionViewportExtension::OnGenerateInsertionRow::__anon77a36f4f0c02(const double V, ETextCommit::Type)
```

Лямбда AST · строки 535–535

```
535 Захват лямбды — [this, EntryIndex]
535 Вызывает OnInsertionComponentCommitted(EntryIndex, 2, V)
```

<a id="sym-583086"></a>

## FPCGPointInsertionViewportExtension::OnGenerateInsertionRow::__anon77a36f4f0d02

Plugins/PCG/Source/PCGEditor/Private/DeltaViewportExtensions/PCGPointInsertionViewportExtension.cpp, строка 547 · function

```
FReply FPCGPointInsertionViewportExtension::OnGenerateInsertionRow::__anon77a36f4f0d02()
```

Лямбда AST · строки 547–556

```
546 Захват лямбды — [this, WeakEntry]
548 Если (CachedCallbacks.SelectElement)
550   Если (TSharedPtr<FPCGPointInsertionDeltaEntry> Pinned = WeakEntry.Pin())
552     Вызывает CachedCallbacks.SelectElement(Pinned->DeltaKey, Pinned->Index)
555 Возвращает FReply::Handled()
```

<a id="sym-583087"></a>

## FPCGPointInsertionViewportExtension::OnGenerateInsertionRow::__anon77a36f4f0e02

Plugins/PCG/Source/PCGEditor/Private/DeltaViewportExtensions/PCGPointInsertionViewportExtension.cpp, строка 573 · function

```
FReply FPCGPointInsertionViewportExtension::OnGenerateInsertionRow::__anon77a36f4f0e02()
```

Лямбда AST · строки 573–577

```
572 Захват лямбды — [this, EntryIndex]
574 Вызывает RemoveInsertedElement(EntryIndex)
575 Вызывает RefreshLists(CachedContext)
576 Возвращает FReply::Handled()
```

<a id="sym-583088"></a>

## FPCGPointInsertionViewportExtension::GetDisplayName

Plugins/PCG/Source/PCGEditor/Private/DeltaViewportExtensions/PCGPointInsertionViewportExtension.h, строка 32 · function

```
FText FPCGPointInsertionViewportExtension::GetDisplayName() const
```

Возвращает результат NSLOCTEXT с аргументами "PCGPointInsertionViewportExtension", "PointInsertionDisplayName", "Point Insertion". Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 32–32

```
32 Возвращает NSLOCTEXT("PCGPointInsertionViewportExtension", "PointInsertionDisplayName", "Point Insertion")
```

<a id="sym-583089"></a>

## FPCGPointInsertionViewportExtension::GetDeltaName

Plugins/PCG/Source/PCGEditor/Private/DeltaViewportExtensions/PCGPointInsertionViewportExtension.h, строка 33 · function

```
FName FPCGPointInsertionViewportExtension::GetDeltaName() const
```

Возвращает результат FPCGPointInsertionDelta::GetDeltaNameStatic без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 33–33

```
33 Возвращает FPCGPointInsertionDelta::GetDeltaNameStatic()
```

<a id="sym-583090"></a>

## FPCGPointInsertionViewportExtension::GetSortPriority

Plugins/PCG/Source/PCGEditor/Private/DeltaViewportExtensions/PCGPointInsertionViewportExtension.h, строка 34 · function

```
int32 FPCGPointInsertionViewportExtension::GetSortPriority() const
```

AST · строки 34–34

```
34 Возвращает 2
```

<a id="sym-583091"></a>

## FPCGPointInsertionViewportExtension::CreateWidget

Plugins/PCG/Source/PCGEditor/Private/DeltaViewportExtensions/PCGPointInsertionViewportExtension.h, строка 35 · prototype

```
TSharedRef<SWidget> FPCGPointInsertionViewportExtension::CreateWidget(FPCGDeltaViewportCallbacks Callbacks)
```

[Разбор связанной реализации](symbols-0584.md#sym-583057)

<a id="sym-583092"></a>

## FPCGPointInsertionViewportExtension::UpdateContext

Plugins/PCG/Source/PCGEditor/Private/DeltaViewportExtensions/PCGPointInsertionViewportExtension.h, строка 36 · function

```
void FPCGPointInsertionViewportExtension::UpdateContext(const FPCGDeltaViewportContext & Context)
```

Выполняет присваивание CachedContext из Context. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 36–36

```
36 Записывает в CachedContext значение Context
```

<a id="sym-583093"></a>

## FPCGPointInsertionViewportExtension::RefreshLists

Plugins/PCG/Source/PCGEditor/Private/DeltaViewportExtensions/PCGPointInsertionViewportExtension.h, строка 37 · prototype

```
void FPCGPointInsertionViewportExtension::RefreshLists(const FPCGDeltaViewportContext & Context)
```

[Разбор связанной реализации](symbols-0584.md#sym-583059)

<a id="sym-583094"></a>

## FPCGPointInsertionViewportExtension::GetKeyBindings

Plugins/PCG/Source/PCGEditor/Private/DeltaViewportExtensions/PCGPointInsertionViewportExtension.h, строка 38 · function

```
TArray<FPCGDeltaKeyBinding> FPCGPointInsertionViewportExtension::GetKeyBindings()
```

AST · строки 38–38

```
38 Возвращает {{EKeys::Delete, [this]() { HandleDeletePressed(); }}}
```

<a id="sym-583095"></a>

## FPCGPointInsertionViewportExtension::GetKeyBindings::__anona52278b40102

Plugins/PCG/Source/PCGEditor/Private/DeltaViewportExtensions/PCGPointInsertionViewportExtension.h, строка 38 · function

```
FPCGPointInsertionViewportExtension::GetKeyBindings::__anona52278b40102()
```

Лямбда AST · строки 38–38

```
38 Захват лямбды — [this]
38 Вызывает HandleDeletePressed()
```

<a id="sym-583096"></a>

## FPCGPointInsertionViewportExtension::GetDisplayColor

Plugins/PCG/Source/PCGEditor/Private/DeltaViewportExtensions/PCGPointInsertionViewportExtension.h, строка 39 · prototype

```
FLinearColor FPCGPointInsertionViewportExtension::GetDisplayColor(const bool bIsSelected) const
```

[Разбор связанной реализации](symbols-0584.md#sym-583061)

<a id="sym-583097"></a>

## FPCGPointInsertionViewportExtension::GetInsertedElements

Plugins/PCG/Source/PCGEditor/Private/DeltaViewportExtensions/PCGPointInsertionViewportExtension.h, строка 40 · prototype

```
void FPCGPointInsertionViewportExtension::GetInsertedElements(const FPCGDeltaCollection & Collection,TArray<FInsertedViewportElement> & OutElements) const
```

[Разбор связанной реализации](symbols-0584.md#sym-583062)

<a id="sym-583098"></a>

## FPCGPointInsertionViewportExtension::OnAltDrag

Plugins/PCG/Source/PCGEditor/Private/DeltaViewportExtensions/PCGPointInsertionViewportExtension.h, строка 41 · prototype

```
int32 FPCGPointInsertionViewportExtension::OnAltDrag(FPCGDeltaCollection & Collection,const FTransform & SourceTransform,FPCGDeltaKey & OutDeltaKey) const
```

[Разбор связанной реализации](symbols-0584.md#sym-583064)

<a id="sym-583099"></a>

## FPCGPointInsertionViewportExtension::ApplyGizmoTransform

Plugins/PCG/Source/PCGEditor/Private/DeltaViewportExtensions/PCGPointInsertionViewportExtension.h, строка 42 · prototype

```
bool FPCGPointInsertionViewportExtension::ApplyGizmoTransform(const FTransform & NewTransform,TInstancedStruct<FPCGDeltaBase> & DeltaStruct,const int32 ElementIndex) const
```

[Разбор связанной реализации](symbols-0584.md#sym-583065)

<a id="sym-583100"></a>

## FPCGPointInsertionViewportExtension::GetOrCreateMutableCollection

Plugins/PCG/Source/PCGEditor/Private/DeltaViewportExtensions/PCGPointInsertionViewportExtension.h, строка 47 · prototype

```
FPCGDeltaCollection * FPCGPointInsertionViewportExtension::GetOrCreateMutableCollection(FPCGSourceDataContainer * DataContainer)
```

[Разбор связанной реализации](symbols-0584.md#sym-583066)

Комментарий исходника

```
Get or create the mutable delta collection from the cached context.
```

<a id="sym-583101"></a>

## FPCGPointInsertionViewportExtension::FindOrCreateInsertionDelta

Plugins/PCG/Source/PCGEditor/Private/DeltaViewportExtensions/PCGPointInsertionViewportExtension.h, строка 50 · prototype

```
FPCGPointInsertionDelta * FPCGPointInsertionViewportExtension::FindOrCreateInsertionDelta(FPCGDeltaCollection * Collection,FPCGDeltaKey * OutKey=nullptr)
```

[Разбор связанной реализации](symbols-0584.md#sym-583067)

Комментарий исходника

```
Find or create the single insertion delta within the collection.
```

<a id="sym-583102"></a>

## FPCGPointInsertionViewportExtension::OnInsertPointClicked

Plugins/PCG/Source/PCGEditor/Private/DeltaViewportExtensions/PCGPointInsertionViewportExtension.h, строка 52 · prototype

```
FReply FPCGPointInsertionViewportExtension::OnInsertPointClicked()
```

[Разбор связанной реализации](symbols-0584.md#sym-583069)

<a id="sym-583103"></a>

## FPCGPointInsertionViewportExtension::OnRemoveAllClicked

Plugins/PCG/Source/PCGEditor/Private/DeltaViewportExtensions/PCGPointInsertionViewportExtension.h, строка 53 · prototype

```
FReply FPCGPointInsertionViewportExtension::OnRemoveAllClicked()
```

[Разбор связанной реализации](symbols-0584.md#sym-583070)

<a id="sym-583104"></a>

## FPCGPointInsertionViewportExtension::HandleDeletePressed

Plugins/PCG/Source/PCGEditor/Private/DeltaViewportExtensions/PCGPointInsertionViewportExtension.h, строка 55 · prototype

```
void FPCGPointInsertionViewportExtension::HandleDeletePressed()
```

[Разбор связанной реализации](symbols-0584.md#sym-583071)

<a id="sym-583105"></a>

## FPCGPointInsertionViewportExtension::AddInsertedElement

Plugins/PCG/Source/PCGEditor/Private/DeltaViewportExtensions/PCGPointInsertionViewportExtension.h, строка 56 · prototype

```
void FPCGPointInsertionViewportExtension::AddInsertedElement()
```

[Разбор связанной реализации](symbols-0584.md#sym-583072)

<a id="sym-583106"></a>

## FPCGPointInsertionViewportExtension::UpdateInsertedElementLocation

Plugins/PCG/Source/PCGEditor/Private/DeltaViewportExtensions/PCGPointInsertionViewportExtension.h, строка 57 · prototype

```
void FPCGPointInsertionViewportExtension::UpdateInsertedElementLocation(const FPCGDeltaKey & DeltaKey,const int32 Index,const FVector & NewLocation)
```

[Разбор связанной реализации](symbols-0584.md#sym-583073)

<a id="sym-583107"></a>

## FPCGPointInsertionViewportExtension::RemoveInsertedElement

Plugins/PCG/Source/PCGEditor/Private/DeltaViewportExtensions/PCGPointInsertionViewportExtension.h, строка 58 · prototype

```
void FPCGPointInsertionViewportExtension::RemoveInsertedElement(int32 Index)
```

[Разбор связанной реализации](symbols-0584.md#sym-583074)

<a id="sym-583108"></a>

## FPCGPointInsertionViewportExtension::RemoveAllInsertedElements

Plugins/PCG/Source/PCGEditor/Private/DeltaViewportExtensions/PCGPointInsertionViewportExtension.h, строка 59 · prototype

```
void FPCGPointInsertionViewportExtension::RemoveAllInsertedElements()
```

[Разбор связанной реализации](symbols-0584.md#sym-583076)

<a id="sym-583109"></a>

## FPCGPointInsertionViewportExtension::OnInsertionComponentCommitted

Plugins/PCG/Source/PCGEditor/Private/DeltaViewportExtensions/PCGPointInsertionViewportExtension.h, строка 60 · prototype

```
void FPCGPointInsertionViewportExtension::OnInsertionComponentCommitted(const int32 EntryIndex,const int32 AxisIndex,const double NewValue)
```

[Разбор связанной реализации](symbols-0584.md#sym-583078)

<a id="sym-583110"></a>

## FPCGPointInsertionViewportExtension::OnGenerateInsertionRow

Plugins/PCG/Source/PCGEditor/Private/DeltaViewportExtensions/PCGPointInsertionViewportExtension.h, строка 61 · prototype

```
TSharedRef<ITableRow> FPCGPointInsertionViewportExtension::OnGenerateInsertionRow(TSharedPtr<FPCGPointInsertionDeltaEntry> Entry,const TSharedRef<STableViewBase> & OwnerTable)
```

[Разбор связанной реализации](symbols-0584.md#sym-583079)

<a id="sym-583111"></a>

## FPCGPointTransformOffsetViewportExtension::GetDisplayColor

Plugins/PCG/Source/PCGEditor/Private/DeltaViewportExtensions/PCGPointTransformOffsetViewportExtension.cpp, строка 13 · function

```
FLinearColor FPCGPointTransformOffsetViewportExtension::GetDisplayColor(const bool bIsSelected) const
```

Выбирает возвращаемое выражение по условию bIsSelected. При истинном условии вычисляется PCG::PointTransformOffsetDelta::Constants::SelectedColor, при ложном — PCG::PointTransformOffsetDelta::Constants::NormalColor.

AST · строки 13–16

```
15 Возвращает bIsSelected ? PCG::PointTransformOffsetDelta::Constants::SelectedColor : PCG::PointTransformOffsetDelta::Constants::NormalColor
```

<a id="sym-583112"></a>

## FPCGPointTransformOffsetViewportExtension::GetDisplayTransform

Plugins/PCG/Source/PCGEditor/Private/DeltaViewportExtensions/PCGPointTransformOffsetViewportExtension.cpp, строка 18 · function

```
FTransform FPCGPointTransformOffsetViewportExtension::GetDisplayTransform(const FTransform & SourceElementTransform,const FConstStructView DeltaStruct) const
```

AST · строки 18–43

```
20 Если (const FPCGPointTransformOffsetDelta* TransformDelta = DeltaStruct.GetPtr<const FPCGPointTransformOffsetDelta>())
22   Объявляет — FTransform DisplayTransform = TransformDelta->OriginalTransform;
24   Если (TransformDelta->bOffsetPosition)
26     Вызывает DisplayTransform.AddToTranslation(TransformDelta->TransformOffset.GetLocation())
29   Если (TransformDelta->bOffsetRotation)
31     Вызывает DisplayTransform.SetRotation(TransformDelta->TransformOffset.GetRotation() * DisplayTransform.GetRotation())
34   Если (TransformDelta->bOffsetScale)
36     Вызывает DisplayTransform.SetScale3D(DisplayTransform.GetScale3D() * TransformDelta->TransformOffset.GetScale3D())
39   Возвращает DisplayTransform
42 Возвращает SourceElementTransform
```

<a id="sym-583113"></a>

## FPCGPointTransformOffsetViewportExtension::ApplyGizmoTransform

Plugins/PCG/Source/PCGEditor/Private/DeltaViewportExtensions/PCGPointTransformOffsetViewportExtension.cpp, строка 45 · function

```
bool FPCGPointTransformOffsetViewportExtension::ApplyGizmoTransform(const FTransform & NewTransform,TInstancedStruct<FPCGDeltaBase> & DeltaStruct,int32 ElementIndex) const
```

AST · строки 45–65

```
47 Если (FPCGPointTransformOffsetDelta* TransformDelta = DeltaStruct.GetMutablePtr<FPCGPointTransformOffsetDelta>())
49   Объявляет — const FTransform& Original = TransformDelta->OriginalTransform;
51   Вызывает TransformDelta->TransformOffset.SetLocation(NewTransform.GetLocation() - Original.GetLocation())
52   Вызывает TransformDelta->TransformOffset.SetRotation(NewTransform.GetRotation() * Original.GetRotation().Inverse())
54   Объявляет — const FVector OriginalScale = Original.GetScale3D();
55   Объявляет — const FVector NewScale = NewTransform.GetScale3D();
56   Вызывает TransformDelta->TransformOffset.SetScale3D(FVector( FMath::IsNearlyZero(OriginalScale.X) ? 1.0 : NewScale.X / OriginalScale.X, FMath::IsNearlyZero(OriginalScale.Y) ? 1.0 : NewScale.Y / OriginalScale.Y, FMath::IsNearlyZero(OriginalScale.Z) ? 1.0 : NewScale.Z / OriginalScale.Z))
61   Возвращает true
64 Возвращает false
```

<a id="sym-583114"></a>

## FPCGPointTransformOffsetViewportExtension::CreateNewDelta

Plugins/PCG/Source/PCGEditor/Private/DeltaViewportExtensions/PCGPointTransformOffsetViewportExtension.cpp, строка 67 · function

```
void FPCGPointTransformOffsetViewportExtension::CreateNewDelta(const FPCGDeltaKey & DeltaKey,FPCGDeltaCollection & Collection,const FTransform & OriginalTransform,const FTransform & NewTransform,const FPCGDeltaCreateContext & Context) const
```

AST · строки 67–94

```
74 Объявляет — FPCGPointTransformOffsetDelta NewDelta;
75 Записывает в NewDelta.OriginalTransform значение OriginalTransform
76 Записывает в NewDelta.Bounds значение Context.ComponentBounds
77 Записывает в NewDelta.bOffsetPosition значение bOverridePosition
78 Записывает в NewDelta.bOffsetRotation значение bOverrideRotation
79 Записывает в NewDelta.bOffsetScale значение bOverrideScale
81 Вызывает NewDelta.TransformOffset.SetLocation(NewTransform.GetLocation() - OriginalTransform.GetLocation())
82 Вызывает NewDelta.TransformOffset.SetRotation(NewTransform.GetRotation() * OriginalTransform.GetRotation().Inverse())
84 Объявляет — const FVector OrigScale = OriginalTransform.GetScale3D();
85 Объявляет — const FVector NewScale = NewTransform.GetScale3D();
86 Вызывает NewDelta.TransformOffset.SetScale3D(FVector( FMath::IsNearlyZero(OrigScale.X) ? 1.0 : NewScale.X / OrigScale.X, FMath::IsNearlyZero(OrigScale.Y) ? 1.0 : NewScale.Y / OrigScale.Y, FMath::IsNearlyZero(OrigScale.Z) ? 1.0 : NewScale.Z / OrigScale.Z))
91 Записывает в NewDelta.ElementIndex значение Context.OriginalElementIndex
93 Вызывает Collection.Add(DeltaKey, TInstancedStruct<FPCGPointTransformOffsetDelta>::Make(MoveTemp(NewDelta)))
```

<a id="sym-583115"></a>

## FPCGPointTransformOffsetViewportExtension::GetCheckboxGroupLabel

Plugins/PCG/Source/PCGEditor/Private/DeltaViewportExtensions/PCGPointTransformOffsetViewportExtension.cpp, строка 96 · function

```
FText FPCGPointTransformOffsetViewportExtension::GetCheckboxGroupLabel() const
```

Возвращает результат LOCTEXT с аргументами "TransformLabel", "Transform:". Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 96–99

```
98 Возвращает LOCTEXT("TransformLabel", "Transform:")
```

<a id="sym-583116"></a>

## FPCGPointTransformOffsetViewportExtension::GetListHeaderLabel

Plugins/PCG/Source/PCGEditor/Private/DeltaViewportExtensions/PCGPointTransformOffsetViewportExtension.cpp, строка 101 · function

```
FText FPCGPointTransformOffsetViewportExtension::GetListHeaderLabel() const
```

Возвращает результат LOCTEXT с аргументами "TransformsHeader", "Transforms". Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 101–104

```
103 Возвращает LOCTEXT("TransformsHeader", "Transforms")
```

<a id="sym-583117"></a>

## FPCGPointTransformOffsetViewportExtension::GetDisplayVector

Plugins/PCG/Source/PCGEditor/Private/DeltaViewportExtensions/PCGPointTransformOffsetViewportExtension.cpp, строка 106 · function

```
FVector FPCGPointTransformOffsetViewportExtension::GetDisplayVector(const TInstancedStruct<FPCGDeltaBase> & Delta) const
```

AST · строки 106–114

```
108 Если (const FPCGPointTransformOffsetDelta* TransformDelta = Delta.GetPtr<FPCGPointTransformOffsetDelta>())
110   Возвращает TransformDelta->TransformOffset.GetLocation()
113 Возвращает FVector::ZeroVector
```

<a id="sym-583118"></a>

## FPCGPointTransformOffsetViewportExtension::SetDisplayVector

Plugins/PCG/Source/PCGEditor/Private/DeltaViewportExtensions/PCGPointTransformOffsetViewportExtension.cpp, строка 116 · function

```
void FPCGPointTransformOffsetViewportExtension::SetDisplayVector(TInstancedStruct<FPCGDeltaBase> & Delta,const FVector & NewValue) const
```

AST · строки 116–122

```
118 Если (FPCGPointTransformOffsetDelta* TransformDelta = Delta.GetMutablePtr<FPCGPointTransformOffsetDelta>())
120   Вызывает TransformDelta->TransformOffset.SetLocation(NewValue)
```

<a id="sym-583119"></a>

## FPCGPointTransformOffsetViewportExtension::IsManagedDelta

Plugins/PCG/Source/PCGEditor/Private/DeltaViewportExtensions/PCGPointTransformOffsetViewportExtension.cpp, строка 124 · function

```
bool FPCGPointTransformOffsetViewportExtension::IsManagedDelta(const TInstancedStruct<FPCGDeltaBase> & Delta) const
```

AST · строки 124–127

```
126 Возвращает Delta.GetPtr<FPCGPointTransformOffsetDelta>() != nullptr
```

<a id="sym-583120"></a>

## FPCGPointTransformOffsetViewportExtension::SetDeltaOverrideFlags

Plugins/PCG/Source/PCGEditor/Private/DeltaViewportExtensions/PCGPointTransformOffsetViewportExtension.cpp, строка 129 · function

```
void FPCGPointTransformOffsetViewportExtension::SetDeltaOverrideFlags(TInstancedStruct<FPCGDeltaBase> & Delta,const bool bPosition,const bool bRotation,const bool bScale) const
```

AST · строки 129–137

```
131 Если (FPCGPointTransformOffsetDelta* TransformDelta = Delta.GetMutablePtr<FPCGPointTransformOffsetDelta>())
133   Записывает в TransformDelta->bOffsetPosition значение bPosition
134   Записывает в TransformDelta->bOffsetRotation значение bRotation
135   Записывает в TransformDelta->bOffsetScale значение bScale
```

<a id="sym-583121"></a>

## FPCGPointTransformOffsetViewportExtension::DeltaOverrideFlagsMatch

Plugins/PCG/Source/PCGEditor/Private/DeltaViewportExtensions/PCGPointTransformOffsetViewportExtension.cpp, строка 139 · function

```
bool FPCGPointTransformOffsetViewportExtension::DeltaOverrideFlagsMatch(const TInstancedStruct<FPCGDeltaBase> & Delta,const bool bPosition,const bool bRotation,const bool bScale) const
```

AST · строки 139–149

```
141 Если (const FPCGPointTransformOffsetDelta* TransformDelta = Delta.GetPtr<FPCGPointTransformOffsetDelta>())
143   Возвращает TransformDelta->bOffsetPosition == bPosition && TransformDelta->bOffsetRotation == bRotation && TransformDelta->bOffsetScale == bScale
148 Возвращает true
```

<a id="sym-583122"></a>

## FPCGPointTransformOffsetViewportExtension::GetElementIndex

Plugins/PCG/Source/PCGEditor/Private/DeltaViewportExtensions/PCGPointTransformOffsetViewportExtension.cpp, строка 151 · function

```
int32 FPCGPointTransformOffsetViewportExtension::GetElementIndex(const TInstancedStruct<FPCGDeltaBase> & Delta) const
```

AST · строки 151–159

```
153 Если (const FPCGPointTransformOffsetDelta* TransformDelta = Delta.GetPtr<FPCGPointTransformOffsetDelta>())
155   Возвращает TransformDelta->ElementIndex
158 Возвращает INDEX_NONE
```

<a id="sym-583123"></a>

## FPCGPointTransformOffsetViewportExtension::GetDisplayName

Plugins/PCG/Source/PCGEditor/Private/DeltaViewportExtensions/PCGPointTransformOffsetViewportExtension.h, строка 12 · function

```
FText FPCGPointTransformOffsetViewportExtension::GetDisplayName() const
```

Возвращает результат NSLOCTEXT с аргументами "PCGPointTransformOffsetViewportExtension", "PointTransformOffsetDisplayName", "Point Transform Offset". Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 12–12

```
12 Возвращает NSLOCTEXT("PCGPointTransformOffsetViewportExtension", "PointTransformOffsetDisplayName", "Point Transform Offset")
```

<a id="sym-583124"></a>

## FPCGPointTransformOffsetViewportExtension::GetDeltaName

Plugins/PCG/Source/PCGEditor/Private/DeltaViewportExtensions/PCGPointTransformOffsetViewportExtension.h, строка 13 · function

```
FName FPCGPointTransformOffsetViewportExtension::GetDeltaName() const
```

Возвращает результат FPCGPointTransformOffsetDelta::GetDeltaNameStatic без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 13–13

```
13 Возвращает FPCGPointTransformOffsetDelta::GetDeltaNameStatic()
```

<a id="sym-583125"></a>

## FPCGPointTransformOffsetViewportExtension::GetSortPriority

Plugins/PCG/Source/PCGEditor/Private/DeltaViewportExtensions/PCGPointTransformOffsetViewportExtension.h, строка 14 · function

```
int32 FPCGPointTransformOffsetViewportExtension::GetSortPriority() const
```

AST · строки 14–14

```
14 Возвращает 1
```

<a id="sym-583126"></a>

## FPCGPointTransformOffsetViewportExtension::GetDisplayColor

Plugins/PCG/Source/PCGEditor/Private/DeltaViewportExtensions/PCGPointTransformOffsetViewportExtension.h, строка 15 · prototype

```
FLinearColor FPCGPointTransformOffsetViewportExtension::GetDisplayColor(bool bIsSelected) const
```

[Разбор связанной реализации](symbols-0584.md#sym-583111)

<a id="sym-583127"></a>

## FPCGPointTransformOffsetViewportExtension::GetDisplayTransform

Plugins/PCG/Source/PCGEditor/Private/DeltaViewportExtensions/PCGPointTransformOffsetViewportExtension.h, строка 16 · prototype

```
FTransform FPCGPointTransformOffsetViewportExtension::GetDisplayTransform(const FTransform & SourceElementTransform,FConstStructView DeltaStruct) const
```

[Разбор связанной реализации](symbols-0584.md#sym-583112)

<a id="sym-583128"></a>

## FPCGPointTransformOffsetViewportExtension::ApplyGizmoTransform

Plugins/PCG/Source/PCGEditor/Private/DeltaViewportExtensions/PCGPointTransformOffsetViewportExtension.h, строка 17 · prototype

```
bool FPCGPointTransformOffsetViewportExtension::ApplyGizmoTransform(const FTransform & NewTransform,TInstancedStruct<FPCGDeltaBase> & DeltaStruct,int32 ElementIndex) const
```

[Разбор связанной реализации](symbols-0584.md#sym-583113)

<a id="sym-583129"></a>

## FPCGPointTransformOffsetViewportExtension::CreateNewDelta

Plugins/PCG/Source/PCGEditor/Private/DeltaViewportExtensions/PCGPointTransformOffsetViewportExtension.h, строка 18 · prototype

```
void FPCGPointTransformOffsetViewportExtension::CreateNewDelta(const FPCGDeltaKey & DeltaKey,FPCGDeltaCollection & Collection,const FTransform & OriginalTransform,const FTransform & NewTransform,const FPCGDeltaCreateContext & Context) const
```

[Разбор связанной реализации](symbols-0584.md#sym-583114)

<a id="sym-583130"></a>

## FPCGPointTransformOffsetViewportExtension::GetCheckboxGroupLabel

Plugins/PCG/Source/PCGEditor/Private/DeltaViewportExtensions/PCGPointTransformOffsetViewportExtension.h, строка 28 · prototype

```
FText FPCGPointTransformOffsetViewportExtension::GetCheckboxGroupLabel() const
```

[Разбор связанной реализации](symbols-0584.md#sym-583115)

Комментарий исходника

```
~Begin FPCGPointTransformViewportExtensionBase interface
```

<a id="sym-583131"></a>

## FPCGPointTransformOffsetViewportExtension::GetListHeaderLabel

Plugins/PCG/Source/PCGEditor/Private/DeltaViewportExtensions/PCGPointTransformOffsetViewportExtension.h, строка 29 · prototype

```
FText FPCGPointTransformOffsetViewportExtension::GetListHeaderLabel() const
```

[Разбор связанной реализации](symbols-0584.md#sym-583116)

<a id="sym-583132"></a>

## FPCGPointTransformOffsetViewportExtension::GetDisplayVector

Plugins/PCG/Source/PCGEditor/Private/DeltaViewportExtensions/PCGPointTransformOffsetViewportExtension.h, строка 30 · prototype

```
FVector FPCGPointTransformOffsetViewportExtension::GetDisplayVector(const TInstancedStruct<FPCGDeltaBase> & Delta) const
```

[Разбор связанной реализации](symbols-0584.md#sym-583117)

<a id="sym-583133"></a>

## FPCGPointTransformOffsetViewportExtension::SetDisplayVector

Plugins/PCG/Source/PCGEditor/Private/DeltaViewportExtensions/PCGPointTransformOffsetViewportExtension.h, строка 31 · prototype

```
void FPCGPointTransformOffsetViewportExtension::SetDisplayVector(TInstancedStruct<FPCGDeltaBase> & Delta,const FVector & NewValue) const
```

[Разбор связанной реализации](symbols-0584.md#sym-583118)

<a id="sym-583134"></a>

## FPCGPointTransformOffsetViewportExtension::IsManagedDelta

Plugins/PCG/Source/PCGEditor/Private/DeltaViewportExtensions/PCGPointTransformOffsetViewportExtension.h, строка 32 · prototype

```
bool FPCGPointTransformOffsetViewportExtension::IsManagedDelta(const TInstancedStruct<FPCGDeltaBase> & Delta) const
```

[Разбор связанной реализации](symbols-0584.md#sym-583119)

<a id="sym-583135"></a>

## FPCGPointTransformOffsetViewportExtension::SetDeltaOverrideFlags

Plugins/PCG/Source/PCGEditor/Private/DeltaViewportExtensions/PCGPointTransformOffsetViewportExtension.h, строка 33 · prototype

```
void FPCGPointTransformOffsetViewportExtension::SetDeltaOverrideFlags(TInstancedStruct<FPCGDeltaBase> & Delta,bool bPosition,bool bRotation,bool bScale) const
```

[Разбор связанной реализации](symbols-0584.md#sym-583120)

<a id="sym-583136"></a>

## FPCGPointTransformOffsetViewportExtension::DeltaOverrideFlagsMatch

Plugins/PCG/Source/PCGEditor/Private/DeltaViewportExtensions/PCGPointTransformOffsetViewportExtension.h, строка 34 · prototype

```
bool FPCGPointTransformOffsetViewportExtension::DeltaOverrideFlagsMatch(const TInstancedStruct<FPCGDeltaBase> & Delta,bool bPosition,bool bRotation,bool bScale) const
```

[Разбор связанной реализации](symbols-0584.md#sym-583121)

<a id="sym-583137"></a>

## FPCGPointTransformOffsetViewportExtension::GetElementIndex

Plugins/PCG/Source/PCGEditor/Private/DeltaViewportExtensions/PCGPointTransformOffsetViewportExtension.h, строка 35 · prototype

```
int32 FPCGPointTransformOffsetViewportExtension::GetElementIndex(const TInstancedStruct<FPCGDeltaBase> & Delta) const
```

[Разбор связанной реализации](symbols-0584.md#sym-583122)

<a id="sym-583138"></a>

## FPCGPointTransformViewportExtension::GetDisplayColor

Plugins/PCG/Source/PCGEditor/Private/DeltaViewportExtensions/PCGPointTransformViewportExtension.cpp, строка 13 · function

```
FLinearColor FPCGPointTransformViewportExtension::GetDisplayColor(const bool bIsSelected) const
```

Выбирает возвращаемое выражение по условию bIsSelected. При истинном условии вычисляется PCG::PointTransformDelta::Constants::SelectedColor, при ложном — PCG::PointTransformDelta::Constants::NormalColor.

AST · строки 13–16

```
15 Возвращает bIsSelected ? PCG::PointTransformDelta::Constants::SelectedColor : PCG::PointTransformDelta::Constants::NormalColor
```

<a id="sym-583139"></a>

## FPCGPointTransformViewportExtension::GetDisplayTransform

Plugins/PCG/Source/PCGEditor/Private/DeltaViewportExtensions/PCGPointTransformViewportExtension.cpp, строка 18 · function

```
FTransform FPCGPointTransformViewportExtension::GetDisplayTransform(const FTransform & SourceElementTransform,const FConstStructView DeltaStruct) const
```

AST · строки 18–26

```
20 Если (const FPCGPointTransformDelta* TransformDelta = DeltaStruct.GetPtr<const FPCGPointTransformDelta>())
22   Возвращает TransformDelta->TransformOverride
25 Возвращает SourceElementTransform
```

<a id="sym-583140"></a>

## FPCGPointTransformViewportExtension::ApplyGizmoTransform

Plugins/PCG/Source/PCGEditor/Private/DeltaViewportExtensions/PCGPointTransformViewportExtension.cpp, строка 28 · function

```
bool FPCGPointTransformViewportExtension::ApplyGizmoTransform(const FTransform & NewTransform,TInstancedStruct<FPCGDeltaBase> & DeltaStruct,int32 ElementIndex) const
```

AST · строки 28–37

```
30 Если (FPCGPointTransformDelta* TransformDelta = DeltaStruct.GetMutablePtr<FPCGPointTransformDelta>())
32   Записывает в TransformDelta->TransformOverride значение NewTransform
33   Возвращает true
36 Возвращает false
```

<a id="sym-583141"></a>

## FPCGPointTransformViewportExtension::CreateNewDelta

Plugins/PCG/Source/PCGEditor/Private/DeltaViewportExtensions/PCGPointTransformViewportExtension.cpp, строка 39 · function

```
void FPCGPointTransformViewportExtension::CreateNewDelta(const FPCGDeltaKey & DeltaKey,FPCGDeltaCollection & Collection,const FTransform & OriginalTransform,const FTransform & NewTransform,const FPCGDeltaCreateContext & Context) const
```

AST · строки 39–57

```
46 Объявляет — FPCGPointTransformDelta NewDelta;
47 Записывает в NewDelta.OriginalTransform значение OriginalTransform
48 Записывает в NewDelta.TransformOverride значение NewTransform
49 Записывает в NewDelta.Bounds значение Context.ComponentBounds
50 Записывает в NewDelta.bOverridePosition значение bOverridePosition
51 Записывает в NewDelta.bOverrideRotation значение bOverrideRotation
52 Записывает в NewDelta.bOverrideScale значение bOverrideScale
54 Записывает в NewDelta.ElementIndex значение Context.OriginalElementIndex
56 Вызывает Collection.Add(DeltaKey, TInstancedStruct<FPCGPointTransformDelta>::Make(MoveTemp(NewDelta)))
```

<a id="sym-583142"></a>

## FPCGPointTransformViewportExtension::GetCheckboxGroupLabel

Plugins/PCG/Source/PCGEditor/Private/DeltaViewportExtensions/PCGPointTransformViewportExtension.cpp, строка 59 · function

```
FText FPCGPointTransformViewportExtension::GetCheckboxGroupLabel() const
```

Возвращает результат LOCTEXT с аргументами "OverrideLabel", "Override:". Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 59–62

```
61 Возвращает LOCTEXT("OverrideLabel", "Override:")
```

<a id="sym-583143"></a>

## FPCGPointTransformViewportExtension::GetListHeaderLabel

Plugins/PCG/Source/PCGEditor/Private/DeltaViewportExtensions/PCGPointTransformViewportExtension.cpp, строка 64 · function

```
FText FPCGPointTransformViewportExtension::GetListHeaderLabel() const
```

Возвращает результат LOCTEXT с аргументами "TransformsHeader", "Transforms". Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 64–67

```
66 Возвращает LOCTEXT("TransformsHeader", "Transforms")
```

<a id="sym-583144"></a>

## FPCGPointTransformViewportExtension::GetDisplayVector

Plugins/PCG/Source/PCGEditor/Private/DeltaViewportExtensions/PCGPointTransformViewportExtension.cpp, строка 69 · function

```
FVector FPCGPointTransformViewportExtension::GetDisplayVector(const TInstancedStruct<FPCGDeltaBase> & Delta) const
```

AST · строки 69–77

```
71 Если (const FPCGPointTransformDelta* TransformDelta = Delta.GetPtr<FPCGPointTransformDelta>())
73   Возвращает TransformDelta->TransformOverride.GetLocation()
76 Возвращает FVector::ZeroVector
```

<a id="sym-583145"></a>

## FPCGPointTransformViewportExtension::SetDisplayVector

Plugins/PCG/Source/PCGEditor/Private/DeltaViewportExtensions/PCGPointTransformViewportExtension.cpp, строка 79 · function

```
void FPCGPointTransformViewportExtension::SetDisplayVector(TInstancedStruct<FPCGDeltaBase> & Delta,const FVector & NewValue) const
```

AST · строки 79–85

```
81 Если (FPCGPointTransformDelta* TransformDelta = Delta.GetMutablePtr<FPCGPointTransformDelta>())
83   Вызывает TransformDelta->TransformOverride.SetLocation(NewValue)
```

<a id="sym-583146"></a>

## FPCGPointTransformViewportExtension::IsManagedDelta

Plugins/PCG/Source/PCGEditor/Private/DeltaViewportExtensions/PCGPointTransformViewportExtension.cpp, строка 87 · function

```
bool FPCGPointTransformViewportExtension::IsManagedDelta(const TInstancedStruct<FPCGDeltaBase> & Delta) const
```

AST · строки 87–90

```
89 Возвращает Delta.GetPtr<FPCGPointTransformDelta>() != nullptr
```

<a id="sym-583147"></a>

## FPCGPointTransformViewportExtension::SetDeltaOverrideFlags

Plugins/PCG/Source/PCGEditor/Private/DeltaViewportExtensions/PCGPointTransformViewportExtension.cpp, строка 92 · function

```
void FPCGPointTransformViewportExtension::SetDeltaOverrideFlags(TInstancedStruct<FPCGDeltaBase> & Delta,bool bPosition,bool bRotation,bool bScale) const
```

AST · строки 92–100

```
94 Если (FPCGPointTransformDelta* TransformDelta = Delta.GetMutablePtr<FPCGPointTransformDelta>())
96   Записывает в TransformDelta->bOverridePosition значение bPosition
97   Записывает в TransformDelta->bOverrideRotation значение bRotation
98   Записывает в TransformDelta->bOverrideScale значение bScale
```

<a id="sym-583148"></a>

## FPCGPointTransformViewportExtension::DeltaOverrideFlagsMatch

Plugins/PCG/Source/PCGEditor/Private/DeltaViewportExtensions/PCGPointTransformViewportExtension.cpp, строка 102 · function

```
bool FPCGPointTransformViewportExtension::DeltaOverrideFlagsMatch(const TInstancedStruct<FPCGDeltaBase> & Delta,bool bPosition,bool bRotation,bool bScale) const
```

AST · строки 102–112

```
104 Если (const FPCGPointTransformDelta* TransformDelta = Delta.GetPtr<FPCGPointTransformDelta>())
106   Возвращает TransformDelta->bOverridePosition == bPosition && TransformDelta->bOverrideRotation == bRotation && TransformDelta->bOverrideScale == bScale
111 Возвращает true
```

<a id="sym-583149"></a>

## FPCGPointTransformViewportExtension::GetElementIndex

Plugins/PCG/Source/PCGEditor/Private/DeltaViewportExtensions/PCGPointTransformViewportExtension.cpp, строка 114 · function

```
int32 FPCGPointTransformViewportExtension::GetElementIndex(const TInstancedStruct<FPCGDeltaBase> & Delta) const
```

AST · строки 114–122

```
116 Если (const FPCGPointTransformDelta* TransformDelta = Delta.GetPtr<FPCGPointTransformDelta>())
118   Возвращает TransformDelta->ElementIndex
121 Возвращает INDEX_NONE
```

<a id="sym-583150"></a>

## FPCGPointTransformViewportExtension::GetDisplayName

Plugins/PCG/Source/PCGEditor/Private/DeltaViewportExtensions/PCGPointTransformViewportExtension.h, строка 12 · function

```
FText FPCGPointTransformViewportExtension::GetDisplayName() const
```

Возвращает результат NSLOCTEXT с аргументами "PCGPointTransformViewportExtension", "PointTransformDisplayName", "Point Transform". Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 12–12

```
12 Возвращает NSLOCTEXT("PCGPointTransformViewportExtension", "PointTransformDisplayName", "Point Transform")
```

<a id="sym-583151"></a>

## FPCGPointTransformViewportExtension::GetDeltaName

Plugins/PCG/Source/PCGEditor/Private/DeltaViewportExtensions/PCGPointTransformViewportExtension.h, строка 13 · function

```
FName FPCGPointTransformViewportExtension::GetDeltaName() const
```

Возвращает результат FPCGPointTransformDelta::GetDeltaNameStatic без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 13–13

```
13 Возвращает FPCGPointTransformDelta::GetDeltaNameStatic()
```

<a id="sym-583152"></a>

## FPCGPointTransformViewportExtension::GetSortPriority

Plugins/PCG/Source/PCGEditor/Private/DeltaViewportExtensions/PCGPointTransformViewportExtension.h, строка 14 · function

```
int32 FPCGPointTransformViewportExtension::GetSortPriority() const
```

AST · строки 14–14

```
14 Возвращает 0
```

<a id="sym-583153"></a>

## FPCGPointTransformViewportExtension::GetDisplayColor

Plugins/PCG/Source/PCGEditor/Private/DeltaViewportExtensions/PCGPointTransformViewportExtension.h, строка 15 · prototype

```
FLinearColor FPCGPointTransformViewportExtension::GetDisplayColor(bool bIsSelected) const
```

[Разбор связанной реализации](symbols-0584.md#sym-583138)

<a id="sym-583154"></a>

## FPCGPointTransformViewportExtension::GetDisplayTransform

Plugins/PCG/Source/PCGEditor/Private/DeltaViewportExtensions/PCGPointTransformViewportExtension.h, строка 16 · prototype

```
FTransform FPCGPointTransformViewportExtension::GetDisplayTransform(const FTransform & SourceElementTransform,FConstStructView DeltaStruct) const
```

[Разбор связанной реализации](symbols-0584.md#sym-583139)

<a id="sym-583155"></a>

## FPCGPointTransformViewportExtension::ApplyGizmoTransform

Plugins/PCG/Source/PCGEditor/Private/DeltaViewportExtensions/PCGPointTransformViewportExtension.h, строка 17 · prototype

```
bool FPCGPointTransformViewportExtension::ApplyGizmoTransform(const FTransform & NewTransform,TInstancedStruct<FPCGDeltaBase> & DeltaStruct,int32 ElementIndex) const
```

[Разбор связанной реализации](symbols-0584.md#sym-583140)

<a id="sym-583156"></a>

## FPCGPointTransformViewportExtension::CreateNewDelta

Plugins/PCG/Source/PCGEditor/Private/DeltaViewportExtensions/PCGPointTransformViewportExtension.h, строка 18 · prototype

```
void FPCGPointTransformViewportExtension::CreateNewDelta(const FPCGDeltaKey & DeltaKey,FPCGDeltaCollection & Collection,const FTransform & OriginalTransform,const FTransform & NewTransform,const FPCGDeltaCreateContext & Context) const
```

[Разбор связанной реализации](symbols-0584.md#sym-583141)

<a id="sym-583157"></a>

## FPCGPointTransformViewportExtension::GetCheckboxGroupLabel

Plugins/PCG/Source/PCGEditor/Private/DeltaViewportExtensions/PCGPointTransformViewportExtension.h, строка 24 · prototype

```
FText FPCGPointTransformViewportExtension::GetCheckboxGroupLabel() const
```

[Разбор связанной реализации](symbols-0584.md#sym-583142)

Комментарий исходника

```
~Begin FPCGPointTransformViewportExtensionBase interface
```

<a id="sym-583158"></a>

## FPCGPointTransformViewportExtension::GetListHeaderLabel

Plugins/PCG/Source/PCGEditor/Private/DeltaViewportExtensions/PCGPointTransformViewportExtension.h, строка 25 · prototype

```
FText FPCGPointTransformViewportExtension::GetListHeaderLabel() const
```

[Разбор связанной реализации](symbols-0584.md#sym-583143)

<a id="sym-583159"></a>

## FPCGPointTransformViewportExtension::GetDisplayVector

Plugins/PCG/Source/PCGEditor/Private/DeltaViewportExtensions/PCGPointTransformViewportExtension.h, строка 26 · prototype

```
FVector FPCGPointTransformViewportExtension::GetDisplayVector(const TInstancedStruct<FPCGDeltaBase> & Delta) const
```

[Разбор связанной реализации](symbols-0584.md#sym-583144)

<a id="sym-583160"></a>

## FPCGPointTransformViewportExtension::SetDisplayVector

Plugins/PCG/Source/PCGEditor/Private/DeltaViewportExtensions/PCGPointTransformViewportExtension.h, строка 27 · prototype

```
void FPCGPointTransformViewportExtension::SetDisplayVector(TInstancedStruct<FPCGDeltaBase> & Delta,const FVector & NewValue) const
```

[Разбор связанной реализации](symbols-0584.md#sym-583145)

<a id="sym-583161"></a>

## FPCGPointTransformViewportExtension::IsManagedDelta

Plugins/PCG/Source/PCGEditor/Private/DeltaViewportExtensions/PCGPointTransformViewportExtension.h, строка 28 · prototype

```
bool FPCGPointTransformViewportExtension::IsManagedDelta(const TInstancedStruct<FPCGDeltaBase> & Delta) const
```

[Разбор связанной реализации](symbols-0584.md#sym-583146)

<a id="sym-583162"></a>

## FPCGPointTransformViewportExtension::SetDeltaOverrideFlags

Plugins/PCG/Source/PCGEditor/Private/DeltaViewportExtensions/PCGPointTransformViewportExtension.h, строка 29 · prototype

```
void FPCGPointTransformViewportExtension::SetDeltaOverrideFlags(TInstancedStruct<FPCGDeltaBase> & Delta,bool bPosition,bool bRotation,bool bScale) const
```

[Разбор связанной реализации](symbols-0584.md#sym-583147)

<a id="sym-583163"></a>

## FPCGPointTransformViewportExtension::DeltaOverrideFlagsMatch

Plugins/PCG/Source/PCGEditor/Private/DeltaViewportExtensions/PCGPointTransformViewportExtension.h, строка 30 · prototype

```
bool FPCGPointTransformViewportExtension::DeltaOverrideFlagsMatch(const TInstancedStruct<FPCGDeltaBase> & Delta,bool bPosition,bool bRotation,bool bScale) const
```

[Разбор связанной реализации](symbols-0584.md#sym-583148)

<a id="sym-583164"></a>

## FPCGPointTransformViewportExtension::GetElementIndex

Plugins/PCG/Source/PCGEditor/Private/DeltaViewportExtensions/PCGPointTransformViewportExtension.h, строка 31 · prototype

```
int32 FPCGPointTransformViewportExtension::GetElementIndex(const TInstancedStruct<FPCGDeltaBase> & Delta) const
```

[Разбор связанной реализации](symbols-0584.md#sym-583149)

<a id="sym-583165"></a>

## FPCGPointTransformViewportExtensionBase::CreateWidget

Plugins/PCG/Source/PCGEditor/Private/DeltaViewportExtensions/PCGPointTransformViewportExtensionBase.cpp, строка 25 · function

```
TSharedRef<SWidget> FPCGPointTransformViewportExtensionBase::CreateWidget(FPCGDeltaViewportCallbacks Callbacks)
```

AST · строки 25–165

```
27 Записывает в CachedCallbacks значение MoveTemp(Callbacks)
29 Возвращает SNew(SVerticalBox) // Override checkboxes for position, rotation, and scale + SVerticalBox::Slot() .AutoHeight() .Padding(0.0f, 2.0f, 0.0f, 0.0f) [ SNew(SHorizontalBox) + SHorizontalBox::Slot() .AutoWidth() .VAlign(VAlign_Center) [ SNew(SBox) .MinDesiredWidth(60.0f) [ SNew(STextBlock) .Text(GetCheckboxGroupLabel()) .Font(FCoreStyle::GetDefaultFontStyle("Regular", 8)) ] ] + SHorizontalBox::Slot() .AutoWidth() .VAlign(VAlign_Center) .Padding(0.0f, 0.0f, 4.0f, 0.0f) [ SNew(SCheckBox) .IsChecked_Lambda([this]() -> ECheckBoxState { return bOverridePosition ? ECheckBoxState::Checked : ECheckBoxState::Unchecked; }) .OnCheckStateChanged_Lambda([this](const ECheckBoxState NewState) { bOverridePosition = NewState == ECheckBoxState::Checked; UpdateFlags(); }) [ SNew(STextBlock) .Text(LOCTEXT("PositionCheckbox", "Pos")) .Font(FCoreStyle::GetDefaultFontStyle("Regular", 8)) ] ] + SHorizontalBox::Slot() .AutoWidth() .VAlign(VAlign_Center) .Padding(0.0f, 0.0f, 4.0f, 0.0f) [ SNew(SCheckBox) .IsChecked_Lambda([this]() -> ECheckBoxState { return bOverrideRotation ? ECheckBoxState::Checked : ECheckBoxState::Unchecked; }) .OnCheckStateChanged_Lambda([this](const ECheckBoxState NewState) { bOverrideRotation = NewState == ECheckBoxState::Checked; UpdateFlags(); }) [ SNew(STextBlock) .Text(LOCTEXT("RotationCheckbox", "Rot")) .Font(FCoreStyle::GetDefaultFontStyle("Regular", 8)) ] ] + SHorizontalBox::Slot() .AutoWidth() .VAlign(VAlign_Center) .Padding(0.0f, 0.0f, 4.0f, 0.0f) [ SNew(SCheckBox) .IsChecked_Lambda([this]() -> ECheckBoxState { return bOverrideScale ? ECheckBoxState::Checked : ECheckBoxState::Unchecked; }) .OnCheckStateChanged_Lambda([this](const ECheckBoxState NewState) { bOverrideScale = NewState == ECheckBoxState::Checked; UpdateFlags(); }) [ SNew(STextBlock) .Text(LOCTEXT("ScaleCheckbox", "Sca")) .Font(FCoreStyle::GetDefaultFontStyle("Regular", 8)) ] ] ] // List section + SVerticalBox::Slot() .AutoHeight() .Padding(0.0f, 8.0f, 0.0f, 2.0f) [ SAssignNew(ListSection, SVerticalBox) .Visibility(EVisibility::Collapsed) // Header row + SVerticalBox::Slot() .AutoHeight() .Padding(0.0f, 0.0f, 0.0f, 4.0f) [ SNew(SHorizontalBox) + SHorizontalBox::Slot() .FillWidth(1.0f) .VAlign(VAlign_Center) [ SNew(STextBlock) .Text(GetListHeaderLabel()) .Font(FCoreStyle::GetDefaultFontStyle("Bold", 8)) ] + SHorizontalBox::Slot() .AutoWidth() .VAlign(VAlign_Center) [ SNew(SButton) .OnClicked_Lambda([this]() -> FReply { RemoveAllEntries(); RefreshLists(CachedContext); return FReply::Handled(); }) [ SNew(STextBlock) .Text(LOCTEXT("RemoveAllButton", "Remove All")) .Font(FCoreStyle::GetDefaultFontStyle("Regular", 8)) ] ] ] // List view + SVerticalBox::Slot() .AutoHeight() .MaxHeight(150.0f) [ SAssignNew(ListView, SListView<TSharedPtr<FPCGPointTransformDeltaEntry>>) .ListItemsSource(&Entries) .OnGenerateRow_Lambda([this](TSharedPtr<FPCGPointTransformDeltaEntry> Entry, const TSharedRef<STableViewBase>& OwnerTable) -> TSharedRef<ITableRow> { return OnGenerateRow(Entry, OwnerTable); }) .SelectionMode(ESelectionMode::None) ] ]
```

<a id="sym-583166"></a>

## FPCGPointTransformViewportExtensionBase::CreateWidget::__anon1112478b0102

Plugins/PCG/Source/PCGEditor/Private/DeltaViewportExtensions/PCGPointTransformViewportExtensionBase.cpp, строка 55 · function

```
ECheckBoxState FPCGPointTransformViewportExtensionBase::CreateWidget::__anon1112478b0102()
```

Лямбда AST · строки 55–57

```
54 Захват лямбды — [this]
56 Возвращает bOverridePosition ? ECheckBoxState::Checked : ECheckBoxState::Unchecked
```

<a id="sym-583167"></a>

## FPCGPointTransformViewportExtensionBase::CreateWidget::__anon1112478b0202

Plugins/PCG/Source/PCGEditor/Private/DeltaViewportExtensions/PCGPointTransformViewportExtensionBase.cpp, строка 59 · function

```
FPCGPointTransformViewportExtensionBase::CreateWidget::__anon1112478b0202(const ECheckBoxState NewState)
```

Лямбда AST · строки 59–62

```
58 Захват лямбды — [this]
60 Записывает в bOverridePosition значение NewState == ECheckBoxState::Checked
61 Вызывает UpdateFlags()
```

<a id="sym-583168"></a>

## FPCGPointTransformViewportExtensionBase::CreateWidget::__anon1112478b0302

Plugins/PCG/Source/PCGEditor/Private/DeltaViewportExtensions/PCGPointTransformViewportExtensionBase.cpp, строка 76 · function

```
ECheckBoxState FPCGPointTransformViewportExtensionBase::CreateWidget::__anon1112478b0302()
```

Лямбда AST · строки 76–78

```
75 Захват лямбды — [this]
77 Возвращает bOverrideRotation ? ECheckBoxState::Checked : ECheckBoxState::Unchecked
```

<a id="sym-583169"></a>

## FPCGPointTransformViewportExtensionBase::CreateWidget::__anon1112478b0402

Plugins/PCG/Source/PCGEditor/Private/DeltaViewportExtensions/PCGPointTransformViewportExtensionBase.cpp, строка 80 · function

```
FPCGPointTransformViewportExtensionBase::CreateWidget::__anon1112478b0402(const ECheckBoxState NewState)
```

Лямбда AST · строки 80–83

```
79 Захват лямбды — [this]
81 Записывает в bOverrideRotation значение NewState == ECheckBoxState::Checked
82 Вызывает UpdateFlags()
```

<a id="sym-583170"></a>

## FPCGPointTransformViewportExtensionBase::CreateWidget::__anon1112478b0502

Plugins/PCG/Source/PCGEditor/Private/DeltaViewportExtensions/PCGPointTransformViewportExtensionBase.cpp, строка 97 · function

```
ECheckBoxState FPCGPointTransformViewportExtensionBase::CreateWidget::__anon1112478b0502()
```

Лямбда AST · строки 97–99

```
96 Захват лямбды — [this]
98 Возвращает bOverrideScale ? ECheckBoxState::Checked : ECheckBoxState::Unchecked
```

<a id="sym-583171"></a>

## FPCGPointTransformViewportExtensionBase::CreateWidget::__anon1112478b0602

Plugins/PCG/Source/PCGEditor/Private/DeltaViewportExtensions/PCGPointTransformViewportExtensionBase.cpp, строка 101 · function

```
FPCGPointTransformViewportExtensionBase::CreateWidget::__anon1112478b0602(const ECheckBoxState NewState)
```

Лямбда AST · строки 101–104

```
100 Захват лямбды — [this]
102 Записывает в bOverrideScale значение NewState == ECheckBoxState::Checked
103 Вызывает UpdateFlags()
```

<a id="sym-583172"></a>

## FPCGPointTransformViewportExtensionBase::CreateWidget::__anon1112478b0702

Plugins/PCG/Source/PCGEditor/Private/DeltaViewportExtensions/PCGPointTransformViewportExtensionBase.cpp, строка 139 · function

```
FReply FPCGPointTransformViewportExtensionBase::CreateWidget::__anon1112478b0702()
```

Лямбда AST · строки 139–143

```
138 Захват лямбды — [this]
140 Вызывает RemoveAllEntries()
141 Вызывает RefreshLists(CachedContext)
142 Возвращает FReply::Handled()
```

<a id="sym-583173"></a>

## FPCGPointTransformViewportExtensionBase::CreateWidget::__anon1112478b0802

Plugins/PCG/Source/PCGEditor/Private/DeltaViewportExtensions/PCGPointTransformViewportExtensionBase.cpp, строка 159 · function

```
TSharedRef<ITableRow> FPCGPointTransformViewportExtensionBase::CreateWidget::__anon1112478b0802(TSharedPtr<FPCGPointTransformDeltaEntry> Entry, const TSharedRef<STableViewBase>& OwnerTable)
```

Лямбда AST · строки 159–161

```
158 Захват лямбды — [this]
160 Возвращает OnGenerateRow(Entry, OwnerTable)
```

<a id="sym-583174"></a>

## FPCGPointTransformViewportExtensionBase::RefreshLists

Plugins/PCG/Source/PCGEditor/Private/DeltaViewportExtensions/PCGPointTransformViewportExtensionBase.cpp, строка 167 · function

```
void FPCGPointTransformViewportExtensionBase::RefreshLists(const FPCGDeltaViewportContext & Context)
```

AST · строки 167–231

```
169 Записывает в CachedContext значение Context
171 Объявляет — TArray<TSharedPtr<FPCGPointTransformDeltaEntry>> NewEntries;
173 Если (UPCGComponent* PCGComponent = Context.ActivePCGComponent.Get())
175   Если (FPCGSourceDataContainer* DataContainer = PCGComponent->GetExecutionState().GetSourceDataContainer())
177     Объявляет — const FConstSharedStruct SharedStruct = DataContainer->Get<FPCGDeltaCollection>(Context.ActiveStorageKey);
178     Если (const FPCGDeltaCollection* Collection = SharedStruct.IsValid() ? SharedStruct.GetPtr<const FPCGDeltaCollection>() : nullptr)
180       Вызывает Collection->ForEachDelta([this, &NewEntries](const FPCGDeltaKey& DeltaKey, const TInstancedStruct<FPCGDeltaBase>& DeltaValue) -> bool { if (IsManagedDelta(DeltaValue)) { TSharedPtr<FPCGPointTransformDeltaEntry> Entry = MakeShared<FPCGPointTransformDeltaEntry>(); Entry->Key = DeltaKey; Entry->OriginalElementIndex = GetElementIndex(DeltaValue); Entry->DisplayVector = GetDisplayVector(DeltaValue); NewEntries.Add(Entry); } return true; })
199 Объявляет — bool bEntriesMatch = NewEntries.Num() == Entries.Num();
200 Если (bEntriesMatch)
202   Цикл — for (int32 i = 0; i < NewEntries.Num(); ++i)
204     Если (NewEntries[i]->Key != Entries[i]->Key || NewEntries[i]->OriginalElementIndex != Entries[i]->OriginalElementIndex || !NewEntries[i]->DisplayVector.Equals(Entries[i]->DisplayVector))
208       Записывает в bEntriesMatch значение false
209       Выходит из ближайшего цикла или switch — break;
216 Если (!bEntriesMatch)
218   Записывает в Entries значение MoveTemp(NewEntries)
220   Если (ListView.IsValid())
222     Вызывает ListView->RequestListRefresh()
226 Объявляет — const bool bHasEntries = Entries.Num() > 0;
227 Если (ListSection.IsValid())
229   Вызывает ListSection->SetVisibility(bHasEntries ? EVisibility::SelfHitTestInvisible : EVisibility::Collapsed)
```

<a id="sym-583175"></a>

## FPCGPointTransformViewportExtensionBase::RefreshLists::__anon1112478b0902

Plugins/PCG/Source/PCGEditor/Private/DeltaViewportExtensions/PCGPointTransformViewportExtensionBase.cpp, строка 181 · function

```
bool FPCGPointTransformViewportExtensionBase::RefreshLists::__anon1112478b0902(const FPCGDeltaKey& DeltaKey, const TInstancedStruct<FPCGDeltaBase>& DeltaValue)
```

Лямбда AST · строки 181–192

```
180 Захват лямбды — [this, &NewEntries]
182 Если (IsManagedDelta(DeltaValue))
184   Объявляет — TSharedPtr<FPCGPointTransformDeltaEntry> Entry = MakeShared<FPCGPointTransformDeltaEntry>();
185   Записывает в Entry->Key значение DeltaKey
186   Записывает в Entry->OriginalElementIndex значение GetElementIndex(DeltaValue)
187   Записывает в Entry->DisplayVector значение GetDisplayVector(DeltaValue)
188   Вызывает NewEntries.Add(Entry)
191 Возвращает true
```

<a id="sym-583176"></a>

## FPCGPointTransformViewportExtensionBase::MatchesSourceElement

Plugins/PCG/Source/PCGEditor/Private/DeltaViewportExtensions/PCGPointTransformViewportExtensionBase.cpp, строка 233 · function

```
bool FPCGPointTransformViewportExtensionBase::MatchesSourceElement(const FTransform & SourceElementTransform,const FConstStructView DeltaStruct,const double SpatialTolerance) const
```

AST · строки 233–272

```
235 Объявляет — const FPCGPointDeltaBase* PointDelta = DeltaStruct.GetPtr<const FPCGPointDeltaBase>();
236 Если (!PointDelta)
238   Возвращает false
241 Если (!CachedContext.NodeConfiguration)
243   Возвращает false
246 Объявляет — auto BuildKey = [this, SpatialTolerance](const FTransform& Transform) { return PCG::DataOverride::Keys::FPCGCompositeTransformDeltaKey( Transform, SpatialTolerance, CachedContext.NodeConfiguration->bSignaturePosition, CachedContext.NodeConfiguration->bSignatureRotation, CachedContext.NodeConfiguration->bSignatureScale); };
256 Объявляет — const FPCGDeltaKey SourceKey = BuildKey(SourceElementTransform);
259 Если (SourceKey == BuildKey(PointDelta->OriginalTransform))
261   Возвращает true
265 Объявляет — const FTransform DisplayTransform = GetDisplayTransform(SourceElementTransform, DeltaStruct);
266 Если (!DisplayTransform.Equals(PointDelta->OriginalTransform) && SourceKey == BuildKey(DisplayTransform))
268   Возвращает true
271 Возвращает false
```

<a id="sym-583177"></a>

## FPCGPointTransformViewportExtensionBase::MatchesSourceElement::__anon1112478b0a02

Plugins/PCG/Source/PCGEditor/Private/DeltaViewportExtensions/PCGPointTransformViewportExtensionBase.cpp, строка 247 · function

```
FPCGPointTransformViewportExtensionBase::MatchesSourceElement::__anon1112478b0a02(const FTransform& Transform)
```

Лямбда AST · строки 247–254

```
246 Захват лямбды — [this, SpatialTolerance]
248 Возвращает PCG::DataOverride::Keys::FPCGCompositeTransformDeltaKey( Transform, SpatialTolerance, CachedContext.NodeConfiguration->bSignaturePosition, CachedContext.NodeConfiguration->bSignatureRotation, CachedContext.NodeConfiguration->bSignatureScale)
```

<a id="sym-583178"></a>

## FPCGPointTransformViewportExtensionBase::GetOriginalTransform

Plugins/PCG/Source/PCGEditor/Private/DeltaViewportExtensions/PCGPointTransformViewportExtensionBase.cpp, строка 274 · function

```
FTransform FPCGPointTransformViewportExtensionBase::GetOriginalTransform(const FConstStructView DeltaStruct) const
```

AST · строки 274–282

```
276 Если (const FPCGPointDeltaBase* PointDelta = DeltaStruct.GetPtr<const FPCGPointDeltaBase>())
278   Возвращает PointDelta->OriginalTransform
281 Возвращает FTransform::Identity
```

<a id="sym-583179"></a>

## FPCGPointTransformViewportExtensionBase::HandleDeletePressed

Plugins/PCG/Source/PCGEditor/Private/DeltaViewportExtensions/PCGPointTransformViewportExtensionBase.cpp, строка 284 · function

```
void FPCGPointTransformViewportExtensionBase::HandleDeletePressed()
```

AST · строки 284–343

```
286 Объявляет — FPCGDeltaCollection* Collection = PCG::DeltaViewportExtension::Helpers::GetMutableCollection(CachedContext);
287 Если (!Collection)
289   Завершает вызов без значения
292 Если (CachedContext.bSelectionActive && CachedContext.SelectionDeltaKey.Hash != 0)
294   Если (!CachedContext.NodeConfiguration)
296     Завершает вызов без значения
299   Объявляет — UPCGComponent* PCGComponent = CachedContext.ActivePCGComponent.Get();
300   Объявляет — FPCGSourceDataContainer* DataContainer = PCGComponent ? PCGComponent->GetExecutionState().GetSourceDataContainer() : nullptr;
301   Если (!DataContainer)
303     Завершает вызов без значения
306   Объявляет — FScopedTransaction Transaction(FText::Format(LOCTEXT("ConvertToDeletion", "PCG Manual Edit: Convert {0} to Deletion"), GetDisplayName()));
307   Вызывает PCGComponent->Modify()
309   Объявляет — TInstancedStruct<FPCGDeltaBase>* ExistingDelta = Collection->Find(CachedContext.SelectionDeltaKey);
311   Объявляет — FTransform OriginalTransform = CachedContext.SelectionTransform;
312   Если (ExistingDelta)
314     Объявляет — const FConstStructView DeltaView(ExistingDelta->GetScriptStruct(), ExistingDelta->GetMemory());
315     Записывает в OriginalTransform значение GetOriginalTransform(DeltaView)
316     Вызывает Collection->Remove(CachedContext.SelectionDeltaKey)
319   Объявляет — FPCGPointDeletionDelta DeletionDelta;
320   Записывает в DeletionDelta.OriginalTransform значение OriginalTransform
321   Записывает в DeletionDelta.Bounds значение PCGComponent->GetTotalBounds()
322   Записывает в DeletionDelta.ElementIndex значение CachedContext.OriginalElementIndex
324   Объявляет — const FPCGDeltaKey DeletionKey = PCG::DataOverride::Keys::FPCGCompositeTransformDeltaKey( OriginalTransform, CachedContext.NodeConfiguration->SignatureTolerance, CachedContext.NodeConfiguration->bSignaturePosition, CachedContext.NodeConfiguration->bSignatureRotation, CachedContext.NodeConfiguration->bSignatureScale, FPCGPointDeletionDelta::GetDeltaNameStatic());
332   Вызывает Collection->Add(DeletionKey, TInstancedStruct<FPCGPointDeletionDelta>::Make(MoveTemp(DeletionDelta)))
334   Вызывает PCG::DeltaViewportExtension::Helpers::MarkComponentDirty(PCGComponent, DataContainer)
336   Если (CachedCallbacks.ClearSelection)
338     Вызывает CachedCallbacks.ClearSelection()
342 Вызывает RefreshLists(CachedContext)
```

<a id="sym-583180"></a>

## FPCGPointTransformViewportExtensionBase::OnGenerateRow

Plugins/PCG/Source/PCGEditor/Private/DeltaViewportExtensions/PCGPointTransformViewportExtensionBase.cpp, строка 345 · function

```
TSharedRef<ITableRow> FPCGPointTransformViewportExtensionBase::OnGenerateRow(TSharedPtr<FPCGPointTransformDeltaEntry> Entry,const TSharedRef<STableViewBase> & OwnerTable)
```

AST · строки 345–435

```
347 Объявляет — TWeakPtr<FPCGPointTransformDeltaEntry> WeakEntry = Entry;
348 Объявляет — FPCGDeltaKey EntryKey = Entry->Key;
350 Возвращает SNew(STableRow<TSharedPtr<FPCGPointTransformDeltaEntry>>, OwnerTable) [ SNew(SHorizontalBox) + SHorizontalBox::Slot() .AutoWidth() .VAlign(VAlign_Center) .Padding(4.0f, 1.0f, 2.0f, 1.0f) [ SNew(STextBlock) .Text(FText::AsNumber(Entry->OriginalElementIndex)) .Font(FCoreStyle::GetDefaultFontStyle("Regular", 8)) ] + SHorizontalBox::Slot() .FillWidth(1.0f) .VAlign(VAlign_Center) .Padding(2.0f, 1.0f) [ SNew(SVectorSlider<double>, /*bIsRotator=*/false, /*InProperty=*/nullptr) .VisibleText_0_Lambda([WeakEntry]() -> FString { TSharedPtr<FPCGPointTransformDeltaEntry> Pinned = WeakEntry.Pin(); return Pinned ? FString::SanitizeFloat(Pinned->DisplayVector.X) : FString(); }) .VisibleText_1_Lambda([WeakEntry]() -> FString { TSharedPtr<FPCGPointTransformDeltaEntry> Pinned = WeakEntry.Pin(); return Pinned ? FString::SanitizeFloat(Pinned->DisplayVector.Y) : FString(); }) .VisibleText_2_Lambda([WeakEntry]() -> FString { TSharedPtr<FPCGPointTransformDeltaEntry> Pinned = WeakEntry.Pin(); return Pinned ? FString::SanitizeFloat(Pinned->DisplayVector.Z) : FString(); }) .OnNumericCommitted_Box_0(SVectorSlider<double>::FOnNumericValueCommitted::CreateLambda( [this, EntryKey](const double V, ETextCommit::Type) { OnComponentCommitted(EntryKey, 0, V); })) .OnNumericCommitted_Box_1(SVectorSlider<double>::FOnNumericValueCommitted::CreateLambda( [this, EntryKey](const double V, ETextCommit::Type) { OnComponentCommitted(EntryKey, 1, V); })) .OnNumericCommitted_Box_2(SVectorSlider<double>::FOnNumericValueCommitted::CreateLambda( [this, EntryKey](const double V, ETextCommit::Type) { OnComponentCommitted(EntryKey, 2, V); })) ] + SHorizontalBox::Slot() .AutoWidth() .VAlign(VAlign_Center) .Padding(2.0f, 0.0f) [ SNew(SButton) .ButtonStyle(FAppStyle::Get(), "SimpleButton") .ContentPadding(FMargin(1, 0)) .ToolTipText(LOCTEXT("SelectTooltip", "Select this point")) .OnClicked_Lambda([this, EntryKey]() -> FReply { if (CachedCallbacks.SelectElement) { CachedCallbacks.SelectElement(EntryKey, INDEX_NONE); } return FReply::Handled(); }) [ SNew(SImage) .Image(FAppStyle::Get().GetBrush("Icons.Search")) .ColorAndOpacity(FSlateColor::UseForeground()) ] ] + SHorizontalBox::Slot() .AutoWidth() .VAlign(VAlign_Center) .Padding(2.0f, 0.0f) [ SNew(SButton) .ButtonStyle(FAppStyle::Get(), "SimpleButton") .ContentPadding(FMargin(1, 0)) .ToolTipText(LOCTEXT("RemoveTooltip", "Remove this override")) .OnClicked_Lambda([this, EntryKey]() -> FReply { RemoveEntry(EntryKey); RefreshLists(CachedContext); return FReply::Handled(); }) [ SNew(SImage) .Image(FAppStyle::Get().GetBrush("Icons.Delete")) .ColorAndOpacity(FSlateColor::UseForeground()) ] ] ]
```

<a id="sym-583181"></a>

## FPCGPointTransformViewportExtensionBase::OnGenerateRow::__anon1112478b0b02

Plugins/PCG/Source/PCGEditor/Private/DeltaViewportExtensions/PCGPointTransformViewportExtensionBase.cpp, строка 369 · function

```
FString FPCGPointTransformViewportExtensionBase::OnGenerateRow::__anon1112478b0b02()
```

Лямбда AST · строки 369–372

```
368 Захват лямбды — [WeakEntry]
370 Объявляет — TSharedPtr<FPCGPointTransformDeltaEntry> Pinned = WeakEntry.Pin();
371 Возвращает Pinned ? FString::SanitizeFloat(Pinned->DisplayVector.X) : FString()
```

<a id="sym-583182"></a>

## FPCGPointTransformViewportExtensionBase::OnGenerateRow::__anon1112478b0c02

Plugins/PCG/Source/PCGEditor/Private/DeltaViewportExtensions/PCGPointTransformViewportExtensionBase.cpp, строка 374 · function

```
FString FPCGPointTransformViewportExtensionBase::OnGenerateRow::__anon1112478b0c02()
```

Лямбда AST · строки 374–377

```
373 Захват лямбды — [WeakEntry]
375 Объявляет — TSharedPtr<FPCGPointTransformDeltaEntry> Pinned = WeakEntry.Pin();
376 Возвращает Pinned ? FString::SanitizeFloat(Pinned->DisplayVector.Y) : FString()
```

<a id="sym-583183"></a>

## FPCGPointTransformViewportExtensionBase::OnGenerateRow::__anon1112478b0d02

Plugins/PCG/Source/PCGEditor/Private/DeltaViewportExtensions/PCGPointTransformViewportExtensionBase.cpp, строка 379 · function

```
FString FPCGPointTransformViewportExtensionBase::OnGenerateRow::__anon1112478b0d02()
```

Лямбда AST · строки 379–382

```
378 Захват лямбды — [WeakEntry]
380 Объявляет — TSharedPtr<FPCGPointTransformDeltaEntry> Pinned = WeakEntry.Pin();
381 Возвращает Pinned ? FString::SanitizeFloat(Pinned->DisplayVector.Z) : FString()
```

<a id="sym-583184"></a>

## FPCGPointTransformViewportExtensionBase::OnGenerateRow::__anon1112478b0e02

Plugins/PCG/Source/PCGEditor/Private/DeltaViewportExtensions/PCGPointTransformViewportExtensionBase.cpp, строка 384 · function

```
FPCGPointTransformViewportExtensionBase::OnGenerateRow::__anon1112478b0e02(const double V, ETextCommit::Type)
```

Лямбда AST · строки 384–384

```
384 Захват лямбды — [this, EntryKey]
384 Вызывает OnComponentCommitted(EntryKey, 0, V)
```

<a id="sym-583185"></a>

## FPCGPointTransformViewportExtensionBase::OnGenerateRow::__anon1112478b0f02

Plugins/PCG/Source/PCGEditor/Private/DeltaViewportExtensions/PCGPointTransformViewportExtensionBase.cpp, строка 386 · function

```
FPCGPointTransformViewportExtensionBase::OnGenerateRow::__anon1112478b0f02(const double V, ETextCommit::Type)
```

Лямбда AST · строки 386–386

```
386 Захват лямбды — [this, EntryKey]
386 Вызывает OnComponentCommitted(EntryKey, 1, V)
```

<a id="sym-583186"></a>

## FPCGPointTransformViewportExtensionBase::OnGenerateRow::__anon1112478b1002

Plugins/PCG/Source/PCGEditor/Private/DeltaViewportExtensions/PCGPointTransformViewportExtensionBase.cpp, строка 388 · function

```
FPCGPointTransformViewportExtensionBase::OnGenerateRow::__anon1112478b1002(const double V, ETextCommit::Type)
```

Лямбда AST · строки 388–388

```
388 Захват лямбды — [this, EntryKey]
388 Вызывает OnComponentCommitted(EntryKey, 2, V)
```

<a id="sym-583187"></a>

## FPCGPointTransformViewportExtensionBase::OnGenerateRow::__anon1112478b1102

Plugins/PCG/Source/PCGEditor/Private/DeltaViewportExtensions/PCGPointTransformViewportExtensionBase.cpp, строка 400 · function

```
FReply FPCGPointTransformViewportExtensionBase::OnGenerateRow::__anon1112478b1102()
```

Лямбда AST · строки 400–406

```
399 Захват лямбды — [this, EntryKey]
401 Если (CachedCallbacks.SelectElement)
403   Вызывает CachedCallbacks.SelectElement(EntryKey, INDEX_NONE)
405 Возвращает FReply::Handled()
```

<a id="sym-583188"></a>

## FPCGPointTransformViewportExtensionBase::OnGenerateRow::__anon1112478b1202

Plugins/PCG/Source/PCGEditor/Private/DeltaViewportExtensions/PCGPointTransformViewportExtensionBase.cpp, строка 423 · function

```
FReply FPCGPointTransformViewportExtensionBase::OnGenerateRow::__anon1112478b1202()
```

Лямбда AST · строки 423–427

```
422 Захват лямбды — [this, EntryKey]
424 Вызывает RemoveEntry(EntryKey)
425 Вызывает RefreshLists(CachedContext)
426 Возвращает FReply::Handled()
```

<a id="sym-583189"></a>

## FPCGPointTransformViewportExtensionBase::OnComponentCommitted

Plugins/PCG/Source/PCGEditor/Private/DeltaViewportExtensions/PCGPointTransformViewportExtensionBase.cpp, строка 437 · function

```
void FPCGPointTransformViewportExtensionBase::OnComponentCommitted(const FPCGDeltaKey & EntryKey,const int32 AxisIndex,const double NewValue)
```

AST · строки 437–448

```
439 Перебор — for (const TSharedPtr<FPCGPointTransformDeltaEntry>& Entry : Entries)
441   Если (Entry && Entry->Key == EntryKey)
443     Записывает в Entry->DisplayVector[AxisIndex] значение NewValue
444     Вызывает UpdateDisplayVector(EntryKey, Entry->DisplayVector)
445     Завершает вызов без значения
```

<a id="sym-583190"></a>

## FPCGPointTransformViewportExtensionBase::UpdateDisplayVector

Plugins/PCG/Source/PCGEditor/Private/DeltaViewportExtensions/PCGPointTransformViewportExtensionBase.cpp, строка 450 · function

```
void FPCGPointTransformViewportExtensionBase::UpdateDisplayVector(const FPCGDeltaKey & DeltaKey,const FVector & NewValue)
```

AST · строки 450–482

```
452 Объявляет — FPCGDeltaCollection* Collection = PCG::DeltaViewportExtension::Helpers::GetMutableCollection(CachedContext);
453 Если (!Collection)
455   Завершает вызов без значения
458 Объявляет — TInstancedStruct<FPCGDeltaBase>* DeltaStruct = Collection->Find(DeltaKey);
459 Если (!DeltaStruct)
461   Завершает вызов без значения
464 Объявляет — UPCGComponent* PCGComponent = CachedContext.ActivePCGComponent.Get();
465 Объявляет — FPCGSourceDataContainer* DataContainer = PCGComponent ? PCGComponent->GetExecutionState().GetSourceDataContainer() : nullptr;
466 Если (!DataContainer)
468   Завершает вызов без значения
471 Объявляет — FScopedTransaction Transaction(FText::Format(LOCTEXT("UpdateDisplayVector", "PCG Manual Edit: Update {0} Value"), GetDisplayName()));
472 Вызывает PCGComponent->Modify()
474 Вызывает SetDisplayVector(*DeltaStruct, NewValue)
476 Вызывает PCG::DeltaViewportExtension::Helpers::MarkComponentDirty(PCGComponent, DataContainer)
478 Если (CachedCallbacks.SelectElement)
480   Вызывает CachedCallbacks.SelectElement(DeltaKey, INDEX_NONE)
```

<a id="sym-583191"></a>

## FPCGPointTransformViewportExtensionBase::RemoveEntry

Plugins/PCG/Source/PCGEditor/Private/DeltaViewportExtensions/PCGPointTransformViewportExtensionBase.cpp, строка 484 · function

```
void FPCGPointTransformViewportExtensionBase::RemoveEntry(const FPCGDeltaKey & EntryKey)
```

AST · строки 484–504

```
486 Объявляет — FPCGDeltaCollection* Collection = PCG::DeltaViewportExtension::Helpers::GetMutableCollection(CachedContext);
487 Если (!Collection)
489   Завершает вызов без значения
492 Объявляет — UPCGComponent* PCGComponent = CachedContext.ActivePCGComponent.Get();
493 Объявляет — FPCGSourceDataContainer* DataContainer = PCGComponent ? PCGComponent->GetExecutionState().GetSourceDataContainer() : nullptr;
494 Если (!DataContainer)
496   Завершает вызов без значения
499 Объявляет — FScopedTransaction Transaction(FText::Format(LOCTEXT("RemoveEntry", "PCG Manual Edit: Remove {0}"), GetDisplayName()));
500 Вызывает PCGComponent->Modify()
502 Вызывает Collection->Remove(EntryKey)
503 Вызывает PCG::DeltaViewportExtension::Helpers::MarkComponentDirty(PCGComponent, DataContainer)
```

<a id="sym-583192"></a>

## FPCGPointTransformViewportExtensionBase::RemoveAllEntries

Plugins/PCG/Source/PCGEditor/Private/DeltaViewportExtensions/PCGPointTransformViewportExtensionBase.cpp, строка 506 · function

```
void FPCGPointTransformViewportExtensionBase::RemoveAllEntries()
```

AST · строки 506–540

```
508 Объявляет — FPCGDeltaCollection* Collection = PCG::DeltaViewportExtension::Helpers::GetMutableCollection(CachedContext);
509 Если (!Collection)
511   Завершает вызов без значения
514 Объявляет — UPCGComponent* PCGComponent = CachedContext.ActivePCGComponent.Get();
515 Объявляет — FPCGSourceDataContainer* DataContainer = PCGComponent ? PCGComponent->GetExecutionState().GetSourceDataContainer() : nullptr;
516 Если (!DataContainer)
518   Завершает вызов без значения
521 Объявляет — FScopedTransaction Transaction(FText::Format(LOCTEXT("RemoveAllEntries", "PCG Manual Edit: Remove All {0}"), GetListHeaderLabel()));
522 Вызывает PCGComponent->Modify()
524 Объявляет — TArray<FPCGDeltaKey> Keys;
525 Вызывает Collection->ForEachDelta([this, &Keys](const FPCGDeltaKey& DeltaKey, const TInstancedStruct<FPCGDeltaBase>& DeltaValue) -> bool { if (IsManagedDelta(DeltaValue)) { Keys.Add(DeltaKey); } return true; })
534 Перебор — for (const FPCGDeltaKey& Key : Keys)
536   Вызывает Collection->Remove(Key)
539 Вызывает PCG::DeltaViewportExtension::Helpers::MarkComponentDirty(PCGComponent, DataContainer)
```

<a id="sym-583193"></a>

## FPCGPointTransformViewportExtensionBase::RemoveAllEntries::__anon1112478b1302

Plugins/PCG/Source/PCGEditor/Private/DeltaViewportExtensions/PCGPointTransformViewportExtensionBase.cpp, строка 526 · function

```
bool FPCGPointTransformViewportExtensionBase::RemoveAllEntries::__anon1112478b1302(const FPCGDeltaKey& DeltaKey, const TInstancedStruct<FPCGDeltaBase>& DeltaValue)
```

Лямбда AST · строки 526–532

```
525 Захват лямбды — [this, &Keys]
527 Если (IsManagedDelta(DeltaValue))
529   Вызывает Keys.Add(DeltaKey)
531 Возвращает true
```

<a id="sym-583194"></a>

## FPCGPointTransformViewportExtensionBase::UpdateFlags

Plugins/PCG/Source/PCGEditor/Private/DeltaViewportExtensions/PCGPointTransformViewportExtensionBase.cpp, строка 542 · function

```
void FPCGPointTransformViewportExtensionBase::UpdateFlags()
```

AST · строки 542–576

```
544 Объявляет — FPCGDeltaCollection* Collection = PCG::DeltaViewportExtension::Helpers::GetMutableCollection(CachedContext);
545 Если (!Collection)
547   Завершает вызов без значения
550 Объявляет — const bool bPosition = bOverridePosition;
551 Объявляет — const bool bRotation = bOverrideRotation;
552 Объявляет — const bool bScale = bOverrideScale;
554 Объявляет — bool bModified = false;
555 Вызывает Collection->ForEachDelta([this, &bModified, bPosition, bRotation, bScale](const FPCGDeltaKey& DeltaKey, TInstancedStruct<FPCGDeltaBase>& DeltaValue) -> bool { if (IsManagedDelta(DeltaValue) && !DeltaOverrideFlagsMatch(DeltaValue, bPosition, bRotation, bScale)) { SetDeltaOverrideFlags(DeltaValue, bPosition, bRotation, bScale); bModified = true; } return true; })
565 Если (bModified)
567   Объявляет — UPCGComponent* PCGComponent = CachedContext.ActivePCGComponent.Get();
568   Объявляет — FPCGSourceDataContainer* DataContainer = PCGComponent ? PCGComponent->GetExecutionState().GetSourceDataContainer() : nullptr;
569   Если (DataContainer)
571     Объявляет — FScopedTransaction Transaction(FText::Format(LOCTEXT("UpdateFlags", "PCG Manual Edit: Update {0} Overrides"), GetDisplayName()));
572     Вызывает PCGComponent->Modify()
573     Вызывает PCG::DeltaViewportExtension::Helpers::MarkComponentDirty(PCGComponent, DataContainer)
```

<a id="sym-583195"></a>

## FPCGPointTransformViewportExtensionBase::UpdateFlags::__anon1112478b1402

Plugins/PCG/Source/PCGEditor/Private/DeltaViewportExtensions/PCGPointTransformViewportExtensionBase.cpp, строка 556 · function

```
bool FPCGPointTransformViewportExtensionBase::UpdateFlags::__anon1112478b1402(const FPCGDeltaKey& DeltaKey, TInstancedStruct<FPCGDeltaBase>& DeltaValue)
```

Лямбда AST · строки 556–563

```
555 Захват лямбды — [this, &bModified, bPosition, bRotation, bScale]
557 Если (IsManagedDelta(DeltaValue) && !DeltaOverrideFlagsMatch(DeltaValue, bPosition, bRotation, bScale))
559   Вызывает SetDeltaOverrideFlags(DeltaValue, bPosition, bRotation, bScale)
560   Записывает в bModified значение true
562 Возвращает true
```

<a id="sym-583196"></a>

## FPCGPointTransformViewportExtensionBase::CreateWidget

Plugins/PCG/Source/PCGEditor/Private/DeltaViewportExtensions/PCGPointTransformViewportExtensionBase.h, строка 29 · prototype

```
TSharedRef<SWidget> FPCGPointTransformViewportExtensionBase::CreateWidget(FPCGDeltaViewportCallbacks Callbacks)
```

[Разбор связанной реализации](symbols-0584.md#sym-583165)

Комментарий исходника

```
~Begin IPCGDeltaViewportExtension interface
```

<a id="sym-583197"></a>

## FPCGPointTransformViewportExtensionBase::UpdateContext

Plugins/PCG/Source/PCGEditor/Private/DeltaViewportExtensions/PCGPointTransformViewportExtensionBase.h, строка 30 · function

```
void FPCGPointTransformViewportExtensionBase::UpdateContext(const FPCGDeltaViewportContext & Context)
```

Выполняет присваивание CachedContext из Context. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 30–30

```
30 Записывает в CachedContext значение Context
```

<a id="sym-583198"></a>

## FPCGPointTransformViewportExtensionBase::RefreshLists

Plugins/PCG/Source/PCGEditor/Private/DeltaViewportExtensions/PCGPointTransformViewportExtensionBase.h, строка 31 · prototype

```
void FPCGPointTransformViewportExtensionBase::RefreshLists(const FPCGDeltaViewportContext & Context)
```

[Разбор связанной реализации](symbols-0584.md#sym-583174)

<a id="sym-583199"></a>

## FPCGPointTransformViewportExtensionBase::GetKeyBindings

Plugins/PCG/Source/PCGEditor/Private/DeltaViewportExtensions/PCGPointTransformViewportExtensionBase.h, строка 32 · function

```
TArray<FPCGDeltaKeyBinding> FPCGPointTransformViewportExtensionBase::GetKeyBindings()
```

AST · строки 32–32

```
32 Возвращает {{EKeys::Delete, [this]() { HandleDeletePressed(); }}}
```

<a id="sym-583200"></a>

## FPCGPointTransformViewportExtensionBase::GetKeyBindings::__anon274611f00102

Plugins/PCG/Source/PCGEditor/Private/DeltaViewportExtensions/PCGPointTransformViewportExtensionBase.h, строка 32 · function

```
FPCGPointTransformViewportExtensionBase::GetKeyBindings::__anon274611f00102()
```

Лямбда AST · строки 32–32

```
32 Захват лямбды — [this]
32 Вызывает HandleDeletePressed()
```

<a id="sym-583201"></a>

## FPCGPointTransformViewportExtensionBase::MatchesSourceElement

Plugins/PCG/Source/PCGEditor/Private/DeltaViewportExtensions/PCGPointTransformViewportExtensionBase.h, строка 33 · prototype

```
bool FPCGPointTransformViewportExtensionBase::MatchesSourceElement(const FTransform & SourceElementTransform,const FConstStructView DeltaStruct,const double SpatialTolerance) const
```

[Разбор связанной реализации](symbols-0584.md#sym-583176)

<a id="sym-583202"></a>

## FPCGPointTransformViewportExtensionBase::GetOriginalTransform

Plugins/PCG/Source/PCGEditor/Private/DeltaViewportExtensions/PCGPointTransformViewportExtensionBase.h, строка 34 · prototype

```
FTransform FPCGPointTransformViewportExtensionBase::GetOriginalTransform(const FConstStructView DeltaStruct) const
```

[Разбор связанной реализации](symbols-0584.md#sym-583178)

<a id="sym-583203"></a>

## FPCGPointTransformViewportExtensionBase::GetCheckboxGroupLabel

Plugins/PCG/Source/PCGEditor/Private/DeltaViewportExtensions/PCGPointTransformViewportExtensionBase.h, строка 39 · prototype

```
FText FPCGPointTransformViewportExtensionBase::GetCheckboxGroupLabel() const
```

Явное объявление · строки 39–39

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-583204"></a>

## FPCGPointTransformViewportExtensionBase::GetListHeaderLabel

Plugins/PCG/Source/PCGEditor/Private/DeltaViewportExtensions/PCGPointTransformViewportExtensionBase.h, строка 42 · prototype

```
FText FPCGPointTransformViewportExtensionBase::GetListHeaderLabel() const
```

Явное объявление · строки 42–42

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-583205"></a>

## FPCGPointTransformViewportExtensionBase::GetDisplayVector

Plugins/PCG/Source/PCGEditor/Private/DeltaViewportExtensions/PCGPointTransformViewportExtensionBase.h, строка 45 · prototype

```
FVector FPCGPointTransformViewportExtensionBase::GetDisplayVector(const TInstancedStruct<FPCGDeltaBase> & Delta) const
```

Явное объявление · строки 45–45

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-583206"></a>

## FPCGPointTransformViewportExtensionBase::SetDisplayVector

Plugins/PCG/Source/PCGEditor/Private/DeltaViewportExtensions/PCGPointTransformViewportExtensionBase.h, строка 48 · prototype

```
void FPCGPointTransformViewportExtensionBase::SetDisplayVector(TInstancedStruct<FPCGDeltaBase> & Delta,const FVector & NewValue) const
```

Явное объявление · строки 48–48

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-583207"></a>

## FPCGPointTransformViewportExtensionBase::IsManagedDelta

Plugins/PCG/Source/PCGEditor/Private/DeltaViewportExtensions/PCGPointTransformViewportExtensionBase.h, строка 51 · prototype

```
bool FPCGPointTransformViewportExtensionBase::IsManagedDelta(const TInstancedStruct<FPCGDeltaBase> & Delta) const
```

Явное объявление · строки 51–51

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-583208"></a>

## FPCGPointTransformViewportExtensionBase::SetDeltaOverrideFlags

Plugins/PCG/Source/PCGEditor/Private/DeltaViewportExtensions/PCGPointTransformViewportExtensionBase.h, строка 54 · prototype

```
void FPCGPointTransformViewportExtensionBase::SetDeltaOverrideFlags(TInstancedStruct<FPCGDeltaBase> & Delta,bool bPosition,bool bRotation,bool bScale) const
```

Явное объявление · строки 54–54

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-583209"></a>

## FPCGPointTransformViewportExtensionBase::DeltaOverrideFlagsMatch

Plugins/PCG/Source/PCGEditor/Private/DeltaViewportExtensions/PCGPointTransformViewportExtensionBase.h, строка 57 · prototype

```
bool FPCGPointTransformViewportExtensionBase::DeltaOverrideFlagsMatch(const TInstancedStruct<FPCGDeltaBase> & Delta,bool bPosition,bool bRotation,bool bScale) const
```

Явное объявление · строки 57–57

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-583210"></a>

## FPCGPointTransformViewportExtensionBase::GetElementIndex

Plugins/PCG/Source/PCGEditor/Private/DeltaViewportExtensions/PCGPointTransformViewportExtensionBase.h, строка 60 · prototype

```
int32 FPCGPointTransformViewportExtensionBase::GetElementIndex(const TInstancedStruct<FPCGDeltaBase> & Delta) const
```

Явное объявление · строки 60–60

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-583211"></a>

## FPCGPointTransformViewportExtensionBase::HandleDeletePressed

Plugins/PCG/Source/PCGEditor/Private/DeltaViewportExtensions/PCGPointTransformViewportExtensionBase.h, строка 74 · prototype

```
void FPCGPointTransformViewportExtensionBase::HandleDeletePressed()
```

[Разбор связанной реализации](symbols-0584.md#sym-583179)

<a id="sym-583212"></a>

## FPCGPointTransformViewportExtensionBase::OnGenerateRow

Plugins/PCG/Source/PCGEditor/Private/DeltaViewportExtensions/PCGPointTransformViewportExtensionBase.h, строка 75 · prototype

```
TSharedRef<ITableRow> FPCGPointTransformViewportExtensionBase::OnGenerateRow(TSharedPtr<FPCGPointTransformDeltaEntry> Entry,const TSharedRef<STableViewBase> & OwnerTable)
```

[Разбор связанной реализации](symbols-0584.md#sym-583180)

<a id="sym-583213"></a>

## FPCGPointTransformViewportExtensionBase::OnComponentCommitted

Plugins/PCG/Source/PCGEditor/Private/DeltaViewportExtensions/PCGPointTransformViewportExtensionBase.h, строка 76 · prototype

```
void FPCGPointTransformViewportExtensionBase::OnComponentCommitted(const FPCGDeltaKey & EntryKey,int32 AxisIndex,double NewValue)
```

[Разбор связанной реализации](symbols-0584.md#sym-583189)

<a id="sym-583214"></a>

## FPCGPointTransformViewportExtensionBase::UpdateDisplayVector

Plugins/PCG/Source/PCGEditor/Private/DeltaViewportExtensions/PCGPointTransformViewportExtensionBase.h, строка 77 · prototype

```
void FPCGPointTransformViewportExtensionBase::UpdateDisplayVector(const FPCGDeltaKey & DeltaKey,const FVector & NewValue)
```

[Разбор связанной реализации](symbols-0584.md#sym-583190)

<a id="sym-583215"></a>

## FPCGPointTransformViewportExtensionBase::RemoveEntry

Plugins/PCG/Source/PCGEditor/Private/DeltaViewportExtensions/PCGPointTransformViewportExtensionBase.h, строка 78 · prototype

```
void FPCGPointTransformViewportExtensionBase::RemoveEntry(const FPCGDeltaKey & EntryKey)
```

[Разбор связанной реализации](symbols-0584.md#sym-583191)

<a id="sym-583216"></a>

## FPCGPointTransformViewportExtensionBase::RemoveAllEntries

Plugins/PCG/Source/PCGEditor/Private/DeltaViewportExtensions/PCGPointTransformViewportExtensionBase.h, строка 79 · prototype

```
void FPCGPointTransformViewportExtensionBase::RemoveAllEntries()
```

[Разбор связанной реализации](symbols-0584.md#sym-583192)

<a id="sym-583217"></a>

## FPCGPointTransformViewportExtensionBase::UpdateFlags

Plugins/PCG/Source/PCGEditor/Private/DeltaViewportExtensions/PCGPointTransformViewportExtensionBase.h, строка 80 · prototype

```
void FPCGPointTransformViewportExtensionBase::UpdateFlags()
```

[Разбор связанной реализации](symbols-0584.md#sym-583194)

<a id="sym-583218"></a>

## FPCGDeltaBaseVisualization::GetColumnInfos

Plugins/PCG/Source/PCGEditor/Private/DeltaVisualizations/PCGDeltaBaseVisualization.cpp, строка 7 · function

```
TArray<FPCGDeltaVisualizerColumnInfo> FPCGDeltaBaseVisualization::GetColumnInfos() const
```

AST · строки 7–12

```
9 Объявляет — TArray<FPCGDeltaVisualizerColumnInfo> Columns;
10 Вызывает PCGDeltaVisualization::Helpers::AppendBaseDeltaColumns(Columns)
11 Возвращает Columns
```

<a id="sym-583219"></a>

## FPCGDeltaBaseVisualization::GetCellText

Plugins/PCG/Source/PCGEditor/Private/DeltaVisualizations/PCGDeltaBaseVisualization.cpp, строка 14 · function

```
FText FPCGDeltaBaseVisualization::GetCellText(const FName ColumnId,const FPCGDeltaKey & DeltaKey,const FConstStructView Delta) const
```

Возвращает результат PCGDeltaVisualization::Helpers::GetBaseDeltaCellText с аргументами ColumnId, DeltaKey, Delta. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 14–17

```
16 Возвращает PCGDeltaVisualization::Helpers::GetBaseDeltaCellText(ColumnId, DeltaKey, Delta)
```

<a id="sym-583220"></a>

## FPCGDeltaBaseVisualization::GetColumnInfos

Plugins/PCG/Source/PCGEditor/Private/DeltaVisualizations/PCGDeltaBaseVisualization.h, строка 11 · prototype

```
TArray<FPCGDeltaVisualizerColumnInfo> FPCGDeltaBaseVisualization::GetColumnInfos() const
```

[Разбор связанной реализации](symbols-0584.md#sym-583218)

<a id="sym-583221"></a>

## FPCGDeltaBaseVisualization::GetCellText

Plugins/PCG/Source/PCGEditor/Private/DeltaVisualizations/PCGDeltaBaseVisualization.h, строка 12 · prototype

```
FText FPCGDeltaBaseVisualization::GetCellText(FName ColumnId,const FPCGDeltaKey & DeltaKey,FConstStructView Delta) const
```

[Разбор связанной реализации](symbols-0584.md#sym-583219)

<a id="sym-583222"></a>

## PCG::DeltaPointVisualization::Helpers::AppendTransformColumns

Plugins/PCG/Source/PCGEditor/Private/DeltaVisualizations/PCGDeltaPointVisualization.cpp, строка 94 · function

```
void PCG::DeltaPointVisualization::Helpers::AppendTransformColumns(TArray<FPCGDeltaVisualizerColumnInfo> & OutColumns,const FText & GroupLabel,const FText & TooltipBase,const FTransformColumnIds & Ids)
```

AST · строки 94–120

```
96 Объявляет — using namespace PCG::DeltaPoints::Constants;
98 Объявляет — auto CreateLabel = [&GroupLabel](const FText& Component) { return FText::Format(INVTEXT("{0}.{1}"), GroupLabel, Component); };
99 Объявляет — auto CreateToolTip = [&TooltipBase](const FText& Component) { return FText::Format(INVTEXT("{0} - {1}"), TooltipBase, Component); };
101 Объявляет — const FText PosX = INVTEXT("$Position.X");
102 Объявляет — const FText PosY = INVTEXT("$Position.Y");
103 Объявляет — const FText PosZ = INVTEXT("$Position.Z");
104 Объявляет — const FText RotRoll = INVTEXT("$Rotation.Roll");
105 Объявляет — const FText RotPitch = INVTEXT("$Rotation.Pitch");
106 Объявляет — const FText RotYaw = INVTEXT("$Rotation.Yaw");
107 Объявляет — const FText ScaleX = INVTEXT("$Scale.X");
108 Объявляет — const FText ScaleY = INVTEXT("$Scale.Y");
109 Объявляет — const FText ScaleZ = INVTEXT("$Scale.Z");
111 Вызывает OutColumns.Add({Ids.PosX, CreateLabel(PosX), CreateToolTip(PosX), TransformComponentColumnWidth, TransformComponentColumnAlignment})
112 Вызывает OutColumns.Add({Ids.PosY, CreateLabel(PosY), CreateToolTip(PosY), TransformComponentColumnWidth, TransformComponentColumnAlignment})
113 Вызывает OutColumns.Add({Ids.PosZ, CreateLabel(PosZ), CreateToolTip(PosZ), TransformComponentColumnWidth, TransformComponentColumnAlignment})
114 Вызывает OutColumns.Add({Ids.RotRoll, CreateLabel(RotRoll), CreateToolTip(RotRoll), TransformComponentColumnWidth, TransformComponentColumnAlignment})
115 Вызывает OutColumns.Add({Ids.RotPitch, CreateLabel(RotPitch), CreateToolTip(RotPitch), TransformComponentColumnWidth, TransformComponentColumnAlignment})
116 Вызывает OutColumns.Add({Ids.RotYaw, CreateLabel(RotYaw), CreateToolTip(RotYaw), TransformComponentColumnWidth, TransformComponentColumnAlignment})
117 Вызывает OutColumns.Add({Ids.ScaleX, CreateLabel(ScaleX), CreateToolTip(ScaleX), TransformComponentColumnWidth, TransformComponentColumnAlignment})
118 Вызывает OutColumns.Add({Ids.ScaleY, CreateLabel(ScaleY), CreateToolTip(ScaleY), TransformComponentColumnWidth, TransformComponentColumnAlignment})
119 Вызывает OutColumns.Add({Ids.ScaleZ, CreateLabel(ScaleZ), CreateToolTip(ScaleZ), TransformComponentColumnWidth, TransformComponentColumnAlignment})
```

<a id="sym-583223"></a>

## PCG::DeltaPointVisualization::Helpers::AppendTransformColumns::__anonbf0d6a680102

Plugins/PCG/Source/PCGEditor/Private/DeltaVisualizations/PCGDeltaPointVisualization.cpp, строка 98 · function

```
PCG::DeltaPointVisualization::Helpers::AppendTransformColumns::__anonbf0d6a680102(const FText& Component)
```

Лямбда AST · строки 98–98

```
98 Захват лямбды — [&GroupLabel]
98 Возвращает FText::Format(INVTEXT("{0}.{1}"), GroupLabel, Component)
```

<a id="sym-583224"></a>

## PCG::DeltaPointVisualization::Helpers::AppendTransformColumns::__anonbf0d6a680202

Plugins/PCG/Source/PCGEditor/Private/DeltaVisualizations/PCGDeltaPointVisualization.cpp, строка 99 · function

```
PCG::DeltaPointVisualization::Helpers::AppendTransformColumns::__anonbf0d6a680202(const FText& Component)
```

Лямбда AST · строки 99–99

```
99 Захват лямбды — [&TooltipBase]
99 Возвращает FText::Format(INVTEXT("{0} - {1}"), TooltipBase, Component)
```

<a id="sym-583225"></a>

## PCG::DeltaPointVisualization::Helpers::GetTransformCellText

Plugins/PCG/Source/PCGEditor/Private/DeltaVisualizations/PCGDeltaPointVisualization.cpp, строка 123 · function

```
FText PCG::DeltaPointVisualization::Helpers::GetTransformCellText(const FName ColumnId,const FTransform & Transform,const FTransformColumnIds & Ids)
```

AST · строки 123–141

```
125 Объявляет — const FVector Translation = Transform.GetTranslation();
126 Если (ColumnId == Ids.PosX)
126   Возвращает FText::AsNumber(Translation.X)
127 Если (ColumnId == Ids.PosY)
127   Возвращает FText::AsNumber(Translation.Y)
128 Если (ColumnId == Ids.PosZ)
128   Возвращает FText::AsNumber(Translation.Z)
130 Объявляет — const FRotator Rotation = Transform.Rotator();
131 Если (ColumnId == Ids.RotRoll)
131   Возвращает FText::AsNumber(Rotation.Roll)
132 Если (ColumnId == Ids.RotPitch)
132   Возвращает FText::AsNumber(Rotation.Pitch)
133 Если (ColumnId == Ids.RotYaw)
133   Возвращает FText::AsNumber(Rotation.Yaw)
135 Объявляет — const FVector Scale = Transform.GetScale3D();
136 Если (ColumnId == Ids.ScaleX)
136   Возвращает FText::AsNumber(Scale.X)
137 Если (ColumnId == Ids.ScaleY)
137   Возвращает FText::AsNumber(Scale.Y)
138 Если (ColumnId == Ids.ScaleZ)
138   Возвращает FText::AsNumber(Scale.Z)
140 Возвращает FText::GetEmpty()
```

<a id="sym-583226"></a>

## PCG::DeltaPointVisualization::Helpers::AppendPointDeltaBaseColumns

Plugins/PCG/Source/PCGEditor/Private/DeltaVisualizations/PCGDeltaPointVisualization.cpp, строка 144 · function

```
void PCG::DeltaPointVisualization::Helpers::AppendPointDeltaBaseColumns(TArray<FPCGDeltaVisualizerColumnInfo> & OutColumns)
```

AST · строки 144–150

```
146 Объявляет — using namespace PCG::DeltaVisualization::Columns;
148 Вызывает OutColumns.Add({OriginalIndexId, LOCTEXT("OriginalIndexLabel", "Original Index"), LOCTEXT("OriginalIndexTooltip", "Original element index before overrides"), 95.f, EPCGTableVisualizerCellAlignment::Center})
149 Вызывает AppendTransformColumns(OutColumns, LOCTEXT("PreviousGroupLabel_Base", "Previous"), LOCTEXT("PreviousTransformTooltip_Base", "The original transform of the point"), PreviousTransformColumnIds)
```

<a id="sym-583227"></a>

## PCG::DeltaPointVisualization::Helpers::GetPointDeltaBaseCellText

Plugins/PCG/Source/PCGEditor/Private/DeltaVisualizations/PCGDeltaPointVisualization.cpp, строка 153 · function

```
FText PCG::DeltaPointVisualization::Helpers::GetPointDeltaBaseCellText(const FName ColumnId,const FConstStructView Delta)
```

AST · строки 153–187

```
155 Объявляет — using namespace PCG::DeltaVisualization::Columns;
157 Если (ColumnId == OriginalIndexId)
161   Если (const FPCGPointTransformDelta* TransformDelta = Delta.GetPtr<const FPCGPointTransformDelta>())
163     Возвращает FText::AsNumber(TransformDelta->ElementIndex)
165   Иначе
165     Если (const FPCGPointTransformOffsetDelta* OffsetDelta = Delta.GetPtr<const FPCGPointTransformOffsetDelta>())
167       Возвращает FText::AsNumber(OffsetDelta->ElementIndex)
169     Иначе
169       Если (const FPCGPointDeletionDelta* DeletionDelta = Delta.GetPtr<const FPCGPointDeletionDelta>())
171         Возвращает FText::AsNumber(DeletionDelta->ElementIndex)
174   Возвращает FText::GetEmpty()
177 Если (const FPCGPointDeltaBase* PointDelta = Delta.GetPtr<const FPCGPointDeltaBase>())
179   Объявляет — FText TransformText = GetTransformCellText(ColumnId, PointDelta->OriginalTransform, PreviousTransformColumnIds);
180   Если (!TransformText.IsEmpty())
182     Возвращает TransformText
186 Возвращает FText::GetEmpty()
```

<a id="sym-583228"></a>

## FPCGPointTransformDeltaVisualization::GetColumnInfos

Plugins/PCG/Source/PCGEditor/Private/DeltaVisualizations/PCGDeltaPointVisualization.cpp, строка 192 · function

```
TArray<FPCGDeltaVisualizerColumnInfo> FPCGPointTransformDeltaVisualization::GetColumnInfos() const
```

AST · строки 192–208

```
194 Объявляет — using namespace PCG::DeltaVisualization::Columns;
195 Объявляет — using namespace PCG::DeltaPointVisualization::Helpers;
197 Объявляет — TArray<FPCGDeltaVisualizerColumnInfo> Columns;
200 Вызывает Columns.Add({OriginalIndexId, LOCTEXT("OriginalIndexLabel", "Original Index"), LOCTEXT("OriginalIndexTooltip", "Original element index before overrides"), 85.f, EPCGTableVisualizerCellAlignment::Center})
201 Вызывает Columns.Add({PCGDeltaVisualization::Constants::DeltaTypeId, LOCTEXT("TransformDeltaTypeLabel", "Delta Type"), LOCTEXT("TransformDeltaTypeTooltip", "Name of the delta type"), 100.f, EPCGTableVisualizerCellAlignment::Left})
202 Вызывает PCGDeltaVisualization::Helpers::AppendSignatureColumn(Columns, LOCTEXT("TransformSignatureTooltip", "Which components are overridden (P=Position, R=Rotation, S=Scale)"))
203 Вызывает AppendTransformColumns(Columns, LOCTEXT("PreviousGroupLabel_Transform", "Previous"), LOCTEXT("PreviousTransformTooltip_Transform", "The original transform of the point"), PreviousTransformColumnIds)
204 Вызывает AppendTransformColumns(Columns, LOCTEXT("OverrideGroupLabel_Transform", "Override"), LOCTEXT("OverrideTransformTooltip_Transform", "The overridden transform value"), OverrideTransformColumnIds)
205 Вызывает Columns.Add({SpacerId, FText::GetEmpty(), FText::GetEmpty(), 16.f, EPCGTableVisualizerCellAlignment::Left})
207 Возвращает Columns
```

<a id="sym-583229"></a>

## FPCGPointTransformDeltaVisualization::GetCellText

Plugins/PCG/Source/PCGEditor/Private/DeltaVisualizations/PCGDeltaPointVisualization.cpp, строка 211 · function

```
FText FPCGPointTransformDeltaVisualization::GetCellText(const FName ColumnId,const FPCGDeltaKey & DeltaKey,const FConstStructView Delta) const
```

AST · строки 211–251

```
213 Объявляет — using namespace PCG::DeltaVisualization::Columns;
214 Объявляет — using namespace PCG::DeltaPointVisualization::Helpers;
216 Объявляет — FText BaseText = PCGDeltaVisualization::Helpers::GetBaseDeltaCellText(ColumnId, DeltaKey, Delta);
217 Если (!BaseText.IsEmpty())
219   Возвращает BaseText
222 Объявляет — FText PointBaseText = GetPointDeltaBaseCellText(ColumnId, Delta);
223 Если (!PointBaseText.IsEmpty())
225   Возвращает PointBaseText
228 Объявляет — const FPCGPointTransformDelta* TransformDelta = Delta.GetPtr<const FPCGPointTransformDelta>();
229 Если (!TransformDelta)
231   Возвращает FText::GetEmpty()
234 Объявляет — FText OverrideTransformText = GetTransformCellText(ColumnId, TransformDelta->TransformOverride, OverrideTransformColumnIds);
235 Если (!OverrideTransformText.IsEmpty())
237   Возвращает OverrideTransformText
241 Если (ColumnId == PCGDeltaVisualization::Constants::SignatureId)
243   Объявляет — FString Flags;
244   Если (TransformDelta->bOverridePosition)
244     Обновляет Flags операцией += с TEXT("P")
245   Если (TransformDelta->bOverrideRotation)
245     Обновляет Flags операцией += с TEXT("R")
246   Если (TransformDelta->bOverrideScale)
246     Обновляет Flags операцией += с TEXT("S")
247   Возвращает FText::FromString(Flags)
250 Возвращает FText::GetEmpty()
```

<a id="sym-583230"></a>

## FPCGPointDeletionDeltaVisualization::GetColumnInfos

Plugins/PCG/Source/PCGEditor/Private/DeltaVisualizations/PCGDeltaPointVisualization.cpp, строка 255 · function

```
TArray<FPCGDeltaVisualizerColumnInfo> FPCGPointDeletionDeltaVisualization::GetColumnInfos() const
```

AST · строки 255–263

```
257 Объявляет — using namespace PCG::DeltaPointVisualization::Helpers;
259 Объявляет — TArray<FPCGDeltaVisualizerColumnInfo> Columns;
260 Вызывает PCGDeltaVisualization::Helpers::AppendBaseDeltaColumns(Columns)
261 Вызывает AppendPointDeltaBaseColumns(Columns)
262 Возвращает Columns
```

<a id="sym-583231"></a>

## FPCGPointDeletionDeltaVisualization::GetCellText

Plugins/PCG/Source/PCGEditor/Private/DeltaVisualizations/PCGDeltaPointVisualization.cpp, строка 265 · function

```
FText FPCGPointDeletionDeltaVisualization::GetCellText(const FName ColumnId,const FPCGDeltaKey & DeltaKey,const FConstStructView Delta) const
```

AST · строки 265–276

```
267 Объявляет — using namespace PCG::DeltaPointVisualization::Helpers;
269 Объявляет — FText BaseText = PCGDeltaVisualization::Helpers::GetBaseDeltaCellText(ColumnId, DeltaKey, Delta);
270 Если (!BaseText.IsEmpty())
272   Возвращает BaseText
275 Возвращает GetPointDeltaBaseCellText(ColumnId, Delta)
```

<a id="sym-583232"></a>

## FPCGPointInsertionDeltaVisualization::GetColumnInfos

Plugins/PCG/Source/PCGEditor/Private/DeltaVisualizations/PCGDeltaPointVisualization.cpp, строка 280 · function

```
TArray<FPCGDeltaVisualizerColumnInfo> FPCGPointInsertionDeltaVisualization::GetColumnInfos() const
```

AST · строки 280–294

```
282 Объявляет — using namespace PCG::DeltaVisualization::Columns;
283 Объявляет — using namespace PCG::DeltaPointVisualization::Helpers;
285 Объявляет — TArray<FPCGDeltaVisualizerColumnInfo> Columns;
287 Вызывает Columns.Add({PCGDeltaVisualization::Constants::DeltaTypeId, LOCTEXT("InsertDeltaTypeLabel", "Delta Type"), LOCTEXT("InsertDeltaTypeTooltip", "Name of the delta type"), 100.f, EPCGTableVisualizerCellAlignment::Left})
288 Вызывает PCGDeltaVisualization::Helpers::AppendSignatureColumn(Columns, LOCTEXT("InsertionSignatureTooltip", "Identifies this delta as a point insertion"))
289 Вызывает Columns.Add({InsertedPointsId, LOCTEXT("InsertedPointsLabel", "Inserted Points"), LOCTEXT("InsertedPointsTooltip", "Number of points to be inserted"), 105.f, EPCGTableVisualizerCellAlignment::Center})
290 Вызывает AppendTransformColumns(Columns, LOCTEXT("OverrideGroupLabel_Insert", "Override"), LOCTEXT("OverrideTransformTooltip_Insert", "The transform of the inserted point"), OverrideTransformColumnIds)
291 Вызывает Columns.Add({SpacerId, FText::GetEmpty(), FText::GetEmpty(), 16.f, EPCGTableVisualizerCellAlignment::Left})
293 Возвращает Columns
```

<a id="sym-583233"></a>

## FPCGPointInsertionDeltaVisualization::GetCellText

Plugins/PCG/Source/PCGEditor/Private/DeltaVisualizations/PCGDeltaPointVisualization.cpp, строка 296 · function

```
FText FPCGPointInsertionDeltaVisualization::GetCellText(const FName ColumnId,const FPCGDeltaKey & DeltaKey,const FConstStructView Delta) const
```

AST · строки 296–333

```
298 Объявляет — using namespace PCG::DeltaVisualization::Columns;
299 Объявляет — using namespace PCG::DeltaPointVisualization::Helpers;
301 Объявляет — FText BaseText = PCGDeltaVisualization::Helpers::GetBaseDeltaCellText(ColumnId, DeltaKey, Delta);
302 Если (!BaseText.IsEmpty())
304   Возвращает BaseText
307 Объявляет — const FPCGPointInsertionDelta* InsertionDelta = Delta.GetPtr<const FPCGPointInsertionDelta>();
308 Если (!InsertionDelta)
310   Возвращает FText::GetEmpty()
313 Если (ColumnId == PCGDeltaVisualization::Constants::SignatureId)
315   Возвращает LOCTEXT("InsertionSignatureValue", "PointInsert")
318 Если (ColumnId == InsertedPointsId)
320   Возвращает FText::AsNumber(InsertionDelta->InsertedPoints.Num())
323 Если (!InsertionDelta->InsertedPoints.IsEmpty())
325   Объявляет — FText OverrideTransformText = GetTransformCellText(ColumnId, InsertionDelta->InsertedPoints[0].Transform, OverrideTransformColumnIds);
326   Если (!OverrideTransformText.IsEmpty())
328     Возвращает OverrideTransformText
332 Возвращает FText::GetEmpty()
```

<a id="sym-583234"></a>

## FPCGPointTransformOffsetDeltaVisualization::GetColumnInfos

Plugins/PCG/Source/PCGEditor/Private/DeltaVisualizations/PCGDeltaPointVisualization.cpp, строка 335 · function

```
TArray<FPCGDeltaVisualizerColumnInfo> FPCGPointTransformOffsetDeltaVisualization::GetColumnInfos() const
```

AST · строки 335–350

```
337 Объявляет — using namespace PCG::DeltaVisualization::Columns;
338 Объявляет — using namespace PCG::DeltaPointVisualization::Helpers;
340 Объявляет — TArray<FPCGDeltaVisualizerColumnInfo> Columns;
342 Вызывает Columns.Add({OriginalIndexId, LOCTEXT("OriginalIndexLabel", "Original Index"), LOCTEXT("OriginalIndexTooltip", "Original element index before overrides"), 85.f, EPCGTableVisualizerCellAlignment::Center})
343 Вызывает Columns.Add({PCGDeltaVisualization::Constants::DeltaTypeId, LOCTEXT("TransformOffsetDeltaTypeLabel", "Delta Type"), LOCTEXT("TransformOffsetDeltaTypeTooltip", "Name of the delta type"), 100.f, EPCGTableVisualizerCellAlignment::Left})
344 Вызывает PCGDeltaVisualization::Helpers::AppendSignatureColumn(Columns, LOCTEXT("OffsetSignatureTooltip", "Which components are offset (P=Position, R=Rotation, S=Scale)"))
345 Вызывает AppendTransformColumns(Columns, LOCTEXT("PreviousGroupLabel_Offset", "Previous"), LOCTEXT("PreviousTransformTooltip_Offset", "The original transform of the point"), PreviousTransformColumnIds)
346 Вызывает AppendTransformColumns(Columns, LOCTEXT("OffsetGroupLabel_Offset", "Offset"), LOCTEXT("OffsetTransformTooltip_Offset", "The local offset applied to the transform"), OffsetTransformColumnIds)
347 Вызывает Columns.Add({SpacerId, FText::GetEmpty(), FText::GetEmpty(), 16.f, EPCGTableVisualizerCellAlignment::Left})
349 Возвращает Columns
```

<a id="sym-583235"></a>

## FPCGPointTransformOffsetDeltaVisualization::GetCellText

Plugins/PCG/Source/PCGEditor/Private/DeltaVisualizations/PCGDeltaPointVisualization.cpp, строка 352 · function

```
FText FPCGPointTransformOffsetDeltaVisualization::GetCellText(const FName ColumnId,const FPCGDeltaKey & DeltaKey,const FConstStructView Delta) const
```

AST · строки 352–391

```
354 Объявляет — using namespace PCG::DeltaVisualization::Columns;
355 Объявляет — using namespace PCG::DeltaPointVisualization::Helpers;
357 Объявляет — FText BaseText = PCGDeltaVisualization::Helpers::GetBaseDeltaCellText(ColumnId, DeltaKey, Delta);
358 Если (!BaseText.IsEmpty())
360   Возвращает BaseText
363 Объявляет — FText PointBaseText = GetPointDeltaBaseCellText(ColumnId, Delta);
364 Если (!PointBaseText.IsEmpty())
366   Возвращает PointBaseText
369 Объявляет — const FPCGPointTransformOffsetDelta* OffsetDelta = Delta.GetPtr<const FPCGPointTransformOffsetDelta>();
370 Если (!OffsetDelta)
372   Возвращает FText::GetEmpty()
375 Объявляет — FText OffsetTransformText = GetTransformCellText(ColumnId, OffsetDelta->TransformOffset, OffsetTransformColumnIds);
376 Если (!OffsetTransformText.IsEmpty())
378   Возвращает OffsetTransformText
381 Если (ColumnId == PCGDeltaVisualization::Constants::SignatureId)
383   Объявляет — FString Flags;
384   Если (OffsetDelta->bOffsetPosition)
384     Обновляет Flags операцией += с TEXT("P")
385   Если (OffsetDelta->bOffsetRotation)
385     Обновляет Flags операцией += с TEXT("R")
386   Если (OffsetDelta->bOffsetScale)
386     Обновляет Flags операцией += с TEXT("S")
387   Возвращает FText::FromString(Flags)
390 Возвращает FText::GetEmpty()
```

<a id="sym-583236"></a>

## FPCGPointTransformDeltaVisualization::GetColumnInfos

Plugins/PCG/Source/PCGEditor/Private/DeltaVisualizations/PCGDeltaPointVisualization.h, строка 11 · prototype

```
TArray<FPCGDeltaVisualizerColumnInfo> FPCGPointTransformDeltaVisualization::GetColumnInfos() const
```

[Разбор связанной реализации](symbols-0584.md#sym-583228)

<a id="sym-583237"></a>

## FPCGPointTransformDeltaVisualization::GetCellText

Plugins/PCG/Source/PCGEditor/Private/DeltaVisualizations/PCGDeltaPointVisualization.h, строка 12 · prototype

```
FText FPCGPointTransformDeltaVisualization::GetCellText(FName ColumnId,const FPCGDeltaKey & DeltaKey,FConstStructView Delta) const
```

[Разбор связанной реализации](symbols-0584.md#sym-583229)

<a id="sym-583238"></a>

## FPCGPointTransformOffsetDeltaVisualization::GetColumnInfos

Plugins/PCG/Source/PCGEditor/Private/DeltaVisualizations/PCGDeltaPointVisualization.h, строка 19 · prototype

```
TArray<FPCGDeltaVisualizerColumnInfo> FPCGPointTransformOffsetDeltaVisualization::GetColumnInfos() const
```

[Разбор связанной реализации](symbols-0584.md#sym-583234)

<a id="sym-583239"></a>

## FPCGPointTransformOffsetDeltaVisualization::GetCellText

Plugins/PCG/Source/PCGEditor/Private/DeltaVisualizations/PCGDeltaPointVisualization.h, строка 20 · prototype

```
FText FPCGPointTransformOffsetDeltaVisualization::GetCellText(FName ColumnId,const FPCGDeltaKey & DeltaKey,FConstStructView Delta) const
```

[Разбор связанной реализации](symbols-0584.md#sym-583235)

<a id="sym-583240"></a>

## FPCGPointDeletionDeltaVisualization::GetColumnInfos

Plugins/PCG/Source/PCGEditor/Private/DeltaVisualizations/PCGDeltaPointVisualization.h, строка 27 · prototype

```
TArray<FPCGDeltaVisualizerColumnInfo> FPCGPointDeletionDeltaVisualization::GetColumnInfos() const
```

[Разбор связанной реализации](symbols-0584.md#sym-583230)

<a id="sym-583241"></a>

## FPCGPointDeletionDeltaVisualization::GetCellText

Plugins/PCG/Source/PCGEditor/Private/DeltaVisualizations/PCGDeltaPointVisualization.h, строка 28 · prototype

```
FText FPCGPointDeletionDeltaVisualization::GetCellText(FName ColumnId,const FPCGDeltaKey & DeltaKey,FConstStructView Delta) const
```

[Разбор связанной реализации](symbols-0584.md#sym-583231)

<a id="sym-583242"></a>

## FPCGPointInsertionDeltaVisualization::GetColumnInfos

Plugins/PCG/Source/PCGEditor/Private/DeltaVisualizations/PCGDeltaPointVisualization.h, строка 35 · prototype

```
TArray<FPCGDeltaVisualizerColumnInfo> FPCGPointInsertionDeltaVisualization::GetColumnInfos() const
```

[Разбор связанной реализации](symbols-0584.md#sym-583232)

<a id="sym-583243"></a>

## FPCGPointInsertionDeltaVisualization::GetCellText

Plugins/PCG/Source/PCGEditor/Private/DeltaVisualizations/PCGDeltaPointVisualization.h, строка 36 · prototype

```
FText FPCGPointInsertionDeltaVisualization::GetCellText(FName ColumnId,const FPCGDeltaKey & DeltaKey,FConstStructView Delta) const
```

[Разбор связанной реализации](symbols-0584.md#sym-583233)

<a id="sym-583244"></a>

## PCGDeltaVisualization::Helpers::AppendBaseDeltaColumns

Plugins/PCG/Source/PCGEditor/Private/DeltaVisualizations/PCGDeltaVisualizationHelpers.cpp, строка 9 · function

```
void PCGDeltaVisualization::Helpers::AppendBaseDeltaColumns(TArray<FPCGDeltaVisualizerColumnInfo> & OutColumns)
```

Границы Ctags · строки 9–14

```
11 Объявляет — using namespace PCGDeltaVisualization::Constants;
13 Вызывает OutColumns.Add({DeltaTypeId, LOCTEXT("DeltaTypeLabel", "Delta Type"), LOCTEXT("DeltaTypeTooltip", "Name of the delta type"), 100.f, EPCGTableVisualizerCellAlignment::Left})
```

<a id="sym-583245"></a>

## PCGDeltaVisualization::Helpers::AppendSignatureColumn

Plugins/PCG/Source/PCGEditor/Private/DeltaVisualizations/PCGDeltaVisualizationHelpers.cpp, строка 16 · function

```
void PCGDeltaVisualization::Helpers::AppendSignatureColumn(TArray<FPCGDeltaVisualizerColumnInfo> & OutColumns,const FText & Tooltip)
```

Границы Ctags · строки 16–21

```
18 Объявляет — using namespace PCGDeltaVisualization::Constants;
20 Вызывает OutColumns.Add({SignatureId, LOCTEXT("SignatureLabel", "Signature"), Tooltip, 100.f, EPCGTableVisualizerCellAlignment::Center})
```

<a id="sym-583246"></a>

## PCGDeltaVisualization::Helpers::GetBaseDeltaCellText

Plugins/PCG/Source/PCGEditor/Private/DeltaVisualizations/PCGDeltaVisualizationHelpers.cpp, строка 23 · function

```
FText PCGDeltaVisualization::Helpers::GetBaseDeltaCellText(const FName ColumnId,const FPCGDeltaKey & DeltaKey,const FConstStructView Delta)
```

Границы Ctags · строки 23–36

```
25 Объявляет — using namespace PCGDeltaVisualization::Constants;
27 Если (ColumnId == DeltaTypeId)
29   Если (const FPCGDeltaBase* DeltaBase = Delta.GetPtr<const FPCGDeltaBase>())
31     Возвращает FText::FromName(DeltaBase->GetDeltaName())
35 Возвращает FText::GetEmpty()
```

<a id="sym-583247"></a>

## PCGDeltaVisualization::Helpers::AppendBaseDeltaColumns

Plugins/PCG/Source/PCGEditor/Private/DeltaVisualizations/PCGDeltaVisualizationHelpers.h, строка 12 · prototype

```
void PCGDeltaVisualization::Helpers::AppendBaseDeltaColumns(TArray<FPCGDeltaVisualizerColumnInfo> & OutColumns)
```

[Разбор связанной реализации](symbols-0584.md#sym-583244)

Комментарий исходника

```
Appends the common base delta columns (Delta Type).
```

<a id="sym-583248"></a>

## PCGDeltaVisualization::Helpers::AppendSignatureColumn

Plugins/PCG/Source/PCGEditor/Private/DeltaVisualizations/PCGDeltaVisualizationHelpers.h, строка 15 · prototype

```
void PCGDeltaVisualization::Helpers::AppendSignatureColumn(TArray<FPCGDeltaVisualizerColumnInfo> & OutColumns,const FText & Tooltip)
```

[Разбор связанной реализации](symbols-0584.md#sym-583245)

Комментарий исходника

```
Appends the shared signature column with the given value.
```

<a id="sym-583249"></a>

## PCGDeltaVisualization::Helpers::GetBaseDeltaCellText

Plugins/PCG/Source/PCGEditor/Private/DeltaVisualizations/PCGDeltaVisualizationHelpers.h, строка 18 · prototype

```
FText PCGDeltaVisualization::Helpers::GetBaseDeltaCellText(FName ColumnId,const FPCGDeltaKey & DeltaKey,FConstStructView Delta)
```

[Разбор связанной реализации](symbols-0584.md#sym-583246)

Комментарий исходника

```
Returns cell text for the common base delta columns. Returns empty text if the column is not handled.
```

<a id="sym-583250"></a>

## FPCGDeltaVisualizationRegistry::RegisterDeltaVisualization

Plugins/PCG/Source/PCGEditor/Private/DeltaVisualizations/PCGDeltaVisualizationRegistry.cpp, строка 7 · function

```
void FPCGDeltaVisualizationRegistry::RegisterDeltaVisualization(const UScriptStruct * DeltaStruct,TUniquePtr<const IPCGDeltaVisualization> Visualization)
```

AST · строки 7–13

```
9 Если (ensureMsgf(!ExternalRegistry.Find(DeltaStruct), TEXT("Cannot register multiple delta visualizations for the same struct type.")))
11   Вызывает ExternalRegistry.Add(DeltaStruct, MoveTemp(Visualization))
```

<a id="sym-583251"></a>

## FPCGDeltaVisualizationRegistry::UnregisterDeltaVisualization

Plugins/PCG/Source/PCGEditor/Private/DeltaVisualizations/PCGDeltaVisualizationRegistry.cpp, строка 15 · function

```
void FPCGDeltaVisualizationRegistry::UnregisterDeltaVisualization(const UScriptStruct * DeltaStruct)
```

Передаёт управление ExternalRegistry.Remove с аргументами DeltaStruct. Сам вызов записан как отдельная инструкция.

AST · строки 15–18

```
17 Вызывает ExternalRegistry.Remove(DeltaStruct)
```

<a id="sym-583252"></a>

## FPCGDeltaVisualizationRegistry::GetDeltaVisualization

Plugins/PCG/Source/PCGEditor/Private/DeltaVisualizations/PCGDeltaVisualizationRegistry.cpp, строка 20 · function

```
const IPCGDeltaVisualization * FPCGDeltaVisualizationRegistry::GetDeltaVisualization(const UScriptStruct * DeltaStruct) const
```

AST · строки 20–49

```
22 Объявляет — const UScriptStruct* CurrentStruct = DeltaStruct;
23 Объявляет — const UScriptStruct* DeltaBaseStruct = FPCGDeltaBase::StaticStruct();
26 Цикл с условием — while (CurrentStruct)
29   Если (const TUniquePtr<const IPCGDeltaVisualization>* ExternalVisualizationPtr = ExternalRegistry.Find(CurrentStruct))
31     Возвращает ExternalVisualizationPtr->Get()
34   Если (const TUniquePtr<const IPCGDeltaVisualization>* InternalVisualizationPtr = InternalRegistry.Find(CurrentStruct))
36     Возвращает InternalVisualizationPtr->Get()
40   Если (CurrentStruct == DeltaBaseStruct)
42     Выходит из ближайшего цикла или switch — break;
45   Записывает в CurrentStruct значение Cast<UScriptStruct>(CurrentStruct->GetSuperStruct())
48 Возвращает nullptr
```

<a id="sym-583253"></a>

## FEnumSelectorDetails::CustomizeHeader

Plugins/PCG/Source/PCGEditor/Private/Details/EnumSelectorDetails.cpp, строка 21 · function

```
void FEnumSelectorDetails::CustomizeHeader(const TSharedRef<IPropertyHandle> InPropertyHandle,FDetailWidgetRow & HeaderRow,IPropertyTypeCustomizationUtils & CustomizationUtils)
```

AST · строки 21–129

```
23 Записывает в PropertyHandle значение InPropertyHandle
24 Вызывает check(PropertyHandle.IsValid())
26 Объявляет — const FEnumSelector* Selector = GetEnumSelector();
27 Если (!Selector)
29   Завершает вызов без значения
32 Если (EnumClassSourceOptions.IsEmpty())
34   Вызывает InitializeClassComboBox()
37 Если (!ClassSelection.IsValid())
39   Вызывает InitializeClassComboBoxSelection()
42 Вызывает HeaderRow .NameContent() [ PropertyHandle->CreatePropertyNameWidget() ] .ValueContent() [ SNew(SVerticalBox) // Enum Class Selection + SVerticalBox::Slot() .AutoHeight() [ SNew(SHorizontalBox) // Enum Class Selection Title + SHorizontalBox::Slot() .AutoWidth() .VAlign(VAlign_Center) [ SNew(STextBlock) .Font(IDetailLayoutBuilder::GetDetailFont()) .Text(LOCTEXT("EnumClassSelection", "Class")) ] // Enum Class Selection Options + SHorizontalBox::Slot() .HAlign(HAlign_Left) .FillWidth(1.f) .Padding(12.f, 1.f, 3.f, 1.f) [ // This is currently required to be TSharedPtr<FString>, which is not optimal // TODO: UE-201874 SNew(SSearchableComboBox) .OptionsSource(&EnumClassSourceOptions) .OnGenerateWidget_Lambda([this](const TSharedPtr<FString> InItemString) { return SNew(STextBlock).Text(FText::FromString(*InItemString)); }) .OnSelectionChanged(this, &FEnumSelectorDetails::OnClassComboSelectionChanged) .InitiallySelectedItem(ClassSelection) .Content() [ SNew(STextBlock) .Font(IDetailLayoutBuilder::GetDetailFont()) .Text(this, &FEnumSelectorDetails::GetSelectedEnumClassText) ] ] ] // Enum Value Selection + SVerticalBox::Slot() .AutoHeight() [ SNew(SHorizontalBox) .Visibility_Raw(this, &FEnumSelectorDetails::IsValueSelectionVisible) // Enum Value Selection Title + SHorizontalBox::Slot() .AutoWidth() .VAlign(VAlign_Center) [ SNew(STextBlock) .Font(IDetailLayoutBuilder::GetDetailFont()) .Text(LOCTEXT("EnumValueSelection", "Value")) ] // Enum Value Selection Options + SHorizontalBox::Slot() .HAlign(HAlign_Left) .FillWidth(1.f) .Padding(12.f, 1.f, 3.f, 1.f) [ SAssignNew(EnumValueComboBox, SComboBox<FName>) .OptionsSource(&EnumValueSourceOptions) .OnSelectionChanged_Raw(this, &FEnumSelectorDetails::OnValueComboSelectionChanged) .InitiallySelectedItem(ValueSelection) .OnGenerateWidget_Lambda([this](const FName InItemName) { return SNew(STextBlock) .Font(IDetailLayoutBuilder::GetDetailFont()) .Text(StripEnumClassName(InItemName)); }) .Content() [ SNew(STextBlock) .Font(IDetailLayoutBuilder::GetDetailFont()) .Text(this, &FEnumSelectorDetails::GetSelectedEnumValueText) ] ] ] ] .OverrideResetToDefault(FResetToDefaultOverride::Hide())
```

<a id="sym-583254"></a>

## FEnumSelectorDetails::CustomizeHeader::__anon69396e7b0102

Plugins/PCG/Source/PCGEditor/Private/Details/EnumSelectorDetails.cpp, строка 75 · function

```
FEnumSelectorDetails::CustomizeHeader::__anon69396e7b0102(const TSharedPtr<FString> InItemString)
```

Лямбда AST · строки 75–77

```
74 Захват лямбды — [this]
76 Возвращает SNew(STextBlock).Text(FText::FromString(*InItemString))
```

<a id="sym-583255"></a>

## FEnumSelectorDetails::CustomizeHeader::__anon69396e7b0202

Plugins/PCG/Source/PCGEditor/Private/Details/EnumSelectorDetails.cpp, строка 114 · function

```
FEnumSelectorDetails::CustomizeHeader::__anon69396e7b0202(const FName InItemName)
```

Лямбда AST · строки 114–118

```
113 Захват лямбды — [this]
115 Возвращает SNew(STextBlock) .Font(IDetailLayoutBuilder::GetDetailFont()) .Text(StripEnumClassName(InItemName))
```

<a id="sym-583256"></a>

## FEnumSelectorDetails::StripEnumClassName

Plugins/PCG/Source/PCGEditor/Private/Details/EnumSelectorDetails.cpp, строка 131 · function

```
FText FEnumSelectorDetails::StripEnumClassName(const FName EnumValueName)
```

AST · строки 131–142

```
133 Объявляет — FString EnumValueString = EnumValueName.ToString();
135 Объявляет — int32 DelimiterIndex;
136 Если (EnumValueString.FindLastChar(':', DelimiterIndex))
138   Вызывает EnumValueString.MidInline(DelimiterIndex + 1)
141 Возвращает FText::FromString(EnumValueString)
```

<a id="sym-583257"></a>

## FEnumSelectorDetails::GetEnumSelector

Plugins/PCG/Source/PCGEditor/Private/Details/EnumSelectorDetails.cpp, строка 144 · function

```
FEnumSelector * FEnumSelectorDetails::GetEnumSelector()
```

AST · строки 144–147

```
146 Возвращает const_cast<FEnumSelector*>(std::as_const(*this).GetEnumSelector())
```

<a id="sym-583258"></a>

## FEnumSelectorDetails::GetEnumSelector

Plugins/PCG/Source/PCGEditor/Private/Details/EnumSelectorDetails.cpp, строка 149 · function

```
const FEnumSelector * FEnumSelectorDetails::GetEnumSelector() const
```

AST · строки 149–153

```
151 Объявляет — void* Data = nullptr;
152 Возвращает (PropertyHandle->GetValueData(Data) == FPropertyAccess::Success) ? static_cast<const FEnumSelector*>(Data) : nullptr
```

<a id="sym-583259"></a>

## FEnumSelectorDetails::GetSelectedEnumClass

Plugins/PCG/Source/PCGEditor/Private/Details/EnumSelectorDetails.cpp, строка 155 · function

```
UEnum * FEnumSelectorDetails::GetSelectedEnumClass() const
```

AST · строки 155–159

```
157 Объявляет — const FEnumSelector* Selector = GetEnumSelector();
158 Возвращает Selector ? Selector->Class : nullptr
```

<a id="sym-583260"></a>

## FEnumSelectorDetails::GetSelectedEnumValue

Plugins/PCG/Source/PCGEditor/Private/Details/EnumSelectorDetails.cpp, строка 161 · function

```
int64 FEnumSelectorDetails::GetSelectedEnumValue() const
```

AST · строки 161–165

```
163 Объявляет — const FEnumSelector* Selector = GetEnumSelector();
164 Возвращает Selector ? Selector->Value : 0
```

<a id="sym-583261"></a>

## FEnumSelectorDetails::SetSelectorEnumClass

Plugins/PCG/Source/PCGEditor/Private/Details/EnumSelectorDetails.cpp, строка 167 · function

```
void FEnumSelectorDetails::SetSelectorEnumClass(UEnum * Class)
```

AST · строки 167–177

```
169 Если (FEnumSelector* Selector = GetEnumSelector())
171   Объявляет — FScopedTransaction Transaction(FEnumSelectorDetailsConstants::SetSelectorClassTransaction);
172   Вызывает PropertyHandle->NotifyPreChange()
173   Записывает в Selector->Class значение Class
174   Вызывает PropertyHandle->NotifyPostChange(EPropertyChangeType::ValueSet)
175   Вызывает PropertyHandle->NotifyFinishedChangingProperties()
```

<a id="sym-583262"></a>

## FEnumSelectorDetails::SetSelectorEnumValue

Plugins/PCG/Source/PCGEditor/Private/Details/EnumSelectorDetails.cpp, строка 179 · function

```
void FEnumSelectorDetails::SetSelectorEnumValue(const int64 Value)
```

AST · строки 179–189

```
181 Если (FEnumSelector* Selector = GetEnumSelector())
183   Объявляет — FScopedTransaction Transaction(FEnumSelectorDetailsConstants::SetEnumSelectorValueTransaction);
184   Вызывает PropertyHandle->NotifyPreChange()
185   Записывает в Selector->Value значение Value
186   Вызывает PropertyHandle->NotifyPostChange(EPropertyChangeType::ValueSet)
187   Вызывает PropertyHandle->NotifyFinishedChangingProperties()
```

<a id="sym-583263"></a>

## FEnumSelectorDetails::UpdateEnumClass

Plugins/PCG/Source/PCGEditor/Private/Details/EnumSelectorDetails.cpp, строка 191 · function

```
void FEnumSelectorDetails::UpdateEnumClass(const TSharedPtr<FString> & EnumString)
```

AST · строки 191–210

```
193 Если (EnumString.IsValid())
195   Если (!NameStringToEnumClassMap.Contains(EnumString))
197     Завершает вызов без значения
200   Вызывает SetSelectorEnumClass(NameStringToEnumClassMap[EnumString])
202   Вызывает ReloadValueOptions()
204   Если (EnumValueComboBox)
206     Вызывает EnumValueComboBox->RefreshOptions()
207     Вызывает EnumValueComboBox->SetSelectedItem(EnumValueSourceOptions[0])
```

<a id="sym-583264"></a>

## FEnumSelectorDetails::UpdateEnumValue

Plugins/PCG/Source/PCGEditor/Private/Details/EnumSelectorDetails.cpp, строка 212 · function

```
void FEnumSelectorDetails::UpdateEnumValue(const FName ValueName)
```

AST · строки 212–220

```
214 Объявляет — const FEnumSelector* Selector = GetEnumSelector();
216 Если (Selector && Selector->Class)
218   Вызывает SetSelectorEnumValue(Selector->Class->GetValueByName(ValueName))
```

<a id="sym-583265"></a>

## FEnumSelectorDetails::InitializeClassComboBox

Plugins/PCG/Source/PCGEditor/Private/Details/EnumSelectorDetails.cpp, строка 222 · function

```
void FEnumSelectorDetails::InitializeClassComboBox()
```

AST · строки 222–239

```
225 Цикл — for (TObjectIterator<UEnum> It; It; ++It)
227   Если (!It->HasMetaData(TEXT("Hidden")))
229     Вызывает EnumClassSourceOptions.Emplace(MakeShared<FString>(It->GetName()))
230     Вызывает NameStringToEnumClassMap.Emplace(EnumClassSourceOptions.Last(), *It)
235 Вызывает EnumClassSourceOptions.Sort([](const TSharedPtr<FString>& Lhs, const TSharedPtr<FString>& Rhs) { return *Lhs < *Rhs; })
```

<a id="sym-583266"></a>

## FEnumSelectorDetails::InitializeClassComboBox::__anon69396e7b0302

Plugins/PCG/Source/PCGEditor/Private/Details/EnumSelectorDetails.cpp, строка 236 · function

```
FEnumSelectorDetails::InitializeClassComboBox::__anon69396e7b0302(const TSharedPtr<FString>& Lhs, const TSharedPtr<FString>& Rhs)
```

Лямбда AST · строки 236–238

```
235 Захват лямбды — []
237 Возвращает *Lhs < *Rhs
```

<a id="sym-583267"></a>

## FEnumSelectorDetails::InitializeClassComboBoxSelection

Plugins/PCG/Source/PCGEditor/Private/Details/EnumSelectorDetails.cpp, строка 241 · function

```
void FEnumSelectorDetails::InitializeClassComboBoxSelection()
```

AST · строки 241–284

```
243 Объявляет — bool bEnumFound = false;
244 Вызывает ClassSelection.Reset()
245 Записывает в ValueSelection значение NAME_None
248 Если (UEnum* SelectedEnum = GetSelectedEnumClass())
250   Объявляет — const TSharedPtr<FString>* SelectedOption = EnumClassSourceOptions.FindByPredicate([SelectedEnum](const TSharedPtr<FString>& InString) { return SelectedEnum->GetName() == *InString; });
257   Если (SelectedOption)
259     Записывает в ClassSelection значение *SelectedOption
261     Вызывает ReloadValueOptions()
262     Записывает в ValueSelection значение SelectedEnum->GetNameByValue(GetSelectedEnumValue())
263     Записывает в bEnumFound значение ValueSelection != NAME_None
268 Если (!bEnumFound)
270   Если (!ClassSelection)
273     Вызывает UpdateEnumClass(EnumClassSourceOptions[0])
274     Записывает в ClassSelection значение EnumClassSourceOptions[0]
278   Если (!EnumValueSourceOptions.IsEmpty())
280     Вызывает UpdateEnumValue(EnumValueSourceOptions[0])
281     Записывает в ValueSelection значение EnumValueSourceOptions[0]
```

<a id="sym-583268"></a>

## FEnumSelectorDetails::InitializeClassComboBoxSelection::__anon69396e7b0402

Plugins/PCG/Source/PCGEditor/Private/Details/EnumSelectorDetails.cpp, строка 251 · function

```
FEnumSelectorDetails::InitializeClassComboBoxSelection::__anon69396e7b0402(const TSharedPtr<FString>& InString)
```

Лямбда AST · строки 251–253

```
250 Захват лямбды — [SelectedEnum]
252 Возвращает SelectedEnum->GetName() == *InString
```

<a id="sym-583269"></a>

## FEnumSelectorDetails::OnClassComboSelectionChanged

Plugins/PCG/Source/PCGEditor/Private/Details/EnumSelectorDetails.cpp, строка 286 · function

```
void FEnumSelectorDetails::OnClassComboSelectionChanged(TSharedPtr<FString> InSelectedItem,ESelectInfo::Type SelectInfo)
```

Передаёт управление UpdateEnumClass с аргументами InSelectedItem. Сам вызов записан как отдельная инструкция.

AST · строки 286–289

```
288 Вызывает UpdateEnumClass(InSelectedItem)
```

<a id="sym-583270"></a>

## FEnumSelectorDetails::OnValueComboSelectionChanged

Plugins/PCG/Source/PCGEditor/Private/Details/EnumSelectorDetails.cpp, строка 291 · function

```
void FEnumSelectorDetails::OnValueComboSelectionChanged(const FName InSelectedItem,ESelectInfo::Type SelectInfo)
```

Передаёт управление UpdateEnumValue с аргументами InSelectedItem. Сам вызов записан как отдельная инструкция.

AST · строки 291–294

```
293 Вызывает UpdateEnumValue(InSelectedItem)
```

<a id="sym-583271"></a>

## FEnumSelectorDetails::ReloadValueOptions

Plugins/PCG/Source/PCGEditor/Private/Details/EnumSelectorDetails.cpp, строка 296 · function

```
void FEnumSelectorDetails::ReloadValueOptions()
```

AST · строки 296–316

```
298 Объявляет — const FEnumSelector* Selector = GetEnumSelector();
301 Объявляет — const int Count = Selector->Class->NumEnums() - 1;
303 Вызывает EnumValueSourceOptions.Reset(Count)
306 Цикл — for (int64 i = 0; i < Count; ++i)
308   Объявляет — bool const bHidden = Selector->Class->HasMetaData(TEXT("Hidden"), i) || Selector->Class->HasMetaData(TEXT("Spacer"), i);
309   Если (!bHidden)
311     Вызывает EnumValueSourceOptions.Emplace(Selector->Class->GetNameByIndex(i))
315 Вызывает EnumValueSourceOptions.Shrink()
```

<a id="sym-583272"></a>

## FEnumSelectorDetails::IsValueSelectionVisible

Plugins/PCG/Source/PCGEditor/Private/Details/EnumSelectorDetails.cpp, строка 318 · function

```
EVisibility FEnumSelectorDetails::IsValueSelectionVisible() const
```

AST · строки 318–322

```
320 Объявляет — const FEnumSelector* Selector = GetEnumSelector();
321 Возвращает (Selector && Selector->Class != nullptr) ? EVisibility::Visible : EVisibility::Hidden
```

<a id="sym-583273"></a>

## FEnumSelectorDetails::GetSelectedEnumClassText

Plugins/PCG/Source/PCGEditor/Private/Details/EnumSelectorDetails.cpp, строка 324 · function

```
FText FEnumSelectorDetails::GetSelectedEnumClassText() const
```

AST · строки 324–328

```
326 Объявляет — const FEnumSelector* Selector = GetEnumSelector();
327 Возвращает Selector->Class ? Selector->Class->GetDisplayNameText() : FText::FromString(*EnumClassSourceOptions[0])
```

<a id="sym-583274"></a>

## FEnumSelectorDetails::GetSelectedEnumValueText

Plugins/PCG/Source/PCGEditor/Private/Details/EnumSelectorDetails.cpp, строка 330 · function

```
FText FEnumSelectorDetails::GetSelectedEnumValueText() const
```

AST · строки 330–334

```
332 Объявляет — const FEnumSelector* Selector = GetEnumSelector();
333 Возвращает FText::AsCultureInvariant(Selector->GetCultureInvariantDisplayName())
```

<a id="sym-583275"></a>

## PCGAttributePropertySelectorDetails::BuildMenuSectionFromEnum

Plugins/PCG/Source/PCGEditor/Private/Details/PCGAttributePropertySelectorDetails.cpp, строка 28 · function

```
void PCGAttributePropertySelectorDetails::BuildMenuSectionFromEnum(FMenuBuilder & InMenuBuilder,FPCGAttributePropertySelectorDetails * InDetailsObject,void (FPCGAttributePropertySelectorDetails::* InCallback)(EnumType),bool bIsInput)
```

AST · строки 28–53

```
30 Если (const UEnum* EnumPtr = StaticEnum<EnumType>())
32   Цикл — for (int32 i = 0; i < EnumPtr->NumEnums() - 1; ++i)
34     Если (EnumPtr->HasMetaData(TEXT("Hidden"), i) || (!bIsInput && EnumPtr->HasMetaData(*PCGObjectMetadata::PropertyReadOnly.ToString(), i)))
36       Переходит к следующей итерации — continue;
39     Объявляет — FString EnumName = EnumPtr->GetDisplayNameTextByIndex(i).ToString();
40     Объявляет — EnumType EnumValue = (EnumType)EnumPtr->GetValueByIndex(i);
41     Объявляет — FText Tooltip = EnumPtr->GetToolTipTextByIndex(i);
43     Вызывает InMenuBuilder.AddMenuEntry( FText::FromString(EnumName), std::move(Tooltip), FSlateIcon(), FExecuteAction::CreateSP(InDetailsObject, InCallback, EnumValue), NAME_None, EUserInterfaceActionType::Button )
```

<a id="sym-583276"></a>

## PCGAttributePropertySelectorDetails::BuildSubMenuSectionForExtractor

Plugins/PCG/Source/PCGEditor/Private/Details/PCGAttributePropertySelectorDetails.cpp, строка 55 · function

```
void PCGAttributePropertySelectorDetails::BuildSubMenuSectionForExtractor(FMenuBuilder & InMenuBuilder,FPCGAttributePropertySelectorDetails * InDetailsObject,const FName ExtractorLabel,const FText & InTooltip=FText{})
```

AST · строки 55–65

```
57 Вызывает InMenuBuilder.AddMenuEntry( FText::FromName(ExtractorLabel), InTooltip, FSlateIcon(), FExecuteAction::CreateSP(InDetailsObject, &FPCGAttributePropertySelectorDetails::AddExtractor, ExtractorLabel), NAME_None, EUserInterfaceActionType::Button )
```

<a id="sym-583277"></a>

## PCGAttributePropertySelectorDetails::BuildSubMenuSectionVector

Plugins/PCG/Source/PCGEditor/Private/Details/PCGAttributePropertySelectorDetails.cpp, строка 67 · function

```
void PCGAttributePropertySelectorDetails::BuildSubMenuSectionVector(FMenuBuilder & InMenuBuilder,FPCGAttributePropertySelectorDetails * InDetailsObject,bool bIsInput)
```

AST · строки 67–95

```
69 Вызывает InMenuBuilder.AddSubMenu( LOCTEXT("Vector", "Vector"), FText{}, FNewMenuDelegate::CreateLambda([InDetailsObject, bIsInput](FMenuBuilder& InSubMenuBuilder) { static const FText TooltipComponents = LOCTEXT("TooltipComponents", "Components can be stacked like XYZ or ZYX.\nZ/B only for Vec3/Vec4, W/A only for Vec4.\nCan't use XYZW and RGBA at the same time."); BuildSubMenuSectionForExtractor(InSubMenuBuilder, InDetailsObject, PCGAttributeExtractorConstants::VectorX, TooltipComponents); BuildSubMenuSectionForExtractor(InSubMenuBuilder, InDetailsObject, PCGAttributeExtractorConstants::VectorY, TooltipComponents); BuildSubMenuSectionForExtractor(InSubMenuBuilder, InDetailsObject, PCGAttributeExtractorConstants::VectorZ, TooltipComponents); BuildSubMenuSectionForExtractor(InSubMenuBuilder, InDetailsObject, PCGAttributeExtractorConstants::VectorW, TooltipComponents); InSubMenuBuilder.AddSeparator(); BuildSubMenuSectionForExtractor(InSubMenuBuilder, InDetailsObject, PCGAttributeExtractorConstants::VectorR, TooltipComponents); BuildSubMenuSectionForExtractor(InSubMenuBuilder, InDetailsObject, PCGAttributeExtractorConstants::VectorG, TooltipComponents); BuildSubMenuSectionForExtractor(InSubMenuBuilder, InDetailsObject, PCGAttributeExtractorConstants::VectorB, TooltipComponents); BuildSubMenuSectionForExtractor(InSubMenuBuilder, InDetailsObject, PCGAttributeExtractorConstants::VectorA, TooltipComponents); if (bIsInput) { InSubMenuBuilder.AddSeparator(); BuildSubMenuSectionForExtractor(InSubMenuBuilder, InDetailsObject, PCGAttributeExtractorConstants::VectorLength, LOCTEXT("VectorLengthTooltip", "Get the length of the vector (double value). Read only.")); BuildSubMenuSectionForExtractor(InSubMenuBuilder, InDetailsObject, PCGAttributeExtractorConstants::VectorSquaredLength, LOCTEXT("VectorSquaredLengthTooltip", "Get the squared length of the vector (double value). Read only.")); BuildSubMenuSectionForExtractor(InSubMenuBuilder, InDetailsObject, PCGAttributeExtractorConstants::VectorNormalized, LOCTEXT("VectorNormalizedTooltip", "Get the vector normalized (double value). Read only.")); } }))
```

<a id="sym-583278"></a>

## PCGAttributePropertySelectorDetails::BuildSubMenuSectionVector::__anon7f0f83390102

Plugins/PCG/Source/PCGEditor/Private/Details/PCGAttributePropertySelectorDetails.cpp, строка 73 · function

```
PCGAttributePropertySelectorDetails::BuildSubMenuSectionVector::__anon7f0f83390102(FMenuBuilder& InSubMenuBuilder)
```

Лямбда AST · строки 73–94

```
72 Захват лямбды — [InDetailsObject, bIsInput]
74 Объявляет — static const FText TooltipComponents = LOCTEXT("TooltipComponents", "Components can be stacked like XYZ or ZYX.\nZ/B only for Vec3/Vec4, W/A only for Vec4.\nCan't use XYZW and RGBA at the same time.");
76 Вызывает BuildSubMenuSectionForExtractor(InSubMenuBuilder, InDetailsObject, PCGAttributeExtractorConstants::VectorX, TooltipComponents)
77 Вызывает BuildSubMenuSectionForExtractor(InSubMenuBuilder, InDetailsObject, PCGAttributeExtractorConstants::VectorY, TooltipComponents)
78 Вызывает BuildSubMenuSectionForExtractor(InSubMenuBuilder, InDetailsObject, PCGAttributeExtractorConstants::VectorZ, TooltipComponents)
79 Вызывает BuildSubMenuSectionForExtractor(InSubMenuBuilder, InDetailsObject, PCGAttributeExtractorConstants::VectorW, TooltipComponents)
80 Вызывает InSubMenuBuilder.AddSeparator()
82 Вызывает BuildSubMenuSectionForExtractor(InSubMenuBuilder, InDetailsObject, PCGAttributeExtractorConstants::VectorR, TooltipComponents)
83 Вызывает BuildSubMenuSectionForExtractor(InSubMenuBuilder, InDetailsObject, PCGAttributeExtractorConstants::VectorG, TooltipComponents)
84 Вызывает BuildSubMenuSectionForExtractor(InSubMenuBuilder, InDetailsObject, PCGAttributeExtractorConstants::VectorB, TooltipComponents)
85 Вызывает BuildSubMenuSectionForExtractor(InSubMenuBuilder, InDetailsObject, PCGAttributeExtractorConstants::VectorA, TooltipComponents)
87 Если (bIsInput)
89   Вызывает InSubMenuBuilder.AddSeparator()
90   Вызывает BuildSubMenuSectionForExtractor(InSubMenuBuilder, InDetailsObject, PCGAttributeExtractorConstants::VectorLength, LOCTEXT("VectorLengthTooltip", "Get the length of the vector (double value). Read only."))
91   Вызывает BuildSubMenuSectionForExtractor(InSubMenuBuilder, InDetailsObject, PCGAttributeExtractorConstants::VectorSquaredLength, LOCTEXT("VectorSquaredLengthTooltip", "Get the squared length of the vector (double value). Read only."))
92   Вызывает BuildSubMenuSectionForExtractor(InSubMenuBuilder, InDetailsObject, PCGAttributeExtractorConstants::VectorNormalized, LOCTEXT("VectorNormalizedTooltip", "Get the vector normalized (double value). Read only."))
```

<a id="sym-583279"></a>

## PCGAttributePropertySelectorDetails::BuildSubMenuSectionRotator

Plugins/PCG/Source/PCGEditor/Private/Details/PCGAttributePropertySelectorDetails.cpp, строка 97 · function

```
void PCGAttributePropertySelectorDetails::BuildSubMenuSectionRotator(FMenuBuilder & InMenuBuilder,FPCGAttributePropertySelectorDetails * InDetailsObject,bool bIsInput)
```

AST · строки 97–122

```
99 Вызывает InMenuBuilder.AddSubMenu( LOCTEXT("Rotator", "Rotator"), FText{}, FNewMenuDelegate::CreateLambda([InDetailsObject, bIsInput](FMenuBuilder& InSubMenuBuilder) { static const FText TooltipComponents = LOCTEXT("TooltipComponentsRotator", "Euler angles"); BuildSubMenuSectionForExtractor(InSubMenuBuilder, InDetailsObject, PCGAttributeExtractorConstants::RotatorRoll, TooltipComponents); BuildSubMenuSectionForExtractor(InSubMenuBuilder, InDetailsObject, PCGAttributeExtractorConstants::RotatorPitch, TooltipComponents); BuildSubMenuSectionForExtractor(InSubMenuBuilder, InDetailsObject, PCGAttributeExtractorConstants::RotatorYaw, TooltipComponents); InSubMenuBuilder.AddSeparator(); BuildSubMenuSectionForExtractor(InSubMenuBuilder, InDetailsObject, PCGAttributeExtractorConstants::RotatorEulerAngles, LOCTEXT("TooltipComponentsRotatorEuler", "Euler angles as a Vector")); if (bIsInput) { InSubMenuBuilder.AddSeparator(); BuildSubMenuSectionForExtractor(InSubMenuBuilder, InDetailsObject, PCGAttributeExtractorConstants::RotatorForward, LOCTEXT("RotatorForwardTooltip", "X Axis of the rotation. Read only.")); BuildSubMenuSectionForExtractor(InSubMenuBuilder, InDetailsObject, PCGAttributeExtractorConstants::RotatorRight, LOCTEXT("RotatorRightTooltip", "Y Axis of the rotation. Read only.")); BuildSubMenuSectionForExtractor(InSubMenuBuilder, InDetailsObject, PCGAttributeExtractorConstants::RotatorUp, LOCTEXT("RotatorUpTooltip", "Z Axis of the rotation. Read only.")); } }))
```

<a id="sym-583280"></a>

## PCGAttributePropertySelectorDetails::BuildSubMenuSectionRotator::__anon7f0f83390202

Plugins/PCG/Source/PCGEditor/Private/Details/PCGAttributePropertySelectorDetails.cpp, строка 103 · function

```
PCGAttributePropertySelectorDetails::BuildSubMenuSectionRotator::__anon7f0f83390202(FMenuBuilder& InSubMenuBuilder)
```

Лямбда AST · строки 103–121

```
102 Захват лямбды — [InDetailsObject, bIsInput]
104 Объявляет — static const FText TooltipComponents = LOCTEXT("TooltipComponentsRotator", "Euler angles");
106 Вызывает BuildSubMenuSectionForExtractor(InSubMenuBuilder, InDetailsObject, PCGAttributeExtractorConstants::RotatorRoll, TooltipComponents)
107 Вызывает BuildSubMenuSectionForExtractor(InSubMenuBuilder, InDetailsObject, PCGAttributeExtractorConstants::RotatorPitch, TooltipComponents)
108 Вызывает BuildSubMenuSectionForExtractor(InSubMenuBuilder, InDetailsObject, PCGAttributeExtractorConstants::RotatorYaw, TooltipComponents)
110 Вызывает InSubMenuBuilder.AddSeparator()
112 Вызывает BuildSubMenuSectionForExtractor(InSubMenuBuilder, InDetailsObject, PCGAttributeExtractorConstants::RotatorEulerAngles, LOCTEXT("TooltipComponentsRotatorEuler", "Euler angles as a Vector"))
114 Если (bIsInput)
116   Вызывает InSubMenuBuilder.AddSeparator()
117   Вызывает BuildSubMenuSectionForExtractor(InSubMenuBuilder, InDetailsObject, PCGAttributeExtractorConstants::RotatorForward, LOCTEXT("RotatorForwardTooltip", "X Axis of the rotation. Read only."))
118   Вызывает BuildSubMenuSectionForExtractor(InSubMenuBuilder, InDetailsObject, PCGAttributeExtractorConstants::RotatorRight, LOCTEXT("RotatorRightTooltip", "Y Axis of the rotation. Read only."))
119   Вызывает BuildSubMenuSectionForExtractor(InSubMenuBuilder, InDetailsObject, PCGAttributeExtractorConstants::RotatorUp, LOCTEXT("RotatorUpTooltip", "Z Axis of the rotation. Read only."))
```

<a id="sym-583281"></a>

## PCGAttributePropertySelectorDetails::BuildSubMenuSectionTransform

Plugins/PCG/Source/PCGEditor/Private/Details/PCGAttributePropertySelectorDetails.cpp, строка 124 · function

```
void PCGAttributePropertySelectorDetails::BuildSubMenuSectionTransform(FMenuBuilder & InMenuBuilder,FPCGAttributePropertySelectorDetails * InDetailsObject)
```

AST · строки 124–136

```
126 Вызывает InMenuBuilder.AddSubMenu( LOCTEXT("Transform", "Transform"), FText{}, FNewMenuDelegate::CreateLambda([InDetailsObject](FMenuBuilder& InSubMenuBuilder) { BuildSubMenuSectionForExtractor(InSubMenuBuilder, InDetailsObject, PCGAttributeExtractorConstants::TransformLocation); BuildSubMenuSectionForExtractor(InSubMenuBuilder, InDetailsObject, PCGAttributeExtractorConstants::TransformRotation); BuildSubMenuSectionForExtractor(InSubMenuBuilder, InDetailsObject, PCGAttributeExtractorConstants::TransformScale); }))
```

<a id="sym-583282"></a>

## PCGAttributePropertySelectorDetails::BuildSubMenuSectionTransform::__anon7f0f83390302

Plugins/PCG/Source/PCGEditor/Private/Details/PCGAttributePropertySelectorDetails.cpp, строка 130 · function

```
PCGAttributePropertySelectorDetails::BuildSubMenuSectionTransform::__anon7f0f83390302(FMenuBuilder& InSubMenuBuilder)
```

Лямбда AST · строки 130–135

```
129 Захват лямбды — [InDetailsObject]
132 Вызывает BuildSubMenuSectionForExtractor(InSubMenuBuilder, InDetailsObject, PCGAttributeExtractorConstants::TransformLocation)
133 Вызывает BuildSubMenuSectionForExtractor(InSubMenuBuilder, InDetailsObject, PCGAttributeExtractorConstants::TransformRotation)
134 Вызывает BuildSubMenuSectionForExtractor(InSubMenuBuilder, InDetailsObject, PCGAttributeExtractorConstants::TransformScale)
```

<a id="sym-583283"></a>

## PCGAttributePropertySelectorDetails::BuildSubMenuSectionString

Plugins/PCG/Source/PCGEditor/Private/Details/PCGAttributePropertySelectorDetails.cpp, строка 138 · function

```
void PCGAttributePropertySelectorDetails::BuildSubMenuSectionString(FMenuBuilder & InMenuBuilder,FPCGAttributePropertySelectorDetails * InDetailsObject)
```

AST · строки 138–149

```
140 Вызывает InMenuBuilder.AddSubMenu( LOCTEXT("String", "String"), FText{}, FNewMenuDelegate::CreateLambda([InDetailsObject](FMenuBuilder& InSubMenuBuilder) { static const FText TooltipComponents = LOCTEXT("TooltipString", "Length of any string-based attribute."); BuildSubMenuSectionForExtractor(InSubMenuBuilder, InDetailsObject, PCGAttributeExtractorConstants::StringLength, TooltipComponents); }))
```

<a id="sym-583284"></a>

## PCGAttributePropertySelectorDetails::BuildSubMenuSectionString::__anon7f0f83390402

Plugins/PCG/Source/PCGEditor/Private/Details/PCGAttributePropertySelectorDetails.cpp, строка 144 · function

```
PCGAttributePropertySelectorDetails::BuildSubMenuSectionString::__anon7f0f83390402(FMenuBuilder& InSubMenuBuilder)
```

Лямбда AST · строки 144–148

```
143 Захват лямбды — [InDetailsObject]
145 Объявляет — static const FText TooltipComponents = LOCTEXT("TooltipString", "Length of any string-based attribute.");
147 Вызывает BuildSubMenuSectionForExtractor(InSubMenuBuilder, InDetailsObject, PCGAttributeExtractorConstants::StringLength, TooltipComponents)
```

<a id="sym-583285"></a>

## PCGAttributePropertySelectorDetails::SetValue

Plugins/PCG/Source/PCGEditor/Private/Details/PCGAttributePropertySelectorDetails.cpp, строка 153 · function

```
void PCGAttributePropertySelectorDetails::SetValue(const FPCGAttributePropertySelector * InSelector,TSharedPtr<IPropertyHandle> & InPropertyHandle,T && InValue,Func InCallback)
```

AST · строки 153–177

```
155 Если (!InSelector)
157   Завершает вызов без значения
160 Объявляет — FPCGAttributePropertySelector TempSelector = *InSelector;
162 Если (InCallback(&TempSelector, std::forward<T>(InValue)))
165   Объявляет — FString SelectorAsText{};
166   Вызывает FPCGAttributePropertySelector::StaticStruct()->ExportText(SelectorAsText, &TempSelector, /*Defaults=*/nullptr, nullptr, PPF_None, /*ExportRootScope=*/nullptr)
167   Если (!SelectorAsText.IsEmpty())
169     Объявляет — FScopedTransaction Transaction(SetAttributePropertyNameTransaction);
171     Цикл — for (uint32 i = 0; i < InPropertyHandle->GetNumOuterObjects(); ++i)
173       Вызывает InPropertyHandle->SetPerObjectValue(i, SelectorAsText)
```

<a id="sym-583286"></a>

## FPCGAttributePropertySelectorDetails::CustomizeHeader

Plugins/PCG/Source/PCGEditor/Private/Details/PCGAttributePropertySelectorDetails.cpp, строка 180 · function

```
void FPCGAttributePropertySelectorDetails::CustomizeHeader(TSharedRef<IPropertyHandle> InPropertyHandle,FDetailWidgetRow & HeaderRow,IPropertyTypeCustomizationUtils & CustomizationUtils)
```

AST · строки 180–232

```
182 Записывает в PropertyHandle значение InPropertyHandle
183 Вызывает check(PropertyHandle.IsValid())
185 Объявляет — static FText TooltipText = LOCTEXT("TooltipText", "Enter the name of the attribute. You can prefix it by '$' to get a property. Red text means that your attribute or property is invalid.\n" "You can also postfix with `.` to extract values. For example, $Position.X will extract the X component of the position. They can also be chained. You can see the list under the '+'.");
188 Объявляет — auto Validation = [this]() -> FSlateColor { const TTuple<FPropertyAccess::Result, const FPCGAttributePropertySelector*> Result = GetStruct(); return (Result.Get<0>() == FPropertyAccess::Success && Result.Get<1>() && !Result.Get<1>()->IsValid()) ? FStyleColors::AccentRed : FSlateColor::UseForeground(); };
194 Объявляет — TSharedRef<SWidget> PropertyNameWidget = PropertyHandle->CreatePropertyNameWidget();
195 Вызывает PropertyNameWidget->SetEnabled(TAttribute<bool>(this, &FPCGAttributePropertySelectorDetails::IsEnabled))
197 Операция — HeaderRow .NameContent() [ PropertyNameWidget ] .ValueContent() .MinDesiredWidth(350.0f) [ SNew(SHorizontalBox) .IsEnabled_Raw(this, &FPCGAttributePropertySelectorDetails::IsEnabled) + SHorizontalBox::Slot() [ SNew(SEditableTextBox) .Text(this, &FPCGAttributePropertySelectorDetails::GetText) .ToolTipText(TooltipText) .OnTextCommitted(this, &FPCGAttributePropertySelectorDetails::SetText) .Font(IDetailLayoutBuilder::GetDetailFont()) .ForegroundColor_Lambda(Validation) ] + SHorizontalBox::Slot() .MaxWidth(20.0f) [ SNew(SComboButton) .ButtonStyle(FAppStyle::Get(), "SimpleButton") .Visibility_Raw(this, &FPCGAttributePropertySelectorDetails::ExtraMenuVisibility) .OnGetMenuContent(this, &FPCGAttributePropertySelectorDetails::GenerateExtraMenu) .HasDownArrow(false) .ButtonContent() [ SNew(SImage) .ColorAndOpacity(FSlateColor::UseForeground()) .Image(FAppStyle::Get().GetBrush("Icons.PlusCircle")) ] ] ]
```

<a id="sym-583287"></a>

## FPCGAttributePropertySelectorDetails::CustomizeHeader::__anon7f0f83390502

Plugins/PCG/Source/PCGEditor/Private/Details/PCGAttributePropertySelectorDetails.cpp, строка 189 · function

```
FSlateColor FPCGAttributePropertySelectorDetails::CustomizeHeader::__anon7f0f83390502()
```

Лямбда AST · строки 189–192

```
188 Захват лямбды — [this]
190 Объявляет — const TTuple<FPropertyAccess::Result, const FPCGAttributePropertySelector*> Result = GetStruct();
191 Возвращает (Result.Get<0>() == FPropertyAccess::Success && Result.Get<1>() && !Result.Get<1>()->IsValid()) ? FStyleColors::AccentRed : FSlateColor::UseForeground()
```

<a id="sym-583288"></a>

## FPCGAttributePropertySelectorDetails::ExtraMenuVisibility

Plugins/PCG/Source/PCGEditor/Private/Details/PCGAttributePropertySelectorDetails.cpp, строка 234 · function

```
EVisibility FPCGAttributePropertySelectorDetails::ExtraMenuVisibility() const
```

AST · строки 234–245

```
236 Объявляет — FStructProperty* StructProperty = CastFieldChecked<FStructProperty>(PropertyHandle->GetProperty());
238 Объявляет — const bool bIsVisible = StructProperty && (StructProperty->Struct == FPCGAttributePropertyInputSelector::StaticStruct() || StructProperty->Struct == FPCGAttributePropertyOutputSelector::StaticStruct() || !StructProperty->HasMetaData(PCGObjectMetadata::DiscardPropertySelection) || !StructProperty->HasMetaData(PCGObjectMetadata::DiscardExtraSelection));
244 Возвращает bIsVisible ? EVisibility::Visible : EVisibility::Hidden
```

<a id="sym-583289"></a>

## FPCGAttributePropertySelectorDetails::IsEnabled

Plugins/PCG/Source/PCGEditor/Private/Details/PCGAttributePropertySelectorDetails.cpp, строка 247 · function

```
bool FPCGAttributePropertySelectorDetails::IsEnabled() const
```

AST · строки 247–266

```
249 Если (!PropertyHandle->IsEditable())
251   Возвращает false
254 Объявляет — FStructProperty* StructProperty = CastFieldChecked<FStructProperty>(PropertyHandle->GetProperty());
255 Объявляет — TArray<UObject*> Outers;
256 Вызывает PropertyHandle->GetOuterObjects(Outers)
257 Перебор — for (const UObject* Outer : Outers)
259   Если (Outer && !Outer->CanEditChange(StructProperty))
261     Возвращает false
265 Возвращает true
```

<a id="sym-583290"></a>

## FPCGAttributePropertySelectorDetails::GenerateExtraMenu

Plugins/PCG/Source/PCGEditor/Private/Details/PCGAttributePropertySelectorDetails.cpp, строка 268 · function

```
TSharedRef<SWidget> FPCGAttributePropertySelectorDetails::GenerateExtraMenu()
```

AST · строки 268–384

```
271 Вызывает FSlateApplication::Get().ClearKeyboardFocus(EFocusCause::Cleared)
273 Объявляет — FMenuBuilder MenuBuilder(true, nullptr);
275 Объявляет — FStructProperty* StructProperty = CastFieldChecked<FStructProperty>(PropertyHandle->GetProperty());
276 Объявляет — const bool bIsInput = StructProperty->Struct->IsChildOf<FPCGAttributePropertyInputSelector>();
280 Если (GetStruct().Get<0>() == FPropertyAccess::Success)
282   Вызывает MenuBuilder.AddSubMenu( LOCTEXT("AddAnExtractor", "Add an extractor"), LOCTEXT("AddAnExtractorTooltip", "List of all the extractor to add to the current attribute."), FNewMenuDelegate::CreateLambda([this, bIsInput](FMenuBuilder& InSubMenuBuilder) { PCGAttributePropertySelectorDetails::BuildSubMenuSectionVector(InSubMenuBuilder, this, bIsInput); PCGAttributePropertySelectorDetails::BuildSubMenuSectionRotator(InSubMenuBuilder, this, bIsInput); PCGAttributePropertySelectorDetails::BuildSubMenuSectionTransform(InSubMenuBuilder, this); PCGAttributePropertySelectorDetails::BuildSubMenuSectionString(InSubMenuBuilder, this); }))
294 Вызывает MenuBuilder.BeginSection("Attributes", LOCTEXT("AttributesHeader", "Attributes"))
296 Если (StructProperty->Struct == FPCGAttributePropertyInputSelector::StaticStruct())
298   Вызывает MenuBuilder.AddMenuEntry( LOCTEXT("LastAttributeHeader", "Last Attribute"), LOCTEXT("LastAttributeTooltip", "Refer to the last modified attribute. You can check it in the input inspection data."), FSlateIcon(), FExecuteAction::CreateSP(this, &FPCGAttributePropertySelectorDetails::SetAttributeName, PCGMetadataAttributeConstants::LastAttributeName), NAME_None, EUserInterfaceActionType::Button )
308 Если (StructProperty->Struct == FPCGAttributePropertyOutputSelector::StaticStruct())
310   Вызывает MenuBuilder.AddMenuEntry( LOCTEXT("SourceAttributeHeader", "Source Attribute"), LOCTEXT("SourceAttributeTooltip", "Refer to the same attribute that will be used as input."), FSlateIcon(), FExecuteAction::CreateSP(this, &FPCGAttributePropertySelectorDetails::SetAttributeName, PCGMetadataAttributeConstants::SourceAttributeName), NAME_None, EUserInterfaceActionType::Button )
320 Вызывает MenuBuilder.EndSection()
322 Если (!StructProperty->HasMetaData(PCGObjectMetadata::DiscardPropertySelection))
324   Вызывает MenuBuilder.BeginSection(TEXT("Properties"), LOCTEXT("PropertiesHeader", "Properties"))
326   Объявляет — TWeakPtr<FPCGAttributePropertySelectorDetails> ThisWeak = StaticCastWeakPtr<FPCGAttributePropertySelectorDetails>(AsWeak());
328   Объявляет — auto BuildMenu = [ThisWeak, bIsInput](const FPCGAttributeSelectorMenu& InSelectorMenu, FMenuBuilder& MenuBuilder, auto RecurseCallback) -> void { for (const FPCGAttributeSelectorMenu& SubMenu : InSelectorMenu.SubMenus) { MenuBuilder.AddSubMenu(SubMenu.Label, SubMenu.Tooltip, FNewMenuDelegate::CreateLambda([SubMenu, RecurseCallback](FMenuBuilder& InSubMenuBuilder) -> void { RecurseCallback(SubMenu, InSubMenuBuilder, RecurseCallback); })); } for (const FPCGAttributeSelectorMenuEntry& MenuEntry : InSelectorMenu.Entries) { if (!bIsInput && MenuEntry.bReadOnly) { continue; } auto SetSelector = [ThisWeak, Selector = MenuEntry.Selector]() { if (FPCGAttributePropertySelectorDetails* This = ThisWeak.Pin().Get()) { This->SetSelector(Selector); } }; MenuBuilder.AddMenuEntry( MenuEntry.Label, MenuEntry.Tooltip, FSlateIcon(), FExecuteAction::CreateLambda(std::move(SetSelector)), NAME_None, EUserInterfaceActionType::Button ); } };
366   Вызывает FPCGModule::GetConstAttributeAccessorFactory().ForEachSelectorMenu([&BuildMenu, &MenuBuilder](const FPCGAttributeSelectorMenu& InSelectorMenu) -> void { BuildMenu(InSelectorMenu, MenuBuilder, BuildMenu); })
371   Вызывает MenuBuilder.EndSection()
374 Если (!StructProperty->HasMetaData(PCGObjectMetadata::DiscardExtraSelection))
376   Вызывает MenuBuilder.BeginSection(TEXT("OtherProperties"), LOCTEXT("OtherPropertiesHeader", "Other Properties"))
378   Вызывает PCGAttributePropertySelectorDetails::BuildMenuSectionFromEnum<EPCGExtraProperties>(MenuBuilder, this, &FPCGAttributePropertySelectorDetails::SetExtraProperty, bIsInput)
380   Вызывает MenuBuilder.EndSection()
383 Возвращает MenuBuilder.MakeWidget()
```

<a id="sym-583291"></a>

## FPCGAttributePropertySelectorDetails::GenerateExtraMenu::__anon7f0f83390602

Plugins/PCG/Source/PCGEditor/Private/Details/PCGAttributePropertySelectorDetails.cpp, строка 286 · function

```
FPCGAttributePropertySelectorDetails::GenerateExtraMenu::__anon7f0f83390602(FMenuBuilder& InSubMenuBuilder)
```

Лямбда AST · строки 286–291

```
285 Захват лямбды — [this, bIsInput]
287 Вызывает PCGAttributePropertySelectorDetails::BuildSubMenuSectionVector(InSubMenuBuilder, this, bIsInput)
288 Вызывает PCGAttributePropertySelectorDetails::BuildSubMenuSectionRotator(InSubMenuBuilder, this, bIsInput)
289 Вызывает PCGAttributePropertySelectorDetails::BuildSubMenuSectionTransform(InSubMenuBuilder, this)
290 Вызывает PCGAttributePropertySelectorDetails::BuildSubMenuSectionString(InSubMenuBuilder, this)
```

<a id="sym-583292"></a>

## FPCGAttributePropertySelectorDetails::GenerateExtraMenu::__anon7f0f83390702

Plugins/PCG/Source/PCGEditor/Private/Details/PCGAttributePropertySelectorDetails.cpp, строка 329 · function

```
void FPCGAttributePropertySelectorDetails::GenerateExtraMenu::__anon7f0f83390702(const FPCGAttributeSelectorMenu& InSelectorMenu, FMenuBuilder& MenuBuilder, auto RecurseCallback)
```

Лямбда AST · строки 329–364

```
328 Захват лямбды — [ThisWeak, bIsInput]
330 Перебор — for (const FPCGAttributeSelectorMenu& SubMenu : InSelectorMenu.SubMenus)
332   Вызывает MenuBuilder.AddSubMenu(SubMenu.Label, SubMenu.Tooltip, FNewMenuDelegate::CreateLambda([SubMenu, RecurseCallback](FMenuBuilder& InSubMenuBuilder) -> void { RecurseCallback(SubMenu, InSubMenuBuilder, RecurseCallback); }))
340 Перебор — for (const FPCGAttributeSelectorMenuEntry& MenuEntry : InSelectorMenu.Entries)
342   Если (!bIsInput && MenuEntry.bReadOnly)
344     Переходит к следующей итерации — continue;
347   Объявляет — auto SetSelector = [ThisWeak, Selector = MenuEntry.Selector]() { if (FPCGAttributePropertySelectorDetails* This = ThisWeak.Pin().Get()) { This->SetSelector(Selector); } };
355   Вызывает MenuBuilder.AddMenuEntry( MenuEntry.Label, MenuEntry.Tooltip, FSlateIcon(), FExecuteAction::CreateLambda(std::move(SetSelector)), NAME_None, EUserInterfaceActionType::Button )
```

<a id="sym-583293"></a>

## FPCGAttributePropertySelectorDetails::GenerateExtraMenu::__anon7f0f83390702::__anon7f0f83390802

Plugins/PCG/Source/PCGEditor/Private/Details/PCGAttributePropertySelectorDetails.cpp, строка 335 · function

```
void FPCGAttributePropertySelectorDetails::GenerateExtraMenu::__anon7f0f83390702::__anon7f0f83390802(FMenuBuilder& InSubMenuBuilder)
```

Лямбда AST · строки 335–337

```
334 Захват лямбды — [SubMenu, RecurseCallback]
336 Вызывает RecurseCallback(SubMenu, InSubMenuBuilder, RecurseCallback)
```

<a id="sym-583294"></a>

## FPCGAttributePropertySelectorDetails::GenerateExtraMenu::__anon7f0f83390702::__anon7f0f83390902

Plugins/PCG/Source/PCGEditor/Private/Details/PCGAttributePropertySelectorDetails.cpp, строка 348 · function

```
FPCGAttributePropertySelectorDetails::GenerateExtraMenu::__anon7f0f83390702::__anon7f0f83390902()
```

Лямбда AST · строки 348–353

```
347 Захват лямбды — [ThisWeak, Selector = MenuEntry.Selector]
349 Если (FPCGAttributePropertySelectorDetails* This = ThisWeak.Pin().Get())
351   Вызывает This->SetSelector(Selector)
```

<a id="sym-583295"></a>

## FPCGAttributePropertySelectorDetails::GenerateExtraMenu::__anon7f0f83390a02

Plugins/PCG/Source/PCGEditor/Private/Details/PCGAttributePropertySelectorDetails.cpp, строка 367 · function

```
void FPCGAttributePropertySelectorDetails::GenerateExtraMenu::__anon7f0f83390a02(const FPCGAttributeSelectorMenu& InSelectorMenu)
```

Лямбда AST · строки 367–369

```
366 Захват лямбды — [&BuildMenu, &MenuBuilder]
368 Вызывает BuildMenu(InSelectorMenu, MenuBuilder, BuildMenu)
```

<a id="sym-583296"></a>

## FPCGAttributePropertySelectorDetails::GetStruct

Plugins/PCG/Source/PCGEditor/Private/Details/PCGAttributePropertySelectorDetails.cpp, строка 386 · function

```
TTuple<FPropertyAccess::Result,const FPCGAttributePropertySelector * > FPCGAttributePropertySelectorDetails::GetStruct() const
```

AST · строки 386–410

```
388 Объявляет — void* Data = nullptr;
389 Объявляет — const FPropertyAccess::Result Result = PropertyHandle->GetValueData(Data);
390 Объявляет — const FPCGAttributePropertySelector* OutStruct = nullptr;
392 Выбор ветви — switch (Result)
394   Ветка FPropertyAccess::MultipleValues
396     Объявляет — TArray<void*> RawData;
397     Вызывает PropertyHandle->AccessRawData(RawData)
398     Записывает в OutStruct значение !RawData.IsEmpty() ? static_cast<const FPCGAttributePropertySelector*>(RawData[0]) : nullptr
400     Выходит из ближайшего цикла или switch — break;
401   Ветка FPropertyAccess::Success
402     Записывает в OutStruct значение static_cast<const FPCGAttributePropertySelector*>(Data)
403     Выходит из ближайшего цикла или switch — break;
404   Ветка FPropertyAccess::Fail
405   Ветка default
406     Выходит из ближайшего цикла или switch — break;
409 Возвращает {Result, OutStruct}
```

<a id="sym-583297"></a>

## FPCGAttributePropertySelectorDetails::GetText

Plugins/PCG/Source/PCGEditor/Private/Details/PCGAttributePropertySelectorDetails.cpp, строка 412 · function

```
FText FPCGAttributePropertySelectorDetails::GetText() const
```

AST · строки 412–427

```
414 Объявляет — TTuple<FPropertyAccess::Result, const FPCGAttributePropertySelector*> Result = GetStruct();
416 Выбор ветви — switch (Result.Get<0>())
418   Ветка FPropertyAccess::MultipleValues
419     Возвращает LOCTEXT("MultipleValues", "Multiple Values")
420   Ветка FPropertyAccess::Success
421     Вызывает check(Result.Get<1>())
422     Возвращает Result.Get<1>()->GetDisplayText()
423   Ветка FPropertyAccess::Fail
424   Ветка default
425     Возвращает FText{}
```

<a id="sym-583298"></a>

## FPCGAttributePropertySelectorDetails::SetText

Plugins/PCG/Source/PCGEditor/Private/Details/PCGAttributePropertySelectorDetails.cpp, строка 429 · function

```
void FPCGAttributePropertySelectorDetails::SetText(const FText & NewText,ETextCommit::Type CommitInfo)
```

AST · строки 429–437

```
431 Если (CommitInfo == ETextCommit::Type::OnCleared)
433   Завершает вызов без значения
436 Вызывает PCGAttributePropertySelectorDetails::SetValue(GetStruct().Get<1>(), PropertyHandle, NewText.ToString(), [](FPCGAttributePropertySelector* InStruct, FString InValue) -> bool { return InStruct && InStruct->Update(std::move(InValue)); })
```

<a id="sym-583299"></a>

## FPCGAttributePropertySelectorDetails::SetText::__anon7f0f83390b02

Plugins/PCG/Source/PCGEditor/Private/Details/PCGAttributePropertySelectorDetails.cpp, строка 436 · function

```
bool FPCGAttributePropertySelectorDetails::SetText::__anon7f0f83390b02(FPCGAttributePropertySelector* InStruct, FString InValue)
```

Лямбда AST · строки 436–436

```
436 Захват лямбды — []
436 Возвращает InStruct && InStruct->Update(std::move(InValue))
```

<a id="sym-583300"></a>

## FPCGAttributePropertySelectorDetails::SetPointProperty

Plugins/PCG/Source/PCGEditor/Private/Details/PCGAttributePropertySelectorDetails.cpp, строка 439 · function

```
void FPCGAttributePropertySelectorDetails::SetPointProperty(EPCGPointProperties EnumValue)
```

AST · строки 439–442

```
441 Вызывает PCGAttributePropertySelectorDetails::SetValue(GetStruct().Get<1>(), PropertyHandle, EnumValue, [](FPCGAttributePropertySelector* InStruct, EPCGPointProperties InValue) -> bool { return InStruct && InStruct->SetPointProperty(InValue); })
```

<a id="sym-583301"></a>

## FPCGAttributePropertySelectorDetails::SetPointProperty::__anon7f0f83390c02

Plugins/PCG/Source/PCGEditor/Private/Details/PCGAttributePropertySelectorDetails.cpp, строка 441 · function

```
bool FPCGAttributePropertySelectorDetails::SetPointProperty::__anon7f0f83390c02(FPCGAttributePropertySelector* InStruct, EPCGPointProperties InValue)
```

Лямбда AST · строки 441–441

```
441 Захват лямбды — []
441 Возвращает InStruct && InStruct->SetPointProperty(InValue)
```

<a id="sym-583302"></a>

## FPCGAttributePropertySelectorDetails::SetAttributeName

Plugins/PCG/Source/PCGEditor/Private/Details/PCGAttributePropertySelectorDetails.cpp, строка 444 · function

```
void FPCGAttributePropertySelectorDetails::SetAttributeName(FName NewName)
```

AST · строки 444–447

```
446 Вызывает PCGAttributePropertySelectorDetails::SetValue(GetStruct().Get<1>(), PropertyHandle, NewName, [](FPCGAttributePropertySelector* InStruct, FName InValue) -> bool { return InStruct && InStruct->SetAttributeName(InValue); })
```

<a id="sym-583303"></a>

## FPCGAttributePropertySelectorDetails::SetAttributeName::__anon7f0f83390d02

Plugins/PCG/Source/PCGEditor/Private/Details/PCGAttributePropertySelectorDetails.cpp, строка 446 · function

```
bool FPCGAttributePropertySelectorDetails::SetAttributeName::__anon7f0f83390d02(FPCGAttributePropertySelector* InStruct, FName InValue)
```

Лямбда AST · строки 446–446

```
446 Захват лямбды — []
446 Возвращает InStruct && InStruct->SetAttributeName(InValue)
```

<a id="sym-583304"></a>

## FPCGAttributePropertySelectorDetails::SetExtraProperty

Plugins/PCG/Source/PCGEditor/Private/Details/PCGAttributePropertySelectorDetails.cpp, строка 449 · function

```
void FPCGAttributePropertySelectorDetails::SetExtraProperty(EPCGExtraProperties EnumValue)
```

AST · строки 449–466

```
451 Объявляет — const UEnum* EnumPtr = StaticEnum<EPCGExtraProperties>();
452 Объявляет — const int32 EnumIndex = EnumPtr ? EnumPtr->GetIndexByValue(static_cast<int64>(EnumValue)) : INDEX_NONE;
453 Объявляет — const FName DomainName = EnumPtr ? FName(EnumPtr->GetMetaData(*PCGObjectMetadata::EnumMetadataDomain.ToString(), EnumIndex)) : FName(NAME_None);
455 Вызывает PCGAttributePropertySelectorDetails::SetValue(GetStruct().Get<1>(), PropertyHandle, EnumValue, [DomainName](FPCGAttributePropertySelector* InStruct, EPCGExtraProperties InValue) -> bool { if (!InStruct) { return false; } bool bHasChanged = InStruct->SetExtraProperty(InValue); bHasChanged |= InStruct->SetDomainName(DomainName); return bHasChanged; })
```

<a id="sym-583305"></a>

## FPCGAttributePropertySelectorDetails::SetExtraProperty::__anon7f0f83390e02

Plugins/PCG/Source/PCGEditor/Private/Details/PCGAttributePropertySelectorDetails.cpp, строка 456 · function

```
bool FPCGAttributePropertySelectorDetails::SetExtraProperty::__anon7f0f83390e02(FPCGAttributePropertySelector* InStruct, EPCGExtraProperties InValue)
```

Лямбда AST · строки 456–465

```
455 Захват лямбды — [DomainName]
457 Если (!InStruct)
459   Возвращает false
462 Объявляет — bool bHasChanged = InStruct->SetExtraProperty(InValue);
463 Обновляет bHasChanged операцией |= с InStruct->SetDomainName(DomainName)
464 Возвращает bHasChanged
```

<a id="sym-583306"></a>

## FPCGAttributePropertySelectorDetails::SetSelector

Plugins/PCG/Source/PCGEditor/Private/Details/PCGAttributePropertySelectorDetails.cpp, строка 468 · function

```
void FPCGAttributePropertySelectorDetails::SetSelector(FPCGAttributePropertySelector InSelector)
```

AST · строки 468–485

```
470 Вызывает PCGAttributePropertySelectorDetails::SetValue(GetStruct().Get<1>(), PropertyHandle, InSelector, [](FPCGAttributePropertySelector* InStruct, FPCGAttributePropertySelector InValue) -> bool { if (!InStruct) { return false; } const bool bIsDifferent = *InStruct != InValue; if (bIsDifferent) { *InStruct = InValue; } return bIsDifferent; })
```

<a id="sym-583307"></a>

## FPCGAttributePropertySelectorDetails::SetSelector::__anon7f0f83390f02

Plugins/PCG/Source/PCGEditor/Private/Details/PCGAttributePropertySelectorDetails.cpp, строка 471 · function

```
bool FPCGAttributePropertySelectorDetails::SetSelector::__anon7f0f83390f02(FPCGAttributePropertySelector* InStruct, FPCGAttributePropertySelector InValue)
```

Лямбда AST · строки 471–484

```
470 Захват лямбды — []
472 Если (!InStruct)
474   Возвращает false
477 Объявляет — const bool bIsDifferent = *InStruct != InValue;
478 Если (bIsDifferent)
480   Записывает в *InStruct значение InValue
483 Возвращает bIsDifferent
```

<a id="sym-583308"></a>

## FPCGAttributePropertySelectorDetails::AddExtractor

Plugins/PCG/Source/PCGEditor/Private/Details/PCGAttributePropertySelectorDetails.cpp, строка 487 · function

```
void FPCGAttributePropertySelectorDetails::AddExtractor(FName InExtractor)
```

AST · строки 487–499

```
489 Вызывает PCGAttributePropertySelectorDetails::SetValue(GetStruct().Get<1>(), PropertyHandle, InExtractor, [](FPCGAttributePropertySelector* InStruct, FName InValue) -> bool { if (!InStruct) { return false; } InStruct->GetExtraNamesMutable().Add(InValue.ToString()); return true; })
```

<a id="sym-583309"></a>

## FPCGAttributePropertySelectorDetails::AddExtractor::__anon7f0f83391002

Plugins/PCG/Source/PCGEditor/Private/Details/PCGAttributePropertySelectorDetails.cpp, строка 490 · function

```
bool FPCGAttributePropertySelectorDetails::AddExtractor::__anon7f0f83391002(FPCGAttributePropertySelector* InStruct, FName InValue)
```

Лямбда AST · строки 490–498

```
489 Захват лямбды — []
491 Если (!InStruct)
493   Возвращает false
496 Вызывает InStruct->GetExtraNamesMutable().Add(InValue.ToString())
497 Возвращает true
```

<a id="sym-583310"></a>

## FPCGBlueprintSettingsDetails::MakeInstance

Plugins/PCG/Source/PCGEditor/Private/Details/PCGBlueprintSettingsDetails.cpp, строка 17 · function

```
TSharedRef<IDetailCustomization> FPCGBlueprintSettingsDetails::MakeInstance()
```

AST · строки 17–20

```
19 Возвращает MakeShareable(new FPCGBlueprintSettingsDetails())
```

<a id="sym-583311"></a>

## FPCGBlueprintSettingsDetails::CustomizeDetails

Plugins/PCG/Source/PCGEditor/Private/Details/PCGBlueprintSettingsDetails.cpp, строка 22 · function

```
void FPCGBlueprintSettingsDetails::CustomizeDetails(IDetailLayoutBuilder & DetailBuilder)
```

AST · строки 22–58

```
24 Объявляет — TArray<TWeakObjectPtr<UObject>> ObjectsBeingCustomized;
25 Вызывает DetailBuilder.GetObjectsBeingCustomized(ObjectsBeingCustomized)
27 Если (ObjectsBeingCustomized.Num() != 1)
29   Завершает вызов без значения
32 Объявляет — UPCGSettingsInterface* SettingsInterface = Cast<UPCGSettingsInterface>(ObjectsBeingCustomized[0]);
34 Если (!SettingsInterface)
36   Завершает вызов без значения
39 Объявляет — UPCGBlueprintSettings* BlueprintSettings = Cast<UPCGBlueprintSettings>(SettingsInterface->GetSettings());
41 Если (!BlueprintSettings)
43   Завершает вызов без значения
48 Объявляет — UPCGBlueprintBaseElement* BlueprintElement = BlueprintSettings->GetElementObject();
49 Если (BlueprintElement)
51   Записывает в SelectedObject значение TWeakObjectPtr<UPCGBlueprintBaseElement>(BlueprintElement)
52   Вызывает AddCallInEditorMethods(DetailBuilder)
```

<a id="sym-583312"></a>

## FPCGBlueprintSettingsDetails::AddCallInEditorMethods

Plugins/PCG/Source/PCGEditor/Private/Details/PCGBlueprintSettingsDetails.cpp, строка 60 · function

```
void FPCGBlueprintSettingsDetails::AddCallInEditorMethods(IDetailLayoutBuilder & DetailBuilder)
```

AST · строки 60–178

```
62 Вызывает check(SelectedObject.IsValid())
65 Объявляет — static const FName NAME_DisplayPriority("DisplayPriority");
67 Объявляет — TArray<UFunction*, TInlineAllocator<8>> CallInEditorFunctions;
69 Цикл — for (TFieldIterator<UFunction> FunctionIter(SelectedObject->GetClass(), EFieldIteratorFlags::IncludeSuper); FunctionIter; ++FunctionIter)
71   Объявляет — UFunction* Function = *FunctionIter;
72   Если (Function->GetBoolMetaData(FBlueprintMetadata::MD_CallInEditor) && (Function->ParmsSize == 0))
74     Объявляет — const FName FunctionName = Function->GetFName();
75     Если (!CallInEditorFunctions.FindByPredicate([&FunctionName](const UFunction* Func) { return Func->GetFName() == FunctionName; }))
77       Вызывает CallInEditorFunctions.Add(*FunctionIter)
82 Если (CallInEditorFunctions.Num() > 0)
85   Вызывает CallInEditorFunctions.Sort([](UFunction& A, UFunction& B) { const int32 CategorySort = A.GetMetaData(FBlueprintMetadata::MD_FunctionCategory).Compare(B.GetMetaData(FBlueprintMetadata::MD_FunctionCategory)); if (CategorySort != 0) { return (CategorySort <= 0); } else { FString DisplayPriorityAStr = A.GetMetaData(NAME_DisplayPriority); int32 DisplayPriorityA = (DisplayPriorityAStr.IsEmpty() ? MAX_int32 : FCString::Atoi(*DisplayPriorityAStr)); if (DisplayPriorityA == 0 && !FCString::IsNumeric(*DisplayPriorityAStr)) { DisplayPriorityA = MAX_int32; } FString DisplayPriorityBStr = B.GetMetaData(NAME_DisplayPriority); int32 DisplayPriorityB = (DisplayPriorityBStr.IsEmpty() ? MAX_int32 : FCString::Atoi(*DisplayPriorityBStr)); if (DisplayPriorityB == 0 && !FCString::IsNumeric(*DisplayPriorityBStr)) { DisplayPriorityB = MAX_int32; } return (DisplayPriorityA == DisplayPriorityB) ? (A.GetName() <= B.GetName()) : (DisplayPriorityA <= DisplayPriorityB); } })
112   Операция — struct FCategoryEntry { FName CategoryName; FName RowTag; TSharedPtr<SWrapBox> WrapBox; FTextBuilder FunctionSearchText; FCategoryEntry(FName InCategoryName) : CategoryName(InCategoryName) { WrapBox = SNew(SWrapBox).UseAllottedSize(true); } }
127   Объявляет — FName ActiveCategory;
128   Объявляет — TArray<FCategoryEntry, TInlineAllocator<8>> CategoryList;
129   Перебор — for (UFunction* Function : CallInEditorFunctions)
131     Объявляет — FName FunctionCategoryName(NAME_Default);
132     Если (Function->HasMetaData(FBlueprintMetadata::MD_FunctionCategory))
134       Записывает в FunctionCategoryName значение FName(*Function->GetMetaData(FBlueprintMetadata::MD_FunctionCategory))
137     Если (FunctionCategoryName != ActiveCategory)
139       Записывает в ActiveCategory значение FunctionCategoryName
140       Вызывает CategoryList.Emplace(FunctionCategoryName)
142     Объявляет — FCategoryEntry& CategoryEntry = CategoryList.Last();
145     Объявляет — const FText ButtonCaption = FText::FromString(FName::NameToDisplayString(*Function->GetName(), false));
146     Объявляет — FText FunctionTooltip = Function->GetToolTipText();
147     Если (FunctionTooltip.IsEmpty())
149       Записывает в FunctionTooltip значение FText::FromString(Function->GetName())
152     Объявляет — TWeakObjectPtr<UFunction> WeakFunctionPtr(Function);
153     Операция — CategoryEntry.WrapBox->AddSlot() .Padding(0.0f, 0.0f, 5.0f, 3.0f) [ SNew(SButton) .Text(ButtonCaption) .OnClicked(FOnClicked::CreateSP(this, &FPCGBlueprintSettingsDetails::OnExecuteCallInEditorFunction, WeakFunctionPtr)) .ToolTipText(FunctionTooltip.IsEmptyOrWhitespace() ? LOCTEXT("CallInEditorTooltip", "Call an event on the selected object(s)") : FunctionTooltip) ]
162     Записывает в CategoryEntry.RowTag значение Function->GetFName()
163     Вызывает CategoryEntry.FunctionSearchText.AppendLine(ButtonCaption)
164     Вызывает CategoryEntry.FunctionSearchText.AppendLine(FunctionTooltip)
168   Перебор — for (FCategoryEntry& CategoryEntry : CategoryList)
170     Объявляет — IDetailCategoryBuilder& CategoryBuilder = DetailBuilder.EditCategory(CategoryEntry.CategoryName);
171     Операция — CategoryBuilder.AddCustomRow(CategoryEntry.FunctionSearchText.ToText()) .RowTag(CategoryEntry.RowTag) [ CategoryEntry.WrapBox.ToSharedRef() ]
```

<a id="sym-583313"></a>

## FPCGBlueprintSettingsDetails::AddCallInEditorMethods::__anon85ca0b450102

Plugins/PCG/Source/PCGEditor/Private/Details/PCGBlueprintSettingsDetails.cpp, строка 75 · function

```
FPCGBlueprintSettingsDetails::AddCallInEditorMethods::__anon85ca0b450102(const UFunction* Func)
```

Лямбда AST · строки 75–75

```
75 Захват лямбды — [&FunctionName]
75 Возвращает Func->GetFName() == FunctionName
```

<a id="sym-583314"></a>

## FPCGBlueprintSettingsDetails::AddCallInEditorMethods::__anon85ca0b450202

Plugins/PCG/Source/PCGEditor/Private/Details/PCGBlueprintSettingsDetails.cpp, строка 86 · function

```
FPCGBlueprintSettingsDetails::AddCallInEditorMethods::__anon85ca0b450202(UFunction& A, UFunction& B)
```

Лямбда AST · строки 86–110

```
85 Захват лямбды — []
87 Объявляет — const int32 CategorySort = A.GetMetaData(FBlueprintMetadata::MD_FunctionCategory).Compare(B.GetMetaData(FBlueprintMetadata::MD_FunctionCategory));
88 Если (CategorySort != 0)
90   Возвращает (CategorySort <= 0)
92 Иначе
94   Объявляет — FString DisplayPriorityAStr = A.GetMetaData(NAME_DisplayPriority);
95   Объявляет — int32 DisplayPriorityA = (DisplayPriorityAStr.IsEmpty() ? MAX_int32 : FCString::Atoi(*DisplayPriorityAStr));
96   Если (DisplayPriorityA == 0 && !FCString::IsNumeric(*DisplayPriorityAStr))
98     Записывает в DisplayPriorityA значение MAX_int32
101   Объявляет — FString DisplayPriorityBStr = B.GetMetaData(NAME_DisplayPriority);
102   Объявляет — int32 DisplayPriorityB = (DisplayPriorityBStr.IsEmpty() ? MAX_int32 : FCString::Atoi(*DisplayPriorityBStr));
103   Если (DisplayPriorityB == 0 && !FCString::IsNumeric(*DisplayPriorityBStr))
105     Записывает в DisplayPriorityB значение MAX_int32
108   Возвращает (DisplayPriorityA == DisplayPriorityB) ? (A.GetName() <= B.GetName()) : (DisplayPriorityA <= DisplayPriorityB)
```

<a id="sym-583315"></a>

## FPCGBlueprintSettingsDetails::AddCallInEditorMethods::FCategoryEntry::FCategoryEntry

Plugins/PCG/Source/PCGEditor/Private/Details/PCGBlueprintSettingsDetails.cpp, строка 119 · function

```
FPCGBlueprintSettingsDetails::AddCallInEditorMethods::FCategoryEntry::FCategoryEntry(FName InCategoryName)
```

AST · строки 119–123

```
120 Инициализирует — : CategoryName(InCategoryName)
122 Записывает в WrapBox значение SNew(SWrapBox).UseAllottedSize(true)
```

<a id="sym-583316"></a>

## FPCGBlueprintSettingsDetails::OnExecuteCallInEditorFunction

Plugins/PCG/Source/PCGEditor/Private/Details/PCGBlueprintSettingsDetails.cpp, строка 180 · function

```
FReply FPCGBlueprintSettingsDetails::OnExecuteCallInEditorFunction(TWeakObjectPtr<UFunction> WeakFunctionPtr)
```

AST · строки 180–195

```
182 Если (UFunction* Function = WeakFunctionPtr.Get())
185   Объявляет — FScopedTransaction Transaction(LOCTEXT("ExecuteCallInEditorMethod", "Call In Editor Action"));
187   Объявляет — FEditorScriptExecutionGuard ScriptGuard;
188   Если (UObject* Object = SelectedObject.Get())
190     Вызывает Object->ProcessEvent(Function, nullptr)
194 Возвращает FReply::Handled()
```

<a id="sym-583317"></a>

## FPCGComponentDetails::GatherExecutionSourcesFromSelection

Plugins/PCG/Source/PCGEditor/Private/Details/PCGComponentDetails.cpp, строка 18 · function

```
TArray<TWeakInterfacePtr<IPCGGraphExecutionSource>> FPCGComponentDetails::GatherExecutionSourcesFromSelection(const TArray<TWeakObjectPtr<UObject>> & InObjectSelected) const
```

AST · строки 18–30

```
20 Объявляет — TArray<TWeakInterfacePtr<IPCGGraphExecutionSource>> ExecutionSources;
21 Перебор — for (const TWeakObjectPtr<UObject>& Object : InObjectSelected)
23   Если (IPCGGraphExecutionSource* ExecutionSource = Cast<IPCGGraphExecutionSource>(Object.Get()))
25     Вызывает ExecutionSources.Add(ExecutionSource)
29 Возвращает ExecutionSources
```

<a id="sym-583318"></a>

## FPCGComponentDetails::MakeInstance

Plugins/PCG/Source/PCGEditor/Private/Details/PCGComponentDetails.cpp, строка 32 · function

```
TSharedRef<IDetailCustomization> FPCGComponentDetails::MakeInstance()
```

AST · строки 32–35

```
34 Возвращает MakeShareable(new FPCGComponentDetails())
```

<a id="sym-583319"></a>

## FPCGComponentDetails::CustomizeDetails

Plugins/PCG/Source/PCGEditor/Private/Details/PCGComponentDetails.cpp, строка 37 · function

```
void FPCGComponentDetails::CustomizeDetails(IDetailLayoutBuilder & DetailBuilder)
```

AST · строки 37–95

```
39 Объявляет — const FName PCGCategoryName("PCG");
40 Объявляет — IDetailCategoryBuilder& PCGCategory = DetailBuilder.EditCategory(PCGCategoryName);
42 Объявляет — TArray<TWeakObjectPtr<UObject>> ObjectsBeingCustomized;
43 Вызывает DetailBuilder.GetObjectsBeingCustomized(ObjectsBeingCustomized)
45 Объявляет — TArray<TWeakInterfacePtr<IPCGGraphExecutionSource>> ExecutionSources = GatherExecutionSourcesFromSelection(ObjectsBeingCustomized);
47 Если (AddDefaultProperties())
49   Объявляет — TArray<TSharedRef<IPropertyHandle>> AllProperties;
50   Объявляет — bool bSimpleProperties = true;
51   Объявляет — bool bAdvancedProperties = false;
53   Вызывает PCGCategory.GetDefaultProperties(AllProperties, bSimpleProperties, bAdvancedProperties)
55   Перебор — for (TSharedRef<IPropertyHandle>& Property : AllProperties)
57     Вызывает PCGCategory.AddProperty(Property)
61 Перебор — for (TWeakInterfacePtr<IPCGGraphExecutionSource>& ExecutionSource : ExecutionSources)
63   Если (UPCGComponent* Component = Cast<UPCGComponent>(ExecutionSource.Get()))
65     Объявляет — AActor* ComponentOwner = Component->GetOwner();
66     Если (!ComponentOwner || (ComponentOwner->IsInLevelInstance() && !ComponentOwner->IsInEditLevelInstance()))
69       Завершает вызов без значения
75 Если (Algo::NoneOf(ObjectsBeingCustomized, [](const TWeakObjectPtr<UObject>& Object) { return !Object.IsValid() || Object.Get()->IsA<UPCGComponent>(); }))
77   Объявляет — TArray<UObject*> Objects;
78   Вызывает Objects.Reserve(ExecutionSources.Num())
79   Вызывает Algo::Transform(ExecutionSources, Objects, [](const TWeakInterfacePtr<IPCGGraphExecutionSource>& ExecutionSource) -> UObject* { return ExecutionSource.IsValid() ? CastChecked<UObject>(ExecutionSource.Get()->GetExecutionState().GetGraphInstance(), ECastCheckedType::NullAllowed) : nullptr; })
83   Вызывает PCGCategory.AddExternalObjectProperty(Objects, TEXT("Graph"))
84   Вызывает PCGCategory.AddExternalObjectProperty(Objects, TEXT("ParametersOverrides"))
87 Объявляет — FDetailWidgetRow& NewRow = PCGCategory.AddCustomRow(FText::GetEmpty()).RowTag("PCG_Component_Actions");
89 Операция — NewRow.ValueContent() .MaxDesiredWidth(120.f) [ SNew(SPCGExecutionSourceActionWidget) .ExecutionSources(ExecutionSources) ]
```

<a id="sym-583320"></a>

## FPCGComponentDetails::CustomizeDetails::__anonddb963b20102

Plugins/PCG/Source/PCGEditor/Private/Details/PCGComponentDetails.cpp, строка 75 · function

```
FPCGComponentDetails::CustomizeDetails::__anonddb963b20102(const TWeakObjectPtr<UObject>& Object)
```

Лямбда AST · строки 75–75

```
75 Захват лямбды — []
75 Возвращает !Object.IsValid() || Object.Get()->IsA<UPCGComponent>()
```

<a id="sym-583321"></a>

## FPCGComponentDetails::CustomizeDetails::__anonddb963b20202

Plugins/PCG/Source/PCGEditor/Private/Details/PCGComponentDetails.cpp, строка 80 · function

```
UObject * FPCGComponentDetails::CustomizeDetails::__anonddb963b20202(const TWeakInterfacePtr<IPCGGraphExecutionSource>& ExecutionSource)
```

Лямбда AST · строки 80–82

```
79 Захват лямбды — []
81 Возвращает ExecutionSource.IsValid() ? CastChecked<UObject>(ExecutionSource.Get()->GetExecutionState().GetGraphInstance(), ECastCheckedType::NullAllowed) : nullptr
```

<a id="sym-583322"></a>

## FPCGComputeSourceDetails::FPCGComputeSourceDetails

Plugins/PCG/Source/PCGEditor/Private/Details/PCGComputeSourceDetails.cpp, строка 19 · function

```
FPCGComputeSourceDetails::FPCGComputeSourceDetails()
```

AST · строки 19–21

```
20 Инициализирует — : SyntaxHighlighter(FPCGHLSLSyntaxHighlighter::Create())
21 Пустое тело функции.
```

<a id="sym-583323"></a>

## FPCGComputeSourceDetails::MakeInstance

Plugins/PCG/Source/PCGEditor/Private/Details/PCGComputeSourceDetails.cpp, строка 23 · function

```
TSharedRef<IDetailCustomization> FPCGComputeSourceDetails::MakeInstance()
```

AST · строки 23–26

```
25 Возвращает MakeShared<FPCGComputeSourceDetails>()
```

<a id="sym-583324"></a>

## FPCGComputeSourceDetails::CustomizeDetails

Plugins/PCG/Source/PCGEditor/Private/Details/PCGComputeSourceDetails.cpp, строка 28 · function

```
void FPCGComputeSourceDetails::CustomizeDetails(IDetailLayoutBuilder & DetailBuilder)
```

AST · строки 28–126

```
30 Объявляет — TArray<TWeakObjectPtr<UObject>> ObjectsBeingCustomized;
31 Вызывает DetailBuilder.GetObjectsBeingCustomized(ObjectsBeingCustomized)
33 Если (ObjectsBeingCustomized.Num() > 1)
35   Завершает вызов без значения
38 Записывает в ComputeSourceWeakPtr значение Cast<UPCGComputeSource>(ObjectsBeingCustomized[0].Get())
40 Если (!ComputeSourceWeakPtr.Get())
42   Завершает вызов без значения
45 Если (TSharedPtr<IDetailsView> DetailsView = DetailBuilder.GetDetailsViewSharedPtr())
47   Вызывает DetailsView->HideFilterArea(true)
52 Объявляет — SExpandableArea::FArguments ExpandableAreaArgs;
53 Вызывает ExpandableAreaArgs.AreaTitleFont(FAppStyle::GetFontStyle("DetailsView.CategoryFontStyle"))
54 Вызывает ExpandableAreaArgs.AreaTitle(LOCTEXT("PCGCodeEditor_ShaderText_Title", "Source"))
56 Объявляет — TSharedRef<IPropertyHandle> SourcePropertyHandle = DetailBuilder.GetProperty(TEXT("Source"));
57 Операция — DetailBuilder.EditDefaultProperty(SourcePropertyHandle)->CustomWidget() .OverrideResetToDefault(FResetToDefaultOverride::Hide()) [ SNew(SVerticalBox) +SVerticalBox::Slot() .AutoHeight() [ //ConstructNonExpandableHeaderWidget(ExpandableAreaArgs.AreaTitle(LOCTEXT("PCGCodeEditor_ShaderText_Title", "Source"))) SNew(SBorder) .BorderImage(FStyleDefaults::GetNoBrush()) .BorderBackgroundColor(FLinearColor::Transparent) .Padding(0.0f) [ SNew(SHorizontalBox) +SHorizontalBox::Slot() .FillWidth(1.0f) [ SNew(SButton) .ButtonStyle(FCoreStyle::Get(), "NoBorder") .ContentPadding(ExpandableAreaArgs._HeaderPadding) .ForegroundColor(FSlateColor::UseForeground()) [ SNew(SHorizontalBox) +SHorizontalBox::Slot() .AutoWidth() .Padding(ExpandableAreaArgs._AreaTitlePadding) .VAlign(VAlign_Center) [ SNew(SSpacer) .Size(ExpandableAreaArgs._Style->CollapsedImage.GetImageSize()) ] +SHorizontalBox::Slot() .FillWidth(1.0f) .VAlign(VAlign_Center) [ SNew(STextBlock) .Text(ExpandableAreaArgs._AreaTitle) .Font(ExpandableAreaArgs._AreaTitleFont) ] ] ] +SHorizontalBox::Slot() .AutoWidth() .VAlign(VAlign_Center) .Padding(2.0f, 0.0f) [ SPCGCodeEditor::MakeMenuButton() ] ] ] +SVerticalBox::Slot() .FillHeight(1.0f) [ SNew(SBox) .MinDesiredHeight(200) .MaxDesiredHeight(800) [ SAssignNew(SourceTextBox, SPCGCodeEditorTextBox) .Text(this, &FPCGComputeSourceDetails::GetSourceText) .IsReadOnly(false) .OnTextChanged(this, &FPCGComputeSourceDetails::OnSourceTextChanged) .OnTextCommitted(this, &FPCGComputeSourceDetails::OnSourceTextCommitted) .OnTextChangesApplied(this, &FPCGComputeSourceDetails::OnSourceTextChangesApplied) .Marshaller(SyntaxHighlighter) ] ] ]
125 Вызывает SourceTextBox->SetTextProviderObject(ComputeSourceWeakPtr.Get())
```

<a id="sym-583325"></a>

## FPCGComputeSourceDetails::GetSourceText

Plugins/PCG/Source/PCGEditor/Private/Details/PCGComputeSourceDetails.cpp, строка 128 · function

```
FText FPCGComputeSourceDetails::GetSourceText() const
```

AST · строки 128–132

```
130 Объявляет — UPCGComputeSource* ComputeSource = ComputeSourceWeakPtr.Get();
131 Возвращает ComputeSource ? FText::FromString(ComputeSource->GetSourceText()) : FText::GetEmpty()
```

<a id="sym-583326"></a>

## FPCGComputeSourceDetails::OnSourceTextChanged

Plugins/PCG/Source/PCGEditor/Private/Details/PCGComputeSourceDetails.cpp, строка 134 · function

```
void FPCGComputeSourceDetails::OnSourceTextChanged(const FText & InText)
```

Выполняет присваивание SourceText из InText. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 134–137

```
136 Записывает в SourceText значение InText
```

<a id="sym-583327"></a>

## FPCGComputeSourceDetails::OnSourceTextCommitted

Plugins/PCG/Source/PCGEditor/Private/Details/PCGComputeSourceDetails.cpp, строка 139 · function

```
void FPCGComputeSourceDetails::OnSourceTextCommitted(const FText & InText,ETextCommit::Type InCommitInfo)
```

AST · строки 139–143

```
141 Записывает в SourceText значение InText
142 Вызывает SetComputeSourceText()
```

<a id="sym-583328"></a>

## FPCGComputeSourceDetails::OnSourceTextChangesApplied

Plugins/PCG/Source/PCGEditor/Private/Details/PCGComputeSourceDetails.cpp, строка 145 · function

```
void FPCGComputeSourceDetails::OnSourceTextChangesApplied() const
```

Передаёт управление SetComputeSourceText без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 145–148

```
147 Вызывает SetComputeSourceText()
```

<a id="sym-583329"></a>

## FPCGComputeSourceDetails::SetComputeSourceText

Plugins/PCG/Source/PCGEditor/Private/Details/PCGComputeSourceDetails.cpp, строка 150 · function

```
void FPCGComputeSourceDetails::SetComputeSourceText() const
```

AST · строки 150–161

```
152 Если (UPCGComputeSource* ComputeSource = ComputeSourceWeakPtr.Get())
154   Объявляет — const FString SourceString = SourceText.ToString();
156   Если (!SourceString.Equals(ComputeSource->GetSourceText(), ESearchCase::CaseSensitive))
158     Вызывает ComputeSource->SetSourceText(SourceString)
```

<a id="sym-583330"></a>

## FPCGComputeSourceDetails::FPCGComputeSourceDetails

Plugins/PCG/Source/PCGEditor/Private/Details/PCGComputeSourceDetails.h, строка 20 · prototype

```
FPCGComputeSourceDetails::FPCGComputeSourceDetails()
```

[Разбор связанной реализации](symbols-0584.md#sym-583322)

<a id="sym-583331"></a>

## FPCGComputeSourceDetails::MakeInstance

Plugins/PCG/Source/PCGEditor/Private/Details/PCGComputeSourceDetails.h, строка 22 · prototype

```
TSharedRef<IDetailCustomization> FPCGComputeSourceDetails::MakeInstance()
```

[Разбор связанной реализации](symbols-0584.md#sym-583323)

<a id="sym-583332"></a>

## FPCGComputeSourceDetails::CustomizeDetails

Plugins/PCG/Source/PCGEditor/Private/Details/PCGComputeSourceDetails.h, строка 23 · prototype

```
void FPCGComputeSourceDetails::CustomizeDetails(IDetailLayoutBuilder & DetailBuilder)
```

[Разбор связанной реализации](symbols-0584.md#sym-583324)

<a id="sym-583333"></a>

## FPCGComputeSourceDetails::GetSourceText

Plugins/PCG/Source/PCGEditor/Private/Details/PCGComputeSourceDetails.h, строка 26 · prototype

```
FText FPCGComputeSourceDetails::GetSourceText() const
```

[Разбор связанной реализации](symbols-0584.md#sym-583325)

<a id="sym-583334"></a>

## FPCGComputeSourceDetails::OnSourceTextChanged

Plugins/PCG/Source/PCGEditor/Private/Details/PCGComputeSourceDetails.h, строка 27 · prototype

```
void FPCGComputeSourceDetails::OnSourceTextChanged(const FText & InText)
```

[Разбор связанной реализации](symbols-0584.md#sym-583326)

<a id="sym-583335"></a>

## FPCGComputeSourceDetails::OnSourceTextCommitted

Plugins/PCG/Source/PCGEditor/Private/Details/PCGComputeSourceDetails.h, строка 28 · prototype

```
void FPCGComputeSourceDetails::OnSourceTextCommitted(const FText & InText,ETextCommit::Type InCommitInfo)
```

[Разбор связанной реализации](symbols-0584.md#sym-583327)

<a id="sym-583336"></a>

## FPCGComputeSourceDetails::OnSourceTextChangesApplied

Plugins/PCG/Source/PCGEditor/Private/Details/PCGComputeSourceDetails.h, строка 29 · prototype

```
void FPCGComputeSourceDetails::OnSourceTextChangesApplied() const
```

[Разбор связанной реализации](symbols-0584.md#sym-583328)

<a id="sym-583337"></a>

## FPCGComputeSourceDetails::SetComputeSourceText

Plugins/PCG/Source/PCGEditor/Private/Details/PCGComputeSourceDetails.h, строка 30 · prototype

```
void FPCGComputeSourceDetails::SetComputeSourceText() const
```

[Разбор связанной реализации](symbols-0584.md#sym-583329)

<a id="sym-583338"></a>

## FPCGCustomHLSLSettingsDetails::CustomizeDetails

Plugins/PCG/Source/PCGEditor/Private/Details/PCGCustomHLSLSettingsDetails.cpp, строка 17 · function

```
void FPCGCustomHLSLSettingsDetails::CustomizeDetails(IDetailLayoutBuilder & DetailBuilder)
```

AST · строки 17–80

```
19 Объявляет — TArray<TWeakObjectPtr<UObject>> ObjectsBeingCustomized;
20 Вызывает DetailBuilder.GetObjectsBeingCustomized(ObjectsBeingCustomized)
22 Объявляет — IDetailCategoryBuilder& SettingsCategory = DetailBuilder.EditCategory(TEXT("Settings"));
24 Если (!ObjectsBeingCustomized.IsEmpty() && ObjectsBeingCustomized[0].IsValid())
26   Объявляет — const UPCGSettings* FirstSettings = Cast<UPCGSettings>(ObjectsBeingCustomized[0].Get());
27   Объявляет — const UPCGEditorGraph* PCGEditorGraph = FPCGEditor::GetPCGEditorGraph(FirstSettings);
28   Объявляет — const TWeakPtr<const FPCGEditor> PCGEditorWeakPtr = PCGEditorGraph ? PCGEditorGraph->GetEditor() : nullptr;
29   Объявляет — const TSharedPtr<const FPCGEditor> PCGEditorSharedPtr = PCGEditorWeakPtr.Pin();
32   Если (PCGEditorSharedPtr.IsValid() && !PCGEditorSharedPtr->IsPanelCurrentlyOpen(PCGEditorTabs::CodeEditorID))
34     Операция — SettingsCategory.AddCustomRow(FText::GetEmpty()) .Visibility( TAttribute<EVisibility>::CreateLambda( [PCGEditorWeakPtr] { const TSharedPtr<const FPCGEditor> SharedPtr = PCGEditorWeakPtr.Pin(); return (SharedPtr.IsValid() && SharedPtr->IsPanelCurrentlyOpen(PCGEditorTabs::CodeEditorID)) ? EVisibility::Collapsed : EVisibility::Visible; })) .ValueContent() .MaxDesiredWidth(120.f) [ SNew(SHorizontalBox) + SHorizontalBox::Slot() .AutoWidth() .Padding(2.0f, 0.0f) .VAlign(VAlign_Fill) [ SNew(SButton) .OnClicked_Lambda([PCGEditorWeakPtr]() -> FReply { if (const TSharedPtr<const FPCGEditor> SharedPtr = PCGEditorWeakPtr.Pin()) { SharedPtr->BringFocusToPanel(PCGEditorTabs::CodeEditorID); } return FReply::Handled(); }) .ToolTipText(FText::FromString("Opens HLSL Source Editor Panel.")) [ SNew(STextBlock) .Font(IDetailLayoutBuilder::GetDetailFont()) .Text(LOCTEXT("ButtonOpenSourceEditor", "Open HLSL Editor")) ] ] ]
73 Объявляет — TArray<TSharedRef<IPropertyHandle>> AllProperties;
74 Вызывает SettingsCategory.GetDefaultProperties(AllProperties)
76 Перебор — for (TSharedRef<IPropertyHandle>& Property : AllProperties)
78   Вызывает SettingsCategory.AddProperty(Property)
```

<a id="sym-583339"></a>

## FPCGCustomHLSLSettingsDetails::CustomizeDetails::__anon39dc05be0102

Plugins/PCG/Source/PCGEditor/Private/Details/PCGCustomHLSLSettingsDetails.cpp, строка 38 · function

```
FPCGCustomHLSLSettingsDetails::CustomizeDetails::__anon39dc05be0102
```

Лямбда AST · строки 38–41

```
37 Захват лямбды — [PCGEditorWeakPtr]
39 Объявляет — const TSharedPtr<const FPCGEditor> SharedPtr = PCGEditorWeakPtr.Pin();
40 Возвращает (SharedPtr.IsValid() && SharedPtr->IsPanelCurrentlyOpen(PCGEditorTabs::CodeEditorID)) ? EVisibility::Collapsed : EVisibility::Visible
```

<a id="sym-583340"></a>

## FPCGCustomHLSLSettingsDetails::CustomizeDetails::__anon39dc05be0202

Plugins/PCG/Source/PCGEditor/Private/Details/PCGCustomHLSLSettingsDetails.cpp, строка 53 · function

```
FReply FPCGCustomHLSLSettingsDetails::CustomizeDetails::__anon39dc05be0202()
```

Лямбда AST · строки 53–60

```
52 Захват лямбды — [PCGEditorWeakPtr]
54 Если (const TSharedPtr<const FPCGEditor> SharedPtr = PCGEditorWeakPtr.Pin())
56   Вызывает SharedPtr->BringFocusToPanel(PCGEditorTabs::CodeEditorID)
59 Возвращает FReply::Handled()
```

<a id="sym-583341"></a>

## PCGDataTypeIdentifierDetails::GetFirstUObjectParentProperty

Plugins/PCG/Source/PCGEditor/Private/Details/PCGDataTypeIdentifierDetails.cpp, строка 18 · function

```
TSharedPtr<IPropertyHandle> PCGDataTypeIdentifierDetails::GetFirstUObjectParentProperty(TSharedPtr<IPropertyHandle> InPropertyHandle)
```

AST · строки 18–37

```
20 Цикл с условием — while (InPropertyHandle.IsValid())
22   Если (const FProperty* Property = InPropertyHandle->GetProperty())
24     Объявляет — const UStruct* OwnerStruct = Property->GetOwnerStruct();
27     Если (OwnerStruct && OwnerStruct->IsA<UClass>())
29       Возвращает InPropertyHandle
33   Записывает в InPropertyHandle значение InPropertyHandle->GetParentHandle()
36 Возвращает nullptr
```

<a id="sym-583342"></a>

## PCGDataTypeIdentifierDetails::IsSuperSet

Plugins/PCG/Source/PCGEditor/Private/Details/PCGDataTypeIdentifierDetails.cpp, строка 40 · function

```
bool PCGDataTypeIdentifierDetails::IsSuperSet(const FPCGDataTypeIdentifier & Identifier,const FPCGDataTypeBaseId & Other)
```

AST · строки 40–43

```
42 Возвращает (Identifier & Other) == Other
```

<a id="sym-583343"></a>

## PCGDataTypeIdentifierDetails::AreAllSameValues

Plugins/PCG/Source/PCGEditor/Private/Details/PCGDataTypeIdentifierDetails.cpp, строка 45 · function

```
bool PCGDataTypeIdentifierDetails::AreAllSameValues(TSharedPtr<IPropertyHandle> InPropertyHandle)
```

AST · строки 45–51

```
47 Объявляет — void* Data = nullptr;
48 Объявляет — FPropertyAccess::Result Result = InPropertyHandle ? InPropertyHandle->GetValueData(Data) : FPropertyAccess::Fail;
50 Возвращает Result == FPropertyAccess::Success
```

<a id="sym-583344"></a>

## PCGDataTypeIdentifierDetails::SupportComposition

Plugins/PCG/Source/PCGEditor/Private/Details/PCGDataTypeIdentifierDetails.cpp, строка 57 · function

```
bool PCGDataTypeIdentifierDetails::SupportComposition(TSharedRef<IPropertyHandle> InPropertyHandle)
```

AST с фрагментами · строки 57–105

```
59 Объявляет — const FString& SupportCompositionFunctionName = InPropertyHandle->GetMetaData(PCGObjectMetadata::DataTypeIdentifierSupportsComposition);
60 Если (!SupportCompositionFunctionName.IsEmpty())
62   Объявляет — TArray<UObject*> OutObjects;
63   Вызывает InPropertyHandle->GetOuterObjects(OutObjects)
65   Если (OutObjects.IsEmpty())
67     Возвращает false
70   Фрагмент с неоднозначным синтаксисом — DECLARE_DELEGATE_RetVal(bool, FSupportComposition)
70   Операция — ;
73   Объявляет — const FString FunctionName = SupportCompositionFunctionName.Replace(TEXT("()"), TEXT(""));
75   Перебор — for (UObject* OuterObject : OutObjects)
77     Если (!OuterObject)
79       Возвращает false
82     Если (!OuterObject->GetClass() || !OuterObject->GetClass()->FindFunctionByName(*FunctionName))
84       Возвращает false
87     Объявляет — auto Func = FSupportComposition::CreateUFunction(OuterObject, *FunctionName);
88     Объявляет — const bool bResult = Func.IsBound() && Func.Execute();
89     Если (!bResult)
91       Возвращает false
95   Возвращает true
97 Иначе
97   Если (InPropertyHandle->HasMetaData(PCGObjectMetadata::DataTypeIdentifierSupportsComposition))
99     Возвращает true
101   Иначе
103     Возвращает false
```

<a id="sym-583345"></a>

## PCGDataTypeIdentifierDetails::GetFilter

Plugins/PCG/Source/PCGEditor/Private/Details/PCGDataTypeIdentifierDetails.cpp, строка 110 · function

```
TOptional<TArray<FPCGDataTypeIdentifier>> PCGDataTypeIdentifierDetails::GetFilter(TSharedRef<IPropertyHandle> InPropertyHandle)
```

AST · строки 110–180

```
112 Объявляет — TSharedPtr<IPropertyHandle> PropertyHandle = GetFirstUObjectParentProperty(InPropertyHandle.ToSharedPtr());
114 Если (!PropertyHandle)
116   Возвращает {}
119 Объявляет — const FString& GetFilterFunctionName = PropertyHandle->GetMetaData(PCGObjectMetadata::DataTypeIdentifierFilter);
121 Если (!GetFilterFunctionName.IsEmpty())
123   Объявляет — TArray<UObject*> OutObjects;
124   Вызывает PropertyHandle->GetOuterObjects(OutObjects)
126   Объявляет — TArray<FPCGDataTypeIdentifier> Result;
127   Объявляет — bool bHasFilters = false;
129   Вызывает DECLARE_DELEGATE_RetVal(TArray<FPCGDataTypeIdentifier>, FGetFilters)
132   Объявляет — const FString FunctionName = GetFilterFunctionName.Replace(TEXT("()"), TEXT(""));
134   Перебор — for (UObject* OuterObject : OutObjects)
136     Если (!OuterObject->GetClass() || !OuterObject->GetClass()->FindFunctionByName(*FunctionName))
138       Переходит к следующей итерации — continue;
141     Объявляет — auto Func = FGetFilters::CreateUFunction(OuterObject, *FunctionName);
143     Если (Func.IsBound())
145       Объявляет — TArray<FPCGDataTypeIdentifier> FuncResult = Func.Execute();
147       Если (!bHasFilters)
149         Записывает в bHasFilters значение true
150         Записывает в Result значение MoveTemp(FuncResult)
152       Иначе
155         Объявляет — TBitArray<> Mask;
156         Вызывает Mask.Init(false, Result.Num())
157         Перебор — for (const FPCGDataTypeIdentifier& ID : FuncResult)
159           Если (int32 Index = Result.IndexOfByKey(ID); Index != INDEX_NONE)
161             Записывает в Mask[Index] значение true
165         Цикл — for (int32 i = Result.Num() - 1; i >= 0; --i)
167           Если (!Mask[i])
169             Вызывает Result.RemoveAtSwap(i)
176   Возвращает bHasFilters ? TOptional<TArray<FPCGDataTypeIdentifier>>{MoveTemp(Result)} : TOptional<TArray<FPCGDataTypeIdentifier>>{}
179 Возвращает {}
```

<a id="sym-583346"></a>

## FPCGDataTypeIdentifierDetails::CustomizeHeader

Plugins/PCG/Source/PCGEditor/Private/Details/PCGDataTypeIdentifierDetails.cpp, строка 183 · function

```
void FPCGDataTypeIdentifierDetails::CustomizeHeader(TSharedRef<IPropertyHandle> InPropertyHandle,FDetailWidgetRow & HeaderRow,IPropertyTypeCustomizationUtils & CustomizationUtils)
```

AST · строки 183–237

```
186 Записывает в PropertyHandle значение InPropertyHandle
187 Вызывает check(PropertyHandle.IsValid())
189 Объявляет — TSharedRef<SWidget> PropertyNameWidget = PropertyHandle->CreatePropertyNameWidget();
191 Объявляет — const TOptional<TArray<FPCGDataTypeIdentifier>> Filter = PCGDataTypeIdentifierDetails::GetFilter(InPropertyHandle);
192 Записывает в bSupportComposition значение PCGDataTypeIdentifierDetails::SupportComposition(InPropertyHandle)
194 Объявляет — const FPCGDataTypeRegistry& Registry = FPCGModule::GetConstDataTypeRegistry();
196 Вызывает HiddenTypes.Empty()
197 Вызывает VisibleTypes.Empty()
200 Вызывает Registry.HierarchyDepthSearch([this, &Filter, &Registry](const FPCGDataTypeBaseId& DataType, int32 Depth) -> FPCGDataTypeRegistry::ESearchCommand { const FPCGDataTypeInfo* TypeInfo = Registry.GetTypeInfo(DataType); check(TypeInfo); const bool bInFilter = !Filter.IsSet() || Filter.GetValue().Contains(DataType); // Remove hidden or filtered types if (TypeInfo->Hidden() || !bInFilter) { HiddenTypes.Add(DataType); } else { VisibleTypes.Emplace(DataType, Depth); } return FPCGDataTypeRegistry::ESearchCommand::ExpandAndContinue; })
220 Операция — HeaderRow .NameContent() [ PropertyNameWidget ] .ValueContent() [ SNew(SComboButton) .OnGetMenuContent(this, &FPCGDataTypeIdentifierDetails::OnGetMenuContent) .ButtonContent() [ SNew(STextBlock) .Text(this, &FPCGDataTypeIdentifierDetails::GetText) .ToolTipText(this, &FPCGDataTypeIdentifierDetails::GetTooltip) .Font(IDetailLayoutBuilder::GetDetailFont()) ] ]
```

<a id="sym-583347"></a>

## FPCGDataTypeIdentifierDetails::CustomizeHeader::__anond67e2c1e0102

Plugins/PCG/Source/PCGEditor/Private/Details/PCGDataTypeIdentifierDetails.cpp, строка 201 · function

```
FPCGDataTypeRegistry::ESearchCommand FPCGDataTypeIdentifierDetails::CustomizeHeader::__anond67e2c1e0102(const FPCGDataTypeBaseId& DataType, int32 Depth)
```

Лямбда AST · строки 201–218

```
200 Захват лямбды — [this, &Filter, &Registry]
202 Объявляет — const FPCGDataTypeInfo* TypeInfo = Registry.GetTypeInfo(DataType);
203 Вызывает check(TypeInfo)
205 Объявляет — const bool bInFilter = !Filter.IsSet() || Filter.GetValue().Contains(DataType);
208 Если (TypeInfo->Hidden() || !bInFilter)
210   Вызывает HiddenTypes.Add(DataType)
212 Иначе
214   Вызывает VisibleTypes.Emplace(DataType, Depth)
217 Возвращает FPCGDataTypeRegistry::ESearchCommand::ExpandAndContinue
```

<a id="sym-583348"></a>

## FPCGDataTypeIdentifierDetails::OnGetMenuContent

Plugins/PCG/Source/PCGEditor/Private/Details/PCGDataTypeIdentifierDetails.cpp, строка 239 · function

```
TSharedRef<SWidget> FPCGDataTypeIdentifierDetails::OnGetMenuContent()
```

AST · строки 239–324

```
241 Объявляет — const bool bCloseAfterSelection = !bSupportComposition;
242 Объявляет — FMenuBuilder MenuBuilder(bCloseAfterSelection, nullptr, nullptr, true);
244 Объявляет — const FPCGDataTypeRegistry& Registry = FPCGModule::GetConstDataTypeRegistry();
246 Перебор — for (const auto& [DataType, Depth] : VisibleTypes)
248   Объявляет — const FPCGDataTypeInfo* TypeInfo = Registry.GetTypeInfo(DataType);
249   Вызывает check(TypeInfo)
251   Вызывает MenuBuilder.AddMenuEntry( FText::FromString(DataType.ToString()), FText{}, FSlateIcon(), FUIAction ( FExecuteAction::CreateLambda([this, ThisDataType = DataType]() { TArray<void*> RawData; PropertyHandle->AccessRawData(RawData); if (RawData.IsEmpty()) { return; } FPCGDataTypeIdentifier* FirstIdentifier = static_cast<FPCGDataTypeIdentifier*>(RawData[0]); // We can only support the composition if all the identifiers are the same. bool bCanSupportComposition = bSupportComposition && PCGDataTypeIdentifierDetails::AreAllSameValues(PropertyHandle); FPCGDataTypeIdentifier TempIdentifier{}; if (bCanSupportComposition && FSlateApplication::Get().GetModifierKeys().IsControlDown()) { if (!PCGDataTypeIdentifierDetails::IsSuperSet(*FirstIdentifier, ThisDataType)) { TempIdentifier = FirstIdentifier->Compose(ThisDataType); } else { const FPCGDataTypeIdentifier DataTypeIdentifier{ ThisDataType }; FPCGDataTypeRegistry::FGetIdentifiersDifferenceParams Params = { .SourceIdentifier = FirstIdentifier, .DifferenceIdentifiers = MakeConstArrayView<FPCGDataTypeIdentifier>(&DataTypeIdentifier, 1), .Filter = FPCGDataTypeRegistry::FGetIdentifiersDifferenceParams::ExcludeFilteredTypes, .FilteredTypes = HiddenTypes }; TempIdentifier = FPCGModule::GetConstDataTypeRegistry().GetIdentifiersDifference(Params); } } else { TempIdentifier = ThisDataType; } if (TempIdentifier.IsValid()) { // Need to export text and import text to go through the normal flow (like update Blueprint instances) FString IdentifierAsText{}; FPCGDataTypeIdentifier::StaticStruct()->ExportText(IdentifierAsText, &TempIdentifier, /*Defaults=*/nullptr, /*OwnerObject*/nullptr, PPF_None, /*ExportRootScope=*/nullptr); if (!IdentifierAsText.IsEmpty()) { FScopedTransaction Transaction(NSLOCTEXT("PCGDataTypeIdentifierDetails", "ModifyIdentifier", "Modify PCG Data Type Identifier.")); for (int32 i = 0; i < RawData.Num(); ++i) { PropertyHandle->SetPerObjectValue(i, IdentifierAsText); } } } }), FCanExecuteAction(), FIsActionChecked::CreateLambda([this, ThisDataType = DataType]() -> bool { const FPCGDataTypeIdentifier* Identifier = GetStruct(); return Identifier ? PCGDataTypeIdentifierDetails::IsSuperSet(*Identifier, ThisDataType) : false; }) ), NAME_None, bSupportComposition ? EUserInterfaceActionType::Check : EUserInterfaceActionType::None)
323 Возвращает MenuBuilder.MakeWidget()
```

<a id="sym-583349"></a>

## FPCGDataTypeIdentifierDetails::OnGetMenuContent::__anond67e2c1e0202

Plugins/PCG/Source/PCGEditor/Private/Details/PCGDataTypeIdentifierDetails.cpp, строка 258 · function

```
FPCGDataTypeIdentifierDetails::OnGetMenuContent::__anond67e2c1e0202()
```

Лямбда AST · строки 258–311

```
257 Захват лямбды — [this, ThisDataType = DataType]
259 Объявляет — TArray<void*> RawData;
260 Вызывает PropertyHandle->AccessRawData(RawData)
261 Если (RawData.IsEmpty())
263   Завершает вызов без значения
266 Объявляет — FPCGDataTypeIdentifier* FirstIdentifier = static_cast<FPCGDataTypeIdentifier*>(RawData[0]);
269 Объявляет — bool bCanSupportComposition = bSupportComposition && PCGDataTypeIdentifierDetails::AreAllSameValues(PropertyHandle);
271 Объявляет — FPCGDataTypeIdentifier TempIdentifier{};
273 Если (bCanSupportComposition && FSlateApplication::Get().GetModifierKeys().IsControlDown())
275   Если (!PCGDataTypeIdentifierDetails::IsSuperSet(*FirstIdentifier, ThisDataType))
277     Записывает в TempIdentifier значение FirstIdentifier->Compose(ThisDataType)
279   Иначе
281     Объявляет — const FPCGDataTypeIdentifier DataTypeIdentifier{ ThisDataType };
282     Объявляет — FPCGDataTypeRegistry::FGetIdentifiersDifferenceParams Params = { .SourceIdentifier = FirstIdentifier, .DifferenceIdentifiers = MakeConstArrayView<FPCGDataTypeIdentifier>(&DataTypeIdentifier, 1), .Filter = FPCGDataTypeRegistry::FGetIdentifiersDifferenceParams::ExcludeFilteredTypes, .FilteredTypes = HiddenTypes };
289     Записывает в TempIdentifier значение FPCGModule::GetConstDataTypeRegistry().GetIdentifiersDifference(Params)
292 Иначе
294   Записывает в TempIdentifier значение ThisDataType
297 Если (TempIdentifier.IsValid())
300   Объявляет — FString IdentifierAsText{};
301   Вызывает FPCGDataTypeIdentifier::StaticStruct()->ExportText(IdentifierAsText, &TempIdentifier, /*Defaults=*/nullptr, /*OwnerObject*/nullptr, PPF_None, /*ExportRootScope=*/nullptr)
302   Если (!IdentifierAsText.IsEmpty())
304     Объявляет — FScopedTransaction Transaction(NSLOCTEXT("PCGDataTypeIdentifierDetails", "ModifyIdentifier", "Modify PCG Data Type Identifier."));
305     Цикл — for (int32 i = 0; i < RawData.Num(); ++i)
307       Вызывает PropertyHandle->SetPerObjectValue(i, IdentifierAsText)
```

<a id="sym-583350"></a>

## FPCGDataTypeIdentifierDetails::OnGetMenuContent::__anond67e2c1e0302

Plugins/PCG/Source/PCGEditor/Private/Details/PCGDataTypeIdentifierDetails.cpp, строка 314 · function

```
bool FPCGDataTypeIdentifierDetails::OnGetMenuContent::__anond67e2c1e0302()
```

Лямбда AST · строки 314–317

```
313 Захват лямбды — [this, ThisDataType = DataType]
315 Объявляет — const FPCGDataTypeIdentifier* Identifier = GetStruct();
316 Возвращает Identifier ? PCGDataTypeIdentifierDetails::IsSuperSet(*Identifier, ThisDataType) : false
```

<a id="sym-583351"></a>

## FPCGDataTypeIdentifierDetails::GetText

Plugins/PCG/Source/PCGEditor/Private/Details/PCGDataTypeIdentifierDetails.cpp, строка 326 · function

```
FText FPCGDataTypeIdentifierDetails::GetText() const
```

AST · строки 326–343

```
328 Объявляет — static const FPCGDataTypeIdentifier DefaultInvalidDataType{};
330 Объявляет — void* Data = nullptr;
331 Объявляет — FPropertyAccess::Result Result = PropertyHandle->GetValueData(Data);
333 Выбор ветви — switch (Result)
335   Ветка FPropertyAccess::MultipleValues
336     Возвращает NSLOCTEXT("PCGDataTypeIdentifierDetails", "MultipleValues", "Multiple Values")
337   Ветка FPropertyAccess::Success
338     Возвращает static_cast<FPCGDataTypeIdentifier*>(Data)->ToDisplayText()
339   Ветка FPropertyAccess::Fail
340   Ветка default
341     Возвращает DefaultInvalidDataType.ToDisplayText()
```

<a id="sym-583352"></a>

## FPCGDataTypeIdentifierDetails::GetTooltip

Plugins/PCG/Source/PCGEditor/Private/Details/PCGDataTypeIdentifierDetails.cpp, строка 345 · function

```
FText FPCGDataTypeIdentifierDetails::GetTooltip() const
```

AST · строки 345–353

```
347 Объявляет — static const FText CompositionTooltip = NSLOCTEXT("PCGDataTypeIdentifierDetails", "CompositionTooltip", "\n---\nTypes can be composed like bitflags.\n" "By default, selecting a type will remove all the others, no composition.\n" "A broader type will select all its subtypes (like BaseTexture selects Texture and RenderTarget, or Any selects everything)\n" "Use 'Ctrl + Click' to add/remove another type to the composition.");
352 Возвращает FText::Format(INVTEXT("{0}{1}"), GetText(), bSupportComposition ? CompositionTooltip : FText{})
```

<a id="sym-583353"></a>

## FPCGDataTypeIdentifierDetails::GetStruct

Plugins/PCG/Source/PCGEditor/Private/Details/PCGDataTypeIdentifierDetails.cpp, строка 355 · function

```
FPCGDataTypeIdentifier * FPCGDataTypeIdentifierDetails::GetStruct()
```

AST · строки 355–361

```
357 Объявляет — void* Data = nullptr;
358 Объявляет — FPropertyAccess::Result Result = PropertyHandle->GetValueData(Data);
360 Возвращает (Result == FPropertyAccess::Success) ? static_cast<FPCGDataTypeIdentifier*>(Data) : nullptr
```

<a id="sym-583354"></a>

## FPCGDataTypeIdentifierDetails::GetStruct

Plugins/PCG/Source/PCGEditor/Private/Details/PCGDataTypeIdentifierDetails.cpp, строка 363 · function

```
const FPCGDataTypeIdentifier * FPCGDataTypeIdentifierDetails::GetStruct() const
```

AST · строки 363–366

```
365 Возвращает const_cast<FPCGDataTypeIdentifierDetails&>(*this).GetStruct()
```

<a id="sym-583355"></a>

## FPCGEditableUserParameterDetails::MakeInstance

Plugins/PCG/Source/PCGEditor/Private/Details/PCGEditableUserParameterDetails.cpp, строка 24 · function

```
TSharedRef<IDetailCustomization> FPCGEditableUserParameterDetails::MakeInstance()
```

Возвращает результат MakeShareable с аргументами new FPCGEditableUserParameterDetails. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 24–27

```
26 Возвращает MakeShareable(new FPCGEditableUserParameterDetails)
```

<a id="sym-583356"></a>

## FPCGEditableUserParameterDetails::CustomizeDetails

Plugins/PCG/Source/PCGEditor/Private/Details/PCGEditableUserParameterDetails.cpp, строка 29 · function

```
void FPCGEditableUserParameterDetails::CustomizeDetails(IDetailLayoutBuilder & DetailBuilder)
```

AST · строки 29–135

```
32 Записывает в ParentDetailsView значение TWeakPtr<IDetailsView>()
33 Записывает в CachedGraphInterface значение TWeakObjectPtr<UPCGGraphInterface>()
34 Записывает в CachedPropertyDesc значение FPropertyBagPropertyDesc()
36 Объявляет — TArray<TSharedPtr<FStructOnScope>> CustomizedStructs;
37 Вызывает DetailBuilder.GetStructsBeingCustomized(CustomizedStructs)
39 Объявляет — TArray<TWeakObjectPtr<UObject>> SelectedObjects = DetailBuilder.GetSelectedObjects();
40 Если (!ensure(!SelectedObjects.IsEmpty()))
42   Завершает вызов без значения
45 Объявляет — TWeakObjectPtr<UObject> SettingsObject = SelectedObjects[0];
46 Если (!ensure(SettingsObject.IsValid()))
48   Завершает вызов без значения
52 Записывает в ParentDetailsView значение DetailBuilder.GetDetailsViewSharedPtr()
54 Если (UPCGUserParameterGetSettings* Settings = Cast<UPCGUserParameterGetSettings>(SettingsObject.Get()))
56   Если (UObject* NodeObject = Settings->GetOuter())
58     Если (UPCGGraphInterface* GraphInterface = Cast<UPCGGraphInterface>(NodeObject->GetOuter()))
61       Записывает в CachedGraphInterface значение MakeWeakObjectPtr(GraphInterface)
64       Если (FInstancedPropertyBag* UserParameters = GraphInterface->GetMutableUserParametersStruct_Unsafe())
66         Объявляет — const UPropertyBag* PropertyBag = UserParameters->GetPropertyBagStruct();
67         Если (!IsValid(PropertyBag))
69           Завершает вызов без значения
73         Если (const FPropertyBagPropertyDesc* PropertyDesc = PropertyBag->FindPropertyDescByName(Settings->PropertyName))
75           Записывает в CachedPropertyDesc значение *PropertyDesc
77         Иначе
79           Завершает вызов без значения
82         Объявляет — IDetailCategoryBuilder& CategoryBuilder = DetailBuilder.EditCategory(PCGEditableUserParameterDetailsConstants::UserParametersCategory);
83         Объявляет — IDetailPropertyRow* DetailPropertyRow = CategoryBuilder.AddExternalStructureProperty(MakeShared<FInstancePropertyBagStructureDataProvider>(*UserParameters), CachedPropertyDesc.Name);
84         Объявляет — TSharedPtr<IPropertyHandle> RowPropertyHandle = DetailPropertyRow->GetPropertyHandle();
86         Объявляет — FSimpleDelegate OnPreChange = FSimpleDelegate::CreateLambda([this]() { check(GEditor); if (GEditor->CanTransact()) { GEditor->BeginTransaction(LOCTEXT("EditGraphParameter", "Edit Graph Parameter")); } if (CachedGraphInterface.IsValid()) { CachedGraphInterface->Modify(); } });
100         Объявляет — FSimpleDelegate OnPostChange = FSimpleDelegate::CreateLambda([this]() { check(GEditor); if (CachedGraphInterface.IsValid()) { const FInstancedPropertyBag* CurrentUserParameters = CachedGraphInterface->GetMutableUserParametersStruct_Unsafe(); if (CurrentUserParameters && CurrentUserParameters->FindPropertyDescByName(CachedPropertyDesc.Name)) { CachedGraphInterface->OnGraphParametersChanged(EPCGGraphParameterEvent::ValueModifiedLocally, CachedPropertyDesc.Name); } else if (GEditor->IsTransactionActive()) { GEditor->CancelTransaction(0); return; } } if (GEditor->IsTransactionActive()) { GEditor->EndTransaction(); } });
123         Если (RowPropertyHandle.IsValid())
125           Вызывает RowPropertyHandle->SetOnPropertyValuePreChange(OnPreChange)
126           Вызывает RowPropertyHandle->SetOnPropertyValueChanged(OnPostChange)
128           Вызывает RowPropertyHandle->SetOnChildPropertyValuePreChange(OnPreChange)
129           Вызывает RowPropertyHandle->SetOnChildPropertyValueChanged(OnPostChange)
```

<a id="sym-583357"></a>

## FPCGEditableUserParameterDetails::CustomizeDetails::__anon09493f190102

Plugins/PCG/Source/PCGEditor/Private/Details/PCGEditableUserParameterDetails.cpp, строка 87 · function

```
FPCGEditableUserParameterDetails::CustomizeDetails::__anon09493f190102()
```

Лямбда AST · строки 87–98

```
86 Захват лямбды — [this]
88 Вызывает check(GEditor)
89 Если (GEditor->CanTransact())
91   Вызывает GEditor->BeginTransaction(LOCTEXT("EditGraphParameter", "Edit Graph Parameter"))
94 Если (CachedGraphInterface.IsValid())
96   Вызывает CachedGraphInterface->Modify()
```

<a id="sym-583358"></a>

## FPCGEditableUserParameterDetails::CustomizeDetails::__anon09493f190202

Plugins/PCG/Source/PCGEditor/Private/Details/PCGEditableUserParameterDetails.cpp, строка 101 · function

```
FPCGEditableUserParameterDetails::CustomizeDetails::__anon09493f190202()
```

Лямбда AST · строки 101–121

```
100 Захват лямбды — [this]
102 Вызывает check(GEditor)
103 Если (CachedGraphInterface.IsValid())
105   Объявляет — const FInstancedPropertyBag* CurrentUserParameters = CachedGraphInterface->GetMutableUserParametersStruct_Unsafe();
106   Если (CurrentUserParameters && CurrentUserParameters->FindPropertyDescByName(CachedPropertyDesc.Name))
108     Вызывает CachedGraphInterface->OnGraphParametersChanged(EPCGGraphParameterEvent::ValueModifiedLocally, CachedPropertyDesc.Name)
110   Иначе
110     Если (GEditor->IsTransactionActive())
112       Вызывает GEditor->CancelTransaction(0)
113       Завершает вызов без значения
117 Если (GEditor->IsTransactionActive())
119   Вызывает GEditor->EndTransaction()
```

<a id="sym-583359"></a>

## FPCGEditableUserParameterDetails::Tick

Plugins/PCG/Source/PCGEditor/Private/Details/PCGEditableUserParameterDetails.cpp, строка 137 · function

```
void FPCGEditableUserParameterDetails::Tick(float DeltaTime)
```

AST · строки 137–178

```
139 Если (!ensure(ParentDetailsView.IsValid()))
141   Завершает вызов без значения
145 Если (!CachedGraphInterface.IsValid() || !CachedPropertyDesc.CachedProperty)
149   Обновляет TimeUntilRefresh операцией -= с DeltaTime
150   Если (TimeUntilRefresh < 0.f)
152     Вызывает ParentDetailsView.Pin()->ForceRefresh()
153     Записывает в TimeUntilRefresh значение PCGEditableUserParameterDetailsConstants::RefreshTime
156   Завершает вызов без значения
160 Если (const FInstancedPropertyBag* UserParameters = CachedGraphInterface->GetMutableUserParametersStruct_Unsafe())
162   Объявляет — const UPropertyBag* PropertyBag = UserParameters->GetPropertyBagStruct();
163   Если (IsValid(PropertyBag))
165     Объявляет — const FPropertyBagPropertyDesc* PropertyDesc = PropertyBag->FindPropertyDescByName(CachedPropertyDesc.Name);
167     Если (!PropertyDesc || PropertyDesc->ID != CachedPropertyDesc.ID || !PropertyDesc->CompatibleType(CachedPropertyDesc) || !PropertyDesc->CachedProperty || !CachedPropertyDesc.CachedProperty || PropertyDesc->CachedProperty->GetOffset_ForInternal() != CachedPropertyDesc.CachedProperty->GetOffset_ForInternal())
174       Вызывает ParentDetailsView.Pin()->ForceRefresh()
```

<a id="sym-583360"></a>

## FPCGEditableUserParameterDetails::GetStatId

Plugins/PCG/Source/PCGEditor/Private/Details/PCGEditableUserParameterDetails.cpp, строка 180 · function

```
TStatId FPCGEditableUserParameterDetails::GetStatId() const
```

Передаёт управление RETURN_QUICK_DECLARE_CYCLE_STAT с аргументами FPCGEditableUserParameterDetails, STATGROUP_Tickables. Сам вызов записан как отдельная инструкция.

AST · строки 180–183

```
182 Вызывает RETURN_QUICK_DECLARE_CYCLE_STAT(FPCGEditableUserParameterDetails, STATGROUP_Tickables)
```

<a id="sym-583361"></a>

## FPCGGraphDetails::MakeInstance

Plugins/PCG/Source/PCGEditor/Private/Details/PCGGraphDetails.cpp, строка 20 · function

```
TSharedRef<IDetailCustomization> FPCGGraphDetails::MakeInstance()
```

AST · строки 20–23

```
22 Возвращает MakeShareable(new FPCGGraphDetails())
```

<a id="sym-583362"></a>

## FPCGGraphDetails::CustomizeDetails

Plugins/PCG/Source/PCGEditor/Private/Details/PCGGraphDetails.cpp, строка 25 · function

```
void FPCGGraphDetails::CustomizeDetails(IDetailLayoutBuilder & DetailBuilder)
```

AST · строки 25–167

```
27 Объявляет — TArray<TWeakObjectPtr<UObject>> ObjectsBeingCustomized;
28 Вызывает DetailBuilder.GetObjectsBeingCustomized(ObjectsBeingCustomized)
30 Вызывает SelectedGraphs.Empty()
32 Перебор — for (TWeakObjectPtr<UObject>& Object : ObjectsBeingCustomized)
34   Объявляет — UPCGGraph* Graph = Cast<UPCGGraph>(Object.Get());
35   Если (ensure(Graph))
37     Вызывает SelectedGraphs.Add(Graph)
41 Объявляет — TWeakPtr<const FPCGEditor> PCGEditorWeakPtr = nullptr;
42 Если (!ObjectsBeingCustomized.IsEmpty() && ObjectsBeingCustomized[0].IsValid())
44   Объявляет — const UPCGEditorGraph* PCGEditorGraph = nullptr;
46   Если (!SelectedGraphs.IsEmpty())
48     Записывает в PCGEditorGraph значение FPCGEditor::GetPCGEditorGraph(SelectedGraphs[0].Get())
50   Иначе
50     Если (const UPCGSettings* FirstSettings = Cast<UPCGSettings>(ObjectsBeingCustomized[0].Get()))
52       Записывает в PCGEditorGraph значение FPCGEditor::GetPCGEditorGraph(FirstSettings)
55   Записывает в PCGEditorWeakPtr значение PCGEditorGraph ? PCGEditorGraph->GetEditor() : nullptr
61 Объявляет — const TSharedPtr<IDetailsView> HostView = DetailBuilder.GetDetailsViewSharedPtr();
62 Объявляет — const bool bSuppressEditorActions = HostView.IsValid() && HostView->GetIdentifier() == FPCGGraphDetails::DiffViewIdentifier;
64 Если (PCGEditorWeakPtr.IsValid() && !bSuppressEditorActions)
68   Объявляет — IDetailCategoryBuilder& SettingsCategory = DetailBuilder.EditCategory(TEXT("Instance"));
70   Операция — SettingsCategory.AddCustomRow(FText::GetEmpty()) .Visibility( TAttribute<EVisibility>::CreateLambda( [PCGEditorWeakPtr] { const TSharedPtr<const FPCGEditor> PCGEditorSharedPtr = PCGEditorWeakPtr.Pin(); return (PCGEditorSharedPtr.IsValid() && PCGEditorSharedPtr->IsPanelCurrentlyOpen(PCGEditorTabs::UserParamsID)) ? EVisibility::Collapsed : EVisibility::Visible; })) .ValueContent() .MaxDesiredWidth(120.f) [ SNew(SHorizontalBox) + SHorizontalBox::Slot() .AutoWidth() .Padding(2.0f, 0.0f) .VAlign(VAlign_Fill) [ SNew(SButton) .OnClicked_Lambda( [PCGEditorWeakPtr]() -> FReply { if (const TSharedPtr<const FPCGEditor> SharedPtr = PCGEditorWeakPtr.Pin()) { SharedPtr->BringFocusToPanel(PCGEditorTabs::UserParamsID); } return FReply::Handled(); }) .ToolTipText(LOCTEXT("OpenGraphParamPanelTooltip", "Opens the Graph Parameters Panel.")) [ SNew(STextBlock) .Font(IDetailLayoutBuilder::GetDetailFont()) .Text(LOCTEXT("OpenGraphParamPanelButtonText", "Open Graph Parameters")) ] ] ]
108   Если (!Algo::AnyOf(SelectedGraphs, [](const TWeakObjectPtr<UPCGGraph> Graph) { return !Graph.IsValid() || Graph->IsStandaloneGraph() || Graph->IsEmbeddedSubgraph(); }))
110     Объявляет — IDetailCategoryBuilder& DebugCategory = DetailBuilder.EditCategory(TEXT("Debug"));
112     Операция — DebugCategory.AddCustomRow(FText::GetEmpty()) .ValueContent() .MaxDesiredWidth(120.f) [ SNew(SHorizontalBox) + SHorizontalBox::Slot() .AutoWidth() .Padding(2.0f, 0.0f) .VAlign(VAlign_Fill) [ SNew(SButton) .OnClicked_Lambda( [PCGEditorWeakPtr]() -> FReply { if (const TSharedPtr<const FPCGEditor> PCGEditor = PCGEditorWeakPtr.Pin()) { PCGEditor->OnDeterminismGraphTest(); } return FReply::Handled(); }) .IsEnabled_Lambda( [PCGEditorWeakPtr]() -> bool { if (const TSharedPtr<const FPCGEditor> PCGEditor = PCGEditorWeakPtr.Pin()) { return PCGEditor->CanRunDeterminismGraphTest(); } return false; }) .ToolTipText(LOCTEXT("RunGraphDeterminismTestTooltip", "Runs the graph-level determinism test on the currently selected debug object.")) [ SNew(STextBlock) .Font(IDetailLayoutBuilder::GetDetailFont()) .Text(LOCTEXT("RunGraphDeterminism", "Run Determinism Test")) ] ] ]
154 Объявляет — const FName PCGCategoryName("PCG");
155 Объявляет — IDetailCategoryBuilder& PCGCategory = DetailBuilder.EditCategory(PCGCategoryName);
157 Объявляет — TArray<TSharedRef<IPropertyHandle>> AllProperties;
158 Объявляет — bool bSimpleProperties = true;
159 Объявляет — bool bAdvancedProperties = false;
161 Вызывает PCGCategory.GetDefaultProperties(AllProperties, bSimpleProperties, bAdvancedProperties)
163 Перебор — for (TSharedRef<IPropertyHandle>& Property : AllProperties)
165   Вызывает PCGCategory.AddProperty(Property)
```

<a id="sym-583363"></a>

## FPCGGraphDetails::CustomizeDetails::__anoneea6f5710102

Plugins/PCG/Source/PCGEditor/Private/Details/PCGGraphDetails.cpp, строка 74 · function

```
FPCGGraphDetails::CustomizeDetails::__anoneea6f5710102
```

Лямбда AST · строки 74–77

```
73 Захват лямбды — [PCGEditorWeakPtr]
75 Объявляет — const TSharedPtr<const FPCGEditor> PCGEditorSharedPtr = PCGEditorWeakPtr.Pin();
76 Возвращает (PCGEditorSharedPtr.IsValid() && PCGEditorSharedPtr->IsPanelCurrentlyOpen(PCGEditorTabs::UserParamsID)) ? EVisibility::Collapsed : EVisibility::Visible
```

<a id="sym-583364"></a>

## FPCGGraphDetails::CustomizeDetails::__anoneea6f5710202

Plugins/PCG/Source/PCGEditor/Private/Details/PCGGraphDetails.cpp, строка 90 · function

```
FReply FPCGGraphDetails::CustomizeDetails::__anoneea6f5710202()
```

Лямбда AST · строки 90–97

```
89 Захват лямбды — [PCGEditorWeakPtr]
91 Если (const TSharedPtr<const FPCGEditor> SharedPtr = PCGEditorWeakPtr.Pin())
93   Вызывает SharedPtr->BringFocusToPanel(PCGEditorTabs::UserParamsID)
96 Возвращает FReply::Handled()
```

<a id="sym-583365"></a>

## FPCGGraphDetails::CustomizeDetails::__anoneea6f5710302

Plugins/PCG/Source/PCGEditor/Private/Details/PCGGraphDetails.cpp, строка 108 · function

```
FPCGGraphDetails::CustomizeDetails::__anoneea6f5710302(const TWeakObjectPtr<UPCGGraph> Graph)
```

Лямбда AST · строки 108–108

```
108 Захват лямбды — []
108 Возвращает !Graph.IsValid() || Graph->IsStandaloneGraph() || Graph->IsEmbeddedSubgraph()
```

<a id="sym-583366"></a>

## FPCGGraphDetails::CustomizeDetails::__anoneea6f5710402

Plugins/PCG/Source/PCGEditor/Private/Details/PCGGraphDetails.cpp, строка 125 · function

```
FReply FPCGGraphDetails::CustomizeDetails::__anoneea6f5710402()
```

Лямбда AST · строки 125–132

```
124 Захват лямбды — [PCGEditorWeakPtr]
126 Если (const TSharedPtr<const FPCGEditor> PCGEditor = PCGEditorWeakPtr.Pin())
128   Вызывает PCGEditor->OnDeterminismGraphTest()
131 Возвращает FReply::Handled()
```

<a id="sym-583367"></a>

## FPCGGraphDetails::CustomizeDetails::__anoneea6f5710502

Plugins/PCG/Source/PCGEditor/Private/Details/PCGGraphDetails.cpp, строка 135 · function

```
bool FPCGGraphDetails::CustomizeDetails::__anoneea6f5710502()
```

Лямбда AST · строки 135–142

```
134 Захват лямбды — [PCGEditorWeakPtr]
136 Если (const TSharedPtr<const FPCGEditor> PCGEditor = PCGEditorWeakPtr.Pin())
138   Возвращает PCGEditor->CanRunDeterminismGraphTest()
141 Возвращает false
```

<a id="sym-583368"></a>

## FPCGGraphInstanceDetails::MakeInstance

Plugins/PCG/Source/PCGEditor/Private/Details/PCGGraphInstanceDetails.cpp, строка 20 · function

```
TSharedRef<IDetailCustomization> FPCGGraphInstanceDetails::MakeInstance()
```

AST · строки 20–23

```
22 Возвращает MakeShareable(new FPCGGraphInstanceDetails())
```

<a id="sym-583369"></a>

## FPCGGraphInstanceDetails::CustomizeDetails

Plugins/PCG/Source/PCGEditor/Private/Details/PCGGraphInstanceDetails.cpp, строка 25 · function

```
void FPCGGraphInstanceDetails::CustomizeDetails(IDetailLayoutBuilder & DetailBuilder)
```

AST · строки 25–65

```
27 Объявляет — const FName InstanceCategoryName("Instance");
28 Объявляет — IDetailCategoryBuilder& InstanceCategory = DetailBuilder.EditCategory(InstanceCategoryName);
30 Объявляет — FDetailWidgetRow& NewRow = InstanceCategory.AddCustomRow(FText::GetEmpty());
32 Объявляет — TArray<TWeakObjectPtr<UObject>> ObjectsBeingCustomized;
33 Вызывает DetailBuilder.GetObjectsBeingCustomized(ObjectsBeingCustomized)
35 Перебор — for (const TWeakObjectPtr<UObject>& Object : ObjectsBeingCustomized)
37   Объявляет — UPCGGraphInstance* GraphInstance = Cast<UPCGGraphInstance>(Object.Get());
38   Если (ensure(GraphInstance))
40     Вызывает SelectedGraphInstances.Add(GraphInstance)
44 Если (SelectedGraphInstances.Num() == 1 && SelectedGraphInstances[0]->CanSaveAsAsset())
46   Операция — NewRow.ValueContent() .MaxDesiredWidth(120.f) [ SNew(SHorizontalBox) + SHorizontalBox::Slot() .AutoWidth() .Padding(4.0f) [ SNew(SButton) .OnClicked(this, &FPCGGraphInstanceDetails::OnSaveInstanceClicked) .IsEnabled_Raw(this, &FPCGGraphInstanceDetails::SaveInstanceButtonEnabled) [ SNew(STextBlock) .Font(IDetailLayoutBuilder::GetDetailFont()) .Text(LOCTEXT("SaveInstanceButton", "Save Instance")) ] ] ]
```

<a id="sym-583370"></a>

## FPCGGraphInstanceDetails::SaveInstanceButtonEnabled

Plugins/PCG/Source/PCGEditor/Private/Details/PCGGraphInstanceDetails.cpp, строка 67 · function

```
bool FPCGGraphInstanceDetails::SaveInstanceButtonEnabled() const
```

AST · строки 67–71

```
69 Объявляет — const UPCGGraphInstance* GraphInstance = !SelectedGraphInstances.IsEmpty() ? SelectedGraphInstances[0].Get() : nullptr;
70 Возвращает (GraphInstance && GraphInstance->Graph)
```

<a id="sym-583371"></a>

## FPCGGraphInstanceDetails::OnSaveInstanceClicked

Plugins/PCG/Source/PCGEditor/Private/Details/PCGGraphInstanceDetails.cpp, строка 73 · function

```
FReply FPCGGraphInstanceDetails::OnSaveInstanceClicked()
```

AST · строки 73–108

```
75 Объявляет — const UPCGGraphInstance* GraphInstance = !SelectedGraphInstances.IsEmpty() ? SelectedGraphInstances[0].Get() : nullptr;
77 Если (!GraphInstance || !IsValid(GraphInstance) || !GraphInstance->Graph)
79   Возвращает FReply::Handled()
82 Объявляет — IAssetTools& AssetTools = FModuleManager::Get().LoadModuleChecked<FAssetToolsModule>("AssetTools").Get();
83 Объявляет — UPCGGraphInstanceFactory* Factory = NewObject<UPCGGraphInstanceFactory>();
85 Объявляет — FString NewPackageName;
86 Объявляет — FString NewAssetName;
87 Вызывает PCGEditorUtils::GetParentPackagePathAndUniqueName(GraphInstance, LOCTEXT("NewPCGGraphInstanceAsset", "NewPCGGraphInstance").ToString(), NewPackageName, NewAssetName)
90 Объявляет — UPCGGraphInterface* Graph = GraphInstance->Graph;
91 Объявляет — FPCGOverrideInstancedPropertyBag Overrides = GraphInstance->ParametersOverrides;
93 Объявляет — UPCGGraphInstance* NewPCGGraphInstance = Cast<UPCGGraphInstance>(AssetTools.CreateAssetWithDialog(NewAssetName, NewPackageName, GraphInstance->GetClass(), Factory, "PCGEditor_SaveGraphInstance"));
95 Если (NewPCGGraphInstance == nullptr)
97   Вызывает UE_LOGF(LogPCGEditor, Warning, "Graph instance asset creation was aborted or failed, abort.")
98   Возвращает FReply::Handled()
101 Вызывает NewPCGGraphInstance->SetGraph(Graph)
102 Записывает в NewPCGGraphInstance->ParametersOverrides значение std::move(Overrides)
105 Вызывает UEditorAssetLibrary::SaveLoadedAsset(NewPCGGraphInstance)
107 Возвращает FReply::Handled()
```

<a id="sym-583372"></a>

## PCGOverrideInstancedPropertyBagDataDetails::HasMissingType

Plugins/PCG/Source/PCGEditor/Private/Details/PCGInstancedPropertyBagOverrideDetails.cpp, строка 25 · function

```
bool PCGOverrideInstancedPropertyBagDataDetails::HasMissingType(const TSharedPtr<IPropertyHandle> & PropertyHandle)
```

AST · строки 25–49

```
27 Если (!PropertyHandle)
29   Возвращает false
33 Если (FStructProperty* StructProperty = CastField<FStructProperty>(PropertyHandle->GetProperty()))
35   Возвращает StructProperty->Struct == FPropertyBagMissingStruct::StaticStruct()
38 Если (FObjectPropertyBase* ObjectProperty = CastField<FObjectPropertyBase>(PropertyHandle->GetProperty()))
40   Возвращает ObjectProperty->PropertyClass == UPropertyBagMissingObject::StaticClass()
43 Если (FEnumProperty* EnumProperty = CastField<FEnumProperty>(PropertyHandle->GetProperty()))
45   Возвращает EnumProperty->GetEnum() == StaticEnum<EPropertyBagMissingEnum>()
48 Возвращает false
```

<a id="sym-583373"></a>

## FPCGOverrideInstancedPropertyBagDetails::MakeInstance

Plugins/PCG/Source/PCGEditor/Private/Details/PCGInstancedPropertyBagOverrideDetails.cpp, строка 52 · function

```
TSharedRef<IPropertyTypeCustomization> FPCGOverrideInstancedPropertyBagDetails::MakeInstance()
```

Возвращает результат MakeShareable с аргументами new FPCGOverrideInstancedPropertyBagDetails. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 52–55

```
54 Возвращает MakeShareable(new FPCGOverrideInstancedPropertyBagDetails)
```

<a id="sym-583374"></a>

## FPCGOverrideInstancedPropertyBagDetails::CustomizeHeader

Plugins/PCG/Source/PCGEditor/Private/Details/PCGInstancedPropertyBagOverrideDetails.cpp, строка 57 · function

```
void FPCGOverrideInstancedPropertyBagDetails::CustomizeHeader(TSharedRef<IPropertyHandle> InPropertyHandle,FDetailWidgetRow & InHeaderRow,IPropertyTypeCustomizationUtils & InCustomizationUtils)
```

AST · строки 57–66

```
59 Записывает в PropertyHandle значение InPropertyHandle
61 Операция — InHeaderRow .NameContent() [ InPropertyHandle->CreatePropertyNameWidget() ]
```

<a id="sym-583375"></a>

## FPCGOverrideInstancedPropertyBagDetails::CustomizeChildren

Plugins/PCG/Source/PCGEditor/Private/Details/PCGInstancedPropertyBagOverrideDetails.cpp, строка 68 · function

```
void FPCGOverrideInstancedPropertyBagDetails::CustomizeChildren(TSharedRef<IPropertyHandle> InPropertyHandle,IDetailChildrenBuilder & InChildrenBuilder,IPropertyTypeCustomizationUtils & InCustomizationUtils)
```

AST · строки 68–80

```
70 Объявляет — TSharedPtr<IPropertyHandle> InstancedPropertyBagHandle = PropertyHandle.IsValid() ? PropertyHandle->GetChildHandle(TEXT("Parameters")) : nullptr;
73 Если (PropertyHandle.IsValid() && PropertyHandle->HasMetaData(UE::StructUtils::Metadata::PropertyBagSchemaClassName) && InstancedPropertyBagHandle.IsValid())
75   Вызывает InstancedPropertyBagHandle->SetInstanceMetaData(UE::StructUtils::Metadata::PropertyBagSchemaClassName, *PropertyHandle->GetMetaData(UE::StructUtils::Metadata::PropertyBagSchemaClassName))
78 Объявляет — const TSharedRef<FPCGOverrideInstancedPropertyBagDataDetails> InstanceDetails = MakeShared<FPCGOverrideInstancedPropertyBagDataDetails>(InstancedPropertyBagHandle, InCustomizationUtils.GetPropertyUtilities());
79 Вызывает InChildrenBuilder.AddCustomBuilder(InstanceDetails)
```

<a id="sym-583376"></a>

## FPCGOverrideInstancedPropertyBagDataDetails::FPCGOverrideInstancedPropertyBagDataDetails

Plugins/PCG/Source/PCGEditor/Private/Details/PCGInstancedPropertyBagOverrideDetails.cpp, строка 82 · function

```
FPCGOverrideInstancedPropertyBagDataDetails::FPCGOverrideInstancedPropertyBagDataDetails(TSharedPtr<IPropertyHandle> InStructProperty,const TSharedPtr<IPropertyUtilities> & InPropUtils)
```

AST · строки 82–112

```
83 Инициализирует — : FPropertyBagInstanceDataDetails( FConstructParams{ .BagStructProperty = InStructProperty.IsValid() ? InStructProperty : nullptr, .PropUtils = InPropUtils, .ChildRowFeatures = EPropertyBagChildRowFeatures::Fixed })
90 Если (InStructProperty.IsValid())
94   Объявляет — TSharedPtr<IPropertyHandle> ParentProperty = InStructProperty->GetParentHandle();
95   Если (ParentProperty.IsValid())
97     Записывает в PropertiesIDsOverriddenHandle значение ParentProperty->GetChildHandle(GET_MEMBER_NAME_CHECKED(FPCGOverrideInstancedPropertyBag, PropertiesIDsOverridden))
100   Объявляет — TArray<UObject*> OuterObjects;
101   Вызывает InStructProperty->GetOuterObjects(OuterObjects)
103   Если (!OuterObjects.IsEmpty())
105     Записывает в Owner значение Cast<UPCGGraphInstance>(OuterObjects[0])
106     Если (Owner.IsValid())
108       Записывает в SettingsOwner значение Cast<UPCGSettings>(Owner->GetOuter())
```

<a id="sym-583377"></a>

## FPCGOverrideInstancedPropertyBagDataDetails::~FPCGOverrideInstancedPropertyBagDataDetails

Plugins/PCG/Source/PCGEditor/Private/Details/PCGInstancedPropertyBagOverrideDetails.cpp, строка 114 · function

```
FPCGOverrideInstancedPropertyBagDataDetails::~FPCGOverrideInstancedPropertyBagDataDetails()
```

Передаёт управление PCGDelegates::OnInstancedPropertyBagLayoutChanged.RemoveAll с аргументами this. Сам вызов записан как отдельная инструкция.

AST · строки 114–117

```
116 Вызывает PCGDelegates::OnInstancedPropertyBagLayoutChanged.RemoveAll(this)
```

<a id="sym-583378"></a>

## FPCGOverrideInstancedPropertyBagDataDetails::GenerateHeaderRowContent

Plugins/PCG/Source/PCGEditor/Private/Details/PCGInstancedPropertyBagOverrideDetails.cpp, строка 119 · function

```
void FPCGOverrideInstancedPropertyBagDataDetails::GenerateHeaderRowContent(FDetailWidgetRow & NodeRow)
```

AST · строки 119–124

```
121 Вызывает FInstancedStructDataDetails::GenerateHeaderRowContent(NodeRow)
123 Вызывает PCGDelegates::OnInstancedPropertyBagLayoutChanged.AddSP(this, &FPCGOverrideInstancedPropertyBagDataDetails::OnStructChange)
```

<a id="sym-583379"></a>

## FPCGOverrideInstancedPropertyBagDataDetails::IsResetVisible

Plugins/PCG/Source/PCGEditor/Private/Details/PCGInstancedPropertyBagOverrideDetails.cpp, строка 126 · function

```
EVisibility FPCGOverrideInstancedPropertyBagDataDetails::IsResetVisible(TSharedPtr<IPropertyHandle> InPropertyHandle) const
```

AST · строки 126–129

```
128 Возвращает (Owner.IsValid() ? Owner->IsPropertyOverriddenAndNotDefault(InPropertyHandle->GetProperty()) : false) ? EVisibility::Visible : EVisibility::Hidden
```

<a id="sym-583380"></a>

## FPCGOverrideInstancedPropertyBagDataDetails::OnResetToDefaultValue

Plugins/PCG/Source/PCGEditor/Private/Details/PCGInstancedPropertyBagOverrideDetails.cpp, строка 131 · function

```
FReply FPCGOverrideInstancedPropertyBagDataDetails::OnResetToDefaultValue(TSharedPtr<IPropertyHandle> InPropertyHandle) const
```

AST · строки 131–150

```
133 Если (!InPropertyHandle.IsValid() || !InPropertyHandle->GetProperty())
135   Возвращает FReply::Handled()
138 Если (Owner.IsValid())
140   Объявляет — bool bHasChanged = false;
141   Объявляет — FString DefaultValue = Owner->GetDefaultPropertyValueForEditor(InPropertyHandle->GetProperty(), bHasChanged);
142   Если (bHasChanged)
144     Объявляет — FScopedTransaction Transaction(FText::Format(LOCTEXT("OnResetToDefaultValue", "Reset Override for {0}"), FText::FromName(InPropertyHandle->GetProperty()->GetFName())));
145     Вызывает InPropertyHandle->SetPerObjectValues({std::move(DefaultValue)})
149 Возвращает FReply::Handled()
```

<a id="sym-583381"></a>

## FPCGOverrideInstancedPropertyBagDataDetails::IsPropertyOverriddenByPin

Plugins/PCG/Source/PCGEditor/Private/Details/PCGInstancedPropertyBagOverrideDetails.cpp, строка 152 · function

```
bool FPCGOverrideInstancedPropertyBagDataDetails::IsPropertyOverriddenByPin(TSharedPtr<IPropertyHandle> InPropertyHandle) const
```

AST · строки 152–155

```
154 Возвращает InPropertyHandle.IsValid() && SettingsOwner.IsValid() && SettingsOwner->IsPropertyOverriddenByPin(InPropertyHandle->GetProperty())
```

<a id="sym-583382"></a>

## FPCGOverrideInstancedPropertyBagDataDetails::OnChildRowAdded

Plugins/PCG/Source/PCGEditor/Private/Details/PCGInstancedPropertyBagOverrideDetails.cpp, строка 157 · function

```
void FPCGOverrideInstancedPropertyBagDataDetails::OnChildRowAdded(IDetailPropertyRow & ChildRow)
```

AST · строки 157–248

```
159 Если (!Owner.IsValid() || !PropertiesIDsOverriddenHandle.IsValid())
161   Завершает вызов без значения
164 Объявляет — TSharedPtr<IPropertyHandle> ChildPropertyHandle = ChildRow.GetPropertyHandle();
165 Если (!ChildPropertyHandle.IsValid())
167   Завершает вызов без значения
170 Вызывает ChildPropertyHandle->SetInstanceMetaData("NoResetToDefault", "true")
172 Объявляет — TSharedPtr<SWidget> NameWidget;
173 Объявляет — TSharedPtr<SWidget> ValueWidget;
174 Объявляет — FDetailWidgetRow Row;
175 Вызывает ChildRow.GetDefaultWidgets(NameWidget, ValueWidget, Row)
177 Операция — ChildRow .CustomWidget(/*bShowChildren*/true) .NameContent() [ SNew(SHorizontalBox) // Error icon + SHorizontalBox::Slot() .AutoWidth() .HAlign(HAlign_Right) .VAlign(VAlign_Center) .Padding(0, 0, 2, 0) [ SNew(SBox) .WidthOverride(12) .HeightOverride(12) [ SNew(SImage) .ToolTipText(LOCTEXT("MissingType", "The property is missing type. The Struct, Enum, or Object may have been removed.")) .Visibility_Lambda([ChildPropertyHandle]() { return PCGOverrideInstancedPropertyBagDataDetails::HasMissingType(ChildPropertyHandle) ? EVisibility::Visible : EVisibility::Collapsed; }) .Image(FAppStyle::GetBrush("Icons.Error")) ] ] // Name + SHorizontalBox::Slot() .AutoWidth() [ NameWidget.ToSharedRef() ] ] .ValueContent() [ ValueWidget.ToSharedRef() ] .ExtensionContent() [ SNew(SButton) .IsFocusable(false) .ToolTipText(LOCTEXT("ResetButtonTooltip", "Reset property value to its default value, defined by the parent.")) .ButtonStyle(FAppStyle::Get(), "SimpleButton") .ContentPadding(0) .Visibility_Lambda([this, ChildPropertyHandle]() { return IsResetVisible(ChildPropertyHandle); }) .OnClicked_Lambda([this, ChildPropertyHandle]() { return OnResetToDefaultValue(ChildPropertyHandle); }) .Content() [ SNew(SImage) .Image(FAppStyle::GetBrush("PropertyWindow.DiffersFromDefault")) .ColorAndOpacity(FSlateColor::UseForeground()) ] ]
231 Объявляет — TAttribute<bool> EditConditionValue = TAttribute<bool>::CreateLambda([this, ChildPropertyHandle]() -> bool { return Owner.IsValid() && Owner->IsPropertyOverridden(ChildPropertyHandle->GetProperty()) && !IsPropertyOverriddenByPin(ChildPropertyHandle); });
232 Объявляет — FOnBooleanValueChanged OnEditConditionChanged = FOnBooleanValueChanged::CreateLambda([this, ChildPropertyHandle](bool bNewValue) { //We have to go through ImportText for the whole propagation to happen if (Owner.IsValid()) { bool bHasChanged = false; FString NewValue = Owner->ExportOverriddenPropertyIdsChangeForEditor(ChildPropertyHandle->GetProperty(), bNewValue, bHasChanged); if (bHasChanged) { FScopedTransaction Transaction(FText::Format(LOCTEXT("OnCheckStateChanged", "Change Override for {0}"), FText::FromName(ChildPropertyHandle->GetProperty()->GetFName()))); PropertiesIDsOverriddenHandle->SetPerObjectValues({std::move(NewValue)}); } } });
247 Вызывает ChildRow.EditCondition(std::move(EditConditionValue), std::move(OnEditConditionChanged))
```

<a id="sym-583383"></a>

## FPCGOverrideInstancedPropertyBagDataDetails::OnChildRowAdded::__anon37c4c0870102

Plugins/PCG/Source/PCGEditor/Private/Details/PCGInstancedPropertyBagOverrideDetails.cpp, строка 196 · function

```
FPCGOverrideInstancedPropertyBagDataDetails::OnChildRowAdded::__anon37c4c0870102()
```

Лямбда AST · строки 196–198

```
195 Захват лямбды — [ChildPropertyHandle]
197 Возвращает PCGOverrideInstancedPropertyBagDataDetails::HasMissingType(ChildPropertyHandle) ? EVisibility::Visible : EVisibility::Collapsed
```

<a id="sym-583384"></a>

## FPCGOverrideInstancedPropertyBagDataDetails::OnChildRowAdded::__anon37c4c0870202

Plugins/PCG/Source/PCGEditor/Private/Details/PCGInstancedPropertyBagOverrideDetails.cpp, строка 220 · function

```
FPCGOverrideInstancedPropertyBagDataDetails::OnChildRowAdded::__anon37c4c0870202()
```

Лямбда AST · строки 220–220

```
220 Захват лямбды — [this, ChildPropertyHandle]
220 Возвращает IsResetVisible(ChildPropertyHandle)
```

<a id="sym-583385"></a>

## FPCGOverrideInstancedPropertyBagDataDetails::OnChildRowAdded::__anon37c4c0870302

Plugins/PCG/Source/PCGEditor/Private/Details/PCGInstancedPropertyBagOverrideDetails.cpp, строка 221 · function

```
FPCGOverrideInstancedPropertyBagDataDetails::OnChildRowAdded::__anon37c4c0870302()
```

Лямбда AST · строки 221–221

```
221 Захват лямбды — [this, ChildPropertyHandle]
221 Возвращает OnResetToDefaultValue(ChildPropertyHandle)
```

<a id="sym-583386"></a>

## FPCGOverrideInstancedPropertyBagDataDetails::OnChildRowAdded::__anon37c4c0870402

Plugins/PCG/Source/PCGEditor/Private/Details/PCGInstancedPropertyBagOverrideDetails.cpp, строка 231 · function

```
bool FPCGOverrideInstancedPropertyBagDataDetails::OnChildRowAdded::__anon37c4c0870402()
```

Лямбда AST · строки 231–231

```
231 Захват лямбды — [this, ChildPropertyHandle]
231 Возвращает Owner.IsValid() && Owner->IsPropertyOverridden(ChildPropertyHandle->GetProperty()) && !IsPropertyOverriddenByPin(ChildPropertyHandle)
```

<a id="sym-583387"></a>

## FPCGOverrideInstancedPropertyBagDataDetails::OnChildRowAdded::__anon37c4c0870502

Plugins/PCG/Source/PCGEditor/Private/Details/PCGInstancedPropertyBagOverrideDetails.cpp, строка 233 · function

```
FPCGOverrideInstancedPropertyBagDataDetails::OnChildRowAdded::__anon37c4c0870502(bool bNewValue)
```

Лямбда AST · строки 233–245

```
232 Захват лямбды — [this, ChildPropertyHandle]
235 Если (Owner.IsValid())
237   Объявляет — bool bHasChanged = false;
238   Объявляет — FString NewValue = Owner->ExportOverriddenPropertyIdsChangeForEditor(ChildPropertyHandle->GetProperty(), bNewValue, bHasChanged);
239   Если (bHasChanged)
241     Объявляет — FScopedTransaction Transaction(FText::Format(LOCTEXT("OnCheckStateChanged", "Change Override for {0}"), FText::FromName(ChildPropertyHandle->GetProperty()->GetFName())));
242     Вызывает PropertiesIDsOverriddenHandle->SetPerObjectValues({std::move(NewValue)})
```

<a id="sym-583388"></a>

## FPCGOverrideInstancedPropertyBagDetails::MakeInstance

Plugins/PCG/Source/PCGEditor/Private/Details/PCGInstancedPropertyBagOverrideDetails.h, строка 23 · prototype

```
TSharedRef<IPropertyTypeCustomization> FPCGOverrideInstancedPropertyBagDetails::MakeInstance()
```

[Разбор связанной реализации](symbols-0584.md#sym-583373)

Комментарий исходника

```
Makes a new instance of this detail layout class for a specific detail view requesting it
```

<a id="sym-583389"></a>

## FPCGOverrideInstancedPropertyBagDetails::CustomizeHeader

Plugins/PCG/Source/PCGEditor/Private/Details/PCGInstancedPropertyBagOverrideDetails.h, строка 26 · prototype

```
void FPCGOverrideInstancedPropertyBagDetails::CustomizeHeader(TSharedRef<IPropertyHandle> InPropertyHandle,FDetailWidgetRow & InHeaderRow,IPropertyTypeCustomizationUtils & InCustomizationUtils)
```

[Разбор связанной реализации](symbols-0584.md#sym-583374)

Комментарий исходника

```
~Begin IPropertyTypeCustomization interface
```

<a id="sym-583390"></a>

## FPCGOverrideInstancedPropertyBagDetails::CustomizeChildren

Plugins/PCG/Source/PCGEditor/Private/Details/PCGInstancedPropertyBagOverrideDetails.h, строка 27 · prototype

```
void FPCGOverrideInstancedPropertyBagDetails::CustomizeChildren(TSharedRef<IPropertyHandle> InPropertyHandle,IDetailChildrenBuilder & InChildrenBuilder,IPropertyTypeCustomizationUtils & InCustomizationUtils)
```

[Разбор связанной реализации](symbols-0584.md#sym-583375)

<a id="sym-583391"></a>

## FPCGOverrideInstancedPropertyBagDataDetails::FPCGOverrideInstancedPropertyBagDataDetails

Plugins/PCG/Source/PCGEditor/Private/Details/PCGInstancedPropertyBagOverrideDetails.h, строка 36 · prototype

```
FPCGOverrideInstancedPropertyBagDataDetails::FPCGOverrideInstancedPropertyBagDataDetails(TSharedPtr<IPropertyHandle> InStructProperty,const TSharedPtr<IPropertyUtilities> & InPropUtils)
```

[Разбор связанной реализации](symbols-0584.md#sym-583376)

<a id="sym-583392"></a>

## FPCGOverrideInstancedPropertyBagDataDetails::OnChildRowAdded

Plugins/PCG/Source/PCGEditor/Private/Details/PCGInstancedPropertyBagOverrideDetails.h, строка 38 · prototype

```
void FPCGOverrideInstancedPropertyBagDataDetails::OnChildRowAdded(IDetailPropertyRow & ChildRow)
```

[Разбор связанной реализации](symbols-0584.md#sym-583382)

<a id="sym-583393"></a>

## FPCGOverrideInstancedPropertyBagDataDetails::OnResetToDefaultValue

Plugins/PCG/Source/PCGEditor/Private/Details/PCGInstancedPropertyBagOverrideDetails.h, строка 41 · prototype

```
FReply FPCGOverrideInstancedPropertyBagDataDetails::OnResetToDefaultValue(TSharedPtr<IPropertyHandle> InPropertyHandle) const
```

[Разбор связанной реализации](symbols-0584.md#sym-583380)

<a id="sym-583394"></a>

## FPCGOverrideInstancedPropertyBagDataDetails::IsResetVisible

Plugins/PCG/Source/PCGEditor/Private/Details/PCGInstancedPropertyBagOverrideDetails.h, строка 42 · prototype

```
EVisibility FPCGOverrideInstancedPropertyBagDataDetails::IsResetVisible(TSharedPtr<IPropertyHandle> InPropertyHandle) const
```

[Разбор связанной реализации](symbols-0584.md#sym-583379)

<a id="sym-583395"></a>

## FPCGOverrideInstancedPropertyBagDataDetails::IsPropertyOverriddenByPin

Plugins/PCG/Source/PCGEditor/Private/Details/PCGInstancedPropertyBagOverrideDetails.h, строка 43 · prototype

```
bool FPCGOverrideInstancedPropertyBagDataDetails::IsPropertyOverriddenByPin(TSharedPtr<IPropertyHandle> InPropertyHandle) const
```

[Разбор связанной реализации](symbols-0584.md#sym-583381)

<a id="sym-583396"></a>

## FPCGOverrideInstancedPropertyBagDataDetails::~FPCGOverrideInstancedPropertyBagDataDetails

Plugins/PCG/Source/PCGEditor/Private/Details/PCGInstancedPropertyBagOverrideDetails.h, строка 50 · prototype

```
FPCGOverrideInstancedPropertyBagDataDetails::~FPCGOverrideInstancedPropertyBagDataDetails()
```

[Разбор связанной реализации](symbols-0584.md#sym-583377)

<a id="sym-583397"></a>

## FPCGOverrideInstancedPropertyBagDataDetails::GenerateHeaderRowContent

Plugins/PCG/Source/PCGEditor/Private/Details/PCGInstancedPropertyBagOverrideDetails.h, строка 52 · prototype

```
void FPCGOverrideInstancedPropertyBagDataDetails::GenerateHeaderRowContent(FDetailWidgetRow & NodeRow)
```

[Разбор связанной реализации](symbols-0584.md#sym-583378)

<a id="sym-583398"></a>

## FPCGOverrideInstancedPropertyBagDataDetails::OnStructChange

Plugins/PCG/Source/PCGEditor/Private/Details/PCGInstancedPropertyBagOverrideDetails.h, строка 53 · function

```
void FPCGOverrideInstancedPropertyBagDataDetails::OnStructChange(const FInstancedPropertyBag & Instance)
```

AST · строки 53–61

```
56 Объявляет — const UPCGGraphInstance* OwnerPtr = Owner.Get();
57 Если (IsValid(OwnerPtr) && OwnerPtr->GetUserParametersStruct() == &Instance)
59   Вызывает OnStructLayoutChanges()
```

<a id="sym-583399"></a>

## FPCGInteractiveToolSettingsDetails::MakeInstance

Plugins/PCG/Source/PCGEditor/Private/Details/PCGInteractiveToolSettingsDetails.cpp, строка 18 · function

```
TSharedRef<IDetailCustomization> FPCGInteractiveToolSettingsDetails::MakeInstance()
```

AST · строки 18–23

```
20 Объявляет — TSharedRef<FPCGInteractiveToolSettingsDetails> Customization = MakeShared<FPCGInteractiveToolSettingsDetails>();
21 Вызывает Customization->RegisterDelegates()
22 Возвращает Customization
```

<a id="sym-583400"></a>

## FPCGInteractiveToolSettingsDetails::FPCGInteractiveToolSettingsDetails

Plugins/PCG/Source/PCGEditor/Private/Details/PCGInteractiveToolSettingsDetails.cpp, строка 25 · function

```
FPCGInteractiveToolSettingsDetails::FPCGInteractiveToolSettingsDetails()
```

AST · строки 25–27

```
26 Пустое тело функции.
```

<a id="sym-583401"></a>

## FPCGInteractiveToolSettingsDetails::~FPCGInteractiveToolSettingsDetails

Plugins/PCG/Source/PCGEditor/Private/Details/PCGInteractiveToolSettingsDetails.cpp, строка 29 · function

```
FPCGInteractiveToolSettingsDetails::~FPCGInteractiveToolSettingsDetails()
```

Передаёт управление UnregisterDelegates без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 29–32

```
31 Вызывает UnregisterDelegates()
```

<a id="sym-583402"></a>

## FPCGInteractiveToolSettingsDetails::RegisterDelegates

Plugins/PCG/Source/PCGEditor/Private/Details/PCGInteractiveToolSettingsDetails.cpp, строка 34 · function

```
void FPCGInteractiveToolSettingsDetails::RegisterDelegates()
```

Передаёт управление FCoreUObjectDelegates::OnObjectPropertyChanged.AddSP с аргументами this, &FPCGInteractiveToolSettingsDetails::Rebuild. Сам вызов записан как отдельная инструкция.

AST · строки 34–37

```
36 Вызывает FCoreUObjectDelegates::OnObjectPropertyChanged.AddSP(this, &FPCGInteractiveToolSettingsDetails::Rebuild)
```

<a id="sym-583403"></a>

## FPCGInteractiveToolSettingsDetails::UnregisterDelegates

Plugins/PCG/Source/PCGEditor/Private/Details/PCGInteractiveToolSettingsDetails.cpp, строка 39 · function

```
void FPCGInteractiveToolSettingsDetails::UnregisterDelegates()
```

Передаёт управление FCoreUObjectDelegates::OnObjectPropertyChanged.RemoveAll с аргументами this. Сам вызов записан как отдельная инструкция.

AST · строки 39–42

```
41 Вызывает FCoreUObjectDelegates::OnObjectPropertyChanged.RemoveAll(this)
```

<a id="sym-583404"></a>

## FPCGInteractiveToolSettingsDetails::CustomizeDetails

Plugins/PCG/Source/PCGEditor/Private/Details/PCGInteractiveToolSettingsDetails.cpp, строка 44 · function

```
void FPCGInteractiveToolSettingsDetails::CustomizeDetails(IDetailLayoutBuilder & DetailBuilder)
```

AST · строки 44–114

```
46 Объявляет — TArray<TWeakObjectPtr<UObject>> ObjectsBeingCustomized;
47 Вызывает DetailBuilder.GetObjectsBeingCustomized(ObjectsBeingCustomized)
49 Перебор — for(const TWeakObjectPtr<UObject>& Object : ObjectsBeingCustomized)
51   Объявляет — UPCGInteractiveToolSettings* InToolSettings = Cast<UPCGInteractiveToolSettings>(Object.Get());
52   Если (ensure(InToolSettings))
54     Записывает в ToolSettings значение InToolSettings
58 Объявляет — IDetailCategoryBuilder& CategoryBuilder = DetailBuilder.EditCategory("PCG");
60 Объявляет — TArray<TSharedRef<IPropertyHandle>> PropertyHandles;
61 Вызывает CategoryBuilder.GetDefaultProperties(PropertyHandles)
63 Перебор — for(TSharedRef<IPropertyHandle> PropertyHandle : PropertyHandles)
65   Объявляет — IDetailPropertyRow& PropertyRow = CategoryBuilder.AddProperty(PropertyHandle);
68   Если (PropertyHandle->GetProperty()->GetFName() == GET_MEMBER_NAME_CHECKED(UPCGInteractiveToolSettings, ToolGraph))
70     Объявляет — UPCGGraphInstance* GraphInstance = ToolSettings.IsValid() ? ToolSettings->GetGraphInstance() : nullptr;
71     Если (GraphInstance != nullptr && GraphInstance->GetUserParametersStruct()->GetNumPropertiesInBag() > 0)
73       Объявляет — IDetailPropertyRow* ParametersPropertyRow = CategoryBuilder.AddExternalObjectProperty( {GraphInstance}, GET_MEMBER_NAME_CHECKED(UPCGGraphInstance, ParametersOverrides), EPropertyLocation::Default, FAddPropertyParams());
79       Вызывает ParametersPropertyRow->ShouldAutoExpand(true)
83   Если (PropertyHandle->GetProperty()->GetFName() == GET_MEMBER_NAME_CHECKED(UPCGInteractiveToolSettings, DataInstance))
85     Объявляет — TSharedPtr<SWidget> NameWidget;
86     Объявляет — TSharedPtr<SWidget> ValueWidget;
87     Вызывает PropertyRow.GetDefaultWidgets(NameWidget, ValueWidget, true)
89     Операция — PropertyRow.CustomWidget() .NameContent() [ NameWidget.ToSharedRef() ] .ValueContent() [ SNew(SHorizontalBox) + SHorizontalBox::Slot() .FillWidth(1.f) [ ValueWidget.ToSharedRef() ] + SHorizontalBox::Slot() .AutoWidth() .Padding(2.f) [ SNew(SButton) .Text(this, &FPCGInteractiveToolSettingsDetails::GetResetToolDataButtonText) .Visibility(this, &FPCGInteractiveToolSettingsDetails::IsResetToolDataButtonVisible) .OnClicked(this, &FPCGInteractiveToolSettingsDetails::ResetToolData) ] ]
```

<a id="sym-583405"></a>

## FPCGInteractiveToolSettingsDetails::CustomizeDetails

Plugins/PCG/Source/PCGEditor/Private/Details/PCGInteractiveToolSettingsDetails.cpp, строка 116 · function

```
void FPCGInteractiveToolSettingsDetails::CustomizeDetails(const TSharedPtr<IDetailLayoutBuilder> & DetailBuilder)
```

AST · строки 116–120

```
118 Записывает в DetailLayoutBuilder значение DetailBuilder
119 Вызывает IDetailCustomization::CustomizeDetails(DetailBuilder)
```

<a id="sym-583406"></a>

## FPCGInteractiveToolSettingsDetails::Rebuild

Plugins/PCG/Source/PCGEditor/Private/Details/PCGInteractiveToolSettingsDetails.cpp, строка 122 · function

```
void FPCGInteractiveToolSettingsDetails::Rebuild(UObject * Object,FPropertyChangedEvent & PropertyChangedEvent)
```

AST · строки 122–134

```
124 Если (Object == ToolSettings)
126   Если (PropertyChangedEvent.Property && PropertyChangedEvent.Property->GetFName() == GET_MEMBER_NAME_CHECKED(UPCGInteractiveToolSettings, ToolGraph))
128     Если (DetailLayoutBuilder.IsValid())
130       Вызывает DetailLayoutBuilder.Pin()->ForceRefreshDetails()
```

<a id="sym-583407"></a>

## FPCGInteractiveToolSettingsDetails::GetResetToolDataButtonText

Plugins/PCG/Source/PCGEditor/Private/Details/PCGInteractiveToolSettingsDetails.cpp, строка 136 · function

```
FText FPCGInteractiveToolSettingsDetails::GetResetToolDataButtonText() const
```

AST · строки 136–144

```
138 Если (FSlateApplication::Get().GetModifierKeys().IsControlDown())
140   Возвращает LOCTEXT("ResetAllToolDataButton_Text", "Reset All")
143 Возвращает LOCTEXT("ResetToolDataButton_Text", "Reset")
```

<a id="sym-583408"></a>

## FPCGInteractiveToolSettingsDetails::ResetToolData

Plugins/PCG/Source/PCGEditor/Private/Details/PCGInteractiveToolSettingsDetails.cpp, строка 146 · function

```
FReply FPCGInteractiveToolSettingsDetails::ResetToolData() const
```

AST · строки 146–185

```
148 Если (FSlateApplication::Get().GetModifierKeys().IsControlDown())
150   Объявляет — FPCGInteractiveToolWorkingDataContext Context;
151   Записывает в Context.PCGSettings значение ToolSettings
152   Записывает в Context.InteractiveTool значение ToolSettings->GetTypedOuter<UInteractiveTool>()
153   Записывает в Context.OwningPCGComponent значение ToolSettings->GetWorkingPCGComponent()
154   Записывает в Context.OwningActor значение Context.OwningPCGComponent.IsValid() ? Context.OwningPCGComponent->GetOwner() : nullptr
155   Перебор — for (const auto& WorkingDataTuple : ToolSettings->GetMutableTypedWorkingDataMap())
157     Записывает в Context.DataInstanceIdentifier значение WorkingDataTuple.Key
159     Если (ToolSettings->CanResetToolData(Context.DataInstanceIdentifier))
161       Вызывает WorkingDataTuple.Value->OnResetToolDataRequested(Context)
166 Иначе
168   Если (FPCGInteractiveToolWorkingData* WorkingData = ToolSettings->GetMutableTypedWorkingData(ToolSettings->DataInstance))
170     Объявляет — FPCGInteractiveToolWorkingDataContext Context;
171     Записывает в Context.DataInstanceIdentifier значение ToolSettings->DataInstance
172     Записывает в Context.PCGSettings значение ToolSettings
173     Записывает в Context.InteractiveTool значение ToolSettings->GetTypedOuter<UInteractiveTool>()
174     Записывает в Context.OwningPCGComponent значение ToolSettings->GetWorkingPCGComponent()
175     Записывает в Context.OwningActor значение Context.OwningPCGComponent.IsValid() ? Context.OwningPCGComponent->GetOwner() : nullptr
177     Если (ToolSettings->CanResetToolData(Context.DataInstanceIdentifier))
179       Вызывает WorkingData->OnResetToolDataRequested(Context)
184 Возвращает FReply::Handled()
```

<a id="sym-583409"></a>

## FPCGInteractiveToolSettingsDetails::IsResetToolDataButtonVisible

Plugins/PCG/Source/PCGEditor/Private/Details/PCGInteractiveToolSettingsDetails.cpp, строка 187 · function

```
EVisibility FPCGInteractiveToolSettingsDetails::IsResetToolDataButtonVisible() const
```

AST · строки 187–209

```
189 Если (ToolSettings.IsValid())
191   Если (FSlateApplication::Get().GetModifierKeys().IsControlDown())
193     Объявляет — bool bAny = false;
194     Перебор — for (const auto& WorkingDataTuple : ToolSettings->GetMutableTypedWorkingDataMap())
196       Если (ToolSettings->CanResetToolData(WorkingDataTuple.Key))
198         Записывает в bAny значение true
202     Возвращает bAny ? EVisibility::Visible : EVisibility::Collapsed
205   Возвращает ToolSettings->CanResetToolData(ToolSettings->DataInstance) ? EVisibility::Visible : EVisibility::Collapsed
208 Возвращает EVisibility::Collapsed
```

<a id="sym-583410"></a>

## FPCGRaycastFilterRuleCollectionDetails::CustomizeHeader

Plugins/PCG/Source/PCGEditor/Private/Details/PCGRaycastFilterRuleCollectionDetails.cpp, строка 18 · function

```
void FPCGRaycastFilterRuleCollectionDetails::CustomizeHeader(TSharedRef<IPropertyHandle> InPropertyHandle,FDetailWidgetRow & HeaderRow,IPropertyTypeCustomizationUtils & CustomizationUtils)
```

AST · строки 18–24

```
20 Записывает в PropertyHandle значение InPropertyHandle
21 Вызывает check(PropertyHandle.IsValid())
23 Вызывает HeaderRow.Visibility(EVisibility::Collapsed)
```

<a id="sym-583411"></a>

## FPCGRaycastFilterRuleCollectionDetails::CustomizeChildren

Plugins/PCG/Source/PCGEditor/Private/Details/PCGRaycastFilterRuleCollectionDetails.cpp, строка 26 · function

```
void FPCGRaycastFilterRuleCollectionDetails::CustomizeChildren(TSharedRef<IPropertyHandle> InPropertyHandle,IDetailChildrenBuilder & ChildBuilder,IPropertyTypeCustomizationUtils & CustomizationUtils)
```

AST · строки 26–35

```
28 Если (TSharedPtr<IPropertyHandle> RaycastRuleHandle = InPropertyHandle->GetChildHandle(GET_MEMBER_NAME_CHECKED(FPCGRaycastFilterRuleCollection, RaycastRules)))
30   Объявляет — TSharedRef<FDetailArrayBuilder> RaycastRuleArrayBuilder = MakeShared<FDetailArrayBuilder>(RaycastRuleHandle.ToSharedRef(), true, true, true);
31   Вызывает RaycastRuleArrayBuilder->OnGenerateArrayElementWidget(FOnGenerateArrayElementWidget::CreateSP(this, &FPCGRaycastFilterRuleCollectionDetails::OnGenerateRaycastRuleElement, CustomizationUtils.GetPropertyUtilities()))
33   Вызывает ChildBuilder.AddCustomBuilder(RaycastRuleArrayBuilder)
```

<a id="sym-583412"></a>

## FPCGRaycastFilterRuleCollectionDetails::OnGenerateRaycastRuleElement

Plugins/PCG/Source/PCGEditor/Private/Details/PCGRaycastFilterRuleCollectionDetails.cpp, строка 37 · function

```
void FPCGRaycastFilterRuleCollectionDetails::OnGenerateRaycastRuleElement(TSharedRef<IPropertyHandle> RaycastRuleArrayElementHandle,int32 ArrayIndex,IDetailChildrenBuilder & DetailChildrenBuilder,TSharedPtr<IPropertyUtilities> PropertyUtilities) const
```

AST · строки 37–107

```
39 Объявляет — IDetailPropertyRow& ArrayElementRow = DetailChildrenBuilder.AddProperty(RaycastRuleArrayElementHandle);
40 Вызывает ArrayElementRow.ShouldAutoExpand(true)
42 Объявляет — FInstancedStruct* Instanced = nullptr;
43 Если (RaycastRuleArrayElementHandle->GetValueData((void*&)Instanced) != FPropertyAccess::Success || !Instanced || !Instanced->IsValid())
45   Завершает вызов без значения
48 Объявляет — const UScriptStruct* InnerScript = Instanced->GetScriptStruct();
49 Объявляет — void* Memory = Instanced->GetMutableMemory();
50 Если (!InnerScript || !Memory)
52   Завершает вызов без значения
55 Объявляет — FBoolProperty* EnabledProp = FindFProperty<FBoolProperty>(InnerScript, GET_MEMBER_NAME_CHECKED(FPCGRaycastFilterRule, bEnabled));
56 Объявляет — auto GetEnabled = [EnabledProp, Memory]() -> bool { bool bEnabled = true; if (EnabledProp) { bEnabled = EnabledProp->GetPropertyValue(EnabledProp->ContainerPtrToValuePtr<void>(Memory)); } return bEnabled; };
67 Объявляет — auto SetEnabled = [EnabledProp, Memory](bool bEnabled) -> void { if (EnabledProp) { EnabledProp->SetPropertyValue(EnabledProp->ContainerPtrToValuePtr<void>(Memory), bEnabled); } };
75 Объявляет — TSharedPtr<SWidget> DefaultNameWidget;
76 Объявляет — TSharedPtr<SWidget> DefaultValueWidget;
77 Вызывает ArrayElementRow.GetDefaultWidgets(DefaultNameWidget, DefaultValueWidget, false)
79 Операция — ArrayElementRow.CustomWidget(true) .NameContent() [ DefaultValueWidget.ToSharedRef() ] .ValueContent() [ SNew(SHorizontalBox) + SHorizontalBox::Slot() .AutoWidth() [ SNew(SCheckBox) .IsChecked_Lambda([GetEnabled]() -> ECheckBoxState { return GetEnabled() ? ECheckBoxState::Checked : ECheckBoxState::Unchecked; }) .OnCheckStateChanged_Lambda([SetEnabled, RaycastRuleArrayElementHandle, PropertyUtilities](ECheckBoxState InCheckBoxState) { FScopedTransaction Transaction(LOCTEXT("ToggleRuleEnabled", "Toggle Rule Enabled")); RaycastRuleArrayElementHandle->NotifyPreChange(); SetEnabled(InCheckBoxState == ECheckBoxState::Checked); RaycastRuleArrayElementHandle->NotifyPostChange(EPropertyChangeType::ValueSet); PropertyUtilities->ForceRefresh(); }) ] ]
```

<a id="sym-583413"></a>

## FPCGRaycastFilterRuleCollectionDetails::OnGenerateRaycastRuleElement::__anon182142e00102

Plugins/PCG/Source/PCGEditor/Private/Details/PCGRaycastFilterRuleCollectionDetails.cpp, строка 57 · function

```
bool FPCGRaycastFilterRuleCollectionDetails::OnGenerateRaycastRuleElement::__anon182142e00102()
```

Лямбда AST · строки 57–65

```
56 Захват лямбды — [EnabledProp, Memory]
58 Объявляет — bool bEnabled = true;
59 Если (EnabledProp)
61   Записывает в bEnabled значение EnabledProp->GetPropertyValue(EnabledProp->ContainerPtrToValuePtr<void>(Memory))
64 Возвращает bEnabled
```

<a id="sym-583414"></a>

## FPCGRaycastFilterRuleCollectionDetails::OnGenerateRaycastRuleElement::__anon182142e00202

Plugins/PCG/Source/PCGEditor/Private/Details/PCGRaycastFilterRuleCollectionDetails.cpp, строка 68 · function

```
void FPCGRaycastFilterRuleCollectionDetails::OnGenerateRaycastRuleElement::__anon182142e00202(bool bEnabled)
```

Лямбда AST · строки 68–73

```
67 Захват лямбды — [EnabledProp, Memory]
69 Если (EnabledProp)
71   Вызывает EnabledProp->SetPropertyValue(EnabledProp->ContainerPtrToValuePtr<void>(Memory), bEnabled)
```

<a id="sym-583415"></a>

## FPCGRaycastFilterRuleCollectionDetails::OnGenerateRaycastRuleElement::__anon182142e00302

Plugins/PCG/Source/PCGEditor/Private/Details/PCGRaycastFilterRuleCollectionDetails.cpp, строка 92 · function

```
ECheckBoxState FPCGRaycastFilterRuleCollectionDetails::OnGenerateRaycastRuleElement::__anon182142e00302()
```

Лямбда AST · строки 92–94

```
91 Захват лямбды — [GetEnabled]
93 Возвращает GetEnabled() ? ECheckBoxState::Checked : ECheckBoxState::Unchecked
```

<a id="sym-583416"></a>

## FPCGRaycastFilterRuleCollectionDetails::OnGenerateRaycastRuleElement::__anon182142e00402

Plugins/PCG/Source/PCGEditor/Private/Details/PCGRaycastFilterRuleCollectionDetails.cpp, строка 96 · function

```
FPCGRaycastFilterRuleCollectionDetails::OnGenerateRaycastRuleElement::__anon182142e00402(ECheckBoxState InCheckBoxState)
```

Лямбда AST · строки 96–104

```
95 Захват лямбды — [SetEnabled, RaycastRuleArrayElementHandle, PropertyUtilities]
97 Объявляет — FScopedTransaction Transaction(LOCTEXT("ToggleRuleEnabled", "Toggle Rule Enabled"));
99 Вызывает RaycastRuleArrayElementHandle->NotifyPreChange()
100 Вызывает SetEnabled(InCheckBoxState == ECheckBoxState::Checked)
101 Вызывает RaycastRuleArrayElementHandle->NotifyPostChange(EPropertyChangeType::ValueSet)
103 Вызывает PropertyUtilities->ForceRefresh()
```

<a id="sym-583417"></a>

## FPCGRaycastFilterRuleCollectionDetails::GetStruct

Plugins/PCG/Source/PCGEditor/Private/Details/PCGRaycastFilterRuleCollectionDetails.cpp, строка 109 · function

```
FPCGRaycastFilterRuleCollection * FPCGRaycastFilterRuleCollectionDetails::GetStruct()
```

AST · строки 109–115

```
111 Объявляет — void* Data = nullptr;
112 Объявляет — FPropertyAccess::Result Result = PropertyHandle->GetValueData(Data);
114 Возвращает (Result == FPropertyAccess::Success) ? static_cast<FPCGRaycastFilterRuleCollection*>(Data) : nullptr
```

<a id="sym-583418"></a>

## FPCGRaycastFilterRuleCollectionDetails::GetStruct

Plugins/PCG/Source/PCGEditor/Private/Details/PCGRaycastFilterRuleCollectionDetails.cpp, строка 117 · function

```
const FPCGRaycastFilterRuleCollection * FPCGRaycastFilterRuleCollectionDetails::GetStruct() const
```

AST · строки 117–120

```
119 Возвращает const_cast<FPCGRaycastFilterRuleCollectionDetails&>(*this).GetStruct()
```

<a id="sym-583419"></a>

## FPCGVolumeDetails::MakeInstance

Plugins/PCG/Source/PCGEditor/Private/Details/PCGVolumeDetails.cpp, строка 8 · function

```
TSharedRef<IDetailCustomization> FPCGVolumeDetails::MakeInstance()
```

AST · строки 8–11

```
10 Возвращает MakeShareable(new FPCGVolumeDetails())
```

<a id="sym-583420"></a>

## FPCGVolumeDetails::GatherExecutionSourcesFromSelection

Plugins/PCG/Source/PCGEditor/Private/Details/PCGVolumeDetails.cpp, строка 13 · function

```
TArray<TWeakInterfacePtr<IPCGGraphExecutionSource>> FPCGVolumeDetails::GatherExecutionSourcesFromSelection(const TArray<TWeakObjectPtr<UObject>> & InObjectSelected) const
```

AST · строки 13–34

```
15 Объявляет — TArray<TWeakInterfacePtr<IPCGGraphExecutionSource>> ExecutionSources;
17 Перебор — for (const TWeakObjectPtr<UObject>& Object : InObjectSelected)
19   Если (APCGVolume* Volume = Cast<APCGVolume>(Object))
21     Объявляет — TInlineComponentArray<UPCGComponent*, 1> Components;
22     Вызывает Volume->GetComponents<UPCGComponent>(Components)
23     Перебор — for (UPCGComponent* Component : Components)
25       Если (Component)
27         Вызывает ExecutionSources.Add(Component)
33 Возвращает ExecutionSources
```

<a id="sym-583421"></a>

## FPCGEditorModeWidgetHelper::ShouldDrawWidget

Plugins/PCG/Source/PCGEditor/Private/EditorMode/PCGEdMode.cpp, строка 50 · function

```
bool FPCGEditorModeWidgetHelper::ShouldDrawWidget() const
```

AST · строки 50–53

```
52 Возвращает ActiveToolUsesTransformGizmo() && FLegacyEdModeWidgetHelper::ShouldDrawWidget()
```

<a id="sym-583422"></a>

## FPCGEditorModeWidgetHelper::UsesTransformWidget

Plugins/PCG/Source/PCGEditor/Private/EditorMode/PCGEdMode.cpp, строка 55 · function

```
bool FPCGEditorModeWidgetHelper::UsesTransformWidget() const
```

AST · строки 55–58

```
57 Возвращает ActiveToolUsesTransformGizmo() && FLegacyEdModeWidgetHelper::UsesTransformWidget()
```

<a id="sym-583423"></a>

## FPCGEditorModeWidgetHelper::UsesTransformWidget

Plugins/PCG/Source/PCGEditor/Private/EditorMode/PCGEdMode.cpp, строка 60 · function

```
bool FPCGEditorModeWidgetHelper::UsesTransformWidget(const UE::Widget::EWidgetMode WidgetMode) const
```

AST · строки 60–63

```
62 Возвращает ActiveToolUsesTransformGizmo() && FLegacyEdModeWidgetHelper::UsesTransformWidget(WidgetMode)
```

<a id="sym-583424"></a>

## FPCGEditorModeWidgetHelper::CanCycleWidgetMode

Plugins/PCG/Source/PCGEditor/Private/EditorMode/PCGEdMode.cpp, строка 65 · function

```
bool FPCGEditorModeWidgetHelper::CanCycleWidgetMode() const
```

AST · строки 65–68

```
67 Возвращает ActiveToolUsesTransformGizmo() && FLegacyEdModeWidgetHelper::CanCycleWidgetMode()
```

<a id="sym-583425"></a>

## FPCGEditorModeWidgetHelper::RequiresLegacyViewportInteractions

Plugins/PCG/Source/PCGEditor/Private/EditorMode/PCGEdMode.cpp, строка 71 · function

```
bool FPCGEditorModeWidgetHelper::RequiresLegacyViewportInteractions() const
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 71–74

```
73 Возвращает false
```

<a id="sym-583426"></a>

## FPCGEditorModeWidgetHelper::ActiveToolUsesTransformGizmo

Plugins/PCG/Source/PCGEditor/Private/EditorMode/PCGEdMode.cpp, строка 79 · function

```
bool FPCGEditorModeWidgetHelper::ActiveToolUsesTransformGizmo() const
```

AST · строки 79–83

```
81 Объявляет — const UPCGEditorMode* Mode = PCGEditorMode.Get();
82 Возвращает Mode && Mode->ActiveToolUsesTransformGizmo()
```

<a id="sym-583427"></a>

## PCGEditorMode::Helpers::GetToolName

Plugins/PCG/Source/PCGEditor/Private/EditorMode/PCGEdMode.cpp, строка 98 · function

```
FString PCGEditorMode::Helpers::GetToolName(const UInteractiveTool & Tool)
```

AST · строки 98–102

```
100 Объявляет — const FString* ToolName = FTextInspector::GetSourceString(Tool.GetToolInfo().ToolDisplayName);
101 Возвращает ToolName ? *ToolName : FString(TEXT("<Invalid ToolName>"))
```

<a id="sym-583428"></a>

## PCGEditorMode::__anon6056266d0102

Plugins/PCG/Source/PCGEditor/Private/EditorMode/PCGEdMode.cpp, строка 109 · function

```
PCGEditorMode::__anon6056266d0102(const TArray<FString>& Args)
```

Лямбда AST · строки 109–115

```
108 Захват лямбды — []
110 Вызывает GLevelEditorModeTools().ActivateMode(UPCGEditorMode::EM_PCGEditorModeId, /*bToggle=*/false)
111 Если (UEdMode* ThisMode = GLevelEditorModeTools().GetActiveScriptableMode(UPCGEditorMode::EM_PCGEditorModeId); ThisMode && !Args.IsEmpty())
113   Вызывает ThisMode->GetInteractiveToolsContext()->StartTool(Args[0])
```

<a id="sym-583429"></a>

## PCGEditorMode::__anon6056266d0202

Plugins/PCG/Source/PCGEditor/Private/EditorMode/PCGEdMode.cpp, строка 121 · function

```
PCGEditorMode::__anon6056266d0202(const TArray<FString>& Args)
```

Лямбда AST · строки 121–138

```
120 Захват лямбды — []
122 Объявляет — UEdMode* ThisMode = GLevelEditorModeTools().GetActiveScriptableMode(UPCGEditorMode::EM_PCGEditorModeId);
123 Объявляет — UPCGEditorMode* EditorMode = Cast<UPCGEditorMode>(ThisMode);
124 Объявляет — UPCGInteractiveToolSettings* ToolSettings = EditorMode ? Cast<UPCGInteractiveToolSettings>(EditorMode->GetCurrentToolSettings()) : nullptr;
125 Если (ToolSettings && !Args.IsEmpty())
128   Объявляет — const FString& GraphPathString = Args[0];
129   Объявляет — const FSoftObjectPath GraphPath(GraphPathString);
130   Объявляет — UPCGGraphInterface* Graph = Cast<UPCGGraphInterface>(GraphPath.TryLoad());
131   Вызывает ToolSettings->SetToolGraph(Graph)
133   Если (Args.Num() > 1)
135     Вызывает ToolSettings->SetActorLabel(FName(Args[1]))
```

<a id="sym-583430"></a>

## PCGEditorMode::__anon6056266d0302

Plugins/PCG/Source/PCGEditor/Private/EditorMode/PCGEdMode.cpp, строка 144 · function

```
PCGEditorMode::__anon6056266d0302(const TArray<FString>& Args)
```

Лямбда AST · строки 144–177

```
143 Захват лямбды — []
145 Если (Args.IsEmpty())
147   Вызывает UE_LOGF(LogPCGEditor, Error, "Invalid arguments to the pcg.tool.Isolate command.")
148   Завершает вызов без значения
152 Объявляет — FSoftObjectPath ActorPath(Args[0]);
153 Объявляет — UObject* ActorObject = ActorPath.TryLoad();
155 Объявляет — AActor* Actor = Cast<AActor>(ActorObject);
157 Если (!Actor)
159   Вызывает UE_LOGF(LogPCGEditor, Error, "Unable to retrieve the actor '%ls' in the pcg.tool.Isolate command.", *Args[0])
160   Завершает вызов без значения
164 Объявляет — TArray<FName> Tags;
166 Цикл — for (int ArgIndex = 1; ArgIndex < Args.Num(); ++ArgIndex)
168   Вызывает Tags.Add(FName(Args[ArgIndex]))
171 Объявляет — FPCGMoveResourceParams Params { .RequiredTags = Tags };
176 Вызывает UPCGActorHelpers::IsolateFromActor(Actor, Params)
```

<a id="sym-583431"></a>

## UPCGEditorMode::UPCGEditorMode

Plugins/PCG/Source/PCGEditor/Private/EditorMode/PCGEdMode.cpp, строка 180 · function

```
UPCGEditorMode::UPCGEditorMode()
```

AST · строки 180–188

```
182 Записывает в Info значение FEditorModeInfo( EM_PCGEditorModeId, PCGEditorMode::Constants::PCGEditorModeDisplayName, FSlateIcon("PCGEditorModeStyle", "PCGEditorModeIcon"), GetDefault<UPCGEditorModeSettings>()->bEnableEditorMode, /*@todo_pcg: TBD...*/std::numeric_limits<int32>::max())
```

<a id="sym-583432"></a>

## UPCGEditorMode::RegisterEditorMode

Plugins/PCG/Source/PCGEditor/Private/EditorMode/PCGEdMode.cpp, строка 190 · function

```
void UPCGEditorMode::RegisterEditorMode()
```

AST · строки 190–197

```
192 Вызывает FPCGEditorModeStyle::Register()
193 Вызывает FPCGEditorModeCommands::Register()
194 Вызывает FPCGEditorModePaletteCommands::Register()
195 Вызывает FPCGEditorModeToolCommands::Register()
196 Вызывает FPCGEditorModeToolCommands::RegisterAllToolCommands()
```

<a id="sym-583433"></a>

## UPCGEditorMode::UnregisterEditorMode

Plugins/PCG/Source/PCGEditor/Private/EditorMode/PCGEdMode.cpp, строка 199 · function

```
void UPCGEditorMode::UnregisterEditorMode()
```

AST · строки 199–206

```
201 Вызывает FPCGEditorModeToolCommands::UnregisterAllToolCommands()
202 Вызывает FPCGEditorModeToolCommands::Unregister()
203 Вызывает FPCGEditorModePaletteCommands::Unregister()
204 Вызывает FPCGEditorModeCommands::Unregister()
205 Вызывает FPCGEditorModeStyle::Unregister()
```

<a id="sym-583434"></a>

## UPCGEditorMode::ProcessEditDelete

Plugins/PCG/Source/PCGEditor/Private/EditorMode/PCGEdMode.cpp, строка 208 · function

```
bool UPCGEditorMode::ProcessEditDelete()
```

AST · строки 208–225

```
210 Если (UEdMode::ProcessEditDelete())
212   Возвращает true
215 Объявляет — UInteractiveToolManager* ToolManager = GetToolManager();
217 Если (ToolManager && ToolManager->HasAnyActiveTool() && ToolManager->GetActiveTool(EToolSide::Mouse)->HasAccept())
219   Вызывает ToolManager->DisplayMessage( LOCTEXT("CannotDeleteWarning", "Cannot delete objects while this Tool is active"), EToolMessageLevel::UserWarning)
221   Возвращает true
224 Возвращает false
```

<a id="sym-583435"></a>

## UPCGEditorMode::ProcessEditCut

Plugins/PCG/Source/PCGEditor/Private/EditorMode/PCGEdMode.cpp, строка 227 · function

```
bool UPCGEditorMode::ProcessEditCut()
```

AST · строки 227–241

```
229 Если (UInteractiveToolManager* ToolManager = GetToolManager())
232   Если (ToolManager->HasAnyActiveTool() && ToolManager->GetActiveTool(EToolSide::Mouse)->HasAccept())
234     Вызывает ToolManager->DisplayMessage( LOCTEXT("CannotCutWarning", "Cannot cut objects while this Tool is active"), EToolMessageLevel::UserWarning)
236     Возвращает true
240 Возвращает false
```

<a id="sym-583436"></a>

## UPCGEditorMode::CanAutoSave

Plugins/PCG/Source/PCGEditor/Private/EditorMode/PCGEdMode.cpp, строка 243 · function

```
bool UPCGEditorMode::CanAutoSave() const
```

AST · строки 243–248

```
247 Возвращает !GetToolManager() || (GetToolManager()->HasAnyActiveTool() == false)
```

<a id="sym-583437"></a>

## UPCGEditorMode::GetPivotForOrbit

Plugins/PCG/Source/PCGEditor/Private/EditorMode/PCGEdMode.cpp, строка 250 · function

```
bool UPCGEditorMode::GetPivotForOrbit(FVector & OutPivot) const
```

AST · строки 250–261

```
254 Если (GCurrentLevelEditingViewportClient)
256   Записывает в OutPivot значение GCurrentLevelEditingViewportClient->GetViewTransform().GetLookAt()
257   Возвращает true
260 Возвращает false
```

<a id="sym-583438"></a>

## UPCGEditorMode::Enter

Plugins/PCG/Source/PCGEditor/Private/EditorMode/PCGEdMode.cpp, строка 263 · function

```
void UPCGEditorMode::Enter()
```

AST · строки 263–338

```
265 Вызывает UEdMode::Enter()
267 Объявляет — UInteractiveToolManager* ToolManager = GetToolManager();
268 Если (!ToolManager)
270   Завершает вызов без значения
273 Объявляет — UEditorInteractiveToolsContext* InteractiveToolsContext = GetInteractiveToolsContext();
274 Вызывает InteractiveToolsContext->TargetManager->AddTargetFactory(NewObject<UPrimitiveComponentToolTargetFactory>(InteractiveToolsContext->TargetManager))
276 Вызывает ToolManager->OnToolPostBuild.AddUObject(this, &UPCGEditorMode::OnToolPostBuild)
277 Вызывает ToolManager->OnToolShutdownRequest.BindLambda([this](UInteractiveToolManager*, UInteractiveTool*, const EToolShutdownType ShutdownType) { if (UEditorInteractiveToolsContext* ToolsContext = GetInteractiveToolsContext()) { ToolsContext->EndTool(ShutdownType); return true; } else { return false; } })
291 Записывает в ToolSwitchModeToRestoreOnExit значение ToolManager->GetToolSwitchMode()
292 Вызывает ToolManager->SetToolSwitchMode(EToolManagerToolSwitchMode::CustomizableCancelIfAble)
294 Объявляет — FPCGEditorModeToolCommands& ToolManagerCommands = FPCGEditorModeToolCommands::Get();
297 Объявляет — UPCGDrawSplineToolBuilder* DrawSplineToolBuilder = NewObject<UPCGDrawSplineToolBuilder>();
298 Вызывает DrawSplineToolBuilder->SetSplineToolClass(UPCGDrawSplineTool::StaticClass())
299 Вызывает RegisterToolWithSwitchConfirmation(ToolManagerCommands.EnableDrawSplineTool, UPCGInteractiveToolSettings_Spline::StaticGetToolTag().ToString(), DrawSplineToolBuilder)
303 Объявляет — UPCGDrawSplineToolBuilder* DrawSurfaceToolBuilder = NewObject<UPCGDrawSplineToolBuilder>();
304 Вызывает DrawSurfaceToolBuilder->SetSplineToolClass(UPCGDrawSplineSurfaceTool::StaticClass())
305 Вызывает RegisterToolWithSwitchConfirmation(ToolManagerCommands.EnableDrawSurfaceTool, UPCGInteractiveToolSettings_SplineSurface::StaticGetToolTag().ToString(), DrawSurfaceToolBuilder)
309 Объявляет — UPCGPaintToolBuilder* PaintToolBuilder = NewObject<UPCGPaintToolBuilder>();
310 Вызывает RegisterToolWithSwitchConfirmation(ToolManagerCommands.EnablePaintTool, UPCGInteractiveToolSettings_PaintTool::StaticGetToolTag().ToString(), PaintToolBuilder)
314 Объявляет — UPCGVolumeToolBuilder* VolumeToolBuilder = NewObject<UPCGVolumeToolBuilder>();
315 Вызывает RegisterToolWithSwitchConfirmation(ToolManagerCommands.EnableVolumeTool, UPCGInteractiveToolSettings_Volume::StaticGetToolTag().ToString(), VolumeToolBuilder)
319 Объявляет — UPCGQueryToolBuilder* QueryToolBuilder = NewObject<UPCGQueryToolBuilder>();
320 Вызывает QueryToolBuilder->SetToolClass(UPCGQueryTool::StaticClass())
321 Вызывает RegisterToolWithSwitchConfirmation(ToolManagerCommands.EnableQueryTool, UPCGQueryTool::StaticGetToolTag().ToString(), QueryToolBuilder)
325 Объявляет — UPCGQueryToolBuilder* QueryToolBuilder = NewObject<UPCGQueryToolBuilder>();
326 Вызывает QueryToolBuilder->SetToolClass(UPCGIsolateTool::StaticClass())
327 Вызывает RegisterToolWithSwitchConfirmation(ToolManagerCommands.EnableIsolateTool, UPCGIsolateTool::StaticGetToolTag().ToString(), QueryToolBuilder)
331 Объявляет — UPCGManualEditToolBuilder* ManualEditToolBuilder = NewObject<UPCGManualEditToolBuilder>();
332 Вызывает RegisterToolWithSwitchConfirmation(ToolManagerCommands.EnableManualEditTool, UPCGManualEditTool::StaticGetToolTag().ToString(), ManualEditToolBuilder)
335 Вызывает ToolManager->SelectActiveToolType(EToolSide::Left, "DrawSpline")
337 Вызывает ConfigureRealTimeViewportsOverride(/*bEnable=*/true)
```

<a id="sym-583439"></a>

## UPCGEditorMode::Enter::__anon6056266d0402

Plugins/PCG/Source/PCGEditor/Private/EditorMode/PCGEdMode.cpp, строка 278 · function

```
UPCGEditorMode::Enter::__anon6056266d0402(UInteractiveToolManager*, UInteractiveTool*, const EToolShutdownType ShutdownType)
```

Лямбда AST · строки 278–288

```
277 Захват лямбды — [this]
279 Если (UEditorInteractiveToolsContext* ToolsContext = GetInteractiveToolsContext())
281   Вызывает ToolsContext->EndTool(ShutdownType)
282   Возвращает true
284 Иначе
286   Возвращает false
```

<a id="sym-583440"></a>

## UPCGEditorMode::Exit

Plugins/PCG/Source/PCGEditor/Private/EditorMode/PCGEdMode.cpp, строка 340 · function

```
void UPCGEditorMode::Exit()
```

AST · строки 340–354

```
343 Вызывает ConfigureRealTimeViewportsOverride(/*bEnable=*/false)
345 Если (UInteractiveToolManager* ToolManager = GetToolManager())
347   Вызывает ToolManager->SetToolSwitchMode(ToolSwitchModeToRestoreOnExit)
348   Вызывает ToolManager->OnToolShutdownRequest.Unbind()
349   Вызывает ToolManager->OnToolPostBuild.RemoveAll(this)
353 Вызывает UEdMode::Exit()
```

<a id="sym-583441"></a>

## UPCGEditorMode::ShouldToolStartBeAllowed

Plugins/PCG/Source/PCGEditor/Private/EditorMode/PCGEdMode.cpp, строка 356 · function

```
bool UPCGEditorMode::ShouldToolStartBeAllowed(const FString & ToolIdentifier) const
```

AST · строки 356–366

```
358 Объявляет — UInteractiveToolManager* ToolManager = GetToolManager();
359 Если (ToolManager && ToolManager->HasActiveTool(EToolSide::Left) && ToolManager->GetActiveToolName(EToolSide::Left) == ToolIdentifier)
361   Возвращает false
365 Возвращает Super::ShouldToolStartBeAllowed(ToolIdentifier)
```

<a id="sym-583442"></a>

## UPCGEditorMode::HasCustomViewportFocus

Plugins/PCG/Source/PCGEditor/Private/EditorMode/PCGEdMode.cpp, строка 368 · function

```
bool UPCGEditorMode::HasCustomViewportFocus() const
```

AST · строки 368–378

```
370 Если (Super::HasCustomViewportFocus())
372   Возвращает true
377 Возвращает false
```

<a id="sym-583443"></a>

## UPCGEditorMode::ComputeCustomViewportFocus

Plugins/PCG/Source/PCGEditor/Private/EditorMode/PCGEdMode.cpp, строка 380 · function

```
FBox UPCGEditorMode::ComputeCustomViewportFocus() const
```

AST · строки 380–399

```
382 Объявляет — auto ProcessFocusBoxFunc = [](FBox& FocusBoxInOut) { const double MaxDimension = FocusBoxInOut.GetExtent().GetMax(); FocusBoxInOut = FocusBoxInOut.ExpandBy(MaxDimension * 0.2); };
388 Объявляет — FBox FocusBox = Super::ComputeCustomViewportFocus();
389 Если (FocusBox.IsValid)
391   Вызывает ProcessFocusBoxFunc(FocusBox)
392   Возвращает FocusBox
398 Возвращает FBox()
```

<a id="sym-583444"></a>

## UPCGEditorMode::ComputeCustomViewportFocus::__anon6056266d0502

Plugins/PCG/Source/PCGEditor/Private/EditorMode/PCGEdMode.cpp, строка 383 · function

```
UPCGEditorMode::ComputeCustomViewportFocus::__anon6056266d0502(FBox& FocusBoxInOut)
```

Лямбда AST · строки 383–386

```
382 Захват лямбды — []
384 Объявляет — const double MaxDimension = FocusBoxInOut.GetExtent().GetMax();
385 Записывает в FocusBoxInOut значение FocusBoxInOut.ExpandBy(MaxDimension * 0.2)
```

<a id="sym-583445"></a>

## UPCGEditorMode::IsSelectionAllowed

Plugins/PCG/Source/PCGEditor/Private/EditorMode/PCGEdMode.cpp, строка 401 · function

```
bool UPCGEditorMode::IsSelectionAllowed(AActor * InActor,bool bInSelection) const
```

AST · строки 401–414

```
403 Если (!bIsToolActive)
405   Возвращает true
408 Если (const UPCGInteractiveToolBaseSettings* ToolSettings = GetCurrentToolSettings())
410   Возвращает ToolSettings->IsSelectionAllowed(InActor, bInSelection)
413 Возвращает false
```

<a id="sym-583446"></a>

## UPCGEditorMode::CreateToolkit

Plugins/PCG/Source/PCGEditor/Private/EditorMode/PCGEdMode.cpp, строка 416 · function

```
void UPCGEditorMode::CreateToolkit()
```

AST · строки 416–419

```
418 Записывает в Toolkit значение MakeShared<FPCGEditorModeToolkit>()
```

<a id="sym-583447"></a>

## UPCGEditorMode::CreateWidgetHelper

Plugins/PCG/Source/PCGEditor/Private/EditorMode/PCGEdMode.cpp, строка 421 · function

```
TSharedRef<FLegacyEdModeWidgetHelper> UPCGEditorMode::CreateWidgetHelper()
```

AST · строки 421–427

```
423 Объявляет — TSharedRef<FPCGEditorModeWidgetHelper> Helper = MakeShared<FPCGEditorModeWidgetHelper>();
424 Записывает в Helper->PCGEditorMode значение this
426 Возвращает Helper
```

<a id="sym-583448"></a>

## UPCGEditorMode::ActiveToolUsesTransformGizmo

Plugins/PCG/Source/PCGEditor/Private/EditorMode/PCGEdMode.cpp, строка 429 · function

```
bool UPCGEditorMode::ActiveToolUsesTransformGizmo() const
```

AST · строки 429–440

```
431 Объявляет — UInteractiveToolManager* ToolManager = GetToolManager();
432 Если (!ToolManager || !ToolManager->HasActiveTool(EToolSide::Left))
434   Возвращает false
438 Объявляет — const UPCGInteractiveTool* ActiveTool = Cast<UPCGInteractiveTool>(ToolManager->GetActiveTool(EToolSide::Left));
439 Возвращает ActiveTool && ActiveTool->UsesTransformGizmo()
```

<a id="sym-583449"></a>

## UPCGEditorMode::OnToolStarted

Plugins/PCG/Source/PCGEditor/Private/EditorMode/PCGEdMode.cpp, строка 442 · function

```
void UPCGEditorMode::OnToolStarted(UInteractiveToolManager * Manager,UInteractiveTool * Tool)
```

AST · строки 442–452

```
448 Вызывает FSlateThrottleManager::Get().DisableThrottle(true)
450 Записывает в bIsToolActive значение true
451 Записывает в bEnteredToolSinceLastTick значение true
```

<a id="sym-583450"></a>

## UPCGEditorMode::ModeTick

Plugins/PCG/Source/PCGEditor/Private/EditorMode/PCGEdMode.cpp, строка 454 · function

```
void UPCGEditorMode::ModeTick(float DeltaTime)
```

AST · строки 454–488

```
456 Вызывает Super::ModeTick(DeltaTime)
458 Если (bEnteredToolSinceLastTick)
460   Записывает в bEnteredToolSinceLastTick значение false
462   Если (!GetDefault<UPCGEditorModeSettings>()->bDisableTemporalAntiAliasingWhenEnteringTool)
466     Объявляет — FLevelEditorModule& LevelEditorModule = FModuleManager::GetModuleChecked<FLevelEditorModule>("LevelEditor");
467     Объявляет — TSharedPtr<ILevelEditor> LevelEditor = LevelEditorModule.GetFirstLevelEditor();
468     Если (LevelEditor.IsValid())
470       Объявляет — TArray<TSharedPtr<SLevelViewport>> Viewports = LevelEditor->GetViewports();
471       Перебор — for (const TSharedPtr<SLevelViewport>& ViewportWindow : Viewports)
473         Если (ViewportWindow.IsValid())
475           Объявляет — FEditorViewportClient& Viewport = ViewportWindow->GetAssetViewportClient();
476           Вызывает Viewport.EnableOverrideEngineShowFlags([](FEngineShowFlags& Flags) { //Flags.SetTemporalAA(false); // <- purposefully not disabled Flags.SetMotionBlur(false); // disable this as depending on fixed exposure settings the entire scene may turn black //Flags.SetEyeAdaptation(false); })
```

<a id="sym-583451"></a>

## UPCGEditorMode::ModeTick::__anon6056266d0602

Plugins/PCG/Source/PCGEditor/Private/EditorMode/PCGEdMode.cpp, строка 477 · function

```
UPCGEditorMode::ModeTick::__anon6056266d0602(FEngineShowFlags& Flags)
```

Лямбда AST · строки 477–482

```
476 Захват лямбды — []
479 Вызывает Flags.SetMotionBlur(false)
```

<a id="sym-583452"></a>

## UPCGEditorMode::OnToolEnded

Plugins/PCG/Source/PCGEditor/Private/EditorMode/PCGEdMode.cpp, строка 490 · function

```
void UPCGEditorMode::OnToolEnded(UInteractiveToolManager * Manager,UInteractiveTool * Tool)
```

AST · строки 490–499

```
492 Записывает в bIsToolActive значение false
495 Вызывает GUnrealEd->UpdatePivotLocationForSelection()
498 Вызывает FSlateThrottleManager::Get().DisableThrottle(false)
```

<a id="sym-583453"></a>

## UPCGEditorMode::OnToolPostBuild

Plugins/PCG/Source/PCGEditor/Private/EditorMode/PCGEdMode.cpp, строка 501 · function

```
void UPCGEditorMode::OnToolPostBuild(UInteractiveToolManager * InToolManager,EToolSide InSide,UInteractiveTool * InBuiltTool,UInteractiveToolBuilder * InToolBuilder,const FToolBuilderState & ToolState)
```

AST · строки 501–509

```
507 Пустое тело функции.
```

<a id="sym-583454"></a>

## UPCGEditorMode::OnEditorClosed

Plugins/PCG/Source/PCGEditor/Private/EditorMode/PCGEdMode.cpp, строка 511 · function

```
void UPCGEditorMode::OnEditorClosed() const
```

AST · строки 511–525

```
516 Объявляет — UInteractiveToolManager* ToolManager = GetToolManager();
518 Если (GetModeManager() != nullptr && GetInteractiveToolsContext() != nullptr && ToolManager != nullptr && ToolManager->HasAnyActiveTool())
523   Вызывает ToolManager->DeactivateTool(EToolSide::Mouse, EToolShutdownType::Cancel)
```

<a id="sym-583455"></a>

## UPCGEditorMode::AcceptActiveToolActionOrTool

Plugins/PCG/Source/PCGEditor/Private/EditorMode/PCGEdMode.cpp, строка 527 · function

```
void UPCGEditorMode::AcceptActiveToolActionOrTool() const
```

AST · строки 527–547

```
529 Объявляет — UInteractiveToolManager* ToolManager = GetToolManager();
531 Если (ToolManager && ToolManager->HasAnyActiveTool())
533   Объявляет — UInteractiveTool* Tool = ToolManager->GetActiveTool(EToolSide::Mouse);
534   Объявляет — IInteractiveToolNestedAcceptCancelAPI* CancelAPI = Cast<IInteractiveToolNestedAcceptCancelAPI>(Tool);
535   Если (CancelAPI && CancelAPI->SupportsNestedAcceptCommand() && CancelAPI->CanCurrentlyNestedAccept())
537     Если (CancelAPI->ExecuteNestedAcceptCommand())
539       Завершает вызов без значения
544 Объявляет — UEditorInteractiveToolsContext* ToolsContext = GetInteractiveToolsContext();
545 Объявляет — const EToolShutdownType ShutdownType = ToolsContext->CanAcceptActiveTool() ? EToolShutdownType::Accept : EToolShutdownType::Completed;
546 Вызывает ToolsContext->EndTool(ShutdownType)
```

<a id="sym-583456"></a>

## UPCGEditorMode::CancelActiveToolActionOrTool

Plugins/PCG/Source/PCGEditor/Private/EditorMode/PCGEdMode.cpp, строка 549 · function

```
void UPCGEditorMode::CancelActiveToolActionOrTool() const
```

AST · строки 549–569

```
551 Объявляет — UInteractiveToolManager* ToolManager = GetToolManager();
553 Если (ToolManager && ToolManager->HasAnyActiveTool())
555   Объявляет — UInteractiveTool* Tool = ToolManager->GetActiveTool(EToolSide::Mouse);
556   Объявляет — IInteractiveToolNestedAcceptCancelAPI* CancelAPI = Cast<IInteractiveToolNestedAcceptCancelAPI>(Tool);
557   Если (CancelAPI && CancelAPI->SupportsNestedCancelCommand() && CancelAPI->CanCurrentlyNestedCancel())
559     Если (CancelAPI->ExecuteNestedCancelCommand())
561       Завершает вызов без значения
566 Объявляет — UEditorInteractiveToolsContext* ToolsContext = GetInteractiveToolsContext();
567 Объявляет — const EToolShutdownType ShutdownType = ToolsContext->CanCancelActiveTool() ? EToolShutdownType::Cancel : EToolShutdownType::Completed;
568 Вызывает ToolsContext->EndTool(ShutdownType)
```

<a id="sym-583457"></a>

## UPCGEditorMode::RegisterToolWithSwitchConfirmation

Plugins/PCG/Source/PCGEditor/Private/EditorMode/PCGEdMode.cpp, строка 571 · function

```
void UPCGEditorMode::RegisterToolWithSwitchConfirmation(TSharedPtr<FUICommandInfo> UICommand,FString ToolIdentifier,UInteractiveToolBuilder * Builder)
```

AST · строки 571–604

```
573 Вызывает RegisterTool(UICommand, ToolIdentifier, Builder)
575 Если (!Toolkit.IsValid())
577   Завершает вызов без значения
580 Объявляет — UEditorInteractiveToolsContext* UseToolsContext = GetInteractiveToolsContext();
581 Если (!ensure(UseToolsContext))
583   Завершает вызов без значения
587 Вызывает Toolkit->GetToolkitCommands()->MapAction(UICommand, FExecuteAction::CreateWeakLambda(UseToolsContext, [this, ToolIdentifier, UseToolsContext]() { if (ConfirmDiscardOfActiveToolChanges()) { UseToolsContext->StartTool(ToolIdentifier); } }), FCanExecuteAction::CreateWeakLambda(UseToolsContext, [this, ToolIdentifier, UseToolsContext]() { return ShouldToolStartBeAllowed(ToolIdentifier) && UseToolsContext->ToolManager->CanActivateTool(EToolSide::Mouse, ToolIdentifier); }), FIsActionChecked::CreateWeakLambda(UseToolsContext, [ToolIdentifier, UseToolsContext]() { return UseToolsContext->IsToolActive(EToolSide::Mouse, ToolIdentifier); }), EUIActionRepeatMode::RepeatDisabled)
```

<a id="sym-583458"></a>

## UPCGEditorMode::RegisterToolWithSwitchConfirmation::__anon6056266d0702

Plugins/PCG/Source/PCGEditor/Private/EditorMode/PCGEdMode.cpp, строка 589 · function

```
UPCGEditorMode::RegisterToolWithSwitchConfirmation::__anon6056266d0702()
```

Лямбда AST · строки 589–594

```
588 Захват лямбды — [this, ToolIdentifier, UseToolsContext]
590 Если (ConfirmDiscardOfActiveToolChanges())
592   Вызывает UseToolsContext->StartTool(ToolIdentifier)
```

<a id="sym-583459"></a>

## UPCGEditorMode::RegisterToolWithSwitchConfirmation::__anon6056266d0802

Plugins/PCG/Source/PCGEditor/Private/EditorMode/PCGEdMode.cpp, строка 596 · function

```
UPCGEditorMode::RegisterToolWithSwitchConfirmation::__anon6056266d0802()
```

Лямбда AST · строки 596–598

```
595 Захват лямбды — [this, ToolIdentifier, UseToolsContext]
597 Возвращает ShouldToolStartBeAllowed(ToolIdentifier) && UseToolsContext->ToolManager->CanActivateTool(EToolSide::Mouse, ToolIdentifier)
```

<a id="sym-583460"></a>

## UPCGEditorMode::RegisterToolWithSwitchConfirmation::__anon6056266d0902

Plugins/PCG/Source/PCGEditor/Private/EditorMode/PCGEdMode.cpp, строка 600 · function

```
UPCGEditorMode::RegisterToolWithSwitchConfirmation::__anon6056266d0902()
```

Лямбда AST · строки 600–602

```
599 Захват лямбды — [ToolIdentifier, UseToolsContext]
601 Возвращает UseToolsContext->IsToolActive(EToolSide::Mouse, ToolIdentifier)
```

<a id="sym-583461"></a>

## UPCGEditorMode::ConfirmDiscardOfActiveToolChanges

Plugins/PCG/Source/PCGEditor/Private/EditorMode/PCGEdMode.cpp, строка 606 · function

```
bool UPCGEditorMode::ConfirmDiscardOfActiveToolChanges() const
```

AST · строки 606–620

```
608 Объявляет — const UEditorInteractiveToolsContext* ToolsContext = GetInteractiveToolsContext();
609 Если (!ToolsContext || !ToolsContext->CanAcceptActiveTool())
611   Возвращает true
614 Объявляет — const EAppReturnType::Type Choice = FMessageDialog::Open( EAppMsgType::YesNo, LOCTEXT("DiscardActiveToolChangesMessage", "The active tool has unapplied changes that will be discarded. Switch tools anyway?"), LOCTEXT("DiscardActiveToolChangesTitle", "Discard Tool Changes"));
619 Возвращает Choice == EAppReturnType::Yes
```

<a id="sym-583462"></a>

## UPCGEditorMode::ConfigureRealTimeViewportsOverride

Plugins/PCG/Source/PCGEditor/Private/EditorMode/PCGEdMode.cpp, строка 622 · function

```
void UPCGEditorMode::ConfigureRealTimeViewportsOverride(const bool bEnable)
```

AST · строки 622–645

```
624 Объявляет — const FLevelEditorModule& LevelEditorModule = FModuleManager::GetModuleChecked<FLevelEditorModule>("LevelEditor");
625 Объявляет — const TSharedPtr<ILevelEditor> LevelEditor = LevelEditorModule.GetFirstLevelEditor();
626 Если (LevelEditor.IsValid())
628   Объявляет — TArray<TSharedPtr<SLevelViewport>> Viewports = LevelEditor->GetViewports();
629   Перебор — for (const TSharedPtr<SLevelViewport>& ViewportWindow : Viewports)
631     Если (ViewportWindow.IsValid())
633       Объявляет — FEditorViewportClient& Viewport = ViewportWindow->GetAssetViewportClient();
634       Если (bEnable)
636         Вызывает Viewport.AddRealtimeOverride(bEnable, PCGEditorMode::Constants::PCGEditorModeDisplayName)
638       Иначе
640         Вызывает Viewport.RemoveRealtimeOverride(PCGEditorMode::Constants::PCGEditorModeDisplayName, false)
```

<a id="sym-583463"></a>

## UPCGEditorMode::GetCurrentToolSettings

Plugins/PCG/Source/PCGEditor/Private/EditorMode/PCGEdMode.cpp, строка 647 · function

```
UPCGInteractiveToolBaseSettings * UPCGEditorMode::GetCurrentToolSettings() const
```

AST · строки 647–670

```
649 Объявляет — UInteractiveToolManager* ToolManager = GetToolManager();
651 Если (ToolManager && ToolManager->HasAnyActiveTool())
653   Если (UInteractiveTool* Tool = ToolManager->GetActiveTool(EToolSide::Mouse))
655     Объявляет — TArray<UObject*> AllToolProperties = Tool->GetToolProperties(false);
657     Объявляет — UObject** FoundProperties = AllToolProperties.FindByPredicate([](const UObject* Candidate) { return Candidate->IsA<UPCGInteractiveToolBaseSettings>(); });
662     Если (FoundProperties)
664       Возвращает Cast<UPCGInteractiveToolBaseSettings>(*FoundProperties)
669 Возвращает nullptr
```

<a id="sym-583464"></a>

## UPCGEditorMode::GetCurrentToolSettings::__anon6056266d0a02

Plugins/PCG/Source/PCGEditor/Private/EditorMode/PCGEdMode.cpp, строка 658 · function

```
UPCGEditorMode::GetCurrentToolSettings::__anon6056266d0a02(const UObject* Candidate)
```

Лямбда AST · строки 658–660

```
657 Захват лямбды — []
659 Возвращает Candidate->IsA<UPCGInteractiveToolBaseSettings>()
```

<a id="sym-583465"></a>

## UPCGEditorMode::UPCGEditorMode

Plugins/PCG/Source/PCGEditor/Private/EditorMode/PCGEdMode.h, строка 23 · prototype

```
UPCGEditorMode::UPCGEditorMode()
```

[Разбор связанной реализации](symbols-0584.md#sym-583431)

<a id="sym-583466"></a>

## UPCGEditorMode::RegisterEditorMode

Plugins/PCG/Source/PCGEditor/Private/EditorMode/PCGEdMode.h, строка 25 · prototype

```
void UPCGEditorMode::RegisterEditorMode()
```

[Разбор связанной реализации](symbols-0584.md#sym-583432)

<a id="sym-583467"></a>

## UPCGEditorMode::UnregisterEditorMode

Plugins/PCG/Source/PCGEditor/Private/EditorMode/PCGEdMode.h, строка 26 · prototype

```
void UPCGEditorMode::UnregisterEditorMode()
```

[Разбор связанной реализации](symbols-0584.md#sym-583433)

<a id="sym-583468"></a>

## UPCGEditorMode::ProcessEditDelete

Plugins/PCG/Source/PCGEditor/Private/EditorMode/PCGEdMode.h, строка 29 · prototype

```
bool UPCGEditorMode::ProcessEditDelete()
```

[Разбор связанной реализации](symbols-0584.md#sym-583434)

Комментарий исходника

```
~Begin UEdMode interface
```

<a id="sym-583469"></a>

## UPCGEditorMode::ProcessEditCut

Plugins/PCG/Source/PCGEditor/Private/EditorMode/PCGEdMode.h, строка 30 · prototype

```
bool UPCGEditorMode::ProcessEditCut()
```

[Разбор связанной реализации](symbols-0584.md#sym-583435)

<a id="sym-583470"></a>

## UPCGEditorMode::CanAutoSave

Plugins/PCG/Source/PCGEditor/Private/EditorMode/PCGEdMode.h, строка 31 · prototype

```
bool UPCGEditorMode::CanAutoSave() const
```

[Разбор связанной реализации](symbols-0584.md#sym-583436)

<a id="sym-583471"></a>

## UPCGEditorMode::GetPivotForOrbit

Plugins/PCG/Source/PCGEditor/Private/EditorMode/PCGEdMode.h, строка 33 · prototype

```
bool UPCGEditorMode::GetPivotForOrbit(FVector & OutPivot) const
```

[Разбор связанной реализации](symbols-0584.md#sym-583437)

Комментарий исходника

```
Override the viewport pivot, if needed.
```

<a id="sym-583472"></a>

## UPCGEditorMode::Enter

Plugins/PCG/Source/PCGEditor/Private/EditorMode/PCGEdMode.h, строка 35 · prototype

```
void UPCGEditorMode::Enter()
```

[Разбор связанной реализации](symbols-0584.md#sym-583438)

Комментарий исходника

```
Focus event when the Editor enters PCG Editor Mode.
```

<a id="sym-583473"></a>

## UPCGEditorMode::Exit

Plugins/PCG/Source/PCGEditor/Private/EditorMode/PCGEdMode.h, строка 37 · prototype

```
void UPCGEditorMode::Exit()
```

[Разбор связанной реализации](symbols-0584.md#sym-583440)

Комментарий исходника

```
Focus event when the Editor leaves PCG Editor Mode.
```

<a id="sym-583474"></a>

## UPCGEditorMode::ShouldToolStartBeAllowed

Plugins/PCG/Source/PCGEditor/Private/EditorMode/PCGEdMode.h, строка 39 · prototype

```
bool UPCGEditorMode::ShouldToolStartBeAllowed(const FString & ToolIdentifier) const
```

[Разбор связанной реализации](symbols-0584.md#sym-583441)

Комментарий исходника

```
Used to restrict starting a tool, if a certain state is required beforehand.
```

<a id="sym-583475"></a>

## UPCGEditorMode::HasCustomViewportFocus

Plugins/PCG/Source/PCGEditor/Private/EditorMode/PCGEdMode.h, строка 40 · prototype

```
bool UPCGEditorMode::HasCustomViewportFocus() const
```

[Разбор связанной реализации](symbols-0584.md#sym-583442)

<a id="sym-583476"></a>

## UPCGEditorMode::ComputeCustomViewportFocus

Plugins/PCG/Source/PCGEditor/Private/EditorMode/PCGEdMode.h, строка 41 · prototype

```
FBox UPCGEditorMode::ComputeCustomViewportFocus() const
```

[Разбор связанной реализации](symbols-0584.md#sym-583443)

<a id="sym-583477"></a>

## UPCGEditorMode::IsSelectionAllowed

Plugins/PCG/Source/PCGEditor/Private/EditorMode/PCGEdMode.h, строка 42 · prototype

```
bool UPCGEditorMode::IsSelectionAllowed(AActor * InActor,bool bInSelection) const
```

[Разбор связанной реализации](symbols-0584.md#sym-583445)

<a id="sym-583478"></a>

## UPCGEditorMode::ModeTick

Plugins/PCG/Source/PCGEditor/Private/EditorMode/PCGEdMode.h, строка 43 · prototype

```
void UPCGEditorMode::ModeTick(float DeltaTime)
```

[Разбор связанной реализации](symbols-0584.md#sym-583450)

<a id="sym-583479"></a>

## UPCGEditorMode::GetCurrentToolSettings

Plugins/PCG/Source/PCGEditor/Private/EditorMode/PCGEdMode.h, строка 46 · prototype

```
UPCGInteractiveToolBaseSettings * UPCGEditorMode::GetCurrentToolSettings() const
```

[Разбор связанной реализации](symbols-0584.md#sym-583463)

<a id="sym-583480"></a>

## UPCGEditorMode::ActiveToolUsesTransformGizmo

Plugins/PCG/Source/PCGEditor/Private/EditorMode/PCGEdMode.h, строка 49 · prototype

```
bool UPCGEditorMode::ActiveToolUsesTransformGizmo() const
```

[Разбор связанной реализации](symbols-0584.md#sym-583448)

Комментарий исходника

```
True when the active PCG tool opts into the standard transform gizmo.
```

<a id="sym-583481"></a>

## UPCGEditorMode::CreateToolkit

Plugins/PCG/Source/PCGEditor/Private/EditorMode/PCGEdMode.h, строка 52 · prototype

```
void UPCGEditorMode::CreateToolkit()
```

[Разбор связанной реализации](symbols-0584.md#sym-583446)

<a id="sym-583482"></a>

## UPCGEditorMode::CreateWidgetHelper

Plugins/PCG/Source/PCGEditor/Private/EditorMode/PCGEdMode.h, строка 53 · prototype

```
TSharedRef<FLegacyEdModeWidgetHelper> UPCGEditorMode::CreateWidgetHelper()
```

[Разбор связанной реализации](symbols-0584.md#sym-583447)

<a id="sym-583483"></a>

## UPCGEditorMode::OnToolStarted

Plugins/PCG/Source/PCGEditor/Private/EditorMode/PCGEdMode.h, строка 55 · prototype

```
void UPCGEditorMode::OnToolStarted(UInteractiveToolManager * Manager,UInteractiveTool * Tool)
```

[Разбор связанной реализации](symbols-0584.md#sym-583449)

<a id="sym-583484"></a>

## UPCGEditorMode::OnToolEnded

Plugins/PCG/Source/PCGEditor/Private/EditorMode/PCGEdMode.h, строка 56 · prototype

```
void UPCGEditorMode::OnToolEnded(UInteractiveToolManager * Manager,UInteractiveTool * Tool)
```

[Разбор связанной реализации](symbols-0584.md#sym-583452)

<a id="sym-583485"></a>

## UPCGEditorMode::OnToolPostBuild

Plugins/PCG/Source/PCGEditor/Private/EditorMode/PCGEdMode.h, строка 57 · prototype

```
void UPCGEditorMode::OnToolPostBuild(UInteractiveToolManager * InToolManager,EToolSide InSide,UInteractiveTool * InBuiltTool,UInteractiveToolBuilder * InToolBuilder,const FToolBuilderState & ToolState)
```

[Разбор связанной реализации](symbols-0584.md#sym-583453)

<a id="sym-583486"></a>

## UPCGEditorMode::OnEditorClosed

Plugins/PCG/Source/PCGEditor/Private/EditorMode/PCGEdMode.h, строка 59 · prototype

```
void UPCGEditorMode::OnEditorClosed() const
```

[Разбор связанной реализации](symbols-0584.md#sym-583454)

<a id="sym-583487"></a>

## UPCGEditorMode::AcceptActiveToolActionOrTool

Plugins/PCG/Source/PCGEditor/Private/EditorMode/PCGEdMode.h, строка 60 · prototype

```
void UPCGEditorMode::AcceptActiveToolActionOrTool() const
```

[Разбор связанной реализации](symbols-0584.md#sym-583455)

<a id="sym-583488"></a>

## UPCGEditorMode::CancelActiveToolActionOrTool

Plugins/PCG/Source/PCGEditor/Private/EditorMode/PCGEdMode.h, строка 61 · prototype

```
void UPCGEditorMode::CancelActiveToolActionOrTool() const
```

[Разбор связанной реализации](symbols-0584.md#sym-583456)

<a id="sym-583489"></a>

## UPCGEditorMode::RegisterToolWithSwitchConfirmation

Plugins/PCG/Source/PCGEditor/Private/EditorMode/PCGEdMode.h, строка 64 · prototype

```
void UPCGEditorMode::RegisterToolWithSwitchConfirmation(TSharedPtr<FUICommandInfo> UICommand,FString ToolIdentifier,UInteractiveToolBuilder * Builder)
```

[Разбор связанной реализации](symbols-0584.md#sym-583457)

Комментарий исходника

```
Registers a tool like UEdMode::RegisterTool, then rebinds its command to confirm discarding unapplied changes before switching tools.
```

<a id="sym-583490"></a>

## UPCGEditorMode::ConfirmDiscardOfActiveToolChanges

Plugins/PCG/Source/PCGEditor/Private/EditorMode/PCGEdMode.h, строка 67 · prototype

```
bool UPCGEditorMode::ConfirmDiscardOfActiveToolChanges() const
```

[Разбор связанной реализации](symbols-0584.md#sym-583461)

Комментарий исходника

```
Returns true if the active tool has no unapplied changes, or if the user confirms discarding them.
```

<a id="sym-583491"></a>

## UPCGEditorMode::ConfigureRealTimeViewportsOverride

Plugins/PCG/Source/PCGEditor/Private/EditorMode/PCGEdMode.h, строка 69 · prototype

```
void UPCGEditorMode::ConfigureRealTimeViewportsOverride(bool bEnable)
```

[Разбор связанной реализации](symbols-0584.md#sym-583462)

<a id="sym-583492"></a>

## FPCGEditorModeCommands::FPCGEditorModeCommands

Plugins/PCG/Source/PCGEditor/Private/EditorMode/PCGEdModeCommands.cpp, строка 22 · function

```
FPCGEditorModeCommands::FPCGEditorModeCommands()
```

AST · строки 22–26

```
23 Инициализирует — : TCommands(/*InContextName=*/TEXT("PCGEditorModeCommands") , /*InContextDesc=*/LOCTEXT("PCGEditorModeCommands", "PCG Editor Mode") , /*InContextParent=*/NAME_None , /*InStyleSetName=*/FPCGEditorModeStyle::Get().GetStyleSetName())
26 Пустое тело функции.
```

<a id="sym-583493"></a>

## FPCGEditorModeCommands::RegisterCommands

Plugins/PCG/Source/PCGEditor/Private/EditorMode/PCGEdModeCommands.cpp, строка 28 · function

```
void FPCGEditorModeCommands::RegisterCommands()
```

AST · строки 28–28

```
28 Пустое тело функции.
```

<a id="sym-583494"></a>

## FPCGEditorModePaletteCommands::FPCGEditorModePaletteCommands

Plugins/PCG/Source/PCGEditor/Private/EditorMode/PCGEdModeCommands.cpp, строка 30 · function

```
FPCGEditorModePaletteCommands::FPCGEditorModePaletteCommands()
```

AST · строки 30–34

```
31 Инициализирует — : TCommands(TEXT("PCGEditorModePaletteCommands") , LOCTEXT("PCGEditorModePaletteCommands", "PCG Editor Mode - Palette") , /*Parent=*/NAME_None , /*IconStyleSet=*/FPCGEditorModeStyle::Get().GetStyleSetName())
34 Пустое тело функции.
```

<a id="sym-583495"></a>

## FPCGEditorModePaletteCommands::RegisterCommands

Plugins/PCG/Source/PCGEditor/Private/EditorMode/PCGEdModeCommands.cpp, строка 51 · function

```
void FPCGEditorModePaletteCommands::RegisterCommands()
```

AST · строки 51–59

```
54 Вызывает PCG_CONTEXT_COMMAND_INFO(LoadSplineContextPalette, TEXT("EnterSplineContext"), LOCTEXT("SplineContextLabel", "Spline"), LOCTEXT("SplineContextToolTip", "Enter 'Spline' context and open corresponding toolkit"), "PCGEditorMode.Context.DrawSpline")
55 Вызывает PCG_CONTEXT_COMMAND_INFO(LoadPaintContextPalette, TEXT("EnterPaintContext"), LOCTEXT("PaintContextLabel", "Paint"), LOCTEXT("PaintContextToolTip", "Enter 'Paint' context and open corresponding toolkit"), "PCGEditorMode.Context.Paint")
56 Вызывает PCG_CONTEXT_COMMAND_INFO(LoadVolumeContextPalette, TEXT("EnterVolumeContext"), LOCTEXT("VolumeContextLabel", "Volume"), LOCTEXT("VolumeContextToolTip", "Enter 'Volume' context and open corresponding toolkit"), "PCGEditorMode.Context.Volume")
57 Вызывает PCG_CONTEXT_COMMAND_INFO(LoadQueryContextPalette, TEXT("EnterQueryContext"), LOCTEXT("QueryContextLabel", "Query"), LOCTEXT("QueryContextToolTip", "Enter 'Query' context and open corresponding toolkit"), "PCGEditorMode.Context.Query")
58 Вызывает PCG_CONTEXT_COMMAND_INFO(LoadManualContextPalette, TEXT("EnterManualContext"), LOCTEXT("ManualContextLabel", "Manual"), LOCTEXT("ManualContextToolTip", "Enter 'Manual' context and open corresponding toolkit"), "PCGEditorMode.Context.Manual")
```

<a id="sym-583496"></a>

## FPCGEditorModeToolCommands::FPCGEditorModeToolCommands

Plugins/PCG/Source/PCGEditor/Private/EditorMode/PCGEdModeCommands.cpp, строка 63 · function

```
FPCGEditorModeToolCommands::FPCGEditorModeToolCommands()
```

AST · строки 63–67

```
64 Инициализирует — : TInteractiveToolCommands(TEXT("PCGEditorModeToolCommands") , LOCTEXT("PCGEditorModeToolCommands", "PCG Editor Mode - Tool Commands") , /*Parent=*/NAME_None , /*IconStyleSet=*/FPCGEditorModeStyle::Get().GetStyleSetName())
67 Пустое тело функции.
```

<a id="sym-583497"></a>

## FPCGEditorModeToolCommands::RegisterCommands

Plugins/PCG/Source/PCGEditor/Private/EditorMode/PCGEdModeCommands.cpp, строка 87 · function

```
void FPCGEditorModeToolCommands::RegisterCommands()
```

AST · строки 87–100

```
89 Вызывает TInteractiveToolCommands::RegisterCommands()
93 Вызывает PCG_TOOL_COMMAND_INFO(EnableDrawSplineTool, "DrawSplineTool", LOCTEXT("DrawSplineToolLabel", "Draw Spline"), LOCTEXT("DrawSplineToolTip", "Use the '{ToolTag}' tool to build a spline for PCG."), UPCGInteractiveToolSettings_Spline::StaticGetToolTag(), "PCGEditorMode.Tools.DrawSpline")
94 Вызывает PCG_TOOL_COMMAND_INFO(EnableDrawSurfaceTool, "DrawSurfaceTool", LOCTEXT("DrawSurfaceToolLabel", "Draw Spline Surface"), LOCTEXT("DrawSurfaceToolTip", "Use the '{ToolTag}' tool to build a closed spline representing an area for PCG."), UPCGInteractiveToolSettings_SplineSurface::StaticGetToolTag(), "PCGEditorMode.Tools.DrawSurface")
95 Вызывает PCG_TOOL_COMMAND_INFO(EnablePaintTool, "PaintTool", LOCTEXT("PaintToolLabel", "Paint"), LOCTEXT("PaintToolTip", "Use the '{ToolTag}' tool to apply PCG points with a brush."), UPCGInteractiveToolSettings_PaintTool::StaticGetToolTag(), "PCGEditorMode.Context.Paint")
96 Вызывает PCG_TOOL_COMMAND_INFO(EnableVolumeTool, "VolumeTool", LOCTEXT("VolumeToolLabel", "Volume"), LOCTEXT("VolumeToolTip", "Create or updates a volume in the scene using the '{ToolTag}' tool."), UPCGInteractiveToolSettings_Volume::StaticGetToolTag(), "PCGEditorMode.Tools.Volume")
97 Вызывает PCG_TOOL_COMMAND_INFO(EnableQueryTool, "QueryTool", LOCTEXT("QueryToolLabel", "Query"), LOCTEXT("QueryToolTip", "Queries scene data from raycasts."), UPCGQueryTool::StaticGetToolTag(), "PCGEditorMode.Tools.Query")
98 Вызывает PCG_TOOL_COMMAND_INFO(EnableIsolateTool, "IsolateTool", LOCTEXT("IsolateToolLabel", "Isolate"), LOCTEXT("IsolateToolTip", "Isolates content from the actor on a tag basis."), UPCGIsolateTool::StaticGetToolTag(), "PCGEditorMode.Tools.Isolate")
99 Вызывает PCG_TOOL_COMMAND_INFO(EnableManualEditTool, "ManualEditTool", LOCTEXT("ManualEditToolLabel", "Manual Edit"), LOCTEXT("ManualEditToolTip", "Use the '{ToolTag}' tool to manually edit Static Mesh Spawner instances on the selected actor's PCG components."), UPCGInteractiveToolSettings_ManualEdit::StaticGetToolTag(), "PCGEditorMode.Tools.ManualEdit")
```

<a id="sym-583498"></a>

## FPCGEditorModeToolCommands::RegisterAllToolCommands

Plugins/PCG/Source/PCGEditor/Private/EditorMode/PCGEdModeCommands.cpp, строка 102 · function

```
void FPCGEditorModeToolCommands::RegisterAllToolCommands()
```

AST · строки 102–110

```
104 Вызывает FPCGDrawSplineCommands::Register()
105 Вызывает FPCGPaintCommands::Register()
106 Вызывает FPCGVolumeCommands::Register()
107 Вызывает FPCGQueryCommands::Register()
108 Вызывает FPCGIsolateCommands::Register()
109 Вызывает FPCGManualEditCommands::Register()
```

<a id="sym-583499"></a>

## FPCGEditorModeToolCommands::UnregisterAllToolCommands

Plugins/PCG/Source/PCGEditor/Private/EditorMode/PCGEdModeCommands.cpp, строка 112 · function

```
void FPCGEditorModeToolCommands::UnregisterAllToolCommands()
```

AST · строки 112–120

```
114 Вызывает FPCGManualEditCommands::Unregister()
115 Вызывает FPCGIsolateCommands::Unregister()
116 Вызывает FPCGQueryCommands::Unregister()
117 Вызывает FPCGVolumeCommands::Unregister()
118 Вызывает FPCGPaintCommands::Unregister()
119 Вызывает FPCGDrawSplineCommands::Unregister()
```

<a id="sym-583500"></a>

## FPCGEditorModeToolCommands::GetToolDefaultObjectList

Plugins/PCG/Source/PCGEditor/Private/EditorMode/PCGEdModeCommands.cpp, строка 122 · function

```
void FPCGEditorModeToolCommands::GetToolDefaultObjectList(TArray<UInteractiveTool * > & ToolCDOs)
```

AST · строки 122–125

```
123 Пустое тело функции.
```

<a id="sym-583501"></a>

## FPCGEditorModeToolCommands::GetLineContextToolCommands

Plugins/PCG/Source/PCGEditor/Private/EditorMode/PCGEdModeCommands.cpp, строка 127 · function

```
TArray<TSharedPtr<FUICommandInfo>> FPCGEditorModeToolCommands::GetLineContextToolCommands()
```

AST · строки 127–130

```
129 Возвращает {EnableDrawSplineTool, EnableDrawSurfaceTool}
```

<a id="sym-583502"></a>

## FPCGEditorModeToolCommands::GetPaintContextToolCommands

Plugins/PCG/Source/PCGEditor/Private/EditorMode/PCGEdModeCommands.cpp, строка 132 · function

```
TArray<TSharedPtr<FUICommandInfo>> FPCGEditorModeToolCommands::GetPaintContextToolCommands()
```

AST · строки 132–135

```
134 Возвращает {EnablePaintTool}
```

<a id="sym-583503"></a>

## FPCGEditorModeToolCommands::GetVolumeContextToolCommands

Plugins/PCG/Source/PCGEditor/Private/EditorMode/PCGEdModeCommands.cpp, строка 137 · function

```
TArray<TSharedPtr<FUICommandInfo>> FPCGEditorModeToolCommands::GetVolumeContextToolCommands()
```

AST · строки 137–140

```
139 Возвращает {EnableVolumeTool}
```

<a id="sym-583504"></a>

## FPCGEditorModeToolCommands::GetQueryContextToolCommands

Plugins/PCG/Source/PCGEditor/Private/EditorMode/PCGEdModeCommands.cpp, строка 142 · function

```
TArray<TSharedPtr<FUICommandInfo>> FPCGEditorModeToolCommands::GetQueryContextToolCommands()
```

AST · строки 142–145

```
144 Возвращает { EnableQueryTool, EnableIsolateTool }
```

<a id="sym-583505"></a>

## FPCGEditorModeToolCommands::GetManualEditContextToolCommands

Plugins/PCG/Source/PCGEditor/Private/EditorMode/PCGEdModeCommands.cpp, строка 147 · function

```
TArray<TSharedPtr<FUICommandInfo>> FPCGEditorModeToolCommands::GetManualEditContextToolCommands()
```

AST · строки 147–150

```
149 Возвращает { EnableManualEditTool }
```

<a id="sym-583506"></a>

## FPCGEditorModeCommands::FPCGEditorModeCommands

Plugins/PCG/Source/PCGEditor/Private/EditorMode/PCGEdModeCommands.h, строка 12 · prototype

```
FPCGEditorModeCommands::FPCGEditorModeCommands()
```

[Разбор связанной реализации](symbols-0584.md#sym-583492)

<a id="sym-583507"></a>

## FPCGEditorModeCommands::RegisterCommands

Plugins/PCG/Source/PCGEditor/Private/EditorMode/PCGEdModeCommands.h, строка 14 · prototype

```
void FPCGEditorModeCommands::RegisterCommands()
```

[Разбор связанной реализации](symbols-0584.md#sym-583493)

<a id="sym-583508"></a>

## FPCGEditorModePaletteCommands::FPCGEditorModePaletteCommands

Plugins/PCG/Source/PCGEditor/Private/EditorMode/PCGEdModeCommands.h, строка 23 · prototype

```
FPCGEditorModePaletteCommands::FPCGEditorModePaletteCommands()
```

[Разбор связанной реализации](symbols-0584.md#sym-583494)

<a id="sym-583509"></a>

## FPCGEditorModePaletteCommands::RegisterCommands

Plugins/PCG/Source/PCGEditor/Private/EditorMode/PCGEdModeCommands.h, строка 34 · prototype

```
void FPCGEditorModePaletteCommands::RegisterCommands()
```

[Разбор связанной реализации](symbols-0584.md#sym-583495)

<a id="sym-583510"></a>

## FPCGEditorModeToolCommands::FPCGEditorModeToolCommands

Plugins/PCG/Source/PCGEditor/Private/EditorMode/PCGEdModeCommands.h, строка 43 · prototype

```
FPCGEditorModeToolCommands::FPCGEditorModeToolCommands()
```

[Разбор связанной реализации](symbols-0584.md#sym-583496)

<a id="sym-583511"></a>

## FPCGEditorModeToolCommands::RegisterCommands

Plugins/PCG/Source/PCGEditor/Private/EditorMode/PCGEdModeCommands.h, строка 45 · prototype

```
void FPCGEditorModeToolCommands::RegisterCommands()
```

[Разбор связанной реализации](symbols-0584.md#sym-583497)

<a id="sym-583512"></a>

## FPCGEditorModeToolCommands::RegisterAllToolCommands

Plugins/PCG/Source/PCGEditor/Private/EditorMode/PCGEdModeCommands.h, строка 48 · prototype

```
void FPCGEditorModeToolCommands::RegisterAllToolCommands()
```

[Разбор связанной реализации](symbols-0584.md#sym-583498)

Комментарий исходника

```
Register all Tool command sets. Call this in module startup
```

<a id="sym-583513"></a>

## FPCGEditorModeToolCommands::UnregisterAllToolCommands

Plugins/PCG/Source/PCGEditor/Private/EditorMode/PCGEdModeCommands.h, строка 51 · prototype

```
void FPCGEditorModeToolCommands::UnregisterAllToolCommands()
```

[Разбор связанной реализации](symbols-0584.md#sym-583499)

Комментарий исходника

```
Unregister all Tool command sets. Call this from module shutdown.
```

<a id="sym-583514"></a>

## FPCGEditorModeToolCommands::GetToolDefaultObjectList

Plugins/PCG/Source/PCGEditor/Private/EditorMode/PCGEdModeCommands.h, строка 54 · prototype

```
void FPCGEditorModeToolCommands::GetToolDefaultObjectList(TArray<UInteractiveTool * > & ToolCDOs)
```

[Разбор связанной реализации](symbols-0584.md#sym-583500)

Комментарий исходника

```
Needed to retrieve the CDOs to call GetActionSet directly on the tool.
```

<a id="sym-583515"></a>

## FPCGEditorModeToolCommands::GetLineContextToolCommands

Plugins/PCG/Source/PCGEditor/Private/EditorMode/PCGEdModeCommands.h, строка 67 · prototype

```
TArray<TSharedPtr<FUICommandInfo>> FPCGEditorModeToolCommands::GetLineContextToolCommands()
```

[Разбор связанной реализации](symbols-0584.md#sym-583501)

<a id="sym-583516"></a>

## FPCGEditorModeToolCommands::GetPaintContextToolCommands

Plugins/PCG/Source/PCGEditor/Private/EditorMode/PCGEdModeCommands.h, строка 71 · prototype

```
TArray<TSharedPtr<FUICommandInfo>> FPCGEditorModeToolCommands::GetPaintContextToolCommands()
```

[Разбор связанной реализации](symbols-0584.md#sym-583502)

<a id="sym-583517"></a>

## FPCGEditorModeToolCommands::GetVolumeContextToolCommands

Plugins/PCG/Source/PCGEditor/Private/EditorMode/PCGEdModeCommands.h, строка 75 · prototype

```
TArray<TSharedPtr<FUICommandInfo>> FPCGEditorModeToolCommands::GetVolumeContextToolCommands()
```

[Разбор связанной реализации](symbols-0584.md#sym-583503)

<a id="sym-583518"></a>

## FPCGEditorModeToolCommands::GetQueryContextToolCommands

Plugins/PCG/Source/PCGEditor/Private/EditorMode/PCGEdModeCommands.h, строка 80 · prototype

```
TArray<TSharedPtr<FUICommandInfo>> FPCGEditorModeToolCommands::GetQueryContextToolCommands()
```

[Разбор связанной реализации](symbols-0584.md#sym-583504)

<a id="sym-583519"></a>

## FPCGEditorModeToolCommands::GetManualEditContextToolCommands

Plugins/PCG/Source/PCGEditor/Private/EditorMode/PCGEdModeCommands.h, строка 84 · prototype

```
TArray<TSharedPtr<FUICommandInfo>> FPCGEditorModeToolCommands::GetManualEditContextToolCommands()
```

[Разбор связанной реализации](symbols-0584.md#sym-583505)

<a id="sym-583520"></a>

## DECLARE_TOOL_COMMANDS

Plugins/PCG/Source/PCGEditor/Private/EditorMode/PCGEdModeCommands.h, строка 102 · prototype

```
DECLARE_TOOL_COMMANDS(FPCGDrawSplineCommands)
```

[Одноимённые определения макроса](macros.md#macro-372)

Комментарий исходника

```
Define all tools commands here
```

<a id="sym-583521"></a>

## DECLARE_TOOL_COMMANDS

Plugins/PCG/Source/PCGEditor/Private/EditorMode/PCGEdModeCommands.h, строка 103 · prototype

```
DECLARE_TOOL_COMMANDS(FPCGDrawSurfaceCommands)
```

[Одноимённые определения макроса](macros.md#macro-372)

<a id="sym-583522"></a>

## DECLARE_TOOL_COMMANDS

Plugins/PCG/Source/PCGEditor/Private/EditorMode/PCGEdModeCommands.h, строка 104 · prototype

```
DECLARE_TOOL_COMMANDS(FPCGPaintCommands)
```

[Одноимённые определения макроса](macros.md#macro-372)

<a id="sym-583523"></a>

## DECLARE_TOOL_COMMANDS

Plugins/PCG/Source/PCGEditor/Private/EditorMode/PCGEdModeCommands.h, строка 105 · prototype

```
DECLARE_TOOL_COMMANDS(FPCGVolumeCommands)
```

[Одноимённые определения макроса](macros.md#macro-372)

<a id="sym-583524"></a>

## DECLARE_TOOL_COMMANDS

Plugins/PCG/Source/PCGEditor/Private/EditorMode/PCGEdModeCommands.h, строка 106 · prototype

```
DECLARE_TOOL_COMMANDS(FPCGQueryCommands)
```

[Одноимённые определения макроса](macros.md#macro-372)

<a id="sym-583525"></a>

## DECLARE_TOOL_COMMANDS

Plugins/PCG/Source/PCGEditor/Private/EditorMode/PCGEdModeCommands.h, строка 107 · prototype

```
DECLARE_TOOL_COMMANDS(FPCGIsolateCommands)
```

[Одноимённые определения макроса](macros.md#macro-372)

<a id="sym-583526"></a>

## DECLARE_TOOL_COMMANDS

Plugins/PCG/Source/PCGEditor/Private/EditorMode/PCGEdModeCommands.h, строка 108 · prototype

```
DECLARE_TOOL_COMMANDS(FPCGManualEditCommands)
```

[Одноимённые определения макроса](macros.md#macro-372)

<a id="sym-583527"></a>

## PCG::EditorMode::DispatchEditorNotification

Plugins/PCG/Source/PCGEditor/Private/EditorMode/PCGEdModeHelpers.h, строка 12 · function

```
void PCG::EditorMode::DispatchEditorNotification(const FText & Text,const FText & SubText=FText{},const float Duration=DefaultNotificationDuration)
```

AST · строки 12–19

```
14 Объявляет — FNotificationInfo NotificationInfo(std::move(Text));
15 Записывает в NotificationInfo.ExpireDuration значение Duration
16 Записывает в NotificationInfo.bFireAndForget значение true
17 Записывает в NotificationInfo.SubText значение std::move(SubText)
18 Вызывает FSlateNotificationManager::Get().AddNotification(NotificationInfo)
```

<a id="sym-583528"></a>

## UPCGEditorModeSettings::UPCGEditorModeSettings

Plugins/PCG/Source/PCGEditor/Private/EditorMode/PCGEdModeSettings.cpp, строка 10 · function

```
UPCGEditorModeSettings::UPCGEditorModeSettings(const FObjectInitializer & ObjectInitializer)
```

AST · строки 10–28

```
11 Инициализирует — : UDeveloperSettings(ObjectInitializer)
13 Объявляет — FPCGPerInteractiveToolSettingSettings& DrawSpline = InteractiveToolSettings.Emplace_GetRef();
14 Записывает в DrawSpline.SettingsClass значение UPCGInteractiveToolSettings_Spline::StaticClass()
15 Записывает в DrawSpline.DefaultGraph значение TSoftObjectPtr<UPCGGraphInterface>(FSoftObjectPath(TEXT("/PCG/EdMode/DrawSpline/SpacingTool.SpacingTool")))
17 Объявляет — FPCGPerInteractiveToolSettingSettings& DrawSplineSurface = InteractiveToolSettings.Emplace_GetRef();
18 Записывает в DrawSplineSurface.SettingsClass значение UPCGInteractiveToolSettings_SplineSurface::StaticClass()
19 Записывает в DrawSplineSurface.DefaultGraph значение TSoftObjectPtr<UPCGGraphInterface>(FSoftObjectPath(TEXT("/PCG/EdMode/DrawSplineSurface/AreaTool.AreaTool")))
21 Объявляет — FPCGPerInteractiveToolSettingSettings& PaintTool = InteractiveToolSettings.Emplace_GetRef();
22 Записывает в PaintTool.SettingsClass значение UPCGInteractiveToolSettings_PaintTool::StaticClass()
23 Записывает в PaintTool.DefaultGraph значение TSoftObjectPtr<UPCGGraphInterface>(FSoftObjectPath(TEXT("/PCG/EdMode/Paint/PlaceTool.PlaceTool")))
25 Объявляет — FPCGPerInteractiveToolSettingSettings& CreateVolume = InteractiveToolSettings.Emplace_GetRef();
26 Записывает в CreateVolume.SettingsClass значение UPCGInteractiveToolSettings_Volume::StaticClass()
27 Записывает в CreateVolume.DefaultGraph значение TSoftObjectPtr<UPCGGraphInterface>(FSoftObjectPath(TEXT("/PCG/EdMode/Volume/ScatterTool.ScatterTool")))
```

<a id="sym-583529"></a>

## UPCGEditorModeSettings::UPCGEditorModeSettings

Plugins/PCG/Source/PCGEditor/Private/EditorMode/PCGEdModeSettings.h, строка 33 · prototype

```
UPCGEditorModeSettings::UPCGEditorModeSettings(const FObjectInitializer & ObjectInitializer)
```

[Разбор связанной реализации](symbols-0584.md#sym-583528)

<a id="sym-583530"></a>

## UPCGEditorModeSettings::GetContainerName

Plugins/PCG/Source/PCGEditor/Private/EditorMode/PCGEdModeSettings.h, строка 35 · function

```
FName UPCGEditorModeSettings::GetContainerName() const
```

Возвращает результат FName с аргументами "Editor". Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 35–35

```
35 Возвращает FName("Editor")
```

<a id="sym-583531"></a>

## UPCGEditorModeSettings::GetCategoryName

Plugins/PCG/Source/PCGEditor/Private/EditorMode/PCGEdModeSettings.h, строка 36 · function

```
FName UPCGEditorModeSettings::GetCategoryName() const
```

Возвращает результат FName с аргументами "Plugins". Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 36–36

```
36 Возвращает FName("Plugins")
```

<a id="sym-583532"></a>

## UPCGEditorModeSettings::GetSectionName

Plugins/PCG/Source/PCGEditor/Private/EditorMode/PCGEdModeSettings.h, строка 37 · function

```
FName UPCGEditorModeSettings::GetSectionName() const
```

Возвращает результат FName с аргументами "PCGEditorMode". Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 37–37

```
37 Возвращает FName("PCGEditorMode")
```

<a id="sym-583533"></a>

## FPCGEditorModeStyle::Register

Plugins/PCG/Source/PCGEditor/Private/EditorMode/PCGEdModeStyle.cpp, строка 25 · function

```
void FPCGEditorModeStyle::Register()
```

AST · строки 25–28

```
27 Вызывает FSlateStyleRegistry::RegisterSlateStyle(Get())
```

<a id="sym-583534"></a>

## FPCGEditorModeStyle::Unregister

Plugins/PCG/Source/PCGEditor/Private/EditorMode/PCGEdModeStyle.cpp, строка 30 · function

```
void FPCGEditorModeStyle::Unregister()
```

AST · строки 30–33

```
32 Вызывает FSlateStyleRegistry::UnRegisterSlateStyle(Get())
```

<a id="sym-583535"></a>

## FPCGEditorModeStyle::FPCGEditorModeStyle

Plugins/PCG/Source/PCGEditor/Private/EditorMode/PCGEdModeStyle.cpp, строка 35 · function

```
FPCGEditorModeStyle::FPCGEditorModeStyle()
```

AST · строки 35–104

```
36 Инициализирует — : FSlateStyleSet(PCGEdModeStyle::Constants::StyleSet)
38 Объявляет — using namespace PCGEdModeStyle::Constants;
40 Объявляет — const FVector2D Icon16x16(16.0f, 16.0f);
41 Объявляет — const FVector2D Icon20x20(20.0f, 20.0f);
42 Объявляет — const FVector2D Icon40x40(40.0f, 40.0f);
45 Вызывает SetParentStyleName("CoreStyle")
47 Вызывает FSlateStyleSet::SetContentRoot(FPaths::EngineDir() / TEXT("Plugins/PCG/Content"))
48 Вызывает FSlateStyleSet::SetCoreContentRoot(FPaths::EngineContentDir() / TEXT("Slate"))
50 Объявляет — const FTextBlockStyle& NormalText = FAppStyle::Get().GetWidgetStyle<FTextBlockStyle>("NormalText");
55 Записывает в DefaultBrush значение new IMAGE_BRUSH_SVG("Icons/EdMode/Warning", Icon40x40)
56 Вызывает Set(DefaultBrushStyle, DefaultBrush)
59 Вызывает Set("PCGEditorModeIcon", new IMAGE_BRUSH_SVG("Icons/PCG_64", Icon20x20))
64 Вызывает Set("PCGEditorMode.Context.DrawSpline", new IMAGE_BRUSH_SVG("Icons/EdMode/DrawSpline", Icon20x20))
65 Вызывает Set("PCGEditorMode.Context.Paint", new IMAGE_BRUSH_SVG("Icons/EdMode/Paint", Icon20x20))
66 Вызывает Set("PCGEditorMode.Context.Volume", new IMAGE_BRUSH_SVG("Icons/EdMode/Volume", Icon20x20))
67 Вызывает Set("PCGEditorMode.Context.Select", new IMAGE_BRUSH_SVG("Icons/EdMode/Select", Icon20x20))
68 Вызывает Set("PCGEditorMode.Context.Query", new IMAGE_BRUSH_SVG("Icons/EdMode/Select", Icon20x20))
69 Вызывает Set("PCGEditorMode.Context.Manual", new IMAGE_BRUSH_SVG("Icons/EdMode/Manual", Icon20x20))
74 Вызывает Set("PCGEditorMode.Tools.DrawSpline", new IMAGE_BRUSH_SVG("Icons/EdMode/DrawSpline", Icon20x20))
75 Вызывает Set("PCGEditorMode.Tools.DrawSurface", new IMAGE_BRUSH_SVG("Icons/EdMode/DrawSurface", Icon20x20))
76 Вызывает Set("PCGEditorMode.Tools.Paint", new IMAGE_BRUSH_SVG("Icons/EdMode/Paint", Icon20x20))
77 Вызывает Set("PCGEditorMode.Tools.Volume", new IMAGE_BRUSH_SVG("Icons/EdMode/Volume", Icon20x20))
78 Вызывает Set("PCGEditorMode.Tools.Query", new IMAGE_BRUSH_SVG("Icons/EdMode/Select", Icon20x20))
79 Вызывает Set("PCGEditorMode.Tools.ManualEdit", new IMAGE_BRUSH_SVG("Icons/EdMode/Manual", Icon20x20))
84 Объявляет — FLinearColor ViewportOverlayBackgroundColor = FStyleColors::Foreground.GetSpecifiedColor();
85 Записывает в ViewportOverlayBackgroundColor.A значение 0.1f
86 Вызывает Set("PCGEditorMode.OverlayBackgroundBrush", new FSlateRoundedBoxBrush(ViewportOverlayBackgroundColor, 8.0f, FStyleColors::Dropdown, 0.0))
88 Объявляет — const FLinearColor ContextPaletteColor = FStyleColors::Dropdown.GetSpecifiedColor();
89 Вызывает Set("PCGEditorMode.ContextPaletteBrush", new FSlateRoundedBoxBrush(ContextPaletteColor, FVector4(8.0f, 0.0f, 0.0f, 8.0f), FStyleColors::Dropdown, 0.0))
92 Объявляет — const FLinearColor ContextToolsPaletteColor = FStyleColors::Panel.GetSpecifiedColor();
93 Вызывает Set("PCGEditorMode.ContextToolsPaletteBrush", new FSlateRoundedBoxBrush(ContextToolsPaletteColor, FVector4(0.0f, 8.0f, 8.0f, 0.0f), FStyleColors::Dropdown, 0.0))
99 Объявляет — FCheckBoxStyle ToggleButtonStyle = FAppStyle::Get().GetWidgetStyle<FCheckBoxStyle>("ToggleButtonCheckbox");
100 Вызывает ToggleButtonStyle.SetCheckedPressedImage(FSlateRoundedBoxBrush(FStyleColors::Primary, 4.0f))
101 Вызывает ToggleButtonStyle.SetPadding(FMargin(4.0f, 2.0f))
102 Вызывает Set("PaletteToggleButton", ToggleButtonStyle)
```

<a id="sym-583536"></a>

## FPCGEditorModeStyle::Get

Plugins/PCG/Source/PCGEditor/Private/EditorMode/PCGEdModeStyle.cpp, строка 106 · function

```
const FPCGEditorModeStyle & FPCGEditorModeStyle::Get()
```

Границы Ctags · строки 106–110

```
108 Объявляет — static FPCGEditorModeStyle Instance;
109 Возвращает Instance
```

<a id="sym-583537"></a>

## FPCGEditorModeStyle::Register

Plugins/PCG/Source/PCGEditor/Private/EditorMode/PCGEdModeStyle.h, строка 13 · prototype

```
void FPCGEditorModeStyle::Register()
```

[Разбор связанной реализации](symbols-0584.md#sym-583533)

<a id="sym-583538"></a>

## FPCGEditorModeStyle::Unregister

Plugins/PCG/Source/PCGEditor/Private/EditorMode/PCGEdModeStyle.h, строка 14 · prototype

```
void FPCGEditorModeStyle::Unregister()
```

[Разбор связанной реализации](symbols-0584.md#sym-583534)

<a id="sym-583539"></a>

## FPCGEditorModeStyle::Get

Plugins/PCG/Source/PCGEditor/Private/EditorMode/PCGEdModeStyle.h, строка 16 · prototype

```
const FPCGEditorModeStyle & FPCGEditorModeStyle::Get()
```

[Разбор связанной реализации](symbols-0584.md#sym-583536)

<a id="sym-583540"></a>

## FPCGEditorModeStyle::FPCGEditorModeStyle

Plugins/PCG/Source/PCGEditor/Private/EditorMode/PCGEdModeStyle.h, строка 19 · prototype

```
FPCGEditorModeStyle::FPCGEditorModeStyle()
```

[Разбор связанной реализации](symbols-0584.md#sym-583535)

<a id="sym-583541"></a>

## FPCGEditorModeToolkitBuilder::FPCGEditorModeToolkitBuilder

Plugins/PCG/Source/PCGEditor/Private/EditorMode/PCGEdModeToolkit.cpp, строка 41 · function

```
FPCGEditorModeToolkitBuilder::FPCGEditorModeToolkitBuilder(FToolkitBuilderArgs & Args)
```

AST · строки 41–43

```
41 Инициализирует — : FToolkitBuilder(Args)
42 Пустое тело функции.
```

<a id="sym-583542"></a>

## FPCGEditorModeToolkitBuilder::UpdateContentForCategory

Plugins/PCG/Source/PCGEditor/Private/EditorMode/PCGEdModeToolkit.cpp, строка 45 · function

```
void FPCGEditorModeToolkitBuilder::UpdateContentForCategory(FName InActiveCategoryName,FText InActiveCategoryText)
```

AST · строки 45–156

```
47 Если ( !MainContentVerticalBox.IsValid() )
49   Завершает вызов без значения
52 Если (ToolkitSections->ModeWarningArea)
54   Операция — MainContentVerticalBox->AddSlot() .AutoHeight() .HAlign(HAlign_Fill) .Padding(5) [ ToolkitSections->ModeWarningArea->AsShared() ]
63 Если (ToolkitSections->Header)
65   Операция — MainContentVerticalBox->AddSlot() .AutoHeight() .HAlign(HAlign_Fill) .Padding(0) [ ToolkitSections->Header->AsShared() ]
74 Операция — MainContentVerticalBox->AddSlot() .AutoHeight() .HAlign(HAlign_Fill) .Padding(0) [ GetToolPaletteWidget() ]
82 Если (ToolkitSections->ToolPresetArea)
84   Операция — MainContentVerticalBox->AddSlot() .AutoHeight() .HAlign(HAlign_Fill) .Padding(0) [ SNew(SBorder) .HAlign(HAlign_Fill) .Padding(Style.ActiveToolTitleBorderPadding) [ ToolkitSections->ToolPresetArea->AsShared() ] ]
98 Операция — MainContentVerticalBox->AddSlot() .AutoHeight() [ *FSeparatorTemplates::SmallHorizontalBackgroundNoBorder() .BindVisibility(TAttribute<EVisibility>::CreateLambda([this]() { return ActivePaletteButtonVisibility; })) ]
108 Если (ToolkitSections->ToolWarningArea)
110   Операция — MainContentVerticalBox->AddSlot() .AutoHeight() .HAlign(HAlign_Fill) .Padding(5) [ ToolkitSections->ToolWarningArea->AsShared() ]
119 Если (ToolkitSections->ToolHeader)
121   Операция — MainContentVerticalBox->AddSlot() .AutoHeight() .HAlign(HAlign_Fill) .Padding(0) [ ToolkitSections->ToolHeader->AsShared() ]
130 Если (ToolkitSections->DetailsView)
132   Операция — MainContentVerticalBox->AddSlot() .HAlign(HAlign_Fill) .FillHeight(1.f) [ SNew(SBorder) .BorderImage(&Style.ToolDetailsBackgroundBrush) .Padding(0.f, 2.f, 0.f, 2.f) [ ToolkitSections->DetailsView->AsShared() ] ]
145 Если (ToolkitSections->Footer)
147   Операция — MainContentVerticalBox->AddSlot() .AutoHeight() .HAlign(HAlign_Fill) .VAlign(VAlign_Bottom) .Padding(0) [ ToolkitSections->Footer->AsShared() ]
```

<a id="sym-583543"></a>

## FPCGEditorModeToolkitBuilder::UpdateContentForCategory::__anon41c811130102

Plugins/PCG/Source/PCGEditor/Private/EditorMode/PCGEdModeToolkit.cpp, строка 103 · function

```
FPCGEditorModeToolkitBuilder::UpdateContentForCategory::__anon41c811130102()
```

Лямбда AST · строки 103–105

```
102 Захват лямбды — [this]
104 Возвращает ActivePaletteButtonVisibility
```

<a id="sym-583544"></a>

## FPCGToolPalette::FPCGToolPalette

Plugins/PCG/Source/PCGEditor/Private/EditorMode/PCGEdModeToolkit.cpp, строка 158 · function

```
FPCGToolPalette::FPCGToolPalette(TSharedPtr<FUICommandInfo> InLoadToolPaletteAction,const TArray<TSharedPtr<FUICommandInfo>> & InPaletteActions)
```

AST · строки 158–161

```
159 Инициализирует — : FToolPalette(InLoadToolPaletteAction, InPaletteActions)
160 Пустое тело функции.
```

<a id="sym-583545"></a>

## FPCGEditorModeToolkit::Init

Plugins/PCG/Source/PCGEditor/Private/EditorMode/PCGEdModeToolkit.cpp, строка 163 · function

```
void FPCGEditorModeToolkit::Init(const TSharedPtr<IToolkitHost> & InitToolkitHost,const TWeakObjectPtr<UEdMode> OwningMode)
```

AST · строки 163–188

```
166 Записывает в bUsesToolkitBuilder значение true
168 Вызывает FModeToolkit::Init(InitToolkitHost, OwningMode)
170 Вызывает RegisterToolkitCallbacks()
172 Вызывает RegisterPalettes()
174 Вызывает CreateWidgets()
176 Вызывает ClearToolNotification()
177 Вызывает ClearToolWarning()
179 Операция — SAssignNew(ToolkitWidget, SBorder) .HAlign(HAlign_Fill) .Padding(0) .BorderImage(FAppStyle::GetBrush("ToolPanel.GroupBorder")) [ ToolkitBuilder->GenerateWidget()->AsShared() ]
187 Вызывает ShowModeWarnings()
```

<a id="sym-583546"></a>

## FPCGEditorModeToolkit::GetToolkitFName

Plugins/PCG/Source/PCGEditor/Private/EditorMode/PCGEdModeToolkit.cpp, строка 190 · function

```
FName FPCGEditorModeToolkit::GetToolkitFName() const
```

Возвращает результат FName с аргументами "PCGEditorMode". Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 190–193

```
192 Возвращает FName("PCGEditorMode")
```

<a id="sym-583547"></a>

## FPCGEditorModeToolkit::GetBaseToolkitName

Plugins/PCG/Source/PCGEditor/Private/EditorMode/PCGEdModeToolkit.cpp, строка 195 · function

```
FText FPCGEditorModeToolkit::GetBaseToolkitName() const
```

Возвращает результат LOCTEXT с аргументами "DisplayName", "PCGEditorMode Tool". Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 195–198

```
197 Возвращает LOCTEXT("DisplayName", "PCGEditorMode Tool")
```

<a id="sym-583548"></a>

## FPCGEditorModeToolkit::GetToolPaletteNames

Plugins/PCG/Source/PCGEditor/Private/EditorMode/PCGEdModeToolkit.cpp, строка 200 · function

```
void FPCGEditorModeToolkit::GetToolPaletteNames(TArray<FName> & PaletteNames) const
```

Передаёт управление PaletteNames.Emplace с аргументами "PCG Toolkit". Сам вызов записан как отдельная инструкция.

AST · строки 200–203

```
202 Вызывает PaletteNames.Emplace("PCG Toolkit")
```

<a id="sym-583549"></a>

## FPCGEditorModeToolkit::GetToolPaletteDisplayName

Plugins/PCG/Source/PCGEditor/Private/EditorMode/PCGEdModeToolkit.cpp, строка 205 · function

```
FText FPCGEditorModeToolkit::GetToolPaletteDisplayName(const FName PaletteName) const
```

Возвращает результат FText::FromName с аргументами PaletteName. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 205–208

```
207 Возвращает FText::FromName(PaletteName)
```

<a id="sym-583550"></a>

## FPCGEditorModeToolkit::OnToolPaletteChanged

Plugins/PCG/Source/PCGEditor/Private/EditorMode/PCGEdModeToolkit.cpp, строка 210 · function

```
void FPCGEditorModeToolkit::OnToolPaletteChanged(const FName PaletteName)
```

Передаёт управление ensure с аргументами false. Сам вызов записан как отдельная инструкция.

AST · строки 210–214

```
213 Вызывает ensure(false)
```

<a id="sym-583551"></a>

## FPCGEditorModeToolkit::BuildToolPalette

Plugins/PCG/Source/PCGEditor/Private/EditorMode/PCGEdModeToolkit.cpp, строка 216 · function

```
void FPCGEditorModeToolkit::BuildToolPalette(FName Palette,class FToolBarBuilder & ToolbarBuilder)
```

AST · строки 216–224

```
218 Если (!OwningEditorMode.IsValid())
220   Завершает вызов без значения
223 Вызывает FModeToolkit::BuildToolPalette(Palette, ToolbarBuilder)
```

<a id="sym-583552"></a>

## FPCGEditorModeToolkit::GetActiveToolDisplayName

Plugins/PCG/Source/PCGEditor/Private/EditorMode/PCGEdModeToolkit.cpp, строка 226 · function

```
FText FPCGEditorModeToolkit::GetActiveToolDisplayName() const
```

AST · строки 226–229

```
228 Возвращает CachedActiveToolInfo.ToolDisplayName
```

<a id="sym-583553"></a>

## FPCGEditorModeToolkit::GetActiveToolMessage

Plugins/PCG/Source/PCGEditor/Private/EditorMode/PCGEdModeToolkit.cpp, строка 231 · function

```
FText FPCGEditorModeToolkit::GetActiveToolMessage() const
```

AST · строки 231–234

```
233 Возвращает CachedActiveToolInfo.ToolDisplayMessage
```

<a id="sym-583554"></a>

## FPCGEditorModeToolkit::OnToolStarted

Plugins/PCG/Source/PCGEditor/Private/EditorMode/PCGEdModeToolkit.cpp, строка 236 · function

```
void FPCGEditorModeToolkit::OnToolStarted(UInteractiveToolManager * Manager,UInteractiveTool * Tool)
```

AST · строки 236–258

```
238 Вызывает ClearToolNotification()
239 Вызывает ClearToolWarning()
241 Вызывает UpdateActiveTool()
243 Если (IsHosted())
245   Вызывает GetToolkitHost()->AddViewportOverlayWidget(AcceptToolWidget.ToSharedRef())
247   Вызывает AcceptToolWidget->Invalidate(EInvalidateWidgetReason::Volatility)
250 Если (ToolPresetSection.IsValid() && GetActivePCGToolPalette().IsValid())
252   Вызывает ToolPresetSection->HidePresets(false)
254   Записывает в LastPaletteWithActiveTool значение GetActivePCGToolPalette()->LoadToolPaletteAction->GetCommandName()
257 Вызывает UpdatePresets()
```

<a id="sym-583555"></a>

## FPCGEditorModeToolkit::OnToolEnded

Plugins/PCG/Source/PCGEditor/Private/EditorMode/PCGEdModeToolkit.cpp, строка 260 · function

```
void FPCGEditorModeToolkit::OnToolEnded(UInteractiveToolManager * Manager,UInteractiveTool * Tool)
```

AST · строки 260–281

```
262 Если (IsHosted())
264   Вызывает GetToolkitHost()->RemoveViewportOverlayWidget(AcceptToolWidget.ToSharedRef())
267 Если (ToolPresetSection.IsValid())
269   Вызывает LastPaletteWithActiveTool.Reset()
270   Вызывает UpdatePresets()
273 Вызывает ModeDetailsView->SetObject(nullptr)
275 Вызывает ToolkitBuilder->SetActivePaletteCommandsVisibility(EVisibility::Visible)
277 Вызывает ClearToolNotification()
278 Вызывает ClearToolWarning()
280 Вызывает UnregisterToolCallbacks(Tool)
```

<a id="sym-583556"></a>

## FPCGEditorModeToolkit::PostToolNotification

Plugins/PCG/Source/PCGEditor/Private/EditorMode/PCGEdModeToolkit.cpp, строка 283 · function

```
void FPCGEditorModeToolkit::PostToolNotification(const FText & Message)
```

AST · строки 283–293

```
285 Вызывает ClearToolNotification()
287 Объявляет — UStatusBarSubsystem* StatusBarSubsystem = GEditor->GetEditorSubsystem<UStatusBarSubsystem>();
288 Объявляет — const TSharedPtr<FAssetEditorModeUILayer> ModeUILayerPtr = ModeUILayer.Pin();
289 Если (StatusBarSubsystem && ModeUILayerPtr)
291   Записывает в ActiveToolMessageHandle значение StatusBarSubsystem->PushStatusBarMessage(ModeUILayerPtr->GetStatusBarName(), Message)
```

<a id="sym-583557"></a>

## FPCGEditorModeToolkit::ClearToolNotification

Plugins/PCG/Source/PCGEditor/Private/EditorMode/PCGEdModeToolkit.cpp, строка 295 · function

```
void FPCGEditorModeToolkit::ClearToolNotification()
```

AST · строки 295–305

```
297 Объявляет — UStatusBarSubsystem* StatusBarSubsystem = GEditor->GetEditorSubsystem<UStatusBarSubsystem>();
298 Объявляет — const TSharedPtr<FAssetEditorModeUILayer> ModeUILayerPtr = ModeUILayer.Pin();
299 Если (StatusBarSubsystem && ModeUILayerPtr)
301   Вызывает StatusBarSubsystem->PopStatusBarMessage(ModeUILayerPtr->GetStatusBarName(), ActiveToolMessageHandle)
304 Вызывает ActiveToolMessageHandle.Reset()
```

<a id="sym-583558"></a>

## FPCGEditorModeToolkit::PostToolWarning

Plugins/PCG/Source/PCGEditor/Private/EditorMode/PCGEdModeToolkit.cpp, строка 307 · function

```
void FPCGEditorModeToolkit::PostToolWarning(const FText & Message)
```

AST · строки 307–312

```
309 Вызывает check(ToolkitSections && ToolkitSections->ToolWarningArea)
310 Вызывает ToolkitSections->ToolWarningArea->SetText(Message)
311 Вызывает ToolkitSections->ToolWarningArea->SetVisibility(EVisibility::Visible)
```

<a id="sym-583559"></a>

## FPCGEditorModeToolkit::ClearToolWarning

Plugins/PCG/Source/PCGEditor/Private/EditorMode/PCGEdModeToolkit.cpp, строка 314 · function

```
void FPCGEditorModeToolkit::ClearToolWarning()
```

AST · строки 314–319

```
316 Вызывает check(ToolkitSections && ToolkitSections->ToolWarningArea)
317 Вызывает ToolkitSections->ToolWarningArea->SetText(FText())
318 Вызывает ToolkitSections->ToolWarningArea->SetVisibility(EVisibility::Collapsed)
```

<a id="sym-583560"></a>

## FPCGEditorModeToolkit::ShowModeWarnings

Plugins/PCG/Source/PCGEditor/Private/EditorMode/PCGEdModeToolkit.cpp, строка 321 · function

```
void FPCGEditorModeToolkit::ShowModeWarnings()
```

AST · строки 321–339

```
323 Объявляет — FText WarningText{};
324 Если (GEditor->bIsSimulatingInEditor)
326   Записывает в WarningText значение LOCTEXT("SimulatingWarning", "Cannot use PCG Editor Mode while simulating.")
328 Иначе
328   Если (GEditor->PlayWorld != nullptr)
330     Записывает в WarningText значение LOCTEXT("PIEWarning", "Cannot use PCG Editor Mode in PIE.")
333 Если (!WarningText.IdenticalTo(ActiveWarning))
335   Записывает в ActiveWarning значение WarningText
336   Вызывает ToolkitSections->ModeWarningArea->SetVisibility(ActiveWarning.IsEmpty() ? EVisibility::Collapsed : EVisibility::Visible)
337   Вызывает ToolkitSections->ModeWarningArea->SetText(ActiveWarning)
```

<a id="sym-583561"></a>

## FPCGEditorModeToolkit::OnActiveViewportChanged

Plugins/PCG/Source/PCGEditor/Private/EditorMode/PCGEdModeToolkit.cpp, строка 341 · function

```
void FPCGEditorModeToolkit::OnActiveViewportChanged(TSharedPtr<IAssetViewport> OldViewport,TSharedPtr<IAssetViewport> NewViewport) const
```

AST · строки 341–348

```
344 Если (ToolkitBuilder->HasActivePalette())
346   Вызывает GetScriptableEditorMode()->GetInteractiveToolsContext()->EndTool(EToolShutdownType::Cancel)
```

<a id="sym-583562"></a>

## FPCGEditorModeToolkit::GetActiveToolIcon

Plugins/PCG/Source/PCGEditor/Private/EditorMode/PCGEdModeToolkit.cpp, строка 350 · function

```
const FSlateBrush * FPCGEditorModeToolkit::GetActiveToolIcon() const
```

AST · строки 350–353

```
352 Возвращает CachedActiveToolInfo.ToolIcon
```

<a id="sym-583563"></a>

## FPCGEditorModeToolkit::IsAcceptButtonEnabled

Plugins/PCG/Source/PCGEditor/Private/EditorMode/PCGEdModeToolkit.cpp, строка 355 · function

```
bool FPCGEditorModeToolkit::IsAcceptButtonEnabled() const
```

AST · строки 355–358

```
357 Возвращает GetScriptableEditorMode()->GetInteractiveToolsContext()->CanAcceptActiveTool()
```

<a id="sym-583564"></a>

## FPCGEditorModeToolkit::IsCancelButtonEnabled

Plugins/PCG/Source/PCGEditor/Private/EditorMode/PCGEdModeToolkit.cpp, строка 360 · function

```
bool FPCGEditorModeToolkit::IsCancelButtonEnabled() const
```

AST · строки 360–363

```
362 Возвращает GetScriptableEditorMode()->GetInteractiveToolsContext()->CanCancelActiveTool()
```

<a id="sym-583565"></a>

## FPCGEditorModeToolkit::GetAcceptButtonVisibility

Plugins/PCG/Source/PCGEditor/Private/EditorMode/PCGEdModeToolkit.cpp, строка 365 · function

```
EVisibility FPCGEditorModeToolkit::GetAcceptButtonVisibility() const
```

AST · строки 365–368

```
367 Возвращает GetScriptableEditorMode()->GetInteractiveToolsContext()->ActiveToolHasAccept() ? EVisibility::Visible : EVisibility::Collapsed
```

<a id="sym-583566"></a>

## FPCGEditorModeToolkit::GetCancelButtonVisibility

Plugins/PCG/Source/PCGEditor/Private/EditorMode/PCGEdModeToolkit.cpp, строка 370 · function

```
EVisibility FPCGEditorModeToolkit::GetCancelButtonVisibility() const
```

AST · строки 370–373

```
372 Возвращает GetScriptableEditorMode()->GetInteractiveToolsContext()->CanCancelActiveTool() ? EVisibility::Visible : EVisibility::Collapsed
```

<a id="sym-583567"></a>

## FPCGEditorModeToolkit::OnAcceptButtonClicked

Plugins/PCG/Source/PCGEditor/Private/EditorMode/PCGEdModeToolkit.cpp, строка 375 · function

```
FReply FPCGEditorModeToolkit::OnAcceptButtonClicked() const
```

AST · строки 375–379

```
377 Вызывает GetScriptableEditorMode()->GetInteractiveToolsContext()->EndTool(EToolShutdownType::Accept)
378 Возвращает FReply::Handled()
```

<a id="sym-583568"></a>

## FPCGEditorModeToolkit::OnCancelButtonClicked

Plugins/PCG/Source/PCGEditor/Private/EditorMode/PCGEdModeToolkit.cpp, строка 381 · function

```
FReply FPCGEditorModeToolkit::OnCancelButtonClicked() const
```

AST · строки 381–385

```
383 Вызывает GetScriptableEditorMode()->GetInteractiveToolsContext()->EndTool(EToolShutdownType::Cancel)
384 Возвращает FReply::Handled()
```

<a id="sym-583569"></a>

## FPCGEditorModeToolkit::UpdatePresets

Plugins/PCG/Source/PCGEditor/Private/EditorMode/PCGEdModeToolkit.cpp, строка 387 · function

```
void FPCGEditorModeToolkit::UpdatePresets()
```

AST · строки 387–393

```
389 Если (ToolPresetSection.IsValid())
391   Вызывает ToolPresetSection->UpdatePresets()
```

<a id="sym-583570"></a>

## FPCGEditorModeToolkit::GetActivePCGToolPalette

Plugins/PCG/Source/PCGEditor/Private/EditorMode/PCGEdModeToolkit.cpp, строка 395 · function

```
TSharedPtr<FPCGToolPalette> FPCGEditorModeToolkit::GetActivePCGToolPalette() const
```

AST · строки 395–403

```
397 Если (ToolkitBuilder->ActivePalette.IsValid())
399   Возвращает StaticCastSharedPtr<FPCGToolPalette>(ToolkitBuilder->ActivePalette)
402 Возвращает nullptr
```

<a id="sym-583571"></a>

## FPCGEditorModeToolkit::RegisterToolkitCallbacks

Plugins/PCG/Source/PCGEditor/Private/EditorMode/PCGEdModeToolkit.cpp, строка 405 · function

```
void FPCGEditorModeToolkit::RegisterToolkitCallbacks()
```

AST · строки 405–415

```
408 Объявляет — UPCGEditorModeSettings* PCGEditorModeSettings = GetMutableDefault<UPCGEditorModeSettings>();
409 Вызывает PCGEditorModeSettings->OnSettingChanged().AddSP(SharedThis(this), &FPCGEditorModeToolkit::OnEditorModeSettingsChanged)
411 Вызывает GetScriptableEditorMode()->GetInteractiveToolsContext(EToolsContextScope::EdMode)->OnToolNotificationMessage.AddSP(this, &FPCGEditorModeToolkit::PostToolNotification)
412 Вызывает GetScriptableEditorMode()->GetInteractiveToolsContext(EToolsContextScope::EdMode)->OnToolWarningMessage.AddSP(this, &FPCGEditorModeToolkit::PostToolWarning)
414 Вызывает GetToolkitHost()->OnActiveViewportChanged().AddSP(this, &FPCGEditorModeToolkit::OnActiveViewportChanged)
```

<a id="sym-583572"></a>

## FPCGEditorModeToolkit::UnregisterToolkitCallbacks

Plugins/PCG/Source/PCGEditor/Private/EditorMode/PCGEdModeToolkit.cpp, строка 417 · function

```
void FPCGEditorModeToolkit::UnregisterToolkitCallbacks()
```

AST · строки 417–426

```
419 Вызывает GetToolkitHost()->OnActiveViewportChanged().RemoveAll(this)
421 Вызывает GetScriptableEditorMode()->GetInteractiveToolsContext(EToolsContextScope::EdMode)->OnToolNotificationMessage.RemoveAll(this)
422 Вызывает GetScriptableEditorMode()->GetInteractiveToolsContext(EToolsContextScope::EdMode)->OnToolWarningMessage.RemoveAll(this)
424 Объявляет — UPCGEditorModeSettings* PCGEditorModeSettings = GetMutableDefault<UPCGEditorModeSettings>();
425 Вызывает PCGEditorModeSettings->OnSettingChanged().RemoveAll(this)
```

<a id="sym-583573"></a>

## FPCGEditorModeToolkit::RegisterToolCallbacks

Plugins/PCG/Source/PCGEditor/Private/EditorMode/PCGEdModeToolkit.cpp, строка 428 · function

```
void FPCGEditorModeToolkit::RegisterToolCallbacks(UInteractiveTool * CurrentTool)
```

AST · строки 428–435

```
430 Если (CurrentTool)
432   Вызывает CurrentTool->OnPropertySetsModified.AddSP(this, &FPCGEditorModeToolkit::UpdateActiveTool)
433   Вызывает CurrentTool->OnPropertyModifiedDirectlyByTool.AddSP(this, &FPCGEditorModeToolkit::InvalidateCachedDetailPanelState)
```

<a id="sym-583574"></a>

## FPCGEditorModeToolkit::UnregisterToolCallbacks

Plugins/PCG/Source/PCGEditor/Private/EditorMode/PCGEdModeToolkit.cpp, строка 437 · function

```
void FPCGEditorModeToolkit::UnregisterToolCallbacks(UInteractiveTool * CurrentTool) const
```

AST · строки 437–444

```
439 Если (CurrentTool)
441   Вызывает CurrentTool->OnPropertySetsModified.RemoveAll(this)
442   Вызывает CurrentTool->OnPropertyModifiedDirectlyByTool.RemoveAll(this)
```

<a id="sym-583575"></a>

## FPCGEditorModeToolkit::OnEditorModeSettingsChanged

Plugins/PCG/Source/PCGEditor/Private/EditorMode/PCGEdModeToolkit.cpp, строка 446 · function

```
void FPCGEditorModeToolkit::OnEditorModeSettingsChanged(UObject * InObject,FPropertyChangedEvent & InChangedEvent)
```

AST · строки 446–453

```
449 Если (InChangedEvent.GetMemberPropertyName() == GET_MEMBER_NAME_CHECKED(UPCGEditorModeSettings, bEnableEditorMode))
451   Вызывает GetScriptableEditorMode()->GetToolManager(EToolsContextScope::EdMode)->DeactivateTool(EToolSide::Left, EToolShutdownType::Cancel)
```

<a id="sym-583576"></a>

## FPCGEditorModeToolkit::UpdateActiveTool

Plugins/PCG/Source/PCGEditor/Private/EditorMode/PCGEdModeToolkit.cpp, строка 455 · function

```
void FPCGEditorModeToolkit::UpdateActiveTool()
```

AST · строки 455–496

```
457 Объявляет — UInteractiveTool* CurrentTool = GetScriptableEditorMode()->GetToolManager(EToolsContextScope::EdMode)->GetActiveTool(EToolSide::Left);
459 Записывает в CachedActiveToolInfo значение CurrentTool->GetToolInfo()
461 Если (const UPCGEditorModeSettings* Settings = GetDefault<UPCGEditorModeSettings>())
463   Если (Settings->bHideToolButtonsDuringActiveTool)
465     Вызывает ToolkitBuilder->SetActivePaletteCommandsVisibility(EVisibility::Collapsed)
473 Объявляет — const TSharedPtr<SWidget> FocusedWidget = FSlateApplication::Get().GetKeyboardFocusedWidget();
474 Если (FocusedWidget != ModeDetailsView)
477   Объявляет — TSharedPtr<SWidget> CurrentWidget = FocusedWidget;
478   Цикл с условием — while (CurrentWidget.IsValid())
480     Если (CurrentWidget == ModeDetailsView)
483       Вызывает FSlateApplication::Get().SetKeyboardFocus(ModeDetailsView)
484       Выходит из ближайшего цикла или switch — break;
487     Записывает в CurrentWidget значение CurrentWidget->GetParentWidget()
491 Вызывает ModeDetailsView->SetObjects(CurrentTool->GetToolProperties(true))
492 Вызывает RegisterToolCallbacks(CurrentTool)
```

<a id="sym-583577"></a>

## FPCGEditorModeToolkit::InvalidateCachedDetailPanelState

Plugins/PCG/Source/PCGEditor/Private/EditorMode/PCGEdModeToolkit.cpp, строка 498 · function

```
void FPCGEditorModeToolkit::InvalidateCachedDetailPanelState(UObject * ChangedObject) const
```

Передаёт управление ModeDetailsView->InvalidateCachedState без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 498–501

```
500 Вызывает ModeDetailsView->InvalidateCachedState()
```

<a id="sym-583578"></a>

## FPCGEditorModeToolkit::RegisterPalettes

Plugins/PCG/Source/PCGEditor/Private/EditorMode/PCGEdModeToolkit.cpp, строка 503 · function

```
void FPCGEditorModeToolkit::RegisterPalettes()
```

AST · строки 503–555

```
505 Объявляет — const FPCGEditorModePaletteCommands& PaletteCommands = FPCGEditorModePaletteCommands::Get();
506 Объявляет — FPCGEditorModeToolCommands& ToolCommands = FPCGEditorModeToolCommands::Get();
508 Записывает в ToolkitSections значение MakeShared<FToolkitSections>()
509 Записывает в ToolkitSections->DetailsView значение ModeDetailsView
511 Объявляет — FToolkitBuilderArgs ToolkitBuilderArgs(GetScriptableEditorMode()->GetModeInfo().ToolbarCustomizationName);
512 Записывает в ToolkitBuilderArgs.ToolkitCommandList значение GetToolkitCommands()
513 Записывает в ToolkitBuilderArgs.ToolkitSections значение ToolkitSections
514 Записывает в ToolkitBuilderArgs.SelectedCategoryTitleVisibility значение EVisibility::Collapsed
516 Записывает в ToolkitBuilder значение MakeShared<FPCGEditorModeToolkitBuilder>(ToolkitBuilderArgs)
519 Объявляет — FString ToolIdentifier = UPCGInteractiveToolSettings_Spline::StaticGetToolTag().ToString();
520 Объявляет — TSharedPtr<FPCGToolPalette> DrawSplineToolSection = MakeShared<FPCGToolPalette>(PaletteCommands.LoadSplineContextPalette, ToolCommands.GetLineContextToolCommands());
521 Вызывает ToolkitBuilder->AddPalette(MoveTemp(DrawSplineToolSection))
525 Объявляет — FString ToolIdentifier = UPCGInteractiveToolSettings_PaintTool::StaticGetToolTag().ToString();
526 Объявляет — TSharedPtr<FPCGToolPalette> PaintToolPalette = MakeShared<FPCGToolPalette>(PaletteCommands.LoadPaintContextPalette, ToolCommands.GetPaintContextToolCommands());
527 Вызывает ToolkitBuilder->AddPalette(MoveTemp(PaintToolPalette))
531 Объявляет — FString ToolIdentifier = UPCGInteractiveToolSettings_Volume::StaticGetToolTag().ToString();
532 Объявляет — TSharedPtr<FPCGToolPalette> VolumeToolPalette = MakeShared<FPCGToolPalette>(PaletteCommands.LoadVolumeContextPalette, ToolCommands.GetVolumeContextToolCommands());
533 Вызывает ToolkitBuilder->AddPalette(MoveTemp(VolumeToolPalette))
537 Объявляет — FString ToolIdentifier = UPCGQueryTool::StaticGetToolTag().ToString();
538 Объявляет — TSharedPtr<FPCGToolPalette> QueryToolPalette = MakeShared<FPCGToolPalette>(PaletteCommands.LoadQueryContextPalette, ToolCommands.GetQueryContextToolCommands());
539 Вызывает ToolkitBuilder->AddPalette(MoveTemp(QueryToolPalette))
542 Если (PCGEdModeToolkit::CVarEnableManualEditPalette.GetValueOnAnyThread())
544   Объявляет — FString ToolIdentifier = UPCGInteractiveToolSettings_ManualEdit::StaticGetToolTag().ToString();
545   Объявляет — TSharedPtr<FPCGToolPalette> ManualEditPalette = MakeShared<FPCGToolPalette>(PaletteCommands.LoadManualContextPalette, ToolCommands.GetManualEditContextToolCommands());
546   Вызывает ToolkitBuilder->AddPalette(MoveTemp(ManualEditPalette))
549 Вызывает ToolkitBuilder->SetActivePaletteOnLoad(PaletteCommands.LoadSplineContextPalette.Get())
551 Вызывает ToolkitBuilder->UpdateWidget()
554 Записывает в ActivePaletteChangedHandle значение ToolkitBuilder->OnActivePaletteChanged.AddSP(this, &FPCGEditorModeToolkit::OnActivePaletteChanged)
```

<a id="sym-583579"></a>

## FPCGEditorModeToolkit::CreateWidgets

Plugins/PCG/Source/PCGEditor/Private/EditorMode/PCGEdModeToolkit.cpp, строка 557 · function

```
void FPCGEditorModeToolkit::CreateWidgets()
```

AST · строки 557–594

```
559 Вызывает SAssignNew(ToolkitSections->ModeWarningArea, STextBlock) .Text(FText::GetEmpty()) .AutoWrapText(true) .Font(FCoreStyle::GetDefaultFontStyle("Bold", 9)) .ColorAndOpacity(FSlateColor(FLinearColor(0.9f, 0.15f, 0.15f))) .Visibility(EVisibility::Collapsed)
566 Вызывает SAssignNew(ToolkitSections->ToolWarningArea, STextBlock) .Text(FText::GetEmpty()) .AutoWrapText(true) .Font(FCoreStyle::GetDefaultFontStyle("Bold", 9)) .ColorAndOpacity(FSlateColor(FLinearColor(0.9f, 0.15f, 0.15f)))
572 Объявляет — const TSharedPtr<SVerticalBox> ToolkitWidgetVBox = SNew(SVerticalBox);
573 Операция — ToolkitWidgetVBox->AddSlot().AutoHeight().HAlign(HAlign_Fill).Padding(5) [ ToolkitSections->ModeWarningArea->AsShared() ]
578 Записывает в ToolPresetSection значение SNew(SPCGToolPresetSection, *OwningEditorMode.Get())
579 Записывает в ToolkitSections->ToolPresetArea значение ToolPresetSection
581 Вызывает SAssignNew(AcceptToolWidget, SPCGEdModeAcceptToolOverlay) .ActiveToolDisplayName(this, &FPCGEditorModeToolkit::GetActiveToolDisplayName) .ActiveToolIcon(this, &FPCGEditorModeToolkit::GetActiveToolIcon) .AcceptButtonLabel(LOCTEXT("AcceptButtonLabel", "Accept")) .CancelButtonLabel(LOCTEXT("CancelButtonLabel", "Cancel")) .AcceptButtonTooltip(LOCTEXT("AcceptButtonTooltip", "Confirm the tool operation and apply the result.")) .CancelButtonTooltip(LOCTEXT("CancelButtonTooltip", "Cancel the current tool operation.")) .IsAcceptButtonEnabled(this, &FPCGEditorModeToolkit::IsAcceptButtonEnabled) .IsCancelButtonEnabled(this, &FPCGEditorModeToolkit::IsCancelButtonEnabled) .GetAcceptButtonVisibility(this, &FPCGEditorModeToolkit::GetAcceptButtonVisibility) .GetCancelButtonVisibility(this, &FPCGEditorModeToolkit::GetCancelButtonVisibility) .OnAcceptButtonClicked(this, &FPCGEditorModeToolkit::OnAcceptButtonClicked) .OnCancelButtonClicked(this, &FPCGEditorModeToolkit::OnCancelButtonClicked)
```

<a id="sym-583580"></a>

## FPCGEditorModeToolkit::OnActivePaletteChanged

Plugins/PCG/Source/PCGEditor/Private/EditorMode/PCGEdModeToolkit.cpp, строка 596 · function

```
void FPCGEditorModeToolkit::OnActivePaletteChanged()
```

AST · строки 596–608

```
598 Вызывает ToolkitBuilder->SetActivePaletteCommandsVisibility(EVisibility::Visible)
600 Объявляет — FName CurrentlyActivePaletteName = GetActivePCGToolPalette()->LoadToolPaletteAction->GetCommandName();
603 Если (ToolPresetSection.IsValid() && LastPaletteWithActiveTool.IsSet())
605   Объявляет — bool bPaletteChanged = !LastPaletteWithActiveTool.GetValue().IsEqual(CurrentlyActivePaletteName);
606   Вызывает ToolPresetSection->HidePresets(bPaletteChanged)
```

<a id="sym-583581"></a>

## FPCGEditorModeToolkitBuilder::FPCGEditorModeToolkitBuilder

Plugins/PCG/Source/PCGEditor/Private/EditorMode/PCGEdModeToolkit.h, строка 21 · prototype

```
FPCGEditorModeToolkitBuilder::FPCGEditorModeToolkitBuilder(FToolkitBuilderArgs & Args)
```

[Разбор связанной реализации](symbols-0584.md#sym-583541)

<a id="sym-583582"></a>

## FPCGEditorModeToolkitBuilder::UpdateContentForCategory

Plugins/PCG/Source/PCGEditor/Private/EditorMode/PCGEdModeToolkit.h, строка 24 · prototype

```
void FPCGEditorModeToolkitBuilder::UpdateContentForCategory(FName InActiveCategoryName,FText InActiveCategoryText)
```

[Разбор связанной реализации](symbols-0584.md#sym-583542)

<a id="sym-583583"></a>

## FPCGToolPalette::FPCGToolPalette

Plugins/PCG/Source/PCGEditor/Private/EditorMode/PCGEdModeToolkit.h, строка 29 · prototype

```
FPCGToolPalette::FPCGToolPalette(TSharedPtr<FUICommandInfo> InLoadToolPaletteAction,const TArray<TSharedPtr<FUICommandInfo>> & InPaletteActions)
```

[Разбор связанной реализации](symbols-0584.md#sym-583544)

<a id="sym-583584"></a>

## FPCGEditorModeToolkit::Init

Plugins/PCG/Source/PCGEditor/Private/EditorMode/PCGEdModeToolkit.h, строка 39 · prototype

```
void FPCGEditorModeToolkit::Init(const TSharedPtr<IToolkitHost> & InitToolkitHost,TWeakObjectPtr<UEdMode> OwningMode)
```

[Разбор связанной реализации](symbols-0584.md#sym-583545)

Комментарий исходника

```
~Begin FModeToolkit interface
```

<a id="sym-583585"></a>

## FPCGEditorModeToolkit::GetToolkitFName

Plugins/PCG/Source/PCGEditor/Private/EditorMode/PCGEdModeToolkit.h, строка 40 · prototype

```
FName FPCGEditorModeToolkit::GetToolkitFName() const
```

[Разбор связанной реализации](symbols-0584.md#sym-583546)

<a id="sym-583586"></a>

## FPCGEditorModeToolkit::GetBaseToolkitName

Plugins/PCG/Source/PCGEditor/Private/EditorMode/PCGEdModeToolkit.h, строка 41 · prototype

```
FText FPCGEditorModeToolkit::GetBaseToolkitName() const
```

[Разбор связанной реализации](symbols-0584.md#sym-583547)

<a id="sym-583587"></a>

## FPCGEditorModeToolkit::GetToolPaletteNames

Plugins/PCG/Source/PCGEditor/Private/EditorMode/PCGEdModeToolkit.h, строка 44 · prototype

```
void FPCGEditorModeToolkit::GetToolPaletteNames(TArray<FName> & PaletteNames) const
```

[Разбор связанной реализации](symbols-0584.md#sym-583548)

Комментарий исходника

```
Returns the PCG Editor Mode specific tabs in the mode toolbar
```

<a id="sym-583588"></a>

## FPCGEditorModeToolkit::GetToolPaletteDisplayName

Plugins/PCG/Source/PCGEditor/Private/EditorMode/PCGEdModeToolkit.h, строка 45 · prototype

```
FText FPCGEditorModeToolkit::GetToolPaletteDisplayName(FName PaletteName) const
```

[Разбор связанной реализации](symbols-0584.md#sym-583549)

<a id="sym-583589"></a>

## FPCGEditorModeToolkit::OnToolPaletteChanged

Plugins/PCG/Source/PCGEditor/Private/EditorMode/PCGEdModeToolkit.h, строка 46 · prototype

```
void FPCGEditorModeToolkit::OnToolPaletteChanged(FName PaletteName)
```

[Разбор связанной реализации](symbols-0584.md#sym-583550)

<a id="sym-583590"></a>

## FPCGEditorModeToolkit::HasIntegratedToolPalettes

Plugins/PCG/Source/PCGEditor/Private/EditorMode/PCGEdModeToolkit.h, строка 47 · function

```
bool FPCGEditorModeToolkit::HasIntegratedToolPalettes() const
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 47–47

```
47 Возвращает false
```

<a id="sym-583591"></a>

## FPCGEditorModeToolkit::BuildToolPalette

Plugins/PCG/Source/PCGEditor/Private/EditorMode/PCGEdModeToolkit.h, строка 48 · prototype

```
void FPCGEditorModeToolkit::BuildToolPalette(FName Palette,class FToolBarBuilder & ToolbarBuilder)
```

[Разбор связанной реализации](symbols-0584.md#sym-583551)

<a id="sym-583592"></a>

## FPCGEditorModeToolkit::GetActiveToolDisplayName

Plugins/PCG/Source/PCGEditor/Private/EditorMode/PCGEdModeToolkit.h, строка 50 · prototype

```
FText FPCGEditorModeToolkit::GetActiveToolDisplayName() const
```

[Разбор связанной реализации](symbols-0584.md#sym-583552)

<a id="sym-583593"></a>

## FPCGEditorModeToolkit::GetActiveToolMessage

Plugins/PCG/Source/PCGEditor/Private/EditorMode/PCGEdModeToolkit.h, строка 51 · prototype

```
FText FPCGEditorModeToolkit::GetActiveToolMessage() const
```

[Разбор связанной реализации](symbols-0584.md#sym-583553)

<a id="sym-583594"></a>

## FPCGEditorModeToolkit::OnToolStarted

Plugins/PCG/Source/PCGEditor/Private/EditorMode/PCGEdModeToolkit.h, строка 53 · prototype

```
void FPCGEditorModeToolkit::OnToolStarted(UInteractiveToolManager * Manager,UInteractiveTool * Tool)
```

[Разбор связанной реализации](symbols-0584.md#sym-583554)

<a id="sym-583595"></a>

## FPCGEditorModeToolkit::OnToolEnded

Plugins/PCG/Source/PCGEditor/Private/EditorMode/PCGEdModeToolkit.h, строка 54 · prototype

```
void FPCGEditorModeToolkit::OnToolEnded(UInteractiveToolManager * Manager,UInteractiveTool * Tool)
```

[Разбор связанной реализации](symbols-0584.md#sym-583555)

<a id="sym-583596"></a>

## FPCGEditorModeToolkit::GetInlineContent

Plugins/PCG/Source/PCGEditor/Private/EditorMode/PCGEdModeToolkit.h, строка 57 · function

```
TSharedPtr<SWidget> FPCGEditorModeToolkit::GetInlineContent() const
```

AST · строки 57–57

```
57 Возвращает ToolkitWidget
```

<a id="sym-583597"></a>

## FPCGEditorModeToolkit::PostToolNotification

Plugins/PCG/Source/PCGEditor/Private/EditorMode/PCGEdModeToolkit.h, строка 60 · prototype

```
void FPCGEditorModeToolkit::PostToolNotification(const FText & Message)
```

[Разбор связанной реализации](symbols-0584.md#sym-583556)

<a id="sym-583598"></a>

## FPCGEditorModeToolkit::ClearToolNotification

Plugins/PCG/Source/PCGEditor/Private/EditorMode/PCGEdModeToolkit.h, строка 61 · prototype

```
void FPCGEditorModeToolkit::ClearToolNotification()
```

[Разбор связанной реализации](symbols-0584.md#sym-583557)

<a id="sym-583599"></a>

## FPCGEditorModeToolkit::PostToolWarning

Plugins/PCG/Source/PCGEditor/Private/EditorMode/PCGEdModeToolkit.h, строка 63 · prototype

```
void FPCGEditorModeToolkit::PostToolWarning(const FText & Message)
```

[Разбор связанной реализации](symbols-0584.md#sym-583558)

<a id="sym-583600"></a>

## FPCGEditorModeToolkit::ClearToolWarning

Plugins/PCG/Source/PCGEditor/Private/EditorMode/PCGEdModeToolkit.h, строка 64 · prototype

```
void FPCGEditorModeToolkit::ClearToolWarning()
```

[Разбор связанной реализации](symbols-0584.md#sym-583559)

<a id="sym-583601"></a>

## FPCGEditorModeToolkit::ShowModeWarnings

Plugins/PCG/Source/PCGEditor/Private/EditorMode/PCGEdModeToolkit.h, строка 66 · prototype

```
void FPCGEditorModeToolkit::ShowModeWarnings()
```

[Разбор связанной реализации](symbols-0584.md#sym-583560)

<a id="sym-583602"></a>

## FPCGEditorModeToolkit::OnActiveViewportChanged

Plugins/PCG/Source/PCGEditor/Private/EditorMode/PCGEdModeToolkit.h, строка 69 · prototype

```
void FPCGEditorModeToolkit::OnActiveViewportChanged(TSharedPtr<IAssetViewport>,TSharedPtr<IAssetViewport>) const
```

[Разбор связанной реализации](symbols-0584.md#sym-583561)

Комментарий исходника

```
* UI Events **
```

<a id="sym-583603"></a>

## FPCGEditorModeToolkit::GetActiveToolIcon

Plugins/PCG/Source/PCGEditor/Private/EditorMode/PCGEdModeToolkit.h, строка 72 · prototype

```
const FSlateBrush * FPCGEditorModeToolkit::GetActiveToolIcon() const
```

[Разбор связанной реализации](symbols-0584.md#sym-583562)

Комментарий исходника

```
* Accept/Cancel Window **
```

<a id="sym-583604"></a>

## FPCGEditorModeToolkit::IsAcceptButtonEnabled

Plugins/PCG/Source/PCGEditor/Private/EditorMode/PCGEdModeToolkit.h, строка 73 · prototype

```
bool FPCGEditorModeToolkit::IsAcceptButtonEnabled() const
```

[Разбор связанной реализации](symbols-0584.md#sym-583563)

<a id="sym-583605"></a>

## FPCGEditorModeToolkit::IsCancelButtonEnabled

Plugins/PCG/Source/PCGEditor/Private/EditorMode/PCGEdModeToolkit.h, строка 74 · prototype

```
bool FPCGEditorModeToolkit::IsCancelButtonEnabled() const
```

[Разбор связанной реализации](symbols-0584.md#sym-583564)

<a id="sym-583606"></a>

## FPCGEditorModeToolkit::GetAcceptButtonVisibility

Plugins/PCG/Source/PCGEditor/Private/EditorMode/PCGEdModeToolkit.h, строка 75 · prototype

```
EVisibility FPCGEditorModeToolkit::GetAcceptButtonVisibility() const
```

[Разбор связанной реализации](symbols-0584.md#sym-583565)

<a id="sym-583607"></a>

## FPCGEditorModeToolkit::GetCancelButtonVisibility

Plugins/PCG/Source/PCGEditor/Private/EditorMode/PCGEdModeToolkit.h, строка 76 · prototype

```
EVisibility FPCGEditorModeToolkit::GetCancelButtonVisibility() const
```

[Разбор связанной реализации](symbols-0584.md#sym-583566)

<a id="sym-583608"></a>

## FPCGEditorModeToolkit::OnAcceptButtonClicked

Plugins/PCG/Source/PCGEditor/Private/EditorMode/PCGEdModeToolkit.h, строка 77 · prototype

```
FReply FPCGEditorModeToolkit::OnAcceptButtonClicked() const
```

[Разбор связанной реализации](symbols-0584.md#sym-583567)

<a id="sym-583609"></a>

## FPCGEditorModeToolkit::OnCancelButtonClicked

Plugins/PCG/Source/PCGEditor/Private/EditorMode/PCGEdModeToolkit.h, строка 78 · prototype

```
FReply FPCGEditorModeToolkit::OnCancelButtonClicked() const
```

[Разбор связанной реализации](symbols-0584.md#sym-583568)

<a id="sym-583610"></a>

## FPCGEditorModeToolkit::UpdatePresets

Plugins/PCG/Source/PCGEditor/Private/EditorMode/PCGEdModeToolkit.h, строка 80 · prototype

```
void FPCGEditorModeToolkit::UpdatePresets()
```

[Разбор связанной реализации](symbols-0584.md#sym-583569)

<a id="sym-583611"></a>

## FPCGEditorModeToolkit::GetActivePCGToolPalette

Plugins/PCG/Source/PCGEditor/Private/EditorMode/PCGEdModeToolkit.h, строка 82 · prototype

```
TSharedPtr<FPCGToolPalette> FPCGEditorModeToolkit::GetActivePCGToolPalette() const
```

[Разбор связанной реализации](symbols-0584.md#sym-583570)

<a id="sym-583612"></a>

## FPCGEditorModeToolkit::RegisterToolkitCallbacks

Plugins/PCG/Source/PCGEditor/Private/EditorMode/PCGEdModeToolkit.h, строка 84 · prototype

```
void FPCGEditorModeToolkit::RegisterToolkitCallbacks()
```

[Разбор связанной реализации](symbols-0584.md#sym-583571)

<a id="sym-583613"></a>

## FPCGEditorModeToolkit::UnregisterToolkitCallbacks

Plugins/PCG/Source/PCGEditor/Private/EditorMode/PCGEdModeToolkit.h, строка 85 · prototype

```
void FPCGEditorModeToolkit::UnregisterToolkitCallbacks()
```

[Разбор связанной реализации](symbols-0584.md#sym-583572)

<a id="sym-583614"></a>

## FPCGEditorModeToolkit::RegisterToolCallbacks

Plugins/PCG/Source/PCGEditor/Private/EditorMode/PCGEdModeToolkit.h, строка 87 · prototype

```
void FPCGEditorModeToolkit::RegisterToolCallbacks(UInteractiveTool * CurrentTool)
```

[Разбор связанной реализации](symbols-0584.md#sym-583573)

<a id="sym-583615"></a>

## FPCGEditorModeToolkit::UnregisterToolCallbacks

Plugins/PCG/Source/PCGEditor/Private/EditorMode/PCGEdModeToolkit.h, строка 88 · prototype

```
void FPCGEditorModeToolkit::UnregisterToolCallbacks(UInteractiveTool * CurrentTool) const
```

[Разбор связанной реализации](symbols-0584.md#sym-583574)

<a id="sym-583616"></a>

## FPCGEditorModeToolkit::OnEditorModeSettingsChanged

Plugins/PCG/Source/PCGEditor/Private/EditorMode/PCGEdModeToolkit.h, строка 90 · prototype

```
void FPCGEditorModeToolkit::OnEditorModeSettingsChanged(UObject * InObject,FPropertyChangedEvent & InChangedEvent)
```

[Разбор связанной реализации](symbols-0584.md#sym-583575)

<a id="sym-583617"></a>

## FPCGEditorModeToolkit::UpdateActiveTool

Plugins/PCG/Source/PCGEditor/Private/EditorMode/PCGEdModeToolkit.h, строка 92 · prototype

```
void FPCGEditorModeToolkit::UpdateActiveTool()
```

[Разбор связанной реализации](symbols-0584.md#sym-583576)

<a id="sym-583618"></a>

## FPCGEditorModeToolkit::InvalidateCachedDetailPanelState

Plugins/PCG/Source/PCGEditor/Private/EditorMode/PCGEdModeToolkit.h, строка 93 · prototype

```
void FPCGEditorModeToolkit::InvalidateCachedDetailPanelState(UObject * ChangedObject) const
```

[Разбор связанной реализации](symbols-0584.md#sym-583577)

<a id="sym-583619"></a>

## FPCGEditorModeToolkit::RegisterPalettes

Plugins/PCG/Source/PCGEditor/Private/EditorMode/PCGEdModeToolkit.h, строка 96 · prototype

```
void FPCGEditorModeToolkit::RegisterPalettes()
```

[Разбор связанной реализации](symbols-0584.md#sym-583578)

Комментарий исходника

```
A utility function to register the tool palettes with the ToolkitBuilder.
```

<a id="sym-583620"></a>

## FPCGEditorModeToolkit::CreateWidgets

Plugins/PCG/Source/PCGEditor/Private/EditorMode/PCGEdModeToolkit.h, строка 98 · prototype

```
void FPCGEditorModeToolkit::CreateWidgets()
```

[Разбор связанной реализации](symbols-0584.md#sym-583579)

Комментарий исходника

```
A utility function to create additional widgets for the Toolkit.
```

<a id="sym-583621"></a>

## FPCGEditorModeToolkit::OnActivePaletteChanged

Plugins/PCG/Source/PCGEditor/Private/EditorMode/PCGEdModeToolkit.h, строка 100 · prototype

```
void FPCGEditorModeToolkit::OnActivePaletteChanged()
```

[Разбор связанной реализации](symbols-0584.md#sym-583580)

<a id="sym-583622"></a>

## UE::PCG::EditorMode::Gizmos::GetDefaultVolumeBrushMaterial

Plugins/PCG/Source/PCGEditor/Private/EditorMode/Tools/Gizmos/PCGGizmos.cpp, строка 18 · function

```
UMaterialInstanceDynamic * UE::PCG::EditorMode::Gizmos::GetDefaultVolumeBrushMaterial(UInteractiveToolManager * ToolManager)
```

AST · строки 18–27

```
20 Если (UMaterial* Material = LoadObject<UMaterial>(nullptr, TEXT("/PCG/Materials/BrushIndicatorMaterial")))
22   Объявляет — UMaterialInstanceDynamic* MaterialInstance = UMaterialInstanceDynamic::Create(Material, ToolManager);
23   Возвращает MaterialInstance
26 Возвращает nullptr
```

<a id="sym-583623"></a>

## UVolumetricBoxBrushStampIndicatorBuilder::BuildGizmo

Plugins/PCG/Source/PCGEditor/Private/EditorMode/Tools/Gizmos/PCGGizmos.cpp, строка 31 · function

```
UInteractiveGizmo * UVolumetricBoxBrushStampIndicatorBuilder::BuildGizmo(const FToolBuilderState & SceneState) const
```

AST · строки 31–34

```
33 Возвращает NewObject<UPCGVolumetricBrushStampIndicator>(SceneState.GizmoManager)
```

<a id="sym-583624"></a>

## UPCGVolumetricBrushStampIndicator::Setup

Plugins/PCG/Source/PCGEditor/Private/EditorMode/Tools/Gizmos/PCGGizmos.cpp, строка 36 · function

```
void UPCGVolumetricBrushStampIndicator::Setup()
```

AST · строки 36–40

```
38 Записывает в bDrawIndicatorLines значение true
39 Записывает в bDrawRadiusCircle значение true
```

<a id="sym-583625"></a>

## UPCGVolumetricBrushStampIndicator::Render

Plugins/PCG/Source/PCGEditor/Private/EditorMode/Tools/Gizmos/PCGGizmos.cpp, строка 42 · function

```
void UPCGVolumetricBrushStampIndicator::Render(IToolsContextRenderAPI * RenderAPI)
```

AST · строки 42–99

```
44 Если (bVisible == false)
46   Завершает вызов без значения
49 Если (BrushMode == EPCGBrushMode::Sphere)
51   Вызывает Super::Render(RenderAPI)
53 Иначе
53   Если (BrushMode == EPCGBrushMode::Box)
55     Если (bDrawIndicatorLines)
57       Объявляет — FToolDataVisualizer Draw;
58       Вызывает Draw.SetTransform(GetPreviewMesh()->GetTransform())
59       Вызывает Draw.BeginFrame(RenderAPI)
61       Если (bDrawSecondaryLines)
63         Объявляет — const bool bCirclesCoincident = bDrawRadiusCircle && FMath::IsNearlyEqual(BrushFalloff, 1.0f);
64         Если (!bCirclesCoincident)
68           Вызывает Draw.DrawSquare(FVector::ZeroVector, FVector(2 * BrushFalloff, 0, 0), FVector(0, 2 * BrushFalloff, 0), LineColor, LineThickness, bDepthTested)
72       Если (bDrawExtents)
74         Вызывает Draw.DrawSquare(FVector::ZeroVector, FVector(2, 0, 0), FVector(0, 2, 0), LineColor, LineThickness, bDepthTested)
77       Вызывает Draw.EndFrame()
81 Если (bDrawDirections)
83   Объявляет — FToolDataVisualizer Draw;
85   Объявляет — FTransform Transform = GetPreviewMesh()->GetTransform();
86   Вызывает Draw.SetTransform(Transform)
88   Вызывает Draw.BeginFrame(RenderAPI)
91   Объявляет — FVector DirectionUp = FVector(0, 0, 1);
92   Объявляет — FVector DirectionForward = FVector(1, 0, 0);
94   Вызывает Draw.DrawDirectionalArrow(FVector::ZeroVector, DirectionUp, DirectionUp, FLinearColor::Blue, 10.f, 2.f)
95   Вызывает Draw.DrawDirectionalArrow(FVector::ZeroVector, DirectionForward, DirectionForward, FLinearColor::Red, 10.f, 2.f)
97   Вызывает Draw.EndFrame()
```

<a id="sym-583626"></a>

## UPCGVolumetricBrushStampIndicator::Shutdown

Plugins/PCG/Source/PCGEditor/Private/EditorMode/Tools/Gizmos/PCGGizmos.cpp, строка 101 · function

```
void UPCGVolumetricBrushStampIndicator::Shutdown()
```

AST · строки 101–109

```
103 Если (PreviewMesh)
105   Вызывает PreviewMesh->Disconnect()
108 Записывает в PreviewMesh значение nullptr
```

<a id="sym-583627"></a>

## UPCGVolumetricBrushStampIndicator::SetVolumetricBrushVisible

Plugins/PCG/Source/PCGEditor/Private/EditorMode/Tools/Gizmos/PCGGizmos.cpp, строка 111 · function

```
void UPCGVolumetricBrushStampIndicator::SetVolumetricBrushVisible(bool bInVisible)
```

AST · строки 111–117

```
113 Если (PreviewMesh)
115   Вызывает PreviewMesh->SetVisible(bInVisible)
```

<a id="sym-583628"></a>

## UPCGVolumetricBrushStampIndicator::IsVolumetricBrushVisible

Plugins/PCG/Source/PCGEditor/Private/EditorMode/Tools/Gizmos/PCGGizmos.cpp, строка 119 · function

```
bool UPCGVolumetricBrushStampIndicator::IsVolumetricBrushVisible() const
```

AST · строки 119–127

```
121 Если (PreviewMesh)
123   Возвращает PreviewMesh->IsVisible()
126 Возвращает false
```

<a id="sym-583629"></a>

## UPCGVolumetricBrushStampIndicator::MakeBrushIndicatorMesh

Plugins/PCG/Source/PCGEditor/Private/EditorMode/Tools/Gizmos/PCGGizmos.cpp, строка 129 · function

```
void UPCGVolumetricBrushStampIndicator::MakeBrushIndicatorMesh(UInteractiveTool * ParentTool,UWorld * World)
```

AST · строки 129–155

```
131 Если (ensure(ParentTool))
133   Записывает в PreviewMesh значение NewObject<UPreviewMesh>(ParentTool)
134   Если (PreviewMesh)
136     Вызывает PreviewMesh->CreateInWorld(World, FTransform::Identity)
138     Вызывает GenerateMesh(BrushMode)
140     Если (UMaterialInstanceDynamic* BrushIndicatorMaterial = UE::PCG::EditorMode::Gizmos::GetDefaultVolumeBrushMaterial(ParentTool->GetToolManager()))
142       Вызывает PreviewMesh->SetMaterial(BrushIndicatorMaterial)
146     Если (UDynamicMeshComponent* DynamicComponent = Cast<UDynamicMeshComponent>(PreviewMesh->GetRootComponent()))
148       Вызывает DynamicComponent->SetEnableRaytracing(false)
149       Вызывает PreviewMesh->SetShadowsEnabled(false)
152     Записывает в AttachedComponent значение PreviewMesh->GetRootComponent()
```

<a id="sym-583630"></a>

## UPCGVolumetricBrushStampIndicator::GetPreviewMesh

Plugins/PCG/Source/PCGEditor/Private/EditorMode/Tools/Gizmos/PCGGizmos.cpp, строка 157 · function

```
UPreviewMesh * UPCGVolumetricBrushStampIndicator::GetPreviewMesh() const
```

AST · строки 157–165

```
159 Если (PreviewMesh)
161   Возвращает PreviewMesh
164 Возвращает nullptr
```

<a id="sym-583631"></a>

## UPCGVolumetricBrushStampIndicator::AddYawRotation

Plugins/PCG/Source/PCGEditor/Private/EditorMode/Tools/Gizmos/PCGGizmos.cpp, строка 167 · function

```
void UPCGVolumetricBrushStampIndicator::AddYawRotation(float AddYawRotation)
```

AST · строки 167–174

```
169 Если (PreviewMesh)
171   Объявляет — FRotator AdditionalRotator(0.f, AddYawRotation, 0.f);
172   Вызывает PreviewMesh->GetActor()->AddActorLocalRotation(AdditionalRotator)
```

<a id="sym-583632"></a>

## UPCGVolumetricBrushStampIndicator::SetBrushMode

Plugins/PCG/Source/PCGEditor/Private/EditorMode/Tools/Gizmos/PCGGizmos.cpp, строка 176 · function

```
void UPCGVolumetricBrushStampIndicator::SetBrushMode(EPCGBrushMode InBrushMode)
```

AST · строки 176–186

```
178 Если (BrushMode == InBrushMode)
180   Завершает вызов без значения
183 Записывает в BrushMode значение InBrushMode
185 Вызывает GenerateMesh(BrushMode)
```

<a id="sym-583633"></a>

## UPCGVolumetricBrushStampIndicator::GenerateMesh

Plugins/PCG/Source/PCGEditor/Private/EditorMode/Tools/Gizmos/PCGGizmos.cpp, строка 188 · function

```
void UPCGVolumetricBrushStampIndicator::GenerateMesh(EPCGBrushMode InBrushMode)
```

AST · строки 188–216

```
190 Если (PreviewMesh == nullptr)
192   Завершает вызов без значения
195 Объявляет — FDynamicMesh3 Mesh;
197 Если ( BrushMode == EPCGBrushMode::Sphere)
199   Объявляет — UE::Geometry::FSphereGenerator SphereGenerator;
200   Записывает в SphereGenerator.NumPhi значение SphereGenerator.NumTheta = 32
201   Вызывает SphereGenerator.Generate()
202   Записывает в Mesh значение FDynamicMesh3(&SphereGenerator)
204 Иначе
204   Если (BrushMode == EPCGBrushMode::Box)
206     Объявляет — UE::Geometry::FMinimalBoxMeshGenerator BoxGenerator;
207     Записывает в BoxGenerator.Box значение UE::Geometry::FOrientedBox3d(FVector3d::Zero(), FVector3d::One())
208     Вызывает BoxGenerator.Generate()
209     Записывает в Mesh значение FDynamicMesh3(&BoxGenerator)
212 Если (Mesh.CheckValidity(FDynamicMesh3::FValidityOptions(), UE::Geometry::EValidityCheckFailMode::ReturnOnly))
214   Вызывает PreviewMesh->UpdatePreview(&Mesh)
```

<a id="sym-583634"></a>

## UE::PCG::EditorMode::Gizmos::GetDefaultVolumeBrushMaterial

Plugins/PCG/Source/PCGEditor/Private/EditorMode/Tools/Gizmos/PCGGizmos.h, строка 20 · prototype

```
UMaterialInstanceDynamic * UE::PCG::EditorMode::Gizmos::GetDefaultVolumeBrushMaterial(UInteractiveToolManager * ToolManager)
```

[Разбор связанной реализации](symbols-0584.md#sym-583622)

<a id="sym-583635"></a>

## UVolumetricBoxBrushStampIndicatorBuilder::BuildGizmo

Plugins/PCG/Source/PCGEditor/Private/EditorMode/Tools/Gizmos/PCGGizmos.h, строка 35 · prototype

```
UInteractiveGizmo * UVolumetricBoxBrushStampIndicatorBuilder::BuildGizmo(const FToolBuilderState & SceneState) const
```

[Разбор связанной реализации](symbols-0584.md#sym-583623)

<a id="sym-583636"></a>

## UPCGVolumetricBrushStampIndicator::Setup

Plugins/PCG/Source/PCGEditor/Private/EditorMode/Tools/Gizmos/PCGGizmos.h, строка 44 · prototype

```
void UPCGVolumetricBrushStampIndicator::Setup()
```

[Разбор связанной реализации](symbols-0584.md#sym-583624)

<a id="sym-583637"></a>

## UPCGVolumetricBrushStampIndicator::Render

Plugins/PCG/Source/PCGEditor/Private/EditorMode/Tools/Gizmos/PCGGizmos.h, строка 45 · prototype

```
void UPCGVolumetricBrushStampIndicator::Render(IToolsContextRenderAPI * RenderAPI)
```

[Разбор связанной реализации](symbols-0584.md#sym-583625)

<a id="sym-583638"></a>

## UPCGVolumetricBrushStampIndicator::Shutdown

Plugins/PCG/Source/PCGEditor/Private/EditorMode/Tools/Gizmos/PCGGizmos.h, строка 46 · prototype

```
void UPCGVolumetricBrushStampIndicator::Shutdown()
```

[Разбор связанной реализации](symbols-0584.md#sym-583626)

<a id="sym-583639"></a>

## UPCGVolumetricBrushStampIndicator::SetVolumetricBrushVisible

Plugins/PCG/Source/PCGEditor/Private/EditorMode/Tools/Gizmos/PCGGizmos.h, строка 48 · prototype

```
void UPCGVolumetricBrushStampIndicator::SetVolumetricBrushVisible(bool bInVisible)
```

[Разбор связанной реализации](symbols-0584.md#sym-583627)

<a id="sym-583640"></a>

## UPCGVolumetricBrushStampIndicator::IsVolumetricBrushVisible

Plugins/PCG/Source/PCGEditor/Private/EditorMode/Tools/Gizmos/PCGGizmos.h, строка 50 · prototype

```
bool UPCGVolumetricBrushStampIndicator::IsVolumetricBrushVisible() const
```

[Разбор связанной реализации](symbols-0584.md#sym-583628)

<a id="sym-583641"></a>

## UPCGVolumetricBrushStampIndicator::MakeBrushIndicatorMesh

Plugins/PCG/Source/PCGEditor/Private/EditorMode/Tools/Gizmos/PCGGizmos.h, строка 52 · prototype

```
void UPCGVolumetricBrushStampIndicator::MakeBrushIndicatorMesh(UInteractiveTool * ParentTool,UWorld * World)
```

[Разбор связанной реализации](symbols-0584.md#sym-583629)

<a id="sym-583642"></a>

## UPCGVolumetricBrushStampIndicator::GetPreviewMesh

Plugins/PCG/Source/PCGEditor/Private/EditorMode/Tools/Gizmos/PCGGizmos.h, строка 54 · prototype

```
UPreviewMesh * UPCGVolumetricBrushStampIndicator::GetPreviewMesh() const
```

[Разбор связанной реализации](symbols-0584.md#sym-583630)

<a id="sym-583643"></a>

## UPCGVolumetricBrushStampIndicator::AddYawRotation

Plugins/PCG/Source/PCGEditor/Private/EditorMode/Tools/Gizmos/PCGGizmos.h, строка 56 · prototype

```
void UPCGVolumetricBrushStampIndicator::AddYawRotation(float AddYawRotation)
```

[Разбор связанной реализации](symbols-0584.md#sym-583631)

<a id="sym-583644"></a>

## UPCGVolumetricBrushStampIndicator::SetBrushMode

Plugins/PCG/Source/PCGEditor/Private/EditorMode/Tools/Gizmos/PCGGizmos.h, строка 58 · prototype

```
void UPCGVolumetricBrushStampIndicator::SetBrushMode(EPCGBrushMode InBrushMode)
```

[Разбор связанной реализации](symbols-0584.md#sym-583632)

<a id="sym-583645"></a>

## UPCGVolumetricBrushStampIndicator::GenerateMesh

Plugins/PCG/Source/PCGEditor/Private/EditorMode/Tools/Gizmos/PCGGizmos.h, строка 60 · prototype

```
void UPCGVolumetricBrushStampIndicator::GenerateMesh(EPCGBrushMode InBrushMode)
```

[Разбор связанной реализации](symbols-0584.md#sym-583633)

<a id="sym-583646"></a>

## UE::PCG::EditorMode::Actor::Spawn

Plugins/PCG/Source/PCGEditor/Private/EditorMode/Tools/Helpers/PCGEdModeActorHelpers.cpp, строка 18 · function

```
AActor * UE::PCG::EditorMode::Actor::Spawn(UWorld * World,const FName ActorName,const FTransform & Transform)
```

AST · строки 18–33

```
20 Если (!ensure(World && !ActorName.IsNone()))
22   Возвращает nullptr
25 Объявляет — FActorSpawnParameters SpawnParams;
26 Записывает в SpawnParams.Name значение ActorName
27 Записывает в SpawnParams.NameMode значение FActorSpawnParameters::ESpawnActorNameMode::Requested
29 Объявляет — UPCGActorHelpers::FSpawnDefaultActorParams SpawnDefaultActorParams(World, AActor::StaticClass(), Transform, SpawnParams);
30 Записывает в SpawnDefaultActorParams.bForceStaticMobility значение false
32 Возвращает UPCGActorHelpers::SpawnDefaultActor(SpawnDefaultActorParams)
```

<a id="sym-583647"></a>

## UE::PCG::EditorMode::Actor::SpawnWorking

Plugins/PCG/Source/PCGEditor/Private/EditorMode/Tools/Helpers/PCGEdModeActorHelpers.cpp, строка 35 · function

```
AActor * UE::PCG::EditorMode::Actor::SpawnWorking(UWorld * World,const FTransform & Transform,TSubclassOf<AActor> ActorClass)
```

AST · строки 35–46

```
37 Объявляет — FActorSpawnParameters SpawnParams;
38 Записывает в SpawnParams.Name значение DefaultWorkingActorName
39 Записывает в SpawnParams.NameMode значение FActorSpawnParameters::ESpawnActorNameMode::Requested
41 Записывает в SpawnParams.ObjectFlags значение RF_Transient | RF_Transactional
43 Объявляет — UPCGActorHelpers::FSpawnDefaultActorParams SpawnDefaultActorParams(World, ActorClass, Transform, SpawnParams);
45 Возвращает UPCGActorHelpers::SpawnDefaultActor(SpawnDefaultActorParams)
```

<a id="sym-583648"></a>

## UE::PCG::EditorMode::PCGComponent::Find

Plugins/PCG/Source/PCGEditor/Private/EditorMode/Tools/Helpers/PCGEdModeActorHelpers.cpp, строка 51 · function

```
UPCGComponent * UE::PCG::EditorMode::PCGComponent::Find(const AActor * Owner,const FName ToolTag)
```

AST · строки 51–92

```
53 Если (!Owner)
55   Возвращает nullptr
58 Объявляет — TArray<UPCGComponent*, TInlineAllocator<8>> Components;
59 Вызывает Owner->GetComponents<UPCGComponent>(Components)
65 Объявляет — UPCGComponent* TentativeComponent = nullptr;
66 Объявляет — UPCGComponent* FallbackComponent = nullptr;
68 Перебор — for (UPCGComponent* Component : Components)
70   Если (Component)
72     Объявляет — const bool bComponentHasToolTag = Component->ComponentHasTag(Tags::ToolGeneratedTag);
73     Объявляет — const bool bComponentHasCompatibleGraph = Component->GetGraph() && Component->GetGraph()->ToolData.CompatibleToolTags.Contains(ToolTag);
74     Объявляет — const bool bComponentHasNoGraph = !Component->GetGraph();
76     Если (bComponentHasToolTag && bComponentHasCompatibleGraph)
78       Возвращает Component
80     Иначе
80       Если (bComponentHasCompatibleGraph && !TentativeComponent)
82         Записывает в TentativeComponent значение Component
84       Иначе
84         Если (bComponentHasNoGraph && !FallbackComponent)
86           Записывает в FallbackComponent значение Component
91 Возвращает TentativeComponent ? TentativeComponent : FallbackComponent
```

<a id="sym-583649"></a>

## UE::PCG::EditorMode::PCGComponent::Create

Plugins/PCG/Source/PCGEditor/Private/EditorMode/Tools/Helpers/PCGEdModeActorHelpers.cpp, строка 94 · function

```
UPCGComponent * UE::PCG::EditorMode::PCGComponent::Create(AActor * Owner,const FName ComponentName)
```

AST · строки 94–106

```
96 Если (!ensure(Owner && !ComponentName.IsNone()))
98   Возвращает nullptr
101 Объявляет — UPCGComponent* PCGComponent = NewObject<UPCGComponent>(Owner, MakeUniqueObjectName(Owner, UPCGComponent::StaticClass(), ComponentName));
102 Вызывает PCGComponent->ComponentTags.Add(Tags::ToolGeneratedTag)
103 Вызывает PCGComponent->RegisterComponent()
104 Вызывает Owner->AddInstanceComponent(PCGComponent)
105 Возвращает PCGComponent
```

<a id="sym-583650"></a>

## UE::PCG::EditorMode::PCGComponent::CreateWorking

Plugins/PCG/Source/PCGEditor/Private/EditorMode/Tools/Helpers/PCGEdModeActorHelpers.cpp, строка 108 · function

```
UPCGComponent * UE::PCG::EditorMode::PCGComponent::CreateWorking(AActor * Owner)
```

Возвращает результат Create с аргументами Owner, Actor::DefaultWorkingActorName. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 108–111

```
110 Возвращает Create(Owner, Actor::DefaultWorkingActorName)
```

<a id="sym-583651"></a>

## UE::PCG::EditorMode::Actor::Spawn

Plugins/PCG/Source/PCGEditor/Private/EditorMode/Tools/Helpers/PCGEdModeActorHelpers.h, строка 17 · prototype

```
AActor * UE::PCG::EditorMode::Actor::Spawn(const UPCGActorHelpers::FSpawnDefaultActorParams & SpawnParams)
```

Комментарий исходника

```
Spawn an actor for the toolkit with spawn parameters.
```

<a id="sym-583652"></a>

## UE::PCG::EditorMode::Actor::Spawn

Plugins/PCG/Source/PCGEditor/Private/EditorMode/Tools/Helpers/PCGEdModeActorHelpers.h, строка 19 · prototype

```
AActor * UE::PCG::EditorMode::Actor::Spawn(UWorld * World,FName ActorName,const FTransform & Transform=FTransform::Identity)
```

[Разбор связанной реализации](symbols-0584.md#sym-583646)

Комментарий исходника

```
Spawn an actor for the toolkit with explicit parameters.
```

<a id="sym-583653"></a>

## UE::PCG::EditorMode::Actor::SpawnWorking

Plugins/PCG/Source/PCGEditor/Private/EditorMode/Tools/Helpers/PCGEdModeActorHelpers.h, строка 21 · prototype

```
AActor * UE::PCG::EditorMode::Actor::SpawnWorking(UWorld * World,const FTransform & Transform=FTransform::Identity,TSubclassOf<AActor> ActorClass=AActor::StaticClass ())
```

[Разбор связанной реализации](symbols-0584.md#sym-583647)

Комментарий исходника

```
Helper to spawn a temporary working actor for a tool.
```

<a id="sym-583654"></a>

## UE::PCG::EditorMode::PCGComponent::Find

Plugins/PCG/Source/PCGEditor/Private/EditorMode/Tools/Helpers/PCGEdModeActorHelpers.h, строка 27 · prototype

```
UPCGComponent * UE::PCG::EditorMode::PCGComponent::Find(const AActor * Owner,const FName ToolTag)
```

[Разбор связанной реализации](symbols-0584.md#sym-583648)

Комментарий исходника

```
Find a PCG Component on an actor if it exists.
```

<a id="sym-583655"></a>

## UE::PCG::EditorMode::PCGComponent::Create

Plugins/PCG/Source/PCGEditor/Private/EditorMode/Tools/Helpers/PCGEdModeActorHelpers.h, строка 29 · prototype

```
UPCGComponent * UE::PCG::EditorMode::PCGComponent::Create(AActor * Owner,FName ComponentName)
```

[Разбор связанной реализации](symbols-0584.md#sym-583649)

Комментарий исходника

```
Spawn a PCG Component on an actor.
```

<a id="sym-583656"></a>

## UE::PCG::EditorMode::PCGComponent::CreateWorking

Plugins/PCG/Source/PCGEditor/Private/EditorMode/Tools/Helpers/PCGEdModeActorHelpers.h, строка 31 · prototype

```
UPCGComponent * UE::PCG::EditorMode::PCGComponent::CreateWorking(AActor * Owner)
```

[Разбор связанной реализации](symbols-0584.md#sym-583650)

Комментарий исходника

```
Helper to spawn a temporary working PCG component for a tool.
```

<a id="sym-583657"></a>

## UE::PCG::EditorMode::Utility::GetGraphToolsWithToolTag

Plugins/PCG/Source/PCGEditor/Private/EditorMode/Tools/Helpers/PCGEdModeEditorUtilities.cpp, строка 20 · function

```
TArray<UE::PCG::EditorMode::Utility::FPCGGraphToolEditorData> UE::PCG::EditorMode::Utility::GetGraphToolsWithToolTag(FName ToolTag)
```

Границы Ctags · строки 20–47

```
22 Объявляет — TArray<FPCGGraphToolEditorData> Result;
24 Объявляет — TArray<TSharedPtr<FUICommandInfo>> GraphAssetCommands;
25 Объявляет — FAssetRegistryModule& AssetRegistryModule = FModuleManager::Get().LoadModuleChecked<FAssetRegistryModule>("AssetRegistry");
27 Объявляет — FARFilter Filter;
28 Вызывает Filter.ClassPaths.Add(UPCGGraphInterface::StaticClass()->GetClassPathName())
29 Записывает в Filter.bRecursiveClasses значение true
31 Объявляет — TArray<FAssetData> GraphAssets;
32 Вызывает AssetRegistryModule.Get().GetAssets(Filter, GraphAssets)
34 Цикл — for(auto It = GraphAssets.CreateIterator(); It; ++It)
36   Если (DoesPCGGraphInterfaceHaveToolTag(ToolTag, *It))
38     Объявляет — TOptional<FPCGGraphToolData> GraphToolData = GetGraphToolDataFromPCGGraphInterface(*It);
39     Объявляет — FPCGGraphToolEditorData GraphToolEditorData;
40     Записывает в GraphToolEditorData.AssetData значение (*It)
41     Записывает в GraphToolEditorData.GraphToolData значение GraphToolData.Get(FPCGGraphToolData())
42     Вызывает Result.Add(GraphToolEditorData)
46 Возвращает Result
```

<a id="sym-583658"></a>

## UE::PCG::EditorMode::Utility::DoesPCGGraphInterfaceHaveToolTag

Plugins/PCG/Source/PCGEditor/Private/EditorMode/Tools/Helpers/PCGEdModeEditorUtilities.cpp, строка 49 · function

```
bool UE::PCG::EditorMode::Utility::DoesPCGGraphInterfaceHaveToolTag(FName ToolTag,const FAssetData & AssetData)
```

Границы Ctags · строки 49–64

```
51 Если ( ToolTag.IsNone() || !AssetData.IsValid() || !AssetData.GetClass()->IsChildOf(UPCGGraphInterface::StaticClass()))
53   Возвращает false
56 Объявляет — TOptional<FPCGGraphToolData> GraphToolData = GetGraphToolDataFromPCGGraphInterface(AssetData);
58 Если (GraphToolData.IsSet())
60   Возвращает GraphToolData->CompatibleToolTags.Contains(ToolTag)
63 Возвращает false
```

<a id="sym-583659"></a>

## UE::PCG::EditorMode::Utility::IsPCGGraphInterfaceCompatibleWithActor

Plugins/PCG/Source/PCGEditor/Private/EditorMode/Tools/Helpers/PCGEdModeEditorUtilities.cpp, строка 66 · function

```
bool UE::PCG::EditorMode::Utility::IsPCGGraphInterfaceCompatibleWithActor(AActor * Actor,const FAssetData & AssetData)
```

Границы Ctags · строки 66–86

```
68 Если (!ensure(Actor))
70   Возвращает false
73 Если (!AssetData.IsValid() || !AssetData.GetClass()->IsChildOf(UPCGGraphInterface::StaticClass()))
75   Возвращает false
78 Объявляет — TOptional<FPCGGraphToolData> GraphToolData = GetGraphToolDataFromPCGGraphInterface(AssetData);
80 Если (GraphToolData.IsSet())
82   Возвращает Actor->IsA(GraphToolData->InitialActorClassToSpawn)
85 Возвращает false
```

<a id="sym-583660"></a>

## UE::PCG::EditorMode::Utility::GetGraphToolDataFromPCGGraphInterface

Plugins/PCG/Source/PCGEditor/Private/EditorMode/Tools/Helpers/PCGEdModeEditorUtilities.cpp, строка 88 · function

```
TOptional<FPCGGraphToolData> UE::PCG::EditorMode::Utility::GetGraphToolDataFromPCGGraphInterface(const FAssetData & AssetData)
```

Границы Ctags · строки 88–115

```
90 Если (!AssetData.IsValid() || !AssetData.GetClass()->IsChildOf(UPCGGraphInterface::StaticClass()))
92   Возвращает {}
96 Если (AssetData.IsAssetLoaded())
98   Если (UPCGGraphInterface* LoadedAsset = Cast<UPCGGraphInterface>(AssetData.GetAsset()))
100     Возвращает LoadedAsset->GetGraphToolData()
105 Если (AssetData.GetClass()->IsChildOf(UPCGGraph::StaticClass()))
107   Возвращает GetARGraphToolDataFromPCGGraph(AssetData)
109 Иначе
109   Если (AssetData.GetClass()->IsChildOf(UPCGGraphInstance::StaticClass()))
111     Возвращает GetARGraphToolDataFromPCGGraphInstance(AssetData)
114 Возвращает {}
```

<a id="sym-583661"></a>

## UE::PCG::EditorMode::Utility::GetARGraphToolDataFromPCGGraph

Plugins/PCG/Source/PCGEditor/Private/EditorMode/Tools/Helpers/PCGEdModeEditorUtilities.cpp, строка 117 · function

```
TOptional<FPCGGraphToolData> UE::PCG::EditorMode::Utility::GetARGraphToolDataFromPCGGraph(const FAssetData & AssetData)
```

Границы Ctags · строки 117–135

```
119 Если (AssetData.GetClass()->IsChildOf(UPCGGraph::StaticClass()))
121   Объявляет — FPCGGraphToolData GraphToolData;
123   Объявляет — FString GraphToolDataText;
124   Если (AssetData.GetTagValue(GET_MEMBER_NAME_CHECKED(UPCGGraph, ToolData), GraphToolDataText))
126     Объявляет — FOutputDeviceNull NullOut;
127     Вызывает StaticStruct<FPCGGraphToolData>()->ImportText(*GraphToolDataText, &GraphToolData, nullptr, PPF_None, &NullOut, FPCGGraphToolData::StaticStruct()->GetName(), true)
130     Возвращает GraphToolData
134 Возвращает {}
```

<a id="sym-583662"></a>

## UE::PCG::EditorMode::Utility::GetARGraphToolDataFromPCGGraphInstance

Plugins/PCG/Source/PCGEditor/Private/EditorMode/Tools/Helpers/PCGEdModeEditorUtilities.cpp, строка 137 · function

```
TOptional<FPCGGraphToolData> UE::PCG::EditorMode::Utility::GetARGraphToolDataFromPCGGraphInstance(const FAssetData & AssetData)
```

Границы Ctags · строки 137–169

```
139 Если (AssetData.GetClass()->IsChildOf(UPCGGraphInstance::StaticClass()))
141   Объявляет — FString PCGGraphText;
142   Если (AssetData.GetTagValue("Graph", PCGGraphText))
144     Объявляет — FSoftObjectPath PCGGraphPath(PCGGraphText);
146     Если (PCGGraphPath.IsAsset())
148       Объявляет — FAssetRegistryModule& AssetRegistryModule = FModuleManager::Get().LoadModuleChecked<FAssetRegistryModule>("AssetRegistry");
149       Объявляет — FAssetData LinkedPCGGraphAssetData = AssetRegistryModule.Get().GetAssetByObjectPath(PCGGraphPath);
151       Если (LinkedPCGGraphAssetData.IsValid() && LinkedPCGGraphAssetData.GetClass()->IsChildOf(UPCGGraph::StaticClass()))
153         Объявляет — TOptional<FPCGGraphToolData> GraphToolData = GetARGraphToolDataFromPCGGraph(LinkedPCGGraphAssetData);
155         Объявляет — TOptional<FPCGGraphInstanceToolDataOverrides> GraphInstanceToolDataOverrides = GetARGraphToolDataOverridesFromPCGGraphInstance(AssetData);
157         Если (GraphToolData.IsSet() && GraphInstanceToolDataOverrides.IsSet())
159           Вызывает GraphToolData->ApplyOverrides(GraphInstanceToolDataOverrides.GetValue())
162         Возвращает GraphToolData
168 Возвращает {}
```

<a id="sym-583663"></a>

## UE::PCG::EditorMode::Utility::GetARGraphToolDataOverridesFromPCGGraphInstance

Plugins/PCG/Source/PCGEditor/Private/EditorMode/Tools/Helpers/PCGEdModeEditorUtilities.cpp, строка 171 · function

```
TOptional<FPCGGraphInstanceToolDataOverrides> UE::PCG::EditorMode::Utility::GetARGraphToolDataOverridesFromPCGGraphInstance(const FAssetData & AssetData)
```

Границы Ctags · строки 171–189

```
173 Если (AssetData.GetClass()->IsChildOf(UPCGGraphInstance::StaticClass()))
175   Объявляет — FPCGGraphInstanceToolDataOverrides GraphToolDataOverrides;
177   Объявляет — FString GraphToolDataOverridesText;
178   Если (AssetData.GetTagValue(GET_MEMBER_NAME_CHECKED(UPCGGraphInstance, ToolDataOverrides), GraphToolDataOverridesText))
180     Объявляет — FOutputDeviceNull NullOut;
181     Вызывает StaticStruct<FPCGGraphInstanceToolDataOverrides>()->ImportText(*GraphToolDataOverridesText, &GraphToolDataOverrides, nullptr, PPF_None, &NullOut, FPCGGraphInstanceToolDataOverrides::StaticStruct()->GetName(), true)
184     Возвращает GraphToolDataOverrides
188 Возвращает {}
```

<a id="sym-583664"></a>

## UE::PCG::EditorMode::Utility::GetOrCreateUICommandsWithToolTag

Plugins/PCG/Source/PCGEditor/Private/EditorMode/Tools/Helpers/PCGEdModeEditorUtilities.cpp, строка 191 · function

```
TArray<TSharedPtr<FUICommandInfo>> UE::PCG::EditorMode::Utility::GetOrCreateUICommandsWithToolTag(TSharedRef<FBindingContext> BindingContext,FName ToolTag)
```

Границы Ctags · строки 191–238

```
193 Объявляет — static TMap<FName, TOptional<TArray<TSharedPtr<FUICommandInfo>>>> CachedGraphAssetCommands;
195 Объявляет — TOptional<TArray<TSharedPtr<FUICommandInfo>>>& CommandInfos = CachedGraphAssetCommands.FindOrAdd(ToolTag);
196 Если (CommandInfos.IsSet() && CVarClearToolAssetCache.GetValueOnGameThread())
198   Перебор — for(TSharedPtr<FUICommandInfo> CommandInfo : CommandInfos.GetValue())
200     Вызывает FInputBindingManager::Get().RemoveInputCommand(BindingContext, CommandInfo.ToSharedRef())
203   Вызывает CommandInfos.Reset()
206 Если (CommandInfos.IsSet() == false)
208   Объявляет — TArray<TSharedPtr<FUICommandInfo>> GraphAssetCommands;
210   Объявляет — TArray<FPCGGraphToolEditorData> GraphToolEditorData = GetGraphToolsWithToolTag(ToolTag);
212   Перебор — for(const FPCGGraphToolEditorData& Data : GraphToolEditorData)
214     Объявляет — TSharedPtr<FUICommandInfo>& AssetCommandInfo = GraphAssetCommands.AddDefaulted_GetRef();
215     Объявляет — FString ObjectPath = Data.AssetData.GetObjectPathString();
217     Объявляет — FText DisplayName = Data.GraphToolData.DisplayName;
218     Если (DisplayName.IsEmpty())
220       Записывает в DisplayName значение FText::AsCultureInvariant(Data.AssetData.AssetName.ToString())
223     Объявляет — FName CommandName = FName(ObjectPath);
224     Вызывает FUICommandInfo::MakeCommandInfo(BindingContext, AssetCommandInfo, CommandName, DisplayName, FText::GetEmpty(), FSlateIcon(), EUserInterfaceActionType::ToggleButton, FInputChord())
234   Записывает в CommandInfos значение GraphAssetCommands
237 Возвращает CommandInfos.Get({})
```

<a id="sym-583665"></a>

## UE::PCG::EditorMode::Utility::GetGraphToolsWithToolTag

Plugins/PCG/Source/PCGEditor/Private/EditorMode/Tools/Helpers/PCGEdModeEditorUtilities.h, строка 22 · prototype

```
TArray<FPCGGraphToolEditorData> UE::PCG::EditorMode::Utility::GetGraphToolsWithToolTag(FName ToolTag)
```

Реализация для этой записи пока не установлена.

<a id="sym-583666"></a>

## UE::PCG::EditorMode::Utility::DoesPCGGraphInterfaceHaveToolTag

Plugins/PCG/Source/PCGEditor/Private/EditorMode/Tools/Helpers/PCGEdModeEditorUtilities.h, строка 24 · prototype

```
bool UE::PCG::EditorMode::Utility::DoesPCGGraphInterfaceHaveToolTag(FName ToolTag,const FAssetData & AssetData)
```

[Разбор связанной реализации](symbols-0584.md#sym-583658)

<a id="sym-583667"></a>

## UE::PCG::EditorMode::Utility::IsPCGGraphInterfaceCompatibleWithActor

Plugins/PCG/Source/PCGEditor/Private/EditorMode/Tools/Helpers/PCGEdModeEditorUtilities.h, строка 25 · prototype

```
bool UE::PCG::EditorMode::Utility::IsPCGGraphInterfaceCompatibleWithActor(AActor * Actor,const FAssetData & AssetData)
```

[Разбор связанной реализации](symbols-0584.md#sym-583659)

<a id="sym-583668"></a>

## UE::PCG::EditorMode::Utility::GetGraphToolDataFromPCGGraphInterface

Plugins/PCG/Source/PCGEditor/Private/EditorMode/Tools/Helpers/PCGEdModeEditorUtilities.h, строка 27 · prototype

```
TOptional<FPCGGraphToolData> UE::PCG::EditorMode::Utility::GetGraphToolDataFromPCGGraphInterface(const FAssetData & AssetData)
```

[Разбор связанной реализации](symbols-0584.md#sym-583660)

<a id="sym-583669"></a>

## UE::PCG::EditorMode::Utility::GetARGraphToolDataFromPCGGraph

Plugins/PCG/Source/PCGEditor/Private/EditorMode/Tools/Helpers/PCGEdModeEditorUtilities.h, строка 29 · prototype

```
TOptional<FPCGGraphToolData> UE::PCG::EditorMode::Utility::GetARGraphToolDataFromPCGGraph(const FAssetData & AssetData)
```

[Разбор связанной реализации](symbols-0584.md#sym-583661)

<a id="sym-583670"></a>

## UE::PCG::EditorMode::Utility::GetARGraphToolDataFromPCGGraphInstance

Plugins/PCG/Source/PCGEditor/Private/EditorMode/Tools/Helpers/PCGEdModeEditorUtilities.h, строка 30 · prototype

```
TOptional<FPCGGraphToolData> UE::PCG::EditorMode::Utility::GetARGraphToolDataFromPCGGraphInstance(const FAssetData & AssetData)
```

[Разбор связанной реализации](symbols-0584.md#sym-583662)

<a id="sym-583671"></a>

## UE::PCG::EditorMode::Utility::GetARGraphToolDataOverridesFromPCGGraphInstance

Plugins/PCG/Source/PCGEditor/Private/EditorMode/Tools/Helpers/PCGEdModeEditorUtilities.h, строка 32 · prototype

```
TOptional<FPCGGraphInstanceToolDataOverrides> UE::PCG::EditorMode::Utility::GetARGraphToolDataOverridesFromPCGGraphInstance(const FAssetData & AssetData)
```

[Разбор связанной реализации](symbols-0584.md#sym-583663)

<a id="sym-583672"></a>

## UE::PCG::EditorMode::Utility::GetOrCreateUICommandsWithToolTag

Plugins/PCG/Source/PCGEditor/Private/EditorMode/Tools/Helpers/PCGEdModeEditorUtilities.h, строка 34 · prototype

```
TArray<TSharedPtr<FUICommandInfo>> UE::PCG::EditorMode::Utility::GetOrCreateUICommandsWithToolTag(TSharedRef<FBindingContext> BindingContext,FName ToolTag)
```

[Разбор связанной реализации](symbols-0584.md#sym-583664)

<a id="sym-583673"></a>

## UE::PCG::EditorMode::Scene::IsHitTargetVisible

Plugins/PCG/Source/PCGEditor/Private/EditorMode/Tools/Helpers/PCGEdModeSceneQueryHelpers.cpp, строка 17 · function

```
bool UE::PCG::EditorMode::Scene::IsHitTargetVisible(const FHitResult & HitResult)
```

AST · строки 17–36

```
19 Если (const AActor* Actor = HitResult.GetActor())
21   Если (Actor->IsHiddenEd())
23     Возвращает false
27 Если (const UPrimitiveComponent* Component = HitResult.GetComponent())
29   Если (!Component->IsVisibleInEditor())
31     Возвращает false
35 Возвращает true
```

<a id="sym-583674"></a>

## UE::PCG::EditorMode::Scene::TraceToNearestObject

Plugins/PCG/Source/PCGEditor/Private/EditorMode/Tools/Helpers/PCGEdModeSceneQueryHelpers.cpp, строка 38 · function

```
TOptional<FHitResult> UE::PCG::EditorMode::Scene::TraceToNearestObject(const FRay & WorldRay,const FViewRayParams & Params)
```

AST · строки 38–96

```
40 Если (!Params.World)
42   Возвращает {}
46 Объявляет — const FCollisionObjectQueryParams ObjectQueryParams(ECC_TO_BITFIELD(ECC_WorldStatic) | ECC_TO_BITFIELD(ECC_WorldDynamic));
47 Объявляет — FCollisionQueryParams QueryParams = FCollisionQueryParams::DefaultQueryParam;
48 Записывает в QueryParams.bTraceComplex значение true
50 Объявляет — TArray<FHitResult> OutHits;
51 Объявляет — const FVector& Origin = WorldRay.Origin;
52 Объявляет — const FVector End = Origin + WorldRay.Direction * Params.Distance;
53 Если (!Params.World->LineTraceMultiByObjectType(OutHits, Origin, End, ObjectQueryParams, QueryParams))
55   Возвращает {}
58 Перебор — for (const FHitResult& Hit : OutHits)
60   Объявляет — UPrimitiveComponent* HitComponent = Hit.GetComponent();
63   Если (!HitComponent || !HitComponent->IsQueryCollisionEnabled())
65     Переходит к следующей итерации — continue;
68   Если (HitComponent->GetCollisionResponseToChannel(ECC_WorldStatic) != ECR_Block && HitComponent->GetCollisionResponseToChannel(ECC_WorldDynamic) != ECR_Block)
70     Переходит к следующей итерации — continue;
73   Если (Params.FilterRuleCollection != nullptr)
75     Объявляет — TOptional<bool> Result = Params.FilterRuleCollection->IsRaycastHitValid(Hit);
76     Если (Result.IsSet() == false || Result.GetValue() == false)
78       Переходит к следующей итерации — continue;
83   Объявляет — bool bHitIsValid = IsHitTargetVisible(Hit);
85   Обновляет bHitIsValid операцией |= с Params.AllowedInvisibleComponents && Params.AllowedInvisibleComponents->Contains(HitComponent)
87   Обновляет bHitIsValid операцией &= с !Params.ComponentsToIgnore || !Params.ComponentsToIgnore->Contains(HitComponent)
89   Если (bHitIsValid)
91     Возвращает Hit
95 Возвращает {}
```

<a id="sym-583675"></a>

## UE::PCG::EditorMode::Scene::TraceToNearestObject

Plugins/PCG/Source/PCGEditor/Private/EditorMode/Tools/Helpers/PCGEdModeSceneQueryHelpers.cpp, строка 98 · function

```
TOptional<FHitResult> UE::PCG::EditorMode::Scene::TraceToNearestObject(const FInputDeviceRay & Ray,const FViewRayParams & Params)
```

Возвращает результат TraceToNearestObject с аргументами Ray.WorldRay, Params. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 98–101

```
100 Возвращает TraceToNearestObject(Ray.WorldRay, Params)
```

<a id="sym-583676"></a>

## UE::PCG::EditorMode::Scene::ViewportRay

Plugins/PCG/Source/PCGEditor/Private/EditorMode/Tools/Helpers/PCGEdModeSceneQueryHelpers.cpp, строка 103 · function

```
TOptional<FViewHitResult> UE::PCG::EditorMode::Scene::ViewportRay(const FRay & WorldRay,const FViewRayParams & Params)
```

AST · строки 103–121

```
105 Если (TOptional<FHitResult> Result = TraceToNearestObject(WorldRay, Params))
107   Возвращает FViewHitResult(Result->ImpactPoint, Result->ImpactNormal, Result->Distance)
109 Иначе
109   Если (Params.bHitGroundPlanes != nullptr && *Params.bHitGroundPlanes)
111     Объявляет — const FVector PlaneOrigin = FVector::ZeroVector;
112     Объявляет — const FVector PlaneNormal = (Params.CameraState && Params.CameraState->bIsOrthographic) ? -WorldRay.Direction : FVector::ZAxisVector;
115     Возвращает ViewportRayAgainstPlane(WorldRay, Params, FPlane(PlaneOrigin, PlaneNormal), /*bTestAgainstWorld=*/false)
117   Иначе
119     Возвращает {}
```

<a id="sym-583677"></a>

## UE::PCG::EditorMode::Scene::ViewportRay

Plugins/PCG/Source/PCGEditor/Private/EditorMode/Tools/Helpers/PCGEdModeSceneQueryHelpers.cpp, строка 123 · function

```
TOptional<FViewHitResult> UE::PCG::EditorMode::Scene::ViewportRay(const FInputDeviceRay & Ray,const FViewRayParams & Params)
```

Возвращает результат ViewportRay с аргументами Ray.WorldRay, Params. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 123–126

```
125 Возвращает ViewportRay(Ray.WorldRay, Params)
```

<a id="sym-583678"></a>

## UE::PCG::EditorMode::Scene::ViewportRayAgainstPlane

Plugins/PCG/Source/PCGEditor/Private/EditorMode/Tools/Helpers/PCGEdModeSceneQueryHelpers.cpp, строка 128 · function

```
TOptional<FViewHitResult> UE::PCG::EditorMode::Scene::ViewportRayAgainstPlane(const FInputDeviceRay & Ray,const FViewRayParams & Params,const FPlane & Plane,bool bTestAgainstWorld)
```

Возвращает результат ViewportRayAgainstPlane с аргументами Ray.WorldRay, Params, Plane, bTestAgainstWorld. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 128–131

```
130 Возвращает ViewportRayAgainstPlane(Ray.WorldRay, Params, Plane, bTestAgainstWorld)
```

<a id="sym-583679"></a>

## UE::PCG::EditorMode::Scene::ViewportRayAgainstPlane

Plugins/PCG/Source/PCGEditor/Private/EditorMode/Tools/Helpers/PCGEdModeSceneQueryHelpers.cpp, строка 133 · function

```
TOptional<FViewHitResult> UE::PCG::EditorMode::Scene::ViewportRayAgainstPlane(const FRay & Ray,const FViewRayParams & Params,const FPlane & Plane,bool bTestAgainstWorld)
```

AST · строки 133–160

```
135 Объявляет — bool bHitPlane = false;
136 Объявляет — FVector IntersectionPoint;
137 Вызывает GizmoMath::RayPlaneIntersectionPoint(Plane.GetOrigin(), Plane.GetNormal(), Ray.Origin, Ray.Direction, bHitPlane, IntersectionPoint)
139 Объявляет — TOptional<FViewHitResult> HitResult;
140 Если (bTestAgainstWorld)
142   Записывает в HitResult значение ViewportRay(Ray, Params)
145 Если (HitResult)
148   Если (!bHitPlane || FVector::DistSquared(Ray.Origin, HitResult->ImpactPosition) < FVector::DistSquared(Ray.Origin, IntersectionPoint))
150     Возвращает HitResult
154 Если (bHitPlane)
156   Возвращает FViewHitResult(IntersectionPoint, Plane.GetNormal(), FVector::Distance(Ray.Origin, IntersectionPoint))
159 Возвращает {}
```

<a id="sym-583680"></a>

## UE::PCG::EditorMode::Scene::ViewportRayAgainstCameraPlane

Plugins/PCG/Source/PCGEditor/Private/EditorMode/Tools/Helpers/PCGEdModeSceneQueryHelpers.cpp, строка 162 · function

```
TOptional<FViewHitResult> UE::PCG::EditorMode::Scene::ViewportRayAgainstCameraPlane(const FInputDeviceRay & Ray,const FViewRayParams & Params,const FViewCameraState & CameraState)
```

AST · строки 162–167

```
164 Объявляет — const FVector PlaneOrigin = CameraState.Position + CameraState.Forward() * Params.Distance;
165 Объявляет — const FVector PlaneNormal = -CameraState.Forward();
166 Возвращает ViewportRayAgainstPlane(Ray, Params, FPlane(PlaneOrigin, PlaneNormal))
```

<a id="sym-583681"></a>

## FPCGRaycastFilterRule::FPCGRaycastFilterRule

Plugins/PCG/Source/PCGEditor/Private/EditorMode/Tools/Helpers/PCGEdModeSceneQueryHelpers.cpp, строка 170 · function

```
FPCGRaycastFilterRule::FPCGRaycastFilterRule()
```

AST · строки 170–172

```
171 Пустое тело функции.
```

<a id="sym-583682"></a>

## FPCGRaycastFilterRule::~FPCGRaycastFilterRule

Plugins/PCG/Source/PCGEditor/Private/EditorMode/Tools/Helpers/PCGEdModeSceneQueryHelpers.cpp, строка 174 · function

```
FPCGRaycastFilterRule::~FPCGRaycastFilterRule()
```

AST · строки 174–176

```
175 Пустое тело функции.
```

<a id="sym-583683"></a>

## FPCGRaycastFilterRule_Landscape::IsRaycastHitValid

Plugins/PCG/Source/PCGEditor/Private/EditorMode/Tools/Helpers/PCGEdModeSceneQueryHelpers.cpp, строка 178 · function

```
TOptional<bool> FPCGRaycastFilterRule_Landscape::IsRaycastHitValid(const FHitResult & HitResult) const
```

AST · строки 178–189

```
180 Если (HitResult.bBlockingHit)
182   Если (ALandscapeProxy* LandscapeProxyActor = Cast<ALandscapeProxy>(HitResult.GetActor()))
184     Возвращает true
188 Возвращает {}
```

<a id="sym-583684"></a>

## FPCGRaycastFilterRule_Meshes::IsRaycastHitValid

Plugins/PCG/Source/PCGEditor/Private/EditorMode/Tools/Helpers/PCGEdModeSceneQueryHelpers.cpp, строка 191 · function

```
TOptional<bool> FPCGRaycastFilterRule_Meshes::IsRaycastHitValid(const FHitResult & HitResult) const
```

AST · строки 191–203

```
193 Если (HitResult.bBlockingHit)
195   Объявляет — UActorComponent* HitComponent = HitResult.GetComponent();
196   Если (HitComponent && (HitComponent->IsA<UStaticMeshComponent>() || HitComponent->IsA<USkeletalMeshComponent>()))
198     Возвращает true
202 Возвращает {}
```

<a id="sym-583685"></a>

## FPCGRaycastFilterRule_IgnorePCGGeneratedComponents::IsRaycastHitValid

Plugins/PCG/Source/PCGEditor/Private/EditorMode/Tools/Helpers/PCGEdModeSceneQueryHelpers.cpp, строка 205 · function

```
TOptional<bool> FPCGRaycastFilterRule_IgnorePCGGeneratedComponents::IsRaycastHitValid(const FHitResult & HitResult) const
```

AST · строки 205–217

```
207 Если (HitResult.bBlockingHit)
209   Объявляет — UActorComponent* HitComponent = HitResult.GetComponent();
210   Если (HitComponent && HitComponent->ComponentHasTag(PCGHelpers::DefaultPCGTag))
212     Возвращает false
216 Возвращает {}
```

<a id="sym-583686"></a>

## FPCGRaycastFilterRule_ConstrainToActor::IsRaycastHitValid

Plugins/PCG/Source/PCGEditor/Private/EditorMode/Tools/Helpers/PCGEdModeSceneQueryHelpers.cpp, строка 219 · function

```
TOptional<bool> FPCGRaycastFilterRule_ConstrainToActor::IsRaycastHitValid(const FHitResult & HitResult) const
```

AST · строки 219–233

```
221 Если (SelectedActor == nullptr)
223   Возвращает {}
226 Объявляет — AActor* HitActor = HitResult.GetActor();
227 Если (HitActor && HitActor == SelectedActor)
229   Возвращает true
232 Возвращает false
```

<a id="sym-583687"></a>

## FPCGRaycastFilterRule_AllowedClasses::IsRaycastHitValid

Plugins/PCG/Source/PCGEditor/Private/EditorMode/Tools/Helpers/PCGEdModeSceneQueryHelpers.cpp, строка 235 · function

```
TOptional<bool> FPCGRaycastFilterRule_AllowedClasses::IsRaycastHitValid(const FHitResult & HitResult) const
```

AST · строки 235–262

```
237 Если (AllowedClasses.Num() == 0)
239   Возвращает {}
242 Объявляет — AActor* HitActor = HitResult.GetActor();
243 Если (UClass* HitActorClass = HitActor ? HitActor->GetClass() : nullptr)
245   Если (AllowedClasses.Contains(HitActorClass))
247     Возвращает true
249   Иначе
251     Перебор — for (UClass* Class : AllowedClasses)
253       Если (HitActorClass->IsChildOf(Class))
255         Возвращает true
261 Возвращает false
```

<a id="sym-583688"></a>

## FPCGRaycastFilterRuleCollection::IsRaycastHitValid

Plugins/PCG/Source/PCGEditor/Private/EditorMode/Tools/Helpers/PCGEdModeSceneQueryHelpers.cpp, строка 264 · function

```
TOptional<bool> FPCGRaycastFilterRuleCollection::IsRaycastHitValid(const FHitResult & RaycastHit) const
```

AST · строки 264–301

```
266 Объявляет — TOptional<bool> Result;
268 Перебор — for (const TInstancedStruct<FPCGRaycastFilterRule>& Rule : RaycastRules)
270   Объявляет — const FPCGRaycastFilterRule* RulePtr = Rule.GetPtr<FPCGRaycastFilterRule>();
271   Если (RulePtr && RulePtr->bEnabled)
273     Объявляет — TOptional<bool> RuleResult = RulePtr->IsRaycastHitValid(RaycastHit);
276     Если (Result.IsSet() == false)
278       Записывает в Result значение RuleResult
281     Иначе
283       Если (Result.GetValue() == true)
285         Если (RuleResult.IsSet())
287           Записывает в Result значение Result.GetValue() && RuleResult.GetValue()
293     Если (Result.IsSet() && Result.GetValue() == false)
295       Возвращает false
300 Возвращает Result
```

<a id="sym-583689"></a>

## FPCGRaycastFilterRule::FPCGRaycastFilterRule

Plugins/PCG/Source/PCGEditor/Private/EditorMode/Tools/Helpers/PCGEdModeSceneQueryHelpers.h, строка 22 · prototype

```
FPCGRaycastFilterRule::FPCGRaycastFilterRule()
```

[Разбор связанной реализации](symbols-0584.md#sym-583681)

<a id="sym-583690"></a>

## FPCGRaycastFilterRule::~FPCGRaycastFilterRule

Plugins/PCG/Source/PCGEditor/Private/EditorMode/Tools/Helpers/PCGEdModeSceneQueryHelpers.h, строка 23 · prototype

```
FPCGRaycastFilterRule::~FPCGRaycastFilterRule()
```

[Разбор связанной реализации](symbols-0584.md#sym-583682)

<a id="sym-583691"></a>

## FPCGRaycastFilterRule::IsRaycastHitValid

Plugins/PCG/Source/PCGEditor/Private/EditorMode/Tools/Helpers/PCGEdModeSceneQueryHelpers.h, строка 29 · function

```
TOptional<bool> FPCGRaycastFilterRule::IsRaycastHitValid(const FHitResult & HitResult) const
```

AST · строки 29–29

```
29 Возвращает {}
```

<a id="sym-583692"></a>

## FPCGRaycastFilterRule_Landscape::IsRaycastHitValid

Plugins/PCG/Source/PCGEditor/Private/EditorMode/Tools/Helpers/PCGEdModeSceneQueryHelpers.h, строка 41 · prototype

```
TOptional<bool> FPCGRaycastFilterRule_Landscape::IsRaycastHitValid(const FHitResult & HitResult) const
```

[Разбор связанной реализации](symbols-0584.md#sym-583683)

<a id="sym-583693"></a>

## FPCGRaycastFilterRule_Meshes::IsRaycastHitValid

Plugins/PCG/Source/PCGEditor/Private/EditorMode/Tools/Helpers/PCGEdModeSceneQueryHelpers.h, строка 49 · prototype

```
TOptional<bool> FPCGRaycastFilterRule_Meshes::IsRaycastHitValid(const FHitResult & HitResult) const
```

[Разбор связанной реализации](symbols-0584.md#sym-583684)

<a id="sym-583694"></a>

## FPCGRaycastFilterRule_IgnorePCGGeneratedComponents::IsRaycastHitValid

Plugins/PCG/Source/PCGEditor/Private/EditorMode/Tools/Helpers/PCGEdModeSceneQueryHelpers.h, строка 57 · prototype

```
TOptional<bool> FPCGRaycastFilterRule_IgnorePCGGeneratedComponents::IsRaycastHitValid(const FHitResult & HitResult) const
```

[Разбор связанной реализации](symbols-0584.md#sym-583685)

<a id="sym-583695"></a>

## FPCGRaycastFilterRule_ConstrainToActor::IsRaycastHitValid

Plugins/PCG/Source/PCGEditor/Private/EditorMode/Tools/Helpers/PCGEdModeSceneQueryHelpers.h, строка 65 · prototype

```
TOptional<bool> FPCGRaycastFilterRule_ConstrainToActor::IsRaycastHitValid(const FHitResult & HitResult) const
```

[Разбор связанной реализации](symbols-0584.md#sym-583686)

<a id="sym-583696"></a>

## FPCGRaycastFilterRule_AllowedClasses::IsRaycastHitValid

Plugins/PCG/Source/PCGEditor/Private/EditorMode/Tools/Helpers/PCGEdModeSceneQueryHelpers.h, строка 77 · prototype

```
TOptional<bool> FPCGRaycastFilterRule_AllowedClasses::IsRaycastHitValid(const FHitResult & HitResult) const
```

[Разбор связанной реализации](symbols-0584.md#sym-583687)

<a id="sym-583697"></a>

## FPCGRaycastFilterRuleCollection::IsRaycastHitValid

Plugins/PCG/Source/PCGEditor/Private/EditorMode/Tools/Helpers/PCGEdModeSceneQueryHelpers.h, строка 89 · prototype

```
TOptional<bool> FPCGRaycastFilterRuleCollection::IsRaycastHitValid(const FHitResult & RaycastHit) const
```

[Разбор связанной реализации](symbols-0584.md#sym-583688)

<a id="sym-583698"></a>

## UE::PCG::EditorMode::Scene::FViewHitResult::ToInputRayHit

Plugins/PCG/Source/PCGEditor/Private/EditorMode/Tools/Helpers/PCGEdModeSceneQueryHelpers.h, строка 117 · function

```
FInputRayHit UE::PCG::EditorMode::Scene::FViewHitResult::ToInputRayHit() const
```

AST · строки 117–128

```
119 Объявляет — FInputRayHit OutRayHit;
120 Записывает в OutRayHit.bHit значение true
121 Записывает в OutRayHit.bHasHitNormal значение true
122 Записывает в OutRayHit.HitNormal значение ImpactNormal
123 Записывает в OutRayHit.HitDepth значение Depth
124 Записывает в OutRayHit.HitObject значение nullptr
125 Записывает в OutRayHit.HitOwner значение nullptr
127 Возвращает OutRayHit
```

<a id="sym-583699"></a>

## UE::PCG::EditorMode::Scene::IsHitTargetVisible

Plugins/PCG/Source/PCGEditor/Private/EditorMode/Tools/Helpers/PCGEdModeSceneQueryHelpers.h, строка 132 · prototype

```
bool UE::PCG::EditorMode::Scene::IsHitTargetVisible(const FHitResult & HitResult)
```

[Разбор связанной реализации](symbols-0584.md#sym-583673)

Комментарий исходника

```
The hit actor or primitive component is visible.
```

<a id="sym-583700"></a>

## UE::PCG::EditorMode::Scene::TraceToNearestObject

Plugins/PCG/Source/PCGEditor/Private/EditorMode/Tools/Helpers/PCGEdModeSceneQueryHelpers.h, строка 135 · prototype

```
TOptional<FHitResult> UE::PCG::EditorMode::Scene::TraceToNearestObject(const FRay & WorldRay,const FViewRayParams & Params)
```

[Разбор связанной реализации](symbols-0584.md#sym-583674)

Комментарий исходника

```
Cast a ray and if a hit is recorded, return the hit result nearest object.
```

<a id="sym-583701"></a>

## UE::PCG::EditorMode::Scene::TraceToNearestObject

Plugins/PCG/Source/PCGEditor/Private/EditorMode/Tools/Helpers/PCGEdModeSceneQueryHelpers.h, строка 136 · prototype

```
TOptional<FHitResult> UE::PCG::EditorMode::Scene::TraceToNearestObject(const FInputDeviceRay & Ray,const FViewRayParams & Params)
```

[Разбор связанной реализации](symbols-0584.md#sym-583675)

<a id="sym-583702"></a>

## UE::PCG::EditorMode::Scene::ViewportRay

Plugins/PCG/Source/PCGEditor/Private/EditorMode/Tools/Helpers/PCGEdModeSceneQueryHelpers.h, строка 139 · prototype

```
TOptional<FViewHitResult> UE::PCG::EditorMode::Scene::ViewportRay(const FRay & WorldRay,const FViewRayParams & Params)
```

[Разбор связанной реализации](symbols-0584.md#sym-583676)

Комментарий исходника

```
Cast a ray from the view and if a hit is recorded, return a condensed view-related hit result.
```

<a id="sym-583703"></a>

## UE::PCG::EditorMode::Scene::ViewportRay

Plugins/PCG/Source/PCGEditor/Private/EditorMode/Tools/Helpers/PCGEdModeSceneQueryHelpers.h, строка 140 · prototype

```
TOptional<FViewHitResult> UE::PCG::EditorMode::Scene::ViewportRay(const FInputDeviceRay & Ray,const FViewRayParams & Params)
```

[Разбор связанной реализации](symbols-0584.md#sym-583677)

<a id="sym-583704"></a>

## UE::PCG::EditorMode::Scene::ViewportRayAgainstPlane

Plugins/PCG/Source/PCGEditor/Private/EditorMode/Tools/Helpers/PCGEdModeSceneQueryHelpers.h, строка 143 · prototype

```
TOptional<FViewHitResult> UE::PCG::EditorMode::Scene::ViewportRayAgainstPlane(const FRay & Ray,const FViewRayParams & Params,const FPlane & Plane,bool bTestAgainstWorld=true)
```

[Разбор связанной реализации](symbols-0584.md#sym-583679)

Комментарий исходника

```
Cast a ray from the view to a plane in space. If a hit is recorded, return a condensed view-related hit result.
```

<a id="sym-583705"></a>

## UE::PCG::EditorMode::Scene::ViewportRayAgainstPlane

Plugins/PCG/Source/PCGEditor/Private/EditorMode/Tools/Helpers/PCGEdModeSceneQueryHelpers.h, строка 144 · prototype

```
TOptional<FViewHitResult> UE::PCG::EditorMode::Scene::ViewportRayAgainstPlane(const FInputDeviceRay & Ray,const FViewRayParams & Params,const FPlane & Plane,bool bTestAgainstWorld=true)
```

[Разбор связанной реализации](symbols-0584.md#sym-583678)

<a id="sym-583706"></a>

## UE::PCG::EditorMode::Scene::ViewportRayAgainstCameraPlane

Plugins/PCG/Source/PCGEditor/Private/EditorMode/Tools/Helpers/PCGEdModeSceneQueryHelpers.h, строка 147 · prototype

```
TOptional<FViewHitResult> UE::PCG::EditorMode::Scene::ViewportRayAgainstCameraPlane(const FInputDeviceRay & Ray,const FViewRayParams & Params,const FViewCameraState & CameraState)
```

[Разбор связанной реализации](symbols-0584.md#sym-583680)

Комментарий исходника

```
Cast a ray from the view to a plane parallel to the user view. If a hit is recorded, return a condensed view-related hit result.
```

<a id="sym-583707"></a>

## PCG::EditorMode::Scene::Visualize::Spline

Plugins/PCG/Source/PCGEditor/Private/EditorMode/Tools/Helpers/PCGEdModeSceneVisualizeHelpers.cpp, строка 14 · function

```
void PCG::EditorMode::Scene::Visualize::Spline(const USplineComponent & Spline,IToolsContextRenderAPI & RenderAPI,int32 LatestIndex,bool bShouldVisualizeScale,bool bShouldVisualizeTangents)
```

AST · строки 14–141

```
16 Объявляет — FPrimitiveDrawInterface* PDI = RenderAPI.GetPrimitiveDrawInterface();
17 Объявляет — const FInterpCurveVector& SplineInfo = Spline.GetSplinePointsPosition();
19 Объявляет — const bool bIsSplineEditable = !Spline.bModifiedByConstructionScript;
22 Объявляет — const FColor NormalColor = FColor::White;
23 Объявляет — const FColor SelectedColor = FColor::White;
24 Объявляет — const FColor TangentColor = FColor::White;
25 Объявляет — const float PointSize = 10.0f + (bIsSplineEditable ? GetDefault<ULevelEditorViewportSettings>()->SelectedSplinePointSizeAdjustment : 0.0f);
27 Объявляет — const float VisualizationWidthScale = Spline.ScaleVisualizationWidth;
28 Объявляет — const float TangentScale = GetDefault<ULevelEditorViewportSettings>()->SplineTangentScale;
30 Объявляет — FVector PreviousKeyPosition = !SplineInfo.Points.IsEmpty() ? Spline.GetLocationAtSplinePoint(0, ESplineCoordinateSpace::World) : FVector::ZeroVector;
31 Объявляет — FVector PreviousKeyRightVector = !SplineInfo.Points.IsEmpty() ? Spline.GetRightVectorAtSplinePoint(0, ESplineCoordinateSpace::World) : FVector::ZeroVector;
32 Объявляет — FVector PreviousKeyScale = !SplineInfo.Points.IsEmpty() ? Spline.GetUpVectorAtSplinePoint(0, ESplineCoordinateSpace::World) : FVector::ZeroVector;
34 Объявляет — const int32 NumPoints = SplineInfo.Points.Num();
35 Объявляет — const int32 NumSegments = SplineInfo.bIsLooped ? NumPoints : NumPoints - 1;
36 Цикл — for (int32 KeyIndex = 0; KeyIndex < NumSegments + 1; ++KeyIndex)
38   Объявляет — const FVector KeyPosition = Spline.GetLocationAtSplinePoint(KeyIndex, ESplineCoordinateSpace::World);
39   Объявляет — const FVector KeyRightVector = Spline.GetRightVectorAtSplinePoint(KeyIndex, ESplineCoordinateSpace::World);
40   Объявляет — const FVector KeyUpVector = Spline.GetUpVectorAtSplinePoint(KeyIndex, ESplineCoordinateSpace::World);
41   Объявляет — const FVector KeyScale = Spline.GetScaleAtSplinePoint(KeyIndex) * VisualizationWidthScale;
42   Объявляет — const FVector ArriveTangent = Spline.GetArriveTangentAtSplinePoint(KeyIndex, ESplineCoordinateSpace::World) * TangentScale;
43   Объявляет — const FVector LeaveTangent = Spline.GetLeaveTangentAtSplinePoint(KeyIndex, ESplineCoordinateSpace::World) * TangentScale;
45   Объявляет — const FColor KeyColor = (KeyIndex == LatestIndex) ? SelectedColor : NormalColor;
48   Если (KeyIndex < NumPoints)
52     Если (bShouldVisualizeTangents)
54       Вызывает PDI->DrawTranslucentLine(KeyPosition, KeyPosition - ArriveTangent, TangentColor, SDPG_Foreground)
55       Вызывает PDI->DrawTranslucentLine(KeyPosition, KeyPosition + LeaveTangent, TangentColor, SDPG_Foreground)
59     Если (bShouldVisualizeScale)
61       Вызывает PDI->DrawLine(KeyPosition, KeyPosition - KeyRightVector * KeyScale.Y, KeyColor, SDPG_Foreground)
62       Вызывает PDI->DrawLine(KeyPosition, KeyPosition + KeyRightVector * KeyScale.Y, KeyColor, SDPG_Foreground)
63       Вызывает PDI->DrawLine(KeyPosition, KeyPosition + KeyUpVector * KeyScale.Z, KeyColor, SDPG_Foreground)
66       Объявляет — constexpr int32 ArcPoints = 20;
67       Объявляет — FVector OldArcPos = KeyPosition + KeyRightVector * KeyScale.Y;
68       Цикл — for (int32 ArcIndex = 1; ArcIndex <= ArcPoints; ++ArcIndex)
70         Объявляет — float Sin;
71         Объявляет — float Cos;
72         Вызывает FMath::SinCos(&Sin, &Cos, ArcIndex * PI / ArcPoints)
73         Объявляет — const FVector NewArcPos = KeyPosition + Cos * KeyRightVector * KeyScale.Y + Sin * KeyUpVector * KeyScale.Z;
74         Вызывает PDI->DrawLine(OldArcPos, NewArcPos, KeyColor, SDPG_Foreground)
75         Записывает в OldArcPos значение NewArcPos
79     Вызывает PDI->DrawPoint(KeyPosition, KeyColor, PointSize, SDPG_Foreground)
83   Если (KeyIndex > 0)
85     Объявляет — const FColor LineColor = NormalColor;
87     Объявляет — const int32 PreviousIndex = KeyIndex - 1;
88     Объявляет — const FColor BeginColor = (LatestIndex == PreviousIndex) ? SelectedColor : NormalColor;
89     Объявляет — const FColor EndColor = (LatestIndex == KeyIndex) ? SelectedColor : NormalColor;
92     Объявляет — FVector PreviousPosition = PreviousKeyPosition;
93     Объявляет — FVector PreviousRightVector = PreviousKeyRightVector;
94     Объявляет — FVector PreviousScale = PreviousKeyScale;
97     Объявляет — constexpr int32 NumSteps = 20;
98     Объявляет — float SegmentLineThickness = GetDefault<ULevelEditorViewportSettings>()->SplineLineThicknessAdjustment;
100     Цикл — for (int32 StepIndex = 1; StepIndex <= NumSteps; ++StepIndex)
102       Объявляет — const float StepRatio = static_cast<float>(StepIndex) / static_cast<float>(NumSteps);
103       Объявляет — const float Key = PreviousIndex + StepRatio;
106       Объявляет — const FVector StepPosition = Spline.GetLocationAtSplinePoint(Key, ESplineCoordinateSpace::World);
107       Объявляет — const FVector StepRightVector = Spline.GetRightVectorAtSplinePoint(Key, ESplineCoordinateSpace::World);
108       Объявляет — const FVector StepScale = Spline.GetScaleAtSplinePoint(Key);
110       Объявляет — FColor StepColor;
112       Объявляет — constexpr float PartialGradientProportion = 0.8f;
113       Объявляет — const float LerpRatio = (1.0f - StepRatio) / PartialGradientProportion;
114       Записывает в StepColor значение FMath::Lerp(BeginColor.ReinterpretAsLinear(), EndColor.ReinterpretAsLinear(), LerpRatio).ToFColor(false)
117       Вызывает PDI->DrawLine(PreviousPosition, StepPosition, StepColor, SDPG_Foreground, SegmentLineThickness)
119       Если (bShouldVisualizeScale)
121         Вызывает PDI->DrawLine(PreviousPosition - PreviousRightVector * PreviousScale.Y, StepPosition - StepRightVector * StepScale.Y, LineColor, SDPG_Foreground)
122         Вызывает PDI->DrawLine(PreviousPosition + PreviousRightVector * PreviousScale.Y, StepPosition + StepRightVector * StepScale.Y, LineColor, SDPG_Foreground)
126       Объявляет — const float HalfVisualizationWidthScale = VisualizationWidthScale * 0.5f;
127       Объявляет — const FVector StepUpVector = Spline.GetUpVectorAtSplineInputKey(Key, ESplineCoordinateSpace::World);
128       Вызывает PDI->DrawLine(StepPosition, StepPosition + StepUpVector * HalfVisualizationWidthScale, LineColor, SDPG_Foreground)
129       Вызывает PDI->DrawLine(StepPosition, StepPosition + StepRightVector * HalfVisualizationWidthScale, LineColor, SDPG_Foreground)
131       Записывает в PreviousPosition значение StepPosition
132       Записывает в PreviousRightVector значение StepRightVector
133       Записывает в PreviousScale значение StepScale
136     Записывает в PreviousKeyPosition значение KeyPosition
137     Записывает в PreviousKeyRightVector значение KeyRightVector
138     Записывает в PreviousKeyScale значение KeyScale
```

<a id="sym-583708"></a>

## PCG::EditorMode::Scene::Visualize::SplineTangent

Plugins/PCG/Source/PCGEditor/Private/EditorMode/Tools/Helpers/PCGEdModeSceneVisualizeHelpers.cpp, строка 143 · function

```
void PCG::EditorMode::Scene::Visualize::SplineTangent(const USplineComponent & Spline,IToolsContextRenderAPI & RenderAPI,const int32 SplinePointIndex)
```

AST · строки 143–167

```
145 Если (!ensure(SplinePointIndex >= 0 && SplinePointIndex < Spline.GetNumberOfSplinePoints()))
147   Завершает вызов без значения
150 Объявляет — FPrimitiveDrawInterface* PDI = RenderAPI.GetPrimitiveDrawInterface();
151 Вызывает check(PDI)
153 Объявляет — const float TangentScale = FMath::Min(0.5f, GetDefault<ULevelEditorViewportSettings>()->SplineTangentScale);
154 Объявляет — const float TangentHandleSize = 8.0f + GetDefault<ULevelEditorViewportSettings>()->SplineTangentHandleSizeAdjustment;
156 Объявляет — const FVector Location = Spline.GetLocationAtSplinePoint(SplinePointIndex, ESplineCoordinateSpace::World);
157 Объявляет — const FVector LeaveTangent = Spline.GetLeaveTangentAtSplinePoint(SplinePointIndex, ESplineCoordinateSpace::World) * TangentScale;
158 Объявляет — const FVector ArriveTangent = Spline.bAllowDiscontinuousSpline ? Spline.GetArriveTangentAtSplinePoint(SplinePointIndex, ESplineCoordinateSpace::World) * TangentScale : LeaveTangent;
160 Объявляет — const FColor Color = FColor::White;
162 Вызывает PDI->DrawLine(Location, Location - ArriveTangent, Color, SDPG_Foreground)
163 Вызывает PDI->DrawLine(Location, Location + LeaveTangent, Color, SDPG_Foreground)
165 Вызывает PDI->DrawPoint(Location + LeaveTangent, Color, TangentHandleSize, SDPG_Foreground)
166 Вызывает PDI->DrawPoint(Location - ArriveTangent, Color, TangentHandleSize, SDPG_Foreground)
```

<a id="sym-583709"></a>

## PCG::EditorMode::Scene::Visualize::Spline

Plugins/PCG/Source/PCGEditor/Private/EditorMode/Tools/Helpers/PCGEdModeSceneVisualizeHelpers.h, строка 13 · prototype

```
void PCG::EditorMode::Scene::Visualize::Spline(const USplineComponent & Spline,IToolsContextRenderAPI & RenderAPI,int32 LatestIndex=INDEX_NONE,bool bShouldVisualizeScale=false,bool bShouldVisualizeTangents=true)
```

[Разбор связанной реализации](symbols-0584.md#sym-583707)

Комментарий исходника

```
Visualize a spline within the editor viewport.
```

<a id="sym-583710"></a>

## PCG::EditorMode::Scene::Visualize::SplineTangent

Plugins/PCG/Source/PCGEditor/Private/EditorMode/Tools/Helpers/PCGEdModeSceneVisualizeHelpers.h, строка 16 · prototype

```
void PCG::EditorMode::Scene::Visualize::SplineTangent(const USplineComponent & Spline,IToolsContextRenderAPI & RenderAPI,const int32 SplinePointIndex)
```

[Разбор связанной реализации](symbols-0584.md#sym-583708)

Комментарий исходника

```
Visualize a spline tangent within the editor viewport.
```

<a id="sym-583711"></a>

## UE::PCG::EditorMode::Spline::CreateComponent

Plugins/PCG/Source/PCGEditor/Private/EditorMode/Tools/Helpers/PCGEdModeSplineHelpers.cpp, строка 15 · function

```
USplineComponent * UE::PCG::EditorMode::Spline::CreateComponent(AActor * Actor,const FName ComponentName,const USplineComponent * TemplateComponent,const bool bTransactional)
```

AST · строки 15–53

```
21 Если (!ensure(Actor && !ComponentName.IsNone()))
23   Возвращает nullptr
26 Если (bTransactional)
28   Вызывает Actor->Modify()
31 Объявляет — const FName Name = MakeUniqueObjectName(Actor, TemplateComponent ? TemplateComponent->StaticClass() : USplineComponent::StaticClass(), ComponentName);
33 Объявляет — USplineComponent* Spline = nullptr;
34 Объявляет — const EObjectFlags Flags = RF_Transient | (bTransactional ? RF_Transactional : RF_NoFlags);
35 Если (TemplateComponent)
37   Записывает в Spline значение DuplicateObject<USplineComponent>(TemplateComponent, Actor, Name)
38   Вызывает Spline->SetFlags(Flags)
40 Иначе
42   Записывает в Spline значение NewObject<USplineComponent>(Actor, USplineComponent::StaticClass(), Name, Flags)
45 Вызывает Spline->SetFlags(RF_Transient)
46 Вызывает Spline->ComponentTags.Add(Tags::ToolGeneratedTag)
47 Вызывает Actor->AddInstanceComponent(Spline)
48 Вызывает Spline->RegisterComponent()
49 Вызывает Spline->ResetRelativeTransform()
50 Вызывает Actor->PostEditChange()
52 Возвращает Spline
```

<a id="sym-583712"></a>

## UE::PCG::EditorMode::Spline::CreateWorkingComponent

Plugins/PCG/Source/PCGEditor/Private/EditorMode/Tools/Helpers/PCGEdModeSplineHelpers.cpp, строка 55 · function

```
USplineComponent * UE::PCG::EditorMode::Spline::CreateWorkingComponent(AActor * Actor)
```

Возвращает результат CreateComponent с аргументами Actor, DefaultWorkingSplineName, /*TemplateComponent=*/nullptr, /*bTransactional=*/false. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 55–58

```
57 Возвращает CreateComponent(Actor, DefaultWorkingSplineName, /*TemplateComponent=*/nullptr, /*bTransactional=*/false)
```

<a id="sym-583713"></a>

## UE::PCG::EditorMode::Spline::Find

Plugins/PCG/Source/PCGEditor/Private/EditorMode/Tools/Helpers/PCGEdModeSplineHelpers.cpp, строка 60 · function

```
USplineComponent * UE::PCG::EditorMode::Spline::Find(const AActor * Actor,const int32 TargetIndex)
```

AST · строки 60–79

```
62 Если (!ensure(Actor))
64   Возвращает nullptr
67 Объявляет — TInlineComponentArray<USplineComponent*> SplineComponents;
68 Вызывает Actor->GetComponents<USplineComponent>(SplineComponents)
69 Если (SplineComponents.IsValidIndex(TargetIndex))
71   Возвращает SplineComponents[TargetIndex]
73 Иначе
73   Если (!SplineComponents.IsEmpty())
75     Возвращает SplineComponents[0]
78 Возвращает nullptr
```

<a id="sym-583714"></a>

## UE::PCG::EditorMode::Spline::CopySplinePoints

Plugins/PCG/Source/PCGEditor/Private/EditorMode/Tools/Helpers/PCGEdModeSplineHelpers.cpp, строка 81 · function

```
void UE::PCG::EditorMode::Spline::CopySplinePoints(const USplineComponent & Source,USplineComponent & Destination,const bool bTransactional)
```

AST · строки 81–111

```
83 Если (bTransactional)
85   Вызывает Destination.Modify()
88 Вызывает Destination.ClearSplinePoints()
89 Записывает в Destination.bSplineHasBeenEdited значение true
95 Объявляет — const int32 NumSplinePoints = Source.GetNumberOfSplinePoints();
96 Цикл — for (int32 SplinePointIndex = 0; SplinePointIndex < NumSplinePoints; ++SplinePointIndex)
98   Вызывает Destination.AddSplinePoint(Source.GetLocationAtSplinePoint(SplinePointIndex, ESplineCoordinateSpace::World), ESplineCoordinateSpace::World, false)
100   Вызывает Destination.SetUpVectorAtSplinePoint(SplinePointIndex, Source.GetUpVectorAtSplinePoint(SplinePointIndex, ESplineCoordinateSpace::World), ESplineCoordinateSpace::World, false)
102   Вызывает Destination.SetTangentsAtSplinePoint(SplinePointIndex, Source.GetArriveTangentAtSplinePoint(SplinePointIndex, ESplineCoordinateSpace::World), Source.GetLeaveTangentAtSplinePoint(SplinePointIndex, ESplineCoordinateSpace::World), ESplineCoordinateSpace::World, false)
106   Вызывает Destination.SetSplinePointType(SplinePointIndex, Source.GetSplinePointType(SplinePointIndex), false)
109 Вызывает Destination.SetClosedLoop(Source.IsClosedLoop())
110 Вызывает Destination.UpdateSpline()
```

<a id="sym-583715"></a>

## UE::PCG::EditorMode::Spline::CreateComponent

Plugins/PCG/Source/PCGEditor/Private/EditorMode/Tools/Helpers/PCGEdModeSplineHelpers.h, строка 12 · prototype

```
USplineComponent * UE::PCG::EditorMode::Spline::CreateComponent(AActor * Actor,FName ComponentName,const USplineComponent * TemplateComponent=nullptr,const bool bTransactional=false)
```

[Разбор связанной реализации](symbols-0584.md#sym-583711)

<a id="sym-583716"></a>

## UE::PCG::EditorMode::Spline::CreateWorkingComponent

Plugins/PCG/Source/PCGEditor/Private/EditorMode/Tools/Helpers/PCGEdModeSplineHelpers.h, строка 18 · prototype

```
USplineComponent * UE::PCG::EditorMode::Spline::CreateWorkingComponent(AActor * Actor)
```

[Разбор связанной реализации](symbols-0584.md#sym-583712)

<a id="sym-583717"></a>

## UE::PCG::EditorMode::Spline::Find

Plugins/PCG/Source/PCGEditor/Private/EditorMode/Tools/Helpers/PCGEdModeSplineHelpers.h, строка 20 · prototype

```
USplineComponent * UE::PCG::EditorMode::Spline::Find(const AActor * Actor,const int32 TargetIndex=INDEX_NONE)
```

[Разбор связанной реализации](symbols-0584.md#sym-583713)

<a id="sym-583718"></a>

## UE::PCG::EditorMode::Spline::CopySplinePoints

Plugins/PCG/Source/PCGEditor/Private/EditorMode/Tools/Helpers/PCGEdModeSplineHelpers.h, строка 22 · prototype

```
void UE::PCG::EditorMode::Spline::CopySplinePoints(const USplineComponent & Source,USplineComponent & Destination,const bool bTransactional=false)
```

[Разбор связанной реализации](symbols-0584.md#sym-583714)

<a id="sym-583719"></a>

## PCGDrawSplineTool::CommandChange::FSplineCommandChange::FSplineCommandChange

Plugins/PCG/Source/PCGEditor/Private/EditorMode/Tools/Line/PCGDrawSplineTool.cpp, строка 30 · function

```
PCGDrawSplineTool::CommandChange::FSplineCommandChange::FSplineCommandChange(USplineComponent * InWorkingSpline)
```

AST · строки 30–31

```
31 Инициализирует — : WorkingSpline(InWorkingSpline)
31 Пустое тело функции.
```

<a id="sym-583720"></a>

## PCGDrawSplineTool::CommandChange::FSplineCommandChange::Apply

Plugins/PCG/Source/PCGEditor/Private/EditorMode/Tools/Line/PCGDrawSplineTool.cpp, строка 34 · function

```
void PCGDrawSplineTool::CommandChange::FSplineCommandChange::Apply(UObject * Object)
```

AST · строки 34–42

```
36 Если (!ensure(Object && Object->IsA<UPCGDrawSplineToolBase>() && WorkingSpline))
38   Завершает вызов без значения
41 Вызывает Apply(*WorkingSpline)
```

<a id="sym-583721"></a>

## PCGDrawSplineTool::CommandChange::FSplineCommandChange::Revert

Plugins/PCG/Source/PCGEditor/Private/EditorMode/Tools/Line/PCGDrawSplineTool.cpp, строка 44 · function

```
void PCGDrawSplineTool::CommandChange::FSplineCommandChange::Revert(UObject * Object)
```

AST · строки 44–52

```
46 Если (!ensure(Object && Object->IsA<UPCGDrawSplineToolBase>() && WorkingSpline))
48   Завершает вызов без значения
51 Вызывает Revert(*WorkingSpline)
```

<a id="sym-583722"></a>

## PCGDrawSplineTool::CommandChange::FSplineCommandChange::Apply

Plugins/PCG/Source/PCGEditor/Private/EditorMode/Tools/Line/PCGDrawSplineTool.cpp, строка 55 · prototype

```
void PCGDrawSplineTool::CommandChange::FSplineCommandChange::Apply(USplineComponent & Spline)
```

Явное объявление · строки 55–55

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-583723"></a>

## PCGDrawSplineTool::CommandChange::FSplineCommandChange::Revert

Plugins/PCG/Source/PCGEditor/Private/EditorMode/Tools/Line/PCGDrawSplineTool.cpp, строка 56 · prototype

```
void PCGDrawSplineTool::CommandChange::FSplineCommandChange::Revert(USplineComponent & Spline)
```

Явное объявление · строки 56–56

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-583724"></a>

## PCGDrawSplineTool::CommandChange::FSimplePointInsertionChange::FSimplePointInsertionChange

Plugins/PCG/Source/PCGEditor/Private/EditorMode/Tools/Line/PCGDrawSplineTool.cpp, строка 66 · function

```
PCGDrawSplineTool::CommandChange::FSimplePointInsertionChange::FSimplePointInsertionChange(USplineComponent * InWorkingSpline,const FVector & HitLocationIn,const FVector & UpVectorIn)
```

AST · строки 66–72

```
70 Инициализирует — : FSplineCommandChange(InWorkingSpline) , HitLocation(HitLocationIn) , UpVector(UpVectorIn)
72 Пустое тело функции.
```

<a id="sym-583725"></a>

## PCGDrawSplineTool::CommandChange::FSimplePointInsertionChange::Apply

Plugins/PCG/Source/PCGEditor/Private/EditorMode/Tools/Line/PCGDrawSplineTool.cpp, строка 74 · function

```
void PCGDrawSplineTool::CommandChange::FSimplePointInsertionChange::Apply(USplineComponent & Spline)
```

AST · строки 74–79

```
76 Вызывает Spline.AddSplinePoint(HitLocation, ESplineCoordinateSpace::World, false)
77 Объявляет — const int32 PointIndex = Spline.GetNumberOfSplinePoints() - 1;
78 Вызывает Spline.SetUpVectorAtSplinePoint(PointIndex, UpVector, ESplineCoordinateSpace::World, true)
```

<a id="sym-583726"></a>

## PCGDrawSplineTool::CommandChange::FSimplePointInsertionChange::Revert

Plugins/PCG/Source/PCGEditor/Private/EditorMode/Tools/Line/PCGDrawSplineTool.cpp, строка 81 · function

```
void PCGDrawSplineTool::CommandChange::FSimplePointInsertionChange::Revert(USplineComponent & Spline)
```

AST · строки 81–87

```
83 Если (Spline.GetNumberOfSplinePoints() > 0)
85   Вызывает Spline.RemoveSplinePoint(Spline.GetNumberOfSplinePoints() - 1, true)
```

<a id="sym-583727"></a>

## PCGDrawSplineTool::CommandChange::FSimplePointInsertionChange::ToString

Plugins/PCG/Source/PCGEditor/Private/EditorMode/Tools/Line/PCGDrawSplineTool.cpp, строка 89 · function

```
FString PCGDrawSplineTool::CommandChange::FSimplePointInsertionChange::ToString() const
```

Возвращает результат TEXT с аргументами "FSimplePointInsertionChange". Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 89–92

```
91 Возвращает TEXT("FSimplePointInsertionChange")
```

<a id="sym-583728"></a>

## PCGDrawSplineTool::CommandChange::FTangentPointInsertionChange::FTangentPointInsertionChange

Plugins/PCG/Source/PCGEditor/Private/EditorMode/Tools/Line/PCGDrawSplineTool.cpp, строка 103 · function

```
PCGDrawSplineTool::CommandChange::FTangentPointInsertionChange::FTangentPointInsertionChange(USplineComponent * InWorkingSpline,const FVector & HitLocationIn,const FVector & UpVectorIn,const FVector & TangentIn)
```

AST · строки 103–110

```
107 Инициализирует — : FSplineCommandChange(InWorkingSpline) , HitLocation(HitLocationIn) , UpVector(UpVectorIn) , Tangent(TangentIn)
110 Пустое тело функции.
```

<a id="sym-583729"></a>

## PCGDrawSplineTool::CommandChange::FTangentPointInsertionChange::Apply

Plugins/PCG/Source/PCGEditor/Private/EditorMode/Tools/Line/PCGDrawSplineTool.cpp, строка 112 · function

```
void PCGDrawSplineTool::CommandChange::FTangentPointInsertionChange::Apply(USplineComponent & Spline)
```

AST · строки 112–118

```
114 Вызывает Spline.AddSplinePoint(HitLocation, ESplineCoordinateSpace::World, false)
115 Объявляет — const int32 PointIndex = Spline.GetNumberOfSplinePoints() - 1;
116 Вызывает Spline.SetUpVectorAtSplinePoint(PointIndex, UpVector, ESplineCoordinateSpace::World, false)
117 Вызывает Spline.SetTangentAtSplinePoint(PointIndex, Tangent, ESplineCoordinateSpace::World, true)
```

<a id="sym-583730"></a>

## PCGDrawSplineTool::CommandChange::FTangentPointInsertionChange::Revert

Plugins/PCG/Source/PCGEditor/Private/EditorMode/Tools/Line/PCGDrawSplineTool.cpp, строка 120 · function

```
void PCGDrawSplineTool::CommandChange::FTangentPointInsertionChange::Revert(USplineComponent & Spline)
```

AST · строки 120–126

```
122 Если (ensure(Spline.GetNumberOfSplinePoints() > 0))
124   Вызывает Spline.RemoveSplinePoint(Spline.GetNumberOfSplinePoints() - 1, true)
```

<a id="sym-583731"></a>

## PCGDrawSplineTool::CommandChange::FTangentPointInsertionChange::ToString

Plugins/PCG/Source/PCGEditor/Private/EditorMode/Tools/Line/PCGDrawSplineTool.cpp, строка 128 · function

```
FString PCGDrawSplineTool::CommandChange::FTangentPointInsertionChange::ToString() const
```

Возвращает результат TEXT с аргументами "FTangentPointInsertionChange". Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 128–131

```
130 Возвращает TEXT("FTangentPointInsertionChange")
```

<a id="sym-583732"></a>

## PCGDrawSplineTool::CommandChange::FFreeDrawStrokeChange::FFreeDrawStrokeChange

Plugins/PCG/Source/PCGEditor/Private/EditorMode/Tools/Line/PCGDrawSplineTool.cpp, строка 143 · function

```
PCGDrawSplineTool::CommandChange::FFreeDrawStrokeChange::FFreeDrawStrokeChange(USplineComponent * InWorkingSpline,const TArray<FVector> & HitLocationsIn,const TArray<FVector> & UpVectorsIn)
```

AST · строки 143–156

```
146 Инициализирует — : FSplineCommandChange(InWorkingSpline) , HitLocations(HitLocationsIn) , UpVectors(UpVectorsIn)
150 Если (!ensure(HitLocations.Num() == UpVectors.Num()))
152   Объявляет — const int32 Num = FMath::Min(HitLocations.Num(), UpVectors.Num());
153   Вызывает HitLocations.SetNum(Num)
154   Вызывает UpVectors.SetNum(Num)
```

<a id="sym-583733"></a>

## PCGDrawSplineTool::CommandChange::FFreeDrawStrokeChange::Apply

Plugins/PCG/Source/PCGEditor/Private/EditorMode/Tools/Line/PCGDrawSplineTool.cpp, строка 158 · function

```
void PCGDrawSplineTool::CommandChange::FFreeDrawStrokeChange::Apply(USplineComponent & Spline)
```

AST · строки 158–167

```
160 Цикл — for (int32 i = 0; i < HitLocations.Num(); ++i)
162   Вызывает Spline.AddSplinePoint(HitLocations[i], ESplineCoordinateSpace::World, false)
163   Объявляет — const int32 PointIndex = Spline.GetNumberOfSplinePoints() - 1;
164   Вызывает Spline.SetUpVectorAtSplinePoint(PointIndex, UpVectors[i], ESplineCoordinateSpace::World, false)
166 Вызывает Spline.UpdateSpline()
```

<a id="sym-583734"></a>

## PCGDrawSplineTool::CommandChange::FFreeDrawStrokeChange::Revert

Plugins/PCG/Source/PCGEditor/Private/EditorMode/Tools/Line/PCGDrawSplineTool.cpp, строка 169 · function

```
void PCGDrawSplineTool::CommandChange::FFreeDrawStrokeChange::Revert(USplineComponent & Spline)
```

AST · строки 169–186

```
172 Если (HitLocations.Num() - Spline.GetNumberOfSplinePoints() <= 1)
175   Вызывает Spline.SetSplinePoints({}, ESplineCoordinateSpace::World, /*bUpdateSpline=*/true)
177 Иначе
179   Цикл — for (int32 i = 0; i < HitLocations.Num(); ++i)
181     Вызывает Spline.RemoveSplinePoint(Spline.GetNumberOfSplinePoints() - 1, /*bUpdateSpline=*/false)
184   Вызывает Spline.UpdateSpline()
```

<a id="sym-583735"></a>

## PCGDrawSplineTool::CommandChange::FFreeDrawStrokeChange::ToString

Plugins/PCG/Source/PCGEditor/Private/EditorMode/Tools/Line/PCGDrawSplineTool.cpp, строка 188 · function

```
FString PCGDrawSplineTool::CommandChange::FFreeDrawStrokeChange::ToString() const
```

Возвращает результат TEXT с аргументами "FFreeDrawStrokeChange". Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 188–191

```
190 Возвращает TEXT("FFreeDrawStrokeChange")
```

<a id="sym-583736"></a>

## UPCGInteractiveToolSettings_SplineBase::IsWorkingActorCompatibleInternal

Plugins/PCG/Source/PCGEditor/Private/EditorMode/Tools/Line/PCGDrawSplineTool.cpp, строка 209 · function

```
bool UPCGInteractiveToolSettings_SplineBase::IsWorkingActorCompatibleInternal(const AActor * InActor) const
```

AST · строки 209–213

```
212 Возвращает InActor && InActor->GetRootComponent()
```

<a id="sym-583737"></a>

## UPCGInteractiveToolSettings_SplineBase::UPCGInteractiveToolSettings_SplineBase

Plugins/PCG/Source/PCGEditor/Private/EditorMode/Tools/Line/PCGDrawSplineTool.cpp, строка 215 · function

```
UPCGInteractiveToolSettings_SplineBase::UPCGInteractiveToolSettings_SplineBase()
```

AST · строки 215–224

```
216 Инициализирует — : SplineName(GetDefault<UPCGEditorModeSettings>()->DefaultNewSplineComponentName)
218 Объявляет — TInstancedStruct<FPCGRaycastFilterRule_Landscape> LandscapeRule = TInstancedStruct<FPCGRaycastFilterRule_Landscape>::Make();
219 Объявляет — TInstancedStruct<FPCGRaycastFilterRule_Meshes> MeshesRule = TInstancedStruct<FPCGRaycastFilterRule_Meshes>::Make();
220 Объявляет — TInstancedStruct<FPCGRaycastFilterRule_IgnorePCGGeneratedComponents> IgnorePCGGeneratedComponentsRule = TInstancedStruct<FPCGRaycastFilterRule_IgnorePCGGeneratedComponents>::Make();
221 Вызывает RaycastRuleCollection.RaycastRules.Add(LandscapeRule)
222 Вызывает RaycastRuleCollection.RaycastRules.Add(MeshesRule)
223 Вызывает RaycastRuleCollection.RaycastRules.Add(IgnorePCGGeneratedComponentsRule)
```

<a id="sym-583738"></a>

## UPCGInteractiveToolSettings_SplineBase::GetWorkingSplineComponent

Plugins/PCG/Source/PCGEditor/Private/EditorMode/Tools/Line/PCGDrawSplineTool.cpp, строка 226 · function

```
USplineComponent * UPCGInteractiveToolSettings_SplineBase::GetWorkingSplineComponent(FName DataInstanceIdentifier) const
```

AST · строки 226–234

```
228 Если (const FPCGInteractiveToolWorkingData_Spline* ToolData = GetTypedWorkingData<FPCGInteractiveToolWorkingData_Spline>(DataInstanceIdentifier))
230   Возвращает ToolData->GetSplineComponent()
233 Возвращает nullptr
```

<a id="sym-583739"></a>

## UPCGInteractiveToolSettings_SplineBase::GetWorkingSplineComponents

Plugins/PCG/Source/PCGEditor/Private/EditorMode/Tools/Line/PCGDrawSplineTool.cpp, строка 236 · function

```
TArray<USplineComponent * > UPCGInteractiveToolSettings_SplineBase::GetWorkingSplineComponents() const
```

AST · строки 236–250

```
238 Объявляет — TArray<USplineComponent*> Result;
240 Объявляет — TArray<FName> AllWorkingDataInstanceNames = GetDataInstanceNamesForGraph();
241 Перебор — for(const FName& DataInstanceIdentifier : AllWorkingDataInstanceNames)
243   Если (USplineComponent* WorkingSplineComponent = GetWorkingSplineComponent(DataInstanceIdentifier))
245     Вызывает Result.Add(WorkingSplineComponent)
249 Возвращает Result
```

<a id="sym-583740"></a>

## UPCGInteractiveToolSettings_Spline::StaticGetToolTag

Plugins/PCG/Source/PCGEditor/Private/EditorMode/Tools/Line/PCGDrawSplineTool.cpp, строка 252 · function

```
FName UPCGInteractiveToolSettings_Spline::StaticGetToolTag()
```

AST · строки 252–255

```
254 Возвращает PCGDrawSplineTool::Constants::SplineToolTag
```

<a id="sym-583741"></a>

## UPCGInteractiveToolSettings_Spline::GetWorkingDataType

Plugins/PCG/Source/PCGEditor/Private/EditorMode/Tools/Line/PCGDrawSplineTool.cpp, строка 257 · function

```
const UScriptStruct * UPCGInteractiveToolSettings_Spline::GetWorkingDataType() const
```

Возвращает результат FPCGInteractiveToolWorkingData_Spline::StaticStruct без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 257–260

```
259 Возвращает FPCGInteractiveToolWorkingData_Spline::StaticStruct()
```

<a id="sym-583742"></a>

## UPCGInteractiveToolSettings_Spline::GetToolTag

Plugins/PCG/Source/PCGEditor/Private/EditorMode/Tools/Line/PCGDrawSplineTool.cpp, строка 262 · function

```
FName UPCGInteractiveToolSettings_Spline::GetToolTag() const
```

Возвращает результат StaticGetToolTag без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 262–265

```
264 Возвращает StaticGetToolTag()
```

<a id="sym-583743"></a>

## UPCGInteractiveToolSettings_Spline::PostWorkingDataInitialized

Plugins/PCG/Source/PCGEditor/Private/EditorMode/Tools/Line/PCGDrawSplineTool.cpp, строка 267 · function

```
void UPCGInteractiveToolSettings_Spline::PostWorkingDataInitialized(FPCGInteractiveToolWorkingData * WorkingData) const
```

AST · строки 267–273

```
269 Если (USplineComponent* SplineComponent = GetWorkingSplineComponent(DataInstance))
271   Вызывает SplineComponent->SetClosedLoop(bClosedSpline)
```

<a id="sym-583744"></a>

## UPCGInteractiveToolSettings_SplineSurface::StaticGetToolTag

Plugins/PCG/Source/PCGEditor/Private/EditorMode/Tools/Line/PCGDrawSplineTool.cpp, строка 275 · function

```
FName UPCGInteractiveToolSettings_SplineSurface::StaticGetToolTag()
```

AST · строки 275–278

```
277 Возвращает PCGDrawSplineTool::Constants::SplineSurfaceToolTag
```

<a id="sym-583745"></a>

## UPCGInteractiveToolSettings_SplineSurface::GetWorkingDataType

Plugins/PCG/Source/PCGEditor/Private/EditorMode/Tools/Line/PCGDrawSplineTool.cpp, строка 280 · function

```
const UScriptStruct * UPCGInteractiveToolSettings_SplineSurface::GetWorkingDataType() const
```

Возвращает результат FPCGInteractiveToolWorkingData_SplineSurface::StaticStruct без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 280–283

```
282 Возвращает FPCGInteractiveToolWorkingData_SplineSurface::StaticStruct()
```

<a id="sym-583746"></a>

## UPCGInteractiveToolSettings_SplineSurface::GetToolTag

Plugins/PCG/Source/PCGEditor/Private/EditorMode/Tools/Line/PCGDrawSplineTool.cpp, строка 285 · function

```
FName UPCGInteractiveToolSettings_SplineSurface::GetToolTag() const
```

Возвращает результат StaticGetToolTag без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 285–288

```
287 Возвращает StaticGetToolTag()
```

<a id="sym-583747"></a>

## UPCGInteractiveToolSettings_Spline::OnPropertyModified

Plugins/PCG/Source/PCGEditor/Private/EditorMode/Tools/Line/PCGDrawSplineTool.cpp, строка 290 · function

```
void UPCGInteractiveToolSettings_Spline::OnPropertyModified(UObject * Object,FProperty * Property)
```

AST · строки 290–304

```
292 Вызывает Super::OnPropertyModified(Object, Property)
294 Если (Object == this && Property->GetFName() == GET_MEMBER_NAME_CHECKED(UPCGInteractiveToolSettings_Spline, bClosedSpline))
296   Если (USplineComponent* SplineComponent = GetWorkingSplineComponent(DataInstance))
298     Вызывает SplineComponent->SetClosedLoop(bClosedSpline, true)
300     Объявляет — FPropertyChangedEvent Event(nullptr);
301     Вызывает FCoreUObjectDelegates::OnObjectPropertyChanged.Broadcast(SplineComponent, Event)
```

<a id="sym-583748"></a>

## UPCGDrawSplineToolBase::Setup

Plugins/PCG/Source/PCGEditor/Private/EditorMode/Tools/Line/PCGDrawSplineTool.cpp, строка 306 · function

```
void UPCGDrawSplineToolBase::Setup()
```

AST · строки 306–325

```
308 Объявляет — using namespace PCGDrawSplineTool;
310 Вызывает Super::Setup()
312 Объявляет — UPCGInteractiveToolSettings_SplineBase* ToolSettings = GetSplineSettings();
314 Записывает в ClickOrDragBehavior значение NewObject<USingleClickOrDragInputBehavior>()
315 Вызывает ClickOrDragBehavior->Initialize(this, this)
316 Вызывает AddInputBehavior(ClickOrDragBehavior)
318 Записывает в CachedRayParams значение { .World = GetWorld(), .FilterRuleCollection = &ToolSettings->RaycastRuleCollection, .CameraState = &CachedCameraState, .bHitGroundPlanes = &ToolSettings->bHitGroundPlanes }
```

<a id="sym-583749"></a>

## UPCGDrawSplineToolBase::Shutdown

Plugins/PCG/Source/PCGEditor/Private/EditorMode/Tools/Line/PCGDrawSplineTool.cpp, строка 327 · function

```
void UPCGDrawSplineToolBase::Shutdown(const EToolShutdownType ShutdownType)
```

AST · строки 327–333

```
330 Вызывает UE::PCG::EditorMode::Tool::Shutdown(this, ShutdownType)
332 Вызывает Super::Shutdown(ShutdownType)
```

<a id="sym-583750"></a>

## UPCGDrawSplineToolBase::AddSplinePoint

Plugins/PCG/Source/PCGEditor/Private/EditorMode/Tools/Line/PCGDrawSplineTool.cpp, строка 335 · function

```
void UPCGDrawSplineToolBase::AddSplinePoint(const FVector & HitLocation,const FVector & HitNormal) const
```

AST · строки 335–377

```
337 Объявляет — using namespace PCGDrawSplineTool;
339 Объявляет — UPCGInteractiveToolSettings_SplineBase* ToolSettings = GetSplineSettings();
341 Объявляет — USplineComponent* WorkingSpline = ToolSettings->GetWorkingSplineComponent(ToolSettings->DataInstance);
342 Если (!WorkingSpline)
344   Завершает вызов без значения
347 Объявляет — const int32 NumSplinePoints = WorkingSpline->GetNumberOfSplinePoints();
348 Объявляет — const FVector NewNormal = GetNewPointNormal(HitNormal);
350 Объявляет — FVector FinalLocation = HitLocation;
351 Выбор ветви — switch (ToolSettings->Settings.OffsetMode)
353   Ветка EPCGToolDrawTargetOffset::DistanceOffset
354     Вызывает check(HitNormal.IsNormalized())
355     Обновляет FinalLocation операцией += с ToolSettings->Settings.OffsetDistance * NewNormal
356     Выходит из ближайшего цикла или switch — break;
357   Ветка EPCGToolDrawTargetOffset::ExplicitOffset
358     Обновляет FinalLocation операцией += с ToolSettings->Settings.OffsetVector
359     Выходит из ближайшего цикла или switch — break;
360   Ветка default
361   Ветка EPCGToolDrawTargetOffset::HitLocation
362     Выходит из ближайшего цикла или switch — break;
365 Вызывает WorkingSpline->AddSplinePoint(FinalLocation, ESplineCoordinateSpace::World, /*bUpdate=*/false)
366 Вызывает WorkingSpline->SetUpVectorAtSplinePoint(NumSplinePoints, NewNormal, ESplineCoordinateSpace::World, /*bUpdate=*/true)
368 Объявляет — FPropertyChangedEvent EmptyPropertyChangedEvent(nullptr);
369 Если (UE::PCG::EditorMode::Tool::CVarCommitPropertyChangedEventOnTimer.GetValueOnAnyThread())
371   Вызывает ToolSettings->PropertyChangedEventQueue.Add(WorkingSpline, EmptyPropertyChangedEvent)
373 Иначе
375   Вызывает FCoreUObjectDelegates::OnObjectPropertyChanged.Broadcast(WorkingSpline, EmptyPropertyChangedEvent)
```

<a id="sym-583751"></a>

## UPCGDrawSplineToolBase::GetNewPointNormal

Plugins/PCG/Source/PCGEditor/Private/EditorMode/Tools/Line/PCGDrawSplineTool.cpp, строка 379 · function

```
FVector UPCGDrawSplineToolBase::GetNewPointNormal(const FVector & HitNormal) const
```

AST · строки 379–416

```
381 Объявляет — UPCGInteractiveToolSettings_SplineBase* ToolSettings = GetSplineSettings();
383 Объявляет — USplineComponent* WorkingSpline = ToolSettings->GetWorkingSplineComponent(ToolSettings->DataInstance);
384 Объявляет — const int32 NumSplinePoints = WorkingSpline->GetNumberOfSplinePoints();
385 Выбор ветви — switch (ToolSettings->Settings.NormalMode)
387   Ветка EPCGToolDrawTargetNormal::AlignToPrevious
389     Если (NumSplinePoints == 1)
396       Объявляет — const FVector LocalUpVector = WorkingSpline->GetRotationAtSplinePoint(0, ESplineCoordinateSpace::Local).RotateVector(WorkingSpline->DefaultUpVector);
397       Возвращает WorkingSpline->GetComponentTransform().TransformVectorNoScale(LocalUpVector)
399     Иначе
399       Если (NumSplinePoints > 1)
401         Возвращает WorkingSpline->GetUpVectorAtSplinePoint(NumSplinePoints - 1, ESplineCoordinateSpace::World)
403       Иначе
405         Возвращает HitNormal
408   Ветка EPCGToolDrawTargetNormal::WorldUp
409     Возвращает FVector::UnitZ()
410   Ветка EPCGToolDrawTargetNormal::Explicit
411     Возвращает ToolSettings->Settings.Normal
412   Ветка default
413   Ветка EPCGToolDrawTargetNormal::HitNormal
414     Возвращает HitNormal
```

<a id="sym-583752"></a>

## UPCGDrawSplineToolBase::IsHitByClick

Plugins/PCG/Source/PCGEditor/Private/EditorMode/Tools/Line/PCGDrawSplineTool.cpp, строка 418 · function

```
FInputRayHit UPCGDrawSplineToolBase::IsHitByClick(const FInputDeviceRay & ClickPosition)
```

AST · строки 418–428

```
420 Объявляет — using namespace UE::PCG::EditorMode::Scene;
422 Если (TOptional<FViewHitResult> Result = ViewportRay(ClickPosition, CachedRayParams))
424   Возвращает Result->ToInputRayHit()
427 Возвращает {}
```

<a id="sym-583753"></a>

## UPCGDrawSplineToolBase::ClearSplineOnFirstInteraction

Plugins/PCG/Source/PCGEditor/Private/EditorMode/Tools/Line/PCGDrawSplineTool.cpp, строка 430 · function

```
void UPCGDrawSplineToolBase::ClearSplineOnFirstInteraction(UPCGInteractiveToolSettings_SplineBase * ToolSettings,const FVector & NewStartingLocation)
```

AST · строки 430–461

```
432 Если (ToolSettings && ToolSettings->DrawMode != PreviousDrawMode)
434   Если (USplineComponent* SplineComponent = ToolSettings->GetWorkingSplineComponent(ToolSettings->DataInstance))
436     Записывает в SplineComponent->bSplineHasBeenEdited значение true
437     Вызывает SplineComponent->ClearSplinePoints(true)
440     Если (ToolSettings->HasSpawnedActor() && SplineComponent->GetOwner() && SplineComponent->GetOwner()->GetRootComponent() != SplineComponent)
442       Вызывает SplineComponent->GetOwner()->GetRootComponent()->SetWorldTransform(FTransform(NewStartingLocation))
445       Объявляет — FPropertyChangedEvent EmptyPropertyChangedEvent(nullptr);
446       Вызывает FCoreUObjectDelegates::OnObjectPropertyChanged.Broadcast(SplineComponent->GetOwner()->GetRootComponent(), EmptyPropertyChangedEvent)
449     Вызывает SplineComponent->SetWorldTransform(FTransform(NewStartingLocation))
451     Объявляет — FPropertyChangedEvent EmptyPropertyChangedEvent(nullptr);
452     Вызывает FCoreUObjectDelegates::OnObjectPropertyChanged.Broadcast(SplineComponent, EmptyPropertyChangedEvent)
456   Если (ToolSettings->DrawMode != EPCGDrawSplineDrawMode::FreeDraw)
458     Записывает в PreviousDrawMode значение ToolSettings->DrawMode
```

<a id="sym-583754"></a>

## UPCGDrawSplineToolBase::OnClicked

Plugins/PCG/Source/PCGEditor/Private/EditorMode/Tools/Line/PCGDrawSplineTool.cpp, строка 463 · function

```
void UPCGDrawSplineToolBase::OnClicked(const FInputDeviceRay & ClickPosition)
```

AST · строки 463–510

```
465 Объявляет — using namespace PCGDrawSplineTool;
467 Если (TOptional<Scene::FViewHitResult> Result = Scene::ViewportRay(ClickPosition, CachedRayParams))
469   Объявляет — UPCGInteractiveToolSettings_SplineBase* ToolSettings = GetSplineSettings();
470   Вызывает ClearSplineOnFirstInteraction(ToolSettings, Result->ImpactPosition)
472   Объявляет — USplineComponent* WorkingSpline = ToolSettings->GetWorkingSplineComponent(ToolSettings->DataInstance);
473   Выбор ветви — switch (ToolSettings->DrawMode)
475     Ветка EPCGDrawSplineDrawMode::ClickAutoTangent
476     Ветка EPCGDrawSplineDrawMode::FreeDraw
478       Вызывает AddSplinePoint(Result->ImpactPosition, Result->ImpactNormal)
480       Объявляет — const int32 PointIndex = WorkingSpline->GetNumberOfSplinePoints() - 1;
481       Вызывает GetToolManager()->EmitObjectChange(this, MakeUnique<CommandChange::FSimplePointInsertionChange>( WorkingSpline, Result->ImpactPosition, WorkingSpline->GetUpVectorAtSplinePoint(PointIndex, ESplineCoordinateSpace::World)), Constants::AddPointTransactionName)
487       Выходит из ближайшего цикла или switch — break;
489     Ветка EPCGDrawSplineDrawMode::TangentDrag
491       Вызывает AddSplinePoint(Result->ImpactPosition, Result->ImpactNormal)
493       Объявляет — const int32 PointIndex = WorkingSpline->GetNumberOfSplinePoints() - 1;
494       Вызывает WorkingSpline->SetTangentAtSplinePoint(PointIndex, FVector::Zero(), ESplineCoordinateSpace::World, true)
498       Вызывает GetToolManager()->EmitObjectChange( this, MakeUnique<CommandChange::FTangentPointInsertionChange>( WorkingSpline, Result->ImpactPosition, WorkingSpline->GetUpVectorAtSplinePoint(PointIndex, ESplineCoordinateSpace::World), FVector::Zero()), Constants::AddPointTransactionName)
506       Выходит из ближайшего цикла или switch — break;
```

<a id="sym-583755"></a>

## UPCGDrawSplineToolBase::CanBeginClickDragSequence

Plugins/PCG/Source/PCGEditor/Private/EditorMode/Tools/Line/PCGDrawSplineTool.cpp, строка 512 · function

```
FInputRayHit UPCGDrawSplineToolBase::CanBeginClickDragSequence(const FInputDeviceRay & DragPosition)
```

AST · строки 512–521

```
514 Объявляет — using namespace UE::PCG::EditorMode::Scene;
515 Если (TOptional<FViewHitResult> Result = ViewportRay(DragPosition, CachedRayParams))
517   Возвращает Result->ToInputRayHit()
520 Возвращает {}
```

<a id="sym-583756"></a>

## UPCGDrawSplineToolBase::OnClickPress

Plugins/PCG/Source/PCGEditor/Private/EditorMode/Tools/Line/PCGDrawSplineTool.cpp, строка 523 · function

```
void UPCGDrawSplineToolBase::OnClickPress(const FInputDeviceRay & ClickPosition)
```

AST · строки 523–541

```
525 Объявляет — using namespace UE::PCG::EditorMode::Scene;
526 Если (TOptional<FViewHitResult> Result = ViewportRay(ClickPosition, CachedRayParams))
530   Объявляет — UPCGInteractiveToolSettings_SplineBase* ToolSettings = GetSplineSettings();
531   Вызывает ClearSplineOnFirstInteraction(ToolSettings, Result->ImpactPosition)
533   Вызывает AddSplinePoint(Result->ImpactPosition, Result->ImpactNormal)
535   Если (ToolSettings->DrawMode == EPCGDrawSplineDrawMode::FreeDraw)
538     Записывает в FreeDrawStrokeStartIndex значение ToolSettings->GetWorkingSplineComponent(ToolSettings->DataInstance)->GetNumberOfSplinePoints() - 1
```

<a id="sym-583757"></a>

## UPCGDrawSplineToolBase::OnClickDrag

Plugins/PCG/Source/PCGEditor/Private/EditorMode/Tools/Line/PCGDrawSplineTool.cpp, строка 543 · function

```
void UPCGDrawSplineToolBase::OnClickDrag(const FInputDeviceRay & DragPosition)
```

AST · строки 543–622

```
545 Объявляет — using namespace UE::PCG::EditorMode::Scene;
547 Объявляет — UPCGInteractiveToolSettings_SplineBase* ToolSettings = GetSplineSettings();
549 Объявляет — USplineComponent* WorkingSpline = ToolSettings->GetWorkingSplineComponent(ToolSettings->DataInstance);
550 Объявляет — const int32 NumSplinePoints = WorkingSpline->GetNumberOfSplinePoints();
551 Если (!ensure(NumSplinePoints > 0))
553   Завершает вызов без значения
556 Если (TOptional<FViewHitResult> Result = ViewportRay(DragPosition, CachedRayParams))
558   Объявляет — const int32 FinalSplinePoint = NumSplinePoints - 1;
559   Выбор ветви — switch (ToolSettings->DrawMode)
561     Ветка EPCGDrawSplineDrawMode::ClickAutoTangent
564       Объявляет — const FVector Normal = GetNewPointNormal(Result->ImpactNormal);
565       Вызывает WorkingSpline->SetLocationAtSplinePoint(FinalSplinePoint, Result->ImpactPosition, ESplineCoordinateSpace::World, false)
566       Вызывает WorkingSpline->SetUpVectorAtSplinePoint(FinalSplinePoint, Normal, ESplineCoordinateSpace::World, true)
568       Выходит из ближайшего цикла или switch — break;
570     Ветка EPCGDrawSplineDrawMode::TangentDrag
573       Объявляет — const FVector LastPoint = WorkingSpline->GetLocationAtSplinePoint(FinalSplinePoint, ESplineCoordinateSpace::World);
574       Объявляет — const FVector Tangent = (Result->ImpactPosition - LastPoint) / FMath::Min(0.5f, GetDefault<ULevelEditorViewportSettings>()->SplineTangentScale);
575       Вызывает WorkingSpline->SetTangentAtSplinePoint(FinalSplinePoint, Tangent, ESplineCoordinateSpace::World, true)
576       Записывает в bDrawTangentForPreviousPoint значение true
577       Выходит из ближайшего цикла или switch — break;
580     Ветка EPCGDrawSplineDrawMode::FreeDraw
586       Если (!bFreeDrawPlacedPreviewPoint)
588         Вызывает AddSplinePoint(Result->ImpactPosition, Result->ImpactNormal)
589         Записывает в bFreeDrawPlacedPreviewPoint значение true
591       Иначе
593         Объявляет — FVector FinalLocation = Result->ImpactPosition;
594         Объявляет — const FVector Normal = GetNewPointNormal(Result->ImpactNormal);
596         Выбор ветви — switch (ToolSettings->Settings.OffsetMode)
598           Ветка EPCGToolDrawTargetOffset::DistanceOffset
599             Вызывает check(Result->ImpactNormal.IsNormalized())
600             Обновляет FinalLocation операцией += с ToolSettings->Settings.OffsetDistance * Normal
601             Выходит из ближайшего цикла или switch — break;
602           Ветка EPCGToolDrawTargetOffset::ExplicitOffset
603             Обновляет FinalLocation операцией += с ToolSettings->Settings.OffsetVector
604             Выходит из ближайшего цикла или switch — break;
605           Ветка default
606           Ветка EPCGToolDrawTargetOffset::HitLocation
607             Выходит из ближайшего цикла или switch — break;
610         Вызывает WorkingSpline->SetLocationAtSplinePoint(FinalSplinePoint, FinalLocation, ESplineCoordinateSpace::World, /*bUpdateSpline=*/false)
611         Вызывает WorkingSpline->SetUpVectorAtSplinePoint(FinalSplinePoint, Normal, ESplineCoordinateSpace::World, /*bUpdateSpline=*/true)
612         Объявляет — const FVector PreviousPoint = WorkingSpline->GetLocationAtSplinePoint(FinalSplinePoint - 1, ESplineCoordinateSpace::World);
613         Если (FVector::DistSquared(FinalLocation, PreviousPoint) >= (ToolSettings->MinPointSpacing * ToolSettings->MinPointSpacing))
615           Вызывает AddSplinePoint(Result->ImpactPosition, Result->ImpactNormal)
618       Выходит из ближайшего цикла или switch — break;
```

<a id="sym-583758"></a>

## UPCGDrawSplineToolBase::OnClickRelease

Plugins/PCG/Source/PCGEditor/Private/EditorMode/Tools/Line/PCGDrawSplineTool.cpp, строка 624 · function

```
void UPCGDrawSplineToolBase::OnClickRelease(const FInputDeviceRay & ReleasePosition)
```

AST · строки 624–629

```
627 Вызывает OnClickDrag(ReleasePosition)
628 Вызывает OnTerminateDragSequence()
```

<a id="sym-583759"></a>

## UPCGDrawSplineToolBase::OnTerminateDragSequence

Plugins/PCG/Source/PCGEditor/Private/EditorMode/Tools/Line/PCGDrawSplineTool.cpp, строка 631 · function

```
void UPCGDrawSplineToolBase::OnTerminateDragSequence()
```

AST · строки 631–692

```
633 Объявляет — using namespace PCGDrawSplineTool;
635 Объявляет — UPCGInteractiveToolSettings_SplineBase* ToolSettings = GetSplineSettings();
636 Объявляет — USplineComponent* WorkingSpline = ToolSettings->GetWorkingSplineComponent(ToolSettings->DataInstance);
638 Вызывает check(WorkingSpline)
640 Записывает в bDrawTangentForPreviousPoint значение false
641 Записывает в bFreeDrawPlacedPreviewPoint значение false
643 Объявляет — const int32 NumSplinePoints = WorkingSpline->GetNumberOfSplinePoints();
644 Объявляет — const int32 PreviousSplinePoint = NumSplinePoints - 1;
646 Вызывает check(PreviousSplinePoint >= 0)
649 Выбор ветви — switch (ToolSettings->DrawMode)
651   Ветка EPCGDrawSplineDrawMode::ClickAutoTangent
653     Вызывает GetToolManager()->EmitObjectChange( this, MakeUnique<CommandChange::FSimplePointInsertionChange>( WorkingSpline, WorkingSpline->GetLocationAtSplinePoint(PreviousSplinePoint, ESplineCoordinateSpace::World), WorkingSpline->GetUpVectorAtSplinePoint(PreviousSplinePoint, ESplineCoordinateSpace::World)), Constants::AddPointTransactionName)
660     Выходит из ближайшего цикла или switch — break;
662   Ветка EPCGDrawSplineDrawMode::TangentDrag
664     Вызывает GetToolManager()->EmitObjectChange( this, MakeUnique<CommandChange::FTangentPointInsertionChange>( WorkingSpline, WorkingSpline->GetLocationAtSplinePoint(PreviousSplinePoint, ESplineCoordinateSpace::World), WorkingSpline->GetUpVectorAtSplinePoint(PreviousSplinePoint, ESplineCoordinateSpace::World), WorkingSpline->GetTangentAtSplinePoint(PreviousSplinePoint, ESplineCoordinateSpace::World)), Constants::AddPointTransactionName)
672     Выходит из ближайшего цикла или switch — break;
675   Ветка EPCGDrawSplineDrawMode::FreeDraw
677     Объявляет — TArray<FVector> HitLocations;
678     Объявляет — TArray<FVector> UpVectors;
679     Цикл — for (int32 Index = FreeDrawStrokeStartIndex; Index < NumSplinePoints; ++Index)
681       Вызывает HitLocations.Add(WorkingSpline->GetLocationAtSplinePoint(Index, ESplineCoordinateSpace::World))
682       Вызывает UpVectors.Add(WorkingSpline->GetUpVectorAtSplinePoint(Index, ESplineCoordinateSpace::World))
685     Вызывает GetToolManager()->EmitObjectChange( this, MakeUnique<CommandChange::FFreeDrawStrokeChange>(WorkingSpline, HitLocations, UpVectors), Constants::AddPointTransactionName)
689     Выходит из ближайшего цикла или switch — break;
```

<a id="sym-583760"></a>

## UPCGDrawSplineToolBase::GetSplineSettings

Plugins/PCG/Source/PCGEditor/Private/EditorMode/Tools/Line/PCGDrawSplineTool.cpp, строка 694 · function

```
UPCGInteractiveToolSettings_SplineBase * UPCGDrawSplineToolBase::GetSplineSettings() const
```

AST · строки 694–709

```
696 Объявляет — TArray<UObject*> AllToolProperties = GetToolProperties(false);
698 Объявляет — UObject** FoundProperties = AllToolProperties.FindByPredicate([](const UObject* Candidate) { return Candidate->IsA<UPCGInteractiveToolSettings_SplineBase>(); });
703 Если (FoundProperties)
705   Возвращает Cast<UPCGInteractiveToolSettings_SplineBase>(*FoundProperties)
708 Возвращает nullptr
```

<a id="sym-583761"></a>

## UPCGDrawSplineToolBase::GetSplineSettings::__anon7ce53d0d0102

Plugins/PCG/Source/PCGEditor/Private/EditorMode/Tools/Line/PCGDrawSplineTool.cpp, строка 699 · function

```
UPCGDrawSplineToolBase::GetSplineSettings::__anon7ce53d0d0102(const UObject* Candidate)
```

Лямбда AST · строки 699–701

```
698 Захват лямбды — []
700 Возвращает Candidate->IsA<UPCGInteractiveToolSettings_SplineBase>()
```

<a id="sym-583762"></a>

## UPCGDrawSplineToolBase::OnTick

Plugins/PCG/Source/PCGEditor/Private/EditorMode/Tools/Line/PCGDrawSplineTool.cpp, строка 711 · function

```
void UPCGDrawSplineToolBase::OnTick(const float DeltaTime)
```

AST · строки 711–728

```
713 Объявляет — UPCGInteractiveToolSettings_SplineBase* ToolSettings = GetSplineSettings();
715 Объявляет — USplineComponent* WorkingSpline = ToolSettings->GetWorkingSplineComponent(ToolSettings->DataInstance);
716 Если (!WorkingSpline)
718   Вызывает GetToolManager()->PostActiveToolShutdownRequest( this, EToolShutdownType::Cancel, /*bShowUnexpectedShutdownMessage=*/true, LOCTEXT("LostWorkingSpline", "The Draw Spline tool must close because the in-progress spline has been unexpectedly deleted."))
725 Вызывает GetToolManager()->GetContextQueriesAPI()->GetCurrentViewState(CachedCameraState)
727 Вызывает Super::OnTick(DeltaTime)
```

<a id="sym-583763"></a>

## UPCGDrawSplineToolBase::Render

Plugins/PCG/Source/PCGEditor/Private/EditorMode/Tools/Line/PCGDrawSplineTool.cpp, строка 730 · function

```
void UPCGDrawSplineToolBase::Render(IToolsContextRenderAPI * RenderAPI)
```

AST · строки 730–748

```
732 Объявляет — using namespace PCG::EditorMode::Scene;
734 Объявляет — UPCGInteractiveToolSettings_SplineBase* ToolSettings = GetSplineSettings();
736 Объявляет — USplineComponent* WorkingSpline = ToolSettings->GetWorkingSplineComponent(ToolSettings->DataInstance);
737 Если (WorkingSpline)
739   Объявляет — const int32 LastPointIndex = WorkingSpline->GetNumberOfSplinePoints() - 1;
741   Если (bDrawTangentForPreviousPoint)
743     Вызывает Visualize::SplineTangent(*WorkingSpline, *RenderAPI, LastPointIndex)
746   Вызывает Visualize::Spline(*WorkingSpline, *RenderAPI, LastPointIndex, /*bShouldVisualizeScale=*/false, /*bShouldVisualizeTangents=*/true)
```

<a id="sym-583764"></a>

## UPCGDrawSplineToolBase::CanAccept

Plugins/PCG/Source/PCGEditor/Private/EditorMode/Tools/Line/PCGDrawSplineTool.cpp, строка 750 · function

```
bool UPCGDrawSplineToolBase::CanAccept() const
```

AST · строки 750–756

```
752 Объявляет — UPCGInteractiveToolSettings_SplineBase* ToolSettings = GetSplineSettings();
754 Объявляет — USplineComponent* WorkingSpline = ToolSettings->GetWorkingSplineComponent(ToolSettings->DataInstance);
755 Возвращает WorkingSpline && WorkingSpline->GetNumberOfSplinePoints() > 0
```

<a id="sym-583765"></a>

## UPCGDrawSplineTool::Setup

Plugins/PCG/Source/PCGEditor/Private/EditorMode/Tools/Line/PCGDrawSplineTool.cpp, строка 758 · function

```
void UPCGDrawSplineTool::Setup()
```

AST · строки 758–763

```
760 Вызывает AddToolPropertySource(ToolSettings)
762 Вызывает Super::Setup()
```

<a id="sym-583766"></a>

## UPCGDrawSplineSurfaceTool::Setup

Plugins/PCG/Source/PCGEditor/Private/EditorMode/Tools/Line/PCGDrawSplineTool.cpp, строка 765 · function

```
void UPCGDrawSplineSurfaceTool::Setup()
```

AST · строки 765–770

```
767 Вызывает AddToolPropertySource(ToolSettings)
769 Вызывает Super::Setup()
```

<a id="sym-583767"></a>

## UPCGDrawSplineToolBuilder::CanBuildTool

Plugins/PCG/Source/PCGEditor/Private/EditorMode/Tools/Line/PCGDrawSplineTool.cpp, строка 772 · function

```
bool UPCGDrawSplineToolBuilder::CanBuildTool(const FToolBuilderState & SceneState) const
```

AST с фрагментами · строки 772–784

```
775 Если (SplineToolClass == nullptr)
777   Возвращает false
780 Объявляет — const UPCGInteractiveToolSettings_SplineBase* SettingsCDO = GetDefault<UPCGInteractiveToolSettings_SplineBase>();
781 Вызывает check(SettingsCDO)
782 Возвращает SceneState.SelectedActors.IsEmpty() || SceneState.SelectedActors.ContainsByPredicate([SettingsCDO](const AActor* InActor) { return SettingsCDO->IsWorkingActorCompatible(InActor); })
```

<a id="sym-583768"></a>

## UPCGDrawSplineToolBuilder::CanBuildTool::__anon7ce53d0d0202

Plugins/PCG/Source/PCGEditor/Private/EditorMode/Tools/Line/PCGDrawSplineTool.cpp, строка 783 · function

```
UPCGDrawSplineToolBuilder::CanBuildTool::__anon7ce53d0d0202(const AActor* InActor)
```

Лямбда AST · строки 783–783

```
783 Захват лямбды — [SettingsCDO]
783 Возвращает SettingsCDO->IsWorkingActorCompatible(InActor)
```

<a id="sym-583769"></a>

## UPCGDrawSplineToolBuilder::BuildTool

Plugins/PCG/Source/PCGEditor/Private/EditorMode/Tools/Line/PCGDrawSplineTool.cpp, строка 786 · function

```
UInteractiveTool * UPCGDrawSplineToolBuilder::BuildTool(const FToolBuilderState & SceneState) const
```

AST · строки 786–803

```
788 Объявляет — UPCGDrawSplineToolBase* NewTool = NewObject<UPCGDrawSplineToolBase>(SceneState.ToolManager, SplineToolClass);
790 Вызывает NewTool->SetToolInfo( { .ToolDisplayName = PCGDrawSplineTool::Constants::ToolName, .ToolDisplayMessage = PCGDrawSplineTool::Constants::ToolDescription, .ToolIcon = FPCGEditorModeStyle::Get().GetBrush("PCGEditorMode.Tools.DrawSpline") })
797 Если (UE::PCG::EditorMode::Tool::BuildTool(NewTool) == false)
799   Возвращает nullptr
802 Возвращает NewTool
```

<a id="sym-583770"></a>

## UPCGDrawSplineToolBuilder::SetSplineToolClass

Plugins/PCG/Source/PCGEditor/Private/EditorMode/Tools/Line/PCGDrawSplineTool.cpp, строка 805 · function

```
void UPCGDrawSplineToolBuilder::SetSplineToolClass(TSubclassOf<UPCGDrawSplineToolBase> InClass)
```

Выполняет присваивание SplineToolClass из InClass. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 805–808

```
807 Записывает в SplineToolClass значение InClass
```

<a id="sym-583771"></a>

## UPCGInteractiveToolSettings_SplineBase::UPCGInteractiveToolSettings_SplineBase

Plugins/PCG/Source/PCGEditor/Private/EditorMode/Tools/Line/PCGDrawSplineTool.h, строка 33 · prototype

```
UPCGInteractiveToolSettings_SplineBase::UPCGInteractiveToolSettings_SplineBase()
```

[Разбор связанной реализации](symbols-0584.md#sym-583737)

<a id="sym-583772"></a>

## UPCGInteractiveToolSettings_SplineBase::GetWorkingSplineComponent

Plugins/PCG/Source/PCGEditor/Private/EditorMode/Tools/Line/PCGDrawSplineTool.h, строка 35 · prototype

```
USplineComponent * UPCGInteractiveToolSettings_SplineBase::GetWorkingSplineComponent(FName DataInstanceIdentifier) const
```

[Разбор связанной реализации](symbols-0584.md#sym-583738)

<a id="sym-583773"></a>

## UPCGInteractiveToolSettings_SplineBase::GetWorkingSplineComponents

Plugins/PCG/Source/PCGEditor/Private/EditorMode/Tools/Line/PCGDrawSplineTool.h, строка 36 · prototype

```
TArray<USplineComponent * > UPCGInteractiveToolSettings_SplineBase::GetWorkingSplineComponents() const
```

[Разбор связанной реализации](symbols-0584.md#sym-583739)

<a id="sym-583774"></a>

## UPCGInteractiveToolSettings_SplineBase::IsWorkingActorCompatibleInternal

Plugins/PCG/Source/PCGEditor/Private/EditorMode/Tools/Line/PCGDrawSplineTool.h, строка 68 · prototype

```
bool UPCGInteractiveToolSettings_SplineBase::IsWorkingActorCompatibleInternal(const AActor * InActor) const
```

[Разбор связанной реализации](symbols-0584.md#sym-583736)

Комментарий исходника

```
This function is called indirectly by the builder using UPCGInteractiveToolSettings_SplineBase default class which prohibits to have override
implementation of this function by child classes. Mark it final for that reason, to be revisited if we change the tool classes hierarchy.
```

<a id="sym-583775"></a>

## UPCGInteractiveToolSettings_Spline::GetWorkingDataType

Plugins/PCG/Source/PCGEditor/Private/EditorMode/Tools/Line/PCGDrawSplineTool.h, строка 77 · prototype

```
const UScriptStruct * UPCGInteractiveToolSettings_Spline::GetWorkingDataType() const
```

[Разбор связанной реализации](symbols-0584.md#sym-583741)

<a id="sym-583776"></a>

## UPCGInteractiveToolSettings_Spline::GetToolTag

Plugins/PCG/Source/PCGEditor/Private/EditorMode/Tools/Line/PCGDrawSplineTool.h, строка 78 · prototype

```
FName UPCGInteractiveToolSettings_Spline::GetToolTag() const
```

[Разбор связанной реализации](symbols-0584.md#sym-583742)

<a id="sym-583777"></a>

## UPCGInteractiveToolSettings_Spline::PostWorkingDataInitialized

Plugins/PCG/Source/PCGEditor/Private/EditorMode/Tools/Line/PCGDrawSplineTool.h, строка 79 · prototype

```
void UPCGInteractiveToolSettings_Spline::PostWorkingDataInitialized(FPCGInteractiveToolWorkingData * WorkingData) const
```

[Разбор связанной реализации](symbols-0584.md#sym-583743)

<a id="sym-583778"></a>

## UPCGInteractiveToolSettings_Spline::OnPropertyModified

Plugins/PCG/Source/PCGEditor/Private/EditorMode/Tools/Line/PCGDrawSplineTool.h, строка 80 · prototype

```
void UPCGInteractiveToolSettings_Spline::OnPropertyModified(UObject * Object,FProperty * Property)
```

[Разбор связанной реализации](symbols-0584.md#sym-583747)

<a id="sym-583779"></a>

## UPCGInteractiveToolSettings_Spline::StaticGetToolTag

Plugins/PCG/Source/PCGEditor/Private/EditorMode/Tools/Line/PCGDrawSplineTool.h, строка 85 · prototype

```
FName UPCGInteractiveToolSettings_Spline::StaticGetToolTag()
```

[Разбор связанной реализации](symbols-0584.md#sym-583740)

<a id="sym-583780"></a>

## UPCGInteractiveToolSettings_SplineSurface::GetWorkingDataType

Plugins/PCG/Source/PCGEditor/Private/EditorMode/Tools/Line/PCGDrawSplineTool.h, строка 95 · prototype

```
const UScriptStruct * UPCGInteractiveToolSettings_SplineSurface::GetWorkingDataType() const
```

[Разбор связанной реализации](symbols-0584.md#sym-583745)

<a id="sym-583781"></a>

## UPCGInteractiveToolSettings_SplineSurface::GetToolTag

Plugins/PCG/Source/PCGEditor/Private/EditorMode/Tools/Line/PCGDrawSplineTool.h, строка 96 · prototype

```
FName UPCGInteractiveToolSettings_SplineSurface::GetToolTag() const
```

[Разбор связанной реализации](symbols-0584.md#sym-583746)

<a id="sym-583782"></a>

## UPCGInteractiveToolSettings_SplineSurface::StaticGetToolTag

Plugins/PCG/Source/PCGEditor/Private/EditorMode/Tools/Line/PCGDrawSplineTool.h, строка 99 · prototype

```
FName UPCGInteractiveToolSettings_SplineSurface::StaticGetToolTag()
```

[Разбор связанной реализации](symbols-0584.md#sym-583744)

<a id="sym-583783"></a>

## UPCGDrawSplineToolBase::Setup

Plugins/PCG/Source/PCGEditor/Private/EditorMode/Tools/Line/PCGDrawSplineTool.h, строка 109 · prototype

```
void UPCGDrawSplineToolBase::Setup()
```

[Разбор связанной реализации](symbols-0584.md#sym-583748)

Комментарий исходника

```
~Begin UInteractiveTool interface
```

<a id="sym-583784"></a>

## UPCGDrawSplineToolBase::Shutdown

Plugins/PCG/Source/PCGEditor/Private/EditorMode/Tools/Line/PCGDrawSplineTool.h, строка 110 · prototype

```
void UPCGDrawSplineToolBase::Shutdown(EToolShutdownType ShutdownType)
```

[Разбор связанной реализации](symbols-0584.md#sym-583749)

<a id="sym-583785"></a>

## UPCGDrawSplineToolBase::OnTick

Plugins/PCG/Source/PCGEditor/Private/EditorMode/Tools/Line/PCGDrawSplineTool.h, строка 111 · prototype

```
void UPCGDrawSplineToolBase::OnTick(float DeltaTime)
```

[Разбор связанной реализации](symbols-0584.md#sym-583762)

<a id="sym-583786"></a>

## UPCGDrawSplineToolBase::HasCancel

Plugins/PCG/Source/PCGEditor/Private/EditorMode/Tools/Line/PCGDrawSplineTool.h, строка 113 · function

```
bool UPCGDrawSplineToolBase::HasCancel() const
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 113–113

```
113 Возвращает true
```

<a id="sym-583787"></a>

## UPCGDrawSplineToolBase::HasAccept

Plugins/PCG/Source/PCGEditor/Private/EditorMode/Tools/Line/PCGDrawSplineTool.h, строка 114 · function

```
bool UPCGDrawSplineToolBase::HasAccept() const
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 114–114

```
114 Возвращает true
```

<a id="sym-583788"></a>

## UPCGDrawSplineToolBase::CanAccept

Plugins/PCG/Source/PCGEditor/Private/EditorMode/Tools/Line/PCGDrawSplineTool.h, строка 115 · prototype

```
bool UPCGDrawSplineToolBase::CanAccept() const
```

[Разбор связанной реализации](symbols-0584.md#sym-583764)

<a id="sym-583789"></a>

## UPCGDrawSplineToolBase::Render

Plugins/PCG/Source/PCGEditor/Private/EditorMode/Tools/Line/PCGDrawSplineTool.h, строка 116 · prototype

```
void UPCGDrawSplineToolBase::Render(IToolsContextRenderAPI * RenderAPI)
```

[Разбор связанной реализации](symbols-0584.md#sym-583763)

<a id="sym-583790"></a>

## UPCGDrawSplineToolBase::IsHitByClick

Plugins/PCG/Source/PCGEditor/Private/EditorMode/Tools/Line/PCGDrawSplineTool.h, строка 120 · prototype

```
FInputRayHit UPCGDrawSplineToolBase::IsHitByClick(const FInputDeviceRay & ClickPosition)
```

[Разбор связанной реализации](symbols-0584.md#sym-583752)

Комментарий исходника

```
~Begin IClickBehaviorTarget interface
```

<a id="sym-583791"></a>

## UPCGDrawSplineToolBase::OnClicked

Plugins/PCG/Source/PCGEditor/Private/EditorMode/Tools/Line/PCGDrawSplineTool.h, строка 121 · prototype

```
void UPCGDrawSplineToolBase::OnClicked(const FInputDeviceRay & ClickPosition)
```

[Разбор связанной реализации](symbols-0584.md#sym-583754)

<a id="sym-583792"></a>

## UPCGDrawSplineToolBase::CanBeginClickDragSequence

Plugins/PCG/Source/PCGEditor/Private/EditorMode/Tools/Line/PCGDrawSplineTool.h, строка 125 · prototype

```
FInputRayHit UPCGDrawSplineToolBase::CanBeginClickDragSequence(const FInputDeviceRay & DragPosition)
```

[Разбор связанной реализации](symbols-0584.md#sym-583755)

Комментарий исходника

```
~Begin IClickDragBehaviorTarget interface
```

<a id="sym-583793"></a>

## UPCGDrawSplineToolBase::OnClickPress

Plugins/PCG/Source/PCGEditor/Private/EditorMode/Tools/Line/PCGDrawSplineTool.h, строка 126 · prototype

```
void UPCGDrawSplineToolBase::OnClickPress(const FInputDeviceRay & ClickPosition)
```

[Разбор связанной реализации](symbols-0584.md#sym-583756)

<a id="sym-583794"></a>

## UPCGDrawSplineToolBase::OnClickDrag

Plugins/PCG/Source/PCGEditor/Private/EditorMode/Tools/Line/PCGDrawSplineTool.h, строка 127 · prototype

```
void UPCGDrawSplineToolBase::OnClickDrag(const FInputDeviceRay & DragPosition)
```

[Разбор связанной реализации](symbols-0584.md#sym-583757)

<a id="sym-583795"></a>

## UPCGDrawSplineToolBase::OnClickRelease

Plugins/PCG/Source/PCGEditor/Private/EditorMode/Tools/Line/PCGDrawSplineTool.h, строка 128 · prototype

```
void UPCGDrawSplineToolBase::OnClickRelease(const FInputDeviceRay & ReleasePosition)
```

[Разбор связанной реализации](symbols-0584.md#sym-583758)

<a id="sym-583796"></a>

## UPCGDrawSplineToolBase::OnTerminateDragSequence

Plugins/PCG/Source/PCGEditor/Private/EditorMode/Tools/Line/PCGDrawSplineTool.h, строка 129 · prototype

```
void UPCGDrawSplineToolBase::OnTerminateDragSequence()
```

[Разбор связанной реализации](symbols-0584.md#sym-583759)

<a id="sym-583797"></a>

## UPCGDrawSplineToolBase::GetSplineSettings

Plugins/PCG/Source/PCGEditor/Private/EditorMode/Tools/Line/PCGDrawSplineTool.h, строка 132 · prototype

```
UPCGInteractiveToolSettings_SplineBase * UPCGDrawSplineToolBase::GetSplineSettings() const
```

[Разбор связанной реализации](symbols-0584.md#sym-583760)

<a id="sym-583798"></a>

## UPCGDrawSplineToolBase::AddSplinePoint

Plugins/PCG/Source/PCGEditor/Private/EditorMode/Tools/Line/PCGDrawSplineTool.h, строка 134 · prototype

```
void UPCGDrawSplineToolBase::AddSplinePoint(const FVector & HitLocation,const FVector & HitNormal) const
```

[Разбор связанной реализации](symbols-0584.md#sym-583750)

<a id="sym-583799"></a>

## UPCGDrawSplineToolBase::GetNewPointNormal

Plugins/PCG/Source/PCGEditor/Private/EditorMode/Tools/Line/PCGDrawSplineTool.h, строка 135 · prototype

```
FVector UPCGDrawSplineToolBase::GetNewPointNormal(const FVector & HitNormal) const
```

[Разбор связанной реализации](symbols-0584.md#sym-583751)

<a id="sym-583800"></a>

## UPCGDrawSplineToolBase::ClearSplineOnFirstInteraction

Plugins/PCG/Source/PCGEditor/Private/EditorMode/Tools/Line/PCGDrawSplineTool.h, строка 137 · prototype

```
void UPCGDrawSplineToolBase::ClearSplineOnFirstInteraction(UPCGInteractiveToolSettings_SplineBase * InSettings,const FVector & NewStartingLocation)
```

[Разбор связанной реализации](symbols-0584.md#sym-583753)

<a id="sym-583801"></a>

## UPCGDrawSplineTool::Setup

Plugins/PCG/Source/PCGEditor/Private/EditorMode/Tools/Line/PCGDrawSplineTool.h, строка 157 · prototype

```
void UPCGDrawSplineTool::Setup()
```

[Разбор связанной реализации](symbols-0584.md#sym-583765)

<a id="sym-583802"></a>

## UPCGDrawSplineSurfaceTool::Setup

Plugins/PCG/Source/PCGEditor/Private/EditorMode/Tools/Line/PCGDrawSplineTool.h, строка 169 · prototype

```
void UPCGDrawSplineSurfaceTool::Setup()
```

[Разбор связанной реализации](symbols-0584.md#sym-583766)

<a id="sym-583803"></a>

## UPCGDrawSplineToolBuilder::CanBuildTool

Plugins/PCG/Source/PCGEditor/Private/EditorMode/Tools/Line/PCGDrawSplineTool.h, строка 181 · prototype

```
bool UPCGDrawSplineToolBuilder::CanBuildTool(const FToolBuilderState & SceneState) const
```

[Разбор связанной реализации](symbols-0584.md#sym-583767)

<a id="sym-583804"></a>

## UPCGDrawSplineToolBuilder::BuildTool

Plugins/PCG/Source/PCGEditor/Private/EditorMode/Tools/Line/PCGDrawSplineTool.h, строка 182 · prototype

```
UInteractiveTool * UPCGDrawSplineToolBuilder::BuildTool(const FToolBuilderState & SceneState) const
```

[Разбор связанной реализации](symbols-0584.md#sym-583769)

<a id="sym-583805"></a>

## UPCGDrawSplineToolBuilder::SetSplineToolClass

Plugins/PCG/Source/PCGEditor/Private/EditorMode/Tools/Line/PCGDrawSplineTool.h, строка 184 · prototype

```
void UPCGDrawSplineToolBuilder::SetSplineToolClass(TSubclassOf<UPCGDrawSplineToolBase> InClass)
```

[Разбор связанной реализации](symbols-0584.md#sym-583770)

<a id="sym-583806"></a>

## PCGManualEditTool::Helpers::CollectSpawnerNodes

Plugins/PCG/Source/PCGEditor/Private/EditorMode/Tools/ManualEdit/PCGManualEditTool.cpp, строка 35 · function

```
TArray<UPCGNode * > PCGManualEditTool::Helpers::CollectSpawnerNodes(const UPCGComponent * InComponent)
```

AST · строки 35–54

```
37 Объявляет — TArray<UPCGNode*> Result;
38 Если (const UPCGGraph* Graph = InComponent ? InComponent->GetGraph() : nullptr)
40   Вызывает Graph->ForEachNodeRecursively([&Result](UPCGNode* Node) { const UPCGSettingsInterface* SettingsInterface = Node ? Node->GetSettingsInterface() : nullptr; const UPCGSettings* Settings = SettingsInterface ? SettingsInterface->GetSettings() : nullptr; if (Settings && Settings->IsA<UPCGStaticMeshSpawnerSettings>()) { Result.Add(Node); } return true; })
53 Возвращает Result
```

<a id="sym-583807"></a>

## PCGManualEditTool::Helpers::CollectSpawnerNodes::__anon1f1f85540102

Plugins/PCG/Source/PCGEditor/Private/EditorMode/Tools/ManualEdit/PCGManualEditTool.cpp, строка 41 · function

```
PCGManualEditTool::Helpers::CollectSpawnerNodes::__anon1f1f85540102(UPCGNode* Node)
```

Лямбда AST · строки 41–50

```
40 Захват лямбды — [&Result]
42 Объявляет — const UPCGSettingsInterface* SettingsInterface = Node ? Node->GetSettingsInterface() : nullptr;
43 Объявляет — const UPCGSettings* Settings = SettingsInterface ? SettingsInterface->GetSettings() : nullptr;
44 Если (Settings && Settings->IsA<UPCGStaticMeshSpawnerSettings>())
46   Вызывает Result.Add(Node)
49 Возвращает true
```

<a id="sym-583808"></a>

## UPCGInteractiveToolSettings_ManualEdit::StaticGetToolTag

Plugins/PCG/Source/PCGEditor/Private/EditorMode/Tools/ManualEdit/PCGManualEditTool.cpp, строка 57 · function

```
FName UPCGInteractiveToolSettings_ManualEdit::StaticGetToolTag()
```

AST · строки 57–60

```
59 Возвращает PCGManualEditTool::Constants::ManualEditToolTag
```

<a id="sym-583809"></a>

## UPCGInteractiveToolSettings_ManualEdit::IsSelectionAllowed

Plugins/PCG/Source/PCGEditor/Private/EditorMode/Tools/ManualEdit/PCGManualEditTool.cpp, строка 62 · function

```
bool UPCGInteractiveToolSettings_ManualEdit::IsSelectionAllowed(AActor * InActor,bool bInSelection) const
```

AST · строки 62–71

```
64 Объявляет — const AActor* LockedActor = SelectedActor.Get();
65 Если (!LockedActor)
67   Возвращает true
70 Возвращает bInSelection == (InActor == LockedActor)
```

<a id="sym-583810"></a>

## UPCGManualEditTool::StaticGetToolTag

Plugins/PCG/Source/PCGEditor/Private/EditorMode/Tools/ManualEdit/PCGManualEditTool.cpp, строка 73 · function

```
FName UPCGManualEditTool::StaticGetToolTag()
```

AST · строки 73–76

```
75 Возвращает PCGManualEditTool::Constants::ManualEditToolTag
```

<a id="sym-583811"></a>

## UPCGManualEditTool::CanAccept

Plugins/PCG/Source/PCGEditor/Private/EditorMode/Tools/ManualEdit/PCGManualEditTool.cpp, строка 78 · function

```
bool UPCGManualEditTool::CanAccept() const
```

AST · строки 78–87

```
80 Если (TransactionHistoryMarker == INDEX_NONE || !GEditor || !GEditor->Trans)
82   Возвращает false
85 Объявляет — const int32 TransactionPosition = (GEditor->Trans->GetQueueLength() - GEditor->Trans->GetUndoCount());
86 Возвращает TransactionPosition > TransactionHistoryMarker
```

<a id="sym-583812"></a>

## UPCGManualEditTool::Setup

Plugins/PCG/Source/PCGEditor/Private/EditorMode/Tools/ManualEdit/PCGManualEditTool.cpp, строка 89 · function

```
void UPCGManualEditTool::Setup()
```

AST · строки 89–117

```
91 Вызывает Super::Setup()
93 Если (!ToolSettings)
95   Записывает в ToolSettings значение NewObject<UPCGInteractiveToolSettings_ManualEdit>(this)
98 Вызывает AddToolPropertySource(ToolSettings)
102 Объявляет — const UTransactor* Transactor = GEditor ? GEditor->Trans.Get() : nullptr;
103 Записывает в TransactionHistoryMarker значение Transactor ? (Transactor->GetQueueLength() - Transactor->GetUndoCount() + 1) : INDEX_NONE
105 Вызывает RefreshFromSelectedActor()
107 Если (const FPCGEditorModule* EditorModule = FModuleManager::GetModulePtr<FPCGEditorModule>("PCGEditor"))
109   Если (TSharedPtr<SPCGManualEditPanel> Panel = EditorModule->GetManualEditPanel())
111     Вызывает Panel->SetMode(EPCGManualEditPanelMode::ExternallyControlled)
115 Записывает в SelectionChangedDelegateHandle значение USelection::SelectionChangedEvent.AddUObject(this, &UPCGManualEditTool::OnEditorSelectionChanged)
116 Записывает в PostUndoRedoHandle значение FEditorDelegates::PostUndoRedo.AddUObject(this, &UPCGManualEditTool::OnPostUndoRedo)
```

<a id="sym-583813"></a>

## UPCGManualEditTool::Shutdown

Plugins/PCG/Source/PCGEditor/Private/EditorMode/Tools/ManualEdit/PCGManualEditTool.cpp, строка 119 · function

```
void UPCGManualEditTool::Shutdown(const EToolShutdownType ShutdownType)
```

AST · строки 119–180

```
123 Если (GUnrealEd)
125   Вызывает GUnrealEd->ComponentVisManager.ClearActiveComponentVis()
128 Если (const FPCGEditorModule* EditorModule = FModuleManager::GetModulePtr<FPCGEditorModule>("PCGEditor"))
130   Если (TSharedPtr<SPCGManualEditPanel> Panel = EditorModule->GetManualEditPanel())
132     Вызывает Panel->SetMode(EPCGManualEditPanelMode::UserControlled)
136 Если (SelectionChangedDelegateHandle.IsValid())
138   Вызывает USelection::SelectionChangedEvent.Remove(SelectionChangedDelegateHandle)
139   Вызывает SelectionChangedDelegateHandle.Reset()
142 Если (PostUndoRedoHandle.IsValid())
144   Вызывает FEditorDelegates::PostUndoRedo.Remove(PostUndoRedoHandle)
145   Вызывает PostUndoRedoHandle.Reset()
150 Если (ShutdownType != EToolShutdownType::Accept && TransactionHistoryMarker != INDEX_NONE)
152   Вызывает FTSTicker::GetCoreTicker().AddTicker(FTickerDelegate::CreateLambda([Mark = TransactionHistoryMarker](float) { if (UTransactor* Transactor = GEditor ? GEditor->Trans.Get() : nullptr; Transactor && Mark != INDEX_NONE) { while ((Transactor->GetQueueLength() - Transactor->GetUndoCount()) > Mark) { if (!Transactor->Undo()) { break; } } } return false; }))
168 Записывает в TransactionHistoryMarker значение INDEX_NONE
170 Вызывает RestoreEnabledSpawners()
172 Если (ToolSettings)
174   Вызывает RemoveToolPropertySource(ToolSettings)
177 Вызывает FModuleManager::GetModuleChecked<FPCGEditorModule>("PCGEditor").UpdateManualEditPanelVisibility()
179 Вызывает Super::Shutdown(ShutdownType)
```

<a id="sym-583814"></a>

## UPCGManualEditTool::Shutdown::__anon1f1f85540202

Plugins/PCG/Source/PCGEditor/Private/EditorMode/Tools/ManualEdit/PCGManualEditTool.cpp, строка 153 · function

```
UPCGManualEditTool::Shutdown::__anon1f1f85540202(float)
```

Лямбда AST · строки 153–166

```
152 Захват лямбды — [Mark = TransactionHistoryMarker]
154 Если (UTransactor* Transactor = GEditor ? GEditor->Trans.Get() : nullptr; Transactor && Mark != INDEX_NONE)
156   Цикл с условием — while ((Transactor->GetQueueLength() - Transactor->GetUndoCount()) > Mark)
158     Если (!Transactor->Undo())
160       Выходит из ближайшего цикла или switch — break;
165 Возвращает false
```

<a id="sym-583815"></a>

## UPCGManualEditTool::OnEditorSelectionChanged

Plugins/PCG/Source/PCGEditor/Private/EditorMode/Tools/ManualEdit/PCGManualEditTool.cpp, строка 182 · function

```
void UPCGManualEditTool::OnEditorSelectionChanged(UObject * Object)
```

AST · строки 182–240

```
184 Если (bReSyncingSelection || !ToolSettings || !GEditor)
186   Завершает вызов без значения
189 Если (Object != GEditor->GetSelectedActors())
191   Завершает вызов без значения
194 Объявляет — AActor* LockedActor = ToolSettings->SelectedActor.Get();
195 Если (!LockedActor)
197   Завершает вызов без значения
200 Объявляет — bool bLockedFound = false;
201 Объявляет — TArray<AActor*> OtherActors;
202 Если (USelection* Selection = GEditor->GetSelectedActors())
204   Цикл — for (FSelectionIterator It(*Selection); It; ++It)
206     Объявляет — AActor* Actor = Cast<AActor>(*It);
207     Если (Actor == LockedActor)
209       Записывает в bLockedFound значение true
211     Иначе
211       Если (Actor)
213         Вызывает OtherActors.Add(Actor)
218 Если (bLockedFound && OtherActors.IsEmpty())
220   Завершает вызов без значения
223 Объявляет — TGuardValue<bool> Guard(bReSyncingSelection, true);
225 Объявляет — USelection* SelectedActors = GEditor->GetSelectedActors();
226 Вызывает SelectedActors->Modify()
227 Вызывает SelectedActors->BeginBatchSelectOperation()
229 Перебор — for (AActor* OtherActor : OtherActors)
231   Вызывает GEditor->SelectActor(OtherActor, /*bInSelected=*/false, /*bNotify=*/false)
234 Если (!bLockedFound)
236   Вызывает GEditor->SelectActor(LockedActor, /*bInSelected=*/true, /*bNotify=*/false)
239 Вызывает SelectedActors->EndBatchSelectOperation()
```

<a id="sym-583816"></a>

## UPCGManualEditTool::OnPostUndoRedo

Plugins/PCG/Source/PCGEditor/Private/EditorMode/Tools/ManualEdit/PCGManualEditTool.cpp, строка 242 · function

```
void UPCGManualEditTool::OnPostUndoRedo()
```

AST · строки 242–261

```
244 Если (bClampingUndoRedo || TransactionHistoryMarker == INDEX_NONE || !GEditor || !GEditor->Trans)
246   Завершает вызов без значения
251 Объявляет — TGuardValue<bool> Guard(bClampingUndoRedo, true);
253 Цикл с условием — while ((GEditor->Trans->GetQueueLength() - GEditor->Trans->GetUndoCount()) < TransactionHistoryMarker)
255   Если (!GEditor->Trans->Redo())
257     Записывает в TransactionHistoryMarker значение GEditor->Trans->GetQueueLength() - GEditor->Trans->GetUndoCount()
258     Выходит из ближайшего цикла или switch — break;
```

<a id="sym-583817"></a>

## UPCGManualEditTool::RefreshFromSelectedActor

Plugins/PCG/Source/PCGEditor/Private/EditorMode/Tools/ManualEdit/PCGManualEditTool.cpp, строка 263 · function

```
void UPCGManualEditTool::RefreshFromSelectedActor()
```

AST · строки 263–312

```
265 Вызывает RestoreEnabledSpawners()
267 Если (!ToolSettings)
269   Завершает вызов без значения
272 Объявляет — AActor* SelectedActor = nullptr;
273 Если (USelection* Selection = GEditor ? GEditor->GetSelectedActors() : nullptr)
275   Цикл — for (FSelectionIterator It(*Selection); It; ++It)
277     Записывает в SelectedActor значение Cast<AActor>(*It)
278     Если (SelectedActor)
280       Выходит из ближайшего цикла или switch — break;
285 Записывает в ToolSettings->SelectedActor значение SelectedActor
286 Вызывает ToolSettings->TrackedPCGComponents.Reset()
287 Записывает в ToolSettings->SpawnerNodeCount значение 0
289 Если (!SelectedActor)
291   Вызывает FModuleManager::GetModuleChecked<FPCGEditorModule>("PCGEditor").UpdateManualEditPanelVisibility()
292   Завершает вызов без значения
295 Объявляет — TArray<UPCGComponent*> PCGComponents;
296 Вызывает SelectedActor->GetComponents<UPCGComponent>(PCGComponents, /*bIncludeFromChildActors=*/true)
298 Перебор — for (UPCGComponent* Component : PCGComponents)
300   Если (!Component || !Component->GetGraph())
302     Переходит к следующей итерации — continue;
305   Вызывает ToolSettings->TrackedPCGComponents.Add(Component)
306   Вызывает EnableSpawnersOnComponent(Component)
309 Записывает в ToolSettings->SpawnerNodeCount значение EnabledSpawnerNodes.Num()
311 Вызывает FModuleManager::GetModuleChecked<FPCGEditorModule>("PCGEditor").UpdateManualEditPanelVisibility()
```

<a id="sym-583818"></a>

## UPCGManualEditTool::EnableSpawnersOnComponent

Plugins/PCG/Source/PCGEditor/Private/EditorMode/Tools/ManualEdit/PCGManualEditTool.cpp, строка 314 · function

```
void UPCGManualEditTool::EnableSpawnersOnComponent(UPCGComponent * InComponent)
```

AST · строки 314–329

```
316 Объявляет — TArray<UPCGNode*> Spawners = PCGManualEditTool::Helpers::CollectSpawnerNodes(InComponent);
317 Перебор — for (UPCGNode* Node : Spawners)
319   Объявляет — UPCGSettingsInterface* SettingsInterface = Node ? Node->GetSettingsInterface() : nullptr;
320   Если (!SettingsInterface || SettingsInterface->IsTemporaryManualEditingEnabled())
322     Переходит к следующей итерации — continue;
325   Вызывает SettingsInterface->SetTemporaryManualEditingEnabled(true)
326   Вызывает Node->OnNodeChangedDelegate.Broadcast(Node, EPCGChangeType::Cosmetic)
327   Вызывает EnabledSpawnerNodes.Add(Node)
```

<a id="sym-583819"></a>

## UPCGManualEditTool::RestoreEnabledSpawners

Plugins/PCG/Source/PCGEditor/Private/EditorMode/Tools/ManualEdit/PCGManualEditTool.cpp, строка 331 · function

```
void UPCGManualEditTool::RestoreEnabledSpawners()
```

AST · строки 331–347

```
333 Перебор — for (const TWeakObjectPtr<UPCGNode>& WeakNode : EnabledSpawnerNodes)
335   Объявляет — UPCGNode* Node = WeakNode.Get();
336   Объявляет — UPCGSettingsInterface* SettingsInterface = Node ? Node->GetSettingsInterface() : nullptr;
337   Если (!SettingsInterface || !SettingsInterface->IsTemporaryManualEditingEnabled())
339     Переходит к следующей итерации — continue;
342   Вызывает SettingsInterface->SetTemporaryManualEditingEnabled(false)
343   Вызывает Node->OnNodeChangedDelegate.Broadcast(Node, EPCGChangeType::Cosmetic)
346 Вызывает EnabledSpawnerNodes.Reset()
```

<a id="sym-583820"></a>

## UPCGManualEditToolBuilder::CanBuildTool

Plugins/PCG/Source/PCGEditor/Private/EditorMode/Tools/ManualEdit/PCGManualEditTool.cpp, строка 349 · function

```
bool UPCGManualEditToolBuilder::CanBuildTool(const FToolBuilderState & SceneState) const
```

AST · строки 349–363

```
351 Если (SceneState.SelectedActors.Num() != 1 || !SceneState.SelectedActors[0])
353   Возвращает false
356 Объявляет — TArray<UPCGComponent*> PCGComponents;
357 Вызывает SceneState.SelectedActors[0]->GetComponents<UPCGComponent>(PCGComponents, /*bIncludeFromChildActors=*/true)
359 Возвращает Algo::AnyOf(PCGComponents, [](const UPCGComponent* Component) { return Component && Component->GetGraph(); })
```

<a id="sym-583821"></a>

## UPCGManualEditToolBuilder::CanBuildTool::__anon1f1f85540302

Plugins/PCG/Source/PCGEditor/Private/EditorMode/Tools/ManualEdit/PCGManualEditTool.cpp, строка 360 · function

```
UPCGManualEditToolBuilder::CanBuildTool::__anon1f1f85540302(const UPCGComponent* Component)
```

Лямбда AST · строки 360–362

```
359 Захват лямбды — []
361 Возвращает Component && Component->GetGraph()
```

<a id="sym-583822"></a>

## UPCGManualEditToolBuilder::BuildTool

Plugins/PCG/Source/PCGEditor/Private/EditorMode/Tools/ManualEdit/PCGManualEditTool.cpp, строка 365 · function

```
UInteractiveTool * UPCGManualEditToolBuilder::BuildTool(const FToolBuilderState & SceneState) const
```

AST · строки 365–370

```
367 Объявляет — UPCGManualEditTool* NewTool = NewObject<UPCGManualEditTool>(SceneState.ToolManager);
368 Записывает в NewTool->ToolSettings значение NewObject<UPCGInteractiveToolSettings_ManualEdit>(NewTool)
369 Возвращает NewTool
```

<a id="sym-583823"></a>

## UPCGInteractiveToolSettings_ManualEdit::UPCGInteractiveToolSettings_ManualEdit

Plugins/PCG/Source/PCGEditor/Private/EditorMode/Tools/ManualEdit/PCGManualEditTool.h, строка 20 · prototype

```
UPCGInteractiveToolSettings_ManualEdit::UPCGInteractiveToolSettings_ManualEdit()
```

Явное объявление · строки 20–20

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-583824"></a>

## UPCGInteractiveToolSettings_ManualEdit::StaticGetToolTag

Plugins/PCG/Source/PCGEditor/Private/EditorMode/Tools/ManualEdit/PCGManualEditTool.h, строка 22 · prototype

```
FName UPCGInteractiveToolSettings_ManualEdit::StaticGetToolTag()
```

[Разбор связанной реализации](symbols-0584.md#sym-583808)

<a id="sym-583825"></a>

## UPCGInteractiveToolSettings_ManualEdit::GetToolTag

Plugins/PCG/Source/PCGEditor/Private/EditorMode/Tools/ManualEdit/PCGManualEditTool.h, строка 24 · function

```
FName UPCGInteractiveToolSettings_ManualEdit::GetToolTag() const
```

Возвращает результат StaticGetToolTag без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 24–24

```
24 Возвращает StaticGetToolTag()
```

<a id="sym-583826"></a>

## UPCGInteractiveToolSettings_ManualEdit::IsSelectionAllowed

Plugins/PCG/Source/PCGEditor/Private/EditorMode/Tools/ManualEdit/PCGManualEditTool.h, строка 26 · prototype

```
bool UPCGInteractiveToolSettings_ManualEdit::IsSelectionAllowed(AActor * InActor,bool bInSelection) const
```

[Разбор связанной реализации](symbols-0584.md#sym-583809)

<a id="sym-583827"></a>

## UPCGManualEditTool::Setup

Plugins/PCG/Source/PCGEditor/Private/EditorMode/Tools/ManualEdit/PCGManualEditTool.h, строка 45 · prototype

```
void UPCGManualEditTool::Setup()
```

[Разбор связанной реализации](symbols-0584.md#sym-583812)

<a id="sym-583828"></a>

## UPCGManualEditTool::Shutdown

Plugins/PCG/Source/PCGEditor/Private/EditorMode/Tools/ManualEdit/PCGManualEditTool.h, строка 46 · prototype

```
void UPCGManualEditTool::Shutdown(EToolShutdownType ShutdownType)
```

[Разбор связанной реализации](symbols-0584.md#sym-583813)

<a id="sym-583829"></a>

## UPCGManualEditTool::HasCancel

Plugins/PCG/Source/PCGEditor/Private/EditorMode/Tools/ManualEdit/PCGManualEditTool.h, строка 48 · function

```
bool UPCGManualEditTool::HasCancel() const
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 48–48

```
48 Возвращает true
```

<a id="sym-583830"></a>

## UPCGManualEditTool::HasAccept

Plugins/PCG/Source/PCGEditor/Private/EditorMode/Tools/ManualEdit/PCGManualEditTool.h, строка 49 · function

```
bool UPCGManualEditTool::HasAccept() const
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 49–49

```
49 Возвращает true
```

<a id="sym-583831"></a>

## UPCGManualEditTool::CanAccept

Plugins/PCG/Source/PCGEditor/Private/EditorMode/Tools/ManualEdit/PCGManualEditTool.h, строка 50 · prototype

```
bool UPCGManualEditTool::CanAccept() const
```

[Разбор связанной реализации](symbols-0584.md#sym-583811)

<a id="sym-583832"></a>

## UPCGManualEditTool::RequiresSettings

Plugins/PCG/Source/PCGEditor/Private/EditorMode/Tools/ManualEdit/PCGManualEditTool.h, строка 52 · function

```
bool UPCGManualEditTool::RequiresSettings() const
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 52–52

```
52 Возвращает true
```

<a id="sym-583833"></a>

## UPCGManualEditTool::UsesTransformGizmo

Plugins/PCG/Source/PCGEditor/Private/EditorMode/Tools/ManualEdit/PCGManualEditTool.h, строка 55 · function

```
bool UPCGManualEditTool::UsesTransformGizmo() const
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 55–55

```
55 Возвращает true
```

<a id="sym-583834"></a>

## UPCGManualEditTool::StaticGetToolTag

Plugins/PCG/Source/PCGEditor/Private/EditorMode/Tools/ManualEdit/PCGManualEditTool.h, строка 57 · prototype

```
FName UPCGManualEditTool::StaticGetToolTag()
```

[Разбор связанной реализации](symbols-0584.md#sym-583810)

<a id="sym-583835"></a>

## UPCGManualEditTool::RefreshFromSelectedActor

Plugins/PCG/Source/PCGEditor/Private/EditorMode/Tools/ManualEdit/PCGManualEditTool.h, строка 62 · prototype

```
void UPCGManualEditTool::RefreshFromSelectedActor()
```

[Разбор связанной реализации](symbols-0584.md#sym-583817)

<a id="sym-583836"></a>

## UPCGManualEditTool::EnableSpawnersOnComponent

Plugins/PCG/Source/PCGEditor/Private/EditorMode/Tools/ManualEdit/PCGManualEditTool.h, строка 63 · prototype

```
void UPCGManualEditTool::EnableSpawnersOnComponent(UPCGComponent * InComponent)
```

[Разбор связанной реализации](symbols-0584.md#sym-583818)

<a id="sym-583837"></a>

## UPCGManualEditTool::RestoreEnabledSpawners

Plugins/PCG/Source/PCGEditor/Private/EditorMode/Tools/ManualEdit/PCGManualEditTool.h, строка 64 · prototype

```
void UPCGManualEditTool::RestoreEnabledSpawners()
```

[Разбор связанной реализации](symbols-0584.md#sym-583819)

<a id="sym-583838"></a>

## UPCGManualEditTool::OnEditorSelectionChanged

Plugins/PCG/Source/PCGEditor/Private/EditorMode/Tools/ManualEdit/PCGManualEditTool.h, строка 65 · prototype

```
void UPCGManualEditTool::OnEditorSelectionChanged(UObject * Object)
```

[Разбор связанной реализации](symbols-0584.md#sym-583815)

<a id="sym-583839"></a>

## UPCGManualEditTool::OnPostUndoRedo

Plugins/PCG/Source/PCGEditor/Private/EditorMode/Tools/ManualEdit/PCGManualEditTool.h, строка 66 · prototype

```
void UPCGManualEditTool::OnPostUndoRedo()
```

[Разбор связанной реализации](symbols-0584.md#sym-583816)

<a id="sym-583840"></a>

## UPCGManualEditToolBuilder::CanBuildTool

Plugins/PCG/Source/PCGEditor/Private/EditorMode/Tools/ManualEdit/PCGManualEditTool.h, строка 87 · prototype

```
bool UPCGManualEditToolBuilder::CanBuildTool(const FToolBuilderState & SceneState) const
```

[Разбор связанной реализации](symbols-0584.md#sym-583820)

<a id="sym-583841"></a>

## UPCGManualEditToolBuilder::BuildTool

Plugins/PCG/Source/PCGEditor/Private/EditorMode/Tools/ManualEdit/PCGManualEditTool.h, строка 88 · prototype

```
UInteractiveTool * UPCGManualEditToolBuilder::BuildTool(const FToolBuilderState & SceneState) const
```

[Разбор связанной реализации](symbols-0584.md#sym-583822)

<a id="sym-583842"></a>

## UE::PCG::EditorMode::Tool::BuildTool

Plugins/PCG/Source/PCGEditor/Private/EditorMode/Tools/PCGInteractiveToolBuilder.cpp, строка 12 · function

```
bool UE::PCG::EditorMode::Tool::BuildTool(UInteractiveTool * InTool)
```

Границы Ctags · строки 12–78

```
17 Объявляет — using namespace PCG::EditorMode;
19 Если (!ensure(InTool))
21   Возвращает false
24 Если ((Cast<UPCGInteractiveTool>(InTool) && !Cast<UPCGInteractiveTool>(InTool)->RequiresSettings()))
26   Возвращает true
29 Объявляет — const FObjectProperty* SettingsProperty = nullptr;
30 Объявляет — const void* PropertyAddress = nullptr;
31 Объявляет — UClass* SettingsClass = nullptr;
32 Цикл — for(TPropertyValueIterator<FObjectProperty> PropertyIt(InTool->GetClass(), InTool); PropertyIt; ++PropertyIt)
34   Если (PropertyIt.Key()->IsA(FObjectProperty::StaticClass()))
36     Объявляет — const FObjectProperty* ObjectProperty = CastFieldChecked<FObjectProperty>(PropertyIt.Key());
37     Если (ObjectProperty->PropertyClass->IsChildOf(UPCGInteractiveToolBaseSettings::StaticClass()) && ObjectProperty->PropertyClass->HasAnyClassFlags(EClassFlags::CLASS_Abstract) == false)
39       Записывает в SettingsProperty значение ObjectProperty
40       Записывает в PropertyAddress значение PropertyIt.Value()
41       Записывает в SettingsClass значение ObjectProperty->PropertyClass
42       Выходит из ближайшего цикла или switch — break;
47 Если (SettingsProperty == nullptr || PropertyAddress == nullptr || SettingsClass == nullptr)
49   Объявляет — FText Message = FText::FormatOrdered(LOCTEXT("PCGSettingsPropertyMissingMessage", "Settings {0} of tool {1} does not have a valid PCGInteractiveToolBaseSettings property. Did you forget to mark it as UPROPERTY?"), SettingsClass ? SettingsClass->GetClass()->GetDisplayNameText() : FText::GetEmpty(), InTool->GetClass()->GetDisplayNameText());
50   Вызывает InTool->GetToolManager()->DisplayMessage(Message, EToolMessageLevel::UserError)
51   Возвращает false
54 Объявляет — UPCGInteractiveToolBaseSettings* Settings = NewObject<UPCGInteractiveToolBaseSettings>(InTool, SettingsClass);
55 Вызывает SettingsProperty->SetObjectPropertyValue(const_cast<void*>(PropertyAddress), Settings)
56 Если (TValueOrError<bool, FText> Result = Settings->Initialize(InTool); Result.HasError() || (Result.HasValue() && Result.GetValue() == false))
58   Вызывает Settings->Cancel(InTool)
59   Вызывает Settings->Shutdown()
61   Объявляет — FText Message = FText::FormatOrdered(LOCTEXT("PCGSettingsInitializationFailedMessage", "Tool {0} failed initialization."), InTool->GetClass()->GetDisplayNameText());
63   Если (Result.HasError())
65     Записывает в Message значение Result.GetError()
68   Если (Message.IsEmpty() == false)
70     Вызывает InTool->GetToolManager()->DisplayMessage(Message, EToolMessageLevel::UserError)
73   Возвращает false
76 Вызывает Settings->RestoreProperties(InTool)
77 Возвращает true
```

<a id="sym-583843"></a>

## UPCGInteractiveToolBuilder::BuildTool

Plugins/PCG/Source/PCGEditor/Private/EditorMode/Tools/PCGInteractiveToolBuilder.cpp, строка 80 · function

```
UInteractiveTool * UPCGInteractiveToolBuilder::BuildTool(const FToolBuilderState & SceneState) const
```

Возвращает результат Super::BuildTool с аргументами SceneState. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 80–83

```
82 Возвращает Super::BuildTool(SceneState)
```

<a id="sym-583844"></a>

## UPCGInteractiveToolBuilder::PostSetupTool

Plugins/PCG/Source/PCGEditor/Private/EditorMode/Tools/PCGInteractiveToolBuilder.cpp, строка 85 · function

```
void UPCGInteractiveToolBuilder::PostSetupTool(UInteractiveTool * InTool,const FToolBuilderState & SceneState) const
```

AST · строки 85–107

```
87 Если (!ensure(InTool))
89   Завершает вызов без значения
92 Вызывает Super::PostSetupTool(InTool, SceneState)
93 Вызывает SceneState.ToolManager->DisplayMessage(InTool->GetToolInfo().ToolDisplayMessage, EToolMessageLevel::UserNotification)
95 Объявляет — TArray<UObject*> ToolProperties = InTool->GetToolProperties();
97 Если (ToolGraph)
99   Перебор — for(UObject* ToolPropertySet : ToolProperties)
101     Если (UPCGInteractiveToolSettings* Settings = Cast<UPCGInteractiveToolSettings>(ToolPropertySet))
103       Вызывает Settings->SetToolGraph(ToolGraph)
```

<a id="sym-583845"></a>

## UPCGInteractiveToolWithToolTargetsBuilder::PostSetupTool

Plugins/PCG/Source/PCGEditor/Private/EditorMode/Tools/PCGInteractiveToolBuilder.cpp, строка 109 · function

```
void UPCGInteractiveToolWithToolTargetsBuilder::PostSetupTool(UInteractiveTool * InTool,const FToolBuilderState & SceneState) const
```

AST · строки 109–131

```
111 Если (!ensure(InTool))
113   Завершает вызов без значения
116 Вызывает Super::PostSetupTool(InTool, SceneState)
117 Вызывает SceneState.ToolManager->DisplayMessage(InTool->GetToolInfo().ToolDisplayMessage, EToolMessageLevel::UserNotification)
119 Объявляет — TArray<UObject*> ToolProperties = InTool->GetToolProperties();
121 Если (ToolGraph)
123   Перебор — for(UObject* ToolPropertySet : ToolProperties)
125     Если (UPCGInteractiveToolSettings* Settings = Cast<UPCGInteractiveToolSettings>(ToolPropertySet))
127       Вызывает Settings->SetToolGraph(ToolGraph)
```

<a id="sym-583846"></a>

## UE::PCG::EditorMode::Tool::BuildTool

Plugins/PCG/Source/PCGEditor/Private/EditorMode/Tools/PCGInteractiveToolBuilder.h, строка 12 · prototype

```
bool UE::PCG::EditorMode::Tool::BuildTool(UInteractiveTool * InTool)
```

[Разбор связанной реализации](symbols-0584.md#sym-583842)

<a id="sym-583847"></a>

## UPCGInteractiveToolBuilder::BuildTool

Plugins/PCG/Source/PCGEditor/Private/EditorMode/Tools/PCGInteractiveToolBuilder.h, строка 22 · prototype

```
UInteractiveTool * UPCGInteractiveToolBuilder::BuildTool(const FToolBuilderState & SceneState) const
```

[Разбор связанной реализации](symbols-0584.md#sym-583843)

Комментарий исходника

```
~Begin UInteractiveToolBuilder interface
```

<a id="sym-583848"></a>

## UPCGInteractiveToolBuilder::PostSetupTool

Plugins/PCG/Source/PCGEditor/Private/EditorMode/Tools/PCGInteractiveToolBuilder.h, строка 23 · prototype

```
void UPCGInteractiveToolBuilder::PostSetupTool(UInteractiveTool * InTool,const FToolBuilderState & SceneState) const
```

[Разбор связанной реализации](symbols-0584.md#sym-583844)

<a id="sym-583849"></a>

## UPCGInteractiveToolBuilder::SetToolGraph

Plugins/PCG/Source/PCGEditor/Private/EditorMode/Tools/PCGInteractiveToolBuilder.h, строка 26 · function

```
void UPCGInteractiveToolBuilder::SetToolGraph(UPCGGraph * InGraph)
```

Выполняет присваивание ToolGraph из InGraph. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 26–26

```
26 Записывает в ToolGraph значение InGraph
```

<a id="sym-583850"></a>

## UPCGInteractiveToolBuilder::GetToolGraph

Plugins/PCG/Source/PCGEditor/Private/EditorMode/Tools/PCGInteractiveToolBuilder.h, строка 27 · function

```
UPCGGraph * UPCGInteractiveToolBuilder::GetToolGraph() const
```

AST · строки 27–27

```
27 Возвращает ToolGraph
```

<a id="sym-583851"></a>

## UPCGInteractiveToolWithToolTargetsBuilder::PostSetupTool

Plugins/PCG/Source/PCGEditor/Private/EditorMode/Tools/PCGInteractiveToolBuilder.h, строка 40 · prototype

```
void UPCGInteractiveToolWithToolTargetsBuilder::PostSetupTool(UInteractiveTool * InTool,const FToolBuilderState & SceneState) const
```

[Разбор связанной реализации](symbols-0584.md#sym-583845)

Комментарий исходника

```
~Begin UInteractiveToolBuilder interface
```

<a id="sym-583852"></a>

## UPCGInteractiveToolWithToolTargetsBuilder::SetToolGraph

Plugins/PCG/Source/PCGEditor/Private/EditorMode/Tools/PCGInteractiveToolBuilder.h, строка 43 · function

```
void UPCGInteractiveToolWithToolTargetsBuilder::SetToolGraph(UPCGGraph * InGraph)
```

Выполняет присваивание ToolGraph из InGraph. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 43–43

```
43 Записывает в ToolGraph значение InGraph
```

<a id="sym-583853"></a>

## UPCGInteractiveToolWithToolTargetsBuilder::GetToolGraph

Plugins/PCG/Source/PCGEditor/Private/EditorMode/Tools/PCGInteractiveToolBuilder.h, строка 44 · function

```
UPCGGraph * UPCGInteractiveToolWithToolTargetsBuilder::GetToolGraph() const
```

AST · строки 44–44

```
44 Возвращает ToolGraph
```

<a id="sym-583854"></a>

## UE::PCG::EditorMode::Tool::Shutdown

Plugins/PCG/Source/PCGEditor/Private/EditorMode/Tools/PCGInteractiveToolSettings.cpp, строка 28 · function

```
void UE::PCG::EditorMode::Tool::Shutdown(UInteractiveTool * InTool,EToolShutdownType ShutdownType)
```

AST · строки 28–48

```
30 Перебор — for (UObject* ToolPropertyObject : InTool->GetToolProperties(false))
32   Если (UPCGInteractiveToolBaseSettings* PCGToolSettings = Cast<UPCGInteractiveToolBaseSettings>(ToolPropertyObject))
34     Вызывает PCGToolSettings->SaveProperties(InTool)
36     Если (ShutdownType == EToolShutdownType::Cancel)
38       Вызывает PCGToolSettings->Cancel(InTool)
40     Иначе
40       Если (ShutdownType == EToolShutdownType::Accept)
42         Вызывает PCGToolSettings->Apply(InTool)
45     Вызывает PCGToolSettings->Shutdown()
```

<a id="sym-583855"></a>

## UPCGInteractiveToolBaseSettings::Initialize

Plugins/PCG/Source/PCGEditor/Private/EditorMode/Tools/PCGInteractiveToolSettings.cpp, строка 51 · function

```
TValueOrError<bool,FText> UPCGInteractiveToolBaseSettings::Initialize(UInteractiveTool * InTool)
```

Возвращает результат MakeValue с аргументами true. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 51–54

```
53 Возвращает MakeValue(true)
```

<a id="sym-583856"></a>

## UPCGInteractiveToolSettings::UPCGInteractiveToolSettings

Plugins/PCG/Source/PCGEditor/Private/EditorMode/Tools/PCGInteractiveToolSettings.cpp, строка 56 · function

```
UPCGInteractiveToolSettings::UPCGInteractiveToolSettings()
```

AST · строки 56–60

```
57 Инициализирует — : NewPCGComponentName(GetDefault<UPCGEditorModeSettings>()->DefaultNewPCGComponentName)
58 Пустое тело функции.
```

<a id="sym-583857"></a>

## UPCGInteractiveToolSettings::Initialize

Plugins/PCG/Source/PCGEditor/Private/EditorMode/Tools/PCGInteractiveToolSettings.cpp, строка 62 · function

```
TValueOrError<bool,FText> UPCGInteractiveToolSettings::Initialize(UInteractiveTool * InTool)
```

AST · строки 62–105

```
64 Объявляет — using namespace UE::PCG::EditorMode;
65 Вызывает check(InTool)
66 Записывает в Tool значение InTool
69 Если (TValueOrError<bool, FText> Result = TryLoadDefaults(); Result.HasError() || (Result.HasValue() && Result.GetValue() == false))
71   Возвращает Result
74 Вызывает OnModified.AddUObject(this, &UPCGInteractiveToolSettings::OnPropertyModified)
77 Объявляет — UKeyInputBehavior* KeyInputBehavior = NewObject<UKeyInputBehavior>();
78 Вызывает KeyInputBehavior->Initialize(this, { EKeys::One, EKeys::Two, EKeys::Three, EKeys::Four, EKeys::Five, EKeys::Six, EKeys::Seven, EKeys::Eight, EKeys::Nine, EKeys::Zero })
83 Записывает в KeyInputBehavior->bRequireAllKeys значение false
84 Вызывает Tool->AddInputBehavior(KeyInputBehavior)
86 Вызывает RegisterPropertyWatchers()
88 Объявляет — TValueOrError<bool, FText> InitState = InitActorAndComponent();
89 Если (InitState.HasError() || InitState.GetValue() == false)
91   Возвращает InitState
94 Если (UPCGComponent* PCGComponent = GetWorkingPCGComponent())
96   Объявляет — UPCGGraphInstance* GraphInstance = PCGComponent->GetGraphInstance();
97   Вызывает CacheGraphInstance(GraphInstance)
101   Вызывает SetToolGraph(GraphInstance->GetGraph())
104 Возвращает MakeValue(true)
```

<a id="sym-583858"></a>

## UPCGInteractiveToolSettings::InitActorAndComponent

Plugins/PCG/Source/PCGEditor/Private/EditorMode/Tools/PCGInteractiveToolSettings.cpp, строка 107 · function

```
TValueOrError<bool,FText> UPCGInteractiveToolSettings::InitActorAndComponent()
```

AST · строки 107–179

```
109 Вызывает check(Tool.IsValid())
110 Объявляет — FToolBuilderState State;
111 Вызывает Tool->GetToolManager()->GetContextQueriesAPI()->GetCurrentSelectionState(State)
112 Объявляет — TArray<AActor*> SelectedActors = State.SelectedActors;
119 Вызывает check(!EditActor.IsValid())
121 Объявляет — const bool HasRightNumberOfSelectedActors = CanHandleMultipleActorSelection() ? (SelectedActors.Num() >= 1) : (SelectedActors.Num() == 1);
122 Если (HasRightNumberOfSelectedActors && SelectedActors[0] && IsWorkingActorCompatible(SelectedActors[0]))
125   Записывает в EditActor значение SelectedActors[0]
128 Иначе
130   Вызывает check(GeneratedResources.SpawnedActor == nullptr)
132   Если (UWorld* World = Tool->GetToolManager()->GetContextQueriesAPI()->GetCurrentEditingWorld())
134     Объявляет — using namespace UE::PCG::EditorMode;
135     Объявляет — AActor* SpawnedActor = Actor::SpawnWorking(World, FTransform::Identity, GetWorkingActorClass());
137     Записывает в EditActor значение SpawnedActor
139     Если (SpawnedActor)
141       Вызывает SpawnedActor->SetActorLabel(NewActorName.ToString(), false)
143       Объявляет — FSelectedObjectsChangeList ChangeList;
144       Записывает в ChangeList.ModificationType значение ESelectedObjectsModificationType::Replace
145       Записывает в ChangeList.Actors значение { SpawnedActor }
147       Вызывает Tool->GetToolManager()->RequestSelectionChange(ChangeList)
149       Записывает в GeneratedResources.SpawnedActor значение SpawnedActor
154 Если (!ensure(EditActor.IsValid()))
156   Возвращает MakeError(LOCTEXT("InvalidEditActorDuringInit", "Invalid selected actor - either as a previously existing actor or a newly spawned actor."))
159 Объявляет — TWeakObjectPtr<UPCGComponent> PCGComponent = FindOrGeneratePCGComponent(*EditActor.Get());
160 Если (!ensure(PCGComponent.IsValid()))
162   Возвращает MakeError(LOCTEXT("InvalidPCGComponentDuringInit", "Invalid PCG Component - either as a previously existing or transient generated component."))
166 Если (PCGComponent->GetGraph() == nullptr)
168   Если (!ensure(ToolGraph))
170     Возвращает MakeError(LOCTEXT("ToolHasNoDefaultGraph", "The PCG component has no graph and no default graph for this tool was found in the editor preferences. Shutting down the tool."))
173   Вызывает PCGComponent->SetGraph(ToolGraph)
175   Записывает в bTryToGenerate значение true
178 Возвращает MakeValue(true)
```

<a id="sym-583859"></a>

## UPCGInteractiveToolSettings::InitializeWorkingDataForGraph

Plugins/PCG/Source/PCGEditor/Private/EditorMode/Tools/PCGInteractiveToolSettings.cpp, строка 181 · function

```
bool UPCGInteractiveToolSettings::InitializeWorkingDataForGraph()
```

AST · строки 181–192

```
183 Объявляет — TArray<FName> ValidDataInstanceNames = GetDataInstanceNamesForGraph();
185 Объявляет — bool bAnyDataCreated = false;
186 Перебор — for (const FName& DataInstanceIdentifier : ValidDataInstanceNames)
188   Обновляет bAnyDataCreated операцией |= с InitializeWorkingData(DataInstanceIdentifier)
191 Возвращает bAnyDataCreated
```

<a id="sym-583860"></a>

## UPCGInteractiveToolSettings::Apply

Plugins/PCG/Source/PCGEditor/Private/EditorMode/Tools/PCGInteractiveToolSettings.cpp, строка 194 · function

```
void UPCGInteractiveToolSettings::Apply(UInteractiveTool * OwningTool)
```

AST · строки 194–260

```
196 Объявляет — using namespace UE::PCG::EditorMode;
198 Вызывает OwningTool->GetToolManager()->BeginUndoTransaction(LOCTEXT("ApplyToolTransactionName", "Applied PCG Tool"))
200 Если (GeneratedResources.SpawnedActor.IsValid())
202   Вызывает GeneratedResources.SpawnedActor->ClearFlags(RF_Transient)
215   Объявляет — const UPCGComponent* WorkingPCGComponent = GetWorkingPCGComponent();
216   Вызывает ForEachObjectWithOuter(GeneratedResources.SpawnedActor.Get(), [WorkingPCGComponent](UObject* Obj) { // To be sure we do not override what PCG is doing, we will ignore any object that was generated by PCG const UObject* ConstObj = Obj; if (WorkingPCGComponent && WorkingPCGComponent->IsAnyObjectManagedByResource(MakeArrayView(&ConstObj, 1))) { return; } Obj->ClearFlags(RF_Transient); }, EGetObjectsFlags::IncludeNestedObjects)
230 Если (GeneratedResources.GeneratedPCGComponent.IsValid())
233   Вызывает GeneratedResources.GeneratedPCGComponent->ClearFlags(RF_Transient)
237 Перебор — for (const auto& WorkingDataMap : GetMutableTypedWorkingDataMap<FPCGInteractiveToolWorkingData>())
239   Объявляет — FPCGInteractiveToolWorkingDataContext Context;
240   Записывает в Context.OwningPCGComponent значение GetWorkingPCGComponent()
241   Записывает в Context.DataInstanceIdentifier значение WorkingDataMap.Key
242   Записывает в Context.OwningActor значение (Context.OwningPCGComponent.IsValid() ? Context.OwningPCGComponent->GetOwner() : nullptr)
243   Записывает в Context.InteractiveTool значение OwningTool
244   Записывает в Context.PCGSettings значение this
246   Вызывает WorkingDataMap.Value->OnToolApply(Context)
249 Вызывает OwningTool->GetToolManager()->EndUndoTransaction()
253 Если (GEditor && GEditor->GetEditorSubsystem<ULevelEditorSubsystem>())
255   Если (UTypedElementSelectionSet* SelectionSet = GEditor->GetEditorSubsystem<ULevelEditorSubsystem>()->GetSelectionSet())
257     Вызывает SelectionSet->OnChanged().Broadcast(SelectionSet)
```

<a id="sym-583861"></a>

## UPCGInteractiveToolSettings::Apply::__anon4310af2c0102

Plugins/PCG/Source/PCGEditor/Private/EditorMode/Tools/PCGInteractiveToolSettings.cpp, строка 218 · function

```
UPCGInteractiveToolSettings::Apply::__anon4310af2c0102(UObject* Obj)
```

Лямбда AST · строки 218–227

```
217 Захват лямбды — [WorkingPCGComponent]
220 Объявляет — const UObject* ConstObj = Obj;
221 Если (WorkingPCGComponent && WorkingPCGComponent->IsAnyObjectManagedByResource(MakeArrayView(&ConstObj, 1)))
223   Завершает вызов без значения
226 Вызывает Obj->ClearFlags(RF_Transient)
```

<a id="sym-583862"></a>

## UPCGInteractiveToolSettings::Cancel

Plugins/PCG/Source/PCGEditor/Private/EditorMode/Tools/PCGInteractiveToolSettings.cpp, строка 262 · function

```
void UPCGInteractiveToolSettings::Cancel(UInteractiveTool * OwningTool)
```

AST · строки 262–282

```
265 Вызывает RestoreGraphInstanceInitialState(GetGraphInstance())
268 Перебор — for(const auto& WorkingDataMap : GetMutableTypedWorkingDataMap<FPCGInteractiveToolWorkingData>())
270   Объявляет — FPCGInteractiveToolWorkingDataContext Context;
271   Записывает в Context.OwningPCGComponent значение GetWorkingPCGComponent()
272   Записывает в Context.DataInstanceIdentifier значение WorkingDataMap.Key
273   Записывает в Context.OwningActor значение (Context.OwningPCGComponent.IsValid() ? Context.OwningPCGComponent->GetOwner() : nullptr)
274   Записывает в Context.InteractiveTool значение OwningTool
275   Записывает в Context.PCGSettings значение this
278   Вызывает WorkingDataMap.Value->OnToolCancel(Context)
281 Вызывает DeleteGeneratedResources()
```

<a id="sym-583863"></a>

## UPCGInteractiveToolSettings::Shutdown

Plugins/PCG/Source/PCGEditor/Private/EditorMode/Tools/PCGInteractiveToolSettings.cpp, строка 284 · function

```
void UPCGInteractiveToolSettings::Shutdown()
```

AST · строки 284–311

```
286 Объявляет — using namespace UE::PCG::EditorMode;
288 Вызывает OnModified.RemoveAll(this)
291 Вызывает MarkAsGarbage()
294 Если (UPCGComponent* Component = GetWorkingPCGComponent())
296   Если (UPCGSubsystem* PCGSubsystem = Component->GetSubsystem())
298     Вызывает PCGSubsystem->FlushCache()
307   Вызывает Component->ClearFlags(RF_Transient)
309   Вызывает Component->Generate(true)
```

<a id="sym-583864"></a>

## UPCGInteractiveToolSettings::PostEditChangeProperty

Plugins/PCG/Source/PCGEditor/Private/EditorMode/Tools/PCGInteractiveToolSettings.cpp, строка 313 · function

```
void UPCGInteractiveToolSettings::PostEditChangeProperty(FPropertyChangedEvent & PropertyChangedEvent)
```

AST · строки 313–320

```
317 Вызывает OnModified.Broadcast(this, PropertyChangedEvent.Property)
319 Вызывает UInteractiveToolPropertySet::PostEditChangeProperty(PropertyChangedEvent)
```

<a id="sym-583865"></a>

## UPCGInteractiveToolSettings::RestoreProperties

Plugins/PCG/Source/PCGEditor/Private/EditorMode/Tools/PCGInteractiveToolSettings.cpp, строка 322 · function

```
void UPCGInteractiveToolSettings::RestoreProperties(UInteractiveTool * RestoreToTool,const FString & CacheIdentifier)
```

AST · строки 322–332

```
324 Вызывает Super::RestoreProperties(RestoreToTool, CacheIdentifier)
327 Объявляет — TArray<FName> DataInstanceNames = GetDataInstanceNamesForGraph();
328 Если (!DataInstanceNames.Contains(DataInstance) && !DataInstanceNames.IsEmpty())
330   Вызывает SetDataInstance(GetDefaultDataInstanceName())
```

<a id="sym-583866"></a>

## UPCGInteractiveToolSettings::IsSelectionAllowed

Plugins/PCG/Source/PCGEditor/Private/EditorMode/Tools/PCGInteractiveToolSettings.cpp, строка 334 · function

```
bool UPCGInteractiveToolSettings::IsSelectionAllowed(AActor * InActor,bool bInSelection) const
```

Результат определяет оператор == для левого операнда InActor и правого операнда EditActor.

AST · строки 334–337

```
336 Возвращает InActor == EditActor
```

<a id="sym-583867"></a>

## UPCGInteractiveToolSettings::CanResetToolData

Plugins/PCG/Source/PCGEditor/Private/EditorMode/Tools/PCGInteractiveToolSettings.cpp, строка 339 · function

```
bool UPCGInteractiveToolSettings::CanResetToolData(FName DataInstanceIdentifier)
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 339–342

```
341 Возвращает true
```

<a id="sym-583868"></a>

## UPCGInteractiveToolSettings::RegisterPropertyWatchers

Plugins/PCG/Source/PCGEditor/Private/EditorMode/Tools/PCGInteractiveToolSettings.cpp, строка 344 · function

```
void UPCGInteractiveToolSettings::RegisterPropertyWatchers()
```

AST · строки 344–373

```
346 Вызывает WatchProperty(NewActorName, [this](FName InName) { if(InName.IsNone() == false && GeneratedResources.SpawnedActor.IsValid() && GeneratedResources.SpawnedActor->GetActorLabelView().Equals(InName.ToString()) == false) { FActorLabelUtilities::RenameExistingActor(GeneratedResources.SpawnedActor.Get(), InName.ToString()); } })
354 Вызывает WatchProperty(NewPCGComponentName, [this](FName InName) { if(InName.IsNone() == false && GeneratedResources.GeneratedPCGComponent.IsValid()) { // Only rename if the desired name is unique UActorComponent* Component = GeneratedResources.GeneratedPCGComponent.Get(); UObject* Outer = Component->GetOuter(); UObject* ExistingObjectWithName = StaticFindObject(UObject::StaticClass(), Outer, *InName.ToString()); if (ExistingObjectWithName == nullptr) { const ERenameFlags Flags = REN_DontCreateRedirectors; Component->Rename(*InName.ToString(), nullptr, Flags); } else if (ExistingObjectWithName != GeneratedResources.GeneratedPCGComponent.Get()) { UE_LOGFMT(LogPCGEditor, Warning, "Could not rename PCG Component to name {InName}. Subobject with that name already exists.", InName.ToString()); } } })
```

<a id="sym-583869"></a>

## UPCGInteractiveToolSettings::RegisterPropertyWatchers::__anon4310af2c0202

Plugins/PCG/Source/PCGEditor/Private/EditorMode/Tools/PCGInteractiveToolSettings.cpp, строка 347 · function

```
UPCGInteractiveToolSettings::RegisterPropertyWatchers::__anon4310af2c0202(FName InName)
```

Лямбда AST · строки 347–352

```
346 Захват лямбды — [this]
348 Если (InName.IsNone() == false && GeneratedResources.SpawnedActor.IsValid() && GeneratedResources.SpawnedActor->GetActorLabelView().Equals(InName.ToString()) == false)
350   Вызывает FActorLabelUtilities::RenameExistingActor(GeneratedResources.SpawnedActor.Get(), InName.ToString())
```

<a id="sym-583870"></a>

## UPCGInteractiveToolSettings::RegisterPropertyWatchers::__anon4310af2c0302

Plugins/PCG/Source/PCGEditor/Private/EditorMode/Tools/PCGInteractiveToolSettings.cpp, строка 355 · function

```
UPCGInteractiveToolSettings::RegisterPropertyWatchers::__anon4310af2c0302(FName InName)
```

Лямбда AST · строки 355–372

```
354 Захват лямбды — [this]
356 Если (InName.IsNone() == false && GeneratedResources.GeneratedPCGComponent.IsValid())
359   Объявляет — UActorComponent* Component = GeneratedResources.GeneratedPCGComponent.Get();
360   Объявляет — UObject* Outer = Component->GetOuter();
361   Объявляет — UObject* ExistingObjectWithName = StaticFindObject(UObject::StaticClass(), Outer, *InName.ToString());
362   Если (ExistingObjectWithName == nullptr)
364     Объявляет — const ERenameFlags Flags = REN_DontCreateRedirectors;
365     Вызывает Component->Rename(*InName.ToString(), nullptr, Flags)
367   Иначе
367     Если (ExistingObjectWithName != GeneratedResources.GeneratedPCGComponent.Get())
369       Вызывает UE_LOGFMT(LogPCGEditor, Warning, "Could not rename PCG Component to name {InName}. Subobject with that name already exists.", InName.ToString())
```

<a id="sym-583871"></a>

## UPCGInteractiveToolSettings::InitializeWorkingData

Plugins/PCG/Source/PCGEditor/Private/EditorMode/Tools/PCGInteractiveToolSettings.cpp, строка 375 · function

```
bool UPCGInteractiveToolSettings::InitializeWorkingData(FName DataInstanceIdentifier,bool bAllowRetryAfterInit)
```

AST · строки 375–447

```
377 Объявляет — UPCGComponent* PCGComponent = GetWorkingPCGComponent();
378 Объявляет — const UScriptStruct* Struct = GetWorkingDataType();
379 Вызывает ensureMsgf(Struct->IsChildOf<FPCGInteractiveToolWorkingData>(), TEXT("Working Data Type must inherit from FPCGInteractiveToolWorkingData."))
381 Объявляет — FPCGInteractiveToolWorkingDataContext Context;
382 Записывает в Context.OwningPCGComponent значение PCGComponent
383 Записывает в Context.DataInstanceIdentifier значение DataInstanceIdentifier
384 Записывает в Context.OwningActor значение (Context.OwningPCGComponent.IsValid() ? Context.OwningPCGComponent->GetOwner() : nullptr)
385 Записывает в Context.InteractiveTool значение GetTypedOuter<UInteractiveTool>()
386 Записывает в Context.PCGSettings значение this
387 Записывает в Context.WorkingDataIdentifier значение GetWorkingDataIdentifier(DataInstanceIdentifier)
390 Объявляет — bool bWorkingDataCreated = false;
392 Если (EditActor.IsValid() && PCGComponent)
395   Если (GetMutableTypedWorkingData(DataInstanceIdentifier) == nullptr)
397     Объявляет — TInstancedStruct<FPCGInteractiveToolWorkingData> NewToolWorkingData;
398     Вызывает NewToolWorkingData.InitializeAsScriptStruct(Struct)
400     Вызывает NewToolWorkingData.GetMutablePtr<>()->Initialize(Context)
401     Вызывает PostWorkingDataInitialized(NewToolWorkingData.GetMutablePtr<>())
403     Вызывает PCGComponent->ToolDataContainer.ToolData.Add(MoveTemp(NewToolWorkingData))
404     Вызывает GeneratedResources.AddedWorkingDataIdentifiers.Add(Context.WorkingDataIdentifier)
406     Записывает в bWorkingDataCreated значение true
410 Объявляет — FPCGInteractiveToolWorkingData* WorkingData = GetMutableTypedWorkingData(DataInstanceIdentifier);
412 Если (!ensureMsgf(WorkingData, TEXT("Working Data has to be allocated at this point!.")))
414   Возвращает false
418 Вызывает ensureMsgf(WorkingData->IsInitialized(), TEXT("Working Data isn't initialized!. Have you forgotten to call the parent Initialize function?"))
420 Если (WorkingData->IsValid())
425   Если (WorkingDataToolStartSet.Contains(Context.WorkingDataIdentifier) == false || bWorkingDataCreated)
428     Вызывает WorkingData->OnToolStart(Context)
429     Вызывает WorkingDataToolStartSet.Add(Context.WorkingDataIdentifier)
432 Иначе
432   Если (bAllowRetryAfterInit)
436     Вызывает WorkingData->OnToolCancel(Context)
437     Если (PCGComponent)
439       Вызывает PCGComponent->ToolDataContainer.RemoveToolData(Context.WorkingDataIdentifier)
443     Возвращает InitializeWorkingData(DataInstanceIdentifier, /*bAllowRetryAfterInit=*/false)
446 Возвращает bWorkingDataCreated
```

<a id="sym-583872"></a>

## UPCGInteractiveToolSettings::SetToolGraph

Plugins/PCG/Source/PCGEditor/Private/EditorMode/Tools/PCGInteractiveToolSettings.cpp, строка 449 · function

```
void UPCGInteractiveToolSettings::SetToolGraph(UPCGGraphInterface * InGraph)
```

AST · строки 449–456

```
451 Записывает в ToolGraph значение InGraph
454 Объявляет — FPropertyChangedEvent Event(FindFProperty<FProperty>(UPCGInteractiveToolSettings::StaticClass(), GET_MEMBER_NAME_CHECKED(UPCGInteractiveToolSettings, ToolGraph)));
455 Вызывает PostEditChangeProperty(Event)
```

<a id="sym-583873"></a>

## UPCGInteractiveToolSettings::SetDataInstance

Plugins/PCG/Source/PCGEditor/Private/EditorMode/Tools/PCGInteractiveToolSettings.cpp, строка 458 · function

```
void UPCGInteractiveToolSettings::SetDataInstance(FName DataInstanceIdentifier)
```

AST · строки 458–465

```
460 Записывает в DataInstance значение DataInstanceIdentifier
463 Объявляет — FPropertyChangedEvent Event(FindFProperty<FProperty>(UPCGInteractiveToolSettings::StaticClass(), GET_MEMBER_NAME_CHECKED(UPCGInteractiveToolSettings, DataInstance)));
464 Вызывает PostEditChangeProperty(Event)
```

<a id="sym-583874"></a>

## UPCGInteractiveToolSettings::SetActorClassToSpawn

Plugins/PCG/Source/PCGEditor/Private/EditorMode/Tools/PCGInteractiveToolSettings.cpp, строка 467 · function

```
void UPCGInteractiveToolSettings::SetActorClassToSpawn(TSubclassOf<AActor> Class)
```

AST · строки 467–475

```
470 Записывает в ActorClassToSpawn значение Class
473 Объявляет — FPropertyChangedEvent Event(FindFProperty<FProperty>(UPCGInteractiveToolSettings::StaticClass(), GET_MEMBER_NAME_CHECKED(UPCGInteractiveToolSettings, ActorClassToSpawn)));
474 Вызывает PostEditChangeProperty(Event)
```

<a id="sym-583875"></a>

## UPCGInteractiveToolSettings::SetActorLabel

Plugins/PCG/Source/PCGEditor/Private/EditorMode/Tools/PCGInteractiveToolSettings.cpp, строка 477 · function

```
void UPCGInteractiveToolSettings::SetActorLabel(FName InLabel)
```

AST · строки 477–483

```
479 Записывает в NewActorName значение InLabel == NAME_None ? GetDefault<UPCGEditorModeSettings>()->DefaultNewActorName : InLabel
481 Объявляет — FPropertyChangedEvent Event(FindFProperty<FProperty>(UPCGInteractiveToolSettings::StaticClass(), GET_MEMBER_NAME_CHECKED(UPCGInteractiveToolSettings, NewActorName)));
482 Вызывает PostEditChangeProperty(Event)
```

<a id="sym-583876"></a>

## UPCGInteractiveToolSettings::FindOrGeneratePCGComponent

Plugins/PCG/Source/PCGEditor/Private/EditorMode/Tools/PCGInteractiveToolSettings.cpp, строка 485 · function

```
UPCGComponent * UPCGInteractiveToolSettings::FindOrGeneratePCGComponent(AActor & OwningActor) const
```

AST · строки 485–499

```
487 Объявляет — using namespace UE::PCG::EditorMode;
489 Объявляет — UPCGComponent* PCGComponent = PCGComponent::Find(&OwningActor, GetToolTag());
491 Если (PCGComponent == nullptr)
493   Записывает в PCGComponent значение PCGComponent::Create(&OwningActor, NewPCGComponentName)
494   Вызывает PCGComponent->SetFlags(RF_Transient)
495   Записывает в GeneratedResources.GeneratedPCGComponent значение PCGComponent
498 Возвращает PCGComponent
```

<a id="sym-583877"></a>

## UPCGInteractiveToolSettings::DeleteGeneratedResources

Plugins/PCG/Source/PCGEditor/Private/EditorMode/Tools/PCGInteractiveToolSettings.cpp, строка 501 · function

```
void UPCGInteractiveToolSettings::DeleteGeneratedResources() const
```

AST · строки 501–554

```
503 Если (GeneratedResources.SpawnedActor.IsValid())
506   Объявляет — FSelectedObjectsChangeList ChangeList;
507   Записывает в ChangeList.ModificationType значение ESelectedObjectsModificationType::Remove
508   Вызывает ChangeList.Actors.Add(GeneratedResources.SpawnedActor.Get())
509   Вызывает Tool->GetToolManager()->RequestSelectionChange(ChangeList)
511   Вызывает GeneratedResources.SpawnedActor->Destroy()
512   Вызывает GeneratedResources.SpawnedActor.Reset()
515 Если (GeneratedResources.GeneratedPCGComponent.IsValid())
517   Объявляет — UPCGSubsystem* Subsystem = GeneratedResources.GeneratedPCGComponent->GetSubsystem();
519   Если (Subsystem)
522     Объявляет — FPCGTaskId CleanupTaskId = GeneratedResources.GeneratedPCGComponent->GetSubsystem()->ScheduleCleanup(GeneratedResources.GeneratedPCGComponent.Get(), true, {});
523     Объявляет — TArray<FPCGTaskId> DestroyTaskDependencies;
524     Если (CleanupTaskId != InvalidPCGTaskId)
526       Вызывает DestroyTaskDependencies.Add(CleanupTaskId)
529     Вызывает GeneratedResources.GeneratedPCGComponent->GetSubsystem()->ScheduleGeneric([PCGComponent = GeneratedResources.GeneratedPCGComponent]() -> bool { if (PCGComponent.IsValid()) { PCGComponent->DestroyComponent(); } return true; }, GeneratedResources.GeneratedPCGComponent.Get(), DestroyTaskDependencies)
542   Вызывает GeneratedResources.GeneratedPCGComponent.Reset()
546 Вызывает WorkingComponentCache.Reset()
547 Если (UPCGComponent* PCGComponent = GetWorkingPCGComponent())
549   Перебор — for(const FName& AddedWorkingDataIdentifier : GeneratedResources.AddedWorkingDataIdentifiers)
551     Вызывает PCGComponent->ToolDataContainer.RemoveToolData(AddedWorkingDataIdentifier)
```

<a id="sym-583878"></a>

## UPCGInteractiveToolSettings::DeleteGeneratedResources::__anon4310af2c0402

Plugins/PCG/Source/PCGEditor/Private/EditorMode/Tools/PCGInteractiveToolSettings.cpp, строка 530 · function

```
bool UPCGInteractiveToolSettings::DeleteGeneratedResources::__anon4310af2c0402()
```

Лямбда AST · строки 530–537

```
529 Захват лямбды — [PCGComponent = GeneratedResources.GeneratedPCGComponent]
531 Если (PCGComponent.IsValid())
533   Вызывает PCGComponent->DestroyComponent()
536 Возвращает true
```

<a id="sym-583879"></a>

## UPCGInteractiveToolSettings::TryLoadDefaults

Plugins/PCG/Source/PCGEditor/Private/EditorMode/Tools/PCGInteractiveToolSettings.cpp, строка 556 · function

```
TValueOrError<bool,FText> UPCGInteractiveToolSettings::TryLoadDefaults()
```

AST · строки 556–593

```
558 Вызывает check(!HasAnyFlags(RF_ClassDefaultObject))
559 Если (UPCGGraphInterface* DefaultGraphInterface = CastChecked<UPCGGraphInterface>(GetDefaultGraph().TryLoad(), ECastCheckedType::NullAllowed))
561   Объявляет — TOptional<FPCGGraphToolData> GraphToolData = DefaultGraphInterface->GetGraphToolData();
562   Если (GraphToolData.IsSet() == false || GraphToolData.GetValue().CompatibleToolTags.Contains(GetToolTag()) == false)
564     Возвращает MakeError(FText::FormatOrdered(LOCTEXT("DefaultGraph_IncompatibleToolTag", "Graph {0} does not have compatible tool tag {1}"), FText::FromString(GetPathNameSafe(DefaultGraphInterface)), FText::FromName(GetToolTag())))
567   Объявляет — TSubclassOf<AActor> DefaultActorClassToSpawn = GraphToolData.GetValue().InitialActorClassToSpawn;
569   Если (!IsActorClassCompatible(DefaultActorClassToSpawn))
571     Если (TOptional<TSubclassOf<AActor>> FallbackClass = GetFallbackActorClassToSpawn())
573       Записывает в DefaultActorClassToSpawn значение FallbackClass.GetValue()
577   Если (!IsActorClassCompatible(DefaultActorClassToSpawn))
579     Возвращает MakeError(LOCTEXT("DefaultActorClassToSpawn_Invalid", "No valid spawn class found."))
583   Вызывает SetToolGraph(DefaultGraphInterface)
584   Вызывает SetActorClassToSpawn(DefaultActorClassToSpawn)
585   Вызывает SetDataInstance(GetDefaultDataInstanceName())
586   Вызывает SetActorLabel(GraphToolData.GetValue().NewActorLabel)
588   Возвращает MakeValue(true)
591 Объявляет — FText Message = LOCTEXT("DefaultGraph_NotFound", "No default graph found for tool settings {0}. Please specify a graph with tool tag {1} under Editor Preferences -> PCG Editor Mode Settings");
592 Возвращает MakeError(FText::FormatOrdered(Message, GetClass()->GetDisplayNameText(), FText::FromName(GetToolTag())))
```

<a id="sym-583880"></a>

## UPCGInteractiveToolSettings::Tick

Plugins/PCG/Source/PCGEditor/Private/EditorMode/Tools/PCGInteractiveToolSettings.cpp, строка 595 · function

```
void UPCGInteractiveToolSettings::Tick(float DeltaTime)
```

AST · строки 595–602

```
597 Обновляет GraphRefreshTimer операцией -= с DeltaTime
598 Если (GraphRefreshTimer < 0.f)
600   Вызывает OnRefresh()
```

<a id="sym-583881"></a>

## UPCGInteractiveToolSettings::IsTickable

Plugins/PCG/Source/PCGEditor/Private/EditorMode/Tools/PCGInteractiveToolSettings.cpp, строка 604 · function

```
bool UPCGInteractiveToolSettings::IsTickable() const
```

AST · строки 604–607

```
606 Возвращает HasAnyFlags(RF_ClassDefaultObject | RF_MirroredGarbage) == false
```

<a id="sym-583882"></a>

## UPCGInteractiveToolSettings::GetStatId

Plugins/PCG/Source/PCGEditor/Private/EditorMode/Tools/PCGInteractiveToolSettings.cpp, строка 609 · function

```
TStatId UPCGInteractiveToolSettings::GetStatId() const
```

Передаёт управление RETURN_QUICK_DECLARE_CYCLE_STAT с аргументами FPCGInteractiveToolSettings, STATGROUP_Tickables. Сам вызов записан как отдельная инструкция.

AST · строки 609–612

```
611 Вызывает RETURN_QUICK_DECLARE_CYCLE_STAT(FPCGInteractiveToolSettings, STATGROUP_Tickables)
```

<a id="sym-583883"></a>

## UPCGInteractiveToolSettings::OnRefresh

Plugins/PCG/Source/PCGEditor/Private/EditorMode/Tools/PCGInteractiveToolSettings.cpp, строка 614 · function

```
void UPCGInteractiveToolSettings::OnRefresh()
```

AST · строки 614–635

```
616 Если (HasAnyFlags(RF_MirroredGarbage) == false)
619   Вызывает CommitPropertyChangedEvents()
621   Если (bTryToGenerate)
623     Если (UPCGComponent* PCGComponent = GetWorkingPCGComponent())
625       Вызывает PCGComponent->GenerateLocal(/*bForce=*/true)
626       Записывает в bTryToGenerate значение !PCGComponent->IsGenerating()
631   Записывает в GraphRefreshTimer значение GetDefault<UPCGEditorModeSettings>()->GraphRefreshRate
633   Вызывает OnRefreshInternal()
```

<a id="sym-583884"></a>

## UPCGInteractiveToolSettings::HasSpawnedActor

Plugins/PCG/Source/PCGEditor/Private/EditorMode/Tools/PCGInteractiveToolSettings.cpp, строка 637 · function

```
bool UPCGInteractiveToolSettings::HasSpawnedActor() const
```

Возвращает результат GeneratedResources.SpawnedActor.IsValid без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 637–640

```
639 Возвращает GeneratedResources.SpawnedActor.IsValid()
```

<a id="sym-583885"></a>

## UPCGInteractiveToolSettings::HasGeneratedPCGComponent

Plugins/PCG/Source/PCGEditor/Private/EditorMode/Tools/PCGInteractiveToolSettings.cpp, строка 642 · function

```
bool UPCGInteractiveToolSettings::HasGeneratedPCGComponent() const
```

Возвращает результат GeneratedResources.GeneratedPCGComponent.IsValid без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 642–645

```
644 Возвращает GeneratedResources.GeneratedPCGComponent.IsValid()
```

<a id="sym-583886"></a>

## UPCGInteractiveToolSettings::CacheGraphInstance

Plugins/PCG/Source/PCGEditor/Private/EditorMode/Tools/PCGInteractiveToolSettings.cpp, строка 647 · function

```
void UPCGInteractiveToolSettings::CacheGraphInstance(UPCGGraphInstance * InGraphInstance)
```

AST · строки 647–653

```
649 Если (InGraphInstance)
651   Записывает в GraphInstanceCache значение DuplicateObject(InGraphInstance, this)
```

<a id="sym-583887"></a>

## UPCGInteractiveToolSettings::RestoreGraphInstanceInitialState

Plugins/PCG/Source/PCGEditor/Private/EditorMode/Tools/PCGInteractiveToolSettings.cpp, строка 655 · function

```
void UPCGInteractiveToolSettings::RestoreGraphInstanceInitialState(UPCGGraphInstance * OutGraphInstance)
```

AST · строки 655–689

```
658 Если (OutGraphInstance && GraphInstanceCache && OutGraphInstance->GetGraph() == GraphInstanceCache->GetGraph())
661   Если (ensure(OutGraphInstance->ParametersOverrides.Parameters.HasSameLayout(GraphInstanceCache->ParametersOverrides.Parameters)))
663     Записывает в OutGraphInstance->ParametersOverrides значение GraphInstanceCache->ParametersOverrides
664     Вызывает OutGraphInstance->OnGraphParametersChanged(EPCGGraphParameterEvent::UndoRedo, NAME_None)
667 Иначе
669   Если (UPCGComponent* PCGComponent = GetWorkingPCGComponent())
671     Если (GraphInstanceCache)
673       Вызывает PCGComponent->SetGraph(GraphInstanceCache->GetGraph())
674       Если (UPCGGraphInstance* Instance = PCGComponent->GetGraphInstance())
676         Записывает в Instance->ParametersOverrides значение GraphInstanceCache->ParametersOverrides
677         Вызывает Instance->OnGraphParametersChanged(EPCGGraphParameterEvent::UndoRedo, NAME_None)
680       Вызывает SetToolGraph(PCGComponent->GetGraph())
682     Иначе
684       Вызывает PCGComponent->SetGraph(nullptr)
685       Вызывает SetToolGraph(nullptr)
```

<a id="sym-583888"></a>

## UPCGInteractiveToolSettings::GetCompatibleActorClassFromGraphOrFallback

Plugins/PCG/Source/PCGEditor/Private/EditorMode/Tools/PCGInteractiveToolSettings.cpp, строка 691 · function

```
TSubclassOf<AActor> UPCGInteractiveToolSettings::GetCompatibleActorClassFromGraphOrFallback() const
```

AST · строки 691–722

```
693 Объявляет — TSubclassOf<AActor> Result = nullptr;
695 Если (ToolGraph)
697   Объявляет — TOptional<FPCGGraphToolData> GraphToolData = ToolGraph->GetGraphToolData();
699   Если (GraphToolData.IsSet())
701     Объявляет — TSubclassOf<AActor> GraphToolDataActorClass = GraphToolData->InitialActorClassToSpawn;
704     Если (GraphToolDataActorClass && IsActorClassCompatible(GraphToolDataActorClass))
706       Записывает в Result значение GraphToolDataActorClass
712 Если (Result == nullptr)
714   Объявляет — TOptional<TSubclassOf<AActor>> FallbackClass = GetFallbackActorClassToSpawn();
715   Если (FallbackClass.IsSet() && FallbackClass.GetValue() != nullptr && IsActorClassCompatible(FallbackClass.GetValue()))
717     Записывает в Result значение FallbackClass.GetValue()
721 Возвращает Result
```

<a id="sym-583889"></a>

## UPCGInteractiveToolSettings::CommitPropertyChangedEvents

Plugins/PCG/Source/PCGEditor/Private/EditorMode/Tools/PCGInteractiveToolSettings.cpp, строка 724 · function

```
void UPCGInteractiveToolSettings::CommitPropertyChangedEvents()
```

AST · строки 724–735

```
726 Перебор — for(auto& Pair : PropertyChangedEventQueue)
728   Если (Pair.Key.IsValid())
730     Вызывает FCoreUObjectDelegates::OnObjectPropertyChanged.Broadcast(Pair.Key.Get(), Pair.Value)
734 Вызывает PropertyChangedEventQueue.Empty()
```

<a id="sym-583890"></a>

## UPCGInteractiveToolSettings::OnKeyPressed

Plugins/PCG/Source/PCGEditor/Private/EditorMode/Tools/PCGInteractiveToolSettings.cpp, строка 737 · function

```
void UPCGInteractiveToolSettings::OnKeyPressed(const FKey & InKeyID)
```

AST · строки 737–790

```
739 Объявляет — TArray<FName> ValidDataInstanceNames = GetDataInstanceNamesForGraph();
741 Объявляет — int32 Index = INDEX_NONE;
743 Если (InKeyID == EKeys::One)
745   Записывает в Index значение 1
747 Иначе
747   Если (InKeyID == EKeys::Two)
749     Записывает в Index значение 2
751   Иначе
751     Если (InKeyID == EKeys::Three)
753       Записывает в Index значение 3
755     Иначе
755       Если (InKeyID == EKeys::Four)
757         Записывает в Index значение 4
759       Иначе
759         Если (InKeyID == EKeys::Five)
761           Записывает в Index значение 5
763         Иначе
763           Если (InKeyID == EKeys::Six)
765             Записывает в Index значение 6
767           Иначе
767             Если (InKeyID == EKeys::Seven)
769               Записывает в Index значение 7
771             Иначе
771               Если (InKeyID == EKeys::Eight)
773                 Записывает в Index значение 8
775               Иначе
775                 Если (InKeyID == EKeys::Nine)
777                   Записывает в Index значение 9
779                 Иначе
779                   Если (InKeyID == EKeys::Zero)
781                     Записывает в Index значение 10
784 Операция — Index--
786 Если (ValidDataInstanceNames.IsValidIndex(Index))
788   Вызывает SetDataInstance(ValidDataInstanceNames[Index])
```

<a id="sym-583891"></a>

## UPCGInteractiveToolSettings::PostWorkingDataInitialized

Plugins/PCG/Source/PCGEditor/Private/EditorMode/Tools/PCGInteractiveToolSettings.cpp, строка 792 · function

```
void UPCGInteractiveToolSettings::PostWorkingDataInitialized(FPCGInteractiveToolWorkingData * WorkingData) const
```

AST · строки 792–794

```
793 Пустое тело функции.
```

<a id="sym-583892"></a>

## UPCGInteractiveToolSettings::OnPropertyModified

Plugins/PCG/Source/PCGEditor/Private/EditorMode/Tools/PCGInteractiveToolSettings.cpp, строка 796 · function

```
void UPCGInteractiveToolSettings::OnPropertyModified(UObject * Object,FProperty * Property)
```

AST · строки 796–904

```
798 Если (Object != this || Property == nullptr)
800   Завершает вызов без значения
803 Если (Property->GetFName() == GET_MEMBER_NAME_CHECKED(UPCGInteractiveToolSettings, ToolGraph))
805   Если (UPCGComponent* WorkingComponent = GetWorkingPCGComponent())
807     Если (ToolGraph != WorkingComponent->GetGraph())
809       Вызывает WorkingComponent->SetGraph(ToolGraph)
813   Если (ToolGraph)
815     Объявляет — TOptional<FPCGGraphToolData> GraphToolData = ToolGraph->GetGraphToolData();
817     Если (GraphToolData.IsSet())
820       Вызывает SetActorClassToSpawn(GetCompatibleActorClassFromGraphOrFallback())
821       Вызывает SetActorLabel(GraphToolData.GetValue().NewActorLabel)
826   Объявляет — FName DefaultDataInstanceName = GetDefaultDataInstanceName();
827   Вызывает SetDataInstance(DefaultDataInstanceName)
830   Если (InitializeWorkingDataForGraph())
833     Если (UPCGComponent* PCGComponent = GetWorkingPCGComponent())
835       Вызывает PCGComponent->GenerateLocal(/*bForce=*/true)
839 Иначе
839   Если (Property->GetFName() == GET_MEMBER_NAME_CHECKED(UPCGInteractiveToolSettings, DataInstance))
841     Если (InitializeWorkingData(DataInstance))
844       Если (UPCGComponent* PCGComponent = GetWorkingPCGComponent())
846         Вызывает PCGComponent->GenerateLocal(/*bForce=*/true)
850   Иначе
850     Если (Property->GetFName() == GET_MEMBER_NAME_CHECKED(UPCGInteractiveToolSettings, ActorClassToSpawn))
853       Если (HasSpawnedActor() && EditActor->GetClass() != ActorClassToSpawn.Get())
856         Если (!IsActorClassCompatible(ActorClassToSpawn))
858           Объявляет — FNotificationInfo Info(LOCTEXT("InvalidActorClassSelected_Notification", "Class is invalid for tool. Resetting to base class."));
859           Вызывает FSlateNotificationManager::Get().AddNotification(Info)->SetCompletionState(SNotificationItem::CS_Fail)
861           Записывает в ActorClassToSpawn значение GetCompatibleActorClassFromGraphOrFallback()
865         Если (!IsActorClassCompatible(ActorClassToSpawn))
867           Объявляет — FNotificationInfo Info(LOCTEXT("InvalidActorClassSelected_ToolShutdown_Notification", "No base class found. Shutting down tool."));
868           Записывает в Info.ExpireDuration значение 3.f
869           Вызывает FSlateNotificationManager::Get().AddNotification(Info)->SetCompletionState(SNotificationItem::CS_Fail)
870           Вызывает Tool->GetToolManager()->DeactivateTool(EToolSide::Left, EToolShutdownType::Cancel)
871           Завершает вызов без значения
874         Объявляет — AActor* PreviouslySpawnedActor = EditActor.Get();
875         Объявляет — UPCGComponent* PreviousComponent = GetWorkingPCGComponent();
876         Записывает в EditActor значение nullptr
877         Записывает в GeneratedResources.SpawnedActor значение nullptr
878         Записывает в GeneratedResources.GeneratedPCGComponent значение nullptr
879         Вызывает WorkingComponentCache.Reset()
880         Вызывает WorkingDataToolStartSet.Reset()
883         Объявляет — FSelectedObjectsChangeList ChangeList;
884         Записывает в ChangeList.ModificationType значение ESelectedObjectsModificationType::Clear
885         Вызывает Tool->GetToolManager()->RequestSelectionChange(ChangeList)
887         Вызывает InitActorAndComponent()
888         Если (UPCGComponent* NewComponent = GetWorkingPCGComponent(); NewComponent && PreviousComponent && NewComponent->GetGraph() == PreviousComponent->GetGraph())
891           Записывает в NewComponent->GetGraphInstance()->ParametersOverrides значение PreviousComponent->GetGraphInstance()->ParametersOverrides
892           Вызывает NewComponent->GetGraphInstance()->OnGraphParametersChanged(EPCGGraphParameterEvent::UndoRedo, NAME_None)
896         Вызывает InitializeWorkingDataForGraph()
901         Вызывает PreviouslySpawnedActor->Destroy()
```

<a id="sym-583893"></a>

## UPCGInteractiveToolSettings::OnRefreshInternal

Plugins/PCG/Source/PCGEditor/Private/EditorMode/Tools/PCGInteractiveToolSettings.cpp, строка 906 · function

```
void UPCGInteractiveToolSettings::OnRefreshInternal()
```

AST · строки 906–908

```
907 Пустое тело функции.
```

<a id="sym-583894"></a>

## UPCGInteractiveToolSettings::GetDefaultGraph

Plugins/PCG/Source/PCGEditor/Private/EditorMode/Tools/PCGInteractiveToolSettings.cpp, строка 910 · function

```
FSoftObjectPath UPCGInteractiveToolSettings::GetDefaultGraph() const
```

AST · строки 910–926

```
912 Объявляет — const FPCGPerInteractiveToolSettingSettings* Settings = GetDefault<UPCGEditorModeSettings>()->InteractiveToolSettings.FindByPredicate([this](const FPCGPerInteractiveToolSettingSettings& SettingsCandidate) { return SettingsCandidate.SettingsClass == this->GetClass(); });
917 Если (Settings != nullptr)
919   Если (Settings->DefaultGraph.ToSoftObjectPath().IsAsset())
921     Возвращает Settings->DefaultGraph.ToSoftObjectPath()
925 Возвращает FSoftObjectPath()
```

<a id="sym-583895"></a>

## UPCGInteractiveToolSettings::GetDefaultGraph::__anon4310af2c0502

Plugins/PCG/Source/PCGEditor/Private/EditorMode/Tools/PCGInteractiveToolSettings.cpp, строка 913 · function

```
UPCGInteractiveToolSettings::GetDefaultGraph::__anon4310af2c0502(const FPCGPerInteractiveToolSettingSettings& SettingsCandidate)
```

Лямбда AST · строки 913–915

```
912 Захват лямбды — [this]
914 Возвращает SettingsCandidate.SettingsClass == this->GetClass()
```

<a id="sym-583896"></a>

## UPCGInteractiveToolSettings::GetWorkingActorClass

Plugins/PCG/Source/PCGEditor/Private/EditorMode/Tools/PCGInteractiveToolSettings.cpp, строка 928 · function

```
TSubclassOf<AActor> UPCGInteractiveToolSettings::GetWorkingActorClass() const
```

AST · строки 928–931

```
930 Возвращает ActorClassToSpawn
```

<a id="sym-583897"></a>

## UPCGInteractiveToolSettings::GraphAssetFilter

Plugins/PCG/Source/PCGEditor/Private/EditorMode/Tools/PCGInteractiveToolSettings.cpp, строка 933 · function

```
bool UPCGInteractiveToolSettings::GraphAssetFilter(const FAssetData & AssetData) const
```

AST · строки 933–957

```
935 Объявляет — using namespace UE::PCG::EditorMode;
938 Если (AssetData.GetClass()->IsChildOf<UPCGGraphInterface>() == false)
940   Возвращает true
944 Если (!Utility::DoesPCGGraphInterfaceHaveToolTag(GetToolTag(), AssetData))
946   Возвращает true
950 Если (!EditActor.IsValid() || GeneratedResources.SpawnedActor == EditActor.Get())
952   Возвращает false
956 Возвращает !Utility::IsPCGGraphInterfaceCompatibleWithActor(EditActor.Get(), AssetData)
```

<a id="sym-583898"></a>

## UPCGInteractiveToolSettings::UsesExistingActor

Plugins/PCG/Source/PCGEditor/Private/EditorMode/Tools/PCGInteractiveToolSettings.cpp, строка 959 · function

```
bool UPCGInteractiveToolSettings::UsesExistingActor() const
```

AST · строки 959–962

```
961 Возвращает !GeneratedResources.SpawnedActor.IsValid() && EditActor.IsValid()
```

<a id="sym-583899"></a>

## UPCGInteractiveToolSettings::GetWorkingPCGComponent

Plugins/PCG/Source/PCGEditor/Private/EditorMode/Tools/PCGInteractiveToolSettings.cpp, строка 964 · function

```
UPCGComponent * UPCGInteractiveToolSettings::GetWorkingPCGComponent() const
```

AST · строки 964–972

```
966 Если (WorkingComponentCache.IsValid() == false)
968   Записывает в WorkingComponentCache значение UE::PCG::EditorMode::PCGComponent::Find(EditActor.Get(), GetToolTag())
971 Возвращает WorkingComponentCache.Get()
```

<a id="sym-583900"></a>

## UPCGInteractiveToolSettings::GetGraphInstance

Plugins/PCG/Source/PCGEditor/Private/EditorMode/Tools/PCGInteractiveToolSettings.cpp, строка 974 · function

```
UPCGGraphInstance * UPCGInteractiveToolSettings::GetGraphInstance() const
```

AST · строки 974–982

```
976 Если (UPCGComponent* PCGComponent = GetWorkingPCGComponent())
978   Возвращает PCGComponent->GetGraphInstance()
981 Возвращает nullptr
```

<a id="sym-583901"></a>

## UPCGInteractiveToolSettings::GetDataInstanceNamesForGraph

Plugins/PCG/Source/PCGEditor/Private/EditorMode/Tools/PCGInteractiveToolSettings.cpp, строка 984 · function

```
TArray<FName> UPCGInteractiveToolSettings::GetDataInstanceNamesForGraph() const
```

AST · строки 984–994

```
986 Объявляет — TArray<FName> Result = GetValidDataInstanceNamesForGraph();
988 Если (Result.IsEmpty())
990   Вызывает Result.Add(GetDefaultDataInstanceName())
993 Возвращает Result
```

<a id="sym-583902"></a>

## UPCGInteractiveToolSettings::GetValidDataInstanceNamesForGraph

Plugins/PCG/Source/PCGEditor/Private/EditorMode/Tools/PCGInteractiveToolSettings.cpp, строка 996 · function

```
TArray<FName> UPCGInteractiveToolSettings::GetValidDataInstanceNamesForGraph() const
```

AST · строки 996–1022

```
998 Объявляет — TArray<FName> Result;
1000 Если (ToolGraph == nullptr)
1002   Возвращает Result
1005 Объявляет — TArray<UPCGNode*> Nodes = ToolGraph->GetGraph()->FindNodesWithSettings(UPCGDataFromTool::StaticClass(), /*bRecursive=*/true);
1007 Объявляет — FName ToolTag = GetToolTag();
1008 Перебор — for (UPCGNode* Node : Nodes)
1010   Если (UPCGDataFromTool* DataFromTool = Cast<UPCGDataFromTool>(Node->GetSettings()))
1012     Если (DataFromTool->ToolTag != ToolTag)
1014       Переходит к следующей итерации — continue;
1017     Вызывает Result.AddUnique(DataFromTool->DataInstance)
1021 Возвращает Result
```

<a id="sym-583903"></a>

## UPCGInteractiveToolSettings::GetDefaultDataInstanceName

Plugins/PCG/Source/PCGEditor/Private/EditorMode/Tools/PCGInteractiveToolSettings.cpp, строка 1024 · function

```
FName UPCGInteractiveToolSettings::GetDefaultDataInstanceName() const
```

AST · строки 1024–1042

```
1026 Объявляет — TArray<FName> ValidDataInstanceNames = GetValidDataInstanceNamesForGraph();
1030 Если (ValidDataInstanceNames.Contains(NAME_None))
1032   Возвращает NAME_None
1036 Если (ValidDataInstanceNames.Num() > 0)
1038   Возвращает ValidDataInstanceNames[0]
1041 Возвращает NAME_None
```

<a id="sym-583904"></a>

## UPCGInteractiveToolSettings::GetWorkingDataIdentifier

Plugins/PCG/Source/PCGEditor/Private/EditorMode/Tools/PCGInteractiveToolSettings.cpp, строка 1044 · function

```
FName UPCGInteractiveToolSettings::GetWorkingDataIdentifier(FName DataInstanceIdentifier) const
```

AST · строки 1044–1055

```
1046 Объявляет — FNameBuilder DataIdentifierBuilder(GetToolTag());
1048 Если (DataInstanceIdentifier.IsNone() == false)
1050   Вызывает DataIdentifierBuilder.AppendChar('.')
1051   Вызывает DataIdentifierBuilder.Append(DataInstanceIdentifier.ToString())
1054 Возвращает DataIdentifierBuilder.ToString()
```

<a id="sym-583905"></a>

## UE::PCG::EditorMode::Tool::Shutdown

Plugins/PCG/Source/PCGEditor/Private/EditorMode/Tools/PCGInteractiveToolSettings.h, строка 19 · prototype

```
void UE::PCG::EditorMode::Tool::Shutdown(UInteractiveTool * InTool,EToolShutdownType ShutdownType)
```

[Разбор связанной реализации](symbols-0584.md#sym-583854)

<a id="sym-583906"></a>

## UPCGInteractiveToolBaseSettings::Initialize

Plugins/PCG/Source/PCGEditor/Private/EditorMode/Tools/PCGInteractiveToolSettings.h, строка 35 · prototype

```
TValueOrError<bool,FText> UPCGInteractiveToolBaseSettings::Initialize(UInteractiveTool * InTool)
```

[Разбор связанной реализации](symbols-0584.md#sym-583855)

<a id="sym-583907"></a>

## UPCGInteractiveToolBaseSettings::Apply

Plugins/PCG/Source/PCGEditor/Private/EditorMode/Tools/PCGInteractiveToolSettings.h, строка 36 · function

```
void UPCGInteractiveToolBaseSettings::Apply(UInteractiveTool * OwningTool)
```

AST · строки 36–36

```
36 Пустое тело функции.
```

<a id="sym-583908"></a>

## UPCGInteractiveToolBaseSettings::Cancel

Plugins/PCG/Source/PCGEditor/Private/EditorMode/Tools/PCGInteractiveToolSettings.h, строка 37 · function

```
void UPCGInteractiveToolBaseSettings::Cancel(UInteractiveTool * OwningTool)
```

AST · строки 37–37

```
37 Пустое тело функции.
```

<a id="sym-583909"></a>

## UPCGInteractiveToolBaseSettings::Shutdown

Plugins/PCG/Source/PCGEditor/Private/EditorMode/Tools/PCGInteractiveToolSettings.h, строка 38 · function

```
void UPCGInteractiveToolBaseSettings::Shutdown()
```

AST · строки 38–38

```
38 Пустое тело функции.
```

<a id="sym-583910"></a>

## UPCGInteractiveToolBaseSettings::IsSelectionAllowed

Plugins/PCG/Source/PCGEditor/Private/EditorMode/Tools/PCGInteractiveToolSettings.h, строка 39 · function

```
bool UPCGInteractiveToolBaseSettings::IsSelectionAllowed(AActor * InActor,bool bInSelection) const
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 39–39

```
39 Возвращает true
```

<a id="sym-583911"></a>

## UPCGInteractiveToolBaseSettings::GetToolTag

Plugins/PCG/Source/PCGEditor/Private/EditorMode/Tools/PCGInteractiveToolSettings.h, строка 42 · prototype

```
FName UPCGInteractiveToolBaseSettings::GetToolTag() const
```

Явное объявление · строки 42–42

```
Объявление использует PURE_VIRTUAL. При CHECK_PUREVIRTUALS макрос разворачивается в = 0. В другой конфигурации базовое тело вызывает LowLevelFatalError и содержит переданные дополнительные выражения. Определения — Source/Runtime/Core/Public/Misc/CoreMiscDefines.h:99–103.
```

<a id="sym-583912"></a>

## UPCGInteractiveToolSettings::UPCGInteractiveToolSettings

Plugins/PCG/Source/PCGEditor/Private/EditorMode/Tools/PCGInteractiveToolSettings.h, строка 54 · prototype

```
UPCGInteractiveToolSettings::UPCGInteractiveToolSettings()
```

[Разбор связанной реализации](symbols-0584.md#sym-583856)

<a id="sym-583913"></a>

## UPCGInteractiveToolSettings::~UPCGInteractiveToolSettings

Plugins/PCG/Source/PCGEditor/Private/EditorMode/Tools/PCGInteractiveToolSettings.h, строка 55 · prototype

```
UPCGInteractiveToolSettings::~UPCGInteractiveToolSettings()
```

Явное объявление · строки 55–55

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-583914"></a>

## UPCGInteractiveToolSettings::Initialize

Plugins/PCG/Source/PCGEditor/Private/EditorMode/Tools/PCGInteractiveToolSettings.h, строка 57 · prototype

```
TValueOrError<bool,FText> UPCGInteractiveToolSettings::Initialize(UInteractiveTool * InTool)
```

[Разбор связанной реализации](symbols-0584.md#sym-583857)

<a id="sym-583915"></a>

## UPCGInteractiveToolSettings::Apply

Plugins/PCG/Source/PCGEditor/Private/EditorMode/Tools/PCGInteractiveToolSettings.h, строка 58 · prototype

```
void UPCGInteractiveToolSettings::Apply(UInteractiveTool * OwningTool)
```

[Разбор связанной реализации](symbols-0584.md#sym-583860)

<a id="sym-583916"></a>

## UPCGInteractiveToolSettings::Cancel

Plugins/PCG/Source/PCGEditor/Private/EditorMode/Tools/PCGInteractiveToolSettings.h, строка 59 · prototype

```
void UPCGInteractiveToolSettings::Cancel(UInteractiveTool * OwningTool)
```

[Разбор связанной реализации](symbols-0584.md#sym-583862)

<a id="sym-583917"></a>

## UPCGInteractiveToolSettings::Shutdown

Plugins/PCG/Source/PCGEditor/Private/EditorMode/Tools/PCGInteractiveToolSettings.h, строка 60 · prototype

```
void UPCGInteractiveToolSettings::Shutdown()
```

[Разбор связанной реализации](symbols-0584.md#sym-583863)

<a id="sym-583918"></a>

## UPCGInteractiveToolSettings::PostEditChangeProperty

Plugins/PCG/Source/PCGEditor/Private/EditorMode/Tools/PCGInteractiveToolSettings.h, строка 61 · prototype

```
void UPCGInteractiveToolSettings::PostEditChangeProperty(FPropertyChangedEvent & PropertyChangedEvent)
```

[Разбор связанной реализации](symbols-0584.md#sym-583864)

<a id="sym-583919"></a>

## UPCGInteractiveToolSettings::RestoreProperties

Plugins/PCG/Source/PCGEditor/Private/EditorMode/Tools/PCGInteractiveToolSettings.h, строка 64 · prototype

```
void UPCGInteractiveToolSettings::RestoreProperties(UInteractiveTool * RestoreToTool,const FString & CacheIdentifier=TEXT (""))
```

[Разбор связанной реализации](symbols-0584.md#sym-583865)

Комментарий исходника

```
~Begin interface UInteractiveToolPropertySet
```

<a id="sym-583920"></a>

## UPCGInteractiveToolSettings::IsSelectionAllowed

Plugins/PCG/Source/PCGEditor/Private/EditorMode/Tools/PCGInteractiveToolSettings.h, строка 68 · prototype

```
bool UPCGInteractiveToolSettings::IsSelectionAllowed(AActor * InActor,bool bInSelection) const
```

[Разбор связанной реализации](symbols-0584.md#sym-583866)

Комментарий исходника

```
By default, when a tool is active, we can only select the Edit Actor in the Outliner.
```

<a id="sym-583921"></a>

## UPCGInteractiveToolSettings::CanResetToolData

Plugins/PCG/Source/PCGEditor/Private/EditorMode/Tools/PCGInteractiveToolSettings.h, строка 71 · prototype

```
bool UPCGInteractiveToolSettings::CanResetToolData(FName DataInstanceIdentifier)
```

[Разбор связанной реализации](symbols-0584.md#sym-583867)

Комментарий исходника

```
Whether tool data can be reset. Controls visibility of the Reset button in the UI.
```

<a id="sym-583922"></a>

## UPCGInteractiveToolSettings::RegisterPropertyWatchers

Plugins/PCG/Source/PCGEditor/Private/EditorMode/Tools/PCGInteractiveToolSettings.h, строка 74 · prototype

```
void UPCGInteractiveToolSettings::RegisterPropertyWatchers()
```

[Разбор связанной реализации](symbols-0584.md#sym-583868)

Комментарий исходника

```
Register property watchers and callbacks in here.
```

<a id="sym-583923"></a>

## UPCGInteractiveToolSettings::CanHandleMultipleActorSelection

Plugins/PCG/Source/PCGEditor/Private/EditorMode/Tools/PCGInteractiveToolSettings.h, строка 76 · function

```
bool UPCGInteractiveToolSettings::CanHandleMultipleActorSelection() const
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 76–76

```
76 Возвращает false
```

<a id="sym-583924"></a>

## UPCGInteractiveToolSettings::InitializeWorkingData

Plugins/PCG/Source/PCGEditor/Private/EditorMode/Tools/PCGInteractiveToolSettings.h, строка 83 · prototype

```
bool UPCGInteractiveToolSettings::InitializeWorkingData(FName DataInstanceIdentifier=NAME_None,bool bAllowRetryAfterInit=true)
```

[Разбор связанной реализации](symbols-0584.md#sym-583871)

Комментарий исходника

```
Initializes or finds the working data associated with the data instance identifier.
If NAME_None, the ToolTag is used as identifier.
If bAllowRetryAfterInit is true, if the data was properly initialized, it will retry (once) after. Otherwise, it will not.
@returns Whether new working data was created and initialized.
False does not imply working data is invalid; just that it didn't get created.
```

<a id="sym-583925"></a>

## UPCGInteractiveToolSettings::GetToolGraph

Plugins/PCG/Source/PCGEditor/Private/EditorMode/Tools/PCGInteractiveToolSettings.h, строка 85 · function

```
UPCGGraphInterface * UPCGInteractiveToolSettings::GetToolGraph() const
```

AST · строки 85–85

```
85 Возвращает ToolGraph
```

<a id="sym-583926"></a>

## UPCGInteractiveToolSettings::SetToolGraph

Plugins/PCG/Source/PCGEditor/Private/EditorMode/Tools/PCGInteractiveToolSettings.h, строка 86 · prototype

```
void UPCGInteractiveToolSettings::SetToolGraph(UPCGGraphInterface * InGraph)
```

[Разбор связанной реализации](symbols-0584.md#sym-583872)

<a id="sym-583927"></a>

## UPCGInteractiveToolSettings::SetDataInstance

Plugins/PCG/Source/PCGEditor/Private/EditorMode/Tools/PCGInteractiveToolSettings.h, строка 88 · prototype

```
void UPCGInteractiveToolSettings::SetDataInstance(FName DataInstanceIdentifier)
```

[Разбор связанной реализации](symbols-0584.md#sym-583873)

<a id="sym-583928"></a>

## UPCGInteractiveToolSettings::GetDefaultGraph

Plugins/PCG/Source/PCGEditor/Private/EditorMode/Tools/PCGInteractiveToolSettings.h, строка 91 · prototype

```
FSoftObjectPath UPCGInteractiveToolSettings::GetDefaultGraph() const
```

[Разбор связанной реализации](symbols-0584.md#sym-583894)

Комментарий исходника

```
A soft object path to the graph asset to load by default for this tool.
```

<a id="sym-583929"></a>

## UPCGInteractiveToolSettings::GetWorkingDataType

Plugins/PCG/Source/PCGEditor/Private/EditorMode/Tools/PCGInteractiveToolSettings.h, строка 94 · prototype

```
const UScriptStruct * UPCGInteractiveToolSettings::GetWorkingDataType() const
```

Явное объявление · строки 94–94

```
Объявление использует PURE_VIRTUAL. При CHECK_PUREVIRTUALS макрос разворачивается в = 0. В другой конфигурации базовое тело вызывает LowLevelFatalError и содержит переданные дополнительные выражения. Определения — Source/Runtime/Core/Public/Misc/CoreMiscDefines.h:99–103.
```

<a id="sym-583930"></a>

## UPCGInteractiveToolSettings::GetWorkingActorClass

Plugins/PCG/Source/PCGEditor/Private/EditorMode/Tools/PCGInteractiveToolSettings.h, строка 98 · prototype

```
TSubclassOf<AActor> UPCGInteractiveToolSettings::GetWorkingActorClass() const
```

[Разбор связанной реализации](symbols-0584.md#sym-583896)

Комментарий исходника

```
The actor to instantiate for edit-purposes when we aren't editing an existing actor. 
If your target actor has any special requirements, create an actor for that purpose and return it in your settings.
```

<a id="sym-583931"></a>

## UPCGInteractiveToolSettings::UsesExistingActor

Plugins/PCG/Source/PCGEditor/Private/EditorMode/Tools/PCGInteractiveToolSettings.h, строка 101 · prototype

```
bool UPCGInteractiveToolSettings::UsesExistingActor() const
```

[Разбор связанной реализации](symbols-0584.md#sym-583898)

Комментарий исходника

```
Whether we are operating on a spawned or a previously-existing actor.
```

<a id="sym-583932"></a>

## UPCGInteractiveToolSettings::SetActorClassToSpawn

Plugins/PCG/Source/PCGEditor/Private/EditorMode/Tools/PCGInteractiveToolSettings.h, строка 103 · prototype

```
void UPCGInteractiveToolSettings::SetActorClassToSpawn(TSubclassOf<AActor> Class)
```

[Разбор связанной реализации](symbols-0584.md#sym-583874)

<a id="sym-583933"></a>

## UPCGInteractiveToolSettings::SetActorLabel

Plugins/PCG/Source/PCGEditor/Private/EditorMode/Tools/PCGInteractiveToolSettings.h, строка 105 · prototype

```
void UPCGInteractiveToolSettings::SetActorLabel(FName InLabel)
```

[Разбор связанной реализации](symbols-0584.md#sym-583875)

<a id="sym-583934"></a>

## UPCGInteractiveToolSettings::IsWorkingActorCompatible

Plugins/PCG/Source/PCGEditor/Private/EditorMode/Tools/PCGInteractiveToolSettings.h, строка 107 · function

```
bool UPCGInteractiveToolSettings::IsWorkingActorCompatible(const AActor * InActor) const
```

AST · строки 107–107

```
107 Возвращает InActor != nullptr && IsWorkingActorCompatibleInternal(InActor)
```

<a id="sym-583935"></a>

## UPCGInteractiveToolSettings::IsActorClassCompatible

Plugins/PCG/Source/PCGEditor/Private/EditorMode/Tools/PCGInteractiveToolSettings.h, строка 108 · function

```
bool UPCGInteractiveToolSettings::IsActorClassCompatible(TSubclassOf<AActor> InClass) const
```

AST · строки 108–108

```
108 Возвращает InClass != nullptr && !InClass->HasAnyClassFlags(CLASS_Abstract) && IsActorClassCompatibleInternal(InClass)
```

<a id="sym-583936"></a>

## UPCGInteractiveToolSettings::GraphAssetFilter

Plugins/PCG/Source/PCGEditor/Private/EditorMode/Tools/PCGInteractiveToolSettings.h, строка 112 · prototype

```
bool UPCGInteractiveToolSettings::GraphAssetFilter(const FAssetData & AssetData) const
```

[Разбор связанной реализации](symbols-0584.md#sym-583897)

Комментарий исходника

```
Filter details view graph selection.
```

<a id="sym-583937"></a>

## UPCGInteractiveToolSettings::HasSpawnedActor

Plugins/PCG/Source/PCGEditor/Private/EditorMode/Tools/PCGInteractiveToolSettings.h, строка 116 · prototype

```
bool UPCGInteractiveToolSettings::HasSpawnedActor() const
```

[Разбор связанной реализации](symbols-0584.md#sym-583884)

Комментарий исходника

```
Returns true if the actor being edited has been spawned by this tool.
```

<a id="sym-583938"></a>

## UPCGInteractiveToolSettings::HasGeneratedPCGComponent

Plugins/PCG/Source/PCGEditor/Private/EditorMode/Tools/PCGInteractiveToolSettings.h, строка 120 · prototype

```
bool UPCGInteractiveToolSettings::HasGeneratedPCGComponent() const
```

[Разбор связанной реализации](symbols-0584.md#sym-583885)

Комментарий исходника

```
Returns true if the pcg component being edited has been spawned by this tool.
```

<a id="sym-583939"></a>

## UPCGInteractiveToolSettings::GetWorkingPCGComponent

Plugins/PCG/Source/PCGEditor/Private/EditorMode/Tools/PCGInteractiveToolSettings.h, строка 122 · prototype

```
UPCGComponent * UPCGInteractiveToolSettings::GetWorkingPCGComponent() const
```

[Разбор связанной реализации](symbols-0584.md#sym-583899)

<a id="sym-583940"></a>

## UPCGInteractiveToolSettings::GetGraphInstance

Plugins/PCG/Source/PCGEditor/Private/EditorMode/Tools/PCGInteractiveToolSettings.h, строка 123 · prototype

```
UPCGGraphInstance * UPCGInteractiveToolSettings::GetGraphInstance() const
```

[Разбор связанной реализации](symbols-0584.md#sym-583900)

<a id="sym-583941"></a>

## UPCGInteractiveToolSettings::GetDataInstanceNamesForGraph

Plugins/PCG/Source/PCGEditor/Private/EditorMode/Tools/PCGInteractiveToolSettings.h, строка 126 · prototype

```
TArray<FName> UPCGInteractiveToolSettings::GetDataInstanceNamesForGraph() const
```

[Разбор связанной реализации](symbols-0584.md#sym-583901)

<a id="sym-583942"></a>

## UPCGInteractiveToolSettings::GetValidDataInstanceNamesForGraph

Plugins/PCG/Source/PCGEditor/Private/EditorMode/Tools/PCGInteractiveToolSettings.h, строка 129 · prototype

```
TArray<FName> UPCGInteractiveToolSettings::GetValidDataInstanceNamesForGraph() const
```

[Разбор связанной реализации](symbols-0584.md#sym-583902)

<a id="sym-583943"></a>

## UPCGInteractiveToolSettings::GetDefaultDataInstanceName

Plugins/PCG/Source/PCGEditor/Private/EditorMode/Tools/PCGInteractiveToolSettings.h, строка 130 · prototype

```
FName UPCGInteractiveToolSettings::GetDefaultDataInstanceName() const
```

[Разбор связанной реализации](symbols-0584.md#sym-583903)

<a id="sym-583944"></a>

## UPCGInteractiveToolSettings::GetTypedWorkingActor

Plugins/PCG/Source/PCGEditor/Private/EditorMode/Tools/PCGInteractiveToolSettings.h, строка 133 · function

```
T * UPCGInteractiveToolSettings::GetTypedWorkingActor() const
```

AST · строки 133–138

```
135 Операция — static_assert(TIsDerivedFrom<T, AActor>::IsDerived, "T needs to be derived from AActor.");
137 Возвращает Cast<T>(EditActor.Get())
```

<a id="sym-583945"></a>

## UPCGInteractiveToolSettings::GetWorkingDataIdentifier

Plugins/PCG/Source/PCGEditor/Private/EditorMode/Tools/PCGInteractiveToolSettings.h, строка 140 · prototype

```
FName UPCGInteractiveToolSettings::GetWorkingDataIdentifier(FName DataInstanceIdentifier=NAME_None) const
```

[Разбор связанной реализации](symbols-0584.md#sym-583904)

<a id="sym-583946"></a>

## UPCGInteractiveToolSettings::GetMutableTypedWorkingData

Plugins/PCG/Source/PCGEditor/Private/EditorMode/Tools/PCGInteractiveToolSettings.h, строка 143 · function

```
T * UPCGInteractiveToolSettings::GetMutableTypedWorkingData(FName DataInstanceIdentifier=NAME_None)
```

AST · строки 143–155

```
145 Операция — static_assert(TIsDerivedFrom<T, FPCGInteractiveToolWorkingData>::IsDerived, "T needs to be derived from FPCGInteractiveToolWorkingData.");
147 Объявляет — FName WorkingDataIdentifier = GetWorkingDataIdentifier(DataInstanceIdentifier);
149 Если (UPCGComponent* PCGComponent = GetWorkingPCGComponent())
151   Возвращает PCGComponent->ToolDataContainer.GetMutableTypedWorkingData<T>(WorkingDataIdentifier)
154 Возвращает nullptr
```

<a id="sym-583947"></a>

## UPCGInteractiveToolSettings::GetTypedWorkingData

Plugins/PCG/Source/PCGEditor/Private/EditorMode/Tools/PCGInteractiveToolSettings.h, строка 158 · function

```
const T * UPCGInteractiveToolSettings::GetTypedWorkingData(FName DataInstanceIdentifier=NAME_None) const
```

AST · строки 158–170

```
160 Операция — static_assert(TIsDerivedFrom<T, FPCGInteractiveToolWorkingData>::IsDerived, "T needs to be derived from FPCGInteractiveToolWorkingData.");
162 Объявляет — FName WorkingDataIdentifier = GetWorkingDataIdentifier(DataInstanceIdentifier);
164 Если (UPCGComponent* PCGComponent = GetWorkingPCGComponent())
166   Возвращает PCGComponent->ToolDataContainer.GetTypedWorkingData<T>(WorkingDataIdentifier)
169 Возвращает nullptr
```

<a id="sym-583948"></a>

## UPCGInteractiveToolSettings::GetMutableTypedWorkingDataMap

Plugins/PCG/Source/PCGEditor/Private/EditorMode/Tools/PCGInteractiveToolSettings.h, строка 173 · function

```
TMap<FName,T * > UPCGInteractiveToolSettings::GetMutableTypedWorkingDataMap() const
```

AST · строки 173–193

```
175 Операция — static_assert(TIsDerivedFrom<T, FPCGInteractiveToolWorkingData>::IsDerived, "T needs to be derived from FPCGInteractiveToolWorkingData.");
177 Объявляет — TMap<FName, T*> Result;
179 Если (UPCGComponent* PCGComponent = GetWorkingPCGComponent())
181   Перебор — for(const FName& DataInstanceName : GetDataInstanceNamesForGraph())
183     Объявляет — FName WorkingDataIdentifier = GetWorkingDataIdentifier(DataInstanceName);
185     Если (T* ToolData = PCGComponent->ToolDataContainer.GetMutableTypedWorkingData<T>(WorkingDataIdentifier))
187       Вызывает Result.Add(WorkingDataIdentifier, ToolData)
192 Возвращает Result
```

<a id="sym-583949"></a>

## UPCGInteractiveToolSettings::GetTypedWorkingDataMap

Plugins/PCG/Source/PCGEditor/Private/EditorMode/Tools/PCGInteractiveToolSettings.h, строка 196 · function

```
TMap<FName,const T * > UPCGInteractiveToolSettings::GetTypedWorkingDataMap() const
```

AST · строки 196–216

```
198 Операция — static_assert(TIsDerivedFrom<T, FPCGInteractiveToolWorkingData>::IsDerived, "T needs to be derived from FPCGInteractiveToolWorkingData.");
200 Объявляет — TMap<FName, const T*> Result;
202 Если (UPCGComponent* PCGComponent = GetWorkingPCGComponent())
204   Перебор — for(const FName& DataInstanceName : GetDataInstanceNamesForGraph())
206     Объявляет — FName WorkingDataIdentifier = GetWorkingDataIdentifier(DataInstanceName);
208     Если (const T* ToolData = PCGComponent->ToolDataContainer.GetTypedWorkingData<T>(WorkingDataIdentifier))
210       Вызывает Result.Add(WorkingDataIdentifier, ToolData)
215 Возвращает Result
```

<a id="sym-583950"></a>

## UPCGInteractiveToolSettings::IsWorkingActorCompatibleInternal

Plugins/PCG/Source/PCGEditor/Private/EditorMode/Tools/PCGInteractiveToolSettings.h, строка 220 · function

```
bool UPCGInteractiveToolSettings::IsWorkingActorCompatibleInternal(const AActor * InActor) const
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 220–220

```
220 Возвращает true
```

<a id="sym-583951"></a>

## UPCGInteractiveToolSettings::IsActorClassCompatibleInternal

Plugins/PCG/Source/PCGEditor/Private/EditorMode/Tools/PCGInteractiveToolSettings.h, строка 221 · function

```
bool UPCGInteractiveToolSettings::IsActorClassCompatibleInternal(TSubclassOf<AActor> InClass) const
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 221–221

```
221 Возвращает true
```

<a id="sym-583952"></a>

## UPCGInteractiveToolSettings::GetFallbackActorClassToSpawn

Plugins/PCG/Source/PCGEditor/Private/EditorMode/Tools/PCGInteractiveToolSettings.h, строка 222 · function

```
TOptional<TSubclassOf<AActor>> UPCGInteractiveToolSettings::GetFallbackActorClassToSpawn() const
```

AST · строки 222–222

```
222 Возвращает {}
```

<a id="sym-583953"></a>

## UPCGInteractiveToolSettings::TryLoadDefaults

Plugins/PCG/Source/PCGEditor/Private/EditorMode/Tools/PCGInteractiveToolSettings.h, строка 225 · prototype

```
TValueOrError<bool,FText> UPCGInteractiveToolSettings::TryLoadDefaults()
```

[Разбор связанной реализации](symbols-0584.md#sym-583879)

Комментарий исходника

```
Try to load the defaults (graph, actor class, ...) into the tool settings (ToolGraph, etc.).
```

<a id="sym-583954"></a>

## UPCGInteractiveToolSettings::InitActorAndComponent

Plugins/PCG/Source/PCGEditor/Private/EditorMode/Tools/PCGInteractiveToolSettings.h, строка 226 · prototype

```
TValueOrError<bool,FText> UPCGInteractiveToolSettings::InitActorAndComponent()
```

[Разбор связанной реализации](symbols-0584.md#sym-583858)

<a id="sym-583955"></a>

## UPCGInteractiveToolSettings::InitializeWorkingDataForGraph

Plugins/PCG/Source/PCGEditor/Private/EditorMode/Tools/PCGInteractiveToolSettings.h, строка 227 · prototype

```
bool UPCGInteractiveToolSettings::InitializeWorkingDataForGraph()
```

[Разбор связанной реализации](symbols-0584.md#sym-583859)

<a id="sym-583956"></a>

## UPCGInteractiveToolSettings::Tick

Plugins/PCG/Source/PCGEditor/Private/EditorMode/Tools/PCGInteractiveToolSettings.h, строка 229 · prototype

```
void UPCGInteractiveToolSettings::Tick(float DeltaTime)
```

[Разбор связанной реализации](symbols-0584.md#sym-583880)

<a id="sym-583957"></a>

## UPCGInteractiveToolSettings::IsTickable

Plugins/PCG/Source/PCGEditor/Private/EditorMode/Tools/PCGInteractiveToolSettings.h, строка 230 · prototype

```
bool UPCGInteractiveToolSettings::IsTickable() const
```

[Разбор связанной реализации](symbols-0584.md#sym-583881)

<a id="sym-583958"></a>

## UPCGInteractiveToolSettings::GetStatId

Plugins/PCG/Source/PCGEditor/Private/EditorMode/Tools/PCGInteractiveToolSettings.h, строка 231 · prototype

```
TStatId UPCGInteractiveToolSettings::GetStatId() const
```

[Разбор связанной реализации](symbols-0584.md#sym-583882)

<a id="sym-583959"></a>

## UPCGInteractiveToolSettings::CommitPropertyChangedEvents

Plugins/PCG/Source/PCGEditor/Private/EditorMode/Tools/PCGInteractiveToolSettings.h, строка 233 · prototype

```
void UPCGInteractiveToolSettings::CommitPropertyChangedEvents()
```

[Разбор связанной реализации](symbols-0584.md#sym-583889)

<a id="sym-583960"></a>

## UPCGInteractiveToolSettings::OnKeyPressed

Plugins/PCG/Source/PCGEditor/Private/EditorMode/Tools/PCGInteractiveToolSettings.h, строка 236 · prototype

```
void UPCGInteractiveToolSettings::OnKeyPressed(const FKey & KeyID)
```

[Разбор связанной реализации](symbols-0584.md#sym-583890)

Комментарий исходника

```
IKeyInputBehaviorTarget
```

<a id="sym-583961"></a>

## UPCGInteractiveToolSettings::PostWorkingDataInitialized

Plugins/PCG/Source/PCGEditor/Private/EditorMode/Tools/PCGInteractiveToolSettings.h, строка 239 · prototype

```
void UPCGInteractiveToolSettings::PostWorkingDataInitialized(FPCGInteractiveToolWorkingData * WorkingData) const
```

[Разбор связанной реализации](symbols-0584.md#sym-583891)

Комментарий исходника

```
Allows to modify the just initialized working data from the editor. This can be used if the initialization of working data requires editor data access.
```

<a id="sym-583962"></a>

## UPCGInteractiveToolSettings::OnPropertyModified

Plugins/PCG/Source/PCGEditor/Private/EditorMode/Tools/PCGInteractiveToolSettings.h, строка 240 · prototype

```
void UPCGInteractiveToolSettings::OnPropertyModified(UObject * Object,FProperty * Property)
```

[Разбор связанной реализации](symbols-0584.md#sym-583892)

<a id="sym-583963"></a>

## UPCGInteractiveToolSettings::OnRefreshInternal

Plugins/PCG/Source/PCGEditor/Private/EditorMode/Tools/PCGInteractiveToolSettings.h, строка 241 · prototype

```
void UPCGInteractiveToolSettings::OnRefreshInternal()
```

[Разбор связанной реализации](symbols-0584.md#sym-583893)

<a id="sym-583964"></a>

## UPCGInteractiveToolSettings::FindOrGeneratePCGComponent

Plugins/PCG/Source/PCGEditor/Private/EditorMode/Tools/PCGInteractiveToolSettings.h, строка 244 · prototype

```
UPCGComponent * UPCGInteractiveToolSettings::FindOrGeneratePCGComponent(AActor & OwningActor) const
```

[Разбор связанной реализации](symbols-0584.md#sym-583876)

<a id="sym-583965"></a>

## UPCGInteractiveToolSettings::DeleteGeneratedResources

Plugins/PCG/Source/PCGEditor/Private/EditorMode/Tools/PCGInteractiveToolSettings.h, строка 246 · prototype

```
void UPCGInteractiveToolSettings::DeleteGeneratedResources() const
```

[Разбор связанной реализации](symbols-0584.md#sym-583877)

<a id="sym-583966"></a>

## UPCGInteractiveToolSettings::OnRefresh

Plugins/PCG/Source/PCGEditor/Private/EditorMode/Tools/PCGInteractiveToolSettings.h, строка 248 · prototype

```
void UPCGInteractiveToolSettings::OnRefresh()
```

[Разбор связанной реализации](symbols-0584.md#sym-583883)

<a id="sym-583967"></a>

## UPCGInteractiveToolSettings::CacheGraphInstance

Plugins/PCG/Source/PCGEditor/Private/EditorMode/Tools/PCGInteractiveToolSettings.h, строка 250 · prototype

```
void UPCGInteractiveToolSettings::CacheGraphInstance(UPCGGraphInstance * InGraphInstance)
```

[Разбор связанной реализации](symbols-0584.md#sym-583886)

<a id="sym-583968"></a>

## UPCGInteractiveToolSettings::RestoreGraphInstanceInitialState

Plugins/PCG/Source/PCGEditor/Private/EditorMode/Tools/PCGInteractiveToolSettings.h, строка 251 · prototype

```
void UPCGInteractiveToolSettings::RestoreGraphInstanceInitialState(UPCGGraphInstance * OutGraphInstance)
```

[Разбор связанной реализации](symbols-0584.md#sym-583887)

<a id="sym-583969"></a>

## UPCGInteractiveToolSettings::GetCompatibleActorClassFromGraphOrFallback

Plugins/PCG/Source/PCGEditor/Private/EditorMode/Tools/PCGInteractiveToolSettings.h, строка 252 · prototype

```
TSubclassOf<AActor> UPCGInteractiveToolSettings::GetCompatibleActorClassFromGraphOrFallback() const
```

[Разбор связанной реализации](symbols-0584.md#sym-583888)

<a id="sym-583970"></a>

## UPCGInteractiveTool::RequiresSettings

Plugins/PCG/Source/PCGEditor/Private/EditorMode/Tools/PCGInteractiveToolSettings.h, строка 315 · function

```
bool UPCGInteractiveTool::RequiresSettings() const
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 315–315

```
315 Возвращает true
```

<a id="sym-583971"></a>

## UPCGInteractiveTool::UsesTransformGizmo

Plugins/PCG/Source/PCGEditor/Private/EditorMode/Tools/PCGInteractiveToolSettings.h, строка 316 · function

```
bool UPCGInteractiveTool::UsesTransformGizmo() const
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 316–316

```
316 Возвращает false
```

<a id="sym-583972"></a>

## UPCGEdModeBrushBase::UPCGEdModeBrushBase

Plugins/PCG/Source/PCGEditor/Private/EditorMode/Tools/Paint/PCGEdModeBrushBase.h, строка 15 · prototype

```
UPCGEdModeBrushBase::UPCGEdModeBrushBase()
```

Явное объявление · строки 15–15

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-583973"></a>

## UPCGInteractiveToolSettings_PaintTool::UPCGInteractiveToolSettings_PaintTool

Plugins/PCG/Source/PCGEditor/Private/EditorMode/Tools/Paint/PCGPaintTool.cpp, строка 34 · function

```
UPCGInteractiveToolSettings_PaintTool::UPCGInteractiveToolSettings_PaintTool()
```

AST · строки 34–42

```
36 Объявляет — TInstancedStruct<FPCGRaycastFilterRule_Landscape> LandscapeRule = TInstancedStruct<FPCGRaycastFilterRule_Landscape>::Make();
37 Объявляет — TInstancedStruct<FPCGRaycastFilterRule_Meshes> MeshesRule = TInstancedStruct<FPCGRaycastFilterRule_Meshes>::Make();
38 Объявляет — TInstancedStruct<FPCGRaycastFilterRule_IgnorePCGGeneratedComponents> IgnorePCGGeneratedComponentsRule = TInstancedStruct<FPCGRaycastFilterRule_IgnorePCGGeneratedComponents>::Make();
39 Вызывает RaycastRuleCollection.RaycastRules.Add(LandscapeRule)
40 Вызывает RaycastRuleCollection.RaycastRules.Add(MeshesRule)
41 Вызывает RaycastRuleCollection.RaycastRules.Add(IgnorePCGGeneratedComponentsRule)
```

<a id="sym-583974"></a>

## UPCGInteractiveToolSettings_PaintTool::StaticGetToolTag

Plugins/PCG/Source/PCGEditor/Private/EditorMode/Tools/Paint/PCGPaintTool.cpp, строка 44 · function

```
FName UPCGInteractiveToolSettings_PaintTool::StaticGetToolTag()
```

AST · строки 44–47

```
46 Возвращает PCGPaintTool::Constants::ToolTag
```

<a id="sym-583975"></a>

## UPCGInteractiveToolSettings_PaintTool::GetToolTag

Plugins/PCG/Source/PCGEditor/Private/EditorMode/Tools/Paint/PCGPaintTool.cpp, строка 49 · function

```
FName UPCGInteractiveToolSettings_PaintTool::GetToolTag() const
```

Возвращает результат StaticGetToolTag без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 49–52

```
51 Возвращает StaticGetToolTag()
```

<a id="sym-583976"></a>

## UPCGInteractiveToolSettings_PaintTool::IsWorkingActorCompatibleInternal

Plugins/PCG/Source/PCGEditor/Private/EditorMode/Tools/Paint/PCGPaintTool.cpp, строка 54 · function

```
bool UPCGInteractiveToolSettings_PaintTool::IsWorkingActorCompatibleInternal(const AActor * InActor) const
```

AST · строки 54–58

```
57 Возвращает InActor && InActor->GetRootComponent()
```

<a id="sym-583977"></a>

## UPCGInteractiveToolSettings_PaintTool::GetWorkingDataType

Plugins/PCG/Source/PCGEditor/Private/EditorMode/Tools/Paint/PCGPaintTool.cpp, строка 60 · function

```
const UScriptStruct * UPCGInteractiveToolSettings_PaintTool::GetWorkingDataType() const
```

Возвращает результат FPCGInteractiveToolWorkingData_PointArrayData::StaticStruct без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 60–63

```
62 Возвращает FPCGInteractiveToolWorkingData_PointArrayData::StaticStruct()
```

<a id="sym-583978"></a>

## UPCGInteractiveToolSettings_PaintTool::RegisterPropertyWatchers

Plugins/PCG/Source/PCGEditor/Private/EditorMode/Tools/Paint/PCGPaintTool.cpp, строка 65 · function

```
void UPCGInteractiveToolSettings_PaintTool::RegisterPropertyWatchers()
```

AST · строки 65–73

```
67 Вызывает Super::RegisterPropertyWatchers()
69 Вызывает WatchProperty(MinPointSpacing, [this](double InValue) { CachedMinPointSpacingSquared = InValue * InValue; })
```

<a id="sym-583979"></a>

## UPCGInteractiveToolSettings_PaintTool::RegisterPropertyWatchers::__anon0f7303a40102

Plugins/PCG/Source/PCGEditor/Private/EditorMode/Tools/Paint/PCGPaintTool.cpp, строка 70 · function

```
UPCGInteractiveToolSettings_PaintTool::RegisterPropertyWatchers::__anon0f7303a40102(double InValue)
```

Лямбда AST · строки 70–72

```
69 Захват лямбды — [this]
71 Записывает в CachedMinPointSpacingSquared значение InValue * InValue
```

<a id="sym-583980"></a>

## UPCGPaintTool::Setup

Plugins/PCG/Source/PCGEditor/Private/EditorMode/Tools/Paint/PCGPaintTool.cpp, строка 75 · function

```
void UPCGPaintTool::Setup()
```

AST · строки 75–112

```
77 Записывает в PropertyClass значение UPCGEdModeBrushBase::StaticClass()
79 Вызывает ToolSettings->WatchProperty(ToolSettings->BrushMode, [this](EPCGBrushMode InBrushMode) { if (UPCGVolumetricBrushStampIndicator* TypedBrushStampIndicator = Cast<UPCGVolumetricBrushStampIndicator>(BrushStampIndicator)) { TypedBrushStampIndicator->SetBrushMode(InBrushMode); } })
87 Вызывает AddToolPropertySource(ToolSettings)
89 Объявляет — UPrimitiveComponentToolTarget* PrimitiveTarget = Cast<UPrimitiveComponentToolTarget>(GetTarget());
90 Объявляет — AActor* TargetActor = PrimitiveTarget ? PrimitiveTarget->GetOwnerActor() : nullptr;
92 Если (TargetActor && ToolSettings->GeneratedResources.SpawnedActor.IsValid())
94   Вызывает ToolSettings->GeneratedResources.SpawnedActor->SetActorLocation(TargetActor->GetActorLocation())
97 Записывает в CachedRayParams значение { .World = GetWorld(), .FilterRuleCollection = &ToolSettings->RaycastRuleCollection }
103 Записывает в MouseWheelInputBehavior значение NewObject<UMouseWheelInputBehavior>()
104 Вызывает MouseWheelInputBehavior->Initialize(this)
105 Вызывает AddInputBehavior(MouseWheelInputBehavior)
107 Вызывает Super::Setup()
110 Записывает в BrushProperties->BrushStrength значение 1.0
111 Записывает в BrushProperties->BrushFalloffAmount значение 0.0
```

<a id="sym-583981"></a>

## UPCGPaintTool::Setup::__anon0f7303a40202

Plugins/PCG/Source/PCGEditor/Private/EditorMode/Tools/Paint/PCGPaintTool.cpp, строка 80 · function

```
UPCGPaintTool::Setup::__anon0f7303a40202(EPCGBrushMode InBrushMode)
```

Лямбда AST · строки 80–85

```
79 Захват лямбды — [this]
81 Если (UPCGVolumetricBrushStampIndicator* TypedBrushStampIndicator = Cast<UPCGVolumetricBrushStampIndicator>(BrushStampIndicator))
83   Вызывает TypedBrushStampIndicator->SetBrushMode(InBrushMode)
```

<a id="sym-583982"></a>

## UPCGPaintTool::Shutdown

Plugins/PCG/Source/PCGEditor/Private/EditorMode/Tools/Paint/PCGPaintTool.cpp, строка 114 · function

```
void UPCGPaintTool::Shutdown(EToolShutdownType ShutdownType)
```

AST · строки 114–119

```
116 Вызывает UE::PCG::EditorMode::Tool::Shutdown(this, ShutdownType)
118 Вызывает Super::Shutdown(ShutdownType)
```

<a id="sym-583983"></a>

## UPCGPaintTool::HasAccept

Plugins/PCG/Source/PCGEditor/Private/EditorMode/Tools/Paint/PCGPaintTool.cpp, строка 121 · function

```
bool UPCGPaintTool::HasAccept() const
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 121–124

```
123 Возвращает true
```

<a id="sym-583984"></a>

## UPCGPaintTool::CanAccept

Plugins/PCG/Source/PCGEditor/Private/EditorMode/Tools/Paint/PCGPaintTool.cpp, строка 126 · function

```
bool UPCGPaintTool::CanAccept() const
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 126–129

```
128 Возвращает true
```

<a id="sym-583985"></a>

## UPCGPaintTool::HasCancel

Plugins/PCG/Source/PCGEditor/Private/EditorMode/Tools/Paint/PCGPaintTool.cpp, строка 131 · function

```
bool UPCGPaintTool::HasCancel() const
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 131–134

```
133 Возвращает true
```

<a id="sym-583986"></a>

## UPCGPaintTool::OnTick

Plugins/PCG/Source/PCGEditor/Private/EditorMode/Tools/Paint/PCGPaintTool.cpp, строка 136 · function

```
void UPCGPaintTool::OnTick(float DeltaTime)
```

AST · строки 136–163

```
138 Вызывает Super::OnTick(DeltaTime)
140 Объявляет — bool bShiftPressedThisTick = GetShiftToggle();
142 Если (bShiftPressedThisTick != bShiftPressedLastTick)
144   Если (UPCGVolumetricBrushStampIndicator* VolumetricStampIndicator = Cast<UPCGVolumetricBrushStampIndicator>(BrushStampIndicator))
146     Если (UMaterialInstanceDynamic* Instance = Cast<UMaterialInstanceDynamic>(VolumetricStampIndicator->GetPreviewMesh()->GetActiveMaterial()))
148       Если (bShiftPressedThisTick)
150         Вызывает Instance->SetVectorParameterValue("IndicatorColor", FLinearColor::Red)
152       Иначе
154         Объявляет — FLinearColor DefaultColor;
155         Вызывает Instance->GetVectorParameterDefaultValue(FName("IndicatorColor"), DefaultColor)
156         Вызывает Instance->SetVectorParameterValue("IndicatorColor", DefaultColor)
162 Записывает в bShiftPressedLastTick значение bShiftPressedThisTick
```

<a id="sym-583987"></a>

## UPCGPaintTool::HitTest

Plugins/PCG/Source/PCGEditor/Private/EditorMode/Tools/Paint/PCGPaintTool.cpp, строка 165 · function

```
bool UPCGPaintTool::HitTest(const FRay & Ray,FHitResult & OutHit)
```

AST · строки 165–175

```
167 Объявляет — using namespace UE::PCG::EditorMode::Scene;
168 Если (TOptional<FHitResult> Result = TraceToNearestObject(Ray, CachedRayParams))
170   Записывает в OutHit значение Result.GetValue()
171   Возвращает Result->bBlockingHit
174 Возвращает false
```

<a id="sym-583988"></a>

## UPCGPaintTool::OnClickPress

Plugins/PCG/Source/PCGEditor/Private/EditorMode/Tools/Paint/PCGPaintTool.cpp, строка 177 · function

```
void UPCGPaintTool::OnClickPress(const FInputDeviceRay & PressPos)
```

AST · строки 177–192

```
179 Вызывает Super::OnClickPress(PressPos)
182 Вызывает ToolSettings->LastPointTransform.Reset()
184 Если (GetShiftToggle())
186   Вызывает TryDeletePointsFromBrush()
188 Иначе
190   Вызывает AddSinglePointFromBrush()
```

<a id="sym-583989"></a>

## UPCGPaintTool::OnUpdateDrag

Plugins/PCG/Source/PCGEditor/Private/EditorMode/Tools/Paint/PCGPaintTool.cpp, строка 194 · function

```
void UPCGPaintTool::OnUpdateDrag(const FRay & Ray)
```

AST · строки 194–217

```
196 Вызывает Super::OnUpdateDrag(Ray)
198 Если (GetShiftToggle())
200   Вызывает TryDeletePointsFromBrush()
202 Иначе
205   Если (ToolSettings->LastPointTransform.IsSet())
207     Если (FVector::DistSquared(LastBrushStamp.WorldPosition, ToolSettings->LastPointTransform.GetValue().GetLocation()) >= ToolSettings->CachedMinPointSpacingSquared)
209       Вызывает AddSinglePointFromBrush()
212   Иначе
214     Вызывает AddSinglePointFromBrush()
```

<a id="sym-583990"></a>

## UPCGPaintTool::ShouldRespondToMouseWheel

Plugins/PCG/Source/PCGEditor/Private/EditorMode/Tools/Paint/PCGPaintTool.cpp, строка 219 · function

```
FInputRayHit UPCGPaintTool::ShouldRespondToMouseWheel(const FInputDeviceRay & CurrentPos)
```

AST · строки 219–225

```
221 Объявляет — FInputRayHit Result;
222 Записывает в Result.bHit значение true
224 Возвращает Result
```

<a id="sym-583991"></a>

## UPCGPaintTool::OnMouseWheelScrollUp

Plugins/PCG/Source/PCGEditor/Private/EditorMode/Tools/Paint/PCGPaintTool.cpp, строка 227 · function

```
void UPCGPaintTool::OnMouseWheelScrollUp(const FInputDeviceRay & CurrentPos)
```

AST · строки 227–233

```
229 Если (UPCGVolumetricBrushStampIndicator* TypedBrushStampIndicator = Cast<UPCGVolumetricBrushStampIndicator>(BrushStampIndicator))
231   Вызывает TypedBrushStampIndicator->AddYawRotation(ToolSettings->RotateYawStepSize)
```

<a id="sym-583992"></a>

## UPCGPaintTool::OnMouseWheelScrollDown

Plugins/PCG/Source/PCGEditor/Private/EditorMode/Tools/Paint/PCGPaintTool.cpp, строка 235 · function

```
void UPCGPaintTool::OnMouseWheelScrollDown(const FInputDeviceRay & CurrentPos)
```

AST · строки 235–241

```
237 Если (UPCGVolumetricBrushStampIndicator* TypedBrushStampIndicator = Cast<UPCGVolumetricBrushStampIndicator>(BrushStampIndicator))
239   Вызывает TypedBrushStampIndicator->AddYawRotation(-ToolSettings->RotateYawStepSize)
```

<a id="sym-583993"></a>

## UPCGPaintTool::SetupBrushStampIndicator

Plugins/PCG/Source/PCGEditor/Private/EditorMode/Tools/Paint/PCGPaintTool.cpp, строка 243 · function

```
void UPCGPaintTool::SetupBrushStampIndicator()
```

AST · строки 243–255

```
245 Если (!BrushStampIndicator)
247   Вызывает GetToolManager()->GetPairedGizmoManager()->RegisterGizmoType(UE::PCG::EditorMode::Gizmos::Constants::BrushIdentifier_VolumetricBox, NewObject<UVolumetricBoxBrushStampIndicatorBuilder>())
248   Записывает в BrushStampIndicator значение GetToolManager()->GetPairedGizmoManager()->CreateGizmo<UPCGVolumetricBrushStampIndicator>(UE::PCG::EditorMode::Gizmos::Constants::BrushIdentifier_VolumetricBox, FString(), this)
249   Если (UPCGVolumetricBrushStampIndicator* VolumetricBrushIndicator = Cast<UPCGVolumetricBrushStampIndicator>(BrushStampIndicator))
251     Вызывает VolumetricBrushIndicator->SetBrushMode(ToolSettings->BrushMode)
252     Вызывает VolumetricBrushIndicator->MakeBrushIndicatorMesh(this, GetTargetWorld())
```

<a id="sym-583994"></a>

## UPCGPaintTool::UpdateBrushStampIndicator

Plugins/PCG/Source/PCGEditor/Private/EditorMode/Tools/Paint/PCGPaintTool.cpp, строка 257 · function

```
void UPCGPaintTool::UpdateBrushStampIndicator()
```

AST · строки 257–285

```
259 Если (BrushStampIndicator)
261   Если (BrushEditBehavior.IsValid())
263     Объявляет — FLinearColor NewColor;
264     Если (BrushEditBehavior->IsEditing())
266       Записывает в NewColor значение FLinearColor::White
268     Иначе
270       Если (GetShiftToggle())
272         Записывает в NewColor значение FLinearColor::Red
274       Иначе
276         Записывает в NewColor значение FLinearColor::Green
280     Записывает в BrushStampIndicator->LineColor значение NewColor
283   Вызывает BrushStampIndicator->Update(BrushProperties->BrushRadius, LastBrushStamp.WorldPosition, LastBrushStamp.WorldNormal, BrushProperties->BrushFalloffAmount, BrushProperties->BrushStrength)
```

<a id="sym-583995"></a>

## UPCGPaintTool::ShutdownBrushStampIndicator

Plugins/PCG/Source/PCGEditor/Private/EditorMode/Tools/Paint/PCGPaintTool.cpp, строка 287 · function

```
void UPCGPaintTool::ShutdownBrushStampIndicator()
```

AST · строки 287–295

```
289 Если (BrushStampIndicator)
291   Вызывает GetToolManager()->GetPairedGizmoManager()->DestroyGizmo(BrushStampIndicator)
292   Записывает в BrushStampIndicator значение nullptr
293   Вызывает GetToolManager()->GetPairedGizmoManager()->DeregisterGizmoType(UE::PCG::EditorMode::Gizmos::Constants::BrushIdentifier_VolumetricBox)
```

<a id="sym-583996"></a>

## UPCGPaintTool::RestartBrushStampIndicator

Plugins/PCG/Source/PCGEditor/Private/EditorMode/Tools/Paint/PCGPaintTool.cpp, строка 297 · function

```
void UPCGPaintTool::RestartBrushStampIndicator()
```

AST · строки 297–301

```
299 Вызывает ShutdownBrushStampIndicator()
300 Вызывает SetupBrushStampIndicator()
```

<a id="sym-583997"></a>

## UPCGPaintTool::EstimateMaximumTargetDimension

Plugins/PCG/Source/PCGEditor/Private/EditorMode/Tools/Paint/PCGPaintTool.cpp, строка 303 · function

```
double UPCGPaintTool::EstimateMaximumTargetDimension()
```

AST · строки 303–307

```
306 Возвращает 400.f
```

<a id="sym-583998"></a>

## UPCGPaintTool::NotifyDataChanged

Plugins/PCG/Source/PCGEditor/Private/EditorMode/Tools/Paint/PCGPaintTool.cpp, строка 309 · function

```
void UPCGPaintTool::NotifyDataChanged(UPCGData * InData)
```

AST · строки 309–325

```
311 Если (!InData)
313   Завершает вызов без значения
316 Объявляет — FPropertyChangedEvent EmptyPropertyChangedEvent(nullptr);
317 Если (UE::PCG::EditorMode::Tool::CVarCommitPropertyChangedEventOnTimer.GetValueOnAnyThread())
319   Вызывает ToolSettings->PropertyChangedEventQueue.Add(InData, EmptyPropertyChangedEvent)
321 Иначе
323   Вызывает FCoreUObjectDelegates::OnObjectPropertyChanged.Broadcast(InData, EmptyPropertyChangedEvent)
```

<a id="sym-583999"></a>

## UPCGPaintTool::AddSinglePointFromBrush

Plugins/PCG/Source/PCGEditor/Private/EditorMode/Tools/Paint/PCGPaintTool.cpp, строка 327 · function

```
void UPCGPaintTool::AddSinglePointFromBrush()
```

AST · строки 327–373

```
329 Вызывает check(ToolSettings)
330 Объявляет — const FPCGInteractiveToolWorkingData_PointArrayData* WorkingData = ToolSettings->GetTypedWorkingData<FPCGInteractiveToolWorkingData_PointArrayData>(ToolSettings->DataInstance);
331 Объявляет — UPCGPointArrayData* PointData = WorkingData ? WorkingData->GetPointArrayData() : nullptr;
335 Если (!PointData)
337   Завершает вызов без значения
340 Объявляет — const int32 PointIndex = PointData->GetNumPoints();
341 Вызывает PointData->SetNumPoints(PointIndex + 1)
343 Объявляет — TOptional<FRotator> BrushRotator;
344 Если (UPCGVolumetricBrushStampIndicator* TypedBrushStampIndicator = Cast<UPCGVolumetricBrushStampIndicator>(BrushStampIndicator))
346   Записывает в BrushRotator значение TypedBrushStampIndicator->GetPreviewMesh()->GetActor()->GetActorRotation()
349 Объявляет — const FTransform PointTransform = FTransform(BrushRotator.Get(FRotator::ZeroRotator), LastBrushStamp.WorldPosition);
350 Объявляет — FPCGPoint NewPoint(PointTransform, BrushProperties->BrushStrength, PCGHelpers::ComputeSeedFromPosition(PointTransform.GetLocation()));
352 Объявляет — const float PointSteepness = (BrushProperties->bShowFalloff ? 1.0f - BrushProperties->BrushFalloffAmount : 1.0f);
353 Записывает в NewPoint.Steepness значение PointSteepness
355 Объявляет — const float BoundsAdjustment = 0.5f + 0.5f * PointSteepness;
357 Записывает в NewPoint.BoundsMin значение FVector(-CurrentBrushRadius * BoundsAdjustment)
358 Записывает в NewPoint.BoundsMax значение FVector(+CurrentBrushRadius * BoundsAdjustment)
361 Вызывает PointData->AllocateProperties(PointData->GetAllocatedProperties() | (EPCGPointNativeProperties::All & ~EPCGPointNativeProperties::Color & ~EPCGPointNativeProperties::MetadataEntry))
362 Объявляет — FPCGPointValueRanges PointDataRanges(PointData, /*bAllocate=*/false);
363 Вызывает PointDataRanges.SetFromPoint(PointIndex, NewPoint)
370 Вызывает NotifyDataChanged(PointData)
372 Записывает в ToolSettings->LastPointTransform значение PointTransform
```

<a id="sym-584000"></a>

## UPCGPaintTool::TryDeletePointsFromBrush

Plugins/PCG/Source/PCGEditor/Private/EditorMode/Tools/Paint/PCGPaintTool.cpp, строка 375 · function

```
void UPCGPaintTool::TryDeletePointsFromBrush()
```

AST · строки 375–414

```
377 Объявляет — auto DeletePointsFromDataInstance = [this](FName DataInstanceName) { check(ToolSettings); const FPCGInteractiveToolWorkingData_PointArrayData* WorkingData = ToolSettings->GetTypedWorkingData<FPCGInteractiveToolWorkingData_PointArrayData>(DataInstanceName); UPCGPointArrayData* PointData = WorkingData ? WorkingData->GetPointArrayData() : nullptr; if (!PointData) { return; } // @todo_pcg - replace this by an octree search when we have proper iterative change for this kind of thing FSphere Sphere(LastBrushStamp.WorldPosition, CurrentBrushRadius); TArray<FTransform> Transforms = PointData->GetTransformsCopy(); for(int32 Index = PointData->GetNumPoints() - 1; Index >= 0 ; --Index) { if(Sphere.IsInside(Transforms[Index].GetLocation())) { PointData->RemoveAt(Index); } } NotifyDataChanged(PointData); };
403 Если (ToolSettings->bErasePointsOfSelectedDataInstance)
405   Вызывает DeletePointsFromDataInstance(ToolSettings->DataInstance)
407 Иначе
409   Перебор — for(const FName& DataInstanceName : ToolSettings->GetDataInstanceNamesForGraph())
411     Вызывает DeletePointsFromDataInstance(DataInstanceName)
```

