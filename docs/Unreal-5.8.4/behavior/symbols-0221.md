# Записи 220001–221000

[По модулям](README.md) · [Предыдущий том](symbols-0220.md) · [Следующий том](symbols-0222.md)

<a id="sym-220001"></a>

## UFractureToolSelectLeaf::Execute

Plugins/Experimental/ChaosEditor/Source/FractureEditor/Private/FractureToolSelectors.h, строка 169 · prototype

```
void UFractureToolSelectLeaf::Execute(TWeakPtr<FFractureEditorModeToolkit> InToolkit)
```

[Разбор связанной реализации](symbols-0220.md#sym-219941)

<a id="sym-220002"></a>

## UFractureToolSelectCluster::UFractureToolSelectCluster

Plugins/Experimental/ChaosEditor/Source/FractureEditor/Private/FractureToolSelectors.h, строка 179 · function

```
UFractureToolSelectCluster::UFractureToolSelectCluster(const FObjectInitializer & ObjInit)
```

AST · строки 179–179

```
179 Инициализирует — : Super(ObjInit)
179 Пустое тело функции.
```

<a id="sym-220003"></a>

## UFractureToolSelectCluster::GetDisplayText

Plugins/Experimental/ChaosEditor/Source/FractureEditor/Private/FractureToolSelectors.h, строка 182 · prototype

```
FText UFractureToolSelectCluster::GetDisplayText() const
```

[Разбор связанной реализации](symbols-0220.md#sym-219942)

Комментарий исходника

```
UFractureActionTool Interface
```

<a id="sym-220004"></a>

## UFractureToolSelectCluster::GetTooltipText

Plugins/Experimental/ChaosEditor/Source/FractureEditor/Private/FractureToolSelectors.h, строка 183 · prototype

```
FText UFractureToolSelectCluster::GetTooltipText() const
```

[Разбор связанной реализации](symbols-0220.md#sym-219943)

<a id="sym-220005"></a>

## UFractureToolSelectCluster::GetToolIcon

Plugins/Experimental/ChaosEditor/Source/FractureEditor/Private/FractureToolSelectors.h, строка 184 · prototype

```
FSlateIcon UFractureToolSelectCluster::GetToolIcon() const
```

[Разбор связанной реализации](symbols-0220.md#sym-219944)

<a id="sym-220006"></a>

## UFractureToolSelectCluster::RegisterUICommand

Plugins/Experimental/ChaosEditor/Source/FractureEditor/Private/FractureToolSelectors.h, строка 185 · prototype

```
void UFractureToolSelectCluster::RegisterUICommand(FFractureEditorCommands * BindingContext)
```

[Разбор связанной реализации](symbols-0220.md#sym-219945)

<a id="sym-220007"></a>

## UFractureToolSelectCluster::Execute

Plugins/Experimental/ChaosEditor/Source/FractureEditor/Private/FractureToolSelectors.h, строка 186 · prototype

```
void UFractureToolSelectCluster::Execute(TWeakPtr<FFractureEditorModeToolkit> InToolkit)
```

[Разбор связанной реализации](symbols-0220.md#sym-219946)

<a id="sym-220008"></a>

## UFractureToolSlice::UFractureToolSlice

Plugins/Experimental/ChaosEditor/Source/FractureEditor/Private/FractureToolSlice.cpp, строка 21 · function

```
UFractureToolSlice::UFractureToolSlice(const FObjectInitializer & ObjInit)
```

AST · строки 21–26

```
22 Инициализирует — : Super(ObjInit)
24 Записывает в SliceSettings значение NewObject<UFractureSliceSettings>(GetTransientPackage(), UFractureSliceSettings::StaticClass())
25 Записывает в SliceSettings->OwnerTool значение this
```

<a id="sym-220009"></a>

## UFractureToolSlice::GetDisplayText

Plugins/Experimental/ChaosEditor/Source/FractureEditor/Private/FractureToolSlice.cpp, строка 28 · function

```
FText UFractureToolSlice::GetDisplayText() const
```

AST · строки 28–31

```
30 Возвращает FText(NSLOCTEXT("Fracture", "FractureToolSlice", "Slice Fracture"))
```

<a id="sym-220010"></a>

## UFractureToolSlice::GetTooltipText

Plugins/Experimental/ChaosEditor/Source/FractureEditor/Private/FractureToolSlice.cpp, строка 33 · function

```
FText UFractureToolSlice::GetTooltipText() const
```

AST · строки 33–36

```
35 Возвращает FText(NSLOCTEXT("Fracture", "FractureToolSliceTooltip", "The Slice fracture method enables you to define the number of X, Y, and Z slices, along with providing random angle and offset variation.  Click the Fracture Button to commit the fracture to the geometry collection."))
```

<a id="sym-220011"></a>

## UFractureToolSlice::GetToolIcon

Plugins/Experimental/ChaosEditor/Source/FractureEditor/Private/FractureToolSlice.cpp, строка 38 · function

```
FSlateIcon UFractureToolSlice::GetToolIcon() const
```

Возвращает результат FSlateIcon с аргументами "FractureEditorStyle", "FractureEditor.Slice". Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 38–41

```
40 Возвращает FSlateIcon("FractureEditorStyle", "FractureEditor.Slice")
```

<a id="sym-220012"></a>

## UFractureToolSlice::RegisterUICommand

Plugins/Experimental/ChaosEditor/Source/FractureEditor/Private/FractureToolSlice.cpp, строка 43 · function

```
void UFractureToolSlice::RegisterUICommand(FFractureEditorCommands * BindingContext)
```

AST · строки 43–47

```
45 Вызывает UI_COMMAND_EXT( BindingContext, UICommandInfo, "Slice", "Slice", "Fracture with a grid of X, Y, and Z slices, with optional random variation in angle and offset.", EUserInterfaceActionType::ToggleButton, FInputChord() )
46 Записывает в BindingContext->Slice значение UICommandInfo
```

<a id="sym-220013"></a>

## UFractureToolSlice::GetSettingsObjects

Plugins/Experimental/ChaosEditor/Source/FractureEditor/Private/FractureToolSlice.cpp, строка 49 · function

```
TArray<UObject * > UFractureToolSlice::GetSettingsObjects() const
```

AST · строки 49–56

```
51 Объявляет — TArray<UObject*> Settings;
52 Вызывает Settings.Add(SliceSettings)
53 Вызывает Settings.Add(CutterSettings)
54 Вызывает Settings.Add(CollisionSettings)
55 Возвращает Settings
```

<a id="sym-220014"></a>

## UFractureToolSlice::GenerateSliceTransforms

Plugins/Experimental/ChaosEditor/Source/FractureEditor/Private/FractureToolSlice.cpp, строка 58 · function

```
void UFractureToolSlice::GenerateSliceTransforms(const FFractureToolContext & Context,TArray<FTransform> & CuttingPlaneTransforms)
```

AST · строки 58–113

```
60 Объявляет — const FBox& Bounds = Context.GetWorldBounds();
61 Объявляет — const FVector& Min = Bounds.Min;
62 Объявляет — const FVector& Max = Bounds.Max;
63 Объявляет — const FVector Center = Bounds.GetCenter();
64 Объявляет — const FVector Extents(Max - Min);
65 Объявляет — const FVector HalfExtents(Extents * 0.5f);
67 Объявляет — const FVector Step(Extents.X / (SliceSettings->SlicesX+1), Extents.Y / (SliceSettings->SlicesY+1), Extents.Z / (SliceSettings->SlicesZ+1));
69 Вызывает CuttingPlaneTransforms.Reserve(SliceSettings->SlicesX * SliceSettings->SlicesY * SliceSettings->SlicesZ)
71 Объявляет — FRandomStream RandomStream(Context.GetSeed());
73 Объявляет — const float SliceAngleVariationInRadians = FMath::DegreesToRadians(SliceSettings->SliceAngleVariation);
75 Объявляет — const FVector XMin(-Bounds.GetExtent() * FVector(1.0f, 1.0f, 0.0f));
76 Объявляет — const FVector XMax(Bounds.GetExtent() * FVector(1.0f, 1.0f, 0.0f));
78 Цикл — for (int32 xx = 0; xx < SliceSettings->SlicesX; ++xx)
80   Объявляет — const FVector SlicePosition(FVector(Min.X, Center.Y, Center.Z) + FVector((Step.X * xx) + Step.X, 0.0f, 0.0f) + RandomStream.VRand() * RandomStream.GetFraction() * SliceSettings->SliceOffsetVariation);
81   Объявляет — FTransform Transform(FQuat(FVector::RightVector, FMath::DegreesToRadians(90)), SlicePosition);
82   Объявляет — const FQuat RotA(FVector::RightVector, RandomStream.FRandRange(0.0f, SliceAngleVariationInRadians));
83   Объявляет — const FQuat RotB(FVector::ForwardVector, RandomStream.FRandRange(0.0f, SliceAngleVariationInRadians));
84   Вызывает Transform.ConcatenateRotation(FQuat(RotA * RotB))
85   Вызывает CuttingPlaneTransforms.Emplace(Transform)
88 Объявляет — const FVector YMin(-Bounds.GetExtent() * FVector(1.0f, 1.0f, 0.0f));
89 Объявляет — const FVector YMax(Bounds.GetExtent() * FVector(1.0f, 1.0f, 0.0f));
91 Цикл — for (int32 yy = 0; yy < SliceSettings->SlicesY; ++yy)
93   Объявляет — const FVector SlicePosition(FVector(Center.X, Min.Y, Center.Z) + FVector(0.0f, (Step.Y * yy) + Step.Y, 0.0f) + RandomStream.VRand() * RandomStream.GetFraction() * SliceSettings->SliceOffsetVariation);
94   Объявляет — FTransform Transform(FQuat(FVector::ForwardVector, FMath::DegreesToRadians(90)), SlicePosition);
95   Объявляет — const FQuat RotA(FVector::RightVector, RandomStream.FRandRange(0.0f, SliceAngleVariationInRadians));
96   Объявляет — const FQuat RotB(FVector::ForwardVector, RandomStream.FRandRange(0.0f, SliceAngleVariationInRadians));
97   Вызывает Transform.ConcatenateRotation(RotA * RotB)
98   Вызывает CuttingPlaneTransforms.Emplace(Transform)
101 Объявляет — const FVector ZMin(-Bounds.GetExtent() * FVector(1.0f, 1.0f, 0.0f));
102 Объявляет — const FVector ZMax(Bounds.GetExtent() * FVector(1.0f, 1.0f, 0.0f));
104 Цикл — for (int32 zz = 0; zz < SliceSettings->SlicesZ; ++zz)
106   Объявляет — const FVector SlicePosition(FVector(Center.X, Center.Y, Min.Z) + FVector(0.0f, 0.0f, (Step.Z * zz) + Step.Z) + RandomStream.VRand() * RandomStream.GetFraction() * SliceSettings->SliceOffsetVariation);
107   Объявляет — FTransform Transform(SlicePosition);
108   Объявляет — const FQuat RotA(FVector::RightVector, RandomStream.FRandRange(0.0f, SliceAngleVariationInRadians));
109   Объявляет — const FQuat RotB(FVector::ForwardVector, RandomStream.FRandRange(0.0f, SliceAngleVariationInRadians));
110   Вызывает Transform.ConcatenateRotation(RotA * RotB)
111   Вызывает CuttingPlaneTransforms.Emplace(Transform)
```

<a id="sym-220015"></a>

## UFractureToolSlice::Render

Plugins/Experimental/ChaosEditor/Source/FractureEditor/Private/FractureToolSlice.cpp, строка 115 · function

```
void UFractureToolSlice::Render(const FSceneView * View,FViewport * Viewport,FPrimitiveDrawInterface * PDI)
```

AST · строки 115–132

```
117 Если (CutterSettings->bDrawDiagram)
119   Вызывает EnumerateVisualizationMapping(PlanesMappings, RenderCuttingPlanesTransforms.Num(), [&](int32 Idx, FVector ExplodedVector) { const FTransform& Transform = RenderCuttingPlanesTransforms[Idx]; FVector Center = Transform.GetLocation() + ExplodedVector; PDI->DrawPoint(Center, FLinearColor::Green, 4.f, SDPG_Foreground); PDI->DrawLine(Center, Center + Transform.GetUnitAxis(EAxis::X) * RenderCuttingPlaneSize, FLinearColor(255, 0, 0), SDPG_Foreground); PDI->DrawLine(Center, Center + Transform.GetUnitAxis(EAxis::Y) * RenderCuttingPlaneSize, FLinearColor(0, 255, 0), SDPG_Foreground); PDI->DrawLine(Center + Transform.GetUnitAxis(EAxis::X) * RenderCuttingPlaneSize, Center + Transform.GetUnitAxis(EAxis::X) * RenderCuttingPlaneSize + Transform.GetUnitAxis(EAxis::Y) * RenderCuttingPlaneSize, FLinearColor(255, 0, 0), SDPG_Foreground); PDI->DrawLine(Center + Transform.GetUnitAxis(EAxis::Y) * RenderCuttingPlaneSize, Center + Transform.GetUnitAxis(EAxis::X) * RenderCuttingPlaneSize + Transform.GetUnitAxis(EAxis::Y) * RenderCuttingPlaneSize, FLinearColor(0, 255, 0), SDPG_Foreground); })
```

<a id="sym-220016"></a>

## UFractureToolSlice::Render::__anond8e37fce0102

Plugins/Experimental/ChaosEditor/Source/FractureEditor/Private/FractureToolSlice.cpp, строка 120 · function

```
UFractureToolSlice::Render::__anond8e37fce0102(int32 Idx, FVector ExplodedVector)
```

Лямбда AST · строки 120–130

```
119 Захват лямбды — [&]
121 Объявляет — const FTransform& Transform = RenderCuttingPlanesTransforms[Idx];
122 Объявляет — FVector Center = Transform.GetLocation() + ExplodedVector;
123 Вызывает PDI->DrawPoint(Center, FLinearColor::Green, 4.f, SDPG_Foreground)
125 Вызывает PDI->DrawLine(Center, Center + Transform.GetUnitAxis(EAxis::X) * RenderCuttingPlaneSize, FLinearColor(255, 0, 0), SDPG_Foreground)
126 Вызывает PDI->DrawLine(Center, Center + Transform.GetUnitAxis(EAxis::Y) * RenderCuttingPlaneSize, FLinearColor(0, 255, 0), SDPG_Foreground)
128 Вызывает PDI->DrawLine(Center + Transform.GetUnitAxis(EAxis::X) * RenderCuttingPlaneSize, Center + Transform.GetUnitAxis(EAxis::X) * RenderCuttingPlaneSize + Transform.GetUnitAxis(EAxis::Y) * RenderCuttingPlaneSize, FLinearColor(255, 0, 0), SDPG_Foreground)
129 Вызывает PDI->DrawLine(Center + Transform.GetUnitAxis(EAxis::Y) * RenderCuttingPlaneSize, Center + Transform.GetUnitAxis(EAxis::X) * RenderCuttingPlaneSize + Transform.GetUnitAxis(EAxis::Y) * RenderCuttingPlaneSize, FLinearColor(0, 255, 0), SDPG_Foreground)
```

<a id="sym-220017"></a>

## UFractureToolSlice::FractureContextChanged

Plugins/Experimental/ChaosEditor/Source/FractureEditor/Private/FractureToolSlice.cpp, строка 134 · function

```
void UFractureToolSlice::FractureContextChanged()
```

AST · строки 134–160

```
136 Вызывает UpdateDefaultRandomSeed()
137 Объявляет — TArray<FFractureToolContext> FractureContexts = GetFractureToolContexts();
139 Вызывает ClearVisualizations()
141 Записывает в RenderCuttingPlaneSize значение FLT_MAX
142 Перебор — for (FFractureToolContext& FractureContext : FractureContexts)
144   Объявляет — FBox Bounds = FractureContext.GetWorldBounds();
145   Если (!Bounds.IsValid)
147     Переходит к следующей итерации — continue;
149   Объявляет — int32 CollectionIdx = VisualizedCollections.Add(FractureContext.GetGeometryCollectionComponent());
150   Объявляет — int32 BoneIdx = FractureContext.GetSelection().Num() == 1 ? FractureContext.GetSelection()[0] : INDEX_NONE;
151   Вызывает PlanesMappings.AddMapping(CollectionIdx, BoneIdx, RenderCuttingPlanesTransforms.Num())
153   Вызывает GenerateSliceTransforms(FractureContext, RenderCuttingPlanesTransforms)
155   Если (Bounds.GetExtent().GetMax() < RenderCuttingPlaneSize)
157     Записывает в RenderCuttingPlaneSize значение Bounds.GetExtent().GetMax()
```

<a id="sym-220018"></a>

## UFractureToolSlice::ExecuteFracture

Plugins/Experimental/ChaosEditor/Source/FractureEditor/Private/FractureToolSlice.cpp, строка 162 · function

```
int32 UFractureToolSlice::ExecuteFracture(const FFractureToolContext & FractureContext)
```

AST · строки 162–192

```
164 Если (FractureContext.IsValid())
166   Объявляет — TArray<FTransform> LocalCuttingPlanesTransforms;
167   Вызывает GenerateSliceTransforms(FractureContext, LocalCuttingPlanesTransforms)
169   Объявляет — TArray<FPlane> CuttingPlanes;
170   Вызывает CuttingPlanes.Reserve(LocalCuttingPlanesTransforms.Num())
172   Перебор — for (const FTransform& Transform : LocalCuttingPlanesTransforms)
174     Вызывает CuttingPlanes.Add(FPlane(Transform.GetLocation(), Transform.GetUnitAxis(EAxis::Z)))
177   Объявляет — FInternalSurfaceMaterials InternalSurfaceMaterials;
178   Объявляет — FNoiseSettings NoiseSettings;
179   Если (CutterSettings->Amplitude > 0.0f)
181     Вызывает CutterSettings->TransferNoiseSettings(NoiseSettings)
182     Записывает в InternalSurfaceMaterials.NoiseSettings значение NoiseSettings
186   Вызывает ClearProximity(FractureContext.GetGeometryCollection().Get())
188   Возвращает CutMultipleWithMultiplePlanes(CuttingPlanes, InternalSurfaceMaterials, *FractureContext.GetGeometryCollection(), FractureContext.GetSelection(), CutterSettings->Grout, CollisionSettings->GetPointSpacing(), FractureContext.GetSeed(), FractureContext.GetTransform(), true, nullptr, FIslandSplitSettings(CutterSettings->bSplitIslands, CutterSettings->CloseVertexDistance, CutterSettings->VertexToSurfaceBridgeDistance))
191 Возвращает INDEX_NONE
```

<a id="sym-220019"></a>

## UFractureSliceSettings::UFractureSliceSettings

Plugins/Experimental/ChaosEditor/Source/FractureEditor/Private/FractureToolSlice.h, строка 19 · function

```
UFractureSliceSettings::UFractureSliceSettings(const FObjectInitializer & ObjInit)
```

AST · строки 19–26

```
20 Инициализирует — : Super(ObjInit) , SlicesX(3) , SlicesY(3) , SlicesZ(1) , SliceAngleVariation(0.0f) , SliceOffsetVariation(0.0f)
26 Пустое тело функции.
```

<a id="sym-220020"></a>

## UFractureToolSlice::UFractureToolSlice

Plugins/Experimental/ChaosEditor/Source/FractureEditor/Private/FractureToolSlice.h, строка 55 · prototype

```
UFractureToolSlice::UFractureToolSlice(const FObjectInitializer & ObjInit)
```

[Разбор связанной реализации](symbols-0221.md#sym-220008)

<a id="sym-220021"></a>

## UFractureToolSlice::GetDisplayText

Plugins/Experimental/ChaosEditor/Source/FractureEditor/Private/FractureToolSlice.h, строка 58 · prototype

```
FText UFractureToolSlice::GetDisplayText() const
```

[Разбор связанной реализации](symbols-0221.md#sym-220009)

Комментарий исходника

```
UFractureTool Interface
```

<a id="sym-220022"></a>

## UFractureToolSlice::GetTooltipText

Plugins/Experimental/ChaosEditor/Source/FractureEditor/Private/FractureToolSlice.h, строка 59 · prototype

```
FText UFractureToolSlice::GetTooltipText() const
```

[Разбор связанной реализации](symbols-0221.md#sym-220010)

<a id="sym-220023"></a>

## UFractureToolSlice::GetToolIcon

Plugins/Experimental/ChaosEditor/Source/FractureEditor/Private/FractureToolSlice.h, строка 60 · prototype

```
FSlateIcon UFractureToolSlice::GetToolIcon() const
```

[Разбор связанной реализации](symbols-0221.md#sym-220011)

<a id="sym-220024"></a>

## UFractureToolSlice::RegisterUICommand

Plugins/Experimental/ChaosEditor/Source/FractureEditor/Private/FractureToolSlice.h, строка 62 · prototype

```
void UFractureToolSlice::RegisterUICommand(FFractureEditorCommands * BindingContext)
```

[Разбор связанной реализации](symbols-0221.md#sym-220012)

<a id="sym-220025"></a>

## UFractureToolSlice::GetSettingsObjects

Plugins/Experimental/ChaosEditor/Source/FractureEditor/Private/FractureToolSlice.h, строка 64 · prototype

```
TArray<UObject * > UFractureToolSlice::GetSettingsObjects() const
```

[Разбор связанной реализации](symbols-0221.md#sym-220013)

<a id="sym-220026"></a>

## UFractureToolSlice::Render

Plugins/Experimental/ChaosEditor/Source/FractureEditor/Private/FractureToolSlice.h, строка 65 · prototype

```
void UFractureToolSlice::Render(const FSceneView * View,FViewport * Viewport,FPrimitiveDrawInterface * PDI)
```

[Разбор связанной реализации](symbols-0221.md#sym-220015)

<a id="sym-220027"></a>

## UFractureToolSlice::FractureContextChanged

Plugins/Experimental/ChaosEditor/Source/FractureEditor/Private/FractureToolSlice.h, строка 67 · prototype

```
void UFractureToolSlice::FractureContextChanged()
```

[Разбор связанной реализации](symbols-0221.md#sym-220017)

<a id="sym-220028"></a>

## UFractureToolSlice::ExecuteFracture

Plugins/Experimental/ChaosEditor/Source/FractureEditor/Private/FractureToolSlice.h, строка 68 · prototype

```
int32 UFractureToolSlice::ExecuteFracture(const FFractureToolContext & Context)
```

[Разбор связанной реализации](symbols-0221.md#sym-220018)

<a id="sym-220029"></a>

## UFractureToolSlice::GenerateSliceTransforms

Plugins/Experimental/ChaosEditor/Source/FractureEditor/Private/FractureToolSlice.h, строка 70 · prototype

```
void UFractureToolSlice::GenerateSliceTransforms(const FFractureToolContext & Context,TArray<FTransform> & CuttingPlaneTransforms)
```

[Разбор связанной реализации](symbols-0221.md#sym-220014)

<a id="sym-220030"></a>

## UFractureToolSlice::ConfigureCutterSettings

Plugins/Experimental/ChaosEditor/Source/FractureEditor/Private/FractureToolSlice.h, строка 72 · function

```
void UFractureToolSlice::ConfigureCutterSettings()
```

AST · строки 72–77

```
74 Записывает в CutterSettings->bGroupFractureToggleEnabled значение true
75 Записывает в CutterSettings->bDrawSitesToggleEnabled значение false
76 Записывает в CutterSettings->bNoisePreviewToggleEnabled значение false
```

<a id="sym-220031"></a>

## UFractureToolSlice::ClearVisualizations

Plugins/Experimental/ChaosEditor/Source/FractureEditor/Private/FractureToolSlice.h, строка 84 · function

```
void UFractureToolSlice::ClearVisualizations()
```

AST · строки 84–89

```
86 Вызывает Super::ClearVisualizations()
87 Вызывает RenderCuttingPlanesTransforms.Empty()
88 Вызывает PlanesMappings.Empty()
```

<a id="sym-220032"></a>

## UFractureToolSplitIslands::UFractureToolSplitIslands

Plugins/Experimental/ChaosEditor/Source/FractureEditor/Private/FractureToolSplitIslands.cpp, строка 14 · function

```
UFractureToolSplitIslands::UFractureToolSplitIslands(const FObjectInitializer & ObjInit)
```

AST · строки 14–21

```
15 Инициализирует — : Super(ObjInit)
17 Записывает в SplitIslandsSettings значение NewObject<UFractureSplitIslandsSettings>(GetTransientPackage(), UFractureSplitIslandsSettings::StaticClass())
18 Записывает в SplitIslandsSettings->OwnerTool значение this
19 Записывает в CollisionSettings значение NewObject<UFractureCollisionSettings>(GetTransientPackage(), UFractureCollisionSettings::StaticClass())
20 Записывает в CollisionSettings->OwnerTool значение this
```

<a id="sym-220033"></a>

## UFractureToolSplitIslands::CanExecute

Plugins/Experimental/ChaosEditor/Source/FractureEditor/Private/FractureToolSplitIslands.cpp, строка 23 · function

```
bool UFractureToolSplitIslands::CanExecute() const
```

AST · строки 23–31

```
25 Если (!IsGeometryCollectionSelected())
27   Возвращает false
30 Возвращает true
```

<a id="sym-220034"></a>

## UFractureToolSplitIslands::GetDisplayText

Plugins/Experimental/ChaosEditor/Source/FractureEditor/Private/FractureToolSplitIslands.cpp, строка 33 · function

```
FText UFractureToolSplitIslands::GetDisplayText() const
```

AST · строки 33–36

```
35 Возвращает FText(LOCTEXT("FractureToolSplitIslands", "Split Islands"))
```

<a id="sym-220035"></a>

## UFractureToolSplitIslands::GetTooltipText

Plugins/Experimental/ChaosEditor/Source/FractureEditor/Private/FractureToolSplitIslands.cpp, строка 38 · function

```
FText UFractureToolSplitIslands::GetTooltipText() const
```

AST · строки 38–41

```
40 Возвращает FText(LOCTEXT("FractureToolSplitIslandsTooltip", "Split selected geometry into islands based on mesh connectivity and distances"))
```

<a id="sym-220036"></a>

## UFractureToolSplitIslands::GetToolIcon

Plugins/Experimental/ChaosEditor/Source/FractureEditor/Private/FractureToolSplitIslands.cpp, строка 43 · function

```
FSlateIcon UFractureToolSplitIslands::GetToolIcon() const
```

Возвращает результат FSlateIcon с аргументами "FractureEditorStyle", "FractureEditor.SplitIslands". Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 43–46

```
45 Возвращает FSlateIcon("FractureEditorStyle", "FractureEditor.SplitIslands")
```

<a id="sym-220037"></a>

## UFractureToolSplitIslands::RegisterUICommand

Plugins/Experimental/ChaosEditor/Source/FractureEditor/Private/FractureToolSplitIslands.cpp, строка 48 · function

```
void UFractureToolSplitIslands::RegisterUICommand(FFractureEditorCommands * BindingContext)
```

AST · строки 48–52

```
50 Вызывает UI_COMMAND_EXT(BindingContext, UICommandInfo, "SplitIslands", "Split", "Split selected geometry into islands based on mesh connectivity and distances", EUserInterfaceActionType::ToggleButton, FInputChord())
51 Записывает в BindingContext->SplitIslands значение UICommandInfo
```

<a id="sym-220038"></a>

## UFractureToolSplitIslands::GetSettingsObjects

Plugins/Experimental/ChaosEditor/Source/FractureEditor/Private/FractureToolSplitIslands.cpp, строка 54 · function

```
TArray<UObject * > UFractureToolSplitIslands::GetSettingsObjects() const
```

AST · строки 54–60

```
56 Объявляет — TArray<UObject*> Settings;
57 Вызывает Settings.Add(SplitIslandsSettings)
58 Вызывает Settings.Add(CollisionSettings)
59 Возвращает Settings
```

<a id="sym-220039"></a>

## UFractureToolSplitIslands::GetFractureToolContexts

Plugins/Experimental/ChaosEditor/Source/FractureEditor/Private/FractureToolSplitIslands.cpp, строка 62 · function

```
TArray<FFractureToolContext> UFractureToolSplitIslands::GetFractureToolContexts() const
```

AST · строки 62–80

```
64 Объявляет — TArray<FFractureToolContext> Contexts;
65 Объявляет — TSet<UGeometryCollectionComponent*> GeomCompSelection;
66 Вызывает GetSelectedGeometryCollectionComponents(GeomCompSelection)
68 Перебор — for (UGeometryCollectionComponent* GeometryCollectionComponent : GeomCompSelection)
70   Если (GeometryCollectionComponent->GetRestCollection())
72     Объявляет — FFractureToolContext Context(GeometryCollectionComponent);
73     Вызывает Context.Sanitize()
74     Вызывает Context.ConvertSelectionToLeafNodes()
75     Вызывает Contexts.Add(Context)
79 Возвращает Contexts
```

<a id="sym-220040"></a>

## UFractureToolSplitIslands::ExecuteFracture

Plugins/Experimental/ChaosEditor/Source/FractureEditor/Private/FractureToolSplitIslands.cpp, строка 82 · function

```
int32 UFractureToolSplitIslands::ExecuteFracture(const FFractureToolContext & FractureContext)
```

AST · строки 82–96

```
84 Объявляет — FGeometryCollection& Collection = *FractureContext.GetGeometryCollection();
86 Объявляет — FIslandSplitSettings Settings;
87 Записывает в Settings.CloseVertexDistance значение SplitIslandsSettings->CloseVertexDistance
88 Записывает в Settings.VertexToSurfaceBridgeDistance значение SplitIslandsSettings->VertexToSurfaceBridgeDistance
90 Возвращает ::SplitIslands( Collection, FractureContext.GetSelection(), CollisionSettings->GetPointSpacing(), nullptr, // Progress Settings)
```

<a id="sym-220041"></a>

## UFractureSplitIslandsSettings::UFractureSplitIslandsSettings

Plugins/Experimental/ChaosEditor/Source/FractureEditor/Private/FractureToolSplitIslands.h, строка 20 · function

```
UFractureSplitIslandsSettings::UFractureSplitIslandsSettings(const FObjectInitializer & ObjInit)
```

AST · строки 20–22

```
21 Инициализирует — : Super(ObjInit)
22 Пустое тело функции.
```

<a id="sym-220042"></a>

## UFractureToolSplitIslands::UFractureToolSplitIslands

Plugins/Experimental/ChaosEditor/Source/FractureEditor/Private/FractureToolSplitIslands.h, строка 41 · prototype

```
UFractureToolSplitIslands::UFractureToolSplitIslands(const FObjectInitializer & ObjInit)
```

[Разбор связанной реализации](symbols-0221.md#sym-220032)

<a id="sym-220043"></a>

## UFractureToolSplitIslands::GetDisplayText

Plugins/Experimental/ChaosEditor/Source/FractureEditor/Private/FractureToolSplitIslands.h, строка 47 · prototype

```
FText UFractureToolSplitIslands::GetDisplayText() const
```

[Разбор связанной реализации](symbols-0221.md#sym-220034)

<a id="sym-220044"></a>

## UFractureToolSplitIslands::GetTooltipText

Plugins/Experimental/ChaosEditor/Source/FractureEditor/Private/FractureToolSplitIslands.h, строка 48 · prototype

```
FText UFractureToolSplitIslands::GetTooltipText() const
```

[Разбор связанной реализации](symbols-0221.md#sym-220035)

<a id="sym-220045"></a>

## UFractureToolSplitIslands::GetApplyText

Plugins/Experimental/ChaosEditor/Source/FractureEditor/Private/FractureToolSplitIslands.h, строка 49 · function

```
FText UFractureToolSplitIslands::GetApplyText() const
```

AST · строки 49–49

```
49 Возвращает FText(NSLOCTEXT("FractureSplitIslands", "ExecuteSplitIslands", "Split Islands"))
```

<a id="sym-220046"></a>

## UFractureToolSplitIslands::GetToolIcon

Plugins/Experimental/ChaosEditor/Source/FractureEditor/Private/FractureToolSplitIslands.h, строка 50 · prototype

```
FSlateIcon UFractureToolSplitIslands::GetToolIcon() const
```

[Разбор связанной реализации](symbols-0221.md#sym-220036)

<a id="sym-220047"></a>

## UFractureToolSplitIslands::RegisterUICommand

Plugins/Experimental/ChaosEditor/Source/FractureEditor/Private/FractureToolSplitIslands.h, строка 51 · prototype

```
void UFractureToolSplitIslands::RegisterUICommand(FFractureEditorCommands * BindingContext)
```

[Разбор связанной реализации](symbols-0221.md#sym-220037)

<a id="sym-220048"></a>

## UFractureToolSplitIslands::GetSettingsObjects

Plugins/Experimental/ChaosEditor/Source/FractureEditor/Private/FractureToolSplitIslands.h, строка 52 · prototype

```
TArray<UObject * > UFractureToolSplitIslands::GetSettingsObjects() const
```

[Разбор связанной реализации](symbols-0221.md#sym-220038)

<a id="sym-220049"></a>

## UFractureToolSplitIslands::ExecuteFracture

Plugins/Experimental/ChaosEditor/Source/FractureEditor/Private/FractureToolSplitIslands.h, строка 53 · prototype

```
int32 UFractureToolSplitIslands::ExecuteFracture(const FFractureToolContext & FractureContext)
```

[Разбор связанной реализации](symbols-0221.md#sym-220040)

<a id="sym-220050"></a>

## UFractureToolSplitIslands::CanExecute

Plugins/Experimental/ChaosEditor/Source/FractureEditor/Private/FractureToolSplitIslands.h, строка 54 · prototype

```
bool UFractureToolSplitIslands::CanExecute() const
```

[Разбор связанной реализации](symbols-0221.md#sym-220033)

<a id="sym-220051"></a>

## UFractureToolSplitIslands::GetFractureToolContexts

Plugins/Experimental/ChaosEditor/Source/FractureEditor/Private/FractureToolSplitIslands.h, строка 56 · prototype

```
TArray<FFractureToolContext> UFractureToolSplitIslands::GetFractureToolContexts() const
```

[Разбор связанной реализации](symbols-0221.md#sym-220039)

<a id="sym-220052"></a>

## __anon77a545290111::ConvertTargetFacesEnum

Plugins/Experimental/ChaosEditor/Source/FractureEditor/Private/FractureToolUV.cpp, строка 36 · function

```
UE::PlanarCut::ETargetFaces __anon77a545290111::ConvertTargetFacesEnum(ETargetFaces TargetFaces)
```

AST · строки 36–43

```
38 Возвращает TargetFaces == ETargetFaces::SelectedMaterialIDs ? UE::PlanarCut::ETargetFaces::CustomFaces : TargetFaces == ETargetFaces::AllFaces ? UE::PlanarCut::ETargetFaces::AllFaces : TargetFaces == ETargetFaces::ExternalFaces ? UE::PlanarCut::ETargetFaces::ExternalFaces : UE::PlanarCut::ETargetFaces::InternalFaces
```

<a id="sym-220053"></a>

## __anon77a545290111::TargetsMaterialIDs

Plugins/Experimental/ChaosEditor/Source/FractureEditor/Private/FractureToolUV.cpp, строка 45 · function

```
bool __anon77a545290111::TargetsMaterialIDs(ETargetFaces TargetFaces)
```

AST · строки 45–48

```
47 Возвращает TargetFaces != ETargetFaces::InternalFaces && TargetFaces != ETargetFaces::ExternalFaces && TargetFaces != ETargetFaces::AllFaces
```

<a id="sym-220054"></a>

## UFractureAutoUVSettings::SetNumUVChannels

Plugins/Experimental/ChaosEditor/Source/FractureEditor/Private/FractureToolUV.cpp, строка 52 · function

```
void UFractureAutoUVSettings::SetNumUVChannels(int32 NumUVChannels)
```

AST · строки 52–64

```
54 Записывает в NumUVChannels значение FMath::Clamp<int32>(NumUVChannels, 1, GeometryCollectionUV::MAX_NUM_UV_CHANNELS)
55 Вызывает UVChannelNamesList.Reset()
56 Цикл — for (int32 k = 0; k < NumUVChannels; ++k)
58   Вызывает UVChannelNamesList.Add(FString::Printf(TEXT("UV %d"), k))
60 Если (GetSelectedChannelIndex(false) == INDEX_NONE)
62   Записывает в UVChannel значение UVChannelNamesList[0]
```

<a id="sym-220055"></a>

## UFractureAutoUVSettings::GetSelectedChannelIndex

Plugins/Experimental/ChaosEditor/Source/FractureEditor/Private/FractureToolUV.cpp, строка 66 · function

```
int32 UFractureAutoUVSettings::GetSelectedChannelIndex(bool bForceToZeroOnFailure)
```

AST · строки 66–74

```
68 Объявляет — int32 FoundIndex = UVChannelNamesList.IndexOfByKey(UVChannel);
69 Если (FoundIndex == INDEX_NONE && bForceToZeroOnFailure)
71   Записывает в FoundIndex значение 0
73 Возвращает FoundIndex
```

<a id="sym-220056"></a>

## UFractureAutoUVSettings::ChangeNumUVChannels

Plugins/Experimental/ChaosEditor/Source/FractureEditor/Private/FractureToolUV.cpp, строка 76 · function

```
void UFractureAutoUVSettings::ChangeNumUVChannels(int32 Delta)
```

AST · строки 76–84

```
78 Объявляет — int32 Target = UVChannelNamesList.Num() + Delta;
79 Если (Target > 0 && Target <= GeometryCollectionUV::MAX_NUM_UV_CHANNELS)
81   Объявляет — UFractureToolAutoUV* AutoUVTool = Cast<UFractureToolAutoUV>(OwnerTool.Get());
82   Вызывает AutoUVTool->UpdateUVChannels(Target)
```

<a id="sym-220057"></a>

## UFractureAutoUVSettings::DisableBoneColors

Plugins/Experimental/ChaosEditor/Source/FractureEditor/Private/FractureToolUV.cpp, строка 86 · function

```
void UFractureAutoUVSettings::DisableBoneColors()
```

AST · строки 86–90

```
88 Объявляет — UFractureToolAutoUV* AutoUVTool = Cast<UFractureToolAutoUV>(OwnerTool.Get());
89 Вызывает AutoUVTool->DisableBoneColors()
```

<a id="sym-220058"></a>

## UFractureAutoUVSettings::BoxProjectUVs

Plugins/Experimental/ChaosEditor/Source/FractureEditor/Private/FractureToolUV.cpp, строка 92 · function

```
void UFractureAutoUVSettings::BoxProjectUVs()
```

AST · строки 92–96

```
94 Объявляет — UFractureToolAutoUV* AutoUVTool = Cast<UFractureToolAutoUV>(OwnerTool.Get());
95 Вызывает AutoUVTool->BoxProjectUVs()
```

<a id="sym-220059"></a>

## UFractureAutoUVSettings::LayoutUVs

Plugins/Experimental/ChaosEditor/Source/FractureEditor/Private/FractureToolUV.cpp, строка 98 · function

```
void UFractureAutoUVSettings::LayoutUVs()
```

AST · строки 98–102

```
100 Объявляет — UFractureToolAutoUV* AutoUVTool = Cast<UFractureToolAutoUV>(OwnerTool.Get());
101 Вызывает AutoUVTool->LayoutUVs()
```

<a id="sym-220060"></a>

## UFractureAutoUVSettings::BakeTexture

Plugins/Experimental/ChaosEditor/Source/FractureEditor/Private/FractureToolUV.cpp, строка 104 · function

```
void UFractureAutoUVSettings::BakeTexture()
```

AST · строки 104–108

```
106 Объявляет — UFractureToolAutoUV* AutoUVTool = Cast<UFractureToolAutoUV>(OwnerTool.Get());
107 Вызывает AutoUVTool->BakeTexture()
```

<a id="sym-220061"></a>

## UFractureToolAutoUV::UFractureToolAutoUV

Plugins/Experimental/ChaosEditor/Source/FractureEditor/Private/FractureToolUV.cpp, строка 110 · function

```
UFractureToolAutoUV::UFractureToolAutoUV(const FObjectInitializer & ObjInit)
```

AST · строки 110–115

```
111 Инициализирует — : Super(ObjInit)
113 Записывает в AutoUVSettings значение NewObject<UFractureAutoUVSettings>(GetTransientPackage(), UFractureAutoUVSettings::StaticClass())
114 Записывает в AutoUVSettings->OwnerTool значение this
```

<a id="sym-220062"></a>

## UFractureToolAutoUV::CanExecute

Plugins/Experimental/ChaosEditor/Source/FractureEditor/Private/FractureToolUV.cpp, строка 117 · function

```
bool UFractureToolAutoUV::CanExecute() const
```

AST · строки 117–125

```
119 Если (!IsGeometryCollectionSelected())
121   Возвращает false
124 Возвращает true
```

<a id="sym-220063"></a>

## UFractureToolAutoUV::GetDisplayText

Plugins/Experimental/ChaosEditor/Source/FractureEditor/Private/FractureToolUV.cpp, строка 127 · function

```
FText UFractureToolAutoUV::GetDisplayText() const
```

AST · строки 127–130

```
129 Возвращает FText(LOCTEXT("FractureToolAutoUV", "AutoUV Fracture"))
```

<a id="sym-220064"></a>

## UFractureToolAutoUV::GetTooltipText

Plugins/Experimental/ChaosEditor/Source/FractureEditor/Private/FractureToolUV.cpp, строка 132 · function

```
FText UFractureToolAutoUV::GetTooltipText() const
```

AST · строки 132–135

```
134 Возвращает FText(LOCTEXT("FractureToolAutoUVTooltip", "This enables you to automatically layout UVs for internal fracture pieces, and procedurally fill a corresponding texture."))
```

<a id="sym-220065"></a>

## UFractureToolAutoUV::GetToolIcon

Plugins/Experimental/ChaosEditor/Source/FractureEditor/Private/FractureToolUV.cpp, строка 137 · function

```
FSlateIcon UFractureToolAutoUV::GetToolIcon() const
```

Возвращает результат FSlateIcon с аргументами "FractureEditorStyle", "FractureEditor.AutoUV". Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 137–140

```
139 Возвращает FSlateIcon("FractureEditorStyle", "FractureEditor.AutoUV")
```

<a id="sym-220066"></a>

## UFractureToolAutoUV::RegisterUICommand

Plugins/Experimental/ChaosEditor/Source/FractureEditor/Private/FractureToolUV.cpp, строка 142 · function

```
void UFractureToolAutoUV::RegisterUICommand(FFractureEditorCommands * BindingContext)
```

AST · строки 142–146

```
144 Вызывает UI_COMMAND_EXT(BindingContext, UICommandInfo, "AutoUV", "AutoUV", "Autogenerate UVs and textures for geometry collections (especially for internal fracture surfaces).", EUserInterfaceActionType::ToggleButton, FInputChord())
145 Записывает в BindingContext->AutoUV значение UICommandInfo
```

<a id="sym-220067"></a>

## UFractureToolAutoUV::GetSettingsObjects

Plugins/Experimental/ChaosEditor/Source/FractureEditor/Private/FractureToolUV.cpp, строка 148 · function

```
TArray<UObject * > UFractureToolAutoUV::GetSettingsObjects() const
```

AST · строки 148–153

```
150 Объявляет — TArray<UObject*> Settings;
151 Вызывает Settings.Add(AutoUVSettings)
152 Возвращает Settings
```

<a id="sym-220068"></a>

## UFractureToolAutoUV::FractureContextChanged

Plugins/Experimental/ChaosEditor/Source/FractureEditor/Private/FractureToolUV.cpp, строка 155 · function

```
void UFractureToolAutoUV::FractureContextChanged()
```

Передаёт управление UpdateUVChannels с аргументами -1. Сам вызов записан как отдельная инструкция.

AST · строки 155–158

```
157 Вызывает UpdateUVChannels(-1)
```

<a id="sym-220069"></a>

## UFractureToolAutoUV::UpdateUVChannels

Plugins/Experimental/ChaosEditor/Source/FractureEditor/Private/FractureToolUV.cpp, строка 160 · function

```
void UFractureToolAutoUV::UpdateUVChannels(int32 TargetNumUVChannels)
```

AST · строки 160–212

```
162 Объявляет — int32 MinUVChannels = GeometryCollectionUV::MAX_NUM_UV_CHANNELS;
164 Объявляет — TSet<UGeometryCollectionComponent*> GeomCompSelection;
165 Вызывает GetSelectedGeometryCollectionComponents(GeomCompSelection)
166 Перебор — for (UGeometryCollectionComponent* GeometryCollectionComponent : GeomCompSelection)
168   Если (GeometryCollectionComponent->GetRestCollection())
170     Объявляет — const int32 NumChannels = GeometryCollectionComponent->GetRestCollection()->GetGeometryCollection()->NumUVLayers();
171     Записывает в MinUVChannels значение FMath::Min(MinUVChannels, NumChannels)
175 Если (TargetNumUVChannels > -1 && TargetNumUVChannels != MinUVChannels)
177   Объявляет — FScopedTransaction Transaction(LOCTEXT("UpdateUVChannels", "Update UV Channels"), !GeomCompSelection.IsEmpty());
179   Объявляет — bool bIsIncreasing = TargetNumUVChannels > MinUVChannels;
180   Перебор — for (UGeometryCollectionComponent* GeometryCollectionComponent : GeomCompSelection)
182     Если (GeometryCollectionComponent->GetRestCollection())
184       Объявляет — const int32 NumChannels = GeometryCollectionComponent->GetRestCollection()->GetGeometryCollection()->NumUVLayers();
187       Если (NumChannels < TargetNumUVChannels || !bIsIncreasing)
189         Объявляет — FGeometryCollectionEdit Edit(GeometryCollectionComponent, GeometryCollection::EEditUpdate::Rest, true);
190         Вызывает GeometryCollectionComponent->GetRestCollection()->GetGeometryCollection()->SetNumUVLayers(TargetNumUVChannels)
191         Если (bIsIncreasing)
194           Объявляет — FGeometryCollection& Collection = *GeometryCollectionComponent->GetRestCollection()->GetGeometryCollection();
195           Объявляет — GeometryCollection::UV::FUVLayers Layers = GeometryCollection::UV::FindActiveUVLayers(Collection);
196           Цикл — for (int32 Idx = 0; Idx < Layers[0].Num(); Idx++)
198             Цикл — for (int32 Ch = NumChannels; Ch < TargetNumUVChannels; Ch++)
200               Записывает в Layers[Ch][Idx] значение Layers[0][Idx]
204         Вызывает Edit.GetRestCollection()->RebuildRenderData()
208   Записывает в MinUVChannels значение TargetNumUVChannels
211 Вызывает AutoUVSettings->SetNumUVChannels(MinUVChannels)
```

<a id="sym-220070"></a>

## UFractureToolAutoUV::DisableBoneColors

Plugins/Experimental/ChaosEditor/Source/FractureEditor/Private/FractureToolUV.cpp, строка 214 · function

```
void UFractureToolAutoUV::DisableBoneColors()
```

AST · строки 214–229

```
216 Объявляет — TSet<UGeometryCollectionComponent*> GeomCompSelection;
217 Вызывает GetSelectedGeometryCollectionComponents(GeomCompSelection)
219 Объявляет — FScopedTransaction Transaction(LOCTEXT("DisableBoneColors", "Disable Bone Colors"), !GeomCompSelection.IsEmpty());
220 Перебор — for (UGeometryCollectionComponent* GeometryCollectionComponent : GeomCompSelection)
222   Если (GeometryCollectionComponent->GetRestCollection())
224     Вызывает GeometryCollectionComponent->Modify()
225     Вызывает GeometryCollectionComponent->SetShowBoneColors(false)
226     Вызывает GeometryCollectionComponent->MarkRenderStateDirty()
```

<a id="sym-220071"></a>

## UFractureToolAutoUV::BoxProjectUVs

Plugins/Experimental/ChaosEditor/Source/FractureEditor/Private/FractureToolUV.cpp, строка 231 · function

```
void UFractureToolAutoUV::BoxProjectUVs()
```

AST · строки 231–258

```
233 Объявляет — int32 UVLayer = AutoUVSettings->GetSelectedChannelIndex();
235 Объявляет — TArray<int32> EmptyMaterialIDs;
236 Объявляет — UE::PlanarCut::ETargetFaces TargetFaces = ConvertTargetFacesEnum(AutoUVSettings->TargetFaces);
238 Объявляет — TSet<UGeometryCollectionComponent*> GeomCompSelection;
239 Вызывает GetSelectedGeometryCollectionComponents(GeomCompSelection)
241 Объявляет — FScopedTransaction Transaction(LOCTEXT("BoxProjectUVs", "Box Project UVs"), !GeomCompSelection.IsEmpty());
242 Перебор — for (UGeometryCollectionComponent* GeometryCollectionComponent : GeomCompSelection)
244   Если (GeometryCollectionComponent->GetRestCollection())
246     Объявляет — FGeometryCollectionEdit Edit(GeometryCollectionComponent, GeometryCollection::EEditUpdate::Rest, true);
247     Вызывает UE::PlanarCut::BoxProjectUVs(UVLayer, *GeometryCollectionComponent->GetRestCollection()->GetGeometryCollection(), (FVector3d)AutoUVSettings->ProjectionScale, TargetFaces, !TargetsMaterialIDs(AutoUVSettings->TargetFaces) ? EmptyMaterialIDs : AutoUVSettings->MaterialIDs, (FVector2f)AutoUVSettings->ProjectionUVOffset, AutoUVSettings->bAutoFitToBounds, AutoUVSettings->bCenterAtPivot, AutoUVSettings->bUniformProjectionScale)
255     Вызывает Edit.GetRestCollection()->RebuildRenderData()
```

<a id="sym-220072"></a>

## UFractureToolAutoUV::Render

Plugins/Experimental/ChaosEditor/Source/FractureEditor/Private/FractureToolUV.cpp, строка 260 · function

```
void UFractureToolAutoUV::Render(const FSceneView * View,FViewport * Viewport,FPrimitiveDrawInterface * PDI)
```

AST · строки 260–262

```
261 Пустое тело функции.
```

<a id="sym-220073"></a>

## UFractureToolAutoUV::PostEditChangeChainProperty

Plugins/Experimental/ChaosEditor/Source/FractureEditor/Private/FractureToolUV.cpp, строка 264 · function

```
void UFractureToolAutoUV::PostEditChangeChainProperty(struct FPropertyChangedChainEvent & PropertyChangedEvent)
```

AST · строки 264–267

```
265 Пустое тело функции.
```

<a id="sym-220074"></a>

## UFractureToolAutoUV::GetFractureToolContexts

Plugins/Experimental/ChaosEditor/Source/FractureEditor/Private/FractureToolUV.cpp, строка 269 · function

```
TArray<FFractureToolContext> UFractureToolAutoUV::GetFractureToolContexts() const
```

AST · строки 269–310

```
271 Объявляет — TArray<FFractureToolContext> Contexts;
274 Объявляет — TSet<UGeometryCollectionComponent*> GeomCompSelection;
275 Вызывает GetSelectedGeometryCollectionComponents(GeomCompSelection)
277 Перебор — for (UGeometryCollectionComponent* GeometryCollectionComponent : GeomCompSelection)
279   Если (GeometryCollectionComponent->GetRestCollection())
282     Объявляет — FFractureToolContext FullSelection(GeometryCollectionComponent);
283     Вызывает FullSelection.ConvertSelectionToRigidNodes()
286     Объявляет — const TManagedArray<FTransform3f>& Transform = FullSelection.GetGeometryCollection()->Transform;
287     Объявляет — const TManagedArray<int32>& TransformToGeometryIndex = FullSelection.GetGeometryCollection()->TransformToGeometryIndex;
288     Объявляет — const TManagedArray<FBox>& BoundingBoxes = FullSelection.GetGeometryCollection()->BoundingBox;
290     Объявляет — TArray<FTransform> Transforms;
291     Вызывает GeometryCollectionAlgo::GlobalMatrices(Transform, FullSelection.GetGeometryCollection()->Parent, Transforms)
293     Объявляет — FBox Bounds(ForceInit);
294     Перебор — for (int32 BoneIndex : FullSelection.GetSelection())
296       Объявляет — int32 GeometryIndex = TransformToGeometryIndex[BoneIndex];
297       Если (GeometryIndex > INDEX_NONE)
299         Объявляет — FBox BoneBound = BoundingBoxes[GeometryIndex].TransformBy(Transforms[BoneIndex]);
300         Обновляет Bounds операцией += с BoneBound
303     Вызывает FullSelection.SetBounds(Bounds)
305     Вызывает Contexts.Add(FullSelection)
309 Возвращает Contexts
```

<a id="sym-220075"></a>

## UFractureToolAutoUV::SaveGeneratedTexture

Plugins/Experimental/ChaosEditor/Source/FractureEditor/Private/FractureToolUV.cpp, строка 313 · function

```
bool UFractureToolAutoUV::SaveGeneratedTexture(UE::Geometry::TImageBuilder<FVector4f> & ImageBuilder,FString ObjectBaseName,const UObject * RelativeToAsset,bool bPromptToSave,bool bAllowReplace)
```

AST · строки 313–430

```
315 Вызывает check(RelativeToAsset)
318 Объявляет — UPackage* AssetOuterPackage = CastChecked<UPackage>(RelativeToAsset->GetOuter());
319 Объявляет — FString AssetPackageName = AssetOuterPackage->GetName();
320 Объявляет — FString PackageFolderPath = FPackageName::GetLongPackagePath(AssetPackageName);
324 Если (bPromptToSave)
326   Объявляет — IContentBrowserSingleton& ContentBrowser = FModuleManager::LoadModuleChecked<FContentBrowserModule>("ContentBrowser").Get();
328   Объявляет — FString UseDefaultAssetName = ObjectBaseName;
329   Объявляет — FString CurrentPath = PackageFolderPath;
330   Если (!CurrentPath.IsEmpty() && !bAllowReplace)
332     Объявляет — FAssetToolsModule& AssetToolsModule = FModuleManager::LoadModuleChecked<FAssetToolsModule>("AssetTools");
333     Объявляет — FString UnusedPackageName;
334     Вызывает AssetToolsModule.Get().CreateUniqueAssetName(FPaths::Combine(PackageFolderPath, ObjectBaseName), TEXT(""), UnusedPackageName, UseDefaultAssetName)
337   Объявляет — FSaveAssetDialogConfig Config;
338   Записывает в Config.ExistingAssetPolicy значение ESaveAssetDialogExistingAssetPolicy::AllowButWarn
339   Записывает в Config.DefaultAssetName значение UseDefaultAssetName
340   Записывает в Config.DialogTitleOverride значение LOCTEXT("GenerateTexture2DAssetPathDialogWarning", "Choose Folder Path and Name for New Asset. Cancel to Discard New Asset.")
341   Записывает в Config.DefaultPath значение CurrentPath
342   Объявляет — FString SelectedPath = ContentBrowser.CreateModalSaveAssetDialog(Config);
344   Если (SelectedPath.IsEmpty() == false)
346     Записывает в PackageFolderPath значение FPaths::GetPath(SelectedPath)
347     Записывает в ObjectBaseName значение FPaths::GetBaseFilename(SelectedPath, true)
349   Иначе
351     Возвращает false
355 Объявляет — FString NewAssetPath = FPaths::Combine(PackageFolderPath, ObjectBaseName);
357 Объявляет — FTexture2DBuilder::ETextureType TextureType = FTexture2DBuilder::ETextureType::ColorLinear;
358 Если (AutoUVSettings->BakeTextureType == ETextureType::Normals)
360   Записывает в TextureType значение FTexture2DBuilder::ETextureType::NormalMap
363 Объявляет — UTexture2D* GeneratedTexture = nullptr;
364 Объявляет — bool bNeedsNewPackage = true;
365 Если (bAllowReplace)
368   Объявляет — bool bNewAssetExists = UEditorAssetLibrary::DoesAssetExist(NewAssetPath);
369   Если (bNewAssetExists)
371     Объявляет — UObject* OldObject = UEditorAssetLibrary::LoadAsset(NewAssetPath);
372     Если (UTexture2D* OldTexture = Cast<UTexture2D>(OldObject))
374       Объявляет — FTexture2DBuilder TextureBuilder;
375       Вызывает TextureBuilder.InitializeAndReplaceExistingTexture(OldTexture, TextureType, ImageBuilder.GetDimensions())
376       Вызывает TextureBuilder.Copy(ImageBuilder)
377       Вызывает TextureBuilder.Commit(false)
378       Записывает в GeneratedTexture значение TextureBuilder.GetTexture2D()
379       Вызывает FTexture2DBuilder::CopyPlatformDataToSourceData(GeneratedTexture, TextureType)
380       Записывает в bNeedsNewPackage значение false
382     Иначе
384       Объявляет — bool bDeleteOK = UEditorAssetLibrary::DeleteAsset(NewAssetPath);
385       Вызывает ensure(bDeleteOK)
389 Если (!GeneratedTexture)
391   Объявляет — FTexture2DBuilder TextureBuilder;
392   Вызывает TextureBuilder.Initialize(TextureType, ImageBuilder.GetDimensions())
393   Вызывает TextureBuilder.Copy(ImageBuilder)
394   Вызывает TextureBuilder.Commit(false)
395   Записывает в GeneratedTexture значение TextureBuilder.GetTexture2D()
396   Вызывает FTexture2DBuilder::CopyPlatformDataToSourceData(GeneratedTexture, TextureType)
398 Записывает в AutoUVSettings->Result значение GeneratedTexture
399 Вызывает check(GeneratedTexture)
400 Вызывает check(GeneratedTexture->Source.IsValid())
402 Если (bNeedsNewPackage)
404   Вызывает check(GeneratedTexture->GetOuter() == GetTransientPackage())
407   Объявляет — FString UniqueAssetName;
408   Объявляет — FString UniquePackageName;
410   Объявляет — FAssetToolsModule& AssetToolsModule = FModuleManager::LoadModuleChecked<FAssetToolsModule>("AssetTools");
411   Вызывает AssetToolsModule.Get().CreateUniqueAssetName(NewAssetPath, TEXT(""), UniquePackageName, UniqueAssetName)
413   Объявляет — UPackage* AssetPackage = CreatePackage(*UniquePackageName);
416   Вызывает GeneratedTexture->Rename(*UniqueAssetName, AssetPackage, REN_None)
419 Вызывает GeneratedTexture->ClearFlags(RF_Transient)
420 Вызывает GeneratedTexture->SetFlags(RF_Public | RF_Standalone | RF_Transactional)
422 Вызывает GeneratedTexture->Modify()
423 Вызывает GeneratedTexture->UpdateResource()
424 Вызывает GeneratedTexture->PostEditChange()
425 Вызывает GeneratedTexture->MarkPackageDirty()
427 Вызывает FAssetRegistryModule::AssetCreated(GeneratedTexture)
429 Возвращает true
```

<a id="sym-220076"></a>

## FLayoutUVOp::FLayoutUVOp

Plugins/Experimental/ChaosEditor/Source/FractureEditor/Private/FractureToolUV.cpp, строка 435 · function

```
FLayoutUVOp::FLayoutUVOp(const FGeometryCollection & SourceCollection)
```

AST · строки 435–436

```
435 Инициализирует — : FGeometryCollectionOperator(SourceCollection)
436 Пустое тело функции.
```

<a id="sym-220077"></a>

## FLayoutUVOp::~FLayoutUVOp

Plugins/Experimental/ChaosEditor/Source/FractureEditor/Private/FractureToolUV.cpp, строка 438 · prototype

```
FLayoutUVOp::~FLayoutUVOp()
```

Явное объявление · строки 438–438

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-220078"></a>

## FLayoutUVOp::CalculateResult

Plugins/Experimental/ChaosEditor/Source/FractureEditor/Private/FractureToolUV.cpp, строка 447 · function

```
void FLayoutUVOp::CalculateResult(FProgressCancel * Progress)
```

AST · строки 447–458

```
449 Объявляет — bool bLayoutSuccess = UE::PlanarCut::UVLayout(UVLayer, *CollectionCopy, OutputRes, GutterSize, TargetFaces, MaterialIDs, true, Progress);
453 Если (bLayoutSuccess)
455   Вызывает SetSuccessIndex()
456   Вызывает SetResult(MoveTemp(CollectionCopy))
```

<a id="sym-220079"></a>

## UFractureToolAutoUV::LayoutUVs

Plugins/Experimental/ChaosEditor/Source/FractureEditor/Private/FractureToolUV.cpp, строка 462 · function

```
void UFractureToolAutoUV::LayoutUVs()
```

AST · строки 462–479

```
464 Объявляет — TSet<UGeometryCollectionComponent*> GeomCompSelection;
465 Вызывает GetSelectedGeometryCollectionComponents(GeomCompSelection)
467 Объявляет — FScopedTransaction Transaction(LOCTEXT("LayoutUVs", "Layout UVs"), !GeomCompSelection.IsEmpty());
468 Перебор — for (UGeometryCollectionComponent* GeometryCollectionComponent : GeomCompSelection)
470   Если (GeometryCollectionComponent->GetRestCollection())
472     Объявляет — FGeometryCollectionEdit Edit(GeometryCollectionComponent, GeometryCollection::EEditUpdate::None);
473     Вызывает Edit.GetRestCollection()->Modify()
474     Вызывает LayoutUVsForComponent(GeometryCollectionComponent)
476     Вызывает Edit.GetRestCollection()->RebuildRenderData()
```

<a id="sym-220080"></a>

## UFractureToolAutoUV::LayoutUVsForComponent

Plugins/Experimental/ChaosEditor/Source/FractureEditor/Private/FractureToolUV.cpp, строка 482 · function

```
bool UFractureToolAutoUV::LayoutUVsForComponent(UGeometryCollectionComponent * Component)
```

AST · строки 482–499

```
484 Объявляет — FGeometryCollection& Collection = *Component->GetRestCollection()->GetGeometryCollection();
486 Объявляет — TUniquePtr<FLayoutUVOp> LayoutOp = MakeUnique<FLayoutUVOp>(Collection);
487 Записывает в LayoutOp->OutputRes значение (int32)AutoUVSettings->Resolution
488 Объявляет — TArray<int32> EmptyMaterialIDs;
489 Записывает в LayoutOp->MaterialIDs значение !TargetsMaterialIDs(AutoUVSettings->TargetFaces) ? EmptyMaterialIDs : AutoUVSettings->MaterialIDs
491 Записывает в LayoutOp->OutputRes значение (int32)AutoUVSettings->Resolution
492 Записывает в LayoutOp->UVLayer значение AutoUVSettings->GetSelectedChannelIndex()
493 Записывает в LayoutOp->GutterSize значение AutoUVSettings->GutterSize
494 Записывает в LayoutOp->TargetFaces значение ConvertTargetFacesEnum(AutoUVSettings->TargetFaces)
496 Объявляет — int Result = RunCancellableGeometryCollectionOp<FLayoutUVOp>(Collection, MoveTemp(LayoutOp), LOCTEXT("ComputingUVLayoutMessage", "Computing UV Layout"));
498 Возвращает Result != -1
```

<a id="sym-220081"></a>

## FBakeTextureOp::FBakeTextureOp

Plugins/Experimental/ChaosEditor/Source/FractureEditor/Private/FractureToolUV.cpp, строка 505 · function

```
FBakeTextureOp::FBakeTextureOp(const FGeometryCollection & SourceCollection)
```

AST · строки 505–506

```
505 Инициализирует — : TGeometryCollectionOperator<UE::Geometry::TImageBuilder<FVector4f>>(SourceCollection)
506 Пустое тело функции.
```

<a id="sym-220082"></a>

## FBakeTextureOp::~FBakeTextureOp

Plugins/Experimental/ChaosEditor/Source/FractureEditor/Private/FractureToolUV.cpp, строка 508 · prototype

```
FBakeTextureOp::~FBakeTextureOp()
```

Явное объявление · строки 508–508

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-220083"></a>

## FBakeTextureOp::CalculateResult

Plugins/Experimental/ChaosEditor/Source/FractureEditor/Private/FractureToolUV.cpp, строка 519 · function

```
void FBakeTextureOp::CalculateResult(FProgressCancel * Progress)
```

AST · строки 519–532

```
521 Объявляет — bool bBakeSuccess = UE::PlanarCut::TextureSpecifiedFaces( UVLayer, *CollectionCopy, GutterSize, Attributes, AttribSettings, *ImageBuilder, TargetFaces, MaterialIDs, Progress);
525 Если (!bBakeSuccess || (Progress && Progress->Cancelled()))
527   Завершает вызов без значения
530 Вызывает SetResult(MoveTemp(ImageBuilder))
531 Вызывает SetSuccessIndex()
```

<a id="sym-220084"></a>

## UFractureToolAutoUV::BakeTexture

Plugins/Experimental/ChaosEditor/Source/FractureEditor/Private/FractureToolUV.cpp, строка 536 · function

```
void UFractureToolAutoUV::BakeTexture()
```

AST · строки 536–549

```
538 Объявляет — TSet<UGeometryCollectionComponent*> GeomCompSelection;
539 Вызывает GetSelectedGeometryCollectionComponents(GeomCompSelection)
541 Объявляет — FScopedTransaction Transaction(LOCTEXT("BakeTexture", "Bake Texture"), !GeomCompSelection.IsEmpty());
542 Перебор — for (UGeometryCollectionComponent* GeometryCollectionComponent : GeomCompSelection)
544   Если (GeometryCollectionComponent->GetRestCollection())
546     Вызывает BakeTextureForComponent(GeometryCollectionComponent)
```

<a id="sym-220085"></a>

## UFractureToolAutoUV::BakeTextureForComponent

Plugins/Experimental/ChaosEditor/Source/FractureEditor/Private/FractureToolUV.cpp, строка 551 · function

```
void UFractureToolAutoUV::BakeTextureForComponent(UGeometryCollectionComponent * Component)
```

AST · строки 551–637

```
553 Операция — using FImageType = UE::Geometry::TImageBuilder<FVector4f>;
555 Объявляет — FGeometryCollection& Collection = *Component->GetRestCollection()->GetGeometryCollection();
557 Объявляет — TUniquePtr<FBakeTextureOp> BakeOp = MakeUnique<FBakeTextureOp>(Collection);
558 Объявляет — TArray<int32> EmptyMaterialIDs;
559 Записывает в BakeOp->MaterialIDs значение !TargetsMaterialIDs(AutoUVSettings->TargetFaces) ? EmptyMaterialIDs : AutoUVSettings->MaterialIDs
561 Объявляет — int32 OutputRes = (int32)AutoUVSettings->Resolution;
562 Записывает в BakeOp->UVLayer значение AutoUVSettings->GetSelectedChannelIndex()
563 Записывает в BakeOp->GutterSize значение AutoUVSettings->GutterSize + (AutoUVSettings->bFullyPadGutterOnBake ? OutputRes : AutoUVSettings->GutterPaddingOnBake)
564 Записывает в BakeOp->TargetFaces значение ConvertTargetFacesEnum(AutoUVSettings->TargetFaces)
566 Объявляет — FImageDimensions Dimensions(OutputRes, OutputRes);
567 Записывает в BakeOp->ImageBuilder значение MakeUnique<FImageType>()
568 Вызывает BakeOp->ImageBuilder->SetDimensions(Dimensions)
569 Вызывает BakeOp->ImageBuilder->Clear(FVector4f(0, 0, 0, 0))
571 Операция — typedef UE::PlanarCut::EBakeAttributes EBakeAttributes;
574 Если (AutoUVSettings->BakeTextureType == ETextureType::ThicknessAndSurfaceAttributes)
576   Записывает в BakeOp->Attributes значение FIndex4i( AutoUVSettings->bDistToOuter ? (int32)EBakeAttributes::DistanceToExternal : 0, AutoUVSettings->bAmbientOcclusion ? (int32)EBakeAttributes::AmbientOcclusion : 0, AutoUVSettings->bSmoothedCurvature ? (int32)EBakeAttributes::Curvature : 0, 0 )
583 Иначе
583   Если (AutoUVSettings->BakeTextureType == ETextureType::SpatialGradients)
585     Записывает в BakeOp->Attributes значение FIndex4i( (int32)EBakeAttributes::PositionX, (int32)EBakeAttributes::PositionY, (int32)EBakeAttributes::PositionZ, 0 )
592   Иначе
594     Записывает в BakeOp->Attributes значение FIndex4i( (int32)EBakeAttributes::NormalX, (int32)EBakeAttributes::NormalY, (int32)EBakeAttributes::NormalZ, 0 )
601 Записывает в BakeOp->AttribSettings.ToExternal_MaxDistance значение AutoUVSettings->MaxDistance
602 Записывает в BakeOp->AttribSettings.AO_Rays значение AutoUVSettings->OcclusionRays
603 Записывает в BakeOp->AttribSettings.AO_BlurRadius значение AutoUVSettings->OcclusionBlurRadius
604 Записывает в BakeOp->AttribSettings.Curvature_BlurRadius значение AutoUVSettings->CurvatureBlurRadius
605 Записывает в BakeOp->AttribSettings.Curvature_SmoothingSteps значение AutoUVSettings->SmoothingIterations
606 Записывает в BakeOp->AttribSettings.Curvature_VoxelRes значение AutoUVSettings->VoxelResolution
607 Записывает в BakeOp->AttribSettings.Curvature_ThicknessFactor значение AutoUVSettings->ThicknessFactor
608 Записывает в BakeOp->AttribSettings.Curvature_MaxValue значение AutoUVSettings->MaxCurvature
609 Записывает в BakeOp->AttribSettings.ClearGutterChannel значение AutoUVSettings->bClearGutterAlpha ? 3 : INDEX_NONE
611 Объявляет — FImageType ImageResult;
612 Объявляет — int Result = RunCancellableGeometryCollectionOpGeneric<FBakeTextureOp, FImageType>( ImageResult, [](FImageType& ToUpdate, FImageType& Result) { ToUpdate = MoveTemp(Result); }, MoveTemp(BakeOp), LOCTEXT("ComputingBakeTextureMessage", "Baking Textures"));
618 Если (Result == -1)
621   Завершает вызов без значения
625 Объявляет — FString BaseName = Component->GetRestCollection()->GetName();
626 Объявляет — FString Suffix = "_AutoUV";
627 Если (AutoUVSettings->BakeTextureType == ETextureType::SpatialGradients)
629   Записывает в Suffix значение "_AutoUV_Spatial"
631 Иначе
631   Если (AutoUVSettings->BakeTextureType == ETextureType::Normals)
633     Записывает в Suffix значение "_AutoUV_Normals"
635 Записывает в Suffix значение FPaths::MakeValidFileName(Suffix)
636 Вызывает SaveGeneratedTexture(ImageResult, FString::Printf(TEXT("%s%s"), *BaseName, *Suffix), Component->GetRestCollection(), AutoUVSettings->bPromptToSave, AutoUVSettings->bReplaceExisting)
```

<a id="sym-220086"></a>

## UFractureToolAutoUV::BakeTextureForComponent::__anon77a545290202

Plugins/Experimental/ChaosEditor/Source/FractureEditor/Private/FractureToolUV.cpp, строка 614 · function

```
UFractureToolAutoUV::BakeTextureForComponent::__anon77a545290202(FImageType& ToUpdate, FImageType& Result)
```

Лямбда AST · строки 614–616

```
613 Захват лямбды — []
615 Записывает в ToUpdate значение MoveTemp(Result)
```

<a id="sym-220087"></a>

## UFractureToolAutoUV::ExecuteFracture

Plugins/Experimental/ChaosEditor/Source/FractureEditor/Private/FractureToolUV.cpp, строка 641 · function

```
int32 UFractureToolAutoUV::ExecuteFracture(const FFractureToolContext & FractureContext)
```

AST · строки 641–661

```
643 Если (FractureContext.GetGeometryCollection().IsValid())
645   Объявляет — bool bDoUVLayout = true;
647   Объявляет — UGeometryCollectionComponent* Component = FractureContext.GetGeometryCollectionComponent();
649   Если (bDoUVLayout)
651     Если (!LayoutUVsForComponent(Component))
653       Возвращает INDEX_NONE
657   Вызывает BakeTextureForComponent(Component)
660 Возвращает INDEX_NONE
```

<a id="sym-220088"></a>

## UFractureAutoUVSettings::UFractureAutoUVSettings

Plugins/Experimental/ChaosEditor/Source/FractureEditor/Private/FractureToolUV.h, строка 63 · function

```
UFractureAutoUVSettings::UFractureAutoUVSettings(const FObjectInitializer & ObjInit)
```

AST · строки 63–67

```
64 Инициализирует — : Super(ObjInit)
66 Вызывает SetNumUVChannels(1)
```

<a id="sym-220089"></a>

## UFractureAutoUVSettings::GetUVChannelNamesFunc

Plugins/Experimental/ChaosEditor/Source/FractureEditor/Private/FractureToolUV.h, строка 74 · function

```
const TArray<FString> & UFractureAutoUVSettings::GetUVChannelNamesFunc()
```

Границы Ctags · строки 74–77

```
76 Возвращает UVChannelNamesList
```

<a id="sym-220090"></a>

## UFractureAutoUVSettings::SetNumUVChannels

Plugins/Experimental/ChaosEditor/Source/FractureEditor/Private/FractureToolUV.h, строка 82 · prototype

```
void UFractureAutoUVSettings::SetNumUVChannels(int32 NumUVChannels)
```

[Разбор связанной реализации](symbols-0221.md#sym-220054)

<a id="sym-220091"></a>

## UFractureAutoUVSettings::GetSelectedChannelIndex

Plugins/Experimental/ChaosEditor/Source/FractureEditor/Private/FractureToolUV.h, строка 83 · prototype

```
int32 UFractureAutoUVSettings::GetSelectedChannelIndex(bool bForceToZeroOnFailure=true)
```

[Разбор связанной реализации](symbols-0221.md#sym-220055)

<a id="sym-220092"></a>

## UFractureAutoUVSettings::AddUVChannel

Plugins/Experimental/ChaosEditor/Source/FractureEditor/Private/FractureToolUV.h, строка 87 · function

```
void UFractureAutoUVSettings::AddUVChannel()
```

Передаёт управление ChangeNumUVChannels с аргументами 1. Сам вызов записан как отдельная инструкция.

AST · строки 87–90

```
89 Вызывает ChangeNumUVChannels(1)
```

<a id="sym-220093"></a>

## UFractureAutoUVSettings::DeleteUVChannel

Plugins/Experimental/ChaosEditor/Source/FractureEditor/Private/FractureToolUV.h, строка 94 · function

```
void UFractureAutoUVSettings::DeleteUVChannel()
```

Передаёт управление ChangeNumUVChannels с аргументами -1. Сам вызов записан как отдельная инструкция.

AST · строки 94–97

```
96 Вызывает ChangeNumUVChannels(-1)
```

<a id="sym-220094"></a>

## UFractureAutoUVSettings::ChangeNumUVChannels

Plugins/Experimental/ChaosEditor/Source/FractureEditor/Private/FractureToolUV.h, строка 99 · prototype

```
void UFractureAutoUVSettings::ChangeNumUVChannels(int32 Delta)
```

[Разбор связанной реализации](symbols-0221.md#sym-220056)

<a id="sym-220095"></a>

## UFractureAutoUVSettings::LayoutUVs

Plugins/Experimental/ChaosEditor/Source/FractureEditor/Private/FractureToolUV.h, строка 103 · prototype

```
void UFractureAutoUVSettings::LayoutUVs()
```

[Разбор связанной реализации](symbols-0221.md#sym-220059)

Комментарий исходника

```
Immediately layout and update the UVs of the selected Geometry Collection, for faces with the Target Material IDs
```

<a id="sym-220096"></a>

## UFractureAutoUVSettings::BakeTexture

Plugins/Experimental/ChaosEditor/Source/FractureEditor/Private/FractureToolUV.h, строка 107 · prototype

```
void UFractureAutoUVSettings::BakeTexture()
```

[Разбор связанной реализации](symbols-0221.md#sym-220060)

Комментарий исходника

```
Bake a new texture with the chosen attributes, aligned to the current UV layout
```

<a id="sym-220097"></a>

## UFractureAutoUVSettings::DisableBoneColors

Plugins/Experimental/ChaosEditor/Source/FractureEditor/Private/FractureToolUV.h, строка 111 · prototype

```
void UFractureAutoUVSettings::DisableBoneColors()
```

[Разбор связанной реализации](symbols-0221.md#sym-220057)

Комментарий исходника

```
Disable "Show Bone Colors" on the selected Geometry Collection Components, so textures are visible. This setting can also be toggled directly on the Component itself
```

<a id="sym-220098"></a>

## UFractureAutoUVSettings::BoxProjectUVs

Plugins/Experimental/ChaosEditor/Source/FractureEditor/Private/FractureToolUV.h, строка 135 · prototype

```
void UFractureAutoUVSettings::BoxProjectUVs()
```

[Разбор связанной реализации](symbols-0221.md#sym-220058)

Комментарий исходника

```
Immediately perform a box projection to update the internal UVs of the selected Geometry Collection
```

<a id="sym-220099"></a>

## UFractureToolAutoUV::UFractureToolAutoUV

Plugins/Experimental/ChaosEditor/Source/FractureEditor/Private/FractureToolUV.h, строка 238 · prototype

```
UFractureToolAutoUV::UFractureToolAutoUV(const FObjectInitializer & ObjInit)
```

[Разбор связанной реализации](symbols-0221.md#sym-220061)

<a id="sym-220100"></a>

## UFractureToolAutoUV::GetDisplayText

Plugins/Experimental/ChaosEditor/Source/FractureEditor/Private/FractureToolUV.h, строка 245 · prototype

```
FText UFractureToolAutoUV::GetDisplayText() const
```

[Разбор связанной реализации](symbols-0221.md#sym-220063)

Комментарий исходника

```
This is the Text that will appear on the tool button to execute the tool *
```

<a id="sym-220101"></a>

## UFractureToolAutoUV::GetTooltipText

Plugins/Experimental/ChaosEditor/Source/FractureEditor/Private/FractureToolUV.h, строка 246 · prototype

```
FText UFractureToolAutoUV::GetTooltipText() const
```

[Разбор связанной реализации](symbols-0221.md#sym-220064)

<a id="sym-220102"></a>

## UFractureToolAutoUV::GetApplyText

Plugins/Experimental/ChaosEditor/Source/FractureEditor/Private/FractureToolUV.h, строка 248 · function

```
FText UFractureToolAutoUV::GetApplyText() const
```

AST · строки 248–248

```
248 Возвращает FText(NSLOCTEXT("AutoUV", "ExecuteAutoUV", "Layout & Bake"))
```

<a id="sym-220103"></a>

## UFractureToolAutoUV::GetToolIcon

Plugins/Experimental/ChaosEditor/Source/FractureEditor/Private/FractureToolUV.h, строка 249 · prototype

```
FSlateIcon UFractureToolAutoUV::GetToolIcon() const
```

[Разбор связанной реализации](symbols-0221.md#sym-220065)

<a id="sym-220104"></a>

## UFractureToolAutoUV::RegisterUICommand

Plugins/Experimental/ChaosEditor/Source/FractureEditor/Private/FractureToolUV.h, строка 250 · prototype

```
void UFractureToolAutoUV::RegisterUICommand(FFractureEditorCommands * BindingContext)
```

[Разбор связанной реализации](symbols-0221.md#sym-220066)

<a id="sym-220105"></a>

## UFractureToolAutoUV::GetSettingsObjects

Plugins/Experimental/ChaosEditor/Source/FractureEditor/Private/FractureToolUV.h, строка 251 · prototype

```
TArray<UObject * > UFractureToolAutoUV::GetSettingsObjects() const
```

[Разбор связанной реализации](symbols-0221.md#sym-220067)

<a id="sym-220106"></a>

## UFractureToolAutoUV::FractureContextChanged

Plugins/Experimental/ChaosEditor/Source/FractureEditor/Private/FractureToolUV.h, строка 252 · prototype

```
void UFractureToolAutoUV::FractureContextChanged()
```

[Разбор связанной реализации](symbols-0221.md#sym-220068)

<a id="sym-220107"></a>

## UFractureToolAutoUV::Render

Plugins/Experimental/ChaosEditor/Source/FractureEditor/Private/FractureToolUV.h, строка 253 · prototype

```
void UFractureToolAutoUV::Render(const FSceneView * View,FViewport * Viewport,FPrimitiveDrawInterface * PDI)
```

[Разбор связанной реализации](symbols-0221.md#sym-220072)

<a id="sym-220108"></a>

## UFractureToolAutoUV::ExecuteFracture

Plugins/Experimental/ChaosEditor/Source/FractureEditor/Private/FractureToolUV.h, строка 255 · prototype

```
int32 UFractureToolAutoUV::ExecuteFracture(const FFractureToolContext & FractureContext)
```

[Разбор связанной реализации](symbols-0221.md#sym-220087)

Комментарий исходника

```
Executes function that generates new geometry. Returns the first new geometry index.
```

<a id="sym-220109"></a>

## UFractureToolAutoUV::CanExecute

Plugins/Experimental/ChaosEditor/Source/FractureEditor/Private/FractureToolUV.h, строка 256 · prototype

```
bool UFractureToolAutoUV::CanExecute() const
```

[Разбор связанной реализации](symbols-0221.md#sym-220062)

<a id="sym-220110"></a>

## UFractureToolAutoUV::ExecuteUpdatesShape

Plugins/Experimental/ChaosEditor/Source/FractureEditor/Private/FractureToolUV.h, строка 257 · function

```
bool UFractureToolAutoUV::ExecuteUpdatesShape() const
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 257–260

```
259 Возвращает false
```

<a id="sym-220111"></a>

## UFractureToolAutoUV::PostEditChangeChainProperty

Plugins/Experimental/ChaosEditor/Source/FractureEditor/Private/FractureToolUV.h, строка 261 · prototype

```
void UFractureToolAutoUV::PostEditChangeChainProperty(struct FPropertyChangedChainEvent & PropertyChangedEvent)
```

[Разбор связанной реализации](symbols-0221.md#sym-220073)

<a id="sym-220112"></a>

## UFractureToolAutoUV::GetUICommandInfo

Plugins/Experimental/ChaosEditor/Source/FractureEditor/Private/FractureToolUV.h, строка 264 · prototype

```
const TSharedPtr<FUICommandInfo> & UFractureToolAutoUV::GetUICommandInfo() const
```

Комментарий исходника

```
Gets the UI command info for this command
```

<a id="sym-220113"></a>

## UFractureToolAutoUV::GetFractureToolContexts

Plugins/Experimental/ChaosEditor/Source/FractureEditor/Private/FractureToolUV.h, строка 266 · prototype

```
TArray<FFractureToolContext> UFractureToolAutoUV::GetFractureToolContexts() const
```

[Разбор связанной реализации](symbols-0221.md#sym-220074)

<a id="sym-220114"></a>

## UFractureToolAutoUV::UpdateUVChannels

Plugins/Experimental/ChaosEditor/Source/FractureEditor/Private/FractureToolUV.h, строка 269 · prototype

```
void UFractureToolAutoUV::UpdateUVChannels(int32 TargetNumUVChannels)
```

[Разбор связанной реализации](symbols-0221.md#sym-220069)

Комментарий исходника

```
Update number of UV channels for selected geometry collections
```

<a id="sym-220115"></a>

## UFractureToolAutoUV::BoxProjectUVs

Plugins/Experimental/ChaosEditor/Source/FractureEditor/Private/FractureToolUV.h, строка 272 · prototype

```
void UFractureToolAutoUV::BoxProjectUVs()
```

[Разбор связанной реализации](symbols-0221.md#sym-220071)

Комментарий исходника

```
Create new UV islands via box projection for the selected geometry collections
```

<a id="sym-220116"></a>

## UFractureToolAutoUV::DisableBoneColors

Plugins/Experimental/ChaosEditor/Source/FractureEditor/Private/FractureToolUV.h, строка 274 · prototype

```
void UFractureToolAutoUV::DisableBoneColors()
```

[Разбор связанной реализации](symbols-0221.md#sym-220070)

<a id="sym-220117"></a>

## UFractureToolAutoUV::LayoutUVs

Plugins/Experimental/ChaosEditor/Source/FractureEditor/Private/FractureToolUV.h, строка 276 · prototype

```
void UFractureToolAutoUV::LayoutUVs()
```

[Разбор связанной реализации](symbols-0221.md#sym-220079)

<a id="sym-220118"></a>

## UFractureToolAutoUV::BakeTexture

Plugins/Experimental/ChaosEditor/Source/FractureEditor/Private/FractureToolUV.h, строка 277 · prototype

```
void UFractureToolAutoUV::BakeTexture()
```

[Разбор связанной реализации](symbols-0221.md#sym-220084)

<a id="sym-220119"></a>

## UFractureToolAutoUV::SaveGeneratedTexture

Plugins/Experimental/ChaosEditor/Source/FractureEditor/Private/FractureToolUV.h, строка 284 · prototype

```
bool UFractureToolAutoUV::SaveGeneratedTexture(UE::Geometry::TImageBuilder<FVector4f> & ImageBuilder,FString ObjectBaseName,const UObject * RelativeToAsset,bool bPromptToSave,bool bAllowReplace)
```

[Разбор связанной реализации](symbols-0221.md#sym-220075)

<a id="sym-220120"></a>

## UFractureToolAutoUV::LayoutUVsForComponent

Plugins/Experimental/ChaosEditor/Source/FractureEditor/Private/FractureToolUV.h, строка 286 · prototype

```
bool UFractureToolAutoUV::LayoutUVsForComponent(UGeometryCollectionComponent * Component)
```

[Разбор связанной реализации](symbols-0221.md#sym-220080)

<a id="sym-220121"></a>

## UFractureToolAutoUV::BakeTextureForComponent

Plugins/Experimental/ChaosEditor/Source/FractureEditor/Private/FractureToolUV.h, строка 287 · prototype

```
void UFractureToolAutoUV::BakeTextureForComponent(UGeometryCollectionComponent * Component)
```

[Разбор связанной реализации](symbols-0221.md#sym-220085)

<a id="sym-220122"></a>

## UFractureToolUniform::UFractureToolUniform

Plugins/Experimental/ChaosEditor/Source/FractureEditor/Private/FractureToolUniform.cpp, строка 14 · function

```
UFractureToolUniform::UFractureToolUniform(const FObjectInitializer & ObjInit)
```

AST · строки 14–19

```
15 Инициализирует — : Super(ObjInit)
17 Записывает в UniformSettings значение NewObject<UFractureUniformSettings>(GetTransientPackage(), UFractureUniformSettings::StaticClass())
18 Записывает в UniformSettings->OwnerTool значение this
```

<a id="sym-220123"></a>

## UFractureToolUniform::GetDisplayText

Plugins/Experimental/ChaosEditor/Source/FractureEditor/Private/FractureToolUniform.cpp, строка 21 · function

```
FText UFractureToolUniform::GetDisplayText() const
```

AST · строки 21–24

```
23 Возвращает FText(NSLOCTEXT("Fracture", "FractureToolUniform", "Uniform Voronoi Fracture"))
```

<a id="sym-220124"></a>

## UFractureToolUniform::GetTooltipText

Plugins/Experimental/ChaosEditor/Source/FractureEditor/Private/FractureToolUniform.cpp, строка 26 · function

```
FText UFractureToolUniform::GetTooltipText() const
```

AST · строки 26–29

```
28 Возвращает FText(NSLOCTEXT("Fracture", "FractureToolUniformTooltip", "Uniform Fracture will create pieces of approximately the same volume.  Specify minimum and maximum number of sites.  Using the same Random Seed will produce the same fracture."))
```

<a id="sym-220125"></a>

## UFractureToolUniform::GetToolIcon

Plugins/Experimental/ChaosEditor/Source/FractureEditor/Private/FractureToolUniform.cpp, строка 31 · function

```
FSlateIcon UFractureToolUniform::GetToolIcon() const
```

Возвращает результат FSlateIcon с аргументами "FractureEditorStyle", "FractureEditor.Uniform". Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 31–34

```
33 Возвращает FSlateIcon("FractureEditorStyle", "FractureEditor.Uniform")
```

<a id="sym-220126"></a>

## UFractureToolUniform::RegisterUICommand

Plugins/Experimental/ChaosEditor/Source/FractureEditor/Private/FractureToolUniform.cpp, строка 36 · function

```
void UFractureToolUniform::RegisterUICommand(FFractureEditorCommands * BindingContext)
```

AST · строки 36–40

```
38 Вызывает UI_COMMAND_EXT( BindingContext, UICommandInfo, "Uniform", "Uniform", "Fracture using a Voronoi diagram with a uniform random pattern, creating fracture pieces of similar volume across the shape.", EUserInterfaceActionType::ToggleButton, FInputChord() )
39 Записывает в BindingContext->Uniform значение UICommandInfo
```

<a id="sym-220127"></a>

## UFractureToolUniform::GetSettingsObjects

Plugins/Experimental/ChaosEditor/Source/FractureEditor/Private/FractureToolUniform.cpp, строка 42 · function

```
TArray<UObject * > UFractureToolUniform::GetSettingsObjects() const
```

AST · строки 42–49

```
44 Объявляет — TArray<UObject*> AllSettings;
45 Вызывает AllSettings.Add(UniformSettings)
46 Вызывает AllSettings.Add(CutterSettings)
47 Вызывает AllSettings.Add(CollisionSettings)
48 Возвращает AllSettings
```

<a id="sym-220128"></a>

## UFractureToolUniform::GenerateVoronoiSites

Plugins/Experimental/ChaosEditor/Source/FractureEditor/Private/FractureToolUniform.cpp, строка 51 · function

```
void UFractureToolUniform::GenerateVoronoiSites(const FFractureToolContext & Context,TArray<FVector> & Sites)
```

AST · строки 51–65

```
53 Объявляет — FRandomStream RandStream(Context.GetSeed());
55 Объявляет — FBox Bounds = Context.GetWorldBounds();
56 Объявляет — const FVector Extent(Bounds.Max - Bounds.Min);
58 Объявляет — const int32 SiteCount = RandStream.RandRange(UniformSettings->NumberVoronoiSitesMin, UniformSettings->NumberVoronoiSitesMax);
60 Вызывает Sites.Reserve(Sites.Num() + SiteCount)
61 Цикл — for (int32 ii = 0; ii < SiteCount; ++ii)
63   Вызывает Sites.Emplace(Bounds.Min + FVector(RandStream.FRand(), RandStream.FRand(), RandStream.FRand()) * Extent )
```

<a id="sym-220129"></a>

## UFractureUniformSettings::UFractureUniformSettings

Plugins/Experimental/ChaosEditor/Source/FractureEditor/Private/FractureToolUniform.h, строка 17 · function

```
UFractureUniformSettings::UFractureUniformSettings(const FObjectInitializer & ObjInit)
```

AST · строки 17–21

```
18 Инициализирует — : Super(ObjInit) , NumberVoronoiSitesMin(20) , NumberVoronoiSitesMax(20)
21 Пустое тело функции.
```

<a id="sym-220130"></a>

## UFractureToolUniform::UFractureToolUniform

Plugins/Experimental/ChaosEditor/Source/FractureEditor/Private/FractureToolUniform.h, строка 40 · prototype

```
UFractureToolUniform::UFractureToolUniform(const FObjectInitializer & ObjInit)
```

[Разбор связанной реализации](symbols-0221.md#sym-220122)

<a id="sym-220131"></a>

## UFractureToolUniform::GetDisplayText

Plugins/Experimental/ChaosEditor/Source/FractureEditor/Private/FractureToolUniform.h, строка 43 · prototype

```
FText UFractureToolUniform::GetDisplayText() const
```

[Разбор связанной реализации](symbols-0221.md#sym-220123)

Комментарий исходника

```
UFractureTool Interface
```

<a id="sym-220132"></a>

## UFractureToolUniform::GetTooltipText

Plugins/Experimental/ChaosEditor/Source/FractureEditor/Private/FractureToolUniform.h, строка 44 · prototype

```
FText UFractureToolUniform::GetTooltipText() const
```

[Разбор связанной реализации](symbols-0221.md#sym-220124)

<a id="sym-220133"></a>

## UFractureToolUniform::GetToolIcon

Plugins/Experimental/ChaosEditor/Source/FractureEditor/Private/FractureToolUniform.h, строка 45 · prototype

```
FSlateIcon UFractureToolUniform::GetToolIcon() const
```

[Разбор связанной реализации](symbols-0221.md#sym-220125)

<a id="sym-220134"></a>

## UFractureToolUniform::GetSettingsObjects

Plugins/Experimental/ChaosEditor/Source/FractureEditor/Private/FractureToolUniform.h, строка 46 · prototype

```
TArray<UObject * > UFractureToolUniform::GetSettingsObjects() const
```

[Разбор связанной реализации](symbols-0221.md#sym-220127)

<a id="sym-220135"></a>

## UFractureToolUniform::RegisterUICommand

Plugins/Experimental/ChaosEditor/Source/FractureEditor/Private/FractureToolUniform.h, строка 47 · prototype

```
void UFractureToolUniform::RegisterUICommand(FFractureEditorCommands * BindingContext)
```

[Разбор связанной реализации](symbols-0221.md#sym-220126)

<a id="sym-220136"></a>

## UFractureToolUniform::GenerateVoronoiSites

Plugins/Experimental/ChaosEditor/Source/FractureEditor/Private/FractureToolUniform.h, строка 55 · prototype

```
void UFractureToolUniform::GenerateVoronoiSites(const FFractureToolContext & Context,TArray<FVector> & Sites)
```

[Разбор связанной реализации](symbols-0221.md#sym-220128)

<a id="sym-220137"></a>

## FGeometryCollectionBoneDragDrop::ValidateDrop

Plugins/Experimental/ChaosEditor/Source/FractureEditor/Private/GeometryCollectionOutlinerDragDrop.cpp, строка 11 · function

```
bool FGeometryCollectionBoneDragDrop::ValidateDrop(const FGeometryCollection * OtherGeometryCollection,int32 OtherBone,FText & MessageText)
```

AST · строки 11–83

```
13 Если (!OtherGeometryCollection)
15   Возвращает false
19 Если (OtherGeometryCollection != GeometryCollection.Get())
21   Записывает в MessageText значение NSLOCTEXT("GeometryCollectionOutliner", "ComponentTransfer_GeometryCollectionOutliner", "Bones must remain within original component.")
22   Возвращает false
25 Если (BonePayload.Contains(OtherBone))
27   Записывает в MessageText значение NSLOCTEXT("GeometryCollectionOutliner", "Self_GeometryCollectionOutliner", "Cannot parent to self.")
28   Возвращает false
31 Объявляет — const TManagedArray<int32>& ExemplarIndex = OtherGeometryCollection->ExemplarIndex;
32 Объявляет — const TManagedArray<int32>& SimulationType = OtherGeometryCollection->SimulationType;
33 Если (OtherGeometryCollection->IsClustered(OtherBone))
35   Если (ContainsInstance())
37     Записывает в MessageText значение NSLOCTEXT("GeometryCollectionOutliner", "Instances_GeometryCollectionOutliner", "Cannot parent instanced embedded geometry directly to cluster.")
39     Возвращает false
42   Если (ContainsEmbedded())
44     Записывает в MessageText значение NSLOCTEXT("GeometryCollectionOutliner", "EmbeddedToCluster_GeometryCollectionOutliner", "Embedded geometry will convert to rigids when parented to cluster.")
46     Возвращает true
49   Возвращает true
51 Иначе
51   Если (OtherGeometryCollection->IsRigid(OtherBone))
53     Если (ContainsCluster())
55       Записывает в MessageText значение NSLOCTEXT("GeometryCollectionOutliner", "ClusterToRigid_GeometryCollectionOutliner", "Cannot parent cluster to rigid.")
57       Возвращает false
60     Если (ContainsRigid())
62       Записывает в MessageText значение NSLOCTEXT("GeometryCollectionOutliner", "RigidToRigid_GeometryCollectionOutliner", "Rigids will convert to embedded geometry when parented to rigid.")
64       Возвращает true
67     Возвращает true
69   Иначе
69     Если (SimulationType[OtherBone] == FGeometryCollection::ESimulationTypes::FST_None)
71       Если (ContainsCluster() || ContainsRigid())
73         Записывает в MessageText значение NSLOCTEXT("GeometryCollectionOutliner", "ToEmbedded_GeometryCollectionOutliner", "Cannot parent to embedded geometry.")
75         Возвращает false
78       Возвращает true
82 Возвращает false
```

<a id="sym-220138"></a>

## FGeometryCollectionBoneDragDrop::ReparentBones

Plugins/Experimental/ChaosEditor/Source/FractureEditor/Private/GeometryCollectionOutlinerDragDrop.cpp, строка 85 · function

```
bool FGeometryCollectionBoneDragDrop::ReparentBones(const FGeometryCollection * OtherGeometryCollection,int32 OtherBone)
```

AST · строки 85–124

```
87 Объявляет — FText HoverText;
88 Объявляет — bool bValid = ValidateDrop(OtherGeometryCollection, OtherBone, HoverText);
89 Если (bValid)
91   Объявляет — FScopedTransaction Transaction(LOCTEXT("ReparentBones", "Reparent Bones"));
94   Если (GeometryCollection->IsRigid(OtherBone))
96     Объявляет — TManagedArray<int32>& SimulationType = GeometryCollection->SimulationType;
97     Перебор — for (int32 Bone : BonePayload)
99       Если (GeometryCollection->IsRigid(Bone))
101         Записывает в SimulationType[Bone] значение FGeometryCollection::ESimulationTypes::FST_None
106   Иначе
106     Если (GeometryCollection->IsClustered(OtherBone))
108       Объявляет — const TManagedArray<int32>& ExemplarIndex = OtherGeometryCollection->ExemplarIndex;
109       Объявляет — TManagedArray<int32>& SimulationType = GeometryCollection->SimulationType;
110       Перебор — for (int32 Bone : BonePayload)
112         Если ((SimulationType[Bone] == FGeometryCollection::ESimulationTypes::FST_None) && (ExemplarIndex[Bone] == INDEX_NONE))
114           Записывает в SimulationType[Bone] значение FGeometryCollection::ESimulationTypes::FST_Rigid
119   Вызывает FGeometryCollectionClusteringUtility::ClusterBonesUnderExistingNode(GeometryCollection.Get(), OtherBone, BonePayload)
120   Вызывает FGeometryCollectionClusteringUtility::RemoveDanglingClusters(GeometryCollection.Get())
123 Возвращает bValid
```

<a id="sym-220139"></a>

## FGeometryCollectionBoneDragDrop::ContainsCluster

Plugins/Experimental/ChaosEditor/Source/FractureEditor/Private/GeometryCollectionOutlinerDragDrop.cpp, строка 126 · function

```
bool FGeometryCollectionBoneDragDrop::ContainsCluster() const
```

AST · строки 126–136

```
128 Перебор — for (int32 Bone : BonePayload)
130   Если (GeometryCollection->IsClustered(Bone))
132     Возвращает true
135 Возвращает false
```

<a id="sym-220140"></a>

## FGeometryCollectionBoneDragDrop::ContainsRigid

Plugins/Experimental/ChaosEditor/Source/FractureEditor/Private/GeometryCollectionOutlinerDragDrop.cpp, строка 138 · function

```
bool FGeometryCollectionBoneDragDrop::ContainsRigid() const
```

AST · строки 138–148

```
140 Перебор — for (int32 Bone : BonePayload)
142   Если (GeometryCollection->IsRigid(Bone))
144     Возвращает true
147 Возвращает false
```

<a id="sym-220141"></a>

## FGeometryCollectionBoneDragDrop::ContainsEmbedded

Plugins/Experimental/ChaosEditor/Source/FractureEditor/Private/GeometryCollectionOutlinerDragDrop.cpp, строка 150 · function

```
bool FGeometryCollectionBoneDragDrop::ContainsEmbedded() const
```

AST · строки 150–161

```
152 Объявляет — const TManagedArray<int32>& SimulationType = GeometryCollection->SimulationType;
153 Перебор — for (int32 Bone : BonePayload)
155   Если (SimulationType[Bone] == FGeometryCollection::ESimulationTypes::FST_None)
157     Возвращает true
160 Возвращает false
```

<a id="sym-220142"></a>

## FGeometryCollectionBoneDragDrop::ContainsInstance

Plugins/Experimental/ChaosEditor/Source/FractureEditor/Private/GeometryCollectionOutlinerDragDrop.cpp, строка 163 · function

```
bool FGeometryCollectionBoneDragDrop::ContainsInstance() const
```

AST · строки 163–174

```
165 Объявляет — const TManagedArray<int32>& ExemplarIndex = GeometryCollection->ExemplarIndex;
166 Перебор — for (int32 Bone : BonePayload)
168   Если (ExemplarIndex[Bone] > INDEX_NONE)
170     Возвращает true
173 Возвращает false
```

<a id="sym-220143"></a>

## FGeometryCollectionBoneDragDrop::DRAG_DROP_OPERATOR_TYPE

Plugins/Experimental/ChaosEditor/Source/FractureEditor/Private/GeometryCollectionOutlinerDragDrop.h, строка 18 · prototype

```
FGeometryCollectionBoneDragDrop::DRAG_DROP_OPERATOR_TYPE(FGeometryCollectionBoneDragDrop,FDecoratedDragDropOp)
```

[Одноимённые определения макроса](macros.md#macro-470)

<a id="sym-220144"></a>

## FGeometryCollectionBoneDragDrop::New

Plugins/Experimental/ChaosEditor/Source/FractureEditor/Private/GeometryCollectionOutlinerDragDrop.h, строка 24 · function

```
TSharedRef<FGeometryCollectionBoneDragDrop> FGeometryCollectionBoneDragDrop::New(TSharedPtr<FGeometryCollection,ESPMode::ThreadSafe> InGeometryCollection,TArray<int32> & InBonePayload)
```

AST · строки 24–33

```
26 Объявляет — TSharedRef<FGeometryCollectionBoneDragDrop> Operation = MakeShareable(new FGeometryCollectionBoneDragDrop);
27 Записывает в Operation->MouseCursor значение EMouseCursor::GrabHandClosed
28 Записывает в Operation->BonePayload значение InBonePayload
29 Записывает в Operation->GeometryCollection значение InGeometryCollection
31 Вызывает Operation->Construct()
32 Возвращает Operation
```

<a id="sym-220145"></a>

## FGeometryCollectionBoneDragDrop::ValidateDrop

Plugins/Experimental/ChaosEditor/Source/FractureEditor/Private/GeometryCollectionOutlinerDragDrop.h, строка 36 · prototype

```
bool FGeometryCollectionBoneDragDrop::ValidateDrop(const FGeometryCollection * OtherGeometryCollection,int32 OtherBone,FText & MessageText)
```

[Разбор связанной реализации](symbols-0221.md#sym-220137)

Комментарий исходника

```
Return true if dropping the BonePayload onto OtherBone is a valid operation. If it's not, return false and provide reason in MessageText.
```

<a id="sym-220146"></a>

## FGeometryCollectionBoneDragDrop::ReparentBones

Plugins/Experimental/ChaosEditor/Source/FractureEditor/Private/GeometryCollectionOutlinerDragDrop.h, строка 39 · prototype

```
bool FGeometryCollectionBoneDragDrop::ReparentBones(const FGeometryCollection * OtherGeometryCollection,int32 OtherBone)
```

[Разбор связанной реализации](symbols-0221.md#sym-220138)

Комментарий исходника

```
Reparent BonePayload to OtherBone if this is a valid operation. Return false otherwise.
```

<a id="sym-220147"></a>

## FGeometryCollectionBoneDragDrop::ContainsCluster

Plugins/Experimental/ChaosEditor/Source/FractureEditor/Private/GeometryCollectionOutlinerDragDrop.h, строка 42 · prototype

```
bool FGeometryCollectionBoneDragDrop::ContainsCluster() const
```

[Разбор связанной реализации](symbols-0221.md#sym-220139)

<a id="sym-220148"></a>

## FGeometryCollectionBoneDragDrop::ContainsRigid

Plugins/Experimental/ChaosEditor/Source/FractureEditor/Private/GeometryCollectionOutlinerDragDrop.h, строка 43 · prototype

```
bool FGeometryCollectionBoneDragDrop::ContainsRigid() const
```

[Разбор связанной реализации](symbols-0221.md#sym-220140)

<a id="sym-220149"></a>

## FGeometryCollectionBoneDragDrop::ContainsEmbedded

Plugins/Experimental/ChaosEditor/Source/FractureEditor/Private/GeometryCollectionOutlinerDragDrop.h, строка 44 · prototype

```
bool FGeometryCollectionBoneDragDrop::ContainsEmbedded() const
```

[Разбор связанной реализации](symbols-0221.md#sym-220141)

<a id="sym-220150"></a>

## FGeometryCollectionBoneDragDrop::ContainsInstance

Plugins/Experimental/ChaosEditor/Source/FractureEditor/Private/GeometryCollectionOutlinerDragDrop.h, строка 45 · prototype

```
bool FGeometryCollectionBoneDragDrop::ContainsInstance() const
```

[Разбор связанной реализации](symbols-0221.md#sym-220142)

<a id="sym-220151"></a>

## UHistogramSettings::UHistogramSettings

Plugins/Experimental/ChaosEditor/Source/FractureEditor/Private/SGeometryCollectionHistogram.cpp, строка 22 · function

```
UHistogramSettings::UHistogramSettings(const FObjectInitializer & ObjInit)
```

AST · строки 22–26

```
23 Инициализирует — : Super(ObjInit) , InspectedAttribute(EInspectedAttributeEnum::Volume) , bSorted(true)
26 Пустое тело функции.
```

<a id="sym-220152"></a>

## FGeometryCollectionHistogramItem::MakeHistogramRowWidget

Plugins/Experimental/ChaosEditor/Source/FractureEditor/Private/SGeometryCollectionHistogram.cpp, строка 28 · function

```
TSharedRef<ITableRow> FGeometryCollectionHistogramItem::MakeHistogramRowWidget(const TSharedRef<STableViewBase> & InOwnerTable)
```

AST · строки 28–50

```
30 Возвращает SNew(STableRow<FGeometryCollectionHistogramItemPtr>, InOwnerTable) .Padding(FMargin(1.0f)) .Content() [ SNew(SHorizontalBox) +SHorizontalBox::Slot() .FillWidth(NormalizedValue) [ SNew(SColorBlock) .Color(NodeColor) .AlphaDisplayMode(EColorBlockAlphaDisplayMode::Ignore) .Size(FVector2D(1.0f,5.0f)) .ToolTipText(FText::FromString(HoverString)) ] + SHorizontalBox::Slot() .FillWidth(1.0-NormalizedValue) [ SNew(SBox) ] ]
```

<a id="sym-220153"></a>

## FGeometryCollectionHistogramItem::SetInspectedAttribute

Plugins/Experimental/ChaosEditor/Source/FractureEditor/Private/SGeometryCollectionHistogram.cpp, строка 52 · function

```
void FGeometryCollectionHistogramItem::SetInspectedAttribute(EInspectedAttributeEnum InspectedAttribute)
```

AST · строки 52–106

```
54 Если (ensure(ParentComponentItem.IsValid()))
56   Объявляет — UGeometryCollectionComponent* Component = ParentComponentItem->GetComponent();
58   Если (Component)
60     Если (FGeometryCollection* Collection = Component->GetRestCollection()->GetGeometryCollection().Get())
63       Выбор ветви — switch (InspectedAttribute)
65         Ветка EInspectedAttributeEnum::Volume
67           Объявляет — const TManagedArrayAccessor<float> VolumeAttribute(*Collection, "Volume", FGeometryCollection::TransformAttribute);
68           Записывает в InspectedValue значение (VolumeAttribute.IsValid() && VolumeAttribute.IsValidIndex(BoneIndex)) ? VolumeAttribute[BoneIndex] : 0.0f
69           Записывает в HoverString значение FString::Printf(TEXT("%d: %.2f"), BoneIndex, InspectedValue)
71           Выходит из ближайшего цикла или switch — break;
72         Ветка EInspectedAttributeEnum::Level
74           Объявляет — const TManagedArrayAccessor<int32> LevelAttribute(*Collection, "Level", FGeometryCollection::TransformAttribute);
75           Объявляет — const int32 Level = (LevelAttribute.IsValid() && LevelAttribute.IsValidIndex(BoneIndex)) ? LevelAttribute[BoneIndex] : 0;
76           Записывает в HoverString значение FString::Printf(TEXT("%d: %d"), BoneIndex, Level)
77           Записывает в InspectedValue значение static_cast<float>(Level)
79           Выходит из ближайшего цикла или switch — break;
81         Ветка EInspectedAttributeEnum::InitialDynamicState
83           Объявляет — const TManagedArrayAccessor<int32> InitialDynamicStateAttribute(*Collection, "InitialDynamicState", FGeometryCollection::TransformAttribute);
84           Объявляет — const int32 InitialDynamicState = (InitialDynamicStateAttribute.IsValid() && InitialDynamicStateAttribute.IsValidIndex(BoneIndex)) ? InitialDynamicStateAttribute[BoneIndex] : 0;
85           Объявляет — static const TArray<FString> HoverNames{ "No Override", "Sleeping", "Kinematic", "Static" };
86           Записывает в HoverString значение FString::Printf(TEXT("%d: %s"), BoneIndex, *HoverNames[InitialDynamicState])
87           Записывает в InspectedValue значение static_cast<float>(InitialDynamicState)
89           Выходит из ближайшего цикла или switch — break;
91         Ветка EInspectedAttributeEnum::Size
93           Объявляет — const TManagedArrayAccessor<float> SizeAttribute(*Collection, "Size", FGeometryCollection::TransformAttribute);
94           Записывает в InspectedValue значение (SizeAttribute.IsValid() && SizeAttribute.IsValidIndex(BoneIndex)) ? SizeAttribute[BoneIndex] : 0.0f
95           Записывает в HoverString значение FString::Printf(TEXT("%d: %.2f"), BoneIndex, InspectedValue)
97           Выходит из ближайшего цикла или switch — break;
99         Ветка default
101           Вызывает check(false)
```

<a id="sym-220154"></a>

## FGeometryCollectionHistogramItem::SetNormalizedValue

Plugins/Experimental/ChaosEditor/Source/FractureEditor/Private/SGeometryCollectionHistogram.cpp, строка 109 · function

```
void FGeometryCollectionHistogramItem::SetNormalizedValue(float MinValue,float MaxValue)
```

AST · строки 109–119

```
111 Если ((MaxValue - MinValue) > KINDA_SMALL_NUMBER)
113   Записывает в NormalizedValue значение (InspectedValue - MinValue) / (MaxValue - MinValue)
115 Иначе
117   Записывает в NormalizedValue значение 1.0
```

<a id="sym-220155"></a>

## FGeometryCollectionHistogramItemComponent::GetItemFromBoneIndex

Plugins/Experimental/ChaosEditor/Source/FractureEditor/Private/SGeometryCollectionHistogram.cpp, строка 122 · function

```
FGeometryCollectionHistogramItemPtr FGeometryCollectionHistogramItemComponent::GetItemFromBoneIndex(int32 BoneIndex) const
```

Возвращает результат ItemByBoneIndex.FindRef с аргументами BoneIndex. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 122–125

```
124 Возвращает ItemByBoneIndex.FindRef(BoneIndex)
```

<a id="sym-220156"></a>

## FGeometryCollectionHistogramItemComponent::RegenerateNodes

Plugins/Experimental/ChaosEditor/Source/FractureEditor/Private/SGeometryCollectionHistogram.cpp, строка 127 · function

```
FGeometryCollectionHistogramItemList FGeometryCollectionHistogramItemComponent::RegenerateNodes(int32 LevelView)
```

AST · строки 127–185

```
130 Объявляет — UHistogramSettings* HistogramSettings = GetMutableDefault<UHistogramSettings>();
131 Объявляет — TArray<bool> FilterNodeFlags;
132 Вызывает FilterNodeFlags.SetNum(FGeometryCollection::ESimulationTypes::FST_Max)
133 Записывает в FilterNodeFlags[FGeometryCollection::ESimulationTypes::FST_None] значение HistogramSettings->bShowEmbedded
134 Записывает в FilterNodeFlags[FGeometryCollection::ESimulationTypes::FST_Rigid] значение HistogramSettings->bShowRigids
135 Записывает в FilterNodeFlags[FGeometryCollection::ESimulationTypes::FST_Clustered] значение HistogramSettings->bShowClusters
138 Объявляет — FGeometryCollectionHistogramItemList NodesList;
140 Если (Component.IsValid() && Component->GetRestCollection())
142   Объявляет — FGeometryCollection* Collection = Component->GetRestCollection()->GetGeometryCollection().Get();
144   Вызывает ItemByBoneIndex.Empty()
146   Если (Collection)
148     Объявляет — int32 NumElements = Collection->NumElements(FGeometryCollection::TransformGroup);
150     Объявляет — const TManagedArray<int32>& GeometryToTransform = Collection->GetAttribute<int32>("TransformIndex", "Geometry");
151     Объявляет — const TManagedArray<FLinearColor>& BoneColor = Collection->GetAttribute<FLinearColor>("BoneColor", "Transform");
154     Цикл — for (int32 Index = 0; Index < NumElements; Index++)
156       Если (FilterNodeFlags[Collection->SimulationType[Index]])
158         Если (LevelView > -1)
161           Если (Collection->HasAttribute("Level", FGeometryCollection::TransformGroup))
163             Объявляет — const TManagedArray<int32>& Levels = Collection->GetAttribute<int32>("Level", FGeometryCollection::TransformGroup);
164             Если (Levels[Index] != LevelView)
166               Переходит к следующей итерации — continue;
171         Объявляет — TSharedRef<FGeometryCollectionHistogramItem> NewItem = MakeShared<FGeometryCollectionHistogramItem>(Index, AsShared());
173         Объявляет — const FLinearColor GeoColor = BoneColor[Index];
174         Вызывает NewItem->SetColor(GeoColor)
176         Вызывает NodesList.Add(NewItem)
177         Вызывает ItemByBoneIndex.Add(Index, NewItem)
183 Возвращает NodesList
```

<a id="sym-220157"></a>

## SGeometryCollectionHistogram::Construct

Plugins/Experimental/ChaosEditor/Source/FractureEditor/Private/SGeometryCollectionHistogram.cpp, строка 187 · function

```
void SGeometryCollectionHistogram::Construct(const FArguments & InArgs)
```

AST · строки 187–199

```
189 Записывает в BoneSelectionChangedDelegate значение InArgs._OnBoneSelectionChanged
190 Записывает в bPerformingSelection значение false
192 Операция — ChildSlot [ SAssignNew(ListView, SListView<FGeometryCollectionHistogramItemPtr>) .ListItemsSource(&LeafNodes) .OnSelectionChanged(this, &SGeometryCollectionHistogram::OnSelectionChanged) .OnGenerateRow(this, &SGeometryCollectionHistogram::MakeHistogramRowWidget) ]
```

<a id="sym-220158"></a>

## SGeometryCollectionHistogram::SetComponents

Plugins/Experimental/ChaosEditor/Source/FractureEditor/Private/SGeometryCollectionHistogram.cpp, строка 201 · function

```
void SGeometryCollectionHistogram::SetComponents(const TArray<UGeometryCollectionComponent * > & InNewComponents,int32 LevelView)
```

AST · строки 201–232

```
205 Объявляет — TGuardValue<bool> ExternalSelectionGuard(bPerformingSelection, true);
206 Вызывает ListView->ClearSelection()
208 Вызывает RootNodes.Empty()
209 Вызывает LeafNodes.Empty()
211 Если (InNewComponents.Num() > 0)
213   Перебор — for (UGeometryCollectionComponent* Component : InNewComponents)
215     Если (!ensure(Component))
217       Переходит к следующей итерации — continue;
219     Вызывает RootNodes.Add(MakeShared<FGeometryCollectionHistogramItemComponent>(Component))
220     Вызывает LeafNodes.Append(RootNodes.Last()->RegenerateNodes(LevelView))
223   Вызывает SetListIndices()
225   Объявляет — UHistogramSettings* HistogramSettings = GetMutableDefault<UHistogramSettings>();
226   Вызывает InspectAttribute(HistogramSettings->InspectedAttribute)
227   Вызывает NormalizeInspectedValues()
230 Объявляет — UHistogramSettings* HistogramSettings = GetMutableDefault<UHistogramSettings>();
231 Вызывает RefreshView(HistogramSettings->bSorted)
```

<a id="sym-220159"></a>

## SGeometryCollectionHistogram::InspectAttribute

Plugins/Experimental/ChaosEditor/Source/FractureEditor/Private/SGeometryCollectionHistogram.cpp, строка 234 · function

```
void SGeometryCollectionHistogram::InspectAttribute(EInspectedAttributeEnum InspectedAttribute)
```

AST · строки 234–244

```
236 Перебор — for (FGeometryCollectionHistogramItemPtr Node : LeafNodes)
238   Вызывает Node->SetInspectedAttribute(InspectedAttribute)
240 Вызывает NormalizeInspectedValues()
242 Объявляет — UHistogramSettings* HistogramSettings = GetMutableDefault<UHistogramSettings>();
243 Вызывает RefreshView(HistogramSettings->bSorted)
```

<a id="sym-220160"></a>

## SGeometryCollectionHistogram::RefreshView

Plugins/Experimental/ChaosEditor/Source/FractureEditor/Private/SGeometryCollectionHistogram.cpp, строка 246 · function

```
void SGeometryCollectionHistogram::RefreshView(bool bSorted)
```

AST · строки 246–271

```
249 Если (LeafNodes.Num() > 0)
251   Если (bSorted)
254     Вызывает LeafNodes.Sort([](const TSharedPtr<FGeometryCollectionHistogramItem> A, const TSharedPtr<FGeometryCollectionHistogramItem> B) { return A->GetInspectedValue() > B->GetInspectedValue(); })
260   Иначе
263     Вызывает LeafNodes.Sort([](const TSharedPtr<FGeometryCollectionHistogramItem> A, const TSharedPtr<FGeometryCollectionHistogramItem> B) { return A->GetListIndex() > B->GetListIndex(); })
270 Вызывает ListView->RebuildList()
```

<a id="sym-220161"></a>

## SGeometryCollectionHistogram::RefreshView::__anonfe3e8a9d0102

Plugins/Experimental/ChaosEditor/Source/FractureEditor/Private/SGeometryCollectionHistogram.cpp, строка 255 · function

```
SGeometryCollectionHistogram::RefreshView::__anonfe3e8a9d0102(const TSharedPtr<FGeometryCollectionHistogramItem> A, const TSharedPtr<FGeometryCollectionHistogramItem> B)
```

Лямбда AST · строки 255–257

```
254 Захват лямбды — []
256 Возвращает A->GetInspectedValue() > B->GetInspectedValue()
```

<a id="sym-220162"></a>

## SGeometryCollectionHistogram::RefreshView::__anonfe3e8a9d0202

Plugins/Experimental/ChaosEditor/Source/FractureEditor/Private/SGeometryCollectionHistogram.cpp, строка 264 · function

```
SGeometryCollectionHistogram::RefreshView::__anonfe3e8a9d0202(const TSharedPtr<FGeometryCollectionHistogramItem> A, const TSharedPtr<FGeometryCollectionHistogramItem> B)
```

Лямбда AST · строки 264–266

```
263 Захват лямбды — []
265 Возвращает A->GetListIndex() > B->GetListIndex()
```

<a id="sym-220163"></a>

## SGeometryCollectionHistogram::RegenerateNodes

Plugins/Experimental/ChaosEditor/Source/FractureEditor/Private/SGeometryCollectionHistogram.cpp, строка 273 · function

```
void SGeometryCollectionHistogram::RegenerateNodes(int32 LevelView)
```

AST · строки 273–286

```
275 Вызывает LeafNodes.Empty()
276 Перебор — for (TSharedPtr<FGeometryCollectionHistogramItemComponent> Root : RootNodes)
278   Вызывает LeafNodes.Append(Root->RegenerateNodes(LevelView))
280 Вызывает SetListIndices()
282 Объявляет — UHistogramSettings* HistogramSettings = GetMutableDefault<UHistogramSettings>();
283 Вызывает InspectAttribute(HistogramSettings->InspectedAttribute)
284 Вызывает NormalizeInspectedValues()
285 Вызывает RefreshView(HistogramSettings->bSorted)
```

<a id="sym-220164"></a>

## SGeometryCollectionHistogram::OnSelectionChanged

Plugins/Experimental/ChaosEditor/Source/FractureEditor/Private/SGeometryCollectionHistogram.cpp, строка 289 · function

```
void SGeometryCollectionHistogram::OnSelectionChanged(FGeometryCollectionHistogramItemPtr Item,ESelectInfo::Type SelectInfo)
```

AST · строки 289–329

```
291 Если (!bPerformingSelection && BoneSelectionChangedDelegate.IsBound())
293   Объявляет — TMap<UGeometryCollectionComponent*, TArray<int32>> ComponentToBoneSelectionMap;
295   Вызывает ComponentToBoneSelectionMap.Reserve(RootNodes.Num())
298   Перебор — for (const TSharedPtr<FGeometryCollectionHistogramItemComponent>& Root : RootNodes)
300     Вызывает ComponentToBoneSelectionMap.Add(Root->GetComponent(), TArray<int32>())
303   Если (!Item.IsValid())
305     Вызывает ListView->ClearSelection()
308   Объявляет — FGeometryCollectionHistogramItemList SelectedItems;
309   Вызывает ListView->GetSelectedItems(SelectedItems)
311   Объявляет — FScopedTransaction Transaction(FractureTransactionContexts::SelectBoneContext, LOCTEXT("SelectGeometryCollectionBoneTransaction", "Select Bone"), Item.IsValid() ? Item->GetComponent() : nullptr);
312   Перебор — for (TSharedPtr<FGeometryCollectionHistogramItem> SelectedItem : SelectedItems)
314     Если (SelectedItem->GetBoneIndex() != INDEX_NONE)
316       Объявляет — TArray<int32>& SelectedBones = ComponentToBoneSelectionMap.FindChecked(SelectedItem->GetComponent());
317       Вызывает SelectedBones.Add(SelectedItem->GetBoneIndex())
318       Вызывает SelectedItem->GetComponent()->Modify()
323   Перебор — for (TPair<UGeometryCollectionComponent*, TArray<int32>>& SelectionPair : ComponentToBoneSelectionMap)
325     Вызывает BoneSelectionChangedDelegate.Execute(SelectionPair.Key, SelectionPair.Value)
```

<a id="sym-220165"></a>

## SGeometryCollectionHistogram::NormalizeInspectedValues

Plugins/Experimental/ChaosEditor/Source/FractureEditor/Private/SGeometryCollectionHistogram.cpp, строка 332 · function

```
void SGeometryCollectionHistogram::NormalizeInspectedValues()
```

AST · строки 332–354

```
334 Если (LeafNodes.Num())
337   Вызывает LeafNodes.Sort([](const TSharedPtr<FGeometryCollectionHistogramItem> A, const TSharedPtr<FGeometryCollectionHistogramItem> B) { return A->GetInspectedValue() > B->GetInspectedValue(); })
343   Объявляет — float MaxInspectedValue = LeafNodes[0]->GetInspectedValue();
344   Объявляет — float MinInspectedValue = LeafNodes.Last()->GetInspectedValue();
347   Обновляет MinInspectedValue операцией -= с (MaxInspectedValue - MinInspectedValue) * 0.025
349   Перебор — for (TSharedPtr<FGeometryCollectionHistogramItem> LeafNode : LeafNodes)
351     Вызывает LeafNode->SetNormalizedValue(MinInspectedValue, MaxInspectedValue)
```

<a id="sym-220166"></a>

## SGeometryCollectionHistogram::NormalizeInspectedValues::__anonfe3e8a9d0302

Plugins/Experimental/ChaosEditor/Source/FractureEditor/Private/SGeometryCollectionHistogram.cpp, строка 338 · function

```
SGeometryCollectionHistogram::NormalizeInspectedValues::__anonfe3e8a9d0302(const TSharedPtr<FGeometryCollectionHistogramItem> A, const TSharedPtr<FGeometryCollectionHistogramItem> B)
```

Лямбда AST · строки 338–340

```
337 Захват лямбды — []
339 Возвращает A->GetInspectedValue() > B->GetInspectedValue()
```

<a id="sym-220167"></a>

## SGeometryCollectionHistogram::SetListIndices

Plugins/Experimental/ChaosEditor/Source/FractureEditor/Private/SGeometryCollectionHistogram.cpp, строка 356 · function

```
void SGeometryCollectionHistogram::SetListIndices()
```

AST · строки 356–363

```
358 Объявляет — int32 NodeCount = LeafNodes.Num();
359 Цикл — for (int32 Index = 0; Index < NodeCount; ++Index)
361   Вызывает LeafNodes[Index]->SetListIndex(Index)
```

<a id="sym-220168"></a>

## SGeometryCollectionHistogram::SetBoneSelection

Plugins/Experimental/ChaosEditor/Source/FractureEditor/Private/SGeometryCollectionHistogram.cpp, строка 366 · function

```
void SGeometryCollectionHistogram::SetBoneSelection(UGeometryCollectionComponent * RootComponent,const TArray<int32> & InSelection,bool bClearCurrentSelection,int32 FocusBoneIdx)
```

AST · строки 366–400

```
368 Объявляет — TGuardValue<bool> ExternalSelectionGuard(bPerformingSelection, true);
370 Если (bClearCurrentSelection)
372   Вызывает ListView->ClearSelection()
375 Объявляет — bool bFirstSelection = true;
377 Перебор — for (TSharedPtr<FGeometryCollectionHistogramItemComponent> RootNode : RootNodes)
379   Если (RootNode->GetComponent() == RootComponent)
381     Перебор — for (int32 BoneIndex : InSelection)
383       Объявляет — FGeometryCollectionHistogramItemPtr Item = RootNode->GetItemFromBoneIndex(BoneIndex);
384       Если (Item.IsValid())
386         Если (bFirstSelection && BoneIndex == FocusBoneIdx)
388           Вызывает ListView->RequestScrollIntoView(Item)
389           Записывает в bFirstSelection значение false
391         Вызывает ListView->SetItemSelection(Item, true)
392         Вызывает ListView->SetItemHighlighted(Item, true)
395     Выходит из ближайшего цикла или switch — break;
398 Вызывает ListView->RequestListRefresh()
```

<a id="sym-220169"></a>

## SGeometryCollectionHistogram::MakeHistogramRowWidget

Plugins/Experimental/ChaosEditor/Source/FractureEditor/Private/SGeometryCollectionHistogram.cpp, строка 402 · function

```
TSharedRef<ITableRow> SGeometryCollectionHistogram::MakeHistogramRowWidget(FGeometryCollectionHistogramItemPtr InItem,const TSharedRef<STableViewBase> & InOwnerTable)
```

Возвращает результат InItem->MakeHistogramRowWidget с аргументами InOwnerTable. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 402–405

```
404 Возвращает InItem->MakeHistogramRowWidget(InOwnerTable)
```

<a id="sym-220170"></a>

## UHistogramSettings::UHistogramSettings

Plugins/Experimental/ChaosEditor/Source/FractureEditor/Private/SGeometryCollectionHistogram.h, строка 42 · prototype

```
UHistogramSettings::UHistogramSettings(const FObjectInitializer & ObjInit)
```

[Разбор связанной реализации](symbols-0221.md#sym-220151)

<a id="sym-220171"></a>

## FGeometryCollectionHistogramItemComponent::FGeometryCollectionHistogramItemComponent

Plugins/Experimental/ChaosEditor/Source/FractureEditor/Private/SGeometryCollectionHistogram.h, строка 69 · function

```
FGeometryCollectionHistogramItemComponent::FGeometryCollectionHistogramItemComponent(UGeometryCollectionComponent * InComponent)
```

AST · строки 69–72

```
70 Инициализирует — : Component(InComponent)
71 Пустое тело функции.
```

<a id="sym-220172"></a>

## FGeometryCollectionHistogramItemComponent::GetComponent

Plugins/Experimental/ChaosEditor/Source/FractureEditor/Private/SGeometryCollectionHistogram.h, строка 74 · function

```
UGeometryCollectionComponent * FGeometryCollectionHistogramItemComponent::GetComponent() const
```

AST · строки 74–74

```
74 Возвращает Component.IsValid() ? Component.Get() : nullptr
```

<a id="sym-220173"></a>

## FGeometryCollectionHistogramItemComponent::GetItemFromBoneIndex

Plugins/Experimental/ChaosEditor/Source/FractureEditor/Private/SGeometryCollectionHistogram.h, строка 76 · prototype

```
FGeometryCollectionHistogramItemPtr FGeometryCollectionHistogramItemComponent::GetItemFromBoneIndex(int32 BoneIndex) const
```

[Разбор связанной реализации](symbols-0221.md#sym-220155)

<a id="sym-220174"></a>

## FGeometryCollectionHistogramItemComponent::RegenerateNodes

Plugins/Experimental/ChaosEditor/Source/FractureEditor/Private/SGeometryCollectionHistogram.h, строка 78 · prototype

```
FGeometryCollectionHistogramItemList FGeometryCollectionHistogramItemComponent::RegenerateNodes(int32 LevelView)
```

[Разбор связанной реализации](symbols-0221.md#sym-220156)

<a id="sym-220175"></a>

## FGeometryCollectionHistogramItem::FGeometryCollectionHistogramItem

Plugins/Experimental/ChaosEditor/Source/FractureEditor/Private/SGeometryCollectionHistogram.h, строка 90 · function

```
FGeometryCollectionHistogramItem::FGeometryCollectionHistogramItem(const int32 InBoneIndex,const TSharedPtr<FGeometryCollectionHistogramItemComponent> InParentComponentItem)
```

AST · строки 90–97

```
91 Инициализирует — : BoneIndex(InBoneIndex) , ParentComponentItem(InParentComponentItem) , ListIndex(0) , NodeColor(FLinearColor::Black) , NormalizedValue(0.0) , InspectedValue(0.0)
97 Пустое тело функции.
```

<a id="sym-220176"></a>

## FGeometryCollectionHistogramItem::MakeHistogramRowWidget

Plugins/Experimental/ChaosEditor/Source/FractureEditor/Private/SGeometryCollectionHistogram.h, строка 99 · prototype

```
TSharedRef<ITableRow> FGeometryCollectionHistogramItem::MakeHistogramRowWidget(const TSharedRef<STableViewBase> & InOwnerTable)
```

[Разбор связанной реализации](symbols-0221.md#sym-220152)

<a id="sym-220177"></a>

## FGeometryCollectionHistogramItem::GetComponent

Plugins/Experimental/ChaosEditor/Source/FractureEditor/Private/SGeometryCollectionHistogram.h, строка 101 · function

```
UGeometryCollectionComponent * FGeometryCollectionHistogramItem::GetComponent() const
```

Возвращает результат ParentComponentItem->GetComponent без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 101–101

```
101 Возвращает ParentComponentItem->GetComponent()
```

<a id="sym-220178"></a>

## FGeometryCollectionHistogramItem::GetInspectedValue

Plugins/Experimental/ChaosEditor/Source/FractureEditor/Private/SGeometryCollectionHistogram.h, строка 103 · function

```
float FGeometryCollectionHistogramItem::GetInspectedValue() const
```

AST · строки 103–103

```
103 Возвращает InspectedValue
```

<a id="sym-220179"></a>

## FGeometryCollectionHistogramItem::SetColor

Plugins/Experimental/ChaosEditor/Source/FractureEditor/Private/SGeometryCollectionHistogram.h, строка 104 · function

```
void FGeometryCollectionHistogramItem::SetColor(const FLinearColor & InColor)
```

Выполняет присваивание NodeColor из InColor. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 104–104

```
104 Записывает в NodeColor значение InColor
```

<a id="sym-220180"></a>

## FGeometryCollectionHistogramItem::SetInspectedAttribute

Plugins/Experimental/ChaosEditor/Source/FractureEditor/Private/SGeometryCollectionHistogram.h, строка 105 · prototype

```
void FGeometryCollectionHistogramItem::SetInspectedAttribute(EInspectedAttributeEnum InspectedAttribute)
```

[Разбор связанной реализации](symbols-0221.md#sym-220153)

<a id="sym-220181"></a>

## FGeometryCollectionHistogramItem::SetNormalizedValue

Plugins/Experimental/ChaosEditor/Source/FractureEditor/Private/SGeometryCollectionHistogram.h, строка 106 · prototype

```
void FGeometryCollectionHistogramItem::SetNormalizedValue(float MinValue,float MaxValue)
```

[Разбор связанной реализации](symbols-0221.md#sym-220154)

<a id="sym-220182"></a>

## FGeometryCollectionHistogramItem::GetBoneIndex

Plugins/Experimental/ChaosEditor/Source/FractureEditor/Private/SGeometryCollectionHistogram.h, строка 108 · function

```
int32 FGeometryCollectionHistogramItem::GetBoneIndex() const
```

AST · строки 108–108

```
108 Возвращает BoneIndex
```

<a id="sym-220183"></a>

## FGeometryCollectionHistogramItem::SetListIndex

Plugins/Experimental/ChaosEditor/Source/FractureEditor/Private/SGeometryCollectionHistogram.h, строка 109 · function

```
void FGeometryCollectionHistogramItem::SetListIndex(int32 InListIndex)
```

Выполняет присваивание ListIndex из InListIndex. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 109–109

```
109 Записывает в ListIndex значение InListIndex
```

<a id="sym-220184"></a>

## FGeometryCollectionHistogramItem::GetListIndex

Plugins/Experimental/ChaosEditor/Source/FractureEditor/Private/SGeometryCollectionHistogram.h, строка 110 · function

```
int32 FGeometryCollectionHistogramItem::GetListIndex() const
```

AST · строки 110–110

```
110 Возвращает ListIndex
```

<a id="sym-220185"></a>

## SGeometryCollectionHistogram::DECLARE_DELEGATE_TwoParams

Plugins/Experimental/ChaosEditor/Source/FractureEditor/Private/SGeometryCollectionHistogram.h, строка 127 · prototype

```
SGeometryCollectionHistogram::DECLARE_DELEGATE_TwoParams(FOnBoneSelectionChanged,UGeometryCollectionComponent *,TArray<int32> &)
```

Явное объявление · строки 127–127

```
Объявляет одноадресный делегат. Аргументы объявления — (FOnBoneSelectionChanged,UGeometryCollectionComponent *,TArray<int32> &). Вызов макроса создаёт тип; выполнение привязанных обработчиков происходит при обращении к экземпляру делегата.
Source/Runtime/Core/Public/Delegates/DelegateCombinations.h:57  UE_PRIVATE_DECLARE_DELEGATE(DelegateName, void(Param1Type, Param2Type))
```

<a id="sym-220186"></a>

## SGeometryCollectionHistogram::SLATE_BEGIN_ARGS

Plugins/Experimental/ChaosEditor/Source/FractureEditor/Private/SGeometryCollectionHistogram.h, строка 129 · function

```
SGeometryCollectionHistogram::SLATE_BEGIN_ARGS(SGeometryCollectionHistogram)
```

AST · строки 129–130

```
130 Пустое тело функции.
```

<a id="sym-220187"></a>

## SGeometryCollectionHistogram::Construct

Plugins/Experimental/ChaosEditor/Source/FractureEditor/Private/SGeometryCollectionHistogram.h, строка 137 · prototype

```
void SGeometryCollectionHistogram::Construct(const FArguments & InArgs)
```

[Разбор связанной реализации](symbols-0221.md#sym-220157)

<a id="sym-220188"></a>

## SGeometryCollectionHistogram::MakeHistogramRowWidget

Plugins/Experimental/ChaosEditor/Source/FractureEditor/Private/SGeometryCollectionHistogram.h, строка 139 · prototype

```
TSharedRef<ITableRow> SGeometryCollectionHistogram::MakeHistogramRowWidget(FGeometryCollectionHistogramItemPtr InInfo,const TSharedRef<STableViewBase> & OwnerTable)
```

[Разбор связанной реализации](symbols-0221.md#sym-220169)

<a id="sym-220189"></a>

## SGeometryCollectionHistogram::SetComponents

Plugins/Experimental/ChaosEditor/Source/FractureEditor/Private/SGeometryCollectionHistogram.h, строка 140 · prototype

```
void SGeometryCollectionHistogram::SetComponents(const TArray<UGeometryCollectionComponent * > & InNewComponents,int32 LevelView)
```

[Разбор связанной реализации](symbols-0221.md#sym-220158)

<a id="sym-220190"></a>

## SGeometryCollectionHistogram::SetBoneSelection

Plugins/Experimental/ChaosEditor/Source/FractureEditor/Private/SGeometryCollectionHistogram.h, строка 141 · prototype

```
void SGeometryCollectionHistogram::SetBoneSelection(UGeometryCollectionComponent * RootComponent,const TArray<int32> & InSelection,bool bClearCurrentSelection,int32 FocusBoneIdx=-1)
```

[Разбор связанной реализации](symbols-0221.md#sym-220168)

<a id="sym-220191"></a>

## SGeometryCollectionHistogram::InspectAttribute

Plugins/Experimental/ChaosEditor/Source/FractureEditor/Private/SGeometryCollectionHistogram.h, строка 142 · prototype

```
void SGeometryCollectionHistogram::InspectAttribute(EInspectedAttributeEnum InspectedAttribute)
```

[Разбор связанной реализации](symbols-0221.md#sym-220159)

<a id="sym-220192"></a>

## SGeometryCollectionHistogram::RefreshView

Plugins/Experimental/ChaosEditor/Source/FractureEditor/Private/SGeometryCollectionHistogram.h, строка 143 · prototype

```
void SGeometryCollectionHistogram::RefreshView(bool bSorted)
```

[Разбор связанной реализации](symbols-0221.md#sym-220160)

<a id="sym-220193"></a>

## SGeometryCollectionHistogram::RegenerateNodes

Plugins/Experimental/ChaosEditor/Source/FractureEditor/Private/SGeometryCollectionHistogram.h, строка 144 · prototype

```
void SGeometryCollectionHistogram::RegenerateNodes(int32 LevelView)
```

[Разбор связанной реализации](symbols-0221.md#sym-220163)

<a id="sym-220194"></a>

## SGeometryCollectionHistogram::ClearSelection

Plugins/Experimental/ChaosEditor/Source/FractureEditor/Private/SGeometryCollectionHistogram.h, строка 145 · function

```
void SGeometryCollectionHistogram::ClearSelection()
```

Передаёт управление ListView->ClearSelection без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 145–145

```
145 Вызывает ListView->ClearSelection()
```

<a id="sym-220195"></a>

## SGeometryCollectionHistogram::IsSelected

Plugins/Experimental/ChaosEditor/Source/FractureEditor/Private/SGeometryCollectionHistogram.h, строка 146 · function

```
bool SGeometryCollectionHistogram::IsSelected()
```

AST · строки 146–146

```
146 Возвращает ListView->GetNumItemsSelected() > 0
```

<a id="sym-220196"></a>

## SGeometryCollectionHistogram::OnSelectionChanged

Plugins/Experimental/ChaosEditor/Source/FractureEditor/Private/SGeometryCollectionHistogram.h, строка 149 · prototype

```
void SGeometryCollectionHistogram::OnSelectionChanged(FGeometryCollectionHistogramItemPtr Item,ESelectInfo::Type SelectInfo)
```

[Разбор связанной реализации](symbols-0221.md#sym-220164)

<a id="sym-220197"></a>

## SGeometryCollectionHistogram::NormalizeInspectedValues

Plugins/Experimental/ChaosEditor/Source/FractureEditor/Private/SGeometryCollectionHistogram.h, строка 151 · prototype

```
void SGeometryCollectionHistogram::NormalizeInspectedValues()
```

[Разбор связанной реализации](symbols-0221.md#sym-220165)

<a id="sym-220198"></a>

## SGeometryCollectionHistogram::SetListIndices

Plugins/Experimental/ChaosEditor/Source/FractureEditor/Private/SGeometryCollectionHistogram.h, строка 152 · prototype

```
void SGeometryCollectionHistogram::SetListIndices()
```

[Разбор связанной реализации](symbols-0221.md#sym-220167)

<a id="sym-220199"></a>

## GetTextFromInitialDynamicState

Plugins/Experimental/ChaosEditor/Source/FractureEditor/Private/SGeometryCollectionOutliner.cpp, строка 32 · function

```
FText GetTextFromInitialDynamicState(int32 InitialDynamicState)
```

AST · строки 32–43

```
34 Выбор ветви — switch (InitialDynamicState)
36   Ветка 0
36     Возвращает LOCTEXT("GCOutliner_InitialState_NoOverride_Text", "-")
37   Ветка 1
37     Возвращает LOCTEXT("GCOutliner_InitialState_Sleeping_Text", "Sleeping")
38   Ветка 2
38     Возвращает LOCTEXT("GCOutliner_InitialState_Kinematic_Text", "Kinematic")
39   Ветка 3
39     Возвращает LOCTEXT("GCOutliner_InitialState_Static_Text", "Static")
40   Ветка default
41     Возвращает FText()
```

<a id="sym-220200"></a>

## GetTextFromAnchored

Plugins/Experimental/ChaosEditor/Source/FractureEditor/Private/SGeometryCollectionOutliner.cpp, строка 45 · function

```
FText GetTextFromAnchored(bool bAnchored)
```

AST · строки 45–52

```
47 Если (bAnchored)
49   Возвращает LOCTEXT("GCOutliner_Anchored_Yes_Text", "Yes")
51 Возвращает LOCTEXT("GCOutliner_Anchored_No_Text", "-")
```

<a id="sym-220201"></a>

## FGeometryCollectionTreeItem::OnDragLeave

Plugins/Experimental/ChaosEditor/Source/FractureEditor/Private/SGeometryCollectionOutliner.cpp, строка 54 · function

```
void FGeometryCollectionTreeItem::OnDragLeave(const FDragDropEvent & InDragDropEvent)
```

AST · строки 54–66

```
56 Объявляет — TSharedPtr<FDragDropOperation> Operation = InDragDropEvent.GetOperation();
57 Если (Operation.IsValid())
59   Если (Operation->IsOfType<FGeometryCollectionBoneDragDrop>())
61     Объявляет — TSharedPtr<FGeometryCollectionBoneDragDrop> GeometryCollectionBoneOp = InDragDropEvent.GetOperationAs<FGeometryCollectionBoneDragDrop>();
62     Объявляет — const FSlateBrush* Icon = FAppStyle::GetBrush(TEXT("Graph.ConnectorFeedback.Error"));
63     Вызывает GeometryCollectionBoneOp->SetToolTip(FText(), Icon)
```

<a id="sym-220202"></a>

## FGeometryCollectionTreeItem::GenerateContextMenu

Plugins/Experimental/ChaosEditor/Source/FractureEditor/Private/SGeometryCollectionOutliner.cpp, строка 68 · function

```
void FGeometryCollectionTreeItem::GenerateContextMenu(UToolMenu * Menu,SGeometryCollectionOutliner & Outliner)
```

AST · строки 68–104

```
70 Объявляет — auto SharedOutliner = StaticCastSharedRef<SGeometryCollectionOutliner>(Outliner.AsShared());
72 Объявляет — FToolMenuSection& StateSection = Menu->AddSection("State");
73 Вызывает StateSection.AddSubMenu("FractureToolSetInitialDynamicStateMenu", NSLOCTEXT("Fracture", "FractureToolSetInitialDynamicStateMenu", "Initial Dynamic State"), FText(), FNewToolMenuDelegate::CreateLambda([&Outliner](UToolMenu* Menu) { constexpr int32 MenuEntryNamesCount = 3; const TPair<FName, EObjectStateTypeEnum> MenuEntryNameState[MenuEntryNamesCount] = { {"NoOverride",EObjectStateTypeEnum::Chaos_NONE}, // Note: Sleeping state intentionally skipped here, as it's not a valid initial state {"Kinematic",EObjectStateTypeEnum::Chaos_Object_Kinematic}, {"Static",EObjectStateTypeEnum::Chaos_Object_Static} }; FToolMenuSection& StateSection = Menu->AddSection("State"); for (int32 Index = 0; Index < MenuEntryNamesCount; ++Index) { int32 State = (int32)MenuEntryNameState[Index].Value; StateSection.AddMenuEntry(MenuEntryNameState[Index].Key, GetTextFromInitialDynamicState(State), FText(), FSlateIcon(), FUIAction(FExecuteAction::CreateRaw(&Outliner, &SGeometryCollectionOutliner::SetInitialDynamicState, State))); } }))
94 Объявляет — FToolMenuSection& AnchoredSection = Menu->AddSection("Anchored");
95 Вызывает StateSection.AddSubMenu("FractureToolSetAnchoredMenu", NSLOCTEXT("Fracture", "FractureToolSetAnchoredMenu", "Anchored"), FText(), FNewToolMenuDelegate::CreateLambda([&Outliner](UToolMenu* Menu) { FToolMenuSection& AnchoredSection = Menu->AddSection("Anchored"); { AnchoredSection.AddMenuEntry("Yes", LOCTEXT("GCOutliner_Anchored_Yes_ContextMenuText", "Yes"), FText(), FSlateIcon(), FUIAction(FExecuteAction::CreateRaw(&Outliner, &SGeometryCollectionOutliner::SetAnchored, true))); AnchoredSection.AddMenuEntry("No", LOCTEXT("GCOutliner_Anchored_No_ContextMenuText", "No"), FText(), FSlateIcon(), FUIAction(FExecuteAction::CreateRaw(&Outliner, &SGeometryCollectionOutliner::SetAnchored, false))); } }))
```

<a id="sym-220203"></a>

## FGeometryCollectionTreeItem::GenerateContextMenu::__anondf8222010102

Plugins/Experimental/ChaosEditor/Source/FractureEditor/Private/SGeometryCollectionOutliner.cpp, строка 75 · function

```
FGeometryCollectionTreeItem::GenerateContextMenu::__anondf8222010102(UToolMenu* Menu)
```

Лямбда AST · строки 75–92

```
74 Захват лямбды — [&Outliner]
76 Объявляет — constexpr int32 MenuEntryNamesCount = 3;
77 Объявляет — const TPair<FName, EObjectStateTypeEnum> MenuEntryNameState[MenuEntryNamesCount] = { {"NoOverride",EObjectStateTypeEnum::Chaos_NONE}, // Note: Sleeping state intentionally skipped here, as it's not a valid initial state {"Kinematic",EObjectStateTypeEnum::Chaos_Object_Kinematic}, {"Static",EObjectStateTypeEnum::Chaos_Object_Static} };
85 Объявляет — FToolMenuSection& StateSection = Menu->AddSection("State");
86 Цикл — for (int32 Index = 0; Index < MenuEntryNamesCount; ++Index)
88   Объявляет — int32 State = (int32)MenuEntryNameState[Index].Value;
89   Вызывает StateSection.AddMenuEntry(MenuEntryNameState[Index].Key, GetTextFromInitialDynamicState(State), FText(), FSlateIcon(), FUIAction(FExecuteAction::CreateRaw(&Outliner, &SGeometryCollectionOutliner::SetInitialDynamicState, State)))
```

<a id="sym-220204"></a>

## FGeometryCollectionTreeItem::GenerateContextMenu::__anondf8222010202

Plugins/Experimental/ChaosEditor/Source/FractureEditor/Private/SGeometryCollectionOutliner.cpp, строка 97 · function

```
FGeometryCollectionTreeItem::GenerateContextMenu::__anondf8222010202(UToolMenu* Menu)
```

Лямбда AST · строки 97–103

```
96 Захват лямбды — [&Outliner]
98 Объявляет — FToolMenuSection& AnchoredSection = Menu->AddSection("Anchored");
100 Вызывает AnchoredSection.AddMenuEntry("Yes", LOCTEXT("GCOutliner_Anchored_Yes_ContextMenuText", "Yes"), FText(), FSlateIcon(), FUIAction(FExecuteAction::CreateRaw(&Outliner, &SGeometryCollectionOutliner::SetAnchored, true)))
101 Вызывает AnchoredSection.AddMenuEntry("No", LOCTEXT("GCOutliner_Anchored_No_ContextMenuText", "No"), FText(), FSlateIcon(), FUIAction(FExecuteAction::CreateRaw(&Outliner, &SGeometryCollectionOutliner::SetAnchored, false)))
```

<a id="sym-220205"></a>

## FGeometryCollectionTreeItem::GetColorPerDepth

Plugins/Experimental/ChaosEditor/Source/FractureEditor/Private/SGeometryCollectionOutliner.cpp, строка 106 · function

```
FColor FGeometryCollectionTreeItem::GetColorPerDepth(uint32 Depth)
```

AST · строки 106–112

```
108 Объявляет — const UDataflowSettings* DataflowSettings = GetDefault<UDataflowSettings>();
110 Объявляет — const uint32 ColorPerDepthCount = DataflowSettings->TransformLevelColors.LevelColors.Num();
111 Возвращает DataflowSettings->TransformLevelColors.LevelColors[Depth % ColorPerDepthCount].ToFColor(true)
```

<a id="sym-220206"></a>

## FGeometryCollectionTreeItemBone::OnDragEnter

Plugins/Experimental/ChaosEditor/Source/FractureEditor/Private/SGeometryCollectionOutliner.cpp, строка 114 · function

```
void FGeometryCollectionTreeItemBone::OnDragEnter(FDragDropEvent const & InDragDropEvent)
```

AST · строки 114–135

```
116 Объявляет — TSharedPtr<FDragDropOperation> Operation = InDragDropEvent.GetOperation();
117 Если (Operation.IsValid())
119   Если (Operation->IsOfType<FGeometryCollectionBoneDragDrop>())
121     Объявляет — TSharedPtr<FGeometryCollectionBoneDragDrop> GeometryCollectionBoneOp = InDragDropEvent.GetOperationAs<FGeometryCollectionBoneDragDrop>();
123     Объявляет — UGeometryCollectionComponent* SourceComponent = GetComponent();
124     Объявляет — FGeometryCollectionEdit GeometryCollectionEdit = SourceComponent->EditRestCollection();
125     Если (UGeometryCollection* GeometryCollectionObject = GeometryCollectionEdit.GetRestCollection())
127       Объявляет — FGeometryCollection* GeometryCollection = GeometryCollectionObject->GetGeometryCollection().Get();
128       Объявляет — FText HoverText;
129       Объявляет — bool bValid = GeometryCollectionBoneOp->ValidateDrop(GeometryCollection, BoneIndex, HoverText);
130       Объявляет — const FSlateBrush* Icon = bValid ? FAppStyle::GetBrush(TEXT("Graph.ConnectorFeedback.OK")) : FAppStyle::GetBrush(TEXT("Graph.ConnectorFeedback.Error"));
131       Вызывает GeometryCollectionBoneOp->SetToolTip(HoverText, Icon)
```

<a id="sym-220207"></a>

## FGeometryCollectionTreeItemBone::OnDragDetected

Plugins/Experimental/ChaosEditor/Source/FractureEditor/Private/SGeometryCollectionOutliner.cpp, строка 137 · function

```
FReply FGeometryCollectionTreeItemBone::OnDragDetected(const FGeometry & MyGeometry,const FPointerEvent & MouseEvent)
```

AST · строки 137–154

```
139 Если (MouseEvent.IsMouseButtonDown(EKeys::LeftMouseButton))
141   Объявляет — UGeometryCollectionComponent* SourceComponent = GetComponent();
143   Объявляет — FGeometryCollectionEdit GeometryCollectionEdit = SourceComponent->EditRestCollection();
144   Если (UGeometryCollection* GeometryCollectionObject = GeometryCollectionEdit.GetRestCollection())
146     Объявляет — TSharedPtr<FGeometryCollection,ESPMode::ThreadSafe> GeometryCollection = GeometryCollectionObject->GetGeometryCollection();
147     Объявляет — TArray<int32> SelectedBones = SourceComponent->GetSelectedBones();
149     Возвращает FReply::Handled().BeginDragDrop(FGeometryCollectionBoneDragDrop::New(GeometryCollection, SelectedBones))
153 Возвращает FReply::Unhandled()
```

<a id="sym-220208"></a>

## FGeometryCollectionTreeItemBone::OnDrop

Plugins/Experimental/ChaosEditor/Source/FractureEditor/Private/SGeometryCollectionOutliner.cpp, строка 156 · function

```
FReply FGeometryCollectionTreeItemBone::OnDrop(const FDragDropEvent & DragDropEvent)
```

AST · строки 156–184

```
158 Объявляет — TSharedPtr<FDragDropOperation> Operation = DragDropEvent.GetOperation();
159 Если (!Operation.IsValid())
161   Возвращает FReply::Unhandled()
164 Если (Operation->IsOfType<FGeometryCollectionBoneDragDrop>())
166   Объявляет — TSharedPtr<FGeometryCollectionBoneDragDrop> GeometryCollectionBoneDragDrop = StaticCastSharedPtr<FGeometryCollectionBoneDragDrop>(Operation);
168   Объявляет — UGeometryCollectionComponent* SourceComponent = GetComponent();
170   Объявляет — FGeometryCollectionEdit GeometryCollectionEdit = SourceComponent->EditRestCollection();
171   Если (UGeometryCollection* GeometryCollectionObject = GeometryCollectionEdit.GetRestCollection())
173     Объявляет — FGeometryCollection* GeometryCollection = GeometryCollectionObject->GetGeometryCollection().Get();
174     Если (GeometryCollectionBoneDragDrop->ReparentBones(GeometryCollection, BoneIndex))
176       Вызывает ParentComponentItem->RegenerateChildren()
177       Вызывает ParentComponentItem->RequestTreeRefresh()
178       Вызывает ParentComponentItem->ExpandAll()
183 Возвращает FReply::Unhandled()
```

<a id="sym-220209"></a>

## UOutlinerSettings::UOutlinerSettings

Plugins/Experimental/ChaosEditor/Source/FractureEditor/Private/SGeometryCollectionOutliner.cpp, строка 186 · function

```
UOutlinerSettings::UOutlinerSettings(const FObjectInitializer & ObjInit)
```

AST · строки 186–190

```
187 Инициализирует — : Super(ObjInit) , ColorByLevel(true) , ColumnMode(EOutlinerColumnMode::State)
190 Пустое тело функции.
```

<a id="sym-220210"></a>

## SGeometryCollectionOutlinerRow::GenerateWidgetForColumn

Plugins/Experimental/ChaosEditor/Source/FractureEditor/Private/SGeometryCollectionOutliner.cpp, строка 192 · function

```
TSharedRef<SWidget> SGeometryCollectionOutlinerRow::GenerateWidgetForColumn(const FName & ColumnName)
```

AST · строки 192–251

```
195 Если (!Item->IsValidBone())
197   Возвращает Item->MakeEmptyColumnWidget()
200 Если (ColumnName == SGeometryCollectionOutlinerColumnID::BoneIndex)
202   Объявляет — const TSharedPtr<SWidget> NameWidget = Item->MakeBoneIndexColumnWidget();
203   Возвращает SNew(SHorizontalBox) + SHorizontalBox::Slot() .HAlign(HAlign_Left) .VAlign(VAlign_Center) .AutoWidth() [ SNew(SExpanderArrow, SharedThis(this)) .ShouldDrawWires(true) ] + SHorizontalBox::Slot() [ NameWidget.ToSharedRef() ]
217 Если (ColumnName == SGeometryCollectionOutlinerColumnID::BoneName)
218   Возвращает Item->MakeBoneNameColumnWidget()
219 Если (ColumnName == SGeometryCollectionOutlinerColumnID::RelativeSize)
220   Возвращает Item->MakeRelativeSizeColumnWidget()
221 Если (ColumnName == SGeometryCollectionOutlinerColumnID::Volume)
222   Возвращает Item->MakeVolumeColumnWidget()
223 Если (ColumnName == SGeometryCollectionOutlinerColumnID::InitialState)
224   Возвращает Item->MakeInitialStateColumnWidget()
225 Если (ColumnName == SGeometryCollectionOutlinerColumnID::Anchored)
226   Возвращает Item->MakeAnchoredColumnWidget()
227 Если (ColumnName == SGeometryCollectionOutlinerColumnID::Damage)
228   Возвращает Item->MakeDamagesColumnWidget()
229 Если (ColumnName == SGeometryCollectionOutlinerColumnID::DamageThreshold)
230   Возвращает Item->MakeDamageThresholdColumnWidget()
231 Если (ColumnName == SGeometryCollectionOutlinerColumnID::Broken)
232   Возвращает Item->MakeBrokenColumnWidget()
233 Если (ColumnName == SGeometryCollectionOutlinerColumnID::PostBreakTime)
234   Возвращает Item->MakePostBreakTimeColumnWidget()
235 Если (ColumnName == SGeometryCollectionOutlinerColumnID::RemovalTime)
236   Возвращает Item->MakeRemovalTimeColumnWidget()
237 Если (ColumnName == SGeometryCollectionOutlinerColumnID::ImportedCollisions)
238   Возвращает Item->MakeImportedCollisionsColumnWidget()
239 Если (ColumnName == SGeometryCollectionOutlinerColumnID::ConvexCount)
240   Возвращает Item->MakeConvexCountColumnWidget()
241 Если (ColumnName == SGeometryCollectionOutlinerColumnID::TriangleCount)
243   Возвращает Item->MakeTriangleCountColumnWidget()
245 Если (ColumnName == SGeometryCollectionOutlinerColumnID::VertexCount)
247   Возвращает Item->MakeVertexCountColumnWidget()
250 Возвращает Item->MakeEmptyColumnWidget()
```

<a id="sym-220211"></a>

## SGeometryCollectionOutliner::Construct

Plugins/Experimental/ChaosEditor/Source/FractureEditor/Private/SGeometryCollectionOutliner.cpp, строка 253 · function

```
void SGeometryCollectionOutliner::Construct(const FArguments & InArgs)
```

AST · строки 253–278

```
255 Записывает в BoneSelectionChangedDelegate значение InArgs._OnBoneSelectionChanged
256 Записывает в bPerformingSelection значение false
258 Записывает в HeaderRowWidget значение SNew( SHeaderRow ) .Visibility( EVisibility::Visible )
261 Вызывает RegenerateHeader()
263 Операция — ChildSlot [ SAssignNew(TreeView, STreeView<FGeometryCollectionTreeItemPtr>) .TreeItemsSource(reinterpret_cast<FGeometryCollectionTreeItemList*>(&RootNodes)) .OnSelectionChanged(this, &SGeometryCollectionOutliner::OnSelectionChanged) .OnGenerateRow(this, &SGeometryCollectionOutliner::MakeTreeRowWidget) .OnGetChildren(this, &SGeometryCollectionOutliner::OnGetChildren) .OnContextMenuOpening(this, &SGeometryCollectionOutliner::OnOpenContextMenu) .AllowInvisibleItemSelection(true) .ShouldStackHierarchyHeaders(true) .OnGeneratePinnedRow(this, &SGeometryCollectionOutliner::OnGeneratePinnedRowWidget, true) .HighlightParentNodesForSelection(true) .OnSetExpansionRecursive(this, &SGeometryCollectionOutliner::ExpandRecursive) .HeaderRow(HeaderRowWidget) ]
```

<a id="sym-220212"></a>

## SGeometryCollectionOutliner::RegenerateHeader

Plugins/Experimental/ChaosEditor/Source/FractureEditor/Private/SGeometryCollectionOutliner.cpp, строка 280 · function

```
void SGeometryCollectionOutliner::RegenerateHeader()
```

AST · строки 280–412

```
282 Объявляет — constexpr int32 CustomFillWidth = 2.0f;
284 Вызывает HeaderRowWidget->ClearColumns()
286 Вызывает RegenerateRootData()
288 Вызывает HeaderRowWidget->AddColumn( SHeaderRow::Column(SGeometryCollectionOutlinerColumnID::BoneIndex) .DefaultLabel(LOCTEXT("GCOutliner_Column_BoneIndex", "Index")) .FillWidth(2.0f) )
293 Вызывает HeaderRowWidget->AddColumn( SHeaderRow::Column(SGeometryCollectionOutlinerColumnID::BoneName) .DefaultLabel(LOCTEXT("GCOutliner_Column_BoneName", "Name")) .FillWidth(2.0f) )
300 Объявляет — UOutlinerSettings* OutlinerSettings = GetMutableDefault<UOutlinerSettings>();
301 Выбор ветви — switch (OutlinerSettings->ColumnMode)
303   Ветка EOutlinerColumnMode::State
304     Вызывает HeaderRowWidget->AddColumn( SHeaderRow::Column(SGeometryCollectionOutlinerColumnID::InitialState) .DefaultLabel(LOCTEXT("GCOutliner_Column_InitialState", "Initial State")) .DefaultTooltip(LOCTEXT("GCOutliner_Column_InitialState_ToolTip", "Initial state override")) .HAlignHeader(EHorizontalAlignment::HAlign_Center) .FillWidth(CustomFillWidth) )
311     Вызывает HeaderRowWidget->AddColumn( SHeaderRow::Column(SGeometryCollectionOutlinerColumnID::Anchored) .DefaultLabel(LOCTEXT("GCOutliner_Column_Anchored", "Anchored")) .DefaultTooltip(LOCTEXT("GCOutliner_Column_Anchored_ToolTip", "Anchored")) .HAlignHeader(EHorizontalAlignment::HAlign_Center) .FillWidth(CustomFillWidth) )
318     Выходит из ближайшего цикла или switch — break;
320   Ветка EOutlinerColumnMode::Damage
321     Вызывает HeaderRowWidget->AddColumn( SHeaderRow::Column(SGeometryCollectionOutlinerColumnID::Damage) .DefaultLabel(LOCTEXT("GCOutliner_Column_MaxDamage", "Max damage")) .DefaultTooltip(LOCTEXT("GCOutliner_Column_MaxDamage_ToolTip", "Maximum amount of damage recorded ( through collision )")) .HAlignHeader(EHorizontalAlignment::HAlign_Center) .FillWidth(CustomFillWidth) )
328     Вызывает HeaderRowWidget->AddColumn( SHeaderRow::Column(SGeometryCollectionOutlinerColumnID::DamageThreshold) .DefaultLabel(LOCTEXT("GCOutliner_Column_DamageThreshold", "Damage Threshold")) .DefaultTooltip(LOCTEXT("GCOutliner_Column_DamageThreshold_ToolTip", "Current damage threshold ( equivalent to internal strain )")) .HAlignHeader(EHorizontalAlignment::HAlign_Center) .FillWidth(CustomFillWidth) )
335     Вызывает HeaderRowWidget->AddColumn( SHeaderRow::Column(SGeometryCollectionOutlinerColumnID::Broken) .DefaultLabel(LOCTEXT("GCOutliner_Column_Broken", "Broken")) .DefaultTooltip(LOCTEXT("GCOutliner_Column_Broken_ToolTip", "Whether the piece has broken off")) .HAlignHeader(EHorizontalAlignment::HAlign_Center) .FillWidth(1.0) )
342     Выходит из ближайшего цикла или switch — break;
343   Ветка EOutlinerColumnMode::Removal
344     Вызывает HeaderRowWidget->AddColumn( SHeaderRow::Column(SGeometryCollectionOutlinerColumnID::PostBreakTime) .DefaultLabel(LOCTEXT("GCOutliner_Column_PostBreakTime", "Post Break Time")) .DefaultTooltip(LOCTEXT("GCOutliner_Column_PostBreakTime_ToolTip", "Min/Max time after break until removal starts")) .HAlignHeader(EHorizontalAlignment::HAlign_Center) .FillWidth(CustomFillWidth) )
351     Вызывает HeaderRowWidget->AddColumn( SHeaderRow::Column(SGeometryCollectionOutlinerColumnID::RemovalTime) .DefaultLabel(LOCTEXT("GCOutliner_Column_RemovalTime", "Removal Time")) .DefaultTooltip(LOCTEXT("GCOutliner_Column_RemovalTime_ToolTip", "Min/Max time for removal")) .HAlignHeader(EHorizontalAlignment::HAlign_Center) .FillWidth(CustomFillWidth) )
358     Выходит из ближайшего цикла или switch — break;
360   Ветка EOutlinerColumnMode::Collision
361     Вызывает HeaderRowWidget->AddColumn( SHeaderRow::Column(SGeometryCollectionOutlinerColumnID::ConvexCount) .DefaultLabel(LOCTEXT("GCOutliner_Column_ConvexCount", "Convex Count")) .DefaultTooltip(LOCTEXT("GCOutliner_Column_ConvexCount_ToolTip", "Number of convex collisions)")) .HAlignHeader(EHorizontalAlignment::HAlign_Right) .FillWidth(CustomFillWidth) )
368     Вызывает HeaderRowWidget->AddColumn( SHeaderRow::Column(SGeometryCollectionOutlinerColumnID::ImportedCollisions) .DefaultLabel(LOCTEXT("GCOutliner_Column_ImportedCollisions", "Imported Collisions")) .DefaultTooltip(LOCTEXT("GCOutliner_Column_ImportedCollisions_ToolTip", "Status of imported Collision [available, used, nothing])")) .HAlignHeader(EHorizontalAlignment::HAlign_Center) .FillWidth(CustomFillWidth) )
375     Выходит из ближайшего цикла или switch — break;
377   Ветка EOutlinerColumnMode::Size
378     Вызывает HeaderRowWidget->AddColumn( SHeaderRow::Column(SGeometryCollectionOutlinerColumnID::RelativeSize) .DefaultLabel(LOCTEXT("GCOutliner_Column_RelativeSize", "Relative Size")) .DefaultTooltip(LOCTEXT("GCOutliner_Column_RelativeSize_ToolTip", "Relative size ( Used for size specific data )")) .HAlignHeader(EHorizontalAlignment::HAlign_Center) .FillWidth(CustomFillWidth) )
385     Вызывает HeaderRowWidget->AddColumn( SHeaderRow::Column(SGeometryCollectionOutlinerColumnID::Volume) .DefaultLabel(LOCTEXT("GCOutliner_Column_Volume", "Size")) .DefaultTooltip(LOCTEXT("GCOutliner_Column_Volume_ToolTip", "Cube root of bone volume (in cm)")) .HAlignHeader(EHorizontalAlignment::HAlign_Center) .FillWidth(CustomFillWidth) )
392     Выходит из ближайшего цикла или switch — break;
394   Ветка EOutlinerColumnMode::Geometry
395     Вызывает HeaderRowWidget->AddColumn( SHeaderRow::Column(SGeometryCollectionOutlinerColumnID::TriangleCount) .DefaultLabel(LOCTEXT("GCOutliner_Column_TriangleCount", "Triangle Count")) .DefaultTooltip(LOCTEXT("GCOutliner_Column_TriangleCount_ToolTip", "Number of Triangles")) .HAlignHeader(EHorizontalAlignment::HAlign_Center) .FillWidth(CustomFillWidth) )
402     Вызывает HeaderRowWidget->AddColumn( SHeaderRow::Column(SGeometryCollectionOutlinerColumnID::VertexCount) .DefaultLabel(LOCTEXT("GCOutliner_Column_VertexCount", "Vertex Count")) .DefaultTooltip(LOCTEXT("GCOutliner_Column_VertexCount_ToolTip", "Number of Vertices")) .HAlignHeader(EHorizontalAlignment::HAlign_Center) .FillWidth(CustomFillWidth) )
409     Выходит из ближайшего цикла или switch — break;
```

<a id="sym-220213"></a>

## SGeometryCollectionOutliner::RegenerateItems

Plugins/Experimental/ChaosEditor/Source/FractureEditor/Private/SGeometryCollectionOutliner.cpp, строка 414 · function

```
void SGeometryCollectionOutliner::RegenerateItems()
```

AST · строки 414–418

```
416 Вызывает RegenerateRootData()
417 Вызывает TreeView->RebuildList()
```

<a id="sym-220214"></a>

## SGeometryCollectionOutliner::RegenerateRootData

Plugins/Experimental/ChaosEditor/Source/FractureEditor/Private/SGeometryCollectionOutliner.cpp, строка 420 · function

```
void SGeometryCollectionOutliner::RegenerateRootData()
```

AST · строки 420–429

```
422 Перебор — for (TSharedPtr<FGeometryCollectionTreeItemComponent> RootNode : RootNodes)
424   Если (RootNode)
426     Вызывает RootNode->GenerateDataCollection()
```

<a id="sym-220215"></a>

## SGeometryCollectionOutliner::MakeTreeRowWidget

Plugins/Experimental/ChaosEditor/Source/FractureEditor/Private/SGeometryCollectionOutliner.cpp, строка 431 · function

```
TSharedRef<ITableRow> SGeometryCollectionOutliner::MakeTreeRowWidget(FGeometryCollectionTreeItemPtr InItem,const TSharedRef<STableViewBase> & InOwnerTable)
```

Возвращает результат InItem->MakeTreeRowWidget с аргументами InOwnerTable. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 431–434

```
433 Возвращает InItem->MakeTreeRowWidget(InOwnerTable)
```

<a id="sym-220216"></a>

## SGeometryCollectionOutliner::OnGeneratePinnedRowWidget

Plugins/Experimental/ChaosEditor/Source/FractureEditor/Private/SGeometryCollectionOutliner.cpp, строка 436 · function

```
TSharedRef<ITableRow> SGeometryCollectionOutliner::OnGeneratePinnedRowWidget(FGeometryCollectionTreeItemPtr InItem,const TSharedRef<STableViewBase> & InOwnerTable,bool bPinned)
```

Возвращает результат InItem->MakeTreeRowWidget с аргументами InOwnerTable, true. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 436–439

```
438 Возвращает InItem->MakeTreeRowWidget(InOwnerTable, true)
```

<a id="sym-220217"></a>

## SGeometryCollectionOutliner::OnGetChildren

Plugins/Experimental/ChaosEditor/Source/FractureEditor/Private/SGeometryCollectionOutliner.cpp, строка 441 · function

```
void SGeometryCollectionOutliner::OnGetChildren(FGeometryCollectionTreeItemPtr InItem,TArray<FGeometryCollectionTreeItemPtr> & OutChildren)
```

Передаёт управление InItem->GetChildren с аргументами OutChildren. Сам вызов записан как отдельная инструкция.

AST · строки 441–444

```
443 Вызывает InItem->GetChildren(OutChildren)
```

<a id="sym-220218"></a>

## SGeometryCollectionOutliner::OnOpenContextMenu

Plugins/Experimental/ChaosEditor/Source/FractureEditor/Private/SGeometryCollectionOutliner.cpp, строка 446 · function

```
TSharedPtr<SWidget> SGeometryCollectionOutliner::OnOpenContextMenu()
```

AST · строки 446–468

```
448 Объявляет — FGeometryCollectionTreeItemList SelectedItems;
449 Вызывает TreeView->GetSelectedItems(SelectedItems)
451 Если (SelectedItems.Num())
453   Объявляет — UToolMenus* ToolMenus = UToolMenus::Get();
454   Объявляет — static const FName MenuName = "SGeometryCollectionOutliner.GeometryCollectionOutlinerContextMenu";
455   Если (!ToolMenus->IsMenuRegistered(MenuName))
457     Вызывает ToolMenus->RegisterMenu(MenuName)
461   Объявляет — FToolMenuContext Context;
462   Объявляет — UToolMenu* Menu = ToolMenus->GenerateMenu(MenuName, Context);
463   Вызывает SelectedItems[0]->GenerateContextMenu(Menu, *this)
464   Возвращает ToolMenus->GenerateWidget(Menu)
467 Возвращает TSharedPtr<SWidget>()
```

<a id="sym-220219"></a>

## SGeometryCollectionOutliner::UpdateGeometryCollection

Plugins/Experimental/ChaosEditor/Source/FractureEditor/Private/SGeometryCollectionOutliner.cpp, строка 470 · function

```
void SGeometryCollectionOutliner::UpdateGeometryCollection()
```

AST · строки 470–474

```
472 Вызывает TreeView->RequestTreeRefresh()
473 Вызывает ExpandAll()
```

<a id="sym-220220"></a>

## SGeometryCollectionOutliner::SetComponents

Plugins/Experimental/ChaosEditor/Source/FractureEditor/Private/SGeometryCollectionOutliner.cpp, строка 476 · function

```
void SGeometryCollectionOutliner::SetComponents(const TArray<UGeometryCollectionComponent * > & InNewComponents)
```

AST · строки 476–505

```
480 Объявляет — TGuardValue<bool> ExternalSelectionGuard(bPerformingSelection, true);
481 Вызывает TreeView->ClearSelection()
484 Перебор — for (TSharedPtr<FGeometryCollectionTreeItemComponent>& RootNode : RootNodes)
486   Если (RootNode)
488     Вызывает RootNode->Invalidate()
491 Вызывает RootNodes.Empty()
493 Перебор — for (UGeometryCollectionComponent* Component : InNewComponents)
495   Если (Component->GetRestCollection() && IsValidChecked(Component->GetRestCollection()))
497     Вызывает RootNodes.Add(MakeShared<FGeometryCollectionTreeItemComponent>(Component, TreeView))
498     Объявляет — TArray<int32> SelectedBones = Component->GetSelectedBones();
499     Вызывает SetBoneSelection(Component, SelectedBones, false)
503 Вызывает TreeView->RequestTreeRefresh()
504 Вызывает ExpandAll()
```

<a id="sym-220221"></a>

## SGeometryCollectionOutliner::ExpandAll

Plugins/Experimental/ChaosEditor/Source/FractureEditor/Private/SGeometryCollectionOutliner.cpp, строка 507 · function

```
void SGeometryCollectionOutliner::ExpandAll()
```

AST · строки 507–513

```
509 Перебор — for (TSharedPtr<FGeometryCollectionTreeItemComponent> ItemPtr : RootNodes)
511   Вызывает ItemPtr->ExpandAll()
```

<a id="sym-220222"></a>

## SGeometryCollectionOutliner::ExpandRecursive

Plugins/Experimental/ChaosEditor/Source/FractureEditor/Private/SGeometryCollectionOutliner.cpp, строка 515 · function

```
void SGeometryCollectionOutliner::ExpandRecursive(TSharedPtr<FGeometryCollectionTreeItem> ItemPtr,bool bInExpansionState) const
```

AST · строки 515–525

```
517 Вызывает TreeView->SetItemExpansion(ItemPtr, bInExpansionState)
519 Объявляет — FGeometryCollectionTreeItemList ItemChildren;
520 Вызывает ItemPtr->GetChildren(ItemChildren)
521 Перебор — for (auto& Child : ItemChildren)
523   Вызывает ExpandRecursive(Child, bInExpansionState)
```

<a id="sym-220223"></a>

## SGeometryCollectionOutliner::SetHistogramSelection

Plugins/Experimental/ChaosEditor/Source/FractureEditor/Private/SGeometryCollectionOutliner.cpp, строка 527 · function

```
void SGeometryCollectionOutliner::SetHistogramSelection(UGeometryCollectionComponent * RootComponent,TArray<int32> & SelectedBones)
```

AST · строки 527–542

```
530 Перебор — for (TSharedPtr<FGeometryCollectionTreeItemComponent> RootNode : RootNodes)
532   Если (RootNode->GetComponent() == RootComponent)
535     Вызывает RootNode->SetHistogramSelection(SelectedBones)
536     Вызывает RootNode->RegenerateChildren()
537     Вызывает TreeView->RequestTreeRefresh()
538     Вызывает ExpandAll()
539     Завершает вызов без значения
```

<a id="sym-220224"></a>

## SGeometryCollectionOutliner::GetBoneSelectionCount

Plugins/Experimental/ChaosEditor/Source/FractureEditor/Private/SGeometryCollectionOutliner.cpp, строка 544 · function

```
int32 SGeometryCollectionOutliner::GetBoneSelectionCount() const
```

AST · строки 544–547

```
546 Возвращает TreeView->GetSelectedItems().Num()
```

<a id="sym-220225"></a>

## SGeometryCollectionOutliner::GetBoneDisplayedCount

Plugins/Experimental/ChaosEditor/Source/FractureEditor/Private/SGeometryCollectionOutliner.cpp, строка 549 · function

```
int32 SGeometryCollectionOutliner::GetBoneDisplayedCount() const
```

Возвращает результат TreeView->GetNumGeneratedChildren без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 549–552

```
551 Возвращает TreeView->GetNumGeneratedChildren()
```

<a id="sym-220226"></a>

## SGeometryCollectionOutliner::SetBoneSelection

Plugins/Experimental/ChaosEditor/Source/FractureEditor/Private/SGeometryCollectionOutliner.cpp, строка 554 · function

```
void SGeometryCollectionOutliner::SetBoneSelection(UGeometryCollectionComponent * RootComponent,const TArray<int32> & InSelection,bool bClearCurrentSelection,int32 FocusBoneIdx)
```

AST · строки 554–587

```
556 Объявляет — TGuardValue<bool> ExternalSelectionGuard(bPerformingSelection, true);
558 Если (bClearCurrentSelection)
560   Вызывает TreeView->ClearSelection()
563 Объявляет — bool bFirstSelection = true;
565 Объявляет — FGeometryCollectionTreeItemList NewSelection;
566 Перебор — for(auto& RootNode : RootNodes)
568   Если (RootNode->GetComponent() == RootComponent)
570     Перебор — for(int32 BoneIndex : InSelection)
572       Объявляет — FGeometryCollectionTreeItemPtr Item = RootNode->GetItemFromBoneIndex(BoneIndex);
573       Если (ensure(Item.IsValid()))
575         Если (bFirstSelection && FocusBoneIdx == BoneIndex)
577           Вызывает TreeView->RequestScrollIntoView(Item)
578           Записывает в bFirstSelection значение false
580         Вызывает NewSelection.Add(Item)
583     Выходит из ближайшего цикла или switch — break;
586 Вызывает TreeView->SetItemSelection(NewSelection, true)
```

<a id="sym-220227"></a>

## SGeometryCollectionOutliner::OnSelectionChanged

Plugins/Experimental/ChaosEditor/Source/FractureEditor/Private/SGeometryCollectionOutliner.cpp, строка 589 · function

```
void SGeometryCollectionOutliner::OnSelectionChanged(FGeometryCollectionTreeItemPtr Item,ESelectInfo::Type SelectInfo)
```

AST · строки 589–633

```
592 Если (!Item || !IsValid(Item->GetComponent()))
594   Завершает вызов без значения
597 Если (!bPerformingSelection && BoneSelectionChangedDelegate.IsBound())
599   Объявляет — TMap<UGeometryCollectionComponent*, TArray<int32>> ComponentToBoneSelectionMap;
601   Вызывает ComponentToBoneSelectionMap.Reserve(RootNodes.Num())
604   Перебор — for (auto& Root : RootNodes)
606     Вызывает ComponentToBoneSelectionMap.Add(Root->GetComponent(), TArray<int32>())
609   Если (Item == nullptr)
611     Вызывает TreeView->ClearSelection()
614   Объявляет — FGeometryCollectionTreeItemList SelectedItems;
615   Вызывает TreeView->GetSelectedItems(SelectedItems)
617   Объявляет — FScopedTransaction Transaction(FractureTransactionContexts::SelectBoneContext, LOCTEXT("SelectGeometryCollectionBoneTransaction", "Select Bone"), Item != nullptr ? Item->GetComponent() : nullptr);
618   Перебор — for(auto& SelectedItem : SelectedItems)
620     Если (SelectedItem->GetBoneIndex() != INDEX_NONE)
622       Объявляет — TArray<int32>& SelectedBones = ComponentToBoneSelectionMap.FindChecked(SelectedItem->GetComponent());
623       Вызывает SelectedBones.Add(SelectedItem->GetBoneIndex())
624       Вызывает SelectedItem->GetComponent()->Modify()
628   Перебор — for (auto& SelectionPair : ComponentToBoneSelectionMap)
630     Вызывает BoneSelectionChangedDelegate.Execute(SelectionPair.Key, SelectionPair.Value)
```

<a id="sym-220228"></a>

## SGeometryCollectionOutliner::SetInitialDynamicState

Plugins/Experimental/ChaosEditor/Source/FractureEditor/Private/SGeometryCollectionOutliner.cpp, строка 635 · function

```
void SGeometryCollectionOutliner::SetInitialDynamicState(int32 InDynamicState)
```

AST · строки 635–639

```
637 Вызывает UFractureToolSetInitialDynamicState::SetSelectedInitialDynamicState(InDynamicState)
638 Вызывает RegenerateItems()
```

<a id="sym-220229"></a>

## SGeometryCollectionOutliner::SetAnchored

Plugins/Experimental/ChaosEditor/Source/FractureEditor/Private/SGeometryCollectionOutliner.cpp, строка 641 · function

```
void SGeometryCollectionOutliner::SetAnchored(bool bAnchored)
```

AST · строки 641–664

```
644 Объявляет — TSet<UGeometryCollectionComponent*> GeomCompSelection;
645 Вызывает UFractureToolSetInitialDynamicState::GetSelectedGeometryCollectionComponents(GeomCompSelection)
646 Перебор — for (UGeometryCollectionComponent* GeometryCollectionComponent : GeomCompSelection)
648   Объявляет — FGeometryCollectionEdit GCEdit = GeometryCollectionComponent->EditRestCollection(GeometryCollection::EEditUpdate::RestPhysics, true /*bShapeIsUnchanged*/);
649   Если (UGeometryCollection* GCObject = GCEdit.GetRestCollection())
651     Объявляет — TSharedPtr<FGeometryCollection, ESPMode::ThreadSafe> GeometryCollectionPtr = GCObject->GetGeometryCollection();
652     Если (FGeometryCollection* GeometryCollection = GeometryCollectionPtr.Get())
654       Объявляет — Chaos::Facades::FCollectionAnchoringFacade AnchoringFacade(*GeometryCollection);
655       Если (!AnchoringFacade.HasAnchoredAttribute())
657         Вызывает AnchoringFacade.AddAnchoredAttribute()
659       Вызывает AnchoringFacade.SetAnchored(GeometryCollectionComponent->GetSelectedBones(), bAnchored)
663 Вызывает RegenerateItems()
```

<a id="sym-220230"></a>

## FGeometryCollectionItemDataFacade::FGeometryCollectionItemDataFacade

Plugins/Experimental/ChaosEditor/Source/FractureEditor/Private/SGeometryCollectionOutliner.cpp, строка 671 · function

```
FGeometryCollectionItemDataFacade::FGeometryCollectionItemDataFacade(FManagedArrayCollection & InCollection)
```

AST · строки 671–691

```
672 Инициализирует — : DataCollection(InCollection) , BoneNameAttribute(InCollection, "BoneName", DataCollectionGroup) , LevelAttribute(InCollection, "Level", DataCollectionGroup) , VisibleAttribute(InCollection, "Visible", DataCollectionGroup) , InitialStateAttribute(InCollection, "InitialState", DataCollectionGroup) , RelativeSizeAttribute(InCollection, "RelativeSize", DataCollectionGroup) , VolumetricUnitAttribute(InCollection, "VolumetricUnit", DataCollectionGroup) , AnchoredAttribute(InCollection, "Anchored", DataCollectionGroup) , DamageAttribute(InCollection, "Damage", DataCollectionGroup) , DamageThresholdAttribute(InCollection, "DamageThreshold", DataCollectionGroup) , BrokenStateAttribute(InCollection, "BrokenState", DataCollectionGroup) , RemoveOnBreakAttribute(InCollection, "RemoveOnBreak", DataCollectionGroup) , SimulationTypeAttribute(InCollection, "SimulationType", DataCollectionGroup) , HasSourceCollisionAttribute(InCollection, "HasSourceCollision", DataCollectionGroup) , SourceCollisionUsedAttribute(InCollection, "SourceCollisionUsed", DataCollectionGroup) , ConvexCountAttribute(InCollection, "ConvexCount", DataCollectionGroup) , TriangleCountAttribute(InCollection, "TriangleCount", DataCollectionGroup) , VertexCountAttribute(InCollection, "VertexCount", DataCollectionGroup)
690 Пустое тело функции.
```

<a id="sym-220231"></a>

## GetAttributeValue

Plugins/Experimental/ChaosEditor/Source/FractureEditor/Private/SGeometryCollectionOutliner.cpp, строка 694 · function

```
T GetAttributeValue(const TManagedArrayAccessor<T> & Attribute,int32 Index,T Default)
```

AST · строки 694–697

```
696 Возвращает (Attribute.IsValid()) ? Attribute.Get()[Index] : Default
```

<a id="sym-220232"></a>

## FGeometryCollectionItemDataFacade::IsValidBoneIndex

Plugins/Experimental/ChaosEditor/Source/FractureEditor/Private/SGeometryCollectionOutliner.cpp, строка 699 · function

```
bool FGeometryCollectionItemDataFacade::IsValidBoneIndex(int32 BoneIndex) const
```

AST · строки 699–702

```
701 Возвращает BoneIndex >= 0 && BoneIndex < BoneNameAttribute.Num()
```

<a id="sym-220233"></a>

## FGeometryCollectionItemDataFacade::GetBoneCount

Plugins/Experimental/ChaosEditor/Source/FractureEditor/Private/SGeometryCollectionOutliner.cpp, строка 704 · function

```
int32 FGeometryCollectionItemDataFacade::GetBoneCount() const
```

Возвращает результат BoneNameAttribute.Num без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 704–707

```
706 Возвращает BoneNameAttribute.Num()
```

<a id="sym-220234"></a>

## FGeometryCollectionItemDataFacade::GetBoneName

Plugins/Experimental/ChaosEditor/Source/FractureEditor/Private/SGeometryCollectionOutliner.cpp, строка 709 · function

```
FString FGeometryCollectionItemDataFacade::GetBoneName(int32 Index) const
```

AST · строки 709–712

```
711 Возвращает GetAttributeValue(BoneNameAttribute, Index, FString())
```

<a id="sym-220235"></a>

## FGeometryCollectionItemDataFacade::GetRelativeSize

Plugins/Experimental/ChaosEditor/Source/FractureEditor/Private/SGeometryCollectionOutliner.cpp, строка 714 · function

```
float FGeometryCollectionItemDataFacade::GetRelativeSize(int32 Index) const
```

Возвращает результат GetAttributeValue с аргументами RelativeSizeAttribute, Index, 0.0f. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 714–717

```
716 Возвращает GetAttributeValue(RelativeSizeAttribute, Index, 0.0f)
```

<a id="sym-220236"></a>

## FGeometryCollectionItemDataFacade::GetVolumetricUnit

Plugins/Experimental/ChaosEditor/Source/FractureEditor/Private/SGeometryCollectionOutliner.cpp, строка 719 · function

```
float FGeometryCollectionItemDataFacade::GetVolumetricUnit(int32 Index) const
```

Возвращает результат GetAttributeValue с аргументами VolumetricUnitAttribute, Index, 0.0f. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 719–722

```
721 Возвращает GetAttributeValue(VolumetricUnitAttribute, Index, 0.0f)
```

<a id="sym-220237"></a>

## FGeometryCollectionItemDataFacade::GetInitialState

Plugins/Experimental/ChaosEditor/Source/FractureEditor/Private/SGeometryCollectionOutliner.cpp, строка 723 · function

```
int32 FGeometryCollectionItemDataFacade::GetInitialState(int32 Index) const
```

Возвращает результат GetAttributeValue с аргументами InitialStateAttribute, Index, 0. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 723–726

```
725 Возвращает GetAttributeValue(InitialStateAttribute, Index, 0)
```

<a id="sym-220238"></a>

## FGeometryCollectionItemDataFacade::IsAnchored

Plugins/Experimental/ChaosEditor/Source/FractureEditor/Private/SGeometryCollectionOutliner.cpp, строка 727 · function

```
bool FGeometryCollectionItemDataFacade::IsAnchored(int32 Index) const
```

Возвращает результат GetAttributeValue с аргументами AnchoredAttribute, Index, false. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 727–730

```
729 Возвращает GetAttributeValue(AnchoredAttribute, Index, false)
```

<a id="sym-220239"></a>

## FGeometryCollectionItemDataFacade::GetDamage

Plugins/Experimental/ChaosEditor/Source/FractureEditor/Private/SGeometryCollectionOutliner.cpp, строка 731 · function

```
float FGeometryCollectionItemDataFacade::GetDamage(int32 Index) const
```

Возвращает результат GetAttributeValue с аргументами DamageAttribute, Index, 0.0f. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 731–734

```
733 Возвращает GetAttributeValue(DamageAttribute, Index, 0.0f)
```

<a id="sym-220240"></a>

## FGeometryCollectionItemDataFacade::GetDamageThreshold

Plugins/Experimental/ChaosEditor/Source/FractureEditor/Private/SGeometryCollectionOutliner.cpp, строка 735 · function

```
float FGeometryCollectionItemDataFacade::GetDamageThreshold(int32 Index) const
```

Возвращает результат GetAttributeValue с аргументами DamageThresholdAttribute, Index, 0.0f. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 735–738

```
737 Возвращает GetAttributeValue(DamageThresholdAttribute, Index, 0.0f)
```

<a id="sym-220241"></a>

## FGeometryCollectionItemDataFacade::IsBroken

Plugins/Experimental/ChaosEditor/Source/FractureEditor/Private/SGeometryCollectionOutliner.cpp, строка 739 · function

```
bool FGeometryCollectionItemDataFacade::IsBroken(int32 Index) const
```

Возвращает результат GetAttributeValue с аргументами BrokenStateAttribute, Index, false. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 739–742

```
741 Возвращает GetAttributeValue(BrokenStateAttribute, Index, false)
```

<a id="sym-220242"></a>

## FGeometryCollectionItemDataFacade::GetRemoveOnBreakData

Plugins/Experimental/ChaosEditor/Source/FractureEditor/Private/SGeometryCollectionOutliner.cpp, строка 743 · function

```
FRemoveOnBreakData FGeometryCollectionItemDataFacade::GetRemoveOnBreakData(int32 Index) const
```

Возвращает результат GetAttributeValue с аргументами RemoveOnBreakAttribute, Index, FRemoveOnBreakData::DisabledPackedData. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 743–746

```
745 Возвращает GetAttributeValue(RemoveOnBreakAttribute, Index, FRemoveOnBreakData::DisabledPackedData)
```

<a id="sym-220243"></a>

## FGeometryCollectionItemDataFacade::HasSourceCollision

Plugins/Experimental/ChaosEditor/Source/FractureEditor/Private/SGeometryCollectionOutliner.cpp, строка 747 · function

```
bool FGeometryCollectionItemDataFacade::HasSourceCollision(int32 Index) const
```

Возвращает результат GetAttributeValue с аргументами HasSourceCollisionAttribute, Index, false. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 747–750

```
749 Возвращает GetAttributeValue(HasSourceCollisionAttribute, Index, false)
```

<a id="sym-220244"></a>

## FGeometryCollectionItemDataFacade::IsSourceCollisionUsed

Plugins/Experimental/ChaosEditor/Source/FractureEditor/Private/SGeometryCollectionOutliner.cpp, строка 751 · function

```
bool FGeometryCollectionItemDataFacade::IsSourceCollisionUsed(int32 Index) const
```

Возвращает результат GetAttributeValue с аргументами SourceCollisionUsedAttribute, Index, false. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 751–754

```
753 Возвращает GetAttributeValue(SourceCollisionUsedAttribute, Index, false)
```

<a id="sym-220245"></a>

## FGeometryCollectionItemDataFacade::GetConvexCount

Plugins/Experimental/ChaosEditor/Source/FractureEditor/Private/SGeometryCollectionOutliner.cpp, строка 756 · function

```
int32 FGeometryCollectionItemDataFacade::GetConvexCount(int32 Index) const
```

Возвращает результат GetAttributeValue с аргументами ConvexCountAttribute, Index, 0. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 756–759

```
758 Возвращает GetAttributeValue(ConvexCountAttribute, Index, 0)
```

<a id="sym-220246"></a>

## FGeometryCollectionItemDataFacade::GetTriangleCount

Plugins/Experimental/ChaosEditor/Source/FractureEditor/Private/SGeometryCollectionOutliner.cpp, строка 761 · function

```
int32 FGeometryCollectionItemDataFacade::GetTriangleCount(int32 Index) const
```

Возвращает результат GetAttributeValue с аргументами TriangleCountAttribute, Index, 0. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 761–764

```
763 Возвращает GetAttributeValue(TriangleCountAttribute, Index, 0)
```

<a id="sym-220247"></a>

## FGeometryCollectionItemDataFacade::GetVertexCount

Plugins/Experimental/ChaosEditor/Source/FractureEditor/Private/SGeometryCollectionOutliner.cpp, строка 766 · function

```
int32 FGeometryCollectionItemDataFacade::GetVertexCount(int32 Index) const
```

Возвращает результат GetAttributeValue с аргументами VertexCountAttribute, Index, 0. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 766–769

```
768 Возвращает GetAttributeValue(VertexCountAttribute, Index, 0)
```

<a id="sym-220248"></a>

## FGeometryCollectionItemDataFacade::FillFromGeometryCollectionComponent

Plugins/Experimental/ChaosEditor/Source/FractureEditor/Private/SGeometryCollectionOutliner.cpp, строка 771 · function

```
void FGeometryCollectionItemDataFacade::FillFromGeometryCollectionComponent(const UGeometryCollectionComponent & GeometryCollectionComponent,EOutlinerColumnMode ColumnMode)
```

AST · строки 771–951

```
773 Объявляет — const UGeometryCollection* RestCollection = GeometryCollectionComponent.GetRestCollection();
774 Если (RestCollection && IsValidChecked(RestCollection))
776   Объявляет — TSharedPtr<const FGeometryCollection, ESPMode::ThreadSafe> GeometryCollectionPtr = RestCollection->GetGeometryCollection();
777   Объявляет — const FGeometryCollection& GeometryCollection = *GeometryCollectionPtr;
779   Объявляет — const int32 GCNumElements = GeometryCollection.NumElements(FGeometryCollection::TransformGroup);
781   Вызывает DataCollection.AddGroup(DataCollectionGroup)
782   Вызывает DataCollection.AddElements(GCNumElements, DataCollectionGroup)
785   Объявляет — TManagedArrayAccessor<FString> GCBoneNameAttribute(GeometryCollection, "BoneName", FGeometryCollection::TransformGroup);
786   Если (GCBoneNameAttribute.IsValid())
788     Вызывает BoneNameAttribute.Copy(GCBoneNameAttribute)
793   Объявляет — TManagedArrayAccessor<int32> GCLevelAttribute(GeometryCollection, "Level", FGeometryCollection::TransformGroup);
794   Если (GCLevelAttribute.IsValid())
796     Вызывает LevelAttribute.Copy(GCLevelAttribute)
799   Объявляет — const TManagedArrayAccessor<int32> GCSimulationTypeAttribute(GeometryCollection, "SimulationType", FGeometryCollection::TransformGroup);
800   Если (GCSimulationTypeAttribute.IsValid())
802     Вызывает SimulationTypeAttribute.Copy(GCSimulationTypeAttribute)
805   Объявляет — TManagedArray<bool>& Visible = VisibleAttribute.Add();
806   Цикл — for (int32 Index = 0; Index < GCNumElements; Index++)
808     Записывает в Visible[Index] значение GeometryCollection.IsVisible(Index)
811   Если (ColumnMode == EOutlinerColumnMode::State)
813     Объявляет — const TManagedArrayAccessor<int32> GCInitialStateAttribute(GeometryCollection, "InitialDynamicState", FGeometryCollection::TransformGroup);
814     Если (GCInitialStateAttribute.IsValid())
816       Вызывает InitialStateAttribute.Copy(GCInitialStateAttribute)
819     Объявляет — const TManagedArrayAccessor<bool> GCAnchoredAttribute(GeometryCollection, "Anchored", FGeometryCollection::TransformGroup);
820     Если (GCAnchoredAttribute.IsValid())
822       Вызывает AnchoredAttribute.Copy(GCAnchoredAttribute)
825   Иначе
825     Если (ColumnMode == EOutlinerColumnMode::Size)
827       Объявляет — const TManagedArrayAccessor<float> GCRelativeSizeAttribute(GeometryCollection, "Size", FGeometryCollection::TransformGroup);
828       Если (GCRelativeSizeAttribute.IsValid())
830         Вызывает RelativeSizeAttribute.Copy(GCRelativeSizeAttribute)
833       Объявляет — const TManagedArrayAccessor<float> GCVolumeAttribute(GeometryCollection, "Volume", FGeometryCollection::TransformGroup);
834       Если (GCVolumeAttribute.IsValid())
836         Вызывает VolumetricUnitAttribute.Copy(GCVolumeAttribute)
838         Объявляет — TManagedArray<float>& VolumetricUnit = VolumetricUnitAttribute.Modify();
839         Цикл — for (int32 Index = 0; Index < VolumetricUnit.Num(); Index++)
841           Записывает в VolumetricUnit[Index] значение FMath::Pow(VolumetricUnit[Index], 1.0/3.0)
845     Иначе
845       Если (ColumnMode == EOutlinerColumnMode::Damage)
847         Если (const FDamageCollector* Collector = GeometryCollectionComponent.GetRunTimeDataCollector())
849           Объявляет — TManagedArray<float>& Damage = DamageAttribute.Add();
850           Объявляет — TManagedArray<float>& DamageThreshold = DamageThresholdAttribute.Add();
851           Объявляет — TManagedArray<bool>& BrokenState = BrokenStateAttribute.Add();
852           Цикл — for (int32 Index = 0; Index < GCNumElements; Index++)
854             Объявляет — const FDamageCollector::FDamageData& DamageData = (*Collector)[Index];
855             Записывает в Damage[Index] значение DamageData.MaxDamages
856             Записывает в DamageThreshold[Index] значение DamageData.DamageThreshold
857             Записывает в BrokenState[Index] значение DamageData.bIsBroken
861       Иначе
861         Если (ColumnMode == EOutlinerColumnMode::Collision)
863           Объявляет — const TManagedArrayAccessor<Chaos::FImplicitObjectPtr> GCSourceCollisionAttribute(GeometryCollection, FGeometryCollection::ExternalCollisionsAttribute, FGeometryCollection::TransformGroup);
864           Если (GCSourceCollisionAttribute.IsValid())
866             Объявляет — const TManagedArray<Chaos::FImplicitObjectPtr>& GCSourceCollision = GCSourceCollisionAttribute.Get();
867             Объявляет — TManagedArray<bool>& HasSourceCollision = HasSourceCollisionAttribute.Add();
868             Объявляет — TManagedArray<bool>& SourceCollisionUsed = SourceCollisionUsedAttribute.Add();
870             Цикл — for (int32 Index = 0; Index < GCNumElements; Index++)
872               Записывает в HasSourceCollision[Index] значение (GCSourceCollision[Index] != nullptr)
873               Записывает в SourceCollisionUsed[Index] значение RestCollection->bImportCollisionFromSource
877           Объявляет — TManagedArrayAccessor<TSet<int32>> GCTransformToConvexIndicesAttribute(GeometryCollection, "TransformToConvexIndices", FGeometryCollection::TransformGroup);
878           Объявляет — TManagedArray<int32>& ConvexCountArray = ConvexCountAttribute.Add();
879           Вызывает ConvexCountAttribute.Fill(0)
881           Если (GCTransformToConvexIndicesAttribute.IsValid())
883             Объявляет — const TManagedArray<TSet<int32>>& GCTransformToConvexIndices = GCTransformToConvexIndicesAttribute.Get();
885             Объявляет — Chaos::Facades::FCollectionHierarchyFacade HierarchyFacade(GeometryCollection);
886             Объявляет — const TArray<int32> TransformIndices = HierarchyFacade.GetTransformArrayInDepthFirstOrder();
888             Перебор — for (int32 TransformIndex: TransformIndices)
890               Объявляет — const int32 ConvexCount = GCTransformToConvexIndices[TransformIndex].Num();
891               Если (ConvexCount > 0)
893                 Записывает в ConvexCountArray[TransformIndex] значение ConvexCount
897               Объявляет — int32 ParentTransformIndex = GeometryCollection.Parent[TransformIndex];
898               Если (ParentTransformIndex != INDEX_NONE)
901                 Объявляет — const int32 ParentConvexCount = GCTransformToConvexIndices[ParentTransformIndex].Num();
902                 Если (ParentConvexCount == 0)
905                   Обновляет ConvexCountArray[ParentTransformIndex] операцией -= с FMath::Abs(ConvexCountArray[TransformIndex])
911         Иначе
911           Если (ColumnMode == EOutlinerColumnMode::Removal)
913             Объявляет — const TManagedArrayAccessor<FVector4f> GCRemoveOnBreakAttribute(GeometryCollection, "RemoveOnBreak", FGeometryCollection::TransformGroup);
914             Если (GCRemoveOnBreakAttribute.IsValid())
916               Вызывает RemoveOnBreakAttribute.Copy(GCRemoveOnBreakAttribute)
919           Иначе
919             Если (ColumnMode == EOutlinerColumnMode::Geometry)
921               Объявляет — const TManagedArrayAccessor<int32> GCTransformToGeometryIndexAttribute(GeometryCollection, "TransformToGeometryIndex", FGeometryCollection::TransformGroup);
922               Объявляет — const TManagedArrayAccessor<int32> GCGeoVertexCountAttribute(GeometryCollection, "VertexCount", FGeometryCollection::GeometryGroup);
923               Объявляет — const TManagedArrayAccessor<int32> GCGeoFaceCountAttribute(GeometryCollection, "FaceCount", FGeometryCollection::GeometryGroup);
924               Если (GCTransformToGeometryIndexAttribute.IsValid() && GCGeoVertexCountAttribute.IsValid() && GCGeoFaceCountAttribute.IsValid() && GCSimulationTypeAttribute.IsValid())
926                 Объявляет — TManagedArray<int32>& VertexCountArray = VertexCountAttribute.Add();
927                 Объявляет — TManagedArray<int32>& TriangleCountArray = TriangleCountAttribute.Add();
929                 Объявляет — Chaos::Facades::FCollectionHierarchyFacade HierarchyFacade(GeometryCollection);
930                 Объявляет — const TArray<int32> TransformIndices = HierarchyFacade.GetTransformArrayInDepthFirstOrder();
932                 Перебор — for (int32 TransformIndex : TransformIndices)
934                   Объявляет — int32 GeometryIndex = GCTransformToGeometryIndexAttribute[TransformIndex];
935                   Если (GCSimulationTypeAttribute[TransformIndex] == FGeometryCollection::ESimulationTypes::FST_Rigid)
937                     Записывает в VertexCountArray[TransformIndex] значение GCGeoVertexCountAttribute[GeometryIndex]
938                     Записывает в TriangleCountArray[TransformIndex] значение GCGeoFaceCountAttribute[GeometryIndex]
941                   Объявляет — int32 ParentTransformIndex = GeometryCollection.Parent[TransformIndex];
942                   Если (ParentTransformIndex != INDEX_NONE)
944                     Обновляет VertexCountArray[ParentTransformIndex] операцией -= с FMath::Abs(VertexCountArray[TransformIndex])
945                     Обновляет TriangleCountArray[ParentTransformIndex] операцией -= с FMath::Abs(TriangleCountArray[TransformIndex])
```

<a id="sym-220249"></a>

## FGeometryCollectionTreeItemComponent::MakeTreeRowWidget

Plugins/Experimental/ChaosEditor/Source/FractureEditor/Private/SGeometryCollectionOutliner.cpp, строка 955 · function

```
TSharedRef<ITableRow> FGeometryCollectionTreeItemComponent::MakeTreeRowWidget(const TSharedRef<STableViewBase> & InOwnerTable,bool bNoExtraColumn)
```

AST · строки 955–965

```
957 Объявляет — FString ActorName = Component.IsValid()? Component->GetOwner()->GetActorLabel(): FString();
958 Объявляет — FString ComponentName = Component.IsValid()? Component->GetClass()->GetFName().ToString() : FString();
960 Возвращает SNew(STableRow<FGeometryCollectionTreeItemPtr>, InOwnerTable) .Content() [ SNew(STextBlock).Text(FText::FromString(ActorName + '.' + ComponentName)) ]
```

<a id="sym-220250"></a>

## FGeometryCollectionTreeItemComponent::GetChildren

Plugins/Experimental/ChaosEditor/Source/FractureEditor/Private/SGeometryCollectionOutliner.cpp, строка 967 · function

```
void FGeometryCollectionTreeItemComponent::GetChildren(FGeometryCollectionTreeItemList & OutChildren)
```

Выполняет присваивание OutChildren из ChildItems. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 967–970

```
969 Записывает в OutChildren значение ChildItems
```

<a id="sym-220251"></a>

## FGeometryCollectionTreeItemComponent::GetItemFromBoneIndex

Plugins/Experimental/ChaosEditor/Source/FractureEditor/Private/SGeometryCollectionOutliner.cpp, строка 972 · function

```
FGeometryCollectionTreeItemPtr FGeometryCollectionTreeItemComponent::GetItemFromBoneIndex(int32 BoneIndex) const
```

Возвращает результат ItemsByBoneIndex.FindRef с аргументами BoneIndex. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 972–975

```
974 Возвращает ItemsByBoneIndex.FindRef(BoneIndex)
```

<a id="sym-220252"></a>

## FGeometryCollectionTreeItemComponent::GetChildrenForBone

Plugins/Experimental/ChaosEditor/Source/FractureEditor/Private/SGeometryCollectionOutliner.cpp, строка 977 · function

```
void FGeometryCollectionTreeItemComponent::GetChildrenForBone(FGeometryCollectionTreeItemBone & BoneItem,FGeometryCollectionTreeItemList & OutChildren) const
```

AST · строки 977–1002

```
979 Если (!Component.IsValid())
981   Завершает вызов без значения
983 Если (const UGeometryCollection* RestCollection = Component->GetRestCollection())
985   Если (FGeometryCollection* Collection = RestCollection->GetGeometryCollection().Get())
987     Объявляет — const int32 BoneIndex = BoneItem.GetBoneIndex();
988     Если (ensure(BoneIndex >= 0 && BoneIndex < Collection->NumElements(FGeometryCollection::TransformGroup)))
990       Объявляет — const TManagedArray<TSet<int32>>& Children = Collection->Children;
991       Перебор — for (const int32 ChildIndex : Children[BoneIndex])
993         Объявляет — FGeometryCollectionTreeItemPtr ChildPtr = ItemsByBoneIndex.FindRef(ChildIndex);
994         Если (ChildPtr.IsValid())
996           Вызывает OutChildren.Add(ChildPtr)
```

<a id="sym-220253"></a>

## FGeometryCollectionTreeItemComponent::HasChildrenForBone

Plugins/Experimental/ChaosEditor/Source/FractureEditor/Private/SGeometryCollectionOutliner.cpp, строка 1004 · function

```
bool FGeometryCollectionTreeItemComponent::HasChildrenForBone(const FGeometryCollectionTreeItemBone & BoneItem) const
```

AST · строки 1004–1022

```
1006 Если (!Component.IsValid())
1008   Возвращает false
1010 Если (const UGeometryCollection* RestCollection = Component->GetRestCollection())
1012   Если (const FGeometryCollection* Collection = RestCollection->GetGeometryCollection().Get())
1014     Объявляет — const int32 BoneIndex = BoneItem.GetBoneIndex();
1015     Если (ensure(BoneIndex >= 0 && BoneIndex < Collection->NumElements(FGeometryCollection::TransformGroup)))
1017       Возвращает Collection->Children[(BoneIndex)].Num() > 0
1021 Возвращает false
```

<a id="sym-220254"></a>

## FGeometryCollectionTreeItemComponent::ExpandAll

Plugins/Experimental/ChaosEditor/Source/FractureEditor/Private/SGeometryCollectionOutliner.cpp, строка 1024 · function

```
void FGeometryCollectionTreeItemComponent::ExpandAll()
```

AST · строки 1024–1032

```
1026 Вызывает TreeView->SetItemExpansion(AsShared(), true)
1028 Перебор — for (const auto& Elem : ItemsByBoneIndex)
1030   Вызывает TreeView->SetItemExpansion(Elem.Value, true)
```

<a id="sym-220255"></a>

## FGeometryCollectionTreeItemComponent::GenerateDataCollection

Plugins/Experimental/ChaosEditor/Source/FractureEditor/Private/SGeometryCollectionOutliner.cpp, строка 1034 · function

```
void FGeometryCollectionTreeItemComponent::GenerateDataCollection()
```

AST · строки 1034–1042

```
1036 Вызывает DataCollection.Reset()
1037 Если (Component.IsValid())
1039   Объявляет — UOutlinerSettings* OutlinerSettings = GetMutableDefault<UOutlinerSettings>();
1040   Вызывает DataCollectionFacade.FillFromGeometryCollectionComponent(*Component, OutlinerSettings->ColumnMode)
```

<a id="sym-220256"></a>

## FGeometryCollectionTreeItemComponent::RegenerateChildren

Plugins/Experimental/ChaosEditor/Source/FractureEditor/Private/SGeometryCollectionOutliner.cpp, строка 1044 · function

```
void FGeometryCollectionTreeItemComponent::RegenerateChildren()
```

AST · строки 1044–1080

```
1046 Вызывает GenerateDataCollection()
1047 Если (Component.IsValid() && Component->GetRestCollection())
1050   Объявляет — FGeometryCollection* Collection = Component->GetRestCollection()->GetGeometryCollection().Get();
1052   Вызывает ItemsByBoneIndex.Empty()
1053   Вызывает ChildItems.Empty()
1055   Если (Collection)
1057     Объявляет — const int32 NumElements = Collection->NumElements(FGeometryCollection::TransformGroup);
1058     Объявляет — const TManagedArray<int32>& Parents = Collection->Parent;
1060     Записывает в RootIndex значение FGeometryCollection::Invalid
1063     Цикл — for (int32 BoneIndex = 0; BoneIndex < NumElements; BoneIndex++)
1065       Если (FilterBoneIndex(BoneIndex))
1067         Объявляет — TSharedRef<FGeometryCollectionTreeItemBone> NewItem = MakeShared<FGeometryCollectionTreeItemBone>(BoneIndex, this);
1068         Если (Parents[BoneIndex] == RootIndex)
1071           Вызывает ChildItems.Add(NewItem)
1074         Вызывает ItemsByBoneIndex.Add(BoneIndex, NewItem)
```

<a id="sym-220257"></a>

## FGeometryCollectionTreeItemComponent::RequestTreeRefresh

Plugins/Experimental/ChaosEditor/Source/FractureEditor/Private/SGeometryCollectionOutliner.cpp, строка 1082 · function

```
void FGeometryCollectionTreeItemComponent::RequestTreeRefresh()
```

AST · строки 1082–1088

```
1084 Если (TreeView.IsValid())
1086   Вызывает TreeView->RequestTreeRefresh()
```

<a id="sym-220258"></a>

## FGeometryCollectionTreeItemComponent::SetHistogramSelection

Plugins/Experimental/ChaosEditor/Source/FractureEditor/Private/SGeometryCollectionOutliner.cpp, строка 1090 · function

```
void FGeometryCollectionTreeItemComponent::SetHistogramSelection(TArray<int32> & SelectedBones)
```

Выполняет присваивание HistogramSelection из SelectedBones. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 1090–1093

```
1092 Записывает в HistogramSelection значение SelectedBones
```

<a id="sym-220259"></a>

## FGeometryCollectionTreeItemComponent::FilterBoneIndex

Plugins/Experimental/ChaosEditor/Source/FractureEditor/Private/SGeometryCollectionOutliner.cpp, строка 1095 · function

```
bool FGeometryCollectionTreeItemComponent::FilterBoneIndex(int32 BoneIndex) const
```

AST · строки 1095–1130

```
1097 Если (Component.IsValid())
1099   Объявляет — const FGeometryCollection* Collection = Component->GetRestCollection()->GetGeometryCollection().Get();
1100   Объявляет — const TManagedArray<int32>& SimTypes = Collection->SimulationType;
1101   Объявляет — bool bHasChildren = Collection->Children[BoneIndex].Num() > 0;
1103   Если (SimTypes[BoneIndex] != FGeometryCollection::ESimulationTypes::FST_Clustered)
1106     Объявляет — UFractureSettings* FractureSettings = GetMutableDefault<UFractureSettings>();
1108     Если (FractureSettings->FractureLevel >= 0 && Collection->HasAttribute("Level", FTransformCollection::TransformGroup))
1110       Объявляет — const TManagedArray<int32>& Level = Collection->GetAttribute<int32>("Level", FTransformCollection::TransformGroup);
1111       Объявляет — int32 BoneLevel = Level[BoneIndex];
1113       Если (BoneLevel != FractureSettings->FractureLevel && (!bHasChildren || BoneLevel + 1 != FractureSettings->FractureLevel))
1115         Возвращает false
1120     Если (HistogramSelection.Num() > 0)
1122       Если (!HistogramSelection.Contains(BoneIndex))
1124         Возвращает false
1129 Возвращает true
```

<a id="sym-220260"></a>

## FGeometryCollectionTreeItemBone::GetDataCollectionFacade

Plugins/Experimental/ChaosEditor/Source/FractureEditor/Private/SGeometryCollectionOutliner.cpp, строка 1132 · function

```
const FGeometryCollectionItemDataFacade & FGeometryCollectionTreeItemBone::GetDataCollectionFacade() const
```

Границы Ctags · строки 1132–1136

```
1134 Вызывает ensure(ParentComponentItem)
1135 Возвращает ParentComponentItem->GetDataCollectionFacade()
```

<a id="sym-220261"></a>

## FGeometryCollectionTreeItemBone::UpdateItemFromCollection

Plugins/Experimental/ChaosEditor/Source/FractureEditor/Private/SGeometryCollectionOutliner.cpp, строка 1138 · function

```
void FGeometryCollectionTreeItemBone::UpdateItemFromCollection()
```

AST · строки 1138–1183

```
1140 Объявляет — const int32 ItemBoneIndex = GetBoneIndex();
1141 Объявляет — constexpr FLinearColor InvalidColor(0.1f, 0.1f, 0.1f);
1142 Записывает в ItemColor значение InvalidColor
1144 Объявляет — const FGeometryCollectionItemDataFacade& DataCollectionFacade = GetDataCollectionFacade();
1146 Объявляет — UOutlinerSettings* OutlinerSettings = GetMutableDefault<UOutlinerSettings>();
1148 Объявляет — const bool bHasLevelAttribute = DataCollectionFacade.IsLevelAttributeValid();
1149 Если (bHasLevelAttribute && OutlinerSettings->ColorByLevel)
1151   Объявляет — const TManagedArray<int32>& Level = DataCollectionFacade.GetLevel();
1152   Записывает в ItemColor значение FSlateColor(FGeometryCollectionTreeItem::GetColorPerDepth((uint32)Level[ItemBoneIndex]))
1154 Иначе
1154   Если (DataCollectionFacade.IsSimulationtypeAttributeValid())
1156     Объявляет — const TManagedArray<int32>& SimulationType = DataCollectionFacade.GetSimulationType();
1157     Выбор ветви — switch (SimulationType[ItemBoneIndex])
1159       Ветка FGeometryCollection::ESimulationTypes::FST_None
1160         Записывает в ItemColor значение FLinearColor::Green
1161         Выходит из ближайшего цикла или switch — break;
1163       Ветка FGeometryCollection::ESimulationTypes::FST_Rigid
1165         Объявляет — bool IsVisible = true;
1166         Если (DataCollectionFacade.IsVisibleAttributeValid())
1168           Записывает в IsVisible значение DataCollectionFacade.GetVisible()[ItemBoneIndex]
1170         Записывает в ItemColor значение IsVisible ? FSlateColor::UseForeground() : InvalidColor
1171         Выходит из ближайшего цикла или switch — break;
1174       Ветка FGeometryCollection::ESimulationTypes::FST_Clustered
1175         Записывает в ItemColor значение FSlateColor(FColor::Cyan)
1176         Выходит из ближайшего цикла или switch — break;
1178       Ветка default
1179         Вызывает ensureMsgf(false, TEXT("Invalid Geometry Collection simulation type encountered."))
1180         Выходит из ближайшего цикла или switch — break;
```

<a id="sym-220262"></a>

## FGeometryCollectionTreeItemBone::MakeTreeRowWidget

Plugins/Experimental/ChaosEditor/Source/FractureEditor/Private/SGeometryCollectionOutliner.cpp, строка 1185 · function

```
TSharedRef<ITableRow> FGeometryCollectionTreeItemBone::MakeTreeRowWidget(const TSharedRef<STableViewBase> & InOwnerTable,bool bIsPinned)
```

AST · строки 1185–1214

```
1187 Вызывает UpdateItemFromCollection()
1188 Объявляет — const FGeometryCollectionItemDataFacade& DataCollectionFacade = GetDataCollectionFacade();
1189 Если (bIsPinned)
1191   Возвращает SNew(STableRow<FGeometryCollectionTreeItemPtr>, InOwnerTable) .Content() [ SNew(SHorizontalBox) + SHorizontalBox::Slot() .Padding(2.0f, 4.0f) .AutoWidth() [ SNew(STextBlock) .Text(FText::AsNumber(BoneIndex)) .ColorAndOpacity(ItemColor) ] + SHorizontalBox::Slot() .Padding(2.0f, 4.0f) .AutoWidth() [ SNew(STextBlock) .Text(FText::FromString(DataCollectionFacade.GetBoneName(BoneIndex))) .ColorAndOpacity(ItemColor) ] ]
1213 Возвращает SNew(SGeometryCollectionOutlinerRow, InOwnerTable, SharedThis(this))
```

<a id="sym-220263"></a>

## FGeometryCollectionTreeItemComponent::IsValid

Plugins/Experimental/ChaosEditor/Source/FractureEditor/Private/SGeometryCollectionOutliner.cpp, строка 1216 · function

```
bool FGeometryCollectionTreeItemComponent::IsValid() const
```

AST · строки 1216–1233

```
1218 Если (bInvalidated)
1220   Возвращает false
1222 Если (const UGeometryCollectionComponent* Comp = GetComponent())
1224   Если (const UGeometryCollection* RestCollection = Comp->GetRestCollection())
1226     Если (const FGeometryCollection* Collection = RestCollection->GetGeometryCollection().Get())
1228       Возвращает Collection->NumElements(FGeometryCollection::TransformGroup) == DataCollectionFacade.GetBoneCount()
1232 Возвращает false
```

<a id="sym-220264"></a>

## FGeometryCollectionTreeItemBone::IsValidBone

Plugins/Experimental/ChaosEditor/Source/FractureEditor/Private/SGeometryCollectionOutliner.cpp, строка 1235 · function

```
bool FGeometryCollectionTreeItemBone::IsValidBone() const
```

AST · строки 1235–1243

```
1237 Если (ParentComponentItem && ParentComponentItem->IsValid())
1239   Объявляет — const FGeometryCollectionItemDataFacade& DataCollectionFacade = GetDataCollectionFacade();
1240   Возвращает DataCollectionFacade.IsValidBoneIndex(BoneIndex)
1242 Возвращает false
```

<a id="sym-220265"></a>

## FGeometryCollectionTreeItemBone::MakeBoneIndexColumnWidget

Plugins/Experimental/ChaosEditor/Source/FractureEditor/Private/SGeometryCollectionOutliner.cpp, строка 1245 · function

```
TSharedRef<SWidget> FGeometryCollectionTreeItemBone::MakeBoneIndexColumnWidget() const
```

AST · строки 1245–1255

```
1247 Возвращает SNew(SHorizontalBox) + SHorizontalBox::Slot() .AutoWidth() [ SNew(STextBlock) .Text(FText::AsNumber(BoneIndex)) .ColorAndOpacity(ItemColor) ]
```

<a id="sym-220266"></a>

## FGeometryCollectionTreeItemBone::MakeBoneNameColumnWidget

Plugins/Experimental/ChaosEditor/Source/FractureEditor/Private/SGeometryCollectionOutliner.cpp, строка 1257 · function

```
TSharedRef<SWidget> FGeometryCollectionTreeItemBone::MakeBoneNameColumnWidget() const
```

AST · строки 1257–1269

```
1259 Объявляет — const FGeometryCollectionItemDataFacade& DataCollectionFacade = GetDataCollectionFacade();
1260 Возвращает SNew(SHorizontalBox) + SHorizontalBox::Slot() .AutoWidth() [ SNew(STextBlock) .Text(FText::FromString(DataCollectionFacade.GetBoneName(BoneIndex))) .ColorAndOpacity(ItemColor) .OverflowPolicy(ETextOverflowPolicy::Ellipsis) ]
```

<a id="sym-220267"></a>

## FGeometryCollectionTreeItemBone::MakeRelativeSizeColumnWidget

Plugins/Experimental/ChaosEditor/Source/FractureEditor/Private/SGeometryCollectionOutliner.cpp, строка 1271 · function

```
TSharedRef<SWidget> FGeometryCollectionTreeItemBone::MakeRelativeSizeColumnWidget() const
```

AST · строки 1271–1287

```
1273 Объявляет — const FGeometryCollectionItemDataFacade& DataCollectionFacade = GetDataCollectionFacade();
1274 Объявляет — static const FNumberFormattingOptions FormatOptions = FNumberFormattingOptions() .SetMinimumFractionalDigits(2) .SetMaximumFractionalDigits(2);
1278 Возвращает SNew(SHorizontalBox) + SHorizontalBox::Slot() .Padding(12.f, 0.f) .HAlign(HAlign_Right) [ SNew(STextBlock) .Text(FText::AsNumber(DataCollectionFacade.GetRelativeSize(BoneIndex), &FormatOptions)) .ColorAndOpacity(ItemColor) ]
```

<a id="sym-220268"></a>

## FGeometryCollectionTreeItemBone::MakeVolumeColumnWidget

Plugins/Experimental/ChaosEditor/Source/FractureEditor/Private/SGeometryCollectionOutliner.cpp, строка 1289 · function

```
TSharedRef<SWidget> FGeometryCollectionTreeItemBone::MakeVolumeColumnWidget() const
```

AST · строки 1289–1305

```
1291 Объявляет — const FGeometryCollectionItemDataFacade& DataCollectionFacade = GetDataCollectionFacade();
1292 Объявляет — static const FNumberFormattingOptions FormatOptions = FNumberFormattingOptions() .SetMinimumFractionalDigits(2) .SetMaximumFractionalDigits(2);
1296 Возвращает SNew(SHorizontalBox) + SHorizontalBox::Slot() .Padding(12.f, 0.f) .HAlign(HAlign_Right) [ SNew(STextBlock) .Text(FText::AsNumber(DataCollectionFacade.GetVolumetricUnit(BoneIndex), &FormatOptions)) .ColorAndOpacity(ItemColor) ]
```

<a id="sym-220269"></a>

## FGeometryCollectionTreeItemBone::MakeDamagesColumnWidget

Plugins/Experimental/ChaosEditor/Source/FractureEditor/Private/SGeometryCollectionOutliner.cpp, строка 1307 · function

```
TSharedRef<SWidget> FGeometryCollectionTreeItemBone::MakeDamagesColumnWidget() const
```

AST · строки 1307–1323

```
1309 Объявляет — const FGeometryCollectionItemDataFacade& DataCollectionFacade = GetDataCollectionFacade();
1310 Объявляет — static const FNumberFormattingOptions FormatOptions = FNumberFormattingOptions() .SetMinimumFractionalDigits(1) .SetMaximumFractionalDigits(1);
1314 Возвращает SNew(SHorizontalBox) + SHorizontalBox::Slot() .Padding(12.f, 0.f) .HAlign(HAlign_Right) [ SNew(STextBlock) .Text(FText::AsNumber(DataCollectionFacade.GetDamage(BoneIndex), &FormatOptions)) .ColorAndOpacity(ItemColor) ]
```

<a id="sym-220270"></a>

## FGeometryCollectionTreeItemBone::MakeDamageThresholdColumnWidget

Plugins/Experimental/ChaosEditor/Source/FractureEditor/Private/SGeometryCollectionOutliner.cpp, строка 1325 · function

```
TSharedRef<SWidget> FGeometryCollectionTreeItemBone::MakeDamageThresholdColumnWidget() const
```

AST · строки 1325–1341

```
1327 Объявляет — const FGeometryCollectionItemDataFacade& DataCollectionFacade = GetDataCollectionFacade();
1328 Объявляет — static const FNumberFormattingOptions FormatOptions = FNumberFormattingOptions() .SetMinimumFractionalDigits(1) .SetMaximumFractionalDigits(1);
1332 Возвращает SNew(SHorizontalBox) + SHorizontalBox::Slot() .Padding(12.f, 0.f) .HAlign(HAlign_Right) [ SNew(STextBlock) .Text(FText::AsNumber(DataCollectionFacade.GetDamageThreshold(BoneIndex), &FormatOptions)) .ColorAndOpacity(ItemColor) ]
```

<a id="sym-220271"></a>

## FGeometryCollectionTreeItemBone::MakeBrokenColumnWidget

Plugins/Experimental/ChaosEditor/Source/FractureEditor/Private/SGeometryCollectionOutliner.cpp, строка 1343 · function

```
TSharedRef<SWidget> FGeometryCollectionTreeItemBone::MakeBrokenColumnWidget() const
```

AST · строки 1343–1355

```
1345 Объявляет — const FGeometryCollectionItemDataFacade& DataCollectionFacade = GetDataCollectionFacade();
1346 Возвращает SNew(SHorizontalBox) + SHorizontalBox::Slot() .Padding(12.f, 0.f) .HAlign(HAlign_Center) [ SNew(STextBlock) .Text(FText::FromString(DataCollectionFacade.IsBroken(BoneIndex) ? TEXT("Broken") : TEXT(""))) .ColorAndOpacity(ItemColor) ]
```

<a id="sym-220272"></a>

## FormatRemoveOnBreak_BreakTimer

Plugins/Experimental/ChaosEditor/Source/FractureEditor/Private/SGeometryCollectionOutliner.cpp, строка 1357 · function

```
FText FormatRemoveOnBreak_BreakTimer(const FGeometryCollectionItemDataFacade & DataCollectionFacade,int32 BoneIndex)
```

AST · строки 1357–1370

```
1359 Если (DataCollectionFacade.IsRemoveOnBreakAttributeValid())
1361   Объявляет — FRemoveOnBreakData Data = DataCollectionFacade.GetRemoveOnBreakData(BoneIndex);
1362   Если (Data.IsEnabled())
1364     Объявляет — const FVector2f BreakTimer = Data.GetBreakTimer();
1365     Возвращает FText::Format(LOCTEXT("GCOutliner_RemoveOnBreakTimer_Format", "[{0}s, {1}s]"), BreakTimer.X, BreakTimer.Y)
1367   Возвращает FText(LOCTEXT("GCOutliner_RemoveOnBreakTimer_Empty", "[-, -]"))
1369 Возвращает FText()
```

<a id="sym-220273"></a>

## FormatRemoveOnBreak_RemovalTimer

Plugins/Experimental/ChaosEditor/Source/FractureEditor/Private/SGeometryCollectionOutliner.cpp, строка 1372 · function

```
FText FormatRemoveOnBreak_RemovalTimer(const FGeometryCollectionItemDataFacade & DataCollectionFacade,int32 BoneIndex)
```

AST · строки 1372–1394

```
1374 Если (DataCollectionFacade.IsRemoveOnBreakAttributeValid())
1376   Объявляет — FRemoveOnBreakData Data = DataCollectionFacade.GetRemoveOnBreakData(BoneIndex);
1377   Если (Data.IsEnabled())
1379     Объявляет — const TManagedArray<int32>& SimulationType = DataCollectionFacade.GetSimulationType();
1380     Объявляет — const bool IsCluster = (SimulationType.Num() > 0) ? (SimulationType[BoneIndex] == FGeometryCollection::ESimulationTypes::FST_Clustered) : false;
1382     Объявляет — const bool EnableRemovalTimer = !(IsCluster && Data.GetClusterCrumbling());
1383     Объявляет — const bool ClusterCrumbling = (IsCluster && Data.GetClusterCrumbling());
1384     Если (ClusterCrumbling)
1386       Возвращает FText(LOCTEXT("GCOutliner_ClusterCrumbling_Text", "Cluster Crumbling"))
1388     Объявляет — const FVector2f RemovalTimer = Data.GetRemovalTimer();
1389     Возвращает FText::Format(LOCTEXT("GCOutliner_RemoveOnBreakTimer_Format", "[{0}s, {1}s]"), RemovalTimer.X, RemovalTimer.Y)
1391   Возвращает FText(LOCTEXT("GCOutliner_RemoveOnBreakTimer_Empty", "[-, -]"))
1393 Возвращает FText()
```

<a id="sym-220274"></a>

## FGeometryCollectionTreeItemBone::MakePostBreakTimeColumnWidget

Plugins/Experimental/ChaosEditor/Source/FractureEditor/Private/SGeometryCollectionOutliner.cpp, строка 1396 · function

```
TSharedRef<SWidget> FGeometryCollectionTreeItemBone::MakePostBreakTimeColumnWidget() const
```

AST · строки 1396–1408

```
1398 Объявляет — const FGeometryCollectionItemDataFacade& DataCollectionFacade = GetDataCollectionFacade();
1399 Возвращает SNew(SHorizontalBox) + SHorizontalBox::Slot() .Padding(12.f, 0.f) .HAlign(HAlign_Center) [ SNew(STextBlock) .Text(FormatRemoveOnBreak_BreakTimer(DataCollectionFacade, BoneIndex)) .ColorAndOpacity(ItemColor) ]
```

<a id="sym-220275"></a>

## FGeometryCollectionTreeItemBone::MakeRemovalTimeColumnWidget

Plugins/Experimental/ChaosEditor/Source/FractureEditor/Private/SGeometryCollectionOutliner.cpp, строка 1410 · function

```
TSharedRef<SWidget> FGeometryCollectionTreeItemBone::MakeRemovalTimeColumnWidget() const
```

AST · строки 1410–1422

```
1412 Объявляет — const FGeometryCollectionItemDataFacade& DataCollectionFacade = GetDataCollectionFacade();
1413 Возвращает SNew(SHorizontalBox) + SHorizontalBox::Slot() .Padding(12.f, 0.f) .HAlign(HAlign_Center) [ SNew(STextBlock) .Text(FormatRemoveOnBreak_RemovalTimer(DataCollectionFacade, BoneIndex)) .ColorAndOpacity(ItemColor) ]
```

<a id="sym-220276"></a>

## FGeometryCollectionTreeItemBone::MakeImportedCollisionsColumnWidget

Plugins/Experimental/ChaosEditor/Source/FractureEditor/Private/SGeometryCollectionOutliner.cpp, строка 1424 · function

```
TSharedRef<SWidget> FGeometryCollectionTreeItemBone::MakeImportedCollisionsColumnWidget() const
```

AST · строки 1424–1448

```
1426 Объявляет — const FGeometryCollectionItemDataFacade& DataCollectionFacade = GetDataCollectionFacade();
1427 Объявляет — FText ImportedCollisionText = LOCTEXT("GCOutliner_ImportedCollision_NotAvailable", "-");
1428 Если (DataCollectionFacade.HasSourceCollision(BoneIndex))
1430   Если (DataCollectionFacade.IsSourceCollisionUsed(BoneIndex))
1432     Записывает в ImportedCollisionText значение LOCTEXT("GCOutliner_ImportedCollision_Used", "Used")
1434   Иначе
1436     Записывает в ImportedCollisionText значение LOCTEXT("GCOutliner_ImportedCollision_Available", "Available")
1439 Возвращает SNew(SHorizontalBox) + SHorizontalBox::Slot() .Padding(12.f, 0.f) .HAlign(HAlign_Center) [ SNew(STextBlock) .Text(ImportedCollisionText) .ColorAndOpacity(ItemColor) ]
```

<a id="sym-220277"></a>

## FGeometryCollectionTreeItemBone::MakeConvexCountColumnWidget

Plugins/Experimental/ChaosEditor/Source/FractureEditor/Private/SGeometryCollectionOutliner.cpp, строка 1450 · function

```
TSharedRef<SWidget> FGeometryCollectionTreeItemBone::MakeConvexCountColumnWidget() const
```

AST · строки 1450–1467

```
1452 Объявляет — const FGeometryCollectionItemDataFacade& DataCollectionFacade = GetDataCollectionFacade();
1453 Объявляет — const int32 ConvexCount = DataCollectionFacade.GetConvexCount(BoneIndex);
1454 Объявляет — const bool bIsUnionOfConvex = (ConvexCount < 0);
1456 Объявляет — const FText ItemText = bIsUnionOfConvex? FText::Format(LOCTEXT("GCOutliner_ConvexCount_Format", "Union of {0}"), FMath::Abs(ConvexCount)): FText::AsNumber(ConvexCount);
1458 Возвращает SNew(SHorizontalBox) + SHorizontalBox::Slot() .Padding(12.f, 0.f) .HAlign(HAlign_Right) [ SNew(STextBlock) .Text(ItemText) .ColorAndOpacity(ItemColor) ]
```

<a id="sym-220278"></a>

## FGeometryCollectionTreeItemBone::MakeTriangleCountColumnWidget

Plugins/Experimental/ChaosEditor/Source/FractureEditor/Private/SGeometryCollectionOutliner.cpp, строка 1469 · function

```
TSharedRef<SWidget> FGeometryCollectionTreeItemBone::MakeTriangleCountColumnWidget() const
```

AST · строки 1469–1486

```
1471 Объявляет — const FGeometryCollectionItemDataFacade& DataCollectionFacade = GetDataCollectionFacade();
1472 Объявляет — const int32 TriangleCount = DataCollectionFacade.GetTriangleCount(BoneIndex);
1473 Объявляет — const bool bIsSumOfChildren = (TriangleCount < 0);
1475 Объявляет — const FText ItemText = bIsSumOfChildren ? FText::Format(LOCTEXT("GCOutliner_TriangleCount_Format", "({0})"), FMath::Abs(TriangleCount)) : FText::AsNumber(TriangleCount);
1477 Возвращает SNew(SHorizontalBox) + SHorizontalBox::Slot() .Padding(12.f, 0.f) .HAlign(HAlign_Right) [ SNew(STextBlock) .Text(ItemText) .ColorAndOpacity(ItemColor) ]
```

<a id="sym-220279"></a>

## FGeometryCollectionTreeItemBone::MakeVertexCountColumnWidget

Plugins/Experimental/ChaosEditor/Source/FractureEditor/Private/SGeometryCollectionOutliner.cpp, строка 1487 · function

```
TSharedRef<SWidget> FGeometryCollectionTreeItemBone::MakeVertexCountColumnWidget() const
```

AST · строки 1487–1504

```
1489 Объявляет — const FGeometryCollectionItemDataFacade& DataCollectionFacade = GetDataCollectionFacade();
1490 Объявляет — const int32 VertexCount = DataCollectionFacade.GetVertexCount(BoneIndex);
1491 Объявляет — const bool bIsSumOfChildren = (VertexCount < 0);
1493 Объявляет — const FText ItemText = bIsSumOfChildren ? FText::Format(LOCTEXT("GCOutliner_VertexCount_Format", "({0})"), FMath::Abs(VertexCount)) : FText::AsNumber(VertexCount);
1495 Возвращает SNew(SHorizontalBox) + SHorizontalBox::Slot() .Padding(12.f, 0.f) .HAlign(HAlign_Right) [ SNew(STextBlock) .Text(ItemText) .ColorAndOpacity(ItemColor) ]
```

<a id="sym-220280"></a>

## FGeometryCollectionTreeItemBone::MakeInitialStateColumnWidget

Plugins/Experimental/ChaosEditor/Source/FractureEditor/Private/SGeometryCollectionOutliner.cpp, строка 1506 · function

```
TSharedRef<SWidget> FGeometryCollectionTreeItemBone::MakeInitialStateColumnWidget() const
```

AST · строки 1506–1517

```
1508 Объявляет — const FGeometryCollectionItemDataFacade& DataCollectionFacade = GetDataCollectionFacade();
1509 Возвращает SNew(SHorizontalBox) + SHorizontalBox::Slot() .Padding(12.f, 0.f) [ SNew(STextBlock) .Text(GetTextFromInitialDynamicState(DataCollectionFacade.GetInitialState(BoneIndex))) .ColorAndOpacity(ItemColor) ]
```

<a id="sym-220281"></a>

## FGeometryCollectionTreeItemBone::MakeAnchoredColumnWidget

Plugins/Experimental/ChaosEditor/Source/FractureEditor/Private/SGeometryCollectionOutliner.cpp, строка 1519 · function

```
TSharedRef<SWidget> FGeometryCollectionTreeItemBone::MakeAnchoredColumnWidget() const
```

AST · строки 1519–1530

```
1521 Объявляет — const FGeometryCollectionItemDataFacade& DataCollectionFacade = GetDataCollectionFacade();
1522 Возвращает SNew(SHorizontalBox) + SHorizontalBox::Slot() .Padding(12.f, 0.f) [ SNew(STextBlock) .Text(GetTextFromAnchored(DataCollectionFacade.IsAnchored(BoneIndex))) .ColorAndOpacity(ItemColor) ]
```

<a id="sym-220282"></a>

## FGeometryCollectionTreeItemBone::MakeEmptyColumnWidget

Plugins/Experimental/ChaosEditor/Source/FractureEditor/Private/SGeometryCollectionOutliner.cpp, строка 1532 · function

```
TSharedRef<SWidget> FGeometryCollectionTreeItemBone::MakeEmptyColumnWidget() const
```

AST · строки 1532–1541

```
1534 Возвращает SNew(SHorizontalBox) + SHorizontalBox::Slot() .Padding(12.f, 0.f) [ SNew(STextBlock) .ColorAndOpacity(ItemColor) ]
```

<a id="sym-220283"></a>

## FGeometryCollectionTreeItemBone::GetChildren

Plugins/Experimental/ChaosEditor/Source/FractureEditor/Private/SGeometryCollectionOutliner.cpp, строка 1543 · function

```
void FGeometryCollectionTreeItemBone::GetChildren(FGeometryCollectionTreeItemList & OutChildren)
```

Передаёт управление ParentComponentItem->GetChildrenForBone с аргументами *this, OutChildren. Сам вызов записан как отдельная инструкция.

AST · строки 1543–1546

```
1545 Вызывает ParentComponentItem->GetChildrenForBone(*this, OutChildren)
```

<a id="sym-220284"></a>

## FGeometryCollectionTreeItemBone::HasChildren

Plugins/Experimental/ChaosEditor/Source/FractureEditor/Private/SGeometryCollectionOutliner.cpp, строка 1548 · function

```
bool FGeometryCollectionTreeItemBone::HasChildren() const
```

Возвращает результат ParentComponentItem->HasChildrenForBone с аргументами *this. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 1548–1551

```
1550 Возвращает ParentComponentItem->HasChildrenForBone(*this)
```

<a id="sym-220285"></a>

## UOutlinerSettings::UOutlinerSettings

Plugins/Experimental/ChaosEditor/Source/FractureEditor/Private/SGeometryCollectionOutliner.h, строка 49 · prototype

```
UOutlinerSettings::UOutlinerSettings(const FObjectInitializer & ObjInit)
```

[Разбор связанной реализации](symbols-0221.md#sym-220209)

<a id="sym-220286"></a>

## FGeometryCollectionTreeItem::~FGeometryCollectionTreeItem

Plugins/Experimental/ChaosEditor/Source/FractureEditor/Private/SGeometryCollectionOutliner.h, строка 64 · prototype

```
FGeometryCollectionTreeItem::~FGeometryCollectionTreeItem()
```

Явное объявление · строки 64–64

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-220287"></a>

## FGeometryCollectionTreeItem::MakeTreeRowWidget

Plugins/Experimental/ChaosEditor/Source/FractureEditor/Private/SGeometryCollectionOutliner.h, строка 65 · prototype

```
TSharedRef<ITableRow> FGeometryCollectionTreeItem::MakeTreeRowWidget(const TSharedRef<STableViewBase> & InOwnerTable,bool bIsPinned=false)
```

Явное объявление · строки 65–65

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-220288"></a>

## FGeometryCollectionTreeItem::GetChildren

Plugins/Experimental/ChaosEditor/Source/FractureEditor/Private/SGeometryCollectionOutliner.h, строка 66 · prototype

```
void FGeometryCollectionTreeItem::GetChildren(FGeometryCollectionTreeItemList & OutChildren)
```

Явное объявление · строки 66–66

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-220289"></a>

## FGeometryCollectionTreeItem::GetComponent

Plugins/Experimental/ChaosEditor/Source/FractureEditor/Private/SGeometryCollectionOutliner.h, строка 67 · prototype

```
UGeometryCollectionComponent * FGeometryCollectionTreeItem::GetComponent() const
```

Явное объявление · строки 67–67

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-220290"></a>

## FGeometryCollectionTreeItem::GetBoneIndex

Plugins/Experimental/ChaosEditor/Source/FractureEditor/Private/SGeometryCollectionOutliner.h, строка 69 · function

```
int32 FGeometryCollectionTreeItem::GetBoneIndex() const
```

AST · строки 69–69

```
69 Возвращает INDEX_NONE
```

<a id="sym-220291"></a>

## FGeometryCollectionTreeItem::OnDragDetected

Plugins/Experimental/ChaosEditor/Source/FractureEditor/Private/SGeometryCollectionOutliner.h, строка 71 · function

```
FReply FGeometryCollectionTreeItem::OnDragDetected(const FGeometry & MyGeometry,const FPointerEvent & MouseEvent)
```

Возвращает результат FReply::Unhandled без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 71–71

```
71 Возвращает FReply::Unhandled()
```

<a id="sym-220292"></a>

## FGeometryCollectionTreeItem::OnDrop

Plugins/Experimental/ChaosEditor/Source/FractureEditor/Private/SGeometryCollectionOutliner.h, строка 72 · function

```
FReply FGeometryCollectionTreeItem::OnDrop(const FDragDropEvent & DragDropEvent)
```

Возвращает результат FReply::Unhandled без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 72–72

```
72 Возвращает FReply::Unhandled()
```

<a id="sym-220293"></a>

## FGeometryCollectionTreeItem::OnDragEnter

Plugins/Experimental/ChaosEditor/Source/FractureEditor/Private/SGeometryCollectionOutliner.h, строка 74 · function

```
void FGeometryCollectionTreeItem::OnDragEnter(FDragDropEvent const & InDragDropEvent)
```

Границы Ctags · строки 74–74

```
74 Пустое тело функции.
```

<a id="sym-220294"></a>

## FGeometryCollectionTreeItem::OnDragLeave

Plugins/Experimental/ChaosEditor/Source/FractureEditor/Private/SGeometryCollectionOutliner.h, строка 75 · prototype

```
void FGeometryCollectionTreeItem::OnDragLeave(FDragDropEvent const & InDragDropEvent)
```

Реализация для этой записи пока не установлена.

<a id="sym-220295"></a>

## FGeometryCollectionTreeItem::GenerateContextMenu

Plugins/Experimental/ChaosEditor/Source/FractureEditor/Private/SGeometryCollectionOutliner.h, строка 78 · prototype

```
void FGeometryCollectionTreeItem::GenerateContextMenu(UToolMenu * Menu,SGeometryCollectionOutliner & Outliner)
```

[Разбор связанной реализации](symbols-0221.md#sym-220202)

Комментарий исходника

```
void MakeDynamicStateMenu(UToolMenu* Menu, SGeometryCollectionOutliner& Outliner);
```

<a id="sym-220296"></a>

## FGeometryCollectionTreeItem::GetColorPerDepth

Plugins/Experimental/ChaosEditor/Source/FractureEditor/Private/SGeometryCollectionOutliner.h, строка 80 · prototype

```
FColor FGeometryCollectionTreeItem::GetColorPerDepth(uint32 Depth)
```

[Разбор связанной реализации](symbols-0221.md#sym-220205)

<a id="sym-220297"></a>

## FGeometryCollectionItemDataFacade::FGeometryCollectionItemDataFacade

Plugins/Experimental/ChaosEditor/Source/FractureEditor/Private/SGeometryCollectionOutliner.h, строка 88 · prototype

```
FGeometryCollectionItemDataFacade::FGeometryCollectionItemDataFacade(FManagedArrayCollection & InCollection)
```

[Разбор связанной реализации](symbols-0221.md#sym-220230)

<a id="sym-220298"></a>

## FGeometryCollectionItemDataFacade::FillFromGeometryCollectionComponent

Plugins/Experimental/ChaosEditor/Source/FractureEditor/Private/SGeometryCollectionOutliner.h, строка 90 · prototype

```
void FGeometryCollectionItemDataFacade::FillFromGeometryCollectionComponent(const UGeometryCollectionComponent & GeometryCollectionComponent,EOutlinerColumnMode ColumnMode)
```

[Разбор связанной реализации](symbols-0221.md#sym-220248)

<a id="sym-220299"></a>

## FGeometryCollectionItemDataFacade::IsLevelAttributeValid

Plugins/Experimental/ChaosEditor/Source/FractureEditor/Private/SGeometryCollectionOutliner.h, строка 92 · function

```
bool FGeometryCollectionItemDataFacade::IsLevelAttributeValid() const
```

Возвращает результат LevelAttribute.IsValid без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 92–92

```
92 Возвращает LevelAttribute.IsValid()
```

<a id="sym-220300"></a>

## FGeometryCollectionItemDataFacade::IsSimulationtypeAttributeValid

Plugins/Experimental/ChaosEditor/Source/FractureEditor/Private/SGeometryCollectionOutliner.h, строка 93 · function

```
bool FGeometryCollectionItemDataFacade::IsSimulationtypeAttributeValid() const
```

Возвращает результат SimulationTypeAttribute.IsValid без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 93–93

```
93 Возвращает SimulationTypeAttribute.IsValid()
```

<a id="sym-220301"></a>

## FGeometryCollectionItemDataFacade::IsVisibleAttributeValid

Plugins/Experimental/ChaosEditor/Source/FractureEditor/Private/SGeometryCollectionOutliner.h, строка 94 · function

```
bool FGeometryCollectionItemDataFacade::IsVisibleAttributeValid() const
```

Возвращает результат VisibleAttribute.IsValid без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 94–94

```
94 Возвращает VisibleAttribute.IsValid()
```

<a id="sym-220302"></a>

## FGeometryCollectionItemDataFacade::IsRemoveOnBreakAttributeValid

Plugins/Experimental/ChaosEditor/Source/FractureEditor/Private/SGeometryCollectionOutliner.h, строка 95 · function

```
bool FGeometryCollectionItemDataFacade::IsRemoveOnBreakAttributeValid() const
```

Возвращает результат RemoveOnBreakAttribute.IsValid без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 95–95

```
95 Возвращает RemoveOnBreakAttribute.IsValid()
```

<a id="sym-220303"></a>

## FGeometryCollectionItemDataFacade::GetLevel

Plugins/Experimental/ChaosEditor/Source/FractureEditor/Private/SGeometryCollectionOutliner.h, строка 97 · function

```
const TManagedArray<int32> & FGeometryCollectionItemDataFacade::GetLevel() const
```

Возвращает результат LevelAttribute.Get без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

Границы Ctags · строки 97–97

```
97 Возвращает LevelAttribute.Get()
```

<a id="sym-220304"></a>

## FGeometryCollectionItemDataFacade::GetSimulationType

Plugins/Experimental/ChaosEditor/Source/FractureEditor/Private/SGeometryCollectionOutliner.h, строка 98 · function

```
const TManagedArray<int32> & FGeometryCollectionItemDataFacade::GetSimulationType() const
```

Возвращает результат SimulationTypeAttribute.Get без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

Границы Ctags · строки 98–98

```
98 Возвращает SimulationTypeAttribute.Get()
```

<a id="sym-220305"></a>

## FGeometryCollectionItemDataFacade::GetVisible

Plugins/Experimental/ChaosEditor/Source/FractureEditor/Private/SGeometryCollectionOutliner.h, строка 99 · function

```
const TManagedArray<bool> & FGeometryCollectionItemDataFacade::GetVisible() const
```

Возвращает результат VisibleAttribute.Get без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

Границы Ctags · строки 99–99

```
99 Возвращает VisibleAttribute.Get()
```

<a id="sym-220306"></a>

## FGeometryCollectionItemDataFacade::IsValidBoneIndex

Plugins/Experimental/ChaosEditor/Source/FractureEditor/Private/SGeometryCollectionOutliner.h, строка 101 · prototype

```
bool FGeometryCollectionItemDataFacade::IsValidBoneIndex(int32 BoneIndex) const
```

[Разбор связанной реализации](symbols-0221.md#sym-220232)

<a id="sym-220307"></a>

## FGeometryCollectionItemDataFacade::GetBoneName

Plugins/Experimental/ChaosEditor/Source/FractureEditor/Private/SGeometryCollectionOutliner.h, строка 102 · prototype

```
FString FGeometryCollectionItemDataFacade::GetBoneName(int32 Index) const
```

[Разбор связанной реализации](symbols-0221.md#sym-220234)

<a id="sym-220308"></a>

## FGeometryCollectionItemDataFacade::GetBoneCount

Plugins/Experimental/ChaosEditor/Source/FractureEditor/Private/SGeometryCollectionOutliner.h, строка 103 · prototype

```
int32 FGeometryCollectionItemDataFacade::GetBoneCount() const
```

[Разбор связанной реализации](symbols-0221.md#sym-220233)

<a id="sym-220309"></a>

## FGeometryCollectionItemDataFacade::GetRelativeSize

Plugins/Experimental/ChaosEditor/Source/FractureEditor/Private/SGeometryCollectionOutliner.h, строка 104 · prototype

```
float FGeometryCollectionItemDataFacade::GetRelativeSize(int32 Index) const
```

[Разбор связанной реализации](symbols-0221.md#sym-220235)

<a id="sym-220310"></a>

## FGeometryCollectionItemDataFacade::GetVolumetricUnit

Plugins/Experimental/ChaosEditor/Source/FractureEditor/Private/SGeometryCollectionOutliner.h, строка 105 · prototype

```
float FGeometryCollectionItemDataFacade::GetVolumetricUnit(int32 Index) const
```

[Разбор связанной реализации](symbols-0221.md#sym-220236)

<a id="sym-220311"></a>

## FGeometryCollectionItemDataFacade::GetInitialState

Plugins/Experimental/ChaosEditor/Source/FractureEditor/Private/SGeometryCollectionOutliner.h, строка 106 · prototype

```
int32 FGeometryCollectionItemDataFacade::GetInitialState(int32 Index) const
```

[Разбор связанной реализации](symbols-0221.md#sym-220237)

<a id="sym-220312"></a>

## FGeometryCollectionItemDataFacade::IsAnchored

Plugins/Experimental/ChaosEditor/Source/FractureEditor/Private/SGeometryCollectionOutliner.h, строка 107 · prototype

```
bool FGeometryCollectionItemDataFacade::IsAnchored(int32 Index) const
```

[Разбор связанной реализации](symbols-0221.md#sym-220238)

<a id="sym-220313"></a>

## FGeometryCollectionItemDataFacade::GetDamage

Plugins/Experimental/ChaosEditor/Source/FractureEditor/Private/SGeometryCollectionOutliner.h, строка 108 · prototype

```
float FGeometryCollectionItemDataFacade::GetDamage(int32 Index) const
```

[Разбор связанной реализации](symbols-0221.md#sym-220239)

<a id="sym-220314"></a>

## FGeometryCollectionItemDataFacade::GetDamageThreshold

Plugins/Experimental/ChaosEditor/Source/FractureEditor/Private/SGeometryCollectionOutliner.h, строка 109 · prototype

```
float FGeometryCollectionItemDataFacade::GetDamageThreshold(int32 Index) const
```

[Разбор связанной реализации](symbols-0221.md#sym-220240)

<a id="sym-220315"></a>

## FGeometryCollectionItemDataFacade::IsBroken

Plugins/Experimental/ChaosEditor/Source/FractureEditor/Private/SGeometryCollectionOutliner.h, строка 110 · prototype

```
bool FGeometryCollectionItemDataFacade::IsBroken(int32 Index) const
```

[Разбор связанной реализации](symbols-0221.md#sym-220241)

<a id="sym-220316"></a>

## FGeometryCollectionItemDataFacade::GetRemoveOnBreakData

Plugins/Experimental/ChaosEditor/Source/FractureEditor/Private/SGeometryCollectionOutliner.h, строка 111 · prototype

```
FRemoveOnBreakData FGeometryCollectionItemDataFacade::GetRemoveOnBreakData(int32 Index) const
```

[Разбор связанной реализации](symbols-0221.md#sym-220242)

<a id="sym-220317"></a>

## FGeometryCollectionItemDataFacade::HasSourceCollision

Plugins/Experimental/ChaosEditor/Source/FractureEditor/Private/SGeometryCollectionOutliner.h, строка 112 · prototype

```
bool FGeometryCollectionItemDataFacade::HasSourceCollision(int32 Index) const
```

[Разбор связанной реализации](symbols-0221.md#sym-220243)

<a id="sym-220318"></a>

## FGeometryCollectionItemDataFacade::IsSourceCollisionUsed

Plugins/Experimental/ChaosEditor/Source/FractureEditor/Private/SGeometryCollectionOutliner.h, строка 113 · prototype

```
bool FGeometryCollectionItemDataFacade::IsSourceCollisionUsed(int32 Index) const
```

[Разбор связанной реализации](symbols-0221.md#sym-220244)

<a id="sym-220319"></a>

## FGeometryCollectionItemDataFacade::GetConvexCount

Plugins/Experimental/ChaosEditor/Source/FractureEditor/Private/SGeometryCollectionOutliner.h, строка 114 · prototype

```
int32 FGeometryCollectionItemDataFacade::GetConvexCount(int32 Index) const
```

[Разбор связанной реализации](symbols-0221.md#sym-220245)

<a id="sym-220320"></a>

## FGeometryCollectionItemDataFacade::GetTriangleCount

Plugins/Experimental/ChaosEditor/Source/FractureEditor/Private/SGeometryCollectionOutliner.h, строка 115 · prototype

```
int32 FGeometryCollectionItemDataFacade::GetTriangleCount(int32 Index) const
```

[Разбор связанной реализации](symbols-0221.md#sym-220246)

<a id="sym-220321"></a>

## FGeometryCollectionItemDataFacade::GetVertexCount

Plugins/Experimental/ChaosEditor/Source/FractureEditor/Private/SGeometryCollectionOutliner.h, строка 116 · prototype

```
int32 FGeometryCollectionItemDataFacade::GetVertexCount(int32 Index) const
```

[Разбор связанной реализации](symbols-0221.md#sym-220247)

<a id="sym-220322"></a>

## FGeometryCollectionTreeItemComponent::FGeometryCollectionTreeItemComponent

Plugins/Experimental/ChaosEditor/Source/FractureEditor/Private/SGeometryCollectionOutliner.h, строка 143 · function

```
FGeometryCollectionTreeItemComponent::FGeometryCollectionTreeItemComponent(UGeometryCollectionComponent * InComponent,TSharedPtr<STreeView<FGeometryCollectionTreeItemPtr>> InTreeView)
```

AST · строки 143–149

```
144 Инициализирует — : Component(InComponent) , TreeView(InTreeView) , DataCollectionFacade(DataCollection)
148 Вызывает RegenerateChildren()
```

<a id="sym-220323"></a>

## FGeometryCollectionTreeItemComponent::~FGeometryCollectionTreeItemComponent

Plugins/Experimental/ChaosEditor/Source/FractureEditor/Private/SGeometryCollectionOutliner.h, строка 151 · prototype

```
FGeometryCollectionTreeItemComponent::~FGeometryCollectionTreeItemComponent()
```

Явное объявление · строки 151–151

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-220324"></a>

## FGeometryCollectionTreeItemComponent::MakeTreeRowWidget

Plugins/Experimental/ChaosEditor/Source/FractureEditor/Private/SGeometryCollectionOutliner.h, строка 154 · prototype

```
TSharedRef<ITableRow> FGeometryCollectionTreeItemComponent::MakeTreeRowWidget(const TSharedRef<STableViewBase> & InOwnerTable,bool bIsPinned=false)
```

[Разбор связанной реализации](symbols-0221.md#sym-220249)

Комментарий исходника

```
FGeometryCollectionTreeItem interface
```

<a id="sym-220325"></a>

## FGeometryCollectionTreeItemComponent::GetChildren

Plugins/Experimental/ChaosEditor/Source/FractureEditor/Private/SGeometryCollectionOutliner.h, строка 155 · prototype

```
void FGeometryCollectionTreeItemComponent::GetChildren(FGeometryCollectionTreeItemList & OutChildren)
```

[Разбор связанной реализации](symbols-0221.md#sym-220250)

<a id="sym-220326"></a>

## FGeometryCollectionTreeItemComponent::GetComponent

Plugins/Experimental/ChaosEditor/Source/FractureEditor/Private/SGeometryCollectionOutliner.h, строка 156 · function

```
UGeometryCollectionComponent * FGeometryCollectionTreeItemComponent::GetComponent() const
```

Возвращает результат Component.Get без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 156–156

```
156 Возвращает Component.Get()
```

<a id="sym-220327"></a>

## FGeometryCollectionTreeItemComponent::GetItemFromBoneIndex

Plugins/Experimental/ChaosEditor/Source/FractureEditor/Private/SGeometryCollectionOutliner.h, строка 159 · prototype

```
FGeometryCollectionTreeItemPtr FGeometryCollectionTreeItemComponent::GetItemFromBoneIndex(int32 BoneIndex) const
```

[Разбор связанной реализации](symbols-0221.md#sym-220251)

<a id="sym-220328"></a>

## FGeometryCollectionTreeItemComponent::GetChildrenForBone

Plugins/Experimental/ChaosEditor/Source/FractureEditor/Private/SGeometryCollectionOutliner.h, строка 161 · prototype

```
void FGeometryCollectionTreeItemComponent::GetChildrenForBone(FGeometryCollectionTreeItemBone & BoneItem,FGeometryCollectionTreeItemList & OutChildren) const
```

[Разбор связанной реализации](symbols-0221.md#sym-220252)

<a id="sym-220329"></a>

## FGeometryCollectionTreeItemComponent::HasChildrenForBone

Plugins/Experimental/ChaosEditor/Source/FractureEditor/Private/SGeometryCollectionOutliner.h, строка 162 · prototype

```
bool FGeometryCollectionTreeItemComponent::HasChildrenForBone(const FGeometryCollectionTreeItemBone & BoneItem) const
```

[Разбор связанной реализации](symbols-0221.md#sym-220253)

<a id="sym-220330"></a>

## FGeometryCollectionTreeItemComponent::ExpandAll

Plugins/Experimental/ChaosEditor/Source/FractureEditor/Private/SGeometryCollectionOutliner.h, строка 164 · prototype

```
void FGeometryCollectionTreeItemComponent::ExpandAll()
```

[Разбор связанной реализации](symbols-0221.md#sym-220254)

<a id="sym-220331"></a>

## FGeometryCollectionTreeItemComponent::GenerateDataCollection

Plugins/Experimental/ChaosEditor/Source/FractureEditor/Private/SGeometryCollectionOutliner.h, строка 165 · prototype

```
void FGeometryCollectionTreeItemComponent::GenerateDataCollection()
```

[Разбор связанной реализации](symbols-0221.md#sym-220255)

<a id="sym-220332"></a>

## FGeometryCollectionTreeItemComponent::RegenerateChildren

Plugins/Experimental/ChaosEditor/Source/FractureEditor/Private/SGeometryCollectionOutliner.h, строка 166 · prototype

```
void FGeometryCollectionTreeItemComponent::RegenerateChildren()
```

[Разбор связанной реализации](symbols-0221.md#sym-220256)

<a id="sym-220333"></a>

## FGeometryCollectionTreeItemComponent::RequestTreeRefresh

Plugins/Experimental/ChaosEditor/Source/FractureEditor/Private/SGeometryCollectionOutliner.h, строка 167 · prototype

```
void FGeometryCollectionTreeItemComponent::RequestTreeRefresh()
```

[Разбор связанной реализации](symbols-0221.md#sym-220257)

<a id="sym-220334"></a>

## FGeometryCollectionTreeItemComponent::SetHistogramSelection

Plugins/Experimental/ChaosEditor/Source/FractureEditor/Private/SGeometryCollectionOutliner.h, строка 169 · prototype

```
void FGeometryCollectionTreeItemComponent::SetHistogramSelection(TArray<int32> & SelectedBones)
```

[Разбор связанной реализации](symbols-0221.md#sym-220258)

<a id="sym-220335"></a>

## FGeometryCollectionTreeItemComponent::GetDataCollectionFacade

Plugins/Experimental/ChaosEditor/Source/FractureEditor/Private/SGeometryCollectionOutliner.h, строка 171 · function

```
const FGeometryCollectionItemDataFacade & FGeometryCollectionTreeItemComponent::GetDataCollectionFacade() const
```

Границы Ctags · строки 171–171

```
171 Возвращает DataCollectionFacade
```

<a id="sym-220336"></a>

## FGeometryCollectionTreeItemComponent::GetDataCollectionFacade

Plugins/Experimental/ChaosEditor/Source/FractureEditor/Private/SGeometryCollectionOutliner.h, строка 172 · function

```
FGeometryCollectionItemDataFacade & FGeometryCollectionTreeItemComponent::GetDataCollectionFacade()
```

Границы Ctags · строки 172–172

```
172 Возвращает DataCollectionFacade
```

<a id="sym-220337"></a>

## FGeometryCollectionTreeItemComponent::IsValid

Plugins/Experimental/ChaosEditor/Source/FractureEditor/Private/SGeometryCollectionOutliner.h, строка 174 · prototype

```
bool FGeometryCollectionTreeItemComponent::IsValid() const
```

[Разбор связанной реализации](symbols-0221.md#sym-220263)

<a id="sym-220338"></a>

## FGeometryCollectionTreeItemComponent::Invalidate

Plugins/Experimental/ChaosEditor/Source/FractureEditor/Private/SGeometryCollectionOutliner.h, строка 177 · function

```
void FGeometryCollectionTreeItemComponent::Invalidate()
```

Выполняет присваивание bInvalidated из true. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 177–180

```
179 Записывает в bInvalidated значение true
```

<a id="sym-220339"></a>

## FGeometryCollectionTreeItemComponent::FilterBoneIndex

Plugins/Experimental/ChaosEditor/Source/FractureEditor/Private/SGeometryCollectionOutliner.h, строка 183 · prototype

```
bool FGeometryCollectionTreeItemComponent::FilterBoneIndex(int32 BoneIndex) const
```

[Разбор связанной реализации](symbols-0221.md#sym-220259)

<a id="sym-220340"></a>

## FGeometryCollectionTreeItemBone::FGeometryCollectionTreeItemBone

Plugins/Experimental/ChaosEditor/Source/FractureEditor/Private/SGeometryCollectionOutliner.h, строка 210 · function

```
FGeometryCollectionTreeItemBone::FGeometryCollectionTreeItemBone(const int32 InBoneIndex,FGeometryCollectionTreeItemComponent * InParentComponentItem)
```

AST · строки 210–214

```
211 Инициализирует — : BoneIndex(InBoneIndex) , ParentComponentItem(InParentComponentItem) , ItemColor(FSlateColor::UseForeground())
214 Пустое тело функции.
```

<a id="sym-220341"></a>

## FGeometryCollectionTreeItemBone::MakeTreeRowWidget

Plugins/Experimental/ChaosEditor/Source/FractureEditor/Private/SGeometryCollectionOutliner.h, строка 217 · prototype

```
TSharedRef<ITableRow> FGeometryCollectionTreeItemBone::MakeTreeRowWidget(const TSharedRef<STableViewBase> & InOwnerTable,bool bIsPinned=false)
```

[Разбор связанной реализации](symbols-0221.md#sym-220262)

Комментарий исходника

```
FGeometryCollectionTreeItem interface
```

<a id="sym-220342"></a>

## FGeometryCollectionTreeItemBone::MakeBoneIndexColumnWidget

Plugins/Experimental/ChaosEditor/Source/FractureEditor/Private/SGeometryCollectionOutliner.h, строка 218 · prototype

```
TSharedRef<SWidget> FGeometryCollectionTreeItemBone::MakeBoneIndexColumnWidget() const
```

[Разбор связанной реализации](symbols-0221.md#sym-220265)

<a id="sym-220343"></a>

## FGeometryCollectionTreeItemBone::MakeBoneNameColumnWidget

Plugins/Experimental/ChaosEditor/Source/FractureEditor/Private/SGeometryCollectionOutliner.h, строка 219 · prototype

```
TSharedRef<SWidget> FGeometryCollectionTreeItemBone::MakeBoneNameColumnWidget() const
```

[Разбор связанной реализации](symbols-0221.md#sym-220266)

<a id="sym-220344"></a>

## FGeometryCollectionTreeItemBone::MakeRelativeSizeColumnWidget

Plugins/Experimental/ChaosEditor/Source/FractureEditor/Private/SGeometryCollectionOutliner.h, строка 220 · prototype

```
TSharedRef<SWidget> FGeometryCollectionTreeItemBone::MakeRelativeSizeColumnWidget() const
```

[Разбор связанной реализации](symbols-0221.md#sym-220267)

<a id="sym-220345"></a>

## FGeometryCollectionTreeItemBone::MakeVolumeColumnWidget

Plugins/Experimental/ChaosEditor/Source/FractureEditor/Private/SGeometryCollectionOutliner.h, строка 221 · prototype

```
TSharedRef<SWidget> FGeometryCollectionTreeItemBone::MakeVolumeColumnWidget() const
```

[Разбор связанной реализации](symbols-0221.md#sym-220268)

<a id="sym-220346"></a>

## FGeometryCollectionTreeItemBone::MakeDamagesColumnWidget

Plugins/Experimental/ChaosEditor/Source/FractureEditor/Private/SGeometryCollectionOutliner.h, строка 222 · prototype

```
TSharedRef<SWidget> FGeometryCollectionTreeItemBone::MakeDamagesColumnWidget() const
```

[Разбор связанной реализации](symbols-0221.md#sym-220269)

<a id="sym-220347"></a>

## FGeometryCollectionTreeItemBone::MakeDamageThresholdColumnWidget

Plugins/Experimental/ChaosEditor/Source/FractureEditor/Private/SGeometryCollectionOutliner.h, строка 223 · prototype

```
TSharedRef<SWidget> FGeometryCollectionTreeItemBone::MakeDamageThresholdColumnWidget() const
```

[Разбор связанной реализации](symbols-0221.md#sym-220270)

<a id="sym-220348"></a>

## FGeometryCollectionTreeItemBone::MakeBrokenColumnWidget

Plugins/Experimental/ChaosEditor/Source/FractureEditor/Private/SGeometryCollectionOutliner.h, строка 224 · prototype

```
TSharedRef<SWidget> FGeometryCollectionTreeItemBone::MakeBrokenColumnWidget() const
```

[Разбор связанной реализации](symbols-0221.md#sym-220271)

<a id="sym-220349"></a>

## FGeometryCollectionTreeItemBone::MakeInitialStateColumnWidget

Plugins/Experimental/ChaosEditor/Source/FractureEditor/Private/SGeometryCollectionOutliner.h, строка 225 · prototype

```
TSharedRef<SWidget> FGeometryCollectionTreeItemBone::MakeInitialStateColumnWidget() const
```

[Разбор связанной реализации](symbols-0221.md#sym-220280)

<a id="sym-220350"></a>

## FGeometryCollectionTreeItemBone::MakeAnchoredColumnWidget

Plugins/Experimental/ChaosEditor/Source/FractureEditor/Private/SGeometryCollectionOutliner.h, строка 226 · prototype

```
TSharedRef<SWidget> FGeometryCollectionTreeItemBone::MakeAnchoredColumnWidget() const
```

[Разбор связанной реализации](symbols-0221.md#sym-220281)

<a id="sym-220351"></a>

## FGeometryCollectionTreeItemBone::MakePostBreakTimeColumnWidget

Plugins/Experimental/ChaosEditor/Source/FractureEditor/Private/SGeometryCollectionOutliner.h, строка 227 · prototype

```
TSharedRef<SWidget> FGeometryCollectionTreeItemBone::MakePostBreakTimeColumnWidget() const
```

[Разбор связанной реализации](symbols-0221.md#sym-220274)

<a id="sym-220352"></a>

## FGeometryCollectionTreeItemBone::MakeRemovalTimeColumnWidget

Plugins/Experimental/ChaosEditor/Source/FractureEditor/Private/SGeometryCollectionOutliner.h, строка 228 · prototype

```
TSharedRef<SWidget> FGeometryCollectionTreeItemBone::MakeRemovalTimeColumnWidget() const
```

[Разбор связанной реализации](symbols-0221.md#sym-220275)

<a id="sym-220353"></a>

## FGeometryCollectionTreeItemBone::MakeImportedCollisionsColumnWidget

Plugins/Experimental/ChaosEditor/Source/FractureEditor/Private/SGeometryCollectionOutliner.h, строка 229 · prototype

```
TSharedRef<SWidget> FGeometryCollectionTreeItemBone::MakeImportedCollisionsColumnWidget() const
```

[Разбор связанной реализации](symbols-0221.md#sym-220276)

<a id="sym-220354"></a>

## FGeometryCollectionTreeItemBone::MakeConvexCountColumnWidget

Plugins/Experimental/ChaosEditor/Source/FractureEditor/Private/SGeometryCollectionOutliner.h, строка 230 · prototype

```
TSharedRef<SWidget> FGeometryCollectionTreeItemBone::MakeConvexCountColumnWidget() const
```

[Разбор связанной реализации](symbols-0221.md#sym-220277)

<a id="sym-220355"></a>

## FGeometryCollectionTreeItemBone::MakeTriangleCountColumnWidget

Plugins/Experimental/ChaosEditor/Source/FractureEditor/Private/SGeometryCollectionOutliner.h, строка 231 · prototype

```
TSharedRef<SWidget> FGeometryCollectionTreeItemBone::MakeTriangleCountColumnWidget() const
```

[Разбор связанной реализации](symbols-0221.md#sym-220278)

<a id="sym-220356"></a>

## FGeometryCollectionTreeItemBone::MakeVertexCountColumnWidget

Plugins/Experimental/ChaosEditor/Source/FractureEditor/Private/SGeometryCollectionOutliner.h, строка 232 · prototype

```
TSharedRef<SWidget> FGeometryCollectionTreeItemBone::MakeVertexCountColumnWidget() const
```

[Разбор связанной реализации](symbols-0221.md#sym-220279)

<a id="sym-220357"></a>

## FGeometryCollectionTreeItemBone::MakeEmptyColumnWidget

Plugins/Experimental/ChaosEditor/Source/FractureEditor/Private/SGeometryCollectionOutliner.h, строка 233 · prototype

```
TSharedRef<SWidget> FGeometryCollectionTreeItemBone::MakeEmptyColumnWidget() const
```

[Разбор связанной реализации](symbols-0221.md#sym-220282)

<a id="sym-220358"></a>

## FGeometryCollectionTreeItemBone::GetChildren

Plugins/Experimental/ChaosEditor/Source/FractureEditor/Private/SGeometryCollectionOutliner.h, строка 234 · prototype

```
void FGeometryCollectionTreeItemBone::GetChildren(FGeometryCollectionTreeItemList & OutChildren)
```

[Разбор связанной реализации](symbols-0221.md#sym-220283)

<a id="sym-220359"></a>

## FGeometryCollectionTreeItemBone::IsValidBone

Plugins/Experimental/ChaosEditor/Source/FractureEditor/Private/SGeometryCollectionOutliner.h, строка 235 · prototype

```
bool FGeometryCollectionTreeItemBone::IsValidBone() const
```

[Разбор связанной реализации](symbols-0221.md#sym-220264)

<a id="sym-220360"></a>

## FGeometryCollectionTreeItemBone::GetBoneIndex

Plugins/Experimental/ChaosEditor/Source/FractureEditor/Private/SGeometryCollectionOutliner.h, строка 236 · function

```
int32 FGeometryCollectionTreeItemBone::GetBoneIndex() const
```

AST · строки 236–236

```
236 Возвращает BoneIndex
```

<a id="sym-220361"></a>

## FGeometryCollectionTreeItemBone::GetComponent

Plugins/Experimental/ChaosEditor/Source/FractureEditor/Private/SGeometryCollectionOutliner.h, строка 237 · function

```
UGeometryCollectionComponent * FGeometryCollectionTreeItemBone::GetComponent() const
```

Возвращает результат ParentComponentItem->GetComponent без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 237–237

```
237 Возвращает ParentComponentItem->GetComponent()
```

<a id="sym-220362"></a>

## FGeometryCollectionTreeItemBone::HasChildren

Plugins/Experimental/ChaosEditor/Source/FractureEditor/Private/SGeometryCollectionOutliner.h, строка 238 · prototype

```
bool FGeometryCollectionTreeItemBone::HasChildren() const
```

[Разбор связанной реализации](symbols-0221.md#sym-220284)

<a id="sym-220363"></a>

## FGeometryCollectionTreeItemBone::OnDragDetected

Plugins/Experimental/ChaosEditor/Source/FractureEditor/Private/SGeometryCollectionOutliner.h, строка 241 · prototype

```
FReply FGeometryCollectionTreeItemBone::OnDragDetected(const FGeometry & MyGeometry,const FPointerEvent & MouseEvent)
```

[Разбор связанной реализации](symbols-0221.md#sym-220207)

<a id="sym-220364"></a>

## FGeometryCollectionTreeItemBone::OnDrop

Plugins/Experimental/ChaosEditor/Source/FractureEditor/Private/SGeometryCollectionOutliner.h, строка 242 · prototype

```
FReply FGeometryCollectionTreeItemBone::OnDrop(const FDragDropEvent & DragDropEvent)
```

[Разбор связанной реализации](symbols-0221.md#sym-220208)

<a id="sym-220365"></a>

## FGeometryCollectionTreeItemBone::OnDragEnter

Plugins/Experimental/ChaosEditor/Source/FractureEditor/Private/SGeometryCollectionOutliner.h, строка 243 · prototype

```
void FGeometryCollectionTreeItemBone::OnDragEnter(FDragDropEvent const & InDragDropEvent)
```

[Разбор связанной реализации](symbols-0221.md#sym-220206)

<a id="sym-220366"></a>

## FGeometryCollectionTreeItemBone::UpdateItemFromCollection

Plugins/Experimental/ChaosEditor/Source/FractureEditor/Private/SGeometryCollectionOutliner.h, строка 246 · prototype

```
void FGeometryCollectionTreeItemBone::UpdateItemFromCollection()
```

[Разбор связанной реализации](symbols-0221.md#sym-220261)

<a id="sym-220367"></a>

## FGeometryCollectionTreeItemBone::GetDataCollectionFacade

Plugins/Experimental/ChaosEditor/Source/FractureEditor/Private/SGeometryCollectionOutliner.h, строка 248 · prototype

```
const FGeometryCollectionItemDataFacade & FGeometryCollectionTreeItemBone::GetDataCollectionFacade() const
```

[Разбор связанной реализации](symbols-0221.md#sym-220260)

<a id="sym-220368"></a>

## SGeometryCollectionOutlinerRow::SLATE_BEGIN_ARGS

Plugins/Experimental/ChaosEditor/Source/FractureEditor/Private/SGeometryCollectionOutliner.h, строка 288 · function

```
SGeometryCollectionOutlinerRow::SLATE_BEGIN_ARGS(SGeometryCollectionOutlinerRow)
```

AST · строки 288–288

```
288 Пустое тело функции.
```

<a id="sym-220369"></a>

## SGeometryCollectionOutlinerRow::SLATE_END_ARGS

Plugins/Experimental/ChaosEditor/Source/FractureEditor/Private/SGeometryCollectionOutliner.h, строка 289 · prototype

```
SGeometryCollectionOutlinerRow::SLATE_END_ARGS()
```

[Одноимённые определения макроса](macros.md#macro-1809)

<a id="sym-220370"></a>

## SGeometryCollectionOutlinerRow::Construct

Plugins/Experimental/ChaosEditor/Source/FractureEditor/Private/SGeometryCollectionOutliner.h, строка 293 · function

```
void SGeometryCollectionOutlinerRow::Construct(const FArguments & InArgs,TSharedRef<STableViewBase> OwnerTableView,FGeometryCollectionTreeItemBonePtr InItemToEdit)
```

AST · строки 293–303

```
295 Записывает в Item значение InItemToEdit
296 Вызывает SMultiColumnTableRow<FGeometryCollectionTreeItemBonePtr>::Construct( FSuperRowType::FArguments() .OnDragDetected(Item.Get(), &FGeometryCollectionTreeItem::OnDragDetected) .OnDrop(Item.Get(), &FGeometryCollectionTreeItem::OnDrop) .OnDragEnter(Item.Get(), &FGeometryCollectionTreeItem::OnDragEnter) .OnDragLeave(Item.Get(), &FGeometryCollectionTreeItem::OnDragLeave) , OwnerTableView)
```

<a id="sym-220371"></a>

## SGeometryCollectionOutliner::DECLARE_DELEGATE_TwoParams

Plugins/Experimental/ChaosEditor/Source/FractureEditor/Private/SGeometryCollectionOutliner.h, строка 308 · prototype

```
SGeometryCollectionOutliner::DECLARE_DELEGATE_TwoParams(FOnBoneSelectionChanged,UGeometryCollectionComponent *,TArray<int32> &)
```

Явное объявление · строки 308–308

```
Объявляет одноадресный делегат. Аргументы объявления — (FOnBoneSelectionChanged,UGeometryCollectionComponent *,TArray<int32> &). Вызов макроса создаёт тип; выполнение привязанных обработчиков происходит при обращении к экземпляру делегата.
Source/Runtime/Core/Public/Delegates/DelegateCombinations.h:57  UE_PRIVATE_DECLARE_DELEGATE(DelegateName, void(Param1Type, Param2Type))
```

<a id="sym-220372"></a>

## SGeometryCollectionOutliner::SLATE_BEGIN_ARGS

Plugins/Experimental/ChaosEditor/Source/FractureEditor/Private/SGeometryCollectionOutliner.h, строка 310 · function

```
SGeometryCollectionOutliner::SLATE_BEGIN_ARGS(SGeometryCollectionOutliner)
```

AST · строки 310–311

```
311 Пустое тело функции.
```

<a id="sym-220373"></a>

## SGeometryCollectionOutliner::Construct

Plugins/Experimental/ChaosEditor/Source/FractureEditor/Private/SGeometryCollectionOutliner.h, строка 318 · prototype

```
void SGeometryCollectionOutliner::Construct(const FArguments & InArgs)
```

[Разбор связанной реализации](symbols-0221.md#sym-220211)

<a id="sym-220374"></a>

## SGeometryCollectionOutliner::RegenerateItems

Plugins/Experimental/ChaosEditor/Source/FractureEditor/Private/SGeometryCollectionOutliner.h, строка 320 · prototype

```
void SGeometryCollectionOutliner::RegenerateItems()
```

[Разбор связанной реализации](symbols-0221.md#sym-220213)

<a id="sym-220375"></a>

## SGeometryCollectionOutliner::RegenerateHeader

Plugins/Experimental/ChaosEditor/Source/FractureEditor/Private/SGeometryCollectionOutliner.h, строка 321 · prototype

```
void SGeometryCollectionOutliner::RegenerateHeader()
```

[Разбор связанной реализации](symbols-0221.md#sym-220212)

<a id="sym-220376"></a>

## SGeometryCollectionOutliner::RegenerateRootData

Plugins/Experimental/ChaosEditor/Source/FractureEditor/Private/SGeometryCollectionOutliner.h, строка 322 · prototype

```
void SGeometryCollectionOutliner::RegenerateRootData()
```

[Разбор связанной реализации](symbols-0221.md#sym-220214)

<a id="sym-220377"></a>

## SGeometryCollectionOutliner::MakeTreeRowWidget

Plugins/Experimental/ChaosEditor/Source/FractureEditor/Private/SGeometryCollectionOutliner.h, строка 324 · prototype

```
TSharedRef<ITableRow> SGeometryCollectionOutliner::MakeTreeRowWidget(FGeometryCollectionTreeItemPtr InInfo,const TSharedRef<STableViewBase> & OwnerTable)
```

[Разбор связанной реализации](symbols-0221.md#sym-220215)

<a id="sym-220378"></a>

## SGeometryCollectionOutliner::OnGeneratePinnedRowWidget

Plugins/Experimental/ChaosEditor/Source/FractureEditor/Private/SGeometryCollectionOutliner.h, строка 325 · prototype

```
TSharedRef<ITableRow> SGeometryCollectionOutliner::OnGeneratePinnedRowWidget(FGeometryCollectionTreeItemPtr InItem,const TSharedRef<STableViewBase> & InOwnerTable,bool bPinned)
```

[Разбор связанной реализации](symbols-0221.md#sym-220216)

<a id="sym-220379"></a>

## SGeometryCollectionOutliner::OnGetChildren

Plugins/Experimental/ChaosEditor/Source/FractureEditor/Private/SGeometryCollectionOutliner.h, строка 326 · prototype

```
void SGeometryCollectionOutliner::OnGetChildren(TSharedPtr<FGeometryCollectionTreeItem> InInfo,TArray<TSharedPtr<FGeometryCollectionTreeItem>> & OutChildren)
```

Реализация для этой записи пока не установлена.

<a id="sym-220380"></a>

## SGeometryCollectionOutliner::OnOpenContextMenu

Plugins/Experimental/ChaosEditor/Source/FractureEditor/Private/SGeometryCollectionOutliner.h, строка 327 · prototype

```
TSharedPtr<SWidget> SGeometryCollectionOutliner::OnOpenContextMenu()
```

[Разбор связанной реализации](symbols-0221.md#sym-220218)

<a id="sym-220381"></a>

## SGeometryCollectionOutliner::UpdateGeometryCollection

Plugins/Experimental/ChaosEditor/Source/FractureEditor/Private/SGeometryCollectionOutliner.h, строка 329 · prototype

```
void SGeometryCollectionOutliner::UpdateGeometryCollection()
```

[Разбор связанной реализации](symbols-0221.md#sym-220219)

<a id="sym-220382"></a>

## SGeometryCollectionOutliner::SetComponents

Plugins/Experimental/ChaosEditor/Source/FractureEditor/Private/SGeometryCollectionOutliner.h, строка 330 · prototype

```
void SGeometryCollectionOutliner::SetComponents(const TArray<UGeometryCollectionComponent * > & InNewComponents)
```

[Разбор связанной реализации](symbols-0221.md#sym-220220)

<a id="sym-220383"></a>

## SGeometryCollectionOutliner::SetBoneSelection

Plugins/Experimental/ChaosEditor/Source/FractureEditor/Private/SGeometryCollectionOutliner.h, строка 331 · prototype

```
void SGeometryCollectionOutliner::SetBoneSelection(UGeometryCollectionComponent * RootComponent,const TArray<int32> & InSelection,bool bClearCurrentSelection,int32 FocusBoneIdx=-1)
```

[Разбор связанной реализации](symbols-0221.md#sym-220226)

<a id="sym-220384"></a>

## SGeometryCollectionOutliner::GetBoneSelectionCount

Plugins/Experimental/ChaosEditor/Source/FractureEditor/Private/SGeometryCollectionOutliner.h, строка 332 · prototype

```
int32 SGeometryCollectionOutliner::GetBoneSelectionCount() const
```

[Разбор связанной реализации](symbols-0221.md#sym-220224)

<a id="sym-220385"></a>

## SGeometryCollectionOutliner::GetBoneDisplayedCount

Plugins/Experimental/ChaosEditor/Source/FractureEditor/Private/SGeometryCollectionOutliner.h, строка 333 · prototype

```
int32 SGeometryCollectionOutliner::GetBoneDisplayedCount() const
```

[Разбор связанной реализации](symbols-0221.md#sym-220225)

<a id="sym-220386"></a>

## SGeometryCollectionOutliner::SetInitialDynamicState

Plugins/Experimental/ChaosEditor/Source/FractureEditor/Private/SGeometryCollectionOutliner.h, строка 335 · prototype

```
void SGeometryCollectionOutliner::SetInitialDynamicState(int32 InDynamicState)
```

[Разбор связанной реализации](symbols-0221.md#sym-220228)

<a id="sym-220387"></a>

## SGeometryCollectionOutliner::SetAnchored

Plugins/Experimental/ChaosEditor/Source/FractureEditor/Private/SGeometryCollectionOutliner.h, строка 336 · prototype

```
void SGeometryCollectionOutliner::SetAnchored(bool bAnchored)
```

[Разбор связанной реализации](symbols-0221.md#sym-220229)

<a id="sym-220388"></a>

## SGeometryCollectionOutliner::ExpandAll

Plugins/Experimental/ChaosEditor/Source/FractureEditor/Private/SGeometryCollectionOutliner.h, строка 338 · prototype

```
void SGeometryCollectionOutliner::ExpandAll()
```

[Разбор связанной реализации](symbols-0221.md#sym-220221)

<a id="sym-220389"></a>

## SGeometryCollectionOutliner::ExpandRecursive

Plugins/Experimental/ChaosEditor/Source/FractureEditor/Private/SGeometryCollectionOutliner.h, строка 339 · prototype

```
void SGeometryCollectionOutliner::ExpandRecursive(TSharedPtr<FGeometryCollectionTreeItem> TreeItem,bool bInExpansionState) const
```

[Разбор связанной реализации](symbols-0221.md#sym-220222)

<a id="sym-220390"></a>

## SGeometryCollectionOutliner::SetHistogramSelection

Plugins/Experimental/ChaosEditor/Source/FractureEditor/Private/SGeometryCollectionOutliner.h, строка 342 · prototype

```
void SGeometryCollectionOutliner::SetHistogramSelection(UGeometryCollectionComponent * RootComponent,TArray<int32> & SelectedBones)
```

[Разбор связанной реализации](symbols-0221.md#sym-220223)

Комментарий исходника

```
Set the histogram filter on the component matching RootComponent.
```

<a id="sym-220391"></a>

## SGeometryCollectionOutliner::OnSelectionChanged

Plugins/Experimental/ChaosEditor/Source/FractureEditor/Private/SGeometryCollectionOutliner.h, строка 345 · prototype

```
void SGeometryCollectionOutliner::OnSelectionChanged(FGeometryCollectionTreeItemPtr Item,ESelectInfo::Type SelectInfo)
```

[Разбор связанной реализации](symbols-0221.md#sym-220227)

<a id="sym-220392"></a>

## SGeometryCollectionStatisticsRow::SLATE_BEGIN_ARGS

Plugins/Experimental/ChaosEditor/Source/FractureEditor/Private/SGeometryCollectionStatistics.cpp, строка 20 · function

```
SGeometryCollectionStatisticsRow::SLATE_BEGIN_ARGS(SGeometryCollectionStatisticsRow)
```

AST · строки 20–20

```
20 Пустое тело функции.
```

<a id="sym-220393"></a>

## SGeometryCollectionStatisticsRow::Construct

Plugins/Experimental/ChaosEditor/Source/FractureEditor/Private/SGeometryCollectionStatistics.cpp, строка 34 · function

```
void SGeometryCollectionStatisticsRow::Construct(const FArguments & InArgs,const TSharedRef<STableViewBase> & InOwnerTableView)
```

AST · строки 34–41

```
36 Записывает в Name значение InArgs._Name
37 Записывает в NumBones значение InArgs._NumBones
38 Записывает в NumConvex значение InArgs._NumConvex
39 Записывает в TextColor значение InArgs._TextColor
40 Вызывает SMultiColumnTableRow<TSharedPtr<int32> >::Construct(FSuperRowType::FArguments(), InOwnerTableView)
```

<a id="sym-220394"></a>

## SGeometryCollectionStatisticsRow::GenerateWidgetForColumn

Plugins/Experimental/ChaosEditor/Source/FractureEditor/Private/SGeometryCollectionStatistics.cpp, строка 46 · function

```
BEGIN_SLATE_FUNCTION_BUILD_OPTIMIZATION TSharedRef<SWidget> SGeometryCollectionStatisticsRow::GenerateWidgetForColumn(const FName & ColumnName)
```

AST · строки 46–70

```
48 Объявляет — FText ColumnText;
50 Если (ColumnName == GeometryCollectionStatisticsUI::NameLabel)
52   Записывает в ColumnText значение Name
54 Иначе
54   Если (ColumnName == GeometryCollectionStatisticsUI::NumBonesLabel)
56     Записывает в ColumnText значение NumBones
58   Иначе
58     Если (ColumnName == GeometryCollectionStatisticsUI::NumConvexLabel)
60       Записывает в ColumnText значение NumConvex
63 Возвращает SNew(SBox) .Padding(FMargin(4.0, 0.0)) [ SNew(STextBlock) .ColorAndOpacity(TextColor) .Text(ColumnText) ]
```

<a id="sym-220395"></a>

## SGeometryCollectionStatistics::Construct

Plugins/Experimental/ChaosEditor/Source/FractureEditor/Private/SGeometryCollectionStatistics.cpp, строка 81 · function

```
void SGeometryCollectionStatistics::Construct(const FArguments & InArgs)
```

AST · строки 81–100

```
83 Операция — ChildSlot [ SAssignNew(StatListView, SListView<FListItemPtr>) .ListItemsSource(&StatItems) .OnGenerateRow(this, &SGeometryCollectionStatistics::HandleGenerateRow) .HeaderRow ( SNew(SHeaderRow) +SHeaderRow::Column(GeometryCollectionStatisticsUI::NameLabel) .DefaultLabel(LOCTEXT("NameColumnHeaderName", "Name")) +SHeaderRow::Column(GeometryCollectionStatisticsUI::NumBonesLabel) .DefaultLabel(LOCTEXT("NumBonesColumnHeaderName", "Num Bones")) + SHeaderRow::Column(GeometryCollectionStatisticsUI::NumConvexLabel) .DefaultLabel(LOCTEXT("NumConvexColumnHeaderName", "Num Convex")) ) ]
```

<a id="sym-220396"></a>

## SGeometryCollectionStatistics::Refresh

Plugins/Experimental/ChaosEditor/Source/FractureEditor/Private/SGeometryCollectionStatistics.cpp, строка 102 · function

```
void SGeometryCollectionStatistics::Refresh()
```

Передаёт управление StatListView->RequestListRefresh без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 102–105

```
104 Вызывает StatListView->RequestListRefresh()
```

<a id="sym-220397"></a>

## SGeometryCollectionStatistics::SetStatistics

Plugins/Experimental/ChaosEditor/Source/FractureEditor/Private/SGeometryCollectionStatistics.cpp, строка 107 · function

```
void SGeometryCollectionStatistics::SetStatistics(const FGeometryCollectionStatistics & Stats)
```

AST · строки 107–140

```
109 Объявляет — UOutlinerSettings* OutlinerSettings = GetMutableDefault<UOutlinerSettings>();
110 Вызывает StatItems.Reset()
112 Цикл — for (int32 Level = 0; Level < Stats.CountsPerLevel.Num(); ++Level)
114   Объявляет — FSlateColor TextColor = FSlateColor::UseForeground();
115   Если (OutlinerSettings->ColorByLevel)
117     Записывает в TextColor значение FGeometryCollectionTreeItem::GetColorPerDepth(Level)
119   Объявляет — FStatRow Row { FText::Format(LOCTEXT("Level", "Level {0}"), FText::AsNumber(Level)), FText::AsNumber(Stats.CountsPerLevel[Level]), FText::AsNumber(Stats.ConvexCountPerLevel.IsValidIndex(Level)? Stats.ConvexCountPerLevel[Level]: 0), TextColor };
126   Вызывает StatItems.Emplace(MakeShared<FStatRow>(MoveTemp(Row)))
129 Объявляет — FStatRow Row { FText(LOCTEXT("Embedded", "Embedded")), FText::AsNumber(Stats.EmbeddedCount), FText::AsNumber(0), FSlateColor::UseForeground() };
136 Вызывает StatItems.Emplace(MakeShared<FStatRow>(MoveTemp(Row)))
139 Вызывает StatListView->RequestListRefresh()
```

<a id="sym-220398"></a>

## SGeometryCollectionStatistics::HandleGenerateRow

Plugins/Experimental/ChaosEditor/Source/FractureEditor/Private/SGeometryCollectionStatistics.cpp, строка 142 · function

```
TSharedRef<ITableRow> SGeometryCollectionStatistics::HandleGenerateRow(FListItemPtr InItem,const TSharedRef<STableViewBase> & OwnerTable) const
```

AST · строки 142–149

```
144 Возвращает SNew(SGeometryCollectionStatisticsRow, OwnerTable) .Name(InItem->Name) .NumBones(InItem->NumBones) .NumConvex(InItem->NumConvex) .TextColor(InItem->TextColor)
```

<a id="sym-220399"></a>

## SGeometryCollectionStatistics::SLATE_BEGIN_ARGS

Plugins/Experimental/ChaosEditor/Source/FractureEditor/Private/SGeometryCollectionStatistics.h, строка 20 · function

```
SGeometryCollectionStatistics::SLATE_BEGIN_ARGS(SGeometryCollectionStatistics)
```

AST · строки 20–21

```
21 Пустое тело функции.
```

<a id="sym-220400"></a>

## SGeometryCollectionStatistics::SLATE_END_ARGS

Plugins/Experimental/ChaosEditor/Source/FractureEditor/Private/SGeometryCollectionStatistics.h, строка 22 · prototype

```
SGeometryCollectionStatistics::SLATE_END_ARGS()
```

[Одноимённые определения макроса](macros.md#macro-1809)

<a id="sym-220401"></a>

## SGeometryCollectionStatistics::SetStatistics

Plugins/Experimental/ChaosEditor/Source/FractureEditor/Private/SGeometryCollectionStatistics.h, строка 31 · prototype

```
void SGeometryCollectionStatistics::SetStatistics(const FGeometryCollectionStatistics & Stats)
```

[Разбор связанной реализации](symbols-0221.md#sym-220397)

<a id="sym-220402"></a>

## SGeometryCollectionStatistics::Refresh

Plugins/Experimental/ChaosEditor/Source/FractureEditor/Private/SGeometryCollectionStatistics.h, строка 33 · prototype

```
void SGeometryCollectionStatistics::Refresh()
```

[Разбор связанной реализации](symbols-0221.md#sym-220396)

<a id="sym-220403"></a>

## SGeometryCollectionStatistics::HandleGenerateRow

Plugins/Experimental/ChaosEditor/Source/FractureEditor/Private/SGeometryCollectionStatistics.h, строка 49 · prototype

```
TSharedRef<ITableRow> SGeometryCollectionStatistics::HandleGenerateRow(FListItemPtr InItem,const TSharedRef<STableViewBase> & OwnerTable) const
```

[Разбор связанной реализации](symbols-0221.md#sym-220398)

Комментарий исходника

```
Callback for generating package info rows.
```

<a id="sym-220404"></a>

## FFractureEditorModule::StartupModule

Plugins/Experimental/ChaosEditor/Source/FractureEditor/Public/FractureEditor.h, строка 18 · prototype

```
void FFractureEditorModule::StartupModule()
```

[Разбор связанной реализации](symbols-0219.md#sym-218701)

Комментарий исходника

```
IModuleInterface implementation
```

<a id="sym-220405"></a>

## FFractureEditorModule::ShutdownModule

Plugins/Experimental/ChaosEditor/Source/FractureEditor/Public/FractureEditor.h, строка 19 · prototype

```
void FFractureEditorModule::ShutdownModule()
```

[Разбор связанной реализации](symbols-0219.md#sym-218702)

<a id="sym-220406"></a>

## FFractureEditorModule::GetToolBarExtensibilityManager

Plugins/Experimental/ChaosEditor/Source/FractureEditor/Public/FractureEditor.h, строка 22 · prototype

```
TSharedPtr<FExtensibilityManager> FFractureEditorModule::GetToolBarExtensibilityManager() const
```

[Разбор связанной реализации](symbols-0219.md#sym-218703)

Комментарий исходника

```
Extensibility Manager for Adding Fracture Tools *
```

<a id="sym-220407"></a>

## UFractureEditorMode::UFractureEditorMode

Plugins/Experimental/ChaosEditor/Source/FractureEditor/Public/FractureEditorMode.h, строка 27 · prototype

```
UFractureEditorMode::UFractureEditorMode()
```

[Разбор связанной реализации](symbols-0219.md#sym-218711)

<a id="sym-220408"></a>

## UFractureEditorMode::~UFractureEditorMode

Plugins/Experimental/ChaosEditor/Source/FractureEditor/Public/FractureEditorMode.h, строка 28 · prototype

```
UFractureEditorMode::~UFractureEditorMode()
```

[Разбор связанной реализации](symbols-0219.md#sym-218712)

<a id="sym-220409"></a>

## UFractureEditorMode::Enter

Plugins/Experimental/ChaosEditor/Source/FractureEditor/Public/FractureEditorMode.h, строка 34 · prototype

```
void UFractureEditorMode::Enter()
```

[Разбор связанной реализации](symbols-0219.md#sym-218713)

Комментарий исходника

```
UEdMode interface
```

<a id="sym-220410"></a>

## UFractureEditorMode::Exit

Plugins/Experimental/ChaosEditor/Source/FractureEditor/Public/FractureEditorMode.h, строка 35 · prototype

```
void UFractureEditorMode::Exit()
```

[Разбор связанной реализации](symbols-0219.md#sym-218714)

<a id="sym-220411"></a>

## UFractureEditorMode::Tick

Plugins/Experimental/ChaosEditor/Source/FractureEditor/Public/FractureEditorMode.h, строка 37 · prototype

```
void UFractureEditorMode::Tick(FEditorViewportClient * ViewportClient,float DeltaTime)
```

[Разбор связанной реализации](symbols-0219.md#sym-218719)

<a id="sym-220412"></a>

## UFractureEditorMode::Render

Plugins/Experimental/ChaosEditor/Source/FractureEditor/Public/FractureEditorMode.h, строка 38 · prototype

```
void UFractureEditorMode::Render(const FSceneView * View,FViewport * Viewport,FPrimitiveDrawInterface * PDI)
```

[Разбор связанной реализации](symbols-0219.md#sym-218720)

<a id="sym-220413"></a>

## UFractureEditorMode::DrawHUD

Plugins/Experimental/ChaosEditor/Source/FractureEditor/Public/FractureEditorMode.h, строка 39 · prototype

```
void UFractureEditorMode::DrawHUD(FEditorViewportClient * ViewportClient,FViewport * Viewport,const FSceneView * View,FCanvas * Canvas)
```

[Разбор связанной реализации](symbols-0219.md#sym-218721)

<a id="sym-220414"></a>

## UFractureEditorMode::CreateToolkit

Plugins/Experimental/ChaosEditor/Source/FractureEditor/Public/FractureEditorMode.h, строка 41 · prototype

```
void UFractureEditorMode::CreateToolkit()
```

[Разбор связанной реализации](symbols-0219.md#sym-218723)

<a id="sym-220415"></a>

## UFractureEditorMode::UsesToolkits

Plugins/Experimental/ChaosEditor/Source/FractureEditor/Public/FractureEditorMode.h, строка 42 · prototype

```
bool UFractureEditorMode::UsesToolkits() const
```

[Разбор связанной реализации](symbols-0219.md#sym-218724)

<a id="sym-220416"></a>

## UFractureEditorMode::InputKey

Plugins/Experimental/ChaosEditor/Source/FractureEditor/Public/FractureEditorMode.h, строка 43 · prototype

```
bool UFractureEditorMode::InputKey(FEditorViewportClient * ViewportClient,FViewport * Viewport,FKey Key,EInputEvent Event)
```

[Разбор связанной реализации](symbols-0219.md#sym-218725)

<a id="sym-220417"></a>

## UFractureEditorMode::HandleClick

Plugins/Experimental/ChaosEditor/Source/FractureEditor/Public/FractureEditorMode.h, строка 44 · prototype

```
bool UFractureEditorMode::HandleClick(FEditorViewportClient * InViewportClient,HHitProxy * HitProxy,const FViewportClick & Click)
```

[Разбор связанной реализации](symbols-0219.md#sym-218726)

<a id="sym-220418"></a>

## UFractureEditorMode::SelectFromClick

Plugins/Experimental/ChaosEditor/Source/FractureEditor/Public/FractureEditorMode.h, строка 47 · prototype

```
bool UFractureEditorMode::SelectFromClick(HHitProxy * HitProxy,bool bCtrlDown,bool bShiftDown)
```

[Разбор связанной реализации](symbols-0219.md#sym-218727)

Комментарий исходника

```
Helper for HandleClick, exposed to allow other code paths to handle clicks via the same code path
```

<a id="sym-220419"></a>

## UFractureEditorMode::ComputeBoundingBoxForViewportFocus

Plugins/Experimental/ChaosEditor/Source/FractureEditor/Public/FractureEditorMode.h, строка 49 · prototype

```
bool UFractureEditorMode::ComputeBoundingBoxForViewportFocus(AActor * Actor,UPrimitiveComponent * PrimitiveComponent,FBox & InOutBox) const
```

[Разбор связанной реализации](symbols-0219.md#sym-218733)

<a id="sym-220420"></a>

## UFractureEditorMode::GetPivotForOrbit

Plugins/Experimental/ChaosEditor/Source/FractureEditor/Public/FractureEditorMode.h, строка 50 · prototype

```
bool UFractureEditorMode::GetPivotForOrbit(FVector & OutPivot) const
```

[Разбор связанной реализации](symbols-0219.md#sym-218734)

<a id="sym-220421"></a>

## UFractureEditorMode::InputAxis

Plugins/Experimental/ChaosEditor/Source/FractureEditor/Public/FractureEditorMode.h, строка 54 · prototype

```
bool UFractureEditorMode::InputAxis(FEditorViewportClient * InViewportClient,FViewport * InViewport,int32 ControllerId,FKey Key,float Delta,float DeltaTime)
```

[Разбор связанной реализации](symbols-0219.md#sym-218728)

Комментарий исходника

```
ILegacyEdModeViewportInterface
```

<a id="sym-220422"></a>

## UFractureEditorMode::RequiresLegacyViewportInteractions

Plugins/Experimental/ChaosEditor/Source/FractureEditor/Public/FractureEditorMode.h, строка 55 · function

```
bool UFractureEditorMode::RequiresLegacyViewportInteractions() const
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 55–55

```
55 Возвращает false
```

<a id="sym-220423"></a>

## UFractureEditorMode::BoxSelect

Plugins/Experimental/ChaosEditor/Source/FractureEditor/Public/FractureEditorMode.h, строка 58 · prototype

```
bool UFractureEditorMode::BoxSelect(FBox & InBox,bool InSelect=true)
```

[Разбор связанной реализации](symbols-0219.md#sym-218729)

Комментарий исходника

```
ILegacyEdModeSelectInterface
```

<a id="sym-220424"></a>

## UFractureEditorMode::FrustumSelect

Plugins/Experimental/ChaosEditor/Source/FractureEditor/Public/FractureEditorMode.h, строка 59 · prototype

```
bool UFractureEditorMode::FrustumSelect(const FConvexVolume & InFrustum,FEditorViewportClient * InViewportClient,bool InSelect)
```

[Разбор связанной реализации](symbols-0219.md#sym-218730)

<a id="sym-220425"></a>

## UFractureEditorMode::UpdateSelectionInFrustum

Plugins/Experimental/ChaosEditor/Source/FractureEditor/Public/FractureEditorMode.h, строка 62 · prototype

```
bool UFractureEditorMode::UpdateSelectionInFrustum(const FConvexVolume & InFrustum,AActor * Actor,bool bStrictDragSelection,bool bAppend,bool bRemove)
```

[Разбор связанной реализации](symbols-0219.md#sym-218731)

Комментарий исходника

```
Helpers for FrustumSelect + to expose similar selection functionality to other code
```

<a id="sym-220426"></a>

## UFractureEditorMode::UpdateSelection

Plugins/Experimental/ChaosEditor/Source/FractureEditor/Public/FractureEditorMode.h, строка 63 · prototype

```
bool UFractureEditorMode::UpdateSelection(const TArray<int32> & PreviousSelection,TArray<int32> & Bones,bool bAppend,bool bRemove)
```

[Разбор связанной реализации](symbols-0219.md#sym-218732)

<a id="sym-220427"></a>

## UFractureEditorMode::MatchesContext

Plugins/Experimental/ChaosEditor/Source/FractureEditor/Public/FractureEditorMode.h, строка 66 · prototype

```
bool UFractureEditorMode::MatchesContext(const FTransactionContext & InContext,const TArray<TPair<UObject *,FTransactionObjectEvent>> & TransactionObjectContexts) const
```

[Разбор связанной реализации](symbols-0219.md#sym-218715)

Комментарий исходника

```
FEditorUndoClient interface
```

<a id="sym-220428"></a>

## UFractureEditorMode::PostUndo

Plugins/Experimental/ChaosEditor/Source/FractureEditor/Public/FractureEditorMode.h, строка 67 · prototype

```
void UFractureEditorMode::PostUndo(bool bSuccess)
```

[Разбор связанной реализации](symbols-0219.md#sym-218716)

<a id="sym-220429"></a>

## UFractureEditorMode::PostRedo

Plugins/Experimental/ChaosEditor/Source/FractureEditor/Public/FractureEditorMode.h, строка 68 · prototype

```
void UFractureEditorMode::PostRedo(bool bSuccess)
```

[Разбор связанной реализации](symbols-0219.md#sym-218717)

<a id="sym-220430"></a>

## UFractureEditorMode::RefreshOutlinerWithCurrentSelection

Plugins/Experimental/ChaosEditor/Source/FractureEditor/Public/FractureEditorMode.h, строка 72 · prototype

```
void UFractureEditorMode::RefreshOutlinerWithCurrentSelection()
```

[Разбор связанной реализации](symbols-0219.md#sym-218737)

Комментарий исходника

```
Used to update outliner when the selection hasn't change -- needed because the outliner is not built yet when Enter() is called
TODO: We may be able to remove this function if we can find a way to invoke Enter's current selection-update logic after the outliner UI is built
```

<a id="sym-220431"></a>

## UFractureEditorMode::OnUndoRedo

Plugins/Experimental/ChaosEditor/Source/FractureEditor/Public/FractureEditorMode.h, строка 75 · prototype

```
void UFractureEditorMode::OnUndoRedo()
```

[Разбор связанной реализации](symbols-0219.md#sym-218735)

<a id="sym-220432"></a>

## UFractureEditorMode::OnActorSelectionChanged

Plugins/Experimental/ChaosEditor/Source/FractureEditor/Public/FractureEditorMode.h, строка 76 · prototype

```
void UFractureEditorMode::OnActorSelectionChanged(const TArray<UObject * > & NewSelection,bool bForceRefresh)
```

[Разбор связанной реализации](symbols-0219.md#sym-218736)

<a id="sym-220433"></a>

## UFractureEditorMode::GetComponentGlobalBounds

Plugins/Experimental/ChaosEditor/Source/FractureEditor/Public/FractureEditorMode.h, строка 77 · prototype

```
void UFractureEditorMode::GetComponentGlobalBounds(UGeometryCollectionComponent * GeometryCollectionComponent,TArray<FBox> & BoundsPerBone) const
```

[Разбор связанной реализации](symbols-0219.md#sym-218739)

<a id="sym-220434"></a>

## UFractureEditorMode::SelectionStateChanged

Plugins/Experimental/ChaosEditor/Source/FractureEditor/Public/FractureEditorMode.h, строка 78 · prototype

```
void UFractureEditorMode::SelectionStateChanged()
```

[Разбор связанной реализации](symbols-0219.md#sym-218740)

<a id="sym-220435"></a>

## UFractureEditorMode::HandlePackageReloaded

Plugins/Experimental/ChaosEditor/Source/FractureEditor/Public/FractureEditorMode.h, строка 81 · prototype

```
void UFractureEditorMode::HandlePackageReloaded(const EPackageReloadPhase InPackageReloadPhase,FPackageReloadedEvent * InPackageReloadedEvent)
```

[Разбор связанной реализации](symbols-0219.md#sym-218741)

Комментарий исходника

```
Handle package reloading (might be our geometry collection)
```

<a id="sym-220436"></a>

## UFractureEditorMode::TransformFrustum

Plugins/Experimental/ChaosEditor/Source/FractureEditor/Public/FractureEditorMode.h, строка 83 · prototype

```
FConvexVolume UFractureEditorMode::TransformFrustum(const FConvexVolume & InFrustum,const FMatrix & InMatrix)
```

[Разбор связанной реализации](symbols-0219.md#sym-218742)

<a id="sym-220437"></a>

## UFractureEditorMode::GetVolumeFromBox

Plugins/Experimental/ChaosEditor/Source/FractureEditor/Public/FractureEditorMode.h, строка 84 · prototype

```
FConvexVolume UFractureEditorMode::GetVolumeFromBox(const FBox & InBox)
```

[Разбор связанной реализации](symbols-0219.md#sym-218743)

<a id="sym-220438"></a>

## UFractureEditorMode::ConfigureRealTimeViewportsOverride

Plugins/Experimental/ChaosEditor/Source/FractureEditor/Public/FractureEditorMode.h, строка 86 · prototype

```
void UFractureEditorMode::ConfigureRealTimeViewportsOverride(bool bEnable)
```

[Разбор связанной реализации](symbols-0219.md#sym-218718)

<a id="sym-220439"></a>

## UFractureEditorMode::RenderSelectionAsBoxes

Plugins/Experimental/ChaosEditor/Source/FractureEditor/Public/FractureEditorMode.h, строка 88 · prototype

```
void UFractureEditorMode::RenderSelectionAsBoxes(const FSceneView * View,FViewport * Viewport,FPrimitiveDrawInterface * PDI)
```

[Разбор связанной реализации](symbols-0219.md#sym-218722)

<a id="sym-220440"></a>

## UFractureEditorMode::GetValidSelectedGeometryComponents

Plugins/Experimental/ChaosEditor/Source/FractureEditor/Public/FractureEditorMode.h, строка 95 · prototype

```
TArray<UGeometryCollectionComponent * > UFractureEditorMode::GetValidSelectedGeometryComponents()
```

[Разбор связанной реализации](symbols-0219.md#sym-218738)

Комментарий исходника

```
Return an array of all selected geometry collection components that are still valid/non-null
```

<a id="sym-220441"></a>

## UFractureModeCustomizationSettings::GetContainerName

Plugins/Experimental/ChaosEditor/Source/FractureEditor/Public/FractureEditorMode.h, строка 154 · function

```
FName UFractureModeCustomizationSettings::GetContainerName() const
```

Возвращает результат FName с аргументами "Editor". Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 154–154

```
154 Возвращает FName("Editor")
```

<a id="sym-220442"></a>

## UFractureModeCustomizationSettings::GetCategoryName

Plugins/Experimental/ChaosEditor/Source/FractureEditor/Public/FractureEditorMode.h, строка 155 · function

```
FName UFractureModeCustomizationSettings::GetCategoryName() const
```

Возвращает результат FName с аргументами "Plugins". Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 155–155

```
155 Возвращает FName("Plugins")
```

<a id="sym-220443"></a>

## UFractureModeCustomizationSettings::GetSectionName

Plugins/Experimental/ChaosEditor/Source/FractureEditor/Public/FractureEditorMode.h, строка 156 · function

```
FName UFractureModeCustomizationSettings::GetSectionName() const
```

Возвращает результат FName с аргументами "FractureEditor". Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 156–156

```
156 Возвращает FName("FractureEditor")
```

<a id="sym-220444"></a>

## UFractureModeCustomizationSettings::GetSectionText

Plugins/Experimental/ChaosEditor/Source/FractureEditor/Public/FractureEditorMode.h, строка 158 · function

```
FText UFractureModeCustomizationSettings::GetSectionText() const
```

Возвращает результат NSLOCTEXT с аргументами "FractureEditorMode", "FractureModeSettingsName", "Fracture Mode". Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 158–161

```
160 Возвращает NSLOCTEXT("FractureEditorMode", "FractureModeSettingsName", "Fracture Mode")
```

<a id="sym-220445"></a>

## UFractureModeCustomizationSettings::GetSectionDescription

Plugins/Experimental/ChaosEditor/Source/FractureEditor/Public/FractureEditorMode.h, строка 163 · function

```
FText UFractureModeCustomizationSettings::GetSectionDescription() const
```

Возвращает результат NSLOCTEXT с аргументами "FractureEditorMode", "FractureModeSettingsDescription", "Configure the Fracture Editor Mode plugin". Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 163–166

```
165 Возвращает NSLOCTEXT("FractureEditorMode", "FractureModeSettingsDescription", "Configure the Fracture Editor Mode plugin")
```

<a id="sym-220446"></a>

## FFractureViewSettingsCustomization::FFractureViewSettingsCustomization

Plugins/Experimental/ChaosEditor/Source/FractureEditor/Public/FractureEditorModeToolkit.h, строка 52 · prototype

```
FFractureViewSettingsCustomization::FFractureViewSettingsCustomization(FFractureEditorModeToolkit * FractureToolkit)
```

[Разбор связанной реализации](symbols-0219.md#sym-218745)

<a id="sym-220447"></a>

## FFractureViewSettingsCustomization::MakeInstance

Plugins/Experimental/ChaosEditor/Source/FractureEditor/Public/FractureEditorModeToolkit.h, строка 53 · prototype

```
TSharedRef<IDetailCustomization> FFractureViewSettingsCustomization::MakeInstance(FFractureEditorModeToolkit * FractureToolkit)
```

[Разбор связанной реализации](symbols-0219.md#sym-218746)

<a id="sym-220448"></a>

## FFractureViewSettingsCustomization::CustomizeDetails

Plugins/Experimental/ChaosEditor/Source/FractureEditor/Public/FractureEditorModeToolkit.h, строка 55 · prototype

```
void FFractureViewSettingsCustomization::CustomizeDetails(IDetailLayoutBuilder & DetailBuilder)
```

[Разбор связанной реализации](symbols-0219.md#sym-218747)

<a id="sym-220449"></a>

## FHistogramSettingsCustomization::FHistogramSettingsCustomization

Plugins/Experimental/ChaosEditor/Source/FractureEditor/Public/FractureEditorModeToolkit.h, строка 64 · prototype

```
FHistogramSettingsCustomization::FHistogramSettingsCustomization(FFractureEditorModeToolkit * FractureToolkit)
```

[Разбор связанной реализации](symbols-0219.md#sym-218749)

<a id="sym-220450"></a>

## FHistogramSettingsCustomization::MakeInstance

Plugins/Experimental/ChaosEditor/Source/FractureEditor/Public/FractureEditorModeToolkit.h, строка 65 · prototype

```
TSharedRef<IDetailCustomization> FHistogramSettingsCustomization::MakeInstance(FFractureEditorModeToolkit * FractureToolkit)
```

[Разбор связанной реализации](symbols-0219.md#sym-218750)

<a id="sym-220451"></a>

## FHistogramSettingsCustomization::CustomizeDetails

Plugins/Experimental/ChaosEditor/Source/FractureEditor/Public/FractureEditorModeToolkit.h, строка 67 · prototype

```
void FHistogramSettingsCustomization::CustomizeDetails(IDetailLayoutBuilder & DetailBuilder)
```

[Разбор связанной реализации](symbols-0219.md#sym-218751)

<a id="sym-220452"></a>

## FOutlinerSettingsCustomization::FOutlinerSettingsCustomization

Plugins/Experimental/ChaosEditor/Source/FractureEditor/Public/FractureEditorModeToolkit.h, строка 76 · prototype

```
FOutlinerSettingsCustomization::FOutlinerSettingsCustomization(FFractureEditorModeToolkit * FractureToolkit)
```

[Разбор связанной реализации](symbols-0219.md#sym-218752)

<a id="sym-220453"></a>

## FOutlinerSettingsCustomization::MakeInstance

Plugins/Experimental/ChaosEditor/Source/FractureEditor/Public/FractureEditorModeToolkit.h, строка 77 · prototype

```
TSharedRef<IDetailCustomization> FOutlinerSettingsCustomization::MakeInstance(FFractureEditorModeToolkit * FractureToolkit)
```

[Разбор связанной реализации](symbols-0219.md#sym-218753)

<a id="sym-220454"></a>

## FOutlinerSettingsCustomization::CustomizeDetails

Plugins/Experimental/ChaosEditor/Source/FractureEditor/Public/FractureEditorModeToolkit.h, строка 79 · prototype

```
void FOutlinerSettingsCustomization::CustomizeDetails(IDetailLayoutBuilder & DetailBuilder)
```

[Разбор связанной реализации](symbols-0219.md#sym-218754)

<a id="sym-220455"></a>

## FTextAndSlateColor::FTextAndSlateColor

Plugins/Experimental/ChaosEditor/Source/FractureEditor/Public/FractureEditorModeToolkit.h, строка 87 · function

```
FTextAndSlateColor::FTextAndSlateColor(const FText & InText,const FSlateColor & InColor)
```

AST · строки 87–90

```
88 Инициализирует — : Text(InText) , Color(InColor)
90 Пустое тело функции.
```

<a id="sym-220456"></a>

## FFractureEditorModeToolkit::FFractureEditorModeToolkit

Plugins/Experimental/ChaosEditor/Source/FractureEditor/Public/FractureEditorModeToolkit.h, строка 112 · prototype

```
UE_API FFractureEditorModeToolkit::FFractureEditorModeToolkit()
```

[Разбор связанной реализации](symbols-0219.md#sym-218755)

<a id="sym-220457"></a>

## FFractureEditorModeToolkit::~FFractureEditorModeToolkit

Plugins/Experimental/ChaosEditor/Source/FractureEditor/Public/FractureEditorModeToolkit.h, строка 113 · prototype

```
UE_API FFractureEditorModeToolkit::~FFractureEditorModeToolkit()
```

[Разбор связанной реализации](symbols-0219.md#sym-218756)

<a id="sym-220458"></a>

## FFractureEditorModeToolkit::Init

Plugins/Experimental/ChaosEditor/Source/FractureEditor/Public/FractureEditorModeToolkit.h, строка 116 · prototype

```
UE_API void FFractureEditorModeToolkit::Init(const TSharedPtr<IToolkitHost> & InitToolkitHost,TWeakObjectPtr<UEdMode> InOwningMode)
```

[Разбор связанной реализации](symbols-0219.md#sym-218766)

Комментарий исходника

```
FModeToolkit interface
```

<a id="sym-220459"></a>

## FFractureEditorModeToolkit::GetToolkitFName

Plugins/Experimental/ChaosEditor/Source/FractureEditor/Public/FractureEditorModeToolkit.h, строка 118 · prototype

```
UE_API FName FFractureEditorModeToolkit::GetToolkitFName() const
```

[Разбор связанной реализации](symbols-0219.md#sym-218808)

Комментарий исходника

```
IToolkit interface
```

<a id="sym-220460"></a>

## FFractureEditorModeToolkit::GetBaseToolkitName

Plugins/Experimental/ChaosEditor/Source/FractureEditor/Public/FractureEditorModeToolkit.h, строка 119 · prototype

```
UE_API FText FFractureEditorModeToolkit::GetBaseToolkitName() const
```

[Разбор связанной реализации](symbols-0219.md#sym-218809)

<a id="sym-220461"></a>

## FFractureEditorModeToolkit::GetEditorMode

Plugins/Experimental/ChaosEditor/Source/FractureEditor/Public/FractureEditorModeToolkit.h, строка 120 · prototype

```
UE_API class FEdMode * FFractureEditorModeToolkit::GetEditorMode() const
```

[Разбор связанной реализации](symbols-0219.md#sym-218810)

<a id="sym-220462"></a>

## FFractureEditorModeToolkit::GetInlineContent

Plugins/Experimental/ChaosEditor/Source/FractureEditor/Public/FractureEditorModeToolkit.h, строка 121 · prototype

```
UE_API TSharedPtr<class SWidget> FFractureEditorModeToolkit::GetInlineContent() const
```

[Разбор связанной реализации](symbols-0219.md#sym-218784)

<a id="sym-220463"></a>

## FFractureEditorModeToolkit::AddReferencedObjects

Plugins/Experimental/ChaosEditor/Source/FractureEditor/Public/FractureEditorModeToolkit.h, строка 124 · prototype

```
UE_API void FFractureEditorModeToolkit::AddReferencedObjects(FReferenceCollector & Collector)
```

[Разбор связанной реализации](symbols-0219.md#sym-218811)

Комментарий исходника

```
FGCObject interface
```

<a id="sym-220464"></a>

## FFractureEditorModeToolkit::GetReferencerName

Plugins/Experimental/ChaosEditor/Source/FractureEditor/Public/FractureEditorModeToolkit.h, строка 125 · function

```
FString FFractureEditorModeToolkit::GetReferencerName() const
```

Возвращает результат TEXT с аргументами "FFractureEditorModeToolkit". Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 125–128

```
127 Возвращает TEXT("FFractureEditorModeToolkit")
```

<a id="sym-220465"></a>

## FFractureEditorModeToolkit::ExecuteAction

Plugins/Experimental/ChaosEditor/Source/FractureEditor/Public/FractureEditorModeToolkit.h, строка 130 · prototype

```
UE_API void FFractureEditorModeToolkit::ExecuteAction(UFractureActionTool * InActionTool)
```

[Разбор связанной реализации](symbols-0219.md#sym-218831)

<a id="sym-220466"></a>

## FFractureEditorModeToolkit::CanExecuteAction

Plugins/Experimental/ChaosEditor/Source/FractureEditor/Public/FractureEditorModeToolkit.h, строка 131 · prototype

```
UE_API bool FFractureEditorModeToolkit::CanExecuteAction(UFractureActionTool * InActionTool) const
```

[Разбор связанной реализации](symbols-0219.md#sym-218833)

<a id="sym-220467"></a>

## FFractureEditorModeToolkit::CanSetModalTool

Plugins/Experimental/ChaosEditor/Source/FractureEditor/Public/FractureEditorModeToolkit.h, строка 133 · prototype

```
UE_API bool FFractureEditorModeToolkit::CanSetModalTool(UFractureModalTool * InActiveTool) const
```

[Разбор связанной реализации](symbols-0219.md#sym-218835)

<a id="sym-220468"></a>

## FFractureEditorModeToolkit::SetActiveTool

Plugins/Experimental/ChaosEditor/Source/FractureEditor/Public/FractureEditorModeToolkit.h, строка 134 · prototype

```
UE_API void FFractureEditorModeToolkit::SetActiveTool(UFractureModalTool * InActiveTool)
```

[Разбор связанной реализации](symbols-0219.md#sym-218836)

<a id="sym-220469"></a>

## FFractureEditorModeToolkit::GetActiveTool

Plugins/Experimental/ChaosEditor/Source/FractureEditor/Public/FractureEditorModeToolkit.h, строка 135 · prototype

```
UE_API UFractureModalTool * FFractureEditorModeToolkit::GetActiveTool() const
```

[Разбор связанной реализации](symbols-0219.md#sym-218839)

<a id="sym-220470"></a>

## FFractureEditorModeToolkit::IsActiveTool

Plugins/Experimental/ChaosEditor/Source/FractureEditor/Public/FractureEditorModeToolkit.h, строка 136 · prototype

```
UE_API bool FFractureEditorModeToolkit::IsActiveTool(UFractureModalTool * InActiveTool)
```

[Разбор связанной реализации](symbols-0219.md#sym-218840)

<a id="sym-220471"></a>

## FFractureEditorModeToolkit::ShutdownActiveTool

Plugins/Experimental/ChaosEditor/Source/FractureEditor/Public/FractureEditorModeToolkit.h, строка 137 · prototype

```
UE_API void FFractureEditorModeToolkit::ShutdownActiveTool()
```

[Разбор связанной реализации](symbols-0219.md#sym-218834)

<a id="sym-220472"></a>

## FFractureEditorModeToolkit::Shutdown

Plugins/Experimental/ChaosEditor/Source/FractureEditor/Public/FractureEditorModeToolkit.h, строка 139 · prototype

```
UE_API void FFractureEditorModeToolkit::Shutdown()
```

[Разбор связанной реализации](symbols-0219.md#sym-218838)

<a id="sym-220473"></a>

## FFractureEditorModeToolkit::SetOutlinerComponents

Plugins/Experimental/ChaosEditor/Source/FractureEditor/Public/FractureEditorModeToolkit.h, строка 141 · prototype

```
UE_API void FFractureEditorModeToolkit::SetOutlinerComponents(const TArray<UGeometryCollectionComponent * > & InNewComponents)
```

[Разбор связанной реализации](symbols-0219.md#sym-218847)

<a id="sym-220474"></a>

## FFractureEditorModeToolkit::SetBoneSelection

Plugins/Experimental/ChaosEditor/Source/FractureEditor/Public/FractureEditorModeToolkit.h, строка 142 · prototype

```
UE_API void FFractureEditorModeToolkit::SetBoneSelection(UGeometryCollectionComponent * InRootComponent,const TArray<int32> & InSelectedBones,bool bClearCurrentSelection,int32 FocusBoneIdx=-1)
```

[Разбор связанной реализации](symbols-0219.md#sym-218848)

<a id="sym-220475"></a>

## FFractureEditorModeToolkit::GetExplodedViewValue

Plugins/Experimental/ChaosEditor/Source/FractureEditor/Public/FractureEditorModeToolkit.h, строка 145 · prototype

```
UE_API float FFractureEditorModeToolkit::GetExplodedViewValue() const
```

[Разбор связанной реализации](symbols-0219.md#sym-218812)

Комментарий исходника

```
View Settings
```

<a id="sym-220476"></a>

## FFractureEditorModeToolkit::GetLevelViewValue

Plugins/Experimental/ChaosEditor/Source/FractureEditor/Public/FractureEditorModeToolkit.h, строка 146 · prototype

```
UE_API int32 FFractureEditorModeToolkit::GetLevelViewValue() const
```

[Разбор связанной реализации](symbols-0219.md#sym-218813)

<a id="sym-220477"></a>

## FFractureEditorModeToolkit::GetHideUnselectedValue

Plugins/Experimental/ChaosEditor/Source/FractureEditor/Public/FractureEditorModeToolkit.h, строка 147 · prototype

```
UE_API bool FFractureEditorModeToolkit::GetHideUnselectedValue() const
```

[Разбор связанной реализации](symbols-0219.md#sym-218814)

<a id="sym-220478"></a>

## FFractureEditorModeToolkit::OnSetExplodedViewValue

Plugins/Experimental/ChaosEditor/Source/FractureEditor/Public/FractureEditorModeToolkit.h, строка 148 · prototype

```
UE_API void FFractureEditorModeToolkit::OnSetExplodedViewValue(float NewValue)
```

[Разбор связанной реализации](symbols-0219.md#sym-218815)

<a id="sym-220479"></a>

## FFractureEditorModeToolkit::OnSetLevelViewValue

Plugins/Experimental/ChaosEditor/Source/FractureEditor/Public/FractureEditorModeToolkit.h, строка 149 · prototype

```
UE_API void FFractureEditorModeToolkit::OnSetLevelViewValue(int32 NewValue)
```

[Разбор связанной реализации](symbols-0219.md#sym-218818)

<a id="sym-220480"></a>

## FFractureEditorModeToolkit::OnExplodedViewValueChanged

Plugins/Experimental/ChaosEditor/Source/FractureEditor/Public/FractureEditorModeToolkit.h, строка 151 · prototype

```
UE_API void FFractureEditorModeToolkit::OnExplodedViewValueChanged()
```

[Разбор связанной реализации](symbols-0219.md#sym-218816)

<a id="sym-220481"></a>

## FFractureEditorModeToolkit::OnLevelViewValueChanged

Plugins/Experimental/ChaosEditor/Source/FractureEditor/Public/FractureEditorModeToolkit.h, строка 152 · prototype

```
UE_API void FFractureEditorModeToolkit::OnLevelViewValueChanged()
```

[Разбор связанной реализации](symbols-0219.md#sym-218819)

<a id="sym-220482"></a>

## FFractureEditorModeToolkit::OnHideUnselectedChanged

Plugins/Experimental/ChaosEditor/Source/FractureEditor/Public/FractureEditorModeToolkit.h, строка 153 · prototype

```
UE_API void FFractureEditorModeToolkit::OnHideUnselectedChanged()
```

[Разбор связанной реализации](symbols-0219.md#sym-218821)

<a id="sym-220483"></a>

## FFractureEditorModeToolkit::UpdateHideForComponent

Plugins/Experimental/ChaosEditor/Source/FractureEditor/Public/FractureEditorModeToolkit.h, строка 154 · prototype

```
UE_API void FFractureEditorModeToolkit::UpdateHideForComponent(UGeometryCollectionComponent * Component)
```

[Разбор связанной реализации](symbols-0219.md#sym-218820)

<a id="sym-220484"></a>

## FFractureEditorModeToolkit::OnObjectPostEditChange

Plugins/Experimental/ChaosEditor/Source/FractureEditor/Public/FractureEditorModeToolkit.h, строка 157 · prototype

```
UE_API void FFractureEditorModeToolkit::OnObjectPostEditChange(UObject * Object,FPropertyChangedEvent & PropertyChangedEvent)
```

[Разбор связанной реализации](symbols-0219.md#sym-218795)

Комментарий исходника

```
Update any View Property Changes
```

<a id="sym-220485"></a>

## FFractureEditorModeToolkit::GetLevelViewMenuContent

Plugins/Experimental/ChaosEditor/Source/FractureEditor/Public/FractureEditorModeToolkit.h, строка 159 · prototype

```
UE_API TSharedRef<SWidget> FFractureEditorModeToolkit::GetLevelViewMenuContent(TSharedRef<IPropertyHandle> PropertyHandle)
```

[Разбор связанной реализации](symbols-0219.md#sym-218825)

<a id="sym-220486"></a>

## FFractureEditorModeToolkit::GetViewMenuContent

Plugins/Experimental/ChaosEditor/Source/FractureEditor/Public/FractureEditorModeToolkit.h, строка 160 · prototype

```
UE_API TSharedRef<SWidget> FFractureEditorModeToolkit::GetViewMenuContent()
```

[Разбор связанной реализации](symbols-0219.md#sym-218830)

<a id="sym-220487"></a>

## FFractureEditorModeToolkit::ToggleShowBoneColors

Plugins/Experimental/ChaosEditor/Source/FractureEditor/Public/FractureEditorModeToolkit.h, строка 162 · prototype

```
UE_API void FFractureEditorModeToolkit::ToggleShowBoneColors()
```

[Разбор связанной реализации](symbols-0219.md#sym-218822)

<a id="sym-220488"></a>

## FFractureEditorModeToolkit::ViewUpOneLevel

Plugins/Experimental/ChaosEditor/Source/FractureEditor/Public/FractureEditorModeToolkit.h, строка 164 · prototype

```
UE_API void FFractureEditorModeToolkit::ViewUpOneLevel()
```

[Разбор связанной реализации](symbols-0219.md#sym-218823)

<a id="sym-220489"></a>

## FFractureEditorModeToolkit::ViewDownOneLevel

Plugins/Experimental/ChaosEditor/Source/FractureEditor/Public/FractureEditorModeToolkit.h, строка 165 · prototype

```
UE_API void FFractureEditorModeToolkit::ViewDownOneLevel()
```

[Разбор связанной реализации](symbols-0219.md#sym-218824)

<a id="sym-220490"></a>

## FFractureEditorModeToolkit::OnModalClicked

Plugins/Experimental/ChaosEditor/Source/FractureEditor/Public/FractureEditorModeToolkit.h, строка 168 · prototype

```
UE_API FReply FFractureEditorModeToolkit::OnModalClicked()
```

[Разбор связанной реализации](symbols-0219.md#sym-218849)

Комментарий исходника

```
Modal Command Callback
```

<a id="sym-220491"></a>

## FFractureEditorModeToolkit::CanExecuteModal

Plugins/Experimental/ChaosEditor/Source/FractureEditor/Public/FractureEditorModeToolkit.h, строка 169 · prototype

```
UE_API bool FFractureEditorModeToolkit::CanExecuteModal() const
```

[Разбор связанной реализации](symbols-0219.md#sym-218850)

<a id="sym-220492"></a>

## FFractureEditorModeToolkit::GetSelectedGeometryCollectionComponents

Plugins/Experimental/ChaosEditor/Source/FractureEditor/Public/FractureEditorModeToolkit.h, строка 171 · prototype

```
UE_API void FFractureEditorModeToolkit::GetSelectedGeometryCollectionComponents(TSet<UGeometryCollectionComponent * > & GeomCompSelection)
```

[Разбор связанной реализации](symbols-0219.md#sym-218851)

<a id="sym-220493"></a>

## FFractureEditorModeToolkit::AddAdditionalAttributesIfRequired

Plugins/Experimental/ChaosEditor/Source/FractureEditor/Public/FractureEditorModeToolkit.h, строка 173 · prototype

```
UE_API void FFractureEditorModeToolkit::AddAdditionalAttributesIfRequired(UGeometryCollection * GeometryCollectionObject)
```

[Разбор связанной реализации](symbols-0219.md#sym-218852)

<a id="sym-220494"></a>

## FFractureEditorModeToolkit::GetLevelCount

Plugins/Experimental/ChaosEditor/Source/FractureEditor/Public/FractureEditorModeToolkit.h, строка 174 · prototype

```
UE_API int32 FFractureEditorModeToolkit::GetLevelCount()
```

[Разбор связанной реализации](symbols-0219.md#sym-218817)

<a id="sym-220495"></a>

## FFractureEditorModeToolkit::GetStatisticsSummary

Plugins/Experimental/ChaosEditor/Source/FractureEditor/Public/FractureEditorModeToolkit.h, строка 176 · prototype

```
UE_API void FFractureEditorModeToolkit::GetStatisticsSummary(FGeometryCollectionStatistics & Stats) const
```

[Разбор связанной реализации](symbols-0219.md#sym-218864)

<a id="sym-220496"></a>

## FFractureEditorModeToolkit::GetSelectionInfo

Plugins/Experimental/ChaosEditor/Source/FractureEditor/Public/FractureEditorModeToolkit.h, строка 177 · prototype

```
UE_API FText FFractureEditorModeToolkit::GetSelectionInfo() const
```

[Разбор связанной реализации](symbols-0219.md#sym-218863)

<a id="sym-220497"></a>

## FFractureEditorModeToolkit::GetToolPaletteNames

Plugins/Experimental/ChaosEditor/Source/FractureEditor/Public/FractureEditorModeToolkit.h, строка 181 · prototype

```
UE_API void FFractureEditorModeToolkit::GetToolPaletteNames(TArray<FName> & InPaletteName) const
```

[Разбор связанной реализации](symbols-0219.md#sym-218798)

<a id="sym-220498"></a>

## FFractureEditorModeToolkit::GetToolPaletteDisplayName

Plugins/Experimental/ChaosEditor/Source/FractureEditor/Public/FractureEditorModeToolkit.h, строка 182 · prototype

```
UE_API FText FFractureEditorModeToolkit::GetToolPaletteDisplayName(FName PaletteName) const
```

[Разбор связанной реализации](symbols-0219.md#sym-218796)

<a id="sym-220499"></a>

## FFractureEditorModeToolkit::HasExclusiveToolPalettes

Plugins/Experimental/ChaosEditor/Source/FractureEditor/Public/FractureEditorModeToolkit.h, строка 185 · function

```
bool FFractureEditorModeToolkit::HasExclusiveToolPalettes() const
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 185–185

```
185 Возвращает false
```

<a id="sym-220500"></a>

## FFractureEditorModeToolkit::HasIntegratedToolPalettes

Plugins/Experimental/ChaosEditor/Source/FractureEditor/Public/FractureEditorModeToolkit.h, строка 188 · function

```
bool FFractureEditorModeToolkit::HasIntegratedToolPalettes() const
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 188–188

```
188 Возвращает false
```

<a id="sym-220501"></a>

## FFractureEditorModeToolkit::SetInitialPalette

Plugins/Experimental/ChaosEditor/Source/FractureEditor/Public/FractureEditorModeToolkit.h, строка 190 · prototype

```
UE_API void FFractureEditorModeToolkit::SetInitialPalette()
```

[Разбор связанной реализации](symbols-0219.md#sym-218797)

<a id="sym-220502"></a>

## FFractureEditorModeToolkit::BuildToolPalette

Plugins/Experimental/ChaosEditor/Source/FractureEditor/Public/FractureEditorModeToolkit.h, строка 191 · prototype

```
UE_API void FFractureEditorModeToolkit::BuildToolPalette(FName PaletteName,class FToolBarBuilder & ToolbarBuilder)
```

[Разбор связанной реализации](symbols-0219.md#sym-218799)

<a id="sym-220503"></a>

## FFractureEditorModeToolkit::OnToolPaletteChanged

Plugins/Experimental/ChaosEditor/Source/FractureEditor/Public/FractureEditorModeToolkit.h, строка 192 · prototype

```
UE_API void FFractureEditorModeToolkit::OnToolPaletteChanged(FName PaletteName)
```

[Разбор связанной реализации](symbols-0219.md#sym-218807)

<a id="sym-220504"></a>

## FFractureEditorModeToolkit::GetActiveToolDisplayName

Plugins/Experimental/ChaosEditor/Source/FractureEditor/Public/FractureEditorModeToolkit.h, строка 195 · prototype

```
UE_API FText FFractureEditorModeToolkit::GetActiveToolDisplayName() const
```

[Разбор связанной реализации](symbols-0219.md#sym-218841)

Комментарий исходника

```
Modes Panel Header Information *
```

<a id="sym-220505"></a>

## FFractureEditorModeToolkit::GetActiveToolMessage

Plugins/Experimental/ChaosEditor/Source/FractureEditor/Public/FractureEditorModeToolkit.h, строка 196 · prototype

```
UE_API FText FFractureEditorModeToolkit::GetActiveToolMessage() const
```

[Разбор связанной реализации](symbols-0219.md#sym-218842)

<a id="sym-220506"></a>

## FFractureEditorModeToolkit::UpdateExplodedVectors

Plugins/Experimental/ChaosEditor/Source/FractureEditor/Public/FractureEditorModeToolkit.h, строка 198 · prototype

```
UE_API void FFractureEditorModeToolkit::UpdateExplodedVectors(UGeometryCollectionComponent * GeometryCollectionComponent) const
```

[Разбор связанной реализации](symbols-0219.md#sym-218857)

<a id="sym-220507"></a>

## FFractureEditorModeToolkit::RefreshOutliner

Plugins/Experimental/ChaosEditor/Source/FractureEditor/Public/FractureEditorModeToolkit.h, строка 200 · prototype

```
UE_API void FFractureEditorModeToolkit::RefreshOutliner()
```

[Разбор связанной реализации](symbols-0219.md#sym-218791)

<a id="sym-220508"></a>

## FFractureEditorModeToolkit::RegenerateOutliner

Plugins/Experimental/ChaosEditor/Source/FractureEditor/Public/FractureEditorModeToolkit.h, строка 202 · prototype

```
UE_API void FFractureEditorModeToolkit::RegenerateOutliner()
```

[Разбор связанной реализации](symbols-0219.md#sym-218858)

<a id="sym-220509"></a>

## FFractureEditorModeToolkit::RegenerateHistogram

Plugins/Experimental/ChaosEditor/Source/FractureEditor/Public/FractureEditorModeToolkit.h, строка 203 · prototype

```
UE_API void FFractureEditorModeToolkit::RegenerateHistogram()
```

[Разбор связанной реализации](symbols-0219.md#sym-218859)

<a id="sym-220510"></a>

## FFractureEditorModeToolkit::SetOutlinerColumnMode

Plugins/Experimental/ChaosEditor/Source/FractureEditor/Public/FractureEditorModeToolkit.h, строка 209 · prototype

```
UE_API void FFractureEditorModeToolkit::SetOutlinerColumnMode(EOutlinerColumnMode ColumnMode)
```

[Разбор связанной реализации](symbols-0219.md#sym-218793)

<a id="sym-220511"></a>

## FFractureEditorModeToolkit::IsCachedOutlinerGeometryStale

Plugins/Experimental/ChaosEditor/Source/FractureEditor/Public/FractureEditorModeToolkit.h, строка 212 · prototype

```
UE_API bool FFractureEditorModeToolkit::IsCachedOutlinerGeometryStale(const TArray<TWeakObjectPtr<UGeometryCollectionComponent>> & SelectedComponents) const
```

[Разбор связанной реализации](symbols-0219.md#sym-218846)

Комментарий исходника

```
function to poll whether the geometry collection data cached by the outliner is stale compared to the current geometry (using quick heuristics such as bone counts)
```

<a id="sym-220512"></a>

## FFractureEditorModeToolkit::RequestModeUITabs

Plugins/Experimental/ChaosEditor/Source/FractureEditor/Public/FractureEditorModeToolkit.h, строка 216 · prototype

```
UE_API void FFractureEditorModeToolkit::RequestModeUITabs()
```

[Разбор связанной реализации](symbols-0219.md#sym-218783)

Комментарий исходника

```
FModeToolkit interface
```

<a id="sym-220513"></a>

## FFractureEditorModeToolkit::InvokeUI

Plugins/Experimental/ChaosEditor/Source/FractureEditor/Public/FractureEditorModeToolkit.h, строка 217 · prototype

```
UE_API void FFractureEditorModeToolkit::InvokeUI()
```

[Разбор связанной реализации](symbols-0219.md#sym-218785)

<a id="sym-220514"></a>

## FFractureEditorModeToolkit::CreateHierarchyTab

Plugins/Experimental/ChaosEditor/Source/FractureEditor/Public/FractureEditorModeToolkit.h, строка 219 · prototype

```
UE_API TSharedRef<SDockTab> FFractureEditorModeToolkit::CreateHierarchyTab(const FSpawnTabArgs & Args)
```

[Разбор связанной реализации](symbols-0219.md#sym-218788)

<a id="sym-220515"></a>

## FFractureEditorModeToolkit::CreateStatisticsTab

Plugins/Experimental/ChaosEditor/Source/FractureEditor/Public/FractureEditorModeToolkit.h, строка 220 · prototype

```
UE_API TSharedRef<SDockTab> FFractureEditorModeToolkit::CreateStatisticsTab(const FSpawnTabArgs & Args)
```

[Разбор связанной реализации](symbols-0219.md#sym-218792)

<a id="sym-220516"></a>

## FFractureEditorModeToolkit::IsGeometryCollectionSelected

Plugins/Experimental/ChaosEditor/Source/FractureEditor/Public/FractureEditorModeToolkit.h, строка 221 · prototype

```
UE_API bool FFractureEditorModeToolkit::IsGeometryCollectionSelected()
```

[Разбор связанной реализации](symbols-0219.md#sym-218853)

<a id="sym-220517"></a>

## FFractureEditorModeToolkit::IsSelectedActorsInEditorWorld

Plugins/Experimental/ChaosEditor/Source/FractureEditor/Public/FractureEditorModeToolkit.h, строка 222 · prototype

```
UE_API bool FFractureEditorModeToolkit::IsSelectedActorsInEditorWorld()
```

[Разбор связанной реализации](symbols-0219.md#sym-218854)

<a id="sym-220518"></a>

## FFractureEditorModeToolkit::InvalidateCachedDetailPanelState

Plugins/Experimental/ChaosEditor/Source/FractureEditor/Public/FractureEditorModeToolkit.h, строка 224 · prototype

```
UE_API void FFractureEditorModeToolkit::InvalidateCachedDetailPanelState(UObject * ChangedObject)
```

[Разбор связанной реализации](symbols-0219.md#sym-218837)

<a id="sym-220519"></a>

## FFractureEditorModeToolkit::InvalidateHitProxies

Plugins/Experimental/ChaosEditor/Source/FractureEditor/Public/FractureEditorModeToolkit.h, строка 227 · prototype

```
UE_API void FFractureEditorModeToolkit::InvalidateHitProxies()
```

[Разбор связанной реализации](symbols-0219.md#sym-218832)

Комментарий исходника

```
Invalidate the hit proxies for all level viewports; we need to do this after updating geometry collection(s)
```

<a id="sym-220520"></a>

## FFractureEditorModeToolkit::UpdateGeometryComponentAttributes

Plugins/Experimental/ChaosEditor/Source/FractureEditor/Public/FractureEditorModeToolkit.h, строка 230 · prototype

```
UE_API void FFractureEditorModeToolkit::UpdateGeometryComponentAttributes(UGeometryCollectionComponent * Component)
```

[Разбор связанной реализации](symbols-0219.md#sym-218855)

<a id="sym-220521"></a>

## FFractureEditorModeToolkit::OnOutlinerBoneSelectionChanged

Plugins/Experimental/ChaosEditor/Source/FractureEditor/Public/FractureEditorModeToolkit.h, строка 232 · prototype

```
UE_API void FFractureEditorModeToolkit::OnOutlinerBoneSelectionChanged(UGeometryCollectionComponent * RootComponent,TArray<int32> & SelectedBones)
```

[Разбор связанной реализации](symbols-0219.md#sym-218860)

<a id="sym-220522"></a>

## FFractureEditorModeToolkit::OnHistogramBoneSelectionChanged

Plugins/Experimental/ChaosEditor/Source/FractureEditor/Public/FractureEditorModeToolkit.h, строка 233 · prototype

```
UE_API void FFractureEditorModeToolkit::OnHistogramBoneSelectionChanged(UGeometryCollectionComponent * RootComponent,TArray<int32> & SelectedBones)
```

[Разбор связанной реализации](symbols-0219.md#sym-218862)

<a id="sym-220523"></a>

## FFractureEditorModeToolkit::BindCommands

Plugins/Experimental/ChaosEditor/Source/FractureEditor/Public/FractureEditorModeToolkit.h, строка 234 · prototype

```
UE_API void FFractureEditorModeToolkit::BindCommands()
```

[Разбор связанной реализации](symbols-0219.md#sym-218800)

<a id="sym-220524"></a>

## FFractureEditorModeToolkit::SetHideForUnselected

Plugins/Experimental/ChaosEditor/Source/FractureEditor/Public/FractureEditorModeToolkit.h, строка 236 · prototype

```
UE_API void FFractureEditorModeToolkit::SetHideForUnselected(UGeometryCollectionComponent * GCComp)
```

[Разбор связанной реализации](symbols-0219.md#sym-218805)

<a id="sym-220525"></a>

## FFractureEditorModeToolkit::HandleMapChanged

Plugins/Experimental/ChaosEditor/Source/FractureEditor/Public/FractureEditorModeToolkit.h, строка 239 · prototype

```
UE_API void FFractureEditorModeToolkit::HandleMapChanged(UWorld * NewWorld,EMapChangeType MapChangeType)
```

[Разбор связанной реализации](symbols-0219.md#sym-218806)

Комментарий исходника

```
Callback for map changes.
```

<a id="sym-220526"></a>

## FFractureEditorModeToolkit::OnRefreshOutlinerButtonClicked

Plugins/Experimental/ChaosEditor/Source/FractureEditor/Public/FractureEditorModeToolkit.h, строка 241 · prototype

```
UE_API FReply FFractureEditorModeToolkit::OnRefreshOutlinerButtonClicked()
```

[Разбор связанной реализации](symbols-0219.md#sym-218790)

<a id="sym-220527"></a>

## FFractureEditorModeToolkit::MakeMenu_FractureModeConfigSettings

Plugins/Experimental/ChaosEditor/Source/FractureEditor/Public/FractureEditorModeToolkit.h, строка 243 · prototype

```
UE_API TSharedRef<SWidget> FFractureEditorModeToolkit::MakeMenu_FractureModeConfigSettings()
```

[Разбор связанной реализации](symbols-0219.md#sym-218781)

<a id="sym-220528"></a>

## FFractureEditorModeToolkit::UpdateAssetLocationMode

Plugins/Experimental/ChaosEditor/Source/FractureEditor/Public/FractureEditorModeToolkit.h, строка 244 · prototype

```
UE_API void FFractureEditorModeToolkit::UpdateAssetLocationMode(TSharedPtr<FString> NewString)
```

[Разбор связанной реализации](symbols-0219.md#sym-218757)

<a id="sym-220529"></a>

## FFractureEditorModeToolkit::UpdateAssetPanelFromSettings

Plugins/Experimental/ChaosEditor/Source/FractureEditor/Public/FractureEditorModeToolkit.h, строка 245 · prototype

```
UE_API void FFractureEditorModeToolkit::UpdateAssetPanelFromSettings()
```

[Разбор связанной реализации](symbols-0219.md#sym-218758)

<a id="sym-220530"></a>

## FFractureEditorModeToolkit::OnProjectSettingsModified

Plugins/Experimental/ChaosEditor/Source/FractureEditor/Public/FractureEditorModeToolkit.h, строка 246 · prototype

```
UE_API void FFractureEditorModeToolkit::OnProjectSettingsModified()
```

[Разбор связанной реализации](symbols-0219.md#sym-218777)

<a id="sym-220531"></a>

## FFractureEditorModeToolkit::UpdateOutlinerHeader

Plugins/Experimental/ChaosEditor/Source/FractureEditor/Public/FractureEditorModeToolkit.h, строка 248 · prototype

```
UE_API void FFractureEditorModeToolkit::UpdateOutlinerHeader()
```

[Разбор связанной реализации](symbols-0219.md#sym-218794)

<a id="sym-220532"></a>

## FFractureEditorModeToolkit::CreateVariableOverrideDetailView

Plugins/Experimental/ChaosEditor/Source/FractureEditor/Public/FractureEditorModeToolkit.h, строка 250 · prototype

```
UE_API void FFractureEditorModeToolkit::CreateVariableOverrideDetailView()
```

[Разбор связанной реализации](symbols-0219.md#sym-218759)

<a id="sym-220533"></a>

## FFractureEditorModeToolkit::OnPropertyValueChanged

Plugins/Experimental/ChaosEditor/Source/FractureEditor/Public/FractureEditorModeToolkit.h, строка 251 · prototype

```
UE_API void FFractureEditorModeToolkit::OnPropertyValueChanged(const FPropertyChangedEvent & PropertyChangedEvent)
```

[Разбор связанной реализации](symbols-0219.md#sym-218761)

<a id="sym-220534"></a>

## FFractureEditorModeToolkit::RefreshVariableOverrideDetailView

Plugins/Experimental/ChaosEditor/Source/FractureEditor/Public/FractureEditorModeToolkit.h, строка 252 · prototype

```
UE_API void FFractureEditorModeToolkit::RefreshVariableOverrideDetailView(const UGeometryCollection * RestCollection)
```

[Разбор связанной реализации](symbols-0219.md#sym-218762)

<a id="sym-220535"></a>

## FFractureEditorModeToolkit::OnDataflowOverridesUpdateAsset

Plugins/Experimental/ChaosEditor/Source/FractureEditor/Public/FractureEditorModeToolkit.h, строка 254 · prototype

```
UE_API FReply FFractureEditorModeToolkit::OnDataflowOverridesUpdateAsset()
```

[Разбор связанной реализации](symbols-0219.md#sym-218763)

<a id="sym-220536"></a>

## FFractureEditorModeToolkit::CanDataflowOverridesUpdateAsset

Plugins/Experimental/ChaosEditor/Source/FractureEditor/Public/FractureEditorModeToolkit.h, строка 255 · prototype

```
UE_API bool FFractureEditorModeToolkit::CanDataflowOverridesUpdateAsset() const
```

[Разбор связанной реализации](symbols-0219.md#sym-218764)

<a id="sym-220537"></a>

## FFractureEditorModeToolkit::GetDataflowOverridesUpdateAssetEnabled

Plugins/Experimental/ChaosEditor/Source/FractureEditor/Public/FractureEditorModeToolkit.h, строка 256 · prototype

```
UE_API bool FFractureEditorModeToolkit::GetDataflowOverridesUpdateAssetEnabled() const
```

[Разбор связанной реализации](symbols-0219.md#sym-218765)

<a id="sym-220538"></a>

## FFractureEditorModeToolkit::CreateDataflowProgressBar

Plugins/Experimental/ChaosEditor/Source/FractureEditor/Public/FractureEditorModeToolkit.h, строка 258 · prototype

```
void FFractureEditorModeToolkit::CreateDataflowProgressBar()
```

[Разбор связанной реализации](symbols-0219.md#sym-218865)

<a id="sym-220539"></a>

## UFractureModeSettings::GetContainerName

Plugins/Experimental/ChaosEditor/Source/FractureEditor/Public/FractureModeSettings.h, строка 43 · function

```
FName UFractureModeSettings::GetContainerName() const
```

Возвращает результат FName с аргументами "Project". Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 43–43

```
43 Возвращает FName("Project")
```

<a id="sym-220540"></a>

## UFractureModeSettings::GetCategoryName

Plugins/Experimental/ChaosEditor/Source/FractureEditor/Public/FractureModeSettings.h, строка 44 · function

```
FName UFractureModeSettings::GetCategoryName() const
```

Возвращает результат FName с аргументами "Plugins". Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 44–44

```
44 Возвращает FName("Plugins")
```

<a id="sym-220541"></a>

## UFractureModeSettings::GetSectionName

Plugins/Experimental/ChaosEditor/Source/FractureEditor/Public/FractureModeSettings.h, строка 45 · function

```
FName UFractureModeSettings::GetSectionName() const
```

Возвращает результат FName с аргументами "FractureMode". Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 45–45

```
45 Возвращает FName("FractureMode")
```

<a id="sym-220542"></a>

## UFractureModeSettings::GetSectionText

Plugins/Experimental/ChaosEditor/Source/FractureEditor/Public/FractureModeSettings.h, строка 47 · function

```
FText UFractureModeSettings::GetSectionText() const
```

Возвращает результат NSLOCTEXT с аргументами "FractureModeSettings", "FractureModeSettingsName", "Fracture Mode". Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 47–47

```
47 Возвращает NSLOCTEXT("FractureModeSettings", "FractureModeSettingsName", "Fracture Mode")
```

<a id="sym-220543"></a>

## UFractureModeSettings::GetSectionDescription

Plugins/Experimental/ChaosEditor/Source/FractureEditor/Public/FractureModeSettings.h, строка 48 · function

```
FText UFractureModeSettings::GetSectionDescription() const
```

Возвращает результат NSLOCTEXT с аргументами "FractureModeSettings", "FractureModeSettingsDescription", "Configure the Fracture Editor Mode plugin". Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 48–48

```
48 Возвращает NSLOCTEXT("FractureModeSettings", "FractureModeSettingsDescription", "Configure the Fracture Editor Mode plugin")
```

<a id="sym-220544"></a>

## UFractureModeSettings::ApplyDefaultConvexSettings

Plugins/Experimental/ChaosEditor/Source/FractureEditor/Public/FractureModeSettings.h, строка 103 · prototype

```
UE_API void UFractureModeSettings::ApplyDefaultConvexSettings(FGeometryCollection & GeometryCollection) const
```

[Разбор связанной реализации](symbols-0219.md#sym-218876)

Комментарий исходника

```
Apply Convex Generation Defaults to a GeometryCollection
```

<a id="sym-220545"></a>

## UFractureModeSettings::ApplyDefaultProximitySettings

Plugins/Experimental/ChaosEditor/Source/FractureEditor/Public/FractureModeSettings.h, строка 106 · prototype

```
UE_API void UFractureModeSettings::ApplyDefaultProximitySettings(FGeometryCollection & GeometryCollection) const
```

[Разбор связанной реализации](symbols-0219.md#sym-218877)

Комментарий исходника

```
Apply Proximity Detection Defaults to a GeometryCollection
```

<a id="sym-220546"></a>

## UFractureModeSettings::ApplyDefaultSettings

Plugins/Experimental/ChaosEditor/Source/FractureEditor/Public/FractureModeSettings.h, строка 109 · prototype

```
UE_API void UFractureModeSettings::ApplyDefaultSettings(FGeometryCollection & GeometryCollection) const
```

[Разбор связанной реализации](symbols-0219.md#sym-218878)

Комментарий исходника

```
Apply all default settings to a GeometryCollection
```

<a id="sym-220547"></a>

## UFractureModeSettings::DECLARE_MULTICAST_DELEGATE_TwoParams

Plugins/Experimental/ChaosEditor/Source/FractureEditor/Public/FractureModeSettings.h, строка 112 · prototype

```
UFractureModeSettings::DECLARE_MULTICAST_DELEGATE_TwoParams(UFractureModeSettingsModified,UObject *,FProperty *)
```

Явное объявление · строки 112–112

```
Объявляет многоадресный делегат. Аргументы объявления — (UFractureModeSettingsModified,UObject *,FProperty *). Вызов макроса создаёт тип; выполнение привязанных обработчиков происходит при обращении к экземпляру делегата.
Source/Runtime/Core/Public/Delegates/DelegateCombinations.h:58  UE_PRIVATE_DECLARE_MULTICAST_DELEGATE(DelegateName, void(Param1Type, Param2Type))
```

<a id="sym-220548"></a>

## UFractureModeSettings::PostEditChangeProperty

Plugins/Experimental/ChaosEditor/Source/FractureEditor/Public/FractureModeSettings.h, строка 115 · function

```
void UFractureModeSettings::PostEditChangeProperty(FPropertyChangedEvent & PropertyChangedEvent)
```

AST · строки 115–120

```
117 Вызывает OnModified.Broadcast(this, PropertyChangedEvent.Property)
119 Вызывает Super::PostEditChangeProperty(PropertyChangedEvent)
```

<a id="sym-220549"></a>

## FFractureSelectionTools::ToggleSelectedBones

Plugins/Experimental/ChaosEditor/Source/FractureEditor/Public/FractureSelectionTools.h, строка 22 · prototype

```
void FFractureSelectionTools::ToggleSelectedBones(UGeometryCollectionComponent * GeometryCollectionComponent,const TArray<int32> & BoneIndices,bool bClearCurrentSelection,bool bAdd,bool bSnapToLevel=true)
```

[Разбор связанной реализации](symbols-0219.md#sym-218879)

Комментарий исходника

```
Sets the selected bones on a geometry collection component

@param GeometryCollectionComponent	The component with bones being selected
@param BoneIndices					The indices to select
@param bClearCurrentSelection		Whether to clear the current selection set or just append the new indices to it				
@param bAdd							Whether to always add the BoneIndices to the selection, or to toggle them (i.e., de-select if they were previously selected)
@param bSnapToLevel					Whether to snap the selection to the nearest visible bones (in the 3D view and outliner) by searching the parent bones
```

<a id="sym-220550"></a>

## FFractureSelectionTools::ClearSelectedBones

Plugins/Experimental/ChaosEditor/Source/FractureEditor/Public/FractureSelectionTools.h, строка 23 · prototype

```
void FFractureSelectionTools::ClearSelectedBones(UGeometryCollectionComponent * GeometryCollectionComponent)
```

[Разбор связанной реализации](symbols-0219.md#sym-218880)

<a id="sym-220551"></a>

## FFractureSelectionTools::SelectNeighbors

Plugins/Experimental/ChaosEditor/Source/FractureEditor/Public/FractureSelectionTools.h, строка 25 · prototype

```
void FFractureSelectionTools::SelectNeighbors(UGeometryCollectionComponent * GeometryCollectionComponent)
```

[Разбор связанной реализации](symbols-0219.md#sym-218881)

<a id="sym-220552"></a>

## UFractureSettings::UFractureSettings

Plugins/Experimental/ChaosEditor/Source/FractureEditor/Public/FractureSettings.h, строка 33 · prototype

```
UFractureSettings::UFractureSettings(const FObjectInitializer & ObjInit)
```

[Разбор связанной реализации](symbols-0219.md#sym-218882)

<a id="sym-220553"></a>

## DEFINE_LOG_CATEGORY

Plugins/Experimental/ChaosEditor/Source/FractureEditor/Public/FractureTool.cpp, строка 29 · prototype

```
DEFINE_LOG_CATEGORY(LogFractureTool)
```

[Одноимённые определения макроса](macros.md#macro-422)

<a id="sym-220554"></a>

## UFractureToolSettings::PostEditChangeProperty

Plugins/Experimental/ChaosEditor/Source/FractureEditor/Public/FractureTool.cpp, строка 33 · function

```
void UFractureToolSettings::PostEditChangeProperty(FPropertyChangedEvent & PropertyChangedEvent)
```

AST · строки 33–40

```
35 Если (OwnerTool != nullptr)
37   Вызывает OwnerTool->PostEditChangeProperty(PropertyChangedEvent)
39 Вызывает Super::PostEditChangeProperty(PropertyChangedEvent)
```

<a id="sym-220555"></a>

## UFractureToolSettings::PostEditChangeChainProperty

Plugins/Experimental/ChaosEditor/Source/FractureEditor/Public/FractureTool.cpp, строка 42 · function

```
void UFractureToolSettings::PostEditChangeChainProperty(struct FPropertyChangedChainEvent & PropertyChangedEvent)
```

AST · строки 42–49

```
44 Если (OwnerTool != nullptr)
46   Вызывает OwnerTool->PostEditChangeChainProperty(PropertyChangedEvent)
48 Вызывает Super::PostEditChangeChainProperty(PropertyChangedEvent)
```

<a id="sym-220556"></a>

## UFractureActionTool::GetUICommandInfo

Plugins/Experimental/ChaosEditor/Source/FractureEditor/Public/FractureTool.cpp, строка 54 · function

```
const TSharedPtr<FUICommandInfo> & UFractureActionTool::GetUICommandInfo() const
```

Границы Ctags · строки 54–57

```
56 Возвращает UICommandInfo
```

<a id="sym-220557"></a>

## UFractureActionTool::FModifyContextScope::FModifyContextScope

Plugins/Experimental/ChaosEditor/Source/FractureEditor/Public/FractureTool.cpp, строка 59 · function

```
UFractureActionTool::FModifyContextScope::FModifyContextScope(UFractureActionTool * ActionTool,FFractureToolContext * FractureContext,bool bWantPhysicsUpdate)
```

Границы Ctags · строки 59–71

```
61 Вызывает check(FractureContext)
62 Вызывает check(ActionTool)
63 Вызывает FractureContext->GetFracturedGeometryCollection()->Modify()
64 Вызывает FractureContext->GetGeometryCollectionComponent()->Modify()
65 Объявляет — bool bHasPhysicsState = FractureContext->GetGeometryCollectionComponent()->HasValidPhysicsState();
66 Записывает в bNeedPhysicsUpdate значение bWantPhysicsUpdate && bHasPhysicsState
67 Если (bNeedPhysicsUpdate)
69   Вызывает FractureContext->GetGeometryCollectionComponent()->DestroyPhysicsState()
```

<a id="sym-220558"></a>

## UFractureActionTool::FModifyContextScope::~FModifyContextScope

Plugins/Experimental/ChaosEditor/Source/FractureEditor/Public/FractureTool.cpp, строка 73 · function

```
UFractureActionTool::FModifyContextScope::~FModifyContextScope()
```

Границы Ctags · строки 73–91

```
75 Если (bNeedPhysicsUpdate)
77   Вызывает FractureContext->GetGeometryCollectionComponent()->RecreatePhysicsState()
80 Объявляет — UFractureEditorMode* FractureMode = Cast<UFractureEditorMode>(GLevelEditorModeTools().GetActiveScriptableMode(UFractureEditorMode::EM_FractureEditorModeId));
81 Если (!FractureMode)
83   Завершает вызов без значения
85 Объявляет — TSharedPtr<FModeToolkit> ModeToolkit = FractureMode->GetToolkit().Pin();
86 Если (ModeToolkit.IsValid())
88   Объявляет — FFractureEditorModeToolkit* Toolkit = (FFractureEditorModeToolkit*)ModeToolkit.Get();
89   Вызывает ActionTool->Refresh(*FractureContext, Toolkit)
```

<a id="sym-220559"></a>

## UFractureActionTool::CanExecute

Plugins/Experimental/ChaosEditor/Source/FractureEditor/Public/FractureTool.cpp, строка 94 · function

```
bool UFractureActionTool::CanExecute() const
```

Возвращает результат IsGeometryCollectionSelected без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 94–97

```
96 Возвращает IsGeometryCollectionSelected()
```

<a id="sym-220560"></a>

## UFractureActionTool::IsGeometryCollectionSelected

Plugins/Experimental/ChaosEditor/Source/FractureEditor/Public/FractureTool.cpp, строка 99 · function

```
bool UFractureActionTool::IsGeometryCollectionSelected()
```

AST · строки 99–118

```
101 Объявляет — USelection* SelectedActors = GEditor->GetSelectedActors();
102 Объявляет — TArray<ULevel*> UniqueLevels;
103 Цикл — for (FSelectionIterator Iter(*SelectedActors); Iter; ++Iter)
105   Объявляет — AActor* Actor = Cast<AActor>(*Iter);
106   Если (Actor)
108     Объявляет — TInlineComponentArray<UGeometryCollectionComponent*> GeometryCollectionComponents;
109     Вызывает Actor->GetComponents(GeometryCollectionComponents, true)
111     Если (GeometryCollectionComponents.Num() > 0)
113       Возвращает true
117 Возвращает false
```

<a id="sym-220561"></a>

## UFractureActionTool::IsStaticMeshSelected

Plugins/Experimental/ChaosEditor/Source/FractureEditor/Public/FractureTool.cpp, строка 120 · function

```
bool UFractureActionTool::IsStaticMeshSelected()
```

AST · строки 120–138

```
122 Объявляет — USelection* SelectedActors = GEditor->GetSelectedActors();
123 Цикл — for (FSelectionIterator Iter(*SelectedActors); Iter; ++Iter)
125   Объявляет — AActor* Actor = Cast<AActor>(*Iter);
126   Если (Actor)
128     Объявляет — TInlineComponentArray<UStaticMeshComponent*> StaticMeshComponents;
129     Вызывает Actor->GetComponents(StaticMeshComponents, true)
131     Если (StaticMeshComponents.Num() > 0)
133       Возвращает true
137 Возвращает false
```

<a id="sym-220562"></a>

## UFractureActionTool::AddSingleRootNodeIfRequired

Plugins/Experimental/ChaosEditor/Source/FractureEditor/Public/FractureTool.cpp, строка 140 · function

```
void UFractureActionTool::AddSingleRootNodeIfRequired(UGeometryCollection * GeometryCollectionObject)
```

AST · строки 140–150

```
142 Объявляет — TSharedPtr<FGeometryCollection, ESPMode::ThreadSafe> GeometryCollectionPtr = GeometryCollectionObject->GetGeometryCollection();
143 Если (FGeometryCollection* GeometryCollection = GeometryCollectionPtr.Get())
145   Если (FGeometryCollectionClusteringUtility::ContainsMultipleRootBones(GeometryCollection))
147     Вызывает FGeometryCollectionClusteringUtility::ClusterAllBonesUnderNewRoot(GeometryCollection)
```

<a id="sym-220563"></a>

## UFractureActionTool::AddAdditionalAttributesIfRequired

Plugins/Experimental/ChaosEditor/Source/FractureEditor/Public/FractureTool.cpp, строка 152 · function

```
void UFractureActionTool::AddAdditionalAttributesIfRequired(UGeometryCollection * GeometryCollectionObject)
```

AST · строки 152–162

```
154 Объявляет — TSharedPtr<FGeometryCollection, ESPMode::ThreadSafe> GeometryCollectionPtr = GeometryCollectionObject->GetGeometryCollection();
155 Если (FGeometryCollection* GeometryCollection = GeometryCollectionPtr.Get())
157   Если (!GeometryCollection->HasAttribute("Level", FGeometryCollection::TransformGroup))
159     Вызывает FGeometryCollectionClusteringUtility::UpdateHierarchyLevelOfChildren(GeometryCollection, -1)
```

<a id="sym-220564"></a>

## UFractureActionTool::GetSelectedGeometryCollectionComponents

Plugins/Experimental/ChaosEditor/Source/FractureEditor/Public/FractureTool.cpp, строка 164 · function

```
void UFractureActionTool::GetSelectedGeometryCollectionComponents(TSet<UGeometryCollectionComponent * > & GeomCompSelection,bool bFilterForUniqueRestCollections)
```

AST · строки 164–196

```
166 Объявляет — USelection* SelectionSet = GEditor->GetSelectedActors();
167 Объявляет — TArray<AActor*> SelectedActors;
168 Вызывает SelectedActors.Reserve(SelectionSet->Num())
169 Вызывает SelectionSet->GetSelectedObjects(SelectedActors)
171 Вызывает GeomCompSelection.Empty(SelectionSet->Num())
173 Объявляет — TSet<const UGeometryCollection*> AddedRestCollections;
175 Перебор — for (AActor* Actor : SelectedActors)
177   Объявляет — TInlineComponentArray<UGeometryCollectionComponent*> GeometryCollectionComponents;
178   Вызывает Actor->GetComponents(GeometryCollectionComponents)
179   Если (bFilterForUniqueRestCollections)
181     Перебор — for (UGeometryCollectionComponent* Component : GeometryCollectionComponents)
183       Объявляет — bool bWasInSet = false;
184       Вызывает AddedRestCollections.FindOrAdd(Component->GetRestCollection(), &bWasInSet)
185       Если (!bWasInSet)
187         Вызывает GeomCompSelection.Add(Component)
191   Иначе
193     Вызывает GeomCompSelection.Append(GeometryCollectionComponents)
```

<a id="sym-220565"></a>

## UFractureActionTool::GetSelectedComponentMaterialNames

Plugins/Experimental/ChaosEditor/Source/FractureEditor/Public/FractureTool.cpp, строка 198 · function

```
TArray<FString> UFractureActionTool::GetSelectedComponentMaterialNames(bool bIncludeDefault,bool bUseFullNamesIfPossible)
```

AST · строки 198–239

```
200 Объявляет — TArray<FString> MaterialNames;
202 Если (bIncludeDefault)
204   Вызывает MaterialNames.Add(LOCTEXT("AutomaticMaterialOption", "Automatic").ToString())
206 Объявляет — TSet<UGeometryCollectionComponent*> GeomCompSelection;
207 Вызывает GetSelectedGeometryCollectionComponents(GeomCompSelection)
208 Если (GeomCompSelection.Num() > 1 || !bUseFullNamesIfPossible)
210   Объявляет — int32 MinMaterials = -1;
211   Перебор — for (UGeometryCollectionComponent* Component : GeomCompSelection)
213     Объявляет — int32 NumMaterials = Component->GetNumMaterials();
214     Если (MinMaterials < 0 || NumMaterials < MinMaterials)
216       Записывает в MinMaterials значение NumMaterials
219   Цикл — for (int32 MatIdx = 0; MatIdx < MinMaterials; ++MatIdx)
221     Вызывает MaterialNames.Add(FString::Printf(TEXT("[%d]"), MatIdx))
224 Иначе
224   Если (GeomCompSelection.Num() == 1)
226     Перебор — for (UGeometryCollectionComponent* Component : GeomCompSelection)
228       Объявляет — int32 NumMaterials = Component->GetNumMaterials();
229       Цикл — for (int32 MatIdx = 0; MatIdx < NumMaterials; ++MatIdx)
231         Объявляет — UMaterialInterface* Material = Component->GetMaterial(MatIdx);
232         Объявляет — FString MaterialName = Material ? Material->GetName() : LOCTEXT("NoMaterialName", "None").ToString();
233         Вызывает MaterialNames.Add(FString::Printf(TEXT("[%d] %s"), MatIdx, *MaterialName))
238 Возвращает MaterialNames
```

<a id="sym-220566"></a>

## UFractureActionTool::Refresh

Plugins/Experimental/ChaosEditor/Source/FractureEditor/Public/FractureTool.cpp, строка 241 · function

```
void UFractureActionTool::Refresh(UGeometryCollectionComponent * GeometryCollectionComponent,FFractureEditorModeToolkit * Toolkit,const TArray<int32> & SetSelection,bool bClearSelection,bool bMustUpdateBoneColors)
```

AST · строки 241–266

```
243 Объявляет — FGeometryCollectionEdit CollectionEdit = GeometryCollectionComponent->EditRestCollection(GeometryCollection::EEditUpdate::None);
244 Объявляет — TSharedPtr<FGeometryCollection, ESPMode::ThreadSafe> GeometryCollectionPtr = CollectionEdit.GetRestCollection()->GetGeometryCollection();
246 Вызывает FGeometryCollectionClusteringUtility::UpdateHierarchyLevelOfChildren(GeometryCollectionPtr.Get(), -1)
248 Вызывает Toolkit->RegenerateOutliner()
249 Вызывает Toolkit->RegenerateHistogram()
251 Если (bMustUpdateBoneColors)
253   Вызывает GeometryCollectionComponent->EditBoneSelection(true)
256 Если (bClearSelection)
258   Вызывает FFractureSelectionTools::ClearSelectedBones(GeometryCollectionComponent)
260 Иначе
262   Вызывает FFractureSelectionTools::ToggleSelectedBones(GeometryCollectionComponent, SetSelection, true, true)
265 Вызывает CollectionEdit.GetRestCollection()->RebuildRenderData()
```

<a id="sym-220567"></a>

## UFractureActionTool::Refresh

Plugins/Experimental/ChaosEditor/Source/FractureEditor/Public/FractureTool.cpp, строка 268 · function

```
void UFractureActionTool::Refresh(FFractureToolContext & Context,FFractureEditorModeToolkit * Toolkit,bool bClearSelection)
```

AST · строки 268–272

```
270 Объявляет — UGeometryCollectionComponent* GeometryCollectionComponent = Context.GetGeometryCollectionComponent();
271 Вызывает Refresh(GeometryCollectionComponent, Toolkit, Context.GetSelection(), bClearSelection)
```

<a id="sym-220568"></a>

## UFractureActionTool::SetOutlinerComponents

Plugins/Experimental/ChaosEditor/Source/FractureEditor/Public/FractureTool.cpp, строка 274 · function

```
void UFractureActionTool::SetOutlinerComponents(TArray<FFractureToolContext> & InContexts,FFractureEditorModeToolkit * Toolkit)
```

AST · строки 274–286

```
277 Объявляет — TArray<UGeometryCollectionComponent*> Components;
278 Перебор — for (FFractureToolContext& Context : InContexts)
280   Если (Context.GetGeometryCollection())
282     Вызывает Components.AddUnique(Context.GetGeometryCollectionComponent())
285 Вызывает Toolkit->SetOutlinerComponents(Components)
```

<a id="sym-220569"></a>

## UFractureActionTool::ClearProximity

Plugins/Experimental/ChaosEditor/Source/FractureEditor/Public/FractureTool.cpp, строка 288 · function

```
void UFractureActionTool::ClearProximity(FGeometryCollection * GeometryCollection)
```

AST · строки 288–294

```
290 Если (GeometryCollection->HasAttribute("Proximity", FGeometryCollection::GeometryGroup))
292   Вызывает GeometryCollection->RemoveAttribute("Proximity", FGeometryCollection::GeometryGroup)
```

<a id="sym-220570"></a>

## UFractureActionTool::GetFractureToolContexts

Plugins/Experimental/ChaosEditor/Source/FractureEditor/Public/FractureTool.cpp, строка 296 · function

```
TArray<FFractureToolContext> UFractureActionTool::GetFractureToolContexts() const
```

AST · строки 296–309

```
298 Объявляет — TArray<FFractureToolContext> Contexts;
301 Объявляет — TSet<UGeometryCollectionComponent*> GeomCompSelection;
302 Вызывает GetSelectedGeometryCollectionComponents(GeomCompSelection)
303 Перебор — for (UGeometryCollectionComponent* GeometryCollectionComponent : GeomCompSelection)
305   Вызывает Contexts.Emplace(GeometryCollectionComponent)
308 Возвращает Contexts
```

<a id="sym-220571"></a>

## UFractureModalTool::EnumerateVisualizationMapping

Plugins/Experimental/ChaosEditor/Source/FractureEditor/Public/FractureTool.cpp, строка 312 · function

```
void UFractureModalTool::EnumerateVisualizationMapping(const FVisualizationMappings & Mappings,int32 ArrayNum,TFunctionRef<void (int32 Idx,FVector ExplodedVector)> Func) const
```

AST · строки 312–324

```
314 Цикл — for (int32 MappingIdx = 0; MappingIdx < Mappings.Mappings.Num(); MappingIdx++)
316   Объявляет — const FVisualizationMappings::FIndexMapping& Mapping = Mappings.Mappings[MappingIdx];
317   Объявляет — FVector Offset = Mappings.GetExplodedVector(MappingIdx, VisualizedCollections[Mapping.CollectionIdx]);
318   Объявляет — int32 EndIdx = Mappings.GetEndIdx(MappingIdx, ArrayNum);
319   Цикл — for (int32 Idx = Mapping.StartIdx; Idx < EndIdx; Idx++)
321     Вызывает Func(Idx, Offset)
```

<a id="sym-220572"></a>

## UFractureModalTool::OverrideEditorViewFlagsForLineRendering

Plugins/Experimental/ChaosEditor/Source/FractureEditor/Public/FractureTool.cpp, строка 327 · function

```
void UFractureModalTool::OverrideEditorViewFlagsForLineRendering()
```

AST · строки 327–347

```
329 Объявляет — FLevelEditorModule& LevelEditorModule = FModuleManager::GetModuleChecked<FLevelEditorModule>("LevelEditor");
330 Объявляет — TSharedPtr<ILevelEditor> LevelEditor = LevelEditorModule.GetFirstLevelEditor();
331 Если (LevelEditor.IsValid())
333   Объявляет — TArray<TSharedPtr<SLevelViewport>> Viewports = LevelEditor->GetViewports();
334   Перебор — for (const TSharedPtr<SLevelViewport>& ViewportWindow : Viewports)
336     Если (ViewportWindow.IsValid())
338       Объявляет — FEditorViewportClient& Viewport = ViewportWindow->GetAssetViewportClient();
339       Вызывает Viewport.EnableOverrideEngineShowFlags([](FEngineShowFlags& Flags) { Flags.SetTemporalAA(false); Flags.SetMotionBlur(false); })
```

<a id="sym-220573"></a>

## UFractureModalTool::OverrideEditorViewFlagsForLineRendering::__anoneb9b62a20102

Plugins/Experimental/ChaosEditor/Source/FractureEditor/Public/FractureTool.cpp, строка 340 · function

```
UFractureModalTool::OverrideEditorViewFlagsForLineRendering::__anoneb9b62a20102(FEngineShowFlags& Flags)
```

Лямбда AST · строки 340–343

```
339 Захват лямбды — []
341 Вызывает Flags.SetTemporalAA(false)
342 Вызывает Flags.SetMotionBlur(false)
```

<a id="sym-220574"></a>

## UFractureModalTool::RestoreEditorViewFlags

Plugins/Experimental/ChaosEditor/Source/FractureEditor/Public/FractureTool.cpp, строка 349 · function

```
void UFractureModalTool::RestoreEditorViewFlags()
```

AST · строки 349–365

```
351 Объявляет — FLevelEditorModule& LevelEditorModule = FModuleManager::GetModuleChecked<FLevelEditorModule>("LevelEditor");
352 Объявляет — TSharedPtr<ILevelEditor> LevelEditor = LevelEditorModule.GetFirstLevelEditor();
353 Если (LevelEditor.IsValid())
355   Объявляет — TArray<TSharedPtr<SLevelViewport>> Viewports = LevelEditor->GetViewports();
356   Перебор — for (const TSharedPtr<SLevelViewport>& ViewportWindow : Viewports)
358     Если (ViewportWindow.IsValid())
360       Объявляет — FEditorViewportClient& Viewport = ViewportWindow->GetAssetViewportClient();
361       Вызывает Viewport.DisableOverrideEngineShowFlags()
```

<a id="sym-220575"></a>

## UFractureModalTool::NotifyOfPropertyChangeByTool

Plugins/Experimental/ChaosEditor/Source/FractureEditor/Public/FractureTool.cpp, строка 367 · function

```
void UFractureModalTool::NotifyOfPropertyChangeByTool(UFractureToolSettings * PropertySet) const
```

Передаёт управление OnPropertyModifiedDirectlyByTool.Broadcast с аргументами PropertySet. Сам вызов записан как отдельная инструкция.

AST · строки 367–370

```
369 Вызывает OnPropertyModifiedDirectlyByTool.Broadcast(PropertySet)
```

<a id="sym-220576"></a>

## UFractureModalTool::Execute

Plugins/Experimental/ChaosEditor/Source/FractureEditor/Public/FractureTool.cpp, строка 373 · function

```
void UFractureModalTool::Execute(TWeakPtr<FFractureEditorModeToolkit> InToolkit)
```

AST · строки 373–429

```
375 Объявляет — TSharedPtr<FFractureEditorModeToolkit> ModeToolkit = InToolkit.Pin();
376 Если (ModeToolkit.IsValid())
378   Объявляет — FFractureEditorModeToolkit* Toolkit = ModeToolkit.Get();
380   Объявляет — TArray<FFractureToolContext> FractureContexts = GetFractureToolContexts();
382   Перебор — for (FFractureToolContext& FractureContext : FractureContexts)
384     Если (FractureContext.GetGeometryCollection())
386       Объявляет — FGeometryCollectionEdit EditCollection(FractureContext.GetGeometryCollectionComponent(), GeometryCollection::EEditUpdate::RestPhysicsDynamic, !ExecuteUpdatesShape());
388       Объявляет — int32 InitialNumTransforms = FractureContext.GetGeometryCollection()->NumElements(FGeometryCollection::TransformGroup);
389       Объявляет — int32 FirstNewGeometryIndex = ExecuteFracture(FractureContext);
391       Если (FirstNewGeometryIndex > INDEX_NONE)
393         Вызывает PostFractureProcess(FractureContext, FirstNewGeometryIndex)
395         Вызывает FractureContext.GenerateGuids(FirstNewGeometryIndex)
398         Объявляет — const TManagedArray<int32>& TransformIndex = FractureContext.GetGeometryCollection()->GetAttribute<int32>("TransformIndex", FGeometryCollection::GeometryGroup);
399         Объявляет — int32 LastGeometryIndex = TransformIndex.Num();
401         Объявляет — TArray<int32> NewTransforms;
402         Вызывает NewTransforms.Reserve(LastGeometryIndex - FirstNewGeometryIndex)
403         Цикл — for (int32 GeometryIndex = FirstNewGeometryIndex; GeometryIndex < LastGeometryIndex; ++GeometryIndex)
405           Вызывает NewTransforms.Add(TransformIndex[GeometryIndex])
408         Вызывает FractureContext.SetSelection(NewTransforms)
410       Иначе
414         Объявляет — int32 NumTransforms = FractureContext.GetGeometryCollection()->NumElements(FGeometryCollection::TransformGroup);
415         Объявляет — TArray<int32>& Selection = FractureContext.GetSelection();
416         Если (InitialNumTransforms != NumTransforms)
418           Вызывает Selection.Empty()
420         Вызывает FractureContext.Sanitize(false)
423       Вызывает Refresh(FractureContext, Toolkit)
427   Вызывает SetOutlinerComponents(FractureContexts, Toolkit)
```

<a id="sym-220577"></a>

## UFractureModalTool::CanExecute

Plugins/Experimental/ChaosEditor/Source/FractureEditor/Public/FractureTool.cpp, строка 431 · function

```
bool UFractureModalTool::CanExecute() const
```

AST · строки 431–444

```
433 Если (!IsGeometryCollectionSelected())
435   Возвращает false
443 Возвращает true
```

<a id="sym-220578"></a>

## UFractureModalTool::PostEditChangeChainProperty

Plugins/Experimental/ChaosEditor/Source/FractureEditor/Public/FractureTool.cpp, строка 446 · function

```
void UFractureModalTool::PostEditChangeChainProperty(struct FPropertyChangedChainEvent & PropertyChangedEvent)
```

Передаёт управление FractureContextChanged без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 446–449

```
448 Вызывает FractureContextChanged()
```

<a id="sym-220579"></a>

## UFractureModalTool::OnComponentTransformChangedInternal

Plugins/Experimental/ChaosEditor/Source/FractureEditor/Public/FractureTool.cpp, строка 452 · function

```
void UFractureModalTool::OnComponentTransformChangedInternal(USceneComponent * InRootComponent,ETeleportType Teleport)
```

AST · строки 452–463

```
454 Если (UGeometryCollectionComponent* GeomColl = Cast<UGeometryCollectionComponent>(InRootComponent))
456   Объявляет — bool bIsSel = GeomColl->IsSelected();
457   Объявляет — bool bActorIsSel = GeomColl->GetOwner()->IsSelected();
458   Если (bIsSel || bActorIsSel)
460     Вызывает OnComponentTransformChanged(GeomColl)
```

<a id="sym-220580"></a>

## FVisualizationMappings::GetExplodedVector

Plugins/Experimental/ChaosEditor/Source/FractureEditor/Public/FractureTool.cpp, строка 466 · function

```
FVector FVisualizationMappings::GetExplodedVector(int32 MappingIdx,const UGeometryCollectionComponent * CollectionComponent) const
```

AST · строки 466–479

```
468 Объявляет — int32 BoneIdx = Mappings[MappingIdx].BoneIdx;
469 Если (BoneIdx != INDEX_NONE && CollectionComponent)
471   Объявляет — const FGeometryCollection& Collection = *CollectionComponent->GetRestCollection()->GetGeometryCollection();
472   Если (Collection.HasAttribute("ExplodedVector", FGeometryCollection::TransformGroup))
474     Объявляет — FVector Offset = (FVector)Collection.GetAttribute<FVector3f>("ExplodedVector", FGeometryCollection::TransformGroup)[BoneIdx];
475     Возвращает CollectionComponent->GetOwner()->GetActorTransform().TransformVector(Offset)
478 Возвращает FVector::ZeroVector
```

<a id="sym-220581"></a>

## DECLARE_LOG_CATEGORY_EXTERN

Plugins/Experimental/ChaosEditor/Source/FractureEditor/Public/FractureTool.h, строка 24 · prototype

```
DECLARE_LOG_CATEGORY_EXTERN(LogFractureTool,Log,All)
```

[Одноимённые определения макроса](macros.md#macro-328)

<a id="sym-220582"></a>

## UFractureToolSettings::UFractureToolSettings

Plugins/Experimental/ChaosEditor/Source/FractureEditor/Public/FractureTool.h, строка 31 · function

```
UFractureToolSettings::UFractureToolSettings(const FObjectInitializer & ObjInit)
```

AST · строки 31–31

```
31 Инициализирует — : Super(ObjInit)
31 Пустое тело функции.
```

<a id="sym-220583"></a>

## UFractureToolSettings::PostEditChangeProperty

Plugins/Experimental/ChaosEditor/Source/FractureEditor/Public/FractureTool.h, строка 33 · prototype

```
void UFractureToolSettings::PostEditChangeProperty(FPropertyChangedEvent & PropertyChangedEvent)
```

[Разбор связанной реализации](symbols-0221.md#sym-220554)

<a id="sym-220584"></a>

## UFractureToolSettings::PostEditChangeChainProperty

Plugins/Experimental/ChaosEditor/Source/FractureEditor/Public/FractureTool.h, строка 34 · prototype

```
void UFractureToolSettings::PostEditChangeChainProperty(struct FPropertyChangedChainEvent & PropertyChangedEvent)
```

[Разбор связанной реализации](symbols-0221.md#sym-220555)

<a id="sym-220585"></a>

## UFractureActionTool::UFractureActionTool

Plugins/Experimental/ChaosEditor/Source/FractureEditor/Public/FractureTool.h, строка 49 · function

```
UFractureActionTool::UFractureActionTool(const FObjectInitializer & ObjInit)
```

AST · строки 49–49

```
49 Инициализирует — : Super(ObjInit)
49 Пустое тело функции.
```

<a id="sym-220586"></a>

## UFractureActionTool::GetDisplayText

Plugins/Experimental/ChaosEditor/Source/FractureEditor/Public/FractureTool.h, строка 52 · function

```
FText UFractureActionTool::GetDisplayText() const
```

Возвращает результат FText без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 52–52

```
52 Возвращает FText()
```

<a id="sym-220587"></a>

## UFractureActionTool::GetTooltipText

Plugins/Experimental/ChaosEditor/Source/FractureEditor/Public/FractureTool.h, строка 53 · function

```
FText UFractureActionTool::GetTooltipText() const
```

Возвращает результат FText без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 53–53

```
53 Возвращает FText()
```

<a id="sym-220588"></a>

## UFractureActionTool::GetToolIcon

Plugins/Experimental/ChaosEditor/Source/FractureEditor/Public/FractureTool.h, строка 55 · function

```
FSlateIcon UFractureActionTool::GetToolIcon() const
```

Возвращает результат FSlateIcon без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 55–55

```
55 Возвращает FSlateIcon()
```

<a id="sym-220589"></a>

## UFractureActionTool::Execute

Plugins/Experimental/ChaosEditor/Source/FractureEditor/Public/FractureTool.h, строка 58 · function

```
void UFractureActionTool::Execute(TWeakPtr<FFractureEditorModeToolkit> InToolkit)
```

AST · строки 58–58

```
58 Пустое тело функции.
```

<a id="sym-220590"></a>

## UFractureActionTool::CanExecute

Plugins/Experimental/ChaosEditor/Source/FractureEditor/Public/FractureTool.h, строка 59 · prototype

```
bool UFractureActionTool::CanExecute() const
```

[Разбор связанной реализации](symbols-0221.md#sym-220559)

<a id="sym-220591"></a>

## UFractureActionTool::GetUICommandInfo

Plugins/Experimental/ChaosEditor/Source/FractureEditor/Public/FractureTool.h, строка 62 · prototype

```
const TSharedPtr<FUICommandInfo> & UFractureActionTool::GetUICommandInfo() const
```

[Разбор связанной реализации](symbols-0221.md#sym-220556)

Комментарий исходника

```
Gets the UI command info for this command
```

<a id="sym-220592"></a>

## UFractureActionTool::RegisterUICommand

Plugins/Experimental/ChaosEditor/Source/FractureEditor/Public/FractureTool.h, строка 64 · function

```
void UFractureActionTool::RegisterUICommand(FFractureEditorCommands * BindingContext)
```

AST · строки 64–64

```
64 Пустое тело функции.
```

<a id="sym-220593"></a>

## UFractureActionTool::GetFractureToolContexts

Plugins/Experimental/ChaosEditor/Source/FractureEditor/Public/FractureTool.h, строка 66 · prototype

```
TArray<FFractureToolContext> UFractureActionTool::GetFractureToolContexts() const
```

[Разбор связанной реализации](symbols-0221.md#sym-220570)

<a id="sym-220594"></a>

## UFractureActionTool::FModifyContextScope::FModifyContextScope

Plugins/Experimental/ChaosEditor/Source/FractureEditor/Public/FractureTool.h, строка 75 · prototype

```
UFractureActionTool::FModifyContextScope::FModifyContextScope(UFractureActionTool * ActionTool,FFractureToolContext * FractureContext,bool bWantPhysicsUpdate=true)
```

[Разбор связанной реализации](symbols-0221.md#sym-220557)

<a id="sym-220595"></a>

## UFractureActionTool::FModifyContextScope::~FModifyContextScope

Plugins/Experimental/ChaosEditor/Source/FractureEditor/Public/FractureTool.h, строка 77 · prototype

```
UFractureActionTool::FModifyContextScope::~FModifyContextScope()
```

[Разбор связанной реализации](symbols-0221.md#sym-220558)

<a id="sym-220596"></a>

## UFractureActionTool::GetSelectedGeometryCollectionComponents

Plugins/Experimental/ChaosEditor/Source/FractureEditor/Public/FractureTool.h, строка 87 · prototype

```
void UFractureActionTool::GetSelectedGeometryCollectionComponents(TSet<UGeometryCollectionComponent * > & GeomCompSelection,bool bFilterForUniqueRestCollections=false)
```

[Разбор связанной реализации](symbols-0221.md#sym-220564)

Комментарий исходника

```
Get the Geometry Collection components in the current selection
@param GeomCompSelection					the set to fill with Geometry Collection components
@param bFilterForUniqueRestCollections	if true, and selection contains multiple components backed by the same Rest Collection asset, the selection will be filtered to only contain one component per asset
```

<a id="sym-220597"></a>

## UFractureActionTool::GetSelectedComponentMaterialNames

Plugins/Experimental/ChaosEditor/Source/FractureEditor/Public/FractureTool.h, строка 88 · prototype

```
TArray<FString> UFractureActionTool::GetSelectedComponentMaterialNames(bool bIncludeDefault,bool bUseFullNamesIfPossible=true)
```

[Разбор связанной реализации](symbols-0221.md#sym-220565)

<a id="sym-220598"></a>

## UFractureActionTool::IsStaticMeshSelected

Plugins/Experimental/ChaosEditor/Source/FractureEditor/Public/FractureTool.h, строка 92 · prototype

```
bool UFractureActionTool::IsStaticMeshSelected()
```

[Разбор связанной реализации](symbols-0221.md#sym-220561)

<a id="sym-220599"></a>

## UFractureActionTool::IsGeometryCollectionSelected

Plugins/Experimental/ChaosEditor/Source/FractureEditor/Public/FractureTool.h, строка 93 · prototype

```
bool UFractureActionTool::IsGeometryCollectionSelected()
```

[Разбор связанной реализации](symbols-0221.md#sym-220560)

<a id="sym-220600"></a>

## UFractureActionTool::AddSingleRootNodeIfRequired

Plugins/Experimental/ChaosEditor/Source/FractureEditor/Public/FractureTool.h, строка 94 · prototype

```
void UFractureActionTool::AddSingleRootNodeIfRequired(UGeometryCollection * GeometryCollectionObject)
```

[Разбор связанной реализации](symbols-0221.md#sym-220562)

<a id="sym-220601"></a>

## UFractureActionTool::AddAdditionalAttributesIfRequired

Plugins/Experimental/ChaosEditor/Source/FractureEditor/Public/FractureTool.h, строка 95 · prototype

```
void UFractureActionTool::AddAdditionalAttributesIfRequired(UGeometryCollection * GeometryCollectionObject)
```

[Разбор связанной реализации](symbols-0221.md#sym-220563)

<a id="sym-220602"></a>

## UFractureActionTool::Refresh

Plugins/Experimental/ChaosEditor/Source/FractureEditor/Public/FractureTool.h, строка 96 · prototype

```
void UFractureActionTool::Refresh(FFractureToolContext & Context,FFractureEditorModeToolkit * Toolkit,bool bClearSelection=false)
```

[Разбор связанной реализации](symbols-0221.md#sym-220567)

<a id="sym-220603"></a>

## UFractureActionTool::Refresh

Plugins/Experimental/ChaosEditor/Source/FractureEditor/Public/FractureTool.h, строка 97 · prototype

```
void UFractureActionTool::Refresh(UGeometryCollectionComponent * Component,FFractureEditorModeToolkit * Toolkit,const TArray<int32> & SetSelection,bool bClearSelection=false,bool bMustUpdateBoneColors=false)
```

[Разбор связанной реализации](symbols-0221.md#sym-220566)

<a id="sym-220604"></a>

## UFractureActionTool::SetOutlinerComponents

Plugins/Experimental/ChaosEditor/Source/FractureEditor/Public/FractureTool.h, строка 98 · prototype

```
void UFractureActionTool::SetOutlinerComponents(TArray<FFractureToolContext> & InContexts,FFractureEditorModeToolkit * Toolkit)
```

[Разбор связанной реализации](symbols-0221.md#sym-220568)

<a id="sym-220605"></a>

## UFractureActionTool::ClearProximity

Plugins/Experimental/ChaosEditor/Source/FractureEditor/Public/FractureTool.h, строка 99 · prototype

```
void UFractureActionTool::ClearProximity(FGeometryCollection * GeometryCollection)
```

[Разбор связанной реализации](symbols-0221.md#sym-220569)

<a id="sym-220606"></a>

## FVisualizationMappings::GetExplodedVector

Plugins/Experimental/ChaosEditor/Source/FractureEditor/Public/FractureTool.h, строка 120 · prototype

```
FVector FVisualizationMappings::GetExplodedVector(int32 MappingIdx,const UGeometryCollectionComponent * Collection) const
```

[Разбор связанной реализации](symbols-0221.md#sym-220580)

<a id="sym-220607"></a>

## FVisualizationMappings::Empty

Plugins/Experimental/ChaosEditor/Source/FractureEditor/Public/FractureTool.h, строка 122 · function

```
void FVisualizationMappings::Empty()
```

Передаёт управление Mappings.Empty без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 122–125

```
124 Вызывает Mappings.Empty()
```

<a id="sym-220608"></a>

## FVisualizationMappings::AddMapping

Plugins/Experimental/ChaosEditor/Source/FractureEditor/Public/FractureTool.h, строка 127 · function

```
void FVisualizationMappings::AddMapping(int32 CollectionIdx,int32 BoneIdx,int32 StartIdx=INDEX_NONE)
```

Передаёт управление Mappings.Add с аргументами { CollectionIdx, BoneIdx, StartIdx }. Сам вызов записан как отдельная инструкция.

AST · строки 127–130

```
129 Вызывает Mappings.Add({ CollectionIdx, BoneIdx, StartIdx })
```

<a id="sym-220609"></a>

## FVisualizationMappings::GetEndIdx

Plugins/Experimental/ChaosEditor/Source/FractureEditor/Public/FractureTool.h, строка 131 · function

```
int32 FVisualizationMappings::GetEndIdx(int32 CorrespondIdx,int32 ArrayNum) const
```

AST · строки 131–141

```
133 Если (CorrespondIdx + 1 < Mappings.Num())
135   Возвращает Mappings[CorrespondIdx + 1].StartIdx
137 Иначе
139   Возвращает ArrayNum
```

<a id="sym-220610"></a>

## UFractureModalTool::UFractureModalTool

Plugins/Experimental/ChaosEditor/Source/FractureEditor/Public/FractureTool.h, строка 151 · function

```
UFractureModalTool::UFractureModalTool(const FObjectInitializer & ObjInit)
```

AST · строки 151–151

```
151 Инициализирует — : Super(ObjInit)
151 Пустое тело функции.
```

<a id="sym-220611"></a>

## UFractureModalTool::GetSettingsObjects

Plugins/Experimental/ChaosEditor/Source/FractureEditor/Public/FractureTool.h, строка 153 · function

```
TArray<UObject * > UFractureModalTool::GetSettingsObjects() const
```

AST · строки 153–153

```
153 Возвращает TArray<UObject*>()
```

<a id="sym-220612"></a>

## UFractureModalTool::PostEditChangeProperty

Plugins/Experimental/ChaosEditor/Source/FractureEditor/Public/FractureTool.h, строка 154 · function

```
void UFractureModalTool::PostEditChangeProperty(FPropertyChangedEvent & PropertyChangedEvent)
```

AST · строки 154–154

```
154 Пустое тело функции.
```

<a id="sym-220613"></a>

## UFractureModalTool::GetApplyText

Plugins/Experimental/ChaosEditor/Source/FractureEditor/Public/FractureTool.h, строка 157 · function

```
FText UFractureModalTool::GetApplyText() const
```

Возвращает результат FText без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 157–157

```
157 Возвращает FText()
```

<a id="sym-220614"></a>

## UFractureModalTool::Execute

Plugins/Experimental/ChaosEditor/Source/FractureEditor/Public/FractureTool.h, строка 160 · prototype

```
void UFractureModalTool::Execute(TWeakPtr<FFractureEditorModeToolkit> InToolkit)
```

[Разбор связанной реализации](symbols-0221.md#sym-220576)

Комментарий исходника

```
Executes the command.  Derived types need to be implemented in a thread safe way
```

<a id="sym-220615"></a>

## UFractureModalTool::CanExecute

Plugins/Experimental/ChaosEditor/Source/FractureEditor/Public/FractureTool.h, строка 161 · prototype

```
bool UFractureModalTool::CanExecute() const
```

[Разбор связанной реализации](symbols-0221.md#sym-220577)

<a id="sym-220616"></a>

## UFractureModalTool::ExecuteUpdatesShape

Plugins/Experimental/ChaosEditor/Source/FractureEditor/Public/FractureTool.h, строка 163 · function

```
bool UFractureModalTool::ExecuteUpdatesShape() const
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 163–166

```
165 Возвращает true
```

<a id="sym-220617"></a>

## UFractureModalTool::ExecuteFracture

Plugins/Experimental/ChaosEditor/Source/FractureEditor/Public/FractureTool.h, строка 169 · function

```
int32 UFractureModalTool::ExecuteFracture(const FFractureToolContext & FractureContext)
```

AST · строки 169–169

```
169 Возвращает INDEX_NONE
```

<a id="sym-220618"></a>

## UFractureModalTool::PostFractureProcess

Plugins/Experimental/ChaosEditor/Source/FractureEditor/Public/FractureTool.h, строка 172 · function

```
void UFractureModalTool::PostFractureProcess(const FFractureToolContext & FractureContext,int32 FirstNewGeometryIndex)
```

AST · строки 172–175

```
173 Пустое тело функции.
```

<a id="sym-220619"></a>

## UFractureModalTool::OnTick

Plugins/Experimental/ChaosEditor/Source/FractureEditor/Public/FractureTool.h, строка 177 · function

```
void UFractureModalTool::OnTick(float DeltaTime)
```

AST · строки 177–177

```
177 Пустое тело функции.
```

<a id="sym-220620"></a>

## UFractureModalTool::Render

Plugins/Experimental/ChaosEditor/Source/FractureEditor/Public/FractureTool.h, строка 180 · function

```
void UFractureModalTool::Render(const FSceneView * View,FViewport * Viewport,FPrimitiveDrawInterface * PDI)
```

AST · строки 180–180

```
180 Пустое тело функции.
```

<a id="sym-220621"></a>

## UFractureModalTool::DrawHUD

Plugins/Experimental/ChaosEditor/Source/FractureEditor/Public/FractureTool.h, строка 181 · function

```
void UFractureModalTool::DrawHUD(FEditorViewportClient * ViewportClient,FViewport * Viewport,const FSceneView * View,FCanvas * Canvas)
```

AST · строки 181–181

```
181 Пустое тело функции.
```

<a id="sym-220622"></a>

## UFractureModalTool::PostEditChangeChainProperty

Plugins/Experimental/ChaosEditor/Source/FractureEditor/Public/FractureTool.h, строка 183 · prototype

```
void UFractureModalTool::PostEditChangeChainProperty(struct FPropertyChangedChainEvent & PropertyChangedEvent)
```

[Разбор связанной реализации](symbols-0221.md#sym-220578)

<a id="sym-220623"></a>

## UFractureModalTool::FractureContextChanged

Plugins/Experimental/ChaosEditor/Source/FractureEditor/Public/FractureTool.h, строка 184 · function

```
void UFractureModalTool::FractureContextChanged()
```

AST · строки 184–184

```
184 Пустое тело функции.
```

<a id="sym-220624"></a>

## UFractureModalTool::SelectedBonesChanged

Plugins/Experimental/ChaosEditor/Source/FractureEditor/Public/FractureTool.h, строка 187 · function

```
void UFractureModalTool::SelectedBonesChanged()
```

AST · строки 187–187

```
187 Пустое тело функции.
```

<a id="sym-220625"></a>

## UFractureModalTool::Setup

Plugins/Experimental/ChaosEditor/Source/FractureEditor/Public/FractureTool.h, строка 190 · function

```
void UFractureModalTool::Setup(TWeakPtr<FFractureEditorModeToolkit> InToolkit)
```

AST · строки 190–193

```
192 Вызывает GEngine->OnComponentTransformChanged().AddUObject(this, &UFractureModalTool::OnComponentTransformChangedInternal)
```

<a id="sym-220626"></a>

## UFractureModalTool::Shutdown

Plugins/Experimental/ChaosEditor/Source/FractureEditor/Public/FractureTool.h, строка 196 · function

```
void UFractureModalTool::Shutdown()
```

AST · строки 196–201

```
198 Вызывает GEngine->OnComponentTransformChanged().RemoveAll(this)
199 Вызывает ClearVisualizations()
200 Вызывает RestoreEditorViewFlags()
```

<a id="sym-220627"></a>

## UFractureModalTool::OnComponentTransformChanged

Plugins/Experimental/ChaosEditor/Source/FractureEditor/Public/FractureTool.h, строка 204 · function

```
void UFractureModalTool::OnComponentTransformChanged(UGeometryCollectionComponent * Component)
```

Передаёт управление FractureContextChanged без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 204–207

```
206 Вызывает FractureContextChanged()
```

<a id="sym-220628"></a>

## UFractureModalTool::NotifyOfPropertyChangeByTool

Plugins/Experimental/ChaosEditor/Source/FractureEditor/Public/FractureTool.h, строка 215 · prototype

```
void UFractureModalTool::NotifyOfPropertyChangeByTool(UFractureToolSettings * PropertySet) const
```

[Разбор связанной реализации](symbols-0221.md#sym-220575)

Комментарий исходника

```
Call after changing properties internally in the tool to allow external views of the property
to update properly. This is meant as an outward notification mechanism, not a way to to
pass along notifications, so don't call this if the property is changed externally (i.e., this
should not usually be called from OnPropertyModified unless the tool adds changes of its own).
```

<a id="sym-220629"></a>

## UFractureModalTool::DECLARE_MULTICAST_DELEGATE_OneParam

Plugins/Experimental/ChaosEditor/Source/FractureEditor/Public/FractureTool.h, строка 222 · prototype

```
UFractureModalTool::DECLARE_MULTICAST_DELEGATE_OneParam(OnToolPropertyInternallyModified,UObject *)
```

Явное объявление · строки 222–222

```
Объявляет многоадресный делегат. Аргументы объявления — (OnToolPropertyInternallyModified,UObject *). Вызов макроса создаёт тип; выполнение привязанных обработчиков происходит при обращении к экземпляру делегата.
Source/Runtime/Core/Public/Delegates/DelegateCombinations.h:49  UE_PRIVATE_DECLARE_MULTICAST_DELEGATE(DelegateName, void(Param1Type))
```

<a id="sym-220630"></a>

## UFractureModalTool::ClearVisualizations

Plugins/Experimental/ChaosEditor/Source/FractureEditor/Public/FractureTool.h, строка 231 · function

```
void UFractureModalTool::ClearVisualizations()
```

Передаёт управление VisualizedCollections.Empty без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 231–234

```
233 Вызывает VisualizedCollections.Empty()
```

<a id="sym-220631"></a>

## UFractureModalTool::EnumerateVisualizationMapping

Plugins/Experimental/ChaosEditor/Source/FractureEditor/Public/FractureTool.h, строка 236 · prototype

```
void UFractureModalTool::EnumerateVisualizationMapping(const FVisualizationMappings & Mappings,int32 ArrayNum,TFunctionRef<void (int32 Idx,FVector ExplodedVector)> Func) const
```

[Разбор связанной реализации](symbols-0221.md#sym-220571)

<a id="sym-220632"></a>

## UFractureModalTool::OnComponentTransformChangedInternal

Plugins/Experimental/ChaosEditor/Source/FractureEditor/Public/FractureTool.h, строка 238 · prototype

```
void UFractureModalTool::OnComponentTransformChangedInternal(USceneComponent * InRootComponent,ETeleportType Teleport)
```

[Разбор связанной реализации](symbols-0221.md#sym-220579)

<a id="sym-220633"></a>

## UFractureModalTool::OverrideEditorViewFlagsForLineRendering

Plugins/Experimental/ChaosEditor/Source/FractureEditor/Public/FractureTool.h, строка 241 · prototype

```
void UFractureModalTool::OverrideEditorViewFlagsForLineRendering()
```

[Разбор связанной реализации](symbols-0221.md#sym-220572)

Комментарий исходника

```
Call to override editor view flags to disable temporal AA and motion blur, which make the lines look bad
```

<a id="sym-220634"></a>

## UFractureModalTool::RestoreEditorViewFlags

Plugins/Experimental/ChaosEditor/Source/FractureEditor/Public/FractureTool.h, строка 243 · prototype

```
void UFractureModalTool::RestoreEditorViewFlags()
```

[Разбор связанной реализации](symbols-0221.md#sym-220574)

Комментарий исходника

```
Restore editor view flags
```

<a id="sym-220635"></a>

## UFractureInteractiveTool::UFractureInteractiveTool

Plugins/Experimental/ChaosEditor/Source/FractureEditor/Public/FractureTool.h, строка 255 · function

```
UFractureInteractiveTool::UFractureInteractiveTool(const FObjectInitializer & ObjInit)
```

AST · строки 255–255

```
255 Инициализирует — : Super(ObjInit)
255 Пустое тело функции.
```

<a id="sym-220636"></a>

## UnpackUInt

Plugins/Experimental/ChaosFlesh/Shaders/Private/DIFleshDeformer.ush, строка 73 · function

```
uint UnpackUInt(const Buffer<uint> Array,const uint Index,const uint Stride,const uint NumValues)
```

AST · строки 73–86

```
76 Если (Index >= NumValues)
77   Возвращает 0
79 Объявляет — uint ValsPerEntry = 4 / Stride;
80 Объявляет — uint MajorIndex = floor(Index / ValsPerEntry);
82 Объявляет — uint Val = Array[MajorIndex];
84 Объявляет — uint MinorIndex = Index % ValsPerEntry;
85 Возвращает BitFieldExtractU32(Val, Stride*8, Stride*8*MinorIndex)
```

<a id="sym-220637"></a>

## UnpackInt_32bit

Plugins/Experimental/ChaosFlesh/Shaders/Private/DIFleshDeformer.ush, строка 88 · function

```
int UnpackInt_32bit(const Buffer<uint> Array,const uint Index,const uint ArraySize)
```

AST · строки 88–91

```
90 Возвращает Index >= ArraySize ? -1 : int(Array[Index])
```

<a id="sym-220638"></a>

## UnpackInt_16bit

Plugins/Experimental/ChaosFlesh/Shaders/Private/DIFleshDeformer.ush, строка 93 · function

```
int UnpackInt_16bit(const Buffer<uint> Array,const uint Index,const uint ArraySize)
```

AST · строки 93–99

```
96 Объявляет — uint BaseIndex = floor(Index / 2);
97 Объявляет — uint SubIndex = Index % 2;
98 Возвращает BaseIndex >= ArraySize ? -1 : int((Array[BaseIndex] >> (SubIndex * 16)) & 0xFFFF)
```

<a id="sym-220639"></a>

## UnpackInt_8bit

Plugins/Experimental/ChaosFlesh/Shaders/Private/DIFleshDeformer.ush, строка 101 · function

```
int UnpackInt_8bit(const Buffer<uint> Array,const uint Index,const uint ArraySize)
```

AST · строки 101–107

```
104 Объявляет — uint BaseIndex = floor(Index / 4);
105 Объявляет — uint SubIndex = Index % 4;
106 Возвращает BaseIndex >= ArraySize ? -1 : int((Array[BaseIndex] >> (SubIndex * 8)) & 0xFF)
```

<a id="sym-220640"></a>

## GetTangentBasis

Plugins/Experimental/ChaosFlesh/Shaders/Private/DIFleshDeformer.ush, строка 227 · function

```
float3x3 GetTangentBasis(float3 TangentZ)
```

AST · строки 227–237

```
229 Объявляет — const float Sign = TangentZ.z >= 0 ? 1 : -1;
230 Объявляет — const float a = -rcp( Sign + TangentZ.z );
231 Объявляет — const float b = TangentZ.x * TangentZ.y * a;
233 Объявляет — float3 TangentX = { 1 + Sign * a * Pow2( TangentZ.x ), Sign * b, -Sign * TangentZ.x };
234 Объявляет — float3 TangentY = { b, Sign + a * Pow2( TangentZ.y ), -TangentZ.y };
236 Возвращает float3x3( TangentX, TangentY, TangentZ )
```

<a id="sym-220641"></a>

## SafeNormalize

Plugins/Experimental/ChaosFlesh/Shaders/Private/DIFleshDeformer.ush, строка 239 · function

```
float3 SafeNormalize(float3 Vec)
```

AST · строки 239–247

```
241 Объявляет — float L = length(Vec);
242 Если (L > 1.0e-6)
244   Возвращает Vec / L
246 Возвращает float3(1,0,0)
```

<a id="sym-220642"></a>

## GetOrthogonalBasisVectors

Plugins/Experimental/ChaosFlesh/Shaders/Private/DIFleshDeformer.ush, строка 249 · function

```
float3x3 GetOrthogonalBasisVectors(float3 PtA,float3 PtB,float3 PtC)
```

AST · строки 249–265

```
251 Объявляет — float3 EdgeBA = PtB - PtA;
252 Объявляет — float3 EdgeCA = PtC - PtA;
253 Объявляет — float3 OrthoNorm = SafeNormalize(cross(EdgeBA, EdgeCA));
254 Возвращает GetTangentBasis(OrthoNorm)
```

<a id="sym-220643"></a>

## GetRestOrthogonalBasisVectors

Plugins/Experimental/ChaosFlesh/Shaders/Private/DIFleshDeformer.ush, строка 268 · function

```
float3x3 GetRestOrthogonalBasisVectors(int4 Tet)
```

AST · строки 268–274

```
270 Объявляет — float3 PtA = ReadRestTetVertex_{DataInterfaceName}(Tet[0]);
271 Объявляет — float3 PtB = ReadRestTetVertex_{DataInterfaceName}(Tet[1]);
272 Объявляет — float3 PtC = ReadRestTetVertex_{DataInterfaceName}(Tet[2]);
273 Возвращает GetOrthogonalBasisVectors(PtA, PtB, PtC)
```

<a id="sym-220644"></a>

## GetDynamicOrthogonalBasisVectors

Plugins/Experimental/ChaosFlesh/Shaders/Private/DIFleshDeformer.ush, строка 276 · function

```
float3x3 GetDynamicOrthogonalBasisVectors(int4 Tet)
```

AST · строки 276–282

```
278 Объявляет — float3 PtA = ReadTetVertex_{DataInterfaceName}(Tet[0]);
279 Объявляет — float3 PtB = ReadTetVertex_{DataInterfaceName}(Tet[1]);
280 Объявляет — float3 PtC = ReadTetVertex_{DataInterfaceName}(Tet[2]);
281 Возвращает GetOrthogonalBasisVectors(PtA, PtB, PtC)
```

<a id="sym-220645"></a>

## GetRotatedOffsetVector

Plugins/Experimental/ChaosFlesh/Shaders/Private/DIFleshDeformer.ush, строка 284 · function

```
float3 GetRotatedOffsetVector(uint VertexIndex,int4 Tet)
```

AST · строки 284–297

```
286 Объявляет — float3 Offset = { 0, 0, 0 };
287 Ветка препроцессора — #if ENABLE_DEFORMER_FLESH
288   Записывает в Offset значение ReadOffset_{DataInterfaceName}(VertexIndex)
289   Если (Offset[0] != 0 && Offset[1] != 0 && Offset[2] != 0)
291     Объявляет — float3x3 RestRotInv = transpose(GetRestOrthogonalBasisVectors(Tet));
292     Объявляет — float3x3 CurrRot = GetDynamicOrthogonalBasisVectors(Tet);
293     Записывает в Offset значение mul(Offset, mul(RestRotInv, CurrRot))
296 Возвращает Offset
```

<a id="sym-220646"></a>

## DEFINE_LOG_CATEGORY

Plugins/Experimental/ChaosFlesh/Source/ChaosFlesh/Private/ChaosFlesh/ChaosFlesh.cpp, строка 5 · prototype

```
DEFINE_LOG_CATEGORY(LogChaosFlesh)
```

[Одноимённые определения макроса](macros.md#macro-422)

<a id="sym-220647"></a>

## Chaos::FFleshCollectionFacade::FFleshCollectionFacade

Plugins/Experimental/ChaosFlesh/Source/ChaosFlesh/Private/ChaosFlesh/ChaosFleshCollectionFacade.cpp, строка 15 · function

```
Chaos::FFleshCollectionFacade::FFleshCollectionFacade(FFleshCollection & InCollection)
```

AST · строки 15–32

```
16 Инициализирует — : ConstCollection(InCollection) , Collection(&InCollection) , BoneName(InCollection, "BoneName", FTransformCollection::TransformGroup) , Transform(InCollection, FTransformCollection::TransformAttribute, FTransformCollection::TransformGroup) , TransformToGeometryIndex(InCollection, "TransformToGeometryIndex", FTransformCollection::TransformGroup) , Parent(InCollection, FTransformCollection::ParentAttribute, FTransformCollection::TransformGroup) , Child(InCollection, FTransformCollection::ChildrenAttribute, FTransformCollection::TransformGroup) , BoneMap(InCollection, FName("BoneMap"), FName("Vertices")) , Vertex(InCollection, FName("Vertex"), FName("Vertices")) , Indices(InCollection, FName("Indices"), FName("Faces")) , Tetrahedron(InCollection, FTetrahedralCollection::TetrahedronAttribute, FTetrahedralCollection::TetrahedralGroup) , GeometryToTransformIndex(InCollection, "TransformIndex", FGeometryCollection::GeometryGroup) , VertexStart(InCollection, "VertexStart", FGeometryCollection::GeometryGroup) , VertexCount(InCollection, "VertexCount", FGeometryCollection::GeometryGroup) , FaceStart(InCollection, "FaceStart", FGeometryCollection::GeometryGroup) , FaceCount(InCollection, "FaceCount", FGeometryCollection::GeometryGroup)
32 Пустое тело функции.
```

<a id="sym-220648"></a>

## Chaos::FFleshCollectionFacade::FFleshCollectionFacade

Plugins/Experimental/ChaosFlesh/Source/ChaosFlesh/Private/ChaosFlesh/ChaosFleshCollectionFacade.cpp, строка 34 · function

```
Chaos::FFleshCollectionFacade::FFleshCollectionFacade(const FFleshCollection & InCollection)
```

AST · строки 34–51

```
35 Инициализирует — : ConstCollection(InCollection) , Collection(nullptr) , BoneName(InCollection, "BoneName", FTransformCollection::TransformGroup) , Transform(InCollection, FTransformCollection::TransformAttribute, FTransformCollection::TransformGroup) , TransformToGeometryIndex(InCollection, "TransformToGeometryIndex", FTransformCollection::TransformGroup) , Parent(InCollection, FTransformCollection::ParentAttribute, FTransformCollection::TransformGroup) , Child(InCollection, FTransformCollection::ChildrenAttribute, FTransformCollection::TransformGroup) , BoneMap(InCollection, FName("BoneMap"), FName("Vertices")) , Vertex(InCollection, FName("Vertex"), FName("Vertices")) , Indices(InCollection, FName("Indices"), FName("Faces")) , Tetrahedron(InCollection, FTetrahedralCollection::TetrahedronAttribute, FTetrahedralCollection::TetrahedralGroup) , GeometryToTransformIndex(InCollection, "TransformIndex", FGeometryCollection::GeometryGroup) , VertexStart(InCollection, "VertexStart", FGeometryCollection::GeometryGroup) , VertexCount(InCollection, "VertexCount", FGeometryCollection::GeometryGroup) , FaceStart(InCollection, "FaceStart", FGeometryCollection::GeometryGroup) , FaceCount(InCollection, "FaceCount", FGeometryCollection::GeometryGroup)
51 Пустое тело функции.
```

<a id="sym-220649"></a>

## Chaos::FFleshCollectionFacade::IsValid

Plugins/Experimental/ChaosFlesh/Source/ChaosFlesh/Private/ChaosFlesh/ChaosFleshCollectionFacade.cpp, строка 53 · function

```
bool Chaos::FFleshCollectionFacade::IsValid() const
```

AST · строки 53–58

```
54 Возвращает BoneName.IsValid() && Transform.IsValid() && TransformToGeometryIndex.IsValid() && Parent.IsValid() && Child.IsValid() && BoneMap.IsValid() && Vertex.IsValid() && Indices.IsValid() && Tetrahedron.IsValid() && GeometryToTransformIndex.IsValid() && VertexStart.IsValid() && VertexCount.IsValid() && FaceStart.IsValid() && FaceCount.IsValid()
```

<a id="sym-220650"></a>

## Chaos::FFleshCollectionFacade::IsTetrahedronValid

Plugins/Experimental/ChaosFlesh/Source/ChaosFlesh/Private/ChaosFlesh/ChaosFleshCollectionFacade.cpp, строка 60 · function

```
bool Chaos::FFleshCollectionFacade::IsTetrahedronValid() const
```

AST · строки 60–62

```
61 Возвращает Vertex.IsValid() && Tetrahedron.IsValid()
```

<a id="sym-220651"></a>

## Chaos::FFleshCollectionFacade::IsHierarchyValid

Plugins/Experimental/ChaosFlesh/Source/ChaosFlesh/Private/ChaosFlesh/ChaosFleshCollectionFacade.cpp, строка 64 · function

```
bool Chaos::FFleshCollectionFacade::IsHierarchyValid() const
```

AST · строки 64–66

```
65 Возвращает BoneName.IsValid() && Transform.IsValid() && Parent.IsValid() && Child.IsValid()
```

<a id="sym-220652"></a>

## Chaos::FFleshCollectionFacade::IsGeometryValid

Plugins/Experimental/ChaosFlesh/Source/ChaosFlesh/Private/ChaosFlesh/ChaosFleshCollectionFacade.cpp, строка 68 · function

```
bool Chaos::FFleshCollectionFacade::IsGeometryValid() const
```

AST · строки 68–72

```
69 Возвращает TransformToGeometryIndex.IsValid() && GeometryToTransformIndex.IsValid() && VertexStart.IsValid() && VertexCount.IsValid() && FaceStart.IsValid() && FaceCount.IsValid()
```

<a id="sym-220653"></a>

## Chaos::FFleshCollectionFacade::NumGeometry

Plugins/Experimental/ChaosFlesh/Source/ChaosFlesh/Private/ChaosFlesh/ChaosFleshCollectionFacade.cpp, строка 74 · function

```
int Chaos::FFleshCollectionFacade::NumGeometry() const
```

AST · строки 74–80

```
75 Если (VertexStart.IsValid())
77   Возвращает VertexStart.Num()
79 Возвращает 0
```

<a id="sym-220654"></a>

## Chaos::FFleshCollectionFacade::NumVertices

Plugins/Experimental/ChaosFlesh/Source/ChaosFlesh/Private/ChaosFlesh/ChaosFleshCollectionFacade.cpp, строка 82 · function

```
int Chaos::FFleshCollectionFacade::NumVertices() const
```

AST · строки 82–88

```
83 Если (Vertex.IsValid())
85   Возвращает Vertex.Num()
87 Возвращает 0
```

<a id="sym-220655"></a>

## Chaos::FFleshCollectionFacade::NumFaces

Plugins/Experimental/ChaosFlesh/Source/ChaosFlesh/Private/ChaosFlesh/ChaosFleshCollectionFacade.cpp, строка 90 · function

```
int Chaos::FFleshCollectionFacade::NumFaces() const
```

AST · строки 90–96

```
91 Если (Indices.IsValid())
93   Возвращает Indices.Num()
95 Возвращает 0
```

<a id="sym-220656"></a>

## Chaos::FFleshCollectionFacade::AppendGeometry

Plugins/Experimental/ChaosFlesh/Source/ChaosFlesh/Private/ChaosFlesh/ChaosFleshCollectionFacade.cpp, строка 98 · function

```
int Chaos::FFleshCollectionFacade::AppendGeometry(const FFleshCollection & NewGeomerty)
```

AST · строки 98–103

```
100 Объявляет — int32 GeomIndex = NumGeometry();
101 Вызывает Collection->AppendGeometry(NewGeomerty)
102 Возвращает GeomIndex
```

<a id="sym-220657"></a>

## Chaos::FFleshCollectionFacade::GlobalMatrices

Plugins/Experimental/ChaosFlesh/Source/ChaosFlesh/Private/ChaosFlesh/ChaosFleshCollectionFacade.cpp, строка 105 · function

```
void Chaos::FFleshCollectionFacade::GlobalMatrices(TArray<FTransform> & OutComponentTransform)
```

AST · строки 105–111

```
107 Если (Transform.IsValid() && Parent.IsValid())
109   Вызывает GeometryCollectionAlgo::GlobalMatrices(Transform.Get(), Parent.Get(), OutComponentTransform)
```

<a id="sym-220658"></a>

## Chaos::FFleshCollectionFacade::GlobalMatrix3f

Plugins/Experimental/ChaosFlesh/Source/ChaosFlesh/Private/ChaosFlesh/ChaosFleshCollectionFacade.cpp, строка 113 · function

```
FTransform3f Chaos::FFleshCollectionFacade::GlobalMatrix3f(int32 InIndex)
```

AST · строки 113–123

```
115 Если (Transform.IsValid() && Parent.IsValid())
117   Если (0 <= InIndex && InIndex < Transform.Num())
119     Возвращает GeometryCollectionAlgo::GlobalMatrix3f(Transform.Get(), Parent.Get(), InIndex)
122 Возвращает FTransform3f::Identity
```

<a id="sym-220659"></a>

## Chaos::FFleshCollectionFacade::NumTransforms

Plugins/Experimental/ChaosFlesh/Source/ChaosFlesh/Private/ChaosFlesh/ChaosFleshCollectionFacade.cpp, строка 126 · function

```
int Chaos::FFleshCollectionFacade::NumTransforms() const
```

AST · строки 126–132

```
127 Если (Transform.IsValid())
129   Возвращает Transform.Num()
131 Возвращает 0
```

<a id="sym-220660"></a>

## Chaos::FFleshCollectionFacade::ComponentSpaceVertices

Plugins/Experimental/ChaosFlesh/Source/ChaosFlesh/Private/ChaosFlesh/ChaosFleshCollectionFacade.cpp, строка 134 · function

```
void Chaos::FFleshCollectionFacade::ComponentSpaceVertices(TArray<FVector3f> & OutComponentSpaceVertices) const
```

AST · строки 134–137

```
136 Вызывает ComponentSpaceVertices(OutComponentSpaceVertices, 0, Vertex.Num())
```

<a id="sym-220661"></a>

## Chaos::FFleshCollectionFacade::ComponentSpaceVertices

Plugins/Experimental/ChaosFlesh/Source/ChaosFlesh/Private/ChaosFlesh/ChaosFleshCollectionFacade.cpp, строка 139 · function

```
void Chaos::FFleshCollectionFacade::ComponentSpaceVertices(TArray<FVector3f> & OutComponentSpaceVertices,int32 Start,int32 Count) const
```

AST · строки 139–160

```
141 Если (IsHierarchyValid() && Vertex.IsValid())
143   Объявляет — TArray<FTransform3f> ComponentTransform;
144   Вызывает GeometryCollectionAlgo::GlobalMatrices(Transform.Get(), Parent.Get(), ComponentTransform)
146   Вызывает OutComponentSpaceVertices.SetNumUninitialized(Count)
147   Цикл — for (int i = 0; i < Count; i++)
149     Объявляет — int j = i + Start;
150     Если (0 < BoneMap[i] && BoneMap[i] < ComponentTransform.Num())
152       Записывает в OutComponentSpaceVertices[i] значение ComponentTransform[BoneMap[j]].TransformPosition(Vertex[j])
154     Иначе
156       Записывает в OutComponentSpaceVertices[i] значение Vertex[j]
```

<a id="sym-220662"></a>

## FChaosFleshModule::StartupModule

Plugins/Experimental/ChaosFlesh/Source/ChaosFlesh/Private/ChaosFlesh/ChaosFleshModule.cpp, строка 12 · function

```
void FChaosFleshModule::StartupModule()
```

Передаёт управление check с аргументами GConfig. Сам вызов записан как отдельная инструкция.

AST · строки 12–15

```
14 Вызывает check(GConfig)
```

<a id="sym-220663"></a>

## FChaosFleshModule::ShutdownModule

Plugins/Experimental/ChaosFlesh/Source/ChaosFlesh/Private/ChaosFlesh/ChaosFleshModule.cpp, строка 17 · function

```
void FChaosFleshModule::ShutdownModule()
```

AST · строки 17–19

```
18 Пустое тело функции.
```

<a id="sym-220664"></a>

## IMPLEMENT_MODULE

Plugins/Experimental/ChaosFlesh/Source/ChaosFlesh/Private/ChaosFlesh/ChaosFleshModule.cpp, строка 25 · prototype

```
IMPLEMENT_MODULE(FChaosFleshModule,ChaosFlesh)
```

[Одноимённые определения макроса](macros.md#macro-656)

<a id="sym-220665"></a>

## DEFINE_LOG_CATEGORY_STATIC

Plugins/Experimental/ChaosFlesh/Source/ChaosFlesh/Private/ChaosFlesh/FleshCollection.cpp, строка 12 · prototype

```
DEFINE_LOG_CATEGORY_STATIC(FFleshCollectionLogging,Log,All)
```

[Одноимённые определения макроса](macros.md#macro-424)

<a id="sym-220666"></a>

## FFleshCollection::FFleshCollection

Plugins/Experimental/ChaosFlesh/Source/ChaosFlesh/Private/ChaosFlesh/FleshCollection.cpp, строка 18 · function

```
FFleshCollection::FFleshCollection()
```

AST · строки 18–22

```
19 Инициализирует — : FTetrahedralCollection()
21 Вызывает Construct()
```

<a id="sym-220667"></a>

## FFleshCollection::Construct

Plugins/Experimental/ChaosFlesh/Source/ChaosFlesh/Private/ChaosFlesh/FleshCollection.cpp, строка 25 · function

```
void FFleshCollection::Construct()
```

AST · строки 25–39

```
27 Объявляет — FName SelectionGroup1 = FName(GeometryCollection::Facades::FSelectionFacade::BoundGroup.ToString() + "_" + FGeometryCollection::VerticesGroup.ToString());
29 Объявляет — FManagedArrayCollection::FConstructionParameters TransformGroupDependency(FGeometryCollection::TransformGroup);
30 Объявляет — FManagedArrayCollection::FConstructionParameters VertexGroupDependency(FGeometryCollection::VerticesGroup);
31 Объявляет — FManagedArrayCollection::FConstructionParameters BindingGroupDependency(SelectionGroup1);
34 Вызывает AddExternalAttribute<float>(FFleshCollection::MassAttribute, FFleshCollection::VerticesGroup, Mass)
35 Перебор — for (float& m : Mass)
35   Записывает в m значение (float)1
38 Вызывает GeometryCollection::Facades::FKinematicBindingFacade(*this).DefineSchema()
```

<a id="sym-220668"></a>

## FFleshCollection::NewFleshCollection

Plugins/Experimental/ChaosFlesh/Source/ChaosFlesh/Private/ChaosFlesh/FleshCollection.cpp, строка 42 · function

```
FFleshCollection * FFleshCollection::NewFleshCollection(const TArray<FVector> & Vertices,const TArray<FIntVector3> & SurfaceElements,const TArray<FIntVector4> & Elements,bool bReverseVertexOrder)
```

AST · строки 42–48

```
45 Объявляет — FFleshCollection* Collection = new FFleshCollection();
46 Вызывает FFleshCollection::Init(Collection, Vertices,SurfaceElements, Elements, bReverseVertexOrder)
47 Возвращает Collection
```

<a id="sym-220669"></a>

## FFleshCollection::NewFleshCollection

Plugins/Experimental/ChaosFlesh/Source/ChaosFlesh/Private/ChaosFlesh/FleshCollection.cpp, строка 50 · function

```
FFleshCollection * FFleshCollection::NewFleshCollection(const TArray<FVector> & Vertices,const TArray<FIntVector4> & Elements,const bool bReverseVertexOrder,const bool KeepInteriorFaces,const bool InvertFaces)
```

AST · строки 50–58

```
52 Объявляет — TArray<FIntVector3> SurfaceElements;
53 Вызывает ChaosFlesh::GetSurfaceElements(Elements, SurfaceElements, KeepInteriorFaces, InvertFaces)
55 Объявляет — FFleshCollection* Collection = new FFleshCollection();
56 Вызывает FFleshCollection::Init(Collection, Vertices, SurfaceElements, Elements, bReverseVertexOrder)
57 Возвращает Collection
```

<a id="sym-220670"></a>

## FFleshCollection::NewFleshCollection

Plugins/Experimental/ChaosFlesh/Source/ChaosFlesh/Private/ChaosFlesh/FleshCollection.cpp, строка 60 · function

```
FFleshCollection * FFleshCollection::NewFleshCollection(const FTetrahedralCollection & Base)
```

AST · строки 60–66

```
62 Объявляет — FFleshCollection* Collection = new FFleshCollection();
63 Вызывает Collection->CopyMatchingAttributesFrom(Base)
64 Перебор — for (float& m : Collection->Mass)
64   Записывает в m значение 1
65 Возвращает Collection
```

<a id="sym-220671"></a>

## FFleshCollection::Init

Plugins/Experimental/ChaosFlesh/Source/ChaosFlesh/Private/ChaosFlesh/FleshCollection.cpp, строка 68 · function

```
void FFleshCollection::Init(FFleshCollection * Collection,const TArray<FVector> & Vertices,const TArray<FIntVector3> & SurfaceElements,const TArray<FIntVector4> & Elements,bool bReverseVertexOrder)
```

AST · строки 68–75

```
70 Если (Collection)
72   Вызывает FTetrahedralCollection::Init(Collection, Vertices, SurfaceElements, Elements, bReverseVertexOrder)
73   Перебор — for (float& m : Collection->Mass)
73     Записывает в m значение 1
```

<a id="sym-220672"></a>

## ChaosFlesh::GetTetFaces

Plugins/Experimental/ChaosFlesh/Source/ChaosFlesh/Private/ChaosFlesh/FleshCollectionUtility.cpp, строка 18 · function

```
void ChaosFlesh::GetTetFaces(const FIntVector4 & Tet,FIntVector3 & Face1,FIntVector3 & Face2,FIntVector3 & Face3,FIntVector3 & Face4,const bool invert)
```

AST · строки 18–44

```
26 Объявляет — const int32 i = Tet[0];
27 Объявляет — const int32 j = Tet[1];
28 Объявляет — const int32 k = Tet[2];
29 Объявляет — const int32 l = Tet[3];
30 Если (invert)
32   Записывает в Face1 значение { i, k, j }
33   Записывает в Face2 значение { i, j, l }
34   Записывает в Face3 значение { i, l, k }
35   Записывает в Face4 значение { j, k, l }
37 Иначе
39   Записывает в Face1 значение { i, j, k }
40   Записывает в Face2 значение { i, l, j }
41   Записывает в Face3 значение { i, k, l }
42   Записывает в Face4 значение { j, l, k }
```

<a id="sym-220673"></a>

## ChaosFlesh::GetOrdered

Plugins/Experimental/ChaosFlesh/Source/ChaosFlesh/Private/ChaosFlesh/FleshCollectionUtility.cpp, строка 46 · function

```
FIntVector3 ChaosFlesh::GetOrdered(const FIntVector3 & V)
```

AST · строки 46–51

```
48 Объявляет — TArray<int32, TInlineAllocator<3>> VA = { V[0], V[1], V[2] };
49 Вызывает VA.Sort()
50 Возвращает FIntVector3(VA[0], VA[1], VA[2])
```

<a id="sym-220674"></a>

## ChaosFlesh::GetOrdered

Plugins/Experimental/ChaosFlesh/Source/ChaosFlesh/Private/ChaosFlesh/FleshCollectionUtility.cpp, строка 52 · function

```
FIntVector4 ChaosFlesh::GetOrdered(const FIntVector4 & V)
```

AST · строки 52–57

```
54 Объявляет — TArray<int32, TInlineAllocator<4>> VA = { V[0], V[1], V[2], V[3]};
55 Вызывает VA.Sort()
56 Возвращает FIntVector4(VA[0], VA[1], VA[2], VA[3])
```

<a id="sym-220675"></a>

## ChaosFlesh::GetSurfaceElements

Plugins/Experimental/ChaosFlesh/Source/ChaosFlesh/Private/ChaosFlesh/FleshCollectionUtility.cpp, строка 59 · function

```
void ChaosFlesh::GetSurfaceElements(const TArray<FIntVector4> & Tets,TArray<FIntVector3> & SurfaceElements,const bool KeepInteriorFaces,const bool InvertFaces)
```

AST · строки 59–154

```
65 Объявляет — FIntVector3 Faces[4];
67 Если (KeepInteriorFaces)
69   Вызывает SurfaceElements.Reserve(Tets.Num() * 4)
70   Перебор — for (const FIntVector4& Tet : Tets)
72     Вызывает GetTetFaces(Tet, Faces[0], Faces[1], Faces[2], Faces[3], InvertFaces)
73     Цикл — for (int i = 0; i < 4; i++)
74       Вызывает SurfaceElements.Add(Faces[i])
77 Иначе
79   Операция — typedef TMap<int32, TPair<uint8, FIntVector3>> ZToCount;
80   Операция — typedef TMap<int32, ZToCount> YToZ;
81   Операция — typedef TMap<int32, YToZ> XToY;
82   Объявляет — XToY CoordToCount;
84   Объявляет — int32 Idx = -1;
85   Объявляет — int32 Count = 0;
86   Перебор — for (const FIntVector4& Tet : Tets)
88     Операция — ++Idx
89     Если (!(Tet[0] != Tet[1] && Tet[0] != Tet[2] && Tet[0] != Tet[3] && Tet[1] != Tet[2] && Tet[1] != Tet[3] && Tet[2] != Tet[3]))
96       Вызывает UE_LOGF(LogChaosFlesh, Display, "Skipping degenerate tet %d of %d.", Idx, Tets.Num())
97       Переходит к следующей итерации — continue;
100     Вызывает GetTetFaces(Tet, Faces[0], Faces[1], Faces[2], Faces[3], InvertFaces)
101     Цикл — for (int i = 0; i < 4; i++)
103       Объявляет — const FIntVector3 OFace = GetOrdered(Faces[i]);
104       Вызывает check(OFace[0] <= OFace[1] && OFace[1] <= OFace[2])
105       Объявляет — const int32 OA = OFace[0];
106       Объявляет — const int32 OB = OFace[1];
107       Объявляет — const int32 OC = OFace[2];
109       Объявляет — auto& zc = CoordToCount.FindOrAdd(OFace[0]).FindOrAdd(OFace[1]);
110       Объявляет — auto zcIt = zc.Find(OFace[2]);
111       Если (zcIt == nullptr)
113         Вызывает zc.Add(OFace[2], TPair<uint8,FIntVector3>((uint8)1,Faces[i]) )
115         Операция — Count++
117       Иначе
119         Операция — zcIt->Key++
123         Операция — Count--
128   Объявляет — size_t nonManifold = 0;
129   Вызывает SurfaceElements.Reserve(Count)
130   Перебор — for(auto &xyIt : CoordToCount)
132     Объявляет — const YToZ& yz = xyIt.Value;
133     Перебор — for(auto &yzIt : yz)
135       Объявляет — const ZToCount& zc = yzIt.Value;
136       Перебор — for(auto &zcIt : zc)
138         Объявляет — const uint8 FaceCount = zcIt.Value.Key;
139         Если (FaceCount == 1)
141           Вызывает SurfaceElements.Add(zcIt.Value.Value)
143         Иначе
143           Если (FaceCount > 2)
146             Операция — nonManifold++
151   Если (nonManifold)
152     Вызывает UE_LOGF(LogChaosFlesh, Display, "WARNING: Encountered %zu non-manifold tetrahedral mesh faces.", nonManifold)
```

<a id="sym-220676"></a>

## ChaosFlesh::CompactSurfaceVertices

Plugins/Experimental/ChaosFlesh/Source/ChaosFlesh/Private/ChaosFlesh/FleshCollectionUtility.cpp, строка 156 · function

```
TArray<int32> ChaosFlesh::CompactSurfaceVertices(const TArray<FVector3f> & Vertices,const TArray<FIntVector3> & SurfaceElements,TArray<FVector3f> & OutVertices,TArray<FIntVector3> & OutSurfaceElements)
```

AST · строки 156–187

```
158 Объявляет — TArray<int32> OldToNewVertexMap;
159 Вызывает OldToNewVertexMap.Init(INDEX_NONE, Vertices.Num())
160 Объявляет — TArray<int32> NewToOldVertexMap;
161 Вызывает OutVertices.Reset()
162 Вызывает OutSurfaceElements.Reset()
163 Цикл — for (int32 ElementIdx = 0; ElementIdx < SurfaceElements.Num(); ++ElementIdx)
165   Объявляет — const FIntVector3& Element = SurfaceElements[ElementIdx];
166   Если (!Vertices.IsValidIndex(Element[0]) || !Vertices.IsValidIndex(Element[1]) || !Vertices.IsValidIndex(Element[2]))
170     Переходит к следующей итерации — continue;
172   Цикл — for (int32 Corner = 0; Corner < 3; ++Corner)
174     Объявляет — const int32 VertexIdx = Element[Corner];
175     Если (OldToNewVertexMap[VertexIdx] < 0)
177       Записывает в OldToNewVertexMap[VertexIdx] значение OutVertices.Add(Vertices[VertexIdx])
178       Вызывает NewToOldVertexMap.Add(VertexIdx)
181   Вызывает OutSurfaceElements.Add(FIntVector3( OldToNewVertexMap[Element[0]], OldToNewVertexMap[Element[1]], OldToNewVertexMap[Element[2]]))
186 Возвращает NewToOldVertexMap
```

<a id="sym-220677"></a>

## DEFINE_LOG_CATEGORY_STATIC

Plugins/Experimental/ChaosFlesh/Source/ChaosFlesh/Private/ChaosFlesh/TetrahedralCollection.cpp, строка 7 · prototype

```
DEFINE_LOG_CATEGORY_STATIC(FTetrahedralCollectionLogging,Log,All)
```

[Одноимённые определения макроса](macros.md#macro-424)

<a id="sym-220678"></a>

## FTetrahedralCollection::FTetrahedralCollection

Plugins/Experimental/ChaosFlesh/Source/ChaosFlesh/Private/ChaosFlesh/TetrahedralCollection.cpp, строка 21 · function

```
FTetrahedralCollection::FTetrahedralCollection()
```

AST · строки 21–25

```
22 Инициализирует — : Super::FGeometryCollection({ FLinearColor(0.6f, 0.6f, 0.6f).ToRGBE() })
24 Вызывает Construct()
```

<a id="sym-220679"></a>

## FTetrahedralCollection::Construct

Plugins/Experimental/ChaosFlesh/Source/ChaosFlesh/Private/ChaosFlesh/TetrahedralCollection.cpp, строка 28 · function

```
void FTetrahedralCollection::Construct()
```

AST · строки 28–45

```
30 Объявляет — FManagedArrayCollection::FConstructionParameters VerticesDependency(FGeometryCollection::VerticesGroup);
31 Объявляет — FManagedArrayCollection::FConstructionParameters TetrahedronDependency(FTetrahedralCollection::TetrahedralGroup);
34 Вызывает AddExternalAttribute<FIntVector4>(FTetrahedralCollection::TetrahedronAttribute, FTetrahedralCollection::TetrahedralGroup, Tetrahedron, VerticesDependency)
37 Вызывает AddExternalAttribute<TArray<int32>>(FTetrahedralCollection::IncidentElementsAttribute, FGeometryCollection::VerticesGroup, IncidentElements)
38 Вызывает AddExternalAttribute<TArray<int32>>(FTetrahedralCollection::IncidentElementsLocalIndexAttribute, FGeometryCollection::VerticesGroup, IncidentElementsLocalIndex)
41 Вызывает AddExternalAttribute<int32>(FTetrahedralCollection::TetrahedronStartAttribute, FGeometryCollection::GeometryGroup, TetrahedronStart, TetrahedronDependency)
42 Вызывает AddExternalAttribute<int32>(FTetrahedralCollection::TetrahedronCountAttribute, FGeometryCollection::GeometryGroup, TetrahedronCount)
43 Вызывает AddExternalAttribute<FString>(FTetrahedralCollection::GuidAttribute, FGeometryCollection::GeometryGroup, Guid)
44 Перебор — for (FString& g : Guid)
44   Записывает в g значение FGuid::NewGuid().ToString()
```

<a id="sym-220680"></a>

## FTetrahedralCollection::SetDefaults

Plugins/Experimental/ChaosFlesh/Source/ChaosFlesh/Private/ChaosFlesh/TetrahedralCollection.cpp, строка 48 · function

```
void FTetrahedralCollection::SetDefaults(FName Group,uint32 StartSize,uint32 NumElements)
```

AST · строки 48–59

```
50 Вызывает Super::SetDefaults(Group, StartSize, NumElements)
52 Если (Group == FTetrahedralCollection::TetrahedralGroup)
54   Цикл — for (uint32 Idx = StartSize; Idx < StartSize + NumElements; ++Idx)
56     Записывает в Tetrahedron[Idx] значение FIntVector4(INDEX_NONE)
```

<a id="sym-220681"></a>

## FTetrahedralCollection::NewTetrahedralCollection

Plugins/Experimental/ChaosFlesh/Source/ChaosFlesh/Private/ChaosFlesh/TetrahedralCollection.cpp, строка 61 · function

```
FTetrahedralCollection * FTetrahedralCollection::NewTetrahedralCollection(const TArray<FVector> & Vertices,const TArray<FIntVector3> & SurfaceElements,const TArray<FIntVector4> & Elements,bool bReverseVertexOrder)
```

AST · строки 61–71

```
67 Объявляет — FTetrahedralCollection* Collection = new FTetrahedralCollection();
68 Вызывает FTetrahedralCollection::Init(Collection, Vertices, SurfaceElements, Elements, bReverseVertexOrder)
69 Перебор — for (FString& g : Collection->Guid)
69   Записывает в g значение FGuid::NewGuid().ToString()
70 Возвращает Collection
```

<a id="sym-220682"></a>

## FTetrahedralCollection::Init

Plugins/Experimental/ChaosFlesh/Source/ChaosFlesh/Private/ChaosFlesh/TetrahedralCollection.cpp, строка 72 · function

```
void FTetrahedralCollection::Init(FTetrahedralCollection * Collection,const TArray<FVector> & Vertices,const TArray<FIntVector3> & SurfaceElements,const TArray<FIntVector4> & Elements,bool bReverseVertexOrder)
```

AST · строки 72–114

```
79 Если (Collection)
81   Объявляет — TArray<float> RawVertexArray;
82   Вызывает RawVertexArray.SetNum(Vertices.Num()*3)
83   Цикл — for(int i=0;i<Vertices.Num();i++)
85     Записывает в RawVertexArray[3 * i + 0] значение Vertices[i].X
86     Записывает в RawVertexArray[3 * i + 1] значение Vertices[i].Y
87     Записывает в RawVertexArray[3 * i + 2] значение Vertices[i].Z
89   Объявляет — TArray<int32> RawIndicesArray;
90   Вызывает RawIndicesArray.SetNum(SurfaceElements.Num()*3)
91   Цикл — for (int i = 0; i < SurfaceElements.Num(); i++)
93     Записывает в RawIndicesArray[3 * i + 0] значение SurfaceElements[i].X
94     Записывает в RawIndicesArray[3 * i + 1] значение SurfaceElements[i].Y
95     Записывает в RawIndicesArray[3 * i + 2] значение SurfaceElements[i].Z
98   Вызывает Super::Init(Collection, RawVertexArray, RawIndicesArray, bReverseVertexOrder)
100   Если (Collection->NumElements(FTetrahedralCollection::GeometryGroup))
102     Записывает в Collection->TetrahedronStart[0] значение Collection->Tetrahedron.Num()
103     Записывает в Collection->TetrahedronCount[0] значение Elements.Num()
104     Вызывает Collection->AddElements(Elements.Num(), FTetrahedralCollection::TetrahedralGroup)
105     Цикл — for (int i = 0; i < Elements.Num(); i++)
107       Записывает в Collection->Tetrahedron[i] значение Elements[i]
112   Вызывает Collection->InitIncidentElements()
```

<a id="sym-220683"></a>

## FTetrahedralCollection::UpdateBoundingBox

Plugins/Experimental/ChaosFlesh/Source/ChaosFlesh/Private/ChaosFlesh/TetrahedralCollection.cpp, строка 116 · function

```
void FTetrahedralCollection::UpdateBoundingBox()
```

AST · строки 116–140

```
118 Если (BoundingBox.Num())
121   Цикл — for (int32 Idx = 0; Idx < BoundingBox.Num(); ++Idx)
123     Вызывает BoundingBox[Idx].Init()
127   Цикл — for (int32 Idx = 0; Idx < Vertex.Num(); ++Idx)
129     Объявляет — const int32 TransformIndexValue = BoneMap[Idx];
130     Если (TransformIndexValue != INDEX_NONE)
132       Объявляет — const int32 GeometryIndex = TransformToGeometryIndex[TransformIndexValue];
133       Если (GeometryIndex != INDEX_NONE)
135         Обновляет BoundingBox[GeometryIndex] операцией += с FVector(Vertex[Idx])
```

<a id="sym-220684"></a>

## FTetrahedralCollection::Append

Plugins/Experimental/ChaosFlesh/Source/ChaosFlesh/Private/ChaosFlesh/TetrahedralCollection.cpp, строка 142 · function

```
void FTetrahedralCollection::Append(const FManagedArrayCollection & InCollection)
```

AST · строки 142–158

```
144 Вызывает Super::Append(InCollection)
146 Объявляет — const int32 Offset = InCollection.NumElements(TetrahedralGroup);
147 Объявляет — const int32 OtherSize = InCollection.NumElements(VerticesGroup);
148 Объявляет — const int32 Size = NumElements(VerticesGroup);
150 Цикл — for (int32 Idx = OtherSize; Idx < Size; Idx++)
152   Перебор — for (int32& TetIdx: IncidentElements[Idx])
155     Обновляет TetIdx операцией += с Offset
```

<a id="sym-220685"></a>

## FTetrahedralCollection::AppendCollection

Plugins/Experimental/ChaosFlesh/Source/ChaosFlesh/Private/ChaosFlesh/TetrahedralCollection.cpp, строка 160 · function

```
void FTetrahedralCollection::AppendCollection(const FTetrahedralCollection & InCollection)
```

Передаёт управление Append с аргументами InCollection. Сам вызов записан как отдельная инструкция.

AST · строки 160–163

```
162 Вызывает Append(InCollection)
```

<a id="sym-220686"></a>

## FTetrahedralCollection::AppendGeometry

Plugins/Experimental/ChaosFlesh/Source/ChaosFlesh/Private/ChaosFlesh/TetrahedralCollection.cpp, строка 165 · function

```
int32 FTetrahedralCollection::AppendGeometry(const FTetrahedralCollection & Other,int32 MaterialIDOffset,bool ReindexAllMaterials,const FTransform & TransformRoot)
```

AST · строки 165–227

```
171 Объявляет — const int32 VerticesIndex = NumElements(FGeometryCollection::VerticesGroup);
172 Объявляет — const int32 NumGeometry = NumElements(FGeometryCollection::GeometryGroup);
174 Объявляет — const int32 ID = Super::AppendGeometry( *static_cast<const FGeometryCollection*>(&Other), MaterialIDOffset, ReindexAllMaterials, TransformRoot);
183 Объявляет — int NumTets = NumElements(FTetrahedralCollection::TetrahedralGroup);
184 Объявляет — int NumOtherTets = Other.Tetrahedron.Num();
185 Объявляет — int TetsIndex = AddElements(NumOtherTets, FTetrahedralCollection::TetrahedralGroup);
186 Цикл — for (int32 Idx = 0; Idx < NumOtherTets; Idx++)
188   Записывает в Tetrahedron[TetsIndex + Idx] значение FIntVector4(VerticesIndex, VerticesIndex, VerticesIndex, VerticesIndex) + Other.Tetrahedron[Idx]
193 Вызывает check(TetrahedronStart.Num() == NumGeometry + Other.TetrahedronStart.Num())
194 Цикл — for (int32 Idx = 0; Idx < Other.TetrahedronStart.Num(); Idx++)
196   Записывает в TetrahedronStart[NumGeometry + Idx] значение NumTets + Other.TetrahedronStart[Idx]
197   Записывает в TetrahedronCount[NumGeometry + Idx] значение Other.TetrahedronCount[Idx]
200 Вызывает check(Guid.Num() == NumGeometry + Other.Guid.Num())
201 Цикл — for (int32 Idx = 0; Idx < Other.Guid.Num(); Idx++)
203   Записывает в Guid[NumGeometry + Idx] значение Other.Guid[Idx]
207 Объявляет — int32 NumVertices = VerticesIndex;
208 Объявляет — int32 OtherNumVertices = Other.IncidentElements.Num();
209 Цикл — for (int32 Idx = 0; Idx < OtherNumVertices; Idx++)
211   Объявляет — const TArray<int32>& OtherIncidentElements = Other.IncidentElements[Idx];
212   Объявляет — TArray<int32>& ThisIncidentElements = IncidentElements[VerticesIndex + Idx];
213   Вызывает ThisIncidentElements.SetNumUninitialized(OtherIncidentElements.Num())
214   Цикл — for (int32 i = 0; i < ThisIncidentElements.Num(); i++)
217     Записывает в ThisIncidentElements[i] значение OtherIncidentElements[i] + NumTets
220   Объявляет — const TArray<int32>& OtherIncidentElementsLocalIndex = Other.IncidentElementsLocalIndex[Idx];
221   Объявляет — TArray<int32>& ThisIncidentElementsLocalIndex = IncidentElementsLocalIndex[VerticesIndex + Idx];
223   Записывает в ThisIncidentElementsLocalIndex значение OtherIncidentElementsLocalIndex
226 Возвращает ID
```

<a id="sym-220687"></a>

## FTetrahedralCollection::InitIncidentElements

Plugins/Experimental/ChaosFlesh/Source/ChaosFlesh/Private/ChaosFlesh/TetrahedralCollection.cpp, строка 229 · function

```
void FTetrahedralCollection::InitIncidentElements(const int32 GeometryIndex)
```

AST · строки 229–266

```
231 Объявляет — const TArray<FIntVector4>& Tets = Tetrahedron.GetConstArray();
234 Объявляет — int32 NodeStart = 0;
235 Объявляет — int32 NodeCount = INDEX_NONE;
236 Если (GeometryIndex < 0 || GeometryIndex >= VertexStart.Num())
238   Вызывает IncidentElements.Fill(TArray<int32>())
239   Вызывает IncidentElementsLocalIndex.Fill(TArray<int32>())
241 Иначе
243   Записывает в NodeStart значение VertexStart[GeometryIndex]
244   Записывает в NodeCount значение VertexCount[GeometryIndex]
245   Цикл — for (int32 Idx = NodeStart; Idx < NodeStart + NodeCount; Idx++)
247     Вызывает IncidentElements[Idx].SetNum(0)
248     Вызывает IncidentElementsLocalIndex[Idx].SetNum(0)
253 Цикл — for (int32 TetIdx = 0; TetIdx < Tets.Num(); TetIdx++)
255   Цикл — for (int32 NodeIdx = 0; NodeIdx < 4; NodeIdx++)
257     Объявляет — const int Node = Tets[TetIdx][NodeIdx];
258     Если (NodeCount == INDEX_NONE || (Node >= NodeStart && Node - NodeStart > NodeCount))
261       Вызывает IncidentElements[Node].Add(TetIdx)
262       Вызывает IncidentElementsLocalIndex[Node].Add(NodeIdx)
```

<a id="sym-220688"></a>

## FTetrahedralCollection::ReorderElements

Plugins/Experimental/ChaosFlesh/Source/ChaosFlesh/Private/ChaosFlesh/TetrahedralCollection.cpp, строка 268 · function

```
void FTetrahedralCollection::ReorderElements(FName Group,const TArray<int32> & NewOrder)
```

AST · строки 268–278

```
270 Если (Group == FTetrahedralCollection::TetrahedralGroup)
272   Вызывает ReorderTetrahedralElements(NewOrder)
274 Иначе
276   Вызывает Super::ReorderElements(Group, NewOrder)
```

<a id="sym-220689"></a>

## FTetrahedralCollection::ReorderTetrahedralElements

Plugins/Experimental/ChaosFlesh/Source/ChaosFlesh/Private/ChaosFlesh/TetrahedralCollection.cpp, строка 280 · function

```
void FTetrahedralCollection::ReorderTetrahedralElements(const TArray<int32> & NewOrder)
```

AST · строки 280–305

```
282 Объявляет — const int32 NumTets = NumElements(TetrahedralGroup);
283 Вызывает check(NumTets == NewOrder.Num())
286 Объявляет — TArray<int32> NewTetOrder;
287 Вызывает NewTetOrder.Reserve(NumElements(TetrahedralGroup))
288 Объявляет — int32 TotalTetOffset = 0;
290 Цикл — for (int32 OldTetIdx = 0; OldTetIdx < NumTets; ++OldTetIdx)
292   Объявляет — const int32 NewTetIdx = NewOrder[OldTetIdx];
295   Объявляет — const int32 TetStartIdx = TetrahedronStart[NewTetIdx];
296   Объявляет — const int32 TetCount = TetrahedronCount[NewTetIdx];
297   Цикл — for (int32 Idx = TetStartIdx; Idx < TetStartIdx + TetCount; ++Idx)
299     Вызывает NewTetOrder.Add(Idx)
301   Обновляет TotalTetOffset операцией += с TetCount
304 Вызывает Super::ReorderElements(TetrahedralGroup, NewTetOrder)
```

<a id="sym-220690"></a>

## FTetrahedralCollection::RemoveVertices

Plugins/Experimental/ChaosFlesh/Source/ChaosFlesh/Private/ChaosFlesh/TetrahedralCollection.cpp, строка 307 · function

```
void FTetrahedralCollection::RemoveVertices(const TArray<int32> & SortedVertexIndices)
```

AST · строки 307–383

```
309 Объявляет — FProcessingParameters Param;
310 Записывает в Param.bReindexDependentAttibutes значение true
311 Записывает в Param.bDoValidation значение false
312 Вызывает Super::RemoveElements(FGeometryCollection::VerticesGroup, SortedVertexIndices, Param)
313 Объявляет — const int32 NumVertices = NumElements(FGeometryCollection::VerticesGroup);
314 Объявляет — const int32 NumFaces = NumElements(FGeometryCollection::FacesGroup);
315 Объявляет — const int32 NumGeometry = NumElements(FGeometryCollection::GeometryGroup);
316 Объявляет — const int32 NumTets = NumElements(FTetrahedralCollection::TetrahedralGroup);
317 Объявляет — const int32 NumTransforms = NumElements(FTetrahedralCollection::TransformGroup);
320 Объявляет — TArray<int32> DeletedTetrahedralElements;
321 Объявляет — TArray<int32> TetrahedralElementsRemap;
322 Вызывает TetrahedralElementsRemap.Init(INDEX_NONE, NumTets)
323 Цикл — for (int32 Idx = 0; Idx < NumTets; ++Idx)
325   Объявляет — bool bKeepTet = true;
326   Цикл — for (int32 LocalIdx = 0; LocalIdx < 4; ++LocalIdx)
328     Если (Tetrahedron[Idx][LocalIdx] < 0)
330       Записывает в bKeepTet значение false
331       Вызывает DeletedTetrahedralElements.Add(Idx)
332       Выходит из ближайшего цикла или switch — break;
335   Если (bKeepTet)
337     Записывает в TetrahedralElementsRemap[Idx] значение Idx - DeletedTetrahedralElements.Num()
340 Вызывает Super::RemoveElements(TetrahedralGroup, DeletedTetrahedralElements, Param)
343 Объявляет — TArray<int32> DeletedFaceElements;
344 Цикл — for (int32 Idx = 0; Idx < NumFaces; ++Idx)
346   Цикл — for (int32 LocalIdx = 0; LocalIdx < 3; ++LocalIdx)
348     Если (Indices[Idx][LocalIdx] < 0)
350       Вызывает DeletedFaceElements.Add(Idx)
351       Выходит из ближайшего цикла или switch — break;
355 Вызывает Super::RemoveElements(FGeometryCollection::FacesGroup, DeletedFaceElements, Param)
358 Объявляет — TArray<int32> DeletedTransformElements;
359 Цикл — for (int32 Idx = 0; Idx < NumGeometry; ++Idx)
361   Если (VertexCount[Idx] <= 0)
363     Вызывает DeletedTransformElements.Add(TransformIndex[Idx])
366 Записывает в Param.bDoValidation значение true
367 Вызывает Super::RemoveElements(FGeometryCollection::TransformGroup, DeletedTransformElements, Param)
370 Вызывает InitIncidentElements()
373 Объявляет — GeometryCollection::Facades::FPositionTargetFacade PositionTargetFacade(*this);
374 Вызывает PositionTargetFacade.RemoveInvalidPositionTarget()
377 Объявляет — GeometryCollection::Facades::FVolumeConstraintFacade VolumeConstraintFacade(*this);
378 Вызывает VolumeConstraintFacade.RemoveInvalidVolumeConstraint()
381 Объявляет — GeometryCollection::Facades::FMuscleActivationFacade MuscleActivationFacade(*this);
382 Вызывает MuscleActivationFacade.RemoveInvalidMuscles()
```

<a id="sym-220691"></a>

## ChaosFlesh::ExampleGeometry::TetrahedralCentroid

Plugins/Experimental/ChaosFlesh/Source/ChaosFlesh/Private/ChaosFlesh/TetrahedralExampleGeometry.cpp, строка 17 · function

```
FVector ChaosFlesh::ExampleGeometry::TetrahedralCentroid(TArray<FVector> V)
```

AST · строки 17–24

```
19 Возвращает FVector( (V[0].X + V[1].X + V[2].X + V[3].X) / 4.0, (V[0].Y + V[1].Y + V[2].Y + V[3].Y) / 4.0, (V[0].Z + V[1].Z + V[2].Z + V[3].Z) / 4.0 )
```

<a id="sym-220692"></a>

## ChaosFlesh::ExampleGeometry::UnitTetrahedron::Create

Plugins/Experimental/ChaosFlesh/Source/ChaosFlesh/Private/ChaosFlesh/TetrahedralExampleGeometry.cpp, строка 26 · function

```
TUniquePtr<FTetrahedralCollection> ChaosFlesh::ExampleGeometry::UnitTetrahedron::Create()
```

AST · строки 26–53

```
28 Объявляет — float unitProj = FMath::Sin(PI / 3.0);
29 Объявляет — float faceAngle = FMath::Acos(1. / 3);
30 Объявляет — TArray<FVector> Vertices = { FVector(-0.5, 0.0, 0.0), FVector( 0.5, 0.0, 0.0), FVector( 0.0, unitProj, 0.0), FVector( 0.0, unitProj * FMath::Cos(faceAngle), unitProj * FMath::Sin(faceAngle)), };
36 Объявляет — FVector Center = TetrahedralCentroid(Vertices);
37 Перебор — for (FVector & Vert : Vertices)
39   Обновляет Vert операцией -= с Center
42 Объявляет — TArray<FIntVector> Surface = { FIntVector(0,1,2), FIntVector(0,2,3), FIntVector(3,2,1), FIntVector(0,3,1) };
48 Объявляет — TArray<FIntVector4> Tetrahedron = { FIntVector4(0,1,2,3) };
51 Возвращает TUniquePtr<FFleshCollection>(FFleshCollection::NewFleshCollection(Vertices, Surface, Tetrahedron, false))
52 Операция — ;
```

<a id="sym-220693"></a>

## RadialTetMesh

Plugins/Experimental/ChaosFlesh/Source/ChaosFlesh/Private/Meshing/ChaosFleshRadialMeshing.cpp, строка 6 · function

```
void RadialTetMesh(const FReal InnerRadius,const FReal OuterRadius,const FReal Height,const int32 RadialSample,const int32 AngularSample,const int32 VerticalSample,const FReal BulgeDistance,TArray<FIntVector4> & TetElements,TArray<FVector> & TetVertices)
```

AST · строки 6–12

```
8 Объявляет — TArray<FVector> HexVertices;
9 Объявляет — TArray<int32> HexElements;
10 Вызывает RadialHexMesh(InnerRadius, OuterRadius, Height, RadialSample, AngularSample, VerticalSample, BulgeDistance, HexElements, HexVertices)
11 Вызывает RegularHexMesh2TetMesh(HexVertices, HexElements, TetVertices, TetElements)
```

<a id="sym-220694"></a>

## RadialHexMesh

Plugins/Experimental/ChaosFlesh/Source/ChaosFlesh/Private/Meshing/ChaosFleshRadialMeshing.cpp, строка 14 · function

```
void RadialHexMesh(const FReal InnerRadius,const FReal OuterRadius,const FReal Height,const int32 RadialSample,const int32 AngularSample,const int32 VerticalSample,const FReal BulgeDistance,TArray<int32> & HexElements,TArray<FVector> & HexVertices)
```

AST · строки 14–88

```
16 Вызывает HexElements.SetNum(8 * (VerticalSample - 1) * (RadialSample - 1) * AngularSample)
17 Вызывает HexVertices.SetNum(VerticalSample * RadialSample * AngularSample)
18 Объявляет — FReal dr = (OuterRadius - InnerRadius) / FReal(RadialSample - 1);
19 Объявляет — FReal dtheta = FReal(2) * PI / FReal(AngularSample);
20 Объявляет — FReal dz = Height / FReal(VerticalSample - 1);
21 Объявляет — FReal l = (OuterRadius - InnerRadius) / (FReal)2.;
22 Объявляет — FReal Mag = (l * l + BulgeDistance * BulgeDistance) / ((FReal)2. * BulgeDistance);
23 Цикл — for (int32 i = 0; i < VerticalSample; i++)
26   Объявляет — FReal ZVal = Height * FReal(0.5) - i * dz;
27   Цикл — for (int32 j = 0; j < AngularSample; j++)
29     Объявляет — FReal XVal = cos(j * dtheta);
30     Объявляет — FReal YVal = sin(j * dtheta);
31     Цикл — for (int32 k = 0; k < RadialSample; k++)
33       Объявляет — FReal RVal = InnerRadius + k * dr;
35       Если (BulgeDistance > DOUBLE_SMALL_NUMBER)
37         Если (i == 0)
39           Объявляет — FReal ZElevation = Height * FReal(0.5) - Mag * sin(PI * (Mag - l) / (2 * Mag));
40           Записывает в ZVal значение Mag * sin(PI * (Mag - l + (FReal)k * dr) / (2 * Mag)) + ZElevation
42         Если (i == VerticalSample - 1)
44           Объявляет — FReal ZElevation = -Height * FReal(0.5) - Mag * sin(PI + PI * (Mag - l) / (FReal(2) * Mag));
45           Записывает в ZVal значение Mag * sin(PI + PI * (Mag - l + (FReal)k * dr) / (FReal(2) * Mag)) + ZElevation
49       Записывает в HexVertices[AngularSample * RadialSample * i + RadialSample * j + k] значение { RVal * XVal,RVal * YVal,ZVal }
55 Цикл — for (int32 i = 0; i < (VerticalSample - 1); i++)
57   Цикл — for (int32 j = 0; j < (AngularSample - 1); j++)
59     Цикл — for (int32 k = 0; k < (RadialSample - 1); k++)
62       Записывает в HexElements[8 * (i * (RadialSample - 1) * AngularSample + j * (RadialSample - 1) + k)] значение RadialSample * AngularSample * (i + 1) + RadialSample * j + k
63       Записывает в HexElements[8 * (i * (RadialSample - 1) * AngularSample + j * (RadialSample - 1) + k) + 1] значение RadialSample * AngularSample * (i + 1) + RadialSample * j + k + 1
64       Записывает в HexElements[8 * (i * (RadialSample - 1) * AngularSample + j * (RadialSample - 1) + k) + 2] значение RadialSample * AngularSample * (i + 1) + RadialSample * (j + 1) + k + 1
65       Записывает в HexElements[8 * (i * (RadialSample - 1) * AngularSample + j * (RadialSample - 1) + k) + 3] значение RadialSample * AngularSample * (i + 1) + RadialSample * (j + 1) + k
67       Записывает в HexElements[8 * (i * (RadialSample - 1) * AngularSample + j * (RadialSample - 1) + k) + 4] значение RadialSample * AngularSample * i + RadialSample * j + k
68       Записывает в HexElements[8 * (i * (RadialSample - 1) * AngularSample + j * (RadialSample - 1) + k) + 5] значение RadialSample * AngularSample * i + RadialSample * j + k + 1
69       Записывает в HexElements[8 * (i * (RadialSample - 1) * AngularSample + j * (RadialSample - 1) + k) + 6] значение RadialSample * AngularSample * i + RadialSample * (j + 1) + k + 1
70       Записывает в HexElements[8 * (i * (RadialSample - 1) * AngularSample + j * (RadialSample - 1) + k) + 7] значение RadialSample * AngularSample * i + RadialSample * (j + 1) + k
74   Цикл — for (int32 k = 0; k < (RadialSample - 1); k++)
77     Записывает в HexElements[8 * (i * (RadialSample - 1) * AngularSample + (AngularSample - 1) * (RadialSample - 1) + k)] значение RadialSample * AngularSample * (i + 1) + RadialSample * (AngularSample - 1) + k
78     Записывает в HexElements[8 * (i * (RadialSample - 1) * AngularSample + (AngularSample - 1) * (RadialSample - 1) + k) + 1] значение RadialSample * AngularSample * (i + 1) + RadialSample * (AngularSample - 1) + k + 1
79     Записывает в HexElements[8 * (i * (RadialSample - 1) * AngularSample + (AngularSample - 1) * (RadialSample - 1) + k) + 2] значение RadialSample * AngularSample * (i + 1) + k + 1
80     Записывает в HexElements[8 * (i * (RadialSample - 1) * AngularSample + (AngularSample - 1) * (RadialSample - 1) + k) + 3] значение RadialSample * AngularSample * (i + 1) + k
82     Записывает в HexElements[8 * (i * (RadialSample - 1) * AngularSample + (AngularSample - 1) * (RadialSample - 1) + k) + 4] значение RadialSample * AngularSample * i + RadialSample * (AngularSample - 1) + k
83     Записывает в HexElements[8 * (i * (RadialSample - 1) * AngularSample + (AngularSample - 1) * (RadialSample - 1) + k) + 5] значение RadialSample * AngularSample * i + RadialSample * (AngularSample - 1) + k + 1
84     Записывает в HexElements[8 * (i * (RadialSample - 1) * AngularSample + (AngularSample - 1) * (RadialSample - 1) + k) + 6] значение RadialSample * AngularSample * i + k + 1
85     Записывает в HexElements[8 * (i * (RadialSample - 1) * AngularSample + (AngularSample - 1) * (RadialSample - 1) + k) + 7] значение RadialSample * AngularSample * i + k
```

<a id="sym-220695"></a>

## RegularHexMesh2TetMesh

Plugins/Experimental/ChaosFlesh/Source/ChaosFlesh/Private/Meshing/ChaosFleshRadialMeshing.cpp, строка 90 · function

```
void RegularHexMesh2TetMesh(const TArray<FVector> & HexVertices,const TArray<int32> & HexElements,TArray<FVector> & TetVertices,TArray<FIntVector4> & TetElements)
```

AST · строки 90–161

```
92 Если (ensureMsgf(HexElements.Num() % 8 == 0, TEXT("The hex mesh is not divisible by 8.")))
94   Объявляет — TArray<FIntVector4> FaceToNodes = { {int32(0), int32(1), int32(2), int32(3)},{int32(0), int32(1), int32(5), int32(4)},{int32(1), int32(2), int32(6), int32(5)},{int32(3), int32(2), int32(6), int32(7)},{int32(0), int32(3), int32(7), int32(4)},{int32(4), int32(5), int32(6), int32(7)} };
95   Объявляет — TArray<FIntVector2> CommonFaces;
96   Объявляет — int32 Offset = HexVertices.Num();
97   Записывает в TetVertices значение HexVertices
98   Вызывает TetElements.SetNum(0)
99   Цикл — for (int32 i = 0; i < int32(HexElements.Num() / 8); ++i)
101     Объявляет — FVector Center = FVector(0);
102     Цикл — for (int32 ie = 0; ie < 8; ie++)
104       Цикл — for (int32 c = 0; c < 3; c++)
106         Обновляет Center[c] операцией += с HexVertices[HexElements[8 * i + ie]][c] / FReal(8)
109     Вызывает TetVertices.Emplace(Center)
112   Объявляет — int32 q0, f0, q1, h0, h1, Nexti;
114   Вызывает ComputeHexMeshFaces(HexElements, CommonFaces)
116   Цикл — for (int32 f = 0; f < CommonFaces.Num(); ++f)
118     Записывает в q0 значение int32(CommonFaces[f][0]) / 6
119     Записывает в f0 значение int32(CommonFaces[f][0]) % 6
120     Записывает в h0 значение Offset + q0
122     Если (CommonFaces[f][1] > int32(-1))
124       Записывает в q1 значение int32(CommonFaces[f][1]) / 6
125       Записывает в h1 значение Offset + q1
128     Иначе
130       Записывает в h1 значение TetVertices.Num()
131       Объявляет — FVector FaceCenter = FVector(0);
132       Цикл — for (int32 ie = 0; ie < 4; ie++)
134         Цикл — for (int32 c = 0; c < 3; c++)
136           Обновляет FaceCenter[c] операцией += с HexVertices[HexElements[8 * q0 + FaceToNodes[f0][ie]]][c] / FReal(4)
139       Вызывает TetVertices.Emplace(FaceCenter)
141     Цикл — for (int32 i = 0; i < 4; i++)
143       Записывает в Nexti значение (i + 1) % 4
144       Объявляет — FIntVector4 NewElement;
145       Записывает в NewElement[0] значение h0
146       Записывает в NewElement[1] значение h1
147       Если (f0 == 1 || f0 == 2 || f0 == 5)
149         Записывает в NewElement[2] значение HexElements[8 * q0 + FaceToNodes[f0][i]]
150         Записывает в NewElement[3] значение HexElements[8 * q0 + FaceToNodes[f0][Nexti]]
152       Иначе
154         Записывает в NewElement[2] значение HexElements[8 * q0 + FaceToNodes[f0][Nexti]]
155         Записывает в NewElement[3] значение HexElements[8 * q0 + FaceToNodes[f0][i]]
157       Вызывает TetElements.Emplace(NewElement)
```

<a id="sym-220696"></a>

## ComputeHexMeshFaces

Plugins/Experimental/ChaosFlesh/Source/ChaosFlesh/Private/Meshing/ChaosFleshRadialMeshing.cpp, строка 163 · function

```
void ComputeHexMeshFaces(const TArray<int32> & HexElements,TArray<FIntVector2> & CommonFaces)
```

AST · строки 163–198

```
165 Объявляет — auto FaceGreaterThan = [](FIntVector4& i1, FIntVector4& i2) { bool GreaterThan = false; if (i1[0] > i2[0]) GreaterThan = true; else if (i1[0] == i2[0] && i1[1] > i2[1]) GreaterThan = true; else if (i1[0] == i2[0] && i1[1] == i2[1] && i1[2] > i2[2]) GreaterThan = true; else if (i1[0] == i2[0] && i1[1] == i2[1] && i1[2] == i2[2] && i1[3] > i2[3]) GreaterThan = true; return GreaterThan; };
178 Объявляет — auto FaceEqual = [](FIntVector4& i1, FIntVector4& i2) { return (i1[0] == i2[0] && i1[1] == i2[1] && i1[2] == i2[2] && i1[3] == i2[3]); };
182 Объявляет — auto GreaterThan = [&FaceGreaterThan](const TArray<int32>& Faces, int32 e1, int32 e2) { FIntVector4 Face1 = { Faces[4 * e1 + 0],Faces[4 * e1 + 1],Faces[4 * e1 + 2],Faces[4 * e1 + 3] }; FIntVector4 Face2 = { Faces[4 * e2 + 0],Faces[4 * e2 + 1],Faces[4 * e2 + 2],Faces[4 * e2 + 3] }; return FaceGreaterThan(Face1, Face2); };
189 Объявляет — auto Equal = [&FaceEqual](const TArray<int32>& Faces, const TArray<int32>& AllFaces, int32 i1, int32 i2) { int32 e1 = AllFaces[i1]; int32 e2 = AllFaces[i2]; FIntVector4 Face1 = { Faces[4 * e1 + 0],Faces[4 * e1 + 1],Faces[4 * e1 + 2],Faces[4 * e1 + 3] }; FIntVector4 Face2 = { Faces[4 * e2 + 0],Faces[4 * e2 + 1],Faces[4 * e2 + 2],Faces[4 * e2 + 3] }; return FaceEqual(Face1, Face2); };
197 Вызывает ComputeMeshFaces(HexElements, GreaterThan, Equal, CommonFaces, GenerateHexFaceMesh, 4)
```

<a id="sym-220697"></a>

## ComputeHexMeshFaces::__anon988a339e0102

Plugins/Experimental/ChaosFlesh/Source/ChaosFlesh/Private/Meshing/ChaosFleshRadialMeshing.cpp, строка 166 · function

```
ComputeHexMeshFaces::__anon988a339e0102(FIntVector4& i1, FIntVector4& i2)
```

Лямбда AST · строки 166–177

```
165 Захват лямбды — []
167 Объявляет — bool GreaterThan = false;
168 Если (i1[0] > i2[0])
169   Записывает в GreaterThan значение true
170 Иначе
170   Если (i1[0] == i2[0] && i1[1] > i2[1])
171     Записывает в GreaterThan значение true
172   Иначе
172     Если (i1[0] == i2[0] && i1[1] == i2[1] && i1[2] > i2[2])
173       Записывает в GreaterThan значение true
174     Иначе
174       Если (i1[0] == i2[0] && i1[1] == i2[1] && i1[2] == i2[2] && i1[3] > i2[3])
175         Записывает в GreaterThan значение true
176 Возвращает GreaterThan
```

<a id="sym-220698"></a>

## ComputeHexMeshFaces::__anon988a339e0202

Plugins/Experimental/ChaosFlesh/Source/ChaosFlesh/Private/Meshing/ChaosFleshRadialMeshing.cpp, строка 179 · function

```
ComputeHexMeshFaces::__anon988a339e0202(FIntVector4& i1, FIntVector4& i2)
```

Лямбда AST · строки 179–181

```
178 Захват лямбды — []
180 Возвращает (i1[0] == i2[0] && i1[1] == i2[1] && i1[2] == i2[2] && i1[3] == i2[3])
```

<a id="sym-220699"></a>

## ComputeHexMeshFaces::__anon988a339e0302

Plugins/Experimental/ChaosFlesh/Source/ChaosFlesh/Private/Meshing/ChaosFleshRadialMeshing.cpp, строка 183 · function

```
ComputeHexMeshFaces::__anon988a339e0302(const TArray<int32>& Faces, int32 e1, int32 e2)
```

Лямбда AST · строки 183–187

```
182 Захват лямбды — [&FaceGreaterThan]
184 Объявляет — FIntVector4 Face1 = { Faces[4 * e1 + 0],Faces[4 * e1 + 1],Faces[4 * e1 + 2],Faces[4 * e1 + 3] };
185 Объявляет — FIntVector4 Face2 = { Faces[4 * e2 + 0],Faces[4 * e2 + 1],Faces[4 * e2 + 2],Faces[4 * e2 + 3] };
186 Возвращает FaceGreaterThan(Face1, Face2)
```

<a id="sym-220700"></a>

## ComputeHexMeshFaces::__anon988a339e0402

Plugins/Experimental/ChaosFlesh/Source/ChaosFlesh/Private/Meshing/ChaosFleshRadialMeshing.cpp, строка 190 · function

```
ComputeHexMeshFaces::__anon988a339e0402(const TArray<int32>& Faces, const TArray<int32>& AllFaces, int32 i1, int32 i2)
```

Лямбда AST · строки 190–196

```
189 Захват лямбды — [&FaceEqual]
191 Объявляет — int32 e1 = AllFaces[i1];
192 Объявляет — int32 e2 = AllFaces[i2];
193 Объявляет — FIntVector4 Face1 = { Faces[4 * e1 + 0],Faces[4 * e1 + 1],Faces[4 * e1 + 2],Faces[4 * e1 + 3] };
194 Объявляет — FIntVector4 Face2 = { Faces[4 * e2 + 0],Faces[4 * e2 + 1],Faces[4 * e2 + 2],Faces[4 * e2 + 3] };
195 Возвращает FaceEqual(Face1, Face2)
```

<a id="sym-220701"></a>

## ComputeMeshFaces

Plugins/Experimental/ChaosFlesh/Source/ChaosFlesh/Private/Meshing/ChaosFleshRadialMeshing.cpp, строка 201 · function

```
void ComputeMeshFaces(const TArray<int32> & mesh,Func1 GreaterThan,Func2 Equal,TArray<FIntVector2> & CommonFaces,Func3 GenerateFace,int32 PointsPerFace)
```

AST · строки 201–243

```
203 Объявляет — TArray<int32> Faces;
204 Вызывает GenerateFace(mesh, Faces)
205 Объявляет — int32 FaceNumber = Faces.Num() / PointsPerFace;
206 Объявляет — TArray<int32> AllFaces;
207 Вызывает AllFaces.SetNum(FaceNumber)
208 Объявляет — TArray<int32> Ranges;
209 Вызывает Ranges.SetNum(FaceNumber + 1)
210 Цикл — for (int32 f = 0; f < int32(FaceNumber); f++)
212   Записывает в AllFaces[f] значение f
213   Записывает в Ranges[f] значение f
216 Вызывает AllFaces.Sort([&GreaterThan, &Faces](int32 FaceA, int32 FaceB) { return GreaterThan(Faces, FaceA, FaceB); })
217 Объявляет — TArray<int32> UniqueRanges({ 0 });
219 Цикл — for (int32 i = 0; i < Ranges.Num() - 2; ++i)
221   Если (!Equal(Faces, AllFaces, Ranges[i], Ranges[i + 1]))
223     Вызывает UniqueRanges.Emplace(i + 1)
227 Объявляет — int32 TotalFaces = UniqueRanges.Num();
228 Вызывает UniqueRanges.SetNum(TotalFaces + 1)
229 Записывает в UniqueRanges[TotalFaces] значение int32(FaceNumber)
232 Вызывает CommonFaces.SetNum(TotalFaces)
233 Цикл — for (int32 f = 0; f < int32(CommonFaces.Num()); ++f)
235   Записывает в CommonFaces[f][0] значение AllFaces[UniqueRanges[f]]
236   Если (UniqueRanges[f + 1] - UniqueRanges[f] == 1)
237     Записывает в CommonFaces[f][1] значение -1
238   Иначе
240     Записывает в CommonFaces[f][1] значение AllFaces[UniqueRanges[f] + 1]
```

<a id="sym-220702"></a>

## ComputeMeshFaces::__anon988a339e0502

Plugins/Experimental/ChaosFlesh/Source/ChaosFlesh/Private/Meshing/ChaosFleshRadialMeshing.cpp, строка 216 · function

```
ComputeMeshFaces::__anon988a339e0502(int32 FaceA, int32 FaceB)
```

Лямбда AST · строки 216–216

```
216 Захват лямбды — [&GreaterThan, &Faces]
216 Возвращает GreaterThan(Faces, FaceA, FaceB)
```

<a id="sym-220703"></a>

## GenerateHexFaceMesh

Plugins/Experimental/ChaosFlesh/Source/ChaosFlesh/Private/Meshing/ChaosFleshRadialMeshing.cpp, строка 245 · function

```
void GenerateHexFaceMesh(const TArray<int32> & HexElements,TArray<int32> & Faces)
```

AST · строки 245–259

```
247 Если (ensureMsgf(HexElements.Num() % 8 == 0, TEXT("The hex mesh is not divisible by 8.")))
249   Объявляет — TArray<int32> FaceTemp = { int32(0), int32(1), int32(2), int32(3),int32(0), int32(1), int32(5), int32(4),int32(1), int32(2), int32(6), int32(5),int32(3), int32(2), int32(6), int32(7),int32(0), int32(3), int32(7), int32(4),int32(4), int32(5), int32(6), int32(7) };
250   Вызывает Faces.SetNum(HexElements.Num() / 8 * 24)
251   Цикл — for (int32 i = 0; i < HexElements.Num() / 8; i++)
253     Цикл — for (int32 j = 0; j < int32(24); j++)
255       Записывает в Faces[24 * i + j] значение HexElements[8 * i + FaceTemp[j]]
```

<a id="sym-220704"></a>

## DECLARE_LOG_CATEGORY_EXTERN

Plugins/Experimental/ChaosFlesh/Source/ChaosFlesh/Public/ChaosFlesh/ChaosFlesh.h, строка 9 · prototype

```
DECLARE_LOG_CATEGORY_EXTERN(LogChaosFlesh,Log,All)
```

[Одноимённые определения макроса](macros.md#macro-328)

<a id="sym-220705"></a>

## Chaos::FFleshCollectionFacade::FFleshCollectionFacade

Plugins/Experimental/ChaosFlesh/Source/ChaosFlesh/Public/ChaosFlesh/ChaosFleshCollectionFacade.h, строка 17 · prototype

```
Chaos::FFleshCollectionFacade::FFleshCollectionFacade(FFleshCollection & InCollection)
```

[Разбор связанной реализации](symbols-0221.md#sym-220647)

<a id="sym-220706"></a>

## Chaos::FFleshCollectionFacade::FFleshCollectionFacade

Plugins/Experimental/ChaosFlesh/Source/ChaosFlesh/Public/ChaosFlesh/ChaosFleshCollectionFacade.h, строка 19 · prototype

```
Chaos::FFleshCollectionFacade::FFleshCollectionFacade(const FFleshCollection & InCollection)
```

[Разбор связанной реализации](symbols-0221.md#sym-220648)

<a id="sym-220707"></a>

## Chaos::FFleshCollectionFacade::IsValid

Plugins/Experimental/ChaosFlesh/Source/ChaosFlesh/Public/ChaosFlesh/ChaosFleshCollectionFacade.h, строка 22 · prototype

```
bool Chaos::FFleshCollectionFacade::IsValid() const
```

[Разбор связанной реализации](symbols-0221.md#sym-220649)

Комментарий исходника

```
Are all the public attributes avaiable.
```

<a id="sym-220708"></a>

## Chaos::FFleshCollectionFacade::IsTetrahedronValid

Plugins/Experimental/ChaosFlesh/Source/ChaosFlesh/Public/ChaosFlesh/ChaosFleshCollectionFacade.h, строка 25 · prototype

```
bool Chaos::FFleshCollectionFacade::IsTetrahedronValid() const
```

[Разбор связанной реализации](symbols-0221.md#sym-220650)

Комментарий исходника

```
Has tetrahedral attributes {Tetrahderon, Vertices}.
```

<a id="sym-220709"></a>

## Chaos::FFleshCollectionFacade::IsHierarchyValid

Plugins/Experimental/ChaosFlesh/Source/ChaosFlesh/Public/ChaosFlesh/ChaosFleshCollectionFacade.h, строка 28 · prototype

```
bool Chaos::FFleshCollectionFacade::IsHierarchyValid() const
```

[Разбор связанной реализации](symbols-0221.md#sym-220651)

Комментарий исходника

```
Has hierarchy attributes {BoneName, Transform, Parent, Child}.
```

<a id="sym-220710"></a>

## Chaos::FFleshCollectionFacade::IsGeometryValid

Plugins/Experimental/ChaosFlesh/Source/ChaosFlesh/Public/ChaosFlesh/ChaosFleshCollectionFacade.h, строка 31 · prototype

```
bool Chaos::FFleshCollectionFacade::IsGeometryValid() const
```

[Разбор связанной реализации](symbols-0221.md#sym-220652)

Комментарий исходника

```
Has geometry attributes {TransformToGeometryIndex VertexStart VertexCount FaceStart FaceCount}.
```

<a id="sym-220711"></a>

## Chaos::FFleshCollectionFacade::NumTransforms

Plugins/Experimental/ChaosFlesh/Source/ChaosFlesh/Public/ChaosFlesh/ChaosFleshCollectionFacade.h, строка 34 · prototype

```
int Chaos::FFleshCollectionFacade::NumTransforms() const
```

[Разбор связанной реализации](symbols-0221.md#sym-220659)

Комментарий исходника

```
Num of transform elements in the collection
```

<a id="sym-220712"></a>

## Chaos::FFleshCollectionFacade::NumVertices

Plugins/Experimental/ChaosFlesh/Source/ChaosFlesh/Public/ChaosFlesh/ChaosFleshCollectionFacade.h, строка 37 · prototype

```
int Chaos::FFleshCollectionFacade::NumVertices() const
```

[Разбор связанной реализации](symbols-0221.md#sym-220654)

Комментарий исходника

```
Num of vertex elements in the collection
```

<a id="sym-220713"></a>

## Chaos::FFleshCollectionFacade::NumFaces

Plugins/Experimental/ChaosFlesh/Source/ChaosFlesh/Public/ChaosFlesh/ChaosFleshCollectionFacade.h, строка 40 · prototype

```
int Chaos::FFleshCollectionFacade::NumFaces() const
```

[Разбор связанной реализации](symbols-0221.md#sym-220655)

Комментарий исходника

```
Num of face elements in the collection
```

<a id="sym-220714"></a>

## Chaos::FFleshCollectionFacade::NumGeometry

Plugins/Experimental/ChaosFlesh/Source/ChaosFlesh/Public/ChaosFlesh/ChaosFleshCollectionFacade.h, строка 43 · prototype

```
int Chaos::FFleshCollectionFacade::NumGeometry() const
```

[Разбор связанной реализации](symbols-0221.md#sym-220653)

Комментарий исходника

```
Num of geometry elements in the collection
```

<a id="sym-220715"></a>

## Chaos::FFleshCollectionFacade::AppendGeometry

Plugins/Experimental/ChaosFlesh/Source/ChaosFlesh/Public/ChaosFlesh/ChaosFleshCollectionFacade.h, строка 46 · prototype

```
int Chaos::FFleshCollectionFacade::AppendGeometry(const FFleshCollection & NewGeomerty)
```

[Разбор связанной реализации](symbols-0221.md#sym-220656)

Комментарий исходника

```
Add geometry to the collection
```

<a id="sym-220716"></a>

## Chaos::FFleshCollectionFacade::GlobalMatrices

Plugins/Experimental/ChaosFlesh/Source/ChaosFlesh/Public/ChaosFlesh/ChaosFleshCollectionFacade.h, строка 49 · prototype

```
void Chaos::FFleshCollectionFacade::GlobalMatrices(TArray<FTransform> & ComponentTransform)
```

[Разбор связанной реализации](symbols-0221.md#sym-220657)

Комментарий исходника

```
Global Matrices of the collection
```

<a id="sym-220717"></a>

## Chaos::FFleshCollectionFacade::GlobalMatrix3f

Plugins/Experimental/ChaosFlesh/Source/ChaosFlesh/Public/ChaosFlesh/ChaosFleshCollectionFacade.h, строка 52 · prototype

```
FTransform3f Chaos::FFleshCollectionFacade::GlobalMatrix3f(int32 InIndex)
```

[Разбор связанной реализации](symbols-0221.md#sym-220658)

Комментарий исходника

```
Single Global Matrix of index in the collection
```

<a id="sym-220718"></a>

## Chaos::FFleshCollectionFacade::FindAttribute

Plugins/Experimental/ChaosFlesh/Source/ChaosFlesh/Public/ChaosFlesh/ChaosFleshCollectionFacade.h, строка 56 · prototype

```
const TManagedArray<T> * Chaos::FFleshCollectionFacade::FindAttribute(FString AttributeName,FString Group) const
```

Комментарий исходника

```
View a Attribute on the collection
```

<a id="sym-220719"></a>

## Chaos::FFleshCollectionFacade::ModifyAttribute

Plugins/Experimental/ChaosFlesh/Source/ChaosFlesh/Public/ChaosFlesh/ChaosFleshCollectionFacade.h, строка 60 · prototype

```
TManagedArray<T> * Chaos::FFleshCollectionFacade::ModifyAttribute(FString AttributeName,FString Group) const
```

Комментарий исходника

```
Edit a Attribute on the collection
```

<a id="sym-220720"></a>

## Chaos::FFleshCollectionFacade::ComponentSpaceVertices

Plugins/Experimental/ChaosFlesh/Source/ChaosFlesh/Public/ChaosFlesh/ChaosFleshCollectionFacade.h, строка 63 · prototype

```
void Chaos::FFleshCollectionFacade::ComponentSpaceVertices(TArray<FVector3f> & OutComponentSpaceVertices) const
```

[Разбор связанной реализации](symbols-0221.md#sym-220660)

Комментарий исходника

```
All the vertices mapped into component space.
```

<a id="sym-220721"></a>

## Chaos::FFleshCollectionFacade::ComponentSpaceVertices

Plugins/Experimental/ChaosFlesh/Source/ChaosFlesh/Public/ChaosFlesh/ChaosFleshCollectionFacade.h, строка 66 · prototype

```
void Chaos::FFleshCollectionFacade::ComponentSpaceVertices(TArray<FVector3f> & OutComponentSpaceVertices,int32 Start,int32 Count) const
```

[Разбор связанной реализации](symbols-0221.md#sym-220661)

Комментарий исходника

```
Range of vertices mapped into component space
```

<a id="sym-220722"></a>

## FFleshCollection::FFleshCollection

Plugins/Experimental/ChaosFlesh/Source/ChaosFlesh/Public/ChaosFlesh/FleshCollection.h, строка 23 · prototype

```
FFleshCollection::FFleshCollection()
```

[Разбор связанной реализации](symbols-0221.md#sym-220666)

<a id="sym-220723"></a>

## FFleshCollection::FFleshCollection

Plugins/Experimental/ChaosFlesh/Source/ChaosFlesh/Public/ChaosFlesh/FleshCollection.h, строка 24 · prototype

```
FFleshCollection::FFleshCollection(FFleshCollection &)
```

Явное объявление · строки 24–24

```
Функция явно удалена (= delete). Использование выбранной перегрузки недопустимо.
```

<a id="sym-220724"></a>

## FFleshCollection::operator =

Plugins/Experimental/ChaosFlesh/Source/ChaosFlesh/Public/ChaosFlesh/FleshCollection.h, строка 25 · prototype

```
FFleshCollection & FFleshCollection::operator =(const FFleshCollection &)
```

Явное объявление · строки 25–25

```
Оператор явно удалён. Выражение, для которого разрешение перегрузки выбирает этот оператор, недопустимо.
```

<a id="sym-220725"></a>

## FFleshCollection::FFleshCollection

Plugins/Experimental/ChaosFlesh/Source/ChaosFlesh/Public/ChaosFlesh/FleshCollection.h, строка 26 · prototype

```
FFleshCollection::FFleshCollection(FFleshCollection &&)
```

Явное объявление · строки 26–26

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-220726"></a>

## FFleshCollection::operator =

Plugins/Experimental/ChaosFlesh/Source/ChaosFlesh/Public/ChaosFlesh/FleshCollection.h, строка 27 · prototype

```
FFleshCollection & FFleshCollection::operator =(FFleshCollection &&)
```

Явное объявление · строки 27–27

```
Оператор задан по умолчанию. Компилятор формирует соответствующую специальную операцию для полей и базовых классов по правилам C++.
```

<a id="sym-220727"></a>

## FFleshCollection::NewFleshCollection

Plugins/Experimental/ChaosFlesh/Source/ChaosFlesh/Public/ChaosFlesh/FleshCollection.h, строка 32 · prototype

```
FFleshCollection * FFleshCollection::NewFleshCollection(const FTetrahedralCollection & Base)
```

[Разбор связанной реализации](symbols-0221.md#sym-220670)

Комментарий исходника

```
Create a GeometryCollection from Vertex and Indices arrays
```

<a id="sym-220728"></a>

## FFleshCollection::NewFleshCollection

Plugins/Experimental/ChaosFlesh/Source/ChaosFlesh/Public/ChaosFlesh/FleshCollection.h, строка 33 · prototype

```
FFleshCollection * FFleshCollection::NewFleshCollection(const TArray<FVector> & Vertices,const TArray<FIntVector3> & SurfaceElements,const TArray<FIntVector4> & Elements,bool bReverseVertexOrder=true)
```

[Разбор связанной реализации](symbols-0221.md#sym-220668)

<a id="sym-220729"></a>

## FFleshCollection::NewFleshCollection

Plugins/Experimental/ChaosFlesh/Source/ChaosFlesh/Public/ChaosFlesh/FleshCollection.h, строка 34 · prototype

```
FFleshCollection * FFleshCollection::NewFleshCollection(const TArray<FVector> & Vertices,const TArray<FIntVector4> & Elements,const bool bReverseVertexOrder=true,const bool KeepInteriorFaces=false,const bool InvertFaces=false)
```

[Разбор связанной реализации](symbols-0221.md#sym-220669)

<a id="sym-220730"></a>

## FFleshCollection::Init

Plugins/Experimental/ChaosFlesh/Source/ChaosFlesh/Public/ChaosFlesh/FleshCollection.h, строка 35 · prototype

```
void FFleshCollection::Init(FFleshCollection * Collection,const TArray<FVector> & Vertices,const TArray<FIntVector3> & SurfaceElements,const TArray<FIntVector4> & Elements,bool bReverseVertexOrder=true)
```

[Разбор связанной реализации](symbols-0221.md#sym-220671)

<a id="sym-220731"></a>

## FFleshCollection::Construct

Plugins/Experimental/ChaosFlesh/Source/ChaosFlesh/Public/ChaosFlesh/FleshCollection.h, строка 46 · prototype

```
void FFleshCollection::Construct()
```

[Разбор связанной реализации](symbols-0221.md#sym-220667)

<a id="sym-220732"></a>

## operator <<

Plugins/Experimental/ChaosFlesh/Source/ChaosFlesh/Public/ChaosFlesh/FleshCollection.h, строка 50 · function

```
Chaos::FChaosArchive & operator <<(Chaos::FChaosArchive & Ar,FFleshCollection & Value)
```

Границы Ctags · строки 50–54

```
52 Вызывает Value.Serialize(Ar)
53 Возвращает Ar
```

<a id="sym-220733"></a>

## ChaosFlesh::GetTetFaces

Plugins/Experimental/ChaosFlesh/Source/ChaosFlesh/Public/ChaosFlesh/FleshCollectionUtility.h, строка 12 · prototype

```
void ChaosFlesh::GetTetFaces(const FIntVector4 & Tet,FIntVector3 & Face1,FIntVector3 & Face2,FIntVector3 & Face3,FIntVector3 & Face4,const bool invert=false)
```

[Разбор связанной реализации](symbols-0221.md#sym-220672)

<a id="sym-220734"></a>

## ChaosFlesh::GetSurfaceElements

Plugins/Experimental/ChaosFlesh/Source/ChaosFlesh/Public/ChaosFlesh/FleshCollectionUtility.h, строка 13 · prototype

```
void ChaosFlesh::GetSurfaceElements(const TArray<FIntVector4> & Tets,TArray<FIntVector3> & SurfaceElements,const bool KeepInteriorFaces,const bool InvertFaces=false)
```

[Разбор связанной реализации](symbols-0221.md#sym-220675)

<a id="sym-220735"></a>

## ChaosFlesh::CompactSurfaceVertices

Plugins/Experimental/ChaosFlesh/Source/ChaosFlesh/Public/ChaosFlesh/FleshCollectionUtility.h, строка 15 · prototype

```
TArray<int32> ChaosFlesh::CompactSurfaceVertices(const TArray<FVector3f> & Vertices,const TArray<FIntVector3> & SurfaceElements,TArray<FVector3f> & OutVertices,TArray<FIntVector3> & OutSurfaceElements)
```

[Разбор связанной реализации](symbols-0221.md#sym-220676)

Комментарий исходника

```
Delete vertices that are not used in SurfaceElements and returns a new-to-old vertex map.
```

<a id="sym-220736"></a>

## FTetrahedralCollection::FTetrahedralCollection

Plugins/Experimental/ChaosFlesh/Source/ChaosFlesh/Public/ChaosFlesh/TetrahedralCollection.h, строка 24 · prototype

```
FTetrahedralCollection::FTetrahedralCollection()
```

[Разбор связанной реализации](symbols-0221.md#sym-220678)

<a id="sym-220737"></a>

## FTetrahedralCollection::FTetrahedralCollection

Plugins/Experimental/ChaosFlesh/Source/ChaosFlesh/Public/ChaosFlesh/TetrahedralCollection.h, строка 25 · prototype

```
FTetrahedralCollection::FTetrahedralCollection(FTetrahedralCollection &)
```

Явное объявление · строки 25–25

```
Функция явно удалена (= delete). Использование выбранной перегрузки недопустимо.
```

<a id="sym-220738"></a>

## FTetrahedralCollection::operator =

Plugins/Experimental/ChaosFlesh/Source/ChaosFlesh/Public/ChaosFlesh/TetrahedralCollection.h, строка 26 · prototype

```
FTetrahedralCollection & FTetrahedralCollection::operator =(const FTetrahedralCollection &)
```

Явное объявление · строки 26–26

```
Оператор явно удалён. Выражение, для которого разрешение перегрузки выбирает этот оператор, недопустимо.
```

<a id="sym-220739"></a>

## FTetrahedralCollection::FTetrahedralCollection

Plugins/Experimental/ChaosFlesh/Source/ChaosFlesh/Public/ChaosFlesh/TetrahedralCollection.h, строка 27 · prototype

```
FTetrahedralCollection::FTetrahedralCollection(FTetrahedralCollection &&)
```

Явное объявление · строки 27–27

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-220740"></a>

## FTetrahedralCollection::operator =

Plugins/Experimental/ChaosFlesh/Source/ChaosFlesh/Public/ChaosFlesh/TetrahedralCollection.h, строка 28 · prototype

```
FTetrahedralCollection & FTetrahedralCollection::operator =(FTetrahedralCollection &&)
```

Явное объявление · строки 28–28

```
Оператор задан по умолчанию. Компилятор формирует соответствующую специальную операцию для полей и базовых классов по правилам C++.
```

<a id="sym-220741"></a>

## FTetrahedralCollection::NewTetrahedralCollection

Plugins/Experimental/ChaosFlesh/Source/ChaosFlesh/Public/ChaosFlesh/TetrahedralCollection.h, строка 33 · prototype

```
FTetrahedralCollection * FTetrahedralCollection::NewTetrahedralCollection(const TArray<FVector> & Vertices,const TArray<FIntVector3> & SurfaceElements,const TArray<FIntVector4> & Elements,bool bReverseVertexOrder=true)
```

[Разбор связанной реализации](symbols-0221.md#sym-220681)

Комментарий исходника

```
Create a GeometryCollection from Vertex and Indices arrays
```

<a id="sym-220742"></a>

## FTetrahedralCollection::Init

Plugins/Experimental/ChaosFlesh/Source/ChaosFlesh/Public/ChaosFlesh/TetrahedralCollection.h, строка 34 · prototype

```
void FTetrahedralCollection::Init(FTetrahedralCollection * Collection,const TArray<FVector> & Vertices,const TArray<FIntVector3> & SurfaceElements,const TArray<FIntVector4> & Elements,bool bReverseVertexOrder=true)
```

[Разбор связанной реализации](symbols-0221.md#sym-220682)

<a id="sym-220743"></a>

## FTetrahedralCollection::UpdateBoundingBox

Plugins/Experimental/ChaosFlesh/Source/ChaosFlesh/Public/ChaosFlesh/TetrahedralCollection.h, строка 36 · prototype

```
void FTetrahedralCollection::UpdateBoundingBox()
```

[Разбор связанной реализации](symbols-0221.md#sym-220683)

<a id="sym-220744"></a>

## FTetrahedralCollection::AppendCollection

Plugins/Experimental/ChaosFlesh/Source/ChaosFlesh/Public/ChaosFlesh/TetrahedralCollection.h, строка 38 · prototype

```
void FTetrahedralCollection::AppendCollection(const FTetrahedralCollection & InCollection)
```

[Разбор связанной реализации](symbols-0221.md#sym-220685)

<a id="sym-220745"></a>

## FTetrahedralCollection::AppendGeometry

Plugins/Experimental/ChaosFlesh/Source/ChaosFlesh/Public/ChaosFlesh/TetrahedralCollection.h, строка 40 · prototype

```
int32 FTetrahedralCollection::AppendGeometry(const FTetrahedralCollection & GeometryCollection,int32 MaterialIDOffset=0,bool ReindexAllMaterials=true,const FTransform & TransformRoot=FTransform::Identity)
```

[Разбор связанной реализации](symbols-0221.md#sym-220686)

<a id="sym-220746"></a>

## FTetrahedralCollection::InitIncidentElements

Plugins/Experimental/ChaosFlesh/Source/ChaosFlesh/Public/ChaosFlesh/TetrahedralCollection.h, строка 46 · prototype

```
void FTetrahedralCollection::InitIncidentElements(const int32 GeometryIndex=-1)
```

[Разбор связанной реализации](symbols-0221.md#sym-220687)

Комментарий исходника

```
Build \c IncidentElements and \c IncidentElementsLocalIndex.
\p GeometryIndex - ID of the geometry entry to restrict operation to; -1 does all.
```

<a id="sym-220747"></a>

## FTetrahedralCollection::SetDefaults

Plugins/Experimental/ChaosFlesh/Source/ChaosFlesh/Public/ChaosFlesh/TetrahedralCollection.h, строка 51 · prototype

```
void FTetrahedralCollection::SetDefaults(FName Group,uint32 StartSize,uint32 NumElements)
```

[Разбор связанной реализации](symbols-0221.md#sym-220680)

Комментарий исходника

```
SetDefaults for new entries on this collection.
```

<a id="sym-220748"></a>

## FTetrahedralCollection::ReorderElements

Plugins/Experimental/ChaosFlesh/Source/ChaosFlesh/Public/ChaosFlesh/TetrahedralCollection.h, строка 56 · prototype

```
void FTetrahedralCollection::ReorderElements(FName Group,const TArray<int32> & NewOrder)
```

[Разбор связанной реализации](symbols-0221.md#sym-220688)

Комментарий исходника

```
Reorders elements in a group. NewOrder must be the same length as the group.
```

<a id="sym-220749"></a>

## FTetrahedralCollection::ReorderTetrahedralElements

Plugins/Experimental/ChaosFlesh/Source/ChaosFlesh/Public/ChaosFlesh/TetrahedralCollection.h, строка 58 · prototype

```
void FTetrahedralCollection::ReorderTetrahedralElements(const TArray<int32> & NewOrder)
```

[Разбор связанной реализации](symbols-0221.md#sym-220689)

<a id="sym-220750"></a>

## FTetrahedralCollection::RemoveVertices

Plugins/Experimental/ChaosFlesh/Source/ChaosFlesh/Public/ChaosFlesh/TetrahedralCollection.h, строка 63 · prototype

```
void FTetrahedralCollection::RemoveVertices(const TArray<int32> & SortedVertexIndices)
```

[Разбор связанной реализации](symbols-0221.md#sym-220690)

Комментарий исходника

```
Remove selected vertices.
```

<a id="sym-220751"></a>

## FTetrahedralCollection::Construct

Plugins/Experimental/ChaosFlesh/Source/ChaosFlesh/Public/ChaosFlesh/TetrahedralCollection.h, строка 105 · prototype

```
void FTetrahedralCollection::Construct()
```

[Разбор связанной реализации](symbols-0221.md#sym-220679)

<a id="sym-220752"></a>

## FTetrahedralCollection::Append

Plugins/Experimental/ChaosFlesh/Source/ChaosFlesh/Public/ChaosFlesh/TetrahedralCollection.h, строка 107 · prototype

```
void FTetrahedralCollection::Append(const FManagedArrayCollection & InCollection)
```

[Разбор связанной реализации](symbols-0221.md#sym-220684)

<a id="sym-220753"></a>

## operator <<

Plugins/Experimental/ChaosFlesh/Source/ChaosFlesh/Public/ChaosFlesh/TetrahedralCollection.h, строка 110 · function

```
Chaos::FChaosArchive & operator <<(Chaos::FChaosArchive & Ar,FTetrahedralCollection & Value)
```

Границы Ctags · строки 110–114

```
112 Вызывает Value.Serialize(Ar)
113 Возвращает Ar
```

<a id="sym-220754"></a>

## ChaosFlesh::ExampleGeometry::UnitTetrahedron::Create

Plugins/Experimental/ChaosFlesh/Source/ChaosFlesh/Public/ChaosFlesh/TetrahedralExampleGeometry.h, строка 15 · prototype

```
TUniquePtr<FTetrahedralCollection> ChaosFlesh::ExampleGeometry::UnitTetrahedron::Create()
```

[Разбор связанной реализации](symbols-0221.md#sym-220692)

<a id="sym-220755"></a>

## RadialTetMesh

Plugins/Experimental/ChaosFlesh/Source/ChaosFlesh/Public/Meshing/ChaosFleshRadialMeshing.h, строка 5 · prototype

```
void RadialTetMesh(const FVector::FReal InnerRadius,const FVector::FReal OuterRadius,const FVector::FReal Height,const int32 RadialSample,const int32 AngularSample,const int32 VerticalSample,const FVector::FReal BulgeDistance,TArray<FIntVector4> & TetElements,TArray<FVector> & TetVertices)
```

Реализация для этой записи пока не установлена.

<a id="sym-220756"></a>

## RadialHexMesh

Plugins/Experimental/ChaosFlesh/Source/ChaosFlesh/Public/Meshing/ChaosFleshRadialMeshing.h, строка 6 · prototype

```
void RadialHexMesh(const FVector::FReal InnerRadius,const FVector::FReal OuterRadius,const FVector::FReal Height,const int32 RadialSample,const int32 AngularSample,const int32 VerticalSample,const FVector::FReal BulgeDistance,TArray<int32> & HexElements,TArray<FVector> & HexVertices)
```

Реализация для этой записи пока не установлена.

Употребления имени в той же области · [строка 10](symbols-0221.md#sym-220693)

<a id="sym-220757"></a>

## RegularHexMesh2TetMesh

Plugins/Experimental/ChaosFlesh/Source/ChaosFlesh/Public/Meshing/ChaosFleshRadialMeshing.h, строка 7 · prototype

```
void RegularHexMesh2TetMesh(const TArray<FVector> & HexVertices,const TArray<int32> & HexElements,TArray<FVector> & TetVertices,TArray<FIntVector4> & TetElements)
```

[Разбор связанной реализации](symbols-0221.md#sym-220695)

<a id="sym-220758"></a>

## ComputeHexMeshFaces

Plugins/Experimental/ChaosFlesh/Source/ChaosFlesh/Public/Meshing/ChaosFleshRadialMeshing.h, строка 8 · prototype

```
void ComputeHexMeshFaces(const TArray<int32> & HexElements,TArray<FIntVector2> & CommonFaces)
```

[Разбор связанной реализации](symbols-0221.md#sym-220696)

<a id="sym-220759"></a>

## ComputeMeshFaces

Plugins/Experimental/ChaosFlesh/Source/ChaosFlesh/Public/Meshing/ChaosFleshRadialMeshing.h, строка 11 · prototype

```
void ComputeMeshFaces(const TArray<int32> & mesh,Func1 GreaterThan,Func2 Equal,TArray<FIntVector2> & CommonFaces,Func3 GenerateFace,int32 PointsPerFace)
```

[Разбор связанной реализации](symbols-0221.md#sym-220701)

<a id="sym-220760"></a>

## GenerateHexFaceMesh

Plugins/Experimental/ChaosFlesh/Source/ChaosFlesh/Public/Meshing/ChaosFleshRadialMeshing.h, строка 12 · prototype

```
void GenerateHexFaceMesh(const TArray<int32> & HexElements,TArray<int32> & Faces)
```

[Разбор связанной реализации](symbols-0221.md#sym-220703)

<a id="sym-220761"></a>

## FConstructTetGridNode::Evaluate

Plugins/Experimental/ChaosFlesh/Source/ChaosFleshDeprecatedNodes/Private/Dataflow/ChaosFleshConstructTetGridNode.cpp, строка 16 · function

```
void FConstructTetGridNode::Evaluate(UE::Dataflow::FContext & Context,const FDataflowOutput * Out) const
```

AST · строки 16–41

```
18 Если (Out->IsA<FManagedArrayCollection>(&Collection))
20   Объявляет — TUniquePtr<FFleshCollection> InCollection(GetValue<DataType>(Context, &Collection).NewCopy<FFleshCollection>());
22   Объявляет — Chaos::TVector<int32, 3> Counts(GridCellCount[0], GridCellCount[1], GridCellCount[2]);
24   Объявляет — Chaos::TVector<double, 3> MinCorner = -.5 * GridDomain;
25   Объявляет — Chaos::TVector<double, 3> MaxCorner = .5 * GridDomain;
26   Объявляет — Chaos::TUniformGrid<double, 3> Grid(MinCorner, MaxCorner, Counts, 0);
28   Объявляет — TArray<FIntVector4> Tets;
29   Объявляет — TArray<FVector> X;
30   Вызывает Chaos::Utilities::TetMeshFromGrid<double>(Grid, Tets, X)
32   Вызывает UE_LOGF(LogChaosFlesh, Display, "TetGrid generated %d points and %d tetrahedra.", X.Num(), Tets.Num())
34   Объявляет — TArray<FIntVector3> Tris = UE::Dataflow::GetSurfaceTriangles(Tets, !bDiscardInteriorTriangles);
35   Объявляет — TUniquePtr<FTetrahedralCollection> TetCollection( FTetrahedralCollection::NewTetrahedralCollection(X, Tris, Tets));
37   Вызывает InCollection->AppendGeometry(*TetCollection.Get())
39   Вызывает SetValue<const DataType&>(Context, *InCollection, &Collection)
```

<a id="sym-220762"></a>

## FGenerateTetrahedralCollectionDataflowNodes::Evaluate

Plugins/Experimental/ChaosFlesh/Source/ChaosFleshDeprecatedNodes/Private/Dataflow/ChaosFleshCreateTetrahedralCollectionNode.cpp, строка 33 · function

```
void FGenerateTetrahedralCollectionDataflowNodes::Evaluate(UE::Dataflow::FContext & Context,const FDataflowOutput * Out) const
```

AST · строки 33–145

```
35 Если (Out->IsA<DataType>(&Collection))
37   Объявляет — TUniquePtr<FFleshCollection> InCollection(GetValue<DataType>(Context, &Collection).NewCopy<FFleshCollection>());
38   Объявляет — TObjectPtr<const UStaticMesh> InStaticMesh(GetValue<TObjectPtr<const UStaticMesh>>(Context, &StaticMesh));
39   Объявляет — TObjectPtr<const USkeletalMesh> InSkeletalMesh(FindInput(&SkeletalMesh) ? GetValue<TObjectPtr<const USkeletalMesh>>(Context, &SkeletalMesh) : nullptr);
41   Если (InStaticMesh || InSkeletalMesh)
43     Ветка препроцессора — #if WITH_EDITORONLY_DATA
44       Объявляет — UE::Geometry::FDynamicMesh3 DynamicMesh;
45       Если (InStaticMesh)
48         Объявляет — FMeshDescriptionToDynamicMesh GetSourceMesh;
49         Объявляет — bool bUsingHiResSource = InStaticMesh->IsHiResMeshDescriptionValid();
50         Объявляет — const FMeshDescription* UseSourceMeshDescription = (bUsingHiResSource) ? InStaticMesh->GetHiResMeshDescription() : InStaticMesh->GetMeshDescription(0);
52         Вызывает GetSourceMesh.Convert(UseSourceMeshDescription, DynamicMesh)
54       Иначе
54         Если (InSkeletalMesh)
57           Объявляет — constexpr int32 LODIndex = 0;
58           Объявляет — FMeshDescription SourceMesh;
59           Если (InSkeletalMesh->HasMeshDescription(LODIndex))
61             Вызывает InSkeletalMesh->CloneMeshDescription(LODIndex, SourceMesh)
63           Объявляет — FMeshDescriptionToDynamicMesh Converter;
64           Вызывает Converter.Convert(&SourceMesh, DynamicMesh)
67       Если (!bComputeByComponent)
69         Если (Method == TetMeshingMethod::IsoStuffing)
71           Вызывает EvaluateIsoStuffing(Context, InCollection, DynamicMesh)
73         Иначе
73           Если (Method == TetMeshingMethod::TetWild)
75             Вызывает EvaluateTetWild(Context, InCollection, DynamicMesh)
77           Иначе
79             Вызывает ensureMsgf(false, TEXT("FGenerateTetrahedralCollectionDataflowNodes unsupported Method."))
82       Иначе
84         Объявляет — TArray<TArray<int32>> ConnectedComponents;
86         Объявляет — TArray<FIntVector3> Faces;
87         Вызывает Faces.SetNum(DynamicMesh.TriangleCount())
88         Цикл — for (int32 i = 0; i < DynamicMesh.TriangleCount(); ++i)
90           Записывает в Faces[i] значение FIntVector3(DynamicMesh.GetTriangle(i))
92         Вызывает Chaos::Utilities::FindConnectedRegions(Faces, ConnectedComponents)
93         Объявляет — TArray<TUniquePtr<FFleshCollection>> CollectionBuffer;
94         Цикл — for (int32 i = 0; i < ConnectedComponents.Num(); i++)
96           Вызывает CollectionBuffer.Add(TUniquePtr<FFleshCollection>(new FFleshCollection()))
99         Вызывает ParallelFor(ConnectedComponents.Num(), [&](int32 i) { UE::Geometry::FDynamicMesh3 ComponentDynamicMesh; TArray<FIntVector3> ComponentFaces; ComponentFaces.SetNum(ConnectedComponents[i].Num()); for (FVector V : DynamicMesh.VerticesItr()) { ComponentDynamicMesh.AppendVertex(V); } for (int32 j = 0; j < ConnectedComponents[i].Num(); j++) { int32 ElementIndex = ConnectedComponents[i][j]; for (int32 ie = 0; ie < 3; ie++) { ComponentDynamicMesh.AppendTriangle(Faces[ElementIndex][0], Faces[ElementIndex][1], Faces[ElementIndex][2]); } } ComponentDynamicMesh.CompactInPlace(); if (Method == TetMeshingMethod::IsoStuffing) { EvaluateIsoStuffing(Context, CollectionBuffer[i], ComponentDynamicMesh); } else if (Method == TetMeshingMethod::TetWild) { EvaluateTetWild(Context, CollectionBuffer[i], ComponentDynamicMesh); } })
126         Цикл — for (int32 i = 0; i < ConnectedComponents.Num(); i++)
128           Если (CollectionBuffer[i]->NumElements(FGeometryCollection::VerticesGroup))
130             Объявляет — TSet<int32> VertexToDeleteSet;
131             Вызывает GeometryCollectionAlgo::ComputeStaleVertices(CollectionBuffer[i].Get(), VertexToDeleteSet)
132             Объявляет — TArray<int32> SortedVertices = VertexToDeleteSet.Array();
132             Вызывает SortedVertices.Sort()
133             Если (VertexToDeleteSet.Num())
133               Вызывает CollectionBuffer[i]->RemoveElements(FGeometryCollection::VerticesGroup, SortedVertices)
135             Объявляет — int32 GeomIndex = InCollection->AppendGeometry(*CollectionBuffer[i].Get());
139       Ветка препроцессора — #else
140         Вызывает ensureMsgf(false, TEXT("FGenerateTetrahedralCollectionDataflowNodes is an editor only node."))
143   Вызывает SetValue<const DataType&>(Context, *InCollection, &Collection)
```

<a id="sym-220763"></a>

## FGenerateTetrahedralCollectionDataflowNodes::Evaluate::__anone959c10d0102

Plugins/Experimental/ChaosFlesh/Source/ChaosFleshDeprecatedNodes/Private/Dataflow/ChaosFleshCreateTetrahedralCollectionNode.cpp, строка 100 · function

```
FGenerateTetrahedralCollectionDataflowNodes::Evaluate::__anone959c10d0102(int32 i)
```

Лямбда AST · строки 100–125

```
99 Захват лямбды — [&]
101 Объявляет — UE::Geometry::FDynamicMesh3 ComponentDynamicMesh;
102 Объявляет — TArray<FIntVector3> ComponentFaces;
103 Вызывает ComponentFaces.SetNum(ConnectedComponents[i].Num())
104 Перебор — for (FVector V : DynamicMesh.VerticesItr())
106   Вызывает ComponentDynamicMesh.AppendVertex(V)
108 Цикл — for (int32 j = 0; j < ConnectedComponents[i].Num(); j++)
110   Объявляет — int32 ElementIndex = ConnectedComponents[i][j];
111   Цикл — for (int32 ie = 0; ie < 3; ie++)
113     Вызывает ComponentDynamicMesh.AppendTriangle(Faces[ElementIndex][0], Faces[ElementIndex][1], Faces[ElementIndex][2])
116 Вызывает ComponentDynamicMesh.CompactInPlace()
117 Если (Method == TetMeshingMethod::IsoStuffing)
119   Вызывает EvaluateIsoStuffing(Context, CollectionBuffer[i], ComponentDynamicMesh)
121 Иначе
121   Если (Method == TetMeshingMethod::TetWild)
123     Вызывает EvaluateTetWild(Context, CollectionBuffer[i], ComponentDynamicMesh)
```

<a id="sym-220764"></a>

## FGenerateTetrahedralCollectionDataflowNodes::EvaluateIsoStuffing

Plugins/Experimental/ChaosFlesh/Source/ChaosFleshDeprecatedNodes/Private/Dataflow/ChaosFleshCreateTetrahedralCollectionNode.cpp, строка 147 · function

```
void FGenerateTetrahedralCollectionDataflowNodes::EvaluateIsoStuffing(UE::Dataflow::FContext & Context,TUniquePtr<FFleshCollection> & InCollection,const UE::Geometry::FDynamicMesh3 & DynamicMesh) const
```

AST · строки 147–202

```
152 Ветка препроцессора — #if WITH_EDITORONLY_DATA
153   Если (NumCells > 0 && (-.5 <= OffsetPercent && OffsetPercent <= 0.5))
156     Объявляет — UE::Geometry::TIsosurfaceStuffing<double> IsosurfaceStuffing;
157     Объявляет — UE::Geometry::FDynamicMeshAABBTree3 Spatial(&DynamicMesh);
158     Объявляет — UE::Geometry::TFastWindingTree<UE::Geometry::FDynamicMesh3> FastWinding(&Spatial);
159     Объявляет — UE::Geometry::FAxisAlignedBox3d Bounds = Spatial.GetBoundingBox();
160     Записывает в IsosurfaceStuffing.Bounds значение FBox(Bounds)
161     Объявляет — double CellSize = Bounds.MaxDim() / NumCells;
162     Записывает в IsosurfaceStuffing.CellSize значение CellSize
163     Записывает в IsosurfaceStuffing.IsoValue значение .5 + OffsetPercent
164     Записывает в IsosurfaceStuffing.Implicit значение [&FastWinding, &Spatial](FVector3d Pos) { FVector3d Nearest = Spatial.FindNearestPoint(Pos); double WindingSign = FastWinding.FastWindingNumber(Pos) - .5; return FVector3d::Distance(Nearest, Pos) * FMathd::SignNonZero(WindingSign); }
171     Вызывает UE_LOGF(LogChaosFlesh, Display, "Generating tet mesh via IsoStuffing...")
172     Вызывает IsosurfaceStuffing.Generate()
173     Если (IsosurfaceStuffing.Tets.Num() > 0)
175       Объявляет — TArray<FVector> Vertices;
175       Вызывает Vertices.SetNumUninitialized(IsosurfaceStuffing.Vertices.Num())
176       Объявляет — TArray<FIntVector4> Elements;
176       Вызывает Elements.SetNumUninitialized(IsosurfaceStuffing.Tets.Num())
177       Объявляет — TArray<FIntVector3> SurfaceElements = UE::Dataflow::GetSurfaceTriangles(IsosurfaceStuffing.Tets, !bDiscardInteriorTriangles);
179       Цикл — for (int32 Tdx = 0; Tdx < IsosurfaceStuffing.Tets.Num(); ++Tdx)
181         Записывает в Elements[Tdx] значение IsosurfaceStuffing.Tets[Tdx]
183       Цикл — for (int32 Vdx = 0; Vdx < IsosurfaceStuffing.Vertices.Num(); ++Vdx)
185         Записывает в Vertices[Vdx] значение IsosurfaceStuffing.Vertices[Vdx]
188       Объявляет — TUniquePtr<FTetrahedralCollection> TetCollection(FTetrahedralCollection::NewTetrahedralCollection(Vertices, SurfaceElements, Elements));
189       Вызывает InCollection->AppendGeometry(*TetCollection.Get())
191       Вызывает UE_LOGF(LogChaosFlesh, Display, "Generated tet mesh via IsoStuffing, num vertices: %d num tets: %d", Vertices.Num(), Elements.Num())
194     Иначе
196       Вызывает UE_LOGF(LogChaosFlesh, Warning, "IsoStuffing produced 0 tetrahedra.")
199   Ветка препроцессора — #else
200     Вызывает ensureMsgf(false, TEXT("FGenerateTetrahedralCollectionDataflowNodes is an editor only node."))
```

<a id="sym-220765"></a>

## FGenerateTetrahedralCollectionDataflowNodes::EvaluateIsoStuffing::__anone959c10d0202

Plugins/Experimental/ChaosFlesh/Source/ChaosFleshDeprecatedNodes/Private/Dataflow/ChaosFleshCreateTetrahedralCollectionNode.cpp, строка 165 · function

```
FGenerateTetrahedralCollectionDataflowNodes::EvaluateIsoStuffing::__anone959c10d0202(FVector3d Pos)
```

Лямбда AST · строки 165–169

```
164 Захват лямбды — [&FastWinding, &Spatial]
166 Объявляет — FVector3d Nearest = Spatial.FindNearestPoint(Pos);
167 Объявляет — double WindingSign = FastWinding.FastWindingNumber(Pos) - .5;
168 Возвращает FVector3d::Distance(Nearest, Pos) * FMathd::SignNonZero(WindingSign)
```

<a id="sym-220766"></a>

## FGenerateTetrahedralCollectionDataflowNodes::EvaluateTetWild

Plugins/Experimental/ChaosFlesh/Source/ChaosFleshDeprecatedNodes/Private/Dataflow/ChaosFleshCreateTetrahedralCollectionNode.cpp, строка 204 · function

```
void FGenerateTetrahedralCollectionDataflowNodes::EvaluateTetWild(UE::Dataflow::FContext & Context,TUniquePtr<FFleshCollection> & InCollection,const UE::Geometry::FDynamicMesh3 & DynamicMesh) const
```

AST · строки 204–259

```
209 Ветка препроцессора — #if WITH_EDITORONLY_DATA
210   Если (/* placeholder for conditions for exec */true)
213     Объявляет — TArray<FVector> Verts;
214     Объявляет — TArray<FIntVector3> Tris;
215     Перебор — for (FVector V : DynamicMesh.VerticesItr())
217       Вызывает Verts.Add(V)
219     Перебор — for (UE::Geometry::FIndex3i Tri : DynamicMesh.TrianglesItr())
221       Вызывает Tris.Emplace(Tri.A, Tri.B, Tri.C)
225     Объявляет — UE::Geometry::FTetWild::FTetMeshParameters Params;
226     Записывает в Params.bCoarsen значение bCoarsen
227     Записывает в Params.bExtractManifoldBoundarySurface значение bExtractManifoldBoundarySurface
228     Записывает в Params.bSkipSimplification значение bSkipSimplification
230     Записывает в Params.EpsRel значение EpsRel
231     Записывает в Params.MaxIts значение MaxIterations
232     Записывает в Params.StopEnergy значение StopEnergy
233     Записывает в Params.IdealEdgeLengthRel значение IdealEdgeLengthRel
235     Записывает в Params.bInvertOutputTets значение bInvertOutputTets
237     Объявляет — TArray<FVector> TetVerts;
238     Объявляет — TArray<FIntVector4> Tets;
239     Объявляет — FProgressCancel Progress;
240     Вызывает UE_LOGF(LogChaosFlesh, Display,"Generating tet mesh via TetWild...")
241     Если (UE::Geometry::FTetWild::ComputeTetMesh(Params, Verts, Tris, TetVerts, Tets, &Progress))
243       Объявляет — TArray<FIntVector3> SurfaceElements = UE::Dataflow::GetSurfaceTriangles(Tets, !bDiscardInteriorTriangles);
244       Объявляет — TUniquePtr<FTetrahedralCollection> TetCollection(FTetrahedralCollection::NewTetrahedralCollection(TetVerts, SurfaceElements, Tets));
245       Вызывает InCollection->AppendGeometry(*TetCollection.Get())
247       Вызывает UE_LOGF(LogChaosFlesh, Display, "Generated tet mesh via TetWild, num vertices: %d num tets: %d", TetVerts.Num(), Tets.Num())
250     Иначе
252       Вызывает UE_LOGF(LogChaosFlesh, Error, "TetWild tetrahedral mesh generation failed.")
256   Ветка препроцессора — #else
257     Вызывает ensureMsgf(false, TEXT("FGenerateTetrahedralCollectionDataflowNodes is an editor only node."))
```

<a id="sym-220767"></a>

## IChaosFleshDeprecatedNodesPlugin::StartupModule

Plugins/Experimental/ChaosFlesh/Source/ChaosFleshDeprecatedNodes/Private/Dataflow/ChaosFleshDeprecatedNodesPlugin.cpp, строка 15 · function

```
void IChaosFleshDeprecatedNodesPlugin::StartupModule()
```

AST · строки 15–22

```
17 Вызывает UE::Dataflow::RegisterChaosFleshImportGEONodes()
18 Вызывает DATAFLOW_NODE_REGISTER_CREATION_FACTORY(FGenerateTetrahedralCollectionDataflowNodes)
19 Вызывает DATAFLOW_NODE_REGISTER_CREATION_FACTORY(FConstructTetGridNode)
20 Вызывает DATAFLOW_NODE_REGISTER_CREATION_FACTORY(FKinematicOriginInsertionInitializationDataflowNode)
21 Вызывает DATAFLOW_NODE_REGISTER_CREATION_FACTORY(FKinematicTetrahedralBindingsDataflowNode)
```

<a id="sym-220768"></a>

## IChaosFleshDeprecatedNodesPlugin::ShutdownModule

Plugins/Experimental/ChaosFlesh/Source/ChaosFleshDeprecatedNodes/Private/Dataflow/ChaosFleshDeprecatedNodesPlugin.cpp, строка 24 · function

```
void IChaosFleshDeprecatedNodesPlugin::ShutdownModule()
```

AST · строки 24–26

```
25 Пустое тело функции.
```

<a id="sym-220769"></a>

## DEFINE_LOG_CATEGORY

Plugins/Experimental/ChaosFlesh/Source/ChaosFleshDeprecatedNodes/Private/Dataflow/ChaosFleshImportGEO.cpp, строка 14 · prototype

```
DEFINE_LOG_CATEGORY(LogImportGEO)
```

[Одноимённые определения макроса](macros.md#macro-422)

<a id="sym-220770"></a>

## UE::Dataflow::RegisterChaosFleshImportGEONodes

Plugins/Experimental/ChaosFlesh/Source/ChaosFleshDeprecatedNodes/Private/Dataflow/ChaosFleshImportGEO.cpp, строка 18 · function

```
void UE::Dataflow::RegisterChaosFleshImportGEONodes()
```

AST · строки 18–24

```
20 Вызывает DATAFLOW_NODE_REGISTER_CREATION_FACTORY(FImportGEO)
21 Вызывает DATAFLOW_NODE_REGISTER_CREATION_FACTORY(FExtractGEOInt)
22 Вызывает DATAFLOW_NODE_REGISTER_CREATION_FACTORY(FExtractGEOIntVector)
23 Вызывает DATAFLOW_NODE_REGISTER_CREATION_FACTORY(FExtractGEOFloatVector)
```

<a id="sym-220771"></a>

## FExtractGEOInt::Evaluate

Plugins/Experimental/ChaosFlesh/Source/ChaosFleshDeprecatedNodes/Private/Dataflow/ChaosFleshImportGEO.cpp, строка 33 · function

```
void FExtractGEOInt::Evaluate(UE::Dataflow::FContext & Context,const FDataflowOutput * Out) const
```

AST · строки 33–45

```
35 Если (Out->IsA<int32>(&Value))
37   Объявляет — const FGEOMapStringInt& Values = GetValue<FGEOMapStringInt>(Context, &IntVars);
38   Объявляет — const FString& TargetName = VarName;
39   Если (Values.IntVars.Contains(TargetName))
41     Объявляет — int32 OutValue = *Values.IntVars.Find(TargetName);
42     Вызывает SetValue<int32>(Context, MoveTemp(OutValue), &Value)
```

<a id="sym-220772"></a>

## FExtractGEOIntVector::Evaluate

Plugins/Experimental/ChaosFlesh/Source/ChaosFleshDeprecatedNodes/Private/Dataflow/ChaosFleshImportGEO.cpp, строка 48 · function

```
void FExtractGEOIntVector::Evaluate(UE::Dataflow::FContext & Context,const FDataflowOutput * Out) const
```

AST · строки 48–60

```
50 Если (Out->IsA<TArray<int32>>(&Value))
52   Объявляет — const FGEOMapStringArrayInt& Values = GetValue<FGEOMapStringArrayInt>(Context, &IntVectorVars);
53   Объявляет — const FString& TargetName = VarName;
54   Если (Values.IntVectorVars.Contains(TargetName))
56     Объявляет — TArray<int32> OutValue = *Values.IntVectorVars.Find(TargetName);
57     Вызывает SetValue<TArray<int32>>(Context, MoveTemp(OutValue), &Value)
```

<a id="sym-220773"></a>

## FExtractGEOFloatVector::Evaluate

Plugins/Experimental/ChaosFlesh/Source/ChaosFleshDeprecatedNodes/Private/Dataflow/ChaosFleshImportGEO.cpp, строка 63 · function

```
void FExtractGEOFloatVector::Evaluate(UE::Dataflow::FContext & Context,const FDataflowOutput * Out) const
```

AST · строки 63–75

```
65 Если (Out->IsA<TArray<float>>(&Value))
67   Объявляет — const FGEOMapStringArrayFloat& Values = GetValue<FGEOMapStringArrayFloat>(Context, &FloatVectorVars);
68   Объявляет — const FString& TargetName = VarName;
69   Если (Values.FloatVectorVars.Contains(TargetName))
71     Объявляет — TArray<float> OutValue = *Values.FloatVectorVars.Find(TargetName);
72     Вызывает SetValue<TArray<float>>(Context, MoveTemp(OutValue), &Value)
```

<a id="sym-220774"></a>

## FImportGEO::ReadGEOFile

Plugins/Experimental/ChaosFlesh/Source/ChaosFleshDeprecatedNodes/Private/Dataflow/ChaosFleshImportGEO.cpp, строка 82 · function

```
bool FImportGEO::ReadGEOFile(const bool PrintStats) const
```

AST · строки 82–177

```
84 Ветка препроцессора — #if WITH_EDITOR
85   Если (!FPaths::FileExists(Filename.FilePath))
87     Вызывает UE_LOGF(LogImportGEO, Error, "'%ls' cannot find GEO file: '%ls'", *GetName().ToString(), *Filename.FilePath)
89     Возвращает false
92   Объявляет — FPlatformFileManager& FileManager = FPlatformFileManager::Get();
93   Объявляет — IPlatformFile& PlatformFile = FileManager.GetPlatformFile();
94   Если (FilePath == Filename.FilePath)
96     Объявляет — FDateTime CurrModTime = PlatformFile.GetTimeStamp(*FilePath);
97     Если (FileModTime == CurrModTime)
99       Возвращает true
103   Вызывает IntVars.Empty()
104   Вызывает IntVectorVars.Empty()
105   Вызывает FloatVectorVars.Empty()
106   Вызывает IndexedStringVars.Empty()
108   Объявляет — std::string filestr(TCHAR_TO_ANSI(*Filename.FilePath));
109   Объявляет — std::string errlog;
110   Объявляет — std::stringstream out(errlog);
111   Если (!ChaosFlesh::ReadGEO(filestr, IntVars, IntVectorVars, FloatVectorVars, IndexedStringVars, &out))
113     Объявляет — FString Tmp(ANSI_TO_TCHAR(errlog.c_str()));
114     Вызывает UE_LOGF(LogImportGEO, Error, "'%ls' - Failed to read GEO file '%ls'; log:\n%ls", *GetName().ToString(), *Filename.FilePath, *Tmp)
116     Возвращает false
119   Записывает в FilePath значение Filename.FilePath
120   Записывает в FileModTime значение PlatformFile.GetTimeStamp(*FilePath)
122   Если (PrintStats)
124     Объявляет — FString OutStr = FString::Format(TEXT("'{0}' - GEO file '{1}' contents:\n"), { *GetName().ToString(), *Filename.FilePath });
125     Обновляет OutStr операцией += с FString::Format(TEXT("    Int variables: ({})\n"), { IntVars.Num() })
127     Объявляет — int32 i = 1;
128     Цикл — for (TMap<FString, int32>::TConstIterator It = IntVars.CreateConstIterator(); It; ++It, ++i)
130       Обновляет OutStr операцией += с FString::Format(TEXT("        {0}: '{1}'\n"), { i, *It.Key() })
133     Обновляет OutStr операцией += с FString::Format(TEXT("    Int vector variables: ({0})\n"), { IntVectorVars.Num() })
135     Объявляет — int32 i = 1;
136     Цикл — for (TMap<FString, TArray<int32>>::TConstIterator It = IntVectorVars.CreateConstIterator(); It; ++It, ++i)
138       Обновляет OutStr операцией += с FString::Format(TEXT("        {0}: '{1}', Num = {2}\n"), { i, *It.Key(), It.Value().Num() })
141     Обновляет OutStr операцией += с FString::Format(TEXT("    Float vector variables: ({0})\n"), { FloatVectorVars.Num() })
143     Объявляет — int32 i = 1;
144     Цикл — for (TMap<FString, TArray<float>>::TConstIterator It = FloatVectorVars.CreateConstIterator(); It; ++It, ++i)
146       Обновляет OutStr операцией += с FString::Format(TEXT("        {0}: '{1}', Num = {2}\n"), { i, *It.Key(), It.Value().Num() })
170     Вызывает UE_LOGF(LogImportGEO, Log, "%ls", *OutStr)
172   Возвращает true
173   Ветка препроцессора — #else // WITH_EDITOR
174     Вызывает UE_LOGF(LogImportGEO, Error, "ImportGEO node '%ls' is not available on this platform.", *GetName().ToString())
175     Возвращает false
```

<a id="sym-220775"></a>

## FImportGEO::Evaluate

Plugins/Experimental/ChaosFlesh/Source/ChaosFleshDeprecatedNodes/Private/Dataflow/ChaosFleshImportGEO.cpp, строка 180 · function

```
void FImportGEO::Evaluate(UE::Dataflow::FContext & Context,const FDataflowOutput * Out) const
```

AST · строки 180–276

```
184 Если (Out->IsA<FManagedArrayCollection>(&Collection))
186   Объявляет — TUniquePtr<FFleshCollection> InCollection(GetValue<FManagedArrayCollection>(Context, &Collection).NewCopy<FFleshCollection>());
188   Если (!ReadGEOFile())
190     Завершает вызов без значения
197   Если (bImportTetrahedronMesh)
199     Объявляет — TArray<FVector> Vertices;
200     Объявляет — TArray<FIntVector4> Elements;
202     Объявляет — auto FvIt = FloatVectorVars.Find("position");
203     Если (FvIt == nullptr)
204       Записывает в FvIt значение FloatVectorVars.Find("P")
205     Если (FvIt != nullptr)
207       Объявляет — const TArray<float>& Coords = *FvIt;
208       Вызывает Vertices.Reserve(Coords.Num() / 3)
209       Цикл — for (size_t i = 0; i < Coords.Num(); i += 3)
211         Объявляет — FVector pt;
212         Цикл — for (size_t j = 0; j < 3; j++)
213           Записывает в pt[j] значение Coords[i + j]
214         Вызывает Vertices.Add(pt)
217     Вызывает UE_LOGF(LogImportGEO, Display, "Got %d points.", Vertices.Num())
219     Объявляет — auto IvIt = IntVectorVars.Find("pointref.indices");
220     Если (IvIt != nullptr)
222       Объявляет — auto iIt = IntVars.Find("Tetrahedron_run:startvertex");
223       Объявляет — int32 StartIndex = iIt == nullptr ? 0 : *iIt;
225       Записывает в iIt значение IntVars.Find("Tetrahedron_run:nprimitives")
226       Объявляет — int32 NumTets = iIt == nullptr ? -1 : *iIt;
228       Вызывает UE_LOGF(LogImportGEO, Display, "Tet start index: %d num tets: %d", StartIndex, NumTets)
230       Объявляет — const TArray<int32>& Indices = *IvIt;
231       Вызывает Elements.Reserve(Indices.Num() / 4)
232       Объявляет — size_t stopIndex = NumTets != -1 ? StartIndex + NumTets * 4 : Indices.Num();
233       Цикл — for (size_t i = StartIndex; i < stopIndex; i += 4)
235         Объявляет — FIntVector4 tet;
236         Цикл — for (size_t j = 0; j < 4; j++)
237           Записывает в tet[j] значение Indices[i + j]
238         Вызывает Elements.Add(tet)
240       Вызывает UE_LOGF(LogImportGEO, Display, "Got %d tets.", Elements.Num())
243     Если (Vertices.Num() && Elements.Num())
245       Объявляет — TArray<FIntVector3> SurfaceElements = UE::Dataflow::GetSurfaceTriangles(Elements, !bDiscardInteriorTriangles);
246       Объявляет — TUniquePtr<FTetrahedralCollection> OBJCollection( FTetrahedralCollection::NewTetrahedralCollection(Vertices, SurfaceElements, Elements));
248       Вызывает InCollection->AppendGeometry(*OBJCollection.Get())
250       Вызывает SetValue<const FManagedArrayCollection&>(Context, *InCollection, &Collection)
252       Вызывает UE_LOGF(LogImportGEO, Log, "'%ls' - Authored tetrahedral mesh of %d vertices and %d tetrahedra", *GetName().ToString(), Vertices.Num(), Elements.Num())
258 Иначе
258   Если (Out->IsA<FGEOMapStringInt>(&IntVarsOutput))
260     Объявляет — FGEOMapStringInt Value;
261     Записывает в Value.IntVars значение IntVars
262     Вызывает SetValue<const FGEOMapStringInt&>(Context, Value, &IntVarsOutput)
264   Иначе
264     Если (Out->IsA<FGEOMapStringArrayInt>(&IntVectorVarsOutput))
266       Объявляет — FGEOMapStringArrayInt Value;
267       Записывает в Value.IntVectorVars значение IntVectorVars
268       Вызывает SetValue<const FGEOMapStringArrayInt&>(Context, Value, &IntVectorVarsOutput)
270     Иначе
270       Если (Out->IsA<FGEOMapStringArrayFloat>(&FloatVectorVarsOutput))
272         Объявляет — FGEOMapStringArrayFloat Value;
273         Записывает в Value.FloatVectorVars значение FloatVectorVars
274         Вызывает SetValue<const FGEOMapStringArrayFloat&>(Context, Value, &FloatVectorVarsOutput)
```

<a id="sym-220776"></a>

## FKinematicOriginInsertionInitializationDataflowNode::Evaluate

Plugins/Experimental/ChaosFlesh/Source/ChaosFleshDeprecatedNodes/Private/Dataflow/ChaosFleshKinematicOriginInsertionInitializationNode.cpp, строка 14 · function

```
void FKinematicOriginInsertionInitializationDataflowNode::Evaluate(UE::Dataflow::FContext & Context,const FDataflowOutput * Out) const
```

AST · строки 14–137

```
16 Если (Out->IsA<DataType>(&Collection))
18   Объявляет — DataType InCollection = GetValue<DataType>(Context, &Collection);
20   Если (TManagedArray<FVector3f>* Vertices = InCollection.FindAttribute<FVector3f>("Vertex", FGeometryCollection::VerticesGroup))
22     Если (FindInput(&OriginVertexIndicesIn) && FindInput(&OriginVertexIndicesIn)->GetConnection() && FindInput(&InsertionVertexIndicesIn) && FindInput(&InsertionVertexIndicesIn)->GetConnection())
24       Объявляет — TArray<int32> BoundVerts;
25       Объявляет — TArray<float> BoundWeights;
27       Перебор — for (int32 SelectionIndex : GetValue<TArray<int32>>(Context, &OriginVertexIndicesIn))
29         Если (0 <= SelectionIndex && SelectionIndex < Vertices->Num())
31           Вызывает BoundVerts.Add(SelectionIndex)
34       Перебор — for (int32 SelectionIndex : GetValue<TArray<int32>>(Context, &InsertionVertexIndicesIn))
36         Если (0 <= SelectionIndex && SelectionIndex < Vertices->Num())
38           Вызывает BoundVerts.Add(SelectionIndex)
41       Если (TObjectPtr<USkeletalMesh> BoneSkeletalMesh = GetValue<TObjectPtr<USkeletalMesh>>(Context, &BoneSkeletalMeshIn))
43         Объявляет — FSkeletalMeshRenderData* RenderData = BoneSkeletalMesh->GetResourceForRendering();
44         Если (RenderData->LODRenderData.Num())
47           Объявляет — FSkeletalMeshLODRenderData* LODRenderData = &RenderData->LODRenderData[0];
48           Объявляет — const FPositionVertexBuffer& PositionVertexBuffer = LODRenderData->StaticVertexBuffers.PositionVertexBuffer;
51           Объявляет — const FSkinWeightVertexBuffer* SkinWeightVertexBuffer = LODRenderData->GetSkinWeightVertexBuffer();
52           Объявляет — const int32 MaxBoneInfluences = SkinWeightVertexBuffer->GetMaxBoneInfluences();
53           Объявляет — TArray<FTransform> ComponentPose;
54           Вызывает UE::Dataflow::Animation::GlobalTransforms(BoneSkeletalMesh->GetRefSkeleton(), ComponentPose)
55           Объявляет — TArray<TArray<int32>> BoneBoundVerts;
56           Объявляет — TArray<TArray<float>> BoneBoundWeights;
57           Вызывает BoneBoundVerts.SetNum(ComponentPose.Num())
58           Вызывает BoneBoundWeights.SetNum(ComponentPose.Num())
59           Если (!PositionVertexBuffer.GetNumVertices())
61             Завершает вызов без значения
63           Объявляет — auto DoubleVert = [](FVector3f V) { return FVector3d(V.X, V.Y, V.Z); };
64           Цикл — for (int32 i = 0; i < BoundVerts.Num(); i++)
66             Объявляет — int ClosestPointIndex = 0;
67             Объявляет — double MinDistance = DBL_MAX;
68             Цикл — for (uint32 j = 0; j < PositionVertexBuffer.GetNumVertices(); j++)
70               Объявляет — const FVector3f& Pos = PositionVertexBuffer.VertexPosition(j);
71               Объявляет — double Distance = FVector::Distance(DoubleVert((*Vertices)[BoundVerts[i]]), DoubleVert(Pos));
72               Если (Distance < MinDistance)
74                 Записывает в ClosestPointIndex значение j
75                 Записывает в MinDistance значение Distance
78             Объявляет — int32 SectionIndex;
79             Объявляет — int32 VertIndex;
80             Вызывает LODRenderData->GetSectionFromVertexIndex(ClosestPointIndex, SectionIndex, VertIndex)
82             Вызывает check(SectionIndex < LODRenderData->RenderSections.Num())
83             Объявляет — const FSkelMeshRenderSection& Section = LODRenderData->RenderSections[SectionIndex];
84             Объявляет — int32 BufferVertIndex = Section.GetVertexBufferIndex() + VertIndex;
85             Цикл — for (int32 InfluenceIndex = 0; InfluenceIndex < MaxBoneInfluences; InfluenceIndex++)
87               Объявляет — const int32 BoneIndex = Section.BoneMap[SkinWeightVertexBuffer->GetBoneIndex(BufferVertIndex, InfluenceIndex)];
88               Объявляет — const float Weight = (float)SkinWeightVertexBuffer->GetBoneWeight(BufferVertIndex, InfluenceIndex) * UE::AnimationCore::InvMaxRawBoneWeightFloat;
89               Если (Weight > float(0) && 0 <= BoneIndex && BoneIndex < ComponentPose.Num())
91                 Объявляет — FString BoneName = BoneSkeletalMesh->GetRefSkeleton().GetBoneName(BoneIndex).ToString();
92                 Вызывает BoneBoundVerts[BoneIndex].Add(BoundVerts[i])
93                 Вызывает BoneBoundWeights[BoneIndex].Add(Weight)
97           Цикл — for (int32 BoneIndex = 0; BoneIndex < ComponentPose.Num(); ++BoneIndex)
99             Если (BoneBoundVerts[BoneIndex].Num())
101               Объявляет — FString BoneName = BoneSkeletalMesh->GetRefSkeleton().GetBoneName(BoneIndex).ToString();
103               Операция — typedef GeometryCollection::Facades::FKinematicBindingFacade FKinematics;
104               Объявляет — FKinematics Kinematics(InCollection);
104               Вызывает Kinematics.DefineSchema()
105               Если (Kinematics.IsValid())
107                 Объявляет — FKinematics::FBindingKey Binding = Kinematics.SetBoneBindings(BoneIndex, BoneBoundVerts[BoneIndex], BoneBoundWeights[BoneIndex]);
108                 Объявляет — TManagedArray<TArray<FVector3f>>& LocalPos = InCollection.AddAttribute<TArray<FVector3f>>("LocalPosition", Binding.GroupName);
109                 Вызывает Kinematics.AddKinematicBinding(Binding)
111                 Объявляет — auto FloatVert = [](FVector3d V) { return FVector3f(V.X, V.Y, V.Z); };
112                 Вызывает LocalPos[Binding.Index].SetNum(BoneBoundVerts[BoneIndex].Num())
113                 Цикл — for (int32 i = 0; i < BoneBoundVerts[BoneIndex].Num(); i++)
115                   Объявляет — FVector3f Temp = (*Vertices)[BoneBoundVerts[BoneIndex][i]];
116                   Записывает в LocalPos[Binding.Index][i] значение FloatVert(ComponentPose[BoneIndex].InverseTransformPosition(DoubleVert(Temp)))
121           Вызывает GeometryCollection::Facades::FVertexBoneWeightsFacade(InCollection).AddBoneWeightsFromKinematicBindings()
124       Иначе
126         Если (BoundVerts.Num())
128           Вызывает BoundWeights.Init(1.0, BoundVerts.Num())
129           Объявляет — GeometryCollection::Facades::FKinematicBindingFacade Kinematics(InCollection);
130           Вызывает Kinematics.AddKinematicBinding(Kinematics.SetBoneBindings(INDEX_NONE, BoundVerts, BoundWeights))
135   Вызывает SetValue(Context, MoveTemp(InCollection), &Collection)
```

<a id="sym-220777"></a>

## FKinematicOriginInsertionInitializationDataflowNode::Evaluate::__anon5ab43c9d0102

Plugins/Experimental/ChaosFlesh/Source/ChaosFleshDeprecatedNodes/Private/Dataflow/ChaosFleshKinematicOriginInsertionInitializationNode.cpp, строка 63 · function

```
FKinematicOriginInsertionInitializationDataflowNode::Evaluate::__anon5ab43c9d0102(FVector3f V)
```

Лямбда AST · строки 63–63

```
63 Захват лямбды — []
63 Возвращает FVector3d(V.X, V.Y, V.Z)
```

<a id="sym-220778"></a>

## FKinematicOriginInsertionInitializationDataflowNode::Evaluate::__anon5ab43c9d0202

Plugins/Experimental/ChaosFlesh/Source/ChaosFleshDeprecatedNodes/Private/Dataflow/ChaosFleshKinematicOriginInsertionInitializationNode.cpp, строка 111 · function

```
FKinematicOriginInsertionInitializationDataflowNode::Evaluate::__anon5ab43c9d0202(FVector3d V)
```

Лямбда AST · строки 111–111

```
111 Захват лямбды — []
111 Возвращает FVector3f(V.X, V.Y, V.Z)
```

<a id="sym-220779"></a>

## FKinematicTetrahedralBindingsDataflowNode::Evaluate

Plugins/Experimental/ChaosFlesh/Source/ChaosFleshDeprecatedNodes/Private/Dataflow/ChaosFleshKinematicTetrahedralConstraintNode.cpp, строка 13 · function

```
void FKinematicTetrahedralBindingsDataflowNode::Evaluate(UE::Dataflow::FContext & Context,const FDataflowOutput * Out) const
```

AST · строки 13–122

```
15 Если (Out->IsA<DataType>(&Collection))
17   Объявляет — DataType InCollection = GetValue<DataType>(Context, &Collection);
18   Объявляет — TManagedArray<FIntVector4>* Tetrahedron = InCollection.FindAttribute<FIntVector4>(FTetrahedralCollection::TetrahedronAttribute, FTetrahedralCollection::TetrahedralGroup);
19   Объявляет — TManagedArray<FVector3f>* Vertex = InCollection.FindAttribute<FVector3f>("Vertex", "Vertices");
21   Объявляет — TObjectPtr<USkeletalMesh> SkeletalMesh = GetValue<TObjectPtr<USkeletalMesh>>(Context, &SkeletalMeshIn);
22   Если (SkeletalMesh && Tetrahedron && Vertex)
25     Объявляет — TArray<FString> StrArray;
26     Вызывает ExclusionList.ParseIntoArray(StrArray, *FString(" "))
27     Объявляет — int32 NumTets = Tetrahedron->Num();
28     Объявляет — TArray<FTransform> ComponentPose;
29     Вызывает UE::Dataflow::Animation::GlobalTransforms(SkeletalMesh->GetRefSkeleton(), ComponentPose)
30     Объявляет — TArray<bool> VertAdded;
31     Вызывает VertAdded.Init(false, Vertex->Num())
32     Объявляет — auto DoSkipBoneIndex = [&StrArray, &SkeletalMesh](int32 BoneIndex) { bool Skip = false; FString BoneName = SkeletalMesh->GetRefSkeleton().GetBoneName(BoneIndex).ToString(); for (FString Elem : StrArray) { if (BoneName.Contains(Elem)) { Skip = true; break; } } return Skip; };
46     Цикл — for (int32 b = 0; b < SkeletalMesh->GetRefSkeleton().GetNum(); ++b)
48       Объявляет — FVector3f BonePosition(ComponentPose[b].GetTranslation());
49       Объявляет — int32 ParentIndex=SkeletalMesh->GetRefSkeleton().GetParentIndex(b);
50       Если (!(ParentIndex == INDEX_NONE || DoSkipBoneIndex(b) || DoSkipBoneIndex(ParentIndex)))
52         Объявляет — FVector3f ParentPosition(ComponentPose[ParentIndex].GetTranslation());
53         Объявляет — FVector3f RayDir = ParentPosition - BonePosition;
54         Объявляет — Chaos::FReal Length = RayDir.Length();
55         Вызывает RayDir.Normalize()
57         Если (Length > Chaos::FReal(1e-8))
59           Объявляет — TSet<int32> BoneVertSet;
60           Цикл — for (int32 t = 0; t < NumTets; t++)
62             Объявляет — int32 i = (*Tetrahedron)[t][0];
63             Объявляет — int32 j = (*Tetrahedron)[t][1];
64             Объявляет — int32 k = (*Tetrahedron)[t][2];
65             Объявляет — int32 l = (*Tetrahedron)[t][3];
67             Объявляет — TArray<Chaos::TVec3<Chaos::FRealSingle>> InVertices;
68             Вызывает InVertices.SetNum(4)
69             Записывает в InVertices[0][0] значение (*Vertex)[i].X
69             Записывает в InVertices[0][1] значение (*Vertex)[i].Y
69             Записывает в InVertices[0][2] значение (*Vertex)[i].Z
70             Записывает в InVertices[1][0] значение (*Vertex)[j].X
70             Записывает в InVertices[1][1] значение (*Vertex)[j].Y
70             Записывает в InVertices[1][2] значение (*Vertex)[j].Z
71             Записывает в InVertices[2][0] значение (*Vertex)[k].X
71             Записывает в InVertices[2][1] значение (*Vertex)[k].Y
71             Записывает в InVertices[2][2] значение (*Vertex)[k].Z
72             Записывает в InVertices[3][0] значение (*Vertex)[l].X
72             Записывает в InVertices[3][1] значение (*Vertex)[l].Y
72             Записывает в InVertices[3][2] значение (*Vertex)[l].Z
73             Объявляет — Chaos::FConvex ConvexTet(InVertices, Chaos::FReal(0));
74             Объявляет — Chaos::FReal OutTime;
75             Объявляет — Chaos::FVec3 OutPosition, OutNormal;
76             Объявляет — int32 OutFaceIndex;
77             Объявляет — bool KeepTet = ConvexTet.Raycast(BonePosition, RayDir, Length, Chaos::FReal(0), OutTime, OutPosition, OutNormal, OutFaceIndex);
78             Если (KeepTet)
80               Цикл — for (int32 c = 0; c < 4; ++c)
82                 Если (!VertAdded[(*Tetrahedron)[t][c]])
84                   Записывает в VertAdded[(*Tetrahedron)[t][c]] значение true
85                   Вызывает BoneVertSet.Add((*Tetrahedron)[t][c])
91           Объявляет — TArray<int32> BoundVerts = BoneVertSet.Array();
92           Объявляет — TArray<float> BoundWeights;
93           Вызывает BoundWeights.Init(float(1), BoundVerts.Num())
94           Если (BoundVerts.Num())
97             Операция — typedef GeometryCollection::Facades::FKinematicBindingFacade FKinematics;
98             Объявляет — FKinematics Kinematics(InCollection);
98             Вызывает Kinematics.DefineSchema()
99             Если (Kinematics.IsValid())
101               Объявляет — FKinematics::FBindingKey Binding = Kinematics.SetBoneBindings(ParentIndex, BoundVerts, BoundWeights);
102               Объявляет — TManagedArray<TArray<FVector3f>>& LocalPos = InCollection.AddAttribute<TArray<FVector3f>>("LocalPosition", Binding.GroupName);
103               Вызывает Kinematics.AddKinematicBinding(Binding)
104               Объявляет — auto DoubleVert = [](FVector3f V) { return FVector3d(V.X, V.Y, V.Z); };
105               Объявляет — auto FloatVert = [](FVector3d V) { return FVector3f(V.X, V.Y, V.Z); };
106               Вызывает LocalPos[Binding.Index].SetNum(BoundVerts.Num())
107               Цикл — for (int32 i = 0; i < BoundVerts.Num(); i++)
109                 Объявляет — FVector3f Temp = (*Vertex)[BoundVerts[i]];
110                 Записывает в LocalPos[Binding.Index][i] значение FloatVert(ComponentPose[ParentIndex].InverseTransformPosition(DoubleVert(Temp)))
117     Вызывает GeometryCollection::Facades::FVertexBoneWeightsFacade(InCollection).AddBoneWeightsFromKinematicBindings()
120   Вызывает SetValue(Context, MoveTemp(InCollection), &Collection)
```

<a id="sym-220780"></a>

## FKinematicTetrahedralBindingsDataflowNode::Evaluate::__anonf12513e70102

Plugins/Experimental/ChaosFlesh/Source/ChaosFleshDeprecatedNodes/Private/Dataflow/ChaosFleshKinematicTetrahedralConstraintNode.cpp, строка 33 · function

```
FKinematicTetrahedralBindingsDataflowNode::Evaluate::__anonf12513e70102(int32 BoneIndex)
```

Лямбда AST · строки 33–45

```
32 Захват лямбды — [&StrArray, &SkeletalMesh]
34 Объявляет — bool Skip = false;
35 Объявляет — FString BoneName = SkeletalMesh->GetRefSkeleton().GetBoneName(BoneIndex).ToString();
36 Перебор — for (FString Elem : StrArray)
38   Если (BoneName.Contains(Elem))
40     Записывает в Skip значение true
41     Выходит из ближайшего цикла или switch — break;
44 Возвращает Skip
```

<a id="sym-220781"></a>

## FKinematicTetrahedralBindingsDataflowNode::Evaluate::__anonf12513e70202

Plugins/Experimental/ChaosFlesh/Source/ChaosFleshDeprecatedNodes/Private/Dataflow/ChaosFleshKinematicTetrahedralConstraintNode.cpp, строка 104 · function

```
FKinematicTetrahedralBindingsDataflowNode::Evaluate::__anonf12513e70202(FVector3f V)
```

Лямбда AST · строки 104–104

```
104 Захват лямбды — []
104 Возвращает FVector3d(V.X, V.Y, V.Z)
```

<a id="sym-220782"></a>

## FKinematicTetrahedralBindingsDataflowNode::Evaluate::__anonf12513e70302

Plugins/Experimental/ChaosFlesh/Source/ChaosFleshDeprecatedNodes/Private/Dataflow/ChaosFleshKinematicTetrahedralConstraintNode.cpp, строка 105 · function

```
FKinematicTetrahedralBindingsDataflowNode::Evaluate::__anonf12513e70302(FVector3d V)
```

Лямбда AST · строки 105–105

```
105 Захват лямбды — []
105 Возвращает FVector3f(V.X, V.Y, V.Z)
```

<a id="sym-220783"></a>

## FConstructTetGridNode::FConstructTetGridNode

Plugins/Experimental/ChaosFlesh/Source/ChaosFleshDeprecatedNodes/Public/Dataflow/ChaosFleshConstructTetGridNode.h, строка 34 · function

```
FConstructTetGridNode::FConstructTetGridNode(const UE::Dataflow::FNodeParameters & InParam,FGuid InGuid=FGuid::NewGuid ())
```

AST · строки 34–39

```
35 Инициализирует — : FDataflowNode(InParam, InGuid)
37 Вызывает RegisterInputConnection(&Collection)
38 Вызывает RegisterOutputConnection(&Collection)
```

<a id="sym-220784"></a>

## FConstructTetGridNode::Evaluate

Plugins/Experimental/ChaosFlesh/Source/ChaosFleshDeprecatedNodes/Public/Dataflow/ChaosFleshConstructTetGridNode.h, строка 41 · prototype

```
void FConstructTetGridNode::Evaluate(UE::Dataflow::FContext & Context,const FDataflowOutput * Out) const
```

[Разбор связанной реализации](symbols-0221.md#sym-220761)

<a id="sym-220785"></a>

## FGenerateTetrahedralCollectionDataflowNodes::FGenerateTetrahedralCollectionDataflowNodes

Plugins/Experimental/ChaosFlesh/Source/ChaosFleshDeprecatedNodes/Public/Dataflow/ChaosFleshCreateTetrahedralCollectionNode.h, строка 107 · function

```
FGenerateTetrahedralCollectionDataflowNodes::FGenerateTetrahedralCollectionDataflowNodes(const UE::Dataflow::FNodeParameters & InParam,FGuid InGuid=FGuid::NewGuid ())
```

AST · строки 107–114

```
108 Инициализирует — : FDataflowNode(InParam, InGuid)
110 Вызывает RegisterInputConnection(&StaticMesh)
111 Вызывает RegisterInputConnection(&SkeletalMesh)
112 Вызывает RegisterInputConnection(&Collection)
113 Вызывает RegisterOutputConnection(&Collection)
```

<a id="sym-220786"></a>

## FGenerateTetrahedralCollectionDataflowNodes::Evaluate

Plugins/Experimental/ChaosFlesh/Source/ChaosFleshDeprecatedNodes/Public/Dataflow/ChaosFleshCreateTetrahedralCollectionNode.h, строка 116 · prototype

```
void FGenerateTetrahedralCollectionDataflowNodes::Evaluate(UE::Dataflow::FContext & Context,const FDataflowOutput * Out) const
```

[Разбор связанной реализации](symbols-0221.md#sym-220762)

<a id="sym-220787"></a>

## FGenerateTetrahedralCollectionDataflowNodes::EvaluateIsoStuffing

Plugins/Experimental/ChaosFlesh/Source/ChaosFleshDeprecatedNodes/Public/Dataflow/ChaosFleshCreateTetrahedralCollectionNode.h, строка 119 · prototype

```
void FGenerateTetrahedralCollectionDataflowNodes::EvaluateIsoStuffing(UE::Dataflow::FContext & Context,TUniquePtr<FFleshCollection> & InCollection,const UE::Geometry::FDynamicMesh3 & DynamicMesh) const
```

[Разбор связанной реализации](symbols-0221.md#sym-220764)

<a id="sym-220788"></a>

## FGenerateTetrahedralCollectionDataflowNodes::EvaluateTetWild

Plugins/Experimental/ChaosFlesh/Source/ChaosFleshDeprecatedNodes/Public/Dataflow/ChaosFleshCreateTetrahedralCollectionNode.h, строка 120 · prototype

```
void FGenerateTetrahedralCollectionDataflowNodes::EvaluateTetWild(UE::Dataflow::FContext & Context,TUniquePtr<FFleshCollection> & InCollection,const UE::Geometry::FDynamicMesh3 & DynamicMesh) const
```

[Разбор связанной реализации](symbols-0221.md#sym-220766)

<a id="sym-220789"></a>

## IChaosFleshDeprecatedNodesPlugin::StartupModule

Plugins/Experimental/ChaosFlesh/Source/ChaosFleshDeprecatedNodes/Public/Dataflow/ChaosFleshDeprecatedNodesPlugin.h, строка 15 · prototype

```
void IChaosFleshDeprecatedNodesPlugin::StartupModule()
```

[Разбор связанной реализации](symbols-0221.md#sym-220767)

<a id="sym-220790"></a>

## IChaosFleshDeprecatedNodesPlugin::ShutdownModule

Plugins/Experimental/ChaosFlesh/Source/ChaosFleshDeprecatedNodes/Public/Dataflow/ChaosFleshDeprecatedNodesPlugin.h, строка 16 · prototype

```
void IChaosFleshDeprecatedNodesPlugin::ShutdownModule()
```

[Разбор связанной реализации](symbols-0221.md#sym-220768)

<a id="sym-220791"></a>

## DECLARE_LOG_CATEGORY_EXTERN

Plugins/Experimental/ChaosFlesh/Source/ChaosFleshDeprecatedNodes/Public/Dataflow/ChaosFleshImportGEO.h, строка 11 · prototype

```
DECLARE_LOG_CATEGORY_EXTERN(LogImportGEO,Verbose,All)
```

[Одноимённые определения макроса](macros.md#macro-328)

<a id="sym-220792"></a>

## FGEOMapStringInt::GENERATED_USTRUCT_BODY

Plugins/Experimental/ChaosFlesh/Source/ChaosFleshDeprecatedNodes/Public/Dataflow/ChaosFleshImportGEO.h, строка 18 · prototype

```
FGEOMapStringInt::GENERATED_USTRUCT_BODY()
```

[Одноимённые определения макроса](macros.md#macro-576)

<a id="sym-220793"></a>

## FGEOMapStringArrayInt::GENERATED_USTRUCT_BODY

Plugins/Experimental/ChaosFlesh/Source/ChaosFleshDeprecatedNodes/Public/Dataflow/ChaosFleshImportGEO.h, строка 26 · prototype

```
FGEOMapStringArrayInt::GENERATED_USTRUCT_BODY()
```

[Одноимённые определения макроса](macros.md#macro-576)

<a id="sym-220794"></a>

## FGEOMapStringArrayFloat::GENERATED_USTRUCT_BODY

Plugins/Experimental/ChaosFlesh/Source/ChaosFleshDeprecatedNodes/Public/Dataflow/ChaosFleshImportGEO.h, строка 34 · prototype

```
FGEOMapStringArrayFloat::GENERATED_USTRUCT_BODY()
```

[Одноимённые определения макроса](macros.md#macro-576)

<a id="sym-220795"></a>

## FExtractGEOInt::FExtractGEOInt

Plugins/Experimental/ChaosFlesh/Source/ChaosFleshDeprecatedNodes/Public/Dataflow/ChaosFleshImportGEO.h, строка 58 · function

```
FExtractGEOInt::FExtractGEOInt(const UE::Dataflow::FNodeParameters & InParam,FGuid InGuid=FGuid::NewGuid ())
```

AST · строки 58–63

```
59 Инициализирует — : FDataflowNode(InParam, InGuid)
61 Вызывает RegisterInputConnection(&IntVars)
62 Вызывает RegisterOutputConnection(&Value)
```

<a id="sym-220796"></a>

## FExtractGEOInt::Evaluate

Plugins/Experimental/ChaosFlesh/Source/ChaosFleshDeprecatedNodes/Public/Dataflow/ChaosFleshImportGEO.h, строка 65 · prototype

```
void FExtractGEOInt::Evaluate(UE::Dataflow::FContext & Context,const FDataflowOutput * Out) const
```

[Разбор связанной реализации](symbols-0221.md#sym-220771)

<a id="sym-220797"></a>

## FExtractGEOIntVector::FExtractGEOIntVector

Plugins/Experimental/ChaosFlesh/Source/ChaosFleshDeprecatedNodes/Public/Dataflow/ChaosFleshImportGEO.h, строка 88 · function

```
FExtractGEOIntVector::FExtractGEOIntVector(const UE::Dataflow::FNodeParameters & InParam,FGuid InGuid=FGuid::NewGuid ())
```

AST · строки 88–93

```
89 Инициализирует — : FDataflowNode(InParam, InGuid)
91 Вызывает RegisterInputConnection(&IntVectorVars)
92 Вызывает RegisterOutputConnection(&Value)
```

<a id="sym-220798"></a>

## FExtractGEOIntVector::Evaluate

Plugins/Experimental/ChaosFlesh/Source/ChaosFleshDeprecatedNodes/Public/Dataflow/ChaosFleshImportGEO.h, строка 95 · prototype

```
void FExtractGEOIntVector::Evaluate(UE::Dataflow::FContext & Context,const FDataflowOutput * Out) const
```

[Разбор связанной реализации](symbols-0221.md#sym-220772)

<a id="sym-220799"></a>

## FExtractGEOFloatVector::FExtractGEOFloatVector

Plugins/Experimental/ChaosFlesh/Source/ChaosFleshDeprecatedNodes/Public/Dataflow/ChaosFleshImportGEO.h, строка 118 · function

```
FExtractGEOFloatVector::FExtractGEOFloatVector(const UE::Dataflow::FNodeParameters & InParam,FGuid InGuid=FGuid::NewGuid ())
```

AST · строки 118–123

```
119 Инициализирует — : FDataflowNode(InParam, InGuid)
121 Вызывает RegisterInputConnection(&FloatVectorVars)
122 Вызывает RegisterOutputConnection(&Value)
```

<a id="sym-220800"></a>

## FExtractGEOFloatVector::Evaluate

Plugins/Experimental/ChaosFlesh/Source/ChaosFleshDeprecatedNodes/Public/Dataflow/ChaosFleshImportGEO.h, строка 125 · prototype

```
void FExtractGEOFloatVector::Evaluate(UE::Dataflow::FContext & Context,const FDataflowOutput * Out) const
```

[Разбор связанной реализации](symbols-0221.md#sym-220773)

<a id="sym-220801"></a>

## FImportGEO::FImportGEO

Plugins/Experimental/ChaosFlesh/Source/ChaosFleshDeprecatedNodes/Public/Dataflow/ChaosFleshImportGEO.h, строка 175 · function

```
FImportGEO::FImportGEO(const UE::Dataflow::FNodeParameters & InParam,FGuid InGuid=FGuid::NewGuid ())
```

AST · строки 175–183

```
176 Инициализирует — : FDataflowNode(InParam, InGuid)
178 Вызывает RegisterInputConnection(&Collection)
179 Вызывает RegisterOutputConnection(&Collection, &Collection)
180 Вызывает RegisterOutputConnection(&IntVarsOutput)
181 Вызывает RegisterOutputConnection(&IntVectorVarsOutput)
182 Вызывает RegisterOutputConnection(&FloatVectorVarsOutput)
```

<a id="sym-220802"></a>

## FImportGEO::Evaluate

Plugins/Experimental/ChaosFlesh/Source/ChaosFleshDeprecatedNodes/Public/Dataflow/ChaosFleshImportGEO.h, строка 185 · prototype

```
void FImportGEO::Evaluate(UE::Dataflow::FContext & Context,const FDataflowOutput * Out) const
```

[Разбор связанной реализации](symbols-0221.md#sym-220775)

<a id="sym-220803"></a>

## FImportGEO::ReadGEOFile

Plugins/Experimental/ChaosFlesh/Source/ChaosFleshDeprecatedNodes/Public/Dataflow/ChaosFleshImportGEO.h, строка 188 · prototype

```
bool FImportGEO::ReadGEOFile(const bool PrintStats=true) const
```

[Разбор связанной реализации](symbols-0221.md#sym-220774)

<a id="sym-220804"></a>

## UE::Dataflow::RegisterChaosFleshImportGEONodes

Plugins/Experimental/ChaosFlesh/Source/ChaosFleshDeprecatedNodes/Public/Dataflow/ChaosFleshImportGEO.h, строка 200 · prototype

```
void UE::Dataflow::RegisterChaosFleshImportGEONodes()
```

[Разбор связанной реализации](symbols-0221.md#sym-220770)

<a id="sym-220805"></a>

## FKinematicOriginInsertionInitializationDataflowNode::FKinematicOriginInsertionInitializationDataflowNode

Plugins/Experimental/ChaosFlesh/Source/ChaosFleshDeprecatedNodes/Public/Dataflow/ChaosFleshKinematicOriginInsertionInitializationNode.h, строка 35 · function

```
FKinematicOriginInsertionInitializationDataflowNode::FKinematicOriginInsertionInitializationDataflowNode(const UE::Dataflow::FNodeParameters & InParam,FGuid InGuid=FGuid::NewGuid ())
```

AST · строки 35–43

```
36 Инициализирует — : FDataflowNode(InParam, InGuid)
38 Вызывает RegisterInputConnection(&Collection)
39 Вызывает RegisterOutputConnection(&Collection, &Collection)
40 Вызывает RegisterInputConnection(&OriginVertexIndicesIn)
41 Вызывает RegisterInputConnection(&InsertionVertexIndicesIn)
42 Вызывает RegisterInputConnection(&BoneSkeletalMeshIn)
```

<a id="sym-220806"></a>

## FKinematicOriginInsertionInitializationDataflowNode::Evaluate

Plugins/Experimental/ChaosFlesh/Source/ChaosFleshDeprecatedNodes/Public/Dataflow/ChaosFleshKinematicOriginInsertionInitializationNode.h, строка 45 · prototype

```
void FKinematicOriginInsertionInitializationDataflowNode::Evaluate(UE::Dataflow::FContext & Context,const FDataflowOutput * Out) const
```

[Разбор связанной реализации](symbols-0221.md#sym-220776)

<a id="sym-220807"></a>

## FKinematicTetrahedralBindingsDataflowNode::FKinematicTetrahedralBindingsDataflowNode

Plugins/Experimental/ChaosFlesh/Source/ChaosFleshDeprecatedNodes/Public/Dataflow/ChaosFleshKinematicTetrahedralConstraintNode.h, строка 32 · function

```
FKinematicTetrahedralBindingsDataflowNode::FKinematicTetrahedralBindingsDataflowNode(const UE::Dataflow::FNodeParameters & InParam,FGuid InGuid=FGuid::NewGuid ())
```

AST · строки 32–38

```
33 Инициализирует — : FDataflowNode(InParam, InGuid)
35 Вызывает RegisterInputConnection(&SkeletalMeshIn)
36 Вызывает RegisterInputConnection(&Collection)
37 Вызывает RegisterOutputConnection(&Collection, &Collection)
```

<a id="sym-220808"></a>

## FKinematicTetrahedralBindingsDataflowNode::Evaluate

Plugins/Experimental/ChaosFlesh/Source/ChaosFleshDeprecatedNodes/Public/Dataflow/ChaosFleshKinematicTetrahedralConstraintNode.h, строка 40 · prototype

```
void FKinematicTetrahedralBindingsDataflowNode::Evaluate(UE::Dataflow::FContext & Context,const FDataflowOutput * Out) const
```

[Разбор связанной реализации](symbols-0221.md#sym-220779)

<a id="sym-220809"></a>

## DEFINE_LOG_CATEGORY_STATIC

Plugins/Experimental/ChaosFlesh/Source/ChaosFleshEditor/Private/ChaosFlesh/Asset/ActorFactoryFlesh.cpp, строка 13 · prototype

```
DEFINE_LOG_CATEGORY_STATIC(LogChaosFleshFactories,Log,All)
```

[Одноимённые определения макроса](macros.md#macro-424)

<a id="sym-220810"></a>

## UActorFactoryFlesh::UActorFactoryFlesh

Plugins/Experimental/ChaosFlesh/Source/ChaosFleshEditor/Private/ChaosFlesh/Asset/ActorFactoryFlesh.cpp, строка 18 · function

```
UActorFactoryFlesh::UActorFactoryFlesh(const FObjectInitializer & ObjectInitializer)
```

AST · строки 18–23

```
19 Инициализирует — : Super(ObjectInitializer)
21 Записывает в DisplayName значение LOCTEXT("FleshDisplayName", "Flesh")
22 Записывает в NewActorClass значение AFleshActor::StaticClass()
```

<a id="sym-220811"></a>

## UActorFactoryFlesh::CanCreateActorFrom

Plugins/Experimental/ChaosFlesh/Source/ChaosFleshEditor/Private/ChaosFlesh/Asset/ActorFactoryFlesh.cpp, строка 25 · function

```
bool UActorFactoryFlesh::CanCreateActorFrom(const FAssetData & AssetData,FText & OutErrorMsg)
```

AST · строки 25–34

```
27 Если (!AssetData.IsValid() || !AssetData.IsInstanceOf(UFleshAsset::StaticClass()))
29   Записывает в OutErrorMsg значение NSLOCTEXT("CanCreateActor", "NoFleshSpecified", "No Flesh asset was specified.")
30   Возвращает false
33 Возвращает true
```

<a id="sym-220812"></a>

## UActorFactoryFlesh::PostSpawnActor

Plugins/Experimental/ChaosFlesh/Source/ChaosFleshEditor/Private/ChaosFlesh/Asset/ActorFactoryFlesh.cpp, строка 36 · function

```
void UActorFactoryFlesh::PostSpawnActor(UObject * Asset,AActor * NewActor)
```

AST · строки 36–51

```
38 Вызывает Super::PostSpawnActor(Asset, NewActor)
40 Объявляет — UFleshAsset* Flesh = CastChecked<UFleshAsset>(Asset);
41 Объявляет — AFleshActor* NewFleshActor = CastChecked<AFleshActor>(NewActor);
44 Вызывает NewFleshActor->GetFleshComponent()->UnregisterComponent()
47 Вызывает NewFleshActor->GetFleshComponent()->SetRestCollection(Flesh)
50 Вызывает NewFleshActor->GetFleshComponent()->RegisterComponent()
```

<a id="sym-220813"></a>

## UActorFactoryFlesh::PostSpawnActor

Plugins/Experimental/ChaosFlesh/Source/ChaosFleshEditor/Private/ChaosFlesh/Asset/ActorFactoryFlesh.h, строка 18 · prototype

```
void UActorFactoryFlesh::PostSpawnActor(UObject * Asset,AActor * NewActor)
```

[Разбор связанной реализации](symbols-0221.md#sym-220812)

Комментарий исходника

```
~ Begin UActorFactory Interface
```

<a id="sym-220814"></a>

## UActorFactoryFlesh::CanCreateActorFrom

Plugins/Experimental/ChaosFlesh/Source/ChaosFleshEditor/Private/ChaosFlesh/Asset/ActorFactoryFlesh.h, строка 19 · prototype

```
bool UActorFactoryFlesh::CanCreateActorFrom(const FAssetData & AssetData,FText & OutErrorMsg)
```

[Разбор связанной реализации](symbols-0221.md#sym-220811)

<a id="sym-220815"></a>

## UAssetDefinition_FleshAsset::GetAssetDisplayName

Plugins/Experimental/ChaosFlesh/Source/ChaosFleshEditor/Private/ChaosFlesh/Asset/AssetDefinition_FleshAsset.cpp, строка 28 · function

```
FText UAssetDefinition_FleshAsset::GetAssetDisplayName() const
```

Возвращает результат NSLOCTEXT с аргументами "AssetTypeActions", "AssetTypeActions_FleshAsset", "FleshAsset". Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 28–31

```
30 Возвращает NSLOCTEXT("AssetTypeActions", "AssetTypeActions_FleshAsset", "FleshAsset")
```

<a id="sym-220816"></a>

## UAssetDefinition_FleshAsset::GetAssetClass

Plugins/Experimental/ChaosFlesh/Source/ChaosFleshEditor/Private/ChaosFlesh/Asset/AssetDefinition_FleshAsset.cpp, строка 33 · function

```
TSoftClassPtr<UObject> UAssetDefinition_FleshAsset::GetAssetClass() const
```

Возвращает результат UFleshAsset::StaticClass без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 33–36

```
35 Возвращает UFleshAsset::StaticClass()
```

<a id="sym-220817"></a>

## UAssetDefinition_FleshAsset::GetAssetColor

Plugins/Experimental/ChaosFlesh/Source/ChaosFleshEditor/Private/ChaosFlesh/Asset/AssetDefinition_FleshAsset.cpp, строка 38 · function

```
FLinearColor UAssetDefinition_FleshAsset::GetAssetColor() const
```

AST · строки 38–41

```
40 Возвращает UE::ChaosFlesh::FleshAsset::FColorScheme::Asset
```

<a id="sym-220818"></a>

## UAssetDefinition_FleshAsset::GetAssetCategories

Plugins/Experimental/ChaosFlesh/Source/ChaosFleshEditor/Private/ChaosFlesh/Asset/AssetDefinition_FleshAsset.cpp, строка 43 · function

```
TConstArrayView<FAssetCategoryPath> UAssetDefinition_FleshAsset::GetAssetCategories() const
```

AST · строки 43–47

```
45 Объявляет — static const auto Categories = { EAssetCategoryPaths::Physics };
46 Возвращает Categories
```

<a id="sym-220819"></a>

## UAssetDefinition_FleshAsset::LoadThumbnailInfo

Plugins/Experimental/ChaosFlesh/Source/ChaosFleshEditor/Private/ChaosFlesh/Asset/AssetDefinition_FleshAsset.cpp, строка 49 · function

```
UThumbnailInfo * UAssetDefinition_FleshAsset::LoadThumbnailInfo(const FAssetData & InAsset) const
```

AST · строки 49–52

```
51 Возвращает UE::Editor::FindOrCreateThumbnailInfo(InAsset.GetAsset(), USceneThumbnailInfo::StaticClass())
```

<a id="sym-220820"></a>

## UAssetDefinition_FleshAsset::OpenAssets

Plugins/Experimental/ChaosFlesh/Source/ChaosFleshEditor/Private/ChaosFlesh/Asset/AssetDefinition_FleshAsset.cpp, строка 54 · function

```
EAssetCommandResult UAssetDefinition_FleshAsset::OpenAssets(const FAssetOpenArgs & OpenArgs) const
```

AST · строки 54–101

```
56 Объявляет — TArray<UFleshAsset*> FleshObjects = OpenArgs.LoadObjects<UFleshAsset>();
59 Вызывает ensure(FleshObjects.Num() == 0 || FleshObjects.Num() == 1)
60 Если (FleshObjects.Num() == 1)
63   Если (UFleshAsset* const FleshAsset = Cast<UFleshAsset>(FleshObjects[0]))
65     Если (!FDataflowEditorToolkit::HasDataflowAsset(FleshAsset))
67       Если (UDataflow* const NewDataflowAsset = Cast<UDataflow>(UE::DataflowAssetDefinitionHelpers::NewOrOpenDataflowAsset(FleshAsset)))
69         Вызывает FleshAsset->SetDataflowAsset(NewDataflowAsset)
73     Если (FDataflowEditorToolkit::HasDataflowAsset(FleshAsset))
75       Объявляет — UAssetEditorSubsystem* const AssetEditorSubsystem = GEditor->GetEditorSubsystem<UAssetEditorSubsystem>();
76       Объявляет — UDataflowEditor* const AssetEditor = NewObject<UDataflowEditor>(AssetEditorSubsystem, NAME_None, RF_Transient);
78       Если (UDataflowSimulationSettings* SimulationSettings = NewObject<UDataflowSimulationSettings>())
80         Записывает в SimulationSettings->bIsSimulationPlayingByDefault значение false
81         Записывает в SimulationSettings->bIsAsyncCachingSupported значение true
82         Записывает в SimulationSettings->bIsAsyncCachingEnabledByDefault значение true
83         Записывает в SimulationSettings->bIsGeometryCacheOutputSupported значение true
84         Вызывает AssetEditor->AddEditorSettings(SimulationSettings)
87       Вызывает AssetEditor->RegisterToolCategories({"General"})
89       Объявляет — const TSubclassOf<AActor> ActorClass = StaticLoadClass(AActor::StaticClass(), nullptr, TEXT("/ChaosFlesh/BP_FleshPreview.BP_FleshPreview_C"), nullptr, LOAD_None, nullptr);
91       Вызывает AssetEditor->Initialize({ FleshAsset }, ActorClass)
93       Возвращает EAssetCommandResult::Handled
96     Вызывает FSimpleAssetEditor::CreateEditor(EToolkitMode::Standalone, OpenArgs.ToolkitHost, FleshAsset )
97     Возвращает EAssetCommandResult::Handled
100 Возвращает EAssetCommandResult::Unhandled
```

<a id="sym-220821"></a>

## UFleshAssetFactory::UFleshAssetFactory

Plugins/Experimental/ChaosFlesh/Source/ChaosFleshEditor/Private/ChaosFlesh/Asset/FleshAssetFactory.cpp, строка 17 · function

```
UFleshAssetFactory::UFleshAssetFactory(const FObjectInitializer & ObjectInitializer)
```

AST · строки 17–23

```
18 Инициализирует — : Super(ObjectInitializer)
20 Записывает в bCreateNew значение true
21 Записывает в bEditAfterNew значение true
22 Записывает в SupportedClass значение UFleshAsset::StaticClass()
```

<a id="sym-220822"></a>

## UFleshAssetFactory::FactoryCreateNew

Plugins/Experimental/ChaosFlesh/Source/ChaosFleshEditor/Private/ChaosFlesh/Asset/FleshAssetFactory.cpp, строка 25 · function

```
UObject * UFleshAssetFactory::FactoryCreateNew(UClass * Class,UObject * InParent,FName Name,EObjectFlags Flags,UObject * Context,FFeedbackContext * Warn)
```

AST · строки 25–35

```
27 Объявляет — UFleshAsset* NewFlesh = NewObject<UFleshAsset>(InParent, Class, Name, Flags | RF_Transactional | RF_Public | RF_Standalone);
28 Если (NewFlesh)
30   Вызывает UE::DataflowAssetDefinitionHelpers::SetDataflowFromTemplatePicker(NewFlesh)
31   Вызывает NewFlesh->Modify()
34 Возвращает NewFlesh
```

<a id="sym-220823"></a>

## UFleshAssetThumbnailRenderer::UFleshAssetThumbnailRenderer

Plugins/Experimental/ChaosFlesh/Source/ChaosFleshEditor/Private/ChaosFlesh/Asset/FleshAssetThumbnailRenderer.cpp, строка 10 · function

```
UFleshAssetThumbnailRenderer::UFleshAssetThumbnailRenderer(const FObjectInitializer & ObjectInitializer)
```

AST · строки 10–14

```
11 Инициализирует — : Super(ObjectInitializer)
13 Записывает в ThumbnailScene значение nullptr
```

<a id="sym-220824"></a>

## UFleshAssetThumbnailRenderer::Draw

Plugins/Experimental/ChaosFlesh/Source/ChaosFleshEditor/Private/ChaosFlesh/Asset/FleshAssetThumbnailRenderer.cpp, строка 16 · function

```
void UFleshAssetThumbnailRenderer::Draw(UObject * Object,int32 X,int32 Y,uint32 Width,uint32 Height,FRenderTarget * RenderTarget,FCanvas * Canvas,bool bAdditionalViewFamily)
```

AST · строки 16–39

```
18 Объявляет — UFleshAsset* FleshAsset = Cast<UFleshAsset>(Object);
19 Если (IsValid(FleshAsset))
21   Если (ThumbnailScene == nullptr)
23     Записывает в ThumbnailScene значение new FFleshAssetThumbnailScene()
26   Вызывает ThumbnailScene->SetFleshAsset(FleshAsset)
28   Объявляет — FSceneViewFamilyContext ViewFamily(FSceneViewFamily::ConstructionValues(RenderTarget, ThumbnailScene->GetScene(), FEngineShowFlags(ESFIM_Game)) .SetTime(UThumbnailRenderer::GetTime()) .SetAdditionalViewFamily(bAdditionalViewFamily));
32   Вызывает ViewFamily.EngineShowFlags.DisableAdvancedFeatures()
33   Записывает в ViewFamily.EngineShowFlags.MotionBlur значение 0
34   Записывает в ViewFamily.EngineShowFlags.LOD значение 0
36   Вызывает RenderViewFamily(Canvas, &ViewFamily, ThumbnailScene->CreateView(&ViewFamily, X, Y, Width, Height))
37   Вызывает ThumbnailScene->SetFleshAsset(nullptr)
```

<a id="sym-220825"></a>

## UFleshAssetThumbnailRenderer::BeginDestroy

Plugins/Experimental/ChaosFlesh/Source/ChaosFleshEditor/Private/ChaosFlesh/Asset/FleshAssetThumbnailRenderer.cpp, строка 41 · function

```
void UFleshAssetThumbnailRenderer::BeginDestroy()
```

AST · строки 41–50

```
43 Если (ThumbnailScene != nullptr)
45   Операция — delete ThumbnailScene
46   Записывает в ThumbnailScene значение nullptr
49 Вызывает Super::BeginDestroy()
```

<a id="sym-220826"></a>

## FFleshAssetThumbnailScene::FFleshAssetThumbnailScene

Plugins/Experimental/ChaosFlesh/Source/ChaosFleshEditor/Private/ChaosFlesh/Asset/FleshAssetThumbnailScene.cpp, строка 8 · function

```
FFleshAssetThumbnailScene::FFleshAssetThumbnailScene()
```

AST · строки 8–22

```
10 Записывает в bForceAllUsedMipsResident значение false
14 Объявляет — FActorSpawnParameters SpawnInfo;
15 Записывает в SpawnInfo.SpawnCollisionHandlingOverride значение ESpawnActorCollisionHandlingMethod::AlwaysSpawn
16 Записывает в SpawnInfo.bNoFail значение true
17 Записывает в SpawnInfo.ObjectFlags значение RF_Transient
19 Записывает в PreviewActor значение GetWorld()->SpawnActor<AFleshActor>(SpawnInfo)
20 Вызывает PreviewActor->GetFleshComponent()->SetMobility(EComponentMobility::Movable)
21 Вызывает PreviewActor->SetActorEnableCollision(false)
```

<a id="sym-220827"></a>

## FFleshAssetThumbnailScene::SetFleshAsset

Plugins/Experimental/ChaosFlesh/Source/ChaosFleshEditor/Private/ChaosFlesh/Asset/FleshAssetThumbnailScene.cpp, строка 24 · function

```
void FFleshAssetThumbnailScene::SetFleshAsset(UFleshAsset * FleshAsset)
```

AST · строки 24–40

```
26 Вызывает PreviewActor->GetFleshComponent()->SetRestCollection(FleshAsset)
28 Если (FleshAsset)
30   Объявляет — FTransform MeshTransform = FTransform::Identity;
32   Вызывает PreviewActor->SetActorLocation(FVector(0, 0, 0), false)
33   Вызывает PreviewActor->GetFleshComponent()->UpdateBounds()
36   Объявляет — const float BoundsZOffset = GetBoundsZOffset(PreviewActor->GetFleshComponent()->Bounds);
37   Вызывает PreviewActor->SetActorLocation(-PreviewActor->GetFleshComponent()->Bounds.Origin + FVector(0, 0, BoundsZOffset), false)
38   Вызывает PreviewActor->GetFleshComponent()->RecreateRenderState_Concurrent()
```

<a id="sym-220828"></a>

## FFleshAssetThumbnailScene::GetViewMatrixParameters

Plugins/Experimental/ChaosFlesh/Source/ChaosFleshEditor/Private/ChaosFlesh/Asset/FleshAssetThumbnailScene.cpp, строка 42 · function

```
void FFleshAssetThumbnailScene::GetViewMatrixParameters(const float InFOVDegrees,FVector & OutOrigin,float & OutOrbitPitch,float & OutOrbitYaw,float & OutOrbitZoom) const
```

AST · строки 42–71

```
44 Вызывает check(PreviewActor)
45 Вызывает check(PreviewActor->GetFleshComponent())
46 Вызывает check(PreviewActor->GetFleshComponent()->GetRestCollection())
48 Объявляет — const float HalfFOVRadians = FMath::DegreesToRadians<float>(InFOVDegrees) * 0.5f;
50 Объявляет — const float HalfMeshSize = PreviewActor->GetFleshComponent()->Bounds.SphereRadius * 1.15;
51 Объявляет — const float BoundsZOffset = GetBoundsZOffset(PreviewActor->GetFleshComponent()->Bounds);
52 Объявляет — const float TargetDistance = HalfMeshSize / FMath::Tan(HalfFOVRadians);
54 Объявляет — USceneThumbnailInfo* ThumbnailInfo = Cast<USceneThumbnailInfo>(PreviewActor->GetFleshComponent()->GetRestCollection()->ThumbnailInfo);
55 Если (ThumbnailInfo)
57   Если (TargetDistance + ThumbnailInfo->OrbitZoom < 0)
59     Записывает в ThumbnailInfo->OrbitZoom значение -TargetDistance
62 Иначе
64   Записывает в ThumbnailInfo значение USceneThumbnailInfo::StaticClass()->GetDefaultObject<USceneThumbnailInfo>()
67 Записывает в OutOrigin значение FVector(0, 0, -BoundsZOffset)
68 Записывает в OutOrbitPitch значение ThumbnailInfo->OrbitPitch
69 Записывает в OutOrbitYaw значение ThumbnailInfo->OrbitYaw
70 Записывает в OutOrbitZoom значение TargetDistance + ThumbnailInfo->OrbitZoom
```

<a id="sym-220829"></a>

## FDeformableInterfaceDetails::MakeInstance

Plugins/Experimental/ChaosFlesh/Source/ChaosFleshEditor/Private/ChaosFlesh/Asset/FleshDeformableInterfaceDetails.cpp, строка 13 · function

```
TSharedRef<IDetailCustomization> FDeformableInterfaceDetails::MakeInstance()
```

Возвращает результат MakeShareable с аргументами new FDeformableInterfaceDetails. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 13–16

```
15 Возвращает MakeShareable(new FDeformableInterfaceDetails)
```

<a id="sym-220830"></a>

## FDeformableInterfaceDetails::CustomizeDetails

Plugins/Experimental/ChaosFlesh/Source/ChaosFleshEditor/Private/ChaosFlesh/Asset/FleshDeformableInterfaceDetails.cpp, строка 18 · function

```
void FDeformableInterfaceDetails::CustomizeDetails(IDetailLayoutBuilder & DetailBuilder)
```

AST · строки 18–29

```
20 Объявляет — TArray<TWeakObjectPtr<UObject>> DetailObjects;
21 Вызывает DetailBuilder.GetObjectsBeingCustomized(DetailObjects)
22 Перебор — for (TWeakObjectPtr<UObject> DetailObject : DetailObjects)
24   Если (IDeformableInterface* DeformableInterface = Cast<IDeformableInterface>(DetailObject.Get()))
26     Вызывает DeformableInterface->CustomizeDetails(DetailBuilder)
```

<a id="sym-220831"></a>

## FDeformableInterfaceDetails::MakeInstance

Plugins/Experimental/ChaosFlesh/Source/ChaosFleshEditor/Private/ChaosFlesh/Asset/FleshDeformableInterfaceDetails.h, строка 16 · prototype

```
TSharedRef<IDetailCustomization> FDeformableInterfaceDetails::MakeInstance()
```

[Разбор связанной реализации](symbols-0221.md#sym-220829)

Комментарий исходника

```
Makes a new instance of this detail layout class for a specific detail view requesting it
```

<a id="sym-220832"></a>

## FDeformableInterfaceDetails::CustomizeDetails

Plugins/Experimental/ChaosFlesh/Source/ChaosFleshEditor/Private/ChaosFlesh/Asset/FleshDeformableInterfaceDetails.h, строка 19 · prototype

```
void FDeformableInterfaceDetails::CustomizeDetails(IDetailLayoutBuilder & DetailBuilder)
```

[Разбор связанной реализации](symbols-0221.md#sym-220830)

Комментарий исходника

```
IDetailCustomization interface
```

<a id="sym-220833"></a>

## IChaosFleshEditorPlugin::StartupModule

Plugins/Experimental/ChaosFlesh/Source/ChaosFleshEditor/Private/ChaosFlesh/ChaosFleshEditorPlugin.cpp, строка 28 · function

```
void IChaosFleshEditorPlugin::StartupModule()
```

AST · строки 28–102

```
30 Вызывает FChaosFleshEditorStyle::Get()
32 Если (GIsEditor && !IsRunningCommandlet())
34   Вызывает EditorCommands.Add(IConsoleManager::Get().RegisterConsoleCommand( TEXT("ChaosDeformable.ImportFile"), TEXT("Creates a FleshAsset from the input file"), FConsoleCommandWithWorldAndArgsDelegate::CreateStatic(&FChaosFleshCommands::ImportFile), ECVF_Default ))
41   Вызывает EditorCommands.Add(IConsoleManager::Get().RegisterConsoleCommand( TEXT("ChaosDeformable.FindQualifyingTetrahedra"), TEXT("From the selected actor's flesh components, prints indices of tetrahedra matching our search criteria. " "Use arg 'MinVol <value>' to specify a minimum tet volume; " "use arg 'MaxAR <value>' to specify a maximum aspect ratio; " "use 'XCoordGT <value>', 'YCoordGT <value>', 'ZCoordGT <value>' to select tets with all vertices greater than the specified value; " "use 'XCoordLT <value>', 'YCoordLT <value>', 'ZCoordLT <value>' to select tets with all vertices less than the specified value; " "use 'HideTets' to add indices to the flesh component's list of tets to skip drawing."), FConsoleCommandWithWorldAndArgsDelegate::CreateStatic(&FChaosFleshCommands::FindQualifyingTetrahedra), ECVF_Default ))
53   Вызывает EditorCommands.Add(IConsoleManager::Get().RegisterConsoleCommand( TEXT("ChaosDeformable.CreateGeometryCache"), TEXT("With an actor with flesh component(s) and a chaos cache manager selected (or use arg UsdFile), " "generates a GeometryCache asset from the topology of associated SkeletalMeshComponent's import geometry, " "and the simulation results from the USD file.  Requires deformer bindings for the import geometry in the " "flesh component rest collection." "Use arg 'UsdFile </path/to/file.usd>' to specify a specific USD file, rather than infering it from a chaos cache manager."), FConsoleCommandWithWorldAndArgsDelegate::CreateStatic(&FChaosFleshCommands::CreateGeometryCache), ECVF_Default ))
66 Объявляет — FPropertyEditorModule& PropertyModule = FModuleManager::LoadModuleChecked<FPropertyEditorModule>("PropertyEditor");
68 Вызывает PropertyModule.RegisterCustomClassLayout( ADeformableCollisionsActor::StaticClass()->GetFName(), FOnGetDetailCustomizationInstance::CreateStatic(&FDeformableInterfaceDetails::MakeInstance))
72 Вызывает PropertyModule.RegisterCustomClassLayout( ADeformableConstraintsActor::StaticClass()->GetFName(), FOnGetDetailCustomizationInstance::CreateStatic(&FDeformableInterfaceDetails::MakeInstance))
76 Вызывает PropertyModule.RegisterCustomClassLayout( ADeformableSolverActor::StaticClass()->GetFName(), FOnGetDetailCustomizationInstance::CreateStatic(&FDeformableInterfaceDetails::MakeInstance))
80 Вызывает PropertyModule.RegisterCustomClassLayout( AFleshActor::StaticClass()->GetFName(), FOnGetDetailCustomizationInstance::CreateStatic(&FDeformableInterfaceDetails::MakeInstance))
84 Вызывает PropertyModule.RegisterCustomClassLayout( UDeformablePhysicsComponent::StaticClass()->GetFName(), FOnGetDetailCustomizationInstance::CreateStatic(&FDeformableInterfaceDetails::MakeInstance))
88 Вызывает PropertyModule.RegisterCustomClassLayout( UDeformableSolverComponent::StaticClass()->GetFName(), FOnGetDetailCustomizationInstance::CreateStatic(&FDeformableInterfaceDetails::MakeInstance))
93 Вызывает UE::Flesh::Private::RegisterFleshTetrahedronRenderableTypes()
94 Вызывает UE::Flesh::Private::RegisterFleshVectorFieldRenderableTypes()
95 Вызывает UE::Flesh::Private::RegisterFleshFiberFieldRenderableTypes()
97 Вызывает FDataflowTemplateRegistry::Get().RegisterTemplateFolder(UFleshAsset::StaticClass(), { TEXT("/ChaosFlesh/Templates"), FSlateIcon("ChaosFleshEditorStyle", "ClassThumbnail.FleshAsset") })
100 Записывает в DataflowMenusHandle значение UE::DataflowAssetDefinitionHelpers::RegisterDataflowAssetMenus(UFleshAsset::StaticClass())
```

<a id="sym-220834"></a>

## IChaosFleshEditorPlugin::ShutdownModule

Plugins/Experimental/ChaosFlesh/Source/ChaosFleshEditor/Private/ChaosFlesh/ChaosFleshEditorPlugin.cpp, строка 104 · function

```
void IChaosFleshEditorPlugin::ShutdownModule()
```

Передаёт управление UE::DataflowAssetDefinitionHelpers::UnregisterDataflowAssetMenus с аргументами DataflowMenusHandle. Сам вызов записан как отдельная инструкция.

AST · строки 104–107

```
106 Вызывает UE::DataflowAssetDefinitionHelpers::UnregisterDataflowAssetMenus(DataflowMenusHandle)
```

<a id="sym-220835"></a>

## DEFINE_LOG_CATEGORY_STATIC

Plugins/Experimental/ChaosFlesh/Source/ChaosFleshEditor/Private/ChaosFlesh/Cmd/ChaosFleshCommands.cpp, строка 56 · prototype

```
DEFINE_LOG_CATEGORY_STATIC(UChaosFleshCommandsLogging,Log,All)
```

[Одноимённые определения макроса](macros.md#macro-424)

<a id="sym-220836"></a>

## ArgParse::ArgIndex

Plugins/Experimental/ChaosFlesh/Source/ChaosFleshEditor/Private/ChaosFlesh/Cmd/ChaosFleshCommands.cpp, строка 60 · function

```
int32 ArgParse::ArgIndex(const TArray<FString> & Args,const FString & Target)
```

Возвращает результат Args.Find с аргументами Target. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 60–63

```
62 Возвращает Args.Find(Target)
```

<a id="sym-220837"></a>

## ArgParse::ArgExists

Plugins/Experimental/ChaosFlesh/Source/ChaosFleshEditor/Private/ChaosFlesh/Cmd/ChaosFleshCommands.cpp, строка 65 · function

```
bool ArgParse::ArgExists(const TArray<FString> & Args,const FString & Target)
```

AST · строки 65–68

```
67 Возвращает ArgIndex(Args, Target) != INDEX_NONE
```

<a id="sym-220838"></a>

## ArgParse::ArgStringValue

Plugins/Experimental/ChaosFlesh/Source/ChaosFleshEditor/Private/ChaosFlesh/Cmd/ChaosFleshCommands.cpp, строка 70 · function

```
bool ArgParse::ArgStringValue(const TArray<FString> & Args,const FString & Target,FString & Value)
```

AST · строки 70–85

```
72 Цикл — for (int32 i = 0; i < Args.Num() - 1; i++)
74   Если (Args[i] == Target)
76     Записывает в Value значение Args[i + 1]
77     Вызывает Value.RemoveFromStart(TEXT("'"))
78     Вызывает Value.RemoveFromStart(TEXT("\""))
79     Вызывает Value.RemoveFromEnd(TEXT("'"))
80     Вызывает Value.RemoveFromEnd(TEXT("\""))
81     Возвращает true
84 Возвращает false
```

<a id="sym-220839"></a>

## ArgParse::ArgFloatValue

Plugins/Experimental/ChaosFlesh/Source/ChaosFleshEditor/Private/ChaosFlesh/Cmd/ChaosFleshCommands.cpp, строка 87 · function

```
bool ArgParse::ArgFloatValue(const TArray<FString> & Args,const FString & Target,float & Value)
```

AST · строки 87–96

```
89 Объявляет — FString StrValue;
90 Если (ArgStringValue(Args, Target, StrValue))
92   Записывает в Value значение FCString::Atof(*StrValue)
93   Возвращает true
95 Возвращает false
```

<a id="sym-220840"></a>

## ArgParse::ArgIntValue

Plugins/Experimental/ChaosFlesh/Source/ChaosFleshEditor/Private/ChaosFlesh/Cmd/ChaosFleshCommands.cpp, строка 98 · function

```
bool ArgParse::ArgIntValue(const TArray<FString> & Args,const FString & Target,int32 & Value)
```

AST · строки 98–107

```
100 Объявляет — FString StrValue;
101 Если (ArgStringValue(Args, Target, StrValue))
103   Записывает в Value значение FCString::Atoi(*StrValue)
104   Возвращает true
106 Возвращает false
```

<a id="sym-220841"></a>

## FChaosFleshCommands::ImportFile

Plugins/Experimental/ChaosFlesh/Source/ChaosFleshEditor/Private/ChaosFlesh/Cmd/ChaosFleshCommands.cpp, строка 111 · function

```
void FChaosFleshCommands::ImportFile(const TArray<FString> & Args,UWorld * World)
```

AST · строки 111–142

```
113 Если (Args.Num() == 1)
116   Если (FPaths::FileExists(Args[0]))
118     Объявляет — auto Factory = NewObject<UFleshAssetFactory>();
119     Объявляет — UPackage* Package = CreatePackage(TEXT("/Game/FleshAsset"));
122     Объявляет — UFleshAsset* FleshAsset = static_cast<UFleshAsset*>(Factory->FactoryCreateNew(UFleshAsset::StaticClass(), Package, FName("FleshAsset"), RF_Standalone | RF_Public, NULL, GWarn));
123     Вызывает FAssetRegistryModule::AssetCreated(FleshAsset)
125     Объявляет — FFleshAssetEdit EditObject = FleshAsset->EditCollection();
126     Если (FFleshCollection* Collection = EditObject.GetFleshCollection())
128       Вызывает UE_LOGF(UChaosFleshCommandsLogging, Log, "FChaosFleshCommands::ImportFile")
129       Если (TUniquePtr<FFleshCollection> InCollection = FFleshAssetConversion::ImportTetFromFile(Args[0]))
131         Вызывает Collection->CopyMatchingAttributesFrom(*InCollection)
134     Вызывает Package->SetDirtyFlag(true)
138 Иначе
140   Вызывает UE_LOGF(UChaosFleshCommandsLogging, Error, "Failed to import file for flesh asset.")
```

<a id="sym-220842"></a>

## FChaosFleshCommands::FindQualifyingTetrahedra

Plugins/Experimental/ChaosFlesh/Source/ChaosFleshEditor/Private/ChaosFlesh/Cmd/ChaosFleshCommands.cpp, строка 145 · function

```
void FChaosFleshCommands::FindQualifyingTetrahedra(const TArray<FString> & Args,UWorld * World)
```

AST · строки 145–326

```
147 Если (USelection* SelectedActors = GEditor->GetSelectedActors())
149   Цикл — for (FSelectionIterator ActorIt(*SelectedActors); ActorIt; ++ActorIt)
151     Если (AActor* Actor = Cast<AActor>(*ActorIt))
153       Объявляет — const TSet<UActorComponent*>& Components = Actor->GetComponents();
154       Цикл — for (TSet<UActorComponent*>::TConstIterator CompIt = Components.CreateConstIterator(); CompIt; ++CompIt)
157         Если (UDeformableTetrahedralComponent* FleshComponent = Cast<UDeformableTetrahedralComponent >(*CompIt))
159           Если (const UFleshAsset* RestCollection = FleshComponent->GetRestCollection())
161             Объявляет — TSharedPtr<const FFleshCollection> FleshCollection = RestCollection->GetFleshCollection();
163             Объявляет — const TManagedArray<FIntVector4>* TetMesh = FleshCollection->FindAttribute<FIntVector4>( FTetrahedralCollection::TetrahedronAttribute, FTetrahedralCollection::TetrahedralGroup);
166             Объявляет — const TManagedArray<int32>* TetrahedronStart = FleshCollection->FindAttribute<int32>( FTetrahedralCollection::TetrahedronStartAttribute, FGeometryCollection::GeometryGroup);
169             Объявляет — const TManagedArray<int32>* TetrahedronCount = FleshCollection->FindAttribute<int32>( FTetrahedralCollection::TetrahedronCountAttribute, FGeometryCollection::GeometryGroup);
173             Объявляет — const UFleshDynamicAsset* DynamicCollection = FleshComponent->GetDynamicCollection();
174             Объявляет — const TManagedArray<FVector3f>* Vertex = DynamicCollection && DynamicCollection->FindPositions() && DynamicCollection->FindPositions()->Num() ? DynamicCollection->FindPositions() : FleshCollection->FindAttribute<FVector3f>("Vertex", "Vertices");
179             Объявляет — float MaxAR = TNumericLimits<float>::Max();
180             Объявляет — float MinVol = -TNumericLimits<float>::Max();
181             Объявляет — float XCoordGT = TNumericLimits<float>::Max();
182             Объявляет — float YCoordGT = TNumericLimits<float>::Max();
183             Объявляет — float ZCoordGT = TNumericLimits<float>::Max();
184             Объявляет — float XCoordLT = -TNumericLimits<float>::Max();
185             Объявляет — float YCoordLT = -TNumericLimits<float>::Max();
186             Объявляет — float ZCoordLT = -TNumericLimits<float>::Max();
187             Объявляет — bool bHideTets = false;
189             Вызывает ArgParse::ArgFloatValue(Args, FString(TEXT("MaxAR")), MaxAR)
190             Вызывает ArgParse::ArgFloatValue(Args, FString(TEXT("MinVol")), MinVol)
191             Вызывает ArgParse::ArgFloatValue(Args, FString(TEXT("XCoordGT")), XCoordGT)
192             Вызывает ArgParse::ArgFloatValue(Args, FString(TEXT("YCoordGT")), YCoordGT)
193             Вызывает ArgParse::ArgFloatValue(Args, FString(TEXT("ZCoordGT")), ZCoordGT)
194             Вызывает ArgParse::ArgFloatValue(Args, FString(TEXT("XCoordLT")), XCoordLT)
195             Вызывает ArgParse::ArgFloatValue(Args, FString(TEXT("YCoordLT")), YCoordLT)
196             Вызывает ArgParse::ArgFloatValue(Args, FString(TEXT("ZCoordLT")), ZCoordLT)
197             Записывает в bHideTets значение ArgParse::ArgExists(Args, FString(TEXT("HideTets")))
199             Объявляет — TArray<int32> Indices;
200             Цикл — for (int32 TetMeshIdx = 0; TetMeshIdx < TetrahedronStart->Num(); TetMeshIdx++)
202               Объявляет — const int32 TetMeshStart = (*TetrahedronStart)[TetMeshIdx];
203               Объявляет — const int32 TetMeshCount = (*TetrahedronCount)[TetMeshIdx];
205               Цикл — for (int32 i = 0; i < TetMeshCount; i++)
207                 Объявляет — const int32 Idx = TetMeshStart + i;
208                 Объявляет — const FIntVector4& Tet = (*TetMesh)[Idx];
210                 Объявляет — const int32 MaxIdx = FGenericPlatformMath::Max( FGenericPlatformMath::Max(Tet[0], Tet[1]), FGenericPlatformMath::Max(Tet[2], Tet[3]));
213                 Если (MaxIdx >= Vertex->Num())
215                   Переходит к следующей итерации — continue;
218                 Объявляет — Chaos::TTetrahedron<Chaos::FReal> Tetrahedron( (*Vertex)[Tet[0]], (*Vertex)[Tet[1]], (*Vertex)[Tet[2]], (*Vertex)[Tet[3]]);
224                 Если (MinVol != -TNumericLimits<float>::Max())
226                   Объявляет — float Vol = Tetrahedron.GetSignedVolume();
227                   Если (Vol < MinVol)
229                     Вызывает Indices.Add(Idx)
230                     Переходит к следующей итерации — continue;
233                 Если (MaxAR != TNumericLimits<float>::Max())
235                   Объявляет — float AR = Tetrahedron.GetAspectRatio();
236                   Если (AR > MaxAR)
238                     Вызывает Indices.Add(Idx)
239                     Переходит к следующей итерации — continue;
242                 Если (XCoordGT != TNumericLimits<float>::Max() || YCoordGT != TNumericLimits<float>::Max() || ZCoordGT != TNumericLimits<float>::Max())
246                   Объявляет — bool bAdd = true;
247                   Если (XCoordGT != TNumericLimits<float>::Max())
249                     Цикл — for (int32 j = 0; j < 4; j++)
249                       Обновляет bAdd операцией &= с (*Vertex)[Tet[j]][0] > XCoordGT
251                   Если (YCoordGT != TNumericLimits<float>::Max())
253                     Цикл — for (int32 j = 0; j < 4; j++)
253                       Обновляет bAdd операцией &= с (*Vertex)[Tet[j]][1] > YCoordGT
255                   Если (ZCoordGT != TNumericLimits<float>::Max())
257                     Цикл — for (int32 j = 0; j < 4; j++)
257                       Обновляет bAdd операцией &= с (*Vertex)[Tet[j]][2] > ZCoordGT
259                   Если (bAdd)
261                     Вызывает Indices.Add(Idx)
262                     Переходит к следующей итерации — continue;
265                 Если (XCoordLT != -TNumericLimits<float>::Max() || YCoordLT != -TNumericLimits<float>::Max() || ZCoordLT != -TNumericLimits<float>::Max())
269                   Объявляет — bool bAdd = true;
270                   Если (XCoordLT != -TNumericLimits<float>::Max())
272                     Цикл — for (int32 j = 0; j < 4; j++)
272                       Обновляет bAdd операцией &= с (*Vertex)[Tet[j]][0] < XCoordLT
274                   Если (YCoordLT != -TNumericLimits<float>::Max())
276                     Цикл — for (int32 j = 0; j < 4; j++)
276                       Обновляет bAdd операцией &= с (*Vertex)[Tet[j]][1] < YCoordLT
278                   Если (ZCoordLT != -TNumericLimits<float>::Max())
280                     Цикл — for (int32 j = 0; j < 4; j++)
280                       Обновляет bAdd операцией &= с (*Vertex)[Tet[j]][2] < ZCoordLT
282                   Если (bAdd)
284                     Вызывает Indices.Add(Idx)
285                     Переходит к следующей итерации — continue;
291             Если (bHideTets)
293               Вызывает FleshComponent->HideTetrahedra.Append(Indices)
296             Если (Indices.Num())
298               Объявляет — FString IndicesStr(TEXT("["));
299               Объявляет — int32 i = 0;
300               Цикл — for (; i < Indices.Num() - 1; i++)
302                 Вызывает IndicesStr.Append(FString::Printf(TEXT("%d "), Indices[i]))
304               Если (i < Indices.Num())
306                 Вызывает IndicesStr.Append(FString::Printf(TEXT("%d]"), Indices[i]))
308               Иначе
310                 Вызывает IndicesStr.Append(TEXT("]"))
312               Вызывает UE_LOGF(UChaosFleshCommandsLogging, Log, "ChaosDeformableCommands.FindQualifyingTetrahedra - '%ls.%ls' Found %d qualifying tetrahedra: \n%ls", *Actor->GetName(), *FleshComponent->GetName(), Indices.Num(), *IndicesStr)
```

<a id="sym-220843"></a>

## GeometryCacheTranslatorImpl::CreateObjectInstance

Plugins/Experimental/ChaosFlesh/Source/ChaosFleshEditor/Private/ChaosFlesh/Cmd/ChaosFleshCommands.cpp, строка 331 · function

```
T * GeometryCacheTranslatorImpl::CreateObjectInstance(UObject * & InParent,const FString & ObjectName,const EObjectFlags Flags)
```

AST · строки 331–374

```
334 Объявляет — UPackage* Package = nullptr;
335 Объявляет — FString NewPackageName;
338 Записывает в NewPackageName значение FPackageName::GetLongPackagePath(InParent->GetOutermost()->GetPathName()) + TEXT("/") + ObjectName
339 Записывает в NewPackageName значение UPackageTools::SanitizePackageName(NewPackageName)
340 Записывает в Package значение CreatePackage(*NewPackageName)
342 Объявляет — const FString SanitizedObjectName = ObjectTools::SanitizeObjectName(ObjectName);
344 Объявляет — T* ExistingTypedObject = FindObject<T>(Package, *SanitizedObjectName);
345 Объявляет — UObject* ExistingObject = FindObject<UObject>(Package, *SanitizedObjectName);
347 Если (ExistingTypedObject != nullptr)
349   Вызывает ExistingTypedObject->PreEditChange(nullptr)
351 Иначе
351   Если (ExistingObject != nullptr)
355     Объявляет — const bool bDeleteSucceeded = ObjectTools::DeleteSingleObject(ExistingObject);
357     Если (bDeleteSucceeded)
360       Вызывает CollectGarbage(GARBAGE_COLLECTION_KEEPFLAGS)
363       Записывает в Package значение CreatePackage(*NewPackageName)
364       Записывает в InParent значение Package
366     Иначе
369       Возвращает nullptr
373 Возвращает NewObject<T>(Package, FName(*SanitizedObjectName), Flags | RF_Public)
```

<a id="sym-220844"></a>

## GeometryCacheTranslatorImpl::GetMeshImportVertexMap

Plugins/Experimental/ChaosFlesh/Source/ChaosFleshEditor/Private/ChaosFlesh/Cmd/ChaosFleshCommands.cpp, строка 377 · function

```
TOptional<TArray<int32>> GeometryCacheTranslatorImpl::GetMeshImportVertexMap(const USkinnedAsset & SkeletalMeshAsset)
```

AST · строки 377–398

```
379 Объявляет — constexpr int32 LODIndex = 0;
380 Объявляет — const TOptional<TArray<int32>> None;
382 Объявляет — const FSkeletalMeshModel* const MLDModel = SkeletalMeshAsset.GetImportedModel();
383 Если (!MLDModel || !MLDModel->LODModels.IsValidIndex(LODIndex))
385   Возвращает None
388 Объявляет — const FSkeletalMeshLODModel& MLDLOD = MLDModel->LODModels[LODIndex];
389 Объявляет — const TArray<int32>& Map = MLDLOD.MeshToImportVertexMap;
390 Если (Map.IsEmpty())
392   Вызывает UE_LOGF(UChaosFleshCommandsLogging, Warning, "MeshToImportVertexMap is empty. MLDeformer Asset should be an imported SkeletalMesh (e.g. from fbx).")
394   Возвращает None
397 Возвращает Map
```

<a id="sym-220845"></a>

## FChaosFleshCommands::CreateGeometryCache

Plugins/Experimental/ChaosFlesh/Source/ChaosFleshEditor/Private/ChaosFlesh/Cmd/ChaosFleshCommands.cpp, строка 402 · function

```
void FChaosFleshCommands::CreateGeometryCache(const TArray<FString> & Args,UWorld * World)
```

AST · строки 402–776

```
404 Объявляет — FPlatformFileManager& FileManager = FPlatformFileManager::Get();
405 Объявляет — IPlatformFile& PlatformFile = FileManager.GetPlatformFile();
408 Объявляет — USelection* SelectedActors = GEditor->GetSelectedActors();
409 Если (!SelectedActors)
411   Вызывает UE_LOGF(UChaosFleshCommandsLogging, Error, "CreateGeometryCache - No ChaosCacheManager or Actor with FleshComponent(s) found in selection.")
413   Завершает вызов без значения
417 Объявляет — FString UsdFileOverride;
418 Объявляет — bool bUsdFile = ArgParse::ArgStringValue(Args, FString(TEXT("UsdFile")), UsdFileOverride);
420 Объявляет — float FrameRate = 24.;
421 Вызывает ArgParse::ArgFloatValue(Args, FString(TEXT("FrameRate")), FrameRate)
423 Объявляет — int MaxNumFrames = INT_MAX;
424 Вызывает ArgParse::ArgIntValue(Args, FString(TEXT("MaxNumFrames")), MaxNumFrames)
427 Объявляет — AChaosCacheManager* CacheManager = nullptr;
428 Если (bUsdFile)
430   Если (!PlatformFile.FileExists(*UsdFileOverride))
432     Вызывает UE_LOGF(UChaosFleshCommandsLogging, Error, "CreateGeometryCache - File not found: '%ls'", *UsdFileOverride)
434     Завершает вызов без значения
437 Иначе
439   Цикл — for (FSelectionIterator ActorIt(*SelectedActors); ActorIt; ++ActorIt)
441     Если (AActor* Actor = Cast<AActor>(*ActorIt))
443       Записывает в CacheManager значение Cast<AChaosCacheManager>(Actor)
444       Если (CacheManager)
446         Выходит из ближайшего цикла или switch — break;
450   Если (!CacheManager)
452     Вызывает UE_LOGF(UChaosFleshCommandsLogging, Error, "CreateGeometryCache - No ChaosCacheManager found in selection, and no cache file specified.")
454     Завершает вызов без значения
457 Объявляет — const TArray<FObservedComponent>& ObservedComponents = CacheManager ? CacheManager->GetObservedComponents() : TArray<FObservedComponent>();
461 Объявляет — TArray<UPackage*> PackagesToSave;
462 Объявляет — TArray<AActor*> Actors;
463 Цикл — for (FSelectionIterator ActorIt(*SelectedActors); ActorIt; ++ActorIt)
465   Объявляет — AActor* Actor = Cast<AActor>(*ActorIt);
466   Если (!Actor || Actor == CacheManager || Actors.Contains(Actor))
468     Переходит к следующей итерации — continue;
470   Вызывает Actors.Add(Actor)
476   Объявляет — TArray<UDeformableTetrahedralComponent*> FleshComponents;
477   Объявляет — TArray<FString> USDCacheFilePaths;
478   Объявляет — TArray<const USkeletalMesh*> SkeletalMeshComponents;
480   Объявляет — const TSet<UActorComponent*>& Components = Actor->GetComponents();
481   Цикл — for (TSet<UActorComponent*>::TConstIterator CompIt = Components.CreateConstIterator(); CompIt; ++CompIt)
483     Если (UDeformableTetrahedralComponent* FleshComponent = Cast<UDeformableTetrahedralComponent>(*CompIt))
485       Если (FleshComponents.Contains(FleshComponent))
487         Переходит к следующей итерации — continue;
490       Ветка препроцессора — #if USE_USD_SDK && DO_USD_CACHING
491         Если (bUsdFile)
493           Вызывает FleshComponents.Add(FleshComponent)
494           Вызывает USDCacheFilePaths.Add(UsdFileOverride)
496         Иначе
498           Перебор — for (const FObservedComponent& ObservedComponent : ObservedComponents)
500             Объявляет — FString CacheFilePath = Chaos::FFleshCacheAdapter::GetUSDCacheFilePathRO(ObservedComponent, FleshComponent);
501             Если (PlatformFile.FileExists(*CacheFilePath))
503               Вызывает FleshComponents.Add(FleshComponent)
504               Вызывает USDCacheFilePaths.Add(CacheFilePath)
506             Иначе
508               Вызывает UE_LOGF(UChaosFleshCommandsLogging, Warning, "CreateGeometryCache - Failed to find USD file: '%ls'", *CacheFilePath)
516     Иначе
516       Если (const USkeletalMeshComponent* SkeletalMeshComponent = Cast<const USkeletalMeshComponent>(*CompIt))
518         Если (const USkeletalMesh* SkeletalMesh = SkeletalMeshComponent->GetSkeletalMeshAsset())
520           Вызывает SkeletalMeshComponents.Add(SkeletalMesh)
524   Если (FleshComponents.IsEmpty() || SkeletalMeshComponents.IsEmpty())
526     Вызывает UE_LOGF(UChaosFleshCommandsLogging, Warning, "CreateGeometryCache - Failed to find any FleshComponents with a valid simulation cache file and a skeletal mesh component for actor: '%ls'", *Actor->GetName())
529     Переходит к следующей итерации — continue;
536   Объявляет — UObject* InParent = Actor;
537   Объявляет — EObjectFlags Flags = RF_Public | RF_Standalone;
539   Объявляет — FString GCName = FPaths::GetBaseFilename(InParent->GetName());
540   Записывает в GCName значение FPaths::SetExtension(GCName, FString(TEXT("uasset")))
542   Объявляет — UGeometryCache* GeometryCache = GeometryCacheTranslatorImpl::CreateObjectInstance<UGeometryCache>( InParent, GCName, Flags);
547   Если (!GeometryCache)
549     Вызывает UE_LOGF(UChaosFleshCommandsLogging, Error, "CreateGeometryCache - Failed to create geometry cache instance for actor: '%ls'", *InParent->GetName())
552     Переходит к следующей итерации — continue;
554   Иначе
556     Вызывает UE_LOGF(UChaosFleshCommandsLogging, Log, "CreateGeometryCache - Created geometry cache instance: '%ls'", *GeometryCache->GetName())
561   Цикл — for (int32 i = 0; i < FleshComponents.Num(); i++)
563     Объявляет — UDeformableTetrahedralComponent* FleshComponent = FleshComponents[i];
564     Объявляет — const FString& USDCacheFilePath = USDCacheFilePaths[i];
566     Объявляет — const UFleshAsset* RestCollection = FleshComponent->GetRestCollection();
567     Если (!RestCollection)
569       Переходит к следующей итерации — continue;
571     Объявляет — TSharedPtr<const FFleshCollection> FleshCollection = RestCollection->GetFleshCollection();
572     Если (!FleshCollection)
574       Переходит к следующей итерации — continue;
577     Объявляет — const TManagedArray<FVector3f>* RestVertices = RestCollection->FindPositions();
580     Объявляет — const TManagedArray<FIntVector4>* TetMesh = FleshCollection->FindAttribute<FIntVector4>( FTetrahedralCollection::TetrahedronAttribute, FTetrahedralCollection::TetrahedralGroup);
583     Объявляет — const TManagedArray<int32>* TetrahedronStart = FleshCollection->FindAttribute<int32>( FTetrahedralCollection::TetrahedronStartAttribute, FGeometryCollection::GeometryGroup);
586     Объявляет — const TManagedArray<int32>* TetrahedronCount = FleshCollection->FindAttribute<int32>( FTetrahedralCollection::TetrahedronCountAttribute, FGeometryCollection::GeometryGroup);
590     Объявляет — GeometryCollection::Facades::FTetrahedralBindings TetBindings(*FleshCollection);
592     Объявляет — const int32 LODIndex = 0;
593     Перебор — for (const USkeletalMesh* SkeletalMesh : SkeletalMeshComponents)
595       Объявляет — TOptional<TArray<int32>> OptionalMap = GeometryCacheTranslatorImpl::GetMeshImportVertexMap(*SkeletalMesh);
596       Объявляет — const TArray<int32>* MeshToImportVertexMap = OptionalMap.IsSet() ? &OptionalMap.GetValue() : nullptr;
602       Объявляет — FString MeshId = ChaosFlesh::GetMeshId(SkeletalMesh, false);
603       Объявляет — FName MeshIdName(MeshId);
604       Объявляет — const int32 TetIndex = TetBindings.GetTetMeshIndex(MeshIdName, LODIndex);
605       Если (TetIndex == INDEX_NONE)
607         Вызывает UE_LOGF(UChaosFleshCommandsLogging, Error, "CreateGeometryCache - No tet mesh index associated with mesh '%ls' LOD: %d", *MeshId, LODIndex)
610         Переходит к следующей итерации — continue;
612       Если (!TetBindings.ReadBindingsGroup(TetIndex, MeshIdName, LODIndex))
614         Вызывает UE_LOGF(UChaosFleshCommandsLogging, Error, "CreateGeometryCache - Failed to read bindings group associated with mesh '%ls' LOD: %d", *MeshId, LODIndex)
617         Переходит к следующей итерации — continue;
620       Объявляет — TUniquePtr<GeometryCollection::Facades::FTetrahedralBindings::Evaluator> BindingsEvalPtr = TetBindings.InitEvaluator(RestVertices);
622       Объявляет — const GeometryCollection::Facades::FTetrahedralBindings::Evaluator& BindingsEval = *BindingsEvalPtr.Get();
623       Если (!BindingsEval.IsValid())
625         Вызывает UE_LOGF(UChaosFleshCommandsLogging, Error, "CreateGeometryCache - Bindings group associated with mesh '%ls' LOD: %d has invalid data.", *MeshId, LODIndex)
628         Переходит к следующей итерации — continue;
630       Ветка препроцессора — #if USE_USD_SDK && DO_USD_CACHING
631         Объявляет — const int32 NumVertices = BindingsEval.NumVertices();
633         Объявляет — TArray<TArray<FVector3f>> FramePositions;
638         Объявляет — UE::FUsdStage USDStage;
639         Если (!UE::ChaosCachingUSD::OpenStage(USDCacheFilePath, USDStage))
642           Переходит к следующей итерации — continue;
644         Иначе
646           Вызывает UE_LOGF(UChaosFleshCommandsLogging, Log, "CreateGeometryCache - Opened USD stage: '%ls'", *USDCacheFilePath)
651         Объявляет — FString PrimPath = UsdUtils::GetPrimPathForObject(FleshComponent);
652         Объявляет — TArray<double> TimeSamples;
653         Если (!UE::ChaosCachingUSD::ReadTimeSamples(USDStage, PrimPath, TimeSamples))
656           Переходит к следующей итерации — continue;
659         Если (TimeSamples.Num() > 1)
661           Объявляет — float MinTime = TimeSamples[0];
662           Объявляет — float MaxTime = TimeSamples[TimeSamples.Num() - 1];
663           Объявляет — float DeltaTime = 1. / FMath::Max(1.,FrameRate);
664           Объявляет — float TotalCacheTime = MaxTime - MinTime;
666           Объявляет — int NumSamples = FMath::Min(MaxNumFrames, TotalCacheTime / DeltaTime);
667           Вызывает TimeSamples.SetNumUninitialized(NumSamples)
669           Объявляет — float CurrentTime = MinTime;
670           Цикл — for (int SampleIdx = 0; SampleIdx < NumSamples; SampleIdx++)
672             Вызывает ensure(MinTime <= CurrentTime && CurrentTime <= MaxTime)
673             Записывает в TimeSamples[SampleIdx] значение CurrentTime
674             Обновляет CurrentTime операцией += с DeltaTime
683         Вызывает UE_LOGF(UChaosFleshCommandsLogging, Log, "CreateGeometryCache - FleshComponent '%ls' deforming SkeleltalMesh '%ls' render geometry over %d time samples...", *FleshComponent->GetName(), *SkeletalMesh->GetName(), TimeSamples.Num())
687         Вызывает FramePositions.SetNum(TimeSamples.Num())
689         Объявляет — TArray<Chaos::TVector<Chaos::FRealSingle, 3>> CurrTetVertices;
690         Объявляет — int32 CurrTimeIndex = 0;
691         Перебор — for (const double Time : TimeSamples)
693           Если (!UE::ChaosCachingUSD::ReadPoints( USDStage, PrimPath, UE::ChaosCachingUSD::GetPointsAttrName(), Time, CurrTetVertices))
697             Переходит к следующей итерации — continue;
700           Объявляет — TArray<FVector3f>& CurrFramePositions = FramePositions[CurrTimeIndex++];
701           Вызывает CurrFramePositions.SetNumUninitialized(NumVertices)
702           Цикл — for (int j = 0; j < NumVertices; j++)
704             Записывает в CurrFramePositions[j] значение BindingsEval.GetEmbeddedPosition(j, CurrTetVertices)
708         Вызывает UE::ChaosCachingUSD::CloseStage(USDStage)
714         Вызывает UE_LOGF(UChaosFleshCommandsLogging, Log, "CreateGeometryCache - FleshComponent '%ls' writing deformed SkeleltalMesh '%ls' render geometry to geometry cache: '%ls'", *FleshComponent->GetName(), *SkeletalMesh->GetName(), *GeometryCache->GetName())
718         Объявляет — UE::GeometryCacheHelpers::FGeometryCacheConstantTopologyWriter::FConfig Config;
719         Записывает в Config.FPS значение FrameRate
720         Объявляет — UE::GeometryCacheHelpers::FGeometryCacheConstantTopologyWriter Writer(*GeometryCache, Config);
723         Объявляет — const int32 Index = UE::GeometryCacheHelpers::AddTrackWriterFromSkinnedAsset(Writer, *SkeletalMesh);
724         Если (Index == INDEX_NONE)
726           Вызывает UE_LOGF(UChaosFleshCommandsLogging, Error, "CreateGeometryCache - FleshComponent '%ls' failed to write topology to geometry cache.", *FleshComponent->GetName())
729           Переходит к следующей итерации — continue;
732         Объявляет — UE::GeometryCacheHelpers::FGeometryCacheConstantTopologyWriter::FTrackWriter& TrackWriter = Writer.GetTrackWriter(Index);
733         Если (MeshToImportVertexMap)
735           Вызывает TrackWriter.ImportedVertexNumbers.SetNum(MeshToImportVertexMap->Num())
736           Цикл — for (int32 j = 0; j < MeshToImportVertexMap->Num(); j++)
738             Записывает в TrackWriter.ImportedVertexNumbers[j] значение (*MeshToImportVertexMap)[j]
742         Объявляет — TArrayView<TArray<FVector3f>> FramePositionsView(FramePositions);
743         Если (!TrackWriter.WriteAndClose(FramePositionsView))
745           Вызывает UE_LOGF(UChaosFleshCommandsLogging, Error, "CreateGeometryCache - FleshComponent '%ls' failed to write vertices track to geometry cache.", *FleshComponent->GetName())
748           Переходит к следующей итерации — continue;
751         Вызывает UE_LOGF(UChaosFleshCommandsLogging, Log, "CreateGeometryCache - FleshComponent '%ls' wrote %d frames of %d vertices to geometry cache: '%ls'", *FleshComponent->GetName(), FramePositions.Num(), NumVertices, *GeometryCache->GetName())
755         Вызывает PackagesToSave.AddUnique(GeometryCache->GetOutermost())
757         Ветка препроцессора — #else // USE_USD_SDK && DO_USD_CACHING
759           Вызывает UE_LOGF(UChaosFleshCommandsLogging, Error, "USD Caching is not supported on this platform.")
760           Завершает вызов без значения
766 Если (!PackagesToSave.IsEmpty())
769   Объявляет — constexpr bool bCheckDirty = false;
770   Объявляет — constexpr bool bPromptToSave = true;
771   Вызывает FEditorFileUtils::PromptForCheckoutAndSave( PackagesToSave, bCheckDirty, bPromptToSave, FText::FromString(FString(TEXT("Save GeometryCache"))), FText::FromString(FString(TEXT("Save new GeometryCache assets."))))
```

<a id="sym-220846"></a>

## DEFINE_LOG_CATEGORY_STATIC

Plugins/Experimental/ChaosFlesh/Source/ChaosFleshEditor/Private/ChaosFlesh/Cmd/FleshAssetConversion.cpp, строка 10 · prototype

```
DEFINE_LOG_CATEGORY_STATIC(UFleshAssetConversionLogging,Log,All)
```

[Одноимённые определения макроса](macros.md#macro-424)

<a id="sym-220847"></a>

## FFleshAssetConversion::ImportTetFromFile

Plugins/Experimental/ChaosFlesh/Source/ChaosFleshEditor/Private/ChaosFlesh/Cmd/FleshAssetConversion.cpp, строка 162 · function

```
TUniquePtr<FFleshCollection> FFleshAssetConversion::ImportTetFromFile(const FString & Filename)
```

AST · строки 162–180

```
164 Вызывает ensure(false)
179 Возвращает nullptr
```

<a id="sym-220848"></a>

## FChaosFleshEditorStyle::FChaosFleshEditorStyle

Plugins/Experimental/ChaosFlesh/Source/ChaosFleshEditor/Private/ChaosFlesh/Editor/FleshEditorStyle.h, строка 12 · function

```
FChaosFleshEditorStyle::FChaosFleshEditorStyle()
```

AST · строки 12–23

```
12 Инициализирует — : FSlateStyleSet("ChaosFleshEditorStyle")
14 Объявляет — const FVector2D Icon16x16(16.f, 16.f);
15 Объявляет — const FVector2D Icon64x64(64.f, 64.f);
17 Вызывает SetContentRoot(IPluginManager::Get().FindPlugin("ChaosFlesh")->GetBaseDir() / TEXT("Resources"))
18 Вызывает Set("ClassIcon.ChaosDeformableSolver", new FSlateVectorImageBrush(RootToContentDir(TEXT("ChaosSolver_16.svg")), Icon16x16))
19 Вызывает Set("ClassThumbnail.ChaosDeformableSolver", new FSlateVectorImageBrush(RootToContentDir(TEXT("ChaosSolver_64.svg")), Icon64x64))
20 Вызывает Set("ClassIcon.FleshAsset", new FSlateVectorImageBrush(RootToContentDir(TEXT("FleshAsset_16x.svg")), Icon16x16))
21 Вызывает Set("ClassThumbnail.FleshAsset", new FSlateVectorImageBrush(RootToContentDir(TEXT("FleshAsset_16x.svg")), Icon64x64))
22 Вызывает FSlateStyleRegistry::RegisterSlateStyle(*this)
```

<a id="sym-220849"></a>

## FChaosFleshEditorStyle::~FChaosFleshEditorStyle

Plugins/Experimental/ChaosFlesh/Source/ChaosFleshEditor/Private/ChaosFlesh/Editor/FleshEditorStyle.h, строка 25 · function

```
FChaosFleshEditorStyle::~FChaosFleshEditorStyle()
```

Передаёт управление FSlateStyleRegistry::UnRegisterSlateStyle с аргументами *this. Сам вызов записан как отдельная инструкция.

AST · строки 25–28

```
27 Вызывает FSlateStyleRegistry::UnRegisterSlateStyle(*this)
```

<a id="sym-220850"></a>

## FChaosFleshEditorStyle::Get

Plugins/Experimental/ChaosFlesh/Source/ChaosFleshEditor/Private/ChaosFlesh/Editor/FleshEditorStyle.h, строка 32 · function

```
FChaosFleshEditorStyle & FChaosFleshEditorStyle::Get()
```

Границы Ctags · строки 32–39

```
34 Если (!Singleton.IsSet())
36   Вызывает Singleton.Emplace()
38 Возвращает Singleton.GetValue()
```

<a id="sym-220851"></a>

## FChaosFleshEditorStyle::Destroy

Plugins/Experimental/ChaosFlesh/Source/ChaosFleshEditor/Private/ChaosFlesh/Editor/FleshEditorStyle.h, строка 41 · function

```
void FChaosFleshEditorStyle::Destroy()
```

Передаёт управление Singleton.Reset без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 41–44

```
43 Вызывает Singleton.Reset()
```

<a id="sym-220852"></a>

## UE::Flesh::Private::FFleshFiberFieldRenderableType::UE_DATAFLOW_IRENDERABLE_PRIMARY_TYPE

Plugins/Experimental/ChaosFlesh/Source/ChaosFleshEditor/Private/ChaosFleshRendering/FleshFiberFieldRenderableType.cpp, строка 36 · prototype

```
UE::Flesh::Private::FFleshFiberFieldRenderableType::UE_DATAFLOW_IRENDERABLE_PRIMARY_TYPE(FManagedArrayCollection,Collection)
```

[Одноимённые определения макроса](macros.md#macro-1912)

<a id="sym-220853"></a>

## UE::Flesh::Private::FFleshFiberFieldRenderableType::UE_DATAFLOW_IRENDERABLE_RENDER_GROUP

Plugins/Experimental/ChaosFlesh/Source/ChaosFleshEditor/Private/ChaosFleshRendering/FleshFiberFieldRenderableType.cpp, строка 37 · prototype

```
UE::Flesh::Private::FFleshFiberFieldRenderableType::UE_DATAFLOW_IRENDERABLE_RENDER_GROUP(FiberField)
```

[Одноимённые определения макроса](macros.md#macro-1913)

<a id="sym-220854"></a>

## UE::Flesh::Private::FFleshFiberFieldRenderableType::UE_DATAFLOW_IRENDERABLE_VIEW_MODE

Plugins/Experimental/ChaosFlesh/Source/ChaosFleshEditor/Private/ChaosFleshRendering/FleshFiberFieldRenderableType.cpp, строка 38 · prototype

```
UE::Flesh::Private::FFleshFiberFieldRenderableType::UE_DATAFLOW_IRENDERABLE_VIEW_MODE(UE::Dataflow::FDataflowConstruction3DViewMode)
```

[Одноимённые определения макроса](macros.md#macro-1915)

<a id="sym-220855"></a>

## UE::Flesh::Private::FFleshFiberFieldRenderableType::UE_DATAFLOW_IRENDERABLE_SETTINGS

Plugins/Experimental/ChaosFlesh/Source/ChaosFleshEditor/Private/ChaosFleshRendering/FleshFiberFieldRenderableType.cpp, строка 39 · prototype

```
UE::Flesh::Private::FFleshFiberFieldRenderableType::UE_DATAFLOW_IRENDERABLE_SETTINGS(UDataflowFleshFiberFieldRenderSettings)
```

[Одноимённые определения макроса](macros.md#macro-1914)

<a id="sym-220856"></a>

## UE::Flesh::Private::FFleshFiberFieldRenderableType::FFleshFiberFieldRenderableType

Plugins/Experimental/ChaosFlesh/Source/ChaosFleshEditor/Private/ChaosFleshRendering/FleshFiberFieldRenderableType.cpp, строка 42 · function

```
UE::Flesh::Private::FFleshFiberFieldRenderableType::FFleshFiberFieldRenderableType()
```

AST · строки 42–45

```
44 Записывает в Material значение UE::Dataflow::RenderMaterial::GetDataflowLinesMaterial()
```

<a id="sym-220857"></a>

## UE::Flesh::Private::FFleshFiberFieldRenderableType::CanRender

Plugins/Experimental/ChaosFlesh/Source/ChaosFleshEditor/Private/ChaosFleshRendering/FleshFiberFieldRenderableType.cpp, строка 48 · function

```
bool UE::Flesh::Private::FFleshFiberFieldRenderableType::CanRender(const UE::Dataflow::FRenderableTypeInstance & Instance) const
```

AST · строки 48–56

```
50 Объявляет — const FManagedArrayCollection& Collection = GetCollection(Instance);
52 Возвращает Collection.HasGroup(FTetrahedralCollection::TetrahedralGroup) && Collection.HasAttribute("Tetrahedron", FTetrahedralCollection::TetrahedralGroup) && Collection.HasAttribute("FiberDirection", FTetrahedralCollection::TetrahedralGroup) && Collection.HasGroup(FGeometryCollection::VerticesGroup)
```

<a id="sym-220858"></a>

## UE::Flesh::Private::FFleshFiberFieldRenderableType::GetPrimitiveComponents

Plugins/Experimental/ChaosFlesh/Source/ChaosFleshEditor/Private/ChaosFleshRendering/FleshFiberFieldRenderableType.cpp, строка 58 · function

```
void UE::Flesh::Private::FFleshFiberFieldRenderableType::GetPrimitiveComponents(const UE::Dataflow::FRenderableTypeInstance & Instance,UE::Dataflow::FRenderableComponents & OutComponents) const
```

AST · строки 58–108

```
60 Объявляет — const UDataflowFleshFiberFieldRenderSettings* Settings = Instance.GetTypedRenderSettings<UDataflowFleshFiberFieldRenderSettings>();
61 Если (Settings && Settings->bVisible)
63   Объявляет — const FManagedArrayCollection& Collection = GetCollection(Instance);
65   Если (Collection.HasGroup(FTetrahedralCollection::TetrahedralGroup) && Collection.HasAttribute("Tetrahedron", FTetrahedralCollection::TetrahedralGroup) && Collection.HasAttribute("FiberDirection", FTetrahedralCollection::TetrahedralGroup) && Collection.HasGroup(FGeometryCollection::VerticesGroup) && Collection.HasAttribute("Vertex", FGeometryCollection::VerticesGroup))
71     Объявляет — const TManagedArray<FVector3f>& Vertex = Collection.GetAttribute<FVector3f>("Vertex", FGeometryCollection::VerticesGroup);
72     Объявляет — const TManagedArray<FIntVector4>& Tetrahedron = Collection.GetAttribute<FIntVector4>("Tetrahedron", FTetrahedralCollection::TetrahedralGroup);
73     Объявляет — const TManagedArray<FVector3f>& FiberDirection = Collection.GetAttribute<FVector3f>("FiberDirection", FTetrahedralCollection::TetrahedralGroup);
75     Объявляет — TArray<FRenderableLine> RenderableLines;
76     Вызывает RenderableLines.SetNumUninitialized(Tetrahedron.Num())
78     Если (Tetrahedron.Num() > 0)
80       Цикл — for (int32 Idx = 0; Idx < Tetrahedron.Num(); ++Idx)
82         Объявляет — FColor Color = Settings->Color.ToFColor(true);
83         Записывает в Color значение Color.WithAlpha(255)
85         Объявляет — int32 A = Tetrahedron[Idx].X;
86         Объявляет — int32 B = Tetrahedron[Idx].Y;
87         Объявляет — int32 C = Tetrahedron[Idx].Z;
88         Объявляет — int32 D = Tetrahedron[Idx].W;
90         Объявляет — FVector3f TetrahedronCenter = 0.25 * (Vertex[A] + Vertex[B] + Vertex[C] + Vertex[D]);
92         Объявляет — FVector Start = FVector(TetrahedronCenter);
93         Объявляет — FVector End = FVector(TetrahedronCenter) + FVector(FiberDirection[Idx]) * Settings->LengthScalar;
95         Записывает в RenderableLines[Idx] значение FRenderableLine(Start, End, Color, Settings->LineThickness)
98       Объявляет — static const FName LineComponentName = TEXT("FiberField");
100       Если (ULineSetComponent* LineComponent = OutComponents.AddNewComponent<ULineSetComponent>(LineComponentName))
102         Вызывает LineComponent->AddLines(RenderableLines)
103         Вызывает LineComponent->SetLineMaterial(Material)
```

<a id="sym-220859"></a>

## UE::Flesh::Private::RegisterFleshFiberFieldRenderableTypes

Plugins/Experimental/ChaosFlesh/Source/ChaosFleshEditor/Private/ChaosFleshRendering/FleshFiberFieldRenderableType.cpp, строка 115 · function

```
void UE::Flesh::Private::RegisterFleshFiberFieldRenderableTypes()
```

AST · строки 115–127

```
117 Вызывает UE_DATAFLOW_REGISTER_RENDERABLE_TYPE(FFleshFiberFieldRenderableType)
119 Объявляет — static const FName FiberFieldCategoryName(TEXT("FiberField"));
121 Вызывает UDataflowRenderableTypeSettings::RegisterSection( UDataflowFleshFiberFieldRenderSettings::StaticClass(), "FiberField", LOCTEXT("FiberField", "FiberField"), { FiberFieldCategoryName } )
```

<a id="sym-220860"></a>

## UE::Flesh::Private::RegisterFleshFiberFieldRenderableTypes

Plugins/Experimental/ChaosFlesh/Source/ChaosFleshEditor/Private/ChaosFleshRendering/FleshFiberFieldRenderableType.h, строка 34 · prototype

```
void UE::Flesh::Private::RegisterFleshFiberFieldRenderableTypes()
```

[Разбор связанной реализации](symbols-0221.md#sym-220859)

<a id="sym-220861"></a>

## UE::Flesh::Private::FFleshTetrahedronRenderableType::UE_DATAFLOW_IRENDERABLE_PRIMARY_TYPE

Plugins/Experimental/ChaosFlesh/Source/ChaosFleshEditor/Private/ChaosFleshRendering/FleshTetrahedronRenderableType.cpp, строка 36 · prototype

```
UE::Flesh::Private::FFleshTetrahedronRenderableType::UE_DATAFLOW_IRENDERABLE_PRIMARY_TYPE(FManagedArrayCollection,Collection)
```

[Одноимённые определения макроса](macros.md#macro-1912)

<a id="sym-220862"></a>

## UE::Flesh::Private::FFleshTetrahedronRenderableType::UE_DATAFLOW_IRENDERABLE_RENDER_GROUP

Plugins/Experimental/ChaosFlesh/Source/ChaosFleshEditor/Private/ChaosFleshRendering/FleshTetrahedronRenderableType.cpp, строка 37 · prototype

```
UE::Flesh::Private::FFleshTetrahedronRenderableType::UE_DATAFLOW_IRENDERABLE_RENDER_GROUP(TetraHedron)
```

[Одноимённые определения макроса](macros.md#macro-1913)

<a id="sym-220863"></a>

## UE::Flesh::Private::FFleshTetrahedronRenderableType::UE_DATAFLOW_IRENDERABLE_VIEW_MODE

Plugins/Experimental/ChaosFlesh/Source/ChaosFleshEditor/Private/ChaosFleshRendering/FleshTetrahedronRenderableType.cpp, строка 38 · prototype

```
UE::Flesh::Private::FFleshTetrahedronRenderableType::UE_DATAFLOW_IRENDERABLE_VIEW_MODE(UE::Dataflow::FDataflowConstruction3DViewMode)
```

[Одноимённые определения макроса](macros.md#macro-1915)

<a id="sym-220864"></a>

## UE::Flesh::Private::FFleshTetrahedronRenderableType::UE_DATAFLOW_IRENDERABLE_SETTINGS

Plugins/Experimental/ChaosFlesh/Source/ChaosFleshEditor/Private/ChaosFleshRendering/FleshTetrahedronRenderableType.cpp, строка 39 · prototype

```
UE::Flesh::Private::FFleshTetrahedronRenderableType::UE_DATAFLOW_IRENDERABLE_SETTINGS(UDataflowFleshTetrahedronRenderSettings)
```

[Одноимённые определения макроса](macros.md#macro-1914)

<a id="sym-220865"></a>

## UE::Flesh::Private::FFleshTetrahedronRenderableType::FFleshTetrahedronRenderableType

Plugins/Experimental/ChaosFlesh/Source/ChaosFleshEditor/Private/ChaosFleshRendering/FleshTetrahedronRenderableType.cpp, строка 42 · function

```
UE::Flesh::Private::FFleshTetrahedronRenderableType::FFleshTetrahedronRenderableType()
```

AST · строки 42–45

```
44 Записывает в Material значение UE::Dataflow::RenderMaterial::GetDataflowLinesMaterial()
```

<a id="sym-220866"></a>

## UE::Flesh::Private::FFleshTetrahedronRenderableType::CanRender

Plugins/Experimental/ChaosFlesh/Source/ChaosFleshEditor/Private/ChaosFleshRendering/FleshTetrahedronRenderableType.cpp, строка 48 · function

```
bool UE::Flesh::Private::FFleshTetrahedronRenderableType::CanRender(const UE::Dataflow::FRenderableTypeInstance & Instance) const
```

AST · строки 48–55

```
50 Объявляет — const FManagedArrayCollection& Collection = GetCollection(Instance);
51 Возвращает Collection.HasGroup(FTetrahedralCollection::TetrahedralGroup) && Collection.HasAttribute(FTetrahedralCollection::TetrahedronAttribute, FTetrahedralCollection::TetrahedralGroup) && Collection.HasAttribute(FTetrahedralCollection::TetrahedronStartAttribute, FGeometryCollection::GeometryGroup) && Collection.HasAttribute(FTetrahedralCollection::TetrahedronCountAttribute, FGeometryCollection::GeometryGroup)
```

<a id="sym-220867"></a>

## UE::Flesh::Private::FFleshTetrahedronRenderableType::GetPrimitiveComponents

Plugins/Experimental/ChaosFlesh/Source/ChaosFleshEditor/Private/ChaosFleshRendering/FleshTetrahedronRenderableType.cpp, строка 57 · function

```
void UE::Flesh::Private::FFleshTetrahedronRenderableType::GetPrimitiveComponents(const UE::Dataflow::FRenderableTypeInstance & Instance,UE::Dataflow::FRenderableComponents & OutComponents) const
```

AST · строки 57–180

```
59 Объявляет — const UDataflowFleshTetrahedronRenderSettings* Settings = Instance.GetTypedRenderSettings<UDataflowFleshTetrahedronRenderSettings>();
60 Если (!Settings || !Settings->bVisible)
62   Завершает вызов без значения
65 Если (Settings)
67   Объявляет — using namespace UE::Dataflow;
69   Объявляет — static FName BaseParentName = TEXT("Tetrahedrons");
70   Объявляет — UPrimitiveComponent* ParentComponent = OutComponents.AddNewComponent<UStaticMeshComponent>(BaseParentName);
71   Если (!ParentComponent)
73     Завершает вызов без значения
76   Объявляет — const FManagedArrayCollection& Collection = GetCollection(Instance);
78   Если (Collection.HasGroup(FTetrahedralCollection::TetrahedralGroup) && Collection.HasAttribute(FTetrahedralCollection::TetrahedronAttribute, FTetrahedralCollection::TetrahedralGroup) && Collection.HasAttribute(FTetrahedralCollection::TetrahedronStartAttribute, FGeometryCollection::GeometryGroup) && Collection.HasAttribute(FTetrahedralCollection::TetrahedronCountAttribute, FGeometryCollection::GeometryGroup) && Collection.HasAttribute(FTransformCollection::ParentAttribute, FTransformCollection::TransformGroup) && Collection.HasAttribute(FTransformCollection::TransformAttribute, FTransformCollection::TransformGroup) && Collection.HasAttribute("Vertex", FGeometryCollection::VerticesGroup) && Collection.HasAttribute("VertexStart", FGeometryCollection::GeometryGroup) && Collection.HasAttribute("VertexCount", FGeometryCollection::GeometryGroup) && Collection.HasAttribute("TetrahedronStart", FGeometryCollection::GeometryGroup) && Collection.HasAttribute("TetrahedronCount", FGeometryCollection::GeometryGroup) && Collection.HasAttribute("Tetrahedron", "Tetrahedral") && Collection.HasAttribute("TransformIndex", FGeometryCollection::GeometryGroup))
92     Объявляет — auto ToD = [](FVector3f V) { return FVector3d(V.X, V.Y, V.Z); };
93     Объявляет — auto ToF = [](FVector3d V) { return FVector3f(V.X, V.Y, V.Z); };
95     Объявляет — const TManagedArray<int32>& Parents = Collection.GetAttribute<int32>(FTransformCollection::ParentAttribute, FTransformCollection::TransformGroup);
96     Объявляет — const TManagedArray<FTransform3f>& Transforms = Collection.GetAttribute<FTransform3f>(FTransformCollection::TransformAttribute, FTransformCollection::TransformGroup);
97     Объявляет — const TManagedArray<FVector3f>& Vertex = Collection.GetAttribute<FVector3f>("Vertex", FGeometryCollection::VerticesGroup);
98     Объявляет — const TManagedArray<int32>& VertexStart = Collection.GetAttribute<int32>("VertexStart", FGeometryCollection::GeometryGroup);
99     Объявляет — const TManagedArray<int32>& VertexCount = Collection.GetAttribute<int32>("VertexCount", FGeometryCollection::GeometryGroup);
100     Объявляет — const TManagedArray<int32>& TetrahedronStart = Collection.GetAttribute<int32>("TetrahedronStart", FGeometryCollection::GeometryGroup);
101     Объявляет — const TManagedArray<int32>& TetrahedronCount = Collection.GetAttribute<int32>("TetrahedronCount", FGeometryCollection::GeometryGroup);
102     Объявляет — const TManagedArray<FIntVector4>& Tetrahedrons = Collection.GetAttribute<FIntVector4>("Tetrahedron", "Tetrahedral");
103     Объявляет — const TManagedArray<int32>& GeometryToTransformIndex = Collection.GetAttribute<int32>("TransformIndex", FGeometryCollection::GeometryGroup);
105     Объявляет — TArray<FTransform> RootSpaceTransforms;
106     Вызывает GeometryCollectionAlgo::GlobalMatrices(Transforms, Parents, RootSpaceTransforms)
108     Цикл — for (int GeometryIdx = 0; GeometryIdx < Collection.NumElements(FGeometryCollection::GeometryGroup); GeometryIdx++)
110       Объявляет — TArray<FVector3f> VerticesInCollectionSpace;
110       Вызывает VerticesInCollectionSpace.AddUninitialized(VertexCount[GeometryIdx])
111       Объявляет — TArray<FVector3f> SplitVertices;
113       Объявляет — const int32 TransformIndex = GeometryToTransformIndex[GeometryIdx];
116       Объявляет — const int32 GlobalVertexOffset = VertexStart[GeometryIdx];
117       Цикл — for (int32 LocalVertexIdx = 0; LocalVertexIdx < VertexCount[GeometryIdx]; ++LocalVertexIdx)
119         Записывает в VerticesInCollectionSpace[LocalVertexIdx] значение ToF(RootSpaceTransforms[TransformIndex].TransformPosition(ToD(Vertex[GlobalVertexOffset + LocalVertexIdx])))
122       Если (TetrahedronCount[GeometryIdx] > 0)
124         Объявляет — TArray<FIntVector4> Tetras;
124         Вызывает Tetras.AddUninitialized(TetrahedronCount[GeometryIdx])
126         Объявляет — const int32 GlobalTetrahedronOffset = TetrahedronStart[GeometryIdx];
127         Цикл — for (int32 LocalTetrahedronIdx = 0; LocalTetrahedronIdx < TetrahedronCount[GeometryIdx]; ++LocalTetrahedronIdx)
129           Объявляет — const FIntVector4& Tetra = Tetrahedrons[GlobalTetrahedronOffset + LocalTetrahedronIdx];
130           Объявляет — const int32 VtxStart = SplitVertices.Num();
132           Вызывает SplitVertices.Add(VerticesInCollectionSpace[Tetra[0] - GlobalVertexOffset])
133           Вызывает SplitVertices.Add(VerticesInCollectionSpace[Tetra[1] - GlobalVertexOffset])
134           Вызывает SplitVertices.Add(VerticesInCollectionSpace[Tetra[2] - GlobalVertexOffset])
135           Вызывает SplitVertices.Add(VerticesInCollectionSpace[Tetra[3] - GlobalVertexOffset])
137           Записывает в Tetras[LocalTetrahedronIdx] значение { VtxStart, VtxStart + 1, VtxStart + 2, VtxStart + 3 }
140         Объявляет — static const FName LineComponentName = TEXT("Tetrahedrons");
141         Объявляет — constexpr int32 NumVertices = 4;
142         Объявляет — const int32 NumTetras = Tetras.Num();
144         Объявляет — TArray<FVector3f> Vertices;
145         Вызывает Vertices.AddUninitialized(NumVertices)
147         Объявляет — TArray<FVector> LineStarts;
148         Объявляет — TArray<FVector> LineEnds;
150         Вызывает LineStarts.Init(FVector(0.f), NumTetras * 6)
151         Вызывает LineEnds.Init(FVector(0.f), NumTetras * 6)
153         Если (ULineSetComponent* LineComponent = OutComponents.AddNewComponent<ULineSetComponent>(LineComponentName, ParentComponent))
155           Цикл — for (int32 Idx = 0; Idx < NumTetras; ++Idx)
157             Объявляет — const FIntVector4& Indices = Tetras[Idx];
159             Записывает в Vertices[0] значение SplitVertices[Indices[0]]
160             Записывает в Vertices[1] значение SplitVertices[Indices[1]]
161             Записывает в Vertices[2] значение SplitVertices[Indices[2]]
162             Записывает в Vertices[3] значение SplitVertices[Indices[3]]
164             Записывает в LineStarts[Idx * 6 + 0] значение (FVector(Vertices[0]))
164             Записывает в LineEnds[Idx * 6 + 0] значение (FVector(Vertices[1]))
165             Записывает в LineStarts[Idx * 6 + 1] значение (FVector(Vertices[0]))
165             Записывает в LineEnds[Idx * 6 + 1] значение (FVector(Vertices[2]))
166             Записывает в LineStarts[Idx * 6 + 2] значение (FVector(Vertices[0]))
166             Записывает в LineEnds[Idx * 6 + 2] значение (FVector(Vertices[3]))
167             Записывает в LineStarts[Idx * 6 + 3] значение (FVector(Vertices[1]))
167             Записывает в LineEnds[Idx * 6 + 3] значение (FVector(Vertices[2]))
168             Записывает в LineStarts[Idx * 6 + 4] значение (FVector(Vertices[1]))
168             Записывает в LineEnds[Idx * 6 + 4] значение (FVector(Vertices[3]))
169             Записывает в LineStarts[Idx * 6 + 5] значение (FVector(Vertices[2]))
169             Записывает в LineEnds[Idx * 6 + 5] значение (FVector(Vertices[3]))
172           Вызывает LineComponent->AddLines(LineStarts, LineEnds, Settings->LineColor, Settings->LineThickness)
173           Вызывает LineComponent->SetLineMaterial(Material)
```

<a id="sym-220868"></a>

## UE::Flesh::Private::FFleshTetrahedronRenderableType::GetPrimitiveComponents::__anond2d53d480102

Plugins/Experimental/ChaosFlesh/Source/ChaosFleshEditor/Private/ChaosFleshRendering/FleshTetrahedronRenderableType.cpp, строка 92 · function

```
UE::Flesh::Private::FFleshTetrahedronRenderableType::GetPrimitiveComponents::__anond2d53d480102(FVector3f V)
```

Лямбда AST · строки 92–92

```
92 Захват лямбды — []
92 Возвращает FVector3d(V.X, V.Y, V.Z)
```

<a id="sym-220869"></a>

## UE::Flesh::Private::FFleshTetrahedronRenderableType::GetPrimitiveComponents::__anond2d53d480202

Plugins/Experimental/ChaosFlesh/Source/ChaosFleshEditor/Private/ChaosFleshRendering/FleshTetrahedronRenderableType.cpp, строка 93 · function

```
UE::Flesh::Private::FFleshTetrahedronRenderableType::GetPrimitiveComponents::__anond2d53d480202(FVector3d V)
```

Лямбда AST · строки 93–93

```
93 Захват лямбды — []
93 Возвращает FVector3f(V.X, V.Y, V.Z)
```

<a id="sym-220870"></a>

## UE::Flesh::Private::RegisterFleshTetrahedronRenderableTypes

Plugins/Experimental/ChaosFlesh/Source/ChaosFleshEditor/Private/ChaosFleshRendering/FleshTetrahedronRenderableType.cpp, строка 188 · function

```
void UE::Flesh::Private::RegisterFleshTetrahedronRenderableTypes()
```

AST · строки 188–200

```
190 Вызывает UE_DATAFLOW_REGISTER_RENDERABLE_TYPE(FFleshTetrahedronRenderableType)
192 Объявляет — static const FName TetrahedronsCategoryName(TEXT("Tetrahedrons"));
194 Вызывает UDataflowRenderableTypeSettings::RegisterSection( UDataflowFleshTetrahedronRenderSettings::StaticClass(), "Tetrahedrons", LOCTEXT("Tetrahedrons", "Tetrahedrons"), { TetrahedronsCategoryName } )
```

<a id="sym-220871"></a>

## UE::Flesh::Private::RegisterFleshTetrahedronRenderableTypes

Plugins/Experimental/ChaosFlesh/Source/ChaosFleshEditor/Private/ChaosFleshRendering/FleshTetrahedronRenderableType.h, строка 30 · prototype

```
void UE::Flesh::Private::RegisterFleshTetrahedronRenderableTypes()
```

[Разбор связанной реализации](symbols-0221.md#sym-220870)

<a id="sym-220872"></a>

## UE::Flesh::Private::FFleshVectorFieldRenderableType::UE_DATAFLOW_IRENDERABLE_PRIMARY_TYPE

Plugins/Experimental/ChaosFlesh/Source/ChaosFleshEditor/Private/ChaosFleshRendering/FleshVectorFieldRenderableType.cpp, строка 35 · prototype

```
UE::Flesh::Private::FFleshVectorFieldRenderableType::UE_DATAFLOW_IRENDERABLE_PRIMARY_TYPE(FFieldCollection,Collection)
```

[Одноимённые определения макроса](macros.md#macro-1912)

<a id="sym-220873"></a>

## UE::Flesh::Private::FFleshVectorFieldRenderableType::UE_DATAFLOW_IRENDERABLE_RENDER_GROUP

Plugins/Experimental/ChaosFlesh/Source/ChaosFleshEditor/Private/ChaosFleshRendering/FleshVectorFieldRenderableType.cpp, строка 36 · prototype

```
UE::Flesh::Private::FFleshVectorFieldRenderableType::UE_DATAFLOW_IRENDERABLE_RENDER_GROUP(VectorField)
```

[Одноимённые определения макроса](macros.md#macro-1913)

<a id="sym-220874"></a>

## UE::Flesh::Private::FFleshVectorFieldRenderableType::UE_DATAFLOW_IRENDERABLE_VIEW_MODE

Plugins/Experimental/ChaosFlesh/Source/ChaosFleshEditor/Private/ChaosFleshRendering/FleshVectorFieldRenderableType.cpp, строка 37 · prototype

```
UE::Flesh::Private::FFleshVectorFieldRenderableType::UE_DATAFLOW_IRENDERABLE_VIEW_MODE(UE::Dataflow::FDataflowConstruction3DViewMode)
```

[Одноимённые определения макроса](macros.md#macro-1915)

<a id="sym-220875"></a>

## UE::Flesh::Private::FFleshVectorFieldRenderableType::UE_DATAFLOW_IRENDERABLE_SETTINGS

Plugins/Experimental/ChaosFlesh/Source/ChaosFleshEditor/Private/ChaosFleshRendering/FleshVectorFieldRenderableType.cpp, строка 38 · prototype

```
UE::Flesh::Private::FFleshVectorFieldRenderableType::UE_DATAFLOW_IRENDERABLE_SETTINGS(UDataflowFleshVectorFieldRenderSettings)
```

[Одноимённые определения макроса](macros.md#macro-1914)

<a id="sym-220876"></a>

## UE::Flesh::Private::FFleshVectorFieldRenderableType::FFleshVectorFieldRenderableType

Plugins/Experimental/ChaosFlesh/Source/ChaosFleshEditor/Private/ChaosFleshRendering/FleshVectorFieldRenderableType.cpp, строка 41 · function

```
UE::Flesh::Private::FFleshVectorFieldRenderableType::FFleshVectorFieldRenderableType()
```

AST · строки 41–44

```
43 Записывает в Material значение UE::Dataflow::RenderMaterial::GetDataflowLinesMaterial()
```

<a id="sym-220877"></a>

## UE::Flesh::Private::FFleshVectorFieldRenderableType::CanRender

Plugins/Experimental/ChaosFlesh/Source/ChaosFleshEditor/Private/ChaosFleshRendering/FleshVectorFieldRenderableType.cpp, строка 47 · function

```
bool UE::Flesh::Private::FFleshVectorFieldRenderableType::CanRender(const UE::Dataflow::FRenderableTypeInstance & Instance) const
```

AST · строки 47–54

```
49 Объявляет — const FFieldCollection& Collection = GetCollection(Instance);
50 Возвращает Collection.HasGroup("VectorField") && Collection.HasAttribute("Start", "VectorField") && Collection.HasAttribute("End", "VectorField") && Collection.HasAttribute("Color", "VectorField")
```

<a id="sym-220878"></a>

## UE::Flesh::Private::FFleshVectorFieldRenderableType::GetPrimitiveComponents

Plugins/Experimental/ChaosFlesh/Source/ChaosFleshEditor/Private/ChaosFleshRendering/FleshVectorFieldRenderableType.cpp, строка 56 · function

```
void UE::Flesh::Private::FFleshVectorFieldRenderableType::GetPrimitiveComponents(const UE::Dataflow::FRenderableTypeInstance & Instance,UE::Dataflow::FRenderableComponents & OutComponents) const
```

AST · строки 56–95

```
58 Объявляет — const UDataflowFleshVectorFieldRenderSettings* Settings = Instance.GetTypedRenderSettings<UDataflowFleshVectorFieldRenderSettings>();
60 Если (Settings && Settings->bVisible)
62   Объявляет — const FFieldCollection& Collection = GetCollection(Instance);
64   Если (Collection.HasGroup("VectorField") && Collection.HasAttribute("Start", "VectorField") && Collection.HasAttribute("End", "VectorField") && Collection.HasAttribute("Color", "VectorField"))
69     Объявляет — TArray<TPair<FVector3f, FVector3f>> VectorField = Collection.GetVectorField();
70     Объявляет — TArray<FLinearColor> Colors = Collection.GetVectorColor();
72     Объявляет — TArray<FRenderableLine> RenderableLines;
73     Вызывает RenderableLines.SetNumUninitialized(VectorField.Num())
75     Если (VectorField.Num() == Colors.Num())
77       Цикл — for (int32 Idx = 0; Idx < VectorField.Num(); ++Idx)
79         Объявляет — FColor Color = Colors[Idx].ToFColor(true);
80         Записывает в Color значение Color.WithAlpha(255)
82         Записывает в RenderableLines[Idx] значение FRenderableLine(FVector(VectorField[Idx].Key), FVector(VectorField[Idx].Value + (VectorField[Idx].Value - VectorField[Idx].Key) * Settings->LengthScalar), Color, Settings->LineThickness)
85       Объявляет — static const FName LineComponentName = TEXT("VectorField");
87       Если (ULineSetComponent* LineComponent = OutComponents.AddNewComponent<ULineSetComponent>(LineComponentName))
89         Вызывает LineComponent->AddLines(RenderableLines)
90         Вызывает LineComponent->SetLineMaterial(Material)
```

<a id="sym-220879"></a>

## UE::Flesh::Private::RegisterFleshVectorFieldRenderableTypes

Plugins/Experimental/ChaosFlesh/Source/ChaosFleshEditor/Private/ChaosFleshRendering/FleshVectorFieldRenderableType.cpp, строка 103 · function

```
void UE::Flesh::Private::RegisterFleshVectorFieldRenderableTypes()
```

AST · строки 103–115

```
105 Вызывает UE_DATAFLOW_REGISTER_RENDERABLE_TYPE(FFleshVectorFieldRenderableType)
107 Объявляет — static const FName VectorFieldCategoryName(TEXT("VectorField"));
109 Вызывает UDataflowRenderableTypeSettings::RegisterSection( UDataflowFleshVectorFieldRenderSettings::StaticClass(), "VectorField", LOCTEXT("VectorField", "VectorField"), { VectorFieldCategoryName } )
```

<a id="sym-220880"></a>

## UE::Flesh::Private::RegisterFleshVectorFieldRenderableTypes

Plugins/Experimental/ChaosFlesh/Source/ChaosFleshEditor/Private/ChaosFleshRendering/FleshVectorFieldRenderableType.h, строка 30 · prototype

```
void UE::Flesh::Private::RegisterFleshVectorFieldRenderableTypes()
```

[Разбор связанной реализации](symbols-0221.md#sym-220879)

<a id="sym-220881"></a>

## UAssetDefinition_FleshAsset::GetAssetDisplayName

Plugins/Experimental/ChaosFlesh/Source/ChaosFleshEditor/Public/ChaosFlesh/Asset/AssetDefinition_FleshAsset.h, строка 16 · prototype

```
FText UAssetDefinition_FleshAsset::GetAssetDisplayName() const
```

[Разбор связанной реализации](symbols-0221.md#sym-220815)

<a id="sym-220882"></a>

## UAssetDefinition_FleshAsset::GetAssetClass

Plugins/Experimental/ChaosFlesh/Source/ChaosFleshEditor/Public/ChaosFlesh/Asset/AssetDefinition_FleshAsset.h, строка 17 · prototype

```
TSoftClassPtr<UObject> UAssetDefinition_FleshAsset::GetAssetClass() const
```

[Разбор связанной реализации](symbols-0221.md#sym-220816)

<a id="sym-220883"></a>

## UAssetDefinition_FleshAsset::GetAssetColor

Plugins/Experimental/ChaosFlesh/Source/ChaosFleshEditor/Public/ChaosFlesh/Asset/AssetDefinition_FleshAsset.h, строка 18 · prototype

```
FLinearColor UAssetDefinition_FleshAsset::GetAssetColor() const
```

[Разбор связанной реализации](symbols-0221.md#sym-220817)

<a id="sym-220884"></a>

## UAssetDefinition_FleshAsset::GetAssetCategories

Plugins/Experimental/ChaosFlesh/Source/ChaosFleshEditor/Public/ChaosFlesh/Asset/AssetDefinition_FleshAsset.h, строка 19 · prototype

```
TConstArrayView<FAssetCategoryPath> UAssetDefinition_FleshAsset::GetAssetCategories() const
```

[Разбор связанной реализации](symbols-0221.md#sym-220818)

<a id="sym-220885"></a>

## UAssetDefinition_FleshAsset::LoadThumbnailInfo

Plugins/Experimental/ChaosFlesh/Source/ChaosFleshEditor/Public/ChaosFlesh/Asset/AssetDefinition_FleshAsset.h, строка 20 · prototype

```
UThumbnailInfo * UAssetDefinition_FleshAsset::LoadThumbnailInfo(const FAssetData & InAssetData) const
```

[Разбор связанной реализации](symbols-0221.md#sym-220819)

<a id="sym-220886"></a>

## UAssetDefinition_FleshAsset::OpenAssets

Plugins/Experimental/ChaosFlesh/Source/ChaosFleshEditor/Public/ChaosFlesh/Asset/AssetDefinition_FleshAsset.h, строка 22 · prototype

```
EAssetCommandResult UAssetDefinition_FleshAsset::OpenAssets(const FAssetOpenArgs & OpenArgs) const
```

[Разбор связанной реализации](symbols-0221.md#sym-220820)

<a id="sym-220887"></a>

## UFleshAssetFactory::FactoryCreateNew

Plugins/Experimental/ChaosFlesh/Source/ChaosFleshEditor/Public/ChaosFlesh/Asset/FleshAssetFactory.h, строка 22 · prototype

```
UObject * UFleshAssetFactory::FactoryCreateNew(UClass * Class,UObject * InParent,FName Name,EObjectFlags Flags,UObject * Context,FFeedbackContext * Warn)
```

[Разбор связанной реализации](symbols-0221.md#sym-220822)

Комментарий исходника

```
~ Begin UFactory Interface
```

<a id="sym-220888"></a>

## UFleshAssetThumbnailRenderer::Draw

Plugins/Experimental/ChaosFlesh/Source/ChaosFleshEditor/Public/ChaosFlesh/Asset/FleshAssetThumbnailRenderer.h, строка 25 · prototype

```
void UFleshAssetThumbnailRenderer::Draw(UObject * Object,int32 X,int32 Y,uint32 Width,uint32 Height,FRenderTarget * RenderTarget,FCanvas * Canvas,bool bAdditionalViewFamily)
```

[Разбор связанной реализации](symbols-0221.md#sym-220824)

Комментарий исходника

```
Begin UThumbnailRenderer Object
```

<a id="sym-220889"></a>

## UFleshAssetThumbnailRenderer::BeginDestroy

Plugins/Experimental/ChaosFlesh/Source/ChaosFleshEditor/Public/ChaosFlesh/Asset/FleshAssetThumbnailRenderer.h, строка 29 · prototype

```
void UFleshAssetThumbnailRenderer::BeginDestroy()
```

[Разбор связанной реализации](symbols-0221.md#sym-220825)

Комментарий исходника

```
Begin UObject implementation
```

<a id="sym-220890"></a>

## FFleshAssetThumbnailScene::FFleshAssetThumbnailScene

Plugins/Experimental/ChaosFlesh/Source/ChaosFleshEditor/Public/ChaosFlesh/Asset/FleshAssetThumbnailScene.h, строка 15 · prototype

```
FFleshAssetThumbnailScene::FFleshAssetThumbnailScene()
```

[Разбор связанной реализации](symbols-0221.md#sym-220826)

Комментарий исходника

```
Constructor
```

<a id="sym-220891"></a>

## FFleshAssetThumbnailScene::SetFleshAsset

Plugins/Experimental/ChaosFlesh/Source/ChaosFleshEditor/Public/ChaosFlesh/Asset/FleshAssetThumbnailScene.h, строка 18 · prototype

```
void FFleshAssetThumbnailScene::SetFleshAsset(UFleshAsset * FleshAsset)
```

[Разбор связанной реализации](symbols-0221.md#sym-220827)

Комментарий исходника

```
Sets the geometry collection to use in the next CreateView()
```

<a id="sym-220892"></a>

## FFleshAssetThumbnailScene::GetViewMatrixParameters

Plugins/Experimental/ChaosFlesh/Source/ChaosFleshEditor/Public/ChaosFlesh/Asset/FleshAssetThumbnailScene.h, строка 22 · prototype

```
void FFleshAssetThumbnailScene::GetViewMatrixParameters(const float InFOVDegrees,FVector & OutOrigin,float & OutOrbitPitch,float & OutOrbitYaw,float & OutOrbitZoom) const
```

[Разбор связанной реализации](symbols-0221.md#sym-220828)

Комментарий исходника

```
FThumbnailPreviewScene implementation
```

<a id="sym-220893"></a>

## IChaosFleshEditorPlugin::StartupModule

Plugins/Experimental/ChaosFlesh/Source/ChaosFleshEditor/Public/ChaosFlesh/ChaosFleshEditorPlugin.h, строка 23 · prototype

```
void IChaosFleshEditorPlugin::StartupModule()
```

[Разбор связанной реализации](symbols-0221.md#sym-220833)

<a id="sym-220894"></a>

## IChaosFleshEditorPlugin::ShutdownModule

Plugins/Experimental/ChaosFlesh/Source/ChaosFleshEditor/Public/ChaosFlesh/ChaosFleshEditorPlugin.h, строка 24 · prototype

```
void IChaosFleshEditorPlugin::ShutdownModule()
```

[Разбор связанной реализации](symbols-0221.md#sym-220834)

<a id="sym-220895"></a>

## IChaosFleshEditorPlugin::Get

Plugins/Experimental/ChaosFlesh/Source/ChaosFleshEditor/Public/ChaosFlesh/ChaosFleshEditorPlugin.h, строка 32 · function

```
IChaosFleshEditorPlugin & IChaosFleshEditorPlugin::Get()
```

Границы Ctags · строки 32–35

```
34 Возвращает FModuleManager::LoadModuleChecked< IChaosFleshEditorPlugin >( "ChaosFleshEditorPlugin" )
```

<a id="sym-220896"></a>

## IChaosFleshEditorPlugin::IsAvailable

Plugins/Experimental/ChaosFlesh/Source/ChaosFleshEditor/Public/ChaosFlesh/ChaosFleshEditorPlugin.h, строка 42 · function

```
bool IChaosFleshEditorPlugin::IsAvailable()
```

AST · строки 42–45

```
44 Возвращает FModuleManager::Get().IsModuleLoaded( "ChaosFleshEditorPlugin" )
```

<a id="sym-220897"></a>

## IChaosFleshEditorPlugin::GetStyleSet

Plugins/Experimental/ChaosFlesh/Source/ChaosFleshEditor/Public/ChaosFlesh/ChaosFleshEditorPlugin.h, строка 47 · function

```
TSharedPtr<FSlateStyleSet> IChaosFleshEditorPlugin::GetStyleSet()
```

AST · строки 47–47

```
47 Возвращает StyleSet
```

<a id="sym-220898"></a>

## IChaosFleshEditorPlugin::GetEditorStyleName

Plugins/Experimental/ChaosFlesh/Source/ChaosFleshEditor/Public/ChaosFlesh/ChaosFleshEditorPlugin.h, строка 49 · prototype

```
FName IChaosFleshEditorPlugin::GetEditorStyleName()
```

Реализация для этой записи пока не установлена.

<a id="sym-220899"></a>

## IChaosFleshEditorPlugin::GetEditorStyle

Plugins/Experimental/ChaosFlesh/Source/ChaosFleshEditor/Public/ChaosFlesh/ChaosFleshEditorPlugin.h, строка 50 · prototype

```
const ISlateStyle * IChaosFleshEditorPlugin::GetEditorStyle()
```

Реализация для этой записи пока не установлена.

<a id="sym-220900"></a>

## IChaosFleshEditorPlugin::RegisterMenus

Plugins/Experimental/ChaosFlesh/Source/ChaosFleshEditor/Public/ChaosFlesh/ChaosFleshEditorPlugin.h, строка 53 · prototype

```
void IChaosFleshEditorPlugin::RegisterMenus()
```

Реализация для этой записи пока не установлена.

<a id="sym-220901"></a>

## FChaosFleshCommands::ImportFile

Plugins/Experimental/ChaosFlesh/Source/ChaosFleshEditor/Public/ChaosFlesh/Cmd/ChaosFleshCommands.h, строка 17 · prototype

```
void FChaosFleshCommands::ImportFile(const TArray<FString> & Args,UWorld * World)
```

[Разбор связанной реализации](symbols-0221.md#sym-220841)

Комментарий исходника

```
Import file.
```

<a id="sym-220902"></a>

## FChaosFleshCommands::FindQualifyingTetrahedra

Plugins/Experimental/ChaosFlesh/Source/ChaosFleshEditor/Public/ChaosFlesh/Cmd/ChaosFleshCommands.h, строка 30 · prototype

```
void FChaosFleshCommands::FindQualifyingTetrahedra(const TArray<FString> & Args,UWorld * World)
```

[Разбор связанной реализации](symbols-0221.md#sym-220842)

Комментарий исходника

```
Commmand invoked from "FChaosDeformableCommands.FindHighAspectRatioTetrahedra", uses
the selected FleshComponent and outputs tetrahedra indices to the log.
@param Args - Supported arguments:
'MaxAR <float>' selects tetrahedra with aspect ratio greater than this value.
'MinVol <float>' selects tetrahedra with (signed) volume less than this value.
'XCoordGT <float>', 'YCoordGT <float>', 'ZCoordGT <float>' selects tetrahedra with all vertices greater than these values.
'XCoordLT <float>', 'YCoordLT <float>', 'ZCoordLT <float>' selects tetrahedra with all vertices less than these values.
  'HideTets' adds selected tets to the selected flesh component's list of tets to skip drawing.
@param World
```

<a id="sym-220903"></a>

## FChaosFleshCommands::CreateGeometryCache

Plugins/Experimental/ChaosFlesh/Source/ChaosFleshEditor/Public/ChaosFlesh/Cmd/ChaosFleshCommands.h, строка 45 · prototype

```
void FChaosFleshCommands::CreateGeometryCache(const TArray<FString> & Args,UWorld * World)
```

[Разбор связанной реализации](symbols-0221.md#sym-220845)

Комментарий исходника

```
Create GeometryCache asset from a cached flesh simulation.

Command invoked from "FChaosDeformableCommands.CreateGeometryCache", uses the selected 
Actor's FleshComponent and SkeletalMeshComponent, optionally along with a Chaos Cache Manager.
Deforms the SkeletalMesh's import geometry by the cached simulation results, and stores that
surface in a new GeometryCache asset.  The rest collection asset on the flesh component(s)
needs to contain deformer bindings for the import geometry.
@param Args - Supported arguments:
  'UsdFile </path/to/file.usd>' overrides which usd file to use, rather than inferring it from a chaos cache manager.
  'FrameRate 24' overrides the default 24 FPS frame rate for the output cache samples.
  'MaxNumFrames <int>' clamps the number of frames to MaxNumFrames.
```

<a id="sym-220904"></a>

## FFleshAssetConversion::ImportTetFromFile

Plugins/Experimental/ChaosFlesh/Source/ChaosFleshEditor/Public/ChaosFlesh/Cmd/FleshAssetConversion.h, строка 20 · prototype

```
TUniquePtr<FFleshCollection> FFleshAssetConversion::ImportTetFromFile(const FString & Filename)
```

[Разбор связанной реализации](symbols-0221.md#sym-220847)

Комментарий исходника

```
Supports reading .tet and .geo (compatible with version 19).
Currently disabled.
```

<a id="sym-220905"></a>

## Chaos::FFleshCacheAdapter::~FFleshCacheAdapter

Plugins/Experimental/ChaosFlesh/Source/ChaosFleshEngine/Private/ChaosCache/FleshComponentCacheAdapter.cpp, строка 46 · function

```
Chaos::FFleshCacheAdapter::~FFleshCacheAdapter()
```

AST · строки 46–57

```
48 Ветка препроцессора — #if USE_USD_SDK && DO_USD_CACHING
49   Перебор — for(TPair<UPrimitiveComponent*,FPrimitiveStage>& PrimitiveStage : PrimitiveStages)
51     Если (PrimitiveStage.Value.MonolithStage)
53       Вызывает UE::ChaosCachingUSD::CloseStage(PrimitiveStage.Value.MonolithStage)
```

<a id="sym-220906"></a>

## Chaos::FFleshCacheAdapter::SupportsComponentClass

Plugins/Experimental/ChaosFlesh/Source/ChaosFleshEngine/Private/ChaosCache/FleshComponentCacheAdapter.cpp, строка 59 · function

```
FComponentCacheAdapter::SupportType Chaos::FFleshCacheAdapter::SupportsComponentClass(UClass * InComponentClass) const
```

AST · строки 59–72

```
61 Объявляет — const UClass* Desired = GetDesiredClass();
62 Если (InComponentClass == Desired)
64   Возвращает FComponentCacheAdapter::SupportType::Direct
66 Иначе
66   Если (InComponentClass->IsChildOf(Desired))
68     Возвращает FComponentCacheAdapter::SupportType::Derived
71 Возвращает FComponentCacheAdapter::SupportType::None
```

<a id="sym-220907"></a>

## Chaos::FFleshCacheAdapter::GetDesiredClass

Plugins/Experimental/ChaosFlesh/Source/ChaosFleshEngine/Private/ChaosCache/FleshComponentCacheAdapter.cpp, строка 74 · function

```
UClass * Chaos::FFleshCacheAdapter::GetDesiredClass() const
```

Возвращает результат UFleshComponent::StaticClass без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 74–77

```
76 Возвращает UFleshComponent::StaticClass()
```

<a id="sym-220908"></a>

## Chaos::FFleshCacheAdapter::GetPriority

Plugins/Experimental/ChaosFlesh/Source/ChaosFleshEngine/Private/ChaosCache/FleshComponentCacheAdapter.cpp, строка 79 · function

```
uint8 Chaos::FFleshCacheAdapter::GetPriority() const
```

AST · строки 79–82

```
81 Возвращает EngineAdapterPriorityBegin
```

<a id="sym-220909"></a>

## Chaos::FFleshCacheAdapter::Record_PostSolve

Plugins/Experimental/ChaosFlesh/Source/ChaosFleshEngine/Private/ChaosCache/FleshComponentCacheAdapter.cpp, строка 84 · function

```
void Chaos::FFleshCacheAdapter::Record_PostSolve(UPrimitiveComponent * InComponent,const FTransform & InRootTransform,FPendingFrameWrite & OutFrame,Chaos::FReal InTime) const
```

AST · строки 84–180

```
86 Если ( FDeformableSolver* Solver = GetDeformableSolver(InComponent))
88   Объявляет — FDeformableSolver::FPhysicsThreadAccess PhysicsThreadAccess(Solver, Chaos::Softs::FPhysicsThreadAccessor());
90   Если (FEvolution* Evolution = PhysicsThreadAccess.GetEvolution())
92     Объявляет — const FParticles& Particles = Evolution->Particles();
94     Объявляет — const uint32 NumParticles = Particles.Size();
97     Ветка препроцессора — #if USE_USD_SDK && DO_USD_CACHING
98       Объявляет — FScopedUsdAllocs UsdAllocs;
100       Объявляет — FPrimitiveStage& PrimitiveStage = PrimitiveStages.FindOrAdd(InComponent);
101       Объявляет — const Chaos::FRange ParticleRange = GetParticleRange(InComponent, NumParticles);
104       Записывает в PrimitiveStage.MinTime значение FMath::Min(InTime, PrimitiveStage.MinTime)
105       Записывает в PrimitiveStage.MaxTime значение FMath::Max(InTime, PrimitiveStage.MaxTime)
107       Если (PrimitiveStage.MonolithStage)
109         Если (!UE::ChaosCachingUSD::WritePoints(PrimitiveStage.MonolithStage, PrimitiveStage.PrimPath, InTime, Particles.XArray(), Particles.GetV(), ParticleRange))
111           Вызывает UE_LOGF(LogChaosFleshCache, Error, "Failed to write points '%ls' at time %g to file: '%ls'", *PrimitiveStage.PrimPath, InTime, *PrimitiveStage.MonolithStage.GetRootLayer().GetDisplayName())
114           Завершает вызов без значения
118         Объявляет — const TArray<float> ParticleMuscleActivation = PhysicsThreadAccess.GetParticleMuscleActivation();
119         Если (!UE::ChaosCachingUSD::WriteActivations(PrimitiveStage.MonolithStage, PrimitiveStage.PrimPath, InTime, ParticleMuscleActivation, ParticleRange))
121           Вызывает UE_LOGF(LogChaosFleshCache, Error, "Failed to write activations '%ls' at time %g to file: '%ls'", *PrimitiveStage.PrimPath, InTime, *PrimitiveStage.MonolithStage.GetRootLayer().GetDisplayName())
124           Завершает вызов без значения
127         Объявляет — uint64 NumTimeSamples = UE::ChaosCachingUSD::GetNumTimeSamples(PrimitiveStage.MonolithStage, PrimitiveStage.PrimPath, UE::ChaosCachingUSD::GetPointsAttrName());
128         Если (CVarParams.SaveFrequency >= 1 && NumTimeSamples % CVarParams.SaveFrequency == 0)
130           Если (!UE::ChaosCachingUSD::SaveStage(PrimitiveStage.MonolithStage, PrimitiveStage.MinTime, PrimitiveStage.MaxTime))
132             Вызывает UE_LOGF(LogChaosFleshCache, Error, "Failed to save file: '%ls'", *PrimitiveStage.MonolithStage.GetRootLayer().GetDisplayName())
138       Ветка препроцессора — #else // USE_USD_SDK && DO_USD_CACHING
139         Объявляет — const Softs::FSolverVec3* ParticleXs = &Particles.X(0);
140         Объявляет — const Softs::FSolverVec3* ParticleVs = &Particles.V(0);
142         Объявляет — TArray<float> PendingVX, PendingVY, PendingVZ, PendingPX, PendingPY, PendingPZ;
143         Объявляет — TArray<int32>& PendingID = OutFrame.PendingChannelsIndices;
145         Вызывает PendingID.Reserve(NumParticles)
146         Вызывает PendingVX.Reserve(NumParticles)
147         Вызывает PendingVY.Reserve(NumParticles)
148         Вызывает PendingVZ.Reserve(NumParticles)
149         Вызывает PendingPX.Reserve(NumParticles)
150         Вызывает PendingPY.Reserve(NumParticles)
151         Вызывает PendingPZ.Reserve(NumParticles)
153         Цикл — for (uint32 ParticleIndex = 0; ParticleIndex < NumParticles; ++ParticleIndex)
155           Объявляет — const Softs::FSolverVec3& ParticleV = ParticleVs[ParticleIndex];
156           Объявляет — const Softs::FSolverVec3& ParticleX = ParticleXs[ParticleIndex];
159           Вызывает PendingID.Add(ParticleIndex)
160           Вызывает PendingVX.Add(ParticleV.X)
161           Вызывает PendingVY.Add(ParticleV.Y)
162           Вызывает PendingVZ.Add(ParticleV.Z)
164           Вызывает PendingPX.Add(ParticleX.X)
165           Вызывает PendingPY.Add(ParticleX.Y)
166           Вызывает PendingPZ.Add(ParticleX.Z)
169         Вызывает OutFrame.PendingChannelsData.Add(VelocityXName, PendingVX)
170         Вызывает OutFrame.PendingChannelsData.Add(VelocityYName, PendingVY)
171         Вызывает OutFrame.PendingChannelsData.Add(VelocityZName, PendingVZ)
172         Вызывает OutFrame.PendingChannelsData.Add(PositionXName, PendingPX)
173         Вызывает OutFrame.PendingChannelsData.Add(PositionYName, PendingPY)
174         Вызывает OutFrame.PendingChannelsData.Add(PositionZName, PendingPZ)
```

<a id="sym-220910"></a>

## Chaos::FFleshCacheAdapter::LoadCacheAtTime

Plugins/Experimental/ChaosFlesh/Source/ChaosFleshEngine/Private/ChaosCache/FleshComponentCacheAdapter.cpp, строка 182 · function

```
void Chaos::FFleshCacheAdapter::LoadCacheAtTime(UPrimitiveComponent * PrimitiveComponent,Chaos::FReal TargetTime,const int32 NumParticles,const bool bNeedsRange,const TFunction<void (const int32,const int32,const FVector3f &,const FVector3f &,const float Activation)> & LoadFunction) const
```

AST · строки 182–292

```
185 Ветка препроцессора — #if USE_USD_SDK && DO_USD_CACHING
187   Объявляет — const FPrimitiveStage& PrimitiveStage = PrimitiveStages.FindOrAdd(PrimitiveComponent);
188   Если (PrimitiveStage.MonolithStage)
191     Объявляет — const Chaos::FRange ParticleRange = bNeedsRange ? GetParticleRange(PrimitiveComponent, NumParticles) : Chaos::FRange(0,NumParticles);
192     Объявляет — const int32 NumComponentParticles = ParticleRange.Count;
194     Объявляет — FScopedUsdAllocs UEAllocs;
195     Объявляет — pxr::VtArray<pxr::GfVec3f> Points0, Points1;
196     Объявляет — pxr::VtArray<pxr::GfVec3f> Vels0, Vels1;
197     Объявляет — pxr::VtArray<float> Activations0, Activations1;
199     Объявляет — double Prev = -TNumericLimits<double>::Max();
200     Объявляет — double Next = -TNumericLimits<double>::Max();
201     Объявляет — double PrevV = -TNumericLimits<double>::Max();
202     Объявляет — double NextV = -TNumericLimits<double>::Max();
204     Если (!UE::ChaosCachingUSD::GetBracketingTimeSamples( PrimitiveStage.MonolithStage, PrimitiveStage.PrimPath, UE::ChaosCachingUSD::GetPointsAttrName(), TargetTime, &Prev, &Next) || !UE::ChaosCachingUSD::GetBracketingTimeSamples( PrimitiveStage.MonolithStage, PrimitiveStage.PrimPath, UE::ChaosCachingUSD::GetVelocityAttrName(), TargetTime, &PrevV, &NextV) || Prev != PrevV || Next != NextV)
211       Вызывает UE_LOGF(LogChaosFleshCache, Error, "Inconsistent bracketing time samples for attributes '%ls' and '%ls' at frame %g from file: '%ls'", *UE::ChaosCachingUSD::GetPointsAttrName(), *UE::ChaosCachingUSD::GetVelocityAttrName(), TargetTime, *PrimitiveStage.MonolithStage.GetRootLayer().GetDisplayName())
216       Завершает вызов без значения
219     Если (!UE::ChaosCachingUSD::ReadPoints(PrimitiveStage.MonolithStage, PrimitiveStage.PrimPath, Prev, Points0, Vels0) || Points0.size() != Vels0.size())
222       Вызывает UE_LOGF(LogChaosFleshCache, Error, "Failed to read points '%ls' at time %g from file: '%ls'", *PrimitiveStage.PrimPath, Prev, *PrimitiveStage.MonolithStage.GetRootLayer().GetDisplayName())
225       Завершает вызов без значения
229     Если (!UE::ChaosCachingUSD::ReadMuscleActivation(PrimitiveStage.MonolithStage, PrimitiveStage.PrimPath, Prev, Activations0) || Points0.size() != Activations0.size())
232       Вызывает Activations0.assign(Points0.size(), -1.f)
235     Объявляет — int32 NumCachedParticles = static_cast<int32>(Points0.size());
236     Если (NumCachedParticles > NumComponentParticles)
239       Записывает в NumCachedParticles значение NumComponentParticles
243     Если (FMath::IsNearlyEqual(Prev, Next))
246       Цикл — for (int32 CachedIndex = 0; CachedIndex < NumCachedParticles; ++CachedIndex)
250         Объявляет — const pxr::GfVec3f& Pos = Points0.cdata()[CachedIndex];
251         Объявляет — const pxr::GfVec3f& Vel = Vels0.cdata()[CachedIndex];
253         Вызывает LoadFunction(CachedIndex, ParticleRange.Start, FVector3f(Pos[0], Pos[1], Pos[2]), FVector3f(Vel[0], Vel[1], Vel[2]), Activations0.cdata()[CachedIndex])
255       Завершает вызов без значения
258     Если (!UE::ChaosCachingUSD::ReadPoints(PrimitiveStage.MonolithStage, PrimitiveStage.PrimPath, Next, Points1, Vels1) || Points1.size() != Vels1.size() || Points0.size() != Points1.size())
262       Вызывает UE_LOGF(LogChaosFleshCache, Error, "Failed to read points '%ls' at time %g from file: '%ls'", *PrimitiveStage.PrimPath, Next, *PrimitiveStage.MonolithStage.GetRootLayer().GetDisplayName())
265       Завершает вызов без значения
269     Если (!UE::ChaosCachingUSD::ReadMuscleActivation(PrimitiveStage.MonolithStage, PrimitiveStage.PrimPath, Prev, Activations1) || Points1.size() != Activations1.size())
272       Вызывает Activations1.assign(Points1.size(), -1.f)
275     Объявляет — double Duration = Next - Prev;
276     Объявляет — double Alpha = Duration > UE_SMALL_NUMBER ? (TargetTime - Prev) / Duration : 0.5;
277     Цикл — for (int32 CachedIndex = 0; CachedIndex < NumCachedParticles; ++CachedIndex)
281       Объявляет — const pxr::GfVec3f& P0 = Points0.cdata()[CachedIndex];
282       Объявляет — const pxr::GfVec3f& P1 = Points1.cdata()[CachedIndex];
283       Объявляет — const pxr::GfVec3f& V0 = Vels0.cdata()[CachedIndex];
284       Объявляет — const pxr::GfVec3f& V1 = Vels1.cdata()[CachedIndex];
285       Объявляет — pxr::GfVec3f Pos = (1.0 - Alpha) * P0 + Alpha * P1;
286       Объявляет — pxr::GfVec3f Vel = (1.0 - Alpha) * V0 + Alpha * V1;
287       Объявляет — float Activation = (1.0 - Alpha) * Activations0.cdata()[CachedIndex] + Alpha * Activations1.cdata()[CachedIndex];
288       Вызывает LoadFunction(CachedIndex, ParticleRange.Start, FVector3f(Pos[0], Pos[1], Pos[2]), FVector3f(Vel[0], Vel[1], Vel[2]), Activation)
```

<a id="sym-220911"></a>

## Chaos::FFleshCacheAdapter::Playback_PreSolve

Plugins/Experimental/ChaosFlesh/Source/ChaosFleshEngine/Private/ChaosCache/FleshComponentCacheAdapter.cpp, строка 294 · function

```
void Chaos::FFleshCacheAdapter::Playback_PreSolve(UPrimitiveComponent * InComponent,UChaosCache * InCache,Chaos::FReal InTime,FPlaybackTickRecord & TickRecord,TArray<TPBDRigidParticleHandle<Chaos::FReal,3> * > & OutUpdatedRigids) const
```

AST · строки 294–384

```
296 Если (FDeformableSolver* Solver = GetDeformableSolver(InComponent))
298   Объявляет — FDeformableSolver::FPhysicsThreadAccess PhysicsThreadAccess(Solver, Softs::FPhysicsThreadAccessor());
300   Если (FEvolution* Evolution = PhysicsThreadAccess.GetEvolution())
302     Ветка препроцессора — #if USE_USD_SDK && DO_USD_CACHING
304       Объявляет — FParticles& Particles = Evolution->Particles();
305       Объявляет — const int32 NumParticles = Particles.Size();
306       Объявляет — Softs::FSolverVec3* ParticleXs = &Particles.X(0);
307       Объявляет — Softs::FSolverVec3* ParticleVs = &Particles.V(0);
308       Объявляет — Softs::FSolverReal* ParticleInvMs = &Particles.InvM(0);
309       Объявляет — Softs::FPAndInvM* ParticlePAndInvMs = &Particles.PAndInvM(0);
311       Вызывает LoadCacheAtTime(InComponent, InTime, NumParticles, true, [&ParticleXs, &ParticleVs, &ParticleInvMs, &ParticlePAndInvMs]( const int32 ParticleIndex, const int32 ParticleOffset, const FVector3f& ParticlePosition, const FVector3f& ParticleVelocity, const float MuscleActivation) { const int32 GlobalIndex = ParticleIndex + ParticleOffset; ParticleXs[GlobalIndex].Set(ParticlePosition[0], ParticlePosition[1], ParticlePosition[2]); ParticleVs[GlobalIndex].Set(ParticleVelocity[0], ParticleVelocity[1], ParticleVelocity[2]); ParticleInvMs[GlobalIndex] = Softs::FSolverReal(0); ParticlePAndInvMs[GlobalIndex].InvM = Softs::FSolverReal(0); ParticlePAndInvMs[GlobalIndex].P = ParticleXs[GlobalIndex]; })
323       Если (UFleshComponent* FleshComp = CastChecked<UFleshComponent>(InComponent) )
325         Если (const UDeformablePhysicsComponent::FThreadingProxy* PhysicsProxy = FleshComp->GetPhysicsProxy())
327           Если (const Chaos::Softs::FFleshThreadingProxy* Proxy = PhysicsProxy->As<Chaos::Softs::FFleshThreadingProxy>())
329             Объявляет — Chaos::FRange ParticleRange = Proxy->GetSolverParticleRange();
330             Вызывает Evolution->ActivateParticleRange(ParticleRange.Start, false)
335       Ветка препроцессора — #else // USE_USD_SDK && DO_USD_CACHING
336         Объявляет — FCacheEvaluationContext Context(TickRecord);
337         Записывает в Context.bEvaluateTransform значение false
338         Записывает в Context.bEvaluateCurves значение false
339         Записывает в Context.bEvaluateEvents значение false
340         Записывает в Context.bEvaluateChannels значение true
343         Объявляет — FCacheEvaluationResult EvaluatedResult = InCache->Evaluate(Context, nullptr);
345         Объявляет — const TArray<float>* PendingVX = EvaluatedResult.Channels.Find(VelocityXName);
346         Объявляет — const TArray<float>* PendingVY = EvaluatedResult.Channels.Find(VelocityYName);
347         Объявляет — const TArray<float>* PendingVZ = EvaluatedResult.Channels.Find(VelocityZName);
348         Объявляет — const TArray<float>* PendingPX = EvaluatedResult.Channels.Find(PositionXName);
349         Объявляет — const TArray<float>* PendingPY = EvaluatedResult.Channels.Find(PositionYName);
350         Объявляет — const TArray<float>* PendingPZ = EvaluatedResult.Channels.Find(PositionZName);
352         Объявляет — const int32 NumCachedParticles = EvaluatedResult.ParticleIndices.Num();
354         Объявляет — FParticles& Particles = Evolution->Particles();
356         Объявляет — const int32 NumParticles = Particles.Size();
357         Если (NumCachedParticles > 0)
361           Объявляет — Softs::FSolverVec3* ParticleXs = &Particles.X(0);
362           Объявляет — Softs::FSolverVec3* ParticleVs = &Particles.V(0);
364           Цикл — for (int32 CachedIndex = 0; CachedIndex < NumCachedParticles; ++CachedIndex)
366             Объявляет — const int32 ParticleIndex = EvaluatedResult.ParticleIndices[CachedIndex];
367             Если (ensure(ParticleIndex < NumParticles))
369               Объявляет — Softs::FSolverVec3& ParticleV = ParticleVs[ParticleIndex];
370               Объявляет — Softs::FSolverVec3& ParticleX = ParticleXs[ParticleIndex];
371               Записывает в ParticleV.X значение (*PendingVX)[CachedIndex]
372               Записывает в ParticleV.Y значение (*PendingVY)[CachedIndex]
373               Записывает в ParticleV.Z значение (*PendingVZ)[CachedIndex]
374               Записывает в ParticleX.X значение (*PendingPX)[CachedIndex]
375               Записывает в ParticleX.Y значение (*PendingPY)[CachedIndex]
376               Записывает в ParticleX.Z значение (*PendingPZ)[CachedIndex]
```

<a id="sym-220912"></a>

## Chaos::FFleshCacheAdapter::Playback_PreSolve::__anon041199cd0102

Plugins/Experimental/ChaosFlesh/Source/ChaosFleshEngine/Private/ChaosCache/FleshComponentCacheAdapter.cpp, строка 313 · function

```
Chaos::FFleshCacheAdapter::Playback_PreSolve::__anon041199cd0102( const int32 ParticleIndex, const int32 ParticleOffset, const FVector3f& ParticlePosition, const FVector3f& ParticleVelocity, const float MuscleActivation)
```

Лямбда AST · строки 313–321

```
311 Захват лямбды — [&ParticleXs, &ParticleVs, &ParticleInvMs, &ParticlePAndInvMs]
314 Объявляет — const int32 GlobalIndex = ParticleIndex + ParticleOffset;
316 Вызывает ParticleXs[GlobalIndex].Set(ParticlePosition[0], ParticlePosition[1], ParticlePosition[2])
317 Вызывает ParticleVs[GlobalIndex].Set(ParticleVelocity[0], ParticleVelocity[1], ParticleVelocity[2])
318 Записывает в ParticleInvMs[GlobalIndex] значение Softs::FSolverReal(0)
319 Записывает в ParticlePAndInvMs[GlobalIndex].InvM значение Softs::FSolverReal(0)
320 Записывает в ParticlePAndInvMs[GlobalIndex].P значение ParticleXs[GlobalIndex]
```

<a id="sym-220913"></a>

## Chaos::FFleshCacheAdapter::GetGuid

Plugins/Experimental/ChaosFlesh/Source/ChaosFleshEngine/Private/ChaosCache/FleshComponentCacheAdapter.cpp, строка 386 · function

```
FGuid Chaos::FFleshCacheAdapter::GetGuid() const
```

AST · строки 386–391

```
388 Объявляет — FGuid NewGuid;
389 Вызывает checkSlow(FGuid::Parse(TEXT("2C054706CB7441B582377B0EDACD12EE"), NewGuid))
390 Возвращает NewGuid
```

<a id="sym-220914"></a>

## Chaos::FFleshCacheAdapter::ValidForPlayback

Plugins/Experimental/ChaosFlesh/Source/ChaosFleshEngine/Private/ChaosCache/FleshComponentCacheAdapter.cpp, строка 393 · function

```
bool Chaos::FFleshCacheAdapter::ValidForPlayback(UPrimitiveComponent * InComponent,UChaosCache * InCache) const
```

AST · строки 393–402

```
396 Объявляет — const UFleshComponent* FleshComp = CastChecked<UFleshComponent>(InComponent);
397 Ветка препроцессора — #if USE_USD_SDK && DO_USD_CACHING
398   Возвращает FleshComp != nullptr
399   Ветка препроцессора — #else
400     Возвращает FleshComp && InCache->ChannelCurveToParticle.Num() > 0
```

<a id="sym-220915"></a>

## Chaos::FFleshCacheAdapter::GetDeformableSolver

Plugins/Experimental/ChaosFlesh/Source/ChaosFleshEngine/Private/ChaosCache/FleshComponentCacheAdapter.cpp, строка 404 · function

```
Chaos::Softs::FDeformableSolver * Chaos::FFleshCacheAdapter::GetDeformableSolver(UPrimitiveComponent * InComponent)
```

AST · строки 404–417

```
406 Если (InComponent)
408   Если (UFleshComponent* FleshComp = CastChecked<UFleshComponent>(InComponent) )
410     Если (FleshComp->GetDeformableSolver())
412       Возвращает FleshComp->GetDeformableSolver()->FleshSolverProxy.Solver.Get()
416 Возвращает nullptr
```

<a id="sym-220916"></a>

## Chaos::FFleshCacheAdapter::GetParticleRange

Plugins/Experimental/ChaosFlesh/Source/ChaosFleshEngine/Private/ChaosCache/FleshComponentCacheAdapter.cpp, строка 419 · function

```
Chaos::FRange Chaos::FFleshCacheAdapter::GetParticleRange(UPrimitiveComponent * InComponent,const int32 NumParticles)
```

AST · строки 419–436

```
421 Объявляет — Chaos::FRange ParticleRange(0, NumParticles);
422 Если (InComponent)
424   Если (UFleshComponent* FleshComp = CastChecked<UFleshComponent>(InComponent))
426     Если (FleshComp->GetPhysicsProxy())
428       Если (const Chaos::Softs::FFleshThreadingProxy* Proxy = FleshComp->GetPhysicsProxy()->As<Chaos::Softs::FFleshThreadingProxy>())
430         Записывает в ParticleRange значение Proxy->GetSolverParticleRange()
435 Возвращает ParticleRange
```

<a id="sym-220917"></a>

## Chaos::FFleshCacheAdapter::GetComponentSolver

Plugins/Experimental/ChaosFlesh/Source/ChaosFleshEngine/Private/ChaosCache/FleshComponentCacheAdapter.cpp, строка 438 · function

```
Chaos::FPhysicsSolver * Chaos::FFleshCacheAdapter::GetComponentSolver(UPrimitiveComponent * InComponent) const
```

Возвращает пустой указатель при каждом вызове этой реализации.

AST · строки 438–441

```
440 Возвращает nullptr
```

<a id="sym-220918"></a>

## Chaos::FFleshCacheAdapter::BuildEventsSolver

Plugins/Experimental/ChaosFlesh/Source/ChaosFleshEngine/Private/ChaosCache/FleshComponentCacheAdapter.cpp, строка 443 · function

```
Chaos::FPhysicsSolverEvents * Chaos::FFleshCacheAdapter::BuildEventsSolver(UPrimitiveComponent * InComponent) const
```

AST · строки 443–452

```
445 Если (UFleshComponent* FleshComp = CastChecked<UFleshComponent>(InComponent))
448   Вызывает FleshComp->RecreatePhysicsState()
449   Возвращает GetDeformableSolver(InComponent)
451 Возвращает nullptr
```

<a id="sym-220919"></a>

## Chaos::FFleshCacheAdapter::InitializeForLoad

Plugins/Experimental/ChaosFlesh/Source/ChaosFleshEngine/Private/ChaosCache/FleshComponentCacheAdapter.cpp, строка 454 · function

```
void Chaos::FFleshCacheAdapter::InitializeForLoad(UPrimitiveComponent * InComponent,FObservedComponent & InObserved)
```

AST · строки 454–480

```
456 Ветка препроцессора — #if USE_USD_SDK && DO_USD_CACHING
457   Если (const UFleshComponent* FleshComp = CastChecked<UFleshComponent>(InComponent))
459     Объявляет — FPrimitiveStage& PrimitiveStage = PrimitiveStages.FindOrAdd(InComponent);
461     Записывает в PrimitiveStage.PrimPath значение UsdUtils::GetPrimPathForObject(FleshComp)
462     Записывает в PrimitiveStage.FilePath значение GetUSDCacheFilePathRO(InObserved, FleshComp)
464     Если (!PrimitiveStage.MonolithStage)
466       Объявляет — FPlatformFileManager& FileManager = FPlatformFileManager::Get();
467       Объявляет — IPlatformFile& PlatformFile = FileManager.GetPlatformFile();
469       Если (PlatformFile.FileExists(*PrimitiveStage.FilePath))
471         Вызывает UE::ChaosCachingUSD::OpenStage(PrimitiveStage.FilePath, PrimitiveStage.MonolithStage)
473       Иначе
475         Вызывает UE_LOGF(LogChaosFleshCache, Warning, "Read Failure: USD File Path = %ls", *PrimitiveStage.FilePath)
```

<a id="sym-220920"></a>

## Chaos::FFleshCacheAdapter::SetRestState

Plugins/Experimental/ChaosFlesh/Source/ChaosFleshEngine/Private/ChaosCache/FleshComponentCacheAdapter.cpp, строка 482 · function

```
void Chaos::FFleshCacheAdapter::SetRestState(UPrimitiveComponent * InComponent,UChaosCache * InCache,const FTransform & InRootTransform,Chaos::FReal InTime) const
```

AST · строки 482–577

```
484 Ветка препроцессора — #if !USE_USD_SDK && DO_USD_CACHING
485   Если (!InCache || InCache->GetDuration() == 0.0f)
487     Завершает вызов без значения
491 Если (UFleshComponent* FleshComp = CastChecked<UFleshComponent>(InComponent))
493   Ветка препроцессора — #if USE_USD_SDK && DO_USD_CACHING
495     Вызывает FleshComp->ResetDynamicCollection()
496     Если (UFleshDynamicAsset* DynamicCollection = FleshComp->GetDynamicCollection())
498       Объявляет — TManagedArray<FVector3f>& DynamicVertex = DynamicCollection->GetPositions();
499       Объявляет — TManagedArray<float>& DynamicVertexActivation = DynamicCollection->GetActivations();
500       Объявляет — const int32 NumDynamicVertex = DynamicVertex.Num();
502       Объявляет — auto UEVertd = [](Chaos::FVec3 V) { return FVector3d(V.X, V.Y, V.Z); };
503       Объявляет — auto UEVertf = [](FVector3d V) { return FVector3f((float)V.X, (float)V.Y, (float)V.Z); };
505       Вызывает LoadCacheAtTime(InComponent, InTime, NumDynamicVertex, false, [&DynamicVertex, &DynamicVertexActivation, FleshComp, UEVertd, UEVertf]( const int32 ParticleIndex, const int32 ParticleOffset, const FVector3f& ParticlePosition, const FVector3f&, const float& MuscleActivation) { const int32 GlobalIndex = ParticleIndex + ParticleOffset; DynamicVertex[GlobalIndex].Set(ParticlePosition[0], ParticlePosition[1], ParticlePosition[2]); DynamicVertex[GlobalIndex] = UEVertf(FleshComp->GetComponentTransform().InverseTransformPosition( UEVertd(DynamicVertex[GlobalIndex]))); DynamicVertexActivation[GlobalIndex] = MuscleActivation; })
519     Ветка препроцессора — #else // USE_USD_SDK && DO_USD_CACHING
521       Объявляет — FPlaybackTickRecord TickRecord;
522       Вызывает TickRecord.SetLastTime(InTime)
524       Объявляет — FCacheEvaluationContext Context(TickRecord);
525       Записывает в Context.bEvaluateTransform значение false
526       Записывает в Context.bEvaluateCurves значение false
527       Записывает в Context.bEvaluateEvents значение false
528       Записывает в Context.bEvaluateChannels значение true
530       Объявляет — FCacheEvaluationResult EvaluatedResult = InCache->Evaluate(Context, nullptr);
532       Объявляет — const TArray<float>* PendingVX = EvaluatedResult.Channels.Find(VelocityXName);
533       Объявляет — const TArray<float>* PendingVY = EvaluatedResult.Channels.Find(VelocityYName);
534       Объявляет — const TArray<float>* PendingVZ = EvaluatedResult.Channels.Find(VelocityZName);
535       Объявляет — const TArray<float>* PendingPX = EvaluatedResult.Channels.Find(PositionXName);
536       Объявляет — const TArray<float>* PendingPY = EvaluatedResult.Channels.Find(PositionYName);
537       Объявляет — const TArray<float>* PendingPZ = EvaluatedResult.Channels.Find(PositionZName);
539       Объявляет — const int32 NumCachedParticles = EvaluatedResult.ParticleIndices.Num();
541       Объявляет — const bool bHasPositions = PendingPX && PendingPY && PendingPZ;
542       Объявляет — const bool bHasVelocities = PendingVX && PendingVY && PendingVZ;
545       Вызывает FleshComp->ResetDynamicCollection()
547       Если (bHasPositions && NumCachedParticles > 0)
549         Если (UFleshDynamicAsset* DynamicCollection = FleshComp->GetDynamicCollection())
551           Объявляет — TManagedArray<FVector3f>& DynamicVertex = DynamicCollection->GetPositions();
553           Объявляет — const int32 NumDynamicVertex = DynamicVertex.Num();
554           Если (NumDynamicVertex == NumCachedParticles)
556             Цикл — for (int32 CachedIndex = 0; CachedIndex < NumCachedParticles; ++CachedIndex)
558               Объявляет — const int32 ParticleIndex = EvaluatedResult.ParticleIndices[CachedIndex];
560               Если (ensure(ParticleIndex < NumDynamicVertex))
562                 Записывает в DynamicVertex[ParticleIndex].X значение (*PendingPX)[CachedIndex]
563                 Записывает в DynamicVertex[ParticleIndex].Y значение (*PendingPY)[CachedIndex]
564                 Записывает в DynamicVertex[ParticleIndex].Z значение (*PendingPZ)[CachedIndex]
566                 Объявляет — auto UEVertd = [](Chaos::FVec3 V) { return FVector3d(V.X, V.Y, V.Z); };
567                 Объявляет — auto UEVertf = [](FVector3d V) { return FVector3f((float)V.X, (float)V.Y, (float)V.Z); };
568                 Записывает в DynamicVertex[ParticleIndex] значение UEVertf(FleshComp->GetComponentTransform().InverseTransformPosition(UEVertd(DynamicVertex[ParticleIndex])))
```

<a id="sym-220921"></a>

## Chaos::FFleshCacheAdapter::SetRestState::__anon041199cd0202

Plugins/Experimental/ChaosFlesh/Source/ChaosFleshEngine/Private/ChaosCache/FleshComponentCacheAdapter.cpp, строка 502 · function

```
Chaos::FFleshCacheAdapter::SetRestState::__anon041199cd0202(Chaos::FVec3 V)
```

Лямбда AST · строки 502–502

```
502 Захват лямбды — []
502 Возвращает FVector3d(V.X, V.Y, V.Z)
```

<a id="sym-220922"></a>

## Chaos::FFleshCacheAdapter::SetRestState::__anon041199cd0302

Plugins/Experimental/ChaosFlesh/Source/ChaosFleshEngine/Private/ChaosCache/FleshComponentCacheAdapter.cpp, строка 503 · function

```
Chaos::FFleshCacheAdapter::SetRestState::__anon041199cd0302(FVector3d V)
```

Лямбда AST · строки 503–503

```
503 Захват лямбды — []
503 Возвращает FVector3f((float)V.X, (float)V.Y, (float)V.Z)
```

<a id="sym-220923"></a>

## Chaos::FFleshCacheAdapter::SetRestState::__anon041199cd0402

Plugins/Experimental/ChaosFlesh/Source/ChaosFleshEngine/Private/ChaosCache/FleshComponentCacheAdapter.cpp, строка 507 · function

```
Chaos::FFleshCacheAdapter::SetRestState::__anon041199cd0402( const int32 ParticleIndex, const int32 ParticleOffset, const FVector3f& ParticlePosition, const FVector3f&, const float& MuscleActivation)
```

Лямбда AST · строки 507–515

```
505 Захват лямбды — [&DynamicVertex, &DynamicVertexActivation, FleshComp, UEVertd, UEVertf]
508 Объявляет — const int32 GlobalIndex = ParticleIndex + ParticleOffset;
510 Вызывает DynamicVertex[GlobalIndex].Set(ParticlePosition[0], ParticlePosition[1], ParticlePosition[2])
511 Записывает в DynamicVertex[GlobalIndex] значение UEVertf(FleshComp->GetComponentTransform().InverseTransformPosition( UEVertd(DynamicVertex[GlobalIndex])))
514 Записывает в DynamicVertexActivation[GlobalIndex] значение MuscleActivation
```

<a id="sym-220924"></a>

## Chaos::FFleshCacheAdapter::GetUSDCacheDirectory

Plugins/Experimental/ChaosFlesh/Source/ChaosFleshEngine/Private/ChaosCache/FleshComponentCacheAdapter.cpp, строка 580 · function

```
FString Chaos::FFleshCacheAdapter::GetUSDCacheDirectory(const FObservedComponent & InObserved)
```

AST · строки 580–594

```
583 Объявляет — FString CacheDir = InObserved.USDCacheDirectory.Path;
584 Если (CacheDir.IsEmpty())
586   Записывает в CacheDir значение FPaths::Combine(FPaths::ProjectSavedDir(), FString(TEXT("SimCache")))
588 Вызывает FPaths::NormalizeDirectoryName(CacheDir)
589 Если (CacheDir.StartsWith(FString(TEXT("/Game"))))
591   Записывает в CacheDir значение FPaths::Combine(FPaths::ProjectContentDir(), CacheDir.RightChop(5))
593 Возвращает CacheDir
```

<a id="sym-220925"></a>

## Chaos::FFleshCacheAdapter::GetUSDCacheFileName

Plugins/Experimental/ChaosFlesh/Source/ChaosFleshEngine/Private/ChaosCache/FleshComponentCacheAdapter.cpp, строка 596 · function

```
FString Chaos::FFleshCacheAdapter::GetUSDCacheFileName(const UDeformablePhysicsComponent * FleshComp)
```

AST · строки 596–620

```
598 Объявляет — const UObject* CurrObject = FleshComp;
599 Объявляет — const AActor* Actor = nullptr;
600 Тело цикла — do
601   Записывает в CurrObject значение CurrObject->GetOuter()
602   Записывает в Actor значение Cast<AActor>(CurrObject)
600 Условие продолжения — (!Actor)
604 Объявляет — const UObject* ActorParent = Actor ? Actor->GetOuter() : nullptr;
606 Объявляет — FString CompName;
607 Если (ActorParent)
609   Записывает в CompName значение FleshComp->GetPathName(ActorParent)
611 Иначе
613   Вызывает FleshComp->GetName(CompName)
615 Если (!CompName.Len())
617   Записывает в CompName значение FString(TEXT("FleshCache"))
619 Возвращает CompName
```

<a id="sym-220926"></a>

## Chaos::FFleshCacheAdapter::GetUSDCacheFilePathRO

Plugins/Experimental/ChaosFlesh/Source/ChaosFleshEngine/Private/ChaosCache/FleshComponentCacheAdapter.cpp, строка 622 · function

```
FString Chaos::FFleshCacheAdapter::GetUSDCacheFilePathRO(const FObservedComponent & InObserved,const UDeformablePhysicsComponent * FleshComp)
```

AST · строки 622–648

```
626 Объявляет — FString CacheDir = GetUSDCacheDirectory(InObserved);
627 Объявляет — FString CompName = GetUSDCacheFileName(FleshComp);
628 Объявляет — FString PrimPath = UsdUtils::GetPrimPathForObject(FleshComp);
631 Объявляет — TArray<FString> SupportedFormats = UnrealUSDWrapper::GetNativeFileFormats();
632 Перебор — for (const FString& Ext : SupportedFormats)
634   Объявляет — FString FileName = FString::Printf(TEXT("%s.%s"), *CompName, *Ext);
635   Объявляет — FString FilePath = FPaths::Combine(CacheDir, FileName);
636   Если (FPaths::FileExists(FilePath))
638     Возвращает FilePath
643 Объявляет — FString Ext = CVarParams.bWriteBinary ? FString(TEXT("usd")) : FString(TEXT("usda"));
644 Объявляет — FString FileName = FString::Printf(TEXT("%s.%s"), *CompName, *Ext);
645 Объявляет — FString FilePath = FPaths::Combine(CacheDir, FileName);
647 Возвращает FilePath
```

<a id="sym-220927"></a>

## Chaos::FFleshCacheAdapter::GetUSDCacheFilePathRW

Plugins/Experimental/ChaosFlesh/Source/ChaosFleshEngine/Private/ChaosCache/FleshComponentCacheAdapter.cpp, строка 650 · function

```
FString Chaos::FFleshCacheAdapter::GetUSDCacheFilePathRW(const FObservedComponent & InObserved,const UDeformablePhysicsComponent * FleshComp)
```

AST · строки 650–663

```
654 Объявляет — FString CacheDir = GetUSDCacheDirectory(InObserved);
655 Объявляет — FString CompName = GetUSDCacheFileName(FleshComp);
656 Объявляет — FString PrimPath = UsdUtils::GetPrimPathForObject(FleshComp);
657 Объявляет — FString Ext = CVarParams.bWriteBinary ? FString(TEXT("usd")) : FString(TEXT("usda"));
658 Объявляет — FString FileName = FString::Printf(TEXT("%s.%s"), *CompName, *Ext);
659 Объявляет — FString FilePath = FPaths::Combine(CacheDir, FileName);
662 Возвращает FilePath
```

<a id="sym-220928"></a>

## Chaos::FFleshCacheAdapter::InitializeForRecord

Plugins/Experimental/ChaosFlesh/Source/ChaosFleshEngine/Private/ChaosCache/FleshComponentCacheAdapter.cpp, строка 666 · function

```
bool Chaos::FFleshCacheAdapter::InitializeForRecord(UPrimitiveComponent * InComponent,FObservedComponent & InObserved)
```

AST · строки 666–787

```
668 Если ( FDeformableSolver* Solver = GetDeformableSolver(InComponent))
670   Объявляет — FDeformableSolver::FGameThreadAccess GameThreadAccess(Solver, Softs::FGameThreadAccessor());
671   Вызывает GameThreadAccess.SetEnableSolver(true)
672   Если (UFleshComponent* FleshComp = CastChecked<UFleshComponent>(InComponent))
674     Вызывает FleshComp->ResetDynamicCollection()
676     Ветка препроцессора — #if USE_USD_SDK && DO_USD_CACHING
681       Объявляет — FString CompName = GetUSDCacheFileName(FleshComp);
682       Объявляет — FString CacheDir = GetUSDCacheDirectory(InObserved);
683       Объявляет — FPlatformFileManager& FileManager = FPlatformFileManager::Get();
684       Объявляет — IPlatformFile& PlatformFile = FileManager.GetPlatformFile();
685       Если (!PlatformFile.DirectoryExists(*CacheDir))
687         Если (!PlatformFile.CreateDirectoryTree(*CacheDir))
689           Вызывает UE_LOGF(LogChaosFleshCache, Error, "Failed to create output directory: '%ls'", *CacheDir)
690           Возвращает false
694       Объявляет — const UFleshAsset* RestCollectionAsset = FleshComp->GetRestCollection();
695       Объявляет — TSharedPtr<const FFleshCollection> RestCollection = RestCollectionAsset ? RestCollectionAsset->GetFleshCollection() : nullptr;
696       Если (!RestCollection)
698         Вызывает UE_LOGF(LogChaosFleshCache, Error, "Failed to get rest collection from flesh component: '%ls'", *FleshComp->GetName())
699         Возвращает false
702       Объявляет — FPrimitiveStage& PrimitiveStage = PrimitiveStages.FindOrAdd(InComponent);
704       Записывает в PrimitiveStage.PrimPath значение UsdUtils::GetPrimPathForObject(FleshComp)
705       Если (bUseMonolith)
707         Записывает в bReadOnly значение false
708         Объявляет — FString Ext = CVarParams.bWriteBinary ? FString(TEXT("usd")) : FString(TEXT("usda"));
709         Объявляет — FString FileName = FString::Printf(TEXT("%s.%s"), *CompName, *Ext);
710         Записывает в PrimitiveStage.FilePath значение FPaths::Combine(CacheDir, FileName)
711         Если (CVarParams.bNoClobber)
713           Если (PlatformFile.FileExists(*PrimitiveStage.FilePath))
717             Объявляет — FString UniqueFilePath;
718             Объявляет — int32 i = 1;
719             Тело цикла — do
720               Объявляет — FString UniqueCompName = FString::Printf(TEXT("%s_%d.%s"), *CompName, i++, *Ext);
721               Записывает в UniqueFilePath значение FPaths::Combine(CacheDir, UniqueCompName)
719             Условие продолжения — (PlatformFile.FileExists(*UniqueFilePath))
723             Если (bRestartSimulation)
725               Если (!PlatformFile.CopyFile(*UniqueFilePath, *PrimitiveStage.FilePath))
727                 Вызывает UE_LOGF(LogChaosFleshCache, Error, "Failed to copy file from '%ls' to '%ls'.", *PrimitiveStage.FilePath, *UniqueFilePath)
728                 Возвращает false
731             Иначе
733               Если (!PlatformFile.MoveFile(*UniqueFilePath, *PrimitiveStage.FilePath))
735                 Вызывает UE_LOGF(LogChaosFleshCache, Error, "Failed to rename file from '%ls' to '%ls'.", *PrimitiveStage.FilePath, *UniqueFilePath)
736                 Возвращает false
741         Иначе
743           Если (!bRestartSimulation && !PlatformFile.DeleteFile(*PrimitiveStage.FilePath))
745             Вызывает UE_LOGF(LogChaosFleshCache, Error, "Failed to remove existing cache file: '%ls'", *PrimitiveStage.FilePath)
746             Возвращает false
750         Если (PrimitiveStage.MonolithStage)
752           Вызывает UE::ChaosCachingUSD::CloseStage(PrimitiveStage.MonolithStage)
754         Если (bRestartSimulation)
756           Если (!UE::ChaosCachingUSD::OpenStage(PrimitiveStage.FilePath, PrimitiveStage.MonolithStage))
758             Вызывает UE_LOGF(LogChaosFleshCache, Error, "Failed to read restart USD file: '%ls'", *PrimitiveStage.FilePath)
759             Возвращает false
761           Если (!UE::ChaosCachingUSD::DeletePointsInTimeRange(PrimitiveStage.MonolithStage, PrimitiveStage.PrimPath, RestartTimeStart, RestartTimeEnd))
763             Вызывает UE_LOGF(LogChaosFleshCache, Error, "Failed to delete USD data in file: '%ls', delete range: [%f, %f]", *PrimitiveStage.FilePath, RestartTimeStart, RestartTimeEnd)
764             Возвращает false
767         Иначе
769           Если (!UE::ChaosCachingUSD::NewStage(PrimitiveStage.FilePath, PrimitiveStage.MonolithStage))
771             Вызывает UE_LOGF(LogChaosFleshCache, Error, "Failed to create new USD file: '%ls'", *PrimitiveStage.FilePath)
772             Возвращает false
774           Если (!UE::ChaosCachingUSD::WriteTetMesh(PrimitiveStage.MonolithStage, PrimitiveStage.PrimPath, *RestCollection))
776             Вызывает UE_LOGF(LogChaosFleshCache, Error, "Failed to write tetrahedron mesh '%ls' to USD file: '%ls'", *PrimitiveStage.PrimPath, *PrimitiveStage.FilePath)
777             Возвращает false
786 Возвращает true
```

<a id="sym-220929"></a>

## Chaos::FFleshCacheAdapter::InitializeForPlayback

Plugins/Experimental/ChaosFlesh/Source/ChaosFleshEngine/Private/ChaosCache/FleshComponentCacheAdapter.cpp, строка 789 · function

```
bool Chaos::FFleshCacheAdapter::InitializeForPlayback(UPrimitiveComponent * InComponent,FObservedComponent & InObserved,float InTime)
```

AST · строки 789–846

```
791 Вызывает EnsureIsInGameThreadContext()
793 Если (FDeformableSolver* Solver = GetDeformableSolver(InComponent))
795   Объявляет — FDeformableSolver::FGameThreadAccess GameThreadAccess(Solver, Softs::FGameThreadAccessor());
796   Если (UDeformableTetrahedralComponent* FleshComp = CastChecked<UDeformableTetrahedralComponent>(InComponent))
798     Вызывает FleshComp->ResetDynamicCollection()
800     Если (FleshComp->GetPhysicsProxy()->As<Chaos::Softs::FFleshThreadingProxy>())
802       Вызывает FleshComp->GetPhysicsProxy()->As<Chaos::Softs::FFleshThreadingProxy>()->SetIsCached(true)
804     Ветка препроцессора — #if USE_USD_SDK && DO_USD_CACHING
809       Объявляет — FPrimitiveStage& PrimitiveStage = PrimitiveStages.FindOrAdd(InComponent);
811       Записывает в PrimitiveStage.PrimPath значение UsdUtils::GetPrimPathForObject(FleshComp)
812       Если (bUseMonolith)
814         Записывает в bReadOnly значение true
815         Записывает в PrimitiveStage.FilePath значение GetUSDCacheFilePathRO(InObserved, FleshComp)
817         Объявляет — FPlatformFileManager& FileManager = FPlatformFileManager::Get();
818         Объявляет — IPlatformFile& PlatformFile = FileManager.GetPlatformFile();
819         Если (PlatformFile.FileExists(*PrimitiveStage.FilePath))
821           Если (PrimitiveStage.MonolithStage)
823             Вызывает UE::ChaosCachingUSD::CloseStage(PrimitiveStage.MonolithStage)
825           Если (!UE::ChaosCachingUSD::OpenStage(PrimitiveStage.FilePath, PrimitiveStage.MonolithStage))
827             Вызывает UE_LOGF(LogChaosFleshCache, Error, "Failed to open USD cache file: '%ls'", *PrimitiveStage.FilePath)
828             Возвращает false
831         Иначе
833           Вызывает UE_LOGF(LogChaosFleshCache, Error, "USD cache file not found: '%ls'", *PrimitiveStage.FilePath)
834           Возвращает false
837       Если (!bUseMonolith)
839         Вызывает UE_LOGF(LogChaosFleshCache, Warning, "No USD file structure selected (bMonolith).")
845 Возвращает true
```

<a id="sym-220930"></a>

## Chaos::FFleshCacheAdapter::Finalize

Plugins/Experimental/ChaosFlesh/Source/ChaosFleshEngine/Private/ChaosCache/FleshComponentCacheAdapter.cpp, строка 848 · function

```
void Chaos::FFleshCacheAdapter::Finalize()
```

AST · строки 848–872

```
850 Ветка препроцессора — #if USE_USD_SDK && DO_USD_CACHING
852   Перебор — for(TPair<UPrimitiveComponent*,FPrimitiveStage>& PrimitiveStage : PrimitiveStages)
855     Если (PrimitiveStage.Value.MonolithStage)
857       Если (!bReadOnly)
859         Вызывает UE::ChaosCachingUSD::SaveStage(PrimitiveStage.Value.MonolithStage, PrimitiveStage.Value.MinTime, PrimitiveStage.Value.MaxTime)
861       Вызывает UE::ChaosCachingUSD::CloseStage(PrimitiveStage.Value.MonolithStage)
862       Записывает в PrimitiveStage.Value.MonolithStage значение UE::FUsdStage()
865     Вызывает PrimitiveStage.Value.PrimPath.Empty()
866     Вызывает PrimitiveStage.Value.FilePath.Empty()
867     Записывает в PrimitiveStage.Value.MinTime значение TNumericLimits<double>::Max()
868     Записывает в PrimitiveStage.Value.MaxTime значение TNumericLimits<double>::Lowest()
870   Вызывает PrimitiveStages.Reset()
```

<a id="sym-220931"></a>

## ADeformableCollisionsActor::ADeformableCollisionsActor

Plugins/Experimental/ChaosFlesh/Source/ChaosFleshEngine/Private/ChaosFlesh/ChaosDeformableCollisionsActor.cpp, строка 11 · function

```
ADeformableCollisionsActor::ADeformableCollisionsActor(const FObjectInitializer & ObjectInitializer)
```

AST · строки 11–17

```
12 Инициализирует — : Super(ObjectInitializer)
14 Записывает в DeformableCollisionsComponent значение CreateDefaultSubobject<UDeformableCollisionsComponent>(TEXT("DeformableCollisionsComponent"))
15 Записывает в RootComponent значение DeformableCollisionsComponent
16 Записывает в PrimaryActorTick.bCanEverTick значение false
```

<a id="sym-220932"></a>

## ADeformableCollisionsActor::CustomizeDetails

Plugins/Experimental/ChaosFlesh/Source/ChaosFleshEngine/Private/ChaosFlesh/ChaosDeformableCollisionsActor.cpp, строка 20 · function

```
void ADeformableCollisionsActor::CustomizeDetails(IDetailLayoutBuilder & DetailBuilder)
```

AST · строки 20–24

```
22 Объявляет — TSharedPtr<IPropertyHandle> bReplicatePhysicsProperty = DetailBuilder.GetProperty(GET_MEMBER_NAME_CHECKED(ADeformableCollisionsActor, bAsyncPhysicsTickEnabled), AActor::StaticClass());
23 Вызывает bReplicatePhysicsProperty->MarkHiddenByCustomization()
```

<a id="sym-220933"></a>

## ADeformableCollisionsActor::EnableSimulation

Plugins/Experimental/ChaosFlesh/Source/ChaosFleshEngine/Private/ChaosFlesh/ChaosDeformableCollisionsActor.cpp, строка 27 · function

```
void ADeformableCollisionsActor::EnableSimulation(ADeformableSolverActor * InActor)
```

AST · строки 27–36

```
29 Если (InActor)
31   Если (DeformableCollisionsComponent)
33     Вызывает DeformableCollisionsComponent->EnableSimulation(InActor->GetDeformableSolverComponent())
```

<a id="sym-220934"></a>

## ADeformableCollisionsActor::PreEditChange

Plugins/Experimental/ChaosFlesh/Source/ChaosFleshEngine/Private/ChaosFlesh/ChaosDeformableCollisionsActor.cpp, строка 40 · function

```
void ADeformableCollisionsActor::PreEditChange(FProperty * PropertyThatWillChange)
```

AST · строки 40–51

```
42 Вызывает Super::PreEditChange(PropertyThatWillChange)
43 Если (PropertyThatWillChange && PropertyThatWillChange->GetFName() == GET_MEMBER_NAME_CHECKED(ADeformableCollisionsActor, PrimarySolver))
45   Записывает в PreEditChangePrimarySolver значение PrimarySolver
47 Если (PropertyThatWillChange && PropertyThatWillChange->GetFName() == GET_MEMBER_NAME_CHECKED(ADeformableCollisionsActor, StaticCollisions))
49   Записывает в PreEditChangeCollisionBodies значение StaticCollisions
```

<a id="sym-220935"></a>

## ADeformableCollisionsActor::PostEditChangeProperty

Plugins/Experimental/ChaosFlesh/Source/ChaosFleshEngine/Private/ChaosFlesh/ChaosDeformableCollisionsActor.cpp, строка 54 · function

```
void ADeformableCollisionsActor::PostEditChangeProperty(struct FPropertyChangedEvent & PropertyChangedEvent)
```

AST · строки 54–111

```
56 Вызывает Super::PostEditChangeProperty(PropertyChangedEvent)
58 Если (PropertyChangedEvent.Property && PropertyChangedEvent.Property->GetFName() == GET_MEMBER_NAME_CHECKED(ADeformableCollisionsActor, StaticCollisions))
60   Операция — typedef TObjectPtr<AStaticMeshActor> FActorType;
61   Объявляет — TSet< FActorType> A(PreEditChangeCollisionBodies), B(StaticCollisions);
62   Перебор — for (auto AddedActor : B.Difference(A).Array())
64     Если (AddedActor && AddedActor->GetStaticMeshComponent())
66       Вызывает GetCollisionsComponent()->AddStaticMeshComponent(AddedActor->GetStaticMeshComponent())
70   Перебор — for (auto RemovedActor : A.Difference(B).Array())
72     Если (RemovedActor && RemovedActor->GetStaticMeshComponent())
74       Вызывает GetCollisionsComponent()->RemoveStaticMeshComponent(RemovedActor->GetStaticMeshComponent())
78   Вызывает PreEditChangeCollisionBodies.Empty()
80 Если (PropertyChangedEvent.Property && PropertyChangedEvent.Property->GetFName() == GET_MEMBER_NAME_CHECKED(ADeformableCollisionsActor, PrimarySolver))
82   Если (PrimarySolver)
84     Если (UDeformableSolverComponent* SolverComponent = PrimarySolver->GetDeformableSolverComponent())
86       Если (DeformableCollisionsComponent)
88         Записывает в DeformableCollisionsComponent->PrimarySolverComponent значение SolverComponent
89         Если (!SolverComponent->ConnectedObjects.DeformableComponents.Contains(DeformableCollisionsComponent))
91           Вызывает SolverComponent->ConnectedObjects.DeformableComponents.Add(TObjectPtr<UDeformablePhysicsComponent>(DeformableCollisionsComponent))
96   Иначе
96     Если (PreEditChangePrimarySolver)
98       Если (UDeformableSolverComponent* SolverComponent = PreEditChangePrimarySolver->GetDeformableSolverComponent())
100         Если (DeformableCollisionsComponent)
102           Записывает в DeformableCollisionsComponent->PrimarySolverComponent значение nullptr
103           Если (SolverComponent->ConnectedObjects.DeformableComponents.Contains(DeformableCollisionsComponent))
105             Вызывает SolverComponent->ConnectedObjects.DeformableComponents.Remove(DeformableCollisionsComponent)
```

<a id="sym-220936"></a>

## DEFINE_LOG_CATEGORY_STATIC

Plugins/Experimental/ChaosFlesh/Source/ChaosFleshEngine/Private/ChaosFlesh/ChaosDeformableCollisionsComponent.cpp, строка 16 · prototype

```
DEFINE_LOG_CATEGORY_STATIC(LogUDeformableCollisionsComponentInternal,Log,All)
```

[Одноимённые определения макроса](macros.md#macro-424)

<a id="sym-220937"></a>

## UDeformableCollisionsComponent::UDeformableCollisionsComponent

Plugins/Experimental/ChaosFlesh/Source/ChaosFleshEngine/Private/ChaosFlesh/ChaosDeformableCollisionsComponent.cpp, строка 25 · function

```
UDeformableCollisionsComponent::UDeformableCollisionsComponent(const FObjectInitializer & ObjectInitializer)
```

AST · строки 25–30

```
26 Инициализирует — : Super(ObjectInitializer)
28 Записывает в PrimaryComponentTick.bCanEverTick значение false
29 Записывает в bTickInEditor значение false
```

<a id="sym-220938"></a>

## UDeformableCollisionsComponent::AddStaticMeshComponent

Plugins/Experimental/ChaosFlesh/Source/ChaosFleshEngine/Private/ChaosFlesh/ChaosDeformableCollisionsComponent.cpp, строка 32 · function

```
void UDeformableCollisionsComponent::AddStaticMeshComponent(UStaticMeshComponent * StaticMeshComponent)
```

AST · строки 32–44

```
34 Вызывает PERF_SCOPE(STAT_ChaosDeformable_UDeformableCollisionsComponent_AddStaticMeshComponent)
36 Если (StaticMeshComponent)
38   Если (!CollisionBodies.Contains(StaticMeshComponent))
40     Вызывает CollisionBodies.Add(TObjectPtr<UStaticMeshComponent>(StaticMeshComponent) )
41     Вызывает AddedBodies.Add(StaticMeshComponent)
```

<a id="sym-220939"></a>

## UDeformableCollisionsComponent::RemoveStaticMeshComponent

Plugins/Experimental/ChaosFlesh/Source/ChaosFleshEngine/Private/ChaosFlesh/ChaosDeformableCollisionsComponent.cpp, строка 46 · function

```
void UDeformableCollisionsComponent::RemoveStaticMeshComponent(UStaticMeshComponent * StaticMeshComponent)
```

AST · строки 46–58

```
48 Вызывает PERF_SCOPE(STAT_ChaosDeformable_UDeformableCollisionsComponent_RemoveStaticMeshComponent)
50 Если (StaticMeshComponent)
52   Если (CollisionBodies.Contains(StaticMeshComponent))
54     Вызывает CollisionBodies.Remove(TObjectPtr<UStaticMeshComponent>(StaticMeshComponent))
55     Вызывает RemovedBodies.Add(StaticMeshComponent)
```

<a id="sym-220940"></a>

## UDeformableCollisionsComponent::NewProxy

Plugins/Experimental/ChaosFlesh/Source/ChaosFleshEngine/Private/ChaosFlesh/ChaosDeformableCollisionsComponent.cpp, строка 61 · function

```
UDeformablePhysicsComponent::FThreadingProxy * UDeformableCollisionsComponent::NewProxy()
```

AST · строки 61–76

```
63 Вызывает PERF_SCOPE(STAT_ChaosDeformable_UDeformableCollisionsComponent_NewProxy)
65 Перебор — for (auto& Body : CollisionBodies)
67   Если (Body)
69     Если (!AddedBodies.Contains(Body))
71       Вызывает AddedBodies.Add(Body)
75 Возвращает new FCollisionThreadingProxy(this)
```

<a id="sym-220941"></a>

## UDeformableCollisionsComponent::NewDeformableData

Plugins/Experimental/ChaosFlesh/Source/ChaosFleshEngine/Private/ChaosFlesh/ChaosDeformableCollisionsComponent.cpp, строка 81 · function

```
UDeformableCollisionsComponent::FDataMapValue UDeformableCollisionsComponent::NewDeformableData()
```

AST · строки 81–232

```
83 Вызывает PERF_SCOPE(STAT_ChaosDeformable_UDeformableCollisionsComponent_NewDeformableData)
85 Объявляет — TArray<Chaos::Softs::FCollisionObjectAddedBodies> AddedBodiesData;
86 Объявляет — TArray<Chaos::Softs::FCollisionObjectRemovedBodies> RemovedBodiesData;
87 Объявляет — TArray<Chaos::Softs::FCollisionObjectUpdatedBodies> UpdateBodiesData;
89 Перебор — for (auto& CollisionBody : AddedBodies)
91   Если ( CollisionBody )
93     Если (UStaticMesh* StaticMesh = CollisionBody->GetStaticMesh())
95       Если (UBodySetup* BodySetup = StaticMesh->GetBodySetup())
97         Объявляет — using namespace Chaos;
98         Объявляет — FImplicitObject* Geometry = nullptr;
99         Объявляет — FTransform P = CollisionBody->GetComponentToWorld();
100         Объявляет — FVector Scale = P.GetScale3D();
101         Вызывает P.RemoveScaling()
103         Объявляет — const int32 NumShapes = BodySetup->AggGeom.SphereElems.Num() + BodySetup->AggGeom.BoxElems.Num() + BodySetup->AggGeom.ConvexElems.Num();
105         Объявляет — TArray<FTransform>& PrevXfs = CollisionBodiesPrevXf.FindOrAdd(CollisionBody);
106         Вызывает PrevXfs.SetNum(NumShapes)
107         Объявляет — int32 PrevXfIndex = 0;
110         Цикл — for( int8 Index = 0; Index < BodySetup->AggGeom.SphereElems.Num(); Index++, PrevXfIndex++)
112           Объявляет — FKSphereElem& S = BodySetup->AggGeom.SphereElems[Index];
113           Объявляет — FTransform ShapeTransform = FTransform(Scale * S.Center) * P;
114           Записывает в Geometry значение new ::Chaos::FSphere(FVector(0), S.Radius * Scale.GetMax())
115           Записывает в PrevXfs[PrevXfIndex] значение ShapeTransform
116           Вызывает AddedBodiesData.Add(Chaos::Softs::FCollisionObjectAddedBodies( { CollisionBody, Chaos::Softs::ERigidCollisionShapeType::Sphere, Index }, ShapeTransform, "", Geometry))
122         Цикл — for (int8 Index = 0; Index < BodySetup->AggGeom.BoxElems.Num(); Index++, PrevXfIndex++)
124           Объявляет — FKBoxElem& B = BodySetup->AggGeom.BoxElems[Index];
125           Объявляет — FTransform ShapeTransform = FTransform(Scale * B.Center) * P;
126           Записывает в Geometry значение new TBox<Chaos::FReal, 3>( -0.5 * Scale * FVector(B.X, B.Y, B.Z), 0.5 * Scale * FVector(B.X, B.Y, B.Z))
129           Записывает в PrevXfs[PrevXfIndex] значение ShapeTransform
130           Вызывает AddedBodiesData.Add(Chaos::Softs::FCollisionObjectAddedBodies( { CollisionBody, Chaos::Softs::ERigidCollisionShapeType::Box, Index }, ShapeTransform, "", Geometry))
136         Цикл — for (int8 Index = 0; Index < BodySetup->AggGeom.ConvexElems.Num(); Index++, PrevXfIndex++)
138           Объявляет — FKConvexElem& C = BodySetup->AggGeom.ConvexElems[Index];
139           Если (C.VertexData.Num())
141             Объявляет — FTransform ShapeTransform = C.GetTransform() * P;
142             Объявляет — FConvexPtr ConvexMesh = C.GetChaosConvexMesh();
143             Объявляет — TArray<FConvex::FVec3Type> Vertices;
144             Вызывает Vertices.SetNum(C.VertexData.Num())
145             Цикл — for (int i = 0; i < Vertices.Num(); i++)
147               Записывает в Vertices[i] значение C.VertexData[i] * Scale
149             Записывает в Geometry значение new FConvex(Vertices, 0.f)
150             Записывает в PrevXfs[PrevXfIndex] значение ShapeTransform
151             Вызывает AddedBodiesData.Add(Chaos::Softs::FCollisionObjectAddedBodies( { CollisionBody, Chaos::Softs::ERigidCollisionShapeType::Convex, Index}, ShapeTransform, "", Geometry))
161 Перебор — for (auto& RemovedBody : RemovedBodies)
163   Если (RemovedBody)
165     Вызывает RemovedBodiesData.Add({ {RemovedBody, Chaos::Softs::ERigidCollisionShapeType::Unknown, INDEX_NONE} })
166     Вызывает CollisionBodiesPrevXf.Remove(RemovedBody)
169 Вызывает AddedBodies.Empty()
170 Вызывает RemovedBodies.Empty()
172 Перебор — for (auto& CollisionBody : CollisionBodies)
174   Если (CollisionBody)
176     Если (UStaticMesh* StaticMesh = CollisionBody->GetStaticMesh())
178       Если (UBodySetup* BodySetup = StaticMesh->GetBodySetup())
180         Объявляет — FTransform P = CollisionBody->GetComponentToWorld();
181         Объявляет — FVector Scale = P.GetScale3D();
182         Вызывает P.RemoveScaling()
184         Объявляет — const int32 NumShapes = BodySetup->AggGeom.SphereElems.Num() + BodySetup->AggGeom.BoxElems.Num() + BodySetup->AggGeom.ConvexElems.Num();
186         Объявляет — TArray<FTransform>& PrevXfs = CollisionBodiesPrevXf.FindOrAdd(CollisionBody);
187         Вызывает PrevXfs.SetNum(NumShapes)
188         Объявляет — int32 PrevShapeXfIndex = 0;
190         Цикл — for (int8 Index = 0; Index < BodySetup->AggGeom.SphereElems.Num(); Index++, PrevShapeXfIndex++)
192           Объявляет — FKSphereElem& S = BodySetup->AggGeom.SphereElems[Index];
193           Объявляет — FTransform ShapeTransform = FTransform(Scale * S.Center) * P;
194           Если (!ShapeTransform.Equals(PrevXfs[Index]))
196             Записывает в PrevXfs[Index] значение ShapeTransform
197             Вызывает UpdateBodiesData.Add({ {CollisionBody, Chaos::Softs::ERigidCollisionShapeType::Sphere, Index},ShapeTransform })
201         Цикл — for (int8 Index = 0; Index < BodySetup->AggGeom.BoxElems.Num(); Index++, PrevShapeXfIndex++)
203           Объявляет — FKBoxElem& B = BodySetup->AggGeom.BoxElems[Index];
204           Объявляет — FTransform ShapeTransform = FTransform(Scale * B.Center) * P;
205           Если (!ShapeTransform.Equals(PrevXfs[Index]))
207             Записывает в PrevXfs[Index] значение ShapeTransform
208             Вызывает UpdateBodiesData.Add({ {CollisionBody, Chaos::Softs::ERigidCollisionShapeType::Box, Index},ShapeTransform })
212         Цикл — for (int8 Index = 0; Index < BodySetup->AggGeom.ConvexElems.Num(); Index++, PrevShapeXfIndex++)
214           Объявляет — FKConvexElem& C = BodySetup->AggGeom.ConvexElems[Index];
215           Если (C.VertexData.Num())
217             Объявляет — FTransform ShapeTransform = C.GetTransform() * P;
218             Если (!ShapeTransform.Equals(PrevXfs[Index]))
220               Записывает в PrevXfs[Index] значение ShapeTransform
221               Вызывает UpdateBodiesData.Add({ {CollisionBody, Chaos::Softs::ERigidCollisionShapeType::Convex, Index},ShapeTransform })
230 Возвращает FDataMapValue(new Chaos::Softs::FCollisionManagerProxy::FCollisionsInputBuffer( AddedBodiesData, RemovedBodiesData, UpdateBodiesData, this))
```

<a id="sym-220942"></a>

## ADeformableConstraintsActor::ADeformableConstraintsActor

Plugins/Experimental/ChaosFlesh/Source/ChaosFleshEngine/Private/ChaosFlesh/ChaosDeformableConstraintsActor.cpp, строка 11 · function

```
ADeformableConstraintsActor::ADeformableConstraintsActor(const FObjectInitializer & ObjectInitializer)
```

AST · строки 11–17

```
12 Инициализирует — : Super(ObjectInitializer)
14 Записывает в DeformableConstraintsComponent значение CreateDefaultSubobject<UDeformableConstraintsComponent>(TEXT("DeformableConstraintsComponent"))
15 Записывает в RootComponent значение DeformableConstraintsComponent
16 Записывает в PrimaryActorTick.bCanEverTick значение false
```

<a id="sym-220943"></a>

## ADeformableConstraintsActor::EnableSimulation

Plugins/Experimental/ChaosFlesh/Source/ChaosFleshEngine/Private/ChaosFlesh/ChaosDeformableConstraintsActor.cpp, строка 19 · function

```
void ADeformableConstraintsActor::EnableSimulation(ADeformableSolverActor * InActor)
```

AST · строки 19–28

```
21 Если (InActor)
23   Если (DeformableConstraintsComponent)
25     Вызывает DeformableConstraintsComponent->EnableSimulation(InActor->GetDeformableSolverComponent())
```

<a id="sym-220944"></a>

## ADeformableConstraintsActor::CustomizeDetails

Plugins/Experimental/ChaosFlesh/Source/ChaosFleshEngine/Private/ChaosFlesh/ChaosDeformableConstraintsActor.cpp, строка 31 · function

```
void ADeformableConstraintsActor::CustomizeDetails(IDetailLayoutBuilder & DetailBuilder)
```

AST · строки 31–35

```
33 Объявляет — TSharedPtr<IPropertyHandle> bReplicatePhysicsProperty = DetailBuilder.GetProperty(GET_MEMBER_NAME_CHECKED(ADeformableConstraintsActor, bAsyncPhysicsTickEnabled), AActor::StaticClass());
34 Вызывает bReplicatePhysicsProperty->MarkHiddenByCustomization()
```

<a id="sym-220945"></a>

## ADeformableConstraintsActor::PreEditChange

Plugins/Experimental/ChaosFlesh/Source/ChaosFleshEngine/Private/ChaosFlesh/ChaosDeformableConstraintsActor.cpp, строка 37 · function

```
void ADeformableConstraintsActor::PreEditChange(FProperty * PropertyThatWillChange)
```

AST · строки 37–52

```
39 Вызывает Super::PreEditChange(PropertyThatWillChange)
40 Если (PropertyThatWillChange && PropertyThatWillChange->GetFName() == GET_MEMBER_NAME_CHECKED(ADeformableConstraintsActor, PrimarySolver))
42   Записывает в PreEditChangePrimarySolver значение PrimarySolver
44 Иначе
44   Если (PropertyThatWillChange && PropertyThatWillChange->GetFName() == GET_MEMBER_NAME_CHECKED(ADeformableConstraintsActor, SourceBodies))
46     Записывает в PreEditChangeSourceBodies значение SourceBodies
48   Иначе
48     Если (PropertyThatWillChange && PropertyThatWillChange->GetFName() == GET_MEMBER_NAME_CHECKED(ADeformableConstraintsActor, TargetBodies))
50       Записывает в PreEditChangeTargetBodies значение TargetBodies
```

<a id="sym-220946"></a>

## ADeformableConstraintsActor::PostEditChangeProperty

Plugins/Experimental/ChaosFlesh/Source/ChaosFleshEngine/Private/ChaosFlesh/ChaosDeformableConstraintsActor.cpp, строка 55 · function

```
void ADeformableConstraintsActor::PostEditChangeProperty(struct FPropertyChangedEvent & PropertyChangedEvent)
```

AST · строки 55–142

```
57 Вызывает Super::PostEditChangeProperty(PropertyChangedEvent)
59 Если (PropertyChangedEvent.Property && PropertyChangedEvent.Property->GetFName() == GET_MEMBER_NAME_CHECKED(ADeformableConstraintsActor, TargetBodies))
61   Операция — typedef TObjectPtr<AFleshActor> FActorType;
62   Объявляет — TSet< FActorType> AT(PreEditChangeTargetBodies), BT(TargetBodies);
63   Объявляет — TSet< FActorType> AS(PreEditChangeSourceBodies), BS(SourceBodies);
64   Перебор — for (auto AddedTarget : BT.Difference(AT).Array())
66     Перебор — for (auto AddedSource : BS.Difference(AS).Array())
68       Если (AddedTarget && AddedTarget->GetFleshComponent())
70         Если (AddedSource && AddedSource->GetFleshComponent())
72           Вызывает GetConstraintsComponent()->AddConstrainedBodies(AddedSource->GetFleshComponent(), AddedTarget->GetFleshComponent(), FDeformableConstraintParameters())
79   Объявляет — TArray<FConstraintObject> ObjectsToRemove;
80   Перебор — for (auto RemovedSource : AS.Difference(BS).Array())
82     Перебор — for (FConstraintObject& Object : GetConstraintsComponent()->Constraints)
84       Если (RemovedSource && RemovedSource->GetFleshComponent())
86         Если (Object.Source == RemovedSource->GetFleshComponent())
88           Вызывает ObjectsToRemove.Add(Object)
93   Перебор — for (auto RemovedTarget : AT.Difference(BT).Array())
95     Перебор — for (FConstraintObject& Object : GetConstraintsComponent()->Constraints)
97       Если (RemovedTarget && RemovedTarget->GetFleshComponent())
99         Если (Object.Target == RemovedTarget->GetFleshComponent())
101           Вызывает ObjectsToRemove.Add(Object)
107   Вызывает GetConstraintsComponent()->Constraints.RemoveAll([&ObjectsToRemove](const FConstraintObject& Request) {return ObjectsToRemove.Contains(Request); })
108   Вызывает PreEditChangeSourceBodies.Empty()
109   Вызывает PreEditChangeTargetBodies.Empty()
111 Если (PropertyChangedEvent.Property && PropertyChangedEvent.Property->GetFName() == GET_MEMBER_NAME_CHECKED(ADeformableConstraintsActor, PrimarySolver))
113   Если (PrimarySolver)
115     Если (UDeformableSolverComponent* SolverComponent = PrimarySolver->GetDeformableSolverComponent())
117       Если (DeformableConstraintsComponent)
119         Записывает в DeformableConstraintsComponent->PrimarySolverComponent значение SolverComponent
120         Если (!SolverComponent->ConnectedObjects.DeformableComponents.Contains(DeformableConstraintsComponent))
122           Вызывает SolverComponent->ConnectedObjects.DeformableComponents.Add(TObjectPtr<UDeformablePhysicsComponent>(DeformableConstraintsComponent))
127   Иначе
127     Если (PreEditChangePrimarySolver)
129       Если (UDeformableSolverComponent* SolverComponent = PreEditChangePrimarySolver->GetDeformableSolverComponent())
131         Если (DeformableConstraintsComponent)
133           Записывает в DeformableConstraintsComponent->PrimarySolverComponent значение nullptr
134           Если (SolverComponent->ConnectedObjects.DeformableComponents.Contains(DeformableConstraintsComponent))
136             Вызывает SolverComponent->ConnectedObjects.DeformableComponents.Remove(DeformableConstraintsComponent)
```

<a id="sym-220947"></a>

## ADeformableConstraintsActor::PostEditChangeProperty::__anoncfc55b010102

Plugins/Experimental/ChaosFlesh/Source/ChaosFleshEngine/Private/ChaosFlesh/ChaosDeformableConstraintsActor.cpp, строка 107 · function

```
ADeformableConstraintsActor::PostEditChangeProperty::__anoncfc55b010102(const FConstraintObject& Request)
```

Лямбда AST · строки 107–107

```
107 Захват лямбды — [&ObjectsToRemove]
107 Возвращает ObjectsToRemove.Contains(Request)
```

<a id="sym-220948"></a>

## DEFINE_LOG_CATEGORY_STATIC

Plugins/Experimental/ChaosFlesh/Source/ChaosFleshEngine/Private/ChaosFlesh/ChaosDeformableConstraintsComponent.cpp, строка 9 · prototype

```
DEFINE_LOG_CATEGORY_STATIC(LogUDeformableConstraintsComponentInternal,Log,All)
```

[Одноимённые определения макроса](macros.md#macro-424)

<a id="sym-220949"></a>

## UDeformableConstraintsComponent::UDeformableConstraintsComponent

Plugins/Experimental/ChaosFlesh/Source/ChaosFleshEngine/Private/ChaosFlesh/ChaosDeformableConstraintsComponent.cpp, строка 12 · function

```
UDeformableConstraintsComponent::UDeformableConstraintsComponent(const FObjectInitializer & ObjectInitializer)
```

AST · строки 12–17

```
13 Инициализирует — : Super(ObjectInitializer)
15 Записывает в PrimaryComponentTick.bCanEverTick значение false
16 Записывает в bTickInEditor значение false
```

<a id="sym-220950"></a>

## UDeformableConstraintsComponent::AddConstrainedBodies

Plugins/Experimental/ChaosFlesh/Source/ChaosFleshEngine/Private/ChaosFlesh/ChaosDeformableConstraintsComponent.cpp, строка 19 · function

```
void UDeformableConstraintsComponent::AddConstrainedBodies(UFleshComponent * SourceComponent,UFleshComponent * TargetComponent,FDeformableConstraintParameters InParameters)
```

AST · строки 19–35

```
26 Объявляет — FConstraintObject Constraint(SourceComponent, TargetComponent, InParameters);
27 Если (IsValid(Constraint))
29   Если (!Constraints.Contains(Constraint))
31     Вызывает Constraints.Add(Constraint)
32     Вызывает AddedConstraints.Add(Constraint)
```

<a id="sym-220951"></a>

## UDeformableConstraintsComponent::RemoveConstrainedBodies

Plugins/Experimental/ChaosFlesh/Source/ChaosFleshEngine/Private/ChaosFlesh/ChaosDeformableConstraintsComponent.cpp, строка 38 · function

```
void UDeformableConstraintsComponent::RemoveConstrainedBodies(UFleshComponent * SourceComponent,UFleshComponent * TargetComponent,FDeformableConstraintParameters InParameters)
```

AST · строки 38–54

```
45 Объявляет — FConstraintObject Constraint(SourceComponent, TargetComponent, InParameters);
46 Если (IsValid(Constraint))
48   Если (Constraints.Contains(Constraint))
50     Вызывает Constraints.Remove(Constraint)
51     Вызывает RemovedConstraints.Add(Constraint)
```

<a id="sym-220952"></a>

## UDeformableConstraintsComponent::NewProxy

Plugins/Experimental/ChaosFlesh/Source/ChaosFleshEngine/Private/ChaosFlesh/ChaosDeformableConstraintsComponent.cpp, строка 57 · function

```
UDeformablePhysicsComponent::FThreadingProxy * UDeformableConstraintsComponent::NewProxy()
```

AST · строки 57–72

```
61 Перебор — for (auto& Constraint : Constraints)
63   Если (IsValid(Constraint))
65     Если (!AddedConstraints.Contains(Constraint))
67       Вызывает AddedConstraints.Add(Constraint)
71 Возвращает new FConstraintThreadingProxy(this)
```

<a id="sym-220953"></a>

## UDeformableConstraintsComponent::IsValid

Plugins/Experimental/ChaosFlesh/Source/ChaosFleshEngine/Private/ChaosFlesh/ChaosDeformableConstraintsComponent.cpp, строка 74 · function

```
bool UDeformableConstraintsComponent::IsValid(const FConstraintObject & Key) const
```

AST · строки 74–77

```
76 Возвращает Key.Source && Key.Target
```

<a id="sym-220954"></a>

## UDeformableConstraintsComponent::NewDeformableData

Plugins/Experimental/ChaosFlesh/Source/ChaosFleshEngine/Private/ChaosFlesh/ChaosDeformableConstraintsComponent.cpp, строка 81 · function

```
UDeformableConstraintsComponent::FDataMapValue UDeformableConstraintsComponent::NewDeformableData()
```

AST · строки 81–110

```
85 Объявляет — TArray<Chaos::Softs::FConstraintObjectAdded> AddedConstraintsData;
86 Объявляет — TArray<Chaos::Softs::FConstraintObjectRemoved> RemovedConstraintsData;
87 Объявляет — TArray<Chaos::Softs::FConstraintObjectUpdated> UpdateConstraintData;
89 Перебор — for (auto& Constraint : AddedConstraints)
91   Если (IsValid(Constraint))
93     Вызывает AddedConstraintsData.Add(Constraint.ToChaos())
97 Перебор — for (auto& Constraint : RemovedConstraints)
99   Если (IsValid(Constraint))
101     Вызывает RemovedConstraintsData.Add(Constraint.ToChaos())
105 Вызывает AddedConstraints.Empty()
106 Вызывает RemovedConstraints.Empty()
108 Возвращает FDataMapValue(new Chaos::Softs::FConstraintManagerProxy::FConstraintsInputBuffer( AddedConstraintsData, RemovedConstraintsData, UpdateConstraintData, this))
```

<a id="sym-220955"></a>

## DEFINE_LOG_CATEGORY_STATIC

Plugins/Experimental/ChaosFlesh/Source/ChaosFleshEngine/Private/ChaosFlesh/ChaosDeformableGPUBuffers.cpp, строка 8 · prototype

```
DEFINE_LOG_CATEGORY_STATIC(LogFleshDeformerBuffers,Log,All)
```

[Одноимённые определения макроса](macros.md#macro-424)

<a id="sym-220956"></a>

## FFloatArrayBufferWithSRV::Init

Plugins/Experimental/ChaosFlesh/Source/ChaosFleshEngine/Private/ChaosFlesh/ChaosDeformableGPUBuffers.cpp, строка 29 · function

```
void FFloatArrayBufferWithSRV::Init(const float * InArray,const int32 Num)
```

AST · строки 29–37

```
31 Вызывает Array.SetNumUninitialized(Num)
32 Цикл — for (int i = 0; i < Num; i++)
34   Записывает в Array[i] значение InArray[i]
36 Записывает в NumValues значение Num
```

<a id="sym-220957"></a>

## FFloatArrayBufferWithSRV::GetBufferSize

Plugins/Experimental/ChaosFlesh/Source/ChaosFleshEngine/Private/ChaosFlesh/ChaosDeformableGPUBuffers.cpp, строка 39 · function

```
uint32 FFloatArrayBufferWithSRV::GetBufferSize() const
```

AST · строки 39–42

```
41 Возвращает NumValues * sizeof(float)
```

<a id="sym-220958"></a>

## FFloatArrayBufferWithSRV::InitRHI

Plugins/Experimental/ChaosFlesh/Source/ChaosFleshEngine/Private/ChaosFlesh/ChaosDeformableGPUBuffers.cpp, строка 44 · function

```
void FFloatArrayBufferWithSRV::InitRHI(FRHICommandListBase & RHICmdList)
```

AST · строки 44–75

```
46 Если (Array.Num() > 0)
48   Записывает в VertexBufferRHI значение UE::RHIResourceUtils::CreateVertexBufferFromArray( RHICmdList, TEXT("UMLDeformerModel::FFloatArrayBufferWithSRV"), EBufferUsageFlags::Static | EBufferUsageFlags::ShaderResource, MakeConstArrayView(Array) )
55   Если (bEmptyArray)
57     Вызывает Array.Empty()
60   Записывает в ShaderResourceViewRHI значение RHICmdList.CreateShaderResourceView( VertexBufferRHI, FRHIViewDesc::CreateBufferSRV() .SetType(FRHIViewDesc::EBufferType::Typed) .SetFormat(PF_R32_FLOAT))
66   Вызывает UE_LOGF(LogFleshDeformerBuffers, Log, "FFloatArrayBufferWithSRV - '%ls' - Buffer size: %zu, Array num: %d", *BufferName, Array.Num() * sizeof(float), Array.Num())
70 Иначе
72   Записывает в VertexBufferRHI значение nullptr
73   Записывает в ShaderResourceViewRHI значение nullptr
```

<a id="sym-220959"></a>

## FHalfArrayBufferWithSRV::Init

Plugins/Experimental/ChaosFlesh/Source/ChaosFleshEngine/Private/ChaosFlesh/ChaosDeformableGPUBuffers.cpp, строка 81 · function

```
void FHalfArrayBufferWithSRV::Init(const FFloat16 * InArray,const int32 Num)
```

AST · строки 81–89

```
83 Вызывает Array.SetNumUninitialized(Num)
84 Цикл — for (int32 i = 0; i < Num; i++)
86   Записывает в Array[i] значение InArray[i]
88 Записывает в NumValues значение Num
```

<a id="sym-220960"></a>

## FHalfArrayBufferWithSRV::Init

Plugins/Experimental/ChaosFlesh/Source/ChaosFleshEngine/Private/ChaosFlesh/ChaosDeformableGPUBuffers.cpp, строка 91 · function

```
void FHalfArrayBufferWithSRV::Init(const float * InArray,const int32 Num)
```

AST · строки 91–99

```
93 Вызывает Array.SetNumUninitialized(Num)
94 Цикл — for (int32 i = 0; i < Num; i++)
96   Записывает в Array[i] значение FFloat16(InArray[i])
98 Записывает в NumValues значение Num
```

<a id="sym-220961"></a>

## FHalfArrayBufferWithSRV::Init

Plugins/Experimental/ChaosFlesh/Source/ChaosFleshEngine/Private/ChaosFlesh/ChaosDeformableGPUBuffers.cpp, строка 101 · function

```
void FHalfArrayBufferWithSRV::Init(const TArray<float> & InArray)
```

AST · строки 101–112

```
103 Если (InArray.IsEmpty())
105   Вызывает Array.SetNum(0)
106   Записывает в NumValues значение 0
108 Иначе
110   Вызывает Init(&InArray[0], InArray.Num())
```

<a id="sym-220962"></a>

## FHalfArrayBufferWithSRV::GetBufferSize

Plugins/Experimental/ChaosFlesh/Source/ChaosFleshEngine/Private/ChaosFlesh/ChaosDeformableGPUBuffers.cpp, строка 114 · function

```
uint32 FHalfArrayBufferWithSRV::GetBufferSize() const
```

AST · строки 114–117

```
116 Возвращает NumValues * sizeof(FFloat16)
```

<a id="sym-220963"></a>

## FHalfArrayBufferWithSRV::InitRHI

Plugins/Experimental/ChaosFlesh/Source/ChaosFleshEngine/Private/ChaosFlesh/ChaosDeformableGPUBuffers.cpp, строка 119 · function

```
void FHalfArrayBufferWithSRV::InitRHI(FRHICommandListBase & RHICmdList)
```

AST · строки 119–147

```
121 Если (Array.Num() > 0)
123   Записывает в VertexBufferRHI значение UE::RHIResourceUtils::CreateVertexBufferFromArray( RHICmdList, TEXT("FHalfArrayBufferWithSRV"), EBufferUsageFlags::Static | EBufferUsageFlags::ShaderResource, MakeConstArrayView(Array) )
130   Вызывает Array.Empty()
132   Записывает в ShaderResourceViewRHI значение RHICmdList.CreateShaderResourceView( VertexBufferRHI, FRHIViewDesc::CreateBufferSRV() .SetType(FRHIViewDesc::EBufferType::Typed) .SetFormat(PF_R16F))
138   Вызывает UE_LOGF(LogFleshDeformerBuffers, Log, "FHalfArrayBufferWithSRV - '%ls' - Buffer size: %d, Array num: %d", *BufferName, GetBufferSize(), NumValues)
142 Иначе
144   Записывает в VertexBufferRHI значение nullptr
145   Записывает в ShaderResourceViewRHI значение nullptr
```

<a id="sym-220964"></a>

## FIndexArrayBufferWithSRV::Init

Plugins/Experimental/ChaosFlesh/Source/ChaosFleshEngine/Private/ChaosFlesh/ChaosDeformableGPUBuffers.cpp, строка 153 · function

```
void FIndexArrayBufferWithSRV::Init(const int32 * InArray,const int32 Num)
```

AST · строки 153–170

```
155 Вызывает Array.SetNumUninitialized(Num)
156 Объявляет — int32 MinV = TNumericLimits<int32>::Max();
157 Объявляет — int32 MaxV = -TNumericLimits<int32>::Max();
158 Цикл — for (int32 i = 0; i < Num; i++)
160   Записывает в MinV значение InArray[i] < MinV ? InArray[i] : MinV
161   Записывает в MaxV значение InArray[i] > MaxV ? InArray[i] : MaxV
162   Записывает в Array[i] значение InArray[i]
164 Записывает в NumValues значение Array.Num()
166 Объявляет — int32 Range = MaxV - MinV;
167 Записывает в bUint8 значение Range <= TNumericLimits<uint8>::Max()
168 Записывает в bUint16 значение Range <= TNumericLimits<uint16>::Max()
169 Записывает в Offset значение -MinV
```

<a id="sym-220965"></a>

## FIndexArrayBufferWithSRV::Init

Plugins/Experimental/ChaosFlesh/Source/ChaosFleshEngine/Private/ChaosFlesh/ChaosDeformableGPUBuffers.cpp, строка 172 · function

```
void FIndexArrayBufferWithSRV::Init(const uint32 * InArray,const int32 Num)
```

AST · строки 172–189

```
174 Вызывает Array.SetNumUninitialized(Num)
175 Объявляет — uint32 MinV = TNumericLimits<uint32>::Max();
176 Объявляет — uint32 MaxV = 0;
177 Цикл — for (int32 i = 0; i < Num; i++)
179   Записывает в MinV значение InArray[i] < MinV ? InArray[i] : MinV
180   Записывает в MaxV значение InArray[i] > MaxV ? InArray[i] : MaxV
181   Записывает в Array[i] значение InArray[i]
183 Записывает в NumValues значение Array.Num()
185 Объявляет — uint32 Range = MaxV - MinV;
186 Записывает в bUint8 значение Range <= TNumericLimits<uint8>::Max()
187 Записывает в bUint16 значение Range <= TNumericLimits<uint16>::Max()
188 Записывает в Offset значение -static_cast<int32>(MinV)
```

<a id="sym-220966"></a>

## FIndexArrayBufferWithSRV::GetBufferSize

Plugins/Experimental/ChaosFlesh/Source/ChaosFleshEngine/Private/ChaosFlesh/ChaosDeformableGPUBuffers.cpp, строка 191 · function

```
uint32 FIndexArrayBufferWithSRV::GetBufferSize() const
```

AST · строки 191–198

```
193 Объявляет — const int32 NumIndices = Array.Num();
194 Объявляет — const int32 ValuesPerSlot = bForce32 ? 1 : bUint8 ? 4 : bUint16 ? 2 : 1;
195 Объявляет — const int32 NumSlots = static_cast<int32>(ceil(static_cast<float>(NumIndices) / ValuesPerSlot));
196 Объявляет — const int32 BufferSize = NumSlots * sizeof(uint32);
197 Возвращает BufferSize
```

<a id="sym-220967"></a>

## UnpackUInt

Plugins/Experimental/ChaosFlesh/Source/ChaosFleshEngine/Private/ChaosFlesh/ChaosDeformableGPUBuffers.cpp, строка 201 · function

```
uint32 UnpackUInt(const uint32 * Array,const uint32 Index,const uint32 Stride,const uint32 ArraySize)
```

AST · строки 201–230

```
203 Объявляет — uint32 ValsPerEntry = 4 / Stride;
204 Объявляет — uint32 BaseIndex = Index / ValsPerEntry;
205 Объявляет — uint32 SubIndex = Index % ValsPerEntry;
207 Вызывает check(BaseIndex < ArraySize)
209 Если (ValsPerEntry == 1)
211   Вызывает check(SubIndex == 0)
212   Возвращает Array[BaseIndex]
214 Иначе
214   Если (ValsPerEntry == 2)
216     Объявляет — const uint16* Array16 = reinterpret_cast<const uint16*>(Array);
217     Объявляет — const uint16 Val16 = Array16[Index];
218     Объявляет — uint16 Val = (Array[BaseIndex] >> (SubIndex * 16)) & 0xFFFF;
219     Вызывает check(Val16 == Val)
220     Возвращает Val
222   Иначе
224     Объявляет — const uint8* Array8 = reinterpret_cast<const uint8*>(Array);
225     Объявляет — const uint8 Val8 = Array8[Index];
226     Объявляет — uint8 Val = (Array[BaseIndex] >> (SubIndex * 8)) & 0xFF;
227     Вызывает check(Val8 == Val)
228     Возвращает Val
```

<a id="sym-220968"></a>

## GetBits

Plugins/Experimental/ChaosFlesh/Source/ChaosFleshEngine/Private/ChaosFlesh/ChaosDeformableGPUBuffers.cpp, строка 234 · function

```
uint32 GetBits(uint32 Value,uint32 NumBits,uint32 Offset)
```

AST · строки 234–238

```
236 Объявляет — uint32 Mask = (1u << NumBits) - 1u;
237 Возвращает (Value >> Offset) & Mask
```

<a id="sym-220969"></a>

## SetBits

Plugins/Experimental/ChaosFlesh/Source/ChaosFleshEngine/Private/ChaosFlesh/ChaosDeformableGPUBuffers.cpp, строка 240 · function

```
void SetBits(uint32 & Value,uint32 Bits,uint32 NumBits,uint32 Offset)
```

AST · строки 240–246

```
242 Объявляет — uint32 Mask = (1u << NumBits) - 1u;
243 Вызывает check(Bits <= Mask)
244 Обновляет Mask операцией <<= с Offset
245 Записывает в Value значение (Value & ~Mask) | (Bits << Offset)
```

<a id="sym-220970"></a>

## FIndexArrayBufferWithSRV::InitRHI

Plugins/Experimental/ChaosFlesh/Source/ChaosFleshEngine/Private/ChaosFlesh/ChaosDeformableGPUBuffers.cpp, строка 248 · function

```
void FIndexArrayBufferWithSRV::InitRHI(FRHICommandListBase & RHICmdList)
```

AST · строки 248–363

```
251 Объявляет — const int32 NumIndices = Array.Num();
252 Объявляет — const int32 ValuesPerSlot = bForce32 ? 1 : bUint8 ? 4 : bUint16 ? 2 : 1;
253 Объявляет — const int32 NumSlots = static_cast<int32>(ceil(static_cast<float>(NumIndices) / ValuesPerSlot));
254 Объявляет — const int32 BufferSize = NumSlots * sizeof(uint32);
258 Объявляет — const int32 DataStride = bForce32 ? sizeof(uint32) : bUint8 ? sizeof(uint8) : bUint16 ? sizeof(uint16) : sizeof(uint32);
263 Если (BufferSize)
266   Объявляет — const FRHIBufferCreateDesc CreateDesc = FRHIBufferCreateDesc::CreateVertex(*BufferName, BufferSize) .AddUsage(EBufferUsageFlags::Static | EBufferUsageFlags::ShaderResource) .DetermineInitialState() .SetInitActionInitializer();
274   Если (!bForce32 && bUint8)
276     Объявляет — TRHIBufferInitializer<uint8> Initializer = RHICmdList.CreateBufferInitializer(CreateDesc);
282     Объявляет — int32 i = 0;
283     Цикл — for (; i < NumIndices; i++)
285       Записывает в Initializer[i] значение static_cast<uint8>(Array[i] + Offset)
288     Цикл — for (; i < NumSlots * 4; i++)
290       Записывает в Initializer[i] значение 0
293     Записывает в VertexBufferRHI значение Initializer.Finalize()
295   Иначе
295     Если (!bForce32 && bUint16)
297       Объявляет — TRHIBufferInitializer<uint16> Initializer = RHICmdList.CreateBufferInitializer(CreateDesc);
303       Объявляет — int32 i = 0;
304       Цикл — for (; i < NumIndices; i++)
306         Записывает в Initializer[i] значение static_cast<uint16>(Array[i] + Offset)
309       Цикл — for (; i < NumSlots * 2; i++)
311         Записывает в Initializer[i] значение 0
314       Записывает в VertexBufferRHI значение Initializer.Finalize()
316     Иначе
318       Объявляет — TRHIBufferInitializer<uint32> Initializer = RHICmdList.CreateBufferInitializer(CreateDesc);
320       Цикл — for (int32 i = 0; i < NumIndices; i++)
322         Записывает в Initializer[i] значение static_cast<uint32>(Array[i] + Offset)
325       Записывает в VertexBufferRHI значение Initializer.Finalize()
329   Ветка препроцессора — #if WITH_EDITOR && 0
330     Если (Local::CVarParam.bTestUnpacking)
332       Объявляет — uint32* Indices32Bit = reinterpret_cast<uint32*>(InitialData.GetDataForWriting());
333       Цикл — for (int32 i = 0; i < NumIndices; i++)
335         Объявляет — int32 UnpackedInt = static_cast<int>(UnpackUInt(Indices32Bit, i, DataStride, NumIndices)) - Offset;
336         Объявляет — int32 Orig = Array[i];
337         Вызывает check(Orig == UnpackedInt)
339       Вызывает UE_LOGF(LogFleshDeformerBuffers, Log, "FIndexArrayBufferWithSRV - TEST_UNPACKING succeeded for %d values, packed into buffer size %d, %d bits per value.", NumIndices, BufferSize, (BufferSize / NumIndices))
345   Вызывает Array.Empty()
347   Объявляет — EPixelFormat Format = PF_R32_UINT;
348   Записывает в ShaderResourceViewRHI значение RHICmdList.CreateShaderResourceView( VertexBufferRHI, FRHIViewDesc::CreateBufferSRV() .SetType(FRHIViewDesc::EBufferType::Typed) .SetFormat(Format))
354   Вызывает UE_LOGF(LogFleshDeformerBuffers, Log, "FIndexArrayBufferWithSRV - '%ls' - Data stride: %d, Buffer size: %d, Input array size: %d", *BufferName, DataStride, BufferSize, NumValues)
358 Иначе
360   Записывает в VertexBufferRHI значение nullptr
361   Записывает в ShaderResourceViewRHI значение nullptr
```

<a id="sym-220971"></a>

## UDeformableGameplayComponent::UDeformableGameplayComponent

Plugins/Experimental/ChaosFlesh/Source/ChaosFleshEngine/Private/ChaosFlesh/ChaosDeformableGameplayComponent.cpp, строка 37 · function

```
UDeformableGameplayComponent::UDeformableGameplayComponent(const FObjectInitializer & ObjectInitializer)
```

AST · строки 37–40

```
38 Инициализирует — : Super(ObjectInitializer)
39 Пустое тело функции.
```

<a id="sym-220972"></a>

## UDeformableGameplayComponent::~UDeformableGameplayComponent

Plugins/Experimental/ChaosFlesh/Source/ChaosFleshEngine/Private/ChaosFlesh/ChaosDeformableGameplayComponent.cpp, строка 43 · function

```
UDeformableGameplayComponent::~UDeformableGameplayComponent()
```

AST · строки 43–45

```
44 Пустое тело функции.
```

<a id="sym-220973"></a>

## UDeformableGameplayComponent::PreSolverUpdate

Plugins/Experimental/ChaosFlesh/Source/ChaosFleshEngine/Private/ChaosFlesh/ChaosDeformableGameplayComponent.cpp, строка 48 · function

```
void UDeformableGameplayComponent::PreSolverUpdate()
```

AST с фрагментами · строки 48–55

```
50 Вызывает PERF_SCOPE(STAT_ChaosDeformable_UDeformableGameplayComponent_PreSolverUpdate)
51 Если (GameplayColllisions.RigBoundRayCasts.bEnableRigBoundRaycasts)
53   Вызывает DetectEnvironmentCollisions(GameplayColllisions.RigBoundRayCasts.MaxNumTests, GameplayColllisions.RigBoundRayCasts.bTestDownOnly, GameplayColllisions.RigBoundRayCasts.TestRange, GameplayColllisions.RigBoundRayCasts.CollisionChannel.GetValue())
```

<a id="sym-220974"></a>

## UDeformableGameplayComponent::DetectEnvironmentCollisions

Plugins/Experimental/ChaosFlesh/Source/ChaosFleshEngine/Private/ChaosFlesh/ChaosDeformableGameplayComponent.cpp, строка 58 · function

```
void UDeformableGameplayComponent::DetectEnvironmentCollisions(const int32 MaxNumTests,const bool bTestDownOnly,const float TestRange,const ECollisionChannel CollisionChannel)
```

AST с фрагментами · строки 58–347

```
60 Вызывает PERF_SCOPE(STAT_ChaosDeformable_UDeformableGameplayComponent_DetectEnvironmentCollisions)
62 Объявляет — auto ToDouble = [](FVector3f V) { return FVector(V[0], V[1], V[2]); };
63 Объявляет — auto ToSingle = [](FVector V) { return FVector3f(static_cast<float>(V[0]), static_cast<float>(V[1]), static_cast<float>(V[2])); };
65 Если (!GetRestCollection() || !GetSimulationCollection() || !GetDynamicCollection())
67   Завершает вызов без значения
71 Объявляет — GeometryCollection::Facades::FConstraintOverrideTargetFacade CnstrOutputs( *GetSimulationCollection()->GetCollection());
73 Вызывает CnstrOutputs.DefineSchema()
74 Вызывает CnstrOutputs.Clear()
77 Объявляет — GeometryCollection::Facades::FConstraintOverrideCandidateFacade CnstrCandidates( *GetRestCollection()->GetFleshCollection());
79 Если (!CnstrCandidates.IsValid())
81   Завершает вызов без значения
83 Если (CnstrCandidates.Num() == 0)
85   Завершает вызов без значения
90 Объявляет — const TManagedArray<FVector3f>* Positions = GetRestCollection()->FindPositions();
91 Если (!Positions)
93   Завершает вызов без значения
97 Объявляет — GeometryCollection::Facades::FVertexBoneWeightsFacade BoneWeightsFacade( *GetRestCollection()->GetFleshCollection());
99 Если (!BoneWeightsFacade.IsValid())
101   Завершает вызов без значения
103 Объявляет — const TManagedArray<TArray<int32>>* BoneIndices = BoneWeightsFacade.FindBoneIndices();
104 Объявляет — const TManagedArray<TArray<float>>* BoneWeights = BoneWeightsFacade.FindBoneWeights();
106 Объявляет — const TManagedArray<FTransform3f>* RestTransforms = nullptr;
107 Если (const UFleshAsset* FleshAsset = GetRestCollection())
109   Если (TSharedPtr<const FFleshCollection> Rest = FleshAsset->GetFleshCollection())
111     Объявляет — GeometryCollection::Facades::FTransformSource TransformSource(*Rest);
112     Если (TransformSource.IsValid())
114       Записывает в RestTransforms значение Rest->FindAttribute<FTransform3f>( FTransformCollection::TransformAttribute, FTransformCollection::TransformGroup)
121 Объявляет — USkeletalMeshComponent* SkeletalMeshComponent = nullptr;
122 Объявляет — TArray<USkeletalMeshComponent*> SkeletalMeshComponents;
123 Вызывает GetOwner()->GetComponents<USkeletalMeshComponent>(SkeletalMeshComponents)
124 Цикл — for (int32 i = 0; i < SkeletalMeshComponents.Num(); i++)
126   Если (SkeletalMeshComponents[i]->GetSkeletalMeshAsset() == GetRestCollection()->SkeletalMesh)
128     Записывает в SkeletalMeshComponent значение SkeletalMeshComponents[i]
129     Выходит из ближайшего цикла или switch — break;
132 Если (!SkeletalMeshComponent)
134   Завершает вызов без значения
138 Объявляет — const TArray<FTransform>& AnimationInComponentSpaceTransforms = SkeletalMeshComponent->GetComponentSpaceTransforms();
139 Объявляет — const TArray<FTransform>& RestInLocalSpaceTransforms = SkeletalMeshComponent->GetSkeletalMeshAsset()->GetSkeleton()->GetReferenceSkeleton().GetRefBonePose();
141 Объявляет — TMap<int32, FVector> WorldBoneLocations;
142 Вызывает WorldBoneLocations.Reserve(16)
144 Операция — struct CandidateData { CandidateData(const int32 IndexIn, const FVector& OriginIn, const FVector& TargetIn) : Index(IndexIn), Origin(OriginIn), Target(TargetIn) {} int32 Index; FVector Origin; FVector Target; }
153 Объявляет — TArray<CandidateData> Candidates;
155 Объявляет — const FTransform& ComponentToWorldXf = GetComponentToWorld();
156 Цикл — for (int32 i = 0; i < CnstrCandidates.Num(); i++)
158   Объявляет — GeometryCollection::Facades::FConstraintOverridesCandidateData Candidate = CnstrCandidates.Get(i);
159   Объявляет — const int32 TetVertexIndex = Candidate.VertexIndex;
160   Объявляет — const int32 OriginBoneIndex = Candidate.BoneIndex;
162   Если (TetVertexIndex < 0 || TetVertexIndex >= Positions->Num())
164     Переходит к следующей итерации — continue;
166   Объявляет — const FVector3f& RestPos = (*Positions)[TetVertexIndex];
169   Объявляет — bool bDidSkinnedPosition = false;
170   Объявляет — FVector SkinnedPos(0.0,0.0,0.0);
171   Если (RestTransforms && RestTransforms->Num() && BoneIndices && TetVertexIndex < BoneIndices->Num() && (*BoneIndices)[TetVertexIndex].Num() && BoneWeights && TetVertexIndex < BoneWeights->Num() && (*BoneWeights)[TetVertexIndex].Num())
176     Объявляет — const TArray<int32>& Bones = (*BoneIndices)[TetVertexIndex];
177     Объявляет — const TArray<float>& Weights = (*BoneWeights)[TetVertexIndex];
178     Вызывает checkSlow(Bones.Num() == Weights.Num())
182     Цикл — for (int32 j = 0; j < Bones.Num(); j++)
184       Если (AnimationInComponentSpaceTransforms.IsValidIndex(Bones[j]) && RestTransforms->Num() > Bones[j])
202         Объявляет — TSharedPtr<const FFleshCollection> Collection = GetRestCollection()->GetFleshCollection();
203         Объявляет — FVector3f LocalPoint = (*RestTransforms)[Bones[j]].InverseTransformPosition(RestPos);
204         Если (const TManagedArray<FTransform3f>* ConstTransformsPtr = Collection->FindAttributeTyped<FTransform3f>(FName("ComponentTransform"), FName("ComponentTransformGroup")))
206           Записывает в LocalPoint значение (*ConstTransformsPtr)[0].InverseTransformPosition(RestPos)
209         Обновляет SkinnedPos операцией += с AnimationInComponentSpaceTransforms[Bones[j]].TransformPosition(FVector(LocalPoint)) * Weights[j]
210         Записывает в bDidSkinnedPosition значение true
214   Если (!bDidSkinnedPosition)
216     Записывает в SkinnedPos значение FVector(RestPos[0], RestPos[1], RestPos[2])
218   Объявляет — FVector WorldSkinnedPos = ComponentToWorldXf.TransformPosition(SkinnedPos);
221   Объявляет — FVector WorldOrigin;
222   Если (FVector* Existing = WorldBoneLocations.Find(OriginBoneIndex))
224     Записывает в WorldOrigin значение *Existing
226   Иначе
228     Если (!AnimationInComponentSpaceTransforms.IsValidIndex(OriginBoneIndex))
230       Переходит к следующей итерации — continue;
232     Объявляет — const FTransform& BoneXf = AnimationInComponentSpaceTransforms[OriginBoneIndex];
233     Записывает в WorldOrigin значение ComponentToWorldXf.TransformPosition(BoneXf.GetLocation())
234     Вызывает WorldBoneLocations.Add(TTuple<int32, FVector>(OriginBoneIndex, WorldOrigin))
237   Ветка препроцессора — #if WITH_EDITOR
238     Если (CVarParams2.IsDebugDrawingEnabled() && CVarParams2.bDoDrawCandidateRaycasts)
240       Вызывает Chaos::FDebugDrawQueue::GetInstance().DrawDebugDirectionalArrow(WorldOrigin, WorldSkinnedPos, 2.0f, FColor::Blue, false, -1.0f, 0, 0.75f)
244   Если (bTestDownOnly)
246     Объявляет — FVector Direction = WorldSkinnedPos - WorldOrigin;
247     Вызывает Direction.Normalize()
248     Если (FVector::DotProduct(Direction, FVector::DownVector) < TestRange)
250       Переходит к следующей итерации — continue;
255   Вызывает Candidates.Add(CandidateData(TetVertexIndex, WorldOrigin, WorldSkinnedPos))
257 Если (!Candidates.Num())
259   Завершает вызов без значения
263 Если (EnvCollisionsPreviousHits.Num() > MaxNumTests)
267   Вызывает EnvCollisionsPreviousHits.Reset()
269 Цикл с условием — while (Candidates.Num() > MaxNumTests)
271   Объявляет — const int32 Index = static_cast<int32>(FGenericPlatformMath::Rand() / RAND_MAX * (Candidates.Num() - 1));
272   Если (!EnvCollisionsPreviousHits.Contains(Index))
274     Вызывает Candidates.RemoveAtSwap(Index)
277 Вызывает EnvCollisionsPreviousHits.Reset()
280 Объявляет — const FString QueryName = FText::Format( LOCTEXT("DetectEnvironmentCollisions", "FleshComponent: '{0}'"), FText::FromString(GetName())).ToString();
284 Объявляет — FCollisionQueryParams TraceParams( FName(*QueryName), false, // false to ignore complex collisions GetOwner());
288 Объявляет — const FTransform WorldToComponentXf(ComponentToWorldXf.ToMatrixWithScale().Inverse());
290 Объявляет — TArray<FHitResult> HitBuffer;
291 Вызывает HitBuffer.SetNum(Candidates.Num())
292 Объявляет — TArray<bool> HitResult;
293 Вызывает HitResult.SetNum(Candidates.Num())
295 Вызывает Chaos::PhysicsParallelForRange(Candidates.Num(), [&](const int32 StartIndex, const int32 StopIndex) { for (int32 Index = StartIndex; Index < StopIndex; ++Index) { const int32 TetVertexIndex = Candidates[Index].Index; const FVector& WorldOrigin = Candidates[Index].Origin; const FVector& WorldSkinnedPos = Candidates[Index].Target; HitResult[Index] = GetWorld()->LineTraceSingleByChannel(HitBuffer[Index], WorldOrigin, WorldSkinnedPos, CollisionChannel, TraceParams); } }, CVarParams2.EnvCollisionsLineTraceBatchSize, Candidates.Num() < CVarParams2.EnvCollisionsLineTraceBatchSize)
309 Цикл — for (int32 i = 0; i < Candidates.Num(); i++)
311   Объявляет — const int32 TetVertexIndex = Candidates[i].Index;
312   Объявляет — const FVector& WorldOrigin = Candidates[i].Origin;
313   Объявляет — const FVector& WorldSkinnedPos = Candidates[i].Target;
314   Если (HitResult[i])
316     Объявляет — FHitResult& Hit = HitBuffer[i];
318     Если (GameplayColllisions.RigBoundRayCasts.EnvironmentCollisionsSkipList.Contains(Hit.Component))
320       Переходит к следующей итерации — continue;
322     Объявляет — GeometryCollection::Facades::FConstraintOverridesTargetData CnstrData;
323     Записывает в CnstrData.VertexIndex значение TetVertexIndex
324     Записывает в CnstrData.PositionTarget значение ToSingle(WorldToComponentXf.TransformPosition(Hit.ImpactPoint))
325     Вызывает CnstrOutputs.Add(CnstrData)
327     Вызывает EnvCollisionsPreviousHits.Add(TetVertexIndex)
329     Ветка препроцессора — #if WITH_EDITOR
330       Если (CVarParams2.IsDebugDrawingEnabled() && CVarParams2.bDoDrawSceneRaycasts)
332         Вызывает Chaos::FDebugDrawQueue::GetInstance().DrawDebugDirectionalArrow(WorldOrigin, WorldSkinnedPos, 2.0f, FColor::Red, false, -1.0f, 0, 0.75f)
333         Вызывает Chaos::FDebugDrawQueue::GetInstance().DrawDebugPoint(Hit.ImpactPoint, FColor::Yellow, false, -1.0f, 0, 5)
337   Иначе
339     Ветка препроцессора — #if WITH_EDITOR
340       Если (CVarParams2.IsDebugDrawingEnabled() && CVarParams2.bDoDrawSceneRaycasts)
342         Вызывает Chaos::FDebugDrawQueue::GetInstance().DrawDebugDirectionalArrow(WorldOrigin, WorldSkinnedPos, 2.0f, FColor::Green, false, -1.0f, 0, 0.5f)
```

<a id="sym-220975"></a>

## UDeformableGameplayComponent::DetectEnvironmentCollisions::__anon85deb9930102

Plugins/Experimental/ChaosFlesh/Source/ChaosFleshEngine/Private/ChaosFlesh/ChaosDeformableGameplayComponent.cpp, строка 62 · function

```
UDeformableGameplayComponent::DetectEnvironmentCollisions::__anon85deb9930102(FVector3f V)
```

Лямбда AST · строки 62–62

```
62 Захват лямбды — []
62 Возвращает FVector(V[0], V[1], V[2])
```

<a id="sym-220976"></a>

## UDeformableGameplayComponent::DetectEnvironmentCollisions::__anon85deb9930202

Plugins/Experimental/ChaosFlesh/Source/ChaosFleshEngine/Private/ChaosFlesh/ChaosDeformableGameplayComponent.cpp, строка 63 · function

```
UDeformableGameplayComponent::DetectEnvironmentCollisions::__anon85deb9930202(FVector V)
```

Лямбда AST · строки 63–63

```
63 Захват лямбды — []
63 Возвращает FVector3f(static_cast<float>(V[0]), static_cast<float>(V[1]), static_cast<float>(V[2]))
```

<a id="sym-220977"></a>

## UDeformableGameplayComponent::DetectEnvironmentCollisions::CandidateData::CandidateData

Plugins/Experimental/ChaosFlesh/Source/ChaosFleshEngine/Private/ChaosFlesh/ChaosDeformableGameplayComponent.cpp, строка 146 · function

```
UDeformableGameplayComponent::DetectEnvironmentCollisions::CandidateData::CandidateData(const int32 IndexIn,const FVector & OriginIn,const FVector & TargetIn)
```

AST · строки 146–148

```
147 Инициализирует — : Index(IndexIn), Origin(OriginIn), Target(TargetIn)
148 Пустое тело функции.
```

<a id="sym-220978"></a>

## UDeformableGameplayComponent::DetectEnvironmentCollisions::__anon85deb9930302

Plugins/Experimental/ChaosFlesh/Source/ChaosFleshEngine/Private/ChaosFlesh/ChaosDeformableGameplayComponent.cpp, строка 296 · function

```
UDeformableGameplayComponent::DetectEnvironmentCollisions::__anon85deb9930302(const int32 StartIndex, const int32 StopIndex)
```

Лямбда AST · строки 296–304

```
295 Захват лямбды — [&]
297 Цикл — for (int32 Index = StartIndex; Index < StopIndex; ++Index)
299   Объявляет — const int32 TetVertexIndex = Candidates[Index].Index;
300   Объявляет — const FVector& WorldOrigin = Candidates[Index].Origin;
301   Объявляет — const FVector& WorldSkinnedPos = Candidates[Index].Target;
302   Записывает в HitResult[Index] значение GetWorld()->LineTraceSingleByChannel(HitBuffer[Index], WorldOrigin, WorldSkinnedPos, CollisionChannel, TraceParams)
```

<a id="sym-220979"></a>

## UDeformablePhysicsComponent::CustomizeDetails

Plugins/Experimental/ChaosFlesh/Source/ChaosFleshEngine/Private/ChaosFlesh/ChaosDeformablePhysicsComponent.cpp, строка 11 · function

```
void UDeformablePhysicsComponent::CustomizeDetails(IDetailLayoutBuilder & DetailBuilder)
```

AST · строки 11–57

```
13 Объявляет — TSharedPtr<IPropertyHandle>bApplyImpulseOnDamageProperty = DetailBuilder.GetProperty(GET_MEMBER_NAME_CHECKED(UFleshComponent, bApplyImpulseOnDamage), UPrimitiveComponent::StaticClass());
14 Вызывает bApplyImpulseOnDamageProperty->MarkHiddenByCustomization()
16 Объявляет — TSharedPtr<IPropertyHandle> bIgnoreRadialImpulseProperty = DetailBuilder.GetProperty(GET_MEMBER_NAME_CHECKED(UFleshComponent, bIgnoreRadialImpulse), UPrimitiveComponent::StaticClass());
17 Вызывает bIgnoreRadialImpulseProperty->MarkHiddenByCustomization()
19 Объявляет — TSharedPtr<IPropertyHandle> bIgnoreRadialForceProperty = DetailBuilder.GetProperty(GET_MEMBER_NAME_CHECKED(UFleshComponent, bIgnoreRadialForce), UPrimitiveComponent::StaticClass());
20 Вызывает bIgnoreRadialForceProperty->MarkHiddenByCustomization()
22 Объявляет — TSharedPtr<IPropertyHandle> bReplicatePhysicsToAutonomousProxyProperty = DetailBuilder.GetProperty(GET_MEMBER_NAME_CHECKED(UFleshComponent, bReplicatePhysicsToAutonomousProxy), UPrimitiveComponent::StaticClass());
23 Вызывает bReplicatePhysicsToAutonomousProxyProperty->MarkHiddenByCustomization()
25 Объявляет — TSharedPtr<IPropertyHandle> ShouldUpdatePhysicsVolumnProperty = DetailBuilder.GetProperty("bShouldUpdatePhysicsVolume", USceneComponent::StaticClass());
26 Вызывает ShouldUpdatePhysicsVolumnProperty->MarkHiddenByCustomization()
37 Объявляет — TSharedPtr<IPropertyHandle> SleepFamilyProperty = DetailBuilder.GetProperty(GET_MEMBER_NAME_CHECKED(UFleshComponent, BodyInstance.SleepFamily), UPrimitiveComponent::StaticClass());
38 Вызывает SleepFamilyProperty->MarkHiddenByCustomization()
40 Объявляет — TSharedPtr<IPropertyHandle> InertiaTensorScaleProperty = DetailBuilder.GetProperty(GET_MEMBER_NAME_CHECKED(UFleshComponent, BodyInstance.InertiaTensorScale), UPrimitiveComponent::StaticClass());
41 Вызывает InertiaTensorScaleProperty->MarkHiddenByCustomization()
43 Объявляет — TSharedPtr<IPropertyHandle> CustomSleepThresholdMultiplierProperty = DetailBuilder.GetProperty(GET_MEMBER_NAME_CHECKED(UFleshComponent, BodyInstance.CustomSleepThresholdMultiplier), UPrimitiveComponent::StaticClass());
44 Вызывает CustomSleepThresholdMultiplierProperty->MarkHiddenByCustomization()
46 Объявляет — TSharedPtr<IPropertyHandle> StabilizationThresholdMultiplierProperty = DetailBuilder.GetProperty(GET_MEMBER_NAME_CHECKED(UFleshComponent, BodyInstance.StabilizationThresholdMultiplier), UPrimitiveComponent::StaticClass());
47 Вызывает StabilizationThresholdMultiplierProperty->MarkHiddenByCustomization()
49 Объявляет — TSharedPtr<IPropertyHandle> GenerateWakeEventsProperty = DetailBuilder.GetProperty(GET_MEMBER_NAME_CHECKED(UFleshComponent, BodyInstance.bGenerateWakeEvents), UPrimitiveComponent::StaticClass());
50 Вызывает GenerateWakeEventsProperty->MarkHiddenByCustomization()
52 Объявляет — TSharedPtr<IPropertyHandle> UpdateMassWhenScaleChangesProperty = DetailBuilder.GetProperty(GET_MEMBER_NAME_CHECKED(UFleshComponent, BodyInstance.bUpdateMassWhenScaleChanges), UPrimitiveComponent::StaticClass());
53 Вызывает UpdateMassWhenScaleChangesProperty->MarkHiddenByCustomization()
55 Объявляет — TSharedPtr<IPropertyHandle> MaxAngularVelocityProperty = DetailBuilder.GetProperty(GET_MEMBER_NAME_CHECKED(UFleshComponent, BodyInstance.MaxAngularVelocity), UPrimitiveComponent::StaticClass());
56 Вызывает MaxAngularVelocityProperty->MarkHiddenByCustomization()
```

<a id="sym-220980"></a>

## UDeformablePhysicsComponent::OnCreatePhysicsState

Plugins/Experimental/ChaosFlesh/Source/ChaosFleshEngine/Private/ChaosFlesh/ChaosDeformablePhysicsComponent.cpp, строка 60 · function

```
void UDeformablePhysicsComponent::OnCreatePhysicsState()
```

AST · строки 60–71

```
62 Вызывает Super::OnCreatePhysicsState()
63 Если (PrimarySolverComponent)
65   Объявляет — FDeformableSolver::FGameThreadAccess GameThreadSolver = PrimarySolverComponent->GameThreadAccess();
66   Если (GameThreadSolver())
68     Вызывает AddProxy(GameThreadSolver)
```

<a id="sym-220981"></a>

## UDeformablePhysicsComponent::OnDestroyPhysicsState

Plugins/Experimental/ChaosFlesh/Source/ChaosFleshEngine/Private/ChaosFlesh/ChaosDeformablePhysicsComponent.cpp, строка 73 · function

```
void UDeformablePhysicsComponent::OnDestroyPhysicsState()
```

AST · строки 73–85

```
75 Вызывает Super::OnDestroyPhysicsState()
76 Если (PrimarySolverComponent)
78   Объявляет — FDeformableSolver::FGameThreadAccess GameThreadSolver = PrimarySolverComponent->GameThreadAccess();
79   Если (GameThreadSolver())
81     Вызывает RemoveProxy(GameThreadSolver)
84 Записывает в PhysicsProxy значение nullptr
```

<a id="sym-220982"></a>

## UDeformablePhysicsComponent::ShouldCreatePhysicsState

Plugins/Experimental/ChaosFlesh/Source/ChaosFleshEngine/Private/ChaosFlesh/ChaosDeformablePhysicsComponent.cpp, строка 87 · function

```
bool UDeformablePhysicsComponent::ShouldCreatePhysicsState() const
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 87–90

```
89 Возвращает true
```

<a id="sym-220983"></a>

## UDeformablePhysicsComponent::HasValidPhysicsState

Plugins/Experimental/ChaosFlesh/Source/ChaosFleshEngine/Private/ChaosFlesh/ChaosDeformablePhysicsComponent.cpp, строка 91 · function

```
bool UDeformablePhysicsComponent::HasValidPhysicsState() const
```

Результат определяет оператор != для левого операнда PhysicsProxy и правого операнда nullptr.

AST · строки 91–94

```
93 Возвращает PhysicsProxy != nullptr
```

<a id="sym-220984"></a>

## UDeformablePhysicsComponent::AddProxy

Plugins/Experimental/ChaosFlesh/Source/ChaosFleshEngine/Private/ChaosFlesh/ChaosDeformablePhysicsComponent.cpp, строка 96 · function

```
void UDeformablePhysicsComponent::AddProxy(Chaos::Softs::FDeformableSolver::FGameThreadAccess & GameThreadSolver)
```

AST · строки 96–104

```
98 Записывает в PhysicsProxy значение NewProxy()
99 Если (PhysicsProxy)
102   Вызывает GameThreadSolver.AddProxy(PhysicsProxy)
```

<a id="sym-220985"></a>

## UDeformablePhysicsComponent::RemoveProxy

Plugins/Experimental/ChaosFlesh/Source/ChaosFleshEngine/Private/ChaosFlesh/ChaosDeformablePhysicsComponent.cpp, строка 106 · function

```
void UDeformablePhysicsComponent::RemoveProxy(Chaos::Softs::FDeformableSolver::FGameThreadAccess & GameThreadSolver)
```

AST · строки 106–113

```
108 Если (PhysicsProxy)
110   Вызывает GameThreadSolver.RemoveProxy(PhysicsProxy)
111   Записывает в PhysicsProxy значение nullptr
```

<a id="sym-220986"></a>

## UDeformablePhysicsComponent::GetDeformableSolver

Plugins/Experimental/ChaosFlesh/Source/ChaosFleshEngine/Private/ChaosFlesh/ChaosDeformablePhysicsComponent.cpp, строка 115 · function

```
UDeformableSolverComponent * UDeformablePhysicsComponent::GetDeformableSolver()
```

Возвращает результат PrimarySolverComponent.Get без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 115–118

```
117 Возвращает PrimarySolverComponent.Get()
```

<a id="sym-220987"></a>

## UDeformablePhysicsComponent::GetDeformableSolver

Plugins/Experimental/ChaosFlesh/Source/ChaosFleshEngine/Private/ChaosFlesh/ChaosDeformablePhysicsComponent.cpp, строка 119 · function

```
const UDeformableSolverComponent * UDeformablePhysicsComponent::GetDeformableSolver() const
```

Возвращает результат PrimarySolverComponent.Get без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 119–122

```
121 Возвращает PrimarySolverComponent.Get()
```

<a id="sym-220988"></a>

## UDeformablePhysicsComponent::UDeformablePhysicsComponent

Plugins/Experimental/ChaosFlesh/Source/ChaosFleshEngine/Private/ChaosFlesh/ChaosDeformablePhysicsComponent.cpp, строка 124 · function

```
UDeformablePhysicsComponent::UDeformablePhysicsComponent(const FObjectInitializer & ObjectInitializer)
```

AST · строки 124–127

```
125 Инициализирует — : Super(ObjectInitializer)
126 Пустое тело функции.
```

<a id="sym-220989"></a>

## UDeformablePhysicsComponent::DisableSimulation

Plugins/Experimental/ChaosFlesh/Source/ChaosFleshEngine/Private/ChaosFlesh/ChaosDeformablePhysicsComponent.cpp, строка 129 · function

```
void UDeformablePhysicsComponent::DisableSimulation()
```

AST · строки 129–140

```
131 Если (PrimarySolverComponent)
133   Если (!PrimarySolverComponent->ConnectedObjects.DeformableComponents.Contains(this))
135     Вызывает PrimarySolverComponent->ConnectedObjects.DeformableComponents.Remove(this)
137   Вызывает PrimarySolverComponent->RemoveDeformableProxy(this)
139 Записывает в PrimarySolverComponent значение nullptr
```

<a id="sym-220990"></a>

## UDeformablePhysicsComponent::EnableSimulation

Plugins/Experimental/ChaosFlesh/Source/ChaosFleshEngine/Private/ChaosFlesh/ChaosDeformablePhysicsComponent.cpp, строка 142 · function

```
void UDeformablePhysicsComponent::EnableSimulation(UDeformableSolverComponent * DeformableSolverComponent)
```

AST · строки 142–153

```
144 Если (DeformableSolverComponent)
146   Записывает в PrimarySolverComponent значение DeformableSolverComponent
147   Если (!DeformableSolverComponent->ConnectedObjects.DeformableComponents.Contains(this))
149     Вызывает DeformableSolverComponent->ConnectedObjects.DeformableComponents.Add(this)
151   Вызывает DeformableSolverComponent->AddDeformableProxy(this)
```

<a id="sym-220991"></a>

## UDeformablePhysicsComponent::EnableSimulationFromActor

Plugins/Experimental/ChaosFlesh/Source/ChaosFleshEngine/Private/ChaosFlesh/ChaosDeformablePhysicsComponent.cpp, строка 156 · function

```
void UDeformablePhysicsComponent::EnableSimulationFromActor(ADeformableSolverActor * DeformableSolverActor)
```

AST · строки 156–167

```
158 Если (DeformableSolverActor && DeformableSolverActor->GetDeformableSolverComponent())
160   Записывает в PrimarySolverComponent значение DeformableSolverActor->GetDeformableSolverComponent()
161   Если (!DeformableSolverActor->GetDeformableSolverComponent()->ConnectedObjects.DeformableComponents.Contains(this))
163     Вызывает DeformableSolverActor->GetDeformableSolverComponent()->ConnectedObjects.DeformableComponents.Add(this)
165   Вызывает DeformableSolverActor->GetDeformableSolverComponent()->AddDeformableProxy(this)
```

<a id="sym-220992"></a>

## DEFINE_LOG_CATEGORY_STATIC

Plugins/Experimental/ChaosFlesh/Source/ChaosFleshEngine/Private/ChaosFlesh/ChaosDeformableSolverActor.cpp, строка 9 · prototype

```
DEFINE_LOG_CATEGORY_STATIC(LogChaosDeformableSolverActor,Log,All)
```

[Одноимённые определения макроса](macros.md#macro-424)

<a id="sym-220993"></a>

## ADeformableSolverActor::ADeformableSolverActor

Plugins/Experimental/ChaosFlesh/Source/ChaosFleshEngine/Private/ChaosFlesh/ChaosDeformableSolverActor.cpp, строка 11 · function

```
ADeformableSolverActor::ADeformableSolverActor(const FObjectInitializer & ObjectInitializer)
```

AST · строки 11–19

```
12 Инициализирует — : Super(ObjectInitializer)
15 Записывает в SolverComponent значение CreateDefaultSubobject<UDeformableSolverComponent>(TEXT("DeformableSolverComponent0"))
16 Записывает в RootComponent значение SolverComponent
17 Записывает в RootComponent->Mobility значение EComponentMobility::Static
18 Вызывает CreateBillboardIcon(ObjectInitializer)
```

<a id="sym-220994"></a>

## ADeformableSolverActor::CustomizeDetails

Plugins/Experimental/ChaosFlesh/Source/ChaosFleshEngine/Private/ChaosFlesh/ChaosDeformableSolverActor.cpp, строка 22 · function

```
void ADeformableSolverActor::CustomizeDetails(IDetailLayoutBuilder & DetailBuilder)
```

AST · строки 22–29

```
24 Объявляет — TSharedPtr<IPropertyHandle> bAsyncPhysicsTickEnabledProperty = DetailBuilder.GetProperty(GET_MEMBER_NAME_CHECKED(ADeformableSolverActor, bAsyncPhysicsTickEnabled), AActor::StaticClass());
25 Вызывает bAsyncPhysicsTickEnabledProperty->MarkHiddenByCustomization()
27 Объявляет — TSharedPtr<IPropertyHandle> ShouldUpdatePhysicsVolumnProperty = DetailBuilder.GetProperty("bShouldUpdatePhysicsVolume", USceneComponent::StaticClass());
28 Вызывает ShouldUpdatePhysicsVolumnProperty->MarkHiddenByCustomization()
```

<a id="sym-220995"></a>

## ADeformableSolverActor::CreateBillboardIcon

Plugins/Experimental/ChaosFlesh/Source/ChaosFleshEngine/Private/ChaosFlesh/ChaosDeformableSolverActor.cpp, строка 33 · function

```
void ADeformableSolverActor::CreateBillboardIcon(const FObjectInitializer & ObjectInitializer)
```

AST · строки 33–73

```
39 Операция — struct FConstructorStatics { // A helper class object we use to find target UTexture2D object in resource package ConstructorHelpers::FObjectFinderOptional<UTexture2D> SolverTextureObject; // Icon sprite category name FName ID_Solver; // Icon sprite display name FText NAME_Solver; FConstructorStatics() // Use helper class object to find the texture // "/Engine/EditorResources/S_Solver" is resource path : SolverTextureObject(TEXT("/Engine/EditorResources/S_Solver.S_Solver")) , ID_Solver(TEXT("Solver")) , NAME_Solver(NSLOCTEXT("SpriteCategory", "Solver", "Solver")) { } }
59 Объявляет — static FConstructorStatics ConstructorStatics;
62 Ветка препроцессора — #if WITH_EDITORONLY_DATA
63   Записывает в SpriteComponent значение ObjectInitializer.CreateEditorOnlyDefaultSubobject<UBillboardComponent>(this, TEXT("Sprite"))
64   Если (SpriteComponent)
66     Записывает в SpriteComponent->Sprite значение ConstructorStatics.SolverTextureObject.Get()
67     Записывает в SpriteComponent->SpriteInfo.Category значение ConstructorStatics.ID_Solver
68     Записывает в SpriteComponent->SpriteInfo.DisplayName значение ConstructorStatics.NAME_Solver
69     Вызывает SpriteComponent->AttachToComponent(RootComponent, FAttachmentTransformRules::KeepRelativeTransform)
70     Записывает в SpriteComponent->Mobility значение EComponentMobility::Static
```

<a id="sym-220996"></a>

## ADeformableSolverActor::CreateBillboardIcon::FConstructorStatics::FConstructorStatics

Plugins/Experimental/ChaosFlesh/Source/ChaosFleshEngine/Private/ChaosFlesh/ChaosDeformableSolverActor.cpp, строка 50 · function

```
ADeformableSolverActor::CreateBillboardIcon::FConstructorStatics::FConstructorStatics()
```

AST · строки 50–57

```
53 Инициализирует — : SolverTextureObject(TEXT("/Engine/EditorResources/S_Solver.S_Solver")) , ID_Solver(TEXT("Solver")) , NAME_Solver(NSLOCTEXT("SpriteCategory", "Solver", "Solver"))
56 Пустое тело функции.
```

<a id="sym-220997"></a>

## DEFINE_LOG_CATEGORY_STATIC

Plugins/Experimental/ChaosFlesh/Source/ChaosFleshEngine/Private/ChaosFlesh/ChaosDeformableSolverComponent.cpp, строка 11 · prototype

```
DEFINE_LOG_CATEGORY_STATIC(LogDeformableSolverComponentInternal,Log,All)
```

[Одноимённые определения макроса](macros.md#macro-424)

<a id="sym-220998"></a>

## UDeformableSolverComponent::UDeformableSolverComponent

Plugins/Experimental/ChaosFlesh/Source/ChaosFleshEngine/Private/ChaosFlesh/ChaosDeformableSolverComponent.cpp, строка 30 · function

```
UDeformableSolverComponent::UDeformableSolverComponent(const FObjectInitializer & ObjectInitializer)
```

AST · строки 30–38

```
31 Инициализирует — : Super(ObjectInitializer) , FleshSolverProxy()
34 Записывает в PrimaryComponentTick.bCanEverTick значение true
35 Записывает в bTickInEditor значение false
37 Вызывает UpdateTickGroup()
```

<a id="sym-220999"></a>

## UDeformableSolverComponent::~UDeformableSolverComponent

Plugins/Experimental/ChaosFlesh/Source/ChaosFleshEngine/Private/ChaosFlesh/ChaosDeformableSolverComponent.cpp, строка 40 · function

```
UDeformableSolverComponent::~UDeformableSolverComponent()
```

AST · строки 40–42

```
41 Пустое тело функции.
```

<a id="sym-221000"></a>

## UDeformableSolverComponent::CustomizeDetails

Plugins/Experimental/ChaosFlesh/Source/ChaosFleshEngine/Private/ChaosFlesh/ChaosDeformableSolverComponent.cpp, строка 45 · function

```
void UDeformableSolverComponent::CustomizeDetails(IDetailLayoutBuilder & DetailBuilder)
```

AST · строки 45–49

```
47 Объявляет — TSharedPtr<IPropertyHandle> ShouldUpdatePhysicsVolumnProperty = DetailBuilder.GetProperty("bShouldUpdatePhysicsVolume", USceneComponent::StaticClass());
48 Вызывает ShouldUpdatePhysicsVolumnProperty->MarkHiddenByCustomization()
```

