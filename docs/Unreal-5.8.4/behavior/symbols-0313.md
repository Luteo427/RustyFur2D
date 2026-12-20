# Записи 312001–313000

[По модулям](README.md) · [Предыдущий том](symbols-0312.md) · [Следующий том](symbols-0314.md)

<a id="sym-312001"></a>

## UPVFoliageDistributorSettings::GetDefaultNodeTitle

Plugins/Experimental/ProceduralVegetationEditor/Source/ProceduralVegetation/Private/Nodes/PVFoliageDistributorSettings.h, строка 21 · prototype

```
FText UPVFoliageDistributorSettings::GetDefaultNodeTitle() const
```

[Разбор связанной реализации](symbols-0312.md#sym-311992)

<a id="sym-312002"></a>

## UPVFoliageDistributorSettings::GetNodeTooltipText

Plugins/Experimental/ProceduralVegetationEditor/Source/ProceduralVegetation/Private/Nodes/PVFoliageDistributorSettings.h, строка 22 · prototype

```
FText UPVFoliageDistributorSettings::GetNodeTooltipText() const
```

[Разбор связанной реализации](symbols-0312.md#sym-311993)

<a id="sym-312003"></a>

## UPVFoliageDistributorSettings::GetNodeTitleColor

Plugins/Experimental/ProceduralVegetationEditor/Source/ProceduralVegetation/Private/Nodes/PVFoliageDistributorSettings.h, строка 23 · prototype

```
FLinearColor UPVFoliageDistributorSettings::GetNodeTitleColor() const
```

[Разбор связанной реализации](symbols-0312.md#sym-311990)

<a id="sym-312004"></a>

## UPVFoliageDistributorSettings::GetCategoryOverride

Plugins/Experimental/ProceduralVegetationEditor/Source/ProceduralVegetation/Private/Nodes/PVFoliageDistributorSettings.h, строка 24 · prototype

```
FText UPVFoliageDistributorSettings::GetCategoryOverride() const
```

[Разбор связанной реализации](symbols-0312.md#sym-311991)

<a id="sym-312005"></a>

## UPVFoliageDistributorSettings::GetDefaultRenderType

Plugins/Experimental/ProceduralVegetationEditor/Source/ProceduralVegetation/Private/Nodes/PVFoliageDistributorSettings.h, строка 26 · function

```
TArray<EPVRenderType> UPVFoliageDistributorSettings::GetDefaultRenderType() const
```

AST · строки 26–26

```
26 Возвращает TArray{ EPVRenderType::Mesh, EPVRenderType::Foliage }
```

<a id="sym-312006"></a>

## UPVFoliageDistributorSettings::GetSupportedRenderTypes

Plugins/Experimental/ProceduralVegetationEditor/Source/ProceduralVegetation/Private/Nodes/PVFoliageDistributorSettings.h, строка 27 · function

```
TArray<EPVRenderType> UPVFoliageDistributorSettings::GetSupportedRenderTypes() const
```

AST · строки 27–27

```
27 Возвращает TArray{ EPVRenderType::Mesh, EPVRenderType::Foliage, EPVRenderType::FoliageAttachments }
```

<a id="sym-312007"></a>

## UPVFoliageDistributorSettings::CanEditChange

Plugins/Experimental/ProceduralVegetationEditor/Source/ProceduralVegetation/Private/Nodes/PVFoliageDistributorSettings.h, строка 33 · prototype

```
bool UPVFoliageDistributorSettings::CanEditChange(const FProperty * InProperty) const
```

[Разбор связанной реализации](symbols-0312.md#sym-311994)

<a id="sym-312008"></a>

## UPVFoliageDistributorSettings::InputPinProperties

Plugins/Experimental/ProceduralVegetationEditor/Source/ProceduralVegetation/Private/Nodes/PVFoliageDistributorSettings.h, строка 36 · prototype

```
TArray<FPCGPinProperties> UPVFoliageDistributorSettings::InputPinProperties() const
```

[Разбор связанной реализации](symbols-0312.md#sym-311995)

<a id="sym-312009"></a>

## UPVFoliageDistributorSettings::GetInputPinTypeIdentifier

Plugins/Experimental/ProceduralVegetationEditor/Source/ProceduralVegetation/Private/Nodes/PVFoliageDistributorSettings.h, строка 37 · prototype

```
FPCGDataTypeIdentifier UPVFoliageDistributorSettings::GetInputPinTypeIdentifier() const
```

[Разбор связанной реализации](symbols-0312.md#sym-311996)

<a id="sym-312010"></a>

## UPVFoliageDistributorSettings::GetOutputPinTypeIdentifier

Plugins/Experimental/ProceduralVegetationEditor/Source/ProceduralVegetation/Private/Nodes/PVFoliageDistributorSettings.h, строка 38 · prototype

```
FPCGDataTypeIdentifier UPVFoliageDistributorSettings::GetOutputPinTypeIdentifier() const
```

[Разбор связанной реализации](symbols-0312.md#sym-311997)

<a id="sym-312011"></a>

## UPVFoliageDistributorSettings::CreateElement

Plugins/Experimental/ProceduralVegetationEditor/Source/ProceduralVegetation/Private/Nodes/PVFoliageDistributorSettings.h, строка 40 · prototype

```
FPCGElementPtr UPVFoliageDistributorSettings::CreateElement() const
```

[Разбор связанной реализации](symbols-0312.md#sym-311998)

<a id="sym-312012"></a>

## FPVFoliageDistributorElement::ExecuteInternal

Plugins/Experimental/ProceduralVegetationEditor/Source/ProceduralVegetation/Private/Nodes/PVFoliageDistributorSettings.h, строка 76 · prototype

```
bool FPVFoliageDistributorElement::ExecuteInternal(FPCGContext * InContext) const
```

[Разбор связанной реализации](symbols-0312.md#sym-311999)

<a id="sym-312013"></a>

## UPVFoliagePaletteSettings::GetNodeTitleColor

Plugins/Experimental/ProceduralVegetationEditor/Source/ProceduralVegetation/Private/Nodes/PVFoliagePaletteSettings.cpp, строка 28 · function

```
FLinearColor UPVFoliagePaletteSettings::GetNodeTitleColor() const
```

AST · строки 28–31

```
30 Возвращает PV::NodeColors::Foliage
```

<a id="sym-312014"></a>

## UPVFoliagePaletteSettings::GetCategoryOverride

Plugins/Experimental/ProceduralVegetationEditor/Source/ProceduralVegetation/Private/Nodes/PVFoliagePaletteSettings.cpp, строка 33 · function

```
FText UPVFoliagePaletteSettings::GetCategoryOverride() const
```

AST · строки 33–36

```
35 Возвращает PV::Categories::Foliage
```

<a id="sym-312015"></a>

## UPVFoliagePaletteSettings::GetDefaultNodeTitle

Plugins/Experimental/ProceduralVegetationEditor/Source/ProceduralVegetation/Private/Nodes/PVFoliagePaletteSettings.cpp, строка 39 · function

```
FText UPVFoliagePaletteSettings::GetDefaultNodeTitle() const
```

Возвращает результат LOCTEXT с аргументами "NodeTitle", "Foliage Palette". Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 39–42

```
41 Возвращает LOCTEXT("NodeTitle", "Foliage Palette")
```

<a id="sym-312016"></a>

## UPVFoliagePaletteSettings::GetNodeTooltipText

Plugins/Experimental/ProceduralVegetationEditor/Source/ProceduralVegetation/Private/Nodes/PVFoliagePaletteSettings.cpp, строка 44 · function

```
FText UPVFoliagePaletteSettings::GetNodeTooltipText() const
```

Возвращает результат LOCTEXT с аргументами "NodeTooltip", "Define which mesh assets are used as leaves/needles/etc., feeding the Foliage Distributor." "\n\n" "Holds the list of leaf, needle, flower, or fruit meshes for this plant. The Foliage Distributor consumes this palette to scatter instances on the grown plant." . Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 44–51

```
46 Возвращает LOCTEXT("NodeTooltip", "Define which mesh assets are used as leaves/needles/etc., feeding the Foliage Distributor." "\n\n" "Holds the list of leaf, needle, flower, or fruit meshes for this plant. The Foliage Distributor consumes this palette to scatter instances on the grown plant." )
```

<a id="sym-312017"></a>

## UPVFoliagePaletteSettings::PostEditChangeChainProperty

Plugins/Experimental/ProceduralVegetationEditor/Source/ProceduralVegetation/Private/Nodes/PVFoliagePaletteSettings.cpp, строка 53 · function

```
void UPVFoliagePaletteSettings::PostEditChangeChainProperty(FPropertyChangedChainEvent & PropertyChangedEvent)
```

AST с фрагментами · строки 53–95

```
55 Вызывает Super::PostEditChangeChainProperty(PropertyChangedEvent)
57 Объявляет — FProperty* Property = PropertyChangedEvent.Property;
58 Объявляет — FProperty* MemberProperty = nullptr;
60 Если (PropertyChangedEvent.PropertyChain.GetActiveMemberNode())
62   Записывает в MemberProperty значение PropertyChangedEvent.PropertyChain.GetActiveMemberNode()->GetValue()
65 Если (MemberProperty && Property)
67   Если (MemberProperty->GetFName() == GET_MEMBER_NAME_CHECKED(UPVFoliagePaletteSettings, FoliageInfos))
69     Объявляет — FName Name = Property->GetFName();
71     Объявляет — int Index = PropertyChangedEvent.GetArrayIndex(Name.ToString());
73     Если (Index >= 0 && FoliageInfos.Num() > Index)
75       Если (!FoliageInfos[Index].Mesh.IsNull())
77         Объявляет — FString MeshPath = FoliageInfos[Index].Mesh.ToString();
79         Вызывает PV::Analytics::SendFoliageMeshChangeEvent(MeshPath)
83     Объявляет — PRAGMA_DISABLE_DEPRECATION_WARNINGS // For backwards compatibility FoliageMeshes.Empty();
87     Цикл — for (int i = 0; i < FoliageInfos.Num(); i++)
89       Вызывает FoliageMeshes.Add(FoliageInfos[i].Mesh)
91     Операция — PRAGMA_ENABLE_DEPRECATION_WARNINGS
```

<a id="sym-312018"></a>

## UPVFoliagePaletteSettings::ApplyDeprecation

Plugins/Experimental/ProceduralVegetationEditor/Source/ProceduralVegetation/Private/Nodes/PVFoliagePaletteSettings.cpp, строка 97 · function

```
void UPVFoliagePaletteSettings::ApplyDeprecation(UPCGNode * InOutNode)
```

AST · строки 97–108

```
99 Вызывает Super::ApplyDeprecation(InOutNode)
101 Перебор — for (const auto& Connection : PinConnectionsToUpdate)
103   Если (Connection.Node.IsValid() && Connection.TargetNode.IsValid() && Connection.TargetNode->GetInputPin(Connection.ToPinLabel))
105     Вызывает Connection.Node->AddEdgeTo(Connection.FromPinLabel, Connection.TargetNode.Get(), Connection.ToPinLabel)
```

<a id="sym-312019"></a>

## UPVFoliagePaletteSettings::ApplyDeprecationBeforeUpdatePins

Plugins/Experimental/ProceduralVegetationEditor/Source/ProceduralVegetation/Private/Nodes/PVFoliagePaletteSettings.cpp, строка 110 · function

```
void UPVFoliagePaletteSettings::ApplyDeprecationBeforeUpdatePins(UPCGNode * InOutNode,TArray<TObjectPtr<UPCGPin>> & InputPins,TArray<TObjectPtr<UPCGPin>> & OutputPins)
```

AST · строки 110–150

```
113 Вызывает Super::ApplyDeprecationBeforeUpdatePins(InOutNode, InputPins, OutputPins)
115 Если (InputPins.Num() > 0 && OutputPins.Num() > 0)
117   Объявляет — auto InputPin = InputPins[0];
118   Объявляет — auto OutputPin = OutputPins[0];
120   Если (InputPin->Edges.Num() > 0 && OutputPin->Edges.Num() > 0)
122     Объявляет — auto InputEdge = InputPin->Edges[0];
123     Объявляет — auto OutputEdge = OutputPin->Edges[0];
128     Объявляет — FPinConnectionInfo ConnectionInfo;
129     Записывает в ConnectionInfo.Node значение MakeWeakObjectPtr(InOutNode)
130     Записывает в ConnectionInfo.TargetNode значение MakeWeakObjectPtr(OutputEdge->OutputPin->Node)
131     Записывает в ConnectionInfo.FromPinLabel значение OutputEdge->GetInputPinLabel()
132     Записывает в ConnectionInfo.ToPinLabel значение PV::Pins::FoliageDistributorFoliageInputLabel
134     Вызывает PinConnectionsToUpdate.Add(ConnectionInfo)
138     Объявляет — FPinConnectionInfo ConnectionInfo;
141     Записывает в ConnectionInfo.TargetNode значение MakeWeakObjectPtr(OutputEdge->OutputPin->Node)
142     Записывает в ConnectionInfo.Node значение MakeWeakObjectPtr(InputEdge->InputPin->Node)
143     Записывает в ConnectionInfo.FromPinLabel значение InputEdge->GetInputPinLabel()
144     Записывает в ConnectionInfo.ToPinLabel значение OutputEdge->GetOutputPinLabel()
146     Вызывает PinConnectionsToUpdate.Add(ConnectionInfo)
```

<a id="sym-312020"></a>

## UPVFoliagePaletteSettings::InputPinProperties

Plugins/Experimental/ProceduralVegetationEditor/Source/ProceduralVegetation/Private/Nodes/PVFoliagePaletteSettings.cpp, строка 153 · function

```
TArray<FPCGPinProperties> UPVFoliagePaletteSettings::InputPinProperties() const
```

AST · строки 153–156

```
155 Возвращает TArray<FPCGPinProperties>()
```

<a id="sym-312021"></a>

## UPVFoliagePaletteSettings::GetOutputPinTypeIdentifier

Plugins/Experimental/ProceduralVegetationEditor/Source/ProceduralVegetation/Private/Nodes/PVFoliagePaletteSettings.cpp, строка 158 · function

```
FPCGDataTypeIdentifier UPVFoliagePaletteSettings::GetOutputPinTypeIdentifier() const
```

AST · строки 158–161

```
160 Возвращает FPCGDataTypeIdentifier{ FPVDataTypeInfoFoliage::AsId() }
```

<a id="sym-312022"></a>

## UPVFoliagePaletteSettings::CreateElement

Plugins/Experimental/ProceduralVegetationEditor/Source/ProceduralVegetation/Private/Nodes/PVFoliagePaletteSettings.cpp, строка 163 · function

```
FPCGElementPtr UPVFoliagePaletteSettings::CreateElement() const
```

AST · строки 163–166

```
165 Возвращает MakeShared<FPVFoliageElement>()
```

<a id="sym-312023"></a>

## UPVFoliagePaletteSettings::PostLoad

Plugins/Experimental/ProceduralVegetationEditor/Source/ProceduralVegetation/Private/Nodes/PVFoliagePaletteSettings.cpp, строка 168 · function

```
void UPVFoliagePaletteSettings::PostLoad()
```

AST с фрагментами · строки 168–186

```
170 Вызывает Super::PostLoad()
172 Вложенное определение — PRAGMA_DISABLE_DEPRECATION_WARNINGS
185 Операция — PRAGMA_ENABLE_DEPRECATION_WARNINGS
```

<a id="sym-312024"></a>

## FPVFoliageElement::ExecuteInternal

Plugins/Experimental/ProceduralVegetationEditor/Source/ProceduralVegetation/Private/Nodes/PVFoliagePaletteSettings.cpp, строка 188 · function

```
bool FPVFoliageElement::ExecuteInternal(FPCGContext * InContext) const
```

AST · строки 188–262

```
190 Вызывает TRACE_CPUPROFILER_EVENT_SCOPE(FPVFoliageElement::Execute)
192 Вызывает check(InContext)
194 Объявляет — const UPVFoliagePaletteSettings* Settings = InContext->GetInputSettings<UPVFoliagePaletteSettings>();
195 Вызывает check(Settings)
197 Объявляет — FManagedArrayCollection FoliageCollection;
199 Объявляет — UPVFoliageData* OutManagedArrayCollectionData = FPCGContext::NewObject_AnyThread<UPVFoliageData>(InContext);
201 Объявляет — PV::Facades::FFoliageFacade Facade(FoliageCollection);
203 Перебор — for (const FPVFoliageInfo& FoliageInfo : Settings->FoliageInfos)
205   Если (!FoliageInfo.bUseAsMask && !PV::Utilities::DoesAssetExist(FoliageInfo.Mesh.ToSoftObjectPath()))
207     Вызывает PCGLog::LogErrorOnGraph(LOCTEXT("NullFoliageMesh", "A foliage mesh is [None] or doesn't exist"), InContext)
208     Возвращает true
210   Если (const UObject* MeshObject = FoliageInfo.Mesh.ToSoftObjectPath().TryLoad(nullptr, StaticCast<ELoadFlags>(LOAD_Quiet | LOAD_NoWarn)))
212     Объявляет — bool bHasZeroBounds = false;
213     Объявляет — bool bHasNaniteAssemblies = false;
214     Если (const UStaticMesh* StaticMesh = Cast<UStaticMesh>(MeshObject))
216       Объявляет — const FBoxSphereBounds Bounds = StaticMesh->GetBounds();
217       Записывает в bHasZeroBounds значение Bounds.BoxExtent.IsZero() && Bounds.SphereRadius == 0
218       Ветка препроцессора — #if WITH_EDITORONLY_DATA
219         Записывает в bHasNaniteAssemblies значение !StaticMesh->GetNaniteSettings().NaniteAssemblyData.Nodes.IsEmpty()
222     Если (const USkeletalMesh* SkeletalMesh = Cast<USkeletalMesh>(MeshObject))
224       Объявляет — const FBoxSphereBounds Bounds = SkeletalMesh->GetBounds();
225       Записывает в bHasZeroBounds значение Bounds.BoxExtent.IsZero() && Bounds.SphereRadius == 0
226       Ветка препроцессора — #if WITH_EDITORONLY_DATA
227         Записывает в bHasNaniteAssemblies значение !SkeletalMesh->GetNaniteSettings().NaniteAssemblyData.Nodes.IsEmpty()
230     Если (bHasZeroBounds)
232       Вызывает PCGLog::LogErrorOnGraph( FText::Format( LOCTEXT("EmptyFoliageMesh", "A foliage mesh [{0}] has zero bounds. This is not supported."), FText::FromString(FoliageInfo.Mesh.GetAssetName()) ), InContext )
239       Возвращает true
241     Если (bHasNaniteAssemblies)
243       Вызывает PCGLog::LogErrorOnGraph( FText::Format( LOCTEXT("NaniteAssembliesFoliageMesh", "A foliage mesh [{0}] has Nanite Assemblies. Nanite Assembly foliage is not supported yet."), FText::FromString(FoliageInfo.Mesh.GetAssetName()) ), InContext )
251       Возвращает true
256 Вызывает Facade.SetFoliageInfos(Settings->FoliageInfos)
258 Вызывает OutManagedArrayCollectionData->Initialize(MoveTemp(FoliageCollection))
259 Вызывает InContext->OutputData.TaggedData.Emplace(OutManagedArrayCollectionData)
261 Возвращает true
```

<a id="sym-312025"></a>

## UPVFoliagePaletteSettings::GetDefaultNodeName

Plugins/Experimental/ProceduralVegetationEditor/Source/ProceduralVegetation/Private/Nodes/PVFoliagePaletteSettings.h, строка 24 · function

```
FName UPVFoliagePaletteSettings::GetDefaultNodeName() const
```

AST · строки 24–24

```
24 Возвращает FName(TEXT("ProceduralVegetationFoliage"))
```

<a id="sym-312026"></a>

## UPVFoliagePaletteSettings::GetDefaultNodeTitle

Plugins/Experimental/ProceduralVegetationEditor/Source/ProceduralVegetation/Private/Nodes/PVFoliagePaletteSettings.h, строка 25 · prototype

```
FText UPVFoliagePaletteSettings::GetDefaultNodeTitle() const
```

[Разбор связанной реализации](symbols-0313.md#sym-312015)

<a id="sym-312027"></a>

## UPVFoliagePaletteSettings::GetNodeTooltipText

Plugins/Experimental/ProceduralVegetationEditor/Source/ProceduralVegetation/Private/Nodes/PVFoliagePaletteSettings.h, строка 26 · prototype

```
FText UPVFoliagePaletteSettings::GetNodeTooltipText() const
```

[Разбор связанной реализации](symbols-0313.md#sym-312016)

<a id="sym-312028"></a>

## UPVFoliagePaletteSettings::GetNodeTitleColor

Plugins/Experimental/ProceduralVegetationEditor/Source/ProceduralVegetation/Private/Nodes/PVFoliagePaletteSettings.h, строка 27 · prototype

```
FLinearColor UPVFoliagePaletteSettings::GetNodeTitleColor() const
```

[Разбор связанной реализации](symbols-0313.md#sym-312013)

<a id="sym-312029"></a>

## UPVFoliagePaletteSettings::GetCategoryOverride

Plugins/Experimental/ProceduralVegetationEditor/Source/ProceduralVegetation/Private/Nodes/PVFoliagePaletteSettings.h, строка 28 · prototype

```
FText UPVFoliagePaletteSettings::GetCategoryOverride() const
```

[Разбор связанной реализации](symbols-0313.md#sym-312014)

<a id="sym-312030"></a>

## UPVFoliagePaletteSettings::GetDefaultRenderType

Plugins/Experimental/ProceduralVegetationEditor/Source/ProceduralVegetation/Private/Nodes/PVFoliagePaletteSettings.h, строка 30 · function

```
TArray<EPVRenderType> UPVFoliagePaletteSettings::GetDefaultRenderType() const
```

AST · строки 30–30

```
30 Возвращает TArray{EPVRenderType::FoliageGrid}
```

<a id="sym-312031"></a>

## UPVFoliagePaletteSettings::GetSupportedRenderTypes

Plugins/Experimental/ProceduralVegetationEditor/Source/ProceduralVegetation/Private/Nodes/PVFoliagePaletteSettings.h, строка 31 · function

```
TArray<EPVRenderType> UPVFoliagePaletteSettings::GetSupportedRenderTypes() const
```

AST · строки 31–31

```
31 Возвращает TArray{EPVRenderType::FoliageGrid, EPVRenderType::Foliage, EPVRenderType::FoliageAttachments, EPVRenderType::Mesh}
```

<a id="sym-312032"></a>

## UPVFoliagePaletteSettings::PostEditChangeChainProperty

Plugins/Experimental/ProceduralVegetationEditor/Source/ProceduralVegetation/Private/Nodes/PVFoliagePaletteSettings.h, строка 32 · prototype

```
void UPVFoliagePaletteSettings::PostEditChangeChainProperty(FPropertyChangedChainEvent & PropertyChangedEvent)
```

[Разбор связанной реализации](symbols-0313.md#sym-312017)

<a id="sym-312033"></a>

## UPVFoliagePaletteSettings::ApplyDeprecation

Plugins/Experimental/ProceduralVegetationEditor/Source/ProceduralVegetation/Private/Nodes/PVFoliagePaletteSettings.h, строка 34 · prototype

```
void UPVFoliagePaletteSettings::ApplyDeprecation(UPCGNode * InOutNode)
```

[Разбор связанной реализации](symbols-0313.md#sym-312018)

<a id="sym-312034"></a>

## UPVFoliagePaletteSettings::ApplyDeprecationBeforeUpdatePins

Plugins/Experimental/ProceduralVegetationEditor/Source/ProceduralVegetation/Private/Nodes/PVFoliagePaletteSettings.h, строка 35 · prototype

```
void UPVFoliagePaletteSettings::ApplyDeprecationBeforeUpdatePins(UPCGNode * InOutNode,TArray<TObjectPtr<UPCGPin>> & InInputPins,TArray<TObjectPtr<UPCGPin>> & InOutputPins)
```

[Разбор связанной реализации](symbols-0313.md#sym-312019)

<a id="sym-312035"></a>

## UPVFoliagePaletteSettings::InputPinProperties

Plugins/Experimental/ProceduralVegetationEditor/Source/ProceduralVegetation/Private/Nodes/PVFoliagePaletteSettings.h, строка 39 · prototype

```
TArray<FPCGPinProperties> UPVFoliagePaletteSettings::InputPinProperties() const
```

[Разбор связанной реализации](symbols-0313.md#sym-312020)

<a id="sym-312036"></a>

## UPVFoliagePaletteSettings::GetOutputPinTypeIdentifier

Plugins/Experimental/ProceduralVegetationEditor/Source/ProceduralVegetation/Private/Nodes/PVFoliagePaletteSettings.h, строка 40 · prototype

```
FPCGDataTypeIdentifier UPVFoliagePaletteSettings::GetOutputPinTypeIdentifier() const
```

[Разбор связанной реализации](symbols-0313.md#sym-312021)

<a id="sym-312037"></a>

## UPVFoliagePaletteSettings::CreateElement

Plugins/Experimental/ProceduralVegetationEditor/Source/ProceduralVegetation/Private/Nodes/PVFoliagePaletteSettings.h, строка 41 · prototype

```
FPCGElementPtr UPVFoliagePaletteSettings::CreateElement() const
```

[Разбор связанной реализации](symbols-0313.md#sym-312022)

<a id="sym-312038"></a>

## UPVFoliagePaletteSettings::PostLoad

Plugins/Experimental/ProceduralVegetationEditor/Source/ProceduralVegetation/Private/Nodes/PVFoliagePaletteSettings.h, строка 44 · prototype

```
void UPVFoliagePaletteSettings::PostLoad()
```

[Разбор связанной реализации](symbols-0313.md#sym-312023)

<a id="sym-312039"></a>

## FPVFoliageElement::ExecuteInternal

Plugins/Experimental/ProceduralVegetationEditor/Source/ProceduralVegetation/Private/Nodes/PVFoliagePaletteSettings.h, строка 66 · prototype

```
bool FPVFoliageElement::ExecuteInternal(FPCGContext * InContext) const
```

[Разбор связанной реализации](symbols-0313.md#sym-312024)

<a id="sym-312040"></a>

## FPVFoliageElement::CanExecuteOnlyOnMainThread

Plugins/Experimental/ProceduralVegetationEditor/Source/ProceduralVegetation/Private/Nodes/PVFoliagePaletteSettings.h, строка 69 · function

```
bool FPVFoliageElement::CanExecuteOnlyOnMainThread(FPCGContext * Context) const
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 69–69

```
69 Возвращает true
```

<a id="sym-312041"></a>

## UPVGraftDistributorSettings::GetNodeTitleColor

Plugins/Experimental/ProceduralVegetationEditor/Source/ProceduralVegetation/Private/Nodes/PVGraftDistributorSettings.cpp, строка 17 · function

```
FLinearColor UPVGraftDistributorSettings::GetNodeTitleColor() const
```

AST · строки 17–20

```
19 Возвращает PV::NodeColors::Growth
```

<a id="sym-312042"></a>

## UPVGraftDistributorSettings::GetCategoryOverride

Plugins/Experimental/ProceduralVegetationEditor/Source/ProceduralVegetation/Private/Nodes/PVGraftDistributorSettings.cpp, строка 22 · function

```
FText UPVGraftDistributorSettings::GetCategoryOverride() const
```

AST · строки 22–25

```
24 Возвращает PV::Categories::Growth
```

<a id="sym-312043"></a>

## UPVGraftDistributorSettings::GetDefaultNodeTitle

Plugins/Experimental/ProceduralVegetationEditor/Source/ProceduralVegetation/Private/Nodes/PVGraftDistributorSettings.cpp, строка 29 · function

```
FText UPVGraftDistributorSettings::GetDefaultNodeTitle() const
```

Возвращает результат LOCTEXT с аргументами "NodeTitle", "Graft Distributor". Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 29–32

```
31 Возвращает LOCTEXT("NodeTitle", "Graft Distributor")
```

<a id="sym-312044"></a>

## UPVGraftDistributorSettings::GetNodeTooltipText

Plugins/Experimental/ProceduralVegetationEditor/Source/ProceduralVegetation/Private/Nodes/PVGraftDistributorSettings.cpp, строка 34 · function

```
FText UPVGraftDistributorSettings::GetNodeTooltipText() const
```

AST · строки 34–41

```
36 Возвращает LOCTEXT("NodeTooltip", "Distribute pre-grown sub-plants (grafts) onto a main plant's attachment points." "\n\n" "Takes the host plant's growth data plus a Grafter Palette and attaches sub-plant skeletons at chosen attachment positions. Distribution rules mirror the Foliage Distributor (parametric or hormone-based)." )
```

<a id="sym-312045"></a>

## UPVGraftDistributorSettings::CanEditChange

Plugins/Experimental/ProceduralVegetationEditor/Source/ProceduralVegetation/Private/Nodes/PVGraftDistributorSettings.cpp, строка 43 · function

```
bool UPVGraftDistributorSettings::CanEditChange(const FProperty * InProperty) const
```

AST · строки 43–91

```
45 Если (!InProperty || !Super::CanEditChange(InProperty))
47   Возвращает false
50 Объявляет — const UPCGNode* Node = Cast<UPCGNode>(GetOuter());
51 Если (!Node)
53   Возвращает true
56 Объявляет — const FName PropertyName = InProperty->GetFName();
58 Если (PropertyName == GET_MEMBER_NAME_CHECKED(FPVHormonePhyllotaxySettings, bSingleBudTip) || PropertyName == GET_MEMBER_NAME_CHECKED(FPVParametricPhyllotaxySettings, bSingleBudTip))
61   Возвращает false
64 Объявляет — const UStruct* OwnerStruct = InProperty->GetOwnerStruct();
66 Если (PropertyName == GET_MEMBER_NAME_CHECKED(UPVGraftDistributorSettings, ParametricSettings))
68   Возвращает !Node->IsInputPinConnected(PV::Pins::DistributionParametricSettingsInputLabel)
71 Если (PropertyName == GET_MEMBER_NAME_CHECKED(UPVGraftDistributorSettings, HormoneBasedSettings))
73   Возвращает !Node->IsInputPinConnected(PV::Pins::DistributionHormoneBasedSettingsInputLabel)
78 Если (PropertyName == GET_MEMBER_NAME_CHECKED(UPVGraftDistributorSettings, VectorSettings) || OwnerStruct == FPVDistributionVectorParams::StaticStruct())
81   Возвращает !Node->IsInputPinConnected(PV::Pins::DistributionVectorSettingsInputLabel)
84 Если (PropertyName == GET_MEMBER_NAME_CHECKED(UPVGraftDistributorSettings, ConditionSettings) || OwnerStruct == FPVDistributionConditionParams::StaticStruct())
87   Возвращает !Node->IsInputPinConnected(PV::Pins::DistributionConditionSettingsInputLabel)
90 Возвращает true
```

<a id="sym-312046"></a>

## UPVGraftDistributorSettings::InputPinProperties

Plugins/Experimental/ProceduralVegetationEditor/Source/ProceduralVegetation/Private/Nodes/PVGraftDistributorSettings.cpp, строка 94 · function

```
TArray<FPCGPinProperties> UPVGraftDistributorSettings::InputPinProperties() const
```

AST · строки 94–129

```
96 Объявляет — TArray<FPCGPinProperties> Properties;
98 Объявляет — FPCGPinProperties& Pin1 = Properties.Emplace_GetRef(PVGraftDistributorInputPins::Skeleton, GetSkeletonPinTypeIdentifier());
99 Вызывает Pin1.SetRequiredPin()
100 Вызывает Pin1.SetAllowMultipleConnections(false)
101 Записывает в Pin1.bAllowMultipleData значение false
103 Объявляет — FPCGPinProperties& Pin2 = Properties.Emplace_GetRef(PVGraftDistributorInputPins::Graft, GetGraftPinTypeIdentifier());
104 Вызывает Pin2.SetRequiredPin()
105 Вызывает Pin2.SetAllowMultipleConnections(false)
106 Записывает в Pin2.bAllowMultipleData значение false
108 Объявляет — FPCGPinProperties& ParametricPin = Properties.Emplace_GetRef(PV::Pins::DistributionParametricSettingsInputLabel, FPCGDataTypeIdentifier{ FPVDataTypeInfoDistributionParametricSettings::AsId() });
109 Вызывает ParametricPin.SetAllowMultipleConnections(false)
110 Вызывает ParametricPin.SetAdvancedPin()
111 Записывает в ParametricPin.bAllowMultipleData значение false
113 Объявляет — FPCGPinProperties& HormoneBasedPin = Properties.Emplace_GetRef(PV::Pins::DistributionHormoneBasedSettingsInputLabel, FPCGDataTypeIdentifier{ FPVDataTypeInfoDistributionHormoneBasedSettings::AsId() });
114 Вызывает HormoneBasedPin.SetAllowMultipleConnections(false)
115 Вызывает HormoneBasedPin.SetAdvancedPin()
116 Записывает в HormoneBasedPin.bAllowMultipleData значение false
118 Объявляет — FPCGPinProperties& VectorPin = Properties.Emplace_GetRef(PV::Pins::DistributionVectorSettingsInputLabel, FPCGDataTypeIdentifier{ FPVDataTypeInfoDistributionVectorSettings::AsId() });
119 Вызывает VectorPin.SetAllowMultipleConnections(false)
120 Вызывает VectorPin.SetAdvancedPin()
121 Записывает в VectorPin.bAllowMultipleData значение false
123 Объявляет — FPCGPinProperties& ConditionsPin = Properties.Emplace_GetRef(PV::Pins::DistributionConditionSettingsInputLabel, FPCGDataTypeIdentifier{ FPVDataTypeInfoDistributionConditionSettings::AsId() });
124 Вызывает ConditionsPin.SetAllowMultipleConnections(false)
125 Вызывает ConditionsPin.SetAdvancedPin()
126 Записывает в ConditionsPin.bAllowMultipleData значение false
128 Возвращает Properties
```

<a id="sym-312047"></a>

## UPVGraftDistributorSettings::GetOutputPinTypeIdentifier

Plugins/Experimental/ProceduralVegetationEditor/Source/ProceduralVegetation/Private/Nodes/PVGraftDistributorSettings.cpp, строка 131 · function

```
FPCGDataTypeIdentifier UPVGraftDistributorSettings::GetOutputPinTypeIdentifier() const
```

AST · строки 131–134

```
133 Возвращает FPCGDataTypeIdentifier{FPVDataTypeInfoGrowth::AsId()}
```

<a id="sym-312048"></a>

## UPVGraftDistributorSettings::GetSkeletonPinTypeIdentifier

Plugins/Experimental/ProceduralVegetationEditor/Source/ProceduralVegetation/Private/Nodes/PVGraftDistributorSettings.cpp, строка 136 · function

```
FPCGDataTypeIdentifier UPVGraftDistributorSettings::GetSkeletonPinTypeIdentifier() const
```

AST · строки 136–139

```
138 Возвращает FPCGDataTypeIdentifier{ FPVDataTypeInfoGrowth::AsId() }
```

<a id="sym-312049"></a>

## UPVGraftDistributorSettings::GetGraftPinTypeIdentifier

Plugins/Experimental/ProceduralVegetationEditor/Source/ProceduralVegetation/Private/Nodes/PVGraftDistributorSettings.cpp, строка 141 · function

```
FPCGDataTypeIdentifier UPVGraftDistributorSettings::GetGraftPinTypeIdentifier() const
```

AST · строки 141–144

```
143 Возвращает FPCGDataTypeIdentifier{ FPVDataTypeInfoGrafterPalette::AsId() }
```

<a id="sym-312050"></a>

## UPVGraftDistributorSettings::CreateElement

Plugins/Experimental/ProceduralVegetationEditor/Source/ProceduralVegetation/Private/Nodes/PVGraftDistributorSettings.cpp, строка 146 · function

```
FPCGElementPtr UPVGraftDistributorSettings::CreateElement() const
```

AST · строки 146–149

```
148 Возвращает MakeShared<FPVGraftDistributorElement>()
```

<a id="sym-312051"></a>

## FPVGraftDistributorElement::ExecuteInternal

Plugins/Experimental/ProceduralVegetationEditor/Source/ProceduralVegetation/Private/Nodes/PVGraftDistributorSettings.cpp, строка 151 · function

```
bool FPVGraftDistributorElement::ExecuteInternal(FPCGContext * InContext) const
```

AST · строки 151–369

```
153 Вызывает TRACE_CPUPROFILER_EVENT_SCOPE(FPVGraftDistributorElement::ExecuteInternal)
155 Вызывает check(InContext)
157 Объявляет — const UPVGraftDistributorSettings* Settings = InContext->GetInputSettings<UPVGraftDistributorSettings>();
158 Вызывает check(Settings)
160 Объявляет — FPVDistributionParametricParams ParametricSettings = Settings->ParametricSettings;
161 Объявляет — FPVDistributionHormoneBasedParams HormoneBasedSettings = Settings->HormoneBasedSettings;
162 Объявляет — FPVDistributionVectorParams VectorSettings = Settings->VectorSettings;
163 Объявляет — FPVDistributionConditionParams ConditionSettings = Settings->ConditionSettings;
165 Перебор — for (const FPCGTaggedData& TaggedData : InContext->InputData.GetInputsByPin(PV::Pins::DistributionParametricSettingsInputLabel))
167   Если (const UPVDistributionParametricSettingsData* Data = Cast<UPVDistributionParametricSettingsData>(TaggedData.Data))
169     Записывает в ParametricSettings значение Data->Params
173 Перебор — for (const FPCGTaggedData& TaggedData : InContext->InputData.GetInputsByPin(PV::Pins::DistributionHormoneBasedSettingsInputLabel))
175   Если (const UPVDistributionHormoneBasedSettingsData* Data = Cast<UPVDistributionHormoneBasedSettingsData>(TaggedData.Data))
177     Записывает в HormoneBasedSettings значение Data->Params
181 Перебор — for (const FPCGTaggedData& TaggedData : InContext->InputData.GetInputsByPin(PV::Pins::DistributionVectorSettingsInputLabel))
183   Если (const UPVDistributionVectorSettingsData* Data = Cast<UPVDistributionVectorSettingsData>(TaggedData.Data))
185     Записывает в VectorSettings значение Data->Params
189 Перебор — for (const FPCGTaggedData& TaggedData : InContext->InputData.GetInputsByPin(PV::Pins::DistributionConditionSettingsInputLabel))
191   Если (const UPVDistributionConditionSettingsData* Data = Cast<UPVDistributionConditionSettingsData>(TaggedData.Data))
193     Записывает в ConditionSettings значение Data->Params
197 Объявляет — auto SkeletonPinInputs = InContext->InputData.GetInputsByPin(PVGraftDistributorInputPins::Skeleton);
198 Объявляет — auto GraftPinInputs = InContext->InputData.GetInputsByPin(PVGraftDistributorInputPins::Graft);
200 Если (SkeletonPinInputs.IsEmpty() || GraftPinInputs.IsEmpty())
202   Возвращает true
205 Объявляет — const UPVGrowthData* SkeletonInputData = Cast<UPVGrowthData>(SkeletonPinInputs[0].Data);
206 Объявляет — const UPVGrafterPaletteData* GraftPaletteInputData = Cast<UPVGrafterPaletteData>(GraftPinInputs[0].Data);
207 Если (!SkeletonInputData || !GraftPaletteInputData)
209   Вызывает PCGLog::InputOutput::LogInvalidInputDataError(InContext)
210   Возвращает true
213 Объявляет — FManagedArrayCollection SourceSkeletonCollection = SkeletonInputData->GetCollection();
214 Если (!PV::Utilities::IsValidGrowthData(SourceSkeletonCollection))
216   Вызывает PCGLog::InputOutput::LogInvalidInputDataError(InContext)
217   Возвращает true
220 Объявляет — const TArray<TObjectPtr<UPVGrowthData>>& GraftPaletteElements = GraftPaletteInputData->GetGrowthDataElements();
221 Если (GraftPaletteElements.IsEmpty())
223   Возвращает true
226 Объявляет — TArray<FManagedArrayCollection> SourceGraftCollections;
227 Цикл — for (int32 i = 0; i < GraftPaletteElements.Num(); ++i)
229   Объявляет — const UPVGrowthData* GraftElement = GraftPaletteElements[i];
230   Если (!GraftElement)
232     Переходит к следующей итерации — continue;
235   Объявляет — FManagedArrayCollection SourceGraft = GraftElement->GetCollection();
236   Вызывает SourceGraftCollections.Add(SourceGraft)
239 Если (SourceGraftCollections.Num() == 0)
241   Возвращает true
244 Объявляет — FManagedArrayCollection OutCollection;
245 Вызывает SourceSkeletonCollection.CopyTo(&OutCollection)
247 Объявляет — UPVGrowthData* OutManagedArrayCollectionData = FPCGContext::NewObject_AnyThread<UPVGrowthData>(InContext);
249 Если (FPVGrafter::RemoveFoliageDataIfPresent(OutCollection))
251   Вызывает PCGLog::LogWarningOnGraph(LOCTEXT("FoliageDataRemovedFromSourceSkeleton", "Foliage data removed from source skeleton"), InContext)
254 Если (Settings->Mode == EPVDistributionSettingsMode::HormoneBasedSettings)
256   Объявляет — const FHormoneSettings::FDistributionSettings DistributionSettings = { .EthyleneThreshold = HormoneBasedSettings.DistributionSettings.EthyleneThreshold, .InstanceSpacing = HormoneBasedSettings.DistributionSettings.InstanceSpacing, .InstanceSpacingRamp = &HormoneBasedSettings.DistributionSettings.InstanceSpacingRamp, .InstanceSpacingRampEffect = HormoneBasedSettings.DistributionSettings.InstanceSpacingRampEffect, .MaxPerBranch = HormoneBasedSettings.DistributionSettings.MaxPerBranch };
264   Объявляет — const FHormoneSettings::FPhyllotaxySettings PhyllotaxySettings = { .PhyllotaxyType = HormoneBasedSettings.PhyllotaxySettings.PhyllotaxyType, .PhyllotaxyFormation = HormoneBasedSettings.PhyllotaxySettings.PhyllotaxyFormation, .MinimumNodeBuds = HormoneBasedSettings.PhyllotaxySettings.MinimumNodeBuds, .MaximumNodeBuds = HormoneBasedSettings.PhyllotaxySettings.MaximumNodeBuds, .PhyllotaxyAdditionalAngle = HormoneBasedSettings.PhyllotaxySettings.PhyllotaxyAdditionalAngle, .ResetPhyllotaxy = HormoneBasedSettings.PhyllotaxySettings.ResetPhyllotaxy, .PhyllotaxyOffset = HormoneBasedSettings.PhyllotaxySettings.PhyllotaxyOffset };
274   Объявляет — const FHormoneSettings::FScaleSettings ScaleSettings = { .BaseScale = HormoneBasedSettings.ScaleSettings.BaseScale, .BranchScaleImpact = HormoneBasedSettings.ScaleSettings.BranchScaleImpact, .MinScale = HormoneBasedSettings.ScaleSettings.MinScale, .MaxScale = HormoneBasedSettings.ScaleSettings.MaxScale, .RandomScaleMin = HormoneBasedSettings.ScaleSettings.RandomScaleMin, .RandomScaleMax = HormoneBasedSettings.ScaleSettings.RandomScaleMax, .ScaleRamp = &HormoneBasedSettings.ScaleSettings.ScaleRamp };
284   Объявляет — const FHormoneSettings::FAxilSettings AxilSettings = { .OverrideAxilAngle = HormoneBasedSettings.AngleSettings.OverrideAxilAngle, .AxilAngle = HormoneBasedSettings.AngleSettings.AxilAngle, .AxilAngleRamp = &HormoneBasedSettings.AngleSettings.AxilAngleRamp, .AxilAngleRampUpperValue = HormoneBasedSettings.AngleSettings.AxilAngleRampUpperValue, .AxilAngleRampEffect = HormoneBasedSettings.AngleSettings.AxilAngleRampEffect };
292   Вызывает FPVGrafter::DistributeGraftWithHormoneBasedSettings( OutCollection, SourceGraftCollections, DistributionSettings, PhyllotaxySettings, ScaleSettings, AxilSettings, VectorSettings, ConditionSettings, Settings->RandomSeed, Settings->bRecomputeLight)
304 Иначе
306   Объявляет — const FParametricSettings::FSpacingSettings SpacingSettings = { .BranchDensity = ParametricSettings.SpacingSettings.BranchDensity, .RelativeStart = ParametricSettings.SpacingSettings.RelativeStart, .RelativeEnd = ParametricSettings.SpacingSettings.RelativeEnd, .LimitStartGeneration = ParametricSettings.SpacingSettings.LimitStartGeneration, .StartGeneration = ParametricSettings.SpacingSettings.StartGeneration, .LimitEndGeneration = ParametricSettings.SpacingSettings.LimitEndGeneration, .EndGeneration = ParametricSettings.SpacingSettings.EndGeneration, .SpacingBasis = ParametricSettings.SpacingSettings.SpacingBasis == EPVDistributionBasis::Plant ? FParametricSettings::EDistributionBasis::Plant : FParametricSettings::EDistributionBasis::Branch, .SpacingRamp = &ParametricSettings.SpacingSettings.SpacingRamp };
320   Объявляет — const FParametricSettings::FPhyllotaxySettings PhyllotaxySettings = { .PhyllotaxyType = ParametricSettings.PhyllotaxySettings.PhyllotaxyType, .PhyllotaxyFormation = ParametricSettings.PhyllotaxySettings.PhyllotaxyFormation, .MinimumNodeBuds = ParametricSettings.PhyllotaxySettings.MinimumNodeBuds, .MaximumNodeBuds = ParametricSettings.PhyllotaxySettings.MaximumNodeBuds, .PhyllotaxyAdditionalAngle = ParametricSettings.PhyllotaxySettings.PhyllotaxyAdditionalAngle, .ResetPhyllotaxy = ParametricSettings.PhyllotaxySettings.ResetPhyllotaxy, .PhyllotaxyOffset = ParametricSettings.PhyllotaxySettings.PhyllotaxyOffset };
330   Объявляет — const FParametricSettings::FAngleSettings AngleSettings = { .Rotation = ParametricSettings.AngleSettings.Rotation, .AxilAngle = ParametricSettings.AngleSettings.AxilAngle, .RandomizeAxilAngleMinimum = ParametricSettings.AngleSettings.RandomizeAxilAngleMinimum, .RandomizeAxilAngleMaximum = ParametricSettings.AngleSettings.RandomizeAxilAngleMaximum, .AxilAngleRampBasis = ParametricSettings.AngleSettings.AxilAngleRampBasis == EPVDistributionBasis::Plant ? FParametricSettings::EDistributionBasis::Plant : FParametricSettings::EDistributionBasis::Branch, .AxilAngleRamp = &ParametricSettings.AngleSettings.AxilAngleRamp };
341   Объявляет — const FParametricSettings::FScaleSettings ScaleSettings = { .ScaleRampBasis = ParametricSettings.ScaleSettings.ScaleRampBasis == EPVDistributionBasis::Plant ? FParametricSettings::EDistributionBasis::Plant : FParametricSettings::EDistributionBasis::Branch, .BaseScale = ParametricSettings.ScaleSettings.BaseScale, .RandomizeScaleMinimum = ParametricSettings.ScaleSettings.RandomizeScaleMinimum, .RandomizeScaleMaximum = ParametricSettings.ScaleSettings.RandomizeScaleMaximum, .ScaleRamp = &ParametricSettings.ScaleSettings.ScaleRamp, .BranchScaleImpact = ParametricSettings.ScaleSettings.BranchScaleImpact };
352   Вызывает FPVGrafter::DistributeGraftWithParametricSettings( OutCollection, SourceGraftCollections, SpacingSettings, PhyllotaxySettings, AngleSettings, ScaleSettings, VectorSettings, ConditionSettings, Settings->RandomSeed, Settings->bRecomputeLight)
365 Вызывает OutManagedArrayCollectionData->Initialize(MoveTemp(OutCollection))
366 Вызывает InContext->OutputData.TaggedData.Emplace(OutManagedArrayCollectionData)
368 Возвращает true
```

<a id="sym-312052"></a>

## UPVGraftDistributorSettings::GetDefaultNodeName

Plugins/Experimental/ProceduralVegetationEditor/Source/ProceduralVegetation/Private/Nodes/PVGraftDistributorSettings.h, строка 25 · function

```
FName UPVGraftDistributorSettings::GetDefaultNodeName() const
```

AST · строки 25–25

```
25 Возвращает FName(TEXT("GraftDistributor"))
```

<a id="sym-312053"></a>

## UPVGraftDistributorSettings::GetDefaultNodeTitle

Plugins/Experimental/ProceduralVegetationEditor/Source/ProceduralVegetation/Private/Nodes/PVGraftDistributorSettings.h, строка 26 · prototype

```
FText UPVGraftDistributorSettings::GetDefaultNodeTitle() const
```

[Разбор связанной реализации](symbols-0313.md#sym-312043)

<a id="sym-312054"></a>

## UPVGraftDistributorSettings::GetNodeTooltipText

Plugins/Experimental/ProceduralVegetationEditor/Source/ProceduralVegetation/Private/Nodes/PVGraftDistributorSettings.h, строка 27 · prototype

```
FText UPVGraftDistributorSettings::GetNodeTooltipText() const
```

[Разбор связанной реализации](symbols-0313.md#sym-312044)

<a id="sym-312055"></a>

## UPVGraftDistributorSettings::GetNodeTitleColor

Plugins/Experimental/ProceduralVegetationEditor/Source/ProceduralVegetation/Private/Nodes/PVGraftDistributorSettings.h, строка 28 · prototype

```
FLinearColor UPVGraftDistributorSettings::GetNodeTitleColor() const
```

[Разбор связанной реализации](symbols-0313.md#sym-312041)

<a id="sym-312056"></a>

## UPVGraftDistributorSettings::GetCategoryOverride

Plugins/Experimental/ProceduralVegetationEditor/Source/ProceduralVegetation/Private/Nodes/PVGraftDistributorSettings.h, строка 29 · prototype

```
FText UPVGraftDistributorSettings::GetCategoryOverride() const
```

[Разбор связанной реализации](symbols-0313.md#sym-312042)

<a id="sym-312057"></a>

## UPVGraftDistributorSettings::GetDefaultRenderType

Plugins/Experimental/ProceduralVegetationEditor/Source/ProceduralVegetation/Private/Nodes/PVGraftDistributorSettings.h, строка 32 · function

```
TArray<EPVRenderType> UPVGraftDistributorSettings::GetDefaultRenderType() const
```

AST · строки 32–32

```
32 Возвращает TArray{EPVRenderType::PointData}
```

<a id="sym-312058"></a>

## UPVGraftDistributorSettings::CanEditChange

Plugins/Experimental/ProceduralVegetationEditor/Source/ProceduralVegetation/Private/Nodes/PVGraftDistributorSettings.h, строка 38 · prototype

```
bool UPVGraftDistributorSettings::CanEditChange(const FProperty * InProperty) const
```

[Разбор связанной реализации](symbols-0313.md#sym-312045)

<a id="sym-312059"></a>

## UPVGraftDistributorSettings::InputPinProperties

Plugins/Experimental/ProceduralVegetationEditor/Source/ProceduralVegetation/Private/Nodes/PVGraftDistributorSettings.h, строка 41 · prototype

```
TArray<FPCGPinProperties> UPVGraftDistributorSettings::InputPinProperties() const
```

[Разбор связанной реализации](symbols-0313.md#sym-312046)

<a id="sym-312060"></a>

## UPVGraftDistributorSettings::GetOutputPinTypeIdentifier

Plugins/Experimental/ProceduralVegetationEditor/Source/ProceduralVegetation/Private/Nodes/PVGraftDistributorSettings.h, строка 42 · prototype

```
FPCGDataTypeIdentifier UPVGraftDistributorSettings::GetOutputPinTypeIdentifier() const
```

[Разбор связанной реализации](symbols-0313.md#sym-312047)

<a id="sym-312061"></a>

## UPVGraftDistributorSettings::GetSkeletonPinTypeIdentifier

Plugins/Experimental/ProceduralVegetationEditor/Source/ProceduralVegetation/Private/Nodes/PVGraftDistributorSettings.h, строка 43 · prototype

```
FPCGDataTypeIdentifier UPVGraftDistributorSettings::GetSkeletonPinTypeIdentifier() const
```

[Разбор связанной реализации](symbols-0313.md#sym-312048)

<a id="sym-312062"></a>

## UPVGraftDistributorSettings::GetGraftPinTypeIdentifier

Plugins/Experimental/ProceduralVegetationEditor/Source/ProceduralVegetation/Private/Nodes/PVGraftDistributorSettings.h, строка 44 · prototype

```
FPCGDataTypeIdentifier UPVGraftDistributorSettings::GetGraftPinTypeIdentifier() const
```

[Разбор связанной реализации](symbols-0313.md#sym-312049)

<a id="sym-312063"></a>

## UPVGraftDistributorSettings::CreateElement

Plugins/Experimental/ProceduralVegetationEditor/Source/ProceduralVegetation/Private/Nodes/PVGraftDistributorSettings.h, строка 45 · prototype

```
FPCGElementPtr UPVGraftDistributorSettings::CreateElement() const
```

[Разбор связанной реализации](symbols-0313.md#sym-312050)

<a id="sym-312064"></a>

## FPVGraftDistributorElement::ExecuteInternal

Plugins/Experimental/ProceduralVegetationEditor/Source/ProceduralVegetation/Private/Nodes/PVGraftDistributorSettings.h, строка 77 · prototype

```
bool FPVGraftDistributorElement::ExecuteInternal(FPCGContext * InContext) const
```

[Разбор связанной реализации](symbols-0313.md#sym-312051)

<a id="sym-312065"></a>

## UPVGraftPaletteSettings::UPVGraftPaletteSettings

Plugins/Experimental/ProceduralVegetationEditor/Source/ProceduralVegetation/Private/Nodes/PVGraftPaletteSettings.cpp, строка 18 · function

```
UPVGraftPaletteSettings::UPVGraftPaletteSettings()
```

AST · строки 18–24

```
20 Если (PCGHelpers::IsNewObjectAndNotDefault(this))
22   Записывает в GraftInfos значение {{false, FPVDistributionConditions{}}}
```

<a id="sym-312066"></a>

## UPVGraftPaletteSettings::GetNodeTitleColor

Plugins/Experimental/ProceduralVegetationEditor/Source/ProceduralVegetation/Private/Nodes/PVGraftPaletteSettings.cpp, строка 27 · function

```
FLinearColor UPVGraftPaletteSettings::GetNodeTitleColor() const
```

AST · строки 27–30

```
29 Возвращает PV::NodeColors::Growth
```

<a id="sym-312067"></a>

## UPVGraftPaletteSettings::GetCategoryOverride

Plugins/Experimental/ProceduralVegetationEditor/Source/ProceduralVegetation/Private/Nodes/PVGraftPaletteSettings.cpp, строка 32 · function

```
FText UPVGraftPaletteSettings::GetCategoryOverride() const
```

AST · строки 32–35

```
34 Возвращает PV::Categories::Growth
```

<a id="sym-312068"></a>

## UPVGraftPaletteSettings::GetDefaultNodeTitle

Plugins/Experimental/ProceduralVegetationEditor/Source/ProceduralVegetation/Private/Nodes/PVGraftPaletteSettings.cpp, строка 38 · function

```
FText UPVGraftPaletteSettings::GetDefaultNodeTitle() const
```

Возвращает результат LOCTEXT с аргументами "NodeTitle", "Graft Palette". Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 38–41

```
40 Возвращает LOCTEXT("NodeTitle", "Graft Palette")
```

<a id="sym-312069"></a>

## UPVGraftPaletteSettings::GetNodeTooltipText

Plugins/Experimental/ProceduralVegetationEditor/Source/ProceduralVegetation/Private/Nodes/PVGraftPaletteSettings.cpp, строка 43 · function

```
FText UPVGraftPaletteSettings::GetNodeTooltipText() const
```

AST · строки 43–51

```
45 Возвращает LOCTEXT("NodeTooltip", "Collects pre-grown plant skeletons (grafts) into a single palette for the Graft Distributor. " "Each entry on this node exposes an input pin where a grown skeleton can be wired in. " "The Graft Distributor picks one graft per attachment point on the main plant, using each entry's Attributes to match against the point's sampled conditions." "\n\nPress Ctrl + L to lock/unlock node output" )
```

<a id="sym-312070"></a>

## UPVGraftPaletteSettings::InputPinProperties

Plugins/Experimental/ProceduralVegetationEditor/Source/ProceduralVegetation/Private/Nodes/PVGraftPaletteSettings.cpp, строка 54 · function

```
TArray<FPCGPinProperties> UPVGraftPaletteSettings::InputPinProperties() const
```

AST · строки 54–73

```
56 Объявляет — TArray<FPCGPinProperties> Properties;
58 Если (GraftInfos.Num() > 0)
60   Цикл — for (int32 i = 0; i < GraftInfos.Num(); i++)
62     Объявляет — FName PinName = FName(*FString::Printf(TEXT("Graft %d"), i + 1));
63     Объявляет — FPCGPinProperties& Pin = Properties.Emplace_GetRef(PinName, GetInputPinTypeIdentifier());
64     Если (GraftInfos[i].bUseAsMask)
66       Записывает в Pin.bInvisiblePin значение true
68     Записывает в Pin.bAllowMultipleData значение false
72 Возвращает Properties
```

<a id="sym-312071"></a>

## UPVGraftPaletteSettings::GetOutputPinTypeIdentifier

Plugins/Experimental/ProceduralVegetationEditor/Source/ProceduralVegetation/Private/Nodes/PVGraftPaletteSettings.cpp, строка 75 · function

```
FPCGDataTypeIdentifier UPVGraftPaletteSettings::GetOutputPinTypeIdentifier() const
```

AST · строки 75–78

```
77 Возвращает FPCGDataTypeIdentifier{FPVDataTypeInfoGrafterPalette::AsId()}
```

<a id="sym-312072"></a>

## UPVGraftPaletteSettings::GetInputPinTypeIdentifier

Plugins/Experimental/ProceduralVegetationEditor/Source/ProceduralVegetation/Private/Nodes/PVGraftPaletteSettings.cpp, строка 80 · function

```
FPCGDataTypeIdentifier UPVGraftPaletteSettings::GetInputPinTypeIdentifier() const
```

AST · строки 80–83

```
82 Возвращает FPCGDataTypeIdentifier{FPVDataTypeInfoGrowth::AsId()}
82 Операция — ;
```

<a id="sym-312073"></a>

## UPVGraftPaletteSettings::CreateElement

Plugins/Experimental/ProceduralVegetationEditor/Source/ProceduralVegetation/Private/Nodes/PVGraftPaletteSettings.cpp, строка 85 · function

```
FPCGElementPtr UPVGraftPaletteSettings::CreateElement() const
```

AST · строки 85–88

```
87 Возвращает MakeShared<FPVGraftPaletteElement>()
```

<a id="sym-312074"></a>

## UPVGraftPaletteSettings::PostLoad

Plugins/Experimental/ProceduralVegetationEditor/Source/ProceduralVegetation/Private/Nodes/PVGraftPaletteSettings.cpp, строка 90 · function

```
void UPVGraftPaletteSettings::PostLoad()
```

AST с фрагментами · строки 90–108

```
92 Вызывает Super::PostLoad()
94 Объявляет — PRAGMA_DISABLE_DEPRECATION_WARNINGS if (GrafterInfos.Num())
98 Вызывает GraftInfos.Empty()
99 Цикл — for (int32 i = 0; i < GrafterInfos.Num(); i++)
101   Вызывает GraftInfos.Emplace(false, GrafterInfos[i])
105 Вызывает GrafterInfos.Empty()
107 Операция — PRAGMA_ENABLE_DEPRECATION_WARNINGS
```

<a id="sym-312075"></a>

## FPVGraftPaletteElement::ExecuteInternal

Plugins/Experimental/ProceduralVegetationEditor/Source/ProceduralVegetation/Private/Nodes/PVGraftPaletteSettings.cpp, строка 110 · function

```
bool FPVGraftPaletteElement::ExecuteInternal(FPCGContext * InContext) const
```

AST · строки 110–173

```
112 Вызывает TRACE_CPUPROFILER_EVENT_SCOPE(FPVGraftPaletteElement::Execute)
114 Вызывает check(InContext)
116 Объявляет — const UPVGraftPaletteSettings* Settings = InContext->GetInputSettings<UPVGraftPaletteSettings>();
117 Вызывает check(Settings)
119 Объявляет — TArray<TObjectPtr<UPVGrowthData>> GrowthDataElements;
121 Объявляет — const TArray<FPCGPinProperties> InputPins = Settings->AllInputPinProperties();
122 Объявляет — const int32 NumOfInputPins = InputPins.Num();
123 Цикл — for (int32 PinIndex = 0; PinIndex < NumOfInputPins; PinIndex++)
125   Объявляет — const FName PinName = InputPins[PinIndex].Label;
126   Объявляет — const TArray<FPCGTaggedData> Inputs = InContext->InputData.GetInputsByPin(PinName);
128   Если (Settings->GraftInfos.IsValidIndex(PinIndex))
130     Объявляет — UPVGrowthData* NewGrowthDataElement = FPCGContext::NewObject_AnyThread<UPVGrowthData>(InContext);
132     Объявляет — FManagedArrayCollection OutCopy;
133     Объявляет — PV::Facades::FMetaInfoFacade Facade(OutCopy);
135     Объявляет — const FPVGraftInfo& GrafterInfo = Settings->GraftInfos[PinIndex];
137     Объявляет — const UPVGrowthData* InGrowthData = Inputs.IsValidIndex(0) ? Cast<UPVGrowthData>(Inputs[0].Data) : nullptr;
138     Если (!GrafterInfo.bUseAsMask && InGrowthData)
140       Если (PV::Utilities::IsValidGrowthData(InGrowthData->GetCollection()))
142         Вызывает InGrowthData->GetCollection().CopyTo(&OutCopy)
144       Иначе
146         Вызывает PCGLog::InputOutput::LogInvalidInputDataError(InContext)
147         Возвращает true
150     Иначе
150       Если (!GrafterInfo.bUseAsMask && !InGrowthData)
152         Вызывает PCGLog::InputOutput::LogInvalidInputDataError(InContext)
153         Возвращает true
155       Иначе
155         Если (GrafterInfo.bUseAsMask && InGrowthData)
157           Вызывает PCGLog::LogWarningOnGraph(LOCTEXT("MaskPinWithGrowthData", "A mask pin is connected to growth data. It will be ignored"), InContext)
160     Вызывает Facade.SetGraftAttributes(GrafterInfo)
162     Вызывает NewGrowthDataElement->Initialize(MoveTemp(OutCopy))
163     Вызывает GrowthDataElements.Add(NewGrowthDataElement)
167 Объявляет — UPVGrafterPaletteData* OutPalette = FPCGContext::NewObject_AnyThread<UPVGrafterPaletteData>(InContext);
168 Вызывает OutPalette->Initialize(MoveTemp(GrowthDataElements))
170 Вызывает InContext->OutputData.TaggedData.Emplace(OutPalette)
172 Возвращает true
```

<a id="sym-312076"></a>

## UPVGraftPaletteSettings::UPVGraftPaletteSettings

Plugins/Experimental/ProceduralVegetationEditor/Source/ProceduralVegetation/Private/Nodes/PVGraftPaletteSettings.h, строка 20 · prototype

```
UPVGraftPaletteSettings::UPVGraftPaletteSettings()
```

[Разбор связанной реализации](symbols-0313.md#sym-312065)

<a id="sym-312077"></a>

## UPVGraftPaletteSettings::GetDefaultNodeName

Plugins/Experimental/ProceduralVegetationEditor/Source/ProceduralVegetation/Private/Nodes/PVGraftPaletteSettings.h, строка 23 · function

```
FName UPVGraftPaletteSettings::GetDefaultNodeName() const
```

AST · строки 23–23

```
23 Возвращает FName(TEXT("Graft Palette"))
```

<a id="sym-312078"></a>

## UPVGraftPaletteSettings::GetDefaultNodeTitle

Plugins/Experimental/ProceduralVegetationEditor/Source/ProceduralVegetation/Private/Nodes/PVGraftPaletteSettings.h, строка 24 · prototype

```
FText UPVGraftPaletteSettings::GetDefaultNodeTitle() const
```

[Разбор связанной реализации](symbols-0313.md#sym-312068)

<a id="sym-312079"></a>

## UPVGraftPaletteSettings::GetNodeTooltipText

Plugins/Experimental/ProceduralVegetationEditor/Source/ProceduralVegetation/Private/Nodes/PVGraftPaletteSettings.h, строка 25 · prototype

```
FText UPVGraftPaletteSettings::GetNodeTooltipText() const
```

[Разбор связанной реализации](symbols-0313.md#sym-312069)

<a id="sym-312080"></a>

## UPVGraftPaletteSettings::GetNodeTitleColor

Plugins/Experimental/ProceduralVegetationEditor/Source/ProceduralVegetation/Private/Nodes/PVGraftPaletteSettings.h, строка 26 · prototype

```
FLinearColor UPVGraftPaletteSettings::GetNodeTitleColor() const
```

[Разбор связанной реализации](symbols-0313.md#sym-312066)

<a id="sym-312081"></a>

## UPVGraftPaletteSettings::GetCategoryOverride

Plugins/Experimental/ProceduralVegetationEditor/Source/ProceduralVegetation/Private/Nodes/PVGraftPaletteSettings.h, строка 27 · prototype

```
FText UPVGraftPaletteSettings::GetCategoryOverride() const
```

[Разбор связанной реализации](symbols-0313.md#sym-312067)

<a id="sym-312082"></a>

## UPVGraftPaletteSettings::GetDefaultRenderType

Plugins/Experimental/ProceduralVegetationEditor/Source/ProceduralVegetation/Private/Nodes/PVGraftPaletteSettings.h, строка 29 · function

```
TArray<EPVRenderType> UPVGraftPaletteSettings::GetDefaultRenderType() const
```

AST · строки 29–29

```
29 Возвращает TArray{ EPVRenderType::GrafterGrid }
```

<a id="sym-312083"></a>

## UPVGraftPaletteSettings::GetSupportedRenderTypes

Plugins/Experimental/ProceduralVegetationEditor/Source/ProceduralVegetation/Private/Nodes/PVGraftPaletteSettings.h, строка 30 · function

```
TArray<EPVRenderType> UPVGraftPaletteSettings::GetSupportedRenderTypes() const
```

AST · строки 30–30

```
30 Возвращает TArray{ EPVRenderType::GrafterGrid }
```

<a id="sym-312084"></a>

## UPVGraftPaletteSettings::InputPinProperties

Plugins/Experimental/ProceduralVegetationEditor/Source/ProceduralVegetation/Private/Nodes/PVGraftPaletteSettings.h, строка 34 · prototype

```
TArray<FPCGPinProperties> UPVGraftPaletteSettings::InputPinProperties() const
```

[Разбор связанной реализации](symbols-0313.md#sym-312070)

<a id="sym-312085"></a>

## UPVGraftPaletteSettings::GetOutputPinTypeIdentifier

Plugins/Experimental/ProceduralVegetationEditor/Source/ProceduralVegetation/Private/Nodes/PVGraftPaletteSettings.h, строка 35 · prototype

```
FPCGDataTypeIdentifier UPVGraftPaletteSettings::GetOutputPinTypeIdentifier() const
```

[Разбор связанной реализации](symbols-0313.md#sym-312071)

<a id="sym-312086"></a>

## UPVGraftPaletteSettings::GetInputPinTypeIdentifier

Plugins/Experimental/ProceduralVegetationEditor/Source/ProceduralVegetation/Private/Nodes/PVGraftPaletteSettings.h, строка 36 · prototype

```
FPCGDataTypeIdentifier UPVGraftPaletteSettings::GetInputPinTypeIdentifier() const
```

[Разбор связанной реализации](symbols-0313.md#sym-312072)

<a id="sym-312087"></a>

## UPVGraftPaletteSettings::CreateElement

Plugins/Experimental/ProceduralVegetationEditor/Source/ProceduralVegetation/Private/Nodes/PVGraftPaletteSettings.h, строка 37 · prototype

```
FPCGElementPtr UPVGraftPaletteSettings::CreateElement() const
```

[Разбор связанной реализации](symbols-0313.md#sym-312073)

<a id="sym-312088"></a>

## UPVGraftPaletteSettings::PostLoad

Plugins/Experimental/ProceduralVegetationEditor/Source/ProceduralVegetation/Private/Nodes/PVGraftPaletteSettings.h, строка 40 · prototype

```
void UPVGraftPaletteSettings::PostLoad()
```

[Разбор связанной реализации](symbols-0313.md#sym-312074)

<a id="sym-312089"></a>

## FPVGraftPaletteElement::ExecuteInternal

Plugins/Experimental/ProceduralVegetationEditor/Source/ProceduralVegetation/Private/Nodes/PVGraftPaletteSettings.h, строка 53 · prototype

```
bool FPVGraftPaletteElement::ExecuteInternal(FPCGContext * InContext) const
```

[Разбор связанной реализации](symbols-0313.md#sym-312075)

<a id="sym-312090"></a>

## FPVGraftPaletteElement::ShouldComputeFullOutputDataCrc

Plugins/Experimental/ProceduralVegetationEditor/Source/ProceduralVegetation/Private/Nodes/PVGraftPaletteSettings.h, строка 54 · function

```
bool FPVGraftPaletteElement::ShouldComputeFullOutputDataCrc(FPCGContext * Context) const
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 54–54

```
54 Возвращает true
```

<a id="sym-312091"></a>

## FPVGraftPaletteElement::CanExecuteOnlyOnMainThread

Plugins/Experimental/ProceduralVegetationEditor/Source/ProceduralVegetation/Private/Nodes/PVGraftPaletteSettings.h, строка 57 · function

```
bool FPVGraftPaletteElement::CanExecuteOnlyOnMainThread(FPCGContext * Context) const
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 57–57

```
57 Возвращает true
```

<a id="sym-312092"></a>

## UPVGravitySettings::GetNodeTitleColor

Plugins/Experimental/ProceduralVegetationEditor/Source/ProceduralVegetation/Private/Nodes/PVGravitySettings.cpp, строка 15 · function

```
FLinearColor UPVGravitySettings::GetNodeTitleColor() const
```

AST · строки 15–18

```
17 Возвращает PV::NodeColors::PostGrowthModifiers
```

<a id="sym-312093"></a>

## UPVGravitySettings::GetCategoryOverride

Plugins/Experimental/ProceduralVegetationEditor/Source/ProceduralVegetation/Private/Nodes/PVGravitySettings.cpp, строка 20 · function

```
FText UPVGravitySettings::GetCategoryOverride() const
```

AST · строки 20–23

```
22 Возвращает PV::Categories::PostGrowthModifiers
```

<a id="sym-312094"></a>

## UPVGravitySettings::GetDefaultNodeTitle

Plugins/Experimental/ProceduralVegetationEditor/Source/ProceduralVegetation/Private/Nodes/PVGravitySettings.cpp, строка 26 · function

```
FText UPVGravitySettings::GetDefaultNodeTitle() const
```

Возвращает результат LOCTEXT с аргументами "NodeTitle", "Gravity". Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 26–29

```
28 Возвращает LOCTEXT("NodeTitle", "Gravity")
```

<a id="sym-312095"></a>

## UPVGravitySettings::GetNodeTooltipText

Plugins/Experimental/ProceduralVegetationEditor/Source/ProceduralVegetation/Private/Nodes/PVGravitySettings.cpp, строка 31 · function

```
FText UPVGravitySettings::GetNodeTooltipText() const
```

AST · строки 31–38

```
33 Возвращает LOCTEXT("NodeTooltip", "This node controls how generated vegetation responds to directional forces, mimicking natural phenomena such as the downward pull of gravity and the growth tendency toward the direction of the optimal light conditions.(phototropism)" "\n\n" "Adds bending or uprighting effects after growth has completed. Distinct from the Grower's built-in gravity (which runs during simulation). Useful for tweaking the result without re-running the simulation. Mode selects gravity (downward pull) or phototropic (upward toward light)." )
```

<a id="sym-312096"></a>

## UPVGravitySettings::GetInputPinTypeIdentifier

Plugins/Experimental/ProceduralVegetationEditor/Source/ProceduralVegetation/Private/Nodes/PVGravitySettings.cpp, строка 41 · function

```
FPCGDataTypeIdentifier UPVGravitySettings::GetInputPinTypeIdentifier() const
```

AST · строки 41–44

```
43 Возвращает FPCGDataTypeIdentifier{ FPVDataTypeInfoGrowth::AsId() }
```

<a id="sym-312097"></a>

## UPVGravitySettings::GetOutputPinTypeIdentifier

Plugins/Experimental/ProceduralVegetationEditor/Source/ProceduralVegetation/Private/Nodes/PVGravitySettings.cpp, строка 46 · function

```
FPCGDataTypeIdentifier UPVGravitySettings::GetOutputPinTypeIdentifier() const
```

AST · строки 46–49

```
48 Возвращает FPCGDataTypeIdentifier{ FPVDataTypeInfoGrowth::AsId() }
```

<a id="sym-312098"></a>

## UPVGravitySettings::CreateElement

Plugins/Experimental/ProceduralVegetationEditor/Source/ProceduralVegetation/Private/Nodes/PVGravitySettings.cpp, строка 51 · function

```
FPCGElementPtr UPVGravitySettings::CreateElement() const
```

AST · строки 51–54

```
53 Возвращает MakeShared<FPVGravityElement>()
```

<a id="sym-312099"></a>

## FPVGravityElement::ExecuteInternal

Plugins/Experimental/ProceduralVegetationEditor/Source/ProceduralVegetation/Private/Nodes/PVGravitySettings.cpp, строка 56 · function

```
bool FPVGravityElement::ExecuteInternal(FPCGContext * InContext) const
```

AST · строки 56–95

```
58 Вызывает TRACE_CPUPROFILER_EVENT_SCOPE(FPVGravityElement::Execute)
60 Вызывает check(InContext)
62 Объявляет — const UPVGravitySettings* Settings = InContext->GetInputSettings<UPVGravitySettings>();
63 Вызывает check(Settings)
65 Перебор — for (const FPCGTaggedData& Input : InContext->InputData.GetInputsByPin(PCGPinConstants::DefaultInputLabel))
67   Если (const UPVGrowthData* InputData = Cast<UPVGrowthData>(Input.Data))
69     Объявляет — FManagedArrayCollection OutCollection = InputData->GetCollection();
71     Объявляет — UPVGrowthData* OutManagedArrayCollectionData = FPCGContext::NewObject_AnyThread<UPVGrowthData>(InContext);
73     Ветка препроцессора — #if WITH_EDITORONLY_DATA
74       Вызывает PVE_LOOP_DEBUG_INIT(Settings, LoopDebugStepper, OutManagedArrayCollectionData)
77     Если (Settings->GravitySettings.Gravity != 0.0f)
79       Вызывает FPVGravity::ApplyGravity(Settings->GravitySettings, OutCollection)
82     Вызывает OutManagedArrayCollectionData->Initialize(MoveTemp(OutCollection))
83     Вызывает InContext->OutputData.TaggedData.Emplace(OutManagedArrayCollectionData)
85     Вызывает PVE_LOOP_DEBUG_END()
87   Иначе
89     Вызывает PCGLog::InputOutput::LogInvalidInputDataError(InContext)
90     Возвращает true
94 Возвращает true
```

<a id="sym-312100"></a>

## UPVGravitySettings::GetDefaultNodeName

Plugins/Experimental/ProceduralVegetationEditor/Source/ProceduralVegetation/Private/Nodes/PVGravitySettings.h, строка 16 · function

```
FName UPVGravitySettings::GetDefaultNodeName() const
```

AST · строки 16–16

```
16 Возвращает FName(TEXT("ProceduralVegetationGravity"))
```

<a id="sym-312101"></a>

## UPVGravitySettings::GetDefaultNodeTitle

Plugins/Experimental/ProceduralVegetationEditor/Source/ProceduralVegetation/Private/Nodes/PVGravitySettings.h, строка 17 · prototype

```
FText UPVGravitySettings::GetDefaultNodeTitle() const
```

[Разбор связанной реализации](symbols-0313.md#sym-312094)

<a id="sym-312102"></a>

## UPVGravitySettings::GetNodeTooltipText

Plugins/Experimental/ProceduralVegetationEditor/Source/ProceduralVegetation/Private/Nodes/PVGravitySettings.h, строка 18 · prototype

```
FText UPVGravitySettings::GetNodeTooltipText() const
```

[Разбор связанной реализации](symbols-0313.md#sym-312095)

<a id="sym-312103"></a>

## UPVGravitySettings::GetNodeTitleColor

Plugins/Experimental/ProceduralVegetationEditor/Source/ProceduralVegetation/Private/Nodes/PVGravitySettings.h, строка 19 · prototype

```
FLinearColor UPVGravitySettings::GetNodeTitleColor() const
```

[Разбор связанной реализации](symbols-0313.md#sym-312092)

<a id="sym-312104"></a>

## UPVGravitySettings::GetCategoryOverride

Plugins/Experimental/ProceduralVegetationEditor/Source/ProceduralVegetation/Private/Nodes/PVGravitySettings.h, строка 20 · prototype

```
FText UPVGravitySettings::GetCategoryOverride() const
```

[Разбор связанной реализации](symbols-0313.md#sym-312093)

<a id="sym-312105"></a>

## UPVGravitySettings::GetDefaultRenderType

Plugins/Experimental/ProceduralVegetationEditor/Source/ProceduralVegetation/Private/Nodes/PVGravitySettings.h, строка 22 · function

```
TArray<EPVRenderType> UPVGravitySettings::GetDefaultRenderType() const
```

AST · строки 22–22

```
22 Возвращает TArray{ EPVRenderType::PointData }
```

<a id="sym-312106"></a>

## UPVGravitySettings::GetInputPinTypeIdentifier

Plugins/Experimental/ProceduralVegetationEditor/Source/ProceduralVegetation/Private/Nodes/PVGravitySettings.h, строка 26 · prototype

```
FPCGDataTypeIdentifier UPVGravitySettings::GetInputPinTypeIdentifier() const
```

[Разбор связанной реализации](symbols-0313.md#sym-312096)

<a id="sym-312107"></a>

## UPVGravitySettings::GetOutputPinTypeIdentifier

Plugins/Experimental/ProceduralVegetationEditor/Source/ProceduralVegetation/Private/Nodes/PVGravitySettings.h, строка 27 · prototype

```
FPCGDataTypeIdentifier UPVGravitySettings::GetOutputPinTypeIdentifier() const
```

[Разбор связанной реализации](symbols-0313.md#sym-312097)

<a id="sym-312108"></a>

## UPVGravitySettings::CreateElement

Plugins/Experimental/ProceduralVegetationEditor/Source/ProceduralVegetation/Private/Nodes/PVGravitySettings.h, строка 29 · prototype

```
FPCGElementPtr UPVGravitySettings::CreateElement() const
```

[Разбор связанной реализации](symbols-0313.md#sym-312098)

<a id="sym-312109"></a>

## FPVGravityElement::ExecuteInternal

Plugins/Experimental/ProceduralVegetationEditor/Source/ProceduralVegetation/Private/Nodes/PVGravitySettings.h, строка 44 · prototype

```
bool FPVGravityElement::ExecuteInternal(FPCGContext * InContext) const
```

[Разбор связанной реализации](symbols-0313.md#sym-312099)

<a id="sym-312110"></a>

## UPVGrowerSettings::PostInitProperties

Plugins/Experimental/ProceduralVegetationEditor/Source/ProceduralVegetation/Private/Nodes/PVGrowerSettings.cpp, строка 30 · function

```
void UPVGrowerSettings::PostInitProperties()
```

AST · строки 30–48

```
32 Вызывает Super::PostInitProperties()
34 Если (PCGHelpers::IsNewObjectAndNotDefault(this))
36   Записывает в GrowerParams.FoliageMesh значение LoadObject<UStaticMesh>(nullptr, TEXT("/ProceduralVegetationEditor/DefaultAssets/Visualization/SM_SM_LeafScaled.SM_SM_LeafScaled"))
38   Ветка препроцессора — #if WITH_EDITOR
42     Если (GrowerParams.FoliageMesh)
44       Вызывает FPVLightDetection::BuildLeafMeshGeometry(GrowerParams.FoliageMesh, GrowerParams.CachedLeafMeshGeometry)
```

<a id="sym-312111"></a>

## UPVGrowerSettings::PostLoad

Plugins/Experimental/ProceduralVegetationEditor/Source/ProceduralVegetation/Private/Nodes/PVGrowerSettings.cpp, строка 50 · function

```
void UPVGrowerSettings::PostLoad()
```

AST · строки 50–69

```
52 Вызывает Super::PostLoad()
54 Если (GrowerParams.Auxin.MinGravitationalDot != 0.0f)
56   Записывает в GrowerParams.GravityParams.MinGravitationalDot значение GrowerParams.Auxin.MinGravitationalDot
57   Записывает в GrowerParams.Auxin.MinGravitationalDot значение 0.0f
60 Ветка препроцессора — #if WITH_EDITOR
64   Если (GrowerParams.FoliageMesh)
66     Вызывает FPVLightDetection::BuildLeafMeshGeometry(GrowerParams.FoliageMesh, GrowerParams.CachedLeafMeshGeometry)
```

<a id="sym-312112"></a>

## UPVGrowerSettings::GetNodeTitleColor

Plugins/Experimental/ProceduralVegetationEditor/Source/ProceduralVegetation/Private/Nodes/PVGrowerSettings.cpp, строка 72 · function

```
FLinearColor UPVGrowerSettings::GetNodeTitleColor() const
```

AST · строки 72–75

```
74 Возвращает PV::NodeColors::Growth
```

<a id="sym-312113"></a>

## UPVGrowerSettings::GetCategoryOverride

Plugins/Experimental/ProceduralVegetationEditor/Source/ProceduralVegetation/Private/Nodes/PVGrowerSettings.cpp, строка 77 · function

```
FText UPVGrowerSettings::GetCategoryOverride() const
```

AST · строки 77–80

```
79 Возвращает PV::Categories::Growth
```

<a id="sym-312114"></a>

## UPVGrowerSettings::GetDefaultNodeTitle

Plugins/Experimental/ProceduralVegetationEditor/Source/ProceduralVegetation/Private/Nodes/PVGrowerSettings.cpp, строка 83 · function

```
FText UPVGrowerSettings::GetDefaultNodeTitle() const
```

Возвращает результат LOCTEXT с аргументами "NodeTitle", "Grower". Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 83–86

```
85 Возвращает LOCTEXT("NodeTitle", "Grower")
```

<a id="sym-312115"></a>

## UPVGrowerSettings::GetNodeTooltipText

Plugins/Experimental/ProceduralVegetationEditor/Source/ProceduralVegetation/Private/Nodes/PVGrowerSettings.cpp, строка 88 · function

```
FText UPVGrowerSettings::GetNodeTooltipText() const
```

Возвращает результат LOCTEXT с аргументами "NodeTooltip", "Grow a plant from a seed point using hormone-driven simulation." "\n\n" "The core PVE node. Takes one or more seed points and runs a multi-cycle growth simulation that produces a branch skeleton. When no seed is provided a default is automatically produced internally. Configure every aspect of growth — phyllotaxy, gravity, phototropism, senescence, bifurcation, foliage — through this node's inline parameters or via Standalone Override nodes." . Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 88–95

```
90 Возвращает LOCTEXT("NodeTooltip", "Grow a plant from a seed point using hormone-driven simulation." "\n\n" "The core PVE node. Takes one or more seed points and runs a multi-cycle growth simulation that produces a branch skeleton. When no seed is provided a default is automatically produced internally. Configure every aspect of growth — phyllotaxy, gravity, phototropism, senescence, bifurcation, foliage — through this node's inline parameters or via Standalone Override nodes." )
```

<a id="sym-312116"></a>

## UPVGrowerSettings::GetViewportObjects

Plugins/Experimental/ProceduralVegetationEditor/Source/ProceduralVegetation/Private/Nodes/PVGrowerSettings.cpp, строка 97 · function

```
TMap<UObject *,FTransform> UPVGrowerSettings::GetViewportObjects() const
```

AST · строки 97–106

```
99 Объявляет — TMap<UObject*, FTransform> ViewportObjects;
100 Перебор — for (auto Item : GrowerParams.ColliderSettings)
102   Вызывает ViewportObjects.Add(Item.Mesh.Get(), Item.Transform)
105 Возвращает ViewportObjects
```

<a id="sym-312117"></a>

## UPVGrowerSettings::PostEditChangeProperty

Plugins/Experimental/ProceduralVegetationEditor/Source/ProceduralVegetation/Private/Nodes/PVGrowerSettings.cpp, строка 108 · function

```
void UPVGrowerSettings::PostEditChangeProperty(FPropertyChangedEvent & PropertyChangedEvent)
```

AST · строки 108–140

```
110 Если (PropertyChangedEvent.Property && PropertyChangedEvent.Property->GetFName() == GET_MEMBER_NAME_CHECKED(UPVGrowerSettings, Preset))
113   Если (Preset)
115     Записывает в GrowerParams значение Preset->GrowthParams
120     Вызывает GrowerParams.CachedLeafMeshGeometry.Reset()
121     Если (GrowerParams.FoliageMesh)
123       Вызывает FPVLightDetection::BuildLeafMeshGeometry(GrowerParams.FoliageMesh, GrowerParams.CachedLeafMeshGeometry)
128 Если (PropertyChangedEvent.GetMemberPropertyName() == GET_MEMBER_NAME_CHECKED(UPVGrowerSettings, GrowerParams) && PropertyChangedEvent.Property && PropertyChangedEvent.Property->GetFName() == GET_MEMBER_NAME_CHECKED(FPVGrowerParams, FoliageMesh))
132   Вызывает GrowerParams.CachedLeafMeshGeometry.Reset()
133   Если (GrowerParams.FoliageMesh)
135     Вызывает FPVLightDetection::BuildLeafMeshGeometry(GrowerParams.FoliageMesh, GrowerParams.CachedLeafMeshGeometry)
139 Вызывает Super::PostEditChangeProperty(PropertyChangedEvent)
```

<a id="sym-312118"></a>

## UPVGrowerSettings::CanEditChange

Plugins/Experimental/ProceduralVegetationEditor/Source/ProceduralVegetation/Private/Nodes/PVGrowerSettings.cpp, строка 145 · function

```
bool UPVGrowerSettings::CanEditChange(const FProperty * InProperty) const
```

AST · строки 145–324

```
147 Если (!InProperty || !Super::CanEditChange(InProperty))
149   Возвращает false
152 Объявляет — const UPCGNode* Node = Cast<UPCGNode>(GetOuter());
153 Если (!Node)
155   Возвращает true
159 Объявляет — auto Disconnected = [Node](const FName& PinLabel) -> bool { return !Node->IsInputPinConnected(PinLabel); };
168 Объявляет — auto GetCombinedTargets = [Node](const FName& PinLabel) -> FPVGrowerSettingsTargetInfo { FPVGrowerSettingsTargetInfo Combined; Combined.bTrunk = false; Combined.bBranch = false; const UPCGPin* InputPin = Node->GetInputPin(PinLabel); if (!InputPin) return Combined; for (const UPCGEdge* Edge : InputPin->Edges) { if (!Edge || !Edge->InputPin || !Edge->InputPin->Node) continue; const UPCGSettings* S = Edge->InputPin->Node->GetSettings(); if (!S) continue; const FPVGrowerSettingsTargetInfo* Targets = nullptr; if (const UPVGrowerPhyllotaxySettings* PhyllotaxyS = Cast<UPVGrowerPhyllotaxySettings>(S)) Targets = &PhyllotaxyS->ParamsWithTargets.Targets; else if (const UPVGrowerPhototropismSettings* PhototropismS = Cast<UPVGrowerPhototropismSettings>(S)) Targets = &PhototropismS->ParamsWithTargets.Targets; else if (const UPVGrowerAuxinSettings* AuxinS = Cast<UPVGrowerAuxinSettings>(S)) Targets = &AuxinS->ParamsWithTargets.Targets; else if (const UPVGrowerDirectionalSettings* DirectionalS = Cast<UPVGrowerDirectionalSettings>(S)) Targets = &DirectionalS->ParamsWithTargets.Targets; else if (const UPVGrowerBifurcationSettings* BifurcationS = Cast<UPVGrowerBifurcationSettings>(S)) Targets = &BifurcationS->ParamsWithTargets.Targets; if (Targets) { Combined.bTrunk |= Targets->bTrunk; Combined.bBranch |= Targets->bBranch; } else { // Unknown settings type: conservatively disable both sides. Combined.bTrunk = Combined.bBranch = true; } } return Combined; };
215 Объявляет — auto GetCombinedFoliageTarget = [Node](const FName& PinLabel) -> bool { const UPCGPin* InputPin = Node->GetInputPin(PinLabel); if (!InputPin) return false; for (const UPCGEdge* Edge : InputPin->Edges) { if (!Edge || !Edge->InputPin || !Edge->InputPin->Node) continue; if (const UPVGrowerPhyllotaxySettings* PhyllotaxyS = Cast<UPVGrowerPhyllotaxySettings>( Edge->InputPin->Node->GetSettings())) { if (PhyllotaxyS->ParamsWithTargets.Targets.bFoliage) return true; } } return false; };
231 Объявляет — const UStruct* OwnerStruct = InProperty->GetOwnerStruct();
240 Если (OwnerStruct == FPVGrowerParams::StaticStruct())
242   Объявляет — const FName PropName = InProperty->GetFName();
245   Если (PropName == GET_MEMBER_NAME_CHECKED(FPVGrowerParams, Phyllotaxy))
247     Возвращает !GetCombinedTargets(PV::Pins::GrowerPhyllotaxyInputLabel).bTrunk
249   Если (PropName == GET_MEMBER_NAME_CHECKED(FPVGrowerParams, bBranchPhyllotaxySameAsTrunk) || PropName == GET_MEMBER_NAME_CHECKED(FPVGrowerParams, BranchPhyllotaxy))
252     Возвращает !GetCombinedTargets(PV::Pins::GrowerPhyllotaxyInputLabel).bBranch
254   Если (PropName == GET_MEMBER_NAME_CHECKED(FPVGrowerParams, bLeafPhyllotaxySameAsBranch) || PropName == GET_MEMBER_NAME_CHECKED(FPVGrowerParams, LeafPhyllotaxy))
257     Возвращает !GetCombinedFoliageTarget(PV::Pins::GrowerPhyllotaxyInputLabel)
261   Если (PropName == GET_MEMBER_NAME_CHECKED(FPVGrowerParams, TrunkGrowth))
262     Возвращает Disconnected(PV::Pins::GrowerGrowthInputLabel)
265   Если (PropName == GET_MEMBER_NAME_CHECKED(FPVGrowerParams, Phototropism))
267     Возвращает !GetCombinedTargets(PV::Pins::GrowerPhototropismInputLabel).bTrunk
269   Если (PropName == GET_MEMBER_NAME_CHECKED(FPVGrowerParams, bBranchPhototropismSameAsTrunk) || PropName == GET_MEMBER_NAME_CHECKED(FPVGrowerParams, BranchPhototropism))
272     Возвращает !GetCombinedTargets(PV::Pins::GrowerPhototropismInputLabel).bBranch
276   Если (PropName == GET_MEMBER_NAME_CHECKED(FPVGrowerParams, LightSenescence))
277     Возвращает Disconnected(PV::Pins::GrowerLightSenescenceInputLabel)
279   Если (PropName == GET_MEMBER_NAME_CHECKED(FPVGrowerParams, GravityParams))
280     Возвращает Disconnected(PV::Pins::GrowerGravityInputLabel)
282   Если (PropName == GET_MEMBER_NAME_CHECKED(FPVGrowerParams, AgeSenescence))
283     Возвращает Disconnected(PV::Pins::GrowerAgeSenescenceInputLabel)
286   Если (PropName == GET_MEMBER_NAME_CHECKED(FPVGrowerParams, Bifurcation))
288     Возвращает !GetCombinedTargets(PV::Pins::GrowerBifurcationInputLabel).bTrunk
290   Если (PropName == GET_MEMBER_NAME_CHECKED(FPVGrowerParams, BranchBifurcation))
292     Возвращает !GetCombinedTargets(PV::Pins::GrowerBifurcationInputLabel).bBranch
296   Если (PropName == GET_MEMBER_NAME_CHECKED(FPVGrowerParams, Directional))
298     Возвращает !GetCombinedTargets(PV::Pins::GrowerDirectionalInputLabel).bTrunk
300   Если (PropName == GET_MEMBER_NAME_CHECKED(FPVGrowerParams, bBranchDirectionalSameAsTrunk) || PropName == GET_MEMBER_NAME_CHECKED(FPVGrowerParams, BranchDirectional))
303     Возвращает !GetCombinedTargets(PV::Pins::GrowerDirectionalInputLabel).bBranch
307   Если (PropName == GET_MEMBER_NAME_CHECKED(FPVGrowerParams, Auxin))
309     Возвращает !GetCombinedTargets(PV::Pins::GrowerAuxinInputLabel).bTrunk
311   Если (PropName == GET_MEMBER_NAME_CHECKED(FPVGrowerParams, bBranchAuxinConditionSameAsTrunk) || PropName == GET_MEMBER_NAME_CHECKED(FPVGrowerParams, BranchAuxin))
314     Возвращает !GetCombinedTargets(PV::Pins::GrowerAuxinInputLabel).bBranch
318   Если (PropName == GET_MEMBER_NAME_CHECKED(FPVGrowerParams, Foliage) || PropName == GET_MEMBER_NAME_CHECKED(FPVGrowerParams, FoliageMesh))
320     Возвращает Disconnected(PV::Pins::GrowerFoliageInputLabel)
323 Возвращает true
```

<a id="sym-312119"></a>

## UPVGrowerSettings::CanEditChange::__anonf2bed3d60102

Plugins/Experimental/ProceduralVegetationEditor/Source/ProceduralVegetation/Private/Nodes/PVGrowerSettings.cpp, строка 160 · function

```
bool UPVGrowerSettings::CanEditChange::__anonf2bed3d60102(const FName& PinLabel)
```

Лямбда AST · строки 160–162

```
159 Захват лямбды — [Node]
161 Возвращает !Node->IsInputPinConnected(PinLabel)
```

<a id="sym-312120"></a>

## UPVGrowerSettings::CanEditChange::__anonf2bed3d60202

Plugins/Experimental/ProceduralVegetationEditor/Source/ProceduralVegetation/Private/Nodes/PVGrowerSettings.cpp, строка 169 · function

```
FPVGrowerSettingsTargetInfo UPVGrowerSettings::CanEditChange::__anonf2bed3d60202(const FName& PinLabel)
```

Лямбда AST · строки 169–212

```
168 Захват лямбды — [Node]
170 Объявляет — FPVGrowerSettingsTargetInfo Combined;
171 Записывает в Combined.bTrunk значение false
172 Записывает в Combined.bBranch значение false
174 Объявляет — const UPCGPin* InputPin = Node->GetInputPin(PinLabel);
175 Если (!InputPin)
176   Возвращает Combined
178 Перебор — for (const UPCGEdge* Edge : InputPin->Edges)
180   Если (!Edge || !Edge->InputPin || !Edge->InputPin->Node)
181     Переходит к следующей итерации — continue;
183   Объявляет — const UPCGSettings* S = Edge->InputPin->Node->GetSettings();
184   Если (!S)
185     Переходит к следующей итерации — continue;
187   Объявляет — const FPVGrowerSettingsTargetInfo* Targets = nullptr;
188   Если (const UPVGrowerPhyllotaxySettings* PhyllotaxyS = Cast<UPVGrowerPhyllotaxySettings>(S))
189     Записывает в Targets значение &PhyllotaxyS->ParamsWithTargets.Targets
190   Иначе
190     Если (const UPVGrowerPhototropismSettings* PhototropismS = Cast<UPVGrowerPhototropismSettings>(S))
191       Записывает в Targets значение &PhototropismS->ParamsWithTargets.Targets
192     Иначе
192       Если (const UPVGrowerAuxinSettings* AuxinS = Cast<UPVGrowerAuxinSettings>(S))
193         Записывает в Targets значение &AuxinS->ParamsWithTargets.Targets
194       Иначе
194         Если (const UPVGrowerDirectionalSettings* DirectionalS = Cast<UPVGrowerDirectionalSettings>(S))
195           Записывает в Targets значение &DirectionalS->ParamsWithTargets.Targets
196         Иначе
196           Если (const UPVGrowerBifurcationSettings* BifurcationS = Cast<UPVGrowerBifurcationSettings>(S))
197             Записывает в Targets значение &BifurcationS->ParamsWithTargets.Targets
199   Если (Targets)
201     Обновляет Combined.bTrunk операцией |= с Targets->bTrunk
202     Обновляет Combined.bBranch операцией |= с Targets->bBranch
204   Иначе
207     Записывает в Combined.bTrunk значение Combined.bBranch = true
211 Возвращает Combined
```

<a id="sym-312121"></a>

## UPVGrowerSettings::CanEditChange::__anonf2bed3d60302

Plugins/Experimental/ProceduralVegetationEditor/Source/ProceduralVegetation/Private/Nodes/PVGrowerSettings.cpp, строка 216 · function

```
bool UPVGrowerSettings::CanEditChange::__anonf2bed3d60302(const FName& PinLabel)
```

Лямбда AST · строки 216–229

```
215 Захват лямбды — [Node]
217 Объявляет — const UPCGPin* InputPin = Node->GetInputPin(PinLabel);
218 Если (!InputPin)
218   Возвращает false
219 Перебор — for (const UPCGEdge* Edge : InputPin->Edges)
221   Если (!Edge || !Edge->InputPin || !Edge->InputPin->Node)
221     Переходит к следующей итерации — continue;
222   Если (const UPVGrowerPhyllotaxySettings* PhyllotaxyS = Cast<UPVGrowerPhyllotaxySettings>( Edge->InputPin->Node->GetSettings()))
225     Если (PhyllotaxyS->ParamsWithTargets.Targets.bFoliage)
225       Возвращает true
228 Возвращает false
```

<a id="sym-312122"></a>

## UPVGrowerSettings::InputPinProperties

Plugins/Experimental/ProceduralVegetationEditor/Source/ProceduralVegetation/Private/Nodes/PVGrowerSettings.cpp, строка 327 · function

```
TArray<FPCGPinProperties> UPVGrowerSettings::InputPinProperties() const
```

AST · строки 327–382

```
329 Объявляет — TArray<FPCGPinProperties> Properties;
331 Объявляет — FPCGPinProperties& Pin = Properties.Emplace_GetRef(PCGPinConstants::DefaultInputLabel, GetInputPinTypeIdentifier());
332 Вызывает Pin.SetAllowMultipleConnections(false)
333 Вызывает Pin.SetNormalPin()
334 Записывает в Pin.bAllowMultipleData значение false
336 Объявляет — FPCGPinProperties& PhyllotaxyPin = Properties.Emplace_GetRef(PV::Pins::GrowerPhyllotaxyInputLabel, FPCGDataTypeIdentifier{ FPVDataTypeInfoGrowerPhyllotaxy::AsId()});
337 Вызывает PhyllotaxyPin.SetAllowMultipleConnections(true)
338 Вызывает PhyllotaxyPin.SetAdvancedPin()
340 Объявляет — FPCGPinProperties& GrowthPin = Properties.Emplace_GetRef(PV::Pins::GrowerGrowthInputLabel, FPCGDataTypeIdentifier{ FPVDataTypeInfoGrowerTrunkGrowth::AsId()});
341 Вызывает GrowthPin.SetAllowMultipleConnections(false)
342 Вызывает GrowthPin.SetAdvancedPin()
343 Записывает в GrowthPin.bAllowMultipleData значение false
345 Объявляет — FPCGPinProperties& PhototropismPin = Properties.Emplace_GetRef(PV::Pins::GrowerPhototropismInputLabel, FPCGDataTypeIdentifier{ FPVDataTypeInfoGrowerPhototropism::AsId()});
346 Вызывает PhototropismPin.SetAllowMultipleConnections(true)
347 Вызывает PhototropismPin.SetAdvancedPin()
349 Объявляет — FPCGPinProperties& LightSenescencePin = Properties.Emplace_GetRef(PV::Pins::GrowerLightSenescenceInputLabel, FPCGDataTypeIdentifier{ FPVDataTypeInfoGrowerLightSenescence::AsId()});
350 Вызывает LightSenescencePin.SetAllowMultipleConnections(false)
351 Вызывает LightSenescencePin.SetAdvancedPin()
352 Записывает в LightSenescencePin.bAllowMultipleData значение false
354 Объявляет — FPCGPinProperties& GravityPin = Properties.Emplace_GetRef(PV::Pins::GrowerGravityInputLabel, FPCGDataTypeIdentifier{ FPVDataTypeInfoGrowerGravity::AsId()});
355 Вызывает GravityPin.SetAllowMultipleConnections(false)
356 Вызывает GravityPin.SetAdvancedPin()
357 Записывает в GravityPin.bAllowMultipleData значение false
359 Объявляет — FPCGPinProperties& AgeSenescencePin = Properties.Emplace_GetRef(PV::Pins::GrowerAgeSenescenceInputLabel, FPCGDataTypeIdentifier{ FPVDataTypeInfoGrowerAgeSenescence::AsId()});
360 Вызывает AgeSenescencePin.SetAllowMultipleConnections(false)
361 Вызывает AgeSenescencePin.SetAdvancedPin()
362 Записывает в AgeSenescencePin.bAllowMultipleData значение false
364 Объявляет — FPCGPinProperties& BifurcationPin = Properties.Emplace_GetRef(PV::Pins::GrowerBifurcationInputLabel, FPCGDataTypeIdentifier{ FPVDataTypeInfoGrowerBifurcation::AsId()});
365 Вызывает BifurcationPin.SetAllowMultipleConnections(true)
366 Вызывает BifurcationPin.SetAdvancedPin()
368 Объявляет — FPCGPinProperties& DirectionalPin = Properties.Emplace_GetRef(PV::Pins::GrowerDirectionalInputLabel, FPCGDataTypeIdentifier{ FPVDataTypeInfoGrowerDirectional::AsId()});
369 Вызывает DirectionalPin.SetAllowMultipleConnections(true)
370 Вызывает DirectionalPin.SetAdvancedPin()
372 Объявляет — FPCGPinProperties& FoliageGrowthPin = Properties.Emplace_GetRef(PV::Pins::GrowerFoliageInputLabel, FPCGDataTypeIdentifier{ FPVDataTypeInfoGrowerFoliage::AsId()});
373 Вызывает FoliageGrowthPin.SetAllowMultipleConnections(false)
374 Вызывает FoliageGrowthPin.SetAdvancedPin()
375 Записывает в FoliageGrowthPin.bAllowMultipleData значение false
377 Объявляет — FPCGPinProperties& AuxinPin = Properties.Emplace_GetRef(PV::Pins::GrowerAuxinInputLabel, FPCGDataTypeIdentifier{ FPVDataTypeInfoGrowerAuxin::AsId()});
378 Вызывает AuxinPin.SetAllowMultipleConnections(true)
379 Вызывает AuxinPin.SetAdvancedPin()
381 Возвращает Properties
```

<a id="sym-312123"></a>

## UPVGrowerSettings::OutputPinProperties

Plugins/Experimental/ProceduralVegetationEditor/Source/ProceduralVegetation/Private/Nodes/PVGrowerSettings.cpp, строка 384 · function

```
TArray<FPCGPinProperties> UPVGrowerSettings::OutputPinProperties() const
```

AST · строки 384–394

```
386 Объявляет — TArray<FPCGPinProperties> Properties = Super::OutputPinProperties();
388 Объявляет — FPCGPinProperties& ParamsPin = Properties.Emplace_GetRef(PV::Pins::GrowerParamsOutputLabel, FPCGDataTypeIdentifier{ FPVDataTypeInfoGrowerParams::AsId() });
389 Вызывает ParamsPin.SetAdvancedPin()
390 Вызывает ParamsPin.SetAllowMultipleConnections(true)
391 Записывает в ParamsPin.bAllowMultipleData значение false
393 Возвращает Properties
```

<a id="sym-312124"></a>

## UPVGrowerSettings::GetInputPinTypeIdentifier

Plugins/Experimental/ProceduralVegetationEditor/Source/ProceduralVegetation/Private/Nodes/PVGrowerSettings.cpp, строка 396 · function

```
FPCGDataTypeIdentifier UPVGrowerSettings::GetInputPinTypeIdentifier() const
```

AST · строки 396–399

```
398 Возвращает FPCGDataTypeIdentifier{ FPVDataTypeInfoGrowth::AsId() }
```

<a id="sym-312125"></a>

## UPVGrowerSettings::GetOutputPinTypeIdentifier

Plugins/Experimental/ProceduralVegetationEditor/Source/ProceduralVegetation/Private/Nodes/PVGrowerSettings.cpp, строка 402 · function

```
FPCGDataTypeIdentifier UPVGrowerSettings::GetOutputPinTypeIdentifier() const
```

AST · строки 402–405

```
404 Возвращает FPCGDataTypeIdentifier{ FPVDataTypeInfoGrowth::AsId() }
```

<a id="sym-312126"></a>

## UPVGrowerSettings::CreateElement

Plugins/Experimental/ProceduralVegetationEditor/Source/ProceduralVegetation/Private/Nodes/PVGrowerSettings.cpp, строка 407 · function

```
FPCGElementPtr UPVGrowerSettings::CreateElement() const
```

AST · строки 407–410

```
409 Возвращает MakeShared<FPVGrowerElement>()
```

<a id="sym-312127"></a>

## FPVGrowerElement::ExecuteInternal

Plugins/Experimental/ProceduralVegetationEditor/Source/ProceduralVegetation/Private/Nodes/PVGrowerSettings.cpp, строка 412 · function

```
bool FPVGrowerElement::ExecuteInternal(FPCGContext * InContext) const
```

AST · строки 412–618

```
414 Вызывает TRACE_CPUPROFILER_EVENT_SCOPE(FPVGrowerElement::Execute)
416 Вызывает check(InContext)
418 Если (const UPVGrowerSettings* Settings = InContext->GetInputSettings<UPVGrowerSettings>())
420   Объявляет — FPVGrowerParams GrowerParams = Settings->GrowerParams;
422   Перебор — for (const FPCGTaggedData& TaggedData : InContext->InputData.GetInputsByPin(PV::Pins::GrowerPhyllotaxyInputLabel))
424     Если (const UPVGrowerPhyllotaxyData* PhyllotaxyData = Cast<UPVGrowerPhyllotaxyData>(TaggedData.Data))
426       Если (PhyllotaxyData->ParamsWithTargets.Targets.bTrunk)
428         Записывает в GrowerParams.Phyllotaxy значение PhyllotaxyData->ParamsWithTargets.Params
431       Если (PhyllotaxyData->ParamsWithTargets.Targets.bBranch)
433         Записывает в GrowerParams.bBranchPhyllotaxySameAsTrunk значение false
434         Записывает в GrowerParams.BranchPhyllotaxy значение PhyllotaxyData->ParamsWithTargets.Params
437       Если (PhyllotaxyData->ParamsWithTargets.Targets.bFoliage)
439         Записывает в GrowerParams.bLeafPhyllotaxySameAsBranch значение false
440         Записывает в GrowerParams.LeafPhyllotaxy значение PhyllotaxyData->ParamsWithTargets.Params
445   Перебор — for (const FPCGTaggedData& TaggedData : InContext->InputData.GetInputsByPin(PV::Pins::GrowerAuxinInputLabel))
447     Если (const UPVGrowerAuxinData* Data = Cast<UPVGrowerAuxinData>(TaggedData.Data))
449       Если (Data->ParamsWithTargets.Targets.bTrunk)
451         Записывает в GrowerParams.Auxin значение Data->ParamsWithTargets.Params
454       Если (Data->ParamsWithTargets.Targets.bBranch)
456         Записывает в GrowerParams.bBranchAuxinConditionSameAsTrunk значение false
457         Записывает в GrowerParams.BranchAuxin значение Data->ParamsWithTargets.Params
462   Перебор — for (const FPCGTaggedData& TaggedData : InContext->InputData.GetInputsByPin(PV::Pins::GrowerGrowthInputLabel))
464     Если (const UPVGrowerTrunkGrowthData* Data = Cast<UPVGrowerTrunkGrowthData>(TaggedData.Data))
466       Записывает в GrowerParams.TrunkGrowth значение Data->Params
470   Перебор — for (const FPCGTaggedData& TaggedData : InContext->InputData.GetInputsByPin(PV::Pins::GrowerLightSenescenceInputLabel))
472     Если (const UPVGrowerLightSenescenceData* Data = Cast<UPVGrowerLightSenescenceData>(TaggedData.Data))
474       Записывает в GrowerParams.LightSenescence значение Data->Params
478   Перебор — for (const FPCGTaggedData& TaggedData : InContext->InputData.GetInputsByPin(PV::Pins::GrowerAgeSenescenceInputLabel))
480     Если (const UPVGrowerAgeSenescenceData* Data = Cast<UPVGrowerAgeSenescenceData>(TaggedData.Data))
482       Записывает в GrowerParams.AgeSenescence значение Data->Params
486   Перебор — for (const FPCGTaggedData& TaggedData : InContext->InputData.GetInputsByPin(PV::Pins::GrowerDirectionalInputLabel))
488     Если (const UPVGrowerDirectionalData* Data = Cast<UPVGrowerDirectionalData>(TaggedData.Data))
490       Если (Data->ParamsWithTargets.Targets.bTrunk)
492         Записывает в GrowerParams.Directional значение Data->ParamsWithTargets.Params
495       Если (Data->ParamsWithTargets.Targets.bBranch)
497         Записывает в GrowerParams.bBranchDirectionalSameAsTrunk значение false
498         Записывает в GrowerParams.BranchDirectional значение Data->ParamsWithTargets.Params
503   Перебор — for (const FPCGTaggedData& TaggedData : InContext->InputData.GetInputsByPin(PV::Pins::GrowerGravityInputLabel))
505     Если (const UPVGrowerGravityData* Data = Cast<UPVGrowerGravityData>(TaggedData.Data))
507       Записывает в GrowerParams.GravityParams значение Data->Params
511   Перебор — for (const FPCGTaggedData& TaggedData : InContext->InputData.GetInputsByPin(PV::Pins::GrowerBifurcationInputLabel))
513     Если (const UPVGrowerBifurcationData* Data = Cast<UPVGrowerBifurcationData>(TaggedData.Data))
515       Если (Data->ParamsWithTargets.Targets.bTrunk)
517         Записывает в GrowerParams.Bifurcation значение Data->ParamsWithTargets.Params
520       Если (Data->ParamsWithTargets.Targets.bBranch)
522         Записывает в GrowerParams.BranchBifurcation значение Data->ParamsWithTargets.Params
527   Перебор — for (const FPCGTaggedData& TaggedData : InContext->InputData.GetInputsByPin(PV::Pins::GrowerPhototropismInputLabel))
529     Если (const UPVGrowerPhototropismData* Data = Cast<UPVGrowerPhototropismData>(TaggedData.Data))
531       Если (Data->ParamsWithTargets.Targets.bTrunk)
533         Записывает в GrowerParams.Phototropism значение Data->ParamsWithTargets.Params
536       Если (Data->ParamsWithTargets.Targets.bBranch)
538         Записывает в GrowerParams.bBranchPhototropismSameAsTrunk значение false
539         Записывает в GrowerParams.BranchPhototropism значение Data->ParamsWithTargets.Params
544   Перебор — for (const FPCGTaggedData& TaggedData : InContext->InputData.GetInputsByPin(PV::Pins::GrowerFoliageInputLabel))
546     Если (const UPVGrowerFoliageData* Data = Cast<UPVGrowerFoliageData>(TaggedData.Data))
548       Записывает в GrowerParams.Foliage значение Data->Params
553   Объявляет — FManagedArrayCollection OutCollection;
554   Объявляет — bool bHasCollection = false;
556   Объявляет — const TArray<FPCGTaggedData>& Inputs = InContext->InputData.GetInputsByPin(PCGPinConstants::DefaultInputLabel);
558   Если (Inputs.IsValidIndex(0))
560     Если (const UPVGrowthData* InputData = Cast<UPVGrowthData>(Inputs[0].Data))
562       Объявляет — const FManagedArrayCollection& SkeletonCollection = InputData->GetCollection();
564       Если (!PV::Utilities::IsValidGrowthData(SkeletonCollection))
566         Вызывает PCGLog::LogWarningOnGraph(LOCTEXT("InvalidSkeletonInput", "Invalid Input"), InContext)
567         Возвращает true
570       Вызывает FPVGrower::Grow(SkeletonCollection, GrowerParams, OutCollection, Settings->bUseSplitPoints)
571       Записывает в bHasCollection значение true
573     Иначе
575       Вызывает UE_LOGF(LogProceduralVegetation, Log, "Invalid Input Data for FPVGrowerElement")
578   Иначе
580     Объявляет — FPVSeedPoint SeedPoint;
581     Вызывает FPVGrower::Grow(SeedPoint, GrowerParams, OutCollection, Settings->bUseSplitPoints)
582     Записывает в bHasCollection значение true
586   Объявляет — UPVGrowthData* OutGrowthData = nullptr;
588   Если (bHasCollection)
590     Записывает в OutGrowthData значение FPCGContext::NewObject_AnyThread<UPVGrowthData>(InContext)
591     Вызывает OutGrowthData->Initialize(MoveTemp(OutCollection))
593     Объявляет — FPCGTaggedData& GrowthOutput = InContext->OutputData.TaggedData.Emplace_GetRef();
594     Записывает в GrowthOutput.Data значение OutGrowthData
595     Записывает в GrowthOutput.Pin значение PCGPinConstants::DefaultOutputLabel
599   Объявляет — UPVGrowerParamsData* OutParamsData = FPCGContext::NewObject_AnyThread<UPVGrowerParamsData>(InContext);
600   Записывает в OutParamsData->Params значение GrowerParams
602   Если (OutGrowthData)
604     Записывает в OutParamsData->GetSharedCollection() значение OutGrowthData->GetSharedCollection()
607   Объявляет — FPCGTaggedData& GrowthParamsOutput = InContext->OutputData.TaggedData.Emplace_GetRef();
608   Записывает в GrowthParamsOutput.Data значение OutParamsData
609   Записывает в GrowthParamsOutput.Pin значение PV::Pins::GrowerParamsOutputLabel
611 Иначе
613   Вызывает PCGLog::InputOutput::LogInvalidInputDataError(InContext)
614   Возвращает true
617 Возвращает true
```

<a id="sym-312128"></a>

## UPVGrowerSettings::GetDefaultNodeName

Plugins/Experimental/ProceduralVegetationEditor/Source/ProceduralVegetation/Private/Nodes/PVGrowerSettings.h, строка 20 · function

```
FName UPVGrowerSettings::GetDefaultNodeName() const
```

AST · строки 20–20

```
20 Возвращает FName(TEXT("ProceduralVegetationGrower"))
```

<a id="sym-312129"></a>

## UPVGrowerSettings::GetDefaultNodeTitle

Plugins/Experimental/ProceduralVegetationEditor/Source/ProceduralVegetation/Private/Nodes/PVGrowerSettings.h, строка 21 · prototype

```
FText UPVGrowerSettings::GetDefaultNodeTitle() const
```

[Разбор связанной реализации](symbols-0313.md#sym-312114)

<a id="sym-312130"></a>

## UPVGrowerSettings::GetNodeTooltipText

Plugins/Experimental/ProceduralVegetationEditor/Source/ProceduralVegetation/Private/Nodes/PVGrowerSettings.h, строка 22 · prototype

```
FText UPVGrowerSettings::GetNodeTooltipText() const
```

[Разбор связанной реализации](symbols-0313.md#sym-312115)

<a id="sym-312131"></a>

## UPVGrowerSettings::GetType

Plugins/Experimental/ProceduralVegetationEditor/Source/ProceduralVegetation/Private/Nodes/PVGrowerSettings.h, строка 23 · function

```
EPCGSettingsType UPVGrowerSettings::GetType() const
```

AST · строки 23–23

```
23 Возвращает EPCGSettingsType::Spatial
```

<a id="sym-312132"></a>

## UPVGrowerSettings::GetNodeTitleColor

Plugins/Experimental/ProceduralVegetationEditor/Source/ProceduralVegetation/Private/Nodes/PVGrowerSettings.h, строка 24 · prototype

```
FLinearColor UPVGrowerSettings::GetNodeTitleColor() const
```

[Разбор связанной реализации](symbols-0313.md#sym-312112)

<a id="sym-312133"></a>

## UPVGrowerSettings::GetCategoryOverride

Plugins/Experimental/ProceduralVegetationEditor/Source/ProceduralVegetation/Private/Nodes/PVGrowerSettings.h, строка 25 · prototype

```
FText UPVGrowerSettings::GetCategoryOverride() const
```

[Разбор связанной реализации](symbols-0313.md#sym-312113)

<a id="sym-312134"></a>

## UPVGrowerSettings::GetDefaultRenderType

Plugins/Experimental/ProceduralVegetationEditor/Source/ProceduralVegetation/Private/Nodes/PVGrowerSettings.h, строка 27 · function

```
TArray<EPVRenderType> UPVGrowerSettings::GetDefaultRenderType() const
```

AST · строки 27–27

```
27 Возвращает TArray{ EPVRenderType::PointData }
```

<a id="sym-312135"></a>

## UPVGrowerSettings::GetSupportedRenderTypes

Plugins/Experimental/ProceduralVegetationEditor/Source/ProceduralVegetation/Private/Nodes/PVGrowerSettings.h, строка 28 · function

```
TArray<EPVRenderType> UPVGrowerSettings::GetSupportedRenderTypes() const
```

AST · строки 28–28

```
28 Возвращает TArray{ EPVRenderType::PointData, EPVRenderType::Leaf }
```

<a id="sym-312136"></a>

## UPVGrowerSettings::GetViewportObjects

Plugins/Experimental/ProceduralVegetationEditor/Source/ProceduralVegetation/Private/Nodes/PVGrowerSettings.h, строка 29 · prototype

```
TMap<UObject *,FTransform> UPVGrowerSettings::GetViewportObjects() const
```

[Разбор связанной реализации](symbols-0313.md#sym-312116)

<a id="sym-312137"></a>

## UPVGrowerSettings::CanCullTaskIfUnwired

Plugins/Experimental/ProceduralVegetationEditor/Source/ProceduralVegetation/Private/Nodes/PVGrowerSettings.h, строка 32 · function

```
bool UPVGrowerSettings::CanCullTaskIfUnwired() const
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 32–32

```
32 Возвращает false
```

<a id="sym-312138"></a>

## UPVGrowerSettings::PostInitProperties

Plugins/Experimental/ProceduralVegetationEditor/Source/ProceduralVegetation/Private/Nodes/PVGrowerSettings.h, строка 33 · prototype

```
void UPVGrowerSettings::PostInitProperties()
```

[Разбор связанной реализации](symbols-0313.md#sym-312110)

<a id="sym-312139"></a>

## UPVGrowerSettings::PostLoad

Plugins/Experimental/ProceduralVegetationEditor/Source/ProceduralVegetation/Private/Nodes/PVGrowerSettings.h, строка 34 · prototype

```
void UPVGrowerSettings::PostLoad()
```

[Разбор связанной реализации](symbols-0313.md#sym-312111)

<a id="sym-312140"></a>

## UPVGrowerSettings::InputPinProperties

Plugins/Experimental/ProceduralVegetationEditor/Source/ProceduralVegetation/Private/Nodes/PVGrowerSettings.h, строка 37 · prototype

```
TArray<FPCGPinProperties> UPVGrowerSettings::InputPinProperties() const
```

[Разбор связанной реализации](symbols-0313.md#sym-312122)

<a id="sym-312141"></a>

## UPVGrowerSettings::OutputPinProperties

Plugins/Experimental/ProceduralVegetationEditor/Source/ProceduralVegetation/Private/Nodes/PVGrowerSettings.h, строка 38 · prototype

```
TArray<FPCGPinProperties> UPVGrowerSettings::OutputPinProperties() const
```

[Разбор связанной реализации](symbols-0313.md#sym-312123)

<a id="sym-312142"></a>

## UPVGrowerSettings::GetInputPinTypeIdentifier

Plugins/Experimental/ProceduralVegetationEditor/Source/ProceduralVegetation/Private/Nodes/PVGrowerSettings.h, строка 39 · prototype

```
FPCGDataTypeIdentifier UPVGrowerSettings::GetInputPinTypeIdentifier() const
```

[Разбор связанной реализации](symbols-0313.md#sym-312124)

<a id="sym-312143"></a>

## UPVGrowerSettings::GetOutputPinTypeIdentifier

Plugins/Experimental/ProceduralVegetationEditor/Source/ProceduralVegetation/Private/Nodes/PVGrowerSettings.h, строка 40 · prototype

```
FPCGDataTypeIdentifier UPVGrowerSettings::GetOutputPinTypeIdentifier() const
```

[Разбор связанной реализации](symbols-0313.md#sym-312125)

<a id="sym-312144"></a>

## UPVGrowerSettings::CreateElement

Plugins/Experimental/ProceduralVegetationEditor/Source/ProceduralVegetation/Private/Nodes/PVGrowerSettings.h, строка 41 · prototype

```
FPCGElementPtr UPVGrowerSettings::CreateElement() const
```

[Разбор связанной реализации](symbols-0313.md#sym-312126)

<a id="sym-312145"></a>

## UPVGrowerSettings::PostEditChangeProperty

Plugins/Experimental/ProceduralVegetationEditor/Source/ProceduralVegetation/Private/Nodes/PVGrowerSettings.h, строка 44 · prototype

```
void UPVGrowerSettings::PostEditChangeProperty(FPropertyChangedEvent & PropertyChangedEvent)
```

[Разбор связанной реализации](symbols-0313.md#sym-312117)

<a id="sym-312146"></a>

## UPVGrowerSettings::CanEditChange

Plugins/Experimental/ProceduralVegetationEditor/Source/ProceduralVegetation/Private/Nodes/PVGrowerSettings.h, строка 45 · prototype

```
bool UPVGrowerSettings::CanEditChange(const FProperty * InProperty) const
```

[Разбор связанной реализации](symbols-0313.md#sym-312118)

<a id="sym-312147"></a>

## FPVGrowerElement::ExecuteInternal

Plugins/Experimental/ProceduralVegetationEditor/Source/ProceduralVegetation/Private/Nodes/PVGrowerSettings.h, строка 63 · prototype

```
bool FPVGrowerElement::ExecuteInternal(FPCGContext * InContext) const
```

[Разбор связанной реализации](symbols-0313.md#sym-312127)

<a id="sym-312148"></a>

## FPVGrowerElement::CanExecuteOnlyOnMainThread

Plugins/Experimental/ProceduralVegetationEditor/Source/ProceduralVegetation/Private/Nodes/PVGrowerSettings.h, строка 65 · function

```
bool FPVGrowerElement::CanExecuteOnlyOnMainThread(FPCGContext * Context) const
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 65–65

```
65 Возвращает true
```

<a id="sym-312149"></a>

## UPVGrowthDataLoaderSettings::GetNodeTitleColor

Plugins/Experimental/ProceduralVegetationEditor/Source/ProceduralVegetation/Private/Nodes/PVGrowthDataLoader.cpp, строка 14 · function

```
FLinearColor UPVGrowthDataLoaderSettings::GetNodeTitleColor() const
```

AST · строки 14–17

```
16 Возвращает PV::NodeColors::InputOutput
```

<a id="sym-312150"></a>

## UPVGrowthDataLoaderSettings::GetCategoryOverride

Plugins/Experimental/ProceduralVegetationEditor/Source/ProceduralVegetation/Private/Nodes/PVGrowthDataLoader.cpp, строка 19 · function

```
FText UPVGrowthDataLoaderSettings::GetCategoryOverride() const
```

AST · строки 19–22

```
21 Возвращает PV::Categories::InputOutput
```

<a id="sym-312151"></a>

## UPVGrowthDataLoaderSettings::GetDefaultNodeTitle

Plugins/Experimental/ProceduralVegetationEditor/Source/ProceduralVegetation/Private/Nodes/PVGrowthDataLoader.cpp, строка 25 · function

```
FText UPVGrowthDataLoaderSettings::GetDefaultNodeTitle() const
```

Возвращает результат LOCTEXT с аргументами "NodeTitle", "Growth Data Loader". Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 25–28

```
27 Возвращает LOCTEXT("NodeTitle", "Growth Data Loader")
```

<a id="sym-312152"></a>

## UPVGrowthDataLoaderSettings::GetNodeTooltipText

Plugins/Experimental/ProceduralVegetationEditor/Source/ProceduralVegetation/Private/Nodes/PVGrowthDataLoader.cpp, строка 30 · function

```
FText UPVGrowthDataLoaderSettings::GetNodeTooltipText() const
```

Возвращает результат LOCTEXT с аргументами "NodeTooltip", "Load a saved Growth Data asset and emit each named variation as a separate output pin." "\n\n" "Loads a Procedural Vegetation Growth Data asset, which holds one or more named plant variations — each a complete grown skeleton with attributes. One output pin is created per valid variation in the asset." . Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 30–37

```
32 Возвращает LOCTEXT("NodeTooltip", "Load a saved Growth Data asset and emit each named variation as a separate output pin." "\n\n" "Loads a Procedural Vegetation Growth Data asset, which holds one or more named plant variations — each a complete grown skeleton with attributes. One output pin is created per valid variation in the asset." )
```

<a id="sym-312153"></a>

## UPVGrowthDataLoaderSettings::PostEditChangeProperty

Plugins/Experimental/ProceduralVegetationEditor/Source/ProceduralVegetation/Private/Nodes/PVGrowthDataLoader.cpp, строка 39 · function

```
void UPVGrowthDataLoaderSettings::PostEditChangeProperty(FPropertyChangedEvent & PropertyChangedEvent)
```

AST · строки 39–48

```
41 Вызывает Super::PostEditChangeProperty(PropertyChangedEvent)
43 Если (PropertyChangedEvent.Property && PropertyChangedEvent.Property->GetFName() == GET_MEMBER_NAME_CHECKED(UPVGrowthDataLoaderSettings, GrowthAsset))
46   Вызывает FillGrowthVariationsInfo()
```

<a id="sym-312154"></a>

## UPVGrowthDataLoaderSettings::PostLoad

Plugins/Experimental/ProceduralVegetationEditor/Source/ProceduralVegetation/Private/Nodes/PVGrowthDataLoader.cpp, строка 51 · function

```
void UPVGrowthDataLoaderSettings::PostLoad()
```

AST · строки 51–59

```
53 Вызывает Super::PostLoad()
55 Если (GrowthVariations.IsEmpty())
57   Вызывает FillGrowthVariationsInfo()
```

<a id="sym-312155"></a>

## UPVGrowthDataLoaderSettings::InputPinProperties

Plugins/Experimental/ProceduralVegetationEditor/Source/ProceduralVegetation/Private/Nodes/PVGrowthDataLoader.cpp, строка 61 · function

```
TArray<FPCGPinProperties> UPVGrowthDataLoaderSettings::InputPinProperties() const
```

AST · строки 61–64

```
63 Возвращает TArray<FPCGPinProperties>()
```

<a id="sym-312156"></a>

## UPVGrowthDataLoaderSettings::OutputPinProperties

Plugins/Experimental/ProceduralVegetationEditor/Source/ProceduralVegetation/Private/Nodes/PVGrowthDataLoader.cpp, строка 66 · function

```
TArray<FPCGPinProperties> UPVGrowthDataLoaderSettings::OutputPinProperties() const
```

AST · строки 66–83

```
68 Объявляет — TArray<FPCGPinProperties> Properties;
70 Если (GrowthAsset)
72   Перебор — for (const auto& [VariantName, VariantData] : GrowthAsset->Variants)
74     Если (PV::Utilities::IsValidGrowthData(VariantData))
76       Объявляет — FPCGPinProperties& Pin = Properties.Emplace_GetRef(*VariantName, GetOutputPinTypeIdentifier());
77       Записывает в Pin.bAllowMultipleData значение false
82 Возвращает Properties
```

<a id="sym-312157"></a>

## UPVGrowthDataLoaderSettings::GetOutputPinTypeIdentifier

Plugins/Experimental/ProceduralVegetationEditor/Source/ProceduralVegetation/Private/Nodes/PVGrowthDataLoader.cpp, строка 85 · function

```
FPCGDataTypeIdentifier UPVGrowthDataLoaderSettings::GetOutputPinTypeIdentifier() const
```

AST · строки 85–88

```
87 Возвращает FPCGDataTypeIdentifier{ FPVDataTypeInfoGrowth::AsId() }
```

<a id="sym-312158"></a>

## UPVGrowthDataLoaderSettings::CreateElement

Plugins/Experimental/ProceduralVegetationEditor/Source/ProceduralVegetation/Private/Nodes/PVGrowthDataLoader.cpp, строка 90 · function

```
FPCGElementPtr UPVGrowthDataLoaderSettings::CreateElement() const
```

AST · строки 90–93

```
92 Возвращает MakeShared<FPVGrowthDataLoaderElement>()
```

<a id="sym-312159"></a>

## UPVGrowthDataLoaderSettings::FillGrowthVariationsInfo

Plugins/Experimental/ProceduralVegetationEditor/Source/ProceduralVegetation/Private/Nodes/PVGrowthDataLoader.cpp, строка 95 · function

```
void UPVGrowthDataLoaderSettings::FillGrowthVariationsInfo()
```

AST · строки 95–111

```
97 Вызывает GrowthVariations.Empty()
99 Если (!GrowthAsset)
101   Вызывает UE_LOGF(LogProceduralVegetation, Log, "Growth asset is null, no preset info can be filled.")
102   Завершает вызов без значения
105 Если (GrowthAsset->GrowthVariations.IsEmpty())
110 Записывает в GrowthVariations значение GrowthAsset->GrowthVariations
```

<a id="sym-312160"></a>

## FPVGrowthDataLoaderElement::ExecuteInternal

Plugins/Experimental/ProceduralVegetationEditor/Source/ProceduralVegetation/Private/Nodes/PVGrowthDataLoader.cpp, строка 113 · function

```
bool FPVGrowthDataLoaderElement::ExecuteInternal(FPCGContext * InContext) const
```

AST · строки 113–154

```
115 Вызывает TRACE_CPUPROFILER_EVENT_SCOPE(FPVGrowthDataLoaderElement::ExecuteInternal)
117 Вызывает check(InContext)
119 Объявляет — const UPVGrowthDataLoaderSettings* Settings = InContext->GetInputSettings<UPVGrowthDataLoaderSettings>();
120 Вызывает check(Settings)
122 Если (!Settings->GrowthAsset)
124   Вызывает PCGLog::LogWarningOnGraph(NSLOCTEXT("PVGrowthDataLoaderSettings", "MissingDataAsset", "Growth asset is not set"), InContext)
125   Возвращает true
128 Объявляет — bool bValidDataExist = false;
129 Перебор — for (const auto& [VariantName, VariantData] : Settings->GrowthAsset->Variants)
131   Если (PV::Utilities::IsValidGrowthData(VariantData))
133     Объявляет — UPVGrowthData* OutVariantData = FPCGContext::NewObject_AnyThread<UPVGrowthData>(InContext);
134     Вызывает OutVariantData->Initialize(CopyTemp(VariantData))
136     Объявляет — FPCGTaggedData& CollectionOutput = InContext->OutputData.TaggedData.Emplace_GetRef();
137     Записывает в CollectionOutput.Data значение OutVariantData
138     Записывает в CollectionOutput.Pin значение *VariantName
139     Записывает в bValidDataExist значение true
141   Иначе
143     Вызывает PCGLog::LogWarningOnGraph(FText::FromString(FString::Format(TEXT("Skipping variation {0} due to invalid data."), {*VariantName})), InContext)
147 Если (!bValidDataExist)
149   Вызывает PCGLog::LogErrorOnGraph(FText::FromString(FString::Format(TEXT("No valid variation found in data asset {0}"), { Settings->GrowthAsset.GetFName().ToString()})), InContext)
150   Возвращает true
153 Возвращает true
```

<a id="sym-312161"></a>

## UPVGrowthDataLoaderSettings::PostLoad

Plugins/Experimental/ProceduralVegetationEditor/Source/ProceduralVegetation/Private/Nodes/PVGrowthDataLoader.h, строка 16 · prototype

```
void UPVGrowthDataLoaderSettings::PostLoad()
```

[Разбор связанной реализации](symbols-0313.md#sym-312154)

<a id="sym-312162"></a>

## UPVGrowthDataLoaderSettings::GetDefaultNodeName

Plugins/Experimental/ProceduralVegetationEditor/Source/ProceduralVegetation/Private/Nodes/PVGrowthDataLoader.h, строка 19 · function

```
FName UPVGrowthDataLoaderSettings::GetDefaultNodeName() const
```

AST · строки 19–19

```
19 Возвращает FName(TEXT("GrowthDataLoader"))
```

<a id="sym-312163"></a>

## UPVGrowthDataLoaderSettings::GetDefaultNodeTitle

Plugins/Experimental/ProceduralVegetationEditor/Source/ProceduralVegetation/Private/Nodes/PVGrowthDataLoader.h, строка 20 · prototype

```
FText UPVGrowthDataLoaderSettings::GetDefaultNodeTitle() const
```

[Разбор связанной реализации](symbols-0313.md#sym-312151)

<a id="sym-312164"></a>

## UPVGrowthDataLoaderSettings::GetNodeTooltipText

Plugins/Experimental/ProceduralVegetationEditor/Source/ProceduralVegetation/Private/Nodes/PVGrowthDataLoader.h, строка 21 · prototype

```
FText UPVGrowthDataLoaderSettings::GetNodeTooltipText() const
```

[Разбор связанной реализации](symbols-0313.md#sym-312152)

<a id="sym-312165"></a>

## UPVGrowthDataLoaderSettings::GetType

Plugins/Experimental/ProceduralVegetationEditor/Source/ProceduralVegetation/Private/Nodes/PVGrowthDataLoader.h, строка 22 · function

```
EPCGSettingsType UPVGrowthDataLoaderSettings::GetType() const
```

AST · строки 22–22

```
22 Возвращает EPCGSettingsType::InputOutput
```

<a id="sym-312166"></a>

## UPVGrowthDataLoaderSettings::GetNodeTitleColor

Plugins/Experimental/ProceduralVegetationEditor/Source/ProceduralVegetation/Private/Nodes/PVGrowthDataLoader.h, строка 23 · prototype

```
FLinearColor UPVGrowthDataLoaderSettings::GetNodeTitleColor() const
```

[Разбор связанной реализации](symbols-0313.md#sym-312149)

<a id="sym-312167"></a>

## UPVGrowthDataLoaderSettings::GetCategoryOverride

Plugins/Experimental/ProceduralVegetationEditor/Source/ProceduralVegetation/Private/Nodes/PVGrowthDataLoader.h, строка 24 · prototype

```
FText UPVGrowthDataLoaderSettings::GetCategoryOverride() const
```

[Разбор связанной реализации](symbols-0313.md#sym-312150)

<a id="sym-312168"></a>

## UPVGrowthDataLoaderSettings::GetDefaultRenderType

Plugins/Experimental/ProceduralVegetationEditor/Source/ProceduralVegetation/Private/Nodes/PVGrowthDataLoader.h, строка 25 · function

```
TArray<EPVRenderType> UPVGrowthDataLoaderSettings::GetDefaultRenderType() const
```

AST · строки 25–25

```
25 Возвращает TArray{ EPVRenderType::PointData }
```

<a id="sym-312169"></a>

## UPVGrowthDataLoaderSettings::PostEditChangeProperty

Plugins/Experimental/ProceduralVegetationEditor/Source/ProceduralVegetation/Private/Nodes/PVGrowthDataLoader.h, строка 27 · prototype

```
void UPVGrowthDataLoaderSettings::PostEditChangeProperty(FPropertyChangedEvent & PropertyChangedEvent)
```

[Разбор связанной реализации](symbols-0313.md#sym-312153)

<a id="sym-312170"></a>

## UPVGrowthDataLoaderSettings::InputPinProperties

Plugins/Experimental/ProceduralVegetationEditor/Source/ProceduralVegetation/Private/Nodes/PVGrowthDataLoader.h, строка 31 · prototype

```
TArray<FPCGPinProperties> UPVGrowthDataLoaderSettings::InputPinProperties() const
```

[Разбор связанной реализации](symbols-0313.md#sym-312155)

<a id="sym-312171"></a>

## UPVGrowthDataLoaderSettings::OutputPinProperties

Plugins/Experimental/ProceduralVegetationEditor/Source/ProceduralVegetation/Private/Nodes/PVGrowthDataLoader.h, строка 32 · prototype

```
TArray<FPCGPinProperties> UPVGrowthDataLoaderSettings::OutputPinProperties() const
```

[Разбор связанной реализации](symbols-0313.md#sym-312156)

<a id="sym-312172"></a>

## UPVGrowthDataLoaderSettings::GetOutputPinTypeIdentifier

Plugins/Experimental/ProceduralVegetationEditor/Source/ProceduralVegetation/Private/Nodes/PVGrowthDataLoader.h, строка 33 · prototype

```
FPCGDataTypeIdentifier UPVGrowthDataLoaderSettings::GetOutputPinTypeIdentifier() const
```

[Разбор связанной реализации](symbols-0313.md#sym-312157)

<a id="sym-312173"></a>

## UPVGrowthDataLoaderSettings::CreateElement

Plugins/Experimental/ProceduralVegetationEditor/Source/ProceduralVegetation/Private/Nodes/PVGrowthDataLoader.h, строка 34 · prototype

```
FPCGElementPtr UPVGrowthDataLoaderSettings::CreateElement() const
```

[Разбор связанной реализации](symbols-0313.md#sym-312158)

<a id="sym-312174"></a>

## UPVGrowthDataLoaderSettings::FillGrowthVariationsInfo

Plugins/Experimental/ProceduralVegetationEditor/Source/ProceduralVegetation/Private/Nodes/PVGrowthDataLoader.h, строка 44 · prototype

```
void UPVGrowthDataLoaderSettings::FillGrowthVariationsInfo()
```

[Разбор связанной реализации](symbols-0313.md#sym-312159)

<a id="sym-312175"></a>

## FPVGrowthDataLoaderElement::ExecuteInternal

Plugins/Experimental/ProceduralVegetationEditor/Source/ProceduralVegetation/Private/Nodes/PVGrowthDataLoader.h, строка 50 · prototype

```
bool FPVGrowthDataLoaderElement::ExecuteInternal(FPCGContext * InContext) const
```

[Разбор связанной реализации](symbols-0313.md#sym-312160)

<a id="sym-312176"></a>

## UPVImporterSettings::UPVImporterSettings

Plugins/Experimental/ProceduralVegetationEditor/Source/ProceduralVegetation/Private/Nodes/PVImporterSettings.cpp, строка 9 · function

```
UPVImporterSettings::UPVImporterSettings()
```

AST · строки 9–17

```
11 Ветка препроцессора — #if WITH_EDITOR
12   Если (HasAnyFlags(RF_ClassDefaultObject))
14     Записывает в bExposeToLibrary значение false
```

<a id="sym-312177"></a>

## UPVImporterSettings::GetCategoryOverride

Plugins/Experimental/ProceduralVegetationEditor/Source/ProceduralVegetation/Private/Nodes/PVImporterSettings.cpp, строка 20 · function

```
FText UPVImporterSettings::GetCategoryOverride() const
```

AST · строки 20–23

```
22 Возвращает PV::Categories::Development
```

<a id="sym-312178"></a>

## UPVImporterSettings::GetDefaultNodeTitle

Plugins/Experimental/ProceduralVegetationEditor/Source/ProceduralVegetation/Private/Nodes/PVImporterSettings.cpp, строка 25 · function

```
FText UPVImporterSettings::GetDefaultNodeTitle() const
```

Возвращает результат LOCTEXT с аргументами "NodeTitle", "[DEPRECATED] Procedural Vegetation Importer". Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 25–28

```
27 Возвращает LOCTEXT("NodeTitle", "[DEPRECATED] Procedural Vegetation Importer")
```

<a id="sym-312179"></a>

## UPVImporterSettings::GetNodeTooltipText

Plugins/Experimental/ProceduralVegetationEditor/Source/ProceduralVegetation/Private/Nodes/PVImporterSettings.cpp, строка 30 · function

```
FText UPVImporterSettings::GetNodeTooltipText() const
```

Возвращает результат LOCTEXT с аргументами "NodeTooltip", "DEPRECATED: This node no longer produces output. Use the Grower or Extract from Mesh/Image nodes to create new growth data.". Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 30–33

```
32 Возвращает LOCTEXT("NodeTooltip", "DEPRECATED: This node no longer produces output. Use the Grower or Extract from Mesh/Image nodes to create new growth data.")
```

<a id="sym-312180"></a>

## UPVImporterSettings::InputPinProperties

Plugins/Experimental/ProceduralVegetationEditor/Source/ProceduralVegetation/Private/Nodes/PVImporterSettings.cpp, строка 36 · function

```
TArray<FPCGPinProperties> UPVImporterSettings::InputPinProperties() const
```

AST · строки 36–39

```
38 Возвращает TArray<FPCGPinProperties>()
```

<a id="sym-312181"></a>

## UPVImporterSettings::OutputPinProperties

Plugins/Experimental/ProceduralVegetationEditor/Source/ProceduralVegetation/Private/Nodes/PVImporterSettings.cpp, строка 41 · function

```
TArray<FPCGPinProperties> UPVImporterSettings::OutputPinProperties() const
```

AST · строки 41–44

```
43 Возвращает TArray<FPCGPinProperties>()
```

<a id="sym-312182"></a>

## UPVImporterSettings::CreateElement

Plugins/Experimental/ProceduralVegetationEditor/Source/ProceduralVegetation/Private/Nodes/PVImporterSettings.cpp, строка 46 · function

```
FPCGElementPtr UPVImporterSettings::CreateElement() const
```

AST · строки 46–49

```
48 Возвращает MakeShared<FPVImporterElement>()
```

<a id="sym-312183"></a>

## FPVImporterElement::ExecuteInternal

Plugins/Experimental/ProceduralVegetationEditor/Source/ProceduralVegetation/Private/Nodes/PVImporterSettings.cpp, строка 51 · function

```
bool FPVImporterElement::ExecuteInternal(FPCGContext * InContext) const
```

AST · строки 51–56

```
53 Вызывает PCGLog::LogErrorOnGraph(FText::FromString(TEXT("This node doesn't produce any output. Use the Grower or Extract from Mesh/Image nodes to create new growth data.")))
55 Возвращает true
```

<a id="sym-312184"></a>

## UPVImporterSettings::UPVImporterSettings

Plugins/Experimental/ProceduralVegetationEditor/Source/ProceduralVegetation/Private/Nodes/PVImporterSettings.h, строка 16 · prototype

```
UPVImporterSettings::UPVImporterSettings()
```

[Разбор связанной реализации](symbols-0313.md#sym-312176)

<a id="sym-312185"></a>

## UPVImporterSettings::GetDefaultNodeName

Plugins/Experimental/ProceduralVegetationEditor/Source/ProceduralVegetation/Private/Nodes/PVImporterSettings.h, строка 19 · function

```
FName UPVImporterSettings::GetDefaultNodeName() const
```

AST · строки 19–19

```
19 Возвращает FName(TEXT("ProceduralVegetationImporter"))
```

<a id="sym-312186"></a>

## UPVImporterSettings::GetDefaultNodeTitle

Plugins/Experimental/ProceduralVegetationEditor/Source/ProceduralVegetation/Private/Nodes/PVImporterSettings.h, строка 20 · prototype

```
FText UPVImporterSettings::GetDefaultNodeTitle() const
```

[Разбор связанной реализации](symbols-0313.md#sym-312178)

<a id="sym-312187"></a>

## UPVImporterSettings::GetNodeTooltipText

Plugins/Experimental/ProceduralVegetationEditor/Source/ProceduralVegetation/Private/Nodes/PVImporterSettings.h, строка 21 · prototype

```
FText UPVImporterSettings::GetNodeTooltipText() const
```

[Разбор связанной реализации](symbols-0313.md#sym-312179)

<a id="sym-312188"></a>

## UPVImporterSettings::GetType

Plugins/Experimental/ProceduralVegetationEditor/Source/ProceduralVegetation/Private/Nodes/PVImporterSettings.h, строка 22 · function

```
EPCGSettingsType UPVImporterSettings::GetType() const
```

AST · строки 22–22

```
22 Возвращает EPCGSettingsType::InputOutput
```

<a id="sym-312189"></a>

## UPVImporterSettings::GetCategoryOverride

Plugins/Experimental/ProceduralVegetationEditor/Source/ProceduralVegetation/Private/Nodes/PVImporterSettings.h, строка 23 · prototype

```
FText UPVImporterSettings::GetCategoryOverride() const
```

[Разбор связанной реализации](symbols-0313.md#sym-312177)

<a id="sym-312190"></a>

## UPVImporterSettings::GetDefaultRenderType

Plugins/Experimental/ProceduralVegetationEditor/Source/ProceduralVegetation/Private/Nodes/PVImporterSettings.h, строка 24 · function

```
TArray<EPVRenderType> UPVImporterSettings::GetDefaultRenderType() const
```

AST · строки 24–24

```
24 Возвращает TArray{ EPVRenderType::PointData }
```

<a id="sym-312191"></a>

## UPVImporterSettings::InputPinProperties

Plugins/Experimental/ProceduralVegetationEditor/Source/ProceduralVegetation/Private/Nodes/PVImporterSettings.h, строка 28 · prototype

```
TArray<FPCGPinProperties> UPVImporterSettings::InputPinProperties() const
```

[Разбор связанной реализации](symbols-0313.md#sym-312180)

<a id="sym-312192"></a>

## UPVImporterSettings::OutputPinProperties

Plugins/Experimental/ProceduralVegetationEditor/Source/ProceduralVegetation/Private/Nodes/PVImporterSettings.h, строка 29 · prototype

```
TArray<FPCGPinProperties> UPVImporterSettings::OutputPinProperties() const
```

[Разбор связанной реализации](symbols-0313.md#sym-312181)

<a id="sym-312193"></a>

## UPVImporterSettings::CreateElement

Plugins/Experimental/ProceduralVegetationEditor/Source/ProceduralVegetation/Private/Nodes/PVImporterSettings.h, строка 30 · prototype

```
FPCGElementPtr UPVImporterSettings::CreateElement() const
```

[Разбор связанной реализации](symbols-0313.md#sym-312182)

<a id="sym-312194"></a>

## FPVImporterElement::ExecuteInternal

Plugins/Experimental/ProceduralVegetationEditor/Source/ProceduralVegetation/Private/Nodes/PVImporterSettings.h, строка 40 · prototype

```
bool FPVImporterElement::ExecuteInternal(FPCGContext * InContext) const
```

[Разбор связанной реализации](symbols-0313.md#sym-312183)

<a id="sym-312195"></a>

## UPVManualEditSettings::GetDefaultNodeName

Plugins/Experimental/ProceduralVegetationEditor/Source/ProceduralVegetation/Private/Nodes/PVManualEditSettings.cpp, строка 22 · function

```
FName UPVManualEditSettings::GetDefaultNodeName() const
```

AST · строки 22–25

```
24 Возвращает FName(TEXT("Manual Edit"))
```

<a id="sym-312196"></a>

## UPVManualEditSettings::GetNodeTooltipText

Plugins/Experimental/ProceduralVegetationEditor/Source/ProceduralVegetation/Private/Nodes/PVManualEditSettings.cpp, строка 27 · function

```
FText UPVManualEditSettings::GetNodeTooltipText() const
```

Возвращает результат LOCTEXT с аргументами "NodeTooltip", "Hand-edit individual skeleton points and branches in the viewport." "\n\n" "Provides interactive editing of a grown plant: translate/rotate selected points, or remove branches by clicking them. Useful for fine artistic adjustments that procedural rules can't easily express. Edits are stored as transforms on top of the original skeleton, so the source is non-destructively preserved." . Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 27–34

```
29 Возвращает LOCTEXT("NodeTooltip", "Hand-edit individual skeleton points and branches in the viewport." "\n\n" "Provides interactive editing of a grown plant: translate/rotate selected points, or remove branches by clicking them. Useful for fine artistic adjustments that procedural rules can't easily express. Edits are stored as transforms on top of the original skeleton, so the source is non-destructively preserved." )
```

<a id="sym-312197"></a>

## UPVManualEditSettings::GetNodeTitleColor

Plugins/Experimental/ProceduralVegetationEditor/Source/ProceduralVegetation/Private/Nodes/PVManualEditSettings.cpp, строка 36 · function

```
FLinearColor UPVManualEditSettings::GetNodeTitleColor() const
```

AST · строки 36–39

```
38 Возвращает PV::NodeColors::PostGrowthModifiers
```

<a id="sym-312198"></a>

## UPVManualEditSettings::GetCategoryOverride

Plugins/Experimental/ProceduralVegetationEditor/Source/ProceduralVegetation/Private/Nodes/PVManualEditSettings.cpp, строка 41 · function

```
FText UPVManualEditSettings::GetCategoryOverride() const
```

AST · строки 41–44

```
43 Возвращает PV::Categories::PostGrowthModifiers
```

<a id="sym-312199"></a>

## UPVManualEditSettings::GetInputPinTypeIdentifier

Plugins/Experimental/ProceduralVegetationEditor/Source/ProceduralVegetation/Private/Nodes/PVManualEditSettings.cpp, строка 48 · function

```
FPCGDataTypeIdentifier UPVManualEditSettings::GetInputPinTypeIdentifier() const
```

AST · строки 48–51

```
50 Возвращает FPCGDataTypeIdentifier{FPVDataTypeInfoGrowth::AsId()}
```

<a id="sym-312200"></a>

## UPVManualEditSettings::GetOutputPinTypeIdentifier

Plugins/Experimental/ProceduralVegetationEditor/Source/ProceduralVegetation/Private/Nodes/PVManualEditSettings.cpp, строка 53 · function

```
FPCGDataTypeIdentifier UPVManualEditSettings::GetOutputPinTypeIdentifier() const
```

AST · строки 53–56

```
55 Возвращает FPCGDataTypeIdentifier{FPVDataTypeInfoGrowth::AsId()}
```

<a id="sym-312201"></a>

## UPVManualEditSettings::ClearTranformations

Plugins/Experimental/ProceduralVegetationEditor/Source/ProceduralVegetation/Private/Nodes/PVManualEditSettings.cpp, строка 59 · function

```
void UPVManualEditSettings::ClearTranformations()
```

AST · строки 59–63

```
61 Вызывает ManualEditSettings.RelativeOffsets.Init(FVector3f::ZeroVector, ManualEditSettings.RelativeOffsets.Num())
62 Вызывает OnSettingsChangedDelegate.Broadcast(this, EPCGChangeType::ExternalModification)
```

<a id="sym-312202"></a>

## UPVManualEditSettings::ClearRemovals

Plugins/Experimental/ProceduralVegetationEditor/Source/ProceduralVegetation/Private/Nodes/PVManualEditSettings.cpp, строка 65 · function

```
void UPVManualEditSettings::ClearRemovals()
```

AST · строки 65–69

```
67 Вызывает ManualEditSettings.RemovedPoints.Init(false, ManualEditSettings.RemovedPoints.Num())
68 Вызывает OnSettingsChangedDelegate.Broadcast(this, EPCGChangeType::ExternalModification)
```

<a id="sym-312203"></a>

## UPVManualEditSettings::CreateElement

Plugins/Experimental/ProceduralVegetationEditor/Source/ProceduralVegetation/Private/Nodes/PVManualEditSettings.cpp, строка 72 · function

```
FPCGElementPtr UPVManualEditSettings::CreateElement() const
```

AST · строки 72–75

```
74 Возвращает MakeShared<FPVManualEditElement>()
```

<a id="sym-312204"></a>

## FPVManualEditElement::ExecuteInternal

Plugins/Experimental/ProceduralVegetationEditor/Source/ProceduralVegetation/Private/Nodes/PVManualEditSettings.cpp, строка 77 · function

```
bool FPVManualEditElement::ExecuteInternal(FPCGContext * InContext) const
```

AST · строки 77–261

```
79 Вызывает TRACE_CPUPROFILER_EVENT_SCOPE(FPVManualEditElement::ExecuteInternal)
81 Вызывает check(InContext)
83 Объявляет — const UPVManualEditSettings* InputSettings = InContext->GetInputSettings<UPVManualEditSettings>();
84 Вызывает check(InputSettings)
86 Объявляет — const TArray<FPCGTaggedData>& Inputs = InContext->InputData.GetInputsByPin(PCGPinConstants::DefaultInputLabel);
87 Если (!Inputs.IsEmpty())
89   Если (const UPVGrowthData* InputData = Cast<UPVGrowthData>(Inputs[0].Data))
91     Объявляет — FManagedArrayCollection OutCollection = InputData->GetCollection();
93     Объявляет — PV::Facades::FPointFacade PointFacade(OutCollection);
94     Объявляет — PV::Facades::FBranchFacade BranchFacade(OutCollection);
95     Объявляет — PV::Facades::FBudVectorsFacade BudVectorsFacade(OutCollection);
97     Если (!PointFacade.IsValid() || !BranchFacade.IsValid() || !BudVectorsFacade.IsValid())
99       Вызывает PCGLog::LogWarningOnGraph(LOCTEXT("InvalidSkeletonInput", "Invalid Input"), InContext)
100       Возвращает true
103     Объявляет — const auto GetParentPoint = [&](const int32 BranchIndex) -> int32 { const int32 RootPointIndex = BranchFacade.GetRootPoint(BranchIndex); if (RootPointIndex != INDEX_NONE) { const float PointLFR = PointFacade.GetLengthFromRoot(RootPointIndex); const int32 ParentBranchIndex = BranchFacade.GetParentBranchIndex(BranchIndex); if (ParentBranchIndex != INDEX_NONE) { const TArray<int32>& ParentBranchPoints = BranchFacade.GetPoints(ParentBranchIndex); for (int32 BranchPointIndex = 0; BranchPointIndex < ParentBranchPoints.Num(); BranchPointIndex++) { if (PointFacade.GetLengthFromRoot(ParentBranchPoints[BranchPointIndex]) >= PointLFR) { return ParentBranchPoints[BranchPointIndex]; } } } } return INDEX_NONE; };
125     Объявляет — const TArray<FVector3f>& Offsets = InputSettings->ManualEditSettings.RelativeOffsets;
127     Объявляет — const int32* MaxBudNumber = Algo::MaxElement(PointFacade.GetBudNumbersAttribute());
128     Если (MaxBudNumber && Offsets.Num() >= *MaxBudNumber + 1)
130       Объявляет — TManagedArray<FVector3f>& Positions = PointFacade.ModifyPositions();
131       Объявляет — TManagedArray<TArray<FVector3f>>& BudDirections = BudVectorsFacade.ModifyBudDirections();
133       Объявляет — const TArray<FVector3f> OriginalPositions = Positions.GetConstArray();
135       Цикл — for (int32 BranchIndex = 0; BranchIndex < BranchFacade.GetElementCount(); BranchIndex++)
137         Объявляет — const TArray<int32>& BranchPoints = BranchFacade.GetPoints(BranchIndex);
138         Цикл — for (int32 BranchPointIndex = !BranchFacade.IsTrunk(BranchIndex); BranchPointIndex < BranchPoints.Num(); BranchPointIndex++)
140           Объявляет — const int32 PointIndex = BranchPoints[BranchPointIndex];
141           Объявляет — const int32 PointBudNumber = PointFacade.GetBudNumber(PointIndex);
142           Обновляет Positions[PointIndex] операцией += с Offsets[PointBudNumber]
144           Объявляет — const int32 PreviousPointIndex = BranchPointIndex > 0 ? BranchPoints[BranchPointIndex - 1] : GetParentPoint(BranchIndex);
147           Если (PreviousPointIndex != INDEX_NONE)
149             Объявляет — const FVector3f OldDirection = OriginalPositions[PointIndex] - OriginalPositions[PreviousPointIndex];
150             Объявляет — const FVector3f NewDirection = Positions[PointIndex] - Positions[PreviousPointIndex];
151             Объявляет — const FQuat4f Rotation = FQuat4f::FindBetweenVectors(OldDirection, NewDirection);
153             Объявляет — TArray<FVector3f>& BudDirection = BudDirections[PointIndex];
154             Записывает в BudDirection[PV::Facades::BudDirectionsApical] значение Rotation.RotateVector(BudDirection[PV::Facades::BudDirectionsApical])
155             Записывает в BudDirection[PV::Facades::BudDirectionsAxillary] значение Rotation. RotateVector(BudDirection[PV::Facades::BudDirectionsAxillary])
157             Записывает в BudDirection[PV::Facades::BudDirectionsGuideCurve] значение Rotation.RotateVector( BudDirection[PV::Facades::BudDirectionsGuideCurve])
159             Записывает в BudDirection[PV::Facades::BudDirectionsUpVector] значение Rotation. RotateVector(BudDirection[PV::Facades::BudDirectionsUpVector])
165       Вызывает PV::AttributesHelper::ComputeLengthFromRoot(OutCollection)
168     Объявляет — TArray<bool> RemovedPoints = InputSettings->ManualEditSettings.RemovedPoints;
170     Объявляет — TArray<bool> PointsToRemove;
171     Объявляет — TArray<bool> BranchesToRemove;
172     Если (MaxBudNumber && RemovedPoints.Num() >= *MaxBudNumber + 1)
174       Вызывает PointsToRemove.Init(false, PointFacade.GetElementCount())
175       Вызывает BranchesToRemove.Init(false, BranchFacade.GetElementCount())
177       Цикл — for (int32 BranchIndex = 0; BranchIndex < BranchFacade.GetElementCount(); BranchIndex++)
179         Объявляет — const TArray<int32>& BranchPoints = BranchFacade.GetPoints(BranchIndex);
180         Объявляет — bool bAllPointsRemoved = true;
181         Объявляет — int32 FirstPointRemovedIndex = INDEX_NONE;
182         Цикл — for (int32 BranchPointIndex = 0; BranchPointIndex < BranchPoints.Num(); BranchPointIndex++)
184           Объявляет — const int32 PointIndex = BranchPoints[BranchPointIndex];
185           Объявляет — const int32 PointBudNumber = PointFacade.GetBudNumber(PointIndex);
186           Если (!PointsToRemove[PointIndex])
188             Записывает в PointsToRemove[PointIndex] значение RemovedPoints[PointBudNumber]
191           Если (BranchPointIndex != 0)
193             Обновляет bAllPointsRemoved операцией &= с PointsToRemove[PointIndex]
196           Если (PointsToRemove[PointIndex])
198             Если (FirstPointRemovedIndex == INDEX_NONE)
200               Записывает в FirstPointRemovedIndex значение BranchPointIndex
204         Записывает в BranchesToRemove[BranchIndex] значение bAllPointsRemoved
205         Если (bAllPointsRemoved)
207           Объявляет — const TManagedArray<int32>& BranchNumbers = BranchFacade.GetBranchNumbers();
208           Перебор — for (int32 BranchChildNumber : BranchFacade.GetChildren(BranchIndex))
210             Если (const int32 ChildBranchIndex = BranchNumbers.Find(BranchChildNumber); ChildBranchIndex != INDEX_NONE)
212               Перебор — for (int32 ChildPoint : BranchFacade.GetPoints(ChildBranchIndex))
214                 Записывает в PointsToRemove[ChildPoint] значение true
216               Записывает в BranchesToRemove[ChildBranchIndex] значение true
221         Если (FirstPointRemovedIndex != INDEX_NONE)
223           Объявляет — const float Ratio = static_cast<float>(FirstPointRemovedIndex) / static_cast<float>(BranchPoints.Num());
225           Цикл — for (int32 Index = !BranchFacade.IsTrunk(BranchIndex); Index <= FirstPointRemovedIndex; ++Index)
227             Вызывает PointFacade.SetPointScale(BranchPoints[Index], PointFacade.GetPointScale(BranchPoints[Index]) * Ratio)
229           Перебор — for (int32 ChildBranch : BranchFacade.GetChildren(BranchIndex))
231             Если (const int32 ChildBranchIndex = BranchFacade.GetBranchNumbers().Find(ChildBranch); ChildBranchIndex != INDEX_NONE)
233               Объявляет — const TArray<int32>& ChildBranchPoints = BranchFacade.GetPoints(ChildBranchIndex);
234               Цикл — for (int32 ChildBranchPointIndex = 1; ChildBranchPointIndex < ChildBranchPoints.Num(); ChildBranchPointIndex++)
236                 Объявляет — const int32 ChildBranchPoint = ChildBranchPoints[ChildBranchPointIndex];
237                 Вызывает PointFacade.SetPointScale(ChildBranchPoint, PointFacade.GetPointScale(ChildBranchPoint) * Ratio)
245       Объявляет — TArray<bool> FoliageInstancesToRemove;
246       Вызывает PV::Facades::FTreeFacade::RemoveEntriesAndReIndexAttributes( OutCollection, PointsToRemove, BranchesToRemove, FoliageInstancesToRemove )
254     Объявляет — UPVData* OutManagedArrayCollectionData = FPCGContext::NewObject_AnyThread<UPVGrowthData>(InContext);
255     Вызывает OutManagedArrayCollectionData->Initialize(MoveTemp(OutCollection))
256     Вызывает InContext->OutputData.TaggedData.Emplace(OutManagedArrayCollectionData)
260 Возвращает true
```

<a id="sym-312205"></a>

## FPVManualEditElement::ExecuteInternal::__anona91502240102

Plugins/Experimental/ProceduralVegetationEditor/Source/ProceduralVegetation/Private/Nodes/PVManualEditSettings.cpp, строка 104 · function

```
int32 FPVManualEditElement::ExecuteInternal::__anona91502240102(const int32 BranchIndex)
```

Лямбда AST · строки 104–123

```
103 Захват лямбды — [&]
105 Объявляет — const int32 RootPointIndex = BranchFacade.GetRootPoint(BranchIndex);
106 Если (RootPointIndex != INDEX_NONE)
108   Объявляет — const float PointLFR = PointFacade.GetLengthFromRoot(RootPointIndex);
109   Объявляет — const int32 ParentBranchIndex = BranchFacade.GetParentBranchIndex(BranchIndex);
110   Если (ParentBranchIndex != INDEX_NONE)
112     Объявляет — const TArray<int32>& ParentBranchPoints = BranchFacade.GetPoints(ParentBranchIndex);
113     Цикл — for (int32 BranchPointIndex = 0; BranchPointIndex < ParentBranchPoints.Num(); BranchPointIndex++)
115       Если (PointFacade.GetLengthFromRoot(ParentBranchPoints[BranchPointIndex]) >= PointLFR)
117         Возвращает ParentBranchPoints[BranchPointIndex]
122 Возвращает INDEX_NONE
```

<a id="sym-312206"></a>

## UPVMeshBuilderSettings::GetNodeTitleColor

Plugins/Experimental/ProceduralVegetationEditor/Source/ProceduralVegetation/Private/Nodes/PVMeshBuilderSettings.cpp, строка 27 · function

```
FLinearColor UPVMeshBuilderSettings::GetNodeTitleColor() const
```

AST · строки 27–30

```
29 Возвращает PV::NodeColors::Mesh
```

<a id="sym-312207"></a>

## UPVMeshBuilderSettings::GetCategoryOverride

Plugins/Experimental/ProceduralVegetationEditor/Source/ProceduralVegetation/Private/Nodes/PVMeshBuilderSettings.cpp, строка 32 · function

```
FText UPVMeshBuilderSettings::GetCategoryOverride() const
```

AST · строки 32–35

```
34 Возвращает PV::Categories::Mesh
```

<a id="sym-312208"></a>

## UPVMeshBuilderSettings::GetDefaultNodeTitle

Plugins/Experimental/ProceduralVegetationEditor/Source/ProceduralVegetation/Private/Nodes/PVMeshBuilderSettings.cpp, строка 38 · function

```
FText UPVMeshBuilderSettings::GetDefaultNodeTitle() const
```

Возвращает результат LOCTEXT с аргументами "NodeTitle", "Mesh Builder". Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 38–41

```
40 Возвращает LOCTEXT("NodeTitle", "Mesh Builder")
```

<a id="sym-312209"></a>

## UPVMeshBuilderSettings::GetNodeTooltipText

Plugins/Experimental/ProceduralVegetationEditor/Source/ProceduralVegetation/Private/Nodes/PVMeshBuilderSettings.cpp, строка 43 · function

```
FText UPVMeshBuilderSettings::GetNodeTooltipText() const
```

Возвращает результат LOCTEXT с аргументами "NodeTooltip", "Build a 3D mesh from the plant skeleton with materials, displacement, and detail control." "\n\n" "Converts the grown skeleton into a renderable mesh. Configure mesh resolution, branch radius shaping, profile detail, displacement, skeleton noise, and material assignments." . Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 43–50

```
45 Возвращает LOCTEXT("NodeTooltip", "Build a 3D mesh from the plant skeleton with materials, displacement, and detail control." "\n\n" "Converts the grown skeleton into a renderable mesh. Configure mesh resolution, branch radius shaping, profile detail, displacement, skeleton noise, and material assignments." )
```

<a id="sym-312210"></a>

## UPVMeshBuilderSettings::PostEditChangeProperty

Plugins/Experimental/ProceduralVegetationEditor/Source/ProceduralVegetation/Private/Nodes/PVMeshBuilderSettings.cpp, строка 52 · function

```
void UPVMeshBuilderSettings::PostEditChangeProperty(FPropertyChangedEvent & PropertyChangedEvent)
```

AST · строки 52–71

```
54 Вызывает Super::PostEditChangeProperty(PropertyChangedEvent)
56 Если (PropertyChangedEvent.Property && PropertyChangedEvent.Property->GetFName() == GET_MEMBER_NAME_CHECKED(FPVMeshBuilderDisplacementParams, Texture))
59   Вызывает DisplacementWarnings.Empty()
60   Если (MesherSettings.Displacement.Texture)
62     Вызывает FPVMeshBuilder::ExtractDisplacementData(MesherSettings.Displacement.Texture, MesherSettings.DisplacementValues, DisplacementWarnings)
64   Иначе
66     Вызывает MesherSettings.DisplacementValues.Empty()
69   Вызывает Modify()
```

<a id="sym-312211"></a>

## UPVMeshBuilderSettings::PostEditChangeChainProperty

Plugins/Experimental/ProceduralVegetationEditor/Source/ProceduralVegetation/Private/Nodes/PVMeshBuilderSettings.cpp, строка 73 · function

```
void UPVMeshBuilderSettings::PostEditChangeChainProperty(FPropertyChangedChainEvent & PropertyChangedEvent)
```

AST · строки 73–107

```
75 Вызывает Super::PostEditChangeChainProperty(PropertyChangedEvent)
77 Объявляет — FProperty* Property = PropertyChangedEvent.Property;
78 Объявляет — FProperty* MemberProperty = nullptr;
80 Если (PropertyChangedEvent.PropertyChain.GetActiveMemberNode())
82   Записывает в MemberProperty значение PropertyChangedEvent.PropertyChain.GetActiveMemberNode()->GetValue()
85 Если (MemberProperty && Property)
87   Если (MemberProperty->GetFName() == GET_MEMBER_NAME_CHECKED(UPVMeshBuilderSettings, MesherSettings))
89     Объявляет — FName Name = Property->GetFName();
91     Если (Name == "Material")
93       Объявляет — int Index = PropertyChangedEvent.GetArrayIndex("MaterialSetups");
95       Если (Index >= 0 && MesherSettings.MaterialDetails.MaterialSetups.Num() > Index)
97         Если (UMaterialInterface* Mat = MesherSettings.MaterialDetails.MaterialSetups[Index].Material)
99           Объявляет — FString MatPath = Mat->GetPathName();
100           Вызывает PV::Analytics::SendMaterialChangeEvent(MatPath)
```

<a id="sym-312212"></a>

## UPVMeshBuilderSettings::PostLoad

Plugins/Experimental/ProceduralVegetationEditor/Source/ProceduralVegetation/Private/Nodes/PVMeshBuilderSettings.cpp, строка 109 · function

```
void UPVMeshBuilderSettings::PostLoad()
```

AST · строки 109–122

```
111 Вызывает Super::PostLoad()
113 Вызывает DisplacementWarnings.Empty()
114 Если (MesherSettings.Displacement.Texture)
116   Вызывает FPVMeshBuilder::ExtractDisplacementData(MesherSettings.Displacement.Texture, MesherSettings.DisplacementValues, DisplacementWarnings)
118 Иначе
120   Вызывает MesherSettings.DisplacementValues.Empty()
```

<a id="sym-312213"></a>

## UPVMeshBuilderSettings::CanEditChange

Plugins/Experimental/ProceduralVegetationEditor/Source/ProceduralVegetation/Private/Nodes/PVMeshBuilderSettings.cpp, строка 124 · function

```
bool UPVMeshBuilderSettings::CanEditChange(const FProperty * InProperty) const
```

AST · строки 124–178

```
126 Если (!InProperty || !Super::CanEditChange(InProperty))
128   Возвращает false
131 Объявляет — const UPCGNode* Node = Cast<UPCGNode>(GetOuter());
132 Если (!Node)
134   Возвращает true
137 Объявляет — auto Disconnected = [Node](const FName& PinLabel) -> bool { return !Node->IsInputPinConnected(PinLabel); };
142 Если (InProperty->GetOwnerStruct() == FPVMeshBuilderParams::StaticStruct())
144   Объявляет — const FName PropName = InProperty->GetFName();
146   Если (PropName == GET_MEMBER_NAME_CHECKED(FPVMeshBuilderParams, MeshDetails))
148     Возвращает Disconnected(PV::Pins::MeshBuilderMeshDetailsInputLabel)
151   Если (PropName == GET_MEMBER_NAME_CHECKED(FPVMeshBuilderParams, ProfileDetails))
153     Возвращает Disconnected(PV::Pins::MeshBuilderProfileDetailsInputLabel)
156   Если (PropName == GET_MEMBER_NAME_CHECKED(FPVMeshBuilderParams, BranchRadius))
158     Возвращает Disconnected(PV::Pins::MeshBuilderBranchRadiusInputLabel)
161   Если (PropName == GET_MEMBER_NAME_CHECKED(FPVMeshBuilderParams, Displacement))
163     Возвращает Disconnected(PV::Pins::MeshBuilderDisplacementInputLabel)
166   Если (PropName == GET_MEMBER_NAME_CHECKED(FPVMeshBuilderParams, SkeletonShaping))
168     Возвращает Disconnected(PV::Pins::MeshBuilderSkeletonShapingInputLabel)
171   Если (PropName == GET_MEMBER_NAME_CHECKED(FPVMeshBuilderParams, MaterialDetails))
173     Возвращает Disconnected(PV::Pins::MeshBuilderMaterialDetailsInputLabel)
177 Возвращает true
```

<a id="sym-312214"></a>

## UPVMeshBuilderSettings::CanEditChange::__anone3c6fd340102

Plugins/Experimental/ProceduralVegetationEditor/Source/ProceduralVegetation/Private/Nodes/PVMeshBuilderSettings.cpp, строка 138 · function

```
bool UPVMeshBuilderSettings::CanEditChange::__anone3c6fd340102(const FName& PinLabel)
```

Лямбда AST · строки 138–140

```
137 Захват лямбды — [Node]
139 Возвращает !Node->IsInputPinConnected(PinLabel)
```

<a id="sym-312215"></a>

## UPVMeshBuilderSettings::GetInputPinTypeIdentifier

Plugins/Experimental/ProceduralVegetationEditor/Source/ProceduralVegetation/Private/Nodes/PVMeshBuilderSettings.cpp, строка 181 · function

```
FPCGDataTypeIdentifier UPVMeshBuilderSettings::GetInputPinTypeIdentifier() const
```

AST · строки 181–184

```
183 Возвращает FPCGDataTypeIdentifier{ FPVDataTypeInfoGrowth::AsId() }
```

<a id="sym-312216"></a>

## UPVMeshBuilderSettings::GetOutputPinTypeIdentifier

Plugins/Experimental/ProceduralVegetationEditor/Source/ProceduralVegetation/Private/Nodes/PVMeshBuilderSettings.cpp, строка 186 · function

```
FPCGDataTypeIdentifier UPVMeshBuilderSettings::GetOutputPinTypeIdentifier() const
```

AST · строки 186–189

```
188 Возвращает FPCGDataTypeIdentifier{ FPVDataTypeInfoMesh::AsId() }
```

<a id="sym-312217"></a>

## UPVMeshBuilderSettings::CreateElement

Plugins/Experimental/ProceduralVegetationEditor/Source/ProceduralVegetation/Private/Nodes/PVMeshBuilderSettings.cpp, строка 191 · function

```
FPCGElementPtr UPVMeshBuilderSettings::CreateElement() const
```

AST · строки 191–194

```
193 Возвращает MakeShared<FPVMeshBuilderElement>()
```

<a id="sym-312218"></a>

## UPVMeshBuilderSettings::InputPinProperties

Plugins/Experimental/ProceduralVegetationEditor/Source/ProceduralVegetation/Private/Nodes/PVMeshBuilderSettings.cpp, строка 196 · function

```
TArray<FPCGPinProperties> UPVMeshBuilderSettings::InputPinProperties() const
```

AST · строки 196–241

```
198 Объявляет — TArray<FPCGPinProperties> Properties = Super::InputPinProperties();
200 Объявляет — FPCGPinProperties& ProfilePin = Properties.Emplace_GetRef(PV::Pins::MeshBuilderProfileInputLabel, FPCGDataTypeIdentifier{ FPVDataTypeInfoPlantProfile::AsId()});
201 Вызывает ProfilePin.SetAllowMultipleConnections(false)
202 Вызывает ProfilePin.SetAdvancedPin()
203 Записывает в ProfilePin.bAllowMultipleData значение false
205 Объявляет — FPCGPinProperties& PinTrunkTextureSetup = Properties.Emplace_GetRef(TEXT("Trunk Texture Setup"), FPCGDataTypeIdentifier{ FPVDataTypeInfoTrunkTextureSetup::AsId()});
206 Вызывает PinTrunkTextureSetup.SetAllowMultipleConnections(false)
207 Вызывает PinTrunkTextureSetup.SetOverrideOrUserParamPin()
208 Записывает в PinTrunkTextureSetup.bAllowMultipleData значение false
210 Объявляет — FPCGPinProperties& SkeletonShapingSettingsPin = Properties.Emplace_GetRef(PV::Pins::MeshBuilderSkeletonShapingInputLabel, FPCGDataTypeIdentifier{ FPVDataTypeInfoMeshBuilderSkeletonShaping::AsId() });
211 Вызывает SkeletonShapingSettingsPin.SetAllowMultipleConnections(false)
212 Вызывает SkeletonShapingSettingsPin.SetAdvancedPin()
213 Записывает в SkeletonShapingSettingsPin.bAllowMultipleData значение false
215 Объявляет — FPCGPinProperties& BranchRadiusSettingsPin = Properties.Emplace_GetRef(PV::Pins::MeshBuilderBranchRadiusInputLabel, FPCGDataTypeIdentifier{ FPVDataTypeInfoMeshBuilderBranchRadius::AsId() });
216 Вызывает BranchRadiusSettingsPin.SetAllowMultipleConnections(false)
217 Вызывает BranchRadiusSettingsPin.SetAdvancedPin()
218 Записывает в BranchRadiusSettingsPin.bAllowMultipleData значение false
220 Объявляет — FPCGPinProperties& PlantProfileSettingsPin = Properties.Emplace_GetRef(PV::Pins::MeshBuilderProfileDetailsInputLabel, FPCGDataTypeIdentifier{ FPVDataTypeInfoMeshBuilderProfileDetail::AsId() });
221 Вызывает PlantProfileSettingsPin.SetAllowMultipleConnections(false)
222 Вызывает PlantProfileSettingsPin.SetAdvancedPin()
223 Записывает в PlantProfileSettingsPin.bAllowMultipleData значение false
225 Объявляет — FPCGPinProperties& MeshSettingsPin = Properties.Emplace_GetRef(PV::Pins::MeshBuilderMeshDetailsInputLabel, FPCGDataTypeIdentifier{ FPVDataTypeInfoMeshBuilderMeshDetail::AsId() });
226 Вызывает MeshSettingsPin.SetAllowMultipleConnections(false)
227 Вызывает MeshSettingsPin.SetAdvancedPin()
228 Записывает в MeshSettingsPin.bAllowMultipleData значение false
230 Объявляет — FPCGPinProperties& MaterialSettingsPin = Properties.Emplace_GetRef(PV::Pins::MeshBuilderMaterialDetailsInputLabel, FPCGDataTypeIdentifier{ FPVDataTypeInfoMeshBuilderMaterialDetail::AsId() });
231 Вызывает MaterialSettingsPin.SetAllowMultipleConnections(false)
232 Вызывает MaterialSettingsPin.SetAdvancedPin()
233 Записывает в MaterialSettingsPin.bAllowMultipleData значение false
235 Объявляет — FPCGPinProperties& DisplacementSettingsPin = Properties.Emplace_GetRef(PV::Pins::MeshBuilderDisplacementInputLabel, FPCGDataTypeIdentifier{ FPVDataTypeInfoMeshBuilderDisplacement::AsId() });
236 Вызывает DisplacementSettingsPin.SetAllowMultipleConnections(false)
237 Вызывает DisplacementSettingsPin.SetAdvancedPin()
238 Записывает в DisplacementSettingsPin.bAllowMultipleData значение false
240 Возвращает Properties
```

<a id="sym-312219"></a>

## FPVMeshBuilderElement::ExecuteInternal

Plugins/Experimental/ProceduralVegetationEditor/Source/ProceduralVegetation/Private/Nodes/PVMeshBuilderSettings.cpp, строка 243 · function

```
bool FPVMeshBuilderElement::ExecuteInternal(FPCGContext * InContext) const
```

AST с фрагментами · строки 243–393

```
245 Вызывает TRACE_CPUPROFILER_EVENT_SCOPE(FPVMeshBuilderElement::Execute)
247 Вызывает check(InContext)
249 Объявляет — const UPVMeshBuilderSettings* Settings = InContext->GetInputSettings<UPVMeshBuilderSettings>();
250 Вызывает check(Settings)
252 Объявляет — FManagedArrayCollection PlantProfileCollection;
254 Перебор — for (const FPCGTaggedData& Input : InContext->InputData.GetInputsByPin(PV::Pins::MeshBuilderProfileInputLabel))
256   Если (const UPVPlantProfileData* Profile = Cast<UPVPlantProfileData>(Input.Data))
258     Записывает в PlantProfileCollection значение Profile->GetCollection()
262 Объявляет — const TArray<FPCGTaggedData>& Inputs = InContext->InputData.GetInputsByPin(PCGPinConstants::DefaultInputLabel);
263 Объявляет — const TArray<FPCGTaggedData>& InputTrunkTextureSetups = InContext->InputData.GetInputsByPin(TEXT("Trunk Texture Setup"));
265 Если (!Inputs.IsEmpty())
267   Если (const UPVGrowthData* InputData = Cast<UPVGrowthData>(Inputs[0].Data))
269     Объявляет — const FManagedArrayCollection& SkeletonCollection = InputData->GetCollection();
273     Объявляет — FPVMeshBuilderParams ResolvedParams = Settings->MesherSettings;
275     Перебор — for (const FPCGTaggedData& TD : InContext->InputData.GetInputsByPin(PV::Pins::MeshBuilderMeshDetailsInputLabel))
277       Если (const UPVMeshBuilderMeshDetailData* Data = Cast<UPVMeshBuilderMeshDetailData>(TD.Data))
279         Записывает в ResolvedParams.MeshDetails значение Data->Params
283     Перебор — for (const FPCGTaggedData& TD : InContext->InputData.GetInputsByPin(PV::Pins::MeshBuilderProfileDetailsInputLabel))
285       Если (const UPVMeshBuilderProfileDetailData* Data = Cast<UPVMeshBuilderProfileDetailData>(TD.Data))
287         Записывает в ResolvedParams.ProfileDetails значение Data->Params
291     Перебор — for (const FPCGTaggedData& TD : InContext->InputData.GetInputsByPin(PV::Pins::MeshBuilderBranchRadiusInputLabel))
293       Если (const UPVMeshBuilderBranchRadiusData* Data = Cast<UPVMeshBuilderBranchRadiusData>(TD.Data))
295         Записывает в ResolvedParams.BranchRadius значение Data->Params
299     Перебор — for (const FPCGTaggedData& TD : InContext->InputData.GetInputsByPin(PV::Pins::MeshBuilderSkeletonShapingInputLabel))
301       Если (const UPVMeshBuilderSkeletonShapingData* Data = Cast<UPVMeshBuilderSkeletonShapingData>(TD.Data))
303         Записывает в ResolvedParams.SkeletonShaping значение Data->Params
307     Перебор — for (const FPCGTaggedData& TD : InContext->InputData.GetInputsByPin(PV::Pins::MeshBuilderMaterialDetailsInputLabel))
309       Если (const UPVMeshBuilderMaterialDetailData* Data = Cast<UPVMeshBuilderMaterialDetailData>(TD.Data))
311         Записывает в ResolvedParams.MaterialDetails значение Data->Params
318     Перебор — for (const FPCGTaggedData& TD : InContext->InputData.GetInputsByPin(PV::Pins::MeshBuilderDisplacementInputLabel))
320       Если (const UPVMeshBuilderDisplacementData* Data = Cast<UPVMeshBuilderDisplacementData>(TD.Data))
322         Записывает в ResolvedParams.Displacement значение Data->Params
323         Записывает в ResolvedParams.DisplacementValues значение Data->Values
327     Объявляет — const UPVTrunkTextureSetupData* TrunkTextureSetup = nullptr;
328     Если (InputTrunkTextureSetups.IsValidIndex(0))
330       Записывает в TrunkTextureSetup значение Cast<UPVTrunkTextureSetupData>(InputTrunkTextureSetups[0].Data)
337     Объявляет — const TArray<FPVGenerationUVRange>* GenUVs = TrunkTextureSetup ? &TrunkTextureSetup->TrunkTextureSetupInfo.GenerationUVs : nullptr;
339     Цикл — for (int32 i = 0; i < ResolvedParams.MaterialDetails.MaterialSetups.Num(); ++i)
341       Объявляет — FTrunkGenerationMaterialSetup& Entry = ResolvedParams.MaterialDetails.MaterialSetups[i];
342       Если (!Entry.bDeriveFromTrunkTextureSetup)
343         Переходит к следующей итерации — continue;
345       Если (GenUVs && GenUVs->IsValidIndex(i))
348         Если (TrunkTextureSetup->TrunkTextureSetupInfo.Material)
350           Записывает в Entry.Material значение TrunkTextureSetup->TrunkTextureSetupInfo.Material
352         Записывает в Entry.URange значение FFloatRange((*GenUVs)[i].OffsetXStart, (*GenUVs)[i].OffsetXEnd)
354       Иначе
358         Записывает в Entry.URange значение FFloatRange(0.f, 1.f)
359         Записывает в Entry.Material значение nullptr
363     Если (!Settings->DisplacementWarnings.IsEmpty())
365       Вызывает PCGLog::LogWarningOnGraph(FText::FromString(FString::Format(TEXT("{0} "), {*Settings->DisplacementWarnings})), InContext)
368     Объявляет — UPVMeshData* OutManagedArrayCollectionData = FPCGContext::NewObject_AnyThread<UPVMeshData>(InContext);
370     Вызывает PVE_PARAM_DEBUG_INIT(Settings, OutManagedArrayCollectionData)
372     Объявляет — FGeometryCollection OutGeometryCollection;
373     Вызывает FPVMeshBuilder::GenerateGeometryCollection(SkeletonCollection, PlantProfileCollection, ResolvedParams, OutGeometryCollection)
375     Вызывает PVE_PARAM_DEBUG_END()
377     Объявляет — FManagedArrayCollection ManagedArrayCollection;
378     Вызывает OutGeometryCollection.CopyTo(&ManagedArrayCollection)
379     Вызывает OutManagedArrayCollectionData->Initialize(MoveTemp(ManagedArrayCollection))
381     Объявляет — FPCGTaggedData& CollectionOutput = InContext->OutputData.TaggedData.Emplace_GetRef();
382     Записывает в CollectionOutput.Data значение OutManagedArrayCollectionData
383     Записывает в CollectionOutput.Pin значение PCGPinConstants::DefaultOutputLabel
385   Иначе
387     Вызывает PCGLog::InputOutput::LogInvalidInputDataError(InContext)
388     Возвращает true
392 Возвращает true
```

<a id="sym-312220"></a>

## UPVMeshBuilderSettings::GetDefaultNodeName

Plugins/Experimental/ProceduralVegetationEditor/Source/ProceduralVegetation/Private/Nodes/PVMeshBuilderSettings.h, строка 19 · function

```
FName UPVMeshBuilderSettings::GetDefaultNodeName() const
```

AST · строки 19–19

```
19 Возвращает FName(TEXT("ProceduralVegetationMesher"))
```

<a id="sym-312221"></a>

## UPVMeshBuilderSettings::GetDefaultNodeTitle

Plugins/Experimental/ProceduralVegetationEditor/Source/ProceduralVegetation/Private/Nodes/PVMeshBuilderSettings.h, строка 20 · prototype

```
FText UPVMeshBuilderSettings::GetDefaultNodeTitle() const
```

[Разбор связанной реализации](symbols-0313.md#sym-312208)

<a id="sym-312222"></a>

## UPVMeshBuilderSettings::GetNodeTooltipText

Plugins/Experimental/ProceduralVegetationEditor/Source/ProceduralVegetation/Private/Nodes/PVMeshBuilderSettings.h, строка 21 · prototype

```
FText UPVMeshBuilderSettings::GetNodeTooltipText() const
```

[Разбор связанной реализации](symbols-0313.md#sym-312209)

<a id="sym-312223"></a>

## UPVMeshBuilderSettings::GetNodeTitleColor

Plugins/Experimental/ProceduralVegetationEditor/Source/ProceduralVegetation/Private/Nodes/PVMeshBuilderSettings.h, строка 22 · prototype

```
FLinearColor UPVMeshBuilderSettings::GetNodeTitleColor() const
```

[Разбор связанной реализации](symbols-0313.md#sym-312206)

<a id="sym-312224"></a>

## UPVMeshBuilderSettings::GetCategoryOverride

Plugins/Experimental/ProceduralVegetationEditor/Source/ProceduralVegetation/Private/Nodes/PVMeshBuilderSettings.h, строка 23 · prototype

```
FText UPVMeshBuilderSettings::GetCategoryOverride() const
```

[Разбор связанной реализации](symbols-0313.md#sym-312207)

<a id="sym-312225"></a>

## UPVMeshBuilderSettings::GetDefaultRenderType

Plugins/Experimental/ProceduralVegetationEditor/Source/ProceduralVegetation/Private/Nodes/PVMeshBuilderSettings.h, строка 24 · function

```
TArray<EPVRenderType> UPVMeshBuilderSettings::GetDefaultRenderType() const
```

AST · строки 24–24

```
24 Возвращает TArray{ EPVRenderType::Mesh }
```

<a id="sym-312226"></a>

## UPVMeshBuilderSettings::GetSupportedRenderTypes

Plugins/Experimental/ProceduralVegetationEditor/Source/ProceduralVegetation/Private/Nodes/PVMeshBuilderSettings.h, строка 25 · function

```
TArray<EPVRenderType> UPVMeshBuilderSettings::GetSupportedRenderTypes() const
```

AST · строки 25–25

```
25 Возвращает TArray{ EPVRenderType::PointData, EPVRenderType::Mesh, EPVRenderType::FoliageAttachments }
```

<a id="sym-312227"></a>

## UPVMeshBuilderSettings::PostEditChangeProperty

Plugins/Experimental/ProceduralVegetationEditor/Source/ProceduralVegetation/Private/Nodes/PVMeshBuilderSettings.h, строка 27 · prototype

```
void UPVMeshBuilderSettings::PostEditChangeProperty(FPropertyChangedEvent & PropertyChangedEvent)
```

[Разбор связанной реализации](symbols-0313.md#sym-312210)

<a id="sym-312228"></a>

## UPVMeshBuilderSettings::PostEditChangeChainProperty

Plugins/Experimental/ProceduralVegetationEditor/Source/ProceduralVegetation/Private/Nodes/PVMeshBuilderSettings.h, строка 28 · prototype

```
void UPVMeshBuilderSettings::PostEditChangeChainProperty(FPropertyChangedChainEvent & PropertyChangedEvent)
```

[Разбор связанной реализации](symbols-0313.md#sym-312211)

<a id="sym-312229"></a>

## UPVMeshBuilderSettings::PostLoad

Plugins/Experimental/ProceduralVegetationEditor/Source/ProceduralVegetation/Private/Nodes/PVMeshBuilderSettings.h, строка 29 · prototype

```
void UPVMeshBuilderSettings::PostLoad()
```

[Разбор связанной реализации](symbols-0313.md#sym-312212)

<a id="sym-312230"></a>

## UPVMeshBuilderSettings::CreateElement

Plugins/Experimental/ProceduralVegetationEditor/Source/ProceduralVegetation/Private/Nodes/PVMeshBuilderSettings.h, строка 33 · prototype

```
FPCGElementPtr UPVMeshBuilderSettings::CreateElement() const
```

[Разбор связанной реализации](symbols-0313.md#sym-312217)

<a id="sym-312231"></a>

## UPVMeshBuilderSettings::InputPinProperties

Plugins/Experimental/ProceduralVegetationEditor/Source/ProceduralVegetation/Private/Nodes/PVMeshBuilderSettings.h, строка 34 · prototype

```
TArray<FPCGPinProperties> UPVMeshBuilderSettings::InputPinProperties() const
```

[Разбор связанной реализации](symbols-0313.md#sym-312218)

<a id="sym-312232"></a>

## UPVMeshBuilderSettings::GetInputPinTypeIdentifier

Plugins/Experimental/ProceduralVegetationEditor/Source/ProceduralVegetation/Private/Nodes/PVMeshBuilderSettings.h, строка 35 · prototype

```
FPCGDataTypeIdentifier UPVMeshBuilderSettings::GetInputPinTypeIdentifier() const
```

[Разбор связанной реализации](symbols-0313.md#sym-312215)

<a id="sym-312233"></a>

## UPVMeshBuilderSettings::GetOutputPinTypeIdentifier

Plugins/Experimental/ProceduralVegetationEditor/Source/ProceduralVegetation/Private/Nodes/PVMeshBuilderSettings.h, строка 36 · prototype

```
FPCGDataTypeIdentifier UPVMeshBuilderSettings::GetOutputPinTypeIdentifier() const
```

[Разбор связанной реализации](symbols-0313.md#sym-312216)

<a id="sym-312234"></a>

## UPVMeshBuilderSettings::CanEditChange

Plugins/Experimental/ProceduralVegetationEditor/Source/ProceduralVegetation/Private/Nodes/PVMeshBuilderSettings.h, строка 39 · prototype

```
bool UPVMeshBuilderSettings::CanEditChange(const FProperty * InProperty) const
```

[Разбор связанной реализации](symbols-0313.md#sym-312213)

<a id="sym-312235"></a>

## FPVMeshBuilderElement::ExecuteInternal

Plugins/Experimental/ProceduralVegetationEditor/Source/ProceduralVegetation/Private/Nodes/PVMeshBuilderSettings.h, строка 53 · prototype

```
bool FPVMeshBuilderElement::ExecuteInternal(FPCGContext * InContext) const
```

[Разбор связанной реализации](symbols-0313.md#sym-312219)

<a id="sym-312236"></a>

## UPVObjectInteractionSettings::GetInputPinTypeIdentifier

Plugins/Experimental/ProceduralVegetationEditor/Source/ProceduralVegetation/Private/Nodes/PVObjectInteractionSettings.cpp, строка 13 · function

```
FPCGDataTypeIdentifier UPVObjectInteractionSettings::GetInputPinTypeIdentifier() const
```

AST · строки 13–16

```
15 Возвращает FPCGDataTypeIdentifier{FPVDataTypeInfoGrowth::AsId()}
```

<a id="sym-312237"></a>

## UPVObjectInteractionSettings::GetOutputPinTypeIdentifier

Plugins/Experimental/ProceduralVegetationEditor/Source/ProceduralVegetation/Private/Nodes/PVObjectInteractionSettings.cpp, строка 18 · function

```
FPCGDataTypeIdentifier UPVObjectInteractionSettings::GetOutputPinTypeIdentifier() const
```

AST · строки 18–21

```
20 Возвращает FPCGDataTypeIdentifier{FPVDataTypeInfoGrowth::AsId()}
```

<a id="sym-312238"></a>

## UPVObjectInteractionSettings::CreateElement

Plugins/Experimental/ProceduralVegetationEditor/Source/ProceduralVegetation/Private/Nodes/PVObjectInteractionSettings.cpp, строка 23 · function

```
FPCGElementPtr UPVObjectInteractionSettings::CreateElement() const
```

AST · строки 23–26

```
25 Возвращает MakeShared<FPVObjectInteractionElement>()
```

<a id="sym-312239"></a>

## FPVObjectInteractionElement::ExecuteInternal

Plugins/Experimental/ProceduralVegetationEditor/Source/ProceduralVegetation/Private/Nodes/PVObjectInteractionSettings.cpp, строка 28 · function

```
bool FPVObjectInteractionElement::ExecuteInternal(FPCGContext * InContext) const
```

AST · строки 28–64

```
30 Вызывает TRACE_CPUPROFILER_EVENT_SCOPE(FPVObjectInteractionElement::ExecuteInternal)
32 Вызывает check(InContext)
34 Объявляет — const UPVObjectInteractionSettings* InputSettings = InContext->GetInputSettings<UPVObjectInteractionSettings>();
35 Вызывает check(InputSettings)
37 Объявляет — const TArray<FPCGTaggedData>& Inputs = InContext->InputData.GetInputsByPin(PCGPinConstants::DefaultInputLabel);
38 Если (!Inputs.IsEmpty())
40   Если (const UPVGrowthData* InputData = Cast<UPVGrowthData>(Inputs[0].Data))
42     Объявляет — FManagedArrayCollection OutCollection = InputData->GetCollection();
43     Объявляет — UPVData* OutManagedArrayCollectionData = FPCGContext::NewObject_AnyThread<UPVGrowthData>(InContext);
45     Ветка препроцессора — #if WITH_EDITORONLY_DATA
46       Вызывает PVE_LOOP_DEBUG_INIT(InputSettings, LoopDebugStepper, OutManagedArrayCollectionData)
49     Перебор — for (const auto& Collider : InputSettings->ObjectInteractionSettings.Colliders)
51       Вызывает PVE_OUTER_LOOP_DEBUG_CHECK(break)
53       Вызывает FPVObjectInteraction::ObjectInteraction(OutCollection, Collider)
56     Вызывает OutManagedArrayCollectionData->Initialize(MoveTemp(OutCollection))
57     Вызывает InContext->OutputData.TaggedData.Emplace(OutManagedArrayCollectionData)
59     Вызывает PVE_LOOP_DEBUG_END()
63 Возвращает true
```

<a id="sym-312240"></a>

## UPVObjectInteractionSettings::GetNodeTitleColor

Plugins/Experimental/ProceduralVegetationEditor/Source/ProceduralVegetation/Private/Nodes/PVObjectInteractionSettings.cpp, строка 67 · function

```
FLinearColor UPVObjectInteractionSettings::GetNodeTitleColor() const
```

AST · строки 67–70

```
69 Возвращает PV::NodeColors::PostGrowthModifiers
```

<a id="sym-312241"></a>

## UPVObjectInteractionSettings::GetCategoryOverride

Plugins/Experimental/ProceduralVegetationEditor/Source/ProceduralVegetation/Private/Nodes/PVObjectInteractionSettings.cpp, строка 72 · function

```
FText UPVObjectInteractionSettings::GetCategoryOverride() const
```

AST · строки 72–75

```
74 Возвращает PV::Categories::PostGrowthModifiers
```

<a id="sym-312242"></a>

## UPVPlantProfileLoaderSettings::GetNodeTitleColor

Plugins/Experimental/ProceduralVegetationEditor/Source/ProceduralVegetation/Private/Nodes/PVPlantProfileLoaderSettings.cpp, строка 14 · function

```
FLinearColor UPVPlantProfileLoaderSettings::GetNodeTitleColor() const
```

AST · строки 14–17

```
16 Возвращает PV::NodeColors::InputOutput
```

<a id="sym-312243"></a>

## UPVPlantProfileLoaderSettings::GetCategoryOverride

Plugins/Experimental/ProceduralVegetationEditor/Source/ProceduralVegetation/Private/Nodes/PVPlantProfileLoaderSettings.cpp, строка 19 · function

```
FText UPVPlantProfileLoaderSettings::GetCategoryOverride() const
```

AST · строки 19–22

```
21 Возвращает PV::Categories::InputOutput
```

<a id="sym-312244"></a>

## UPVPlantProfileLoaderSettings::GetDefaultNodeTitle

Plugins/Experimental/ProceduralVegetationEditor/Source/ProceduralVegetation/Private/Nodes/PVPlantProfileLoaderSettings.cpp, строка 25 · function

```
FText UPVPlantProfileLoaderSettings::GetDefaultNodeTitle() const
```

Возвращает результат LOCTEXT с аргументами "NodeTitle", "Plant Profile Loader". Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 25–28

```
27 Возвращает LOCTEXT("NodeTitle", "Plant Profile Loader")
```

<a id="sym-312245"></a>

## UPVPlantProfileLoaderSettings::GetNodeTooltipText

Plugins/Experimental/ProceduralVegetationEditor/Source/ProceduralVegetation/Private/Nodes/PVPlantProfileLoaderSettings.cpp, строка 30 · function

```
FText UPVPlantProfileLoaderSettings::GetNodeTooltipText() const
```

Возвращает результат LOCTEXT с аргументами "NodeTooltip", "Load a saved Plant Profile data asset containing trunk shape." "\n\n" "Loads a Procedural Vegetation Plant Profile asset, which contains data defining the shape of a trunk." . Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 30–37

```
32 Возвращает LOCTEXT("NodeTooltip", "Load a saved Plant Profile data asset containing trunk shape." "\n\n" "Loads a Procedural Vegetation Plant Profile asset, which contains data defining the shape of a trunk." )
```

<a id="sym-312246"></a>

## UPVPlantProfileLoaderSettings::PostEditChangeProperty

Plugins/Experimental/ProceduralVegetationEditor/Source/ProceduralVegetation/Private/Nodes/PVPlantProfileLoaderSettings.cpp, строка 39 · function

```
void UPVPlantProfileLoaderSettings::PostEditChangeProperty(FPropertyChangedEvent & PropertyChangedEvent)
```

AST · строки 39–55

```
41 Вызывает Super::PostEditChangeProperty(PropertyChangedEvent)
43 Если (PropertyChangedEvent.Property && PropertyChangedEvent.Property->GetFName() == GET_MEMBER_NAME_CHECKED(UPVPlantProfileLoaderSettings, PlantProfileData))
46   Если (PlantProfileData)
48     Записывает в Profiles значение PlantProfileData->Profiles
50   Иначе
52     Вызывает Profiles.Empty()
```

<a id="sym-312247"></a>

## UPVPlantProfileLoaderSettings::InputPinProperties

Plugins/Experimental/ProceduralVegetationEditor/Source/ProceduralVegetation/Private/Nodes/PVPlantProfileLoaderSettings.cpp, строка 58 · function

```
TArray<FPCGPinProperties> UPVPlantProfileLoaderSettings::InputPinProperties() const
```

AST · строки 58–61

```
60 Возвращает TArray<FPCGPinProperties>()
```

<a id="sym-312248"></a>

## UPVPlantProfileLoaderSettings::OutputPinProperties

Plugins/Experimental/ProceduralVegetationEditor/Source/ProceduralVegetation/Private/Nodes/PVPlantProfileLoaderSettings.cpp, строка 63 · function

```
TArray<FPCGPinProperties> UPVPlantProfileLoaderSettings::OutputPinProperties() const
```

AST · строки 63–80

```
65 Объявляет — TArray<FPCGPinProperties> Properties;
67 Если (PlantProfileData)
69   Перебор — for (const auto& [ProfileName, ProfilePoints] : PlantProfileData->Profiles)
71     Если (!ProfileName.IsEmpty() && ProfilePoints.Num() > 0)
73       Объявляет — FPCGPinProperties& Pin = Properties.Emplace_GetRef(*ProfileName, GetOutputPinTypeIdentifier());
74       Записывает в Pin.bAllowMultipleData значение false
79 Возвращает Properties
```

<a id="sym-312249"></a>

## UPVPlantProfileLoaderSettings::GetOutputPinTypeIdentifier

Plugins/Experimental/ProceduralVegetationEditor/Source/ProceduralVegetation/Private/Nodes/PVPlantProfileLoaderSettings.cpp, строка 82 · function

```
FPCGDataTypeIdentifier UPVPlantProfileLoaderSettings::GetOutputPinTypeIdentifier() const
```

AST · строки 82–85

```
84 Возвращает FPCGDataTypeIdentifier{ FPVDataTypeInfoPlantProfile::AsId() }
```

<a id="sym-312250"></a>

## UPVPlantProfileLoaderSettings::CreateElement

Plugins/Experimental/ProceduralVegetationEditor/Source/ProceduralVegetation/Private/Nodes/PVPlantProfileLoaderSettings.cpp, строка 87 · function

```
FPCGElementPtr UPVPlantProfileLoaderSettings::CreateElement() const
```

AST · строки 87–90

```
89 Возвращает MakeShared<FPVPlantProfileLoaderElement>()
```

<a id="sym-312251"></a>

## FPVPlantProfileLoaderElement::ExecuteInternal

Plugins/Experimental/ProceduralVegetationEditor/Source/ProceduralVegetation/Private/Nodes/PVPlantProfileLoaderSettings.cpp, строка 92 · function

```
bool FPVPlantProfileLoaderElement::ExecuteInternal(FPCGContext * InContext) const
```

AST · строки 92–139

```
94 Вызывает TRACE_CPUPROFILER_EVENT_SCOPE(FPVPresetLoaderElement::ExecuteInternal)
96 Вызывает check(InContext)
98 Объявляет — const UPVPlantProfileLoaderSettings* Settings = InContext->GetInputSettings<UPVPlantProfileLoaderSettings>();
99 Вызывает check(Settings)
101 Если (!Settings->PlantProfileData)
103   Вызывает PCGLog::LogWarningOnGraph(NSLOCTEXT("PVPlantProfileLoaderSettings", "MissingDataAsset", "Preset data asset is not set"), InContext)
104   Возвращает true
107 Объявляет — bool bValidDataExist = false;
108 Перебор — for (const auto& [ProfileName, ProfilePoints] : Settings->PlantProfileData->Profiles)
110   Если (!ProfileName.IsEmpty() && ProfilePoints.Num() > 0)
112     Объявляет — FManagedArrayCollection Collection;
114     Объявляет — PV::Facades::FPlantProfileFacade Facade(Collection);
116     Вызывает Facade.AddProfileEntry(ProfilePoints)
118     Объявляет — UPVPlantProfileData* OutVariantData = FPCGContext::NewObject_AnyThread<UPVPlantProfileData>(InContext);
119     Вызывает OutVariantData->Initialize(CopyTemp(Collection))
121     Объявляет — FPCGTaggedData& CollectionOutput = InContext->OutputData.TaggedData.Emplace_GetRef();
122     Записывает в CollectionOutput.Data значение OutVariantData
123     Записывает в CollectionOutput.Pin значение *ProfileName
124     Записывает в bValidDataExist значение true
126   Иначе
128     Вызывает PCGLog::LogWarningOnGraph(FText::FromString(FString::Format(TEXT("Skipping variation {0} due to invalid data."), {*ProfileName})), InContext)
132 Если (!bValidDataExist)
134   Вызывает PCGLog::LogErrorOnGraph(FText::FromString(FString::Format(TEXT("No valid variation found in data asset {0}"), { Settings->PlantProfileData.GetFName().ToString()})), InContext)
135   Возвращает true
138 Возвращает true
```

<a id="sym-312252"></a>

## UPVPlantProfileLoaderSettings::GetDefaultNodeName

Plugins/Experimental/ProceduralVegetationEditor/Source/ProceduralVegetation/Private/Nodes/PVPlantProfileLoaderSettings.h, строка 18 · function

```
FName UPVPlantProfileLoaderSettings::GetDefaultNodeName() const
```

AST · строки 18–18

```
18 Возвращает FName(TEXT("ProceduralVegetationPlantProfileLoader"))
```

<a id="sym-312253"></a>

## UPVPlantProfileLoaderSettings::GetDefaultNodeTitle

Plugins/Experimental/ProceduralVegetationEditor/Source/ProceduralVegetation/Private/Nodes/PVPlantProfileLoaderSettings.h, строка 19 · prototype

```
FText UPVPlantProfileLoaderSettings::GetDefaultNodeTitle() const
```

[Разбор связанной реализации](symbols-0313.md#sym-312244)

<a id="sym-312254"></a>

## UPVPlantProfileLoaderSettings::GetNodeTooltipText

Plugins/Experimental/ProceduralVegetationEditor/Source/ProceduralVegetation/Private/Nodes/PVPlantProfileLoaderSettings.h, строка 20 · prototype

```
FText UPVPlantProfileLoaderSettings::GetNodeTooltipText() const
```

[Разбор связанной реализации](symbols-0313.md#sym-312245)

<a id="sym-312255"></a>

## UPVPlantProfileLoaderSettings::GetType

Plugins/Experimental/ProceduralVegetationEditor/Source/ProceduralVegetation/Private/Nodes/PVPlantProfileLoaderSettings.h, строка 21 · function

```
EPCGSettingsType UPVPlantProfileLoaderSettings::GetType() const
```

AST · строки 21–21

```
21 Возвращает EPCGSettingsType::InputOutput
```

<a id="sym-312256"></a>

## UPVPlantProfileLoaderSettings::GetNodeTitleColor

Plugins/Experimental/ProceduralVegetationEditor/Source/ProceduralVegetation/Private/Nodes/PVPlantProfileLoaderSettings.h, строка 22 · prototype

```
FLinearColor UPVPlantProfileLoaderSettings::GetNodeTitleColor() const
```

[Разбор связанной реализации](symbols-0313.md#sym-312242)

<a id="sym-312257"></a>

## UPVPlantProfileLoaderSettings::GetCategoryOverride

Plugins/Experimental/ProceduralVegetationEditor/Source/ProceduralVegetation/Private/Nodes/PVPlantProfileLoaderSettings.h, строка 23 · prototype

```
FText UPVPlantProfileLoaderSettings::GetCategoryOverride() const
```

[Разбор связанной реализации](symbols-0313.md#sym-312243)

<a id="sym-312258"></a>

## UPVPlantProfileLoaderSettings::GetDefaultRenderType

Plugins/Experimental/ProceduralVegetationEditor/Source/ProceduralVegetation/Private/Nodes/PVPlantProfileLoaderSettings.h, строка 24 · function

```
TArray<EPVRenderType> UPVPlantProfileLoaderSettings::GetDefaultRenderType() const
```

AST · строки 24–24

```
24 Возвращает TArray{ EPVRenderType::PlantProfile }
```

<a id="sym-312259"></a>

## UPVPlantProfileLoaderSettings::PostEditChangeProperty

Plugins/Experimental/ProceduralVegetationEditor/Source/ProceduralVegetation/Private/Nodes/PVPlantProfileLoaderSettings.h, строка 26 · prototype

```
void UPVPlantProfileLoaderSettings::PostEditChangeProperty(FPropertyChangedEvent & PropertyChangedEvent)
```

[Разбор связанной реализации](symbols-0313.md#sym-312246)

<a id="sym-312260"></a>

## UPVPlantProfileLoaderSettings::InputPinProperties

Plugins/Experimental/ProceduralVegetationEditor/Source/ProceduralVegetation/Private/Nodes/PVPlantProfileLoaderSettings.h, строка 30 · prototype

```
TArray<FPCGPinProperties> UPVPlantProfileLoaderSettings::InputPinProperties() const
```

[Разбор связанной реализации](symbols-0313.md#sym-312247)

<a id="sym-312261"></a>

## UPVPlantProfileLoaderSettings::OutputPinProperties

Plugins/Experimental/ProceduralVegetationEditor/Source/ProceduralVegetation/Private/Nodes/PVPlantProfileLoaderSettings.h, строка 31 · prototype

```
TArray<FPCGPinProperties> UPVPlantProfileLoaderSettings::OutputPinProperties() const
```

[Разбор связанной реализации](symbols-0313.md#sym-312248)

<a id="sym-312262"></a>

## UPVPlantProfileLoaderSettings::GetOutputPinTypeIdentifier

Plugins/Experimental/ProceduralVegetationEditor/Source/ProceduralVegetation/Private/Nodes/PVPlantProfileLoaderSettings.h, строка 32 · prototype

```
FPCGDataTypeIdentifier UPVPlantProfileLoaderSettings::GetOutputPinTypeIdentifier() const
```

[Разбор связанной реализации](symbols-0313.md#sym-312249)

<a id="sym-312263"></a>

## UPVPlantProfileLoaderSettings::CreateElement

Plugins/Experimental/ProceduralVegetationEditor/Source/ProceduralVegetation/Private/Nodes/PVPlantProfileLoaderSettings.h, строка 33 · prototype

```
FPCGElementPtr UPVPlantProfileLoaderSettings::CreateElement() const
```

[Разбор связанной реализации](symbols-0313.md#sym-312250)

<a id="sym-312264"></a>

## FPVPlantProfileLoaderElement::ExecuteInternal

Plugins/Experimental/ProceduralVegetationEditor/Source/ProceduralVegetation/Private/Nodes/PVPlantProfileLoaderSettings.h, строка 46 · prototype

```
bool FPVPlantProfileLoaderElement::ExecuteInternal(FPCGContext * InContext) const
```

[Разбор связанной реализации](symbols-0313.md#sym-312251)

<a id="sym-312265"></a>

## UPVPointScatterSettings::UPVPointScatterSettings

Plugins/Experimental/ProceduralVegetationEditor/Source/ProceduralVegetation/Private/Nodes/PVPointScatterSettings.cpp, строка 14 · function

```
UPVPointScatterSettings::UPVPointScatterSettings(const FObjectInitializer & InObjectInitializer)
```

AST · строки 14–46

```
15 Инициализирует — : Super(InObjectInitializer)
17 Если (PCGHelpers::IsNewObjectAndNotDefault(this))
19   Ветка препроцессора — #if WITH_EDITOR
20     Записывает в DebugSettings.PointScale значение 0.5f
21     Записывает в DebugSettings.ScaleMethod значение EPCGDebugVisScaleMethod::Relative
23     Объявляет — static ConstructorHelpers::FObjectFinder<UStaticMesh> PointMeshFinder(TEXT("/ProceduralVegetationEditor/DefaultAssets/Visualization/SM_Cone.SM_Cone"));
25     Если (PointMeshFinder.Succeeded())
27       Записывает в DebugSettings.PointMesh значение PointMeshFinder.Object
31   Объявляет — TWeakObjectPtr WeakThis(this);
32   Объявляет — TSoftObjectPtr<UPCGGraphInterface> DefaultGraphSoftPtr = TSoftObjectPtr<UPCGGraphInterface>(FSoftObjectPath(TEXT("/ProceduralVegetationEditor/DefaultAssets/PCG/SeedPointScatter.SeedPointScatter")));
33   Вызывает DefaultGraphSoftPtr.LoadAsync(FLoadSoftObjectPathAsyncDelegate::CreateLambda([WeakThis, this](const FSoftObjectPath&, UObject* InObject) { if (!WeakThis.IsValid()) { return; } if (InObject) { WeakThis.Get()->SetSubgraph(Cast<UPCGGraphInterface>(InObject)); } }))
```

<a id="sym-312266"></a>

## UPVPointScatterSettings::UPVPointScatterSettings::__anon9ab4c6800102

Plugins/Experimental/ProceduralVegetationEditor/Source/ProceduralVegetation/Private/Nodes/PVPointScatterSettings.cpp, строка 34 · function

```
UPVPointScatterSettings::UPVPointScatterSettings::__anon9ab4c6800102(const FSoftObjectPath&, UObject* InObject)
```

Лямбда AST · строки 34–44

```
33 Захват лямбды — [WeakThis, this]
35 Если (!WeakThis.IsValid())
37   Завершает вызов без значения
40 Если (InObject)
42   Вызывает WeakThis.Get()->SetSubgraph(Cast<UPCGGraphInterface>(InObject))
```

<a id="sym-312267"></a>

## UPVPointScatterSettings::CreateElement

Plugins/Experimental/ProceduralVegetationEditor/Source/ProceduralVegetation/Private/Nodes/PVPointScatterSettings.cpp, строка 48 · function

```
FPCGElementPtr UPVPointScatterSettings::CreateElement() const
```

AST · строки 48–51

```
50 Возвращает MakeShared<FPVPointScatterElement>()
```

<a id="sym-312268"></a>

## FPVPointScatterElement::ExecuteInternal

Plugins/Experimental/ProceduralVegetationEditor/Source/ProceduralVegetation/Private/Nodes/PVPointScatterSettings.cpp, строка 53 · function

```
bool FPVPointScatterElement::ExecuteInternal(FPCGContext * InContext) const
```

Возвращает результат FPCGSubgraphElement::ExecuteInternal с аргументами InContext. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 53–56

```
55 Возвращает FPCGSubgraphElement::ExecuteInternal(InContext)
```

<a id="sym-312269"></a>

## UPVPointScatterSettings::GetNodeTitleColor

Plugins/Experimental/ProceduralVegetationEditor/Source/ProceduralVegetation/Private/Nodes/PVPointScatterSettings.cpp, строка 59 · function

```
FLinearColor UPVPointScatterSettings::GetNodeTitleColor() const
```

AST · строки 59–62

```
61 Возвращает PV::NodeColors::Seed
```

<a id="sym-312270"></a>

## UPVPresetLoaderSettings::UPVPresetLoaderSettings

Plugins/Experimental/ProceduralVegetationEditor/Source/ProceduralVegetation/Private/Nodes/PVPresetLoaderSettings.cpp, строка 9 · function

```
UPVPresetLoaderSettings::UPVPresetLoaderSettings()
```

AST · строки 9–17

```
11 Ветка препроцессора — #if WITH_EDITOR
12   Если (HasAnyFlags(RF_ClassDefaultObject))
14     Записывает в bExposeToLibrary значение false
```

<a id="sym-312271"></a>

## UPVPresetLoaderSettings::GetCategoryOverride

Plugins/Experimental/ProceduralVegetationEditor/Source/ProceduralVegetation/Private/Nodes/PVPresetLoaderSettings.cpp, строка 20 · function

```
FText UPVPresetLoaderSettings::GetCategoryOverride() const
```

AST · строки 20–23

```
22 Возвращает PV::Categories::Development
```

<a id="sym-312272"></a>

## UPVPresetLoaderSettings::GetDefaultNodeTitle

Plugins/Experimental/ProceduralVegetationEditor/Source/ProceduralVegetation/Private/Nodes/PVPresetLoaderSettings.cpp, строка 25 · function

```
FText UPVPresetLoaderSettings::GetDefaultNodeTitle() const
```

Возвращает результат LOCTEXT с аргументами "NodeTitle", "[DEPRECATED] Procedural Vegetation Preset Loader". Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 25–28

```
27 Возвращает LOCTEXT("NodeTitle", "[DEPRECATED] Procedural Vegetation Preset Loader")
```

<a id="sym-312273"></a>

## UPVPresetLoaderSettings::GetNodeTooltipText

Plugins/Experimental/ProceduralVegetationEditor/Source/ProceduralVegetation/Private/Nodes/PVPresetLoaderSettings.cpp, строка 30 · function

```
FText UPVPresetLoaderSettings::GetNodeTooltipText() const
```

Возвращает результат LOCTEXT с аргументами "NodeTooltip", "DEPRECATED: This node no longer produces output. Use the Grower or Extract from Mesh/Image nodes to create new growth data.". Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 30–33

```
32 Возвращает LOCTEXT("NodeTooltip", "DEPRECATED: This node no longer produces output. Use the Grower or Extract from Mesh/Image nodes to create new growth data.")
```

<a id="sym-312274"></a>

## UPVPresetLoaderSettings::InputPinProperties

Plugins/Experimental/ProceduralVegetationEditor/Source/ProceduralVegetation/Private/Nodes/PVPresetLoaderSettings.cpp, строка 36 · function

```
TArray<FPCGPinProperties> UPVPresetLoaderSettings::InputPinProperties() const
```

AST · строки 36–39

```
38 Возвращает TArray<FPCGPinProperties>()
```

<a id="sym-312275"></a>

## UPVPresetLoaderSettings::OutputPinProperties

Plugins/Experimental/ProceduralVegetationEditor/Source/ProceduralVegetation/Private/Nodes/PVPresetLoaderSettings.cpp, строка 41 · function

```
TArray<FPCGPinProperties> UPVPresetLoaderSettings::OutputPinProperties() const
```

AST · строки 41–44

```
43 Возвращает TArray<FPCGPinProperties>()
```

<a id="sym-312276"></a>

## UPVPresetLoaderSettings::CreateElement

Plugins/Experimental/ProceduralVegetationEditor/Source/ProceduralVegetation/Private/Nodes/PVPresetLoaderSettings.cpp, строка 46 · function

```
FPCGElementPtr UPVPresetLoaderSettings::CreateElement() const
```

AST · строки 46–49

```
48 Возвращает MakeShared<FPVPresetLoaderElement>()
```

<a id="sym-312277"></a>

## FPVPresetLoaderElement::ExecuteInternal

Plugins/Experimental/ProceduralVegetationEditor/Source/ProceduralVegetation/Private/Nodes/PVPresetLoaderSettings.cpp, строка 51 · function

```
bool FPVPresetLoaderElement::ExecuteInternal(FPCGContext * InContext) const
```

AST · строки 51–56

```
53 Вызывает PCGLog::LogErrorOnGraph(FText::FromString(TEXT("This node doesn't produce any output. Use the Grower or Extract from Mesh/Image nodes to create new growth data.")))
55 Возвращает true
```

<a id="sym-312278"></a>

## UPVPresetLoaderSettings::UPVPresetLoaderSettings

Plugins/Experimental/ProceduralVegetationEditor/Source/ProceduralVegetation/Private/Nodes/PVPresetLoaderSettings.h, строка 15 · prototype

```
UPVPresetLoaderSettings::UPVPresetLoaderSettings()
```

[Разбор связанной реализации](symbols-0313.md#sym-312270)

<a id="sym-312279"></a>

## UPVPresetLoaderSettings::GetDefaultNodeName

Plugins/Experimental/ProceduralVegetationEditor/Source/ProceduralVegetation/Private/Nodes/PVPresetLoaderSettings.h, строка 17 · function

```
FName UPVPresetLoaderSettings::GetDefaultNodeName() const
```

AST · строки 17–17

```
17 Возвращает FName(TEXT("ProceduralVegetationPresetLoader"))
```

<a id="sym-312280"></a>

## UPVPresetLoaderSettings::GetDefaultNodeTitle

Plugins/Experimental/ProceduralVegetationEditor/Source/ProceduralVegetation/Private/Nodes/PVPresetLoaderSettings.h, строка 18 · prototype

```
FText UPVPresetLoaderSettings::GetDefaultNodeTitle() const
```

[Разбор связанной реализации](symbols-0313.md#sym-312272)

<a id="sym-312281"></a>

## UPVPresetLoaderSettings::GetNodeTooltipText

Plugins/Experimental/ProceduralVegetationEditor/Source/ProceduralVegetation/Private/Nodes/PVPresetLoaderSettings.h, строка 19 · prototype

```
FText UPVPresetLoaderSettings::GetNodeTooltipText() const
```

[Разбор связанной реализации](symbols-0313.md#sym-312273)

<a id="sym-312282"></a>

## UPVPresetLoaderSettings::GetType

Plugins/Experimental/ProceduralVegetationEditor/Source/ProceduralVegetation/Private/Nodes/PVPresetLoaderSettings.h, строка 20 · function

```
EPCGSettingsType UPVPresetLoaderSettings::GetType() const
```

AST · строки 20–20

```
20 Возвращает EPCGSettingsType::InputOutput
```

<a id="sym-312283"></a>

## UPVPresetLoaderSettings::GetCategoryOverride

Plugins/Experimental/ProceduralVegetationEditor/Source/ProceduralVegetation/Private/Nodes/PVPresetLoaderSettings.h, строка 21 · prototype

```
FText UPVPresetLoaderSettings::GetCategoryOverride() const
```

[Разбор связанной реализации](symbols-0313.md#sym-312271)

<a id="sym-312284"></a>

## UPVPresetLoaderSettings::GetDefaultRenderType

Plugins/Experimental/ProceduralVegetationEditor/Source/ProceduralVegetation/Private/Nodes/PVPresetLoaderSettings.h, строка 22 · function

```
TArray<EPVRenderType> UPVPresetLoaderSettings::GetDefaultRenderType() const
```

AST · строки 22–22

```
22 Возвращает TArray{ EPVRenderType::PointData }
```

<a id="sym-312285"></a>

## UPVPresetLoaderSettings::InputPinProperties

Plugins/Experimental/ProceduralVegetationEditor/Source/ProceduralVegetation/Private/Nodes/PVPresetLoaderSettings.h, строка 26 · prototype

```
TArray<FPCGPinProperties> UPVPresetLoaderSettings::InputPinProperties() const
```

[Разбор связанной реализации](symbols-0313.md#sym-312274)

<a id="sym-312286"></a>

## UPVPresetLoaderSettings::OutputPinProperties

Plugins/Experimental/ProceduralVegetationEditor/Source/ProceduralVegetation/Private/Nodes/PVPresetLoaderSettings.h, строка 27 · prototype

```
TArray<FPCGPinProperties> UPVPresetLoaderSettings::OutputPinProperties() const
```

[Разбор связанной реализации](symbols-0313.md#sym-312275)

<a id="sym-312287"></a>

## UPVPresetLoaderSettings::CreateElement

Plugins/Experimental/ProceduralVegetationEditor/Source/ProceduralVegetation/Private/Nodes/PVPresetLoaderSettings.h, строка 28 · prototype

```
FPCGElementPtr UPVPresetLoaderSettings::CreateElement() const
```

[Разбор связанной реализации](symbols-0313.md#sym-312276)

<a id="sym-312288"></a>

## FPVPresetLoaderElement::ExecuteInternal

Plugins/Experimental/ProceduralVegetationEditor/Source/ProceduralVegetation/Private/Nodes/PVPresetLoaderSettings.h, строка 38 · prototype

```
bool FPVPresetLoaderElement::ExecuteInternal(FPCGContext * InContext) const
```

[Разбор связанной реализации](symbols-0313.md#sym-312277)

<a id="sym-312289"></a>

## UPVRecomputePointScaleSettings::UPVRecomputePointScaleSettings

Plugins/Experimental/ProceduralVegetationEditor/Source/ProceduralVegetation/Private/Nodes/PVRecomputePointScaleSettings.cpp, строка 12 · function

```
UPVRecomputePointScaleSettings::UPVRecomputePointScaleSettings()
```

Передаёт управление TaperProfile.InitializeLinearCurve без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 12–15

```
14 Вызывает TaperProfile.InitializeLinearCurve()
```

<a id="sym-312290"></a>

## UPVRecomputePointScaleSettings::GetNodeTitleColor

Plugins/Experimental/ProceduralVegetationEditor/Source/ProceduralVegetation/Private/Nodes/PVRecomputePointScaleSettings.cpp, строка 18 · function

```
FLinearColor UPVRecomputePointScaleSettings::GetNodeTitleColor() const
```

AST · строки 18–21

```
20 Возвращает PV::NodeColors::PostGrowthModifiers
```

<a id="sym-312291"></a>

## UPVRecomputePointScaleSettings::GetCategoryOverride

Plugins/Experimental/ProceduralVegetationEditor/Source/ProceduralVegetation/Private/Nodes/PVRecomputePointScaleSettings.cpp, строка 23 · function

```
FText UPVRecomputePointScaleSettings::GetCategoryOverride() const
```

AST · строки 23–26

```
25 Возвращает PV::Categories::PostGrowthModifiers
```

<a id="sym-312292"></a>

## UPVRecomputePointScaleSettings::GetDefaultNodeTitle

Plugins/Experimental/ProceduralVegetationEditor/Source/ProceduralVegetation/Private/Nodes/PVRecomputePointScaleSettings.cpp, строка 29 · function

```
FText UPVRecomputePointScaleSettings::GetDefaultNodeTitle() const
```

Возвращает результат LOCTEXT с аргументами "NodeTitle", "Recompute Point Scale". Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 29–32

```
31 Возвращает LOCTEXT("NodeTitle", "Recompute Point Scale")
```

<a id="sym-312293"></a>

## UPVRecomputePointScaleSettings::GetNodeTooltipText

Plugins/Experimental/ProceduralVegetationEditor/Source/ProceduralVegetation/Private/Nodes/PVRecomputePointScaleSettings.cpp, строка 34 · function

```
FText UPVRecomputePointScaleSettings::GetNodeTooltipText() const
```

AST · строки 34–41

```
36 Возвращает LOCTEXT("NodeTooltip", "Recompute each skeleton point's scale attribute (its radius along the plant)." "\n\n" "Replaces existing per-point scale values with newly-computed ones. Useful after importing or hand-editing a skeleton where the scales are wrong, or to apply a consistent taper. Three modes: explicit trunk radius, max-scale auto-detection, or smooth tip-to-base taper." )
```

<a id="sym-312294"></a>

## UPVRecomputePointScaleSettings::GetInputPinTypeIdentifier

Plugins/Experimental/ProceduralVegetationEditor/Source/ProceduralVegetation/Private/Nodes/PVRecomputePointScaleSettings.cpp, строка 44 · function

```
FPCGDataTypeIdentifier UPVRecomputePointScaleSettings::GetInputPinTypeIdentifier() const
```

AST · строки 44–47

```
46 Возвращает FPCGDataTypeIdentifier{ FPVDataTypeInfoGrowth::AsId() }
```

<a id="sym-312295"></a>

## UPVRecomputePointScaleSettings::GetOutputPinTypeIdentifier

Plugins/Experimental/ProceduralVegetationEditor/Source/ProceduralVegetation/Private/Nodes/PVRecomputePointScaleSettings.cpp, строка 49 · function

```
FPCGDataTypeIdentifier UPVRecomputePointScaleSettings::GetOutputPinTypeIdentifier() const
```

AST · строки 49–52

```
51 Возвращает FPCGDataTypeIdentifier{ FPVDataTypeInfoGrowth::AsId() }
```

<a id="sym-312296"></a>

## UPVRecomputePointScaleSettings::CreateElement

Plugins/Experimental/ProceduralVegetationEditor/Source/ProceduralVegetation/Private/Nodes/PVRecomputePointScaleSettings.cpp, строка 54 · function

```
FPCGElementPtr UPVRecomputePointScaleSettings::CreateElement() const
```

AST · строки 54–57

```
56 Возвращает MakeShared<FPVRecomputePointScaleElement>()
```

<a id="sym-312297"></a>

## FPVRecomputePointScaleElement::ExecuteInternal

Plugins/Experimental/ProceduralVegetationEditor/Source/ProceduralVegetation/Private/Nodes/PVRecomputePointScaleSettings.cpp, строка 59 · function

```
bool FPVRecomputePointScaleElement::ExecuteInternal(FPCGContext * InContext) const
```

AST · строки 59–133

```
61 Вызывает TRACE_CPUPROFILER_EVENT_SCOPE(FPVRecomputePointScaleElement::Execute)
63 Вызывает check(InContext)
65 Объявляет — const UPVRecomputePointScaleSettings* Settings = InContext->GetInputSettings<UPVRecomputePointScaleSettings>();
66 Вызывает check(Settings)
68 Перебор — for (const FPCGTaggedData& Input : InContext->InputData.GetInputsByPin(PCGPinConstants::DefaultInputLabel))
70   Объявляет — const UPVGrowthData* InputData = Cast<UPVGrowthData>(Input.Data);
71   Если (!InputData)
73     Вызывает PCGLog::InputOutput::LogInvalidInputDataError(InContext)
74     Переходит к следующей итерации — continue;
77   Объявляет — FManagedArrayCollection OutCollection = InputData->GetCollection();
79   Объявляет — UPVGrowthData* OutGrowthData = FPCGContext::NewObject_AnyThread<UPVGrowthData>(InContext);
81   Если (Settings->Mode == EPVRecomputePointScaleMode::UserTrunkRadius || Settings->Mode == EPVRecomputePointScaleMode::MaxScaleAsTrunkRadius)
84     Объявляет — PV::FPointPlantGradientAttributeView PointPlantGradientAttribute = PV::FPointPlantGradientAttribute::AddAttribute(OutCollection);
85     Вызывает PV::AttributesHelper::ComputePointPlantGradient(OutCollection)
88   Выбор ветви — switch (Settings->Mode)
90     Ветка EPVRecomputePointScaleMode::UserTrunkRadius
91       Вызывает PV::ComputePointScales_UserTrunkScale( OutCollection, Settings->TrunkRadius, Settings->TaperProfile.GetRichCurveConst() )
96       Выходит из ближайшего цикла или switch — break;
97     Ветка EPVRecomputePointScaleMode::MaxScaleAsTrunkRadius
98       Вызывает PV::ComputePointScales_MaxScaleAsTrunkScale( OutCollection, Settings->TrunkRadiusScale, Settings->TaperProfile.GetRichCurveConst() )
103       Выходит из ближайшего цикла или switch — break;
104     Ветка EPVRecomputePointScaleMode::SmoothTaper
105       Вызывает PV::ComputePointScales_SmoothTaper( OutCollection, Settings->TaperTolerance )
109       Выходит из ближайшего цикла или switch — break;
112   Ветка препроцессора — #if WITH_EDITOR
113     Объявляет — TArray<FPVVisualizationSettings> VisualizationSettings;
114     Объявляет — FPVVisualizationSettings& RadiusVisualizationSettings = VisualizationSettings.AddDefaulted_GetRef();
115     Записывает в RadiusVisualizationSettings.DebugType значение EPVDebugType::Custom
116     Записывает в RadiusVisualizationSettings.bShowAnchorPoints значение false
117     Записывает в RadiusVisualizationSettings.bUsePivotAsPosition значение true
118     Записывает в RadiusVisualizationSettings.bDrawSphereAsMesh значение true
119     Записывает в RadiusVisualizationSettings.AttributeToFilter значение PV::AttributeNames::PointScale
120     Записывает в RadiusVisualizationSettings.CustomGroupToFilter значение PV::GroupNames::PointGroup
121     Записывает в RadiusVisualizationSettings.CustomPivotPositionAttributeName значение PV::AttributeNames::PointPosition
122     Записывает в RadiusVisualizationSettings.CustomPivotScaleAttributeName значение NAME_None
123     Записывает в RadiusVisualizationSettings.VisualizationMode значение EPVDebugValueVisualizationMode::Sphere
125     Вызывает OutGrowthData->AddVisualizationCollection(OutCollection, VisualizationSettings)
128   Вызывает OutGrowthData->Initialize(MoveTemp(OutCollection))
129   Вызывает InContext->OutputData.TaggedData.Emplace(OutGrowthData)
132 Возвращает true
```

<a id="sym-312298"></a>

## UPVRecomputePointScaleSettings::UPVRecomputePointScaleSettings

Plugins/Experimental/ProceduralVegetationEditor/Source/ProceduralVegetation/Private/Nodes/PVRecomputePointScaleSettings.h, строка 26 · prototype

```
UPVRecomputePointScaleSettings::UPVRecomputePointScaleSettings()
```

[Разбор связанной реализации](symbols-0313.md#sym-312289)

<a id="sym-312299"></a>

## UPVRecomputePointScaleSettings::GetDefaultNodeName

Plugins/Experimental/ProceduralVegetationEditor/Source/ProceduralVegetation/Private/Nodes/PVRecomputePointScaleSettings.h, строка 29 · function

```
FName UPVRecomputePointScaleSettings::GetDefaultNodeName() const
```

AST · строки 29–29

```
29 Возвращает FName(TEXT("RecomputePointScale"))
```

<a id="sym-312300"></a>

## UPVRecomputePointScaleSettings::GetDefaultNodeTitle

Plugins/Experimental/ProceduralVegetationEditor/Source/ProceduralVegetation/Private/Nodes/PVRecomputePointScaleSettings.h, строка 30 · prototype

```
FText UPVRecomputePointScaleSettings::GetDefaultNodeTitle() const
```

[Разбор связанной реализации](symbols-0313.md#sym-312292)

<a id="sym-312301"></a>

## UPVRecomputePointScaleSettings::GetNodeTooltipText

Plugins/Experimental/ProceduralVegetationEditor/Source/ProceduralVegetation/Private/Nodes/PVRecomputePointScaleSettings.h, строка 31 · prototype

```
FText UPVRecomputePointScaleSettings::GetNodeTooltipText() const
```

[Разбор связанной реализации](symbols-0313.md#sym-312293)

<a id="sym-312302"></a>

## UPVRecomputePointScaleSettings::GetNodeTitleColor

Plugins/Experimental/ProceduralVegetationEditor/Source/ProceduralVegetation/Private/Nodes/PVRecomputePointScaleSettings.h, строка 32 · prototype

```
FLinearColor UPVRecomputePointScaleSettings::GetNodeTitleColor() const
```

[Разбор связанной реализации](symbols-0313.md#sym-312290)

<a id="sym-312303"></a>

## UPVRecomputePointScaleSettings::GetCategoryOverride

Plugins/Experimental/ProceduralVegetationEditor/Source/ProceduralVegetation/Private/Nodes/PVRecomputePointScaleSettings.h, строка 33 · prototype

```
FText UPVRecomputePointScaleSettings::GetCategoryOverride() const
```

[Разбор связанной реализации](symbols-0313.md#sym-312291)

<a id="sym-312304"></a>

## UPVRecomputePointScaleSettings::GetDefaultRenderType

Plugins/Experimental/ProceduralVegetationEditor/Source/ProceduralVegetation/Private/Nodes/PVRecomputePointScaleSettings.h, строка 35 · function

```
TArray<EPVRenderType> UPVRecomputePointScaleSettings::GetDefaultRenderType() const
```

AST · строки 35–35

```
35 Возвращает TArray{ EPVRenderType::PointData }
```

<a id="sym-312305"></a>

## UPVRecomputePointScaleSettings::GetInputPinTypeIdentifier

Plugins/Experimental/ProceduralVegetationEditor/Source/ProceduralVegetation/Private/Nodes/PVRecomputePointScaleSettings.h, строка 39 · prototype

```
FPCGDataTypeIdentifier UPVRecomputePointScaleSettings::GetInputPinTypeIdentifier() const
```

[Разбор связанной реализации](symbols-0313.md#sym-312294)

<a id="sym-312306"></a>

## UPVRecomputePointScaleSettings::GetOutputPinTypeIdentifier

Plugins/Experimental/ProceduralVegetationEditor/Source/ProceduralVegetation/Private/Nodes/PVRecomputePointScaleSettings.h, строка 40 · prototype

```
FPCGDataTypeIdentifier UPVRecomputePointScaleSettings::GetOutputPinTypeIdentifier() const
```

[Разбор связанной реализации](symbols-0313.md#sym-312295)

<a id="sym-312307"></a>

## UPVRecomputePointScaleSettings::CreateElement

Plugins/Experimental/ProceduralVegetationEditor/Source/ProceduralVegetation/Private/Nodes/PVRecomputePointScaleSettings.h, строка 42 · prototype

```
FPCGElementPtr UPVRecomputePointScaleSettings::CreateElement() const
```

[Разбор связанной реализации](symbols-0313.md#sym-312296)

<a id="sym-312308"></a>

## FPVRecomputePointScaleElement::ExecuteInternal

Plugins/Experimental/ProceduralVegetationEditor/Source/ProceduralVegetation/Private/Nodes/PVRecomputePointScaleSettings.h, строка 70 · prototype

```
bool FPVRecomputePointScaleElement::ExecuteInternal(FPCGContext * InContext) const
```

[Разбор связанной реализации](symbols-0313.md#sym-312297)

<a id="sym-312309"></a>

## UPVRemoveBranchesSettings::GetNodeTitleColor

Plugins/Experimental/ProceduralVegetationEditor/Source/ProceduralVegetation/Private/Nodes/PVRemoveBranchesSettings.cpp, строка 15 · function

```
FLinearColor UPVRemoveBranchesSettings::GetNodeTitleColor() const
```

AST · строки 15–18

```
17 Возвращает PV::NodeColors::PostGrowthModifiers
```

<a id="sym-312310"></a>

## UPVRemoveBranchesSettings::GetCategoryOverride

Plugins/Experimental/ProceduralVegetationEditor/Source/ProceduralVegetation/Private/Nodes/PVRemoveBranchesSettings.cpp, строка 20 · function

```
FText UPVRemoveBranchesSettings::GetCategoryOverride() const
```

AST · строки 20–23

```
22 Возвращает PV::Categories::PostGrowthModifiers
```

<a id="sym-312311"></a>

## UPVRemoveBranchesSettings::GetDefaultNodeTitle

Plugins/Experimental/ProceduralVegetationEditor/Source/ProceduralVegetation/Private/Nodes/PVRemoveBranchesSettings.cpp, строка 26 · function

```
FText UPVRemoveBranchesSettings::GetDefaultNodeTitle() const
```

Возвращает результат LOCTEXT с аргументами "NodeTitle", "Remove Branches". Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 26–29

```
28 Возвращает LOCTEXT("NodeTitle", "Remove Branches")
```

<a id="sym-312312"></a>

## UPVRemoveBranchesSettings::GetNodeTooltipText

Plugins/Experimental/ProceduralVegetationEditor/Source/ProceduralVegetation/Private/Nodes/PVRemoveBranchesSettings.cpp, строка 31 · function

```
FText UPVRemoveBranchesSettings::GetNodeTooltipText() const
```

AST · строки 31–38

```
33 Возвращает LOCTEXT("NodeTooltip", "Remove branches that meet a criterion (length, radius, light, age, or generation)." "\n\n" "Filters out branches based on a single per-branch attribute. Use to mimic natural pruning (shade-pruning short or thin twigs), to simplify a plant for performance, or to clean up the silhouette." )
```

<a id="sym-312313"></a>

## UPVRemoveBranchesSettings::GetInputPinTypeIdentifier

Plugins/Experimental/ProceduralVegetationEditor/Source/ProceduralVegetation/Private/Nodes/PVRemoveBranchesSettings.cpp, строка 41 · function

```
FPCGDataTypeIdentifier UPVRemoveBranchesSettings::GetInputPinTypeIdentifier() const
```

AST · строки 41–44

```
43 Возвращает FPCGDataTypeIdentifier{ FPVDataTypeInfoGrowth::AsId() }
```

<a id="sym-312314"></a>

## UPVRemoveBranchesSettings::GetOutputPinTypeIdentifier

Plugins/Experimental/ProceduralVegetationEditor/Source/ProceduralVegetation/Private/Nodes/PVRemoveBranchesSettings.cpp, строка 46 · function

```
FPCGDataTypeIdentifier UPVRemoveBranchesSettings::GetOutputPinTypeIdentifier() const
```

AST · строки 46–49

```
48 Возвращает FPCGDataTypeIdentifier{ FPVDataTypeInfoGrowth::AsId() }
```

<a id="sym-312315"></a>

## UPVRemoveBranchesSettings::CreateElement

Plugins/Experimental/ProceduralVegetationEditor/Source/ProceduralVegetation/Private/Nodes/PVRemoveBranchesSettings.cpp, строка 51 · function

```
FPCGElementPtr UPVRemoveBranchesSettings::CreateElement() const
```

AST · строки 51–54

```
53 Возвращает MakeShared<FPVRemoveBranchesElement>()
```

<a id="sym-312316"></a>

## FPVRemoveBranchesElement::ExecuteInternal

Plugins/Experimental/ProceduralVegetationEditor/Source/ProceduralVegetation/Private/Nodes/PVRemoveBranchesSettings.cpp, строка 56 · function

```
bool FPVRemoveBranchesElement::ExecuteInternal(FPCGContext * InContext) const
```

AST · строки 56–86

```
58 Вызывает TRACE_CPUPROFILER_EVENT_SCOPE(FPVRemoveBranchesElement::Execute)
60 Вызывает check(InContext)
62 Объявляет — const UPVRemoveBranchesSettings* Settings = InContext->GetInputSettings<UPVRemoveBranchesSettings>();
63 Вызывает check(Settings)
65 Перебор — for (const FPCGTaggedData& Input : InContext->InputData.GetInputsByPin(PCGPinConstants::DefaultInputLabel))
67   Если (const UPVGrowthData* InputData = Cast<UPVGrowthData>(Input.Data))
69     Объявляет — FManagedArrayCollection OutCollection = InputData->GetCollection();
71     Объявляет — UPVGrowthData* OutManagedArrayCollectionData = FPCGContext::NewObject_AnyThread<UPVGrowthData>(InContext);
73     Вызывает FPVRemoveBranches::ApplyRemoveBranches(Settings->BranchRemoveBasis, Settings->Threshold, OutCollection)
75     Вызывает OutManagedArrayCollectionData->Initialize(MoveTemp(OutCollection))
76     Вызывает InContext->OutputData.TaggedData.Emplace(OutManagedArrayCollectionData)
78   Иначе
80     Вызывает PCGLog::InputOutput::LogInvalidInputDataError(InContext)
81     Возвращает true
85 Возвращает true
```

<a id="sym-312317"></a>

## UPVRemoveBranchesSettings::GetDefaultNodeName

Plugins/Experimental/ProceduralVegetationEditor/Source/ProceduralVegetation/Private/Nodes/PVRemoveBranchesSettings.h, строка 16 · function

```
FName UPVRemoveBranchesSettings::GetDefaultNodeName() const
```

AST · строки 16–16

```
16 Возвращает FName(TEXT("ProceduralVegetationRemoveBranches"))
```

<a id="sym-312318"></a>

## UPVRemoveBranchesSettings::GetDefaultNodeTitle

Plugins/Experimental/ProceduralVegetationEditor/Source/ProceduralVegetation/Private/Nodes/PVRemoveBranchesSettings.h, строка 17 · prototype

```
FText UPVRemoveBranchesSettings::GetDefaultNodeTitle() const
```

[Разбор связанной реализации](symbols-0313.md#sym-312311)

<a id="sym-312319"></a>

## UPVRemoveBranchesSettings::GetNodeTooltipText

Plugins/Experimental/ProceduralVegetationEditor/Source/ProceduralVegetation/Private/Nodes/PVRemoveBranchesSettings.h, строка 18 · prototype

```
FText UPVRemoveBranchesSettings::GetNodeTooltipText() const
```

[Разбор связанной реализации](symbols-0313.md#sym-312312)

<a id="sym-312320"></a>

## UPVRemoveBranchesSettings::GetNodeTitleColor

Plugins/Experimental/ProceduralVegetationEditor/Source/ProceduralVegetation/Private/Nodes/PVRemoveBranchesSettings.h, строка 19 · prototype

```
FLinearColor UPVRemoveBranchesSettings::GetNodeTitleColor() const
```

[Разбор связанной реализации](symbols-0313.md#sym-312309)

<a id="sym-312321"></a>

## UPVRemoveBranchesSettings::GetCategoryOverride

Plugins/Experimental/ProceduralVegetationEditor/Source/ProceduralVegetation/Private/Nodes/PVRemoveBranchesSettings.h, строка 20 · prototype

```
FText UPVRemoveBranchesSettings::GetCategoryOverride() const
```

[Разбор связанной реализации](symbols-0313.md#sym-312310)

<a id="sym-312322"></a>

## UPVRemoveBranchesSettings::GetDefaultRenderType

Plugins/Experimental/ProceduralVegetationEditor/Source/ProceduralVegetation/Private/Nodes/PVRemoveBranchesSettings.h, строка 22 · function

```
TArray<EPVRenderType> UPVRemoveBranchesSettings::GetDefaultRenderType() const
```

AST · строки 22–22

```
22 Возвращает TArray{ EPVRenderType::PointData }
```

<a id="sym-312323"></a>

## UPVRemoveBranchesSettings::GetInputPinTypeIdentifier

Plugins/Experimental/ProceduralVegetationEditor/Source/ProceduralVegetation/Private/Nodes/PVRemoveBranchesSettings.h, строка 26 · prototype

```
FPCGDataTypeIdentifier UPVRemoveBranchesSettings::GetInputPinTypeIdentifier() const
```

[Разбор связанной реализации](symbols-0313.md#sym-312313)

<a id="sym-312324"></a>

## UPVRemoveBranchesSettings::GetOutputPinTypeIdentifier

Plugins/Experimental/ProceduralVegetationEditor/Source/ProceduralVegetation/Private/Nodes/PVRemoveBranchesSettings.h, строка 27 · prototype

```
FPCGDataTypeIdentifier UPVRemoveBranchesSettings::GetOutputPinTypeIdentifier() const
```

[Разбор связанной реализации](symbols-0313.md#sym-312314)

<a id="sym-312325"></a>

## UPVRemoveBranchesSettings::CreateElement

Plugins/Experimental/ProceduralVegetationEditor/Source/ProceduralVegetation/Private/Nodes/PVRemoveBranchesSettings.h, строка 29 · prototype

```
FPCGElementPtr UPVRemoveBranchesSettings::CreateElement() const
```

[Разбор связанной реализации](symbols-0313.md#sym-312315)

<a id="sym-312326"></a>

## FPVRemoveBranchesElement::ExecuteInternal

Plugins/Experimental/ProceduralVegetationEditor/Source/ProceduralVegetation/Private/Nodes/PVRemoveBranchesSettings.h, строка 42 · prototype

```
bool FPVRemoveBranchesElement::ExecuteInternal(FPCGContext * InContext) const
```

[Разбор связанной реализации](symbols-0313.md#sym-312316)

<a id="sym-312327"></a>

## UPVRotateBranchesSettings::GetNodeTitleColor

Plugins/Experimental/ProceduralVegetationEditor/Source/ProceduralVegetation/Private/Nodes/PVRotateBranchesSettings.cpp, строка 14 · function

```
FLinearColor UPVRotateBranchesSettings::GetNodeTitleColor() const
```

AST · строки 14–17

```
16 Возвращает PV::NodeColors::PostGrowthModifiers
```

<a id="sym-312328"></a>

## UPVRotateBranchesSettings::GetCategoryOverride

Plugins/Experimental/ProceduralVegetationEditor/Source/ProceduralVegetation/Private/Nodes/PVRotateBranchesSettings.cpp, строка 19 · function

```
FText UPVRotateBranchesSettings::GetCategoryOverride() const
```

AST · строки 19–22

```
21 Возвращает PV::Categories::PostGrowthModifiers
```

<a id="sym-312329"></a>

## UPVRotateBranchesSettings::GetDefaultNodeTitle

Plugins/Experimental/ProceduralVegetationEditor/Source/ProceduralVegetation/Private/Nodes/PVRotateBranchesSettings.cpp, строка 25 · function

```
FText UPVRotateBranchesSettings::GetDefaultNodeTitle() const
```

Возвращает результат LOCTEXT с аргументами "NodeTitle", "RotateBranches". Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 25–28

```
27 Возвращает LOCTEXT("NodeTitle", "RotateBranches")
```

<a id="sym-312330"></a>

## UPVRotateBranchesSettings::GetNodeTooltipText

Plugins/Experimental/ProceduralVegetationEditor/Source/ProceduralVegetation/Private/Nodes/PVRotateBranchesSettings.cpp, строка 30 · function

```
FText UPVRotateBranchesSettings::GetNodeTooltipText() const
```

Возвращает результат LOCTEXT с аргументами "NodeTooltip", "Rotate branches around their parent's growth direction." "\n\n" "Rotates the axillary branches around the apical direction of its parent branch. Use to spread or twist branches independently of the original phyllotaxy. Combine ramp curves to vary the rotation along plant or branch length." . Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 30–37

```
32 Возвращает LOCTEXT("NodeTooltip", "Rotate branches around their parent's growth direction." "\n\n" "Rotates the axillary branches around the apical direction of its parent branch. Use to spread or twist branches independently of the original phyllotaxy. Combine ramp curves to vary the rotation along plant or branch length." )
```

<a id="sym-312331"></a>

## UPVRotateBranchesSettings::GetInputPinTypeIdentifier

Plugins/Experimental/ProceduralVegetationEditor/Source/ProceduralVegetation/Private/Nodes/PVRotateBranchesSettings.cpp, строка 40 · function

```
FPCGDataTypeIdentifier UPVRotateBranchesSettings::GetInputPinTypeIdentifier() const
```

AST · строки 40–43

```
42 Возвращает FPCGDataTypeIdentifier{ FPVDataTypeInfoGrowth::AsId() }
```

<a id="sym-312332"></a>

## UPVRotateBranchesSettings::GetOutputPinTypeIdentifier

Plugins/Experimental/ProceduralVegetationEditor/Source/ProceduralVegetation/Private/Nodes/PVRotateBranchesSettings.cpp, строка 45 · function

```
FPCGDataTypeIdentifier UPVRotateBranchesSettings::GetOutputPinTypeIdentifier() const
```

AST · строки 45–48

```
47 Возвращает FPCGDataTypeIdentifier{ FPVDataTypeInfoGrowth::AsId() }
```

<a id="sym-312333"></a>

## UPVRotateBranchesSettings::CreateElement

Plugins/Experimental/ProceduralVegetationEditor/Source/ProceduralVegetation/Private/Nodes/PVRotateBranchesSettings.cpp, строка 50 · function

```
FPCGElementPtr UPVRotateBranchesSettings::CreateElement() const
```

AST · строки 50–53

```
52 Возвращает MakeShared<FPVRotateBranchesElement>()
```

<a id="sym-312334"></a>

## FPVRotateBranchesElement::ExecuteInternal

Plugins/Experimental/ProceduralVegetationEditor/Source/ProceduralVegetation/Private/Nodes/PVRotateBranchesSettings.cpp, строка 55 · function

```
bool FPVRotateBranchesElement::ExecuteInternal(FPCGContext * InContext) const
```

AST · строки 55–85

```
57 Вызывает TRACE_CPUPROFILER_EVENT_SCOPE(FPVRotateBranchesElement::Execute)
59 Вызывает check(InContext)
61 Объявляет — const UPVRotateBranchesSettings* Settings = InContext->GetInputSettings<UPVRotateBranchesSettings>();
62 Вызывает check(Settings)
64 Перебор — for (const FPCGTaggedData& Input : InContext->InputData.GetInputsByPin(PCGPinConstants::DefaultInputLabel))
66   Если (const UPVGrowthData* InputData = Cast<UPVGrowthData>(Input.Data))
68     Объявляет — FManagedArrayCollection OutCollection = InputData->GetCollection();
70     Объявляет — UPVGrowthData* OutManagedArrayCollectionData = FPCGContext::NewObject_AnyThread<UPVGrowthData>(InContext);
72     Вызывает FPVRotateBranches::ApplyRotateBranches(Settings->RotateBranchesParams, OutCollection)
74     Вызывает OutManagedArrayCollectionData->Initialize(MoveTemp(OutCollection))
75     Вызывает InContext->OutputData.TaggedData.Emplace(OutManagedArrayCollectionData)
77   Иначе
79     Вызывает PCGLog::InputOutput::LogInvalidInputDataError(InContext)
80     Возвращает true
84 Возвращает true
```

<a id="sym-312335"></a>

## UPVRotateBranchesSettings::GetDefaultNodeName

Plugins/Experimental/ProceduralVegetationEditor/Source/ProceduralVegetation/Private/Nodes/PVRotateBranchesSettings.h, строка 16 · function

```
FName UPVRotateBranchesSettings::GetDefaultNodeName() const
```

AST · строки 16–16

```
16 Возвращает FName(TEXT("ProceduralVegetationRotateBranches"))
```

<a id="sym-312336"></a>

## UPVRotateBranchesSettings::GetDefaultNodeTitle

Plugins/Experimental/ProceduralVegetationEditor/Source/ProceduralVegetation/Private/Nodes/PVRotateBranchesSettings.h, строка 17 · prototype

```
FText UPVRotateBranchesSettings::GetDefaultNodeTitle() const
```

[Разбор связанной реализации](symbols-0313.md#sym-312329)

<a id="sym-312337"></a>

## UPVRotateBranchesSettings::GetNodeTooltipText

Plugins/Experimental/ProceduralVegetationEditor/Source/ProceduralVegetation/Private/Nodes/PVRotateBranchesSettings.h, строка 18 · prototype

```
FText UPVRotateBranchesSettings::GetNodeTooltipText() const
```

[Разбор связанной реализации](symbols-0313.md#sym-312330)

<a id="sym-312338"></a>

## UPVRotateBranchesSettings::GetNodeTitleColor

Plugins/Experimental/ProceduralVegetationEditor/Source/ProceduralVegetation/Private/Nodes/PVRotateBranchesSettings.h, строка 19 · prototype

```
FLinearColor UPVRotateBranchesSettings::GetNodeTitleColor() const
```

[Разбор связанной реализации](symbols-0313.md#sym-312327)

<a id="sym-312339"></a>

## UPVRotateBranchesSettings::GetCategoryOverride

Plugins/Experimental/ProceduralVegetationEditor/Source/ProceduralVegetation/Private/Nodes/PVRotateBranchesSettings.h, строка 20 · prototype

```
FText UPVRotateBranchesSettings::GetCategoryOverride() const
```

[Разбор связанной реализации](symbols-0313.md#sym-312328)

<a id="sym-312340"></a>

## UPVRotateBranchesSettings::GetDefaultRenderType

Plugins/Experimental/ProceduralVegetationEditor/Source/ProceduralVegetation/Private/Nodes/PVRotateBranchesSettings.h, строка 22 · function

```
TArray<EPVRenderType> UPVRotateBranchesSettings::GetDefaultRenderType() const
```

AST · строки 22–22

```
22 Возвращает TArray{ EPVRenderType::PointData }
```

<a id="sym-312341"></a>

## UPVRotateBranchesSettings::GetInputPinTypeIdentifier

Plugins/Experimental/ProceduralVegetationEditor/Source/ProceduralVegetation/Private/Nodes/PVRotateBranchesSettings.h, строка 26 · prototype

```
FPCGDataTypeIdentifier UPVRotateBranchesSettings::GetInputPinTypeIdentifier() const
```

[Разбор связанной реализации](symbols-0313.md#sym-312331)

<a id="sym-312342"></a>

## UPVRotateBranchesSettings::GetOutputPinTypeIdentifier

Plugins/Experimental/ProceduralVegetationEditor/Source/ProceduralVegetation/Private/Nodes/PVRotateBranchesSettings.h, строка 27 · prototype

```
FPCGDataTypeIdentifier UPVRotateBranchesSettings::GetOutputPinTypeIdentifier() const
```

[Разбор связанной реализации](symbols-0313.md#sym-312332)

<a id="sym-312343"></a>

## UPVRotateBranchesSettings::CreateElement

Plugins/Experimental/ProceduralVegetationEditor/Source/ProceduralVegetation/Private/Nodes/PVRotateBranchesSettings.h, строка 29 · prototype

```
FPCGElementPtr UPVRotateBranchesSettings::CreateElement() const
```

[Разбор связанной реализации](symbols-0313.md#sym-312333)

<a id="sym-312344"></a>

## FPVRotateBranchesElement::ExecuteInternal

Plugins/Experimental/ProceduralVegetationEditor/Source/ProceduralVegetation/Private/Nodes/PVRotateBranchesSettings.h, строка 39 · prototype

```
bool FPVRotateBranchesElement::ExecuteInternal(FPCGContext * InContext) const
```

[Разбор связанной реализации](symbols-0313.md#sym-312334)

<a id="sym-312345"></a>

## UPVSaveGrowerPresetSettings::GetNodeTitleColor

Plugins/Experimental/ProceduralVegetationEditor/Source/ProceduralVegetation/Private/Nodes/PVSaveGrowerPresetSettings.cpp, строка 20 · function

```
FLinearColor UPVSaveGrowerPresetSettings::GetNodeTitleColor() const
```

AST · строки 20–23

```
22 Возвращает PV::NodeColors::InputOutput
```

<a id="sym-312346"></a>

## UPVSaveGrowerPresetSettings::GetCategoryOverride

Plugins/Experimental/ProceduralVegetationEditor/Source/ProceduralVegetation/Private/Nodes/PVSaveGrowerPresetSettings.cpp, строка 25 · function

```
FText UPVSaveGrowerPresetSettings::GetCategoryOverride() const
```

AST · строки 25–28

```
27 Возвращает PV::Categories::InputOutput
```

<a id="sym-312347"></a>

## UPVSaveGrowerPresetSettings::GetDefaultNodeTitle

Plugins/Experimental/ProceduralVegetationEditor/Source/ProceduralVegetation/Private/Nodes/PVSaveGrowerPresetSettings.cpp, строка 31 · function

```
FText UPVSaveGrowerPresetSettings::GetDefaultNodeTitle() const
```

Возвращает результат LOCTEXT с аргументами "NodeTitle", "Save Grower Preset". Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 31–34

```
33 Возвращает LOCTEXT("NodeTitle", "Save Grower Preset")
```

<a id="sym-312348"></a>

## UPVSaveGrowerPresetSettings::GetNodeTooltipText

Plugins/Experimental/ProceduralVegetationEditor/Source/ProceduralVegetation/Private/Nodes/PVSaveGrowerPresetSettings.cpp, строка 36 · function

```
FText UPVSaveGrowerPresetSettings::GetNodeTooltipText() const
```

AST · строки 36–43

```
38 Возвращает LOCTEXT("NodeTooltip", "Save the current Grower's configuration as a reusable preset asset." "\n\n" "Captures the upstream Grower's fully-resolved parameters (including any Standalone Override nodes' contributions) and writes them to a ProceduralVegetationGrowerPreset asset on disk. Use to share configurations across graphs or to build a library of your authored plants." )
```

<a id="sym-312349"></a>

## UPVSaveGrowerPresetSettings::CreateElement

Plugins/Experimental/ProceduralVegetationEditor/Source/ProceduralVegetation/Private/Nodes/PVSaveGrowerPresetSettings.cpp, строка 46 · function

```
FPCGElementPtr UPVSaveGrowerPresetSettings::CreateElement() const
```

AST · строки 46–49

```
48 Возвращает MakeShared<FPVSaveGrowerPresetElement>()
```

<a id="sym-312350"></a>

## UPVSaveGrowerPresetSettings::InputPinProperties

Plugins/Experimental/ProceduralVegetationEditor/Source/ProceduralVegetation/Private/Nodes/PVSaveGrowerPresetSettings.cpp, строка 51 · function

```
TArray<FPCGPinProperties> UPVSaveGrowerPresetSettings::InputPinProperties() const
```

AST · строки 51–59

```
53 Объявляет — TArray<FPCGPinProperties> Properties;
55 Объявляет — FPCGPinProperties& Pin = Properties.Emplace_GetRef(GrowerParamsInputLabel, FPCGDataTypeIdentifier{ FPVDataTypeInfoGrowerParams::AsId() }, false, false);
56 Вызывает Pin.SetRequiredPin()
58 Возвращает Properties
```

<a id="sym-312351"></a>

## FPVSaveGrowerPresetElement::ExecuteInternal

Plugins/Experimental/ProceduralVegetationEditor/Source/ProceduralVegetation/Private/Nodes/PVSaveGrowerPresetSettings.cpp, строка 61 · function

```
bool FPVSaveGrowerPresetElement::ExecuteInternal(FPCGContext * InContext) const
```

AST · строки 61–108

```
63 Вызывает TRACE_CPUPROFILER_EVENT_SCOPE(FPVSaveGrowerPresetElement::Execute)
65 Вызывает check(InContext)
67 Ветка препроцессора — #if WITH_EDITOR
68   Объявляет — const UPVSaveGrowerPresetSettings* Settings = InContext->GetInputSettings<UPVSaveGrowerPresetSettings>();
69   Вызывает check(Settings)
71   Объявляет — const TArray<FPCGTaggedData> Inputs = InContext->InputData.GetInputsByPin(GrowerParamsInputLabel);
73   Если (Inputs.IsEmpty())
75     Возвращает true
78   Если (Inputs.Num() > 1)
80     Вызывает PCGLog::InputOutput::LogFirstInputOnlyWarning(GrowerParamsInputLabel, InContext)
83   Объявляет — const UPVGrowerParamsData* ParamsData = Cast<const UPVGrowerParamsData>(Inputs[0].Data);
85   Если (!ParamsData)
87     Вызывает PCGLog::InputOutput::LogTypedDataNotFoundWarning(EPCGDataType::Param, GrowerParamsInputLabel, InContext)
88     Возвращает true
91   Вызывает UPCGAssetExporterUtils::CreateAsset<UProceduralVegetationGrowerPreset>(Settings->ExportParams, [&ParamsData](const FString&, UObject* Asset) { if (UProceduralVegetationGrowerPreset* GrowerPreset = Cast<UProceduralVegetationGrowerPreset>(Asset)) { GrowerPreset->GrowthParams = ParamsData->Params; return true; } return false; }, InContext)
103   Ветка препроцессора — #else
104     Вызывает PCGLog::LogWarningOnGraph(LOCTEXT("CannotSaveInNonEditor", "Can't save a grower preset in a non-editor build."), InContext)
107 Возвращает true
```

<a id="sym-312352"></a>

## FPVSaveGrowerPresetElement::ExecuteInternal::__anonc49f1fb80202

Plugins/Experimental/ProceduralVegetationEditor/Source/ProceduralVegetation/Private/Nodes/PVSaveGrowerPresetSettings.cpp, строка 92 · function

```
FPVSaveGrowerPresetElement::ExecuteInternal::__anonc49f1fb80202(const FString&, UObject* Asset)
```

Лямбда AST · строки 92–101

```
91 Захват лямбды — [&ParamsData]
93 Если (UProceduralVegetationGrowerPreset* GrowerPreset = Cast<UProceduralVegetationGrowerPreset>(Asset))
95   Записывает в GrowerPreset->GrowthParams значение ParamsData->Params
96   Возвращает true
99 Возвращает false
```

<a id="sym-312353"></a>

## UPVSaveGrowerPresetSettings::GetDefaultNodeName

Plugins/Experimental/ProceduralVegetationEditor/Source/ProceduralVegetation/Private/Nodes/PVSaveGrowerPresetSettings.h, строка 16 · function

```
FName UPVSaveGrowerPresetSettings::GetDefaultNodeName() const
```

AST · строки 16–16

```
16 Возвращает FName(TEXT("SaveGrowerPreset"))
```

<a id="sym-312354"></a>

## UPVSaveGrowerPresetSettings::GetDefaultNodeTitle

Plugins/Experimental/ProceduralVegetationEditor/Source/ProceduralVegetation/Private/Nodes/PVSaveGrowerPresetSettings.h, строка 17 · prototype

```
FText UPVSaveGrowerPresetSettings::GetDefaultNodeTitle() const
```

[Разбор связанной реализации](symbols-0313.md#sym-312347)

<a id="sym-312355"></a>

## UPVSaveGrowerPresetSettings::GetNodeTooltipText

Plugins/Experimental/ProceduralVegetationEditor/Source/ProceduralVegetation/Private/Nodes/PVSaveGrowerPresetSettings.h, строка 18 · prototype

```
FText UPVSaveGrowerPresetSettings::GetNodeTooltipText() const
```

[Разбор связанной реализации](symbols-0313.md#sym-312348)

<a id="sym-312356"></a>

## UPVSaveGrowerPresetSettings::GetType

Plugins/Experimental/ProceduralVegetationEditor/Source/ProceduralVegetation/Private/Nodes/PVSaveGrowerPresetSettings.h, строка 19 · function

```
EPCGSettingsType UPVSaveGrowerPresetSettings::GetType() const
```

AST · строки 19–19

```
19 Возвращает EPCGSettingsType::InputOutput
```

<a id="sym-312357"></a>

## UPVSaveGrowerPresetSettings::GetNodeTitleColor

Plugins/Experimental/ProceduralVegetationEditor/Source/ProceduralVegetation/Private/Nodes/PVSaveGrowerPresetSettings.h, строка 20 · prototype

```
FLinearColor UPVSaveGrowerPresetSettings::GetNodeTitleColor() const
```

[Разбор связанной реализации](symbols-0313.md#sym-312345)

<a id="sym-312358"></a>

## UPVSaveGrowerPresetSettings::GetCategoryOverride

Plugins/Experimental/ProceduralVegetationEditor/Source/ProceduralVegetation/Private/Nodes/PVSaveGrowerPresetSettings.h, строка 21 · prototype

```
FText UPVSaveGrowerPresetSettings::GetCategoryOverride() const
```

[Разбор связанной реализации](symbols-0313.md#sym-312346)

<a id="sym-312359"></a>

## UPVSaveGrowerPresetSettings::CanCullTaskIfUnwired

Plugins/Experimental/ProceduralVegetationEditor/Source/ProceduralVegetation/Private/Nodes/PVSaveGrowerPresetSettings.h, строка 24 · function

```
bool UPVSaveGrowerPresetSettings::CanCullTaskIfUnwired() const
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 24–24

```
24 Возвращает false
```

<a id="sym-312360"></a>

## UPVSaveGrowerPresetSettings::InputPinProperties

Plugins/Experimental/ProceduralVegetationEditor/Source/ProceduralVegetation/Private/Nodes/PVSaveGrowerPresetSettings.h, строка 30 · prototype

```
TArray<FPCGPinProperties> UPVSaveGrowerPresetSettings::InputPinProperties() const
```

[Разбор связанной реализации](symbols-0313.md#sym-312350)

<a id="sym-312361"></a>

## UPVSaveGrowerPresetSettings::OutputPinProperties

Plugins/Experimental/ProceduralVegetationEditor/Source/ProceduralVegetation/Private/Nodes/PVSaveGrowerPresetSettings.h, строка 31 · function

```
TArray<FPCGPinProperties> UPVSaveGrowerPresetSettings::OutputPinProperties() const
```

AST · строки 31–31

```
31 Возвращает {}
```

<a id="sym-312362"></a>

## UPVSaveGrowerPresetSettings::CreateElement

Plugins/Experimental/ProceduralVegetationEditor/Source/ProceduralVegetation/Private/Nodes/PVSaveGrowerPresetSettings.h, строка 32 · prototype

```
FPCGElementPtr UPVSaveGrowerPresetSettings::CreateElement() const
```

[Разбор связанной реализации](symbols-0313.md#sym-312349)

<a id="sym-312363"></a>

## FPVSaveGrowerPresetElement::CanExecuteOnlyOnMainThread

Plugins/Experimental/ProceduralVegetationEditor/Source/ProceduralVegetation/Private/Nodes/PVSaveGrowerPresetSettings.h, строка 38 · function

```
bool FPVSaveGrowerPresetElement::CanExecuteOnlyOnMainThread(FPCGContext * Context) const
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 38–38

```
38 Возвращает true
```

<a id="sym-312364"></a>

## FPVSaveGrowerPresetElement::ExecuteInternal

Plugins/Experimental/ProceduralVegetationEditor/Source/ProceduralVegetation/Private/Nodes/PVSaveGrowerPresetSettings.h, строка 41 · prototype

```
bool FPVSaveGrowerPresetElement::ExecuteInternal(FPCGContext * InContext) const
```

[Разбор связанной реализации](symbols-0313.md#sym-312351)

<a id="sym-312365"></a>

## UPVScaleSettings::GetNodeTitleColor

Plugins/Experimental/ProceduralVegetationEditor/Source/ProceduralVegetation/Private/Nodes/PVScaleSettings.cpp, строка 15 · function

```
FLinearColor UPVScaleSettings::GetNodeTitleColor() const
```

AST · строки 15–18

```
17 Возвращает PV::NodeColors::PostGrowthModifiers
```

<a id="sym-312366"></a>

## UPVScaleSettings::GetCategoryOverride

Plugins/Experimental/ProceduralVegetationEditor/Source/ProceduralVegetation/Private/Nodes/PVScaleSettings.cpp, строка 20 · function

```
FText UPVScaleSettings::GetCategoryOverride() const
```

AST · строки 20–23

```
22 Возвращает PV::Categories::PostGrowthModifiers
```

<a id="sym-312367"></a>

## UPVScaleSettings::GetDefaultNodeTitle

Plugins/Experimental/ProceduralVegetationEditor/Source/ProceduralVegetation/Private/Nodes/PVScaleSettings.cpp, строка 26 · function

```
FText UPVScaleSettings::GetDefaultNodeTitle() const
```

Возвращает результат LOCTEXT с аргументами "NodeTitle", "Scale". Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 26–29

```
28 Возвращает LOCTEXT("NodeTitle", "Scale")
```

<a id="sym-312368"></a>

## UPVScaleSettings::GetNodeTooltipText

Plugins/Experimental/ProceduralVegetationEditor/Source/ProceduralVegetation/Private/Nodes/PVScaleSettings.cpp, строка 31 · function

```
FText UPVScaleSettings::GetNodeTooltipText() const
```

Возвращает результат LOCTEXT с аргументами "NodeTooltip", "Uniformly scale a grown plant up or down." "\n\n" "Multiplies every point's position and scale attribute by a single factor." . Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 31–38

```
33 Возвращает LOCTEXT("NodeTooltip", "Uniformly scale a grown plant up or down." "\n\n" "Multiplies every point's position and scale attribute by a single factor." )
```

<a id="sym-312369"></a>

## UPVScaleSettings::GetInputPinTypeIdentifier

Plugins/Experimental/ProceduralVegetationEditor/Source/ProceduralVegetation/Private/Nodes/PVScaleSettings.cpp, строка 41 · function

```
FPCGDataTypeIdentifier UPVScaleSettings::GetInputPinTypeIdentifier() const
```

AST · строки 41–44

```
43 Возвращает FPCGDataTypeIdentifier{ FPVDataTypeInfoGrowth::AsId() }
```

<a id="sym-312370"></a>

## UPVScaleSettings::GetOutputPinTypeIdentifier

Plugins/Experimental/ProceduralVegetationEditor/Source/ProceduralVegetation/Private/Nodes/PVScaleSettings.cpp, строка 46 · function

```
FPCGDataTypeIdentifier UPVScaleSettings::GetOutputPinTypeIdentifier() const
```

AST · строки 46–49

```
48 Возвращает FPCGDataTypeIdentifier{ FPVDataTypeInfoGrowth::AsId() }
```

<a id="sym-312371"></a>

## UPVScaleSettings::CreateElement

Plugins/Experimental/ProceduralVegetationEditor/Source/ProceduralVegetation/Private/Nodes/PVScaleSettings.cpp, строка 51 · function

```
FPCGElementPtr UPVScaleSettings::CreateElement() const
```

AST · строки 51–54

```
53 Возвращает MakeShared<FPVScaleElement>()
```

<a id="sym-312372"></a>

## FPVScaleElement::ExecuteInternal

Plugins/Experimental/ProceduralVegetationEditor/Source/ProceduralVegetation/Private/Nodes/PVScaleSettings.cpp, строка 56 · function

```
bool FPVScaleElement::ExecuteInternal(FPCGContext * InContext) const
```

AST · строки 56–86

```
58 Вызывает TRACE_CPUPROFILER_EVENT_SCOPE(FPVScaleElement::Execute)
60 Вызывает check(InContext)
62 Объявляет — const UPVScaleSettings* Settings = InContext->GetInputSettings<UPVScaleSettings>();
63 Вызывает check(Settings)
65 Перебор — for (const FPCGTaggedData& Input : InContext->InputData.GetInputsByPin(PCGPinConstants::DefaultInputLabel))
67   Если (const UPVGrowthData* InputData = Cast<UPVGrowthData>(Input.Data))
69     Объявляет — FManagedArrayCollection OutCollection = InputData->GetCollection();
71     Объявляет — UPVGrowthData* OutManagedArrayCollectionData = FPCGContext::NewObject_AnyThread<UPVGrowthData>(InContext);
73     Вызывает FPVScale::ApplyScale(Settings->Scale, OutCollection)
75     Вызывает OutManagedArrayCollectionData->Initialize(MoveTemp(OutCollection))
76     Вызывает InContext->OutputData.TaggedData.Emplace(OutManagedArrayCollectionData)
78   Иначе
80     Вызывает PCGLog::InputOutput::LogInvalidInputDataError(InContext)
81     Возвращает true
85 Возвращает true
```

<a id="sym-312373"></a>

## UPVScaleSettings::GetDefaultNodeName

Plugins/Experimental/ProceduralVegetationEditor/Source/ProceduralVegetation/Private/Nodes/PVScaleSettings.h, строка 15 · function

```
FName UPVScaleSettings::GetDefaultNodeName() const
```

AST · строки 15–15

```
15 Возвращает FName(TEXT("ProceduralVegetationScale"))
```

<a id="sym-312374"></a>

## UPVScaleSettings::GetDefaultNodeTitle

Plugins/Experimental/ProceduralVegetationEditor/Source/ProceduralVegetation/Private/Nodes/PVScaleSettings.h, строка 16 · prototype

```
FText UPVScaleSettings::GetDefaultNodeTitle() const
```

[Разбор связанной реализации](symbols-0313.md#sym-312367)

<a id="sym-312375"></a>

## UPVScaleSettings::GetNodeTooltipText

Plugins/Experimental/ProceduralVegetationEditor/Source/ProceduralVegetation/Private/Nodes/PVScaleSettings.h, строка 17 · prototype

```
FText UPVScaleSettings::GetNodeTooltipText() const
```

[Разбор связанной реализации](symbols-0313.md#sym-312368)

<a id="sym-312376"></a>

## UPVScaleSettings::GetNodeTitleColor

Plugins/Experimental/ProceduralVegetationEditor/Source/ProceduralVegetation/Private/Nodes/PVScaleSettings.h, строка 18 · prototype

```
FLinearColor UPVScaleSettings::GetNodeTitleColor() const
```

[Разбор связанной реализации](symbols-0313.md#sym-312365)

<a id="sym-312377"></a>

## UPVScaleSettings::GetCategoryOverride

Plugins/Experimental/ProceduralVegetationEditor/Source/ProceduralVegetation/Private/Nodes/PVScaleSettings.h, строка 19 · prototype

```
FText UPVScaleSettings::GetCategoryOverride() const
```

[Разбор связанной реализации](symbols-0313.md#sym-312366)

<a id="sym-312378"></a>

## UPVScaleSettings::GetDefaultRenderType

Plugins/Experimental/ProceduralVegetationEditor/Source/ProceduralVegetation/Private/Nodes/PVScaleSettings.h, строка 21 · function

```
TArray<EPVRenderType> UPVScaleSettings::GetDefaultRenderType() const
```

AST · строки 21–21

```
21 Возвращает TArray{ EPVRenderType::PointData }
```

<a id="sym-312379"></a>

## UPVScaleSettings::GetInputPinTypeIdentifier

Plugins/Experimental/ProceduralVegetationEditor/Source/ProceduralVegetation/Private/Nodes/PVScaleSettings.h, строка 25 · prototype

```
FPCGDataTypeIdentifier UPVScaleSettings::GetInputPinTypeIdentifier() const
```

[Разбор связанной реализации](symbols-0313.md#sym-312369)

<a id="sym-312380"></a>

## UPVScaleSettings::GetOutputPinTypeIdentifier

Plugins/Experimental/ProceduralVegetationEditor/Source/ProceduralVegetation/Private/Nodes/PVScaleSettings.h, строка 26 · prototype

```
FPCGDataTypeIdentifier UPVScaleSettings::GetOutputPinTypeIdentifier() const
```

[Разбор связанной реализации](symbols-0313.md#sym-312370)

<a id="sym-312381"></a>

## UPVScaleSettings::CreateElement

Plugins/Experimental/ProceduralVegetationEditor/Source/ProceduralVegetation/Private/Nodes/PVScaleSettings.h, строка 28 · prototype

```
FPCGElementPtr UPVScaleSettings::CreateElement() const
```

[Разбор связанной реализации](symbols-0313.md#sym-312371)

<a id="sym-312382"></a>

## FPVScaleElement::ExecuteInternal

Plugins/Experimental/ProceduralVegetationEditor/Source/ProceduralVegetation/Private/Nodes/PVScaleSettings.h, строка 39 · prototype

```
bool FPVScaleElement::ExecuteInternal(FPCGContext * InContext) const
```

[Разбор связанной реализации](symbols-0313.md#sym-312372)

<a id="sym-312383"></a>

## UPVSeedGeneratorSettings::GetInputPinTypeIdentifier

Plugins/Experimental/ProceduralVegetationEditor/Source/ProceduralVegetation/Private/Nodes/PVSeedGeneratorSettings.cpp, строка 14 · function

```
FPCGDataTypeIdentifier UPVSeedGeneratorSettings::GetInputPinTypeIdentifier() const
```

AST · строки 14–17

```
16 Возвращает FPCGDataTypeIdentifier{ FPCGDataTypeInfoPoint::AsId() }
```

<a id="sym-312384"></a>

## UPVSeedGeneratorSettings::GetOutputPinTypeIdentifier

Plugins/Experimental/ProceduralVegetationEditor/Source/ProceduralVegetation/Private/Nodes/PVSeedGeneratorSettings.cpp, строка 19 · function

```
FPCGDataTypeIdentifier UPVSeedGeneratorSettings::GetOutputPinTypeIdentifier() const
```

AST · строки 19–22

```
21 Возвращает FPCGDataTypeIdentifier{ FPVDataTypeInfoGrowth::AsId() }
```

<a id="sym-312385"></a>

## UPVSeedGeneratorSettings::CreateElement

Plugins/Experimental/ProceduralVegetationEditor/Source/ProceduralVegetation/Private/Nodes/PVSeedGeneratorSettings.cpp, строка 24 · function

```
FPCGElementPtr UPVSeedGeneratorSettings::CreateElement() const
```

AST · строки 24–27

```
26 Возвращает MakeShared<FPVSeedGeneratorElement>()
```

<a id="sym-312386"></a>

## FPVSeedGeneratorElement::ExecuteInternal

Plugins/Experimental/ProceduralVegetationEditor/Source/ProceduralVegetation/Private/Nodes/PVSeedGeneratorSettings.cpp, строка 29 · function

```
bool FPVSeedGeneratorElement::ExecuteInternal(FPCGContext * InContext) const
```

AST · строки 29–56

```
31 Вызывает check(InContext)
33 Объявляет — const UPVSeedGeneratorSettings* Settings = InContext->GetInputSettings<UPVSeedGeneratorSettings>();
34 Вызывает check(Settings)
36 Перебор — for (const FPCGTaggedData& Input : InContext->InputData.GetInputsByPin(PCGPinConstants::DefaultInputLabel))
38   Если (const UPCGPointData* InputData = Cast<UPCGPointData>(Input.Data))
40     Объявляет — FManagedArrayCollection OutCollection;
41     Объявляет — UPVGrowthData* OutManagedArrayCollectionData = FPCGContext::NewObject_AnyThread<UPVGrowthData>(InContext);
43     Вызывает FPVConvertToSeedPointImplementation::FillCollection(OutCollection, Settings->Params, InputData)
45     Вызывает OutManagedArrayCollectionData->Initialize(MoveTemp(OutCollection))
46     Вызывает InContext->OutputData.TaggedData.Emplace(OutManagedArrayCollectionData)
48   Иначе
50     Вызывает PCGLog::InputOutput::LogInvalidInputDataError(InContext)
51     Возвращает true
55 Возвращает true
```

<a id="sym-312387"></a>

## UPVSeedGeneratorSettings::GetNodeTitleColor

Plugins/Experimental/ProceduralVegetationEditor/Source/ProceduralVegetation/Private/Nodes/PVSeedGeneratorSettings.cpp, строка 59 · function

```
FLinearColor UPVSeedGeneratorSettings::GetNodeTitleColor() const
```

AST · строки 59–62

```
61 Возвращает PV::NodeColors::Seed
```

<a id="sym-312388"></a>

## UPVSeedGeneratorSettings::GetCategoryOverride

Plugins/Experimental/ProceduralVegetationEditor/Source/ProceduralVegetation/Private/Nodes/PVSeedGeneratorSettings.cpp, строка 64 · function

```
FText UPVSeedGeneratorSettings::GetCategoryOverride() const
```

AST · строки 64–67

```
66 Возвращает PV::Categories::Seed
```

<a id="sym-312389"></a>

## UPVSeedGeneratorSettings::GetDefaultNodeName

Plugins/Experimental/ProceduralVegetationEditor/Source/ProceduralVegetation/Private/Nodes/PVSeedGeneratorSettings.h, строка 17 · function

```
FName UPVSeedGeneratorSettings::GetDefaultNodeName() const
```

AST · строки 17–17

```
17 Возвращает FName(TEXT("SeedGenerator"))
```

<a id="sym-312390"></a>

## UPVSeedGeneratorSettings::GetDefaultNodeTitle

Plugins/Experimental/ProceduralVegetationEditor/Source/ProceduralVegetation/Private/Nodes/PVSeedGeneratorSettings.h, строка 18 · function

```
FText UPVSeedGeneratorSettings::GetDefaultNodeTitle() const
```

Возвращает результат NSLOCTEXT с аргументами "UPVSeedGeneratorSettings", "NodeTitle", "Seed Generator". Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 18–18

```
18 Возвращает NSLOCTEXT("UPVSeedGeneratorSettings", "NodeTitle", "Seed Generator")
```

<a id="sym-312391"></a>

## UPVSeedGeneratorSettings::GetNodeTooltipText

Plugins/Experimental/ProceduralVegetationEditor/Source/ProceduralVegetation/Private/Nodes/PVSeedGeneratorSettings.h, строка 19 · function

```
FText UPVSeedGeneratorSettings::GetNodeTooltipText() const
```

Возвращает результат NSLOCTEXT с аргументами "UPVSeedGeneratorSettings", "NodeTooltip", "Convert PCG point data into Procedural Vegetation seed points.\n\n" "Takes PCG point data as input and produces seed points the Grower can consume. " "Each input point becomes one seed; per-seed parameters can bias the initial growth direction to avoid nearby seeds or the cluster center, producing more naturally spaced plant populations.". Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 19–25

```
21 Возвращает NSLOCTEXT("UPVSeedGeneratorSettings", "NodeTooltip", "Convert PCG point data into Procedural Vegetation seed points.\n\n" "Takes PCG point data as input and produces seed points the Grower can consume. " "Each input point becomes one seed; per-seed parameters can bias the initial growth direction to avoid nearby seeds or the cluster center, producing more naturally spaced plant populations.")
```

<a id="sym-312392"></a>

## UPVSeedGeneratorSettings::GetNodeTitleColor

Plugins/Experimental/ProceduralVegetationEditor/Source/ProceduralVegetation/Private/Nodes/PVSeedGeneratorSettings.h, строка 26 · prototype

```
FLinearColor UPVSeedGeneratorSettings::GetNodeTitleColor() const
```

[Разбор связанной реализации](symbols-0313.md#sym-312387)

<a id="sym-312393"></a>

## UPVSeedGeneratorSettings::GetCategoryOverride

Plugins/Experimental/ProceduralVegetationEditor/Source/ProceduralVegetation/Private/Nodes/PVSeedGeneratorSettings.h, строка 27 · prototype

```
FText UPVSeedGeneratorSettings::GetCategoryOverride() const
```

[Разбор связанной реализации](symbols-0313.md#sym-312388)

<a id="sym-312394"></a>

## UPVSeedGeneratorSettings::GetDefaultRenderType

Plugins/Experimental/ProceduralVegetationEditor/Source/ProceduralVegetation/Private/Nodes/PVSeedGeneratorSettings.h, строка 28 · function

```
TArray<EPVRenderType> UPVSeedGeneratorSettings::GetDefaultRenderType() const
```

AST · строки 28–28

```
28 Возвращает TArray{ EPVRenderType::Seed }
```

<a id="sym-312395"></a>

## UPVSeedGeneratorSettings::GetInputPinTypeIdentifier

Plugins/Experimental/ProceduralVegetationEditor/Source/ProceduralVegetation/Private/Nodes/PVSeedGeneratorSettings.h, строка 32 · prototype

```
FPCGDataTypeIdentifier UPVSeedGeneratorSettings::GetInputPinTypeIdentifier() const
```

[Разбор связанной реализации](symbols-0313.md#sym-312383)

<a id="sym-312396"></a>

## UPVSeedGeneratorSettings::GetOutputPinTypeIdentifier

Plugins/Experimental/ProceduralVegetationEditor/Source/ProceduralVegetation/Private/Nodes/PVSeedGeneratorSettings.h, строка 33 · prototype

```
FPCGDataTypeIdentifier UPVSeedGeneratorSettings::GetOutputPinTypeIdentifier() const
```

[Разбор связанной реализации](symbols-0313.md#sym-312384)

<a id="sym-312397"></a>

## UPVSeedGeneratorSettings::CreateElement

Plugins/Experimental/ProceduralVegetationEditor/Source/ProceduralVegetation/Private/Nodes/PVSeedGeneratorSettings.h, строка 35 · prototype

```
FPCGElementPtr UPVSeedGeneratorSettings::CreateElement() const
```

[Разбор связанной реализации](symbols-0313.md#sym-312385)

<a id="sym-312398"></a>

## FPVSeedGeneratorElement::ExecuteInternal

Plugins/Experimental/ProceduralVegetationEditor/Source/ProceduralVegetation/Private/Nodes/PVSeedGeneratorSettings.h, строка 45 · prototype

```
bool FPVSeedGeneratorElement::ExecuteInternal(FPCGContext * InContext) const
```

[Разбор связанной реализации](symbols-0313.md#sym-312386)

<a id="sym-312399"></a>

## UPVSimplifySettings::GetNodeTitleColor

Plugins/Experimental/ProceduralVegetationEditor/Source/ProceduralVegetation/Private/Nodes/PVSimplifySettings.cpp, строка 12 · function

```
FLinearColor UPVSimplifySettings::GetNodeTitleColor() const
```

AST · строки 12–15

```
14 Возвращает PV::NodeColors::PostGrowthModifiers
```

<a id="sym-312400"></a>

## UPVSimplifySettings::GetCategoryOverride

Plugins/Experimental/ProceduralVegetationEditor/Source/ProceduralVegetation/Private/Nodes/PVSimplifySettings.cpp, строка 17 · function

```
FText UPVSimplifySettings::GetCategoryOverride() const
```

AST · строки 17–20

```
19 Возвращает PV::Categories::PostGrowthModifiers
```

<a id="sym-312401"></a>

## UPVSimplifySettings::GetDefaultNodeTitle

Plugins/Experimental/ProceduralVegetationEditor/Source/ProceduralVegetation/Private/Nodes/PVSimplifySettings.cpp, строка 23 · function

```
FText UPVSimplifySettings::GetDefaultNodeTitle() const
```

Возвращает результат LOCTEXT с аргументами "NodeTitle", "Simplify". Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 23–26

```
25 Возвращает LOCTEXT("NodeTitle", "Simplify")
```

<a id="sym-312402"></a>

## UPVSimplifySettings::GetNodeTooltipText

Plugins/Experimental/ProceduralVegetationEditor/Source/ProceduralVegetation/Private/Nodes/PVSimplifySettings.cpp, строка 28 · function

```
FText UPVSimplifySettings::GetNodeTooltipText() const
```

Возвращает результат LOCTEXT с аргументами "NodeTooltip", "Simplify the plant skeleton by removing redundant points." "\n\n" "Reduces skeleton complexity by removing points that don't significantly contribute to the branch shape. Uses the Douglas-Peucker line simplification algorithm. Useful for performance optimization without changing the overall plant silhouette." . Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 28–35

```
30 Возвращает LOCTEXT("NodeTooltip", "Simplify the plant skeleton by removing redundant points." "\n\n" "Reduces skeleton complexity by removing points that don't significantly contribute to the branch shape. Uses the Douglas-Peucker line simplification algorithm. Useful for performance optimization without changing the overall plant silhouette." )
```

<a id="sym-312403"></a>

## UPVSimplifySettings::GetInputPinTypeIdentifier

Plugins/Experimental/ProceduralVegetationEditor/Source/ProceduralVegetation/Private/Nodes/PVSimplifySettings.cpp, строка 38 · function

```
FPCGDataTypeIdentifier UPVSimplifySettings::GetInputPinTypeIdentifier() const
```

AST · строки 38–41

```
40 Возвращает FPCGDataTypeIdentifier{ FPVDataTypeInfoGrowth::AsId() }
```

<a id="sym-312404"></a>

## UPVSimplifySettings::GetOutputPinTypeIdentifier

Plugins/Experimental/ProceduralVegetationEditor/Source/ProceduralVegetation/Private/Nodes/PVSimplifySettings.cpp, строка 43 · function

```
FPCGDataTypeIdentifier UPVSimplifySettings::GetOutputPinTypeIdentifier() const
```

AST · строки 43–46

```
45 Возвращает FPCGDataTypeIdentifier{ FPVDataTypeInfoGrowth::AsId() }
```

<a id="sym-312405"></a>

## UPVSimplifySettings::CreateElement

Plugins/Experimental/ProceduralVegetationEditor/Source/ProceduralVegetation/Private/Nodes/PVSimplifySettings.cpp, строка 48 · function

```
FPCGElementPtr UPVSimplifySettings::CreateElement() const
```

AST · строки 48–51

```
50 Возвращает MakeShared<FPVSimplifyElement>()
```

<a id="sym-312406"></a>

## FPVSimplifyElement::ExecuteInternal

Plugins/Experimental/ProceduralVegetationEditor/Source/ProceduralVegetation/Private/Nodes/PVSimplifySettings.cpp, строка 53 · function

```
bool FPVSimplifyElement::ExecuteInternal(FPCGContext * InContext) const
```

AST · строки 53–86

```
55 Вызывает TRACE_CPUPROFILER_EVENT_SCOPE(FPVSimplifyElement::Execute)
57 Вызывает check(InContext)
59 Объявляет — const UPVSimplifySettings* Settings = InContext->GetInputSettings<UPVSimplifySettings>();
60 Вызывает check(Settings)
62 Перебор — for (const FPCGTaggedData& Input : InContext->InputData.GetInputsByPin(PCGPinConstants::DefaultInputLabel))
64   Если (const UPVGrowthData* InputData = Cast<UPVGrowthData>(Input.Data))
66     Объявляет — FManagedArrayCollection OutCollection = InputData->GetCollection();
68     Объявляет — UPVGrowthData* OutManagedArrayCollectionData = FPCGContext::NewObject_AnyThread<UPVGrowthData>(InContext);
70     Если (Settings->Amount > 0.f)
72       Вызывает PV::SimplifyPlantSkeleton(OutCollection, Settings->Amount)
75     Вызывает OutManagedArrayCollectionData->Initialize(MoveTemp(OutCollection))
76     Вызывает InContext->OutputData.TaggedData.Emplace(OutManagedArrayCollectionData)
78   Иначе
80     Вызывает PCGLog::InputOutput::LogInvalidInputDataError(InContext)
81     Возвращает true
85 Возвращает true
```

<a id="sym-312407"></a>

## UPVSimplifySettings::GetDefaultNodeName

Plugins/Experimental/ProceduralVegetationEditor/Source/ProceduralVegetation/Private/Nodes/PVSimplifySettings.h, строка 15 · function

```
FName UPVSimplifySettings::GetDefaultNodeName() const
```

AST · строки 15–15

```
15 Возвращает FName(TEXT("ProceduralVegetationSimplify"))
```

<a id="sym-312408"></a>

## UPVSimplifySettings::GetDefaultNodeTitle

Plugins/Experimental/ProceduralVegetationEditor/Source/ProceduralVegetation/Private/Nodes/PVSimplifySettings.h, строка 16 · prototype

```
FText UPVSimplifySettings::GetDefaultNodeTitle() const
```

[Разбор связанной реализации](symbols-0313.md#sym-312401)

<a id="sym-312409"></a>

## UPVSimplifySettings::GetNodeTooltipText

Plugins/Experimental/ProceduralVegetationEditor/Source/ProceduralVegetation/Private/Nodes/PVSimplifySettings.h, строка 17 · prototype

```
FText UPVSimplifySettings::GetNodeTooltipText() const
```

[Разбор связанной реализации](symbols-0313.md#sym-312402)

<a id="sym-312410"></a>

## UPVSimplifySettings::GetNodeTitleColor

Plugins/Experimental/ProceduralVegetationEditor/Source/ProceduralVegetation/Private/Nodes/PVSimplifySettings.h, строка 18 · prototype

```
FLinearColor UPVSimplifySettings::GetNodeTitleColor() const
```

[Разбор связанной реализации](symbols-0313.md#sym-312399)

<a id="sym-312411"></a>

## UPVSimplifySettings::GetCategoryOverride

Plugins/Experimental/ProceduralVegetationEditor/Source/ProceduralVegetation/Private/Nodes/PVSimplifySettings.h, строка 19 · prototype

```
FText UPVSimplifySettings::GetCategoryOverride() const
```

[Разбор связанной реализации](symbols-0313.md#sym-312400)

<a id="sym-312412"></a>

## UPVSimplifySettings::GetDefaultRenderType

Plugins/Experimental/ProceduralVegetationEditor/Source/ProceduralVegetation/Private/Nodes/PVSimplifySettings.h, строка 21 · function

```
TArray<EPVRenderType> UPVSimplifySettings::GetDefaultRenderType() const
```

AST · строки 21–21

```
21 Возвращает TArray{ EPVRenderType::PointData }
```

<a id="sym-312413"></a>

## UPVSimplifySettings::GetInputPinTypeIdentifier

Plugins/Experimental/ProceduralVegetationEditor/Source/ProceduralVegetation/Private/Nodes/PVSimplifySettings.h, строка 25 · prototype

```
FPCGDataTypeIdentifier UPVSimplifySettings::GetInputPinTypeIdentifier() const
```

[Разбор связанной реализации](symbols-0313.md#sym-312403)

<a id="sym-312414"></a>

## UPVSimplifySettings::GetOutputPinTypeIdentifier

Plugins/Experimental/ProceduralVegetationEditor/Source/ProceduralVegetation/Private/Nodes/PVSimplifySettings.h, строка 26 · prototype

```
FPCGDataTypeIdentifier UPVSimplifySettings::GetOutputPinTypeIdentifier() const
```

[Разбор связанной реализации](symbols-0313.md#sym-312404)

<a id="sym-312415"></a>

## UPVSimplifySettings::CreateElement

Plugins/Experimental/ProceduralVegetationEditor/Source/ProceduralVegetation/Private/Nodes/PVSimplifySettings.h, строка 28 · prototype

```
FPCGElementPtr UPVSimplifySettings::CreateElement() const
```

[Разбор связанной реализации](symbols-0313.md#sym-312405)

<a id="sym-312416"></a>

## FPVSimplifyElement::ExecuteInternal

Plugins/Experimental/ProceduralVegetationEditor/Source/ProceduralVegetation/Private/Nodes/PVSimplifySettings.h, строка 38 · prototype

```
bool FPVSimplifyElement::ExecuteInternal(FPCGContext * InContext) const
```

[Разбор связанной реализации](symbols-0313.md#sym-312406)

<a id="sym-312417"></a>

## UPVSlopeSettings::GetNodeTitleColor

Plugins/Experimental/ProceduralVegetationEditor/Source/ProceduralVegetation/Private/Nodes/PVSlopeSettings.cpp, строка 15 · function

```
FLinearColor UPVSlopeSettings::GetNodeTitleColor() const
```

AST · строки 15–18

```
17 Возвращает PV::NodeColors::PostGrowthModifiers
```

<a id="sym-312418"></a>

## UPVSlopeSettings::GetCategoryOverride

Plugins/Experimental/ProceduralVegetationEditor/Source/ProceduralVegetation/Private/Nodes/PVSlopeSettings.cpp, строка 20 · function

```
FText UPVSlopeSettings::GetCategoryOverride() const
```

AST · строки 20–23

```
22 Возвращает PV::Categories::PostGrowthModifiers
```

<a id="sym-312419"></a>

## UPVSlopeSettings::GetDefaultNodeTitle

Plugins/Experimental/ProceduralVegetationEditor/Source/ProceduralVegetation/Private/Nodes/PVSlopeSettings.cpp, строка 26 · function

```
FText UPVSlopeSettings::GetDefaultNodeTitle() const
```

Возвращает результат LOCTEXT с аргументами "NodeTitle", "Slope". Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 26–29

```
28 Возвращает LOCTEXT("NodeTitle", "Slope")
```

<a id="sym-312420"></a>

## UPVSlopeSettings::GetNodeTooltipText

Plugins/Experimental/ProceduralVegetationEditor/Source/ProceduralVegetation/Private/Nodes/PVSlopeSettings.cpp, строка 31 · function

```
FText UPVSlopeSettings::GetNodeTooltipText() const
```

Возвращает результат LOCTEXT с аргументами "NodeTooltip", "Simulate vegetation growing on a slope." "\n\n" "Tilts a fully-grown plant to mimic real-world slope adaptation: the trunk starts growing perpendicular to the slope surface and gradually curves toward vertical as it gains height. Useful for placing vegetation on hillsides, cliffs, or any sloped terrain." . Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 31–38

```
33 Возвращает LOCTEXT("NodeTooltip", "Simulate vegetation growing on a slope." "\n\n" "Tilts a fully-grown plant to mimic real-world slope adaptation: the trunk starts growing perpendicular to the slope surface and gradually curves toward vertical as it gains height. Useful for placing vegetation on hillsides, cliffs, or any sloped terrain." )
```

<a id="sym-312421"></a>

## UPVSlopeSettings::GetInputPinTypeIdentifier

Plugins/Experimental/ProceduralVegetationEditor/Source/ProceduralVegetation/Private/Nodes/PVSlopeSettings.cpp, строка 41 · function

```
FPCGDataTypeIdentifier UPVSlopeSettings::GetInputPinTypeIdentifier() const
```

AST · строки 41–44

```
43 Возвращает FPCGDataTypeIdentifier{ FPVDataTypeInfoGrowth::AsId() }
```

<a id="sym-312422"></a>

## UPVSlopeSettings::GetOutputPinTypeIdentifier

Plugins/Experimental/ProceduralVegetationEditor/Source/ProceduralVegetation/Private/Nodes/PVSlopeSettings.cpp, строка 46 · function

```
FPCGDataTypeIdentifier UPVSlopeSettings::GetOutputPinTypeIdentifier() const
```

AST · строки 46–49

```
48 Возвращает FPCGDataTypeIdentifier{ FPVDataTypeInfoGrowth::AsId() }
```

<a id="sym-312423"></a>

## UPVSlopeSettings::CreateElement

Plugins/Experimental/ProceduralVegetationEditor/Source/ProceduralVegetation/Private/Nodes/PVSlopeSettings.cpp, строка 51 · function

```
FPCGElementPtr UPVSlopeSettings::CreateElement() const
```

AST · строки 51–54

```
53 Возвращает MakeShared<FPVSlopeElement>()
```

<a id="sym-312424"></a>

## FPVSlopeElement::ExecuteInternal

Plugins/Experimental/ProceduralVegetationEditor/Source/ProceduralVegetation/Private/Nodes/PVSlopeSettings.cpp, строка 56 · function

```
bool FPVSlopeElement::ExecuteInternal(FPCGContext * InContext) const
```

AST · строки 56–89

```
58 Вызывает TRACE_CPUPROFILER_EVENT_SCOPE(FPVSlopeElement::Execute)
60 Вызывает check(InContext)
62 Объявляет — const UPVSlopeSettings* Settings = InContext->GetInputSettings<UPVSlopeSettings>();
63 Вызывает check(Settings)
65 Перебор — for (const FPCGTaggedData& Input : InContext->InputData.GetInputsByPin(PCGPinConstants::DefaultInputLabel))
67   Если (const UPVGrowthData* InputData = Cast<UPVGrowthData>(Input.Data))
69     Объявляет — FManagedArrayCollection OutCollection = InputData->GetCollection();
71     Объявляет — UPVGrowthData* OutManagedArrayCollectionData = FPCGContext::NewObject_AnyThread<UPVGrowthData>(InContext);
73     Если (Settings->SlopeParams.SlopeAngle != 0.0f)
75       Вызывает FPVSlope::ApplySlope(Settings->SlopeParams, OutCollection)
78     Вызывает OutManagedArrayCollectionData->Initialize(MoveTemp(OutCollection))
79     Вызывает InContext->OutputData.TaggedData.Emplace(OutManagedArrayCollectionData)
81   Иначе
83     Вызывает PCGLog::InputOutput::LogInvalidInputDataError(InContext)
84     Возвращает true
88 Возвращает true
```

<a id="sym-312425"></a>

## UPVSlopeSettings::GetDefaultNodeName

Plugins/Experimental/ProceduralVegetationEditor/Source/ProceduralVegetation/Private/Nodes/PVSlopeSettings.h, строка 16 · function

```
FName UPVSlopeSettings::GetDefaultNodeName() const
```

AST · строки 16–16

```
16 Возвращает FName(TEXT("ProceduralVegetationSlope"))
```

<a id="sym-312426"></a>

## UPVSlopeSettings::GetDefaultNodeTitle

Plugins/Experimental/ProceduralVegetationEditor/Source/ProceduralVegetation/Private/Nodes/PVSlopeSettings.h, строка 17 · prototype

```
FText UPVSlopeSettings::GetDefaultNodeTitle() const
```

[Разбор связанной реализации](symbols-0313.md#sym-312419)

<a id="sym-312427"></a>

## UPVSlopeSettings::GetNodeTooltipText

Plugins/Experimental/ProceduralVegetationEditor/Source/ProceduralVegetation/Private/Nodes/PVSlopeSettings.h, строка 18 · prototype

```
FText UPVSlopeSettings::GetNodeTooltipText() const
```

[Разбор связанной реализации](symbols-0313.md#sym-312420)

<a id="sym-312428"></a>

## UPVSlopeSettings::GetNodeTitleColor

Plugins/Experimental/ProceduralVegetationEditor/Source/ProceduralVegetation/Private/Nodes/PVSlopeSettings.h, строка 19 · prototype

```
FLinearColor UPVSlopeSettings::GetNodeTitleColor() const
```

[Разбор связанной реализации](symbols-0313.md#sym-312417)

<a id="sym-312429"></a>

## UPVSlopeSettings::GetCategoryOverride

Plugins/Experimental/ProceduralVegetationEditor/Source/ProceduralVegetation/Private/Nodes/PVSlopeSettings.h, строка 20 · prototype

```
FText UPVSlopeSettings::GetCategoryOverride() const
```

[Разбор связанной реализации](symbols-0313.md#sym-312418)

<a id="sym-312430"></a>

## UPVSlopeSettings::GetDefaultRenderType

Plugins/Experimental/ProceduralVegetationEditor/Source/ProceduralVegetation/Private/Nodes/PVSlopeSettings.h, строка 22 · function

```
TArray<EPVRenderType> UPVSlopeSettings::GetDefaultRenderType() const
```

AST · строки 22–22

```
22 Возвращает TArray{ EPVRenderType::PointData }
```

<a id="sym-312431"></a>

## UPVSlopeSettings::GetInputPinTypeIdentifier

Plugins/Experimental/ProceduralVegetationEditor/Source/ProceduralVegetation/Private/Nodes/PVSlopeSettings.h, строка 26 · prototype

```
FPCGDataTypeIdentifier UPVSlopeSettings::GetInputPinTypeIdentifier() const
```

[Разбор связанной реализации](symbols-0313.md#sym-312421)

<a id="sym-312432"></a>

## UPVSlopeSettings::GetOutputPinTypeIdentifier

Plugins/Experimental/ProceduralVegetationEditor/Source/ProceduralVegetation/Private/Nodes/PVSlopeSettings.h, строка 27 · prototype

```
FPCGDataTypeIdentifier UPVSlopeSettings::GetOutputPinTypeIdentifier() const
```

[Разбор связанной реализации](symbols-0313.md#sym-312422)

<a id="sym-312433"></a>

## UPVSlopeSettings::CreateElement

Plugins/Experimental/ProceduralVegetationEditor/Source/ProceduralVegetation/Private/Nodes/PVSlopeSettings.h, строка 29 · prototype

```
FPCGElementPtr UPVSlopeSettings::CreateElement() const
```

[Разбор связанной реализации](symbols-0313.md#sym-312423)

<a id="sym-312434"></a>

## FPVSlopeElement::ExecuteInternal

Plugins/Experimental/ProceduralVegetationEditor/Source/ProceduralVegetation/Private/Nodes/PVSlopeSettings.h, строка 39 · prototype

```
bool FPVSlopeElement::ExecuteInternal(FPCGContext * InContext) const
```

[Разбор связанной реализации](symbols-0313.md#sym-312424)

<a id="sym-312435"></a>

## UPVSubgraphSettings::GetSubgraphInterface

Plugins/Experimental/ProceduralVegetationEditor/Source/ProceduralVegetation/Private/Nodes/PVSubgraphSettings.cpp, строка 18 · function

```
UPCGGraphInterface * UPVSubgraphSettings::GetSubgraphInterface() const
```

Выбирает возвращаемое выражение по условию SubgraphInstance. При истинном условии вычисляется SubgraphInstance->GraphInstance, при ложном — nullptr.

AST · строки 18–24

```
23 Возвращает SubgraphInstance ? SubgraphInstance->GraphInstance : nullptr
```

<a id="sym-312436"></a>

## FPVSubgraphElement::ExecuteInternal

Plugins/Experimental/ProceduralVegetationEditor/Source/ProceduralVegetation/Private/Nodes/PVSubgraphSettings.cpp, строка 26 · function

```
bool FPVSubgraphElement::ExecuteInternal(FPCGContext * InContext) const
```

AST · строки 26–52

```
28 Если (const UPVSubgraphSettings* Settings = InContext->GetInputSettings<UPVSubgraphSettings>())
30   Если (const UPCGGraph* Subgraph = Settings->GetSubgraph())
32     Объявляет — const UPCGGraph* CurrentGraph = nullptr;
33     Если (const FPCGStack* Stack = InContext->GetStack())
35       Записывает в CurrentGraph значение Stack->GetGraphForCurrentFrame()
37     Иначе
37       Если (InContext->ExecutionSource.Get())
39         Записывает в CurrentGraph значение InContext->ExecutionSource->GetExecutionState().GetGraph()
42     Если (CurrentGraph && (Subgraph == CurrentGraph || Subgraph->Contains(CurrentGraph)))
44       Вызывает PCGE_LOG_C(Warning, GraphAndLog, InContext, FText::Format(LOCTEXT("PVSubgraphCyclic", "Subgraph '{0}' forms a cyclic reference back to the current graph."), FText::FromString(Subgraph->GetName())))
51 Возвращает FPCGSubgraphElement::ExecuteInternal(InContext)
```

<a id="sym-312437"></a>

## FPVSubgraphElement::PostExecuteInternal

Plugins/Experimental/ProceduralVegetationEditor/Source/ProceduralVegetation/Private/Nodes/PVSubgraphSettings.cpp, строка 54 · function

```
void FPVSubgraphElement::PostExecuteInternal(FPCGContext * InContext) const
```

AST · строки 54–75

```
56 Вызывает FPCGSubgraphElement::PostExecuteInternal(InContext)
58 Ветка препроцессора — #if WITH_EDITORONLY_DATA
59   Объявляет — const UPVSubgraphSettings* Settings = InContext->GetInputSettings<UPVSubgraphSettings>();
60   Вызывает check(Settings)
62   Перебор — for (FPCGTaggedData& OutputData : InContext->OutputData.TaggedData)
64     Если (OutputData.Data && OutputData.Data.IsA<UPVData>())
66       Если (const UPVData* ProceduralVegetationData = Cast<UPVData>(OutputData.Data))
68         Объявляет — FPVDebugSettings DebugSettings = ProceduralVegetationData->GetDebugSettings();
69         Записывает в DebugSettings.VisualizationSettings значение Settings->GetDebugVisualizationSettings().VisualizationSettings
70         Вызывает ProceduralVegetationData->SetDebugSettings(MoveTemp(DebugSettings))
```

<a id="sym-312438"></a>

## UPVSubgraphSettings::GetNodeTitleColor

Plugins/Experimental/ProceduralVegetationEditor/Source/ProceduralVegetation/Private/Nodes/PVSubgraphSettings.cpp, строка 78 · function

```
FLinearColor UPVSubgraphSettings::GetNodeTitleColor() const
```

AST · строки 78–81

```
80 Возвращает PV::NodeColors::Subgraph
```

<a id="sym-312439"></a>

## UPVSubgraphSettings::PostEditChangeProperty

Plugins/Experimental/ProceduralVegetationEditor/Source/ProceduralVegetation/Private/Nodes/PVSubgraphSettings.cpp, строка 84 · function

```
void UPVSubgraphSettings::PostEditChangeProperty(struct FPropertyChangedEvent & PropertyChangedEvent)
```

AST · строки 84–93

```
86 Если (PropertyChangedEvent.Property && PropertyChangedEvent.Property->GetFName() == GET_MEMBER_NAME_CHECKED(UPVSubgraphSettings, SubgraphInstance))
89   Вызывает InitializeCachedOverridableParams(/*bReset=*/true)
92 Вызывает Super::PostEditChangeProperty(PropertyChangedEvent)
```

<a id="sym-312440"></a>

## UPVSubgraphSettings::GetChangeTypeForProperty

Plugins/Experimental/ProceduralVegetationEditor/Source/ProceduralVegetation/Private/Nodes/PVSubgraphSettings.cpp, строка 95 · function

```
EPCGChangeType UPVSubgraphSettings::GetChangeTypeForProperty(const FName & InPropertyName) const
```

AST · строки 95–107

```
97 Объявляет — EPCGChangeType ChangeType = Super::GetChangeTypeForProperty(InPropertyName);
101 Если ((InPropertyName == NAME_None) || (InPropertyName == GET_MEMBER_NAME_CHECKED(UPVSubgraphSettings, SubgraphInstance)))
103   Обновляет ChangeType операцией |= с EPCGChangeType::Structural
106 Возвращает ChangeType
```

<a id="sym-312441"></a>

## UPVSubgraphSettings::GetJumpTargetForDoubleClick

Plugins/Experimental/ProceduralVegetationEditor/Source/ProceduralVegetation/Private/Nodes/PVSubgraphSettings.cpp, строка 109 · function

```
UObject * UPVSubgraphSettings::GetJumpTargetForDoubleClick() const
```

AST · строки 109–118

```
111 Если (SubgraphInstance && SubgraphInstance->GetProceduralVegetationAsset() && SubgraphInstance->GetProceduralVegetationAsset()->GetGraph())
114   Возвращает SubgraphInstance->GetProceduralVegetationAsset()->GetGraph()
117 Возвращает nullptr
```

<a id="sym-312442"></a>

## UPVSubgraphSettings::UPVSubgraphSettings

Plugins/Experimental/ProceduralVegetationEditor/Source/ProceduralVegetation/Private/Nodes/PVSubgraphSettings.cpp, строка 122 · function

```
UPVSubgraphSettings::UPVSubgraphSettings(const FObjectInitializer & InObjectInitializer)
```

AST · строки 122–126

```
123 Инициализирует — : Super(InObjectInitializer)
125 Записывает в SubgraphInstance значение InObjectInitializer.CreateDefaultSubobject<UProceduralVegetationInstance>(this, TEXT("ProceduralVegetationSubgraphInstance"))
```

<a id="sym-312443"></a>

## UPVSubgraphSettings::SetCurrentRenderType

Plugins/Experimental/ProceduralVegetationEditor/Source/ProceduralVegetation/Private/Nodes/PVSubgraphSettings.cpp, строка 130 · function

```
void UPVSubgraphSettings::SetCurrentRenderType(TArray<EPVRenderType> InRenderTypes)
```

AST · строки 130–133

```
132 Записывает в Visualization.CurrentRenderType значение MoveTemp(InRenderTypes)
```

<a id="sym-312444"></a>

## UPVSubgraphSettings::CreateNode

Plugins/Experimental/ProceduralVegetationEditor/Source/ProceduralVegetation/Private/Nodes/PVSubgraphSettings.cpp, строка 136 · function

```
UPCGNode * UPVSubgraphSettings::CreateNode() const
```

AST · строки 136–139

```
138 Возвращает NewObject<UPCGSubgraphNode>()
```

<a id="sym-312445"></a>

## UPVSubgraphSettings::GetAdditionalTitleInformation

Plugins/Experimental/ProceduralVegetationEditor/Source/ProceduralVegetation/Private/Nodes/PVSubgraphSettings.cpp, строка 141 · function

```
FString UPVSubgraphSettings::GetAdditionalTitleInformation() const
```

AST · строки 141–164

```
143 Если (auto PVSubgraph = SubgraphInstance ? SubgraphInstance->GetProceduralVegetationAsset() : nullptr)
145   Объявляет — FString GraphName;
147   Если (PVSubgraph->GetGraph() && PVSubgraph->GetGraph()->GetGraph() && PVSubgraph->GetGraph()->GetGraph()->IsEmbeddedSubgraph())
151     Объявляет — UPCGGraph* SourceGraph = PVSubgraph->GetGraph()->GetGraph();
152     Записывает в GraphName значение SourceGraph->GetDisplayName().ToString()
154   Иначе
156     Записывает в GraphName значение PVSubgraph->GetName()
160   Возвращает FName::NameToDisplayString(GraphName, /*bIsBool=*/false)
163 Возвращает LOCTEXT("NodeTitleExtendedInvalidSubgraph", "Missing Subgraph").ToString()
```

<a id="sym-312446"></a>

## UPVSubgraphSettings::CreateElement

Plugins/Experimental/ProceduralVegetationEditor/Source/ProceduralVegetation/Private/Nodes/PVSubgraphSettings.cpp, строка 166 · function

```
FPCGElementPtr UPVSubgraphSettings::CreateElement() const
```

AST · строки 166–169

```
168 Возвращает MakeShared<FPVSubgraphElement>()
```

<a id="sym-312447"></a>

## UPVSubgraphSettings::OutputPinProperties

Plugins/Experimental/ProceduralVegetationEditor/Source/ProceduralVegetation/Private/Nodes/PVSubgraphSettings.cpp, строка 171 · function

```
TArray<FPCGPinProperties> UPVSubgraphSettings::OutputPinProperties() const
```

AST · строки 171–209

```
173 Объявляет — TArray<FPCGPinProperties> Properties = Super::OutputPinProperties();
175 Объявляет — const UPCGGraph* Subgraph = GetSubgraph();
176 Объявляет — const UPCGNode* OutputNode = Subgraph ? Subgraph->GetOutputNode() : nullptr;
177 Если (!OutputNode)
179   Возвращает Properties
182 Объявляет — const UPCGNode* OwningNode = Cast<const UPCGNode>(GetOuter());
189 Перебор — for (FPCGPinProperties& PinProperties : Properties)
191   Объявляет — const UPCGPin* InnerPin = OutputNode->GetInputPin(PinProperties.Label);
192   Если (!InnerPin || InnerPin->IsConnected())
194     Переходит к следующей итерации — continue;
199   Объявляет — const UPCGPin* OuterPin = OwningNode ? OwningNode->GetOutputPin(PinProperties.Label) : nullptr;
200   Если (OuterPin && OuterPin->IsConnected())
202     Переходит к следующей итерации — continue;
205   Записывает в PinProperties.bInvisiblePin значение true
208 Возвращает Properties
```

<a id="sym-312448"></a>

## UPVSubgraphSettings::GetCurrentPinTypesID

Plugins/Experimental/ProceduralVegetationEditor/Source/ProceduralVegetation/Private/Nodes/PVSubgraphSettings.cpp, строка 211 · function

```
FPCGDataTypeIdentifier UPVSubgraphSettings::GetCurrentPinTypesID(const UPCGPin * InPin) const
```

AST · строки 211–262

```
216 Объявляет — static thread_local TSet<const UPVSubgraphSettings*> SettingsBeingResolved;
218 Если (InPin && InPin->IsOutputPin() && !SettingsBeingResolved.Contains(this))
220   Объявляет — const UPCGGraph* Subgraph = GetSubgraph();
221   Объявляет — const UPCGNode* OutputNode = Subgraph ? Subgraph->GetOutputNode() : nullptr;
222   Объявляет — const UPCGPin* InnerPin = OutputNode ? OutputNode->GetInputPin(InPin->Properties.Label) : nullptr;
224   Если (InnerPin)
229     Вызывает SettingsBeingResolved.Add(this)
233     Объявляет — PCGSettingsHelpers::FPinTypeScopeHelper PinTypeHelper;
235     Объявляет — TArray<FPCGDataTypeIdentifier, TInlineAllocator<4>> UpstreamTypes;
236     Перебор — for (const UPCGEdge* Edge : InnerPin->Edges)
238       Если (const UPCGPin* UpstreamPin = (Edge && Edge->IsValid()) ? Edge->GetOtherPin(InnerPin) : nullptr)
240         Вызывает UpstreamTypes.AddUnique(PinTypeHelper.GetCurrentPinTypeID(UpstreamPin))
244     Вызывает SettingsBeingResolved.Remove(this)
246     Если (!UpstreamTypes.IsEmpty())
252       Объявляет — const FPCGDataTypeIdentifier InnerTypes = FPCGModule::GetConstDataTypeRegistry().GetIdentifiersUnion(UpstreamTypes);
253       Если (InnerTypes.IsValid())
255         Возвращает InnerTypes
261 Возвращает Super::GetCurrentPinTypesID(InPin)
```

<a id="sym-312449"></a>

## UPVSubgraphSettings::SetSubgraphInternal

Plugins/Experimental/ProceduralVegetationEditor/Source/ProceduralVegetation/Private/Nodes/PVSubgraphSettings.cpp, строка 264 · function

```
void UPVSubgraphSettings::SetSubgraphInternal(UPCGGraphInterface * InGraph)
```

AST · строки 264–309

```
266 Если (SubgraphInstance && SubgraphInstance->GraphInstance)
269   Объявляет — UPCGGraph* ResolvedGraph = InGraph ? InGraph->GetGraph() : nullptr;
271   Если (UProceduralVegetationGraph* ProceduralVegetationGraph = Cast<UProceduralVegetationGraph>(ResolvedGraph))
273     Если (ProceduralVegetationGraph->IsEmbeddedSubgraph())
275       Объявляет — UProceduralVegetation* ProceduralVegetation = NewObject<UProceduralVegetation>(this, NAME_None, RF_Transactional | RF_Public);
279       Если (ensure(ProceduralVegetation))
281         Вызывает ProceduralVegetation->SetGraph(ProceduralVegetationGraph)
282         Вызывает SubgraphInstance->SetProceduralVegetationAsset(ProceduralVegetation)
285     Иначе
288       Если (UProceduralVegetation* OuterAsset = ProceduralVegetationGraph->GetTypedOuter<UProceduralVegetation>())
290         Вызывает SubgraphInstance->SetProceduralVegetationAsset(OuterAsset)
294     Вызывает SubgraphInstance->GraphInstance->SetGraph(InGraph)
296   Иначе
298     Если (InGraph)
300       Вызывает UE_LOGF(LogProceduralVegetation, Warning, "Cannot assign '%ls' to a PV subgraph node: it does not resolve to a UProceduralVegetationGraph. Clearing the subgraph.", *InGraph->GetPathName())
305     Вызывает SubgraphInstance->SetProceduralVegetationAsset(nullptr)
306     Вызывает SubgraphInstance->GraphInstance->SetGraph(nullptr)
```

<a id="sym-312450"></a>

## UPVTrunkTextureSetupSettings::UPVTrunkTextureSetupSettings

Plugins/Experimental/ProceduralVegetationEditor/Source/ProceduralVegetation/Private/Nodes/PVTrunkTextureSetupSettings.cpp, строка 14 · function

```
UPVTrunkTextureSetupSettings::UPVTrunkTextureSetupSettings()
```

AST · строки 14–17

```
16 Записывает в TrunkTextureSetupParams.BakeTextureFolder.Path значение "/Game/ProceduralVegetation"
```

<a id="sym-312451"></a>

## UPVTrunkTextureSetupSettings::GetNodeTitleColor

Plugins/Experimental/ProceduralVegetationEditor/Source/ProceduralVegetation/Private/Nodes/PVTrunkTextureSetupSettings.cpp, строка 20 · function

```
FLinearColor UPVTrunkTextureSetupSettings::GetNodeTitleColor() const
```

AST · строки 20–23

```
22 Возвращает PV::NodeColors::InputOutput
```

<a id="sym-312452"></a>

## UPVTrunkTextureSetupSettings::GetCategoryOverride

Plugins/Experimental/ProceduralVegetationEditor/Source/ProceduralVegetation/Private/Nodes/PVTrunkTextureSetupSettings.cpp, строка 25 · function

```
FText UPVTrunkTextureSetupSettings::GetCategoryOverride() const
```

AST · строки 25–28

```
27 Возвращает PV::Categories::InputOutput
```

<a id="sym-312453"></a>

## RebuildTrimSheetPreservingBakedTextures

Plugins/Experimental/ProceduralVegetationEditor/Source/ProceduralVegetation/Private/Nodes/PVTrunkTextureSetupSettings.cpp, строка 38 · function

```
void RebuildTrimSheetPreservingBakedTextures(FPVTrunkTextureSetupParams & Params,FPVTrunkTextureSetupInfo & Info,const bool bBaked)
```

AST · строки 38–61

```
42 Объявляет — TMap<FString, TObjectPtr<UTexture>> BakedChannels;
43 Если (bBaked)
45   Записывает в BakedChannels значение Info.Channels
48 Вызывает FPVTrunkTextureSetupImplementation::CreateTrimSheetTexture(Params, Info)
50 Если (bBaked && !BakedChannels.IsEmpty())
52   Перебор — for (auto& Pair : BakedChannels)
54     Если (Pair.Value)
56       Вызывает Info.Channels.Add(Pair.Key, Pair.Value)
59   Вызывает FPVTrunkTextureSetupImplementation::SetupMaterial(Params.Material, Info)
```

<a id="sym-312454"></a>

## UPVTrunkTextureSetupSettings::PostEditChangeChainProperty

Plugins/Experimental/ProceduralVegetationEditor/Source/ProceduralVegetation/Private/Nodes/PVTrunkTextureSetupSettings.cpp, строка 63 · function

```
void UPVTrunkTextureSetupSettings::PostEditChangeChainProperty(struct FPropertyChangedChainEvent & PropertyChangedEvent)
```

AST · строки 63–135

```
65 Вызывает Super::PostEditChangeChainProperty(PropertyChangedEvent)
67 Если (!ensure(PropertyChangedEvent.PropertyChain.GetActiveNode()))
69   Завершает вызов без значения
72 Объявляет — auto Node = (PropertyChangedEvent.PropertyChain.GetActiveNode()->GetPrevNode());
74 Если (Node && Node->GetValue()->GetName() == GET_MEMBER_NAME_CHECKED(FPVTextureChannelParams, TextureFilePath))
76   Объявляет — int GenerationIndex = PropertyChangedEvent.GetArrayIndex(GET_MEMBER_NAME_CHECKED(FPVTrunkTextureSetupParams, Generations).ToString());
77   Объявляет — int ChannelIndex = PropertyChangedEvent.GetArrayIndex(GET_MEMBER_NAME_CHECKED(FPVTextureGenerationParams, Channels).ToString());
79   Вызывает TrunkTextureSetupParams.LoadGenerationChannelTexture(GenerationIndex, ChannelIndex)
82 Объявляет — const EPropertyChangeType::Type ChangeType = PropertyChangedEvent.ChangeType;
84 Если (ChangeType == EPropertyChangeType::ValueSet)
91   Объявляет — const FName ChangedPropName = PropertyChangedEvent.GetPropertyName();
92   Объявляет — const auto* PrevNode = PropertyChangedEvent.PropertyChain.GetActiveNode()->GetPrevNode();
93   Объявляет — const FName PrevNodeName = (PrevNode && PrevNode->GetValue()) ? FName(PrevNode->GetValue()->GetName()) : NAME_None;
95   Объявляет — const bool bBakeStatePreserved = ChangedPropName == GET_MEMBER_NAME_CHECKED(FPVTrunkTextureSetupParams, Mode) || ChangedPropName == GET_MEMBER_NAME_CHECKED(FPVTrunkTextureSetupParams, Material) || ChangedPropName == GET_MEMBER_NAME_CHECKED(FPVTrunkTextureSetupParams, AssetNamePrefix) || PrevNodeName == GET_MEMBER_NAME_CHECKED(FPVTrunkTextureSetupParams, BakeTextureFolder);
101   Если (!bBakeStatePreserved)
103     Вызывает FPVTrunkTextureSetupImplementation::CreateTrimSheetTexture(TrunkTextureSetupParams, TrunkTextureSetupInfo)
104     Записывает в bTexturesBaked значение false
105     Вызывает BakingErrors.Empty()
107   Иначе
107     Если (ChangedPropName == GET_MEMBER_NAME_CHECKED(FPVTrunkTextureSetupParams, Material))
114       Если (bTexturesBaked)
116         Вызывает RebuildTrimSheetPreservingBakedTextures(TrunkTextureSetupParams, TrunkTextureSetupInfo, true)
118       Иначе
118         Если (TrunkTextureSetupParams.Material)
120           Вызывает FPVTrunkTextureSetupImplementation::SetupMaterial(TrunkTextureSetupParams.Material, TrunkTextureSetupInfo)
124 Иначе
124   Если (ChangeType == EPropertyChangeType::ArrayRemove || ChangeType == EPropertyChangeType::ArrayAdd || ChangeType == EPropertyChangeType::ArrayClear || ChangeType == EPropertyChangeType::Duplicate)
131     Вызывает FPVTrunkTextureSetupImplementation::CreateTrimSheetTexture(TrunkTextureSetupParams, TrunkTextureSetupInfo)
132     Записывает в bTexturesBaked значение false
133     Вызывает BakingErrors.Empty()
```

<a id="sym-312455"></a>

## UPVTrunkTextureSetupSettings::PostLoad

Plugins/Experimental/ProceduralVegetationEditor/Source/ProceduralVegetation/Private/Nodes/PVTrunkTextureSetupSettings.cpp, строка 137 · function

```
void UPVTrunkTextureSetupSettings::PostLoad()
```

AST · строки 137–157

```
139 Вызывает Super::PostLoad()
141 Если (TrunkTextureSetupParams.Mode == EPVTrunkTextureSetupMode::TextureCreate && !bTexturesBaked)
143   Объявляет — int GenerationIndex = 0;
144   Перебор — for (auto Generation : TrunkTextureSetupParams.Generations)
146     Объявляет — int ChannelIndex = 0;
147     Перебор — for (auto Channel : Generation.Channels)
149       Вызывает TrunkTextureSetupParams.LoadGenerationChannelTexture(GenerationIndex, ChannelIndex)
150       Операция — ChannelIndex++
152     Операция — GenerationIndex++
155   Вызывает RebuildTrimSheetPreservingBakedTextures(TrunkTextureSetupParams, TrunkTextureSetupInfo, bTexturesBaked)
```

<a id="sym-312456"></a>

## UPVTrunkTextureSetupSettings::PostEditUndo

Plugins/Experimental/ProceduralVegetationEditor/Source/ProceduralVegetation/Private/Nodes/PVTrunkTextureSetupSettings.cpp, строка 159 · function

```
void UPVTrunkTextureSetupSettings::PostEditUndo()
```

AST · строки 159–166

```
161 Вызывает Super::PostEditUndo()
162 Если (TrunkTextureSetupParams.Mode == EPVTrunkTextureSetupMode::TextureCreate && !bTexturesBaked)
164   Вызывает RebuildTrimSheetPreservingBakedTextures(TrunkTextureSetupParams, TrunkTextureSetupInfo, bTexturesBaked)
```

<a id="sym-312457"></a>

## UPVTrunkTextureSetupSettings::InputPinProperties

Plugins/Experimental/ProceduralVegetationEditor/Source/ProceduralVegetation/Private/Nodes/PVTrunkTextureSetupSettings.cpp, строка 170 · function

```
TArray<FPCGPinProperties> UPVTrunkTextureSetupSettings::InputPinProperties() const
```

AST · строки 170–173

```
172 Возвращает TArray<FPCGPinProperties>()
```

<a id="sym-312458"></a>

## UPVTrunkTextureSetupSettings::CreateElement

Plugins/Experimental/ProceduralVegetationEditor/Source/ProceduralVegetation/Private/Nodes/PVTrunkTextureSetupSettings.cpp, строка 175 · function

```
FPCGElementPtr UPVTrunkTextureSetupSettings::CreateElement() const
```

AST · строки 175–178

```
177 Возвращает MakeShared<FPVTrunkTextureSetupElement>()
```

<a id="sym-312459"></a>

## UPVTrunkTextureSetupSettings::GetOutputPinTypeIdentifier

Plugins/Experimental/ProceduralVegetationEditor/Source/ProceduralVegetation/Private/Nodes/PVTrunkTextureSetupSettings.cpp, строка 180 · function

```
FPCGDataTypeIdentifier UPVTrunkTextureSetupSettings::GetOutputPinTypeIdentifier() const
```

AST · строки 180–183

```
182 Возвращает FPCGDataTypeIdentifier{ FPVDataTypeInfoTrunkTextureSetup::AsId() }
```

<a id="sym-312460"></a>

## UPVTrunkTextureSetupSettings::BakeTextures

Plugins/Experimental/ProceduralVegetationEditor/Source/ProceduralVegetation/Private/Nodes/PVTrunkTextureSetupSettings.cpp, строка 185 · function

```
void UPVTrunkTextureSetupSettings::BakeTextures()
```

AST · строки 185–215

```
187 Ветка препроцессора — #if WITH_EDITOR
188   Вызывает BakingErrors.Empty()
189   Перебор — for (auto& Channel : TrunkTextureSetupInfo.Channels)
191     Объявляет — FString Error;
192     Если (UTexture* ConvertedTexture = Cast<UTexture>(FPVTrunkTextureSetupImplementation::ConvertRenderTargetToTexture2D(Cast<UTextureRenderTarget2D>(Channel.Value), TrunkTextureSetupParams.BakeTextureFolder.Path, Error)))
195       Записывает в Channel.Value значение ConvertedTexture
198     Если (!Error.IsEmpty())
200       Записывает в Error значение Error.Replace(TEXT("Export Path"), TEXT("Bake Path"))
201       Обновляет BakingErrors операцией += с Error + "\n"
205   Если (BakingErrors.IsEmpty())
207     Вызывает FPVTrunkTextureSetupImplementation::SetupMaterial(TrunkTextureSetupParams.Material, TrunkTextureSetupInfo)
208     Записывает в bTexturesBaked значение true
209     Объявляет — FPropertyChangedEvent SettingsChangedEvent(nullptr);
210     Вызывает PostEditChangeProperty(SettingsChangedEvent)
212   Ветка препроцессора — #else
213     Вызывает UE_LOGF(LogTemp, Display, "Baking Textures is not supported")
```

<a id="sym-312461"></a>

## FPVTrunkTextureSetupElement::ExecuteInternal

Plugins/Experimental/ProceduralVegetationEditor/Source/ProceduralVegetation/Private/Nodes/PVTrunkTextureSetupSettings.cpp, строка 217 · function

```
bool FPVTrunkTextureSetupElement::ExecuteInternal(FPCGContext * InContext) const
```

AST · строки 217–405

```
219 Вызывает TRACE_CPUPROFILER_EVENT_SCOPE(FPVImporterElement::Execute)
221 Вызывает check(InContext)
223 Объявляет — const UPVTrunkTextureSetupSettings* Settings = InContext->GetInputSettings<UPVTrunkTextureSetupSettings>();
224 Вызывает check(Settings)
226 Объявляет — UPVTrunkTextureSetupData* OutTrunkTextureSetupData = FPCGContext::NewObject_AnyThread<UPVTrunkTextureSetupData>(InContext);
228 Записывает в OutTrunkTextureSetupData->TrunkTextureSetupInfo значение Settings->TrunkTextureSetupInfo
229 Вызывает InContext->OutputData.TaggedData.Emplace(OutTrunkTextureSetupData)
231 Объявляет — const EPVTrunkTextureSetupMode Mode = Settings->TrunkTextureSetupParams.Mode;
233 Если (Mode == EPVTrunkTextureSetupMode::TextureCreate)
235   Объявляет — const bool bIsBaked = Settings->GetTextureBaked();
236   Объявляет — const bool bNoGenerations = Settings->TrunkTextureSetupParams.Generations.IsEmpty();
238   Объявляет — bool bAnyGenerationHasNoChannels = false;
239   Перебор — for (const FPVTextureGenerationParams& Gen : Settings->TrunkTextureSetupParams.Generations)
241     Если (Gen.Channels.IsEmpty())
243       Записывает в bAnyGenerationHasNoChannels значение true
244       Выходит из ближайшего цикла или switch — break;
249   Если (!bIsBaked && bNoGenerations)
251     Вызывает PCGLog::LogWarningOnGraph(FText::FromString(TEXT("No generations added. Add at least one generation with channels to configure the texture layout.")), InContext)
254   Иначе
254     Если (!bIsBaked && bAnyGenerationHasNoChannels)
256       Вызывает PCGLog::LogWarningOnGraph(FText::FromString(TEXT("One or more generations have no channels. Add channels to all generations before baking.")), InContext)
258     Иначе
261       Объявляет — int GenerationIndex = 0;
262       Перебор — for (const FPVTextureGenerationParams& Generation : Settings->TrunkTextureSetupParams.Generations)
264         Если (!Generation.IsWidthRatioSame())
266           Вызывает PCGLog::LogWarningOnGraph(FText::FromString(FString::Printf(TEXT("Generation %i does not have the same width to height ratio for all channels. " "\nMake sure all channels in a generation have the same width height ratio."), GenerationIndex)), InContext)
269         Операция — ++GenerationIndex
272       Если (Settings->TrunkTextureSetupInfo.IsOverflowing())
274         Вызывает PCGLog::LogWarningOnGraph(FText::FromString(TEXT("Generations are not fitting in the texture, consider scaling down the XScale values in generation settings.")), InContext)
277       Если (!Settings->BakingErrors.IsEmpty())
279         Вызывает PCGLog::LogWarningOnGraph(FText::FromString(FString::Printf(TEXT("Texture baking errors: %s"), *Settings->BakingErrors)), InContext)
283       Если (!bIsBaked)
285         Вызывает PCGLog::LogWarningOnGraph(FText::FromString(TEXT("Textures have not been baked. Click 'Bake Textures' to generate and save them.")), InContext)
287       Иначе
289         Вызывает PCGLog::LogWarningOnGraph(FText::FromString(TEXT("Textures are baked. Switch to Texture Load mode to use the baked textures in the material.")), InContext)
294   Если (!Settings->TrunkTextureSetupParams.Material)
296     Вызывает PCGLog::LogWarningOnGraph(FText::FromString(TEXT("No material assigned. Assign a material so baked textures can be applied to it.")), InContext)
303   Иначе
303     Если (!Settings->TrunkTextureSetupInfo.Channels.IsEmpty())
305       Объявляет — TArray<FMaterialParameterInfo> TextureParamInfos;
306       Объявляет — TArray<FGuid> TextureParamGuids;
307       Вызывает Settings->TrunkTextureSetupParams.Material->GetAllTextureParameterInfo(TextureParamInfos, TextureParamGuids)
310       Объявляет — TSet<FString> CoveredChannelNames;
311       Перебор — for (const FMaterialParameterInfo& Info : TextureParamInfos)
313         Объявляет — const FString ParamName = Info.Name.ToString();
314         Объявляет — const EPVTextureChannel MappedChannel = FPVTrunkTextureSetupImplementation::GetTextureChannelFromString(ParamName);
315         Если (MappedChannel != EPVTextureChannel::Custom)
317           Вызывает CoveredChannelNames.Add(StaticEnum<EPVTextureChannel>()->GetNameStringByValue((int64)MappedChannel))
319         Иначе
322           Вызывает CoveredChannelNames.Add(ParamName)
326       Объявляет — TArray<FString> MissingChannels;
327       Перебор — for (const auto& Channel : Settings->TrunkTextureSetupInfo.Channels)
329         Если (!CoveredChannelNames.Contains(Channel.Key))
331           Вызывает MissingChannels.Add(Channel.Key)
335       Если (!MissingChannels.IsEmpty())
337         Вызывает PCGLog::LogWarningOnGraph(FText::FromString(FString::Printf( TEXT("Material '%s' has no texture parameters defined for the following channels: %s."), *Settings->TrunkTextureSetupParams.Material->GetName(), *FString::Join(MissingChannels, TEXT(", ")))), InContext)
347   Цикл — for (int32 GenIdx = 0; GenIdx < Settings->TrunkTextureSetupParams.Generations.Num(); ++GenIdx)
349     Объявляет — const FPVTextureGenerationParams& Gen = Settings->TrunkTextureSetupParams.Generations[GenIdx];
350     Цикл — for (int32 ChIdx = 0; ChIdx < Gen.Channels.Num(); ++ChIdx)
352       Объявляет — const FPVTextureChannelParams& Channel = Gen.Channels[ChIdx];
353       Объявляет — const FString& FilePath = Channel.TextureFilePath.FilePath;
354       Если (FilePath.IsEmpty())
356         Переходит к следующей итерации — continue;
361       Объявляет — TCHAR FoundInvalidChar = 0;
362       Перебор — for (const TCHAR Ch : FPaths::GetInvalidFileSystemChars())
364         Если (Ch == TEXT('/') || Ch == TEXT('\\') || Ch == TEXT(':'))
366           Переходит к следующей итерации — continue;
368         Если (FilePath.Contains(FString(1, &Ch)))
370           Записывает в FoundInvalidChar значение Ch
371           Выходит из ближайшего цикла или switch — break;
374       Если (FoundInvalidChar != 0)
376         Вызывает PCGLog::LogErrorOnGraph(FText::FromString(FString::Printf( TEXT("Generation %d, Channel '%s': texture file path contains an invalid character ('%c'). Remove it from the file name or folder path. Path: '%s'"), GenIdx, *Channel.GetChannelName(), FoundInvalidChar, *FilePath)), InContext)
380       Иначе
380         Если (!FPaths::ValidatePath(FilePath))
382           Вызывает PCGLog::LogErrorOnGraph(FText::FromString(FString::Printf( TEXT("Generation %d, Channel '%s': texture file path is not a valid path. Path: '%s'"), GenIdx, *Channel.GetChannelName(), *FilePath)), InContext)
386         Иначе
386           Если (!Channel.Texture)
388             Вызывает PCGLog::LogErrorOnGraph(FText::FromString(FString::Printf( TEXT("Generation %d, Channel '%s': texture file not found or could not be loaded. Path: '%s'"), GenIdx, *Channel.GetChannelName(), *FilePath)), InContext)
395 Иначе
395   Если (Mode == EPVTrunkTextureSetupMode::TextureLoad)
397     Если (!Settings->GetTextureBaked())
399       Вызывает PCGLog::LogErrorOnGraph(FText::FromString(FString::Printf(TEXT("No baked textures found at '%s'. Switch to Texture Create mode and bake the textures first."), *Settings->TrunkTextureSetupParams.BakeTextureFolder.Path)), InContext)
404 Возвращает true
```

<a id="sym-312462"></a>

## FPVExportParams::GetMeshClass

Plugins/Experimental/ProceduralVegetationEditor/Source/ProceduralVegetation/Private/Params/PVExportParams.cpp, строка 10 · function

```
UClass * FPVExportParams::GetMeshClass() const
```

AST · строки 10–13

```
12 Возвращает ExportMeshType == EPVExportMeshType::StaticMesh ? UStaticMesh::StaticClass() : USkeletalMesh::StaticClass()
```

<a id="sym-312463"></a>

## FPVExportParams::Validate

Plugins/Experimental/ProceduralVegetationEditor/Source/ProceduralVegetation/Private/Params/PVExportParams.cpp, строка 15 · function

```
bool FPVExportParams::Validate(FString & OutError) const
```

AST · строки 15–55

```
17 Объявляет — const FString& OutputPath = ContentBrowserFolder.Path;
19 Если (!PV::Utilities::ValidateAssetPathAndName(MeshName.ToString(), OutputPath, GetMeshClass(), OutError))
21   Возвращает false
24 Если (ExportMeshType == EPVExportMeshType::SkeletalMesh)
26   Если (!PV::Utilities::ValidateAssetPathAndName(GetOutputSkeletonName(), OutputPath, USkeleton::StaticClass(), OutError))
28     Возвращает false
32 Если (ReplacePolicy == EPVAssetReplacePolicy::Replace)
34   Объявляет — const TCHAR* ConflictingAssetError = TEXT("Create a Unique name for the output as another asset of different type {0} exists with same name {1}");
36   Объявляет — const FString MeshPackagePath = GetOutputMeshPackagePath();
37   Если (PV::Utilities::DoesConflictingPackageExist(MeshPackagePath, GetMeshClass()))
39     Записывает в OutError значение FString::Format(ConflictingAssetError, { *GetMeshClass()->GetName(), *MeshPackagePath })
40     Возвращает false
43   Если (ExportMeshType == EPVExportMeshType::SkeletalMesh)
45     Объявляет — const FString SkeletonPackagePath = GetOutputSkeletonPackagePath();
46     Если (PV::Utilities::DoesConflictingPackageExist(SkeletonPackagePath, USkeleton::StaticClass()))
48       Записывает в OutError значение FString::Format(ConflictingAssetError, { *USkeleton::StaticClass()->GetName(), *SkeletonPackagePath })
49       Возвращает false
54 Возвращает true
```

<a id="sym-312464"></a>

## PVTexture2DImporterVisualization::GetUVToWorldMatrix

Plugins/Experimental/ProceduralVegetationEditor/Source/ProceduralVegetation/Private/Params/PVImportTexture2DParams.h, строка 17 · function

```
FMatrix44f PVTexture2DImporterVisualization::GetUVToWorldMatrix()
```

AST · строки 17–26

```
20 Возвращает FMatrix44f( FPlane4f(0.f, Scale, 0.f, 0.f), FPlane4f(0.f, 0.f, -Scale, 0.f), FPlane4f(0.f, 0.f, 0.f, 0.f), FPlane4f(0.f, Offset.Y, Scale + Offset.Z, 1.f) )
```

<a id="sym-312465"></a>

## PVTexture2DImporterVisualization::GetWorldToUVMatrix

Plugins/Experimental/ProceduralVegetationEditor/Source/ProceduralVegetation/Private/Params/PVImportTexture2DParams.h, строка 28 · function

```
FMatrix44f PVTexture2DImporterVisualization::GetWorldToUVMatrix()
```

AST · строки 28–39

```
32 Объявляет — const float InvScale = 1.f / Scale;
33 Возвращает FMatrix44f( FPlane4f(0.f, 0.f, 0.f, 0.f), FPlane4f(InvScale, 0.f, 0.f, 0.f), FPlane4f(0.f, -InvScale, 0.f, 0.f), FPlane4f(-Offset.Y * InvScale, 1.f + Offset.Z * InvScale, 0.f, 1.f) )
```

<a id="sym-312466"></a>

## FPVTextureChannelParams::LoadTexture

Plugins/Experimental/ProceduralVegetationEditor/Source/ProceduralVegetation/Private/Params/PVTrunkTextureSetupParams.cpp, строка 10 · function

```
void FPVTextureChannelParams::LoadTexture()
```

AST · строки 10–44

```
14 Если (!FPaths::ValidatePath(TextureFilePath.FilePath))
16   Вызывает ResetTexture()
17   Завершает вызов без значения
19 Если (FPlatformFileManager::Get().GetPlatformFile().FileExists(* TextureFilePath.FilePath))
21   Если (UTexture2D* OriginalTexture = FImageUtils::ImportFileAsTexture2D(* TextureFilePath.FilePath))
23     Записывает в Texture значение Cast<UTexture>(OriginalTexture)
24     Вызывает Texture->UpdateResource()
26     Если (ensure(Texture->GetSurfaceWidth() > 0))
28       Записывает в WidthRatio значение Texture->GetSurfaceHeight() / (float) Texture->GetSurfaceWidth()
30     Иначе
32       Вызывает ResetTexture()
35   Иначе
37     Вызывает ResetTexture()
40 Иначе
42   Вызывает ResetTexture()
```

<a id="sym-312467"></a>

## FPVTextureChannelParams::ResetTexture

Plugins/Experimental/ProceduralVegetationEditor/Source/ProceduralVegetation/Private/Params/PVTrunkTextureSetupParams.cpp, строка 46 · function

```
void FPVTextureChannelParams::ResetTexture()
```

AST · строки 46–50

```
48 Записывает в Texture значение nullptr
49 Записывает в WidthRatio значение 1.0f
```

<a id="sym-312468"></a>

## FPVTextureChannelParams::GetChannelName

Plugins/Experimental/ProceduralVegetationEditor/Source/ProceduralVegetation/Private/Params/PVTrunkTextureSetupParams.cpp, строка 52 · function

```
FString FPVTextureChannelParams::GetChannelName() const
```

AST · строки 52–62

```
54 Если (EPVTextureChannel::Custom == Channel)
56   Возвращает ChannelName
58 Иначе
60   Возвращает StaticEnum<EPVTextureChannel>()->GetNameStringByValue((int64)Channel)
```

<a id="sym-312469"></a>

## FPVTextureGenerationParams::LoadChannelTexture

Plugins/Experimental/ProceduralVegetationEditor/Source/ProceduralVegetation/Private/Params/PVTrunkTextureSetupParams.cpp, строка 64 · function

```
void FPVTextureGenerationParams::LoadChannelTexture(int ChannelIndex)
```

AST · строки 64–71

```
66 Если (Channels.IsValidIndex(ChannelIndex))
68   Объявляет — FPVTextureChannelParams& Channel = Channels[ChannelIndex];
69   Вызывает Channel.LoadTexture()
```

<a id="sym-312470"></a>

## FPVTextureGenerationParams::GetChannelNames

Plugins/Experimental/ProceduralVegetationEditor/Source/ProceduralVegetation/Private/Params/PVTrunkTextureSetupParams.cpp, строка 73 · function

```
TArray<FString> FPVTextureGenerationParams::GetChannelNames()
```

AST · строки 73–82

```
75 Объявляет — TArray<FString> ChannelNames;
76 Перебор — for (const auto& Channel : Channels)
78   Вызывает ChannelNames.Add(Channel.GetChannelName())
81 Возвращает ChannelNames
```

<a id="sym-312471"></a>

## FPVTextureGenerationParams::GetChannel

Plugins/Experimental/ProceduralVegetationEditor/Source/ProceduralVegetation/Private/Params/PVTrunkTextureSetupParams.cpp, строка 84 · function

```
const FPVTextureChannelParams * FPVTextureGenerationParams::GetChannel(const FString & Name)
```

AST · строки 84–96

```
86 Объявляет — FPVTextureChannelParams* FoundChannel = nullptr;
87 Перебор — for (auto& Channel : Channels)
89   Если (Channel.GetChannelName() == Name)
91     Записывает в FoundChannel значение &Channel
95 Возвращает FoundChannel
```

<a id="sym-312472"></a>

## FPVTextureGenerationParams::GetWidthRatio

Plugins/Experimental/ProceduralVegetationEditor/Source/ProceduralVegetation/Private/Params/PVTrunkTextureSetupParams.cpp, строка 98 · function

```
float FPVTextureGenerationParams::GetWidthRatio() const
```

AST · строки 98–106

```
100 Если (Channels.IsValidIndex(0))
102   Возвращает Channels[0].WidthRatio
105 Возвращает 1.0
```

<a id="sym-312473"></a>

## FPVTextureGenerationParams::IsWidthRatioSame

Plugins/Experimental/ProceduralVegetationEditor/Source/ProceduralVegetation/Private/Params/PVTrunkTextureSetupParams.cpp, строка 108 · function

```
bool FPVTextureGenerationParams::IsWidthRatioSame() const
```

AST · строки 108–124

```
110 Если (!Channels.IsValidIndex(0))
112   Возвращает true
115 Объявляет — float PreviousWidthRatio = Channels[0].WidthRatio;
116 Цикл — for (int Channel = 1; Channel < Channels.Num(); ++Channel)
118   Если (!FMath::IsNearlyEqual(PreviousWidthRatio,Channels[Channel].WidthRatio))
120     Возвращает false
123 Возвращает true
```

<a id="sym-312474"></a>

## FPVTrunkTextureSetupParams::LoadGenerationChannelTexture

Plugins/Experimental/ProceduralVegetationEditor/Source/ProceduralVegetation/Private/Params/PVTrunkTextureSetupParams.cpp, строка 126 · function

```
void FPVTrunkTextureSetupParams::LoadGenerationChannelTexture(int GenerationIndex,int ChannelIndex)
```

AST · строки 126–133

```
128 Если (Generations.IsValidIndex(GenerationIndex))
130   Объявляет — FPVTextureGenerationParams& Generation = Generations[GenerationIndex];
131   Вызывает Generation.LoadChannelTexture(ChannelIndex)
```

<a id="sym-312475"></a>

## FPVTrunkTextureSetupParams::GetWidthRatio

Plugins/Experimental/ProceduralVegetationEditor/Source/ProceduralVegetation/Private/Params/PVTrunkTextureSetupParams.cpp, строка 135 · function

```
float FPVTrunkTextureSetupParams::GetWidthRatio(FPVTextureGenerationParams Generation) const
```

Возвращает результат Generation.GetWidthRatio без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 135–138

```
137 Возвращает Generation.GetWidthRatio()
```

<a id="sym-312476"></a>

## FPVTrunkTextureSetupParams::IsWidthRatioSame

Plugins/Experimental/ProceduralVegetationEditor/Source/ProceduralVegetation/Private/Params/PVTrunkTextureSetupParams.cpp, строка 140 · function

```
bool FPVTrunkTextureSetupParams::IsWidthRatioSame(FPVTextureGenerationParams Generation) const
```

Возвращает результат Generation.IsWidthRatioSame без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 140–143

```
142 Возвращает Generation.IsWidthRatioSame()
```

<a id="sym-312477"></a>

## UProceduralVegetationGraph::PostLoad

Plugins/Experimental/ProceduralVegetationEditor/Source/ProceduralVegetation/Private/ProceduralVegetation.cpp, строка 10 · function

```
void UProceduralVegetationGraph::PostLoad()
```

AST · строки 10–20

```
12 Вызывает Super::PostLoad()
14 Ветка препроцессора — #if WITH_EDITOR
15   Если (HasAllFlags(RF_Transactional) == false)
17     Вызывает SetFlags(RF_Transactional)
```

<a id="sym-312478"></a>

## UProceduralVegetation::CreateGraph

Plugins/Experimental/ProceduralVegetationEditor/Source/ProceduralVegetation/Private/ProceduralVegetation.cpp, строка 22 · function

```
void UProceduralVegetation::CreateGraph(const UProceduralVegetationGraph * InGraph)
```

AST · строки 22–36

```
27 Если (InGraph)
29   Записывает в Graph значение DuplicateObject(InGraph, this)
30   Вызывает Graph->SetFlags(RF_Public | RF_Transactional)
32 Иначе
34   Записывает в Graph значение NewObject<UProceduralVegetationGraph>(this, PV::DefaultGraphName, RF_Public | RF_Transactional)
```

<a id="sym-312479"></a>

## UProceduralVegetationInstance::UProceduralVegetationInstance

Plugins/Experimental/ProceduralVegetationEditor/Source/ProceduralVegetation/Private/ProceduralVegetation.cpp, строка 38 · function

```
UProceduralVegetationInstance::UProceduralVegetationInstance(const FObjectInitializer & InObjectInitializer)
```

AST · строки 38–42

```
39 Инициализирует — : Super(InObjectInitializer)
41 Записывает в GraphInstance значение InObjectInitializer.CreateDefaultSubobject<UProceduralVegetationGraphInstance>(this, TEXT("ProceduralVegetationGraphInstance"))
```

<a id="sym-312480"></a>

## UProceduralVegetationGraphInstance::PostEditChangeProperty

Plugins/Experimental/ProceduralVegetationEditor/Source/ProceduralVegetation/Private/ProceduralVegetation.cpp, строка 45 · function

```
void UProceduralVegetationGraphInstance::PostEditChangeProperty(FPropertyChangedEvent & PropertyChangedEvent)
```

AST · строки 45–53

```
47 Если (PropertyChangedEvent.Property && PropertyChangedEvent.Property->GetFName() == GET_MEMBER_NAME_CHECKED(UProceduralVegetationGraphInstance, ProceduralVegetation))
49   Вызывает SetGraph(ProceduralVegetation ? ProceduralVegetation->GetGraph() : nullptr)
52 Вызывает Super::PostEditChangeProperty(PropertyChangedEvent)
```

<a id="sym-312481"></a>

## UProceduralVegetationInstance::PostLoad

Plugins/Experimental/ProceduralVegetationEditor/Source/ProceduralVegetation/Private/ProceduralVegetation.cpp, строка 57 · function

```
void UProceduralVegetationInstance::PostLoad()
```

AST · строки 57–65

```
59 Вызывает Super::PostLoad()
61 Если (GraphInstance && GraphInstance->ProceduralVegetation)
63   Вызывает GraphInstance->SetGraph(GraphInstance->ProceduralVegetation->GetGraph())
```

<a id="sym-312482"></a>

## DEFINE_LOG_CATEGORY

Plugins/Experimental/ProceduralVegetationEditor/Source/ProceduralVegetation/Private/ProceduralVegetationModule.cpp, строка 8 · prototype

```
DEFINE_LOG_CATEGORY(LogProceduralVegetation)
```

[Одноимённые определения макроса](macros.md#macro-422)

<a id="sym-312483"></a>

## FProceduralVegetationModule::StartupModule

Plugins/Experimental/ProceduralVegetationEditor/Source/ProceduralVegetation/Private/ProceduralVegetationModule.cpp, строка 10 · function

```
void FProceduralVegetationModule::StartupModule()
```

AST · строки 10–15

```
12 Вызывает check(IPluginManager::Get().FindPlugin(TEXT("ProceduralVegetationEditor")))
13 Объявляет — FString PluginShaderDir = FPaths::Combine(IPluginManager::Get().FindPlugin(TEXT("ProceduralVegetationEditor"))->GetBaseDir(), TEXT("Shaders"));
14 Вызывает AddShaderSourceDirectoryMapping(TEXT("/Plugins/Experimental/ProceduralVegetationEditor"), PluginShaderDir)
```

<a id="sym-312484"></a>

## FProceduralVegetationModule::ShutdownModule

Plugins/Experimental/ProceduralVegetationEditor/Source/ProceduralVegetation/Private/ProceduralVegetationModule.cpp, строка 17 · function

```
void FProceduralVegetationModule::ShutdownModule()
```

AST · строки 17–19

```
18 Пустое тело функции.
```

<a id="sym-312485"></a>

## PVCarveTest::GenerateMockTreeDataAndRun

Plugins/Experimental/ProceduralVegetationEditor/Source/ProceduralVegetation/Private/Tests/Elements/PVCarveTest.cpp, строка 16 · function

```
TUniquePtr<FPCGContext> PVCarveTest::GenerateMockTreeDataAndRun(const FPVCarveParams & InCarveParams)
```

AST · строки 16–37

```
18 Объявляет — PCGTestsCommon::FTestData TestData;
19 Вызывает PCGTestsCommon::GenerateSettings<UPVCarveSettings>(TestData)
20 Объявляет — UPVCarveSettings* Settings = CastChecked<UPVCarveSettings>(TestData.Settings);
21 Записывает в Settings->CarveSettings значение InCarveParams
23 Объявляет — FPCGTaggedData& Inputs = TestData.InputData.TaggedData.Emplace_GetRef();
24 Записывает в Inputs.Pin значение PCGPinConstants::DefaultInputLabel
26 Объявляет — UPVGrowthData* PVGrowthData = NewObject<UPVGrowthData>();
27 Вызывает PVGrowthData->Initialize(MoveTemp(*PVMockTreeCollection::CreateCollection()))
28 Записывает в Inputs.Data значение PVGrowthData
30 Объявляет — FPCGElementPtr TestElement = TestData.Settings->GetElement();
32 Объявляет — TUniquePtr<FPCGContext> Context = TestData.InitializeTestContext();
34 Цикл с условием — while (!TestElement->Execute(Context.Get()))
36 Возвращает Context
```

<a id="sym-312486"></a>

## PV_CARVE_TEST

Plugins/Experimental/ProceduralVegetationEditor/Source/ProceduralVegetation/Private/Tests/Elements/PVCarveTest.cpp, строка 42 · function

```
PV_CARVE_TEST(Default)
```

AST · строки 42–64

```
44 Объявляет — FPVCarveParams CarveParams;
45 Записывает в CarveParams.Carve значение 0
47 Объявляет — TUniquePtr<FPCGContext> Context = PVCarveTest::GenerateMockTreeDataAndRun(CarveParams);
49 Объявляет — const TArray<FPCGTaggedData>& Outputs = Context->OutputData.TaggedData;
50 Вызывает UTEST_EQUAL("Output count", Outputs.Num(), 1)
52 Объявляет — const UPVGrowthData* OutPVGrowthData = Cast<UPVGrowthData>(Outputs[0].Data);
53 Вызывает UTEST_NOT_NULL("Output PVGrowthData", OutPVGrowthData)
55 Объявляет — const FManagedArrayCollection& Collection = OutPVGrowthData->GetCollection();
56 Объявляет — const PVMockTreeCollection::CompareResult Result = PVMockTreeCollection::Compare(Collection, true);
57 Если (Result != PVMockTreeCollection::CompareResult::Success)
59   Вызывает AddError(FString::Printf(TEXT("Collection does not contain mock tree data: %s"), PVMockTreeCollection::CompareResultToString(Result)))
60   Возвращает false
63 Возвращает true
```

<a id="sym-312487"></a>

## PV_CARVE_TEST

Plugins/Experimental/ProceduralVegetationEditor/Source/ProceduralVegetation/Private/Tests/Elements/PVCarveTest.cpp, строка 66 · function

```
PV_CARVE_TEST(DeepHierarchyCarve)
```

AST · строки 66–149

```
80 Объявляет — FPVBranchHierarchyDescription Hierarchy;
81 Записывает в Hierarchy.Points значение { FVector3f( 0.f, 0.f, 0.f), // P0 - trunk base FVector3f( 0.f, 0.f, 100.f), // P1 FVector3f( 0.f, 0.f, 200.f), // P2 - B1 junction FVector3f( 0.f, 0.f, 300.f), // P3 FVector3f( 0.f, 0.f, 400.f), // P4 - trunk tip FVector3f( 10.f, 0.f, 200.f), // P5 FVector3f( 20.f, 0.f, 200.f), // P6 - B2 junction FVector3f( 20.f, 0.f, 210.f), // P7 FVector3f( 20.f, 0.f, 220.f), // P8 - B3 junction FVector3f( 20.f, 0.f, 230.f), // P9 FVector3f( 20.f, 0.f, 240.f), // P10 }
94 Вызывает Hierarchy.PointsRadii.Init(1.0f, Hierarchy.Points.Num())
97 Объявляет — FPVBranchDescription& B0 = Hierarchy.Branches.AddDefaulted_GetRef();
98 Записывает в B0.BranchIndex значение 0
99 Записывает в B0.ParentBranchIndex значение INDEX_NONE
100 Записывает в B0.PointIndices значение {0, 1, 2, 3, 4}
101 Записывает в B0.ChildBranchIndices значение {1}
104 Объявляет — FPVBranchDescription& B1 = Hierarchy.Branches.AddDefaulted_GetRef();
105 Записывает в B1.BranchIndex значение 1
106 Записывает в B1.ParentBranchIndex значение 0
107 Записывает в B1.PointIndices значение {2, 5, 6}
108 Записывает в B1.ChildBranchIndices значение {2}
111 Объявляет — FPVBranchDescription& B2 = Hierarchy.Branches.AddDefaulted_GetRef();
112 Записывает в B2.BranchIndex значение 2
113 Записывает в B2.ParentBranchIndex значение 1
114 Записывает в B2.PointIndices значение {6, 7, 8}
115 Записывает в B2.ChildBranchIndices значение {3}
118 Объявляет — FPVBranchDescription& B3 = Hierarchy.Branches.AddDefaulted_GetRef();
119 Записывает в B3.BranchIndex значение 3
120 Записывает в B3.ParentBranchIndex значение 2
121 Записывает в B3.PointIndices значение {8, 9, 10}
122 Записывает в B3.ChildBranchIndices значение {}
124 Записывает в Hierarchy.RootBranchIndex значение 0
126 Объявляет — FManagedArrayCollection SourceCollection;
127 Объявляет — const bool bOk = PV::ImportHelper::GenerateGrowthDataFromBranchHierarchy(SourceCollection, Hierarchy);
128 Вызывает UTEST_TRUE("GenerateGrowthDataFromBranchHierarchy succeeded", bOk)
131 Объявляет — FManagedArrayCollection OutCollection = SourceCollection;
132 Вызывает FPVCarve::ApplyCarve(OutCollection, SourceCollection, ECarveBasis::LengthFromRoot, 0.75f)
134 Объявляет — const PV::Facades::FPointFacade OutPointFacade(OutCollection);
135 Объявляет — const PV::Facades::FBranchFacade OutBranchFacade(OutCollection);
138 Вызывает UTEST_EQUAL("Only trunk branch remains", OutBranchFacade.GetElementCount(), 1)
142 Цикл — for (int32 i = 0; i < OutPointFacade.GetElementCount(); ++i)
144   Объявляет — const FVector3f& Pos = OutPointFacade.GetPosition(i);
145   Вызывает UTEST_TRUE(FString::Printf(TEXT("Floating deep point at z=%.1f was not removed"), Pos.Z), Pos.Z < 200.0f)
148 Возвращает true
```

<a id="sym-312488"></a>

## PVSlopeTest::GenerateMockTreeDataAndRun

Plugins/Experimental/ProceduralVegetationEditor/Source/ProceduralVegetation/Private/Tests/Elements/PVSlopeTest.cpp, строка 14 · function

```
TUniquePtr<FPCGContext> PVSlopeTest::GenerateMockTreeDataAndRun(const FPVSlopeParams & InSlopeParams)
```

AST · строки 14–35

```
16 Объявляет — PCGTestsCommon::FTestData TestData;
17 Вызывает PCGTestsCommon::GenerateSettings<UPVSlopeSettings>(TestData)
18 Объявляет — UPVSlopeSettings* Settings = CastChecked<UPVSlopeSettings>(TestData.Settings);
19 Записывает в Settings->SlopeParams значение InSlopeParams
21 Объявляет — FPCGTaggedData& Inputs = TestData.InputData.TaggedData.Emplace_GetRef();
22 Записывает в Inputs.Pin значение PCGPinConstants::DefaultInputLabel
24 Объявляет — UPVGrowthData* PVGrowthData = NewObject<UPVGrowthData>();
25 Вызывает PVGrowthData->Initialize(MoveTemp(*PVMockTreeCollection::CreateCollection()))
26 Записывает в Inputs.Data значение PVGrowthData
28 Объявляет — FPCGElementPtr TestElement = TestData.Settings->GetElement();
30 Объявляет — TUniquePtr<FPCGContext> Context = TestData.InitializeTestContext();
32 Цикл с условием — while (!TestElement->Execute(Context.Get()))
34 Возвращает Context
```

<a id="sym-312489"></a>

## PVSlopeTest::CreateTranslatedMockTreeCollection

Plugins/Experimental/ProceduralVegetationEditor/Source/ProceduralVegetation/Private/Tests/Elements/PVSlopeTest.cpp, строка 39 · function

```
TSharedRef<FManagedArrayCollection> PVSlopeTest::CreateTranslatedMockTreeCollection(const FVector3f & Offset)
```

AST · строки 39–51

```
41 Объявляет — TSharedRef<FManagedArrayCollection> Collection = PVMockTreeCollection::CreateCollection();
43 Объявляет — PV::Facades::FPointFacade PointFacade(*Collection);
44 Объявляет — const int32 PointCount = PointFacade.GetElementCount();
45 Цикл — for (int32 i = 0; i < PointCount; ++i)
47   Вызывает PointFacade.SetPosition(i, PointFacade.GetPosition(i) + Offset)
50 Возвращает Collection
```

<a id="sym-312490"></a>

## PV_SLOPE_TEST

Plugins/Experimental/ProceduralVegetationEditor/Source/ProceduralVegetation/Private/Tests/Elements/PVSlopeTest.cpp, строка 56 · function

```
PV_SLOPE_TEST(Default)
```

AST · строки 56–80

```
58 Объявляет — FPVSlopeParams SlopeParams;
59 Записывает в SlopeParams.BendStrength значение 0
60 Записывает в SlopeParams.SlopeAngle значение 0
61 Записывает в SlopeParams.SlopeDirection значение 0
63 Объявляет — TUniquePtr<FPCGContext> Context = PVSlopeTest::GenerateMockTreeDataAndRun(SlopeParams);
65 Объявляет — const TArray<FPCGTaggedData>& Outputs = Context->OutputData.TaggedData;
66 Вызывает UTEST_EQUAL("Output count", Outputs.Num(), 1)
68 Объявляет — const UPVGrowthData* OutPVGrowthData = Cast<UPVGrowthData>(Outputs[0].Data);
69 Вызывает UTEST_NOT_NULL("Output PVGrowthData", OutPVGrowthData)
71 Объявляет — const FManagedArrayCollection& Collection = OutPVGrowthData->GetCollection();
72 Объявляет — const PVMockTreeCollection::CompareResult Result = PVMockTreeCollection::Compare(Collection, true);
73 Если (Result != PVMockTreeCollection::CompareResult::Success)
75   Вызывает AddError(FString::Printf(TEXT("Collection does not contain mock tree data: %s"), PVMockTreeCollection::CompareResultToString(Result)))
76   Возвращает false
79 Возвращает true
```

<a id="sym-312491"></a>

## PV_SLOPE_TEST

Plugins/Experimental/ProceduralVegetationEditor/Source/ProceduralVegetation/Private/Tests/Elements/PVSlopeTest.cpp, строка 82 · function

```
PV_SLOPE_TEST(Origin_NonZeroTrunk)
```

AST · строки 82–111

```
85 Объявляет — const FVector3f Offset(50.f, 60.f, 70.f);
87 Объявляет — FPVSlopeParams SlopeParams;
88 Записывает в SlopeParams.SlopeAngle значение 90.f
89 Записывает в SlopeParams.SlopeDirection значение 0.f
90 Записывает в SlopeParams.BendStrength значение 0.f
91 Записывает в SlopeParams.TrunkPivotPoint значение EPVSlopeTrunkPivotPoint::Origin
93 Объявляет — TSharedRef<FManagedArrayCollection> Collection = PVSlopeTest::CreateTranslatedMockTreeCollection(Offset);
94 Вызывает FPVSlope::ApplySlope(SlopeParams, *Collection)
97 Объявляет — const FQuat4f R(FVector3f::RightVector, FMath::DegreesToRadians(90.f));
99 Объявляет — const PV::Facades::FPointFacade PointFacade(*Collection);
100 Объявляет — const FVector3f ActualRoot = PointFacade.GetPosition(0);
101 Объявляет — const FVector3f ExpectedRoot = R.RotateVector(Offset);
102 Вызывает UTEST_TRUE("Trunk root rotated around origin", ActualRoot.Equals(ExpectedRoot, 1e-2f))
105 Объявляет — const FVector3f OriginalP1 = PVMockTree::Point1 + Offset;
106 Объявляет — const FVector3f ActualP1 = PointFacade.GetPosition(1);
107 Объявляет — const FVector3f ExpectedP1 = R.RotateVector(OriginalP1);
108 Вызывает UTEST_TRUE("Trunk second point rotated around origin", ActualP1.Equals(ExpectedP1, 1e-2f))
110 Возвращает true
```

<a id="sym-312492"></a>

## PV_SLOPE_TEST

Plugins/Experimental/ProceduralVegetationEditor/Source/ProceduralVegetation/Private/Tests/Elements/PVSlopeTest.cpp, строка 113 · function

```
PV_SLOPE_TEST(Trunk_NonZeroTrunk)
```

AST · строки 113–140

```
116 Объявляет — const FVector3f Offset(50.f, 60.f, 70.f);
118 Объявляет — FPVSlopeParams SlopeParams;
119 Записывает в SlopeParams.SlopeAngle значение 90.f
120 Записывает в SlopeParams.SlopeDirection значение 0.f
121 Записывает в SlopeParams.BendStrength значение 0.f
122 Записывает в SlopeParams.TrunkPivotPoint значение EPVSlopeTrunkPivotPoint::Trunk
124 Объявляет — TSharedRef<FManagedArrayCollection> Collection = PVSlopeTest::CreateTranslatedMockTreeCollection(Offset);
125 Вызывает FPVSlope::ApplySlope(SlopeParams, *Collection)
127 Объявляет — const FQuat4f R(FVector3f::RightVector, FMath::DegreesToRadians(90.f));
129 Объявляет — const PV::Facades::FPointFacade PointFacade(*Collection);
130 Объявляет — const FVector3f TrunkPosition = Offset;
131 Объявляет — const FVector3f ActualRoot = PointFacade.GetPosition(0);
132 Вызывает UTEST_TRUE("Trunk root unchanged with Trunk pivot", ActualRoot.Equals(TrunkPosition, 1e-2f))
134 Объявляет — const FVector3f OriginalP1 = PVMockTree::Point1 + Offset;
135 Объявляет — const FVector3f ActualP1 = PointFacade.GetPosition(1);
136 Объявляет — const FVector3f ExpectedP1 = TrunkPosition + R.RotateVector(OriginalP1 - TrunkPosition);
137 Вызывает UTEST_TRUE("Trunk second point rotated around trunk root", ActualP1.Equals(ExpectedP1, 1e-2f))
139 Возвращает true
```

<a id="sym-312493"></a>

## PV_ATTRIBUTES_TEST

Plugins/Experimental/ProceduralVegetationEditor/Source/ProceduralVegetation/Private/Tests/PVAttributesTests.cpp, строка 10 · function

```
PV_ATTRIBUTES_TEST(ComputeLengthFromRoot)
```

AST · строки 10–49

```
12 Объявляет — const TSharedRef<FManagedArrayCollection> Collection = PVMockTreeCollection::CreateCollection();
14 Объявляет — PV::FPointLengthFromRootAttributeConstView LengthFromRootAttribute = PV::FPointLengthFromRootAttribute::FindAttribute(*Collection);
15 Вызывает UTEST_TRUE("HasAttribute", LengthFromRootAttribute.IsValid())
16 Вызывает UTEST_TRUE("Has 12 elements", LengthFromRootAttribute.Num() >= 12)
18 Вызывает UTEST_NEARLY_EQUAL("Point0_LengthFromRoot", LengthFromRootAttribute[0], PVMockTree::Point0_LengthFromRoot, 0.01f)
19 Вызывает UTEST_NEARLY_EQUAL("Point1_LengthFromRoot", LengthFromRootAttribute[1], PVMockTree::Point1_LengthFromRoot, 0.01f)
20 Вызывает UTEST_NEARLY_EQUAL("Point2_LengthFromRoot", LengthFromRootAttribute[2], PVMockTree::Point2_LengthFromRoot, 0.01f)
21 Вызывает UTEST_NEARLY_EQUAL("Point3_LengthFromRoot", LengthFromRootAttribute[3], PVMockTree::Point3_LengthFromRoot, 0.01f)
22 Вызывает UTEST_NEARLY_EQUAL("Point4_LengthFromRoot", LengthFromRootAttribute[4], PVMockTree::Point4_LengthFromRoot, 0.01f)
23 Вызывает UTEST_NEARLY_EQUAL("Point5_LengthFromRoot", LengthFromRootAttribute[5], PVMockTree::Point5_LengthFromRoot, 0.01f)
24 Вызывает UTEST_NEARLY_EQUAL("Point6_LengthFromRoot", LengthFromRootAttribute[6], PVMockTree::Point6_LengthFromRoot, 0.01f)
25 Вызывает UTEST_NEARLY_EQUAL("Point7_LengthFromRoot", LengthFromRootAttribute[7], PVMockTree::Point7_LengthFromRoot, 0.01f)
26 Вызывает UTEST_NEARLY_EQUAL("Point8_LengthFromRoot", LengthFromRootAttribute[8], PVMockTree::Point8_LengthFromRoot, 0.01f)
27 Вызывает UTEST_NEARLY_EQUAL("Point9_LengthFromRoot", LengthFromRootAttribute[9], PVMockTree::Point9_LengthFromRoot, 0.01f)
28 Вызывает UTEST_NEARLY_EQUAL("Point10_LengthFromRoot", LengthFromRootAttribute[10], PVMockTree::Point10_LengthFromRoot, 0.01f)
29 Вызывает UTEST_NEARLY_EQUAL("Point11_LengthFromRoot", LengthFromRootAttribute[11], PVMockTree::Point11_LengthFromRoot, 0.01f)
31 Объявляет — const PV::FPointLengthFromSeedAttributeView LengthFromSeedAttribute = PV::FPointLengthFromSeedAttribute::FindAttribute(*Collection);
32 Вызывает UTEST_TRUE("HasAttribute", LengthFromSeedAttribute.IsValid())
33 Вызывает UTEST_TRUE("Has 12 elements", LengthFromSeedAttribute.Num() >= 12)
35 Вызывает UTEST_NEARLY_EQUAL("Point0_LengthFromRoot", LengthFromSeedAttribute[0], PVMockTree::Point0_LengthFromRoot, 0.01f)
36 Вызывает UTEST_NEARLY_EQUAL("Point1_LengthFromRoot", LengthFromSeedAttribute[1], PVMockTree::Point1_LengthFromRoot, 0.01f)
37 Вызывает UTEST_NEARLY_EQUAL("Point2_LengthFromRoot", LengthFromSeedAttribute[2], PVMockTree::Point2_LengthFromRoot, 0.01f)
38 Вызывает UTEST_NEARLY_EQUAL("Point3_LengthFromRoot", LengthFromSeedAttribute[3], PVMockTree::Point3_LengthFromRoot, 0.01f)
39 Вызывает UTEST_NEARLY_EQUAL("Point4_LengthFromRoot", LengthFromSeedAttribute[4], PVMockTree::Point4_LengthFromRoot, 0.01f)
40 Вызывает UTEST_NEARLY_EQUAL("Point5_LengthFromRoot", LengthFromSeedAttribute[5], PVMockTree::Point5_LengthFromRoot, 0.01f)
41 Вызывает UTEST_NEARLY_EQUAL("Point6_LengthFromRoot", LengthFromSeedAttribute[6], PVMockTree::Point6_LengthFromRoot, 0.01f)
42 Вызывает UTEST_NEARLY_EQUAL("Point7_LengthFromRoot", LengthFromSeedAttribute[7], PVMockTree::Point7_LengthFromRoot, 0.01f)
43 Вызывает UTEST_NEARLY_EQUAL("Point8_LengthFromRoot", LengthFromSeedAttribute[8], PVMockTree::Point8_LengthFromRoot, 0.01f)
44 Вызывает UTEST_NEARLY_EQUAL("Point9_LengthFromRoot", LengthFromSeedAttribute[9], PVMockTree::Point9_LengthFromRoot, 0.01f)
45 Вызывает UTEST_NEARLY_EQUAL("Point10_LengthFromRoot", LengthFromSeedAttribute[10], PVMockTree::Point10_LengthFromRoot, 0.01f)
46 Вызывает UTEST_NEARLY_EQUAL("Point11_LengthFromRoot", LengthFromSeedAttribute[11], PVMockTree::Point11_LengthFromRoot, 0.01f)
48 Возвращает true
```

<a id="sym-312494"></a>

## PV_ATTRIBUTES_TEST

Plugins/Experimental/ProceduralVegetationEditor/Source/ProceduralVegetation/Private/Tests/PVAttributesTests.cpp, строка 51 · function

```
PV_ATTRIBUTES_TEST(ComputeBudDevelopment)
```

AST · строки 51–190

```
53 Операция — struct FBudDevelopmentDataLayout { int32 Generation; int32 Age; int32 Branch_Age; int32 AgeSenescence; int32 Light_Senescence; int32 Relative_Age; bool operator==(const TArray<int32>& Other) const { return Other.Num() == 6 && Other[0] == Generation && Other[1] == Age && Other[2] == Branch_Age && Other[3] == AgeSenescence && Other[4] == Light_Senescence && Other[5] == Relative_Age; } }
74 Объявляет — const FBudDevelopmentDataLayout Point0_ExpectedBudDevelopment = { .Generation = 1, .Age = 6, .Branch_Age = 6, .AgeSenescence = 0, .Light_Senescence = 0, .Relative_Age = 6 };
82 Объявляет — const FBudDevelopmentDataLayout Point1_ExpectedBudDevelopment = { .Generation = 1, .Age = 5, .Branch_Age = 6, .AgeSenescence = 0, .Light_Senescence = 0, .Relative_Age = 5 };
90 Объявляет — const FBudDevelopmentDataLayout Point2_ExpectedBudDevelopment = { .Generation = 1, .Age = 4, .Branch_Age = 6, .AgeSenescence = 0, .Light_Senescence = 0, .Relative_Age = 4 };
98 Объявляет — const FBudDevelopmentDataLayout Point3_ExpectedBudDevelopment = { .Generation = 1, .Age = 3, .Branch_Age = 6, .AgeSenescence = 0, .Light_Senescence = 0, .Relative_Age = 3 };
106 Объявляет — const FBudDevelopmentDataLayout Point4_ExpectedBudDevelopment = { .Generation = 1, .Age = 2, .Branch_Age = 6, .AgeSenescence = 0, .Light_Senescence = 0, .Relative_Age = 2 };
114 Объявляет — const FBudDevelopmentDataLayout Point5_ExpectedBudDevelopment = { .Generation = 1, .Age = 1, .Branch_Age = 6, .AgeSenescence = 0, .Light_Senescence = 0, .Relative_Age = 1 };
122 Объявляет — const FBudDevelopmentDataLayout Point6_ExpectedBudDevelopment = { .Generation = 2, .Age = 1, .Branch_Age = 1, .AgeSenescence = 0, .Light_Senescence = 0, .Relative_Age = 1 };
130 Объявляет — const FBudDevelopmentDataLayout Point7_ExpectedBudDevelopment = { .Generation = 2, .Age = 3, .Branch_Age = 3, .AgeSenescence = 0, .Light_Senescence = 0, .Relative_Age = 3 };
138 Объявляет — const FBudDevelopmentDataLayout Point8_ExpectedBudDevelopment = { .Generation = 2, .Age = 2, .Branch_Age = 3, .AgeSenescence = 0, .Light_Senescence = 0, .Relative_Age = 2 };
146 Объявляет — const FBudDevelopmentDataLayout Point9_ExpectedBudDevelopment = { .Generation = 2, .Age = 1, .Branch_Age = 3, .AgeSenescence = 0, .Light_Senescence = 0, .Relative_Age = 1 };
154 Объявляет — const FBudDevelopmentDataLayout Point10_ExpectedBudDevelopment = { .Generation = 3, .Age = 2, .Branch_Age = 2, .AgeSenescence = 0, .Light_Senescence = 0, .Relative_Age = 2 };
162 Объявляет — const FBudDevelopmentDataLayout Point11_ExpectedBudDevelopment = { .Generation = 3, .Age = 1, .Branch_Age = 2, .AgeSenescence = 0, .Light_Senescence = 0, .Relative_Age = 1 };
171 Объявляет — const TSharedRef<FManagedArrayCollection> Collection = PVMockTreeCollection::CreateCollection();
172 Объявляет — const PV::FBudDevelopmentAttributeConstView BudDevelopmentAttribute = PV::FBudDevelopmentAttribute::FindAttribute(*Collection);
173 Вызывает UTEST_TRUE("HasAttribute", BudDevelopmentAttribute)
174 Вызывает UTEST_TRUE("Has 12 elements", BudDevelopmentAttribute.Num() >= 12)
176 Вызывает UTEST_TRUE("Point0_BudDevelopment", BudDevelopmentAttribute[0].Array == Point0_ExpectedBudDevelopment)
177 Вызывает UTEST_TRUE("Point1_BudDevelopment", BudDevelopmentAttribute[1].Array == Point1_ExpectedBudDevelopment)
178 Вызывает UTEST_TRUE("Point2_BudDevelopment", BudDevelopmentAttribute[2].Array == Point2_ExpectedBudDevelopment)
179 Вызывает UTEST_TRUE("Point3_BudDevelopment", BudDevelopmentAttribute[3].Array == Point3_ExpectedBudDevelopment)
180 Вызывает UTEST_TRUE("Point4_BudDevelopment", BudDevelopmentAttribute[4].Array == Point4_ExpectedBudDevelopment)
181 Вызывает UTEST_TRUE("Point5_BudDevelopment", BudDevelopmentAttribute[5].Array == Point5_ExpectedBudDevelopment)
182 Вызывает UTEST_TRUE("Point6_BudDevelopment", BudDevelopmentAttribute[6].Array == Point6_ExpectedBudDevelopment)
183 Вызывает UTEST_TRUE("Point7_BudDevelopment", BudDevelopmentAttribute[7].Array == Point7_ExpectedBudDevelopment)
184 Вызывает UTEST_TRUE("Point8_BudDevelopment", BudDevelopmentAttribute[8].Array == Point8_ExpectedBudDevelopment)
185 Вызывает UTEST_TRUE("Point9_BudDevelopment", BudDevelopmentAttribute[9].Array == Point9_ExpectedBudDevelopment)
186 Вызывает UTEST_TRUE("Point10_BudDevelopment", BudDevelopmentAttribute[10].Array == Point10_ExpectedBudDevelopment)
187 Вызывает UTEST_TRUE("Point11_BudDevelopment", BudDevelopmentAttribute[11].Array == Point11_ExpectedBudDevelopment)
189 Возвращает true
```

<a id="sym-312495"></a>

## PV_ATTRIBUTES_TEST::FBudDevelopmentDataLayout::operator ==

Plugins/Experimental/ProceduralVegetationEditor/Source/ProceduralVegetation/Private/Tests/PVAttributesTests.cpp, строка 62 · function

```
bool PV_ATTRIBUTES_TEST::FBudDevelopmentDataLayout::operator ==(const TArray<int32> & Other) const
```

AST · строки 62–71

```
64 Возвращает Other.Num() == 6 && Other[0] == Generation && Other[1] == Age && Other[2] == Branch_Age && Other[3] == AgeSenescence && Other[4] == Light_Senescence && Other[5] == Relative_Age
```

<a id="sym-312496"></a>

## PV_ATTRIBUTES_TEST

Plugins/Experimental/ProceduralVegetationEditor/Source/ProceduralVegetation/Private/Tests/PVAttributesTests.cpp, строка 192 · function

```
PV_ATTRIBUTES_TEST(ComputeGradients)
```

AST · строки 192–227

```
194 Объявляет — const float Point0_ExpectedPlantGradient = 1;
195 Объявляет — const float Point1_ExpectedPlantGradient = 0.8f;
196 Объявляет — const float Point2_ExpectedPlantGradient = 0.6f;
197 Объявляет — const float Point3_ExpectedPlantGradient = 0.4f;
198 Объявляет — const float Point4_ExpectedPlantGradient = 0.2f;
199 Объявляет — const float Point5_ExpectedPlantGradient = 0;
200 Объявляет — const float Point6_ExpectedPlantGradient = 0;
201 Объявляет — const float Point7_ExpectedPlantGradient = FMath::Lerp(Point2_ExpectedPlantGradient, 0.f, 1.f / 3);
202 Объявляет — const float Point8_ExpectedPlantGradient = FMath::Lerp(Point2_ExpectedPlantGradient, 0.f, 2.f / 3);
203 Объявляет — const float Point9_ExpectedPlantGradient = 0;
204 Объявляет — const float Point10_ExpectedPlantGradient = FMath::Lerp(Point8_ExpectedPlantGradient, 0.f, 1.f / 2);
205 Объявляет — const float Point11_ExpectedPlantGradient = 0;
207 Объявляет — const TSharedRef<FManagedArrayCollection> Collection = PVMockTreeCollection::CreateCollection();
209 Объявляет — const PV::FPointPlantGradientAttributeView PointPlantGradientAttribute = PV::FPointPlantGradientAttribute::FindAttribute(*Collection);
210 Вызывает UTEST_TRUE("HasAttribute", PointPlantGradientAttribute.IsValid())
211 Вызывает UTEST_TRUE("Has 12 elements", PointPlantGradientAttribute.Num() >= 12)
213 Вызывает UTEST_TRUE("Point0_ExpectedPlantGradient", FMath::IsNearlyEqual(PointPlantGradientAttribute[0], Point0_ExpectedPlantGradient, 0.01f))
214 Вызывает UTEST_TRUE("Point1_ExpectedPlantGradient", FMath::IsNearlyEqual(PointPlantGradientAttribute[1], Point1_ExpectedPlantGradient, 0.01f))
215 Вызывает UTEST_TRUE("Point2_ExpectedPlantGradient", FMath::IsNearlyEqual(PointPlantGradientAttribute[2], Point2_ExpectedPlantGradient, 0.01f))
216 Вызывает UTEST_TRUE("Point3_ExpectedPlantGradient", FMath::IsNearlyEqual(PointPlantGradientAttribute[3], Point3_ExpectedPlantGradient, 0.01f))
217 Вызывает UTEST_TRUE("Point4_ExpectedPlantGradient", FMath::IsNearlyEqual(PointPlantGradientAttribute[4], Point4_ExpectedPlantGradient, 0.01f))
218 Вызывает UTEST_TRUE("Point5_ExpectedPlantGradient", FMath::IsNearlyEqual(PointPlantGradientAttribute[5], Point5_ExpectedPlantGradient, 0.01f))
219 Вызывает UTEST_TRUE("Point6_ExpectedPlantGradient", FMath::IsNearlyEqual(PointPlantGradientAttribute[6], Point6_ExpectedPlantGradient, 0.01f))
220 Вызывает UTEST_TRUE("Point7_ExpectedPlantGradient", FMath::IsNearlyEqual(PointPlantGradientAttribute[7], Point7_ExpectedPlantGradient, 0.01f))
221 Вызывает UTEST_TRUE("Point8_ExpectedPlantGradient", FMath::IsNearlyEqual(PointPlantGradientAttribute[8], Point8_ExpectedPlantGradient, 0.01f))
222 Вызывает UTEST_TRUE("Point9_ExpectedPlantGradient", FMath::IsNearlyEqual(PointPlantGradientAttribute[9], Point9_ExpectedPlantGradient, 0.01f))
223 Вызывает UTEST_TRUE("Point10_ExpectedPlantGradient", FMath::IsNearlyEqual(PointPlantGradientAttribute[10], Point10_ExpectedPlantGradient, 0.01f))
224 Вызывает UTEST_TRUE("Point11_ExpectedPlantGradient", FMath::IsNearlyEqual(PointPlantGradientAttribute[11], Point11_ExpectedPlantGradient, 0.01f))
226 Возвращает true
```

<a id="sym-312497"></a>

## PV_ATTRIBUTES_TEST

Plugins/Experimental/ProceduralVegetationEditor/Source/ProceduralVegetation/Private/Tests/PVAttributesTests.cpp, строка 229 · function

```
PV_ATTRIBUTES_TEST(ComputeBudStatus)
```

AST · строки 229–435

```
231 Операция — struct FBudStatusDataLayout { int32 ApicalMeristem; int32 Codominant; int32 Axillary; int32 Seed; int32 Dormant; int32 Triggered; int32 NumTriggered; int32 Inactive; int32 BrokenTip; int32 Broken; bool operator==(const TArray<int32>& Other) const { return Other.Num() == 10 && ApicalMeristem == Other[0] && Codominant == Other[1] && Axillary == Other[2] && Seed == Other[3] && Dormant == Other[4] && Triggered == Other[5] && NumTriggered == Other[6] && Inactive == Other[7] && BrokenTip == Other[8] && Broken == Other[9]; } }
259 Объявляет — const FBudStatusDataLayout Point0_ExpectedBudStatus = { .ApicalMeristem = 0, .Codominant = 0, .Axillary = 1, .Seed = 1, .Dormant = 1, .Triggered = 0, .NumTriggered = 0, .Inactive = 1, .BrokenTip = 0, .Broken = 0, };
272 Объявляет — const FBudStatusDataLayout Point1_ExpectedBudStatus = { .ApicalMeristem = 0, .Codominant = 0, .Axillary = 0, .Seed = 0, .Dormant = 0, .Triggered = 1, .NumTriggered = 1, .Inactive = 1, .BrokenTip = 0, .Broken = 0, };
285 Объявляет — const FBudStatusDataLayout Point2_ExpectedBudStatus = { .ApicalMeristem = 0, .Codominant = 0, .Axillary = 1, .Seed = 0, .Dormant = 0, .Triggered = 1, .NumTriggered = 1, .Inactive = 1, .BrokenTip = 0, .Broken = 0, };
298 Объявляет — const FBudStatusDataLayout Point3_ExpectedBudStatus = { .ApicalMeristem = 0, .Codominant = 0, .Axillary = 1, .Seed = 0, .Dormant = 0, .Triggered = 1, .NumTriggered = 1, .Inactive = 1, .BrokenTip = 0, .Broken = 0, };
311 Объявляет — const FBudStatusDataLayout Point4_ExpectedBudStatus = { .ApicalMeristem = 0, .Codominant = 0, .Axillary = 0, .Seed = 0, .Dormant = 0, .Triggered = 1, .NumTriggered = 1, .Inactive = 1, .BrokenTip = 0, .Broken = 0, };
324 Объявляет — const FBudStatusDataLayout Point5_ExpectedBudStatus = { .ApicalMeristem = 1, .Codominant = 0, .Axillary = 0, .Seed = 0, .Dormant = 1, .Triggered = 0, .NumTriggered = 0, .Inactive = 0, .BrokenTip = 0, .Broken = 0, };
337 Объявляет — const FBudStatusDataLayout Point6_ExpectedBudStatus = { .ApicalMeristem = 1, .Codominant = 0, .Axillary = 0, .Seed = 0, .Dormant = 1, .Triggered = 0, .NumTriggered = 0, .Inactive = 0, .BrokenTip = 0, .Broken = 0, };
350 Объявляет — const FBudStatusDataLayout Point7_ExpectedBudStatus = { .ApicalMeristem = 0, .Codominant = 0, .Axillary = 0, .Seed = 0, .Dormant = 0, .Triggered = 1, .NumTriggered = 1, .Inactive = 1, .BrokenTip = 0, .Broken = 0, };
363 Объявляет — const FBudStatusDataLayout Point8_ExpectedBudStatus = { .ApicalMeristem = 0, .Codominant = 0, .Axillary = 1, .Seed = 0, .Dormant = 0, .Triggered = 1, .NumTriggered = 1, .Inactive = 1, .BrokenTip = 0, .Broken = 0, };
376 Объявляет — const FBudStatusDataLayout Point9_ExpectedBudStatus = { .ApicalMeristem = 1, .Codominant = 0, .Axillary = 0, .Seed = 0, .Dormant = 1, .Triggered = 0, .NumTriggered = 0, .Inactive = 0, .BrokenTip = 0, .Broken = 0, };
389 Объявляет — const FBudStatusDataLayout Point10_ExpectedBudStatus = { .ApicalMeristem = 0, .Codominant = 0, .Axillary = 0, .Seed = 0, .Dormant = 0, .Triggered = 1, .NumTriggered = 1, .Inactive = 1, .BrokenTip = 0, .Broken = 0, };
402 Объявляет — const FBudStatusDataLayout Point11_ExpectedBudStatus = { .ApicalMeristem = 1, .Codominant = 0, .Axillary = 0, .Seed = 0, .Dormant = 1, .Triggered = 0, .NumTriggered = 0, .Inactive = 0, .BrokenTip = 0, .Broken = 0, };
415 Объявляет — const TSharedRef<FManagedArrayCollection> Collection = PVMockTreeCollection::CreateCollection();
417 Объявляет — const PV::FBudStatusAttributeConstView BudStatusAttribute = PV::FBudStatusAttribute::FindAttribute(*Collection);
418 Вызывает UTEST_TRUE("HasAttribute", BudStatusAttribute)
419 Вызывает UTEST_TRUE("Has 12 elements", BudStatusAttribute.Num() >= 12)
421 Вызывает UTEST_TRUE("Point0_BudStatus", BudStatusAttribute[0].Array == Point0_ExpectedBudStatus)
422 Вызывает UTEST_TRUE("Point1_BudStatus", BudStatusAttribute[1].Array == Point1_ExpectedBudStatus)
423 Вызывает UTEST_TRUE("Point2_BudStatus", BudStatusAttribute[2].Array == Point2_ExpectedBudStatus)
424 Вызывает UTEST_TRUE("Point3_BudStatus", BudStatusAttribute[3].Array == Point3_ExpectedBudStatus)
425 Вызывает UTEST_TRUE("Point4_BudStatus", BudStatusAttribute[4].Array == Point4_ExpectedBudStatus)
426 Вызывает UTEST_TRUE("Point5_BudStatus", BudStatusAttribute[5].Array == Point5_ExpectedBudStatus)
427 Вызывает UTEST_TRUE("Point6_BudStatus", BudStatusAttribute[6].Array == Point6_ExpectedBudStatus)
428 Вызывает UTEST_TRUE("Point7_BudStatus", BudStatusAttribute[7].Array == Point7_ExpectedBudStatus)
429 Вызывает UTEST_TRUE("Point8_BudStatus", BudStatusAttribute[8].Array == Point8_ExpectedBudStatus)
430 Вызывает UTEST_TRUE("Point9_BudStatus", BudStatusAttribute[9].Array == Point9_ExpectedBudStatus)
431 Вызывает UTEST_TRUE("Point10_BudStatus", BudStatusAttribute[10].Array == Point10_ExpectedBudStatus)
432 Вызывает UTEST_TRUE("Point11_BudStatus", BudStatusAttribute[11].Array == Point11_ExpectedBudStatus)
434 Возвращает true
```

<a id="sym-312498"></a>

## PV_ATTRIBUTES_TEST::FBudStatusDataLayout::operator ==

Plugins/Experimental/ProceduralVegetationEditor/Source/ProceduralVegetation/Private/Tests/PVAttributesTests.cpp, строка 243 · function

```
bool PV_ATTRIBUTES_TEST::FBudStatusDataLayout::operator ==(const TArray<int32> & Other) const
```

AST · строки 243–256

```
245 Возвращает Other.Num() == 10 && ApicalMeristem == Other[0] && Codominant == Other[1] && Axillary == Other[2] && Seed == Other[3] && Dormant == Other[4] && Triggered == Other[5] && NumTriggered == Other[6] && Inactive == Other[7] && BrokenTip == Other[8] && Broken == Other[9]
```

<a id="sym-312499"></a>

## PV_ATTRIBUTES_TEST

Plugins/Experimental/ProceduralVegetationEditor/Source/ProceduralVegetation/Private/Tests/PVAttributesTests.cpp, строка 437 · function

```
PV_ATTRIBUTES_TEST(ComputeBudHormoneLevels)
```

AST · строки 437–517

```
439 Операция — struct FBudHormoneLevelsDataLayout { float Apical; float Axillary; float AxillaryInhibition; float Radical; float Ethylene; float Cytokinin; bool operator==(const TArray<float>& Other) const { return Other.Num() == 6 && FMath::IsNearlyEqual(Other[0], Apical, 0.01f) && FMath::IsNearlyEqual(Other[1], Axillary, 0.01f) && FMath::IsNearlyEqual(Other[2], AxillaryInhibition, 0.01f) && FMath::IsNearlyEqual(Other[3], Radical, 0.01f) && FMath::IsNearlyEqual(Other[4], Ethylene, 0.01f) && FMath::IsNearlyEqual(Other[5], Cytokinin, 0.01f); } }
463 Объявляет — const FBudHormoneLevelsDataLayout Point0_ExpectedBudHormoneLevels = { .Apical = 1, .Axillary = 0.35f, // Gradient=1, InverseGradient=0 => mapped to 0.35 .AxillaryInhibition = 0, .Radical = 0, .Ethylene = 1, .Cytokinin = 0, };
471 Объявляет — const FBudHormoneLevelsDataLayout Point5_ExpectedBudHormoneLevels = { .Apical = 1, .Axillary = 1.0f, // Gradient=0, InverseGradient=1 => mapped to 1.0 .AxillaryInhibition = 0, .Radical = 0, .Ethylene = 0, .Cytokinin = 0, };
479 Объявляет — const FBudHormoneLevelsDataLayout Point6_ExpectedBudHormoneLevels = { .Apical = 1, .Axillary = 1.0f, // Gradient=0, InverseGradient=1 => mapped to 1.0 .AxillaryInhibition = 0, .Radical = 0, .Ethylene = 0, .Cytokinin = 0, };
487 Объявляет — const FBudHormoneLevelsDataLayout Point9_ExpectedBudHormoneLevels = { .Apical = 1, .Axillary = 1.0f, // Gradient=0, InverseGradient=1 => mapped to 1.0 .AxillaryInhibition = 0, .Radical = 0, .Ethylene = 0, .Cytokinin = 0, };
495 Объявляет — const FBudHormoneLevelsDataLayout Point11_ExpectedBudHormoneLevels = { .Apical = 1, .Axillary = 1.0f, // Gradient=0, InverseGradient=1 => mapped to 1.0 .AxillaryInhibition = 0, .Radical = 0, .Ethylene = 0, .Cytokinin = 0, };
504 Объявляет — const TSharedRef<FManagedArrayCollection> Collection = PVMockTreeCollection::CreateCollection();
506 Объявляет — const PV::FBudHormoneLevelsAttributeConstView BudHormoneLevelsAttribute = PV::FBudHormoneLevelsAttribute::FindAttribute(*Collection);
507 Вызывает UTEST_TRUE("HasAttribute", BudHormoneLevelsAttribute.IsValid())
508 Вызывает UTEST_TRUE("Has 12 elements", BudHormoneLevelsAttribute.Num() >= 12)
510 Вызывает UTEST_TRUE("Point0_ExpectedBudHormoneLevels", BudHormoneLevelsAttribute[0].Array == Point0_ExpectedBudHormoneLevels)
511 Вызывает UTEST_TRUE("Point5_ExpectedBudHormoneLevels", BudHormoneLevelsAttribute[5].Array == Point5_ExpectedBudHormoneLevels)
512 Вызывает UTEST_TRUE("Point6_ExpectedBudHormoneLevels", BudHormoneLevelsAttribute[6].Array == Point6_ExpectedBudHormoneLevels)
513 Вызывает UTEST_TRUE("Point9_ExpectedBudHormoneLevels", BudHormoneLevelsAttribute[9].Array == Point9_ExpectedBudHormoneLevels)
514 Вызывает UTEST_TRUE("Point11_ExpectedBudHormoneLevels", BudHormoneLevelsAttribute[11].Array == Point11_ExpectedBudHormoneLevels)
516 Возвращает true
```

<a id="sym-312500"></a>

## PV_ATTRIBUTES_TEST::FBudHormoneLevelsDataLayout::operator ==

Plugins/Experimental/ProceduralVegetationEditor/Source/ProceduralVegetation/Private/Tests/PVAttributesTests.cpp, строка 448 · function

```
bool PV_ATTRIBUTES_TEST::FBudHormoneLevelsDataLayout::operator ==(const TArray<float> & Other) const
```

AST · строки 448–457

```
450 Возвращает Other.Num() == 6 && FMath::IsNearlyEqual(Other[0], Apical, 0.01f) && FMath::IsNearlyEqual(Other[1], Axillary, 0.01f) && FMath::IsNearlyEqual(Other[2], AxillaryInhibition, 0.01f) && FMath::IsNearlyEqual(Other[3], Radical, 0.01f) && FMath::IsNearlyEqual(Other[4], Ethylene, 0.01f) && FMath::IsNearlyEqual(Other[5], Cytokinin, 0.01f)
```

<a id="sym-312501"></a>

## PV_ATTRIBUTES_TEST

Plugins/Experimental/ProceduralVegetationEditor/Source/ProceduralVegetation/Private/Tests/PVAttributesTests.cpp, строка 519 · function

```
PV_ATTRIBUTES_TEST(ComputeBudLateralMeristem)
```

AST · строки 519–543

```
521 Объявляет — const TSharedRef<FManagedArrayCollection> Collection = PVMockTreeCollection::CreateCollection();
523 Объявляет — const PV::FBudLateralMeristemAttributeConstView BudLateralMeristemAttribute = PV::FBudLateralMeristemAttribute::FindAttribute(*Collection);
524 Вызывает UTEST_TRUE("HasAttribute", BudLateralMeristemAttribute.IsValid())
525 Вызывает UTEST_TRUE("Has 12 elements", BudLateralMeristemAttribute.Num() >= 12)
529 Вызывает UTEST_TRUE("Point0_DavinciIsNotZero", !FMath::IsNearlyZero(BudLateralMeristemAttribute[0].Davinci))
530 Вызывает UTEST_TRUE("Point1_DavinciIsNotZero", !FMath::IsNearlyZero(BudLateralMeristemAttribute[1].Davinci))
531 Вызывает UTEST_TRUE("Point2_DavinciIsNotZero", !FMath::IsNearlyZero(BudLateralMeristemAttribute[2].Davinci))
532 Вызывает UTEST_TRUE("Point3_DavinciIsNotZero", !FMath::IsNearlyZero(BudLateralMeristemAttribute[3].Davinci))
533 Вызывает UTEST_TRUE("Point4_DavinciIsNotZero", !FMath::IsNearlyZero(BudLateralMeristemAttribute[4].Davinci))
534 Вызывает UTEST_TRUE("Point5_DavinciIsNotZero", !FMath::IsNearlyZero(BudLateralMeristemAttribute[5].Davinci))
535 Вызывает UTEST_TRUE("Point6_DavinciIsNotZero", !FMath::IsNearlyZero(BudLateralMeristemAttribute[6].Davinci))
536 Вызывает UTEST_TRUE("Point7_DavinciIsNotZero", !FMath::IsNearlyZero(BudLateralMeristemAttribute[7].Davinci))
537 Вызывает UTEST_TRUE("Point8_DavinciIsNotZero", !FMath::IsNearlyZero(BudLateralMeristemAttribute[8].Davinci))
538 Вызывает UTEST_TRUE("Point9_DavinciIsNotZero", !FMath::IsNearlyZero(BudLateralMeristemAttribute[9].Davinci))
539 Вызывает UTEST_TRUE("Point10_DavinciIsNotZero", !FMath::IsNearlyZero(BudLateralMeristemAttribute[10].Davinci))
540 Вызывает UTEST_TRUE("Point11_DavinciIsNotZero", !FMath::IsNearlyZero(BudLateralMeristemAttribute[11].Davinci))
542 Возвращает true
```

<a id="sym-312502"></a>

## PV_ATTRIBUTES_TEST

Plugins/Experimental/ProceduralVegetationEditor/Source/ProceduralVegetation/Private/Tests/PVAttributesTests.cpp, строка 545 · function

```
PV_ATTRIBUTES_TEST(ComputeBudDirections)
```

AST · строки 545–588

```
551 Объявляет — const FVector3f ExpectedApical0 = (PVMockTree::Point1 - PVMockTree::Point0).GetSafeNormal();
552 Объявляет — const FVector3f ExpectedApical1 = (PVMockTree::Point1 - PVMockTree::Point0).GetSafeNormal();
553 Объявляет — const FVector3f ExpectedApical2 = (PVMockTree::Point2 - PVMockTree::Point1).GetSafeNormal();
554 Объявляет — const FVector3f ExpectedApical3 = (PVMockTree::Point3 - PVMockTree::Point2).GetSafeNormal();
555 Объявляет — const FVector3f ExpectedApical4 = (PVMockTree::Point4 - PVMockTree::Point3).GetSafeNormal();
556 Объявляет — const FVector3f ExpectedApical5 = (PVMockTree::Point5 - PVMockTree::Point4).GetSafeNormal();
557 Объявляет — const FVector3f ExpectedApical6 = (PVMockTree::Point6 - PVMockTree::Point3).GetSafeNormal();
558 Объявляет — const FVector3f ExpectedApical7 = (PVMockTree::Point7 - PVMockTree::Point2).GetSafeNormal();
559 Объявляет — const FVector3f ExpectedApical8 = (PVMockTree::Point8 - PVMockTree::Point7).GetSafeNormal();
560 Объявляет — const FVector3f ExpectedApical9 = (PVMockTree::Point9 - PVMockTree::Point8).GetSafeNormal();
561 Объявляет — const FVector3f ExpectedApical10 = (PVMockTree::Point10 - PVMockTree::Point8).GetSafeNormal();
562 Объявляет — const FVector3f ExpectedApical11 = (PVMockTree::Point11 - PVMockTree::Point10).GetSafeNormal();
564 Объявляет — const int32 ExpectedNumBudDirectionValues = 6;
566 Объявляет — const TSharedRef<FManagedArrayCollection> Collection = PVMockTreeCollection::CreateCollection();
568 Объявляет — const PV::FBudDirectionAttributeConstView BudDirectionAttribute = PV::FBudDirectionAttribute::FindAttribute(*Collection);
569 Вызывает UTEST_TRUE("HasAttribute", BudDirectionAttribute.IsValid())
570 Вызывает UTEST_TRUE("Has 12 elements", BudDirectionAttribute.Num() >= 12)
572 Вызывает UTEST_NEARLY_EQUAL("Point0_Apical", FVector(BudDirectionAttribute[0].Apical), FVector(ExpectedApical0), UE_KINDA_SMALL_NUMBER)
573 Вызывает UTEST_NEARLY_EQUAL("Point1_Apical", FVector(BudDirectionAttribute[1].Apical), FVector(ExpectedApical1), UE_KINDA_SMALL_NUMBER)
574 Вызывает UTEST_NEARLY_EQUAL("Point2_Apical", FVector(BudDirectionAttribute[2].Apical), FVector(ExpectedApical2), UE_KINDA_SMALL_NUMBER)
575 Вызывает UTEST_NEARLY_EQUAL("Point3_Apical", FVector(BudDirectionAttribute[3].Apical), FVector(ExpectedApical3), UE_KINDA_SMALL_NUMBER)
576 Вызывает UTEST_NEARLY_EQUAL("Point4_Apical", FVector(BudDirectionAttribute[4].Apical), FVector(ExpectedApical4), UE_KINDA_SMALL_NUMBER)
577 Вызывает UTEST_NEARLY_EQUAL("Point5_Apical", FVector(BudDirectionAttribute[5].Apical), FVector(ExpectedApical5), UE_KINDA_SMALL_NUMBER)
578 Вызывает UTEST_NEARLY_EQUAL("Point6_Apical", FVector(BudDirectionAttribute[6].Apical), FVector(ExpectedApical6), UE_KINDA_SMALL_NUMBER)
579 Вызывает UTEST_NEARLY_EQUAL("Point7_Apical", FVector(BudDirectionAttribute[7].Apical), FVector(ExpectedApical7), UE_KINDA_SMALL_NUMBER)
580 Вызывает UTEST_NEARLY_EQUAL("Point8_Apical", FVector(BudDirectionAttribute[8].Apical), FVector(ExpectedApical8), UE_KINDA_SMALL_NUMBER)
581 Вызывает UTEST_NEARLY_EQUAL("Point9_Apical", FVector(BudDirectionAttribute[9].Apical), FVector(ExpectedApical9), UE_KINDA_SMALL_NUMBER)
582 Вызывает UTEST_NEARLY_EQUAL("Point10_Apical", FVector(BudDirectionAttribute[10].Apical), FVector(ExpectedApical10), UE_KINDA_SMALL_NUMBER)
583 Вызывает UTEST_NEARLY_EQUAL("Point11_Apical", FVector(BudDirectionAttribute[11].Apical), FVector(ExpectedApical11), UE_KINDA_SMALL_NUMBER)
587 Возвращает true
```

<a id="sym-312503"></a>

## PV_ATTRIBUTES_TEST

Plugins/Experimental/ProceduralVegetationEditor/Source/ProceduralVegetation/Private/Tests/PVAttributesTests.cpp, строка 590 · function

```
PV_ATTRIBUTES_TEST(ValidateAttributeCollection)
```

AST · строки 590–672

```
593 Вызывает UTEST_TRUE("NoAttributes", PV::ValidateAttributeCollection())
597 Объявляет — FManagedArrayCollection Collection;
598 Вызывает Collection.AddGroup(PV::GroupNames::PointGroup)
599 Вызывает Collection.AddElements(5, PV::GroupNames::PointGroup)
600 Вызывает PV::FPointLengthFromRootAttribute::AddAttribute(Collection)
602 Объявляет — const PV::FPointLengthFromRootAttributeConstView View = PV::FPointLengthFromRootAttribute::FindAttribute(Collection);
603 Вызывает UTEST_TRUE("SingleValid", PV::ValidateAttributeCollection(View))
608 Объявляет — const PV::FPointLengthFromRootAttributeConstView InvalidView;
609 Вызывает UTEST_FALSE("SingleInvalid", PV::ValidateAttributeCollection(InvalidView))
614 Объявляет — FManagedArrayCollection Collection;
615 Вызывает Collection.AddGroup(PV::GroupNames::PointGroup)
616 Вызывает Collection.AddElements(5, PV::GroupNames::PointGroup)
617 Вызывает PV::FPointLengthFromRootAttribute::AddAttribute(Collection)
618 Вызывает PV::FPointScaleAttribute::AddAttribute(Collection)
620 Объявляет — const PV::FPointLengthFromRootAttributeConstView LengthView = PV::FPointLengthFromRootAttribute::FindAttribute(Collection);
621 Объявляет — const PV::FPointScaleAttributeConstView ScaleView = PV::FPointScaleAttribute::FindAttribute(Collection);
622 Вызывает UTEST_TRUE("SameGroupSameSize", PV::ValidateAttributeCollection(LengthView, ScaleView))
627 Объявляет — FManagedArrayCollection Collection5;
628 Вызывает Collection5.AddGroup(PV::GroupNames::PointGroup)
629 Вызывает Collection5.AddElements(5, PV::GroupNames::PointGroup)
630 Вызывает PV::FPointLengthFromRootAttribute::AddAttribute(Collection5)
632 Объявляет — FManagedArrayCollection Collection10;
633 Вызывает Collection10.AddGroup(PV::GroupNames::PointGroup)
634 Вызывает Collection10.AddElements(10, PV::GroupNames::PointGroup)
635 Вызывает PV::FPointScaleAttribute::AddAttribute(Collection10)
637 Объявляет — const PV::FPointLengthFromRootAttributeConstView LengthView = PV::FPointLengthFromRootAttribute::FindAttribute(Collection5);
638 Объявляет — const PV::FPointScaleAttributeConstView ScaleView = PV::FPointScaleAttribute::FindAttribute(Collection10);
639 Вызывает UTEST_FALSE("SameGroupDifferentSizes", PV::ValidateAttributeCollection(LengthView, ScaleView))
644 Объявляет — FManagedArrayCollection Collection;
645 Вызывает Collection.AddGroup(PV::GroupNames::PointGroup)
646 Вызывает Collection.AddElements(5, PV::GroupNames::PointGroup)
647 Вызывает Collection.AddGroup(PV::GroupNames::BranchGroup)
648 Вызывает Collection.AddElements(3, PV::GroupNames::BranchGroup)
649 Вызывает PV::FPointLengthFromRootAttribute::AddAttribute(Collection)
650 Вызывает PV::FBranchNumberAttribute::AddAttribute(Collection)
652 Объявляет — const PV::FPointLengthFromRootAttributeConstView LengthView = PV::FPointLengthFromRootAttribute::FindAttribute(Collection);
653 Объявляет — const PV::FBranchNumberAttributeConstView BranchNumberView = PV::FBranchNumberAttribute::FindAttribute(Collection);
654 Вызывает UTEST_TRUE("DifferentGroupsDifferentSizes", PV::ValidateAttributeCollection(LengthView, BranchNumberView))
659 Объявляет — FManagedArrayCollection Collection;
660 Вызывает Collection.AddGroup(PV::GroupNames::PointGroup)
661 Вызывает Collection.AddElements(5, PV::GroupNames::PointGroup)
662 Вызывает PV::FPointLengthFromRootAttribute::AddAttribute(Collection)
663 Вызывает PV::FPointScaleAttribute::AddAttribute(Collection)
665 Объявляет — const PV::FPointLengthFromRootAttributeConstView LengthView = PV::FPointLengthFromRootAttribute::FindAttribute(Collection);
666 Объявляет — const PV::FPointScaleAttributeConstView ScaleView = PV::FPointScaleAttribute::FindAttribute(Collection);
667 Объявляет — const PV::FPointPositionAttributeConstView InvalidPositionView;
668 Вызывает UTEST_FALSE("OneInvalidAmongValid", PV::ValidateAttributeCollection(LengthView, InvalidPositionView, ScaleView))
671 Возвращает true
```

<a id="sym-312504"></a>

## PVMockTree::CreateBranchHierarchyDescription

Plugins/Experimental/ProceduralVegetationEditor/Source/ProceduralVegetation/Private/Tests/PVImportTests.cpp, строка 13 · function

```
FPVBranchHierarchyDescription PVMockTree::CreateBranchHierarchyDescription()
```

Возвращает результат PV::ImportHelper::CreateBranchHierarchyFromPoints с аргументами PVMockTree::Points, PVMockTree::PointsRadii, PVMockTree::BranchPointIndices. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 13–16

```
15 Возвращает PV::ImportHelper::CreateBranchHierarchyFromPoints(PVMockTree::Points, PVMockTree::PointsRadii, PVMockTree::BranchPointIndices)
```

<a id="sym-312505"></a>

## PV_IMPORTER_TEST

Plugins/Experimental/ProceduralVegetationEditor/Source/ProceduralVegetation/Private/Tests/PVImportTests.cpp, строка 19 · function

```
PV_IMPORTER_TEST(FillAttributesFromBranchHierarchy)
```

AST · строки 19–132

```
21 Объявляет — const FPVBranchHierarchyDescription BranchHierarchy = PVMockTree::CreateBranchHierarchyDescription();
23 Объявляет — const int32 NumPoints = BranchHierarchy.GetNumPoints();
24 Объявляет — const int32 NumBranches = BranchHierarchy.GetNumBranches();
26 Объявляет — FManagedArrayCollection ExpectedCollection;
27 Вызывает PV::ImportHelper::CreateEmptyGrowthData(ExpectedCollection, NumPoints, NumBranches)
29 Объявляет — auto ExpectedPointPositionAttribute = PV::FPointPositionAttribute::GetAttribute(ExpectedCollection);
30 Объявляет — auto ExpectedBranchPointsAttribute = PV::FBranchPointsAttribute::GetAttribute(ExpectedCollection);
31 Объявляет — auto ExpectedBranchParentNumberAttribute = PV::FBranchParentNumberAttribute::GetAttribute(ExpectedCollection);
32 Объявляет — auto ExpectedBranchParentsAttribute = PV::FBranchParentsAttribute::GetAttribute(ExpectedCollection);
33 Объявляет — auto ExpectedBranchChildrenAttribute = PV::FBranchChildrenAttribute::GetAttribute(ExpectedCollection);
37 Записывает в ExpectedPointPositionAttribute[0] значение PVMockTree::Point0
38 Записывает в ExpectedPointPositionAttribute[1] значение PVMockTree::Point1
39 Записывает в ExpectedPointPositionAttribute[2] значение PVMockTree::Point2
40 Записывает в ExpectedPointPositionAttribute[3] значение PVMockTree::Point3
41 Записывает в ExpectedPointPositionAttribute[4] значение PVMockTree::Point4
42 Записывает в ExpectedPointPositionAttribute[5] значение PVMockTree::Point5
43 Записывает в ExpectedPointPositionAttribute[6] значение PVMockTree::Point6
44 Записывает в ExpectedPointPositionAttribute[7] значение PVMockTree::Point7
45 Записывает в ExpectedPointPositionAttribute[8] значение PVMockTree::Point8
46 Записывает в ExpectedPointPositionAttribute[9] значение PVMockTree::Point9
47 Записывает в ExpectedPointPositionAttribute[10] значение PVMockTree::Point10
48 Записывает в ExpectedPointPositionAttribute[11] значение PVMockTree::Point11
53 Записывает в ExpectedBranchPointsAttribute[0] значение PVMockTree::Branch0_PointIndices
54 Записывает в ExpectedBranchPointsAttribute[1] значение PVMockTree::Branch1_PointIndices
55 Записывает в ExpectedBranchPointsAttribute[2] значение PVMockTree::Branch2_PointIndices
56 Записывает в ExpectedBranchPointsAttribute[3] значение PVMockTree::Branch3_PointIndices
58 Записывает в ExpectedBranchParentNumberAttribute[0] значение 0
59 Записывает в ExpectedBranchParentNumberAttribute[1] значение PVMockTree::Branch0_BranchNumber
60 Записывает в ExpectedBranchParentNumberAttribute[2] значение PVMockTree::Branch1_BranchNumber
61 Записывает в ExpectedBranchParentNumberAttribute[3] значение PVMockTree::Branch0_BranchNumber
63 Записывает в ExpectedBranchParentsAttribute[0] значение { 0 }
64 Записывает в ExpectedBranchParentsAttribute[1] значение { 0, PVMockTree::Branch0_BranchNumber }
65 Записывает в ExpectedBranchParentsAttribute[2] значение { 0, PVMockTree::Branch0_BranchNumber, PVMockTree::Branch1_BranchNumber }
66 Записывает в ExpectedBranchParentsAttribute[3] значение { 0, PVMockTree::Branch0_BranchNumber }
68 Записывает в ExpectedBranchChildrenAttribute[0] значение { PVMockTree::Branch1_BranchNumber, PVMockTree::Branch2_BranchNumber, PVMockTree::Branch3_BranchNumber }
69 Записывает в ExpectedBranchChildrenAttribute[1] значение { PVMockTree::Branch2_BranchNumber }
70 Записывает в ExpectedBranchChildrenAttribute[2] значение { }
71 Записывает в ExpectedBranchChildrenAttribute[3] значение { }
74 Объявляет — FManagedArrayCollection ActualCollection;
75 Вызывает PV::ImportHelper::CreateEmptyGrowthData(ActualCollection, NumPoints, NumBranches)
77 Вызывает UTEST_EQUAL("CorrectNrOfPointsInGroup", ActualCollection.NumElements(PV::GroupNames::PointGroup), NumPoints)
78 Вызывает UTEST_EQUAL("CorrectNrOfBranchesInGroup", ActualCollection.NumElements(PV::GroupNames::BranchGroup), NumBranches)
80 Вызывает PV::ImportHelper::FillAttributesFromBranchHierarchy(ActualCollection, { BranchHierarchy })
82 Объявляет — const auto& ActualPointPositionAttribute = PV::FPointPositionAttribute::GetAttribute(ActualCollection);
83 Объявляет — const auto& ActualBranchPointsAttribute = PV::FBranchPointsAttribute::GetAttribute(ActualCollection);
84 Объявляет — const auto& ActualBranchParentNumberAttribute = PV::FBranchParentNumberAttribute::GetAttribute(ActualCollection);
85 Объявляет — const auto& ActualBranchParentsAttribute = PV::FBranchParentsAttribute::GetAttribute(ActualCollection);
86 Объявляет — const auto& ActualBranchChildrenAttribute = PV::FBranchChildrenAttribute::GetAttribute(ActualCollection);
89 Вызывает UTEST_TRUE("PointPosition0", ActualPointPositionAttribute[0].Equals(ExpectedPointPositionAttribute[0]))
90 Вызывает UTEST_TRUE("PointPosition1", ActualPointPositionAttribute[1].Equals(ExpectedPointPositionAttribute[1]))
91 Вызывает UTEST_TRUE("PointPosition2", ActualPointPositionAttribute[2].Equals(ExpectedPointPositionAttribute[2]))
92 Вызывает UTEST_TRUE("PointPosition3", ActualPointPositionAttribute[3].Equals(ExpectedPointPositionAttribute[3]))
93 Вызывает UTEST_TRUE("PointPosition4", ActualPointPositionAttribute[4].Equals(ExpectedPointPositionAttribute[4]))
94 Вызывает UTEST_TRUE("PointPosition5", ActualPointPositionAttribute[5].Equals(ExpectedPointPositionAttribute[5]))
95 Вызывает UTEST_TRUE("PointPosition6", ActualPointPositionAttribute[6].Equals(ExpectedPointPositionAttribute[6]))
96 Вызывает UTEST_TRUE("PointPosition7", ActualPointPositionAttribute[7].Equals(ExpectedPointPositionAttribute[7]))
97 Вызывает UTEST_TRUE("PointPosition8", ActualPointPositionAttribute[8].Equals(ExpectedPointPositionAttribute[8]))
98 Вызывает UTEST_TRUE("PointPosition9", ActualPointPositionAttribute[9].Equals(ExpectedPointPositionAttribute[9]))
99 Вызывает UTEST_TRUE("PointPosition10", ActualPointPositionAttribute[10].Equals(ExpectedPointPositionAttribute[10]))
100 Вызывает UTEST_TRUE("PointPosition11", ActualPointPositionAttribute[11].Equals(ExpectedPointPositionAttribute[11]))
103 Вызывает UTEST_EQUAL("BranchPoints0", ActualBranchPointsAttribute[0], ExpectedBranchPointsAttribute[0])
104 Вызывает UTEST_EQUAL("BranchPoints1", ActualBranchPointsAttribute[1], ExpectedBranchPointsAttribute[1])
105 Вызывает UTEST_EQUAL("BranchPoints2", ActualBranchPointsAttribute[2], ExpectedBranchPointsAttribute[2])
106 Вызывает UTEST_EQUAL("BranchPoints3", ActualBranchPointsAttribute[3], ExpectedBranchPointsAttribute[3])
109 Вызывает UTEST_EQUAL("ParentBranchNumber0", ActualBranchParentNumberAttribute[0], ExpectedBranchParentNumberAttribute[0])
110 Вызывает UTEST_EQUAL("ParentBranchNumber1", ActualBranchParentNumberAttribute[1], ExpectedBranchParentNumberAttribute[1])
111 Вызывает UTEST_EQUAL("ParentBranchNumber2", ActualBranchParentNumberAttribute[2], ExpectedBranchParentNumberAttribute[2])
112 Вызывает UTEST_EQUAL("ParentBranchNumber3", ActualBranchParentNumberAttribute[3], ExpectedBranchParentNumberAttribute[3])
113 Вызывает UTEST_EQUAL("BranchParents0", ActualBranchParentsAttribute[0], ExpectedBranchParentsAttribute[0])
114 Вызывает UTEST_EQUAL("BranchParents1", ActualBranchParentsAttribute[1], ExpectedBranchParentsAttribute[1])
115 Вызывает UTEST_EQUAL("BranchParents2", ActualBranchParentsAttribute[2], ExpectedBranchParentsAttribute[2])
116 Вызывает UTEST_EQUAL("BranchParents3", ActualBranchParentsAttribute[3], ExpectedBranchParentsAttribute[3])
118 Объявляет — const static auto AreBranchChildrenAttributesEqual = [](const TArray<int32>& BranchChildrenA, const TArray<int32>& BranchChildrenB) { const auto SetA = TSet<int32>(BranchChildrenA); const auto SetB = TSet<int32>(BranchChildrenB); return SetA.Num() == SetB.Num() && SetA.Includes(SetB); };
126 Вызывает UTEST_TRUE("BranchChildren0", AreBranchChildrenAttributesEqual(ActualBranchChildrenAttribute[0], ExpectedBranchChildrenAttribute[0]))
127 Вызывает UTEST_TRUE("BranchChildren1", AreBranchChildrenAttributesEqual(ActualBranchChildrenAttribute[1], ExpectedBranchChildrenAttribute[1]))
128 Вызывает UTEST_TRUE("BranchChildren2", AreBranchChildrenAttributesEqual(ActualBranchChildrenAttribute[2], ExpectedBranchChildrenAttribute[2]))
129 Вызывает UTEST_TRUE("BranchChildren3", AreBranchChildrenAttributesEqual(ActualBranchChildrenAttribute[3], ExpectedBranchChildrenAttribute[3]))
131 Возвращает true
```

<a id="sym-312506"></a>

## PV_IMPORTER_TEST::__anon08035c770102

Plugins/Experimental/ProceduralVegetationEditor/Source/ProceduralVegetation/Private/Tests/PVImportTests.cpp, строка 119 · function

```
PV_IMPORTER_TEST::__anon08035c770102(const TArray<int32>& BranchChildrenA, const TArray<int32>& BranchChildrenB)
```

Лямбда AST · строки 119–123

```
118 Захват лямбды — []
120 Объявляет — const auto SetA = TSet<int32>(BranchChildrenA);
121 Объявляет — const auto SetB = TSet<int32>(BranchChildrenB);
122 Возвращает SetA.Num() == SetB.Num() && SetA.Includes(SetB)
```

<a id="sym-312507"></a>

## PV_IMPORTER_TEST

Plugins/Experimental/ProceduralVegetationEditor/Source/ProceduralVegetation/Private/Tests/PVImportTests.cpp, строка 134 · function

```
PV_IMPORTER_TEST(FindRootBranch)
```

AST · строки 134–147

```
136 Объявляет — const TArray<TArray<int32>>& Branches = PVMockTree::BranchPointIndices;
137 Объявляет — const int32 RootBranchIndex = PV::ImportHelper::FindRootBranch(PVMockTree::Points, Branches);
139 Вызывает UTEST_NOT_EQUAL("ValidRootBranch", RootBranchIndex, int32(INDEX_NONE))
141 Объявляет — const TArray<int32> RootBranchIndices = Branches[RootBranchIndex];
142 Объявляет — const FVector3f RootVertex = PVMockTree::Points[RootBranchIndices[0]];
144 Вызывает UTEST_NEARLY_EQUAL("CorrectRootBranchLocation", FVector(RootVertex), FVector::ZeroVector, UE_KINDA_SMALL_NUMBER)
146 Возвращает true
```

<a id="sym-312508"></a>

## PV_IMPORTER_TEST

Plugins/Experimental/ProceduralVegetationEditor/Source/ProceduralVegetation/Private/Tests/PVImportTests.cpp, строка 149 · function

```
PV_IMPORTER_TEST(EstimateBranchHierarchy)
```

AST · строки 149–285

```
153 Объявляет — TArray<TArray<int32>> Branches = { PVMockTree::Branch0_PointIndices, PVMockTree::Branch1_PointIndices, PVMockTree::Branch2_PointIndices, PVMockTree::Branch3_PointIndices };
160 Объявляет — TArray<int32> ExpectedBranchHierarchy = { -1, 0, 1, 0 };
164 Объявляет — const int32 RootBranchIndex = PV::ImportHelper::FindRootBranch(PVMockTree::Points, Branches);
165 Объявляет — const TArray<int32> BranchHierarchy = PV::ImportHelper::EstimateBranchHierarchy(PVMockTree::Points, Branches, RootBranchIndex);
167 Вызывает UTEST_EQUAL("CorrectNrOfBranches", BranchHierarchy.Num(), ExpectedBranchHierarchy.Num())
168 Цикл — for (int32 i = 0; i < Branches.Num(); ++i)
170   Вызывает UTEST_EQUAL(FString::Printf(TEXT("Branch%d_CorrectParent"), i), BranchHierarchy[i], ExpectedBranchHierarchy[i])
176 Вызывает Algo::Reverse(Branches)
177 Вызывает Algo::Reverse(ExpectedBranchHierarchy)
178 Перебор — for (int32& Hierarchy : ExpectedBranchHierarchy)
180   Если (Hierarchy != -1)
182     Записывает в Hierarchy значение Branches.Num() - 1 - Hierarchy
186 Объявляет — const int32 RootBranchIndex = PV::ImportHelper::FindRootBranch(PVMockTree::Points, Branches);
187 Объявляет — const TArray<int32> BranchHierarchy = PV::ImportHelper::EstimateBranchHierarchy(PVMockTree::Points, Branches, RootBranchIndex);
189 Вызывает UTEST_EQUAL("CorrectNrOfBranches_Reverse", BranchHierarchy.Num(), ExpectedBranchHierarchy.Num())
190 Цикл — for (int32 i = 0; i < Branches.Num(); ++i)
192   Вызывает UTEST_EQUAL(FString::Printf(TEXT("Branch%d_CorrectParent_Reverse"), i), BranchHierarchy[i], ExpectedBranchHierarchy[i])
201 Объявляет — TArray<FVector3f> PointsCpy = PVMockTree::Points;
202 Объявляет — const int32 Point2_1_Index = PointsCpy.Add(PVMockTree::Point2 + FVector3f(-10, 0, 0));
203 Объявляет — const int32 Point2_2_Index = PointsCpy.Add(PVMockTree::Point2 + FVector3f(10, 0, 0));
204 Объявляет — const int32 Point2_3_Index = PointsCpy.Add(PVMockTree::Point2 + FVector3f(-10, 10, 0));
205 Объявляет — const int32 Point2_4_Index = PointsCpy.Add(PVMockTree::Point2 + FVector3f(10, 10, 0));
206 Объявляет — const int32 Point2_5_Index = PointsCpy.Add(PVMockTree::Point2 + FVector3f(-10, 10, -10));
207 Объявляет — const int32 Point2_6_Index = PointsCpy.Add(PVMockTree::Point2 + FVector3f(10, 8, 1));
209 Объявляет — const int32 Point8_1_Index = PointsCpy.Add(PVMockTree::Point8 + FVector3f(10, 0, 0));
210 Объявляет — const int32 Point8_2_Index = PointsCpy.Add(PVMockTree::Point8 + FVector3f(-10, 0, 0));
211 Объявляет — const int32 Point8_3_Index = PointsCpy.Add(PVMockTree::Point8 + FVector3f(10, 10, 0));
212 Объявляет — const int32 Point8_4_Index = PointsCpy.Add(PVMockTree::Point8 + FVector3f(-10, 10, 0));
213 Объявляет — const int32 Point8_5_Index = PointsCpy.Add(PVMockTree::Point8 + FVector3f(10, 10, 10));
214 Объявляет — const int32 Point8_6_Index = PointsCpy.Add(PVMockTree::Point8 + FVector3f(-10, 10, 10));
216 Объявляет — const int32 Point3_0_Index = PointsCpy.Add(PVMockTree::Point3 + FVector3f(10, 0, 0));
217 Объявляет — const int32 Point3_1_Index = PointsCpy.Add(PVMockTree::Point3 + FVector3f(-10, 0, 0));
219 Объявляет — TArray<TArray<int32>> Branches = { PVMockTree::Branch0_PointIndices, PVMockTree::Branch1_PointIndices, PVMockTree::Branch2_PointIndices, PVMockTree::Branch3_PointIndices, { 2, Point2_1_Index }, { 2, Point2_2_Index }, { 2, Point2_3_Index }, { 2, Point2_4_Index }, { 2, Point2_5_Index }, { 2, Point2_6_Index }, { 8, Point8_1_Index }, { 8, Point8_2_Index }, { 8, Point8_3_Index }, { 8, Point8_4_Index }, { 8, Point8_5_Index }, { 8, Point8_6_Index }, { 3, Point3_0_Index }, { 3, Point3_1_Index }, };
242 Объявляет — TArray<int32> ExpectedBranchHierarchy = { -1, 0, 1, 0, 0, 0, 0, 0, 0, 0, 1, 1, 1, 1, 1, 1, 0, 0 };
251 Объявляет — const int32 RootBranchIndex = PV::ImportHelper::FindRootBranch(PointsCpy, Branches);
252 Объявляет — const TArray<int32> BranchHierarchy = PV::ImportHelper::EstimateBranchHierarchy(PointsCpy, Branches, RootBranchIndex);
254 Вызывает UTEST_EQUAL("CorrectNrOfBranches", BranchHierarchy.Num(), ExpectedBranchHierarchy.Num())
255 Цикл — for (int32 i = 0; i < Branches.Num(); ++i)
257   Вызывает UTEST_EQUAL(FString::Printf(TEXT("Branch%d_CorrectParent"), i), BranchHierarchy[i], ExpectedBranchHierarchy[i])
263 Вызывает Algo::Reverse(Branches)
264 Вызывает Algo::Reverse(ExpectedBranchHierarchy)
265 Перебор — for (int32& Hierarchy : ExpectedBranchHierarchy)
267   Если (Hierarchy != -1)
269     Записывает в Hierarchy значение Branches.Num() - 1 - Hierarchy
273 Объявляет — const int32 RootBranchIndex = PV::ImportHelper::FindRootBranch(PointsCpy, Branches);
274 Объявляет — const TArray<int32> BranchHierarchy = PV::ImportHelper::EstimateBranchHierarchy(PointsCpy, Branches, RootBranchIndex);
276 Вызывает UTEST_EQUAL("CorrectNrOfBranches_Reverse", BranchHierarchy.Num(), ExpectedBranchHierarchy.Num())
277 Цикл — for (int32 i = 0; i < Branches.Num(); ++i)
279   Вызывает UTEST_EQUAL(FString::Printf(TEXT("Branch%d_CorrectParent_Reverse"), i), BranchHierarchy[i], ExpectedBranchHierarchy[i])
284 Возвращает true
```

<a id="sym-312509"></a>

## PV_IMPORTER_TEST

Plugins/Experimental/ProceduralVegetationEditor/Source/ProceduralVegetation/Private/Tests/PVImportTests.cpp, строка 287 · function

```
PV_IMPORTER_TEST(CreateBranchHierarchyFromEdges)
```

AST · строки 287–356

```
289 Объявляет — FPVBranchHierarchyDescription ExpectedBranchHierarchy;
290 Записывает в ExpectedBranchHierarchy.RootBranchIndex значение 0
291 Записывает в ExpectedBranchHierarchy.Points значение PVMockTree::Points
293 Объявляет — FPVBranchDescription& B0 = ExpectedBranchHierarchy.Branches.AddDefaulted_GetRef();
294 Записывает в B0.BranchIndex значение 0
295 Записывает в B0.PointIndices значение PVMockTree::Branch0_PointIndices
296 Записывает в B0.ParentBranchIndex значение -1
297 Записывает в B0.ChildBranchIndices значение { 1, 3 }
299 Объявляет — FPVBranchDescription& B1 = ExpectedBranchHierarchy.Branches.AddDefaulted_GetRef();
300 Записывает в B1.BranchIndex значение 1
301 Записывает в B1.PointIndices значение PVMockTree::Branch1_PointIndices
302 Записывает в B1.ParentBranchIndex значение 0
303 Записывает в B1.ChildBranchIndices значение { 2 }
305 Объявляет — FPVBranchDescription& B2 = ExpectedBranchHierarchy.Branches.AddDefaulted_GetRef();
306 Записывает в B2.BranchIndex значение 2
307 Записывает в B2.PointIndices значение PVMockTree::Branch2_PointIndices
308 Записывает в B2.ParentBranchIndex значение 1
309 Записывает в B2.ChildBranchIndices значение { }
311 Объявляет — FPVBranchDescription& B3 = ExpectedBranchHierarchy.Branches.AddDefaulted_GetRef();
312 Записывает в B3.BranchIndex значение 3
313 Записывает в B3.PointIndices значение PVMockTree::Branch3_PointIndices
314 Записывает в B3.ParentBranchIndex значение 0
315 Записывает в B3.ChildBranchIndices значение { }
317 Объявляет — const FPVBranchHierarchyDescription BranchHierarchy = PVMockTree::CreateBranchHierarchyDescription();
319 Вызывает UTEST_EQUAL("CorrectRootIndex", BranchHierarchy.RootBranchIndex, ExpectedBranchHierarchy.RootBranchIndex)
320 Вызывает UTEST_EQUAL("CorrectNrOfBranches", BranchHierarchy.Branches.Num(), ExpectedBranchHierarchy.Branches.Num())
322 Цикл — for (int32 i = 0; i < BranchHierarchy.Branches.Num(); ++i)
324   Объявляет — const FPVBranchDescription& Branch = BranchHierarchy.Branches[i];
325   Объявляет — const FPVBranchDescription* ExpectedBranchPtr = ExpectedBranchHierarchy.Branches.FindByPredicate([&](const FPVBranchDescription& InBranch) { return InBranch.BranchIndex == Branch.BranchIndex; });
327   Вызывает UTEST_NOT_NULL("ContainsBranchIndex", ExpectedBranchPtr)
329   Объявляет — const FPVBranchDescription& ExpectedBranch = *ExpectedBranchPtr;
331   Объявляет — const FString BranchName = FString::Printf(TEXT("Branch%d: "), i);
333   Вызывает UTEST_EQUAL(BranchName + "_CorrectBranchIndex", Branch.BranchIndex, ExpectedBranch.BranchIndex)
334   Вызывает UTEST_EQUAL(BranchName + "_CorrectParent", Branch.ParentBranchIndex, ExpectedBranch.ParentBranchIndex)
335   Вызывает UTEST_EQUAL(BranchName + "_CorrectNrOfChildren", Branch.ChildBranchIndices.Num(), ExpectedBranch.ChildBranchIndices.Num())
336   Вызывает UTEST_EQUAL(BranchName + "_CorrectNrOfPoints", Branch.PointIndices.Num(), ExpectedBranch.PointIndices.Num())
338   Цикл — for (int32 j = 0; j < Branch.PointIndices.Num(); ++j)
340     Объявляет — const int32 PointIndex = Branch.PointIndices[j];
341     Объявляет — const int32 ExpectedPointIndex = ExpectedBranch.PointIndices[j];
342     Вызывает UTEST_EQUAL(BranchName + FString::Printf(TEXT("_CorrectPointIndex %d"), j), PointIndex, ExpectedPointIndex)
344     Объявляет — const FVector Point = FVector(BranchHierarchy.Points[PointIndex]);
345     Объявляет — const FVector ExpectedPoint = FVector(ExpectedBranchHierarchy.Points[ExpectedPointIndex]);
346     Вызывает UTEST_NEARLY_EQUAL(BranchName + FString::Printf(TEXT("_CorrectPoint %d"), j), Point, ExpectedPoint, UE_KINDA_SMALL_NUMBER)
349   Цикл — for (int32 j = 0; j < Branch.ChildBranchIndices.Num(); ++j)
351     Вызывает UTEST_TRUE(BranchName + FString::Printf(TEXT("_CorrectChildIndex %d"), j), ExpectedBranch.ChildBranchIndices.Contains(Branch.ChildBranchIndices[j]))
355 Возвращает true
```

<a id="sym-312510"></a>

## PV_IMPORTER_TEST::__anon08035c770202

Plugins/Experimental/ProceduralVegetationEditor/Source/ProceduralVegetation/Private/Tests/PVImportTests.cpp, строка 325 · function

```
PV_IMPORTER_TEST::__anon08035c770202(const FPVBranchDescription& InBranch)
```

Лямбда AST · строки 325–325

```
325 Захват лямбды — [&]
325 Возвращает InBranch.BranchIndex == Branch.BranchIndex
```

<a id="sym-312511"></a>

## PVMockTreeCollection::CompareResultToString

Plugins/Experimental/ProceduralVegetationEditor/Source/ProceduralVegetation/Private/Tests/PVMockTree.cpp, строка 12 · function

```
const TCHAR * PVMockTreeCollection::CompareResultToString(PVMockTreeCollection::CompareResult InValue)
```

AST · строки 12–30

```
14 Выбор ветви — switch (InValue)
16   Ветка CompareResult::Success
17     Возвращает TEXT("Success")
18   Ветка CompareResult::InvalidCollection
19     Возвращает TEXT("InvalidCollection")
20   Ветка CompareResult::MismatchNrOfPoints
21     Возвращает TEXT("MismatchNrOfPoints")
22   Ветка CompareResult::MismatchNrOfBranches
23     Возвращает TEXT("MismatchNrOfBranches")
24   Ветка CompareResult::MismatchPointPositions
25     Возвращает TEXT("MismatchPointPositions")
26   Ветка default
27     Вызывает ensureMsgf(false, TEXT("Unknown result type"))
28     Возвращает TEXT("Unknown")
```

<a id="sym-312512"></a>

## PVMockTreeCollection::Compare

Plugins/Experimental/ProceduralVegetationEditor/Source/ProceduralVegetation/Private/Tests/PVMockTree.cpp, строка 32 · function

```
PVMockTreeCollection::CompareResult PVMockTreeCollection::Compare(const FManagedArrayCollection & Collection,bool bCheckPointPositions)
```

AST · строки 32–71

```
34 Объявляет — const PV::Facades::FPointFacade InputPointFacade(Collection);
35 Объявляет — const PV::Facades::FBranchFacade InputBranchFacade(Collection);
36 Если (!InputPointFacade.IsValid() || !InputBranchFacade.IsValid())
38   Возвращает CompareResult::InvalidCollection
41 Объявляет — const TSharedRef<FManagedArrayCollection> BaselineCollection = PVMockTreeCollection::CreateCollection();
43 Объявляет — const PV::Facades::FPointFacade BaselinePointFacade(*BaselineCollection);
44 Объявляет — const PV::Facades::FBranchFacade BaselineBranchFacade(*BaselineCollection);
46 Если (InputPointFacade.GetPositions().Num() != BaselinePointFacade.GetPositions().Num())
48   Возвращает CompareResult::MismatchNrOfPoints
51 Если (InputBranchFacade.GetBranchNumbers().Num() != BaselineBranchFacade.GetBranchNumbers().Num())
53   Возвращает CompareResult::MismatchNrOfBranches
56 Если (bCheckPointPositions)
58   Цикл — for (int32 i = 0; i < InputPointFacade.GetPositions().Num(); ++i)
60     Объявляет — const FVector3f& PointA = InputPointFacade.GetPosition(i);
61     Объявляет — const FVector3f& PointB = BaselinePointFacade.GetPosition(i);
63     Если (!PointA.Equals(PointB))
65       Возвращает CompareResult::MismatchPointPositions
70 Возвращает CompareResult::Success
```

<a id="sym-312513"></a>

## PVMockTreeCollection::CreateCollection

Plugins/Experimental/ProceduralVegetationEditor/Source/ProceduralVegetation/Private/Tests/PVMockTree.cpp, строка 73 · function

```
TSharedRef<FManagedArrayCollection> PVMockTreeCollection::CreateCollection()
```

AST · строки 73–82

```
75 Объявляет — const FPVBranchHierarchyDescription BranchHierarchy = PV::ImportHelper::CreateBranchHierarchyFromPoints(PVMockTree::Points, PVMockTree::PointsRadii, PVMockTree::BranchPointIndices);
77 Объявляет — TSharedRef<FManagedArrayCollection> OutCollection = MakeShared<FManagedArrayCollection>();
78 Объявляет — const bool bResult = PV::ImportHelper::GenerateGrowthDataFromBranchHierarchy(*OutCollection, BranchHierarchy);
79 Вызывает check(bResult != false)
81 Возвращает OutCollection
```

<a id="sym-312514"></a>

## PV_RECOMPUTEPOINTSCALE_TEST

Plugins/Experimental/ProceduralVegetationEditor/Source/ProceduralVegetation/Private/Tests/PVRecomputePointScaleTests.cpp, строка 10 · function

```
PV_RECOMPUTEPOINTSCALE_TEST(ComputePointScales_SmoothTaper)
```

AST · строки 10–138

```
19 Объявляет — const TSharedRef<FManagedArrayCollection> Collection = PVMockTreeCollection::CreateCollection();
21 Объявляет — PV::FPointScaleAttributeView PointScaleAttribute = PV::FPointScaleAttribute::FindAttribute(*Collection);
22 Объявляет — PV::FPointLengthFromRootAttributeConstView PointLengthFromRootAttribute = PV::FPointLengthFromRootAttribute::FindAttribute(*Collection);
23 Объявляет — PV::FBranchPointsAttributeConstView BranchPointsAttribute = PV::FBranchPointsAttribute::FindAttribute(*Collection);
24 Объявляет — PV::FBranchParentNumberAttributeConstView BranchParentNumberAttribute = PV::FBranchParentNumberAttribute::FindAttribute(*Collection);
25 Объявляет — PV::FBranchChildrenAttributeConstView BranchChildrenAttribute = PV::FBranchChildrenAttribute::FindAttribute(*Collection);
26 Объявляет — PV::FBranchNumberAttributeConstView BranchNumberAttribute = PV::FBranchNumberAttribute::FindAttribute(*Collection);
28 Вызывает UTEST_TRUE("HasScaleAttribute", PointScaleAttribute.IsValid())
29 Вызывает UTEST_TRUE("HasLengthFromRootAttribute", PointLengthFromRootAttribute.IsValid())
30 Вызывает UTEST_TRUE("HasBranchPointsAttribute", BranchPointsAttribute.IsValid())
33 Записывает в PointScaleAttribute[0] значение 100.0f
34 Записывает в PointScaleAttribute[1] значение 5.0f
35 Записывает в PointScaleAttribute[2] значение 200.0f
36 Записывает в PointScaleAttribute[3] значение 70.0f
37 Записывает в PointScaleAttribute[4] значение 0.0f
38 Записывает в PointScaleAttribute[5] значение 20.0f
40 Вызывает PV::ComputePointScales_SmoothTaper({ PointScaleAttribute, PointLengthFromRootAttribute, BranchPointsAttribute, BranchParentNumberAttribute, BranchChildrenAttribute, BranchNumberAttribute })
50 Вызывает UTEST_NEARLY_EQUAL("P0_BaseAnchorPreserved", PointScaleAttribute[0], 100.0f, 0.1f)
54 Вызывает UTEST_NEARLY_EQUAL("P1_NoisyDipInterpolated", PointScaleAttribute[1], 88.9f, 0.5f)
58 Вызывает UTEST_NEARLY_EQUAL("P2_TooLargeInterpolated", PointScaleAttribute[2], 77.9f, 0.5f)
61 Вызывает UTEST_NEARLY_EQUAL("P3_NormalTaperPreserved", PointScaleAttribute[3], 70.0f, 0.1f)
65 Вызывает UTEST_NEARLY_EQUAL("P4_ZeroScaleInterpolated", PointScaleAttribute[4], 45.0f, 0.5f)
68 Вызывает UTEST_NEARLY_EQUAL("P5_TipAnchorPreserved", PointScaleAttribute[5], 20.0f, 0.1f)
71 Вызывает UTEST_TRUE("MonotonicTaper_P0_P1", PointScaleAttribute[1] <= PointScaleAttribute[0])
72 Вызывает UTEST_TRUE("MonotonicTaper_P1_P2", PointScaleAttribute[2] <= PointScaleAttribute[1])
73 Вызывает UTEST_TRUE("MonotonicTaper_P2_P3", PointScaleAttribute[3] <= PointScaleAttribute[2])
74 Вызывает UTEST_TRUE("MonotonicTaper_P3_P4", PointScaleAttribute[4] <= PointScaleAttribute[3])
75 Вызывает UTEST_TRUE("MonotonicTaper_P4_P5", PointScaleAttribute[5] <= PointScaleAttribute[4])
93 Объявляет — const TSharedRef<FManagedArrayCollection> FusedCollection = PVMockTreeCollection::CreateCollection();
95 Объявляет — PV::FPointScaleAttributeView FusedScaleAttr = PV::FPointScaleAttribute::FindAttribute(*FusedCollection);
96 Объявляет — PV::FPointLengthFromRootAttributeConstView FusedLFRAttr = PV::FPointLengthFromRootAttribute::FindAttribute(*FusedCollection);
97 Объявляет — PV::FBranchPointsAttributeConstView FusedBranchPointsAttr = PV::FBranchPointsAttribute::FindAttribute(*FusedCollection);
98 Объявляет — PV::FBranchParentNumberAttributeConstView FusedParentNumberAttr = PV::FBranchParentNumberAttribute::FindAttribute(*FusedCollection);
99 Объявляет — PV::FBranchChildrenAttributeConstView FusedBranchChildrenAttr = PV::FBranchChildrenAttribute::FindAttribute(*FusedCollection);
100 Объявляет — PV::FBranchNumberAttributeConstView FusedBranchNumberAttr = PV::FBranchNumberAttribute::FindAttribute(*FusedCollection);
102 Вызывает UTEST_TRUE("FusedCollection_HasScaleAttribute", FusedScaleAttr.IsValid())
106 Записывает в FusedScaleAttr[0] значение 100.0f
107 Записывает в FusedScaleAttr[1] значение 90.0f
108 Записывает в FusedScaleAttr[2] значение 80.0f
109 Записывает в FusedScaleAttr[3] значение 70.0f
110 Записывает в FusedScaleAttr[4] значение 60.0f
111 Записывает в FusedScaleAttr[5] значение 50.0f
112 Записывает в FusedScaleAttr[6] значение 40.0f
113 Записывает в FusedScaleAttr[7] значение 0.0f
114 Записывает в FusedScaleAttr[8] значение 30.0f
115 Записывает в FusedScaleAttr[9] значение 10.0f
116 Записывает в FusedScaleAttr[10] значение 20.0f
117 Записывает в FusedScaleAttr[11] значение 5.0f
119 Вызывает PV::ComputePointScales_SmoothTaper({ FusedScaleAttr, FusedLFRAttr, FusedBranchPointsAttr, FusedParentNumberAttr, FusedBranchChildrenAttr, FusedBranchNumberAttr })
130 Вызывает UTEST_NEARLY_EQUAL("FusedPoint_P2_NotOverwrittenByChildBackfill", FusedScaleAttr[2], 80.0f, 0.1f)
134 Вызывает UTEST_NEARLY_EQUAL("FusedPoint_P7_BackfilledToP8Scale", FusedScaleAttr[7], 30.0f, 0.1f)
137 Возвращает true
```

<a id="sym-312515"></a>

## DEFINE_LOG_CATEGORY

Plugins/Experimental/ProceduralVegetationEditor/Source/ProceduralVegetation/Private/Tests/PVTestsCommon.cpp, строка 7 · prototype

```
DEFINE_LOG_CATEGORY(LogPVTest)
```

[Одноимённые определения макроса](macros.md#macro-422)

<a id="sym-312516"></a>

## PV::TAttributeView::TAttributeView

Plugins/Experimental/ProceduralVegetationEditor/Source/ProceduralVegetation/Private/Utils/PVAttributes.h, строка 75 · function

```
PV::TAttributeView::TAttributeView()
```

AST · строки 75–77

```
76 Инициализирует — : ManagedArray(nullptr)
77 Пустое тело функции.
```

<a id="sym-312517"></a>

## PV::TAttributeView::TAttributeView

Plugins/Experimental/ProceduralVegetationEditor/Source/ProceduralVegetation/Private/Utils/PVAttributes.h, строка 79 · function

```
PV::TAttributeView::TAttributeView(ManagedArrayType * InManagedArray)
```

AST · строки 79–81

```
80 Инициализирует — : ManagedArray(InManagedArray)
81 Пустое тело функции.
```

<a id="sym-312518"></a>

## PV::TAttributeView::TAttributeView

Plugins/Experimental/ProceduralVegetationEditor/Source/ProceduralVegetation/Private/Utils/PVAttributes.h, строка 83 · function

```
PV::TAttributeView::TAttributeView(const MutableAttributeViewType & Other)
```

AST · строки 83–85

```
84 Инициализирует — : ManagedArray(Other.ManagedArray)
85 Пустое тело функции.
```

<a id="sym-312519"></a>

## PV::TAttributeView::TAttributeView

Plugins/Experimental/ProceduralVegetationEditor/Source/ProceduralVegetation/Private/Utils/PVAttributes.h, строка 89 · function

```
PV::TAttributeView::TAttributeView(const ConstAttributeViewType & Other)
```

AST · строки 89–92

```
90 Инициализирует — : ManagedArray(Other.ManagedArray)
91 Пустое тело функции.
```

<a id="sym-312520"></a>

## PV::TAttributeView::IsValid

Plugins/Experimental/ProceduralVegetationEditor/Source/ProceduralVegetation/Private/Utils/PVAttributes.h, строка 94 · function

```
bool PV::TAttributeView::IsValid() const
```

Результат определяет оператор != для левого операнда ManagedArray и правого операнда nullptr.

AST · строки 94–97

```
96 Возвращает ManagedArray != nullptr
```

<a id="sym-312521"></a>

## PV::TAttributeView::operator []

Plugins/Experimental/ProceduralVegetationEditor/Source/ProceduralVegetation/Private/Utils/PVAttributes.h, строка 99 · function

```
ElementViewType PV::TAttributeView::operator [](SizeType Index) const
```

AST · строки 99–103

```
101 Вызывает check(IsValid() && ManagedArray->IsValidIndex(Index))
102 Возвращает ElementViewType((*ManagedArray)[Index])
```

<a id="sym-312522"></a>

## PV::TAttributeView::operator bool

Plugins/Experimental/ProceduralVegetationEditor/Source/ProceduralVegetation/Private/Utils/PVAttributes.h, строка 105 · function

```
PV::TAttributeView::operator bool() const
```

Возвращает результат IsValid без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

Границы Ctags · строки 105–108

```
107 Возвращает IsValid()
```

<a id="sym-312523"></a>

## PV::TAttributeView::operator !

Plugins/Experimental/ProceduralVegetationEditor/Source/ProceduralVegetation/Private/Utils/PVAttributes.h, строка 110 · function

```
bool PV::TAttributeView::operator !() const
```

AST · строки 110–113

```
112 Возвращает !IsValid()
```

<a id="sym-312524"></a>

## PV::TAttributeView::IsValidIndex

Plugins/Experimental/ProceduralVegetationEditor/Source/ProceduralVegetation/Private/Utils/PVAttributes.h, строка 120 · function

```
bool PV::TAttributeView::IsValidIndex(SizeType Index) const
```

AST · строки 120–123

```
122 Возвращает ManagedArray && ManagedArray->IsValidIndex(Index)
```

<a id="sym-312525"></a>

## PV::TAttributeView::Find

Plugins/Experimental/ProceduralVegetationEditor/Source/ProceduralVegetation/Private/Utils/PVAttributes.h, строка 128 · function

```
int32 PV::TAttributeView::Find(const ElementType & Item) const
```

AST · строки 128–131

```
130 Возвращает ManagedArray ? ManagedArray->Find(Item) : INDEX_NONE
```

<a id="sym-312526"></a>

## PV::TAttributeView::Num

Plugins/Experimental/ProceduralVegetationEditor/Source/ProceduralVegetation/Private/Utils/PVAttributes.h, строка 133 · function

```
SizeType PV::TAttributeView::Num() const
```

AST · строки 133–136

```
135 Возвращает ManagedArray ? ManagedArray->Num() : 0
```

<a id="sym-312527"></a>

## PV::TAttributeView::begin

Plugins/Experimental/ProceduralVegetationEditor/Source/ProceduralVegetation/Private/Utils/PVAttributes.h, строка 150 · function

```
AttributeRangedForIteratorType PV::TAttributeView::begin() const
```

AST · строки 150–150

```
150 Вызывает check(ManagedArray)
150 Возвращает ManagedArray->begin()
```

<a id="sym-312528"></a>

## PV::TAttributeView::end

Plugins/Experimental/ProceduralVegetationEditor/Source/ProceduralVegetation/Private/Utils/PVAttributes.h, строка 151 · function

```
AttributeRangedForIteratorType PV::TAttributeView::end() const
```

AST · строки 151–151

```
151 Вызывает check(ManagedArray)
151 Возвращает ManagedArray->end()
```

<a id="sym-312529"></a>

## PV::TAttributeAccessor::TAttributeAccessor

Plugins/Experimental/ProceduralVegetationEditor/Source/ProceduralVegetation/Private/Utils/PVAttributes.h, строка 175 · prototype

```
PV::TAttributeAccessor::TAttributeAccessor()
```

Явное объявление · строки 175–175

```
Функция явно удалена (= delete). Использование выбранной перегрузки недопустимо.
```

<a id="sym-312530"></a>

## PV::TAttributeAccessor::TAttributeAccessor

Plugins/Experimental/ProceduralVegetationEditor/Source/ProceduralVegetation/Private/Utils/PVAttributes.h, строка 177 · function

```
PV::TAttributeAccessor::TAttributeAccessor(FManagedArrayCollection & InCollection)
```

AST · строки 177–179

```
178 Инициализирует — : Super(InCollection, AttributeName, GroupName)
179 Пустое тело функции.
```

<a id="sym-312531"></a>

## PV::TAttributeAccessor::TAttributeAccessor

Plugins/Experimental/ProceduralVegetationEditor/Source/ProceduralVegetation/Private/Utils/PVAttributes.h, строка 181 · function

```
PV::TAttributeAccessor::TAttributeAccessor(const FManagedArrayCollection & InCollection)
```

AST · строки 181–183

```
182 Инициализирует — : Super(InCollection, AttributeName, GroupName)
183 Пустое тело функции.
```

<a id="sym-312532"></a>

## PV::TAttributeAccessor::GetView

Plugins/Experimental/ProceduralVegetationEditor/Source/ProceduralVegetation/Private/Utils/PVAttributes.h, строка 185 · function

```
AttributeView PV::TAttributeAccessor::GetView()
```

AST · строки 185–188

```
187 Возвращает Super::IsValid() ? AttributeView(&Super::Get()) : AttributeView(nullptr)
```

<a id="sym-312533"></a>

## PV::TAttributeAccessor::GetConstView

Plugins/Experimental/ProceduralVegetationEditor/Source/ProceduralVegetation/Private/Utils/PVAttributes.h, строка 190 · function

```
AttributeConstView PV::TAttributeAccessor::GetConstView() const
```

AST · строки 190–193

```
192 Возвращает Super::IsValid() ? AttributeConstView(&Super::Get()) : AttributeConstView(nullptr)
```

<a id="sym-312534"></a>

## PV::TAttributeAccessor::ModifyAt

Plugins/Experimental/ProceduralVegetationEditor/Source/ProceduralVegetation/Private/Utils/PVAttributes.h, строка 195 · function

```
InElementViewType PV::TAttributeAccessor::ModifyAt(int32 Index)
```

AST · строки 195–199

```
197 Объявляет — ManagedArrayType& MutableArray = Super::Modify();
198 Возвращает InElementViewType(MutableArray[Index])
```

<a id="sym-312535"></a>

## PV::TAttributeAccessor::operator []

Plugins/Experimental/ProceduralVegetationEditor/Source/ProceduralVegetation/Private/Utils/PVAttributes.h, строка 201 · function

```
InElementConstViewType PV::TAttributeAccessor::operator [](int32 Index) const
```

AST · строки 201–204

```
203 Возвращает InElementConstViewType(Super::operator[](Index))
```

<a id="sym-312536"></a>

## PV::TAttributeDefinition::FindAttribute

Plugins/Experimental/ProceduralVegetationEditor/Source/ProceduralVegetation/Private/Utils/PVAttributes.h, строка 232 · function

```
AttributeConstView PV::TAttributeDefinition::FindAttribute(const FManagedArrayCollection & InCollection)
```

AST · строки 232–235

```
234 Возвращает AttributeConstView(InCollection.FindAttributeTyped<AttributeType>(AttributeName, GroupName))
```

<a id="sym-312537"></a>

## PV::TAttributeDefinition::FindAttribute

Plugins/Experimental/ProceduralVegetationEditor/Source/ProceduralVegetation/Private/Utils/PVAttributes.h, строка 241 · function

```
AttributeView PV::TAttributeDefinition::FindAttribute(FManagedArrayCollection & InCollection)
```

AST · строки 241–244

```
243 Возвращает AttributeView(InCollection.FindAttributeTyped<AttributeType>(AttributeName, GroupName))
```

<a id="sym-312538"></a>

## PV::TAttributeDefinition::GetAttribute

Plugins/Experimental/ProceduralVegetationEditor/Source/ProceduralVegetation/Private/Utils/PVAttributes.h, строка 250 · function

```
AttributeConstView PV::TAttributeDefinition::GetAttribute(const FManagedArrayCollection & InCollection)
```

AST · строки 250–255

```
252 Объявляет — AttributeConstView AttributeView = FindAttribute(InCollection);
253 Вызывает check(AttributeView.IsValid())
254 Возвращает AttributeView
```

<a id="sym-312539"></a>

## PV::TAttributeDefinition::GetAttribute

Plugins/Experimental/ProceduralVegetationEditor/Source/ProceduralVegetation/Private/Utils/PVAttributes.h, строка 261 · function

```
AttributeView PV::TAttributeDefinition::GetAttribute(FManagedArrayCollection & InCollection)
```

AST · строки 261–266

```
263 Объявляет — AttributeView AttributeView = FindAttribute(InCollection);
264 Вызывает check(AttributeView.IsValid())
265 Возвращает AttributeView
```

<a id="sym-312540"></a>

## PV::TAttributeDefinition::AddAttribute

Plugins/Experimental/ProceduralVegetationEditor/Source/ProceduralVegetation/Private/Utils/PVAttributes.h, строка 272 · function

```
AttributeView PV::TAttributeDefinition::AddAttribute(FManagedArrayCollection & InCollection)
```

AST · строки 272–275

```
274 Возвращает AttributeView(&InCollection.AddAttribute<AttributeType>(AttributeName, GroupName))
```

<a id="sym-312541"></a>

## PV::TAttributeDefinition::AddAttribute

Plugins/Experimental/ProceduralVegetationEditor/Source/ProceduralVegetation/Private/Utils/PVAttributes.h, строка 282 · function

```
AttributeView PV::TAttributeDefinition::AddAttribute(FManagedArrayCollection & InCollection,const AttributeType & DefaultValue)
```

AST · строки 282–296

```
284 Объявляет — AttributeView AttributeView = FindAttribute(InCollection);
285 Если (AttributeView.IsValid())
287   Возвращает AttributeView
290 Записывает в AttributeView значение AddAttribute(InCollection)
291 Цикл — for (int32 i = 0; i < AttributeView.Num(); ++i)
293   Записывает в AttributeView[i] значение DefaultValue
295 Возвращает AttributeView
```

<a id="sym-312542"></a>

## PV::TAttributeDefinition::HasAttribute

Plugins/Experimental/ProceduralVegetationEditor/Source/ProceduralVegetation/Private/Utils/PVAttributes.h, строка 301 · function

```
bool PV::TAttributeDefinition::HasAttribute(const FManagedArrayCollection & InCollection)
```

Возвращает результат InCollection.HasAttribute с аргументами AttributeName, GroupName. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 301–304

```
303 Возвращает InCollection.HasAttribute(AttributeName, GroupName)
```

<a id="sym-312543"></a>

## PV::TAttributeDefinition::CopyAttribute

Plugins/Experimental/ProceduralVegetationEditor/Source/ProceduralVegetation/Private/Utils/PVAttributes.h, строка 309 · function

```
void PV::TAttributeDefinition::CopyAttribute(const FManagedArrayCollection & SourceCollection,FManagedArrayCollection & DestCollection)
```

AST · строки 309–317

```
311 Если (!SourceCollection.HasAttribute(AttributeName, GroupName))
313   Завершает вызов без значения
316 Вызывает DestCollection.CopyAttribute(SourceCollection, AttributeName, GroupName)
```

<a id="sym-312544"></a>

## PV::TFixedSizeArrayHelper::TFixedSizeArrayHelper

Plugins/Experimental/ProceduralVegetationEditor/Source/ProceduralVegetation/Private/Utils/PVAttributes.h, строка 329 · prototype

```
PV::TFixedSizeArrayHelper::TFixedSizeArrayHelper()
```

Явное объявление · строки 329–329

```
Функция явно удалена (= delete). Использование выбранной перегрузки недопустимо.
```

<a id="sym-312545"></a>

## PV::TFixedSizeArrayHelper::GetFixedArray

Plugins/Experimental/ProceduralVegetationEditor/Source/ProceduralVegetation/Private/Utils/PVAttributes.h, строка 331 · function

```
MutableArrayType & PV::TFixedSizeArrayHelper::GetFixedArray(MutableArrayType & InMutableArray,const ConstArrayType & InDefaultData)
```

Границы Ctags · строки 331–344

```
333 Если (InMutableArray.Num() < InDefaultData.Num())
335   Объявляет — const int32 FirstIndex = InMutableArray.Num();
336   Вызывает InMutableArray.SetNum(InDefaultData.Num())
337   Цикл — for (int32 i = FirstIndex; i < InDefaultData.Num(); ++i)
339     Записывает в InMutableArray[i] значение InDefaultData[i]
343 Возвращает InMutableArray
```

<a id="sym-312546"></a>

## PV::TFixedSizeArrayHelper::GetFixedArray

Plugins/Experimental/ProceduralVegetationEditor/Source/ProceduralVegetation/Private/Utils/PVAttributes.h, строка 346 · function

```
ConstArrayType & PV::TFixedSizeArrayHelper::GetFixedArray(ConstArrayType & InConstArray,const ConstArrayType & InDefaultData)
```

Границы Ctags · строки 346–353

```
348 Если (InConstArray.Num() < InDefaultData.Num())
350   Возвращает InDefaultData
352 Возвращает InConstArray
```

<a id="sym-312547"></a>

## PV::ValidateAttributeCollection

Plugins/Experimental/ProceduralVegetationEditor/Source/ProceduralVegetation/Private/Utils/PVAttributes.h, строка 358 · function

```
bool PV::ValidateAttributeCollection(TAttributeViews...Attributes)
```

AST · строки 358–393

```
360 Объявляет — TMap<FName, int32> GroupSizes;
361 Вызывает GroupSizes.Reserve(sizeof...(TAttributeViews))
363 Объявляет — bool bIsValid = true;
364 Объявляет — auto AddEntry = [&GroupSizes, &bIsValid](auto Attr) { if (!Attr.IsValid()) { bIsValid = false; return; } if (Attr.Num() == 0) { bIsValid = false; return; } const FName GroupName = std::remove_reference_t<decltype(Attr)>::GroupName; const int32 Size = Attr.Num(); if (const int32* ExistingSize = GroupSizes.Find(GroupName)) { bIsValid &= (*ExistingSize == Size); } else { GroupSizes.Add(GroupName, Size); } };
390 Операция — (AddEntry(Attributes), ...)
392 Возвращает bIsValid
```

<a id="sym-312548"></a>

## PV::ValidateAttributeCollection::__anon3096f5b30102

Plugins/Experimental/ProceduralVegetationEditor/Source/ProceduralVegetation/Private/Utils/PVAttributes.h, строка 365 · function

```
PV::ValidateAttributeCollection::__anon3096f5b30102(auto Attr)
```

Лямбда AST · строки 365–388

```
364 Захват лямбды — [&GroupSizes, &bIsValid]
366 Если (!Attr.IsValid())
368   Записывает в bIsValid значение false
369   Завершает вызов без значения
372 Если (Attr.Num() == 0)
374   Записывает в bIsValid значение false
375   Завершает вызов без значения
378 Объявляет — const FName GroupName = std::remove_reference_t<decltype(Attr)>::GroupName;
379 Объявляет — const int32 Size = Attr.Num();
380 Если (const int32* ExistingSize = GroupSizes.Find(GroupName))
382   Обновляет bIsValid операцией &= с (*ExistingSize == Size)
384 Иначе
386   Вызывает GroupSizes.Add(GroupName, Size)
```

<a id="sym-312549"></a>

## PV::PV_DEFINE_ATTRIBUTE

Plugins/Experimental/ProceduralVegetationEditor/Source/ProceduralVegetation/Private/Utils/PVAttributes.h, строка 405 · prototype

```
PV::PV_DEFINE_ATTRIBUTE(BranchParents,TArray<int32>,AttributeNames::BranchParentsStr,GroupNames::BranchGroupStr)
```

[Одноимённые определения макроса](macros.md#macro-1674)

Комментарий исходника

```
Branch Attributes
```

<a id="sym-312550"></a>

## PV::PV_DEFINE_ATTRIBUTE

Plugins/Experimental/ProceduralVegetationEditor/Source/ProceduralVegetation/Private/Utils/PVAttributes.h, строка 406 · prototype

```
PV::PV_DEFINE_ATTRIBUTE(BranchChildren,TArray<int32>,AttributeNames::BranchChildrenStr,GroupNames::BranchGroupStr)
```

[Одноимённые определения макроса](macros.md#macro-1674)

<a id="sym-312551"></a>

## PV::PV_DEFINE_ATTRIBUTE

Plugins/Experimental/ProceduralVegetationEditor/Source/ProceduralVegetation/Private/Utils/PVAttributes.h, строка 407 · prototype

```
PV::PV_DEFINE_ATTRIBUTE(BranchPoints,TArray<int32>,AttributeNames::BranchPointsStr,GroupNames::BranchGroupStr)
```

[Одноимённые определения макроса](macros.md#macro-1674)

<a id="sym-312552"></a>

## PV::PV_DEFINE_ATTRIBUTE

Plugins/Experimental/ProceduralVegetationEditor/Source/ProceduralVegetation/Private/Utils/PVAttributes.h, строка 408 · prototype

```
PV::PV_DEFINE_ATTRIBUTE(BranchNumber,int32,AttributeNames::BranchNumberStr,GroupNames::BranchGroupStr)
```

[Одноимённые определения макроса](macros.md#macro-1674)

<a id="sym-312553"></a>

## PV::PV_DEFINE_ATTRIBUTE

Plugins/Experimental/ProceduralVegetationEditor/Source/ProceduralVegetation/Private/Utils/PVAttributes.h, строка 409 · prototype

```
PV::PV_DEFINE_ATTRIBUTE(BranchSourceBudNumber,int32,AttributeNames::BranchSourceBudNumberStr,GroupNames::BranchGroupStr)
```

[Одноимённые определения макроса](macros.md#macro-1674)

<a id="sym-312554"></a>

## PV::PV_DEFINE_ATTRIBUTE

Plugins/Experimental/ProceduralVegetationEditor/Source/ProceduralVegetation/Private/Utils/PVAttributes.h, строка 410 · prototype

```
PV::PV_DEFINE_ATTRIBUTE(BranchFoliageIDs,TArray<int32>,AttributeNames::BranchFoliageIDsStr,GroupNames::BranchGroupStr)
```

[Одноимённые определения макроса](macros.md#macro-1674)

<a id="sym-312555"></a>

## PV::PV_DEFINE_ATTRIBUTE

Plugins/Experimental/ProceduralVegetationEditor/Source/ProceduralVegetation/Private/Utils/PVAttributes.h, строка 411 · prototype

```
PV::PV_DEFINE_ATTRIBUTE(BranchUVMaterial,int32,AttributeNames::BranchUVMaterialStr,GroupNames::BranchGroupStr)
```

[Одноимённые определения макроса](macros.md#macro-1674)

<a id="sym-312556"></a>

## PV::PV_DEFINE_ATTRIBUTE

Plugins/Experimental/ProceduralVegetationEditor/Source/ProceduralVegetation/Private/Utils/PVAttributes.h, строка 412 · prototype

```
PV::PV_DEFINE_ATTRIBUTE(BranchHierarchyNumber,int32,AttributeNames::BranchHierarchyNumberStr,GroupNames::BranchGroupStr)
```

[Одноимённые определения макроса](macros.md#macro-1674)

<a id="sym-312557"></a>

## PV::PV_DEFINE_ATTRIBUTE

Plugins/Experimental/ProceduralVegetationEditor/Source/ProceduralVegetation/Private/Utils/PVAttributes.h, строка 413 · prototype

```
PV::PV_DEFINE_ATTRIBUTE(BranchSimulationGroupIndex,int32,AttributeNames::BranchSimulationGroupIndexStr,GroupNames::BranchGroupStr)
```

[Одноимённые определения макроса](macros.md#macro-1674)

<a id="sym-312558"></a>

## PV::PV_DEFINE_ATTRIBUTE

Plugins/Experimental/ProceduralVegetationEditor/Source/ProceduralVegetation/Private/Utils/PVAttributes.h, строка 414 · prototype

```
PV::PV_DEFINE_ATTRIBUTE(BranchPlantNumber,int32,AttributeNames::PlantNumberStr,GroupNames::BranchGroupStr)
```

[Одноимённые определения макроса](macros.md#macro-1674)

<a id="sym-312559"></a>

## PV::PV_DEFINE_ATTRIBUTE

Plugins/Experimental/ProceduralVegetationEditor/Source/ProceduralVegetation/Private/Utils/PVAttributes.h, строка 415 · prototype

```
PV::PV_DEFINE_ATTRIBUTE(BranchParentNumber,int32,AttributeNames::BranchParentNumberStr,GroupNames::BranchGroupStr)
```

[Одноимённые определения макроса](macros.md#macro-1674)

<a id="sym-312560"></a>

## PV::PV_DEFINE_ATTRIBUTE

Plugins/Experimental/ProceduralVegetationEditor/Source/ProceduralVegetation/Private/Utils/PVAttributes.h, строка 418 · prototype

```
PV::PV_DEFINE_ATTRIBUTE(PointPosition,FVector3f,AttributeNames::PointPositionStr,GroupNames::PointGroupStr)
```

[Одноимённые определения макроса](macros.md#macro-1674)

Комментарий исходника

```
Point Attributes
```

<a id="sym-312561"></a>

## PV::PV_DEFINE_ATTRIBUTE

Plugins/Experimental/ProceduralVegetationEditor/Source/ProceduralVegetation/Private/Utils/PVAttributes.h, строка 419 · prototype

```
PV::PV_DEFINE_ATTRIBUTE(PointLengthFromRoot,float,AttributeNames::LengthFromRootStr,GroupNames::PointGroupStr)
```

[Одноимённые определения макроса](macros.md#macro-1674)

<a id="sym-312562"></a>

## PV::PV_DEFINE_ATTRIBUTE

Plugins/Experimental/ProceduralVegetationEditor/Source/ProceduralVegetation/Private/Utils/PVAttributes.h, строка 420 · prototype

```
PV::PV_DEFINE_ATTRIBUTE(PointLengthFromSeed,float,AttributeNames::LengthFromSeedStr,GroupNames::PointGroupStr)
```

[Одноимённые определения макроса](macros.md#macro-1674)

<a id="sym-312563"></a>

## PV::PV_DEFINE_ATTRIBUTE

Plugins/Experimental/ProceduralVegetationEditor/Source/ProceduralVegetation/Private/Utils/PVAttributes.h, строка 421 · prototype

```
PV::PV_DEFINE_ATTRIBUTE(PointScale,float,AttributeNames::PointScaleStr,GroupNames::PointGroupStr)
```

[Одноимённые определения макроса](macros.md#macro-1674)

<a id="sym-312564"></a>

## PV::PV_DEFINE_ATTRIBUTE

Plugins/Experimental/ProceduralVegetationEditor/Source/ProceduralVegetation/Private/Utils/PVAttributes.h, строка 422 · prototype

```
PV::PV_DEFINE_ATTRIBUTE(PointTextureCoordV,float,AttributeNames::TextureCoordVStr,GroupNames::PointGroupStr)
```

[Одноимённые определения макроса](macros.md#macro-1674)

<a id="sym-312565"></a>

## PV::PV_DEFINE_ATTRIBUTE

Plugins/Experimental/ProceduralVegetationEditor/Source/ProceduralVegetation/Private/Utils/PVAttributes.h, строка 423 · prototype

```
PV::PV_DEFINE_ATTRIBUTE(PointTextureCoordUOffset,float,AttributeNames::TextureCoordUOffsetStr,GroupNames::PointGroupStr)
```

[Одноимённые определения макроса](macros.md#macro-1674)

<a id="sym-312566"></a>

## PV::PV_DEFINE_ATTRIBUTE

Plugins/Experimental/ProceduralVegetationEditor/Source/ProceduralVegetation/Private/Utils/PVAttributes.h, строка 424 · prototype

```
PV::PV_DEFINE_ATTRIBUTE(PointURange,FVector2f,AttributeNames::URangeStr,GroupNames::PointGroupStr)
```

[Одноимённые определения макроса](macros.md#macro-1674)

<a id="sym-312567"></a>

## PV::PV_DEFINE_ATTRIBUTE

Plugins/Experimental/ProceduralVegetationEditor/Source/ProceduralVegetation/Private/Utils/PVAttributes.h, строка 425 · prototype

```
PV::PV_DEFINE_ATTRIBUTE(PointHullGradient,float,AttributeNames::HullGradientStr,GroupNames::PointGroupStr)
```

[Одноимённые определения макроса](macros.md#macro-1674)

<a id="sym-312568"></a>

## PV::PV_DEFINE_ATTRIBUTE

Plugins/Experimental/ProceduralVegetationEditor/Source/ProceduralVegetation/Private/Utils/PVAttributes.h, строка 426 · prototype

```
PV::PV_DEFINE_ATTRIBUTE(PointMainTrunkGradient,float,AttributeNames::MainTrunkGradientStr,GroupNames::PointGroupStr)
```

[Одноимённые определения макроса](macros.md#macro-1674)

<a id="sym-312569"></a>

## PV::PV_DEFINE_ATTRIBUTE

Plugins/Experimental/ProceduralVegetationEditor/Source/ProceduralVegetation/Private/Utils/PVAttributes.h, строка 427 · prototype

```
PV::PV_DEFINE_ATTRIBUTE(PointGroundGradient,float,AttributeNames::GroundGradientStr,GroupNames::PointGroupStr)
```

[Одноимённые определения макроса](macros.md#macro-1674)

<a id="sym-312570"></a>

## PV::PV_DEFINE_ATTRIBUTE

Plugins/Experimental/ProceduralVegetationEditor/Source/ProceduralVegetation/Private/Utils/PVAttributes.h, строка 428 · prototype

```
PV::PV_DEFINE_ATTRIBUTE(PointScaleGradient,float,AttributeNames::PointScaleGradientStr,GroupNames::PointGroupStr)
```

[Одноимённые определения макроса](macros.md#macro-1674)

<a id="sym-312571"></a>

## PV::PV_DEFINE_ATTRIBUTE

Plugins/Experimental/ProceduralVegetationEditor/Source/ProceduralVegetation/Private/Utils/PVAttributes.h, строка 429 · prototype

```
PV::PV_DEFINE_ATTRIBUTE(PointPlantGradient,float,AttributeNames::PlantGradientStr,GroupNames::PointGroupStr)
```

[Одноимённые определения макроса](macros.md#macro-1674)

<a id="sym-312572"></a>

## PV::PV_DEFINE_ATTRIBUTE

Plugins/Experimental/ProceduralVegetationEditor/Source/ProceduralVegetation/Private/Utils/PVAttributes.h, строка 430 · prototype

```
PV::PV_DEFINE_ATTRIBUTE(PointBudNumber,int32,AttributeNames::BudNumberStr,GroupNames::PointGroupStr)
```

[Одноимённые определения макроса](macros.md#macro-1674)

<a id="sym-312573"></a>

## PV::PV_DEFINE_ATTRIBUTE

Plugins/Experimental/ProceduralVegetationEditor/Source/ProceduralVegetation/Private/Utils/PVAttributes.h, строка 431 · prototype

```
PV::PV_DEFINE_ATTRIBUTE(PointNjordPixelIndex,float,AttributeNames::NjordPixelIndexStr,GroupNames::PointGroupStr)
```

[Одноимённые определения макроса](macros.md#macro-1674)

<a id="sym-312574"></a>

## PV::PV_DEFINE_ATTRIBUTE

Plugins/Experimental/ProceduralVegetationEditor/Source/ProceduralVegetation/Private/Utils/PVAttributes.h, строка 432 · prototype

```
PV::PV_DEFINE_ATTRIBUTE(PointSeedPScale,float,AttributeNames::SeedPScaleStr,GroupNames::PointGroupStr)
```

[Одноимённые определения макроса](macros.md#macro-1674)

<a id="sym-312575"></a>

## PV::PV_DEFINE_ATTRIBUTE

Plugins/Experimental/ProceduralVegetationEditor/Source/ProceduralVegetation/Private/Utils/PVAttributes.h, строка 433 · prototype

```
PV::PV_DEFINE_ATTRIBUTE(PointSeedPScaleRatio,float,AttributeNames::SeedPScaleRatioStr,GroupNames::PointGroupStr)
```

[Одноимённые определения макроса](macros.md#macro-1674)

<a id="sym-312576"></a>

## PV::TBudLightDetectedView::TBudLightDetectedView

Plugins/Experimental/ProceduralVegetationEditor/Source/ProceduralVegetation/Private/Utils/PVAttributes.h, строка 448 · prototype

```
PV::TBudLightDetectedView::TBudLightDetectedView()
```

Явное объявление · строки 448–448

```
Функция явно удалена (= delete). Использование выбранной перегрузки недопустимо.
```

<a id="sym-312577"></a>

## PV::TBudLightDetectedView::TBudLightDetectedView

Plugins/Experimental/ProceduralVegetationEditor/Source/ProceduralVegetation/Private/Utils/PVAttributes.h, строка 449 · function

```
PV::TBudLightDetectedView::TBudLightDetectedView(ArrayType & InData)
```

AST · строки 449–456

```
450 Инициализирует — : Array(TFixedSizeArrayHelper<TFloatType>::GetFixedArray(InData, DefaultData)) , Availible(Array[0]) , Resource(Array[1]) , Branch(Array[2]) , Collision(Array[3])
455 Пустое тело функции.
```

<a id="sym-312578"></a>

## PV::PV_DEFINE_STRUCTURED_ATTRIBUTE

Plugins/Experimental/ProceduralVegetationEditor/Source/ProceduralVegetation/Private/Utils/PVAttributes.h, строка 460 · prototype

```
PV::PV_DEFINE_STRUCTURED_ATTRIBUTE(BudLightDetected,TArray<float>,FBudLightDetectedView,FBudLightDetectedConstView,AttributeNames::BudLightDetectedStr,GroupNames::PointGroupStr)
```

[Одноимённые определения макроса](macros.md#macro-1675)

<a id="sym-312579"></a>

## PV::TBudLateralMeristemView::TBudLateralMeristemView

Plugins/Experimental/ProceduralVegetationEditor/Source/ProceduralVegetation/Private/Utils/PVAttributes.h, строка 478 · prototype

```
PV::TBudLateralMeristemView::TBudLateralMeristemView()
```

Явное объявление · строки 478–478

```
Функция явно удалена (= delete). Использование выбранной перегрузки недопустимо.
```

<a id="sym-312580"></a>

## PV::TBudLateralMeristemView::TBudLateralMeristemView

Plugins/Experimental/ProceduralVegetationEditor/Source/ProceduralVegetation/Private/Utils/PVAttributes.h, строка 479 · function

```
PV::TBudLateralMeristemView::TBudLateralMeristemView(ArrayType & InData)
```

AST · строки 479–489

```
480 Инициализирует — : Array(TFixedSizeArrayHelper<TFloatType>::GetFixedArray(InData, DefaultData)) , LateralMeristem(Array[0]) , Multiplier(Array[1]) , Inactive(Array[2]) , Davinci(Array[3]) , ParentDot(Array[4]) , RootDistance(Array[5]) , Degredation(Array[6])
488 Пустое тело функции.
```

<a id="sym-312581"></a>

## PV::PV_DEFINE_STRUCTURED_ATTRIBUTE

Plugins/Experimental/ProceduralVegetationEditor/Source/ProceduralVegetation/Private/Utils/PVAttributes.h, строка 493 · prototype

```
PV::PV_DEFINE_STRUCTURED_ATTRIBUTE(BudLateralMeristem,TArray<float>,FBudLateralMeristemView,FBudLateralMeristemConstView,AttributeNames::BudLateralMeristemStr,GroupNames::PointGroupStr)
```

[Одноимённые определения макроса](macros.md#macro-1675)

<a id="sym-312582"></a>

## PV::TBudHormoneLevelsView::TBudHormoneLevelsView

Plugins/Experimental/ProceduralVegetationEditor/Source/ProceduralVegetation/Private/Utils/PVAttributes.h, строка 510 · prototype

```
PV::TBudHormoneLevelsView::TBudHormoneLevelsView()
```

Явное объявление · строки 510–510

```
Функция явно удалена (= delete). Использование выбранной перегрузки недопустимо.
```

<a id="sym-312583"></a>

## PV::TBudHormoneLevelsView::TBudHormoneLevelsView

Plugins/Experimental/ProceduralVegetationEditor/Source/ProceduralVegetation/Private/Utils/PVAttributes.h, строка 511 · function

```
PV::TBudHormoneLevelsView::TBudHormoneLevelsView(ArrayType & InData)
```

AST · строки 511–520

```
512 Инициализирует — : Array(TFixedSizeArrayHelper<TFloatType>::GetFixedArray(InData, DefaultData)) , Apical(Array[0]) , Axillary(Array[1]) , AxillaryInhibition(Array[2]) , Radical(Array[3]) , Ethylene(Array[4]) , Cytokinin(Array[5])
519 Пустое тело функции.
```

<a id="sym-312584"></a>

## PV::PV_DEFINE_STRUCTURED_ATTRIBUTE

Plugins/Experimental/ProceduralVegetationEditor/Source/ProceduralVegetation/Private/Utils/PVAttributes.h, строка 524 · prototype

```
PV::PV_DEFINE_STRUCTURED_ATTRIBUTE(BudHormoneLevels,TArray<float>,FBudHormoneLevelsView,FBudHormoneLevelsConstView,AttributeNames::BudHormoneLevelsStr,GroupNames::PointGroupStr)
```

[Одноимённые определения макроса](macros.md#macro-1675)

<a id="sym-312585"></a>

## PV::TBudDirectionView::TBudDirectionView

Plugins/Experimental/ProceduralVegetationEditor/Source/ProceduralVegetation/Private/Utils/PVAttributes.h, строка 541 · prototype

```
PV::TBudDirectionView::TBudDirectionView()
```

Явное объявление · строки 541–541

```
Функция явно удалена (= delete). Использование выбранной перегрузки недопустимо.
```

<a id="sym-312586"></a>

## PV::TBudDirectionView::TBudDirectionView

Plugins/Experimental/ProceduralVegetationEditor/Source/ProceduralVegetation/Private/Utils/PVAttributes.h, строка 542 · function

```
PV::TBudDirectionView::TBudDirectionView(ArrayType & InData)
```

AST · строки 542–551

```
543 Инициализирует — : Array(TFixedSizeArrayHelper<TVec3Type>::GetFixedArray(InData, DefaultData)) , Apical(Array[0]) , Axillary(Array[1]) , LightOptimal(Array[2]) , LightSubOptimal(Array[3]) , GuideCurve(Array[4]) , UpVector(Array[5])
550 Пустое тело функции.
```

<a id="sym-312587"></a>

## PV::PV_DEFINE_STRUCTURED_ATTRIBUTE

Plugins/Experimental/ProceduralVegetationEditor/Source/ProceduralVegetation/Private/Utils/PVAttributes.h, строка 555 · prototype

```
PV::PV_DEFINE_STRUCTURED_ATTRIBUTE(BudDirection,TArray<FVector3f>,FBudDirectionView,FBudDirectionConstView,AttributeNames::BudDirectionStr,GroupNames::PointGroupStr)
```

[Одноимённые определения макроса](macros.md#macro-1675)

<a id="sym-312588"></a>

## PV::TBudStatusView::TBudStatusView

Plugins/Experimental/ProceduralVegetationEditor/Source/ProceduralVegetation/Private/Utils/PVAttributes.h, строка 576 · prototype

```
PV::TBudStatusView::TBudStatusView()
```

Явное объявление · строки 576–576

```
Функция явно удалена (= delete). Использование выбранной перегрузки недопустимо.
```

<a id="sym-312589"></a>

## PV::TBudStatusView::TBudStatusView

Plugins/Experimental/ProceduralVegetationEditor/Source/ProceduralVegetation/Private/Utils/PVAttributes.h, строка 577 · function

```
PV::TBudStatusView::TBudStatusView(ArrayType & InData)
```

AST · строки 577–590

```
578 Инициализирует — : Array(TFixedSizeArrayHelper<TIntType>::GetFixedArray(InData, DefaultData)) , ApicalMeristem(Array[0]) , Codominant(Array[1]) , Axillary(Array[2]) , Seed(Array[3]) , Dormant(Array[4]) , Triggered(Array[5]) , NumTriggered(Array[6]) , Inactive(Array[7]) , BrokenTip(Array[8]) , Broken(Array[9])
589 Пустое тело функции.
```

<a id="sym-312590"></a>

## PV::PV_DEFINE_STRUCTURED_ATTRIBUTE

Plugins/Experimental/ProceduralVegetationEditor/Source/ProceduralVegetation/Private/Utils/PVAttributes.h, строка 594 · prototype

```
PV::PV_DEFINE_STRUCTURED_ATTRIBUTE(BudStatus,TArray<int32>,FBudStatusView,FBudStatusConstView,AttributeNames::BudStatusStr,GroupNames::PointGroupStr)
```

[Одноимённые определения макроса](macros.md#macro-1675)

<a id="sym-312591"></a>

## PV::TBudDevelopmentView::TBudDevelopmentView

Plugins/Experimental/ProceduralVegetationEditor/Source/ProceduralVegetation/Private/Utils/PVAttributes.h, строка 611 · prototype

```
PV::TBudDevelopmentView::TBudDevelopmentView()
```

Явное объявление · строки 611–611

```
Функция явно удалена (= delete). Использование выбранной перегрузки недопустимо.
```

<a id="sym-312592"></a>

## PV::TBudDevelopmentView::TBudDevelopmentView

Plugins/Experimental/ProceduralVegetationEditor/Source/ProceduralVegetation/Private/Utils/PVAttributes.h, строка 612 · function

```
PV::TBudDevelopmentView::TBudDevelopmentView(ArrayType & InData)
```

AST · строки 612–621

```
613 Инициализирует — : Array(TFixedSizeArrayHelper<TIntType>::GetFixedArray(InData, DefaultData)) , Generation(Array[0]) , BudAge(Array[1]) , BranchAge(Array[2]) , AgeSenescense(Array[3]) , LightSenescense(Array[4]) , RelativeBudAge(Array[5])
620 Пустое тело функции.
```

<a id="sym-312593"></a>

## PV::PV_DEFINE_STRUCTURED_ATTRIBUTE

Plugins/Experimental/ProceduralVegetationEditor/Source/ProceduralVegetation/Private/Utils/PVAttributes.h, строка 625 · prototype

```
PV::PV_DEFINE_STRUCTURED_ATTRIBUTE(BudDevelopment,TArray<int32>,FBudDevelopmentView,FBudDevelopmentConstView,AttributeNames::BudDevelopmentStr,GroupNames::PointGroupStr)
```

[Одноимённые определения макроса](macros.md#macro-1675)

<a id="sym-312594"></a>

## PV::PV_DEFINE_ATTRIBUTE

Plugins/Experimental/ProceduralVegetationEditor/Source/ProceduralVegetation/Private/Utils/PVAttributes.h, строка 628 · prototype

```
PV::PV_DEFINE_ATTRIBUTE(FoliageNameID,int32,AttributeNames::FoliageNameIDStr,GroupNames::FoliageGroupStr)
```

[Одноимённые определения макроса](macros.md#macro-1674)

Комментарий исходника

```
Foliage Attributes
```

<a id="sym-312595"></a>

## PV::PV_DEFINE_ATTRIBUTE

Plugins/Experimental/ProceduralVegetationEditor/Source/ProceduralVegetation/Private/Utils/PVAttributes.h, строка 629 · prototype

```
PV::PV_DEFINE_ATTRIBUTE(FoliageBranchID,int32,AttributeNames::FoliageBranchIDStr,GroupNames::FoliageGroupStr)
```

[Одноимённые определения макроса](macros.md#macro-1674)

<a id="sym-312596"></a>

## PV::PV_DEFINE_ATTRIBUTE

Plugins/Experimental/ProceduralVegetationEditor/Source/ProceduralVegetation/Private/Utils/PVAttributes.h, строка 630 · prototype

```
PV::PV_DEFINE_ATTRIBUTE(FoliagePivotPoint,FVector3f,AttributeNames::FoliagePivotPointStr,GroupNames::FoliageGroupStr)
```

[Одноимённые определения макроса](macros.md#macro-1674)

<a id="sym-312597"></a>

## PV::PV_DEFINE_ATTRIBUTE

Plugins/Experimental/ProceduralVegetationEditor/Source/ProceduralVegetation/Private/Utils/PVAttributes.h, строка 631 · prototype

```
PV::PV_DEFINE_ATTRIBUTE(FoliageUpVector,FVector3f,AttributeNames::FoliageUPVectorStr,GroupNames::FoliageGroupStr)
```

[Одноимённые определения макроса](macros.md#macro-1674)

<a id="sym-312598"></a>

## PV::PV_DEFINE_ATTRIBUTE

Plugins/Experimental/ProceduralVegetationEditor/Source/ProceduralVegetation/Private/Utils/PVAttributes.h, строка 632 · prototype

```
PV::PV_DEFINE_ATTRIBUTE(FoliageNormalVector,FVector3f,AttributeNames::FoliageNormalVectorStr,GroupNames::FoliageGroupStr)
```

[Одноимённые определения макроса](macros.md#macro-1674)

<a id="sym-312599"></a>

## PV::PV_DEFINE_ATTRIBUTE

Plugins/Experimental/ProceduralVegetationEditor/Source/ProceduralVegetation/Private/Utils/PVAttributes.h, строка 633 · prototype

```
PV::PV_DEFINE_ATTRIBUTE(FoliageScale,float,AttributeNames::FoliageScaleStr,GroupNames::FoliageGroupStr)
```

[Одноимённые определения макроса](macros.md#macro-1674)

<a id="sym-312600"></a>

## PV::PV_DEFINE_ATTRIBUTE

Plugins/Experimental/ProceduralVegetationEditor/Source/ProceduralVegetation/Private/Utils/PVAttributes.h, строка 634 · prototype

```
PV::PV_DEFINE_ATTRIBUTE(FoliageLengthFromRoot,float,AttributeNames::FoliageLengthFromRootStr,GroupNames::FoliageGroupStr)
```

[Одноимённые определения макроса](macros.md#macro-1674)

<a id="sym-312601"></a>

## PV::PV_DEFINE_ATTRIBUTE

Plugins/Experimental/ProceduralVegetationEditor/Source/ProceduralVegetation/Private/Utils/PVAttributes.h, строка 635 · prototype

```
PV::PV_DEFINE_ATTRIBUTE(FoliageParentBoneID,int32,AttributeNames::FoliageParentBoneIDStr,GroupNames::FoliageGroupStr)
```

[Одноимённые определения макроса](macros.md#macro-1674)

<a id="sym-312602"></a>

## PV::PV_DEFINE_ATTRIBUTE

Plugins/Experimental/ProceduralVegetationEditor/Source/ProceduralVegetation/Private/Utils/PVAttributes.h, строка 638 · prototype

```
PV::PV_DEFINE_ATTRIBUTE(FoliageName,FString,AttributeNames::FoliageNameStr,GroupNames::FoliageNamesGroupStr)
```

[Одноимённые определения макроса](macros.md#macro-1674)

Комментарий исходника

```
FoliageNames Attributes
```

<a id="sym-312603"></a>

## PV::PV_DEFINE_ATTRIBUTE

Plugins/Experimental/ProceduralVegetationEditor/Source/ProceduralVegetation/Private/Utils/PVAttributes.h, строка 641 · prototype

```
PV::PV_DEFINE_ATTRIBUTE(DetailLeafPhyllotaxy,TArray<float>,AttributeNames::LeafPhyllotaxyStr,GroupNames::DetailsGroupStr)
```

[Одноимённые определения макроса](macros.md#macro-1674)

Комментарий исходника

```
Details Attributes
```

<a id="sym-312604"></a>

## PV::PV_DEFINE_ATTRIBUTE

Plugins/Experimental/ProceduralVegetationEditor/Source/ProceduralVegetation/Private/Utils/PVAttributes.h, строка 642 · prototype

```
PV::PV_DEFINE_ATTRIBUTE(DetailFoliagePath,FString,AttributeNames::FoliagePathStr,GroupNames::DetailsGroupStr)
```

[Одноимённые определения макроса](macros.md#macro-1674)

<a id="sym-312605"></a>

## PV::PV_DEFINE_ATTRIBUTE

Plugins/Experimental/ProceduralVegetationEditor/Source/ProceduralVegetation/Private/Utils/PVAttributes.h, строка 643 · prototype

```
PV::PV_DEFINE_ATTRIBUTE(DetailGuid,FGuid,AttributeNames::GuidStr,GroupNames::DetailsGroupStr)
```

[Одноимённые определения макроса](macros.md#macro-1674)

<a id="sym-312606"></a>

## PV::TDetailLeafGrowthView::TDetailLeafGrowthView

Plugins/Experimental/ProceduralVegetationEditor/Source/ProceduralVegetation/Private/Utils/PVAttributes.h, строка 661 · prototype

```
PV::TDetailLeafGrowthView::TDetailLeafGrowthView()
```

Явное объявление · строки 661–661

```
Функция явно удалена (= delete). Использование выбранной перегрузки недопустимо.
```

<a id="sym-312607"></a>

## PV::TDetailLeafGrowthView::TDetailLeafGrowthView

Plugins/Experimental/ProceduralVegetationEditor/Source/ProceduralVegetation/Private/Utils/PVAttributes.h, строка 662 · function

```
PV::TDetailLeafGrowthView::TDetailLeafGrowthView(ArrayType & InData)
```

AST · строки 662–672

```
663 Инициализирует — : Array(TFixedSizeArrayHelper<TFloatType>::GetFixedArray(InData, DefaultData)) , Ethylene(Array[0]) , StartScale(Array[1]) , EndScale(Array[2]) , Density(Array[3]) , AbscisicAcid(Array[4]) , EthyleneThreshold(Array[5]) , LeafAuxinRetention(Array[6])
671 Пустое тело функции.
```

<a id="sym-312608"></a>

## PV::PV_DEFINE_STRUCTURED_ATTRIBUTE

Plugins/Experimental/ProceduralVegetationEditor/Source/ProceduralVegetation/Private/Utils/PVAttributes.h, строка 676 · prototype

```
PV::PV_DEFINE_STRUCTURED_ATTRIBUTE(DetailLeafGrowth,TArray<float>,FDetailLeafGrowthView,FDetailLeafGrowthConstView,AttributeNames::LeafGrowthStr,GroupNames::DetailsGroupStr)
```

[Одноимённые определения макроса](macros.md#macro-1675)

<a id="sym-312609"></a>

## PV::TDetailAbscissionSenescenseView::TDetailAbscissionSenescenseView

Plugins/Experimental/ProceduralVegetationEditor/Source/ProceduralVegetation/Private/Utils/PVAttributes.h, строка 696 · prototype

```
PV::TDetailAbscissionSenescenseView::TDetailAbscissionSenescenseView()
```

Явное объявление · строки 696–696

```
Функция явно удалена (= delete). Использование выбранной перегрузки недопустимо.
```

<a id="sym-312610"></a>

## PV::TDetailAbscissionSenescenseView::TDetailAbscissionSenescenseView

Plugins/Experimental/ProceduralVegetationEditor/Source/ProceduralVegetation/Private/Utils/PVAttributes.h, строка 697 · function

```
PV::TDetailAbscissionSenescenseView::TDetailAbscissionSenescenseView(ArrayType & InData)
```

AST · строки 697–709

```
698 Инициализирует — : Array(TFixedSizeArrayHelper<TFloatType>::GetFixedArray(InData, DefaultData)) , GravitationalAbscissionFactor(Array[0]) , AgeAbscissionThreshold(Array[1]) , AgeAbscissionMin(Array[2]) , AgeAbscissionMax(Array[3]) , AgeScaleRetention(Array[4]) , LightAbscissionThreshold(Array[5]) , LightAbscissionMin(Array[6]) , LightAbscissionMax(Array[7]) , LightScaleRetention(Array[8])
708 Пустое тело функции.
```

<a id="sym-312611"></a>

## PV::PV_DEFINE_STRUCTURED_ATTRIBUTE

Plugins/Experimental/ProceduralVegetationEditor/Source/ProceduralVegetation/Private/Utils/PVAttributes.h, строка 713 · prototype

```
PV::PV_DEFINE_STRUCTURED_ATTRIBUTE(DetailAbscissionSenescense,TArray<float>,FDetailAbscissionSenescenseView,FDetailAbscissionSenescenseConstView,AttributeNames::AbscissionSenescenseStr,GroupNames::DetailsGroupStr)
```

[Одноимённые определения макроса](macros.md#macro-1675)

<a id="sym-312612"></a>

## PV::TDetailLateralElongationView::TDetailLateralElongationView

Plugins/Experimental/ProceduralVegetationEditor/Source/ProceduralVegetation/Private/Utils/PVAttributes.h, строка 733 · prototype

```
PV::TDetailLateralElongationView::TDetailLateralElongationView()
```

Явное объявление · строки 733–733

```
Функция явно удалена (= delete). Использование выбранной перегрузки недопустимо.
```

<a id="sym-312613"></a>

## PV::TDetailLateralElongationView::TDetailLateralElongationView

Plugins/Experimental/ProceduralVegetationEditor/Source/ProceduralVegetation/Private/Utils/PVAttributes.h, строка 734 · function

```
PV::TDetailLateralElongationView::TDetailLateralElongationView(ArrayType & InData)
```

AST · строки 734–746

```
735 Инициализирует — : Array(TFixedSizeArrayHelper<TFloatType>::GetFixedArray(InData, DefaultData)) , Elongation(Array[0]) , SeedScaleEffect(Array[1]) , WhorledImpact(Array[2]) , CellDensityMin(Array[3]) , CellDensityMax(Array[4]) , CellDensityCore(Array[5]) , CellDevelopmentTime(Array[6]) , LeafWeight(Array[7]) , CellDensityInput(Array[8])
745 Пустое тело функции.
```

<a id="sym-312614"></a>

## PV::PV_DEFINE_STRUCTURED_ATTRIBUTE

Plugins/Experimental/ProceduralVegetationEditor/Source/ProceduralVegetation/Private/Utils/PVAttributes.h, строка 750 · prototype

```
PV::PV_DEFINE_STRUCTURED_ATTRIBUTE(DetailLateralElongation,TArray<float>,FDetailLateralElongationView,FDetailLateralElongationConstView,AttributeNames::LateralElongationStr,GroupNames::DetailsGroupStr)
```

[Одноимённые определения макроса](macros.md#macro-1675)

<a id="sym-312615"></a>

## PV::PV_DEFINE_ATTRIBUTE

Plugins/Experimental/ProceduralVegetationEditor/Source/ProceduralVegetation/Private/Utils/PVAttributes.h, строка 751 · prototype

```
PV::PV_DEFINE_ATTRIBUTE(DetailTrunkURange,TArray<FVector2f>,AttributeNames::TrunkURangeStr,GroupNames::DetailsGroupStr)
```

[Одноимённые определения макроса](macros.md#macro-1674)

<a id="sym-312616"></a>

## PV::PV_DEFINE_ATTRIBUTE

Plugins/Experimental/ProceduralVegetationEditor/Source/ProceduralVegetation/Private/Utils/PVAttributes.h, строка 752 · prototype

```
PV::PV_DEFINE_ATTRIBUTE(DetailTrunkMaterialPath,FString,AttributeNames::TrunkMaterialPathStr,GroupNames::DetailsGroupStr)
```

[Одноимённые определения макроса](macros.md#macro-1674)

<a id="sym-312617"></a>

## PV::PV_DEFINE_ATTRIBUTE

Plugins/Experimental/ProceduralVegetationEditor/Source/ProceduralVegetation/Private/Utils/PVAttributes.h, строка 755 · prototype

```
PV::PV_DEFINE_ATTRIBUTE(ProfilePoints,TArray<float>,AttributeNames::ProfilePointsStr,GroupNames::PlantProfilesGroupStr)
```

[Одноимённые определения макроса](macros.md#macro-1674)

Комментарий исходника

```
PlantProfiles Attributes
```

<a id="sym-312618"></a>

## PV::PV_DEFINE_ATTRIBUTE

Plugins/Experimental/ProceduralVegetationEditor/Source/ProceduralVegetation/Private/Utils/PVAttributes.h, строка 758 · prototype

```
PV::PV_DEFINE_ATTRIBUTE(BoneName,FString,AttributeNames::BoneNameStr,GroupNames::BonesGroupStr)
```

[Одноимённые определения макроса](macros.md#macro-1674)

Комментарий исходника

```
Bone Attributes
```

<a id="sym-312619"></a>

## PV::PV_DEFINE_ATTRIBUTE

Plugins/Experimental/ProceduralVegetationEditor/Source/ProceduralVegetation/Private/Utils/PVAttributes.h, строка 759 · prototype

```
PV::PV_DEFINE_ATTRIBUTE(BoneParentIndex,int32,AttributeNames::BoneParentIndexStr,GroupNames::BonesGroupStr)
```

[Одноимённые определения макроса](macros.md#macro-1674)

<a id="sym-312620"></a>

## PV::PV_DEFINE_ATTRIBUTE

Plugins/Experimental/ProceduralVegetationEditor/Source/ProceduralVegetation/Private/Utils/PVAttributes.h, строка 760 · prototype

```
PV::PV_DEFINE_ATTRIBUTE(BonePose,FTransform,AttributeNames::BonePoseStr,GroupNames::BonesGroupStr)
```

[Одноимённые определения макроса](macros.md#macro-1674)

<a id="sym-312621"></a>

## PV::PV_DEFINE_ATTRIBUTE

Plugins/Experimental/ProceduralVegetationEditor/Source/ProceduralVegetation/Private/Utils/PVAttributes.h, строка 761 · prototype

```
PV::PV_DEFINE_ATTRIBUTE(BonePointIndex,int32,AttributeNames::BonePointIndexStr,GroupNames::BonesGroupStr)
```

[Одноимённые определения макроса](macros.md#macro-1674)

<a id="sym-312622"></a>

## PV::PV_DEFINE_ATTRIBUTE

Plugins/Experimental/ProceduralVegetationEditor/Source/ProceduralVegetation/Private/Utils/PVAttributes.h, строка 762 · prototype

```
PV::PV_DEFINE_ATTRIBUTE(BoneAbsolutePosition,FVector3f,AttributeNames::BoneAbsolutePositionStr,GroupNames::BonesGroupStr)
```

[Одноимённые определения макроса](macros.md#macro-1674)

<a id="sym-312623"></a>

## PV::PV_DEFINE_ATTRIBUTE

Plugins/Experimental/ProceduralVegetationEditor/Source/ProceduralVegetation/Private/Utils/PVAttributes.h, строка 763 · prototype

```
PV::PV_DEFINE_ATTRIBUTE(BoneBranchIndex,int32,AttributeNames::BoneBranchIndexStr,GroupNames::BonesGroupStr)
```

[Одноимённые определения макроса](macros.md#macro-1674)

<a id="sym-312624"></a>

## PV::PV_DEFINE_ATTRIBUTE

Plugins/Experimental/ProceduralVegetationEditor/Source/ProceduralVegetation/Private/Utils/PVAttributes.h, строка 764 · prototype

```
PV::PV_DEFINE_ATTRIBUTE(BoneId,int32,AttributeNames::BoneIdStr,GroupNames::BonesGroupStr)
```

[Одноимённые определения макроса](macros.md#macro-1674)

<a id="sym-312625"></a>

## PV::PV_DEFINE_ATTRIBUTE

Plugins/Experimental/ProceduralVegetationEditor/Source/ProceduralVegetation/Private/Utils/PVAttributes.h, строка 767 · prototype

```
PV::PV_DEFINE_ATTRIBUTE(VerticesPointIds,int32,AttributeNames::VertexPointIdsStr,GroupNames::VerticesGroupStr)
```

[Одноимённые определения макроса](macros.md#macro-1674)

Комментарий исходника

```
VerticesGroup
```

<a id="sym-312626"></a>

## PV::PV_DEFINE_ATTRIBUTE

Plugins/Experimental/ProceduralVegetationEditor/Source/ProceduralVegetation/Private/Utils/PVAttributes.h, строка 770 · prototype

```
PV::PV_DEFINE_ATTRIBUTE(LeafMeshPath,FString,AttributeNames::LeafMeshPathStr,GroupNames::LeafProxyMetaGroupStr)
```

[Одноимённые определения макроса](macros.md#macro-1674)

Комментарий исходника

```
Leaf Meta Attributes (one element per plant; carries the leaf static mesh soft-object path)
```

<a id="sym-312627"></a>

## PV::PV_DEFINE_ATTRIBUTE

Plugins/Experimental/ProceduralVegetationEditor/Source/ProceduralVegetation/Private/Utils/PVAttributes.h, строка 773 · prototype

```
PV::PV_DEFINE_ATTRIBUTE(LeafPosition,FVector3f,AttributeNames::PointPositionStr,GroupNames::LeafProxyGroupStr)
```

[Одноимённые определения макроса](macros.md#macro-1674)

Комментарий исходника

```
Leaves Attributes (one element per leaf instance; stores the final-cycle spawn transform)
```

<a id="sym-312628"></a>

## PV::PV_DEFINE_ATTRIBUTE

Plugins/Experimental/ProceduralVegetationEditor/Source/ProceduralVegetation/Private/Utils/PVAttributes.h, строка 774 · prototype

```
PV::PV_DEFINE_ATTRIBUTE(LeafRotation,FVector4f,AttributeNames::LeafRotationStr,GroupNames::LeafProxyGroupStr)
```

[Одноимённые определения макроса](macros.md#macro-1674)

<a id="sym-312629"></a>

## PV::PV_DEFINE_ATTRIBUTE

Plugins/Experimental/ProceduralVegetationEditor/Source/ProceduralVegetation/Private/Utils/PVAttributes.h, строка 775 · prototype

```
PV::PV_DEFINE_ATTRIBUTE(LeafScale,float,AttributeNames::PointScaleStr,GroupNames::LeafProxyGroupStr)
```

[Одноимённые определения макроса](macros.md#macro-1674)

<a id="sym-312630"></a>

## PV::TDynamicMeshVertexAttributeExt::TDynamicMeshVertexAttributeExt

Plugins/Experimental/ProceduralVegetationEditor/Source/ProceduralVegetation/Private/Utils/PVDynamicMeshVertexAttribute.h, строка 19 · function

```
PV::TDynamicMeshVertexAttributeExt::TDynamicMeshVertexAttributeExt()
```

AST · строки 19–19

```
19 Инициализирует — : Super()
19 Пустое тело функции.
```

<a id="sym-312631"></a>

## PV::TDynamicMeshVertexAttributeExt::TDynamicMeshVertexAttributeExt

Plugins/Experimental/ProceduralVegetationEditor/Source/ProceduralVegetation/Private/Utils/PVDynamicMeshVertexAttribute.h, строка 20 · function

```
PV::TDynamicMeshVertexAttributeExt::TDynamicMeshVertexAttributeExt(UE::Geometry::FDynamicMesh3 * ParentIn,bool bAutoInit=true)
```

AST · строки 20–20

```
20 Инициализирует — : Super(ParentIn, bAutoInit)
20 Пустое тело функции.
```

<a id="sym-312632"></a>

## PV::TDynamicMeshVertexAttributeExt::GetValue

Plugins/Experimental/ProceduralVegetationEditor/Source/ProceduralVegetation/Private/Utils/PVDynamicMeshVertexAttribute.h, строка 22 · function

```
AttribValueType PV::TDynamicMeshVertexAttributeExt::GetValue(int32 VertexID) const
```

AST · строки 22–27

```
24 Объявляет — AttribValueType Value = (AttribValueType)0;
25 Вызывает Super::GetValue(VertexID, &Value)
26 Возвращает Value
```

<a id="sym-312633"></a>

## PV::TDynamicMeshVertexAttributeExt::SetValue

Plugins/Experimental/ProceduralVegetationEditor/Source/ProceduralVegetation/Private/Utils/PVDynamicMeshVertexAttribute.h, строка 29 · function

```
void PV::TDynamicMeshVertexAttributeExt::SetValue(int32 VertexID,const AttribValueType & NewValue)
```

Передаёт управление Super::SetValue с аргументами VertexID, &NewValue. Сам вызов записан как отдельная инструкция.

AST · строки 29–32

```
31 Вызывает Super::SetValue(VertexID, &NewValue)
```

<a id="sym-312634"></a>

## PV::TDynamicMeshVertexAttributeExt::FindAllByPredicate

Plugins/Experimental/ProceduralVegetationEditor/Source/ProceduralVegetation/Private/Utils/PVDynamicMeshVertexAttribute.h, строка 35 · function

```
TArray<int32> PV::TDynamicMeshVertexAttributeExt::FindAllByPredicate(Predicate Pred,const Iteratable & InIteratable) const
```

AST · строки 35–56

```
37 Объявляет — TArray<int32> Result;
39 Если (Super::Parent)
41   Вызывает Result.Reserve(Super::Parent->VertexCount())
43   Перебор — for (int32 VertexID : InIteratable)
45     Вызывает check(Super::Parent->IsVertex(VertexID))
47     Объявляет — const AttribValueType Value = GetValue(VertexID);
48     Если (Pred(Value))
50       Вызывает Result.Add(VertexID)
55 Возвращает Result
```

<a id="sym-312635"></a>

## PV::TDynamicMeshVertexAttributeExt::FindAllNonZero

Plugins/Experimental/ProceduralVegetationEditor/Source/ProceduralVegetation/Private/Utils/PVDynamicMeshVertexAttribute.h, строка 58 · function

```
TArray<int32> PV::TDynamicMeshVertexAttributeExt::FindAllNonZero() const
```

AST · строки 58–69

```
60 Если (!Super::Parent)
62   Возвращает TArray<int32>()
65 Возвращает FindAllByPredicate( [](const auto& Value) { return Value != (AttribValueType)0; }, Super::Parent->VertexIndicesItr() )
```

<a id="sym-312636"></a>

## PV::TDynamicMeshVertexAttributeExt::FindAllNonZero::__anonebf392500102

Plugins/Experimental/ProceduralVegetationEditor/Source/ProceduralVegetation/Private/Utils/PVDynamicMeshVertexAttribute.h, строка 66 · function

```
PV::TDynamicMeshVertexAttributeExt::FindAllNonZero::__anonebf392500102(const auto& Value)
```

Лямбда AST · строки 66–66

```
66 Захват лямбды — []
66 Возвращает Value != (AttribValueType)0
```

<a id="sym-312637"></a>

## PV::TDynamicMeshVertexAttributeExt::FindAllZero

Plugins/Experimental/ProceduralVegetationEditor/Source/ProceduralVegetation/Private/Utils/PVDynamicMeshVertexAttribute.h, строка 71 · function

```
TArray<int32> PV::TDynamicMeshVertexAttributeExt::FindAllZero() const
```

AST · строки 71–82

```
73 Если (!Super::Parent)
75   Возвращает TArray<int32>()
78 Возвращает FindAllByPredicate( [](const auto& Value) { return Value == (AttribValueType)0; }, Super::Parent->VertexIndicesItr() )
```

<a id="sym-312638"></a>

## PV::TDynamicMeshVertexAttributeExt::FindAllZero::__anonebf392500202

Plugins/Experimental/ProceduralVegetationEditor/Source/ProceduralVegetation/Private/Utils/PVDynamicMeshVertexAttribute.h, строка 79 · function

```
PV::TDynamicMeshVertexAttributeExt::FindAllZero::__anonebf392500202(const auto& Value)
```

Лямбда AST · строки 79–79

```
79 Захват лямбды — []
79 Возвращает Value == (AttribValueType)0
```

<a id="sym-312639"></a>

## PV::TDynamicMeshVertexAttributeExt::FindAllNonZero

Plugins/Experimental/ProceduralVegetationEditor/Source/ProceduralVegetation/Private/Utils/PVDynamicMeshVertexAttribute.h, строка 84 · function

```
TArray<int32> PV::TDynamicMeshVertexAttributeExt::FindAllNonZero(const TArray<int32> & InVertexIDsToSearch) const
```

AST · строки 84–90

```
86 Возвращает FindAllByPredicate( [](const auto& Value) { return Value != (AttribValueType)0; }, InVertexIDsToSearch )
```

<a id="sym-312640"></a>

## PV::TDynamicMeshVertexAttributeExt::FindAllNonZero::__anonebf392500302

Plugins/Experimental/ProceduralVegetationEditor/Source/ProceduralVegetation/Private/Utils/PVDynamicMeshVertexAttribute.h, строка 87 · function

```
PV::TDynamicMeshVertexAttributeExt::FindAllNonZero::__anonebf392500302(const auto& Value)
```

Лямбда AST · строки 87–87

```
87 Захват лямбды — []
87 Возвращает Value != (AttribValueType)0
```

<a id="sym-312641"></a>

## PV::TDynamicMeshVertexAttributeExt::FindAllZero

Plugins/Experimental/ProceduralVegetationEditor/Source/ProceduralVegetation/Private/Utils/PVDynamicMeshVertexAttribute.h, строка 92 · function

```
TArray<int32> PV::TDynamicMeshVertexAttributeExt::FindAllZero(const TArray<int32> & InVertexIDsToSearch) const
```

AST · строки 92–98

```
94 Возвращает FindAllByPredicate( [](const auto& Value) { return Value == (AttribValueType)0; }, InVertexIDsToSearch )
```

<a id="sym-312642"></a>

## PV::TDynamicMeshVertexAttributeExt::FindAllZero::__anonebf392500402

Plugins/Experimental/ProceduralVegetationEditor/Source/ProceduralVegetation/Private/Utils/PVDynamicMeshVertexAttribute.h, строка 95 · function

```
PV::TDynamicMeshVertexAttributeExt::FindAllZero::__anonebf392500402(const auto& Value)
```

Лямбда AST · строки 95–95

```
95 Захват лямбды — []
95 Возвращает Value == (AttribValueType)0
```

<a id="sym-312643"></a>

## PV::TDynamicMeshVertexAttributeDefinition::TDynamicMeshVertexAttributeDefinition

Plugins/Experimental/ProceduralVegetationEditor/Source/ProceduralVegetation/Private/Utils/PVDynamicMeshVertexAttribute.h, строка 109 · function

```
PV::TDynamicMeshVertexAttributeDefinition::TDynamicMeshVertexAttributeDefinition(FName InAttributeName)
```

AST · строки 109–112

```
110 Инициализирует — : AttributeName(InAttributeName)
111 Пустое тело функции.
```

<a id="sym-312644"></a>

## PV::TDynamicMeshVertexAttributeDefinition::GetAttribute

Plugins/Experimental/ProceduralVegetationEditor/Source/ProceduralVegetation/Private/Utils/PVDynamicMeshVertexAttribute.h, строка 114 · function

```
const FAttributeType * PV::TDynamicMeshVertexAttributeDefinition::GetAttribute(const UE::Geometry::FDynamicMesh3 & DynamicMesh) const
```

AST · строки 114–121

```
116 Если (DynamicMesh.HasAttributes() && DynamicMesh.Attributes()->HasAttachedAttribute(AttributeName))
118   Возвращает static_cast<const FAttributeType*>(DynamicMesh.Attributes()->GetAttachedAttribute(AttributeName))
120 Возвращает nullptr
```

<a id="sym-312645"></a>

## PV::TDynamicMeshVertexAttributeDefinition::GetAttribute

Plugins/Experimental/ProceduralVegetationEditor/Source/ProceduralVegetation/Private/Utils/PVDynamicMeshVertexAttribute.h, строка 123 · function

```
FAttributeType * PV::TDynamicMeshVertexAttributeDefinition::GetAttribute(UE::Geometry::FDynamicMesh3 & DynamicMesh) const
```

AST · строки 123–130

```
125 Если (DynamicMesh.HasAttributes() && DynamicMesh.Attributes()->HasAttachedAttribute(AttributeName))
127   Возвращает static_cast<FAttributeType*>(DynamicMesh.Attributes()->GetAttachedAttribute(AttributeName))
129 Возвращает nullptr
```

<a id="sym-312646"></a>

## PV::TDynamicMeshVertexAttributeDefinition::GetAttributeChecked

Plugins/Experimental/ProceduralVegetationEditor/Source/ProceduralVegetation/Private/Utils/PVDynamicMeshVertexAttribute.h, строка 132 · function

```
const FAttributeType & PV::TDynamicMeshVertexAttributeDefinition::GetAttributeChecked(const UE::Geometry::FDynamicMesh3 & DynamicMesh) const
```

Границы Ctags · строки 132–137

```
134 Объявляет — const FAttributeType* Attribute = GetAttribute(DynamicMesh);
135 Вызывает check(Attribute != nullptr)
136 Возвращает *Attribute
```

<a id="sym-312647"></a>

## PV::TDynamicMeshVertexAttributeDefinition::GetAttributeChecked

Plugins/Experimental/ProceduralVegetationEditor/Source/ProceduralVegetation/Private/Utils/PVDynamicMeshVertexAttribute.h, строка 139 · function

```
FAttributeType & PV::TDynamicMeshVertexAttributeDefinition::GetAttributeChecked(UE::Geometry::FDynamicMesh3 & DynamicMesh) const
```

Границы Ctags · строки 139–144

```
141 Объявляет — FAttributeType* Attribute = GetAttribute(DynamicMesh);
142 Вызывает check(Attribute != nullptr)
143 Возвращает *Attribute
```

<a id="sym-312648"></a>

## PV::TDynamicMeshVertexAttributeDefinition::GetOrAttachAttribute

Plugins/Experimental/ProceduralVegetationEditor/Source/ProceduralVegetation/Private/Utils/PVDynamicMeshVertexAttribute.h, строка 146 · function

```
FAttributeType & PV::TDynamicMeshVertexAttributeDefinition::GetOrAttachAttribute(UE::Geometry::FDynamicMesh3 & DynamicMesh) const
```

Границы Ctags · строки 146–155

```
148 Объявляет — FAttributeType* Attribute = GetAttribute(DynamicMesh);
149 Если (Attribute == nullptr)
151   Вызывает AttachAttribute(DynamicMesh)
154 Возвращает GetAttributeChecked(DynamicMesh)
```

<a id="sym-312649"></a>

## PV::TDynamicMeshVertexAttributeDefinition::AttachAttribute

Plugins/Experimental/ProceduralVegetationEditor/Source/ProceduralVegetation/Private/Utils/PVDynamicMeshVertexAttribute.h, строка 157 · function

```
void PV::TDynamicMeshVertexAttributeDefinition::AttachAttribute(UE::Geometry::FDynamicMesh3 & DynamicMesh) const
```

AST · строки 157–170

```
159 Если (!DynamicMesh.HasAttributes())
161   Вызывает DynamicMesh.EnableAttributes()
164 Если (!DynamicMesh.Attributes()->HasAttachedAttribute(AttributeName))
166   Объявляет — auto* Attribute = new FAttributeType(&DynamicMesh);
167   Вызывает Attribute->Initialize()
168   Вызывает DynamicMesh.Attributes()->AttachAttribute(AttributeName, Attribute)
```

<a id="sym-312650"></a>

## PV::TDynamicMeshVertexAttributeDefinition::CopyAttributeToCollection

Plugins/Experimental/ProceduralVegetationEditor/Source/ProceduralVegetation/Private/Utils/PVDynamicMeshVertexAttribute.h, строка 172 · function

```
void PV::TDynamicMeshVertexAttributeDefinition::CopyAttributeToCollection(const UE::Geometry::FDynamicMesh3 & DynamicMesh,FManagedArrayCollection & OutCollection) const
```

AST · строки 172–201

```
174 Объявляет — const FAttributeType* AttachedAttribute = GetAttribute(DynamicMesh);
175 Если (!AttachedAttribute)
177   Завершает вызов без значения
180 Объявляет — const static FName VertexAttributesGroupName = TEXT("VertexAttributes");
182 Если (!OutCollection.HasGroup(VertexAttributesGroupName))
184   Вызывает OutCollection.AddGroup(VertexAttributesGroupName)
185   Вызывает OutCollection.AddElements(DynamicMesh.MaxVertexID(), VertexAttributesGroupName)
187   Объявляет — auto& DebugVertexPositionAttribute = OutCollection.AddAttribute<FVector3f>(FGeometryCollection::VertexPositionAttribute, VertexAttributesGroupName);
188   Перебор — for (int32 VertexIndex : DynamicMesh.VertexIndicesItr())
190     Записывает в DebugVertexPositionAttribute[VertexIndex] значение FVector3f(DynamicMesh.GetVertex(VertexIndex))
194 Объявляет — TManagedArray<T>& CollectionAttribute = OutCollection.AddAttribute<T>(AttributeName, VertexAttributesGroupName);
195 Вызывает check(CollectionAttribute.Num() >= DynamicMesh.MaxVertexID())
197 Перебор — for (int32 VertexIndex : DynamicMesh.VertexIndicesItr())
199   Записывает в CollectionAttribute[VertexIndex] значение AttachedAttribute->GetValue(VertexIndex)
```

<a id="sym-312651"></a>

## FPVVisualizationSettings::GetGroupToFilter

Plugins/Experimental/ProceduralVegetationEditor/Source/ProceduralVegetation/Public/DataTypes/PVData.h, строка 121 · function

```
FName FPVVisualizationSettings::GetGroupToFilter() const
```

AST · строки 121–138

```
123 Выбор ветви — switch (DebugType)
125   Ветка EPVDebugType::Point
126     Возвращает "Points"
128   Ветка EPVDebugType::Branches
129     Возвращает "Primitives"
131   Ветка EPVDebugType::Foliage
132     Возвращает "Foliage"
134   Ветка EPVDebugType::Custom
135     Возвращает CustomGroupToFilter
137 Возвращает NAME_None
```

<a id="sym-312652"></a>

## UPVData::UPVData

Plugins/Experimental/ProceduralVegetationEditor/Source/ProceduralVegetation/Public/DataTypes/PVData.h, строка 209 · prototype

```
UPVData::UPVData(const FObjectInitializer & ObjectInitializer)
```

[Разбор связанной реализации](symbols-0311.md#sym-310192)

<a id="sym-312653"></a>

## UPVData::Initialize

Plugins/Experimental/ProceduralVegetationEditor/Source/ProceduralVegetation/Public/DataTypes/PVData.h, строка 211 · prototype

```
void UPVData::Initialize(FManagedArrayCollection && InCollection)
```

[Разбор связанной реализации](symbols-0311.md#sym-310193)

<a id="sym-312654"></a>

## UPVData::Initialize

Plugins/Experimental/ProceduralVegetationEditor/Source/ProceduralVegetation/Public/DataTypes/PVData.h, строка 212 · prototype

```
void UPVData::Initialize(FGeometryCollection &&)
```

Явное объявление · строки 212–212

```
Функция явно удалена (= delete). Использование выбранной перегрузки недопустимо.
```

<a id="sym-312655"></a>

## UPVData::Initialize

Plugins/Experimental/ProceduralVegetationEditor/Source/ProceduralVegetation/Public/DataTypes/PVData.h, строка 213 · prototype

```
void UPVData::Initialize(FTransformCollection &&)
```

Явное объявление · строки 213–213

```
Функция явно удалена (= delete). Использование выбранной перегрузки недопустимо.
```

<a id="sym-312656"></a>

## UPVData::GetDataType

Plugins/Experimental/ProceduralVegetationEditor/Source/ProceduralVegetation/Public/DataTypes/PVData.h, строка 216 · function

```
EPCGDataType UPVData::GetDataType() const
```

AST · строки 216–216

```
216 Возвращает EPCGDataType::Other
```

<a id="sym-312657"></a>

## UPVData::AddToCrc

Plugins/Experimental/ProceduralVegetationEditor/Source/ProceduralVegetation/Public/DataTypes/PVData.h, строка 217 · prototype

```
void UPVData::AddToCrc(FArchiveCrc32 & Ar,bool bFullDataCrc) const
```

[Разбор связанной реализации](symbols-0311.md#sym-310194)

<a id="sym-312658"></a>

## UPVData::GetDimension

Plugins/Experimental/ProceduralVegetationEditor/Source/ProceduralVegetation/Public/DataTypes/PVData.h, строка 221 · function

```
int UPVData::GetDimension() const
```

AST · строки 221–221

```
221 Возвращает 3
```

<a id="sym-312659"></a>

## UPVData::GetBounds

Plugins/Experimental/ProceduralVegetationEditor/Source/ProceduralVegetation/Public/DataTypes/PVData.h, строка 222 · prototype

```
FBox UPVData::GetBounds() const
```

[Разбор связанной реализации](symbols-0311.md#sym-310195)

<a id="sym-312660"></a>

## UPVData::SamplePoint

Plugins/Experimental/ProceduralVegetationEditor/Source/ProceduralVegetation/Public/DataTypes/PVData.h, строка 223 · prototype

```
bool UPVData::SamplePoint(const FTransform & Transform,const FBox & Bounds,FPCGPoint & OutPoint,UPCGMetadata * OutMetadata) const
```

[Разбор связанной реализации](symbols-0311.md#sym-310196)

<a id="sym-312661"></a>

## UPVData::GetCollection

Plugins/Experimental/ProceduralVegetationEditor/Source/ProceduralVegetation/Public/DataTypes/PVData.h, строка 226 · function

```
const FManagedArrayCollection & UPVData::GetCollection() const
```

Границы Ctags · строки 226–226

```
226 Возвращает *Collection
```

<a id="sym-312662"></a>

## UPVData::GetCollection

Plugins/Experimental/ProceduralVegetationEditor/Source/ProceduralVegetation/Public/DataTypes/PVData.h, строка 227 · function

```
FManagedArrayCollection & UPVData::GetCollection()
```

Границы Ctags · строки 227–227

```
227 Возвращает *Collection
```

<a id="sym-312663"></a>

## UPVData::GetSharedCollection

Plugins/Experimental/ProceduralVegetationEditor/Source/ProceduralVegetation/Public/DataTypes/PVData.h, строка 228 · function

```
TSharedPtr<FManagedArrayCollection> & UPVData::GetSharedCollection()
```

Границы Ctags · строки 228–228

```
228 Возвращает Collection
```

<a id="sym-312664"></a>

## UPVData::GetSharedCollection

Plugins/Experimental/ProceduralVegetationEditor/Source/ProceduralVegetation/Public/DataTypes/PVData.h, строка 229 · function

```
const TSharedPtr<FManagedArrayCollection> & UPVData::GetSharedCollection() const
```

Границы Ctags · строки 229–229

```
229 Возвращает Collection
```

<a id="sym-312665"></a>

## UPVData::AddManagedResource

Plugins/Experimental/ProceduralVegetationEditor/Source/ProceduralVegetation/Public/DataTypes/PVData.h, строка 231 · function

```
void UPVData::AddManagedResource(const UObject * InResource)
```

AST · строки 231–237

```
233 Если (InResource)
235   Вызывает ManagedResources.AddUnique(InResource)
```

<a id="sym-312666"></a>

## UPVData::AddVisualizationCollection

Plugins/Experimental/ProceduralVegetationEditor/Source/ProceduralVegetation/Public/DataTypes/PVData.h, строка 240 · prototype

```
void UPVData::AddVisualizationCollection(FManagedArrayCollection InCollection,TArray<FPVVisualizationSettings> InVisualizationSettings={})
```

[Разбор связанной реализации](symbols-0311.md#sym-310199)

<a id="sym-312667"></a>

## UPVData::SetDebugSettings

Plugins/Experimental/ProceduralVegetationEditor/Source/ProceduralVegetation/Public/DataTypes/PVData.h, строка 241 · prototype

```
void UPVData::SetDebugSettings(const FPVDebugSettings & InSettings) const
```

[Разбор связанной реализации](symbols-0311.md#sym-310200)

<a id="sym-312668"></a>

## UPVData::SetDebugSettings

Plugins/Experimental/ProceduralVegetationEditor/Source/ProceduralVegetation/Public/DataTypes/PVData.h, строка 242 · prototype

```
void UPVData::SetDebugSettings(FPVDebugSettings && InSettings) const
```

[Разбор связанной реализации](symbols-0311.md#sym-310201)

<a id="sym-312669"></a>

## UPVData::GetDebugSettings

Plugins/Experimental/ProceduralVegetationEditor/Source/ProceduralVegetation/Public/DataTypes/PVData.h, строка 243 · prototype

```
FPVDebugSettings UPVData::GetDebugSettings() const
```

[Разбор связанной реализации](symbols-0311.md#sym-310202)

<a id="sym-312670"></a>

## UPVData::GetVisualizationCollections

Plugins/Experimental/ProceduralVegetationEditor/Source/ProceduralVegetation/Public/DataTypes/PVData.h, строка 244 · function

```
const TArray<FPVVisualizationCollection> & UPVData::GetVisualizationCollections() const
```

Границы Ctags · строки 244–244

```
244 Возвращает VisualizationCollections
```

<a id="sym-312671"></a>

## UPVData::SupportsFullDataCrc

Plugins/Experimental/ProceduralVegetationEditor/Source/ProceduralVegetation/Public/DataTypes/PVData.h, строка 250 · function

```
bool UPVData::SupportsFullDataCrc() const
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 250–250

```
250 Возвращает true
```

<a id="sym-312672"></a>

## UPVData::CopyInternal

Plugins/Experimental/ProceduralVegetationEditor/Source/ProceduralVegetation/Public/DataTypes/PVData.h, строка 254 · prototype

```
UPCGSpatialData * UPVData::CopyInternal(FPCGContext * Context) const
```

[Разбор связанной реализации](symbols-0311.md#sym-310198)

Комментарий исходника

```
~Begin UPCGSpatialData interface
```

<a id="sym-312673"></a>

## UPVData::ToPointData

Plugins/Experimental/ProceduralVegetationEditor/Source/ProceduralVegetation/Public/DataTypes/PVData.h, строка 256 · prototype

```
const UPCGPointData * UPVData::ToPointData(FPCGContext * Context,const FBox & InBounds) const
```

[Разбор связанной реализации](symbols-0311.md#sym-310204)

<a id="sym-312674"></a>

## UPVData::ToPointArrayData

Plugins/Experimental/ProceduralVegetationEditor/Source/ProceduralVegetation/Public/DataTypes/PVData.h, строка 257 · prototype

```
const UPCGPointArrayData * UPVData::ToPointArrayData(FPCGContext * Context,const FBox & InBounds) const
```

[Разбор связанной реализации](symbols-0311.md#sym-310203)

<a id="sym-312675"></a>

## UPVData::ToBasePointData

Plugins/Experimental/ProceduralVegetationEditor/Source/ProceduralVegetation/Public/DataTypes/PVData.h, строка 262 · prototype

```
const UPCGBasePointData * UPVData::ToBasePointData(FPCGContext * Context,const FBox & InBounds,TSubclassOf<UPCGBasePointData> PointDataClass) const
```

[Разбор связанной реализации](symbols-0311.md#sym-310197)

<a id="sym-312676"></a>

## FPVDataTypeInfoFoliage::PCG_DECLARE_TYPE_INFO

Plugins/Experimental/ProceduralVegetationEditor/Source/ProceduralVegetation/Public/DataTypes/PVFoliageData.h, строка 13 · prototype

```
FPVDataTypeInfoFoliage::PCG_DECLARE_TYPE_INFO()
```

[Одноимённые определения макроса](macros.md#macro-1636)

<a id="sym-312677"></a>

## FPVDataTypeInfoFoliage::Hidden

Plugins/Experimental/ProceduralVegetationEditor/Source/ProceduralVegetation/Public/DataTypes/PVFoliageData.h, строка 17 · function

```
bool FPVDataTypeInfoFoliage::Hidden() const
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 17–17

```
17 Возвращает true
```

<a id="sym-312678"></a>

## FPVDistributionConditions::ToString

Plugins/Experimental/ProceduralVegetationEditor/Source/ProceduralVegetation/Public/DataTypes/PVFoliageInfo.h, строка 37 · function

```
FString FPVDistributionConditions::ToString() const
```

AST · строки 37–49

```
39 Возвращает FString::Printf( TEXT("Light = %f, Scale = %f, UpAlignment = %f, Health = %f, Tip = %s, Height = %f, Generation = %f"), Light, Scale, UpAlignment, Health, Tip ? TEXT("True") : TEXT("False"), Height, Generation )
```

<a id="sym-312679"></a>

## FPVFoliageInfo::IsValid

Plugins/Experimental/ProceduralVegetationEditor/Source/ProceduralVegetation/Public/DataTypes/PVFoliageInfo.h, строка 66 · function

```
bool FPVFoliageInfo::IsValid() const
```

AST · строки 66–71

```
70 Возвращает Mesh.IsValid() || Mesh.ToSoftObjectPath().IsValid()
```

<a id="sym-312680"></a>

## FPVDataTypeInfoGrafterPalette::PCG_DECLARE_TYPE_INFO

Plugins/Experimental/ProceduralVegetationEditor/Source/ProceduralVegetation/Public/DataTypes/PVGrafterPaletteData.h, строка 14 · prototype

```
FPVDataTypeInfoGrafterPalette::PCG_DECLARE_TYPE_INFO()
```

[Одноимённые определения макроса](macros.md#macro-1636)

<a id="sym-312681"></a>

## FPVDataTypeInfoGrafterPalette::Hidden

Plugins/Experimental/ProceduralVegetationEditor/Source/ProceduralVegetation/Public/DataTypes/PVGrafterPaletteData.h, строка 18 · function

```
bool FPVDataTypeInfoGrafterPalette::Hidden() const
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 18–18

```
18 Возвращает true
```

<a id="sym-312682"></a>

## UPVGrafterPaletteData::PCG_ASSIGN_DEFAULT_TYPE_INFO

Plugins/Experimental/ProceduralVegetationEditor/Source/ProceduralVegetation/Public/DataTypes/PVGrafterPaletteData.h, строка 29 · prototype

```
UPVGrafterPaletteData::PCG_ASSIGN_DEFAULT_TYPE_INFO(FPVDataTypeInfoGrafterPalette)
```

[Одноимённые определения макроса](macros.md#macro-1632)

Комментарий исходника

```
~ Begin UPCGData interface
```

<a id="sym-312683"></a>

## UPVGrafterPaletteData::Initialize

Plugins/Experimental/ProceduralVegetationEditor/Source/ProceduralVegetation/Public/DataTypes/PVGrafterPaletteData.h, строка 34 · prototype

```
void UPVGrafterPaletteData::Initialize(FManagedArrayCollection &&)
```

Явное объявление · строки 34–34

```
Функция явно удалена (= delete). Использование выбранной перегрузки недопустимо.
```

<a id="sym-312684"></a>

## UPVGrafterPaletteData::AddToCrc

Plugins/Experimental/ProceduralVegetationEditor/Source/ProceduralVegetation/Public/DataTypes/PVGrafterPaletteData.h, строка 37 · prototype

```
void UPVGrafterPaletteData::AddToCrc(FArchiveCrc32 & Ar,bool bFullDataCrc) const
```

[Разбор связанной реализации](symbols-0311.md#sym-310243)

Комментарий исходника

```
~Begin UPCGData interface
```

<a id="sym-312685"></a>

## UPVGrafterPaletteData::GetGrowthDataElements

Plugins/Experimental/ProceduralVegetationEditor/Source/ProceduralVegetation/Public/DataTypes/PVGrafterPaletteData.h, строка 40 · function

```
const TArray<TObjectPtr<UPVGrowthData>> & UPVGrafterPaletteData::GetGrowthDataElements() const
```

Границы Ctags · строки 40–40

```
40 Возвращает GrowthDataElements
```

<a id="sym-312686"></a>

## UPVGrafterPaletteData::GetGrowthDataElements

Plugins/Experimental/ProceduralVegetationEditor/Source/ProceduralVegetation/Public/DataTypes/PVGrafterPaletteData.h, строка 41 · function

```
TArray<TObjectPtr<UPVGrowthData>> & UPVGrafterPaletteData::GetGrowthDataElements()
```

Границы Ctags · строки 41–41

```
41 Возвращает GrowthDataElements
```

<a id="sym-312687"></a>

## UPVGrafterPaletteData::SupportsFullDataCrc

Plugins/Experimental/ProceduralVegetationEditor/Source/ProceduralVegetation/Public/DataTypes/PVGrafterPaletteData.h, строка 45 · function

```
bool UPVGrafterPaletteData::SupportsFullDataCrc() const
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 45–45

```
45 Возвращает true
```

<a id="sym-312688"></a>

## UPVGrafterPaletteData::CopyInternal

Plugins/Experimental/ProceduralVegetationEditor/Source/ProceduralVegetation/Public/DataTypes/PVGrafterPaletteData.h, строка 49 · prototype

```
UPCGSpatialData * UPVGrafterPaletteData::CopyInternal(FPCGContext * Context) const
```

[Разбор связанной реализации](symbols-0311.md#sym-310244)

Комментарий исходника

```
~Begin UPCGSpatialData interface
```

<a id="sym-312689"></a>

## FPVDataTypeInfoGrowth::PCG_DECLARE_TYPE_INFO

Plugins/Experimental/ProceduralVegetationEditor/Source/ProceduralVegetation/Public/DataTypes/PVGrowthData.h, строка 15 · prototype

```
FPVDataTypeInfoGrowth::PCG_DECLARE_TYPE_INFO()
```

[Одноимённые определения макроса](macros.md#macro-1636)

<a id="sym-312690"></a>

## FPVDataTypeInfoGrowth::Hidden

Plugins/Experimental/ProceduralVegetationEditor/Source/ProceduralVegetation/Public/DataTypes/PVGrowthData.h, строка 19 · function

```
bool FPVDataTypeInfoGrowth::Hidden() const
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 19–19

```
19 Возвращает true
```

<a id="sym-312691"></a>

## FPVDataTypeInfoMesh::PCG_DECLARE_TYPE_INFO

Plugins/Experimental/ProceduralVegetationEditor/Source/ProceduralVegetation/Public/DataTypes/PVMeshData.h, строка 14 · prototype

```
FPVDataTypeInfoMesh::PCG_DECLARE_TYPE_INFO()
```

[Одноимённые определения макроса](macros.md#macro-1636)

<a id="sym-312692"></a>

## FPVDataTypeInfoMesh::Hidden

Plugins/Experimental/ProceduralVegetationEditor/Source/ProceduralVegetation/Public/DataTypes/PVMeshData.h, строка 18 · function

```
bool FPVDataTypeInfoMesh::Hidden() const
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 18–18

```
18 Возвращает true
```

<a id="sym-312693"></a>

## FPVDataTypeInfoPlantProfile::PCG_DECLARE_TYPE_INFO

Plugins/Experimental/ProceduralVegetationEditor/Source/ProceduralVegetation/Public/DataTypes/PVPlantProfileData.h, строка 13 · prototype

```
FPVDataTypeInfoPlantProfile::PCG_DECLARE_TYPE_INFO()
```

[Одноимённые определения макроса](macros.md#macro-1636)

<a id="sym-312694"></a>

## FPVDataTypeInfoPlantProfile::Hidden

Plugins/Experimental/ProceduralVegetationEditor/Source/ProceduralVegetation/Public/DataTypes/PVPlantProfileData.h, строка 17 · function

```
bool FPVDataTypeInfoPlantProfile::Hidden() const
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 17–17

```
17 Возвращает true
```

<a id="sym-312695"></a>

## FPVGenerationUVRange::GetOverflowValue

Plugins/Experimental/ProceduralVegetationEditor/Source/ProceduralVegetation/Public/DataTypes/PVTrunkTextureSetupData.h, строка 40 · function

```
float FPVGenerationUVRange::GetOverflowValue() const
```

AST · строки 40–40

```
40 Возвращает (OffsetXEnd + DilationFactor) - 1.0
```

<a id="sym-312696"></a>

## FPVTrunkTextureSetupInfo::IsOverflowing

Plugins/Experimental/ProceduralVegetationEditor/Source/ProceduralVegetation/Public/DataTypes/PVTrunkTextureSetupData.h, строка 63 · prototype

```
bool FPVTrunkTextureSetupInfo::IsOverflowing() const
```

[Разбор связанной реализации](symbols-0311.md#sym-310333)

<a id="sym-312697"></a>

## FPVDataTypeInfoTrunkTextureSetup::PCG_DECLARE_TYPE_INFO

Plugins/Experimental/ProceduralVegetationEditor/Source/ProceduralVegetation/Public/DataTypes/PVTrunkTextureSetupData.h, строка 71 · prototype

```
FPVDataTypeInfoTrunkTextureSetup::PCG_DECLARE_TYPE_INFO()
```

[Одноимённые определения макроса](macros.md#macro-1636)

<a id="sym-312698"></a>

## FPVDataTypeInfoTrunkTextureSetup::Hidden

Plugins/Experimental/ProceduralVegetationEditor/Source/ProceduralVegetation/Public/DataTypes/PVTrunkTextureSetupData.h, строка 75 · function

```
bool FPVDataTypeInfoTrunkTextureSetup::Hidden() const
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 75–75

```
75 Возвращает true
```

<a id="sym-312699"></a>

## UPVTrunkTextureSetupData::PCG_ASSIGN_DEFAULT_TYPE_INFO

Plugins/Experimental/ProceduralVegetationEditor/Source/ProceduralVegetation/Public/DataTypes/PVTrunkTextureSetupData.h, строка 88 · prototype

```
UPVTrunkTextureSetupData::PCG_ASSIGN_DEFAULT_TYPE_INFO(FPVDataTypeInfoTrunkTextureSetup)
```

[Одноимённые определения макроса](macros.md#macro-1632)

Комментарий исходника

```
~ Begin UPCGData interface
```

<a id="sym-312700"></a>

## PV::Facades::IShrinkable::~IShrinkable

Plugins/Experimental/ProceduralVegetationEditor/Source/ProceduralVegetation/Public/Facades/IShrinkableFacade.h, строка 16 · prototype

```
PV::Facades::IShrinkable::~IShrinkable()
```

Явное объявление · строки 16–16

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-312701"></a>

## PV::Facades::IShrinkable::GetElementCount

Plugins/Experimental/ProceduralVegetationEditor/Source/ProceduralVegetation/Public/Facades/IShrinkableFacade.h, строка 18 · prototype

```
int32 PV::Facades::IShrinkable::GetElementCount() const
```

Явное объявление · строки 18–18

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-312702"></a>

## PV::Facades::IShrinkable::CopyEntry

Plugins/Experimental/ProceduralVegetationEditor/Source/ProceduralVegetation/Public/Facades/IShrinkableFacade.h, строка 20 · prototype

```
void PV::Facades::IShrinkable::CopyEntry(int32 FromIndex,int32 ToIndex)
```

Явное объявление · строки 20–20

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-312703"></a>

## PV::Facades::IShrinkable::RemoveEntries

Plugins/Experimental/ProceduralVegetationEditor/Source/ProceduralVegetation/Public/Facades/IShrinkableFacade.h, строка 22 · prototype

```
void PV::Facades::IShrinkable::RemoveEntries(int32 NumEntries,int32 StartIndex)
```

Явное объявление · строки 22–22

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-312704"></a>

## PV::Facades::IShrinkable::RemoveEntries

Plugins/Experimental/ProceduralVegetationEditor/Source/ProceduralVegetation/Public/Facades/IShrinkableFacade.h, строка 24 · function

```
TMap<int32,int32> PV::Facades::IShrinkable::RemoveEntries(IShrinkable & FacadeOut,TArray<bool> & EntriesToRemove)
```

AST · строки 24–62

```
26 Вызывает TRACE_CPUPROFILER_EVENT_SCOPE(PV::Facades::IShrinkable::RemoveEntries)
28 Вызывает check(FacadeOut.GetElementCount() == EntriesToRemove.Num())
30 Объявляет — TMap<int32, int32> OldIDsToNewIDs;
31 Объявляет — int32 ToRemoveIndex = 0;
32 Объявляет — int32 ToCopyIndex;
34 Тело цикла — do
37   Цикл с условием — while (ToRemoveIndex < EntriesToRemove.Num() && !EntriesToRemove[ToRemoveIndex])
37     Операция — ToRemoveIndex++
40   Записывает в ToCopyIndex значение ToRemoveIndex
41   Цикл с условием — while (ToCopyIndex < EntriesToRemove.Num() && EntriesToRemove[ToCopyIndex])
41     Операция — ToCopyIndex++
43   Если (ToCopyIndex < EntriesToRemove.Num())
45     Вызывает FacadeOut.CopyEntry(ToCopyIndex, ToRemoveIndex)
46     Записывает в EntriesToRemove[ToCopyIndex] значение true
48     Вызывает OldIDsToNewIDs.Emplace(ToCopyIndex, ToRemoveIndex)
49     Операция — ToRemoveIndex++
34 Условие продолжения — (ToRemoveIndex < EntriesToRemove.Num() && ToCopyIndex < EntriesToRemove.Num())
54 Если (ToRemoveIndex == EntriesToRemove.Num())
56   Возвращает OldIDsToNewIDs
59 Вызывает FacadeOut.RemoveEntries(FacadeOut.GetElementCount() - ToRemoveIndex, ToRemoveIndex)
61 Возвращает OldIDsToNewIDs
```

<a id="sym-312705"></a>

## PV::Facades::FBoneFacade::FBoneFacade

Plugins/Experimental/ProceduralVegetationEditor/Source/ProceduralVegetation/Public/Facades/PVBoneFacade.h, строка 33 · prototype

```
PV::Facades::FBoneFacade::FBoneFacade(FManagedArrayCollection & InCollection)
```

[Разбор связанной реализации](symbols-0311.md#sym-310336)

<a id="sym-312706"></a>

## PV::Facades::FBoneFacade::FBoneFacade

Plugins/Experimental/ProceduralVegetationEditor/Source/ProceduralVegetation/Public/Facades/PVBoneFacade.h, строка 35 · prototype

```
PV::Facades::FBoneFacade::FBoneFacade(const FManagedArrayCollection & InCollection)
```

[Разбор связанной реализации](symbols-0311.md#sym-310337)

<a id="sym-312707"></a>

## PV::Facades::FBoneFacade::DefineSchema

Plugins/Experimental/ProceduralVegetationEditor/Source/ProceduralVegetation/Public/Facades/PVBoneFacade.h, строка 37 · prototype

```
void PV::Facades::FBoneFacade::DefineSchema(FManagedArrayCollection & InCollection)
```

[Разбор связанной реализации](symbols-0311.md#sym-310338)

<a id="sym-312708"></a>

## PV::Facades::FBoneFacade::IsValid

Plugins/Experimental/ProceduralVegetationEditor/Source/ProceduralVegetation/Public/Facades/PVBoneFacade.h, строка 39 · prototype

```
bool PV::Facades::FBoneFacade::IsValid() const
```

[Разбор связанной реализации](symbols-0311.md#sym-310339)

<a id="sym-312709"></a>

## PV::Facades::FBoneFacade::GetPointIds

Plugins/Experimental/ProceduralVegetationEditor/Source/ProceduralVegetation/Public/Facades/PVBoneFacade.h, строка 41 · prototype

```
void PV::Facades::FBoneFacade::GetPointIds(TArray<int32> & OutVertexPointIds) const
```

[Разбор связанной реализации](symbols-0311.md#sym-310340)

<a id="sym-312710"></a>

## PV::Facades::FBoneFacade::GetBoneNames

Plugins/Experimental/ProceduralVegetationEditor/Source/ProceduralVegetation/Public/Facades/PVBoneFacade.h, строка 43 · prototype

```
const TManagedArray<FString> & PV::Facades::FBoneFacade::GetBoneNames() const
```

[Разбор связанной реализации](symbols-0311.md#sym-310341)

<a id="sym-312711"></a>

## PV::Facades::FBoneFacade::GetBoneParentIndices

Plugins/Experimental/ProceduralVegetationEditor/Source/ProceduralVegetation/Public/Facades/PVBoneFacade.h, строка 45 · prototype

```
const TManagedArray<int32> & PV::Facades::FBoneFacade::GetBoneParentIndices() const
```

[Разбор связанной реализации](symbols-0311.md#sym-310342)

<a id="sym-312712"></a>

## PV::Facades::FBoneFacade::GetBonePoses

Plugins/Experimental/ProceduralVegetationEditor/Source/ProceduralVegetation/Public/Facades/PVBoneFacade.h, строка 47 · prototype

```
const TManagedArray<FTransform> & PV::Facades::FBoneFacade::GetBonePoses() const
```

[Разбор связанной реализации](symbols-0311.md#sym-310343)

<a id="sym-312713"></a>

## PV::Facades::FBoneFacade::GetVertexPointIds

Plugins/Experimental/ProceduralVegetationEditor/Source/ProceduralVegetation/Public/Facades/PVBoneFacade.h, строка 49 · prototype

```
const TManagedArray<int32> & PV::Facades::FBoneFacade::GetVertexPointIds() const
```

[Разбор связанной реализации](symbols-0311.md#sym-310344)

<a id="sym-312714"></a>

## PV::Facades::FBoneFacade::ModifyVertexPointIds

Plugins/Experimental/ProceduralVegetationEditor/Source/ProceduralVegetation/Public/Facades/PVBoneFacade.h, строка 51 · prototype

```
TManagedArray<int32> & PV::Facades::FBoneFacade::ModifyVertexPointIds()
```

[Разбор связанной реализации](symbols-0311.md#sym-310345)

<a id="sym-312715"></a>

## PV::Facades::FBoneFacade::SetWindSimulationData

Plugins/Experimental/ProceduralVegetationEditor/Source/ProceduralVegetation/Public/Facades/PVBoneFacade.h, строка 53 · prototype

```
void PV::Facades::FBoneFacade::SetWindSimulationData(FManagedArrayCollection & Collection)
```

[Разбор связанной реализации](symbols-0311.md#sym-310351)

<a id="sym-312716"></a>

## PV::Facades::FBoneFacade::CreateBoneData

Plugins/Experimental/ProceduralVegetationEditor/Source/ProceduralVegetation/Public/Facades/PVBoneFacade.h, строка 55 · prototype

```
bool PV::Facades::FBoneFacade::CreateBoneData(TArray<FBoneNode> & Bones,const float ReductionStrength,bool bSetWindData=true)
```

[Разбор связанной реализации](symbols-0311.md#sym-310352)

<a id="sym-312717"></a>

## PV::Facades::FBoneFacade::FindClosestBone

Plugins/Experimental/ProceduralVegetationEditor/Source/ProceduralVegetation/Public/Facades/PVBoneFacade.h, строка 57 · prototype

```
FBoneNode * PV::Facades::FBoneFacade::FindClosestBone(const FManagedArrayCollection & Collection,TArray<FBoneNode> & Bones,const int32 PointID)
```

[Разбор связанной реализации](symbols-0311.md#sym-310353)

<a id="sym-312718"></a>

## PV::Facades::FBoneFacade::GetBoneDataFromCollection

Plugins/Experimental/ProceduralVegetationEditor/Source/ProceduralVegetation/Public/Facades/PVBoneFacade.h, строка 59 · prototype

```
TArray<FBoneNode> PV::Facades::FBoneFacade::GetBoneDataFromCollection() const
```

[Разбор связанной реализации](symbols-0311.md#sym-310355)

<a id="sym-312719"></a>

## PV::Facades::FBoneFacade::SetBoneDataToCollection

Plugins/Experimental/ProceduralVegetationEditor/Source/ProceduralVegetation/Public/Facades/PVBoneFacade.h, строка 61 · prototype

```
void PV::Facades::FBoneFacade::SetBoneDataToCollection(TArray<FBoneNode> & Bones)
```

[Разбор связанной реализации](symbols-0311.md#sym-310356)

<a id="sym-312720"></a>

## PV::Facades::FBranchFacade::FBranchFacade

Plugins/Experimental/ProceduralVegetationEditor/Source/ProceduralVegetation/Public/Facades/PVBranchFacade.h, строка 19 · prototype

```
PV::Facades::FBranchFacade::FBranchFacade(FManagedArrayCollection & InCollection)
```

[Разбор связанной реализации](symbols-0311.md#sym-310357)

<a id="sym-312721"></a>

## PV::Facades::FBranchFacade::FBranchFacade

Plugins/Experimental/ProceduralVegetationEditor/Source/ProceduralVegetation/Public/Facades/PVBranchFacade.h, строка 20 · prototype

```
PV::Facades::FBranchFacade::FBranchFacade(const FManagedArrayCollection & InCollection)
```

[Разбор связанной реализации](symbols-0311.md#sym-310358)

<a id="sym-312722"></a>

## PV::Facades::FBranchFacade::IsConst

Plugins/Experimental/ProceduralVegetationEditor/Source/ProceduralVegetation/Public/Facades/PVBranchFacade.h, строка 22 · function

```
bool PV::Facades::FBranchFacade::IsConst() const
```

Результат определяет оператор == для левого операнда Collection и правого операнда nullptr.

AST · строки 22–22

```
22 Возвращает Collection == nullptr
```

<a id="sym-312723"></a>

## PV::Facades::FBranchFacade::IsValid

Plugins/Experimental/ProceduralVegetationEditor/Source/ProceduralVegetation/Public/Facades/PVBranchFacade.h, строка 24 · prototype

```
bool PV::Facades::FBranchFacade::IsValid() const
```

[Разбор связанной реализации](symbols-0311.md#sym-310359)

<a id="sym-312724"></a>

## PV::Facades::FBranchFacade::GetElementCount

Plugins/Experimental/ProceduralVegetationEditor/Source/ProceduralVegetation/Public/Facades/PVBranchFacade.h, строка 26 · prototype

```
int32 PV::Facades::FBranchFacade::GetElementCount() const
```

[Разбор связанной реализации](symbols-0311.md#sym-310360)

<a id="sym-312725"></a>

## PV::Facades::FBranchFacade::GetPoints

Plugins/Experimental/ProceduralVegetationEditor/Source/ProceduralVegetation/Public/Facades/PVBranchFacade.h, строка 28 · prototype

```
const TArray<int32> & PV::Facades::FBranchFacade::GetPoints(int32 Index) const
```

[Разбор связанной реализации](symbols-0311.md#sym-310361)

<a id="sym-312726"></a>

## PV::Facades::FBranchFacade::GetRootPoint

Plugins/Experimental/ProceduralVegetationEditor/Source/ProceduralVegetation/Public/Facades/PVBranchFacade.h, строка 30 · prototype

```
int32 PV::Facades::FBranchFacade::GetRootPoint(int32 Index) const
```

[Разбор связанной реализации](symbols-0311.md#sym-310362)

<a id="sym-312727"></a>

## PV::Facades::FBranchFacade::SetPoints

Plugins/Experimental/ProceduralVegetationEditor/Source/ProceduralVegetation/Public/Facades/PVBranchFacade.h, строка 32 · prototype

```
void PV::Facades::FBranchFacade::SetPoints(int32 Index,TArray<int32> InPoints)
```

[Разбор связанной реализации](symbols-0311.md#sym-310363)

<a id="sym-312728"></a>

## PV::Facades::FBranchFacade::GetChildren

Plugins/Experimental/ProceduralVegetationEditor/Source/ProceduralVegetation/Public/Facades/PVBranchFacade.h, строка 34 · prototype

```
const TArray<int32> & PV::Facades::FBranchFacade::GetChildren(int32 Index) const
```

[Разбор связанной реализации](symbols-0311.md#sym-310364)

<a id="sym-312729"></a>

## PV::Facades::FBranchFacade::GetImmediateChildren

Plugins/Experimental/ProceduralVegetationEditor/Source/ProceduralVegetation/Public/Facades/PVBranchFacade.h, строка 36 · prototype

```
TArray<int32> PV::Facades::FBranchFacade::GetImmediateChildren(int32 Index) const
```

[Разбор связанной реализации](symbols-0311.md#sym-310365)

<a id="sym-312730"></a>

## PV::Facades::FBranchFacade::SetChildren

Plugins/Experimental/ProceduralVegetationEditor/Source/ProceduralVegetation/Public/Facades/PVBranchFacade.h, строка 38 · prototype

```
void PV::Facades::FBranchFacade::SetChildren(int32 Index,TArray<int32> InChildren)
```

[Разбор связанной реализации](symbols-0311.md#sym-310367)

<a id="sym-312731"></a>

## PV::Facades::FBranchFacade::GetParents

Plugins/Experimental/ProceduralVegetationEditor/Source/ProceduralVegetation/Public/Facades/PVBranchFacade.h, строка 40 · prototype

```
const TArray<int32> & PV::Facades::FBranchFacade::GetParents(int32 Index) const
```

[Разбор связанной реализации](symbols-0311.md#sym-310368)

<a id="sym-312732"></a>

## PV::Facades::FBranchFacade::GetParentIndex

Plugins/Experimental/ProceduralVegetationEditor/Source/ProceduralVegetation/Public/Facades/PVBranchFacade.h, строка 42 · prototype

```
int32 PV::Facades::FBranchFacade::GetParentIndex(int32 BranchIndex) const
```

[Разбор связанной реализации](symbols-0311.md#sym-310369)

<a id="sym-312733"></a>

## PV::Facades::FBranchFacade::GetParentBranchNumber

Plugins/Experimental/ProceduralVegetationEditor/Source/ProceduralVegetation/Public/Facades/PVBranchFacade.h, строка 44 · prototype

```
int32 PV::Facades::FBranchFacade::GetParentBranchNumber(int32 BranchIndex) const
```

[Разбор связанной реализации](symbols-0311.md#sym-310370)

<a id="sym-312734"></a>

## PV::Facades::FBranchFacade::SetParentBranchNumber

Plugins/Experimental/ProceduralVegetationEditor/Source/ProceduralVegetation/Public/Facades/PVBranchFacade.h, строка 46 · prototype

```
void PV::Facades::FBranchFacade::SetParentBranchNumber(int32 BranchIndex,int32 InParentBranchNumber)
```

[Разбор связанной реализации](symbols-0311.md#sym-310371)

<a id="sym-312735"></a>

## PV::Facades::FBranchFacade::GetParentBranchNumbers

Plugins/Experimental/ProceduralVegetationEditor/Source/ProceduralVegetation/Public/Facades/PVBranchFacade.h, строка 48 · prototype

```
const TManagedArray<int32> & PV::Facades::FBranchFacade::GetParentBranchNumbers() const
```

[Разбор связанной реализации](symbols-0311.md#sym-310372)

<a id="sym-312736"></a>

## PV::Facades::FBranchFacade::SetParents

Plugins/Experimental/ProceduralVegetationEditor/Source/ProceduralVegetation/Public/Facades/PVBranchFacade.h, строка 50 · prototype

```
void PV::Facades::FBranchFacade::SetParents(int32 Index,TArray<int32> InParents)
```

[Разбор связанной реализации](symbols-0311.md#sym-310373)

<a id="sym-312737"></a>

## PV::Facades::FBranchFacade::GetBranchNumber

Plugins/Experimental/ProceduralVegetationEditor/Source/ProceduralVegetation/Public/Facades/PVBranchFacade.h, строка 52 · prototype

```
int32 PV::Facades::FBranchFacade::GetBranchNumber(int32 Index) const
```

[Разбор связанной реализации](symbols-0311.md#sym-310374)

<a id="sym-312738"></a>

## PV::Facades::FBranchFacade::SetBranchNumber

Plugins/Experimental/ProceduralVegetationEditor/Source/ProceduralVegetation/Public/Facades/PVBranchFacade.h, строка 54 · prototype

```
void PV::Facades::FBranchFacade::SetBranchNumber(int32 Index,int32 InBranchNumber)
```

[Разбор связанной реализации](symbols-0311.md#sym-310375)

<a id="sym-312739"></a>

## PV::Facades::FBranchFacade::GetBranchFoliageIDs

Plugins/Experimental/ProceduralVegetationEditor/Source/ProceduralVegetation/Public/Facades/PVBranchFacade.h, строка 56 · prototype

```
const TArray<int32> & PV::Facades::FBranchFacade::GetBranchFoliageIDs(int32 Index) const
```

[Разбор связанной реализации](symbols-0311.md#sym-310376)

<a id="sym-312740"></a>

## PV::Facades::FBranchFacade::SetBranchFoliageIDs

Plugins/Experimental/ProceduralVegetationEditor/Source/ProceduralVegetation/Public/Facades/PVBranchFacade.h, строка 58 · prototype

```
void PV::Facades::FBranchFacade::SetBranchFoliageIDs(int32 Index,TArray<int32> InBranchFoliageIDs)
```

[Разбор связанной реализации](symbols-0311.md#sym-310377)

<a id="sym-312741"></a>

## PV::Facades::FBranchFacade::GetBranchPlantNumber

Plugins/Experimental/ProceduralVegetationEditor/Source/ProceduralVegetation/Public/Facades/PVBranchFacade.h, строка 60 · prototype

```
int32 PV::Facades::FBranchFacade::GetBranchPlantNumber(int32 Index) const
```

[Разбор связанной реализации](symbols-0311.md#sym-310378)

<a id="sym-312742"></a>

## PV::Facades::FBranchFacade::SetBranchPlantNumber

Plugins/Experimental/ProceduralVegetationEditor/Source/ProceduralVegetation/Public/Facades/PVBranchFacade.h, строка 62 · prototype

```
void PV::Facades::FBranchFacade::SetBranchPlantNumber(int32 Index,int32 InPlantNumber)
```

[Разбор связанной реализации](symbols-0311.md#sym-310379)

<a id="sym-312743"></a>

## PV::Facades::FBranchFacade::GetBranchSourceBudNumber

Plugins/Experimental/ProceduralVegetationEditor/Source/ProceduralVegetation/Public/Facades/PVBranchFacade.h, строка 64 · prototype

```
int32 PV::Facades::FBranchFacade::GetBranchSourceBudNumber(int32 Index) const
```

[Разбор связанной реализации](symbols-0311.md#sym-310380)

<a id="sym-312744"></a>

## PV::Facades::FBranchFacade::SetBranchSourceBudNumber

Plugins/Experimental/ProceduralVegetationEditor/Source/ProceduralVegetation/Public/Facades/PVBranchFacade.h, строка 66 · prototype

```
void PV::Facades::FBranchFacade::SetBranchSourceBudNumber(int32 Index,int32 InSourceBudNumber)
```

[Разбор связанной реализации](symbols-0311.md#sym-310381)

<a id="sym-312745"></a>

## PV::Facades::FBranchFacade::GetParentBranchIndices

Plugins/Experimental/ProceduralVegetationEditor/Source/ProceduralVegetation/Public/Facades/PVBranchFacade.h, строка 68 · prototype

```
TArray<int32> PV::Facades::FBranchFacade::GetParentBranchIndices(int BranchIndex) const
```

Реализация для этой записи пока не установлена.

<a id="sym-312746"></a>

## PV::Facades::FBranchFacade::GetParentBranchIndex

Plugins/Experimental/ProceduralVegetationEditor/Source/ProceduralVegetation/Public/Facades/PVBranchFacade.h, строка 70 · prototype

```
int32 PV::Facades::FBranchFacade::GetParentBranchIndex(int32 BranchIndex) const
```

[Разбор связанной реализации](symbols-0311.md#sym-310383)

<a id="sym-312747"></a>

## PV::Facades::FBranchFacade::GetHierarchyGenerationNumber

Plugins/Experimental/ProceduralVegetationEditor/Source/ProceduralVegetation/Public/Facades/PVBranchFacade.h, строка 72 · prototype

```
int32 PV::Facades::FBranchFacade::GetHierarchyGenerationNumber(int32 Index) const
```

[Разбор связанной реализации](symbols-0311.md#sym-310384)

<a id="sym-312748"></a>

## PV::Facades::FBranchFacade::GetBranchNumbers

Plugins/Experimental/ProceduralVegetationEditor/Source/ProceduralVegetation/Public/Facades/PVBranchFacade.h, строка 74 · prototype

```
const TManagedArray<int32> & PV::Facades::FBranchFacade::GetBranchNumbers() const
```

[Разбор связанной реализации](symbols-0311.md#sym-310385)

<a id="sym-312749"></a>

## PV::Facades::FBranchFacade::GetBranchUVMaterial

Plugins/Experimental/ProceduralVegetationEditor/Source/ProceduralVegetation/Public/Facades/PVBranchFacade.h, строка 76 · prototype

```
int32 PV::Facades::FBranchFacade::GetBranchUVMaterial(int32 Index) const
```

[Разбор связанной реализации](symbols-0311.md#sym-310386)

<a id="sym-312750"></a>

## PV::Facades::FBranchFacade::SetBranchUVMaterial

Plugins/Experimental/ProceduralVegetationEditor/Source/ProceduralVegetation/Public/Facades/PVBranchFacade.h, строка 78 · prototype

```
void PV::Facades::FBranchFacade::SetBranchUVMaterial(int32 Index,int32 InMaterial)
```

[Разбор связанной реализации](symbols-0311.md#sym-310387)

<a id="sym-312751"></a>

## PV::Facades::FBranchFacade::GetBranchHierarchyNumber

Plugins/Experimental/ProceduralVegetationEditor/Source/ProceduralVegetation/Public/Facades/PVBranchFacade.h, строка 80 · prototype

```
int32 PV::Facades::FBranchFacade::GetBranchHierarchyNumber(int32 Index) const
```

[Разбор связанной реализации](symbols-0311.md#sym-310388)

<a id="sym-312752"></a>

## PV::Facades::FBranchFacade::GetBranchHierarchyNumbers

Plugins/Experimental/ProceduralVegetationEditor/Source/ProceduralVegetation/Public/Facades/PVBranchFacade.h, строка 82 · prototype

```
const TManagedArray<int32> & PV::Facades::FBranchFacade::GetBranchHierarchyNumbers() const
```

[Разбор связанной реализации](symbols-0311.md#sym-310389)

<a id="sym-312753"></a>

## PV::Facades::FBranchFacade::SetBranchHierarchyNumber

Plugins/Experimental/ProceduralVegetationEditor/Source/ProceduralVegetation/Public/Facades/PVBranchFacade.h, строка 84 · prototype

```
void PV::Facades::FBranchFacade::SetBranchHierarchyNumber(int32 Index,int32 InBranchHierarchyNumber)
```

[Разбор связанной реализации](symbols-0311.md#sym-310390)

<a id="sym-312754"></a>

## PV::Facades::FBranchFacade::GetBranchSimulationGroupIndex

Plugins/Experimental/ProceduralVegetationEditor/Source/ProceduralVegetation/Public/Facades/PVBranchFacade.h, строка 86 · prototype

```
int32 PV::Facades::FBranchFacade::GetBranchSimulationGroupIndex(int32 Index) const
```

[Разбор связанной реализации](symbols-0311.md#sym-310391)

<a id="sym-312755"></a>

## PV::Facades::FBranchFacade::SetBranchSimulationGroupIndex

Plugins/Experimental/ProceduralVegetationEditor/Source/ProceduralVegetation/Public/Facades/PVBranchFacade.h, строка 88 · prototype

```
void PV::Facades::FBranchFacade::SetBranchSimulationGroupIndex(int32 Index,int32 InLogicalDepth)
```

[Разбор связанной реализации](symbols-0311.md#sym-310392)

<a id="sym-312756"></a>

## PV::Facades::FBranchFacade::SetTrunkMaterialPath

Plugins/Experimental/ProceduralVegetationEditor/Source/ProceduralVegetation/Public/Facades/PVBranchFacade.h, строка 90 · prototype

```
void PV::Facades::FBranchFacade::SetTrunkMaterialPath(const FString & InPath)
```

[Разбор связанной реализации](symbols-0311.md#sym-310393)

<a id="sym-312757"></a>

## PV::Facades::FBranchFacade::GetTrunkMaterialPath

Plugins/Experimental/ProceduralVegetationEditor/Source/ProceduralVegetation/Public/Facades/PVBranchFacade.h, строка 92 · prototype

```
FString PV::Facades::FBranchFacade::GetTrunkMaterialPath() const
```

[Разбор связанной реализации](symbols-0311.md#sym-310394)

<a id="sym-312758"></a>

## PV::Facades::FBranchFacade::SetTrunkURange

Plugins/Experimental/ProceduralVegetationEditor/Source/ProceduralVegetation/Public/Facades/PVBranchFacade.h, строка 94 · prototype

```
void PV::Facades::FBranchFacade::SetTrunkURange(TArray<FVector2f> InURange)
```

[Разбор связанной реализации](symbols-0311.md#sym-310395)

<a id="sym-312759"></a>

## PV::Facades::FBranchFacade::GetTrunkURange

Plugins/Experimental/ProceduralVegetationEditor/Source/ProceduralVegetation/Public/Facades/PVBranchFacade.h, строка 96 · prototype

```
const TArray<FVector2f> & PV::Facades::FBranchFacade::GetTrunkURange() const
```

[Разбор связанной реализации](symbols-0311.md#sym-310396)

<a id="sym-312760"></a>

## PV::Facades::FBranchFacade::CopyEntry

Plugins/Experimental/ProceduralVegetationEditor/Source/ProceduralVegetation/Public/Facades/PVBranchFacade.h, строка 98 · prototype

```
void PV::Facades::FBranchFacade::CopyEntry(int32 FromIndex,int32 ToIndex)
```

[Разбор связанной реализации](symbols-0311.md#sym-310397)

<a id="sym-312761"></a>

## PV::Facades::FBranchFacade::RemoveEntries

Plugins/Experimental/ProceduralVegetationEditor/Source/ProceduralVegetation/Public/Facades/PVBranchFacade.h, строка 100 · prototype

```
void PV::Facades::FBranchFacade::RemoveEntries(int32 NumEntries,int32 StartIndex)
```

[Разбор связанной реализации](symbols-0311.md#sym-310398)

<a id="sym-312762"></a>

## PV::Facades::FBranchFacade::GetSortedBranchIndicesByHierarchy

Plugins/Experimental/ProceduralVegetationEditor/Source/ProceduralVegetation/Public/Facades/PVBranchFacade.h, строка 102 · prototype

```
void PV::Facades::FBranchFacade::GetSortedBranchIndicesByHierarchy(TArray<int32> & OutSortedIndices) const
```

[Разбор связанной реализации](symbols-0311.md#sym-310399)

<a id="sym-312763"></a>

## PV::Facades::FBranchFacade::GetBranchIndexFromPointIndex

Plugins/Experimental/ProceduralVegetationEditor/Source/ProceduralVegetation/Public/Facades/PVBranchFacade.h, строка 104 · prototype

```
int32 PV::Facades::FBranchFacade::GetBranchIndexFromPointIndex(int32 PointIndex) const
```

[Разбор связанной реализации](symbols-0311.md#sym-310401)

<a id="sym-312764"></a>

## PV::Facades::FBranchFacade::AddElements

Plugins/Experimental/ProceduralVegetationEditor/Source/ProceduralVegetation/Public/Facades/PVBranchFacade.h, строка 106 · prototype

```
int32 PV::Facades::FBranchFacade::AddElements(int NumElements)
```

[Разбор связанной реализации](symbols-0311.md#sym-310402)

<a id="sym-312765"></a>

## PV::Facades::FBranchFacade::FillParents

Plugins/Experimental/ProceduralVegetationEditor/Source/ProceduralVegetation/Public/Facades/PVBranchFacade.h, строка 108 · prototype

```
void PV::Facades::FBranchFacade::FillParents(const TArray<TArray<int32>> & InputArray)
```

[Разбор связанной реализации](symbols-0311.md#sym-310403)

<a id="sym-312766"></a>

## PV::Facades::FBranchFacade::RecomputeBranchChildren

Plugins/Experimental/ProceduralVegetationEditor/Source/ProceduralVegetation/Public/Facades/PVBranchFacade.h, строка 110 · prototype

```
void PV::Facades::FBranchFacade::RecomputeBranchChildren()
```

[Разбор связанной реализации](symbols-0311.md#sym-310404)

<a id="sym-312767"></a>

## PV::Facades::FBranchFacade::ComputeDescendantsForBranchNumber

Plugins/Experimental/ProceduralVegetationEditor/Source/ProceduralVegetation/Public/Facades/PVBranchFacade.h, строка 112 · prototype

```
TArray<int32> PV::Facades::FBranchFacade::ComputeDescendantsForBranchNumber(const int32 BranchNumber,const TMap<int32,TArray<int32>> & ImmediateChildren,TMap<int32,TArray<int32>> & Memo,TSet<int32> & VisitingSet)
```

[Разбор связанной реализации](symbols-0311.md#sym-310405)

<a id="sym-312768"></a>

## PV::Facades::FBranchFacade::ComputeParentsForBranchNumber

Plugins/Experimental/ProceduralVegetationEditor/Source/ProceduralVegetation/Public/Facades/PVBranchFacade.h, строка 118 · prototype

```
TArray<int32> PV::Facades::FBranchFacade::ComputeParentsForBranchNumber(const int32 BranchNumber,const TMap<int32,int32> & BranchNumbersToBranchParentNumbers,TMap<int32,TArray<int32>> & Memo,TSet<int32> & VisitedParents)
```

[Разбор связанной реализации](symbols-0311.md#sym-310406)

<a id="sym-312769"></a>

## PV::Facades::FBranchFacade::RecomputeBranchParents

Plugins/Experimental/ProceduralVegetationEditor/Source/ProceduralVegetation/Public/Facades/PVBranchFacade.h, строка 121 · prototype

```
void PV::Facades::FBranchFacade::RecomputeBranchParents()
```

[Разбор связанной реализации](symbols-0311.md#sym-310407)

<a id="sym-312770"></a>

## PV::Facades::FBranchFacade::FillChildren

Plugins/Experimental/ProceduralVegetationEditor/Source/ProceduralVegetation/Public/Facades/PVBranchFacade.h, строка 123 · prototype

```
void PV::Facades::FBranchFacade::FillChildren(const TArray<TArray<int32>> & InputArray)
```

[Разбор связанной реализации](symbols-0311.md#sym-310408)

<a id="sym-312771"></a>

## PV::Facades::FBranchFacade::FillBranchPoints

Plugins/Experimental/ProceduralVegetationEditor/Source/ProceduralVegetation/Public/Facades/PVBranchFacade.h, строка 125 · prototype

```
void PV::Facades::FBranchFacade::FillBranchPoints(const TArray<TArray<int32>> & InputArray)
```

[Разбор связанной реализации](symbols-0311.md#sym-310409)

<a id="sym-312772"></a>

## PV::Facades::FBranchFacade::FillBranchNumbers

Plugins/Experimental/ProceduralVegetationEditor/Source/ProceduralVegetation/Public/Facades/PVBranchFacade.h, строка 127 · prototype

```
void PV::Facades::FBranchFacade::FillBranchNumbers(const TArray<int32> & InputArray)
```

[Разбор связанной реализации](symbols-0311.md#sym-310410)

<a id="sym-312773"></a>

## PV::Facades::FBranchFacade::FillBranchSourceBudNumber

Plugins/Experimental/ProceduralVegetationEditor/Source/ProceduralVegetation/Public/Facades/PVBranchFacade.h, строка 129 · prototype

```
void PV::Facades::FBranchFacade::FillBranchSourceBudNumber(const TArray<int32> & InputArray)
```

[Разбор связанной реализации](symbols-0311.md#sym-310411)

<a id="sym-312774"></a>

## PV::Facades::FBranchFacade::FillBranchHierarchyNumber

Plugins/Experimental/ProceduralVegetationEditor/Source/ProceduralVegetation/Public/Facades/PVBranchFacade.h, строка 131 · prototype

```
void PV::Facades::FBranchFacade::FillBranchHierarchyNumber(const TArray<int32> & InputArray)
```

[Разбор связанной реализации](symbols-0311.md#sym-310412)

<a id="sym-312775"></a>

## PV::Facades::FBranchFacade::FillBranchParentNumbers

Plugins/Experimental/ProceduralVegetationEditor/Source/ProceduralVegetation/Public/Facades/PVBranchFacade.h, строка 133 · prototype

```
void PV::Facades::FBranchFacade::FillBranchParentNumbers(const TArray<int32> & InputArray)
```

[Разбор связанной реализации](symbols-0311.md#sym-310413)

<a id="sym-312776"></a>

## PV::Facades::FBranchFacade::FillPlantNumbers

Plugins/Experimental/ProceduralVegetationEditor/Source/ProceduralVegetation/Public/Facades/PVBranchFacade.h, строка 135 · prototype

```
void PV::Facades::FBranchFacade::FillPlantNumbers(const TArray<int32> & InputArray)
```

[Разбор связанной реализации](symbols-0311.md#sym-310414)

<a id="sym-312777"></a>

## PV::Facades::FBranchFacade::SetBranchNumbersFromIndex

Plugins/Experimental/ProceduralVegetationEditor/Source/ProceduralVegetation/Public/Facades/PVBranchFacade.h, строка 137 · prototype

```
void PV::Facades::FBranchFacade::SetBranchNumbersFromIndex(const TArray<int32> & InputArray,const int32 StartIndex)
```

[Разбор связанной реализации](symbols-0311.md#sym-310426)

<a id="sym-312778"></a>

## PV::Facades::FBranchFacade::SetParentBranchNumbersFromIndex

Plugins/Experimental/ProceduralVegetationEditor/Source/ProceduralVegetation/Public/Facades/PVBranchFacade.h, строка 139 · prototype

```
void PV::Facades::FBranchFacade::SetParentBranchNumbersFromIndex(const TArray<int32> & InputArray,const int32 StartIndex)
```

[Разбор связанной реализации](symbols-0311.md#sym-310427)

<a id="sym-312779"></a>

## PV::Facades::FBranchFacade::SetBranchHierarchyNumbersFromIndex

Plugins/Experimental/ProceduralVegetationEditor/Source/ProceduralVegetation/Public/Facades/PVBranchFacade.h, строка 141 · prototype

```
void PV::Facades::FBranchFacade::SetBranchHierarchyNumbersFromIndex(const TArray<int32> & InputArray,const int32 StartIndex)
```

[Разбор связанной реализации](symbols-0311.md#sym-310428)

<a id="sym-312780"></a>

## PV::Facades::FBranchFacade::GetValueFromAccessor

Plugins/Experimental/ProceduralVegetationEditor/Source/ProceduralVegetation/Public/Facades/PVBranchFacade.h, строка 144 · function

```
bool PV::Facades::FBranchFacade::GetValueFromAccessor(TManagedArrayAccessor<T> Accessor,T & OutValue,int32 Index,const T DefaultValue) const
```

AST · строки 144–154

```
146 Если ((Accessor).IsValid() && (Accessor).IsValidIndex(Index))
148   Записывает в OutValue значение (Accessor)[Index]
149   Возвращает true
149   Операция — ;
152 Записывает в OutValue значение DefaultValue
153 Возвращает false
```

<a id="sym-312781"></a>

## PV::Facades::FBranchFacade::IsTrunk

Plugins/Experimental/ProceduralVegetationEditor/Source/ProceduralVegetation/Public/Facades/PVBranchFacade.h, строка 156 · prototype

```
bool PV::Facades::FBranchFacade::IsTrunk(int32 Index) const
```

[Разбор связанной реализации](symbols-0311.md#sym-310415)

<a id="sym-312782"></a>

## PV::Facades::FBranchFacade::GetParents

Plugins/Experimental/ProceduralVegetationEditor/Source/ProceduralVegetation/Public/Facades/PVBranchFacade.h, строка 158 · prototype

```
void PV::Facades::FBranchFacade::GetParents(int32 Index,TArray<int32> & OutValue) const
```

[Разбор связанной реализации](symbols-0311.md#sym-310416)

<a id="sym-312783"></a>

## PV::Facades::FBranchFacade::GetChildren

Plugins/Experimental/ProceduralVegetationEditor/Source/ProceduralVegetation/Public/Facades/PVBranchFacade.h, строка 160 · prototype

```
void PV::Facades::FBranchFacade::GetChildren(int32 Index,TArray<int32> & OutValue) const
```

[Разбор связанной реализации](symbols-0311.md#sym-310417)

<a id="sym-312784"></a>

## PV::Facades::FBranchFacade::GetBranchPoints

Plugins/Experimental/ProceduralVegetationEditor/Source/ProceduralVegetation/Public/Facades/PVBranchFacade.h, строка 162 · prototype

```
void PV::Facades::FBranchFacade::GetBranchPoints(int32 Index,TArray<int32> & OutValue) const
```

[Разбор связанной реализации](symbols-0311.md#sym-310418)

<a id="sym-312785"></a>

## PV::Facades::FBranchFacade::GetBranchNumber

Plugins/Experimental/ProceduralVegetationEditor/Source/ProceduralVegetation/Public/Facades/PVBranchFacade.h, строка 164 · prototype

```
void PV::Facades::FBranchFacade::GetBranchNumber(int32 Index,int32 & OutValue) const
```

[Разбор связанной реализации](symbols-0311.md#sym-310419)

<a id="sym-312786"></a>

## PV::Facades::FBranchFacade::GetBranchSourceBudNumber

Plugins/Experimental/ProceduralVegetationEditor/Source/ProceduralVegetation/Public/Facades/PVBranchFacade.h, строка 166 · prototype

```
void PV::Facades::FBranchFacade::GetBranchSourceBudNumber(int32 Index,int32 & OutValue) const
```

[Разбор связанной реализации](symbols-0311.md#sym-310420)

<a id="sym-312787"></a>

## PV::Facades::FBranchFacade::GetBranchSourceBudNumbers

Plugins/Experimental/ProceduralVegetationEditor/Source/ProceduralVegetation/Public/Facades/PVBranchFacade.h, строка 168 · prototype

```
const TManagedArray<int32> & PV::Facades::FBranchFacade::GetBranchSourceBudNumbers() const
```

[Разбор связанной реализации](symbols-0311.md#sym-310421)

<a id="sym-312788"></a>

## PV::Facades::FBranchFacade::SetBranchSourceBudNumbersFromIndex

Plugins/Experimental/ProceduralVegetationEditor/Source/ProceduralVegetation/Public/Facades/PVBranchFacade.h, строка 170 · prototype

```
void PV::Facades::FBranchFacade::SetBranchSourceBudNumbersFromIndex(const TArray<int32> & InputArray,const int32 StartIndex)
```

[Разбор связанной реализации](symbols-0311.md#sym-310422)

<a id="sym-312789"></a>

## PV::Facades::FBranchFacade::GetBranchHierarchyNumber

Plugins/Experimental/ProceduralVegetationEditor/Source/ProceduralVegetation/Public/Facades/PVBranchFacade.h, строка 172 · prototype

```
void PV::Facades::FBranchFacade::GetBranchHierarchyNumber(int32 Index,int32 & OutValue) const
```

[Разбор связанной реализации](symbols-0311.md#sym-310423)

<a id="sym-312790"></a>

## PV::Facades::FBranchFacade::GetBranchParentNumber

Plugins/Experimental/ProceduralVegetationEditor/Source/ProceduralVegetation/Public/Facades/PVBranchFacade.h, строка 174 · prototype

```
void PV::Facades::FBranchFacade::GetBranchParentNumber(int32 Index,int32 & OutValue) const
```

[Разбор связанной реализации](symbols-0311.md#sym-310424)

<a id="sym-312791"></a>

## PV::Facades::FBranchFacade::GetPlantNumber

Plugins/Experimental/ProceduralVegetationEditor/Source/ProceduralVegetation/Public/Facades/PVBranchFacade.h, строка 176 · prototype

```
void PV::Facades::FBranchFacade::GetPlantNumber(int32 Index,int32 & OutValue) const
```

[Разбор связанной реализации](symbols-0311.md#sym-310425)

<a id="sym-312792"></a>

## PV::Facades::FBudVectorsFacade::FBudVectorsFacade

Plugins/Experimental/ProceduralVegetationEditor/Source/ProceduralVegetation/Public/Facades/PVBudVectorsFacade.h, строка 26 · prototype

```
PV::Facades::FBudVectorsFacade::FBudVectorsFacade(FManagedArrayCollection & InCollection)
```

[Разбор связанной реализации](symbols-0311.md#sym-310429)

<a id="sym-312793"></a>

## PV::Facades::FBudVectorsFacade::FBudVectorsFacade

Plugins/Experimental/ProceduralVegetationEditor/Source/ProceduralVegetation/Public/Facades/PVBudVectorsFacade.h, строка 27 · prototype

```
PV::Facades::FBudVectorsFacade::FBudVectorsFacade(const FManagedArrayCollection & InCollection)
```

[Разбор связанной реализации](symbols-0311.md#sym-310430)

<a id="sym-312794"></a>

## PV::Facades::FBudVectorsFacade::IsValid

Plugins/Experimental/ProceduralVegetationEditor/Source/ProceduralVegetation/Public/Facades/PVBudVectorsFacade.h, строка 29 · prototype

```
bool PV::Facades::FBudVectorsFacade::IsValid() const
```

[Разбор связанной реализации](symbols-0311.md#sym-310431)

<a id="sym-312795"></a>

## PV::Facades::FBudVectorsFacade::GetBudDirection

Plugins/Experimental/ProceduralVegetationEditor/Source/ProceduralVegetation/Public/Facades/PVBudVectorsFacade.h, строка 31 · prototype

```
const TArray<FVector3f> & PV::Facades::FBudVectorsFacade::GetBudDirection(int32 Index) const
```

[Разбор связанной реализации](symbols-0311.md#sym-310432)

<a id="sym-312796"></a>

## PV::Facades::FBudVectorsFacade::ModifyBudDirections

Plugins/Experimental/ProceduralVegetationEditor/Source/ProceduralVegetation/Public/Facades/PVBudVectorsFacade.h, строка 33 · prototype

```
TManagedArray<TArray<FVector3f>> & PV::Facades::FBudVectorsFacade::ModifyBudDirections()
```

[Разбор связанной реализации](symbols-0311.md#sym-310433)

<a id="sym-312797"></a>

## PV::Facades::FBudVectorsFacade::GetBudDirections

Plugins/Experimental/ProceduralVegetationEditor/Source/ProceduralVegetation/Public/Facades/PVBudVectorsFacade.h, строка 35 · prototype

```
const TManagedArray<TArray<FVector3f>> & PV::Facades::FBudVectorsFacade::GetBudDirections() const
```

[Разбор связанной реализации](symbols-0311.md#sym-310434)

<a id="sym-312798"></a>

## PV::Facades::FFoliageFacade::FFoliageFacade

Plugins/Experimental/ProceduralVegetationEditor/Source/ProceduralVegetation/Public/Facades/PVFoliageFacade.h, строка 40 · prototype

```
PV::Facades::FFoliageFacade::FFoliageFacade(FManagedArrayCollection & InCollection,int32 InitialSize=0)
```

[Разбор связанной реализации](symbols-0311.md#sym-310456)

<a id="sym-312799"></a>

## PV::Facades::FFoliageFacade::FFoliageFacade

Plugins/Experimental/ProceduralVegetationEditor/Source/ProceduralVegetation/Public/Facades/PVFoliageFacade.h, строка 41 · prototype

```
PV::Facades::FFoliageFacade::FFoliageFacade(const FManagedArrayCollection & InCollection)
```

[Разбор связанной реализации](symbols-0311.md#sym-310457)

<a id="sym-312800"></a>

## PV::Facades::FFoliageFacade::IsConst

Plugins/Experimental/ProceduralVegetationEditor/Source/ProceduralVegetation/Public/Facades/PVFoliageFacade.h, строка 43 · function

```
bool PV::Facades::FFoliageFacade::IsConst() const
```

Результат определяет оператор == для левого операнда Collection и правого операнда nullptr.

AST · строки 43–43

```
43 Возвращает Collection == nullptr
```

<a id="sym-312801"></a>

## PV::Facades::FFoliageFacade::IsValid

Plugins/Experimental/ProceduralVegetationEditor/Source/ProceduralVegetation/Public/Facades/PVFoliageFacade.h, строка 45 · prototype

```
bool PV::Facades::FFoliageFacade::IsValid() const
```

[Разбор связанной реализации](symbols-0311.md#sym-310459)

<a id="sym-312802"></a>

## PV::Facades::FFoliageFacade::NumFoliageEntries

Plugins/Experimental/ProceduralVegetationEditor/Source/ProceduralVegetation/Public/Facades/PVFoliageFacade.h, строка 47 · function

```
int32 PV::Facades::FFoliageFacade::NumFoliageEntries() const
```

Возвращает результат NameIdsAttribute.Num без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 47–47

```
47 Возвращает NameIdsAttribute.Num()
```

<a id="sym-312803"></a>

## PV::Facades::FFoliageFacade::GetFoliageEntry

Plugins/Experimental/ProceduralVegetationEditor/Source/ProceduralVegetation/Public/Facades/PVFoliageFacade.h, строка 49 · prototype

```
FFoliageEntryData PV::Facades::FFoliageFacade::GetFoliageEntry(const int32 Index) const
```

[Разбор связанной реализации](symbols-0311.md#sym-310460)

<a id="sym-312804"></a>

## PV::Facades::FFoliageFacade::GetLengthFromRoot

Plugins/Experimental/ProceduralVegetationEditor/Source/ProceduralVegetation/Public/Facades/PVFoliageFacade.h, строка 51 · prototype

```
float PV::Facades::FFoliageFacade::GetLengthFromRoot(int32 Index) const
```

[Разбор связанной реализации](symbols-0311.md#sym-310461)

<a id="sym-312805"></a>

## PV::Facades::FFoliageFacade::SetLengthFromRoot

Plugins/Experimental/ProceduralVegetationEditor/Source/ProceduralVegetation/Public/Facades/PVFoliageFacade.h, строка 53 · prototype

```
void PV::Facades::FFoliageFacade::SetLengthFromRoot(int32 Index,float Input)
```

[Разбор связанной реализации](symbols-0311.md#sym-310462)

<a id="sym-312806"></a>

## PV::Facades::FFoliageFacade::GetParentBoneID

Plugins/Experimental/ProceduralVegetationEditor/Source/ProceduralVegetation/Public/Facades/PVFoliageFacade.h, строка 55 · prototype

```
int32 PV::Facades::FFoliageFacade::GetParentBoneID(int32 Index) const
```

[Разбор связанной реализации](symbols-0311.md#sym-310463)

<a id="sym-312807"></a>

## PV::Facades::FFoliageFacade::SetParentBoneID

Plugins/Experimental/ProceduralVegetationEditor/Source/ProceduralVegetation/Public/Facades/PVFoliageFacade.h, строка 57 · prototype

```
void PV::Facades::FFoliageFacade::SetParentBoneID(int32 Index,int32 Input)
```

[Разбор связанной реализации](symbols-0311.md#sym-310464)

<a id="sym-312808"></a>

## PV::Facades::FFoliageFacade::GetFoliageEntryIdsForBranch

Plugins/Experimental/ProceduralVegetationEditor/Source/ProceduralVegetation/Public/Facades/PVFoliageFacade.h, строка 59 · prototype

```
const TArray<int32> & PV::Facades::FFoliageFacade::GetFoliageEntryIdsForBranch(int32 Index) const
```

[Разбор связанной реализации](symbols-0311.md#sym-310465)

<a id="sym-312809"></a>

## PV::Facades::FFoliageFacade::AddFoliageEntry

Plugins/Experimental/ProceduralVegetationEditor/Source/ProceduralVegetation/Public/Facades/PVFoliageFacade.h, строка 61 · prototype

```
int32 PV::Facades::FFoliageFacade::AddFoliageEntry(const FFoliageEntryData & InputData)
```

[Разбор связанной реализации](symbols-0311.md#sym-310466)

<a id="sym-312810"></a>

## PV::Facades::FFoliageFacade::SetFoliageEntry

Plugins/Experimental/ProceduralVegetationEditor/Source/ProceduralVegetation/Public/Facades/PVFoliageFacade.h, строка 63 · prototype

```
void PV::Facades::FFoliageFacade::SetFoliageEntry(int32 Index,const FFoliageEntryData & InputData)
```

[Разбор связанной реализации](symbols-0311.md#sym-310467)

<a id="sym-312811"></a>

## PV::Facades::FFoliageFacade::SetFoliageIdsArray

Plugins/Experimental/ProceduralVegetationEditor/Source/ProceduralVegetation/Public/Facades/PVFoliageFacade.h, строка 65 · prototype

```
void PV::Facades::FFoliageFacade::SetFoliageIdsArray(int32 Index,TArray<int32> InputIds)
```

[Разбор связанной реализации](symbols-0311.md#sym-310468)

<a id="sym-312812"></a>

## PV::Facades::FFoliageFacade::GetFoliageBranchId

Plugins/Experimental/ProceduralVegetationEditor/Source/ProceduralVegetation/Public/Facades/PVFoliageFacade.h, строка 67 · prototype

```
int32 PV::Facades::FFoliageFacade::GetFoliageBranchId(int32 Index) const
```

[Разбор связанной реализации](symbols-0311.md#sym-310469)

<a id="sym-312813"></a>

## PV::Facades::FFoliageFacade::NumFoliageNames

Plugins/Experimental/ProceduralVegetationEditor/Source/ProceduralVegetation/Public/Facades/PVFoliageFacade.h, строка 69 · function

```
int32 PV::Facades::FFoliageFacade::NumFoliageNames() const
```

Возвращает результат FoliageInfoNamesAttribute.Num без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 69–69

```
69 Возвращает FoliageInfoNamesAttribute.Num()
```

<a id="sym-312814"></a>

## PV::Facades::FFoliageFacade::SetFoliageBranchId

Plugins/Experimental/ProceduralVegetationEditor/Source/ProceduralVegetation/Public/Facades/PVFoliageFacade.h, строка 71 · prototype

```
void PV::Facades::FFoliageFacade::SetFoliageBranchId(int32 Index,int32 InputId)
```

[Разбор связанной реализации](symbols-0311.md#sym-310470)

<a id="sym-312815"></a>

## PV::Facades::FFoliageFacade::IsMaskFoliageEntry

Plugins/Experimental/ProceduralVegetationEditor/Source/ProceduralVegetation/Public/Facades/PVFoliageFacade.h, строка 73 · prototype

```
bool PV::Facades::FFoliageFacade::IsMaskFoliageEntry(int32 Index) const
```

[Разбор связанной реализации](symbols-0311.md#sym-310471)

<a id="sym-312816"></a>

## PV::Facades::FFoliageFacade::SetMaskFoliageEntry

Plugins/Experimental/ProceduralVegetationEditor/Source/ProceduralVegetation/Public/Facades/PVFoliageFacade.h, строка 75 · prototype

```
void PV::Facades::FFoliageFacade::SetMaskFoliageEntry(int32 Index,bool InUseAsMask)
```

[Разбор связанной реализации](symbols-0311.md#sym-310472)

<a id="sym-312817"></a>

## PV::Facades::FFoliageFacade::GetFoliageName

Plugins/Experimental/ProceduralVegetationEditor/Source/ProceduralVegetation/Public/Facades/PVFoliageFacade.h, строка 77 · prototype

```
const FString PV::Facades::FFoliageFacade::GetFoliageName(int32 Index) const
```

[Разбор связанной реализации](symbols-0311.md#sym-310483)

<a id="sym-312818"></a>

## PV::Facades::FFoliageFacade::GetFoliageNames

Plugins/Experimental/ProceduralVegetationEditor/Source/ProceduralVegetation/Public/Facades/PVFoliageFacade.h, строка 79 · prototype

```
TArray<FString> PV::Facades::FFoliageFacade::GetFoliageNames() const
```

[Разбор связанной реализации](symbols-0311.md#sym-310484)

<a id="sym-312819"></a>

## PV::Facades::FFoliageFacade::SetFoliageNamesFromIndex

Plugins/Experimental/ProceduralVegetationEditor/Source/ProceduralVegetation/Public/Facades/PVFoliageFacade.h, строка 81 · prototype

```
void PV::Facades::FFoliageFacade::SetFoliageNamesFromIndex(const TArray<FString> & InputArray,const int32 StartIndex)
```

[Разбор связанной реализации](symbols-0311.md#sym-310485)

<a id="sym-312820"></a>

## PV::Facades::FFoliageFacade::NumFoliageInfo

Plugins/Experimental/ProceduralVegetationEditor/Source/ProceduralVegetation/Public/Facades/PVFoliageFacade.h, строка 83 · function

```
int32 PV::Facades::FFoliageFacade::NumFoliageInfo() const
```

Возвращает результат FoliageInfoNamesAttribute.Num без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 83–83

```
83 Возвращает FoliageInfoNamesAttribute.Num()
```

<a id="sym-312821"></a>

## PV::Facades::FFoliageFacade::GetFoliageInfo

Plugins/Experimental/ProceduralVegetationEditor/Source/ProceduralVegetation/Public/Facades/PVFoliageFacade.h, строка 85 · prototype

```
FPVFoliageInfo PV::Facades::FFoliageFacade::GetFoliageInfo(const int32 Index) const
```

[Разбор связанной реализации](symbols-0311.md#sym-310473)

<a id="sym-312822"></a>

## PV::Facades::FFoliageFacade::GetPivotPoint

Plugins/Experimental/ProceduralVegetationEditor/Source/ProceduralVegetation/Public/Facades/PVFoliageFacade.h, строка 87 · prototype

```
const FVector3f & PV::Facades::FFoliageFacade::GetPivotPoint(int32 Index) const
```

[Разбор связанной реализации](symbols-0311.md#sym-310475)

<a id="sym-312823"></a>

## PV::Facades::FFoliageFacade::GetFoliageInfos

Plugins/Experimental/ProceduralVegetationEditor/Source/ProceduralVegetation/Public/Facades/PVFoliageFacade.h, строка 89 · prototype

```
TArray<FPVFoliageInfo> PV::Facades::FFoliageFacade::GetFoliageInfos() const
```

[Разбор связанной реализации](symbols-0311.md#sym-310474)

<a id="sym-312824"></a>

## PV::Facades::FFoliageFacade::GetUpVector

Plugins/Experimental/ProceduralVegetationEditor/Source/ProceduralVegetation/Public/Facades/PVFoliageFacade.h, строка 91 · prototype

```
const FVector3f & PV::Facades::FFoliageFacade::GetUpVector(int32 Index) const
```

[Разбор связанной реализации](symbols-0311.md#sym-310476)

<a id="sym-312825"></a>

## PV::Facades::FFoliageFacade::GetNormalVector

Plugins/Experimental/ProceduralVegetationEditor/Source/ProceduralVegetation/Public/Facades/PVFoliageFacade.h, строка 93 · prototype

```
const FVector3f & PV::Facades::FFoliageFacade::GetNormalVector(int32 Index) const
```

[Разбор связанной реализации](symbols-0311.md#sym-310477)

<a id="sym-312826"></a>

## PV::Facades::FFoliageFacade::SetPivotPoint

Plugins/Experimental/ProceduralVegetationEditor/Source/ProceduralVegetation/Public/Facades/PVFoliageFacade.h, строка 95 · prototype

```
void PV::Facades::FFoliageFacade::SetPivotPoint(int32 Index,const FVector3f & Input)
```

[Разбор связанной реализации](symbols-0311.md#sym-310478)

<a id="sym-312827"></a>

## PV::Facades::FFoliageFacade::SetUpVector

Plugins/Experimental/ProceduralVegetationEditor/Source/ProceduralVegetation/Public/Facades/PVFoliageFacade.h, строка 97 · prototype

```
void PV::Facades::FFoliageFacade::SetUpVector(int32 Index,const FVector3f & Input)
```

[Разбор связанной реализации](symbols-0311.md#sym-310479)

<a id="sym-312828"></a>

## PV::Facades::FFoliageFacade::SetNormalVector

Plugins/Experimental/ProceduralVegetationEditor/Source/ProceduralVegetation/Public/Facades/PVFoliageFacade.h, строка 99 · prototype

```
void PV::Facades::FFoliageFacade::SetNormalVector(int32 Index,const FVector3f & Input)
```

[Разбор связанной реализации](symbols-0311.md#sym-310480)

<a id="sym-312829"></a>

## PV::Facades::FFoliageFacade::SetScale

Plugins/Experimental/ProceduralVegetationEditor/Source/ProceduralVegetation/Public/Facades/PVFoliageFacade.h, строка 101 · prototype

```
void PV::Facades::FFoliageFacade::SetScale(int32 Index,float Input)
```

[Разбор связанной реализации](symbols-0311.md#sym-310481)

<a id="sym-312830"></a>

## PV::Facades::FFoliageFacade::SetFoliageName

Plugins/Experimental/ProceduralVegetationEditor/Source/ProceduralVegetation/Public/Facades/PVFoliageFacade.h, строка 103 · prototype

```
void PV::Facades::FFoliageFacade::SetFoliageName(int32 Index,const FString & Input)
```

[Разбор связанной реализации](symbols-0311.md#sym-310482)

<a id="sym-312831"></a>

## PV::Facades::FFoliageFacade::SetFoliageNames

Plugins/Experimental/ProceduralVegetationEditor/Source/ProceduralVegetation/Public/Facades/PVFoliageFacade.h, строка 105 · prototype

```
void PV::Facades::FFoliageFacade::SetFoliageNames(const TArray<FString> & InputNames)
```

[Разбор связанной реализации](symbols-0311.md#sym-310486)

<a id="sym-312832"></a>

## PV::Facades::FFoliageFacade::SetFoliageInfo

Plugins/Experimental/ProceduralVegetationEditor/Source/ProceduralVegetation/Public/Facades/PVFoliageFacade.h, строка 107 · prototype

```
void PV::Facades::FFoliageFacade::SetFoliageInfo(const int32 Index,const FString & Input)
```

[Разбор связанной реализации](symbols-0311.md#sym-310487)

<a id="sym-312833"></a>

## PV::Facades::FFoliageFacade::SetFoliageInfos

Plugins/Experimental/ProceduralVegetationEditor/Source/ProceduralVegetation/Public/Facades/PVFoliageFacade.h, строка 109 · prototype

```
void PV::Facades::FFoliageFacade::SetFoliageInfos(const TArray<FPVFoliageInfo> & Infos)
```

[Разбор связанной реализации](symbols-0311.md#sym-310488)

<a id="sym-312834"></a>

## PV::Facades::FFoliageFacade::AppendFoliageInfos

Plugins/Experimental/ProceduralVegetationEditor/Source/ProceduralVegetation/Public/Facades/PVFoliageFacade.h, строка 111 · prototype

```
int32 PV::Facades::FFoliageFacade::AppendFoliageInfos(const TArray<FPVFoliageInfo> & Infos)
```

[Разбор связанной реализации](symbols-0311.md#sym-310489)

<a id="sym-312835"></a>

## PV::Facades::FFoliageFacade::SetFoliagePath

Plugins/Experimental/ProceduralVegetationEditor/Source/ProceduralVegetation/Public/Facades/PVFoliageFacade.h, строка 113 · prototype

```
void PV::Facades::FFoliageFacade::SetFoliagePath(FString InPath)
```

[Разбор связанной реализации](symbols-0311.md#sym-310490)

<a id="sym-312836"></a>

## PV::Facades::FFoliageFacade::GetFoliagePath

Plugins/Experimental/ProceduralVegetationEditor/Source/ProceduralVegetation/Public/Facades/PVFoliageFacade.h, строка 115 · prototype

```
FString PV::Facades::FFoliageFacade::GetFoliagePath() const
```

[Разбор связанной реализации](symbols-0311.md#sym-310491)

<a id="sym-312837"></a>

## PV::Facades::FFoliageFacade::GetElementCount

Plugins/Experimental/ProceduralVegetationEditor/Source/ProceduralVegetation/Public/Facades/PVFoliageFacade.h, строка 117 · prototype

```
int32 PV::Facades::FFoliageFacade::GetElementCount() const
```

[Разбор связанной реализации](symbols-0311.md#sym-310492)

<a id="sym-312838"></a>

## PV::Facades::FFoliageFacade::CopyEntry

Plugins/Experimental/ProceduralVegetationEditor/Source/ProceduralVegetation/Public/Facades/PVFoliageFacade.h, строка 119 · prototype

```
void PV::Facades::FFoliageFacade::CopyEntry(int32 FromIndex,int32 ToIndex)
```

[Разбор связанной реализации](symbols-0311.md#sym-310493)

<a id="sym-312839"></a>

## PV::Facades::FFoliageFacade::RemoveEntries

Plugins/Experimental/ProceduralVegetationEditor/Source/ProceduralVegetation/Public/Facades/PVFoliageFacade.h, строка 121 · prototype

```
void PV::Facades::FFoliageFacade::RemoveEntries(int32 NumEntries,int32 StartIndex)
```

[Разбор связанной реализации](symbols-0311.md#sym-310494)

<a id="sym-312840"></a>

## PV::Facades::FFoliageFacade::GetFoliageTransform

Plugins/Experimental/ProceduralVegetationEditor/Source/ProceduralVegetation/Public/Facades/PVFoliageFacade.h, строка 123 · prototype

```
FTransform PV::Facades::FFoliageFacade::GetFoliageTransform(int32 Id) const
```

[Разбор связанной реализации](symbols-0311.md#sym-310495)

<a id="sym-312841"></a>

## PV::Facades::FFoliageFacade::GetPivotPositions

Plugins/Experimental/ProceduralVegetationEditor/Source/ProceduralVegetation/Public/Facades/PVFoliageFacade.h, строка 125 · prototype

```
const TManagedArray<FVector3f> & PV::Facades::FFoliageFacade::GetPivotPositions() const
```

[Разбор связанной реализации](symbols-0311.md#sym-310496)

<a id="sym-312842"></a>

## PV::Facades::FFoliageFacade::SetPivotPositionsFromIndex

Plugins/Experimental/ProceduralVegetationEditor/Source/ProceduralVegetation/Public/Facades/PVFoliageFacade.h, строка 127 · prototype

```
void PV::Facades::FFoliageFacade::SetPivotPositionsFromIndex(const TArray<FVector3f> & InputArray,const int32 StartIndex)
```

[Разбор связанной реализации](symbols-0311.md#sym-310497)

<a id="sym-312843"></a>

## PV::Facades::FFoliageFacade::ModifyPivotPositions

Plugins/Experimental/ProceduralVegetationEditor/Source/ProceduralVegetation/Public/Facades/PVFoliageFacade.h, строка 129 · prototype

```
TManagedArray<FVector3f> & PV::Facades::FFoliageFacade::ModifyPivotPositions()
```

[Разбор связанной реализации](symbols-0311.md#sym-310498)

<a id="sym-312844"></a>

## PV::Facades::FFoliageFacade::GetFoliageNameIDs

Plugins/Experimental/ProceduralVegetationEditor/Source/ProceduralVegetation/Public/Facades/PVFoliageFacade.h, строка 131 · prototype

```
const TManagedArray<int32> & PV::Facades::FFoliageFacade::GetFoliageNameIDs() const
```

[Разбор связанной реализации](symbols-0311.md#sym-310499)

<a id="sym-312845"></a>

## PV::Facades::FFoliageFacade::SetFoliageNameIDsFromIndex

Plugins/Experimental/ProceduralVegetationEditor/Source/ProceduralVegetation/Public/Facades/PVFoliageFacade.h, строка 133 · prototype

```
void PV::Facades::FFoliageFacade::SetFoliageNameIDsFromIndex(const TArray<int32> & InputArray,const int32 StartIndex)
```

[Разбор связанной реализации](symbols-0311.md#sym-310500)

<a id="sym-312846"></a>

## PV::Facades::FFoliageFacade::GetFoliageBranchIDs

Plugins/Experimental/ProceduralVegetationEditor/Source/ProceduralVegetation/Public/Facades/PVFoliageFacade.h, строка 135 · prototype

```
const TManagedArray<int32> & PV::Facades::FFoliageFacade::GetFoliageBranchIDs() const
```

[Разбор связанной реализации](symbols-0311.md#sym-310501)

<a id="sym-312847"></a>

## PV::Facades::FFoliageFacade::SetFoliageBranchIDsFromIndex

Plugins/Experimental/ProceduralVegetationEditor/Source/ProceduralVegetation/Public/Facades/PVFoliageFacade.h, строка 137 · prototype

```
void PV::Facades::FFoliageFacade::SetFoliageBranchIDsFromIndex(const TArray<int32> & InputArray,const int32 StartIndex)
```

[Разбор связанной реализации](symbols-0311.md#sym-310502)

<a id="sym-312848"></a>

## PV::Facades::FFoliageFacade::GetUpVectors

Plugins/Experimental/ProceduralVegetationEditor/Source/ProceduralVegetation/Public/Facades/PVFoliageFacade.h, строка 139 · prototype

```
const TManagedArray<FVector3f> & PV::Facades::FFoliageFacade::GetUpVectors() const
```

[Разбор связанной реализации](symbols-0311.md#sym-310503)

<a id="sym-312849"></a>

## PV::Facades::FFoliageFacade::SetUpVectorsFromIndex

Plugins/Experimental/ProceduralVegetationEditor/Source/ProceduralVegetation/Public/Facades/PVFoliageFacade.h, строка 141 · prototype

```
void PV::Facades::FFoliageFacade::SetUpVectorsFromIndex(const TArray<FVector3f> & InputArray,const int32 StartIndex)
```

[Разбор связанной реализации](symbols-0311.md#sym-310504)

<a id="sym-312850"></a>

## PV::Facades::FFoliageFacade::GetNormalVectors

Plugins/Experimental/ProceduralVegetationEditor/Source/ProceduralVegetation/Public/Facades/PVFoliageFacade.h, строка 143 · prototype

```
const TManagedArray<FVector3f> & PV::Facades::FFoliageFacade::GetNormalVectors() const
```

[Разбор связанной реализации](symbols-0311.md#sym-310505)

<a id="sym-312851"></a>

## PV::Facades::FFoliageFacade::SetNormalVectorsFromIndex

Plugins/Experimental/ProceduralVegetationEditor/Source/ProceduralVegetation/Public/Facades/PVFoliageFacade.h, строка 145 · prototype

```
void PV::Facades::FFoliageFacade::SetNormalVectorsFromIndex(const TArray<FVector3f> & InputArray,const int32 StartIndex)
```

[Разбор связанной реализации](symbols-0311.md#sym-310506)

<a id="sym-312852"></a>

## PV::Facades::FFoliageFacade::GetScales

Plugins/Experimental/ProceduralVegetationEditor/Source/ProceduralVegetation/Public/Facades/PVFoliageFacade.h, строка 147 · prototype

```
const TManagedArray<float> & PV::Facades::FFoliageFacade::GetScales() const
```

[Разбор связанной реализации](symbols-0311.md#sym-310507)

<a id="sym-312853"></a>

## PV::Facades::FFoliageFacade::SetScalesFromIndex

Plugins/Experimental/ProceduralVegetationEditor/Source/ProceduralVegetation/Public/Facades/PVFoliageFacade.h, строка 149 · prototype

```
void PV::Facades::FFoliageFacade::SetScalesFromIndex(const TArray<float> & InputArray,const int32 StartIndex)
```

[Разбор связанной реализации](symbols-0311.md#sym-310508)

<a id="sym-312854"></a>

## PV::Facades::FFoliageFacade::GetLFRs

Plugins/Experimental/ProceduralVegetationEditor/Source/ProceduralVegetation/Public/Facades/PVFoliageFacade.h, строка 151 · prototype

```
const TManagedArray<float> & PV::Facades::FFoliageFacade::GetLFRs() const
```

[Разбор связанной реализации](symbols-0311.md#sym-310509)

<a id="sym-312855"></a>

## PV::Facades::FFoliageFacade::SetLFRsFromIndex

Plugins/Experimental/ProceduralVegetationEditor/Source/ProceduralVegetation/Public/Facades/PVFoliageFacade.h, строка 153 · prototype

```
void PV::Facades::FFoliageFacade::SetLFRsFromIndex(const TArray<float> & InputArray,const int32 StartIndex)
```

[Разбор связанной реализации](symbols-0311.md#sym-310510)

<a id="sym-312856"></a>

## PV::Facades::FFoliageFacade::DefineSchema

Plugins/Experimental/ProceduralVegetationEditor/Source/ProceduralVegetation/Public/Facades/PVFoliageFacade.h, строка 156 · prototype

```
void PV::Facades::FFoliageFacade::DefineSchema(int32 InitialSize=0)
```

[Разбор связанной реализации](symbols-0311.md#sym-310458)

<a id="sym-312857"></a>

## PV::Facades::FMetaInfoFacade::FMetaInfoFacade

Plugins/Experimental/ProceduralVegetationEditor/Source/ProceduralVegetation/Public/Facades/PVMetaInfoFacade.h, строка 15 · prototype

```
PV::Facades::FMetaInfoFacade::FMetaInfoFacade(FManagedArrayCollection & InCollection,const int32 InitialSize=0)
```

[Разбор связанной реализации](symbols-0311.md#sym-310511)

<a id="sym-312858"></a>

## PV::Facades::FMetaInfoFacade::FMetaInfoFacade

Plugins/Experimental/ProceduralVegetationEditor/Source/ProceduralVegetation/Public/Facades/PVMetaInfoFacade.h, строка 16 · prototype

```
PV::Facades::FMetaInfoFacade::FMetaInfoFacade(const FManagedArrayCollection & InCollection)
```

[Разбор связанной реализации](symbols-0311.md#sym-310512)

<a id="sym-312859"></a>

## PV::Facades::FMetaInfoFacade::IsConst

Plugins/Experimental/ProceduralVegetationEditor/Source/ProceduralVegetation/Public/Facades/PVMetaInfoFacade.h, строка 18 · function

```
bool PV::Facades::FMetaInfoFacade::IsConst() const
```

Результат определяет оператор == для левого операнда Collection и правого операнда nullptr.

AST · строки 18–18

```
18 Возвращает Collection == nullptr
```

<a id="sym-312860"></a>

## PV::Facades::FMetaInfoFacade::IsValid

Plugins/Experimental/ProceduralVegetationEditor/Source/ProceduralVegetation/Public/Facades/PVMetaInfoFacade.h, строка 19 · prototype

```
bool PV::Facades::FMetaInfoFacade::IsValid() const
```

[Разбор связанной реализации](symbols-0311.md#sym-310514)

<a id="sym-312861"></a>

## PV::Facades::FMetaInfoFacade::CreateGuid

Plugins/Experimental/ProceduralVegetationEditor/Source/ProceduralVegetation/Public/Facades/PVMetaInfoFacade.h, строка 21 · prototype

```
void PV::Facades::FMetaInfoFacade::CreateGuid(const FString & InPath)
```

[Разбор связанной реализации](symbols-0311.md#sym-310515)

<a id="sym-312862"></a>

## PV::Facades::FMetaInfoFacade::GetGuid

Plugins/Experimental/ProceduralVegetationEditor/Source/ProceduralVegetation/Public/Facades/PVMetaInfoFacade.h, строка 22 · prototype

```
FGuid PV::Facades::FMetaInfoFacade::GetGuid() const
```

[Разбор связанной реализации](symbols-0311.md#sym-310516)

<a id="sym-312863"></a>

## PV::Facades::FMetaInfoFacade::SetGraftAttributes

Plugins/Experimental/ProceduralVegetationEditor/Source/ProceduralVegetation/Public/Facades/PVMetaInfoFacade.h, строка 24 · prototype

```
void PV::Facades::FMetaInfoFacade::SetGraftAttributes(const FPVGraftInfo & InGraftData)
```

[Разбор связанной реализации](symbols-0311.md#sym-310517)

<a id="sym-312864"></a>

## PV::Facades::FMetaInfoFacade::GetGraftAttributes

Plugins/Experimental/ProceduralVegetationEditor/Source/ProceduralVegetation/Public/Facades/PVMetaInfoFacade.h, строка 25 · prototype

```
FPVGraftInfo PV::Facades::FMetaInfoFacade::GetGraftAttributes() const
```

[Разбор связанной реализации](symbols-0311.md#sym-310518)

<a id="sym-312865"></a>

## PV::Facades::FMetaInfoFacade::GraftEntryUseAsMask

Plugins/Experimental/ProceduralVegetationEditor/Source/ProceduralVegetation/Public/Facades/PVMetaInfoFacade.h, строка 27 · prototype

```
bool PV::Facades::FMetaInfoFacade::GraftEntryUseAsMask() const
```

[Разбор связанной реализации](symbols-0311.md#sym-310519)

<a id="sym-312866"></a>

## PV::Facades::FMetaInfoFacade::SetGraftUseAsMask

Plugins/Experimental/ProceduralVegetationEditor/Source/ProceduralVegetation/Public/Facades/PVMetaInfoFacade.h, строка 28 · prototype

```
void PV::Facades::FMetaInfoFacade::SetGraftUseAsMask(const bool InUseAsMask)
```

[Разбор связанной реализации](symbols-0311.md#sym-310520)

<a id="sym-312867"></a>

## PV::Facades::FMetaInfoFacade::SetLeafGrowth

Plugins/Experimental/ProceduralVegetationEditor/Source/ProceduralVegetation/Public/Facades/PVMetaInfoFacade.h, строка 30 · prototype

```
void PV::Facades::FMetaInfoFacade::SetLeafGrowth(const TArray<float> & InLeafGrowth)
```

[Разбор связанной реализации](symbols-0311.md#sym-310521)

<a id="sym-312868"></a>

## PV::Facades::FMetaInfoFacade::SetAbscissionSenescense

Plugins/Experimental/ProceduralVegetationEditor/Source/ProceduralVegetation/Public/Facades/PVMetaInfoFacade.h, строка 31 · prototype

```
void PV::Facades::FMetaInfoFacade::SetAbscissionSenescense(const TArray<float> & InAbscissionSenescense)
```

[Разбор связанной реализации](symbols-0311.md#sym-310522)

<a id="sym-312869"></a>

## PV::Facades::FMetaInfoFacade::SetLateralElongation

Plugins/Experimental/ProceduralVegetationEditor/Source/ProceduralVegetation/Public/Facades/PVMetaInfoFacade.h, строка 32 · prototype

```
void PV::Facades::FMetaInfoFacade::SetLateralElongation(const TArray<float> & InLateralElongation)
```

[Разбор связанной реализации](symbols-0311.md#sym-310523)

<a id="sym-312870"></a>

## PV::Facades::FMetaInfoFacade::GetLeafGrowth

Plugins/Experimental/ProceduralVegetationEditor/Source/ProceduralVegetation/Public/Facades/PVMetaInfoFacade.h, строка 34 · prototype

```
const TArray<float> & PV::Facades::FMetaInfoFacade::GetLeafGrowth() const
```

[Разбор связанной реализации](symbols-0311.md#sym-310524)

<a id="sym-312871"></a>

## PV::Facades::FMetaInfoFacade::GetAbscissionSenescense

Plugins/Experimental/ProceduralVegetationEditor/Source/ProceduralVegetation/Public/Facades/PVMetaInfoFacade.h, строка 35 · prototype

```
const TArray<float> & PV::Facades::FMetaInfoFacade::GetAbscissionSenescense() const
```

[Разбор связанной реализации](symbols-0311.md#sym-310525)

<a id="sym-312872"></a>

## PV::Facades::FMetaInfoFacade::GetLateralElongation

Plugins/Experimental/ProceduralVegetationEditor/Source/ProceduralVegetation/Public/Facades/PVMetaInfoFacade.h, строка 36 · prototype

```
const TArray<float> & PV::Facades::FMetaInfoFacade::GetLateralElongation() const
```

[Разбор связанной реализации](symbols-0311.md#sym-310526)

<a id="sym-312873"></a>

## PV::Facades::FMetaInfoFacade::DefineSchema

Plugins/Experimental/ProceduralVegetationEditor/Source/ProceduralVegetation/Public/Facades/PVMetaInfoFacade.h, строка 39 · prototype

```
void PV::Facades::FMetaInfoFacade::DefineSchema(const int32 InitialSize=0)
```

[Разбор связанной реализации](symbols-0311.md#sym-310513)

<a id="sym-312874"></a>

## PV::Facades::FPlantFacade::FPlantFacade

Plugins/Experimental/ProceduralVegetationEditor/Source/ProceduralVegetation/Public/Facades/PVPlantFacade.h, строка 19 · prototype

```
PV::Facades::FPlantFacade::FPlantFacade(FManagedArrayCollection & InCollection)
```

[Разбор связанной реализации](symbols-0311.md#sym-310527)

<a id="sym-312875"></a>

## PV::Facades::FPlantFacade::FPlantFacade

Plugins/Experimental/ProceduralVegetationEditor/Source/ProceduralVegetation/Public/Facades/PVPlantFacade.h, строка 20 · prototype

```
PV::Facades::FPlantFacade::FPlantFacade(const FManagedArrayCollection & InCollection)
```

[Разбор связанной реализации](symbols-0311.md#sym-310528)

<a id="sym-312876"></a>

## PV::Facades::FPlantFacade::IsConst

Plugins/Experimental/ProceduralVegetationEditor/Source/ProceduralVegetation/Public/Facades/PVPlantFacade.h, строка 22 · function

```
bool PV::Facades::FPlantFacade::IsConst() const
```

Результат определяет оператор == для левого операнда Collection и правого операнда nullptr.

AST · строки 22–22

```
22 Возвращает Collection == nullptr
```

<a id="sym-312877"></a>

## PV::Facades::FPlantFacade::IsValid

Plugins/Experimental/ProceduralVegetationEditor/Source/ProceduralVegetation/Public/Facades/PVPlantFacade.h, строка 24 · prototype

```
bool PV::Facades::FPlantFacade::IsValid() const
```

[Разбор связанной реализации](symbols-0311.md#sym-310529)

<a id="sym-312878"></a>

## PV::Facades::FPlantFacade::GetElementCount

Plugins/Experimental/ProceduralVegetationEditor/Source/ProceduralVegetation/Public/Facades/PVPlantFacade.h, строка 26 · prototype

```
int32 PV::Facades::FPlantFacade::GetElementCount() const
```

[Разбор связанной реализации](symbols-0311.md#sym-310530)

<a id="sym-312879"></a>

## PV::Facades::FPlantFacade::GetBranchNumbers

Plugins/Experimental/ProceduralVegetationEditor/Source/ProceduralVegetation/Public/Facades/PVPlantFacade.h, строка 28 · prototype

```
TArray<int32> PV::Facades::FPlantFacade::GetBranchNumbers(const int32 PlantNumber) const
```

[Разбор связанной реализации](symbols-0311.md#sym-310531)

<a id="sym-312880"></a>

## PV::Facades::FPlantFacade::GetBranchIndices

Plugins/Experimental/ProceduralVegetationEditor/Source/ProceduralVegetation/Public/Facades/PVPlantFacade.h, строка 30 · prototype

```
TArray<int32> PV::Facades::FPlantFacade::GetBranchIndices(const int32 PlantNumber) const
```

[Разбор связанной реализации](symbols-0311.md#sym-310532)

<a id="sym-312881"></a>

## PV::Facades::FPlantFacade::GetBranchIndicesSortedByHierarchyNumber

Plugins/Experimental/ProceduralVegetationEditor/Source/ProceduralVegetation/Public/Facades/PVPlantFacade.h, строка 32 · prototype

```
TArray<int32> PV::Facades::FPlantFacade::GetBranchIndicesSortedByHierarchyNumber(const int32 PlantNumber) const
```

[Разбор связанной реализации](symbols-0311.md#sym-310533)

<a id="sym-312882"></a>

## PV::Facades::FPlantFacade::GetPlantNumbers

Plugins/Experimental/ProceduralVegetationEditor/Source/ProceduralVegetation/Public/Facades/PVPlantFacade.h, строка 34 · prototype

```
TArray<int32> PV::Facades::FPlantFacade::GetPlantNumbers() const
```

[Разбор связанной реализации](symbols-0311.md#sym-310535)

<a id="sym-312883"></a>

## PV::Facades::FPlantFacade::GetTrunkIndices

Plugins/Experimental/ProceduralVegetationEditor/Source/ProceduralVegetation/Public/Facades/PVPlantFacade.h, строка 36 · prototype

```
TArray<int32> PV::Facades::FPlantFacade::GetTrunkIndices() const
```

[Разбор связанной реализации](symbols-0311.md#sym-310536)

<a id="sym-312884"></a>

## PV::Facades::FPlantFacade::GetPlantNumbersToTrunkIndicesMap

Plugins/Experimental/ProceduralVegetationEditor/Source/ProceduralVegetation/Public/Facades/PVPlantFacade.h, строка 38 · prototype

```
TMap<int32,int32> PV::Facades::FPlantFacade::GetPlantNumbersToTrunkIndicesMap() const
```

[Разбор связанной реализации](symbols-0311.md#sym-310537)

<a id="sym-312885"></a>

## PV::Facades::FPlantFacade::GetTrunkIndex

Plugins/Experimental/ProceduralVegetationEditor/Source/ProceduralVegetation/Public/Facades/PVPlantFacade.h, строка 40 · prototype

```
int32 PV::Facades::FPlantFacade::GetTrunkIndex(const int32 PlantNumber) const
```

[Разбор связанной реализации](symbols-0311.md#sym-310538)

<a id="sym-312886"></a>

## PV::Facades::FPlantFacade::IsTrunkIndex

Plugins/Experimental/ProceduralVegetationEditor/Source/ProceduralVegetation/Public/Facades/PVPlantFacade.h, строка 42 · prototype

```
bool PV::Facades::FPlantFacade::IsTrunkIndex(const int32 BranchIndex) const
```

[Разбор связанной реализации](symbols-0311.md#sym-310539)

<a id="sym-312887"></a>

## PV::Facades::FPointFacade::FPointFacade

Plugins/Experimental/ProceduralVegetationEditor/Source/ProceduralVegetation/Public/Facades/PVPointFacade.h, строка 33 · prototype

```
PV::Facades::FPointFacade::FPointFacade(FManagedArrayCollection & InCollection)
```

[Разбор связанной реализации](symbols-0311.md#sym-310540)

<a id="sym-312888"></a>

## PV::Facades::FPointFacade::FPointFacade

Plugins/Experimental/ProceduralVegetationEditor/Source/ProceduralVegetation/Public/Facades/PVPointFacade.h, строка 34 · prototype

```
PV::Facades::FPointFacade::FPointFacade(const FManagedArrayCollection & InCollection)
```

[Разбор связанной реализации](symbols-0311.md#sym-310541)

<a id="sym-312889"></a>

## PV::Facades::FPointFacade::IsConst

Plugins/Experimental/ProceduralVegetationEditor/Source/ProceduralVegetation/Public/Facades/PVPointFacade.h, строка 36 · function

```
bool PV::Facades::FPointFacade::IsConst() const
```

Результат определяет оператор == для левого операнда Collection и правого операнда nullptr.

AST · строки 36–36

```
36 Возвращает Collection == nullptr
```

<a id="sym-312890"></a>

## PV::Facades::FPointFacade::IsValid

Plugins/Experimental/ProceduralVegetationEditor/Source/ProceduralVegetation/Public/Facades/PVPointFacade.h, строка 38 · prototype

```
bool PV::Facades::FPointFacade::IsValid() const
```

[Разбор связанной реализации](symbols-0311.md#sym-310542)

<a id="sym-312891"></a>

## PV::Facades::FPointFacade::GetElementCount

Plugins/Experimental/ProceduralVegetationEditor/Source/ProceduralVegetation/Public/Facades/PVPointFacade.h, строка 40 · prototype

```
int32 PV::Facades::FPointFacade::GetElementCount() const
```

[Разбор связанной реализации](symbols-0311.md#sym-310543)

<a id="sym-312892"></a>

## PV::Facades::FPointFacade::GetPosition

Plugins/Experimental/ProceduralVegetationEditor/Source/ProceduralVegetation/Public/Facades/PVPointFacade.h, строка 42 · prototype

```
const FVector3f & PV::Facades::FPointFacade::GetPosition(int32 Index) const
```

[Разбор связанной реализации](symbols-0311.md#sym-310544)

<a id="sym-312893"></a>

## PV::Facades::FPointFacade::SetPosition

Plugins/Experimental/ProceduralVegetationEditor/Source/ProceduralVegetation/Public/Facades/PVPointFacade.h, строка 44 · prototype

```
void PV::Facades::FPointFacade::SetPosition(int32 Index,const FVector3f & InPosition)
```

[Разбор связанной реализации](symbols-0311.md#sym-310545)

<a id="sym-312894"></a>

## PV::Facades::FPointFacade::GetLengthFromRoot

Plugins/Experimental/ProceduralVegetationEditor/Source/ProceduralVegetation/Public/Facades/PVPointFacade.h, строка 46 · prototype

```
float PV::Facades::FPointFacade::GetLengthFromRoot(int32 Index) const
```

[Разбор связанной реализации](symbols-0311.md#sym-310546)

<a id="sym-312895"></a>

## PV::Facades::FPointFacade::SetLengthFromRoot

Plugins/Experimental/ProceduralVegetationEditor/Source/ProceduralVegetation/Public/Facades/PVPointFacade.h, строка 48 · prototype

```
void PV::Facades::FPointFacade::SetLengthFromRoot(int32 Index,float InLength)
```

[Разбор связанной реализации](symbols-0311.md#sym-310547)

<a id="sym-312896"></a>

## PV::Facades::FPointFacade::GetLengthFromSeed

Plugins/Experimental/ProceduralVegetationEditor/Source/ProceduralVegetation/Public/Facades/PVPointFacade.h, строка 50 · prototype

```
float PV::Facades::FPointFacade::GetLengthFromSeed(int32 Index) const
```

[Разбор связанной реализации](symbols-0311.md#sym-310548)

<a id="sym-312897"></a>

## PV::Facades::FPointFacade::SetLengthFromSeed

Plugins/Experimental/ProceduralVegetationEditor/Source/ProceduralVegetation/Public/Facades/PVPointFacade.h, строка 52 · prototype

```
void PV::Facades::FPointFacade::SetLengthFromSeed(int32 Index,float InLength)
```

[Разбор связанной реализации](symbols-0311.md#sym-310549)

<a id="sym-312898"></a>

## PV::Facades::FPointFacade::GetPointScale

Plugins/Experimental/ProceduralVegetationEditor/Source/ProceduralVegetation/Public/Facades/PVPointFacade.h, строка 54 · prototype

```
float PV::Facades::FPointFacade::GetPointScale(int32 Index) const
```

[Разбор связанной реализации](symbols-0311.md#sym-310550)

<a id="sym-312899"></a>

## PV::Facades::FPointFacade::SetPointScale

Plugins/Experimental/ProceduralVegetationEditor/Source/ProceduralVegetation/Public/Facades/PVPointFacade.h, строка 56 · prototype

```
void PV::Facades::FPointFacade::SetPointScale(int32 Index,float InPointScale)
```

[Разбор связанной реализации](symbols-0311.md#sym-310551)

<a id="sym-312900"></a>

## PV::Facades::FPointFacade::SetSeedPScale

Plugins/Experimental/ProceduralVegetationEditor/Source/ProceduralVegetation/Public/Facades/PVPointFacade.h, строка 58 · prototype

```
void PV::Facades::FPointFacade::SetSeedPScale(int32 Index,float InSeedPScale)
```

[Разбор связанной реализации](symbols-0311.md#sym-310552)

<a id="sym-312901"></a>

## PV::Facades::FPointFacade::SetSeedPScaleRatio

Plugins/Experimental/ProceduralVegetationEditor/Source/ProceduralVegetation/Public/Facades/PVPointFacade.h, строка 60 · prototype

```
void PV::Facades::FPointFacade::SetSeedPScaleRatio(int32 Index,float InSeedPScaleRatio)
```

[Разбор связанной реализации](symbols-0311.md#sym-310553)

<a id="sym-312902"></a>

## PV::Facades::FPointFacade::GetBudNumber

Plugins/Experimental/ProceduralVegetationEditor/Source/ProceduralVegetation/Public/Facades/PVPointFacade.h, строка 62 · prototype

```
int32 PV::Facades::FPointFacade::GetBudNumber(int32 Index) const
```

[Разбор связанной реализации](symbols-0311.md#sym-310554)

<a id="sym-312903"></a>

## PV::Facades::FPointFacade::SetBudNumber

Plugins/Experimental/ProceduralVegetationEditor/Source/ProceduralVegetation/Public/Facades/PVPointFacade.h, строка 64 · prototype

```
void PV::Facades::FPointFacade::SetBudNumber(int32 Index,int32 InBudNumber)
```

[Разбор связанной реализации](symbols-0311.md#sym-310555)

<a id="sym-312904"></a>

## PV::Facades::FPointFacade::GetBudLightDetected

Plugins/Experimental/ProceduralVegetationEditor/Source/ProceduralVegetation/Public/Facades/PVPointFacade.h, строка 66 · prototype

```
const TArray<float> & PV::Facades::FPointFacade::GetBudLightDetected(int32 Index) const
```

[Разбор связанной реализации](symbols-0311.md#sym-310556)

<a id="sym-312905"></a>

## PV::Facades::FPointFacade::SetBudLightDetected

Plugins/Experimental/ProceduralVegetationEditor/Source/ProceduralVegetation/Public/Facades/PVPointFacade.h, строка 68 · prototype

```
void PV::Facades::FPointFacade::SetBudLightDetected(int32 Index,const TArray<float> & InBudLightDetected)
```

[Разбор связанной реализации](symbols-0311.md#sym-310557)

<a id="sym-312906"></a>

## PV::Facades::FPointFacade::GetBudDevelopment

Plugins/Experimental/ProceduralVegetationEditor/Source/ProceduralVegetation/Public/Facades/PVPointFacade.h, строка 70 · prototype

```
const TArray<int> & PV::Facades::FPointFacade::GetBudDevelopment(int32 Index) const
```

[Разбор связанной реализации](symbols-0311.md#sym-310558)

<a id="sym-312907"></a>

## PV::Facades::FPointFacade::SetBudDevelopment

Plugins/Experimental/ProceduralVegetationEditor/Source/ProceduralVegetation/Public/Facades/PVPointFacade.h, строка 72 · prototype

```
void PV::Facades::FPointFacade::SetBudDevelopment(int32 Index,const TArray<int> & InBudDevelopment)
```

[Разбор связанной реализации](symbols-0311.md#sym-310559)

<a id="sym-312908"></a>

## PV::Facades::FPointFacade::GetBudGeneratation

Plugins/Experimental/ProceduralVegetationEditor/Source/ProceduralVegetation/Public/Facades/PVPointFacade.h, строка 74 · prototype

```
int32 PV::Facades::FPointFacade::GetBudGeneratation(int32 Index) const
```

[Разбор связанной реализации](symbols-0311.md#sym-310560)

<a id="sym-312909"></a>

## PV::Facades::FPointFacade::GetBudAge

Plugins/Experimental/ProceduralVegetationEditor/Source/ProceduralVegetation/Public/Facades/PVPointFacade.h, строка 76 · prototype

```
int32 PV::Facades::FPointFacade::GetBudAge(int32 Index) const
```

[Разбор связанной реализации](symbols-0311.md#sym-310561)

<a id="sym-312910"></a>

## PV::Facades::FPointFacade::GetMaxBudAge

Plugins/Experimental/ProceduralVegetationEditor/Source/ProceduralVegetation/Public/Facades/PVPointFacade.h, строка 78 · prototype

```
int32 PV::Facades::FPointFacade::GetMaxBudAge() const
```

[Разбор связанной реализации](symbols-0311.md#sym-310562)

<a id="sym-312911"></a>

## PV::Facades::FPointFacade::AddToBudAgeForAllPoints

Plugins/Experimental/ProceduralVegetationEditor/Source/ProceduralVegetation/Public/Facades/PVPointFacade.h, строка 80 · prototype

```
void PV::Facades::FPointFacade::AddToBudAgeForAllPoints(const int32 Age)
```

[Разбор связанной реализации](symbols-0311.md#sym-310563)

<a id="sym-312912"></a>

## PV::Facades::FPointFacade::GetBudBranchAge

Plugins/Experimental/ProceduralVegetationEditor/Source/ProceduralVegetation/Public/Facades/PVPointFacade.h, строка 82 · prototype

```
int32 PV::Facades::FPointFacade::GetBudBranchAge(int32 Index) const
```

[Разбор связанной реализации](symbols-0311.md#sym-310564)

<a id="sym-312913"></a>

## PV::Facades::FPointFacade::GetBudDirection

Plugins/Experimental/ProceduralVegetationEditor/Source/ProceduralVegetation/Public/Facades/PVPointFacade.h, строка 84 · prototype

```
const TArray<FVector3f> & PV::Facades::FPointFacade::GetBudDirection(int32 Index) const
```

[Разбор связанной реализации](symbols-0311.md#sym-310565)

<a id="sym-312914"></a>

## PV::Facades::FPointFacade::SetBudDirections

Plugins/Experimental/ProceduralVegetationEditor/Source/ProceduralVegetation/Public/Facades/PVPointFacade.h, строка 86 · prototype

```
void PV::Facades::FPointFacade::SetBudDirections(int32 Index,const TArray<FVector3f> & InBudDirections)
```

[Разбор связанной реализации](symbols-0311.md#sym-310566)

<a id="sym-312915"></a>

## PV::Facades::FPointFacade::GetBudHormoneLevels

Plugins/Experimental/ProceduralVegetationEditor/Source/ProceduralVegetation/Public/Facades/PVPointFacade.h, строка 88 · prototype

```
const TArray<float> & PV::Facades::FPointFacade::GetBudHormoneLevels(int32 Index) const
```

[Разбор связанной реализации](symbols-0311.md#sym-310567)

<a id="sym-312916"></a>

## PV::Facades::FPointFacade::SetBudHormoneLevels

Plugins/Experimental/ProceduralVegetationEditor/Source/ProceduralVegetation/Public/Facades/PVPointFacade.h, строка 90 · prototype

```
void PV::Facades::FPointFacade::SetBudHormoneLevels(int32 Index,const TArray<float> & InBudHormoneLevels)
```

[Разбор связанной реализации](symbols-0311.md#sym-310568)

<a id="sym-312917"></a>

## PV::Facades::FPointFacade::GetBudLateralMeristem

Plugins/Experimental/ProceduralVegetationEditor/Source/ProceduralVegetation/Public/Facades/PVPointFacade.h, строка 92 · prototype

```
const TArray<float> & PV::Facades::FPointFacade::GetBudLateralMeristem(int32 Index) const
```

[Разбор связанной реализации](symbols-0311.md#sym-310569)

<a id="sym-312918"></a>

## PV::Facades::FPointFacade::SetBudLateralMeristem

Plugins/Experimental/ProceduralVegetationEditor/Source/ProceduralVegetation/Public/Facades/PVPointFacade.h, строка 94 · prototype

```
void PV::Facades::FPointFacade::SetBudLateralMeristem(int32 Index,const TArray<float> & InBudLateralMeristem)
```

[Разбор связанной реализации](symbols-0311.md#sym-310570)

<a id="sym-312919"></a>

## PV::Facades::FPointFacade::GetTextureCoordV

Plugins/Experimental/ProceduralVegetationEditor/Source/ProceduralVegetation/Public/Facades/PVPointFacade.h, строка 96 · prototype

```
float PV::Facades::FPointFacade::GetTextureCoordV(int32 Index) const
```

[Разбор связанной реализации](symbols-0311.md#sym-310571)

<a id="sym-312920"></a>

## PV::Facades::FPointFacade::SetTextureCoordV

Plugins/Experimental/ProceduralVegetationEditor/Source/ProceduralVegetation/Public/Facades/PVPointFacade.h, строка 98 · prototype

```
void PV::Facades::FPointFacade::SetTextureCoordV(int32 Index,float InTextureCoordV)
```

[Разбор связанной реализации](symbols-0311.md#sym-310572)

<a id="sym-312921"></a>

## PV::Facades::FPointFacade::GetTextureCoordUOffset

Plugins/Experimental/ProceduralVegetationEditor/Source/ProceduralVegetation/Public/Facades/PVPointFacade.h, строка 100 · prototype

```
float PV::Facades::FPointFacade::GetTextureCoordUOffset(int32 Index) const
```

[Разбор связанной реализации](symbols-0311.md#sym-310573)

<a id="sym-312922"></a>

## PV::Facades::FPointFacade::SetTextureCoordUOffset

Plugins/Experimental/ProceduralVegetationEditor/Source/ProceduralVegetation/Public/Facades/PVPointFacade.h, строка 102 · prototype

```
void PV::Facades::FPointFacade::SetTextureCoordUOffset(int32 Index,float InTextureCoordUOffset)
```

[Разбор связанной реализации](symbols-0311.md#sym-310574)

<a id="sym-312923"></a>

## PV::Facades::FPointFacade::GetURange

Plugins/Experimental/ProceduralVegetationEditor/Source/ProceduralVegetation/Public/Facades/PVPointFacade.h, строка 104 · prototype

```
const FVector2f & PV::Facades::FPointFacade::GetURange(int32 Index) const
```

[Разбор связанной реализации](symbols-0311.md#sym-310575)

<a id="sym-312924"></a>

## PV::Facades::FPointFacade::SetURange

Plugins/Experimental/ProceduralVegetationEditor/Source/ProceduralVegetation/Public/Facades/PVPointFacade.h, строка 106 · prototype

```
void PV::Facades::FPointFacade::SetURange(int32 Index,FVector2f InURange)
```

[Разбор связанной реализации](symbols-0311.md#sym-310576)

<a id="sym-312925"></a>

## PV::Facades::FPointFacade::IsFusedPoint

Plugins/Experimental/ProceduralVegetationEditor/Source/ProceduralVegetation/Public/Facades/PVPointFacade.h, строка 108 · prototype

```
bool PV::Facades::FPointFacade::IsFusedPoint(const int Generation,const int SourceBudNumber,const int PointIndex) const
```

[Разбор связанной реализации](symbols-0311.md#sym-310577)

<a id="sym-312926"></a>

## PV::Facades::FPointFacade::ModifyPositions

Plugins/Experimental/ProceduralVegetationEditor/Source/ProceduralVegetation/Public/Facades/PVPointFacade.h, строка 110 · prototype

```
TManagedArray<FVector3f> & PV::Facades::FPointFacade::ModifyPositions()
```

[Разбор связанной реализации](symbols-0311.md#sym-310578)

<a id="sym-312927"></a>

## PV::Facades::FPointFacade::ModifyPointScales

Plugins/Experimental/ProceduralVegetationEditor/Source/ProceduralVegetation/Public/Facades/PVPointFacade.h, строка 112 · prototype

```
TManagedArray<float> & PV::Facades::FPointFacade::ModifyPointScales()
```

[Разбор связанной реализации](symbols-0311.md#sym-310579)

<a id="sym-312928"></a>

## PV::Facades::FPointFacade::ModifyLengthFromRoots

Plugins/Experimental/ProceduralVegetationEditor/Source/ProceduralVegetation/Public/Facades/PVPointFacade.h, строка 114 · prototype

```
TManagedArray<float> & PV::Facades::FPointFacade::ModifyLengthFromRoots()
```

[Разбор связанной реализации](symbols-0311.md#sym-310580)

<a id="sym-312929"></a>

## PV::Facades::FPointFacade::ModifyLengthFromSeeds

Plugins/Experimental/ProceduralVegetationEditor/Source/ProceduralVegetation/Public/Facades/PVPointFacade.h, строка 116 · prototype

```
TManagedArray<float> & PV::Facades::FPointFacade::ModifyLengthFromSeeds()
```

[Разбор связанной реализации](symbols-0311.md#sym-310581)

<a id="sym-312930"></a>

## PV::Facades::FPointFacade::GetPositions

Plugins/Experimental/ProceduralVegetationEditor/Source/ProceduralVegetation/Public/Facades/PVPointFacade.h, строка 118 · prototype

```
const TManagedArray<FVector3f> & PV::Facades::FPointFacade::GetPositions() const
```

[Разбор связанной реализации](symbols-0311.md#sym-310582)

<a id="sym-312931"></a>

## PV::Facades::FPointFacade::GetPointScales

Plugins/Experimental/ProceduralVegetationEditor/Source/ProceduralVegetation/Public/Facades/PVPointFacade.h, строка 120 · prototype

```
const TManagedArray<float> & PV::Facades::FPointFacade::GetPointScales() const
```

[Разбор связанной реализации](symbols-0311.md#sym-310583)

<a id="sym-312932"></a>

## PV::Facades::FPointFacade::GetLengthFromRootsArray

Plugins/Experimental/ProceduralVegetationEditor/Source/ProceduralVegetation/Public/Facades/PVPointFacade.h, строка 122 · prototype

```
const TManagedArray<float> & PV::Facades::FPointFacade::GetLengthFromRootsArray() const
```

[Разбор связанной реализации](symbols-0311.md#sym-310584)

<a id="sym-312933"></a>

## PV::Facades::FPointFacade::CopyEntry

Plugins/Experimental/ProceduralVegetationEditor/Source/ProceduralVegetation/Public/Facades/PVPointFacade.h, строка 124 · prototype

```
void PV::Facades::FPointFacade::CopyEntry(int32 FromIndex,int32 ToIndex)
```

[Разбор связанной реализации](symbols-0311.md#sym-310585)

<a id="sym-312934"></a>

## PV::Facades::FPointFacade::RemoveEntries

Plugins/Experimental/ProceduralVegetationEditor/Source/ProceduralVegetation/Public/Facades/PVPointFacade.h, строка 126 · prototype

```
void PV::Facades::FPointFacade::RemoveEntries(int32 NumEntries,int32 StartIndex)
```

[Разбор связанной реализации](symbols-0311.md#sym-310586)

<a id="sym-312935"></a>

## PV::Facades::FPointFacade::AddElements

Plugins/Experimental/ProceduralVegetationEditor/Source/ProceduralVegetation/Public/Facades/PVPointFacade.h, строка 128 · prototype

```
int32 PV::Facades::FPointFacade::AddElements(int NumElements)
```

[Разбор связанной реализации](symbols-0311.md#sym-310587)

<a id="sym-312936"></a>

## PV::Facades::FPointFacade::FillPositions

Plugins/Experimental/ProceduralVegetationEditor/Source/ProceduralVegetation/Public/Facades/PVPointFacade.h, строка 130 · prototype

```
void PV::Facades::FPointFacade::FillPositions(const TArray<FVector3f> & InputArray)
```

[Разбор связанной реализации](symbols-0311.md#sym-310588)

<a id="sym-312937"></a>

## PV::Facades::FPointFacade::FillLFR

Plugins/Experimental/ProceduralVegetationEditor/Source/ProceduralVegetation/Public/Facades/PVPointFacade.h, строка 132 · prototype

```
void PV::Facades::FPointFacade::FillLFR(const TArray<float> & InputArray)
```

[Разбор связанной реализации](symbols-0311.md#sym-310589)

<a id="sym-312938"></a>

## PV::Facades::FPointFacade::FillPointScales

Plugins/Experimental/ProceduralVegetationEditor/Source/ProceduralVegetation/Public/Facades/PVPointFacade.h, строка 134 · prototype

```
void PV::Facades::FPointFacade::FillPointScales(const TArray<float> & InputArray)
```

[Разбор связанной реализации](symbols-0311.md#sym-310590)

<a id="sym-312939"></a>

## PV::Facades::FPointFacade::FillBudDirections

Plugins/Experimental/ProceduralVegetationEditor/Source/ProceduralVegetation/Public/Facades/PVPointFacade.h, строка 136 · prototype

```
void PV::Facades::FPointFacade::FillBudDirections(const TArray<TArray<FVector3f>> & InputArray)
```

[Разбор связанной реализации](symbols-0311.md#sym-310591)

<a id="sym-312940"></a>

## PV::Facades::FPointFacade::FillBudHormoneLevels

Plugins/Experimental/ProceduralVegetationEditor/Source/ProceduralVegetation/Public/Facades/PVPointFacade.h, строка 138 · prototype

```
void PV::Facades::FPointFacade::FillBudHormoneLevels(const TArray<TArray<float>> & InputArray)
```

[Разбор связанной реализации](symbols-0311.md#sym-310592)

<a id="sym-312941"></a>

## PV::Facades::FPointFacade::FillLengthFromSeeds

Plugins/Experimental/ProceduralVegetationEditor/Source/ProceduralVegetation/Public/Facades/PVPointFacade.h, строка 140 · prototype

```
void PV::Facades::FPointFacade::FillLengthFromSeeds(const TArray<float> & InputArray)
```

[Разбор связанной реализации](symbols-0311.md#sym-310593)

<a id="sym-312942"></a>

## PV::Facades::FPointFacade::FillBudNumbers

Plugins/Experimental/ProceduralVegetationEditor/Source/ProceduralVegetation/Public/Facades/PVPointFacade.h, строка 142 · prototype

```
void PV::Facades::FPointFacade::FillBudNumbers(const TArray<int32> & InputArray)
```

[Разбор связанной реализации](symbols-0311.md#sym-310594)

<a id="sym-312943"></a>

## PV::Facades::FPointFacade::FillBudLightDetected

Plugins/Experimental/ProceduralVegetationEditor/Source/ProceduralVegetation/Public/Facades/PVPointFacade.h, строка 144 · prototype

```
void PV::Facades::FPointFacade::FillBudLightDetected(const TArray<TArray<float>> & InputArray)
```

[Разбор связанной реализации](symbols-0311.md#sym-310595)

<a id="sym-312944"></a>

## PV::Facades::FPointFacade::FillBudDevelopment

Plugins/Experimental/ProceduralVegetationEditor/Source/ProceduralVegetation/Public/Facades/PVPointFacade.h, строка 146 · prototype

```
void PV::Facades::FPointFacade::FillBudDevelopment(const TArray<TArray<int>> & InputArray)
```

[Разбор связанной реализации](symbols-0311.md#sym-310596)

<a id="sym-312945"></a>

## PV::Facades::FPointFacade::SetPositionsFromIndex

Plugins/Experimental/ProceduralVegetationEditor/Source/ProceduralVegetation/Public/Facades/PVPointFacade.h, строка 148 · prototype

```
void PV::Facades::FPointFacade::SetPositionsFromIndex(const TArray<FVector3f> & InputArray,const int32 StartIndex)
```

[Разбор связанной реализации](symbols-0311.md#sym-310618)

<a id="sym-312946"></a>

## PV::Facades::FPointFacade::SetPointScalesFromIndex

Plugins/Experimental/ProceduralVegetationEditor/Source/ProceduralVegetation/Public/Facades/PVPointFacade.h, строка 150 · prototype

```
void PV::Facades::FPointFacade::SetPointScalesFromIndex(const TArray<float> & InputArray,const int32 StartIndex)
```

[Разбор связанной реализации](symbols-0311.md#sym-310619)

<a id="sym-312947"></a>

## PV::Facades::FPointFacade::SetSeedPScalesFromIndex

Plugins/Experimental/ProceduralVegetationEditor/Source/ProceduralVegetation/Public/Facades/PVPointFacade.h, строка 152 · prototype

```
void PV::Facades::FPointFacade::SetSeedPScalesFromIndex(const TArray<float> & InputArray,const int32 StartIndex)
```

[Разбор связанной реализации](symbols-0311.md#sym-310620)

<a id="sym-312948"></a>

## PV::Facades::FPointFacade::SetSeedPScaleRatiosFromIndex

Plugins/Experimental/ProceduralVegetationEditor/Source/ProceduralVegetation/Public/Facades/PVPointFacade.h, строка 154 · prototype

```
void PV::Facades::FPointFacade::SetSeedPScaleRatiosFromIndex(const TArray<float> & InputArray,const int32 StartIndex)
```

[Разбор связанной реализации](symbols-0311.md#sym-310621)

<a id="sym-312949"></a>

## PV::Facades::FPointFacade::SetLFRsFromIndex

Plugins/Experimental/ProceduralVegetationEditor/Source/ProceduralVegetation/Public/Facades/PVPointFacade.h, строка 156 · prototype

```
void PV::Facades::FPointFacade::SetLFRsFromIndex(const TArray<float> & InputArray,const int32 StartIndex)
```

[Разбор связанной реализации](symbols-0311.md#sym-310622)

<a id="sym-312950"></a>

## PV::Facades::FPointFacade::GetLengthFromSeedsArray

Plugins/Experimental/ProceduralVegetationEditor/Source/ProceduralVegetation/Public/Facades/PVPointFacade.h, строка 158 · prototype

```
const TManagedArray<float> & PV::Facades::FPointFacade::GetLengthFromSeedsArray() const
```

[Разбор связанной реализации](symbols-0311.md#sym-310623)

<a id="sym-312951"></a>

## PV::Facades::FPointFacade::SetLengthFromSeedsArrayFromIndex

Plugins/Experimental/ProceduralVegetationEditor/Source/ProceduralVegetation/Public/Facades/PVPointFacade.h, строка 160 · prototype

```
void PV::Facades::FPointFacade::SetLengthFromSeedsArrayFromIndex(const TArray<float> & InputArray,const int32 StartIndex)
```

[Разбор связанной реализации](symbols-0311.md#sym-310624)

<a id="sym-312952"></a>

## PV::Facades::FPointFacade::FillBudStatus

Plugins/Experimental/ProceduralVegetationEditor/Source/ProceduralVegetation/Public/Facades/PVPointFacade.h, строка 162 · prototype

```
void PV::Facades::FPointFacade::FillBudStatus(const TArray<TArray<int>> & InputArray)
```

[Разбор связанной реализации](symbols-0311.md#sym-310597)

<a id="sym-312953"></a>

## PV::Facades::FPointFacade::FillBudLateralMeristem

Plugins/Experimental/ProceduralVegetationEditor/Source/ProceduralVegetation/Public/Facades/PVPointFacade.h, строка 164 · prototype

```
void PV::Facades::FPointFacade::FillBudLateralMeristem(const TArray<TArray<float>> & InputArray)
```

[Разбор связанной реализации](symbols-0311.md#sym-310598)

<a id="sym-312954"></a>

## PV::Facades::FPointFacade::FillSeedPScale

Plugins/Experimental/ProceduralVegetationEditor/Source/ProceduralVegetation/Public/Facades/PVPointFacade.h, строка 166 · prototype

```
void PV::Facades::FPointFacade::FillSeedPScale(const TArray<float> & InputArray)
```

[Разбор связанной реализации](symbols-0311.md#sym-310599)

<a id="sym-312955"></a>

## PV::Facades::FPointFacade::FillSeedPScaleRatio

Plugins/Experimental/ProceduralVegetationEditor/Source/ProceduralVegetation/Public/Facades/PVPointFacade.h, строка 168 · prototype

```
void PV::Facades::FPointFacade::FillSeedPScaleRatio(const TArray<float> & InputArray)
```

[Разбор связанной реализации](symbols-0311.md#sym-310600)

<a id="sym-312956"></a>

## PV::Facades::FPointFacade::GetValueFromAccessor

Plugins/Experimental/ProceduralVegetationEditor/Source/ProceduralVegetation/Public/Facades/PVPointFacade.h, строка 171 · function

```
bool PV::Facades::FPointFacade::GetValueFromAccessor(TManagedArrayAccessor<T> Accessor,T & OutValue,int32 Index,const T DefaultValue) const
```

AST · строки 171–181

```
173 Если ((Accessor).IsValid() && (Accessor).IsValidIndex(Index))
175   Записывает в OutValue значение (Accessor)[Index]
176   Возвращает true
176   Операция — ;
179 Записывает в OutValue значение DefaultValue
180 Возвращает false
```

<a id="sym-312957"></a>

## PV::Facades::FPointFacade::GetLFR

Plugins/Experimental/ProceduralVegetationEditor/Source/ProceduralVegetation/Public/Facades/PVPointFacade.h, строка 183 · prototype

```
void PV::Facades::FPointFacade::GetLFR(int32 Index,float & LFR) const
```

[Разбор связанной реализации](symbols-0311.md#sym-310601)

<a id="sym-312958"></a>

## PV::Facades::FPointFacade::GetPointScales

Plugins/Experimental/ProceduralVegetationEditor/Source/ProceduralVegetation/Public/Facades/PVPointFacade.h, строка 185 · prototype

```
void PV::Facades::FPointFacade::GetPointScales(int32 Index,float & OutValue) const
```

[Разбор связанной реализации](symbols-0311.md#sym-310602)

<a id="sym-312959"></a>

## PV::Facades::FPointFacade::GetBudDirections

Plugins/Experimental/ProceduralVegetationEditor/Source/ProceduralVegetation/Public/Facades/PVPointFacade.h, строка 187 · prototype

```
void PV::Facades::FPointFacade::GetBudDirections(int32 Index,TArray<FVector3f> & OutValue) const
```

[Разбор связанной реализации](symbols-0311.md#sym-310603)

<a id="sym-312960"></a>

## PV::Facades::FPointFacade::GetBudHormoneLevels

Plugins/Experimental/ProceduralVegetationEditor/Source/ProceduralVegetation/Public/Facades/PVPointFacade.h, строка 189 · prototype

```
void PV::Facades::FPointFacade::GetBudHormoneLevels(int32 Index,TArray<float> & OutValue) const
```

[Разбор связанной реализации](symbols-0311.md#sym-310604)

<a id="sym-312961"></a>

## PV::Facades::FPointFacade::GetBudNumbers

Plugins/Experimental/ProceduralVegetationEditor/Source/ProceduralVegetation/Public/Facades/PVPointFacade.h, строка 191 · prototype

```
void PV::Facades::FPointFacade::GetBudNumbers(int32 Index,int32 & OutValue) const
```

[Разбор связанной реализации](symbols-0311.md#sym-310605)

<a id="sym-312962"></a>

## PV::Facades::FPointFacade::GetBudNumbersAttribute

Plugins/Experimental/ProceduralVegetationEditor/Source/ProceduralVegetation/Public/Facades/PVPointFacade.h, строка 193 · prototype

```
const TManagedArray<int32> & PV::Facades::FPointFacade::GetBudNumbersAttribute() const
```

[Разбор связанной реализации](symbols-0311.md#sym-310606)

<a id="sym-312963"></a>

## PV::Facades::FPointFacade::SetBudNumbersFromIndex

Plugins/Experimental/ProceduralVegetationEditor/Source/ProceduralVegetation/Public/Facades/PVPointFacade.h, строка 195 · prototype

```
void PV::Facades::FPointFacade::SetBudNumbersFromIndex(const TArray<int32> & InputArray,const int32 StartIndex)
```

[Разбор связанной реализации](symbols-0311.md#sym-310607)

<a id="sym-312964"></a>

## PV::Facades::FPointFacade::GetBudLightDetected

Plugins/Experimental/ProceduralVegetationEditor/Source/ProceduralVegetation/Public/Facades/PVPointFacade.h, строка 197 · prototype

```
void PV::Facades::FPointFacade::GetBudLightDetected(int32 Index,TArray<float> & OutValue) const
```

[Разбор связанной реализации](symbols-0311.md#sym-310608)

<a id="sym-312965"></a>

## PV::Facades::FPointFacade::GetBudLightDetectedArrays

Plugins/Experimental/ProceduralVegetationEditor/Source/ProceduralVegetation/Public/Facades/PVPointFacade.h, строка 199 · prototype

```
const TManagedArray<TArray<float>> & PV::Facades::FPointFacade::GetBudLightDetectedArrays() const
```

[Разбор связанной реализации](symbols-0311.md#sym-310615)

<a id="sym-312966"></a>

## PV::Facades::FPointFacade::GetBudLateralMeristemArrays

Plugins/Experimental/ProceduralVegetationEditor/Source/ProceduralVegetation/Public/Facades/PVPointFacade.h, строка 201 · prototype

```
const TManagedArray<TArray<float>> & PV::Facades::FPointFacade::GetBudLateralMeristemArrays() const
```

[Разбор связанной реализации](symbols-0311.md#sym-310616)

<a id="sym-312967"></a>

## PV::Facades::FPointFacade::SetBudLightDetectedArraysFromIndex

Plugins/Experimental/ProceduralVegetationEditor/Source/ProceduralVegetation/Public/Facades/PVPointFacade.h, строка 203 · prototype

```
void PV::Facades::FPointFacade::SetBudLightDetectedArraysFromIndex(const TArray<TArray<float>> & InputArray,const int32 StartIndex)
```

[Разбор связанной реализации](symbols-0311.md#sym-310617)

<a id="sym-312968"></a>

## PV::Facades::FPointFacade::GetBudDevelopment

Plugins/Experimental/ProceduralVegetationEditor/Source/ProceduralVegetation/Public/Facades/PVPointFacade.h, строка 205 · prototype

```
void PV::Facades::FPointFacade::GetBudDevelopment(int32 Index,TArray<int> & OutValue) const
```

[Разбор связанной реализации](symbols-0311.md#sym-310609)

<a id="sym-312969"></a>

## PV::Facades::FPointFacade::GetBudStatus

Plugins/Experimental/ProceduralVegetationEditor/Source/ProceduralVegetation/Public/Facades/PVPointFacade.h, строка 207 · prototype

```
void PV::Facades::FPointFacade::GetBudStatus(int32 Index,TArray<int> & OutValue) const
```

[Разбор связанной реализации](symbols-0311.md#sym-310610)

<a id="sym-312970"></a>

## PV::Facades::FPointFacade::SetBudStatus

Plugins/Experimental/ProceduralVegetationEditor/Source/ProceduralVegetation/Public/Facades/PVPointFacade.h, строка 209 · prototype

```
void PV::Facades::FPointFacade::SetBudStatus(int32 Index,const TArray<int> & InValue)
```

[Разбор связанной реализации](symbols-0311.md#sym-310611)

<a id="sym-312971"></a>

## PV::Facades::FPointFacade::GetBudLateralMeristem

Plugins/Experimental/ProceduralVegetationEditor/Source/ProceduralVegetation/Public/Facades/PVPointFacade.h, строка 211 · prototype

```
void PV::Facades::FPointFacade::GetBudLateralMeristem(int32 Index,TArray<float> & OutValue) const
```

[Разбор связанной реализации](symbols-0311.md#sym-310612)

<a id="sym-312972"></a>

## PV::Facades::FPointFacade::GetSeedPScale

Plugins/Experimental/ProceduralVegetationEditor/Source/ProceduralVegetation/Public/Facades/PVPointFacade.h, строка 213 · prototype

```
void PV::Facades::FPointFacade::GetSeedPScale(int32 Index,float & OutValue) const
```

[Разбор связанной реализации](symbols-0311.md#sym-310613)

<a id="sym-312973"></a>

## PV::Facades::FPointFacade::GetSeedPScaleRatio

Plugins/Experimental/ProceduralVegetationEditor/Source/ProceduralVegetation/Public/Facades/PVPointFacade.h, строка 215 · prototype

```
void PV::Facades::FPointFacade::GetSeedPScaleRatio(int32 Index,float & OutValue) const
```

[Разбор связанной реализации](symbols-0311.md#sym-310614)

<a id="sym-312974"></a>

## PV::Facades::FPlantProfileFacade::FPlantProfileFacade

Plugins/Experimental/ProceduralVegetationEditor/Source/ProceduralVegetation/Public/Facades/PVProfileFacade.h, строка 16 · prototype

```
PV::Facades::FPlantProfileFacade::FPlantProfileFacade(FManagedArrayCollection & InCollection)
```

[Разбор связанной реализации](symbols-0311.md#sym-310625)

<a id="sym-312975"></a>

## PV::Facades::FPlantProfileFacade::FPlantProfileFacade

Plugins/Experimental/ProceduralVegetationEditor/Source/ProceduralVegetation/Public/Facades/PVProfileFacade.h, строка 17 · prototype

```
PV::Facades::FPlantProfileFacade::FPlantProfileFacade(const FManagedArrayCollection & InCollection)
```

[Разбор связанной реализации](symbols-0311.md#sym-310626)

<a id="sym-312976"></a>

## PV::Facades::FPlantProfileFacade::IsConst

Plugins/Experimental/ProceduralVegetationEditor/Source/ProceduralVegetation/Public/Facades/PVProfileFacade.h, строка 19 · function

```
bool PV::Facades::FPlantProfileFacade::IsConst() const
```

Результат определяет оператор == для левого операнда Collection и правого операнда nullptr.

AST · строки 19–19

```
19 Возвращает Collection == nullptr
```

<a id="sym-312977"></a>

## PV::Facades::FPlantProfileFacade::IsValid

Plugins/Experimental/ProceduralVegetationEditor/Source/ProceduralVegetation/Public/Facades/PVProfileFacade.h, строка 21 · prototype

```
bool PV::Facades::FPlantProfileFacade::IsValid() const
```

[Разбор связанной реализации](symbols-0311.md#sym-310630)

<a id="sym-312978"></a>

## PV::Facades::FPlantProfileFacade::NumProfileEntries

Plugins/Experimental/ProceduralVegetationEditor/Source/ProceduralVegetation/Public/Facades/PVProfileFacade.h, строка 23 · function

```
int32 PV::Facades::FPlantProfileFacade::NumProfileEntries() const
```

Возвращает результат ProfilePointsAttribute.Num без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 23–23

```
23 Возвращает ProfilePointsAttribute.Num()
```

<a id="sym-312979"></a>

## PV::Facades::FPlantProfileFacade::AddProfileEntry

Plugins/Experimental/ProceduralVegetationEditor/Source/ProceduralVegetation/Public/Facades/PVProfileFacade.h, строка 25 · prototype

```
int32 PV::Facades::FPlantProfileFacade::AddProfileEntry(const TArray<float> & InProfilePoints)
```

[Разбор связанной реализации](symbols-0311.md#sym-310627)

<a id="sym-312980"></a>

## PV::Facades::FPlantProfileFacade::GetProfilePoints

Plugins/Experimental/ProceduralVegetationEditor/Source/ProceduralVegetation/Public/Facades/PVProfileFacade.h, строка 27 · prototype

```
const TArray<float> & PV::Facades::FPlantProfileFacade::GetProfilePoints(const int32 Index) const
```

[Разбор связанной реализации](symbols-0311.md#sym-310628)

<a id="sym-312981"></a>

## PV::Facades::FPlantProfileFacade::DefineSchema

Plugins/Experimental/ProceduralVegetationEditor/Source/ProceduralVegetation/Public/Facades/PVProfileFacade.h, строка 30 · prototype

```
void PV::Facades::FPlantProfileFacade::DefineSchema()
```

[Разбор связанной реализации](symbols-0311.md#sym-310629)

<a id="sym-312982"></a>

## PV::Facades::FPVRenderingFacade::FPVRenderingFacade

Plugins/Experimental/ProceduralVegetationEditor/Source/ProceduralVegetation/Public/Facades/PVRenderingFacade.h, строка 16 · prototype

```
PV::Facades::FPVRenderingFacade::FPVRenderingFacade(FManagedArrayCollection & InSelf)
```

[Разбор связанной реализации](symbols-0311.md#sym-310631)

<a id="sym-312983"></a>

## PV::Facades::FPVRenderingFacade::FPVRenderingFacade

Plugins/Experimental/ProceduralVegetationEditor/Source/ProceduralVegetation/Public/Facades/PVRenderingFacade.h, строка 17 · prototype

```
PV::Facades::FPVRenderingFacade::FPVRenderingFacade(const FManagedArrayCollection & InSelf)
```

[Разбор связанной реализации](symbols-0311.md#sym-310632)

<a id="sym-312984"></a>

## PV::Facades::FPVRenderingFacade::DefineSchema

Plugins/Experimental/ProceduralVegetationEditor/Source/ProceduralVegetation/Public/Facades/PVRenderingFacade.h, строка 19 · prototype

```
void PV::Facades::FPVRenderingFacade::DefineSchema()
```

[Разбор связанной реализации](symbols-0311.md#sym-310633)

<a id="sym-312985"></a>

## PV::Facades::FPVRenderingFacade::GetFoliageFacade

Plugins/Experimental/ProceduralVegetationEditor/Source/ProceduralVegetation/Public/Facades/PVRenderingFacade.h, строка 21 · prototype

```
const FFoliageFacade & PV::Facades::FPVRenderingFacade::GetFoliageFacade() const
```

[Разбор связанной реализации](symbols-0311.md#sym-310634)

<a id="sym-312986"></a>

## PV::Facades::FPVRenderingFacade::CopyFrom

Plugins/Experimental/ProceduralVegetationEditor/Source/ProceduralVegetation/Public/Facades/PVRenderingFacade.h, строка 23 · prototype

```
void PV::Facades::FPVRenderingFacade::CopyFrom(const FManagedArrayCollection & Other)
```

[Разбор связанной реализации](symbols-0311.md#sym-310635)

<a id="sym-312987"></a>

## PV::Facades::FTreeFacade::RemoveEntriesAndReIndexAttributes

Plugins/Experimental/ProceduralVegetationEditor/Source/ProceduralVegetation/Public/Facades/PVTreeFacade.h, строка 53 · prototype

```
FRemoveEntriesResult PV::Facades::FTreeFacade::RemoveEntriesAndReIndexAttributes(FManagedArrayCollection & OutCollection,TArray<bool> & PointsToRemove,TArray<bool> & BranchesToRemove,TArray<bool> & FoliageInstancesToRemove)
```

[Разбор связанной реализации](symbols-0311.md#sym-310636)

<a id="sym-312988"></a>

## PV::Facades::FTreeFacade::RemoveBranches

Plugins/Experimental/ProceduralVegetationEditor/Source/ProceduralVegetation/Public/Facades/PVTreeFacade.h, строка 56 · prototype

```
void PV::Facades::FTreeFacade::RemoveBranches(const FBranchFacade & InBranchFacade,TArray<int> & InBranchesToRemove,FManagedArrayCollection & OutCollection)
```

[Разбор связанной реализации](symbols-0311.md#sym-310637)

<a id="sym-312989"></a>

## PV::Facades::FTreeFacade::GetBranchGenerationNumber

Plugins/Experimental/ProceduralVegetationEditor/Source/ProceduralVegetation/Public/Facades/PVTreeFacade.h, строка 58 · prototype

```
int32 PV::Facades::FTreeFacade::GetBranchGenerationNumber(const FManagedArrayCollection & Collection,int32 BranchIndex)
```

[Разбор связанной реализации](symbols-0311.md#sym-310638)

<a id="sym-312990"></a>

## PV::Facades::FTreeFacade::GetVisualizationValues

Plugins/Experimental/ProceduralVegetationEditor/Source/ProceduralVegetation/Public/Facades/PVTreeFacade.h, строка 60 · prototype

```
TArray<float> PV::Facades::FTreeFacade::GetVisualizationValues(const FManagedArrayCollection & Collection,ESkeletonVisualizationModes VisualizationMode)
```

[Разбор связанной реализации](symbols-0311.md#sym-310639)

<a id="sym-312991"></a>

## PV::Facades::FTreeFacade::GatherChildBranches

Plugins/Experimental/ProceduralVegetationEditor/Source/ProceduralVegetation/Public/Facades/PVTreeFacade.h, строка 62 · prototype

```
void PV::Facades::FTreeFacade::GatherChildBranches(const FBranchFacade & InBranchFacade,const int InParentIndex,TArray<int32> & OutBranchesToRemove)
```

[Разбор связанной реализации](symbols-0311.md#sym-310640)

<a id="sym-312992"></a>

## PV::Analytics::SendSessionStartedEvent

Plugins/Experimental/ProceduralVegetationEditor/Source/ProceduralVegetation/Public/Helpers/PVAnalyticsHelper.h, строка 13 · prototype

```
void PV::Analytics::SendSessionStartedEvent()
```

[Разбор связанной реализации](symbols-0311.md#sym-310643)

<a id="sym-312993"></a>

## PV::Analytics::SendSessionEndedEvent

Plugins/Experimental/ProceduralVegetationEditor/Source/ProceduralVegetation/Public/Helpers/PVAnalyticsHelper.h, строка 14 · prototype

```
void PV::Analytics::SendSessionEndedEvent(const double InTimeInSeconds)
```

[Разбор связанной реализации](symbols-0311.md#sym-310644)

<a id="sym-312994"></a>

## PV::Analytics::SendNodeAddedEvent

Plugins/Experimental/ProceduralVegetationEditor/Source/ProceduralVegetation/Public/Helpers/PVAnalyticsHelper.h, строка 15 · prototype

```
void PV::Analytics::SendNodeAddedEvent(const FString & InNodeType)
```

[Разбор связанной реализации](symbols-0311.md#sym-310645)

<a id="sym-312995"></a>

## PV::Analytics::SendNodeTweakedEvent

Plugins/Experimental/ProceduralVegetationEditor/Source/ProceduralVegetation/Public/Helpers/PVAnalyticsHelper.h, строка 16 · prototype

```
void PV::Analytics::SendNodeTweakedEvent(const FString & InNodeType,const FProperty * InProperty)
```

[Разбор связанной реализации](symbols-0311.md#sym-310646)

<a id="sym-312996"></a>

## PV::Analytics::SendMaterialChangeEvent

Plugins/Experimental/ProceduralVegetationEditor/Source/ProceduralVegetation/Public/Helpers/PVAnalyticsHelper.h, строка 17 · prototype

```
void PV::Analytics::SendMaterialChangeEvent(FString InMatPath)
```

[Разбор связанной реализации](symbols-0311.md#sym-310647)

<a id="sym-312997"></a>

## PV::Analytics::SendFoliageMeshChangeEvent

Plugins/Experimental/ProceduralVegetationEditor/Source/ProceduralVegetation/Public/Helpers/PVAnalyticsHelper.h, строка 18 · prototype

```
void PV::Analytics::SendFoliageMeshChangeEvent(FString InFoliageMeshPath)
```

[Разбор связанной реализации](symbols-0311.md#sym-310648)

<a id="sym-312998"></a>

## PV::Analytics::SendWindSettingsChangeEvent

Plugins/Experimental/ProceduralVegetationEditor/Source/ProceduralVegetation/Public/Helpers/PVAnalyticsHelper.h, строка 19 · prototype

```
void PV::Analytics::SendWindSettingsChangeEvent(FString InPath)
```

[Разбор связанной реализации](symbols-0311.md#sym-310649)

<a id="sym-312999"></a>

## PV::Analytics::GatherExportCommonAttributes

Plugins/Experimental/ProceduralVegetationEditor/Source/ProceduralVegetation/Public/Helpers/PVAnalyticsHelper.h, строка 20 · prototype

```
TArray<FAnalyticsEventAttribute> PV::Analytics::GatherExportCommonAttributes(const FManagedArrayCollection & InCollection,const FPVExportParams & InExportParam)
```

[Разбор связанной реализации](symbols-0311.md#sym-310651)

<a id="sym-313000"></a>

## PV::Analytics::SendExportStartEvent

Plugins/Experimental/ProceduralVegetationEditor/Source/ProceduralVegetation/Public/Helpers/PVAnalyticsHelper.h, строка 21 · prototype

```
void PV::Analytics::SendExportStartEvent(const TArray<FAnalyticsEventAttribute> & InCommonAttributes)
```

[Разбор связанной реализации](symbols-0311.md#sym-310652)

