# Записи 313001–314000

[По модулям](README.md) · [Предыдущий том](symbols-0313.md) · [Следующий том](symbols-0315.md)

<a id="sym-313001"></a>

## PV::Analytics::SendExportFinishedEvent

Plugins/Experimental/ProceduralVegetationEditor/Source/ProceduralVegetation/Public/Helpers/PVAnalyticsHelper.h, строка 29 · prototype

```
void PV::Analytics::SendExportFinishedEvent(TArray<FAnalyticsEventAttribute> InCommonAttributes,float InTotalTimeInSeconds,EExportResult ExportResult)
```

[Разбор связанной реализации](symbols-0311.md#sym-310653)

<a id="sym-313002"></a>

## PV::Utilities::DebugModeEnabled

Plugins/Experimental/ProceduralVegetationEditor/Source/ProceduralVegetation/Public/Helpers/PVUtilities.h, строка 19 · prototype

```
bool PV::Utilities::DebugModeEnabled()
```

[Разбор связанной реализации](symbols-0311.md#sym-310994)

<a id="sym-313003"></a>

## PV::Utilities::DECLARE_DELEGATE_OneParam

Plugins/Experimental/ProceduralVegetationEditor/Source/ProceduralVegetation/Public/Helpers/PVUtilities.h, строка 21 · prototype

```
PV::Utilities::DECLARE_DELEGATE_OneParam(FFoliageComponentCreatedCallback,UMeshComponent *)
```

Явное объявление · строки 21–21

```
Объявляет одноадресный делегат. Аргументы объявления — (FFoliageComponentCreatedCallback,UMeshComponent *). Вызов макроса создаёт тип; выполнение привязанных обработчиков происходит при обращении к экземпляру делегата.
Source/Runtime/Core/Public/Delegates/DelegateCombinations.h:48  UE_PRIVATE_DECLARE_DELEGATE(DelegateName, void(Param1Type))
```

<a id="sym-313004"></a>

## PV::Utilities::ValidateAssetPathAndName

Plugins/Experimental/ProceduralVegetationEditor/Source/ProceduralVegetation/Public/Helpers/PVUtilities.h, строка 23 · prototype

```
bool PV::Utilities::ValidateAssetPathAndName(const FString & MeshName,const FString & Path,UClass * InClass,FString & OutError)
```

[Разбор связанной реализации](symbols-0311.md#sym-310996)

<a id="sym-313005"></a>

## PV::Utilities::IsFileNameValid

Plugins/Experimental/ProceduralVegetationEditor/Source/ProceduralVegetation/Public/Helpers/PVUtilities.h, строка 25 · prototype

```
bool PV::Utilities::IsFileNameValid(FName FileName,FText & Reason)
```

[Разбор связанной реализации](symbols-0311.md#sym-310997)

<a id="sym-313006"></a>

## PV::Utilities::DoesConflictingPackageExist

Plugins/Experimental/ProceduralVegetationEditor/Source/ProceduralVegetation/Public/Helpers/PVUtilities.h, строка 26 · prototype

```
bool PV::Utilities::DoesConflictingPackageExist(const FString & PackageName,UClass * InClass)
```

[Разбор связанной реализации](symbols-0311.md#sym-310998)

<a id="sym-313007"></a>

## PV::Utilities::PackageExists

Plugins/Experimental/ProceduralVegetationEditor/Source/ProceduralVegetation/Public/Helpers/PVUtilities.h, строка 27 · prototype

```
bool PV::Utilities::PackageExists(const FString & LongPackageName,UClass * AssetClass)
```

[Разбор связанной реализации](symbols-0311.md#sym-310999)

<a id="sym-313008"></a>

## PV::Utilities::GetMeshTriangles

Plugins/Experimental/ProceduralVegetationEditor/Source/ProceduralVegetation/Public/Helpers/PVUtilities.h, строка 28 · prototype

```
int32 PV::Utilities::GetMeshTriangles(const FString InMeshPath)
```

[Разбор связанной реализации](symbols-0311.md#sym-311000)

<a id="sym-313009"></a>

## PV::Utilities::GetRandomHueColor

Plugins/Experimental/ProceduralVegetationEditor/Source/ProceduralVegetation/Public/Helpers/PVUtilities.h, строка 29 · prototype

```
FLinearColor PV::Utilities::GetRandomHueColor(float Alpha)
```

[Разбор связанной реализации](symbols-0312.md#sym-311001)

<a id="sym-313010"></a>

## PV::Utilities::IsValidGrowthData

Plugins/Experimental/ProceduralVegetationEditor/Source/ProceduralVegetation/Public/Helpers/PVUtilities.h, строка 31 · prototype

```
bool PV::Utilities::IsValidGrowthData(const FManagedArrayCollection & Collection)
```

[Разбор связанной реализации](symbols-0312.md#sym-311002)

<a id="sym-313011"></a>

## PV::Utilities::LerpArrayElements

Plugins/Experimental/ProceduralVegetationEditor/Source/ProceduralVegetation/Public/Helpers/PVUtilities.h, строка 34 · prototype

```
TArray<T> PV::Utilities::LerpArrayElements(const TArray<T> & InArray1,const TArray<T> & InArray2,const float Alpha)
```

[Разбор связанной реализации](symbols-0312.md#sym-311004)

<a id="sym-313012"></a>

## PV::Utilities::AddInterpolatedPointToCollection

Plugins/Experimental/ProceduralVegetationEditor/Source/ProceduralVegetation/Public/Helpers/PVUtilities.h, строка 36 · prototype

```
int32 PV::Utilities::AddInterpolatedPointToCollection(FManagedArrayCollection & OutCollection,int32 BranchIndex,const int32 CurrentPointIndex,const int32 NextPointIndex,const float Alpha,const int32 BudNumber,bool CalculatePixelIndex=false)
```

[Разбор связанной реализации](symbols-0312.md#sym-311005)

<a id="sym-313013"></a>

## PV::Utilities::DoesAssetExist

Plugins/Experimental/ProceduralVegetationEditor/Source/ProceduralVegetation/Public/Helpers/PVUtilities.h, строка 39 · prototype

```
bool PV::Utilities::DoesAssetExist(const FSoftObjectPath & InPath)
```

[Разбор связанной реализации](symbols-0312.md#sym-311006)

<a id="sym-313014"></a>

## FLoopDebugStepper::IncrementStep

Plugins/Experimental/ProceduralVegetationEditor/Source/ProceduralVegetation/Public/Helpers/PVUtilities.h, строка 56 · function

```
void FLoopDebugStepper::IncrementStep()
```

AST · строки 56–59

```
58 Если (MaxSteps != UINT32_MAX)
58   Операция — MaxSteps++
```

<a id="sym-313015"></a>

## FLoopDebugStepper::DecrementStep

Plugins/Experimental/ProceduralVegetationEditor/Source/ProceduralVegetation/Public/Helpers/PVUtilities.h, строка 61 · function

```
void FLoopDebugStepper::DecrementStep()
```

AST · строки 61–64

```
63 Если (MaxSteps > 1)
63   Операция — MaxSteps--
```

<a id="sym-313016"></a>

## FPVLoopDebuggerState::IsLastLoopIteration

Plugins/Experimental/ProceduralVegetationEditor/Source/ProceduralVegetation/Public/Helpers/PVUtilities.h, строка 84 · function

```
bool FPVLoopDebuggerState::IsLastLoopIteration() const
```

AST · строки 84–88

```
86 Вызывает check(LoopDebugStepper)
87 Возвращает NumSteps >= LoopDebugStepper->MaxSteps
```

<a id="sym-313017"></a>

## FPVLoopDebuggerState::IterationsCompleted

Plugins/Experimental/ProceduralVegetationEditor/Source/ProceduralVegetation/Public/Helpers/PVUtilities.h, строка 90 · function

```
bool FPVLoopDebuggerState::IterationsCompleted() const
```

AST · строки 90–94

```
92 Вызывает check(LoopDebugStepper)
93 Возвращает NumSteps == LoopDebugStepper->MaxSteps
```

<a id="sym-313018"></a>

## FPVLoopDebuggerState::GetDebugSettings

Plugins/Experimental/ProceduralVegetationEditor/Source/ProceduralVegetation/Public/Helpers/PVUtilities.h, строка 97 · function

```
FPVDebugSettings FPVLoopDebuggerState::GetDebugSettings() const
```

AST · строки 97–101

```
99 Вызывает check(Data)
100 Возвращает CopyTemp(Data->GetDebugSettings())
```

<a id="sym-313019"></a>

## FPVLoopDebuggerState::SetDebugSettings

Plugins/Experimental/ProceduralVegetationEditor/Source/ProceduralVegetation/Public/Helpers/PVUtilities.h, строка 103 · function

```
void FPVLoopDebuggerState::SetDebugSettings(FPVDebugSettings && InSettings) const
```

AST · строки 103–107

```
105 Вызывает check(Data)
106 Вызывает Data->SetDebugSettings(MoveTemp(InSettings))
```

<a id="sym-313020"></a>

## UPVBaseSettings::UPVBaseSettings

Plugins/Experimental/ProceduralVegetationEditor/Source/ProceduralVegetation/Public/Nodes/PVBaseSettings.h, строка 17 · prototype

```
UPVBaseSettings::UPVBaseSettings()
```

[Разбор связанной реализации](symbols-0312.md#sym-311868)

<a id="sym-313021"></a>

## UPVBaseSettings::GetType

Plugins/Experimental/ProceduralVegetationEditor/Source/ProceduralVegetation/Public/Nodes/PVBaseSettings.h, строка 20 · function

```
EPCGSettingsType UPVBaseSettings::GetType() const
```

AST · строки 20–20

```
20 Возвращает EPCGSettingsType::Spatial
```

<a id="sym-313022"></a>

## UPVBaseSettings::GetCategoryOverride

Plugins/Experimental/ProceduralVegetationEditor/Source/ProceduralVegetation/Public/Nodes/PVBaseSettings.h, строка 26 · function

```
FText UPVBaseSettings::GetCategoryOverride() const
```

Возвращает результат FText::GetEmpty без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 26–26

```
26 Возвращает FText::GetEmpty()
```

<a id="sym-313023"></a>

## UPVBaseSettings::GetDefaultRenderType

Plugins/Experimental/ProceduralVegetationEditor/Source/ProceduralVegetation/Public/Nodes/PVBaseSettings.h, строка 28 · function

```
TArray<EPVRenderType> UPVBaseSettings::GetDefaultRenderType() const
```

AST · строки 28–28

```
28 Возвращает TArray<EPVRenderType>()
```

<a id="sym-313024"></a>

## UPVBaseSettings::GetSupportedRenderTypes

Plugins/Experimental/ProceduralVegetationEditor/Source/ProceduralVegetation/Public/Nodes/PVBaseSettings.h, строка 29 · function

```
TArray<EPVRenderType> UPVBaseSettings::GetSupportedRenderTypes() const
```

Возвращает результат GetDefaultRenderType без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 29–29

```
29 Возвращает GetDefaultRenderType()
```

<a id="sym-313025"></a>

## UPVBaseSettings::GetCurrentRenderTypes

Plugins/Experimental/ProceduralVegetationEditor/Source/ProceduralVegetation/Public/Nodes/PVBaseSettings.h, строка 30 · function

```
TArray<EPVRenderType> UPVBaseSettings::GetCurrentRenderTypes() const
```

AST · строки 30–30

```
30 Возвращает Visualization.CurrentRenderType
```

<a id="sym-313026"></a>

## UPVBaseSettings::GetViewportObjects

Plugins/Experimental/ProceduralVegetationEditor/Source/ProceduralVegetation/Public/Nodes/PVBaseSettings.h, строка 31 · function

```
TMap<UObject *,FTransform> UPVBaseSettings::GetViewportObjects() const
```

AST · строки 31–31

```
31 Возвращает TMap<UObject*, FTransform>()
```

<a id="sym-313027"></a>

## UPVBaseSettings::SetCurrentRenderType

Plugins/Experimental/ProceduralVegetationEditor/Source/ProceduralVegetation/Public/Nodes/PVBaseSettings.h, строка 32 · prototype

```
void UPVBaseSettings::SetCurrentRenderType(TArray<EPVRenderType> InRenderTypes)
```

[Разбор связанной реализации](symbols-0312.md#sym-311869)

<a id="sym-313028"></a>

## UPVBaseSettings::GetDebugVisualizationSettings

Plugins/Experimental/ProceduralVegetationEditor/Source/ProceduralVegetation/Public/Nodes/PVBaseSettings.h, строка 34 · function

```
const FPVDebugSettings & UPVBaseSettings::GetDebugVisualizationSettings() const
```

Границы Ctags · строки 34–34

```
34 Возвращает Visualization.DebugSettings
```

<a id="sym-313029"></a>

## UPVBaseSettings::IsDebug

Plugins/Experimental/ProceduralVegetationEditor/Source/ProceduralVegetation/Public/Nodes/PVBaseSettings.h, строка 35 · function

```
bool UPVBaseSettings::IsDebug() const
```

AST · строки 35–35

```
35 Возвращает bDebug
```

<a id="sym-313030"></a>

## UPVBaseSettings::IsCollectionRenderingEnabled

Plugins/Experimental/ProceduralVegetationEditor/Source/ProceduralVegetation/Public/Nodes/PVBaseSettings.h, строка 36 · function

```
bool UPVBaseSettings::IsCollectionRenderingEnabled() const
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 36–36

```
36 Возвращает true
```

<a id="sym-313031"></a>

## UPVBaseSettings::IsVisualizationCollectionsRenderingEnabled

Plugins/Experimental/ProceduralVegetationEditor/Source/ProceduralVegetation/Public/Nodes/PVBaseSettings.h, строка 37 · function

```
bool UPVBaseSettings::IsVisualizationCollectionsRenderingEnabled() const
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 37–37

```
37 Возвращает true
```

<a id="sym-313032"></a>

## UPVBaseSettings::GetPreferredViewportType

Plugins/Experimental/ProceduralVegetationEditor/Source/ProceduralVegetation/Public/Nodes/PVBaseSettings.h, строка 38 · function

```
ELevelViewportType UPVBaseSettings::GetPreferredViewportType() const
```

AST · строки 38–38

```
38 Возвращает ELevelViewportType::LVT_None
```

<a id="sym-313033"></a>

## UPVBaseSettings::IsInspectionLocked

Plugins/Experimental/ProceduralVegetationEditor/Source/ProceduralVegetation/Public/Nodes/PVBaseSettings.h, строка 40 · function

```
bool UPVBaseSettings::IsInspectionLocked() const
```

AST · строки 40–40

```
40 Возвращает bLockInspection
```

<a id="sym-313034"></a>

## UPVBaseSettings::SetInspectionLocked

Plugins/Experimental/ProceduralVegetationEditor/Source/ProceduralVegetation/Public/Nodes/PVBaseSettings.h, строка 41 · function

```
void UPVBaseSettings::SetInspectionLocked(bool bInLocked)
```

Выполняет присваивание bLockInspection из bInLocked. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 41–41

```
41 Записывает в bLockInspection значение bInLocked
```

<a id="sym-313035"></a>

## UPVBaseSettings::PostEditChangeProperty

Plugins/Experimental/ProceduralVegetationEditor/Source/ProceduralVegetation/Public/Nodes/PVBaseSettings.h, строка 43 · prototype

```
void UPVBaseSettings::PostEditChangeProperty(FPropertyChangedEvent & PropertyChangedEvent)
```

[Разбор связанной реализации](symbols-0312.md#sym-311874)

<a id="sym-313036"></a>

## UPVBaseSettings::GetNodeToolStartBehaviour

Plugins/Experimental/ProceduralVegetationEditor/Source/ProceduralVegetation/Public/Nodes/PVBaseSettings.h, строка 45 · function

```
EPCGNodeToolStartBehavior UPVBaseSettings::GetNodeToolStartBehaviour() const
```

AST · строки 45–45

```
45 Возвращает EPCGNodeToolStartBehavior::OnInspect
```

<a id="sym-313037"></a>

## UPVBaseSettings::InputPinProperties

Plugins/Experimental/ProceduralVegetationEditor/Source/ProceduralVegetation/Public/Nodes/PVBaseSettings.h, строка 49 · prototype

```
TArray<FPCGPinProperties> UPVBaseSettings::InputPinProperties() const
```

[Разбор связанной реализации](symbols-0312.md#sym-311870)

<a id="sym-313038"></a>

## UPVBaseSettings::OutputPinProperties

Plugins/Experimental/ProceduralVegetationEditor/Source/ProceduralVegetation/Public/Nodes/PVBaseSettings.h, строка 50 · prototype

```
TArray<FPCGPinProperties> UPVBaseSettings::OutputPinProperties() const
```

[Разбор связанной реализации](symbols-0312.md#sym-311871)

<a id="sym-313039"></a>

## UPVBaseSettings::CreateElement

Plugins/Experimental/ProceduralVegetationEditor/Source/ProceduralVegetation/Public/Nodes/PVBaseSettings.h, строка 51 · prototype

```
FPCGElementPtr UPVBaseSettings::CreateElement() const
```

[Разбор связанной реализации](symbols-0312.md#sym-311875)

<a id="sym-313040"></a>

## UPVBaseSettings::HasExecutionDependencyPin

Plugins/Experimental/ProceduralVegetationEditor/Source/ProceduralVegetation/Public/Nodes/PVBaseSettings.h, строка 52 · function

```
bool UPVBaseSettings::HasExecutionDependencyPin() const
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 52–52

```
52 Возвращает false
```

<a id="sym-313041"></a>

## UPVBaseSettings::GetInputPinTypeIdentifier

Plugins/Experimental/ProceduralVegetationEditor/Source/ProceduralVegetation/Public/Nodes/PVBaseSettings.h, строка 54 · prototype

```
FPCGDataTypeIdentifier UPVBaseSettings::GetInputPinTypeIdentifier() const
```

[Разбор связанной реализации](symbols-0312.md#sym-311872)

<a id="sym-313042"></a>

## UPVBaseSettings::GetOutputPinTypeIdentifier

Plugins/Experimental/ProceduralVegetationEditor/Source/ProceduralVegetation/Public/Nodes/PVBaseSettings.h, строка 55 · prototype

```
FPCGDataTypeIdentifier UPVBaseSettings::GetOutputPinTypeIdentifier() const
```

[Разбор связанной реализации](symbols-0312.md#sym-311873)

<a id="sym-313043"></a>

## FPVBaseElement::PostExecuteInternal

Plugins/Experimental/ProceduralVegetationEditor/Source/ProceduralVegetation/Public/Nodes/PVBaseSettings.h, строка 78 · prototype

```
void FPVBaseElement::PostExecuteInternal(FPCGContext * InContext) const
```

[Разбор связанной реализации](symbols-0312.md#sym-311876)

<a id="sym-313044"></a>

## FPVBaseElement::ExecuteInternal

Plugins/Experimental/ProceduralVegetationEditor/Source/ProceduralVegetation/Public/Nodes/PVBaseSettings.h, строка 79 · prototype

```
bool FPVBaseElement::ExecuteInternal(FPCGContext * Context) const
```

[Разбор связанной реализации](symbols-0312.md#sym-311877)

<a id="sym-313045"></a>

## UPVExportSettings::UPVExportSettings

Plugins/Experimental/ProceduralVegetationEditor/Source/ProceduralVegetation/Public/Nodes/PVExportSettings.h, строка 15 · prototype

```
UPVExportSettings::UPVExportSettings()
```

[Разбор связанной реализации](symbols-0312.md#sym-311920)

<a id="sym-313046"></a>

## UPVExportSettings::GetDefaultNodeName

Plugins/Experimental/ProceduralVegetationEditor/Source/ProceduralVegetation/Public/Nodes/PVExportSettings.h, строка 18 · function

```
FName UPVExportSettings::GetDefaultNodeName() const
```

AST · строки 18–18

```
18 Возвращает ExportSettings.MeshName.IsNone() ? "Export" : ExportSettings.MeshName
```

<a id="sym-313047"></a>

## UPVExportSettings::GetDefaultNodeTitle

Plugins/Experimental/ProceduralVegetationEditor/Source/ProceduralVegetation/Public/Nodes/PVExportSettings.h, строка 19 · prototype

```
FText UPVExportSettings::GetDefaultNodeTitle() const
```

[Разбор связанной реализации](symbols-0312.md#sym-311918)

<a id="sym-313048"></a>

## UPVExportSettings::GetNodeTooltipText

Plugins/Experimental/ProceduralVegetationEditor/Source/ProceduralVegetation/Public/Nodes/PVExportSettings.h, строка 20 · prototype

```
FText UPVExportSettings::GetNodeTooltipText() const
```

[Разбор связанной реализации](symbols-0312.md#sym-311919)

<a id="sym-313049"></a>

## UPVExportSettings::GetType

Plugins/Experimental/ProceduralVegetationEditor/Source/ProceduralVegetation/Public/Nodes/PVExportSettings.h, строка 21 · function

```
EPCGSettingsType UPVExportSettings::GetType() const
```

AST · строки 21–21

```
21 Возвращает EPCGSettingsType::InputOutput
```

<a id="sym-313050"></a>

## UPVExportSettings::GetNodeTitleColor

Plugins/Experimental/ProceduralVegetationEditor/Source/ProceduralVegetation/Public/Nodes/PVExportSettings.h, строка 22 · prototype

```
FLinearColor UPVExportSettings::GetNodeTitleColor() const
```

[Разбор связанной реализации](symbols-0312.md#sym-311916)

<a id="sym-313051"></a>

## UPVExportSettings::GetCategoryOverride

Plugins/Experimental/ProceduralVegetationEditor/Source/ProceduralVegetation/Public/Nodes/PVExportSettings.h, строка 23 · prototype

```
FText UPVExportSettings::GetCategoryOverride() const
```

[Разбор связанной реализации](symbols-0312.md#sym-311917)

<a id="sym-313052"></a>

## UPVExportSettings::GetSupportedRenderTypes

Plugins/Experimental/ProceduralVegetationEditor/Source/ProceduralVegetation/Public/Nodes/PVExportSettings.h, строка 24 · function

```
TArray<EPVRenderType> UPVExportSettings::GetSupportedRenderTypes() const
```

AST · строки 24–24

```
24 Возвращает TArray{EPVRenderType::PointData, EPVRenderType::Foliage, EPVRenderType::FoliageGrid, EPVRenderType::FoliageAttachments, EPVRenderType::Mesh, EPVRenderType::Bones}
```

<a id="sym-313053"></a>

## UPVExportSettings::GetDefaultRenderType

Plugins/Experimental/ProceduralVegetationEditor/Source/ProceduralVegetation/Public/Nodes/PVExportSettings.h, строка 25 · function

```
TArray<EPVRenderType> UPVExportSettings::GetDefaultRenderType() const
```

AST · строки 25–25

```
25 Возвращает TArray{EPVRenderType::Foliage, EPVRenderType::Mesh}
```

<a id="sym-313054"></a>

## UPVExportSettings::GetInputPinTypeIdentifier

Plugins/Experimental/ProceduralVegetationEditor/Source/ProceduralVegetation/Public/Nodes/PVExportSettings.h, строка 29 · prototype

```
FPCGDataTypeIdentifier UPVExportSettings::GetInputPinTypeIdentifier() const
```

[Разбор связанной реализации](symbols-0312.md#sym-311921)

<a id="sym-313055"></a>

## UPVExportSettings::OutputPinProperties

Plugins/Experimental/ProceduralVegetationEditor/Source/ProceduralVegetation/Public/Nodes/PVExportSettings.h, строка 30 · prototype

```
TArray<FPCGPinProperties> UPVExportSettings::OutputPinProperties() const
```

[Разбор связанной реализации](symbols-0312.md#sym-311922)

<a id="sym-313056"></a>

## UPVExportSettings::CreateElement

Plugins/Experimental/ProceduralVegetationEditor/Source/ProceduralVegetation/Public/Nodes/PVExportSettings.h, строка 32 · prototype

```
FPCGElementPtr UPVExportSettings::CreateElement() const
```

[Разбор связанной реализации](symbols-0312.md#sym-311923)

<a id="sym-313057"></a>

## UPVExportSettings::PostEditChangeProperty

Plugins/Experimental/ProceduralVegetationEditor/Source/ProceduralVegetation/Public/Nodes/PVExportSettings.h, строка 35 · prototype

```
void UPVExportSettings::PostEditChangeProperty(FPropertyChangedEvent & PropertyChangedEvent)
```

[Разбор связанной реализации](symbols-0312.md#sym-311924)

<a id="sym-313058"></a>

## UPVExportSettings::GetChangeTypeForProperty

Plugins/Experimental/ProceduralVegetationEditor/Source/ProceduralVegetation/Public/Nodes/PVExportSettings.h, строка 36 · prototype

```
EPCGChangeType UPVExportSettings::GetChangeTypeForProperty(FPropertyChangedEvent & PropertyChangedEvent) const
```

[Разбор связанной реализации](symbols-0312.md#sym-311925)

<a id="sym-313059"></a>

## FPVExportElement::ExecuteInternal

Plugins/Experimental/ProceduralVegetationEditor/Source/ProceduralVegetation/Public/Nodes/PVExportSettings.h, строка 46 · prototype

```
bool FPVExportElement::ExecuteInternal(FPCGContext * Context) const
```

[Разбор связанной реализации](symbols-0312.md#sym-311926)

<a id="sym-313060"></a>

## FPVExportElement::CanExecuteOnlyOnMainThread

Plugins/Experimental/ProceduralVegetationEditor/Source/ProceduralVegetation/Public/Nodes/PVExportSettings.h, строка 48 · function

```
bool FPVExportElement::CanExecuteOnlyOnMainThread(FPCGContext * Context) const
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 48–48

```
48 Возвращает true
```

<a id="sym-313061"></a>

## UPVManualEditSettings::GetDefaultNodeName

Plugins/Experimental/ProceduralVegetationEditor/Source/ProceduralVegetation/Public/Nodes/PVManualEditSettings.h, строка 102 · prototype

```
FName UPVManualEditSettings::GetDefaultNodeName() const
```

[Разбор связанной реализации](symbols-0313.md#sym-312195)

<a id="sym-313062"></a>

## UPVManualEditSettings::GetNodeTooltipText

Plugins/Experimental/ProceduralVegetationEditor/Source/ProceduralVegetation/Public/Nodes/PVManualEditSettings.h, строка 103 · prototype

```
FText UPVManualEditSettings::GetNodeTooltipText() const
```

[Разбор связанной реализации](symbols-0313.md#sym-312196)

<a id="sym-313063"></a>

## UPVManualEditSettings::GetNodeTitleColor

Plugins/Experimental/ProceduralVegetationEditor/Source/ProceduralVegetation/Public/Nodes/PVManualEditSettings.h, строка 104 · prototype

```
FLinearColor UPVManualEditSettings::GetNodeTitleColor() const
```

[Разбор связанной реализации](symbols-0313.md#sym-312197)

<a id="sym-313064"></a>

## UPVManualEditSettings::GetCategoryOverride

Plugins/Experimental/ProceduralVegetationEditor/Source/ProceduralVegetation/Public/Nodes/PVManualEditSettings.h, строка 105 · prototype

```
FText UPVManualEditSettings::GetCategoryOverride() const
```

[Разбор связанной реализации](symbols-0313.md#sym-312198)

<a id="sym-313065"></a>

## UPVManualEditSettings::GetDefaultRenderType

Plugins/Experimental/ProceduralVegetationEditor/Source/ProceduralVegetation/Public/Nodes/PVManualEditSettings.h, строка 107 · function

```
TArray<EPVRenderType> UPVManualEditSettings::GetDefaultRenderType() const
```

AST · строки 107–107

```
107 Возвращает TArray{ EPVRenderType::BoundingBoxOnly }
```

<a id="sym-313066"></a>

## UPVManualEditSettings::GetInputPinTypeIdentifier

Plugins/Experimental/ProceduralVegetationEditor/Source/ProceduralVegetation/Public/Nodes/PVManualEditSettings.h, строка 111 · prototype

```
FPCGDataTypeIdentifier UPVManualEditSettings::GetInputPinTypeIdentifier() const
```

[Разбор связанной реализации](symbols-0313.md#sym-312199)

<a id="sym-313067"></a>

## UPVManualEditSettings::GetOutputPinTypeIdentifier

Plugins/Experimental/ProceduralVegetationEditor/Source/ProceduralVegetation/Public/Nodes/PVManualEditSettings.h, строка 112 · prototype

```
FPCGDataTypeIdentifier UPVManualEditSettings::GetOutputPinTypeIdentifier() const
```

[Разбор связанной реализации](symbols-0313.md#sym-312200)

<a id="sym-313068"></a>

## UPVManualEditSettings::CreateElement

Plugins/Experimental/ProceduralVegetationEditor/Source/ProceduralVegetation/Public/Nodes/PVManualEditSettings.h, строка 114 · prototype

```
FPCGElementPtr UPVManualEditSettings::CreateElement() const
```

[Разбор связанной реализации](symbols-0313.md#sym-312203)

<a id="sym-313069"></a>

## UPVManualEditSettings::ClearTranformations

Plugins/Experimental/ProceduralVegetationEditor/Source/ProceduralVegetation/Public/Nodes/PVManualEditSettings.h, строка 119 · prototype

```
void UPVManualEditSettings::ClearTranformations()
```

[Разбор связанной реализации](symbols-0313.md#sym-312201)

<a id="sym-313070"></a>

## UPVManualEditSettings::ClearRemovals

Plugins/Experimental/ProceduralVegetationEditor/Source/ProceduralVegetation/Public/Nodes/PVManualEditSettings.h, строка 122 · prototype

```
void UPVManualEditSettings::ClearRemovals()
```

[Разбор связанной реализации](symbols-0313.md#sym-312202)

<a id="sym-313071"></a>

## FPVManualEditElement::ExecuteInternal

Plugins/Experimental/ProceduralVegetationEditor/Source/ProceduralVegetation/Public/Nodes/PVManualEditSettings.h, строка 132 · prototype

```
bool FPVManualEditElement::ExecuteInternal(FPCGContext * InContext) const
```

[Разбор связанной реализации](symbols-0313.md#sym-312204)

<a id="sym-313072"></a>

## UPVObjectInteractionSettings::GetDefaultNodeName

Plugins/Experimental/ProceduralVegetationEditor/Source/ProceduralVegetation/Public/Nodes/PVObjectInteractionSettings.h, строка 54 · function

```
FName UPVObjectInteractionSettings::GetDefaultNodeName() const
```

AST · строки 54–57

```
56 Возвращает FName(TEXT("Object Interaction"))
```

<a id="sym-313073"></a>

## UPVObjectInteractionSettings::GetNodeTooltipText

Plugins/Experimental/ProceduralVegetationEditor/Source/ProceduralVegetation/Public/Nodes/PVObjectInteractionSettings.h, строка 59 · function

```
FText UPVObjectInteractionSettings::GetNodeTooltipText() const
```

AST · строки 59–65

```
61 Возвращает NSLOCTEXT("PVObjectInteractionSettings", "NodeTooltip", "Make the plant respond to collider volumes (avoid, trim inside, or trim outside).\n\n" "Defines collision volumes the grown plant must respect. Each collider can avoid (branches grow around it), trim outside (keep only growth inside the volume), or trim inside (keep only growth outside). " "Useful for plants growing past obstacles, topiary shaping, or carving clearance volumes for windows/walkways.")
```

<a id="sym-313074"></a>

## UPVObjectInteractionSettings::GetNodeTitleColor

Plugins/Experimental/ProceduralVegetationEditor/Source/ProceduralVegetation/Public/Nodes/PVObjectInteractionSettings.h, строка 67 · prototype

```
FLinearColor UPVObjectInteractionSettings::GetNodeTitleColor() const
```

[Разбор связанной реализации](symbols-0313.md#sym-312240)

<a id="sym-313075"></a>

## UPVObjectInteractionSettings::GetCategoryOverride

Plugins/Experimental/ProceduralVegetationEditor/Source/ProceduralVegetation/Public/Nodes/PVObjectInteractionSettings.h, строка 69 · prototype

```
FText UPVObjectInteractionSettings::GetCategoryOverride() const
```

[Разбор связанной реализации](symbols-0313.md#sym-312241)

<a id="sym-313076"></a>

## UPVObjectInteractionSettings::GetDefaultRenderType

Plugins/Experimental/ProceduralVegetationEditor/Source/ProceduralVegetation/Public/Nodes/PVObjectInteractionSettings.h, строка 71 · function

```
TArray<EPVRenderType> UPVObjectInteractionSettings::GetDefaultRenderType() const
```

AST · строки 71–74

```
73 Возвращает TArray{EPVRenderType::PointData}
```

<a id="sym-313077"></a>

## UPVObjectInteractionSettings::GetInputPinTypeIdentifier

Plugins/Experimental/ProceduralVegetationEditor/Source/ProceduralVegetation/Public/Nodes/PVObjectInteractionSettings.h, строка 78 · prototype

```
FPCGDataTypeIdentifier UPVObjectInteractionSettings::GetInputPinTypeIdentifier() const
```

[Разбор связанной реализации](symbols-0313.md#sym-312236)

<a id="sym-313078"></a>

## UPVObjectInteractionSettings::GetOutputPinTypeIdentifier

Plugins/Experimental/ProceduralVegetationEditor/Source/ProceduralVegetation/Public/Nodes/PVObjectInteractionSettings.h, строка 79 · prototype

```
FPCGDataTypeIdentifier UPVObjectInteractionSettings::GetOutputPinTypeIdentifier() const
```

[Разбор связанной реализации](symbols-0313.md#sym-312237)

<a id="sym-313079"></a>

## UPVObjectInteractionSettings::CreateElement

Plugins/Experimental/ProceduralVegetationEditor/Source/ProceduralVegetation/Public/Nodes/PVObjectInteractionSettings.h, строка 81 · prototype

```
FPCGElementPtr UPVObjectInteractionSettings::CreateElement() const
```

[Разбор связанной реализации](symbols-0313.md#sym-312238)

<a id="sym-313080"></a>

## FPVObjectInteractionElement::ExecuteInternal

Plugins/Experimental/ProceduralVegetationEditor/Source/ProceduralVegetation/Public/Nodes/PVObjectInteractionSettings.h, строка 96 · prototype

```
bool FPVObjectInteractionElement::ExecuteInternal(FPCGContext * InContext) const
```

[Разбор связанной реализации](symbols-0313.md#sym-312239)

<a id="sym-313081"></a>

## UPVPointScatterSettings::UPVPointScatterSettings

Plugins/Experimental/ProceduralVegetationEditor/Source/ProceduralVegetation/Public/Nodes/PVPointScatterSettings.h, строка 13 · prototype

```
UPVPointScatterSettings::UPVPointScatterSettings(const FObjectInitializer & InObjectInitializer)
```

[Разбор связанной реализации](symbols-0313.md#sym-312265)

<a id="sym-313082"></a>

## UPVPointScatterSettings::IsDynamicGraph

Plugins/Experimental/ProceduralVegetationEditor/Source/ProceduralVegetation/Public/Nodes/PVPointScatterSettings.h, строка 15 · function

```
bool UPVPointScatterSettings::IsDynamicGraph() const
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 15–15

```
15 Возвращает true
```

<a id="sym-313083"></a>

## UPVPointScatterSettings::GetAdditionalTitleInformation

Plugins/Experimental/ProceduralVegetationEditor/Source/ProceduralVegetation/Public/Nodes/PVPointScatterSettings.h, строка 16 · function

```
FString UPVPointScatterSettings::GetAdditionalTitleInformation() const
```

Возвращает результат FString с аргументами "". Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 16–16

```
16 Возвращает FString("")
```

<a id="sym-313084"></a>

## UPVPointScatterSettings::GetDefaultNodeName

Plugins/Experimental/ProceduralVegetationEditor/Source/ProceduralVegetation/Public/Nodes/PVPointScatterSettings.h, строка 19 · function

```
FName UPVPointScatterSettings::GetDefaultNodeName() const
```

AST · строки 19–19

```
19 Возвращает FName(TEXT("PointScatter"))
```

<a id="sym-313085"></a>

## UPVPointScatterSettings::GetDefaultNodeTitle

Plugins/Experimental/ProceduralVegetationEditor/Source/ProceduralVegetation/Public/Nodes/PVPointScatterSettings.h, строка 20 · function

```
FText UPVPointScatterSettings::GetDefaultNodeTitle() const
```

Возвращает результат NSLOCTEXT с аргументами "UPVPointScatterSettings", "NodeTitle", "Point Scatter". Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 20–20

```
20 Возвращает NSLOCTEXT("UPVPointScatterSettings", "NodeTitle", "Point Scatter")
```

<a id="sym-313086"></a>

## UPVPointScatterSettings::GetNodeTooltipText

Plugins/Experimental/ProceduralVegetationEditor/Source/ProceduralVegetation/Public/Nodes/PVPointScatterSettings.h, строка 21 · function

```
FText UPVPointScatterSettings::GetNodeTooltipText() const
```

AST · строки 21–27

```
23 Возвращает NSLOCTEXT("UPVPointScatterSettings", "NodeTooltip", "Scatter points using a configured PCG graph (for use as seeds).\n\n" "Wraps an underlying PCG Graph that emits scattered points. Useful for generating seed positions across an area. " "The configuration of the underlying PCG graph determines the scatter behavior — density, area, randomness, etc.")
```

<a id="sym-313087"></a>

## UPVPointScatterSettings::GetNodeTitleColor

Plugins/Experimental/ProceduralVegetationEditor/Source/ProceduralVegetation/Public/Nodes/PVPointScatterSettings.h, строка 28 · prototype

```
FLinearColor UPVPointScatterSettings::GetNodeTitleColor() const
```

[Разбор связанной реализации](symbols-0313.md#sym-312269)

<a id="sym-313088"></a>

## UPVPointScatterSettings::GetType

Plugins/Experimental/ProceduralVegetationEditor/Source/ProceduralVegetation/Public/Nodes/PVPointScatterSettings.h, строка 29 · function

```
EPCGSettingsType UPVPointScatterSettings::GetType() const
```

AST · строки 29–29

```
29 Возвращает EPCGSettingsType::Spatial
```

<a id="sym-313089"></a>

## UPVPointScatterSettings::GetPinExtraIcon

Plugins/Experimental/ProceduralVegetationEditor/Source/ProceduralVegetation/Public/Nodes/PVPointScatterSettings.h, строка 30 · function

```
bool UPVPointScatterSettings::GetPinExtraIcon(const UPCGPin * InPin,FName & OutExtraIcon,FText & OutTooltip) const
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 30–30

```
30 Возвращает false
```

<a id="sym-313090"></a>

## UPVPointScatterSettings::CreateElement

Plugins/Experimental/ProceduralVegetationEditor/Source/ProceduralVegetation/Public/Nodes/PVPointScatterSettings.h, строка 36 · prototype

```
FPCGElementPtr UPVPointScatterSettings::CreateElement() const
```

[Разбор связанной реализации](symbols-0313.md#sym-312267)

<a id="sym-313091"></a>

## UPVPointScatterSettings::HasExecutionDependencyPin

Plugins/Experimental/ProceduralVegetationEditor/Source/ProceduralVegetation/Public/Nodes/PVPointScatterSettings.h, строка 37 · function

```
bool UPVPointScatterSettings::HasExecutionDependencyPin() const
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 37–37

```
37 Возвращает false
```

<a id="sym-313092"></a>

## FPVPointScatterElement::ExecuteInternal

Plugins/Experimental/ProceduralVegetationEditor/Source/ProceduralVegetation/Public/Nodes/PVPointScatterSettings.h, строка 43 · prototype

```
bool FPVPointScatterElement::ExecuteInternal(FPCGContext * InContext) const
```

[Разбор связанной реализации](symbols-0313.md#sym-312268)

<a id="sym-313093"></a>

## IPVRenderSettings::GetDefaultRenderType

Plugins/Experimental/ProceduralVegetationEditor/Source/ProceduralVegetation/Public/Nodes/PVRenderSettings.h, строка 27 · prototype

```
TArray<EPVRenderType> IPVRenderSettings::GetDefaultRenderType() const
```

Явное объявление · строки 27–27

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-313094"></a>

## IPVRenderSettings::GetSupportedRenderTypes

Plugins/Experimental/ProceduralVegetationEditor/Source/ProceduralVegetation/Public/Nodes/PVRenderSettings.h, строка 28 · prototype

```
TArray<EPVRenderType> IPVRenderSettings::GetSupportedRenderTypes() const
```

Явное объявление · строки 28–28

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-313095"></a>

## IPVRenderSettings::GetCurrentRenderTypes

Plugins/Experimental/ProceduralVegetationEditor/Source/ProceduralVegetation/Public/Nodes/PVRenderSettings.h, строка 29 · prototype

```
TArray<EPVRenderType> IPVRenderSettings::GetCurrentRenderTypes() const
```

Явное объявление · строки 29–29

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-313096"></a>

## IPVRenderSettings::GetViewportObjects

Plugins/Experimental/ProceduralVegetationEditor/Source/ProceduralVegetation/Public/Nodes/PVRenderSettings.h, строка 30 · prototype

```
TMap<UObject *,FTransform> IPVRenderSettings::GetViewportObjects() const
```

Явное объявление · строки 30–30

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-313097"></a>

## IPVRenderSettings::SetCurrentRenderType

Plugins/Experimental/ProceduralVegetationEditor/Source/ProceduralVegetation/Public/Nodes/PVRenderSettings.h, строка 31 · prototype

```
void IPVRenderSettings::SetCurrentRenderType(TArray<EPVRenderType> InRenderTypes)
```

Явное объявление · строки 31–31

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-313098"></a>

## IPVRenderSettings::GetDebugVisualizationSettings

Plugins/Experimental/ProceduralVegetationEditor/Source/ProceduralVegetation/Public/Nodes/PVRenderSettings.h, строка 32 · prototype

```
const FPVDebugSettings & IPVRenderSettings::GetDebugVisualizationSettings() const
```

Явное объявление · строки 32–32

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-313099"></a>

## IPVRenderSettings::GetPreferredViewportType

Plugins/Experimental/ProceduralVegetationEditor/Source/ProceduralVegetation/Public/Nodes/PVRenderSettings.h, строка 33 · prototype

```
ELevelViewportType IPVRenderSettings::GetPreferredViewportType() const
```

Явное объявление · строки 33–33

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-313100"></a>

## IPVRenderSettings::IsDebug

Plugins/Experimental/ProceduralVegetationEditor/Source/ProceduralVegetation/Public/Nodes/PVRenderSettings.h, строка 35 · prototype

```
bool IPVRenderSettings::IsDebug() const
```

Явное объявление · строки 35–35

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-313101"></a>

## IPVRenderSettings::IsCollectionRenderingEnabled

Plugins/Experimental/ProceduralVegetationEditor/Source/ProceduralVegetation/Public/Nodes/PVRenderSettings.h, строка 36 · prototype

```
bool IPVRenderSettings::IsCollectionRenderingEnabled() const
```

Явное объявление · строки 36–36

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-313102"></a>

## IPVRenderSettings::IsVisualizationCollectionsRenderingEnabled

Plugins/Experimental/ProceduralVegetationEditor/Source/ProceduralVegetation/Public/Nodes/PVRenderSettings.h, строка 37 · prototype

```
bool IPVRenderSettings::IsVisualizationCollectionsRenderingEnabled() const
```

Явное объявление · строки 37–37

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-313103"></a>

## IPVRenderSettings::IsInspectionLocked

Plugins/Experimental/ProceduralVegetationEditor/Source/ProceduralVegetation/Public/Nodes/PVRenderSettings.h, строка 39 · function

```
bool IPVRenderSettings::IsInspectionLocked() const
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 39–39

```
39 Возвращает false
```

<a id="sym-313104"></a>

## IPVRenderSettings::SetInspectionLocked

Plugins/Experimental/ProceduralVegetationEditor/Source/ProceduralVegetation/Public/Nodes/PVRenderSettings.h, строка 40 · function

```
void IPVRenderSettings::SetInspectionLocked(bool bInLocked)
```

AST · строки 40–40

```
40 Пустое тело функции.
```

<a id="sym-313105"></a>

## UPVSubgraphSettings::UPVSubgraphSettings

Plugins/Experimental/ProceduralVegetationEditor/Source/ProceduralVegetation/Public/Nodes/PVSubgraphSettings.h, строка 20 · prototype

```
UPVSubgraphSettings::UPVSubgraphSettings(const FObjectInitializer & InObjectInitializer)
```

[Разбор связанной реализации](symbols-0313.md#sym-312442)

<a id="sym-313106"></a>

## UPVSubgraphSettings::GetDefaultNodeName

Plugins/Experimental/ProceduralVegetationEditor/Source/ProceduralVegetation/Public/Nodes/PVSubgraphSettings.h, строка 23 · function

```
FName UPVSubgraphSettings::GetDefaultNodeName() const
```

AST · строки 23–23

```
23 Возвращает FName(TEXT("ProceduralVegetationSubgraph"))
```

<a id="sym-313107"></a>

## UPVSubgraphSettings::GetDefaultNodeTitle

Plugins/Experimental/ProceduralVegetationEditor/Source/ProceduralVegetation/Public/Nodes/PVSubgraphSettings.h, строка 24 · function

```
FText UPVSubgraphSettings::GetDefaultNodeTitle() const
```

Возвращает результат NSLOCTEXT с аргументами "PVSubgraphSettings", "NodeTitle", "Subgraph". Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 24–24

```
24 Возвращает NSLOCTEXT("PVSubgraphSettings", "NodeTitle", "Subgraph")
```

<a id="sym-313108"></a>

## UPVSubgraphSettings::GetNodeTooltipText

Plugins/Experimental/ProceduralVegetationEditor/Source/ProceduralVegetation/Public/Nodes/PVSubgraphSettings.h, строка 25 · function

```
FText UPVSubgraphSettings::GetNodeTooltipText() const
```

Возвращает результат NSLOCTEXT с аргументами "PVSubgraphSettings", "NodeTooltip", "Embed a reusable PVE graph as a single node.\n\n" "Wraps a saved Procedural Vegetation graph asset as a node in the current graph. Inputs are forwarded to the subgraph; outputs are forwarded back. " "Use to share complex configurations across multiple plants, or to package frequently-used node chains into reusable components.". Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 25–31

```
27 Возвращает NSLOCTEXT("PVSubgraphSettings", "NodeTooltip", "Embed a reusable PVE graph as a single node.\n\n" "Wraps a saved Procedural Vegetation graph asset as a node in the current graph. Inputs are forwarded to the subgraph; outputs are forwarded back. " "Use to share complex configurations across multiple plants, or to package frequently-used node chains into reusable components.")
```

<a id="sym-313109"></a>

## UPVSubgraphSettings::GetNodeTitleColor

Plugins/Experimental/ProceduralVegetationEditor/Source/ProceduralVegetation/Public/Nodes/PVSubgraphSettings.h, строка 32 · prototype

```
FLinearColor UPVSubgraphSettings::GetNodeTitleColor() const
```

[Разбор связанной реализации](symbols-0313.md#sym-312438)

<a id="sym-313110"></a>

## UPVSubgraphSettings::GetType

Plugins/Experimental/ProceduralVegetationEditor/Source/ProceduralVegetation/Public/Nodes/PVSubgraphSettings.h, строка 33 · function

```
EPCGSettingsType UPVSubgraphSettings::GetType() const
```

AST · строки 33–33

```
33 Возвращает EPCGSettingsType::Subgraph
```

<a id="sym-313111"></a>

## UPVSubgraphSettings::GetJumpTargetForDoubleClick

Plugins/Experimental/ProceduralVegetationEditor/Source/ProceduralVegetation/Public/Nodes/PVSubgraphSettings.h, строка 34 · prototype

```
UObject * UPVSubgraphSettings::GetJumpTargetForDoubleClick() const
```

[Разбор связанной реализации](symbols-0313.md#sym-312441)

<a id="sym-313112"></a>

## UPVSubgraphSettings::GetPinExtraIcon

Plugins/Experimental/ProceduralVegetationEditor/Source/ProceduralVegetation/Public/Nodes/PVSubgraphSettings.h, строка 35 · function

```
bool UPVSubgraphSettings::GetPinExtraIcon(const UPCGPin * InPin,FName & OutExtraIcon,FText & OutTooltip) const
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 35–35

```
35 Возвращает false
```

<a id="sym-313113"></a>

## UPVSubgraphSettings::GetSupportedRenderTypes

Plugins/Experimental/ProceduralVegetationEditor/Source/ProceduralVegetation/Public/Nodes/PVSubgraphSettings.h, строка 37 · function

```
TArray<EPVRenderType> UPVSubgraphSettings::GetSupportedRenderTypes() const
```

AST · строки 37–37

```
37 Возвращает TArray{EPVRenderType::PointData, EPVRenderType::Foliage, EPVRenderType::FoliageGrid, EPVRenderType::FoliageAttachments, EPVRenderType::Mesh, EPVRenderType::Bones}
```

<a id="sym-313114"></a>

## UPVSubgraphSettings::GetDefaultRenderType

Plugins/Experimental/ProceduralVegetationEditor/Source/ProceduralVegetation/Public/Nodes/PVSubgraphSettings.h, строка 38 · function

```
TArray<EPVRenderType> UPVSubgraphSettings::GetDefaultRenderType() const
```

AST · строки 38–38

```
38 Возвращает TArray{EPVRenderType::PointData}
```

<a id="sym-313115"></a>

## UPVSubgraphSettings::GetCurrentRenderTypes

Plugins/Experimental/ProceduralVegetationEditor/Source/ProceduralVegetation/Public/Nodes/PVSubgraphSettings.h, строка 39 · function

```
TArray<EPVRenderType> UPVSubgraphSettings::GetCurrentRenderTypes() const
```

AST · строки 39–39

```
39 Возвращает Visualization.CurrentRenderType
```

<a id="sym-313116"></a>

## UPVSubgraphSettings::GetViewportObjects

Plugins/Experimental/ProceduralVegetationEditor/Source/ProceduralVegetation/Public/Nodes/PVSubgraphSettings.h, строка 40 · function

```
TMap<UObject *,FTransform> UPVSubgraphSettings::GetViewportObjects() const
```

AST · строки 40–40

```
40 Возвращает TMap<UObject*, FTransform>()
```

<a id="sym-313117"></a>

## UPVSubgraphSettings::SetCurrentRenderType

Plugins/Experimental/ProceduralVegetationEditor/Source/ProceduralVegetation/Public/Nodes/PVSubgraphSettings.h, строка 41 · prototype

```
void UPVSubgraphSettings::SetCurrentRenderType(TArray<EPVRenderType> InRenderTypes)
```

[Разбор связанной реализации](symbols-0313.md#sym-312443)

<a id="sym-313118"></a>

## UPVSubgraphSettings::GetDebugVisualizationSettings

Plugins/Experimental/ProceduralVegetationEditor/Source/ProceduralVegetation/Public/Nodes/PVSubgraphSettings.h, строка 43 · function

```
const FPVDebugSettings & UPVSubgraphSettings::GetDebugVisualizationSettings() const
```

Границы Ctags · строки 43–43

```
43 Возвращает Visualization.DebugSettings
```

<a id="sym-313119"></a>

## UPVSubgraphSettings::IsDebug

Plugins/Experimental/ProceduralVegetationEditor/Source/ProceduralVegetation/Public/Nodes/PVSubgraphSettings.h, строка 44 · function

```
bool UPVSubgraphSettings::IsDebug() const
```

AST · строки 44–44

```
44 Возвращает bDebug
```

<a id="sym-313120"></a>

## UPVSubgraphSettings::IsCollectionRenderingEnabled

Plugins/Experimental/ProceduralVegetationEditor/Source/ProceduralVegetation/Public/Nodes/PVSubgraphSettings.h, строка 45 · function

```
bool UPVSubgraphSettings::IsCollectionRenderingEnabled() const
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 45–45

```
45 Возвращает true
```

<a id="sym-313121"></a>

## UPVSubgraphSettings::IsVisualizationCollectionsRenderingEnabled

Plugins/Experimental/ProceduralVegetationEditor/Source/ProceduralVegetation/Public/Nodes/PVSubgraphSettings.h, строка 46 · function

```
bool UPVSubgraphSettings::IsVisualizationCollectionsRenderingEnabled() const
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 46–46

```
46 Возвращает true
```

<a id="sym-313122"></a>

## UPVSubgraphSettings::GetPreferredViewportType

Plugins/Experimental/ProceduralVegetationEditor/Source/ProceduralVegetation/Public/Nodes/PVSubgraphSettings.h, строка 47 · function

```
ELevelViewportType UPVSubgraphSettings::GetPreferredViewportType() const
```

AST · строки 47–47

```
47 Возвращает ELevelViewportType::LVT_Perspective
```

<a id="sym-313123"></a>

## UPVSubgraphSettings::IsInspectionLocked

Plugins/Experimental/ProceduralVegetationEditor/Source/ProceduralVegetation/Public/Nodes/PVSubgraphSettings.h, строка 49 · function

```
bool UPVSubgraphSettings::IsInspectionLocked() const
```

AST · строки 49–49

```
49 Возвращает bLockInspection
```

<a id="sym-313124"></a>

## UPVSubgraphSettings::SetInspectionLocked

Plugins/Experimental/ProceduralVegetationEditor/Source/ProceduralVegetation/Public/Nodes/PVSubgraphSettings.h, строка 50 · function

```
void UPVSubgraphSettings::SetInspectionLocked(bool bInLocked)
```

Выполняет присваивание bLockInspection из bInLocked. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 50–50

```
50 Записывает в bLockInspection значение bInLocked
```

<a id="sym-313125"></a>

## UPVSubgraphSettings::CreateNode

Plugins/Experimental/ProceduralVegetationEditor/Source/ProceduralVegetation/Public/Nodes/PVSubgraphSettings.h, строка 54 · prototype

```
UPCGNode * UPVSubgraphSettings::CreateNode() const
```

[Разбор связанной реализации](symbols-0313.md#sym-312444)

Комментарий исходника

```
~UPCGSettings interface implementation
```

<a id="sym-313126"></a>

## UPVSubgraphSettings::GetAdditionalTitleInformation

Plugins/Experimental/ProceduralVegetationEditor/Source/ProceduralVegetation/Public/Nodes/PVSubgraphSettings.h, строка 55 · prototype

```
FString UPVSubgraphSettings::GetAdditionalTitleInformation() const
```

[Разбор связанной реализации](symbols-0313.md#sym-312445)

<a id="sym-313127"></a>

## UPVSubgraphSettings::GetCurrentPinTypesID

Plugins/Experimental/ProceduralVegetationEditor/Source/ProceduralVegetation/Public/Nodes/PVSubgraphSettings.h, строка 56 · prototype

```
FPCGDataTypeIdentifier UPVSubgraphSettings::GetCurrentPinTypesID(const UPCGPin * InPin) const
```

[Разбор связанной реализации](symbols-0313.md#sym-312448)

<a id="sym-313128"></a>

## UPVSubgraphSettings::CreateElement

Plugins/Experimental/ProceduralVegetationEditor/Source/ProceduralVegetation/Public/Nodes/PVSubgraphSettings.h, строка 59 · prototype

```
FPCGElementPtr UPVSubgraphSettings::CreateElement() const
```

[Разбор связанной реализации](symbols-0313.md#sym-312446)

<a id="sym-313129"></a>

## UPVSubgraphSettings::SetSubgraphInternal

Plugins/Experimental/ProceduralVegetationEditor/Source/ProceduralVegetation/Public/Nodes/PVSubgraphSettings.h, строка 60 · prototype

```
void UPVSubgraphSettings::SetSubgraphInternal(UPCGGraphInterface * InGraph)
```

[Разбор связанной реализации](symbols-0313.md#sym-312449)

<a id="sym-313130"></a>

## UPVSubgraphSettings::HasExecutionDependencyPin

Plugins/Experimental/ProceduralVegetationEditor/Source/ProceduralVegetation/Public/Nodes/PVSubgraphSettings.h, строка 61 · function

```
bool UPVSubgraphSettings::HasExecutionDependencyPin() const
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 61–61

```
61 Возвращает false
```

<a id="sym-313131"></a>

## UPVSubgraphSettings::OutputPinProperties

Plugins/Experimental/ProceduralVegetationEditor/Source/ProceduralVegetation/Public/Nodes/PVSubgraphSettings.h, строка 62 · prototype

```
TArray<FPCGPinProperties> UPVSubgraphSettings::OutputPinProperties() const
```

[Разбор связанной реализации](symbols-0313.md#sym-312447)

<a id="sym-313132"></a>

## UPVSubgraphSettings::PostEditChangeProperty

Plugins/Experimental/ProceduralVegetationEditor/Source/ProceduralVegetation/Public/Nodes/PVSubgraphSettings.h, строка 65 · prototype

```
void UPVSubgraphSettings::PostEditChangeProperty(struct FPropertyChangedEvent & PropertyChangedEvent)
```

[Разбор связанной реализации](symbols-0313.md#sym-312439)

<a id="sym-313133"></a>

## UPVSubgraphSettings::GetChangeTypeForProperty

Plugins/Experimental/ProceduralVegetationEditor/Source/ProceduralVegetation/Public/Nodes/PVSubgraphSettings.h, строка 66 · prototype

```
EPCGChangeType UPVSubgraphSettings::GetChangeTypeForProperty(const FName & InPropertyName) const
```

[Разбор связанной реализации](symbols-0313.md#sym-312440)

<a id="sym-313134"></a>

## UPVSubgraphSettings::GetSubgraphInterface

Plugins/Experimental/ProceduralVegetationEditor/Source/ProceduralVegetation/Public/Nodes/PVSubgraphSettings.h, строка 75 · prototype

```
UPCGGraphInterface * UPVSubgraphSettings::GetSubgraphInterface() const
```

[Разбор связанной реализации](symbols-0313.md#sym-312435)

<a id="sym-313135"></a>

## UPVSubgraphSettings::GetOriginalSubgraphInterface

Plugins/Experimental/ProceduralVegetationEditor/Source/ProceduralVegetation/Public/Nodes/PVSubgraphSettings.h, строка 77 · function

```
UPCGGraphInterface * UPVSubgraphSettings::GetOriginalSubgraphInterface() const
```

Выбирает возвращаемое выражение по условию SubgraphInstance. При истинном условии вычисляется SubgraphInstance->GraphInstance, при ложном — nullptr.

AST · строки 77–80

```
79 Возвращает SubgraphInstance ? SubgraphInstance->GraphInstance : nullptr
```

<a id="sym-313136"></a>

## UPVSubgraphSettings::IsDynamicGraph

Plugins/Experimental/ProceduralVegetationEditor/Source/ProceduralVegetation/Public/Nodes/PVSubgraphSettings.h, строка 81 · function

```
bool UPVSubgraphSettings::IsDynamicGraph() const
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 81–81

```
81 Возвращает true
```

<a id="sym-313137"></a>

## FPVSubgraphElement::ExecuteInternal

Plugins/Experimental/ProceduralVegetationEditor/Source/ProceduralVegetation/Public/Nodes/PVSubgraphSettings.h, строка 99 · prototype

```
bool FPVSubgraphElement::ExecuteInternal(FPCGContext * InContext) const
```

[Разбор связанной реализации](symbols-0313.md#sym-312436)

<a id="sym-313138"></a>

## FPVSubgraphElement::PostExecuteInternal

Plugins/Experimental/ProceduralVegetationEditor/Source/ProceduralVegetation/Public/Nodes/PVSubgraphSettings.h, строка 100 · prototype

```
void FPVSubgraphElement::PostExecuteInternal(FPCGContext * InContext) const
```

[Разбор связанной реализации](symbols-0313.md#sym-312437)

<a id="sym-313139"></a>

## UPVTrunkTextureSetupSettings::UPVTrunkTextureSetupSettings

Plugins/Experimental/ProceduralVegetationEditor/Source/ProceduralVegetation/Public/Nodes/PVTrunkTextureSetupSettings.h, строка 15 · prototype

```
UPVTrunkTextureSetupSettings::UPVTrunkTextureSetupSettings()
```

[Разбор связанной реализации](symbols-0313.md#sym-312450)

<a id="sym-313140"></a>

## UPVTrunkTextureSetupSettings::GetDefaultNodeName

Plugins/Experimental/ProceduralVegetationEditor/Source/ProceduralVegetation/Public/Nodes/PVTrunkTextureSetupSettings.h, строка 18 · function

```
FName UPVTrunkTextureSetupSettings::GetDefaultNodeName() const
```

AST · строки 18–18

```
18 Возвращает FName(TEXT("TrunkTextureSetup"))
```

<a id="sym-313141"></a>

## UPVTrunkTextureSetupSettings::GetDefaultNodeTitle

Plugins/Experimental/ProceduralVegetationEditor/Source/ProceduralVegetation/Public/Nodes/PVTrunkTextureSetupSettings.h, строка 19 · function

```
FText UPVTrunkTextureSetupSettings::GetDefaultNodeTitle() const
```

Возвращает результат NSLOCTEXT с аргументами "PVTrunkTextureSetupSettings", "NodeTitle", "Trunk Texture Setup". Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 19–19

```
19 Возвращает NSLOCTEXT("PVTrunkTextureSetupSettings", "NodeTitle", "Trunk Texture Setup")
```

<a id="sym-313142"></a>

## UPVTrunkTextureSetupSettings::GetNodeTooltipText

Plugins/Experimental/ProceduralVegetationEditor/Source/ProceduralVegetation/Public/Nodes/PVTrunkTextureSetupSettings.h, строка 20 · function

```
FText UPVTrunkTextureSetupSettings::GetNodeTooltipText() const
```

AST · строки 20–26

```
22 Возвращает NSLOCTEXT("PVTrunkTextureSetupSettings", "NodeTooltip", "Bake or load trim sheet textures for plant materials.\n\n" "Generates trim sheet textures (or loads previously-baked ones) and outputs the trim sheet UV details that feed into the Mesh Builder's materials. " "Use Texture Create mode to bake fresh textures; switch to Texture Load to use baked output.")
```

<a id="sym-313143"></a>

## UPVTrunkTextureSetupSettings::GetNodeTitleColor

Plugins/Experimental/ProceduralVegetationEditor/Source/ProceduralVegetation/Public/Nodes/PVTrunkTextureSetupSettings.h, строка 27 · prototype

```
FLinearColor UPVTrunkTextureSetupSettings::GetNodeTitleColor() const
```

[Разбор связанной реализации](symbols-0313.md#sym-312451)

<a id="sym-313144"></a>

## UPVTrunkTextureSetupSettings::GetCategoryOverride

Plugins/Experimental/ProceduralVegetationEditor/Source/ProceduralVegetation/Public/Nodes/PVTrunkTextureSetupSettings.h, строка 28 · prototype

```
FText UPVTrunkTextureSetupSettings::GetCategoryOverride() const
```

[Разбор связанной реализации](symbols-0313.md#sym-312452)

<a id="sym-313145"></a>

## UPVTrunkTextureSetupSettings::GetDefaultRenderType

Plugins/Experimental/ProceduralVegetationEditor/Source/ProceduralVegetation/Public/Nodes/PVTrunkTextureSetupSettings.h, строка 30 · function

```
TArray<EPVRenderType> UPVTrunkTextureSetupSettings::GetDefaultRenderType() const
```

AST · строки 30–30

```
30 Возвращает TArray{ EPVRenderType::Textures }
```

<a id="sym-313146"></a>

## UPVTrunkTextureSetupSettings::PostEditChangeChainProperty

Plugins/Experimental/ProceduralVegetationEditor/Source/ProceduralVegetation/Public/Nodes/PVTrunkTextureSetupSettings.h, строка 31 · prototype

```
void UPVTrunkTextureSetupSettings::PostEditChangeChainProperty(struct FPropertyChangedChainEvent & PropertyChangedEvent)
```

[Разбор связанной реализации](symbols-0313.md#sym-312454)

<a id="sym-313147"></a>

## UPVTrunkTextureSetupSettings::PostLoad

Plugins/Experimental/ProceduralVegetationEditor/Source/ProceduralVegetation/Public/Nodes/PVTrunkTextureSetupSettings.h, строка 32 · prototype

```
void UPVTrunkTextureSetupSettings::PostLoad()
```

[Разбор связанной реализации](symbols-0313.md#sym-312455)

<a id="sym-313148"></a>

## UPVTrunkTextureSetupSettings::PostEditUndo

Plugins/Experimental/ProceduralVegetationEditor/Source/ProceduralVegetation/Public/Nodes/PVTrunkTextureSetupSettings.h, строка 33 · prototype

```
void UPVTrunkTextureSetupSettings::PostEditUndo()
```

[Разбор связанной реализации](symbols-0313.md#sym-312456)

<a id="sym-313149"></a>

## UPVTrunkTextureSetupSettings::GetTextureBaked

Plugins/Experimental/ProceduralVegetationEditor/Source/ProceduralVegetation/Public/Nodes/PVTrunkTextureSetupSettings.h, строка 36 · function

```
bool UPVTrunkTextureSetupSettings::GetTextureBaked() const
```

AST · строки 36–36

```
36 Возвращает bTexturesBaked
```

<a id="sym-313150"></a>

## UPVTrunkTextureSetupSettings::InputPinProperties

Plugins/Experimental/ProceduralVegetationEditor/Source/ProceduralVegetation/Public/Nodes/PVTrunkTextureSetupSettings.h, строка 39 · prototype

```
TArray<FPCGPinProperties> UPVTrunkTextureSetupSettings::InputPinProperties() const
```

[Разбор связанной реализации](symbols-0313.md#sym-312457)

<a id="sym-313151"></a>

## UPVTrunkTextureSetupSettings::GetOutputPinTypeIdentifier

Plugins/Experimental/ProceduralVegetationEditor/Source/ProceduralVegetation/Public/Nodes/PVTrunkTextureSetupSettings.h, строка 40 · prototype

```
FPCGDataTypeIdentifier UPVTrunkTextureSetupSettings::GetOutputPinTypeIdentifier() const
```

[Разбор связанной реализации](symbols-0313.md#sym-312459)

<a id="sym-313152"></a>

## UPVTrunkTextureSetupSettings::CreateElement

Plugins/Experimental/ProceduralVegetationEditor/Source/ProceduralVegetation/Public/Nodes/PVTrunkTextureSetupSettings.h, строка 41 · prototype

```
FPCGElementPtr UPVTrunkTextureSetupSettings::CreateElement() const
```

[Разбор связанной реализации](symbols-0313.md#sym-312458)

<a id="sym-313153"></a>

## UPVTrunkTextureSetupSettings::BakeTextures

Plugins/Experimental/ProceduralVegetationEditor/Source/ProceduralVegetation/Public/Nodes/PVTrunkTextureSetupSettings.h, строка 45 · prototype

```
void UPVTrunkTextureSetupSettings::BakeTextures()
```

[Разбор связанной реализации](symbols-0313.md#sym-312460)

<a id="sym-313154"></a>

## FPVTrunkTextureSetupElement::ExecuteInternal

Plugins/Experimental/ProceduralVegetationEditor/Source/ProceduralVegetation/Public/Nodes/PVTrunkTextureSetupSettings.h, строка 64 · prototype

```
bool FPVTrunkTextureSetupElement::ExecuteInternal(FPCGContext * InContext) const
```

[Разбор связанной реализации](symbols-0313.md#sym-312461)

<a id="sym-313155"></a>

## FPVExportParams::Initialize

Plugins/Experimental/ProceduralVegetationEditor/Source/ProceduralVegetation/Public/Params/PVExportParams.h, строка 75 · function

```
void FPVExportParams::Initialize(const FString & InAssetPath,const FString & InName,const FString & InDefaultWindSettingsPath)
```

AST · строки 75–82

```
77 Записывает в ContentBrowserFolder.Path значение FPaths::GetPath(InAssetPath)
78 Записывает в MeshName значение FName(InName)
79 Записывает в ReplacePolicy значение EPVAssetReplacePolicy::Replace
81 Записывает в WindSettings значение LoadObject<UPVWindSettings>(nullptr, InDefaultWindSettingsPath)
```

<a id="sym-313156"></a>

## FPVExportParams::GetOutputObjectPath

Plugins/Experimental/ProceduralVegetationEditor/Source/ProceduralVegetation/Public/Params/PVExportParams.h, строка 84 · function

```
FString FPVExportParams::GetOutputObjectPath() const
```

AST · строки 84–89

```
86 Объявляет — const FString AssetName = MeshName.ToString();
87 Объявляет — const FString OutputPath = ContentBrowserFolder.Path / AssetName + '.' + AssetName;
88 Возвращает OutputPath
```

<a id="sym-313157"></a>

## FPVExportParams::GetOutputMeshPackagePath

Plugins/Experimental/ProceduralVegetationEditor/Source/ProceduralVegetation/Public/Params/PVExportParams.h, строка 91 · function

```
FString FPVExportParams::GetOutputMeshPackagePath() const
```

AST · строки 91–94

```
93 Возвращает FPaths::Combine(ContentBrowserFolder.Path, MeshName.ToString())
```

<a id="sym-313158"></a>

## FPVExportParams::GetOutputSkeletonName

Plugins/Experimental/ProceduralVegetationEditor/Source/ProceduralVegetation/Public/Params/PVExportParams.h, строка 96 · function

```
FString FPVExportParams::GetOutputSkeletonName() const
```

AST · строки 96–99

```
98 Возвращает FString::Printf(TEXT("%s_Skeleton"), *MeshName.ToString())
```

<a id="sym-313159"></a>

## FPVExportParams::GetOutputSkeletonPackagePath

Plugins/Experimental/ProceduralVegetationEditor/Source/ProceduralVegetation/Public/Params/PVExportParams.h, строка 101 · function

```
FString FPVExportParams::GetOutputSkeletonPackagePath() const
```

AST · строки 101–104

```
103 Возвращает FPaths::Combine(ContentBrowserFolder.Path, GetOutputSkeletonName())
```

<a id="sym-313160"></a>

## FPVExportParams::GetOutputPhysicsAssetName

Plugins/Experimental/ProceduralVegetationEditor/Source/ProceduralVegetation/Public/Params/PVExportParams.h, строка 106 · function

```
FString FPVExportParams::GetOutputPhysicsAssetName() const
```

AST · строки 106–109

```
108 Возвращает FString::Printf(TEXT("%s_Physics"), *MeshName.ToString())
```

<a id="sym-313161"></a>

## FPVExportParams::GetOutputPhysicsAssetPackagePath

Plugins/Experimental/ProceduralVegetationEditor/Source/ProceduralVegetation/Public/Params/PVExportParams.h, строка 111 · function

```
FString FPVExportParams::GetOutputPhysicsAssetPackagePath() const
```

AST · строки 111–114

```
113 Возвращает FPaths::Combine(ContentBrowserFolder.Path, GetOutputPhysicsAssetName())
```

<a id="sym-313162"></a>

## FPVExportParams::IsCollisionEnable

Plugins/Experimental/ProceduralVegetationEditor/Source/ProceduralVegetation/Public/Params/PVExportParams.h, строка 116 · function

```
bool FPVExportParams::IsCollisionEnable() const
```

Результат определяет оператор != для левого операнда CollisionGeneration и правого операнда EPVCollisionGeneration::None.

AST · строки 116–119

```
118 Возвращает CollisionGeneration != EPVCollisionGeneration::None
```

<a id="sym-313163"></a>

## FPVExportParams::GetMeshClass

Plugins/Experimental/ProceduralVegetationEditor/Source/ProceduralVegetation/Public/Params/PVExportParams.h, строка 121 · prototype

```
UClass * FPVExportParams::GetMeshClass() const
```

[Разбор связанной реализации](symbols-0313.md#sym-312462)

<a id="sym-313164"></a>

## FPVExportParams::Validate

Plugins/Experimental/ProceduralVegetationEditor/Source/ProceduralVegetation/Public/Params/PVExportParams.h, строка 123 · prototype

```
bool FPVExportParams::Validate(FString & OutError) const
```

[Разбор связанной реализации](symbols-0313.md#sym-312463)

<a id="sym-313165"></a>

## FPVTextureChannelParams::LoadTexture

Plugins/Experimental/ProceduralVegetationEditor/Source/ProceduralVegetation/Public/Params/PVTrunkTextureSetupParams.h, строка 48 · prototype

```
void FPVTextureChannelParams::LoadTexture()
```

[Разбор связанной реализации](symbols-0313.md#sym-312466)

<a id="sym-313166"></a>

## FPVTextureChannelParams::ResetTexture

Plugins/Experimental/ProceduralVegetationEditor/Source/ProceduralVegetation/Public/Params/PVTrunkTextureSetupParams.h, строка 50 · prototype

```
void FPVTextureChannelParams::ResetTexture()
```

[Разбор связанной реализации](symbols-0313.md#sym-312467)

<a id="sym-313167"></a>

## FPVTextureChannelParams::GetChannelName

Plugins/Experimental/ProceduralVegetationEditor/Source/ProceduralVegetation/Public/Params/PVTrunkTextureSetupParams.h, строка 52 · prototype

```
FString FPVTextureChannelParams::GetChannelName() const
```

[Разбор связанной реализации](symbols-0313.md#sym-312468)

<a id="sym-313168"></a>

## FPVTextureGenerationParams::LoadChannelTexture

Plugins/Experimental/ProceduralVegetationEditor/Source/ProceduralVegetation/Public/Params/PVTrunkTextureSetupParams.h, строка 75 · prototype

```
void FPVTextureGenerationParams::LoadChannelTexture(int ChannelIndex)
```

[Разбор связанной реализации](symbols-0313.md#sym-312469)

<a id="sym-313169"></a>

## FPVTextureGenerationParams::GetChannelNames

Plugins/Experimental/ProceduralVegetationEditor/Source/ProceduralVegetation/Public/Params/PVTrunkTextureSetupParams.h, строка 77 · prototype

```
TArray<FString> FPVTextureGenerationParams::GetChannelNames()
```

[Разбор связанной реализации](symbols-0313.md#sym-312470)

<a id="sym-313170"></a>

## FPVTextureGenerationParams::GetChannel

Plugins/Experimental/ProceduralVegetationEditor/Source/ProceduralVegetation/Public/Params/PVTrunkTextureSetupParams.h, строка 79 · prototype

```
const FPVTextureChannelParams * FPVTextureGenerationParams::GetChannel(const FString & Name)
```

[Разбор связанной реализации](symbols-0313.md#sym-312471)

<a id="sym-313171"></a>

## FPVTextureGenerationParams::GetWidthRatio

Plugins/Experimental/ProceduralVegetationEditor/Source/ProceduralVegetation/Public/Params/PVTrunkTextureSetupParams.h, строка 81 · prototype

```
float FPVTextureGenerationParams::GetWidthRatio() const
```

[Разбор связанной реализации](symbols-0313.md#sym-312472)

<a id="sym-313172"></a>

## FPVTextureGenerationParams::IsWidthRatioSame

Plugins/Experimental/ProceduralVegetationEditor/Source/ProceduralVegetation/Public/Params/PVTrunkTextureSetupParams.h, строка 83 · prototype

```
bool FPVTextureGenerationParams::IsWidthRatioSame() const
```

[Разбор связанной реализации](symbols-0313.md#sym-312473)

<a id="sym-313173"></a>

## FPVTrunkTextureSetupParams::LoadGenerationChannelTexture

Plugins/Experimental/ProceduralVegetationEditor/Source/ProceduralVegetation/Public/Params/PVTrunkTextureSetupParams.h, строка 115 · prototype

```
void FPVTrunkTextureSetupParams::LoadGenerationChannelTexture(int GenerationIndex,int ChannelIndex)
```

[Разбор связанной реализации](symbols-0313.md#sym-312474)

<a id="sym-313174"></a>

## FPVTrunkTextureSetupParams::GetWidthRatio

Plugins/Experimental/ProceduralVegetationEditor/Source/ProceduralVegetation/Public/Params/PVTrunkTextureSetupParams.h, строка 117 · prototype

```
float FPVTrunkTextureSetupParams::GetWidthRatio(FPVTextureGenerationParams Generation) const
```

[Разбор связанной реализации](symbols-0313.md#sym-312475)

<a id="sym-313175"></a>

## FPVTrunkTextureSetupParams::IsWidthRatioSame

Plugins/Experimental/ProceduralVegetationEditor/Source/ProceduralVegetation/Public/Params/PVTrunkTextureSetupParams.h, строка 119 · prototype

```
bool FPVTrunkTextureSetupParams::IsWidthRatioSame(FPVTextureGenerationParams Generation) const
```

[Разбор связанной реализации](symbols-0313.md#sym-312476)

<a id="sym-313176"></a>

## UProceduralVegetationGraph::UProceduralVegetationGraph

Plugins/Experimental/ProceduralVegetationEditor/Source/ProceduralVegetation/Public/ProceduralVegetation.h, строка 14 · function

```
UProceduralVegetationGraph::UProceduralVegetationGraph(const FObjectInitializer & ObjectInitializer)
```

AST · строки 14–28

```
15 Инициализирует — : UPCGGraph(ObjectInitializer)
17 Ветка препроцессора — #if WITH_EDITORONLY_DATA
18   Объявляет — PRAGMA_DISABLE_DEPRECATION_WARNINGS bIsStandaloneGraph = false;
20   Объявляет — PRAGMA_ENABLE_DEPRECATION_WARNINGS bExposeGenerationInAssetExplorer = false;
24 Ветка препроцессора — #if WITH_EDITOR
25   Вызывает SetHiddenFlagInputNode(/*bHidden=*/false)
26   Вызывает SetHiddenFlagOutputNode(/*bHidden=*/false)
```

<a id="sym-313177"></a>

## UProceduralVegetationGraph::PostLoad

Plugins/Experimental/ProceduralVegetationEditor/Source/ProceduralVegetation/Public/ProceduralVegetation.h, строка 30 · prototype

```
void UProceduralVegetationGraph::PostLoad()
```

[Разбор связанной реализации](symbols-0313.md#sym-312477)

<a id="sym-313178"></a>

## UProceduralVegetationGraph::ShouldDisplayDebuggingProperties

Plugins/Experimental/ProceduralVegetationEditor/Source/ProceduralVegetation/Public/ProceduralVegetation.h, строка 33 · function

```
bool UProceduralVegetationGraph::ShouldDisplayDebuggingProperties() const
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 33–33

```
33 Возвращает false
```

<a id="sym-313179"></a>

## UProceduralVegetationGraph::CanToggleStandaloneGraph

Plugins/Experimental/ProceduralVegetationEditor/Source/ProceduralVegetation/Public/ProceduralVegetation.h, строка 34 · function

```
bool UProceduralVegetationGraph::CanToggleStandaloneGraph() const
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 34–34

```
34 Возвращает false
```

<a id="sym-313180"></a>

## UProceduralVegetationGraph::IsExportToLibraryEnabled

Plugins/Experimental/ProceduralVegetationEditor/Source/ProceduralVegetation/Public/ProceduralVegetation.h, строка 35 · function

```
bool UProceduralVegetationGraph::IsExportToLibraryEnabled() const
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 35–35

```
35 Возвращает false
```

<a id="sym-313181"></a>

## UProceduralVegetationGraph::ShowGraphCustomization

Plugins/Experimental/ProceduralVegetationEditor/Source/ProceduralVegetation/Public/ProceduralVegetation.h, строка 36 · function

```
bool UProceduralVegetationGraph::ShowGraphCustomization() const
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 36–36

```
36 Возвращает false
```

<a id="sym-313182"></a>

## UProceduralVegetationGraph::IsTemplatePropertyEnabled

Plugins/Experimental/ProceduralVegetationEditor/Source/ProceduralVegetation/Public/ProceduralVegetation.h, строка 37 · function

```
bool UProceduralVegetationGraph::IsTemplatePropertyEnabled() const
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 37–37

```
37 Возвращает false
```

<a id="sym-313183"></a>

## UProceduralVegetationGraph::GetEmbeddedSubgraphClass

Plugins/Experimental/ProceduralVegetationEditor/Source/ProceduralVegetation/Public/ProceduralVegetation.h, строка 39 · function

```
TSubclassOf<UPCGGraph> UProceduralVegetationGraph::GetEmbeddedSubgraphClass() const
```

Возвращает результат UProceduralVegetationGraph::StaticClass без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 39–39

```
39 Возвращает UProceduralVegetationGraph::StaticClass()
```

<a id="sym-313184"></a>

## UProceduralVegetationGraph::SupportsEmbeddedSubgraphs

Plugins/Experimental/ProceduralVegetationEditor/Source/ProceduralVegetation/Public/ProceduralVegetation.h, строка 42 · function

```
bool UProceduralVegetationGraph::SupportsEmbeddedSubgraphs() const
```

AST · строки 42–42

```
42 Возвращает !IsEmbeddedSubgraph()
```

<a id="sym-313185"></a>

## UProceduralVegetationGraph::GetEmbeddedParentGraph

Plugins/Experimental/ProceduralVegetationEditor/Source/ProceduralVegetation/Public/ProceduralVegetation.h, строка 43 · function

```
UProceduralVegetationGraph * UProceduralVegetationGraph::GetEmbeddedParentGraph() const
```

AST · строки 43–43

```
43 Возвращает GetTypedOuter<UProceduralVegetationGraph>()
```

<a id="sym-313186"></a>

## UProceduralVegetationGraph::IsEmbeddedSubgraph

Plugins/Experimental/ProceduralVegetationEditor/Source/ProceduralVegetation/Public/ProceduralVegetation.h, строка 44 · function

```
bool UProceduralVegetationGraph::IsEmbeddedSubgraph() const
```

AST · строки 44–44

```
44 Возвращает !!GetEmbeddedParentGraph()
```

<a id="sym-313187"></a>

## UProceduralVegetation::GetGraph

Plugins/Experimental/ProceduralVegetationEditor/Source/ProceduralVegetation/Public/ProceduralVegetation.h, строка 69 · function

```
UPCGGraphInterface * UProceduralVegetation::GetGraph()
```

AST · строки 69–69

```
69 Возвращает Graph
```

<a id="sym-313188"></a>

## UProceduralVegetation::GetGraph

Plugins/Experimental/ProceduralVegetationEditor/Source/ProceduralVegetation/Public/ProceduralVegetation.h, строка 70 · function

```
const UPCGGraphInterface * UProceduralVegetation::GetGraph() const
```

AST · строки 70–70

```
70 Возвращает Graph
```

<a id="sym-313189"></a>

## UProceduralVegetation::SetGraph

Plugins/Experimental/ProceduralVegetationEditor/Source/ProceduralVegetation/Public/ProceduralVegetation.h, строка 72 · function

```
void UProceduralVegetation::SetGraph(UProceduralVegetationGraph * InGraph)
```

Выполняет присваивание Graph из InGraph. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 72–72

```
72 Записывает в Graph значение InGraph
```

<a id="sym-313190"></a>

## UProceduralVegetation::CreateGraph

Plugins/Experimental/ProceduralVegetationEditor/Source/ProceduralVegetation/Public/ProceduralVegetation.h, строка 73 · prototype

```
void UProceduralVegetation::CreateGraph(const UProceduralVegetationGraph * InGraph=nullptr)
```

[Разбор связанной реализации](symbols-0313.md#sym-312478)

<a id="sym-313191"></a>

## UProceduralVegetationGraphInstance::PostEditChangeProperty

Plugins/Experimental/ProceduralVegetationEditor/Source/ProceduralVegetation/Public/ProceduralVegetation.h, строка 85 · prototype

```
void UProceduralVegetationGraphInstance::PostEditChangeProperty(FPropertyChangedEvent & PropertyChangedEvent)
```

[Разбор связанной реализации](symbols-0313.md#sym-312480)

<a id="sym-313192"></a>

## UProceduralVegetationGraphInstance::ShouldShowGraphProperty

Plugins/Experimental/ProceduralVegetationEditor/Source/ProceduralVegetation/Public/ProceduralVegetation.h, строка 86 · function

```
bool UProceduralVegetationGraphInstance::ShouldShowGraphProperty() const
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 86–86

```
86 Возвращает false
```

<a id="sym-313193"></a>

## UProceduralVegetationGraphInstance::CanSaveAsAsset

Plugins/Experimental/ProceduralVegetationEditor/Source/ProceduralVegetation/Public/ProceduralVegetation.h, строка 87 · function

```
bool UProceduralVegetationGraphInstance::CanSaveAsAsset() const
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 87–87

```
87 Возвращает false
```

<a id="sym-313194"></a>

## UProceduralVegetationInstance::UProceduralVegetationInstance

Plugins/Experimental/ProceduralVegetationEditor/Source/ProceduralVegetation/Public/ProceduralVegetation.h, строка 97 · prototype

```
UProceduralVegetationInstance::UProceduralVegetationInstance(const FObjectInitializer & InObjectInitializer)
```

[Разбор связанной реализации](symbols-0313.md#sym-312479)

<a id="sym-313195"></a>

## UProceduralVegetationInstance::GetGraph

Plugins/Experimental/ProceduralVegetationEditor/Source/ProceduralVegetation/Public/ProceduralVegetation.h, строка 99 · function

```
UPCGGraphInterface * UProceduralVegetationInstance::GetGraph()
```

AST · строки 99–99

```
99 Возвращает GraphInstance ? GraphInstance->GetGraph() : nullptr
```

<a id="sym-313196"></a>

## UProceduralVegetationInstance::GetGraph

Plugins/Experimental/ProceduralVegetationEditor/Source/ProceduralVegetation/Public/ProceduralVegetation.h, строка 100 · function

```
const UPCGGraphInterface * UProceduralVegetationInstance::GetGraph() const
```

AST · строки 100–100

```
100 Возвращает GraphInstance ? GraphInstance->GetGraph() : nullptr
```

<a id="sym-313197"></a>

## UProceduralVegetationInstance::GetProceduralVegetationAsset

Plugins/Experimental/ProceduralVegetationEditor/Source/ProceduralVegetation/Public/ProceduralVegetation.h, строка 102 · function

```
UProceduralVegetationInterface * UProceduralVegetationInstance::GetProceduralVegetationAsset() const
```

Выбирает возвращаемое выражение по условию GraphInstance. При истинном условии вычисляется GraphInstance->ProceduralVegetation, при ложном — nullptr.

AST · строки 102–102

```
102 Возвращает GraphInstance ? GraphInstance->ProceduralVegetation : nullptr
```

<a id="sym-313198"></a>

## UProceduralVegetationInstance::SetProceduralVegetationAsset

Plugins/Experimental/ProceduralVegetationEditor/Source/ProceduralVegetation/Public/ProceduralVegetation.h, строка 103 · function

```
void UProceduralVegetationInstance::SetProceduralVegetationAsset(UProceduralVegetationInterface * InAsset)
```

AST · строки 103–103

```
103 Если (ensure(GraphInstance))
103   Записывает в GraphInstance->ProceduralVegetation значение InAsset
```

<a id="sym-313199"></a>

## UProceduralVegetationInstance::PostLoad

Plugins/Experimental/ProceduralVegetationEditor/Source/ProceduralVegetation/Public/ProceduralVegetation.h, строка 109 · prototype

```
void UProceduralVegetationInstance::PostLoad()
```

[Разбор связанной реализации](symbols-0313.md#sym-312481)

<a id="sym-313200"></a>

## DECLARE_LOG_CATEGORY_EXTERN

Plugins/Experimental/ProceduralVegetationEditor/Source/ProceduralVegetation/Public/ProceduralVegetationModule.h, строка 7 · prototype

```
DECLARE_LOG_CATEGORY_EXTERN(LogProceduralVegetation,Log,All)
```

[Одноимённые определения макроса](macros.md#macro-328)

<a id="sym-313201"></a>

## FProceduralVegetationModule::StartupModule

Plugins/Experimental/ProceduralVegetationEditor/Source/ProceduralVegetation/Public/ProceduralVegetationModule.h, строка 14 · prototype

```
void FProceduralVegetationModule::StartupModule()
```

[Разбор связанной реализации](symbols-0313.md#sym-312483)

Комментарий исходника

```
IModuleInterface implementation
```

<a id="sym-313202"></a>

## FProceduralVegetationModule::ShutdownModule

Plugins/Experimental/ProceduralVegetationEditor/Source/ProceduralVegetation/Public/ProceduralVegetationModule.h, строка 15 · prototype

```
void FProceduralVegetationModule::ShutdownModule()
```

[Разбор связанной реализации](symbols-0313.md#sym-312484)

<a id="sym-313203"></a>

## PVMockTreeCollection::CompareResultToString

Plugins/Experimental/ProceduralVegetationEditor/Source/ProceduralVegetation/Public/Tests/PVMockTree.h, строка 121 · prototype

```
const TCHAR * PVMockTreeCollection::CompareResultToString(CompareResult InValue)
```

Реализация для этой записи пока не установлена.

<a id="sym-313204"></a>

## PVMockTreeCollection::Compare

Plugins/Experimental/ProceduralVegetationEditor/Source/ProceduralVegetation/Public/Tests/PVMockTree.h, строка 123 · prototype

```
CompareResult PVMockTreeCollection::Compare(const FManagedArrayCollection & Collection,bool bCheckPointPositions)
```

[Разбор связанной реализации](symbols-0313.md#sym-312512)

<a id="sym-313205"></a>

## PVMockTreeCollection::CreateCollection

Plugins/Experimental/ProceduralVegetationEditor/Source/ProceduralVegetation/Public/Tests/PVMockTree.h, строка 125 · prototype

```
TSharedRef<FManagedArrayCollection> PVMockTreeCollection::CreateCollection()
```

[Разбор связанной реализации](symbols-0313.md#sym-312513)

<a id="sym-313206"></a>

## DECLARE_LOG_CATEGORY_EXTERN

Plugins/Experimental/ProceduralVegetationEditor/Source/ProceduralVegetation/Public/Tests/PVTestsCommon.h, строка 12 · prototype

```
DECLARE_LOG_CATEGORY_EXTERN(LogPVTest,Log,All)
```

[Одноимённые определения макроса](macros.md#macro-328)

<a id="sym-313207"></a>

## FPVFloatRamp::GetRichCurve

Plugins/Experimental/ProceduralVegetationEditor/Source/ProceduralVegetation/Public/Utils/PVFloatRamp.h, строка 17 · function

```
FRichCurve * FPVFloatRamp::GetRichCurve()
```

Применяет унарный оператор & к EditorCurveData и возвращает результат.

AST · строки 17–20

```
19 Возвращает &EditorCurveData
```

<a id="sym-313208"></a>

## FPVFloatRamp::GetRichCurveConst

Plugins/Experimental/ProceduralVegetationEditor/Source/ProceduralVegetation/Public/Utils/PVFloatRamp.h, строка 21 · function

```
const FRichCurve * FPVFloatRamp::GetRichCurveConst() const
```

Применяет унарный оператор & к EditorCurveData и возвращает результат.

AST · строки 21–24

```
23 Возвращает &EditorCurveData
```

<a id="sym-313209"></a>

## FPVFloatRamp::InitializeLinearCurve

Plugins/Experimental/ProceduralVegetationEditor/Source/ProceduralVegetation/Public/Utils/PVFloatRamp.h, строка 26 · function

```
void FPVFloatRamp::InitializeLinearCurve(const FVector2f & Range=FVector2f (0.f,1.f),const FVector2f & Value=FVector2f (0.f,1.f))
```

AST · строки 26–33

```
28 Вызывает EditorCurveData.Reset()
29 Объявляет — const FKeyHandle Handle0 = EditorCurveData.AddKey(Range.X, Value.X);
30 Объявляет — const FKeyHandle Handle1 = EditorCurveData.AddKey(Range.Y, Value.Y);
31 Вызывает EditorCurveData.SetKeyInterpMode(Handle0, RCIM_Linear)
32 Вызывает EditorCurveData.SetKeyInterpMode(Handle1, RCIM_Linear)
```

<a id="sym-313210"></a>

## UAssetDefinition_ProceduralVegetation::GetAssetDisplayName

Plugins/Experimental/ProceduralVegetationEditor/Source/ProceduralVegetationEditor/Private/AssetDefinition_ProceduralVegetation.cpp, строка 11 · function

```
FText UAssetDefinition_ProceduralVegetation::GetAssetDisplayName() const
```

Возвращает результат NSLOCTEXT с аргументами "AssetDefinition_ProceduralVegetation", "AssetDisplayName", "Procedural Vegetation". Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 11–14

```
13 Возвращает NSLOCTEXT("AssetDefinition_ProceduralVegetation", "AssetDisplayName", "Procedural Vegetation")
```

<a id="sym-313211"></a>

## UAssetDefinition_ProceduralVegetation::GetAssetColor

Plugins/Experimental/ProceduralVegetationEditor/Source/ProceduralVegetationEditor/Private/AssetDefinition_ProceduralVegetation.cpp, строка 16 · function

```
FLinearColor UAssetDefinition_ProceduralVegetation::GetAssetColor() const
```

AST · строки 16–19

```
18 Возвращает FColor::Green
```

<a id="sym-313212"></a>

## UAssetDefinition_ProceduralVegetation::GetAssetClass

Plugins/Experimental/ProceduralVegetationEditor/Source/ProceduralVegetationEditor/Private/AssetDefinition_ProceduralVegetation.cpp, строка 21 · function

```
TSoftClassPtr<UObject> UAssetDefinition_ProceduralVegetation::GetAssetClass() const
```

Возвращает результат UProceduralVegetation::StaticClass без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 21–24

```
23 Возвращает UProceduralVegetation::StaticClass()
```

<a id="sym-313213"></a>

## UAssetDefinition_ProceduralVegetation::GetAssetCategories

Plugins/Experimental/ProceduralVegetationEditor/Source/ProceduralVegetationEditor/Private/AssetDefinition_ProceduralVegetation.cpp, строка 26 · function

```
TConstArrayView<FAssetCategoryPath> UAssetDefinition_ProceduralVegetation::GetAssetCategories() const
```

AST · строки 26–30

```
28 Объявляет — static const auto Categories = { EAssetCategoryPaths::Foliage };
29 Возвращает Categories
```

<a id="sym-313214"></a>

## UAssetDefinition_ProceduralVegetation::OpenAssets

Plugins/Experimental/ProceduralVegetationEditor/Source/ProceduralVegetationEditor/Private/AssetDefinition_ProceduralVegetation.cpp, строка 32 · function

```
EAssetCommandResult UAssetDefinition_ProceduralVegetation::OpenAssets(const FAssetOpenArgs & OpenArgs) const
```

AST · строки 32–52

```
34 Перебор — for (UProceduralVegetation* ProceduralVegetation : OpenArgs.LoadObjects<UProceduralVegetation>())
40   Объявляет — UProceduralVegetationGraph* PVGraph = Cast<UProceduralVegetationGraph>(ProceduralVegetation->GetGraph());
41   Если (PVGraph && PVGraph->IsEmbeddedSubgraph())
43     Вызывает GEditor->GetEditorSubsystem<UAssetEditorSubsystem>()->OpenEditorForAsset(PVGraph)
44     Переходит к следующей итерации — continue;
47   Объявляет — const TSharedRef<FPVEditor> PVEditor = MakeShared<FPVEditor>();
48   Вызывает PVEditor->Initialize(EToolkitMode::Standalone, OpenArgs.ToolkitHost, ProceduralVegetation)
51 Возвращает EAssetCommandResult::Handled
```

<a id="sym-313215"></a>

## UAssetDefinition_ProceduralVegetation::GetAssetDisplayName

Plugins/Experimental/ProceduralVegetationEditor/Source/ProceduralVegetationEditor/Private/AssetDefinition_ProceduralVegetation.h, строка 14 · prototype

```
FText UAssetDefinition_ProceduralVegetation::GetAssetDisplayName() const
```

[Разбор связанной реализации](symbols-0314.md#sym-313210)

<a id="sym-313216"></a>

## UAssetDefinition_ProceduralVegetation::GetAssetColor

Plugins/Experimental/ProceduralVegetationEditor/Source/ProceduralVegetationEditor/Private/AssetDefinition_ProceduralVegetation.h, строка 15 · prototype

```
FLinearColor UAssetDefinition_ProceduralVegetation::GetAssetColor() const
```

[Разбор связанной реализации](symbols-0314.md#sym-313211)

<a id="sym-313217"></a>

## UAssetDefinition_ProceduralVegetation::GetAssetClass

Plugins/Experimental/ProceduralVegetationEditor/Source/ProceduralVegetationEditor/Private/AssetDefinition_ProceduralVegetation.h, строка 16 · prototype

```
TSoftClassPtr<UObject> UAssetDefinition_ProceduralVegetation::GetAssetClass() const
```

[Разбор связанной реализации](symbols-0314.md#sym-313212)

<a id="sym-313218"></a>

## UAssetDefinition_ProceduralVegetation::GetAssetCategories

Plugins/Experimental/ProceduralVegetationEditor/Source/ProceduralVegetationEditor/Private/AssetDefinition_ProceduralVegetation.h, строка 17 · prototype

```
TConstArrayView<FAssetCategoryPath> UAssetDefinition_ProceduralVegetation::GetAssetCategories() const
```

[Разбор связанной реализации](symbols-0314.md#sym-313213)

<a id="sym-313219"></a>

## UAssetDefinition_ProceduralVegetation::OpenAssets

Plugins/Experimental/ProceduralVegetationEditor/Source/ProceduralVegetationEditor/Private/AssetDefinition_ProceduralVegetation.h, строка 18 · prototype

```
EAssetCommandResult UAssetDefinition_ProceduralVegetation::OpenAssets(const FAssetOpenArgs & OpenArgs) const
```

[Разбор связанной реализации](symbols-0314.md#sym-313214)

<a id="sym-313220"></a>

## SPVDefaultCollidersButton::SLATE_BEGIN_ARGS

Plugins/Experimental/ProceduralVegetationEditor/Source/ProceduralVegetationEditor/Private/Customizations/PVColliderParamsCustomization.cpp, строка 25 · function

```
SPVDefaultCollidersButton::SLATE_BEGIN_ARGS(SPVDefaultCollidersButton)
```

AST · строки 25–28

```
26 Инициализирует — : _Text() , _Image(FAppStyle::GetBrush("Default"))
28 Пустое тело функции.
```

<a id="sym-313221"></a>

## SPVDefaultCollidersButton::SLATE_ATTRIBUTE

Plugins/Experimental/ProceduralVegetationEditor/Source/ProceduralVegetationEditor/Private/Customizations/PVColliderParamsCustomization.cpp, строка 30 · function

```
SPVDefaultCollidersButton::SLATE_ATTRIBUTE(FText,Text)
```

Границы Ctags · строки 30–60

```
37 Записывает в OnClickAction значение InArgs._OnClickAction
39 Операция — ChildSlot [ SNew(SBox) .HAlign(HAlign_Center) .VAlign(VAlign_Center) .WidthOverride(22.0f) .HeightOverride(22.0f) .ToolTipText(InArgs._Text) [ SNew(SButton) .ButtonStyle(FAppStyle::Get(), "SimpleButton") .OnClicked(this, &SPVDefaultCollidersButton::OnClick) .ContentPadding(0.0f) .IsFocusable(false) [ SNew(SImage) .Image(InArgs._Image) .ColorAndOpacity(FSlateColor::UseForeground()) ] ] ]
```

<a id="sym-313222"></a>

## SPVDefaultCollidersButton::OnClick

Plugins/Experimental/ProceduralVegetationEditor/Source/ProceduralVegetationEditor/Private/Customizations/PVColliderParamsCustomization.cpp, строка 63 · function

```
FReply SPVDefaultCollidersButton::OnClick()
```

AST · строки 63–67

```
65 Вызывает OnClickAction.ExecuteIfBound()
66 Возвращает FReply::Handled()
```

<a id="sym-313223"></a>

## MakeDefaultColliderButton

Plugins/Experimental/ProceduralVegetationEditor/Source/ProceduralVegetationEditor/Private/Customizations/PVColliderParamsCustomization.cpp, строка 73 · function

```
TSharedRef<SWidget> MakeDefaultColliderButton(const FName IconName,const TAttribute<FText> & ToolTipText,const FSimpleDelegate & OnClicked)
```

AST · строки 73–79

```
75 Возвращает SNew(SPVDefaultCollidersButton) .Text(ToolTipText) .Image(FSlateIconFinder::FindCustomIconBrushForClass(nullptr, TEXT("ClassIcon"), IconName)) .OnClickAction(OnClicked)
```

<a id="sym-313224"></a>

## FPVColliderParamsCustomization::MakeInstance

Plugins/Experimental/ProceduralVegetationEditor/Source/ProceduralVegetationEditor/Private/Customizations/PVColliderParamsCustomization.cpp, строка 81 · function

```
TSharedRef<IPropertyTypeCustomization> FPVColliderParamsCustomization::MakeInstance()
```

AST · строки 81–84

```
83 Возвращает MakeShareable(new FPVColliderParamsCustomization())
```

<a id="sym-313225"></a>

## FPVColliderParamsCustomization::CustomizeHeader

Plugins/Experimental/ProceduralVegetationEditor/Source/ProceduralVegetationEditor/Private/Customizations/PVColliderParamsCustomization.cpp, строка 86 · function

```
void FPVColliderParamsCustomization::CustomizeHeader(TSharedRef<IPropertyHandle> InPropertyHandle,FDetailWidgetRow & HeaderRow,IPropertyTypeCustomizationUtils & InCustomizationUtils)
```

AST · строки 86–91

```
91 Пустое тело функции.
```

<a id="sym-313226"></a>

## FPVColliderParamsCustomization::CustomizeChildren

Plugins/Experimental/ProceduralVegetationEditor/Source/ProceduralVegetationEditor/Private/Customizations/PVColliderParamsCustomization.cpp, строка 93 · function

```
void FPVColliderParamsCustomization::CustomizeChildren(TSharedRef<IPropertyHandle> InPropertyHandle,IDetailChildrenBuilder & ChildBuilder,IPropertyTypeCustomizationUtils & InCustomizationUtils)
```

AST · строки 93–117

```
99 Объявляет — const auto GetInternalName = [](const TSharedPtr<IPropertyHandle>& InHandle) { return InHandle->GetProperty()->GetName(); };
104 Объявляет — uint32 NumChild;
105 Вызывает InPropertyHandle->GetNumChildren(NumChild)
107 Цикл — for (uint32 ChildIndex = 0; ChildIndex < NumChild; ++ChildIndex)
109   Объявляет — const TSharedPtr<IPropertyHandle> ChildHandle = InPropertyHandle->GetChildHandle(ChildIndex);
110   Объявляет — IDetailPropertyRow& RowBuilder = ChildBuilder.AddProperty(ChildHandle.ToSharedRef());
112   Если (GetInternalName(ChildHandle) == GET_MEMBER_NAME_STRING_VIEW_CHECKED(FPVColliderParams, Mesh))
114     Вызывает CustomizeColliderSelectorWidget(ChildHandle, RowBuilder)
```

<a id="sym-313227"></a>

## FPVColliderParamsCustomization::CustomizeChildren::__anon41d9ffd40102

Plugins/Experimental/ProceduralVegetationEditor/Source/ProceduralVegetationEditor/Private/Customizations/PVColliderParamsCustomization.cpp, строка 100 · function

```
FPVColliderParamsCustomization::CustomizeChildren::__anon41d9ffd40102(const TSharedPtr<IPropertyHandle>& InHandle)
```

Лямбда AST · строки 100–102

```
99 Захват лямбды — []
101 Возвращает InHandle->GetProperty()->GetName()
```

<a id="sym-313228"></a>

## FPVColliderParamsCustomization::CustomizeColliderSelectorWidget

Plugins/Experimental/ProceduralVegetationEditor/Source/ProceduralVegetationEditor/Private/Customizations/PVColliderParamsCustomization.cpp, строка 119 · function

```
void FPVColliderParamsCustomization::CustomizeColliderSelectorWidget(const TSharedPtr<IPropertyHandle> & InChildHandle,IDetailPropertyRow & InRowBuilder)
```

AST · строки 119–243

```
124 Объявляет — const TSharedRef<SWidget> NameWidget = InChildHandle->CreatePropertyNameWidget();
125 Объявляет — const TSharedRef<SWidget> ValueWidget = SNew(SHorizontalBox) + SHorizontalBox::Slot() .HAlign(HAlign_Left) [ InChildHandle->CreatePropertyValueWidget() ] + SHorizontalBox::Slot() .HAlign(HAlign_Right) [ SNew(SHorizontalBox) + SHorizontalBox::Slot() .HAlign(HAlign_Left) [ SNew(SSeparator) .Thickness(1.0f) .Orientation(Orient_Vertical) ] + SHorizontalBox::Slot() .HAlign(HAlign_Right) .AutoWidth() .Padding(2.0f, 0.0f) [ SNew(SBox) .HAlign(HAlign_Center) .VAlign(VAlign_Center) [ SNew(SVerticalBox) + SVerticalBox::Slot() .VAlign(VAlign_Top) .HAlign(HAlign_Center) [ SNew(STextBlock) .Justification(ETextJustify::Center) .Text(FText::FromString("Basic Shapes")) ] + SVerticalBox::Slot() .VAlign(VAlign_Bottom) [ SNew(SHorizontalBox) + SHorizontalBox::Slot() .AutoWidth() .Padding(1.0f) [ MakeDefaultColliderButton( "ClassIcon.Cube", FText::FromString("Cube"), FSimpleDelegate::CreateLambda( [=]() { InChildHandle->SetValue(IAssetRegistry::Get()->GetAssetByObjectPath(UActorFactoryBasicShape::BasicCube)); } ) ) ] + SHorizontalBox::Slot() .AutoWidth() .Padding(1.0f) [ MakeDefaultColliderButton( "ClassIcon.Sphere", FText::FromString("Sphere"), FSimpleDelegate::CreateLambda( [=]() { InChildHandle-> SetValue(IAssetRegistry::Get()->GetAssetByObjectPath(UActorFactoryBasicShape::BasicSphere)); } ) ) ] + SHorizontalBox::Slot() .AutoWidth() .Padding(1.0f) [ MakeDefaultColliderButton( "ClassIcon.Cylinder", FText::FromString("Cylinder"), FSimpleDelegate::CreateLambda( [=]() { InChildHandle->SetValue( IAssetRegistry::Get()->GetAssetByObjectPath(UActorFactoryBasicShape::BasicCylinder)); } ) ) ] + SHorizontalBox::Slot() .AutoWidth() .Padding(1.0f) [ MakeDefaultColliderButton( "ClassIcon.Cone", FText::FromString("Cone"), FSimpleDelegate::CreateLambda( [=]() { InChildHandle->SetValue(IAssetRegistry::Get()->GetAssetByObjectPath(UActorFactoryBasicShape::BasicCone)); } ) ) ] ] ] ] ];
232 Операция — InRowBuilder .CustomWidget(true) .NameContent() [ NameWidget ] .ValueContent() .HAlign(HAlign_Fill) [ ValueWidget ]
```

<a id="sym-313229"></a>

## FPVColliderParamsCustomization::CustomizeColliderSelectorWidget::__anon41d9ffd40202

Plugins/Experimental/ProceduralVegetationEditor/Source/ProceduralVegetationEditor/Private/Customizations/PVColliderParamsCustomization.cpp, строка 174 · function

```
FPVColliderParamsCustomization::CustomizeColliderSelectorWidget::__anon41d9ffd40202()
```

Лямбда AST · строки 174–176

```
173 Захват лямбды — [=]
175 Вызывает InChildHandle->SetValue(IAssetRegistry::Get()->GetAssetByObjectPath(UActorFactoryBasicShape::BasicCube))
```

<a id="sym-313230"></a>

## FPVColliderParamsCustomization::CustomizeColliderSelectorWidget::__anon41d9ffd40302

Plugins/Experimental/ProceduralVegetationEditor/Source/ProceduralVegetationEditor/Private/Customizations/PVColliderParamsCustomization.cpp, строка 189 · function

```
FPVColliderParamsCustomization::CustomizeColliderSelectorWidget::__anon41d9ffd40302()
```

Лямбда AST · строки 189–192

```
188 Захват лямбды — [=]
190 Вызывает InChildHandle-> SetValue(IAssetRegistry::Get()->GetAssetByObjectPath(UActorFactoryBasicShape::BasicSphere))
```

<a id="sym-313231"></a>

## FPVColliderParamsCustomization::CustomizeColliderSelectorWidget::__anon41d9ffd40402

Plugins/Experimental/ProceduralVegetationEditor/Source/ProceduralVegetationEditor/Private/Customizations/PVColliderParamsCustomization.cpp, строка 205 · function

```
FPVColliderParamsCustomization::CustomizeColliderSelectorWidget::__anon41d9ffd40402()
```

Лямбда AST · строки 205–208

```
204 Захват лямбды — [=]
206 Вызывает InChildHandle->SetValue( IAssetRegistry::Get()->GetAssetByObjectPath(UActorFactoryBasicShape::BasicCylinder))
```

<a id="sym-313232"></a>

## FPVColliderParamsCustomization::CustomizeColliderSelectorWidget::__anon41d9ffd40502

Plugins/Experimental/ProceduralVegetationEditor/Source/ProceduralVegetationEditor/Private/Customizations/PVColliderParamsCustomization.cpp, строка 221 · function

```
FPVColliderParamsCustomization::CustomizeColliderSelectorWidget::__anon41d9ffd40502()
```

Лямбда AST · строки 221–223

```
220 Захват лямбды — [=]
222 Вызывает InChildHandle->SetValue(IAssetRegistry::Get()->GetAssetByObjectPath(UActorFactoryBasicShape::BasicCone))
```

<a id="sym-313233"></a>

## FPVColliderParamsCustomization::MakeInstance

Plugins/Experimental/ProceduralVegetationEditor/Source/ProceduralVegetationEditor/Private/Customizations/PVColliderParamsCustomization.h, строка 11 · prototype

```
TSharedRef<IPropertyTypeCustomization> FPVColliderParamsCustomization::MakeInstance()
```

[Разбор связанной реализации](symbols-0314.md#sym-313224)

<a id="sym-313234"></a>

## FPVColliderParamsCustomization::CustomizeHeader

Plugins/Experimental/ProceduralVegetationEditor/Source/ProceduralVegetationEditor/Private/Customizations/PVColliderParamsCustomization.h, строка 13 · prototype

```
void FPVColliderParamsCustomization::CustomizeHeader(TSharedRef<IPropertyHandle> InPropertyHandle,FDetailWidgetRow & HeaderRow,IPropertyTypeCustomizationUtils & InCustomizationUtils)
```

[Разбор связанной реализации](symbols-0314.md#sym-313225)

<a id="sym-313235"></a>

## FPVColliderParamsCustomization::CustomizeChildren

Plugins/Experimental/ProceduralVegetationEditor/Source/ProceduralVegetationEditor/Private/Customizations/PVColliderParamsCustomization.h, строка 19 · prototype

```
void FPVColliderParamsCustomization::CustomizeChildren(TSharedRef<IPropertyHandle> InPropertyHandle,IDetailChildrenBuilder & ChildBuilder,IPropertyTypeCustomizationUtils & InCustomizationUtils)
```

[Разбор связанной реализации](symbols-0314.md#sym-313226)

<a id="sym-313236"></a>

## FPVColliderParamsCustomization::CustomizeColliderSelectorWidget

Plugins/Experimental/ProceduralVegetationEditor/Source/ProceduralVegetationEditor/Private/Customizations/PVColliderParamsCustomization.h, строка 27 · prototype

```
void FPVColliderParamsCustomization::CustomizeColliderSelectorWidget(const TSharedPtr<IPropertyHandle> & InChildHandle,IDetailPropertyRow & InRowBuilder)
```

[Разбор связанной реализации](symbols-0314.md#sym-313228)

<a id="sym-313237"></a>

## FPVFloatRampOwner::FPVFloatRampOwner

Plugins/Experimental/ProceduralVegetationEditor/Source/ProceduralVegetationEditor/Private/Customizations/PVFloatRampCustomization.cpp, строка 25 · function

```
FPVFloatRampOwner::FPVFloatRampOwner(FRichCurve * InCurve,const FName InCurveName)
```

AST · строки 25–33

```
26 Инициализирует — : FloatCurve(InCurve) , CurveOwner(nullptr)
29 Записывает в FloatCurveEditInfo.CurveToEdit значение FloatCurve
30 Записывает в FloatCurveEditInfo.CurveName значение InCurveName
31 Записывает в ConstFloatCurveEditInfo.CurveToEdit значение FloatCurve
32 Записывает в ConstFloatCurveEditInfo.CurveName значение InCurveName
```

<a id="sym-313238"></a>

## FPVFloatRampOwner::FPVFloatRampOwner

Plugins/Experimental/ProceduralVegetationEditor/Source/ProceduralVegetationEditor/Private/Customizations/PVFloatRampCustomization.cpp, строка 35 · function

```
FPVFloatRampOwner::FPVFloatRampOwner(const FPVFloatRampOwner & Other)
```

AST с фрагментами · строки 35–38

```
37 Вызывает this->operator=(Other)
```

<a id="sym-313239"></a>

## FPVFloatRampOwner::operator =

Plugins/Experimental/ProceduralVegetationEditor/Source/ProceduralVegetationEditor/Private/Customizations/PVFloatRampCustomization.cpp, строка 40 · function

```
FPVFloatRampOwner & FPVFloatRampOwner::operator =(const FPVFloatRampOwner & Other)
```

Границы Ctags · строки 40–50

```
42 Записывает в FloatCurve значение Other.FloatCurve
44 Записывает в FloatCurveEditInfo.CurveToEdit значение FloatCurve
45 Записывает в FloatCurveEditInfo.CurveName значение Other.FloatCurveEditInfo.CurveName
46 Записывает в ConstFloatCurveEditInfo.CurveToEdit значение FloatCurve
47 Записывает в ConstFloatCurveEditInfo.CurveName значение Other.ConstFloatCurveEditInfo.CurveName
49 Возвращает *this
```

<a id="sym-313240"></a>

## FPVFloatRampOwner::GetCurves

Plugins/Experimental/ProceduralVegetationEditor/Source/ProceduralVegetationEditor/Private/Customizations/PVFloatRampCustomization.cpp, строка 52 · function

```
TArray<FRichCurveEditInfoConst> FPVFloatRampOwner::GetCurves() const
```

AST · строки 52–55

```
54 Возвращает {ConstFloatCurveEditInfo}
```

<a id="sym-313241"></a>

## FPVFloatRampOwner::GetCurves

Plugins/Experimental/ProceduralVegetationEditor/Source/ProceduralVegetationEditor/Private/Customizations/PVFloatRampCustomization.cpp, строка 57 · function

```
void FPVFloatRampOwner::GetCurves(TAdderReserverRef<FRichCurveEditInfoConst> Curves) const
```

Передаёт управление Curves.Add с аргументами ConstFloatCurveEditInfo. Сам вызов записан как отдельная инструкция.

AST · строки 57–60

```
59 Вызывает Curves.Add(ConstFloatCurveEditInfo)
```

<a id="sym-313242"></a>

## FPVFloatRampOwner::GetCurves

Plugins/Experimental/ProceduralVegetationEditor/Source/ProceduralVegetationEditor/Private/Customizations/PVFloatRampCustomization.cpp, строка 62 · function

```
TArray<FRichCurveEditInfo> FPVFloatRampOwner::GetCurves()
```

AST · строки 62–65

```
64 Возвращает {FloatCurveEditInfo}
```

<a id="sym-313243"></a>

## FPVFloatRampOwner::GetCurveName

Plugins/Experimental/ProceduralVegetationEditor/Source/ProceduralVegetationEditor/Private/Customizations/PVFloatRampCustomization.cpp, строка 67 · function

```
const FName & FPVFloatRampOwner::GetCurveName() const
```

Границы Ctags · строки 67–70

```
69 Возвращает FloatCurveEditInfo.CurveName
```

<a id="sym-313244"></a>

## FPVFloatRampOwner::SetCurveName

Plugins/Experimental/ProceduralVegetationEditor/Source/ProceduralVegetationEditor/Private/Customizations/PVFloatRampCustomization.cpp, строка 72 · function

```
void FPVFloatRampOwner::SetCurveName(const FName InName)
```

AST · строки 72–76

```
74 Записывает в FloatCurveEditInfo.CurveName значение InName
75 Записывает в ConstFloatCurveEditInfo.CurveName значение InName
```

<a id="sym-313245"></a>

## FPVFloatRampOwner::SetCurve

Plugins/Experimental/ProceduralVegetationEditor/Source/ProceduralVegetationEditor/Private/Customizations/PVFloatRampCustomization.cpp, строка 78 · function

```
void FPVFloatRampOwner::SetCurve(FRichCurve * InCurve)
```

AST · строки 78–84

```
80 Записывает в FloatCurve значение InCurve
82 Записывает в FloatCurveEditInfo.CurveToEdit значение FloatCurve
83 Записывает в ConstFloatCurveEditInfo.CurveToEdit значение FloatCurve
```

<a id="sym-313246"></a>

## FPVFloatRampOwner::GetRichCurve

Plugins/Experimental/ProceduralVegetationEditor/Source/ProceduralVegetationEditor/Private/Customizations/PVFloatRampCustomization.cpp, строка 86 · function

```
FRichCurve & FPVFloatRampOwner::GetRichCurve()
```

Границы Ctags · строки 86–89

```
88 Возвращает *FloatCurve
```

<a id="sym-313247"></a>

## FPVFloatRampOwner::GetRichCurve

Plugins/Experimental/ProceduralVegetationEditor/Source/ProceduralVegetationEditor/Private/Customizations/PVFloatRampCustomization.cpp, строка 91 · function

```
const FRichCurve & FPVFloatRampOwner::GetRichCurve() const
```

Границы Ctags · строки 91–94

```
93 Возвращает *FloatCurve
```

<a id="sym-313248"></a>

## FPVFloatRampOwner::SetOwner

Plugins/Experimental/ProceduralVegetationEditor/Source/ProceduralVegetationEditor/Private/Customizations/PVFloatRampCustomization.cpp, строка 96 · function

```
void FPVFloatRampOwner::SetOwner(UObject * InOwner)
```

Выполняет присваивание CurveOwner из InOwner. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 96–99

```
98 Записывает в CurveOwner значение InOwner
```

<a id="sym-313249"></a>

## FPVFloatRampOwner::ModifyOwner

Plugins/Experimental/ProceduralVegetationEditor/Source/ProceduralVegetationEditor/Private/Customizations/PVFloatRampCustomization.cpp, строка 101 · function

```
void FPVFloatRampOwner::ModifyOwner()
```

AST · строки 101–107

```
103 Если (CurveOwner)
105   Вызывает CurveOwner->Modify(true)
```

<a id="sym-313250"></a>

## FPVFloatRampOwner::GetOwner

Plugins/Experimental/ProceduralVegetationEditor/Source/ProceduralVegetationEditor/Private/Customizations/PVFloatRampCustomization.cpp, строка 109 · function

```
UObject * FPVFloatRampOwner::GetOwner()
```

AST · строки 109–112

```
111 Возвращает CurveOwner
```

<a id="sym-313251"></a>

## FPVFloatRampOwner::GetOwner

Plugins/Experimental/ProceduralVegetationEditor/Source/ProceduralVegetationEditor/Private/Customizations/PVFloatRampCustomization.cpp, строка 114 · function

```
const UObject * FPVFloatRampOwner::GetOwner() const
```

AST · строки 114–117

```
116 Возвращает CurveOwner
```

<a id="sym-313252"></a>

## FPVFloatRampOwner::GetOwners

Plugins/Experimental/ProceduralVegetationEditor/Source/ProceduralVegetationEditor/Private/Customizations/PVFloatRampCustomization.cpp, строка 119 · function

```
TArray<const UObject * > FPVFloatRampOwner::GetOwners() const
```

AST · строки 119–126

```
121 Если (CurveOwner)
123   Возвращает {CurveOwner}
125 Возвращает {}
```

<a id="sym-313253"></a>

## FPVFloatRampOwner::OnCurveChanged

Plugins/Experimental/ProceduralVegetationEditor/Source/ProceduralVegetationEditor/Private/Customizations/PVFloatRampCustomization.cpp, строка 128 · function

```
void FPVFloatRampOwner::OnCurveChanged(const TArray<FRichCurveEditInfo> & ChangedCurveEditInfos)
```

AST · строки 128–135

```
130 Если (ChangedCurveEditInfos.Num() > 0)
132   Объявляет — FRealCurve* ChangedRamp = ChangedCurveEditInfos[0].CurveToEdit;
133   Вызывает OnFloatRampChanged().Broadcast(static_cast<FRichCurve*>(ChangedRamp))
```

<a id="sym-313254"></a>

## FPVFloatRampOwner::IsValidCurve

Plugins/Experimental/ProceduralVegetationEditor/Source/ProceduralVegetationEditor/Private/Customizations/PVFloatRampCustomization.cpp, строка 137 · function

```
bool FPVFloatRampOwner::IsValidCurve(FRichCurveEditInfo CurveInfo)
```

Результат определяет оператор == для левого операнда CurveInfo и правого операнда FloatCurveEditInfo.

AST · строки 137–140

```
139 Возвращает CurveInfo == FloatCurveEditInfo
```

<a id="sym-313255"></a>

## FPVFloatRampOwner::OnFloatRampChanged

Plugins/Experimental/ProceduralVegetationEditor/Source/ProceduralVegetationEditor/Private/Customizations/PVFloatRampCustomization.cpp, строка 142 · function

```
FPVFloatRampOwner::FOnFloatRampChanged & FPVFloatRampOwner::OnFloatRampChanged()
```

Границы Ctags · строки 142–145

```
144 Возвращает OnFloatRampChangedDelegate
```

<a id="sym-313256"></a>

## FPVFloatRampOwner::MakeTransactional

Plugins/Experimental/ProceduralVegetationEditor/Source/ProceduralVegetationEditor/Private/Customizations/PVFloatRampCustomization.cpp, строка 147 · function

```
void FPVFloatRampOwner::MakeTransactional()
```

AST · строки 147–153

```
149 Если (CurveOwner)
151   Вызывает CurveOwner->SetFlags(CurveOwner->GetFlags() | RF_Transactional)
```

<a id="sym-313257"></a>

## ClampKeyTime

Plugins/Experimental/ProceduralVegetationEditor/Source/ProceduralVegetationEditor/Private/Customizations/PVFloatRampCustomization.cpp, строка 155 · function

```
void ClampKeyTime(FRealCurve * Curve,const FKeyHandle & KeyHandle,const float Min,const float Max)
```

AST · строки 155–162

```
157 Объявляет — const float KeyTime = Curve->GetKeyTime(KeyHandle);
158 Если (KeyTime < Min || KeyTime > Max)
160   Вызывает Curve->SetKeyTime(KeyHandle, FMath::Clamp(KeyTime, Min, Max))
```

<a id="sym-313258"></a>

## ClampKeyValue

Plugins/Experimental/ProceduralVegetationEditor/Source/ProceduralVegetationEditor/Private/Customizations/PVFloatRampCustomization.cpp, строка 164 · function

```
void ClampKeyValue(FRealCurve * Curve,const FKeyHandle & KeyHandle,const float Min,const float Max)
```

AST · строки 164–171

```
166 Объявляет — const float KeyValue = Curve->GetKeyValue(KeyHandle);
167 Если (KeyValue < Min || KeyValue > Max)
169   Вызывает Curve->SetKeyValue(KeyHandle, FMath::Clamp(KeyValue, Min, Max), false)
```

<a id="sym-313259"></a>

## FPVFloatRampCustomization::FPVFloatRampCustomization

Plugins/Experimental/ProceduralVegetationEditor/Source/ProceduralVegetationEditor/Private/Customizations/PVFloatRampCustomization.cpp, строка 173 · function

```
FPVFloatRampCustomization::FPVFloatRampCustomization()
```

AST · строки 173–182

```
174 Инициализирует — : CurveEditorCommands(&FCurveEditorCommands::Get())
176 Вызывает check(CurveEditorCommands)
178 Если (GEditor)
180   Вызывает GEditor->RegisterForUndo(this)
```

<a id="sym-313260"></a>

## FPVFloatRampCustomization::~FPVFloatRampCustomization

Plugins/Experimental/ProceduralVegetationEditor/Source/ProceduralVegetationEditor/Private/Customizations/PVFloatRampCustomization.cpp, строка 184 · function

```
FPVFloatRampCustomization::~FPVFloatRampCustomization()
```

AST · строки 184–197

```
186 Если (CurveEditor.IsValid() && CurveEditor->GetCurveOwner() == FloatRampOwner.Get())
188   Вызывает CurveEditor->SetCurveOwner(nullptr, false)
191 Вызывает DestroyPopOutWindow()
193 Если (GEditor)
195   Вызывает GEditor->UnregisterForUndo(this)
```

<a id="sym-313261"></a>

## FPVFloatRampCustomization::MakeInstance

Plugins/Experimental/ProceduralVegetationEditor/Source/ProceduralVegetationEditor/Private/Customizations/PVFloatRampCustomization.cpp, строка 199 · function

```
TSharedRef<IPropertyTypeCustomization> FPVFloatRampCustomization::MakeInstance()
```

Возвращает результат MakeShareable с аргументами new FPVFloatRampCustomization. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 199–202

```
201 Возвращает MakeShareable(new FPVFloatRampCustomization)
```

<a id="sym-313262"></a>

## FPVFloatRampCustomization::CustomizeHeader

Plugins/Experimental/ProceduralVegetationEditor/Source/ProceduralVegetationEditor/Private/Customizations/PVFloatRampCustomization.cpp, строка 204 · function

```
void FPVFloatRampCustomization::CustomizeHeader(TSharedRef<IPropertyHandle> InPropertyHandle,FDetailWidgetRow & HeaderRow,IPropertyTypeCustomizationUtils & InCustomizationUtils)
```

AST · строки 204–312

```
210 Записывает в PropertyHandle значение InPropertyHandle
212 Объявляет — TArray<UObject*> OuterObjects;
213 Вызывает PropertyHandle->GetOuterObjects(OuterObjects)
214 Объявляет — TArray<void*> StructPtrs;
215 Вызывает PropertyHandle->AccessRawData(StructPtrs)
217 Если (StructPtrs.Num() == 1)
219   Записывает в FloatRamp значение static_cast<FPVFloatRamp*>(StructPtrs[0])
220   Объявляет — const FName CurveName = *InPropertyHandle->GetPropertyDisplayName().ToString();
222   Записывает в FloatRampOwner значение MakeUnique<FPVFloatRampOwner>(&FloatRamp->EditorCurveData, CurveName)
223   Вызывает check(FloatRampOwner)
225   Если (OuterObjects.Num() == 1)
227     Вызывает FloatRampOwner->SetOwner(OuterObjects[0])
230   Объявляет — const SCurveEditor::FArguments CurveEditorArgs = GetCurveEditorArgs(InPropertyHandle);
231   Объявляет — const float XAxisMin = CurveEditorArgs._ViewMinInput.IsBound() ? CurveEditorArgs._ViewMinInput.Get() + 0.05f : -FLT_MAX;
234   Объявляет — const float XAxisMax = CurveEditorArgs._ViewMaxInput.IsBound() ? CurveEditorArgs._ViewMaxInput.Get() - 0.05f : FLT_MAX;
237   Объявляет — const float YAxisMin = CurveEditorArgs._ViewMinOutput.IsBound() ? CurveEditorArgs._ViewMinOutput.Get() + 0.05f : -FLT_MAX;
240   Объявляет — const float YAxisMax = CurveEditorArgs._ViewMaxOutput.IsBound() ? CurveEditorArgs._ViewMaxOutput.Get() - 0.05f : FLT_MAX;
244   Вызывает FloatRampOwner->OnFloatRampChanged().AddLambda([=, this](FRichCurve* Curve) { for (auto KeyIter = Curve->GetKeyHandleIterator(); KeyIter; ++KeyIter) { if (XAxisMin != -FLT_MAX || XAxisMax != FLT_MAX) ClampKeyTime(Curve, *KeyIter, XAxisMin, XAxisMax); if (YAxisMin != -FLT_MAX || YAxisMax != FLT_MAX) ClampKeyValue(Curve, *KeyIter, YAxisMin, YAxisMax); } if (UObject* const Owner = FloatRampOwner->GetOwner()) { Owner->PostEditChange(); } } )
261   Записывает в bHasHorizontalRange значение CurveEditorArgs._ViewMinInput.IsBound() && CurveEditorArgs._ViewMaxInput.IsBound()
262   Записывает в bHasVerticalRange значение CurveEditorArgs._ViewMinOutput.IsBound() && CurveEditorArgs._ViewMaxOutput.IsBound()
264   Записывает в CurveEditor значение CreateCurveEditor(CurveEditorArgs)
265   Вызывает check(CurveEditor)
267   Записывает в CommandList значение CurveEditor->GetCommands()
269   Вызывает CurveEditor->SetRequireFocusToZoom(true)
270   Вызывает CurveEditor->SetCurveOwner(FloatRampOwner.Get(), true)
271   Вызывает CurveEditor->SetPropertyUtils(InCustomizationUtils.GetPropertyUtilities())
272   Объявляет — TSharedPtr<IPropertyHandle> RootHandle = PropertyHandle;
273   Цикл с условием — while (RootHandle->GetParentHandle().IsValid())
275     Записывает в RootHandle значение RootHandle->GetParentHandle()
277   Вызывает CurveEditor->RegisterToPropertyChangedEvent(RootHandle)
279   Операция — HeaderRow .NameContent() [ InPropertyHandle->CreatePropertyNameWidget() ] .ValueContent() [ SNew(STextBlock) .Text_Lambda( [this] { return FText::Format(LOCTEXT("PVE_CurveKeyCount", "Curve with {0} Key(s)"), FloatRamp->GetRichCurve()->GetNumKeys()); } ) .Font(FAppStyle::GetFontStyle("PropertyWindow.NormalFont")) .TextStyle(FAppStyle::Get(), "DetailsView.CategoryTextStyle") ]
297 Иначе
299   Операция — HeaderRow .NameContent() [ InPropertyHandle->CreatePropertyNameWidget() ] .ValueContent() [ SNew(STextBlock) .Text(StructPtrs.Num() == 0 ? LOCTEXT("PVE_NoCurves", "No Curves - Unable to modify") : LOCTEXT("PVE_MultipleCurves", "Multiple Curves - Unable to modify")) .Font(FAppStyle::GetFontStyle("PropertyWindow.NormalFont")) .TextStyle(FAppStyle::Get(), "DetailsView.CategoryTextStyle") ]
```

<a id="sym-313263"></a>

## FPVFloatRampCustomization::CustomizeHeader::__anon37b0ba480102

Plugins/Experimental/ProceduralVegetationEditor/Source/ProceduralVegetationEditor/Private/Customizations/PVFloatRampCustomization.cpp, строка 245 · function

```
FPVFloatRampCustomization::CustomizeHeader::__anon37b0ba480102(FRichCurve* Curve)
```

Лямбда AST · строки 245–258

```
244 Захват лямбды — [=, this]
246 Цикл — for (auto KeyIter = Curve->GetKeyHandleIterator(); KeyIter; ++KeyIter)
248   Если (XAxisMin != -FLT_MAX || XAxisMax != FLT_MAX)
249     Вызывает ClampKeyTime(Curve, *KeyIter, XAxisMin, XAxisMax)
250   Если (YAxisMin != -FLT_MAX || YAxisMax != FLT_MAX)
251     Вызывает ClampKeyValue(Curve, *KeyIter, YAxisMin, YAxisMax)
254 Если (UObject* const Owner = FloatRampOwner->GetOwner())
256   Вызывает Owner->PostEditChange()
```

<a id="sym-313264"></a>

## FPVFloatRampCustomization::CustomizeHeader::__anon37b0ba480202

Plugins/Experimental/ProceduralVegetationEditor/Source/ProceduralVegetationEditor/Private/Customizations/PVFloatRampCustomization.cpp, строка 289 · function

```
FPVFloatRampCustomization::CustomizeHeader::__anon37b0ba480202
```

Лямбда AST · строки 289–291

```
288 Захват лямбды — [this]
290 Возвращает FText::Format(LOCTEXT("PVE_CurveKeyCount", "Curve with {0} Key(s)"), FloatRamp->GetRichCurve()->GetNumKeys())
```

<a id="sym-313265"></a>

## FPVFloatRampCustomization::CustomizeChildren

Plugins/Experimental/ProceduralVegetationEditor/Source/ProceduralVegetationEditor/Private/Customizations/PVFloatRampCustomization.cpp, строка 314 · function

```
void FPVFloatRampCustomization::CustomizeChildren(TSharedRef<IPropertyHandle> InPropertyHandle,IDetailChildrenBuilder & ChildBuilder,IPropertyTypeCustomizationUtils & InCustomizationUtils)
```

AST · строки 314–359

```
320 Если (!PropertyHandle.IsValid())
322   Записывает в PropertyHandle значение InPropertyHandle
325 Если (!FloatRampOwner)
327   Завершает вызов без значения
330 Вызывает check(CurveEditor)
332 Операция — ChildBuilder .AddCustomRow(FText::FromName(FloatRampOwner->GetCurveName())) .WholeRowContent() .HAlign(HAlign_Fill) .MinDesiredWidth(300) [ SNew(SBorder) .BorderImage(nullptr) .Padding(0.0f) .OnMouseDoubleClick(this, &FPVFloatRampCustomization::OnRampPreviewDoubleClick) [ SNew(SHorizontalBox) + SHorizontalBox::Slot() .AutoWidth() .HAlign(HAlign_Left) [ SNew(SSeparator) .Orientation(Orient_Vertical) .Thickness(1.0f) ] + SHorizontalBox::Slot() .HAlign(HAlign_Fill) [ CreateRampValueWidget(CurveEditor.ToSharedRef(), false) ] ] ]
```

<a id="sym-313266"></a>

## FPVFloatRampCustomization::PostUndo

Plugins/Experimental/ProceduralVegetationEditor/Source/ProceduralVegetationEditor/Private/Customizations/PVFloatRampCustomization.cpp, строка 361 · function

```
void FPVFloatRampCustomization::PostUndo(bool bSuccess)
```

AST · строки 361–381

```
363 Объявляет — TArray<UObject*> OuterObjects;
364 Вызывает PropertyHandle->GetOuterObjects(OuterObjects)
366 Объявляет — TArray<void*> StructPtrs;
367 Вызывает PropertyHandle->AccessRawData(StructPtrs)
368 Если (StructPtrs.Num() == 1)
370   Записывает в FloatRamp значение static_cast<FPVFloatRamp*>(StructPtrs[0])
371   Если (FloatRamp && FloatRampOwner)
373     Если (OuterObjects.Num() == 1)
375       Вызывает FloatRampOwner->SetOwner(OuterObjects[0])
377     Вызывает FloatRampOwner->SetCurve(&FloatRamp->EditorCurveData)
378     Вызывает CurveEditor->SetCurveOwner(FloatRampOwner.Get(), PropertyHandle->IsEditable())
```

<a id="sym-313267"></a>

## FPVFloatRampCustomization::PostRedo

Plugins/Experimental/ProceduralVegetationEditor/Source/ProceduralVegetationEditor/Private/Customizations/PVFloatRampCustomization.cpp, строка 383 · function

```
void FPVFloatRampCustomization::PostRedo(bool bSuccess)
```

Передаёт управление PostUndo с аргументами bSuccess. Сам вызов записан как отдельная инструкция.

AST · строки 383–386

```
385 Вызывает PostUndo(bSuccess)
```

<a id="sym-313268"></a>

## FPVFloatRampCustomization::GetCurveEditorArgs

Plugins/Experimental/ProceduralVegetationEditor/Source/ProceduralVegetationEditor/Private/Customizations/PVFloatRampCustomization.cpp, строка 388 · function

```
SCurveEditor::FArguments FPVFloatRampCustomization::GetCurveEditorArgs(const TSharedRef<IPropertyHandle> & InPropertyHandle)
```

AST · строки 388–454

```
390 Объявляет — SCurveEditor::FArguments Args;
392 Объявляет — static const FName XAxisName(TEXT("XAxisName"));
393 Объявляет — static const FName YAxisName(TEXT("YAxisName"));
395 Объявляет — static const FName XAxisMin(TEXT("XAxisMin"));
396 Объявляет — static const FName XAxisMax(TEXT("XAxisMax"));
397 Объявляет — static const FName YAxisMin(TEXT("YAxisMin"));
398 Объявляет — static const FName YAxisMax(TEXT("YAxisMax"));
400 Если (InPropertyHandle->HasMetaData(XAxisName))
402   Вызывает Args.XAxisName(InPropertyHandle->GetMetaData(XAxisName))
404 Если (InPropertyHandle->HasMetaData(YAxisName))
406   Вызывает Args.YAxisName(InPropertyHandle->GetMetaData(YAxisName))
409 Если (InPropertyHandle->HasMetaData(XAxisMin))
411   Вызывает Args.ViewMinInput_Lambda( [Value = InPropertyHandle->GetFloatMetaData(XAxisMin)] { return Value - 0.05f; } )
418 Если (InPropertyHandle->HasMetaData(XAxisMax))
420   Вызывает Args.ViewMaxInput_Lambda( [Value = InPropertyHandle->GetFloatMetaData(XAxisMax)] { return Value + 0.05f; } )
427 Если (InPropertyHandle->HasMetaData(YAxisMin))
429   Вызывает Args.ViewMinOutput_Lambda( [Value = InPropertyHandle->GetFloatMetaData(YAxisMin)] { return Value - 0.05f; } )
436 Если (InPropertyHandle->HasMetaData(YAxisMax))
438   Вызывает Args.ViewMaxOutput_Lambda( [Value = InPropertyHandle->GetFloatMetaData(YAxisMax)] { return Value + 0.05f; } )
446 Вызывает Args.TimelineLength(0.0f) .HideUI(false) .AllowZoomOutput(true) .ShowZoomButtons(false) .ZoomToFitHorizontal(false) .ZoomToFitVertical(false)
453 Возвращает Args
```

<a id="sym-313269"></a>

## FPVFloatRampCustomization::GetCurveEditorArgs::__anon37b0ba480302

Plugins/Experimental/ProceduralVegetationEditor/Source/ProceduralVegetationEditor/Private/Customizations/PVFloatRampCustomization.cpp, строка 413 · function

```
FPVFloatRampCustomization::GetCurveEditorArgs::__anon37b0ba480302
```

Лямбда AST · строки 413–415

```
412 Захват лямбды — [Value = InPropertyHandle->GetFloatMetaData(XAxisMin)]
414 Возвращает Value - 0.05f
```

<a id="sym-313270"></a>

## FPVFloatRampCustomization::GetCurveEditorArgs::__anon37b0ba480402

Plugins/Experimental/ProceduralVegetationEditor/Source/ProceduralVegetationEditor/Private/Customizations/PVFloatRampCustomization.cpp, строка 422 · function

```
FPVFloatRampCustomization::GetCurveEditorArgs::__anon37b0ba480402
```

Лямбда AST · строки 422–424

```
421 Захват лямбды — [Value = InPropertyHandle->GetFloatMetaData(XAxisMax)]
423 Возвращает Value + 0.05f
```

<a id="sym-313271"></a>

## FPVFloatRampCustomization::GetCurveEditorArgs::__anon37b0ba480502

Plugins/Experimental/ProceduralVegetationEditor/Source/ProceduralVegetationEditor/Private/Customizations/PVFloatRampCustomization.cpp, строка 431 · function

```
FPVFloatRampCustomization::GetCurveEditorArgs::__anon37b0ba480502
```

Лямбда AST · строки 431–433

```
430 Захват лямбды — [Value = InPropertyHandle->GetFloatMetaData(YAxisMin)]
432 Возвращает Value - 0.05f
```

<a id="sym-313272"></a>

## FPVFloatRampCustomization::GetCurveEditorArgs::__anon37b0ba480602

Plugins/Experimental/ProceduralVegetationEditor/Source/ProceduralVegetationEditor/Private/Customizations/PVFloatRampCustomization.cpp, строка 440 · function

```
FPVFloatRampCustomization::GetCurveEditorArgs::__anon37b0ba480602
```

Лямбда AST · строки 440–442

```
439 Захват лямбды — [Value = InPropertyHandle->GetFloatMetaData(YAxisMax)]
441 Возвращает Value + 0.05f
```

<a id="sym-313273"></a>

## FPVFloatRampCustomization::CreateCurveEditor

Plugins/Experimental/ProceduralVegetationEditor/Source/ProceduralVegetationEditor/Private/Customizations/PVFloatRampCustomization.cpp, строка 456 · function

```
TSharedRef<SCurveEditor> FPVFloatRampCustomization::CreateCurveEditor(const SCurveEditor::FArguments & Args) const
```

Возвращает результат SArgumentNew с аргументами Args, SCurveEditor. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 456–459

```
458 Возвращает SArgumentNew(Args, SCurveEditor)
```

<a id="sym-313274"></a>

## FPVFloatRampCustomization::CreateRampValueWidget

Plugins/Experimental/ProceduralVegetationEditor/Source/ProceduralVegetationEditor/Private/Customizations/PVFloatRampCustomization.cpp, строка 461 · function

```
TSharedRef<SWidget> FPVFloatRampCustomization::CreateRampValueWidget(const TSharedRef<SWidget> & ChildContent,bool bIsWindowWidget)
```

AST · строки 461–508

```
463 Объявляет — SVerticalBox::FArguments Slots;
465 Операция — Slots + SVerticalBox::Slot() .AutoHeight() .HAlign(HAlign_Fill) .VAlign(VAlign_Top) [ SNew(SOverlay) + SOverlay::Slot(0) [ SNew(SColorBlock).Color(FLinearColor(0.018f, 0.018f, 0.018f)) ] + SOverlay::Slot(1) .Padding(2.0f) [ CreateRampControlsWidget(bIsWindowWidget) ] ]
483 Если (!bIsWindowWidget)
485   Операция — Slots + SVerticalBox::Slot() [ SNew(SSeparator) .Thickness(1.0f) ]
493 Операция — Slots + SVerticalBox::Slot() .HAlign(HAlign_Fill) .VAlign(VAlign_Fill) .SizeParam(bIsWindowWidget ? TOptional<FSizeParam>(FStretch(1.0f)) : TOptional<FSizeParam>(FAuto())) .MinHeight(bIsWindowWidget ? 400 : 150) [ ChildContent ]
507 Возвращает SArgumentNew(Slots, SVerticalBox)
```

<a id="sym-313275"></a>

## FPVFloatRampCustomization::CreateRampControlsWidget

Plugins/Experimental/ProceduralVegetationEditor/Source/ProceduralVegetationEditor/Private/Customizations/PVFloatRampCustomization.cpp, строка 510 · function

```
TSharedRef<SWidget> FPVFloatRampCustomization::CreateRampControlsWidget(bool bIsWindowWidget)
```

AST с фрагментами · строки 510–652

```
512 Объявляет — SHorizontalBox::FArguments ToolsArgs;
513 Вызывает CommandList->CanExecuteAction(FCurveEditorCommands::Get().ZoomToFitHorizontal.ToSharedRef())
514 Если (CAN_EXECUTE_ACTION(ZoomToFitVertical) && !bHasHorizontalRange)
516   Операция — ToolsArgs + SHorizontalBox::Slot() .HAlign(HAlign_Left) [ SNew(SButton) .ToolTipText(FText::FromString("Zoom To Fit Horizontal")) .OnClicked_Lambda([this] { EXECUTE_ACTION(ZoomToFitHorizontal); return FReply::Handled(); } ) .ContentPadding(1) [ SNew(SImage) .Image(FAppStyle::GetBrush("CurveEd.FitHorizontal")) .ColorAndOpacity(FSlateColor::UseForeground()) ] ]
537 Если (CAN_EXECUTE_ACTION(ZoomToFitVertical) && !bHasVerticalRange)
539   Операция — ToolsArgs + SHorizontalBox::Slot() .HAlign(HAlign_Left) [ SNew(SButton) .ToolTipText(FText::FromString("Zoom To Fit Vertical")) .OnClicked_Lambda([this] { EXECUTE_ACTION(ZoomToFitVertical); return FReply::Handled(); } ) .ContentPadding(1) [ SNew(SImage) .Image(FAppStyle::GetBrush("CurveEd.FitVertical")) .ColorAndOpacity(FSlateColor::UseForeground()) ] ]
560 Объявляет — static const TArray<TSharedPtr<FString>> Presets{ MakeShared<FString>("Flat"), MakeShared<FString>("Hill"), MakeShared<FString>("Linear"), MakeShared<FString>("Smooth"), MakeShared<FString>("Steps"), MakeShared<FString>("Valley"), };
569 Объявляет — SHorizontalBox::FArguments SettingsArgs;
572 Ветка препроцессора — #if 0
573   Если (bIsWindowWidget)
575     Объявляет — SHorizontalBox::FArguments PresetsArgs;
576     Перебор — for (const TSharedPtr<FString>& String : Presets)
578       Операция — PresetsArgs + SHorizontalBox::Slot() .HAlign(HAlign_Right) .VAlign(VAlign_Top) .AutoWidth() [ SNew(SButton) .Text(FText::FromString(*String)) .OnClicked_Lambda([=, this] { OnRampPresetSelected(*String); return FReply::Handled(); } ) ]
594     Операция — SettingsArgs + SHorizontalBox::Slot() .HAlign(HAlign_Right) .VAlign(VAlign_Top) .AutoWidth() [ SArgumentNew(PresetsArgs, SHorizontalBox) ]
603   Фрагмент с неоднозначным синтаксисом — else
606 Операция — SettingsArgs + SHorizontalBox::Slot() .HAlign(HAlign_Right) [ SAssignNew(PresetsComboBox, SComboBox<TSharedPtr<FString>>) .HasDownArrow(false) .ToolTipText(FText::FromString("Presets")) .OptionsSource(&Presets) .ButtonStyle(&FCoreStyle::Get().GetWidgetStyle<FButtonStyle>("Button")) .OnSelectionChanged_Lambda( [this](const TSharedPtr<FString>& SelectedPreset, const ESelectInfo::Type SelectType) { if (SelectType != ESelectInfo::Direct) { OnRampPresetSelected(*SelectedPreset); PresetsComboBox->SetSelectedItem(nullptr); } } ) .OnGenerateWidget_Lambda( [](const TSharedPtr<FString>& Item) { return SNew(STextBlock) .Text(FText::FromString(*Item)); } ) .ContentPadding(1) [ SNew(SImage) .Image(FAppStyle::GetBrush("Icons.Settings")) .ColorAndOpacity(FSlateColor::UseForeground()) ] ]
641 Возвращает SNew(SHorizontalBox) + SHorizontalBox::Slot() .HAlign(HAlign_Left) [ SArgumentNew(ToolsArgs, SHorizontalBox) ] + SHorizontalBox::Slot() .HAlign(HAlign_Right) [ SArgumentNew(SettingsArgs, SHorizontalBox) ]
```

<a id="sym-313276"></a>

## FPVFloatRampCustomization::CreateRampControlsWidget::__anon37b0ba480702

Plugins/Experimental/ProceduralVegetationEditor/Source/ProceduralVegetationEditor/Private/Customizations/PVFloatRampCustomization.cpp, строка 523 · function

```
FPVFloatRampCustomization::CreateRampControlsWidget::__anon37b0ba480702
```

Лямбда AST · строки 523–526

```
522 Захват лямбды — [this]
524 Вызывает EXECUTE_ACTION(ZoomToFitHorizontal)
525 Возвращает FReply::Handled()
```

<a id="sym-313277"></a>

## FPVFloatRampCustomization::CreateRampControlsWidget::__anon37b0ba480802

Plugins/Experimental/ProceduralVegetationEditor/Source/ProceduralVegetationEditor/Private/Customizations/PVFloatRampCustomization.cpp, строка 546 · function

```
FPVFloatRampCustomization::CreateRampControlsWidget::__anon37b0ba480802
```

Лямбда AST · строки 546–549

```
545 Захват лямбды — [this]
547 Вызывает EXECUTE_ACTION(ZoomToFitVertical)
548 Возвращает FReply::Handled()
```

<a id="sym-313278"></a>

## FPVFloatRampCustomization::CreateRampControlsWidget::__anon37b0ba480902

Plugins/Experimental/ProceduralVegetationEditor/Source/ProceduralVegetationEditor/Private/Customizations/PVFloatRampCustomization.cpp, строка 617 · function

```
FPVFloatRampCustomization::CreateRampControlsWidget::__anon37b0ba480902(const TSharedPtr<FString>& SelectedPreset, const ESelectInfo::Type SelectType)
```

Лямбда AST · строки 617–623

```
616 Захват лямбды — [this]
618 Если (SelectType != ESelectInfo::Direct)
620   Вызывает OnRampPresetSelected(*SelectedPreset)
621   Вызывает PresetsComboBox->SetSelectedItem(nullptr)
```

<a id="sym-313279"></a>

## FPVFloatRampCustomization::CreateRampControlsWidget::__anon37b0ba480a02

Plugins/Experimental/ProceduralVegetationEditor/Source/ProceduralVegetationEditor/Private/Customizations/PVFloatRampCustomization.cpp, строка 627 · function

```
FPVFloatRampCustomization::CreateRampControlsWidget::__anon37b0ba480a02(const TSharedPtr<FString>& Item)
```

Лямбда AST · строки 627–630

```
626 Захват лямбды — []
628 Возвращает SNew(STextBlock) .Text(FText::FromString(*Item))
```

<a id="sym-313280"></a>

## FPVFloatRampCustomization::OnRampPresetSelected

Plugins/Experimental/ProceduralVegetationEditor/Source/ProceduralVegetationEditor/Private/Customizations/PVFloatRampCustomization.cpp, строка 654 · function

```
void FPVFloatRampCustomization::OnRampPresetSelected(const FString & Selection) const
```

AST · строки 654–704

```
656 Вызывает check(FloatRamp && FloatRampOwner)
657 Объявляет — FRichCurve& Curve = FloatRamp->EditorCurveData;
659 Объявляет — FScopedTransaction PresetTransaction(FText::FromString("Apply Curve Preset"));
661 Вызывает FloatRampOwner->ModifyOwner()
663 Если (Selection == "Flat")
665   Вызывает Curve.Reset()
666   Вызывает Curve.SetKeyInterpMode(Curve.AddKey(0.5f, 1.0f), RCIM_Constant)
668 Иначе
668   Если (Selection == "Hill")
670     Вызывает Curve.Reset()
671     Вызывает Curve.SetKeyInterpMode(Curve.AddKey(0.0f, 0.0f), RCIM_Cubic)
672     Вызывает Curve.SetKeyInterpMode(Curve.AddKey(0.5f, 1.0f), RCIM_Cubic)
673     Вызывает Curve.SetKeyInterpMode(Curve.AddKey(1.0f, 0.0f), RCIM_Cubic)
675   Иначе
675     Если (Selection == "Linear")
677       Вызывает Curve.Reset()
678       Вызывает Curve.SetKeyInterpMode(Curve.AddKey(0.0f, 0.0f), RCIM_Linear)
679       Вызывает Curve.SetKeyInterpMode(Curve.AddKey(1.0f, 1.0f), RCIM_Linear)
681     Иначе
681       Если (Selection == "Smooth")
683         Вызывает Curve.Reset()
684         Вызывает Curve.SetKeyInterpMode(Curve.AddKey(0.0f, 0.0f), RCIM_Cubic)
685         Вызывает Curve.SetKeyInterpMode(Curve.AddKey(1.0f, 1.0f), RCIM_Cubic)
687       Иначе
687         Если (Selection == "Steps")
689           Вызывает Curve.Reset()
690           Вызывает Curve.SetKeyInterpMode(Curve.AddKey(0.0f, 0.0f), RCIM_Constant)
691           Вызывает Curve.SetKeyInterpMode(Curve.AddKey(0.25f, 1.0f / 3.0f), RCIM_Constant)
692           Вызывает Curve.SetKeyInterpMode(Curve.AddKey(0.5f, 2.0f / 3.0f), RCIM_Constant)
693           Вызывает Curve.SetKeyInterpMode(Curve.AddKey(0.75f, 1.0f), RCIM_Constant)
695         Иначе
695           Если (Selection == "Valley")
697             Вызывает Curve.Reset()
698             Вызывает Curve.SetKeyInterpMode(Curve.AddKey(0.0f, 1.0f), RCIM_Cubic)
699             Вызывает Curve.SetKeyInterpMode(Curve.AddKey(0.5f, 0.0f), RCIM_Cubic)
700             Вызывает Curve.SetKeyInterpMode(Curve.AddKey(1.0f, 1.0f), RCIM_Cubic)
703 Вызывает FloatRampOwner->OnCurveChanged(FloatRampOwner->GetCurves())
```

<a id="sym-313281"></a>

## FPVFloatRampCustomization::OnRampPreviewDoubleClick

Plugins/Experimental/ProceduralVegetationEditor/Source/ProceduralVegetationEditor/Private/Customizations/PVFloatRampCustomization.cpp, строка 706 · function

```
FReply FPVFloatRampCustomization::OnRampPreviewDoubleClick(const FGeometry & InMyGeometry,const FPointerEvent & InMouseEvent)
```

AST · строки 706–739

```
708 Если (InMouseEvent.GetEffectingButton() == EKeys::LeftMouseButton)
710   Вызывает DestroyPopOutWindow()
713   Объявляет — const FVector2f CursorPos = FSlateApplication::Get().GetCursorPos();
714   Объявляет — FSlateRect Anchor(CursorPos.X, CursorPos.Y, CursorPos.X, CursorPos.Y);
716   Объявляет — FVector2f AdjustedSummonLocation = FSlateApplication::Get().CalculatePopupWindowPosition(Anchor, FPVFloatRampCustomization::DEFAULT_WINDOW_SIZE, true, FVector2f::ZeroVector, Orient_Horizontal);
719   Объявляет — TSharedPtr<SWindow> Window = SNew(SWindow) .Title(FText::Format(FText::FromString("{0} - Internal Curve Editor"), PropertyHandle->GetPropertyDisplayName())) .ClientSize(FPVFloatRampCustomization::DEFAULT_WINDOW_SIZE) .ScreenPosition(AdjustedSummonLocation) .AutoCenter(EAutoCenter::None) .SupportsMaximize(false) .SupportsMinimize(false) .SizingRule(ESizingRule::FixedSize);
728   Вызывает check(CurveEditor)
729   Объявляет — const TSharedRef<SWidget> CurveWindowWidget = CreateRampValueWidget(CurveEditor.ToSharedRef(), true);
730   Вызывает Window->SetContent(CurveWindowWidget)
732   Объявляет — FWidgetPath WidgetPath;
733   Вызывает FSlateApplication::Get().GeneratePathToWidgetChecked(CurveEditor.ToSharedRef(), WidgetPath)
734   Записывает в Window значение FSlateApplication::Get().AddWindowAsNativeChild(Window.ToSharedRef(), WidgetPath.GetWindow())
736   Записывает в CurveEditorWindow значение Window
738 Возвращает FReply::Handled()
```

<a id="sym-313282"></a>

## FPVFloatRampCustomization::DestroyPopOutWindow

Plugins/Experimental/ProceduralVegetationEditor/Source/ProceduralVegetationEditor/Private/Customizations/PVFloatRampCustomization.cpp, строка 741 · function

```
void FPVFloatRampCustomization::DestroyPopOutWindow()
```

AST · строки 741–748

```
743 Если (CurveEditorWindow.IsValid())
745   Вызывает CurveEditorWindow.Pin()->RequestDestroyWindow()
746   Вызывает CurveEditorWindow.Reset()
```

<a id="sym-313283"></a>

## FPVFloatRampOwner::DECLARE_MULTICAST_DELEGATE_OneParam

Plugins/Experimental/ProceduralVegetationEditor/Source/ProceduralVegetationEditor/Private/Customizations/PVFloatRampCustomization.h, строка 17 · prototype

```
FPVFloatRampOwner::DECLARE_MULTICAST_DELEGATE_OneParam(FOnFloatRampChanged,FRichCurve *)
```

Явное объявление · строки 17–17

```
Объявляет многоадресный делегат. Аргументы объявления — (FOnFloatRampChanged,FRichCurve *). Вызов макроса создаёт тип; выполнение привязанных обработчиков происходит при обращении к экземпляру делегата.
Source/Runtime/Core/Public/Delegates/DelegateCombinations.h:49  UE_PRIVATE_DECLARE_MULTICAST_DELEGATE(DelegateName, void(Param1Type))
```

<a id="sym-313284"></a>

## FPVFloatRampOwner::FPVFloatRampOwner

Plugins/Experimental/ProceduralVegetationEditor/Source/ProceduralVegetationEditor/Private/Customizations/PVFloatRampCustomization.h, строка 20 · prototype

```
FPVFloatRampOwner::FPVFloatRampOwner(FRichCurve * InCurve,const FName InCurveName=NAME_None)
```

[Разбор связанной реализации](symbols-0314.md#sym-313237)

<a id="sym-313285"></a>

## FPVFloatRampOwner::FPVFloatRampOwner

Plugins/Experimental/ProceduralVegetationEditor/Source/ProceduralVegetationEditor/Private/Customizations/PVFloatRampCustomization.h, строка 21 · prototype

```
FPVFloatRampOwner::FPVFloatRampOwner(const FPVFloatRampOwner & Other)
```

[Разбор связанной реализации](symbols-0314.md#sym-313238)

<a id="sym-313286"></a>

## FPVFloatRampOwner::operator =

Plugins/Experimental/ProceduralVegetationEditor/Source/ProceduralVegetationEditor/Private/Customizations/PVFloatRampCustomization.h, строка 22 · prototype

```
FPVFloatRampOwner & FPVFloatRampOwner::operator =(const FPVFloatRampOwner & Other)
```

[Разбор связанной реализации](symbols-0314.md#sym-313239)

<a id="sym-313287"></a>

## FPVFloatRampOwner::FPVFloatRampOwner

Plugins/Experimental/ProceduralVegetationEditor/Source/ProceduralVegetationEditor/Private/Customizations/PVFloatRampCustomization.h, строка 24 · prototype

```
FPVFloatRampOwner::FPVFloatRampOwner(FPVFloatRampOwner && Other)
```

Явное объявление · строки 24–24

```
Функция явно удалена (= delete). Использование выбранной перегрузки недопустимо.
```

<a id="sym-313288"></a>

## FPVFloatRampOwner::operator =

Plugins/Experimental/ProceduralVegetationEditor/Source/ProceduralVegetationEditor/Private/Customizations/PVFloatRampCustomization.h, строка 25 · prototype

```
FPVFloatRampOwner & FPVFloatRampOwner::operator =(FPVFloatRampOwner && Other)
```

Явное объявление · строки 25–25

```
Оператор явно удалён. Выражение, для которого разрешение перегрузки выбирает этот оператор, недопустимо.
```

<a id="sym-313289"></a>

## FPVFloatRampOwner::GetCurves

Plugins/Experimental/ProceduralVegetationEditor/Source/ProceduralVegetationEditor/Private/Customizations/PVFloatRampCustomization.h, строка 28 · prototype

```
TArray<FRichCurveEditInfoConst> FPVFloatRampOwner::GetCurves() const
```

[Разбор связанной реализации](symbols-0314.md#sym-313240)

<a id="sym-313290"></a>

## FPVFloatRampOwner::GetCurves

Plugins/Experimental/ProceduralVegetationEditor/Source/ProceduralVegetationEditor/Private/Customizations/PVFloatRampCustomization.h, строка 29 · prototype

```
void FPVFloatRampOwner::GetCurves(TAdderReserverRef<FRichCurveEditInfoConst> Curves) const
```

[Разбор связанной реализации](symbols-0314.md#sym-313241)

<a id="sym-313291"></a>

## FPVFloatRampOwner::GetCurves

Plugins/Experimental/ProceduralVegetationEditor/Source/ProceduralVegetationEditor/Private/Customizations/PVFloatRampCustomization.h, строка 30 · prototype

```
TArray<FRichCurveEditInfo> FPVFloatRampOwner::GetCurves()
```

[Разбор связанной реализации](symbols-0314.md#sym-313242)

<a id="sym-313292"></a>

## FPVFloatRampOwner::GetCurveName

Plugins/Experimental/ProceduralVegetationEditor/Source/ProceduralVegetationEditor/Private/Customizations/PVFloatRampCustomization.h, строка 32 · prototype

```
const FName & FPVFloatRampOwner::GetCurveName() const
```

[Разбор связанной реализации](symbols-0314.md#sym-313243)

<a id="sym-313293"></a>

## FPVFloatRampOwner::SetCurveName

Plugins/Experimental/ProceduralVegetationEditor/Source/ProceduralVegetationEditor/Private/Customizations/PVFloatRampCustomization.h, строка 33 · prototype

```
void FPVFloatRampOwner::SetCurveName(const FName InName)
```

[Разбор связанной реализации](symbols-0314.md#sym-313244)

<a id="sym-313294"></a>

## FPVFloatRampOwner::SetCurve

Plugins/Experimental/ProceduralVegetationEditor/Source/ProceduralVegetationEditor/Private/Customizations/PVFloatRampCustomization.h, строка 34 · prototype

```
void FPVFloatRampOwner::SetCurve(FRichCurve * InCurve)
```

[Разбор связанной реализации](symbols-0314.md#sym-313245)

<a id="sym-313295"></a>

## FPVFloatRampOwner::GetRichCurve

Plugins/Experimental/ProceduralVegetationEditor/Source/ProceduralVegetationEditor/Private/Customizations/PVFloatRampCustomization.h, строка 35 · prototype

```
FRichCurve & FPVFloatRampOwner::GetRichCurve()
```

[Разбор связанной реализации](symbols-0314.md#sym-313246)

<a id="sym-313296"></a>

## FPVFloatRampOwner::GetRichCurve

Plugins/Experimental/ProceduralVegetationEditor/Source/ProceduralVegetationEditor/Private/Customizations/PVFloatRampCustomization.h, строка 36 · prototype

```
const FRichCurve & FPVFloatRampOwner::GetRichCurve() const
```

[Разбор связанной реализации](symbols-0314.md#sym-313247)

<a id="sym-313297"></a>

## FPVFloatRampOwner::SetOwner

Plugins/Experimental/ProceduralVegetationEditor/Source/ProceduralVegetationEditor/Private/Customizations/PVFloatRampCustomization.h, строка 38 · prototype

```
void FPVFloatRampOwner::SetOwner(UObject * InOwner)
```

[Разбор связанной реализации](symbols-0314.md#sym-313248)

<a id="sym-313298"></a>

## FPVFloatRampOwner::GetOwner

Plugins/Experimental/ProceduralVegetationEditor/Source/ProceduralVegetationEditor/Private/Customizations/PVFloatRampCustomization.h, строка 39 · prototype

```
UObject * FPVFloatRampOwner::GetOwner()
```

[Разбор связанной реализации](symbols-0314.md#sym-313250)

<a id="sym-313299"></a>

## FPVFloatRampOwner::GetOwner

Plugins/Experimental/ProceduralVegetationEditor/Source/ProceduralVegetationEditor/Private/Customizations/PVFloatRampCustomization.h, строка 40 · prototype

```
const UObject * FPVFloatRampOwner::GetOwner() const
```

[Разбор связанной реализации](symbols-0314.md#sym-313251)

<a id="sym-313300"></a>

## FPVFloatRampOwner::GetOwners

Plugins/Experimental/ProceduralVegetationEditor/Source/ProceduralVegetationEditor/Private/Customizations/PVFloatRampCustomization.h, строка 41 · prototype

```
TArray<const UObject * > FPVFloatRampOwner::GetOwners() const
```

[Разбор связанной реализации](symbols-0314.md#sym-313252)

<a id="sym-313301"></a>

## FPVFloatRampOwner::ModifyOwner

Plugins/Experimental/ProceduralVegetationEditor/Source/ProceduralVegetationEditor/Private/Customizations/PVFloatRampCustomization.h, строка 42 · prototype

```
void FPVFloatRampOwner::ModifyOwner()
```

[Разбор связанной реализации](symbols-0314.md#sym-313249)

<a id="sym-313302"></a>

## FPVFloatRampOwner::MakeTransactional

Plugins/Experimental/ProceduralVegetationEditor/Source/ProceduralVegetationEditor/Private/Customizations/PVFloatRampCustomization.h, строка 43 · prototype

```
void FPVFloatRampOwner::MakeTransactional()
```

[Разбор связанной реализации](symbols-0314.md#sym-313256)

<a id="sym-313303"></a>

## FPVFloatRampOwner::OnCurveChanged

Plugins/Experimental/ProceduralVegetationEditor/Source/ProceduralVegetationEditor/Private/Customizations/PVFloatRampCustomization.h, строка 45 · prototype

```
void FPVFloatRampOwner::OnCurveChanged(const TArray<FRichCurveEditInfo> & ChangedCurveEditInfos)
```

[Разбор связанной реализации](symbols-0314.md#sym-313253)

<a id="sym-313304"></a>

## FPVFloatRampOwner::IsValidCurve

Plugins/Experimental/ProceduralVegetationEditor/Source/ProceduralVegetationEditor/Private/Customizations/PVFloatRampCustomization.h, строка 46 · prototype

```
bool FPVFloatRampOwner::IsValidCurve(FRichCurveEditInfo CurveInfo)
```

[Разбор связанной реализации](symbols-0314.md#sym-313254)

<a id="sym-313305"></a>

## FPVFloatRampOwner::OnFloatRampChanged

Plugins/Experimental/ProceduralVegetationEditor/Source/ProceduralVegetationEditor/Private/Customizations/PVFloatRampCustomization.h, строка 48 · prototype

```
FOnFloatRampChanged & FPVFloatRampOwner::OnFloatRampChanged()
```

[Разбор связанной реализации](symbols-0314.md#sym-313255)

<a id="sym-313306"></a>

## FPVFloatRampCustomization::FPVFloatRampCustomization

Plugins/Experimental/ProceduralVegetationEditor/Source/ProceduralVegetationEditor/Private/Customizations/PVFloatRampCustomization.h, строка 64 · prototype

```
FPVFloatRampCustomization::FPVFloatRampCustomization()
```

[Разбор связанной реализации](symbols-0314.md#sym-313259)

<a id="sym-313307"></a>

## FPVFloatRampCustomization::MakeInstance

Plugins/Experimental/ProceduralVegetationEditor/Source/ProceduralVegetationEditor/Private/Customizations/PVFloatRampCustomization.h, строка 67 · prototype

```
TSharedRef<IPropertyTypeCustomization> FPVFloatRampCustomization::MakeInstance()
```

[Разбор связанной реализации](symbols-0314.md#sym-313261)

<a id="sym-313308"></a>

## FPVFloatRampCustomization::CustomizeHeader

Plugins/Experimental/ProceduralVegetationEditor/Source/ProceduralVegetationEditor/Private/Customizations/PVFloatRampCustomization.h, строка 69 · prototype

```
void FPVFloatRampCustomization::CustomizeHeader(TSharedRef<IPropertyHandle> InPropertyHandle,FDetailWidgetRow & HeaderRow,IPropertyTypeCustomizationUtils & InCustomizationUtils)
```

[Разбор связанной реализации](symbols-0314.md#sym-313262)

<a id="sym-313309"></a>

## FPVFloatRampCustomization::CustomizeChildren

Plugins/Experimental/ProceduralVegetationEditor/Source/ProceduralVegetationEditor/Private/Customizations/PVFloatRampCustomization.h, строка 75 · prototype

```
void FPVFloatRampCustomization::CustomizeChildren(TSharedRef<IPropertyHandle> InPropertyHandle,IDetailChildrenBuilder & ChildBuilder,IPropertyTypeCustomizationUtils & InCustomizationUtils)
```

[Разбор связанной реализации](symbols-0314.md#sym-313265)

<a id="sym-313310"></a>

## FPVFloatRampCustomization::PostUndo

Plugins/Experimental/ProceduralVegetationEditor/Source/ProceduralVegetationEditor/Private/Customizations/PVFloatRampCustomization.h, строка 82 · prototype

```
void FPVFloatRampCustomization::PostUndo(bool bSuccess)
```

[Разбор связанной реализации](symbols-0314.md#sym-313266)

<a id="sym-313311"></a>

## FPVFloatRampCustomization::PostRedo

Plugins/Experimental/ProceduralVegetationEditor/Source/ProceduralVegetationEditor/Private/Customizations/PVFloatRampCustomization.h, строка 83 · prototype

```
void FPVFloatRampCustomization::PostRedo(bool bSuccess)
```

[Разбор связанной реализации](symbols-0314.md#sym-313267)

<a id="sym-313312"></a>

## FPVFloatRampCustomization::GetCurveEditorArgs

Plugins/Experimental/ProceduralVegetationEditor/Source/ProceduralVegetationEditor/Private/Customizations/PVFloatRampCustomization.h, строка 86 · prototype

```
SCurveEditor::FArguments FPVFloatRampCustomization::GetCurveEditorArgs(const TSharedRef<IPropertyHandle> & InPropertyHandle)
```

[Разбор связанной реализации](symbols-0314.md#sym-313268)

<a id="sym-313313"></a>

## FPVFloatRampCustomization::CreateCurveEditor

Plugins/Experimental/ProceduralVegetationEditor/Source/ProceduralVegetationEditor/Private/Customizations/PVFloatRampCustomization.h, строка 88 · prototype

```
TSharedRef<SCurveEditor> FPVFloatRampCustomization::CreateCurveEditor(const SCurveEditor::FArguments & Args) const
```

[Разбор связанной реализации](symbols-0314.md#sym-313273)

<a id="sym-313314"></a>

## FPVFloatRampCustomization::CreateRampValueWidget

Plugins/Experimental/ProceduralVegetationEditor/Source/ProceduralVegetationEditor/Private/Customizations/PVFloatRampCustomization.h, строка 89 · prototype

```
TSharedRef<SWidget> FPVFloatRampCustomization::CreateRampValueWidget(const TSharedRef<SWidget> & ChildContent,bool bIsWindowWidget=false)
```

[Разбор связанной реализации](symbols-0314.md#sym-313274)

<a id="sym-313315"></a>

## FPVFloatRampCustomization::CreateRampControlsWidget

Plugins/Experimental/ProceduralVegetationEditor/Source/ProceduralVegetationEditor/Private/Customizations/PVFloatRampCustomization.h, строка 90 · prototype

```
TSharedRef<SWidget> FPVFloatRampCustomization::CreateRampControlsWidget(bool bIsWindowWidget=false)
```

[Разбор связанной реализации](symbols-0314.md#sym-313275)

<a id="sym-313316"></a>

## FPVFloatRampCustomization::OnRampPresetSelected

Plugins/Experimental/ProceduralVegetationEditor/Source/ProceduralVegetationEditor/Private/Customizations/PVFloatRampCustomization.h, строка 92 · prototype

```
void FPVFloatRampCustomization::OnRampPresetSelected(const FString & Selection) const
```

[Разбор связанной реализации](symbols-0314.md#sym-313280)

<a id="sym-313317"></a>

## FPVFloatRampCustomization::OnRampPreviewDoubleClick

Plugins/Experimental/ProceduralVegetationEditor/Source/ProceduralVegetationEditor/Private/Customizations/PVFloatRampCustomization.h, строка 94 · prototype

```
FReply FPVFloatRampCustomization::OnRampPreviewDoubleClick(const FGeometry & InMyGeometry,const FPointerEvent & InMouseEvent)
```

[Разбор связанной реализации](symbols-0314.md#sym-313281)

<a id="sym-313318"></a>

## FPVFloatRampCustomization::DestroyPopOutWindow

Plugins/Experimental/ProceduralVegetationEditor/Source/ProceduralVegetationEditor/Private/Customizations/PVFloatRampCustomization.h, строка 95 · prototype

```
void FPVFloatRampCustomization::DestroyPopOutWindow()
```

[Разбор связанной реализации](symbols-0314.md#sym-313282)

<a id="sym-313319"></a>

## FPVGrowerSettingsCustomization::ActiveSection

Plugins/Experimental/ProceduralVegetationEditor/Source/ProceduralVegetationEditor/Private/Customizations/PVGrowerSettingsCustomization.cpp, строка 33 · prototype

```
FString FPVGrowerSettingsCustomization::ActiveSection(SectionAll)
```

Комментарий исходника

```
TODO(Nain): verify "All" is the right default now that "Basic" is never a valid button.
```

<a id="sym-313320"></a>

## __anon14efa0a90211::GetTopLevelCategory

Plugins/Experimental/ProceduralVegetationEditor/Source/ProceduralVegetationEditor/Private/Customizations/PVGrowerSettingsCustomization.cpp, строка 38 · function

```
FString __anon14efa0a90211::GetTopLevelCategory(const FString & Category)
```

AST · строки 38–46

```
40 Объявляет — int32 PipeIndex;
41 Если (Category.FindChar(TEXT('|'), PipeIndex))
43   Возвращает Category.Left(PipeIndex).TrimEnd()
45 Возвращает Category
```

<a id="sym-313321"></a>

## __anon14efa0a90211::GetSectionLabel

Plugins/Experimental/ProceduralVegetationEditor/Source/ProceduralVegetationEditor/Private/Customizations/PVGrowerSettingsCustomization.cpp, строка 49 · function

```
FString __anon14efa0a90211::GetSectionLabel(const FString & SectionId)
```

AST · строки 49–57

```
51 Объявляет — int32 PipeIndex;
52 Если (SectionId.FindLastChar(TEXT('|'), PipeIndex))
54   Возвращает SectionId.RightChop(PipeIndex + 1).TrimStart()
56 Возвращает SectionId
```

<a id="sym-313322"></a>

## SPVScrollAnchor::SLATE_BEGIN_ARGS

Plugins/Experimental/ProceduralVegetationEditor/Source/ProceduralVegetationEditor/Private/Customizations/PVGrowerSettingsCustomization.cpp, строка 75 · function

```
SPVScrollAnchor::SLATE_BEGIN_ARGS(SPVScrollAnchor)
```

AST · строки 75–75

```
75 Пустое тело функции.
```

<a id="sym-313323"></a>

## SPVScrollAnchor::SLATE_END_ARGS

Plugins/Experimental/ProceduralVegetationEditor/Source/ProceduralVegetationEditor/Private/Customizations/PVGrowerSettingsCustomization.cpp, строка 76 · function

```
SPVScrollAnchor::SLATE_END_ARGS()
```

Границы Ctags · строки 76–78

```
78 Пустое тело функции.
```

<a id="sym-313324"></a>

## SPVScrollAnchor::OnPaint

Plugins/Experimental/ProceduralVegetationEditor/Source/ProceduralVegetationEditor/Private/Customizations/PVGrowerSettingsCustomization.cpp, строка 80 · function

```
int32 SPVScrollAnchor::OnPaint(const FPaintArgs & Args,const FGeometry & AllottedGeometry,const FSlateRect & MyCullingRect,FSlateWindowElementList & OutDrawElements,int32 LayerId,const FWidgetStyle & InWidgetStyle,bool bParentEnabled) const
```

AST · строки 80–91

```
85 Если (!bScrolled)
87   Записывает в bScrolled значение true
88   Вызывает ScrollToTop(GetParentWidget())
90 Возвращает LayerId
```

<a id="sym-313325"></a>

## SPVScrollAnchor::ComputeDesiredSize

Plugins/Experimental/ProceduralVegetationEditor/Source/ProceduralVegetationEditor/Private/Customizations/PVGrowerSettingsCustomization.cpp, строка 93 · function

```
FVector2D SPVScrollAnchor::ComputeDesiredSize(float) const
```

AST · строки 93–96

```
95 Возвращает FVector2D::ZeroVector
```

<a id="sym-313326"></a>

## SPVScrollAnchor::ScrollToTop

Plugins/Experimental/ProceduralVegetationEditor/Source/ProceduralVegetationEditor/Private/Customizations/PVGrowerSettingsCustomization.cpp, строка 98 · function

```
void SPVScrollAnchor::ScrollToTop(TSharedPtr<SWidget> Widget)
```

AST · строки 98–112

```
100 Цикл с условием — while (Widget.IsValid())
102   Объявляет — const FName WidgetType = Widget->GetType();
103   Если (WidgetType == TEXT("SDetailTree") || WidgetType == TEXT("STreeView") || WidgetType == TEXT("SListView"))
107     Вызывает StaticCastSharedPtr<STableViewBase>(Widget)->ScrollToTop()
108     Выходит из ближайшего цикла или switch — break;
110   Записывает в Widget значение Widget->GetParentWidget()
```

<a id="sym-313327"></a>

## FPVGrowerSettingsCustomization::MakeInstance

Plugins/Experimental/ProceduralVegetationEditor/Source/ProceduralVegetationEditor/Private/Customizations/PVGrowerSettingsCustomization.cpp, строка 120 · function

```
TSharedRef<IDetailCustomization> FPVGrowerSettingsCustomization::MakeInstance()
```

AST · строки 120–123

```
122 Возвращает MakeShareable(new FPVGrowerSettingsCustomization())
```

<a id="sym-313328"></a>

## FPVGrowerSettingsCustomization::CustomizeDetails

Plugins/Experimental/ProceduralVegetationEditor/Source/ProceduralVegetationEditor/Private/Customizations/PVGrowerSettingsCustomization.cpp, строка 125 · function

```
void FPVGrowerSettingsCustomization::CustomizeDetails(IDetailLayoutBuilder & DetailBuilder)
```

AST · строки 125–603

```
135 Объявляет — TArray<TSharedPtr<IPropertyHandle>> RootChildren;
138 Объявляет — TSharedRef<IPropertyHandle> GrowerParamsHandle = DetailBuilder.GetProperty(GET_MEMBER_NAME_CHECKED(UPVGrowerSettings, GrowerParams));
141 Если (GrowerParamsHandle->IsValidHandle())
144   Вызывает DetailBuilder.HideProperty(GrowerParamsHandle)
145   Объявляет — uint32 Num = 0;
146   Вызывает GrowerParamsHandle->GetNumChildren(Num)
147   Цикл — for (uint32 i = 0; i < Num; ++i)
148     Вызывает RootChildren.Add(GrowerParamsHandle->GetChildHandle(i))
150 Иначе
153   Объявляет — TArray<TWeakObjectPtr<UObject>> TempObjects;
154   Вызывает DetailBuilder.GetObjectsBeingCustomized(TempObjects)
155   Если (TempObjects.IsValidIndex(0) && TempObjects[0].IsValid())
157     Объявляет — UClass* Class = TempObjects[0]->GetClass();
158     Цикл — for (TFieldIterator<FProperty> PropIt(Class, EFieldIteratorFlags::ExcludeSuper); PropIt; ++PropIt)
160       Объявляет — FProperty* Prop = *PropIt;
161       Если (!Prop->HasAnyPropertyFlags(CPF_Edit))
161         Переходит к следующей итерации — continue;
162       Объявляет — TSharedRef<IPropertyHandle> Handle = DetailBuilder.GetProperty(Prop->GetFName(), Class);
163       Если (Handle->IsValidHandle())
164         Вызывает RootChildren.Add(Handle)
170 Объявляет — TArray<FString> DiscoveredSections;
174 Перебор — for (const TSharedPtr<IPropertyHandle>& Child : RootChildren)
176   Если (!Child.IsValid())
178     Переходит к следующей итерации — continue;
181   Объявляет — const FProperty* Prop = Child->GetProperty();
182   Если (!Prop)
184     Переходит к следующей итерации — continue;
187   Объявляет — const FString Category = Prop->GetMetaData(TEXT("Category"));
188   Если (Category.IsEmpty())
190     Переходит к следующей итерации — continue;
193   Вызывает DetailBuilder.HideProperty(Child.ToSharedRef())
194   Вызывает DetailBuilder.HideCategory(FName(*Category))
196   Объявляет — const FString TopLevel = GetTopLevelCategory(Category);
197   Вызывает DetailBuilder.HideCategory(FName(*TopLevel))
201   Объявляет — uint32 NumSubChildren = 0;
202   Вызывает Child->GetNumChildren(NumSubChildren)
207   Объявляет — bool bUseInnerCategoryGrouping = Category.Contains(TEXT("|"));
208   Если (!bUseInnerCategoryGrouping)
210     Цикл — for (uint32 j = 0; j < NumSubChildren; ++j)
212       Объявляет — TSharedPtr<IPropertyHandle> SubChild = Child->GetChildHandle(j);
213       Объявляет — const FProperty* SubProp = SubChild.IsValid() ? SubChild->GetProperty() : nullptr;
214       Если (SubProp && !SubProp->GetMetaData(TEXT("Category")).IsEmpty())
216         Записывает в bUseInnerCategoryGrouping значение true
217         Выходит из ближайшего цикла или switch — break;
225   Если (TopLevel != SectionBasic && TopLevel != SectionPreset)
227     Если (bUseInnerCategoryGrouping && Prop->HasMetaData(TEXT("InnerCategoryToggle")))
229       Цикл — for (uint32 j = 0; j < NumSubChildren; ++j)
231         Объявляет — TSharedPtr<IPropertyHandle> SubChild = Child->GetChildHandle(j);
232         Если (!SubChild.IsValid())
232           Переходит к следующей итерации — continue;
233         Объявляет — const FProperty* SubProp = SubChild->GetProperty();
234         Если (SubProp)
236           Объявляет — const FString InnerCat = SubProp->GetMetaData(TEXT("Category"));
237           Если (!InnerCat.IsEmpty())
238             Вызывает DiscoveredSections.AddUnique(InnerCat)
242     Иначе
244       Вызывает DiscoveredSections.AddUnique(TopLevel)
248   Цикл — for (uint32 j = 0; j < NumSubChildren; ++j)
250     Объявляет — TSharedPtr<IPropertyHandle> SubChild = Child->GetChildHandle(j);
251     Если (!SubChild.IsValid())
253       Переходит к следующей итерации — continue;
256     Объявляет — const FProperty* SubProp = SubChild->GetProperty();
257     Если (SubProp)
259       Объявляет — const FString SubCategory = SubProp->GetMetaData(TEXT("Category"));
260       Если (!SubCategory.IsEmpty())
262         Вызывает DetailBuilder.HideCategory(FName(*SubCategory))
268     Если (bUseInnerCategoryGrouping)
270       Вызывает DetailBuilder.HideProperty(SubChild.ToSharedRef())
275       Объявляет — uint32 NumGrandChildren = 0;
276       Вызывает SubChild->GetNumChildren(NumGrandChildren)
277       Цикл — for (uint32 k = 0; k < NumGrandChildren; ++k)
279         Объявляет — TSharedPtr<IPropertyHandle> GrandChild = SubChild->GetChildHandle(k);
280         Если (!GrandChild.IsValid())
280           Переходит к следующей итерации — continue;
281         Вызывает DetailBuilder.HideProperty(GrandChild.ToSharedRef())
282         Объявляет — const FProperty* GrandProp = GrandChild->GetProperty();
283         Если (GrandProp)
285           Объявляет — const FString GrandCat = GrandProp->GetMetaData(TEXT("Category"));
286           Если (!GrandCat.IsEmpty())
287             Вызывает DetailBuilder.HideCategory(FName(*GrandCat))
296 Объявляет — TSharedRef<IPropertyHandle> PresetHandle =DetailBuilder.GetProperty(GET_MEMBER_NAME_CHECKED(UPVGrowerSettings, Preset));
298 Вызывает DetailBuilder.HideCategory(TEXT("Preset"))
300 Если (PresetHandle->IsValidHandle())
302   Вызывает DetailBuilder.HideProperty(PresetHandle)
306 Объявляет — const bool bHasPreset = PresetHandle->IsValidHandle();
308 Если (ActiveSection != SectionAll && !(bHasPreset && ActiveSection == SectionPreset) && !DiscoveredSections.Contains(ActiveSection))
310   Записывает в ActiveSection значение SectionAll
315 Объявляет — IDetailCategoryBuilder& SettingsCategory = DetailBuilder.EditCategory(TEXT("Settings"), FText::GetEmpty(), ECategoryPriority::Important);
324 Объявляет — TSharedRef<SWrapBox> ButtonBar = SNew(SWrapBox).UseAllottedSize(true);
326 Объявляет — TWeakPtr<SWidget> WeakButtonBar = ButtonBar;
327 Объявляет — TWeakPtr<IPropertyUtilities> WeakUtils = DetailBuilder.GetPropertyUtilities();
329 Объявляет — auto AddSectionButton = [WeakButtonBar, WeakUtils, ButtonBar](const FString& SectionName, const FText& Label) { ButtonBar->AddSlot() .Padding(2.f, 2.f) [ SNew(SCheckBox) .Style(FAppStyle::Get(), "DetailsView.SectionButton") .OnCheckStateChanged_Lambda([SectionName, WeakButtonBar, WeakUtils](ECheckBoxState) { ActiveSection = SectionName; if (TSharedPtr<SWidget> Widget = WeakButtonBar.Pin()) { SPVScrollAnchor::ScrollToTop(Widget); } }) .IsChecked_Lambda([SectionName]() { return ActiveSection == SectionName ? ECheckBoxState::Checked : ECheckBoxState::Unchecked; }) [ SNew(STextBlock) .TextStyle(FAppStyle::Get(), "SmallText") .Text(Label) ] ]; };
359 Вызывает AddSectionButton(SectionAll, LOCTEXT("All", "All"))
360 Если (bHasPreset)
362   Вызывает AddSectionButton(SectionPreset, LOCTEXT("Preset", "Preset"))
364 Перебор — for (const FString& Section : DiscoveredSections)
366   Вызывает AddSectionButton(Section, FText::FromString(GetSectionLabel(Section)))
369 Операция — SettingsCategory.AddCustomRow(FText::GetEmpty()) .WholeRowContent() [ SNew(SOverlay) + SOverlay::Slot()[ SNew(SPVScrollAnchor) ] + SOverlay::Slot()[ ButtonBar ] ]
384 Объявляет — TMap<FString, IDetailGroup*> MainGroups;
386 Объявляет — TSharedRef<IPropertyHandle> GrowerParamsHandle = DetailBuilder.GetProperty(GET_MEMBER_NAME_CHECKED(UPVGrowerSettings, GrowerParams));
389 Объявляет — bool bCollapseHeader = GrowerParamsHandle->IsValidHandle();
391 Объявляет — auto GetOrCreateMainGroup = [&](const FString& TopLevel) -> IDetailGroup& { if (IDetailGroup** Existing = MainGroups.Find(TopLevel)) return **Existing; const FString GroupFName = TopLevel .Replace(TEXT(" | "), TEXT("_")) .Replace(TEXT("|"), TEXT("_")) .Replace(TEXT(" "), TEXT("_")); IDetailGroup& NewGroup = SettingsCategory.AddGroup( FName(*GroupFName), FText::FromString(TopLevel), false, true); NewGroup.HeaderRow() .Visibility(MakeAttributeLambda([TopLevel, bCollapseHeader]() -> EVisibility { return (GetTopLevelCategory(ActiveSection) == TopLevel || !bCollapseHeader || ActiveSection == SectionAll) ? EVisibility::Visible : EVisibility::Collapsed; })) .NameContent() [ SNew(STextBlock) .Text(FText::FromString(TopLevel)) .Font(IDetailLayoutBuilder::GetDetailFontBold()) ]; MainGroups.Add(TopLevel, &NewGroup); return NewGroup; };
417 Перебор — for (const TSharedPtr<IPropertyHandle>& ChildHandle : RootChildren)
419   Если (!ChildHandle.IsValid())
421     Переходит к следующей итерации — continue;
424   Объявляет — const FProperty* Prop = ChildHandle->GetProperty();
425   Если (!Prop)
427     Переходит к следующей итерации — continue;
430   Объявляет — const FString Category = Prop->GetMetaData(TEXT("Category"));
431   Если (Category.IsEmpty())
433     Переходит к следующей итерации — continue;
436   Объявляет — const FString TopLevel = GetTopLevelCategory(Category);
439   Если (TopLevel == SectionBasic)
441     Вызывает SettingsCategory.AddProperty(ChildHandle.ToSharedRef()) .ShouldAutoExpand(true)
443     Переходит к следующей итерации — continue;
447   Если (TopLevel == SectionPreset)
449     Переходит к следующей итерации — continue;
452   Объявляет — auto VisAttr = MakeAttributeLambda([TopLevel]() -> EVisibility { return (TopLevel == ActiveSection || ActiveSection == SectionAll) ? EVisibility::Visible : EVisibility::Collapsed; });
460   Объявляет — bool bGroupByInnerCategory = Category.Contains(TEXT("|"));
461   Если (!bGroupByInnerCategory)
463     Объявляет — uint32 NumSubs = 0;
464     Вызывает ChildHandle->GetNumChildren(NumSubs)
465     Цикл — for (uint32 k = 0; k < NumSubs && !bGroupByInnerCategory; ++k)
467       Объявляет — TSharedPtr<IPropertyHandle> Sub = ChildHandle->GetChildHandle(k);
468       Объявляет — const FProperty* SubProp = Sub.IsValid() ? Sub->GetProperty() : nullptr;
469       Если (SubProp && !SubProp->GetMetaData(TEXT("Category")).IsEmpty())
470         Записывает в bGroupByInnerCategory значение true
473   Если (bGroupByInnerCategory)
478     Объявляет — const FString SubCategorySuffix = Category.Contains(TEXT("|")) ? GetSectionLabel(Category) : FString();
482     Объявляет — TArray<FString> CategoryOrder;
483     Объявляет — TMap<FString, TArray<TSharedPtr<IPropertyHandle>>> SubCategoryMap;
485     Объявляет — uint32 NumSubChildren = 0;
486     Вызывает ChildHandle->GetNumChildren(NumSubChildren)
487     Цикл — for (uint32 j = 0; j < NumSubChildren; ++j)
489       Объявляет — TSharedPtr<IPropertyHandle> SubChild = ChildHandle->GetChildHandle(j);
490       Если (!SubChild.IsValid())
490         Переходит к следующей итерации — continue;
492       Объявляет — const FProperty* SubProp = SubChild->GetProperty();
493       Объявляет — const FString InnerCat = SubProp ? SubProp->GetMetaData(TEXT("Category")) : FString();
495       Если (!SubCategoryMap.Contains(InnerCat))
497         Вызывает CategoryOrder.Add(InnerCat)
499       Вызывает SubCategoryMap.FindOrAdd(InnerCat).Add(SubChild)
503     Перебор — for (const FString& InnerCat : CategoryOrder)
507       Объявляет — const FString GroupName = SubCategorySuffix.IsEmpty() ? InnerCat : (InnerCat.IsEmpty() ? SubCategorySuffix : FString::Printf(TEXT("%s %s"), *InnerCat, *SubCategorySuffix));
512       Если (GroupName.IsEmpty())
512         Переходит к следующей итерации — continue;
516       Объявляет — const FString GroupFName = GroupName.Replace(TEXT(" | "), TEXT("_")).Replace(TEXT("|"), TEXT("_")).Replace(TEXT(" "), TEXT("_"));
517       Объявляет — IDetailGroup& MainGroup = GetOrCreateMainGroup(TopLevel);
518       Объявляет — IDetailGroup& Group = MainGroup.AddGroup( FName(*GroupFName), FText::FromString(GroupName), /*bStartExpanded=*/true);
524       Объявляет — const bool bInnerCategoryToggle = Prop && Prop->HasMetaData(TEXT("InnerCategoryToggle"));
525       Объявляет — TAttribute<EVisibility> GroupVisAttr = bInnerCategoryToggle ? MakeAttributeLambda([InnerCat]() -> EVisibility { return (InnerCat == ActiveSection || ActiveSection == SectionAll) ? EVisibility::Visible : EVisibility::Collapsed; }) : VisAttr;
536       Операция — Group.HeaderRow() .Visibility(GroupVisAttr) .NameContent() [ SNew(STextBlock) .Text(FText::FromString(GroupName)) .Font(IDetailLayoutBuilder::GetDetailFontBold()) ]
545       Перебор — for (TSharedPtr<IPropertyHandle>& PropHandle : SubCategoryMap[InnerCat])
550         Объявляет — const FProperty* SubHandleProp = PropHandle->GetProperty();
551         Объявляет — const bool bShowOnlyInner = SubHandleProp && SubHandleProp->HasMetaData(TEXT("ShowOnlyInnerProperties"));
553         Если (bShowOnlyInner)
555           Объявляет — uint32 NumInner = 0;
556           Вызывает PropHandle->GetNumChildren(NumInner)
557           Цикл — for (uint32 k = 0; k < NumInner; ++k)
559             Объявляет — TSharedPtr<IPropertyHandle> InnerHandle = PropHandle->GetChildHandle(k);
560             Если (InnerHandle.IsValid())
562               Вызывает Group.AddPropertyRow(InnerHandle.ToSharedRef()) .Visibility(GroupVisAttr)
567         Иначе
569           Вызывает Group.AddPropertyRow(PropHandle.ToSharedRef()) .Visibility(GroupVisAttr)
575   Иначе
577     Объявляет — IDetailGroup& MainGroup = GetOrCreateMainGroup(TopLevel);
578     Вызывает MainGroup.AddPropertyRow(ChildHandle.ToSharedRef()) .ShouldAutoExpand(true) .Visibility(VisAttr)
586 Если (bHasPreset)
588   Объявляет — auto PresetVis = MakeAttributeLambda([]() -> EVisibility { return (ActiveSection == SectionPreset || ActiveSection == SectionAll) ? EVisibility::Visible : EVisibility::Collapsed; });
594   Если (PresetHandle->IsValidHandle())
596     Вызывает SettingsCategory.AddProperty(PresetHandle) .ShouldAutoExpand(true) .Visibility(PresetVis)
```

<a id="sym-313329"></a>

## FPVGrowerSettingsCustomization::CustomizeDetails::__anon14efa0a90302

Plugins/Experimental/ProceduralVegetationEditor/Source/ProceduralVegetationEditor/Private/Customizations/PVGrowerSettingsCustomization.cpp, строка 330 · function

```
FPVGrowerSettingsCustomization::CustomizeDetails::__anon14efa0a90302(const FString& SectionName, const FText& Label)
```

Лямбда AST · строки 330–357

```
329 Захват лямбды — [WeakButtonBar, WeakUtils, ButtonBar]
331 Операция — ButtonBar->AddSlot() .Padding(2.f, 2.f) [ SNew(SCheckBox) .Style(FAppStyle::Get(), "DetailsView.SectionButton") .OnCheckStateChanged_Lambda([SectionName, WeakButtonBar, WeakUtils](ECheckBoxState) { ActiveSection = SectionName; if (TSharedPtr<SWidget> Widget = WeakButtonBar.Pin()) { SPVScrollAnchor::ScrollToTop(Widget); } }) .IsChecked_Lambda([SectionName]() { return ActiveSection == SectionName ? ECheckBoxState::Checked : ECheckBoxState::Unchecked; }) [ SNew(STextBlock) .TextStyle(FAppStyle::Get(), "SmallText") .Text(Label) ] ]
```

<a id="sym-313330"></a>

## FPVGrowerSettingsCustomization::CustomizeDetails::__anon14efa0a90302::__anon14efa0a90402

Plugins/Experimental/ProceduralVegetationEditor/Source/ProceduralVegetationEditor/Private/Customizations/PVGrowerSettingsCustomization.cpp, строка 337 · function

```
FPVGrowerSettingsCustomization::CustomizeDetails::__anon14efa0a90302::__anon14efa0a90402(ECheckBoxState)
```

Лямбда AST · строки 337–344

```
336 Захват лямбды — [SectionName, WeakButtonBar, WeakUtils]
338 Записывает в ActiveSection значение SectionName
340 Если (TSharedPtr<SWidget> Widget = WeakButtonBar.Pin())
342   Вызывает SPVScrollAnchor::ScrollToTop(Widget)
```

<a id="sym-313331"></a>

## FPVGrowerSettingsCustomization::CustomizeDetails::__anon14efa0a90302::__anon14efa0a90502

Plugins/Experimental/ProceduralVegetationEditor/Source/ProceduralVegetationEditor/Private/Customizations/PVGrowerSettingsCustomization.cpp, строка 346 · function

```
FPVGrowerSettingsCustomization::CustomizeDetails::__anon14efa0a90302::__anon14efa0a90502()
```

Лямбда AST · строки 346–350

```
345 Захват лямбды — [SectionName]
347 Возвращает ActiveSection == SectionName ? ECheckBoxState::Checked : ECheckBoxState::Unchecked
```

<a id="sym-313332"></a>

## FPVGrowerSettingsCustomization::CustomizeDetails::__anon14efa0a90602

Plugins/Experimental/ProceduralVegetationEditor/Source/ProceduralVegetationEditor/Private/Customizations/PVGrowerSettingsCustomization.cpp, строка 392 · function

```
IDetailGroup & FPVGrowerSettingsCustomization::CustomizeDetails::__anon14efa0a90602(const FString& TopLevel)
```

Лямбда AST · строки 392–415

```
391 Захват лямбды — [&]
393 Если (IDetailGroup** Existing = MainGroups.Find(TopLevel))
394   Возвращает **Existing
395 Объявляет — const FString GroupFName = TopLevel .Replace(TEXT(" | "), TEXT("_")) .Replace(TEXT("|"), TEXT("_")) .Replace(TEXT(" "), TEXT("_"));
399 Объявляет — IDetailGroup& NewGroup = SettingsCategory.AddGroup( FName(*GroupFName), FText::FromString(TopLevel), false, true);
401 Операция — NewGroup.HeaderRow() .Visibility(MakeAttributeLambda([TopLevel, bCollapseHeader]() -> EVisibility { return (GetTopLevelCategory(ActiveSection) == TopLevel || !bCollapseHeader || ActiveSection == SectionAll) ? EVisibility::Visible : EVisibility::Collapsed; })) .NameContent() [ SNew(STextBlock) .Text(FText::FromString(TopLevel)) .Font(IDetailLayoutBuilder::GetDetailFontBold()) ]
413 Вызывает MainGroups.Add(TopLevel, &NewGroup)
414 Возвращает NewGroup
```

<a id="sym-313333"></a>

## FPVGrowerSettingsCustomization::CustomizeDetails::__anon14efa0a90602::__anon14efa0a90702

Plugins/Experimental/ProceduralVegetationEditor/Source/ProceduralVegetationEditor/Private/Customizations/PVGrowerSettingsCustomization.cpp, строка 403 · function

```
EVisibility FPVGrowerSettingsCustomization::CustomizeDetails::__anon14efa0a90602::__anon14efa0a90702()
```

Лямбда AST · строки 403–406

```
402 Захват лямбды — [TopLevel, bCollapseHeader]
404 Возвращает (GetTopLevelCategory(ActiveSection) == TopLevel || !bCollapseHeader || ActiveSection == SectionAll) ? EVisibility::Visible : EVisibility::Collapsed
```

<a id="sym-313334"></a>

## FPVGrowerSettingsCustomization::CustomizeDetails::__anon14efa0a90802

Plugins/Experimental/ProceduralVegetationEditor/Source/ProceduralVegetationEditor/Private/Customizations/PVGrowerSettingsCustomization.cpp, строка 453 · function

```
EVisibility FPVGrowerSettingsCustomization::CustomizeDetails::__anon14efa0a90802()
```

Лямбда AST · строки 453–456

```
452 Захват лямбды — [TopLevel]
454 Возвращает (TopLevel == ActiveSection || ActiveSection == SectionAll) ? EVisibility::Visible : EVisibility::Collapsed
```

<a id="sym-313335"></a>

## FPVGrowerSettingsCustomization::CustomizeDetails::__anon14efa0a90902

Plugins/Experimental/ProceduralVegetationEditor/Source/ProceduralVegetationEditor/Private/Customizations/PVGrowerSettingsCustomization.cpp, строка 527 · function

```
EVisibility FPVGrowerSettingsCustomization::CustomizeDetails::__anon14efa0a90902()
```

Лямбда AST · строки 527–530

```
526 Захват лямбды — [InnerCat]
528 Возвращает (InnerCat == ActiveSection || ActiveSection == SectionAll) ? EVisibility::Visible : EVisibility::Collapsed
```

<a id="sym-313336"></a>

## FPVGrowerSettingsCustomization::CustomizeDetails::__anon14efa0a90a02

Plugins/Experimental/ProceduralVegetationEditor/Source/ProceduralVegetationEditor/Private/Customizations/PVGrowerSettingsCustomization.cpp, строка 589 · function

```
EVisibility FPVGrowerSettingsCustomization::CustomizeDetails::__anon14efa0a90a02()
```

Лямбда AST · строки 589–592

```
588 Захват лямбды — []
590 Возвращает (ActiveSection == SectionPreset || ActiveSection == SectionAll) ? EVisibility::Visible : EVisibility::Collapsed
```

<a id="sym-313337"></a>

## FPVGrowerSettingsCustomization::MakeInstance

Plugins/Experimental/ProceduralVegetationEditor/Source/ProceduralVegetationEditor/Private/Customizations/PVGrowerSettingsCustomization.h, строка 12 · prototype

```
TSharedRef<IDetailCustomization> FPVGrowerSettingsCustomization::MakeInstance()
```

[Разбор связанной реализации](symbols-0314.md#sym-313327)

<a id="sym-313338"></a>

## FPVGrowerSettingsCustomization::CustomizeDetails

Plugins/Experimental/ProceduralVegetationEditor/Source/ProceduralVegetationEditor/Private/Customizations/PVGrowerSettingsCustomization.h, строка 13 · prototype

```
void FPVGrowerSettingsCustomization::CustomizeDetails(IDetailLayoutBuilder & DetailBuilder)
```

[Разбор связанной реализации](symbols-0314.md#sym-313328)

<a id="sym-313339"></a>

## PVImportStaticMeshParamsCustomization::ResolveParams

Plugins/Experimental/ProceduralVegetationEditor/Source/ProceduralVegetationEditor/Private/Customizations/PVImportStaticMeshParamsCustomization.cpp, строка 25 · function

```
TArray<FPVImportStaticMeshParams * > PVImportStaticMeshParamsCustomization::ResolveParams(TSharedRef<IPropertyHandle> Handle)
```

AST · строки 25–37

```
27 Объявляет — TArray<void*> RawData;
28 Вызывает Handle->AccessRawData(RawData)
30 Объявляет — TArray<FPVImportStaticMeshParams*> Result;
31 Вызывает Result.Reserve(RawData.Num())
32 Цикл — for (int32 i = 0; i < RawData.Num(); ++i)
34   Вызывает Result.Add(static_cast<FPVImportStaticMeshParams*>(RawData[i]))
36 Возвращает Result
```

<a id="sym-313340"></a>

## PVImportStaticMeshParamsCustomization::ResolveObjectsAndParams

Plugins/Experimental/ProceduralVegetationEditor/Source/ProceduralVegetationEditor/Private/Customizations/PVImportStaticMeshParamsCustomization.cpp, строка 39 · function

```
TArray<TPair<UObject *,FPVImportStaticMeshParams * >> PVImportStaticMeshParamsCustomization::ResolveObjectsAndParams(TSharedRef<IPropertyHandle> Handle)
```

AST · строки 39–58

```
41 Объявляет — TArray<void*> RawData;
42 Объявляет — TArray<UObject*> Outers;
43 Вызывает Handle->AccessRawData(RawData)
44 Вызывает Handle->GetOuterObjects(Outers)
46 Если (RawData.Num() != Outers.Num())
48   Возвращает {}
51 Объявляет — TArray<TPair<UObject*, FPVImportStaticMeshParams*>> Result;
52 Вызывает Result.Reserve(RawData.Num())
53 Цикл — for (int32 i = 0; i < RawData.Num(); ++i)
55   Вызывает Result.Add({ Outers[i], static_cast<FPVImportStaticMeshParams*>(RawData[i]) })
57 Возвращает Result
```

<a id="sym-313341"></a>

## PVImportStaticMeshParamsCustomization::AllShareSameMesh

Plugins/Experimental/ProceduralVegetationEditor/Source/ProceduralVegetationEditor/Private/Customizations/PVImportStaticMeshParamsCustomization.cpp, строка 61 · function

```
bool PVImportStaticMeshParamsCustomization::AllShareSameMesh(const TArray<FPVImportStaticMeshParams * > & AllParams)
```

AST · строки 61–83

```
63 Если (AllParams.IsEmpty())
65   Возвращает false
68 Объявляет — const UStaticMesh* FirstMesh = AllParams[0] ? AllParams[0]->StaticMeshAsset : nullptr;
69 Если (!FirstMesh)
71   Возвращает false
74 Перебор — for (const FPVImportStaticMeshParams* Params : AllParams)
76   Если (!Params || Params->StaticMeshAsset != FirstMesh)
78     Возвращает false
82 Возвращает true
```

<a id="sym-313342"></a>

## PVImportStaticMeshParamsCustomization::GetButtonSummaryText

Plugins/Experimental/ProceduralVegetationEditor/Source/ProceduralVegetationEditor/Private/Customizations/PVImportStaticMeshParamsCustomization.cpp, строка 85 · function

```
FText PVImportStaticMeshParamsCustomization::GetButtonSummaryText(const TArray<FPVImportStaticMeshParams * > & AllParams)
```

AST · строки 85–119

```
87 Если (AllParams.IsEmpty() || !AllParams[0] || !AllParams[0]->StaticMeshAsset)
89   Возвращает LOCTEXT("NoMeshAssigned", "No mesh assigned")
93 Объявляет — const TArray<FName>& First = AllParams[0]->MaterialsToKeep;
94 Цикл — for (int32 i = 1; i < AllParams.Num(); ++i)
96   Если (!AllParams[i] || AllParams[i]->MaterialsToKeep != First)
98     Возвращает LOCTEXT("MultipleValues", "Multiple Values")
102 Объявляет — const int32 TotalSlots = AllParams[0]->StaticMeshAsset->GetStaticMaterials().Num();
103 Объявляет — const int32 SelectedCount = First.Num();
105 Если (SelectedCount == 0)
107   Возвращает LOCTEXT("NoneSelected", "None selected")
110 Если (SelectedCount == 1)
112   Возвращает FText::FromName(First[0])
115 Возвращает FText::Format( LOCTEXT("SelectedCount", "{0} / {1} selected"), FText::AsNumber(SelectedCount), FText::AsNumber(TotalSlots))
```

<a id="sym-313343"></a>

## PVImportStaticMeshParamsCustomization::IsSlotChecked

Plugins/Experimental/ProceduralVegetationEditor/Source/ProceduralVegetationEditor/Private/Customizations/PVImportStaticMeshParamsCustomization.cpp, строка 121 · function

```
ECheckBoxState PVImportStaticMeshParamsCustomization::IsSlotChecked(const TArray<FPVImportStaticMeshParams * > & AllParams,FName SlotName)
```

AST · строки 121–141

```
123 Объявляет — int32 CheckedCount = 0;
124 Перебор — for (const FPVImportStaticMeshParams* Params : AllParams)
126   Если (Params && Params->MaterialsToKeep.Contains(SlotName))
128     Операция — ++CheckedCount
132 Если (CheckedCount == 0)
134   Возвращает ECheckBoxState::Unchecked
136 Если (CheckedCount == AllParams.Num())
138   Возвращает ECheckBoxState::Checked
140 Возвращает ECheckBoxState::Undetermined
```

<a id="sym-313344"></a>

## PVImportStaticMeshParamsCustomization::OnSlotCheckStateChanged

Plugins/Experimental/ProceduralVegetationEditor/Source/ProceduralVegetationEditor/Private/Customizations/PVImportStaticMeshParamsCustomization.cpp, строка 143 · function

```
void PVImportStaticMeshParamsCustomization::OnSlotCheckStateChanged(ECheckBoxState State,FName SlotName,TSharedRef<IPropertyHandle> StructHandle,TSharedRef<IPropertyHandle> PropertyHandle)
```

AST · строки 143–174

```
145 Объявляет — TArray<TPair<UObject*, FPVImportStaticMeshParams*>> AllParams = ResolveObjectsAndParams(StructHandle);
146 Если (AllParams.IsEmpty())
148   Завершает вызов без значения
151 Объявляет — FScopedTransaction Transaction(LOCTEXT("ToggleMaterialSlot", "Toggle Material Slot"));
153 Перебор — for (auto& [OuterObject, Params] : AllParams)
155   Если (!OuterObject || !Params)
157     Переходит к следующей итерации — continue;
160   Вызывает OuterObject->Modify()
162   Если (State == ECheckBoxState::Checked)
164     Вызывает Params->MaterialsToKeep.AddUnique(SlotName)
166   Иначе
168     Вызывает Params->MaterialsToKeep.Remove(SlotName)
171   Объявляет — FPropertyChangedEvent PropertyChangedEvent(PropertyHandle->GetProperty(), EPropertyChangeType::ValueSet);
172   Вызывает OuterObject->PostEditChangeProperty(PropertyChangedEvent)
```

<a id="sym-313345"></a>

## PVImportStaticMeshParamsCustomization::BuildDropdownMenuContent

Plugins/Experimental/ProceduralVegetationEditor/Source/ProceduralVegetationEditor/Private/Customizations/PVImportStaticMeshParamsCustomization.cpp, строка 176 · function

```
TSharedRef<SWidget> PVImportStaticMeshParamsCustomization::BuildDropdownMenuContent(TSharedRef<IPropertyHandle> StructHandle,TSharedRef<IPropertyHandle> PropertyHandle)
```

AST · строки 176–205

```
178 Объявляет — TSharedRef<SVerticalBox> Box = SNew(SVerticalBox);
180 Объявляет — const TArray<FPVImportStaticMeshParams*> AllParams = ResolveParams(StructHandle);
182 Если (AllParams.IsEmpty() || !AllParams[0] || !AllParams[0]->StaticMeshAsset)
184   Возвращает Box
187 Перебор — for (const FStaticMaterial& Mat : AllParams[0]->StaticMeshAsset->GetStaticMaterials())
189   Объявляет — const FName SlotName = Mat.MaterialSlotName;
191   Операция — Box->AddSlot() .AutoHeight() .Padding(2.0f, 1.0f) [ SNew(SCheckBox) .IsChecked_Lambda([StructHandle, SlotName]() { return IsSlotChecked(ResolveParams(StructHandle), SlotName); }) .OnCheckStateChanged_Static(&OnSlotCheckStateChanged, SlotName, StructHandle, PropertyHandle) [ SNew(STextBlock).Text(FText::FromName(SlotName)) ] ]
204 Возвращает Box
```

<a id="sym-313346"></a>

## PVImportStaticMeshParamsCustomization::BuildDropdownMenuContent::__anonaf08df360102

Plugins/Experimental/ProceduralVegetationEditor/Source/ProceduralVegetationEditor/Private/Customizations/PVImportStaticMeshParamsCustomization.cpp, строка 196 · function

```
PVImportStaticMeshParamsCustomization::BuildDropdownMenuContent::__anonaf08df360102()
```

Лямбда AST · строки 196–196

```
196 Захват лямбды — [StructHandle, SlotName]
196 Возвращает IsSlotChecked(ResolveParams(StructHandle), SlotName)
```

<a id="sym-313347"></a>

## PVImportStaticMeshParamsCustomization::BuildMaterialsDropdown

Plugins/Experimental/ProceduralVegetationEditor/Source/ProceduralVegetationEditor/Private/Customizations/PVImportStaticMeshParamsCustomization.cpp, строка 207 · function

```
TSharedRef<SWidget> PVImportStaticMeshParamsCustomization::BuildMaterialsDropdown(TSharedRef<IPropertyHandle> StructHandle,TSharedRef<IPropertyHandle> PropertyHandle)
```

AST · строки 207–216

```
209 Возвращает SNew(SComboButton) .IsEnabled_Lambda([StructHandle]() { return AllShareSameMesh(ResolveParams(StructHandle)); }) .ButtonContent() [ SNew(STextBlock).Text_Lambda([StructHandle]() { return GetButtonSummaryText(ResolveParams(StructHandle)); }) ] .OnGetMenuContent_Static(&BuildDropdownMenuContent, StructHandle, PropertyHandle)
```

<a id="sym-313348"></a>

## PVImportStaticMeshParamsCustomization::BuildMaterialsDropdown::__anonaf08df360202

Plugins/Experimental/ProceduralVegetationEditor/Source/ProceduralVegetationEditor/Private/Customizations/PVImportStaticMeshParamsCustomization.cpp, строка 210 · function

```
PVImportStaticMeshParamsCustomization::BuildMaterialsDropdown::__anonaf08df360202()
```

Лямбда AST · строки 210–210

```
210 Захват лямбды — [StructHandle]
210 Возвращает AllShareSameMesh(ResolveParams(StructHandle))
```

<a id="sym-313349"></a>

## PVImportStaticMeshParamsCustomization::BuildMaterialsDropdown::__anonaf08df360302

Plugins/Experimental/ProceduralVegetationEditor/Source/ProceduralVegetationEditor/Private/Customizations/PVImportStaticMeshParamsCustomization.cpp, строка 213 · function

```
PVImportStaticMeshParamsCustomization::BuildMaterialsDropdown::__anonaf08df360302()
```

Лямбда AST · строки 213–213

```
213 Захват лямбды — [StructHandle]
213 Возвращает GetButtonSummaryText(ResolveParams(StructHandle))
```

<a id="sym-313350"></a>

## PVImportStaticMeshParamsCustomization::OnStaticMeshAssetChanged

Plugins/Experimental/ProceduralVegetationEditor/Source/ProceduralVegetationEditor/Private/Customizations/PVImportStaticMeshParamsCustomization.cpp, строка 218 · function

```
void PVImportStaticMeshParamsCustomization::OnStaticMeshAssetChanged(TSharedRef<IPropertyHandle> StructHandle,TSharedPtr<IPropertyHandle> StaticMeshHandle)
```

AST · строки 218–258

```
220 Объявляет — const TArray<TPair<UObject*, FPVImportStaticMeshParams*>> AllParams = ResolveObjectsAndParams(StructHandle);
221 Если (AllParams.IsEmpty())
223   Завершает вызов без значения
226 Объявляет — FScopedTransaction Transaction(LOCTEXT("StaticMeshChanged", "Change Static Mesh Asset"));
228 Перебор — for (auto& [OuterObject, Params] : AllParams)
230   Если (!OuterObject || !Params)
232     Переходит к следующей итерации — continue;
235   Вызывает OuterObject->Modify()
237   Если (!Params->StaticMeshAsset)
239     Вызывает Params->MaterialsToKeep.Empty()
241   Иначе
243     Объявляет — TSet<FName> ValidSlots;
244     Перебор — for (const FStaticMaterial& Mat : Params->StaticMeshAsset->GetStaticMaterials())
246       Вызывает ValidSlots.Add(Mat.MaterialSlotName)
249     Вызывает Params->MaterialsToKeep.RemoveAll([&ValidSlots](const FName& Name) { return !ValidSlots.Contains(Name); })
255   Объявляет — FPropertyChangedEvent PropertyChangedEvent(StaticMeshHandle->GetProperty(), EPropertyChangeType::ValueSet);
256   Вызывает OuterObject->PostEditChangeProperty(PropertyChangedEvent)
```

<a id="sym-313351"></a>

## PVImportStaticMeshParamsCustomization::OnStaticMeshAssetChanged::__anonaf08df360402

Plugins/Experimental/ProceduralVegetationEditor/Source/ProceduralVegetationEditor/Private/Customizations/PVImportStaticMeshParamsCustomization.cpp, строка 250 · function

```
PVImportStaticMeshParamsCustomization::OnStaticMeshAssetChanged::__anonaf08df360402(const FName& Name)
```

Лямбда AST · строки 250–252

```
249 Захват лямбды — [&ValidSlots]
251 Возвращает !ValidSlots.Contains(Name)
```

<a id="sym-313352"></a>

## FPVImportStaticMeshParamsCustomization::MakeInstance

Plugins/Experimental/ProceduralVegetationEditor/Source/ProceduralVegetationEditor/Private/Customizations/PVImportStaticMeshParamsCustomization.cpp, строка 261 · function

```
TSharedRef<IPropertyTypeCustomization> FPVImportStaticMeshParamsCustomization::MakeInstance()
```

AST · строки 261–264

```
263 Возвращает MakeShareable(new FPVImportStaticMeshParamsCustomization())
```

<a id="sym-313353"></a>

## FPVImportStaticMeshParamsCustomization::CustomizeHeader

Plugins/Experimental/ProceduralVegetationEditor/Source/ProceduralVegetationEditor/Private/Customizations/PVImportStaticMeshParamsCustomization.cpp, строка 266 · function

```
void FPVImportStaticMeshParamsCustomization::CustomizeHeader(TSharedRef<IPropertyHandle> InPropertyHandle,FDetailWidgetRow & HeaderRow,IPropertyTypeCustomizationUtils & InCustomizationUtils)
```

AST · строки 266–270

```
270 Пустое тело функции.
```

<a id="sym-313354"></a>

## FPVImportStaticMeshParamsCustomization::CustomizeChildren

Plugins/Experimental/ProceduralVegetationEditor/Source/ProceduralVegetationEditor/Private/Customizations/PVImportStaticMeshParamsCustomization.cpp, строка 272 · function

```
void FPVImportStaticMeshParamsCustomization::CustomizeChildren(TSharedRef<IPropertyHandle> InPropertyHandle,IDetailChildrenBuilder & ChildBuilder,IPropertyTypeCustomizationUtils & InCustomizationUtils)
```

AST · строки 272–310

```
277 Объявляет — using namespace PVImportStaticMeshParamsCustomization;
279 Объявляет — uint32 NumChildren;
280 Вызывает InPropertyHandle->GetNumChildren(NumChildren)
282 Цикл — for (uint32 ChildIndex = 0; ChildIndex < NumChildren; ++ChildIndex)
284   Объявляет — TSharedPtr<IPropertyHandle> ChildHandle = InPropertyHandle->GetChildHandle(ChildIndex);
285   Объявляет — const FName PropertyName = ChildHandle->GetProperty()->GetFName();
287   Если (PropertyName == GET_MEMBER_NAME_CHECKED(FPVImportStaticMeshParams, StaticMeshAsset))
289     Вызывает ChildBuilder.AddProperty(ChildHandle.ToSharedRef())
290     Вызывает ChildHandle->SetOnPropertyValueChanged(FSimpleDelegate::CreateStatic(&OnStaticMeshAssetChanged, InPropertyHandle, ChildHandle))
292   Иначе
292     Если (PropertyName == GET_MEMBER_NAME_CHECKED(FPVImportStaticMeshParams, MaterialsToKeep))
294       Операция — ChildBuilder.AddProperty(ChildHandle.ToSharedRef()).CustomWidget() .NameContent() [ ChildHandle->CreatePropertyNameWidget() ] .ValueContent() .HAlign(HAlign_Fill) [ BuildMaterialsDropdown(InPropertyHandle, ChildHandle.ToSharedRef()) ]
305     Иначе
307       Вызывает ChildBuilder.AddProperty(ChildHandle.ToSharedRef())
```

<a id="sym-313355"></a>

## FPVImportStaticMeshParamsCustomization::MakeInstance

Plugins/Experimental/ProceduralVegetationEditor/Source/ProceduralVegetationEditor/Private/Customizations/PVImportStaticMeshParamsCustomization.h, строка 12 · prototype

```
TSharedRef<IPropertyTypeCustomization> FPVImportStaticMeshParamsCustomization::MakeInstance()
```

[Разбор связанной реализации](symbols-0314.md#sym-313352)

<a id="sym-313356"></a>

## FPVImportStaticMeshParamsCustomization::CustomizeHeader

Plugins/Experimental/ProceduralVegetationEditor/Source/ProceduralVegetationEditor/Private/Customizations/PVImportStaticMeshParamsCustomization.h, строка 14 · prototype

```
void FPVImportStaticMeshParamsCustomization::CustomizeHeader(TSharedRef<IPropertyHandle> InPropertyHandle,FDetailWidgetRow & HeaderRow,IPropertyTypeCustomizationUtils & InCustomizationUtils)
```

[Разбор связанной реализации](symbols-0314.md#sym-313353)

<a id="sym-313357"></a>

## FPVImportStaticMeshParamsCustomization::CustomizeChildren

Plugins/Experimental/ProceduralVegetationEditor/Source/ProceduralVegetationEditor/Private/Customizations/PVImportStaticMeshParamsCustomization.h, строка 20 · prototype

```
void FPVImportStaticMeshParamsCustomization::CustomizeChildren(TSharedRef<IPropertyHandle> InPropertyHandle,IDetailChildrenBuilder & ChildBuilder,IPropertyTypeCustomizationUtils & InCustomizationUtils)
```

[Разбор связанной реализации](symbols-0314.md#sym-313354)

<a id="sym-313358"></a>

## FPVLoopDebugStepperCustomization::MakeInstance

Plugins/Experimental/ProceduralVegetationEditor/Source/ProceduralVegetationEditor/Private/Customizations/PVLoopDebugStepperCustomization.cpp, строка 12 · function

```
TSharedRef<IPropertyTypeCustomization> FPVLoopDebugStepperCustomization::MakeInstance()
```

Возвращает результат MakeShareable с аргументами new FPVLoopDebugStepperCustomization. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 12–15

```
14 Возвращает MakeShareable(new FPVLoopDebugStepperCustomization)
```

<a id="sym-313359"></a>

## FPVLoopDebugStepperCustomization::CustomizeHeader

Plugins/Experimental/ProceduralVegetationEditor/Source/ProceduralVegetationEditor/Private/Customizations/PVLoopDebugStepperCustomization.cpp, строка 17 · function

```
void FPVLoopDebugStepperCustomization::CustomizeHeader(TSharedRef<IPropertyHandle> InPropertyHandle,FDetailWidgetRow & HeaderRow,IPropertyTypeCustomizationUtils & InCustomizationUtils)
```

AST · строки 17–183

```
20 Записывает в PropertyHandle значение InPropertyHandle
22 Объявляет — TArray<UObject*> OuterObjects;
23 Вызывает InPropertyHandle->GetOuterObjects(OuterObjects)
24 Объявляет — TArray<void*> StructPtrs;
25 Вызывает InPropertyHandle->AccessRawData(StructPtrs)
27 Если (StructPtrs.Num() == 1)
29   Записывает в LoopDebugStepper значение static_cast<FLoopDebugStepper*>(StructPtrs[0])
30   Записывает в ParentObject значение OuterObjects[0]
32   Вызывает check(LoopDebugStepper)
33   Вызывает check(ParentObject)
35   Операция — HeaderRow .Visibility(TAttribute<EVisibility>::CreateLambda([]() { return PV::Utilities::DebugModeEnabled() ? EVisibility::Visible : EVisibility::Collapsed; })) .NameContent() [ InPropertyHandle->CreatePropertyNameWidget() ] .ValueContent() .HAlign(HAlign_Fill) [ SNew(SHorizontalBox) + SHorizontalBox::Slot() .HAlign(HAlign_Left) [ SNew(SNumericEntryBox<uint32>) .MinDesiredValueWidth(107) .AllowSpin(true) .AllowWheel(true) .Delta(1) .CtrlMultiplier(5) .MinValue(0) .MinSliderValue(0) .MaxValue(NullOpt) .MaxSliderValue(NullOpt) .Value_Lambda([this]() { return LoopDebugStepper->MaxSteps; }) .OnValueChanged_Lambda([this](const float NewValue) { LoopDebugStepper->MaxSteps = NewValue; }) .OnValueCommitted_Lambda([this](uint32 NewValue, ETextCommit::Type CommitType) { LoopDebugStepper->MaxSteps = NewValue; FPropertyChangedEvent PropertyChangedEvent = FPropertyChangedEvent(PropertyHandle->GetProperty(), EPropertyChangeType::ValueSet); ParentObject->PostEditChangeProperty(PropertyChangedEvent); }) ] + SHorizontalBox::Slot() .HAlign(HAlign_Left) [ SNew(SHorizontalBox) + SHorizontalBox::Slot() [ SNew(SButton) .ButtonStyle(FAppStyle::Get(), "SimpleButton") .ContentPadding(0.0f) .OnClicked_Lambda([this]() { LoopDebugStepper->DecrementStep(); FPropertyChangedEvent PropertyChangedEvent = FPropertyChangedEvent(PropertyHandle->GetProperty(), EPropertyChangeType::ValueSet); ParentObject->PostEditChangeProperty(PropertyChangedEvent); return FReply::Handled(); } ) [ SNew(SImage) .Image_Lambda([this]() { return FAppStyle::Get().GetBrush("Icons.ChevronLeft"); }) ] ] + SHorizontalBox::Slot() [ SNew(SButton) .ButtonStyle(FAppStyle::Get(), "SimpleButton") .ContentPadding(0.0f) .OnClicked_Lambda([this]() { LoopDebugStepper->IncrementStep(); FPropertyChangedEvent PropertyChangedEvent = FPropertyChangedEvent(PropertyHandle->GetProperty(), EPropertyChangeType::ValueSet); ParentObject->PostEditChangeProperty(PropertyChangedEvent); return FReply::Handled(); } ) [ SNew(SImage) .Image_Lambda([this]() { return FAppStyle::Get().GetBrush("Icons.ChevronRight"); }) ] ] + SHorizontalBox::Slot() [ SNew(SButton) .ButtonStyle(FAppStyle::Get(), "SimpleButton") .ContentPadding(2.0f) .OnClicked_Lambda([this]() { LoopDebugStepper->bDebug = !LoopDebugStepper->bDebug; FPropertyChangedEvent PropertyChangedEvent = FPropertyChangedEvent(PropertyHandle->GetProperty(), EPropertyChangeType::ValueSet); ParentObject->PostEditChangeProperty(PropertyChangedEvent); return FReply::Handled(); } ) [ SNew(SImage) .Image_Lambda([this]() { return LoopDebugStepper->bDebug ? FAppStyle::Get().GetBrush("GenericStop") : FAppStyle::Get().GetBrush("GenericPlay"); }) ] ] + SHorizontalBox::Slot() [ SNew(SCheckBox) .ToolTipText(FText::FromString("Auto-Focus debug stats")) .Style(FAppStyle::Get(), "ToggleButtonCheckbox") .OnCheckStateChanged_Lambda([this](const ECheckBoxState State) { LoopDebugStepper->bDebugFocus = State == ECheckBoxState::Checked; if (LoopDebugStepper->bDebugFocus) { FPropertyChangedEvent PropertyChangedEvent = FPropertyChangedEvent(PropertyHandle->GetProperty(), EPropertyChangeType::ValueSet); ParentObject->PostEditChangeProperty(PropertyChangedEvent); } } ) .IsChecked_Lambda([this]() { return LoopDebugStepper->bDebugFocus ? ECheckBoxState::Checked : ECheckBoxState::Unchecked; }) .Padding(4.0f) [ SNew(SImage) .Image(FAppStyle::Get().GetBrush("Symbols.SearchGlass")) .ColorAndOpacity(FSlateColor::UseForeground()) ] ] ] ]
```

<a id="sym-313360"></a>

## FPVLoopDebugStepperCustomization::CustomizeHeader::__anon908cd1060102

Plugins/Experimental/ProceduralVegetationEditor/Source/ProceduralVegetationEditor/Private/Customizations/PVLoopDebugStepperCustomization.cpp, строка 37 · function

```
FPVLoopDebugStepperCustomization::CustomizeHeader::__anon908cd1060102()
```

Лямбда AST · строки 37–41

```
36 Захват лямбды — []
38 Возвращает PV::Utilities::DebugModeEnabled() ? EVisibility::Visible : EVisibility::Collapsed
```

<a id="sym-313361"></a>

## FPVLoopDebugStepperCustomization::CustomizeHeader::__anon908cd1060202

Plugins/Experimental/ProceduralVegetationEditor/Source/ProceduralVegetationEditor/Private/Customizations/PVLoopDebugStepperCustomization.cpp, строка 64 · function

```
FPVLoopDebugStepperCustomization::CustomizeHeader::__anon908cd1060202()
```

Лямбда AST · строки 64–66

```
63 Захват лямбды — [this]
65 Возвращает LoopDebugStepper->MaxSteps
```

<a id="sym-313362"></a>

## FPVLoopDebugStepperCustomization::CustomizeHeader::__anon908cd1060302

Plugins/Experimental/ProceduralVegetationEditor/Source/ProceduralVegetationEditor/Private/Customizations/PVLoopDebugStepperCustomization.cpp, строка 68 · function

```
FPVLoopDebugStepperCustomization::CustomizeHeader::__anon908cd1060302(const float NewValue)
```

Лямбда AST · строки 68–70

```
67 Захват лямбды — [this]
69 Записывает в LoopDebugStepper->MaxSteps значение NewValue
```

<a id="sym-313363"></a>

## FPVLoopDebugStepperCustomization::CustomizeHeader::__anon908cd1060402

Plugins/Experimental/ProceduralVegetationEditor/Source/ProceduralVegetationEditor/Private/Customizations/PVLoopDebugStepperCustomization.cpp, строка 72 · function

```
FPVLoopDebugStepperCustomization::CustomizeHeader::__anon908cd1060402(uint32 NewValue, ETextCommit::Type CommitType)
```

Лямбда AST · строки 72–77

```
71 Захват лямбды — [this]
73 Записывает в LoopDebugStepper->MaxSteps значение NewValue
74 Объявляет — FPropertyChangedEvent PropertyChangedEvent = FPropertyChangedEvent(PropertyHandle->GetProperty(), EPropertyChangeType::ValueSet);
76 Вызывает ParentObject->PostEditChangeProperty(PropertyChangedEvent)
```

<a id="sym-313364"></a>

## FPVLoopDebugStepperCustomization::CustomizeHeader::__anon908cd1060502

Plugins/Experimental/ProceduralVegetationEditor/Source/ProceduralVegetationEditor/Private/Customizations/PVLoopDebugStepperCustomization.cpp, строка 89 · function

```
FPVLoopDebugStepperCustomization::CustomizeHeader::__anon908cd1060502()
```

Лямбда AST · строки 89–95

```
88 Захват лямбды — [this]
90 Вызывает LoopDebugStepper->DecrementStep()
91 Объявляет — FPropertyChangedEvent PropertyChangedEvent = FPropertyChangedEvent(PropertyHandle->GetProperty(), EPropertyChangeType::ValueSet);
93 Вызывает ParentObject->PostEditChangeProperty(PropertyChangedEvent)
94 Возвращает FReply::Handled()
```

<a id="sym-313365"></a>

## FPVLoopDebugStepperCustomization::CustomizeHeader::__anon908cd1060602

Plugins/Experimental/ProceduralVegetationEditor/Source/ProceduralVegetationEditor/Private/Customizations/PVLoopDebugStepperCustomization.cpp, строка 100 · function

```
FPVLoopDebugStepperCustomization::CustomizeHeader::__anon908cd1060602()
```

Лямбда AST · строки 100–102

```
99 Захват лямбды — [this]
101 Возвращает FAppStyle::Get().GetBrush("Icons.ChevronLeft")
```

<a id="sym-313366"></a>

## FPVLoopDebugStepperCustomization::CustomizeHeader::__anon908cd1060702

Plugins/Experimental/ProceduralVegetationEditor/Source/ProceduralVegetationEditor/Private/Customizations/PVLoopDebugStepperCustomization.cpp, строка 111 · function

```
FPVLoopDebugStepperCustomization::CustomizeHeader::__anon908cd1060702()
```

Лямбда AST · строки 111–117

```
110 Захват лямбды — [this]
112 Вызывает LoopDebugStepper->IncrementStep()
113 Объявляет — FPropertyChangedEvent PropertyChangedEvent = FPropertyChangedEvent(PropertyHandle->GetProperty(), EPropertyChangeType::ValueSet);
115 Вызывает ParentObject->PostEditChangeProperty(PropertyChangedEvent)
116 Возвращает FReply::Handled()
```

<a id="sym-313367"></a>

## FPVLoopDebugStepperCustomization::CustomizeHeader::__anon908cd1060802

Plugins/Experimental/ProceduralVegetationEditor/Source/ProceduralVegetationEditor/Private/Customizations/PVLoopDebugStepperCustomization.cpp, строка 122 · function

```
FPVLoopDebugStepperCustomization::CustomizeHeader::__anon908cd1060802()
```

Лямбда AST · строки 122–124

```
121 Захват лямбды — [this]
123 Возвращает FAppStyle::Get().GetBrush("Icons.ChevronRight")
```

<a id="sym-313368"></a>

## FPVLoopDebugStepperCustomization::CustomizeHeader::__anon908cd1060902

Plugins/Experimental/ProceduralVegetationEditor/Source/ProceduralVegetationEditor/Private/Customizations/PVLoopDebugStepperCustomization.cpp, строка 133 · function

```
FPVLoopDebugStepperCustomization::CustomizeHeader::__anon908cd1060902()
```

Лямбда AST · строки 133–139

```
132 Захват лямбды — [this]
134 Записывает в LoopDebugStepper->bDebug значение !LoopDebugStepper->bDebug
135 Объявляет — FPropertyChangedEvent PropertyChangedEvent = FPropertyChangedEvent(PropertyHandle->GetProperty(), EPropertyChangeType::ValueSet);
137 Вызывает ParentObject->PostEditChangeProperty(PropertyChangedEvent)
138 Возвращает FReply::Handled()
```

<a id="sym-313369"></a>

## FPVLoopDebugStepperCustomization::CustomizeHeader::__anon908cd1060a02

Plugins/Experimental/ProceduralVegetationEditor/Source/ProceduralVegetationEditor/Private/Customizations/PVLoopDebugStepperCustomization.cpp, строка 144 · function

```
FPVLoopDebugStepperCustomization::CustomizeHeader::__anon908cd1060a02()
```

Лямбда AST · строки 144–148

```
143 Захват лямбды — [this]
145 Возвращает LoopDebugStepper->bDebug ? FAppStyle::Get().GetBrush("GenericStop") : FAppStyle::Get().GetBrush("GenericPlay")
```

<a id="sym-313370"></a>

## FPVLoopDebugStepperCustomization::CustomizeHeader::__anon908cd1060b02

Plugins/Experimental/ProceduralVegetationEditor/Source/ProceduralVegetationEditor/Private/Customizations/PVLoopDebugStepperCustomization.cpp, строка 157 · function

```
FPVLoopDebugStepperCustomization::CustomizeHeader::__anon908cd1060b02(const ECheckBoxState State)
```

Лямбда AST · строки 157–165

```
156 Захват лямбды — [this]
158 Записывает в LoopDebugStepper->bDebugFocus значение State == ECheckBoxState::Checked
159 Если (LoopDebugStepper->bDebugFocus)
161   Объявляет — FPropertyChangedEvent PropertyChangedEvent = FPropertyChangedEvent(PropertyHandle->GetProperty(), EPropertyChangeType::ValueSet);
163   Вызывает ParentObject->PostEditChangeProperty(PropertyChangedEvent)
```

<a id="sym-313371"></a>

## FPVLoopDebugStepperCustomization::CustomizeHeader::__anon908cd1060c02

Plugins/Experimental/ProceduralVegetationEditor/Source/ProceduralVegetationEditor/Private/Customizations/PVLoopDebugStepperCustomization.cpp, строка 168 · function

```
FPVLoopDebugStepperCustomization::CustomizeHeader::__anon908cd1060c02()
```

Лямбда AST · строки 168–172

```
167 Захват лямбды — [this]
169 Возвращает LoopDebugStepper->bDebugFocus ? ECheckBoxState::Checked : ECheckBoxState::Unchecked
```

<a id="sym-313372"></a>

## FPVLoopDebugStepperCustomization::CustomizeChildren

Plugins/Experimental/ProceduralVegetationEditor/Source/ProceduralVegetationEditor/Private/Customizations/PVLoopDebugStepperCustomization.cpp, строка 185 · function

```
void FPVLoopDebugStepperCustomization::CustomizeChildren(TSharedRef<IPropertyHandle> InPropertyHandle,IDetailChildrenBuilder & ChildBuilder,IPropertyTypeCustomizationUtils & InCustomizationUtils)
```

AST · строки 185–187

```
187 Пустое тело функции.
```

<a id="sym-313373"></a>

## FPVLoopDebugStepperCustomization::MakeInstance

Plugins/Experimental/ProceduralVegetationEditor/Source/ProceduralVegetationEditor/Private/Customizations/PVLoopDebugStepperCustomization.h, строка 12 · prototype

```
TSharedRef<IPropertyTypeCustomization> FPVLoopDebugStepperCustomization::MakeInstance()
```

[Разбор связанной реализации](symbols-0314.md#sym-313358)

<a id="sym-313374"></a>

## FPVLoopDebugStepperCustomization::CustomizeHeader

Plugins/Experimental/ProceduralVegetationEditor/Source/ProceduralVegetationEditor/Private/Customizations/PVLoopDebugStepperCustomization.h, строка 14 · prototype

```
void FPVLoopDebugStepperCustomization::CustomizeHeader(TSharedRef<IPropertyHandle> InPropertyHandle,FDetailWidgetRow & HeaderRow,IPropertyTypeCustomizationUtils & InCustomizationUtils)
```

[Разбор связанной реализации](symbols-0314.md#sym-313359)

<a id="sym-313375"></a>

## FPVLoopDebugStepperCustomization::CustomizeChildren

Plugins/Experimental/ProceduralVegetationEditor/Source/ProceduralVegetationEditor/Private/Customizations/PVLoopDebugStepperCustomization.h, строка 20 · prototype

```
void FPVLoopDebugStepperCustomization::CustomizeChildren(TSharedRef<IPropertyHandle> InPropertyHandle,IDetailChildrenBuilder & ChildBuilder,IPropertyTypeCustomizationUtils & InCustomizationUtils)
```

[Разбор связанной реализации](symbols-0314.md#sym-313372)

<a id="sym-313376"></a>

## OnOpenProjectSettings

Plugins/Experimental/ProceduralVegetationEditor/Source/ProceduralVegetationEditor/Private/Customizations/PVOutputSettingsCustomizations.cpp, строка 19 · function

```
FReply OnOpenProjectSettings()
```

AST · строки 19–23

```
21 Вызывает FModuleManager::GetModulePtr<ISettingsModule>("Settings")->ShowViewer("Project", "Engine", "Rendering")
22 Возвращает FReply::Handled()
```

<a id="sym-313377"></a>

## FPVOutputSettingsCustomizations::MakeInstance

Plugins/Experimental/ProceduralVegetationEditor/Source/ProceduralVegetationEditor/Private/Customizations/PVOutputSettingsCustomizations.cpp, строка 25 · function

```
TSharedRef<IPropertyTypeCustomization> FPVOutputSettingsCustomizations::MakeInstance()
```

AST · строки 25–28

```
27 Возвращает MakeShareable(new FPVOutputSettingsCustomizations())
```

<a id="sym-313378"></a>

## FPVOutputSettingsCustomizations::CustomizeHeader

Plugins/Experimental/ProceduralVegetationEditor/Source/ProceduralVegetationEditor/Private/Customizations/PVOutputSettingsCustomizations.cpp, строка 30 · function

```
void FPVOutputSettingsCustomizations::CustomizeHeader(TSharedRef<IPropertyHandle> PropertyHandle,FDetailWidgetRow & HeaderRow,IPropertyTypeCustomizationUtils & CustomizationUtils)
```

AST · строки 30–35

```
35 Пустое тело функции.
```

<a id="sym-313379"></a>

## FPVOutputSettingsCustomizations::CustomizeChildren

Plugins/Experimental/ProceduralVegetationEditor/Source/ProceduralVegetationEditor/Private/Customizations/PVOutputSettingsCustomizations.cpp, строка 37 · function

```
void FPVOutputSettingsCustomizations::CustomizeChildren(TSharedRef<IPropertyHandle> PropertyHandle,IDetailChildrenBuilder & ChildBuilder,IPropertyTypeCustomizationUtils & CustomizationUtils)
```

AST · строки 37–65

```
43 Объявляет — const auto GetInternalName = [](const TSharedPtr<IPropertyHandle>& ChildHandle) { return ChildHandle->GetProperty()->GetName(); };
48 Объявляет — uint32 NumChild;
49 Вызывает PropertyHandle->GetNumChildren(NumChild)
51 Цикл — for (uint32 ChildIndex = 0; ChildIndex < NumChild; ++ChildIndex)
53   Объявляет — const TSharedPtr<IPropertyHandle> ChildHandle = PropertyHandle->GetChildHandle(ChildIndex);
54   Объявляет — IDetailPropertyRow& RowBuilder = ChildBuilder.AddProperty(ChildHandle.ToSharedRef());
56   Если (GetInternalName(ChildHandle) == GET_MEMBER_NAME_STRING_VIEW_CHECKED(FPVExportParams, bCreateNaniteFoliage))
58     Вызывает CustomizeNaniteAssembliesWidget(ChildHandle, RowBuilder)
60   Иначе
60     Если (GetInternalName(ChildHandle) == GET_MEMBER_NAME_STRING_VIEW_CHECKED(FPVExportParams, NaniteShapePreservation))
62       Вызывает CustomizeNaniteShapePreservationWidget(ChildHandle, RowBuilder)
```

<a id="sym-313380"></a>

## FPVOutputSettingsCustomizations::CustomizeChildren::__anonbed936170102

Plugins/Experimental/ProceduralVegetationEditor/Source/ProceduralVegetationEditor/Private/Customizations/PVOutputSettingsCustomizations.cpp, строка 44 · function

```
FPVOutputSettingsCustomizations::CustomizeChildren::__anonbed936170102(const TSharedPtr<IPropertyHandle>& ChildHandle)
```

Лямбда AST · строки 44–46

```
43 Захват лямбды — []
45 Возвращает ChildHandle->GetProperty()->GetName()
```

<a id="sym-313381"></a>

## IsNaniteSupported

Plugins/Experimental/ProceduralVegetationEditor/Source/ProceduralVegetationEditor/Private/Customizations/PVOutputSettingsCustomizations.cpp, строка 67 · function

```
bool IsNaniteSupported()
```

Возвращает результат DoesPlatformSupportNanite с аргументами GMaxRHIShaderPlatform. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 67–70

```
69 Возвращает DoesPlatformSupportNanite(GMaxRHIShaderPlatform)
```

<a id="sym-313382"></a>

## FPVOutputSettingsCustomizations::GetWarningTextForAssemblies

Plugins/Experimental/ProceduralVegetationEditor/Source/ProceduralVegetationEditor/Private/Customizations/PVOutputSettingsCustomizations.cpp, строка 72 · function

```
FText FPVOutputSettingsCustomizations::GetWarningTextForAssemblies() const
```

AST · строки 72–87

```
74 Объявляет — FText WarningText;
76 Если (!NaniteAssembliesSupported())
78   Записывает в WarningText значение FText::FromString("WARNING!! Enable Nanite Foliage in Project Settings to enable support for Nanite Assemblies.")
81 Если (!IsNaniteSupported())
83   Записывает в WarningText значение FText::FromString(FString::Format(TEXT("{0}{1}WARNING!! Nanite is not supported. Check default RHI in Project Settings for Nanite Assemblies to work."),{WarningText.ToString(), WarningText.IsEmpty()? "" : "\n"}))
86 Возвращает WarningText
```

<a id="sym-313383"></a>

## FPVOutputSettingsCustomizations::CustomizeNaniteAssembliesWidget

Plugins/Experimental/ProceduralVegetationEditor/Source/ProceduralVegetationEditor/Private/Customizations/PVOutputSettingsCustomizations.cpp, строка 89 · function

```
void FPVOutputSettingsCustomizations::CustomizeNaniteAssembliesWidget(const TSharedPtr<IPropertyHandle> & ChildHandle,IDetailPropertyRow & RowBuilder)
```

AST · строки 89–155

```
94 Объявляет — const TSharedRef<SWidget> NameWidget = ChildHandle->CreatePropertyNameWidget();
95 Объявляет — const TSharedRef<SWidget> ValueWidget = SNew(SHorizontalBox) + SHorizontalBox::Slot() .HAlign(HAlign_Left) [ ChildHandle->CreatePropertyValueWidget() ] + SHorizontalBox::Slot() .HAlign(HAlign_Right) [ SNew(SBox) .Visibility_Lambda([=]() { if (bool bCreateNaniteAssemblies; ChildHandle->GetValue(bCreateNaniteAssemblies) == FPropertyAccess::Success) { return (bCreateNaniteAssemblies && (!NaniteAssembliesSupported() || !IsNaniteSupported())) ? EVisibility::Visible : EVisibility::Collapsed; } return EVisibility::Collapsed; }) [ SNew(SVerticalBox) + SVerticalBox::Slot() .AutoHeight() .VAlign(VAlign_Top) [ SNew(STextBlock) .AutoWrapText(true) .Font(IDetailLayoutBuilder::GetDetailFont()) .ColorAndOpacity(FLinearColor::Yellow) .ShadowColorAndOpacity(FLinearColor::Black) .ShadowOffset(FVector2D(3.0f, 3.0f)) .Text(this, &FPVOutputSettingsCustomizations::GetWarningTextForAssemblies) .ToolTipText(this, &FPVOutputSettingsCustomizations::GetWarningTextForAssemblies) ] + SVerticalBox::Slot() .VAlign(VAlign_Bottom) .HAlign(HAlign_Right) .AutoHeight() [ SNew(SButton) .Text(FText::FromString("Open Project Settings")) .TextStyle(&FAppStyle::Get().GetWidgetStyle<FTextBlockStyle>("TinyText")) .OnClicked_Static(&OnOpenProjectSettings) ] ] ];
144 Операция — RowBuilder .CustomWidget(true) .NameContent() [ NameWidget ] .ValueContent() .HAlign(HAlign_Fill) [ ValueWidget ]
```

<a id="sym-313384"></a>

## FPVOutputSettingsCustomizations::CustomizeNaniteAssembliesWidget::__anonbed936170202

Plugins/Experimental/ProceduralVegetationEditor/Source/ProceduralVegetationEditor/Private/Customizations/PVOutputSettingsCustomizations.cpp, строка 107 · function

```
FPVOutputSettingsCustomizations::CustomizeNaniteAssembliesWidget::__anonbed936170202()
```

Лямбда AST · строки 107–115

```
106 Захват лямбды — [=]
108 Если (bool bCreateNaniteAssemblies; ChildHandle->GetValue(bCreateNaniteAssemblies) == FPropertyAccess::Success)
110   Возвращает (bCreateNaniteAssemblies && (!NaniteAssembliesSupported() || !IsNaniteSupported())) ? EVisibility::Visible : EVisibility::Collapsed
114 Возвращает EVisibility::Collapsed
```

<a id="sym-313385"></a>

## FPVOutputSettingsCustomizations::CustomizeNaniteShapePreservationWidget

Plugins/Experimental/ProceduralVegetationEditor/Source/ProceduralVegetationEditor/Private/Customizations/PVOutputSettingsCustomizations.cpp, строка 157 · function

```
void FPVOutputSettingsCustomizations::CustomizeNaniteShapePreservationWidget(const TSharedPtr<IPropertyHandle> & ChildHandle,IDetailPropertyRow & RowBuilder)
```

AST · строки 157–235

```
162 Объявляет — const static FText WarningText = FText::FromString( "WARNING!! Voxels are not enabled for the project and therefore the exported mesh will not render as voxels. " "Enable Nanite Foliage in the project settings to enable support." );
167 Объявляет — const TSharedRef<SWidget> NameWidget = ChildHandle->CreatePropertyNameWidget();
168 Объявляет — const TSharedRef<SWidget> ValueWidget = SNew(SHorizontalBox) + SHorizontalBox::Slot() .HAlign(HAlign_Left) [ SNew(SBox) .MinDesiredWidth(125) [ ChildHandle->CreatePropertyValueWidget() ] ] + SHorizontalBox::Slot() .HAlign(HAlign_Right) [ SNew(SBox) .Visibility_Lambda([=]() { if ( ENaniteShapePreservation NaniteShapePreservation; ChildHandle->GetValue(reinterpret_cast<uint8&>(NaniteShapePreservation)) == FPropertyAccess::Success ) { return (NaniteShapePreservation == ENaniteShapePreservation::Voxelize && !NaniteVoxelsSupported()) ? EVisibility::Visible : EVisibility::Collapsed; } return EVisibility::Collapsed; }) [ SNew(SVerticalBox) + SVerticalBox::Slot() .AutoHeight() .VAlign(VAlign_Top) [ SNew(STextBlock) .AutoWrapText(true) .Font(IDetailLayoutBuilder::GetDetailFont()) .ColorAndOpacity(FLinearColor::Yellow) .ShadowColorAndOpacity(FLinearColor::Black) .ShadowOffset(FVector2D(3.0f, 3.0f)) .Text(WarningText) .ToolTipText(WarningText) ] + SVerticalBox::Slot() .VAlign(VAlign_Bottom) .HAlign(HAlign_Right) .AutoHeight() [ SNew(SButton) .Text(FText::FromString("Open Project Settings")) .TextStyle(&FAppStyle::Get().GetWidgetStyle<FTextBlockStyle>("TinyText")) .OnClicked_Static(&OnOpenProjectSettings) ] ] ];
224 Операция — RowBuilder .CustomWidget() .NameContent() [ NameWidget ] .ValueContent() .HAlign(HAlign_Fill) [ ValueWidget ]
```

<a id="sym-313386"></a>

## FPVOutputSettingsCustomizations::CustomizeNaniteShapePreservationWidget::__anonbed936170302

Plugins/Experimental/ProceduralVegetationEditor/Source/ProceduralVegetationEditor/Private/Customizations/PVOutputSettingsCustomizations.cpp, строка 184 · function

```
FPVOutputSettingsCustomizations::CustomizeNaniteShapePreservationWidget::__anonbed936170302()
```

Лямбда AST · строки 184–195

```
183 Захват лямбды — [=]
185 Если ( ENaniteShapePreservation NaniteShapePreservation; ChildHandle->GetValue(reinterpret_cast<uint8&>(NaniteShapePreservation)) == FPropertyAccess::Success )
190   Возвращает (NaniteShapePreservation == ENaniteShapePreservation::Voxelize && !NaniteVoxelsSupported()) ? EVisibility::Visible : EVisibility::Collapsed
194 Возвращает EVisibility::Collapsed
```

<a id="sym-313387"></a>

## FPVOutputSettingsCustomizations::MakeInstance

Plugins/Experimental/ProceduralVegetationEditor/Source/ProceduralVegetationEditor/Private/Customizations/PVOutputSettingsCustomizations.h, строка 12 · prototype

```
TSharedRef<IPropertyTypeCustomization> FPVOutputSettingsCustomizations::MakeInstance()
```

[Разбор связанной реализации](symbols-0314.md#sym-313377)

<a id="sym-313388"></a>

## FPVOutputSettingsCustomizations::CustomizeHeader

Plugins/Experimental/ProceduralVegetationEditor/Source/ProceduralVegetationEditor/Private/Customizations/PVOutputSettingsCustomizations.h, строка 14 · prototype

```
void FPVOutputSettingsCustomizations::CustomizeHeader(TSharedRef<IPropertyHandle> PropertyHandle,FDetailWidgetRow & HeaderRow,IPropertyTypeCustomizationUtils & CustomizationUtils)
```

[Разбор связанной реализации](symbols-0314.md#sym-313378)

<a id="sym-313389"></a>

## FPVOutputSettingsCustomizations::CustomizeChildren

Plugins/Experimental/ProceduralVegetationEditor/Source/ProceduralVegetationEditor/Private/Customizations/PVOutputSettingsCustomizations.h, строка 15 · prototype

```
void FPVOutputSettingsCustomizations::CustomizeChildren(TSharedRef<IPropertyHandle> PropertyHandle,IDetailChildrenBuilder & ChildBuilder,IPropertyTypeCustomizationUtils & CustomizationUtils)
```

[Разбор связанной реализации](symbols-0314.md#sym-313379)

<a id="sym-313390"></a>

## FPVOutputSettingsCustomizations::GetWarningTextForAssemblies

Plugins/Experimental/ProceduralVegetationEditor/Source/ProceduralVegetationEditor/Private/Customizations/PVOutputSettingsCustomizations.h, строка 16 · prototype

```
FText FPVOutputSettingsCustomizations::GetWarningTextForAssemblies() const
```

[Разбор связанной реализации](symbols-0314.md#sym-313382)

<a id="sym-313391"></a>

## FPVOutputSettingsCustomizations::CustomizeNaniteAssembliesWidget

Plugins/Experimental/ProceduralVegetationEditor/Source/ProceduralVegetationEditor/Private/Customizations/PVOutputSettingsCustomizations.h, строка 19 · prototype

```
void FPVOutputSettingsCustomizations::CustomizeNaniteAssembliesWidget(const TSharedPtr<IPropertyHandle> & ChildHandle,IDetailPropertyRow & RowBuilder)
```

[Разбор связанной реализации](symbols-0314.md#sym-313383)

<a id="sym-313392"></a>

## FPVOutputSettingsCustomizations::CustomizeNaniteShapePreservationWidget

Plugins/Experimental/ProceduralVegetationEditor/Source/ProceduralVegetationEditor/Private/Customizations/PVOutputSettingsCustomizations.h, строка 20 · prototype

```
void FPVOutputSettingsCustomizations::CustomizeNaniteShapePreservationWidget(const TSharedPtr<IPropertyHandle> & ChildHandle,IDetailPropertyRow & RowBuilder)
```

[Разбор связанной реализации](symbols-0314.md#sym-313385)

<a id="sym-313393"></a>

## FPVTrunkTextureSetupSettingsCustomization::MakeInstance

Plugins/Experimental/ProceduralVegetationEditor/Source/ProceduralVegetationEditor/Private/Customizations/PVTrunkTextureSetupSettingsCustomization.cpp, строка 20 · function

```
TSharedRef<IDetailCustomization> FPVTrunkTextureSetupSettingsCustomization::MakeInstance()
```

AST · строки 20–23

```
22 Возвращает MakeShareable(new FPVTrunkTextureSetupSettingsCustomization())
```

<a id="sym-313394"></a>

## FPVTrunkTextureSetupSettingsCustomization::CustomizeDetails

Plugins/Experimental/ProceduralVegetationEditor/Source/ProceduralVegetationEditor/Private/Customizations/PVTrunkTextureSetupSettingsCustomization.cpp, строка 25 · function

```
void FPVTrunkTextureSetupSettingsCustomization::CustomizeDetails(IDetailLayoutBuilder & DetailBuilder)
```

AST · строки 25–67

```
27 Вызывает SelectedSettings.Empty()
29 Объявляет — const FName CategoryName("Baked Textures");
30 Объявляет — IDetailCategoryBuilder& Category = DetailBuilder.EditCategory(CategoryName);
32 Объявляет — FDetailWidgetRow& NewRow = Category.AddCustomRow(FText::GetEmpty());
34 Объявляет — TArray<TWeakObjectPtr<UObject>> ObjectsBeingCustomized;
35 Вызывает DetailBuilder.GetObjectsBeingCustomized(ObjectsBeingCustomized)
37 Перебор — for (const TWeakObjectPtr<UObject>& Object : ObjectsBeingCustomized)
39   Объявляет — UPVTrunkTextureSetupSettings* Settings = Cast<UPVTrunkTextureSetupSettings>(Object.Get());
40   Если (ensure(Settings))
42     Вызывает SelectedSettings.Add(Settings)
46 Если (SelectedSettings.Num() == 1)
48   Операция — NewRow.ValueContent() .MaxDesiredWidth(120.f) [ SNew(SHorizontalBox) + SHorizontalBox::Slot() .AutoWidth() .Padding(4.0f) [ SNew(SButton) .OnClicked(this, &FPVTrunkTextureSetupSettingsCustomization::OnBakeTexturesClicked) .IsEnabled_Raw(this, &FPVTrunkTextureSetupSettingsCustomization::BakeTexturesButtonEnabled) [ SNew(STextBlock) .Font(IDetailLayoutBuilder::GetDetailFont()) .Text(LOCTEXT("BakeTexturesButton", "Bake Textures")) ] ] ]
```

<a id="sym-313395"></a>

## FPVTrunkTextureSetupSettingsCustomization::BakeTexturesButtonEnabled

Plugins/Experimental/ProceduralVegetationEditor/Source/ProceduralVegetationEditor/Private/Customizations/PVTrunkTextureSetupSettingsCustomization.cpp, строка 69 · function

```
bool FPVTrunkTextureSetupSettingsCustomization::BakeTexturesButtonEnabled() const
```

AST · строки 69–78

```
71 Объявляет — UPVTrunkTextureSetupSettings* Settings = !SelectedSettings.IsEmpty() ? SelectedSettings[0].Get() : nullptr;
72 Если (Settings)
74   Возвращает !Settings->GetTextureBaked()
77 Возвращает true
```

<a id="sym-313396"></a>

## FPVTrunkTextureSetupSettingsCustomization::OnBakeTexturesClicked

Plugins/Experimental/ProceduralVegetationEditor/Source/ProceduralVegetationEditor/Private/Customizations/PVTrunkTextureSetupSettingsCustomization.cpp, строка 80 · function

```
FReply FPVTrunkTextureSetupSettingsCustomization::OnBakeTexturesClicked()
```

AST · строки 80–92

```
82 Объявляет — UPVTrunkTextureSetupSettings* Settings = !SelectedSettings.IsEmpty() ? SelectedSettings[0].Get() : nullptr;
84 Если (!Settings || !IsValid(Settings))
86   Возвращает FReply::Handled()
89 Вызывает Settings->BakeTextures()
91 Возвращает FReply::Handled()
```

<a id="sym-313397"></a>

## FPVTrunkTextureSetupSettingsCustomization::MakeInstance

Plugins/Experimental/ProceduralVegetationEditor/Source/ProceduralVegetationEditor/Private/Customizations/PVTrunkTextureSetupSettingsCustomization.h, строка 13 · prototype

```
TSharedRef<IDetailCustomization> FPVTrunkTextureSetupSettingsCustomization::MakeInstance()
```

[Разбор связанной реализации](symbols-0314.md#sym-313393)

<a id="sym-313398"></a>

## FPVTrunkTextureSetupSettingsCustomization::CustomizeDetails

Plugins/Experimental/ProceduralVegetationEditor/Source/ProceduralVegetationEditor/Private/Customizations/PVTrunkTextureSetupSettingsCustomization.h, строка 15 · prototype

```
void FPVTrunkTextureSetupSettingsCustomization::CustomizeDetails(IDetailLayoutBuilder & DetailBuilder)
```

[Разбор связанной реализации](symbols-0314.md#sym-313394)

<a id="sym-313399"></a>

## FPVTrunkTextureSetupSettingsCustomization::BakeTexturesButtonEnabled

Plugins/Experimental/ProceduralVegetationEditor/Source/ProceduralVegetationEditor/Private/Customizations/PVTrunkTextureSetupSettingsCustomization.h, строка 18 · prototype

```
bool FPVTrunkTextureSetupSettingsCustomization::BakeTexturesButtonEnabled() const
```

[Разбор связанной реализации](symbols-0314.md#sym-313395)

<a id="sym-313400"></a>

## FPVTrunkTextureSetupSettingsCustomization::OnBakeTexturesClicked

Plugins/Experimental/ProceduralVegetationEditor/Source/ProceduralVegetationEditor/Private/Customizations/PVTrunkTextureSetupSettingsCustomization.h, строка 19 · prototype

```
FReply FPVTrunkTextureSetupSettingsCustomization::OnBakeTexturesClicked()
```

[Разбор связанной реализации](symbols-0314.md#sym-313396)

<a id="sym-313401"></a>

## ParseNamed

Plugins/Experimental/ProceduralVegetationEditor/Source/ProceduralVegetationEditor/Private/Customizations/RichTextColorDecorator.cpp, строка 17 · function

```
TOptional<FLinearColor> ParseNamed(const FString & Name)
```

AST · строки 17–29

```
19 Если (Name == TEXT("red"))
19   Возвращает FLinearColor::Red
20 Если (Name == TEXT("green"))
20   Возвращает FLinearColor::Green
21 Если (Name == TEXT("blue"))
21   Возвращает FLinearColor::Blue
22 Если (Name == TEXT("yellow"))
22   Возвращает FLinearColor::Yellow
23 Если (Name == TEXT("white"))
23   Возвращает FLinearColor::White
24 Если (Name == TEXT("black"))
24   Возвращает FLinearColor::Black
25 Если (Name == TEXT("orange"))
25   Возвращает FLinearColor(1.f, 0.5f, 0.f, 1.f)
26 Если (Name == TEXT("purple"))
26   Возвращает FLinearColor(0.5f, 0.f, 0.5f, 1.f)
28 Возвращает {}
```

<a id="sym-313402"></a>

## GetAttr

Plugins/Experimental/ProceduralVegetationEditor/Source/ProceduralVegetationEditor/Private/Customizations/RichTextColorDecorator.cpp, строка 31 · function

```
bool GetAttr(const TMap<FString,FTextRange> & Meta,const FString & Key,FString & Out,const FString & Source)
```

AST · строки 31–40

```
34 Если (const FTextRange* Range = Meta.Find(Key))
36   Записывает в Out значение Source.Mid(Range->BeginIndex, Range->Len())
37   Возвращает true
39 Возвращает false
```

<a id="sym-313403"></a>

## GetAttr

Plugins/Experimental/ProceduralVegetationEditor/Source/ProceduralVegetationEditor/Private/Customizations/RichTextColorDecorator.cpp, строка 43 · function

```
bool GetAttr(const TMap<FString,FTextRange> & Meta,const FString & Key,int32 & Out,const FString & Source)
```

AST · строки 43–52

```
46 Если (FString Value; GetAttr(Meta, Key, Value, Source))
48   Записывает в Out значение FCString::Atoi(*Value)
49   Возвращает true
51 Возвращает false
```

<a id="sym-313404"></a>

## FColorBlockTextRun::FColorBlockTextRun

Plugins/Experimental/ProceduralVegetationEditor/Source/ProceduralVegetationEditor/Private/Customizations/RichTextColorDecorator.cpp, строка 54 · function

```
FColorBlockTextRun::FColorBlockTextRun(const FRunInfo & InRunInfo,const TSharedRef<const FString> & InText,const FTextBlockStyle & InStyle,const FTextRange & InRange,const FLinearColor & InBg)
```

AST · строки 54–63

```
61 Инициализирует — : FSlateTextRun(InRunInfo, InText, InStyle, InRange) , BgColor(InBg)
63 Пустое тело функции.
```

<a id="sym-313405"></a>

## FColorBlockTextRun::Create

Plugins/Experimental/ProceduralVegetationEditor/Source/ProceduralVegetationEditor/Private/Customizations/RichTextColorDecorator.cpp, строка 65 · function

```
TSharedRef<FColorBlockTextRun> FColorBlockTextRun::Create(const FRunInfo & InRunInfo,const TSharedRef<const FString> & InText,const FTextBlockStyle & InStyle,const FTextRange & InRange,const FLinearColor & InBg)
```

AST · строки 65–74

```
73 Возвращает MakeShared<FColorBlockTextRun>(InRunInfo, InText, InStyle, InRange, InBg)
```

<a id="sym-313406"></a>

## FColorBlockTextRun::OnPaint

Plugins/Experimental/ProceduralVegetationEditor/Source/ProceduralVegetationEditor/Private/Customizations/RichTextColorDecorator.cpp, строка 76 · function

```
int32 FColorBlockTextRun::OnPaint(const FPaintArgs & Args,const FTextArgs & TextArgs,const FGeometry & Allotted,const FSlateRect & Culling,FSlateWindowElementList & Out,int32 LayerId,const FWidgetStyle & InWidgetStyle,bool bParentEnabled) const
```

AST · строки 76–98

```
80 Объявляет — const FString RunText = Text->Mid(Range.BeginIndex, Range.Len());
83 Объявляет — const FSlateFontMeasure& FM = *FSlateApplication::Get().GetRenderer()->GetFontMeasureService();
84 Объявляет — const FVector2D Size( FM.Measure(RunText, Style.Font).X, FM.GetMaxCharacterHeight(Style.Font) );
90 Объявляет — const FSlateBrush* Brush = FCoreStyle::Get().GetBrush("WhiteBrush");
91 Вызывает FSlateDrawElement::MakeBox( Out, LayerId, Allotted.ToPaintGeometry(Size, FSlateLayoutTransform()), Brush, ESlateDrawEffect::None, BgColor )
97 Возвращает FSlateTextRun::OnPaint(Args, TextArgs, Allotted, Culling, Out, LayerId + 1, InWidgetStyle, bParentEnabled)
```

<a id="sym-313407"></a>

## FColorBlockDecorator::CreateDecorator

Plugins/Experimental/ProceduralVegetationEditor/Source/ProceduralVegetationEditor/Private/Customizations/RichTextColorDecorator.cpp, строка 100 · function

```
TSharedRef<FColorBlockDecorator> FColorBlockDecorator::CreateDecorator()
```

AST · строки 100–103

```
102 Возвращает MakeShared<FColorBlockDecorator>()
```

<a id="sym-313408"></a>

## FColorBlockDecorator::Supports

Plugins/Experimental/ProceduralVegetationEditor/Source/ProceduralVegetationEditor/Private/Customizations/RichTextColorDecorator.cpp, строка 105 · function

```
bool FColorBlockDecorator::Supports(const FTextRunParseResults & RunParseResults,const FString & Text) const
```

AST · строки 105–108

```
107 Возвращает RunParseResults.Name.Equals(TEXT("block"), ESearchCase::IgnoreCase)
```

<a id="sym-313409"></a>

## FColorBlockDecorator::Create

Plugins/Experimental/ProceduralVegetationEditor/Source/ProceduralVegetationEditor/Private/Customizations/RichTextColorDecorator.cpp, строка 110 · function

```
TSharedRef<ISlateRun> FColorBlockDecorator::Create(const TSharedRef<FTextLayout> & TextLayout,const FTextRunParseResults & RunInfo,const FString & OriginalText,const TSharedRef<FString> & ModelText,const ISlateStyle * Style)
```

AST · строки 110–143

```
118 Объявляет — FLinearColor Color = FLinearColor::White;
119 Если (FString HexAttr; GetAttr(RunInfo.MetaData, TEXT("hex"), HexAttr, OriginalText))
121   Записывает в Color значение FLinearColor::FromSRGBColor(FColor::FromHex(HexAttr))
123 Иначе
123   Если (FString NameAttr; GetAttr(RunInfo.MetaData, TEXT("name"), NameAttr, OriginalText))
125     Если (TOptional<FLinearColor> Parsed = ParseNamed(NameAttr))
127       Записывает в Color значение Parsed.GetValue()
131 Объявляет — FTextBlockStyle TextStyle = Style ? Style->GetWidgetStyle<FTextBlockStyle>("NormalText") : FTextBlockStyle(FCoreStyle::Get().GetWidgetStyle<FTextBlockStyle>("NormalText"));
134 Вызывает TextStyle.SetColorAndOpacity(Color)
136 Объявляет — FTextRange ModelRange;
137 Записывает в ModelRange.BeginIndex значение ModelText->Len()
138 Вызывает ModelText->Append(OriginalText.Mid(RunInfo.ContentRange.BeginIndex, RunInfo.ContentRange.Len()))
139 Записывает в ModelRange.EndIndex значение ModelText->Len()
141 Объявляет — const FRunInfo Info(RunInfo.Name);
142 Возвращает FColorBlockTextRun::Create(Info, ModelText, TextStyle, ModelRange, Color)
```

<a id="sym-313410"></a>

## FColorBlockTextRun::FColorBlockTextRun

Plugins/Experimental/ProceduralVegetationEditor/Source/ProceduralVegetationEditor/Private/Customizations/RichTextColorDecorator.h, строка 13 · prototype

```
FColorBlockTextRun::FColorBlockTextRun(const FRunInfo & InRunInfo,const TSharedRef<const FString> & InText,const FTextBlockStyle & InStyle,const FTextRange & InRange,const FLinearColor & InBg)
```

[Разбор связанной реализации](symbols-0314.md#sym-313404)

<a id="sym-313411"></a>

## FColorBlockTextRun::Create

Plugins/Experimental/ProceduralVegetationEditor/Source/ProceduralVegetationEditor/Private/Customizations/RichTextColorDecorator.h, строка 21 · prototype

```
TSharedRef<FColorBlockTextRun> FColorBlockTextRun::Create(const FRunInfo & InRunInfo,const TSharedRef<const FString> & InText,const FTextBlockStyle & InStyle,const FTextRange & InRange,const FLinearColor & InBg)
```

[Разбор связанной реализации](symbols-0314.md#sym-313405)

<a id="sym-313412"></a>

## FColorBlockTextRun::OnPaint

Plugins/Experimental/ProceduralVegetationEditor/Source/ProceduralVegetationEditor/Private/Customizations/RichTextColorDecorator.h, строка 29 · prototype

```
int32 FColorBlockTextRun::OnPaint(const FPaintArgs & Args,const FTextArgs & TextArgs,const FGeometry & Allotted,const FSlateRect & Culling,FSlateWindowElementList & Out,int32 LayerId,const FWidgetStyle & InWidgetStyle,bool bParentEnabled) const
```

[Разбор связанной реализации](symbols-0314.md#sym-313406)

<a id="sym-313413"></a>

## FColorBlockDecorator::CreateDecorator

Plugins/Experimental/ProceduralVegetationEditor/Source/ProceduralVegetationEditor/Private/Customizations/RichTextColorDecorator.h, строка 47 · prototype

```
TSharedRef<FColorBlockDecorator> FColorBlockDecorator::CreateDecorator()
```

[Разбор связанной реализации](symbols-0314.md#sym-313407)

<a id="sym-313414"></a>

## FColorBlockDecorator::Supports

Plugins/Experimental/ProceduralVegetationEditor/Source/ProceduralVegetationEditor/Private/Customizations/RichTextColorDecorator.h, строка 49 · prototype

```
bool FColorBlockDecorator::Supports(const FTextRunParseResults & RunParseResults,const FString & Text) const
```

[Разбор связанной реализации](symbols-0314.md#sym-313408)

<a id="sym-313415"></a>

## FColorBlockDecorator::Create

Plugins/Experimental/ProceduralVegetationEditor/Source/ProceduralVegetationEditor/Private/Customizations/RichTextColorDecorator.h, строка 51 · prototype

```
TSharedRef<ISlateRun> FColorBlockDecorator::Create(const TSharedRef<FTextLayout> & TextLayout,const FTextRunParseResults & RunInfo,const FString & OriginalText,const TSharedRef<FString> & ModelText,const ISlateStyle * Style)
```

[Разбор связанной реализации](symbols-0314.md#sym-313409)

<a id="sym-313416"></a>

## FPVOutputEntryStats::SetupStats

Plugins/Experimental/ProceduralVegetationEditor/Source/ProceduralVegetationEditor/Private/Exporter/PVExporter.cpp, строка 24 · function

```
void FPVOutputEntryStats::SetupStats(const FManagedArrayCollection & InCollection)
```

AST · строки 24–54

```
26 Если (InCollection.HasGroup(PV::GroupNames::PointGroup))
28   Записывает в NumPoints значение InCollection.NumElements(PV::GroupNames::PointGroup)
30 Если (InCollection.HasGroup(PV::GroupNames::BranchGroup))
32   Записывает в NumBranches значение InCollection.NumElements(PV::GroupNames::BranchGroup)
34 Если (InCollection.HasGroup(FGeometryCollection::VerticesGroup))
36   Записывает в NumVertices значение InCollection.NumElements(FGeometryCollection::VerticesGroup)
38 Если (InCollection.HasGroup(FGeometryCollection::FacesGroup))
40   Записывает в NumTris значение InCollection.NumElements(FGeometryCollection::FacesGroup)
42 Если (InCollection.HasGroup(PV::GroupNames::BonesGroup))
44   Записывает в NumBones значение InCollection.NumElements(PV::GroupNames::BonesGroup)
46 Если (InCollection.HasGroup(PV::GroupNames::FoliageNamesGroup))
48   Записывает в NumFoliage значение InCollection.NumElements(PV::GroupNames::FoliageNamesGroup)
50 Если (InCollection.HasGroup(PV::GroupNames::FoliageGroup))
52   Записывает в NumFoliageInstances значение InCollection.NumElements(PV::GroupNames::FoliageGroup)
```

<a id="sym-313417"></a>

## UPVExportEntry::Initialize

Plugins/Experimental/ProceduralVegetationEditor/Source/ProceduralVegetationEditor/Private/Exporter/PVExporter.cpp, строка 56 · function

```
void UPVExportEntry::Initialize(const TSharedPtr<FManagedArrayCollection> & InCollection,const TObjectPtr<UPCGNode> InNode,const bool InIsNodeSelected,const bool InHasFoliage)
```

AST · строки 56–74

```
63 Вызывает check(InNode)
65 Записывает в bIsNodeSelected значение InIsNodeSelected
66 Записывает в Node значение InNode
67 Записывает в bExportFoliage значение InHasFoliage
68 Записывает в Settings значение CastChecked<UPVExportSettings>(InNode->GetSettings())
69 Записывает в OutputCollection значение InCollection
71 Вызывает check(Settings && OutputCollection)
73 Вызывает Stats.SetupStats(*OutputCollection)
```

<a id="sym-313418"></a>

## FPVExporter::FScopedMessages::Error

Plugins/Experimental/ProceduralVegetationEditor/Source/ProceduralVegetationEditor/Private/Exporter/PVExporter.cpp, строка 76 · function

```
TSharedRef<FTokenizedMessage> FPVExporter::FScopedMessages::Error(const FText & ErrorMsg)
```

Границы Ctags · строки 76–81

```
78 Объявляет — TSharedRef<FTokenizedMessage> Message = FTokenizedMessage::Create(EMessageSeverity::Error, ErrorMsg);
79 Вызывает Messages.Add(Message)
80 Возвращает Message
```

<a id="sym-313419"></a>

## FPVExporter::FScopedMessages::Warning

Plugins/Experimental/ProceduralVegetationEditor/Source/ProceduralVegetationEditor/Private/Exporter/PVExporter.cpp, строка 83 · function

```
TSharedRef<FTokenizedMessage> FPVExporter::FScopedMessages::Warning(const FText & ErrorMsg)
```

Границы Ctags · строки 83–88

```
85 Объявляет — TSharedRef<FTokenizedMessage> Message = FTokenizedMessage::Create(EMessageSeverity::Warning, ErrorMsg);
86 Вызывает Messages.Add(Message)
87 Возвращает Message
```

<a id="sym-313420"></a>

## FPVExporter::FScopedMessages::Info

Plugins/Experimental/ProceduralVegetationEditor/Source/ProceduralVegetationEditor/Private/Exporter/PVExporter.cpp, строка 90 · function

```
TSharedRef<FTokenizedMessage> FPVExporter::FScopedMessages::Info(const FText & ErrorMsg)
```

Границы Ctags · строки 90–95

```
92 Объявляет — TSharedRef<FTokenizedMessage> Message = FTokenizedMessage::Create(EMessageSeverity::Info, ErrorMsg);
93 Вызывает Messages.Add(Message)
94 Возвращает Message
```

<a id="sym-313421"></a>

## FPVExporter::FScopedMessages::ContainsErrors

Plugins/Experimental/ProceduralVegetationEditor/Source/ProceduralVegetationEditor/Private/Exporter/PVExporter.cpp, строка 97 · function

```
bool FPVExporter::FScopedMessages::ContainsErrors() const
```

Границы Ctags · строки 97–108

```
99 Перебор — for (TSharedRef<FTokenizedMessage> Message : Messages)
101   Если (Message->GetSeverity() == EMessageSeverity::Error)
103     Возвращает true
107 Возвращает false
```

<a id="sym-313422"></a>

## FPVExporter::FScopedMessages::~FScopedMessages

Plugins/Experimental/ProceduralVegetationEditor/Source/ProceduralVegetationEditor/Private/Exporter/PVExporter.cpp, строка 110 · function

```
FPVExporter::FScopedMessages::~FScopedMessages()
```

Границы Ctags · строки 110–127

```
112 Если (Messages.Num() > 0)
114   Объявляет — FMessageLogModule& MessageLogModule = FModuleManager::LoadModuleChecked<FMessageLogModule>("MessageLog");
115   Объявляет — const TSharedRef<IMessageLogListing> PVEditorMessageLogListing = MessageLogModule.GetLogListing(PVEditor::MessageLogName);
117   Вызывает PVEditorMessageLogListing->ClearMessages()
118   Вызывает PVEditorMessageLogListing->AddMessages(Messages)
119   Вызывает PVEditorMessageLogListing->NotifyIfAnyMessages( ContainsErrors() ? LOCTEXT("PVEMeshExportFailed", "Mesh Export Failed") : LOCTEXT("PVEMeshExportComplete", "Mesh Export Completed"), EMessageSeverity::Info, true )
```

<a id="sym-313423"></a>

## FPVExporter::FPVExporter

Plugins/Experimental/ProceduralVegetationEditor/Source/ProceduralVegetationEditor/Private/Exporter/PVExporter.cpp, строка 130 · function

```
FPVExporter::FPVExporter(const TObjectPtr<UProceduralVegetation> InProceduralVegetation,const TArray<TObjectPtr<UPVExportEntry>> & InExportEntries)
```

AST · строки 130–139

```
131 Инициализирует — : ProceduralVegetation(InProceduralVegetation)
133 Записывает в ExportEntries значение InExportEntries.FilterByPredicate( [](const TObjectPtr<UPVExportEntry>& Entry) { return Entry->bExport; } )
```

<a id="sym-313424"></a>

## FPVExporter::FPVExporter::__anon5b36fe8f0102

Plugins/Experimental/ProceduralVegetationEditor/Source/ProceduralVegetationEditor/Private/Exporter/PVExporter.cpp, строка 135 · function

```
FPVExporter::FPVExporter::__anon5b36fe8f0102(const TObjectPtr<UPVExportEntry>& Entry)
```

Лямбда AST · строки 135–137

```
134 Захват лямбды — []
136 Возвращает Entry->bExport
```

<a id="sym-313425"></a>

## FPVExporter::Export

Plugins/Experimental/ProceduralVegetationEditor/Source/ProceduralVegetationEditor/Private/Exporter/PVExporter.cpp, строка 141 · function

```
bool FPVExporter::Export()
```

AST · строки 141–257

```
143 Если (!ValidateExportEntries())
145   Возвращает false
148 Если (!ShouldOverwriteAssets())
150   Возвращает false
153 Объявляет — FScopedSlowTask ProgressSlowTask(ExportEntries.Num(), LOCTEXT("ExportAsset_SlowTask", "Exporting Asset(s) ..."));
154 Вызывает ProgressSlowTask.MakeDialog(false)
156 Объявляет — bool bExportFailed = false;
157 Цикл — for (int32 NodeIndex = 0; NodeIndex < ExportEntries.Num(); NodeIndex++)
159   Объявляет — const TObjectPtr<UPVExportEntry>& ExportEntry = ExportEntries[NodeIndex];
160   Если (ProgressSlowTask.ShouldCancel())
162     Выходит из ближайшего цикла или switch — break;
165   Объявляет — const FText AssetCountText = ExportEntries.Num() > 1 ? FText::FromString(FString::Printf(TEXT(" [%d/%d]"), NodeIndex + 1, ExportEntries.Num())) : FText::FromString("");
169   Вызывает ProgressSlowTask.EnterProgressFrame( 1.f, FText::Format( LOCTEXT("ExportingAsset", "Exporting \"{0}\"{1}"), FText::FromName(ExportEntry->Settings->ExportSettings.MeshName), AssetCountText ) )
177   Объявляет — FScopedSlowTask ExportCollectionSlowTask(1.f, LOCTEXT("GeneratingMesh", "Generating Mesh ..."));
178   Объявляет — float PrevProgress = 0.f;
180   Объявляет — const auto OnStatusUpdated = [&](const FText& Stage, const float Progress)-> bool { const float WorkThisFrame = Progress - PrevProgress; PrevProgress = Progress; ExportCollectionSlowTask.FrameMessage = Stage; ExportCollectionSlowTask.CompletedWork += ExportCollectionSlowTask.CurrentFrameScope; const float WorkRemaining = ExportCollectionSlowTask.TotalAmountOfWork - ExportCollectionSlowTask.CompletedWork; ExportCollectionSlowTask.CurrentFrameScope = FMath::Min(WorkRemaining, WorkThisFrame); ExportCollectionSlowTask.ForceRefresh(); return !ProgressSlowTask.ShouldCancel(); };
196   Объявляет — TArray<FString> CreatedAssets;
197   Объявляет — const PV::Export::EExportResult ExportResult = PV::Export::ExportCollectionAsMesh( ProceduralVegetation, *ExportEntry->OutputCollection, ExportEntry, CreatedAssets, OnStatusUpdated );
205   Если (ExportResult == PV::Export::EExportResult::Fail)
207     Вызывает Messages.Error(FText::Format( LOCTEXT("ExportFailed_UnknownError", "Failed to export mesh \"{0}\" due to unknown error, export aborted."), FText::FromName(ExportEntry->Settings->ExportSettings.MeshName) ))
211     Записывает в bExportFailed значение true
212     Выходит из ближайшего цикла или switch — break;
214   Иначе
214     Если (ExportResult == PV::Export::EExportResult::Cancelled)
216       Объявляет — FString MeshNames = "{ ";
217       Цикл — for (int32 SkippedEntryIndex = NodeIndex; SkippedEntryIndex < ExportEntries.Num(); SkippedEntryIndex++)
219         Обновляет MeshNames операцией += с ExportEntries[SkippedEntryIndex]->Settings->ExportSettings.MeshName.ToString()
220         Если (SkippedEntryIndex != (ExportEntries.Num() - 1))
222           Обновляет MeshNames операцией += с ", "
225       Обновляет MeshNames операцией += с " }"
227       Вызывает Messages.Warning( FText::Format( LOCTEXT("ExportFailed_ExportCanceled", "Failed to export meshes \"{0}\", operation canceled by user."), FText::FromString(MeshNames) ))
232       Записывает в bExportFailed значение true
233       Выходит из ближайшего цикла или switch — break;
235     Иначе
235       Если (ExportResult == PV::Export::EExportResult::Skipped)
237         Вызывает Messages.Info(FText::Format( LOCTEXT("ExportSkipped", "Export of mesh \"{0}\" skipped due to conflicting asset at output location"), FText::FromName(ExportEntry->Settings->ExportSettings.MeshName) ))
242       Иначе
244         Объявляет — const TSharedRef<FTokenizedMessage> Message = Messages.Info(FText::Format( LOCTEXT("ExportComplete", "Mesh exported successfully \"{0}\""), FText::FromName(ExportEntry->Settings->ExportSettings.MeshName) ));
249         Перебор — for (const FString& AssetPath : CreatedAssets)
251           Вызывает Message->AddToken(FAssetNameToken::Create(AssetPath))
256 Возвращает !bExportFailed
```

<a id="sym-313426"></a>

## FPVExporter::Export::__anon5b36fe8f0202

Plugins/Experimental/ProceduralVegetationEditor/Source/ProceduralVegetationEditor/Private/Exporter/PVExporter.cpp, строка 181 · function

```
bool FPVExporter::Export::__anon5b36fe8f0202(const FText& Stage, const float Progress)
```

Лямбда AST · строки 181–194

```
180 Захват лямбды — [&]
182 Объявляет — const float WorkThisFrame = Progress - PrevProgress;
183 Записывает в PrevProgress значение Progress
185 Записывает в ExportCollectionSlowTask.FrameMessage значение Stage
187 Обновляет ExportCollectionSlowTask.CompletedWork операцией += с ExportCollectionSlowTask.CurrentFrameScope
189 Объявляет — const float WorkRemaining = ExportCollectionSlowTask.TotalAmountOfWork - ExportCollectionSlowTask.CompletedWork;
190 Записывает в ExportCollectionSlowTask.CurrentFrameScope значение FMath::Min(WorkRemaining, WorkThisFrame)
191 Вызывает ExportCollectionSlowTask.ForceRefresh()
193 Возвращает !ProgressSlowTask.ShouldCancel()
```

<a id="sym-313427"></a>

## FPVExporter::ValidateExportEntries

Plugins/Experimental/ProceduralVegetationEditor/Source/ProceduralVegetationEditor/Private/Exporter/PVExporter.cpp, строка 259 · function

```
bool FPVExporter::ValidateExportEntries()
```

AST · строки 259–279

```
261 Объявляет — bool bHasInvalidPath = false;
262 Перебор — for (const TObjectPtr<UPVExportEntry>& ExportEntry : ExportEntries)
264   Если (FString PathError; !ExportEntry->Settings->ExportSettings.Validate(PathError))
266     Объявляет — TSharedRef<FTokenizedMessage> Error = Messages.Error( FText::Format( LOCTEXT("ExportFailed_InvalidPath", "Invalid export path for node \"{0}\": \"{1}\""), ExportEntry->Node->GetDefaultTitle(), FText::FromString(PathError) ) );
273     Вызывает Error->AddToken(FUObjectToken::Create(ExportEntry->Settings))
274     Записывает в bHasInvalidPath значение true
278 Возвращает !bHasInvalidPath
```

<a id="sym-313428"></a>

## FPVExporter::ShouldOverwriteAssets

Plugins/Experimental/ProceduralVegetationEditor/Source/ProceduralVegetationEditor/Private/Exporter/PVExporter.cpp, строка 281 · function

```
bool FPVExporter::ShouldOverwriteAssets()
```

AST · строки 281–343

```
283 Объявляет — TArray<FString> ExportPaths;
284 Вызывает ExportPaths.Reserve(ExportEntries.Num() * 2)
286 Перебор — for (const TObjectPtr<UPVExportEntry>& ExportEntry : ExportEntries)
288   Объявляет — const FPVExportParams& ExportParams = ExportEntry->Settings->ExportSettings;
289   Если (ExportParams.ReplacePolicy != EPVAssetReplacePolicy::Replace)
291     Переходит к следующей итерации — continue;
293   Вызывает ExportPaths.Add(ExportParams.GetOutputMeshPackagePath())
294   Если (ExportParams.ExportMeshType == EPVExportMeshType::SkeletalMesh)
296     Вызывает ExportPaths.Add(ExportParams.GetOutputSkeletonPackagePath())
297     Если (ExportParams.IsCollisionEnable())
299       Вызывает ExportPaths.Add(ExportParams.GetOutputPhysicsAssetPackagePath())
304 Объявляет — TArray<UPackage*> ExistingPackages;
305 Вызывает ExistingPackages.Reserve(ExportPaths.Num())
306 Перебор — for (const FString& AssetPath : ExportPaths)
308   Если (UPackage* ExistingPackage = LoadPackage(nullptr, *AssetPath, LOAD_NoWarn | LOAD_Quiet))
310     Вызывает ExistingPackages.Add(ExistingPackage)
314 Если (ExistingPackages.Num() == 0)
316   Возвращает true
319 Объявляет — FPackagesDialogModule& PackagesDialogModule = FModuleManager::LoadModuleChecked<FPackagesDialogModule>(TEXT("PackagesDialog"));
320 Вызывает PackagesDialogModule.CreatePackagesDialog( LOCTEXT("PackagesDialog_OverwriteFiles_Title", "WARNING: Assets will be overwritten"), LOCTEXT("PackagesDialog_OverwriteFiles_Message", "The following assets will be overwritten. Would you like to continue?"), /*InReadOnly=*/true )
325 Вызывает PackagesDialogModule.AddButton( DRT_Save, LOCTEXT("PackagesDialog_OverwriteFiles_ContinueButton", "Continue"), LOCTEXT("PackagesDialog_OverwriteFiles_ButtonTip", "Continues the export, overwrites any existing assets") )
330 Вызывает PackagesDialogModule.AddButton( DRT_Cancel, LOCTEXT("PackagesDialog_OverwriteFiles_CancelButton", "Cancel"), LOCTEXT("CancelDeleteButtonTip", "Cancel export") )
336 Перебор — for (UPackage* Package : ExistingPackages)
338   Вызывает PackagesDialogModule.AddPackageItem(Package, ECheckBoxState::Checked)
341 Объявляет — const EDialogReturnType UserResponse = PackagesDialogModule.ShowPackagesDialog();
342 Возвращает UserResponse == DRT_Save
```

<a id="sym-313429"></a>

## FPVOutputEntryStats::SetupStats

Plugins/Experimental/ProceduralVegetationEditor/Source/ProceduralVegetationEditor/Private/Exporter/PVExporter.h, строка 40 · prototype

```
void FPVOutputEntryStats::SetupStats(const FManagedArrayCollection & InCollection)
```

[Разбор связанной реализации](symbols-0314.md#sym-313416)

<a id="sym-313430"></a>

## UPVExportEntry::Initialize

Plugins/Experimental/ProceduralVegetationEditor/Source/ProceduralVegetationEditor/Private/Exporter/PVExporter.h, строка 69 · prototype

```
void UPVExportEntry::Initialize(const TSharedPtr<FManagedArrayCollection> & InCollection,const TObjectPtr<UPCGNode> InNode,bool InIsNodeSelected=false,bool InHasFoliage=true)
```

[Разбор связанной реализации](symbols-0314.md#sym-313417)

<a id="sym-313431"></a>

## FPVExporter::FScopedMessages::Error

Plugins/Experimental/ProceduralVegetationEditor/Source/ProceduralVegetationEditor/Private/Exporter/PVExporter.h, строка 81 · prototype

```
TSharedRef<FTokenizedMessage> FPVExporter::FScopedMessages::Error(const FText & ErrorMsg)
```

[Разбор связанной реализации](symbols-0314.md#sym-313418)

<a id="sym-313432"></a>

## FPVExporter::FScopedMessages::Warning

Plugins/Experimental/ProceduralVegetationEditor/Source/ProceduralVegetationEditor/Private/Exporter/PVExporter.h, строка 82 · prototype

```
TSharedRef<FTokenizedMessage> FPVExporter::FScopedMessages::Warning(const FText & ErrorMsg)
```

[Разбор связанной реализации](symbols-0314.md#sym-313419)

<a id="sym-313433"></a>

## FPVExporter::FScopedMessages::Info

Plugins/Experimental/ProceduralVegetationEditor/Source/ProceduralVegetationEditor/Private/Exporter/PVExporter.h, строка 83 · prototype

```
TSharedRef<FTokenizedMessage> FPVExporter::FScopedMessages::Info(const FText & ErrorMsg)
```

[Разбор связанной реализации](symbols-0314.md#sym-313420)

<a id="sym-313434"></a>

## FPVExporter::FScopedMessages::~FScopedMessages

Plugins/Experimental/ProceduralVegetationEditor/Source/ProceduralVegetationEditor/Private/Exporter/PVExporter.h, строка 85 · prototype

```
FPVExporter::FScopedMessages::~FScopedMessages()
```

[Разбор связанной реализации](symbols-0314.md#sym-313422)

<a id="sym-313435"></a>

## FPVExporter::FScopedMessages::ContainsErrors

Plugins/Experimental/ProceduralVegetationEditor/Source/ProceduralVegetationEditor/Private/Exporter/PVExporter.h, строка 88 · prototype

```
bool FPVExporter::FScopedMessages::ContainsErrors() const
```

[Разбор связанной реализации](symbols-0314.md#sym-313421)

<a id="sym-313436"></a>

## FPVExporter::FPVExporter

Plugins/Experimental/ProceduralVegetationEditor/Source/ProceduralVegetationEditor/Private/Exporter/PVExporter.h, строка 94 · prototype

```
FPVExporter::FPVExporter(TObjectPtr<UProceduralVegetation> InProceduralVegetation,const TArray<TObjectPtr<UPVExportEntry>> & InExportEntries)
```

[Разбор связанной реализации](symbols-0314.md#sym-313423)

<a id="sym-313437"></a>

## FPVExporter::Export

Plugins/Experimental/ProceduralVegetationEditor/Source/ProceduralVegetationEditor/Private/Exporter/PVExporter.h, строка 96 · prototype

```
bool FPVExporter::Export()
```

[Разбор связанной реализации](symbols-0314.md#sym-313425)

<a id="sym-313438"></a>

## FPVExporter::ValidateExportEntries

Plugins/Experimental/ProceduralVegetationEditor/Source/ProceduralVegetationEditor/Private/Exporter/PVExporter.h, строка 99 · prototype

```
bool FPVExporter::ValidateExportEntries()
```

[Разбор связанной реализации](symbols-0314.md#sym-313427)

<a id="sym-313439"></a>

## FPVExporter::ShouldOverwriteAssets

Plugins/Experimental/ProceduralVegetationEditor/Source/ProceduralVegetationEditor/Private/Exporter/PVExporter.h, строка 100 · prototype

```
bool FPVExporter::ShouldOverwriteAssets()
```

[Разбор связанной реализации](symbols-0314.md#sym-313428)

<a id="sym-313440"></a>

## PV::Export::Internal::CalculateMeshExportStageWeight

Plugins/Experimental/ProceduralVegetationEditor/Source/ProceduralVegetationEditor/Private/Helpers/PVExportHelper.cpp, строка 89 · function

```
float PV::Export::Internal::CalculateMeshExportStageWeight(EExportMeshStage InStage,bool bIsBuildingNaniteAssemblies,bool bIsExportingSkeletalMesh)
```

AST · строки 89–119

```
91 Выбор ветви — switch (InStage)
93   Ветка EExportMeshStage::InitializingExportMesh
94     Возвращает 1.f
95   Ветка EExportMeshStage::CombiningMeshes
96     Возвращает bIsBuildingNaniteAssemblies ? 0.f : 1.f
97   Ветка EExportMeshStage::CopyingMeshDataToOutputMesh
98     Возвращает 1.f
99   Ветка EExportMeshStage::RecreatingBoneTree
100     Возвращает bIsExportingSkeletalMesh ? 0.2f : 0.f
101   Ветка EExportMeshStage::ComputingBoneWeights
102     Возвращает bIsExportingSkeletalMesh ? 2.f : 0.f
103   Ветка EExportMeshStage::CopyingSkinWeightProfiles
104     Возвращает bIsExportingSkeletalMesh ? 0.1f : 0.f
105   Ветка EExportMeshStage::BuildingNaniteAssemblies
106     Возвращает bIsBuildingNaniteAssemblies ? 3.f : 0.f
107   Ветка EExportMeshStage::ImportingDynamicWind
108     Возвращает bIsExportingSkeletalMesh ? 0.1f : 0.f
109   Ветка EExportMeshStage::BuildingMesh
110     Возвращает bIsBuildingNaniteAssemblies ? 3.f : 4.f
111   Ветка EExportMeshStage::Complete
112     Возвращает 0.5f
113   Ветка default
114     Выходит из ближайшего цикла или switch — break;
117 Вызывает check(false)
118 Возвращает 0.f
```

<a id="sym-313441"></a>

## PV::Export::Internal::CalculateMeshExportProgress

Plugins/Experimental/ProceduralVegetationEditor/Source/ProceduralVegetationEditor/Private/Helpers/PVExportHelper.cpp, строка 121 · function

```
float PV::Export::Internal::CalculateMeshExportProgress(EExportMeshStage InStage,float StageProgress,bool bIsBuildingNaniteAssemblies,bool bIsExportingSkeletalMesh)
```

AST · строки 121–144

```
123 Вызывает ensure(StageProgress >= 0 && StageProgress <= 1.01f)
124 Записывает в StageProgress значение FMath::Clamp(StageProgress, 0.f, 1.f)
126 Объявляет — float TotalWeightSum = 0;
127 Объявляет — float ThisStageWeightSum = 0;
128 Цикл — for (int32 i = 0; i < static_cast<int32>(EExportMeshStage::MAX); ++i)
130   Объявляет — const float StatusWeight = CalculateMeshExportStageWeight(static_cast<EExportMeshStage>(i), bIsBuildingNaniteAssemblies, bIsExportingSkeletalMesh);
131   Обновляет TotalWeightSum операцией += с StatusWeight
132   Если (i < static_cast<int32>(InStage))
134     Обновляет ThisStageWeightSum операцией += с StatusWeight
138 Объявляет — const float ThisStatusWeight = CalculateMeshExportStageWeight(InStage, bIsBuildingNaniteAssemblies, bIsExportingSkeletalMesh);
139 Обновляет ThisStageWeightSum операцией += с ThisStatusWeight * StageProgress
141 Возвращает TotalWeightSum > 0 ? ThisStageWeightSum / TotalWeightSum : 0.f
```

<a id="sym-313442"></a>

## PV::Export::Internal::GetMeshExportStageText

Plugins/Experimental/ProceduralVegetationEditor/Source/ProceduralVegetationEditor/Private/Helpers/PVExportHelper.cpp, строка 146 · function

```
FText PV::Export::Internal::GetMeshExportStageText(EExportMeshStage InStage,bool bIsBuildingNaniteAssemblies,bool bIsExportingSkeletalMesh)
```

AST · строки 146–185

```
148 Выбор ветви — switch (InStage)
150   Ветка EExportMeshStage::InitializingExportMesh
151     Возвращает LOCTEXT("ExportMeshStatus_InitializingExportMesh", "Initializing mesh data")
152   Ветка EExportMeshStage::CombiningMeshes
153     Возвращает LOCTEXT("ExportMeshStatus_CombiningMeshes", "Combining foliage meshes")
154   Ветка EExportMeshStage::CopyingMeshDataToOutputMesh
155     Возвращает LOCTEXT("ExportMeshStatus_CopyingMeshDataToOutputMesh", "Copying mesh data to output mesh")
156   Ветка EExportMeshStage::RecreatingBoneTree
157     Возвращает LOCTEXT("ExportMeshStatus_RecreatingBoneTree", "Recreating bone tree")
158   Ветка EExportMeshStage::ComputingBoneWeights
159     Возвращает LOCTEXT("ExportMeshStatus_ComputingBoneWeights", "Computing bone weights")
160   Ветка EExportMeshStage::CopyingSkinWeightProfiles
161     Возвращает LOCTEXT("ExportMeshStatus_CopyingSkinWeightProfiles", "Copying skin weight profiles")
162   Ветка EExportMeshStage::BuildingNaniteAssemblies
163     Возвращает LOCTEXT("ExportMeshStatus_BuildingNaniteAssemblies", "Building nanite assemblies")
164   Ветка EExportMeshStage::ImportingDynamicWind
165     Возвращает LOCTEXT("ExportMeshStatus_ImportingDynamicWind", "Importing dynamic wind")
166   Ветка EExportMeshStage::BuildingMesh
168     Если (!bIsBuildingNaniteAssemblies)
170       Возвращает LOCTEXT("ExportMeshStatus_BuildingMesh_Slow", "Building mesh (this might take a while)")
172     Иначе
174       Возвращает LOCTEXT("ExportMeshStatus_BuildingMesh", "Building mesh")
177   Ветка EExportMeshStage::Complete
178     Возвращает LOCTEXT("ExportMeshStatus_Complete", "Complete")
179   Ветка default
180     Выходит из ближайшего цикла или switch — break;
183 Вызывает check(false)
184 Возвращает FText::FromString("Error")
```

<a id="sym-313443"></a>

## PV::Export::Internal::CleanupPackages

Plugins/Experimental/ProceduralVegetationEditor/Source/ProceduralVegetationEditor/Private/Helpers/PVExportHelper.cpp, строка 187 · function

```
void PV::Export::Internal::CleanupPackages(const TArray<UPackage * > & Packages)
```

AST · строки 187–217

```
189 Объявляет — TArray<UPackage*> PackagesToReload;
190 Вызывает PackagesToReload.Reserve(Packages.Num())
192 Объявляет — TArray<UObject*> ObjectsToDelete;
193 Вызывает ObjectsToDelete.Reserve(Packages.Num())
195 Перебор — for (UPackage* Package : Packages)
197   Если (Package->HasAnyPackageFlags(PKG_InMemoryOnly))
199     Вызывает ObjectsToDelete.Add(Package->FindAssetInPackage())
201   Иначе
203     Вызывает PackagesToReload.Add(Package)
207 Если (PackagesToReload.Num() > 0)
209   Объявляет — FText UnloadError;
210   Вызывает UPackageTools::ReloadPackages(PackagesToReload, UnloadError, EReloadPackagesInteractionMode::AssumePositive)
213 Если (ObjectsToDelete.Num() > 0)
215   Вызывает ObjectTools::ForceDeleteObjects(ObjectsToDelete, false)
```

<a id="sym-313444"></a>

## PV::Export::Internal::GetValidAssetPath

Plugins/Experimental/ProceduralVegetationEditor/Source/ProceduralVegetationEditor/Private/Helpers/PVExportHelper.cpp, строка 227 · function

```
EGetValidAssetPathResult PV::Export::Internal::GetValidAssetPath(EPVAssetReplacePolicy AssetReplacePolicy,UClass * AssetClass,FString & InOutPackageName,FString & InOutAssetName)
```

AST · строки 227–252

```
229 Если (!FPackageName::IsValidTextForLongPackageName(InOutPackageName))
231   Возвращает EGetValidAssetPathResult::InvalidPath
234 Если (FindPackage(nullptr, *InOutPackageName) != nullptr || FPackageName::DoesPackageExist(InOutPackageName))
236   Если (AssetReplacePolicy == EPVAssetReplacePolicy::Append)
238     Вызывает IAssetTools::Get().CreateUniqueAssetName(InOutPackageName, TEXT(""), InOutPackageName, InOutAssetName)
240   Иначе
240     Если (AssetReplacePolicy == EPVAssetReplacePolicy::Ignore)
242       Возвращает EGetValidAssetPathResult::SkipAsset
246 Если (Utilities::DoesConflictingPackageExist(InOutPackageName, AssetClass))
248   Возвращает EGetValidAssetPathResult::ConflictingPackageExist
251 Возвращает EGetValidAssetPathResult::Success
```

<a id="sym-313445"></a>

## PV::Export::Internal::CreateAssetPackage

Plugins/Experimental/ProceduralVegetationEditor/Source/ProceduralVegetationEditor/Private/Helpers/PVExportHelper.cpp, строка 254 · function

```
UPackage * PV::Export::Internal::CreateAssetPackage(const FString & LongPackageName)
```

AST · строки 254–272

```
256 Объявляет — UPackage* Package = LoadPackage(nullptr, *LongPackageName, LOAD_None);
258 Если (Package == nullptr)
260   Записывает в Package значение CreatePackage(*LongPackageName)
266 Если (!FPackageName::DoesPackageExist(LongPackageName))
268   Вызывает Package->SetPackageFlags(PKG_NewlyCreated)
271 Возвращает Package
```

<a id="sym-313446"></a>

## PV::Export::Internal::IsEngineContentPath

Plugins/Experimental/ProceduralVegetationEditor/Source/ProceduralVegetationEditor/Private/Helpers/PVExportHelper.cpp, строка 274 · function

```
bool PV::Export::Internal::IsEngineContentPath(const FString & InPackageOrObjectPath)
```

AST · строки 274–277

```
276 Возвращает InPackageOrObjectPath.StartsWith(TEXT("/Engine/"))
```

<a id="sym-313447"></a>

## PV::Export::Internal::ResolveGeneratedMeshParentPath

Plugins/Experimental/ProceduralVegetationEditor/Source/ProceduralVegetationEditor/Private/Helpers/PVExportHelper.cpp, строка 287 · function

```
FString PV::Export::Internal::ResolveGeneratedMeshParentPath(const FString & FoliageInstancePackagePath,const FString & ExportMeshPackageName)
```

AST · строки 287–305

```
291 Объявляет — const FString LongFoliagePackagePath = FPackageName::GetLongPackagePath(FoliageInstancePackagePath);
293 Если (!IsEngineContentPath(FoliageInstancePackagePath))
295   Возвращает LongFoliagePackagePath
298 Объявляет — const FString ExportParent = FPackageName::GetLongPackagePath(ExportMeshPackageName);
299 Объявляет — const FString ExportShortName = FPackageName::GetShortName(ExportMeshPackageName);
301 Объявляет — FString RelativeEngineDir = LongFoliagePackagePath;
302 Вызывает RelativeEngineDir.RemoveFromStart(TEXT("/"))
304 Возвращает FPaths::Combine(ExportParent, ExportShortName + TEXT("_NaniteParts"), RelativeEngineDir)
```

<a id="sym-313448"></a>

## PV::Export::Internal::DeletePackage

Plugins/Experimental/ProceduralVegetationEditor/Source/ProceduralVegetationEditor/Private/Helpers/PVExportHelper.cpp, строка 307 · function

```
void PV::Export::Internal::DeletePackage(UPackage * InPackage)
```

AST · строки 307–316

```
309 Объявляет — TArray<UObject*> PackageObjects;
310 Вызывает GetObjectsWithPackage(InPackage, PackageObjects, EGetObjectsFlags::None)
311 Перебор — for (UObject* ExistingObject : PackageObjects)
313   Вызывает ExistingObject->MarkAsGarbage()
314   Вызывает IAssetRegistry::Get()->AssetDeleted(ExistingObject)
```

<a id="sym-313449"></a>

## PV::Export::Internal::ReplaceAssetInPackage

Plugins/Experimental/ProceduralVegetationEditor/Source/ProceduralVegetationEditor/Private/Helpers/PVExportHelper.cpp, строка 318 · function

```
void PV::Export::Internal::ReplaceAssetInPackage(const TObjectPtr<UObject> & NewObject)
```

AST · строки 318–379

```
320 Объявляет — UPackage* Package = NewObject->GetPackage();
322 Объявляет — const FString ObjectName = FPackageName::GetShortName(Package->GetName());
323 Объявляет — TArray<UObject*> PackageObjects;
324 Вызывает GetObjectsWithPackage(Package, PackageObjects, EGetObjectsFlags::None)
325 Записывает в PackageObjects значение PackageObjects.FilterByPredicate( [&](UObject* Object) { return Object != NewObject; } )
331 Перебор — for (UObject* ExistingObject : PackageObjects)
342   Если (GEditor)
344     Вызывает GEditor->GetSelectedObjects()->Deselect(ExistingObject)
346     Если (UAssetEditorSubsystem* AssetEditorSubsystem = GEditor->GetEditorSubsystem<UAssetEditorSubsystem>())
348       Вызывает AssetEditorSubsystem->CloseAllEditorsForAsset(ExistingObject)
355   Если (ExistingObject->IsA(NewObject->GetClass()))
357     Объявляет — TArray<UObject*> ObjectsToReplace = { ExistingObject };
358     Вызывает ObjectTools::ForceReplaceReferences(NewObject, ObjectsToReplace)
361   Вызывает ExistingObject->MarkPackageDirty()
362   Вызывает IAssetRegistry::Get()->AssetDeleted(ExistingObject)
363   Вызывает ExistingObject->ClearFlags(RF_Standalone | RF_Public)
366   Объявляет — const FString NewName = MakeUniqueObjectName(GetTransientPackage(), ExistingObject->GetClass(), *(ExistingObject->GetName() + "_DEADOBJECT")).ToString();
367   Вызывает ExistingObject->Rename(*NewName, GetTransientPackage(), REN_DontCreateRedirectors | REN_DoNotDirty | REN_NonTransactional)
368   Вызывает ExistingObject->MarkAsGarbage()
371 Вызывает NewObject->Rename(*ObjectName, Package, REN_DontCreateRedirectors | REN_DoNotDirty | REN_NonTransactional)
375 Если (!Package->HasAnyPackageFlags(PKG_NewlyCreated))
377   Вызывает IAssetRegistry::Get()->AssetCreated(NewObject)
```

<a id="sym-313450"></a>

## PV::Export::Internal::ReplaceAssetInPackage::__anon5307dad20102

Plugins/Experimental/ProceduralVegetationEditor/Source/ProceduralVegetationEditor/Private/Helpers/PVExportHelper.cpp, строка 327 · function

```
PV::Export::Internal::ReplaceAssetInPackage::__anon5307dad20102(UObject* Object)
```

Лямбда AST · строки 327–329

```
326 Захват лямбды — [&]
328 Возвращает Object != NewObject
```

<a id="sym-313451"></a>

## PV::Export::Internal::CollectionToDynamicMesh

Plugins/Experimental/ProceduralVegetationEditor/Source/ProceduralVegetationEditor/Private/Helpers/PVExportHelper.cpp, строка 381 · function

```
TObjectPtr<UDynamicMesh> PV::Export::Internal::CollectionToDynamicMesh(const FManagedArrayCollection & Collection)
```

AST · строки 381–417

```
383 Вызывает TRACE_CPUPROFILER_EVENT_SCOPE(PV::Export::CollectionToDynamicMesh)
385 Объявляет — TObjectPtr<UDynamicMesh> NewMesh = NewObject<UDynamicMesh>();
386 Если (Collection.NumElements(FGeometryCollection::TransformGroup) == 0)
388   Возвращает NewMesh
391 Объявляет — const TUniquePtr<FGeometryCollection> GeomCollection = TUniquePtr<FGeometryCollection>(Collection.NewCopy<FGeometryCollection>());
392 Если (!GeomCollection.IsValid())
394   Возвращает NewMesh
397 Объявляет — const TManagedArray<FTransform3f>& BoneTransforms = Collection.GetAttribute<FTransform3f>( "Transform", FGeometryCollection::TransformGroup);
400 Объявляет — TArray<int32> TransformIndices;
401 Вызывает TransformIndices.AddUninitialized(BoneTransforms.Num())
403 Объявляет — int32 Idx = 0;
404 Перебор — for (int32& TransformIdx : TransformIndices)
406   Записывает в TransformIdx значение Idx++
409 Объявляет — constexpr bool bCenterPivot = false;
410 Объявляет — FTransform TransformOut;
411 Объявляет — FDynamicMesh3 CombinedMesh;
412 Вызывает ConvertGeometryCollectionToDynamicMesh(CombinedMesh, TransformOut, bCenterPivot, *GeomCollection, false, BoneTransforms.GetConstArray(), true, TransformIndices)
414 Вызывает NewMesh->SetMesh(CombinedMesh)
416 Возвращает NewMesh
```

<a id="sym-313452"></a>

## PV::Export::Internal::IsNaniteSupported

Plugins/Experimental/ProceduralVegetationEditor/Source/ProceduralVegetationEditor/Private/Helpers/PVExportHelper.cpp, строка 419 · function

```
bool PV::Export::Internal::IsNaniteSupported()
```

Возвращает результат DoesPlatformSupportNanite с аргументами GMaxRHIShaderPlatform. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 419–422

```
421 Возвращает DoesPlatformSupportNanite(GMaxRHIShaderPlatform)
```

<a id="sym-313453"></a>

## PV::Export::Internal::GetCopyMeshToAssetOptions

Plugins/Experimental/ProceduralVegetationEditor/Source/ProceduralVegetationEditor/Private/Helpers/PVExportHelper.cpp, строка 424 · function

```
FGeometryScriptCopyMeshToAssetOptions PV::Export::Internal::GetCopyMeshToAssetOptions(const TArray<TObjectPtr<UMaterialInterface>> & InMaterials,const FMeshNaniteSettings & InNaniteSettings,const ENaniteShapePreservation InShapePreservation)
```

AST · строки 424–439

```
426 Объявляет — FGeometryScriptCopyMeshToAssetOptions Options;
427 Записывает в Options.bEmitTransaction значение false
428 Записывает в Options.bDeferMeshPostEditChange значение true
429 Записывает в Options.bEnableRecomputeTangents значение false
430 Записывает в Options.bReplaceMaterials значение true
431 Записывает в Options.NewMaterials значение InMaterials
433 Записывает в Options.NewNaniteSettings значение InNaniteSettings
434 Записывает в Options.NewNaniteSettings.bEnabled значение IsNaniteSupported()
435 Записывает в Options.NewNaniteSettings.ShapePreservation значение InShapePreservation
436 Записывает в Options.bApplyNaniteSettings значение true
438 Возвращает Options
```

<a id="sym-313454"></a>

## PV::Export::Internal::GetFoliageName

Plugins/Experimental/ProceduralVegetationEditor/Source/ProceduralVegetationEditor/Private/Helpers/PVExportHelper.cpp, строка 441 · function

```
FString PV::Export::Internal::GetFoliageName(const Facades::FFoliageFacade & FoliageFacade,int32 Id)
```

AST · строки 441–448

```
443 Объявляет — Facades::FFoliageEntryData Data = FoliageFacade.GetFoliageEntry(Id);
445 Объявляет — FPVFoliageInfo Info = FoliageFacade.GetFoliageInfo(Data.NameId);
447 Возвращает Info.Mesh.ToString()
```

<a id="sym-313455"></a>

## PV::Export::Internal::GetMaterialsFromCollection

Plugins/Experimental/ProceduralVegetationEditor/Source/ProceduralVegetationEditor/Private/Helpers/PVExportHelper.cpp, строка 450 · function

```
TArray<TObjectPtr<UMaterialInterface>> PV::Export::Internal::GetMaterialsFromCollection(const FManagedArrayCollection & Collection)
```

AST · строки 450–464

```
452 Вызывает TRACE_CPUPROFILER_EVENT_SCOPE(PV::Export::GetMaterialsFromCollection)
454 Объявляет — TArray<TObjectPtr<UMaterialInterface>> Materials;
455 Если (Collection.HasAttribute("MaterialPath", FGeometryCollection::MaterialGroup))
457   Объявляет — const TManagedArray<FString>& MaterialPaths = Collection.GetAttribute<FString>("MaterialPath", FGeometryCollection::MaterialGroup);
458   Перебор — for (const FString& Path : MaterialPaths)
460     Вызывает Materials.Add(LoadObject<UMaterialInterface>(nullptr, *Path, {}, LOAD_NoWarn | LOAD_Quiet))
463 Возвращает Materials
```

<a id="sym-313456"></a>

## PV::Export::Internal::SkeletalMeshToDynamicMesh

Plugins/Experimental/ProceduralVegetationEditor/Source/ProceduralVegetationEditor/Private/Helpers/PVExportHelper.cpp, строка 466 · function

```
bool PV::Export::Internal::SkeletalMeshToDynamicMesh(const USkeletalMesh * SkeletalMesh,const int32 LodIndex,FDynamicMesh3 & ToDynamicMesh)
```

AST · строки 466–484

```
468 Вызывает TRACE_CPUPROFILER_EVENT_SCOPE(PV::Export::SkeletalMeshToDynamicMesh)
470 Если (SkeletalMesh->HasMeshDescription(LodIndex))
472   Объявляет — const FMeshDescription* SourceMesh = SkeletalMesh->GetMeshDescription(LodIndex);
473   Если (!SourceMesh)
475     Возвращает false
478   Объявляет — FMeshDescriptionToDynamicMesh Converter;
479   Вызывает Converter.Convert(SourceMesh, ToDynamicMesh, true)
480   Возвращает true
483 Возвращает false
```

<a id="sym-313457"></a>

## PV::Export::Internal::CombineMeshInstancesToDynamicMesh

Plugins/Experimental/ProceduralVegetationEditor/Source/ProceduralVegetationEditor/Private/Helpers/PVExportHelper.cpp, строка 486 · function

```
bool PV::Export::Internal::CombineMeshInstancesToDynamicMesh(const FManagedArrayCollection & Collection,UDynamicMesh * DynamicMesh,TArray<TObjectPtr<UMaterialInterface>> & Materials,const FMeshInstanceCombined & OnMeshInstanceCombined,const TFunction<bool (float)> & OnProgressUpdated)
```

AST · строки 486–728

```
494 Вызывает TRACE_CPUPROFILER_EVENT_SCOPE(PV::Export::CombineMeshInstancesToDynamicMesh)
496 Объявляет — const Facades::FFoliageFacade FoliageFacade(Collection);
497 Объявляет — const int32 NumInstances = FoliageFacade.NumFoliageEntries();
498 Объявляет — const int32 NumFoliageNames = FoliageFacade.NumFoliageInfo();
500 Если (NumInstances == 0 || NumFoliageNames == 0)
502   Возвращает true
505 Операция — struct FConvertFoliageToDynamicMeshResult { FString FoliageName; FDynamicMesh3 OutDynamicMesh; TArray<UMaterialInterface*> OutMaterials; FString OutMeshPath; bool bSuccess = true; }
514 Объявляет — TArray<FConvertFoliageToDynamicMeshResult> ConvertFoliageToDynamicMeshResults;
515 Объявляет — TMap<FString, int32> FoliageNameToDynamicMeshResult;
517 Вызывает TRACE_CPUPROFILER_EVENT_SCOPE(ConvertFoliageToDynamicMeshes)
519 Вызывает ConvertFoliageToDynamicMeshResults.Reserve(NumFoliageNames)
520 Вызывает FoliageNameToDynamicMeshResult.Reserve(NumFoliageNames)
522 Цикл — for (int32 FoliageNameIndex = 0; FoliageNameIndex < NumFoliageNames; ++FoliageNameIndex)
524   Объявляет — FPVFoliageInfo Info = FoliageFacade.GetFoliageInfo(FoliageNameIndex);
525   Объявляет — const FString FoliageName = Info.Mesh.ToString();
527   Если (FoliageName.IsEmpty())
529     Переходит к следующей итерации — continue;
532   Если (FoliageNameToDynamicMeshResult.Contains(FoliageName))
534     Вызывает UE_LOGF(LogProceduralVegetationEditor, Warning, "Duplicate foliage name %ls in foliage facade", *FoliageName)
535     Переходит к следующей итерации — continue;
538   Объявляет — FConvertFoliageToDynamicMeshResult& Result = ConvertFoliageToDynamicMeshResults.AddDefaulted_GetRef();
539   Записывает в Result.FoliageName значение FoliageName
541   Вызывает FoliageNameToDynamicMeshResult.Add(FoliageName, ConvertFoliageToDynamicMeshResults.Num() - 1)
544 Вызывает ParallelFor(ConvertFoliageToDynamicMeshResults.Num(), [&ConvertFoliageToDynamicMeshResults](int32 Index) { FConvertFoliageToDynamicMeshResult& Result = ConvertFoliageToDynamicMeshResults[Index]; const FString& FoliageName = Result.FoliageName; if (const TObjectPtr<UStaticMesh> StaticMesh = LoadObject<UStaticMesh>(nullptr, *FoliageName, {}, LOAD_NoWarn | LOAD_Quiet)) { FText OutErrorMessage; UE::Conversion::FStaticMeshConversionOptions Options; if (!StaticMeshToDynamicMesh(StaticMesh, Result.OutDynamicMesh, OutErrorMessage, Options)) { Result.bSuccess = false; return; } for (auto Material : StaticMesh->GetStaticMaterials()) { Result.OutMaterials.Add(Material.MaterialInterface); } Result.OutMeshPath = StaticMesh->GetFullName(); } else if (const TObjectPtr<USkeletalMesh> SkeletalMesh = LoadObject<USkeletalMesh>(nullptr, *FoliageName, {}, LOAD_NoWarn | LOAD_Quiet)) { if (!SkeletalMeshToDynamicMesh(SkeletalMesh, 0, Result.OutDynamicMesh)) { Result.bSuccess = false; return; } for (auto Material : SkeletalMesh->GetMaterials()) { Result.OutMaterials.Add(Material.MaterialInterface); } Result.OutDynamicMesh.Attributes()->RemoveAttribute("BoneIndex"); Result.OutDynamicMesh.Attributes()->RemoveAttribute("BoneParentIndex"); Result.OutMeshPath = SkeletalMesh->GetFullName(); } else { Result.bSuccess = false; } })
591 Вызывает TRACE_CPUPROFILER_EVENT_SCOPE(RemapMaterials)
593 Объявляет — TSet<UMaterialInterface*> UniqueMaterials;
594 Вызывает UniqueMaterials.Reserve(ConvertFoliageToDynamicMeshResults.Num() * 2)
595 Перебор — for (const FConvertFoliageToDynamicMeshResult& Result : ConvertFoliageToDynamicMeshResults)
597   Вызывает UniqueMaterials.Append(Result.OutMaterials)
600 Перебор — for (UMaterialInterface* Material : UniqueMaterials)
602   Вызывает Materials.AddUnique(Material)
605 Перебор — for (FConvertFoliageToDynamicMeshResult& Result : ConvertFoliageToDynamicMeshResults)
607   Если (Result.bSuccess == false)
609     Переходит к следующей итерации — continue;
612   Объявляет — UE::Geometry::FDynamicMeshMaterialAttribute* MaterialIDs = Result.OutDynamicMesh.Attributes()->GetMaterialID();
613   Если (!MaterialIDs)
615     Переходит к следующей итерации — continue;
618   Перебор — for (int32 Tid : Result.OutDynamicMesh.TriangleIndicesItr())
620     Объявляет — const int32 MaterialID = MaterialIDs->GetValue(Tid);
621     Если (MaterialID == INDEX_NONE)
623       Переходит к следующей итерации — continue;
626     Вызывает check(Result.OutMaterials.IsValidIndex(MaterialID))
628     Объявляет — const int32 NewMaterialID = Materials.Find(Result.OutMaterials[MaterialID]);
629     Вызывает check(NewMaterialID != INDEX_NONE)
631     Вызывает MaterialIDs->SetValue(Tid, NewMaterialID)
637 Объявляет — const float ConvertToDynamicMeshProgress = 0.1f;
638 Если (!OnProgressUpdated(ConvertToDynamicMeshProgress))
640   Возвращает false
643 Операция — struct FGenerateDynamicMeshesResult { FDynamicMesh3 DynamicMesh; int32 ConvertToDynamicMeshResultIndex; }
649 Объявляет — TArray<FGenerateDynamicMeshesResult> GenerateDynamicMeshesResults;
651 Вызывает TRACE_CPUPROFILER_EVENT_SCOPE(GenerateDynamicMeshInstances)
653 Вызывает GenerateDynamicMeshesResults.SetNum(NumInstances)
654 Вызывает ParallelFor(NumInstances, [ &GenerateDynamicMeshesResults, &FoliageFacade, &FoliageNameToDynamicMeshResult, &ConvertFoliageToDynamicMeshResults ](int32 Index) { const FString FoliageName = GetFoliageName(FoliageFacade, Index); const int32* PrevResultIndex = FoliageNameToDynamicMeshResult.Find(FoliageName); if (PrevResultIndex == nullptr) { return; } FConvertFoliageToDynamicMeshResult& ConvertFoliageToDynamicMeshResult = ConvertFoliageToDynamicMeshResults[*PrevResultIndex]; if (!ConvertFoliageToDynamicMeshResult.bSuccess) { return; } if (FMath::Abs(FoliageFacade.GetFoliageEntry(Index).Scale) <= UE_KINDA_SMALL_NUMBER) { return; } FGenerateDynamicMeshesResult& Result = GenerateDynamicMeshesResults[Index]; Result.DynamicMesh = ConvertFoliageToDynamicMeshResult.OutDynamicMesh; Result.ConvertToDynamicMeshResultIndex = *PrevResultIndex; const int32 FoliageParentBoneID = FoliageFacade.GetParentBoneID(Index); UE::Geometry::FDynamicMeshAttributeSet* MeshAttributes = Result.DynamicMesh.Attributes(); UE::Geometry::FDynamicMeshBoneParentIndexAttribute* BoneParentIndices = MeshAttributes->GetBoneParentIndices(); if (FoliageParentBoneID != INDEX_NONE && BoneParentIndices != nullptr) { // Reparent root bone according to the instanced transform BoneParentIndices->SetValue(0, FoliageParentBoneID); } const FTransform Transform = FoliageFacade.GetFoliageTransform(Index); MeshTransforms::ApplyTransform(Result.DynamicMesh, Transform, true); })
698 Объявляет — bool bWasCanceled = false;
699 Вызывает DynamicMesh->EditMesh([&](FDynamicMesh3& Mesh) { TRACE_CPUPROFILER_EVENT_SCOPE(AppendDynamicMeshes); for (int32 i = 0; i < GenerateDynamicMeshesResults.Num(); ++i) { const FGenerateDynamicMeshesResult& GenerateDynamicMeshesResult = GenerateDynamicMeshesResults[i]; const FDynamicMesh3& MeshToAppend = GenerateDynamicMeshesResult.DynamicMesh; if (MeshToAppend.VertexCount() == 0) { continue; } const int32 VertexStart = Mesh.VertexCount(); Mesh.AppendWithOffsets(MeshToAppend); const FConvertFoliageToDynamicMeshResult& ConvertFoliageToDynamicMeshResult = ConvertFoliageToDynamicMeshResults[GenerateDynamicMeshesResult.ConvertToDynamicMeshResultIndex]; OnMeshInstanceCombined(ConvertFoliageToDynamicMeshResult.OutMeshPath, i, VertexStart, Mesh.VertexCount()); const float CombineMeshesProgress = ConvertToDynamicMeshProgress + i / (float)NumInstances * (1.f - ConvertToDynamicMeshProgress); if (!OnProgressUpdated(CombineMeshesProgress)) { bWasCanceled = true; return; } } })
727 Возвращает !bWasCanceled
```

<a id="sym-313458"></a>

## PV::Export::Internal::CombineMeshInstancesToDynamicMesh::__anon5307dad20202

Plugins/Experimental/ProceduralVegetationEditor/Source/ProceduralVegetationEditor/Private/Helpers/PVExportHelper.cpp, строка 545 · function

```
PV::Export::Internal::CombineMeshInstancesToDynamicMesh::__anon5307dad20202(int32 Index)
```

Лямбда AST · строки 545–588

```
544 Захват лямбды — [&ConvertFoliageToDynamicMeshResults]
546 Объявляет — FConvertFoliageToDynamicMeshResult& Result = ConvertFoliageToDynamicMeshResults[Index];
548 Объявляет — const FString& FoliageName = Result.FoliageName;
550 Если (const TObjectPtr<UStaticMesh> StaticMesh = LoadObject<UStaticMesh>(nullptr, *FoliageName, {}, LOAD_NoWarn | LOAD_Quiet))
552   Объявляет — FText OutErrorMessage;
553   Объявляет — UE::Conversion::FStaticMeshConversionOptions Options;
554   Если (!StaticMeshToDynamicMesh(StaticMesh, Result.OutDynamicMesh, OutErrorMessage, Options))
556     Записывает в Result.bSuccess значение false
557     Завершает вызов без значения
560   Перебор — for (auto Material : StaticMesh->GetStaticMaterials())
562     Вызывает Result.OutMaterials.Add(Material.MaterialInterface)
565   Записывает в Result.OutMeshPath значение StaticMesh->GetFullName()
567 Иначе
567   Если (const TObjectPtr<USkeletalMesh> SkeletalMesh = LoadObject<USkeletalMesh>(nullptr, *FoliageName, {}, LOAD_NoWarn | LOAD_Quiet))
569     Если (!SkeletalMeshToDynamicMesh(SkeletalMesh, 0, Result.OutDynamicMesh))
571       Записывает в Result.bSuccess значение false
572       Завершает вызов без значения
575     Перебор — for (auto Material : SkeletalMesh->GetMaterials())
577       Вызывает Result.OutMaterials.Add(Material.MaterialInterface)
580     Вызывает Result.OutDynamicMesh.Attributes()->RemoveAttribute("BoneIndex")
581     Вызывает Result.OutDynamicMesh.Attributes()->RemoveAttribute("BoneParentIndex")
582     Записывает в Result.OutMeshPath значение SkeletalMesh->GetFullName()
584   Иначе
586     Записывает в Result.bSuccess значение false
```

<a id="sym-313459"></a>

## PV::Export::Internal::CombineMeshInstancesToDynamicMesh::__anon5307dad20302

Plugins/Experimental/ProceduralVegetationEditor/Source/ProceduralVegetationEditor/Private/Helpers/PVExportHelper.cpp, строка 660 · function

```
PV::Export::Internal::CombineMeshInstancesToDynamicMesh::__anon5307dad20302(int32 Index)
```

Лямбда AST · строки 660–695

```
654 Захват лямбды — [ &GenerateDynamicMeshesResults, &FoliageFacade, &FoliageNameToDynamicMeshResult, &ConvertFoliageToDynamicMeshResults ]
661 Объявляет — const FString FoliageName = GetFoliageName(FoliageFacade, Index);
663 Объявляет — const int32* PrevResultIndex = FoliageNameToDynamicMeshResult.Find(FoliageName);
664 Если (PrevResultIndex == nullptr)
666   Завершает вызов без значения
669 Объявляет — FConvertFoliageToDynamicMeshResult& ConvertFoliageToDynamicMeshResult = ConvertFoliageToDynamicMeshResults[*PrevResultIndex];
670 Если (!ConvertFoliageToDynamicMeshResult.bSuccess)
672   Завершает вызов без значения
675 Если (FMath::Abs(FoliageFacade.GetFoliageEntry(Index).Scale) <= UE_KINDA_SMALL_NUMBER)
677   Завершает вызов без значения
680 Объявляет — FGenerateDynamicMeshesResult& Result = GenerateDynamicMeshesResults[Index];
681 Записывает в Result.DynamicMesh значение ConvertFoliageToDynamicMeshResult.OutDynamicMesh
682 Записывает в Result.ConvertToDynamicMeshResultIndex значение *PrevResultIndex
684 Объявляет — const int32 FoliageParentBoneID = FoliageFacade.GetParentBoneID(Index);
685 Объявляет — UE::Geometry::FDynamicMeshAttributeSet* MeshAttributes = Result.DynamicMesh.Attributes();
686 Объявляет — UE::Geometry::FDynamicMeshBoneParentIndexAttribute* BoneParentIndices = MeshAttributes->GetBoneParentIndices();
687 Если (FoliageParentBoneID != INDEX_NONE && BoneParentIndices != nullptr)
690   Вызывает BoneParentIndices->SetValue(0, FoliageParentBoneID)
693 Объявляет — const FTransform Transform = FoliageFacade.GetFoliageTransform(Index);
694 Вызывает MeshTransforms::ApplyTransform(Result.DynamicMesh, Transform, true)
```

<a id="sym-313460"></a>

## PV::Export::Internal::CombineMeshInstancesToDynamicMesh::__anon5307dad20402

Plugins/Experimental/ProceduralVegetationEditor/Source/ProceduralVegetationEditor/Private/Helpers/PVExportHelper.cpp, строка 700 · function

```
PV::Export::Internal::CombineMeshInstancesToDynamicMesh::__anon5307dad20402(FDynamicMesh3& Mesh)
```

Лямбда AST · строки 700–725

```
699 Захват лямбды — [&]
701 Вызывает TRACE_CPUPROFILER_EVENT_SCOPE(AppendDynamicMeshes)
703 Цикл — for (int32 i = 0; i < GenerateDynamicMeshesResults.Num(); ++i)
705   Объявляет — const FGenerateDynamicMeshesResult& GenerateDynamicMeshesResult = GenerateDynamicMeshesResults[i];
706   Объявляет — const FDynamicMesh3& MeshToAppend = GenerateDynamicMeshesResult.DynamicMesh;
707   Если (MeshToAppend.VertexCount() == 0)
709     Переходит к следующей итерации — continue;
712   Объявляет — const int32 VertexStart = Mesh.VertexCount();
713   Вызывает Mesh.AppendWithOffsets(MeshToAppend)
715   Объявляет — const FConvertFoliageToDynamicMeshResult& ConvertFoliageToDynamicMeshResult = ConvertFoliageToDynamicMeshResults[GenerateDynamicMeshesResult.ConvertToDynamicMeshResultIndex];
716   Вызывает OnMeshInstanceCombined(ConvertFoliageToDynamicMeshResult.OutMeshPath, i, VertexStart, Mesh.VertexCount())
718   Объявляет — const float CombineMeshesProgress = ConvertToDynamicMeshProgress + i / (float)NumInstances * (1.f - ConvertToDynamicMeshProgress);
719   Если (!OnProgressUpdated(CombineMeshesProgress))
721     Записывает в bWasCanceled значение true
722     Завершает вызов без значения
```

<a id="sym-313461"></a>

## PV::Export::Internal::ContainsFoliageName

Plugins/Experimental/ProceduralVegetationEditor/Source/ProceduralVegetationEditor/Private/Helpers/PVExportHelper.cpp, строка 730 · function

```
bool PV::Export::Internal::ContainsFoliageName(const Facades::FFoliageFacade & FoliageFacade,const FString & InFoliageName)
```

AST · строки 730–744

```
732 Объявляет — int32 NumInstances = FoliageFacade.NumFoliageEntries();
734 Цикл — for(int32 Id = 0; Id < NumInstances; Id++)
736   Объявляет — FString FoliageName = GetFoliageName(FoliageFacade, Id);
737   Если (FoliageName == InFoliageName)
739     Возвращает true
743 Возвращает false
```

<a id="sym-313462"></a>

## PV::Export::Internal::GetUsedFoliage

Plugins/Experimental/ProceduralVegetationEditor/Source/ProceduralVegetationEditor/Private/Helpers/PVExportHelper.cpp, строка 746 · function

```
TArray<FString> PV::Export::Internal::GetUsedFoliage(const Facades::FFoliageFacade & FoliageFacade)
```

AST · строки 746–763

```
748 Объявляет — TArray<FString> OutFoliageNames;
749 Вызывает OutFoliageNames.Reserve(FoliageFacade.NumFoliageInfo())
751 Цикл — for(int32 FoliageNameIndex = 0; FoliageNameIndex < FoliageFacade.NumFoliageInfo(); ++FoliageNameIndex)
753   Объявляет — FPVFoliageInfo Info = FoliageFacade.GetFoliageInfo(FoliageNameIndex);
754   Объявляет — FString FoliageName = Info.Mesh.ToString();
756   Если (ContainsFoliageName(FoliageFacade, FoliageName))
758     Вызывает OutFoliageNames.Add(FoliageName)
762 Возвращает OutFoliageNames
```

<a id="sym-313463"></a>

## PV::Export::Internal::BuildNaniteAssemblyData

Plugins/Experimental/ProceduralVegetationEditor/Source/ProceduralVegetationEditor/Private/Helpers/PVExportHelper.cpp, строка 765 · function

```
void PV::Export::Internal::BuildNaniteAssemblyData(const FManagedArrayCollection & Collection,UStaticMesh * StaticMesh,TArray<UPackage * > & OutModifiedPackages)
```

AST · строки 765–903

```
771 Вызывает TRACE_CPUPROFILER_EVENT_SCOPE(PV::Export::BuildNaniteAssemblyData_StaticMesh)
774 Объявляет — FNaniteAssemblyDataBuilder AssemblyBuilder;
775 Перебор — for (const FStaticMaterial& Material : StaticMesh->GetStaticMaterials())
777   Вызывает AssemblyBuilder.AddMaterialSlot(Material.MaterialInterface)
780 Объявляет — const Facades::FFoliageFacade FoliageFacade(Collection);
781 Объявляет — const TArray<FString> UsedFoliage = GetUsedFoliage(FoliageFacade);
783 Объявляет — TMap<FString, int32> MeshNamePartMap;
784 Вызывает MeshNamePartMap.Reserve(UsedFoliage.Num())
785 Объявляет — TMap<FString, TArray<TObjectPtr<UMaterialInterface>>> MeshMaterialsMap;
786 Вызывает MeshMaterialsMap.Reserve(UsedFoliage.Num() * 2)
788 Объявляет — const auto AddStaticMeshToAssembly = [&](const FString& FoliageInstanceObjectPath, TObjectPtr<UStaticMesh> InStaticMesh) { const int32 PartIndex = AssemblyBuilder.FindOrAddPart(InStaticMesh.GetPath()); MeshNamePartMap.FindOrAdd(FoliageInstanceObjectPath) = PartIndex; TArray<TObjectPtr<UMaterialInterface>>& MeshMaterials = MeshMaterialsMap.FindOrAdd(FoliageInstanceObjectPath); for (const FStaticMaterial& Material : InStaticMesh->GetStaticMaterials()) { MeshMaterials.AddUnique(Material.MaterialInterface); } };
800 Перебор — for (const FString& FoliageInstanceObjectPath : UsedFoliage)
802   Если (FoliageInstanceObjectPath.IsEmpty())
804     Переходит к следующей итерации — continue;
807   Объявляет — TObjectPtr<UStaticMesh> PartStaticMesh = LoadObject<UStaticMesh>(nullptr, *FoliageInstanceObjectPath, {}, LOAD_NoWarn | LOAD_Quiet);
808   Если (PartStaticMesh)
810     Вызывает AddStaticMeshToAssembly(FoliageInstanceObjectPath, PartStaticMesh)
811     Переходит к следующей итерации — continue;
814   Объявляет — const FString FoliageInstancePackagePath = FPackageName::ObjectPathToPackageName(FoliageInstanceObjectPath);
815   Объявляет — const FString LongFoliagePackagePath = Internal::ResolveGeneratedMeshParentPath( FoliageInstancePackagePath, StaticMesh->GetOutermost()->GetName());
817   Объявляет — const FString ShortFoliagePackageName = FPackageName::GetShortName(FoliageInstancePackagePath);
819   Объявляет — const FString StaticMeshName = "SKM_" + ShortFoliagePackageName;
820   Объявляет — const FString StaticMeshPackagePath = FPaths::Combine(LongFoliagePackagePath, StaticMeshName);
821   Объявляет — const FString StaticMeshObjectPath = FString::Printf(TEXT("%s.%s"), *StaticMeshPackagePath, *StaticMeshName);
823   Записывает в PartStaticMesh значение LoadObject<UStaticMesh>(nullptr, StaticMeshObjectPath, {}, LOAD_NoWarn | LOAD_Quiet)
824   Если (PartStaticMesh)
826     Объявляет — const TObjectPtr<USkeletalMesh> SourceSkeletalMesh = LoadObject<USkeletalMesh>(nullptr, *FoliageInstanceObjectPath, {}, LOAD_NoWarn | LOAD_Quiet);
827     Если (SourceSkeletalMesh)
829       Объявляет — const FString SkeletalMeshFile = FPackageName::LongPackageNameToFilename(SourceSkeletalMesh->GetPackage()->GetName(), FPackageName::GetAssetPackageExtension());
830       Объявляет — const FString StaticMeshFile = FPackageName::LongPackageNameToFilename(PartStaticMesh->GetPackage()->GetName(), FPackageName::GetAssetPackageExtension());
831       Объявляет — const FDateTime SkeletalMeshTime = IFileManager::Get().GetTimeStamp(*SkeletalMeshFile);
832       Объявляет — const FDateTime StaticMeshTime = IFileManager::Get().GetTimeStamp(*StaticMeshFile);
833       Если (SkeletalMeshTime > StaticMeshTime)
836         Записывает в PartStaticMesh значение nullptr
840     Если (PartStaticMesh)
842       Вызывает AddStaticMeshToAssembly(FoliageInstanceObjectPath, PartStaticMesh)
843       Переходит к следующей итерации — continue;
847   Объявляет — const TObjectPtr<USkeletalMesh> PartSkeletalMesh = LoadObject<USkeletalMesh>(nullptr, *FoliageInstanceObjectPath, {}, LOAD_NoWarn | LOAD_Quiet);
848   Если (!PartSkeletalMesh)
850     Вызывает UE_LOGF(LogProceduralVegetationEditor, Warning, "Could not find foliage instance %ls", *FoliageInstanceObjectPath)
851     Переходит к следующей итерации — continue;
854   Объявляет — FDynamicMesh3 PartDynamicMesh;
855   Если (!SkeletalMeshToDynamicMesh(PartSkeletalMesh, 0, PartDynamicMesh))
857     Вызывает UE_LOGF(LogProceduralVegetationEditor, Warning, "Failed to convert foliage instance \"%ls\" to dynamic mesh", *FoliageInstancePackagePath)
858     Переходит к следующей итерации — continue;
861   Объявляет — UPackage* StaticMeshPackage = Internal::CreateAssetPackage(*StaticMeshPackagePath);
862   Вызывает OutModifiedPackages.Add(StaticMeshPackage)
864   Записывает в PartStaticMesh значение NewObject<UStaticMesh>(StaticMeshPackage, FName(StaticMeshName), RF_Standalone | RF_Public)
866   Объявляет — TArray<TObjectPtr<UMaterialInterface>> PartMaterials;
867   Перебор — for (auto Material : PartSkeletalMesh->GetMaterials())
869     Вызывает PartMaterials.Add(Material.MaterialInterface)
872   Объявляет — const FGeometryScriptCopyMeshToAssetOptions Options = GetCopyMeshToAssetOptions( PartMaterials, PartStaticMesh->GetNaniteSettings(), NaniteVoxelsSupported() ? ENaniteShapePreservation::Voxelize : ENaniteShapePreservation::PreserveArea );
878   Объявляет — TObjectPtr<UDynamicMesh> DynamicMesh = NewObject<UDynamicMesh>();
879   Вызывает DynamicMesh->SetMesh(MoveTemp(PartDynamicMesh))
881   Объявляет — EGeometryScriptOutcomePins Output;
882   Вызывает UGeometryScriptLibrary_StaticMeshFunctions::CopyMeshToStaticMesh( DynamicMesh, PartStaticMesh, Options, {}, Output )
890   Если (Output != EGeometryScriptOutcomePins::Success)
892     Вызывает OutModifiedPackages.Remove(StaticMeshPackage)
893     Вызывает PartStaticMesh->MarkAsGarbage()
894     Вызывает StaticMeshPackage->MarkAsGarbage()
895     Переходит к следующей итерации — continue;
898   Вызывает AddStaticMeshToAssembly(FoliageInstanceObjectPath, PartStaticMesh)
901 Вызывает AddNodeToBuilder(AssemblyBuilder, Collection, MeshNamePartMap, MeshMaterialsMap)
902 Вызывает AssemblyBuilder.ApplyToStaticMesh(*StaticMesh)
```

<a id="sym-313464"></a>

## PV::Export::Internal::BuildNaniteAssemblyData::__anon5307dad20502

Plugins/Experimental/ProceduralVegetationEditor/Source/ProceduralVegetationEditor/Private/Helpers/PVExportHelper.cpp, строка 789 · function

```
PV::Export::Internal::BuildNaniteAssemblyData::__anon5307dad20502(const FString& FoliageInstanceObjectPath, TObjectPtr<UStaticMesh> InStaticMesh)
```

Лямбда AST · строки 789–798

```
788 Захват лямбды — [&]
790 Объявляет — const int32 PartIndex = AssemblyBuilder.FindOrAddPart(InStaticMesh.GetPath());
791 Записывает в MeshNamePartMap.FindOrAdd(FoliageInstanceObjectPath) значение PartIndex
793 Объявляет — TArray<TObjectPtr<UMaterialInterface>>& MeshMaterials = MeshMaterialsMap.FindOrAdd(FoliageInstanceObjectPath);
794 Перебор — for (const FStaticMaterial& Material : InStaticMesh->GetStaticMaterials())
796   Вызывает MeshMaterials.AddUnique(Material.MaterialInterface)
```

<a id="sym-313465"></a>

## PV::Export::Internal::BuildNaniteAssemblyData

Plugins/Experimental/ProceduralVegetationEditor/Source/ProceduralVegetationEditor/Private/Helpers/PVExportHelper.cpp, строка 905 · function

```
void PV::Export::Internal::BuildNaniteAssemblyData(const FManagedArrayCollection & Collection,USkeletalMesh * SkeletalMesh,TArray<UPackage * > & OutModifiedPackages)
```

AST · строки 905–1054

```
911 Вызывает TRACE_CPUPROFILER_EVENT_SCOPE(PV::Export::BuildNaniteAssemblyData_SkeletalMesh)
914 Объявляет — FNaniteAssemblyDataBuilder AssemblyBuilder;
915 Перебор — for (const FSkeletalMaterial& Material : SkeletalMesh->GetMaterials())
917   Вызывает AssemblyBuilder.AddMaterialSlot(Material.MaterialInterface)
920 Объявляет — const Facades::FFoliageFacade FoliageFacade(Collection);
921 Объявляет — const TArray<FString> UsedFoliage = GetUsedFoliage(FoliageFacade);
923 Объявляет — TMap<FString, int32> MeshNamePartMap;
924 Вызывает MeshNamePartMap.Reserve(UsedFoliage.Num())
925 Объявляет — TMap<FString, TArray<TObjectPtr<UMaterialInterface>>> MeshMaterialsMap;
926 Вызывает MeshMaterialsMap.Reserve(UsedFoliage.Num() * 2)
928 Объявляет — const auto AddSkeletalMeshToAssembly = [&](const FString& FoliageInstanceObjectPath, TObjectPtr<USkeletalMesh> InSkeletalMesh) { const int32 PartIndex = AssemblyBuilder.FindOrAddPart(InSkeletalMesh.GetPath()); MeshNamePartMap.FindOrAdd(FoliageInstanceObjectPath) = PartIndex; TArray<TObjectPtr<UMaterialInterface>>& MeshMaterials = MeshMaterialsMap.FindOrAdd(FoliageInstanceObjectPath); for (const FSkeletalMaterial& Material : InSkeletalMesh->GetMaterials()) { MeshMaterials.AddUnique(Material.MaterialInterface); } };
940 Перебор — for (const FString& FoliageInstanceObjectPath : UsedFoliage)
942   Если (FoliageInstanceObjectPath.IsEmpty())
944     Переходит к следующей итерации — continue;
947   Объявляет — TObjectPtr<USkeletalMesh> PartSkeletalMesh = LoadObject<USkeletalMesh>(nullptr, *FoliageInstanceObjectPath, {}, LOAD_NoWarn | LOAD_Quiet);
948   Если (PartSkeletalMesh)
950     Вызывает AddSkeletalMeshToAssembly(FoliageInstanceObjectPath, PartSkeletalMesh)
951     Переходит к следующей итерации — continue;
954   Объявляет — const FString FoliageInstancePackagePath = FPackageName::ObjectPathToPackageName(FoliageInstanceObjectPath);
955   Объявляет — const FString LongFoliagePackagePath = Internal::ResolveGeneratedMeshParentPath( FoliageInstancePackagePath, SkeletalMesh->GetOutermost()->GetName());
957   Объявляет — const FString ShortFoliagePackageName = FPackageName::GetShortName(FoliageInstancePackagePath);
959   Объявляет — const FString SkeletalMeshName = "SKM_" + ShortFoliagePackageName;
960   Объявляет — const FString SkeletalMeshPackagePath = FPaths::Combine(LongFoliagePackagePath, SkeletalMeshName);
961   Объявляет — const FString SkeletalMeshObjectPath = FString::Printf(TEXT("%s.%s"), *SkeletalMeshPackagePath, *SkeletalMeshName);
963   Объявляет — const FString SkeletonName = "SK_" + ShortFoliagePackageName;
964   Объявляет — const FString SkeletonPackagePath = FPaths::Combine(LongFoliagePackagePath, SkeletonName);
965   Объявляет — const FString SkeletonObjectPath = FString::Printf(TEXT("%s.%s"), *SkeletonPackagePath, *SkeletonName);
967   Записывает в PartSkeletalMesh значение LoadObject<USkeletalMesh>(nullptr, SkeletalMeshObjectPath, {}, LOAD_NoWarn | LOAD_Quiet)
968   Объявляет — TObjectPtr<USkeleton> Skeleton = LoadObject<USkeleton>(nullptr, SkeletonObjectPath, {}, LOAD_NoWarn | LOAD_Quiet);
969   Если (PartSkeletalMesh && Skeleton)
971     Объявляет — const TObjectPtr<UStaticMesh> SourceStaticMesh = LoadObject<UStaticMesh>(nullptr, *FoliageInstanceObjectPath, {}, LOAD_NoWarn | LOAD_Quiet);
972     Если (SourceStaticMesh)
974       Объявляет — const FString StaticMeshFile = FPackageName::LongPackageNameToFilename(SourceStaticMesh->GetPackage()->GetName(), FPackageName::GetAssetPackageExtension());
975       Объявляет — const FString SkeletalMeshFile = FPackageName::LongPackageNameToFilename(PartSkeletalMesh->GetPackage()->GetName(), FPackageName::GetAssetPackageExtension());
976       Объявляет — const FDateTime StaticMeshTime = IFileManager::Get().GetTimeStamp(*StaticMeshFile);
977       Объявляет — const FDateTime SkeletalMeshTime = IFileManager::Get().GetTimeStamp(*SkeletalMeshFile);
978       Если (StaticMeshTime > SkeletalMeshTime)
981         Записывает в PartSkeletalMesh значение nullptr
986   Объявляет — const auto DeleteNewlyCreatedPackage = [&](UPackage* InPackage) { if (InPackage && OutModifiedPackages.Remove(InPackage) > 0) { DeletePackage(InPackage); } };
994   Объявляет — UPackage* SkeletonPackage = nullptr;
995   Если (!Skeleton)
997     Записывает в SkeletonPackage значение Internal::CreateAssetPackage(*SkeletonPackagePath)
998     Вызывает OutModifiedPackages.Add(SkeletonPackage)
1000     Записывает в Skeleton значение NewObject<USkeleton>(SkeletonPackage, FName(SkeletonName), RF_Standalone | RF_Public)
1002     Если (PartSkeletalMesh)
1004       Вызывает PartSkeletalMesh->SetSkeleton(Skeleton)
1005       Вызывает Skeleton->RecreateBoneTree(PartSkeletalMesh)
1009   Если (!PartSkeletalMesh)
1011     Объявляет — const TObjectPtr<UStaticMesh> PartStaticMesh = LoadObject<UStaticMesh>(nullptr, *FoliageInstanceObjectPath, {}, LOAD_NoWarn | LOAD_Quiet);
1012     Если (!PartStaticMesh)
1014       Вызывает DeleteNewlyCreatedPackage(SkeletonPackage)
1015       Вызывает UE_LOGF(LogProceduralVegetationEditor, Warning, "Could not find foliage instance %ls", *FoliageInstanceObjectPath)
1016       Переходит к следующей итерации — continue;
1019     Объявляет — FDynamicMesh3 PartDynamicMesh;
1020     Объявляет — FText OutErrorMessage;
1021     Объявляет — UE::Conversion::FStaticMeshConversionOptions Options;
1022     Если (!StaticMeshToDynamicMesh(PartStaticMesh, PartDynamicMesh, OutErrorMessage, Options))
1024       Вызывает DeleteNewlyCreatedPackage(SkeletonPackage)
1025       Вызывает UE_LOGF(LogProceduralVegetationEditor, Warning, "Failed to convert foliage instance \"%ls\" to dynamic mesh", *FoliageInstancePackagePath)
1026       Переходит к следующей итерации — continue;
1029     Объявляет — UPackage* SkeletalMeshPackage = Internal::CreateAssetPackage(*SkeletalMeshPackagePath);
1030     Вызывает OutModifiedPackages.Add(SkeletalMeshPackage)
1031     Записывает в PartSkeletalMesh значение NewObject<USkeletalMesh>(SkeletalMeshPackage, FName(SkeletalMeshName), RF_Standalone | RF_Public)
1032     Вызывает PartSkeletalMesh->SetSkeleton(Skeleton)
1034     Объявляет — TArray<TObjectPtr<UMaterialInterface>> PartMaterials;
1035     Перебор — for (auto Material : PartStaticMesh->GetStaticMaterials())
1037       Вызывает PartMaterials.Add(Material.MaterialInterface)
1040     Если (!ConvertToDefaultSkeletalMesh(PartSkeletalMesh, PartDynamicMesh, PartMaterials))
1042       Вызывает UE_LOGF(LogProceduralVegetationEditor, Warning, "Failed to create part skeletal mesh %ls.", *PartSkeletalMesh->GetFullName())
1043       Вызывает DeleteNewlyCreatedPackage(SkeletalMeshPackage)
1044       Вызывает DeleteNewlyCreatedPackage(SkeletonPackage)
1045       Переходит к следующей итерации — continue;
1049   Вызывает AddSkeletalMeshToAssembly(FoliageInstanceObjectPath, PartSkeletalMesh)
1052 Вызывает AddNodeToBuilder(AssemblyBuilder, Collection, MeshNamePartMap, MeshMaterialsMap)
1053 Вызывает AssemblyBuilder.ApplyToSkeletalMesh(*SkeletalMesh)
```

<a id="sym-313466"></a>

## PV::Export::Internal::BuildNaniteAssemblyData::__anon5307dad20602

Plugins/Experimental/ProceduralVegetationEditor/Source/ProceduralVegetationEditor/Private/Helpers/PVExportHelper.cpp, строка 929 · function

```
PV::Export::Internal::BuildNaniteAssemblyData::__anon5307dad20602(const FString& FoliageInstanceObjectPath, TObjectPtr<USkeletalMesh> InSkeletalMesh)
```

Лямбда AST · строки 929–938

```
928 Захват лямбды — [&]
930 Объявляет — const int32 PartIndex = AssemblyBuilder.FindOrAddPart(InSkeletalMesh.GetPath());
931 Записывает в MeshNamePartMap.FindOrAdd(FoliageInstanceObjectPath) значение PartIndex
933 Объявляет — TArray<TObjectPtr<UMaterialInterface>>& MeshMaterials = MeshMaterialsMap.FindOrAdd(FoliageInstanceObjectPath);
934 Перебор — for (const FSkeletalMaterial& Material : InSkeletalMesh->GetMaterials())
936   Вызывает MeshMaterials.AddUnique(Material.MaterialInterface)
```

<a id="sym-313467"></a>

## PV::Export::Internal::BuildNaniteAssemblyData::__anon5307dad20702

Plugins/Experimental/ProceduralVegetationEditor/Source/ProceduralVegetationEditor/Private/Helpers/PVExportHelper.cpp, строка 987 · function

```
PV::Export::Internal::BuildNaniteAssemblyData::__anon5307dad20702(UPackage* InPackage)
```

Лямбда AST · строки 987–992

```
986 Захват лямбды — [&]
988 Если (InPackage && OutModifiedPackages.Remove(InPackage) > 0)
990   Вызывает DeletePackage(InPackage)
```

<a id="sym-313468"></a>

## PV::Export::Internal::AddNodeToBuilder

Plugins/Experimental/ProceduralVegetationEditor/Source/ProceduralVegetationEditor/Private/Helpers/PVExportHelper.cpp, строка 1056 · function

```
void PV::Export::Internal::AddNodeToBuilder(FNaniteAssemblyDataBuilder & AssemblyBuilder,const FManagedArrayCollection & Collection,const TMap<FString,int32> & InMeshNamePartMap,const TMap<FString,TArray<TObjectPtr<UMaterialInterface>>> & InMeshMaterialsMap)
```

AST · строки 1056–1112

```
1059 Вызывает TRACE_CPUPROFILER_EVENT_SCOPE(PV::Export::AddNodeToBuilder)
1061 Объявляет — Facades::FFoliageFacade FoliageFacade(Collection);
1062 Объявляет — const int32 NumInstances = FoliageFacade.NumFoliageEntries();
1064 Цикл — for (int32 Id = 0; Id < NumInstances; Id++)
1066   Объявляет — const FString FoliageName = GetFoliageName(FoliageFacade, Id);
1068   Объявляет — const int32* PartIndex = InMeshNamePartMap.Find(FoliageName);
1069   Если (PartIndex == nullptr)
1071     Переходит к следующей итерации — continue;
1074   Если (FMath::Abs(FoliageFacade.GetFoliageEntry(Id).Scale) <= UE_KINDA_SMALL_NUMBER)
1076     Переходит к следующей итерации — continue;
1079   Объявляет — const FTransform Transform = FoliageFacade.GetFoliageTransform(Id);
1080   Объявляет — const UE::Geometry::FTransformSRT3d GeoTransform(Transform);
1082   Объявляет — const int32 FoliageParentBoneID = FoliageFacade.GetParentBoneID(Id);
1084   Объявляет — FNaniteAssemblyBoneInfluence Influence;
1085   Записывает в Influence.BoneIndex значение FoliageParentBoneID
1086   Записывает в Influence.BoneWeight значение 1.0
1088   Вызывает AssemblyBuilder.AddNode(*PartIndex, FTransform3f(GeoTransform), ENaniteAssemblyNodeTransformSpace::Local, { Influence })
1091   Объявляет — auto* FoliageMaterials = InMeshMaterialsMap.Find(FoliageName);
1092   Если (FoliageMaterials == nullptr)
1094     Переходит к следующей итерации — continue;
1097   Объявляет — int32 LocalMaterialIndex = 0;
1098   Перебор — for (auto PartMaterial : *FoliageMaterials)
1100     Объявляет — int32 PartMaterialIndex = AssemblyBuilder.GetMaterialSlots().IndexOfByPredicate( [&] (const auto& Slot) { return Slot.Material == PartMaterial; } );
1103     Если (PartMaterialIndex == INDEX_NONE)
1105       Записывает в PartMaterialIndex значение AssemblyBuilder.AddMaterialSlot(PartMaterial)
1108     Вызывает AssemblyBuilder.RemapPartMaterial(*PartIndex, LocalMaterialIndex, PartMaterialIndex)
1109     Операция — LocalMaterialIndex++
```

<a id="sym-313469"></a>

## PV::Export::Internal::AddNodeToBuilder::__anon5307dad20802

Plugins/Experimental/ProceduralVegetationEditor/Source/ProceduralVegetationEditor/Private/Helpers/PVExportHelper.cpp, строка 1101 · function

```
PV::Export::Internal::AddNodeToBuilder::__anon5307dad20802(const auto& Slot)
```

Лямбда AST · строки 1101–1101

```
1101 Захват лямбды — [&]
1101 Возвращает Slot.Material == PartMaterial
```

<a id="sym-313470"></a>

## PV::Export::Internal::ConvertToDefaultSkeletalMesh

Plugins/Experimental/ProceduralVegetationEditor/Source/ProceduralVegetationEditor/Private/Helpers/PVExportHelper.cpp, строка 1114 · function

```
bool PV::Export::Internal::ConvertToDefaultSkeletalMesh(USkeletalMesh * SkeletalMesh,FDynamicMesh3 & Mesh,const TArray<TObjectPtr<UMaterialInterface>> & Materials)
```

AST · строки 1114–1189

```
1116 Вызывает TRACE_CPUPROFILER_EVENT_SCOPE(PV::Export::ConvertToDefaultSkeletalMesh)
1120 Объявляет — FScopedSkeletalMeshPostEditChange ScopedPostEditChange(SkeletalMesh);
1122 Объявляет — TObjectPtr<UDynamicMesh> DynamicMesh = NewObject<UDynamicMesh>();
1123 Вызывает DynamicMesh->SetMesh(MoveTemp(Mesh))
1126 Объявляет — int ParentBoneIndex = INDEX_NONE;
1127 Объявляет — UE::Geometry::FDynamicMeshAttributeSet* MeshAttributes = DynamicMesh->GetMeshPtr()->Attributes();
1128 Вызывает MeshAttributes->EnableBones(1)
1130 Объявляет — UE::Geometry::FDynamicMeshBoneNameAttribute* BoneNames = MeshAttributes->GetBoneNames();
1131 Объявляет — UE::Geometry::FDynamicMeshBoneParentIndexAttribute* BoneParentIndices = MeshAttributes->GetBoneParentIndices();
1132 Объявляет — UE::Geometry::FDynamicMeshBonePoseAttribute* BonePoses = MeshAttributes->GetBonePoses();
1134 Объявляет — int BoneIndex = 0;
1135 Вызывает BoneNames->SetValue(BoneIndex, "Root")
1136 Вызывает BonePoses->SetValue(BoneIndex, FTransform::Identity)
1137 Вызывает BoneParentIndices->SetValue(BoneIndex, ParentBoneIndex)
1140 Объявляет — EGeometryScriptOutcomePins Output;
1141 Объявляет — FGeometryScriptCopyMeshToAssetOptions Options = GetCopyMeshToAssetOptions(Materials, SkeletalMesh->GetNaniteSettings(), NaniteVoxelsSupported() ? ENaniteShapePreservation::Voxelize : ENaniteShapePreservation::PreserveArea);
1142 Записывает в Options.BoneHierarchyMismatchHandling значение EGeometryScriptBoneHierarchyMismatchHandling::CreateNewReferenceSkeleton
1144 Вызывает UGeometryScriptLibrary_StaticMeshFunctions::CopyMeshToSkeletalMesh( DynamicMesh, SkeletalMesh, Options, {}, Output )
1152 Если (Output != EGeometryScriptOutcomePins::Success)
1154   Возвращает false
1157 Объявляет — TObjectPtr<USkeleton> Skeleton = SkeletalMesh->GetSkeleton();
1158 Вызывает Skeleton->RecreateBoneTree(SkeletalMesh)
1160 Объявляет — const FGeometryScriptBoneWeightProfile SkinProfile = FGeometryScriptBoneWeightProfile();
1161 Объявляет — FGeometryScriptSmoothBoneWeightsOptions SmoothBoneWeightsOptions;
1162 Записывает в SmoothBoneWeightsOptions.DistanceWeighingType значение EGeometryScriptSmoothBoneWeightsType::GeodesicVoxel
1163 Записывает в SmoothBoneWeightsOptions.MaxInfluences значение 2
1164 Записывает в SmoothBoneWeightsOptions.VoxelResolution значение 512
1165 Вызывает UGeometryScriptLibrary_MeshBoneWeightFunctions::ComputeSmoothBoneWeights( DynamicMesh, Skeleton, SmoothBoneWeightsOptions, SkinProfile )
1172 Объявляет — const FName ProfileName = SkinProfile.GetProfileName();
1173 Вызывает UGeometryScriptLibrary_StaticMeshFunctions::CopySkinWeightProfileToSkeletalMesh( DynamicMesh, SkeletalMesh, ProfileName, ProfileName, {}, {}, Output )
1183 Если (Output != EGeometryScriptOutcomePins::Success)
1185   Возвращает false
1188 Возвращает true
```

<a id="sym-313471"></a>

## PV::Export::Internal::AddCollisionToStaticMesh

Plugins/Experimental/ProceduralVegetationEditor/Source/ProceduralVegetationEditor/Private/Helpers/PVExportHelper.cpp, строка 1191 · function

```
void PV::Export::Internal::AddCollisionToStaticMesh(const FManagedArrayCollection & Collection,TObjectPtr<UStaticMesh> ExportMesh)
```

AST · строки 1191–1223

```
1193 Объявляет — UBodySetup* BodySetup = ExportMesh->GetBodySetup();
1194 Если (!BodySetup)
1196   Записывает в BodySetup значение NewObject<UBodySetup>(ExportMesh)
1198 Иначе
1200   Вызывает BodySetup->RemoveSimpleCollision()
1203 Объявляет — FKConvexElem ConvexElem;
1205 Объявляет — FGeometryCollection GeoCollection;
1206 Вызывает Collection.CopyTo(&GeoCollection)
1208 Объявляет — TArray<FVector> Vertices;
1209 Перебор — for (const auto&Vertex : GeoCollection.Vertex)
1211   Вызывает Vertices.Add(FVector(Vertex))
1214 Записывает в ConvexElem.VertexData значение Vertices
1215 Вызывает ConvexElem.UpdateElemBox()
1216 Вызывает BodySetup->AggGeom.ConvexElems.Add(ConvexElem)
1218 Записывает в BodySetup->bHasCookedCollisionData значение true
1219 Вызывает BodySetup->InvalidatePhysicsData()
1220 Вызывает BodySetup->CreatePhysicsMeshes()
1222 Вызывает ExportMesh->SetBodySetup(BodySetup)
```

<a id="sym-313472"></a>

## PV::Export::Internal::ExportCollectionToStaticMesh

Plugins/Experimental/ProceduralVegetationEditor/Source/ProceduralVegetationEditor/Private/Helpers/PVExportHelper.cpp, строка 1225 · function

```
bool PV::Export::Internal::ExportCollectionToStaticMesh(TObjectPtr<UStaticMesh> ExportMesh,const FManagedArrayCollection & Collection,ENaniteShapePreservation InShapePreservation,bool bBuildNaniteAssemblies,bool bShouldExportFoliage,bool bCollision,TArray<UPackage * > & OutModifiedPackages,const FStatusReportCallback & StatusReportCallback)
```

AST · строки 1225–1339

```
1236 Вызывает TRACE_CPUPROFILER_EVENT_SCOPE(PV::Export::ExportCollectionToStaticMesh)
1238 Объявляет — const auto UpdateStage = [&](EExportMeshStage NewStage, float StageProgress)->bool { return StatusReportCallback(GetMeshExportStageText(NewStage, bBuildNaniteAssemblies, false), CalculateMeshExportProgress(NewStage, StageProgress, bBuildNaniteAssemblies, false)); };
1243 Объявляет — FManagedArrayCollection ExportedCollection;
1244 Объявляет — TObjectPtr<UDynamicMesh> DynamicMesh;
1245 Объявляет — TArray<TObjectPtr<UMaterialInterface>> Materials;
1247 Вызывает TRACE_CPUPROFILER_EVENT_SCOPE(InitExportMesh)
1249 Если (!UpdateStage(EExportMeshStage::InitializingExportMesh, 0.f))
1251   Возвращает false
1254 Вызывает Collection.CopyTo(&ExportedCollection)
1256 Записывает в DynamicMesh значение CollectionToDynamicMesh(ExportedCollection)
1258 Если (bCollision)
1260   Вызывает AddCollisionToStaticMesh(ExportedCollection, ExportMesh)
1263 Если (!UpdateStage(EExportMeshStage::InitializingExportMesh, 0.5f))
1265   Возвращает false
1268 Записывает в Materials значение GetMaterialsFromCollection(ExportedCollection)
1270 Если (!UpdateStage(EExportMeshStage::InitializingExportMesh, 1.f))
1272   Возвращает false
1277 Если (!bBuildNaniteAssemblies && bShouldExportFoliage)
1279   Если (!UpdateStage(EExportMeshStage::CombiningMeshes, 0.f))
1281     Возвращает false
1283   Если (!CombineMeshInstancesToDynamicMesh( ExportedCollection, DynamicMesh, Materials, [](FString MeshName, int32 InstanceID, int32 VertexStart, int32 VertexCount) {}, [&](float Progress) { return UpdateStage(EExportMeshStage::CombiningMeshes, Progress); } ))
1291     Возвращает false
1295 Объявляет — EGeometryScriptOutcomePins Output;
1297 Вызывает TRACE_CPUPROFILER_EVENT_SCOPE(CopyMeshToStaticMesh)
1299 Если (!UpdateStage(EExportMeshStage::CopyingMeshDataToOutputMesh, 1.f))
1301   Возвращает false
1304 Объявляет — FGeometryScriptCopyMeshToAssetOptions Options = GetCopyMeshToAssetOptions(Materials, ExportMesh->GetNaniteSettings(), InShapePreservation);
1305 Вызывает UGeometryScriptLibrary_StaticMeshFunctions::CopyMeshToStaticMesh(DynamicMesh, ExportMesh, Options, {}, Output)
1308 Если (bBuildNaniteAssemblies && bShouldExportFoliage)
1310   Если (!UpdateStage(EExportMeshStage::BuildingNaniteAssemblies, 1.f))
1312     Возвращает false
1315   Если (NaniteAssembliesSupported())
1318     Вызывает BuildNaniteAssemblyData(ExportedCollection, ExportMesh, OutModifiedPackages)
1320   Иначе
1322     Вызывает UE_LOGF(LogProceduralVegetationEditor, Warning, "Failed to build Nanite Assemblies, because neither Nanite Foliage nor Nanite Assemblies are enabled for the project.")
1327 Вызывает TRACE_CPUPROFILER_EVENT_SCOPE(BuildStaticMesh)
1328 Если (!UpdateStage(EExportMeshStage::BuildingMesh, 1.f))
1330   Возвращает false
1333 Вызывает ExportMesh->Build(true)
1334 Вызывает FStaticMeshCompilingManager::Get().FinishAllCompilation()
1337 Вызывает UpdateStage(EExportMeshStage::Complete, 1.f)
1338 Возвращает true
```

<a id="sym-313473"></a>

## PV::Export::Internal::ExportCollectionToStaticMesh::__anon5307dad20902

Plugins/Experimental/ProceduralVegetationEditor/Source/ProceduralVegetationEditor/Private/Helpers/PVExportHelper.cpp, строка 1239 · function

```
bool PV::Export::Internal::ExportCollectionToStaticMesh::__anon5307dad20902(EExportMeshStage NewStage, float StageProgress)
```

Лямбда AST · строки 1239–1241

```
1238 Захват лямбды — [&]
1240 Возвращает StatusReportCallback(GetMeshExportStageText(NewStage, bBuildNaniteAssemblies, false), CalculateMeshExportProgress(NewStage, StageProgress, bBuildNaniteAssemblies, false))
```

<a id="sym-313474"></a>

## PV::Export::Internal::ExportCollectionToStaticMesh::__anon5307dad20a02

Plugins/Experimental/ProceduralVegetationEditor/Source/ProceduralVegetationEditor/Private/Helpers/PVExportHelper.cpp, строка 1287 · function

```
PV::Export::Internal::ExportCollectionToStaticMesh::__anon5307dad20a02(FString MeshName, int32 InstanceID, int32 VertexStart, int32 VertexCount)
```

Лямбда AST · строки 1287–1287

```
1287 Захват лямбды — []
1287 Пустое тело функции.
```

<a id="sym-313475"></a>

## PV::Export::Internal::ExportCollectionToStaticMesh::__anon5307dad20b02

Plugins/Experimental/ProceduralVegetationEditor/Source/ProceduralVegetationEditor/Private/Helpers/PVExportHelper.cpp, строка 1288 · function

```
PV::Export::Internal::ExportCollectionToStaticMesh::__anon5307dad20b02(float Progress)
```

Лямбда AST · строки 1288–1288

```
1288 Захват лямбды — [&]
1288 Возвращает UpdateStage(EExportMeshStage::CombiningMeshes, Progress)
```

<a id="sym-313476"></a>

## PV::Export::Internal::BuildWindImportData

Plugins/Experimental/ProceduralVegetationEditor/Source/ProceduralVegetationEditor/Private/Helpers/PVExportHelper.cpp, строка 1341 · function

```
void PV::Export::Internal::BuildWindImportData(FDynamicWindSkeletalImportData & OutImportData,const FManagedArrayCollection & Collection,const TArray<PV::Facades::FBoneNode> & Bones)
```

AST · строки 1341–1352

```
1343 Вызывает TRACE_CPUPROFILER_EVENT_SCOPE(PV::Export::BuildWindImportData)
1345 Объявляет — Facades::FBranchFacade BranchFacade(Collection);
1347 Перебор — for (const auto& Bone : Bones)
1349   Объявляет — int32 SimulationGroupIndex = BranchFacade.GetBranchSimulationGroupIndex(Bone.BranchIndex);
1350   Вызывает OutImportData.Joints.Add({Bone.BoneName, SimulationGroupIndex})
```

<a id="sym-313477"></a>

## PV::Export::Internal::ExportCollectionToSkeletalMesh

Plugins/Experimental/ProceduralVegetationEditor/Source/ProceduralVegetationEditor/Private/Helpers/PVExportHelper.cpp, строка 1354 · function

```
bool PV::Export::Internal::ExportCollectionToSkeletalMesh(TObjectPtr<USkeletalMesh> ExportMesh,const FManagedArrayCollection & Collection,ENaniteShapePreservation InShapePreservation,TObjectPtr<const UPVWindSettings> InWindSettings,TObjectPtr<UPhysicsAsset> InPhysicsAsset,bool bBuildNaniteAssemblies,bool bShouldExportFoliage,EPVCollisionGeneration CollisionGeneration,TArray<UPackage * > & OutModifiedPackages,const FStatusReportCallback & StatusReportCallback)
```

AST · строки 1354–1649

```
1367 Вызывает TRACE_CPUPROFILER_EVENT_SCOPE(PV::Export::ExportCollectionToSkeletalMesh)
1369 Объявляет — const auto UpdateStage = [&](EExportMeshStage NewStage, float StageProgress)->bool { return StatusReportCallback( GetMeshExportStageText(NewStage, bBuildNaniteAssemblies, true), CalculateMeshExportProgress(NewStage, StageProgress, bBuildNaniteAssemblies, true) ); };
1377 Объявляет — FManagedArrayCollection ExportedCollection;
1378 Объявляет — TObjectPtr<UDynamicMesh> DynamicMesh;
1379 Объявляет — TArray<TObjectPtr<UMaterialInterface>> Materials;
1380 Объявляет — TArray<int32> VertexBoneIDs;
1381 Объявляет — TArray<Facades::FBoneNode> BoneNodes;
1382 Объявляет — int32 FoliageVertexStart = 0;
1384 Вызывает TRACE_CPUPROFILER_EVENT_SCOPE(InitExportMesh)
1386 Если (!UpdateStage(EExportMeshStage::InitializingExportMesh, 0.f))
1388   Возвращает false
1391 Вызывает Collection.CopyTo(&ExportedCollection)
1393 Записывает в DynamicMesh значение CollectionToDynamicMesh(ExportedCollection)
1395 Если (!UpdateStage(EExportMeshStage::InitializingExportMesh, 0.5f))
1397   Возвращает false
1400 Записывает в Materials значение GetMaterialsFromCollection(ExportedCollection)
1402 Объявляет — UE::Geometry::FDynamicMeshAttributeSet* MeshAttributes = DynamicMesh->GetMeshPtr()->Attributes();
1404 Объявляет — Facades::FBoneFacade BoneFacade = Facades::FBoneFacade(ExportedCollection);
1405 Записывает в BoneNodes значение BoneFacade.GetBoneDataFromCollection()
1408 Если (BoneNodes.IsEmpty())
1410   Вызывает BoneFacade.CreateBoneData(BoneNodes, 0)
1413 Если (bShouldExportFoliage)
1415   Вызывает AssignBoneIDsToFoliage(BoneNodes, ExportedCollection)
1418 Объявляет — const int32 BoneCount = BoneNodes.Num();
1419 Вызывает MeshAttributes->EnableBones(BoneCount)
1421 Объявляет — TArray<int32> VertexPointIDs;
1422 Вызывает BoneFacade.GetPointIds(VertexPointIDs)
1425 Перебор — for (const int32& PointID : VertexPointIDs)
1427   Если (Facades::FBoneNode* BoneNode = Facades::FBoneFacade::FindClosestBone(ExportedCollection, BoneNodes, PointID))
1429     Вызывает VertexBoneIDs.Add(BoneNode->BoneIndex)
1431   Иначе
1433     Вызывает VertexBoneIDs.Add(INDEX_NONE)
1434     Вызывает UE_LOGF(LogProceduralVegetationEditor, Log, "Invalid Bone Assigned to PointID %i", PointID)
1438 Записывает в FoliageVertexStart значение VertexBoneIDs.Num()
1440 Объявляет — UE::Geometry::FDynamicMeshBoneNameAttribute* BoneNames = MeshAttributes->GetBoneNames();
1441 Объявляет — UE::Geometry::FDynamicMeshBoneParentIndexAttribute* BoneParentIndices = MeshAttributes->GetBoneParentIndices();
1442 Объявляет — UE::Geometry::FDynamicMeshBonePoseAttribute* BonePoses = MeshAttributes->GetBonePoses();
1444 Цикл — for (int i = 0; i < BoneCount; i++)
1446   Вызывает BoneNames->SetValue(i, BoneNodes[i].BoneName)
1447   Вызывает BonePoses->SetValue(i, BoneNodes[i].BoneTransform)
1448   Вызывает BoneParentIndices->SetValue(i, BoneNodes[i].ParentBoneIndex)
1451 Если (!UpdateStage(EExportMeshStage::InitializingExportMesh, 1.f))
1453   Возвращает false
1457 Если (!bBuildNaniteAssemblies && bShouldExportFoliage)
1459   Если (!UpdateStage(EExportMeshStage::CombiningMeshes, 0.f))
1461     Возвращает false
1464   Объявляет — Facades::FFoliageFacade FoliageFacade(ExportedCollection);
1467   Если (!CombineMeshInstancesToDynamicMesh( ExportedCollection, DynamicMesh, Materials, [&](const FString& MeshName, int32 InstanceID, int32 VertexStart, int32 VertexCount) { // Assign parent bone id to foliage vertices int32 FoliageParentBoneID = FoliageFacade.GetParentBoneID(InstanceID); for (int VertexID = VertexStart; VertexID < VertexCount; ++VertexID) { VertexBoneIDs.Add(FoliageParentBoneID); } }, [&](float Progress) { return UpdateStage(EExportMeshStage::CombiningMeshes, Progress); } ))
1484     Возвращает false
1489 Объявляет — EGeometryScriptOutcomePins Output;
1491 Вызывает TRACE_CPUPROFILER_EVENT_SCOPE(CopyMeshToSkeletalMesh)
1493 Если (!UpdateStage(EExportMeshStage::CopyingMeshDataToOutputMesh, 1.f))
1495   Возвращает false
1498 Объявляет — FGeometryScriptCopyMeshToAssetOptions Options = GetCopyMeshToAssetOptions(Materials, ExportMesh->GetNaniteSettings(), InShapePreservation);
1499 Записывает в Options.BoneHierarchyMismatchHandling значение EGeometryScriptBoneHierarchyMismatchHandling::CreateNewReferenceSkeleton
1500 Вызывает UGeometryScriptLibrary_StaticMeshFunctions::CopyMeshToSkeletalMesh( DynamicMesh, ExportMesh, Options, {}, Output )
1509 Объявляет — TObjectPtr<USkeleton> Skeleton = ExportMesh->GetSkeleton();
1511 Вызывает TRACE_CPUPROFILER_EVENT_SCOPE(RecreateBoneTree)
1512 Если (!UpdateStage(EExportMeshStage::RecreatingBoneTree, 1.f))
1514   Возвращает false
1516 Вызывает Skeleton->RecreateBoneTree(ExportMesh)
1519 Объявляет — const FGeometryScriptBoneWeightProfile SkinProfile = FGeometryScriptBoneWeightProfile();
1520 Объявляет — const FName ProfileName = SkinProfile.GetProfileName();
1523 Вызывает TRACE_CPUPROFILER_EVENT_SCOPE(ComputeSmoothBoneWeights)
1525 Если (!UpdateStage(EExportMeshStage::ComputingBoneWeights, 1.f))
1527   Возвращает false
1530 Объявляет — FGeometryScriptSmoothBoneWeightsOptions SmoothBoneWeightsOptions;
1531 Записывает в SmoothBoneWeightsOptions.DistanceWeighingType значение EGeometryScriptSmoothBoneWeightsType::DirectDistance
1532 Записывает в SmoothBoneWeightsOptions.MaxInfluences значение 3
1533 Записывает в SmoothBoneWeightsOptions.Stiffness значение 0.5
1535 Вызывает UGeometryScriptLibrary_MeshBoneWeightFunctions::ComputeSmoothBoneWeights( DynamicMesh, Skeleton, SmoothBoneWeightsOptions, SkinProfile )
1542 Если (!UpdateStage(EExportMeshStage::ComputingBoneWeights, 0.8f))
1544   Возвращает false
1548 Вызывает RemoveUnwantedSkinWeights(DynamicMesh, ProfileName, VertexBoneIDs, FoliageVertexStart, BoneNodes)
1550 Если (!UpdateStage(EExportMeshStage::ComputingBoneWeights, 1.f))
1552   Возвращает false
1557 Вызывает TRACE_CPUPROFILER_EVENT_SCOPE(CopySkinWeightProfileToSkeletalMesh)
1559 Если (!UpdateStage(EExportMeshStage::CopyingSkinWeightProfiles, 1.f))
1561   Возвращает false
1564 Объявляет — FGeometryScriptCopySkinWeightProfileToAssetOptions Options;
1565 Записывает в Options.bEmitTransaction значение false
1566 Записывает в Options.bDeferMeshPostEditChange значение true
1567 Вызывает UGeometryScriptLibrary_StaticMeshFunctions::CopySkinWeightProfileToSkeletalMesh( DynamicMesh, ExportMesh, ProfileName, ProfileName, Options, {}, Output )
1578 Если (bBuildNaniteAssemblies && bShouldExportFoliage)
1580   Если (!UpdateStage(EExportMeshStage::BuildingNaniteAssemblies, 1.f))
1582     Возвращает false
1585   Если (NaniteAssembliesSupported())
1588     Вызывает BuildNaniteAssemblyData(ExportedCollection, ExportMesh, OutModifiedPackages)
1590   Иначе
1592     Вызывает UE_LOGF(LogProceduralVegetationEditor, Warning, "Failed to build Nanite Assemblies, because neither Nanite Foliage nor Nanite Assemblies are enabled for the project.")
1596 Если (InPhysicsAsset)
1598   Вызывает SetupPhysicAsset(Collection, CollisionGeneration, InPhysicsAsset, BoneNodes)
1602 Вызывает TRACE_CPUPROFILER_EVENT_SCOPE(DynamicWind)
1604 Если (!UpdateStage(EExportMeshStage::ImportingDynamicWind, 1.f))
1606   Возвращает false
1609 Объявляет — const bool bWindDataExist = ExportMesh->HasAssetUserDataOfClass(UDynamicWindSkeletalData::StaticClass());
1610 Объявляет — const bool bOverwriteWindSettings = InWindSettings ? InWindSettings->bOverwriteExisting : false;
1612 Объявляет — FDynamicWindSkeletalImportData ImportData;
1613 Вызывает BuildWindImportData(ImportData, ExportedCollection, BoneNodes)
1615 Если (InWindSettings)
1617   Записывает в ImportData.SimulationGroups значение InWindSettings->SimulationGroupData
1620 Если (bWindDataExist && !bOverwriteWindSettings)
1623   Объявляет — UDynamicWindSkeletalData* WindSkeletalData = Cast<UDynamicWindSkeletalData>(ExportMesh->GetAssetUserDataOfClass(UDynamicWindSkeletalData::StaticClass()));
1624   Если (WindSkeletalData)
1626     Записывает в ImportData.SimulationGroups значение WindSkeletalData->SimulationGroups
1630 Если (!DynamicWind::ImportSkeletalData(*ExportMesh, ImportData))
1632   Вызывает UE_LOGF(LogProceduralVegetationEditor, Warning, "Failed to build wind data")
1637 Вызывает TRACE_CPUPROFILER_EVENT_SCOPE(BuildSkinnedMesh)
1638 Если (!UpdateStage(EExportMeshStage::BuildingMesh, 1.f))
1640   Возвращает false
1643 Вызывает ExportMesh->Build()
1644 Вызывает FSkinnedAssetCompilingManager::Get().FinishAllCompilation()
1647 Вызывает UpdateStage(EExportMeshStage::Complete, 1.f)
1648 Возвращает true
```

<a id="sym-313478"></a>

## PV::Export::Internal::ExportCollectionToSkeletalMesh::__anon5307dad20c02

Plugins/Experimental/ProceduralVegetationEditor/Source/ProceduralVegetationEditor/Private/Helpers/PVExportHelper.cpp, строка 1370 · function

```
bool PV::Export::Internal::ExportCollectionToSkeletalMesh::__anon5307dad20c02(EExportMeshStage NewStage, float StageProgress)
```

Лямбда AST · строки 1370–1375

```
1369 Захват лямбды — [&]
1371 Возвращает StatusReportCallback( GetMeshExportStageText(NewStage, bBuildNaniteAssemblies, true), CalculateMeshExportProgress(NewStage, StageProgress, bBuildNaniteAssemblies, true) )
```

<a id="sym-313479"></a>

## PV::Export::Internal::ExportCollectionToSkeletalMesh::__anon5307dad20d02

Plugins/Experimental/ProceduralVegetationEditor/Source/ProceduralVegetationEditor/Private/Helpers/PVExportHelper.cpp, строка 1472 · function

```
PV::Export::Internal::ExportCollectionToSkeletalMesh::__anon5307dad20d02(const FString& MeshName, int32 InstanceID, int32 VertexStart, int32 VertexCount)
```

Лямбда AST · строки 1472–1480

```
1471 Захват лямбды — [&]
1474 Объявляет — int32 FoliageParentBoneID = FoliageFacade.GetParentBoneID(InstanceID);
1476 Цикл — for (int VertexID = VertexStart; VertexID < VertexCount; ++VertexID)
1478   Вызывает VertexBoneIDs.Add(FoliageParentBoneID)
```

<a id="sym-313480"></a>

## PV::Export::Internal::ExportCollectionToSkeletalMesh::__anon5307dad20e02

Plugins/Experimental/ProceduralVegetationEditor/Source/ProceduralVegetationEditor/Private/Helpers/PVExportHelper.cpp, строка 1481 · function

```
PV::Export::Internal::ExportCollectionToSkeletalMesh::__anon5307dad20e02(float Progress)
```

Лямбда AST · строки 1481–1481

```
1481 Захват лямбды — [&]
1481 Возвращает UpdateStage(EExportMeshStage::CombiningMeshes, Progress)
```

<a id="sym-313481"></a>

## PV::Export::Internal::AttachProceduralVegetationLink

Plugins/Experimental/ProceduralVegetationEditor/Source/ProceduralVegetationEditor/Private/Helpers/PVExportHelper.cpp, строка 1651 · function

```
void PV::Export::Internal::AttachProceduralVegetationLink(UObject * InExportedMesh,const TObjectPtr<UProceduralVegetation> & InProceduralVegetation)
```

AST · строки 1651–1660

```
1653 Если (IInterface_AssetUserData* IAssetUserData = Cast<IInterface_AssetUserData>(InExportedMesh))
1655   Объявляет — UProceduralVegetationLink* Data = NewObject<UProceduralVegetationLink>(InExportedMesh);
1656   Записывает в Data->Source значение InProceduralVegetation
1658   Вызывает IAssetUserData->AddAssetUserData(Data)
```

<a id="sym-313482"></a>

## PV::Export::Internal::AssignBoneIDsToFoliage

Plugins/Experimental/ProceduralVegetationEditor/Source/ProceduralVegetationEditor/Private/Helpers/PVExportHelper.cpp, строка 1662 · function

```
void PV::Export::Internal::AssignBoneIDsToFoliage(const TArray<Facades::FBoneNode> & Bones,FManagedArrayCollection & Collection)
```

AST · строки 1662–1720

```
1664 Вызывает TRACE_CPUPROFILER_EVENT_SCOPE(PV::Export::AssignBoneIDsToFoliage)
1666 Объявляет — Facades::FPointFacade PointFacade(Collection);
1667 Объявляет — Facades::FFoliageFacade FoliageFacade(Collection);
1669 Объявляет — int32 NumInstances = FoliageFacade.NumFoliageEntries();
1671 Объявляет — auto FindBoneById = ( [&](const int32 Id) { const Facades::FBoneNode* BoneNode = Bones.FindByPredicate([Id](const Facades::FBoneNode& Node) { return Node.BoneIndex == Id; }); return BoneNode; });
1680 Цикл — for(int32 Id = 0; Id < NumInstances; Id++)
1682   Объявляет — Facades::FFoliageEntryData Data = FoliageFacade.GetFoliageEntry(Id);
1683   Объявляет — float FoliageLFR = Data.LengthFromRoot;
1685   Объявляет — TArray<int32> BoneIDs;
1686   Перебор — for (Facades::FBoneNode BoneNode : Bones)
1688     Если (Data.BranchId == BoneNode.BranchIndex)
1690       Вызывает BoneIDs.Add(BoneNode.BoneIndex)
1694   Объявляет — bool bBoneIDAssigned = false;
1695   Перебор — for (const int32& BoneId : BoneIDs)
1697     Объявляет — const Facades::FBoneNode* BoneNode = FindBoneById(BoneId);
1698     Вызывает check(BoneNode)
1700     Объявляет — int PointIndex = BoneNode->PointIndex;
1701     Объявляет — const Facades::FBoneNode* BoneParentNode = FindBoneById(BoneNode->ParentBoneIndex);
1703     Объявляет — int ParentPointIndex = BoneParentNode ? BoneParentNode->PointIndex : INDEX_NONE;
1704     Объявляет — float BoneLFR = PointFacade.GetLengthFromRoot(PointIndex);
1705     Объявляет — float BoneParentLFR = PointFacade.GetLengthFromRoot(ParentPointIndex);
1707     Если (FoliageLFR <= BoneLFR && FoliageLFR >= BoneParentLFR)
1709       Вызывает FoliageFacade.SetParentBoneID(Id, BoneId)
1710       Записывает в bBoneIDAssigned значение true
1711       Выходит из ближайшего цикла или switch — break;
1715   Если (!bBoneIDAssigned)
1717     Вызывает UE_LOGF(LogProceduralVegetationEditor, Warning, "No bone assigned for foliage Id {%i} , Branch Bone count {%i}", Id , BoneIDs.Num())
```

<a id="sym-313483"></a>

## PV::Export::Internal::AssignBoneIDsToFoliage::__anon5307dad20f02

Plugins/Experimental/ProceduralVegetationEditor/Source/ProceduralVegetationEditor/Private/Helpers/PVExportHelper.cpp, строка 1672 · function

```
PV::Export::Internal::AssignBoneIDsToFoliage::__anon5307dad20f02(const int32 Id)
```

Лямбда AST · строки 1672–1678

```
1671 Захват лямбды — [&]
1673 Объявляет — const Facades::FBoneNode* BoneNode = Bones.FindByPredicate([Id](const Facades::FBoneNode& Node) { return Node.BoneIndex == Id; });
1677 Возвращает BoneNode
```

<a id="sym-313484"></a>

## PV::Export::Internal::AssignBoneIDsToFoliage::__anon5307dad20f02::__anon5307dad21002

Plugins/Experimental/ProceduralVegetationEditor/Source/ProceduralVegetationEditor/Private/Helpers/PVExportHelper.cpp, строка 1674 · function

```
PV::Export::Internal::AssignBoneIDsToFoliage::__anon5307dad20f02::__anon5307dad21002(const Facades::FBoneNode& Node)
```

Лямбда AST · строки 1674–1676

```
1673 Захват лямбды — [Id]
1675 Возвращает Node.BoneIndex == Id
```

<a id="sym-313485"></a>

## PV::Export::Internal::RemoveUnwantedSkinWeights

Plugins/Experimental/ProceduralVegetationEditor/Source/ProceduralVegetationEditor/Private/Helpers/PVExportHelper.cpp, строка 1722 · function

```
void PV::Export::Internal::RemoveUnwantedSkinWeights(TObjectPtr<UDynamicMesh> DynamicMesh,const FName ProfileName,const TArray<int32> & VertexBoneIDs,int32 FoliageVertexStart,const TArray<Facades::FBoneNode> & BoneNodes)
```

AST с фрагментами · строки 1722–1782

```
1724 Вызывает TRACE_CPUPROFILER_EVENT_SCOPE(PV::Export::RemoveUnwantedSkinWeights)
1726 Объявляет — auto InMesh = DynamicMesh->GetMeshPtr();
1727 Фрагмент с неоднозначным синтаксисом — check(InMesh) const
1728 Объявляет — int32 NumVertices = VertexBoneIDs.Num();
1730 Вызывает DynamicMesh->EditMesh([&](FDynamicMesh3& EditMesh) { UE::Geometry::FDynamicMeshVertexSkinWeightsAttribute *SkinWeights = EditMesh.Attributes()->GetSkinWeightsAttribute(ProfileName); ParallelFor(NumVertices, [&](const int32 VertexIdx) { int32 BoneID = VertexBoneIDs[VertexIdx]; if (BoneID != INDEX_NONE) { int32 ParentBoneID = BoneNodes[BoneID].ParentBoneIndex; UE::AnimationCore::FBoneWeights Weights; SkinWeights->GetValue(VertexIdx, Weights); auto NextBone = BoneNodes.FindByPredicate([&](const Facades::FBoneNode& Node) { return Node.BoneIndex == BoneID + 1 && Node.BranchIndex == BoneNodes[BoneID].BranchIndex; }); for (int32 WeightID = Weights.Num() - 1 ; WeightID >= 0; WeightID--) { auto Weight = Weights[WeightID]; bool bValidBone = (Weight.GetBoneIndex() == ParentBoneID); bValidBone |= (Weight.GetBoneIndex() == BoneID); bValidBone |= NextBone && (Weight.GetBoneIndex() == NextBone->BoneIndex); if (!bValidBone || VertexIdx > FoliageVertexStart || BoneID == 0) { UE::AnimationCore::FBoneWeightsSettings Settings; Settings.SetNormalizeType(UE::AnimationCore::EBoneWeightNormalizeType::Always); Weights.RemoveBoneWeight(Weight.GetBoneIndex(),Settings); } } if (VertexIdx > FoliageVertexStart || BoneID == 0 || Weights.Num() == 0) { UE::AnimationCore::FBoneWeightsSettings Settings; Settings.SetNormalizeType(UE::AnimationCore::EBoneWeightNormalizeType::Always); Weights.SetBoneWeight(UE::AnimationCore::FBoneWeight(BoneID, 1.0f), Settings); } SkinWeights->SetNewValue(VertexIdx, Weights); } else { UE_LOGF(LogProceduralVegetationEditor, Log, "Invalid bone index found while removing bones for vertex %i", VertexIdx); } }); }, EDynamicMeshChangeType::GeneralEdit, EDynamicMeshAttributeChangeFlags::Unknown, false)
```

<a id="sym-313486"></a>

## PV::Export::Internal::RemoveUnwantedSkinWeights::__anon5307dad21102

Plugins/Experimental/ProceduralVegetationEditor/Source/ProceduralVegetationEditor/Private/Helpers/PVExportHelper.cpp, строка 1731 · function

```
PV::Export::Internal::RemoveUnwantedSkinWeights::__anon5307dad21102(FDynamicMesh3& EditMesh)
```

Лямбда AST · строки 1731–1781

```
1730 Захват лямбды — [&]
1732 Объявляет — UE::Geometry::FDynamicMeshVertexSkinWeightsAttribute *SkinWeights = EditMesh.Attributes()->GetSkinWeightsAttribute(ProfileName);
1734 Вызывает ParallelFor(NumVertices, [&](const int32 VertexIdx) { int32 BoneID = VertexBoneIDs[VertexIdx]; if (BoneID != INDEX_NONE) { int32 ParentBoneID = BoneNodes[BoneID].ParentBoneIndex; UE::AnimationCore::FBoneWeights Weights; SkinWeights->GetValue(VertexIdx, Weights); auto NextBone = BoneNodes.FindByPredicate([&](const Facades::FBoneNode& Node) { return Node.BoneIndex == BoneID + 1 && Node.BranchIndex == BoneNodes[BoneID].BranchIndex; }); for (int32 WeightID = Weights.Num() - 1 ; WeightID >= 0; WeightID--) { auto Weight = Weights[WeightID]; bool bValidBone = (Weight.GetBoneIndex() == ParentBoneID); bValidBone |= (Weight.GetBoneIndex() == BoneID); bValidBone |= NextBone && (Weight.GetBoneIndex() == NextBone->BoneIndex); if (!bValidBone || VertexIdx > FoliageVertexStart || BoneID == 0) { UE::AnimationCore::FBoneWeightsSettings Settings; Settings.SetNormalizeType(UE::AnimationCore::EBoneWeightNormalizeType::Always); Weights.RemoveBoneWeight(Weight.GetBoneIndex(),Settings); } } if (VertexIdx > FoliageVertexStart || BoneID == 0 || Weights.Num() == 0) { UE::AnimationCore::FBoneWeightsSettings Settings; Settings.SetNormalizeType(UE::AnimationCore::EBoneWeightNormalizeType::Always); Weights.SetBoneWeight(UE::AnimationCore::FBoneWeight(BoneID, 1.0f), Settings); } SkinWeights->SetNewValue(VertexIdx, Weights); } else { UE_LOGF(LogProceduralVegetationEditor, Log, "Invalid bone index found while removing bones for vertex %i", VertexIdx); } })
```

<a id="sym-313487"></a>

## PV::Export::Internal::RemoveUnwantedSkinWeights::__anon5307dad21102::__anon5307dad21202

Plugins/Experimental/ProceduralVegetationEditor/Source/ProceduralVegetationEditor/Private/Helpers/PVExportHelper.cpp, строка 1735 · function

```
PV::Export::Internal::RemoveUnwantedSkinWeights::__anon5307dad21102::__anon5307dad21202(const int32 VertexIdx)
```

Лямбда AST · строки 1735–1779

```
1734 Захват лямбды — [&]
1736 Объявляет — int32 BoneID = VertexBoneIDs[VertexIdx];
1738 Если (BoneID != INDEX_NONE)
1740   Объявляет — int32 ParentBoneID = BoneNodes[BoneID].ParentBoneIndex;
1742   Объявляет — UE::AnimationCore::FBoneWeights Weights;
1743   Вызывает SkinWeights->GetValue(VertexIdx, Weights)
1745   Объявляет — auto NextBone = BoneNodes.FindByPredicate([&](const Facades::FBoneNode& Node) { return Node.BoneIndex == BoneID + 1 && Node.BranchIndex == BoneNodes[BoneID].BranchIndex; });
1750   Цикл — for (int32 WeightID = Weights.Num() - 1 ; WeightID >= 0; WeightID--)
1752     Объявляет — auto Weight = Weights[WeightID];
1754     Объявляет — bool bValidBone = (Weight.GetBoneIndex() == ParentBoneID);
1755     Обновляет bValidBone операцией |= с (Weight.GetBoneIndex() == BoneID)
1756     Обновляет bValidBone операцией |= с NextBone && (Weight.GetBoneIndex() == NextBone->BoneIndex)
1758     Если (!bValidBone || VertexIdx > FoliageVertexStart || BoneID == 0)
1760       Объявляет — UE::AnimationCore::FBoneWeightsSettings Settings;
1761       Вызывает Settings.SetNormalizeType(UE::AnimationCore::EBoneWeightNormalizeType::Always)
1762       Вызывает Weights.RemoveBoneWeight(Weight.GetBoneIndex(),Settings)
1766   Если (VertexIdx > FoliageVertexStart || BoneID == 0 || Weights.Num() == 0)
1768     Объявляет — UE::AnimationCore::FBoneWeightsSettings Settings;
1769     Вызывает Settings.SetNormalizeType(UE::AnimationCore::EBoneWeightNormalizeType::Always)
1770     Вызывает Weights.SetBoneWeight(UE::AnimationCore::FBoneWeight(BoneID, 1.0f), Settings)
1773   Вызывает SkinWeights->SetNewValue(VertexIdx, Weights)
1775 Иначе
1777   Вызывает UE_LOGF(LogProceduralVegetationEditor, Log, "Invalid bone index found while removing bones for vertex %i", VertexIdx)
```

<a id="sym-313488"></a>

## PV::Export::Internal::RemoveUnwantedSkinWeights::__anon5307dad21102::__anon5307dad21202::__anon5307dad21302

Plugins/Experimental/ProceduralVegetationEditor/Source/ProceduralVegetationEditor/Private/Helpers/PVExportHelper.cpp, строка 1746 · function

```
PV::Export::Internal::RemoveUnwantedSkinWeights::__anon5307dad21102::__anon5307dad21202::__anon5307dad21302(const Facades::FBoneNode& Node)
```

Лямбда AST · строки 1746–1748

```
1745 Захват лямбды — [&]
1747 Возвращает Node.BoneIndex == BoneID + 1 && Node.BranchIndex == BoneNodes[BoneID].BranchIndex
```

<a id="sym-313489"></a>

## PV::Export::Internal::SetupPhysicAsset

Plugins/Experimental/ProceduralVegetationEditor/Source/ProceduralVegetationEditor/Private/Helpers/PVExportHelper.cpp, строка 1784 · function

```
void PV::Export::Internal::SetupPhysicAsset(const FManagedArrayCollection & Collection,const EPVCollisionGeneration & CollisionGeneration,UPhysicsAsset * PhysicsAsset,TArray<Facades::FBoneNode> InBones)
```

AST · строки 1784–1862

```
1786 Если (!PhysicsAsset)
1788   Вызывает UE_LOGF(LogProceduralVegetationEditor, Warning, "No physics asset specified to create physics bodies")
1789   Завершает вызов без значения
1792 Объявляет — TArray<TObjectPtr<USkeletalBodySetup>> SkeletalBodySetups;
1794 Объявляет — TArray<Facades::FBoneNode> ReducedBones;
1795 Объявляет — Facades::FBoneFacade BoneFacade = Facades::FBoneFacade(Collection);
1796 Объявляет — Facades::FPointFacade PointFacade = Facades::FPointFacade(Collection);
1797 Объявляет — Facades::FPlantFacade PlantFacade = Facades::FPlantFacade(Collection);
1799 Вызывает BoneFacade.CreateBoneData(ReducedBones, 1.0, false)
1801 Перебор — for (const Facades::FBoneNode& Node : ReducedBones)
1803   Объявляет — USkeletalBodySetup* BodySetup = NewObject<USkeletalBodySetup>(PhysicsAsset);
1805   Объявляет — auto MappedBone = InBones.FindByPredicate([Node](const Facades::FBoneNode& IterNode){ return Node.PointIndex == IterNode.PointIndex; });
1807   Если (!MappedBone)
1809     Вызывает UE_LOGF(LogProceduralVegetationEditor, Log, "MappedBone not found for BodySetup")
1810     Переходит к следующей итерации — continue;
1813   Если (!InBones.IsValidIndex(MappedBone->ParentBoneIndex))
1815     Вызывает UE_LOGF(LogProceduralVegetationEditor, Log, "MapedBone not found for BodySetup")
1816     Переходит к следующей итерации — continue;
1819   Объявляет — bool bTrunk = PlantFacade.IsTrunkIndex(Node.BranchIndex);
1821   Если (bTrunk || CollisionGeneration == EPVCollisionGeneration::AllGenerations)
1823     Записывает в BodySetup->BoneName значение MappedBone->BoneName
1825     Объявляет — FKSphylElem Element;
1827     Объявляет — FVector BasePosition = Node.AbsolutePosition;
1828     Объявляет — float Radius = PointFacade.GetPointScale(Node.PointIndex);
1829     Если (ReducedBones.IsValidIndex(Node.ParentBoneIndex))
1831       Записывает в BasePosition значение ReducedBones[Node.ParentBoneIndex].AbsolutePosition
1832       Записывает в Radius значение PointFacade.GetPointScale(Node.ParentBoneIndex)
1835     Объявляет — float Length = FVector::Dist(Node.AbsolutePosition , BasePosition);
1836     Записывает в Element.Length значение Length
1837     Записывает в Element.Radius значение Radius * 1.25f
1839     Объявляет — FVector Direction = (BasePosition - Node.AbsolutePosition);
1840     Вызывает Direction.Normalize()
1842     Объявляет — FVector Axis = FVector::UpVector;
1843     Объявляет — FQuat Quat = FQuat::FindBetween(Axis, Direction);
1845     Записывает в Element.Center значение Direction * Length * 0.5
1846     Записывает в Element.Rotation значение Quat.Rotator()
1848     Если (Element.Length > 0)
1850       Вызывает BodySetup->AggGeom.SphylElems.Add(Element)
1851       Записывает в BodySetup->CollisionTraceFlag значение CTF_UseSimpleAsComplex
1852       Вызывает BodySetup->CreatePhysicsMeshes()
1853       Вызывает SkeletalBodySetups.Add(BodySetup)
1858 Записывает в PhysicsAsset->SkeletalBodySetups значение SkeletalBodySetups
1859 Вызывает PhysicsAsset->UpdateBodySetupIndexMap()
1860 Вызывает PhysicsAsset->UpdateBoundsBodiesArray()
1861 Вызывает FEditorSupportDelegates::RedrawAllViewports.Broadcast()
```

<a id="sym-313490"></a>

## PV::Export::Internal::SetupPhysicAsset::__anon5307dad21402

Plugins/Experimental/ProceduralVegetationEditor/Source/ProceduralVegetationEditor/Private/Helpers/PVExportHelper.cpp, строка 1805 · function

```
PV::Export::Internal::SetupPhysicAsset::__anon5307dad21402(const Facades::FBoneNode& IterNode)
```

Лямбда AST · строки 1805–1805

```
1805 Захват лямбды — [Node]
1805 Возвращает Node.PointIndex == IterNode.PointIndex
```

<a id="sym-313491"></a>

## PV::Export::ExportCollectionAsMesh

Plugins/Experimental/ProceduralVegetationEditor/Source/ProceduralVegetationEditor/Private/Helpers/PVExportHelper.cpp, строка 1867 · function

```
EExportResult PV::Export::ExportCollectionAsMesh(const TObjectPtr<UProceduralVegetation> InProceduralVegetation,const FManagedArrayCollection & Collection,const TObjectPtr<UPVExportEntry> & ExportEntry,TArray<FString> & OutCreatedAssets,const FStatusReportCallback & StatusReportCallback)
```

AST · строки 1867–2056

```
1875 Вызывает TRACE_CPUPROFILER_EVENT_SCOPE(PV::Export::ExportCollectionAsMesh)
1877 Объявляет — const FPVExportParams& ExportParams = ExportEntry->Settings->ExportSettings;
1879 Объявляет — TArray<UPackage*> ModifiedPackages;
1881 Объявляет — const FDateTime ExportStartTime = FDateTime::Now();
1882 Объявляет — TArray<FAnalyticsEventAttribute> AnalyticsEventAttribute = Analytics::GatherExportCommonAttributes(Collection, ExportParams);
1883 Вызывает Analytics::SendExportStartEvent(AnalyticsEventAttribute)
1885 Объявляет — const auto ExitWithResult = [&](EExportResult InResult)->EExportResult { const static auto ExportResultToAnalyticsResult = [](EExportResult InExportResult)->PV::Analytics::EExportResult { switch (InExportResult) { case EExportResult::Success: return PV::Analytics::EExportResult::Success; case EExportResult::Fail: return PV::Analytics::EExportResult::Failed; case EExportResult::Cancelled: return PV::Analytics::EExportResult::Failed; case EExportResult::Skipped: return PV::Analytics::EExportResult::Skipped; } ensure(false); return PV::Analytics::EExportResult::Failed; }; if (InResult != EExportResult::Success) { Internal::CleanupPackages(ModifiedPackages); } const double ExportTime = (FDateTime::Now() - ExportStartTime).GetTotalSeconds(); Analytics::SendExportFinishedEvent(MoveTemp(AnalyticsEventAttribute), ExportTime, ExportResultToAnalyticsResult(InResult)); return InResult; };
1914 Объявляет — const auto ExitWithAssetPathResult = [&](Internal::EGetValidAssetPathResult InAssetPathResult)->EExportResult { if (InAssetPathResult == Internal::EGetValidAssetPathResult::SkipAsset) { return ExitWithResult(EExportResult::Skipped); } return ExitWithResult(EExportResult::Fail); };
1924 Объявляет — Internal::EGetValidAssetPathResult AssetPathResult;
1926 Объявляет — FString MeshName = ExportParams.MeshName.ToString();
1927 Объявляет — FString MeshPackageName = ExportParams.GetOutputMeshPackagePath();
1928 Записывает в AssetPathResult значение Internal::GetValidAssetPath(ExportParams.ReplacePolicy, ExportParams.GetMeshClass(), MeshPackageName, MeshName)
1929 Если (AssetPathResult != Internal::EGetValidAssetPathResult::Success)
1931   Возвращает ExitWithAssetPathResult(AssetPathResult)
1934 Объявляет — const bool bCreateNaniteFoliage = ExportParams.bCreateNaniteFoliage && NaniteAssembliesSupported();
1935 Объявляет — const bool bShouldExportFoliage = ExportEntry->bExportFoliage;
1937 Если (ExportParams.ExportMeshType == EPVExportMeshType::StaticMesh)
1939   Объявляет — const TObjectPtr<UStaticMesh> ExportMesh = NewObject<UStaticMesh>(Internal::CreateAssetPackage(MeshPackageName), NAME_None, RF_Public | RF_Standalone);
1941   Если (!PV::Export::Internal::ExportCollectionToStaticMesh( ExportMesh, Collection, ExportParams.NaniteShapePreservation, bCreateNaniteFoliage, bShouldExportFoliage, ExportParams.bCollision, ModifiedPackages, StatusReportCallback ))
1952     Вызывает ExportMesh->MarkAsGarbage()
1953     Возвращает ExitWithResult(EExportResult::Cancelled)
1956   Вызывает Internal::ReplaceAssetInPackage(ExportMesh)
1957   Вызывает ModifiedPackages.Add(ExportMesh->GetOutermost())
1959   Вызывает OutCreatedAssets.Add(MeshPackageName)
1961   Вызывает Internal::AttachProceduralVegetationLink(ExportMesh, InProceduralVegetation)
1963 Иначе
1963   Если (ExportParams.ExportMeshType == EPVExportMeshType::SkeletalMesh)
1965     Объявляет — FString SkeletonName = ExportParams.GetOutputSkeletonName();
1966     Объявляет — FString SkeletonPackageName = ExportParams.GetOutputSkeletonPackagePath();
1967     Записывает в AssetPathResult значение Internal::GetValidAssetPath(ExportParams.ReplacePolicy, USkeleton::StaticClass(), SkeletonPackageName, SkeletonName)
1968     Если (AssetPathResult != Internal::EGetValidAssetPathResult::Success)
1970       Возвращает ExitWithAssetPathResult(AssetPathResult)
1973     Объявляет — const TObjectPtr<USkeletalMesh> ExportMesh = NewObject<USkeletalMesh>(Internal::CreateAssetPackage(MeshPackageName), NAME_None, RF_Standalone | RF_Public);
1974     Объявляет — const TObjectPtr<USkeleton> ExportSkeleton = NewObject<USkeleton>(Internal::CreateAssetPackage(SkeletonPackageName), NAME_None, RF_Standalone | RF_Public);
1976     Вызывает ExportMesh->SetSkeleton(ExportSkeleton)
1978     Объявляет — FString PhysicsAssetName = ExportParams.GetOutputPhysicsAssetName();
1979     Объявляет — FString PhysicsPackageName = ExportParams.GetOutputPhysicsAssetPackagePath();
1980     Записывает в AssetPathResult значение Internal::GetValidAssetPath(ExportParams.ReplacePolicy, UPhysicsAsset::StaticClass(), PhysicsPackageName, PhysicsAssetName)
1981     Если (AssetPathResult != Internal::EGetValidAssetPathResult::Success)
1983       Возвращает ExitWithAssetPathResult(AssetPathResult)
1986     Объявляет — TObjectPtr<UPhysicsAsset> PhysicsAsset = nullptr;
1987     Если (ExportParams.IsCollisionEnable())
1989       Записывает в PhysicsAsset значение NewObject<UPhysicsAsset>(Internal::CreateAssetPackage(PhysicsPackageName), NAME_None, RF_Standalone | RF_Public)
1990       Вызывает ExportMesh->SetPhysicsAsset(PhysicsAsset)
1991       Вызывает PhysicsAsset->SetPreviewMesh(ExportMesh, false)
1994     Если (!PV::Export::Internal::ExportCollectionToSkeletalMesh( ExportMesh, Collection, ExportParams.NaniteShapePreservation, ExportParams.WindSettings, PhysicsAsset, bCreateNaniteFoliage, bShouldExportFoliage, ExportParams.CollisionGeneration, ModifiedPackages, StatusReportCallback ))
2007       Вызывает ExportMesh->SetSkeleton(nullptr)
2008       Если (PhysicsAsset)
2010         Вызывает ExportMesh->SetPhysicsAsset(nullptr)
2011         Вызывает PhysicsAsset->MarkAsGarbage()
2014       Вызывает ExportSkeleton->MarkAsGarbage()
2015       Вызывает ExportMesh->MarkAsGarbage()
2017       Возвращает ExitWithResult(EExportResult::Cancelled)
2020     Если (PhysicsAsset)
2022       Вызывает Internal::ReplaceAssetInPackage(PhysicsAsset)
2023       Вызывает ModifiedPackages.Add(PhysicsAsset->GetOutermost())
2025       Вызывает OutCreatedAssets.Add(PhysicsPackageName)
2026       Вызывает Internal::AttachProceduralVegetationLink(PhysicsAsset, InProceduralVegetation)
2029     Вызывает Internal::ReplaceAssetInPackage(ExportSkeleton)
2030     Вызывает Internal::ReplaceAssetInPackage(ExportMesh)
2031     Вызывает ModifiedPackages.Add(ExportMesh->GetOutermost())
2032     Вызывает ModifiedPackages.Add(ExportSkeleton->GetOutermost())
2034     Вызывает OutCreatedAssets.Add(MeshPackageName)
2035     Вызывает OutCreatedAssets.Add(SkeletonPackageName)
2037     Вызывает Internal::AttachProceduralVegetationLink(ExportMesh, InProceduralVegetation)
2038     Вызывает Internal::AttachProceduralVegetationLink(ExportSkeleton, InProceduralVegetation)
2041 Перебор — for (UPackage* Package : ModifiedPackages)
2043   Вызывает Package->MarkPackageDirty()
2045   Если (Package->HasAnyPackageFlags(PKG_NewlyCreated))
2047     Объявляет — UObject* Asset = Package->FindAssetInPackage();
2048     Если (Asset)
2050       Вызывает IAssetRegistry::Get()->AssetCreated(Asset)
2055 Возвращает ExitWithResult(EExportResult::Success)
```

<a id="sym-313492"></a>

## PV::Export::ExportCollectionAsMesh::__anon5307dad21502

Plugins/Experimental/ProceduralVegetationEditor/Source/ProceduralVegetationEditor/Private/Helpers/PVExportHelper.cpp, строка 1886 · function

```
EExportResult PV::Export::ExportCollectionAsMesh::__anon5307dad21502(EExportResult InResult)
```

Лямбда AST · строки 1886–1912

```
1885 Захват лямбды — [&]
1887 Объявляет — const static auto ExportResultToAnalyticsResult = [](EExportResult InExportResult)->PV::Analytics::EExportResult { switch (InExportResult) { case EExportResult::Success: return PV::Analytics::EExportResult::Success; case EExportResult::Fail: return PV::Analytics::EExportResult::Failed; case EExportResult::Cancelled: return PV::Analytics::EExportResult::Failed; case EExportResult::Skipped: return PV::Analytics::EExportResult::Skipped; } ensure(false); return PV::Analytics::EExportResult::Failed; };
1904 Если (InResult != EExportResult::Success)
1906   Вызывает Internal::CleanupPackages(ModifiedPackages)
1909 Объявляет — const double ExportTime = (FDateTime::Now() - ExportStartTime).GetTotalSeconds();
1910 Вызывает Analytics::SendExportFinishedEvent(MoveTemp(AnalyticsEventAttribute), ExportTime, ExportResultToAnalyticsResult(InResult))
1911 Возвращает InResult
```

<a id="sym-313493"></a>

## PV::Export::ExportCollectionAsMesh::__anon5307dad21502::__anon5307dad21602

Plugins/Experimental/ProceduralVegetationEditor/Source/ProceduralVegetationEditor/Private/Helpers/PVExportHelper.cpp, строка 1888 · function

```
PV::Analytics::EExportResult PV::Export::ExportCollectionAsMesh::__anon5307dad21502::__anon5307dad21602(EExportResult InExportResult)
```

Лямбда AST · строки 1888–1902

```
1887 Захват лямбды — []
1889 Выбор ветви — switch (InExportResult)
1891   Ветка EExportResult::Success
1892     Возвращает PV::Analytics::EExportResult::Success
1893   Ветка EExportResult::Fail
1894     Возвращает PV::Analytics::EExportResult::Failed
1895   Ветка EExportResult::Cancelled
1896     Возвращает PV::Analytics::EExportResult::Failed
1897   Ветка EExportResult::Skipped
1898     Возвращает PV::Analytics::EExportResult::Skipped
1900 Вызывает ensure(false)
1901 Возвращает PV::Analytics::EExportResult::Failed
```

<a id="sym-313494"></a>

## PV::Export::ExportCollectionAsMesh::__anon5307dad21702

Plugins/Experimental/ProceduralVegetationEditor/Source/ProceduralVegetationEditor/Private/Helpers/PVExportHelper.cpp, строка 1915 · function

```
EExportResult PV::Export::ExportCollectionAsMesh::__anon5307dad21702(Internal::EGetValidAssetPathResult InAssetPathResult)
```

Лямбда AST · строки 1915–1922

```
1914 Захват лямбды — [&]
1916 Если (InAssetPathResult == Internal::EGetValidAssetPathResult::SkipAsset)
1918   Возвращает ExitWithResult(EExportResult::Skipped)
1921 Возвращает ExitWithResult(EExportResult::Fail)
```

<a id="sym-313495"></a>

## PV::Export::ExportCollectionAsMesh

Plugins/Experimental/ProceduralVegetationEditor/Source/ProceduralVegetationEditor/Private/Helpers/PVExportHelper.h, строка 41 · prototype

```
EExportResult PV::Export::ExportCollectionAsMesh(const TObjectPtr<UProceduralVegetation> InProceduralVegetation,const FManagedArrayCollection & Collection,const TObjectPtr<UPVExportEntry> & ExportEntry,TArray<FString> & OutCreatedAssets,const FStatusReportCallback & StatusReportCallback)
```

[Разбор связанной реализации](symbols-0314.md#sym-313491)

<a id="sym-313496"></a>

## PV::Export::Internal::CollectionToDynamicMesh

Plugins/Experimental/ProceduralVegetationEditor/Source/ProceduralVegetationEditor/Private/Helpers/PVExportHelper.h, строка 54 · prototype

```
TObjectPtr<UDynamicMesh> PV::Export::Internal::CollectionToDynamicMesh(const FManagedArrayCollection & Collection)
```

[Разбор связанной реализации](symbols-0314.md#sym-313451)

<a id="sym-313497"></a>

## PV::Export::Internal::GetCopyMeshToAssetOptions

Plugins/Experimental/ProceduralVegetationEditor/Source/ProceduralVegetationEditor/Private/Helpers/PVExportHelper.h, строка 56 · prototype

```
FGeometryScriptCopyMeshToAssetOptions PV::Export::Internal::GetCopyMeshToAssetOptions(const TArray<TObjectPtr<UMaterialInterface>> & InMaterials,const FMeshNaniteSettings & InNaniteSettings,const ENaniteShapePreservation InShapePreservation)
```

[Разбор связанной реализации](symbols-0314.md#sym-313453)

<a id="sym-313498"></a>

## PV::Export::Internal::CombineMeshInstancesToDynamicMesh

Plugins/Experimental/ProceduralVegetationEditor/Source/ProceduralVegetationEditor/Private/Helpers/PVExportHelper.h, строка 62 · prototype

```
bool PV::Export::Internal::CombineMeshInstancesToDynamicMesh(const FManagedArrayCollection & Collection,UDynamicMesh * DynamicMesh,TArray<TObjectPtr<UMaterialInterface>> & Materials,const FMeshInstanceCombined & OnMeshInstanceCombined,const TFunction<bool (float)> & OnProgressUpdated)
```

[Разбор связанной реализации](symbols-0314.md#sym-313457)

<a id="sym-313499"></a>

## PV::Export::Internal::BuildNaniteAssemblyData

Plugins/Experimental/ProceduralVegetationEditor/Source/ProceduralVegetationEditor/Private/Helpers/PVExportHelper.h, строка 70 · prototype

```
void PV::Export::Internal::BuildNaniteAssemblyData(const FManagedArrayCollection & Collection,UStaticMesh * StaticMesh,TArray<UPackage * > & OutModifiedPackages)
```

[Разбор связанной реализации](symbols-0314.md#sym-313463)

<a id="sym-313500"></a>

## PV::Export::Internal::AddNodeToBuilder

Plugins/Experimental/ProceduralVegetationEditor/Source/ProceduralVegetationEditor/Private/Helpers/PVExportHelper.h, строка 76 · prototype

```
void PV::Export::Internal::AddNodeToBuilder(FNaniteAssemblyDataBuilder & AssemblyBuilder,const FManagedArrayCollection & Collection,const TMap<FString,int32> & InMeshNamePartMap,const TMap<FString,TArray<TObjectPtr<UMaterialInterface>>> & InMeshMaterialsMap)
```

[Разбор связанной реализации](symbols-0314.md#sym-313468)

<a id="sym-313501"></a>

## PV::Export::Internal::ExportCollectionToStaticMesh

Plugins/Experimental/ProceduralVegetationEditor/Source/ProceduralVegetationEditor/Private/Helpers/PVExportHelper.h, строка 83 · prototype

```
bool PV::Export::Internal::ExportCollectionToStaticMesh(TObjectPtr<UStaticMesh> ExportMesh,const FManagedArrayCollection & Collection,ENaniteShapePreservation InShapePreservation,bool bBuildNaniteAssemblies,bool bShouldExportFoliage,bool bCollision,TArray<UPackage * > & OutModifiedPackages,const FStatusReportCallback & StatusReportCallback)
```

[Разбор связанной реализации](symbols-0314.md#sym-313472)

<a id="sym-313502"></a>

## PV::Export::Internal::ExportCollectionToSkeletalMesh

Plugins/Experimental/ProceduralVegetationEditor/Source/ProceduralVegetationEditor/Private/Helpers/PVExportHelper.h, строка 94 · prototype

```
bool PV::Export::Internal::ExportCollectionToSkeletalMesh(TObjectPtr<USkeletalMesh> ExportMesh,const FManagedArrayCollection & Collection,ENaniteShapePreservation InShapePreservation,TObjectPtr<const UPVWindSettings> InWindSettings,TObjectPtr<UPhysicsAsset> InPhysicsAsset,bool bBuildNaniteAssemblies,bool bShouldExportFoliage,EPVCollisionGeneration CollisionGeneration,TArray<UPackage * > & OutModifiedPackages,const FStatusReportCallback & StatusReportCallback)
```

[Разбор связанной реализации](symbols-0314.md#sym-313477)

<a id="sym-313503"></a>

## PV::Export::Internal::AttachProceduralVegetationLink

Plugins/Experimental/ProceduralVegetationEditor/Source/ProceduralVegetationEditor/Private/Helpers/PVExportHelper.h, строка 107 · prototype

```
void PV::Export::Internal::AttachProceduralVegetationLink(UObject * InExportedMesh,const TObjectPtr<UProceduralVegetation> & InProceduralVegetation)
```

[Разбор связанной реализации](symbols-0314.md#sym-313481)

<a id="sym-313504"></a>

## PV::Export::Internal::AssignBoneIDsToFoliage

Plugins/Experimental/ProceduralVegetationEditor/Source/ProceduralVegetationEditor/Private/Helpers/PVExportHelper.h, строка 109 · prototype

```
void PV::Export::Internal::AssignBoneIDsToFoliage(const TArray<Facades::FBoneNode> & Bones,FManagedArrayCollection & Collection)
```

[Разбор связанной реализации](symbols-0314.md#sym-313482)

<a id="sym-313505"></a>

## PV::Export::Internal::RemoveUnwantedSkinWeights

Plugins/Experimental/ProceduralVegetationEditor/Source/ProceduralVegetationEditor/Private/Helpers/PVExportHelper.h, строка 111 · prototype

```
void PV::Export::Internal::RemoveUnwantedSkinWeights(TObjectPtr<UDynamicMesh> DynamicMesh,const FName ProfileName,const TArray<int32> & VertexBoneIDs,int32 FoliageVertexStart,const TArray<Facades::FBoneNode> & BoneNodes)
```

[Разбор связанной реализации](symbols-0314.md#sym-313485)

<a id="sym-313506"></a>

## PV::Export::Internal::SetupPhysicAsset

Plugins/Experimental/ProceduralVegetationEditor/Source/ProceduralVegetationEditor/Private/Helpers/PVExportHelper.h, строка 114 · prototype

```
void PV::Export::Internal::SetupPhysicAsset(const FManagedArrayCollection & Collection,const EPVCollisionGeneration & CollisionGeneration,UPhysicsAsset * PhysicsAsset,TArray<Facades::FBoneNode> InBones)
```

[Разбор связанной реализации](symbols-0314.md#sym-313489)

<a id="sym-313507"></a>

## PV::Export::Internal::ConvertToDefaultSkeletalMesh

Plugins/Experimental/ProceduralVegetationEditor/Source/ProceduralVegetationEditor/Private/Helpers/PVExportHelper.h, строка 116 · prototype

```
bool PV::Export::Internal::ConvertToDefaultSkeletalMesh(USkeletalMesh * SkeletalMesh,FDynamicMesh3 & Mesh,const TArray<TObjectPtr<UMaterialInterface>> & Materials)
```

[Разбор связанной реализации](symbols-0314.md#sym-313470)

<a id="sym-313508"></a>

## PV::Graph::GetNodeSettings

Plugins/Experimental/ProceduralVegetationEditor/Source/ProceduralVegetationEditor/Private/Helpers/PVGraphHelpers.cpp, строка 15 · function

```
UPVBaseSettings * PV::Graph::GetNodeSettings(const UPCGNode * InNode)
```

AST · строки 15–20

```
17 Возвращает InNode ? Cast<UPVBaseSettings>(InNode->GetSettings()) : nullptr
```

<a id="sym-313509"></a>

## PV::Graph::GetRenderSettings

Plugins/Experimental/ProceduralVegetationEditor/Source/ProceduralVegetationEditor/Private/Helpers/PVGraphHelpers.cpp, строка 22 · function

```
IPVRenderSettings * PV::Graph::GetRenderSettings(const UPCGNode * InNode)
```

AST · строки 22–33

```
24 Если (InNode && InNode->GetSettings())
26   Если (InNode->GetSettings()->Implements<UPVRenderSettings>())
28     Возвращает Cast<IPVRenderSettings>(InNode->GetSettings())
32 Возвращает nullptr
```

<a id="sym-313510"></a>

## PV::Graph::GetInPinFromNode

Plugins/Experimental/ProceduralVegetationEditor/Source/ProceduralVegetationEditor/Private/Helpers/PVGraphHelpers.cpp, строка 35 · function

```
UPCGPin * PV::Graph::GetInPinFromNode(UPCGNode * InNode)
```

AST · строки 35–40

```
37 Возвращает InNode ? InNode->GetInputPin(PCGPinConstants::DefaultInputLabel) : nullptr
```

<a id="sym-313511"></a>

## PV::Graph::GetOutPinFromNode

Plugins/Experimental/ProceduralVegetationEditor/Source/ProceduralVegetationEditor/Private/Helpers/PVGraphHelpers.cpp, строка 42 · function

```
UPCGPin * PV::Graph::GetOutPinFromNode(UPCGNode * InNode)
```

AST · строки 42–72

```
44 Если (!InNode)
46   Возвращает nullptr
49 Объявляет — auto CanCarryData = [](const UPCGPin* InPin) { return InPin && !InPin->Properties.bInvisiblePin && !InPin->Properties.IsDatalessPin(); };
54 Объявляет — UPCGPin* DefaultPin = InNode->GetOutputPin(PCGPinConstants::DefaultOutputLabel);
55 Если (CanCarryData(DefaultPin))
57   Возвращает DefaultPin
63 Перебор — for (const TObjectPtr<UPCGPin>& Pin : InNode->GetOutputPins())
65   Если (CanCarryData(Pin))
67     Возвращает Pin
71 Возвращает DefaultPin
```

<a id="sym-313512"></a>

## PV::Graph::GetOutPinFromNode::__anonbe35d7d50102

Plugins/Experimental/ProceduralVegetationEditor/Source/ProceduralVegetationEditor/Private/Helpers/PVGraphHelpers.cpp, строка 50 · function

```
PV::Graph::GetOutPinFromNode::__anonbe35d7d50102(const UPCGPin* InPin)
```

Лямбда AST · строки 50–52

```
49 Захват лямбды — []
51 Возвращает InPin && !InPin->Properties.bInvisiblePin && !InPin->Properties.IsDatalessPin()
```

<a id="sym-313513"></a>

## PV::Graph::GetUpstreamPin

Plugins/Experimental/ProceduralVegetationEditor/Source/ProceduralVegetationEditor/Private/Helpers/PVGraphHelpers.cpp, строка 74 · function

```
UPCGPin * PV::Graph::GetUpstreamPin(UPCGPin * InPin)
```

AST · строки 74–79

```
76 Возвращает (InPin && InPin->Edges.Num()) ? InPin->Edges[0]->InputPin : nullptr
```

<a id="sym-313514"></a>

## PV::Graph::GetDownstreamPin

Plugins/Experimental/ProceduralVegetationEditor/Source/ProceduralVegetationEditor/Private/Helpers/PVGraphHelpers.cpp, строка 81 · function

```
UPCGPin * PV::Graph::GetDownstreamPin(UPCGPin * InPin)
```

AST · строки 81–86

```
83 Возвращает (InPin && InPin->Edges.Num()) ? InPin->Edges[0]->OutputPin : nullptr
```

<a id="sym-313515"></a>

## PV::Graph::GetAllPVPinsFromNode

Plugins/Experimental/ProceduralVegetationEditor/Source/ProceduralVegetationEditor/Private/Helpers/PVGraphHelpers.cpp, строка 88 · function

```
TArray<TObjectPtr<UPCGPin>> PV::Graph::GetAllPVPinsFromNode(const UPCGNode * InNode)
```

AST · строки 88–112

```
90 Объявляет — static TArray PinTypes = { FPCGDataTypeIdentifier{FPVDataTypeInfoGrowth::AsId()}, FPCGDataTypeIdentifier{FPVDataTypeInfoMesh::AsId()} };
95 Объявляет — TArray<TObjectPtr<UPCGPin>> AllPins;
96 Перебор — for (TObjectPtr<UPCGPin> OutputPin : InNode->GetOutputPins())
98   Если (PinTypes.Contains(OutputPin->GetCurrentTypesID()))
100     Вызывает AllPins.Add(OutputPin)
103 Перебор — for (TObjectPtr<UPCGPin> InputPin : InNode->GetInputPins())
105   Если (PinTypes.Contains(InputPin->GetCurrentTypesID()))
107     Вызывает AllPins.Add(InputPin)
111 Возвращает AllPins
```

<a id="sym-313516"></a>

## PV::Graph::GetNodeSettings

Plugins/Experimental/ProceduralVegetationEditor/Source/ProceduralVegetationEditor/Private/Helpers/PVGraphHelpers.h, строка 15 · prototype

```
UPVBaseSettings * PV::Graph::GetNodeSettings(const UPCGNode * InNode)
```

[Разбор связанной реализации](symbols-0314.md#sym-313508)

<a id="sym-313517"></a>

## PV::Graph::GetRenderSettings

Plugins/Experimental/ProceduralVegetationEditor/Source/ProceduralVegetationEditor/Private/Helpers/PVGraphHelpers.h, строка 16 · prototype

```
IPVRenderSettings * PV::Graph::GetRenderSettings(const UPCGNode * InNode)
```

[Разбор связанной реализации](symbols-0314.md#sym-313509)

<a id="sym-313518"></a>

## PV::Graph::GetInPinFromNode

Plugins/Experimental/ProceduralVegetationEditor/Source/ProceduralVegetationEditor/Private/Helpers/PVGraphHelpers.h, строка 18 · prototype

```
UPCGPin * PV::Graph::GetInPinFromNode(UPCGNode * InNode)
```

[Разбор связанной реализации](symbols-0314.md#sym-313510)

<a id="sym-313519"></a>

## PV::Graph::GetOutPinFromNode

Plugins/Experimental/ProceduralVegetationEditor/Source/ProceduralVegetationEditor/Private/Helpers/PVGraphHelpers.h, строка 19 · prototype

```
UPCGPin * PV::Graph::GetOutPinFromNode(UPCGNode * InNode)
```

[Разбор связанной реализации](symbols-0314.md#sym-313511)

<a id="sym-313520"></a>

## PV::Graph::GetUpstreamPin

Plugins/Experimental/ProceduralVegetationEditor/Source/ProceduralVegetationEditor/Private/Helpers/PVGraphHelpers.h, строка 20 · prototype

```
UPCGPin * PV::Graph::GetUpstreamPin(UPCGPin * InPin)
```

[Разбор связанной реализации](symbols-0314.md#sym-313513)

<a id="sym-313521"></a>

## PV::Graph::GetDownstreamPin

Plugins/Experimental/ProceduralVegetationEditor/Source/ProceduralVegetationEditor/Private/Helpers/PVGraphHelpers.h, строка 21 · prototype

```
UPCGPin * PV::Graph::GetDownstreamPin(UPCGPin * InPin)
```

[Разбор связанной реализации](symbols-0314.md#sym-313514)

<a id="sym-313522"></a>

## PV::Graph::GetAllPVPinsFromNode

Plugins/Experimental/ProceduralVegetationEditor/Source/ProceduralVegetationEditor/Private/Helpers/PVGraphHelpers.h, строка 23 · prototype

```
TArray<TObjectPtr<UPCGPin>> PV::Graph::GetAllPVPinsFromNode(const UPCGNode * InNode)
```

[Разбор связанной реализации](symbols-0314.md#sym-313515)

<a id="sym-313523"></a>

## PV::Graph::IsPinOfType

Plugins/Experimental/ProceduralVegetationEditor/Source/ProceduralVegetationEditor/Private/Helpers/PVGraphHelpers.h, строка 27 · function

```
requires std::is_base_of_v<FPCGDataTypeInfo,PVDataType> bool PV::Graph::IsPinOfType(UPCGPin * InPin)
```

AST · строки 27–30

```
29 Возвращает InPin && InPin->GetCurrentTypesID() == FPCGDataTypeIdentifier{PVDataType::AsId()}
```

<a id="sym-313524"></a>

## FPVEditor::FPVEditor

Plugins/Experimental/ProceduralVegetationEditor/Source/ProceduralVegetationEditor/Private/PVEditor.cpp, строка 63 · function

```
FPVEditor::FPVEditor()
```

AST · строки 63–64

```
64 Пустое тело функции.
```

<a id="sym-313525"></a>

## FPVEditor::Initialize

Plugins/Experimental/ProceduralVegetationEditor/Source/ProceduralVegetationEditor/Private/PVEditor.cpp, строка 66 · function

```
void FPVEditor::Initialize(const EToolkitMode::Type InMode,const TSharedPtr<IToolkitHost> & InToolkitHost,UProceduralVegetation * InProceduralVegetation)
```

AST · строки 66–128

```
72 Объявляет — PRAGMA_DISABLE_DEPRECATION_WARNINGS bForceRefreshAttributeEvenIfClosed = true;
74 Объявляет — PRAGMA_ENABLE_DEPRECATION_WARNINGS check(InProceduralVegetation);
78 Вызывает UE_LOGF(LogProceduralVegetationEditor, Log, "PVEditor initialized for %ls", *InProceduralVegetation->GetFName().ToString())
79 Записывает в ProceduralVegetationBeingEdited значение InProceduralVegetation
81 Объявляет — UProceduralVegetationGraph* ProceduralVegetationGraph = Cast<UProceduralVegetationGraph>(InProceduralVegetation->GetGraph());
82 Вызывает check(ProceduralVegetationGraph)
86 Если (PV::Utilities::DebugModeEnabled())
88   Записывает в CollectionSpreadSheetWidget значение CreateCollectionSpreadSheetWidget()
91 Вызывает FPCGEditor::Initialize(InMode, InToolkitHost, ProceduralVegetationGraph, InProceduralVegetation)
93 Записывает в ExecutionSource значение IPCGBaseSubsystem::CreateExecutionSource<UPCGDefaultExecutionSource>({ .GraphInterface = ProceduralVegetationGraph })
95 Объявляет — IPCGBaseSubsystem* Subsystem = ExecutionSource->GetExecutionState().GetSubsystem();
96 Вызывает check(Subsystem)
98 Вызывает Subsystem->GetOnPCGSourceGenerationDone().AddRaw(this, &FPVEditor::OnGraphExecuted)
101 Объявляет — FPCGStack Stack;
102 Вызывает Stack.PushFrame(ExecutionSource.Get())
103 Вызывает Stack.PushFrame(ProceduralVegetationGraph)
104 Вызывает SetStackBeingInspected(Stack)
107 Записывает в LastGeneratedRootGraph значение ProceduralVegetationGraph
108 Вызывает ExecutionSource->Generate()
111 Перебор — for (TObjectPtr<UEdGraphNode> EdNode : GetMainEditorGraph()->Nodes)
113   Если (const UPCGEditorGraphNodeBase* PCGEdNode = Cast<UPCGEditorGraphNodeBase>(EdNode))
115     Если (PCGEdNode->GetPCGNode()->GetSettings()->IsA<UPVExportSettings>())
117       Вызывает GetMainEditorGraph()->SelectNodeSet({PCGEdNode}, true)
118       Выходит из ближайшего цикла или switch — break;
123 Записывает в SessionStartTime значение FDateTime::Now()
124 Если (FEngineAnalytics::IsAvailable())
126   Вызывает PV::Analytics::SendSessionStartedEvent()
```

<a id="sym-313526"></a>

## FPVEditor::GetSchemaClass

Plugins/Experimental/ProceduralVegetationEditor/Source/ProceduralVegetationEditor/Private/PVEditor.cpp, строка 130 · function

```
TSubclassOf<UPCGEditorGraphSchema> FPVEditor::GetSchemaClass() const
```

Возвращает результат UPVEditorSchema::StaticClass без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 130–133

```
132 Возвращает UPVEditorSchema::StaticClass()
```

<a id="sym-313527"></a>

## FPVEditor::AddReferencedObjects

Plugins/Experimental/ProceduralVegetationEditor/Source/ProceduralVegetationEditor/Private/PVEditor.cpp, строка 135 · function

```
void FPVEditor::AddReferencedObjects(FReferenceCollector & Collector)
```

AST · строки 135–140

```
137 Вызывает FPCGEditor::AddReferencedObjects(Collector)
139 Вызывает Collector.AddReferencedObject(ExecutionSource)
```

<a id="sym-313528"></a>

## FPVEditor::GetToolkitName

Plugins/Experimental/ProceduralVegetationEditor/Source/ProceduralVegetationEditor/Private/PVEditor.cpp, строка 142 · function

```
FText FPVEditor::GetToolkitName() const
```

Возвращает результат GetLabelForObject с аргументами ProceduralVegetationBeingEdited. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 142–145

```
144 Возвращает GetLabelForObject(ProceduralVegetationBeingEdited)
```

<a id="sym-313529"></a>

## FPVEditor::GetToolkitFName

Plugins/Experimental/ProceduralVegetationEditor/Source/ProceduralVegetationEditor/Private/PVEditor.cpp, строка 147 · function

```
FName FPVEditor::GetToolkitFName() const
```

Возвращает результат TEXT с аргументами "ProceduralVegetationEditor". Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 147–150

```
149 Возвращает TEXT("ProceduralVegetationEditor")
```

<a id="sym-313530"></a>

## FPVEditor::GetBaseToolkitName

Plugins/Experimental/ProceduralVegetationEditor/Source/ProceduralVegetationEditor/Private/PVEditor.cpp, строка 152 · function

```
FText FPVEditor::GetBaseToolkitName() const
```

Возвращает результат LOCTEXT с аргументами "PVEditorToolkitName", "Procedural Vegetation Editor". Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 152–155

```
154 Возвращает LOCTEXT("PVEditorToolkitName", "Procedural Vegetation Editor")
```

<a id="sym-313531"></a>

## FPVEditor::GetToolkitToolTipText

Plugins/Experimental/ProceduralVegetationEditor/Source/ProceduralVegetationEditor/Private/PVEditor.cpp, строка 157 · function

```
FText FPVEditor::GetToolkitToolTipText() const
```

Возвращает результат GetToolTipTextForObject с аргументами ProceduralVegetationBeingEdited. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 157–160

```
159 Возвращает GetToolTipTextForObject(ProceduralVegetationBeingEdited)
```

<a id="sym-313532"></a>

## FPVEditor::GetWorldCentricTabPrefix

Plugins/Experimental/ProceduralVegetationEditor/Source/ProceduralVegetationEditor/Private/PVEditor.cpp, строка 162 · function

```
FString FPVEditor::GetWorldCentricTabPrefix() const
```

Возвращает результат TEXT с аргументами "Procedural Vegetation Editor ". Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 162–165

```
164 Возвращает TEXT("Procedural Vegetation Editor ")
```

<a id="sym-313533"></a>

## FPVEditor::GetWorldCentricTabColorScale

Plugins/Experimental/ProceduralVegetationEditor/Source/ProceduralVegetationEditor/Private/PVEditor.cpp, строка 167 · function

```
FLinearColor FPVEditor::GetWorldCentricTabColorScale() const
```

AST · строки 167–170

```
169 Возвращает FLinearColor::Blue
```

<a id="sym-313534"></a>

## FPVEditor::OnClose

Plugins/Experimental/ProceduralVegetationEditor/Source/ProceduralVegetationEditor/Private/PVEditor.cpp, строка 172 · function

```
void FPVEditor::OnClose()
```

AST · строки 172–193

```
174 Вызывает UE_LOGF(LogProceduralVegetationEditor, Log, "PVEditor Closed")
176 Если (FEngineAnalytics::IsAvailable())
178   Объявляет — const double TotalSeconds = (FDateTime::Now() - SessionStartTime).GetTotalSeconds();
179   Вызывает PV::Analytics::SendSessionEndedEvent(TotalSeconds)
182 Если (IPCGBaseSubsystem* Subsystem = ExecutionSource ? ExecutionSource->GetExecutionState().GetSubsystem() : nullptr)
184   Вызывает Subsystem->GetOnPCGSourceGenerationDone().RemoveAll(this)
187 Вызывает FPCGEditor::OnClose()
189 Если (ExecutionSource)
191   Вызывает ExecutionSource->SetGraphInterface(nullptr)
```

<a id="sym-313535"></a>

## FPVEditor::GetSubsystem

Plugins/Experimental/ProceduralVegetationEditor/Source/ProceduralVegetationEditor/Private/PVEditor.cpp, строка 195 · function

```
IPCGBaseSubsystem * FPVEditor::GetSubsystem() const
```

Возвращает результат UPCGEngineSubsystem::Get без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 195–198

```
197 Возвращает UPCGEngineSubsystem::Get()
```

<a id="sym-313536"></a>

## FPVEditor::BindCommands

Plugins/Experimental/ProceduralVegetationEditor/Source/ProceduralVegetationEditor/Private/PVEditor.cpp, строка 201 · function

```
void FPVEditor::BindCommands()
```

AST · строки 201–214

```
203 Вызывает FPCGEditor::BindCommands()
205 Объявляет — const FPVEditorCommands& EditorCommands = FPVEditorCommands::Get();
207 Вызывает ToolkitCommands->MapAction( EditorCommands.Export, FExecuteAction::CreateSP(this, &FPVEditor::OnExport))
211 Вызывает ToolkitCommands->MapAction( EditorCommands.LockNodeInspection, FExecuteAction::CreateSP(this, &FPVEditor::OnLockNodeSelection))
```

<a id="sym-313537"></a>

## FPVEditor::OnSelectedNodesChanged

Plugins/Experimental/ProceduralVegetationEditor/Source/ProceduralVegetationEditor/Private/PVEditor.cpp, строка 216 · function

```
void FPVEditor::OnSelectedNodesChanged(const TSet<UObject * > & InNewSelection)
```

AST · строки 216–284

```
218 Вызывает FPCGEditor::OnSelectedNodesChanged(InNewSelection)
220 Если (const UPCGNode* OldSelectedNode = GetFirstSelectedNode())
222   Если (UPVBaseSettings* Settings = Cast<UPVBaseSettings>(OldSelectedNode->GetSettings()))
224     Перебор — for (FStructProperty* Property : TFieldRange<FStructProperty>(Settings->GetClass(), EFieldIterationFlags::None))
226       Если (Property->Struct == FLoopDebugStepper::StaticStruct())
228         Объявляет — FLoopDebugStepper* const LoopDebugStepper = Property->ContainerPtrToValuePtr<FLoopDebugStepper>(Settings);
229         Если (LoopDebugStepper->bDebug)
231           Записывает в LoopDebugStepper->bDebug значение false
232           Объявляет — FPropertyChangedEvent PropertyChangedEvent = FPropertyChangedEvent(Property, EPropertyChangeType::ValueSet);
233           Вызывает Settings->PostEditChangeProperty(PropertyChangedEvent)
239 Вызывает SelectedNodes.Empty()
241 Перебор — for (UObject* Selection : InNewSelection)
243   Если (UPCGEditorGraphNodeBase* EdNode = Cast<UPCGEditorGraphNodeBase>(Selection))
245     Вызывает SelectedNodes.Add(EdNode)
249 Объявляет — const IPVRenderSettings* IRenderSettings = GetRenderSettings(GetNodeBeingInspected());
251 Объявляет — const bool bInspectionLocked = IRenderSettings && IRenderSettings->IsInspectionLocked();
253 Если (!IRenderSettings || !bInspectionLocked)
255   Вызывает ChangeNodeInspection(GetFirstSelectedEdNode())
260 Объявляет — UPCGGraph* FocusedGraph = GetFocusedGraph();
261 Если (ExecutionSource && FocusedGraph)
263   Вызывает ExecutionSource->SetGraphInterface(FocusedGraph)
265   Объявляет — FPCGStack Stack;
266   Вызывает Stack.PushFrame(ExecutionSource.Get())
267   Вызывает Stack.PushFrame(FocusedGraph)
268   Вызывает SetStackBeingInspected(Stack)
278   Если (LastGeneratedRootGraph.Get() != FocusedGraph && ExecutionSource->GetCurrentGenerationTask() == InvalidPCGTaskId)
280     Записывает в LastGeneratedRootGraph значение FocusedGraph
281     Вызывает ExecutionSource->Generate()
```

<a id="sym-313538"></a>

## FPVEditor::OnGraphChanged

Plugins/Experimental/ProceduralVegetationEditor/Source/ProceduralVegetationEditor/Private/PVEditor.cpp, строка 286 · function

```
void FPVEditor::OnGraphChanged(UPCGGraphInterface * InGraph,EPCGChangeType ChangeType)
```

AST · строки 286–294

```
288 Вызывает FPCGEditor::OnGraphChanged(InGraph, ChangeType)
290 Если (!!(ChangeType & EPCGChangeType::Structural) && IsInspectedNodeStale())
292   Вызывает ClearInspection()
```

<a id="sym-313539"></a>

## FPVEditor::GetAppearanceInfo

Plugins/Experimental/ProceduralVegetationEditor/Source/ProceduralVegetationEditor/Private/PVEditor.cpp, строка 296 · function

```
TAttribute<FGraphAppearanceInfo> FPVEditor::GetAppearanceInfo() const
```

AST · строки 296–302

```
298 Объявляет — FGraphAppearanceInfo AppearanceInfo;
299 Записывает в AppearanceInfo.CornerText значение LOCTEXT("PVEditorCornerText", "Procedural Vegetation")
301 Возвращает AppearanceInfo
```

<a id="sym-313540"></a>

## FPVEditor::GetDefaultLayout

Plugins/Experimental/ProceduralVegetationEditor/Source/ProceduralVegetationEditor/Private/PVEditor.cpp, строка 304 · function

```
TSharedRef<FTabManager::FLayout> FPVEditor::GetDefaultLayout() const
```

AST · строки 304–361

```
306 Возвращает FTabManager::NewLayout("Standalone_PVGraphEditor_DefaultLayout_v1.0.6") ->AddArea // Main PCG Graph Editor Area ( FTabManager::NewPrimaryArea() ->SetOrientation(Orient_Vertical) ->Split // Top Section - Graph, Data Viewport, HLSL Source Editor, and Details View ( FTabManager::NewSplitter() ->SetOrientation(Orient_Horizontal)->SetSizeCoefficient(0.9f) ->SetSizeCoefficient(0.40f) ->Split ( FTabManager::NewSplitter() ->SetOrientation(Orient_Vertical) ->SetSizeCoefficient(0.1f) ->Split // Viewport ( FTabManager::NewStack() ->SetSizeCoefficient(0.75f) ->AddTab(PCGEditorTabs::ViewportID[0], ETabState::OpenedTab) ->SetForegroundTab(FTabId(PCGEditorTabs::ViewportID[0])) ->SetHideTabWell(true) ) ->Split // Embedded graph ( FTabManager::NewStack() ->SetSizeCoefficient(0.25f) ->AddTab(PCGEditorTabs::EmbeddedSubgraphsID, ETabState::OpenedTab) ->SetForegroundTab(FTabId(PCGEditorTabs::EmbeddedSubgraphsID)) ) ) ->Split // Graph and details panel ( FTabManager::NewSplitter() ->SetOrientation(Orient_Vertical) ->SetSizeCoefficient(0.25f) ->Split ( FTabManager::NewStack() ->SetSizeCoefficient(0.6f) ->AddTab(PCGEditorTabs::GraphEditorID, ETabState::OpenedTab) ->SetHideTabWell(true) ) ->Split ( FTabManager::NewStack() ->SetSizeCoefficient(0.4f) ->AddTab(PCGEditorTabs::PropertyDetailsID[0], ETabState::OpenedTab) ->AddTab(PCGEditorTabs::UserParamsID, ETabState::OpenedTab) ->AddTab(PreviewSceneSettingsTabId, ETabState::ClosedTab) ->SetForegroundTab(FTabId(PCGEditorTabs::PropertyDetailsID[0])) ) ) ) )
```

<a id="sym-313541"></a>

## FPVEditor::RegisterExtraTabFactories

Plugins/Experimental/ProceduralVegetationEditor/Source/ProceduralVegetationEditor/Private/PVEditor.cpp, строка 363 · function

```
void FPVEditor::RegisterExtraTabFactories(FWorkflowAllowedTabSet & TabSet)
```

AST · строки 363–389

```
365 Если (CollectionSpreadSheetWidget.IsValid())
367   Объявляет — FPCGGenericTabFactoryParams Params(CollectionSpreadSheetTabId, SharedThis<FPCGEditor>(this), [this]() { return CollectionSpreadSheetWidget.ToSharedRef(); });
372   Записывает в Params.Label значение LOCTEXT("CollectionSpreadsheetTab", "Collection Spreadsheet")
373   Вызывает TabSet.RegisterFactory(MakeShared<FPCGGenericTabFactory>(Params))
376 Объявляет — FPCGGenericTabFactoryParams PreviewParams(PreviewSceneSettingsTabId,SharedThis<FPCGEditor>(this), [this]() -> TSharedRef<SWidget> { if (!EditorViewport.IsValid()) { return SNullWidget::NullWidget; } FAdvancedPreviewSceneModule& Module = FModuleManager::LoadModuleChecked<FAdvancedPreviewSceneModule>("AdvancedPreviewScene"); return Module.CreateAdvancedPreviewSceneSettingsWidget(EditorViewport->GetAdvancedPreviewSceneRef()); } );
387 Записывает в PreviewParams.Label значение LOCTEXT("PreviewSceneSettingsTab", "Preview Scene Settings")
388 Вызывает TabSet.RegisterFactory(MakeShared<FPCGGenericTabFactory>(PreviewParams))
```

<a id="sym-313542"></a>

## FPVEditor::RegisterExtraTabFactories::__anonfd1b05b50102

Plugins/Experimental/ProceduralVegetationEditor/Source/ProceduralVegetationEditor/Private/PVEditor.cpp, строка 369 · function

```
FPVEditor::RegisterExtraTabFactories::__anonfd1b05b50102()
```

Лямбда AST · строки 369–371

```
368 Захват лямбды — [this]
370 Возвращает CollectionSpreadSheetWidget.ToSharedRef()
```

<a id="sym-313543"></a>

## FPVEditor::RegisterExtraTabFactories::__anonfd1b05b50202

Plugins/Experimental/ProceduralVegetationEditor/Source/ProceduralVegetationEditor/Private/PVEditor.cpp, строка 378 · function

```
TSharedRef<SWidget> FPVEditor::RegisterExtraTabFactories::__anonfd1b05b50202()
```

Лямбда AST · строки 378–385

```
377 Захват лямбды — [this]
379 Если (!EditorViewport.IsValid())
381   Возвращает SNullWidget::NullWidget
383 Объявляет — FAdvancedPreviewSceneModule& Module = FModuleManager::LoadModuleChecked<FAdvancedPreviewSceneModule>("AdvancedPreviewScene");
384 Возвращает Module.CreateAdvancedPreviewSceneSettingsWidget(EditorViewport->GetAdvancedPreviewSceneRef())
```

<a id="sym-313544"></a>

## FPVEditor::IsPanelAvailable

Plugins/Experimental/ProceduralVegetationEditor/Source/ProceduralVegetationEditor/Private/PVEditor.cpp, строка 391 · function

```
bool FPVEditor::IsPanelAvailable(const FName PanelID) const
```

AST · строки 391–403

```
393 Объявляет — static TSet<FName> SupportedIDs = { PCGEditorTabs::FindID, PCGEditorTabs::GraphEditorID, PCGEditorTabs::LogID, PCGEditorTabs::PropertyDetailsID[0], PCGEditorTabs::UserParamsID, PCGEditorTabs::ViewportID[0], PCGEditorTabs::EmbeddedSubgraphsID };
402 Возвращает SupportedIDs.Contains(PanelID)
```

<a id="sym-313545"></a>

## FPVEditor::RegisterToolbarInternal

Plugins/Experimental/ProceduralVegetationEditor/Source/ProceduralVegetationEditor/Private/PVEditor.cpp, строка 405 · function

```
void FPVEditor::RegisterToolbarInternal(FToolBarBuilder & ToolbarBuilder) const
```

AST · строки 405–414

```
407 Вызывает RegisterToolbarButton(ToolbarBuilder, EPCGToolbarButtons::Find)
408 Вызывает RegisterToolbarButton(ToolbarBuilder, EPCGToolbarButtons::ForceRegen)
409 Вызывает RegisterToolbarButton(ToolbarBuilder, EPCGToolbarButtons::Graph)
410 Объявляет — const FPVEditorCommands& Commands = FPVEditorCommands::Get();
412 Вызывает ToolbarBuilder.AddToolBarButton(Commands.Export, NAME_None, TAttribute<FText>(), TAttribute<FText>(), FSlateIcon(FAppStyle::GetAppStyleSetName(), "Icons.Toolbar.Export"))
```

<a id="sym-313546"></a>

## FPVEditor::CanToggleInspected

Plugins/Experimental/ProceduralVegetationEditor/Source/ProceduralVegetationEditor/Private/PVEditor.cpp, строка 416 · function

```
bool FPVEditor::CanToggleInspected() const
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 416–419

```
418 Возвращает false
```

<a id="sym-313547"></a>

## FPVEditor::CreateViewportWidget

Plugins/Experimental/ProceduralVegetationEditor/Source/ProceduralVegetationEditor/Private/PVEditor.cpp, строка 421 · function

```
TSharedRef<SPCGEditorViewport> FPVEditor::CreateViewportWidget(int32 Index)
```

AST · строки 421–448

```
423 Объявляет — TSharedPtr<SPVEditorViewport> ViewportWidget = nullptr;
424 Если (EditorViewport == nullptr)
427   Объявляет — FAssetEditorModeManager* ModeManager = GetViewportModeManager(Index);
428   Записывает в EditorViewport значение ViewportWidget = SNew(SPVEditorViewport).ModeTools(ModeManager)
430   Вызывает ModeManager->SetPreviewScene(ViewportWidget->GetAdvancedPreviewScene())
431   Вызывает ModeManager->SetSupportsViewportITF(true)
432   Вызывает ModeManager->ActivateMode(UPCGAssetEditorMode::EM_PCGAssetEditorModeId)
434   Вызывает SetupModeTools(ModeManager)
436   Если (UPCGAssetEditorMode* const PCGAssetEditorMode = GetAssetEditorMode(Index))
438     Вызывает PCGAssetEditorMode->SetPCGEditor(SharedThis<FPCGEditor>(this))
441 Иначе
444   Записывает в ViewportWidget значение SNew(SPVEditorViewport)
447 Возвращает ViewportWidget.ToSharedRef()
```

<a id="sym-313548"></a>

## FPVEditor::SetupModeTools

Plugins/Experimental/ProceduralVegetationEditor/Source/ProceduralVegetationEditor/Private/PVEditor.cpp, строка 450 · function

```
void FPVEditor::SetupModeTools(FAssetEditorModeManager * InModeTools)
```

AST · строки 450–459

```
452 Вызывает FPCGEditor::SetupModeTools(InModeTools)
453 Если (const UModeManagerInteractiveToolsContext* InteractiveToolsContext = InModeTools->GetInteractiveToolsContext())
455   Объявляет — const TObjectPtr<UContextObjectStore> ContextObjectStore = InteractiveToolsContext->ContextObjectStore;
456   Объявляет — UPVToolContextObject* PVNodeToolContext = NewObject<UPVToolContextObject>(ContextObjectStore);
457   Вызывает ContextObjectStore->AddContextObject(PVNodeToolContext)
```

<a id="sym-313549"></a>

## FPVEditor::CreateCollectionSpreadSheetWidget

Plugins/Experimental/ProceduralVegetationEditor/Source/ProceduralVegetationEditor/Private/PVEditor.cpp, строка 461 · function

```
TSharedRef<SCollectionSpreadSheetWidget> FPVEditor::CreateCollectionSpreadSheetWidget()
```

Возвращает результат SNew с аргументами SCollectionSpreadSheetWidget. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 461–464

```
463 Возвращает SNew(SCollectionSpreadSheetWidget)
```

<a id="sym-313550"></a>

## FPVEditor::GetStackFromPin

Plugins/Experimental/ProceduralVegetationEditor/Source/ProceduralVegetationEditor/Private/PVEditor.cpp, строка 466 · function

```
FPCGStack FPVEditor::GetStackFromPin(const UPCGPin * InPin) const
```

AST · строки 466–480

```
468 Объявляет — FPCGStack Stack;
469 Если (const FPCGStack* PCGStack = GetStackBeingInspected())
471   Записывает в Stack значение CopyTemp(*PCGStack)
472   Если (InPin)
474     Вызывает Stack.PushFrame(InPin->Node)
475     Вызывает Stack.PushFrame(InPin)
479 Возвращает Stack
```

<a id="sym-313551"></a>

## FPVEditor::GetDataFromPin

Plugins/Experimental/ProceduralVegetationEditor/Source/ProceduralVegetationEditor/Private/PVEditor.cpp, строка 482 · function

```
const UPVData * FPVEditor::GetDataFromPin(const UPCGPin * InPin)
```

AST · строки 482–504

```
484 Если (!InPin)
486   Возвращает nullptr
489 Объявляет — const FPCGStack Stack = GetStackFromPin(InPin);
491 Объявляет — const UPVData* PVData = nullptr;
492 Вызывает ExecutionSource->GetExecutionState().GetInspection().InspectData( Stack, [&](const FPCGDataCollection& DataCollection) { const FPCGTaggedData* TaggedData = DataCollection.TaggedData.GetData(); PVData = TaggedData ? Cast<UPVData>(TaggedData->Data) : nullptr; } )
503 Возвращает PVData
```

<a id="sym-313552"></a>

## FPVEditor::GetDataFromPin::__anonfd1b05b50302

Plugins/Experimental/ProceduralVegetationEditor/Source/ProceduralVegetationEditor/Private/PVEditor.cpp, строка 495 · function

```
FPVEditor::GetDataFromPin::__anonfd1b05b50302(const FPCGDataCollection& DataCollection)
```

Лямбда AST · строки 495–500

```
494 Захват лямбды — [&]
496 Объявляет — const FPCGTaggedData* TaggedData = DataCollection.TaggedData.GetData();
497 Записывает в PVData значение TaggedData ? Cast<UPVData>(TaggedData->Data) : nullptr
```

<a id="sym-313553"></a>

## FPVEditor::OnGraphExecuted

Plugins/Experimental/ProceduralVegetationEditor/Source/ProceduralVegetationEditor/Private/PVEditor.cpp, строка 506 · function

```
void FPVEditor::OnGraphExecuted(IPCGBaseSubsystem * InSubsystem,IPCGGraphExecutionSource * InExecutionSource,EPCGGenerationStatus InGenerationStatus)
```

AST · строки 506–510

```
508 Вызывает UpdateInspectedCollection()
509 Вызывает UpdateStats()
```

<a id="sym-313554"></a>

## FPVEditor::OnNodeToolStarted

Plugins/Experimental/ProceduralVegetationEditor/Source/ProceduralVegetationEditor/Private/PVEditor.cpp, строка 512 · function

```
void FPVEditor::OnNodeToolStarted(UPCGEditorGraphNodeBase * InteractiveNode)
```

AST · строки 512–543

```
514 Если (!InteractiveNode)
516   Завершает вызов без значения
519 Объявляет — UPCGNode* PCGNode = InteractiveNode->GetPCGNode();
520 Если (!PCGNode || !PCGNode->GetSettings() || PCGNode->GetSettings()->IsNodeToolActive())
522   Завершает вызов без значения
526 Если (const UPCGAssetEditorMode* Mode = GetAssetEditorMode(0))
528   Если (const UEditorInteractiveToolsContext* ToolsContext = Mode->GetInteractiveToolsContext())
530     Если (UPVToolContextObject* PVToolContext = ToolsContext->ContextObjectStore->FindContext<UPVToolContextObject>())
532       Записывает в PVToolContext->InspectionStack значение GetStackFromPin(GetInPinFromNode(PCGNode))
533       Вызывает ToolsContext->ContextObjectStore->AddContextObject(PVToolContext)
535     Иначе
537       Завершает вызов без значения
542 Вызывает FPCGEditor::OnNodeToolStarted(InteractiveNode)
```

<a id="sym-313555"></a>

## FPVEditor::ChangeNodeInspection

Plugins/Experimental/ProceduralVegetationEditor/Source/ProceduralVegetationEditor/Private/PVEditor.cpp, строка 545 · function

```
void FPVEditor::ChangeNodeInspection(UPCGEditorGraphNodeBase * InNode)
```

AST · строки 545–568

```
547 Если (!InNode)
549   Завершает вызов без значения
552 Если (IPVRenderSettings* Settings = GetRenderSettings(InNode->GetPCGNode()))
554   Если (EditorViewport.IsValid())
556     Вызывает EditorViewport->OnNodeInspectionChanged(Settings)
559 Иначе
561   Если (EditorViewport.IsValid())
563     Вызывает EditorViewport->ClearNodeInspection()
567 Вызывает SetNodeBeingInspected(InNode)
```

<a id="sym-313556"></a>

## FPVEditor::ClearInspection

Plugins/Experimental/ProceduralVegetationEditor/Source/ProceduralVegetationEditor/Private/PVEditor.cpp, строка 570 · function

```
void FPVEditor::ClearInspection()
```

AST · строки 570–595

```
572 Если (!NodeBeingInspected)
574   Завершает вызов без значения
577 Объявляет — const TObjectPtr<UPCGEditorGraphNodeBase> PreviouslyInspectedNode = NodeBeingInspected;
578 Записывает в NodeBeingInspected значение nullptr
579 Записывает в CollectionBeingInspected значение nullptr
581 Если (PreviouslyInspectedNode && PreviouslyInspectedNode->GetPCGNode() && PreviouslyInspectedNode->GetPCGNode()->GetSettings())
583   Вызывает SetNodeInspected(PreviouslyInspectedNode, /*bValue=*/false)
586 Если (EditorViewport.IsValid())
588   Вызывает EditorViewport->ClearNodeInspection()
589   Вызывает EditorViewport->ResetScene()
590   Вызывает EditorViewport->SetOverlayText(FText::GetEmpty())
591   Вызывает EditorViewport->PopulateStatsOverlayText({})
594 Вызывает UpdateCollectionSpreadSheet()
```

<a id="sym-313557"></a>

## FPVEditor::OnLockNodeSelection

Plugins/Experimental/ProceduralVegetationEditor/Source/ProceduralVegetationEditor/Private/PVEditor.cpp, строка 597 · function

```
void FPVEditor::OnLockNodeSelection()
```

AST · строки 597–617

```
599 Если (IPVRenderSettings* NodeBeingInspectedRenderSettings = GetRenderSettings(GetNodeBeingInspected()))
601   Вызывает NodeBeingInspectedRenderSettings->SetInspectionLocked(!NodeBeingInspectedRenderSettings->IsInspectionLocked())
604 Если (UPCGEditorGraphNodeBase* const SelectedNode = GetFirstSelectedEdNode())
606   Если (IPVRenderSettings* SelectedNodeRenderSettings = GetRenderSettings(SelectedNode->GetPCGNode()))
608     Если (NodeBeingInspected != SelectedNode)
610       Вызывает SelectedNodeRenderSettings->SetInspectionLocked(true)
611       Вызывает ChangeNodeInspection(SelectedNode)
616 Вызывает UpdateStats()
```

<a id="sym-313558"></a>

## FPVEditor::GetFirstSelectedNode

Plugins/Experimental/ProceduralVegetationEditor/Source/ProceduralVegetationEditor/Private/PVEditor.cpp, строка 619 · function

```
TObjectPtr<UPCGNode> FPVEditor::GetFirstSelectedNode()
```

AST · строки 619–626

```
621 Если (const TObjectPtr<UPCGEditorGraphNodeBase> EdNode = GetFirstSelectedEdNode())
623   Возвращает EdNode->GetPCGNode()
625 Возвращает nullptr
```

<a id="sym-313559"></a>

## FPVEditor::GetFirstSelectedEdNode

Plugins/Experimental/ProceduralVegetationEditor/Source/ProceduralVegetationEditor/Private/PVEditor.cpp, строка 628 · function

```
TObjectPtr<UPCGEditorGraphNodeBase> FPVEditor::GetFirstSelectedEdNode()
```

AST · строки 628–633

```
630 Возвращает SelectedNodes.Num() ? SelectedNodes[0] : nullptr
```

<a id="sym-313560"></a>

## FPVEditor::IsNodeSelected

Plugins/Experimental/ProceduralVegetationEditor/Source/ProceduralVegetationEditor/Private/PVEditor.cpp, строка 635 · function

```
bool FPVEditor::IsNodeSelected(TObjectPtr<UPCGNode> InNode)
```

AST · строки 635–643

```
637 Возвращает SelectedNodes.ContainsByPredicate( [&](const TObjectPtr<UPCGEditorGraphNodeBase>& Node) { return Node->GetPCGNode() == InNode; } )
```

<a id="sym-313561"></a>

## FPVEditor::IsNodeSelected::__anonfd1b05b50402

Plugins/Experimental/ProceduralVegetationEditor/Source/ProceduralVegetationEditor/Private/PVEditor.cpp, строка 639 · function

```
FPVEditor::IsNodeSelected::__anonfd1b05b50402(const TObjectPtr<UPCGEditorGraphNodeBase>& Node)
```

Лямбда AST · строки 639–641

```
638 Захват лямбды — [&]
640 Возвращает Node->GetPCGNode() == InNode
```

<a id="sym-313562"></a>

## FPVEditor::GetNodeBeingInspected

Plugins/Experimental/ProceduralVegetationEditor/Source/ProceduralVegetationEditor/Private/PVEditor.cpp, строка 645 · function

```
TObjectPtr<UPCGNode> FPVEditor::GetNodeBeingInspected()
```

AST · строки 645–650

```
647 Возвращает NodeBeingInspected ? NodeBeingInspected->GetPCGNode() : nullptr
```

<a id="sym-313563"></a>

## FPVEditor::IsInspectedNodeStale

Plugins/Experimental/ProceduralVegetationEditor/Source/ProceduralVegetationEditor/Private/PVEditor.cpp, строка 652 · function

```
bool FPVEditor::IsInspectedNodeStale() const
```

AST · строки 652–662

```
654 Если (!NodeBeingInspected)
656   Возвращает false
659 Объявляет — const UEdGraph* OwningGraph = NodeBeingInspected->GetGraph();
660 Объявляет — const bool bStillInGraph = OwningGraph && OwningGraph->Nodes.Contains(NodeBeingInspected);
661 Возвращает !bStillInGraph || !IsValid(NodeBeingInspected->GetPCGNode())
```

<a id="sym-313564"></a>

## FPVEditor::SetNodeBeingInspected

Plugins/Experimental/ProceduralVegetationEditor/Source/ProceduralVegetationEditor/Private/PVEditor.cpp, строка 664 · function

```
void FPVEditor::SetNodeBeingInspected(const TObjectPtr<UPCGEditorGraphNodeBase> InNode)
```

AST · строки 664–671

```
666 Записывает в NodeBeingInspected значение InNode
667 Вызывает SetNodeInspected(NodeBeingInspected, true)
669 Вызывает UpdateInspectedCollection()
670 Вызывает UpdateStats()
```

<a id="sym-313565"></a>

## FPVEditor::UpdateInspectedCollection

Plugins/Experimental/ProceduralVegetationEditor/Source/ProceduralVegetationEditor/Private/PVEditor.cpp, строка 673 · function

```
void FPVEditor::UpdateInspectedCollection()
```

AST · строки 673–684

```
675 Если (NodeBeingInspected)
677   Если (const UPVData* const Data = GetDataFromPin(GetOutPinFromNode(GetNodeBeingInspected())))
679     Записывает в CollectionBeingInspected значение Data->GetSharedCollection()
683 Вызывает UpdateCollectionSpreadSheet()
```

<a id="sym-313566"></a>

## FPVEditor::UpdateCollectionSpreadSheet

Plugins/Experimental/ProceduralVegetationEditor/Source/ProceduralVegetationEditor/Private/PVEditor.cpp, строка 686 · function

```
void FPVEditor::UpdateCollectionSpreadSheet()
```

AST · строки 686–734

```
688 Если (!CollectionSpreadSheetWidget)
690   Завершает вызов без значения
693 Если (!NodeBeingInspected)
695   Вызывает CollectionSpreadSheetWidget->SetData(FString())
696   Вызывает CollectionSpreadSheetWidget->RefreshWidget()
698   Завершает вызов без значения
701 Объявляет — const TSharedPtr<SDockTab> CollectionSpreadSheetTab = GetTabManager() ? GetTabManager()->FindExistingLiveTab(CollectionSpreadSheetTabId) : nullptr;
706 Объявляет — const bool bIsCollectionSpreadSheetVisible = CollectionSpreadSheetWidget.IsValid() && CollectionSpreadSheetTab.IsValid() && CollectionSpreadSheetTab->GetVisibility().IsVisible();
711 Если (bIsCollectionSpreadSheetVisible)
713   Объявляет — const TObjectPtr<UPCGNode> InspectedNode = GetNodeBeingInspected();
714   Объявляет — const TArray<TObjectPtr<UPCGPin>> AllPins = GetAllPVPinsFromNode(InspectedNode);
716   Вызывает CollectionSpreadSheetWidget->SetData(InspectedNode->GetNodeTitle(EPCGNodeTitleType::FullTitle).ToString())
718   Объявляет — TMap<FString, SCollectionInfo>& CollectionInfoMap = CollectionSpreadSheetWidget->GetCollectionTable()->GetCollectionInfoMap();
719   Вызывает CollectionInfoMap.Empty()
720   Перебор — for (TObjectPtr<UPCGPin> Pin : AllPins)
722     Если (const UPVData* const PinData = GetDataFromPin(Pin))
724       Вызывает CollectionInfoMap.Emplace( Pin->Properties.Label.ToString(), {PinData->GetSharedCollection()} )
732   Вызывает CollectionSpreadSheetWidget->RefreshWidget()
```

<a id="sym-313567"></a>

## FPVEditor::GatherStats

Plugins/Experimental/ProceduralVegetationEditor/Source/ProceduralVegetationEditor/Private/PVEditor.cpp, строка 736 · function

```
void FPVEditor::GatherStats(TArray<FText> & OverlayStats)
```

AST · строки 736–778

```
738 Если (CollectionBeingInspected == nullptr)
740   Завершает вызов без значения
743 Если (CollectionBeingInspected->HasGroup(PV::GroupNames::PointGroup))
745   Объявляет — const int32 NumPoints = CollectionBeingInspected->NumElements(PV::GroupNames::PointGroup);
746   Вызывает OverlayStats.Add(FText::FromString("Points: " + FString::FromInt(NumPoints)))
748 Если (CollectionBeingInspected->HasGroup(PV::GroupNames::BranchGroup))
750   Объявляет — const int32 NumBranches = CollectionBeingInspected->NumElements(PV::GroupNames::BranchGroup);
751   Вызывает OverlayStats.Add(FText::FromString("Branches: " + FString::FromInt(NumBranches)))
753 Если (CollectionBeingInspected->HasGroup(FGeometryCollection::VerticesGroup))
755   Объявляет — const int32 NumVertices = CollectionBeingInspected->NumElements(FGeometryCollection::VerticesGroup);
756   Вызывает OverlayStats.Add(FText::FromString("Vertices: " + FString::FromInt(NumVertices)))
758 Если (CollectionBeingInspected->HasGroup(FGeometryCollection::FacesGroup))
760   Объявляет — const int32 NumTriangles = CollectionBeingInspected->NumElements(FGeometryCollection::FacesGroup);
761   Вызывает OverlayStats.Add(FText::FromString("Triangles: " + FString::FromInt(NumTriangles)))
763 Если (CollectionBeingInspected->HasGroup(PV::GroupNames::BonesGroup))
765   Объявляет — const int32 NumBones = CollectionBeingInspected->NumElements(PV::GroupNames::BonesGroup);
766   Вызывает OverlayStats.Add(FText::FromString("Bones: " + FString::FromInt(NumBones)))
768 Если (CollectionBeingInspected->HasGroup(PV::GroupNames::FoliageNamesGroup))
770   Объявляет — const int32 NumUniqueFoliage = CollectionBeingInspected->NumElements(PV::GroupNames::FoliageNamesGroup);
771   Вызывает OverlayStats.Add(FText::FromString("Unique Foliage: " + FString::FromInt(NumUniqueFoliage)))
773 Если (CollectionBeingInspected->HasGroup(PV::GroupNames::FoliageGroup))
775   Объявляет — const int32 NumFoliageInstances = CollectionBeingInspected->NumElements(PV::GroupNames::FoliageGroup);
776   Вызывает OverlayStats.Add(FText::FromString("Foliage Instances: " + FString::FromInt(NumFoliageInstances)))
```

<a id="sym-313568"></a>

## FPVEditor::UpdateStats

Plugins/Experimental/ProceduralVegetationEditor/Source/ProceduralVegetationEditor/Private/PVEditor.cpp, строка 780 · function

```
void FPVEditor::UpdateStats()
```

AST · строки 780–800

```
782 Если (!EditorViewport)
784   Завершает вызов без значения
787 Объявляет — TArray<FText> OverlayStats;
788 Вызывает GatherStats(OverlayStats)
789 Вызывает EditorViewport->PopulateStatsOverlayText(OverlayStats)
791 Объявляет — const TObjectPtr<UPCGNode> InspectedNode = GetNodeBeingInspected();
792 Если (const IPVRenderSettings* NodeBeingInspectedRenderSettings = GetRenderSettings(InspectedNode))
794   Вызывает EditorViewport->SetOverlayText( NodeBeingInspectedRenderSettings->IsInspectionLocked() ? InspectedNode->GetNodeTitle(EPCGNodeTitleType::FullTitle) : FText::GetEmpty() )
```

<a id="sym-313569"></a>

## FPVEditor::OnExport

Plugins/Experimental/ProceduralVegetationEditor/Source/ProceduralVegetationEditor/Private/PVEditor.cpp, строка 802 · function

```
void FPVEditor::OnExport()
```

AST · строки 802–850

```
804 Объявляет — UProceduralVegetationGraph* ProceduralVegetationGraph = Cast<UProceduralVegetationGraph>(GetMainGraph());
806 Объявляет — TArray<TObjectPtr<UPVExportEntry>> ExportEntries;
807 Вызывает ProceduralVegetationGraph->ForEachNode( [&](UPCGNode* Node)-> bool { if (!Node->GetSettings()->IsA<UPVExportSettings>()) { return true; } UPCGPin* const InPin = GetInPinFromNode(Node); if (const UPVData* const NodeData = GetDataFromPin(InPin)) { if (!NodeData->IsA<UPVMeshData>()) { return true; } const TObjectPtr<UPVExportEntry>& ExportEntry = ExportEntries. Emplace_GetRef(NewObject<UPVExportEntry>(ProceduralVegetationGraph)); const TSharedPtr<FManagedArrayCollection>& Collection = NodeData->GetSharedCollection(); const bool bHasFoliage = Collection && Collection->HasGroup(PV::GroupNames::FoliageGroup); ExportEntry->Initialize(Collection, Node, IsNodeSelected(Node), bHasFoliage); } return true; } )
836 Объявляет — const TSharedPtr<SPVExportSelectionDialog> ExportSelectionWidget = SNew(SPVExportSelectionDialog) .Title(LOCTEXT("ExportSelectionLabel", "Modify Export Settings")) .ExportEntries(ExportEntries);
841 Если (ExportSelectionWidget->ShowModal() != EAppReturnType::Ok)
843   Завершает вызов без значения
846 Вызывает UE_LOGF(LogProceduralVegetationEditor, Log, "Export Started")
848 Объявляет — FPVExporter Exporter(ProceduralVegetationBeingEdited, ExportEntries);
849 Вызывает Exporter.Export()
```

<a id="sym-313570"></a>

## FPVEditor::OnExport::__anonfd1b05b50502

Plugins/Experimental/ProceduralVegetationEditor/Source/ProceduralVegetationEditor/Private/PVEditor.cpp, строка 809 · function

```
bool FPVEditor::OnExport::__anonfd1b05b50502(UPCGNode* Node)
```

Лямбда AST · строки 809–833

```
808 Захват лямбды — [&]
810 Если (!Node->GetSettings()->IsA<UPVExportSettings>())
812   Возвращает true
815 Объявляет — UPCGPin* const InPin = GetInPinFromNode(Node);
817 Если (const UPVData* const NodeData = GetDataFromPin(InPin))
819   Если (!NodeData->IsA<UPVMeshData>())
821     Возвращает true
824   Объявляет — const TObjectPtr<UPVExportEntry>& ExportEntry = ExportEntries. Emplace_GetRef(NewObject<UPVExportEntry>(ProceduralVegetationGraph));
827   Объявляет — const TSharedPtr<FManagedArrayCollection>& Collection = NodeData->GetSharedCollection();
828   Объявляет — const bool bHasFoliage = Collection && Collection->HasGroup(PV::GroupNames::FoliageGroup);
829   Вызывает ExportEntry->Initialize(Collection, Node, IsNodeSelected(Node), bHasFoliage)
832 Возвращает true
```

<a id="sym-313571"></a>

## FPVEditor::FPVEditor

Plugins/Experimental/ProceduralVegetationEditor/Source/ProceduralVegetationEditor/Private/PVEditor.h, строка 19 · prototype

```
FPVEditor::FPVEditor()
```

[Разбор связанной реализации](symbols-0314.md#sym-313524)

<a id="sym-313572"></a>

## FPVEditor::Initialize

Plugins/Experimental/ProceduralVegetationEditor/Source/ProceduralVegetationEditor/Private/PVEditor.h, строка 21 · prototype

```
void FPVEditor::Initialize(const EToolkitMode::Type InMode,const TSharedPtr<IToolkitHost> & InToolkitHost,UProceduralVegetation * InProceduralVegetation)
```

[Разбор связанной реализации](symbols-0314.md#sym-313525)

<a id="sym-313573"></a>

## FPVEditor::GetSchemaClass

Plugins/Experimental/ProceduralVegetationEditor/Source/ProceduralVegetationEditor/Private/PVEditor.h, строка 27 · prototype

```
TSubclassOf<UPCGEditorGraphSchema> FPVEditor::GetSchemaClass() const
```

[Разбор связанной реализации](symbols-0314.md#sym-313526)

<a id="sym-313574"></a>

## FPVEditor::AddReferencedObjects

Plugins/Experimental/ProceduralVegetationEditor/Source/ProceduralVegetationEditor/Private/PVEditor.h, строка 29 · prototype

```
void FPVEditor::AddReferencedObjects(FReferenceCollector & Collector)
```

[Разбор связанной реализации](symbols-0314.md#sym-313527)

<a id="sym-313575"></a>

## FPVEditor::GetToolkitName

Plugins/Experimental/ProceduralVegetationEditor/Source/ProceduralVegetationEditor/Private/PVEditor.h, строка 32 · prototype

```
FText FPVEditor::GetToolkitName() const
```

[Разбор связанной реализации](symbols-0314.md#sym-313528)

Комментарий исходника

```
~Begin FAssetEditorToolkit interface
```

<a id="sym-313576"></a>

## FPVEditor::GetToolkitFName

Plugins/Experimental/ProceduralVegetationEditor/Source/ProceduralVegetationEditor/Private/PVEditor.h, строка 33 · prototype

```
FName FPVEditor::GetToolkitFName() const
```

[Разбор связанной реализации](symbols-0314.md#sym-313529)

<a id="sym-313577"></a>

## FPVEditor::GetBaseToolkitName

Plugins/Experimental/ProceduralVegetationEditor/Source/ProceduralVegetationEditor/Private/PVEditor.h, строка 34 · prototype

```
FText FPVEditor::GetBaseToolkitName() const
```

[Разбор связанной реализации](symbols-0314.md#sym-313530)

<a id="sym-313578"></a>

## FPVEditor::GetToolkitToolTipText

Plugins/Experimental/ProceduralVegetationEditor/Source/ProceduralVegetationEditor/Private/PVEditor.h, строка 35 · prototype

```
FText FPVEditor::GetToolkitToolTipText() const
```

[Разбор связанной реализации](symbols-0314.md#sym-313531)

<a id="sym-313579"></a>

## FPVEditor::GetWorldCentricTabPrefix

Plugins/Experimental/ProceduralVegetationEditor/Source/ProceduralVegetationEditor/Private/PVEditor.h, строка 37 · prototype

```
FString FPVEditor::GetWorldCentricTabPrefix() const
```

[Разбор связанной реализации](symbols-0314.md#sym-313532)

<a id="sym-313580"></a>

## FPVEditor::GetWorldCentricTabColorScale

Plugins/Experimental/ProceduralVegetationEditor/Source/ProceduralVegetationEditor/Private/PVEditor.h, строка 38 · prototype

```
FLinearColor FPVEditor::GetWorldCentricTabColorScale() const
```

[Разбор связанной реализации](symbols-0314.md#sym-313533)

<a id="sym-313581"></a>

## FPVEditor::OnClose

Plugins/Experimental/ProceduralVegetationEditor/Source/ProceduralVegetationEditor/Private/PVEditor.h, строка 40 · prototype

```
void FPVEditor::OnClose()
```

[Разбор связанной реализации](symbols-0314.md#sym-313534)

<a id="sym-313582"></a>

## FPVEditor::GetSubsystem

Plugins/Experimental/ProceduralVegetationEditor/Source/ProceduralVegetationEditor/Private/PVEditor.h, строка 44 · prototype

```
IPCGBaseSubsystem * FPVEditor::GetSubsystem() const
```

[Разбор связанной реализации](symbols-0314.md#sym-313535)

Комментарий исходника

```
~Begin FPCGEditor interface
```

<a id="sym-313583"></a>

## FPVEditor::BindCommands

Plugins/Experimental/ProceduralVegetationEditor/Source/ProceduralVegetationEditor/Private/PVEditor.h, строка 49 · prototype

```
void FPVEditor::BindCommands()
```

[Разбор связанной реализации](symbols-0314.md#sym-313536)

Комментарий исходника

```
~Begin FPCGEditor interface
```

<a id="sym-313584"></a>

## FPVEditor::OnSelectedNodesChanged

Plugins/Experimental/ProceduralVegetationEditor/Source/ProceduralVegetationEditor/Private/PVEditor.h, строка 50 · prototype

```
void FPVEditor::OnSelectedNodesChanged(const TSet<UObject * > & InNewSelection)
```

[Разбор связанной реализации](symbols-0314.md#sym-313537)

<a id="sym-313585"></a>

## FPVEditor::OnGraphChanged

Plugins/Experimental/ProceduralVegetationEditor/Source/ProceduralVegetationEditor/Private/PVEditor.h, строка 51 · prototype

```
void FPVEditor::OnGraphChanged(UPCGGraphInterface * InGraph,EPCGChangeType ChangeType)
```

[Разбор связанной реализации](symbols-0314.md#sym-313538)

<a id="sym-313586"></a>

## FPVEditor::GetAppearanceInfo

Plugins/Experimental/ProceduralVegetationEditor/Source/ProceduralVegetationEditor/Private/PVEditor.h, строка 53 · prototype

```
TAttribute<FGraphAppearanceInfo> FPVEditor::GetAppearanceInfo() const
```

[Разбор связанной реализации](symbols-0314.md#sym-313539)

<a id="sym-313587"></a>

## FPVEditor::GetDefaultLayout

Plugins/Experimental/ProceduralVegetationEditor/Source/ProceduralVegetationEditor/Private/PVEditor.h, строка 54 · prototype

```
TSharedRef<FTabManager::FLayout> FPVEditor::GetDefaultLayout() const
```

[Разбор связанной реализации](symbols-0314.md#sym-313540)

<a id="sym-313588"></a>

## FPVEditor::RegisterExtraTabFactories

Plugins/Experimental/ProceduralVegetationEditor/Source/ProceduralVegetationEditor/Private/PVEditor.h, строка 56 · prototype

```
void FPVEditor::RegisterExtraTabFactories(FWorkflowAllowedTabSet & TabSet)
```

[Разбор связанной реализации](symbols-0314.md#sym-313541)

<a id="sym-313589"></a>

## FPVEditor::IsPanelAvailable

Plugins/Experimental/ProceduralVegetationEditor/Source/ProceduralVegetationEditor/Private/PVEditor.h, строка 57 · prototype

```
bool FPVEditor::IsPanelAvailable(const FName PanelID) const
```

[Разбор связанной реализации](symbols-0314.md#sym-313544)

<a id="sym-313590"></a>

## FPVEditor::RegisterToolbarInternal

Plugins/Experimental/ProceduralVegetationEditor/Source/ProceduralVegetationEditor/Private/PVEditor.h, строка 58 · prototype

```
void FPVEditor::RegisterToolbarInternal(FToolBarBuilder & ToolbarBuilder) const
```

[Разбор связанной реализации](symbols-0314.md#sym-313545)

<a id="sym-313591"></a>

## FPVEditor::CanToggleInspected

Plugins/Experimental/ProceduralVegetationEditor/Source/ProceduralVegetationEditor/Private/PVEditor.h, строка 60 · prototype

```
bool FPVEditor::CanToggleInspected() const
```

[Разбор связанной реализации](symbols-0314.md#sym-313546)

<a id="sym-313592"></a>

## FPVEditor::CreateViewportWidget

Plugins/Experimental/ProceduralVegetationEditor/Source/ProceduralVegetationEditor/Private/PVEditor.h, строка 62 · prototype

```
TSharedRef<SPCGEditorViewport> FPVEditor::CreateViewportWidget(int32 Index)
```

[Разбор связанной реализации](symbols-0314.md#sym-313547)

<a id="sym-313593"></a>

## FPVEditor::SetupModeTools

Plugins/Experimental/ProceduralVegetationEditor/Source/ProceduralVegetationEditor/Private/PVEditor.h, строка 64 · prototype

```
void FPVEditor::SetupModeTools(FAssetEditorModeManager * InModeTools)
```

[Разбор связанной реализации](symbols-0314.md#sym-313548)

<a id="sym-313594"></a>

## FPVEditor::OnNodeToolStarted

Plugins/Experimental/ProceduralVegetationEditor/Source/ProceduralVegetationEditor/Private/PVEditor.h, строка 66 · prototype

```
void FPVEditor::OnNodeToolStarted(UPCGEditorGraphNodeBase * InteractiveNode)
```

[Разбор связанной реализации](symbols-0314.md#sym-313554)

<a id="sym-313595"></a>

## FPVEditor::CreateCollectionSpreadSheetWidget

Plugins/Experimental/ProceduralVegetationEditor/Source/ProceduralVegetationEditor/Private/PVEditor.h, строка 69 · prototype

```
TSharedRef<SCollectionSpreadSheetWidget> FPVEditor::CreateCollectionSpreadSheetWidget()
```

[Разбор связанной реализации](symbols-0314.md#sym-313549)

<a id="sym-313596"></a>

## FPVEditor::GetStackFromPin

Plugins/Experimental/ProceduralVegetationEditor/Source/ProceduralVegetationEditor/Private/PVEditor.h, строка 72 · prototype

```
FPCGStack FPVEditor::GetStackFromPin(const UPCGPin * InPin) const
```

[Разбор связанной реализации](symbols-0314.md#sym-313550)

<a id="sym-313597"></a>

## FPVEditor::GetDataFromPin

Plugins/Experimental/ProceduralVegetationEditor/Source/ProceduralVegetationEditor/Private/PVEditor.h, строка 74 · prototype

```
const UPVData * FPVEditor::GetDataFromPin(const UPCGPin * InPin)
```

[Разбор связанной реализации](symbols-0314.md#sym-313551)

<a id="sym-313598"></a>

## FPVEditor::OnGraphExecuted

Plugins/Experimental/ProceduralVegetationEditor/Source/ProceduralVegetationEditor/Private/PVEditor.h, строка 76 · prototype

```
void FPVEditor::OnGraphExecuted(IPCGBaseSubsystem * InSubsystem,IPCGGraphExecutionSource * InExecutionSource,EPCGGenerationStatus InGenerationStatus)
```

[Разбор связанной реализации](symbols-0314.md#sym-313553)

<a id="sym-313599"></a>

## FPVEditor::ChangeNodeInspection

Plugins/Experimental/ProceduralVegetationEditor/Source/ProceduralVegetationEditor/Private/PVEditor.h, строка 79 · prototype

```
void FPVEditor::ChangeNodeInspection(UPCGEditorGraphNodeBase * InNode)
```

[Разбор связанной реализации](symbols-0314.md#sym-313555)

<a id="sym-313600"></a>

## FPVEditor::OnLockNodeSelection

Plugins/Experimental/ProceduralVegetationEditor/Source/ProceduralVegetationEditor/Private/PVEditor.h, строка 80 · prototype

```
void FPVEditor::OnLockNodeSelection()
```

[Разбор связанной реализации](symbols-0314.md#sym-313557)

<a id="sym-313601"></a>

## FPVEditor::GetFirstSelectedNode

Plugins/Experimental/ProceduralVegetationEditor/Source/ProceduralVegetationEditor/Private/PVEditor.h, строка 82 · prototype

```
TObjectPtr<UPCGNode> FPVEditor::GetFirstSelectedNode()
```

[Разбор связанной реализации](symbols-0314.md#sym-313558)

<a id="sym-313602"></a>

## FPVEditor::GetFirstSelectedEdNode

Plugins/Experimental/ProceduralVegetationEditor/Source/ProceduralVegetationEditor/Private/PVEditor.h, строка 83 · prototype

```
TObjectPtr<UPCGEditorGraphNodeBase> FPVEditor::GetFirstSelectedEdNode()
```

[Разбор связанной реализации](symbols-0314.md#sym-313559)

<a id="sym-313603"></a>

## FPVEditor::IsNodeSelected

Plugins/Experimental/ProceduralVegetationEditor/Source/ProceduralVegetationEditor/Private/PVEditor.h, строка 84 · prototype

```
bool FPVEditor::IsNodeSelected(TObjectPtr<UPCGNode> InNode)
```

[Разбор связанной реализации](symbols-0314.md#sym-313560)

<a id="sym-313604"></a>

## FPVEditor::GetNodeBeingInspected

Plugins/Experimental/ProceduralVegetationEditor/Source/ProceduralVegetationEditor/Private/PVEditor.h, строка 86 · prototype

```
TObjectPtr<UPCGNode> FPVEditor::GetNodeBeingInspected()
```

[Разбор связанной реализации](symbols-0314.md#sym-313562)

<a id="sym-313605"></a>

## FPVEditor::SetNodeBeingInspected

Plugins/Experimental/ProceduralVegetationEditor/Source/ProceduralVegetationEditor/Private/PVEditor.h, строка 87 · prototype

```
void FPVEditor::SetNodeBeingInspected(TObjectPtr<UPCGEditorGraphNodeBase> InNode)
```

[Разбор связанной реализации](symbols-0314.md#sym-313564)

<a id="sym-313606"></a>

## FPVEditor::IsInspectedNodeStale

Plugins/Experimental/ProceduralVegetationEditor/Source/ProceduralVegetationEditor/Private/PVEditor.h, строка 90 · prototype

```
bool FPVEditor::IsInspectedNodeStale() const
```

[Разбор связанной реализации](symbols-0314.md#sym-313563)

Комментарий исходника

```
Returns true if the currently inspected EdNode no longer exists in its owning graph (i.e. was deleted).
```

<a id="sym-313607"></a>

## FPVEditor::ClearInspection

Plugins/Experimental/ProceduralVegetationEditor/Source/ProceduralVegetationEditor/Private/PVEditor.h, строка 97 · prototype

```
void FPVEditor::ClearInspection()
```

[Разбор связанной реализации](symbols-0314.md#sym-313556)

Комментарий исходника

```
Fully releases inspection: clears base PCG inspection bookkeeping, tears down the drawn viewport scene,
clears the "Previewing Output of Node" banner and the stats overlay, and resets all inspection state.
Safe to call (no-op) when nothing is inspected.
```

<a id="sym-313608"></a>

## FPVEditor::UpdateInspectedCollection

Plugins/Experimental/ProceduralVegetationEditor/Source/ProceduralVegetationEditor/Private/PVEditor.h, строка 99 · prototype

```
void FPVEditor::UpdateInspectedCollection()
```

[Разбор связанной реализации](symbols-0314.md#sym-313565)

<a id="sym-313609"></a>

## FPVEditor::UpdateCollectionSpreadSheet

Plugins/Experimental/ProceduralVegetationEditor/Source/ProceduralVegetationEditor/Private/PVEditor.h, строка 101 · prototype

```
void FPVEditor::UpdateCollectionSpreadSheet()
```

[Разбор связанной реализации](symbols-0314.md#sym-313566)

<a id="sym-313610"></a>

## FPVEditor::GatherStats

Plugins/Experimental/ProceduralVegetationEditor/Source/ProceduralVegetationEditor/Private/PVEditor.h, строка 103 · prototype

```
void FPVEditor::GatherStats(TArray<FText> & OverlayStats)
```

[Разбор связанной реализации](symbols-0314.md#sym-313567)

<a id="sym-313611"></a>

## FPVEditor::UpdateStats

Plugins/Experimental/ProceduralVegetationEditor/Source/ProceduralVegetationEditor/Private/PVEditor.h, строка 104 · prototype

```
void FPVEditor::UpdateStats()
```

[Разбор связанной реализации](symbols-0314.md#sym-313568)

<a id="sym-313612"></a>

## FPVEditor::OnExport

Plugins/Experimental/ProceduralVegetationEditor/Source/ProceduralVegetationEditor/Private/PVEditor.h, строка 106 · prototype

```
void FPVEditor::OnExport()
```

[Разбор связанной реализации](symbols-0314.md#sym-313569)

<a id="sym-313613"></a>

## FPVEditorCommands::FPVEditorCommands

Plugins/Experimental/ProceduralVegetationEditor/Source/ProceduralVegetationEditor/Private/PVEditorCommands.cpp, строка 9 · function

```
FPVEditorCommands::FPVEditorCommands()
```

AST · строки 9–16

```
10 Инициализирует — : TCommands<FPVEditorCommands>( "PVPCGEditor", LOCTEXT("ContextDesc", "Procedural Vegetation Editor"), NAME_None, FAppStyle::GetAppStyleSetName())
15 Пустое тело функции.
```

<a id="sym-313614"></a>

## FPVEditorCommands::RegisterCommands

Plugins/Experimental/ProceduralVegetationEditor/Source/ProceduralVegetationEditor/Private/PVEditorCommands.cpp, строка 18 · function

```
void FPVEditorCommands::RegisterCommands()
```

AST · строки 18–26

```
20 Вызывает UI_COMMAND(Export, "Export", "Export outputs.", EUserInterfaceActionType::Button, FInputChord(EModifierKey::Control, EKeys::E))
21 Вызывает UI_COMMAND(ShowMannequin, "Mannequin", "Show/Hide Mannequin", EUserInterfaceActionType::ToggleButton, FInputChord(EModifierKey::Control, EKeys::M))
22 Вызывает UI_COMMAND(ShowScaleVisualization, "Scale Visualization", "Show/Hide Scale Visualization", EUserInterfaceActionType::ToggleButton, FInputChord(EModifierKey::Control, EKeys::V))
23 Вызывает UI_COMMAND(ShowStats, "Stats Overlay", "Show/Hide Viewport Stats Overlay", EUserInterfaceActionType::ToggleButton, FInputChord())
24 Вызывает UI_COMMAND(AutoFocusViewport, "Auto focus viewport", "Auto focus viewport on node selection and visualization mode switch", EUserInterfaceActionType::ToggleButton, FInputChord())
25 Вызывает UI_COMMAND(LockNodeInspection, "LockNodeInspection", "Lock node inspection.", EUserInterfaceActionType::Button, FInputChord(EModifierKey::Control, EKeys::L))
```

<a id="sym-313615"></a>

## FPVEditorCommands::FPVEditorCommands

Plugins/Experimental/ProceduralVegetationEditor/Source/ProceduralVegetationEditor/Private/PVEditorCommands.h, строка 10 · prototype

```
FPVEditorCommands::FPVEditorCommands()
```

[Разбор связанной реализации](symbols-0314.md#sym-313613)

<a id="sym-313616"></a>

## FPVEditorCommands::RegisterCommands

Plugins/Experimental/ProceduralVegetationEditor/Source/ProceduralVegetationEditor/Private/PVEditorCommands.h, строка 13 · prototype

```
void FPVEditorCommands::RegisterCommands()
```

[Разбор связанной реализации](symbols-0314.md#sym-313614)

Комментарий исходника

```
~Begin TCommands<> interface
```

<a id="sym-313617"></a>

## __anon5f67f2c60111::GetPCGNodesCategoryOverrides

Plugins/Experimental/ProceduralVegetationEditor/Source/ProceduralVegetationEditor/Private/PVEditorSchema.cpp, строка 21 · function

```
const TMap<TSubclassOf<UPCGSettings>,FText> & __anon5f67f2c60111::GetPCGNodesCategoryOverrides()
```

Границы Ctags · строки 21–32

```
23 Объявляет — static const TMap<TSubclassOf<UPCGSettings>, FText> Map = { // PV class that does not derive from UPVBaseSettings { UPVPointScatterSettings::StaticClass(), NSLOCTEXT("PVNodeCategories", "CategorySeedLabel", "Seed") }, // PCG-exposed classes (filtered list lives in GetGraphEditorCustomization above) { UPCGCreateAttributeSetSettings::StaticClass(), NSLOCTEXT("PVNodeCategories", "CategoryParamsLabel", "Params") }, { UPCGMetadataMathsSettings::StaticClass(), NSLOCTEXT("PVNodeCategories", "CategoryMathLabel", "Math") }, { UPCGMultiSelectSettings::StaticClass(), NSLOCTEXT("PVNodeCategories", "CategoryControlFlowLabel", "Control flow") }, };
31 Возвращает Map
```

<a id="sym-313618"></a>

## __anon5f67f2c60111::ResolveCategoryOverride

Plugins/Experimental/ProceduralVegetationEditor/Source/ProceduralVegetationEditor/Private/PVEditorSchema.cpp, строка 40 · function

```
FText __anon5f67f2c60111::ResolveCategoryOverride(TSubclassOf<UPCGSettings> SettingsClass)
```

AST · строки 40–65

```
42 Если (!SettingsClass)
44   Возвращает FText::GetEmpty()
47 Объявляет — const UObject* DefaultObject = SettingsClass->GetDefaultObject();
49 Если (const UPVBaseSettings* PVDefault = Cast<UPVBaseSettings>(DefaultObject))
51   Объявляет — const FText VirtualOverride = PVDefault->GetCategoryOverride();
53   Если (!VirtualOverride.IsEmpty())
55     Возвращает VirtualOverride
59 Если (const FText* MapEntry = GetPCGNodesCategoryOverrides().Find(SettingsClass))
61   Возвращает *MapEntry
64 Возвращает FText::GetEmpty()
```

<a id="sym-313619"></a>

## UPVEditorSchema::GetElementTypeFiltering

Plugins/Experimental/ProceduralVegetationEditor/Source/ProceduralVegetationEditor/Private/PVEditorSchema.cpp, строка 68 · function

```
EPCGElementType UPVEditorSchema::GetElementTypeFiltering() const
```

AST · строки 68–71

```
70 Возвращает EPCGElementType::Native | EPCGElementType::Other
```

<a id="sym-313620"></a>

## UPVEditorSchema::GetSubgraphSettingsClass

Plugins/Experimental/ProceduralVegetationEditor/Source/ProceduralVegetationEditor/Private/PVEditorSchema.cpp, строка 73 · function

```
TSubclassOf<UPCGBaseSubgraphSettings> UPVEditorSchema::GetSubgraphSettingsClass() const
```

Возвращает результат UPVSubgraphSettings::StaticClass без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 73–76

```
75 Возвращает UPVSubgraphSettings::StaticClass()
```

<a id="sym-313621"></a>

## UPVEditorSchema::GetGraphEditorCustomization

Plugins/Experimental/ProceduralVegetationEditor/Source/ProceduralVegetationEditor/Private/PVEditorSchema.cpp, строка 78 · function

```
const FPCGGraphEditorCustomization & UPVEditorSchema::GetGraphEditorCustomization(const UEdGraph * InEdGraph) const
```

Границы Ctags · строки 78–95

```
80 Объявляет — static const FPCGGraphEditorCustomization GraphEditorCustomization { .bFilterSettings = true, .FilteredSettingsTypes = { UPVBaseSettings::StaticClass(), UPCGCreateAttributeSetSettings::StaticClass(), UPCGMetadataMathsSettings::StaticClass(), UPVSubgraphSettings::StaticClass(), UPVPointScatterSettings::StaticClass(), UPCGMultiSelectSettings::StaticClass() } };
94 Возвращает GraphEditorCustomization
```

<a id="sym-313622"></a>

## UPVEditorSchema::GetNativeElementActions

Plugins/Experimental/ProceduralVegetationEditor/Source/ProceduralVegetationEditor/Private/PVEditorSchema.cpp, строка 97 · function

```
void UPVEditorSchema::GetNativeElementActions(FGraphActionMenuBuilder & ActionMenuBuilder,const FPCGActionsFilter & ActionFilter) const
```

AST · строки 97–123

```
99 Объявляет — const int32 ActionCountBefore = ActionMenuBuilder.GetNumActions();
101 Вызывает Super::GetNativeElementActions(ActionMenuBuilder, ActionFilter)
103 Объявляет — const int32 ActionCountAfter = ActionMenuBuilder.GetNumActions();
105 Цикл — for (int32 Index = ActionCountBefore; Index < ActionCountAfter; ++Index)
107   Объявляет — TSharedPtr<FEdGraphSchemaAction>& Action = ActionMenuBuilder.GetSchemaAction(Index);
109   Если (!Action.IsValid() || Action->GetTypeId() != FPCGEditorGraphSchemaAction_NewNativeElement::StaticGetTypeId())
111     Переходит к следующей итерации — continue;
114   Объявляет — TSharedPtr<FPCGEditorGraphSchemaAction_NewNativeElement> PCGAction = StaticCastSharedPtr<FPCGEditorGraphSchemaAction_NewNativeElement>(Action);
116   Объявляет — const FText CategoryOverride = ResolveCategoryOverride(PCGAction->SettingsClass);
118   Если (!CategoryOverride.IsEmpty())
120     Вызывает PCGAction->CosmeticUpdateCategory(CategoryOverride)
```

<a id="sym-313623"></a>

## UPVEditorSchema::GetElementTypeFiltering

Plugins/Experimental/ProceduralVegetationEditor/Source/ProceduralVegetationEditor/Private/PVEditorSchema.h, строка 15 · prototype

```
EPCGElementType UPVEditorSchema::GetElementTypeFiltering() const
```

[Разбор связанной реализации](symbols-0314.md#sym-313619)

Комментарий исходника

```
Return the element type filtering for the current editor. By default it is all.
```

<a id="sym-313624"></a>

## UPVEditorSchema::GetSubgraphSettingsClass

Plugins/Experimental/ProceduralVegetationEditor/Source/ProceduralVegetationEditor/Private/PVEditorSchema.h, строка 17 · prototype

```
TSubclassOf<UPCGBaseSubgraphSettings> UPVEditorSchema::GetSubgraphSettingsClass() const
```

[Разбор связанной реализации](symbols-0314.md#sym-313620)

<a id="sym-313625"></a>

## UPVEditorSchema::GetGraphEditorCustomization

Plugins/Experimental/ProceduralVegetationEditor/Source/ProceduralVegetationEditor/Private/PVEditorSchema.h, строка 20 · prototype

```
const FPCGGraphEditorCustomization & UPVEditorSchema::GetGraphEditorCustomization(const UEdGraph * InEdGraph) const
```

[Разбор связанной реализации](symbols-0314.md#sym-313621)

Комментарий исходника

```
Return the graph customization for this editor. By default it is the one provided by the graph.
```

<a id="sym-313626"></a>

## UPVEditorSchema::GetNativeElementActions

Plugins/Experimental/ProceduralVegetationEditor/Source/ProceduralVegetationEditor/Private/PVEditorSchema.h, строка 23 · prototype

```
void UPVEditorSchema::GetNativeElementActions(FGraphActionMenuBuilder & ActionMenuBuilder,const FPCGActionsFilter & ActionFilter) const
```

[Разбор связанной реализации](symbols-0314.md#sym-313622)

<a id="sym-313627"></a>

## DEFINE_LOG_CATEGORY

Plugins/Experimental/ProceduralVegetationEditor/Source/ProceduralVegetationEditor/Private/ProceduralVegetationEditorModule.cpp, строка 61 · prototype

```
DEFINE_LOG_CATEGORY(LogProceduralVegetationEditor)
```

[Одноимённые определения макроса](macros.md#macro-422)

<a id="sym-313628"></a>

## FProceduralVegetationEditorModule::StartupModule

Plugins/Experimental/ProceduralVegetationEditor/Source/ProceduralVegetationEditor/Private/ProceduralVegetationEditorModule.cpp, строка 65 · function

```
void FProceduralVegetationEditorModule::StartupModule()
```

AST · строки 65–90

```
68 Вызывает RegisterMenus()
69 Вызывает FPVEditorCommands::Register()
70 Вызывает RegisterLevelEditorMenuExtension()
71 Вызывает RegisterPinColorAndIcons()
74 Объявляет — FPCGDataVisualizationRegistry& DataVisRegistry = FPCGModule::GetMutablePCGDataVisualizationRegistry();
75 Вызывает DataVisRegistry.RegisterPCGDataVisualization(UPVData::StaticClass(), MakeUnique<const FPVDataVisualization>())
77 Объявляет — FPropertyEditorModule& PropertyEditor = FModuleManager::LoadModuleChecked<FPropertyEditorModule>("PropertyEditor");
78 Вызывает PropertyEditor.RegisterCustomPropertyTypeLayout(FPVExportParams::StaticStruct()->GetFName(), FOnGetPropertyTypeCustomizationInstance::CreateStatic(&FPVOutputSettingsCustomizations::MakeInstance))
79 Вызывает PropertyEditor.RegisterCustomPropertyTypeLayout(FPVColliderParams::StaticStruct()->GetFName(), FOnGetPropertyTypeCustomizationInstance::CreateStatic(&FPVColliderParamsCustomization::MakeInstance))
80 Вызывает PropertyEditor.RegisterCustomPropertyTypeLayout(FPVFloatRamp::StaticStruct()->GetFName(), FOnGetPropertyTypeCustomizationInstance::CreateStatic(&FPVFloatRampCustomization::MakeInstance))
81 Вызывает PropertyEditor.RegisterCustomPropertyTypeLayout(FLoopDebugStepper::StaticStruct()->GetFName(), FOnGetPropertyTypeCustomizationInstance::CreateStatic(&FPVLoopDebugStepperCustomization::MakeInstance))
82 Вызывает PropertyEditor.RegisterCustomPropertyTypeLayout(FPVImportStaticMeshParams::StaticStruct()->GetFName(), FOnGetPropertyTypeCustomizationInstance::CreateStatic(&FPVImportStaticMeshParamsCustomization::MakeInstance))
84 Вызывает PropertyEditor.RegisterCustomClassLayout(UPVTrunkTextureSetupSettings::StaticClass()->GetFName(), FOnGetDetailCustomizationInstance::CreateStatic(&FPVTrunkTextureSetupSettingsCustomization::MakeInstance))
85 Вызывает PropertyEditor.RegisterCustomClassLayout(UPVGrowerSettings::StaticClass()->GetFName(), FOnGetDetailCustomizationInstance::CreateStatic(&FPVGrowerSettingsCustomization::MakeInstance))
86 Вызывает PropertyEditor.RegisterCustomClassLayout(UPVGrowerBaseSettings::StaticClass()->GetFName(), FOnGetDetailCustomizationInstance::CreateStatic(&FPVGrowerSettingsCustomization::MakeInstance))
88 Объявляет — FMessageLogModule& MessageLogModule = FModuleManager::LoadModuleChecked<FMessageLogModule>("MessageLog");
89 Вызывает MessageLogModule.RegisterLogListing(PVEditor::MessageLogName, LOCTEXT("PVEditorLogLabel", "Procedural Vegetation Editor"))
```

<a id="sym-313629"></a>

## FProceduralVegetationEditorModule::ShutdownModule

Plugins/Experimental/ProceduralVegetationEditor/Source/ProceduralVegetationEditor/Private/ProceduralVegetationEditorModule.cpp, строка 92 · function

```
void FProceduralVegetationEditorModule::ShutdownModule()
```

AST · строки 92–117

```
94 Вызывает UnregisterLevelEditorMenuExtension()
95 Вызывает UnregisterPinColorAndIcons()
96 Вызывает FPVEditorCommands::Unregister()
98 Если (UObjectInitialized() && !IsEngineExitRequested())
100   Если (FPropertyEditorModule* PropertyEditor = FModuleManager::GetModulePtr<FPropertyEditorModule>("PropertyEditor"))
102     Вызывает PropertyEditor->UnregisterCustomPropertyTypeLayout(FPVExportParams::StaticStruct()->GetFName())
103     Вызывает PropertyEditor->UnregisterCustomPropertyTypeLayout(FPVColliderParams::StaticStruct()->GetFName())
104     Вызывает PropertyEditor->UnregisterCustomPropertyTypeLayout(FPVFloatRamp::StaticStruct()->GetFName())
105     Вызывает PropertyEditor->UnregisterCustomPropertyTypeLayout(FLoopDebugStepper::StaticStruct()->GetFName())
106     Вызывает PropertyEditor->UnregisterCustomPropertyTypeLayout(FPVImportStaticMeshParams::StaticStruct()->GetFName())
107     Вызывает PropertyEditor->UnregisterCustomClassLayout(UPVTrunkTextureSetupSettings::StaticClass()->GetFName())
108     Вызывает PropertyEditor->UnregisterCustomClassLayout(UPVGrowerSettings::StaticClass()->GetFName())
109     Вызывает PropertyEditor->UnregisterCustomClassLayout(UPVGrowerBaseSettings::StaticClass()->GetFName())
113 Если (FMessageLogModule* MessageLogModule = FModuleManager::LoadModulePtr<FMessageLogModule>("MessageLog"))
115   Вызывает MessageLogModule->UnregisterLogListing(PVEditor::MessageLogName)
```

<a id="sym-313630"></a>

## FProceduralVegetationEditorModule::RegisterMenus

Plugins/Experimental/ProceduralVegetationEditor/Source/ProceduralVegetationEditor/Private/ProceduralVegetationEditorModule.cpp, строка 119 · function

```
void FProceduralVegetationEditorModule::RegisterMenus()
```

AST · строки 119–159

```
122 Объявляет — FToolMenuOwnerScoped OwnerScoped(this);
125 Объявляет — auto AddToContextMenuSection = [this](FToolMenuSection& Section) { Section.AddDynamicEntry("Open in Procedural Vegetation Editor", FNewToolMenuSectionDelegate::CreateLambda( [this](FToolMenuSection& InSection) { if (const UContentBrowserAssetContextMenuContext* Context = UContentBrowserAssetContextMenuContext::FindContextWithAssets(InSection)) { { const TAttribute<FText> Label = LOCTEXT("Mesh_OpenInProceduralVegetationEditorLabel", "Open in Procedural Vegetation Editor"); const TAttribute<FText> ToolTip = LOCTEXT("Mesh_OpenInProceduralVegetationEditorToolTip", "Open the mesh in the Procedural Vegetation Editor."); const FSlateIcon Icon = FSlateIcon(FAppStyle::GetAppStyleSetName(), "Icons.Edit"); FToolUIAction UIAction; UIAction.ExecuteAction = FToolMenuExecuteAction::CreateRaw(this, &FProceduralVegetationEditorModule::ExecuteOpenInPVEditor); UIAction.CanExecuteAction = FToolMenuCanExecuteAction::CreateRaw(this, &FProceduralVegetationEditorModule::CanExecuteOpenInPVEditor); UIAction.IsActionVisibleDelegate = FToolMenuIsActionButtonVisible::CreateRaw(this, &FProceduralVegetationEditorModule::CanExecuteOpenInPVEditor); InSection.AddMenuEntry("Mesh_OpenInProceduralVegetationEditor", Label, ToolTip, Icon, UIAction); } } })); };
148 Объявляет — UToolMenu* StaticMeshMenu = UE::ContentBrowser::ExtendToolMenu_AssetContextMenu(UStaticMesh::StaticClass());
149 Объявляет — FToolMenuSection& StaticMeshSection = StaticMeshMenu->FindOrAddSection("GetAssetActions");
150 Вызывает AddToContextMenuSection(StaticMeshSection)
152 Объявляет — UToolMenu* SkeletalMeshMenu = UE::ContentBrowser::ExtendToolMenu_AssetContextMenu(USkeletalMesh::StaticClass());
153 Объявляет — FToolMenuSection& SkeletalMeshSection = SkeletalMeshMenu->FindOrAddSection("GetAssetActions");
154 Вызывает AddToContextMenuSection(SkeletalMeshSection)
156 Объявляет — UToolMenu* SkeletonMenu = UE::ContentBrowser::ExtendToolMenu_AssetContextMenu(USkeleton::StaticClass());
157 Объявляет — FToolMenuSection& SkeletonSection = SkeletonMenu->FindOrAddSection("GetAssetActions");
158 Вызывает AddToContextMenuSection(SkeletonSection)
```

<a id="sym-313631"></a>

## FProceduralVegetationEditorModule::RegisterMenus::__anon08dd97bc0102

Plugins/Experimental/ProceduralVegetationEditor/Source/ProceduralVegetationEditor/Private/ProceduralVegetationEditorModule.cpp, строка 126 · function

```
FProceduralVegetationEditorModule::RegisterMenus::__anon08dd97bc0102(FToolMenuSection& Section)
```

Лямбда AST · строки 126–146

```
125 Захват лямбды — [this]
127 Вызывает Section.AddDynamicEntry("Open in Procedural Vegetation Editor", FNewToolMenuSectionDelegate::CreateLambda( [this](FToolMenuSection& InSection) { if (const UContentBrowserAssetContextMenuContext* Context = UContentBrowserAssetContextMenuContext::FindContextWithAssets(InSection)) { { const TAttribute<FText> Label = LOCTEXT("Mesh_OpenInProceduralVegetationEditorLabel", "Open in Procedural Vegetation Editor"); const TAttribute<FText> ToolTip = LOCTEXT("Mesh_OpenInProceduralVegetationEditorToolTip", "Open the mesh in the Procedural Vegetation Editor."); const FSlateIcon Icon = FSlateIcon(FAppStyle::GetAppStyleSetName(), "Icons.Edit"); FToolUIAction UIAction; UIAction.ExecuteAction = FToolMenuExecuteAction::CreateRaw(this, &FProceduralVegetationEditorModule::ExecuteOpenInPVEditor); UIAction.CanExecuteAction = FToolMenuCanExecuteAction::CreateRaw(this, &FProceduralVegetationEditorModule::CanExecuteOpenInPVEditor); UIAction.IsActionVisibleDelegate = FToolMenuIsActionButtonVisible::CreateRaw(this, &FProceduralVegetationEditorModule::CanExecuteOpenInPVEditor); InSection.AddMenuEntry("Mesh_OpenInProceduralVegetationEditor", Label, ToolTip, Icon, UIAction); } } }))
```

<a id="sym-313632"></a>

## FProceduralVegetationEditorModule::RegisterMenus::__anon08dd97bc0102::__anon08dd97bc0202

Plugins/Experimental/ProceduralVegetationEditor/Source/ProceduralVegetationEditor/Private/ProceduralVegetationEditorModule.cpp, строка 129 · function

```
FProceduralVegetationEditorModule::RegisterMenus::__anon08dd97bc0102::__anon08dd97bc0202(FToolMenuSection& InSection)
```

Лямбда AST · строки 129–145

```
128 Захват лямбды — [this]
130 Если (const UContentBrowserAssetContextMenuContext* Context = UContentBrowserAssetContextMenuContext::FindContextWithAssets(InSection))
133   Объявляет — const TAttribute<FText> Label = LOCTEXT("Mesh_OpenInProceduralVegetationEditorLabel", "Open in Procedural Vegetation Editor");
134   Объявляет — const TAttribute<FText> ToolTip = LOCTEXT("Mesh_OpenInProceduralVegetationEditorToolTip", "Open the mesh in the Procedural Vegetation Editor.");
135   Объявляет — const FSlateIcon Icon = FSlateIcon(FAppStyle::GetAppStyleSetName(), "Icons.Edit");
137   Объявляет — FToolUIAction UIAction;
138   Записывает в UIAction.ExecuteAction значение FToolMenuExecuteAction::CreateRaw(this, &FProceduralVegetationEditorModule::ExecuteOpenInPVEditor)
139   Записывает в UIAction.CanExecuteAction значение FToolMenuCanExecuteAction::CreateRaw(this, &FProceduralVegetationEditorModule::CanExecuteOpenInPVEditor)
140   Записывает в UIAction.IsActionVisibleDelegate значение FToolMenuIsActionButtonVisible::CreateRaw(this, &FProceduralVegetationEditorModule::CanExecuteOpenInPVEditor)
142   Вызывает InSection.AddMenuEntry("Mesh_OpenInProceduralVegetationEditor", Label, ToolTip, Icon, UIAction)
```

<a id="sym-313633"></a>

## FProceduralVegetationEditorModule::ExecuteOpenInPVEditor

Plugins/Experimental/ProceduralVegetationEditor/Source/ProceduralVegetationEditor/Private/ProceduralVegetationEditorModule.cpp, строка 161 · function

```
void FProceduralVegetationEditorModule::ExecuteOpenInPVEditor(const FToolMenuContext & InContext)
```

AST · строки 161–175

```
163 Если (const UContentBrowserAssetContextMenuContext* Context = UContentBrowserAssetContextMenuContext::FindContextWithAssets(InContext))
165   Объявляет — const TArray<UObject*> &Objects = Context->LoadSelectedObjects<UObject>();
167   Цикл — for (auto Iterator = Objects.CreateConstIterator(); Iterator; ++Iterator)
169     Если (UProceduralVegetation* ProceduralVegetation = GetProceduralVegetationFromAsset(*Iterator))
171       Вызывает GEditor->GetEditorSubsystem<UAssetEditorSubsystem>()->OpenEditorForAsset(ProceduralVegetation)
```

<a id="sym-313634"></a>

## FProceduralVegetationEditorModule::CanExecuteOpenInPVEditor

Plugins/Experimental/ProceduralVegetationEditor/Source/ProceduralVegetationEditor/Private/ProceduralVegetationEditorModule.cpp, строка 177 · function

```
bool FProceduralVegetationEditorModule::CanExecuteOpenInPVEditor(const FToolMenuContext & InContext)
```

AST · строки 177–193

```
179 Если (const UContentBrowserAssetContextMenuContext* Context = UContentBrowserAssetContextMenuContext::FindContextWithAssets(InContext))
181   Объявляет — const TArray<UObject*> &Objects = Context->LoadSelectedObjects<UObject>();
183   Цикл — for (auto Iterator = Objects.CreateConstIterator(); Iterator; ++Iterator)
185     Если (GetProceduralVegetationFromAsset(*Iterator))
187       Возвращает true
192 Возвращает false
```

<a id="sym-313635"></a>

## FProceduralVegetationEditorModule::RegisterLevelEditorMenuExtension

Plugins/Experimental/ProceduralVegetationEditor/Source/ProceduralVegetationEditor/Private/ProceduralVegetationEditorModule.cpp, строка 195 · function

```
void FProceduralVegetationEditorModule::RegisterLevelEditorMenuExtension()
```

AST · строки 195–202

```
197 Объявляет — FLevelEditorModule& LevelEditorModule = FModuleManager::LoadModuleChecked< FLevelEditorModule >( "LevelEditor" );
198 Объявляет — TArray< FLevelEditorModule::FLevelViewportMenuExtender_SelectedActors >& CBMenuExtenderDelegates = LevelEditorModule.GetAllLevelViewportContextMenuExtenders();
200 Вызывает CBMenuExtenderDelegates.Add( FLevelEditorModule::FLevelViewportMenuExtender_SelectedActors::CreateStatic( &FProceduralVegetationEditorModule::OnExtendLevelEditorActorSelectionMenu ) )
201 Записывает в LevelEditorExtenderDelegateHandle значение CBMenuExtenderDelegates.Last().GetHandle()
```

<a id="sym-313636"></a>

## FProceduralVegetationEditorModule::UnregisterLevelEditorMenuExtension

Plugins/Experimental/ProceduralVegetationEditor/Source/ProceduralVegetationEditor/Private/ProceduralVegetationEditorModule.cpp, строка 204 · function

```
void FProceduralVegetationEditorModule::UnregisterLevelEditorMenuExtension()
```

AST · строки 204–216

```
206 Если ( LevelEditorExtenderDelegateHandle.IsValid() && FModuleManager::Get().IsModuleLoaded( "LevelEditor" ) )
208   Объявляет — FLevelEditorModule& LevelEditorModule = FModuleManager::GetModuleChecked< FLevelEditorModule >( "LevelEditor" );
209   Объявляет — TArray< FLevelEditorModule::FLevelViewportMenuExtender_SelectedActors >& CBMenuExtenderDelegates = LevelEditorModule.GetAllLevelViewportContextMenuExtenders();
211   Вызывает CBMenuExtenderDelegates.RemoveAll([ this ]( const FLevelEditorModule::FLevelViewportMenuExtender_SelectedActors& Delegate ) { return Delegate.GetHandle() == LevelEditorExtenderDelegateHandle; })
```

<a id="sym-313637"></a>

## FProceduralVegetationEditorModule::UnregisterLevelEditorMenuExtension::__anon08dd97bc0302

Plugins/Experimental/ProceduralVegetationEditor/Source/ProceduralVegetationEditor/Private/ProceduralVegetationEditorModule.cpp, строка 212 · function

```
FProceduralVegetationEditorModule::UnregisterLevelEditorMenuExtension::__anon08dd97bc0302( const FLevelEditorModule::FLevelViewportMenuExtender_SelectedActors& Delegate )
```

Лямбда AST · строки 212–214

```
211 Захват лямбды — [ this ]
213 Возвращает Delegate.GetHandle() == LevelEditorExtenderDelegateHandle
```

<a id="sym-313638"></a>

## FProceduralVegetationEditorModule::RegisterPinColorAndIcons

Plugins/Experimental/ProceduralVegetationEditor/Source/ProceduralVegetationEditor/Private/ProceduralVegetationEditorModule.cpp, строка 218 · function

```
void FProceduralVegetationEditorModule::RegisterPinColorAndIcons()
```

AST · строки 218–224

```
220 Объявляет — FPCGDataTypeRegistry& TypeRegistry = FPCGModule::GetMutableDataTypeRegistry();
222 Вызывает TypeRegistry.RegisterPinColorFunction(FPVDataTypeInfoGrowth::AsId(), [](const FPCGDataTypeIdentifier&) { return GetDefault<UPVEditorSettings>()->GrowthDataPinColor; })
223 Вызывает TypeRegistry.RegisterPinColorFunction(FPVDataTypeInfoMesh::AsId(), [](const FPCGDataTypeIdentifier&) { return GetDefault<UPVEditorSettings>()->MeshDataPinColor; })
```

<a id="sym-313639"></a>

## FProceduralVegetationEditorModule::RegisterPinColorAndIcons::__anon08dd97bc0402

Plugins/Experimental/ProceduralVegetationEditor/Source/ProceduralVegetationEditor/Private/ProceduralVegetationEditorModule.cpp, строка 222 · function

```
FProceduralVegetationEditorModule::RegisterPinColorAndIcons::__anon08dd97bc0402(const FPCGDataTypeIdentifier&)
```

Лямбда AST · строки 222–222

```
222 Захват лямбды — []
222 Возвращает GetDefault<UPVEditorSettings>()->GrowthDataPinColor
```

<a id="sym-313640"></a>

## FProceduralVegetationEditorModule::RegisterPinColorAndIcons::__anon08dd97bc0502

Plugins/Experimental/ProceduralVegetationEditor/Source/ProceduralVegetationEditor/Private/ProceduralVegetationEditorModule.cpp, строка 223 · function

```
FProceduralVegetationEditorModule::RegisterPinColorAndIcons::__anon08dd97bc0502(const FPCGDataTypeIdentifier&)
```

Лямбда AST · строки 223–223

```
223 Захват лямбды — []
223 Возвращает GetDefault<UPVEditorSettings>()->MeshDataPinColor
```

<a id="sym-313641"></a>

## FProceduralVegetationEditorModule::UnregisterPinColorAndIcons

Plugins/Experimental/ProceduralVegetationEditor/Source/ProceduralVegetationEditor/Private/ProceduralVegetationEditorModule.cpp, строка 226 · function

```
void FProceduralVegetationEditorModule::UnregisterPinColorAndIcons()
```

AST · строки 226–232

```
228 Объявляет — FPCGDataTypeRegistry& TypeRegistry = FPCGModule::GetMutableDataTypeRegistry();
230 Вызывает TypeRegistry.UnregisterPinColorFunction(FPVDataTypeInfoGrowth::AsId())
231 Вызывает TypeRegistry.UnregisterPinColorFunction(FPVDataTypeInfoMesh::AsId())
```

<a id="sym-313642"></a>

## FProceduralVegetationEditorModule::OnExtendLevelEditorActorSelectionMenu

Plugins/Experimental/ProceduralVegetationEditor/Source/ProceduralVegetationEditor/Private/ProceduralVegetationEditorModule.cpp, строка 234 · function

```
TSharedRef<FExtender> FProceduralVegetationEditorModule::OnExtendLevelEditorActorSelectionMenu(const TSharedRef<FUICommandList> InCommandList,TArray<AActor * > InSelectedActors)
```

AST · строки 234–272

```
236 Объявляет — TSharedRef<FExtender> Extender = MakeShared<FExtender>();
238 Объявляет — bool bShouldExtendActorActions = false;
240 Перебор — for ( AActor* Actor : InSelectedActors )
242   Если (UProceduralVegetation* ProceduralVegetation = GetProceduralVegetationFromActor(Actor))
244     Записывает в bShouldExtendActorActions значение true
247   Если ( bShouldExtendActorActions )
249     Выходит из ближайшего цикла или switch — break;
253 Если ( bShouldExtendActorActions )
256   Вызывает Extender->AddMenuExtension("ActorGeneral", EExtensionHook::After, nullptr, FMenuExtensionDelegate::CreateLambda( [InSelectedActors](FMenuBuilder& MenuBuilder) { FUIAction Action_OpenInPVEditor(FExecuteAction::CreateStatic(&FProceduralVegetationEditorModule::ExecuteOpenInPVEditorOnSelectedActors)); MenuBuilder.AddMenuEntry( LOCTEXT("MenuExtensionOpenInProceduralVegetationEditor", "Open in Procedural Vegetation Editor"), LOCTEXT("MenuExtensionOpenInProceduralVegetationEditor_Tooltip", "Open mesh in ProceduralVegetation Editor"), FSlateIcon(FAppStyle::GetAppStyleSetName(), "Icons.Edit"), Action_OpenInPVEditor, NAME_None, EUserInterfaceActionType::Button); }))
271 Возвращает Extender
```

<a id="sym-313643"></a>

## FProceduralVegetationEditorModule::OnExtendLevelEditorActorSelectionMenu::__anon08dd97bc0602

Plugins/Experimental/ProceduralVegetationEditor/Source/ProceduralVegetationEditor/Private/ProceduralVegetationEditorModule.cpp, строка 258 · function

```
FProceduralVegetationEditorModule::OnExtendLevelEditorActorSelectionMenu::__anon08dd97bc0602(FMenuBuilder& MenuBuilder)
```

Лямбда AST · строки 258–268

```
257 Захват лямбды — [InSelectedActors]
259 Объявляет — FUIAction Action_OpenInPVEditor(FExecuteAction::CreateStatic(&FProceduralVegetationEditorModule::ExecuteOpenInPVEditorOnSelectedActors));
261 Вызывает MenuBuilder.AddMenuEntry( LOCTEXT("MenuExtensionOpenInProceduralVegetationEditor", "Open in Procedural Vegetation Editor"), LOCTEXT("MenuExtensionOpenInProceduralVegetationEditor_Tooltip", "Open mesh in ProceduralVegetation Editor"), FSlateIcon(FAppStyle::GetAppStyleSetName(), "Icons.Edit"), Action_OpenInPVEditor, NAME_None, EUserInterfaceActionType::Button)
```

<a id="sym-313644"></a>

## FProceduralVegetationEditorModule::ExecuteOpenInPVEditorOnSelectedActors

Plugins/Experimental/ProceduralVegetationEditor/Source/ProceduralVegetationEditor/Private/ProceduralVegetationEditorModule.cpp, строка 274 · function

```
void FProceduralVegetationEditorModule::ExecuteOpenInPVEditorOnSelectedActors()
```

AST · строки 274–290

```
277 Объявляет — TArray<UObject*> SelectedActors;
278 Вызывает GEditor->GetSelectedActors()->GetSelectedObjects(AActor::StaticClass(), /*out*/ SelectedActors)
280 Перебор — for (UObject* SelectedObject : SelectedActors)
282   Если (AActor* SelectedActor = Cast<AActor>(SelectedObject))
284     Если (UProceduralVegetation* ProceduralVegetation = GetProceduralVegetationFromActor(SelectedActor))
286       Вызывает GEditor->GetEditorSubsystem<UAssetEditorSubsystem>()->OpenEditorForAsset(ProceduralVegetation)
```

<a id="sym-313645"></a>

## FProceduralVegetationEditorModule::GetProceduralVegetationFromAsset

Plugins/Experimental/ProceduralVegetationEditor/Source/ProceduralVegetationEditor/Private/ProceduralVegetationEditorModule.cpp, строка 292 · function

```
UProceduralVegetation * FProceduralVegetationEditorModule::GetProceduralVegetationFromAsset(UObject * InObject)
```

AST · строки 292–305

```
294 Если (IInterface_AssetUserData* IAssetUserData = Cast<IInterface_AssetUserData>(InObject))
296   Объявляет — const UProceduralVegetationLink* Data = IAssetUserData->GetAssetUserData<UProceduralVegetationLink>();
298   Если (Data && Data->Source)
300     Возвращает Data->Source
304 Возвращает nullptr
```

<a id="sym-313646"></a>

## FProceduralVegetationEditorModule::GetProceduralVegetationFromActor

Plugins/Experimental/ProceduralVegetationEditor/Source/ProceduralVegetationEditor/Private/ProceduralVegetationEditorModule.cpp, строка 307 · function

```
UProceduralVegetation * FProceduralVegetationEditorModule::GetProceduralVegetationFromActor(AActor * InActor)
```

AST · строки 307–337

```
309 Если (const AStaticMeshActor* StaticMeshActor = Cast<AStaticMeshActor>(InActor))
311   Если (StaticMeshActor && StaticMeshActor->GetStaticMeshComponent())
313     Если (UStaticMesh* StaticMesh = StaticMeshActor->GetStaticMeshComponent()->GetStaticMesh())
315       Если (UProceduralVegetation* ProceduralVegetation = GetProceduralVegetationFromAsset(StaticMesh))
317         Возвращает ProceduralVegetation
322 Иначе
322   Если (const ASkeletalMeshActor* SkeletalMeshActor = Cast<ASkeletalMeshActor>(InActor))
324     Если (SkeletalMeshActor && SkeletalMeshActor->GetSkeletalMeshComponent())
326       Если (USkeletalMesh* Mesh = SkeletalMeshActor->GetSkeletalMeshComponent()->GetSkeletalMeshAsset())
328         Если (UProceduralVegetation* ProceduralVegetation = GetProceduralVegetationFromAsset(Mesh))
330           Возвращает ProceduralVegetation
336 Возвращает nullptr
```

<a id="sym-313647"></a>

## UProceduralVegetationFactory::UProceduralVegetationFactory

Plugins/Experimental/ProceduralVegetationEditor/Source/ProceduralVegetationEditor/Private/ProceduralVegetationFactory.cpp, строка 12 · function

```
UProceduralVegetationFactory::UProceduralVegetationFactory(const FObjectInitializer & ObjectInitializer)
```

AST · строки 12–18

```
13 Инициализирует — : Super(ObjectInitializer)
15 Записывает в SupportedClass значение UProceduralVegetation::StaticClass()
16 Записывает в bCreateNew значение true
17 Записывает в bEditAfterNew значение false
```

<a id="sym-313648"></a>

## UProceduralVegetationFactory::FactoryCreateNew

Plugins/Experimental/ProceduralVegetationEditor/Source/ProceduralVegetationEditor/Private/ProceduralVegetationFactory.cpp, строка 20 · function

```
UObject * UProceduralVegetationFactory::FactoryCreateNew(UClass * InClass,UObject * InParent,FName InName,EObjectFlags InFlags,UObject * InContext,FFeedbackContext * Warn)
```

AST · строки 20–40

```
23 Объявляет — UProceduralVegetation* NewProceduralVegetation;
24 Если (SampleProceduralVegetation)
26   Записывает в NewProceduralVegetation значение NewObject<UProceduralVegetation>(InParent, InClass, InName, InFlags, SampleProceduralVegetation)
28   Объявляет — UProceduralVegetationGraph* SampleGraph = Cast<UProceduralVegetationGraph>(SampleProceduralVegetation->GetGraph());
29   Вызывает NewProceduralVegetation->CreateGraph(SampleGraph)
30   Вызывает UE_LOGF(LogProceduralVegetationEditor, Log, "New Procedural Vegetation Asset created %ls from Preset %ls", *NewProceduralVegetation->GetFName().ToString(), *SampleProceduralVegetation.GetFName().ToString())
32 Иначе
34   Записывает в NewProceduralVegetation значение NewObject<UProceduralVegetation>(InParent, InClass, InName, InFlags, InContext)
35   Вызывает NewProceduralVegetation->CreateGraph()
36   Вызывает UE_LOGF(LogProceduralVegetationEditor, Log, "New Procedural Vegetation Asset created %ls", *NewProceduralVegetation->GetFName().ToString())
39 Возвращает NewProceduralVegetation
```

<a id="sym-313649"></a>

## UProceduralVegetationFactory::ConfigureProperties

Plugins/Experimental/ProceduralVegetationEditor/Source/ProceduralVegetationEditor/Private/ProceduralVegetationFactory.cpp, строка 42 · function

```
bool UProceduralVegetationFactory::ConfigureProperties()
```

AST · строки 42–57

```
44 Записывает в SampleProceduralVegetation значение nullptr
46 Объявляет — const bool bPressedOk = SPVCreateDialog::OpenCreateModal( LOCTEXT("ProceduralVegetationFactoryConfigureProperties", "Create Procedural Vegetation"), SampleProceduralVegetation );
51 Если (SampleProceduralVegetation)
53   Записывает в SampleName значение SampleProceduralVegetation->GetName()
56 Возвращает bPressedOk
```

<a id="sym-313650"></a>

## UProceduralVegetationFactory::GetDefaultNewAssetName

Plugins/Experimental/ProceduralVegetationEditor/Source/ProceduralVegetationEditor/Private/ProceduralVegetationFactory.cpp, строка 59 · function

```
FString UProceduralVegetationFactory::GetDefaultNewAssetName() const
```

AST · строки 59–66

```
61 Если (SampleName.IsSet())
63   Возвращает SampleName.GetValue()
65 Возвращает Super::GetDefaultNewAssetName()
```

<a id="sym-313651"></a>

## UProceduralVegetationFactory::UProceduralVegetationFactory

Plugins/Experimental/ProceduralVegetationEditor/Source/ProceduralVegetationEditor/Private/ProceduralVegetationFactory.h, строка 17 · prototype

```
UProceduralVegetationFactory::UProceduralVegetationFactory(const FObjectInitializer & ObjectInitializer)
```

[Разбор связанной реализации](symbols-0314.md#sym-313647)

<a id="sym-313652"></a>

## UProceduralVegetationFactory::FactoryCreateNew

Plugins/Experimental/ProceduralVegetationEditor/Source/ProceduralVegetationEditor/Private/ProceduralVegetationFactory.h, строка 20 · prototype

```
UObject * UProceduralVegetationFactory::FactoryCreateNew(UClass * InClass,UObject * InParent,FName InName,EObjectFlags InFlags,UObject * InContext,FFeedbackContext * Warn)
```

[Разбор связанной реализации](symbols-0314.md#sym-313648)

Комментарий исходника

```
~UFactory interface
```

<a id="sym-313653"></a>

## UProceduralVegetationFactory::ShouldShowInNewMenu

Plugins/Experimental/ProceduralVegetationEditor/Source/ProceduralVegetationEditor/Private/ProceduralVegetationFactory.h, строка 21 · function

```
bool UProceduralVegetationFactory::ShouldShowInNewMenu() const
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 21–21

```
21 Возвращает true
```

<a id="sym-313654"></a>

## UProceduralVegetationFactory::ConfigureProperties

Plugins/Experimental/ProceduralVegetationEditor/Source/ProceduralVegetationEditor/Private/ProceduralVegetationFactory.h, строка 22 · prototype

```
bool UProceduralVegetationFactory::ConfigureProperties()
```

[Разбор связанной реализации](symbols-0314.md#sym-313649)

<a id="sym-313655"></a>

## UProceduralVegetationFactory::GetDefaultNewAssetName

Plugins/Experimental/ProceduralVegetationEditor/Source/ProceduralVegetationEditor/Private/ProceduralVegetationFactory.h, строка 23 · prototype

```
FString UProceduralVegetationFactory::GetDefaultNewAssetName() const
```

[Разбор связанной реализации](symbols-0314.md#sym-313650)

<a id="sym-313656"></a>

## GetTransparentViewStyle

Plugins/Experimental/ProceduralVegetationEditor/Source/ProceduralVegetationEditor/Private/SPVEditorViewport.cpp, строка 48 · function

```
FTableViewStyle & GetTransparentViewStyle()
```

Границы Ctags · строки 48–60

```
50 Объявляет — static FTableViewStyle TransparentViewStyle = [] { const FSlateColorBrush Brush(FLinearColor::Transparent); FTableViewStyle ViewStyle = FAppStyle::Get().GetWidgetStyle<FTableViewStyle>("ListView"); ViewStyle.SetBackgroundBrush(Brush); return ViewStyle; }();
59 Возвращает TransparentViewStyle
```

<a id="sym-313657"></a>

## GetTransparentViewStyle::__anone637e8680102

Plugins/Experimental/ProceduralVegetationEditor/Source/ProceduralVegetationEditor/Private/SPVEditorViewport.cpp, строка 51 · function

```
GetTransparentViewStyle::__anone637e8680102
```

Лямбда AST · строки 51–58

```
50 Захват лямбды — []
52 Объявляет — const FSlateColorBrush Brush(FLinearColor::Transparent);
54 Объявляет — FTableViewStyle ViewStyle = FAppStyle::Get().GetWidgetStyle<FTableViewStyle>("ListView");
55 Вызывает ViewStyle.SetBackgroundBrush(Brush)
57 Возвращает ViewStyle
```

<a id="sym-313658"></a>

## GetTransparentRowStyle

Plugins/Experimental/ProceduralVegetationEditor/Source/ProceduralVegetationEditor/Private/SPVEditorViewport.cpp, строка 62 · function

```
FTableRowStyle & GetTransparentRowStyle()
```

Границы Ctags · строки 62–86

```
64 Объявляет — static FTableRowStyle TransparentRowStyle = [] { FTableRowStyle Style = FAppStyle::Get().GetWidgetStyle<FTableRowStyle>("TableView.Row"); const FSlateColorBrush Brush(FLinearColor::Transparent); Style.SetEvenRowBackgroundBrush(Brush) .SetEvenRowBackgroundHoveredBrush(Brush) .SetOddRowBackgroundBrush(Brush) .SetOddRowBackgroundHoveredBrush(Brush) .SetSelectorFocusedBrush(Brush) .SetActiveBrush(Brush) .SetActiveHoveredBrush(Brush) .SetInactiveBrush(Brush) .SetInactiveHoveredBrush(Brush) .SetDropIndicator_Above(Brush) .SetDropIndicator_Onto(Brush) .SetDropIndicator_Below(Brush); return Style; }();
85 Возвращает TransparentRowStyle
```

<a id="sym-313659"></a>

## GetTransparentRowStyle::__anone637e8680202

Plugins/Experimental/ProceduralVegetationEditor/Source/ProceduralVegetationEditor/Private/SPVEditorViewport.cpp, строка 65 · function

```
GetTransparentRowStyle::__anone637e8680202
```

Лямбда AST · строки 65–84

```
64 Захват лямбды — []
66 Объявляет — FTableRowStyle Style = FAppStyle::Get().GetWidgetStyle<FTableRowStyle>("TableView.Row");
68 Объявляет — const FSlateColorBrush Brush(FLinearColor::Transparent);
70 Вызывает Style.SetEvenRowBackgroundBrush(Brush) .SetEvenRowBackgroundHoveredBrush(Brush) .SetOddRowBackgroundBrush(Brush) .SetOddRowBackgroundHoveredBrush(Brush) .SetSelectorFocusedBrush(Brush) .SetActiveBrush(Brush) .SetActiveHoveredBrush(Brush) .SetInactiveBrush(Brush) .SetInactiveHoveredBrush(Brush) .SetDropIndicator_Above(Brush) .SetDropIndicator_Onto(Brush) .SetDropIndicator_Below(Brush)
83 Возвращает Style
```

<a id="sym-313660"></a>

## SPVEditorViewport::SPVEditorViewport

Plugins/Experimental/ProceduralVegetationEditor/Source/ProceduralVegetationEditor/Private/SPVEditorViewport.cpp, строка 88 · function

```
SPVEditorViewport::SPVEditorViewport()
```

AST · строки 88–116

```
90 Записывает в FoliageComponents значение MakeShared<TArray<TObjectPtr<UMeshComponent>>>()
91 Записывает в FoliageVisibility значение MakeShared<TMap<FString, bool>>()
94 Записывает в MannequinOffsetWidget значение CreateMannequinOffsetWidget()
96 Вызывает MannequinWidgetContext.Reset(NewObject<UPVMannequinWidgetContext>())
97 Записывает в MannequinWidgetContext->MannequinOffsetWidget значение MannequinOffsetWidget
99 Вызывает FoliageComponentsContext.Reset(NewObject<UPVFoliageComponentsContext>())
100 Записывает в FoliageComponentsContext->FoliageComponents значение FoliageComponents
101 Записывает в FoliageComponentsContext->FoliageVisibility значение FoliageVisibility
103 Записывает в PreviewNodeBackgroundBrush значение MakeShared<FSlateColorBrush>(FColor{70, 100, 200})
105 Если (AdvancedPreviewScene)
107   Если (!GetPreviewProfileController()->SetActiveProfile(UDefaultEditorProfiles::GreyAmbientProfileName.ToString()))
109     Вызывает AdvancedPreviewScene->SetProfileIndex(GetDefault<UEditorPerProjectUserSettings>()->AssetViewerProfileIndex)
111   Если (!AdvancedPreviewScene->IsPostProcessingEnabled())
113     Вызывает AdvancedPreviewScene->HandleTogglePostProcessing()
```

<a id="sym-313661"></a>

## SPVEditorViewport::Construct

Plugins/Experimental/ProceduralVegetationEditor/Source/ProceduralVegetationEditor/Private/SPVEditorViewport.cpp, строка 118 · function

```
void SPVEditorViewport::Construct(const FArguments & InArgs)
```

AST · строки 118–128

```
120 Вызывает SPCGEditorViewport::Construct(SPCGEditorViewport::FArguments().ModeTools(InArgs._ModeTools))
122 Объявляет — UPCGEditorSettings* PCGEditorSettings = GetMutableDefault<UPCGEditorSettings>();
124 Если (PCGEditorSettings)
126   Записывает в PCGEditorSettings->bAutoFocusViewport значение IsAutoFocusViewportChecked()
```

<a id="sym-313662"></a>

## SPVEditorViewport::BuildViewportToolbar

Plugins/Experimental/ProceduralVegetationEditor/Source/ProceduralVegetationEditor/Private/SPVEditorViewport.cpp, строка 130 · function

```
TSharedPtr<SWidget> SPVEditorViewport::BuildViewportToolbar()
```

AST · строки 130–169

```
132 Вызывает check(AdvancedPreviewScene.IsValid())
134 Объявляет — const FName ToolbarName = "PVE.ViewportToolbar";
136 Если (!UToolMenus::Get()->IsMenuRegistered(ToolbarName))
138   Объявляет — UToolMenu* Menu = UToolMenus::Get()->RegisterMenu(ToolbarName, /*Parent=*/NAME_None, EMultiBoxType::SlimHorizontalToolBar);
139   Записывает в Menu->StyleName значение "ViewportToolbar"
140   Объявляет — FToolMenuSection& LeftSection = Menu->AddSection("Left");
141   Вызывает LeftSection.AddEntry(UE::UnrealEd::CreateSnappingSubmenu())
143   Объявляет — FToolMenuSection& RightSection = Menu->AddSection("Right");
144   Записывает в RightSection.Alignment значение EToolMenuSectionAlign::Last
145   Вызывает RightSection.AddEntry(UE::UnrealEd::CreateCameraSubmenu(UE::UnrealEd::FViewportCameraMenuOptions().ShowAll()))
146   Вызывает RightSection.AddEntry(UE::UnrealEd::CreateViewModesSubmenu())
147   Вызывает RightSection.AddEntry(UE::UnrealEd::CreateDefaultShowSubmenu())
148   Вызывает RightSection.AddEntry(UE::UnrealEd::CreateAssetViewerProfileSubmenu())
149   Вызывает UE::AdvancedPreviewScene::Menus::ExtendAdvancedPreviewSceneSettings( "PVE.ViewportToolbar.AssetViewerProfile", UE::AdvancedPreviewScene::Menus::FSettingsOptions() )
154   Вызывает RightSection.AddEntry(CreateVisualizationModeToolbarMenu())
155   Вызывает RightSection.AddEntry(CreateSettingsToolbarMenu())
158 Объявляет — FToolMenuContext Context;
160 Вызывает Context.AppendCommandList(AdvancedPreviewScene->GetCommandList())
161 Вызывает Context.AppendCommandList(GetCommandList())
162 Вызывает Context.AddExtender(GetExtenders())
163 Вызывает Context.AddObject(UE::UnrealEd::CreateViewportToolbarDefaultContext(GetViewportWidget()))
164 Вызывает Context.AddObject(CreateMannequinWidgetContext())
165 Вызывает Context.AddObject(CreateFoliageComponentsContext())
168 Возвращает UToolMenus::Get()->GenerateWidget(ToolbarName, Context)
```

<a id="sym-313663"></a>

## SPVEditorViewport::BindCommands

Plugins/Experimental/ProceduralVegetationEditor/Source/ProceduralVegetationEditor/Private/SPVEditorViewport.cpp, строка 171 · function

```
void SPVEditorViewport::BindCommands()
```

AST · строки 171–200

```
173 Вызывает SPCGEditorViewport::BindCommands()
175 Объявляет — FPVEditorCommands& Commands = FPVEditorCommands::Get();
177 Вызывает CommandList->MapAction( Commands.ShowMannequin, FExecuteAction::CreateSP(this, &SPVEditorViewport::ToggleShowMannequin), FCanExecuteAction(), FIsActionChecked::CreateSP(this, &SPVEditorViewport::IsShowMannequinChecked))
183 Вызывает CommandList->MapAction( Commands.ShowScaleVisualization, FExecuteAction::CreateSP(this, &SPVEditorViewport::ToggleShowScaleVis), FCanExecuteAction(), FIsActionChecked::CreateSP(this, &SPVEditorViewport::IsShowScaleVisChecked))
189 Вызывает CommandList->MapAction( Commands.ShowStats, FExecuteAction::CreateSP(this, &SPVEditorViewport::ToggleShowStats), FCanExecuteAction(), FIsActionChecked::CreateSP(this, &SPVEditorViewport::IsShowStatsChecked))
195 Вызывает CommandList->MapAction( Commands.AutoFocusViewport, FExecuteAction::CreateSP(this, &SPVEditorViewport::ToggleAutofocusViewport), FCanExecuteAction(), FIsActionChecked::CreateSP(this, &SPVEditorViewport::IsAutoFocusViewportChecked))
```

<a id="sym-313664"></a>

## SPVEditorViewport::MakeEditorViewportClient

Plugins/Experimental/ProceduralVegetationEditor/Source/ProceduralVegetationEditor/Private/SPVEditorViewport.cpp, строка 202 · function

```
TSharedRef<FEditorViewportClient> SPVEditorViewport::MakeEditorViewportClient()
```

AST · строки 202–217

```
204 Записывает в Client значение SPCGEditorViewport::MakeEditorViewportClient()
205 Записывает в Client->ExposureSettings.bFixed значение true
206 Записывает в Client->ExposureSettings.FixedEV100 значение -0.2f
208 Вызывает AdvancedPreviewScene->SetFloorVisibility(true)
209 Вызывает AdvancedPreviewScene->SetFloorOffset(1.0f)
211 Если (AdvancedPreviewScene->IsEnvironmentEnabled())
213   Вызывает AdvancedPreviewScene->HandleToggleEnvironment()
216 Возвращает Client.ToSharedRef()
```

<a id="sym-313665"></a>

## SPVEditorViewport::PopulateViewportOverlays

Plugins/Experimental/ProceduralVegetationEditor/Source/ProceduralVegetationEditor/Private/SPVEditorViewport.cpp, строка 219 · function

```
void SPVEditorViewport::PopulateViewportOverlays(TSharedRef<SOverlay> Overlay)
```

AST · строки 219–375

```
221 Вызывает SPCGEditorViewport::PopulateViewportOverlays(Overlay)
223 Операция — Overlay ->AddSlot() .VAlign(VAlign_Top) .HAlign(HAlign_Fill) [ SNew(SBorder) .BorderImage(PreviewNodeBackgroundBrush.Get()) .IsEnabled_Lambda([this] { return bIsPreviewingLockedNode; }) .Visibility_Lambda([this] { return bIsPreviewingLockedNode ? EVisibility::Visible : EVisibility::Collapsed; }) [ SAssignNew(OverlayText, SRichTextBlock) .Justification(ETextJustify::Center) ] ]
246 Операция — Overlay ->AddSlot() .VAlign(VAlign_Top) .HAlign(HAlign_Left) .Padding(6.0f, 25.f) [ SNew(SBorder) .BorderImage(FAppStyle::Get().GetBrush("FloatingBorder")) .Visibility_Lambda([this] { return StatsOverlayText && !StatsOverlayText->GetText().IsEmpty() && GetDefault<UPVEditorSettings>()->bShowStats ? EVisibility::Visible : EVisibility::Collapsed; }) .Padding(4.f) [ SAssignNew(StatsOverlayText, SRichTextBlock) ] ]
266 Операция — Overlay ->AddSlot() .VAlign(VAlign_Top) .HAlign(HAlign_Right) .Padding(6.0f, 25.f) [ SNew(SBorder) .BorderImage(FAppStyle::Get().GetBrush("FloatingBorder")) .Visibility_Lambda([this] { return !LegendData.IsEmpty() ? EVisibility::Visible : EVisibility::Collapsed; }) .Padding(4.f) [ SNew(SVerticalBox) + SVerticalBox::Slot() .AutoHeight() .Padding(0, 0, 0, 4) [ SNew(SRichTextBlock) .Text(FText::FromString(TEXT("<TextBlock.ShadowedText>Legend</>"))) .Justification(ETextJustify::Center) .TextStyle(&FCoreStyle::Get().GetWidgetStyle<FTextBlockStyle>("BoldFont")) ] + SVerticalBox::Slot() .FillHeight(1.f) [ SAssignNew(LegendListView, SListView<TSharedPtr<FText>>) .ListItemsSource(&LegendData) .ListViewStyle(&GetTransparentViewStyle()) .OnGenerateRow_Lambda( [](const TSharedPtr<FText>& Item, const TSharedRef<STableViewBase>& OwningTable) -> TSharedRef<ITableRow> { return SNew(STableRow<TSharedPtr<FText>>, OwningTable) .Style(&GetTransparentRowStyle()) .ShowSelection(false) .Padding(FMargin(0)) [ SNew(SRichTextBlock) .Text(*Item) .Decorators({FColorBlockDecorator::CreateDecorator()}) ]; } ) ] ] ]
316 Операция — Overlay ->AddSlot() .VAlign(VAlign_Bottom) .HAlign(HAlign_Right) .Padding(6.0f, 25.f) [ SNew(SBorder) .BorderImage(FAppStyle::Get().GetBrush("FloatingBorder")) .Visibility_Lambda([this] { return SkeletonVisualizerComponent && SkeletonVisualizerComponent->GetVisualizationMode() != ESkeletonVisualizationModes::None ? EVisibility::Visible : EVisibility::Collapsed; }) .Padding(6.0f, 4.0f) [ SNew(SVerticalBox) + SVerticalBox::Slot() .HAlign(HAlign_Center) [ SNew(STextBlock) .Justification(ETextJustify::Center) .Text_Lambda([this]() { if (SkeletonVisualizerComponent) { return StaticEnum<ESkeletonVisualizationModes>()->GetDisplayNameTextByIndex( static_cast<int32>(SkeletonVisualizerComponent->GetVisualizationMode()) ); } return FText::GetEmpty(); }) ] + SVerticalBox::Slot() [ SNew(SPVGradientBox) .BoxSize(160.0f) ] + SVerticalBox::Slot() [ SNew(SHorizontalBox) + SHorizontalBox::Slot() .HAlign(HAlign_Left) [ SNew(STextBlock) .Justification(ETextJustify::Left) .Text(FText::FromString(TEXT("Min"))) ] + SHorizontalBox::Slot() .HAlign(HAlign_Right) [ SNew(STextBlock) .Justification(ETextJustify::Right) .Text(FText::FromString(TEXT("Max"))) ] ] ] ]
```

<a id="sym-313666"></a>

## SPVEditorViewport::PopulateViewportOverlays::__anone637e8680302

Plugins/Experimental/ProceduralVegetationEditor/Source/ProceduralVegetationEditor/Private/SPVEditorViewport.cpp, строка 231 · function

```
SPVEditorViewport::PopulateViewportOverlays::__anone637e8680302
```

Лямбда AST · строки 231–233

```
230 Захват лямбды — [this]
232 Возвращает bIsPreviewingLockedNode
```

<a id="sym-313667"></a>

## SPVEditorViewport::PopulateViewportOverlays::__anone637e8680402

Plugins/Experimental/ProceduralVegetationEditor/Source/ProceduralVegetationEditor/Private/SPVEditorViewport.cpp, строка 235 · function

```
SPVEditorViewport::PopulateViewportOverlays::__anone637e8680402
```

Лямбда AST · строки 235–239

```
234 Захват лямбды — [this]
236 Возвращает bIsPreviewingLockedNode ? EVisibility::Visible : EVisibility::Collapsed
```

<a id="sym-313668"></a>

## SPVEditorViewport::PopulateViewportOverlays::__anone637e8680502

Plugins/Experimental/ProceduralVegetationEditor/Source/ProceduralVegetationEditor/Private/SPVEditorViewport.cpp, строка 255 · function

```
SPVEditorViewport::PopulateViewportOverlays::__anone637e8680502
```

Лямбда AST · строки 255–259

```
254 Захват лямбды — [this]
256 Возвращает StatsOverlayText && !StatsOverlayText->GetText().IsEmpty() && GetDefault<UPVEditorSettings>()->bShowStats ? EVisibility::Visible : EVisibility::Collapsed
```

<a id="sym-313669"></a>

## SPVEditorViewport::PopulateViewportOverlays::__anone637e8680602

Plugins/Experimental/ProceduralVegetationEditor/Source/ProceduralVegetationEditor/Private/SPVEditorViewport.cpp, строка 275 · function

```
SPVEditorViewport::PopulateViewportOverlays::__anone637e8680602
```

Лямбда AST · строки 275–279

```
274 Захват лямбды — [this]
276 Возвращает !LegendData.IsEmpty() ? EVisibility::Visible : EVisibility::Collapsed
```

<a id="sym-313670"></a>

## SPVEditorViewport::PopulateViewportOverlays::__anone637e8680702

Plugins/Experimental/ProceduralVegetationEditor/Source/ProceduralVegetationEditor/Private/SPVEditorViewport.cpp, строка 300 · function

```
TSharedRef<ITableRow> SPVEditorViewport::PopulateViewportOverlays::__anone637e8680702(const TSharedPtr<FText>& Item, const TSharedRef<STableViewBase>& OwningTable)
```

Лямбда AST · строки 300–310

```
299 Захват лямбды — []
301 Возвращает SNew(STableRow<TSharedPtr<FText>>, OwningTable) .Style(&GetTransparentRowStyle()) .ShowSelection(false) .Padding(FMargin(0)) [ SNew(SRichTextBlock) .Text(*Item) .Decorators({FColorBlockDecorator::CreateDecorator()}) ]
```

<a id="sym-313671"></a>

## SPVEditorViewport::PopulateViewportOverlays::__anone637e8680802

Plugins/Experimental/ProceduralVegetationEditor/Source/ProceduralVegetationEditor/Private/SPVEditorViewport.cpp, строка 325 · function

```
SPVEditorViewport::PopulateViewportOverlays::__anone637e8680802
```

Лямбда AST · строки 325–329

```
324 Захват лямбды — [this]
326 Возвращает SkeletonVisualizerComponent && SkeletonVisualizerComponent->GetVisualizationMode() != ESkeletonVisualizationModes::None ? EVisibility::Visible : EVisibility::Collapsed
```

<a id="sym-313672"></a>

## SPVEditorViewport::PopulateViewportOverlays::__anone637e8680902

Plugins/Experimental/ProceduralVegetationEditor/Source/ProceduralVegetationEditor/Private/SPVEditorViewport.cpp, строка 339 · function

```
SPVEditorViewport::PopulateViewportOverlays::__anone637e8680902()
```

Лямбда AST · строки 339–347

```
338 Захват лямбды — [this]
340 Если (SkeletonVisualizerComponent)
342   Возвращает StaticEnum<ESkeletonVisualizationModes>()->GetDisplayNameTextByIndex( static_cast<int32>(SkeletonVisualizerComponent->GetVisualizationMode()) )
346 Возвращает FText::GetEmpty()
```

<a id="sym-313673"></a>

## SPVEditorViewport::InitVisualizationScene

Plugins/Experimental/ProceduralVegetationEditor/Source/ProceduralVegetationEditor/Private/SPVEditorViewport.cpp, строка 377 · function

```
void SPVEditorViewport::InitVisualizationScene()
```

AST · строки 377–401

```
379 Объявляет — const FString MannequinPath = TEXT("/ProceduralVegetationEditor/Mannequin/Viewport_Mannequin_T_Pose.Viewport_Mannequin_T_Pose");
380 Если (UStaticMesh* MannequinMesh = LoadObject<UStaticMesh>(nullptr, MannequinPath))
382   Записывает в MannequinComponent значение NewObject<UStaticMeshComponent>(GetTransientPackage(), NAME_None, RF_Transient)
383   Вызывает MannequinComponent->SetStaticMesh(MannequinMesh)
384   Объявляет — const FBoxSphereBounds MannequinBounds = MannequinComponent->CalcLocalBounds();
386   Вызывает ManagedResources.Add(MannequinComponent)
387   Вызывает AdvancedPreviewScene->AddComponent(MannequinComponent, FTransform::Identity)
388   Вызывает SetMannequinOffset((-FocusBounds.BoxExtent.X - MannequinBounds.BoxExtent.X) * 1.5f, true)
391 Записывает в ScaleVisualizationComponent значение NewObject<UPVScaleVisualizationComponent>(GetTransientPackage(), NAME_None, RF_Transient)
392 Вызывает ScaleVisualizationComponent->SetScaleBounds(FocusBounds)
394 Вызывает ManagedResources.Add(ScaleVisualizationComponent)
395 Вызывает AdvancedPreviewScene->AddComponent(ScaleVisualizationComponent, FTransform::Identity)
396 Перебор — for (const TObjectPtr<UTextRenderComponent>& TextRenderComponent : ScaleVisualizationComponent->GetTextRenderComponents())
398   Вызывает ManagedResources.Add(TextRenderComponent)
399   Вызывает AdvancedPreviewScene->AddComponent(TextRenderComponent, FTransform::Identity)
```

<a id="sym-313674"></a>

## SPVEditorViewport::ResetVisualizationScene

Plugins/Experimental/ProceduralVegetationEditor/Source/ProceduralVegetationEditor/Private/SPVEditorViewport.cpp, строка 403 · function

```
void SPVEditorViewport::ResetVisualizationScene()
```

AST · строки 403–421

```
405 Если (MannequinComponent)
407   Вызывает MannequinComponent->MarkAsGarbage()
408   Записывает в MannequinComponent значение nullptr
411 Если (ScaleVisualizationComponent)
413   Вызывает ScaleVisualizationComponent->MarkAsGarbage()
414   Записывает в ScaleVisualizationComponent значение nullptr
417 Если (SkeletonVisualizerComponent)
419   Записывает в SkeletonVisualizerComponent значение nullptr
```

<a id="sym-313675"></a>

## SPVEditorViewport::CreateMannequinOffsetWidget

Plugins/Experimental/ProceduralVegetationEditor/Source/ProceduralVegetationEditor/Private/SPVEditorViewport.cpp, строка 423 · function

```
TSharedRef<SWidget> SPVEditorViewport::CreateMannequinOffsetWidget() const
```

AST · строки 423–442

```
425 Возвращает SNew(SNumericEntryBox<float>) .AllowSpin(true) .AllowWheel(true) .Delta(5.0f) .MinValue(-2000.0f) .MaxValue(2000.0f) .MinSliderValue(-2000.0f) .MaxSliderValue(2000.0f) .Value_Lambda([this] { return GetMannequinOffset(); }) .OnValueChanged_Lambda([this](const float NewValue) { SetMannequinOffset(NewValue, false); }) .OnValueCommitted_Lambda([this](const float NewValue, ETextCommit::Type) { SetMannequinOffset(NewValue, true); })
```

<a id="sym-313676"></a>

## SPVEditorViewport::CreateMannequinOffsetWidget::__anone637e8680a02

Plugins/Experimental/ProceduralVegetationEditor/Source/ProceduralVegetationEditor/Private/SPVEditorViewport.cpp, строка 433 · function

```
SPVEditorViewport::CreateMannequinOffsetWidget::__anone637e8680a02
```

Лямбда AST · строки 433–433

```
433 Захват лямбды — [this]
433 Возвращает GetMannequinOffset()
```

<a id="sym-313677"></a>

## SPVEditorViewport::CreateMannequinOffsetWidget::__anone637e8680b02

Plugins/Experimental/ProceduralVegetationEditor/Source/ProceduralVegetationEditor/Private/SPVEditorViewport.cpp, строка 435 · function

```
SPVEditorViewport::CreateMannequinOffsetWidget::__anone637e8680b02(const float NewValue)
```

Лямбда AST · строки 435–437

```
434 Захват лямбды — [this]
436 Вызывает SetMannequinOffset(NewValue, false)
```

<a id="sym-313678"></a>

## SPVEditorViewport::CreateMannequinOffsetWidget::__anone637e8680c02

Plugins/Experimental/ProceduralVegetationEditor/Source/ProceduralVegetationEditor/Private/SPVEditorViewport.cpp, строка 439 · function

```
SPVEditorViewport::CreateMannequinOffsetWidget::__anone637e8680c02(const float NewValue, ETextCommit::Type)
```

Лямбда AST · строки 439–441

```
438 Захват лямбды — [this]
440 Вызывает SetMannequinOffset(NewValue, true)
```

<a id="sym-313679"></a>

## SPVEditorViewport::ToggleShowMannequin

Plugins/Experimental/ProceduralVegetationEditor/Source/ProceduralVegetationEditor/Private/SPVEditorViewport.cpp, строка 444 · function

```
void SPVEditorViewport::ToggleShowMannequin()
```

AST · строки 444–451

```
446 Объявляет — UPVEditorSettings* EditorSettings = GetMutableDefault<UPVEditorSettings>();
447 Записывает в EditorSettings->bShowMannequin значение !EditorSettings->bShowMannequin
448 Вызывает EditorSettings->SaveConfig()
450 Вызывает SetMannequinState(EditorSettings->bShowMannequin)
```

<a id="sym-313680"></a>

## SPVEditorViewport::IsShowMannequinChecked

Plugins/Experimental/ProceduralVegetationEditor/Source/ProceduralVegetationEditor/Private/SPVEditorViewport.cpp, строка 453 · function

```
bool SPVEditorViewport::IsShowMannequinChecked() const
```

AST · строки 453–456

```
455 Возвращает GetDefault<UPVEditorSettings>()->bShowMannequin
```

<a id="sym-313681"></a>

## SPVEditorViewport::SetMannequinState

Plugins/Experimental/ProceduralVegetationEditor/Source/ProceduralVegetationEditor/Private/SPVEditorViewport.cpp, строка 458 · function

```
void SPVEditorViewport::SetMannequinState(bool InEnable)
```

AST · строки 458–465

```
460 Если (MannequinComponent)
462   Вызывает MannequinComponent->SetVisibility(InEnable, true)
463   Вызывает Client->Invalidate()
```

<a id="sym-313682"></a>

## SPVEditorViewport::ToggleShowScaleVis

Plugins/Experimental/ProceduralVegetationEditor/Source/ProceduralVegetationEditor/Private/SPVEditorViewport.cpp, строка 467 · function

```
void SPVEditorViewport::ToggleShowScaleVis()
```

AST · строки 467–474

```
469 Объявляет — UPVEditorSettings* EditorSettings = GetMutableDefault<UPVEditorSettings>();
470 Записывает в EditorSettings->bShowScaleVisualization значение !EditorSettings->bShowScaleVisualization
471 Вызывает EditorSettings->SaveConfig()
473 Вызывает SetScaleVisState(EditorSettings->bShowScaleVisualization)
```

<a id="sym-313683"></a>

## SPVEditorViewport::IsShowScaleVisChecked

Plugins/Experimental/ProceduralVegetationEditor/Source/ProceduralVegetationEditor/Private/SPVEditorViewport.cpp, строка 476 · function

```
bool SPVEditorViewport::IsShowScaleVisChecked() const
```

AST · строки 476–479

```
478 Возвращает GetMutableDefault<UPVEditorSettings>()->bShowScaleVisualization
```

<a id="sym-313684"></a>

## SPVEditorViewport::SetScaleVisState

Plugins/Experimental/ProceduralVegetationEditor/Source/ProceduralVegetationEditor/Private/SPVEditorViewport.cpp, строка 481 · function

```
void SPVEditorViewport::SetScaleVisState(bool InEnable)
```

AST · строки 481–488

```
483 Если (ScaleVisualizationComponent)
485   Вызывает ScaleVisualizationComponent->SetVisibility(InEnable, true)
486   Вызывает Client->Invalidate()
```

<a id="sym-313685"></a>

## SPVEditorViewport::ToggleShowStats

Plugins/Experimental/ProceduralVegetationEditor/Source/ProceduralVegetationEditor/Private/SPVEditorViewport.cpp, строка 490 · function

```
void SPVEditorViewport::ToggleShowStats()
```

AST · строки 490–495

```
492 Объявляет — UPVEditorSettings* EditorSettings = GetMutableDefault<UPVEditorSettings>();
493 Записывает в EditorSettings->bShowStats значение !EditorSettings->bShowStats
494 Вызывает EditorSettings->SaveConfig()
```

<a id="sym-313686"></a>

## SPVEditorViewport::IsShowStatsChecked

Plugins/Experimental/ProceduralVegetationEditor/Source/ProceduralVegetationEditor/Private/SPVEditorViewport.cpp, строка 497 · function

```
bool SPVEditorViewport::IsShowStatsChecked() const
```

AST · строки 497–500

```
499 Возвращает GetDefault<UPVEditorSettings>()->bShowStats
```

<a id="sym-313687"></a>

## SPVEditorViewport::ToggleAutofocusViewport

Plugins/Experimental/ProceduralVegetationEditor/Source/ProceduralVegetationEditor/Private/SPVEditorViewport.cpp, строка 502 · function

```
void SPVEditorViewport::ToggleAutofocusViewport()
```

AST · строки 502–510

```
504 Объявляет — UPVEditorSettings* EditorSettings = GetMutableDefault<UPVEditorSettings>();
505 Записывает в EditorSettings->bAutoFocusViewport значение !EditorSettings->bAutoFocusViewport
506 Вызывает EditorSettings->SaveConfig()
508 Объявляет — UPCGEditorSettings* PCGEditorSettings = GetMutableDefault<UPCGEditorSettings>();
509 Записывает в PCGEditorSettings->bAutoFocusViewport значение IsAutoFocusViewportChecked()
```

<a id="sym-313688"></a>

## SPVEditorViewport::IsAutoFocusViewportChecked

Plugins/Experimental/ProceduralVegetationEditor/Source/ProceduralVegetationEditor/Private/SPVEditorViewport.cpp, строка 512 · function

```
bool SPVEditorViewport::IsAutoFocusViewportChecked() const
```

AST · строки 512–515

```
514 Возвращает GetDefault<UPVEditorSettings>()->bAutoFocusViewport
```

<a id="sym-313689"></a>

## SPVEditorViewport::GetMannequinOffset

Plugins/Experimental/ProceduralVegetationEditor/Source/ProceduralVegetationEditor/Private/SPVEditorViewport.cpp, строка 517 · function

```
float SPVEditorViewport::GetMannequinOffset() const
```

AST · строки 517–520

```
519 Возвращает GetDefault<UPVEditorSettings>()->MannequinOffset
```

<a id="sym-313690"></a>

## SPVEditorViewport::SetMannequinOffset

Plugins/Experimental/ProceduralVegetationEditor/Source/ProceduralVegetationEditor/Private/SPVEditorViewport.cpp, строка 522 · function

```
void SPVEditorViewport::SetMannequinOffset(const float NewValue,const bool bSaveConfig) const
```

AST · строки 522–536

```
524 Объявляет — UPVEditorSettings* const EditorSettings = GetMutableDefault<UPVEditorSettings>();
525 Записывает в EditorSettings->MannequinOffset значение NewValue
526 Если (bSaveConfig)
528   Вызывает EditorSettings->SaveConfig()
531 Если (MannequinComponent)
533   Вызывает MannequinComponent->SetRelativeLocation(FVector(EditorSettings->MannequinOffset, 0.0, 0.0))
534   Вызывает Client->Invalidate()
```

<a id="sym-313691"></a>

## SPVEditorViewport::CreateMannequinWidgetContext

Plugins/Experimental/ProceduralVegetationEditor/Source/ProceduralVegetationEditor/Private/SPVEditorViewport.cpp, строка 538 · function

```
UPVMannequinWidgetContext * SPVEditorViewport::CreateMannequinWidgetContext()
```

Возвращает результат MannequinWidgetContext.Get без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 538–541

```
540 Возвращает MannequinWidgetContext.Get()
```

<a id="sym-313692"></a>

## SPVEditorViewport::CreateFoliageComponentsContext

Plugins/Experimental/ProceduralVegetationEditor/Source/ProceduralVegetationEditor/Private/SPVEditorViewport.cpp, строка 543 · function

```
UPVFoliageComponentsContext * SPVEditorViewport::CreateFoliageComponentsContext()
```

Возвращает результат FoliageComponentsContext.Get без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 543–546

```
545 Возвращает FoliageComponentsContext.Get()
```

<a id="sym-313693"></a>

## SPVEditorViewport::OnSetupScene

Plugins/Experimental/ProceduralVegetationEditor/Source/ProceduralVegetationEditor/Private/SPVEditorViewport.cpp, строка 548 · function

```
void SPVEditorViewport::OnSetupScene()
```

AST · строки 548–563

```
550 Вызывает SPCGEditorViewport::OnSetupScene()
552 Вызывает InitVisualizationScene()
554 Вызывает SetMannequinState(IsShowMannequinChecked())
555 Вызывает SetScaleVisState(IsShowScaleVisChecked())
557 Если (bFocusOnNextUpdate)
559   Вызывает OnFocusViewportToSelection()
561   Записывает в bFocusOnNextUpdate значение false
```

<a id="sym-313694"></a>

## SPVEditorViewport::OnResetScene

Plugins/Experimental/ProceduralVegetationEditor/Source/ProceduralVegetationEditor/Private/SPVEditorViewport.cpp, строка 565 · function

```
void SPVEditorViewport::OnResetScene()
```

AST · строки 565–578

```
567 Вызывает SPCGEditorViewport::OnResetScene()
569 Вызывает ResetVisualizationScene()
571 Вызывает FoliageComponents->Empty()
572 Вызывает LegendData.Empty()
574 Если (LegendListView)
576   Вызывает LegendListView->RequestListRefresh()
```

<a id="sym-313695"></a>

## SPVEditorViewport::CreateSettingsToolbarMenu

Plugins/Experimental/ProceduralVegetationEditor/Source/ProceduralVegetationEditor/Private/SPVEditorViewport.cpp, строка 580 · function

```
FToolMenuEntry SPVEditorViewport::CreateSettingsToolbarMenu()
```

AST · строки 580–679

```
582 Возвращает FToolMenuEntry::InitDynamicEntry(TEXT("PVE Settings"), FNewToolMenuSectionDelegate::CreateLambda([](FToolMenuSection& Section) { Section.AddSubMenu( /*Name=*/TEXT("PVESettingsSubmenu"), FText::GetEmpty(), FText::GetEmpty(), FNewToolMenuDelegate::CreateLambda([](UToolMenu* Submenu) { const UPVMannequinWidgetContext* MannequinContext = Submenu->FindContext<UPVMannequinWidgetContext>(); const UPVFoliageComponentsContext* FoliageContext = Submenu->FindContext<UPVFoliageComponentsContext>(); // Add preference toggles to this section. FToolMenuSection& OverlaySection = Submenu->FindOrAddSection(TEXT("PVE_OverlaySettings"), LOCTEXT("PVE_OverlaySettingsSectionLabel", "Overlay Settings")); OverlaySection.AddMenuEntry(FPVEditorCommands::Get().ShowStats); if (MannequinContext && MannequinContext->MannequinOffsetWidget.IsValid()) { FToolMenuSection& MannequinSection = Submenu->FindOrAddSection(TEXT("PVE_MannequinSettings"), LOCTEXT("PVE_MannequinSettingsSectionLabel", "Mannequin Settings")); MannequinSection.AddMenuEntry(FPVEditorCommands::Get().ShowMannequin); MannequinSection.AddEntry( FToolMenuEntry::InitWidget( "PVE_MannequinOffset", MannequinContext->MannequinOffsetWidget.ToSharedRef(), LOCTEXT("PVE_MannequinOffsetLabel", "Mannequin Offset"), false, true, false, LOCTEXT("PVE_MannequinOffsetTooltip", "Manually Offset the Mannequin") ) ); } FToolMenuSection& ScaleVisSection = Submenu->FindOrAddSection(TEXT("PVE_ScaleVisSettings"), LOCTEXT("PVE_ScaleVisSettingsSectionLabel", "Scale Vis. Settings")); ScaleVisSection.AddMenuEntry(FPVEditorCommands::Get().ShowScaleVisualization); if (FoliageContext && FoliageContext->FoliageComponents && FoliageContext->FoliageComponents->Num()) { FToolMenuSection& FoliageSection = Submenu->FindOrAddSection(TEXT("PVE_FoliageSettings"), LOCTEXT("PVE_FoliageSettingsSectionLabel", "Foliage Settings")); FoliageSection.AddSubMenu( "PVE_ToggleFoliage", LOCTEXT("PVE_ToggleFoliageSettingsLabel", "Toggle Foliage"), LOCTEXT("PVE_ToggleFoliageSettingsTooltip", "Toggle Individual Foliage"), FNewToolMenuChoice( FNewToolMenuDelegate::CreateLambda([](UToolMenu* FoliageSubMenu) { const UPVFoliageComponentsContext* Context = FoliageSubMenu->FindContext<UPVFoliageComponentsContext>(); if (Context->FoliageComponents) { for (TObjectPtr<UMeshComponent> InstancedStaticMeshComponent : *Context->FoliageComponents) { const FString ObjectName = InstancedStaticMeshComponent->GetName(); FoliageSubMenu->AddMenuEntry( "Toggle Foliage", FToolMenuEntry::InitMenuEntry( *ObjectName, FText::FromString(ObjectName), FText::Format(FText::FromString("Toggle visibility of: {0}"), FText::FromString(ObjectName)), FSlateIcon(), FUIAction( FExecuteAction::CreateLambda([=]() { InstancedStaticMeshComponent->ToggleVisibility(true); Context->FoliageVisibility->FindOrAdd(ObjectName, true) = InstancedStaticMeshComponent->GetVisibleFlag(); } ), FCanExecuteAction(), FIsActionChecked::CreateLambda([InstancedStaticMeshComponent] { return InstancedStaticMeshComponent->IsVisible(); }) ), EUserInterfaceActionType::ToggleButton ) ); } } } ) ), false, FSlateIconFinder::FindIcon("ClassIcon.FoliageType_Actor") ); } FToolMenuSection& AutoFocusViewportSection = Submenu->FindOrAddSection(TEXT("PVE_InteractionSettings"), LOCTEXT("PVE_InteractionSettingsSectionLabel", "Interaction Settings")); AutoFocusViewportSection.AddMenuEntry(FPVEditorCommands::Get().AutoFocusViewport); }), /*bInOpenSubMenuOnClick=*/false, FSlateIcon(FAppStyle::GetAppStyleSetName(), "LevelEditor.GameSettings")); }))
```

<a id="sym-313696"></a>

## SPVEditorViewport::CreateSettingsToolbarMenu::__anone637e8680d02

Plugins/Experimental/ProceduralVegetationEditor/Source/ProceduralVegetationEditor/Private/SPVEditorViewport.cpp, строка 583 · function

```
SPVEditorViewport::CreateSettingsToolbarMenu::__anone637e8680d02(FToolMenuSection& Section)
```

Лямбда AST · строки 583–678

```
582 Захват лямбды — []
584 Вызывает Section.AddSubMenu( /*Name=*/TEXT("PVESettingsSubmenu"), FText::GetEmpty(), FText::GetEmpty(), FNewToolMenuDelegate::CreateLambda([](UToolMenu* Submenu) { const UPVMannequinWidgetContext* MannequinContext = Submenu->FindContext<UPVMannequinWidgetContext>(); const UPVFoliageComponentsContext* FoliageContext = Submenu->FindContext<UPVFoliageComponentsContext>(); // Add preference toggles to this section. FToolMenuSection& OverlaySection = Submenu->FindOrAddSection(TEXT("PVE_OverlaySettings"), LOCTEXT("PVE_OverlaySettingsSectionLabel", "Overlay Settings")); OverlaySection.AddMenuEntry(FPVEditorCommands::Get().ShowStats); if (MannequinContext && MannequinContext->MannequinOffsetWidget.IsValid()) { FToolMenuSection& MannequinSection = Submenu->FindOrAddSection(TEXT("PVE_MannequinSettings"), LOCTEXT("PVE_MannequinSettingsSectionLabel", "Mannequin Settings")); MannequinSection.AddMenuEntry(FPVEditorCommands::Get().ShowMannequin); MannequinSection.AddEntry( FToolMenuEntry::InitWidget( "PVE_MannequinOffset", MannequinContext->MannequinOffsetWidget.ToSharedRef(), LOCTEXT("PVE_MannequinOffsetLabel", "Mannequin Offset"), false, true, false, LOCTEXT("PVE_MannequinOffsetTooltip", "Manually Offset the Mannequin") ) ); } FToolMenuSection& ScaleVisSection = Submenu->FindOrAddSection(TEXT("PVE_ScaleVisSettings"), LOCTEXT("PVE_ScaleVisSettingsSectionLabel", "Scale Vis. Settings")); ScaleVisSection.AddMenuEntry(FPVEditorCommands::Get().ShowScaleVisualization); if (FoliageContext && FoliageContext->FoliageComponents && FoliageContext->FoliageComponents->Num()) { FToolMenuSection& FoliageSection = Submenu->FindOrAddSection(TEXT("PVE_FoliageSettings"), LOCTEXT("PVE_FoliageSettingsSectionLabel", "Foliage Settings")); FoliageSection.AddSubMenu( "PVE_ToggleFoliage", LOCTEXT("PVE_ToggleFoliageSettingsLabel", "Toggle Foliage"), LOCTEXT("PVE_ToggleFoliageSettingsTooltip", "Toggle Individual Foliage"), FNewToolMenuChoice( FNewToolMenuDelegate::CreateLambda([](UToolMenu* FoliageSubMenu) { const UPVFoliageComponentsContext* Context = FoliageSubMenu->FindContext<UPVFoliageComponentsContext>(); if (Context->FoliageComponents) { for (TObjectPtr<UMeshComponent> InstancedStaticMeshComponent : *Context->FoliageComponents) { const FString ObjectName = InstancedStaticMeshComponent->GetName(); FoliageSubMenu->AddMenuEntry( "Toggle Foliage", FToolMenuEntry::InitMenuEntry( *ObjectName, FText::FromString(ObjectName), FText::Format(FText::FromString("Toggle visibility of: {0}"), FText::FromString(ObjectName)), FSlateIcon(), FUIAction( FExecuteAction::CreateLambda([=]() { InstancedStaticMeshComponent->ToggleVisibility(true); Context->FoliageVisibility->FindOrAdd(ObjectName, true) = InstancedStaticMeshComponent->GetVisibleFlag(); } ), FCanExecuteAction(), FIsActionChecked::CreateLambda([InstancedStaticMeshComponent] { return InstancedStaticMeshComponent->IsVisible(); }) ), EUserInterfaceActionType::ToggleButton ) ); } } } ) ), false, FSlateIconFinder::FindIcon("ClassIcon.FoliageType_Actor") ); } FToolMenuSection& AutoFocusViewportSection = Submenu->FindOrAddSection(TEXT("PVE_InteractionSettings"), LOCTEXT("PVE_InteractionSettingsSectionLabel", "Interaction Settings")); AutoFocusViewportSection.AddMenuEntry(FPVEditorCommands::Get().AutoFocusViewport); }), /*bInOpenSubMenuOnClick=*/false, FSlateIcon(FAppStyle::GetAppStyleSetName(), "LevelEditor.GameSettings"))
```

<a id="sym-313697"></a>

## SPVEditorViewport::CreateSettingsToolbarMenu::__anone637e8680d02::__anone637e8680e02

Plugins/Experimental/ProceduralVegetationEditor/Source/ProceduralVegetationEditor/Private/SPVEditorViewport.cpp, строка 589 · function

```
SPVEditorViewport::CreateSettingsToolbarMenu::__anone637e8680d02::__anone637e8680e02(UToolMenu* Submenu)
```

Лямбда AST · строки 589–675

```
588 Захват лямбды — []
590 Объявляет — const UPVMannequinWidgetContext* MannequinContext = Submenu->FindContext<UPVMannequinWidgetContext>();
591 Объявляет — const UPVFoliageComponentsContext* FoliageContext = Submenu->FindContext<UPVFoliageComponentsContext>();
594 Объявляет — FToolMenuSection& OverlaySection = Submenu->FindOrAddSection(TEXT("PVE_OverlaySettings"), LOCTEXT("PVE_OverlaySettingsSectionLabel", "Overlay Settings"));
596 Вызывает OverlaySection.AddMenuEntry(FPVEditorCommands::Get().ShowStats)
598 Если (MannequinContext && MannequinContext->MannequinOffsetWidget.IsValid())
600   Объявляет — FToolMenuSection& MannequinSection = Submenu->FindOrAddSection(TEXT("PVE_MannequinSettings"), LOCTEXT("PVE_MannequinSettingsSectionLabel", "Mannequin Settings"));
602   Вызывает MannequinSection.AddMenuEntry(FPVEditorCommands::Get().ShowMannequin)
603   Вызывает MannequinSection.AddEntry( FToolMenuEntry::InitWidget( "PVE_MannequinOffset", MannequinContext->MannequinOffsetWidget.ToSharedRef(), LOCTEXT("PVE_MannequinOffsetLabel", "Mannequin Offset"), false, true, false, LOCTEXT("PVE_MannequinOffsetTooltip", "Manually Offset the Mannequin") ) )
615 Объявляет — FToolMenuSection& ScaleVisSection = Submenu->FindOrAddSection(TEXT("PVE_ScaleVisSettings"), LOCTEXT("PVE_ScaleVisSettingsSectionLabel", "Scale Vis. Settings"));
617 Вызывает ScaleVisSection.AddMenuEntry(FPVEditorCommands::Get().ShowScaleVisualization)
619 Если (FoliageContext && FoliageContext->FoliageComponents && FoliageContext->FoliageComponents->Num())
621   Объявляет — FToolMenuSection& FoliageSection = Submenu->FindOrAddSection(TEXT("PVE_FoliageSettings"), LOCTEXT("PVE_FoliageSettingsSectionLabel", "Foliage Settings"));
623   Вызывает FoliageSection.AddSubMenu( "PVE_ToggleFoliage", LOCTEXT("PVE_ToggleFoliageSettingsLabel", "Toggle Foliage"), LOCTEXT("PVE_ToggleFoliageSettingsTooltip", "Toggle Individual Foliage"), FNewToolMenuChoice( FNewToolMenuDelegate::CreateLambda([](UToolMenu* FoliageSubMenu) { const UPVFoliageComponentsContext* Context = FoliageSubMenu->FindContext<UPVFoliageComponentsContext>(); if (Context->FoliageComponents) { for (TObjectPtr<UMeshComponent> InstancedStaticMeshComponent : *Context->FoliageComponents) { const FString ObjectName = InstancedStaticMeshComponent->GetName(); FoliageSubMenu->AddMenuEntry( "Toggle Foliage", FToolMenuEntry::InitMenuEntry( *ObjectName, FText::FromString(ObjectName), FText::Format(FText::FromString("Toggle visibility of: {0}"), FText::FromString(ObjectName)), FSlateIcon(), FUIAction( FExecuteAction::CreateLambda([=]() { InstancedStaticMeshComponent->ToggleVisibility(true); Context->FoliageVisibility->FindOrAdd(ObjectName, true) = InstancedStaticMeshComponent->GetVisibleFlag(); } ), FCanExecuteAction(), FIsActionChecked::CreateLambda([InstancedStaticMeshComponent] { return InstancedStaticMeshComponent->IsVisible(); }) ), EUserInterfaceActionType::ToggleButton ) ); } } } ) ), false, FSlateIconFinder::FindIcon("ClassIcon.FoliageType_Actor") )
672 Объявляет — FToolMenuSection& AutoFocusViewportSection = Submenu->FindOrAddSection(TEXT("PVE_InteractionSettings"), LOCTEXT("PVE_InteractionSettingsSectionLabel", "Interaction Settings"));
674 Вызывает AutoFocusViewportSection.AddMenuEntry(FPVEditorCommands::Get().AutoFocusViewport)
```

<a id="sym-313698"></a>

## SPVEditorViewport::CreateSettingsToolbarMenu::__anone637e8680d02::__anone637e8680e02::__anone637e8680f02

Plugins/Experimental/ProceduralVegetationEditor/Source/ProceduralVegetationEditor/Private/SPVEditorViewport.cpp, строка 629 · function

```
SPVEditorViewport::CreateSettingsToolbarMenu::__anone637e8680d02::__anone637e8680e02::__anone637e8680f02(UToolMenu* FoliageSubMenu)
```

Лямбда AST · строки 629–664

```
628 Захват лямбды — []
630 Объявляет — const UPVFoliageComponentsContext* Context = FoliageSubMenu->FindContext<UPVFoliageComponentsContext>();
632 Если (Context->FoliageComponents)
634   Перебор — for (TObjectPtr<UMeshComponent> InstancedStaticMeshComponent : *Context->FoliageComponents)
636     Объявляет — const FString ObjectName = InstancedStaticMeshComponent->GetName();
637     Вызывает FoliageSubMenu->AddMenuEntry( "Toggle Foliage", FToolMenuEntry::InitMenuEntry( *ObjectName, FText::FromString(ObjectName), FText::Format(FText::FromString("Toggle visibility of: {0}"), FText::FromString(ObjectName)), FSlateIcon(), FUIAction( FExecuteAction::CreateLambda([=]() { InstancedStaticMeshComponent->ToggleVisibility(true); Context->FoliageVisibility->FindOrAdd(ObjectName, true) = InstancedStaticMeshComponent->GetVisibleFlag(); } ), FCanExecuteAction(), FIsActionChecked::CreateLambda([InstancedStaticMeshComponent] { return InstancedStaticMeshComponent->IsVisible(); }) ), EUserInterfaceActionType::ToggleButton ) )
```

<a id="sym-313699"></a>

## SPVEditorViewport::CreateSettingsToolbarMenu::__anone637e8680d02::__anone637e8680e02::__anone637e8680f02::__anone637e8681002

Plugins/Experimental/ProceduralVegetationEditor/Source/ProceduralVegetationEditor/Private/SPVEditorViewport.cpp, строка 647 · function

```
SPVEditorViewport::CreateSettingsToolbarMenu::__anone637e8680d02::__anone637e8680e02::__anone637e8680f02::__anone637e8681002()
```

Лямбда AST · строки 647–651

```
646 Захват лямбды — [=]
648 Вызывает InstancedStaticMeshComponent->ToggleVisibility(true)
649 Записывает в Context->FoliageVisibility->FindOrAdd(ObjectName, true) значение InstancedStaticMeshComponent->GetVisibleFlag()
```

<a id="sym-313700"></a>

## SPVEditorViewport::CreateSettingsToolbarMenu::__anone637e8680d02::__anone637e8680e02::__anone637e8680f02::__anone637e8681102

Plugins/Experimental/ProceduralVegetationEditor/Source/ProceduralVegetationEditor/Private/SPVEditorViewport.cpp, строка 655 · function

```
SPVEditorViewport::CreateSettingsToolbarMenu::__anone637e8680d02::__anone637e8680e02::__anone637e8680f02::__anone637e8681102
```

Лямбда AST · строки 655–657

```
654 Захват лямбды — [InstancedStaticMeshComponent]
656 Возвращает InstancedStaticMeshComponent->IsVisible()
```

<a id="sym-313701"></a>

## VisualizationModeToRenderModes

Plugins/Experimental/ProceduralVegetationEditor/Source/ProceduralVegetationEditor/Private/SPVEditorViewport.cpp, строка 681 · function

```
TArray<EPVRenderType> VisualizationModeToRenderModes(EPVVisualizationMode InMode,TArray<EPVRenderType> DefautlSettings=TArray<EPVRenderType>{})
```

AST · строки 681–727

```
683 Выбор ветви — switch (InMode)
685   Ветка EPVVisualizationMode::Default
686     Возвращает DefautlSettings
688   Ветка EPVVisualizationMode::FoliageMesh
689     Возвращает {EPVRenderType::Mesh, EPVRenderType::Foliage}
691   Ветка EPVVisualizationMode::FoliageAttachmentMesh
692     Возвращает {EPVRenderType::Mesh, EPVRenderType::FoliageAttachments}
694   Ветка EPVVisualizationMode::FoliageGrid
695     Возвращает {EPVRenderType::FoliageGrid}
697   Ветка EPVVisualizationMode::Bones
698     Возвращает {EPVRenderType::Bones}
700   Ветка EPVVisualizationMode::Mesh
701     Возвращает {EPVRenderType::Mesh}
703   Ветка EPVVisualizationMode::PointData
704     Возвращает {EPVRenderType::PointData}
706   Ветка EPVVisualizationMode::PointDataLeafProxy
707     Возвращает {EPVRenderType::PointData, EPVRenderType::Leaf}
709   Ветка EPVVisualizationMode::BonesMesh
710     Возвращает {EPVRenderType::Bones, EPVRenderType::Mesh}
712   Ветка EPVVisualizationMode::PointDataMesh
713     Возвращает {EPVRenderType::PointData, EPVRenderType::Mesh}
715   Ветка EPVVisualizationMode::PointDataFoliageAttachment
716     Возвращает {EPVRenderType::PointData, EPVRenderType::FoliageAttachments}
718   Ветка EPVVisualizationMode::GraftsGrid
719     Возвращает {EPVRenderType::GrafterGrid}
721   Ветка EPVVisualizationMode::BoundingBoxOnly
722     Возвращает {EPVRenderType::BoundingBoxOnly}
724   Ветка default
725     Возвращает TArray<EPVRenderType>{}
```

<a id="sym-313702"></a>

## GetViewportFromViewportToolbarContext

Plugins/Experimental/ProceduralVegetationEditor/Source/ProceduralVegetationEditor/Private/SPVEditorViewport.cpp, строка 729 · function

```
TSharedPtr<SPVEditorViewport> GetViewportFromViewportToolbarContext(const UUnrealEdViewportToolbarContext * Context)
```

AST · строки 729–736

```
731 Если (const TSharedPtr<SEditorViewport> Viewport = Context ? Context->Viewport.Pin() : nullptr)
733   Возвращает StaticCastSharedPtr<SPVEditorViewport>(Viewport)
735 Возвращает nullptr
```

<a id="sym-313703"></a>

## SPVEditorViewport::CreateVisualizationModeToolbarMenu

Plugins/Experimental/ProceduralVegetationEditor/Source/ProceduralVegetationEditor/Private/SPVEditorViewport.cpp, строка 738 · function

```
FToolMenuEntry SPVEditorViewport::CreateVisualizationModeToolbarMenu()
```

AST · строки 738–942

```
740 Возвращает FToolMenuEntry::InitDynamicEntry( "VisualizationMode", FNewToolMenuSectionDelegate::CreateLambda([](FToolMenuSection& InnerSection) -> void { TWeakObjectPtr ToolbarContext(InnerSection.FindContext<UUnrealEdViewportToolbarContext>()); TAttribute<FText> LabelAttribute = UE::UnrealEd::GetViewModesSubmenuLabel(nullptr); LabelAttribute = TAttribute<FText>::CreateLambda([ToolbarContext] { if (const TSharedPtr<SPVEditorViewport> Viewport = GetViewportFromViewportToolbarContext(ToolbarContext.Get())) { if ( Viewport->SkeletonVisualizerComponent && Viewport->SkeletonVisualizerComponent->GetVisualizationMode() != ESkeletonVisualizationModes::None ) { const UEnum* EnumPtr = StaticEnum<ESkeletonVisualizationModes>(); return EnumPtr->GetDisplayNameTextByIndex( static_cast<int32>(Viewport->SkeletonVisualizerComponent->GetVisualizationMode())); } const UEnum* EnumPtr = StaticEnum<EPVVisualizationMode>(); return EnumPtr->GetDisplayNameTextByIndex(static_cast<int>(Viewport->CurrentVisualizationMode)); } return FText::GetEmpty(); } ); FToolMenuEntry& Entry = InnerSection.AddSubMenu( "VisualizationModes", LabelAttribute, FText::GetEmpty(), FNewToolMenuDelegate::CreateLambda([ToolbarContext](UToolMenu* Submenu) -> void { FToolMenuSection& RenderModeSelectionSection = Submenu->FindOrAddSection( "VisualizationModeSection", LOCTEXT("FoliageVisualizationModeSelectionSectionLabel", "Visualization modes") ); if (const UEnum* EnumPtr = StaticEnum<EPVVisualizationMode>()) { for (int32 i = 0; i < EnumPtr->NumEnums() - 1; i++) // last entry is _MAX or hidden { FText ModeName = EnumPtr->GetDisplayNameTextByIndex(i); const EPVVisualizationMode Mode = static_cast<EPVVisualizationMode>(EnumPtr->GetValueByIndex(i)); if (Mode == EPVVisualizationMode::BoundingBoxOnly) { continue; } const FUIAction Action = FUIAction( FExecuteAction::CreateLambda([ToolbarContext, Mode] { if (const TSharedPtr<SPVEditorViewport> Viewport = GetViewportFromViewportToolbarContext(ToolbarContext.Get())) { Viewport->OnVisualizationModeChanged(Mode); } } ), FCanExecuteAction::CreateLambda([ToolbarContext, Mode] { if (const TSharedPtr<SPVEditorViewport> Viewport = GetViewportFromViewportToolbarContext(ToolbarContext.Get())) { if (Mode != EPVVisualizationMode::Default) { TArray<EPVRenderType> RenderTypes = VisualizationModeToRenderModes(Mode); for (EPVRenderType RenderType : RenderTypes) { if (!Viewport->SupportedRenderTypes.Contains(RenderType)) { return false; } } } return true; } return false; }), FIsActionChecked::CreateLambda([ToolbarContext, Mode] { if (const TSharedPtr<SPVEditorViewport> Viewport = GetViewportFromViewportToolbarContext(ToolbarContext.Get())) { return Viewport->CurrentVisualizationMode == Mode; } return false; } ) ); if (Mode == EPVVisualizationMode::PointData) { RenderModeSelectionSection.AddSubMenu( NAME_None, ModeName, FText::GetEmpty(), FNewToolMenuDelegate::CreateLambda([ToolbarContext](UToolMenu* SubMenu) { if (const TSharedPtr<SPVEditorViewport> Viewport = GetViewportFromViewportToolbarContext(ToolbarContext.Get())) { Viewport->CreatePointDataSettingsMenu(SubMenu); } }), Action, EUserInterfaceActionType::RadioButton ); } else { RenderModeSelectionSection.AddMenuEntry( NAME_None, ModeName, FText::GetEmpty(), FSlateIcon(), Action, EUserInterfaceActionType::RadioButton ); } } } RenderModeSelectionSection.AddSubMenu( TEXT("DebugModeSection"), LOCTEXT("DebugModeSelectionSubSectionLabel", "Debug Visualizations"), LOCTEXT("DebugModeSelectionSubSectionLabelToolTip", "Toggle Debug Visualizations"), FNewToolMenuDelegate::CreateLambda( [ToolbarContext](UToolMenu* SubMenu) { if (const UEnum* EnumPtr = StaticEnum<ESkeletonVisualizationModes>()) { for (int32 i = 0; i < EnumPtr->NumEnums() - 1; i++) { const FText ModeName = EnumPtr->GetDisplayNameTextByIndex(i); const FString Category = EnumPtr->GetMetaData(TEXT("Category"), i); const ESkeletonVisualizationModes Mode = static_cast<ESkeletonVisualizationModes>(EnumPtr->GetValueByIndex(i)); FToolMenuSection& DebugModeSelectionSection = SubMenu->FindOrAddSection( *Category, FText::FromString(Category) ); DebugModeSelectionSection.AddMenuEntry( NAME_None, ModeName, FText(), FSlateIcon(), FUIAction( FExecuteAction::CreateLambda( [ToolbarContext, Mode] { if (const TSharedPtr<SPVEditorViewport> Viewport = GetViewportFromViewportToolbarContext(ToolbarContext.Get())) { Viewport->DebugVisualizationMode = Mode; if (Viewport->SkeletonVisualizerComponent) { Viewport->SkeletonVisualizerComponent->SetVisualizationMode(Mode); } } } ), FCanExecuteAction::CreateLambda( [ToolbarContext, Mode] { if (const TSharedPtr<SPVEditorViewport> Viewport = GetViewportFromViewportToolbarContext(ToolbarContext.Get())) { return Viewport->SkeletonVisualizerComponent != nullptr; } return false; } ), FIsActionChecked::CreateLambda( [ToolbarContext, Mode] { if (const TSharedPtr<SPVEditorViewport> Viewport = GetViewportFromViewportToolbarContext(ToolbarContext.Get())) { return Viewport->SkeletonVisualizerComponent && Viewport-> SkeletonVisualizerComponent-> GetVisualizationMode() == Mode; } return false; } ) ), EUserInterfaceActionType::RadioButton ); } } } ) ); } ), false, FSlateIcon(FAppStyle::GetAppStyleSetName(), "EditorViewport.Visualizers") ); Entry.ToolBarData.ResizeParams.ClippingPriority = 1100; } ) )
```

<a id="sym-313704"></a>

## SPVEditorViewport::CreateVisualizationModeToolbarMenu::__anone637e8681202

Plugins/Experimental/ProceduralVegetationEditor/Source/ProceduralVegetationEditor/Private/SPVEditorViewport.cpp, строка 743 · function

```
void SPVEditorViewport::CreateVisualizationModeToolbarMenu::__anone637e8681202(FToolMenuSection& InnerSection)
```

Лямбда AST · строки 743–939

```
742 Захват лямбды — []
744 Объявляет — TWeakObjectPtr ToolbarContext(InnerSection.FindContext<UUnrealEdViewportToolbarContext>());
746 Объявляет — TAttribute<FText> LabelAttribute = UE::UnrealEd::GetViewModesSubmenuLabel(nullptr);
748 Записывает в LabelAttribute значение TAttribute<FText>::CreateLambda([ToolbarContext] { if (const TSharedPtr<SPVEditorViewport> Viewport = GetViewportFromViewportToolbarContext(ToolbarContext.Get())) { if ( Viewport->SkeletonVisualizerComponent && Viewport->SkeletonVisualizerComponent->GetVisualizationMode() != ESkeletonVisualizationModes::None ) { const UEnum* EnumPtr = StaticEnum<ESkeletonVisualizationModes>(); return EnumPtr->GetDisplayNameTextByIndex( static_cast<int32>(Viewport->SkeletonVisualizerComponent->GetVisualizationMode())); } const UEnum* EnumPtr = StaticEnum<EPVVisualizationMode>(); return EnumPtr->GetDisplayNameTextByIndex(static_cast<int>(Viewport->CurrentVisualizationMode)); } return FText::GetEmpty(); } )
768 Объявляет — FToolMenuEntry& Entry = InnerSection.AddSubMenu( "VisualizationModes", LabelAttribute, FText::GetEmpty(), FNewToolMenuDelegate::CreateLambda([ToolbarContext](UToolMenu* Submenu) -> void { FToolMenuSection& RenderModeSelectionSection = Submenu->FindOrAddSection( "VisualizationModeSection", LOCTEXT("FoliageVisualizationModeSelectionSectionLabel", "Visualization modes") ); if (const UEnum* EnumPtr = StaticEnum<EPVVisualizationMode>()) { for (int32 i = 0; i < EnumPtr->NumEnums() - 1; i++) // last entry is _MAX or hidden { FText ModeName = EnumPtr->GetDisplayNameTextByIndex(i); const EPVVisualizationMode Mode = static_cast<EPVVisualizationMode>(EnumPtr->GetValueByIndex(i)); if (Mode == EPVVisualizationMode::BoundingBoxOnly) { continue; } const FUIAction Action = FUIAction( FExecuteAction::CreateLambda([ToolbarContext, Mode] { if (const TSharedPtr<SPVEditorViewport> Viewport = GetViewportFromViewportToolbarContext(ToolbarContext.Get())) { Viewport->OnVisualizationModeChanged(Mode); } } ), FCanExecuteAction::CreateLambda([ToolbarContext, Mode] { if (const TSharedPtr<SPVEditorViewport> Viewport = GetViewportFromViewportToolbarContext(ToolbarContext.Get())) { if (Mode != EPVVisualizationMode::Default) { TArray<EPVRenderType> RenderTypes = VisualizationModeToRenderModes(Mode); for (EPVRenderType RenderType : RenderTypes) { if (!Viewport->SupportedRenderTypes.Contains(RenderType)) { return false; } } } return true; } return false; }), FIsActionChecked::CreateLambda([ToolbarContext, Mode] { if (const TSharedPtr<SPVEditorViewport> Viewport = GetViewportFromViewportToolbarContext(ToolbarContext.Get())) { return Viewport->CurrentVisualizationMode == Mode; } return false; } ) ); if (Mode == EPVVisualizationMode::PointData) { RenderModeSelectionSection.AddSubMenu( NAME_None, ModeName, FText::GetEmpty(), FNewToolMenuDelegate::CreateLambda([ToolbarContext](UToolMenu* SubMenu) { if (const TSharedPtr<SPVEditorViewport> Viewport = GetViewportFromViewportToolbarContext(ToolbarContext.Get())) { Viewport->CreatePointDataSettingsMenu(SubMenu); } }), Action, EUserInterfaceActionType::RadioButton ); } else { RenderModeSelectionSection.AddMenuEntry( NAME_None, ModeName, FText::GetEmpty(), FSlateIcon(), Action, EUserInterfaceActionType::RadioButton ); } } } RenderModeSelectionSection.AddSubMenu( TEXT("DebugModeSection"), LOCTEXT("DebugModeSelectionSubSectionLabel", "Debug Visualizations"), LOCTEXT("DebugModeSelectionSubSectionLabelToolTip", "Toggle Debug Visualizations"), FNewToolMenuDelegate::CreateLambda( [ToolbarContext](UToolMenu* SubMenu) { if (const UEnum* EnumPtr = StaticEnum<ESkeletonVisualizationModes>()) { for (int32 i = 0; i < EnumPtr->NumEnums() - 1; i++) { const FText ModeName = EnumPtr->GetDisplayNameTextByIndex(i); const FString Category = EnumPtr->GetMetaData(TEXT("Category"), i); const ESkeletonVisualizationModes Mode = static_cast<ESkeletonVisualizationModes>(EnumPtr->GetValueByIndex(i)); FToolMenuSection& DebugModeSelectionSection = SubMenu->FindOrAddSection( *Category, FText::FromString(Category) ); DebugModeSelectionSection.AddMenuEntry( NAME_None, ModeName, FText(), FSlateIcon(), FUIAction( FExecuteAction::CreateLambda( [ToolbarContext, Mode] { if (const TSharedPtr<SPVEditorViewport> Viewport = GetViewportFromViewportToolbarContext(ToolbarContext.Get())) { Viewport->DebugVisualizationMode = Mode; if (Viewport->SkeletonVisualizerComponent) { Viewport->SkeletonVisualizerComponent->SetVisualizationMode(Mode); } } } ), FCanExecuteAction::CreateLambda( [ToolbarContext, Mode] { if (const TSharedPtr<SPVEditorViewport> Viewport = GetViewportFromViewportToolbarContext(ToolbarContext.Get())) { return Viewport->SkeletonVisualizerComponent != nullptr; } return false; } ), FIsActionChecked::CreateLambda( [ToolbarContext, Mode] { if (const TSharedPtr<SPVEditorViewport> Viewport = GetViewportFromViewportToolbarContext(ToolbarContext.Get())) { return Viewport->SkeletonVisualizerComponent && Viewport-> SkeletonVisualizerComponent-> GetVisualizationMode() == Mode; } return false; } ) ), EUserInterfaceActionType::RadioButton ); } } } ) ); } ), false, FSlateIcon(FAppStyle::GetAppStyleSetName(), "EditorViewport.Visualizers") );
938 Записывает в Entry.ToolBarData.ResizeParams.ClippingPriority значение 1100
```

<a id="sym-313705"></a>

## SPVEditorViewport::CreateVisualizationModeToolbarMenu::__anone637e8681202::__anone637e8681302

Plugins/Experimental/ProceduralVegetationEditor/Source/ProceduralVegetationEditor/Private/SPVEditorViewport.cpp, строка 749 · function

```
SPVEditorViewport::CreateVisualizationModeToolbarMenu::__anone637e8681202::__anone637e8681302
```

Лямбда AST · строки 749–765

```
748 Захват лямбды — [ToolbarContext]
750 Если (const TSharedPtr<SPVEditorViewport> Viewport = GetViewportFromViewportToolbarContext(ToolbarContext.Get()))
752   Если ( Viewport->SkeletonVisualizerComponent && Viewport->SkeletonVisualizerComponent->GetVisualizationMode() != ESkeletonVisualizationModes::None )
757     Объявляет — const UEnum* EnumPtr = StaticEnum<ESkeletonVisualizationModes>();
758     Возвращает EnumPtr->GetDisplayNameTextByIndex( static_cast<int32>(Viewport->SkeletonVisualizerComponent->GetVisualizationMode()))
761   Объявляет — const UEnum* EnumPtr = StaticEnum<EPVVisualizationMode>();
762   Возвращает EnumPtr->GetDisplayNameTextByIndex(static_cast<int>(Viewport->CurrentVisualizationMode))
764 Возвращает FText::GetEmpty()
```

<a id="sym-313706"></a>

## SPVEditorViewport::CreateVisualizationModeToolbarMenu::__anone637e8681202::__anone637e8681402

Plugins/Experimental/ProceduralVegetationEditor/Source/ProceduralVegetationEditor/Private/SPVEditorViewport.cpp, строка 773 · function

```
void SPVEditorViewport::CreateVisualizationModeToolbarMenu::__anone637e8681202::__anone637e8681402(UToolMenu* Submenu)
```

Лямбда AST · строки 773–933

```
772 Захват лямбды — [ToolbarContext]
774 Объявляет — FToolMenuSection& RenderModeSelectionSection = Submenu->FindOrAddSection( "VisualizationModeSection", LOCTEXT("FoliageVisualizationModeSelectionSectionLabel", "Visualization modes") );
779 Если (const UEnum* EnumPtr = StaticEnum<EPVVisualizationMode>())
781   Цикл — for (int32 i = 0; i < EnumPtr->NumEnums() - 1; i++) // last entry is _MAX or hidden
783     Объявляет — FText ModeName = EnumPtr->GetDisplayNameTextByIndex(i);
784     Объявляет — const EPVVisualizationMode Mode = static_cast<EPVVisualizationMode>(EnumPtr->GetValueByIndex(i));
785     Если (Mode == EPVVisualizationMode::BoundingBoxOnly)
787       Переходит к следующей итерации — continue;
790     Объявляет — const FUIAction Action = FUIAction( FExecuteAction::CreateLambda([ToolbarContext, Mode] { if (const TSharedPtr<SPVEditorViewport> Viewport = GetViewportFromViewportToolbarContext(ToolbarContext.Get())) { Viewport->OnVisualizationModeChanged(Mode); } } ), FCanExecuteAction::CreateLambda([ToolbarContext, Mode] { if (const TSharedPtr<SPVEditorViewport> Viewport = GetViewportFromViewportToolbarContext(ToolbarContext.Get())) { if (Mode != EPVVisualizationMode::Default) { TArray<EPVRenderType> RenderTypes = VisualizationModeToRenderModes(Mode); for (EPVRenderType RenderType : RenderTypes) { if (!Viewport->SupportedRenderTypes.Contains(RenderType)) { return false; } } } return true; } return false; }), FIsActionChecked::CreateLambda([ToolbarContext, Mode] { if (const TSharedPtr<SPVEditorViewport> Viewport = GetViewportFromViewportToolbarContext(ToolbarContext.Get())) { return Viewport->CurrentVisualizationMode == Mode; } return false; } ) );
830     Если (Mode == EPVVisualizationMode::PointData)
832       Вызывает RenderModeSelectionSection.AddSubMenu( NAME_None, ModeName, FText::GetEmpty(), FNewToolMenuDelegate::CreateLambda([ToolbarContext](UToolMenu* SubMenu) { if (const TSharedPtr<SPVEditorViewport> Viewport = GetViewportFromViewportToolbarContext(ToolbarContext.Get())) { Viewport->CreatePointDataSettingsMenu(SubMenu); } }), Action, EUserInterfaceActionType::RadioButton )
847     Иначе
849       Вызывает RenderModeSelectionSection.AddMenuEntry( NAME_None, ModeName, FText::GetEmpty(), FSlateIcon(), Action, EUserInterfaceActionType::RadioButton )
861 Вызывает RenderModeSelectionSection.AddSubMenu( TEXT("DebugModeSection"), LOCTEXT("DebugModeSelectionSubSectionLabel", "Debug Visualizations"), LOCTEXT("DebugModeSelectionSubSectionLabelToolTip", "Toggle Debug Visualizations"), FNewToolMenuDelegate::CreateLambda( [ToolbarContext](UToolMenu* SubMenu) { if (const UEnum* EnumPtr = StaticEnum<ESkeletonVisualizationModes>()) { for (int32 i = 0; i < EnumPtr->NumEnums() - 1; i++) { const FText ModeName = EnumPtr->GetDisplayNameTextByIndex(i); const FString Category = EnumPtr->GetMetaData(TEXT("Category"), i); const ESkeletonVisualizationModes Mode = static_cast<ESkeletonVisualizationModes>(EnumPtr->GetValueByIndex(i)); FToolMenuSection& DebugModeSelectionSection = SubMenu->FindOrAddSection( *Category, FText::FromString(Category) ); DebugModeSelectionSection.AddMenuEntry( NAME_None, ModeName, FText(), FSlateIcon(), FUIAction( FExecuteAction::CreateLambda( [ToolbarContext, Mode] { if (const TSharedPtr<SPVEditorViewport> Viewport = GetViewportFromViewportToolbarContext(ToolbarContext.Get())) { Viewport->DebugVisualizationMode = Mode; if (Viewport->SkeletonVisualizerComponent) { Viewport->SkeletonVisualizerComponent->SetVisualizationMode(Mode); } } } ), FCanExecuteAction::CreateLambda( [ToolbarContext, Mode] { if (const TSharedPtr<SPVEditorViewport> Viewport = GetViewportFromViewportToolbarContext(ToolbarContext.Get())) { return Viewport->SkeletonVisualizerComponent != nullptr; } return false; } ), FIsActionChecked::CreateLambda( [ToolbarContext, Mode] { if (const TSharedPtr<SPVEditorViewport> Viewport = GetViewportFromViewportToolbarContext(ToolbarContext.Get())) { return Viewport->SkeletonVisualizerComponent && Viewport-> SkeletonVisualizerComponent-> GetVisualizationMode() == Mode; } return false; } ) ), EUserInterfaceActionType::RadioButton ); } } } ) )
```

<a id="sym-313707"></a>

## SPVEditorViewport::CreateVisualizationModeToolbarMenu::__anone637e8681202::__anone637e8681402::__anone637e8681502

Plugins/Experimental/ProceduralVegetationEditor/Source/ProceduralVegetationEditor/Private/SPVEditorViewport.cpp, строка 792 · function

```
SPVEditorViewport::CreateVisualizationModeToolbarMenu::__anone637e8681202::__anone637e8681402::__anone637e8681502
```

Лямбда AST · строки 792–797

```
791 Захват лямбды — [ToolbarContext, Mode]
793 Если (const TSharedPtr<SPVEditorViewport> Viewport = GetViewportFromViewportToolbarContext(ToolbarContext.Get()))
795   Вызывает Viewport->OnVisualizationModeChanged(Mode)
```

<a id="sym-313708"></a>

## SPVEditorViewport::CreateVisualizationModeToolbarMenu::__anone637e8681202::__anone637e8681402::__anone637e8681602

Plugins/Experimental/ProceduralVegetationEditor/Source/ProceduralVegetationEditor/Private/SPVEditorViewport.cpp, строка 800 · function

```
SPVEditorViewport::CreateVisualizationModeToolbarMenu::__anone637e8681202::__anone637e8681402::__anone637e8681602
```

Лямбда AST · строки 800–818

```
799 Захват лямбды — [ToolbarContext, Mode]
801 Если (const TSharedPtr<SPVEditorViewport> Viewport = GetViewportFromViewportToolbarContext(ToolbarContext.Get()))
803   Если (Mode != EPVVisualizationMode::Default)
805     Объявляет — TArray<EPVRenderType> RenderTypes = VisualizationModeToRenderModes(Mode);
806     Перебор — for (EPVRenderType RenderType : RenderTypes)
808       Если (!Viewport->SupportedRenderTypes.Contains(RenderType))
810         Возвращает false
815   Возвращает true
817 Возвращает false
```

<a id="sym-313709"></a>

## SPVEditorViewport::CreateVisualizationModeToolbarMenu::__anone637e8681202::__anone637e8681402::__anone637e8681702

Plugins/Experimental/ProceduralVegetationEditor/Source/ProceduralVegetationEditor/Private/SPVEditorViewport.cpp, строка 820 · function

```
SPVEditorViewport::CreateVisualizationModeToolbarMenu::__anone637e8681202::__anone637e8681402::__anone637e8681702
```

Лямбда AST · строки 820–826

```
819 Захват лямбды — [ToolbarContext, Mode]
821 Если (const TSharedPtr<SPVEditorViewport> Viewport = GetViewportFromViewportToolbarContext(ToolbarContext.Get()))
823   Возвращает Viewport->CurrentVisualizationMode == Mode
825 Возвращает false
```

<a id="sym-313710"></a>

## SPVEditorViewport::CreateVisualizationModeToolbarMenu::__anone637e8681202::__anone637e8681402::__anone637e8681802

Plugins/Experimental/ProceduralVegetationEditor/Source/ProceduralVegetationEditor/Private/SPVEditorViewport.cpp, строка 837 · function

```
SPVEditorViewport::CreateVisualizationModeToolbarMenu::__anone637e8681202::__anone637e8681402::__anone637e8681802(UToolMenu* SubMenu)
```

Лямбда AST · строки 837–842

```
836 Захват лямбды — [ToolbarContext]
838 Если (const TSharedPtr<SPVEditorViewport> Viewport = GetViewportFromViewportToolbarContext(ToolbarContext.Get()))
840   Вызывает Viewport->CreatePointDataSettingsMenu(SubMenu)
```

<a id="sym-313711"></a>

## SPVEditorViewport::CreateVisualizationModeToolbarMenu::__anone637e8681202::__anone637e8681402::__anone637e8681902

Plugins/Experimental/ProceduralVegetationEditor/Source/ProceduralVegetationEditor/Private/SPVEditorViewport.cpp, строка 867 · function

```
SPVEditorViewport::CreateVisualizationModeToolbarMenu::__anone637e8681202::__anone637e8681402::__anone637e8681902(UToolMenu* SubMenu)
```

Лямбда AST · строки 867–930

```
866 Захват лямбды — [ToolbarContext]
868 Если (const UEnum* EnumPtr = StaticEnum<ESkeletonVisualizationModes>())
870   Цикл — for (int32 i = 0; i < EnumPtr->NumEnums() - 1; i++)
872     Объявляет — const FText ModeName = EnumPtr->GetDisplayNameTextByIndex(i);
873     Объявляет — const FString Category = EnumPtr->GetMetaData(TEXT("Category"), i);
874     Объявляет — const ESkeletonVisualizationModes Mode = static_cast<ESkeletonVisualizationModes>(EnumPtr->GetValueByIndex(i));
876     Объявляет — FToolMenuSection& DebugModeSelectionSection = SubMenu->FindOrAddSection( *Category, FText::FromString(Category) );
881     Вызывает DebugModeSelectionSection.AddMenuEntry( NAME_None, ModeName, FText(), FSlateIcon(), FUIAction( FExecuteAction::CreateLambda( [ToolbarContext, Mode] { if (const TSharedPtr<SPVEditorViewport> Viewport = GetViewportFromViewportToolbarContext(ToolbarContext.Get())) { Viewport->DebugVisualizationMode = Mode; if (Viewport->SkeletonVisualizerComponent) { Viewport->SkeletonVisualizerComponent->SetVisualizationMode(Mode); } } } ), FCanExecuteAction::CreateLambda( [ToolbarContext, Mode] { if (const TSharedPtr<SPVEditorViewport> Viewport = GetViewportFromViewportToolbarContext(ToolbarContext.Get())) { return Viewport->SkeletonVisualizerComponent != nullptr; } return false; } ), FIsActionChecked::CreateLambda( [ToolbarContext, Mode] { if (const TSharedPtr<SPVEditorViewport> Viewport = GetViewportFromViewportToolbarContext(ToolbarContext.Get())) { return Viewport->SkeletonVisualizerComponent && Viewport-> SkeletonVisualizerComponent-> GetVisualizationMode() == Mode; } return false; } ) ), EUserInterfaceActionType::RadioButton )
```

<a id="sym-313712"></a>

## SPVEditorViewport::CreateVisualizationModeToolbarMenu::__anone637e8681202::__anone637e8681402::__anone637e8681902::__anone637e8681a02

Plugins/Experimental/ProceduralVegetationEditor/Source/ProceduralVegetationEditor/Private/SPVEditorViewport.cpp, строка 889 · function

```
SPVEditorViewport::CreateVisualizationModeToolbarMenu::__anone637e8681202::__anone637e8681402::__anone637e8681902::__anone637e8681a02
```

Лямбда AST · строки 889–899

```
888 Захват лямбды — [ToolbarContext, Mode]
890 Если (const TSharedPtr<SPVEditorViewport> Viewport = GetViewportFromViewportToolbarContext(ToolbarContext.Get()))
893   Записывает в Viewport->DebugVisualizationMode значение Mode
894   Если (Viewport->SkeletonVisualizerComponent)
896     Вызывает Viewport->SkeletonVisualizerComponent->SetVisualizationMode(Mode)
```

<a id="sym-313713"></a>

## SPVEditorViewport::CreateVisualizationModeToolbarMenu::__anone637e8681202::__anone637e8681402::__anone637e8681902::__anone637e8681b02

Plugins/Experimental/ProceduralVegetationEditor/Source/ProceduralVegetationEditor/Private/SPVEditorViewport.cpp, строка 903 · function

```
SPVEditorViewport::CreateVisualizationModeToolbarMenu::__anone637e8681202::__anone637e8681402::__anone637e8681902::__anone637e8681b02
```

Лямбда AST · строки 903–910

```
902 Захват лямбды — [ToolbarContext, Mode]
904 Если (const TSharedPtr<SPVEditorViewport> Viewport = GetViewportFromViewportToolbarContext(ToolbarContext.Get()))
907   Возвращает Viewport->SkeletonVisualizerComponent != nullptr
909 Возвращает false
```

<a id="sym-313714"></a>

## SPVEditorViewport::CreateVisualizationModeToolbarMenu::__anone637e8681202::__anone637e8681402::__anone637e8681902::__anone637e8681c02

Plugins/Experimental/ProceduralVegetationEditor/Source/ProceduralVegetationEditor/Private/SPVEditorViewport.cpp, строка 914 · function

```
SPVEditorViewport::CreateVisualizationModeToolbarMenu::__anone637e8681202::__anone637e8681402::__anone637e8681902::__anone637e8681c02
```

Лямбда AST · строки 914–923

```
913 Захват лямбды — [ToolbarContext, Mode]
915 Если (const TSharedPtr<SPVEditorViewport> Viewport = GetViewportFromViewportToolbarContext(ToolbarContext.Get()))
918   Возвращает Viewport->SkeletonVisualizerComponent && Viewport-> SkeletonVisualizerComponent-> GetVisualizationMode() == Mode
922 Возвращает false
```

<a id="sym-313715"></a>

## SPVEditorViewport::CreatePointDataSettingsMenu

Plugins/Experimental/ProceduralVegetationEditor/Source/ProceduralVegetationEditor/Private/SPVEditorViewport.cpp, строка 944 · function

```
void SPVEditorViewport::CreatePointDataSettingsMenu(UToolMenu * InPointDataSubMenu)
```

AST · строки 944–1038

```
946 Объявляет — TWeakObjectPtr ToolbarContext(InPointDataSubMenu->FindContext<UUnrealEdViewportToolbarContext>());
948 Объявляет — FToolMenuSection& PointDataSettingsSection = InPointDataSubMenu->FindOrAddSection( "PointDataSettingsSection", LOCTEXT("PointDataSettingsSectionLabel", "Point Data Settings") );
952 Вызывает PointDataSettingsSection.AddMenuEntry( "UseMeshSkeletonPreview", LOCTEXT("UseMeshSkeletonPreviewLabel", "Mesh Preview"), LOCTEXT("UseMeshSkeletonPreviewTooltip", "Show skeleton as mesh geometry (spheres + cylinders) instead of lines"), FSlateIcon(), FUIAction( FExecuteAction::CreateLambda([ToolbarContext] { UPVEditorSettings* Settings = GetMutableDefault<UPVEditorSettings>(); Settings->bUseMeshSkeletonPreview = !Settings->bUseMeshSkeletonPreview; Settings->SaveConfig(); if (const TSharedPtr<SPVEditorViewport> Viewport = GetViewportFromViewportToolbarContext(ToolbarContext.Get())) { if (Viewport->SkeletonVisualizerComponent) { Viewport->SkeletonVisualizerComponent->SetUseMeshPreview(Settings->bUseMeshSkeletonPreview); } } }), FCanExecuteAction(), FIsActionChecked::CreateLambda([] { return GetDefault<UPVEditorSettings>()->bUseMeshSkeletonPreview; }) ), EUserInterfaceActionType::ToggleButton )
979 Объявляет — FSinglePropertyParams Params;
980 Записывает в Params.NamePlacement значение EPropertyNamePlacement::Hidden
982 Объявляет — FPropertyEditorModule& PropertyEditorModule = FModuleManager::GetModuleChecked<FPropertyEditorModule>("PropertyEditor");
983 Объявляет — const TSharedPtr<ISinglePropertyView> ColorView = PropertyEditorModule.CreateSingleProperty( GetMutableDefault<UPVEditorSettings>(), GET_MEMBER_NAME_CHECKED(UPVEditorSettings, SkeletonDefaultColor), Params );
988 Если (ColorView.IsValid())
990   Вызывает ColorView->SetOnPropertyValueChanged(FSimpleDelegate::CreateLambda( [ToolbarContext]() { UPVEditorSettings* Settings = GetMutableDefault<UPVEditorSettings>(); Settings->SaveConfig(); if (const TSharedPtr<SPVEditorViewport> Viewport = GetViewportFromViewportToolbarContext(ToolbarContext.Get())) { if (Viewport->SkeletonVisualizerComponent) { Viewport->SkeletonVisualizerComponent->RebuildSkeleton(); } } } ))
1004   Вызывает PointDataSettingsSection.AddEntry(FToolMenuEntry::InitWidget( "SkeletonDefaultColor", ColorView.IsValid() ? ColorView.ToSharedRef() : SNullWidget::NullWidget, LOCTEXT("SkeletonDefaultColorLabel", "Skeleton Default Color") ))
1011 Объявляет — const TSharedPtr<ISinglePropertyView> PointScaleView = PropertyEditorModule.CreateSingleProperty( GetMutableDefault<UPVEditorSettings>(), GET_MEMBER_NAME_CHECKED(UPVEditorSettings, PointScaleBias), Params );
1016 Если (PointScaleView.IsValid())
1018   Вызывает PointScaleView->SetOnPropertyValueChanged(FSimpleDelegate::CreateLambda( [ToolbarContext]() { UPVEditorSettings* Settings = GetMutableDefault<UPVEditorSettings>(); Settings->SaveConfig(); if (const TSharedPtr<SPVEditorViewport> Viewport = GetViewportFromViewportToolbarContext(ToolbarContext.Get())) { if (Viewport->SkeletonVisualizerComponent) { Viewport->SkeletonVisualizerComponent->RebuildSkeleton(); } } } ))
1032   Вызывает PointDataSettingsSection.AddEntry(FToolMenuEntry::InitWidget( "PointScale", PointScaleView.IsValid() ? PointScaleView.ToSharedRef() : SNullWidget::NullWidget, LOCTEXT("PointScaleLabel", "Point Scale") ))
```

<a id="sym-313716"></a>

## SPVEditorViewport::CreatePointDataSettingsMenu::__anone637e8681d02

Plugins/Experimental/ProceduralVegetationEditor/Source/ProceduralVegetationEditor/Private/SPVEditorViewport.cpp, строка 959 · function

```
SPVEditorViewport::CreatePointDataSettingsMenu::__anone637e8681d02
```

Лямбда AST · строки 959–970

```
958 Захват лямбды — [ToolbarContext]
960 Объявляет — UPVEditorSettings* Settings = GetMutableDefault<UPVEditorSettings>();
961 Записывает в Settings->bUseMeshSkeletonPreview значение !Settings->bUseMeshSkeletonPreview
962 Вызывает Settings->SaveConfig()
963 Если (const TSharedPtr<SPVEditorViewport> Viewport = GetViewportFromViewportToolbarContext(ToolbarContext.Get()))
965   Если (Viewport->SkeletonVisualizerComponent)
967     Вызывает Viewport->SkeletonVisualizerComponent->SetUseMeshPreview(Settings->bUseMeshSkeletonPreview)
```

<a id="sym-313717"></a>

## SPVEditorViewport::CreatePointDataSettingsMenu::__anone637e8681e02

Plugins/Experimental/ProceduralVegetationEditor/Source/ProceduralVegetationEditor/Private/SPVEditorViewport.cpp, строка 973 · function

```
SPVEditorViewport::CreatePointDataSettingsMenu::__anone637e8681e02
```

Лямбда AST · строки 973–975

```
972 Захват лямбды — []
974 Возвращает GetDefault<UPVEditorSettings>()->bUseMeshSkeletonPreview
```

<a id="sym-313718"></a>

## SPVEditorViewport::CreatePointDataSettingsMenu::__anone637e8681f02

Plugins/Experimental/ProceduralVegetationEditor/Source/ProceduralVegetationEditor/Private/SPVEditorViewport.cpp, строка 992 · function

```
SPVEditorViewport::CreatePointDataSettingsMenu::__anone637e8681f02()
```

Лямбда AST · строки 992–1002

```
991 Захват лямбды — [ToolbarContext]
993 Объявляет — UPVEditorSettings* Settings = GetMutableDefault<UPVEditorSettings>();
994 Вызывает Settings->SaveConfig()
995 Если (const TSharedPtr<SPVEditorViewport> Viewport = GetViewportFromViewportToolbarContext(ToolbarContext.Get()))
997   Если (Viewport->SkeletonVisualizerComponent)
999     Вызывает Viewport->SkeletonVisualizerComponent->RebuildSkeleton()
```

<a id="sym-313719"></a>

## SPVEditorViewport::CreatePointDataSettingsMenu::__anone637e8682002

Plugins/Experimental/ProceduralVegetationEditor/Source/ProceduralVegetationEditor/Private/SPVEditorViewport.cpp, строка 1020 · function

```
SPVEditorViewport::CreatePointDataSettingsMenu::__anone637e8682002()
```

Лямбда AST · строки 1020–1030

```
1019 Захват лямбды — [ToolbarContext]
1021 Объявляет — UPVEditorSettings* Settings = GetMutableDefault<UPVEditorSettings>();
1022 Вызывает Settings->SaveConfig()
1023 Если (const TSharedPtr<SPVEditorViewport> Viewport = GetViewportFromViewportToolbarContext(ToolbarContext.Get()))
1025   Если (Viewport->SkeletonVisualizerComponent)
1027     Вызывает Viewport->SkeletonVisualizerComponent->RebuildSkeleton()
```

<a id="sym-313720"></a>

## SPVEditorViewport::OnVisualizationModeChanged

Plugins/Experimental/ProceduralVegetationEditor/Source/ProceduralVegetationEditor/Private/SPVEditorViewport.cpp, строка 1040 · function

```
void SPVEditorViewport::OnVisualizationModeChanged(EPVVisualizationMode InMode)
```

AST · строки 1040–1062

```
1042 Записывает в CurrentVisualizationMode значение InMode
1044 Если (InspectedNodeSettings)
1046   Объявляет — const TArray<EPVRenderType> RenderTypes = VisualizationModeToRenderModes(CurrentVisualizationMode, InspectedNodeSettings->GetDefaultRenderType());
1049   Вызывает InspectedNodeSettings->SetCurrentRenderType(RenderTypes)
1050   Если (UObject* Object = Cast<UObject>(InspectedNodeSettings))
1052     Вызывает Object->PostEditChange()
1055   Вызывает Invalidate()
1057   Если (IsAutoFocusViewportChecked())
1059     Записывает в bFocusOnNextUpdate значение true
```

<a id="sym-313721"></a>

## SPVEditorViewport::OnNodeInspectionChanged

Plugins/Experimental/ProceduralVegetationEditor/Source/ProceduralVegetationEditor/Private/SPVEditorViewport.cpp, строка 1064 · function

```
void SPVEditorViewport::OnNodeInspectionChanged(IPVRenderSettings * InSettings)
```

AST · строки 1064–1080

```
1066 Если (InspectedNodeSettings != InSettings)
1068   Записывает в SupportedRenderTypes значение InSettings->GetSupportedRenderTypes()
1069   Записывает в CurrentVisualizationMode значение EPVVisualizationMode::Default
1070   Записывает в InspectedNodeSettings значение InSettings
1071   Записывает в DebugVisualizationMode значение ESkeletonVisualizationModes::None
1073   Вызывает InspectedNodeSettings->SetCurrentRenderType(InSettings->GetDefaultRenderType())
1075   Если (IsAutoFocusViewportChecked())
1077     Записывает в bFocusOnNextUpdate значение true
```

<a id="sym-313722"></a>

## SPVEditorViewport::ClearNodeInspection

Plugins/Experimental/ProceduralVegetationEditor/Source/ProceduralVegetationEditor/Private/SPVEditorViewport.cpp, строка 1082 · function

```
void SPVEditorViewport::ClearNodeInspection()
```

AST · строки 1082–1087

```
1084 Записывает в SupportedRenderTypes значение {}
1085 Записывает в CurrentVisualizationMode значение EPVVisualizationMode::Default
1086 Записывает в InspectedNodeSettings значение nullptr
```

<a id="sym-313723"></a>

## SPVEditorViewport::SetOverlayText

Plugins/Experimental/ProceduralVegetationEditor/Source/ProceduralVegetationEditor/Private/SPVEditorViewport.cpp, строка 1089 · function

```
void SPVEditorViewport::SetOverlayText(const FText & CurrentlyLockedNodeName)
```

AST · строки 1089–1096

```
1091 Записывает в bIsPreviewingLockedNode значение !CurrentlyLockedNodeName.IsEmpty()
1092 Объявляет — static FText NormalTextStyle = FText::FromString(TEXT("<TextBlock.ShadowedText>Previewing Output of Node: {0}</>"));
1093 Объявляет — FTextBuilder FinalText;
1094 Вызывает FinalText.AppendLineFormat(NormalTextStyle, CurrentlyLockedNodeName)
1095 Вызывает OverlayText->SetText(FinalText.ToText())
```

<a id="sym-313724"></a>

## SPVEditorViewport::PopulateStatsOverlayText

Plugins/Experimental/ProceduralVegetationEditor/Source/ProceduralVegetationEditor/Private/SPVEditorViewport.cpp, строка 1098 · function

```
void SPVEditorViewport::PopulateStatsOverlayText(const TArrayView<FText> TextItems)
```

AST · строки 1098–1109

```
1100 Объявляет — static FText NormalTextStyle = FText::FromString(TEXT("<TextBlock.ShadowedText>{0}</>"));
1102 Объявляет — FTextBuilder FinalText;
1103 Перебор — for (const FText& TextItem : TextItems)
1105   Вызывает FinalText.AppendLineFormat(NormalTextStyle, TextItem)
1108 Вызывает StatsOverlayText->SetText(FinalText.ToText())
```

<a id="sym-313725"></a>

## SPVEditorViewport::PopulateLegendOverlayText

Plugins/Experimental/ProceduralVegetationEditor/Source/ProceduralVegetationEditor/Private/SPVEditorViewport.cpp, строка 1111 · function

```
void SPVEditorViewport::PopulateLegendOverlayText(const TArrayView<TPair<FColor,FText>> LegendItems)
```

AST · строки 1111–1125

```
1113 Объявляет — static FText LegendStyle = FText::FromString(TEXT("<block hex=\"{0}\">          </>\t<TextBlock.ShadowedText>{1}</>"));
1115 Вызывает LegendData.Empty()
1116 Перебор — for (const auto& [Color, Text] : LegendItems)
1118   Вызывает LegendData.Add(MakeShared<FText>(FText::Format(LegendStyle, FText::FromString(Color.ToHex()), Text)))
1121 Если (LegendListView)
1123   Вызывает LegendListView->RequestListRefresh()
```

<a id="sym-313726"></a>

## SPVEditorViewport::AddInstancedFoliageComponent

Plugins/Experimental/ProceduralVegetationEditor/Source/ProceduralVegetationEditor/Private/SPVEditorViewport.cpp, строка 1127 · function

```
void SPVEditorViewport::AddInstancedFoliageComponent(TObjectPtr<UMeshComponent> Component)
```

AST · строки 1127–1131

```
1129 Вызывает FoliageComponents->Add(Component)
1130 Вызывает Component->SetVisibility(FoliageVisibility->FindOrAdd(Component->GetName(), true), true)
```

<a id="sym-313727"></a>

## SPVEditorViewport::SetSkeletonVisualizerComponent

Plugins/Experimental/ProceduralVegetationEditor/Source/ProceduralVegetationEditor/Private/SPVEditorViewport.cpp, строка 1133 · function

```
void SPVEditorViewport::SetSkeletonVisualizerComponent(TObjectPtr<UPVSkeletonVisualizerComponent> InSkeletonVisualizerComponent)
```

AST · строки 1133–1141

```
1135 Записывает в SkeletonVisualizerComponent значение InSkeletonVisualizerComponent
1136 Если (SkeletonVisualizerComponent)
1138   Вызывает SkeletonVisualizerComponent->SetUseMeshPreview(GetDefault<UPVEditorSettings>()->bUseMeshSkeletonPreview)
1139   Вызывает SkeletonVisualizerComponent->SetVisualizationMode(DebugVisualizationMode)
```

<a id="sym-313728"></a>

## SPVEditorViewport::SLATE_BEGIN_ARGS

Plugins/Experimental/ProceduralVegetationEditor/Source/ProceduralVegetationEditor/Private/SPVEditorViewport.h, строка 71 · function

```
SPVEditorViewport::SLATE_BEGIN_ARGS(SPVEditorViewport)
```

AST · строки 71–73

```
72 Инициализирует — : _ModeTools(nullptr)
73 Пустое тело функции.
```

<a id="sym-313729"></a>

## SPVEditorViewport::SLATE_ARGUMENT

Plugins/Experimental/ProceduralVegetationEditor/Source/ProceduralVegetationEditor/Private/SPVEditorViewport.h, строка 74 · prototype

```
SPVEditorViewport::SLATE_ARGUMENT(FEditorModeTools *,ModeTools)
```

[Одноимённые определения макроса](macros.md#macro-1803)

<a id="sym-313730"></a>

## SPVEditorViewport::Construct

Plugins/Experimental/ProceduralVegetationEditor/Source/ProceduralVegetationEditor/Private/SPVEditorViewport.h, строка 79 · prototype

```
void SPVEditorViewport::Construct(const FArguments & InArgs)
```

[Разбор связанной реализации](symbols-0314.md#sym-313661)

<a id="sym-313731"></a>

## SPVEditorViewport::CreateSettingsToolbarMenu

Plugins/Experimental/ProceduralVegetationEditor/Source/ProceduralVegetationEditor/Private/SPVEditorViewport.h, строка 80 · prototype

```
FToolMenuEntry SPVEditorViewport::CreateSettingsToolbarMenu()
```

[Разбор связанной реализации](symbols-0314.md#sym-313695)

<a id="sym-313732"></a>

## SPVEditorViewport::CreateVisualizationModeToolbarMenu

Plugins/Experimental/ProceduralVegetationEditor/Source/ProceduralVegetationEditor/Private/SPVEditorViewport.h, строка 81 · prototype

```
FToolMenuEntry SPVEditorViewport::CreateVisualizationModeToolbarMenu()
```

[Разбор связанной реализации](symbols-0314.md#sym-313703)

<a id="sym-313733"></a>

## SPVEditorViewport::CreatePointDataSettingsMenu

Plugins/Experimental/ProceduralVegetationEditor/Source/ProceduralVegetationEditor/Private/SPVEditorViewport.h, строка 82 · prototype

```
void SPVEditorViewport::CreatePointDataSettingsMenu(UToolMenu * InPointDataSubMenu)
```

[Разбор связанной реализации](symbols-0314.md#sym-313715)

<a id="sym-313734"></a>

## SPVEditorViewport::OnNodeInspectionChanged

Plugins/Experimental/ProceduralVegetationEditor/Source/ProceduralVegetationEditor/Private/SPVEditorViewport.h, строка 84 · prototype

```
void SPVEditorViewport::OnNodeInspectionChanged(IPVRenderSettings * InSettings)
```

[Разбор связанной реализации](symbols-0314.md#sym-313721)

<a id="sym-313735"></a>

## SPVEditorViewport::ClearNodeInspection

Plugins/Experimental/ProceduralVegetationEditor/Source/ProceduralVegetationEditor/Private/SPVEditorViewport.h, строка 85 · prototype

```
void SPVEditorViewport::ClearNodeInspection()
```

[Разбор связанной реализации](symbols-0314.md#sym-313722)

<a id="sym-313736"></a>

## SPVEditorViewport::SetOverlayText

Plugins/Experimental/ProceduralVegetationEditor/Source/ProceduralVegetationEditor/Private/SPVEditorViewport.h, строка 87 · prototype

```
void SPVEditorViewport::SetOverlayText(const FText & CurrentlyLockedNodeName=FText::GetEmpty ())
```

[Разбор связанной реализации](symbols-0314.md#sym-313723)

<a id="sym-313737"></a>

## SPVEditorViewport::PopulateStatsOverlayText

Plugins/Experimental/ProceduralVegetationEditor/Source/ProceduralVegetationEditor/Private/SPVEditorViewport.h, строка 88 · prototype

```
void SPVEditorViewport::PopulateStatsOverlayText(const TArrayView<FText> TextItems)
```

[Разбор связанной реализации](symbols-0314.md#sym-313724)

<a id="sym-313738"></a>

## SPVEditorViewport::PopulateLegendOverlayText

Plugins/Experimental/ProceduralVegetationEditor/Source/ProceduralVegetationEditor/Private/SPVEditorViewport.h, строка 89 · prototype

```
void SPVEditorViewport::PopulateLegendOverlayText(const TArrayView<TPair<FColor,FText>> LegendItems)
```

[Разбор связанной реализации](symbols-0314.md#sym-313725)

<a id="sym-313739"></a>

## SPVEditorViewport::AddInstancedFoliageComponent

Plugins/Experimental/ProceduralVegetationEditor/Source/ProceduralVegetationEditor/Private/SPVEditorViewport.h, строка 91 · prototype

```
void SPVEditorViewport::AddInstancedFoliageComponent(TObjectPtr<UMeshComponent> Component)
```

[Разбор связанной реализации](symbols-0314.md#sym-313726)

<a id="sym-313740"></a>

## SPVEditorViewport::SetSkeletonVisualizerComponent

Plugins/Experimental/ProceduralVegetationEditor/Source/ProceduralVegetationEditor/Private/SPVEditorViewport.h, строка 92 · prototype

```
void SPVEditorViewport::SetSkeletonVisualizerComponent(TObjectPtr<UPVSkeletonVisualizerComponent> InSkeletonVisualizerComponent)
```

[Разбор связанной реализации](symbols-0314.md#sym-313727)

<a id="sym-313741"></a>

## SPVEditorViewport::GetAdvancedPreviewSceneRef

Plugins/Experimental/ProceduralVegetationEditor/Source/ProceduralVegetationEditor/Private/SPVEditorViewport.h, строка 94 · function

```
TSharedRef<FAdvancedPreviewScene> SPVEditorViewport::GetAdvancedPreviewSceneRef() const
```

Возвращает результат AdvancedPreviewScene.ToSharedRef без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 94–97

```
96 Возвращает AdvancedPreviewScene.ToSharedRef()
```

<a id="sym-313742"></a>

## SPVEditorViewport::BuildViewportToolbar

Plugins/Experimental/ProceduralVegetationEditor/Source/ProceduralVegetationEditor/Private/SPVEditorViewport.h, строка 103 · prototype

```
TSharedPtr<SWidget> SPVEditorViewport::BuildViewportToolbar()
```

[Разбор связанной реализации](symbols-0314.md#sym-313662)

Комментарий исходника

```
~ Begin SEditorViewport Interface
```

<a id="sym-313743"></a>

## SPVEditorViewport::BindCommands

Plugins/Experimental/ProceduralVegetationEditor/Source/ProceduralVegetationEditor/Private/SPVEditorViewport.h, строка 104 · prototype

```
void SPVEditorViewport::BindCommands()
```

[Разбор связанной реализации](symbols-0314.md#sym-313663)

<a id="sym-313744"></a>

## SPVEditorViewport::MakeEditorViewportClient

Plugins/Experimental/ProceduralVegetationEditor/Source/ProceduralVegetationEditor/Private/SPVEditorViewport.h, строка 107 · prototype

```
TSharedRef<FEditorViewportClient> SPVEditorViewport::MakeEditorViewportClient()
```

[Разбор связанной реализации](symbols-0314.md#sym-313664)

<a id="sym-313745"></a>

## SPVEditorViewport::PopulateViewportOverlays

Plugins/Experimental/ProceduralVegetationEditor/Source/ProceduralVegetationEditor/Private/SPVEditorViewport.h, строка 108 · prototype

```
void SPVEditorViewport::PopulateViewportOverlays(TSharedRef<SOverlay> Overlay)
```

[Разбор связанной реализации](symbols-0314.md#sym-313665)

<a id="sym-313746"></a>

## SPVEditorViewport::InitVisualizationScene

Plugins/Experimental/ProceduralVegetationEditor/Source/ProceduralVegetationEditor/Private/SPVEditorViewport.h, строка 112 · prototype

```
void SPVEditorViewport::InitVisualizationScene()
```

[Разбор связанной реализации](symbols-0314.md#sym-313673)

<a id="sym-313747"></a>

## SPVEditorViewport::ResetVisualizationScene

Plugins/Experimental/ProceduralVegetationEditor/Source/ProceduralVegetationEditor/Private/SPVEditorViewport.h, строка 113 · prototype

```
void SPVEditorViewport::ResetVisualizationScene()
```

[Разбор связанной реализации](symbols-0314.md#sym-313674)

<a id="sym-313748"></a>

## SPVEditorViewport::CreateMannequinOffsetWidget

Plugins/Experimental/ProceduralVegetationEditor/Source/ProceduralVegetationEditor/Private/SPVEditorViewport.h, строка 115 · prototype

```
TSharedRef<SWidget> SPVEditorViewport::CreateMannequinOffsetWidget() const
```

[Разбор связанной реализации](symbols-0314.md#sym-313675)

<a id="sym-313749"></a>

## SPVEditorViewport::ToggleShowMannequin

Plugins/Experimental/ProceduralVegetationEditor/Source/ProceduralVegetationEditor/Private/SPVEditorViewport.h, строка 117 · prototype

```
void SPVEditorViewport::ToggleShowMannequin()
```

[Разбор связанной реализации](symbols-0314.md#sym-313679)

<a id="sym-313750"></a>

## SPVEditorViewport::IsShowMannequinChecked

Plugins/Experimental/ProceduralVegetationEditor/Source/ProceduralVegetationEditor/Private/SPVEditorViewport.h, строка 118 · prototype

```
bool SPVEditorViewport::IsShowMannequinChecked() const
```

[Разбор связанной реализации](symbols-0314.md#sym-313680)

<a id="sym-313751"></a>

## SPVEditorViewport::SetMannequinState

Plugins/Experimental/ProceduralVegetationEditor/Source/ProceduralVegetationEditor/Private/SPVEditorViewport.h, строка 119 · prototype

```
void SPVEditorViewport::SetMannequinState(bool InEnable)
```

[Разбор связанной реализации](symbols-0314.md#sym-313681)

<a id="sym-313752"></a>

## SPVEditorViewport::ToggleShowScaleVis

Plugins/Experimental/ProceduralVegetationEditor/Source/ProceduralVegetationEditor/Private/SPVEditorViewport.h, строка 121 · prototype

```
void SPVEditorViewport::ToggleShowScaleVis()
```

[Разбор связанной реализации](symbols-0314.md#sym-313682)

<a id="sym-313753"></a>

## SPVEditorViewport::IsShowScaleVisChecked

Plugins/Experimental/ProceduralVegetationEditor/Source/ProceduralVegetationEditor/Private/SPVEditorViewport.h, строка 122 · prototype

```
bool SPVEditorViewport::IsShowScaleVisChecked() const
```

[Разбор связанной реализации](symbols-0314.md#sym-313683)

<a id="sym-313754"></a>

## SPVEditorViewport::SetScaleVisState

Plugins/Experimental/ProceduralVegetationEditor/Source/ProceduralVegetationEditor/Private/SPVEditorViewport.h, строка 123 · prototype

```
void SPVEditorViewport::SetScaleVisState(bool InEnable)
```

[Разбор связанной реализации](symbols-0314.md#sym-313684)

<a id="sym-313755"></a>

## SPVEditorViewport::ToggleShowStats

Plugins/Experimental/ProceduralVegetationEditor/Source/ProceduralVegetationEditor/Private/SPVEditorViewport.h, строка 125 · prototype

```
void SPVEditorViewport::ToggleShowStats()
```

[Разбор связанной реализации](symbols-0314.md#sym-313685)

<a id="sym-313756"></a>

## SPVEditorViewport::IsShowStatsChecked

Plugins/Experimental/ProceduralVegetationEditor/Source/ProceduralVegetationEditor/Private/SPVEditorViewport.h, строка 126 · prototype

```
bool SPVEditorViewport::IsShowStatsChecked() const
```

[Разбор связанной реализации](symbols-0314.md#sym-313686)

<a id="sym-313757"></a>

## SPVEditorViewport::ToggleAutofocusViewport

Plugins/Experimental/ProceduralVegetationEditor/Source/ProceduralVegetationEditor/Private/SPVEditorViewport.h, строка 128 · prototype

```
void SPVEditorViewport::ToggleAutofocusViewport()
```

[Разбор связанной реализации](symbols-0314.md#sym-313687)

<a id="sym-313758"></a>

## SPVEditorViewport::IsAutoFocusViewportChecked

Plugins/Experimental/ProceduralVegetationEditor/Source/ProceduralVegetationEditor/Private/SPVEditorViewport.h, строка 129 · prototype

```
bool SPVEditorViewport::IsAutoFocusViewportChecked() const
```

[Разбор связанной реализации](symbols-0314.md#sym-313688)

<a id="sym-313759"></a>

## SPVEditorViewport::GetMannequinOffset

Plugins/Experimental/ProceduralVegetationEditor/Source/ProceduralVegetationEditor/Private/SPVEditorViewport.h, строка 131 · prototype

```
float SPVEditorViewport::GetMannequinOffset() const
```

[Разбор связанной реализации](symbols-0314.md#sym-313689)

<a id="sym-313760"></a>

## SPVEditorViewport::SetMannequinOffset

Plugins/Experimental/ProceduralVegetationEditor/Source/ProceduralVegetationEditor/Private/SPVEditorViewport.h, строка 132 · prototype

```
void SPVEditorViewport::SetMannequinOffset(float NewValue,bool bSaveConfig=false) const
```

[Разбор связанной реализации](symbols-0314.md#sym-313690)

<a id="sym-313761"></a>

## SPVEditorViewport::CreateMannequinWidgetContext

Plugins/Experimental/ProceduralVegetationEditor/Source/ProceduralVegetationEditor/Private/SPVEditorViewport.h, строка 134 · prototype

```
UPVMannequinWidgetContext * SPVEditorViewport::CreateMannequinWidgetContext()
```

[Разбор связанной реализации](symbols-0314.md#sym-313691)

<a id="sym-313762"></a>

## SPVEditorViewport::CreateFoliageComponentsContext

Plugins/Experimental/ProceduralVegetationEditor/Source/ProceduralVegetationEditor/Private/SPVEditorViewport.h, строка 135 · prototype

```
UPVFoliageComponentsContext * SPVEditorViewport::CreateFoliageComponentsContext()
```

[Разбор связанной реализации](symbols-0314.md#sym-313692)

<a id="sym-313763"></a>

## SPVEditorViewport::OnVisualizationModeChanged

Plugins/Experimental/ProceduralVegetationEditor/Source/ProceduralVegetationEditor/Private/SPVEditorViewport.h, строка 141 · prototype

```
void SPVEditorViewport::OnVisualizationModeChanged(EPVVisualizationMode InMode)
```

[Разбор связанной реализации](symbols-0314.md#sym-313720)

<a id="sym-313764"></a>

## SPVEditorViewport::OnSetupScene

Plugins/Experimental/ProceduralVegetationEditor/Source/ProceduralVegetationEditor/Private/SPVEditorViewport.h, строка 146 · prototype

```
void SPVEditorViewport::OnSetupScene()
```

[Разбор связанной реализации](symbols-0314.md#sym-313693)

<a id="sym-313765"></a>

## SPVEditorViewport::OnResetScene

Plugins/Experimental/ProceduralVegetationEditor/Source/ProceduralVegetationEditor/Private/SPVEditorViewport.h, строка 147 · prototype

```
void SPVEditorViewport::OnResetScene()
```

[Разбор связанной реализации](symbols-0314.md#sym-313694)

<a id="sym-313766"></a>

## PVScenarioTests::CompareAttributeValue

Plugins/Experimental/ProceduralVegetationEditor/Source/ProceduralVegetationEditor/Private/Tests/ScenarioTests/PVScenarioTests.cpp, строка 22 · function

```
bool PVScenarioTests::CompareAttributeValue(const TAttributeType & A,const TAttributeType & B)
```

Результат определяет оператор == для левого операнда A и правого операнда B.

AST · строки 22–22

```
22 Возвращает A == B
```

<a id="sym-313767"></a>

## PVScenarioTests::CompareAttributeValue

Plugins/Experimental/ProceduralVegetationEditor/Source/ProceduralVegetationEditor/Private/Tests/ScenarioTests/PVScenarioTests.cpp, строка 25 · function

```
bool PVScenarioTests::CompareAttributeValue(const TAttributeType * A,const TAttributeType * B)
```

AST · строки 25–38

```
27 Если (A == B)
29   Возвращает true
32 Если (A == nullptr || B == nullptr)
34   Возвращает false
37 Возвращает CompareAttributeValue<TAttributeType>(*A, *B)
```

<a id="sym-313768"></a>

## PVScenarioTests::CompareAttributeValue

Plugins/Experimental/ProceduralVegetationEditor/Source/ProceduralVegetationEditor/Private/Tests/ScenarioTests/PVScenarioTests.cpp, строка 41 · function

```
bool PVScenarioTests::CompareAttributeValue(const TUniquePtr<TAttributeType> & A,const TUniquePtr<TAttributeType> & B)
```

AST · строки 41–54

```
43 Если (!A.IsValid() && !B.IsValid())
45   Возвращает true
48 Если (!A.IsValid() || !B.IsValid())
50   Возвращает false
53 Возвращает CompareAttributeValue<TAttributeType>(*A, *B)
```

<a id="sym-313769"></a>

## PVScenarioTests::CompareAttributeValue

Plugins/Experimental/ProceduralVegetationEditor/Source/ProceduralVegetationEditor/Private/Tests/ScenarioTests/PVScenarioTests.cpp, строка 57 · function

```
bool PVScenarioTests::CompareAttributeValue(const TArray<TAttributeType> & A,const TArray<TAttributeType> & B)
```

AST · строки 57–73

```
59 Если (A.Num() != B.Num())
61   Возвращает false
64 Цикл — for (int32 i = 0; i < A.Num(); ++i)
66   Если (!CompareAttributeValue<TAttributeType>(A[i], B[i]))
68     Возвращает false
72 Возвращает true
```

<a id="sym-313770"></a>

## PVScenarioTests::CompareAttributeValue

Plugins/Experimental/ProceduralVegetationEditor/Source/ProceduralVegetationEditor/Private/Tests/ScenarioTests/PVScenarioTests.cpp, строка 75 · function

```
bool PVScenarioTests::CompareAttributeValue(const FVector4f & A,const FVector4f & B)
```

Возвращает результат A.Equals с аргументами B. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 75–75

```
75 Возвращает A.Equals(B)
```

<a id="sym-313771"></a>

## PVScenarioTests::CompareAttributeValue

Plugins/Experimental/ProceduralVegetationEditor/Source/ProceduralVegetationEditor/Private/Tests/ScenarioTests/PVScenarioTests.cpp, строка 76 · function

```
bool PVScenarioTests::CompareAttributeValue(const FVector3f & A,const FVector3f & B)
```

Возвращает результат A.Equals с аргументами B. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 76–76

```
76 Возвращает A.Equals(B)
```

<a id="sym-313772"></a>

## PVScenarioTests::CompareAttributeValue

Plugins/Experimental/ProceduralVegetationEditor/Source/ProceduralVegetationEditor/Private/Tests/ScenarioTests/PVScenarioTests.cpp, строка 77 · function

```
bool PVScenarioTests::CompareAttributeValue(const FVector3d & A,const FVector3d & B)
```

Возвращает результат A.Equals с аргументами B. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 77–77

```
77 Возвращает A.Equals(B)
```

<a id="sym-313773"></a>

## PVScenarioTests::CompareAttributeValue

Plugins/Experimental/ProceduralVegetationEditor/Source/ProceduralVegetationEditor/Private/Tests/ScenarioTests/PVScenarioTests.cpp, строка 78 · function

```
bool PVScenarioTests::CompareAttributeValue(const FVector2f & A,const FVector2f & B)
```

Возвращает результат A.Equals с аргументами B. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 78–78

```
78 Возвращает A.Equals(B)
```

<a id="sym-313774"></a>

## PVScenarioTests::CompareAttributeValue

Plugins/Experimental/ProceduralVegetationEditor/Source/ProceduralVegetationEditor/Private/Tests/ScenarioTests/PVScenarioTests.cpp, строка 79 · function

```
bool PVScenarioTests::CompareAttributeValue(const FLinearColor & A,const FLinearColor & B)
```

Возвращает результат A.Equals с аргументами B. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 79–79

```
79 Возвращает A.Equals(B)
```

<a id="sym-313775"></a>

## PVScenarioTests::CompareAttributeValue

Plugins/Experimental/ProceduralVegetationEditor/Source/ProceduralVegetationEditor/Private/Tests/ScenarioTests/PVScenarioTests.cpp, строка 80 · function

```
bool PVScenarioTests::CompareAttributeValue(const FQuat4f & A,const FQuat4f & B)
```

Возвращает результат A.Equals с аргументами B. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 80–80

```
80 Возвращает A.Equals(B)
```

<a id="sym-313776"></a>

## PVScenarioTests::CompareAttributeValue

Plugins/Experimental/ProceduralVegetationEditor/Source/ProceduralVegetationEditor/Private/Tests/ScenarioTests/PVScenarioTests.cpp, строка 81 · function

```
bool PVScenarioTests::CompareAttributeValue(const FTransform & A,const FTransform & B)
```

Возвращает результат A.Equals с аргументами B. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 81–81

```
81 Возвращает A.Equals(B)
```

<a id="sym-313777"></a>

## PVScenarioTests::CompareAttributeValue

Plugins/Experimental/ProceduralVegetationEditor/Source/ProceduralVegetationEditor/Private/Tests/ScenarioTests/PVScenarioTests.cpp, строка 82 · function

```
bool PVScenarioTests::CompareAttributeValue(const FTransform3f & A,const FTransform3f & B)
```

Возвращает результат A.Equals с аргументами B. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 82–82

```
82 Возвращает A.Equals(B)
```

<a id="sym-313778"></a>

## PVScenarioTests::CompareAttributeValue

Plugins/Experimental/ProceduralVegetationEditor/Source/ProceduralVegetationEditor/Private/Tests/ScenarioTests/PVScenarioTests.cpp, строка 83 · function

```
bool PVScenarioTests::CompareAttributeValue(const float & A,const float & B)
```

Возвращает результат FMath::IsNearlyEqual с аргументами A, B. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 83–83

```
83 Возвращает FMath::IsNearlyEqual(A, B)
```

<a id="sym-313779"></a>

## PVScenarioTests::CompareAttributeValue

Plugins/Experimental/ProceduralVegetationEditor/Source/ProceduralVegetationEditor/Private/Tests/ScenarioTests/PVScenarioTests.cpp, строка 84 · function

```
bool PVScenarioTests::CompareAttributeValue(const double & A,const double & B)
```

Возвращает результат FMath::IsNearlyEqual с аргументами A, B. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 84–84

```
84 Возвращает FMath::IsNearlyEqual(A, B)
```

<a id="sym-313780"></a>

## PVScenarioTests::CompareAttributeValue

Plugins/Experimental/ProceduralVegetationEditor/Source/ProceduralVegetationEditor/Private/Tests/ScenarioTests/PVScenarioTests.cpp, строка 85 · function

```
bool PVScenarioTests::CompareAttributeValue(const TSet<int32> & A,const TSet<int32> & B)
```

AST · строки 85–85

```
85 Возвращает A.Num() == B.Num() && A.Includes(B)
```

<a id="sym-313781"></a>

## PVScenarioTests::CompareAttributes_Internal

Plugins/Experimental/ProceduralVegetationEditor/Source/ProceduralVegetationEditor/Private/Tests/ScenarioTests/PVScenarioTests.cpp, строка 88 · function

```
bool PVScenarioTests::CompareAttributes_Internal(const FManagedArrayCollection & CollectionA,const FManagedArrayCollection & CollectionB,const FName & InAttributeName,const FName & InGroupName)
```

AST · строки 88–112

```
95 Если (CollectionA.NumElements(InGroupName) != CollectionB.NumElements(InGroupName))
97   Возвращает false
100 Объявляет — const TManagedArray<TAttributeType>& AttributeA = CollectionA.GetAttribute<TAttributeType>(InAttributeName, InGroupName);
101 Объявляет — const TManagedArray<TAttributeType>& AttributeB = CollectionB.GetAttribute<TAttributeType>(InAttributeName, InGroupName);
103 Цикл — for (int32 i = 0; i < AttributeA.Num(); ++i)
105   Если (!CompareAttributeValue(AttributeA[i], AttributeB[i]))
107     Возвращает false
111 Возвращает true
```

<a id="sym-313782"></a>

## PVScenarioTests::CompareAttributes

Plugins/Experimental/ProceduralVegetationEditor/Source/ProceduralVegetationEditor/Private/Tests/ScenarioTests/PVScenarioTests.cpp, строка 114 · function

```
bool PVScenarioTests::CompareAttributes(const FManagedArrayCollection & CollectionA,const FManagedArrayCollection & CollectionB,const FName & InAttributeName,const FName & InGroupName)
```

AST · строки 114–223

```
121 Объявляет — const FManagedArrayCollection::EArrayType ArrayTypeA = CollectionA.GetAttributeType(InAttributeName, InGroupName);
122 Объявляет — const FManagedArrayCollection::EArrayType ArrayTypeB = CollectionB.GetAttributeType(InAttributeName, InGroupName);
123 Если (ArrayTypeA != ArrayTypeB)
125   Возвращает false
128 Выбор ветви — switch (ArrayTypeA)
130   Ветка FManagedArrayCollection::EArrayType::FVectorType
131     Возвращает CompareAttributes_Internal<FVector3f>(CollectionA, CollectionB, InAttributeName, InGroupName)
132   Ветка FManagedArrayCollection::EArrayType::FIntVectorType
133     Возвращает CompareAttributes_Internal<FIntVector>(CollectionA, CollectionB, InAttributeName, InGroupName)
134   Ветка FManagedArrayCollection::EArrayType::FVector2DType
135     Возвращает CompareAttributes_Internal<FVector2f>(CollectionA, CollectionB, InAttributeName, InGroupName)
136   Ветка FManagedArrayCollection::EArrayType::FLinearColorType
137     Возвращает CompareAttributes_Internal<FLinearColor>(CollectionA, CollectionB, InAttributeName, InGroupName)
138   Ветка FManagedArrayCollection::EArrayType::FInt32Type
139     Возвращает CompareAttributes_Internal<int32>(CollectionA, CollectionB, InAttributeName, InGroupName)
140   Ветка FManagedArrayCollection::EArrayType::FBoolType
141     Возвращает CompareAttributes_Internal<bool>(CollectionA, CollectionB, InAttributeName, InGroupName)
142   Ветка FManagedArrayCollection::EArrayType::FTransformType
143     Возвращает CompareAttributes_Internal<FTransform>(CollectionA, CollectionB, InAttributeName, InGroupName)
144   Ветка FManagedArrayCollection::EArrayType::FStringType
145     Возвращает CompareAttributes_Internal<FString>(CollectionA, CollectionB, InAttributeName, InGroupName)
146   Ветка FManagedArrayCollection::EArrayType::FFloatType
147     Возвращает CompareAttributes_Internal<float>(CollectionA, CollectionB, InAttributeName, InGroupName)
148   Ветка FManagedArrayCollection::EArrayType::FQuatType
149     Возвращает CompareAttributes_Internal<FQuat4f>(CollectionA, CollectionB, InAttributeName, InGroupName)
150   Ветка FManagedArrayCollection::EArrayType::FIntArrayType
151     Возвращает CompareAttributes_Internal<TSet<int32>>(CollectionA, CollectionB, InAttributeName, InGroupName)
152   Ветка FManagedArrayCollection::EArrayType::FGuidType
153     Возвращает CompareAttributes_Internal<FGuid>(CollectionA, CollectionB, InAttributeName, InGroupName)
154   Ветка FManagedArrayCollection::EArrayType::FUInt8Type
155     Возвращает CompareAttributes_Internal<uint8>(CollectionA, CollectionB, InAttributeName, InGroupName)
156   Ветка FManagedArrayCollection::EArrayType::FVectorArrayPointerType
157     Возвращает CompareAttributes_Internal<TArray<FVector3f>*>(CollectionA, CollectionB, InAttributeName, InGroupName)
158   Ветка FManagedArrayCollection::EArrayType::FVectorArrayUniquePointerType
159     Возвращает CompareAttributes_Internal<TUniquePtr<TArray<FVector3f>>>(CollectionA, CollectionB, InAttributeName, InGroupName)
160   Ветка FManagedArrayCollection::EArrayType::FVector2DArrayType
161     Возвращает CompareAttributes_Internal<TArray<FVector2f>>(CollectionA, CollectionB, InAttributeName, InGroupName)
162   Ветка FManagedArrayCollection::EArrayType::FDoubleType
163     Возвращает CompareAttributes_Internal<double>(CollectionA, CollectionB, InAttributeName, InGroupName)
164   Ветка FManagedArrayCollection::EArrayType::FIntVector4Type
165     Возвращает CompareAttributes_Internal<FIntVector4>(CollectionA, CollectionB, InAttributeName, InGroupName)
166   Ветка FManagedArrayCollection::EArrayType::FVector3dType
167     Возвращает CompareAttributes_Internal<FVector3d>(CollectionA, CollectionB, InAttributeName, InGroupName)
168   Ветка FManagedArrayCollection::EArrayType::FIntVector2Type
169     Возвращает CompareAttributes_Internal<FIntVector2>(CollectionA, CollectionB, InAttributeName, InGroupName)
170   Ветка FManagedArrayCollection::EArrayType::FIntVector2ArrayType
171     Возвращает CompareAttributes_Internal<TArray<FIntVector2>>(CollectionA, CollectionB, InAttributeName, InGroupName)
172   Ветка FManagedArrayCollection::EArrayType::FInt32ArrayType
173     Возвращает CompareAttributes_Internal<TArray<int32>>(CollectionA, CollectionB, InAttributeName, InGroupName)
174   Ветка FManagedArrayCollection::EArrayType::FFloatArrayType
175     Возвращает CompareAttributes_Internal<TArray<float>>(CollectionA, CollectionB, InAttributeName, InGroupName)
176   Ветка FManagedArrayCollection::EArrayType::FVector4fType
177     Возвращает CompareAttributes_Internal<FVector4f>(CollectionA, CollectionB, InAttributeName, InGroupName)
178   Ветка FManagedArrayCollection::EArrayType::FFVectorArrayType
179     Возвращает CompareAttributes_Internal<TArray<FVector3f>>(CollectionA, CollectionB, InAttributeName, InGroupName)
180   Ветка FManagedArrayCollection::EArrayType::FTransform3fType
181     Возвращает CompareAttributes_Internal<FTransform3f>(CollectionA, CollectionB, InAttributeName, InGroupName)
182   Ветка FManagedArrayCollection::EArrayType::FIntVector3ArrayType
183     Возвращает CompareAttributes_Internal<TArray<FIntVector3>>(CollectionA, CollectionB, InAttributeName, InGroupName)
184   Ветка FManagedArrayCollection::EArrayType::FVector4fArrayType
185     Возвращает CompareAttributes_Internal<TArray<FVector4f>>(CollectionA, CollectionB, InAttributeName, InGroupName)
186   Ветка FManagedArrayCollection::EArrayType::FUintVector2Type
187     Возвращает CompareAttributes_Internal<FUintVector2>(CollectionA, CollectionB, InAttributeName, InGroupName)
188   Ветка FManagedArrayCollection::EArrayType::FUObjectArrayType
189     Возвращает CompareAttributes_Internal<TObjectPtr<UObject>>(CollectionA, CollectionB, InAttributeName, InGroupName)
190   Ветка FManagedArrayCollection::EArrayType::FNameType
191     Возвращает CompareAttributes_Internal<FName>(CollectionA, CollectionB, InAttributeName, InGroupName)
192   Ветка FManagedArrayCollection::EArrayType::FSoftObjectPathType
193     Возвращает CompareAttributes_Internal<FSoftObjectPath>(CollectionA, CollectionB, InAttributeName, InGroupName)
196   Ветка FManagedArrayCollection::EArrayType::FMeshSectionType
197   Ветка FManagedArrayCollection::EArrayType::FBoneNodeType
198   Ветка FManagedArrayCollection::EArrayType::FFImplicitObject3PointerType
199   Ветка FManagedArrayCollection::EArrayType::FFImplicitObject3UniquePointerType
200   Ветка FManagedArrayCollection::EArrayType::FFImplicitObject3SerializablePtrType
201   Ветка FManagedArrayCollection::EArrayType::FFBVHParticlesFloat3PointerType
202   Ветка FManagedArrayCollection::EArrayType::FFBVHParticlesFloat3UniquePointerType
203   Ветка FManagedArrayCollection::EArrayType::FTPBDRigidParticleHandle3fPtrType
204   Ветка FManagedArrayCollection::EArrayType::FTPBDGeometryCollectionParticleHandle3fPtrType
205   Ветка FManagedArrayCollection::EArrayType::FTGeometryParticle3fUniquePtrType
206   Ветка FManagedArrayCollection::EArrayType::FFImplicitObject3ThreadSafeSharedPointerType
207   Ветка FManagedArrayCollection::EArrayType::FFImplicitObject3SharedPointerType
208   Ветка FManagedArrayCollection::EArrayType::FTPBDRigidClusteredParticleHandle3fPtrType
209   Ветка FManagedArrayCollection::EArrayType::FFConvexUniquePtrType
210   Ветка FManagedArrayCollection::EArrayType::FTPBDRigidParticle3fUniquePtrType
211   Ветка FManagedArrayCollection::EArrayType::FFImplicitObjectRefCountedPtrType
212   Ветка FManagedArrayCollection::EArrayType::FFConvexRefCountedPtrType
213   Ветка FManagedArrayCollection::EArrayType::FPMatrix33dType
214   Ветка FManagedArrayCollection::EArrayType::FLinearCurveType
215   Ветка FManagedArrayCollection::EArrayType::FFVector3fNestedArrayType
216     Возвращает true
217   Ветка default
218     Вызывает ensureAlwaysMsgf(false, TEXT("Unknown attribute type"))
219     Выходит из ближайшего цикла или switch — break;
222 Возвращает false
```

<a id="sym-313783"></a>

## PVScenarioTests::CompareManagedArrayCollections

Plugins/Experimental/ProceduralVegetationEditor/Source/ProceduralVegetationEditor/Private/Tests/ScenarioTests/PVScenarioTests.cpp, строка 225 · function

```
bool PVScenarioTests::CompareManagedArrayCollections(const FManagedArrayCollection & A,const FManagedArrayCollection & B)
```

AST · строки 225–260

```
227 Если (&A == &B || (A.IsEmpty() && B.IsEmpty()))
229   Возвращает true
232 Объявляет — const TSet<FName> GroupsA(A.GroupNames());
233 Объявляет — const TSet<FName> GroupsB(B.GroupNames());
235 Если (GroupsA.Num() != GroupsB.Num() || !GroupsA.Includes(GroupsB))
237   Возвращает false
240 Перебор — for (const FName GroupName : GroupsA)
242   Объявляет — const TSet<FName> AttributeNamesA = TSet<FName>(A.AttributeNames(GroupName));
243   Объявляет — const TSet<FName> AttributeNamesB = TSet<FName>(B.AttributeNames(GroupName));
245   Если (AttributeNamesA.Num() != AttributeNamesB.Num() || !AttributeNamesA.Includes(AttributeNamesB))
247     Возвращает false
250   Перебор — for (const FName AttributeName : AttributeNamesA)
252     Если (!CompareAttributes(A, B, AttributeName, GroupName))
254       Возвращает false
259 Возвращает true
```

<a id="sym-313784"></a>

## PVScenarioTests::LoadTestScenarios

Plugins/Experimental/ProceduralVegetationEditor/Source/ProceduralVegetationEditor/Private/Tests/ScenarioTests/PVScenarioTests.cpp, строка 262 · function

```
TArray<TWeakObjectPtr<UPVTestScenario>> PVScenarioTests::LoadTestScenarios()
```

AST · строки 262–282

```
264 Объявляет — TArray<TWeakObjectPtr<UPVTestScenario>> TestScenarios;
266 Объявляет — TArray<FAssetData> Assets;
267 Объявляет — FAssetRegistryModule& AssetRegistryModule = FModuleManager::LoadModuleChecked<FAssetRegistryModule>("AssetRegistry");
268 Вызывает AssetRegistryModule.Get().GetAssetsByClass(UPVTestScenario::StaticClass()->GetClassPathName(), Assets)
270 Вызывает TestScenarios.Reserve(Assets.Num())
272 Перебор — for (const FAssetData& Asset : Assets)
274   Объявляет — UPVTestScenario* TestScenario = Cast<UPVTestScenario>(Asset.GetAsset());
275   Если (TestScenario)
277     Вызывает TestScenarios.Add(TestScenario)
281 Возвращает TestScenarios
```

<a id="sym-313785"></a>

## PVScenarioTests::FStrongExecutionSourcePtrArray::FStrongExecutionSourcePtrArray

Plugins/Experimental/ProceduralVegetationEditor/Source/ProceduralVegetationEditor/Private/Tests/ScenarioTests/PVScenarioTests.cpp, строка 288 · prototype

```
PVScenarioTests::FStrongExecutionSourcePtrArray::FStrongExecutionSourcePtrArray()
```

Явное объявление · строки 288–288

```
Функция явно удалена (= delete). Использование выбранной перегрузки недопустимо.
```

<a id="sym-313786"></a>

## PVScenarioTests::FStrongExecutionSourcePtrArray::FStrongExecutionSourcePtrArray

Plugins/Experimental/ProceduralVegetationEditor/Source/ProceduralVegetationEditor/Private/Tests/ScenarioTests/PVScenarioTests.cpp, строка 289 · prototype

```
PVScenarioTests::FStrongExecutionSourcePtrArray::FStrongExecutionSourcePtrArray(const FStrongExecutionSourcePtrArray &)
```

Явное объявление · строки 289–289

```
Функция явно удалена (= delete). Использование выбранной перегрузки недопустимо.
```

<a id="sym-313787"></a>

## PVScenarioTests::FStrongExecutionSourcePtrArray::FStrongExecutionSourcePtrArray

Plugins/Experimental/ProceduralVegetationEditor/Source/ProceduralVegetationEditor/Private/Tests/ScenarioTests/PVScenarioTests.cpp, строка 290 · prototype

```
PVScenarioTests::FStrongExecutionSourcePtrArray::FStrongExecutionSourcePtrArray(FStrongExecutionSourcePtrArray &&)
```

Явное объявление · строки 290–290

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-313788"></a>

## PVScenarioTests::FStrongExecutionSourcePtrArray::FStrongExecutionSourcePtrArray

Plugins/Experimental/ProceduralVegetationEditor/Source/ProceduralVegetationEditor/Private/Tests/ScenarioTests/PVScenarioTests.cpp, строка 291 · function

```
PVScenarioTests::FStrongExecutionSourcePtrArray::FStrongExecutionSourcePtrArray(TArray<UPCGDefaultExecutionSource * > && InExecutionSources)
```

AST · строки 291–301

```
293 Записывает в ExecutionSources значение MoveTemp(InExecutionSources)
294 Перебор — for (UPCGDefaultExecutionSource* ExecutionSource : ExecutionSources)
296   Если (ExecutionSource)
298     Вызывает ExecutionSource->AddToRoot()
```

<a id="sym-313789"></a>

## PVScenarioTests::FStrongExecutionSourcePtrArray::~FStrongExecutionSourcePtrArray

Plugins/Experimental/ProceduralVegetationEditor/Source/ProceduralVegetationEditor/Private/Tests/ScenarioTests/PVScenarioTests.cpp, строка 303 · function

```
PVScenarioTests::FStrongExecutionSourcePtrArray::~FStrongExecutionSourcePtrArray()
```

AST · строки 303–313

```
305 Перебор — for (UPCGDefaultExecutionSource* ExecutionSource : ExecutionSources)
307   Если (ExecutionSource)
309     Вызывает ExecutionSource->RemoveFromRoot()
310     Вызывает ExecutionSource->MarkAsGarbage()
```

<a id="sym-313790"></a>

## PVScenarioTests::CreateScenariosPCGExecutionSources

Plugins/Experimental/ProceduralVegetationEditor/Source/ProceduralVegetationEditor/Private/Tests/ScenarioTests/PVScenarioTests.cpp, строка 316 · function

```
TSharedRef<FStrongExecutionSourcePtrArray> PVScenarioTests::CreateScenariosPCGExecutionSources(const TArray<TWeakObjectPtr<UPVTestScenario>> & InTestScenarios)
```

AST · строки 316–346

```
318 Объявляет — TArray<UPCGDefaultExecutionSource*> OutExecutionSources;
319 Вызывает OutExecutionSources.SetNum(InTestScenarios.Num())
321 Цикл — for (int32 i = 0; i < InTestScenarios.Num(); ++i)
323   Объявляет — const TWeakObjectPtr<UPVTestScenario> TestScenario = InTestScenarios[i];
324   Если (!TestScenario.IsValid())
326     Переходит к следующей итерации — continue;
329   Объявляет — UProceduralVegetation* ProceduralVegetation = TestScenario->ProceduralVegetationAsset.LoadSynchronous();
330   Если (!ProceduralVegetation)
332     Переходит к следующей итерации — continue;
335   Объявляет — UPCGGraphInterface* Graph = ProceduralVegetation->GetGraph();
336   Если (!Graph)
338     Переходит к следующей итерации — continue;
341   Записывает в OutExecutionSources[i] значение IPCGBaseSubsystem::CreateExecutionSource<UPCGDefaultExecutionSource>({ .GraphInterface = Graph })
342   Вызывает OutExecutionSources[i]->GetExecutionState().GetInspection().EnableInspection()
345 Возвращает MakeShared<FStrongExecutionSourcePtrArray>(MoveTemp(OutExecutionSources))
```

<a id="sym-313791"></a>

## PVScenarioTests::GetPinPVData

Plugins/Experimental/ProceduralVegetationEditor/Source/ProceduralVegetationEditor/Private/Tests/ScenarioTests/PVScenarioTests.cpp, строка 348 · function

```
const UPVData * PVScenarioTests::GetPinPVData(const UPCGPin & Pin,UPCGDefaultExecutionSource & ExecutionSource)
```

AST · строки 348–367

```
350 Объявляет — FPCGStack Stack;
351 Вызывает Stack.PushFrame(&ExecutionSource)
352 Вызывает Stack.PushFrame(ExecutionSource.GetGraph())
353 Вызывает Stack.PushFrame(Pin.Node)
354 Вызывает Stack.PushFrame(&Pin)
356 Объявляет — const UPVData* OutPVData = nullptr;
357 Вызывает ExecutionSource.GetExecutionState().GetInspection().InspectData(Stack, [&](const FPCGDataCollection& InDataCollection) { const FPCGTaggedData* TaggedData = InDataCollection.TaggedData.GetData(); if (TaggedData != nullptr) { OutPVData = Cast<UPVData>(TaggedData->Data); } })
366 Возвращает OutPVData
```

<a id="sym-313792"></a>

## PVScenarioTests::GetPinPVData::__anon43b3a3ed0102

Plugins/Experimental/ProceduralVegetationEditor/Source/ProceduralVegetationEditor/Private/Tests/ScenarioTests/PVScenarioTests.cpp, строка 358 · function

```
PVScenarioTests::GetPinPVData::__anon43b3a3ed0102(const FPCGDataCollection& InDataCollection)
```

Лямбда AST · строки 358–364

```
357 Захват лямбды — [&]
359 Объявляет — const FPCGTaggedData* TaggedData = InDataCollection.TaggedData.GetData();
360 Если (TaggedData != nullptr)
362   Записывает в OutPVData значение Cast<UPVData>(TaggedData->Data)
```

<a id="sym-313793"></a>

## PVScenarioTests::ExtractGraphExecutionResults

Plugins/Experimental/ProceduralVegetationEditor/Source/ProceduralVegetationEditor/Private/Tests/ScenarioTests/PVScenarioTests.cpp, строка 369 · function

```
void PVScenarioTests::ExtractGraphExecutionResults(UPCGDefaultExecutionSource & ExecutionSource,TMap<FPVPinResultKey,FManagedArrayCollection> & OutResults)
```

AST · строки 369–392

```
371 Если (!ensureAlways(!ExecutionSource.GetExecutionState().IsGenerating()))
373   Завершает вызов без значения
376 Объявляет — const UPCGGraph* Graph = ExecutionSource.GetGraph();
377 Объявляет — const TArray<UPCGNode*>& Nodes = Graph->GetNodes();
378 Перебор — for (const UPCGNode* Node : Nodes)
380   Объявляет — const TArray<TObjectPtr<UPCGPin>>& Pins = Node->GetOutputPins();
381   Перебор — for (const TObjectPtr<UPCGPin>& Pin : Pins)
383     Объявляет — const UPVData* ProceduralVegetationData = PVScenarioTests::GetPinPVData(*Pin, ExecutionSource);
384     Если (!ProceduralVegetationData)
386       Переходит к следующей итерации — continue;
389     Вызывает OutResults.Add(FPVPinResultKey(Pin), ProceduralVegetationData->GetCollection())
```

<a id="sym-313794"></a>

## PVScenarioTests::CompareExecutionResults

Plugins/Experimental/ProceduralVegetationEditor/Source/ProceduralVegetationEditor/Private/Tests/ScenarioTests/PVScenarioTests.cpp, строка 394 · function

```
void PVScenarioTests::CompareExecutionResults(const TMap<FPVPinResultKey,FManagedArrayCollection> & PrevResults,const TMap<FPVPinResultKey,FManagedArrayCollection> & NewResults,TSet<FPVPinResultKey> & OutAddedPins,TSet<FPVPinResultKey> & OutRemovedPins,TSet<FPVPinResultKey> & OutModifiedPins)
```

AST · строки 394–420

```
402 Объявляет — TSet<FPVPinResultKey> PrevPins;
403 Объявляет — TSet<FPVPinResultKey> NewPins;
404 Вызывает PrevResults.GetKeys(PrevPins)
405 Вызывает NewResults.GetKeys(NewPins)
407 Записывает в OutAddedPins значение NewPins.Difference(PrevPins)
408 Записывает в OutRemovedPins значение PrevPins.Difference(NewPins)
410 Объявляет — const TSet<FPVPinResultKey> PinsInBoth = PrevPins.Intersect(NewPins);
411 Перебор — for (const FPVPinResultKey& PinKey : PinsInBoth)
413   Объявляет — const FManagedArrayCollection& PrevCollection = PrevResults[PinKey];
414   Объявляет — const FManagedArrayCollection& NewCollection = NewResults[PinKey];
415   Если (!CompareManagedArrayCollections(PrevCollection, NewCollection))
417     Вызывает OutModifiedPins.Add(PinKey)
```

<a id="sym-313795"></a>

## PVScenarioTests::CompareExecutionResults

Plugins/Experimental/ProceduralVegetationEditor/Source/ProceduralVegetationEditor/Private/Tests/ScenarioTests/PVScenarioTests.cpp, строка 422 · function

```
bool PVScenarioTests::CompareExecutionResults(const TMap<FPVPinResultKey,FManagedArrayCollection> & PrevResults,const TMap<FPVPinResultKey,FManagedArrayCollection> & NewResults)
```

AST · строки 422–432

```
427 Объявляет — TSet<FPVPinResultKey> OutAddedPins;
428 Объявляет — TSet<FPVPinResultKey> OutRemovedPins;
429 Объявляет — TSet<FPVPinResultKey> OutModifiedPins;
430 Вызывает CompareExecutionResults(PrevResults, NewResults, OutAddedPins, OutRemovedPins, OutModifiedPins)
431 Возвращает OutAddedPins.Num() == 0 && OutRemovedPins.Num() == 0 && OutModifiedPins.Num() == 0
```

<a id="sym-313796"></a>

## PVScenarioTests::RegenerateScenarioResults

Plugins/Experimental/ProceduralVegetationEditor/Source/ProceduralVegetationEditor/Private/Tests/ScenarioTests/PVScenarioTests.cpp, строка 434 · function

```
void PVScenarioTests::RegenerateScenarioResults(TArray<TWeakObjectPtr<UPVTestScenario>> TestScenarios,TFunction<void ()> OnRegenerationComplete)
```

AST · строки 434–491

```
436 Объявляет — TSharedRef<FStrongExecutionSourcePtrArray> ExecutionSourcePtrArray = PVScenarioTests::CreateScenariosPCGExecutionSources(TestScenarios);
438 Перебор — for (UPCGDefaultExecutionSource* ExecutionSource : ExecutionSourcePtrArray->ExecutionSources)
440   Если (ExecutionSource)
442     Вызывает ExecutionSource->Generate()
446 Вызывает FTSTicker::GetCoreTicker().AddTicker(FTickerDelegate::CreateLambda( [ ExecutionSourcePtrArray, TestScenarios = MoveTemp(TestScenarios), OnRegenerationComplete = MoveTemp(OnRegenerationComplete) ](float DeltaTime)->bool { bool bIsGenerating = false; for (UPCGDefaultExecutionSource* ExecutionSource : ExecutionSourcePtrArray->ExecutionSources) { if (ExecutionSource && ExecutionSource->GetExecutionState().IsGenerating()) { return true; } } for (int32 i = 0; i < ExecutionSourcePtrArray->ExecutionSources.Num(); ++i) { UPCGDefaultExecutionSource* ExecutionSource = ExecutionSourcePtrArray->ExecutionSources[i]; if (!ExecutionSource) { continue; } TMap<FPVPinResultKey, FManagedArrayCollection> ExecutionResults; PVScenarioTests::ExtractGraphExecutionResults(*ExecutionSource, ExecutionResults); TWeakObjectPtr<UPVTestScenario> TestScenario = TestScenarios[i]; if (!TestScenario.IsValid()) { UE_LOGF(LogPVTest, Warning, "Test scenario for graph unloaded during re-generation"); continue; } if (!PVScenarioTests::CompareExecutionResults(TestScenario->ExecutionResults, ExecutionResults)) { TestScenario->Modify(true); TestScenario->ExecutionResults = ExecutionResults; } } OnRegenerationComplete(); return false; }))
```

<a id="sym-313797"></a>

## PVScenarioTests::RegenerateScenarioResults::__anon43b3a3ed0202

Plugins/Experimental/ProceduralVegetationEditor/Source/ProceduralVegetationEditor/Private/Tests/ScenarioTests/PVScenarioTests.cpp, строка 452 · function

```
bool PVScenarioTests::RegenerateScenarioResults::__anon43b3a3ed0202(float DeltaTime)
```

Лямбда AST · строки 452–490

```
447 Захват лямбды — [ ExecutionSourcePtrArray, TestScenarios = MoveTemp(TestScenarios), OnRegenerationComplete = MoveTemp(OnRegenerationComplete) ]
453 Объявляет — bool bIsGenerating = false;
454 Перебор — for (UPCGDefaultExecutionSource* ExecutionSource : ExecutionSourcePtrArray->ExecutionSources)
456   Если (ExecutionSource && ExecutionSource->GetExecutionState().IsGenerating())
458     Возвращает true
462 Цикл — for (int32 i = 0; i < ExecutionSourcePtrArray->ExecutionSources.Num(); ++i)
464   Объявляет — UPCGDefaultExecutionSource* ExecutionSource = ExecutionSourcePtrArray->ExecutionSources[i];
465   Если (!ExecutionSource)
467     Переходит к следующей итерации — continue;
470   Объявляет — TMap<FPVPinResultKey, FManagedArrayCollection> ExecutionResults;
471   Вызывает PVScenarioTests::ExtractGraphExecutionResults(*ExecutionSource, ExecutionResults)
473   Объявляет — TWeakObjectPtr<UPVTestScenario> TestScenario = TestScenarios[i];
474   Если (!TestScenario.IsValid())
476     Вызывает UE_LOGF(LogPVTest, Warning, "Test scenario for graph unloaded during re-generation")
477     Переходит к следующей итерации — continue;
480   Если (!PVScenarioTests::CompareExecutionResults(TestScenario->ExecutionResults, ExecutionResults))
482     Вызывает TestScenario->Modify(true)
483     Записывает в TestScenario->ExecutionResults значение ExecutionResults
487 Вызывает OnRegenerationComplete()
489 Возвращает false
```

<a id="sym-313798"></a>

## PVScenarioTests::RegenerateAllScenarioResults

Plugins/Experimental/ProceduralVegetationEditor/Source/ProceduralVegetationEditor/Private/Tests/ScenarioTests/PVScenarioTests.cpp, строка 493 · function

```
void PVScenarioTests::RegenerateAllScenarioResults()
```

AST · строки 493–497

```
495 Объявляет — TArray<TWeakObjectPtr<UPVTestScenario>> TestScenarios = PVScenarioTests::LoadTestScenarios();
496 Вызывает RegenerateScenarioResults(MoveTemp(TestScenarios), [](){})
```

<a id="sym-313799"></a>

## PVScenarioTests::RegenerateAllScenarioResults::__anon43b3a3ed0302

Plugins/Experimental/ProceduralVegetationEditor/Source/ProceduralVegetationEditor/Private/Tests/ScenarioTests/PVScenarioTests.cpp, строка 496 · function

```
PVScenarioTests::RegenerateAllScenarioResults::__anon43b3a3ed0302()
```

Лямбда AST · строки 496–496

```
496 Захват лямбды — []
496 Пустое тело функции.
```

<a id="sym-313800"></a>

## PV_SIMPLE_AUTOMATION_TEST

Plugins/Experimental/ProceduralVegetationEditor/Source/ProceduralVegetationEditor/Private/Tests/ScenarioTests/PVScenarioTests.cpp, строка 506 · function

```
PV_SIMPLE_AUTOMATION_TEST(ScenarioTests,All)
```

AST · строки 506–582

```
508 Объявляет — using namespace PVScenarioTests;
510 Объявляет — const TArray<TWeakObjectPtr<UPVTestScenario>> TestScenarios = PVScenarioTests::LoadTestScenarios();
511 Если (TestScenarios.Num() == 0)
513   Возвращает true
516 Объявляет — TSharedRef<FStrongExecutionSourcePtrArray> ExecutionSourcePtrArray = PVScenarioTests::CreateScenariosPCGExecutionSources(TestScenarios);
518 Перебор — for (UPCGDefaultExecutionSource* ExecutionSource : ExecutionSourcePtrArray->ExecutionSources)
520   Вызывает UTEST_NOT_NULL("Valid execution source", ExecutionSource)
521   Вызывает ExecutionSource->Generate()
524 Вызывает AddCommand(new FFunctionLatentCommand([ExecutionSourcePtrArray]()->bool { for (UPCGDefaultExecutionSource* ExecutionSource : ExecutionSourcePtrArray->ExecutionSources) { check(ExecutionSource != nullptr); IPCGGraphExecutionState& ExecutionState = ExecutionSource->GetExecutionState(); if (ExecutionState.IsGenerating()) { return false; } } return true; }))
540 Вызывает AddCommand(new FFunctionLatentCommand([this, ExecutionSourcePtrArray, TestScenarios]()->bool { for (int32 i = 0; i < ExecutionSourcePtrArray->ExecutionSources.Num(); ++i) { UPCGDefaultExecutionSource* ExecutionSource = ExecutionSourcePtrArray->ExecutionSources[i]; check(ExecutionSource != nullptr); TMap<FPVPinResultKey, FManagedArrayCollection> ExecutionResults; PVScenarioTests::ExtractGraphExecutionResults(*ExecutionSource, ExecutionResults); TWeakObjectPtr<UPVTestScenario> TestScenario = TestScenarios[i]; if (!TestScenario.IsValid()) { AddWarning(FString::Printf(TEXT("Test scenario unloaded during graph generation"))); continue; } TSet<FPVPinResultKey> AddedPins; TSet<FPVPinResultKey> RemovedPins; TSet<FPVPinResultKey> ModifiedPins; PVScenarioTests::CompareExecutionResults(TestScenario->ExecutionResults, ExecutionResults, AddedPins, RemovedPins, ModifiedPins); for (const FPVPinResultKey& PinKey : AddedPins) { AddWarning(FString::Printf(TEXT("Unrecognized pin \"%s\", a new node has most likley been added"), *PinKey.ToString())); } for (const FPVPinResultKey& PinKey : RemovedPins) { AddWarning(FString::Printf(TEXT("Missing pin \"%s\", a new node has most likley been removed"), *PinKey.ToString())); } for (const FPVPinResultKey& PinKey : ModifiedPins) { AddWarning(FString::Printf(TEXT("Pin output value mismatch \"%s\""), *PinKey.ToString())); } } return true; }))
581 Возвращает true
```

<a id="sym-313801"></a>

## PV_SIMPLE_AUTOMATION_TEST::__anon43b3a3ed0402

Plugins/Experimental/ProceduralVegetationEditor/Source/ProceduralVegetationEditor/Private/Tests/ScenarioTests/PVScenarioTests.cpp, строка 525 · function

```
bool PV_SIMPLE_AUTOMATION_TEST::__anon43b3a3ed0402()
```

Лямбда AST · строки 525–538

```
524 Захват лямбды — [ExecutionSourcePtrArray]
526 Перебор — for (UPCGDefaultExecutionSource* ExecutionSource : ExecutionSourcePtrArray->ExecutionSources)
528   Вызывает check(ExecutionSource != nullptr)
530   Объявляет — IPCGGraphExecutionState& ExecutionState = ExecutionSource->GetExecutionState();
531   Если (ExecutionState.IsGenerating())
533     Возвращает false
537 Возвращает true
```

<a id="sym-313802"></a>

## PV_SIMPLE_AUTOMATION_TEST::__anon43b3a3ed0502

Plugins/Experimental/ProceduralVegetationEditor/Source/ProceduralVegetationEditor/Private/Tests/ScenarioTests/PVScenarioTests.cpp, строка 541 · function

```
bool PV_SIMPLE_AUTOMATION_TEST::__anon43b3a3ed0502()
```

Лямбда AST · строки 541–579

```
540 Захват лямбды — [this, ExecutionSourcePtrArray, TestScenarios]
542 Цикл — for (int32 i = 0; i < ExecutionSourcePtrArray->ExecutionSources.Num(); ++i)
544   Объявляет — UPCGDefaultExecutionSource* ExecutionSource = ExecutionSourcePtrArray->ExecutionSources[i];
545   Вызывает check(ExecutionSource != nullptr)
547   Объявляет — TMap<FPVPinResultKey, FManagedArrayCollection> ExecutionResults;
548   Вызывает PVScenarioTests::ExtractGraphExecutionResults(*ExecutionSource, ExecutionResults)
550   Объявляет — TWeakObjectPtr<UPVTestScenario> TestScenario = TestScenarios[i];
551   Если (!TestScenario.IsValid())
553     Вызывает AddWarning(FString::Printf(TEXT("Test scenario unloaded during graph generation")))
554     Переходит к следующей итерации — continue;
557   Объявляет — TSet<FPVPinResultKey> AddedPins;
558   Объявляет — TSet<FPVPinResultKey> RemovedPins;
559   Объявляет — TSet<FPVPinResultKey> ModifiedPins;
560   Вызывает PVScenarioTests::CompareExecutionResults(TestScenario->ExecutionResults, ExecutionResults, AddedPins, RemovedPins, ModifiedPins)
562   Перебор — for (const FPVPinResultKey& PinKey : AddedPins)
564     Вызывает AddWarning(FString::Printf(TEXT("Unrecognized pin \"%s\", a new node has most likley been added"), *PinKey.ToString()))
567   Перебор — for (const FPVPinResultKey& PinKey : RemovedPins)
569     Вызывает AddWarning(FString::Printf(TEXT("Missing pin \"%s\", a new node has most likley been removed"), *PinKey.ToString()))
572   Перебор — for (const FPVPinResultKey& PinKey : ModifiedPins)
574     Вызывает AddWarning(FString::Printf(TEXT("Pin output value mismatch \"%s\""), *PinKey.ToString()))
578 Возвращает true
```

<a id="sym-313803"></a>

## FPVPinResultKey::FPVPinResultKey

Plugins/Experimental/ProceduralVegetationEditor/Source/ProceduralVegetationEditor/Private/Tests/ScenarioTests/PVTestScenario.cpp, строка 8 · function

```
FPVPinResultKey::FPVPinResultKey(const UPCGPin * InPin)
```

AST · строки 8–20

```
10 Если (!InPin || !InPin->Node || !InPin->Node->GetGraph())
12   Записывает в PinPath значение NAME_None
13   Завершает вызов без значения
16 Объявляет — UPCGNode* Node = InPin->Node.Get();
17 Объявляет — UPCGGraph* PCGGraph = Node->GetGraph();
19 Записывает в PinPath значение *(InPin->GetPathName(PCGGraph))
```

<a id="sym-313804"></a>

## UPVTestScenario::RegenerateResults

Plugins/Experimental/ProceduralVegetationEditor/Source/ProceduralVegetationEditor/Private/Tests/ScenarioTests/PVTestScenario.cpp, строка 22 · function

```
void UPVTestScenario::RegenerateResults()
```

AST · строки 22–43

```
24 Ветка препроцессора — #if WITH_DEV_AUTOMATION_TESTS
25   Если (bIsRegeneratingRestults)
27     Завершает вызов без значения
30   Записывает в bIsRegeneratingRestults значение true
31   Объявляет — TWeakObjectPtr<UPVTestScenario> WeakThis = this;
32   Вызывает PVScenarioTests::RegenerateScenarioResults( { this }, [WeakThis]() { if (WeakThis.IsValid()) { WeakThis->bIsRegeneratingRestults = false; } } )
```

<a id="sym-313805"></a>

## UPVTestScenario::RegenerateResults::__anon82357ada0102

Plugins/Experimental/ProceduralVegetationEditor/Source/ProceduralVegetationEditor/Private/Tests/ScenarioTests/PVTestScenario.cpp, строка 35 · function

```
UPVTestScenario::RegenerateResults::__anon82357ada0102()
```

Лямбда AST · строки 35–40

```
34 Захват лямбды — [WeakThis]
36 Если (WeakThis.IsValid())
38   Записывает в WeakThis->bIsRegeneratingRestults значение false
```

<a id="sym-313806"></a>

## PVScenarioTests::RegenerateScenarioResults

Plugins/Experimental/ProceduralVegetationEditor/Source/ProceduralVegetationEditor/Private/Tests/ScenarioTests/PVTestScenario.h, строка 17 · prototype

```
void PVScenarioTests::RegenerateScenarioResults(TArray<TWeakObjectPtr<UPVTestScenario>> TestScenarios,TFunction<void ()> OnRegenerationComplete)
```

[Разбор связанной реализации](symbols-0314.md#sym-313796)

<a id="sym-313807"></a>

## FPVPinResultKey::FPVPinResultKey

Plugins/Experimental/ProceduralVegetationEditor/Source/ProceduralVegetationEditor/Private/Tests/ScenarioTests/PVTestScenario.h, строка 26 · prototype

```
FPVPinResultKey::FPVPinResultKey()
```

Явное объявление · строки 26–26

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-313808"></a>

## FPVPinResultKey::FPVPinResultKey

Plugins/Experimental/ProceduralVegetationEditor/Source/ProceduralVegetationEditor/Private/Tests/ScenarioTests/PVTestScenario.h, строка 27 · prototype

```
FPVPinResultKey::FPVPinResultKey(const UPCGPin * InPin)
```

[Разбор связанной реализации](symbols-0314.md#sym-313803)

<a id="sym-313809"></a>

## FPVPinResultKey::ToString

Plugins/Experimental/ProceduralVegetationEditor/Source/ProceduralVegetationEditor/Private/Tests/ScenarioTests/PVTestScenario.h, строка 32 · function

```
FString FPVPinResultKey::ToString() const
```

Возвращает результат PinPath.ToString без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 32–35

```
34 Возвращает PinPath.ToString()
```

<a id="sym-313810"></a>

## GetTypeHash

Plugins/Experimental/ProceduralVegetationEditor/Source/ProceduralVegetationEditor/Private/Tests/ScenarioTests/PVTestScenario.h, строка 37 · function

```
uint32 GetTypeHash(const FPVPinResultKey & InKey)
```

Возвращает результат GetTypeHash с аргументами InKey.PinPath. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 37–40

```
39 Возвращает GetTypeHash(InKey.PinPath)
```

<a id="sym-313811"></a>

## FPVPinResultKey::operator ==

Plugins/Experimental/ProceduralVegetationEditor/Source/ProceduralVegetationEditor/Private/Tests/ScenarioTests/PVTestScenario.h, строка 42 · function

```
bool FPVPinResultKey::operator ==(const FPVPinResultKey & Other) const
```

Результат определяет оператор == для левого операнда PinPath и правого операнда Other.PinPath.

AST · строки 42–45

```
44 Возвращает PinPath == Other.PinPath
```

<a id="sym-313812"></a>

## UPVTestScenario::RegenerateResults

Plugins/Experimental/ProceduralVegetationEditor/Source/ProceduralVegetationEditor/Private/Tests/ScenarioTests/PVTestScenario.h, строка 64 · prototype

```
void UPVTestScenario::RegenerateResults()
```

[Разбор связанной реализации](symbols-0314.md#sym-313804)

<a id="sym-313813"></a>

## UPVTestScenario::IsEditorOnly

Plugins/Experimental/ProceduralVegetationEditor/Source/ProceduralVegetationEditor/Private/Tests/ScenarioTests/PVTestScenario.h, строка 66 · function

```
bool UPVTestScenario::IsEditorOnly() const
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 66–69

```
68 Возвращает true
```

<a id="sym-313814"></a>

## PV::Tools::FManualEditAttributes::InitializeFromCollection

Plugins/Experimental/ProceduralVegetationEditor/Source/ProceduralVegetationEditor/Private/Tools/Helpers/PVManualEditToolHelpers.cpp, строка 22 · function

```
bool PV::Tools::FManualEditAttributes::InitializeFromCollection(const FManagedArrayCollection & InCollection)
```

AST · строки 22–33

```
24 Записывает в PointPosition значение FPointPositionAttribute::FindAttribute(InCollection)
25 Записывает в PointScale значение FPointScaleAttribute::FindAttribute(InCollection)
26 Записывает в PointLengthFromRoot значение FPointLengthFromRootAttribute::FindAttribute(InCollection)
27 Записывает в PointBudNumber значение FPointBudNumberAttribute::FindAttribute(InCollection)
28 Записывает в BranchPoints значение FBranchPointsAttribute::FindAttribute(InCollection)
29 Записывает в BranchNumber значение FBranchNumberAttribute::FindAttribute(InCollection)
30 Записывает в BranchChildren значение FBranchChildrenAttribute::FindAttribute(InCollection)
31 Записывает в BranchParents значение FBranchParentNumberAttribute::FindAttribute(InCollection)
32 Возвращает IsValid()
```

<a id="sym-313815"></a>

## PV::Tools::FManualEditAttributes::IsValid

Plugins/Experimental/ProceduralVegetationEditor/Source/ProceduralVegetationEditor/Private/Tools/Helpers/PVManualEditToolHelpers.cpp, строка 35 · function

```
bool PV::Tools::FManualEditAttributes::IsValid() const
```

AST · строки 35–45

```
37 Возвращает PointPosition.IsValid() && PointScale.IsValid() && PointLengthFromRoot.IsValid() && PointBudNumber.IsValid() && BranchPoints.IsValid() && BranchNumber.IsValid() && BranchChildren.IsValid() && BranchParents.IsValid()
```

<a id="sym-313816"></a>

## PV::Tools::IsPointRemoved

Plugins/Experimental/ProceduralVegetationEditor/Source/ProceduralVegetationEditor/Private/Tools/Helpers/PVManualEditToolHelpers.cpp, строка 47 · function

```
bool PV::Tools::IsPointRemoved(const FPointBudNumberAttributeConstView & PointBudNumberAttribute,const TArray<bool> & RemovedPoints,const int32 PointIndex)
```

AST · строки 47–55

```
53 Объявляет — const int32 BudNumber = PointBudNumberAttribute[PointIndex];
54 Возвращает RemovedPoints.IsValidIndex(BudNumber) && RemovedPoints[BudNumber]
```

<a id="sym-313817"></a>

## PV::Tools::GetBranchImmediateChildren

Plugins/Experimental/ProceduralVegetationEditor/Source/ProceduralVegetationEditor/Private/Tools/Helpers/PVManualEditToolHelpers.cpp, строка 57 · function

```
TArray<int32> PV::Tools::GetBranchImmediateChildren(const FManualEditAttributes & Attributes,const int32 BranchIndex)
```

AST · строки 57–74

```
62 Объявляет — const int32 ParentBranchNumber = Attributes.BranchNumber[BranchIndex];
63 Возвращает Attributes.BranchChildren[BranchIndex].FilterByPredicate( [&](const int32 Child) { const int32 ChildIndex = Attributes.BranchNumber.Find(Child); if (ChildIndex != INDEX_NONE && Attributes.BranchParents[ChildIndex] == ParentBranchNumber) { return true; } return false; } )
```

<a id="sym-313818"></a>

## PV::Tools::GetBranchImmediateChildren::__anonb9abd7a50102

Plugins/Experimental/ProceduralVegetationEditor/Source/ProceduralVegetationEditor/Private/Tools/Helpers/PVManualEditToolHelpers.cpp, строка 65 · function

```
PV::Tools::GetBranchImmediateChildren::__anonb9abd7a50102(const int32 Child)
```

Лямбда AST · строки 65–72

```
64 Захват лямбды — [&]
66 Объявляет — const int32 ChildIndex = Attributes.BranchNumber.Find(Child);
67 Если (ChildIndex != INDEX_NONE && Attributes.BranchParents[ChildIndex] == ParentBranchNumber)
69   Возвращает true
71 Возвращает false
```

<a id="sym-313819"></a>

## PV::Tools::GetPointWorldPositionAndScale

Plugins/Experimental/ProceduralVegetationEditor/Source/ProceduralVegetationEditor/Private/Tools/Helpers/PVManualEditToolHelpers.cpp, строка 76 · function

```
bool PV::Tools::GetPointWorldPositionAndScale(const FManualEditAttributes & Attributes,const TArray<FVector3f> & Offsets,const int32 BranchIndex,const int32 BranchPointIndex,FVector & OutPosition,float & OutScale)
```

AST · строки 76–97

```
85 Объявляет — const TArray<int32>& BranchPoints = Attributes.BranchPoints[BranchIndex];
86 Если (!BranchPoints.IsValidIndex(BranchPointIndex))
88   Возвращает false
91 Объявляет — const int32 PointIndex = BranchPoints[BranchPointIndex];
92 Объявляет — const int32 BudNumber = Attributes.PointBudNumber[PointIndex];
93 Объявляет — const FVector3f Offset = Offsets.IsValidIndex(BudNumber) ? Offsets[BudNumber] : FVector3f::ZeroVector;
94 Записывает в OutPosition значение FVector(Attributes.PointPosition[PointIndex] + Offset)
95 Записывает в OutScale значение Attributes.PointScale[PointIndex]
96 Возвращает true
```

<a id="sym-313820"></a>

## PV::Tools::DrawPointHighlight

Plugins/Experimental/ProceduralVegetationEditor/Source/ProceduralVegetationEditor/Private/Tools/Helpers/PVManualEditToolHelpers.cpp, строка 99 · function

```
void PV::Tools::DrawPointHighlight(FPrimitiveDrawInterface * PDI,const FVector & Position,const float Scale,const FLinearColor & Color)
```

AST · строки 99–116

```
106 Объявляет — using namespace PV::EditorCommon;
107 Вызывает DrawWireSphere( PDI, Position, Color, FMath::Max(PointMinScale, Scale) * HighlightPointScaleBias, PointHighlightNumSides, HighlightPointDepthPriority, HighlightLineThickness )
```

<a id="sym-313821"></a>

## PV::Tools::DrawEdgeHighlight

Plugins/Experimental/ProceduralVegetationEditor/Source/ProceduralVegetationEditor/Private/Tools/Helpers/PVManualEditToolHelpers.cpp, строка 118 · function

```
void PV::Tools::DrawEdgeHighlight(FPrimitiveDrawInterface * PDI,const FVector & PosA,const FVector & PosB,const float RadiusA,const float RadiusB,const FLinearColor & Color)
```

AST · строки 118–157

```
125 Объявляет — using namespace PV::EditorCommon;
127 Объявляет — const FVector Dir = (PosB - PosA).GetSafeNormal();
128 Если (Dir.IsZero())
130   Завершает вызов без значения
133 Объявляет — FVector AxisX, AxisY;
134 Вызывает Dir.FindBestAxisVectors(AxisX, AxisY)
136 Цикл — for (int32 Index = 0; Index < EdgeCylinderNumSides; ++Index)
138   Объявляет — const double Angle = UE_DOUBLE_TWO_PI * static_cast<double>(Index) / static_cast<double>(EdgeCylinderNumSides);
139   Объявляет — const FVector Radial = (FMath::Cos(Angle) * AxisX + FMath::Sin(Angle) * AxisY) * HighlightEdgeScaleBias;
140   Объявляет — const FVector Bot = PosA + RadiusA * Radial;
141   Объявляет — const FVector Top = PosB + RadiusB * Radial;
142   Вызывает PDI->DrawLine(Bot, Top, Color, HighlightEdgeDepthPriority, HighlightLineThickness)
145 Вызывает DrawCircle( PDI, PosA, AxisX, AxisY, Color, RadiusA * HighlightEdgeScaleBias, EdgeCylinderNumSides, HighlightEdgeDepthPriority, HighlightLineThickness )
151 Вызывает DrawCircle( PDI, PosB, AxisX, AxisY, Color, RadiusB * HighlightEdgeScaleBias, EdgeCylinderNumSides, HighlightEdgeDepthPriority, HighlightLineThickness )
```

<a id="sym-313822"></a>

## PV::Tools::GetPointIndexFromHitProxy

Plugins/Experimental/ProceduralVegetationEditor/Source/ProceduralVegetationEditor/Private/Tools/Helpers/PVManualEditToolHelpers.cpp, строка 159 · function

```
int32 PV::Tools::GetPointIndexFromHitProxy(HHitProxy * InProxy)
```

AST · строки 159–166

```
161 Если (const HInstancedStaticMeshInstance* InstanceProxy = HitProxyCast<HInstancedStaticMeshInstance>(InProxy))
163   Возвращает InstanceProxy->InstanceIndex
165 Возвращает INDEX_NONE
```

<a id="sym-313823"></a>

## PV::Tools::GetVisualizerComponentFromHitProxy

Plugins/Experimental/ProceduralVegetationEditor/Source/ProceduralVegetationEditor/Private/Tools/Helpers/PVManualEditToolHelpers.cpp, строка 168 · function

```
UPVSkeletonVisualizerComponent * PV::Tools::GetVisualizerComponentFromHitProxy(HHitProxy * InProxy)
```

AST · строки 168–175

```
170 Если (const HActor* ActorHitProxy = HitProxyCast<HActor>(InProxy))
172   Возвращает Cast<UPVSkeletonVisualizerComponent>(ActorHitProxy->PrimComponent.GetOuter())
174 Возвращает nullptr
```

<a id="sym-313824"></a>

## PV::Tools::FindBranchSelectionFromRay

Plugins/Experimental/ProceduralVegetationEditor/Source/ProceduralVegetationEditor/Private/Tools/Helpers/PVManualEditToolHelpers.cpp, строка 177 · function

```
bool PV::Tools::FindBranchSelectionFromRay(const UPVSkeletonVisualizerComponent * VisualizerComponent,const FRay & WorldRay,int32 & OutBranchIndex,int32 & OutBranchPointIndex)
```

AST · строки 177–224

```
184 Вызывает check(VisualizerComponent)
186 Записывает в OutBranchIndex значение INDEX_NONE
187 Записывает в OutBranchPointIndex значение INDEX_NONE
189 Объявляет — const UE::Geometry::FDynamicMeshAABBTree3& MeshOctree = VisualizerComponent->GetDynamicMeshOctree();
190 Объявляет — const int HitTID = MeshOctree.FindNearestHitTriangle(WorldRay, {});
191 Если (HitTID == IndexConstants::InvalidID)
193   Возвращает false
196 Объявляет — const TObjectPtr<UDynamicMeshComponent> DynamicMeshComponent = VisualizerComponent->GetDynamicMeshComponent();
197 Объявляет — const FDynamicMesh3* DynamicMesh = DynamicMeshComponent->GetMesh();
199 Если (!DynamicMesh->IsTriangle(HitTID))
201   Возвращает false
204 Объявляет — const PV::TDynamicMeshVertexAttributeExt<int32>* BranchAttr = PV::EditorCommon::BranchIndexAttribute.GetAttribute(*DynamicMesh);
205 Объявляет — const PV::TDynamicMeshVertexAttributeExt<int32>* BranchPointAttr = PV::EditorCommon::BranchPointIndexAttribute.GetAttribute(*DynamicMesh);
206 Если (!BranchAttr || !BranchPointAttr)
208   Возвращает false
211 Объявляет — const UE::Geometry::FIndex3i Tri = DynamicMesh->GetTriangle(HitTID);
215 Записывает в OutBranchIndex значение BranchAttr->GetValue(Tri.A)
216 Записывает в OutBranchPointIndex значение BranchPointAttr->GetValue(Tri.A)
218 Если (OutBranchIndex != INDEX_NONE && OutBranchPointIndex != INDEX_NONE)
220   Возвращает true
223 Возвращает false
```

<a id="sym-313825"></a>

## PV::Tools::FManualEditAttributes::InitializeFromCollection

Plugins/Experimental/ProceduralVegetationEditor/Source/ProceduralVegetationEditor/Private/Tools/Helpers/PVManualEditToolHelpers.h, строка 42 · prototype

```
bool PV::Tools::FManualEditAttributes::InitializeFromCollection(const FManagedArrayCollection & InCollection)
```

[Разбор связанной реализации](symbols-0314.md#sym-313814)

<a id="sym-313826"></a>

## PV::Tools::FManualEditAttributes::IsValid

Plugins/Experimental/ProceduralVegetationEditor/Source/ProceduralVegetationEditor/Private/Tools/Helpers/PVManualEditToolHelpers.h, строка 44 · prototype

```
bool PV::Tools::FManualEditAttributes::IsValid() const
```

[Разбор связанной реализации](symbols-0314.md#sym-313815)

<a id="sym-313827"></a>

## PV::Tools::IsPointRemoved

Plugins/Experimental/ProceduralVegetationEditor/Source/ProceduralVegetationEditor/Private/Tools/Helpers/PVManualEditToolHelpers.h, строка 48 · prototype

```
bool PV::Tools::IsPointRemoved(const FPointBudNumberAttributeConstView & PointBudNumberAttribute,const TArray<bool> & RemovedPoints,int32 PointIndex)
```

[Разбор связанной реализации](symbols-0314.md#sym-313816)

Комментарий исходника

```
Returns true if PointIndex's BudNumber maps to a "removed" entry in RemovedPoints.
```

<a id="sym-313828"></a>

## PV::Tools::GetBranchImmediateChildren

Plugins/Experimental/ProceduralVegetationEditor/Source/ProceduralVegetationEditor/Private/Tools/Helpers/PVManualEditToolHelpers.h, строка 54 · prototype

```
TArray<int32> PV::Tools::GetBranchImmediateChildren(const FManualEditAttributes & Attributes,const int32 BranchIndex)
```

[Разбор связанной реализации](symbols-0314.md#sym-313817)

<a id="sym-313829"></a>

## PV::Tools::GetPointWorldPositionAndScale

Plugins/Experimental/ProceduralVegetationEditor/Source/ProceduralVegetationEditor/Private/Tools/Helpers/PVManualEditToolHelpers.h, строка 58 · prototype

```
bool PV::Tools::GetPointWorldPositionAndScale(const FManualEditAttributes & Attributes,const TArray<FVector3f> & Offsets,const int32 BranchIndex,const int32 BranchPointIndex,FVector & OutPosition,float & OutScale)
```

[Разбор связанной реализации](symbols-0314.md#sym-313819)

Комментарий исходника

```
Compute world-space position and per-point scale for a (BranchIndex, BranchPointIndex). Returns false on any
invalid input (collection invalid, branch out of range, point index out of range, etc.).
```

<a id="sym-313830"></a>

## PV::Tools::DrawPointHighlight

Plugins/Experimental/ProceduralVegetationEditor/Source/ProceduralVegetationEditor/Private/Tools/Helpers/PVManualEditToolHelpers.h, строка 68 · prototype

```
void PV::Tools::DrawPointHighlight(FPrimitiveDrawInterface * PDI,const FVector & Position,float Scale,const FLinearColor & Color)
```

[Разбор связанной реализации](symbols-0314.md#sym-313820)

Комментарий исходника

```
Wireframe sphere drawn slightly larger than the mesh sphere so it visually wraps it.
```

<a id="sym-313831"></a>

## PV::Tools::DrawEdgeHighlight

Plugins/Experimental/ProceduralVegetationEditor/Source/ProceduralVegetationEditor/Private/Tools/Helpers/PVManualEditToolHelpers.h, строка 77 · prototype

```
void PV::Tools::DrawEdgeHighlight(FPrimitiveDrawInterface * PDI,const FVector & PosA,const FVector & PosB,float RadiusA,float RadiusB,const FLinearColor & Color)
```

[Разбор связанной реализации](symbols-0314.md#sym-313821)

Комментарий исходника

```
Six PDI lines along the longitudinal ridges of the tapered cylinder built by AppendTaperedCylinder,
plus two end-cap circles. Tessellation matches PV::EditorCommon::EdgeCylinderNumSides.
```

<a id="sym-313832"></a>

## PV::Tools::GetPointIndexFromHitProxy

Plugins/Experimental/ProceduralVegetationEditor/Source/ProceduralVegetationEditor/Private/Tools/Helpers/PVManualEditToolHelpers.h, строка 84 · prototype

```
int32 PV::Tools::GetPointIndexFromHitProxy(HHitProxy * InProxy)
```

[Разбор связанной реализации](symbols-0314.md#sym-313822)

<a id="sym-313833"></a>

## PV::Tools::GetVisualizerComponentFromHitProxy

Plugins/Experimental/ProceduralVegetationEditor/Source/ProceduralVegetationEditor/Private/Tools/Helpers/PVManualEditToolHelpers.h, строка 86 · prototype

```
UPVSkeletonVisualizerComponent * PV::Tools::GetVisualizerComponentFromHitProxy(HHitProxy * InProxy)
```

[Разбор связанной реализации](symbols-0314.md#sym-313823)

<a id="sym-313834"></a>

## PV::Tools::FindBranchSelectionFromRay

Plugins/Experimental/ProceduralVegetationEditor/Source/ProceduralVegetationEditor/Private/Tools/Helpers/PVManualEditToolHelpers.h, строка 88 · prototype

```
bool PV::Tools::FindBranchSelectionFromRay(const UPVSkeletonVisualizerComponent * VisualizerComponent,const FRay & WorldRay,int32 & OutBranchIndex,int32 & OutBranchPointIndex)
```

[Разбор связанной реализации](symbols-0314.md#sym-313824)

<a id="sym-313835"></a>

## __anon6eb98e780111::GetParentPointOnParentBranch

Plugins/Experimental/ProceduralVegetationEditor/Source/ProceduralVegetationEditor/Private/Tools/Helpers/PVSkeletonPointsSelection.cpp, строка 14 · function

```
TPair<int32,int32> __anon6eb98e780111::GetParentPointOnParentBranch(const PV::Facades::FPointFacade & PointFacade,const PV::Facades::FBranchFacade & BranchFacade,const int32 BranchIndex)
```

AST · строки 14–37

```
19 Объявляет — const int32 RootPointIndex = BranchFacade.GetRootPoint(BranchIndex);
20 Если (RootPointIndex != INDEX_NONE)
22   Объявляет — const float PointLFR = PointFacade.GetLengthFromRoot(RootPointIndex);
23   Объявляет — const int32 ParentBranchIndex = BranchFacade.GetParentBranchIndex(BranchIndex);
24   Если (ParentBranchIndex != INDEX_NONE)
26     Объявляет — const TArray<int32>& ParentBranchPoints = BranchFacade.GetPoints(ParentBranchIndex);
27     Цикл — for (int32 BranchPointIndex = 0; BranchPointIndex < ParentBranchPoints.Num(); BranchPointIndex++)
29       Если (PointFacade.GetLengthFromRoot(ParentBranchPoints[BranchPointIndex]) >= PointLFR)
31         Возвращает {ParentBranchIndex, BranchPointIndex}
36 Возвращает {INDEX_NONE, INDEX_NONE}
```

<a id="sym-313836"></a>

## __anon6eb98e780111::GetChildPointsAtSegment

Plugins/Experimental/ProceduralVegetationEditor/Source/ProceduralVegetationEditor/Private/Tools/Helpers/PVSkeletonPointsSelection.cpp, строка 41 · function

```
TArray<TPair<int32,int32>> __anon6eb98e780111::GetChildPointsAtSegment(const PV::Facades::FPointFacade & PointFacade,const PV::Facades::FBranchFacade & BranchFacade,const int32 BranchIndex,const int32 BranchPointIndex,const TArray<int32> & ImmediateChildBranches)
```

AST · строки 41–74

```
48 Объявляет — const TArray<int32>& BranchPoints = BranchFacade.GetPoints(BranchIndex);
50 Объявляет — const float PointLFR = PointFacade.GetLengthFromRoot(BranchPoints[BranchPointIndex]);
51 Объявляет — const float NextPointLFR = BranchPoints.IsValidIndex(BranchPointIndex + 1) ? PointFacade.GetLengthFromRoot(BranchPoints[BranchPointIndex + 1]) : UE_MAX_FLT;
55 Объявляет — TArray<TPair<int32, int32>> ChildPoints;
56 Перебор — for (int32 ChildBranch : ImmediateChildBranches)
58   Объявляет — const int32 ChildBranchIndex = BranchFacade.GetBranchNumbers().Find(ChildBranch);
59   Если (ChildBranchIndex != INDEX_NONE)
61     Объявляет — const int32 ChildBranchRootPointIndex = BranchFacade.GetRootPoint(ChildBranchIndex);
62     Если (ChildBranchRootPointIndex != INDEX_NONE)
64       Объявляет — const float ChildLFR = PointFacade.GetLengthFromRoot(ChildBranchRootPointIndex);
65       Если (ChildLFR >= PointLFR && ChildLFR < NextPointLFR)
67         Вызывает ChildPoints.Emplace(ChildBranchIndex, 0)
73 Возвращает ChildPoints
```

<a id="sym-313837"></a>

## FSkeletonPointsSelection::FSkeletonPointsSelection

Plugins/Experimental/ProceduralVegetationEditor/Source/ProceduralVegetationEditor/Private/Tools/Helpers/PVSkeletonPointsSelection.cpp, строка 77 · function

```
FSkeletonPointsSelection::FSkeletonPointsSelection(const FManagedArrayCollection * const InCollection)
```

AST · строки 77–81

```
78 Инициализирует — : Collection(InCollection)
80 Вызывает check(Collection)
```

<a id="sym-313838"></a>

## FSkeletonPointsSelection::SelectPoint

Plugins/Experimental/ProceduralVegetationEditor/Source/ProceduralVegetationEditor/Private/Tools/Helpers/PVSkeletonPointsSelection.cpp, строка 83 · function

```
void FSkeletonPointsSelection::SelectPoint(const int32 InBranchIndex,const int32 InBranchPointIndex)
```

AST · строки 83–91

```
85 Записывает в PrimarySelectedPoint.BranchIndex значение InBranchIndex
86 Записывает в PrimarySelectedPoint.BranchPointIndex значение InBranchPointIndex
87 Записывает в PrimarySelectedPoint.Weight значение 1.0f
88 Записывает в PrimarySelectedPoint.NeighbourIndex значение 0
90 Вызывает SelectedPoints.Empty()
```

<a id="sym-313839"></a>

## FSkeletonPointsSelection::ExtendSelection

Plugins/Experimental/ProceduralVegetationEditor/Source/ProceduralVegetationEditor/Private/Tools/Helpers/PVSkeletonPointsSelection.cpp, строка 93 · function

```
void FSkeletonPointsSelection::ExtendSelection(const ESkeletonSelectionMode SelectionMode,const float ExtensionLimit,const TArray<FVector3f> & Offsets,const EPointSelectionSmoothnessMethod SmoothnessMethod)
```

AST · строки 93–132

```
100 Вызывает check(Collection)
102 Объявляет — const PV::Facades::FPointFacade PointFacade(*Collection);
103 Объявляет — const PV::Facades::FBranchFacade BranchFacade(*Collection);
104 Если (!PointFacade.IsValid() || !BranchFacade.IsValid())
106   Завершает вызов без значения
109 Вызывает SelectedPoints.Empty()
110 Записывает в PrimarySelectedPoint.Weight значение 0.0f
111 Вызывает SelectedPoints.Add(PrimarySelectedPoint)
113 Выбор ветви — switch (SelectionMode)
115   Ветка ESkeletonSelectionMode::SelectByNeighbours
116     Вызывает ExtendSelectionByNeighbours(PointFacade, BranchFacade, ExtensionLimit)
117     Выходит из ближайшего цикла или switch — break;
119   Ветка ESkeletonSelectionMode::SelectByTreeDistance
120     Вызывает ExtendSelectionByTreeDistance(PointFacade, BranchFacade, Offsets, ExtensionLimit)
121     Выходит из ближайшего цикла или switch — break;
123   Ветка ESkeletonSelectionMode::SelectByEuclideanDistance
124     Вызывает ExtendSelectionByEuclideanDistance(PointFacade, BranchFacade, Offsets, ExtensionLimit)
125     Выходит из ближайшего цикла или switch — break;
127   Ветка default
128     Выходит из ближайшего цикла или switch — break;
131 Вызывает ApplySelectionWeights(SelectionMode, ExtensionLimit, SmoothnessMethod)
```

<a id="sym-313840"></a>

## FSkeletonPointsSelection::ExtendSelectionByNeighbours

Plugins/Experimental/ProceduralVegetationEditor/Source/ProceduralVegetationEditor/Private/Tools/Helpers/PVSkeletonPointsSelection.cpp, строка 134 · function

```
void FSkeletonPointsSelection::ExtendSelectionByNeighbours(const PV::Facades::FPointFacade & PointFacade,const PV::Facades::FBranchFacade & BranchFacade,const float ExtensionLimit)
```

AST · строки 134–186

```
139 Объявляет — int32 CurrentNeighbour = 0;
140 Объявляет — const int32 MaxNeighbours = static_cast<int32>(ExtensionLimit);
141 Цикл с условием — while (CurrentNeighbour <= MaxNeighbours)
143   Цикл — for (int32 SelectedPointIndex = 0; SelectedPointIndex < SelectedPoints.Num(); SelectedPointIndex++)
145     Объявляет — const FSelectedPoint& SelectedPoint = SelectedPoints[SelectedPointIndex];
146     Если (SelectedPoint.NeighbourIndex != CurrentNeighbour)
148       Переходит к следующей итерации — continue;
151     Если (SelectedPoint.BranchPointIndex == 0)
153       Объявляет — const auto [ParentBranchIndex, ParentBranchPointIndex] = GetParentPointOnParentBranch(PointFacade, BranchFacade, SelectedPoint.BranchIndex);
154       Если (ParentBranchIndex != INDEX_NONE && ParentBranchPointIndex != INDEX_NONE)
156         Вызывает SelectedPoints.AddUnique({ParentBranchIndex, ParentBranchPointIndex, 0.0f, CurrentNeighbour})
159     Объявляет — const TArray<TPair<int32, int32>> ChildPoints = GetChildPointsAtSegment( PointFacade, BranchFacade, SelectedPoint.BranchIndex, SelectedPoint.BranchPointIndex, BranchFacade.GetImmediateChildren(SelectedPoint.BranchIndex) );
165     Перебор — for (const auto [ChildBranchIndex, ChildBranchPointIndex] : ChildPoints)
167       Вызывает SelectedPoints.AddUnique({ChildBranchIndex, ChildBranchPointIndex, 0.0f, CurrentNeighbour})
170     Если (CurrentNeighbour < static_cast<int32>(ExtensionLimit))
172       Объявляет — const TArray<int32>& BranchPoints = BranchFacade.GetPoints(SelectedPoint.BranchIndex);
173       Если (BranchPoints.IsValidIndex(SelectedPoint.BranchPointIndex - 1))
175         Вызывает SelectedPoints.AddUnique({SelectedPoint.BranchIndex, SelectedPoint.BranchPointIndex - 1, 0.0f, CurrentNeighbour + 1})
177       Если (BranchPoints.IsValidIndex(SelectedPoint.BranchPointIndex + 1))
179         Вызывает SelectedPoints.AddUnique({SelectedPoint.BranchIndex, SelectedPoint.BranchPointIndex + 1, 0.0f, CurrentNeighbour + 1})
184   Операция — ++CurrentNeighbour
```

<a id="sym-313841"></a>

## FSkeletonPointsSelection::ExtendSelectionByTreeDistance

Plugins/Experimental/ProceduralVegetationEditor/Source/ProceduralVegetationEditor/Private/Tools/Helpers/PVSkeletonPointsSelection.cpp, строка 188 · function

```
void FSkeletonPointsSelection::ExtendSelectionByTreeDistance(const PV::Facades::FPointFacade & PointFacade,const PV::Facades::FBranchFacade & BranchFacade,const TArray<FVector3f> & Offsets,const float ExtensionLimit)
```

AST · строки 188–263

```
194 Объявляет — int32 CurrentNeighbour = 0;
195 Объявляет — bool bPointAdded = true;
196 Цикл с условием — while (bPointAdded)
198   Записывает в bPointAdded значение false
199   Цикл — for (int32 SelectedPointIndex = 0; SelectedPointIndex < SelectedPoints.Num(); SelectedPointIndex++)
201     Объявляет — const FSelectedPoint& SelectedPoint = SelectedPoints[SelectedPointIndex];
202     Если (SelectedPoint.NeighbourIndex != CurrentNeighbour)
204       Переходит к следующей итерации — continue;
207     Если (SelectedPoint.BranchPointIndex == 0)
209       Объявляет — const auto [ParentBranchIndex, ParentBranchPointIndex] = GetParentPointOnParentBranch(PointFacade, BranchFacade, SelectedPoint.BranchIndex);
210       Если (ParentBranchIndex != INDEX_NONE && ParentBranchPointIndex != INDEX_NONE)
212         Вызывает SelectedPoints.AddUnique({ParentBranchIndex, ParentBranchPointIndex, SelectedPoint.Weight, CurrentNeighbour})
215     Объявляет — const TArray<TPair<int32, int32>> ChildPoints = GetChildPointsAtSegment( PointFacade, BranchFacade, SelectedPoint.BranchIndex, SelectedPoint.BranchPointIndex, BranchFacade.GetImmediateChildren(SelectedPoint.BranchIndex) );
221     Перебор — for (const auto [ChildBranchIndex, ChildBranchPointIndex] : ChildPoints)
223       Вызывает SelectedPoints.AddUnique({ChildBranchIndex, ChildBranchPointIndex, SelectedPoint.Weight, CurrentNeighbour})
226     Объявляет — const TArray<int32>& BranchPoints = BranchFacade.GetPoints(SelectedPoint.BranchIndex);
227     Объявляет — const int32 SelectedIndex = BranchPoints[SelectedPoint.BranchPointIndex];
228     Объявляет — const int32 SelectedBudNumber = PointFacade.GetBudNumber(SelectedIndex);
229     Объявляет — const FVector3f SelectedPointPosition = PointFacade.GetPosition(SelectedIndex) + Offsets[SelectedBudNumber];
231     Если (BranchPoints.IsValidIndex(SelectedPoint.BranchPointIndex - 1))
233       Объявляет — const int32 PointIndex = BranchPoints[SelectedPoint.BranchPointIndex - 1];
234       Объявляет — const int32 PointBudNumber = PointFacade.GetBudNumber(PointIndex);
235       Объявляет — const FVector3f PointPosition = PointFacade.GetPosition(PointIndex) + Offsets[PointBudNumber];
236       Объявляет — const float PointDistance = SelectedPoint.Weight + FVector3f::Distance(SelectedPointPosition, PointPosition);
237       Если (PointDistance < ExtensionLimit)
239         Вызывает SelectedPoints.AddUnique({ SelectedPoint.BranchIndex, SelectedPoint.BranchPointIndex - 1, PointDistance, CurrentNeighbour + 1 })
242         Записывает в bPointAdded значение true
245     Если (BranchPoints.IsValidIndex(SelectedPoint.BranchPointIndex + 1))
247       Объявляет — const int32 PointIndex = BranchPoints[SelectedPoint.BranchPointIndex + 1];
248       Объявляет — const int32 PointBudNumber = PointFacade.GetBudNumber(PointIndex);
249       Объявляет — const FVector3f PointPosition = PointFacade.GetPosition(PointIndex) + Offsets[PointBudNumber];
250       Объявляет — const float PointDistance = SelectedPoint.Weight + FVector3f::Distance(SelectedPointPosition, PointPosition);
251       Если (PointDistance < ExtensionLimit)
253         Вызывает SelectedPoints.AddUnique({ SelectedPoint.BranchIndex, SelectedPoint.BranchPointIndex + 1, PointDistance, CurrentNeighbour + 1 })
256         Записывает в bPointAdded значение true
261   Операция — ++CurrentNeighbour
```

<a id="sym-313842"></a>

## FSkeletonPointsSelection::ExtendSelectionByEuclideanDistance

Plugins/Experimental/ProceduralVegetationEditor/Source/ProceduralVegetationEditor/Private/Tools/Helpers/PVSkeletonPointsSelection.cpp, строка 265 · function

```
void FSkeletonPointsSelection::ExtendSelectionByEuclideanDistance(const PV::Facades::FPointFacade & PointFacade,const PV::Facades::FBranchFacade & BranchFacade,const TArray<FVector3f> & Offsets,const float ExtensionLimit)
```

AST · строки 265–302

```
272 Объявляет — const TArray<int32>& PrimaryBranchPoints = BranchFacade.GetPoints(PrimarySelectedPoint.BranchIndex);
273 Объявляет — const int32 PrimaryPointIndex = PrimaryBranchPoints[PrimarySelectedPoint.BranchPointIndex];
274 Объявляет — const int32 PrimaryBudNumber = PointFacade.GetBudNumber(PrimaryPointIndex);
275 Объявляет — const FVector3f PrimaryPointPosition = PointFacade.GetPosition(PrimaryPointIndex) + Offsets[PrimaryBudNumber];
278 Цикл — for (int32 BranchIndex = 0; BranchIndex < BranchFacade.GetElementCount(); BranchIndex++)
280   Объявляет — const TArray<int32>& BranchPoints = BranchFacade.GetPoints(BranchIndex);
281   Цикл — for (int32 BranchPointIndex = 0; BranchPointIndex < BranchPoints.Num(); BranchPointIndex++)
284     Если (BranchIndex == PrimarySelectedPoint.BranchIndex && BranchPointIndex == PrimarySelectedPoint.BranchPointIndex)
286       Переходит к следующей итерации — continue;
289     Объявляет — const int32 PointIndex = BranchPoints[BranchPointIndex];
290     Объявляет — const int32 PointBudNumber = PointFacade.GetBudNumber(PointIndex);
291     Объявляет — const FVector3f PointPosition = PointFacade.GetPosition(PointIndex) + Offsets[PointBudNumber];
294     Объявляет — const float PointDistance = FVector3f::Distance(PrimaryPointPosition, PointPosition);
296     Если (PointDistance <= ExtensionLimit)
298       Вызывает SelectedPoints.Add({BranchIndex, BranchPointIndex, PointDistance, 0})
```

<a id="sym-313843"></a>

## FSkeletonPointsSelection::ApplySelectionWeights

Plugins/Experimental/ProceduralVegetationEditor/Source/ProceduralVegetationEditor/Private/Tools/Helpers/PVSkeletonPointsSelection.cpp, строка 304 · function

```
void FSkeletonPointsSelection::ApplySelectionWeights(const ESkeletonSelectionMode SelectionMode,const float ExtensionLimit,const EPointSelectionSmoothnessMethod SmoothnessMethod)
```

AST · строки 304–341

```
310 Выбор ветви — switch (SelectionMode)
312   Ветка ESkeletonSelectionMode::SelectByNeighbours
314     Объявляет — const float MaxNeighbours = static_cast<int32>(ExtensionLimit) + 1;
315     Перебор — for (FSelectedPoint& SelectedPoint : SelectedPoints)
317       Записывает в SelectedPoint.Weight значение GetWeightBySelectedSmoothness( (MaxNeighbours - SelectedPoint.NeighbourIndex) / MaxNeighbours, SmoothnessMethod )
323     Выходит из ближайшего цикла или switch — break;
325   Ветка ESkeletonSelectionMode::SelectByTreeDistance
326   Ветка ESkeletonSelectionMode::SelectByEuclideanDistance
328     Перебор — for (FSelectedPoint& SelectedPoint : SelectedPoints)
330       Записывает в SelectedPoint.Weight значение GetWeightBySelectedSmoothness( 1.0f - (ExtensionLimit != 0.0f ? SelectedPoint.Weight / ExtensionLimit : 0.0f), SmoothnessMethod )
336     Выходит из ближайшего цикла или switch — break;
338   Ветка default
339     Выходит из ближайшего цикла или switch — break;
```

<a id="sym-313844"></a>

## FSkeletonPointsSelection::ClearSelection

Plugins/Experimental/ProceduralVegetationEditor/Source/ProceduralVegetationEditor/Private/Tools/Helpers/PVSkeletonPointsSelection.cpp, строка 343 · function

```
void FSkeletonPointsSelection::ClearSelection()
```

AST · строки 343–347

```
345 Вызывает SelectedPoints.Empty()
346 Записывает в PrimarySelectedPoint значение FSelectedPoint()
```

<a id="sym-313845"></a>

## FSkeletonPointsSelection::HasSelection

Plugins/Experimental/ProceduralVegetationEditor/Source/ProceduralVegetationEditor/Private/Tools/Helpers/PVSkeletonPointsSelection.cpp, строка 349 · function

```
bool FSkeletonPointsSelection::HasSelection() const
```

AST · строки 349–352

```
351 Возвращает PrimarySelectedPoint.BranchIndex != INDEX_NONE && PrimarySelectedPoint.BranchPointIndex != INDEX_NONE
```

<a id="sym-313846"></a>

## FSkeletonPointsSelection::GetWeightBySelectedSmoothness

Plugins/Experimental/ProceduralVegetationEditor/Source/ProceduralVegetationEditor/Private/Tools/Helpers/PVSkeletonPointsSelection.cpp, строка 354 · function

```
float FSkeletonPointsSelection::GetWeightBySelectedSmoothness(const float Weight,const EPointSelectionSmoothnessMethod SmoothnessMethod) const
```

AST · строки 354–382

```
356 Выбор ветви — switch (SmoothnessMethod)
358   Ветка EPointSelectionSmoothnessMethod::Linear
359     Возвращает Weight
361   Ветка EPointSelectionSmoothnessMethod::Smooth
362     Возвращает Weight * Weight * (3.0f - 2.0f * Weight)
364   Ветка EPointSelectionSmoothnessMethod::Sphere
365     Возвращает FMath::Sqrt(1 - FMath::Square(Weight - 1))
367   Ветка EPointSelectionSmoothnessMethod::Root
368     Возвращает FMath::Sqrt(Weight)
370   Ветка EPointSelectionSmoothnessMethod::Sharp
371     Возвращает FMath::Square(Weight)
373   Ветка EPointSelectionSmoothnessMethod::Sine
374     Возвращает FMath::Sin(Weight * UE_HALF_PI)
376   Ветка EPointSelectionSmoothnessMethod::Constant
377     Возвращает 1.0f
379   Ветка default
380     Возвращает Weight
```

<a id="sym-313847"></a>

## GetTypeHash

Plugins/Experimental/ProceduralVegetationEditor/Source/ProceduralVegetationEditor/Private/Tools/Helpers/PVSkeletonPointsSelection.cpp, строка 384 · function

```
uint32 GetTypeHash(const FSkeletonPointsSelection::FSelectedPoint & InPoint)
```

AST · строки 384–387

```
386 Возвращает static_cast<uint32>(InPoint.BranchIndex ^ InPoint.BranchPointIndex)
```

<a id="sym-313848"></a>

## FSkeletonPointsSelection::FSelectedPoint::operator ==

Plugins/Experimental/ProceduralVegetationEditor/Source/ProceduralVegetationEditor/Private/Tools/Helpers/PVSkeletonPointsSelection.h, строка 31 · function

```
bool FSkeletonPointsSelection::FSelectedPoint::operator ==(const FSelectedPoint & Other) const
```

AST · строки 31–34

```
33 Возвращает BranchIndex == Other.BranchIndex && BranchPointIndex == Other.BranchPointIndex
```

<a id="sym-313849"></a>

## FSkeletonPointsSelection::FSkeletonPointsSelection

Plugins/Experimental/ProceduralVegetationEditor/Source/ProceduralVegetationEditor/Private/Tools/Helpers/PVSkeletonPointsSelection.h, строка 37 · prototype

```
FSkeletonPointsSelection::FSkeletonPointsSelection(const FManagedArrayCollection * const InCollection)
```

[Разбор связанной реализации](symbols-0314.md#sym-313837)

<a id="sym-313850"></a>

## FSkeletonPointsSelection::SelectPoint

Plugins/Experimental/ProceduralVegetationEditor/Source/ProceduralVegetationEditor/Private/Tools/Helpers/PVSkeletonPointsSelection.h, строка 39 · prototype

```
void FSkeletonPointsSelection::SelectPoint(int32 InBranchIndex,int32 InBranchPointIndex)
```

[Разбор связанной реализации](symbols-0314.md#sym-313838)

<a id="sym-313851"></a>

## FSkeletonPointsSelection::ExtendSelection

Plugins/Experimental/ProceduralVegetationEditor/Source/ProceduralVegetationEditor/Private/Tools/Helpers/PVSkeletonPointsSelection.h, строка 41 · prototype

```
void FSkeletonPointsSelection::ExtendSelection(ESkeletonSelectionMode SelectionMode,float ExtensionLimit,const TArray<FVector3f> & Offsets,EPointSelectionSmoothnessMethod SmoothnessMethod=EPointSelectionSmoothnessMethod::Linear)
```

[Разбор связанной реализации](symbols-0314.md#sym-313839)

<a id="sym-313852"></a>

## FSkeletonPointsSelection::ApplySelectionWeights

Plugins/Experimental/ProceduralVegetationEditor/Source/ProceduralVegetationEditor/Private/Tools/Helpers/PVSkeletonPointsSelection.h, строка 48 · prototype

```
void FSkeletonPointsSelection::ApplySelectionWeights(ESkeletonSelectionMode SelectionMode,float ExtensionLimit,EPointSelectionSmoothnessMethod SmoothnessMethod)
```

[Разбор связанной реализации](symbols-0314.md#sym-313843)

<a id="sym-313853"></a>

## FSkeletonPointsSelection::ClearSelection

Plugins/Experimental/ProceduralVegetationEditor/Source/ProceduralVegetationEditor/Private/Tools/Helpers/PVSkeletonPointsSelection.h, строка 54 · prototype

```
void FSkeletonPointsSelection::ClearSelection()
```

[Разбор связанной реализации](symbols-0314.md#sym-313844)

<a id="sym-313854"></a>

## FSkeletonPointsSelection::HasSelection

Plugins/Experimental/ProceduralVegetationEditor/Source/ProceduralVegetationEditor/Private/Tools/Helpers/PVSkeletonPointsSelection.h, строка 56 · prototype

```
bool FSkeletonPointsSelection::HasSelection() const
```

[Разбор связанной реализации](symbols-0314.md#sym-313845)

<a id="sym-313855"></a>

## FSkeletonPointsSelection::GetSelectedBranchIndex

Plugins/Experimental/ProceduralVegetationEditor/Source/ProceduralVegetationEditor/Private/Tools/Helpers/PVSkeletonPointsSelection.h, строка 58 · function

```
int32 FSkeletonPointsSelection::GetSelectedBranchIndex() const
```

AST · строки 58–58

```
58 Возвращает PrimarySelectedPoint.BranchIndex
```

<a id="sym-313856"></a>

## FSkeletonPointsSelection::GetSelectedBranchPointIndex

Plugins/Experimental/ProceduralVegetationEditor/Source/ProceduralVegetationEditor/Private/Tools/Helpers/PVSkeletonPointsSelection.h, строка 59 · function

```
int32 FSkeletonPointsSelection::GetSelectedBranchPointIndex() const
```

AST · строки 59–59

```
59 Возвращает PrimarySelectedPoint.BranchPointIndex
```

<a id="sym-313857"></a>

## FSkeletonPointsSelection::GetPrimarySelected

Plugins/Experimental/ProceduralVegetationEditor/Source/ProceduralVegetationEditor/Private/Tools/Helpers/PVSkeletonPointsSelection.h, строка 61 · function

```
const FSelectedPoint & FSkeletonPointsSelection::GetPrimarySelected() const
```

Границы Ctags · строки 61–61

```
61 Возвращает PrimarySelectedPoint
```

<a id="sym-313858"></a>

## FSkeletonPointsSelection::HasPrimarySelected

Plugins/Experimental/ProceduralVegetationEditor/Source/ProceduralVegetationEditor/Private/Tools/Helpers/PVSkeletonPointsSelection.h, строка 62 · function

```
bool FSkeletonPointsSelection::HasPrimarySelected() const
```

Результат определяет оператор != для левого операнда PrimarySelectedPoint.BranchIndex и правого операнда INDEX_NONE.

AST · строки 62–62

```
62 Возвращает PrimarySelectedPoint.BranchIndex != INDEX_NONE
```

<a id="sym-313859"></a>

## FSkeletonPointsSelection::GetSelectedPoints

Plugins/Experimental/ProceduralVegetationEditor/Source/ProceduralVegetationEditor/Private/Tools/Helpers/PVSkeletonPointsSelection.h, строка 64 · function

```
const TArray<FSelectedPoint> & FSkeletonPointsSelection::GetSelectedPoints() const
```

Границы Ctags · строки 64–64

```
64 Возвращает SelectedPoints
```

<a id="sym-313860"></a>

## FSkeletonPointsSelection::NumSelectedPoints

Plugins/Experimental/ProceduralVegetationEditor/Source/ProceduralVegetationEditor/Private/Tools/Helpers/PVSkeletonPointsSelection.h, строка 65 · function

```
int32 FSkeletonPointsSelection::NumSelectedPoints() const
```

Возвращает результат SelectedPoints.Num без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 65–65

```
65 Возвращает SelectedPoints.Num()
```

<a id="sym-313861"></a>

## FSkeletonPointsSelection::ExtendSelectionByNeighbours

Plugins/Experimental/ProceduralVegetationEditor/Source/ProceduralVegetationEditor/Private/Tools/Helpers/PVSkeletonPointsSelection.h, строка 69 · prototype

```
void FSkeletonPointsSelection::ExtendSelectionByNeighbours(const PV::Facades::FPointFacade & PointFacade,const PV::Facades::FBranchFacade & BranchFacade,float ExtensionLimit)
```

[Разбор связанной реализации](symbols-0314.md#sym-313840)

Комментарий исходника

```
Mode-specific extension helpers, dispatched from ExtendSelection.
```

<a id="sym-313862"></a>

## FSkeletonPointsSelection::ExtendSelectionByTreeDistance

Plugins/Experimental/ProceduralVegetationEditor/Source/ProceduralVegetationEditor/Private/Tools/Helpers/PVSkeletonPointsSelection.h, строка 74 · prototype

```
void FSkeletonPointsSelection::ExtendSelectionByTreeDistance(const PV::Facades::FPointFacade & PointFacade,const PV::Facades::FBranchFacade & BranchFacade,const TArray<FVector3f> & Offsets,float ExtensionLimit)
```

[Разбор связанной реализации](symbols-0314.md#sym-313841)

<a id="sym-313863"></a>

## FSkeletonPointsSelection::ExtendSelectionByEuclideanDistance

Plugins/Experimental/ProceduralVegetationEditor/Source/ProceduralVegetationEditor/Private/Tools/Helpers/PVSkeletonPointsSelection.h, строка 80 · prototype

```
void FSkeletonPointsSelection::ExtendSelectionByEuclideanDistance(const PV::Facades::FPointFacade & PointFacade,const PV::Facades::FBranchFacade & BranchFacade,const TArray<FVector3f> & Offsets,float ExtensionLimit)
```

[Разбор связанной реализации](symbols-0314.md#sym-313842)

<a id="sym-313864"></a>

## FSkeletonPointsSelection::GetWeightBySelectedSmoothness

Plugins/Experimental/ProceduralVegetationEditor/Source/ProceduralVegetationEditor/Private/Tools/Helpers/PVSkeletonPointsSelection.h, строка 86 · prototype

```
float FSkeletonPointsSelection::GetWeightBySelectedSmoothness(float Weight,EPointSelectionSmoothnessMethod SmoothnessMethod=EPointSelectionSmoothnessMethod::Linear) const
```

[Разбор связанной реализации](symbols-0314.md#sym-313846)

<a id="sym-313865"></a>

## GetTypeHash

Plugins/Experimental/ProceduralVegetationEditor/Source/ProceduralVegetationEditor/Private/Tools/Helpers/PVSkeletonPointsSelection.h, строка 97 · prototype

```
uint32 GetTypeHash(const FSkeletonPointsSelection::FSelectedPoint & InPoint)
```

[Разбор связанной реализации](symbols-0314.md#sym-313847)

<a id="sym-313866"></a>

## UPVColliderTransformTool::UPVColliderTransformTool

Plugins/Experimental/ProceduralVegetationEditor/Source/ProceduralVegetationEditor/Private/Tools/NodeTools/PVColliderTransformTool.cpp, строка 23 · function

```
UPVColliderTransformTool::UPVColliderTransformTool()
```

Передаёт управление SetFlags с аргументами RF_Transactional. Сам вызов записан как отдельная инструкция.

AST · строки 23–26

```
25 Вызывает SetFlags(RF_Transactional)
```

<a id="sym-313867"></a>

## UPVColliderTransformTool::Setup

Plugins/Experimental/ProceduralVegetationEditor/Source/ProceduralVegetationEditor/Private/Tools/NodeTools/PVColliderTransformTool.cpp, строка 28 · function

```
void UPVColliderTransformTool::Setup()
```

AST · строки 28–50

```
30 Вызывает Super::Setup()
32 Вызывает SetupColliderPreviews()
34 Объявляет — USingleClickInputBehavior* Behavior = NewObject<USingleClickInputBehavior>(this);
35 Вызывает Behavior->Initialize(this)
36 Вызывает AddInputBehavior(Behavior)
38 Записывает в TransformProxy значение NewObject<UTransformProxy>(this)
40 Записывает в CombinedGizmo значение UE::TransformGizmoUtil::Create3AxisTransformGizmo(GetToolManager(), this)
41 Вызывает CombinedGizmo->SetActiveTarget(TransformProxy, GetToolManager())
42 Вызывает CombinedGizmo->SetVisibility(false)
43 Записывает в CombinedGizmo->ActiveGizmoMode значение EToolContextTransformGizmoMode::Combined
44 Записывает в CombinedGizmo->bUseContextGizmoMode значение false
45 Записывает в CombinedGizmo->bUseContextCoordinateSystem значение false
47 Вызывает TransformProxy->OnBeginTransformEdit.AddUObject(this, &UPVColliderTransformTool::OnGizmoTransformBegin)
48 Вызывает TransformProxy->OnTransformChanged.AddUObject(this, &UPVColliderTransformTool::OnGizmoTransformChanged)
49 Вызывает TransformProxy->OnEndTransformEdit.AddUObject(this, &UPVColliderTransformTool::OnGizmoTransformEnd)
```

<a id="sym-313868"></a>

## UPVColliderTransformTool::Shutdown

Plugins/Experimental/ProceduralVegetationEditor/Source/ProceduralVegetationEditor/Private/Tools/NodeTools/PVColliderTransformTool.cpp, строка 52 · function

```
void UPVColliderTransformTool::Shutdown(EToolShutdownType ShutdownType)
```

AST · строки 52–71

```
54 Если (GEditor->IsTransactionActive())
56   Вызывает GEditor->EndTransaction()
59 Вызывает ClearColliderPreviews()
61 Если (CombinedGizmo)
63   Вызывает CombinedGizmo->ClearActiveTarget()
64   Вызывает CombinedGizmo->Shutdown()
65   Записывает в CombinedGizmo значение nullptr
68 Записывает в TransformProxy значение nullptr
70 Вызывает Super::Shutdown(ShutdownType)
```

<a id="sym-313869"></a>

## UPVColliderTransformTool::OnNodeSettingsChanged

Plugins/Experimental/ProceduralVegetationEditor/Source/ProceduralVegetationEditor/Private/Tools/NodeTools/PVColliderTransformTool.cpp, строка 73 · function

```
void UPVColliderTransformTool::OnNodeSettingsChanged(UPCGSettings * InNodeSettings,EPCGChangeType InChangeType)
```

AST · строки 73–91

```
75 Если (InChangeType == EPCGChangeType::Settings)
77   Вызывает ClearColliderPreviews()
78   Вызывает SetupColliderPreviews()
80   Если (MeshComponents.IsValidIndex(SelectedComponentIndex) && CombinedGizmo && MeshComponents[SelectedComponentIndex])
82     Вызывает CombinedGizmo->SetVisibility(true)
83     Вызывает CombinedGizmo->ReinitializeGizmoTransform(MeshComponents[SelectedComponentIndex]->GetComponentTransform())
85   Иначе
85     Если (CombinedGizmo)
87       Записывает в SelectedComponentIndex значение INDEX_NONE
88       Вызывает CombinedGizmo->SetVisibility(false)
```

<a id="sym-313870"></a>

## UPVColliderTransformTool::IsHitByClick

Plugins/Experimental/ProceduralVegetationEditor/Source/ProceduralVegetationEditor/Private/Tools/NodeTools/PVColliderTransformTool.cpp, строка 93 · function

```
FInputRayHit UPVColliderTransformTool::IsHitByClick(const FInputDeviceRay & ClickPos)
```

Возвращает результат FInputRayHit с аргументами 1.0f. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 93–96

```
95 Возвращает FInputRayHit(1.0f)
```

<a id="sym-313871"></a>

## UPVColliderTransformTool::OnClicked

Plugins/Experimental/ProceduralVegetationEditor/Source/ProceduralVegetationEditor/Private/Tools/NodeTools/PVColliderTransformTool.cpp, строка 98 · function

```
void UPVColliderTransformTool::OnClicked(const FInputDeviceRay & ClickPos)
```

AST · строки 98–128

```
100 Объявляет — FViewport* FocusedViewport = GetToolManager()->GetContextQueriesAPI()->GetFocusedViewport();
101 Объявляет — const HHitProxy* HitProxy = FocusedViewport ? FocusedViewport->GetHitProxy(ClickPos.ScreenPosition.X, ClickPos.ScreenPosition.Y) : nullptr;
102 Если (!HitProxy || !HitProxy->IsA(HActor::StaticGetType()))
104   Записывает в SelectedComponentIndex значение INDEX_NONE
105   Вызывает CombinedGizmo->SetVisibility(false)
106   Завершает вызов без значения
109 Объявляет — const HActor* ActorHitProxy = static_cast<const HActor*>(HitProxy);
110 Если (ActorHitProxy->Actor == PreviewActor)
112   Объявляет — const TObjectPtr<const UPrimitiveComponent> HitComponent = ActorHitProxy->PrimComponent;
113   Записывает в SelectedComponentIndex значение MeshComponents.IndexOfByPredicate([&](const auto& Comp) { return Comp == HitComponent; } )
118   Если (ensure(SelectedComponentIndex != INDEX_NONE))
120     Вызывает CombinedGizmo->SetVisibility(true)
121     Вызывает CombinedGizmo->SetNewGizmoTransform(ActorHitProxy->PrimComponent->GetComponentTransform())
123   Иначе
125     Вызывает CombinedGizmo->SetVisibility(false)
```

<a id="sym-313872"></a>

## UPVColliderTransformTool::OnClicked::__anon32ed94dc0102

Plugins/Experimental/ProceduralVegetationEditor/Source/ProceduralVegetationEditor/Private/Tools/NodeTools/PVColliderTransformTool.cpp, строка 114 · function

```
UPVColliderTransformTool::OnClicked::__anon32ed94dc0102(const auto& Comp)
```

Лямбда AST · строки 114–116

```
113 Захват лямбды — [&]
115 Возвращает Comp == HitComponent
```

<a id="sym-313873"></a>

## UPVColliderTransformTool::SetupColliderPreviews

Plugins/Experimental/ProceduralVegetationEditor/Source/ProceduralVegetationEditor/Private/Tools/NodeTools/PVColliderTransformTool.cpp, строка 130 · function

```
void UPVColliderTransformTool::SetupColliderPreviews()
```

AST · строки 130–153

```
132 Вызывает check(PreviewActor)
134 Объявляет — const TObjectPtr<UPVObjectInteractionSettings> ObjectInteractionSettings = GetNodeSettings<UPVObjectInteractionSettings>();
136 Объявляет — int32 Index = 0;
137 Перебор — for (const FPVColliderParams& Collider : ObjectInteractionSettings->ObjectInteractionSettings.Colliders)
139   Если (UStaticMesh* ColliderMesh = Collider.Mesh.LoadSynchronous())
141     Объявляет — UStaticMeshComponent* PreviewMeshComponent = NewObject<UStaticMeshComponent>(PreviewActor, *("ToolPreviewStaticMesh" + FString::FromInt(Index)), RF_Transient);
143     Вызывает PreviewMeshComponent->SetMobility(EComponentMobility::Movable)
144     Вызывает PreviewMeshComponent->SetupAttachment(PreviewActor->GetRootComponent())
145     Вызывает PreviewMeshComponent->SetStaticMesh(ColliderMesh)
146     Вызывает PreviewMeshComponent->SetWorldTransform(Collider.Transform)
147     Вызывает PreviewMeshComponent->RegisterComponent()
149     Вызывает MeshComponents.Add(PreviewMeshComponent)
151   Операция — ++Index
```

<a id="sym-313874"></a>

## UPVColliderTransformTool::ClearColliderPreviews

Plugins/Experimental/ProceduralVegetationEditor/Source/ProceduralVegetationEditor/Private/Tools/NodeTools/PVColliderTransformTool.cpp, строка 155 · function

```
void UPVColliderTransformTool::ClearColliderPreviews()
```

AST · строки 155–162

```
157 Перебор — for (const TObjectPtr<UStaticMeshComponent>& MeshComponent : MeshComponents)
159   Вызывает MeshComponent->DestroyComponent()
161 Вызывает MeshComponents.Empty()
```

<a id="sym-313875"></a>

## UPVColliderTransformTool::OnGizmoTransformBegin

Plugins/Experimental/ProceduralVegetationEditor/Source/ProceduralVegetationEditor/Private/Tools/NodeTools/PVColliderTransformTool.cpp, строка 164 · function

```
void UPVColliderTransformTool::OnGizmoTransformBegin(UTransformProxy * Proxy)
```

AST · строки 164–171

```
166 Вызывает GEditor->BeginTransaction(NSLOCTEXT("PVColliderTransformTool", "MoveComponent", "Move Component"))
167 Если (NodeSettings)
169   Вызывает NodeSettings->Modify()
```

<a id="sym-313876"></a>

## UPVColliderTransformTool::OnGizmoTransformChanged

Plugins/Experimental/ProceduralVegetationEditor/Source/ProceduralVegetationEditor/Private/Tools/NodeTools/PVColliderTransformTool.cpp, строка 173 · function

```
void UPVColliderTransformTool::OnGizmoTransformChanged(UTransformProxy * Proxy,FTransform NewTransform)
```

AST · строки 173–180

```
175 Если (SelectedComponentIndex != INDEX_NONE && MeshComponents.IsValidIndex(SelectedComponentIndex))
177   Вызывает MeshComponents[SelectedComponentIndex]->SetWorldTransform(NewTransform)
178   Записывает в GetNodeSettings<UPVObjectInteractionSettings>()->ObjectInteractionSettings.Colliders[SelectedComponentIndex].Transform значение NewTransform
```

<a id="sym-313877"></a>

## UPVColliderTransformTool::OnGizmoTransformEnd

Plugins/Experimental/ProceduralVegetationEditor/Source/ProceduralVegetationEditor/Private/Tools/NodeTools/PVColliderTransformTool.cpp, строка 182 · function

```
void UPVColliderTransformTool::OnGizmoTransformEnd(UTransformProxy * Proxy)
```

AST · строки 182–189

```
184 Вызывает GEditor->EndTransaction()
185 Если (NodeSettings)
187   Вызывает NodeSettings->PostEditChange()
```

<a id="sym-313878"></a>

## UPVColliderTransformTool::UPVColliderTransformTool

Plugins/Experimental/ProceduralVegetationEditor/Source/ProceduralVegetationEditor/Private/Tools/NodeTools/PVColliderTransformTool.h, строка 28 · prototype

```
UPVColliderTransformTool::UPVColliderTransformTool()
```

[Разбор связанной реализации](symbols-0314.md#sym-313866)

<a id="sym-313879"></a>

## UPVColliderTransformTool::Setup

Plugins/Experimental/ProceduralVegetationEditor/Source/ProceduralVegetationEditor/Private/Tools/NodeTools/PVColliderTransformTool.h, строка 30 · prototype

```
void UPVColliderTransformTool::Setup()
```

[Разбор связанной реализации](symbols-0314.md#sym-313867)

<a id="sym-313880"></a>

## UPVColliderTransformTool::Shutdown

Plugins/Experimental/ProceduralVegetationEditor/Source/ProceduralVegetationEditor/Private/Tools/NodeTools/PVColliderTransformTool.h, строка 31 · prototype

```
void UPVColliderTransformTool::Shutdown(EToolShutdownType ShutdownType)
```

[Разбор связанной реализации](symbols-0314.md#sym-313868)

<a id="sym-313881"></a>

## UPVColliderTransformTool::IsHitByClick

Plugins/Experimental/ProceduralVegetationEditor/Source/ProceduralVegetationEditor/Private/Tools/NodeTools/PVColliderTransformTool.h, строка 33 · prototype

```
FInputRayHit UPVColliderTransformTool::IsHitByClick(const FInputDeviceRay & ClickPos)
```

[Разбор связанной реализации](symbols-0314.md#sym-313870)

<a id="sym-313882"></a>

## UPVColliderTransformTool::OnClicked

Plugins/Experimental/ProceduralVegetationEditor/Source/ProceduralVegetationEditor/Private/Tools/NodeTools/PVColliderTransformTool.h, строка 34 · prototype

```
void UPVColliderTransformTool::OnClicked(const FInputDeviceRay & ClickPos)
```

[Разбор связанной реализации](symbols-0314.md#sym-313871)

<a id="sym-313883"></a>

## UPVColliderTransformTool::OnNodeSettingsChanged

Plugins/Experimental/ProceduralVegetationEditor/Source/ProceduralVegetationEditor/Private/Tools/NodeTools/PVColliderTransformTool.h, строка 37 · prototype

```
void UPVColliderTransformTool::OnNodeSettingsChanged(UPCGSettings * InNodeSettings,EPCGChangeType InChangeType)
```

[Разбор связанной реализации](symbols-0314.md#sym-313869)

<a id="sym-313884"></a>

## UPVColliderTransformTool::SetupColliderPreviews

Plugins/Experimental/ProceduralVegetationEditor/Source/ProceduralVegetationEditor/Private/Tools/NodeTools/PVColliderTransformTool.h, строка 39 · prototype

```
void UPVColliderTransformTool::SetupColliderPreviews()
```

[Разбор связанной реализации](symbols-0314.md#sym-313873)

<a id="sym-313885"></a>

## UPVColliderTransformTool::ClearColliderPreviews

Plugins/Experimental/ProceduralVegetationEditor/Source/ProceduralVegetationEditor/Private/Tools/NodeTools/PVColliderTransformTool.h, строка 40 · prototype

```
void UPVColliderTransformTool::ClearColliderPreviews()
```

[Разбор связанной реализации](symbols-0314.md#sym-313874)

<a id="sym-313886"></a>

## UPVColliderTransformTool::OnGizmoTransformBegin

Plugins/Experimental/ProceduralVegetationEditor/Source/ProceduralVegetationEditor/Private/Tools/NodeTools/PVColliderTransformTool.h, строка 42 · prototype

```
void UPVColliderTransformTool::OnGizmoTransformBegin(UTransformProxy * Proxy)
```

[Разбор связанной реализации](symbols-0314.md#sym-313875)

<a id="sym-313887"></a>

## UPVColliderTransformTool::OnGizmoTransformChanged

Plugins/Experimental/ProceduralVegetationEditor/Source/ProceduralVegetationEditor/Private/Tools/NodeTools/PVColliderTransformTool.h, строка 43 · prototype

```
void UPVColliderTransformTool::OnGizmoTransformChanged(UTransformProxy * Proxy,FTransform NewTransform)
```

[Разбор связанной реализации](symbols-0314.md#sym-313876)

<a id="sym-313888"></a>

## UPVColliderTransformTool::OnGizmoTransformEnd

Plugins/Experimental/ProceduralVegetationEditor/Source/ProceduralVegetationEditor/Private/Tools/NodeTools/PVColliderTransformTool.h, строка 44 · prototype

```
void UPVColliderTransformTool::OnGizmoTransformEnd(UTransformProxy * Proxy)
```

[Разбор связанной реализации](symbols-0314.md#sym-313877)

<a id="sym-313889"></a>

## PVExtractFromImageTool::HPVRootPointProxy::DECLARE_HIT_PROXY

Plugins/Experimental/ProceduralVegetationEditor/Source/ProceduralVegetationEditor/Private/Tools/NodeTools/PVExtractFromImageTool.cpp, строка 25 · prototype

```
PVExtractFromImageTool::HPVRootPointProxy::DECLARE_HIT_PROXY()
```

[Одноимённые определения макроса](macros.md#macro-321)

<a id="sym-313890"></a>

## PVExtractFromImageTool::HPVRootPointProxy::HPVRootPointProxy

Plugins/Experimental/ProceduralVegetationEditor/Source/ProceduralVegetationEditor/Private/Tools/NodeTools/PVExtractFromImageTool.cpp, строка 31 · function

```
PVExtractFromImageTool::HPVRootPointProxy::HPVRootPointProxy(const int32 InPlantIndex,const bool bInIsRotation)
```

AST · строки 31–36

```
32 Инициализирует — : HHitProxy(HPP_Wireframe) , PlantIndex(InPlantIndex) , bIsRotation(bInIsRotation)
35 Пустое тело функции.
```

<a id="sym-313891"></a>

## PVExtractFromImageTool::HPVRootPointProxy::GetMouseCursor

Plugins/Experimental/ProceduralVegetationEditor/Source/ProceduralVegetationEditor/Private/Tools/NodeTools/PVExtractFromImageTool.cpp, строка 38 · function

```
EMouseCursor::Type PVExtractFromImageTool::HPVRootPointProxy::GetMouseCursor()
```

AST · строки 38–41

```
40 Возвращает EMouseCursor::GrabHand
```

<a id="sym-313892"></a>

## UPVExtractFromImageTool::UPVExtractFromImageTool

Plugins/Experimental/ProceduralVegetationEditor/Source/ProceduralVegetationEditor/Private/Tools/NodeTools/PVExtractFromImageTool.cpp, строка 47 · function

```
UPVExtractFromImageTool::UPVExtractFromImageTool()
```

Передаёт управление SetFlags с аргументами RF_Transactional. Сам вызов записан как отдельная инструкция.

AST · строки 47–50

```
49 Вызывает SetFlags(RF_Transactional)
```

<a id="sym-313893"></a>

## UPVExtractFromImageTool::Setup

Plugins/Experimental/ProceduralVegetationEditor/Source/ProceduralVegetationEditor/Private/Tools/NodeTools/PVExtractFromImageTool.cpp, строка 52 · function

```
void UPVExtractFromImageTool::Setup()
```

AST · строки 52–59

```
54 Вызывает Super::Setup()
56 Объявляет — UClickDragInputBehavior* DragBehavior = NewObject<UClickDragInputBehavior>(this);
57 Вызывает DragBehavior->Initialize(this)
58 Вызывает AddInputBehavior(DragBehavior)
```

<a id="sym-313894"></a>

## UPVExtractFromImageTool::Render

Plugins/Experimental/ProceduralVegetationEditor/Source/ProceduralVegetationEditor/Private/Tools/NodeTools/PVExtractFromImageTool.cpp, строка 61 · function

```
void UPVExtractFromImageTool::Render(IToolsContextRenderAPI * RenderAPI)
```

AST · строки 61–91

```
63 Объявляет — using namespace PVExtractFromImageTool;
65 Объявляет — const TObjectPtr<UPVExtractFromImageSettings> Texture2DImporterSettings = GetNodeSettings<UPVExtractFromImageSettings>();
66 Объявляет — FPrimitiveDrawInterface* PDI = RenderAPI->GetPrimitiveDrawInterface();
68 Объявляет — const FPVImportTexture2DParams& ImportTexture2DParams = Texture2DImporterSettings->Params;
70 Объявляет — const float GizmoScale = 10.f;
71 Цикл — for (int32 PlantIndex = 0; PlantIndex < ImportTexture2DParams.PlantSettings.Num(); ++PlantIndex)
73   Объявляет — const FPVImportTexture2DPlantSettings& PlantSettings = ImportTexture2DParams.PlantSettings[PlantIndex];
75   Объявляет — const FMatrix44f UVToWorld = PVTexture2DImporterVisualization::GetUVToWorldMatrix();
76   Объявляет — const FVector RootPointPosition = FVector(UVToWorld.TransformPosition(FVector3f(PlantSettings.RootPosition, 0.f)));
78   Вызывает PDI->SetHitProxy(new HPVRootPointProxy(PlantIndex, false))
79   Вызывает PDI->DrawPoint(RootPointPosition, FColor::Blue, 1.25f * GizmoScale, SDPG_Foreground)
80   Вызывает PDI->SetHitProxy(nullptr)
82   Объявляет — const float RotationRad = FMath::DegreesToRadians(PlantSettings.Rotation);
83   Объявляет — const FVector RotationDir(0.f, -FMath::Sin(RotationRad), FMath::Cos(RotationRad));
84   Объявляет — const FVector RotationGizmoEndPoint = RootPointPosition + RotationDir * GizmoScale;
86   Вызывает PDI->DrawLine(RootPointPosition, RotationGizmoEndPoint, FColor::Orange, SDPG_Foreground, 0.05f * GizmoScale)
87   Вызывает PDI->SetHitProxy(new HPVRootPointProxy(PlantIndex, true))
88   Вызывает PDI->DrawPoint(RotationGizmoEndPoint, FColor::Orange, 1.1f * GizmoScale, SDPG_Foreground)
89   Вызывает PDI->SetHitProxy(nullptr)
```

<a id="sym-313895"></a>

## UPVExtractFromImageTool::DrawHUD

Plugins/Experimental/ProceduralVegetationEditor/Source/ProceduralVegetationEditor/Private/Tools/NodeTools/PVExtractFromImageTool.cpp, строка 93 · function

```
void UPVExtractFromImageTool::DrawHUD(FCanvas * Canvas,IToolsContextRenderAPI * RenderAPI)
```

AST · строки 93–126

```
95 Объявляет — const FSceneView* SceneView = RenderAPI->GetSceneView();
96 Если (!Canvas || !SceneView)
98   Завершает вызов без значения
101 Объявляет — const TObjectPtr<UPVExtractFromImageSettings> Texture2DImporterSettings = GetNodeSettings<UPVExtractFromImageSettings>();
102 Объявляет — const FPVImportTexture2DParams& ImportTexture2DParams = Texture2DImporterSettings->Params;
103 Объявляет — const float DPIScale = Canvas->GetDPIScale();
105 Цикл — for (int32 PlantIndex = 0; PlantIndex < ImportTexture2DParams.PlantSettings.Num(); ++PlantIndex)
107   Объявляет — const FPVImportTexture2DPlantSettings& PlantSettings = ImportTexture2DParams.PlantSettings[PlantIndex];
109   Объявляет — const FMatrix44f UVToWorld = PVTexture2DImporterVisualization::GetUVToWorldMatrix();
110   Объявляет — const FVector RootPointPosition = FVector(UVToWorld.TransformPosition(FVector3f(PlantSettings.RootPosition, 0.f)));
112   Объявляет — FVector2D PixelLocation;
113   Если (SceneView->WorldToPixel(RootPointPosition, PixelLocation))
115     Объявляет — FCanvasTextItem TextItem( PixelLocation / DPIScale, FText::AsNumber(PlantIndex), GEngine->GetLargeFont(), FLinearColor::White );
121     Вызывает TextItem.EnableShadow(FLinearColor::Black)
122     Записывает в TextItem.Scale значение FVector2D(2.0)
123     Вызывает TextItem.Draw(Canvas)
```

<a id="sym-313896"></a>

## UPVExtractFromImageTool::CanBeginClickDragSequence

Plugins/Experimental/ProceduralVegetationEditor/Source/ProceduralVegetationEditor/Private/Tools/NodeTools/PVExtractFromImageTool.cpp, строка 128 · function

```
FInputRayHit UPVExtractFromImageTool::CanBeginClickDragSequence(const FInputDeviceRay & PressPos)
```

AST · строки 128–141

```
130 Объявляет — using namespace PVExtractFromImageTool;
132 Если (FViewport* Viewport = GetToolManager()->GetContextQueriesAPI()->GetFocusedViewport())
134   Объявляет — const HHitProxy* HitProxy = Viewport->GetHitProxy(PressPos.ScreenPosition.X, PressPos.ScreenPosition.Y);
135   Если (HitProxy && HitProxy->IsA(HPVRootPointProxy::StaticGetType()))
137     Возвращает FInputRayHit(1.f)
140 Возвращает FInputRayHit()
```

<a id="sym-313897"></a>

## UPVExtractFromImageTool::OnClickPress

Plugins/Experimental/ProceduralVegetationEditor/Source/ProceduralVegetationEditor/Private/Tools/NodeTools/PVExtractFromImageTool.cpp, строка 143 · function

```
void UPVExtractFromImageTool::OnClickPress(const FInputDeviceRay & PressPos)
```

AST · строки 143–162

```
145 Объявляет — using namespace PVExtractFromImageTool;
147 Объявляет — FViewport* Viewport = GetToolManager()->GetContextQueriesAPI()->GetFocusedViewport();
148 Если (!Viewport)
150   Завершает вызов без значения
153 Объявляет — const HHitProxy* HitProxy = Viewport->GetHitProxy(PressPos.ScreenPosition.X, PressPos.ScreenPosition.Y);
154 Если (HitProxy && HitProxy->IsA(HPVRootPointProxy::StaticGetType()))
156   Объявляет — const HPVRootPointProxy* RootPointProxy = static_cast<const HPVRootPointProxy*>(HitProxy);
157   Записывает в DraggedPlantIndex значение RootPointProxy->PlantIndex
158   Записывает в bDraggingRotation значение RootPointProxy->bIsRotation
159   Вызывает GetToolManager()->BeginUndoTransaction(bDraggingRotation ? LOCTEXT("RotatePlant", "Rotate Plant") : LOCTEXT("MoveRootPoint", "Move Root Point"))
160   Вызывает GetNodeSettings<UPVExtractFromImageSettings>()->Modify()
```

<a id="sym-313898"></a>

## UPVExtractFromImageTool::OnClickDrag

Plugins/Experimental/ProceduralVegetationEditor/Source/ProceduralVegetationEditor/Private/Tools/NodeTools/PVExtractFromImageTool.cpp, строка 164 · function

```
void UPVExtractFromImageTool::OnClickDrag(const FInputDeviceRay & DragPos)
```

AST · строки 164–207

```
166 Объявляет — using namespace PVExtractFromImageTool;
168 Объявляет — const TObjectPtr<UPVExtractFromImageSettings> Settings = GetNodeSettings<UPVExtractFromImageSettings>();
170 Если (DraggedPlantIndex == INDEX_NONE || !Settings->Params.PlantSettings.IsValidIndex(DraggedPlantIndex))
172   Завершает вызов без значения
177 Объявляет — const FRay& WorldRay = DragPos.WorldRay;
178 Если (FMath::IsNearlyZero(WorldRay.Direction.X))
180   Завершает вызов без значения
183 Объявляет — const float T = -WorldRay.Origin.X / WorldRay.Direction.X;
184 Если (T < 0.f)
186   Завершает вызов без значения
189 Объявляет — const FVector3f HitPos3f = FVector3f(WorldRay.PointAt(T));
190 Объявляет — const FVector3f UVPos = PVTexture2DImporterVisualization::GetWorldToUVMatrix().TransformPosition(HitPos3f);
191 Объявляет — const FVector2f HitPointUV(UVPos.X, UVPos.Y);
193 Объявляет — FPVImportTexture2DPlantSettings& PlantSettings = Settings->Params.PlantSettings[DraggedPlantIndex];
195 Если (bDraggingRotation)
197   Объявляет — const FVector2f Offset = PlantSettings.RootPosition - HitPointUV;
198   Записывает в PlantSettings.Rotation значение FMath::RadiansToDegrees(FMath::Atan2(Offset.X, Offset.Y))
200 Иначе
202   Записывает в PlantSettings.RootPosition значение FVector2f( FMath::Clamp(HitPointUV.X, 0.f, 1.f), FMath::Clamp(HitPointUV.Y, 0.f, 1.f) )
```

<a id="sym-313899"></a>

## UPVExtractFromImageTool::OnClickRelease

Plugins/Experimental/ProceduralVegetationEditor/Source/ProceduralVegetationEditor/Private/Tools/NodeTools/PVExtractFromImageTool.cpp, строка 209 · function

```
void UPVExtractFromImageTool::OnClickRelease(const FInputDeviceRay & ReleasePos)
```

Передаёт управление EndClickDragBehavior без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 209–212

```
211 Вызывает EndClickDragBehavior()
```

<a id="sym-313900"></a>

## UPVExtractFromImageTool::OnTerminateDragSequence

Plugins/Experimental/ProceduralVegetationEditor/Source/ProceduralVegetationEditor/Private/Tools/NodeTools/PVExtractFromImageTool.cpp, строка 214 · function

```
void UPVExtractFromImageTool::OnTerminateDragSequence()
```

Передаёт управление EndClickDragBehavior без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 214–217

```
216 Вызывает EndClickDragBehavior()
```

<a id="sym-313901"></a>

## UPVExtractFromImageTool::EndClickDragBehavior

Plugins/Experimental/ProceduralVegetationEditor/Source/ProceduralVegetationEditor/Private/Tools/NodeTools/PVExtractFromImageTool.cpp, строка 219 · function

```
void UPVExtractFromImageTool::EndClickDragBehavior()
```

AST · строки 219–228

```
221 Если (DraggedPlantIndex != INDEX_NONE)
223   Вызывает GetNodeSettings()->PostEditChange()
224   Вызывает GetToolManager()->EndUndoTransaction()
225   Записывает в DraggedPlantIndex значение INDEX_NONE
226   Записывает в bDraggingRotation значение false
```

<a id="sym-313902"></a>

## UPVExtractFromImageTool::UPVExtractFromImageTool

Plugins/Experimental/ProceduralVegetationEditor/Source/ProceduralVegetationEditor/Private/Tools/NodeTools/PVExtractFromImageTool.h, строка 22 · prototype

```
UPVExtractFromImageTool::UPVExtractFromImageTool()
```

[Разбор связанной реализации](symbols-0314.md#sym-313892)

<a id="sym-313903"></a>

## UPVExtractFromImageTool::Setup

Plugins/Experimental/ProceduralVegetationEditor/Source/ProceduralVegetationEditor/Private/Tools/NodeTools/PVExtractFromImageTool.h, строка 25 · prototype

```
void UPVExtractFromImageTool::Setup()
```

[Разбор связанной реализации](symbols-0314.md#sym-313893)

Комментарий исходника

```
Begin UInteractiveTool interface
```

<a id="sym-313904"></a>

## UPVExtractFromImageTool::Render

Plugins/Experimental/ProceduralVegetationEditor/Source/ProceduralVegetationEditor/Private/Tools/NodeTools/PVExtractFromImageTool.h, строка 26 · prototype

```
void UPVExtractFromImageTool::Render(IToolsContextRenderAPI * RenderAPI)
```

[Разбор связанной реализации](symbols-0314.md#sym-313894)

<a id="sym-313905"></a>

## UPVExtractFromImageTool::DrawHUD

Plugins/Experimental/ProceduralVegetationEditor/Source/ProceduralVegetationEditor/Private/Tools/NodeTools/PVExtractFromImageTool.h, строка 27 · prototype

```
void UPVExtractFromImageTool::DrawHUD(FCanvas * Canvas,IToolsContextRenderAPI * RenderAPI)
```

[Разбор связанной реализации](symbols-0314.md#sym-313895)

<a id="sym-313906"></a>

## UPVExtractFromImageTool::CanBeginClickDragSequence

Plugins/Experimental/ProceduralVegetationEditor/Source/ProceduralVegetationEditor/Private/Tools/NodeTools/PVExtractFromImageTool.h, строка 31 · prototype

```
FInputRayHit UPVExtractFromImageTool::CanBeginClickDragSequence(const FInputDeviceRay & PressPos)
```

[Разбор связанной реализации](symbols-0314.md#sym-313896)

Комментарий исходника

```
Begin IClickDragBehaviorTarget interface
```

<a id="sym-313907"></a>

## UPVExtractFromImageTool::OnClickPress

Plugins/Experimental/ProceduralVegetationEditor/Source/ProceduralVegetationEditor/Private/Tools/NodeTools/PVExtractFromImageTool.h, строка 32 · prototype

```
void UPVExtractFromImageTool::OnClickPress(const FInputDeviceRay & PressPos)
```

[Разбор связанной реализации](symbols-0314.md#sym-313897)

<a id="sym-313908"></a>

## UPVExtractFromImageTool::OnClickDrag

Plugins/Experimental/ProceduralVegetationEditor/Source/ProceduralVegetationEditor/Private/Tools/NodeTools/PVExtractFromImageTool.h, строка 33 · prototype

```
void UPVExtractFromImageTool::OnClickDrag(const FInputDeviceRay & DragPos)
```

[Разбор связанной реализации](symbols-0314.md#sym-313898)

<a id="sym-313909"></a>

## UPVExtractFromImageTool::OnClickRelease

Plugins/Experimental/ProceduralVegetationEditor/Source/ProceduralVegetationEditor/Private/Tools/NodeTools/PVExtractFromImageTool.h, строка 34 · prototype

```
void UPVExtractFromImageTool::OnClickRelease(const FInputDeviceRay & ReleasePos)
```

[Разбор связанной реализации](symbols-0314.md#sym-313899)

<a id="sym-313910"></a>

## UPVExtractFromImageTool::OnTerminateDragSequence

Plugins/Experimental/ProceduralVegetationEditor/Source/ProceduralVegetationEditor/Private/Tools/NodeTools/PVExtractFromImageTool.h, строка 35 · prototype

```
void UPVExtractFromImageTool::OnTerminateDragSequence()
```

[Разбор связанной реализации](symbols-0314.md#sym-313900)

<a id="sym-313911"></a>

## UPVExtractFromImageTool::EndClickDragBehavior

Plugins/Experimental/ProceduralVegetationEditor/Source/ProceduralVegetationEditor/Private/Tools/NodeTools/PVExtractFromImageTool.h, строка 39 · prototype

```
void UPVExtractFromImageTool::EndClickDragBehavior()
```

[Разбор связанной реализации](symbols-0314.md#sym-313901)

<a id="sym-313912"></a>

## UPVManualEditTool::UPVManualEditTool

Plugins/Experimental/ProceduralVegetationEditor/Source/ProceduralVegetationEditor/Private/Tools/NodeTools/PVManualEditTool.cpp, строка 40 · function

```
UPVManualEditTool::UPVManualEditTool()
```

Передаёт управление SetFlags с аргументами RF_Transactional. Сам вызов записан как отдельная инструкция.

AST · строки 40–43

```
42 Вызывает SetFlags(RF_Transactional)
```

<a id="sym-313913"></a>

## UPVManualEditTool::Setup

Plugins/Experimental/ProceduralVegetationEditor/Source/ProceduralVegetationEditor/Private/Tools/NodeTools/PVManualEditTool.cpp, строка 45 · function

```
void UPVManualEditTool::Setup()
```

AST · строки 45–97

```
47 Вызывает Super::Setup()
49 Объявляет — USingleClickInputBehavior* ClickBehavior = NewObject<USingleClickInputBehavior>(this);
50 Вызывает ClickBehavior->Initialize(this)
51 Вызывает AddInputBehavior(ClickBehavior)
53 Объявляет — UMouseHoverBehavior* MouseHoverBehavior = NewObject<UMouseHoverBehavior>(this);
54 Вызывает MouseHoverBehavior->Initialize(this)
55 Вызывает AddInputBehavior(MouseHoverBehavior)
57 Записывает в TransformProxy значение NewObject<UTransformProxy>(this)
59 Записывает в CombinedGizmo значение UE::TransformGizmoUtil::CreateCustomTransformGizmo(GetToolManager(), ETransformGizmoSubElements::StandardTranslateRotate, this)
60 Вызывает CombinedGizmo->SetActiveTarget(TransformProxy, GetToolManager())
61 Вызывает CombinedGizmo->SetVisibility(false)
62 Записывает в CombinedGizmo->ActiveGizmoMode значение EToolContextTransformGizmoMode::Combined
63 Записывает в CombinedGizmo->bUseContextGizmoMode значение false
64 Записывает в CombinedGizmo->bUseContextCoordinateSystem значение false
65 Перебор — for (UActorComponent* Component : CombinedGizmo->GetGizmoActor()->GetComponents())
67   Если (UPrimitiveComponent* PrimitiveComponent = Cast<UPrimitiveComponent>(Component))
69     Записывает в PrimitiveComponent->HitProxyPriority значение HPP_Foreground
73 Вызывает TransformProxy->OnBeginTransformEdit.AddUObject(this, &UPVManualEditTool::OnGizmoTransformBegin)
74 Вызывает TransformProxy->OnTransformChanged.AddUObject(this, &UPVManualEditTool::OnGizmoTransformChanged)
75 Вызывает TransformProxy->OnEndTransformEdit.AddUObject(this, &UPVManualEditTool::OnGizmoTransformEnd)
77 Записывает в PreviewComponent значение NewObject<UPVSkeletonVisualizerComponent>(PreviewActor, TEXT("PVVisualizerComponent"), RF_Transient)
78 Вызывает PreviewComponent->SetupAttachment(PreviewActor->GetRootComponent())
79 Вызывает PreviewComponent->RegisterComponent()
80 Вызывает PreviewComponent->GetDynamicMeshComponent()->RegisterComponentWithWorld(TargetWorld)
81 Вызывает PreviewComponent->GetPointMeshInstancerComponent()->RegisterComponentWithWorld(TargetWorld)
82 Вызывает PreviewComponent->SetUseMeshPreview(true)
83 Вызывает PreviewComponent->SetVisibility(false)
84 Вызывает PreviewComponent->OnDrawPoint.BindLambda( [Settings = GetNodeSettings<UPVManualEditSettings>()](const int32 PointBudNumber, FVector& PointLocation) { const bool bIsRemoved = Settings->ManualEditSettings.RemovedPoints[PointBudNumber]; if (!bIsRemoved) { PointLocation += FVector(Settings->ManualEditSettings.RelativeOffsets[PointBudNumber]); } return !bIsRemoved; } )
96 Вызывает InitializeTool()
```

<a id="sym-313914"></a>

## UPVManualEditTool::Setup::__anona79808560102

Plugins/Experimental/ProceduralVegetationEditor/Source/ProceduralVegetationEditor/Private/Tools/NodeTools/PVManualEditTool.cpp, строка 86 · function

```
UPVManualEditTool::Setup::__anona79808560102(const int32 PointBudNumber, FVector& PointLocation)
```

Лямбда AST · строки 86–93

```
85 Захват лямбды — [Settings = GetNodeSettings<UPVManualEditSettings>()]
87 Объявляет — const bool bIsRemoved = Settings->ManualEditSettings.RemovedPoints[PointBudNumber];
88 Если (!bIsRemoved)
90   Обновляет PointLocation операцией += с FVector(Settings->ManualEditSettings.RelativeOffsets[PointBudNumber])
92 Возвращает !bIsRemoved
```

<a id="sym-313915"></a>

## UPVManualEditTool::OnTick

Plugins/Experimental/ProceduralVegetationEditor/Source/ProceduralVegetationEditor/Private/Tools/NodeTools/PVManualEditTool.cpp, строка 99 · function

```
void UPVManualEditTool::OnTick(float DeltaTime)
```

AST · строки 99–135

```
101 Вызывает Super::OnTick(DeltaTime)
103 Если (bIsTransforming || !CombinedGizmo || !CombinedGizmo->IsVisible())
105   Завершает вызов без значения
108 Записывает в bHoveringRotationGizmo значение false
110 Объявляет — FViewport* FocusedViewport = GetToolManager()->GetContextQueriesAPI()->GetFocusedViewport();
111 Если (!FocusedViewport)
113   Завершает вызов без значения
116 Объявляет — HHitProxy* HitProxy = FocusedViewport->GetHitProxy(FocusedViewport->GetMouseX(), FocusedViewport->GetMouseY());
117 Если (!HitProxy)
119   Завершает вызов без значения
122 Если (const HActor* ActorProxy = HitProxyCast<HActor>(HitProxy))
124   Если (const UStaticMeshComponent* StaticMeshComponent = Cast<UStaticMeshComponent>(ActorProxy->PrimComponent))
126     Если (const UStaticMesh* Mesh = StaticMeshComponent->GetStaticMesh())
128       Если (Mesh->GetName().Contains("GizmoQuarterCircleHandle"))
130         Записывает в bHoveringRotationGizmo значение true
```

<a id="sym-313916"></a>

## UPVManualEditTool::Render

Plugins/Experimental/ProceduralVegetationEditor/Source/ProceduralVegetationEditor/Private/Tools/NodeTools/PVManualEditTool.cpp, строка 137 · function

```
void UPVManualEditTool::Render(IToolsContextRenderAPI * RenderAPI)
```

AST · строки 137–157

```
139 Объявляет — FPrimitiveDrawInterface* PDI = RenderAPI ? RenderAPI->GetPrimitiveDrawInterface() : nullptr;
140 Если (!PDI || !IsToolInitialized())
142   Завершает вызов без значения
145 Объявляет — const TObjectPtr<UPVManualEditSettings> ManualEditSettings = GetNodeSettings<UPVManualEditSettings>();
146 Объявляет — const FPVSkeletonSelectionParams& SelectionParams = ManualEditSettings->ManualEditSettings.SkeletonSelectionParams;
148 Объявляет — const int32 SelectedBranchIndex = Selection->GetSelectedBranchIndex();
149 Объявляет — const int32 SelectedBranchPointIndex = Selection->GetSelectedBranchPointIndex();
151 Вызывает RenderSelectionHighlights(PDI, ManualEditSettings, SelectedBranchIndex, SelectedBranchPointIndex)
152 Вызывает RenderHoverHighlight(PDI)
153 Если (SelectionParams.SkeletonSelectionMode == ESkeletonSelectionMode::SelectByEuclideanDistance)
155   Вызывает RenderInfluenceRadius(PDI, SelectionParams.SelectionDistance)
```

<a id="sym-313917"></a>

## UPVManualEditTool::Shutdown

Plugins/Experimental/ProceduralVegetationEditor/Source/ProceduralVegetationEditor/Private/Tools/NodeTools/PVManualEditTool.cpp, строка 159 · function

```
void UPVManualEditTool::Shutdown(EToolShutdownType ShutdownType)
```

AST · строки 159–176

```
161 Если (GEditor->IsTransactionActive())
163   Вызывает GEditor->EndTransaction()
166 Если (CombinedGizmo)
168   Вызывает CombinedGizmo->ClearActiveTarget()
169   Вызывает CombinedGizmo->Shutdown()
170   Записывает в CombinedGizmo значение nullptr
173 Записывает в TransformProxy значение nullptr
175 Вызывает Super::Shutdown(ShutdownType)
```

<a id="sym-313918"></a>

## UPVManualEditTool::IsHitByClick

Plugins/Experimental/ProceduralVegetationEditor/Source/ProceduralVegetationEditor/Private/Tools/NodeTools/PVManualEditTool.cpp, строка 178 · function

```
FInputRayHit UPVManualEditTool::IsHitByClick(const FInputDeviceRay & ClickPos)
```

AST · строки 178–196

```
180 Если (!IsToolInitialized())
182   Возвращает FInputRayHit()
185 Если (FViewport* FocusedViewport = GetToolManager()->GetContextQueriesAPI()->GetFocusedViewport())
187   Если (FocusedViewport->GetHitProxy(ClickPos.ScreenPosition.X, ClickPos.ScreenPosition.Y))
189     Возвращает FInputRayHit(1.0f)
193 Вызывает Selection->ClearSelection()
194 Вызывает CombinedGizmo->SetVisibility(false)
195 Возвращает FInputRayHit()
```

<a id="sym-313919"></a>

## UPVManualEditTool::OnClicked

Plugins/Experimental/ProceduralVegetationEditor/Source/ProceduralVegetationEditor/Private/Tools/NodeTools/PVManualEditTool.cpp, строка 198 · function

```
void UPVManualEditTool::OnClicked(const FInputDeviceRay & ClickPos)
```

AST · строки 198–250

```
200 Если (!IsToolInitialized())
202   Завершает вызов без значения
205 Объявляет — FViewport* FocusedViewport = GetToolManager()->GetContextQueriesAPI()->GetFocusedViewport();
206 Если (!FocusedViewport)
208   Завершает вызов без значения
211 Объявляет — HHitProxy* HitProxy = FocusedViewport->GetHitProxy(ClickPos.ScreenPosition.X, ClickPos.ScreenPosition.Y);
212 Если (!HitProxy)
214   Завершает вызов без значения
217 Объявляет — int32 HitBranchIndex = INDEX_NONE;
218 Объявляет — int32 HitBranchPointIndex = INDEX_NONE;
220 Если (const int32 InstanceIndex = PV::Tools::GetPointIndexFromHitProxy(HitProxy); InstanceIndex != INDEX_NONE)
222   Вызывает PreviewComponent->GetPointDataFromInstanceIndex(InstanceIndex, HitBranchIndex, HitBranchPointIndex)
225 Если (const UPVSkeletonVisualizerComponent* SkeletonVisualizerComponent = PV::Tools::GetVisualizerComponentFromHitProxy(HitProxy))
227   Если (!PV::Tools::FindBranchSelectionFromRay(SkeletonVisualizerComponent, ClickPos.WorldRay, HitBranchIndex, HitBranchPointIndex))
229     Записывает в PreviousRotation значение FQuat4f::Identity
230     Вызывает Selection->ClearSelection()
231     Вызывает CombinedGizmo->SetVisibility(false)
232     Завершает вызов без значения
236 Если (HitBranchIndex == INDEX_NONE || HitBranchPointIndex == INDEX_NONE)
238   Завершает вызов без значения
241 Объявляет — const TObjectPtr<UPVManualEditSettings> ManualEditSettings = GetNodeSettings<UPVManualEditSettings>();
242 Если (ManualEditSettings->ManualEditSettings.ManualEditMode == EManualEditMode::TRS)
244   Вызывает ApplySelectionAtClick(HitBranchIndex, HitBranchPointIndex)
246 Иначе
246   Если (ManualEditSettings->ManualEditSettings.ManualEditMode == EManualEditMode::BranchRemoval)
248     Вызывает ApplyBranchRemovalAtClick(HitBranchIndex, HitBranchPointIndex)
```

<a id="sym-313920"></a>

## UPVManualEditTool::BeginHoverSequenceHitTest

Plugins/Experimental/ProceduralVegetationEditor/Source/ProceduralVegetationEditor/Private/Tools/NodeTools/PVManualEditTool.cpp, строка 252 · function

```
FInputRayHit UPVManualEditTool::BeginHoverSequenceHitTest(const FInputDeviceRay & PressPos)
```

AST · строки 252–271

```
254 Объявляет — static const FInputRayHit NullHit;
256 Объявляет — FViewport* FocusedViewport = GetToolManager()->GetContextQueriesAPI()->GetFocusedViewport();
257 Если (!FocusedViewport)
259   Возвращает NullHit
262 Объявляет — HHitProxy* HitProxy = FocusedViewport->GetHitProxy(PressPos.ScreenPosition.X, PressPos.ScreenPosition.Y);
263 Если (!HitProxy)
265   Возвращает NullHit
268 Возвращает HitProxy->IsA(HInstancedStaticMeshInstance::StaticGetType()) || PV::Tools::GetVisualizerComponentFromHitProxy(HitProxy) ? FInputRayHit(1.0f) : NullHit
```

<a id="sym-313921"></a>

## UPVManualEditTool::OnBeginHover

Plugins/Experimental/ProceduralVegetationEditor/Source/ProceduralVegetationEditor/Private/Tools/NodeTools/PVManualEditTool.cpp, строка 273 · function

```
void UPVManualEditTool::OnBeginHover(const FInputDeviceRay & DevicePos)
```

AST · строки 273–274

```
274 Пустое тело функции.
```

<a id="sym-313922"></a>

## UPVManualEditTool::OnUpdateHover

Plugins/Experimental/ProceduralVegetationEditor/Source/ProceduralVegetationEditor/Private/Tools/NodeTools/PVManualEditTool.cpp, строка 276 · function

```
bool UPVManualEditTool::OnUpdateHover(const FInputDeviceRay & DevicePos)
```

AST · строки 276–322

```
279 Записывает в HoveredBranchIndex значение INDEX_NONE
280 Записывает в HoveredBranchPointIndex значение INDEX_NONE
281 Записывает в HoveredType значение PV::Tools::ESkeletonHoverType::None
283 Если (!IsToolInitialized())
285   Возвращает false
288 Объявляет — FViewport* FocusedViewport = GetToolManager()->GetContextQueriesAPI()->GetFocusedViewport();
289 Если (!FocusedViewport)
291   Возвращает false
294 Объявляет — HHitProxy* HitProxy = FocusedViewport->GetHitProxy(DevicePos.ScreenPosition.X, DevicePos.ScreenPosition.Y);
295 Если (!HitProxy)
297   Возвращает false
300 Если (const int32 InstanceIndex = PV::Tools::GetPointIndexFromHitProxy(HitProxy); InstanceIndex != INDEX_NONE)
302   Если (PreviewComponent->GetPointDataFromInstanceIndex(InstanceIndex, HoveredBranchIndex, HoveredBranchPointIndex))
304     Записывает в HoveredType значение PV::Tools::ESkeletonHoverType::Point
305     Возвращает true
309 Если (HoveredBranchIndex == INDEX_NONE || HoveredBranchPointIndex == INDEX_NONE)
311   Если (const UPVSkeletonVisualizerComponent* SkeletonVisualizerComponent = PV::Tools::GetVisualizerComponentFromHitProxy(HitProxy))
313     Если (PV::Tools::FindBranchSelectionFromRay(SkeletonVisualizerComponent, DevicePos.WorldRay, HoveredBranchIndex, HoveredBranchPointIndex))
315       Записывает в HoveredType значение PV::Tools::ESkeletonHoverType::Edge
316       Возвращает true
321 Возвращает false
```

<a id="sym-313923"></a>

## UPVManualEditTool::OnEndHover

Plugins/Experimental/ProceduralVegetationEditor/Source/ProceduralVegetationEditor/Private/Tools/NodeTools/PVManualEditTool.cpp, строка 324 · function

```
void UPVManualEditTool::OnEndHover()
```

AST · строки 324–329

```
326 Записывает в HoveredBranchIndex значение INDEX_NONE
327 Записывает в HoveredBranchPointIndex значение INDEX_NONE
328 Записывает в HoveredType значение PV::Tools::ESkeletonHoverType::None
```

<a id="sym-313924"></a>

## UPVManualEditTool::MatchesContext

Plugins/Experimental/ProceduralVegetationEditor/Source/ProceduralVegetationEditor/Private/Tools/NodeTools/PVManualEditTool.cpp, строка 331 · function

```
bool UPVManualEditTool::MatchesContext(const FTransactionContext & InContext,const TArray<TPair<UObject *,FTransactionObjectEvent>> & TransactionObjectContexts) const
```

AST · строки 331–348

```
334 Если (!NodeToolContext)
336   Возвращает false
339 Перебор — for (const auto& [Object, Context] : TransactionObjectContexts)
341   Если (Object == NodeSettings)
343     Возвращает true
347 Возвращает false
```

<a id="sym-313925"></a>

## UPVManualEditTool::PostUndo

Plugins/Experimental/ProceduralVegetationEditor/Source/ProceduralVegetationEditor/Private/Tools/NodeTools/PVManualEditTool.cpp, строка 350 · function

```
void UPVManualEditTool::PostUndo(bool bSuccess)
```

AST · строки 350–359

```
352 Если (!bSuccess)
354   Завершает вызов без значения
357 Вызывает GetNodeSettings()->PostEditChange()
358 Вызывает PreviewComponent->RebuildSkeleton()
```

<a id="sym-313926"></a>

## UPVManualEditTool::OnNodeSettingsChanged

Plugins/Experimental/ProceduralVegetationEditor/Source/ProceduralVegetationEditor/Private/Tools/NodeTools/PVManualEditTool.cpp, строка 361 · function

```
void UPVManualEditTool::OnNodeSettingsChanged(UPCGSettings * InNodeSettings,EPCGChangeType InChangeType)
```

AST · строки 361–400

```
363 Если (!IsToolInitialized())
365   Завершает вызов без значения
368 Если (InChangeType == EPCGChangeType::Settings)
370   Если (Selection->HasSelection())
372     Объявляет — const TObjectPtr<UPVManualEditSettings> ManualEditSettings = GetNodeSettings<UPVManualEditSettings>();
373     Объявляет — const FPVSkeletonSelectionParams& SelectionParams = ManualEditSettings->ManualEditSettings.SkeletonSelectionParams;
374     Объявляет — TArray<FVector3f>& Offsets = ManualEditSettings->ManualEditSettings.RelativeOffsets;
376     Вызывает Selection->ExtendSelection( SelectionParams.SkeletonSelectionMode, SelectionParams.SkeletonSelectionMode == ESkeletonSelectionMode::SelectByNeighbours ? static_cast<float>(SelectionParams.NumPointsSelection) : SelectionParams.SelectionDistance, Offsets, SelectionParams.SelectionFalloff )
385     Объявляет — const int32 SelectedPointIndex = Attributes.BranchPoints[Selection->GetSelectedBranchIndex()][Selection->GetSelectedBranchPointIndex()];
386     Объявляет — const int32 SelectedPointBudBumber = Attributes.PointBudNumber[SelectedPointIndex];
387     Объявляет — const FVector Position = FVector(Attributes.PointPosition[SelectedPointIndex] + Offsets[SelectedPointBudBumber]);
388     Вызывает CombinedGizmo->SetVisibility(true)
389     Вызывает CombinedGizmo->ReinitializeGizmoTransform(FTransform(Position))
391   Иначе
393     Вызывает CombinedGizmo->SetVisibility(false)
396 Иначе
396   Если (InChangeType == EPCGChangeType::ExternalModification)
398     Вызывает PreviewComponent->RebuildSkeleton()
```

<a id="sym-313927"></a>

## UPVManualEditTool::OnNodeExecuted

Plugins/Experimental/ProceduralVegetationEditor/Source/ProceduralVegetationEditor/Private/Tools/NodeTools/PVManualEditTool.cpp, строка 402 · function

```
void UPVManualEditTool::OnNodeExecuted()
```

Передаёт управление InitializeTool без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 402–405

```
404 Вызывает InitializeTool()
```

<a id="sym-313928"></a>

## UPVManualEditTool::InitializeTool

Plugins/Experimental/ProceduralVegetationEditor/Source/ProceduralVegetationEditor/Private/Tools/NodeTools/PVManualEditTool.cpp, строка 407 · function

```
void UPVManualEditTool::InitializeTool()
```

AST · строки 407–449

```
409 Если (!PreviewComponent)
411   Завершает вызов без значения
414 Объявляет — const TSharedPtr<FManagedArrayCollection>& CurrentCollection = GetCollection();
415 Если (CurrentCollection == nullptr || !Attributes.InitializeFromCollection(*CurrentCollection))
417   Вызывает Selection.Reset()
418   Вызывает PreviewComponent->SetVisibility(false)
419   Завершает вызов без значения
422 Записывает в Selection значение MakeUnique<FSkeletonPointsSelection>(CurrentCollection.Get())
423 Если (CombinedGizmo)
425   Вызывает CombinedGizmo->SetVisibility(false)
428 Объявляет — const TObjectPtr<UPVManualEditSettings> ManualEditSettings = GetNodeSettings<UPVManualEditSettings>();
430 Объявляет — TArray<FVector3f>& Offsets = ManualEditSettings->ManualEditSettings.RelativeOffsets;
431 Объявляет — TArray<bool>& RemovedPoints = ManualEditSettings->ManualEditSettings.RemovedPoints;
433 Если (const int32* MaxBudNumber = Algo::MaxElement(Attributes.PointBudNumber))
435   Если (Offsets.Num() < (*MaxBudNumber + 1))
437     Вызывает Offsets.SetNumZeroed(*MaxBudNumber + 1)
439   Если (RemovedPoints.Num() < (*MaxBudNumber + 1))
441     Вызывает RemovedPoints.SetNumZeroed(*MaxBudNumber + 1)
445 Вызывает PreviewComponent->SetVisibility(true)
446 Вызывает PreviewComponent->SetCollection(GetCollection().Get())
447 Вызывает PreviewComponent->SetBuildOctree(true)
448 Вызывает PreviewComponent->SetUseMeshPreview(true)
```

<a id="sym-313929"></a>

## UPVManualEditTool::IsToolInitialized

Plugins/Experimental/ProceduralVegetationEditor/Source/ProceduralVegetationEditor/Private/Tools/NodeTools/PVManualEditTool.cpp, строка 451 · function

```
bool UPVManualEditTool::IsToolInitialized() const
```

AST · строки 451–454

```
453 Возвращает HasCollection() && Attributes.IsValid() && Selection.IsValid()
```

<a id="sym-313930"></a>

## UPVManualEditTool::OnGizmoTransformBegin

Plugins/Experimental/ProceduralVegetationEditor/Source/ProceduralVegetationEditor/Private/Tools/NodeTools/PVManualEditTool.cpp, строка 456 · function

```
void UPVManualEditTool::OnGizmoTransformBegin(UTransformProxy * InTransformProxy)
```

AST · строки 456–466

```
458 Если (!IsToolInitialized())
460   Завершает вызов без значения
463 Вызывает GEditor->BeginTransaction(NSLOCTEXT("PVManualEditTool", "MoveTransform", "Move Transform"))
464 Записывает в bIsTransforming значение true
465 Вызывает NodeSettings->Modify()
```

<a id="sym-313931"></a>

## UPVManualEditTool::OnGizmoTransformChanged

Plugins/Experimental/ProceduralVegetationEditor/Source/ProceduralVegetationEditor/Private/Tools/NodeTools/PVManualEditTool.cpp, строка 468 · function

```
void UPVManualEditTool::OnGizmoTransformChanged(UTransformProxy * InTransformProxy,FTransform InTransform)
```

AST · строки 468–571

```
470 Если (!IsToolInitialized())
472   Завершает вызов без значения
475 Если (Selection->HasSelection())
477   Объявляет — const TObjectPtr<UPVManualEditSettings> ManualEditSettings = GetNodeSettings<UPVManualEditSettings>();
478   Объявляет — TArray<FVector3f>& Offsets = ManualEditSettings->ManualEditSettings.RelativeOffsets;
480   Объявляет — const int32 PrimarySelectedBranch = Selection->GetSelectedBranchIndex();
481   Объявляет — const int32 PrimarySelectedBranchPointIndex = Selection->GetSelectedBranchPointIndex();
483   Объявляет — const TArray<int32>& PrimaryBranchPoints = Attributes.BranchPoints[PrimarySelectedBranch];
484   Объявляет — const int32 PrimarySelectedPointIndex = PrimaryBranchPoints[PrimarySelectedBranchPointIndex];
485   Объявляет — const int32 PrimaryPointBudNumber = Attributes.PointBudNumber[PrimarySelectedPointIndex];
487   Объявляет — const FVector3f OriginalPosition = Attributes.PointPosition[PrimarySelectedPointIndex] + Offsets[PrimaryPointBudNumber];
488   Объявляет — const FVector3f NewPosition = FVector3f(InTransform.GetLocation());
489   Объявляет — const FVector3f Offset = NewPosition - OriginalPosition;
490   Если (!Offset.IsZero())
492     Перебор — for (const FSkeletonPointsSelection::FSelectedPoint& SelectedPoint : Selection->GetSelectedPoints())
496       Объявляет — const bool bIsTrunk = Attributes.BranchParents[SelectedPoint.BranchIndex] == 0;
497       Если (!bIsTrunk && SelectedPoint.BranchPointIndex == 0)
499         Переходит к следующей итерации — continue;
502       Объявляет — const TArray<int32>& BranchPoints = Attributes.BranchPoints[SelectedPoint.BranchIndex];
503       Объявляет — const int32 SelectedPointIndex = BranchPoints[SelectedPoint.BranchPointIndex];
504       Объявляет — const int32 SelectedPointBudNumber = Attributes.PointBudNumber[SelectedPointIndex];
505       Обновляет Offsets[SelectedPointBudNumber] операцией += с Offset * SelectedPoint.Weight
509   Объявляет — const FQuat4f CurrentRotation = FQuat4f(InTransform.GetRotation());
510   Объявляет — const FQuat4f DeltaRotation = CurrentRotation * PreviousRotation.Inverse();
511   Если (!DeltaRotation.IsIdentity())
513     Цикл — for (int32 BranchPointIndex = PrimarySelectedBranchPointIndex + 1; BranchPointIndex < PrimaryBranchPoints.Num(); BranchPointIndex++)
515       Объявляет — const int32 PointIndex = PrimaryBranchPoints[BranchPointIndex];
516       Объявляет — const int32 PointBudNumber = Attributes.PointBudNumber[PointIndex];
517       Объявляет — const FVector3f PointPosition = Attributes.PointPosition[PointIndex] + Offsets[PointBudNumber];
518       Объявляет — const FVector3f UpdatedPosition = OriginalPosition + DeltaRotation.RotateVector(PointPosition - OriginalPosition);
519       Объявляет — const FVector3f PointOffset = UpdatedPosition - PointPosition;
520       Обновляет Offsets[PointBudNumber] операцией += с PointOffset
523     Объявляет — const float PointLFR = Attributes.PointLengthFromRoot[PrimarySelectedPointIndex];
525     Перебор — for (int32 BranchChildNumber : PV::Tools::GetBranchImmediateChildren(Attributes, PrimarySelectedBranch))
527       Если (const int32 BranchIndex = Attributes.BranchNumber.Find(BranchChildNumber); BranchIndex != INDEX_NONE)
529         Объявляет — const TArray<int32>& ChildBranchPoints = Attributes.BranchPoints[BranchIndex];
530         Если (Attributes.PointLengthFromRoot[ChildBranchPoints[0]] > PointLFR)
534           Цикл — for (int32 ChildBranchPointIndexInArray = 1; ChildBranchPointIndexInArray < ChildBranchPoints.Num(); ChildBranchPointIndexInArray++)
537             Объявляет — const int32 ChildBranchPointIndex = ChildBranchPoints[ChildBranchPointIndexInArray];
538             Объявляет — const int32 ChildPointBudNumber = Attributes.PointBudNumber[ChildBranchPointIndex];
539             Объявляет — const FVector3f PointPosition = Attributes.PointPosition[ChildBranchPointIndex] + Offsets[ChildPointBudNumber];
540             Объявляет — const FVector3f UpdatedPosition = OriginalPosition + DeltaRotation.RotateVector(PointPosition - OriginalPosition);
541             Объявляет — const FVector3f PointOffset = UpdatedPosition - PointPosition;
542             Обновляет Offsets[ChildPointBudNumber] операцией += с PointOffset
545           Перебор — for (int32 SubBranchChildNumber : Attributes.BranchChildren[BranchIndex])
547             Если (const int32 SubBranchIndex = Attributes.BranchNumber.Find(SubBranchChildNumber); SubBranchIndex != INDEX_NONE)
549               Объявляет — const TArray<int32>& SubBranchPoints = Attributes.BranchPoints[SubBranchIndex];
552               Цикл — for (int32 SubBranchPointIndexInArray = 1; SubBranchPointIndexInArray < SubBranchPoints.Num(); SubBranchPointIndexInArray++)
555                 Объявляет — const int32 ChildSubBranchPointIndex = SubBranchPoints[SubBranchPointIndexInArray];
556                 Объявляет — const int32 SubPointBudNumber = Attributes.PointBudNumber[ChildSubBranchPointIndex];
557                 Объявляет — const FVector3f PointPosition = Attributes.PointPosition[ChildSubBranchPointIndex] + Offsets[SubPointBudNumber];
558                 Объявляет — const FVector3f UpdatedPosition = OriginalPosition + DeltaRotation.RotateVector(PointPosition - OriginalPosition);
559                 Объявляет — const FVector3f PointOffset = UpdatedPosition - PointPosition;
560                 Обновляет Offsets[SubPointBudNumber] операцией += с PointOffset
569   Записывает в PreviousRotation значение CurrentRotation
```

<a id="sym-313932"></a>

## UPVManualEditTool::OnGizmoTransformEnd

Plugins/Experimental/ProceduralVegetationEditor/Source/ProceduralVegetationEditor/Private/Tools/NodeTools/PVManualEditTool.cpp, строка 573 · function

```
void UPVManualEditTool::OnGizmoTransformEnd(UTransformProxy * InTransformProxy)
```

AST · строки 573–584

```
575 Если (!IsToolInitialized())
577   Завершает вызов без значения
580 Записывает в bIsTransforming значение false
581 Вызывает GEditor->EndTransaction()
582 Вызывает GetNodeSettings()->PostEditChange()
583 Вызывает PreviewComponent->RebuildSkeleton()
```

<a id="sym-313933"></a>

## UPVManualEditTool::RenderSelectionHighlights

Plugins/Experimental/ProceduralVegetationEditor/Source/ProceduralVegetationEditor/Private/Tools/NodeTools/PVManualEditTool.cpp, строка 586 · function

```
void UPVManualEditTool::RenderSelectionHighlights(FPrimitiveDrawInterface * PDI,const UPVManualEditSettings * ManualEditSettings,const int32 SelectedBranchIndex,const int32 SelectedBranchPointIndex)
```

AST · строки 586–661

```
593 Если (!IsToolInitialized())
595   Завершает вызов без значения
598 Объявляет — const TSet SelectedSet(Selection->GetSelectedPoints());
599 Объявляет — const TArray<bool>& RemovedPoints = ManualEditSettings->ManualEditSettings.RemovedPoints;
601 Объявляет — const int32 NumBranches = Attributes.BranchPoints.Num();
602 Цикл — for (int32 BranchIndex = 0; BranchIndex < NumBranches; ++BranchIndex)
604   Объявляет — const TArray<int32>& BranchPoints = Attributes.BranchPoints[BranchIndex];
606   Объявляет — FVector PrevPos = FVector::ZeroVector;
607   Объявляет — float PrevScale = 0.0f;
608   Объявляет — bool bHasPrev = false;
609   Объявляет — bool bPrevSelected = false;
611   Цикл — for (int32 BranchPointIndex = 0; BranchPointIndex < BranchPoints.Num(); ++BranchPointIndex)
613     Объявляет — const int32 PointIndex = BranchPoints[BranchPointIndex];
614     Если ( PV::Tools::IsPointRemoved(Attributes.PointBudNumber, RemovedPoints, PointIndex) || ( BranchPointIndex == 0 && BranchPoints.IsValidIndex(1) && PV::Tools::IsPointRemoved(Attributes.PointBudNumber, RemovedPoints, BranchPoints[1]) ) )
623       Выходит из ближайшего цикла или switch — break;
626     Объявляет — FVector CurPos;
627     Объявляет — float CurScale = 0.0f;
628     Если (!GetPointWorldPositionAndScale(BranchIndex, BranchPointIndex, CurPos, CurScale))
630       Записывает в bHasPrev значение false
631       Переходит к следующей итерации — continue;
634     Записывает в CurScale значение FMath::Max(CurScale, PV::EditorCommon::PointMinScale)
636     Объявляет — bool bPointSelected;
637     Если (bHoveringRotationGizmo)
639       Записывает в bPointSelected значение SelectedBranchIndex == BranchIndex && SelectedBranchPointIndex < BranchPointIndex
641     Иначе
643       Записывает в bPointSelected значение SelectedSet.Contains({BranchIndex, BranchPointIndex})
646     Если (bPointSelected)
648       Вызывает PV::Tools::DrawPointHighlight(PDI, CurPos, CurScale, PV::EditorCommon::SelectedHighlightColor)
650     Если (bHasPrev && (bPointSelected || bPrevSelected))
652       Вызывает PV::Tools::DrawEdgeHighlight(PDI, PrevPos, CurPos, PrevScale, CurScale, PV::EditorCommon::SelectedHighlightColor)
655     Записывает в PrevPos значение CurPos
656     Записывает в PrevScale значение CurScale
657     Записывает в bPrevSelected значение bPointSelected
658     Записывает в bHasPrev значение true
```

<a id="sym-313934"></a>

## UPVManualEditTool::RenderHoverHighlight

Plugins/Experimental/ProceduralVegetationEditor/Source/ProceduralVegetationEditor/Private/Tools/NodeTools/PVManualEditTool.cpp, строка 663 · function

```
void UPVManualEditTool::RenderHoverHighlight(FPrimitiveDrawInterface * PDI)
```

AST · строки 663–704

```
665 Объявляет — using namespace PV::EditorCommon;
668 Выбор ветви — switch (HoveredType)
670   Ветка PV::Tools::ESkeletonHoverType::Point
672     Объявляет — FVector Pos;
673     Объявляет — float Scale = 0.0f;
674     Если (GetPointWorldPositionAndScale(HoveredBranchIndex, HoveredBranchPointIndex, Pos, Scale))
676       Вызывает PV::Tools::DrawPointHighlight(PDI, Pos, FMath::Max(Scale, PV::EditorCommon::PointMinScale), HoverHighlightColor)
679     Выходит из ближайшего цикла или switch — break;
681   Ветка PV::Tools::ESkeletonHoverType::Edge
683     Объявляет — FVector PosA, PosB;
684     Объявляет — float ScaleA, ScaleB;
685     Если ( GetPointWorldPositionAndScale(HoveredBranchIndex, HoveredBranchPointIndex, PosA, ScaleA) && GetPointWorldPositionAndScale(HoveredBranchIndex, HoveredBranchPointIndex + 1, PosB, ScaleB) )
690       Вызывает PV::Tools::DrawEdgeHighlight( PDI, PosA, PosB, FMath::Max(ScaleA, PV::EditorCommon::PointMinScale), FMath::Max(ScaleB, PV::EditorCommon::PointMinScale), HoverHighlightColor )
698     Выходит из ближайшего цикла или switch — break;
700   Ветка PV::Tools::ESkeletonHoverType::None
701   Ветка default
702     Выходит из ближайшего цикла или switch — break;
```

<a id="sym-313935"></a>

## UPVManualEditTool::RenderInfluenceRadius

Plugins/Experimental/ProceduralVegetationEditor/Source/ProceduralVegetationEditor/Private/Tools/NodeTools/PVManualEditTool.cpp, строка 706 · function

```
void UPVManualEditTool::RenderInfluenceRadius(FPrimitiveDrawInterface * PDI,const float Radius)
```

AST · строки 706–730

```
708 Объявляет — using namespace PV::EditorCommon;
710 Если (!CombinedGizmo || !CombinedGizmo->IsVisible())
712   Завершает вызов без значения
715 Объявляет — const FTransform GizmoTransform = TransformProxy->GetTransform();
717 Объявляет — FTransform Transform = FTransform(FRotator(), GizmoTransform.GetLocation());
718 Вызывает DrawCircle(PDI, Transform.GetLocation(), Transform.GetScaledAxis(EAxis::X), Transform.GetScaledAxis(EAxis::Y), InfluenceRadiusColor, Radius, InfluenceRadiusNumSides, 0, HighlightLineThickness, 0.001f, false)
720 Вызывает DrawCircle(PDI, Transform.GetLocation(), Transform.GetScaledAxis(EAxis::X), Transform.GetScaledAxis(EAxis::Z), InfluenceRadiusColor, Radius, InfluenceRadiusNumSides, 0, HighlightLineThickness, 0.001f, false)
722 Вызывает DrawCircle(PDI, Transform.GetLocation(), Transform.GetScaledAxis(EAxis::Y), Transform.GetScaledAxis(EAxis::Z), InfluenceRadiusColor, Radius, InfluenceRadiusNumSides, 0, HighlightLineThickness, 0.001f, false)
725 Записывает в Transform значение FTransform(FRotator(0, 45, 0), GizmoTransform.GetLocation())
726 Вызывает DrawCircle(PDI, Transform.GetLocation(), Transform.GetScaledAxis(EAxis::X), Transform.GetScaledAxis(EAxis::Z), InfluenceRadiusColor, Radius, InfluenceRadiusNumSides, 0, HighlightLineThickness, 0.001f, false)
728 Вызывает DrawCircle(PDI, Transform.GetLocation(), Transform.GetScaledAxis(EAxis::Y), Transform.GetScaledAxis(EAxis::Z), InfluenceRadiusColor, Radius, InfluenceRadiusNumSides, 0, HighlightLineThickness, 0.001f, false)
```

<a id="sym-313936"></a>

## UPVManualEditTool::ApplySelectionAtClick

Plugins/Experimental/ProceduralVegetationEditor/Source/ProceduralVegetationEditor/Private/Tools/NodeTools/PVManualEditTool.cpp, строка 733 · function

```
void UPVManualEditTool::ApplySelectionAtClick(const int32 HitBranchIndex,const int32 HitBranchPointIndex)
```

AST · строки 733–757

```
735 Объявляет — const TObjectPtr<UPVManualEditSettings> ManualEditSettings = GetNodeSettings<UPVManualEditSettings>();
736 Объявляет — const FPVSkeletonSelectionParams& SelectionParams = ManualEditSettings->ManualEditSettings.SkeletonSelectionParams;
738 Вызывает Selection->SelectPoint(HitBranchIndex, HitBranchPointIndex)
740 Вызывает Selection->ExtendSelection( SelectionParams.SkeletonSelectionMode, SelectionParams.SkeletonSelectionMode == ESkeletonSelectionMode::SelectByNeighbours ? static_cast<float>(SelectionParams.NumPointsSelection) : SelectionParams.SelectionDistance, ManualEditSettings->ManualEditSettings.RelativeOffsets, SelectionParams.SelectionFalloff )
749 Объявляет — TArray<FVector3f>& Offsets = ManualEditSettings->ManualEditSettings.RelativeOffsets;
751 Объявляет — const int32 SelectedPointIndex = Attributes.BranchPoints[HitBranchIndex][HitBranchPointIndex];
752 Объявляет — const int32 SelectedPointBudNumber = Attributes.PointBudNumber[SelectedPointIndex];
753 Объявляет — const FVector Position = FVector(Attributes.PointPosition[SelectedPointIndex] + Offsets[SelectedPointBudNumber]);
754 Записывает в PreviousRotation значение FQuat4f::Identity
755 Вызывает CombinedGizmo->SetVisibility(true)
756 Вызывает CombinedGizmo->ReinitializeGizmoTransform(FTransform(Position))
```

<a id="sym-313937"></a>

## UPVManualEditTool::ApplyBranchRemovalAtClick

Plugins/Experimental/ProceduralVegetationEditor/Source/ProceduralVegetationEditor/Private/Tools/NodeTools/PVManualEditTool.cpp, строка 759 · function

```
void UPVManualEditTool::ApplyBranchRemovalAtClick(int32 HitBranchIndex,int32 HitBranchPointIndex)
```

AST · строки 759–835

```
761 Объявляет — const TObjectPtr<UPVManualEditSettings> ManualEditSettings = GetNodeSettings<UPVManualEditSettings>();
763 Записывает в PreviousRotation значение FQuat4f::Identity
764 Вызывает Selection->ClearSelection()
765 Вызывает CombinedGizmo->SetVisibility(false)
767 Объявляет — FScopedTransaction RemovalTransaction(NSLOCTEXT("PVManualEditTool", "RemovalTransaction", "Branch Removal"));
768 Вызывает NodeSettings->Modify()
770 Объявляет — TArray<bool>& RemovedPoints = ManualEditSettings->ManualEditSettings.RemovedPoints;
772 Объявляет — const TArray<int32>& BranchPoints = Attributes.BranchPoints[HitBranchIndex];
774 Объявляет — int32 StartIndex = ManualEditSettings->ManualEditSettings.BranchRemovalParams.BranchRemovalMode == EBranchRemovalMode::TrimBranch ? HitBranchPointIndex : 0;
779 Объявляет — bool bNextPointRemoved = false;
780 Если (BranchPoints.IsValidIndex(StartIndex + 1))
782   Объявляет — const int32 NextPointBudNumber = Attributes.PointBudNumber[BranchPoints[StartIndex + 1]];
783   Записывает в bNextPointRemoved значение RemovedPoints[NextPointBudNumber]
785 Если (StartIndex > 0 && StartIndex < BranchPoints.Num() - 1 && !bNextPointRemoved)
789   Обновляет StartIndex операцией += с 1
791 Если (StartIndex <= 1)
793   Записывает в StartIndex значение 1
796 Цикл — for (int32 BranchPointIndex = StartIndex; BranchPointIndex < BranchPoints.Num(); BranchPointIndex++)
798   Объявляет — const int32 PointIndex = BranchPoints[BranchPointIndex];
799   Объявляет — const int32 PointBudNumber = Attributes.PointBudNumber[PointIndex];
800   Записывает в RemovedPoints[PointBudNumber] значение true
803 Объявляет — const int32 RemovedPointIndex = BranchPoints[StartIndex];
804 Объявляет — const float PointLFR = Attributes.PointLengthFromRoot[RemovedPointIndex];
805 Перебор — for (int32 BranchChildNumber : PV::Tools::GetBranchImmediateChildren(Attributes, HitBranchIndex))
807   Если (const int32 BranchIndex = Attributes.BranchNumber.Find(BranchChildNumber); BranchIndex != INDEX_NONE)
809     Объявляет — const TArray<int32>& ChildBranchPoints = Attributes.BranchPoints[BranchIndex];
810     Если (Attributes.PointLengthFromRoot[ChildBranchPoints[0]] >= PointLFR)
812       Перебор — for (const int32 ChildBranchPointIndex : ChildBranchPoints)
814         Объявляет — const int32 ChildPointBudNumber = Attributes.PointBudNumber[ChildBranchPointIndex];
815         Записывает в RemovedPoints[ChildPointBudNumber] значение true
818       Перебор — for (int32 SubBranchChildNumber : Attributes.BranchChildren[BranchIndex])
820         Если (const int32 SubBranchIndex = Attributes.BranchNumber.Find(SubBranchChildNumber); SubBranchIndex != INDEX_NONE)
822           Перебор — for (const int32 ChildSubBranchPointIndex : Attributes.BranchPoints[SubBranchIndex])
824             Объявляет — const int32 SubBranchChildPointBudNumber = Attributes.PointBudNumber[ChildSubBranchPointIndex];
825             Записывает в RemovedPoints[SubBranchChildPointBudNumber] значение true
833 Вызывает GetNodeSettings()->PostEditChange()
834 Вызывает PreviewComponent->RebuildSkeleton()
```

<a id="sym-313938"></a>

## UPVManualEditTool::GetPointWorldPositionAndScale

Plugins/Experimental/ProceduralVegetationEditor/Source/ProceduralVegetationEditor/Private/Tools/NodeTools/PVManualEditTool.cpp, строка 837 · function

```
bool UPVManualEditTool::GetPointWorldPositionAndScale(const int32 BranchIndex,const int32 BranchPointIndex,FVector & OutPosition,float & OutScale)
```

AST · строки 837–851

```
844 Если (!HasCollection())
846   Возвращает false
848 Объявляет — const TObjectPtr<UPVManualEditSettings> ManualEditSettings = GetNodeSettings<UPVManualEditSettings>();
849 Объявляет — const TArray<FVector3f>& Offsets = ManualEditSettings->ManualEditSettings.RelativeOffsets;
850 Возвращает PV::Tools::GetPointWorldPositionAndScale(Attributes, Offsets, BranchIndex, BranchPointIndex, OutPosition, OutScale)
```

<a id="sym-313939"></a>

## UPVManualEditTool::UPVManualEditTool

Plugins/Experimental/ProceduralVegetationEditor/Source/ProceduralVegetationEditor/Private/Tools/NodeTools/PVManualEditTool.h, строка 40 · prototype

```
UPVManualEditTool::UPVManualEditTool()
```

[Разбор связанной реализации](symbols-0314.md#sym-313912)

<a id="sym-313940"></a>

## UPVManualEditTool::Setup

Plugins/Experimental/ProceduralVegetationEditor/Source/ProceduralVegetationEditor/Private/Tools/NodeTools/PVManualEditTool.h, строка 43 · prototype

```
void UPVManualEditTool::Setup()
```

[Разбор связанной реализации](symbols-0314.md#sym-313913)

Комментарий исходника

```
~Begin UInteractiveTool Interface
```

<a id="sym-313941"></a>

## UPVManualEditTool::OnTick

Plugins/Experimental/ProceduralVegetationEditor/Source/ProceduralVegetationEditor/Private/Tools/NodeTools/PVManualEditTool.h, строка 44 · prototype

```
void UPVManualEditTool::OnTick(float DeltaTime)
```

[Разбор связанной реализации](symbols-0314.md#sym-313915)

<a id="sym-313942"></a>

## UPVManualEditTool::Render

Plugins/Experimental/ProceduralVegetationEditor/Source/ProceduralVegetationEditor/Private/Tools/NodeTools/PVManualEditTool.h, строка 45 · prototype

```
void UPVManualEditTool::Render(IToolsContextRenderAPI * RenderAPI)
```

[Разбор связанной реализации](symbols-0314.md#sym-313916)

<a id="sym-313943"></a>

## UPVManualEditTool::Shutdown

Plugins/Experimental/ProceduralVegetationEditor/Source/ProceduralVegetationEditor/Private/Tools/NodeTools/PVManualEditTool.h, строка 46 · prototype

```
void UPVManualEditTool::Shutdown(EToolShutdownType ShutdownType)
```

[Разбор связанной реализации](symbols-0314.md#sym-313917)

<a id="sym-313944"></a>

## UPVManualEditTool::IsHitByClick

Plugins/Experimental/ProceduralVegetationEditor/Source/ProceduralVegetationEditor/Private/Tools/NodeTools/PVManualEditTool.h, строка 50 · prototype

```
FInputRayHit UPVManualEditTool::IsHitByClick(const FInputDeviceRay & ClickPos)
```

[Разбор связанной реализации](symbols-0314.md#sym-313918)

Комментарий исходника

```
~Begin IClickBehaviorTarget Interface
```

<a id="sym-313945"></a>

## UPVManualEditTool::OnClicked

Plugins/Experimental/ProceduralVegetationEditor/Source/ProceduralVegetationEditor/Private/Tools/NodeTools/PVManualEditTool.h, строка 51 · prototype

```
void UPVManualEditTool::OnClicked(const FInputDeviceRay & ClickPos)
```

[Разбор связанной реализации](symbols-0314.md#sym-313919)

<a id="sym-313946"></a>

## UPVManualEditTool::BeginHoverSequenceHitTest

Plugins/Experimental/ProceduralVegetationEditor/Source/ProceduralVegetationEditor/Private/Tools/NodeTools/PVManualEditTool.h, строка 55 · prototype

```
FInputRayHit UPVManualEditTool::BeginHoverSequenceHitTest(const FInputDeviceRay & PressPos)
```

[Разбор связанной реализации](symbols-0314.md#sym-313920)

Комментарий исходника

```
~Begin IHoverBehaviorTarget Interface
```

<a id="sym-313947"></a>

## UPVManualEditTool::OnBeginHover

Plugins/Experimental/ProceduralVegetationEditor/Source/ProceduralVegetationEditor/Private/Tools/NodeTools/PVManualEditTool.h, строка 56 · prototype

```
void UPVManualEditTool::OnBeginHover(const FInputDeviceRay & DevicePos)
```

[Разбор связанной реализации](symbols-0314.md#sym-313921)

<a id="sym-313948"></a>

## UPVManualEditTool::OnUpdateHover

Plugins/Experimental/ProceduralVegetationEditor/Source/ProceduralVegetationEditor/Private/Tools/NodeTools/PVManualEditTool.h, строка 57 · prototype

```
bool UPVManualEditTool::OnUpdateHover(const FInputDeviceRay & DevicePos)
```

[Разбор связанной реализации](symbols-0314.md#sym-313922)

<a id="sym-313949"></a>

## UPVManualEditTool::OnEndHover

Plugins/Experimental/ProceduralVegetationEditor/Source/ProceduralVegetationEditor/Private/Tools/NodeTools/PVManualEditTool.h, строка 58 · prototype

```
void UPVManualEditTool::OnEndHover()
```

[Разбор связанной реализации](symbols-0314.md#sym-313923)

<a id="sym-313950"></a>

## UPVManualEditTool::MatchesContext

Plugins/Experimental/ProceduralVegetationEditor/Source/ProceduralVegetationEditor/Private/Tools/NodeTools/PVManualEditTool.h, строка 62 · prototype

```
bool UPVManualEditTool::MatchesContext(const FTransactionContext & InContext,const TArray<TPair<UObject *,FTransactionObjectEvent>> & TransactionObjectContexts) const
```

[Разбор связанной реализации](symbols-0314.md#sym-313924)

Комментарий исходника

```
~Begin FEditorUndoClient Interface
```

<a id="sym-313951"></a>

## UPVManualEditTool::PostUndo

Plugins/Experimental/ProceduralVegetationEditor/Source/ProceduralVegetationEditor/Private/Tools/NodeTools/PVManualEditTool.h, строка 66 · prototype

```
void UPVManualEditTool::PostUndo(bool bSuccess)
```

[Разбор связанной реализации](symbols-0314.md#sym-313925)

<a id="sym-313952"></a>

## UPVManualEditTool::OnNodeSettingsChanged

Plugins/Experimental/ProceduralVegetationEditor/Source/ProceduralVegetationEditor/Private/Tools/NodeTools/PVManualEditTool.h, строка 71 · prototype

```
void UPVManualEditTool::OnNodeSettingsChanged(UPCGSettings * InNodeSettings,EPCGChangeType InChangeType)
```

[Разбор связанной реализации](symbols-0314.md#sym-313926)

Комментарий исходника

```
~Begin UPCGAssetEditorInteractiveTool Interface
```

<a id="sym-313953"></a>

## UPVManualEditTool::OnNodeExecuted

Plugins/Experimental/ProceduralVegetationEditor/Source/ProceduralVegetationEditor/Private/Tools/NodeTools/PVManualEditTool.h, строка 75 · prototype

```
void UPVManualEditTool::OnNodeExecuted()
```

[Разбор связанной реализации](symbols-0314.md#sym-313927)

Комментарий исходника

```
~Begin UPVBaseInteractiveTool Interface
```

<a id="sym-313954"></a>

## UPVManualEditTool::InitializeTool

Plugins/Experimental/ProceduralVegetationEditor/Source/ProceduralVegetationEditor/Private/Tools/NodeTools/PVManualEditTool.h, строка 79 · prototype

```
void UPVManualEditTool::InitializeTool()
```

[Разбор связанной реализации](symbols-0314.md#sym-313928)

<a id="sym-313955"></a>

## UPVManualEditTool::IsToolInitialized

Plugins/Experimental/ProceduralVegetationEditor/Source/ProceduralVegetationEditor/Private/Tools/NodeTools/PVManualEditTool.h, строка 80 · prototype

```
bool UPVManualEditTool::IsToolInitialized() const
```

[Разбор связанной реализации](symbols-0314.md#sym-313929)

<a id="sym-313956"></a>

## UPVManualEditTool::OnGizmoTransformBegin

Plugins/Experimental/ProceduralVegetationEditor/Source/ProceduralVegetationEditor/Private/Tools/NodeTools/PVManualEditTool.h, строка 82 · prototype

```
void UPVManualEditTool::OnGizmoTransformBegin(UTransformProxy * TransformProxy)
```

[Разбор связанной реализации](symbols-0314.md#sym-313930)

<a id="sym-313957"></a>

## UPVManualEditTool::OnGizmoTransformChanged

Plugins/Experimental/ProceduralVegetationEditor/Source/ProceduralVegetationEditor/Private/Tools/NodeTools/PVManualEditTool.h, строка 83 · prototype

```
void UPVManualEditTool::OnGizmoTransformChanged(UTransformProxy * TransformProxy,FTransform Transform)
```

[Разбор связанной реализации](symbols-0314.md#sym-313931)

<a id="sym-313958"></a>

## UPVManualEditTool::OnGizmoTransformEnd

Plugins/Experimental/ProceduralVegetationEditor/Source/ProceduralVegetationEditor/Private/Tools/NodeTools/PVManualEditTool.h, строка 84 · prototype

```
void UPVManualEditTool::OnGizmoTransformEnd(UTransformProxy * TransformProxy)
```

[Разбор связанной реализации](symbols-0314.md#sym-313932)

<a id="sym-313959"></a>

## UPVManualEditTool::RenderSelectionHighlights

Plugins/Experimental/ProceduralVegetationEditor/Source/ProceduralVegetationEditor/Private/Tools/NodeTools/PVManualEditTool.h, строка 87 · prototype

```
void UPVManualEditTool::RenderSelectionHighlights(FPrimitiveDrawInterface * PDI,const UPVManualEditSettings * ManualEditSettings,int32 SelectedBranchIndex,int32 SelectedBranchPointIndex)
```

[Разбор связанной реализации](symbols-0314.md#sym-313933)

Комментарий исходника

```
--- Render passes ---
```

<a id="sym-313960"></a>

## UPVManualEditTool::RenderHoverHighlight

Plugins/Experimental/ProceduralVegetationEditor/Source/ProceduralVegetationEditor/Private/Tools/NodeTools/PVManualEditTool.h, строка 93 · prototype

```
void UPVManualEditTool::RenderHoverHighlight(FPrimitiveDrawInterface * PDI)
```

[Разбор связанной реализации](symbols-0314.md#sym-313934)

<a id="sym-313961"></a>

## UPVManualEditTool::RenderInfluenceRadius

Plugins/Experimental/ProceduralVegetationEditor/Source/ProceduralVegetationEditor/Private/Tools/NodeTools/PVManualEditTool.h, строка 94 · prototype

```
void UPVManualEditTool::RenderInfluenceRadius(FPrimitiveDrawInterface * PDI,const float Radius)
```

[Разбор связанной реализации](symbols-0314.md#sym-313935)

<a id="sym-313962"></a>

## UPVManualEditTool::ApplySelectionAtClick

Plugins/Experimental/ProceduralVegetationEditor/Source/ProceduralVegetationEditor/Private/Tools/NodeTools/PVManualEditTool.h, строка 97 · prototype

```
void UPVManualEditTool::ApplySelectionAtClick(int32 HitBranchIndex,int32 HitBranchPointIndex)
```

[Разбор связанной реализации](symbols-0314.md#sym-313936)

Комментарий исходника

```
--- OnClicked mode dispatch ---
```

<a id="sym-313963"></a>

## UPVManualEditTool::ApplyBranchRemovalAtClick

Plugins/Experimental/ProceduralVegetationEditor/Source/ProceduralVegetationEditor/Private/Tools/NodeTools/PVManualEditTool.h, строка 98 · prototype

```
void UPVManualEditTool::ApplyBranchRemovalAtClick(int32 HitBranchIndex,int32 HitBranchPointIndex)
```

[Разбор связанной реализации](symbols-0314.md#sym-313937)

<a id="sym-313964"></a>

## UPVManualEditTool::GetPointWorldPositionAndScale

Plugins/Experimental/ProceduralVegetationEditor/Source/ProceduralVegetationEditor/Private/Tools/NodeTools/PVManualEditTool.h, строка 101 · prototype

```
bool UPVManualEditTool::GetPointWorldPositionAndScale(int32 BranchIndex,int32 BranchPointIndex,FVector & OutPosition,float & OutScale)
```

[Разбор связанной реализации](symbols-0314.md#sym-313938)

Комментарий исходника

```
Compute the world-space position and per-point scale for (BranchIndex, BranchPointIndex). Mirrors RebuildPreviewMesh's lookup.
```

<a id="sym-313965"></a>

## UPVBaseInteractiveTool::Setup

Plugins/Experimental/ProceduralVegetationEditor/Source/ProceduralVegetationEditor/Private/Tools/PVBaseInteractiveTool.cpp, строка 24 · function

```
void UPVBaseInteractiveTool::Setup()
```

AST · строки 24–72

```
26 Вызывает Super::Setup()
28 Если (!ExecutionSource)
30   Завершает вызов без значения
33 Записывает в InteractiveToolsContext значение Cast<UEditorInteractiveToolsContext>(GetToolManager()->GetOuter())
34 Вызывает check(InteractiveToolsContext)
35 Записывает в TargetWorld значение GetToolManager()->GetWorld()
37 Записывает в NodeSettings значение Cast<UPVBaseSettings>(NodeToolContext->NodeSettings)
39 Если (ensureMsgf(TargetWorld, TEXT("Target World should be valid when setting up a PV tool")))
41   Объявляет — FActorSpawnParameters Params;
42   Записывает в Params.ObjectFlags значение RF_Transient
43   Записывает в Params.bHideFromSceneOutliner значение false
44   Записывает в PreviewActor значение TargetWorld->SpawnActor<AActor>(Params)
46   Объявляет — USceneComponent* Root = NewObject<USceneComponent>(PreviewActor, TEXT("PVToolPreviewRoot"), RF_Transient);
47   Вызывает Root->RegisterComponent()
48   Вызывает PreviewActor->SetRootComponent(Root)
51 Объявляет — IPCGBaseSubsystem* Subsystem = ExecutionSource->GetExecutionState().GetSubsystem();
52 Вызывает check(Subsystem)
53 Вызывает Subsystem->GetOnPCGSourceGenerationDone().AddUObject(this, &UPVBaseInteractiveTool::OnGraphExecuted)
55 Объявляет — const FPCGGraphExecutionInspection& Inspection = ExecutionSource->GetExecutionState().GetInspection();
56 Объявляет — const UPVToolContextObject* PVToolContext = InteractiveToolsContext->ContextObjectStore->FindContext<UPVToolContextObject>();
57 Если (!PVToolContext)
59   Завершает вызов без значения
62 Вызывает Inspection.InspectData( PVToolContext->InspectionStack, [this](const FPCGDataCollection& Data) { if (Data.TaggedData.Num()) { CacheData(Data.TaggedData); } } )
```

<a id="sym-313966"></a>

## UPVBaseInteractiveTool::Setup::__anon5df79ac50102

Plugins/Experimental/ProceduralVegetationEditor/Source/ProceduralVegetationEditor/Private/Tools/PVBaseInteractiveTool.cpp, строка 65 · function

```
UPVBaseInteractiveTool::Setup::__anon5df79ac50102(const FPCGDataCollection& Data)
```

Лямбда AST · строки 65–70

```
64 Захват лямбды — [this]
66 Если (Data.TaggedData.Num())
68   Вызывает CacheData(Data.TaggedData)
```

<a id="sym-313967"></a>

## UPVBaseInteractiveTool::Shutdown

Plugins/Experimental/ProceduralVegetationEditor/Source/ProceduralVegetationEditor/Private/Tools/PVBaseInteractiveTool.cpp, строка 74 · function

```
void UPVBaseInteractiveTool::Shutdown(EToolShutdownType ShutdownType)
```

AST · строки 74–99

```
76 Если (IPCGBaseSubsystem* Subsystem = ExecutionSource ? ExecutionSource->GetExecutionState().GetSubsystem() : nullptr)
78   Вызывает Subsystem->GetOnPCGSourceGenerationDone().RemoveAll(this)
81 Записывает в InputData значение nullptr
83 Если (PreviewActor)
85   Если (USceneComponent* const RootComponent = PreviewActor->GetRootComponent())
87     Вызывает RootComponent->DestroyComponent()
89   Вызывает PreviewActor->Destroy()
90   Записывает в PreviewActor значение nullptr
93 Если (NodeSettings)
95   Вызывает NodeSettings->OnSettingsChangedDelegate.RemoveAll(this)
98 Вызывает Super::Shutdown(ShutdownType)
```

<a id="sym-313968"></a>

## UPVBaseInteractiveTool::RequestShutdown

Plugins/Experimental/ProceduralVegetationEditor/Source/ProceduralVegetationEditor/Private/Tools/PVBaseInteractiveTool.cpp, строка 101 · function

```
void UPVBaseInteractiveTool::RequestShutdown(const EToolShutdownType ShutdownType)
```

AST · строки 101–104

```
103 Вызывает GetToolManager()->PostActiveToolShutdownRequest(this, ShutdownType)
```

<a id="sym-313969"></a>

## UPVBaseInteractiveTool::GetTargetWorld

Plugins/Experimental/ProceduralVegetationEditor/Source/ProceduralVegetationEditor/Private/Tools/PVBaseInteractiveTool.cpp, строка 106 · function

```
TObjectPtr<UWorld> UPVBaseInteractiveTool::GetTargetWorld()
```

AST · строки 106–109

```
108 Возвращает TargetWorld
```

<a id="sym-313970"></a>

## UPVBaseInteractiveTool::HasCollection

Plugins/Experimental/ProceduralVegetationEditor/Source/ProceduralVegetationEditor/Private/Tools/PVBaseInteractiveTool.cpp, строка 111 · function

```
bool UPVBaseInteractiveTool::HasCollection() const
```

Результат определяет оператор != для левого операнда InputData и правого операнда nullptr.

AST · строки 111–114

```
113 Возвращает InputData != nullptr
```

<a id="sym-313971"></a>

## UPVBaseInteractiveTool::GetCollection

Plugins/Experimental/ProceduralVegetationEditor/Source/ProceduralVegetationEditor/Private/Tools/PVBaseInteractiveTool.cpp, строка 116 · function

```
const TSharedPtr<FManagedArrayCollection> & UPVBaseInteractiveTool::GetCollection() const
```

Границы Ctags · строки 116–120

```
118 Объявляет — static const TSharedPtr<FManagedArrayCollection> NullData(nullptr);
119 Возвращает InputData != nullptr ? InputData->GetSharedCollection() : NullData
```

<a id="sym-313972"></a>

## UPVBaseInteractiveTool::OnGraphExecuted

Plugins/Experimental/ProceduralVegetationEditor/Source/ProceduralVegetationEditor/Private/Tools/PVBaseInteractiveTool.cpp, строка 122 · function

```
void UPVBaseInteractiveTool::OnGraphExecuted(IPCGBaseSubsystem * InSubsystem,IPCGGraphExecutionSource * InExecutionSource,EPCGGenerationStatus InGenerationStatus)
```

AST · строки 122–160

```
128 Если (InExecutionSource != ExecutionSource || InGenerationStatus != EPCGGenerationStatus::Completed)
130   Завершает вызов без значения
133 Объявляет — const FPCGGraphExecutionInspection& Inspection = InExecutionSource->GetExecutionState().GetInspection();
135 Объявляет — const UPVToolContextObject* PVToolContext = GetToolManager()->GetContextObjectStore()->FindContext<UPVToolContextObject>();
136 Если (!PVToolContext)
138   Записывает в InputData значение nullptr
139   Завершает вызов без значения
142 Объявляет — const bool bHasData = Inspection.InspectData( PVToolContext->InspectionStack, [this](const FPCGDataCollection& Data) { if (Data.TaggedData.Num()) { if (CacheData(Data.TaggedData)) { OnNodeExecuted(); } } } );
156 Если (!bHasData)
158   Записывает в InputData значение nullptr
```

<a id="sym-313973"></a>

## UPVBaseInteractiveTool::OnGraphExecuted::__anon5df79ac50202

Plugins/Experimental/ProceduralVegetationEditor/Source/ProceduralVegetationEditor/Private/Tools/PVBaseInteractiveTool.cpp, строка 145 · function

```
UPVBaseInteractiveTool::OnGraphExecuted::__anon5df79ac50202(const FPCGDataCollection& Data)
```

Лямбда AST · строки 145–153

```
144 Захват лямбды — [this]
146 Если (Data.TaggedData.Num())
148   Если (CacheData(Data.TaggedData))
150     Вызывает OnNodeExecuted()
```

<a id="sym-313974"></a>

## UPVBaseInteractiveTool::CacheData

Plugins/Experimental/ProceduralVegetationEditor/Source/ProceduralVegetationEditor/Private/Tools/PVBaseInteractiveTool.cpp, строка 162 · function

```
bool UPVBaseInteractiveTool::CacheData(const TArray<FPCGTaggedData> & InTaggedData)
```

AST · строки 162–175

```
164 Перебор — for (const FPCGTaggedData& TaggedData : InTaggedData)
166   Объявляет — const UPVData* PVData = Cast<UPVData>(TaggedData.Data.Get());
167   Если (PVData != nullptr && InputData != PVData)
169     Записывает в InputData значение PVData
170     Возвращает true
174 Возвращает false
```

<a id="sym-313975"></a>

## UPVBaseInteractiveTool::Setup

Plugins/Experimental/ProceduralVegetationEditor/Source/ProceduralVegetationEditor/Private/Tools/PVBaseInteractiveTool.h, строка 25 · prototype

```
void UPVBaseInteractiveTool::Setup()
```

[Разбор связанной реализации](symbols-0314.md#sym-313965)

<a id="sym-313976"></a>

## UPVBaseInteractiveTool::Shutdown

Plugins/Experimental/ProceduralVegetationEditor/Source/ProceduralVegetationEditor/Private/Tools/PVBaseInteractiveTool.h, строка 26 · prototype

```
void UPVBaseInteractiveTool::Shutdown(EToolShutdownType ShutdownType)
```

[Разбор связанной реализации](symbols-0314.md#sym-313967)

<a id="sym-313977"></a>

## UPVBaseInteractiveTool::RequestShutdown

Plugins/Experimental/ProceduralVegetationEditor/Source/ProceduralVegetationEditor/Private/Tools/PVBaseInteractiveTool.h, строка 28 · prototype

```
void UPVBaseInteractiveTool::RequestShutdown(EToolShutdownType ShutdownType)
```

[Разбор связанной реализации](symbols-0314.md#sym-313968)

<a id="sym-313978"></a>

## UPVBaseInteractiveTool::GetTargetWorld

Plugins/Experimental/ProceduralVegetationEditor/Source/ProceduralVegetationEditor/Private/Tools/PVBaseInteractiveTool.h, строка 30 · prototype

```
TObjectPtr<UWorld> UPVBaseInteractiveTool::GetTargetWorld()
```

[Разбор связанной реализации](symbols-0314.md#sym-313969)

<a id="sym-313979"></a>

## UPVBaseInteractiveTool::HasCollection

Plugins/Experimental/ProceduralVegetationEditor/Source/ProceduralVegetationEditor/Private/Tools/PVBaseInteractiveTool.h, строка 32 · prototype

```
bool UPVBaseInteractiveTool::HasCollection() const
```

[Разбор связанной реализации](symbols-0314.md#sym-313970)

<a id="sym-313980"></a>

## UPVBaseInteractiveTool::GetCollection

Plugins/Experimental/ProceduralVegetationEditor/Source/ProceduralVegetationEditor/Private/Tools/PVBaseInteractiveTool.h, строка 33 · prototype

```
const TSharedPtr<FManagedArrayCollection> & UPVBaseInteractiveTool::GetCollection() const
```

[Разбор связанной реализации](symbols-0314.md#sym-313971)

<a id="sym-313981"></a>

## UPVBaseInteractiveTool::GetNodeSettings

Plugins/Experimental/ProceduralVegetationEditor/Source/ProceduralVegetationEditor/Private/Tools/PVBaseInteractiveTool.h, строка 36 · function

```
TObjectPtr<T> UPVBaseInteractiveTool::GetNodeSettings()
```

AST · строки 36–36

```
36 Возвращает CastChecked<T>(NodeSettings)
```

<a id="sym-313982"></a>

## UPVBaseInteractiveTool::GetNodeSettings

Plugins/Experimental/ProceduralVegetationEditor/Source/ProceduralVegetationEditor/Private/Tools/PVBaseInteractiveTool.h, строка 39 · function

```
TObjectPtr<const T> UPVBaseInteractiveTool::GetNodeSettings() const
```

AST · строки 39–39

```
39 Возвращает CastChecked<const T>(NodeSettings)
```

<a id="sym-313983"></a>

## UPVBaseInteractiveTool::OnNodeExecuted

Plugins/Experimental/ProceduralVegetationEditor/Source/ProceduralVegetationEditor/Private/Tools/PVBaseInteractiveTool.h, строка 42 · function

```
void UPVBaseInteractiveTool::OnNodeExecuted()
```

AST · строки 42–42

```
42 Пустое тело функции.
```

<a id="sym-313984"></a>

## UPVBaseInteractiveTool::OnGraphExecuted

Plugins/Experimental/ProceduralVegetationEditor/Source/ProceduralVegetationEditor/Private/Tools/PVBaseInteractiveTool.h, строка 45 · prototype

```
void UPVBaseInteractiveTool::OnGraphExecuted(IPCGBaseSubsystem * InSubsystem,IPCGGraphExecutionSource * InExecutionSource,EPCGGenerationStatus InGenerationStatus)
```

[Разбор связанной реализации](symbols-0314.md#sym-313972)

<a id="sym-313985"></a>

## UPVBaseInteractiveTool::CacheData

Plugins/Experimental/ProceduralVegetationEditor/Source/ProceduralVegetationEditor/Private/Tools/PVBaseInteractiveTool.h, строка 47 · prototype

```
bool UPVBaseInteractiveTool::CacheData(const TArray<FPCGTaggedData> & InTaggedData)
```

[Разбор связанной реализации](symbols-0314.md#sym-313974)

<a id="sym-313986"></a>

## DEFINE_LOG_CATEGORY

Plugins/Experimental/ProceduralVegetationEditor/Source/ProceduralVegetationEditor/Private/Visualizations/DebugVisualization/PVDebugVisualizationBase.cpp, строка 23 · prototype

```
DEFINE_LOG_CATEGORY(LogPVDebugVisualization)
```

[Одноимённые определения макроса](macros.md#macro-422)

<a id="sym-313987"></a>

## PVE::AttributeToString::AttributeValueToString

Plugins/Experimental/ProceduralVegetationEditor/Source/ProceduralVegetationEditor/Private/Visualizations/DebugVisualization/PVDebugVisualizationBase.cpp, строка 27 · function

```
FString PVE::AttributeToString::AttributeValueToString(const float & Value)
```

Возвращает результат FString::SanitizeFloat с аргументами Value, 2. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 27–27

```
27 Возвращает FString::SanitizeFloat(Value, 2)
```

<a id="sym-313988"></a>

## PVE::AttributeToString::AttributeValueToString

Plugins/Experimental/ProceduralVegetationEditor/Source/ProceduralVegetationEditor/Private/Visualizations/DebugVisualization/PVDebugVisualizationBase.cpp, строка 28 · function

```
FString PVE::AttributeToString::AttributeValueToString(const double & Value)
```

Возвращает результат FString::SanitizeFloat с аргументами Value, 2. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 28–28

```
28 Возвращает FString::SanitizeFloat(Value, 2)
```

<a id="sym-313989"></a>

## PVE::AttributeToString::AttributeValueToString

Plugins/Experimental/ProceduralVegetationEditor/Source/ProceduralVegetationEditor/Private/Visualizations/DebugVisualization/PVDebugVisualizationBase.cpp, строка 29 · function

```
FString PVE::AttributeToString::AttributeValueToString(const uint8 & Value)
```

AST · строки 29–29

```
29 Возвращает FString::FromInt((int32)Value)
```

<a id="sym-313990"></a>

## PVE::AttributeToString::AttributeValueToString

Plugins/Experimental/ProceduralVegetationEditor/Source/ProceduralVegetationEditor/Private/Visualizations/DebugVisualization/PVDebugVisualizationBase.cpp, строка 30 · function

```
FString PVE::AttributeToString::AttributeValueToString(const int32 & Value)
```

Возвращает результат FString::FromInt с аргументами Value. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 30–30

```
30 Возвращает FString::FromInt(Value)
```

<a id="sym-313991"></a>

## PVE::AttributeToString::AttributeValueToString

Plugins/Experimental/ProceduralVegetationEditor/Source/ProceduralVegetationEditor/Private/Visualizations/DebugVisualization/PVDebugVisualizationBase.cpp, строка 31 · function

```
FString PVE::AttributeToString::AttributeValueToString(const FString & Value)
```

AST · строки 31–31

```
31 Возвращает Value
```

<a id="sym-313992"></a>

## PVE::AttributeToString::AttributeValueToString

Plugins/Experimental/ProceduralVegetationEditor/Source/ProceduralVegetationEditor/Private/Visualizations/DebugVisualization/PVDebugVisualizationBase.cpp, строка 32 · function

```
FString PVE::AttributeToString::AttributeValueToString(const FName & Value)
```

Возвращает результат Value.ToString без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 32–32

```
32 Возвращает Value.ToString()
```

<a id="sym-313993"></a>

## PVE::AttributeToString::AttributeValueToString

Plugins/Experimental/ProceduralVegetationEditor/Source/ProceduralVegetationEditor/Private/Visualizations/DebugVisualization/PVDebugVisualizationBase.cpp, строка 33 · function

```
FString PVE::AttributeToString::AttributeValueToString(const FLinearColor & Value)
```

Возвращает результат Value.ToString без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 33–33

```
33 Возвращает Value.ToString()
```

<a id="sym-313994"></a>

## PVE::AttributeToString::AttributeValueToString

Plugins/Experimental/ProceduralVegetationEditor/Source/ProceduralVegetationEditor/Private/Visualizations/DebugVisualization/PVDebugVisualizationBase.cpp, строка 34 · function

```
FString PVE::AttributeToString::AttributeValueToString(const FVector3f & Value)
```

Возвращает результат Value.ToString без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 34–34

```
34 Возвращает Value.ToString()
```

<a id="sym-313995"></a>

## PVE::AttributeToString::AttributeValueToString

Plugins/Experimental/ProceduralVegetationEditor/Source/ProceduralVegetationEditor/Private/Visualizations/DebugVisualization/PVDebugVisualizationBase.cpp, строка 35 · function

```
FString PVE::AttributeToString::AttributeValueToString(const FVector3d & Value)
```

Возвращает результат Value.ToString без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 35–35

```
35 Возвращает Value.ToString()
```

<a id="sym-313996"></a>

## PVE::AttributeToString::AttributeValueToString

Plugins/Experimental/ProceduralVegetationEditor/Source/ProceduralVegetationEditor/Private/Visualizations/DebugVisualization/PVDebugVisualizationBase.cpp, строка 36 · function

```
FString PVE::AttributeToString::AttributeValueToString(const FVector4f & Value)
```

Возвращает результат Value.ToString без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 36–36

```
36 Возвращает Value.ToString()
```

<a id="sym-313997"></a>

## PVE::AttributeToString::AttributeValueToString

Plugins/Experimental/ProceduralVegetationEditor/Source/ProceduralVegetationEditor/Private/Visualizations/DebugVisualization/PVDebugVisualizationBase.cpp, строка 37 · function

```
FString PVE::AttributeToString::AttributeValueToString(const FVector4d & Value)
```

Возвращает результат Value.ToString без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 37–37

```
37 Возвращает Value.ToString()
```

<a id="sym-313998"></a>

## PVE::AttributeToString::AttributeValueToString

Plugins/Experimental/ProceduralVegetationEditor/Source/ProceduralVegetationEditor/Private/Visualizations/DebugVisualization/PVDebugVisualizationBase.cpp, строка 38 · function

```
FString PVE::AttributeToString::AttributeValueToString(const bool & Value)
```

AST · строки 38–38

```
38 Возвращает Value ? FString("true") : FString("false")
```

<a id="sym-313999"></a>

## PVE::AttributeToString::AttributeValueToString

Plugins/Experimental/ProceduralVegetationEditor/Source/ProceduralVegetationEditor/Private/Visualizations/DebugVisualization/PVDebugVisualizationBase.cpp, строка 39 · function

```
FString PVE::AttributeToString::AttributeValueToString(const FTransform3f & Value)
```

Возвращает результат Value.ToString без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 39–39

```
39 Возвращает Value.ToString()
```

<a id="sym-314000"></a>

## PVE::AttributeToString::AttributeValueToString

Plugins/Experimental/ProceduralVegetationEditor/Source/ProceduralVegetationEditor/Private/Visualizations/DebugVisualization/PVDebugVisualizationBase.cpp, строка 40 · function

```
FString PVE::AttributeToString::AttributeValueToString(const FTransform & Value)
```

Возвращает результат Value.ToString без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 40–40

```
40 Возвращает Value.ToString()
```

