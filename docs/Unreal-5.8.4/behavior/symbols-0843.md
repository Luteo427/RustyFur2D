# Записи 842001–843000

[По модулям](README.md) · [Предыдущий том](symbols-0842.md) · [Следующий том](symbols-0844.md)

<a id="sym-842001"></a>

## UAvaPatternModifierLineTool::GetCenterAlignmentAxis

Plugins/VirtualProduction/Avalanche/Source/AvalancheModifiers/Private/Tools/AvaPatternModifierLineTool.cpp, строка 156 · function

```
FVector UAvaPatternModifierLineTool::GetCenterAlignmentAxis() const
```

AST · строки 156–175

```
158 Объявляет — FVector CenterAxis = FVector::ZeroVector;
159 Если (LineAlignment == EAvaPatternModifierLineAlignment::Center)
161   Если (LineAxis == EAvaPatternModifierAxis::X)
163     Записывает в CenterAxis.X значение 1
165   Иначе
165     Если (LineAxis == EAvaPatternModifierAxis::Y)
167       Записывает в CenterAxis.Y значение 1
169     Иначе
169       Если (LineAxis == EAvaPatternModifierAxis::Z)
171         Записывает в CenterAxis.Z значение 1
174 Возвращает CenterAxis
```

<a id="sym-842002"></a>

## UAvaPatternModifierLineTool::GetToolName

Plugins/VirtualProduction/Avalanche/Source/AvalancheModifiers/Private/Tools/AvaPatternModifierLineTool.cpp, строка 177 · function

```
FName UAvaPatternModifierLineTool::GetToolName() const
```

Возвращает результат TEXT с аргументами "Line". Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 177–180

```
179 Возвращает TEXT("Line")
```

<a id="sym-842003"></a>

## UAvaPatternModifierTool::OnToolPropertiesChanged

Plugins/VirtualProduction/Avalanche/Source/AvalancheModifiers/Private/Tools/AvaPatternModifierTool.cpp, строка 7 · function

```
void UAvaPatternModifierTool::OnToolPropertiesChanged() const
```

AST · строки 7–16

```
9 Если (UAvaPatternModifier* PatternModifier = GetTypedOuter<UAvaPatternModifier>())
11   Если (PatternModifier->GetActiveToolClass() == GetClass())
13     Вызывает PatternModifier->MarkModifierDirty()
```

<a id="sym-842004"></a>

## UAvaPatternModifierTool::GetTransformInstances

Plugins/VirtualProduction/Avalanche/Source/AvalancheModifiers/Private/Tools/AvaPatternModifierTool.h, строка 14 · prototype

```
TArray<FTransform> UAvaPatternModifierTool::GetTransformInstances(const FBox & InOriginalBounds) const
```

Явное объявление · строки 14–14

```
Объявление использует PURE_VIRTUAL. При CHECK_PUREVIRTUALS макрос разворачивается в = 0. В другой конфигурации базовое тело вызывает LowLevelFatalError и содержит переданные дополнительные выражения. Определения — Source/Runtime/Core/Public/Misc/CoreMiscDefines.h:99–103.
```

<a id="sym-842005"></a>

## UAvaPatternModifierTool::GetCenterAlignmentAxis

Plugins/VirtualProduction/Avalanche/Source/AvalancheModifiers/Private/Tools/AvaPatternModifierTool.h, строка 15 · prototype

```
FVector UAvaPatternModifierTool::GetCenterAlignmentAxis() const
```

Явное объявление · строки 15–15

```
Объявление использует PURE_VIRTUAL. При CHECK_PUREVIRTUALS макрос разворачивается в = 0. В другой конфигурации базовое тело вызывает LowLevelFatalError и содержит переданные дополнительные выражения. Определения — Source/Runtime/Core/Public/Misc/CoreMiscDefines.h:99–103.
```

<a id="sym-842006"></a>

## UAvaPatternModifierTool::GetToolName

Plugins/VirtualProduction/Avalanche/Source/AvalancheModifiers/Private/Tools/AvaPatternModifierTool.h, строка 16 · prototype

```
FName UAvaPatternModifierTool::GetToolName() const
```

Явное объявление · строки 16–16

```
Объявление использует PURE_VIRTUAL. При CHECK_PUREVIRTUALS макрос разворачивается в = 0. В другой конфигурации базовое тело вызывает LowLevelFatalError и содержит переданные дополнительные выражения. Определения — Source/Runtime/Core/Public/Misc/CoreMiscDefines.h:99–103.
```

<a id="sym-842007"></a>

## UAvaPatternModifierTool::OnToolPropertiesChanged

Plugins/VirtualProduction/Avalanche/Source/AvalancheModifiers/Private/Tools/AvaPatternModifierTool.h, строка 19 · prototype

```
void UAvaPatternModifierTool::OnToolPropertiesChanged() const
```

[Разбор связанной реализации](symbols-0843.md#sym-842003)

<a id="sym-842008"></a>

## UAvaTaperTool::Setup

Plugins/VirtualProduction/Avalanche/Source/AvalancheModifiers/Private/Tools/AvaTaperTool.cpp, строка 12 · function

```
bool UAvaTaperTool::Setup(FDynamicMesh3 * InMesh,const FAvaTaperSettings & InTaperSettings)
```

AST · строки 12–31

```
14 Записывает в OriginalMesh значение MakeShared<FDynamicMesh3, ESPMode::ThreadSafe>(*InMesh)
16 Если (OriginalMesh)
18   Если (OriginalMesh->GetBounds().Width() < KINDA_SMALL_NUMBER)
20     Возвращает false
23   Записывает в Settings значение InTaperSettings
25   Вызывает InitializeLattice(ControlPoints)
27   Возвращает true
30 Возвращает false
```

<a id="sym-842009"></a>

## UAvaTaperTool::SetTaperAmount

Plugins/VirtualProduction/Avalanche/Source/AvalancheModifiers/Private/Tools/AvaTaperTool.cpp, строка 33 · function

```
void UAvaTaperTool::SetTaperAmount(float InAmount)
```

AST · строки 33–36

```
35 Записывает в Settings.Amount значение FMath::Clamp(InAmount, 0.0, 1.0)
```

<a id="sym-842010"></a>

## UAvaTaperTool::SetInterpolationType

Plugins/VirtualProduction/Avalanche/Source/AvalancheModifiers/Private/Tools/AvaTaperTool.cpp, строка 38 · function

```
void UAvaTaperTool::SetInterpolationType(EAvaTaperInterpolationType InInterpolationType)
```

Выполняет присваивание Settings.InterpolationType из InInterpolationType. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 38–41

```
40 Записывает в Settings.InterpolationType значение InInterpolationType
```

<a id="sym-842011"></a>

## UAvaTaperTool::SetVerticalResolution

Plugins/VirtualProduction/Avalanche/Source/AvalancheModifiers/Private/Tools/AvaTaperTool.cpp, строка 43 · function

```
void UAvaTaperTool::SetVerticalResolution(int32 InResolution)
```

AST · строки 43–46

```
45 Записывает в Settings.ZAxisResolution значение FMath::Max(2, InResolution)
```

<a id="sym-842012"></a>

## UAvaTaperTool::SetDeformNormals

Plugins/VirtualProduction/Avalanche/Source/AvalancheModifiers/Private/Tools/AvaTaperTool.cpp, строка 48 · function

```
void UAvaTaperTool::SetDeformNormals(bool bInDeformNormals)
```

Выполняет присваивание Settings.bDeformNormals из bInDeformNormals. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 48–51

```
50 Записывает в Settings.bDeformNormals значение bInDeformNormals
```

<a id="sym-842013"></a>

## UAvaTaperTool::SetTaperOffset

Plugins/VirtualProduction/Avalanche/Source/AvalancheModifiers/Private/Tools/AvaTaperTool.cpp, строка 53 · function

```
void UAvaTaperTool::SetTaperOffset(const FVector2D & InTaperOffset)
```

Выполняет присваивание Settings.Offset из InTaperOffset. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 53–56

```
55 Записывает в Settings.Offset значение InTaperOffset
```

<a id="sym-842014"></a>

## UAvaTaperTool::GetLatticeResolution

Plugins/VirtualProduction/Avalanche/Source/AvalancheModifiers/Private/Tools/AvaTaperTool.cpp, строка 58 · function

```
FVector3i UAvaTaperTool::GetLatticeResolution() const
```

AST · строки 58–62

```
60 Объявляет — const int32 Res = FMath::Max(2, Settings.ZAxisResolution);
61 Возвращает FVector3i{Res, Res, Res}
```

<a id="sym-842015"></a>

## UAvaTaperTool::GetInterpolatedModifier

Plugins/VirtualProduction/Avalanche/Source/AvalancheModifiers/Private/Tools/AvaTaperTool.cpp, строка 64 · function

```
double UAvaTaperTool::GetInterpolatedModifier(double InModifier) const
```

AST · строки 64–95

```
66 Объявляет — double InterpolatedModifier;
67 Выбор ветви — switch (Settings.InterpolationType)
69   Ветка EAvaTaperInterpolationType::Linear
70     Записывает в InterpolatedModifier значение InModifier
71     Выходит из ближайшего цикла или switch — break;
73   Ветка EAvaTaperInterpolationType::Quadratic
74     Записывает в InterpolatedModifier значение FMath::Pow(InModifier,2.0)
75     Выходит из ближайшего цикла или switch — break;
77   Ветка EAvaTaperInterpolationType::Cubic
78     Записывает в InterpolatedModifier значение FMath::Pow(InModifier, 3.0)
79     Выходит из ближайшего цикла или switch — break;
81   Ветка EAvaTaperInterpolationType::QuadraticInverse
82     Записывает в InterpolatedModifier значение 1.0 - FMath::Pow(InModifier - 1.0,2.0)
83     Выходит из ближайшего цикла или switch — break;
85   Ветка EAvaTaperInterpolationType::CubicInverse
86     Записывает в InterpolatedModifier значение 1.0 + FMath::Pow(InModifier - 1.0,3.0)
87     Выходит из ближайшего цикла или switch — break;
89   Ветка default
90     Записывает в InterpolatedModifier значение InModifier
91     Выходит из ближайшего цикла или switch — break;
94 Возвращает InterpolatedModifier
```

<a id="sym-842016"></a>

## UAvaTaperTool::Compute

Plugins/VirtualProduction/Avalanche/Source/AvalancheModifiers/Private/Tools/AvaTaperTool.cpp, строка 97 · function

```
TUniquePtr<FDynamicMesh3> UAvaTaperTool::Compute()
```

AST · строки 97–145

```
99 Если (OriginalMesh)
101   Если (OriginalMesh->GetBounds().Width() < KINDA_SMALL_NUMBER)
103     Возвращает nullptr
107   Объявляет — const FVector TaperCenterPoint = OriginalMesh->GetBounds().Center() + FVector(Settings.Offset, 0);
109   Объявляет — TArray<FVector3d> CurrOpControlPoints = ControlPoints;
112   Объявляет — const double MinExtent = FMath::GetMappedRangeValueClamped(TVector2(1.0, 0.0), TVector2(MinValue, MaxValue), Settings.Extent.X);
113   Объявляет — const double MaxExtent = FMath::GetMappedRangeValueClamped(TVector2(0.0, 1.0), TVector2(MinValue, MaxValue), Settings.Extent.Y);
115   Объявляет — const TVector2 ExtentRange(FMath::Max(MinValue, MinExtent), FMath::Min(MaxValue,MaxExtent));
116   Объявляет — const TVector2 AmountRange(0.0, 1.0);
118   Перебор — for (FVector& CurrControlPoint : CurrOpControlPoints)
120     Объявляет — const FVector ProjectPoint(TaperCenterPoint.X, TaperCenterPoint.Y, CurrControlPoint.Z);
121     Объявляет — double Modifier = FMath::GetMappedRangeValueClamped(ExtentRange, AmountRange, CurrControlPoint.Z);
123     Записывает в Modifier значение GetInterpolatedModifier(Modifier)
125     Объявляет — FVector ProjectionVec = ProjectPoint - CurrControlPoint;
126     Обновляет ProjectionVec.X операцией *= с (Settings.Amount) * Modifier
127     Обновляет ProjectionVec.Y операцией *= с (Settings.Amount) * Modifier
129     Обновляет CurrControlPoint операцией += с ProjectionVec
132   Объявляет — const TUniquePtr<FLatticeDeformerOp> LatticeDeformOp = MakeUnique<FLatticeDeformerOp>( OriginalMesh, Lattice, CurrOpControlPoints, ELatticeInterpolation::Linear, Settings.bDeformNormals);
139   Вызывает LatticeDeformOp->CalculateResult(nullptr)
141   Возвращает LatticeDeformOp->ExtractResult()
144 Возвращает nullptr
```

<a id="sym-842017"></a>

## UAvaTaperTool::ApplyTaper

Plugins/VirtualProduction/Avalanche/Source/AvalancheModifiers/Private/Tools/AvaTaperTool.cpp, строка 147 · function

```
bool UAvaTaperTool::ApplyTaper(TUniquePtr<FDynamicMesh3> & OutMesh)
```

AST · строки 147–159

```
149 Записывает в OutMesh значение Compute()
151 Если (OutMesh)
153   Возвращает true
155 Иначе
157   Возвращает false
```

<a id="sym-842018"></a>

## UAvaTaperTool::InitializeLattice

Plugins/VirtualProduction/Avalanche/Source/AvalancheModifiers/Private/Tools/AvaTaperTool.cpp, строка 161 · function

```
void UAvaTaperTool::InitializeLattice(TArray<FVector3d> & OutLatticePoints)
```

AST · строки 161–169

```
163 Если (OriginalMesh && OriginalMesh.IsValid())
165   Записывает в Lattice значение MakeShared<FFFDLattice, ESPMode::ThreadSafe>(GetLatticeResolution(), *OriginalMesh, 0.01)
166   Вызывает Lattice->GenerateInitialLatticePositions(OutLatticePoints)
167   Вызывает UpdateMinMaxZ()
```

<a id="sym-842019"></a>

## UAvaTaperTool::UpdateMinMaxZ

Plugins/VirtualProduction/Avalanche/Source/AvalancheModifiers/Private/Tools/AvaTaperTool.cpp, строка 171 · function

```
void UAvaTaperTool::UpdateMinMaxZ()
```

AST · строки 171–191

```
173 Объявляет — double ZMin = BIG_NUMBER;
174 Объявляет — double ZMax = -BIG_NUMBER;
176 Перебор — for (const FVector3d& Point : ControlPoints)
178   Если (ZMin > Point.Z)
180     Записывает в ZMin значение Point.Z
183   Если (ZMax < Point.Z)
185     Записывает в ZMax значение Point.Z
189 Записывает в MinValue значение ZMin
190 Записывает в MaxValue значение ZMax
```

<a id="sym-842020"></a>

## UAvaTaperTool::Setup

Plugins/VirtualProduction/Avalanche/Source/AvalancheModifiers/Private/Tools/AvaTaperTool.h, строка 67 · prototype

```
bool UAvaTaperTool::Setup(UE::Geometry::FDynamicMesh3 * InMesh,const FAvaTaperSettings & InTaperSettings)
```

Комментарий исходника

```
Setup the Taper deformation tool
@param InMesh the dynamic mesh to be tapered
@param InTaperSettings
```

<a id="sym-842021"></a>

## UAvaTaperTool::SetTaperAmount

Plugins/VirtualProduction/Avalanche/Source/AvalancheModifiers/Private/Tools/AvaTaperTool.h, строка 70 · prototype

```
void UAvaTaperTool::SetTaperAmount(float InAmount)
```

[Разбор связанной реализации](symbols-0843.md#sym-842009)

Комментарий исходника

```
sets the amount of taper to apply [0;1] as min-max range. Values out of this range will be clamped.
```

<a id="sym-842022"></a>

## UAvaTaperTool::SetInterpolationType

Plugins/VirtualProduction/Avalanche/Source/AvalancheModifiers/Private/Tools/AvaTaperTool.h, строка 73 · prototype

```
void UAvaTaperTool::SetInterpolationType(EAvaTaperInterpolationType InInterpolationType)
```

[Разбор связанной реализации](symbols-0843.md#sym-842010)

Комментарий исходника

```
sets the type of interpolation used by the taper modifier
```

<a id="sym-842023"></a>

## UAvaTaperTool::SetVerticalResolution

Plugins/VirtualProduction/Avalanche/Source/AvalancheModifiers/Private/Tools/AvaTaperTool.h, строка 76 · prototype

```
void UAvaTaperTool::SetVerticalResolution(int32 InResolution)
```

[Разбор связанной реализации](symbols-0843.md#sym-842011)

Комментарий исходника

```
sets vertical resolution that directly affects the number of control points used by the taper modifier. Should match the tessellation/resolution of the mesh
```

<a id="sym-842024"></a>

## UAvaTaperTool::SetDeformNormals

Plugins/VirtualProduction/Avalanche/Source/AvalancheModifiers/Private/Tools/AvaTaperTool.h, строка 79 · prototype

```
void UAvaTaperTool::SetDeformNormals(bool bInDeformNormals)
```

[Разбор связанной реализации](symbols-0843.md#sym-842012)

Комментарий исходника

```
if true, applies normal deformation
```

<a id="sym-842025"></a>

## UAvaTaperTool::SetTaperOffset

Plugins/VirtualProduction/Avalanche/Source/AvalancheModifiers/Private/Tools/AvaTaperTool.h, строка 81 · prototype

```
void UAvaTaperTool::SetTaperOffset(const FVector2D & InTaperOffset)
```

[Разбор связанной реализации](symbols-0843.md#sym-842013)

<a id="sym-842026"></a>

## UAvaTaperTool::ApplyTaper

Plugins/VirtualProduction/Avalanche/Source/AvalancheModifiers/Private/Tools/AvaTaperTool.h, строка 88 · prototype

```
bool UAvaTaperTool::ApplyTaper(TUniquePtr<UE::Geometry::FDynamicMesh3> & OutMesh)
```

Комментарий исходника

```
Applies the taper modifier to the mesh specified at Setup time, and stores the result in the specified dynamic mesh
@param OutMesh the dynamic mesh where the taper result will be stored
@return if taper was applied successfully
```

<a id="sym-842027"></a>

## UAvaTaperTool::UpdateMinMaxZ

Plugins/VirtualProduction/Avalanche/Source/AvalancheModifiers/Private/Tools/AvaTaperTool.h, строка 110 · prototype

```
void UAvaTaperTool::UpdateMinMaxZ()
```

[Разбор связанной реализации](symbols-0843.md#sym-842019)

Комментарий исходника

```
Refreshes min and max Z values based on current control points Z position
```

<a id="sym-842028"></a>

## UAvaTaperTool::GetInterpolatedModifier

Plugins/VirtualProduction/Avalanche/Source/AvalancheModifiers/Private/Tools/AvaTaperTool.h, строка 117 · prototype

```
double UAvaTaperTool::GetInterpolatedModifier(double InModifier) const
```

[Разбор связанной реализации](symbols-0843.md#sym-842015)

Комментарий исходника

```
Applies the current interpolation type to the specified Modifier value
@param InModifier the value to be interpolated
@return the interpolated value
```

<a id="sym-842029"></a>

## UAvaTaperTool::InitializeLattice

Plugins/VirtualProduction/Avalanche/Source/AvalancheModifiers/Private/Tools/AvaTaperTool.h, строка 120 · prototype

```
void UAvaTaperTool::InitializeLattice(TArray<FVector3d> & OutLatticePoints)
```

[Разбор связанной реализации](symbols-0843.md#sym-842018)

Комментарий исходника

```
Create and store an FFFDLattice. Pass out the lattice's positions
```

<a id="sym-842030"></a>

## UAvaTaperTool::GetLatticeResolution

Plugins/VirtualProduction/Avalanche/Source/AvalancheModifiers/Private/Tools/AvaTaperTool.h, строка 123 · prototype

```
UE::Geometry::FVector3i UAvaTaperTool::GetLatticeResolution() const
```

[Разбор связанной реализации](symbols-0843.md#sym-842014)

Комментарий исходника

```
Returns this Lattice resolution as a vector. Used internally.
```

<a id="sym-842031"></a>

## UAvaTaperTool::Compute

Plugins/VirtualProduction/Avalanche/Source/AvalancheModifiers/Private/Tools/AvaTaperTool.h, строка 129 · prototype

```
TUniquePtr<UE::Geometry::FDynamicMesh3> UAvaTaperTool::Compute()
```

Комментарий исходника

```
Internal function to compute the taper. Requires the TaperLatticeTool to be Setup.
@return The tapered mesh (nullptr when failing)
```

<a id="sym-842032"></a>

## DECLARE_LOG_CATEGORY_EXTERN

Plugins/VirtualProduction/Avalanche/Source/AvalancheModifiers/Public/AvaModifiersLog.h, строка 7 · prototype

```
DECLARE_LOG_CATEGORY_EXTERN(LogAvaModifier,Log,All)
```

[Одноимённые определения макроса](macros.md#macro-328)

<a id="sym-842033"></a>

## FAvaModifiersParametricMaterial::FAvaModifiersParametricMaterial

Plugins/VirtualProduction/Avalanche/Source/AvalancheModifiers/Public/AvaModifiersParametricMaterial.h, строка 19 · prototype

```
FAvaModifiersParametricMaterial::FAvaModifiersParametricMaterial()
```

[Разбор связанной реализации](symbols-0842.md#sym-841403)

<a id="sym-842034"></a>

## FAvaModifiersParametricMaterial::GetDefaultMaterial

Plugins/VirtualProduction/Avalanche/Source/AvalancheModifiers/Public/AvaModifiersParametricMaterial.h, строка 21 · prototype

```
UMaterial * FAvaModifiersParametricMaterial::GetDefaultMaterial() const
```

[Разбор связанной реализации](symbols-0842.md#sym-841404)

<a id="sym-842035"></a>

## FAvaModifiersParametricMaterial::GetMaterial

Plugins/VirtualProduction/Avalanche/Source/AvalancheModifiers/Public/AvaModifiersParametricMaterial.h, строка 23 · prototype

```
UMaterialInstanceDynamic * FAvaModifiersParametricMaterial::GetMaterial() const
```

[Разбор связанной реализации](symbols-0842.md#sym-841405)

<a id="sym-842036"></a>

## FAvaModifiersParametricMaterial::ApplyChanges

Plugins/VirtualProduction/Avalanche/Source/AvalancheModifiers/Public/AvaModifiersParametricMaterial.h, строка 25 · prototype

```
void FAvaModifiersParametricMaterial::ApplyChanges(UObject * Outer=nullptr)
```

[Разбор связанной реализации](symbols-0842.md#sym-841406)

<a id="sym-842037"></a>

## FAvaModifiersParametricMaterial::ApplyParams

Plugins/VirtualProduction/Avalanche/Source/AvalancheModifiers/Public/AvaModifiersParametricMaterial.h, строка 31 · prototype

```
void FAvaModifiersParametricMaterial::ApplyParams() const
```

[Разбор связанной реализации](symbols-0842.md#sym-841407)

<a id="sym-842038"></a>

## FAvaModifiersParametricMaterial::CreateAndApply

Plugins/VirtualProduction/Avalanche/Source/AvalancheModifiers/Public/AvaModifiersParametricMaterial.h, строка 32 · prototype

```
void FAvaModifiersParametricMaterial::CreateAndApply(UObject * Outer=nullptr)
```

[Разбор связанной реализации](symbols-0842.md#sym-841408)

<a id="sym-842039"></a>

## FAvaModifiersParametricMaterial::EnsureCurrentMaterial

Plugins/VirtualProduction/Avalanche/Source/AvalancheModifiers/Public/AvaModifiersParametricMaterial.h, строка 33 · prototype

```
void FAvaModifiersParametricMaterial::EnsureCurrentMaterial(UObject * Outer=nullptr)
```

[Разбор связанной реализации](symbols-0842.md#sym-841409)

<a id="sym-842040"></a>

## FAvaModifiersParametricMaterial::LoadResource

Plugins/VirtualProduction/Avalanche/Source/AvalancheModifiers/Public/AvaModifiersParametricMaterial.h, строка 34 · prototype

```
UMaterial * FAvaModifiersParametricMaterial::LoadResource() const
```

[Разбор связанной реализации](symbols-0842.md#sym-841410)

<a id="sym-842041"></a>

## FAvaModifierPreviewPlane::FAvaModifierPreviewPlane

Plugins/VirtualProduction/Avalanche/Source/AvalancheModifiers/Public/AvaModifiersPreviewPlane.h, строка 19 · prototype

```
FAvaModifierPreviewPlane::FAvaModifierPreviewPlane()
```

[Разбор связанной реализации](symbols-0842.md#sym-841411)

<a id="sym-842042"></a>

## FAvaModifierPreviewPlane::Create

Plugins/VirtualProduction/Avalanche/Source/AvalancheModifiers/Public/AvaModifiersPreviewPlane.h, строка 22 · prototype

```
void FAvaModifierPreviewPlane::Create(USceneComponent * InActorComponent)
```

[Разбор связанной реализации](symbols-0842.md#sym-841412)

Комментарий исходника

```
Create a preview plane attached to this component
```

<a id="sym-842043"></a>

## FAvaModifierPreviewPlane::Destroy

Plugins/VirtualProduction/Avalanche/Source/AvalancheModifiers/Public/AvaModifiersPreviewPlane.h, строка 25 · prototype

```
void FAvaModifierPreviewPlane::Destroy()
```

[Разбор связанной реализации](symbols-0842.md#sym-841413)

Комментарий исходника

```
Destroy the preview plane
```

<a id="sym-842044"></a>

## FAvaModifierPreviewPlane::Show

Plugins/VirtualProduction/Avalanche/Source/AvalancheModifiers/Public/AvaModifiersPreviewPlane.h, строка 28 · prototype

```
void FAvaModifierPreviewPlane::Show() const
```

[Разбор связанной реализации](symbols-0842.md#sym-841414)

Комментарий исходника

```
Show the preview plane
```

<a id="sym-842045"></a>

## FAvaModifierPreviewPlane::Hide

Plugins/VirtualProduction/Avalanche/Source/AvalancheModifiers/Public/AvaModifiersPreviewPlane.h, строка 31 · prototype

```
void FAvaModifierPreviewPlane::Hide() const
```

[Разбор связанной реализации](symbols-0842.md#sym-841415)

Комментарий исходника

```
Hide the preview plane
```

<a id="sym-842046"></a>

## FAvaModifierPreviewPlane::Update

Plugins/VirtualProduction/Avalanche/Source/AvalancheModifiers/Public/AvaModifiersPreviewPlane.h, строка 34 · prototype

```
void FAvaModifierPreviewPlane::Update(const FTransform & InRelativeTransform) const
```

[Разбор связанной реализации](symbols-0842.md#sym-841416)

Комментарий исходника

```
Update relative position of the plane
```

<a id="sym-842047"></a>

## FAvaModifierPreviewPlane::LoadPreviewResource

Plugins/VirtualProduction/Avalanche/Source/AvalancheModifiers/Public/AvaModifiersPreviewPlane.h, строка 40 · prototype

```
UStaticMesh * FAvaModifierPreviewPlane::LoadPreviewResource() const
```

[Разбор связанной реализации](symbols-0842.md#sym-841417)

<a id="sym-842048"></a>

## UAvaAutoSizeModifier::SetReferenceActor

Plugins/VirtualProduction/Avalanche/Source/AvalancheModifiers/Public/Modifiers/AvaAutoSizeModifier.h, строка 36 · prototype

```
void UAvaAutoSizeModifier::SetReferenceActor(const FActorModifierSceneTreeActor & InReferenceActor)
```

[Разбор связанной реализации](symbols-0842.md#sym-841442)

<a id="sym-842049"></a>

## UAvaAutoSizeModifier::GetReferenceActor

Plugins/VirtualProduction/Avalanche/Source/AvalancheModifiers/Public/Modifiers/AvaAutoSizeModifier.h, строка 39 · function

```
const FActorModifierSceneTreeActor & UAvaAutoSizeModifier::GetReferenceActor() const
```

Границы Ctags · строки 39–42

```
41 Возвращает ReferenceActor
```

<a id="sym-842050"></a>

## UAvaAutoSizeModifier::SetPaddingHorizontal

Plugins/VirtualProduction/Avalanche/Source/AvalancheModifiers/Public/Modifiers/AvaAutoSizeModifier.h, строка 45 · prototype

```
void UAvaAutoSizeModifier::SetPaddingHorizontal(double InPadding)
```

[Разбор связанной реализации](symbols-0842.md#sym-841443)

<a id="sym-842051"></a>

## UAvaAutoSizeModifier::GetPaddingHorizontal

Plugins/VirtualProduction/Avalanche/Source/AvalancheModifiers/Public/Modifiers/AvaAutoSizeModifier.h, строка 48 · function

```
double UAvaAutoSizeModifier::GetPaddingHorizontal() const
```

AST · строки 48–51

```
50 Возвращает PaddingHorizontal
```

<a id="sym-842052"></a>

## UAvaAutoSizeModifier::SetPaddingVertical

Plugins/VirtualProduction/Avalanche/Source/AvalancheModifiers/Public/Modifiers/AvaAutoSizeModifier.h, строка 54 · prototype

```
void UAvaAutoSizeModifier::SetPaddingVertical(double InPadding)
```

[Разбор связанной реализации](symbols-0842.md#sym-841444)

<a id="sym-842053"></a>

## UAvaAutoSizeModifier::GetPaddingVertical

Plugins/VirtualProduction/Avalanche/Source/AvalancheModifiers/Public/Modifiers/AvaAutoSizeModifier.h, строка 57 · function

```
double UAvaAutoSizeModifier::GetPaddingVertical() const
```

AST · строки 57–60

```
59 Возвращает PaddingVertical
```

<a id="sym-842054"></a>

## UAvaAutoSizeModifier::SetFitMode

Plugins/VirtualProduction/Avalanche/Source/AvalancheModifiers/Public/Modifiers/AvaAutoSizeModifier.h, строка 63 · prototype

```
void UAvaAutoSizeModifier::SetFitMode(const EAvaAutoSizeFitMode InFitMode)
```

[Разбор связанной реализации](symbols-0842.md#sym-841445)

<a id="sym-842055"></a>

## UAvaAutoSizeModifier::GetFitMode

Plugins/VirtualProduction/Avalanche/Source/AvalancheModifiers/Public/Modifiers/AvaAutoSizeModifier.h, строка 66 · function

```
EAvaAutoSizeFitMode UAvaAutoSizeModifier::GetFitMode() const
```

AST · строки 66–69

```
68 Возвращает FitMode
```

<a id="sym-842056"></a>

## UAvaAutoSizeModifier::SetIncludeChildren

Plugins/VirtualProduction/Avalanche/Source/AvalancheModifiers/Public/Modifiers/AvaAutoSizeModifier.h, строка 72 · prototype

```
void UAvaAutoSizeModifier::SetIncludeChildren(bool bInIncludeChildren)
```

[Разбор связанной реализации](symbols-0842.md#sym-841446)

<a id="sym-842057"></a>

## UAvaAutoSizeModifier::GetIncludeChildren

Plugins/VirtualProduction/Avalanche/Source/AvalancheModifiers/Public/Modifiers/AvaAutoSizeModifier.h, строка 75 · function

```
bool UAvaAutoSizeModifier::GetIncludeChildren() const
```

AST · строки 75–78

```
77 Возвращает bIncludeChildren
```

<a id="sym-842058"></a>

## UAvaAutoSizeModifier::PostLoad

Plugins/VirtualProduction/Avalanche/Source/AvalancheModifiers/Public/Modifiers/AvaAutoSizeModifier.h, строка 82 · prototype

```
void UAvaAutoSizeModifier::PostLoad()
```

[Разбор связанной реализации](symbols-0842.md#sym-841440)

Комментарий исходника

```
~ Begin UObject
```

<a id="sym-842059"></a>

## UAvaAutoSizeModifier::PostEditChangeProperty

Plugins/VirtualProduction/Avalanche/Source/AvalancheModifiers/Public/Modifiers/AvaAutoSizeModifier.h, строка 84 · prototype

```
void UAvaAutoSizeModifier::PostEditChangeProperty(FPropertyChangedEvent & PropertyChangedEvent)
```

[Разбор связанной реализации](symbols-0842.md#sym-841441)

<a id="sym-842060"></a>

## UAvaAutoSizeModifier::IsModifierDirtyable

Plugins/VirtualProduction/Avalanche/Source/AvalancheModifiers/Public/Modifiers/AvaAutoSizeModifier.h, строка 89 · prototype

```
bool UAvaAutoSizeModifier::IsModifierDirtyable() const
```

[Разбор связанной реализации](symbols-0842.md#sym-841428)

Комментарий исходника

```
~ Begin UActorModifierCoreBase
```

<a id="sym-842061"></a>

## UAvaAutoSizeModifier::OnModifierCDOSetup

Plugins/VirtualProduction/Avalanche/Source/AvalancheModifiers/Public/Modifiers/AvaAutoSizeModifier.h, строка 90 · prototype

```
void UAvaAutoSizeModifier::OnModifierCDOSetup(FActorModifierCoreMetadata & InMetadata)
```

[Разбор связанной реализации](symbols-0842.md#sym-841429)

<a id="sym-842062"></a>

## UAvaAutoSizeModifier::OnModifiedActorTransformed

Plugins/VirtualProduction/Avalanche/Source/AvalancheModifiers/Public/Modifiers/AvaAutoSizeModifier.h, строка 91 · prototype

```
void UAvaAutoSizeModifier::OnModifiedActorTransformed()
```

[Разбор связанной реализации](symbols-0842.md#sym-841432)

<a id="sym-842063"></a>

## UAvaAutoSizeModifier::SavePreState

Plugins/VirtualProduction/Avalanche/Source/AvalancheModifiers/Public/Modifiers/AvaAutoSizeModifier.h, строка 92 · prototype

```
void UAvaAutoSizeModifier::SavePreState()
```

[Разбор связанной реализации](symbols-0842.md#sym-841433)

<a id="sym-842064"></a>

## UAvaAutoSizeModifier::RestorePreState

Plugins/VirtualProduction/Avalanche/Source/AvalancheModifiers/Public/Modifiers/AvaAutoSizeModifier.h, строка 93 · prototype

```
void UAvaAutoSizeModifier::RestorePreState()
```

[Разбор связанной реализации](symbols-0842.md#sym-841434)

<a id="sym-842065"></a>

## UAvaAutoSizeModifier::OnModifierAdded

Plugins/VirtualProduction/Avalanche/Source/AvalancheModifiers/Public/Modifiers/AvaAutoSizeModifier.h, строка 94 · prototype

```
void UAvaAutoSizeModifier::OnModifierAdded(EActorModifierCoreEnableReason InReason)
```

[Разбор связанной реализации](symbols-0842.md#sym-841435)

<a id="sym-842066"></a>

## UAvaAutoSizeModifier::OnModifierEnabled

Plugins/VirtualProduction/Avalanche/Source/AvalancheModifiers/Public/Modifiers/AvaAutoSizeModifier.h, строка 95 · prototype

```
void UAvaAutoSizeModifier::OnModifierEnabled(EActorModifierCoreEnableReason InReason)
```

[Разбор связанной реализации](symbols-0842.md#sym-841436)

<a id="sym-842067"></a>

## UAvaAutoSizeModifier::OnModifierDisabled

Plugins/VirtualProduction/Avalanche/Source/AvalancheModifiers/Public/Modifiers/AvaAutoSizeModifier.h, строка 96 · prototype

```
void UAvaAutoSizeModifier::OnModifierDisabled(EActorModifierCoreDisableReason InReason)
```

[Разбор связанной реализации](symbols-0842.md#sym-841437)

<a id="sym-842068"></a>

## UAvaAutoSizeModifier::Apply

Plugins/VirtualProduction/Avalanche/Source/AvalancheModifiers/Public/Modifiers/AvaAutoSizeModifier.h, строка 97 · prototype

```
void UAvaAutoSizeModifier::Apply()
```

[Разбор связанной реализации](symbols-0842.md#sym-841438)

<a id="sym-842069"></a>

## UAvaAutoSizeModifier::OnTransformUpdated

Plugins/VirtualProduction/Avalanche/Source/AvalancheModifiers/Public/Modifiers/AvaAutoSizeModifier.h, строка 101 · prototype

```
void UAvaAutoSizeModifier::OnTransformUpdated(AActor * InActor,bool bInParentMoved)
```

[Разбор связанной реализации](symbols-0842.md#sym-841447)

Комментарий исходника

```
~ Begin IAvaTransformUpdatedExtension
```

<a id="sym-842070"></a>

## UAvaAutoSizeModifier::OnRenderStateUpdated

Plugins/VirtualProduction/Avalanche/Source/AvalancheModifiers/Public/Modifiers/AvaAutoSizeModifier.h, строка 105 · prototype

```
void UAvaAutoSizeModifier::OnRenderStateUpdated(AActor * InActor,UActorComponent * InComponent)
```

[Разбор связанной реализации](symbols-0842.md#sym-841448)

Комментарий исходника

```
~ Begin IAvaRenderStateUpdateExtension
```

<a id="sym-842071"></a>

## UAvaAutoSizeModifier::OnActorVisibilityChanged

Plugins/VirtualProduction/Avalanche/Source/AvalancheModifiers/Public/Modifiers/AvaAutoSizeModifier.h, строка 106 · prototype

```
void UAvaAutoSizeModifier::OnActorVisibilityChanged(AActor * InActor)
```

[Разбор связанной реализации](symbols-0842.md#sym-841449)

<a id="sym-842072"></a>

## UAvaAutoSizeModifier::OnSceneTreeTrackedActorChanged

Plugins/VirtualProduction/Avalanche/Source/AvalancheModifiers/Public/Modifiers/AvaAutoSizeModifier.h, строка 110 · prototype

```
void UAvaAutoSizeModifier::OnSceneTreeTrackedActorChanged(int32 InIdx,AActor * InPreviousActor,AActor * InNewActor)
```

[Разбор связанной реализации](symbols-0842.md#sym-841450)

Комментарий исходника

```
~ Begin IAvaSceneTreeUpdateModifierExtension
```

<a id="sym-842073"></a>

## UAvaAutoSizeModifier::OnSceneTreeTrackedActorChildrenChanged

Plugins/VirtualProduction/Avalanche/Source/AvalancheModifiers/Public/Modifiers/AvaAutoSizeModifier.h, строка 111 · prototype

```
void UAvaAutoSizeModifier::OnSceneTreeTrackedActorChildrenChanged(int32 InIdx,const TSet<TWeakObjectPtr<AActor>> & InPreviousChildrenActors,const TSet<TWeakObjectPtr<AActor>> & InNewChildrenActors)
```

[Разбор связанной реализации](symbols-0842.md#sym-841451)

<a id="sym-842074"></a>

## UAvaAutoSizeModifier::OnSceneTreeTrackedActorDirectChildrenChanged

Plugins/VirtualProduction/Avalanche/Source/AvalancheModifiers/Public/Modifiers/AvaAutoSizeModifier.h, строка 112 · function

```
void UAvaAutoSizeModifier::OnSceneTreeTrackedActorDirectChildrenChanged(int32 InIdx,const TArray<TWeakObjectPtr<AActor>> & InPreviousChildrenActors,const TArray<TWeakObjectPtr<AActor>> & InNewChildrenActors)
```

AST · строки 112–112

```
112 Пустое тело функции.
```

<a id="sym-842075"></a>

## UAvaAutoSizeModifier::OnSceneTreeTrackedActorParentChanged

Plugins/VirtualProduction/Avalanche/Source/AvalancheModifiers/Public/Modifiers/AvaAutoSizeModifier.h, строка 113 · function

```
void UAvaAutoSizeModifier::OnSceneTreeTrackedActorParentChanged(int32 InIdx,const TArray<TWeakObjectPtr<AActor>> & InPreviousParentActor,const TArray<TWeakObjectPtr<AActor>> & InNewParentActor)
```

AST · строки 113–113

```
113 Пустое тело функции.
```

<a id="sym-842076"></a>

## UAvaAutoSizeModifier::OnSceneTreeTrackedActorRearranged

Plugins/VirtualProduction/Avalanche/Source/AvalancheModifiers/Public/Modifiers/AvaAutoSizeModifier.h, строка 114 · function

```
void UAvaAutoSizeModifier::OnSceneTreeTrackedActorRearranged(int32 InIdx,AActor * InRearrangedActor)
```

AST · строки 114–114

```
114 Пустое тело функции.
```

<a id="sym-842077"></a>

## UAvaAutoSizeModifier::OnReferenceActorChanged

Plugins/VirtualProduction/Avalanche/Source/AvalancheModifiers/Public/Modifiers/AvaAutoSizeModifier.h, строка 117 · prototype

```
void UAvaAutoSizeModifier::OnReferenceActorChanged()
```

[Разбор связанной реализации](symbols-0842.md#sym-841452)

<a id="sym-842078"></a>

## UAvaBendModifier::SetAngle

Plugins/VirtualProduction/Avalanche/Source/AvalancheModifiers/Public/Modifiers/AvaBendModifier.h, строка 15 · prototype

```
void UAvaBendModifier::SetAngle(float InAngle)
```

[Разбор связанной реализации](symbols-0842.md#sym-841457)

<a id="sym-842079"></a>

## UAvaBendModifier::GetAngle

Plugins/VirtualProduction/Avalanche/Source/AvalancheModifiers/Public/Modifiers/AvaBendModifier.h, строка 18 · function

```
float UAvaBendModifier::GetAngle() const
```

AST · строки 18–21

```
20 Возвращает Angle
```

<a id="sym-842080"></a>

## UAvaBendModifier::SetExtent

Plugins/VirtualProduction/Avalanche/Source/AvalancheModifiers/Public/Modifiers/AvaBendModifier.h, строка 24 · prototype

```
void UAvaBendModifier::SetExtent(float InExtent)
```

[Разбор связанной реализации](symbols-0842.md#sym-841458)

<a id="sym-842081"></a>

## UAvaBendModifier::GetExtent

Plugins/VirtualProduction/Avalanche/Source/AvalancheModifiers/Public/Modifiers/AvaBendModifier.h, строка 27 · function

```
float UAvaBendModifier::GetExtent() const
```

AST · строки 27–30

```
29 Возвращает Extent
```

<a id="sym-842082"></a>

## UAvaBendModifier::SetBendPosition

Plugins/VirtualProduction/Avalanche/Source/AvalancheModifiers/Public/Modifiers/AvaBendModifier.h, строка 33 · prototype

```
void UAvaBendModifier::SetBendPosition(const FVector & InBendPosition)
```

[Разбор связанной реализации](symbols-0842.md#sym-841459)

<a id="sym-842083"></a>

## UAvaBendModifier::GetBendPosition

Plugins/VirtualProduction/Avalanche/Source/AvalancheModifiers/Public/Modifiers/AvaBendModifier.h, строка 36 · function

```
const FVector & UAvaBendModifier::GetBendPosition() const
```

Границы Ctags · строки 36–39

```
38 Возвращает BendPosition
```

<a id="sym-842084"></a>

## UAvaBendModifier::SetBendRotation

Plugins/VirtualProduction/Avalanche/Source/AvalancheModifiers/Public/Modifiers/AvaBendModifier.h, строка 42 · prototype

```
void UAvaBendModifier::SetBendRotation(const FRotator & InBendRotation)
```

[Разбор связанной реализации](symbols-0842.md#sym-841460)

<a id="sym-842085"></a>

## UAvaBendModifier::GetBendRotation

Plugins/VirtualProduction/Avalanche/Source/AvalancheModifiers/Public/Modifiers/AvaBendModifier.h, строка 45 · function

```
const FRotator & UAvaBendModifier::GetBendRotation() const
```

Границы Ctags · строки 45–48

```
47 Возвращает BendRotation
```

<a id="sym-842086"></a>

## UAvaBendModifier::SetSymmetricExtents

Plugins/VirtualProduction/Avalanche/Source/AvalancheModifiers/Public/Modifiers/AvaBendModifier.h, строка 51 · prototype

```
void UAvaBendModifier::SetSymmetricExtents(bool bInSymmetricExtents)
```

[Разбор связанной реализации](symbols-0842.md#sym-841461)

<a id="sym-842087"></a>

## UAvaBendModifier::GetSymmetricExtents

Plugins/VirtualProduction/Avalanche/Source/AvalancheModifiers/Public/Modifiers/AvaBendModifier.h, строка 54 · function

```
bool UAvaBendModifier::GetSymmetricExtents() const
```

AST · строки 54–57

```
56 Возвращает bSymmetricExtents
```

<a id="sym-842088"></a>

## UAvaBendModifier::SetBidirectional

Plugins/VirtualProduction/Avalanche/Source/AvalancheModifiers/Public/Modifiers/AvaBendModifier.h, строка 60 · prototype

```
void UAvaBendModifier::SetBidirectional(bool bInBidirectional)
```

[Разбор связанной реализации](symbols-0842.md#sym-841462)

<a id="sym-842089"></a>

## UAvaBendModifier::GetBidirectional

Plugins/VirtualProduction/Avalanche/Source/AvalancheModifiers/Public/Modifiers/AvaBendModifier.h, строка 63 · function

```
bool UAvaBendModifier::GetBidirectional() const
```

AST · строки 63–66

```
65 Возвращает bBidirectional
```

<a id="sym-842090"></a>

## UAvaBendModifier::PostEditChangeProperty

Plugins/VirtualProduction/Avalanche/Source/AvalancheModifiers/Public/Modifiers/AvaBendModifier.h, строка 71 · prototype

```
void UAvaBendModifier::PostEditChangeProperty(FPropertyChangedEvent & PropertyChangedEvent)
```

[Разбор связанной реализации](symbols-0842.md#sym-841456)

<a id="sym-842091"></a>

## UAvaBendModifier::OnModifierCDOSetup

Plugins/VirtualProduction/Avalanche/Source/AvalancheModifiers/Public/Modifiers/AvaBendModifier.h, строка 76 · prototype

```
void UAvaBendModifier::OnModifierCDOSetup(FActorModifierCoreMetadata & InMetadata)
```

[Разбор связанной реализации](symbols-0842.md#sym-841453)

Комментарий исходника

```
~ Begin UActorModifierCoreBase
```

<a id="sym-842092"></a>

## UAvaBendModifier::Apply

Plugins/VirtualProduction/Avalanche/Source/AvalancheModifiers/Public/Modifiers/AvaBendModifier.h, строка 77 · prototype

```
void UAvaBendModifier::Apply()
```

[Разбор связанной реализации](symbols-0842.md#sym-841454)

<a id="sym-842093"></a>

## UAvaBendModifier::OnBendTransformChanged

Plugins/VirtualProduction/Avalanche/Source/AvalancheModifiers/Public/Modifiers/AvaBendModifier.h, строка 80 · prototype

```
void UAvaBendModifier::OnBendTransformChanged()
```

[Разбор связанной реализации](symbols-0842.md#sym-841463)

<a id="sym-842094"></a>

## UAvaBendModifier::OnBendOptionChanged

Plugins/VirtualProduction/Avalanche/Source/AvalancheModifiers/Public/Modifiers/AvaBendModifier.h, строка 81 · prototype

```
void UAvaBendModifier::OnBendOptionChanged()
```

[Разбор связанной реализации](symbols-0842.md#sym-841464)

<a id="sym-842095"></a>

## UAvaBevelModifier::SetInset

Plugins/VirtualProduction/Avalanche/Source/AvalancheModifiers/Public/Modifiers/AvaBevelModifier.h, строка 22 · prototype

```
void UAvaBevelModifier::SetInset(float InBevel)
```

[Разбор связанной реализации](symbols-0842.md#sym-841470)

<a id="sym-842096"></a>

## UAvaBevelModifier::GetInset

Plugins/VirtualProduction/Avalanche/Source/AvalancheModifiers/Public/Modifiers/AvaBevelModifier.h, строка 25 · function

```
float UAvaBevelModifier::GetInset() const
```

AST · строки 25–28

```
27 Возвращает Inset
```

<a id="sym-842097"></a>

## UAvaBevelModifier::SetIterations

Plugins/VirtualProduction/Avalanche/Source/AvalancheModifiers/Public/Modifiers/AvaBevelModifier.h, строка 31 · prototype

```
void UAvaBevelModifier::SetIterations(int32 InIterations)
```

[Разбор связанной реализации](symbols-0842.md#sym-841471)

<a id="sym-842098"></a>

## UAvaBevelModifier::GetIterations

Plugins/VirtualProduction/Avalanche/Source/AvalancheModifiers/Public/Modifiers/AvaBevelModifier.h, строка 34 · function

```
int32 UAvaBevelModifier::GetIterations() const
```

AST · строки 34–37

```
36 Возвращает Iterations
```

<a id="sym-842099"></a>

## UAvaBevelModifier::SetRoundness

Plugins/VirtualProduction/Avalanche/Source/AvalancheModifiers/Public/Modifiers/AvaBevelModifier.h, строка 40 · prototype

```
void UAvaBevelModifier::SetRoundness(float InRoundness)
```

[Разбор связанной реализации](symbols-0842.md#sym-841472)

<a id="sym-842100"></a>

## UAvaBevelModifier::GetRoundness

Plugins/VirtualProduction/Avalanche/Source/AvalancheModifiers/Public/Modifiers/AvaBevelModifier.h, строка 43 · function

```
float UAvaBevelModifier::GetRoundness() const
```

AST · строки 43–46

```
45 Возвращает Roundness
```

<a id="sym-842101"></a>

## UAvaBevelModifier::PostEditChangeProperty

Plugins/VirtualProduction/Avalanche/Source/AvalancheModifiers/Public/Modifiers/AvaBevelModifier.h, строка 51 · prototype

```
void UAvaBevelModifier::PostEditChangeProperty(FPropertyChangedEvent & InPropertyChangedEvent)
```

[Разбор связанной реализации](symbols-0842.md#sym-841469)

<a id="sym-842102"></a>

## UAvaBevelModifier::OnModifierCDOSetup

Plugins/VirtualProduction/Avalanche/Source/AvalancheModifiers/Public/Modifiers/AvaBevelModifier.h, строка 56 · prototype

```
void UAvaBevelModifier::OnModifierCDOSetup(FActorModifierCoreMetadata & InMetadata)
```

[Разбор связанной реализации](symbols-0842.md#sym-841465)

Комментарий исходника

```
~ Begin UActorModifierCoreBase
```

<a id="sym-842103"></a>

## UAvaBevelModifier::Apply

Plugins/VirtualProduction/Avalanche/Source/AvalancheModifiers/Public/Modifiers/AvaBevelModifier.h, строка 57 · prototype

```
void UAvaBevelModifier::Apply()
```

[Разбор связанной реализации](symbols-0842.md#sym-841466)

<a id="sym-842104"></a>

## UAvaBevelModifier::OnInsetChanged

Plugins/VirtualProduction/Avalanche/Source/AvalancheModifiers/Public/Modifiers/AvaBevelModifier.h, строка 60 · prototype

```
void UAvaBevelModifier::OnInsetChanged()
```

[Разбор связанной реализации](symbols-0842.md#sym-841473)

<a id="sym-842105"></a>

## UAvaBevelModifier::OnIterationsChanged

Plugins/VirtualProduction/Avalanche/Source/AvalancheModifiers/Public/Modifiers/AvaBevelModifier.h, строка 61 · prototype

```
void UAvaBevelModifier::OnIterationsChanged()
```

[Разбор связанной реализации](symbols-0842.md#sym-841474)

<a id="sym-842106"></a>

## UAvaBevelModifier::OnRoundnessChanged

Plugins/VirtualProduction/Avalanche/Source/AvalancheModifiers/Public/Modifiers/AvaBevelModifier.h, строка 62 · prototype

```
void UAvaBevelModifier::OnRoundnessChanged()
```

[Разбор связанной реализации](symbols-0842.md#sym-841475)

<a id="sym-842107"></a>

## UAvaBevelModifier::GetMaxInsetDistance

Plugins/VirtualProduction/Avalanche/Source/AvalancheModifiers/Public/Modifiers/AvaBevelModifier.h, строка 64 · prototype

```
float UAvaBevelModifier::GetMaxInsetDistance() const
```

[Разбор связанной реализации](symbols-0842.md#sym-841476)

<a id="sym-842108"></a>

## UAvaBooleanModifier::SetMode

Plugins/VirtualProduction/Avalanche/Source/AvalancheModifiers/Public/Modifiers/AvaBooleanModifier.h, строка 38 · prototype

```
void UAvaBooleanModifier::SetMode(EAvaBooleanMode InMode)
```

[Разбор связанной реализации](symbols-0842.md#sym-841489)

<a id="sym-842109"></a>

## UAvaBooleanModifier::GetMode

Plugins/VirtualProduction/Avalanche/Source/AvalancheModifiers/Public/Modifiers/AvaBooleanModifier.h, строка 41 · function

```
EAvaBooleanMode UAvaBooleanModifier::GetMode() const
```

AST · строки 41–44

```
43 Возвращает Mode
```

<a id="sym-842110"></a>

## UAvaBooleanModifier::SetChannel

Plugins/VirtualProduction/Avalanche/Source/AvalancheModifiers/Public/Modifiers/AvaBooleanModifier.h, строка 47 · prototype

```
void UAvaBooleanModifier::SetChannel(uint8 InChannel)
```

[Разбор связанной реализации](symbols-0842.md#sym-841490)

<a id="sym-842111"></a>

## UAvaBooleanModifier::GetChannel

Plugins/VirtualProduction/Avalanche/Source/AvalancheModifiers/Public/Modifiers/AvaBooleanModifier.h, строка 50 · function

```
uint8 UAvaBooleanModifier::GetChannel() const
```

AST · строки 50–53

```
52 Возвращает Channel
```

<a id="sym-842112"></a>

## UAvaBooleanModifier::GetChannelInfo

Plugins/VirtualProduction/Avalanche/Source/AvalancheModifiers/Public/Modifiers/AvaBooleanModifier.h, строка 55 · function

```
const FAvaBooleanModifierSharedChannelInfo & UAvaBooleanModifier::GetChannelInfo() const
```

Границы Ctags · строки 55–58

```
57 Возвращает ChannelInfo
```

<a id="sym-842113"></a>

## UAvaBooleanModifier::PostEditChangeProperty

Plugins/VirtualProduction/Avalanche/Source/AvalancheModifiers/Public/Modifiers/AvaBooleanModifier.h, строка 63 · prototype

```
void UAvaBooleanModifier::PostEditChangeProperty(FPropertyChangedEvent & InPropertyChangedEvent)
```

[Разбор связанной реализации](symbols-0842.md#sym-841488)

<a id="sym-842114"></a>

## UAvaBooleanModifier::OnModifierCDOSetup

Plugins/VirtualProduction/Avalanche/Source/AvalancheModifiers/Public/Modifiers/AvaBooleanModifier.h, строка 68 · prototype

```
void UAvaBooleanModifier::OnModifierCDOSetup(FActorModifierCoreMetadata & InMetadata)
```

[Разбор связанной реализации](symbols-0842.md#sym-841478)

Комментарий исходника

```
~ Begin UActorModifierCoreBase
```

<a id="sym-842115"></a>

## UAvaBooleanModifier::OnModifierAdded

Plugins/VirtualProduction/Avalanche/Source/AvalancheModifiers/Public/Modifiers/AvaBooleanModifier.h, строка 69 · prototype

```
void UAvaBooleanModifier::OnModifierAdded(EActorModifierCoreEnableReason InReason)
```

[Разбор связанной реализации](symbols-0842.md#sym-841479)

<a id="sym-842116"></a>

## UAvaBooleanModifier::SavePreState

Plugins/VirtualProduction/Avalanche/Source/AvalancheModifiers/Public/Modifiers/AvaBooleanModifier.h, строка 70 · prototype

```
void UAvaBooleanModifier::SavePreState()
```

[Разбор связанной реализации](symbols-0842.md#sym-841480)

<a id="sym-842117"></a>

## UAvaBooleanModifier::RestorePreState

Plugins/VirtualProduction/Avalanche/Source/AvalancheModifiers/Public/Modifiers/AvaBooleanModifier.h, строка 71 · prototype

```
void UAvaBooleanModifier::RestorePreState()
```

[Разбор связанной реализации](symbols-0842.md#sym-841481)

<a id="sym-842118"></a>

## UAvaBooleanModifier::Apply

Plugins/VirtualProduction/Avalanche/Source/AvalancheModifiers/Public/Modifiers/AvaBooleanModifier.h, строка 72 · prototype

```
void UAvaBooleanModifier::Apply()
```

[Разбор связанной реализации](symbols-0842.md#sym-841482)

<a id="sym-842119"></a>

## UAvaBooleanModifier::OnModifierDisabled

Plugins/VirtualProduction/Avalanche/Source/AvalancheModifiers/Public/Modifiers/AvaBooleanModifier.h, строка 73 · prototype

```
void UAvaBooleanModifier::OnModifierDisabled(EActorModifierCoreDisableReason InReason)
```

[Разбор связанной реализации](symbols-0842.md#sym-841483)

<a id="sym-842120"></a>

## UAvaBooleanModifier::OnModifierEnabled

Plugins/VirtualProduction/Avalanche/Source/AvalancheModifiers/Public/Modifiers/AvaBooleanModifier.h, строка 74 · prototype

```
void UAvaBooleanModifier::OnModifierEnabled(EActorModifierCoreEnableReason InReason)
```

[Разбор связанной реализации](symbols-0842.md#sym-841484)

<a id="sym-842121"></a>

## UAvaBooleanModifier::OnModifierRemoved

Plugins/VirtualProduction/Avalanche/Source/AvalancheModifiers/Public/Modifiers/AvaBooleanModifier.h, строка 75 · prototype

```
void UAvaBooleanModifier::OnModifierRemoved(EActorModifierCoreDisableReason InReason)
```

[Разбор связанной реализации](symbols-0842.md#sym-841485)

<a id="sym-842122"></a>

## UAvaBooleanModifier::OnTransformUpdated

Plugins/VirtualProduction/Avalanche/Source/AvalancheModifiers/Public/Modifiers/AvaBooleanModifier.h, строка 79 · prototype

```
void UAvaBooleanModifier::OnTransformUpdated(AActor * InActor,bool bInParentMoved)
```

[Разбор связанной реализации](symbols-0842.md#sym-841486)

Комментарий исходника

```
~ Begin IAvaTransformUpdateExtension
```

<a id="sym-842123"></a>

## UAvaBooleanModifier::ApplyInternal

Plugins/VirtualProduction/Avalanche/Source/AvalancheModifiers/Public/Modifiers/AvaBooleanModifier.h, строка 82 · prototype

```
void UAvaBooleanModifier::ApplyInternal()
```

[Разбор связанной реализации](symbols-0842.md#sym-841494)

<a id="sym-842124"></a>

## UAvaBooleanModifier::OnModeChanged

Plugins/VirtualProduction/Avalanche/Source/AvalancheModifiers/Public/Modifiers/AvaBooleanModifier.h, строка 84 · prototype

```
void UAvaBooleanModifier::OnModeChanged()
```

[Разбор связанной реализации](symbols-0842.md#sym-841498)

<a id="sym-842125"></a>

## UAvaBooleanModifier::OnChannelChanged

Plugins/VirtualProduction/Avalanche/Source/AvalancheModifiers/Public/Modifiers/AvaBooleanModifier.h, строка 85 · prototype

```
void UAvaBooleanModifier::OnChannelChanged()
```

[Разбор связанной реализации](symbols-0842.md#sym-841499)

<a id="sym-842126"></a>

## UAvaBooleanModifier::CreateMaskDepth

Plugins/VirtualProduction/Avalanche/Source/AvalancheModifiers/Public/Modifiers/AvaBooleanModifier.h, строка 88 · prototype

```
void UAvaBooleanModifier::CreateMaskDepth() const
```

[Разбор связанной реализации](symbols-0842.md#sym-841491)

Комментарий исходника

```
Creates depth for a mask shape that has none
```

<a id="sym-842127"></a>

## UAvaBooleanModifier::OnMaskVisibilityChange

Plugins/VirtualProduction/Avalanche/Source/AvalancheModifiers/Public/Modifiers/AvaBooleanModifier.h, строка 91 · prototype

```
void UAvaBooleanModifier::OnMaskVisibilityChange(const UWorld * World,bool bMaskActorVisible) const
```

[Разбор связанной реализации](symbols-0842.md#sym-841477)

Комментарий исходника

```
Called by the editor to change visibility of mask in a world
```

<a id="sym-842128"></a>

## UAvaBooleanModifier::OnMaskingOptionsChanged

Plugins/VirtualProduction/Avalanche/Source/AvalancheModifiers/Public/Modifiers/AvaBooleanModifier.h, строка 92 · prototype

```
void UAvaBooleanModifier::OnMaskingOptionsChanged()
```

[Разбор связанной реализации](symbols-0842.md#sym-841500)

<a id="sym-842129"></a>

## UAvaBooleanModifier::SaveOriginalMaterials

Plugins/VirtualProduction/Avalanche/Source/AvalancheModifiers/Public/Modifiers/AvaBooleanModifier.h, строка 94 · prototype

```
void UAvaBooleanModifier::SaveOriginalMaterials()
```

[Разбор связанной реализации](symbols-0842.md#sym-841501)

<a id="sym-842130"></a>

## UAvaBooleanModifier::RestoreOriginalMaterials

Plugins/VirtualProduction/Avalanche/Source/AvalancheModifiers/Public/Modifiers/AvaBooleanModifier.h, строка 95 · prototype

```
void UAvaBooleanModifier::RestoreOriginalMaterials()
```

[Разбор связанной реализации](symbols-0842.md#sym-841502)

<a id="sym-842131"></a>

## UAvaBooleanModifier::UpdateMaskingMaterials

Plugins/VirtualProduction/Avalanche/Source/AvalancheModifiers/Public/Modifiers/AvaBooleanModifier.h, строка 97 · prototype

```
void UAvaBooleanModifier::UpdateMaskingMaterials()
```

[Разбор связанной реализации](symbols-0842.md#sym-841503)

<a id="sym-842132"></a>

## UAvaBooleanModifier::UpdateMaskDelegates

Plugins/VirtualProduction/Avalanche/Source/AvalancheModifiers/Public/Modifiers/AvaBooleanModifier.h, строка 98 · prototype

```
void UAvaBooleanModifier::UpdateMaskDelegates()
```

[Разбор связанной реализации](symbols-0842.md#sym-841504)

<a id="sym-842133"></a>

## UAvaBooleanModifier::UpdateMaskVisibility

Plugins/VirtualProduction/Avalanche/Source/AvalancheModifiers/Public/Modifiers/AvaBooleanModifier.h, строка 99 · prototype

```
void UAvaBooleanModifier::UpdateMaskVisibility()
```

[Разбор связанной реализации](symbols-0842.md#sym-841505)

<a id="sym-842134"></a>

## UAvaBooleanModifier::ApplyTool

Plugins/VirtualProduction/Avalanche/Source/AvalancheModifiers/Public/Modifiers/AvaBooleanModifier.h, строка 101 · prototype

```
void UAvaBooleanModifier::ApplyTool(EAvaBooleanMode InMode,const UE::Geometry::FDynamicMesh3 & InModeTool,const UAvaBooleanModifier * InTarget,UE::Geometry::FDynamicMesh3 & OutMesh)
```

[Разбор связанной реализации](symbols-0842.md#sym-841506)

<a id="sym-842135"></a>

## ENUM_CLASS_FLAGS

Plugins/VirtualProduction/Avalanche/Source/AvalancheModifiers/Public/Modifiers/AvaDynamicMeshConverterModifier.h, строка 31 · prototype

```
ENUM_CLASS_FLAGS(EAvaDynamicMeshConverterModifierType)
```

[Одноимённые определения макроса](macros.md#macro-508)

<a id="sym-842136"></a>

## FAvaDynamicMeshConverterModifierComponentState::FAvaDynamicMeshConverterModifierComponentState

Plugins/VirtualProduction/Avalanche/Source/AvalancheModifiers/Public/Modifiers/AvaDynamicMeshConverterModifier.h, строка 46 · function

```
FAvaDynamicMeshConverterModifierComponentState::FAvaDynamicMeshConverterModifierComponentState()
```

AST · строки 46–46

```
46 Пустое тело функции.
```

<a id="sym-842137"></a>

## FAvaDynamicMeshConverterModifierComponentState::FAvaDynamicMeshConverterModifierComponentState

Plugins/VirtualProduction/Avalanche/Source/AvalancheModifiers/Public/Modifiers/AvaDynamicMeshConverterModifier.h, строка 47 · prototype

```
FAvaDynamicMeshConverterModifierComponentState::FAvaDynamicMeshConverterModifierComponentState(UPrimitiveComponent * InPrimitiveComponent)
```

[Разбор связанной реализации](symbols-0842.md#sym-841508)

<a id="sym-842138"></a>

## FAvaDynamicMeshConverterModifierComponentState::UpdateRelativeTransform

Plugins/VirtualProduction/Avalanche/Source/AvalancheModifiers/Public/Modifiers/AvaDynamicMeshConverterModifier.h, строка 49 · prototype

```
void FAvaDynamicMeshConverterModifierComponentState::UpdateRelativeTransform(const FTransform & InParentTransform)
```

[Разбор связанной реализации](symbols-0842.md#sym-841509)

<a id="sym-842139"></a>

## GetTypeHash

Plugins/VirtualProduction/Avalanche/Source/AvalancheModifiers/Public/Modifiers/AvaDynamicMeshConverterModifier.h, строка 51 · function

```
uint32 GetTypeHash(const FAvaDynamicMeshConverterModifierComponentState & InItem)
```

Возвращает результат GetTypeHash с аргументами InItem.Component. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 51–54

```
53 Возвращает GetTypeHash(InItem.Component)
```

<a id="sym-842140"></a>

## FAvaDynamicMeshConverterModifierComponentState::operator ==

Plugins/VirtualProduction/Avalanche/Source/AvalancheModifiers/Public/Modifiers/AvaDynamicMeshConverterModifier.h, строка 56 · function

```
bool FAvaDynamicMeshConverterModifierComponentState::operator ==(const FAvaDynamicMeshConverterModifierComponentState & InOther) const
```

AST · строки 56–59

```
58 Возвращает Component.IsValid() && Component == InOther.Component
```

<a id="sym-842141"></a>

## UAvaDynamicMeshConverterModifier::SetSourceActor

Plugins/VirtualProduction/Avalanche/Source/AvalancheModifiers/Public/Modifiers/AvaDynamicMeshConverterModifier.h, строка 92 · function

```
void UAvaDynamicMeshConverterModifier::SetSourceActor(AActor * InActor)
```

Передаёт управление SetSourceActorWeak с аргументами InActor. Сам вызов записан как отдельная инструкция.

AST · строки 92–95

```
94 Вызывает SetSourceActorWeak(InActor)
```

<a id="sym-842142"></a>

## UAvaDynamicMeshConverterModifier::GetSourceActor

Plugins/VirtualProduction/Avalanche/Source/AvalancheModifiers/Public/Modifiers/AvaDynamicMeshConverterModifier.h, строка 98 · function

```
AActor * UAvaDynamicMeshConverterModifier::GetSourceActor() const
```

Возвращает результат SourceActorWeak.Get без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 98–101

```
100 Возвращает SourceActorWeak.Get()
```

<a id="sym-842143"></a>

## UAvaDynamicMeshConverterModifier::SetSourceActorWeak

Plugins/VirtualProduction/Avalanche/Source/AvalancheModifiers/Public/Modifiers/AvaDynamicMeshConverterModifier.h, строка 103 · prototype

```
void UAvaDynamicMeshConverterModifier::SetSourceActorWeak(const TWeakObjectPtr<AActor> & InActor)
```

[Разбор связанной реализации](symbols-0842.md#sym-841522)

<a id="sym-842144"></a>

## UAvaDynamicMeshConverterModifier::GetSourceActorWeak

Plugins/VirtualProduction/Avalanche/Source/AvalancheModifiers/Public/Modifiers/AvaDynamicMeshConverterModifier.h, строка 104 · function

```
TWeakObjectPtr<AActor> UAvaDynamicMeshConverterModifier::GetSourceActorWeak() const
```

AST · строки 104–107

```
106 Возвращает SourceActorWeak
```

<a id="sym-842145"></a>

## UAvaDynamicMeshConverterModifier::SetComponentTypes

Plugins/VirtualProduction/Avalanche/Source/AvalancheModifiers/Public/Modifiers/AvaDynamicMeshConverterModifier.h, строка 110 · prototype

```
void UAvaDynamicMeshConverterModifier::SetComponentTypes(const TSet<EAvaDynamicMeshConverterModifierType> & InTypes)
```

[Разбор связанной реализации](symbols-0842.md#sym-841523)

<a id="sym-842146"></a>

## UAvaDynamicMeshConverterModifier::GetComponentTypes

Plugins/VirtualProduction/Avalanche/Source/AvalancheModifiers/Public/Modifiers/AvaDynamicMeshConverterModifier.h, строка 113 · prototype

```
TSet<EAvaDynamicMeshConverterModifierType> UAvaDynamicMeshConverterModifier::GetComponentTypes() const
```

[Разбор связанной реализации](symbols-0842.md#sym-841524)

<a id="sym-842147"></a>

## UAvaDynamicMeshConverterModifier::SetComponentType

Plugins/VirtualProduction/Avalanche/Source/AvalancheModifiers/Public/Modifiers/AvaDynamicMeshConverterModifier.h, строка 115 · prototype

```
void UAvaDynamicMeshConverterModifier::SetComponentType(int32 InComponentType)
```

[Разбор связанной реализации](symbols-0842.md#sym-841525)

<a id="sym-842148"></a>

## UAvaDynamicMeshConverterModifier::GetComponentType

Plugins/VirtualProduction/Avalanche/Source/AvalancheModifiers/Public/Modifiers/AvaDynamicMeshConverterModifier.h, строка 117 · function

```
int32 UAvaDynamicMeshConverterModifier::GetComponentType() const
```

AST · строки 117–120

```
119 Возвращает ComponentType
```

<a id="sym-842149"></a>

## UAvaDynamicMeshConverterModifier::SetFilterActorMode

Plugins/VirtualProduction/Avalanche/Source/AvalancheModifiers/Public/Modifiers/AvaDynamicMeshConverterModifier.h, строка 123 · prototype

```
void UAvaDynamicMeshConverterModifier::SetFilterActorMode(EAvaDynamicMeshConverterModifierFilter InFilter)
```

[Разбор связанной реализации](symbols-0842.md#sym-841526)

<a id="sym-842150"></a>

## UAvaDynamicMeshConverterModifier::GetFilterActorMode

Plugins/VirtualProduction/Avalanche/Source/AvalancheModifiers/Public/Modifiers/AvaDynamicMeshConverterModifier.h, строка 126 · function

```
EAvaDynamicMeshConverterModifierFilter UAvaDynamicMeshConverterModifier::GetFilterActorMode() const
```

AST · строки 126–129

```
128 Возвращает FilterActorMode
```

<a id="sym-842151"></a>

## UAvaDynamicMeshConverterModifier::SetFilterActorClasses

Plugins/VirtualProduction/Avalanche/Source/AvalancheModifiers/Public/Modifiers/AvaDynamicMeshConverterModifier.h, строка 132 · prototype

```
void UAvaDynamicMeshConverterModifier::SetFilterActorClasses(const TSet<TSubclassOf<AActor>> & InClasses)
```

[Разбор связанной реализации](symbols-0842.md#sym-841527)

<a id="sym-842152"></a>

## UAvaDynamicMeshConverterModifier::GetFilterActorClasses

Plugins/VirtualProduction/Avalanche/Source/AvalancheModifiers/Public/Modifiers/AvaDynamicMeshConverterModifier.h, строка 135 · function

```
const TSet<TSubclassOf<AActor>> & UAvaDynamicMeshConverterModifier::GetFilterActorClasses() const
```

Границы Ctags · строки 135–138

```
137 Возвращает FilterActorClasses
```

<a id="sym-842153"></a>

## UAvaDynamicMeshConverterModifier::SetIncludeAttachedActors

Plugins/VirtualProduction/Avalanche/Source/AvalancheModifiers/Public/Modifiers/AvaDynamicMeshConverterModifier.h, строка 141 · prototype

```
void UAvaDynamicMeshConverterModifier::SetIncludeAttachedActors(bool bInInclude)
```

[Разбор связанной реализации](symbols-0842.md#sym-841528)

<a id="sym-842154"></a>

## UAvaDynamicMeshConverterModifier::GetIncludeAttachedActors

Plugins/VirtualProduction/Avalanche/Source/AvalancheModifiers/Public/Modifiers/AvaDynamicMeshConverterModifier.h, строка 144 · function

```
bool UAvaDynamicMeshConverterModifier::GetIncludeAttachedActors() const
```

AST · строки 144–147

```
146 Возвращает bIncludeAttachedActors
```

<a id="sym-842155"></a>

## UAvaDynamicMeshConverterModifier::SetHideConvertedMesh

Plugins/VirtualProduction/Avalanche/Source/AvalancheModifiers/Public/Modifiers/AvaDynamicMeshConverterModifier.h, строка 150 · prototype

```
void UAvaDynamicMeshConverterModifier::SetHideConvertedMesh(bool bInHide)
```

[Разбор связанной реализации](symbols-0842.md#sym-841529)

<a id="sym-842156"></a>

## UAvaDynamicMeshConverterModifier::GetHideConvertedMesh

Plugins/VirtualProduction/Avalanche/Source/AvalancheModifiers/Public/Modifiers/AvaDynamicMeshConverterModifier.h, строка 153 · function

```
bool UAvaDynamicMeshConverterModifier::GetHideConvertedMesh() const
```

AST · строки 153–156

```
155 Возвращает bHideConvertedMesh
```

<a id="sym-842157"></a>

## UAvaDynamicMeshConverterModifier::SetUpdateInterval

Plugins/VirtualProduction/Avalanche/Source/AvalancheModifiers/Public/Modifiers/AvaDynamicMeshConverterModifier.h, строка 159 · prototype

```
void UAvaDynamicMeshConverterModifier::SetUpdateInterval(float InInterval)
```

[Разбор связанной реализации](symbols-0842.md#sym-841530)

<a id="sym-842158"></a>

## UAvaDynamicMeshConverterModifier::GetUpdateInterval

Plugins/VirtualProduction/Avalanche/Source/AvalancheModifiers/Public/Modifiers/AvaDynamicMeshConverterModifier.h, строка 162 · function

```
float UAvaDynamicMeshConverterModifier::GetUpdateInterval() const
```

AST · строки 162–165

```
164 Возвращает UpdateInterval
```

<a id="sym-842159"></a>

## UAvaDynamicMeshConverterModifier::PostEditChangeProperty

Plugins/VirtualProduction/Avalanche/Source/AvalancheModifiers/Public/Modifiers/AvaDynamicMeshConverterModifier.h, строка 170 · prototype

```
void UAvaDynamicMeshConverterModifier::PostEditChangeProperty(FPropertyChangedEvent & PropertyChangedEvent)
```

[Разбор связанной реализации](symbols-0842.md#sym-841520)

<a id="sym-842160"></a>

## UAvaDynamicMeshConverterModifier::ConvertToStaticMeshAsset

Plugins/VirtualProduction/Avalanche/Source/AvalancheModifiers/Public/Modifiers/AvaDynamicMeshConverterModifier.h, строка 173 · prototype

```
void UAvaDynamicMeshConverterModifier::ConvertToStaticMeshAsset()
```

[Разбор связанной реализации](symbols-0842.md#sym-841521)

Комментарий исходника

```
Export current dynamic mesh to static mesh asset
```

<a id="sym-842161"></a>

## UAvaDynamicMeshConverterModifier::OnModifierCDOSetup

Plugins/VirtualProduction/Avalanche/Source/AvalancheModifiers/Public/Modifiers/AvaDynamicMeshConverterModifier.h, строка 178 · prototype

```
void UAvaDynamicMeshConverterModifier::OnModifierCDOSetup(FActorModifierCoreMetadata & InMetadata)
```

[Разбор связанной реализации](symbols-0842.md#sym-841510)

Комментарий исходника

```
~ Begin UActorModifierCoreBase
```

<a id="sym-842162"></a>

## UAvaDynamicMeshConverterModifier::OnModifierAdded

Plugins/VirtualProduction/Avalanche/Source/AvalancheModifiers/Public/Modifiers/AvaDynamicMeshConverterModifier.h, строка 179 · prototype

```
void UAvaDynamicMeshConverterModifier::OnModifierAdded(EActorModifierCoreEnableReason InReason)
```

[Разбор связанной реализации](symbols-0842.md#sym-841512)

<a id="sym-842163"></a>

## UAvaDynamicMeshConverterModifier::OnModifierEnabled

Plugins/VirtualProduction/Avalanche/Source/AvalancheModifiers/Public/Modifiers/AvaDynamicMeshConverterModifier.h, строка 180 · prototype

```
void UAvaDynamicMeshConverterModifier::OnModifierEnabled(EActorModifierCoreEnableReason InReason)
```

[Разбор связанной реализации](symbols-0842.md#sym-841513)

<a id="sym-842164"></a>

## UAvaDynamicMeshConverterModifier::OnModifierDisabled

Plugins/VirtualProduction/Avalanche/Source/AvalancheModifiers/Public/Modifiers/AvaDynamicMeshConverterModifier.h, строка 181 · prototype

```
void UAvaDynamicMeshConverterModifier::OnModifierDisabled(EActorModifierCoreDisableReason InReason)
```

[Разбор связанной реализации](symbols-0842.md#sym-841514)

<a id="sym-842165"></a>

## UAvaDynamicMeshConverterModifier::RestorePreState

Plugins/VirtualProduction/Avalanche/Source/AvalancheModifiers/Public/Modifiers/AvaDynamicMeshConverterModifier.h, строка 182 · prototype

```
void UAvaDynamicMeshConverterModifier::RestorePreState()
```

[Разбор связанной реализации](symbols-0842.md#sym-841515)

<a id="sym-842166"></a>

## UAvaDynamicMeshConverterModifier::Apply

Plugins/VirtualProduction/Avalanche/Source/AvalancheModifiers/Public/Modifiers/AvaDynamicMeshConverterModifier.h, строка 183 · prototype

```
void UAvaDynamicMeshConverterModifier::Apply()
```

[Разбор связанной реализации](symbols-0842.md#sym-841519)

<a id="sym-842167"></a>

## UAvaDynamicMeshConverterModifier::OnModifierRemoved

Plugins/VirtualProduction/Avalanche/Source/AvalancheModifiers/Public/Modifiers/AvaDynamicMeshConverterModifier.h, строка 184 · prototype

```
void UAvaDynamicMeshConverterModifier::OnModifierRemoved(EActorModifierCoreDisableReason InReason)
```

[Разбор связанной реализации](symbols-0842.md#sym-841516)

<a id="sym-842168"></a>

## UAvaDynamicMeshConverterModifier::IsModifierDirtyable

Plugins/VirtualProduction/Avalanche/Source/AvalancheModifiers/Public/Modifiers/AvaDynamicMeshConverterModifier.h, строка 185 · prototype

```
bool UAvaDynamicMeshConverterModifier::IsModifierDirtyable() const
```

[Разбор связанной реализации](symbols-0842.md#sym-841517)

<a id="sym-842169"></a>

## UAvaDynamicMeshConverterModifier::OnSceneTreeTrackedActorChanged

Plugins/VirtualProduction/Avalanche/Source/AvalancheModifiers/Public/Modifiers/AvaDynamicMeshConverterModifier.h, строка 189 · function

```
void UAvaDynamicMeshConverterModifier::OnSceneTreeTrackedActorChanged(int32 InIdx,AActor * InPreviousActor,AActor * InNewActor)
```

AST · строки 189–189

```
189 Пустое тело функции.
```

<a id="sym-842170"></a>

## UAvaDynamicMeshConverterModifier::OnSceneTreeTrackedActorChildrenChanged

Plugins/VirtualProduction/Avalanche/Source/AvalancheModifiers/Public/Modifiers/AvaDynamicMeshConverterModifier.h, строка 190 · prototype

```
void UAvaDynamicMeshConverterModifier::OnSceneTreeTrackedActorChildrenChanged(int32 InIdx,const TSet<TWeakObjectPtr<AActor>> & InPreviousChildrenActors,const TSet<TWeakObjectPtr<AActor>> & InNewChildrenActors)
```

[Разбор связанной реализации](symbols-0842.md#sym-841518)

<a id="sym-842171"></a>

## UAvaDynamicMeshConverterModifier::OnSceneTreeTrackedActorDirectChildrenChanged

Plugins/VirtualProduction/Avalanche/Source/AvalancheModifiers/Public/Modifiers/AvaDynamicMeshConverterModifier.h, строка 191 · function

```
void UAvaDynamicMeshConverterModifier::OnSceneTreeTrackedActorDirectChildrenChanged(int32 InIdx,const TArray<TWeakObjectPtr<AActor>> & InPreviousChildrenActors,const TArray<TWeakObjectPtr<AActor>> & InNewChildrenActors)
```

AST · строки 191–191

```
191 Пустое тело функции.
```

<a id="sym-842172"></a>

## UAvaDynamicMeshConverterModifier::OnSceneTreeTrackedActorParentChanged

Plugins/VirtualProduction/Avalanche/Source/AvalancheModifiers/Public/Modifiers/AvaDynamicMeshConverterModifier.h, строка 192 · function

```
void UAvaDynamicMeshConverterModifier::OnSceneTreeTrackedActorParentChanged(int32 InIdx,const TArray<TWeakObjectPtr<AActor>> & InPreviousParentActor,const TArray<TWeakObjectPtr<AActor>> & InNewParentActor)
```

AST · строки 192–192

```
192 Пустое тело функции.
```

<a id="sym-842173"></a>

## UAvaDynamicMeshConverterModifier::OnSceneTreeTrackedActorRearranged

Plugins/VirtualProduction/Avalanche/Source/AvalancheModifiers/Public/Modifiers/AvaDynamicMeshConverterModifier.h, строка 193 · function

```
void UAvaDynamicMeshConverterModifier::OnSceneTreeTrackedActorRearranged(int32 InIdx,AActor * InRearrangedActor)
```

AST · строки 193–193

```
193 Пустое тело функции.
```

<a id="sym-842174"></a>

## UAvaDynamicMeshConverterModifier::OnRenderStateUpdated

Plugins/VirtualProduction/Avalanche/Source/AvalancheModifiers/Public/Modifiers/AvaDynamicMeshConverterModifier.h, строка 197 · prototype

```
void UAvaDynamicMeshConverterModifier::OnRenderStateUpdated(AActor * InActor,UActorComponent * InComponent)
```

[Разбор связанной реализации](symbols-0842.md#sym-841531)

Комментарий исходника

```
~ Begin IAvaRenderStateUpdateHandler
```

<a id="sym-842175"></a>

## UAvaDynamicMeshConverterModifier::OnActorVisibilityChanged

Plugins/VirtualProduction/Avalanche/Source/AvalancheModifiers/Public/Modifiers/AvaDynamicMeshConverterModifier.h, строка 198 · function

```
void UAvaDynamicMeshConverterModifier::OnActorVisibilityChanged(AActor * InActor)
```

AST · строки 198–198

```
198 Пустое тело функции.
```

<a id="sym-842176"></a>

## UAvaDynamicMeshConverterModifier::OnSourceActorChanged

Plugins/VirtualProduction/Avalanche/Source/AvalancheModifiers/Public/Modifiers/AvaDynamicMeshConverterModifier.h, строка 201 · prototype

```
void UAvaDynamicMeshConverterModifier::OnSourceActorChanged()
```

[Разбор связанной реализации](symbols-0842.md#sym-841532)

<a id="sym-842177"></a>

## UAvaDynamicMeshConverterModifier::ConvertComponents

Plugins/VirtualProduction/Avalanche/Source/AvalancheModifiers/Public/Modifiers/AvaDynamicMeshConverterModifier.h, строка 203 · prototype

```
bool UAvaDynamicMeshConverterModifier::ConvertComponents(TArray<TWeakObjectPtr<UMaterialInterface>> & OutMaterialsWeak)
```

[Разбор связанной реализации](symbols-0842.md#sym-841533)

<a id="sym-842178"></a>

## UAvaDynamicMeshConverterModifier::HasFlag

Plugins/VirtualProduction/Avalanche/Source/AvalancheModifiers/Public/Modifiers/AvaDynamicMeshConverterModifier.h, строка 204 · prototype

```
bool UAvaDynamicMeshConverterModifier::HasFlag(EAvaDynamicMeshConverterModifierType InFlag) const
```

[Разбор связанной реализации](symbols-0842.md#sym-841535)

<a id="sym-842179"></a>

## UAvaDynamicMeshConverterModifier::AddDynamicMeshComponent

Plugins/VirtualProduction/Avalanche/Source/AvalancheModifiers/Public/Modifiers/AvaDynamicMeshConverterModifier.h, строка 206 · prototype

```
void UAvaDynamicMeshConverterModifier::AddDynamicMeshComponent()
```

[Разбор связанной реализации](symbols-0842.md#sym-841536)

<a id="sym-842180"></a>

## UAvaDynamicMeshConverterModifier::RemoveDynamicMeshComponent

Plugins/VirtualProduction/Avalanche/Source/AvalancheModifiers/Public/Modifiers/AvaDynamicMeshConverterModifier.h, строка 207 · prototype

```
void UAvaDynamicMeshConverterModifier::RemoveDynamicMeshComponent()
```

[Разбор связанной реализации](symbols-0842.md#sym-841537)

<a id="sym-842181"></a>

## UAvaDynamicMeshConverterModifier::GetFilteredActors

Plugins/VirtualProduction/Avalanche/Source/AvalancheModifiers/Public/Modifiers/AvaDynamicMeshConverterModifier.h, строка 209 · prototype

```
void UAvaDynamicMeshConverterModifier::GetFilteredActors(TArray<AActor * > & OutActors) const
```

[Разбор связанной реализации](symbols-0842.md#sym-841538)

<a id="sym-842182"></a>

## UAvaExtrudeModifier::SetDepth

Plugins/VirtualProduction/Avalanche/Source/AvalancheModifiers/Public/Modifiers/AvaExtrudeModifier.h, строка 27 · prototype

```
void UAvaExtrudeModifier::SetDepth(float InDepth)
```

[Разбор связанной реализации](symbols-0842.md#sym-841545)

<a id="sym-842183"></a>

## UAvaExtrudeModifier::GetDepth

Plugins/VirtualProduction/Avalanche/Source/AvalancheModifiers/Public/Modifiers/AvaExtrudeModifier.h, строка 30 · function

```
float UAvaExtrudeModifier::GetDepth() const
```

AST · строки 30–33

```
32 Возвращает Depth
```

<a id="sym-842184"></a>

## UAvaExtrudeModifier::SetCloseBack

Plugins/VirtualProduction/Avalanche/Source/AvalancheModifiers/Public/Modifiers/AvaExtrudeModifier.h, строка 36 · prototype

```
void UAvaExtrudeModifier::SetCloseBack(bool bInCloseBack)
```

[Разбор связанной реализации](symbols-0842.md#sym-841547)

<a id="sym-842185"></a>

## UAvaExtrudeModifier::GetCloseBack

Plugins/VirtualProduction/Avalanche/Source/AvalancheModifiers/Public/Modifiers/AvaExtrudeModifier.h, строка 39 · function

```
bool UAvaExtrudeModifier::GetCloseBack() const
```

AST · строки 39–42

```
41 Возвращает bCloseBack
```

<a id="sym-842186"></a>

## UAvaExtrudeModifier::SetExtrudeMode

Plugins/VirtualProduction/Avalanche/Source/AvalancheModifiers/Public/Modifiers/AvaExtrudeModifier.h, строка 45 · prototype

```
void UAvaExtrudeModifier::SetExtrudeMode(EAvaExtrudeMode InExtrudeMode)
```

[Разбор связанной реализации](symbols-0842.md#sym-841549)

<a id="sym-842187"></a>

## UAvaExtrudeModifier::GetExtrudeMode

Plugins/VirtualProduction/Avalanche/Source/AvalancheModifiers/Public/Modifiers/AvaExtrudeModifier.h, строка 48 · function

```
EAvaExtrudeMode UAvaExtrudeModifier::GetExtrudeMode() const
```

AST · строки 48–51

```
50 Возвращает ExtrudeMode
```

<a id="sym-842188"></a>

## UAvaExtrudeModifier::Serialize

Plugins/VirtualProduction/Avalanche/Source/AvalancheModifiers/Public/Modifiers/AvaExtrudeModifier.h, строка 55 · prototype

```
void UAvaExtrudeModifier::Serialize(FArchive & InArchive)
```

[Разбор связанной реализации](symbols-0842.md#sym-841552)

Комментарий исходника

```
~ Begin UObject
```

<a id="sym-842189"></a>

## UAvaExtrudeModifier::PostEditChangeProperty

Plugins/VirtualProduction/Avalanche/Source/AvalancheModifiers/Public/Modifiers/AvaExtrudeModifier.h, строка 57 · prototype

```
void UAvaExtrudeModifier::PostEditChangeProperty(FPropertyChangedEvent & PropertyChangedEvent)
```

[Разбор связанной реализации](symbols-0842.md#sym-841553)

<a id="sym-842190"></a>

## UAvaExtrudeModifier::OnModifierCDOSetup

Plugins/VirtualProduction/Avalanche/Source/AvalancheModifiers/Public/Modifiers/AvaExtrudeModifier.h, строка 62 · prototype

```
void UAvaExtrudeModifier::OnModifierCDOSetup(FActorModifierCoreMetadata & InMetadata)
```

[Разбор связанной реализации](symbols-0842.md#sym-841539)

Комментарий исходника

```
~ Begin UActorModifierCoreBase
```

<a id="sym-842191"></a>

## UAvaExtrudeModifier::Apply

Plugins/VirtualProduction/Avalanche/Source/AvalancheModifiers/Public/Modifiers/AvaExtrudeModifier.h, строка 63 · prototype

```
void UAvaExtrudeModifier::Apply()
```

[Разбор связанной реализации](symbols-0842.md#sym-841542)

<a id="sym-842192"></a>

## UAvaExtrudeModifier::OnDepthChanged

Plugins/VirtualProduction/Avalanche/Source/AvalancheModifiers/Public/Modifiers/AvaExtrudeModifier.h, строка 66 · prototype

```
void UAvaExtrudeModifier::OnDepthChanged()
```

[Разбор связанной реализации](symbols-0842.md#sym-841546)

<a id="sym-842193"></a>

## UAvaExtrudeModifier::OnCloseBackChanged

Plugins/VirtualProduction/Avalanche/Source/AvalancheModifiers/Public/Modifiers/AvaExtrudeModifier.h, строка 67 · prototype

```
void UAvaExtrudeModifier::OnCloseBackChanged()
```

[Разбор связанной реализации](symbols-0842.md#sym-841548)

<a id="sym-842194"></a>

## UAvaExtrudeModifier::OnExtrudeModeChanged

Plugins/VirtualProduction/Avalanche/Source/AvalancheModifiers/Public/Modifiers/AvaExtrudeModifier.h, строка 68 · prototype

```
void UAvaExtrudeModifier::OnExtrudeModeChanged()
```

[Разбор связанной реализации](symbols-0842.md#sym-841550)

<a id="sym-842195"></a>

## UAvaExtrudeModifier::GetExtrudeDirection

Plugins/VirtualProduction/Avalanche/Source/AvalancheModifiers/Public/Modifiers/AvaExtrudeModifier.h, строка 69 · prototype

```
FVector UAvaExtrudeModifier::GetExtrudeDirection() const
```

[Разбор связанной реализации](symbols-0842.md#sym-841551)

<a id="sym-842196"></a>

## UAvaGeometryBaseModifier::FindOrCreatePolygroupLayer

Plugins/VirtualProduction/Avalanche/Source/AvalancheModifiers/Public/Modifiers/AvaGeometryBaseModifier.h, строка 25 · prototype

```
UE::Geometry::FDynamicMeshPolygroupAttribute * UAvaGeometryBaseModifier::FindOrCreatePolygroupLayer(UE::Geometry::FDynamicMesh3 & EditMesh,const FName & InLayerName,TArray<int32> * GroupTriangles=nullptr)
```

Комментарий исходника

```
Get polygroup layer by name
```

<a id="sym-842197"></a>

## UAvaGeometryBaseModifier::OnModifierCDOSetup

Plugins/VirtualProduction/Avalanche/Source/AvalancheModifiers/Public/Modifiers/AvaGeometryBaseModifier.h, строка 29 · prototype

```
void UAvaGeometryBaseModifier::OnModifierCDOSetup(FActorModifierCoreMetadata & InMetadata)
```

[Разбор связанной реализации](symbols-0842.md#sym-841554)

Комментарий исходника

```
~ Begin UActorModifierCoreBase
```

<a id="sym-842198"></a>

## UAvaGeometryBaseModifier::IsModifierReady

Plugins/VirtualProduction/Avalanche/Source/AvalancheModifiers/Public/Modifiers/AvaGeometryBaseModifier.h, строка 30 · prototype

```
bool UAvaGeometryBaseModifier::IsModifierReady() const
```

[Разбор связанной реализации](symbols-0842.md#sym-841556)

<a id="sym-842199"></a>

## UAvaGeometryBaseModifier::SavePreState

Plugins/VirtualProduction/Avalanche/Source/AvalancheModifiers/Public/Modifiers/AvaGeometryBaseModifier.h, строка 31 · prototype

```
void UAvaGeometryBaseModifier::SavePreState()
```

[Разбор связанной реализации](symbols-0842.md#sym-841557)

<a id="sym-842200"></a>

## UAvaGeometryBaseModifier::RestorePreState

Plugins/VirtualProduction/Avalanche/Source/AvalancheModifiers/Public/Modifiers/AvaGeometryBaseModifier.h, строка 32 · prototype

```
void UAvaGeometryBaseModifier::RestorePreState()
```

[Разбор связанной реализации](symbols-0842.md#sym-841559)

<a id="sym-842201"></a>

## UAvaGeometryBaseModifier::OnModifierEnabled

Plugins/VirtualProduction/Avalanche/Source/AvalancheModifiers/Public/Modifiers/AvaGeometryBaseModifier.h, строка 33 · prototype

```
void UAvaGeometryBaseModifier::OnModifierEnabled(EActorModifierCoreEnableReason InReason)
```

[Разбор связанной реализации](symbols-0842.md#sym-841560)

<a id="sym-842202"></a>

## UAvaGeometryBaseModifier::OnModifierDisabled

Plugins/VirtualProduction/Avalanche/Source/AvalancheModifiers/Public/Modifiers/AvaGeometryBaseModifier.h, строка 34 · prototype

```
void UAvaGeometryBaseModifier::OnModifierDisabled(EActorModifierCoreDisableReason InReason)
```

[Разбор связанной реализации](symbols-0842.md#sym-841561)

<a id="sym-842203"></a>

## UAvaGeometryBaseModifier::OnMeshChanged

Plugins/VirtualProduction/Avalanche/Source/AvalancheModifiers/Public/Modifiers/AvaGeometryBaseModifier.h, строка 37 · prototype

```
void UAvaGeometryBaseModifier::OnMeshChanged()
```

[Разбор связанной реализации](symbols-0842.md#sym-841562)

<a id="sym-842204"></a>

## UAvaGeometryBaseModifier::GetMeshComponent

Plugins/VirtualProduction/Avalanche/Source/AvalancheModifiers/Public/Modifiers/AvaGeometryBaseModifier.h, строка 40 · prototype

```
UDynamicMeshComponent * UAvaGeometryBaseModifier::GetMeshComponent() const
```

[Разбор связанной реализации](symbols-0842.md#sym-841563)

Комментарий исходника

```
Gets the cached dynamic mesh component. If null, find the first attached and caches it
```

<a id="sym-842205"></a>

## UAvaGeometryBaseModifier::GetMeshObject

Plugins/VirtualProduction/Avalanche/Source/AvalancheModifiers/Public/Modifiers/AvaGeometryBaseModifier.h, строка 43 · prototype

```
UDynamicMesh * UAvaGeometryBaseModifier::GetMeshObject() const
```

[Разбор связанной реализации](symbols-0842.md#sym-841564)

Комментарий исходника

```
Gets the dynamic mesh object from the cached mesh component
```

<a id="sym-842206"></a>

## UAvaGeometryBaseModifier::IsMeshValid

Plugins/VirtualProduction/Avalanche/Source/AvalancheModifiers/Public/Modifiers/AvaGeometryBaseModifier.h, строка 46 · prototype

```
bool UAvaGeometryBaseModifier::IsMeshValid() const
```

[Разбор связанной реализации](symbols-0842.md#sym-841565)

Комментарий исходника

```
Checks if the dynamic mesh component is valid
```

<a id="sym-842207"></a>

## UAvaGeometryBaseModifier::GetMeshBounds

Plugins/VirtualProduction/Avalanche/Source/AvalancheModifiers/Public/Modifiers/AvaGeometryBaseModifier.h, строка 49 · prototype

```
FBox UAvaGeometryBaseModifier::GetMeshBounds() const
```

[Разбор связанной реализации](symbols-0842.md#sym-841566)

Комментарий исходника

```
Get dynamic mesh bounds
```

<a id="sym-842208"></a>

## UAvaGlobalOpacityModifier::UAvaGlobalOpacityModifier

Plugins/VirtualProduction/Avalanche/Source/AvalancheModifiers/Public/Modifiers/AvaGlobalOpacityModifier.h, строка 18 · prototype

```
UAvaGlobalOpacityModifier::UAvaGlobalOpacityModifier()
```

[Разбор связанной реализации](symbols-0842.md#sym-841569)

<a id="sym-842209"></a>

## UAvaGlobalOpacityModifier::SetGlobalOpacity

Plugins/VirtualProduction/Avalanche/Source/AvalancheModifiers/Public/Modifiers/AvaGlobalOpacityModifier.h, строка 21 · prototype

```
void UAvaGlobalOpacityModifier::SetGlobalOpacity(float InOpacity)
```

[Разбор связанной реализации](symbols-0842.md#sym-841571)

<a id="sym-842210"></a>

## UAvaGlobalOpacityModifier::GetGlobalOpacity

Plugins/VirtualProduction/Avalanche/Source/AvalancheModifiers/Public/Modifiers/AvaGlobalOpacityModifier.h, строка 24 · function

```
float UAvaGlobalOpacityModifier::GetGlobalOpacity() const
```

AST · строки 24–27

```
26 Возвращает GlobalOpacity
```

<a id="sym-842211"></a>

## UAvaGlobalOpacityModifier::PostEditChangeProperty

Plugins/VirtualProduction/Avalanche/Source/AvalancheModifiers/Public/Modifiers/AvaGlobalOpacityModifier.h, строка 32 · prototype

```
void UAvaGlobalOpacityModifier::PostEditChangeProperty(FPropertyChangedEvent & PropertyChangedEvent)
```

[Разбор связанной реализации](symbols-0842.md#sym-841570)

<a id="sym-842212"></a>

## UAvaGlobalOpacityModifier::Apply

Plugins/VirtualProduction/Avalanche/Source/AvalancheModifiers/Public/Modifiers/AvaGlobalOpacityModifier.h, строка 37 · prototype

```
void UAvaGlobalOpacityModifier::Apply()
```

[Разбор связанной реализации](symbols-0842.md#sym-841577)

Комментарий исходника

```
~ Begin UActorModifierCoreBase
```

<a id="sym-842213"></a>

## UAvaGlobalOpacityModifier::OnModifierCDOSetup

Plugins/VirtualProduction/Avalanche/Source/AvalancheModifiers/Public/Modifiers/AvaGlobalOpacityModifier.h, строка 38 · prototype

```
void UAvaGlobalOpacityModifier::OnModifierCDOSetup(FActorModifierCoreMetadata & InMetadata)
```

[Разбор связанной реализации](symbols-0842.md#sym-841576)

<a id="sym-842214"></a>

## UAvaGlobalOpacityModifier::OnGlobalOpacityChanged

Plugins/VirtualProduction/Avalanche/Source/AvalancheModifiers/Public/Modifiers/AvaGlobalOpacityModifier.h, строка 41 · prototype

```
void UAvaGlobalOpacityModifier::OnGlobalOpacityChanged()
```

[Разбор связанной реализации](symbols-0842.md#sym-841572)

<a id="sym-842215"></a>

## UAvaGlobalOpacityModifier::OnActorMaterialAdded

Plugins/VirtualProduction/Avalanche/Source/AvalancheModifiers/Public/Modifiers/AvaGlobalOpacityModifier.h, строка 43 · prototype

```
void UAvaGlobalOpacityModifier::OnActorMaterialAdded(UMaterialInstanceDynamic * InAdded)
```

[Разбор связанной реализации](symbols-0842.md#sym-841573)

<a id="sym-842216"></a>

## UAvaGlobalOpacityModifier::OnActorMaterialRemoved

Plugins/VirtualProduction/Avalanche/Source/AvalancheModifiers/Public/Modifiers/AvaGlobalOpacityModifier.h, строка 44 · prototype

```
void UAvaGlobalOpacityModifier::OnActorMaterialRemoved(UMaterialInstanceDynamic * InRemoved)
```

[Разбор связанной реализации](symbols-0842.md#sym-841574)

<a id="sym-842217"></a>

## UAvaGlobalOpacityModifier::OnDynamicMaterialValueChanged

Plugins/VirtualProduction/Avalanche/Source/AvalancheModifiers/Public/Modifiers/AvaGlobalOpacityModifier.h, строка 45 · prototype

```
void UAvaGlobalOpacityModifier::OnDynamicMaterialValueChanged(UDMMaterialComponent * InComponent,UDMMaterialComponent * InSource,EDMUpdateType InUpdateType)
```

[Разбор связанной реализации](symbols-0842.md#sym-841575)

<a id="sym-842218"></a>

## UAvaHideEmptyModifier::SetContainerActor

Plugins/VirtualProduction/Avalanche/Source/AvalancheModifiers/Public/Modifiers/AvaHideEmptyModifier.h, строка 17 · function

```
void UAvaHideEmptyModifier::SetContainerActor(AActor * InActor)
```

Передаёт управление SetContainerActorWeak с аргументами InActor. Сам вызов записан как отдельная инструкция.

AST · строки 17–20

```
19 Вызывает SetContainerActorWeak(InActor)
```

<a id="sym-842219"></a>

## UAvaHideEmptyModifier::GetContainerActor

Plugins/VirtualProduction/Avalanche/Source/AvalancheModifiers/Public/Modifiers/AvaHideEmptyModifier.h, строка 23 · function

```
AActor * UAvaHideEmptyModifier::GetContainerActor() const
```

Возвращает результат ContainerActorWeak.Get без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 23–26

```
25 Возвращает ContainerActorWeak.Get()
```

<a id="sym-842220"></a>

## UAvaHideEmptyModifier::SetContainerActorWeak

Plugins/VirtualProduction/Avalanche/Source/AvalancheModifiers/Public/Modifiers/AvaHideEmptyModifier.h, строка 28 · prototype

```
void UAvaHideEmptyModifier::SetContainerActorWeak(TWeakObjectPtr<AActor> InContainer)
```

[Разбор связанной реализации](symbols-0842.md#sym-841587)

<a id="sym-842221"></a>

## UAvaHideEmptyModifier::GetContainerActorWeak

Plugins/VirtualProduction/Avalanche/Source/AvalancheModifiers/Public/Modifiers/AvaHideEmptyModifier.h, строка 29 · function

```
TWeakObjectPtr<AActor> UAvaHideEmptyModifier::GetContainerActorWeak() const
```

AST · строки 29–32

```
31 Возвращает ContainerActorWeak
```

<a id="sym-842222"></a>

## UAvaHideEmptyModifier::SetInvertVisibility

Plugins/VirtualProduction/Avalanche/Source/AvalancheModifiers/Public/Modifiers/AvaHideEmptyModifier.h, строка 35 · prototype

```
void UAvaHideEmptyModifier::SetInvertVisibility(bool bInInvert)
```

[Разбор связанной реализации](symbols-0842.md#sym-841588)

<a id="sym-842223"></a>

## UAvaHideEmptyModifier::GetInvertVisibility

Plugins/VirtualProduction/Avalanche/Source/AvalancheModifiers/Public/Modifiers/AvaHideEmptyModifier.h, строка 38 · function

```
bool UAvaHideEmptyModifier::GetInvertVisibility() const
```

AST · строки 38–41

```
40 Возвращает bInvertVisibility
```

<a id="sym-842224"></a>

## UAvaHideEmptyModifier::PostEditChangeProperty

Plugins/VirtualProduction/Avalanche/Source/AvalancheModifiers/Public/Modifiers/AvaHideEmptyModifier.h, строка 46 · prototype

```
void UAvaHideEmptyModifier::PostEditChangeProperty(FPropertyChangedEvent & PropertyChangedEvent)
```

[Разбор связанной реализации](symbols-0842.md#sym-841586)

<a id="sym-842225"></a>

## UAvaHideEmptyModifier::OnModifierCDOSetup

Plugins/VirtualProduction/Avalanche/Source/AvalancheModifiers/Public/Modifiers/AvaHideEmptyModifier.h, строка 51 · prototype

```
void UAvaHideEmptyModifier::OnModifierCDOSetup(FActorModifierCoreMetadata & InMetadata)
```

[Разбор связанной реализации](symbols-0842.md#sym-841578)

Комментарий исходника

```
~ Begin UActorModifierCoreBase
```

<a id="sym-842226"></a>

## UAvaHideEmptyModifier::OnModifierAdded

Plugins/VirtualProduction/Avalanche/Source/AvalancheModifiers/Public/Modifiers/AvaHideEmptyModifier.h, строка 52 · prototype

```
void UAvaHideEmptyModifier::OnModifierAdded(EActorModifierCoreEnableReason InReason)
```

[Разбор связанной реализации](symbols-0842.md#sym-841580)

<a id="sym-842227"></a>

## UAvaHideEmptyModifier::OnModifierEnabled

Plugins/VirtualProduction/Avalanche/Source/AvalancheModifiers/Public/Modifiers/AvaHideEmptyModifier.h, строка 53 · prototype

```
void UAvaHideEmptyModifier::OnModifierEnabled(EActorModifierCoreEnableReason InReason)
```

[Разбор связанной реализации](symbols-0842.md#sym-841581)

<a id="sym-842228"></a>

## UAvaHideEmptyModifier::Apply

Plugins/VirtualProduction/Avalanche/Source/AvalancheModifiers/Public/Modifiers/AvaHideEmptyModifier.h, строка 54 · prototype

```
void UAvaHideEmptyModifier::Apply()
```

[Разбор связанной реализации](symbols-0842.md#sym-841582)

<a id="sym-842229"></a>

## UAvaHideEmptyModifier::OnModifierDisabled

Plugins/VirtualProduction/Avalanche/Source/AvalancheModifiers/Public/Modifiers/AvaHideEmptyModifier.h, строка 55 · prototype

```
void UAvaHideEmptyModifier::OnModifierDisabled(EActorModifierCoreDisableReason InReason)
```

[Разбор связанной реализации](symbols-0842.md#sym-841584)

<a id="sym-842230"></a>

## UAvaHideEmptyModifier::OnModifiedActorTransformed

Plugins/VirtualProduction/Avalanche/Source/AvalancheModifiers/Public/Modifiers/AvaHideEmptyModifier.h, строка 56 · prototype

```
void UAvaHideEmptyModifier::OnModifiedActorTransformed()
```

[Разбор связанной реализации](symbols-0842.md#sym-841585)

<a id="sym-842231"></a>

## UAvaHideEmptyModifier::OnTextChanged

Plugins/VirtualProduction/Avalanche/Source/AvalancheModifiers/Public/Modifiers/AvaHideEmptyModifier.h, строка 59 · prototype

```
void UAvaHideEmptyModifier::OnTextChanged()
```

[Разбор связанной реализации](symbols-0842.md#sym-841589)

<a id="sym-842232"></a>

## UAvaHideEmptyModifier::OnContainerActorChanged

Plugins/VirtualProduction/Avalanche/Source/AvalancheModifiers/Public/Modifiers/AvaHideEmptyModifier.h, строка 60 · prototype

```
void UAvaHideEmptyModifier::OnContainerActorChanged()
```

[Разбор связанной реализации](symbols-0842.md#sym-841590)

<a id="sym-842233"></a>

## UAvaHideEmptyModifier::OnInvertVisibilityChanged

Plugins/VirtualProduction/Avalanche/Source/AvalancheModifiers/Public/Modifiers/AvaHideEmptyModifier.h, строка 61 · prototype

```
void UAvaHideEmptyModifier::OnInvertVisibilityChanged()
```

[Разбор связанной реализации](symbols-0842.md#sym-841591)

<a id="sym-842234"></a>

## UAvaHideEmptyModifier::OnSceneTreeTrackedActorChanged

Plugins/VirtualProduction/Avalanche/Source/AvalancheModifiers/Public/Modifiers/AvaHideEmptyModifier.h, строка 64 · prototype

```
void UAvaHideEmptyModifier::OnSceneTreeTrackedActorChanged(int32 InIdx,AActor * InPreviousActor,AActor * InNewActor)
```

[Разбор связанной реализации](symbols-0842.md#sym-841592)

Комментарий исходника

```
~ Begin IAvaSceneTreeUpdateModifierExtension
```

<a id="sym-842235"></a>

## UAvaHideEmptyModifier::OnSceneTreeTrackedActorDirectChildrenChanged

Plugins/VirtualProduction/Avalanche/Source/AvalancheModifiers/Public/Modifiers/AvaHideEmptyModifier.h, строка 65 · prototype

```
void UAvaHideEmptyModifier::OnSceneTreeTrackedActorDirectChildrenChanged(int32 InIdx,const TArray<TWeakObjectPtr<AActor>> & InPreviousChildrenActors,const TArray<TWeakObjectPtr<AActor>> & InNewChildrenActors)
```

[Разбор связанной реализации](symbols-0842.md#sym-841593)

<a id="sym-842236"></a>

## FAvaMaterialParameterMap::FAvaMaterialParameterMap

Plugins/VirtualProduction/Avalanche/Source/AvalancheModifiers/Public/Modifiers/AvaMaterialParameterModifier.h, строка 57 · prototype

```
PRAGMA_DISABLE_DEPRECATION_WARNINGS FAvaMaterialParameterMap::FAvaMaterialParameterMap()
```

Явное объявление · строки 57–57

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-842237"></a>

## FAvaMaterialParameterMap::FAvaMaterialParameterMap

Plugins/VirtualProduction/Avalanche/Source/AvalancheModifiers/Public/Modifiers/AvaMaterialParameterModifier.h, строка 58 · prototype

```
FAvaMaterialParameterMap::FAvaMaterialParameterMap(const FAvaMaterialParameterMap &)
```

Явное объявление · строки 58–58

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-842238"></a>

## FAvaMaterialParameterMap::FAvaMaterialParameterMap

Plugins/VirtualProduction/Avalanche/Source/AvalancheModifiers/Public/Modifiers/AvaMaterialParameterModifier.h, строка 59 · prototype

```
FAvaMaterialParameterMap::FAvaMaterialParameterMap(FAvaMaterialParameterMap &&)
```

Явное объявление · строки 59–59

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-842239"></a>

## FAvaMaterialParameterMap::operator =

Plugins/VirtualProduction/Avalanche/Source/AvalancheModifiers/Public/Modifiers/AvaMaterialParameterModifier.h, строка 60 · prototype

```
FAvaMaterialParameterMap & FAvaMaterialParameterMap::operator =(const FAvaMaterialParameterMap &)
```

Явное объявление · строки 60–60

```
Оператор задан по умолчанию. Компилятор формирует соответствующую специальную операцию для полей и базовых классов по правилам C++.
```

<a id="sym-842240"></a>

## FAvaMaterialParameterMap::operator =

Plugins/VirtualProduction/Avalanche/Source/AvalancheModifiers/Public/Modifiers/AvaMaterialParameterModifier.h, строка 61 · prototype

```
FAvaMaterialParameterMap & FAvaMaterialParameterMap::operator =(FAvaMaterialParameterMap &&)
```

Явное объявление · строки 61–61

```
Оператор задан по умолчанию. Компилятор формирует соответствующую специальную операцию для полей и базовых классов по правилам C++.
```

<a id="sym-842241"></a>

## FAvaMaterialParameterMap::MatchKeys

Plugins/VirtualProduction/Avalanche/Source/AvalancheModifiers/Public/Modifiers/AvaMaterialParameterModifier.h, строка 65 · prototype

```
PRAGMA_ENABLE_DEPRECATION_WARNINGS void FAvaMaterialParameterMap::MatchKeys(const FAvaMaterialParameterMap & InParameterMap)
```

[Разбор связанной реализации](symbols-0842.md#sym-841595)

Комментарий исходника

```
Matches the input parameter key map and removes all unused keys, does not touch current values
```

<a id="sym-842242"></a>

## FAvaMaterialParameterMap::PushParametersTo

Plugins/VirtualProduction/Avalanche/Source/AvalancheModifiers/Public/Modifiers/AvaMaterialParameterModifier.h, строка 68 · prototype

```
void FAvaMaterialParameterMap::PushParametersTo(UMaterialInstanceDynamic * InMaterial)
```

[Разбор связанной реализации](symbols-0842.md#sym-841596)

Комментарий исходника

```
Apply our parameters to this Material Designer Instance
```

<a id="sym-842243"></a>

## FAvaMaterialParameterMap::PullParametersFrom

Plugins/VirtualProduction/Avalanche/Source/AvalancheModifiers/Public/Modifiers/AvaMaterialParameterModifier.h, строка 71 · prototype

```
void FAvaMaterialParameterMap::PullParametersFrom(UMaterialInstanceDynamic * InMaterial)
```

[Разбор связанной реализации](symbols-0842.md#sym-841597)

Комментарий исходника

```
Read parameters from this Material Designer Instance and save them here.
```

<a id="sym-842244"></a>

## FAvaMaterialParameterMap::FindScalarParameter

Plugins/VirtualProduction/Avalanche/Source/AvalancheModifiers/Public/Modifiers/AvaMaterialParameterModifier.h, строка 74 · prototype

```
const FAvaMaterialParameterMapScalar * FAvaMaterialParameterMap::FindScalarParameter(FName InParameterName) const
```

[Разбор связанной реализации](symbols-0842.md#sym-841598)

Комментарий исходника

```
Returns the scalar parameter struct with the given name.
```

<a id="sym-842245"></a>

## FAvaMaterialParameterMap::FindScalarParameter

Plugins/VirtualProduction/Avalanche/Source/AvalancheModifiers/Public/Modifiers/AvaMaterialParameterModifier.h, строка 77 · prototype

```
FAvaMaterialParameterMapScalar * FAvaMaterialParameterMap::FindScalarParameter(FName InParameterName,bool bInCreateIfMissing=false)
```

[Разбор связанной реализации](symbols-0842.md#sym-841599)

Комментарий исходника

```
Returns the scalar parameter struct with the given name, potentially creating it if it doesn't exist.
```

<a id="sym-842246"></a>

## FAvaMaterialParameterMap::FindVectorParameter

Plugins/VirtualProduction/Avalanche/Source/AvalancheModifiers/Public/Modifiers/AvaMaterialParameterModifier.h, строка 80 · prototype

```
const FAvaMaterialParameterMapVector * FAvaMaterialParameterMap::FindVectorParameter(FName InParameterName) const
```

[Разбор связанной реализации](symbols-0842.md#sym-841600)

Комментарий исходника

```
Returns the vector parameter struct with the given name.
```

<a id="sym-842247"></a>

## FAvaMaterialParameterMap::FindVectorParameter

Plugins/VirtualProduction/Avalanche/Source/AvalancheModifiers/Public/Modifiers/AvaMaterialParameterModifier.h, строка 83 · prototype

```
FAvaMaterialParameterMapVector * FAvaMaterialParameterMap::FindVectorParameter(FName InParameterName,bool bInCreateIfMissing=false)
```

[Разбор связанной реализации](symbols-0842.md#sym-841601)

Комментарий исходника

```
Returns the vector parameter struct with the given name, potentially creating it if it doesn't exist.
```

<a id="sym-842248"></a>

## FAvaMaterialParameterMap::FindTextureParameter

Plugins/VirtualProduction/Avalanche/Source/AvalancheModifiers/Public/Modifiers/AvaMaterialParameterModifier.h, строка 86 · prototype

```
const FAvaMaterialParameterMapTexture * FAvaMaterialParameterMap::FindTextureParameter(FName InParameterName) const
```

[Разбор связанной реализации](symbols-0842.md#sym-841602)

Комментарий исходника

```
Returns the texture parameter struct with the given name.
```

<a id="sym-842249"></a>

## FAvaMaterialParameterMap::FindTextureParameter

Plugins/VirtualProduction/Avalanche/Source/AvalancheModifiers/Public/Modifiers/AvaMaterialParameterModifier.h, строка 89 · prototype

```
FAvaMaterialParameterMapTexture * FAvaMaterialParameterMap::FindTextureParameter(FName InParameterName,bool bInCreateIfMissing=false)
```

[Разбор связанной реализации](symbols-0842.md#sym-841603)

Комментарий исходника

```
Returns the texture parameter struct with the given name, potentially creating it if it doesn't exist.
```

<a id="sym-842250"></a>

## FAvaMaterialParameterMap::UpdateDeprecatedParameterProperties

Plugins/VirtualProduction/Avalanche/Source/AvalancheModifiers/Public/Modifiers/AvaMaterialParameterModifier.h, строка 93 · prototype

```
void FAvaMaterialParameterMap::UpdateDeprecatedParameterProperties()
```

[Разбор связанной реализации](symbols-0842.md#sym-841604)

<a id="sym-842251"></a>

## UAvaMaterialParameterModifier::UAvaMaterialParameterModifier

Plugins/VirtualProduction/Avalanche/Source/AvalancheModifiers/Public/Modifiers/AvaMaterialParameterModifier.h, строка 130 · prototype

```
UAvaMaterialParameterModifier::UAvaMaterialParameterModifier()
```

[Разбор связанной реализации](symbols-0842.md#sym-841605)

<a id="sym-842252"></a>

## UAvaMaterialParameterModifier::SetMaterialParameters

Plugins/VirtualProduction/Avalanche/Source/AvalancheModifiers/Public/Modifiers/AvaMaterialParameterModifier.h, строка 133 · prototype

```
void UAvaMaterialParameterModifier::SetMaterialParameters(const FAvaMaterialParameterMap & InParameterMap)
```

[Разбор связанной реализации](symbols-0842.md#sym-841621)

<a id="sym-842253"></a>

## UAvaMaterialParameterModifier::GetMaterialParameters

Plugins/VirtualProduction/Avalanche/Source/AvalancheModifiers/Public/Modifiers/AvaMaterialParameterModifier.h, строка 136 · function

```
const FAvaMaterialParameterMap & UAvaMaterialParameterModifier::GetMaterialParameters() const
```

Границы Ctags · строки 136–139

```
138 Возвращает MaterialParameters
```

<a id="sym-842254"></a>

## UAvaMaterialParameterModifier::SetUpdateChildren

Plugins/VirtualProduction/Avalanche/Source/AvalancheModifiers/Public/Modifiers/AvaMaterialParameterModifier.h, строка 142 · prototype

```
void UAvaMaterialParameterModifier::SetUpdateChildren(bool bInUpdateChildren)
```

[Разбор связанной реализации](symbols-0842.md#sym-841622)

<a id="sym-842255"></a>

## UAvaMaterialParameterModifier::GetUpdateChildren

Plugins/VirtualProduction/Avalanche/Source/AvalancheModifiers/Public/Modifiers/AvaMaterialParameterModifier.h, строка 145 · function

```
bool UAvaMaterialParameterModifier::GetUpdateChildren() const
```

AST · строки 145–148

```
147 Возвращает bUpdateChildren
```

<a id="sym-842256"></a>

## UAvaMaterialParameterModifier::PostEditChangeProperty

Plugins/VirtualProduction/Avalanche/Source/AvalancheModifiers/Public/Modifiers/AvaMaterialParameterModifier.h, строка 153 · prototype

```
void UAvaMaterialParameterModifier::PostEditChangeProperty(FPropertyChangedEvent & PropertyChangedEvent)
```

[Разбор связанной реализации](symbols-0842.md#sym-841615)

<a id="sym-842257"></a>

## UAvaMaterialParameterModifier::PostLoad

Plugins/VirtualProduction/Avalanche/Source/AvalancheModifiers/Public/Modifiers/AvaMaterialParameterModifier.h, строка 154 · prototype

```
void UAvaMaterialParameterModifier::PostLoad()
```

[Разбор связанной реализации](symbols-0842.md#sym-841619)

<a id="sym-842258"></a>

## UAvaMaterialParameterModifier::OnModifierCDOSetup

Plugins/VirtualProduction/Avalanche/Source/AvalancheModifiers/Public/Modifiers/AvaMaterialParameterModifier.h, строка 159 · prototype

```
void UAvaMaterialParameterModifier::OnModifierCDOSetup(FActorModifierCoreMetadata & InMetadata)
```

[Разбор связанной реализации](symbols-0842.md#sym-841606)

Комментарий исходника

```
~ Begin UActorModifierCoreBase
```

<a id="sym-842259"></a>

## UAvaMaterialParameterModifier::OnModifierEnabled

Plugins/VirtualProduction/Avalanche/Source/AvalancheModifiers/Public/Modifiers/AvaMaterialParameterModifier.h, строка 160 · prototype

```
void UAvaMaterialParameterModifier::OnModifierEnabled(EActorModifierCoreEnableReason InReason)
```

[Разбор связанной реализации](symbols-0842.md#sym-841609)

<a id="sym-842260"></a>

## UAvaMaterialParameterModifier::OnModifierDisabled

Plugins/VirtualProduction/Avalanche/Source/AvalancheModifiers/Public/Modifiers/AvaMaterialParameterModifier.h, строка 161 · prototype

```
void UAvaMaterialParameterModifier::OnModifierDisabled(EActorModifierCoreDisableReason InReason)
```

[Разбор связанной реализации](symbols-0842.md#sym-841610)

<a id="sym-842261"></a>

## UAvaMaterialParameterModifier::OnModifiedActorTransformed

Plugins/VirtualProduction/Avalanche/Source/AvalancheModifiers/Public/Modifiers/AvaMaterialParameterModifier.h, строка 162 · prototype

```
void UAvaMaterialParameterModifier::OnModifiedActorTransformed()
```

[Разбор связанной реализации](symbols-0842.md#sym-841611)

<a id="sym-842262"></a>

## UAvaMaterialParameterModifier::RestorePreState

Plugins/VirtualProduction/Avalanche/Source/AvalancheModifiers/Public/Modifiers/AvaMaterialParameterModifier.h, строка 163 · prototype

```
void UAvaMaterialParameterModifier::RestorePreState()
```

[Разбор связанной реализации](symbols-0842.md#sym-841612)

<a id="sym-842263"></a>

## UAvaMaterialParameterModifier::SavePreState

Plugins/VirtualProduction/Avalanche/Source/AvalancheModifiers/Public/Modifiers/AvaMaterialParameterModifier.h, строка 164 · prototype

```
void UAvaMaterialParameterModifier::SavePreState()
```

[Разбор связанной реализации](symbols-0842.md#sym-841613)

<a id="sym-842264"></a>

## UAvaMaterialParameterModifier::Apply

Plugins/VirtualProduction/Avalanche/Source/AvalancheModifiers/Public/Modifiers/AvaMaterialParameterModifier.h, строка 165 · prototype

```
void UAvaMaterialParameterModifier::Apply()
```

[Разбор связанной реализации](symbols-0842.md#sym-841614)

<a id="sym-842265"></a>

## UAvaMaterialParameterModifier::OnSceneTreeTrackedActorChildrenChanged

Plugins/VirtualProduction/Avalanche/Source/AvalancheModifiers/Public/Modifiers/AvaMaterialParameterModifier.h, строка 169 · prototype

```
void UAvaMaterialParameterModifier::OnSceneTreeTrackedActorChildrenChanged(int32 InIdx,const TSet<TWeakObjectPtr<AActor>> & InPreviousChildrenActors,const TSet<TWeakObjectPtr<AActor>> & InNewChildrenActors)
```

[Разбор связанной реализации](symbols-0842.md#sym-841623)

Комментарий исходника

```
~ Begin IAvaSceneTreeUpdateModifierExtension
```

<a id="sym-842266"></a>

## UAvaMaterialParameterModifier::OnSceneTreeTrackedActorDirectChildrenChanged

Plugins/VirtualProduction/Avalanche/Source/AvalancheModifiers/Public/Modifiers/AvaMaterialParameterModifier.h, строка 170 · prototype

```
void UAvaMaterialParameterModifier::OnSceneTreeTrackedActorDirectChildrenChanged(int32 InIdx,const TArray<TWeakObjectPtr<AActor>> & InPreviousChildrenActors,const TArray<TWeakObjectPtr<AActor>> & InNewChildrenActors)
```

[Разбор связанной реализации](symbols-0842.md#sym-841624)

<a id="sym-842267"></a>

## UAvaMaterialParameterModifier::SaveMaterialParameters

Plugins/VirtualProduction/Avalanche/Source/AvalancheModifiers/Public/Modifiers/AvaMaterialParameterModifier.h, строка 174 · prototype

```
void UAvaMaterialParameterModifier::SaveMaterialParameters()
```

[Разбор связанной реализации](symbols-0842.md#sym-841625)

Комментарий исходника

```
Read and save original values
```

<a id="sym-842268"></a>

## UAvaMaterialParameterModifier::RestoreMaterialParameters

Plugins/VirtualProduction/Avalanche/Source/AvalancheModifiers/Public/Modifiers/AvaMaterialParameterModifier.h, строка 176 · prototype

```
void UAvaMaterialParameterModifier::RestoreMaterialParameters()
```

[Разбор связанной реализации](symbols-0842.md#sym-841626)

Комментарий исходника

```
Write and restore original values
```

<a id="sym-842269"></a>

## UAvaMaterialParameterModifier::OnActorPropertyChanged

Plugins/VirtualProduction/Avalanche/Source/AvalancheModifiers/Public/Modifiers/AvaMaterialParameterModifier.h, строка 180 · prototype

```
void UAvaMaterialParameterModifier::OnActorPropertyChanged(UObject * InObject,FPropertyChangedEvent & InChangeEvent)
```

[Разбор связанной реализации](symbols-0842.md#sym-841616)

Комментарий исходника

```
Called when a property changes, used to detect material changes
```

<a id="sym-842270"></a>

## UAvaMaterialParameterModifier::ScanActorMaterials

Plugins/VirtualProduction/Avalanche/Source/AvalancheModifiers/Public/Modifiers/AvaMaterialParameterModifier.h, строка 183 · prototype

```
void UAvaMaterialParameterModifier::ScanActorMaterials()
```

[Разбор связанной реализации](symbols-0842.md#sym-841627)

<a id="sym-842271"></a>

## UAvaMaterialParameterModifier::OnMaterialParametersChanged

Plugins/VirtualProduction/Avalanche/Source/AvalancheModifiers/Public/Modifiers/AvaMaterialParameterModifier.h, строка 185 · prototype

```
void UAvaMaterialParameterModifier::OnMaterialParametersChanged()
```

[Разбор связанной реализации](symbols-0842.md#sym-841629)

<a id="sym-842272"></a>

## UAvaMaterialParameterModifier::OnUpdateChildrenChanged

Plugins/VirtualProduction/Avalanche/Source/AvalancheModifiers/Public/Modifiers/AvaMaterialParameterModifier.h, строка 186 · prototype

```
void UAvaMaterialParameterModifier::OnUpdateChildrenChanged()
```

[Разбор связанной реализации](symbols-0842.md#sym-841630)

<a id="sym-842273"></a>

## UAvaMaterialParameterModifier::OnActorMaterialAdded

Plugins/VirtualProduction/Avalanche/Source/AvalancheModifiers/Public/Modifiers/AvaMaterialParameterModifier.h, строка 188 · function

```
void UAvaMaterialParameterModifier::OnActorMaterialAdded(UMaterialInstanceDynamic * InAdded)
```

AST · строки 188–188

```
188 Пустое тело функции.
```

<a id="sym-842274"></a>

## UAvaMaterialParameterModifier::OnActorMaterialRemoved

Plugins/VirtualProduction/Avalanche/Source/AvalancheModifiers/Public/Modifiers/AvaMaterialParameterModifier.h, строка 189 · function

```
void UAvaMaterialParameterModifier::OnActorMaterialRemoved(UMaterialInstanceDynamic * InRemoved)
```

AST · строки 189–189

```
189 Пустое тело функции.
```

<a id="sym-842275"></a>

## UAvaMaterialParameterModifier::IsActorSupported

Plugins/VirtualProduction/Avalanche/Source/AvalancheModifiers/Public/Modifiers/AvaMaterialParameterModifier.h, строка 192 · prototype

```
bool UAvaMaterialParameterModifier::IsActorSupported(const AActor * InActor) const
```

[Разбор связанной реализации](symbols-0842.md#sym-841617)

Комментарий исходника

```
Checks if this actor has a Material Designer Instance or that we already track one
```

<a id="sym-842276"></a>

## UAvaMaterialParameterModifier::GetComponentDynamicMaterials

Plugins/VirtualProduction/Avalanche/Source/AvalancheModifiers/Public/Modifiers/AvaMaterialParameterModifier.h, строка 195 · prototype

```
TSet<UMaterialInstanceDynamic * > UAvaMaterialParameterModifier::GetComponentDynamicMaterials(const UPrimitiveComponent * InComponent) const
```

[Разбор связанной реализации](symbols-0842.md#sym-841618)

Комментарий исходника

```
Retrieves all Material Designer Instance from a primitive component
```

<a id="sym-842277"></a>

## UAvaMaterialParameterModifier::UpdateDeprecatedParameterProperties

Plugins/VirtualProduction/Avalanche/Source/AvalancheModifiers/Public/Modifiers/AvaMaterialParameterModifier.h, строка 221 · prototype

```
void UAvaMaterialParameterModifier::UpdateDeprecatedParameterProperties()
```

[Разбор связанной реализации](symbols-0842.md#sym-841620)

<a id="sym-842278"></a>

## UAvaMirrorModifier::SetMirrorFramePosition

Plugins/VirtualProduction/Avalanche/Source/AvalancheModifiers/Public/Modifiers/AvaMirrorModifier.h, строка 18 · prototype

```
void UAvaMirrorModifier::SetMirrorFramePosition(const FVector & InMirrorFramePosition)
```

[Разбор связанной реализации](symbols-0842.md#sym-841638)

<a id="sym-842279"></a>

## UAvaMirrorModifier::GetMirrorFramePosition

Plugins/VirtualProduction/Avalanche/Source/AvalancheModifiers/Public/Modifiers/AvaMirrorModifier.h, строка 21 · function

```
const FVector & UAvaMirrorModifier::GetMirrorFramePosition() const
```

Границы Ctags · строки 21–24

```
23 Возвращает MirrorFramePosition
```

<a id="sym-842280"></a>

## UAvaMirrorModifier::SetMirrorFrameRotation

Plugins/VirtualProduction/Avalanche/Source/AvalancheModifiers/Public/Modifiers/AvaMirrorModifier.h, строка 27 · prototype

```
void UAvaMirrorModifier::SetMirrorFrameRotation(const FRotator & InMirrorFrameRotation)
```

[Разбор связанной реализации](symbols-0842.md#sym-841639)

<a id="sym-842281"></a>

## UAvaMirrorModifier::GetMirrorFrameRotation

Plugins/VirtualProduction/Avalanche/Source/AvalancheModifiers/Public/Modifiers/AvaMirrorModifier.h, строка 30 · function

```
const FRotator & UAvaMirrorModifier::GetMirrorFrameRotation() const
```

Границы Ctags · строки 30–33

```
32 Возвращает MirrorFrameRotation
```

<a id="sym-842282"></a>

## UAvaMirrorModifier::SetApplyPlaneCut

Plugins/VirtualProduction/Avalanche/Source/AvalancheModifiers/Public/Modifiers/AvaMirrorModifier.h, строка 36 · prototype

```
void UAvaMirrorModifier::SetApplyPlaneCut(bool bInApplyPlaneCut)
```

[Разбор связанной реализации](symbols-0842.md#sym-841640)

<a id="sym-842283"></a>

## UAvaMirrorModifier::GetApplyPlaneCut

Plugins/VirtualProduction/Avalanche/Source/AvalancheModifiers/Public/Modifiers/AvaMirrorModifier.h, строка 39 · function

```
bool UAvaMirrorModifier::GetApplyPlaneCut() const
```

AST · строки 39–42

```
41 Возвращает bApplyPlaneCut
```

<a id="sym-842284"></a>

## UAvaMirrorModifier::SetFlipCutSide

Plugins/VirtualProduction/Avalanche/Source/AvalancheModifiers/Public/Modifiers/AvaMirrorModifier.h, строка 45 · prototype

```
void UAvaMirrorModifier::SetFlipCutSide(bool bInFlipCutSide)
```

[Разбор связанной реализации](symbols-0842.md#sym-841641)

<a id="sym-842285"></a>

## UAvaMirrorModifier::GetFlipCutSide

Plugins/VirtualProduction/Avalanche/Source/AvalancheModifiers/Public/Modifiers/AvaMirrorModifier.h, строка 48 · function

```
bool UAvaMirrorModifier::GetFlipCutSide() const
```

AST · строки 48–51

```
50 Возвращает bFlipCutSide
```

<a id="sym-842286"></a>

## UAvaMirrorModifier::SetWeldAlongPlane

Plugins/VirtualProduction/Avalanche/Source/AvalancheModifiers/Public/Modifiers/AvaMirrorModifier.h, строка 54 · prototype

```
void UAvaMirrorModifier::SetWeldAlongPlane(bool bInWeldAlongPlane)
```

[Разбор связанной реализации](symbols-0842.md#sym-841642)

<a id="sym-842287"></a>

## UAvaMirrorModifier::GetWeldAlongPlane

Plugins/VirtualProduction/Avalanche/Source/AvalancheModifiers/Public/Modifiers/AvaMirrorModifier.h, строка 57 · function

```
bool UAvaMirrorModifier::GetWeldAlongPlane() const
```

AST · строки 57–60

```
59 Возвращает bWeldAlongPlane
```

<a id="sym-842288"></a>

## UAvaMirrorModifier::PostEditChangeProperty

Plugins/VirtualProduction/Avalanche/Source/AvalancheModifiers/Public/Modifiers/AvaMirrorModifier.h, строка 65 · prototype

```
void UAvaMirrorModifier::PostEditChangeProperty(FPropertyChangedEvent & PropertyChangedEvent)
```

[Разбор связанной реализации](symbols-0842.md#sym-841637)

<a id="sym-842289"></a>

## UAvaMirrorModifier::OnModifierCDOSetup

Plugins/VirtualProduction/Avalanche/Source/AvalancheModifiers/Public/Modifiers/AvaMirrorModifier.h, строка 70 · prototype

```
void UAvaMirrorModifier::OnModifierCDOSetup(FActorModifierCoreMetadata & InMetadata)
```

[Разбор связанной реализации](symbols-0842.md#sym-841631)

Комментарий исходника

```
~ Begin UActorModifierCoreBase
```

<a id="sym-842290"></a>

## UAvaMirrorModifier::OnModifierAdded

Plugins/VirtualProduction/Avalanche/Source/AvalancheModifiers/Public/Modifiers/AvaMirrorModifier.h, строка 71 · prototype

```
void UAvaMirrorModifier::OnModifierAdded(EActorModifierCoreEnableReason InReason)
```

[Разбор связанной реализации](symbols-0842.md#sym-841632)

<a id="sym-842291"></a>

## UAvaMirrorModifier::Apply

Plugins/VirtualProduction/Avalanche/Source/AvalancheModifiers/Public/Modifiers/AvaMirrorModifier.h, строка 72 · prototype

```
void UAvaMirrorModifier::Apply()
```

[Разбор связанной реализации](symbols-0842.md#sym-841633)

<a id="sym-842292"></a>

## UAvaMirrorModifier::OnModifierDisabled

Plugins/VirtualProduction/Avalanche/Source/AvalancheModifiers/Public/Modifiers/AvaMirrorModifier.h, строка 73 · prototype

```
void UAvaMirrorModifier::OnModifierDisabled(EActorModifierCoreDisableReason InReason)
```

[Разбор связанной реализации](symbols-0842.md#sym-841635)

<a id="sym-842293"></a>

## UAvaMirrorModifier::OnModifierRemoved

Plugins/VirtualProduction/Avalanche/Source/AvalancheModifiers/Public/Modifiers/AvaMirrorModifier.h, строка 74 · prototype

```
void UAvaMirrorModifier::OnModifierRemoved(EActorModifierCoreDisableReason InReason)
```

[Разбор связанной реализации](symbols-0842.md#sym-841636)

<a id="sym-842294"></a>

## UAvaMirrorModifier::OnMirrorFrameChanged

Plugins/VirtualProduction/Avalanche/Source/AvalancheModifiers/Public/Modifiers/AvaMirrorModifier.h, строка 77 · prototype

```
void UAvaMirrorModifier::OnMirrorFrameChanged()
```

[Разбор связанной реализации](symbols-0842.md#sym-841643)

<a id="sym-842295"></a>

## UAvaMirrorModifier::OnMirrorOptionChanged

Plugins/VirtualProduction/Avalanche/Source/AvalancheModifiers/Public/Modifiers/AvaMirrorModifier.h, строка 78 · prototype

```
void UAvaMirrorModifier::OnMirrorOptionChanged()
```

[Разбор связанной реализации](symbols-0842.md#sym-841644)

<a id="sym-842296"></a>

## UAvaMirrorModifier::CreatePreviewComponent

Plugins/VirtualProduction/Avalanche/Source/AvalancheModifiers/Public/Modifiers/AvaMirrorModifier.h, строка 81 · prototype

```
void UAvaMirrorModifier::CreatePreviewComponent()
```

[Разбор связанной реализации](symbols-0842.md#sym-841645)

<a id="sym-842297"></a>

## UAvaMirrorModifier::DestroyPreviewComponent

Plugins/VirtualProduction/Avalanche/Source/AvalancheModifiers/Public/Modifiers/AvaMirrorModifier.h, строка 82 · prototype

```
void UAvaMirrorModifier::DestroyPreviewComponent()
```

[Разбор связанной реализации](symbols-0842.md#sym-841646)

<a id="sym-842298"></a>

## UAvaMirrorModifier::UpdatePreviewComponent

Plugins/VirtualProduction/Avalanche/Source/AvalancheModifiers/Public/Modifiers/AvaMirrorModifier.h, строка 83 · prototype

```
void UAvaMirrorModifier::UpdatePreviewComponent()
```

[Разбор связанной реализации](symbols-0842.md#sym-841647)

<a id="sym-842299"></a>

## UAvaMirrorModifier::OnShowMirrorFrameChanged

Plugins/VirtualProduction/Avalanche/Source/AvalancheModifiers/Public/Modifiers/AvaMirrorModifier.h, строка 85 · prototype

```
void UAvaMirrorModifier::OnShowMirrorFrameChanged()
```

[Разбор связанной реализации](symbols-0842.md#sym-841648)

<a id="sym-842300"></a>

## UAvaNormalModifier::SetAngleWeighted

Plugins/VirtualProduction/Avalanche/Source/AvalancheModifiers/Public/Modifiers/AvaNormalModifier.h, строка 30 · prototype

```
void UAvaNormalModifier::SetAngleWeighted(bool bInAngleWeighted)
```

[Разбор связанной реализации](symbols-0842.md#sym-841656)

<a id="sym-842301"></a>

## UAvaNormalModifier::GetAngleWeighted

Plugins/VirtualProduction/Avalanche/Source/AvalancheModifiers/Public/Modifiers/AvaNormalModifier.h, строка 33 · function

```
bool UAvaNormalModifier::GetAngleWeighted() const
```

AST · строки 33–36

```
35 Возвращает bAngleWeighted
```

<a id="sym-842302"></a>

## UAvaNormalModifier::SetAreaWeighted

Plugins/VirtualProduction/Avalanche/Source/AvalancheModifiers/Public/Modifiers/AvaNormalModifier.h, строка 39 · prototype

```
void UAvaNormalModifier::SetAreaWeighted(bool bInAreaWeighted)
```

[Разбор связанной реализации](symbols-0842.md#sym-841657)

<a id="sym-842303"></a>

## UAvaNormalModifier::GetAreaWeighted

Plugins/VirtualProduction/Avalanche/Source/AvalancheModifiers/Public/Modifiers/AvaNormalModifier.h, строка 42 · function

```
bool UAvaNormalModifier::GetAreaWeighted() const
```

AST · строки 42–45

```
44 Возвращает bAreaWeighted
```

<a id="sym-842304"></a>

## UAvaNormalModifier::SetInvert

Plugins/VirtualProduction/Avalanche/Source/AvalancheModifiers/Public/Modifiers/AvaNormalModifier.h, строка 48 · prototype

```
void UAvaNormalModifier::SetInvert(bool bInInvert)
```

[Разбор связанной реализации](symbols-0842.md#sym-841658)

<a id="sym-842305"></a>

## UAvaNormalModifier::GetInvert

Plugins/VirtualProduction/Avalanche/Source/AvalancheModifiers/Public/Modifiers/AvaNormalModifier.h, строка 51 · function

```
bool UAvaNormalModifier::GetInvert() const
```

AST · строки 51–54

```
53 Возвращает bInvert
```

<a id="sym-842306"></a>

## UAvaNormalModifier::SetSplitMethod

Plugins/VirtualProduction/Avalanche/Source/AvalancheModifiers/Public/Modifiers/AvaNormalModifier.h, строка 57 · prototype

```
void UAvaNormalModifier::SetSplitMethod(EAvaNormalModifierSplitMethod InSplitMethod)
```

[Разбор связанной реализации](symbols-0842.md#sym-841659)

<a id="sym-842307"></a>

## UAvaNormalModifier::GetSplitMethod

Plugins/VirtualProduction/Avalanche/Source/AvalancheModifiers/Public/Modifiers/AvaNormalModifier.h, строка 60 · function

```
EAvaNormalModifierSplitMethod UAvaNormalModifier::GetSplitMethod() const
```

AST · строки 60–63

```
62 Возвращает SplitMethod
```

<a id="sym-842308"></a>

## UAvaNormalModifier::SetAngleThreshold

Plugins/VirtualProduction/Avalanche/Source/AvalancheModifiers/Public/Modifiers/AvaNormalModifier.h, строка 66 · prototype

```
void UAvaNormalModifier::SetAngleThreshold(float InAngleThreshold)
```

[Разбор связанной реализации](symbols-0842.md#sym-841660)

<a id="sym-842309"></a>

## UAvaNormalModifier::GetAngleThreshold

Plugins/VirtualProduction/Avalanche/Source/AvalancheModifiers/Public/Modifiers/AvaNormalModifier.h, строка 69 · function

```
float UAvaNormalModifier::GetAngleThreshold() const
```

AST · строки 69–72

```
71 Возвращает AngleThreshold
```

<a id="sym-842310"></a>

## UAvaNormalModifier::SetPolyGroupLayerIdx

Plugins/VirtualProduction/Avalanche/Source/AvalancheModifiers/Public/Modifiers/AvaNormalModifier.h, строка 75 · prototype

```
void UAvaNormalModifier::SetPolyGroupLayerIdx(int32 InPolyGroupLayer)
```

[Разбор связанной реализации](symbols-0842.md#sym-841661)

<a id="sym-842311"></a>

## UAvaNormalModifier::GetPolyGroupLayerIdx

Plugins/VirtualProduction/Avalanche/Source/AvalancheModifiers/Public/Modifiers/AvaNormalModifier.h, строка 78 · prototype

```
int32 UAvaNormalModifier::GetPolyGroupLayerIdx() const
```

[Разбор связанной реализации](symbols-0842.md#sym-841662)

<a id="sym-842312"></a>

## UAvaNormalModifier::SetPolyGroupLayer

Plugins/VirtualProduction/Avalanche/Source/AvalancheModifiers/Public/Modifiers/AvaNormalModifier.h, строка 80 · prototype

```
void UAvaNormalModifier::SetPolyGroupLayer(const FString & InPolyGroupLayer)
```

[Разбор связанной реализации](symbols-0842.md#sym-841663)

<a id="sym-842313"></a>

## UAvaNormalModifier::GetPolyGroupLayer

Plugins/VirtualProduction/Avalanche/Source/AvalancheModifiers/Public/Modifiers/AvaNormalModifier.h, строка 82 · function

```
FString UAvaNormalModifier::GetPolyGroupLayer() const
```

AST · строки 82–85

```
84 Возвращает PolyGroupLayer
```

<a id="sym-842314"></a>

## UAvaNormalModifier::PostEditChangeProperty

Plugins/VirtualProduction/Avalanche/Source/AvalancheModifiers/Public/Modifiers/AvaNormalModifier.h, строка 90 · prototype

```
void UAvaNormalModifier::PostEditChangeProperty(FPropertyChangedEvent & PropertyChangedEvent)
```

[Разбор связанной реализации](symbols-0842.md#sym-841655)

<a id="sym-842315"></a>

## UAvaNormalModifier::OnModifierCDOSetup

Plugins/VirtualProduction/Avalanche/Source/AvalancheModifiers/Public/Modifiers/AvaNormalModifier.h, строка 95 · prototype

```
void UAvaNormalModifier::OnModifierCDOSetup(FActorModifierCoreMetadata & InMetadata)
```

[Разбор связанной реализации](symbols-0842.md#sym-841649)

Комментарий исходника

```
~ Begin UActorModifierCoreBase
```

<a id="sym-842316"></a>

## UAvaNormalModifier::OnModifierAdded

Plugins/VirtualProduction/Avalanche/Source/AvalancheModifiers/Public/Modifiers/AvaNormalModifier.h, строка 96 · prototype

```
void UAvaNormalModifier::OnModifierAdded(EActorModifierCoreEnableReason InReason)
```

[Разбор связанной реализации](symbols-0842.md#sym-841650)

<a id="sym-842317"></a>

## UAvaNormalModifier::Apply

Plugins/VirtualProduction/Avalanche/Source/AvalancheModifiers/Public/Modifiers/AvaNormalModifier.h, строка 97 · prototype

```
void UAvaNormalModifier::Apply()
```

[Разбор связанной реализации](symbols-0842.md#sym-841651)

<a id="sym-842318"></a>

## UAvaNormalModifier::OnAngleWeightedChanged

Plugins/VirtualProduction/Avalanche/Source/AvalancheModifiers/Public/Modifiers/AvaNormalModifier.h, строка 100 · prototype

```
void UAvaNormalModifier::OnAngleWeightedChanged()
```

[Разбор связанной реализации](symbols-0842.md#sym-841664)

<a id="sym-842319"></a>

## UAvaNormalModifier::OnAreaWeightedChanged

Plugins/VirtualProduction/Avalanche/Source/AvalancheModifiers/Public/Modifiers/AvaNormalModifier.h, строка 101 · prototype

```
void UAvaNormalModifier::OnAreaWeightedChanged()
```

[Разбор связанной реализации](symbols-0842.md#sym-841665)

<a id="sym-842320"></a>

## UAvaNormalModifier::OnInvertChanged

Plugins/VirtualProduction/Avalanche/Source/AvalancheModifiers/Public/Modifiers/AvaNormalModifier.h, строка 102 · prototype

```
void UAvaNormalModifier::OnInvertChanged()
```

[Разбор связанной реализации](symbols-0842.md#sym-841666)

<a id="sym-842321"></a>

## UAvaNormalModifier::OnSplitMethodChanged

Plugins/VirtualProduction/Avalanche/Source/AvalancheModifiers/Public/Modifiers/AvaNormalModifier.h, строка 103 · prototype

```
void UAvaNormalModifier::OnSplitMethodChanged()
```

[Разбор связанной реализации](symbols-0842.md#sym-841667)

<a id="sym-842322"></a>

## UAvaNormalModifier::OnAngleThresholdChanged

Plugins/VirtualProduction/Avalanche/Source/AvalancheModifiers/Public/Modifiers/AvaNormalModifier.h, строка 104 · prototype

```
void UAvaNormalModifier::OnAngleThresholdChanged()
```

[Разбор связанной реализации](symbols-0842.md#sym-841668)

<a id="sym-842323"></a>

## UAvaNormalModifier::OnPolyGroupLayerChanged

Plugins/VirtualProduction/Avalanche/Source/AvalancheModifiers/Public/Modifiers/AvaNormalModifier.h, строка 105 · prototype

```
void UAvaNormalModifier::OnPolyGroupLayerChanged()
```

[Разбор связанной реализации](symbols-0842.md#sym-841669)

<a id="sym-842324"></a>

## UAvaNormalModifier::GetPolyGroupLayers

Plugins/VirtualProduction/Avalanche/Source/AvalancheModifiers/Public/Modifiers/AvaNormalModifier.h, строка 108 · prototype

```
TArray<FString> UAvaNormalModifier::GetPolyGroupLayers() const
```

[Разбор связанной реализации](symbols-0842.md#sym-841670)

<a id="sym-842325"></a>

## UAvaOutlineModifier::SetMode

Plugins/VirtualProduction/Avalanche/Source/AvalancheModifiers/Public/Modifiers/AvaOutlineModifier.h, строка 23 · prototype

```
void UAvaOutlineModifier::SetMode(EAvaOutlineMode InMode)
```

[Разбор связанной реализации](symbols-0842.md#sym-841678)

<a id="sym-842326"></a>

## UAvaOutlineModifier::GetMode

Plugins/VirtualProduction/Avalanche/Source/AvalancheModifiers/Public/Modifiers/AvaOutlineModifier.h, строка 26 · function

```
EAvaOutlineMode UAvaOutlineModifier::GetMode() const
```

AST · строки 26–29

```
28 Возвращает Mode
```

<a id="sym-842327"></a>

## UAvaOutlineModifier::SetDistance

Plugins/VirtualProduction/Avalanche/Source/AvalancheModifiers/Public/Modifiers/AvaOutlineModifier.h, строка 32 · prototype

```
void UAvaOutlineModifier::SetDistance(float InDistance)
```

[Разбор связанной реализации](symbols-0842.md#sym-841679)

<a id="sym-842328"></a>

## UAvaOutlineModifier::GetDistance

Plugins/VirtualProduction/Avalanche/Source/AvalancheModifiers/Public/Modifiers/AvaOutlineModifier.h, строка 35 · function

```
float UAvaOutlineModifier::GetDistance() const
```

AST · строки 35–38

```
37 Возвращает Distance
```

<a id="sym-842329"></a>

## UAvaOutlineModifier::SetRemoveInside

Plugins/VirtualProduction/Avalanche/Source/AvalancheModifiers/Public/Modifiers/AvaOutlineModifier.h, строка 41 · prototype

```
void UAvaOutlineModifier::SetRemoveInside(bool bInRemoveInside)
```

[Разбор связанной реализации](symbols-0842.md#sym-841680)

<a id="sym-842330"></a>

## UAvaOutlineModifier::GetRemoveInside

Plugins/VirtualProduction/Avalanche/Source/AvalancheModifiers/Public/Modifiers/AvaOutlineModifier.h, строка 44 · function

```
bool UAvaOutlineModifier::GetRemoveInside() const
```

AST · строки 44–47

```
46 Возвращает bRemoveInside
```

<a id="sym-842331"></a>

## UAvaOutlineModifier::PostEditChangeProperty

Plugins/VirtualProduction/Avalanche/Source/AvalancheModifiers/Public/Modifiers/AvaOutlineModifier.h, строка 52 · prototype

```
void UAvaOutlineModifier::PostEditChangeProperty(FPropertyChangedEvent & PropertyChangedEvent)
```

[Разбор связанной реализации](symbols-0842.md#sym-841677)

<a id="sym-842332"></a>

## UAvaOutlineModifier::OnModifierCDOSetup

Plugins/VirtualProduction/Avalanche/Source/AvalancheModifiers/Public/Modifiers/AvaOutlineModifier.h, строка 57 · prototype

```
void UAvaOutlineModifier::OnModifierCDOSetup(FActorModifierCoreMetadata & InMetadata)
```

[Разбор связанной реализации](symbols-0842.md#sym-841671)

Комментарий исходника

```
~ Begin UActorModifierCoreBase
```

<a id="sym-842333"></a>

## UAvaOutlineModifier::Apply

Plugins/VirtualProduction/Avalanche/Source/AvalancheModifiers/Public/Modifiers/AvaOutlineModifier.h, строка 58 · prototype

```
void UAvaOutlineModifier::Apply()
```

[Разбор связанной реализации](symbols-0842.md#sym-841674)

<a id="sym-842334"></a>

## UAvaOutlineModifier::OnModeChanged

Plugins/VirtualProduction/Avalanche/Source/AvalancheModifiers/Public/Modifiers/AvaOutlineModifier.h, строка 61 · prototype

```
void UAvaOutlineModifier::OnModeChanged()
```

[Разбор связанной реализации](symbols-0842.md#sym-841682)

<a id="sym-842335"></a>

## UAvaOutlineModifier::OnDistanceChanged

Plugins/VirtualProduction/Avalanche/Source/AvalancheModifiers/Public/Modifiers/AvaOutlineModifier.h, строка 62 · prototype

```
void UAvaOutlineModifier::OnDistanceChanged()
```

[Разбор связанной реализации](symbols-0842.md#sym-841683)

<a id="sym-842336"></a>

## UAvaOutlineModifier::OnRemoveInsideChanged

Plugins/VirtualProduction/Avalanche/Source/AvalancheModifiers/Public/Modifiers/AvaOutlineModifier.h, строка 63 · prototype

```
void UAvaOutlineModifier::OnRemoveInsideChanged()
```

[Разбор связанной реализации](symbols-0842.md#sym-841684)

<a id="sym-842337"></a>

## UAvaOutlineModifier::GetMaxInsetDistance

Plugins/VirtualProduction/Avalanche/Source/AvalancheModifiers/Public/Modifiers/AvaOutlineModifier.h, строка 65 · prototype

```
float UAvaOutlineModifier::GetMaxInsetDistance() const
```

[Разбор связанной реализации](symbols-0842.md#sym-841681)

<a id="sym-842338"></a>

## UAvaPatternModifier::UAvaPatternModifier

Plugins/VirtualProduction/Avalanche/Source/AvalancheModifiers/Public/Modifiers/AvaPatternModifier.h, строка 167 · prototype

```
UAvaPatternModifier::UAvaPatternModifier()
```

[Разбор связанной реализации](symbols-0842.md#sym-841692)

<a id="sym-842339"></a>

## UAvaPatternModifier::SetActiveToolClass

Plugins/VirtualProduction/Avalanche/Source/AvalancheModifiers/Public/Modifiers/AvaPatternModifier.h, строка 170 · prototype

```
void UAvaPatternModifier::SetActiveToolClass(const TSubclassOf<UAvaPatternModifierTool> & InClass)
```

[Разбор связанной реализации](symbols-0842.md#sym-841694)

<a id="sym-842340"></a>

## UAvaPatternModifier::GetActiveToolClass

Plugins/VirtualProduction/Avalanche/Source/AvalancheModifiers/Public/Modifiers/AvaPatternModifier.h, строка 173 · function

```
TSubclassOf<UAvaPatternModifierTool> UAvaPatternModifier::GetActiveToolClass() const
```

AST · строки 173–176

```
175 Возвращает ActiveToolClass
```

<a id="sym-842341"></a>

## UAvaPatternModifier::Serialize

Plugins/VirtualProduction/Avalanche/Source/AvalancheModifiers/Public/Modifiers/AvaPatternModifier.h, строка 180 · prototype

```
void UAvaPatternModifier::Serialize(FArchive & InArchive)
```

[Разбор связанной реализации](symbols-0842.md#sym-841690)

Комментарий исходника

```
~ Begin UObject
```

<a id="sym-842342"></a>

## UAvaPatternModifier::PostEditChangeProperty

Plugins/VirtualProduction/Avalanche/Source/AvalancheModifiers/Public/Modifiers/AvaPatternModifier.h, строка 182 · prototype

```
void UAvaPatternModifier::PostEditChangeProperty(FPropertyChangedEvent & PropertyChangedEvent)
```

[Разбор связанной реализации](symbols-0842.md#sym-841691)

<a id="sym-842343"></a>

## UAvaPatternModifier::OnModifierEnabled

Plugins/VirtualProduction/Avalanche/Source/AvalancheModifiers/Public/Modifiers/AvaPatternModifier.h, строка 187 · prototype

```
void UAvaPatternModifier::OnModifierEnabled(EActorModifierCoreEnableReason InReason)
```

[Разбор связанной реализации](symbols-0842.md#sym-841693)

Комментарий исходника

```
~ Begin UActorModifierCoreBase
```

<a id="sym-842344"></a>

## UAvaPatternModifier::OnModifierCDOSetup

Plugins/VirtualProduction/Avalanche/Source/AvalancheModifiers/Public/Modifiers/AvaPatternModifier.h, строка 188 · prototype

```
void UAvaPatternModifier::OnModifierCDOSetup(FActorModifierCoreMetadata & InMetadata)
```

[Разбор связанной реализации](symbols-0842.md#sym-841685)

<a id="sym-842345"></a>

## UAvaPatternModifier::Apply

Plugins/VirtualProduction/Avalanche/Source/AvalancheModifiers/Public/Modifiers/AvaPatternModifier.h, строка 189 · prototype

```
void UAvaPatternModifier::Apply()
```

[Разбор связанной реализации](symbols-0842.md#sym-841686)

<a id="sym-842346"></a>

## UAvaPatternModifier::FindOrAddTool

Plugins/VirtualProduction/Avalanche/Source/AvalancheModifiers/Public/Modifiers/AvaPatternModifier.h, строка 193 · prototype

```
UAvaPatternModifierTool * UAvaPatternModifier::FindOrAddTool(TSubclassOf<UAvaPatternModifierTool> InToolClass)
```

[Разбор связанной реализации](symbols-0842.md#sym-841688)

Комментарий исходника

```
Finds saved tool or create and saves it
```

<a id="sym-842347"></a>

## UAvaPatternModifier::FindOrAddTool

Plugins/VirtualProduction/Avalanche/Source/AvalancheModifiers/Public/Modifiers/AvaPatternModifier.h, строка 196 · function

```
InToolClass * UAvaPatternModifier::FindOrAddTool()
```

AST · строки 196–199

```
198 Возвращает Cast<InToolClass>(FindOrAddTool(InToolClass::StaticClass()))
```

<a id="sym-842348"></a>

## UAvaPatternModifier::OnActiveToolClassChanged

Plugins/VirtualProduction/Avalanche/Source/AvalancheModifiers/Public/Modifiers/AvaPatternModifier.h, строка 201 · prototype

```
void UAvaPatternModifier::OnActiveToolClassChanged()
```

[Разбор связанной реализации](symbols-0842.md#sym-841695)

<a id="sym-842349"></a>

## UAvaPatternModifier::MigrateVersion

Plugins/VirtualProduction/Avalanche/Source/AvalancheModifiers/Public/Modifiers/AvaPatternModifier.h, строка 213 · prototype

```
void UAvaPatternModifier::MigrateVersion(int32 InCurrentVersion)
```

[Разбор связанной реализации](symbols-0842.md#sym-841696)

<a id="sym-842350"></a>

## UAvaPlaneCutModifier::SetPlaneOrigin

Plugins/VirtualProduction/Avalanche/Source/AvalancheModifiers/Public/Modifiers/AvaPlaneCutModifier.h, строка 17 · prototype

```
void UAvaPlaneCutModifier::SetPlaneOrigin(float InOrigin)
```

[Разбор связанной реализации](symbols-0842.md#sym-841713)

<a id="sym-842351"></a>

## UAvaPlaneCutModifier::GetPlaneOrigin

Plugins/VirtualProduction/Avalanche/Source/AvalancheModifiers/Public/Modifiers/AvaPlaneCutModifier.h, строка 20 · function

```
float UAvaPlaneCutModifier::GetPlaneOrigin() const
```

AST · строки 20–23

```
22 Возвращает PlaneOrigin
```

<a id="sym-842352"></a>

## UAvaPlaneCutModifier::SetPlaneRotation

Plugins/VirtualProduction/Avalanche/Source/AvalancheModifiers/Public/Modifiers/AvaPlaneCutModifier.h, строка 26 · prototype

```
void UAvaPlaneCutModifier::SetPlaneRotation(const FRotator & InRotation)
```

[Разбор связанной реализации](symbols-0842.md#sym-841714)

<a id="sym-842353"></a>

## UAvaPlaneCutModifier::GetPlaneRotation

Plugins/VirtualProduction/Avalanche/Source/AvalancheModifiers/Public/Modifiers/AvaPlaneCutModifier.h, строка 29 · function

```
const FRotator & UAvaPlaneCutModifier::GetPlaneRotation() const
```

Границы Ctags · строки 29–32

```
31 Возвращает PlaneRotation
```

<a id="sym-842354"></a>

## UAvaPlaneCutModifier::SetInvertCut

Plugins/VirtualProduction/Avalanche/Source/AvalancheModifiers/Public/Modifiers/AvaPlaneCutModifier.h, строка 35 · prototype

```
void UAvaPlaneCutModifier::SetInvertCut(bool bInInvertCut)
```

[Разбор связанной реализации](symbols-0842.md#sym-841715)

<a id="sym-842355"></a>

## UAvaPlaneCutModifier::GetInvertCut

Plugins/VirtualProduction/Avalanche/Source/AvalancheModifiers/Public/Modifiers/AvaPlaneCutModifier.h, строка 38 · function

```
bool UAvaPlaneCutModifier::GetInvertCut() const
```

AST · строки 38–41

```
40 Возвращает bInvertCut
```

<a id="sym-842356"></a>

## UAvaPlaneCutModifier::SetFillHoles

Plugins/VirtualProduction/Avalanche/Source/AvalancheModifiers/Public/Modifiers/AvaPlaneCutModifier.h, строка 44 · prototype

```
void UAvaPlaneCutModifier::SetFillHoles(bool bInFillHoles)
```

[Разбор связанной реализации](symbols-0842.md#sym-841716)

<a id="sym-842357"></a>

## UAvaPlaneCutModifier::GetFillHoles

Plugins/VirtualProduction/Avalanche/Source/AvalancheModifiers/Public/Modifiers/AvaPlaneCutModifier.h, строка 47 · function

```
bool UAvaPlaneCutModifier::GetFillHoles() const
```

AST · строки 47–50

```
49 Возвращает bFillHoles
```

<a id="sym-842358"></a>

## UAvaPlaneCutModifier::PostEditChangeProperty

Plugins/VirtualProduction/Avalanche/Source/AvalancheModifiers/Public/Modifiers/AvaPlaneCutModifier.h, строка 55 · prototype

```
void UAvaPlaneCutModifier::PostEditChangeProperty(FPropertyChangedEvent & InPropertyChangedEvent)
```

[Разбор связанной реализации](symbols-0842.md#sym-841706)

<a id="sym-842359"></a>

## UAvaPlaneCutModifier::OnModifierCDOSetup

Plugins/VirtualProduction/Avalanche/Source/AvalancheModifiers/Public/Modifiers/AvaPlaneCutModifier.h, строка 60 · prototype

```
void UAvaPlaneCutModifier::OnModifierCDOSetup(FActorModifierCoreMetadata & InMetadata)
```

[Разбор связанной реализации](symbols-0842.md#sym-841707)

Комментарий исходника

```
~ Begin UActorModifierCoreBase
```

<a id="sym-842360"></a>

## UAvaPlaneCutModifier::OnModifierAdded

Plugins/VirtualProduction/Avalanche/Source/AvalancheModifiers/Public/Modifiers/AvaPlaneCutModifier.h, строка 61 · prototype

```
void UAvaPlaneCutModifier::OnModifierAdded(EActorModifierCoreEnableReason InReason)
```

[Разбор связанной реализации](symbols-0842.md#sym-841708)

<a id="sym-842361"></a>

## UAvaPlaneCutModifier::Apply

Plugins/VirtualProduction/Avalanche/Source/AvalancheModifiers/Public/Modifiers/AvaPlaneCutModifier.h, строка 62 · prototype

```
void UAvaPlaneCutModifier::Apply()
```

[Разбор связанной реализации](symbols-0842.md#sym-841709)

<a id="sym-842362"></a>

## UAvaPlaneCutModifier::OnModifierDisabled

Plugins/VirtualProduction/Avalanche/Source/AvalancheModifiers/Public/Modifiers/AvaPlaneCutModifier.h, строка 63 · prototype

```
void UAvaPlaneCutModifier::OnModifierDisabled(EActorModifierCoreDisableReason InReason)
```

[Разбор связанной реализации](symbols-0842.md#sym-841711)

<a id="sym-842363"></a>

## UAvaPlaneCutModifier::OnModifierRemoved

Plugins/VirtualProduction/Avalanche/Source/AvalancheModifiers/Public/Modifiers/AvaPlaneCutModifier.h, строка 64 · prototype

```
void UAvaPlaneCutModifier::OnModifierRemoved(EActorModifierCoreDisableReason InReason)
```

[Разбор связанной реализации](symbols-0842.md#sym-841712)

<a id="sym-842364"></a>

## UAvaPlaneCutModifier::GetPlaneLocation

Plugins/VirtualProduction/Avalanche/Source/AvalancheModifiers/Public/Modifiers/AvaPlaneCutModifier.h, строка 68 · prototype

```
FVector UAvaPlaneCutModifier::GetPlaneLocation() const
```

[Разбор связанной реализации](symbols-0842.md#sym-841697)

Комментарий исходника

```
Returns actual location of plane bounds restricted
```

<a id="sym-842365"></a>

## UAvaPlaneCutModifier::OnPlaneRotationChanged

Plugins/VirtualProduction/Avalanche/Source/AvalancheModifiers/Public/Modifiers/AvaPlaneCutModifier.h, строка 70 · prototype

```
void UAvaPlaneCutModifier::OnPlaneRotationChanged()
```

[Разбор связанной реализации](symbols-0842.md#sym-841698)

<a id="sym-842366"></a>

## UAvaPlaneCutModifier::OnFillHolesChanged

Plugins/VirtualProduction/Avalanche/Source/AvalancheModifiers/Public/Modifiers/AvaPlaneCutModifier.h, строка 71 · prototype

```
void UAvaPlaneCutModifier::OnFillHolesChanged()
```

[Разбор связанной реализации](symbols-0842.md#sym-841699)

<a id="sym-842367"></a>

## UAvaPlaneCutModifier::OnInvertCutChanged

Plugins/VirtualProduction/Avalanche/Source/AvalancheModifiers/Public/Modifiers/AvaPlaneCutModifier.h, строка 72 · prototype

```
void UAvaPlaneCutModifier::OnInvertCutChanged()
```

[Разбор связанной реализации](symbols-0842.md#sym-841700)

<a id="sym-842368"></a>

## UAvaPlaneCutModifier::OnPlaneOriginChanged

Plugins/VirtualProduction/Avalanche/Source/AvalancheModifiers/Public/Modifiers/AvaPlaneCutModifier.h, строка 73 · prototype

```
void UAvaPlaneCutModifier::OnPlaneOriginChanged()
```

[Разбор связанной реализации](symbols-0842.md#sym-841701)

<a id="sym-842369"></a>

## UAvaPlaneCutModifier::OnUsePreviewChanged

Plugins/VirtualProduction/Avalanche/Source/AvalancheModifiers/Public/Modifiers/AvaPlaneCutModifier.h, строка 76 · prototype

```
void UAvaPlaneCutModifier::OnUsePreviewChanged()
```

[Разбор связанной реализации](symbols-0842.md#sym-841702)

<a id="sym-842370"></a>

## UAvaPlaneCutModifier::CreatePreviewComponent

Plugins/VirtualProduction/Avalanche/Source/AvalancheModifiers/Public/Modifiers/AvaPlaneCutModifier.h, строка 77 · prototype

```
void UAvaPlaneCutModifier::CreatePreviewComponent()
```

[Разбор связанной реализации](symbols-0842.md#sym-841703)

<a id="sym-842371"></a>

## UAvaPlaneCutModifier::DestroyPreviewComponent

Plugins/VirtualProduction/Avalanche/Source/AvalancheModifiers/Public/Modifiers/AvaPlaneCutModifier.h, строка 78 · prototype

```
void UAvaPlaneCutModifier::DestroyPreviewComponent()
```

[Разбор связанной реализации](symbols-0842.md#sym-841704)

<a id="sym-842372"></a>

## UAvaPlaneCutModifier::UpdatePreviewComponent

Plugins/VirtualProduction/Avalanche/Source/AvalancheModifiers/Public/Modifiers/AvaPlaneCutModifier.h, строка 79 · prototype

```
void UAvaPlaneCutModifier::UpdatePreviewComponent()
```

[Разбор связанной реализации](symbols-0842.md#sym-841705)

<a id="sym-842373"></a>

## UAvaSizeToTextureModifier::SetTexture

Plugins/VirtualProduction/Avalanche/Source/AvalancheModifiers/Public/Modifiers/AvaSizeToTextureModifier.h, строка 42 · prototype

```
void UAvaSizeToTextureModifier::SetTexture(UTexture * InTexture)
```

[Разбор связанной реализации](symbols-0842.md#sym-841718)

<a id="sym-842374"></a>

## UAvaSizeToTextureModifier::GetTexture

Plugins/VirtualProduction/Avalanche/Source/AvalancheModifiers/Public/Modifiers/AvaSizeToTextureModifier.h, строка 45 · function

```
UTexture * UAvaSizeToTextureModifier::GetTexture() const
```

AST · строки 45–48

```
47 Возвращает Texture
```

<a id="sym-842375"></a>

## UAvaSizeToTextureModifier::SetRule

Plugins/VirtualProduction/Avalanche/Source/AvalancheModifiers/Public/Modifiers/AvaSizeToTextureModifier.h, строка 51 · prototype

```
void UAvaSizeToTextureModifier::SetRule(EAvaSizeToTextureRule InRule)
```

[Разбор связанной реализации](symbols-0842.md#sym-841719)

<a id="sym-842376"></a>

## UAvaSizeToTextureModifier::GetRule

Plugins/VirtualProduction/Avalanche/Source/AvalancheModifiers/Public/Modifiers/AvaSizeToTextureModifier.h, строка 54 · function

```
EAvaSizeToTextureRule UAvaSizeToTextureModifier::GetRule() const
```

AST · строки 54–57

```
56 Возвращает Rule
```

<a id="sym-842377"></a>

## UAvaSizeToTextureModifier::SetFixedHeight

Plugins/VirtualProduction/Avalanche/Source/AvalancheModifiers/Public/Modifiers/AvaSizeToTextureModifier.h, строка 60 · prototype

```
void UAvaSizeToTextureModifier::SetFixedHeight(float InFixedHeight)
```

[Разбор связанной реализации](symbols-0842.md#sym-841720)

<a id="sym-842378"></a>

## UAvaSizeToTextureModifier::GetFixedHeight

Plugins/VirtualProduction/Avalanche/Source/AvalancheModifiers/Public/Modifiers/AvaSizeToTextureModifier.h, строка 63 · function

```
float UAvaSizeToTextureModifier::GetFixedHeight() const
```

AST · строки 63–66

```
65 Возвращает FixedHeight
```

<a id="sym-842379"></a>

## UAvaSizeToTextureModifier::SetFixedWidth

Plugins/VirtualProduction/Avalanche/Source/AvalancheModifiers/Public/Modifiers/AvaSizeToTextureModifier.h, строка 69 · prototype

```
void UAvaSizeToTextureModifier::SetFixedWidth(float InFixedWidth)
```

[Разбор связанной реализации](symbols-0842.md#sym-841721)

<a id="sym-842380"></a>

## UAvaSizeToTextureModifier::GetFixedWidth

Plugins/VirtualProduction/Avalanche/Source/AvalancheModifiers/Public/Modifiers/AvaSizeToTextureModifier.h, строка 72 · function

```
float UAvaSizeToTextureModifier::GetFixedWidth() const
```

AST · строки 72–75

```
74 Возвращает FixedWidth
```

<a id="sym-842381"></a>

## UAvaSizeToTextureModifier::PostEditChangeProperty

Plugins/VirtualProduction/Avalanche/Source/AvalancheModifiers/Public/Modifiers/AvaSizeToTextureModifier.h, строка 80 · prototype

```
void UAvaSizeToTextureModifier::PostEditChangeProperty(FPropertyChangedEvent & InPropertyChangedEvent)
```

[Разбор связанной реализации](symbols-0842.md#sym-841717)

<a id="sym-842382"></a>

## UAvaSizeToTextureModifier::OnModifierCDOSetup

Plugins/VirtualProduction/Avalanche/Source/AvalancheModifiers/Public/Modifiers/AvaSizeToTextureModifier.h, строка 85 · prototype

```
void UAvaSizeToTextureModifier::OnModifierCDOSetup(FActorModifierCoreMetadata & InMetadata)
```

[Разбор связанной реализации](symbols-0842.md#sym-841722)

Комментарий исходника

```
~ Begin UActorModifierCoreBase
```

<a id="sym-842383"></a>

## UAvaSizeToTextureModifier::OnModifiedActorTransformed

Plugins/VirtualProduction/Avalanche/Source/AvalancheModifiers/Public/Modifiers/AvaSizeToTextureModifier.h, строка 86 · prototype

```
void UAvaSizeToTextureModifier::OnModifiedActorTransformed()
```

[Разбор связанной реализации](symbols-0842.md#sym-841730)

<a id="sym-842384"></a>

## UAvaSizeToTextureModifier::SavePreState

Plugins/VirtualProduction/Avalanche/Source/AvalancheModifiers/Public/Modifiers/AvaSizeToTextureModifier.h, строка 87 · prototype

```
void UAvaSizeToTextureModifier::SavePreState()
```

[Разбор связанной реализации](symbols-0842.md#sym-841731)

<a id="sym-842385"></a>

## UAvaSizeToTextureModifier::RestorePreState

Plugins/VirtualProduction/Avalanche/Source/AvalancheModifiers/Public/Modifiers/AvaSizeToTextureModifier.h, строка 88 · prototype

```
void UAvaSizeToTextureModifier::RestorePreState()
```

[Разбор связанной реализации](symbols-0842.md#sym-841732)

<a id="sym-842386"></a>

## UAvaSizeToTextureModifier::OnModifierAdded

Plugins/VirtualProduction/Avalanche/Source/AvalancheModifiers/Public/Modifiers/AvaSizeToTextureModifier.h, строка 89 · prototype

```
void UAvaSizeToTextureModifier::OnModifierAdded(EActorModifierCoreEnableReason InReason)
```

[Разбор связанной реализации](symbols-0842.md#sym-841725)

<a id="sym-842387"></a>

## UAvaSizeToTextureModifier::OnModifierEnabled

Plugins/VirtualProduction/Avalanche/Source/AvalancheModifiers/Public/Modifiers/AvaSizeToTextureModifier.h, строка 90 · prototype

```
void UAvaSizeToTextureModifier::OnModifierEnabled(EActorModifierCoreEnableReason InReason)
```

[Разбор связанной реализации](symbols-0842.md#sym-841726)

<a id="sym-842388"></a>

## UAvaSizeToTextureModifier::OnModifierDisabled

Plugins/VirtualProduction/Avalanche/Source/AvalancheModifiers/Public/Modifiers/AvaSizeToTextureModifier.h, строка 91 · prototype

```
void UAvaSizeToTextureModifier::OnModifierDisabled(EActorModifierCoreDisableReason InReason)
```

[Разбор связанной реализации](symbols-0842.md#sym-841727)

<a id="sym-842389"></a>

## UAvaSizeToTextureModifier::Apply

Plugins/VirtualProduction/Avalanche/Source/AvalancheModifiers/Public/Modifiers/AvaSizeToTextureModifier.h, строка 92 · prototype

```
void UAvaSizeToTextureModifier::Apply()
```

[Разбор связанной реализации](symbols-0842.md#sym-841728)

<a id="sym-842390"></a>

## UAvaSizeToTextureModifier::OnRenderStateUpdated

Plugins/VirtualProduction/Avalanche/Source/AvalancheModifiers/Public/Modifiers/AvaSizeToTextureModifier.h, строка 96 · prototype

```
void UAvaSizeToTextureModifier::OnRenderStateUpdated(AActor * InActor,UActorComponent * InComponent)
```

[Разбор связанной реализации](symbols-0842.md#sym-841733)

Комментарий исходника

```
~ Begin IAvaRenderStateUpdateExtension
```

<a id="sym-842391"></a>

## UAvaSizeToTextureModifier::OnActorVisibilityChanged

Plugins/VirtualProduction/Avalanche/Source/AvalancheModifiers/Public/Modifiers/AvaSizeToTextureModifier.h, строка 97 · prototype

```
void UAvaSizeToTextureModifier::OnActorVisibilityChanged(AActor * InActor)
```

[Разбор связанной реализации](symbols-0842.md#sym-841734)

<a id="sym-842392"></a>

## UAvaSizeToTextureModifier::OnTextureOptionsChanged

Plugins/VirtualProduction/Avalanche/Source/AvalancheModifiers/Public/Modifiers/AvaSizeToTextureModifier.h, строка 100 · prototype

```
void UAvaSizeToTextureModifier::OnTextureOptionsChanged()
```

[Разбор связанной реализации](symbols-0842.md#sym-841735)

<a id="sym-842393"></a>

## UAvaSizeToTextureModifier::GetShapeSizeAndScale

Plugins/VirtualProduction/Avalanche/Source/AvalancheModifiers/Public/Modifiers/AvaSizeToTextureModifier.h, строка 102 · prototype

```
void UAvaSizeToTextureModifier::GetShapeSizeAndScale(FVector2D & OutShapeSize,FVector2D & OutShapeScale) const
```

[Разбор связанной реализации](symbols-0842.md#sym-841736)

<a id="sym-842394"></a>

## UAvaSizeToTextureModifier::CheckSizeOrScaleChanged

Plugins/VirtualProduction/Avalanche/Source/AvalancheModifiers/Public/Modifiers/AvaSizeToTextureModifier.h, строка 103 · prototype

```
void UAvaSizeToTextureModifier::CheckSizeOrScaleChanged()
```

[Разбор связанной реализации](symbols-0842.md#sym-841738)

<a id="sym-842395"></a>

## UAvaSplineSweepModifier::SetSplineActor

Plugins/VirtualProduction/Avalanche/Source/AvalancheModifiers/Public/Modifiers/AvaSplineSweepModifier.h, строка 31 · function

```
void UAvaSplineSweepModifier::SetSplineActor(AActor * InActor)
```

Передаёт управление SetSplineActorWeak с аргументами InActor. Сам вызов записан как отдельная инструкция.

AST · строки 31–34

```
33 Вызывает SetSplineActorWeak(InActor)
```

<a id="sym-842396"></a>

## UAvaSplineSweepModifier::GetSplineActor

Plugins/VirtualProduction/Avalanche/Source/AvalancheModifiers/Public/Modifiers/AvaSplineSweepModifier.h, строка 37 · function

```
AActor * UAvaSplineSweepModifier::GetSplineActor() const
```

Возвращает результат SplineActorWeak.Get без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 37–40

```
39 Возвращает SplineActorWeak.Get()
```

<a id="sym-842397"></a>

## UAvaSplineSweepModifier::SetSplineActorWeak

Plugins/VirtualProduction/Avalanche/Source/AvalancheModifiers/Public/Modifiers/AvaSplineSweepModifier.h, строка 42 · prototype

```
void UAvaSplineSweepModifier::SetSplineActorWeak(TWeakObjectPtr<AActor> InSplineActorWeak)
```

[Разбор связанной реализации](symbols-0842.md#sym-841748)

<a id="sym-842398"></a>

## UAvaSplineSweepModifier::GetSplineActorWeak

Plugins/VirtualProduction/Avalanche/Source/AvalancheModifiers/Public/Modifiers/AvaSplineSweepModifier.h, строка 43 · function

```
TWeakObjectPtr<AActor> UAvaSplineSweepModifier::GetSplineActorWeak() const
```

AST · строки 43–46

```
45 Возвращает SplineActorWeak
```

<a id="sym-842399"></a>

## UAvaSplineSweepModifier::SetSampleMode

Plugins/VirtualProduction/Avalanche/Source/AvalancheModifiers/Public/Modifiers/AvaSplineSweepModifier.h, строка 49 · prototype

```
void UAvaSplineSweepModifier::SetSampleMode(EAvaSplineSweepSampleMode InMode)
```

[Разбор связанной реализации](symbols-0842.md#sym-841749)

<a id="sym-842400"></a>

## UAvaSplineSweepModifier::GetSampleMode

Plugins/VirtualProduction/Avalanche/Source/AvalancheModifiers/Public/Modifiers/AvaSplineSweepModifier.h, строка 52 · function

```
EAvaSplineSweepSampleMode UAvaSplineSweepModifier::GetSampleMode() const
```

AST · строки 52–55

```
54 Возвращает SampleMode
```

<a id="sym-842401"></a>

## UAvaSplineSweepModifier::SetSampleDistance

Plugins/VirtualProduction/Avalanche/Source/AvalancheModifiers/Public/Modifiers/AvaSplineSweepModifier.h, строка 58 · prototype

```
void UAvaSplineSweepModifier::SetSampleDistance(float InDistance)
```

[Разбор связанной реализации](symbols-0842.md#sym-841750)

<a id="sym-842402"></a>

## UAvaSplineSweepModifier::GetSampleDistance

Plugins/VirtualProduction/Avalanche/Source/AvalancheModifiers/Public/Modifiers/AvaSplineSweepModifier.h, строка 61 · function

```
float UAvaSplineSweepModifier::GetSampleDistance() const
```

AST · строки 61–64

```
63 Возвращает SampleDistance
```

<a id="sym-842403"></a>

## UAvaSplineSweepModifier::SetSteps

Plugins/VirtualProduction/Avalanche/Source/AvalancheModifiers/Public/Modifiers/AvaSplineSweepModifier.h, строка 67 · prototype

```
void UAvaSplineSweepModifier::SetSteps(int32 InSteps)
```

[Разбор связанной реализации](symbols-0842.md#sym-841740)

<a id="sym-842404"></a>

## UAvaSplineSweepModifier::GetSteps

Plugins/VirtualProduction/Avalanche/Source/AvalancheModifiers/Public/Modifiers/AvaSplineSweepModifier.h, строка 70 · function

```
int32 UAvaSplineSweepModifier::GetSteps() const
```

AST · строки 70–73

```
72 Возвращает Steps
```

<a id="sym-842405"></a>

## UAvaSplineSweepModifier::SetProgressOffset

Plugins/VirtualProduction/Avalanche/Source/AvalancheModifiers/Public/Modifiers/AvaSplineSweepModifier.h, строка 76 · prototype

```
void UAvaSplineSweepModifier::SetProgressOffset(float InOffset)
```

[Разбор связанной реализации](symbols-0842.md#sym-841741)

<a id="sym-842406"></a>

## UAvaSplineSweepModifier::GetProgressOffset

Plugins/VirtualProduction/Avalanche/Source/AvalancheModifiers/Public/Modifiers/AvaSplineSweepModifier.h, строка 79 · function

```
float UAvaSplineSweepModifier::GetProgressOffset() const
```

AST · строки 79–82

```
81 Возвращает ProgressOffset
```

<a id="sym-842407"></a>

## UAvaSplineSweepModifier::SetProgressStart

Plugins/VirtualProduction/Avalanche/Source/AvalancheModifiers/Public/Modifiers/AvaSplineSweepModifier.h, строка 85 · prototype

```
void UAvaSplineSweepModifier::SetProgressStart(float InStart)
```

[Разбор связанной реализации](symbols-0842.md#sym-841742)

<a id="sym-842408"></a>

## UAvaSplineSweepModifier::GetProgressStart

Plugins/VirtualProduction/Avalanche/Source/AvalancheModifiers/Public/Modifiers/AvaSplineSweepModifier.h, строка 88 · function

```
float UAvaSplineSweepModifier::GetProgressStart() const
```

AST · строки 88–91

```
90 Возвращает ProgressStart
```

<a id="sym-842409"></a>

## UAvaSplineSweepModifier::SetProgressEnd

Plugins/VirtualProduction/Avalanche/Source/AvalancheModifiers/Public/Modifiers/AvaSplineSweepModifier.h, строка 94 · prototype

```
void UAvaSplineSweepModifier::SetProgressEnd(float InEnd)
```

[Разбор связанной реализации](symbols-0842.md#sym-841743)

<a id="sym-842410"></a>

## UAvaSplineSweepModifier::GetProgressEnd

Plugins/VirtualProduction/Avalanche/Source/AvalancheModifiers/Public/Modifiers/AvaSplineSweepModifier.h, строка 97 · function

```
float UAvaSplineSweepModifier::GetProgressEnd() const
```

AST · строки 97–100

```
99 Возвращает ProgressEnd
```

<a id="sym-842411"></a>

## UAvaSplineSweepModifier::SetScaleStart

Plugins/VirtualProduction/Avalanche/Source/AvalancheModifiers/Public/Modifiers/AvaSplineSweepModifier.h, строка 103 · prototype

```
void UAvaSplineSweepModifier::SetScaleStart(float InScaleStart)
```

[Разбор связанной реализации](symbols-0842.md#sym-841744)

<a id="sym-842412"></a>

## UAvaSplineSweepModifier::GetScaleStart

Plugins/VirtualProduction/Avalanche/Source/AvalancheModifiers/Public/Modifiers/AvaSplineSweepModifier.h, строка 106 · function

```
float UAvaSplineSweepModifier::GetScaleStart() const
```

AST · строки 106–109

```
108 Возвращает ScaleStart
```

<a id="sym-842413"></a>

## UAvaSplineSweepModifier::SetScaleEnd

Plugins/VirtualProduction/Avalanche/Source/AvalancheModifiers/Public/Modifiers/AvaSplineSweepModifier.h, строка 112 · prototype

```
void UAvaSplineSweepModifier::SetScaleEnd(float InScaleEnd)
```

[Разбор связанной реализации](symbols-0842.md#sym-841745)

<a id="sym-842414"></a>

## UAvaSplineSweepModifier::GetScaleEnd

Plugins/VirtualProduction/Avalanche/Source/AvalancheModifiers/Public/Modifiers/AvaSplineSweepModifier.h, строка 115 · function

```
float UAvaSplineSweepModifier::GetScaleEnd() const
```

AST · строки 115–118

```
117 Возвращает ScaleEnd
```

<a id="sym-842415"></a>

## UAvaSplineSweepModifier::SetCapped

Plugins/VirtualProduction/Avalanche/Source/AvalancheModifiers/Public/Modifiers/AvaSplineSweepModifier.h, строка 121 · prototype

```
void UAvaSplineSweepModifier::SetCapped(bool bInCapped)
```

[Разбор связанной реализации](symbols-0842.md#sym-841746)

<a id="sym-842416"></a>

## UAvaSplineSweepModifier::GetCapped

Plugins/VirtualProduction/Avalanche/Source/AvalancheModifiers/Public/Modifiers/AvaSplineSweepModifier.h, строка 124 · function

```
bool UAvaSplineSweepModifier::GetCapped() const
```

AST · строки 124–127

```
126 Возвращает bCapped
```

<a id="sym-842417"></a>

## UAvaSplineSweepModifier::SetLooped

Plugins/VirtualProduction/Avalanche/Source/AvalancheModifiers/Public/Modifiers/AvaSplineSweepModifier.h, строка 130 · prototype

```
void UAvaSplineSweepModifier::SetLooped(bool bInLooped)
```

[Разбор связанной реализации](symbols-0842.md#sym-841747)

<a id="sym-842418"></a>

## UAvaSplineSweepModifier::GetLooped

Plugins/VirtualProduction/Avalanche/Source/AvalancheModifiers/Public/Modifiers/AvaSplineSweepModifier.h, строка 133 · function

```
bool UAvaSplineSweepModifier::GetLooped() const
```

AST · строки 133–136

```
135 Возвращает bLooped
```

<a id="sym-842419"></a>

## UAvaSplineSweepModifier::PostEditChangeProperty

Plugins/VirtualProduction/Avalanche/Source/AvalancheModifiers/Public/Modifiers/AvaSplineSweepModifier.h, строка 141 · prototype

```
void UAvaSplineSweepModifier::PostEditChangeProperty(FPropertyChangedEvent & InPropertyChangedEvent)
```

[Разбор связанной реализации](symbols-0842.md#sym-841739)

<a id="sym-842420"></a>

## UAvaSplineSweepModifier::OnRenderStateUpdated

Plugins/VirtualProduction/Avalanche/Source/AvalancheModifiers/Public/Modifiers/AvaSplineSweepModifier.h, строка 146 · prototype

```
void UAvaSplineSweepModifier::OnRenderStateUpdated(AActor * InActor,UActorComponent * InComponent)
```

[Разбор связанной реализации](symbols-0842.md#sym-841751)

Комментарий исходника

```
~ Begin IAvaRenderStateUpdateHandler
```

<a id="sym-842421"></a>

## UAvaSplineSweepModifier::OnActorVisibilityChanged

Plugins/VirtualProduction/Avalanche/Source/AvalancheModifiers/Public/Modifiers/AvaSplineSweepModifier.h, строка 147 · function

```
void UAvaSplineSweepModifier::OnActorVisibilityChanged(AActor * InActor)
```

AST · строки 147–147

```
147 Пустое тело функции.
```

<a id="sym-842422"></a>

## UAvaSplineSweepModifier::OnModifierCDOSetup

Plugins/VirtualProduction/Avalanche/Source/AvalancheModifiers/Public/Modifiers/AvaSplineSweepModifier.h, строка 151 · prototype

```
void UAvaSplineSweepModifier::OnModifierCDOSetup(FActorModifierCoreMetadata & InMetadata)
```

[Разбор связанной реализации](symbols-0842.md#sym-841752)

Комментарий исходника

```
~ Begin UActorModifierCoreBase
```

<a id="sym-842423"></a>

## UAvaSplineSweepModifier::OnModifierAdded

Plugins/VirtualProduction/Avalanche/Source/AvalancheModifiers/Public/Modifiers/AvaSplineSweepModifier.h, строка 152 · prototype

```
void UAvaSplineSweepModifier::OnModifierAdded(EActorModifierCoreEnableReason InReason)
```

[Разбор связанной реализации](symbols-0842.md#sym-841755)

<a id="sym-842424"></a>

## UAvaSplineSweepModifier::Apply

Plugins/VirtualProduction/Avalanche/Source/AvalancheModifiers/Public/Modifiers/AvaSplineSweepModifier.h, строка 153 · prototype

```
void UAvaSplineSweepModifier::Apply()
```

[Разбор связанной реализации](symbols-0842.md#sym-841756)

<a id="sym-842425"></a>

## UAvaSplineSweepModifier::OnModifierOptionsChanged

Plugins/VirtualProduction/Avalanche/Source/AvalancheModifiers/Public/Modifiers/AvaSplineSweepModifier.h, строка 156 · prototype

```
void UAvaSplineSweepModifier::OnModifierOptionsChanged()
```

[Разбор связанной реализации](symbols-0842.md#sym-841760)

<a id="sym-842426"></a>

## UAvaSplineSweepModifier::OnSplineActorWeakChanged

Plugins/VirtualProduction/Avalanche/Source/AvalancheModifiers/Public/Modifiers/AvaSplineSweepModifier.h, строка 157 · prototype

```
void UAvaSplineSweepModifier::OnSplineActorWeakChanged()
```

[Разбор связанной реализации](symbols-0842.md#sym-841761)

<a id="sym-842427"></a>

## UAvaSplineSweepModifier::OnSplineOptionsChanged

Plugins/VirtualProduction/Avalanche/Source/AvalancheModifiers/Public/Modifiers/AvaSplineSweepModifier.h, строка 158 · prototype

```
void UAvaSplineSweepModifier::OnSplineOptionsChanged()
```

[Разбор связанной реализации](symbols-0842.md#sym-841762)

<a id="sym-842428"></a>

## UAvaSplineSweepModifier::SampleSpline

Plugins/VirtualProduction/Avalanche/Source/AvalancheModifiers/Public/Modifiers/AvaSplineSweepModifier.h, строка 159 · prototype

```
bool UAvaSplineSweepModifier::SampleSpline()
```

[Разбор связанной реализации](symbols-0842.md#sym-841763)

<a id="sym-842429"></a>

## UAvaSubdivideModifier::SetCuts

Plugins/VirtualProduction/Avalanche/Source/AvalancheModifiers/Public/Modifiers/AvaSubdivideModifier.h, строка 26 · prototype

```
void UAvaSubdivideModifier::SetCuts(int32 InCuts)
```

[Разбор связанной реализации](symbols-0842.md#sym-841770)

<a id="sym-842430"></a>

## UAvaSubdivideModifier::GetCuts

Plugins/VirtualProduction/Avalanche/Source/AvalancheModifiers/Public/Modifiers/AvaSubdivideModifier.h, строка 29 · function

```
int32 UAvaSubdivideModifier::GetCuts() const
```

AST · строки 29–32

```
31 Возвращает Cuts
```

<a id="sym-842431"></a>

## UAvaSubdivideModifier::SetRecomputeNormals

Plugins/VirtualProduction/Avalanche/Source/AvalancheModifiers/Public/Modifiers/AvaSubdivideModifier.h, строка 35 · prototype

```
void UAvaSubdivideModifier::SetRecomputeNormals(bool bInRecomputeNormals)
```

[Разбор связанной реализации](symbols-0842.md#sym-841771)

<a id="sym-842432"></a>

## UAvaSubdivideModifier::GetRecomputeNormals

Plugins/VirtualProduction/Avalanche/Source/AvalancheModifiers/Public/Modifiers/AvaSubdivideModifier.h, строка 38 · function

```
bool UAvaSubdivideModifier::GetRecomputeNormals() const
```

AST · строки 38–41

```
40 Возвращает bRecomputeNormals
```

<a id="sym-842433"></a>

## UAvaSubdivideModifier::SetType

Plugins/VirtualProduction/Avalanche/Source/AvalancheModifiers/Public/Modifiers/AvaSubdivideModifier.h, строка 44 · prototype

```
void UAvaSubdivideModifier::SetType(EAvaSubdivisionType InType)
```

[Разбор связанной реализации](symbols-0842.md#sym-841772)

<a id="sym-842434"></a>

## UAvaSubdivideModifier::GetType

Plugins/VirtualProduction/Avalanche/Source/AvalancheModifiers/Public/Modifiers/AvaSubdivideModifier.h, строка 47 · function

```
EAvaSubdivisionType UAvaSubdivideModifier::GetType() const
```

AST · строки 47–50

```
49 Возвращает Type
```

<a id="sym-842435"></a>

## UAvaSubdivideModifier::PostEditChangeProperty

Plugins/VirtualProduction/Avalanche/Source/AvalancheModifiers/Public/Modifiers/AvaSubdivideModifier.h, строка 55 · prototype

```
void UAvaSubdivideModifier::PostEditChangeProperty(FPropertyChangedEvent & PropertyChangedEvent)
```

[Разбор связанной реализации](symbols-0842.md#sym-841769)

<a id="sym-842436"></a>

## UAvaSubdivideModifier::OnModifierCDOSetup

Plugins/VirtualProduction/Avalanche/Source/AvalancheModifiers/Public/Modifiers/AvaSubdivideModifier.h, строка 60 · prototype

```
void UAvaSubdivideModifier::OnModifierCDOSetup(FActorModifierCoreMetadata & InMetadata)
```

[Разбор связанной реализации](symbols-0842.md#sym-841764)

Комментарий исходника

```
~ Begin UActorModifierCoreBase
```

<a id="sym-842437"></a>

## UAvaSubdivideModifier::Apply

Plugins/VirtualProduction/Avalanche/Source/AvalancheModifiers/Public/Modifiers/AvaSubdivideModifier.h, строка 61 · prototype

```
void UAvaSubdivideModifier::Apply()
```

[Разбор связанной реализации](symbols-0842.md#sym-841765)

<a id="sym-842438"></a>

## UAvaSubdivideModifier::OnOptionsChanged

Plugins/VirtualProduction/Avalanche/Source/AvalancheModifiers/Public/Modifiers/AvaSubdivideModifier.h, строка 64 · prototype

```
void UAvaSubdivideModifier::OnOptionsChanged()
```

[Разбор связанной реализации](symbols-0842.md#sym-841773)

<a id="sym-842439"></a>

## UAvaTaperModifier::SetAmount

Plugins/VirtualProduction/Avalanche/Source/AvalancheModifiers/Public/Modifiers/AvaTaperModifier.h, строка 33 · prototype

```
void UAvaTaperModifier::SetAmount(float InAmount)
```

[Разбор связанной реализации](symbols-0842.md#sym-841781)

<a id="sym-842440"></a>

## UAvaTaperModifier::GetAmount

Plugins/VirtualProduction/Avalanche/Source/AvalancheModifiers/Public/Modifiers/AvaTaperModifier.h, строка 36 · function

```
float UAvaTaperModifier::GetAmount() const
```

AST · строки 36–39

```
38 Возвращает Amount
```

<a id="sym-842441"></a>

## UAvaTaperModifier::SetUpperExtent

Plugins/VirtualProduction/Avalanche/Source/AvalancheModifiers/Public/Modifiers/AvaTaperModifier.h, строка 42 · prototype

```
void UAvaTaperModifier::SetUpperExtent(float InUpperExtent)
```

[Разбор связанной реализации](symbols-0842.md#sym-841782)

<a id="sym-842442"></a>

## UAvaTaperModifier::GetUpperExtent

Plugins/VirtualProduction/Avalanche/Source/AvalancheModifiers/Public/Modifiers/AvaTaperModifier.h, строка 45 · function

```
float UAvaTaperModifier::GetUpperExtent() const
```

AST · строки 45–48

```
47 Возвращает UpperExtent
```

<a id="sym-842443"></a>

## UAvaTaperModifier::SetLowerExtent

Plugins/VirtualProduction/Avalanche/Source/AvalancheModifiers/Public/Modifiers/AvaTaperModifier.h, строка 51 · prototype

```
void UAvaTaperModifier::SetLowerExtent(float InLowerExtent)
```

[Разбор связанной реализации](symbols-0842.md#sym-841783)

<a id="sym-842444"></a>

## UAvaTaperModifier::GetLowerExtent

Plugins/VirtualProduction/Avalanche/Source/AvalancheModifiers/Public/Modifiers/AvaTaperModifier.h, строка 54 · function

```
float UAvaTaperModifier::GetLowerExtent() const
```

AST · строки 54–57

```
56 Возвращает LowerExtent
```

<a id="sym-842445"></a>

## UAvaTaperModifier::SetExtent

Plugins/VirtualProduction/Avalanche/Source/AvalancheModifiers/Public/Modifiers/AvaTaperModifier.h, строка 60 · prototype

```
void UAvaTaperModifier::SetExtent(EAvaTaperExtent InExtent)
```

[Разбор связанной реализации](symbols-0842.md#sym-841784)

<a id="sym-842446"></a>

## UAvaTaperModifier::GetExtent

Plugins/VirtualProduction/Avalanche/Source/AvalancheModifiers/Public/Modifiers/AvaTaperModifier.h, строка 63 · function

```
EAvaTaperExtent UAvaTaperModifier::GetExtent() const
```

AST · строки 63–66

```
65 Возвращает Extent
```

<a id="sym-842447"></a>

## UAvaTaperModifier::SetInterpolationType

Plugins/VirtualProduction/Avalanche/Source/AvalancheModifiers/Public/Modifiers/AvaTaperModifier.h, строка 69 · prototype

```
void UAvaTaperModifier::SetInterpolationType(EAvaTaperInterpolationType InInterpolationType)
```

[Разбор связанной реализации](symbols-0842.md#sym-841785)

<a id="sym-842448"></a>

## UAvaTaperModifier::GetInterpolationType

Plugins/VirtualProduction/Avalanche/Source/AvalancheModifiers/Public/Modifiers/AvaTaperModifier.h, строка 72 · function

```
EAvaTaperInterpolationType UAvaTaperModifier::GetInterpolationType() const
```

AST · строки 72–75

```
74 Возвращает InterpolationType
```

<a id="sym-842449"></a>

## UAvaTaperModifier::SetReferenceFrame

Plugins/VirtualProduction/Avalanche/Source/AvalancheModifiers/Public/Modifiers/AvaTaperModifier.h, строка 78 · prototype

```
void UAvaTaperModifier::SetReferenceFrame(EAvaTaperReferenceFrame InReferenceFrame)
```

[Разбор связанной реализации](symbols-0842.md#sym-841786)

<a id="sym-842450"></a>

## UAvaTaperModifier::GetReferenceFrame

Plugins/VirtualProduction/Avalanche/Source/AvalancheModifiers/Public/Modifiers/AvaTaperModifier.h, строка 81 · function

```
EAvaTaperReferenceFrame UAvaTaperModifier::GetReferenceFrame() const
```

AST · строки 81–84

```
83 Возвращает ReferenceFrame
```

<a id="sym-842451"></a>

## UAvaTaperModifier::SetResolution

Plugins/VirtualProduction/Avalanche/Source/AvalancheModifiers/Public/Modifiers/AvaTaperModifier.h, строка 88 · prototype

```
void UAvaTaperModifier::SetResolution(int32 InResolution)
```

[Разбор связанной реализации](symbols-0842.md#sym-841787)

<a id="sym-842452"></a>

## UAvaTaperModifier::GetResolution

Plugins/VirtualProduction/Avalanche/Source/AvalancheModifiers/Public/Modifiers/AvaTaperModifier.h, строка 92 · function

```
int32 UAvaTaperModifier::GetResolution() const
```

AST с фрагментами · строки 92–97

```
94 Объявляет — PRAGMA_DISABLE_DEPRECATION_WARNINGS return Resolution;
96 Операция — PRAGMA_ENABLE_DEPRECATION_WARNINGS
```

<a id="sym-842453"></a>

## UAvaTaperModifier::SetOffset

Plugins/VirtualProduction/Avalanche/Source/AvalancheModifiers/Public/Modifiers/AvaTaperModifier.h, строка 100 · prototype

```
void UAvaTaperModifier::SetOffset(FVector2D InOffset)
```

[Разбор связанной реализации](symbols-0842.md#sym-841788)

<a id="sym-842454"></a>

## UAvaTaperModifier::GetOffset

Plugins/VirtualProduction/Avalanche/Source/AvalancheModifiers/Public/Modifiers/AvaTaperModifier.h, строка 103 · function

```
FVector2D UAvaTaperModifier::GetOffset() const
```

AST · строки 103–106

```
105 Возвращает Offset
```

<a id="sym-842455"></a>

## UAvaTaperModifier::PostEditChangeProperty

Plugins/VirtualProduction/Avalanche/Source/AvalancheModifiers/Public/Modifiers/AvaTaperModifier.h, строка 111 · prototype

```
void UAvaTaperModifier::PostEditChangeProperty(FPropertyChangedEvent & PropertyChangedEvent)
```

[Разбор связанной реализации](symbols-0842.md#sym-841780)

<a id="sym-842456"></a>

## UAvaTaperModifier::OnModifierCDOSetup

Plugins/VirtualProduction/Avalanche/Source/AvalancheModifiers/Public/Modifiers/AvaTaperModifier.h, строка 116 · prototype

```
void UAvaTaperModifier::OnModifierCDOSetup(FActorModifierCoreMetadata & InMetadata)
```

[Разбор связанной реализации](symbols-0842.md#sym-841774)

Комментарий исходника

```
~ Begin UActorModifierCoreBase
```

<a id="sym-842457"></a>

## UAvaTaperModifier::Apply

Plugins/VirtualProduction/Avalanche/Source/AvalancheModifiers/Public/Modifiers/AvaTaperModifier.h, строка 117 · prototype

```
void UAvaTaperModifier::Apply()
```

[Разбор связанной реализации](symbols-0842.md#sym-841775)

<a id="sym-842458"></a>

## UAvaTaperModifier::CreateTaperTool

Plugins/VirtualProduction/Avalanche/Source/AvalancheModifiers/Public/Modifiers/AvaTaperModifier.h, строка 120 · prototype

```
void UAvaTaperModifier::CreateTaperTool()
```

[Разбор связанной реализации](symbols-0842.md#sym-841779)

<a id="sym-842459"></a>

## UAvaTaperModifier::OnParameterChanged

Plugins/VirtualProduction/Avalanche/Source/AvalancheModifiers/Public/Modifiers/AvaTaperModifier.h, строка 122 · prototype

```
void UAvaTaperModifier::OnParameterChanged()
```

[Разбор связанной реализации](symbols-0842.md#sym-841789)

<a id="sym-842460"></a>

## UAvaTaperModifier::GetRequiredOffset

Plugins/VirtualProduction/Avalanche/Source/AvalancheModifiers/Public/Modifiers/AvaTaperModifier.h, строка 124 · prototype

```
FVector2D UAvaTaperModifier::GetRequiredOffset() const
```

[Разбор связанной реализации](symbols-0842.md#sym-841790)

<a id="sym-842461"></a>

## UAvaTaperModifier::GetRequiredExtent

Plugins/VirtualProduction/Avalanche/Source/AvalancheModifiers/Public/Modifiers/AvaTaperModifier.h, строка 125 · prototype

```
FVector2D UAvaTaperModifier::GetRequiredExtent() const
```

[Разбор связанной реализации](symbols-0842.md#sym-841791)

<a id="sym-842462"></a>

## UAvaTaperModifier::GetSubdividersCuts

Plugins/VirtualProduction/Avalanche/Source/AvalancheModifiers/Public/Modifiers/AvaTaperModifier.h, строка 127 · prototype

```
int32 UAvaTaperModifier::GetSubdividersCuts() const
```

[Разбор связанной реализации](symbols-0842.md#sym-841792)

<a id="sym-842463"></a>

## UAvaTranslucentPriorityModifier::SetMode

Plugins/VirtualProduction/Avalanche/Source/AvalancheModifiers/Public/Modifiers/AvaTranslucentPriorityModifier.h, строка 35 · prototype

```
void UAvaTranslucentPriorityModifier::SetMode(EAvaTranslucentPriorityModifierMode InMode)
```

[Разбор связанной реализации](symbols-0842.md#sym-841804)

<a id="sym-842464"></a>

## UAvaTranslucentPriorityModifier::GetMode

Plugins/VirtualProduction/Avalanche/Source/AvalancheModifiers/Public/Modifiers/AvaTranslucentPriorityModifier.h, строка 38 · function

```
EAvaTranslucentPriorityModifierMode UAvaTranslucentPriorityModifier::GetMode() const
```

AST · строки 38–41

```
40 Возвращает Mode
```

<a id="sym-842465"></a>

## UAvaTranslucentPriorityModifier::SetCameraActor

Plugins/VirtualProduction/Avalanche/Source/AvalancheModifiers/Public/Modifiers/AvaTranslucentPriorityModifier.h, строка 44 · prototype

```
void UAvaTranslucentPriorityModifier::SetCameraActor(ACameraActor * InCameraActor)
```

[Разбор связанной реализации](symbols-0842.md#sym-841805)

<a id="sym-842466"></a>

## UAvaTranslucentPriorityModifier::GetCameraActor

Plugins/VirtualProduction/Avalanche/Source/AvalancheModifiers/Public/Modifiers/AvaTranslucentPriorityModifier.h, строка 47 · function

```
ACameraActor * UAvaTranslucentPriorityModifier::GetCameraActor() const
```

Возвращает результат CameraActorWeak.Get без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 47–50

```
49 Возвращает CameraActorWeak.Get()
```

<a id="sym-842467"></a>

## UAvaTranslucentPriorityModifier::SetCameraActorWeak

Plugins/VirtualProduction/Avalanche/Source/AvalancheModifiers/Public/Modifiers/AvaTranslucentPriorityModifier.h, строка 52 · prototype

```
void UAvaTranslucentPriorityModifier::SetCameraActorWeak(const TWeakObjectPtr<ACameraActor> & InCameraActor)
```

[Разбор связанной реализации](symbols-0842.md#sym-841806)

<a id="sym-842468"></a>

## UAvaTranslucentPriorityModifier::GetCameraActorWeak

Plugins/VirtualProduction/Avalanche/Source/AvalancheModifiers/Public/Modifiers/AvaTranslucentPriorityModifier.h, строка 54 · function

```
TWeakObjectPtr<ACameraActor> UAvaTranslucentPriorityModifier::GetCameraActorWeak() const
```

AST · строки 54–57

```
56 Возвращает CameraActorWeak
```

<a id="sym-842469"></a>

## UAvaTranslucentPriorityModifier::SetSortPriority

Plugins/VirtualProduction/Avalanche/Source/AvalancheModifiers/Public/Modifiers/AvaTranslucentPriorityModifier.h, строка 60 · prototype

```
void UAvaTranslucentPriorityModifier::SetSortPriority(int32 InSortPriority)
```

[Разбор связанной реализации](symbols-0842.md#sym-841807)

<a id="sym-842470"></a>

## UAvaTranslucentPriorityModifier::GetSortPriority

Plugins/VirtualProduction/Avalanche/Source/AvalancheModifiers/Public/Modifiers/AvaTranslucentPriorityModifier.h, строка 63 · function

```
int32 UAvaTranslucentPriorityModifier::GetSortPriority() const
```

AST · строки 63–66

```
65 Возвращает SortPriority
```

<a id="sym-842471"></a>

## UAvaTranslucentPriorityModifier::SetSortPriorityOffset

Plugins/VirtualProduction/Avalanche/Source/AvalancheModifiers/Public/Modifiers/AvaTranslucentPriorityModifier.h, строка 69 · prototype

```
void UAvaTranslucentPriorityModifier::SetSortPriorityOffset(int32 InOffset)
```

[Разбор связанной реализации](symbols-0842.md#sym-841808)

<a id="sym-842472"></a>

## UAvaTranslucentPriorityModifier::GetSortPriorityOffset

Plugins/VirtualProduction/Avalanche/Source/AvalancheModifiers/Public/Modifiers/AvaTranslucentPriorityModifier.h, строка 72 · function

```
int32 UAvaTranslucentPriorityModifier::GetSortPriorityOffset() const
```

AST · строки 72–75

```
74 Возвращает SortPriorityOffset
```

<a id="sym-842473"></a>

## UAvaTranslucentPriorityModifier::SetSortPriorityStep

Plugins/VirtualProduction/Avalanche/Source/AvalancheModifiers/Public/Modifiers/AvaTranslucentPriorityModifier.h, строка 78 · prototype

```
void UAvaTranslucentPriorityModifier::SetSortPriorityStep(int32 InStep)
```

[Разбор связанной реализации](symbols-0842.md#sym-841809)

<a id="sym-842474"></a>

## UAvaTranslucentPriorityModifier::GetSortPriorityStep

Plugins/VirtualProduction/Avalanche/Source/AvalancheModifiers/Public/Modifiers/AvaTranslucentPriorityModifier.h, строка 81 · function

```
int32 UAvaTranslucentPriorityModifier::GetSortPriorityStep() const
```

AST · строки 81–84

```
83 Возвращает SortPriorityStep
```

<a id="sym-842475"></a>

## UAvaTranslucentPriorityModifier::SetIncludeChildren

Plugins/VirtualProduction/Avalanche/Source/AvalancheModifiers/Public/Modifiers/AvaTranslucentPriorityModifier.h, строка 87 · prototype

```
void UAvaTranslucentPriorityModifier::SetIncludeChildren(bool bInIncludeChildren)
```

[Разбор связанной реализации](symbols-0842.md#sym-841810)

<a id="sym-842476"></a>

## UAvaTranslucentPriorityModifier::GetIncludeChildren

Plugins/VirtualProduction/Avalanche/Source/AvalancheModifiers/Public/Modifiers/AvaTranslucentPriorityModifier.h, строка 90 · function

```
bool UAvaTranslucentPriorityModifier::GetIncludeChildren() const
```

AST · строки 90–93

```
92 Возвращает bIncludeChildren
```

<a id="sym-842477"></a>

## UAvaTranslucentPriorityModifier::PostLoad

Plugins/VirtualProduction/Avalanche/Source/AvalancheModifiers/Public/Modifiers/AvaTranslucentPriorityModifier.h, строка 97 · prototype

```
void UAvaTranslucentPriorityModifier::PostLoad()
```

[Разбор связанной реализации](symbols-0842.md#sym-841802)

Комментарий исходника

```
~ Begin UObject
```

<a id="sym-842478"></a>

## UAvaTranslucentPriorityModifier::PostEditChangeProperty

Plugins/VirtualProduction/Avalanche/Source/AvalancheModifiers/Public/Modifiers/AvaTranslucentPriorityModifier.h, строка 99 · prototype

```
void UAvaTranslucentPriorityModifier::PostEditChangeProperty(FPropertyChangedEvent & PropertyChangedEvent)
```

[Разбор связанной реализации](symbols-0842.md#sym-841803)

<a id="sym-842479"></a>

## UAvaTranslucentPriorityModifier::OnModifierCDOSetup

Plugins/VirtualProduction/Avalanche/Source/AvalancheModifiers/Public/Modifiers/AvaTranslucentPriorityModifier.h, строка 104 · prototype

```
void UAvaTranslucentPriorityModifier::OnModifierCDOSetup(FActorModifierCoreMetadata & InMetadata)
```

[Разбор связанной реализации](symbols-0842.md#sym-841793)

Комментарий исходника

```
~ Begin UActorModifierCoreBase
```

<a id="sym-842480"></a>

## UAvaTranslucentPriorityModifier::OnModifierAdded

Plugins/VirtualProduction/Avalanche/Source/AvalancheModifiers/Public/Modifiers/AvaTranslucentPriorityModifier.h, строка 105 · prototype

```
void UAvaTranslucentPriorityModifier::OnModifierAdded(EActorModifierCoreEnableReason InReason)
```

[Разбор связанной реализации](symbols-0842.md#sym-841794)

<a id="sym-842481"></a>

## UAvaTranslucentPriorityModifier::OnModifierRemoved

Plugins/VirtualProduction/Avalanche/Source/AvalancheModifiers/Public/Modifiers/AvaTranslucentPriorityModifier.h, строка 106 · prototype

```
void UAvaTranslucentPriorityModifier::OnModifierRemoved(EActorModifierCoreDisableReason InReason)
```

[Разбор связанной реализации](symbols-0842.md#sym-841795)

<a id="sym-842482"></a>

## UAvaTranslucentPriorityModifier::SavePreState

Plugins/VirtualProduction/Avalanche/Source/AvalancheModifiers/Public/Modifiers/AvaTranslucentPriorityModifier.h, строка 107 · prototype

```
void UAvaTranslucentPriorityModifier::SavePreState()
```

[Разбор связанной реализации](symbols-0842.md#sym-841796)

<a id="sym-842483"></a>

## UAvaTranslucentPriorityModifier::RestorePreState

Plugins/VirtualProduction/Avalanche/Source/AvalancheModifiers/Public/Modifiers/AvaTranslucentPriorityModifier.h, строка 108 · prototype

```
void UAvaTranslucentPriorityModifier::RestorePreState()
```

[Разбор связанной реализации](symbols-0842.md#sym-841798)

<a id="sym-842484"></a>

## UAvaTranslucentPriorityModifier::Apply

Plugins/VirtualProduction/Avalanche/Source/AvalancheModifiers/Public/Modifiers/AvaTranslucentPriorityModifier.h, строка 109 · prototype

```
void UAvaTranslucentPriorityModifier::Apply()
```

[Разбор связанной реализации](symbols-0842.md#sym-841799)

<a id="sym-842485"></a>

## UAvaTranslucentPriorityModifier::OnModifierDisabled

Plugins/VirtualProduction/Avalanche/Source/AvalancheModifiers/Public/Modifiers/AvaTranslucentPriorityModifier.h, строка 110 · prototype

```
void UAvaTranslucentPriorityModifier::OnModifierDisabled(EActorModifierCoreDisableReason InReason)
```

[Разбор связанной реализации](symbols-0842.md#sym-841800)

<a id="sym-842486"></a>

## UAvaTranslucentPriorityModifier::OnModifiedActorTransformed

Plugins/VirtualProduction/Avalanche/Source/AvalancheModifiers/Public/Modifiers/AvaTranslucentPriorityModifier.h, строка 111 · prototype

```
void UAvaTranslucentPriorityModifier::OnModifiedActorTransformed()
```

[Разбор связанной реализации](symbols-0842.md#sym-841801)

<a id="sym-842487"></a>

## UAvaTranslucentPriorityModifier::OnSceneTreeTrackedActorChildrenChanged

Plugins/VirtualProduction/Avalanche/Source/AvalancheModifiers/Public/Modifiers/AvaTranslucentPriorityModifier.h, строка 115 · prototype

```
void UAvaTranslucentPriorityModifier::OnSceneTreeTrackedActorChildrenChanged(int32 InIdx,const TSet<TWeakObjectPtr<AActor>> & InPreviousChildrenActors,const TSet<TWeakObjectPtr<AActor>> & InNewChildrenActors)
```

[Разбор связанной реализации](symbols-0842.md#sym-841811)

Комментарий исходника

```
~ Begin IAvaSceneTreeUpdateModifierExtension
```

<a id="sym-842488"></a>

## UAvaTranslucentPriorityModifier::OnSceneTreeTrackedActorDirectChildrenChanged

Plugins/VirtualProduction/Avalanche/Source/AvalancheModifiers/Public/Modifiers/AvaTranslucentPriorityModifier.h, строка 116 · prototype

```
void UAvaTranslucentPriorityModifier::OnSceneTreeTrackedActorDirectChildrenChanged(int32 InIdx,const TArray<TWeakObjectPtr<AActor>> & InPreviousChildrenActors,const TArray<TWeakObjectPtr<AActor>> & InNewChildrenActors)
```

[Разбор связанной реализации](symbols-0842.md#sym-841812)

<a id="sym-842489"></a>

## UAvaTranslucentPriorityModifier::OnSceneTreeTrackedActorRearranged

Plugins/VirtualProduction/Avalanche/Source/AvalancheModifiers/Public/Modifiers/AvaTranslucentPriorityModifier.h, строка 117 · prototype

```
void UAvaTranslucentPriorityModifier::OnSceneTreeTrackedActorRearranged(int32 InIdx,AActor * InRearrangedActor)
```

[Разбор связанной реализации](symbols-0842.md#sym-841813)

<a id="sym-842490"></a>

## UAvaTranslucentPriorityModifier::GetRenderStateDirtyEventTypes

Plugins/VirtualProduction/Avalanche/Source/AvalancheModifiers/Public/Modifiers/AvaTranslucentPriorityModifier.h, строка 121 · prototype

```
UE::ActorModifierCore::ERenderStateDirtyReason UAvaTranslucentPriorityModifier::GetRenderStateDirtyEventTypes() const
```

[Разбор связанной реализации](symbols-0842.md#sym-841814)

Комментарий исходника

```
~ Begin IAvaRenderStateUpdateExtension
```

<a id="sym-842491"></a>

## UAvaTranslucentPriorityModifier::OnRenderStateUpdated

Plugins/VirtualProduction/Avalanche/Source/AvalancheModifiers/Public/Modifiers/AvaTranslucentPriorityModifier.h, строка 122 · prototype

```
void UAvaTranslucentPriorityModifier::OnRenderStateUpdated(AActor * InActor,UActorComponent * InComponent)
```

[Разбор связанной реализации](symbols-0842.md#sym-841815)

<a id="sym-842492"></a>

## UAvaTranslucentPriorityModifier::OnTransformUpdated

Plugins/VirtualProduction/Avalanche/Source/AvalancheModifiers/Public/Modifiers/AvaTranslucentPriorityModifier.h, строка 126 · prototype

```
void UAvaTranslucentPriorityModifier::OnTransformUpdated(AActor * InActor,bool bInParentMoved)
```

[Разбор связанной реализации](symbols-0842.md#sym-841816)

Комментарий исходника

```
~ Begin IAvaTransformUpdateExtension
```

<a id="sym-842493"></a>

## UAvaTranslucentPriorityModifier::OnModeChanged

Plugins/VirtualProduction/Avalanche/Source/AvalancheModifiers/Public/Modifiers/AvaTranslucentPriorityModifier.h, строка 129 · prototype

```
void UAvaTranslucentPriorityModifier::OnModeChanged()
```

[Разбор связанной реализации](symbols-0842.md#sym-841817)

<a id="sym-842494"></a>

## UAvaTranslucentPriorityModifier::OnCameraActorChanged

Plugins/VirtualProduction/Avalanche/Source/AvalancheModifiers/Public/Modifiers/AvaTranslucentPriorityModifier.h, строка 130 · prototype

```
void UAvaTranslucentPriorityModifier::OnCameraActorChanged()
```

[Разбор связанной реализации](symbols-0842.md#sym-841818)

<a id="sym-842495"></a>

## UAvaTranslucentPriorityModifier::OnSortPriorityChanged

Plugins/VirtualProduction/Avalanche/Source/AvalancheModifiers/Public/Modifiers/AvaTranslucentPriorityModifier.h, строка 131 · prototype

```
void UAvaTranslucentPriorityModifier::OnSortPriorityChanged()
```

[Разбор связанной реализации](symbols-0842.md#sym-841819)

<a id="sym-842496"></a>

## UAvaTranslucentPriorityModifier::OnSortPriorityLevelGlobalsChanged

Plugins/VirtualProduction/Avalanche/Source/AvalancheModifiers/Public/Modifiers/AvaTranslucentPriorityModifier.h, строка 132 · prototype

```
void UAvaTranslucentPriorityModifier::OnSortPriorityLevelGlobalsChanged() const
```

[Разбор связанной реализации](symbols-0842.md#sym-841820)

<a id="sym-842497"></a>

## UAvaTranslucentPriorityModifier::OnIncludeChildrenChanged

Plugins/VirtualProduction/Avalanche/Source/AvalancheModifiers/Public/Modifiers/AvaTranslucentPriorityModifier.h, строка 133 · prototype

```
void UAvaTranslucentPriorityModifier::OnIncludeChildrenChanged()
```

[Разбор связанной реализации](symbols-0842.md#sym-841822)

<a id="sym-842498"></a>

## UAvaTranslucentPriorityModifier::OnGlobalSortPriorityOffsetChanged

Plugins/VirtualProduction/Avalanche/Source/AvalancheModifiers/Public/Modifiers/AvaTranslucentPriorityModifier.h, строка 135 · prototype

```
void UAvaTranslucentPriorityModifier::OnGlobalSortPriorityOffsetChanged()
```

[Разбор связанной реализации](symbols-0842.md#sym-841821)

<a id="sym-842499"></a>

## UAvaTranslucentPriorityModifier::GetDefaultCameraActor

Plugins/VirtualProduction/Avalanche/Source/AvalancheModifiers/Public/Modifiers/AvaTranslucentPriorityModifier.h, строка 137 · prototype

```
ACameraActor * UAvaTranslucentPriorityModifier::GetDefaultCameraActor() const
```

[Разбор связанной реализации](symbols-0842.md#sym-841823)

<a id="sym-842500"></a>

## UAvaVisibilityModifier::SetInvertVisibility

Plugins/VirtualProduction/Avalanche/Source/AvalancheModifiers/Public/Modifiers/AvaVisibilityModifier.h, строка 21 · prototype

```
void UAvaVisibilityModifier::SetInvertVisibility(bool bInInvertVisibility)
```

[Разбор связанной реализации](symbols-0842.md#sym-841831)

Комментарий исходника

```
Sets the child index range to hide instead of showing.
```

<a id="sym-842501"></a>

## UAvaVisibilityModifier::GetInvertVisibility

Plugins/VirtualProduction/Avalanche/Source/AvalancheModifiers/Public/Modifiers/AvaVisibilityModifier.h, строка 25 · function

```
bool UAvaVisibilityModifier::GetInvertVisibility() const
```

AST · строки 25–28

```
27 Возвращает bInvertVisibility
```

<a id="sym-842502"></a>

## UAvaVisibilityModifier::SetIndex

Plugins/VirtualProduction/Avalanche/Source/AvalancheModifiers/Public/Modifiers/AvaVisibilityModifier.h, строка 31 · prototype

```
void UAvaVisibilityModifier::SetIndex(int32 InIndex)
```

[Разбор связанной реализации](symbols-0842.md#sym-841832)

<a id="sym-842503"></a>

## UAvaVisibilityModifier::GetIndex

Plugins/VirtualProduction/Avalanche/Source/AvalancheModifiers/Public/Modifiers/AvaVisibilityModifier.h, строка 34 · function

```
int32 UAvaVisibilityModifier::GetIndex() const
```

AST · строки 34–37

```
36 Возвращает Index
```

<a id="sym-842504"></a>

## UAvaVisibilityModifier::SetTreatAsRange

Plugins/VirtualProduction/Avalanche/Source/AvalancheModifiers/Public/Modifiers/AvaVisibilityModifier.h, строка 40 · prototype

```
void UAvaVisibilityModifier::SetTreatAsRange(bool bInTreatAsRange)
```

[Разбор связанной реализации](symbols-0842.md#sym-841826)

<a id="sym-842505"></a>

## UAvaVisibilityModifier::GetTreatAsRange

Plugins/VirtualProduction/Avalanche/Source/AvalancheModifiers/Public/Modifiers/AvaVisibilityModifier.h, строка 43 · function

```
bool UAvaVisibilityModifier::GetTreatAsRange() const
```

AST · строки 43–46

```
45 Возвращает bTreatAsRange
```

<a id="sym-842506"></a>

## UAvaVisibilityModifier::SetSkipWhenHidden

Plugins/VirtualProduction/Avalanche/Source/AvalancheModifiers/Public/Modifiers/AvaVisibilityModifier.h, строка 49 · prototype

```
void UAvaVisibilityModifier::SetSkipWhenHidden(bool bInSkip)
```

[Разбор связанной реализации](symbols-0842.md#sym-841827)

<a id="sym-842507"></a>

## UAvaVisibilityModifier::GetSkipWhenHidden

Plugins/VirtualProduction/Avalanche/Source/AvalancheModifiers/Public/Modifiers/AvaVisibilityModifier.h, строка 52 · function

```
bool UAvaVisibilityModifier::GetSkipWhenHidden() const
```

AST · строки 52–55

```
54 Возвращает bSkipWhenHidden
```

<a id="sym-842508"></a>

## UAvaVisibilityModifier::PostEditChangeProperty

Plugins/VirtualProduction/Avalanche/Source/AvalancheModifiers/Public/Modifiers/AvaVisibilityModifier.h, строка 60 · prototype

```
void UAvaVisibilityModifier::PostEditChangeProperty(FPropertyChangedEvent & PropertyChangedEvent)
```

[Разбор связанной реализации](symbols-0842.md#sym-841825)

<a id="sym-842509"></a>

## UAvaVisibilityModifier::OnModifierCDOSetup

Plugins/VirtualProduction/Avalanche/Source/AvalancheModifiers/Public/Modifiers/AvaVisibilityModifier.h, строка 65 · prototype

```
void UAvaVisibilityModifier::OnModifierCDOSetup(FActorModifierCoreMetadata & InMetadata)
```

[Разбор связанной реализации](symbols-0842.md#sym-841828)

Комментарий исходника

```
~ Begin UActorModifierCoreBase
```

<a id="sym-842510"></a>

## UAvaVisibilityModifier::OnModifiedActorTransformed

Plugins/VirtualProduction/Avalanche/Source/AvalancheModifiers/Public/Modifiers/AvaVisibilityModifier.h, строка 66 · prototype

```
void UAvaVisibilityModifier::OnModifiedActorTransformed()
```

[Разбор связанной реализации](symbols-0842.md#sym-841829)

<a id="sym-842511"></a>

## UAvaVisibilityModifier::Apply

Plugins/VirtualProduction/Avalanche/Source/AvalancheModifiers/Public/Modifiers/AvaVisibilityModifier.h, строка 67 · prototype

```
void UAvaVisibilityModifier::Apply()
```

[Разбор связанной реализации](symbols-0842.md#sym-841824)

<a id="sym-842512"></a>

## UAvaVisibilityModifier::OnActorVisibilityChanged

Plugins/VirtualProduction/Avalanche/Source/AvalancheModifiers/Public/Modifiers/AvaVisibilityModifier.h, строка 71 · prototype

```
void UAvaVisibilityModifier::OnActorVisibilityChanged(AActor * InActor)
```

[Разбор связанной реализации](symbols-0842.md#sym-841830)

Комментарий исходника

```
~ Begin IAvaRenderStateUpdateExtension
```

<a id="sym-842513"></a>

## UAvaVisibilityModifier::IsChildActorHidden

Plugins/VirtualProduction/Avalanche/Source/AvalancheModifiers/Public/Modifiers/AvaVisibilityModifier.h, строка 75 · prototype

```
bool UAvaVisibilityModifier::IsChildActorHidden(AActor * InActor) const
```

[Разбор связанной реализации](symbols-0842.md#sym-841833)

Комментарий исходника

```
Used by other modifiers of this class to check if we are hiding an actor
```

<a id="sym-842514"></a>

## UAvaVisibilityModifier::GetFirstModifierAbove

Plugins/VirtualProduction/Avalanche/Source/AvalancheModifiers/Public/Modifiers/AvaVisibilityModifier.h, строка 78 · prototype

```
UAvaVisibilityModifier * UAvaVisibilityModifier::GetFirstModifierAbove(AActor * InActor)
```

[Разбор связанной реализации](symbols-0842.md#sym-841834)

Комментарий исходника

```
Get first visibility modifier found above this actor
```

<a id="sym-842515"></a>

## UAvaVisibilityModifier::GetModifiersAbove

Plugins/VirtualProduction/Avalanche/Source/AvalancheModifiers/Public/Modifiers/AvaVisibilityModifier.h, строка 79 · prototype

```
TArray<UAvaVisibilityModifier * > UAvaVisibilityModifier::GetModifiersAbove(AActor * InActor)
```

[Разбор связанной реализации](symbols-0842.md#sym-841835)

<a id="sym-842516"></a>

## UAvaVisibilityModifier::GetDirectChildren

Plugins/VirtualProduction/Avalanche/Source/AvalancheModifiers/Public/Modifiers/AvaVisibilityModifier.h, строка 82 · prototype

```
AActor * UAvaVisibilityModifier::GetDirectChildren(AActor * InParentActor,AActor * InChildActor)
```

[Разбор связанной реализации](symbols-0842.md#sym-841836)

Комментарий исходника

```
Will find the direct children of InParentActor that contains this child actor
```

<a id="sym-842517"></a>

## FAvaBooleanModifierProfiler::SetupProfilingStats

Plugins/VirtualProduction/Avalanche/Source/AvalancheModifiers/Public/Profilers/AvaBooleanModifierProfiler.h, строка 16 · prototype

```
void FAvaBooleanModifierProfiler::SetupProfilingStats()
```

[Разбор связанной реализации](symbols-0842.md#sym-841837)

Комментарий исходника

```
~ Begin FActorModifierCoreProfiler
```

<a id="sym-842518"></a>

## FAvaBooleanModifierProfiler::BeginProfiling

Plugins/VirtualProduction/Avalanche/Source/AvalancheModifiers/Public/Profilers/AvaBooleanModifierProfiler.h, строка 17 · prototype

```
void FAvaBooleanModifierProfiler::BeginProfiling()
```

[Разбор связанной реализации](symbols-0842.md#sym-841838)

<a id="sym-842519"></a>

## FAvaBooleanModifierProfiler::EndProfiling

Plugins/VirtualProduction/Avalanche/Source/AvalancheModifiers/Public/Profilers/AvaBooleanModifierProfiler.h, строка 18 · prototype

```
void FAvaBooleanModifierProfiler::EndProfiling()
```

[Разбор связанной реализации](symbols-0842.md#sym-841839)

<a id="sym-842520"></a>

## FAvaBooleanModifierProfiler::GetMainProfilingStats

Plugins/VirtualProduction/Avalanche/Source/AvalancheModifiers/Public/Profilers/AvaBooleanModifierProfiler.h, строка 19 · prototype

```
TSet<FName> FAvaBooleanModifierProfiler::GetMainProfilingStats() const
```

[Разбор связанной реализации](symbols-0842.md#sym-841840)

<a id="sym-842521"></a>

## FAvaBooleanModifierProfiler::GetChannelInfo

Plugins/VirtualProduction/Avalanche/Source/AvalancheModifiers/Public/Profilers/AvaBooleanModifierProfiler.h, строка 22 · prototype

```
FAvaBooleanModifierSharedChannelInfo FAvaBooleanModifierProfiler::GetChannelInfo() const
```

[Разбор связанной реализации](symbols-0842.md#sym-841841)

<a id="sym-842522"></a>

## FAvaGeometryModifierProfiler::SetupProfilingStats

Plugins/VirtualProduction/Avalanche/Source/AvalancheModifiers/Public/Profilers/AvaGeometryModifierProfiler.h, строка 19 · prototype

```
void FAvaGeometryModifierProfiler::SetupProfilingStats()
```

[Разбор связанной реализации](symbols-0842.md#sym-841842)

Комментарий исходника

```
~ Begin FActorModifierCoreProfiler
```

<a id="sym-842523"></a>

## FAvaGeometryModifierProfiler::BeginProfiling

Plugins/VirtualProduction/Avalanche/Source/AvalancheModifiers/Public/Profilers/AvaGeometryModifierProfiler.h, строка 20 · prototype

```
void FAvaGeometryModifierProfiler::BeginProfiling()
```

[Разбор связанной реализации](symbols-0842.md#sym-841843)

<a id="sym-842524"></a>

## FAvaGeometryModifierProfiler::EndProfiling

Plugins/VirtualProduction/Avalanche/Source/AvalancheModifiers/Public/Profilers/AvaGeometryModifierProfiler.h, строка 21 · prototype

```
void FAvaGeometryModifierProfiler::EndProfiling()
```

[Разбор связанной реализации](symbols-0842.md#sym-841845)

<a id="sym-842525"></a>

## FAvaGeometryModifierProfiler::GetMainProfilingStats

Plugins/VirtualProduction/Avalanche/Source/AvalancheModifiers/Public/Profilers/AvaGeometryModifierProfiler.h, строка 22 · prototype

```
TSet<FName> FAvaGeometryModifierProfiler::GetMainProfilingStats() const
```

[Разбор связанной реализации](symbols-0842.md#sym-841847)

<a id="sym-842526"></a>

## FAvaGeometryModifierProfiler::GetVertexIn

Plugins/VirtualProduction/Avalanche/Source/AvalancheModifiers/Public/Profilers/AvaGeometryModifierProfiler.h, строка 25 · prototype

```
int32 FAvaGeometryModifierProfiler::GetVertexIn() const
```

[Разбор связанной реализации](symbols-0842.md#sym-841848)

<a id="sym-842527"></a>

## FAvaGeometryModifierProfiler::GetVertexOut

Plugins/VirtualProduction/Avalanche/Source/AvalancheModifiers/Public/Profilers/AvaGeometryModifierProfiler.h, строка 26 · prototype

```
int32 FAvaGeometryModifierProfiler::GetVertexOut() const
```

[Разбор связанной реализации](symbols-0842.md#sym-841849)

<a id="sym-842528"></a>

## FAvaGeometryModifierProfiler::GetTriangleIn

Plugins/VirtualProduction/Avalanche/Source/AvalancheModifiers/Public/Profilers/AvaGeometryModifierProfiler.h, строка 27 · prototype

```
int32 FAvaGeometryModifierProfiler::GetTriangleIn() const
```

[Разбор связанной реализации](symbols-0842.md#sym-841850)

<a id="sym-842529"></a>

## FAvaGeometryModifierProfiler::GetTriangleOut

Plugins/VirtualProduction/Avalanche/Source/AvalancheModifiers/Public/Profilers/AvaGeometryModifierProfiler.h, строка 28 · prototype

```
int32 FAvaGeometryModifierProfiler::GetTriangleOut() const
```

[Разбор связанной реализации](symbols-0842.md#sym-841851)

<a id="sym-842530"></a>

## FAvaGeometryModifierProfiler::GetEdgeIn

Plugins/VirtualProduction/Avalanche/Source/AvalancheModifiers/Public/Profilers/AvaGeometryModifierProfiler.h, строка 29 · prototype

```
int32 FAvaGeometryModifierProfiler::GetEdgeIn() const
```

[Разбор связанной реализации](symbols-0842.md#sym-841852)

<a id="sym-842531"></a>

## FAvaGeometryModifierProfiler::GetEdgeOut

Plugins/VirtualProduction/Avalanche/Source/AvalancheModifiers/Public/Profilers/AvaGeometryModifierProfiler.h, строка 30 · prototype

```
int32 FAvaGeometryModifierProfiler::GetEdgeOut() const
```

[Разбор связанной реализации](symbols-0842.md#sym-841853)

<a id="sym-842532"></a>

## UAvaBooleanModifierShared::TrackModifierChannel

Plugins/VirtualProduction/Avalanche/Source/AvalancheModifiers/Public/Shared/AvaBooleanModifierShared.h, строка 58 · prototype

```
void UAvaBooleanModifierShared::TrackModifierChannel(UAvaBooleanModifier * InModifier)
```

[Разбор связанной реализации](symbols-0842.md#sym-841862)

Комментарий исходника

```
Track a modifier on a channel
```

<a id="sym-842533"></a>

## UAvaBooleanModifierShared::UntrackModifierChannel

Plugins/VirtualProduction/Avalanche/Source/AvalancheModifiers/Public/Shared/AvaBooleanModifierShared.h, строка 61 · prototype

```
void UAvaBooleanModifierShared::UntrackModifierChannel(UAvaBooleanModifier * InModifier)
```

[Разбор связанной реализации](symbols-0842.md#sym-841863)

Комментарий исходника

```
Untrack a modifier from a channel
```

<a id="sym-842534"></a>

## UAvaBooleanModifierShared::UpdateModifierChannel

Plugins/VirtualProduction/Avalanche/Source/AvalancheModifiers/Public/Shared/AvaBooleanModifierShared.h, строка 64 · prototype

```
void UAvaBooleanModifierShared::UpdateModifierChannel(UAvaBooleanModifier * InModifier)
```

[Разбор связанной реализации](symbols-0842.md#sym-841864)

Комментарий исходника

```
Updates and refresh modifier channel
```

<a id="sym-842535"></a>

## UAvaBooleanModifierShared::GetChannelCount

Plugins/VirtualProduction/Avalanche/Source/AvalancheModifiers/Public/Shared/AvaBooleanModifierShared.h, строка 67 · prototype

```
uint8 UAvaBooleanModifierShared::GetChannelCount() const
```

[Разбор связанной реализации](symbols-0842.md#sym-841865)

Комментарий исходника

```
Get number of active channel
```

<a id="sym-842536"></a>

## UAvaBooleanModifierShared::GetChannelModifierCount

Plugins/VirtualProduction/Avalanche/Source/AvalancheModifiers/Public/Shared/AvaBooleanModifierShared.h, строка 70 · prototype

```
int32 UAvaBooleanModifierShared::GetChannelModifierCount(uint8 InChannel) const
```

[Разбор связанной реализации](symbols-0842.md#sym-841866)

Комментарий исходника

```
Get number of modifier active on that channel
```

<a id="sym-842537"></a>

## UAvaBooleanModifierShared::GetChannelModifierModeCount

Plugins/VirtualProduction/Avalanche/Source/AvalancheModifiers/Public/Shared/AvaBooleanModifierShared.h, строка 73 · prototype

```
int32 UAvaBooleanModifierShared::GetChannelModifierModeCount(uint8 InChannel,EAvaBooleanMode InMode) const
```

[Разбор связанной реализации](symbols-0842.md#sym-841867)

Комментарий исходника

```
Get number of modifier active on that channel with that mode set
```

<a id="sym-842538"></a>

## UAvaBooleanModifierShared::GetIntersectingModifiers

Plugins/VirtualProduction/Avalanche/Source/AvalancheModifiers/Public/Shared/AvaBooleanModifierShared.h, строка 76 · prototype

```
TSet<TWeakObjectPtr<UAvaBooleanModifier>> UAvaBooleanModifierShared::GetIntersectingModifiers(const UAvaBooleanModifier * InTargetModifier,FAvaBooleanModifierSharedChannelInfo * OutDesc=nullptr)
```

[Разбор связанной реализации](symbols-0842.md#sym-841854)

Комментарий исходника

```
Get all intersecting modifiers with the input target modifier
```

<a id="sym-842539"></a>

## UAvaBooleanModifierShared::TestIntersection

Plugins/VirtualProduction/Avalanche/Source/AvalancheModifiers/Public/Shared/AvaBooleanModifierShared.h, строка 80 · prototype

```
bool UAvaBooleanModifierShared::TestIntersection(const UE::Geometry::FDynamicMesh3 & InToolMesh,const FTransform & InToolTransform,const UE::Geometry::FDynamicMesh3 & InTargetMesh,const FTransform & InTargetTransform) const
```

[Разбор связанной реализации](symbols-0842.md#sym-841858)

Комментарий исходника

```
Tests if two meshes are intersecting, always pass the tool/mask mesh first
```

<a id="sym-842540"></a>

## FAvaTranslucentPriorityModifierComponentState::FAvaTranslucentPriorityModifierComponentState

Plugins/VirtualProduction/Avalanche/Source/AvalancheModifiers/Public/Shared/AvaTranslucentPriorityModifierShared.h, строка 22 · prototype

```
PRAGMA_DISABLE_DEPRECATION_WARNINGS FAvaTranslucentPriorityModifierComponentState::FAvaTranslucentPriorityModifierComponentState()
```

Явное объявление · строки 22–22

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-842541"></a>

## FAvaTranslucentPriorityModifierComponentState::FAvaTranslucentPriorityModifierComponentState

Plugins/VirtualProduction/Avalanche/Source/AvalancheModifiers/Public/Shared/AvaTranslucentPriorityModifierShared.h, строка 23 · function

```
FAvaTranslucentPriorityModifierComponentState::FAvaTranslucentPriorityModifierComponentState(UPrimitiveComponent * InComponent)
```

AST · строки 23–26

```
24 Инициализирует — : PrimitiveComponent(InComponent)
25 Пустое тело функции.
```

<a id="sym-842542"></a>

## FAvaTranslucentPriorityModifierComponentState::FAvaTranslucentPriorityModifierComponentState

Plugins/VirtualProduction/Avalanche/Source/AvalancheModifiers/Public/Shared/AvaTranslucentPriorityModifierShared.h, строка 27 · prototype

```
FAvaTranslucentPriorityModifierComponentState::FAvaTranslucentPriorityModifierComponentState(const FAvaTranslucentPriorityModifierComponentState &)
```

Явное объявление · строки 27–27

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-842543"></a>

## FAvaTranslucentPriorityModifierComponentState::FAvaTranslucentPriorityModifierComponentState

Plugins/VirtualProduction/Avalanche/Source/AvalancheModifiers/Public/Shared/AvaTranslucentPriorityModifierShared.h, строка 28 · prototype

```
FAvaTranslucentPriorityModifierComponentState::FAvaTranslucentPriorityModifierComponentState(FAvaTranslucentPriorityModifierComponentState &&)
```

Явное объявление · строки 28–28

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-842544"></a>

## FAvaTranslucentPriorityModifierComponentState::operator =

Plugins/VirtualProduction/Avalanche/Source/AvalancheModifiers/Public/Shared/AvaTranslucentPriorityModifierShared.h, строка 29 · prototype

```
FAvaTranslucentPriorityModifierComponentState & FAvaTranslucentPriorityModifierComponentState::operator =(const FAvaTranslucentPriorityModifierComponentState &)
```

Явное объявление · строки 29–29

```
Оператор задан по умолчанию. Компилятор формирует соответствующую специальную операцию для полей и базовых классов по правилам C++.
```

<a id="sym-842545"></a>

## FAvaTranslucentPriorityModifierComponentState::operator =

Plugins/VirtualProduction/Avalanche/Source/AvalancheModifiers/Public/Shared/AvaTranslucentPriorityModifierShared.h, строка 30 · prototype

```
FAvaTranslucentPriorityModifierComponentState & FAvaTranslucentPriorityModifierComponentState::operator =(FAvaTranslucentPriorityModifierComponentState &&)
```

Явное объявление · строки 30–30

```
Оператор задан по умолчанию. Компилятор формирует соответствующую специальную операцию для полей и базовых классов по правилам C++.
```

<a id="sym-842546"></a>

## FAvaTranslucentPriorityModifierComponentState::Save

Plugins/VirtualProduction/Avalanche/Source/AvalancheModifiers/Public/Shared/AvaTranslucentPriorityModifierShared.h, строка 34 · prototype

```
PRAGMA_ENABLE_DEPRECATION_WARNINGS void FAvaTranslucentPriorityModifierComponentState::Save()
```

[Разбор связанной реализации](symbols-0842.md#sym-841882)

Комментарий исходника

```
Save this component state if valid
```

<a id="sym-842547"></a>

## FAvaTranslucentPriorityModifierComponentState::Restore

Plugins/VirtualProduction/Avalanche/Source/AvalancheModifiers/Public/Shared/AvaTranslucentPriorityModifierShared.h, строка 37 · prototype

```
void FAvaTranslucentPriorityModifierComponentState::Restore() const
```

[Разбор связанной реализации](symbols-0842.md#sym-841883)

Комментарий исходника

```
Restore this component state if valid
```

<a id="sym-842548"></a>

## FAvaTranslucentPriorityModifierComponentState::GetOwningActor

Plugins/VirtualProduction/Avalanche/Source/AvalancheModifiers/Public/Shared/AvaTranslucentPriorityModifierShared.h, строка 40 · prototype

```
AActor * FAvaTranslucentPriorityModifierComponentState::GetOwningActor() const
```

[Разбор связанной реализации](symbols-0842.md#sym-841884)

Комментарий исходника

```
Get component owning actor
```

<a id="sym-842549"></a>

## FAvaTranslucentPriorityModifierComponentState::GetComponentLocation

Plugins/VirtualProduction/Avalanche/Source/AvalancheModifiers/Public/Shared/AvaTranslucentPriorityModifierShared.h, строка 43 · prototype

```
FVector FAvaTranslucentPriorityModifierComponentState::GetComponentLocation() const
```

[Разбор связанной реализации](symbols-0842.md#sym-841885)

Комментарий исходника

```
Get component world location
```

<a id="sym-842550"></a>

## GetTypeHash

Plugins/VirtualProduction/Avalanche/Source/AvalancheModifiers/Public/Shared/AvaTranslucentPriorityModifierShared.h, строка 45 · function

```
uint32 GetTypeHash(const FAvaTranslucentPriorityModifierComponentState & InItem)
```

Возвращает результат GetTypeHash с аргументами InItem.PrimitiveComponent. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 45–48

```
47 Возвращает GetTypeHash(InItem.PrimitiveComponent)
```

<a id="sym-842551"></a>

## FAvaTranslucentPriorityModifierComponentState::operator ==

Plugins/VirtualProduction/Avalanche/Source/AvalancheModifiers/Public/Shared/AvaTranslucentPriorityModifierShared.h, строка 50 · function

```
bool FAvaTranslucentPriorityModifierComponentState::operator ==(const FAvaTranslucentPriorityModifierComponentState & InOther) const
```

Результат определяет оператор == для левого операнда PrimitiveComponent и правого операнда InOther.PrimitiveComponent.

AST · строки 50–53

```
52 Возвращает PrimitiveComponent == InOther.PrimitiveComponent
```

<a id="sym-842552"></a>

## UAvaTranslucentPriorityModifierShared::DECLARE_MULTICAST_DELEGATE

Plugins/VirtualProduction/Avalanche/Source/AvalancheModifiers/Public/Shared/AvaTranslucentPriorityModifierShared.h, строка 85 · prototype

```
UAvaTranslucentPriorityModifierShared::DECLARE_MULTICAST_DELEGATE(FOnLevelGlobalsChanged)
```

Явное объявление · строки 85–85

```
Объявляет многоадресный делегат. Аргументы объявления — (FOnLevelGlobalsChanged). Вызов макроса создаёт тип; выполнение привязанных обработчиков происходит при обращении к экземпляру делегата.
Source/Runtime/Core/Public/Delegates/DelegateCombinations.h:23  UE_PRIVATE_DECLARE_MULTICAST_DELEGATE(DelegateName, void())
```

<a id="sym-842553"></a>

## UAvaTranslucentPriorityModifierShared::SetComponentsState

Plugins/VirtualProduction/Avalanche/Source/AvalancheModifiers/Public/Shared/AvaTranslucentPriorityModifierShared.h, строка 89 · prototype

```
void UAvaTranslucentPriorityModifierShared::SetComponentsState(UAvaTranslucentPriorityModifier * InModifierContext,const TSet<TWeakObjectPtr<UPrimitiveComponent>> & InComponents)
```

[Разбор связанной реализации](symbols-0842.md#sym-841868)

Комментарий исходника

```
Replaces the component linked to this context by new components set
```

<a id="sym-842554"></a>

## UAvaTranslucentPriorityModifierShared::SaveComponentState

Plugins/VirtualProduction/Avalanche/Source/AvalancheModifiers/Public/Shared/AvaTranslucentPriorityModifierShared.h, строка 92 · prototype

```
void UAvaTranslucentPriorityModifierShared::SaveComponentState(UAvaTranslucentPriorityModifier * InModifierContext,UPrimitiveComponent * InComponent,bool bInOverrideContext)
```

[Разбор связанной реализации](symbols-0842.md#sym-841869)

Комментарий исходника

```
Save component state, adds it if it is not tracked, optionally override the context
```

<a id="sym-842555"></a>

## UAvaTranslucentPriorityModifierShared::RestoreComponentState

Plugins/VirtualProduction/Avalanche/Source/AvalancheModifiers/Public/Shared/AvaTranslucentPriorityModifierShared.h, строка 95 · prototype

```
void UAvaTranslucentPriorityModifierShared::RestoreComponentState(const UAvaTranslucentPriorityModifier * InModifierContext,UPrimitiveComponent * InComponent,bool bInClearState)
```

[Разбор связанной реализации](symbols-0842.md#sym-841870)

Комментарий исходника

```
Restore component state, removes it if no other modifier track that state
```

<a id="sym-842556"></a>

## UAvaTranslucentPriorityModifierShared::RestoreComponentsState

Plugins/VirtualProduction/Avalanche/Source/AvalancheModifiers/Public/Shared/AvaTranslucentPriorityModifierShared.h, строка 98 · prototype

```
void UAvaTranslucentPriorityModifierShared::RestoreComponentsState(const UAvaTranslucentPriorityModifier * InModifierContext,bool bInClearState)
```

[Разбор связанной реализации](symbols-0842.md#sym-841871)

Комментарий исходника

```
Restore components state linked to this modifier
```

<a id="sym-842557"></a>

## UAvaTranslucentPriorityModifierShared::RestoreComponentsState

Plugins/VirtualProduction/Avalanche/Source/AvalancheModifiers/Public/Shared/AvaTranslucentPriorityModifierShared.h, строка 101 · prototype

```
void UAvaTranslucentPriorityModifierShared::RestoreComponentsState(const UAvaTranslucentPriorityModifier * InModifierContext,const TSet<TWeakObjectPtr<UPrimitiveComponent>> & InComponents,bool bInClearState)
```

[Разбор связанной реализации](symbols-0842.md#sym-841872)

Комментарий исходника

```
Restore components state linked to this modifier
```

<a id="sym-842558"></a>

## UAvaTranslucentPriorityModifierShared::FindModifierContext

Plugins/VirtualProduction/Avalanche/Source/AvalancheModifiers/Public/Shared/AvaTranslucentPriorityModifierShared.h, строка 104 · prototype

```
UAvaTranslucentPriorityModifier * UAvaTranslucentPriorityModifierShared::FindModifierContext(UPrimitiveComponent * InComponent) const
```

[Разбор связанной реализации](symbols-0842.md#sym-841873)

Комментарий исходника

```
Find the modifier linked to a component
```

<a id="sym-842559"></a>

## UAvaTranslucentPriorityModifierShared::GetSortedComponentStates

Plugins/VirtualProduction/Avalanche/Source/AvalancheModifiers/Public/Shared/AvaTranslucentPriorityModifierShared.h, строка 107 · prototype

```
TArray<FAvaTranslucentPriorityModifierComponentState> UAvaTranslucentPriorityModifierShared::GetSortedComponentStates(UAvaTranslucentPriorityModifier * InModifierContext) const
```

[Разбор связанной реализации](symbols-0842.md#sym-841874)

Комментарий исходника

```
Get sorted components state based on modifier context
```

<a id="sym-842560"></a>

## UAvaTranslucentPriorityModifierShared::SetSortPriorityOffset

Plugins/VirtualProduction/Avalanche/Source/AvalancheModifiers/Public/Shared/AvaTranslucentPriorityModifierShared.h, строка 109 · prototype

```
void UAvaTranslucentPriorityModifierShared::SetSortPriorityOffset(int32 InOffset)
```

[Разбор связанной реализации](symbols-0842.md#sym-841878)

<a id="sym-842561"></a>

## UAvaTranslucentPriorityModifierShared::GetSortPriorityOffset

Plugins/VirtualProduction/Avalanche/Source/AvalancheModifiers/Public/Shared/AvaTranslucentPriorityModifierShared.h, строка 111 · function

```
int32 UAvaTranslucentPriorityModifierShared::GetSortPriorityOffset() const
```

AST · строки 111–114

```
113 Возвращает SortPriorityOffset
```

<a id="sym-842562"></a>

## UAvaTranslucentPriorityModifierShared::SetSortPriorityStep

Plugins/VirtualProduction/Avalanche/Source/AvalancheModifiers/Public/Shared/AvaTranslucentPriorityModifierShared.h, строка 116 · prototype

```
void UAvaTranslucentPriorityModifierShared::SetSortPriorityStep(int32 InStep)
```

[Разбор связанной реализации](symbols-0842.md#sym-841879)

<a id="sym-842563"></a>

## UAvaTranslucentPriorityModifierShared::GetSortPriorityStep

Plugins/VirtualProduction/Avalanche/Source/AvalancheModifiers/Public/Shared/AvaTranslucentPriorityModifierShared.h, строка 118 · function

```
int32 UAvaTranslucentPriorityModifierShared::GetSortPriorityStep() const
```

AST · строки 118–121

```
120 Возвращает SortPriorityStep
```

<a id="sym-842564"></a>

## UAvaTranslucentPriorityModifierShared::Serialize

Plugins/VirtualProduction/Avalanche/Source/AvalancheModifiers/Public/Shared/AvaTranslucentPriorityModifierShared.h, строка 125 · prototype

```
void UAvaTranslucentPriorityModifierShared::Serialize(FArchive & Ar)
```

[Разбор связанной реализации](symbols-0842.md#sym-841880)

Комментарий исходника

```
~ Begin UObject
```

<a id="sym-842565"></a>

## UAvaTranslucentPriorityModifierShared::PostLoad

Plugins/VirtualProduction/Avalanche/Source/AvalancheModifiers/Public/Shared/AvaTranslucentPriorityModifierShared.h, строка 126 · prototype

```
void UAvaTranslucentPriorityModifierShared::PostLoad()
```

[Разбор связанной реализации](symbols-0842.md#sym-841881)

<a id="sym-842566"></a>

## UAvaPatternModifierCircleTool::GetCirclePlane

Plugins/VirtualProduction/Avalanche/Source/AvalancheModifiers/Public/Tools/AvaPatternModifierCircleTool.h, строка 19 · function

```
EAvaPatternModifierPlane UAvaPatternModifierCircleTool::GetCirclePlane() const
```

AST · строки 19–22

```
21 Возвращает CirclePlane
```

<a id="sym-842567"></a>

## UAvaPatternModifierCircleTool::SetCirclePlane

Plugins/VirtualProduction/Avalanche/Source/AvalancheModifiers/Public/Tools/AvaPatternModifierCircleTool.h, строка 25 · prototype

```
void UAvaPatternModifierCircleTool::SetCirclePlane(EAvaPatternModifierPlane InCirclePlane)
```

[Разбор связанной реализации](symbols-0842.md#sym-841967)

<a id="sym-842568"></a>

## UAvaPatternModifierCircleTool::GetCircleRadius

Plugins/VirtualProduction/Avalanche/Source/AvalancheModifiers/Public/Tools/AvaPatternModifierCircleTool.h, строка 28 · function

```
float UAvaPatternModifierCircleTool::GetCircleRadius() const
```

AST · строки 28–31

```
30 Возвращает CircleRadius
```

<a id="sym-842569"></a>

## UAvaPatternModifierCircleTool::SetCircleRadius

Plugins/VirtualProduction/Avalanche/Source/AvalancheModifiers/Public/Tools/AvaPatternModifierCircleTool.h, строка 34 · prototype

```
void UAvaPatternModifierCircleTool::SetCircleRadius(float InCircleRadius)
```

[Разбор связанной реализации](symbols-0842.md#sym-841968)

<a id="sym-842570"></a>

## UAvaPatternModifierCircleTool::GetCircleStartAngle

Plugins/VirtualProduction/Avalanche/Source/AvalancheModifiers/Public/Tools/AvaPatternModifierCircleTool.h, строка 37 · function

```
float UAvaPatternModifierCircleTool::GetCircleStartAngle() const
```

AST · строки 37–40

```
39 Возвращает CircleStartAngle
```

<a id="sym-842571"></a>

## UAvaPatternModifierCircleTool::SetCircleStartAngle

Plugins/VirtualProduction/Avalanche/Source/AvalancheModifiers/Public/Tools/AvaPatternModifierCircleTool.h, строка 43 · prototype

```
void UAvaPatternModifierCircleTool::SetCircleStartAngle(float InCircleStartAngle)
```

[Разбор связанной реализации](symbols-0842.md#sym-841969)

<a id="sym-842572"></a>

## UAvaPatternModifierCircleTool::GetCircleFullAngle

Plugins/VirtualProduction/Avalanche/Source/AvalancheModifiers/Public/Tools/AvaPatternModifierCircleTool.h, строка 46 · function

```
float UAvaPatternModifierCircleTool::GetCircleFullAngle() const
```

AST · строки 46–49

```
48 Возвращает CircleFullAngle
```

<a id="sym-842573"></a>

## UAvaPatternModifierCircleTool::SetCircleFullAngle

Plugins/VirtualProduction/Avalanche/Source/AvalancheModifiers/Public/Tools/AvaPatternModifierCircleTool.h, строка 52 · prototype

```
void UAvaPatternModifierCircleTool::SetCircleFullAngle(float InCircleFullAngle)
```

[Разбор связанной реализации](symbols-0842.md#sym-841970)

<a id="sym-842574"></a>

## UAvaPatternModifierCircleTool::GetCircleCount

Plugins/VirtualProduction/Avalanche/Source/AvalancheModifiers/Public/Tools/AvaPatternModifierCircleTool.h, строка 55 · function

```
int32 UAvaPatternModifierCircleTool::GetCircleCount() const
```

AST · строки 55–58

```
57 Возвращает CircleCount
```

<a id="sym-842575"></a>

## UAvaPatternModifierCircleTool::SetCircleCount

Plugins/VirtualProduction/Avalanche/Source/AvalancheModifiers/Public/Tools/AvaPatternModifierCircleTool.h, строка 61 · prototype

```
void UAvaPatternModifierCircleTool::SetCircleCount(int32 InCircleCount)
```

[Разбор связанной реализации](symbols-0842.md#sym-841971)

<a id="sym-842576"></a>

## UAvaPatternModifierCircleTool::GetCircleAccumulateTransform

Plugins/VirtualProduction/Avalanche/Source/AvalancheModifiers/Public/Tools/AvaPatternModifierCircleTool.h, строка 64 · function

```
bool UAvaPatternModifierCircleTool::GetCircleAccumulateTransform() const
```

AST · строки 64–67

```
66 Возвращает bCircleAccumulateTransform
```

<a id="sym-842577"></a>

## UAvaPatternModifierCircleTool::SetCircleAccumulateTransform

Plugins/VirtualProduction/Avalanche/Source/AvalancheModifiers/Public/Tools/AvaPatternModifierCircleTool.h, строка 70 · prototype

```
void UAvaPatternModifierCircleTool::SetCircleAccumulateTransform(bool bInCircleAccumulateTransform)
```

[Разбор связанной реализации](symbols-0842.md#sym-841972)

<a id="sym-842578"></a>

## UAvaPatternModifierCircleTool::GetCircleRotation

Plugins/VirtualProduction/Avalanche/Source/AvalancheModifiers/Public/Tools/AvaPatternModifierCircleTool.h, строка 73 · function

```
FRotator UAvaPatternModifierCircleTool::GetCircleRotation() const
```

AST · строки 73–76

```
75 Возвращает CircleRotation
```

<a id="sym-842579"></a>

## UAvaPatternModifierCircleTool::SetCircleRotation

Plugins/VirtualProduction/Avalanche/Source/AvalancheModifiers/Public/Tools/AvaPatternModifierCircleTool.h, строка 79 · prototype

```
void UAvaPatternModifierCircleTool::SetCircleRotation(const FRotator & InCircleRotation)
```

[Разбор связанной реализации](symbols-0842.md#sym-841973)

<a id="sym-842580"></a>

## UAvaPatternModifierCircleTool::GetCircleScale

Plugins/VirtualProduction/Avalanche/Source/AvalancheModifiers/Public/Tools/AvaPatternModifierCircleTool.h, строка 82 · function

```
FVector UAvaPatternModifierCircleTool::GetCircleScale() const
```

AST · строки 82–85

```
84 Возвращает CircleScale
```

<a id="sym-842581"></a>

## UAvaPatternModifierCircleTool::SetCircleScale

Plugins/VirtualProduction/Avalanche/Source/AvalancheModifiers/Public/Tools/AvaPatternModifierCircleTool.h, строка 88 · prototype

```
void UAvaPatternModifierCircleTool::SetCircleScale(const FVector & InCircleScale)
```

[Разбор связанной реализации](symbols-0842.md#sym-841974)

<a id="sym-842582"></a>

## UAvaPatternModifierCircleTool::PostEditChangeProperty

Plugins/VirtualProduction/Avalanche/Source/AvalancheModifiers/Public/Tools/AvaPatternModifierCircleTool.h, строка 93 · prototype

```
void UAvaPatternModifierCircleTool::PostEditChangeProperty(FPropertyChangedEvent & InEvent)
```

[Разбор связанной реализации](symbols-0842.md#sym-841975)

<a id="sym-842583"></a>

## UAvaPatternModifierCircleTool::GetTransformInstances

Plugins/VirtualProduction/Avalanche/Source/AvalancheModifiers/Public/Tools/AvaPatternModifierCircleTool.h, строка 98 · prototype

```
TArray<FTransform> UAvaPatternModifierCircleTool::GetTransformInstances(const FBox & InOriginalBounds) const
```

[Разбор связанной реализации](symbols-0842.md#sym-841976)

Комментарий исходника

```
~ Begin UAvaPatternModifierTool
```

<a id="sym-842584"></a>

## UAvaPatternModifierCircleTool::GetCenterAlignmentAxis

Plugins/VirtualProduction/Avalanche/Source/AvalancheModifiers/Public/Tools/AvaPatternModifierCircleTool.h, строка 99 · prototype

```
FVector UAvaPatternModifierCircleTool::GetCenterAlignmentAxis() const
```

[Разбор связанной реализации](symbols-0842.md#sym-841977)

<a id="sym-842585"></a>

## UAvaPatternModifierCircleTool::GetToolName

Plugins/VirtualProduction/Avalanche/Source/AvalancheModifiers/Public/Tools/AvaPatternModifierCircleTool.h, строка 100 · prototype

```
FName UAvaPatternModifierCircleTool::GetToolName() const
```

[Разбор связанной реализации](symbols-0842.md#sym-841978)

<a id="sym-842586"></a>

## UAvaPatternModifierGridTool::GetGridPlane

Plugins/VirtualProduction/Avalanche/Source/AvalancheModifiers/Public/Tools/AvaPatternModifierGridTool.h, строка 19 · function

```
EAvaPatternModifierPlane UAvaPatternModifierGridTool::GetGridPlane() const
```

AST · строки 19–22

```
21 Возвращает GridPlane
```

<a id="sym-842587"></a>

## UAvaPatternModifierGridTool::SetGridPlane

Plugins/VirtualProduction/Avalanche/Source/AvalancheModifiers/Public/Tools/AvaPatternModifierGridTool.h, строка 25 · prototype

```
void UAvaPatternModifierGridTool::SetGridPlane(EAvaPatternModifierPlane InGridPlane)
```

[Разбор связанной реализации](symbols-0842.md#sym-841979)

<a id="sym-842588"></a>

## UAvaPatternModifierGridTool::GetGridAlignment

Plugins/VirtualProduction/Avalanche/Source/AvalancheModifiers/Public/Tools/AvaPatternModifierGridTool.h, строка 28 · function

```
EAvaPatternModifierGridAlignment UAvaPatternModifierGridTool::GetGridAlignment() const
```

AST · строки 28–31

```
30 Возвращает GridAlignment
```

<a id="sym-842589"></a>

## UAvaPatternModifierGridTool::SetGridAlignment

Plugins/VirtualProduction/Avalanche/Source/AvalancheModifiers/Public/Tools/AvaPatternModifierGridTool.h, строка 34 · prototype

```
void UAvaPatternModifierGridTool::SetGridAlignment(EAvaPatternModifierGridAlignment InGridAlignment)
```

[Разбор связанной реализации](symbols-0842.md#sym-841980)

<a id="sym-842590"></a>

## UAvaPatternModifierGridTool::GetGridCountX

Plugins/VirtualProduction/Avalanche/Source/AvalancheModifiers/Public/Tools/AvaPatternModifierGridTool.h, строка 37 · function

```
int32 UAvaPatternModifierGridTool::GetGridCountX() const
```

AST · строки 37–40

```
39 Возвращает GridCountX
```

<a id="sym-842591"></a>

## UAvaPatternModifierGridTool::SetGridCountX

Plugins/VirtualProduction/Avalanche/Source/AvalancheModifiers/Public/Tools/AvaPatternModifierGridTool.h, строка 43 · prototype

```
void UAvaPatternModifierGridTool::SetGridCountX(int32 InGridCountX)
```

[Разбор связанной реализации](symbols-0842.md#sym-841981)

<a id="sym-842592"></a>

## UAvaPatternModifierGridTool::GetGridCountY

Plugins/VirtualProduction/Avalanche/Source/AvalancheModifiers/Public/Tools/AvaPatternModifierGridTool.h, строка 46 · function

```
int32 UAvaPatternModifierGridTool::GetGridCountY() const
```

AST · строки 46–49

```
48 Возвращает GridCountY
```

<a id="sym-842593"></a>

## UAvaPatternModifierGridTool::SetGridCountY

Plugins/VirtualProduction/Avalanche/Source/AvalancheModifiers/Public/Tools/AvaPatternModifierGridTool.h, строка 52 · prototype

```
void UAvaPatternModifierGridTool::SetGridCountY(int32 InGridCountY)
```

[Разбор связанной реализации](symbols-0842.md#sym-841982)

<a id="sym-842594"></a>

## UAvaPatternModifierGridTool::GetGridSpacingX

Plugins/VirtualProduction/Avalanche/Source/AvalancheModifiers/Public/Tools/AvaPatternModifierGridTool.h, строка 55 · function

```
float UAvaPatternModifierGridTool::GetGridSpacingX() const
```

AST · строки 55–58

```
57 Возвращает GridSpacingX
```

<a id="sym-842595"></a>

## UAvaPatternModifierGridTool::SetGridSpacingX

Plugins/VirtualProduction/Avalanche/Source/AvalancheModifiers/Public/Tools/AvaPatternModifierGridTool.h, строка 61 · prototype

```
void UAvaPatternModifierGridTool::SetGridSpacingX(float InGridSpacingX)
```

[Разбор связанной реализации](symbols-0842.md#sym-841983)

<a id="sym-842596"></a>

## UAvaPatternModifierGridTool::GetGridSpacingY

Plugins/VirtualProduction/Avalanche/Source/AvalancheModifiers/Public/Tools/AvaPatternModifierGridTool.h, строка 64 · function

```
float UAvaPatternModifierGridTool::GetGridSpacingY() const
```

AST · строки 64–67

```
66 Возвращает GridSpacingY
```

<a id="sym-842597"></a>

## UAvaPatternModifierGridTool::SetGridSpacingY

Plugins/VirtualProduction/Avalanche/Source/AvalancheModifiers/Public/Tools/AvaPatternModifierGridTool.h, строка 70 · prototype

```
void UAvaPatternModifierGridTool::SetGridSpacingY(float InGridSpacingY)
```

[Разбор связанной реализации](symbols-0842.md#sym-841984)

<a id="sym-842598"></a>

## UAvaPatternModifierGridTool::GetGridAccumulateTransform

Plugins/VirtualProduction/Avalanche/Source/AvalancheModifiers/Public/Tools/AvaPatternModifierGridTool.h, строка 73 · function

```
bool UAvaPatternModifierGridTool::GetGridAccumulateTransform() const
```

AST · строки 73–76

```
75 Возвращает bGridAccumulateTransform
```

<a id="sym-842599"></a>

## UAvaPatternModifierGridTool::SetGridAccumulateTransform

Plugins/VirtualProduction/Avalanche/Source/AvalancheModifiers/Public/Tools/AvaPatternModifierGridTool.h, строка 79 · prototype

```
void UAvaPatternModifierGridTool::SetGridAccumulateTransform(bool bInGridAccumulateTransform)
```

[Разбор связанной реализации](symbols-0842.md#sym-841985)

<a id="sym-842600"></a>

## UAvaPatternModifierGridTool::GetGridRotation

Plugins/VirtualProduction/Avalanche/Source/AvalancheModifiers/Public/Tools/AvaPatternModifierGridTool.h, строка 82 · function

```
FRotator UAvaPatternModifierGridTool::GetGridRotation() const
```

AST · строки 82–85

```
84 Возвращает GridRotation
```

<a id="sym-842601"></a>

## UAvaPatternModifierGridTool::SetGridRotation

Plugins/VirtualProduction/Avalanche/Source/AvalancheModifiers/Public/Tools/AvaPatternModifierGridTool.h, строка 88 · prototype

```
void UAvaPatternModifierGridTool::SetGridRotation(const FRotator & InGridRotation)
```

[Разбор связанной реализации](symbols-0842.md#sym-841986)

<a id="sym-842602"></a>

## UAvaPatternModifierGridTool::GetGridScale

Plugins/VirtualProduction/Avalanche/Source/AvalancheModifiers/Public/Tools/AvaPatternModifierGridTool.h, строка 91 · function

```
FVector UAvaPatternModifierGridTool::GetGridScale() const
```

AST · строки 91–94

```
93 Возвращает GridScale
```

<a id="sym-842603"></a>

## UAvaPatternModifierGridTool::SetGridScale

Plugins/VirtualProduction/Avalanche/Source/AvalancheModifiers/Public/Tools/AvaPatternModifierGridTool.h, строка 97 · prototype

```
void UAvaPatternModifierGridTool::SetGridScale(const FVector & InGridScale)
```

[Разбор связанной реализации](symbols-0842.md#sym-841987)

<a id="sym-842604"></a>

## UAvaPatternModifierGridTool::PostEditChangeProperty

Plugins/VirtualProduction/Avalanche/Source/AvalancheModifiers/Public/Tools/AvaPatternModifierGridTool.h, строка 102 · prototype

```
void UAvaPatternModifierGridTool::PostEditChangeProperty(FPropertyChangedEvent & InEvent)
```

[Разбор связанной реализации](symbols-0842.md#sym-841988)

<a id="sym-842605"></a>

## UAvaPatternModifierGridTool::GetTransformInstances

Plugins/VirtualProduction/Avalanche/Source/AvalancheModifiers/Public/Tools/AvaPatternModifierGridTool.h, строка 107 · prototype

```
TArray<FTransform> UAvaPatternModifierGridTool::GetTransformInstances(const FBox & InOriginalBounds) const
```

[Разбор связанной реализации](symbols-0842.md#sym-841989)

Комментарий исходника

```
~ Begin UAvaPatternModifierTool
```

<a id="sym-842606"></a>

## UAvaPatternModifierGridTool::GetCenterAlignmentAxis

Plugins/VirtualProduction/Avalanche/Source/AvalancheModifiers/Public/Tools/AvaPatternModifierGridTool.h, строка 108 · prototype

```
FVector UAvaPatternModifierGridTool::GetCenterAlignmentAxis() const
```

[Разбор связанной реализации](symbols-0842.md#sym-841990)

<a id="sym-842607"></a>

## UAvaPatternModifierGridTool::GetToolName

Plugins/VirtualProduction/Avalanche/Source/AvalancheModifiers/Public/Tools/AvaPatternModifierGridTool.h, строка 109 · prototype

```
FName UAvaPatternModifierGridTool::GetToolName() const
```

[Разбор связанной реализации](symbols-0842.md#sym-841991)

<a id="sym-842608"></a>

## UAvaPatternModifierLineTool::GetLineAxis

Plugins/VirtualProduction/Avalanche/Source/AvalancheModifiers/Public/Tools/AvaPatternModifierLineTool.h, строка 19 · function

```
EAvaPatternModifierAxis UAvaPatternModifierLineTool::GetLineAxis() const
```

AST · строки 19–22

```
21 Возвращает LineAxis
```

<a id="sym-842609"></a>

## UAvaPatternModifierLineTool::SetLineAxis

Plugins/VirtualProduction/Avalanche/Source/AvalancheModifiers/Public/Tools/AvaPatternModifierLineTool.h, строка 25 · prototype

```
void UAvaPatternModifierLineTool::SetLineAxis(EAvaPatternModifierAxis InLineAxis)
```

[Разбор связанной реализации](symbols-0842.md#sym-841992)

<a id="sym-842610"></a>

## UAvaPatternModifierLineTool::GetLineAlignment

Plugins/VirtualProduction/Avalanche/Source/AvalancheModifiers/Public/Tools/AvaPatternModifierLineTool.h, строка 28 · function

```
EAvaPatternModifierLineAlignment UAvaPatternModifierLineTool::GetLineAlignment() const
```

AST · строки 28–31

```
30 Возвращает LineAlignment
```

<a id="sym-842611"></a>

## UAvaPatternModifierLineTool::SetLineAlignment

Plugins/VirtualProduction/Avalanche/Source/AvalancheModifiers/Public/Tools/AvaPatternModifierLineTool.h, строка 34 · prototype

```
void UAvaPatternModifierLineTool::SetLineAlignment(EAvaPatternModifierLineAlignment InLineAlignment)
```

[Разбор связанной реализации](symbols-0842.md#sym-841993)

<a id="sym-842612"></a>

## UAvaPatternModifierLineTool::GetLineCount

Plugins/VirtualProduction/Avalanche/Source/AvalancheModifiers/Public/Tools/AvaPatternModifierLineTool.h, строка 37 · function

```
int32 UAvaPatternModifierLineTool::GetLineCount() const
```

AST · строки 37–40

```
39 Возвращает LineCount
```

<a id="sym-842613"></a>

## UAvaPatternModifierLineTool::SetLineCount

Plugins/VirtualProduction/Avalanche/Source/AvalancheModifiers/Public/Tools/AvaPatternModifierLineTool.h, строка 43 · prototype

```
void UAvaPatternModifierLineTool::SetLineCount(int32 InLineCount)
```

[Разбор связанной реализации](symbols-0842.md#sym-841994)

<a id="sym-842614"></a>

## UAvaPatternModifierLineTool::GetLineSpacing

Plugins/VirtualProduction/Avalanche/Source/AvalancheModifiers/Public/Tools/AvaPatternModifierLineTool.h, строка 46 · function

```
float UAvaPatternModifierLineTool::GetLineSpacing() const
```

AST · строки 46–49

```
48 Возвращает LineSpacing
```

<a id="sym-842615"></a>

## UAvaPatternModifierLineTool::SetLineSpacing

Plugins/VirtualProduction/Avalanche/Source/AvalancheModifiers/Public/Tools/AvaPatternModifierLineTool.h, строка 52 · prototype

```
void UAvaPatternModifierLineTool::SetLineSpacing(float InLineSpacing)
```

[Разбор связанной реализации](symbols-0842.md#sym-841995)

<a id="sym-842616"></a>

## UAvaPatternModifierLineTool::GetLineAccumulateTransform

Plugins/VirtualProduction/Avalanche/Source/AvalancheModifiers/Public/Tools/AvaPatternModifierLineTool.h, строка 55 · function

```
bool UAvaPatternModifierLineTool::GetLineAccumulateTransform() const
```

AST · строки 55–58

```
57 Возвращает bLineAccumulateTransform
```

<a id="sym-842617"></a>

## UAvaPatternModifierLineTool::SetLineAccumulateTransform

Plugins/VirtualProduction/Avalanche/Source/AvalancheModifiers/Public/Tools/AvaPatternModifierLineTool.h, строка 61 · prototype

```
void UAvaPatternModifierLineTool::SetLineAccumulateTransform(bool bInLineAccumulateTransform)
```

[Разбор связанной реализации](symbols-0842.md#sym-841996)

<a id="sym-842618"></a>

## UAvaPatternModifierLineTool::GetLineRotation

Plugins/VirtualProduction/Avalanche/Source/AvalancheModifiers/Public/Tools/AvaPatternModifierLineTool.h, строка 64 · function

```
FRotator UAvaPatternModifierLineTool::GetLineRotation() const
```

AST · строки 64–67

```
66 Возвращает LineRotation
```

<a id="sym-842619"></a>

## UAvaPatternModifierLineTool::SetLineRotation

Plugins/VirtualProduction/Avalanche/Source/AvalancheModifiers/Public/Tools/AvaPatternModifierLineTool.h, строка 70 · prototype

```
void UAvaPatternModifierLineTool::SetLineRotation(const FRotator & InLineRotation)
```

[Разбор связанной реализации](symbols-0842.md#sym-841997)

<a id="sym-842620"></a>

## UAvaPatternModifierLineTool::GetLineScale

Plugins/VirtualProduction/Avalanche/Source/AvalancheModifiers/Public/Tools/AvaPatternModifierLineTool.h, строка 73 · function

```
FVector UAvaPatternModifierLineTool::GetLineScale() const
```

AST · строки 73–76

```
75 Возвращает LineScale
```

<a id="sym-842621"></a>

## UAvaPatternModifierLineTool::SetLineScale

Plugins/VirtualProduction/Avalanche/Source/AvalancheModifiers/Public/Tools/AvaPatternModifierLineTool.h, строка 79 · prototype

```
void UAvaPatternModifierLineTool::SetLineScale(const FVector & InLineScale)
```

[Разбор связанной реализации](symbols-0842.md#sym-841998)

<a id="sym-842622"></a>

## UAvaPatternModifierLineTool::PostEditChangeProperty

Plugins/VirtualProduction/Avalanche/Source/AvalancheModifiers/Public/Tools/AvaPatternModifierLineTool.h, строка 84 · prototype

```
void UAvaPatternModifierLineTool::PostEditChangeProperty(FPropertyChangedEvent & InEvent)
```

[Разбор связанной реализации](symbols-0842.md#sym-841999)

<a id="sym-842623"></a>

## UAvaPatternModifierLineTool::GetTransformInstances

Plugins/VirtualProduction/Avalanche/Source/AvalancheModifiers/Public/Tools/AvaPatternModifierLineTool.h, строка 89 · prototype

```
TArray<FTransform> UAvaPatternModifierLineTool::GetTransformInstances(const FBox & InOriginalBounds) const
```

[Разбор связанной реализации](symbols-0842.md#sym-842000)

Комментарий исходника

```
~ Begin UAvaPatternModifierTool
```

<a id="sym-842624"></a>

## UAvaPatternModifierLineTool::GetCenterAlignmentAxis

Plugins/VirtualProduction/Avalanche/Source/AvalancheModifiers/Public/Tools/AvaPatternModifierLineTool.h, строка 90 · prototype

```
FVector UAvaPatternModifierLineTool::GetCenterAlignmentAxis() const
```

[Разбор связанной реализации](symbols-0843.md#sym-842001)

<a id="sym-842625"></a>

## UAvaPatternModifierLineTool::GetToolName

Plugins/VirtualProduction/Avalanche/Source/AvalancheModifiers/Public/Tools/AvaPatternModifierLineTool.h, строка 91 · prototype

```
FName UAvaPatternModifierLineTool::GetToolName() const
```

[Разбор связанной реализации](symbols-0843.md#sym-842002)

<a id="sym-842626"></a>

## UE::AvaModifiers::FTranslucentPriorityModifierVersion::FTranslucentPriorityModifierVersion

Plugins/VirtualProduction/Avalanche/Source/AvalancheModifiers/Public/Version/AvaTranslucentPriorityModifierVersion.h, строка 17 · prototype

```
UE::AvaModifiers::FTranslucentPriorityModifierVersion::FTranslucentPriorityModifierVersion()
```

Явное объявление · строки 17–17

```
Функция явно удалена (= delete). Использование выбранной перегрузки недопустимо.
```

<a id="sym-842627"></a>

## FAvaModifiersEditorModule::StartupModule

Plugins/VirtualProduction/Avalanche/Source/AvalancheModifiersEditor/Private/AvaModifiersEditorModule.cpp, строка 18 · function

```
void FAvaModifiersEditorModule::StartupModule()
```

AST · строки 18–24

```
21 Вызывает FAvaModifiersEditorStyle::Get()
23 Вызывает RegisterOutlinerItems()
```

<a id="sym-842628"></a>

## FAvaModifiersEditorModule::ShutdownModule

Plugins/VirtualProduction/Avalanche/Source/AvalancheModifiersEditor/Private/AvaModifiersEditorModule.cpp, строка 26 · function

```
void FAvaModifiersEditorModule::ShutdownModule()
```

Передаёт управление UnregisterOutlinerItems без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 26–29

```
28 Вызывает UnregisterOutlinerItems()
```

<a id="sym-842629"></a>

## FAvaModifiersEditorModule::RegisterOutlinerItems

Plugins/VirtualProduction/Avalanche/Source/AvalancheModifiersEditor/Private/AvaModifiersEditorModule.cpp, строка 31 · function

```
void FAvaModifiersEditorModule::RegisterOutlinerItems()
```

AST · строки 31–57

```
33 Объявляет — FAvaOutlinerItemProxyRegistry& ItemProxyRegistry = IAvaOutlinerModule::Get().GetItemProxyRegistry();
35 Вызывает ItemProxyRegistry.RegisterItemProxyWithDefaultFactory<FAvaOutlinerModifierProxy, 60>()
37 Записывает в OutlinerProxiesExtensionDelegateHandle значение IAvaOutlinerModule::Get().GetOnExtendItemProxiesForItem().AddLambda( [](IAvaOutliner& InOutliner, const FAvaOutlinerItemPtr& InItem, TArray<TSharedPtr<FAvaOutlinerItemProxy>>& OutItemProxies) { if (InItem->IsA<FAvaOutlinerActor>()) { if (TSharedPtr<FAvaOutlinerItemProxy> ModifierProxy = InOutliner.GetOrCreateItemProxy<FAvaOutlinerModifierProxy>(InItem)) { OutItemProxies.Add(ModifierProxy); } } })
49 Записывает в OutlinerContextDelegateHandle значение IAvaOutlinerModule::Get().GetOnExtendOutlinerItemContextMenu() .AddStatic(&FAvaOutlinerModifierContextMenu::OnExtendOutlinerContextMenu)
52 Записывает в OutlinerDropHandlerDelegateHandle значение FAvaOutlinerItemDragDropOp::OnItemDragDropOpInitialized().AddStatic( [](FAvaOutlinerItemDragDropOp& InDragDropOp) { InDragDropOp.AddDropHandler<FAvaOutlinerModifierDropHandler>(); })
```

<a id="sym-842630"></a>

## FAvaModifiersEditorModule::RegisterOutlinerItems::__anon2c02cb620102

Plugins/VirtualProduction/Avalanche/Source/AvalancheModifiersEditor/Private/AvaModifiersEditorModule.cpp, строка 39 · function

```
FAvaModifiersEditorModule::RegisterOutlinerItems::__anon2c02cb620102(IAvaOutliner& InOutliner, const FAvaOutlinerItemPtr& InItem, TArray<TSharedPtr<FAvaOutlinerItemProxy>>& OutItemProxies)
```

Лямбда AST · строки 39–47

```
38 Захват лямбды — []
40 Если (InItem->IsA<FAvaOutlinerActor>())
42   Если (TSharedPtr<FAvaOutlinerItemProxy> ModifierProxy = InOutliner.GetOrCreateItemProxy<FAvaOutlinerModifierProxy>(InItem))
44     Вызывает OutItemProxies.Add(ModifierProxy)
```

<a id="sym-842631"></a>

## FAvaModifiersEditorModule::RegisterOutlinerItems::__anon2c02cb620202

Plugins/VirtualProduction/Avalanche/Source/AvalancheModifiersEditor/Private/AvaModifiersEditorModule.cpp, строка 54 · function

```
FAvaModifiersEditorModule::RegisterOutlinerItems::__anon2c02cb620202(FAvaOutlinerItemDragDropOp& InDragDropOp)
```

Лямбда AST · строки 54–56

```
53 Захват лямбды — []
55 Вызывает InDragDropOp.AddDropHandler<FAvaOutlinerModifierDropHandler>()
```

<a id="sym-842632"></a>

## FAvaModifiersEditorModule::UnregisterOutlinerItems

Plugins/VirtualProduction/Avalanche/Source/AvalancheModifiersEditor/Private/AvaModifiersEditorModule.cpp, строка 59 · function

```
void FAvaModifiersEditorModule::UnregisterOutlinerItems()
```

AST · строки 59–78

```
61 Если (IAvaOutlinerModule::IsLoaded())
63   Объявляет — IAvaOutlinerModule& OutlinerModule = IAvaOutlinerModule::Get();
65   Объявляет — FAvaOutlinerItemProxyRegistry& ItemProxyRegistry = OutlinerModule.GetItemProxyRegistry();
66   Вызывает ItemProxyRegistry.UnregisterItemProxyFactory<FAvaOutlinerModifierProxy>()
68   Вызывает OutlinerModule.GetOnExtendItemProxiesForItem().Remove(OutlinerProxiesExtensionDelegateHandle)
69   Вызывает OutlinerProxiesExtensionDelegateHandle.Reset()
71   Вызывает OutlinerModule.GetOnExtendOutlinerItemContextMenu().Remove(OutlinerContextDelegateHandle)
72   Вызывает OutlinerContextDelegateHandle.Reset()
76 Вызывает FAvaOutlinerItemDragDropOp::OnItemDragDropOpInitialized().Remove(OutlinerDropHandlerDelegateHandle)
77 Вызывает OutlinerDropHandlerDelegateHandle.Reset()
```

<a id="sym-842633"></a>

## FAvaModifiersEditorModule::StartupModule

Plugins/VirtualProduction/Avalanche/Source/AvalancheModifiersEditor/Private/AvaModifiersEditorModule.h, строка 12 · prototype

```
void FAvaModifiersEditorModule::StartupModule()
```

[Разбор связанной реализации](symbols-0843.md#sym-842627)

Комментарий исходника

```
~ Begin IModuleInterface
```

<a id="sym-842634"></a>

## FAvaModifiersEditorModule::ShutdownModule

Plugins/VirtualProduction/Avalanche/Source/AvalancheModifiersEditor/Private/AvaModifiersEditorModule.h, строка 13 · prototype

```
void FAvaModifiersEditorModule::ShutdownModule()
```

[Разбор связанной реализации](symbols-0843.md#sym-842628)

<a id="sym-842635"></a>

## FAvaModifiersEditorModule::RegisterOutlinerItems

Plugins/VirtualProduction/Avalanche/Source/AvalancheModifiersEditor/Private/AvaModifiersEditorModule.h, строка 17 · prototype

```
void FAvaModifiersEditorModule::RegisterOutlinerItems()
```

[Разбор связанной реализации](symbols-0843.md#sym-842629)

<a id="sym-842636"></a>

## FAvaModifiersEditorModule::UnregisterOutlinerItems

Plugins/VirtualProduction/Avalanche/Source/AvalancheModifiersEditor/Private/AvaModifiersEditorModule.h, строка 18 · prototype

```
void FAvaModifiersEditorModule::UnregisterOutlinerItems()
```

[Разбор связанной реализации](symbols-0843.md#sym-842632)

<a id="sym-842637"></a>

## FAvaModifiersEditorStyle::FAvaModifiersEditorStyle

Plugins/VirtualProduction/Avalanche/Source/AvalancheModifiersEditor/Private/AvaModifiersEditorStyle.cpp, строка 18 · function

```
FAvaModifiersEditorStyle::FAvaModifiersEditorStyle()
```

AST · строки 18–39

```
19 Инициализирует — : FSlateStyleSet(UE_MODULE_NAME)
21 Объявляет — const TSharedPtr<IPlugin> Plugin = IPluginManager::Get().FindPlugin(UE_PLUGIN_NAME);
22 Вызывает check(Plugin.IsValid())
24 Вызывает SetContentRoot(Plugin->GetBaseDir() / TEXT("Resources"))
26 Если (const UActorModifierCoreSubsystem* ModifierSubsystem = UActorModifierCoreSubsystem::Get())
29   Вызывает ModifierSubsystem->ForEachModifierMetadata([this](const FActorModifierCoreMetadata& InMetadata)->bool { OnModifierClassRegistered(InMetadata); return true; })
36 Вызывает FSlateStyleRegistry::RegisterSlateStyle(*this)
38 Вызывает UActorModifierCoreSubsystem::OnModifierClassRegistered().AddRaw(this, &FAvaModifiersEditorStyle::OnModifierClassRegistered)
```

<a id="sym-842638"></a>

## FAvaModifiersEditorStyle::FAvaModifiersEditorStyle::__anon2f9ca00d0102

Plugins/VirtualProduction/Avalanche/Source/AvalancheModifiersEditor/Private/AvaModifiersEditorStyle.cpp, строка 30 · function

```
bool FAvaModifiersEditorStyle::FAvaModifiersEditorStyle::__anon2f9ca00d0102(const FActorModifierCoreMetadata& InMetadata)
```

Лямбда AST · строки 30–33

```
29 Захват лямбды — [this]
31 Вызывает OnModifierClassRegistered(InMetadata)
32 Возвращает true
```

<a id="sym-842639"></a>

## FAvaModifiersEditorStyle::OnModifierClassRegistered

Plugins/VirtualProduction/Avalanche/Source/AvalancheModifiersEditor/Private/AvaModifiersEditorStyle.cpp, строка 41 · function

```
void FAvaModifiersEditorStyle::OnModifierClassRegistered(const FActorModifierCoreMetadata & InMetadata)
```

AST · строки 41–57

```
44 Объявляет — FActorModifierCoreMetadata& MutableMetadata = const_cast<FActorModifierCoreMetadata&>(InMetadata);
46 Объявляет — const FVector2f Icon16x16(16.f, 16.f);
47 Объявляет — const FString ModifierIconPath = TEXT("Icons/ModifierIcons/") + InMetadata.GetName().ToString() + TEXT("Modifier");
49 Вызывает MutableMetadata.SetColor(FActorModifierEditorStyle::GetModifierCategoryColor(InMetadata.GetCategory()).GetSpecifiedColor())
51 Если (FPlatformFileManager::Get().GetPlatformFile().FileExists(*RootToContentDir(ModifierIconPath, TEXT(".svg"))))
53   Объявляет — const FName ModifierClassStyleName(TEXT("ClassIcon.") + InMetadata.GetClass()->GetName());
54   Вызывает Set(ModifierClassStyleName, new IMAGE_BRUSH_SVG(ModifierIconPath, Icon16x16))
55   Вызывает MutableMetadata.SetIcon(FSlateIcon(GetStyleSetName(), ModifierClassStyleName))
```

<a id="sym-842640"></a>

## FAvaModifiersEditorStyle::~FAvaModifiersEditorStyle

Plugins/VirtualProduction/Avalanche/Source/AvalancheModifiersEditor/Private/AvaModifiersEditorStyle.cpp, строка 59 · function

```
FAvaModifiersEditorStyle::~FAvaModifiersEditorStyle()
```

AST · строки 59–64

```
61 Вызывает UActorModifierCoreSubsystem::OnModifierClassRegistered().RemoveAll(this)
63 Вызывает FSlateStyleRegistry::UnRegisterSlateStyle(*this)
```

<a id="sym-842641"></a>

## FAvaModifiersEditorStyle::Get

Plugins/VirtualProduction/Avalanche/Source/AvalancheModifiersEditor/Private/AvaModifiersEditorStyle.h, строка 13 · function

```
FAvaModifiersEditorStyle & FAvaModifiersEditorStyle::Get()
```

Границы Ctags · строки 13–17

```
15 Объявляет — static FAvaModifiersEditorStyle Instance;
16 Возвращает Instance
```

<a id="sym-842642"></a>

## FAvaModifiersEditorStyle::FAvaModifiersEditorStyle

Plugins/VirtualProduction/Avalanche/Source/AvalancheModifiersEditor/Private/AvaModifiersEditorStyle.h, строка 19 · prototype

```
FAvaModifiersEditorStyle::FAvaModifiersEditorStyle()
```

[Разбор связанной реализации](symbols-0843.md#sym-842637)

<a id="sym-842643"></a>

## FAvaModifiersEditorStyle::OnModifierClassRegistered

Plugins/VirtualProduction/Avalanche/Source/AvalancheModifiersEditor/Private/AvaModifiersEditorStyle.h, строка 23 · prototype

```
void FAvaModifiersEditorStyle::OnModifierClassRegistered(const FActorModifierCoreMetadata & InMetadata)
```

[Разбор связанной реализации](symbols-0843.md#sym-842639)

<a id="sym-842644"></a>

## FAvaOutlinerModifier::FAvaOutlinerModifier

Plugins/VirtualProduction/Avalanche/Source/AvalancheModifiersEditor/Private/Outliner/AvaOutlinerModifier.cpp, строка 11 · function

```
FAvaOutlinerModifier::FAvaOutlinerModifier(IAvaOutliner & InOutliner,UActorModifierCoreBase * InModifier)
```

AST · строки 11–29

```
12 Инициализирует — : FAvaOutlinerObject(InOutliner, InModifier) , Modifier(InModifier)
15 Записывает в ModifierName значение FText::FromName(InModifier->GetModifierName())
16 Записывает в ModifierIcon значение FSlateIconFinder::FindIconForClass(UActorModifierCoreBase::StaticClass())
17 Записывает в ModifierTooltip значение FText::GetEmpty()
19 Если (const UActorModifierCoreSubsystem* ModifierSubsystem = UActorModifierCoreSubsystem::Get())
21   Вызывает ModifierSubsystem->ProcessModifierMetadata(InModifier->GetModifierName(), [this](const FActorModifierCoreMetadata& InMetadata)->bool { ModifierName = InMetadata.GetDisplayName(); ModifierIcon = InMetadata.GetIcon(); ModifierTooltip = InMetadata.GetDescription(); return true; })
```

<a id="sym-842645"></a>

## FAvaOutlinerModifier::FAvaOutlinerModifier::__anon76f04b750102

Plugins/VirtualProduction/Avalanche/Source/AvalancheModifiersEditor/Private/Outliner/AvaOutlinerModifier.cpp, строка 22 · function

```
bool FAvaOutlinerModifier::FAvaOutlinerModifier::__anon76f04b750102(const FActorModifierCoreMetadata& InMetadata)
```

Лямбда AST · строки 22–27

```
21 Захват лямбды — [this]
23 Записывает в ModifierName значение InMetadata.GetDisplayName()
24 Записывает в ModifierIcon значение InMetadata.GetIcon()
25 Записывает в ModifierTooltip значение InMetadata.GetDescription()
26 Возвращает true
```

<a id="sym-842646"></a>

## FAvaOutlinerModifier::Select

Plugins/VirtualProduction/Avalanche/Source/AvalancheModifiersEditor/Private/Outliner/AvaOutlinerModifier.cpp, строка 31 · function

```
void FAvaOutlinerModifier::Select(FAvaOutlinerScopedSelection & InSelection) const
```

AST · строки 31–47

```
33 Объявляет — const UActorModifierCoreBase* const UnderlyingModifier = GetModifier();
35 Если (!UnderlyingModifier)
37   Завершает вызов без значения
40 Объявляет — UActorModifierCoreStack* const RootModifierStack = UnderlyingModifier->GetRootModifierStack();
41 Объявляет — const AActor* const ActorModified = UnderlyingModifier->GetModifiedActor();
43 Если (!InSelection.IsSelected(ActorModified))
45   Вызывает InSelection.Select(RootModifierStack)
```

<a id="sym-842647"></a>

## FAvaOutlinerModifier::GetDisplayName

Plugins/VirtualProduction/Avalanche/Source/AvalancheModifiersEditor/Private/Outliner/AvaOutlinerModifier.cpp, строка 49 · function

```
FText FAvaOutlinerModifier::GetDisplayName() const
```

AST · строки 49–52

```
51 Возвращает ModifierName
```

<a id="sym-842648"></a>

## FAvaOutlinerModifier::GetIconTooltipText

Plugins/VirtualProduction/Avalanche/Source/AvalancheModifiersEditor/Private/Outliner/AvaOutlinerModifier.cpp, строка 54 · function

```
FText FAvaOutlinerModifier::GetIconTooltipText() const
```

AST · строки 54–57

```
56 Возвращает ModifierTooltip
```

<a id="sym-842649"></a>

## FAvaOutlinerModifier::GetIcon

Plugins/VirtualProduction/Avalanche/Source/AvalancheModifiersEditor/Private/Outliner/AvaOutlinerModifier.cpp, строка 59 · function

```
FSlateIcon FAvaOutlinerModifier::GetIcon() const
```

AST · строки 59–62

```
61 Возвращает ModifierIcon
```

<a id="sym-842650"></a>

## FAvaOutlinerModifier::ShowVisibility

Plugins/VirtualProduction/Avalanche/Source/AvalancheModifiersEditor/Private/Outliner/AvaOutlinerModifier.cpp, строка 64 · function

```
bool FAvaOutlinerModifier::ShowVisibility(EAvaOutlinerVisibilityType InVisibilityType) const
```

Результат определяет оператор == для левого операнда InVisibilityType и правого операнда EAvaOutlinerVisibilityType::Runtime.

AST · строки 64–67

```
66 Возвращает InVisibilityType == EAvaOutlinerVisibilityType::Runtime
```

<a id="sym-842651"></a>

## FAvaOutlinerModifier::GetVisibility

Plugins/VirtualProduction/Avalanche/Source/AvalancheModifiersEditor/Private/Outliner/AvaOutlinerModifier.cpp, строка 69 · function

```
bool FAvaOutlinerModifier::GetVisibility(EAvaOutlinerVisibilityType InVisibilityType) const
```

AST · строки 69–74

```
71 Возвращает InVisibilityType == EAvaOutlinerVisibilityType::Runtime && Modifier.IsValid() && Modifier->IsModifierEnabled()
```

<a id="sym-842652"></a>

## FAvaOutlinerModifier::OnVisibilityChanged

Plugins/VirtualProduction/Avalanche/Source/AvalancheModifiersEditor/Private/Outliner/AvaOutlinerModifier.cpp, строка 76 · function

```
void FAvaOutlinerModifier::OnVisibilityChanged(EAvaOutlinerVisibilityType InVisibilityType,bool bInNewVisibility)
```

AST · строки 76–85

```
78 Если (InVisibilityType == EAvaOutlinerVisibilityType::Runtime && Modifier.IsValid())
80   Если (const UActorModifierCoreSubsystem* ModifierSubsystem = UActorModifierCoreSubsystem::Get())
82     Вызывает ModifierSubsystem->EnableModifiers({Modifier.Get()}, bInNewVisibility, true)
```

<a id="sym-842653"></a>

## FAvaOutlinerModifier::CanDelete

Plugins/VirtualProduction/Avalanche/Source/AvalancheModifiersEditor/Private/Outliner/AvaOutlinerModifier.cpp, строка 87 · function

```
bool FAvaOutlinerModifier::CanDelete() const
```

Возвращает результат Modifier.IsValid без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 87–90

```
89 Возвращает Modifier.IsValid()
```

<a id="sym-842654"></a>

## FAvaOutlinerModifier::Delete

Plugins/VirtualProduction/Avalanche/Source/AvalancheModifiersEditor/Private/Outliner/AvaOutlinerModifier.cpp, строка 92 · function

```
bool FAvaOutlinerModifier::Delete()
```

AST · строки 92–105

```
94 Если (const UActorModifierCoreSubsystem* ModifierSubsystem = UActorModifierCoreSubsystem::Get())
96   Объявляет — FText FailReason;
97   Объявляет — FActorModifierCoreStackRemoveOp RemoveOp;
98   Записывает в RemoveOp.FailReason значение &FailReason
99   Записывает в RemoveOp.bShouldTransact значение false
101   Возвращает ModifierSubsystem->RemoveModifiers({Modifier.Get()}, RemoveOp)
104 Возвращает false
```

<a id="sym-842655"></a>

## FAvaOutlinerModifier::SetObject_Impl

Plugins/VirtualProduction/Avalanche/Source/AvalancheModifiersEditor/Private/Outliner/AvaOutlinerModifier.cpp, строка 107 · function

```
void FAvaOutlinerModifier::SetObject_Impl(UObject * InObject)
```

AST · строки 107–111

```
109 Вызывает FAvaOutlinerObject::SetObject_Impl(InObject)
110 Записывает в Modifier значение Cast<UActorModifierCoreBase>(InObject)
```

<a id="sym-842656"></a>

## FAvaOutlinerModifier::UE_AVA_INHERITS_WITH_SUPER

Plugins/VirtualProduction/Avalanche/Source/AvalancheModifiersEditor/Private/Outliner/AvaOutlinerModifier.h, строка 15 · prototype

```
FAvaOutlinerModifier::UE_AVA_INHERITS_WITH_SUPER(FAvaOutlinerModifier,FAvaOutlinerObject)
```

[Одноимённые определения макроса](macros.md#macro-1899)

<a id="sym-842657"></a>

## FAvaOutlinerModifier::FAvaOutlinerModifier

Plugins/VirtualProduction/Avalanche/Source/AvalancheModifiersEditor/Private/Outliner/AvaOutlinerModifier.h, строка 17 · prototype

```
FAvaOutlinerModifier::FAvaOutlinerModifier(IAvaOutliner & InOutliner,UActorModifierCoreBase * InObject)
```

[Разбор связанной реализации](symbols-0843.md#sym-842644)

<a id="sym-842658"></a>

## FAvaOutlinerModifier::GetModifier

Plugins/VirtualProduction/Avalanche/Source/AvalancheModifiersEditor/Private/Outliner/AvaOutlinerModifier.h, строка 19 · function

```
UActorModifierCoreBase * FAvaOutlinerModifier::GetModifier() const
```

Возвращает результат Modifier.Get без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 19–19

```
19 Возвращает Modifier.Get()
```

<a id="sym-842659"></a>

## FAvaOutlinerModifier::Select

Plugins/VirtualProduction/Avalanche/Source/AvalancheModifiersEditor/Private/Outliner/AvaOutlinerModifier.h, строка 22 · prototype

```
void FAvaOutlinerModifier::Select(FAvaOutlinerScopedSelection & InSelection) const
```

[Разбор связанной реализации](symbols-0843.md#sym-842646)

Комментарий исходника

```
~ Begin IAvaOutlinerItem
```

<a id="sym-842660"></a>

## FAvaOutlinerModifier::GetDisplayName

Plugins/VirtualProduction/Avalanche/Source/AvalancheModifiersEditor/Private/Outliner/AvaOutlinerModifier.h, строка 23 · prototype

```
FText FAvaOutlinerModifier::GetDisplayName() const
```

[Разбор связанной реализации](symbols-0843.md#sym-842647)

<a id="sym-842661"></a>

## FAvaOutlinerModifier::GetIconTooltipText

Plugins/VirtualProduction/Avalanche/Source/AvalancheModifiersEditor/Private/Outliner/AvaOutlinerModifier.h, строка 24 · prototype

```
FText FAvaOutlinerModifier::GetIconTooltipText() const
```

[Разбор связанной реализации](symbols-0843.md#sym-842648)

<a id="sym-842662"></a>

## FAvaOutlinerModifier::GetIcon

Plugins/VirtualProduction/Avalanche/Source/AvalancheModifiersEditor/Private/Outliner/AvaOutlinerModifier.h, строка 25 · prototype

```
FSlateIcon FAvaOutlinerModifier::GetIcon() const
```

[Разбор связанной реализации](symbols-0843.md#sym-842649)

<a id="sym-842663"></a>

## FAvaOutlinerModifier::ShowVisibility

Plugins/VirtualProduction/Avalanche/Source/AvalancheModifiersEditor/Private/Outliner/AvaOutlinerModifier.h, строка 26 · prototype

```
bool FAvaOutlinerModifier::ShowVisibility(EAvaOutlinerVisibilityType InVisibilityType) const
```

[Разбор связанной реализации](symbols-0843.md#sym-842650)

<a id="sym-842664"></a>

## FAvaOutlinerModifier::GetVisibility

Plugins/VirtualProduction/Avalanche/Source/AvalancheModifiersEditor/Private/Outliner/AvaOutlinerModifier.h, строка 27 · prototype

```
bool FAvaOutlinerModifier::GetVisibility(EAvaOutlinerVisibilityType InVisibilityType) const
```

[Разбор связанной реализации](symbols-0843.md#sym-842651)

<a id="sym-842665"></a>

## FAvaOutlinerModifier::OnVisibilityChanged

Plugins/VirtualProduction/Avalanche/Source/AvalancheModifiersEditor/Private/Outliner/AvaOutlinerModifier.h, строка 28 · prototype

```
void FAvaOutlinerModifier::OnVisibilityChanged(EAvaOutlinerVisibilityType InVisibilityType,bool bInNewVisibility)
```

[Разбор связанной реализации](symbols-0843.md#sym-842652)

<a id="sym-842666"></a>

## FAvaOutlinerModifier::CanDelete

Plugins/VirtualProduction/Avalanche/Source/AvalancheModifiersEditor/Private/Outliner/AvaOutlinerModifier.h, строка 29 · prototype

```
bool FAvaOutlinerModifier::CanDelete() const
```

[Разбор связанной реализации](symbols-0843.md#sym-842653)

<a id="sym-842667"></a>

## FAvaOutlinerModifier::Delete

Plugins/VirtualProduction/Avalanche/Source/AvalancheModifiersEditor/Private/Outliner/AvaOutlinerModifier.h, строка 30 · prototype

```
bool FAvaOutlinerModifier::Delete()
```

[Разбор связанной реализации](symbols-0843.md#sym-842654)

<a id="sym-842668"></a>

## FAvaOutlinerModifier::SetObject_Impl

Plugins/VirtualProduction/Avalanche/Source/AvalancheModifiersEditor/Private/Outliner/AvaOutlinerModifier.h, строка 35 · prototype

```
void FAvaOutlinerModifier::SetObject_Impl(UObject * InObject)
```

[Разбор связанной реализации](symbols-0843.md#sym-842655)

Комментарий исходника

```
~ Begin FAvaOutlinerObjectItem
```

<a id="sym-842669"></a>

## FAvaOutlinerModifierContextMenu::OnExtendOutlinerContextMenu

Plugins/VirtualProduction/Avalanche/Source/AvalancheModifiersEditor/Private/Outliner/AvaOutlinerModifierContextMenu.cpp, строка 13 · function

```
void FAvaOutlinerModifierContextMenu::OnExtendOutlinerContextMenu(UToolMenu * InToolMenu)
```

AST · строки 13–58

```
15 Если (!InToolMenu)
17   Завершает вызов без значения
20 Объявляет — UAvaOutlinerItemsContext* OutlinerItemsContext = InToolMenu->Context.FindContext<UAvaOutlinerItemsContext>();
22 Если (!IsValid(OutlinerItemsContext))
24   Завершает вызов без значения
27 Объявляет — const UActorModifierCoreEditorSubsystem* ExtensionSubsystem = UActorModifierCoreEditorSubsystem::Get();
29 Если (!IsValid(ExtensionSubsystem))
31   Завершает вызов без значения
34 Объявляет — TSet<TWeakObjectPtr<UObject>> ContextObjects;
35 Вызывает GetContextObjects(OutlinerItemsContext, ContextObjects)
36 Объявляет — const FActorModifierCoreEditorMenuContext MenuContext(ContextObjects);
38 Объявляет — static const FActorModifierCoreEditorMenuOptions AddMenuOptions(EActorModifierCoreEditorMenuType::Add);
39 Вызывает ExtensionSubsystem->FillModifierMenu(InToolMenu, MenuContext, AddMenuOptions)
41 Объявляет — static const FActorModifierCoreEditorMenuOptions DeleteMenuOptions(EActorModifierCoreEditorMenuType::Delete);
42 Вызывает ExtensionSubsystem->FillModifierMenu(InToolMenu, MenuContext, DeleteMenuOptions)
44 Объявляет — static const FActorModifierCoreEditorMenuOptions MoveMenuOptions(EActorModifierCoreEditorMenuType::Move);
45 Вызывает ExtensionSubsystem->FillModifierMenu(InToolMenu, MenuContext, MoveMenuOptions)
47 Объявляет — static const FActorModifierCoreEditorMenuOptions InsertAfterMenuOptions(EActorModifierCoreEditorMenuType::InsertAfter);
48 Вызывает ExtensionSubsystem->FillModifierMenu(InToolMenu, MenuContext, InsertAfterMenuOptions)
50 Объявляет — static const FActorModifierCoreEditorMenuOptions InsertBeforeMenuOptions(EActorModifierCoreEditorMenuType::InsertBefore);
51 Вызывает ExtensionSubsystem->FillModifierMenu(InToolMenu, MenuContext, InsertBeforeMenuOptions)
53 Объявляет — static const FActorModifierCoreEditorMenuOptions DisableMenuOptions(EActorModifierCoreEditorMenuType::Disable);
54 Вызывает ExtensionSubsystem->FillModifierMenu(InToolMenu, MenuContext, DisableMenuOptions)
56 Объявляет — static const FActorModifierCoreEditorMenuOptions EnableMenuOptions(EActorModifierCoreEditorMenuType::Enable);
57 Вызывает ExtensionSubsystem->FillModifierMenu(InToolMenu, MenuContext, EnableMenuOptions)
```

<a id="sym-842670"></a>

## FAvaOutlinerModifierContextMenu::GetContextObjects

Plugins/VirtualProduction/Avalanche/Source/AvalancheModifiersEditor/Private/Outliner/AvaOutlinerModifierContextMenu.cpp, строка 60 · function

```
void FAvaOutlinerModifierContextMenu::GetContextObjects(const UAvaOutlinerItemsContext * ItemsContext,TSet<TWeakObjectPtr<UObject>> & OutObjects)
```

AST · строки 60–98

```
62 Вызывает OutObjects.Empty()
64 Если (!IsValid(ItemsContext) || ItemsContext->GetItems().IsEmpty())
66   Завершает вызов без значения
69 Перебор — for (FAvaOutlinerItemWeakPtr ItemWeak : ItemsContext->GetItems())
71   Объявляет — const TSharedPtr<IAvaOutlinerItem> Item = ItemWeak.Pin();
74   Если (const FAvaOutlinerActor* ActorItem = Item->CastTo<FAvaOutlinerActor>())
76     Если (AActor* Actor = ActorItem->GetActor())
78       Вызывает OutObjects.Add(Actor)
82   Иначе
82     Если (const FAvaOutlinerModifierProxy* ModifierProxy = Item->CastTo<FAvaOutlinerModifierProxy>())
84       Если (const UActorModifierCoreStack* Stack = ModifierProxy->GetModifierStack())
86         Вызывает OutObjects.Add(Stack->GetModifiedActor())
90     Иначе
90       Если (const FAvaOutlinerModifier* ModifierItem = Item->CastTo<FAvaOutlinerModifier>())
92         Если (UActorModifierCoreBase* Modifier = ModifierItem->GetModifier())
94           Вызывает OutObjects.Add(Modifier)
```

<a id="sym-842671"></a>

## FAvaOutlinerModifierContextMenu::OnExtendOutlinerContextMenu

Plugins/VirtualProduction/Avalanche/Source/AvalancheModifiersEditor/Private/Outliner/AvaOutlinerModifierContextMenu.h, строка 18 · prototype

```
void FAvaOutlinerModifierContextMenu::OnExtendOutlinerContextMenu(UToolMenu * InToolMenu)
```

[Разбор связанной реализации](symbols-0843.md#sym-842669)

Комментарий исходника

```
Extend outliner context menu
```

<a id="sym-842672"></a>

## FAvaOutlinerModifierContextMenu::GetContextObjects

Plugins/VirtualProduction/Avalanche/Source/AvalancheModifiersEditor/Private/Outliner/AvaOutlinerModifierContextMenu.h, строка 21 · prototype

```
void FAvaOutlinerModifierContextMenu::GetContextObjects(const UAvaOutlinerItemsContext * ItemsContext,TSet<TWeakObjectPtr<UObject>> & OutObjects)
```

[Разбор связанной реализации](symbols-0843.md#sym-842670)

Комментарий исходника

```
Gets all pertinent context object in this context
```

<a id="sym-842673"></a>

## DEFINE_LOG_CATEGORY_STATIC

Plugins/VirtualProduction/Avalanche/Source/AvalancheModifiersEditor/Private/Outliner/AvaOutlinerModifierDropHandler.cpp, строка 18 · prototype

```
DEFINE_LOG_CATEGORY_STATIC(LogAvaOutlinerModifierDropHandler,Log,All)
```

[Одноимённые определения макроса](macros.md#macro-424)

<a id="sym-842674"></a>

## FAvaOutlinerModifierDropHandler::IsDraggedItemSupported

Plugins/VirtualProduction/Avalanche/Source/AvalancheModifiersEditor/Private/Outliner/AvaOutlinerModifierDropHandler.cpp, строка 20 · function

```
bool FAvaOutlinerModifierDropHandler::IsDraggedItemSupported(const FAvaOutlinerItemPtr & InDraggedItem) const
```

AST · строки 20–23

```
22 Возвращает InDraggedItem->IsA<FAvaOutlinerModifier>() || InDraggedItem->IsA<FAvaOutlinerModifierProxy>()
```

<a id="sym-842675"></a>

## FAvaOutlinerModifierDropHandler::CanDrop

Plugins/VirtualProduction/Avalanche/Source/AvalancheModifiersEditor/Private/Outliner/AvaOutlinerModifierDropHandler.cpp, строка 25 · function

```
TOptional<EItemDropZone> FAvaOutlinerModifierDropHandler::CanDrop(EItemDropZone InDropZone,FAvaOutlinerItemPtr InTargetItem) const
```

AST · строки 25–65

```
28 Если (const FAvaOutlinerActor* const TargetActorItem = InTargetItem->CastTo<FAvaOutlinerActor>())
30   Возвращает CanDropOnActor(TargetActorItem->GetActor(), InDropZone)
34 Если (const FAvaOutlinerModifierProxy* const TargetModifierProxy = InTargetItem->CastTo<FAvaOutlinerModifierProxy>())
36   Если (const UActorModifierCoreStack* const ModifierStack = TargetModifierProxy->GetModifierStack())
38     Возвращает CanDropOnActor(ModifierStack->GetModifiedActor(), InDropZone)
40   Возвращает TOptional<EItemDropZone>()
44 Объявляет — const FAvaOutlinerModifier* const TargetModifierItem = InTargetItem->CastTo<FAvaOutlinerModifier>();
45 Если (!TargetModifierItem || !TargetModifierItem->GetModifier())
47   Возвращает TOptional<EItemDropZone>()
50 Объявляет — UActorModifierCoreBase* TargetModifier = TargetModifierItem->GetModifier();
51 Объявляет — const UActorModifierCoreSubsystem* ModifierSubsystem = UActorModifierCoreSubsystem::Get();
52 Объявляет — const EActorModifierCoreStackPosition Position = InDropZone == EItemDropZone::AboveItem ? EActorModifierCoreStackPosition::Before : EActorModifierCoreStackPosition::After;
54 Объявляет — TArray<UActorModifierCoreBase*> MoveModifiers;
55 Объявляет — TArray<UActorModifierCoreBase*> CloneModifiers;
56 Вызывает ModifierSubsystem->GetSortedModifiers(GetDraggedModifiers(), TargetModifier->GetModifiedActor(), TargetModifier, Position, MoveModifiers, CloneModifiers)
59 Если (MoveModifiers.IsEmpty() && CloneModifiers.IsEmpty())
61   Возвращает TOptional<EItemDropZone>()
64 Возвращает InDropZone
```

<a id="sym-842676"></a>

## FAvaOutlinerModifierDropHandler::Drop

Plugins/VirtualProduction/Avalanche/Source/AvalancheModifiersEditor/Private/Outliner/AvaOutlinerModifierDropHandler.cpp, строка 67 · function

```
bool FAvaOutlinerModifierDropHandler::Drop(EItemDropZone InDropZone,FAvaOutlinerItemPtr InTargetItem)
```

AST · строки 67–93

```
69 Если (const FAvaOutlinerActor* const TargetActorItem = InTargetItem->CastTo<FAvaOutlinerActor>())
71   Возвращает DropModifiersInActor(TargetActorItem->GetActor(), InDropZone)
75 Если (const FAvaOutlinerModifierProxy* const TargetModifierProxy = InTargetItem->CastTo<FAvaOutlinerModifierProxy>())
77   Если (const UActorModifierCoreStack* const ModifierStack = TargetModifierProxy->GetModifierStack())
79     Возвращает DropModifiersInActor(ModifierStack->GetModifiedActor(), InDropZone)
81   Возвращает false
85 Объявляет — const FAvaOutlinerModifier* const TargetModifierItem = InTargetItem->CastTo<FAvaOutlinerModifier>();
86 Если (!TargetModifierItem || !TargetModifierItem->GetModifier())
88   Возвращает false
91 Объявляет — UActorModifierCoreBase* TargetModifier = TargetModifierItem->GetModifier();
92 Возвращает DropModifiersInModifier(TargetModifier, InDropZone)
```

<a id="sym-842677"></a>

## FAvaOutlinerModifierDropHandler::GetDraggedModifiers

Plugins/VirtualProduction/Avalanche/Source/AvalancheModifiersEditor/Private/Outliner/AvaOutlinerModifierDropHandler.cpp, строка 95 · function

```
TSet<UActorModifierCoreBase * > FAvaOutlinerModifierDropHandler::GetDraggedModifiers() const
```

AST · строки 95–121

```
97 Объявляет — TSet<UActorModifierCoreBase*> OutDraggedModifiers;
100 Вызывает ForEachItem<IAvaOutlinerItem>([&OutDraggedModifiers](IAvaOutlinerItem& InItem)->EIterationResult { if (const FAvaOutlinerModifierProxy* const ModifierItemProxy = InItem.CastTo<FAvaOutlinerModifierProxy>()) { if (const UActorModifierCoreStack* const ModifierStack = ModifierItemProxy->GetModifierStack()) { OutDraggedModifiers.Append(ModifierStack->GetModifiers()); } } else if (const FAvaOutlinerModifier* const ModifierItem = InItem.CastTo<FAvaOutlinerModifier>()) { if (UActorModifierCoreBase* const Modifier = ModifierItem->GetModifier()) { OutDraggedModifiers.Add(Modifier); } } return EIterationResult::Continue; })
120 Возвращает OutDraggedModifiers
```

<a id="sym-842678"></a>

## FAvaOutlinerModifierDropHandler::GetDraggedModifiers::__anoneca50bc80102

Plugins/VirtualProduction/Avalanche/Source/AvalancheModifiersEditor/Private/Outliner/AvaOutlinerModifierDropHandler.cpp, строка 101 · function

```
EIterationResult FAvaOutlinerModifierDropHandler::GetDraggedModifiers::__anoneca50bc80102(IAvaOutlinerItem& InItem)
```

Лямбда AST · строки 101–118

```
100 Захват лямбды — [&OutDraggedModifiers]
102 Если (const FAvaOutlinerModifierProxy* const ModifierItemProxy = InItem.CastTo<FAvaOutlinerModifierProxy>())
104   Если (const UActorModifierCoreStack* const ModifierStack = ModifierItemProxy->GetModifierStack())
106     Вызывает OutDraggedModifiers.Append(ModifierStack->GetModifiers())
109 Иначе
109   Если (const FAvaOutlinerModifier* const ModifierItem = InItem.CastTo<FAvaOutlinerModifier>())
111     Если (UActorModifierCoreBase* const Modifier = ModifierItem->GetModifier())
113       Вызывает OutDraggedModifiers.Add(Modifier)
117 Возвращает EIterationResult::Continue
```

<a id="sym-842679"></a>

## FAvaOutlinerModifierDropHandler::CanDropOnActor

Plugins/VirtualProduction/Avalanche/Source/AvalancheModifiersEditor/Private/Outliner/AvaOutlinerModifierDropHandler.cpp, строка 123 · function

```
TOptional<EItemDropZone> FAvaOutlinerModifierDropHandler::CanDropOnActor(AActor * InActor,EItemDropZone InDropZone) const
```

AST · строки 123–154

```
125 Если (!IsValid(InActor))
127   Возвращает TOptional<EItemDropZone>()
130 Объявляет — const UActorModifierCoreSubsystem* const ModifierSubsystem = UActorModifierCoreSubsystem::Get();
131 Если (!IsValid(ModifierSubsystem))
133   Возвращает TOptional<EItemDropZone>()
136 Объявляет — const TSet<FName> AllowedModifiers = ModifierSubsystem->GetAllowedModifiers(InActor);
137 Объявляет — const TSet<UActorModifierCoreBase*> DraggedModifiers = GetDraggedModifiers();
140 Объявляет — bool bHasAllowedModifiers = false;
141 Перебор — for (const UActorModifierCoreBase* Modifier : DraggedModifiers)
143   Если (AllowedModifiers.Contains(Modifier->GetModifierName()))
145     Записывает в bHasAllowedModifiers значение true
146     Выходит из ближайшего цикла или switch — break;
151 Возвращает bHasAllowedModifiers ? EItemDropZone::OntoItem : TOptional<EItemDropZone>()
```

<a id="sym-842680"></a>

## FAvaOutlinerModifierDropHandler::DropModifiersInActor

Plugins/VirtualProduction/Avalanche/Source/AvalancheModifiersEditor/Private/Outliner/AvaOutlinerModifierDropHandler.cpp, строка 156 · function

```
bool FAvaOutlinerModifierDropHandler::DropModifiersInActor(AActor * InActor,EItemDropZone InDropZone) const
```

AST · строки 156–217

```
158 Объявляет — const UActorModifierCoreSubsystem* const ModifierSubsystem = UActorModifierCoreSubsystem::Get();
160 Если (!IsValid(ModifierSubsystem))
162   Возвращает false
165 Объявляет — const EActorModifierCoreStackPosition Position = InDropZone == EItemDropZone::AboveItem ? EActorModifierCoreStackPosition::Before : EActorModifierCoreStackPosition::After;
167 Объявляет — TArray<UActorModifierCoreBase*> MoveModifiers;
168 Объявляет — TArray<UActorModifierCoreBase*> CloneModifiers;
169 Вызывает ModifierSubsystem->GetSortedModifiers(GetDraggedModifiers(), InActor, nullptr, Position, MoveModifiers, CloneModifiers)
171 Если (CloneModifiers.IsEmpty())
173   Возвращает false
176 Вызывает UE_LOGF(LogAvaOutlinerModifierDropHandler, Log, "Dropping %i modifier(s) on actor %ls (Clone)" , CloneModifiers.Num() , *InActor->GetActorNameOrLabel())
180 Объявляет — bool bSuccess = false;
182 Если (UActorModifierCoreStack* const Stack = ModifierSubsystem->AddActorModifierStack(InActor))
184   Объявляет — FText FailReason;
185   Объявляет — FActorModifierCoreStackCloneOp CloneOp;
186   Записывает в CloneOp.bShouldTransact значение true
187   Записывает в CloneOp.FailReason значение &FailReason
189   Записывает в bSuccess значение ModifierSubsystem->CloneModifiers(CloneModifiers, Stack, CloneOp).Num() == CloneModifiers.Num()
193   Если (bSuccess && !FSlateApplication::Get().GetModifierKeys().IsAltDown())
195     Объявляет — FActorModifierCoreStackRemoveOp RemoveOp;
196     Записывает в RemoveOp.bShouldTransact значение true
197     Записывает в RemoveOp.FailReason значение &FailReason
199     Записывает в bSuccess значение ModifierSubsystem->RemoveModifiers(TSet<UActorModifierCoreBase*>(CloneModifiers), RemoveOp)
202   Если (!FailReason.IsEmpty())
204     Вызывает UE_LOGF(LogAvaOutlinerModifierDropHandler, Warning, "Dropping %i modifier(s) on actor %ls (Clone) failed with reason : %ls", CloneModifiers.Num(), *InActor->GetActorNameOrLabel(), *FailReason.ToString())
209     Объявляет — FNotificationInfo NotificationInfo(FailReason);
210     Записывает в NotificationInfo.ExpireDuration значение 3.f
211     Записывает в NotificationInfo.bFireAndForget значение true
212     Вызывает FSlateNotificationManager::Get().AddNotification(NotificationInfo)
216 Возвращает bSuccess
```

<a id="sym-842681"></a>

## FAvaOutlinerModifierDropHandler::DropModifiersInModifier

Plugins/VirtualProduction/Avalanche/Source/AvalancheModifiersEditor/Private/Outliner/AvaOutlinerModifierDropHandler.cpp, строка 219 · function

```
bool FAvaOutlinerModifierDropHandler::DropModifiersInModifier(UActorModifierCoreBase * InTargetModifier,EItemDropZone InDropZone) const
```

AST · строки 219–301

```
221 Объявляет — const UActorModifierCoreSubsystem* const ModifierSubsystem = UActorModifierCoreSubsystem::Get();
223 Объявляет — const UActorModifierCoreStack* const TargetStack = InTargetModifier->GetModifierStack();
225 Если (!IsValid(ModifierSubsystem) || !IsValid(TargetStack))
227   Возвращает false
230 Объявляет — AActor* const TargetActor = InTargetModifier->GetModifiedActor();
231 Объявляет — const EActorModifierCoreStackPosition Position = InDropZone == EItemDropZone::AboveItem ? EActorModifierCoreStackPosition::Before : EActorModifierCoreStackPosition::After;
233 Объявляет — TArray<UActorModifierCoreBase*> MoveModifiers;
234 Объявляет — TArray<UActorModifierCoreBase*> CloneModifiers;
235 Вызывает ModifierSubsystem->GetSortedModifiers(GetDraggedModifiers(), TargetActor, InTargetModifier, Position, MoveModifiers, CloneModifiers)
237 Объявляет — bool bSuccess = false;
238 Объявляет — FText FailReason;
240 Если (!MoveModifiers.IsEmpty())
242   Вызывает UE_LOGF(LogAvaOutlinerModifierDropHandler, Log, "Dropping %i modifier(s) %ls modifier %ls on actor %ls (Move)" , MoveModifiers.Num() , Position == EActorModifierCoreStackPosition::After ? TEXT("after") : TEXT("before") , *InTargetModifier->GetModifierName().ToString() , *TargetActor->GetActorNameOrLabel())
248   Объявляет — FActorModifierCoreStackMoveOp MoveOp;
249   Записывает в MoveOp.bShouldTransact значение true
250   Записывает в MoveOp.FailReason значение &FailReason
251   Записывает в MoveOp.MovePosition значение Position
252   Записывает в MoveOp.MovePositionContext значение InTargetModifier
254   Записывает в bSuccess значение ModifierSubsystem->MoveModifiers(MoveModifiers, InTargetModifier->GetModifierStack(), MoveOp)
256 Иначе
256   Если (!CloneModifiers.IsEmpty())
258     Вызывает UE_LOGF(LogAvaOutlinerModifierDropHandler, Log, "Dropping %i modifier(s) %ls modifier %ls on actor %ls (Clone)" , CloneModifiers.Num() , Position == EActorModifierCoreStackPosition::After ? TEXT("after") : TEXT("before") , *InTargetModifier->GetModifierName().ToString() , *TargetActor->GetActorNameOrLabel())
264     Объявляет — FActorModifierCoreStackCloneOp CloneOp;
265     Записывает в CloneOp.bShouldTransact значение true
266     Записывает в CloneOp.FailReason значение &FailReason
267     Записывает в CloneOp.ClonePosition значение Position
268     Записывает в CloneOp.ClonePositionContext значение InTargetModifier
270     Записывает в bSuccess значение ModifierSubsystem->CloneModifiers(CloneModifiers, InTargetModifier->GetModifierStack(), CloneOp).Num() == CloneModifiers.Num()
274     Если (bSuccess && !FSlateApplication::Get().GetModifierKeys().IsAltDown())
276       Объявляет — FActorModifierCoreStackRemoveOp RemoveOp;
277       Записывает в RemoveOp.bShouldTransact значение true
278       Записывает в RemoveOp.FailReason значение &FailReason
280       Записывает в bSuccess значение ModifierSubsystem->RemoveModifiers(TSet<UActorModifierCoreBase*>(CloneModifiers), RemoveOp)
284 Если (!FailReason.IsEmpty())
286   Вызывает UE_LOGF(LogAvaOutlinerModifierDropHandler, Warning, "Dropping %i modifier(s) %ls modifier %ls on actor %ls (%ls) failed with reason : %ls" , MoveModifiers.IsEmpty() ? CloneModifiers.Num() : MoveModifiers.Num() , Position == EActorModifierCoreStackPosition::After ? TEXT("after") : TEXT("before") , *InTargetModifier->GetModifierName().ToString() , *TargetActor->GetActorNameOrLabel() , MoveModifiers.IsEmpty() ? TEXT("Clone") : TEXT("Move") , *FailReason.ToString())
294   Объявляет — FNotificationInfo NotificationInfo(FailReason);
295   Записывает в NotificationInfo.ExpireDuration значение 3.f
296   Записывает в NotificationInfo.bFireAndForget значение true
297   Вызывает FSlateNotificationManager::Get().AddNotification(NotificationInfo)
300 Возвращает bSuccess
```

<a id="sym-842682"></a>

## FAvaOutlinerModifierDropHandler::UE_AVA_INHERITS

Plugins/VirtualProduction/Avalanche/Source/AvalancheModifiersEditor/Private/Outliner/AvaOutlinerModifierDropHandler.h, строка 15 · prototype

```
FAvaOutlinerModifierDropHandler::UE_AVA_INHERITS(FAvaOutlinerModifierDropHandler,FAvaOutlinerItemDropHandler)
```

[Одноимённые определения макроса](macros.md#macro-1898)

<a id="sym-842683"></a>

## FAvaOutlinerModifierDropHandler::IsDraggedItemSupported

Plugins/VirtualProduction/Avalanche/Source/AvalancheModifiersEditor/Private/Outliner/AvaOutlinerModifierDropHandler.h, строка 19 · prototype

```
bool FAvaOutlinerModifierDropHandler::IsDraggedItemSupported(const FAvaOutlinerItemPtr & InDraggedItem) const
```

[Разбор связанной реализации](symbols-0843.md#sym-842674)

Комментарий исходника

```
~ Begin FAvaOutlinerItemDropHandler
```

<a id="sym-842684"></a>

## FAvaOutlinerModifierDropHandler::CanDrop

Plugins/VirtualProduction/Avalanche/Source/AvalancheModifiersEditor/Private/Outliner/AvaOutlinerModifierDropHandler.h, строка 20 · prototype

```
TOptional<EItemDropZone> FAvaOutlinerModifierDropHandler::CanDrop(EItemDropZone InDropZone,FAvaOutlinerItemPtr InTargetItem) const
```

[Разбор связанной реализации](symbols-0843.md#sym-842675)

<a id="sym-842685"></a>

## FAvaOutlinerModifierDropHandler::Drop

Plugins/VirtualProduction/Avalanche/Source/AvalancheModifiersEditor/Private/Outliner/AvaOutlinerModifierDropHandler.h, строка 21 · prototype

```
bool FAvaOutlinerModifierDropHandler::Drop(EItemDropZone InDropZone,FAvaOutlinerItemPtr InTargetItem)
```

[Разбор связанной реализации](symbols-0843.md#sym-842676)

<a id="sym-842686"></a>

## FAvaOutlinerModifierDropHandler::GetDraggedModifiers

Plugins/VirtualProduction/Avalanche/Source/AvalancheModifiersEditor/Private/Outliner/AvaOutlinerModifierDropHandler.h, строка 25 · prototype

```
TSet<UActorModifierCoreBase * > FAvaOutlinerModifierDropHandler::GetDraggedModifiers() const
```

[Разбор связанной реализации](symbols-0843.md#sym-842677)

Комментарий исходника

```
Get raw dragged modifiers set
```

<a id="sym-842687"></a>

## FAvaOutlinerModifierDropHandler::CanDropOnActor

Plugins/VirtualProduction/Avalanche/Source/AvalancheModifiersEditor/Private/Outliner/AvaOutlinerModifierDropHandler.h, строка 27 · prototype

```
TOptional<EItemDropZone> FAvaOutlinerModifierDropHandler::CanDropOnActor(AActor * InActor,EItemDropZone InDropZone) const
```

[Разбор связанной реализации](symbols-0843.md#sym-842679)

<a id="sym-842688"></a>

## FAvaOutlinerModifierDropHandler::DropModifiersInActor

Plugins/VirtualProduction/Avalanche/Source/AvalancheModifiersEditor/Private/Outliner/AvaOutlinerModifierDropHandler.h, строка 28 · prototype

```
bool FAvaOutlinerModifierDropHandler::DropModifiersInActor(AActor * InActor,EItemDropZone InDropZone) const
```

[Разбор связанной реализации](symbols-0843.md#sym-842680)

<a id="sym-842689"></a>

## FAvaOutlinerModifierDropHandler::DropModifiersInModifier

Plugins/VirtualProduction/Avalanche/Source/AvalancheModifiersEditor/Private/Outliner/AvaOutlinerModifierDropHandler.h, строка 29 · prototype

```
bool FAvaOutlinerModifierDropHandler::DropModifiersInModifier(UActorModifierCoreBase * InTargetModifier,EItemDropZone InDropZone) const
```

[Разбор связанной реализации](symbols-0843.md#sym-842681)

<a id="sym-842690"></a>

## FAvaOutlinerModifierProxy::FAvaOutlinerModifierProxy

Plugins/VirtualProduction/Avalanche/Source/AvalancheModifiersEditor/Private/Outliner/AvaOutlinerModifierProxy.cpp, строка 14 · function

```
FAvaOutlinerModifierProxy::FAvaOutlinerModifierProxy(IAvaOutliner & InOutliner,const FAvaOutlinerItemPtr & InParentItem)
```

AST · строки 14–18

```
15 Инициализирует — : Super(InOutliner, InParentItem)
17 Записывает в ModifierIcon значение FSlateIconFinder::FindIconForClass(UActorModifierCoreBase::StaticClass())
```

<a id="sym-842691"></a>

## FAvaOutlinerModifierProxy::GetModifierStack

Plugins/VirtualProduction/Avalanche/Source/AvalancheModifiersEditor/Private/Outliner/AvaOutlinerModifierProxy.cpp, строка 20 · function

```
UActorModifierCoreStack * FAvaOutlinerModifierProxy::GetModifierStack() const
```

AST · строки 20–37

```
22 Объявляет — const AActor* Actor = GetActor();
24 Если (!Actor)
26   Возвращает nullptr
29 Объявляет — const UActorModifierCoreSubsystem* const ModifierSubsystem = UActorModifierCoreSubsystem::Get();
31 Если (!ModifierSubsystem)
33   Возвращает nullptr
36 Возвращает ModifierSubsystem->GetActorModifierStack(Actor)
```

<a id="sym-842692"></a>

## FAvaOutlinerModifierProxy::GetActor

Plugins/VirtualProduction/Avalanche/Source/AvalancheModifiersEditor/Private/Outliner/AvaOutlinerModifierProxy.cpp, строка 39 · function

```
AActor * FAvaOutlinerModifierProxy::GetActor() const
```

AST · строки 39–54

```
41 Объявляет — const FAvaOutlinerItemPtr Parent = GetParent();
43 Если (!Parent.IsValid())
45   Возвращает nullptr
48 Если (const FAvaOutlinerActor* const ActorItem = Parent->CastTo<FAvaOutlinerActor>())
50   Возвращает ActorItem->GetActor()
53 Возвращает nullptr
```

<a id="sym-842693"></a>

## FAvaOutlinerModifierProxy::OnItemRegistered

Plugins/VirtualProduction/Avalanche/Source/AvalancheModifiersEditor/Private/Outliner/AvaOutlinerModifierProxy.cpp, строка 56 · function

```
void FAvaOutlinerModifierProxy::OnItemRegistered()
```

AST · строки 56–60

```
58 Вызывает Super::OnItemRegistered()
59 Вызывает BindDelegates()
```

<a id="sym-842694"></a>

## FAvaOutlinerModifierProxy::OnItemUnregistered

Plugins/VirtualProduction/Avalanche/Source/AvalancheModifiersEditor/Private/Outliner/AvaOutlinerModifierProxy.cpp, строка 62 · function

```
void FAvaOutlinerModifierProxy::OnItemUnregistered()
```

AST · строки 62–66

```
64 Вызывает Super::OnItemUnregistered()
65 Вызывает UnbindDelegates()
```

<a id="sym-842695"></a>

## FAvaOutlinerModifierProxy::Select

Plugins/VirtualProduction/Avalanche/Source/AvalancheModifiersEditor/Private/Outliner/AvaOutlinerModifierProxy.cpp, строка 68 · function

```
void FAvaOutlinerModifierProxy::Select(FAvaOutlinerScopedSelection & InSelection) const
```

AST · строки 68–74

```
70 Если (UActorModifierCoreStack* const ModifierStack = GetModifierStack())
72   Вызывает InSelection.Select(ModifierStack)
```

<a id="sym-842696"></a>

## FAvaOutlinerModifierProxy::GetDisplayName

Plugins/VirtualProduction/Avalanche/Source/AvalancheModifiersEditor/Private/Outliner/AvaOutlinerModifierProxy.cpp, строка 76 · function

```
FText FAvaOutlinerModifierProxy::GetDisplayName() const
```

Возвращает результат LOCTEXT с аргументами "DisplayName", "Modifiers". Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 76–79

```
78 Возвращает LOCTEXT("DisplayName", "Modifiers")
```

<a id="sym-842697"></a>

## FAvaOutlinerModifierProxy::GetIcon

Plugins/VirtualProduction/Avalanche/Source/AvalancheModifiersEditor/Private/Outliner/AvaOutlinerModifierProxy.cpp, строка 81 · function

```
FSlateIcon FAvaOutlinerModifierProxy::GetIcon() const
```

AST · строки 81–84

```
83 Возвращает ModifierIcon
```

<a id="sym-842698"></a>

## FAvaOutlinerModifierProxy::GetIconTooltipText

Plugins/VirtualProduction/Avalanche/Source/AvalancheModifiersEditor/Private/Outliner/AvaOutlinerModifierProxy.cpp, строка 86 · function

```
FText FAvaOutlinerModifierProxy::GetIconTooltipText() const
```

Возвращает результат LOCTEXT с аргументами "Tooltip", "Shows all the Modifiers found in the Root Stack of an Actor". Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 86–89

```
88 Возвращает LOCTEXT("Tooltip", "Shows all the Modifiers found in the Root Stack of an Actor")
```

<a id="sym-842699"></a>

## FAvaOutlinerModifierProxy::CanDelete

Plugins/VirtualProduction/Avalanche/Source/AvalancheModifiersEditor/Private/Outliner/AvaOutlinerModifierProxy.cpp, строка 91 · function

```
bool FAvaOutlinerModifierProxy::CanDelete() const
```

AST · строки 91–94

```
93 Возвращает GetModifierStack() != nullptr
```

<a id="sym-842700"></a>

## FAvaOutlinerModifierProxy::Delete

Plugins/VirtualProduction/Avalanche/Source/AvalancheModifiersEditor/Private/Outliner/AvaOutlinerModifierProxy.cpp, строка 96 · function

```
bool FAvaOutlinerModifierProxy::Delete()
```

AST · строки 96–112

```
98 Объявляет — UActorModifierCoreStack* ModifierStack = GetModifierStack();
99 Объявляет — const UActorModifierCoreSubsystem* ModifierSubsystem = UActorModifierCoreSubsystem::Get();
101 Если (ModifierStack && ModifierSubsystem)
103   Объявляет — FText FailReason;
104   Объявляет — FActorModifierCoreStackRemoveOp RemoveOp;
105   Записывает в RemoveOp.FailReason значение &FailReason
106   Записывает в RemoveOp.bShouldTransact значение false
108   Возвращает ModifierSubsystem->RemoveModifiers(TSet<UActorModifierCoreBase*>{ModifierStack->GetModifiers()}, RemoveOp)
111 Возвращает false
```

<a id="sym-842701"></a>

## FAvaOutlinerModifierProxy::GetProxiedItems

Plugins/VirtualProduction/Avalanche/Source/AvalancheModifiersEditor/Private/Outliner/AvaOutlinerModifierProxy.cpp, строка 114 · function

```
void FAvaOutlinerModifierProxy::GetProxiedItems(const TSharedRef<IAvaOutlinerItem> & InParent,TArray<FAvaOutlinerItemPtr> & OutChildren,bool bInRecursive)
```

AST · строки 114–131

```
116 Если (const UActorModifierCoreStack* const ModifierStack = GetModifierStack())
118   Перебор — for (UActorModifierCoreBase* const Modifier : ModifierStack->GetModifiers())
120     Объявляет — const FAvaOutlinerItemPtr ModifierItem = Outliner.FindOrAdd<FAvaOutlinerModifier>(Modifier);
121     Вызывает ModifierItem->SetParent(SharedThis(this))
123     Вызывает OutChildren.Add(ModifierItem)
125     Если (bInRecursive)
127       Вызывает ModifierItem->FindChildren(OutChildren, bInRecursive)
```

<a id="sym-842702"></a>

## FAvaOutlinerModifierProxy::BindDelegates

Plugins/VirtualProduction/Avalanche/Source/AvalancheModifiersEditor/Private/Outliner/AvaOutlinerModifierProxy.cpp, строка 133 · function

```
void FAvaOutlinerModifierProxy::BindDelegates()
```

AST · строки 133–140

```
135 Вызывает UnbindDelegates()
136 Вызывает UActorModifierCoreStack::OnModifierAdded().AddSP(this, &FAvaOutlinerModifierProxy::OnModifierAdded)
137 Вызывает UActorModifierCoreStack::OnModifierRemoved().AddSP(this, &FAvaOutlinerModifierProxy::OnModifierRemoved)
138 Вызывает UActorModifierCoreStack::OnModifierMoved().AddSP(this, &FAvaOutlinerModifierProxy::OnModifierUpdated)
139 Вызывает UActorModifierCoreStack::OnModifierReplaced().AddSP(this, &FAvaOutlinerModifierProxy::OnModifierUpdated)
```

<a id="sym-842703"></a>

## FAvaOutlinerModifierProxy::UnbindDelegates

Plugins/VirtualProduction/Avalanche/Source/AvalancheModifiersEditor/Private/Outliner/AvaOutlinerModifierProxy.cpp, строка 142 · function

```
void FAvaOutlinerModifierProxy::UnbindDelegates()
```

AST · строки 142–148

```
144 Вызывает UActorModifierCoreStack::OnModifierAdded().RemoveAll(this)
145 Вызывает UActorModifierCoreStack::OnModifierRemoved().RemoveAll(this)
146 Вызывает UActorModifierCoreStack::OnModifierMoved().RemoveAll(this)
147 Вызывает UActorModifierCoreStack::OnModifierReplaced().RemoveAll(this)
```

<a id="sym-842704"></a>

## FAvaOutlinerModifierProxy::OnModifierAdded

Plugins/VirtualProduction/Avalanche/Source/AvalancheModifiersEditor/Private/Outliner/AvaOutlinerModifierProxy.cpp, строка 150 · function

```
void FAvaOutlinerModifierProxy::OnModifierAdded(UActorModifierCoreBase * InItemChanged,EActorModifierCoreEnableReason InReason)
```

Передаёт управление OnModifierUpdated с аргументами InItemChanged. Сам вызов записан как отдельная инструкция.

AST · строки 150–153

```
152 Вызывает OnModifierUpdated(InItemChanged)
```

<a id="sym-842705"></a>

## FAvaOutlinerModifierProxy::OnModifierRemoved

Plugins/VirtualProduction/Avalanche/Source/AvalancheModifiersEditor/Private/Outliner/AvaOutlinerModifierProxy.cpp, строка 155 · function

```
void FAvaOutlinerModifierProxy::OnModifierRemoved(UActorModifierCoreBase * InItemChanged,EActorModifierCoreDisableReason InReason)
```

Передаёт управление OnModifierUpdated с аргументами InItemChanged. Сам вызов записан как отдельная инструкция.

AST · строки 155–158

```
157 Вызывает OnModifierUpdated(InItemChanged)
```

<a id="sym-842706"></a>

## FAvaOutlinerModifierProxy::OnModifierUpdated

Plugins/VirtualProduction/Avalanche/Source/AvalancheModifiersEditor/Private/Outliner/AvaOutlinerModifierProxy.cpp, строка 160 · function

```
void FAvaOutlinerModifierProxy::OnModifierUpdated(UActorModifierCoreBase * ItemChanged)
```

AST · строки 160–175

```
162 Объявляет — const UActorModifierCoreStack* ThisStack = GetModifierStack();
163 Объявляет — const AActor* ThisActor = GetActor();
165 Если (IsValid(ItemChanged) && (IsValid(ThisStack) || IsValid(ThisActor)))
167   Объявляет — const UActorModifierCoreStack* UpdatedStack = ItemChanged->GetModifierStack();
169   Если (UpdatedStack == ThisStack || ItemChanged->GetModifiedActor() == ThisActor)
171     Вызывает RefreshChildren()
172     Вызывает Outliner.RequestRefresh()
```

<a id="sym-842707"></a>

## FAvaOutlinerModifierProxy::UE_AVA_INHERITS_WITH_SUPER

Plugins/VirtualProduction/Avalanche/Source/AvalancheModifiersEditor/Private/Outliner/AvaOutlinerModifierProxy.h, строка 18 · prototype

```
FAvaOutlinerModifierProxy::UE_AVA_INHERITS_WITH_SUPER(FAvaOutlinerModifierProxy,FAvaOutlinerItemProxy)
```

[Одноимённые определения макроса](macros.md#macro-1899)

<a id="sym-842708"></a>

## FAvaOutlinerModifierProxy::FAvaOutlinerModifierProxy

Plugins/VirtualProduction/Avalanche/Source/AvalancheModifiersEditor/Private/Outliner/AvaOutlinerModifierProxy.h, строка 20 · prototype

```
FAvaOutlinerModifierProxy::FAvaOutlinerModifierProxy(IAvaOutliner & InOutliner,const FAvaOutlinerItemPtr & InParentItem)
```

[Разбор связанной реализации](symbols-0843.md#sym-842690)

<a id="sym-842709"></a>

## FAvaOutlinerModifierProxy::GetModifierStack

Plugins/VirtualProduction/Avalanche/Source/AvalancheModifiersEditor/Private/Outliner/AvaOutlinerModifierProxy.h, строка 23 · prototype

```
UActorModifierCoreStack * FAvaOutlinerModifierProxy::GetModifierStack() const
```

[Разбор связанной реализации](symbols-0843.md#sym-842691)

Комментарий исходника

```
Gets the Modifier Stack to use (e.g. for an Actor it would be the Root Modifier Stack)
```

<a id="sym-842710"></a>

## FAvaOutlinerModifierProxy::GetActor

Plugins/VirtualProduction/Avalanche/Source/AvalancheModifiersEditor/Private/Outliner/AvaOutlinerModifierProxy.h, строка 24 · prototype

```
AActor * FAvaOutlinerModifierProxy::GetActor() const
```

[Разбор связанной реализации](symbols-0843.md#sym-842692)

<a id="sym-842711"></a>

## FAvaOutlinerModifierProxy::OnItemRegistered

Plugins/VirtualProduction/Avalanche/Source/AvalancheModifiersEditor/Private/Outliner/AvaOutlinerModifierProxy.h, строка 27 · prototype

```
void FAvaOutlinerModifierProxy::OnItemRegistered()
```

[Разбор связанной реализации](symbols-0843.md#sym-842693)

Комментарий исходника

```
~ Begin IAvaOutlinerItem
```

<a id="sym-842712"></a>

## FAvaOutlinerModifierProxy::OnItemUnregistered

Plugins/VirtualProduction/Avalanche/Source/AvalancheModifiersEditor/Private/Outliner/AvaOutlinerModifierProxy.h, строка 28 · prototype

```
void FAvaOutlinerModifierProxy::OnItemUnregistered()
```

[Разбор связанной реализации](symbols-0843.md#sym-842694)

<a id="sym-842713"></a>

## FAvaOutlinerModifierProxy::Select

Plugins/VirtualProduction/Avalanche/Source/AvalancheModifiersEditor/Private/Outliner/AvaOutlinerModifierProxy.h, строка 29 · prototype

```
void FAvaOutlinerModifierProxy::Select(FAvaOutlinerScopedSelection & InSelection) const
```

[Разбор связанной реализации](symbols-0843.md#sym-842695)

<a id="sym-842714"></a>

## FAvaOutlinerModifierProxy::GetDisplayName

Plugins/VirtualProduction/Avalanche/Source/AvalancheModifiersEditor/Private/Outliner/AvaOutlinerModifierProxy.h, строка 30 · prototype

```
FText FAvaOutlinerModifierProxy::GetDisplayName() const
```

[Разбор связанной реализации](symbols-0843.md#sym-842696)

<a id="sym-842715"></a>

## FAvaOutlinerModifierProxy::GetIcon

Plugins/VirtualProduction/Avalanche/Source/AvalancheModifiersEditor/Private/Outliner/AvaOutlinerModifierProxy.h, строка 31 · prototype

```
FSlateIcon FAvaOutlinerModifierProxy::GetIcon() const
```

[Разбор связанной реализации](symbols-0843.md#sym-842697)

<a id="sym-842716"></a>

## FAvaOutlinerModifierProxy::GetIconTooltipText

Plugins/VirtualProduction/Avalanche/Source/AvalancheModifiersEditor/Private/Outliner/AvaOutlinerModifierProxy.h, строка 32 · prototype

```
FText FAvaOutlinerModifierProxy::GetIconTooltipText() const
```

[Разбор связанной реализации](symbols-0843.md#sym-842698)

<a id="sym-842717"></a>

## FAvaOutlinerModifierProxy::CanDelete

Plugins/VirtualProduction/Avalanche/Source/AvalancheModifiersEditor/Private/Outliner/AvaOutlinerModifierProxy.h, строка 33 · prototype

```
bool FAvaOutlinerModifierProxy::CanDelete() const
```

[Разбор связанной реализации](symbols-0843.md#sym-842699)

<a id="sym-842718"></a>

## FAvaOutlinerModifierProxy::Delete

Plugins/VirtualProduction/Avalanche/Source/AvalancheModifiersEditor/Private/Outliner/AvaOutlinerModifierProxy.h, строка 34 · prototype

```
bool FAvaOutlinerModifierProxy::Delete()
```

[Разбор связанной реализации](symbols-0843.md#sym-842700)

<a id="sym-842719"></a>

## FAvaOutlinerModifierProxy::GetProxiedItems

Plugins/VirtualProduction/Avalanche/Source/AvalancheModifiersEditor/Private/Outliner/AvaOutlinerModifierProxy.h, строка 38 · prototype

```
void FAvaOutlinerModifierProxy::GetProxiedItems(const TSharedRef<IAvaOutlinerItem> & InParent,TArray<FAvaOutlinerItemPtr> & OutChildren,bool bInRecursive)
```

[Разбор связанной реализации](symbols-0843.md#sym-842701)

Комментарий исходника

```
~ Begin FAvaOutlinerItemProxy
```

<a id="sym-842720"></a>

## FAvaOutlinerModifierProxy::BindDelegates

Plugins/VirtualProduction/Avalanche/Source/AvalancheModifiersEditor/Private/Outliner/AvaOutlinerModifierProxy.h, строка 42 · prototype

```
void FAvaOutlinerModifierProxy::BindDelegates()
```

[Разбор связанной реализации](symbols-0843.md#sym-842702)

<a id="sym-842721"></a>

## FAvaOutlinerModifierProxy::UnbindDelegates

Plugins/VirtualProduction/Avalanche/Source/AvalancheModifiersEditor/Private/Outliner/AvaOutlinerModifierProxy.h, строка 43 · prototype

```
void FAvaOutlinerModifierProxy::UnbindDelegates()
```

[Разбор связанной реализации](symbols-0843.md#sym-842703)

<a id="sym-842722"></a>

## FAvaOutlinerModifierProxy::OnModifierAdded

Plugins/VirtualProduction/Avalanche/Source/AvalancheModifiersEditor/Private/Outliner/AvaOutlinerModifierProxy.h, строка 45 · prototype

```
void FAvaOutlinerModifierProxy::OnModifierAdded(UActorModifierCoreBase * InItemChanged,EActorModifierCoreEnableReason InReason)
```

[Разбор связанной реализации](symbols-0843.md#sym-842704)

<a id="sym-842723"></a>

## FAvaOutlinerModifierProxy::OnModifierRemoved

Plugins/VirtualProduction/Avalanche/Source/AvalancheModifiersEditor/Private/Outliner/AvaOutlinerModifierProxy.h, строка 46 · prototype

```
void FAvaOutlinerModifierProxy::OnModifierRemoved(UActorModifierCoreBase * InItemChanged,EActorModifierCoreDisableReason InReason)
```

[Разбор связанной реализации](symbols-0843.md#sym-842705)

<a id="sym-842724"></a>

## FAvaOutlinerModifierProxy::OnModifierUpdated

Plugins/VirtualProduction/Avalanche/Source/AvalancheModifiersEditor/Private/Outliner/AvaOutlinerModifierProxy.h, строка 47 · prototype

```
void FAvaOutlinerModifierProxy::OnModifierUpdated(UActorModifierCoreBase * ItemChanged)
```

[Разбор связанной реализации](symbols-0843.md#sym-842706)

<a id="sym-842725"></a>

## FAvaOutliner::FAvaOutliner

Plugins/VirtualProduction/Avalanche/Source/AvalancheOutliner/Private/AvaOutliner.cpp, строка 50 · function

```
FAvaOutliner::FAvaOutliner(IAvaOutlinerProvider & InOutlinerProvider)
```

AST · строки 50–71

```
51 Инициализирует — : OutlinerProvider(InOutlinerProvider) , RootItem(MakeShared<FAvaOutlinerTreeRoot>(*this)) , SaveState(MakeShared<FAvaOutlinerSaveState>())
55 Если (GEngine)
57   Вызывает GEngine->OnLevelActorAdded().AddRaw(this, &FAvaOutliner::OnActorSpawned)
58   Вызывает GEngine->OnLevelActorDeleted().AddRaw(this, &FAvaOutliner::OnActorDestroyed)
59   Вызывает GEngine->OnLevelActorAttached().AddRaw(this, &FAvaOutliner::OnActorAttachmentChanged, true)
60   Вызывает GEngine->OnLevelActorDetached().AddRaw(this, &FAvaOutliner::OnActorAttachmentChanged, false)
63 Если (GEditor)
65   Вызывает GEditor->RegisterForUndo(this)
69 Вызывает FCoreUObjectDelegates::OnObjectsReplaced.AddRaw(this, &FAvaOutliner::OnObjectsReplaced)
70 Вызывает FEditorDelegates::OnEditorActorReplaced.AddRaw(this, &FAvaOutliner::OnActorReplaced)
```

<a id="sym-842726"></a>

## FAvaOutliner::~FAvaOutliner

Plugins/VirtualProduction/Avalanche/Source/AvalancheOutliner/Private/AvaOutliner.cpp, строка 73 · function

```
FAvaOutliner::~FAvaOutliner()
```

AST · строки 73–92

```
75 Если (GEngine)
77   Вызывает GEngine->OnLevelActorAdded().RemoveAll(this)
78   Вызывает GEngine->OnLevelActorDeleted().RemoveAll(this)
79   Вызывает GEngine->OnLevelActorAttached().RemoveAll(this)
80   Вызывает GEngine->OnLevelActorDetached().RemoveAll(this)
83 Если (GEditor)
85   Вызывает GEditor->UnregisterForUndo(this)
88 Вызывает FCoreUObjectDelegates::OnObjectsReplaced.RemoveAll(this)
89 Вызывает FEditorDelegates::OnEditorActorReplaced.RemoveAll(this)
91 Вызывает UnbindWorldDelegates()
```

<a id="sym-842727"></a>

## FAvaOutliner::GetOutlinerSubsystem

Plugins/VirtualProduction/Avalanche/Source/AvalancheOutliner/Private/AvaOutliner.cpp, строка 94 · function

```
UAvaOutlinerSubsystem * FAvaOutliner::GetOutlinerSubsystem() const
```

AST · строки 94–101

```
96 Если (UWorld* const World = GetWorld())
98   Возвращает World->GetSubsystem<UAvaOutlinerSubsystem>()
100 Возвращает nullptr
```

<a id="sym-842728"></a>

## FAvaOutliner::IsActorAllowedInOutliner

Plugins/VirtualProduction/Avalanche/Source/AvalancheOutliner/Private/AvaOutliner.cpp, строка 103 · function

```
bool FAvaOutliner::IsActorAllowedInOutliner(const AActor * InActor) const
```

AST · строки 103–153

```
105 Если (!InActor)
107   Возвращает false
110 Объявляет — const UWorld* const ActorWorld = InActor->GetWorld();
111 Если (!ActorWorld)
113   Возвращает false
116 Объявляет — const UWorld* const OutlinerWorld = GetWorld();
117 Если (!IsValid(OutlinerWorld))
119   Возвращает false
127 Если (!InActor->IsEditable() || !InActor->IsListedInSceneOutliner())
129   Возвращает false
133 Если (ActorWorld != OutlinerWorld)
135   Возвращает false
139 Перебор — for (ULevelStreaming* const LevelStreaming : OutlinerWorld->GetStreamingLevels())
141   Если (const TSoftObjectPtr<UWorld>& WorldAsset = LevelStreaming->GetWorldAsset())
143     Если (WorldAsset && WorldAsset->PersistentLevel && WorldAsset->PersistentLevel->Actors.Contains(InActor))
146       Возвращает !IsDefaultWorldActorToHide(WorldAsset.Get(), InActor)
152 Возвращает !IsDefaultWorldActorToHide(ActorWorld, InActor)
```

<a id="sym-842729"></a>

## FAvaOutliner::IsDefaultWorldActorToHide

Plugins/VirtualProduction/Avalanche/Source/AvalancheOutliner/Private/AvaOutliner.cpp, строка 155 · function

```
bool FAvaOutliner::IsDefaultWorldActorToHide(const UWorld * const InWorld,const AActor * const InActor) const
```

AST · строки 155–167

```
157 Если (!IsValid(InWorld) || !IsValid(InActor))
159   Возвращает false
163 Возвращает (InWorld->HasDefaultPhysicsVolume() && InActor == InWorld->GetDefaultPhysicsVolume()) || InActor == InWorld->GetDefaultBrush() || InActor == InWorld->GetWorldSettings() || InActor == InWorld->MyParticleEventManager
```

<a id="sym-842730"></a>

## FAvaOutliner::IsComponentAllowedInOutliner

Plugins/VirtualProduction/Avalanche/Source/AvalancheOutliner/Private/AvaOutliner.cpp, строка 169 · function

```
bool FAvaOutliner::IsComponentAllowedInOutliner(const USceneComponent * InComponent) const
```

AST · строки 169–185

```
171 Если (InComponent)
173   Объявляет — const bool bHideConstructionScriptComponents = GetDefault<UBlueprintEditorSettings>()->bHideConstructionScriptComponentsInDetailsView;
174   Объявляет — const USceneComponent* const AttachParent = InComponent->GetAttachParent();
176   Возвращает !InComponent->IsVisualizationComponent() && (InComponent->CreationMethod != EComponentCreationMethod::UserConstructionScript || !bHideConstructionScriptComponents) // NOTE: This prevents Native Comps (e.g. Static Mesh Actor's Comps) that are Attached to a BP Actor from appearing. // For now, allow this type of Scenario, although we can prevent Native Comps from Attaching in the First Place // && (AttachParent == nullptr || !AttachParent->IsCreatedByConstructionScript() || !InComponent->HasAnyFlags(RF_DefaultSubObject)) && (InComponent->CreationMethod != EComponentCreationMethod::Native || FComponentEditorUtils::GetPropertyForEditableNativeComponent(InComponent))
184 Возвращает false
```

<a id="sym-842731"></a>

## FAvaOutliner::CanProcessActorSpawn

Plugins/VirtualProduction/Avalanche/Source/AvalancheOutliner/Private/AvaOutliner.cpp, строка 187 · function

```
bool FAvaOutliner::CanProcessActorSpawn(AActor * InActor) const
```

AST · строки 187–191

```
189 Возвращает IsActorAllowedInOutliner(InActor) && OutlinerProvider.CanOutlinerProcessActorSpawn(InActor)
```

<a id="sym-842732"></a>

## FAvaOutliner::GetBaseCommandList

Plugins/VirtualProduction/Avalanche/Source/AvalancheOutliner/Private/AvaOutliner.cpp, строка 193 · function

```
TSharedPtr<FUICommandList> FAvaOutliner::GetBaseCommandList() const
```

Возвращает результат BaseCommandListWeak.Pin без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 193–196

```
195 Возвращает BaseCommandListWeak.Pin()
```

<a id="sym-842733"></a>

## FAvaOutliner::GetRegisteredItemProxyTypeNames

Plugins/VirtualProduction/Avalanche/Source/AvalancheOutliner/Private/AvaOutliner.cpp, строка 198 · function

```
TArray<FName> FAvaOutliner::GetRegisteredItemProxyTypeNames() const
```

AST · строки 198–218

```
200 Объявляет — TArray<FName> OutItemProxyTypeNames;
203 Объявляет — TSet<FName> NameSet;
204 Вызывает ItemProxyRegistry.GetRegisteredItemProxyTypeNames(NameSet)
207 Объявляет — TSet<FName> ModuleNameSet;
208 Вызывает IAvaOutlinerModule::Get().GetItemProxyRegistry().GetRegisteredItemProxyTypeNames(ModuleNameSet)
210 Вызывает NameSet.Append(ModuleNameSet)
212 Записывает в OutItemProxyTypeNames значение NameSet.Array()
215 Вызывает OutItemProxyTypeNames.Sort(FNameLexicalLess())
217 Возвращает OutItemProxyTypeNames
```

<a id="sym-842734"></a>

## FAvaOutliner::GetItemProxiesForItem

Plugins/VirtualProduction/Avalanche/Source/AvalancheOutliner/Private/AvaOutliner.cpp, строка 220 · function

```
void FAvaOutliner::GetItemProxiesForItem(const FAvaOutlinerItemPtr & InItem,TArray<TSharedPtr<FAvaOutlinerItemProxy>> & OutItemProxies)
```

AST · строки 220–240

```
223 Если (!InItem.IsValid() || InItem == RootItem)
225   Завершает вызов без значения
228 Вызывает InItem->GetItemProxies(OutItemProxies)
230 Вызывает IAvaOutlinerModule::Get().GetOnExtendItemProxiesForItem().Broadcast(*this, InItem, OutItemProxies)
233 Вызывает OutItemProxies.RemoveAll([](const TSharedPtr<FAvaOutlinerItemProxy>& InItemProxy) { return !InItemProxy.IsValid(); })
236 Вызывает OutItemProxies.Sort([](const TSharedPtr<FAvaOutlinerItemProxy>& InItemProxyA, const TSharedPtr<FAvaOutlinerItemProxy>& InItemProxyB) { return InItemProxyA->GetPriority() > InItemProxyB->GetPriority(); })
```

<a id="sym-842735"></a>

## FAvaOutliner::GetItemProxiesForItem::__anonc4f325ee0102

Plugins/VirtualProduction/Avalanche/Source/AvalancheOutliner/Private/AvaOutliner.cpp, строка 233 · function

```
FAvaOutliner::GetItemProxiesForItem::__anonc4f325ee0102(const TSharedPtr<FAvaOutlinerItemProxy>& InItemProxy)
```

Лямбда AST · строки 233–233

```
233 Захват лямбды — []
233 Возвращает !InItemProxy.IsValid()
```

<a id="sym-842736"></a>

## FAvaOutliner::GetItemProxiesForItem::__anonc4f325ee0202

Plugins/VirtualProduction/Avalanche/Source/AvalancheOutliner/Private/AvaOutliner.cpp, строка 237 · function

```
FAvaOutliner::GetItemProxiesForItem::__anonc4f325ee0202(const TSharedPtr<FAvaOutlinerItemProxy>& InItemProxyA, const TSharedPtr<FAvaOutlinerItemProxy>& InItemProxyB)
```

Лямбда AST · строки 237–239

```
236 Захват лямбды — []
238 Возвращает InItemProxyA->GetPriority() > InItemProxyB->GetPriority()
```

<a id="sym-842737"></a>

## FAvaOutliner::GetItemProxyFactory

Plugins/VirtualProduction/Avalanche/Source/AvalancheOutliner/Private/AvaOutliner.cpp, строка 242 · function

```
IAvaOutlinerItemProxyFactory * FAvaOutliner::GetItemProxyFactory(FName InItemProxyTypeName) const
```

AST · строки 242–251

```
245 Если (IAvaOutlinerItemProxyFactory* Factory = ItemProxyRegistry.GetItemProxyFactory(InItemProxyTypeName))
247   Возвращает Factory
250 Возвращает IAvaOutlinerModule::Get().GetItemProxyRegistry().GetItemProxyFactory(InItemProxyTypeName)
```

<a id="sym-842738"></a>

## FAvaOutliner::GetSaveState

Plugins/VirtualProduction/Avalanche/Source/AvalancheOutliner/Private/AvaOutliner.cpp, строка 253 · function

```
const TSharedRef<FAvaOutlinerSaveState> & FAvaOutliner::GetSaveState() const
```

Границы Ctags · строки 253–256

```
255 Возвращает SaveState
```

<a id="sym-842739"></a>

## FAvaOutliner::IsOutlinerLocked

Plugins/VirtualProduction/Avalanche/Source/AvalancheOutliner/Private/AvaOutliner.cpp, строка 258 · function

```
bool FAvaOutliner::IsOutlinerLocked() const
```

Возвращает результат OutlinerProvider.ShouldLockOutliner без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 258–261

```
260 Возвращает OutlinerProvider.ShouldLockOutliner()
```

<a id="sym-842740"></a>

## FAvaOutliner::HandleUndoRedoTransaction

Plugins/VirtualProduction/Avalanche/Source/AvalancheOutliner/Private/AvaOutliner.cpp, строка 263 · function

```
void FAvaOutliner::HandleUndoRedoTransaction(const FTransaction * Transaction,bool bIsUndo)
```

Передаёт управление RequestRefresh без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 263–266

```
265 Вызывает RequestRefresh()
```

<a id="sym-842741"></a>

## FAvaOutliner::SetBaseCommandList

Plugins/VirtualProduction/Avalanche/Source/AvalancheOutliner/Private/AvaOutliner.cpp, строка 268 · function

```
void FAvaOutliner::SetBaseCommandList(const TSharedPtr<FUICommandList> & InBaseCommandList)
```

Выполняет присваивание BaseCommandListWeak из InBaseCommandList. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 268–271

```
270 Записывает в BaseCommandListWeak значение InBaseCommandList
```

<a id="sym-842742"></a>

## FAvaOutliner::Serialize

Plugins/VirtualProduction/Avalanche/Source/AvalancheOutliner/Private/AvaOutliner.cpp, строка 273 · function

```
void FAvaOutliner::Serialize(FArchive & Ar)
```

AST · строки 273–289

```
275 Вызывает Ar.UsingCustomVersion(FAvaOutlinerVersion::GUID)
277 Объявляет — FCustomVersionContainer CustomVersionContainer = Ar.GetCustomVersions();
278 Вызывает CustomVersionContainer.Serialize(Ar)
279 Вызывает Ar.SetCustomVersions(CustomVersionContainer)
281 Вызывает SaveState->Serialize(*this, Ar)
283 Если (Ar.IsLoading())
285   Вызывает Refresh()
286   Записывает в bOutlinerDirty значение false
287   Вызывает OnOutlinerLoaded.Broadcast()
```

<a id="sym-842743"></a>

## FAvaOutliner::RegisterOutlinerView

Plugins/VirtualProduction/Avalanche/Source/AvalancheOutliner/Private/AvaOutliner.cpp, строка 291 · function

```
TSharedPtr<IAvaOutlinerView> FAvaOutliner::RegisterOutlinerView(int32 InOutlinerViewId)
```

AST · строки 291–305

```
293 Объявляет — const bool bShouldCreateWidget = OutlinerProvider.ShouldCreateWidget();
295 Объявляет — TSharedPtr<FAvaOutlinerView> OutlinerView = FAvaOutlinerView::CreateInstance(InOutlinerViewId , SharedThis(this) , bShouldCreateWidget);
299 Объявляет — TSharedPtr<FUICommandList> BaseCommandList = GetBaseCommandList();
300 Вызывает OutlinerView->BindCommands(BaseCommandList)
302 Вызывает OutlinerViews.Add(InOutlinerViewId, OutlinerView)
304 Возвращает OutlinerView
```

<a id="sym-842744"></a>

## FAvaOutliner::GetOutlinerView

Plugins/VirtualProduction/Avalanche/Source/AvalancheOutliner/Private/AvaOutliner.cpp, строка 307 · function

```
TSharedPtr<IAvaOutlinerView> FAvaOutliner::GetOutlinerView(int32 InOutlinerViewId) const
```

AST · строки 307–314

```
309 Если (const TSharedPtr<FAvaOutlinerView>* const FoundOutlinerView = OutlinerViews.Find(InOutlinerViewId))
311   Возвращает *FoundOutlinerView
313 Возвращает nullptr
```

<a id="sym-842745"></a>

## FAvaOutliner::RegisterItem

Plugins/VirtualProduction/Avalanche/Source/AvalancheOutliner/Private/AvaOutliner.cpp, строка 316 · function

```
void FAvaOutliner::RegisterItem(const FAvaOutlinerItemPtr & InItem)
```

AST · строки 316–332

```
318 Если (InItem.IsValid())
320   Объявляет — const FAvaOutlinerItemId ItemId = InItem->GetItemId();
321   Объявляет — const FAvaOutlinerItemPtr ExistingItem = FindItem(ItemId);
325   Если (!ExistingItem.IsValid() || ExistingItem != InItem)
327     Вызывает InItem->OnItemRegistered()
328     Вызывает AddItem(InItem)
329     Вызывает RequestRefresh()
```

<a id="sym-842746"></a>

## FAvaOutliner::UnregisterItem

Plugins/VirtualProduction/Avalanche/Source/AvalancheOutliner/Private/AvaOutliner.cpp, строка 334 · function

```
void FAvaOutliner::UnregisterItem(const FAvaOutlinerItemId & InItemId)
```

AST · строки 334–342

```
336 Если (const FAvaOutlinerItemPtr FoundItem = FindItem(InItemId))
338   Вызывает FoundItem->OnItemUnregistered()
339   Вызывает RemoveItem(InItemId)
340   Вызывает RequestRefresh()
```

<a id="sym-842747"></a>

## FAvaOutliner::RequestRefresh

Plugins/VirtualProduction/Avalanche/Source/AvalancheOutliner/Private/AvaOutliner.cpp, строка 344 · function

```
void FAvaOutliner::RequestRefresh()
```

Выполняет присваивание bRefreshRequested из true. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 344–347

```
346 Записывает в bRefreshRequested значение true
```

<a id="sym-842748"></a>

## FAvaOutliner::Refresh

Plugins/VirtualProduction/Avalanche/Source/AvalancheOutliner/Private/AvaOutliner.cpp, строка 349 · function

```
void FAvaOutliner::Refresh()
```

AST · строки 349–478

```
351 Объявляет — TGuardValue RefreshGuard(bRefreshing, true);
352 Записывает в bRefreshRequested значение false
357 Объявляет — TUniquePtr<FScopedTransaction> Transaction;
359 Если (!GIsTransacting)
361   Объявляет — const bool bShouldTransact = PendingActions.ContainsByPredicate( [](const TSharedPtr<IAvaOutlinerAction>& InAction) { return InAction.IsValid() && InAction->ShouldTransact(); });
367   Если (bShouldTransact)
369     Записывает в Transaction значение MakeUnique<FScopedTransaction>(LOCTEXT("OutlinerItemAction", "Outliner Item Action"))
374 Перебор — for (const TSharedPtr<IAvaOutlinerAction>& Action : PendingActions)
376   Если (Action.IsValid())
378     Вызывает Action->Execute(*this)
382 Вызывает PendingActions.Empty()
388 Вызывает SaveState->SaveSceneTree(*this, /*bInResetTree*/false)
390 Вызывает SceneOutlinerParentMap.Reset()
391 Если (UWorld* const World = GetWorld())
394   Вызывает BindWorldDelegates(World)
396   Объявляет — auto AddActorToParentMap = [this](UWorld* const InWorld, AActor* const InActor) { if (!IsValid(InWorld) || !IsValid(InActor)) { return; } ULevelInstanceSubsystem* const LevelInstanceSubsystem = InWorld->GetSubsystem<ULevelInstanceSubsystem>(); ULevel* const Level = InActor->GetLevel(); // Ensure that the Actor's Level is registered as an Item
				FindOrAdd<FAvaOutlinerLevel>(Level);

				AActor* Parent = InActor->GetSceneOutlinerParent();

				// Try to find the Level Instance Actor to use as Parent for actors that aren't attached to anything // and belong to sub-levels if (!Parent && Level != InWorld->PersistentLevel) { if (const ILevelInstanceInterface* LevelInstance = LevelInstanceSubsystem->GetOwningLevelInstance(Level)) { if (const ULevelInstanceComponent* LevelInstanceComponent = LevelInstance->GetLevelInstanceComponent()) { Parent = LevelInstanceComponent->GetOwner(); } } } SceneOutlinerParentMap.FindOrAdd(Parent).AddUnique(InActor); FindOrAdd<FAvaOutlinerActor>(InActor); };
431   Перебор — for (AActor* const Actor : TActorRange<AActor>(World))
433     Вызывает AddActorToParentMap(World, Actor)
437   Перебор — for (ULevelStreaming* const LevelStreaming : World->GetStreamingLevels())
439     Если (const TSoftObjectPtr<UWorld>& WorldAsset = LevelStreaming->GetWorldAsset())
441       Если (WorldAsset && WorldAsset->PersistentLevel)
443         Перебор — for (AActor* const Actor : WorldAsset->PersistentLevel->Actors)
445           Вызывает AddActorToParentMap(WorldAsset.Get(), Actor)
453 Вызывает ForEachItem([](const FAvaOutlinerItemPtr& InItem) { InItem->RefreshChildren(); })
458 Вызывает RootItem->RefreshChildren()
460 Вызывает ForEachOutlinerView([](const TSharedPtr<FAvaOutlinerView>& InOutlinerView) { InOutlinerView->Refresh(); })
466 Вызывает SaveState->SaveSceneTree(*this, /*bInResetTree*/true)
468 Если (UAvaOutlinerSubsystem* const OutlinerSubsystem = GetOutlinerSubsystem())
470   Объявляет — const TArray<FActorHierarchyChange> ActorHierarchyChanges = MoveTemp(QueuedActorHierarchyChanges);
471   Вызывает QueuedActorHierarchyChanges.Empty()
473   Перебор — for (const FActorHierarchyChange& Change : ActorHierarchyChanges)
475     Вызывает OutlinerSubsystem->BroadcastActorHierarchyChanged(Change.ActorWeak.Get(), Change.ParentWeak.Get(), Change.ChangeType)
```

<a id="sym-842749"></a>

## FAvaOutliner::Refresh::__anonc4f325ee0302

Plugins/VirtualProduction/Avalanche/Source/AvalancheOutliner/Private/AvaOutliner.cpp, строка 363 · function

```
FAvaOutliner::Refresh::__anonc4f325ee0302(const TSharedPtr<IAvaOutlinerAction>& InAction)
```

Лямбда AST · строки 363–365

```
362 Захват лямбды — []
364 Возвращает InAction.IsValid() && InAction->ShouldTransact()
```

<a id="sym-842750"></a>

## FAvaOutliner::Refresh::__anonc4f325ee0402

Plugins/VirtualProduction/Avalanche/Source/AvalancheOutliner/Private/AvaOutliner.cpp, строка 397 · function

```
FAvaOutliner::Refresh::__anonc4f325ee0402(UWorld* const InWorld, AActor* const InActor)
```

Лямбда AST · строки 397–427

```
396 Захват лямбды — [this]
398 Если (!IsValid(InWorld) || !IsValid(InActor))
400   Завершает вызов без значения
403 Объявляет — ULevelInstanceSubsystem* const LevelInstanceSubsystem = InWorld->GetSubsystem<ULevelInstanceSubsystem>();
405 Объявляет — ULevel* const Level = InActor->GetLevel();
408 Вызывает FindOrAdd<FAvaOutlinerLevel>(Level)
410 Объявляет — AActor* Parent = InActor->GetSceneOutlinerParent();
414 Если (!Parent && Level != InWorld->PersistentLevel)
416   Если (const ILevelInstanceInterface* LevelInstance = LevelInstanceSubsystem->GetOwningLevelInstance(Level))
418     Если (const ULevelInstanceComponent* LevelInstanceComponent = LevelInstance->GetLevelInstanceComponent())
420       Записывает в Parent значение LevelInstanceComponent->GetOwner()
425 Вызывает SceneOutlinerParentMap.FindOrAdd(Parent).AddUnique(InActor)
426 Вызывает FindOrAdd<FAvaOutlinerActor>(InActor)
```

<a id="sym-842751"></a>

## FAvaOutliner::Refresh::__anonc4f325ee0502

Plugins/VirtualProduction/Avalanche/Source/AvalancheOutliner/Private/AvaOutliner.cpp, строка 454 · function

```
FAvaOutliner::Refresh::__anonc4f325ee0502(const FAvaOutlinerItemPtr& InItem)
```

Лямбда AST · строки 454–456

```
453 Захват лямбды — []
455 Вызывает InItem->RefreshChildren()
```

<a id="sym-842752"></a>

## FAvaOutliner::Refresh::__anonc4f325ee0602

Plugins/VirtualProduction/Avalanche/Source/AvalancheOutliner/Private/AvaOutliner.cpp, строка 461 · function

```
FAvaOutliner::Refresh::__anonc4f325ee0602(const TSharedPtr<FAvaOutlinerView>& InOutlinerView)
```

Лямбда AST · строки 461–463

```
460 Захват лямбды — []
462 Вызывает InOutlinerView->Refresh()
```

<a id="sym-842753"></a>

## FAvaOutliner::GetTreeRoot

Plugins/VirtualProduction/Avalanche/Source/AvalancheOutliner/Private/AvaOutliner.cpp, строка 480 · function

```
TSharedRef<FAvaOutlinerItem> FAvaOutliner::GetTreeRoot() const
```

AST · строки 480–483

```
482 Возвращает RootItem
```

<a id="sym-842754"></a>

## FAvaOutliner::FindItem

Plugins/VirtualProduction/Avalanche/Source/AvalancheOutliner/Private/AvaOutliner.cpp, строка 485 · function

```
FAvaOutlinerItemPtr FAvaOutliner::FindItem(const FAvaOutlinerItemId & InItemId) const
```

AST · строки 485–501

```
487 Если (bIteratingItemMap)
489   Если (const FAvaOutlinerItemPtr* const FoundItem = ItemsPendingAdd.Find(InItemId))
491     Возвращает *FoundItem
495 Если (const FAvaOutlinerItemPtr* const FoundItem = ItemMap.Find(InItemId))
497   Возвращает *FoundItem
500 Возвращает nullptr
```

<a id="sym-842755"></a>

## FAvaOutliner::SetIgnoreNotify

Plugins/VirtualProduction/Avalanche/Source/AvalancheOutliner/Private/AvaOutliner.cpp, строка 503 · function

```
void FAvaOutliner::SetIgnoreNotify(EAvaOutlinerIgnoreNotifyFlags InFlag,bool bIgnore)
```

AST · строки 503–513

```
505 Если (bIgnore)
507   Вызывает EnumAddFlags(IgnoreNotifyFlags, InFlag)
509 Иначе
511   Вызывает EnumRemoveFlags(IgnoreNotifyFlags, InFlag)
```

<a id="sym-842756"></a>

## FAvaOutliner::OnActorsCopied

Plugins/VirtualProduction/Avalanche/Source/AvalancheOutliner/Private/AvaOutliner.cpp, строка 515 · function

```
void FAvaOutliner::OnActorsCopied(FString & InOutCopiedData,TConstArrayView<AActor * > InCopiedActors)
```

AST · строки 515–519

```
517 Объявляет — FAvaOutlinerExporter Exporter(SharedThis(this));
518 Вызывает Exporter.ExportText(InOutCopiedData, InCopiedActors)
```

<a id="sym-842757"></a>

## FAvaOutliner::OnActorsPasted

Plugins/VirtualProduction/Avalanche/Source/AvalancheOutliner/Private/AvaOutliner.cpp, строка 521 · function

```
void FAvaOutliner::OnActorsPasted(FStringView InPastedData,const TMap<FName,AActor * > & InPastedActors)
```

AST · строки 521–525

```
523 Объявляет — FAvaOutlinerImporter Importer(SharedThis(this));
524 Вызывает Importer.ImportText(InPastedData, InPastedActors)
```

<a id="sym-842758"></a>

## FAvaOutliner::OnActorsDuplicated

Plugins/VirtualProduction/Avalanche/Source/AvalancheOutliner/Private/AvaOutliner.cpp, строка 527 · function

```
void FAvaOutliner::OnActorsDuplicated(const TMap<AActor *,AActor * > & InDuplicateActorMap,FAvaOutlinerItemPtr InRelativeItem,TOptional<EItemDropZone> InRelativeDropZone)
```

AST · строки 527–653

```
531 Если (InDuplicateActorMap.IsEmpty())
533   Завершает вызов без значения
537 Если (EnumHasAnyFlags(IgnoreNotifyFlags, EAvaOutlinerIgnoreNotifyFlags::Duplication))
539   Завершает вызов без значения
543 Объявляет — TMap<AActor*, FAvaOutlinerItemPtr> DuplicateItemMap;
546 Если (!InRelativeItem.IsValid())
548   Вызывает DuplicateItemMap.Reserve(InDuplicateActorMap.Num())
549   Перебор — for (const TPair<AActor*, AActor*>& Pair : InDuplicateActorMap)
551     Объявляет — AActor* const TemplateActor = Pair.Value;
552     Если (IsValid(TemplateActor))
554       Если (FAvaOutlinerItemPtr FoundTemplateItem = FindItem(TemplateActor))
556         Вызывает DuplicateItemMap.Emplace(Pair.Key, FoundTemplateItem)
557         Если (!InRelativeItem.IsValid() || UE::AvaOutliner::CompareOutlinerItemOrder(FoundTemplateItem, InRelativeItem))
559           Записывает в InRelativeItem значение FoundTemplateItem
566 Объявляет — const EItemDropZone RelativeDropZone = InRelativeDropZone.Get(EItemDropZone::BelowItem);
569 Объявляет — bool bShouldDetachActors = false;
570 Если (InRelativeItem.IsValid())
572   Объявляет — const bool bRelativeItemIsRoot = InRelativeItem == RootItem;
573   Объявляет — const bool bRelativeItemIsChildOfRoot = InRelativeItem->GetParent() == RootItem;
575   Записывает в bShouldDetachActors значение bRelativeItemIsRoot || (bRelativeItemIsChildOfRoot && RelativeDropZone != EItemDropZone::OntoItem)
578 Объявляет — TArray<AActor*> DuplicateActors;
579 Вызывает InDuplicateActorMap.GetKeys(DuplicateActors)
582 Вызывает DuplicateActors.Sort([&InDuplicateActorMap, this](const AActor& A, const AActor& B) { AActor* const * const TemplateActorA = InDuplicateActorMap.Find(&A); AActor* const * const TemplateActorB = InDuplicateActorMap.Find(&B); const FAvaOutlinerItemPtr TemplateItemA = FindItem(*TemplateActorA); const FAvaOutlinerItemPtr TemplateItemB = FindItem(*TemplateActorB); return UE::AvaOutliner::CompareOutlinerItemOrder(TemplateItemA, TemplateItemB); })
593 Объявляет — TArray<TSharedPtr<IAvaOutlinerAction>> ItemActions;
594 Вызывает ItemActions.Reserve(DuplicateActors.Num())
596 Объявляет — FAvaOutlinerAddItemParams Params;
597 Записывает в Params.RelativeDropZone значение RelativeDropZone
598 Записывает в Params.Flags значение EAvaOutlinerAddItemFlags::AddChildren
601 Перебор — for (AActor* const DuplicateActor : DuplicateActors)
603   Вызывает Params.RelativeItem.Reset()
606   Объявляет — const AActor* const ParentActor = DuplicateActor->GetAttachParentActor();
608   Объявляет — const bool bIsParentDuplicated = InDuplicateActorMap.Contains(ParentActor);
609   Если (!bIsParentDuplicated && bShouldDetachActors)
611     Вызывает DuplicateActor->DetachFromActor(FDetachmentTransformRules::KeepWorldTransform)
614   Объявляет — FAvaOutlinerItemPtr Item = FindOrAdd<FAvaOutlinerActor>(DuplicateActor);
615   Записывает в Params.Items значение { Item }
617   Если (FAvaOutlinerItemPtr* const FoundTemplateItem = DuplicateItemMap.Find(DuplicateActor))
619     Объявляет — FAvaOutlinerItemPtr TemplateItem = *FoundTemplateItem;
621     Если (!bIsParentDuplicated)
623       Записывает в Params.RelativeItem значение TemplateItem
627     Объявляет — EAvaOutlinerItemFlags TemplateItemFlags = TemplateItem->GetFlags();
628     Вызывает EnumRemoveFlags(TemplateItemFlags, EAvaOutlinerItemFlags::PendingRemoval | EAvaOutlinerItemFlags::IgnorePendingKill)
630     Вызывает Item->SetFlags(TemplateItemFlags)
633     Вызывает ForEachOutlinerView([TemplateItem, Item](const TSharedPtr<FAvaOutlinerView>& InOutlinerView) { InOutlinerView->SetViewItemFlags(Item, InOutlinerView->GetViewItemFlags(TemplateItem)); })
640   Если (!Params.RelativeItem.IsValid() && !bIsParentDuplicated)
642     Записывает в Params.RelativeItem значение InRelativeItem
645   Объявляет — TSharedRef<FAvaOutlinerAddItem> AddItemAction = NewItemAction<FAvaOutlinerAddItem>(Params);
646   Вызывает ItemActions.Add(AddItemAction)
649   Обновляет Params.SelectionFlags операцией |= с EAvaOutlinerItemSelectionFlags::AppendToCurrentSelection
652 Вызывает EnqueueItemActions(MoveTemp(ItemActions))
```

<a id="sym-842759"></a>

## FAvaOutliner::OnActorsDuplicated::__anonc4f325ee0702

Plugins/VirtualProduction/Avalanche/Source/AvalancheOutliner/Private/AvaOutliner.cpp, строка 583 · function

```
FAvaOutliner::OnActorsDuplicated::__anonc4f325ee0702(const AActor& A, const AActor& B)
```

Лямбда AST · строки 583–591

```
582 Захват лямбды — [&InDuplicateActorMap, this]
584 Объявляет — AActor* const * const TemplateActorA = InDuplicateActorMap.Find(&A);
585 Объявляет — AActor* const * const TemplateActorB = InDuplicateActorMap.Find(&B);
587 Объявляет — const FAvaOutlinerItemPtr TemplateItemA = FindItem(*TemplateActorA);
588 Объявляет — const FAvaOutlinerItemPtr TemplateItemB = FindItem(*TemplateActorB);
590 Возвращает UE::AvaOutliner::CompareOutlinerItemOrder(TemplateItemA, TemplateItemB)
```

<a id="sym-842760"></a>

## FAvaOutliner::OnActorsDuplicated::__anonc4f325ee0802

Plugins/VirtualProduction/Avalanche/Source/AvalancheOutliner/Private/AvaOutliner.cpp, строка 634 · function

```
FAvaOutliner::OnActorsDuplicated::__anonc4f325ee0802(const TSharedPtr<FAvaOutlinerView>& InOutlinerView)
```

Лямбда AST · строки 634–636

```
633 Захват лямбды — [TemplateItem, Item]
635 Вызывает InOutlinerView->SetViewItemFlags(Item, InOutlinerView->GetViewItemFlags(TemplateItem))
```

<a id="sym-842761"></a>

## FAvaOutliner::GroupSelection

Plugins/VirtualProduction/Avalanche/Source/AvalancheOutliner/Private/AvaOutliner.cpp, строка 655 · function

```
void FAvaOutliner::GroupSelection(AActor * InGroupingActor,const TOptional<FAttachmentTransformRules> & InTransformRules)
```

AST · строки 655–719

```
657 Если (!InGroupingActor)
659   Завершает вызов без значения
662 Объявляет — FAvaOutlinerItemPtr GroupingItem = FindItem(InGroupingActor);
663 Объявляет — bool bIsGroupingItemNew = false;
664 Если (!GroupingItem.IsValid())
666   Записывает в GroupingItem значение FindOrAdd<FAvaOutlinerActor>(InGroupingActor)
667   Записывает в bIsGroupingItemNew значение true
669 Вызывает GroupingItem->SetFlags(EAvaOutlinerItemFlags::Expanded)
671 Объявляет — TArray<FAvaOutlinerItemPtr> SelectedItems = GetSelectedItems();
672 Вызывает NormalizeItems(SelectedItems)
675 Если (bIsGroupingItemNew)
677   Объявляет — FAvaOutlinerAddItemParams AddGroupingItemParams;
678   Записывает в AddGroupingItemParams.Items значение { GroupingItem }
679   Записывает в AddGroupingItemParams.Flags значение EAvaOutlinerAddItemFlags::AddChildren
681   Записывает в AddGroupingItemParams.AttachmentTransformRules значение InTransformRules
683   Если (const FAvaOutlinerItemPtr LowestCommonAncestor = FindLowestCommonAncestor(SelectedItems))
686     Объявляет — TArray<FAvaOutlinerItemPtr> Descendants = LowestCommonAncestor->FindPath(SelectedItems);
687     Если (Descendants.Num() > 0)
689       Записывает в AddGroupingItemParams.RelativeItem значение Descendants[0]
690       Записывает в AddGroupingItemParams.RelativeDropZone значение EItemDropZone::BelowItem
692     Иначе
694       Записывает в AddGroupingItemParams.RelativeItem значение LowestCommonAncestor
695       Записывает в AddGroupingItemParams.RelativeDropZone значение EItemDropZone::OntoItem
699   Вызывает EnqueueItemAction<FAvaOutlinerAddItem>(AddGroupingItemParams)
703 Если (SelectedItems.IsEmpty())
705   Завершает вызов без значения
708 Вызывает SortItems(SelectedItems)
710 Объявляет — FAvaOutlinerAddItemParams AddChildItemParams;
711 Записывает в AddChildItemParams.RelativeItem значение GroupingItem
712 Записывает в AddChildItemParams.RelativeDropZone значение EItemDropZone::OntoItem
713 Записывает в AddChildItemParams.SelectionFlags значение EAvaOutlinerItemSelectionFlags::AppendToCurrentSelection | EAvaOutlinerItemSelectionFlags::ScrollIntoView
715 Записывает в AddChildItemParams.AttachmentTransformRules значение InTransformRules
716 Записывает в AddChildItemParams.Items значение SelectedItems
718 Вызывает EnqueueItemAction<FAvaOutlinerAddItem>(AddChildItemParams)
```

<a id="sym-842762"></a>

## FAvaOutliner::PostUndo

Plugins/VirtualProduction/Avalanche/Source/AvalancheOutliner/Private/AvaOutliner.cpp, строка 721 · function

```
void FAvaOutliner::PostUndo(bool bSuccess)
```

AST · строки 721–729

```
723 Если (bSuccess)
725   Объявляет — const int32 QueueIndex = GEditor->Trans->GetQueueLength() - GEditor->Trans->GetUndoCount();
726   Объявляет — const FTransaction* Transaction = GEditor->Trans->GetTransaction(QueueIndex);
727   Вызывает HandleUndoRedoTransaction(Transaction, true)
```

<a id="sym-842763"></a>

## FAvaOutliner::PostRedo

Plugins/VirtualProduction/Avalanche/Source/AvalancheOutliner/Private/AvaOutliner.cpp, строка 731 · function

```
void FAvaOutliner::PostRedo(bool bSuccess)
```

AST · строки 731–739

```
733 Если (bSuccess)
735   Объявляет — const int32 QueueIndex = GEditor->Trans->GetQueueLength() - GEditor->Trans->GetUndoCount();
736   Объявляет — const FTransaction* Transaction = GEditor->Trans->GetTransaction(QueueIndex);
737   Вызывает HandleUndoRedoTransaction(Transaction, false)
```

<a id="sym-842764"></a>

## FAvaOutliner::GetStatId

Plugins/VirtualProduction/Avalanche/Source/AvalancheOutliner/Private/AvaOutliner.cpp, строка 741 · function

```
TStatId FAvaOutliner::GetStatId() const
```

Передаёт управление RETURN_QUICK_DECLARE_CYCLE_STAT с аргументами FAvaOutliner, STATGROUP_Tickables. Сам вызов записан как отдельная инструкция.

AST · строки 741–744

```
743 Вызывает RETURN_QUICK_DECLARE_CYCLE_STAT(FAvaOutliner, STATGROUP_Tickables)
```

<a id="sym-842765"></a>

## FAvaOutliner::Tick

Plugins/VirtualProduction/Avalanche/Source/AvalancheOutliner/Private/AvaOutliner.cpp, строка 746 · function

```
void FAvaOutliner::Tick(float InDeltaTime)
```

AST · строки 746–796

```
748 Если (NeedsRefresh())
750   Вызывает Refresh()
753 Если (bOutlinerDirty)
755   Записывает в bOutlinerDirty значение false
759 Если (ObjectsLastSelected.IsValid())
761   Объявляет — TArray<FAvaOutlinerItemPtr> ItemsToSelect;
763   Если (ObjectsLastSelected->Num() > 0)
765     Вызывает ItemsToSelect.Reserve(ObjectsLastSelected->Num())
766     Перебор — for (TWeakObjectPtr<UObject> Object : *ObjectsLastSelected)
768       Если (Object.IsValid())
770         Если (FAvaOutlinerItemPtr Item = FindItem(FAvaOutlinerItemId(Object.Get())))
774           Если (const FAvaOutlinerSharedObject* const SharedObjectItem = Item->CastTo<FAvaOutlinerSharedObject>())
776             Вызывает ItemsToSelect.Append(SharedObjectItem->GetObjectReferences())
778           Иначе
780             Вызывает ItemsToSelect.Add(Item)
788   Вызывает SelectItems(ItemsToSelect, EAvaOutlinerItemSelectionFlags::ScrollIntoView)
789   Вызывает ObjectsLastSelected.Reset()
792 Вызывает ForEachOutlinerView([InDeltaTime](const TSharedPtr<FAvaOutlinerView>& InOutlinerView) { InOutlinerView->Tick(InDeltaTime); })
```

<a id="sym-842766"></a>

## FAvaOutliner::Tick::__anonc4f325ee0902

Plugins/VirtualProduction/Avalanche/Source/AvalancheOutliner/Private/AvaOutliner.cpp, строка 793 · function

```
FAvaOutliner::Tick::__anonc4f325ee0902(const TSharedPtr<FAvaOutlinerView>& InOutlinerView)
```

Лямбда AST · строки 793–795

```
792 Захват лямбды — [InDeltaTime]
794 Вызывает InOutlinerView->Tick(InDeltaTime)
```

<a id="sym-842767"></a>

## FAvaOutliner::DuplicateItems

Plugins/VirtualProduction/Avalanche/Source/AvalancheOutliner/Private/AvaOutliner.cpp, строка 798 · function

```
void FAvaOutliner::DuplicateItems(TArray<FAvaOutlinerItemPtr> InItems,FAvaOutlinerItemPtr InRelativeItem,TOptional<EItemDropZone> InRelativeDropZone)
```

AST · строки 798–824

```
802 Вызывает SortItems(InItems)
804 Объявляет — TArray<AActor*> TemplateActors;
805 Перебор — for (const FAvaOutlinerItemPtr& Item : InItems)
807   Если (!Item.IsValid())
809     Переходит к следующей итерации — continue;
812   Если (const FAvaOutlinerActor* const ActorItem = Item->CastTo<FAvaOutlinerActor>())
814     Вызывает TemplateActors.Add(ActorItem->GetActor())
818 Если (TemplateActors.IsEmpty())
820   Завершает вызов без значения
823 Вызывает OutlinerProvider.OutlinerDuplicateActors(TemplateActors)
```

<a id="sym-842768"></a>

## FAvaOutliner::DeleteItems

Plugins/VirtualProduction/Avalanche/Source/AvalancheOutliner/Private/AvaOutliner.cpp, строка 826 · function

```
void FAvaOutliner::DeleteItems(TArray<FAvaOutlinerItemPtr> InItems)
```

AST · строки 826–873

```
828 Вызывает SortItems(InItems)
830 Объявляет — TArray<AActor*> DeleteActors;
831 Вызывает DeleteActors.Reserve(InItems.Num())
833 Цикл — for (TArray<FAvaOutlinerItemPtr>::TIterator It(InItems); It; ++It)
835   Объявляет — FAvaOutlinerItemPtr Item = *It;
837   Если (!Item.IsValid() || !Item->CanDelete())
839     Вызывает It.RemoveCurrent()
842   Если (const FAvaOutlinerActor* const ActorItem = Item->CastTo<FAvaOutlinerActor>())
844     Вызывает DeleteActors.Add(ActorItem->GetActor())
848 Если (InItems.IsEmpty())
850   Завершает вызов без значения
853 Объявляет — FScopedTransaction DeleteTransaction(LOCTEXT("OutlinerItemDeleteAction", "Outliner Delete Item(s)"), !GIsTransacting);
855 Если (!DeleteActors.IsEmpty())
857   Вызывает OutlinerProvider.OutlinerDeleteActors(DeleteActors)
860 Объявляет — bool bRequestRefresh = false;
861 Перебор — for (FAvaOutlinerItemPtr& Item : InItems)
863   Если (Item && Item->Delete())
865     Записывает в bRequestRefresh значение true
869 Если (bRequestRefresh)
871   Вызывает RequestRefresh()
```

<a id="sym-842769"></a>

## FAvaOutliner::UnregisterOutlinerView

Plugins/VirtualProduction/Avalanche/Source/AvalancheOutliner/Private/AvaOutliner.cpp, строка 875 · function

```
void FAvaOutliner::UnregisterOutlinerView(int32 InOutlinerViewId)
```

Передаёт управление OutlinerViews.Remove с аргументами InOutlinerViewId. Сам вызов записан как отдельная инструкция.

AST · строки 875–878

```
877 Вызывает OutlinerViews.Remove(InOutlinerViewId)
```

<a id="sym-842770"></a>

## FAvaOutliner::UpdateRecentOutlinerViews

Plugins/VirtualProduction/Avalanche/Source/AvalancheOutliner/Private/AvaOutliner.cpp, строка 880 · function

```
void FAvaOutliner::UpdateRecentOutlinerViews(int32 InOutlinerViewId)
```

AST · строки 880–884

```
882 Вызывает RecentOutlinerViews.Remove(InOutlinerViewId)
883 Вызывает RecentOutlinerViews.Add(InOutlinerViewId)
```

<a id="sym-842771"></a>

## FAvaOutliner::GetMostRecentOutlinerView

Plugins/VirtualProduction/Avalanche/Source/AvalancheOutliner/Private/AvaOutliner.cpp, строка 886 · function

```
TSharedPtr<FAvaOutlinerView> FAvaOutliner::GetMostRecentOutlinerView() const
```

AST · строки 886–897

```
888 Цикл — for (int32 Index = RecentOutlinerViews.Num() - 1; Index >= 0; --Index)
890   Объявляет — TSharedPtr<IAvaOutlinerView> OutlinerView = GetOutlinerView(RecentOutlinerViews[Index]);
891   Если (OutlinerView.IsValid())
893     Возвращает StaticCastSharedPtr<FAvaOutlinerView>(OutlinerView)
896 Возвращает nullptr
```

<a id="sym-842772"></a>

## FAvaOutliner::ForEachOutlinerView

Plugins/VirtualProduction/Avalanche/Source/AvalancheOutliner/Private/AvaOutliner.cpp, строка 899 · function

```
void FAvaOutliner::ForEachOutlinerView(const TFunction<void (const TSharedPtr<FAvaOutlinerView> & InOutlinerView)> & InPredicate) const
```

AST · строки 899–914

```
901 Объявляет — FAvaOutliner* const MutableThis = const_cast<FAvaOutliner*>(this);
902 Цикл — for (TMap<int32, TSharedPtr<FAvaOutlinerView>>::TIterator Iter(MutableThis->OutlinerViews); Iter; ++Iter)
904   Объявляет — const TSharedPtr<FAvaOutlinerView>& OutlinerView = Iter.Value();
905   Если (OutlinerView.IsValid())
907     Вызывает InPredicate(OutlinerView)
909   Иначе
911     Вызывает Iter.RemoveCurrent()
```

<a id="sym-842773"></a>

## FAvaOutliner::EnqueueItemActions

Plugins/VirtualProduction/Avalanche/Source/AvalancheOutliner/Private/AvaOutliner.cpp, строка 916 · function

```
void FAvaOutliner::EnqueueItemActions(TArray<TSharedPtr<IAvaOutlinerAction>> && InItemActions)
```

AST · строки 916–919

```
918 Вызывает PendingActions.Append(MoveTemp(InItemActions))
```

<a id="sym-842774"></a>

## FAvaOutliner::GetPendingItemActionCount

Plugins/VirtualProduction/Avalanche/Source/AvalancheOutliner/Private/AvaOutliner.cpp, строка 921 · function

```
int32 FAvaOutliner::GetPendingItemActionCount() const
```

Возвращает результат PendingActions.Num без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 921–924

```
923 Возвращает PendingActions.Num()
```

<a id="sym-842775"></a>

## FAvaOutliner::NeedsRefresh

Plugins/VirtualProduction/Avalanche/Source/AvalancheOutliner/Private/AvaOutliner.cpp, строка 926 · function

```
bool FAvaOutliner::NeedsRefresh() const
```

AST · строки 926–940

```
929 Если (bRefreshing)
931   Возвращает false
934 Если (bRefreshRequested || PendingActions.Num() > 0)
936   Возвращает true
939 Возвращает false
```

<a id="sym-842776"></a>

## FAvaOutliner::FindItemColor

Plugins/VirtualProduction/Avalanche/Source/AvalancheOutliner/Private/AvaOutliner.cpp, строка 942 · function

```
TOptional<FAvaOutlinerColorPair> FAvaOutliner::FindItemColor(const FAvaOutlinerItemPtr & InItem,bool bRecurseParent) const
```

AST · строки 942–961

```
944 Если (InItem.IsValid())
946   Если (const FName* const FoundColorName = SaveState->ItemColoring.Find(InItem->GetItemId().GetStringId()))
948     Если (const FLinearColor* const FoundColor = GetColorMap().Find(*FoundColorName))
950       Возвращает FAvaOutlinerColorPair(*FoundColorName, *FoundColor)
955   Если (bRecurseParent)
957     Возвращает FindItemColor(InItem->GetParent(), bRecurseParent)
960 Возвращает TOptional<FAvaOutlinerColorPair>()
```

<a id="sym-842777"></a>

## FAvaOutliner::SetItemColor

Plugins/VirtualProduction/Avalanche/Source/AvalancheOutliner/Private/AvaOutliner.cpp, строка 963 · function

```
void FAvaOutliner::SetItemColor(const FAvaOutlinerItemPtr & InItem,const FName & InColorName)
```

AST · строки 963–1014

```
965 Если (InItem.IsValid())
967   Объявляет — bool bShouldChangeItemColor = true;
969   Объявляет — TOptional<FAvaOutlinerColorPair> InheritedColor = FindItemColor(InItem, true);
970   Объявляет — const bool bHasInheritedColor = InheritedColor.IsSet();
972   Если (bHasInheritedColor)
975     Записывает в bShouldChangeItemColor значение InheritedColor->Key != InColorName
978   Если (bShouldChangeItemColor)
980     Объявляет — TOptional<FAvaOutlinerColorPair> ParentInheritedColor = FindItemColor(InItem->GetParent(), true);
983     Если (ParentInheritedColor.IsSet() && ParentInheritedColor->Key == InColorName)
986       Вызывает SaveState->ItemColoring.Remove(InItem->GetItemId().GetStringId())
988     Иначе
990       Вызывает SaveState->ItemColoring.Add(InItem->GetItemId().GetStringId(), InColorName)
994     Объявляет — TArray<FAvaOutlinerItemPtr> RemainingChildren = InItem->GetChildren();
995     Цикл с условием — while (RemainingChildren.Num() > 0)
997       Объявляет — FAvaOutlinerItemPtr Child = RemainingChildren.Pop();
998       Если (Child.IsValid())
1000         Объявляет — TOptional<FAvaOutlinerColorPair> ChildColor = FindItemColor(Child, false);
1001         Если (ChildColor.IsSet() && ChildColor->Key == InColorName)
1003           Вызывает RemoveItemColor(Child)
1007           Вызывает RemainingChildren.Append(Child->GetChildren())
1011     Вызывает SetOutlinerModified()
```

<a id="sym-842778"></a>

## FAvaOutliner::RemoveItemColor

Plugins/VirtualProduction/Avalanche/Source/AvalancheOutliner/Private/AvaOutliner.cpp, строка 1016 · function

```
void FAvaOutliner::RemoveItemColor(const FAvaOutlinerItemPtr & InItem)
```

AST · строки 1016–1026

```
1018 Если (InItem.IsValid())
1020   Объявляет — const bool bRemoved = SaveState->ItemColoring.Remove(InItem->GetItemId().GetStringId()) > 0;
1021   Если (bRemoved)
1023     Вызывает SetOutlinerModified()
```

<a id="sym-842779"></a>

## FAvaOutliner::GetColorMap

Plugins/VirtualProduction/Avalanche/Source/AvalancheOutliner/Private/AvaOutliner.cpp, строка 1028 · function

```
const TMap<FName,FLinearColor> & FAvaOutliner::GetColorMap() const
```

Границы Ctags · строки 1028–1031

```
1030 Возвращает UAvaOutlinerSettings::Get()->GetColorMap()
```

<a id="sym-842780"></a>

## FAvaOutliner::NotifyItemIdChanged

Plugins/VirtualProduction/Avalanche/Source/AvalancheOutliner/Private/AvaOutliner.cpp, строка 1033 · function

```
void FAvaOutliner::NotifyItemIdChanged(const FAvaOutlinerItemId & OldId,const FAvaOutlinerItemPtr & InItem)
```

AST · строки 1033–1048

```
1035 Объявляет — const FAvaOutlinerItemId NewId = InItem->GetItemId();
1036 Если (OldId == NewId)
1038   Завершает вызов без значения
1041 Объявляет — const FAvaOutlinerItemPtr FoundItem = FindItem(OldId);
1042 Если (FoundItem.IsValid() && FoundItem == InItem)
1044   Вызывает AddItem(InItem)
1045   Вызывает RemoveItem(OldId)
1046   Вызывает SetOutlinerModified()
```

<a id="sym-842781"></a>

## FAvaOutliner::GetSelectedItems

Plugins/VirtualProduction/Avalanche/Source/AvalancheOutliner/Private/AvaOutliner.cpp, строка 1050 · function

```
TArray<FAvaOutlinerItemPtr> FAvaOutliner::GetSelectedItems() const
```

AST · строки 1050–1057

```
1052 Если (const TSharedPtr<FAvaOutlinerView>& OutlinerView = GetMostRecentOutlinerView())
1054   Возвращает OutlinerView->GetViewSelectedItems()
1056 Возвращает TArray<FAvaOutlinerItemPtr>()
```

<a id="sym-842782"></a>

## FAvaOutliner::GetSelectedItemCount

Plugins/VirtualProduction/Avalanche/Source/AvalancheOutliner/Private/AvaOutliner.cpp, строка 1059 · function

```
int32 FAvaOutliner::GetSelectedItemCount() const
```

AST · строки 1059–1066

```
1061 Если (const TSharedPtr<FAvaOutlinerView>& OutlinerView = GetMostRecentOutlinerView())
1063   Возвращает OutlinerView->GetViewSelectedItemCount()
1065 Возвращает -1
```

<a id="sym-842783"></a>

## FAvaOutliner::SelectItems

Plugins/VirtualProduction/Avalanche/Source/AvalancheOutliner/Private/AvaOutliner.cpp, строка 1068 · function

```
void FAvaOutliner::SelectItems(const TArray<FAvaOutlinerItemPtr> & InItems,EAvaOutlinerItemSelectionFlags InFlags) const
```

AST · строки 1068–1074

```
1070 Вызывает ForEachOutlinerView([InItems, InFlags](const TSharedPtr<FAvaOutlinerView>& InOutlinerView) { InOutlinerView->SelectItems(InItems, InFlags); })
```

<a id="sym-842784"></a>

## FAvaOutliner::SelectItems::__anonc4f325ee0a02

Plugins/VirtualProduction/Avalanche/Source/AvalancheOutliner/Private/AvaOutliner.cpp, строка 1071 · function

```
FAvaOutliner::SelectItems::__anonc4f325ee0a02(const TSharedPtr<FAvaOutlinerView>& InOutlinerView)
```

Лямбда AST · строки 1071–1073

```
1070 Захват лямбды — [InItems, InFlags]
1072 Вызывает InOutlinerView->SelectItems(InItems, InFlags)
```

<a id="sym-842785"></a>

## FAvaOutliner::ClearItemSelection

Plugins/VirtualProduction/Avalanche/Source/AvalancheOutliner/Private/AvaOutliner.cpp, строка 1076 · function

```
void FAvaOutliner::ClearItemSelection(bool bSignalSelectionChange) const
```

AST · строки 1076–1082

```
1078 Вызывает ForEachOutlinerView([bSignalSelectionChange](const TSharedPtr<FAvaOutlinerView>& InOutlinerView) { InOutlinerView->ClearItemSelection(bSignalSelectionChange); })
```

<a id="sym-842786"></a>

## FAvaOutliner::ClearItemSelection::__anonc4f325ee0b02

Plugins/VirtualProduction/Avalanche/Source/AvalancheOutliner/Private/AvaOutliner.cpp, строка 1079 · function

```
FAvaOutliner::ClearItemSelection::__anonc4f325ee0b02(const TSharedPtr<FAvaOutlinerView>& InOutlinerView)
```

Лямбда AST · строки 1079–1081

```
1078 Захват лямбды — [bSignalSelectionChange]
1080 Вызывает InOutlinerView->ClearItemSelection(bSignalSelectionChange)
```

<a id="sym-842787"></a>

## FAvaOutliner::FindLowestCommonAncestor

Plugins/VirtualProduction/Avalanche/Source/AvalancheOutliner/Private/AvaOutliner.cpp, строка 1084 · function

```
FAvaOutlinerItemPtr FAvaOutliner::FindLowestCommonAncestor(const TArray<FAvaOutlinerItemPtr> & Items)
```

AST · строки 1084–1127

```
1086 Объявляет — TSet<FAvaOutlinerItemPtr> IntersectedAncestors;
1088 Перебор — for (const FAvaOutlinerItemPtr& Item : Items)
1090   Объявляет — FAvaOutlinerItemPtr Parent = Item->GetParent();
1091   Объявляет — TSet<FAvaOutlinerItemPtr> ItemAncestors;
1094   Цикл с условием — while (Parent.IsValid())
1096     Вызывает ItemAncestors.Add(Parent)
1097     Записывает в Parent значение Parent->GetParent()
1101   Если (IntersectedAncestors.Num() == 0)
1103     Записывает в IntersectedAncestors значение ItemAncestors
1105   Иначе
1107     Записывает в IntersectedAncestors значение IntersectedAncestors.Intersect(ItemAncestors)
1110     Если (IntersectedAncestors.Num() == 1)
1112       Выходит из ближайшего цикла или switch — break;
1117 Объявляет — FAvaOutlinerItemPtr LowestCommonAncestor;
1118 Перебор — for (const FAvaOutlinerItemPtr& Item : IntersectedAncestors)
1121   Если (!LowestCommonAncestor.IsValid() || Item->GetItemTreeHeight() > LowestCommonAncestor->GetItemTreeHeight())
1123     Записывает в LowestCommonAncestor значение Item
1126 Возвращает LowestCommonAncestor
```

<a id="sym-842788"></a>

## FAvaOutliner::MakeSceneItemFromOutlinerItem

Plugins/VirtualProduction/Avalanche/Source/AvalancheOutliner/Private/AvaOutliner.cpp, строка 1129 · function

```
FAvaSceneItem FAvaOutliner::MakeSceneItemFromOutlinerItem(const FAvaOutlinerItemPtr & InItem)
```

AST · строки 1129–1150

```
1131 Если (!InItem.IsValid())
1133   Возвращает FAvaSceneItem()
1136 Если (InItem->IsA<FAvaOutlinerObject>())
1138   Объявляет — const TSharedPtr<FAvaOutlinerObject> ObjectItem = StaticCastSharedPtr<FAvaOutlinerObject>(InItem);
1140   Если (UObject* const Object = ObjectItem->GetObject())
1142     Объявляет — UObject* const World = ObjectItem->GetOwnerOutliner()->GetWorld();
1143     Объявляет — UObject* const StopOuter = World && Object->IsIn(World) ? World : nullptr;
1145     Возвращает FAvaSceneItem(Object, StopOuter)
1149 Возвращает FAvaSceneItem(InItem->GetItemId().GetStringId())
```

<a id="sym-842789"></a>

## FAvaOutliner::SortItems

Plugins/VirtualProduction/Avalanche/Source/AvalancheOutliner/Private/AvaOutliner.cpp, строка 1152 · function

```
void FAvaOutliner::SortItems(TArray<FAvaOutlinerItemPtr> & OutOutlinerItems)
```

AST · строки 1152–1158

```
1154 Вызывает OutOutlinerItems.Sort([](const FAvaOutlinerItemPtr& ItemA, const FAvaOutlinerItemPtr& ItemB) { return UE::AvaOutliner::CompareOutlinerItemOrder(ItemA, ItemB); })
```

<a id="sym-842790"></a>

## FAvaOutliner::SortItems::__anonc4f325ee0c02

Plugins/VirtualProduction/Avalanche/Source/AvalancheOutliner/Private/AvaOutliner.cpp, строка 1155 · function

```
FAvaOutliner::SortItems::__anonc4f325ee0c02(const FAvaOutlinerItemPtr& ItemA, const FAvaOutlinerItemPtr& ItemB)
```

Лямбда AST · строки 1155–1157

```
1154 Захват лямбды — []
1156 Возвращает UE::AvaOutliner::CompareOutlinerItemOrder(ItemA, ItemB)
```

<a id="sym-842791"></a>

## FAvaOutliner::NormalizeItems

Plugins/VirtualProduction/Avalanche/Source/AvalancheOutliner/Private/AvaOutliner.cpp, строка 1160 · function

```
void FAvaOutliner::NormalizeItems(TArray<FAvaOutlinerItemPtr> & InOutItems)
```

AST · строки 1160–1184

```
1162 Если (InOutItems.IsEmpty())
1164   Завершает вызов без значения
1168 Объявляет — const TSet<FAvaOutlinerItemPtr> SelectedItemSet(InOutItems);
1171 Вызывает InOutItems.RemoveAllSwap([&SelectedItemSet](const FAvaOutlinerItemPtr& Item) { FAvaOutlinerItemPtr Parent = Item->GetParent(); while (Parent.IsValid()) { if (SelectedItemSet.Contains(Parent)) { return true; } Parent = Parent->GetParent(); } return false; })
```

<a id="sym-842792"></a>

## FAvaOutliner::NormalizeItems::__anonc4f325ee0d02

Plugins/VirtualProduction/Avalanche/Source/AvalancheOutliner/Private/AvaOutliner.cpp, строка 1172 · function

```
FAvaOutliner::NormalizeItems::__anonc4f325ee0d02(const FAvaOutlinerItemPtr& Item)
```

Лямбда AST · строки 1172–1183

```
1171 Захват лямбды — [&SelectedItemSet]
1173 Объявляет — FAvaOutlinerItemPtr Parent = Item->GetParent();
1174 Цикл с условием — while (Parent.IsValid())
1176   Если (SelectedItemSet.Contains(Parent))
1178     Возвращает true
1180   Записывает в Parent значение Parent->GetParent()
1182 Возвращает false
```

<a id="sym-842793"></a>

## FAvaOutliner::GetModeTools

Plugins/VirtualProduction/Avalanche/Source/AvalancheOutliner/Private/AvaOutliner.cpp, строка 1186 · function

```
FEditorModeTools * FAvaOutliner::GetModeTools() const
```

Возвращает результат OutlinerProvider.GetOutlinerModeTools без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 1186–1189

```
1188 Возвращает OutlinerProvider.GetOutlinerModeTools()
```

<a id="sym-842794"></a>

## FAvaOutliner::SyncModeToolsSelection

Plugins/VirtualProduction/Avalanche/Source/AvalancheOutliner/Private/AvaOutliner.cpp, строка 1191 · function

```
void FAvaOutliner::SyncModeToolsSelection(const TArray<FAvaOutlinerItemPtr> & InSelectedItems) const
```

AST · строки 1191–1205

```
1193 Объявляет — const FEditorModeTools* const ModeTools = GetModeTools();
1195 Если (!ModeTools)
1197   Завершает вызов без значения
1200 Объявляет — FAvaOutlinerScopedSelection ScopedSelection(*ModeTools, EAvaOutlinerScopedSelectionPurpose::Sync);
1201 Перебор — for (const FAvaOutlinerItemPtr& Item : InSelectedItems)
1203   Вызывает Item->Select(ScopedSelection)
```

<a id="sym-842795"></a>

## FAvaOutliner::OnObjectSelectionChanged

Plugins/VirtualProduction/Avalanche/Source/AvalancheOutliner/Private/AvaOutliner.cpp, строка 1207 · function

```
void FAvaOutliner::OnObjectSelectionChanged(const FAvaEditorSelection & InEditorSelection)
```

AST · строки 1207–1235

```
1209 Объявляет — bool bIsSyncingItemSelection = false;
1213 Вызывает ForEachOutlinerView([&bIsSyncingItemSelection](const TSharedPtr<FAvaOutlinerView>& InOutlinerView) { bIsSyncingItemSelection |= InOutlinerView->IsSyncingItemSelection(); })
1218 Если (bIsSyncingItemSelection)
1220   Завершает вызов без значения
1223 Если (!ObjectsLastSelected.IsValid())
1225   Записывает в ObjectsLastSelected значение MakeShared<TArray<TWeakObjectPtr<UObject>>>()
1228 Объявляет — TArray<UObject*> SelectedObjects = InEditorSelection.GetSelectedObjects<UObject, EAvaSelectionSource::All>();
1229 Вызывает ObjectsLastSelected->Reserve(ObjectsLastSelected->Num() + SelectedObjects.Num())
1231 Перебор — for (UObject* const Object : SelectedObjects)
1233   Вызывает ObjectsLastSelected->AddUnique(Object)
```

<a id="sym-842796"></a>

## FAvaOutliner::OnObjectSelectionChanged::__anonc4f325ee0e02

Plugins/VirtualProduction/Avalanche/Source/AvalancheOutliner/Private/AvaOutliner.cpp, строка 1214 · function

```
FAvaOutliner::OnObjectSelectionChanged::__anonc4f325ee0e02(const TSharedPtr<FAvaOutlinerView>& InOutlinerView)
```

Лямбда AST · строки 1214–1216

```
1213 Захват лямбды — [&bIsSyncingItemSelection]
1215 Обновляет bIsSyncingItemSelection операцией |= с InOutlinerView->IsSyncingItemSelection()
```

<a id="sym-842797"></a>

## FAvaOutliner::GetWorld

Plugins/VirtualProduction/Avalanche/Source/AvalancheOutliner/Private/AvaOutliner.cpp, строка 1237 · function

```
UWorld * FAvaOutliner::GetWorld() const
```

Возвращает результат OutlinerProvider.GetOutlinerWorld без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 1237–1240

```
1239 Возвращает OutlinerProvider.GetOutlinerWorld()
```

<a id="sym-842798"></a>

## FAvaOutliner::GetItemProxyRegistry

Plugins/VirtualProduction/Avalanche/Source/AvalancheOutliner/Private/AvaOutliner.cpp, строка 1242 · function

```
const FAvaOutlinerItemProxyRegistry & FAvaOutliner::GetItemProxyRegistry() const
```

Границы Ctags · строки 1242–1245

```
1244 Возвращает ItemProxyRegistry
```

<a id="sym-842799"></a>

## FAvaOutliner::GetItemProxyRegistry

Plugins/VirtualProduction/Avalanche/Source/AvalancheOutliner/Private/AvaOutliner.cpp, строка 1247 · function

```
FAvaOutlinerItemProxyRegistry & FAvaOutliner::GetItemProxyRegistry()
```

Границы Ctags · строки 1247–1250

```
1249 Возвращает ItemProxyRegistry
```

<a id="sym-842800"></a>

## FAvaOutliner::GetActorSceneOutlinerChildren

Plugins/VirtualProduction/Avalanche/Source/AvalancheOutliner/Private/AvaOutliner.cpp, строка 1252 · function

```
TArray<TWeakObjectPtr<AActor>> FAvaOutliner::GetActorSceneOutlinerChildren(AActor * InParentActor) const
```

AST · строки 1252–1259

```
1254 Если (const TArray<TWeakObjectPtr<AActor>>* const FoundChildren = SceneOutlinerParentMap.Find(InParentActor))
1256   Возвращает *FoundChildren
1258 Возвращает TArray<TWeakObjectPtr<AActor>>()
```

<a id="sym-842801"></a>

## FAvaOutliner::OnActorSpawned

Plugins/VirtualProduction/Avalanche/Source/AvalancheOutliner/Private/AvaOutliner.cpp, строка 1261 · function

```
void FAvaOutliner::OnActorSpawned(AActor * InActor)
```

AST · строки 1261–1278

```
1263 Объявляет — const bool bSpawnNotifyIgnored = EnumHasAnyFlags(IgnoreNotifyFlags, EAvaOutlinerIgnoreNotifyFlags::Spawn);
1264 Если (!bSpawnNotifyIgnored && IsValid(InActor) && InActor->GetWorld() == GetWorld())
1266   Если (CanProcessActorSpawn(InActor) && !FindItem(FAvaOutlinerItemId(InActor)))
1268     Объявляет — FAvaOutlinerAddItemParams Params;
1269     Записывает в Params.Items значение { FindOrAdd<FAvaOutlinerActor>(InActor) }
1270     Записывает в Params.RelativeItem значение nullptr
1271     Записывает в Params.RelativeDropZone значение TOptional<EItemDropZone>()
1272     Записывает в Params.Flags значение EAvaOutlinerAddItemFlags::AddChildren
1273     Записывает в Params.SelectionFlags значение EAvaOutlinerItemSelectionFlags::AppendToCurrentSelection | EAvaOutlinerItemSelectionFlags::ScrollIntoView
1275     Вызывает EnqueueItemAction<FAvaOutlinerAddItem>(MoveTemp(Params))
```

<a id="sym-842802"></a>

## FAvaOutliner::OnActorDestroyed

Plugins/VirtualProduction/Avalanche/Source/AvalancheOutliner/Private/AvaOutliner.cpp, строка 1280 · function

```
void FAvaOutliner::OnActorDestroyed(AActor * InActor)
```

AST · строки 1280–1288

```
1282 Объявляет — const FAvaOutlinerItemPtr ActorItem = FindItem(FAvaOutlinerItemId(InActor));
1283 Если (ActorItem.IsValid())
1285   Объявляет — FAvaOutlinerRemoveItemParams Params(ActorItem);
1286   Вызывает EnqueueItemAction<FAvaOutlinerRemoveItem>(MoveTemp(Params))
```

<a id="sym-842803"></a>

## FAvaOutliner::OnActorAttachmentChanged

Plugins/VirtualProduction/Avalanche/Source/AvalancheOutliner/Private/AvaOutliner.cpp, строка 1290 · function

```
void FAvaOutliner::OnActorAttachmentChanged(AActor * InActor,const AActor * InParent,bool bAttach)
```

AST · строки 1290–1297

```
1293 Если (GIsTransacting || (!bRefreshing && IsValid(InParent)))
1295   Вызывает RequestRefresh()
```

<a id="sym-842804"></a>

## FAvaOutliner::OnObjectsReplaced

Plugins/VirtualProduction/Avalanche/Source/AvalancheOutliner/Private/AvaOutliner.cpp, строка 1299 · function

```
void FAvaOutliner::OnObjectsReplaced(const TMap<UObject *,UObject * > & InReplacementMap)
```

AST · строки 1299–1331

```
1301 Вызывает ForEachItem([&InReplacementMap](const FAvaOutlinerItemPtr& InItem) { // Recursive not needed since we're calling it on all Items in Map Anyway InItem->OnObjectsReplaced(InReplacementMap, /*bRecursive*/false); })
1307 Если (ObjectsLastSelected.IsValid())
1309   Перебор — for (TWeakObjectPtr<UObject>& Object : *ObjectsLastSelected)
1311     Если (Object.IsValid() && InReplacementMap.Contains(Object.Get()))
1313       Записывает в Object значение InReplacementMap[Object.Get()]
1318 Перебор — for (const TSharedPtr<IAvaOutlinerAction>& Action : PendingActions)
1321   Если (Action.IsValid())
1323     Вызывает Action->OnObjectsReplaced(InReplacementMap, true)
1327 Вызывает ForEachOutlinerView([](const TSharedPtr<FAvaOutlinerView>& InOutlinerView) { InOutlinerView->NotifyObjectsReplaced(); })
```

<a id="sym-842805"></a>

## FAvaOutliner::OnObjectsReplaced::__anonc4f325ee0f02

Plugins/VirtualProduction/Avalanche/Source/AvalancheOutliner/Private/AvaOutliner.cpp, строка 1302 · function

```
FAvaOutliner::OnObjectsReplaced::__anonc4f325ee0f02(const FAvaOutlinerItemPtr& InItem)
```

Лямбда AST · строки 1302–1305

```
1301 Захват лямбды — [&InReplacementMap]
1304 Вызывает InItem->OnObjectsReplaced(InReplacementMap, /*bRecursive*/false)
```

<a id="sym-842806"></a>

## FAvaOutliner::OnObjectsReplaced::__anonc4f325ee1002

Plugins/VirtualProduction/Avalanche/Source/AvalancheOutliner/Private/AvaOutliner.cpp, строка 1328 · function

```
FAvaOutliner::OnObjectsReplaced::__anonc4f325ee1002(const TSharedPtr<FAvaOutlinerView>& InOutlinerView)
```

Лямбда AST · строки 1328–1330

```
1327 Захват лямбды — []
1329 Вызывает InOutlinerView->NotifyObjectsReplaced()
```

<a id="sym-842807"></a>

## FAvaOutliner::OnActorReplaced

Plugins/VirtualProduction/Avalanche/Source/AvalancheOutliner/Private/AvaOutliner.cpp, строка 1333 · function

```
void FAvaOutliner::OnActorReplaced(AActor * InOldActor,AActor * InNewActor)
```

AST · строки 1333–1338

```
1335 Объявляет — TMap<UObject*, UObject*> ReplacementMap;
1336 Вызывает ReplacementMap.Add(InOldActor, InNewActor)
1337 Вызывает OnObjectsReplaced(ReplacementMap)
```

<a id="sym-842808"></a>

## FAvaOutliner::SetOutlinerModified

Plugins/VirtualProduction/Avalanche/Source/AvalancheOutliner/Private/AvaOutliner.cpp, строка 1340 · function

```
void FAvaOutliner::SetOutlinerModified()
```

AST · строки 1340–1346

```
1342 Если (!bOutlinerDirty)
1344   Записывает в bOutlinerDirty значение true
```

<a id="sym-842809"></a>

## FAvaOutliner::QueueActorHierarchyChange

Plugins/VirtualProduction/Avalanche/Source/AvalancheOutliner/Private/AvaOutliner.cpp, строка 1348 · function

```
void FAvaOutliner::QueueActorHierarchyChange(AActor * InActor,const AActor * InParentActor,EAvaOutlinerHierarchyChangeType InChangeType)
```

AST · строки 1348–1354

```
1350 Объявляет — FActorHierarchyChange& Change = QueuedActorHierarchyChanges.AddDefaulted_GetRef();
1351 Записывает в Change.ActorWeak значение InActor
1352 Записывает в Change.ParentWeak значение InParentActor
1353 Записывает в Change.ChangeType значение InChangeType
```

<a id="sym-842810"></a>

## FAvaOutliner::BindWorldDelegates

Plugins/VirtualProduction/Avalanche/Source/AvalancheOutliner/Private/AvaOutliner.cpp, строка 1356 · function

```
void FAvaOutliner::BindWorldDelegates(UWorld * InWorld)
```

AST · строки 1356–1370

```
1358 Если (BoundWorldWeak == InWorld)
1360   Завершает вызов без значения
1363 Вызывает UnbindWorldDelegates()
1364 Записывает в BoundWorldWeak значение InWorld
1366 Если (InWorld)
1368   Вызывает InWorld->OnLevelsChanged().AddSP(this, &FAvaOutliner::RequestRefresh)
```

<a id="sym-842811"></a>

## FAvaOutliner::UnbindWorldDelegates

Plugins/VirtualProduction/Avalanche/Source/AvalancheOutliner/Private/AvaOutliner.cpp, строка 1372 · function

```
void FAvaOutliner::UnbindWorldDelegates()
```

AST · строки 1372–1378

```
1374 Если (UWorld* const BoundWorld = BoundWorldWeak.Get())
1376   Вызывает BoundWorld->OnLevelsChanged().RemoveAll(this)
```

<a id="sym-842812"></a>

## FAvaOutliner::AddItem

Plugins/VirtualProduction/Avalanche/Source/AvalancheOutliner/Private/AvaOutliner.cpp, строка 1380 · function

```
void FAvaOutliner::AddItem(const FAvaOutlinerItemPtr & InItem)
```

AST · строки 1380–1394

```
1382 Объявляет — const FAvaOutlinerItemId ItemId = InItem->GetItemId();
1384 Вызывает ItemsPendingRemove.Remove(ItemId)
1386 Если (bIteratingItemMap)
1388   Вызывает ItemsPendingAdd.Add(ItemId, InItem)
1390 Иначе
1392   Вызывает ItemMap.Add(ItemId, InItem)
```

<a id="sym-842813"></a>

## FAvaOutliner::RemoveItem

Plugins/VirtualProduction/Avalanche/Source/AvalancheOutliner/Private/AvaOutliner.cpp, строка 1396 · function

```
void FAvaOutliner::RemoveItem(const FAvaOutlinerItemId & InItemId)
```

AST · строки 1396–1408

```
1398 Вызывает ItemsPendingAdd.Remove(InItemId)
1400 Если (bIteratingItemMap)
1402   Вызывает ItemsPendingRemove.Add(InItemId)
1404 Иначе
1406   Вызывает ItemMap.Remove(InItemId)
```

<a id="sym-842814"></a>

## FAvaOutliner::ForEachItem

Plugins/VirtualProduction/Avalanche/Source/AvalancheOutliner/Private/AvaOutliner.cpp, строка 1410 · function

```
void FAvaOutliner::ForEachItem(TFunctionRef<void (const FAvaOutlinerItemPtr &)> InFunc)
```

AST · строки 1410–1435

```
1414 Объявляет — TGuardValue<bool> Guard(bIteratingItemMap, true);
1415 Перебор — for (const TPair<FAvaOutlinerItemId, FAvaOutlinerItemPtr>& Pair : ItemMap)
1417   Вызывает InFunc(Pair.Value)
1421 Если (!bIteratingItemMap && (!ItemsPendingAdd.IsEmpty() || !ItemsPendingRemove.IsEmpty()))
1423   Перебор — for (const TPair<FAvaOutlinerItemId, FAvaOutlinerItemPtr>& ItemToAdd : ItemsPendingAdd)
1425     Вызывает ItemMap.Add(ItemToAdd)
1427   Вызывает ItemsPendingAdd.Empty()
1429   Перебор — for (const FAvaOutlinerItemId& ItemIdToRemove : ItemsPendingRemove)
1431     Вызывает ItemMap.Remove(ItemIdToRemove)
1433   Вызывает ItemsPendingRemove.Empty()
```

<a id="sym-842815"></a>

## FAvaOutliner::FAvaOutliner

Plugins/VirtualProduction/Avalanche/Source/AvalancheOutliner/Private/AvaOutliner.h, строка 42 · prototype

```
FAvaOutliner::FAvaOutliner(IAvaOutlinerProvider & InOutlinerProvider)
```

[Разбор связанной реализации](symbols-0843.md#sym-842725)

<a id="sym-842816"></a>

## FAvaOutliner::GetOutlinerSubsystem

Plugins/VirtualProduction/Avalanche/Source/AvalancheOutliner/Private/AvaOutliner.h, строка 51 · prototype

```
UAvaOutlinerSubsystem * FAvaOutliner::GetOutlinerSubsystem() const
```

[Разбор связанной реализации](symbols-0843.md#sym-842727)

Комментарий исходника

```
Gets the Outliner Subsystem of the World this Outliner is responsible for
NOTE: The OutlinerSubsystem's Outliner Instance should be the same as this one in the default implementation 
but can differ if there are multiple FAvaOutliner instances being used in custom implementations
```

<a id="sym-842817"></a>

## FAvaOutliner::IsActorAllowedInOutliner

Plugins/VirtualProduction/Avalanche/Source/AvalancheOutliner/Private/AvaOutliner.h, строка 57 · prototype

```
bool FAvaOutliner::IsActorAllowedInOutliner(const AActor * InActor) const
```

[Разбор связанной реализации](symbols-0843.md#sym-842728)

Комментарий исходника

```
Determines whether the given actor can be presented in the Outliner, at all.
This is a permanent check unlike filters that are temporary.
```

<a id="sym-842818"></a>

## FAvaOutliner::IsComponentAllowedInOutliner

Plugins/VirtualProduction/Avalanche/Source/AvalancheOutliner/Private/AvaOutliner.h, строка 63 · prototype

```
bool FAvaOutliner::IsComponentAllowedInOutliner(const USceneComponent * InComponent) const
```

[Разбор связанной реализации](symbols-0843.md#sym-842730)

Комментарий исходника

```
Determines whether the given scene component can be presented in the Outliner, at all.
This is a permanent check unlike filters that are temporary.
```

<a id="sym-842819"></a>

## FAvaOutliner::CanProcessActorSpawn

Plugins/VirtualProduction/Avalanche/Source/AvalancheOutliner/Private/AvaOutliner.h, строка 65 · prototype

```
bool FAvaOutliner::CanProcessActorSpawn(AActor * InActor) const
```

[Разбор связанной реализации](symbols-0843.md#sym-842731)

<a id="sym-842820"></a>

## FAvaOutliner::GetBaseCommandList

Plugins/VirtualProduction/Avalanche/Source/AvalancheOutliner/Private/AvaOutliner.h, строка 67 · prototype

```
TSharedPtr<FUICommandList> FAvaOutliner::GetBaseCommandList() const
```

[Разбор связанной реализации](symbols-0843.md#sym-842732)

<a id="sym-842821"></a>

## FAvaOutliner::GetRegisteredItemProxyTypeNames

Plugins/VirtualProduction/Avalanche/Source/AvalancheOutliner/Private/AvaOutliner.h, строка 72 · prototype

```
TArray<FName> FAvaOutliner::GetRegisteredItemProxyTypeNames() const
```

[Разбор связанной реализации](symbols-0843.md#sym-842733)

Комментарий исходника

```
Gathers the Type Names of all the Item Proxies that are registered both in the outliner proxy registry and the module's
```

<a id="sym-842822"></a>

## FAvaOutliner::GetItemProxiesForItem

Plugins/VirtualProduction/Avalanche/Source/AvalancheOutliner/Private/AvaOutliner.h, строка 75 · prototype

```
void FAvaOutliner::GetItemProxiesForItem(const FAvaOutlinerItemPtr & InItem,TArray<TSharedPtr<FAvaOutlinerItemProxy>> & OutItemProxies)
```

[Разбор связанной реализации](symbols-0843.md#sym-842734)

Комментарий исходника

```
Gathers all previously existing and new Item Proxies for a given Item
```

<a id="sym-842823"></a>

## FAvaOutliner::GetItemProxyFactory

Plugins/VirtualProduction/Avalanche/Source/AvalancheOutliner/Private/AvaOutliner.h, строка 78 · prototype

```
IAvaOutlinerItemProxyFactory * FAvaOutliner::GetItemProxyFactory(FName InItemProxyTypeName) const
```

[Разбор связанной реализации](symbols-0843.md#sym-842737)

Комментарий исходника

```
Tries to find the Item Proxy Factory for the given Item Proxy Type Name
```

<a id="sym-842824"></a>

## FAvaOutliner::GetSaveState

Plugins/VirtualProduction/Avalanche/Source/AvalancheOutliner/Private/AvaOutliner.h, строка 80 · prototype

```
const TSharedRef<FAvaOutlinerSaveState> & FAvaOutliner::GetSaveState() const
```

[Разбор связанной реализации](symbols-0843.md#sym-842738)

<a id="sym-842825"></a>

## FAvaOutliner::IsOutlinerLocked

Plugins/VirtualProduction/Avalanche/Source/AvalancheOutliner/Private/AvaOutliner.h, строка 83 · prototype

```
bool FAvaOutliner::IsOutlinerLocked() const
```

[Разбор связанной реализации](symbols-0843.md#sym-842739)

Комментарий исходника

```
Returns whether the Outliner is in Read-only mode
```

<a id="sym-842826"></a>

## FAvaOutliner::HandleUndoRedoTransaction

Plugins/VirtualProduction/Avalanche/Source/AvalancheOutliner/Private/AvaOutliner.h, строка 85 · prototype

```
void FAvaOutliner::HandleUndoRedoTransaction(const FTransaction * Transaction,bool bIsUndo)
```

[Разбор связанной реализации](symbols-0843.md#sym-842740)

<a id="sym-842827"></a>

## FAvaOutliner::GetOnOutlinerLoaded

Plugins/VirtualProduction/Avalanche/Source/AvalancheOutliner/Private/AvaOutliner.h, строка 88 · function

```
FOnOutlinerLoaded & FAvaOutliner::GetOnOutlinerLoaded()
```

Границы Ctags · строки 88–88

```
88 Возвращает OnOutlinerLoaded
```

<a id="sym-842828"></a>

## FAvaOutliner::GetProvider

Plugins/VirtualProduction/Avalanche/Source/AvalancheOutliner/Private/AvaOutliner.h, строка 89 · function

```
IAvaOutlinerProvider & FAvaOutliner::GetProvider() const
```

Границы Ctags · строки 89–89

```
89 Возвращает OutlinerProvider
```

<a id="sym-842829"></a>

## FAvaOutliner::SetBaseCommandList

Plugins/VirtualProduction/Avalanche/Source/AvalancheOutliner/Private/AvaOutliner.h, строка 90 · prototype

```
void FAvaOutliner::SetBaseCommandList(const TSharedPtr<FUICommandList> & InBaseCommandList)
```

[Разбор связанной реализации](symbols-0843.md#sym-842741)

<a id="sym-842830"></a>

## FAvaOutliner::Serialize

Plugins/VirtualProduction/Avalanche/Source/AvalancheOutliner/Private/AvaOutliner.h, строка 91 · prototype

```
void FAvaOutliner::Serialize(FArchive & Ar)
```

[Разбор связанной реализации](symbols-0843.md#sym-842742)

<a id="sym-842831"></a>

## FAvaOutliner::RegisterOutlinerView

Plugins/VirtualProduction/Avalanche/Source/AvalancheOutliner/Private/AvaOutliner.h, строка 92 · prototype

```
TSharedPtr<IAvaOutlinerView> FAvaOutliner::RegisterOutlinerView(int32 InOutlinerViewId)
```

[Разбор связанной реализации](symbols-0843.md#sym-842743)

<a id="sym-842832"></a>

## FAvaOutliner::GetOutlinerView

Plugins/VirtualProduction/Avalanche/Source/AvalancheOutliner/Private/AvaOutliner.h, строка 93 · prototype

```
TSharedPtr<IAvaOutlinerView> FAvaOutliner::GetOutlinerView(int32 InOutlinerViewId) const
```

[Разбор связанной реализации](symbols-0843.md#sym-842744)

<a id="sym-842833"></a>

## FAvaOutliner::RegisterItem

Plugins/VirtualProduction/Avalanche/Source/AvalancheOutliner/Private/AvaOutliner.h, строка 94 · prototype

```
void FAvaOutliner::RegisterItem(const FAvaOutlinerItemPtr & InItem)
```

[Разбор связанной реализации](symbols-0843.md#sym-842745)

<a id="sym-842834"></a>

## FAvaOutliner::UnregisterItem

Plugins/VirtualProduction/Avalanche/Source/AvalancheOutliner/Private/AvaOutliner.h, строка 95 · prototype

```
void FAvaOutliner::UnregisterItem(const FAvaOutlinerItemId & InItemId)
```

[Разбор связанной реализации](symbols-0843.md#sym-842746)

<a id="sym-842835"></a>

## FAvaOutliner::RequestRefresh

Plugins/VirtualProduction/Avalanche/Source/AvalancheOutliner/Private/AvaOutliner.h, строка 96 · prototype

```
void FAvaOutliner::RequestRefresh()
```

[Разбор связанной реализации](symbols-0843.md#sym-842747)

<a id="sym-842836"></a>

## FAvaOutliner::Refresh

Plugins/VirtualProduction/Avalanche/Source/AvalancheOutliner/Private/AvaOutliner.h, строка 97 · prototype

```
void FAvaOutliner::Refresh()
```

[Разбор связанной реализации](symbols-0843.md#sym-842748)

<a id="sym-842837"></a>

## FAvaOutliner::GetTreeRoot

Plugins/VirtualProduction/Avalanche/Source/AvalancheOutliner/Private/AvaOutliner.h, строка 98 · prototype

```
TSharedRef<FAvaOutlinerItem> FAvaOutliner::GetTreeRoot() const
```

[Разбор связанной реализации](symbols-0843.md#sym-842753)

<a id="sym-842838"></a>

## FAvaOutliner::FindItem

Plugins/VirtualProduction/Avalanche/Source/AvalancheOutliner/Private/AvaOutliner.h, строка 99 · prototype

```
FAvaOutlinerItemPtr FAvaOutliner::FindItem(const FAvaOutlinerItemId & InItemId) const
```

[Разбор связанной реализации](symbols-0843.md#sym-842754)

<a id="sym-842839"></a>

## FAvaOutliner::SetIgnoreNotify

Plugins/VirtualProduction/Avalanche/Source/AvalancheOutliner/Private/AvaOutliner.h, строка 100 · prototype

```
void FAvaOutliner::SetIgnoreNotify(EAvaOutlinerIgnoreNotifyFlags InFlag,bool bIgnore)
```

[Разбор связанной реализации](symbols-0843.md#sym-842755)

<a id="sym-842840"></a>

## FAvaOutliner::OnActorsCopied

Plugins/VirtualProduction/Avalanche/Source/AvalancheOutliner/Private/AvaOutliner.h, строка 101 · prototype

```
void FAvaOutliner::OnActorsCopied(FString & InOutCopiedData,TConstArrayView<AActor * > InCopiedActors)
```

[Разбор связанной реализации](symbols-0843.md#sym-842756)

<a id="sym-842841"></a>

## FAvaOutliner::OnActorsPasted

Plugins/VirtualProduction/Avalanche/Source/AvalancheOutliner/Private/AvaOutliner.h, строка 102 · prototype

```
void FAvaOutliner::OnActorsPasted(FStringView InPastedData,const TMap<FName,AActor * > & InPastedActors)
```

[Разбор связанной реализации](symbols-0843.md#sym-842757)

<a id="sym-842842"></a>

## FAvaOutliner::OnActorsDuplicated

Plugins/VirtualProduction/Avalanche/Source/AvalancheOutliner/Private/AvaOutliner.h, строка 103 · prototype

```
void FAvaOutliner::OnActorsDuplicated(const TMap<AActor *,AActor * > & InDuplicateActorMap,FAvaOutlinerItemPtr InRelativeItem=nullptr,TOptional<EItemDropZone> InRelativeDropZone=TOptional<EItemDropZone> ())
```

[Разбор связанной реализации](symbols-0843.md#sym-842758)

<a id="sym-842843"></a>

## FAvaOutliner::GroupSelection

Plugins/VirtualProduction/Avalanche/Source/AvalancheOutliner/Private/AvaOutliner.h, строка 104 · prototype

```
void FAvaOutliner::GroupSelection(AActor * InGroupingActor,const TOptional<FAttachmentTransformRules> & InTransformRules=TOptional<FAttachmentTransformRules> ())
```

[Разбор связанной реализации](symbols-0843.md#sym-842761)

<a id="sym-842844"></a>

## FAvaOutliner::OnObjectSelectionChanged

Plugins/VirtualProduction/Avalanche/Source/AvalancheOutliner/Private/AvaOutliner.h, строка 105 · prototype

```
void FAvaOutliner::OnObjectSelectionChanged(const FAvaEditorSelection & InEditorSelection)
```

[Разбор связанной реализации](symbols-0843.md#sym-842795)

<a id="sym-842845"></a>

## FAvaOutliner::GetWorld

Plugins/VirtualProduction/Avalanche/Source/AvalancheOutliner/Private/AvaOutliner.h, строка 106 · prototype

```
UWorld * FAvaOutliner::GetWorld() const
```

[Разбор связанной реализации](symbols-0843.md#sym-842797)

<a id="sym-842846"></a>

## FAvaOutliner::GetItemProxyRegistry

Plugins/VirtualProduction/Avalanche/Source/AvalancheOutliner/Private/AvaOutliner.h, строка 107 · prototype

```
const FAvaOutlinerItemProxyRegistry & FAvaOutliner::GetItemProxyRegistry() const
```

[Разбор связанной реализации](symbols-0843.md#sym-842798)

<a id="sym-842847"></a>

## FAvaOutliner::IsDefaultWorldActorToHide

Plugins/VirtualProduction/Avalanche/Source/AvalancheOutliner/Private/AvaOutliner.h, строка 108 · prototype

```
bool FAvaOutliner::IsDefaultWorldActorToHide(const UWorld * const InWorld,const AActor * const InActor) const
```

[Разбор связанной реализации](symbols-0843.md#sym-842729)

<a id="sym-842848"></a>

## FAvaOutliner::GetItemProxyRegistry

Plugins/VirtualProduction/Avalanche/Source/AvalancheOutliner/Private/AvaOutliner.h, строка 111 · prototype

```
FAvaOutlinerItemProxyRegistry & FAvaOutliner::GetItemProxyRegistry()
```

[Разбор связанной реализации](symbols-0843.md#sym-842799)

<a id="sym-842849"></a>

## FAvaOutliner::PostUndo

Plugins/VirtualProduction/Avalanche/Source/AvalancheOutliner/Private/AvaOutliner.h, строка 114 · prototype

```
void FAvaOutliner::PostUndo(bool bSuccess)
```

[Разбор связанной реализации](symbols-0843.md#sym-842762)

Комментарий исходника

```
~ Begin FEditorUndoClient
```

<a id="sym-842850"></a>

## FAvaOutliner::PostRedo

Plugins/VirtualProduction/Avalanche/Source/AvalancheOutliner/Private/AvaOutliner.h, строка 115 · prototype

```
void FAvaOutliner::PostRedo(bool bSuccess)
```

[Разбор связанной реализации](symbols-0843.md#sym-842763)

<a id="sym-842851"></a>

## FAvaOutliner::GetStatId

Plugins/VirtualProduction/Avalanche/Source/AvalancheOutliner/Private/AvaOutliner.h, строка 119 · prototype

```
TStatId FAvaOutliner::GetStatId() const
```

[Разбор связанной реализации](symbols-0843.md#sym-842764)

Комментарий исходника

```
~ Begin FTickableObjectBase
```

<a id="sym-842852"></a>

## FAvaOutliner::Tick

Plugins/VirtualProduction/Avalanche/Source/AvalancheOutliner/Private/AvaOutliner.h, строка 120 · prototype

```
void FAvaOutliner::Tick(float InDeltaTime)
```

[Разбор связанной реализации](symbols-0843.md#sym-842765)

<a id="sym-842853"></a>

## FAvaOutliner::DuplicateItems

Plugins/VirtualProduction/Avalanche/Source/AvalancheOutliner/Private/AvaOutliner.h, строка 129 · prototype

```
void FAvaOutliner::DuplicateItems(TArray<FAvaOutlinerItemPtr> InItems,FAvaOutlinerItemPtr InRelativeItem,TOptional<EItemDropZone> InRelativeDropZone)
```

[Разбор связанной реализации](symbols-0843.md#sym-842767)

Комментарий исходника

```
Creates a new set of items in the outliner based on the given template items
@param InItems the template items to use for duplication
@param InRelativeItem the existing outliner item that items should use as positional reference
@param InRelativeDropZone where to put the duplicate items with relation to InRelativeItem (above, below, onto)
```

<a id="sym-842854"></a>

## FAvaOutliner::DeleteItems

Plugins/VirtualProduction/Avalanche/Source/AvalancheOutliner/Private/AvaOutliner.h, строка 136 · prototype

```
void FAvaOutliner::DeleteItems(TArray<FAvaOutlinerItemPtr> InItems)
```

[Разбор связанной реализации](symbols-0843.md#sym-842768)

Комментарий исходника

```
Delete a set of items in the outliner by calling their custom delete handler
```

<a id="sym-842855"></a>

## FAvaOutliner::UnregisterOutlinerView

Plugins/VirtualProduction/Avalanche/Source/AvalancheOutliner/Private/AvaOutliner.h, строка 139 · prototype

```
void FAvaOutliner::UnregisterOutlinerView(int32 InOutlinerViewId)
```

[Разбор связанной реализации](symbols-0843.md#sym-842769)

Комментарий исходника

```
Unregisters the Outliner View bound to the given id
```

<a id="sym-842856"></a>

## FAvaOutliner::UpdateRecentOutlinerViews

Plugins/VirtualProduction/Avalanche/Source/AvalancheOutliner/Private/AvaOutliner.h, строка 142 · prototype

```
void FAvaOutliner::UpdateRecentOutlinerViews(int32 InOutlinerViewId)
```

[Разбор связанной реализации](symbols-0843.md#sym-842770)

Комментарий исходника

```
Sets the given Outliner View Id as the most recent Outliner View
```

<a id="sym-842857"></a>

## FAvaOutliner::GetMostRecentOutlinerView

Plugins/VirtualProduction/Avalanche/Source/AvalancheOutliner/Private/AvaOutliner.h, строка 145 · prototype

```
TSharedPtr<FAvaOutlinerView> FAvaOutliner::GetMostRecentOutlinerView() const
```

[Разбор связанной реализации](symbols-0843.md#sym-842771)

Комментарий исходника

```
Gets the outliner view that was most recently used (i.e. called FAvaOutliner::UpdateRecentOutlinerViews)
```

<a id="sym-842858"></a>

## FAvaOutliner::ForEachOutlinerView

Plugins/VirtualProduction/Avalanche/Source/AvalancheOutliner/Private/AvaOutliner.h, строка 148 · prototype

```
void FAvaOutliner::ForEachOutlinerView(const TFunction<void (const TSharedPtr<FAvaOutlinerView> & InOutlinerView)> & InPredicate) const
```

[Разбор связанной реализации](symbols-0843.md#sym-842772)

Комментарий исходника

```
Executes the given predicate for each Outliner View registered
```

<a id="sym-842859"></a>

## FAvaOutliner::NewItemAction

Plugins/VirtualProduction/Avalanche/Source/AvalancheOutliner/Private/AvaOutliner.h, строка 156 · function

```
TSharedRef<InItemActionType> FAvaOutliner::NewItemAction(InArgTypes &&...InArgs)
```

AST · строки 156–159

```
158 Возвращает MakeShared<InItemActionType>(Forward<InArgTypes>(InArgs)...)
```

<a id="sym-842860"></a>

## FAvaOutliner::EnqueueItemAction

Plugins/VirtualProduction/Avalanche/Source/AvalancheOutliner/Private/AvaOutliner.h, строка 167 · function

```
void FAvaOutliner::EnqueueItemAction(InArgTypes &&...InArgs)
```

AST · строки 167–170

```
169 Вызывает EnqueueItemActions({ NewItemAction<InItemActionType>(Forward<InArgTypes>(InArgs)...) })
```

<a id="sym-842861"></a>

## FAvaOutliner::EnqueueItemActions

Plugins/VirtualProduction/Avalanche/Source/AvalancheOutliner/Private/AvaOutliner.h, строка 173 · prototype

```
void FAvaOutliner::EnqueueItemActions(TArray<TSharedPtr<IAvaOutlinerAction>> && InItemActions)
```

[Разбор связанной реализации](symbols-0843.md#sym-842773)

Комментарий исходника

```
Adds the given actions to the Pending Action Queue
```

<a id="sym-842862"></a>

## FAvaOutliner::GetPendingItemActionCount

Plugins/VirtualProduction/Avalanche/Source/AvalancheOutliner/Private/AvaOutliner.h, строка 176 · prototype

```
int32 FAvaOutliner::GetPendingItemActionCount() const
```

[Разбор связанной реализации](symbols-0843.md#sym-842774)

Комментарий исходника

```
Returns the number of actions that been added to the queue so far before triggering a refresh
```

<a id="sym-842863"></a>

## FAvaOutliner::NeedsRefresh

Plugins/VirtualProduction/Avalanche/Source/AvalancheOutliner/Private/AvaOutliner.h, строка 179 · prototype

```
bool FAvaOutliner::NeedsRefresh() const
```

[Разбор связанной реализации](symbols-0843.md#sym-842775)

Комментарий исходника

```
Returns whether the Outliner is currently in need of a Refresh
```

<a id="sym-842864"></a>

## FAvaOutliner::FindItemColor

Plugins/VirtualProduction/Avalanche/Source/AvalancheOutliner/Private/AvaOutliner.h, строка 187 · prototype

```
TOptional<FAvaOutlinerColorPair> FAvaOutliner::FindItemColor(const FAvaOutlinerItemPtr & InItem,bool bRecurseParent=true) const
```

[Разбор связанной реализации](symbols-0843.md#sym-842776)

Комментарий исходника

```
Gets the color pair (color name, linear color) related to the Item
@param InItem the item to query
@param bRecurseParent whether to get the color of the parent (recursively) if the given item does not have a color by itself
@returns the matching color pair or unset if item is invalid or no color could be found.
```

<a id="sym-842865"></a>

## FAvaOutliner::SetItemColor

Plugins/VirtualProduction/Avalanche/Source/AvalancheOutliner/Private/AvaOutliner.h, строка 190 · prototype

```
void FAvaOutliner::SetItemColor(const FAvaOutlinerItemPtr & InItem,const FName & InColorName)
```

[Разбор связанной реализации](symbols-0843.md#sym-842777)

Комментарий исходника

```
Pairs the Item with the given color name, overriding the inherited color if different
```

<a id="sym-842866"></a>

## FAvaOutliner::RemoveItemColor

Plugins/VirtualProduction/Avalanche/Source/AvalancheOutliner/Private/AvaOutliner.h, строка 193 · prototype

```
void FAvaOutliner::RemoveItemColor(const FAvaOutlinerItemPtr & InItem)
```

[Разбор связанной реализации](symbols-0843.md#sym-842778)

Комментарий исходника

```
Removes the Color pairing of the given Item (can still have an inherited color though)
```

<a id="sym-842867"></a>

## FAvaOutliner::GetColorMap

Plugins/VirtualProduction/Avalanche/Source/AvalancheOutliner/Private/AvaOutliner.h, строка 196 · prototype

```
const TMap<FName,FLinearColor> & FAvaOutliner::GetColorMap() const
```

[Разбор связанной реализации](symbols-0843.md#sym-842779)

Комментарий исходника

```
Returns the color map from the Outliner Settings
```

<a id="sym-842868"></a>

## FAvaOutliner::NotifyItemIdChanged

Plugins/VirtualProduction/Avalanche/Source/AvalancheOutliner/Private/AvaOutliner.h, строка 202 · prototype

```
void FAvaOutliner::NotifyItemIdChanged(const FAvaOutlinerItemId & OldId,const FAvaOutlinerItemPtr & InItem)
```

[Разбор связанной реализации](symbols-0843.md#sym-842780)

Комментарий исходника

```
Replaces the Item's Id in the Item Map. This can be due to an object item changing it's object
(e.g. a bp component getting destroyed and recreated, the item should be the same but the underlying component will not be)
```

<a id="sym-842869"></a>

## FAvaOutliner::GetSelectedItems

Plugins/VirtualProduction/Avalanche/Source/AvalancheOutliner/Private/AvaOutliner.h, строка 205 · prototype

```
TArray<FAvaOutlinerItemPtr> FAvaOutliner::GetSelectedItems() const
```

[Разбор связанной реализации](symbols-0843.md#sym-842781)

Комментарий исходника

```
Returns the currently selected items in the most recent outliner view (since this list can vary between outliner views)
```

<a id="sym-842870"></a>

## FAvaOutliner::GetSelectedItemCount

Plugins/VirtualProduction/Avalanche/Source/AvalancheOutliner/Private/AvaOutliner.h, строка 208 · prototype

```
int32 FAvaOutliner::GetSelectedItemCount() const
```

[Разбор связанной реализации](symbols-0843.md#sym-842782)

Комментарий исходника

```
Returns the number of currently selected items in the most recent outliner view
```

<a id="sym-842871"></a>

## FAvaOutliner::SelectItems

Plugins/VirtualProduction/Avalanche/Source/AvalancheOutliner/Private/AvaOutliner.h, строка 215 · prototype

```
void FAvaOutliner::SelectItems(const TArray<FAvaOutlinerItemPtr> & InItems,EAvaOutlinerItemSelectionFlags InFlags=EAvaOutlinerItemSelectionFlags::SignalSelectionChange) const
```

[Разбор связанной реализации](symbols-0843.md#sym-842783)

Комментарий исходника

```
Selects the given Items on all Outliner Views
@param InItems the items to select
@param InFlags how the items should be selected (appended, notify of selections, etc)
```

<a id="sym-842872"></a>

## FAvaOutliner::ClearItemSelection

Plugins/VirtualProduction/Avalanche/Source/AvalancheOutliner/Private/AvaOutliner.h, строка 221 · prototype

```
void FAvaOutliner::ClearItemSelection(bool bSignalSelectionChange) const
```

[Разбор связанной реализации](symbols-0843.md#sym-842785)

Комментарий исходника

```
Clears the Item Selection from all Outliner Views
@param bSignalSelectionChange whether to notify the change in selection
```

<a id="sym-842873"></a>

## FAvaOutliner::FindLowestCommonAncestor

Plugins/VirtualProduction/Avalanche/Source/AvalancheOutliner/Private/AvaOutliner.h, строка 224 · prototype

```
FAvaOutlinerItemPtr FAvaOutliner::FindLowestCommonAncestor(const TArray<FAvaOutlinerItemPtr> & Items)
```

[Разбор связанной реализации](symbols-0843.md#sym-842787)

Комментарий исходника

```
Gets the closest item to all the given items while also being their common ancestor
```

<a id="sym-842874"></a>

## FAvaOutliner::MakeSceneItemFromOutlinerItem

Plugins/VirtualProduction/Avalanche/Source/AvalancheOutliner/Private/AvaOutliner.h, строка 227 · prototype

```
FAvaSceneItem FAvaOutliner::MakeSceneItemFromOutlinerItem(const FAvaOutlinerItemPtr & InItem)
```

[Разбор связанной реализации](symbols-0843.md#sym-842788)

Комментарий исходника

```
Converts the given Outliner Item to a Scene Item that can be serialized in the Scene Tree
```

<a id="sym-842875"></a>

## FAvaOutliner::SortItems

Plugins/VirtualProduction/Avalanche/Source/AvalancheOutliner/Private/AvaOutliner.h, строка 233 · prototype

```
void FAvaOutliner::SortItems(TArray<FAvaOutlinerItemPtr> & OutOutlinerItems)
```

[Разбор связанной реализации](symbols-0843.md#sym-842789)

Комментарий исходника

```
Helper function to sort the given array of items based on their ordering in the Outliner
@see FAvaOutliner::CompareOutlinerItemOrder
```

<a id="sym-842876"></a>

## FAvaOutliner::NormalizeItems

Plugins/VirtualProduction/Avalanche/Source/AvalancheOutliner/Private/AvaOutliner.h, строка 236 · prototype

```
void FAvaOutliner::NormalizeItems(TArray<FAvaOutlinerItemPtr> & InOutItems)
```

[Разбор связанной реализации](symbols-0843.md#sym-842791)

Комментарий исходника

```
Normalizes the given Items by removing selected items that have their parent item also in the selection
```

<a id="sym-842877"></a>

## FAvaOutliner::GetModeTools

Plugins/VirtualProduction/Avalanche/Source/AvalancheOutliner/Private/AvaOutliner.h, строка 239 · prototype

```
FEditorModeTools * FAvaOutliner::GetModeTools() const
```

[Разбор связанной реализации](symbols-0843.md#sym-842793)

Комментарий исходника

```
Gets the Editor Mode Tools used to handle selections
```

<a id="sym-842878"></a>

## FAvaOutliner::SyncModeToolsSelection

Plugins/VirtualProduction/Avalanche/Source/AvalancheOutliner/Private/AvaOutliner.h, строка 242 · prototype

```
void FAvaOutliner::SyncModeToolsSelection(const TArray<FAvaOutlinerItemPtr> & InSelectedItems) const
```

[Разбор связанной реализации](symbols-0843.md#sym-842794)

Комментарий исходника

```
Have the given Selected Items sync to the USelection Instances of Mode Tools
```

<a id="sym-842879"></a>

## FAvaOutliner::GetActorSceneOutlinerChildren

Plugins/VirtualProduction/Avalanche/Source/AvalancheOutliner/Private/AvaOutliner.h, строка 245 · prototype

```
TArray<TWeakObjectPtr<AActor>> FAvaOutliner::GetActorSceneOutlinerChildren(AActor * InParentActor) const
```

[Разбор связанной реализации](symbols-0843.md#sym-842800)

Комментарий исходника

```
Gets all the Actors that have as their AActor::GetSceneOutlinerParent the given InParentActor
```

<a id="sym-842880"></a>

## FAvaOutliner::OnActorSpawned

Plugins/VirtualProduction/Avalanche/Source/AvalancheOutliner/Private/AvaOutliner.h, строка 248 · prototype

```
void FAvaOutliner::OnActorSpawned(AActor * InActor)
```

[Разбор связанной реализации](symbols-0843.md#sym-842801)

Комментарий исходника

```
Tries to add the new Actor to the Outliner if not added already and if the Outliner allows the given actor to be added
```

<a id="sym-842881"></a>

## FAvaOutliner::OnActorDestroyed

Plugins/VirtualProduction/Avalanche/Source/AvalancheOutliner/Private/AvaOutliner.h, строка 251 · prototype

```
void FAvaOutliner::OnActorDestroyed(AActor * InActor)
```

[Разбор связанной реализации](symbols-0843.md#sym-842802)

Комментарий исходника

```
Called when an Actor has been destroyed. This enqueues the Removal the Actor Item to the Pending Action Queue
```

<a id="sym-842882"></a>

## FAvaOutliner::OnActorAttachmentChanged

Plugins/VirtualProduction/Avalanche/Source/AvalancheOutliner/Private/AvaOutliner.h, строка 254 · prototype

```
void FAvaOutliner::OnActorAttachmentChanged(AActor * InActor,const AActor * InParent,bool bAttach)
```

[Разбор связанной реализации](symbols-0843.md#sym-842803)

Комментарий исходника

```
Called when an Actor's attachment has changed. This triggers a refresh
```

<a id="sym-842883"></a>

## FAvaOutliner::OnObjectsReplaced

Plugins/VirtualProduction/Avalanche/Source/AvalancheOutliner/Private/AvaOutliner.h, строка 257 · prototype

```
void FAvaOutliner::OnObjectsReplaced(const TMap<UObject *,UObject * > & InReplacementMap)
```

[Разбор связанной реализации](symbols-0843.md#sym-842804)

Комментарий исходника

```
Called when the engine replaces an object. A common example is when a BP Component is destroyed, and replaced
```

<a id="sym-842884"></a>

## FAvaOutliner::OnActorReplaced

Plugins/VirtualProduction/Avalanche/Source/AvalancheOutliner/Private/AvaOutliner.h, строка 260 · prototype

```
void FAvaOutliner::OnActorReplaced(AActor * InOldActor,AActor * InNewActor)
```

[Разбор связанной реализации](symbols-0843.md#sym-842807)

Комментарий исходника

```
Called when the engine replaces an Actor
```

<a id="sym-842885"></a>

## FAvaOutliner::SetOutlinerModified

Plugins/VirtualProduction/Avalanche/Source/AvalancheOutliner/Private/AvaOutliner.h, строка 263 · prototype

```
void FAvaOutliner::SetOutlinerModified()
```

[Разбор связанной реализации](symbols-0843.md#sym-842808)

Комментарий исходника

```
Marks the Outliner dirty. This triggers IAvaOutlinerProvider::OnOutlinerModified on next tick
```

<a id="sym-842886"></a>

## FAvaOutliner::QueueActorHierarchyChange

Plugins/VirtualProduction/Avalanche/Source/AvalancheOutliner/Private/AvaOutliner.h, строка 265 · prototype

```
void FAvaOutliner::QueueActorHierarchyChange(AActor * InActor,const AActor * InParentActor,EAvaOutlinerHierarchyChangeType InChangeType)
```

[Разбор связанной реализации](symbols-0843.md#sym-842809)

<a id="sym-842887"></a>

## FAvaOutliner::BindWorldDelegates

Plugins/VirtualProduction/Avalanche/Source/AvalancheOutliner/Private/AvaOutliner.h, строка 269 · prototype

```
void FAvaOutliner::BindWorldDelegates(UWorld * InWorld)
```

[Разбор связанной реализации](symbols-0843.md#sym-842810)

Комментарий исходника

```
Binds a given worlds delegates to the outliner, unbinding the previous bound world's
```

<a id="sym-842888"></a>

## FAvaOutliner::UnbindWorldDelegates

Plugins/VirtualProduction/Avalanche/Source/AvalancheOutliner/Private/AvaOutliner.h, строка 271 · prototype

```
void FAvaOutliner::UnbindWorldDelegates()
```

[Разбор связанной реализации](symbols-0843.md#sym-842811)

Комментарий исходника

```
Unbinds the last bound world's delegates from outliner
```

<a id="sym-842889"></a>

## FAvaOutliner::AddItem

Plugins/VirtualProduction/Avalanche/Source/AvalancheOutliner/Private/AvaOutliner.h, строка 273 · prototype

```
void FAvaOutliner::AddItem(const FAvaOutlinerItemPtr & InItem)
```

[Разбор связанной реализации](symbols-0843.md#sym-842812)

<a id="sym-842890"></a>

## FAvaOutliner::RemoveItem

Plugins/VirtualProduction/Avalanche/Source/AvalancheOutliner/Private/AvaOutliner.h, строка 274 · prototype

```
void FAvaOutliner::RemoveItem(const FAvaOutlinerItemId & InItemId)
```

[Разбор связанной реализации](symbols-0843.md#sym-842813)

<a id="sym-842891"></a>

## FAvaOutliner::ForEachItem

Plugins/VirtualProduction/Avalanche/Source/AvalancheOutliner/Private/AvaOutliner.h, строка 275 · prototype

```
void FAvaOutliner::ForEachItem(TFunctionRef<void (const FAvaOutlinerItemPtr &)> InFunc)
```

[Разбор связанной реализации](symbols-0843.md#sym-842814)

<a id="sym-842892"></a>

## FAvaOutlinerCommands::RegisterCommands

Plugins/VirtualProduction/Avalanche/Source/AvalancheOutliner/Private/AvaOutlinerCommands.cpp, строка 7 · function

```
void FAvaOutlinerCommands::RegisterCommands()
```

AST · строки 7–80

```
9 Вызывает UI_COMMAND(SelectAllChildren , "Select All Children" , "Selects all the children (recursively) of each selection" , EUserInterfaceActionType::Button , FInputChord())
15 Вызывает UI_COMMAND(SelectImmediateChildren , "Select Immediate Children" , "Selects only the immediate children of each selection" , EUserInterfaceActionType::Button , FInputChord())
21 Вызывает UI_COMMAND(SelectParent , "Select Parent" , "Selects the parent item of each selection" , EUserInterfaceActionType::Button , FInputChord(EModifierKey::Shift, EKeys::Left))
27 Вызывает UI_COMMAND(SelectFirstChild , "Select First Child" , "Selects the first child item of each selection" , EUserInterfaceActionType::Button , FInputChord(EModifierKey::Shift, EKeys::Right))
33 Вызывает UI_COMMAND(SelectPreviousSibling , "Select Previous Sibling" , "Selects the previous sibling of each selection" , EUserInterfaceActionType::Button , FInputChord(EModifierKey::Shift, EKeys::Up))
39 Вызывает UI_COMMAND(SelectNextSibling , "Select Next Sibling" , "Selects the next sibling item of each selection" , EUserInterfaceActionType::Button , FInputChord(EModifierKey::Shift, EKeys::Down))
45 Вызывает UI_COMMAND(ExpandAll , "Expand All" , "Expands all items in outliner" , EUserInterfaceActionType::Button , FInputChord(EModifierKey::Control | EModifierKey::Shift, EKeys::RightBracket))
51 Вызывает UI_COMMAND(CollapseAll , "Collapse All" , "Collapses all items in outliner" , EUserInterfaceActionType::Button , FInputChord(EModifierKey::Control | EModifierKey::Shift, EKeys::LeftBracket))
57 Вызывает UI_COMMAND(ScrollNextSelectionIntoView , "Scroll to Next" , "Scrolls the next selection into view" , EUserInterfaceActionType::Button , FInputChord(EModifierKey::Alt, EKeys::N))
63 Вызывает UI_COMMAND(ToggleMutedHierarchy , "Muted Hierarchy" , "Show the parent of the shown items, even if the parents are filtered out" , EUserInterfaceActionType::ToggleButton , FInputChord())
69 Вызывает UI_COMMAND(ToggleAutoExpandToSelection , "Auto Expand to Selection" , "Auto expand the hierarchy to show the item when selected" , EUserInterfaceActionType::ToggleButton , FInputChord())
75 Вызывает UI_COMMAND(Refresh , "Refresh" , "Refreshes the outliner view" , EUserInterfaceActionType::Button , FInputChord(EKeys::F5))
```

<a id="sym-842893"></a>

## FAvaOutlinerCommands::FAvaOutlinerCommands

Plugins/VirtualProduction/Avalanche/Source/AvalancheOutliner/Private/AvaOutlinerCommands.h, строка 14 · function

```
FAvaOutlinerCommands::FAvaOutlinerCommands()
```

AST · строки 14–20

```
15 Инициализирует — : TCommands<FAvaOutlinerCommands>(TEXT("AvaOutliner") , LOCTEXT("MotionDesignOutliner", "Motion Design Outliner") , NAME_None , FAppStyle::GetAppStyleSetName())
19 Пустое тело функции.
```

<a id="sym-842894"></a>

## FAvaOutlinerCommands::RegisterCommands

Plugins/VirtualProduction/Avalanche/Source/AvalancheOutliner/Private/AvaOutlinerCommands.h, строка 22 · prototype

```
void FAvaOutlinerCommands::RegisterCommands()
```

[Разбор связанной реализации](symbols-0843.md#sym-842892)

<a id="sym-842895"></a>

## FAvaOutlinerModule::StartupModule

Plugins/VirtualProduction/Avalanche/Source/AvalancheOutliner/Private/AvaOutlinerModule.cpp, строка 22 · function

```
void FAvaOutlinerModule::StartupModule()
```

AST · строки 22–31

```
24 Вызывает FAvaOutlinerStyle::Get()
25 Вызывает FAvaOutlinerCommands::Register()
26 Вызывает ItemProxyRegistry.RegisterItemProxyWithDefaultFactory<FAvaOutlinerMaterialProxy, 10>()
27 Вызывает ItemProxyRegistry.RegisterItemProxyWithDefaultFactory<FAvaOutlinerComponentProxy, 20>()
29 Вызывает RegisterFilterExpressionFactories()
30 Вызывает RegisterFilterSuggestionFactories()
```

<a id="sym-842896"></a>

## FAvaOutlinerModule::ShutdownModule

Plugins/VirtualProduction/Avalanche/Source/AvalancheOutliner/Private/AvaOutlinerModule.cpp, строка 33 · function

```
void FAvaOutlinerModule::ShutdownModule()
```

Передаёт управление FAvaOutlinerCommands::Unregister без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 33–36

```
35 Вызывает FAvaOutlinerCommands::Unregister()
```

<a id="sym-842897"></a>

## FAvaOutlinerModule::CanFilterSupportComparisonOperation

Plugins/VirtualProduction/Avalanche/Source/AvalancheOutliner/Private/AvaOutlinerModule.cpp, строка 38 · function

```
bool FAvaOutlinerModule::CanFilterSupportComparisonOperation(const FName & InFilterKey,const ETextFilterComparisonOperation InOperation) const
```

AST · строки 38–45

```
40 Если (const TSharedPtr<IAvaFilterExpressionFactory>* FilterExpressionFactory = FilterExpressionFactories.Find(InFilterKey))
42   Возвращает FilterExpressionFactory->Get()->SupportsComparisonOperation(InOperation)
44 Возвращает false
```

<a id="sym-842898"></a>

## FAvaOutlinerModule::FilterExpression

Plugins/VirtualProduction/Avalanche/Source/AvalancheOutliner/Private/AvaOutlinerModule.cpp, строка 47 · function

```
bool FAvaOutlinerModule::FilterExpression(const FName & InFilterKey,const IAvaOutlinerItem & InItem,const FAvaTextFilterArgs & InArgs) const
```

AST · строки 47–54

```
49 Если (const TSharedPtr<IAvaFilterExpressionFactory>* FilterExpressionFactory = FilterExpressionFactories.Find(InFilterKey))
51   Возвращает FilterExpressionFactory->Get()->FilterExpression(InItem, InArgs)
53 Возвращает false
```

<a id="sym-842899"></a>

## FAvaOutlinerModule::GetSuggestions

Plugins/VirtualProduction/Avalanche/Source/AvalancheOutliner/Private/AvaOutlinerModule.cpp, строка 56 · function

```
TArray<TSharedPtr<IAvaFilterSuggestionFactory>> FAvaOutlinerModule::GetSuggestions(const EAvaFilterSuggestionType & InSuggestionType) const
```

AST · строки 56–69

```
58 Объявляет — TArray<TSharedPtr<IAvaFilterSuggestionFactory>> OutArray;
60 Перебор — for (const TPair<FName, TSharedPtr<IAvaFilterSuggestionFactory>>& Suggestion : FilterSuggestionsFactories)
62   Если ((Suggestion.Value->GetSuggestionType() & InSuggestionType) != EAvaFilterSuggestionType::None)
64     Вызывает OutArray.Add(Suggestion.Value)
68 Возвращает OutArray
```

<a id="sym-842900"></a>

## FAvaOutlinerModule::FindOverrideIcon

Plugins/VirtualProduction/Avalanche/Source/AvalancheOutliner/Private/AvaOutlinerModule.cpp, строка 71 · function

```
FSlateIcon FAvaOutlinerModule::FindOverrideIcon(TSharedPtr<const FAvaOutlinerItem> InItem) const
```

AST · строки 71–83

```
73 Если (InItem.IsValid())
75   Объявляет — const TSharedPtr<IAvaOutlinerIconCustomization> CustomizationToUse = GetCustomizationForItem(InItem);
77   Если (CustomizationToUse.IsValid())
79     Возвращает CustomizationToUse->GetOverrideIcon(InItem)
82 Возвращает FSlateIcon()
```

<a id="sym-842901"></a>

## FAvaOutlinerModule::UnregisterOverriddenIcon_Internal

Plugins/VirtualProduction/Avalanche/Source/AvalancheOutliner/Private/AvaOutlinerModule.cpp, строка 85 · function

```
void FAvaOutlinerModule::UnregisterOverriddenIcon_Internal(const FAvaTypeId & InItemTypeId,const FName & InSpecializationIdentifier)
```

AST · строки 85–92

```
87 Объявляет — FIconCustomizationKey Key;
88 Записывает в Key.ItemTypeId значение InItemTypeId
89 Записывает в Key.CustomizationSpecializationIdentifier значение InSpecializationIdentifier
91 Вызывает IconRegistry.Remove(Key)
```

<a id="sym-842902"></a>

## FAvaOutlinerModule::RegisterOverridenIcon_Internal

Plugins/VirtualProduction/Avalanche/Source/AvalancheOutliner/Private/AvaOutlinerModule.cpp, строка 94 · function

```
void FAvaOutlinerModule::RegisterOverridenIcon_Internal(const FAvaTypeId & InItemTypeId,const TSharedRef<IAvaOutlinerIconCustomization> & InAvaOutlinerIconCustomization)
```

AST · строки 94–104

```
96 Объявляет — FIconCustomizationKey Key;
97 Записывает в Key.ItemTypeId значение InItemTypeId
98 Записывает в Key.CustomizationSpecializationIdentifier значение InAvaOutlinerIconCustomization->GetOutlinerItemIdentifier()
100 Если (!IconRegistry.Contains(Key))
102   Вызывает IconRegistry.Add(Key, InAvaOutlinerIconCustomization)
```

<a id="sym-842903"></a>

## FAvaOutlinerModule::RegisterFilterExpressionFactory_Internal

Plugins/VirtualProduction/Avalanche/Source/AvalancheOutliner/Private/AvaOutlinerModule.cpp, строка 106 · function

```
void FAvaOutlinerModule::RegisterFilterExpressionFactory_Internal(const TSharedRef<IAvaFilterExpressionFactory> & InFilterExpressionFactory)
```

AST · строки 106–112

```
108 Если (!FilterExpressionFactories.Contains(InFilterExpressionFactory->GetFilterIdentifier()))
110   Вызывает FilterExpressionFactories.Add(InFilterExpressionFactory->GetFilterIdentifier(), InFilterExpressionFactory)
```

<a id="sym-842904"></a>

## FAvaOutlinerModule::RegisterFilterSuggestionFactory_Internal

Plugins/VirtualProduction/Avalanche/Source/AvalancheOutliner/Private/AvaOutlinerModule.cpp, строка 114 · function

```
void FAvaOutlinerModule::RegisterFilterSuggestionFactory_Internal(const TSharedRef<IAvaFilterSuggestionFactory> & InFilterSuggestionFactory)
```

AST · строки 114–120

```
116 Если (!FilterSuggestionsFactories.Contains(InFilterSuggestionFactory->GetSuggestionIdentifier()))
118   Вызывает FilterSuggestionsFactories.Add(InFilterSuggestionFactory->GetSuggestionIdentifier(), InFilterSuggestionFactory)
```

<a id="sym-842905"></a>

## FAvaOutlinerModule::GetCustomizationForItem

Plugins/VirtualProduction/Avalanche/Source/AvalancheOutliner/Private/AvaOutlinerModule.cpp, строка 122 · function

```
TSharedPtr<IAvaOutlinerIconCustomization> FAvaOutlinerModule::GetCustomizationForItem(const TSharedPtr<const FAvaOutlinerItem> & InItem) const
```

AST · строки 122–134

```
125 Перебор — for (const TPair<FIconCustomizationKey, TSharedPtr<IAvaOutlinerIconCustomization>>& IconCustomization : IconRegistry)
127   Если (IconCustomization.Key.ItemTypeId == InItem->GetTypeId() && IconCustomization.Value->HasOverrideIcon(InItem))
129     Возвращает IconCustomization.Value
133 Возвращает nullptr
```

<a id="sym-842906"></a>

## FAvaOutlinerModule::RegisterFilterExpressionFactories

Plugins/VirtualProduction/Avalanche/Source/AvalancheOutliner/Private/AvaOutlinerModule.cpp, строка 136 · function

```
void FAvaOutlinerModule::RegisterFilterExpressionFactories()
```

AST · строки 136–142

```
138 Вызывает RegisterFilterExpressionFactory<FAvaFilterNameExpressionFactory>()
139 Вызывает RegisterFilterExpressionFactory<FAvaFilterTypeExpressionFactory>()
140 Вызывает RegisterFilterExpressionFactory<FAvaFilterTagExpressionFactory>()
141 Вызывает RegisterFilterExpressionFactory<FAvaFilterColorExpressionFactory>()
```

<a id="sym-842907"></a>

## FAvaOutlinerModule::RegisterFilterSuggestionFactories

Plugins/VirtualProduction/Avalanche/Source/AvalancheOutliner/Private/AvaOutlinerModule.cpp, строка 144 · function

```
void FAvaOutlinerModule::RegisterFilterSuggestionFactories()
```

AST · строки 144–150

```
146 Вызывает RegisterFilterSuggestionFactory<FAvaFilterNameSuggestionFactory>()
147 Вызывает RegisterFilterSuggestionFactory<FAvaFilterTypeSuggestionFactory>()
148 Вызывает RegisterFilterSuggestionFactory<FAvaFilterTagSuggestionFactory>()
149 Вызывает RegisterFilterSuggestionFactory<FAvaFilterColorSuggestionFactory>()
```

<a id="sym-842908"></a>

## FAvaOutlinerModule::Get

Plugins/VirtualProduction/Avalanche/Source/AvalancheOutliner/Private/AvaOutlinerModule.h, строка 15 · function

```
FAvaOutlinerModule & FAvaOutlinerModule::Get()
```

Границы Ctags · строки 15–18

```
17 Возвращает FModuleManager::LoadModuleChecked<FAvaOutlinerModule>(TEXT("AvalancheOutliner"))
```

<a id="sym-842909"></a>

## FAvaOutlinerModule::StartupModule

Plugins/VirtualProduction/Avalanche/Source/AvalancheOutliner/Private/AvaOutlinerModule.h, строка 21 · prototype

```
void FAvaOutlinerModule::StartupModule()
```

[Разбор связанной реализации](symbols-0843.md#sym-842895)

Комментарий исходника

```
~ Begin IModuleInterface
```

<a id="sym-842910"></a>

## FAvaOutlinerModule::ShutdownModule

Plugins/VirtualProduction/Avalanche/Source/AvalancheOutliner/Private/AvaOutlinerModule.h, строка 22 · prototype

```
void FAvaOutlinerModule::ShutdownModule()
```

[Разбор связанной реализации](symbols-0843.md#sym-842896)

<a id="sym-842911"></a>

## FAvaOutlinerModule::GetOnExtendOutlinerItemContextMenu

Plugins/VirtualProduction/Avalanche/Source/AvalancheOutliner/Private/AvaOutlinerModule.h, строка 26 · function

```
FOnExtendOutlinerToolMenu & FAvaOutlinerModule::GetOnExtendOutlinerItemContextMenu()
```

Границы Ctags · строки 26–26

```
26 Возвращает OnExtendOutlinerItemContextMenu
```

<a id="sym-842912"></a>

## FAvaOutlinerModule::GetItemProxyRegistry

Plugins/VirtualProduction/Avalanche/Source/AvalancheOutliner/Private/AvaOutlinerModule.h, строка 27 · function

```
FAvaOutlinerItemProxyRegistry & FAvaOutlinerModule::GetItemProxyRegistry()
```

Границы Ctags · строки 27–27

```
27 Возвращает ItemProxyRegistry
```

<a id="sym-842913"></a>

## FAvaOutlinerModule::GetOnExtendItemProxiesForItem

Plugins/VirtualProduction/Avalanche/Source/AvalancheOutliner/Private/AvaOutlinerModule.h, строка 28 · function

```
FOnExtendItemProxiesForItem & FAvaOutlinerModule::GetOnExtendItemProxiesForItem()
```

Границы Ctags · строки 28–28

```
28 Возвращает OnGetItemProxiesForItem
```

<a id="sym-842914"></a>

## FAvaOutlinerModule::RegisterFilterExpressionFactory

Plugins/VirtualProduction/Avalanche/Source/AvalancheOutliner/Private/AvaOutlinerModule.h, строка 39 · function

```
void FAvaOutlinerModule::RegisterFilterExpressionFactory(InArgsType &&...InArgs)
```

AST · строки 39–42

```
41 Вызывает RegisterFilterExpressionFactory_Internal(IAvaFilterExpressionFactory::MakeInstance<InFilterExpressionFactoryType>(Forward<InArgsType>(InArgs)...))
```

<a id="sym-842915"></a>

## FAvaOutlinerModule::RegisterFilterSuggestionFactory

Plugins/VirtualProduction/Avalanche/Source/AvalancheOutliner/Private/AvaOutlinerModule.h, строка 52 · function

```
void FAvaOutlinerModule::RegisterFilterSuggestionFactory(InArgsType &&...InArgs)
```

AST · строки 52–55

```
54 Вызывает RegisterFilterSuggestionFactory_Internal(IAvaFilterSuggestionFactory::MakeInstance<InSuggestionFactoryType>(Forward<InArgsType>(InArgs)...))
```

<a id="sym-842916"></a>

## FAvaOutlinerModule::CanFilterSupportComparisonOperation

Plugins/VirtualProduction/Avalanche/Source/AvalancheOutliner/Private/AvaOutlinerModule.h, строка 63 · prototype

```
bool FAvaOutlinerModule::CanFilterSupportComparisonOperation(const FName & InFilterKey,const ETextFilterComparisonOperation InOperation) const
```

[Разбор связанной реализации](symbols-0843.md#sym-842897)

Комментарий исходника

```
Check if current filter expression factory support the comparison operation
@param InFilterKey Filter key to get the filter expression factory needed
@param InOperation Operation to check if supported
@return True if operation is supported, False otherwise
```

<a id="sym-842917"></a>

## FAvaOutlinerModule::FilterExpression

Plugins/VirtualProduction/Avalanche/Source/AvalancheOutliner/Private/AvaOutlinerModule.h, строка 72 · prototype

```
bool FAvaOutlinerModule::FilterExpression(const FName & InFilterKey,const IAvaOutlinerItem & InItem,const FAvaTextFilterArgs & InArgs) const
```

[Разбор связанной реализации](symbols-0843.md#sym-842898)

Комментарий исходника

```
Evaluate the expression and return the result 
@param InFilterKey Filter Key to get the Factory
@param InItem Item that is currently checked
@param InArgs Args to evaluate the expression see FAvaTextFilterArgs for more information
@return True if the expression evaluated to True, False otherwise
```

<a id="sym-842918"></a>

## FAvaOutlinerModule::GetSuggestions

Plugins/VirtualProduction/Avalanche/Source/AvalancheOutliner/Private/AvaOutlinerModule.h, строка 79 · prototype

```
TArray<TSharedPtr<IAvaFilterSuggestionFactory>> FAvaOutlinerModule::GetSuggestions(const EAvaFilterSuggestionType & InSuggestionType) const
```

[Разбор связанной реализации](symbols-0843.md#sym-842899)

Комментарий исходника

```
Get all suggestions with the given type (Generic/ItemBased/All)
@param InSuggestionType Type of suggestion to get, see EFilterSuggestionType for more information
@return An Array containing all suggestions of the given type
```

<a id="sym-842919"></a>

## FAvaOutlinerModule::FindOverrideIcon

Plugins/VirtualProduction/Avalanche/Source/AvalancheOutliner/Private/AvaOutlinerModule.h, строка 86 · prototype

```
FSlateIcon FAvaOutlinerModule::FindOverrideIcon(TSharedPtr<const FAvaOutlinerItem> InItem) const
```

[Разбор связанной реализации](symbols-0843.md#sym-842900)

Комментарий исходника

```
Get the custom icon for the item if a customization for it exist
@param InItem The item to search the icon for
@return The custom icon for the item if a customization is found, FSlateIcon() otherwise
```

<a id="sym-842920"></a>

## FAvaOutlinerModule::UnregisterOverriddenIcon_Internal

Plugins/VirtualProduction/Avalanche/Source/AvalancheOutliner/Private/AvaOutlinerModule.h, строка 90 · prototype

```
void FAvaOutlinerModule::UnregisterOverriddenIcon_Internal(const FAvaTypeId & InItemTypeId,const FName & InSpecializationIdentifier)
```

[Разбор связанной реализации](symbols-0843.md#sym-842901)

Комментарий исходника

```
~ Begin IAvaOutlinerModule
```

<a id="sym-842921"></a>

## FAvaOutlinerModule::RegisterOverridenIcon_Internal

Plugins/VirtualProduction/Avalanche/Source/AvalancheOutliner/Private/AvaOutlinerModule.h, строка 91 · prototype

```
void FAvaOutlinerModule::RegisterOverridenIcon_Internal(const FAvaTypeId & InItemTypeId,const TSharedRef<IAvaOutlinerIconCustomization> & InAvaOutlinerIconCustomization)
```

[Разбор связанной реализации](symbols-0843.md#sym-842902)

<a id="sym-842922"></a>

## FAvaOutlinerModule::RegisterFilterExpressionFactory_Internal

Plugins/VirtualProduction/Avalanche/Source/AvalancheOutliner/Private/AvaOutlinerModule.h, строка 99 · prototype

```
void FAvaOutlinerModule::RegisterFilterExpressionFactory_Internal(const TSharedRef<IAvaFilterExpressionFactory> & InFilterExpressionFactory)
```

[Разбор связанной реализации](symbols-0843.md#sym-842903)

Комментарий исходника

```
Adds the given factory to the Map containing all of them if not already added.
@param InFilterExpressionFactory Filter expression factory to register.
```

<a id="sym-842923"></a>

## FAvaOutlinerModule::RegisterFilterSuggestionFactory_Internal

Plugins/VirtualProduction/Avalanche/Source/AvalancheOutliner/Private/AvaOutlinerModule.h, строка 105 · prototype

```
void FAvaOutlinerModule::RegisterFilterSuggestionFactory_Internal(const TSharedRef<IAvaFilterSuggestionFactory> & InFilterSuggestionFactory)
```

[Разбор связанной реализации](symbols-0843.md#sym-842904)

Комментарий исходника

```
Adds the given factory to the Map containing all of them if not already added.
@param InFilterSuggestionFactory Filter suggestion factory to register.
```

<a id="sym-842924"></a>

## FAvaOutlinerModule::GetCustomizationForItem

Plugins/VirtualProduction/Avalanche/Source/AvalancheOutliner/Private/AvaOutlinerModule.h, строка 112 · prototype

```
TSharedPtr<IAvaOutlinerIconCustomization> FAvaOutlinerModule::GetCustomizationForItem(const TSharedPtr<const FAvaOutlinerItem> & InItem) const
```

[Разбор связанной реализации](symbols-0843.md#sym-842905)

Комментарий исходника

```
Get the customization for the given item if any
@param InItem Item to search the customization for
@return The customization for the item if any, nullptr otherwise
```

<a id="sym-842925"></a>

## FAvaOutlinerModule::RegisterFilterExpressionFactories

Plugins/VirtualProduction/Avalanche/Source/AvalancheOutliner/Private/AvaOutlinerModule.h, строка 117 · prototype

```
void FAvaOutlinerModule::RegisterFilterExpressionFactories()
```

[Разбор связанной реализации](symbols-0843.md#sym-842906)

Комментарий исходника

```
Registers default filter expression factories.
```

<a id="sym-842926"></a>

## FAvaOutlinerModule::RegisterFilterSuggestionFactories

Plugins/VirtualProduction/Avalanche/Source/AvalancheOutliner/Private/AvaOutlinerModule.h, строка 122 · prototype

```
void FAvaOutlinerModule::RegisterFilterSuggestionFactories()
```

[Разбор связанной реализации](symbols-0843.md#sym-842907)

Комментарий исходника

```
Registers default filter suggestion factories.
```

<a id="sym-842927"></a>

## FAvaOutlinerModule::FIconCustomizationKey::operator ==

Plugins/VirtualProduction/Avalanche/Source/AvalancheOutliner/Private/AvaOutlinerModule.h, строка 150 · function

```
bool FAvaOutlinerModule::FIconCustomizationKey::operator ==(const FIconCustomizationKey & InOther) const
```

AST · строки 150–154

```
152 Возвращает ItemTypeId == InOther.ItemTypeId && CustomizationSpecializationIdentifier == InOther.CustomizationSpecializationIdentifier
```

<a id="sym-842928"></a>

## FAvaOutlinerModule::GetTypeHash

Plugins/VirtualProduction/Avalanche/Source/AvalancheOutliner/Private/AvaOutlinerModule.h, строка 156 · function

```
uint32 FAvaOutlinerModule::GetTypeHash(FIconCustomizationKey const & InCustomizationKey)
```

AST · строки 156–160

```
158 Возвращает HashCombine(GetTypeHash(InCustomizationKey.ItemTypeId) , GetTypeHash(InCustomizationKey.CustomizationSpecializationIdentifier))
```

<a id="sym-842929"></a>

## UAvaOutlinerSettings::UAvaOutlinerSettings

Plugins/VirtualProduction/Avalanche/Source/AvalancheOutliner/Private/AvaOutlinerSettings.cpp, строка 7 · function

```
UAvaOutlinerSettings::UAvaOutlinerSettings()
```

AST · строки 7–28

```
9 Записывает в CategoryName значение TEXT("Motion Design")
10 Записывает в SectionName значение TEXT("Outliner")
13 Записывает в ItemProxyViewMode значение static_cast<int32>(EAvaOutlinerItemViewMode::None)
14 Записывает в ItemDefaultViewMode значение static_cast<int32>(EAvaOutlinerItemViewMode::HorizontalItemList)
17 Вызывает ItemColorMap.Emplace(TEXT("Blue"), FStyleColors::AccentBlue.GetSpecifiedColor())
18 Вызывает ItemColorMap.Emplace(TEXT("Purple"), FStyleColors::AccentPurple.GetSpecifiedColor())
19 Вызывает ItemColorMap.Emplace(TEXT("Pink"), FStyleColors::AccentPink.GetSpecifiedColor())
20 Вызывает ItemColorMap.Emplace(TEXT("Red"), FStyleColors::AccentRed.GetSpecifiedColor())
21 Вызывает ItemColorMap.Emplace(TEXT("Orange"), FStyleColors::AccentOrange.GetSpecifiedColor())
22 Вызывает ItemColorMap.Emplace(TEXT("Yellow"), FStyleColors::AccentYellow.GetSpecifiedColor())
23 Вызывает ItemColorMap.Emplace(TEXT("Green"), FStyleColors::AccentGreen.GetSpecifiedColor())
24 Вызывает ItemColorMap.Emplace(TEXT("Brown"), FStyleColors::AccentBrown.GetSpecifiedColor())
25 Вызывает ItemColorMap.Emplace(TEXT("Black"), FStyleColors::AccentBlack.GetSpecifiedColor())
26 Вызывает ItemColorMap.Emplace(TEXT("Gray"), FStyleColors::AccentGray.GetSpecifiedColor())
27 Вызывает ItemColorMap.Emplace(TEXT("White"), FStyleColors::AccentWhite.GetSpecifiedColor())
```

<a id="sym-842930"></a>

## UAvaOutlinerSettings::Get

Plugins/VirtualProduction/Avalanche/Source/AvalancheOutliner/Private/AvaOutlinerSettings.cpp, строка 30 · function

```
UAvaOutlinerSettings * UAvaOutlinerSettings::Get()
```

AST · строки 30–40

```
32 Объявляет — UAvaOutlinerSettings* DefaultSettings = GetMutableDefault<UAvaOutlinerSettings>();
33 Объявляет — static bool bInitialized = false;
34 Если (!bInitialized)
36   Записывает в bInitialized значение true
37   Вызывает DefaultSettings->SetFlags(RF_Transactional)
39 Возвращает DefaultSettings
```

<a id="sym-842931"></a>

## UAvaOutlinerSettings::GetCustomItemTypeFiltersName

Plugins/VirtualProduction/Avalanche/Source/AvalancheOutliner/Private/AvaOutlinerSettings.cpp, строка 42 · function

```
FName UAvaOutlinerSettings::GetCustomItemTypeFiltersName()
```

Возвращает результат GET_MEMBER_NAME_CHECKED с аргументами UAvaOutlinerSettings, CustomItemTypeFilters. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 42–45

```
44 Возвращает GET_MEMBER_NAME_CHECKED(UAvaOutlinerSettings, CustomItemTypeFilters)
```

<a id="sym-842932"></a>

## UAvaOutlinerSettings::AddCustomItemTypeFilter

Plugins/VirtualProduction/Avalanche/Source/AvalancheOutliner/Private/AvaOutlinerSettings.cpp, строка 47 · function

```
bool UAvaOutlinerSettings::AddCustomItemTypeFilter(FName InKey,FAvaOutlinerItemTypeFilterData & InFilter)
```

AST · строки 47–56

```
49 Если (CustomItemTypeFilters.Contains(InKey))
51   Возвращает false
54 Вызывает CustomItemTypeFilters.Add(InKey, InFilter)
55 Возвращает true
```

<a id="sym-842933"></a>

## UAvaOutlinerSettings::PostInitProperties

Plugins/VirtualProduction/Avalanche/Source/AvalancheOutliner/Private/AvaOutlinerSettings.cpp, строка 58 · function

```
void UAvaOutlinerSettings::PostInitProperties()
```

AST · строки 58–62

```
60 Вызывает Super::PostInitProperties()
61 Вызывает HideItemColorMapAlphaChannel()
```

<a id="sym-842934"></a>

## UAvaOutlinerSettings::PostEditChangeProperty

Plugins/VirtualProduction/Avalanche/Source/AvalancheOutliner/Private/AvaOutlinerSettings.cpp, строка 64 · function

```
void UAvaOutlinerSettings::PostEditChangeProperty(FPropertyChangedEvent & PropertyChangedEvent)
```

AST · строки 64–75

```
66 Вызывает Super::PostEditChangeProperty(PropertyChangedEvent)
67 Если (PropertyChangedEvent.GetPropertyName() == GET_MEMBER_NAME_CHECKED(UAvaOutlinerSettings, ItemColorMap))
70   Перебор — for (TPair<FName, FLinearColor>& Pair : ItemColorMap)
72     Записывает в Pair.Value.A значение 1.f
```

<a id="sym-842935"></a>

## UAvaOutlinerSettings::HideItemColorMapAlphaChannel

Plugins/VirtualProduction/Avalanche/Source/AvalancheOutliner/Private/AvaOutlinerSettings.cpp, строка 77 · function

```
void UAvaOutlinerSettings::HideItemColorMapAlphaChannel() const
```

AST · строки 77–93

```
79 Объявляет — const FMapProperty* ItemColorMapProperty = nullptr;
80 Цикл — for (TFieldIterator<FProperty> PropertyIt(StaticClass()); PropertyIt; ++PropertyIt)
82   Объявляет — FProperty* const Property = CastField<FProperty>(*PropertyIt);
83   Если (Property->IsA<FMapProperty>() && Property->GetFName() == GET_MEMBER_NAME_CHECKED(UAvaOutlinerSettings, ItemColorMap))
85     Записывает в ItemColorMapProperty значение CastField<FMapProperty>(Property)
86     Выходит из ближайшего цикла или switch — break;
89 Если (ItemColorMapProperty && ItemColorMapProperty->ValueProp)
91   Вызывает ItemColorMapProperty->ValueProp->SetMetaData(TEXT("HideAlphaChannel"), TEXT("true"))
```

<a id="sym-842936"></a>

## UAvaOutlinerSettings::UAvaOutlinerSettings

Plugins/VirtualProduction/Avalanche/Source/AvalancheOutliner/Private/AvaOutlinerSettings.h, строка 15 · prototype

```
UAvaOutlinerSettings::UAvaOutlinerSettings()
```

[Разбор связанной реализации](symbols-0843.md#sym-842929)

<a id="sym-842937"></a>

## UAvaOutlinerSettings::Get

Plugins/VirtualProduction/Avalanche/Source/AvalancheOutliner/Private/AvaOutlinerSettings.h, строка 17 · prototype

```
UAvaOutlinerSettings * UAvaOutlinerSettings::Get()
```

[Разбор связанной реализации](symbols-0843.md#sym-842930)

<a id="sym-842938"></a>

## UAvaOutlinerSettings::GetColorMap

Plugins/VirtualProduction/Avalanche/Source/AvalancheOutliner/Private/AvaOutlinerSettings.h, строка 19 · function

```
const TMap<FName,FLinearColor> & UAvaOutlinerSettings::GetColorMap() const
```

Границы Ctags · строки 19–19

```
19 Возвращает ItemColorMap
```

<a id="sym-842939"></a>

## UAvaOutlinerSettings::GetCustomItemTypeFiltersName

Plugins/VirtualProduction/Avalanche/Source/AvalancheOutliner/Private/AvaOutlinerSettings.h, строка 21 · prototype

```
FName UAvaOutlinerSettings::GetCustomItemTypeFiltersName()
```

[Разбор связанной реализации](symbols-0843.md#sym-842931)

<a id="sym-842940"></a>

## UAvaOutlinerSettings::GetCustomItemTypeFilters

Plugins/VirtualProduction/Avalanche/Source/AvalancheOutliner/Private/AvaOutlinerSettings.h, строка 23 · function

```
const TMap<FName,FAvaOutlinerItemTypeFilterData> & UAvaOutlinerSettings::GetCustomItemTypeFilters() const
```

Границы Ctags · строки 23–23

```
23 Возвращает CustomItemTypeFilters
```

<a id="sym-842941"></a>

## UAvaOutlinerSettings::AddCustomItemTypeFilter

Plugins/VirtualProduction/Avalanche/Source/AvalancheOutliner/Private/AvaOutlinerSettings.h, строка 25 · prototype

```
bool UAvaOutlinerSettings::AddCustomItemTypeFilter(FName InKey,FAvaOutlinerItemTypeFilterData & InFilter)
```

[Разбор связанной реализации](symbols-0843.md#sym-842932)

<a id="sym-842942"></a>

## UAvaOutlinerSettings::ShouldUseMutedHierarchy

Plugins/VirtualProduction/Avalanche/Source/AvalancheOutliner/Private/AvaOutlinerSettings.h, строка 27 · function

```
bool UAvaOutlinerSettings::ShouldUseMutedHierarchy() const
```

AST · строки 27–27

```
27 Возвращает bUseMutedHierarchy
```

<a id="sym-842943"></a>

## UAvaOutlinerSettings::ShouldAutoExpandToSelection

Plugins/VirtualProduction/Avalanche/Source/AvalancheOutliner/Private/AvaOutlinerSettings.h, строка 29 · function

```
bool UAvaOutlinerSettings::ShouldAutoExpandToSelection() const
```

AST · строки 29–29

```
29 Возвращает bAutoExpandToSelection
```

<a id="sym-842944"></a>

## UAvaOutlinerSettings::ShouldAlwaysShowVisibilityState

Plugins/VirtualProduction/Avalanche/Source/AvalancheOutliner/Private/AvaOutlinerSettings.h, строка 31 · function

```
bool UAvaOutlinerSettings::ShouldAlwaysShowVisibilityState() const
```

AST · строки 31–31

```
31 Возвращает bAlwaysShowVisibilityState
```

<a id="sym-842945"></a>

## UAvaOutlinerSettings::ShouldAlwaysShowLockState

Plugins/VirtualProduction/Avalanche/Source/AvalancheOutliner/Private/AvaOutlinerSettings.h, строка 33 · function

```
bool UAvaOutlinerSettings::ShouldAlwaysShowLockState() const
```

AST · строки 33–33

```
33 Возвращает bAlwaysShowLockState
```

<a id="sym-842946"></a>

## UAvaOutlinerSettings::GetItemDefaultViewMode

Plugins/VirtualProduction/Avalanche/Source/AvalancheOutliner/Private/AvaOutlinerSettings.h, строка 35 · function

```
EAvaOutlinerItemViewMode UAvaOutlinerSettings::GetItemDefaultViewMode() const
```

AST · строки 35–35

```
35 Возвращает static_cast<EAvaOutlinerItemViewMode>(ItemDefaultViewMode)
```

<a id="sym-842947"></a>

## UAvaOutlinerSettings::GetItemProxyViewMode

Plugins/VirtualProduction/Avalanche/Source/AvalancheOutliner/Private/AvaOutlinerSettings.h, строка 37 · function

```
EAvaOutlinerItemViewMode UAvaOutlinerSettings::GetItemProxyViewMode() const
```

AST · строки 37–37

```
37 Возвращает static_cast<EAvaOutlinerItemViewMode>(ItemProxyViewMode)
```

<a id="sym-842948"></a>

## UAvaOutlinerSettings::PostInitProperties

Plugins/VirtualProduction/Avalanche/Source/AvalancheOutliner/Private/AvaOutlinerSettings.h, строка 40 · prototype

```
void UAvaOutlinerSettings::PostInitProperties()
```

[Разбор связанной реализации](symbols-0843.md#sym-842933)

<a id="sym-842949"></a>

## UAvaOutlinerSettings::PostEditChangeProperty

Plugins/VirtualProduction/Avalanche/Source/AvalancheOutliner/Private/AvaOutlinerSettings.h, строка 42 · prototype

```
void UAvaOutlinerSettings::PostEditChangeProperty(FPropertyChangedEvent & PropertyChangedEvent)
```

[Разбор связанной реализации](symbols-0843.md#sym-842934)

<a id="sym-842950"></a>

## UAvaOutlinerSettings::HideItemColorMapAlphaChannel

Plugins/VirtualProduction/Avalanche/Source/AvalancheOutliner/Private/AvaOutlinerSettings.h, строка 48 · prototype

```
void UAvaOutlinerSettings::HideItemColorMapAlphaChannel() const
```

[Разбор связанной реализации](symbols-0843.md#sym-842935)

Комментарий исходника

```
Hides the Alpha Channel for the Value Color Property in ItemColorMap
this has to be done manually as putting in meta=(HideAlphaChannel) in a map doesn't apply to the Value Property
```

<a id="sym-842951"></a>

## FAvaOutlinerStyle::FAvaOutlinerStyle

Plugins/VirtualProduction/Avalanche/Source/AvalancheOutliner/Private/AvaOutlinerStyle.cpp, строка 16 · function

```
FAvaOutlinerStyle::FAvaOutlinerStyle()
```

AST · строки 16–36

```
17 Инициализирует — : FSlateStyleSet(TEXT("AvaOutliner"))
19 Объявляет — const FVector2D Icon20x20(20.0f, 20.0f);
21 Объявляет — const TSharedPtr<IPlugin> Plugin = IPluginManager::Get().FindPlugin(UE_PLUGIN_NAME);
22 Вызывает check(Plugin.IsValid())
24 Вызывает SetContentRoot(FPaths::Combine(Plugin->GetBaseDir(), TEXT("Resources")))
25 Вызывает SetCoreContentRoot(FPaths::EngineContentDir() / TEXT("Slate"))
27 Вызывает Set("AvaOutliner.FilterIcon", new IMAGE_BRUSH("Icons/OutlinerIcons/FilterIcon", Icon20x20))
30 Объявляет — const FTableRowStyle& TableRowStyle = FAppStyle::Get().GetWidgetStyle<FTableRowStyle>("SceneOutliner.TableViewRow");
31 Вызывает Set("AvaOutliner.TableViewRow", FTableRowStyle(TableRowStyle) .SetEvenRowBackgroundBrush(FSlateNoResource()) .SetOddRowBackgroundBrush(FSlateColorBrush(FStyleColors::Background)))
35 Вызывает FSlateStyleRegistry::RegisterSlateStyle(*this)
```

<a id="sym-842952"></a>

## FAvaOutlinerStyle::~FAvaOutlinerStyle

Plugins/VirtualProduction/Avalanche/Source/AvalancheOutliner/Private/AvaOutlinerStyle.cpp, строка 38 · function

```
FAvaOutlinerStyle::~FAvaOutlinerStyle()
```

Передаёт управление FSlateStyleRegistry::UnRegisterSlateStyle с аргументами *this. Сам вызов записан как отдельная инструкция.

AST · строки 38–41

```
40 Вызывает FSlateStyleRegistry::UnRegisterSlateStyle(*this)
```

<a id="sym-842953"></a>

## FAvaOutlinerStyle::Get

Plugins/VirtualProduction/Avalanche/Source/AvalancheOutliner/Private/AvaOutlinerStyle.h, строка 10 · function

```
FAvaOutlinerStyle & FAvaOutlinerStyle::Get()
```

Границы Ctags · строки 10–14

```
12 Объявляет — static FAvaOutlinerStyle Instance;
13 Возвращает Instance
```

<a id="sym-842954"></a>

## FAvaOutlinerStyle::FAvaOutlinerStyle

Plugins/VirtualProduction/Avalanche/Source/AvalancheOutliner/Private/AvaOutlinerStyle.h, строка 16 · prototype

```
FAvaOutlinerStyle::FAvaOutlinerStyle()
```

[Разбор связанной реализации](symbols-0843.md#sym-842951)

<a id="sym-842955"></a>

## DEFINE_LOG_CATEGORY_STATIC

Plugins/VirtualProduction/Avalanche/Source/AvalancheOutliner/Private/AvaOutlinerSubsystem.cpp, строка 9 · prototype

```
DEFINE_LOG_CATEGORY_STATIC(LogAvaOutlinerSubsystem,Log,All)
```

[Одноимённые определения макроса](macros.md#macro-424)

<a id="sym-842956"></a>

## UAvaOutlinerSubsystem::GetOrCreateOutliner

Plugins/VirtualProduction/Avalanche/Source/AvalancheOutliner/Private/AvaOutlinerSubsystem.cpp, строка 11 · function

```
TSharedRef<IAvaOutliner> UAvaOutlinerSubsystem::GetOrCreateOutliner(IAvaOutlinerProvider & InProvider,bool bInForceCreate)
```

AST · строки 11–20

```
13 Объявляет — TSharedPtr<IAvaOutliner> Outliner = OutlinerWeak.Pin();
14 Если (!Outliner.IsValid() || &StaticCastSharedPtr<FAvaOutliner>(Outliner)->GetProvider() != &InProvider || bInForceCreate)
16   Записывает в Outliner значение MakeShared<FAvaOutliner>(InProvider)
18 Записывает в OutlinerWeak значение Outliner
19 Возвращает Outliner.ToSharedRef()
```

<a id="sym-842957"></a>

## UAvaOutlinerSubsystem::BroadcastActorHierarchyChanged

Plugins/VirtualProduction/Avalanche/Source/AvalancheOutliner/Private/AvaOutlinerSubsystem.cpp, строка 22 · function

```
void UAvaOutlinerSubsystem::BroadcastActorHierarchyChanged(AActor * InActor,const AActor * InParentActor,EAvaOutlinerHierarchyChangeType InChangeType) const
```

AST · строки 22–44

```
26 Объявляет — static const UEnum* const ChangeTypeEnumClass = StaticEnum<EAvaOutlinerHierarchyChangeType>();
27 Вызывает UE_LOGF(LogAvaOutlinerSubsystem, Verbose, "Actor Hierarchy Changed: (Child: %ls)  (Parent: %ls)  Change Type: %ls" , InActor ? *InActor->GetName() : TEXT("invalid") , InParentActor ? *InParentActor->GetName() : TEXT("invalid") , *ChangeTypeEnumClass->GetNameByValue(static_cast<int64>(InChangeType)).ToString())
32 Выбор ветви — switch (InChangeType)
34   Ветка EAvaOutlinerHierarchyChangeType::Attached
35     Вызывает GEngine->BroadcastLevelActorAttached(InActor, InParentActor)
36     Выходит из ближайшего цикла или switch — break;
38   Ветка EAvaOutlinerHierarchyChangeType::Detached
39     Вызывает GEngine->BroadcastLevelActorDetached(InActor, InParentActor)
40     Выходит из ближайшего цикла или switch — break;
43 Вызывает ActorHierarchyChangedEvent.Broadcast(InActor, InParentActor, InChangeType)
```

<a id="sym-842958"></a>

## UAvaOutlinerSubsystem::DoesSupportWorldType

Plugins/VirtualProduction/Avalanche/Source/AvalancheOutliner/Private/AvaOutlinerSubsystem.cpp, строка 46 · function

```
bool UAvaOutlinerSubsystem::DoesSupportWorldType(const EWorldType::Type InWorldType) const
```

Результат определяет оператор == для левого операнда InWorldType и правого операнда EWorldType::Type::Editor.

AST · строки 46–49

```
48 Возвращает InWorldType == EWorldType::Type::Editor
```

<a id="sym-842959"></a>

## FAvaOutlinerView::FAvaOutlinerView

Plugins/VirtualProduction/Avalanche/Source/AvalancheOutliner/Private/AvaOutlinerView.cpp, строка 40 · function

```
FAvaOutlinerView::FAvaOutlinerView(FPrivateToken)
```

AST · строки 40–45

```
41 Инициализирует — : TextFilter(MakeShared<FAvaOutlinerTextFilter>()) , OutlinerStats(MakeShared<FAvaOutlinerStats>())
44 Вызывает HideItemType<FAvaOutlinerComponentProxy>()
```

<a id="sym-842960"></a>

## FAvaOutlinerView::~FAvaOutlinerView

Plugins/VirtualProduction/Avalanche/Source/AvalancheOutliner/Private/AvaOutlinerView.cpp, строка 47 · function

```
FAvaOutlinerView::~FAvaOutlinerView()
```

AST · строки 47–68

```
49 Вызывает SaveState()
51 Если (OutlinerWidgetContainer.IsValid())
53   Вызывает OutlinerWidgetContainer->ClearContent()
55   Объявляет — const int32 OutlinerWidgetReferenceCount = OutlinerWidget.GetSharedReferenceCount();
56   Вызывает ensureMsgf(OutlinerWidgetReferenceCount == 1, TEXT("Outliner Widget expected to have 1 shared reference count but had %d"), OutlinerWidgetReferenceCount)
59 Вызывает OutlinerWidget.Reset()
61 Если (UObjectInitialized())
63   Если (UAvaOutlinerSettings* const OutlinerSettings = UAvaOutlinerSettings::Get())
65     Вызывает OutlinerSettings->OnSettingChanged().RemoveAll(this)
```

<a id="sym-842961"></a>

## FAvaOutlinerView::GetOutlinerToolbarName

Plugins/VirtualProduction/Avalanche/Source/AvalancheOutliner/Private/AvaOutlinerView.cpp, строка 70 · function

```
FName FAvaOutlinerView::GetOutlinerToolbarName()
```

AST · строки 70–74

```
72 Объявляет — static const FName ToolBarName(TEXT("AvalancheOutliner.MainToolBar"));
73 Возвращает ToolBarName
```

<a id="sym-842962"></a>

## FAvaOutlinerView::GetOutlinerItemContextMenuName

Plugins/VirtualProduction/Avalanche/Source/AvalancheOutliner/Private/AvaOutlinerView.cpp, строка 76 · function

```
FName FAvaOutlinerView::GetOutlinerItemContextMenuName()
```

AST · строки 76–80

```
78 Объявляет — static const FName ItemContextMenu(TEXT("AvalancheOutliner.ItemContextMenu"));
79 Возвращает ItemContextMenu
```

<a id="sym-842963"></a>

## FAvaOutlinerView::Init

Plugins/VirtualProduction/Avalanche/Source/AvalancheOutliner/Private/AvaOutlinerView.cpp, строка 82 · function

```
void FAvaOutlinerView::Init(const TSharedRef<FAvaOutliner> & InOutliner,bool bCreateOutlinerWidget)
```

AST · строки 82–109

```
84 Записывает в OutlinerWeak значение InOutliner
86 Вызывает LoadState()
88 Вызывает CreateColumns()
90 Вызывает InOutliner->GetProvider().ExtendOutlinerItemFilters(ItemFilters)
91 Вызывает UAvaOutlinerSettings::Get()->OnSettingChanged().AddSP(this, &FAvaOutlinerView::OnOutlinerSettingsChanged)
92 Вызывает UpdateCustomFilters()
94 Вызывает TextFilter->OnChanged().AddSP(this, &FAvaOutlinerView::OnFilterChanged)
96 Если (bCreateOutlinerWidget)
98   Записывает в OutlinerWidgetContainer значение SNew(SBorder) .BorderImage(FAppStyle::GetBrush("NoBorder")) .Padding(0) [ SAssignNew(OutlinerWidget, SAvaOutliner, SharedThis(this)) ]
105   Вызывает CreateToolbar()
108 Вызывает UpdateRecentOutlinerViews()
```

<a id="sym-842964"></a>

## FAvaOutlinerView::CreateColumns

Plugins/VirtualProduction/Avalanche/Source/AvalancheOutliner/Private/AvaOutlinerView.cpp, строка 111 · function

```
void FAvaOutlinerView::CreateColumns()
```

AST · строки 111–133

```
113 Объявляет — FAvaOutlinerColumnExtender ColumnExtender;
116 Вызывает ColumnExtender.AddColumn<FAvaOutlinerEditorVisibilityColumn>()
117 Вызывает ColumnExtender.AddColumn<FAvaOutlinerRuntimeVisibilityColumn>()
118 Вызывает ColumnExtender.AddColumn<FAvaOutlinerLockColumn>()
119 Вызывает ColumnExtender.AddColumn<FAvaOutlinerColorColumn>()
120 Вызывает ColumnExtender.AddColumn<FAvaOutlinerLabelColumn>()
121 Вызывает ColumnExtender.AddColumn<FAvaOutlinerItemsColumn>()
122 Вызывает ColumnExtender.AddColumn<FAvaOutlinerTagColumn>()
124 Объявляет — const TArray<TSharedPtr<IAvaOutlinerColumn>>& FoundColumns = ColumnExtender.GetColumns();
126 Вызывает Columns.Empty(FoundColumns.Num())
128 Перебор — for (const TSharedPtr<IAvaOutlinerColumn>& Column : FoundColumns)
130   Объявляет — const FName ColumnId = Column->GetColumnId();
131   Вызывает Columns.Add(ColumnId, Column)
```

<a id="sym-842965"></a>

## FAvaOutlinerView::CreateInstance

Plugins/VirtualProduction/Avalanche/Source/AvalancheOutliner/Private/AvaOutlinerView.cpp, строка 135 · function

```
TSharedRef<FAvaOutlinerView> FAvaOutlinerView::CreateInstance(int32 InOutlinerViewId,const TSharedRef<FAvaOutliner> & InOutliner,bool bCreateOutlinerWidget)
```

AST · строки 135–143

```
139 Объявляет — TSharedRef<FAvaOutlinerView> Instance = MakeShared<FAvaOutlinerView>(FAvaOutlinerView::FPrivateToken{});
140 Записывает в Instance->OutlinerViewId значение InOutlinerViewId
141 Вызывает Instance->Init(InOutliner, bCreateOutlinerWidget)
142 Возвращает Instance
```

<a id="sym-842966"></a>

## FAvaOutlinerView::PostLoad

Plugins/VirtualProduction/Avalanche/Source/AvalancheOutliner/Private/AvaOutlinerView.cpp, строка 145 · function

```
void FAvaOutlinerView::PostLoad()
```

AST · строки 145–166

```
147 Если (OutlinerWidget.IsValid())
149   Вызывает OutlinerWidget->ReconstructColumns()
152 Если (TSharedPtr<FAvaOutliner> Outliner = GetOutliner())
154   Объявляет — const TSet<FName> RegisteredTypeNames(Outliner->GetRegisteredItemProxyTypeNames());
158   Цикл — for (TSet<FName>::TIterator Iter(HiddenItemTypes); Iter; ++Iter)
160     Если (!RegisteredTypeNames.Contains(*Iter))
162       Вызывает Iter.RemoveCurrent()
```

<a id="sym-842967"></a>

## FAvaOutlinerView::OnOutlinerSettingsChanged

Plugins/VirtualProduction/Avalanche/Source/AvalancheOutliner/Private/AvaOutlinerView.cpp, строка 168 · function

```
void FAvaOutlinerView::OnOutlinerSettingsChanged(UObject * InObject,FPropertyChangedEvent & InPropertyChangedEvent)
```

AST · строки 168–176

```
170 Объявляет — const FName PropertyName = InPropertyChangedEvent.GetMemberPropertyName();
171 Если (PropertyName == UAvaOutlinerSettings::GetCustomItemTypeFiltersName())
173   Вызывает UpdateCustomFilters()
175 Вызывает RefreshOutliner(false)
```

<a id="sym-842968"></a>

## FAvaOutlinerView::UpdateCustomFilters

Plugins/VirtualProduction/Avalanche/Source/AvalancheOutliner/Private/AvaOutlinerView.cpp, строка 178 · function

```
void FAvaOutlinerView::UpdateCustomFilters()
```

AST · строки 178–220

```
180 Объявляет — UAvaOutlinerSettings* const OutlinerSettings = UAvaOutlinerSettings::Get();
181 Вызывает check(OutlinerSettings)
183 Объявляет — const TMap<FName, FAvaOutlinerItemTypeFilterData>& CustomFilterMap = OutlinerSettings->GetCustomItemTypeFilters();
185 Объявляет — TSet<FName> EnabledFilterIds;
188 Перебор — for (const TSharedPtr<IAvaOutlinerItemFilter>& CustomItemFilter : CustomItemFilters)
190   Если (IsItemFilterEnabled(CustomItemFilter))
192     Вызывает EnabledFilterIds.Add(CustomItemFilter->GetFilterId())
193     Вызывает DisableItemFilter(CustomItemFilter, false)
197 Вызывает CustomItemFilters.Reset(CustomFilterMap.Num())
199 Перебор — for (const TPair<FName, FAvaOutlinerItemTypeFilterData>& Pair : CustomFilterMap)
201   Объявляет — const FAvaOutlinerItemTypeFilterData& FilterData = Pair.Value;
203   Если (!FilterData.HasValidFilterData())
205     Переходит к следующей итерации — continue;
208   Объявляет — TSharedPtr<IAvaOutlinerItemFilter> CustomItemFilter = MakeShared<FAvaOutlinerItemTypeFilter>(Pair.Key, FilterData);
209   Вызывает CustomItemFilters.Emplace(CustomItemFilter)
212   Если (EnabledFilterIds.Contains(CustomItemFilter->GetFilterId()))
214     Вызывает EnableItemFilter(CustomItemFilter, false)
218 Вызывает OnCustomFiltersChanged.Broadcast()
219 Вызывает Refresh()
```

<a id="sym-842969"></a>

## FAvaOutlinerView::Tick

Plugins/VirtualProduction/Avalanche/Source/AvalancheOutliner/Private/AvaOutlinerView.cpp, строка 222 · function

```
void FAvaOutlinerView::Tick(float InDeltaTime)
```

AST · строки 222–258

```
224 Если (bRefreshRequested)
226   Записывает в bRefreshRequested значение false
227   Вызывает Refresh()
230 Перебор — for (TPair<FName, TSharedPtr<IAvaOutlinerColumn>>& Pair : Columns)
232   Если (const TSharedPtr<IAvaOutlinerColumn>& Column = Pair.Value)
234     Вызывает Column->Tick(InDeltaTime)
239 Если (bRenamingItems && ItemsRemainingRename.Num() > 0 && !CurrentItemRenaming.IsValid())
241   Записывает в CurrentItemRenaming значение ItemsRemainingRename[0]
242   Вызывает ItemsRemainingRename.RemoveAt(0)
244   Если (CurrentItemRenaming.IsValid())
246     Вызывает CurrentItemRenaming->OnRenameAction().AddSP(this, &FAvaOutlinerView::OnItemRenameAction)
247     Вызывает CurrentItemRenaming->OnRenameAction().Broadcast(EAvaOutlinerRenameAction::Requested, SharedThis(this))
251 Если (bRequestedRename)
253   Записывает в bRequestedRename значение false
254   Вызывает RenameSelected()
257 Вызывает OutlinerStats->Tick(*this)
```

<a id="sym-842970"></a>

## FAvaOutlinerView::SaveState

Plugins/VirtualProduction/Avalanche/Source/AvalancheOutliner/Private/AvaOutlinerView.cpp, строка 260 · function

```
void FAvaOutlinerView::SaveState()
```

AST · строки 260–266

```
262 Если (TSharedPtr<FAvaOutliner> Outliner = OutlinerWeak.Pin())
264   Вызывает Outliner->GetSaveState()->SaveOutlinerViewState(*Outliner, *this)
```

<a id="sym-842971"></a>

## FAvaOutlinerView::LoadState

Plugins/VirtualProduction/Avalanche/Source/AvalancheOutliner/Private/AvaOutlinerView.cpp, строка 268 · function

```
void FAvaOutlinerView::LoadState()
```

AST · строки 268–274

```
270 Если (TSharedPtr<FAvaOutliner> Outliner = OutlinerWeak.Pin())
272   Вызывает Outliner->GetSaveState()->LoadOutlinerViewState(*Outliner, *this)
```

<a id="sym-842972"></a>

## FAvaOutlinerView::BindCommands

Plugins/VirtualProduction/Avalanche/Source/AvalancheOutliner/Private/AvaOutlinerView.cpp, строка 276 · function

```
void FAvaOutlinerView::BindCommands(const TSharedPtr<FUICommandList> & InBaseCommandList)
```

AST · строки 276–348

```
278 Объявляет — const FGenericCommands& GenericCommands = FGenericCommands::Get();
279 Объявляет — const FAvaOutlinerCommands& OutlinerCommands = FAvaOutlinerCommands::Get();
281 Записывает в ViewCommandList значение MakeShared<FUICommandList>()
283 Если (InBaseCommandList.IsValid())
285   Вызывает InBaseCommandList->Append(ViewCommandList.ToSharedRef())
288 Вызывает ViewCommandList->MapAction(GenericCommands.Rename , FExecuteAction::CreateSP(this, &FAvaOutlinerView::RenameSelected) , FCanExecuteAction::CreateSP(this, &FAvaOutlinerView::CanRenameSelected))
292 Вызывает ViewCommandList->MapAction(GenericCommands.Delete , FExecuteAction::CreateSP(this, &FAvaOutlinerView::DeleteSelected) , FCanExecuteAction::CreateSP(this, &FAvaOutlinerView::CanDeleteSelected))
296 Вызывает ViewCommandList->MapAction(GenericCommands.Duplicate , FExecuteAction::CreateSP(this, &FAvaOutlinerView::DuplicateSelected) , FCanExecuteAction::CreateSP(this, &FAvaOutlinerView::CanDuplicateSelected))
300 Вызывает ViewCommandList->MapAction(OutlinerCommands.SelectAllChildren , FExecuteAction::CreateSP(this, &FAvaOutlinerView::SelectChildren, true) , FCanExecuteAction::CreateSP(this, &FAvaOutlinerView::CanSelectChildren))
304 Вызывает ViewCommandList->MapAction(OutlinerCommands.SelectImmediateChildren , FExecuteAction::CreateSP(this, &FAvaOutlinerView::SelectChildren, false) , FCanExecuteAction::CreateSP(this, &FAvaOutlinerView::CanSelectChildren))
308 Вызывает ViewCommandList->MapAction(OutlinerCommands.SelectParent , FExecuteAction::CreateSP(this, &FAvaOutlinerView::SelectParent) , FCanExecuteAction::CreateSP(this, &FAvaOutlinerView::CanSelectParent))
312 Вызывает ViewCommandList->MapAction(OutlinerCommands.SelectFirstChild , FExecuteAction::CreateSP(this, &FAvaOutlinerView::SelectFirstChild) , FCanExecuteAction::CreateSP(this, &FAvaOutlinerView::CanSelectFirstChild))
316 Вызывает ViewCommandList->MapAction(OutlinerCommands.SelectNextSibling , FExecuteAction::CreateSP(this, &FAvaOutlinerView::SelectSibling, +1) , FCanExecuteAction::CreateSP(this, &FAvaOutlinerView::CanSelectSibling))
320 Вызывает ViewCommandList->MapAction(OutlinerCommands.SelectPreviousSibling , FExecuteAction::CreateSP(this, &FAvaOutlinerView::SelectSibling, -1) , FCanExecuteAction::CreateSP(this, &FAvaOutlinerView::CanSelectSibling))
324 Вызывает ViewCommandList->MapAction(OutlinerCommands.ExpandAll , FExecuteAction::CreateSP(this, &FAvaOutlinerView::ExpandAll) , FCanExecuteAction::CreateSP(this, &FAvaOutlinerView::CanExpandAll))
328 Вызывает ViewCommandList->MapAction(OutlinerCommands.CollapseAll , FExecuteAction::CreateSP(this, &FAvaOutlinerView::CollapseAll) , FCanExecuteAction::CreateSP(this, &FAvaOutlinerView::CanCollapseAll))
332 Вызывает ViewCommandList->MapAction(OutlinerCommands.ScrollNextSelectionIntoView , FExecuteAction::CreateSP(this, &FAvaOutlinerView::ScrollNextIntoView) , FCanExecuteAction::CreateSP(this, &FAvaOutlinerView::CanScrollNextIntoView))
336 Вызывает ViewCommandList->MapAction(OutlinerCommands.ToggleMutedHierarchy , FExecuteAction::CreateSP(this, &FAvaOutlinerView::ToggleMutedHierarchy) , FCanExecuteAction::CreateSP(this, &FAvaOutlinerView::CanToggleMutedHierarchy) , FIsActionChecked::CreateSP(this, &FAvaOutlinerView::IsMutedHierarchyActive))
341 Вызывает ViewCommandList->MapAction(OutlinerCommands.ToggleAutoExpandToSelection , FExecuteAction::CreateSP(this, &FAvaOutlinerView::ToggleAutoExpandToSelection) , FCanExecuteAction::CreateSP(this, &FAvaOutlinerView::CanToggleAutoExpandToSelection) , FIsActionChecked::CreateSP(this, &FAvaOutlinerView::ShouldAutoExpandToSelection))
346 Вызывает ViewCommandList->MapAction(OutlinerCommands.Refresh , FExecuteAction::CreateSP(this, &FAvaOutlinerView::RefreshOutliner, true))
```

<a id="sym-842973"></a>

## FAvaOutlinerView::GetBaseCommandList

Plugins/VirtualProduction/Avalanche/Source/AvalancheOutliner/Private/AvaOutlinerView.cpp, строка 350 · function

```
TSharedPtr<FUICommandList> FAvaOutlinerView::GetBaseCommandList() const
```

AST · строки 350–357

```
352 Если (const TSharedPtr<FAvaOutliner> Outliner = OutlinerWeak.Pin())
354   Возвращает Outliner->GetBaseCommandList()
356 Возвращает nullptr
```

<a id="sym-842974"></a>

## FAvaOutlinerView::UpdateRecentOutlinerViews

Plugins/VirtualProduction/Avalanche/Source/AvalancheOutliner/Private/AvaOutlinerView.cpp, строка 359 · function

```
void FAvaOutlinerView::UpdateRecentOutlinerViews()
```

AST · строки 359–365

```
361 Если (const TSharedPtr<FAvaOutliner> Outliner = OutlinerWeak.Pin())
363   Вызывает Outliner->UpdateRecentOutlinerViews(OutlinerViewId)
```

<a id="sym-842975"></a>

## FAvaOutlinerView::IsMostRecentOutlinerView

Plugins/VirtualProduction/Avalanche/Source/AvalancheOutliner/Private/AvaOutlinerView.cpp, строка 367 · function

```
bool FAvaOutlinerView::IsMostRecentOutlinerView() const
```

AST · строки 367–370

```
369 Возвращает OutlinerWeak.IsValid() && OutlinerWeak.Pin()->GetMostRecentOutlinerView().Get() == this
```

<a id="sym-842976"></a>

## FAvaOutlinerView::GetOutlinerWidget

Plugins/VirtualProduction/Avalanche/Source/AvalancheOutliner/Private/AvaOutlinerView.cpp, строка 372 · function

```
TSharedRef<SWidget> FAvaOutlinerView::GetOutlinerWidget() const
```

AST · строки 372–379

```
374 Если (OutlinerWidgetContainer.IsValid())
376   Возвращает OutlinerWidgetContainer.ToSharedRef()
378 Возвращает SNullWidget::NullWidget
```

<a id="sym-842977"></a>

## FAvaOutlinerView::GetOwnerOutliner

Plugins/VirtualProduction/Avalanche/Source/AvalancheOutliner/Private/AvaOutlinerView.cpp, строка 381 · function

```
TSharedPtr<IAvaOutliner> FAvaOutlinerView::GetOwnerOutliner() const
```

Возвращает результат GetOutliner без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 381–384

```
383 Возвращает GetOutliner()
```

<a id="sym-842978"></a>

## FAvaOutlinerView::CreateToolbar

Plugins/VirtualProduction/Avalanche/Source/AvalancheOutliner/Private/AvaOutlinerView.cpp, строка 386 · function

```
void FAvaOutlinerView::CreateToolbar()
```

AST · строки 386–411

```
388 Объявляет — UToolMenus* const ToolMenus = UToolMenus::Get();
390 Объявляет — const FName ToolbarName = FAvaOutlinerView::GetOutlinerToolbarName();
392 Если (!ToolMenus->IsMenuRegistered(ToolbarName))
394   Объявляет — UToolMenu* const ToolBar = ToolMenus->RegisterMenu(ToolbarName, NAME_None, EMultiBoxType::SlimHorizontalToolBar);
395   Записывает в ToolBar->StyleName значение "StatusBarToolBar"
396   Записывает в ToolBar->bToolBarForceSmallIcons значение true
397   Записывает в ToolBar->bToolBarIsFocusable значение true
398   Вызывает ToolBar->AddDynamicSection("PopulateToolBar", FNewToolMenuDelegate::CreateStatic(&FAvaOutlinerView::PopulateToolBar))
401 Объявляет — TSharedPtr<FExtender> Extender;
403 Объявляет — UAvaOutlinerViewToolbarContext* const ContextObject = NewObject<UAvaOutlinerViewToolbarContext>();
404 Записывает в ContextObject->OutlinerViewWeak значение SharedThis(this)
406 Объявляет — FToolMenuContext Context(GetBaseCommandList(), Extender, ContextObject);
407 Если (OutlinerWidget.IsValid())
409   Вызывает OutlinerWidget->SetToolBarWidget(ToolMenus->GenerateWidget(ToolbarName, Context))
```

<a id="sym-842979"></a>

## FAvaOutlinerView::CreateItemContextMenu

Plugins/VirtualProduction/Avalanche/Source/AvalancheOutliner/Private/AvaOutlinerView.cpp, строка 413 · function

```
TSharedPtr<SWidget> FAvaOutlinerView::CreateItemContextMenu()
```

AST · строки 413–433

```
415 Объявляет — UToolMenus* const ToolMenus = UToolMenus::Get();
417 Объявляет — const FName ItemContextMenuName = FAvaOutlinerView::GetOutlinerItemContextMenuName();
419 Если (!ToolMenus->IsMenuRegistered(ItemContextMenuName))
421   Объявляет — UToolMenu* const ContextMenu = ToolMenus->RegisterMenu(ItemContextMenuName, NAME_None, EMultiBoxType::Menu);
422   Вызывает ContextMenu->AddDynamicSection("PopulateContextMenu", FNewToolMenuDelegate::CreateStatic(&FAvaOutlinerView::PopulateItemContextMenu))
425 Объявляет — TSharedPtr<FExtender> Extender;
427 Объявляет — UAvaOutlinerItemsContext* const ContextObject = NewObject<UAvaOutlinerItemsContext>();
428 Записывает в ContextObject->OutlinerWeak значение GetOutliner()
429 Вызывает ContextObject->ItemListWeak.Append(SelectedItems)
431 Объявляет — FToolMenuContext Context(GetViewCommandList(), Extender, ContextObject);
432 Возвращает ToolMenus->GenerateWidget(ItemContextMenuName, Context)
```

<a id="sym-842980"></a>

## FAvaOutlinerView::CreateOutlinerSettingsMenu

Plugins/VirtualProduction/Avalanche/Source/AvalancheOutliner/Private/AvaOutlinerView.cpp, строка 435 · function

```
TSharedRef<SWidget> FAvaOutlinerView::CreateOutlinerSettingsMenu()
```

AST · строки 435–450

```
437 Объявляет — const FAvaOutlinerCommands& OutlinerCommands = FAvaOutlinerCommands::Get();
439 Объявляет — FMenuBuilder MenuBuilder(true, ViewCommandList);
440 Вызывает MenuBuilder.BeginSection(TEXT("HierarchySettings"), LOCTEXT("HierarchyHeading", "Hierarchy"))
442 Вызывает MenuBuilder.AddMenuEntry(OutlinerCommands.ExpandAll)
443 Вызывает MenuBuilder.AddMenuEntry(OutlinerCommands.CollapseAll)
444 Вызывает MenuBuilder.AddMenuEntry(OutlinerCommands.ToggleMutedHierarchy)
445 Вызывает MenuBuilder.AddMenuEntry(OutlinerCommands.ToggleAutoExpandToSelection)
447 Вызывает MenuBuilder.EndSection()
449 Возвращает MenuBuilder.MakeWidget()
```

<a id="sym-842981"></a>

## FAvaOutlinerView::CreateOutlinerViewOptionsMenu

Plugins/VirtualProduction/Avalanche/Source/AvalancheOutliner/Private/AvaOutlinerView.cpp, строка 452 · function

```
TSharedRef<SWidget> FAvaOutlinerView::CreateOutlinerViewOptionsMenu()
```

AST · строки 452–536

```
454 Объявляет — const TSharedPtr<FAvaOutliner> Outliner = GetOutliner();
456 Если (!Outliner.IsValid())
458   Возвращает SNullWidget::NullWidget
461 Объявляет — FMenuBuilder MenuBuilder(false, nullptr);
464 Вызывает MenuBuilder.BeginSection(TEXT("Item Types"), LOCTEXT("ItemTypesLabel", "Item Types"))
466 Перебор — for (FName RegisteredTypeName : Outliner->GetRegisteredItemProxyTypeNames())
468   Объявляет — IAvaOutlinerItemProxyFactory* const ItemProxyFactory = Outliner->GetItemProxyFactory(RegisteredTypeName);
469   Вызывает check(ItemProxyFactory)
471   Объявляет — TSharedPtr<FAvaOutlinerItemProxy> TemplateProxyItem = ItemProxyFactory->CreateItemProxy(*Outliner, nullptr);
474   Если (!TemplateProxyItem.IsValid())
476     Переходит к следующей итерации — continue;
479   Объявляет — const FName ItemProxyTypeName = TemplateProxyItem->GetTypeId().ToName();
483   Вызывает ensureMsgf(ItemProxyTypeName == RegisteredTypeName , TEXT("Item Proxy Type (%s) does not match Factory registered type (%s)! Check override of the Type Name Getters for both") , *ItemProxyTypeName.ToString() , *RegisteredTypeName.ToString())
488   Объявляет — FUIAction UIAction;
489   Записывает в UIAction.ExecuteAction значение FExecuteAction::CreateSP(this, &FAvaOutlinerView::ToggleHideItemTypes, ItemProxyTypeName)
490   Записывает в UIAction.GetActionCheckState значение FGetActionCheckState::CreateSP(this, &FAvaOutlinerView::GetToggleHideItemTypesState, ItemProxyTypeName)
492   Вызывает MenuBuilder.AddMenuEntry(TemplateProxyItem->GetDisplayName() , TemplateProxyItem->GetIconTooltipText() , TemplateProxyItem->GetIcon() , UIAction, NAME_None, EUserInterfaceActionType::ToggleButton)
498 Вызывает MenuBuilder.EndSection()
500 Объявляет — auto AddViewModeEntries = [this, &MenuBuilder](TMemFunPtrType<false, FAvaOutlinerView, void(EAvaOutlinerItemViewMode)>::Type InExecuteFunction , TMemFunPtrType<true, FAvaOutlinerView, ECheckBoxState(EAvaOutlinerItemViewMode)>::Type InGetActionCheckState) { const UEnum* const ViewModeEnum = StaticEnum<EAvaOutlinerItemViewMode>(); check(ViewModeEnum); for (EAvaOutlinerItemViewMode ViewModeFlags : MakeFlagsRange(EAvaOutlinerItemViewMode::All)) { const int32 EnumIndex = ViewModeEnum->GetIndexByValue(static_cast<int64>(ViewModeFlags)); FUIAction Action; Action.ExecuteAction = FExecuteAction::CreateSP(this, InExecuteFunction, ViewModeFlags); Action.CanExecuteAction = FCanExecuteAction::CreateLambda([](){ return true; }); Action.GetActionCheckState = FGetActionCheckState::CreateSP(this, InGetActionCheckState, ViewModeFlags); MenuBuilder.AddMenuEntry(ViewModeEnum->GetDisplayNameTextByIndex(EnumIndex) , ViewModeEnum->GetToolTipTextByIndex(EnumIndex) , FSlateIcon(), Action, NAME_None, EUserInterfaceActionType::ToggleButton); } };
521 Вызывает MenuBuilder.BeginSection(TEXT("ItemDefaultViewMode"), LOCTEXT("ItemDefaultViewMode", "Default Item View Mode"))
523 Вызывает AddViewModeEntries(&FAvaOutlinerView::ToggleItemDefaultViewModeSupport , &FAvaOutlinerView::GetItemDefaultViewModeCheckState)
526 Вызывает MenuBuilder.EndSection()
528 Вызывает MenuBuilder.BeginSection(TEXT("ItemProxyViewMode"), LOCTEXT("ItemProxyViewMode", "Proxy Item View Mode"))
530 Вызывает AddViewModeEntries(&FAvaOutlinerView::ToggleItemProxyViewModeSupport , &FAvaOutlinerView::GetItemProxyViewModeCheckState)
533 Вызывает MenuBuilder.EndSection()
535 Возвращает MenuBuilder.MakeWidget()
```

<a id="sym-842982"></a>

## FAvaOutlinerView::CreateOutlinerViewOptionsMenu::__anon53e7f6a90102

Plugins/VirtualProduction/Avalanche/Source/AvalancheOutliner/Private/AvaOutlinerView.cpp, строка 502 · function

```
FAvaOutlinerView::CreateOutlinerViewOptionsMenu::__anon53e7f6a90102(TMemFunPtrType<false, FAvaOutlinerView, void(EAvaOutlinerItemViewMode)>::Type InExecuteFunction , TMemFunPtrType<true, FAvaOutlinerView, ECheckBoxState(EAvaOutlinerItemViewMode)>::Type InGetActionCheckState)
```

Лямбда AST · строки 502–519

```
500 Захват лямбды — [this, &MenuBuilder]
503 Объявляет — const UEnum* const ViewModeEnum = StaticEnum<EAvaOutlinerItemViewMode>();
504 Вызывает check(ViewModeEnum)
506 Перебор — for (EAvaOutlinerItemViewMode ViewModeFlags : MakeFlagsRange(EAvaOutlinerItemViewMode::All))
508   Объявляет — const int32 EnumIndex = ViewModeEnum->GetIndexByValue(static_cast<int64>(ViewModeFlags));
510   Объявляет — FUIAction Action;
511   Записывает в Action.ExecuteAction значение FExecuteAction::CreateSP(this, InExecuteFunction, ViewModeFlags)
512   Записывает в Action.CanExecuteAction значение FCanExecuteAction::CreateLambda([](){ return true; })
513   Записывает в Action.GetActionCheckState значение FGetActionCheckState::CreateSP(this, InGetActionCheckState, ViewModeFlags)
515   Вызывает MenuBuilder.AddMenuEntry(ViewModeEnum->GetDisplayNameTextByIndex(EnumIndex) , ViewModeEnum->GetToolTipTextByIndex(EnumIndex) , FSlateIcon(), Action, NAME_None, EUserInterfaceActionType::ToggleButton)
```

<a id="sym-842983"></a>

## FAvaOutlinerView::CreateOutlinerViewOptionsMenu::__anon53e7f6a90102::__anon53e7f6a90202

Plugins/VirtualProduction/Avalanche/Source/AvalancheOutliner/Private/AvaOutlinerView.cpp, строка 512 · function

```
FAvaOutlinerView::CreateOutlinerViewOptionsMenu::__anon53e7f6a90102::__anon53e7f6a90202()
```

Лямбда AST · строки 512–512

```
512 Захват лямбды — []
512 Возвращает true
```

<a id="sym-842984"></a>

## FAvaOutlinerView::ShouldShowColumnByDefault

Plugins/VirtualProduction/Avalanche/Source/AvalancheOutliner/Private/AvaOutlinerView.cpp, строка 538 · function

```
bool FAvaOutlinerView::ShouldShowColumnByDefault(const TSharedPtr<IAvaOutlinerColumn> & InColumn) const
```

AST · строки 538–551

```
540 Если (!InColumn.IsValid())
542   Возвращает false
545 Если (const bool* const bFoundVisibility = ColumnVisibility.Find(InColumn->GetColumnId()))
547   Возвращает *bFoundVisibility
550 Возвращает InColumn->ShouldShowColumnByDefault()
```

<a id="sym-842985"></a>

## FAvaOutlinerView::UpdateColumnVisibilityMap

Plugins/VirtualProduction/Avalanche/Source/AvalancheOutliner/Private/AvaOutlinerView.cpp, строка 553 · function

```
void FAvaOutlinerView::UpdateColumnVisibilityMap()
```

AST · строки 553–559

```
555 Если (OutlinerWidget.IsValid())
557   Вызывает OutlinerWidget->GenerateColumnVisibilityMap(ColumnVisibility)
```

<a id="sym-842986"></a>

## FAvaOutlinerView::RequestRefresh

Plugins/VirtualProduction/Avalanche/Source/AvalancheOutliner/Private/AvaOutlinerView.cpp, строка 561 · function

```
void FAvaOutlinerView::RequestRefresh()
```

Выполняет присваивание bRefreshRequested из true. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 561–564

```
563 Записывает в bRefreshRequested значение true
```

<a id="sym-842987"></a>

## FAvaOutlinerView::Refresh

Plugins/VirtualProduction/Avalanche/Source/AvalancheOutliner/Private/AvaOutlinerView.cpp, строка 566 · function

```
void FAvaOutlinerView::Refresh()
```

AST · строки 566–578

```
568 Вызывает UpdateRootVisibleItems()
570 Вызывает UpdateItemExpansions()
572 Если (OutlinerWidget.IsValid())
574   Вызывает OutlinerWidget->Refresh()
577 Вызывает OnOutlinerViewRefreshed.Broadcast()
```

<a id="sym-842988"></a>

## FAvaOutlinerView::SetKeyboardFocus

Plugins/VirtualProduction/Avalanche/Source/AvalancheOutliner/Private/AvaOutlinerView.cpp, строка 580 · function

```
void FAvaOutlinerView::SetKeyboardFocus()
```

AST · строки 580–586

```
582 Если (OutlinerWidget.IsValid())
584   Вызывает OutlinerWidget->SetKeyboardFocus()
```

<a id="sym-842989"></a>

## FAvaOutlinerView::UpdateRootVisibleItems

Plugins/VirtualProduction/Avalanche/Source/AvalancheOutliner/Private/AvaOutlinerView.cpp, строка 588 · function

```
void FAvaOutlinerView::UpdateRootVisibleItems()
```

AST · строки 588–599

```
590 Вызывает RootVisibleItems.Reset()
591 Вызывает ReadOnlyItems.Reset()
593 Если (OutlinerWeak.IsValid())
595   Вызывает GetChildrenOfItem(OutlinerWeak.Pin()->GetTreeRoot(), RootVisibleItems)
598 Вызывает OutlinerStats->MarkCountTypeDirty(EAvaOutlinerStatCountType::VisibleItemCount)
```

<a id="sym-842990"></a>

## FAvaOutlinerView::UpdateItemExpansions

Plugins/VirtualProduction/Avalanche/Source/AvalancheOutliner/Private/AvaOutlinerView.cpp, строка 601 · function

```
void FAvaOutlinerView::UpdateItemExpansions()
```

AST · строки 601–624

```
603 Объявляет — TArray<FAvaOutlinerItemPtr> Items = RootVisibleItems;
605 Цикл с условием — while (Items.Num() > 0)
607   Объявляет — FAvaOutlinerItemPtr Item = Items.Pop();
608   Объявляет — const EAvaOutlinerItemFlags ItemFlags = GetViewItemFlags(Item);
609   Вызывает SetItemExpansion(Item, EnumHasAnyFlags(ItemFlags, EAvaOutlinerItemFlags::Expanded))
610   Вызывает Items.Append(Item->GetChildren())
613 Записывает в Items значение RootVisibleItems
615 Цикл с условием — while (Items.Num() > 0)
617   Объявляет — const FAvaOutlinerItemPtr Item = Items.Pop();
618   Если (OutlinerWidget.IsValid())
620     Вызывает OutlinerWidget->UpdateItemExpansions(Item)
622   Вызывает Items.Append(Item->GetChildren())
```

<a id="sym-842991"></a>

## FAvaOutlinerView::NotifyObjectsReplaced

Plugins/VirtualProduction/Avalanche/Source/AvalancheOutliner/Private/AvaOutlinerView.cpp, строка 626 · function

```
void FAvaOutlinerView::NotifyObjectsReplaced()
```

AST · строки 626–632

```
628 Если (OutlinerWidget.IsValid())
630   Вызывает OutlinerWidget->Invalidate(EInvalidateWidgetReason::Paint)
```

<a id="sym-842992"></a>

## FAvaOutlinerView::OnFilterChanged

Plugins/VirtualProduction/Avalanche/Source/AvalancheOutliner/Private/AvaOutlinerView.cpp, строка 634 · function

```
void FAvaOutlinerView::OnFilterChanged()
```

Передаёт управление Refresh без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 634–637

```
636 Вызывает Refresh()
```

<a id="sym-842993"></a>

## FAvaOutlinerView::GetRootItem

Plugins/VirtualProduction/Avalanche/Source/AvalancheOutliner/Private/AvaOutlinerView.cpp, строка 639 · function

```
FAvaOutlinerItemPtr FAvaOutlinerView::GetRootItem() const
```

AST · строки 639–646

```
641 Если (OutlinerWeak.IsValid())
643   Возвращает OutlinerWeak.Pin()->GetTreeRoot()
645 Возвращает nullptr
```

<a id="sym-842994"></a>

## FAvaOutlinerView::SetViewItemFlags

Plugins/VirtualProduction/Avalanche/Source/AvalancheOutliner/Private/AvaOutlinerView.cpp, строка 648 · function

```
void FAvaOutlinerView::SetViewItemFlags(const FAvaOutlinerItemPtr & InItem,EAvaOutlinerItemFlags InFlags)
```

AST · строки 648–661

```
650 Если (InItem.IsValid())
652   Если (InFlags == EAvaOutlinerItemFlags::None)
654     Вызывает ViewItemFlags.Remove(InItem->GetItemId())
656   Иначе
658     Вызывает ViewItemFlags.Add(InItem->GetItemId(), InFlags)
```

<a id="sym-842995"></a>

## FAvaOutlinerView::GetViewItemFlags

Plugins/VirtualProduction/Avalanche/Source/AvalancheOutliner/Private/AvaOutlinerView.cpp, строка 663 · function

```
EAvaOutlinerItemFlags FAvaOutlinerView::GetViewItemFlags(const FAvaOutlinerItemPtr & InItem) const
```

AST · строки 663–673

```
665 Если (InItem.IsValid())
667   Если (const EAvaOutlinerItemFlags* const OverrideFlags = ViewItemFlags.Find(InItem->GetItemId()))
669     Возвращает *OverrideFlags
672 Возвращает EAvaOutlinerItemFlags::None
```

<a id="sym-842996"></a>

## FAvaOutlinerView::GetChildrenOfItem

Plugins/VirtualProduction/Avalanche/Source/AvalancheOutliner/Private/AvaOutlinerView.cpp, строка 675 · function

```
void FAvaOutlinerView::GetChildrenOfItem(FAvaOutlinerItemPtr InItem,TArray<FAvaOutlinerItemPtr> & OutChildren) const
```

AST · строки 675–679

```
677 Объявляет — static const TSet<FAvaOutlinerItemPtr> EmptySet;
678 Вызывает GetChildrenOfItem(InItem, OutChildren, EAvaOutlinerItemViewMode::ItemTree, EmptySet)
```

<a id="sym-842997"></a>

## FAvaOutlinerView::GetChildrenOfItem

Plugins/VirtualProduction/Avalanche/Source/AvalancheOutliner/Private/AvaOutlinerView.cpp, строка 681 · function

```
void FAvaOutlinerView::GetChildrenOfItem(FAvaOutlinerItemPtr InItem,TArray<FAvaOutlinerItemPtr> & OutChildren,EAvaOutlinerItemViewMode InViewMode,const TSet<FAvaOutlinerItemPtr> & InRecursionDisallowedItems) const
```

AST · строки 681–733

```
686 Если (!InItem.IsValid())
688   Завершает вызов без значения
691 Перебор — for (const FAvaOutlinerItemPtr& ChildItem : InItem->GetChildren())
693   Если (ChildItem.IsValid())
695     Если (ShouldShowItem(ChildItem, true, InViewMode))
698       Вызывает OutChildren.Add(ChildItem)
700     Иначе
700       Если (!InRecursionDisallowedItems.Contains(ChildItem))
702         Объявляет — TArray<FAvaOutlinerItemPtr> GrandChildren;
706         Объявляет — const bool bShouldMuteItem = bUseMutedHierarchy && ShouldShowItem(ChildItem, false, InViewMode);
711         Объявляет — const EAvaOutlinerItemViewMode ViewModeToUse = bShouldMuteItem ? EAvaOutlinerItemViewMode::All : InViewMode;
713         Вызывает GetChildrenOfItem(ChildItem, GrandChildren, ViewModeToUse, InRecursionDisallowedItems)
715         Если (!GrandChildren.IsEmpty())
717           Если (bShouldMuteItem)
719             Вызывает ReadOnlyItems.Add(ChildItem)
720             Вызывает OutChildren.Add(ChildItem)
722           Иначе
726             Вызывает ensure(ViewModeToUse == InViewMode)
727             Вызывает OutChildren.Append(GrandChildren)
```

<a id="sym-842998"></a>

## FAvaOutlinerView::GetItemBrushColor

Plugins/VirtualProduction/Avalanche/Source/AvalancheOutliner/Private/AvaOutlinerView.cpp, строка 735 · function

```
FLinearColor FAvaOutlinerView::GetItemBrushColor(FAvaOutlinerItemPtr InItem) const
```

AST · строки 735–752

```
737 Если (InItem.IsValid())
739   Объявляет — FLinearColor OutColor = InItem->GetItemColor();
743   Если (SortedSelectedItems.IsValidIndex(NextSelectedItemIntoView) && SortedSelectedItems[NextSelectedItemIntoView] != InItem)
746     Обновляет OutColor.A операцией *= с 0.5f
749   Возвращает OutColor
751 Возвращает FLinearColor::White
```

<a id="sym-842999"></a>

## FAvaOutlinerView::GetViewSelectedItems

Plugins/VirtualProduction/Avalanche/Source/AvalancheOutliner/Private/AvaOutlinerView.cpp, строка 754 · function

```
TArray<FAvaOutlinerItemPtr> FAvaOutlinerView::GetViewSelectedItems() const
```

AST · строки 754–757

```
756 Возвращает SelectedItems
```

<a id="sym-843000"></a>

## FAvaOutlinerView::GetViewSelectedItemCount

Plugins/VirtualProduction/Avalanche/Source/AvalancheOutliner/Private/AvaOutlinerView.cpp, строка 759 · function

```
int32 FAvaOutlinerView::GetViewSelectedItemCount() const
```

Возвращает результат SelectedItems.Num без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 759–762

```
761 Возвращает SelectedItems.Num()
```

