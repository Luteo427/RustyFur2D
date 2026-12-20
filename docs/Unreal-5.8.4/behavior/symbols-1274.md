# Записи 1273001–1274000

[По модулям](README.md) · [Предыдущий том](symbols-1273.md) · [Следующий том](symbols-1275.md)

<a id="sym-1273001"></a>

## UDataflowEdNode::SetShouldWireframeRenderNode

Source/Runtime/Dataflow/Engine/Public/Dataflow/DataflowEdNode.h, строка 100 · prototype

```
void UDataflowEdNode::SetShouldWireframeRenderNode(bool bInRender)
```

[Разбор связанной реализации](symbols-1273.md#sym-1272422)

<a id="sym-1273002"></a>

## UDataflowEdNode::ShouldWireframeRenderNode

Source/Runtime/Dataflow/Engine/Public/Dataflow/DataflowEdNode.h, строка 101 · function

```
bool UDataflowEdNode::ShouldWireframeRenderNode() const
```

AST · строки 101–101

```
101 Возвращает bRenderWireframeInAssetEditor
```

<a id="sym-1273003"></a>

## UDataflowEdNode::SetCanEnableWireframeRenderNode

Source/Runtime/Dataflow/Engine/Public/Dataflow/DataflowEdNode.h, строка 103 · prototype

```
void UDataflowEdNode::SetCanEnableWireframeRenderNode(bool bInCanEnable)
```

[Разбор связанной реализации](symbols-1273.md#sym-1272423)

<a id="sym-1273004"></a>

## UDataflowEdNode::CanEnableWireframeRenderNode

Source/Runtime/Dataflow/Engine/Public/Dataflow/DataflowEdNode.h, строка 104 · prototype

```
bool UDataflowEdNode::CanEnableWireframeRenderNode() const
```

[Разбор связанной реализации](symbols-1273.md#sym-1272424)

<a id="sym-1273005"></a>

## UDataflowEdNode::GetRenderParameters

Source/Runtime/Dataflow/Engine/Public/Dataflow/DataflowEdNode.h, строка 106 · prototype

```
TArray<UE::Dataflow::FRenderingParameter> UDataflowEdNode::GetRenderParameters() const
```

[Разбор связанной реализации](symbols-1273.md#sym-1272477)

<a id="sym-1273006"></a>

## UDataflowEdNode::RegisterDelegateHandle

Source/Runtime/Dataflow/Engine/Public/Dataflow/DataflowEdNode.h, строка 108 · prototype

```
void UDataflowEdNode::RegisterDelegateHandle()
```

[Разбор связанной реализации](symbols-1273.md#sym-1272478)

<a id="sym-1273007"></a>

## UDataflowEdNode::UnRegisterDelegateHandle

Source/Runtime/Dataflow/Engine/Public/Dataflow/DataflowEdNode.h, строка 109 · prototype

```
void UDataflowEdNode::UnRegisterDelegateHandle()
```

[Разбор связанной реализации](symbols-1273.md#sym-1272480)

<a id="sym-1273008"></a>

## UDataflowEdNode::HasAnyWatchedConnection

Source/Runtime/Dataflow/Engine/Public/Dataflow/DataflowEdNode.h, строка 111 · prototype

```
bool UDataflowEdNode::HasAnyWatchedConnection() const
```

[Разбор связанной реализации](symbols-1273.md#sym-1272444)

<a id="sym-1273009"></a>

## UDataflowEdNode::IsConnectionWatched

Source/Runtime/Dataflow/Engine/Public/Dataflow/DataflowEdNode.h, строка 112 · prototype

```
bool UDataflowEdNode::IsConnectionWatched(const FDataflowConnection & Connection) const
```

[Разбор связанной реализации](symbols-1273.md#sym-1272445)

<a id="sym-1273010"></a>

## UDataflowEdNode::WatchConnection

Source/Runtime/Dataflow/Engine/Public/Dataflow/DataflowEdNode.h, строка 113 · prototype

```
void UDataflowEdNode::WatchConnection(const FDataflowConnection & Connection,bool Value)
```

[Разбор связанной реализации](symbols-1273.md#sym-1272446)

<a id="sym-1273011"></a>

## UDataflowEdNode::IsPinWatched

Source/Runtime/Dataflow/Engine/Public/Dataflow/DataflowEdNode.h, строка 115 · prototype

```
bool UDataflowEdNode::IsPinWatched(const UEdGraphPin * Pin) const
```

[Разбор связанной реализации](symbols-1273.md#sym-1272447)

<a id="sym-1273012"></a>

## UDataflowEdNode::WatchPin

Source/Runtime/Dataflow/Engine/Public/Dataflow/DataflowEdNode.h, строка 116 · prototype

```
void UDataflowEdNode::WatchPin(const UEdGraphPin * Pin,bool bWatch)
```

[Разбор связанной реализации](symbols-1273.md#sym-1272448)

<a id="sym-1273013"></a>

## UDataflowEdNode::GetConnectionFromPin

Source/Runtime/Dataflow/Engine/Public/Dataflow/DataflowEdNode.h, строка 118 · prototype

```
FDataflowConnection * UDataflowEdNode::GetConnectionFromPin(const UEdGraphPin * Pin)
```

[Разбор связанной реализации](symbols-1273.md#sym-1272484)

<a id="sym-1273014"></a>

## UDataflowEdNode::GetDataflowNodeFromEdNode

Source/Runtime/Dataflow/Engine/Public/Dataflow/DataflowEdNode.h, строка 119 · prototype

```
TSharedPtr<FDataflowNode> UDataflowEdNode::GetDataflowNodeFromEdNode(UEdGraphNode * EdNode)
```

[Разбор связанной реализации](symbols-1273.md#sym-1272482)

<a id="sym-1273015"></a>

## UDataflowEdNode::GetDataflowNodeFromEdNode

Source/Runtime/Dataflow/Engine/Public/Dataflow/DataflowEdNode.h, строка 120 · prototype

```
TSharedPtr<const FDataflowNode> UDataflowEdNode::GetDataflowNodeFromEdNode(const UEdGraphNode * EdNode)
```

[Разбор связанной реализации](symbols-1273.md#sym-1272483)

<a id="sym-1273016"></a>

## UDataflowEdNode::SupportsEditablePinType

Source/Runtime/Dataflow/Engine/Public/Dataflow/DataflowEdNode.h, строка 123 · prototype

```
bool UDataflowEdNode::SupportsEditablePinType(const UEdGraphPin & Pin)
```

[Разбор связанной реализации](symbols-1273.md#sym-1272433)

<a id="sym-1273017"></a>

## UDataflowEdNode::GetDataflowGraphFromPin

Source/Runtime/Dataflow/Engine/Public/Dataflow/DataflowEdNode.h, строка 125 · prototype

```
TSharedPtr<UE::Dataflow::FGraph> UDataflowEdNode::GetDataflowGraphFromPin(const UEdGraphPin & Pin)
```

[Разбор связанной реализации](symbols-1273.md#sym-1272434)

<a id="sym-1273018"></a>

## UDataflowEdNode::GetDataflowNodeFromPin

Source/Runtime/Dataflow/Engine/Public/Dataflow/DataflowEdNode.h, строка 126 · prototype

```
TSharedPtr<const FDataflowNode> UDataflowEdNode::GetDataflowNodeFromPin(const UEdGraphPin & Pin)
```

[Разбор связанной реализации](symbols-1273.md#sym-1272435)

<a id="sym-1273019"></a>

## UDataflowEdNode::GetDataflowInputFromPin

Source/Runtime/Dataflow/Engine/Public/Dataflow/DataflowEdNode.h, строка 127 · prototype

```
const FDataflowInput * UDataflowEdNode::GetDataflowInputFromPin(const UEdGraphPin & Pin)
```

[Разбор связанной реализации](symbols-1273.md#sym-1272436)

<a id="sym-1273020"></a>

## UDataflowEdNode::GetDataflowOutputFromPin

Source/Runtime/Dataflow/Engine/Public/Dataflow/DataflowEdNode.h, строка 128 · prototype

```
const FDataflowOutput * UDataflowEdNode::GetDataflowOutputFromPin(const UEdGraphPin & Pin)
```

[Разбор связанной реализации](symbols-1273.md#sym-1272437)

<a id="sym-1273021"></a>

## UDataflowEdNode::CanConnectPins

Source/Runtime/Dataflow/Engine/Public/Dataflow/DataflowEdNode.h, строка 129 · prototype

```
bool UDataflowEdNode::CanConnectPins(const UEdGraphPin & OutputPin,const UEdGraphPin & InputPin)
```

[Разбор связанной реализации](symbols-1273.md#sym-1272438)

<a id="sym-1273022"></a>

## UDataflowEdNode::CanConvertPins

Source/Runtime/Dataflow/Engine/Public/Dataflow/DataflowEdNode.h, строка 130 · prototype

```
bool UDataflowEdNode::CanConvertPins(const UEdGraphPin & OutputPin,const UEdGraphPin & InputPin)
```

[Разбор связанной реализации](symbols-1273.md#sym-1272439)

<a id="sym-1273023"></a>

## UDataflowEdNode::GetIconFromNode

Source/Runtime/Dataflow/Engine/Public/Dataflow/DataflowEdNode.h, строка 132 · prototype

```
FSlateIcon UDataflowEdNode::GetIconFromNode(const FDataflowNode & Node)
```

[Разбор связанной реализации](symbols-1273.md#sym-1272457)

<a id="sym-1273024"></a>

## UDataflowEdNode::CreateEdPin

Source/Runtime/Dataflow/Engine/Public/Dataflow/DataflowEdNode.h, строка 138 · prototype

```
UEdGraphPin * UDataflowEdNode::CreateEdPin(const UE::Dataflow::FPin & Pin)
```

[Разбор связанной реализации](symbols-1273.md#sym-1272427)

<a id="sym-1273025"></a>

## UDataflowEdNode::ScheduleNodeInvalidation

Source/Runtime/Dataflow/Engine/Public/Dataflow/DataflowEdNode.h, строка 141 · prototype

```
void UDataflowEdNode::ScheduleNodeInvalidation()
```

[Разбор связанной реализации](symbols-1273.md#sym-1272470)

<a id="sym-1273026"></a>

## UDataflowEdNode::RemoveSpacesInAllPinTypes

Source/Runtime/Dataflow/Engine/Public/Dataflow/DataflowEdNode.h, строка 158 · prototype

```
void UDataflowEdNode::RemoveSpacesInAllPinTypes()
```

[Разбор связанной реализации](symbols-1273.md#sym-1272455)

<a id="sym-1273027"></a>

## FStringValuePair::operator ==

Source/Runtime/Dataflow/Engine/Public/Dataflow/DataflowEngineTypes.h, строка 22 · function

```
bool FStringValuePair::operator ==(const FStringValuePair & Other) const
```

AST · строки 22–24

```
23 Возвращает Key.Equals(Other.Key) && Value.Equals(Other.Value)
```

<a id="sym-1273028"></a>

## UE::Dataflow::Reflection::FindObjectPtrProperty

Source/Runtime/Dataflow/Engine/Public/Dataflow/DataflowEngineUtil.h, строка 37 · function

```
const T * UE::Dataflow::Reflection::FindObjectPtrProperty(const UObject * Owner,FName Name)
```

AST · строки 37–56

```
39 Если (Owner && Owner->GetClass())
41   Если (const ::FProperty* UEProperty = Owner->GetClass()->FindPropertyByName(Name))
43     Если (const FObjectProperty* ObjectProperty = CastField<FObjectProperty>(UEProperty))
45       Если (const void* ObjectContainer = ObjectProperty->ContainerPtrToValuePtr<void>(Owner))
47         Если (const UObject* Value = ObjectProperty->GetObjectPropertyValue(ObjectContainer))
49           Возвращает Cast<T>(Value)
55 Возвращает nullptr
```

<a id="sym-1273029"></a>

## UE::Dataflow::Reflection::FindOverrideProperty

Source/Runtime/Dataflow/Engine/Public/Dataflow/DataflowEngineUtil.h, строка 59 · function

```
const T UE::Dataflow::Reflection::FindOverrideProperty(const UObject * Owner,FName PropertyName,FName ArrayKey,const T & Default=T ())
```

AST · строки 59–84

```
61 Если (Owner && Owner->GetClass())
63   Если (FArrayProperty* ArrayProperty = FindFProperty<FArrayProperty>(Owner->GetClass(), PropertyName))
65     Если (FStructProperty* ArrayInnerProperty = CastFieldChecked<FStructProperty>(ArrayProperty->Inner))
67       Если (ArrayInnerProperty->Struct == FStringValuePair::StaticStruct())
69         Если (const TArray<FStringValuePair>* ContainerData = ArrayProperty->ContainerPtrToValuePtr< TArray<FStringValuePair> >(Owner))
71           Перебор — for (const FStringValuePair& Pair : *ContainerData)
73             Если (Pair.Key.Equals(ArrayKey.ToString()))
75               Возвращает Pair.Value
83 Возвращает Default
```

<a id="sym-1273030"></a>

## UE::Dataflow::Animation::GlobalTransforms

Source/Runtime/Dataflow/Engine/Public/Dataflow/DataflowEngineUtil.h, строка 89 · prototype

```
UE_API void UE::Dataflow::Animation::GlobalTransforms(const FReferenceSkeleton &,TArray<FTransform> & GlobalTransforms)
```

[Разбор связанной реализации](symbols-1273.md#sym-1272489)

<a id="sym-1273031"></a>

## UE::Dataflow::Color::GetRandomColor

Source/Runtime/Dataflow/Engine/Public/Dataflow/DataflowEngineUtil.h, строка 94 · prototype

```
UE_API FLinearColor UE::Dataflow::Color::GetRandomColor(const int32 RandomSeed,int32 Idx)
```

[Разбор связанной реализации](symbols-1273.md#sym-1272490)

<a id="sym-1273032"></a>

## UE::Dataflow::Type::GetPropertyBagPropertyDescFromDataflowType

Source/Runtime/Dataflow/Engine/Public/Dataflow/DataflowEngineUtil.h, строка 99 · prototype

```
UE_API FPropertyBagPropertyDesc UE::Dataflow::Type::GetPropertyBagPropertyDescFromDataflowType(const FName Name,const FName Type)
```

[Разбор связанной реализации](symbols-1273.md#sym-1272491)

<a id="sym-1273033"></a>

## UE::Dataflow::Type::GetPropertyBagPropertyDescFromDataflowConnection

Source/Runtime/Dataflow/Engine/Public/Dataflow/DataflowEngineUtil.h, строка 100 · prototype

```
UE_API FPropertyBagPropertyDesc UE::Dataflow::Type::GetPropertyBagPropertyDescFromDataflowConnection(const FDataflowConnection & Connection)
```

[Разбор связанной реализации](symbols-1273.md#sym-1272492)

<a id="sym-1273034"></a>

## UE::Dataflow::Type::MakeUniqueNameForPropertyBag

Source/Runtime/Dataflow/Engine/Public/Dataflow/DataflowEngineUtil.h, строка 101 · prototype

```
UE_API FName UE::Dataflow::Type::MakeUniqueNameForPropertyBag(FName OriginalName,const FInstancedPropertyBag & PropertyBag)
```

[Разбор связанной реализации](symbols-1273.md#sym-1272493)

<a id="sym-1273035"></a>

## UE::Dataflow::RenderGeometry::GetDataflowBox

Source/Runtime/Dataflow/Engine/Public/Dataflow/DataflowEngineUtil.h, строка 106 · prototype

```
UE_API UStaticMesh * UE::Dataflow::RenderGeometry::GetDataflowBox()
```

[Разбор связанной реализации](symbols-1273.md#sym-1272494)

<a id="sym-1273036"></a>

## UE::Dataflow::RenderGeometry::GetDataflowSphere

Source/Runtime/Dataflow/Engine/Public/Dataflow/DataflowEngineUtil.h, строка 107 · prototype

```
UE_API UStaticMesh * UE::Dataflow::RenderGeometry::GetDataflowSphere()
```

[Разбор связанной реализации](symbols-1273.md#sym-1272495)

<a id="sym-1273037"></a>

## UE::Dataflow::RenderGeometry::GetDataflowPlane

Source/Runtime/Dataflow/Engine/Public/Dataflow/DataflowEngineUtil.h, строка 108 · prototype

```
UE_API UStaticMesh * UE::Dataflow::RenderGeometry::GetDataflowPlane()
```

[Разбор связанной реализации](symbols-1273.md#sym-1272496)

<a id="sym-1273038"></a>

## UE::Dataflow::RenderMaterial::GetDataflowColorMaterial

Source/Runtime/Dataflow/Engine/Public/Dataflow/DataflowEngineUtil.h, строка 113 · prototype

```
UE_API UMaterialInterface * UE::Dataflow::RenderMaterial::GetDataflowColorMaterial(const bool bTwoSided=false)
```

[Разбор связанной реализации](symbols-1273.md#sym-1272497)

<a id="sym-1273039"></a>

## UE::Dataflow::RenderMaterial::GetDataflowColorWireframeMaterial

Source/Runtime/Dataflow/Engine/Public/Dataflow/DataflowEngineUtil.h, строка 114 · prototype

```
UE_API UMaterialInterface * UE::Dataflow::RenderMaterial::GetDataflowColorWireframeMaterial(const bool bTwoSided=false)
```

[Разбор связанной реализации](symbols-1273.md#sym-1272498)

<a id="sym-1273040"></a>

## UE::Dataflow::RenderMaterial::GetDataflowCheckerBoardMaterial

Source/Runtime/Dataflow/Engine/Public/Dataflow/DataflowEngineUtil.h, строка 115 · prototype

```
UE_API UMaterialInterface * UE::Dataflow::RenderMaterial::GetDataflowCheckerBoardMaterial(const bool bUseVertexColor=false)
```

[Разбор связанной реализации](symbols-1273.md#sym-1272499)

<a id="sym-1273041"></a>

## UE::Dataflow::RenderMaterial::GetDataflowVertexColorMaterial

Source/Runtime/Dataflow/Engine/Public/Dataflow/DataflowEngineUtil.h, строка 116 · prototype

```
UE_API UMaterialInterface * UE::Dataflow::RenderMaterial::GetDataflowVertexColorMaterial()
```

[Разбор связанной реализации](symbols-1273.md#sym-1272500)

<a id="sym-1273042"></a>

## UE::Dataflow::RenderMaterial::GetDataflowPointsMaterial

Source/Runtime/Dataflow/Engine/Public/Dataflow/DataflowEngineUtil.h, строка 117 · prototype

```
UE_API UMaterialInterface * UE::Dataflow::RenderMaterial::GetDataflowPointsMaterial()
```

[Разбор связанной реализации](symbols-1273.md#sym-1272501)

<a id="sym-1273043"></a>

## UE::Dataflow::RenderMaterial::GetDataflowLinesMaterial

Source/Runtime/Dataflow/Engine/Public/Dataflow/DataflowEngineUtil.h, строка 118 · prototype

```
UE_API UMaterialInterface * UE::Dataflow::RenderMaterial::GetDataflowLinesMaterial()
```

[Разбор связанной реализации](symbols-1273.md#sym-1272502)

<a id="sym-1273044"></a>

## UE::Dataflow::Mesh::InterpolateAttribute

Source/Runtime/Dataflow/Engine/Public/Dataflow/DataflowEngineUtil.h, строка 125 · function

```
T UE::Dataflow::Mesh::InterpolateAttribute(const FVector & InVertexA,const FVector & InVertexB,const FVector & InVertexC,const FVector & InPointInTriangle,const T & InAttributeAtVertexA,const T & InAttributeAtVertexB,const T & InAttributeAtVertexC,const T & InDefaultValue)
```

AST · строки 125–152

```
134 Объявляет — double AreaTriangleABC = 0.5 * FVector::CrossProduct(InVertexB - InVertexA, InVertexC - InVertexA).Length();
135 Объявляет — double AreaTriangleABP = 0.5 * FVector::CrossProduct(InVertexA - InPointInTriangle, InVertexB - InPointInTriangle).Length();
136 Объявляет — double AreaTriangleACP = 0.5 * FVector::CrossProduct(InVertexA - InPointInTriangle, InVertexC - InPointInTriangle).Length();
137 Объявляет — double AreaTriangleBCP = 0.5 * FVector::CrossProduct(InVertexB - InPointInTriangle, InVertexC - InPointInTriangle).Length();
139 Если (AreaTriangleABC > SMALL_NUMBER)
141   Объявляет — const double U = AreaTriangleBCP / AreaTriangleABC;
142   Объявляет — const double V = AreaTriangleACP / AreaTriangleABC;
143   Объявляет — const double W = AreaTriangleABP / AreaTriangleABC;
145   Если (FMath::Abs(U + V + W - 1.0) < UE_SMALL_NUMBER)
147     Возвращает U * InAttributeAtVertexA + V * InAttributeAtVertexB + W * InAttributeAtVertexC
151 Возвращает InDefaultValue
```

<a id="sym-1273045"></a>

## UE::Dataflow::Mesh::GetMeshVertices

Source/Runtime/Dataflow/Engine/Public/Dataflow/DataflowEngineUtil.h, строка 154 · prototype

```
UE_API bool UE::Dataflow::Mesh::GetMeshVertices(const UE::Geometry::FDynamicMesh3 * InMeshPtr,TArray<FVector3f> & OutVertices)
```

[Разбор связанной реализации](symbols-1273.md#sym-1272503)

<a id="sym-1273046"></a>

## UE::Dataflow::Mesh::GetMeshVertexNormals

Source/Runtime/Dataflow/Engine/Public/Dataflow/DataflowEngineUtil.h, строка 156 · prototype

```
UE_API bool UE::Dataflow::Mesh::GetMeshVertexNormals(const UE::Geometry::FDynamicMesh3 * InMeshPtr,TArray<FVector3f> & OutVertexNormals)
```

[Разбор связанной реализации](symbols-1273.md#sym-1272504)

<a id="sym-1273047"></a>

## UE::Dataflow::Mesh::GetMeshUVs

Source/Runtime/Dataflow/Engine/Public/Dataflow/DataflowEngineUtil.h, строка 158 · prototype

```
UE_API bool UE::Dataflow::Mesh::GetMeshUVs(const UE::Geometry::FDynamicMesh3 * InDynMeshPtr,TArray<FVector2f> & OutUVs,const int32 InUVLayer)
```

[Разбор связанной реализации](symbols-1273.md#sym-1272505)

<a id="sym-1273048"></a>

## UE::Dataflow::InstanceUtils::Private::OverrideVariableArray

Source/Runtime/Dataflow/Engine/Public/Dataflow/DataflowInstance.h, строка 23 · function

```
bool UE::Dataflow::InstanceUtils::Private::OverrideVariableArray(FInstancedPropertyBag & Variables,FName VariableName,const TArray<T> & Values,const TWriteElementFunction & WriteElementFunction,FGuid & OutGuid)
```

AST · строки 23–46

```
25 Если (const FPropertyBagPropertyDesc* Desc = Variables.FindPropertyDescByName(VariableName))
27   Объявляет — TValueOrError<FPropertyBagArrayRef, EPropertyBagResult> MutableArrayRef = Variables.GetMutableArrayRef(*Desc);
28   Если (FPropertyBagArrayRef* ArrayRef = MutableArrayRef.TryGetValue())
30     Объявляет — bool bSuccess = true;
31     Вызывает ArrayRef->EmptyValues()
32     Вызывает ArrayRef->AddValues(Values.Num())
33     Цикл — for (int32 Idx = 0; Idx < Values.Num(); ++Idx)
35       Обновляет bSuccess операцией &= с (WriteElementFunction(*ArrayRef, Idx, Values[Idx]) == EPropertyBagResult::Success)
37     Если (bSuccess)
39       Записывает в OutGuid значение Desc->ID
41     Возвращает bSuccess
44 Вызывает OutGuid.Invalidate()
45 Возвращает false
```

<a id="sym-1273049"></a>

## FDataflowVariableOverrides::GENERATED_USTRUCT_BODY

Source/Runtime/Dataflow/Engine/Public/Dataflow/DataflowInstance.h, строка 60 · prototype

```
FDataflowVariableOverrides::GENERATED_USTRUCT_BODY()
```

[Одноимённые определения макроса](macros.md#macro-576)

<a id="sym-1273050"></a>

## FDataflowVariableOverrides::FDataflowVariableOverrides

Source/Runtime/Dataflow/Engine/Public/Dataflow/DataflowInstance.h, строка 62 · prototype

```
FDataflowVariableOverrides::FDataflowVariableOverrides(FDataflowInstance * InOwner=nullptr)
```

[Разбор связанной реализации](symbols-1273.md#sym-1272519)

<a id="sym-1273051"></a>

## FDataflowVariableOverrides::FDataflowVariableOverrides

Source/Runtime/Dataflow/Engine/Public/Dataflow/DataflowInstance.h, строка 66 · prototype

```
FDataflowVariableOverrides::FDataflowVariableOverrides(const FDataflowVariableOverrides & Other)
```

Явное объявление · строки 66–66

```
Функция явно удалена (= delete). Использование выбранной перегрузки недопустимо.
```

<a id="sym-1273052"></a>

## FDataflowVariableOverrides::operator =

Source/Runtime/Dataflow/Engine/Public/Dataflow/DataflowInstance.h, строка 68 · prototype

```
FDataflowVariableOverrides & FDataflowVariableOverrides::operator =(const FDataflowVariableOverrides & Other)
```

[Разбор связанной реализации](symbols-1273.md#sym-1272520)

<a id="sym-1273053"></a>

## FDataflowVariableOverrides::RemoveAllVariables

Source/Runtime/Dataflow/Engine/Public/Dataflow/DataflowInstance.h, строка 71 · prototype

```
void FDataflowVariableOverrides::RemoveAllVariables()
```

[Разбор связанной реализации](symbols-1273.md#sym-1272546)

Комментарий исходника

```
Remove all variables
```

<a id="sym-1273054"></a>

## FDataflowVariableOverrides::SyncVariables

Source/Runtime/Dataflow/Engine/Public/Dataflow/DataflowInstance.h, строка 74 · prototype

```
void FDataflowVariableOverrides::SyncVariables()
```

[Разбор связанной реализации](symbols-1273.md#sym-1272547)

Комментарий исходника

```
Sync variables with from the original dataflow asset
```

<a id="sym-1273055"></a>

## FDataflowVariableOverrides::HasVariable

Source/Runtime/Dataflow/Engine/Public/Dataflow/DataflowInstance.h, строка 77 · prototype

```
bool FDataflowVariableOverrides::HasVariable(FName VariableName) const
```

[Разбор связанной реализации](symbols-1273.md#sym-1272549)

Комментарий исходника

```
check if a specific variable exists
```

<a id="sym-1273056"></a>

## FDataflowVariableOverrides::IsVariableOverridden

Source/Runtime/Dataflow/Engine/Public/Dataflow/DataflowInstance.h, строка 79 · prototype

```
bool FDataflowVariableOverrides::IsVariableOverridden(FName VariableName) const
```

[Разбор связанной реализации](symbols-1273.md#sym-1272553)

<a id="sym-1273057"></a>

## FDataflowVariableOverrides::GetVariables

Source/Runtime/Dataflow/Engine/Public/Dataflow/DataflowInstance.h, строка 81 · prototype

```
const FInstancedPropertyBag & FDataflowVariableOverrides::GetVariables() const
```

[Разбор связанной реализации](symbols-1273.md#sym-1272550)

<a id="sym-1273058"></a>

## FDataflowVariableOverrides::GetVariables

Source/Runtime/Dataflow/Engine/Public/Dataflow/DataflowInstance.h, строка 83 · prototype

```
FInstancedPropertyBag & FDataflowVariableOverrides::GetVariables()
```

[Разбор связанной реализации](symbols-1273.md#sym-1272551)

<a id="sym-1273059"></a>

## FDataflowVariableOverrides::GetVariablePropertyName

Source/Runtime/Dataflow/Engine/Public/Dataflow/DataflowInstance.h, строка 85 · prototype

```
FName FDataflowVariableOverrides::GetVariablePropertyName()
```

[Разбор связанной реализации](symbols-1273.md#sym-1272555)

<a id="sym-1273060"></a>

## FDataflowVariableOverrides::OverrideVariableBool

Source/Runtime/Dataflow/Engine/Public/Dataflow/DataflowInstance.h, строка 88 · prototype

```
bool FDataflowVariableOverrides::OverrideVariableBool(FName VariableName,bool bValue)
```

[Разбор связанной реализации](symbols-1273.md#sym-1272522)

Комментарий исходника

```
override a dataflow boolean variable for this asset
```

<a id="sym-1273061"></a>

## FDataflowVariableOverrides::OverrideVariableBoolArray

Source/Runtime/Dataflow/Engine/Public/Dataflow/DataflowInstance.h, строка 91 · prototype

```
bool FDataflowVariableOverrides::OverrideVariableBoolArray(FName VariableName,const TArray<bool> & Values)
```

[Разбор связанной реализации](symbols-1273.md#sym-1272523)

Комментарий исходника

```
override a dataflow boolean array variable for this asset
```

<a id="sym-1273062"></a>

## FDataflowVariableOverrides::OverrideVariableInt

Source/Runtime/Dataflow/Engine/Public/Dataflow/DataflowInstance.h, строка 94 · prototype

```
bool FDataflowVariableOverrides::OverrideVariableInt(FName VariableName,int64 Value)
```

[Разбор связанной реализации](symbols-1273.md#sym-1272525)

Комментарий исходника

```
override a dataflow integer variable for this asset
```

<a id="sym-1273063"></a>

## FDataflowVariableOverrides::OverrideVariableInt32Array

Source/Runtime/Dataflow/Engine/Public/Dataflow/DataflowInstance.h, строка 97 · prototype

```
bool FDataflowVariableOverrides::OverrideVariableInt32Array(FName VariableName,const TArray<int32> & Values)
```

[Разбор связанной реализации](symbols-1273.md#sym-1272526)

Комментарий исходника

```
override a dataflow integer array variable for this asset
```

<a id="sym-1273064"></a>

## FDataflowVariableOverrides::OverrideVariableInt64Array

Source/Runtime/Dataflow/Engine/Public/Dataflow/DataflowInstance.h, строка 100 · prototype

```
bool FDataflowVariableOverrides::OverrideVariableInt64Array(FName VariableName,const TArray<int64> & Values)
```

[Разбор связанной реализации](symbols-1273.md#sym-1272528)

Комментарий исходника

```
override a dataflow integer array variable for this asset
```

<a id="sym-1273065"></a>

## FDataflowVariableOverrides::OverrideVariableFloat

Source/Runtime/Dataflow/Engine/Public/Dataflow/DataflowInstance.h, строка 103 · prototype

```
bool FDataflowVariableOverrides::OverrideVariableFloat(FName VariableName,float Value)
```

[Разбор связанной реализации](symbols-1273.md#sym-1272530)

Комментарий исходника

```
override a dataflow float variable for this asset
```

<a id="sym-1273066"></a>

## FDataflowVariableOverrides::OverrideVariableFloatArray

Source/Runtime/Dataflow/Engine/Public/Dataflow/DataflowInstance.h, строка 106 · prototype

```
bool FDataflowVariableOverrides::OverrideVariableFloatArray(FName VariableName,const TArray<float> & Values)
```

[Разбор связанной реализации](symbols-1273.md#sym-1272531)

Комментарий исходника

```
override a dataflow float array variable for this asset
```

<a id="sym-1273067"></a>

## FDataflowVariableOverrides::OverrideVariableObject

Source/Runtime/Dataflow/Engine/Public/Dataflow/DataflowInstance.h, строка 109 · prototype

```
bool FDataflowVariableOverrides::OverrideVariableObject(FName VariableName,const UObject * Value)
```

[Разбор связанной реализации](symbols-1273.md#sym-1272533)

Комментарий исходника

```
override a dataflow UObject variable for this asset
```

<a id="sym-1273068"></a>

## FDataflowVariableOverrides::OverrideVariableObjectArray

Source/Runtime/Dataflow/Engine/Public/Dataflow/DataflowInstance.h, строка 112 · prototype

```
bool FDataflowVariableOverrides::OverrideVariableObjectArray(FName VariableName,const TArray<TObjectPtr<UObject>> & Values)
```

[Разбор связанной реализации](symbols-1273.md#sym-1272534)

Комментарий исходника

```
override a dataflow UObject array variable for this asset
```

<a id="sym-1273069"></a>

## FDataflowVariableOverrides::OverrideVariableObjectArray

Source/Runtime/Dataflow/Engine/Public/Dataflow/DataflowInstance.h, строка 115 · prototype

```
bool FDataflowVariableOverrides::OverrideVariableObjectArray(FName VariableName,const TArray<UObject * > & Values)
```

[Разбор связанной реализации](symbols-1273.md#sym-1272536)

Комментарий исходника

```
override a dataflow UObject array variable for this asset
```

<a id="sym-1273070"></a>

## FDataflowVariableOverrides::OverrideVariableName

Source/Runtime/Dataflow/Engine/Public/Dataflow/DataflowInstance.h, строка 118 · prototype

```
bool FDataflowVariableOverrides::OverrideVariableName(FName VariableName,FName Value)
```

[Разбор связанной реализации](symbols-1273.md#sym-1272538)

Комментарий исходника

```
override a dataflow FName variable for this asset
```

<a id="sym-1273071"></a>

## FDataflowVariableOverrides::OverrideVariableName

Source/Runtime/Dataflow/Engine/Public/Dataflow/DataflowInstance.h, строка 121 · prototype

```
bool FDataflowVariableOverrides::OverrideVariableName(FName VariableName,const TArray<FName> & Values)
```

[Разбор связанной реализации](symbols-1273.md#sym-1272539)

Комментарий исходника

```
override a dataflow FName variable for this asset
```

<a id="sym-1273072"></a>

## FDataflowVariableOverrides::OverrideVariableString

Source/Runtime/Dataflow/Engine/Public/Dataflow/DataflowInstance.h, строка 124 · prototype

```
bool FDataflowVariableOverrides::OverrideVariableString(FName VariableName,FString Value)
```

[Разбор связанной реализации](symbols-1273.md#sym-1272541)

Комментарий исходника

```
override a dataflow String variable for this asset
```

<a id="sym-1273073"></a>

## FDataflowVariableOverrides::OverrideVariableString

Source/Runtime/Dataflow/Engine/Public/Dataflow/DataflowInstance.h, строка 127 · prototype

```
bool FDataflowVariableOverrides::OverrideVariableString(FName VariableName,const TArray<FString> & Values)
```

[Разбор связанной реализации](symbols-1273.md#sym-1272542)

Комментарий исходника

```
override a dataflow String variable for this asset
```

<a id="sym-1273074"></a>

## FDataflowVariableOverrides::OverrideVariableStruct

Source/Runtime/Dataflow/Engine/Public/Dataflow/DataflowInstance.h, строка 130 · function

```
bool FDataflowVariableOverrides::OverrideVariableStruct(FName VariableName,const T & Value)
```

AST · строки 130–141

```
132 Если (const FPropertyBagPropertyDesc* Desc = Variables.FindPropertyDescByName(VariableName))
134   Если (Variables.SetValueStruct(VariableName, Value) == EPropertyBagResult::Success)
136     Вызывает OverriddenVariableGuids.AddUnique(Desc->ID)
137     Возвращает true
140 Возвращает false
```

<a id="sym-1273075"></a>

## FDataflowVariableOverrides::OverrideVariableStructArray

Source/Runtime/Dataflow/Engine/Public/Dataflow/DataflowInstance.h, строка 144 · function

```
bool FDataflowVariableOverrides::OverrideVariableStructArray(FName VariableName,const TArray<T> & Values)
```

AST · строки 144–154

```
146 Объявляет — using namespace UE::Dataflow::InstanceUtils::Private;
148 Объявляет — auto WriteStructValue = [](FPropertyBagArrayRef& ArrayRef, int32 Idx, const T& Value) { return ArrayRef.SetValueStruct(Idx, Value); };
153 Возвращает OverrideVariableArrayAndNotify(Variables, VariableName, Values, WriteStructValue)
```

<a id="sym-1273076"></a>

## FDataflowVariableOverrides::OverrideVariableStructArray::__anon27b8ecea0102

Source/Runtime/Dataflow/Engine/Public/Dataflow/DataflowInstance.h, строка 149 · function

```
FDataflowVariableOverrides::OverrideVariableStructArray::__anon27b8ecea0102(FPropertyBagArrayRef& ArrayRef, int32 Idx, const T& Value)
```

Лямбда AST · строки 149–151

```
148 Захват лямбды — []
150 Возвращает ArrayRef.SetValueStruct(Idx, Value)
```

<a id="sym-1273077"></a>

## FDataflowVariableOverrides::OnOwnerPostEditChangeProperty

Source/Runtime/Dataflow/Engine/Public/Dataflow/DataflowInstance.h, строка 158 · prototype

```
void FDataflowVariableOverrides::OnOwnerPostEditChangeProperty(struct FPropertyChangedEvent & PropertyChangedEvent)
```

[Разбор связанной реализации](symbols-1273.md#sym-1272556)

<a id="sym-1273078"></a>

## FDataflowVariableOverrides::OnDataflowVariablesChanged

Source/Runtime/Dataflow/Engine/Public/Dataflow/DataflowInstance.h, строка 159 · prototype

```
void FDataflowVariableOverrides::OnDataflowVariablesChanged(const UDataflow * DataflowAsset,FName VariableName)
```

[Разбор связанной реализации](symbols-1273.md#sym-1272557)

<a id="sym-1273079"></a>

## FDataflowVariableOverrides::GetDefaultVariablesFromAsset

Source/Runtime/Dataflow/Engine/Public/Dataflow/DataflowInstance.h, строка 165 · prototype

```
const FInstancedPropertyBag * FDataflowVariableOverrides::GetDefaultVariablesFromAsset() const
```

[Разбор связанной реализации](symbols-1273.md#sym-1272544)

<a id="sym-1273080"></a>

## FDataflowVariableOverrides::GetOverridenVariables

Source/Runtime/Dataflow/Engine/Public/Dataflow/DataflowInstance.h, строка 167 · prototype

```
FInstancedPropertyBag & FDataflowVariableOverrides::GetOverridenVariables()
```

[Разбор связанной реализации](symbols-1273.md#sym-1272545)

<a id="sym-1273081"></a>

## FDataflowVariableOverrides::IsVariableOverridden

Source/Runtime/Dataflow/Engine/Public/Dataflow/DataflowInstance.h, строка 170 · prototype

```
bool FDataflowVariableOverrides::IsVariableOverridden(const FGuid PropertyID) const
```

[Разбор связанной реализации](symbols-1273.md#sym-1272552)

Комментарий исходника

```
@return true if the property of specified ID is overridden.
```

<a id="sym-1273082"></a>

## FDataflowVariableOverrides::SetVariableOverridden

Source/Runtime/Dataflow/Engine/Public/Dataflow/DataflowInstance.h, строка 173 · prototype

```
void FDataflowVariableOverrides::SetVariableOverridden(const FGuid PropertyID,const bool bIsOverridden)
```

[Разбор связанной реализации](symbols-1273.md#sym-1272554)

Комментарий исходника

```
Sets the override status of specified property by ID.
```

<a id="sym-1273083"></a>

## FDataflowVariableOverrides::RemoveOverridenVariablesNotInDataflowAsset

Source/Runtime/Dataflow/Engine/Public/Dataflow/DataflowInstance.h, строка 175 · prototype

```
void FDataflowVariableOverrides::RemoveOverridenVariablesNotInDataflowAsset()
```

[Разбор связанной реализации](symbols-1273.md#sym-1272548)

<a id="sym-1273084"></a>

## FDataflowVariableOverrides::SetVariableOverrideAndNotify

Source/Runtime/Dataflow/Engine/Public/Dataflow/DataflowInstance.h, строка 178 · prototype

```
void FDataflowVariableOverrides::SetVariableOverrideAndNotify(const FGuid & PropertyID,bool bOverrideState)
```

[Разбор связанной реализации](symbols-1273.md#sym-1272521)

<a id="sym-1273085"></a>

## FDataflowVariableOverrides::OverrideVariableArrayAndNotify

Source/Runtime/Dataflow/Engine/Public/Dataflow/DataflowInstance.h, строка 181 · function

```
bool FDataflowVariableOverrides::OverrideVariableArrayAndNotify(FInstancedPropertyBag & InVariables,FName InVariableName,const TArray<T> & InValues,const TWriteElementFunction & InWriteElementFunction)
```

AST · строки 181–190

```
183 Объявляет — FGuid PropertyGuid;
184 Объявляет — const bool bSuccess = UE::Dataflow::InstanceUtils::Private::OverrideVariableArray(InVariables, InVariableName, InValues, InWriteElementFunction, PropertyGuid);
185 Если (bSuccess)
187   Вызывает SetVariableOverrideAndNotify(PropertyGuid, true)
189 Возвращает bSuccess
```

<a id="sym-1273086"></a>

## FDataflowInstance::GENERATED_USTRUCT_BODY

Source/Runtime/Dataflow/Engine/Public/Dataflow/DataflowInstance.h, строка 211 · prototype

```
FDataflowInstance::GENERATED_USTRUCT_BODY()
```

[Одноимённые определения макроса](macros.md#macro-576)

<a id="sym-1273087"></a>

## FDataflowInstance::FDataflowInstance

Source/Runtime/Dataflow/Engine/Public/Dataflow/DataflowInstance.h, строка 213 · prototype

```
FDataflowInstance::FDataflowInstance(UObject * InOwner=nullptr,UDataflow * InDataflowAsset=nullptr,FName InTerminalNodeName=NAME_None)
```

[Разбор связанной реализации](symbols-1273.md#sym-1272558)

<a id="sym-1273088"></a>

## FDataflowInstance::operator =

Source/Runtime/Dataflow/Engine/Public/Dataflow/DataflowInstance.h, строка 214 · prototype

```
FDataflowInstance & FDataflowInstance::operator =(const FDataflowInstance & Other)
```

[Разбор связанной реализации](symbols-1273.md#sym-1272559)

<a id="sym-1273089"></a>

## FDataflowInstance::FDataflowInstance

Source/Runtime/Dataflow/Engine/Public/Dataflow/DataflowInstance.h, строка 219 · prototype

```
FDataflowInstance::FDataflowInstance(const FDataflowInstance & Other)
```

Явное объявление · строки 219–219

```
Функция явно удалена (= delete). Использование выбранной перегрузки недопустимо.
```

<a id="sym-1273090"></a>

## FDataflowInstance::FDataflowInstance

Source/Runtime/Dataflow/Engine/Public/Dataflow/DataflowInstance.h, строка 220 · prototype

```
FDataflowInstance::FDataflowInstance(FDataflowInstance && Other)
```

Явное объявление · строки 220–220

```
Функция явно удалена (= delete). Использование выбранной перегрузки недопустимо.
```

<a id="sym-1273091"></a>

## FDataflowInstance::~FDataflowInstance

Source/Runtime/Dataflow/Engine/Public/Dataflow/DataflowInstance.h, строка 222 · prototype

```
FDataflowInstance::~FDataflowInstance()
```

[Разбор связанной реализации](symbols-1273.md#sym-1272560)

<a id="sym-1273092"></a>

## FDataflowInstance::SetDataflowAsset

Source/Runtime/Dataflow/Engine/Public/Dataflow/DataflowInstance.h, строка 225 · prototype

```
void FDataflowInstance::SetDataflowAsset(UDataflow * DataflowAsset)
```

[Разбор связанной реализации](symbols-1273.md#sym-1272570)

<a id="sym-1273093"></a>

## FDataflowInstance::GetDataflowAsset

Source/Runtime/Dataflow/Engine/Public/Dataflow/DataflowInstance.h, строка 227 · prototype

```
UDataflow * FDataflowInstance::GetDataflowAsset() const
```

[Разбор связанной реализации](symbols-1273.md#sym-1272571)

<a id="sym-1273094"></a>

## FDataflowInstance::SetDataflowTerminal

Source/Runtime/Dataflow/Engine/Public/Dataflow/DataflowInstance.h, строка 229 · prototype

```
void FDataflowInstance::SetDataflowTerminal(FName TerminalNodeName)
```

[Разбор связанной реализации](symbols-1273.md#sym-1272572)

<a id="sym-1273095"></a>

## FDataflowInstance::GetDataflowTerminal

Source/Runtime/Dataflow/Engine/Public/Dataflow/DataflowInstance.h, строка 231 · prototype

```
FName FDataflowInstance::GetDataflowTerminal() const
```

[Разбор связанной реализации](symbols-1273.md#sym-1272573)

<a id="sym-1273096"></a>

## FDataflowInstance::GetVariables

Source/Runtime/Dataflow/Engine/Public/Dataflow/DataflowInstance.h, строка 233 · prototype

```
const FInstancedPropertyBag & FDataflowInstance::GetVariables() const
```

[Разбор связанной реализации](symbols-1273.md#sym-1272574)

<a id="sym-1273097"></a>

## FDataflowInstance::GetVariables

Source/Runtime/Dataflow/Engine/Public/Dataflow/DataflowInstance.h, строка 235 · prototype

```
FInstancedPropertyBag & FDataflowInstance::GetVariables()
```

[Разбор связанной реализации](symbols-1273.md#sym-1272575)

<a id="sym-1273098"></a>

## FDataflowInstance::GetDataflowTerminalPropertyName

Source/Runtime/Dataflow/Engine/Public/Dataflow/DataflowInstance.h, строка 238 · prototype

```
FName FDataflowInstance::GetDataflowTerminalPropertyName()
```

[Разбор связанной реализации](symbols-1273.md#sym-1272567)

Комментарий исходника

```
Get the dataflow terminal member property name
```

<a id="sym-1273099"></a>

## FDataflowInstance::GetDataflowAssetPropertyName

Source/Runtime/Dataflow/Engine/Public/Dataflow/DataflowInstance.h, строка 241 · prototype

```
FName FDataflowInstance::GetDataflowAssetPropertyName()
```

[Разбор связанной реализации](symbols-1273.md#sym-1272568)

Комментарий исходника

```
Get the dataflow asset member property name
```

<a id="sym-1273100"></a>

## FDataflowInstance::GetVariableOverridesPropertyName

Source/Runtime/Dataflow/Engine/Public/Dataflow/DataflowInstance.h, строка 244 · prototype

```
FName FDataflowInstance::GetVariableOverridesPropertyName()
```

[Разбор связанной реализации](symbols-1273.md#sym-1272569)

Комментарий исходника

```
Get the variable overrides member property name
```

<a id="sym-1273101"></a>

## FDataflowInstance::GetVariableOverrides

Source/Runtime/Dataflow/Engine/Public/Dataflow/DataflowInstance.h, строка 246 · prototype

```
const FDataflowVariableOverrides & FDataflowInstance::GetVariableOverrides() const
```

[Разбор связанной реализации](symbols-1273.md#sym-1272576)

<a id="sym-1273102"></a>

## FDataflowInstance::GetVariableOverrides

Source/Runtime/Dataflow/Engine/Public/Dataflow/DataflowInstance.h, строка 248 · prototype

```
FDataflowVariableOverrides & FDataflowInstance::GetVariableOverrides()
```

[Разбор связанной реализации](symbols-1273.md#sym-1272577)

<a id="sym-1273103"></a>

## FDataflowInstance::SyncVariables

Source/Runtime/Dataflow/Engine/Public/Dataflow/DataflowInstance.h, строка 250 · prototype

```
void FDataflowInstance::SyncVariables()
```

[Разбор связанной реализации](symbols-1273.md#sym-1272578)

<a id="sym-1273104"></a>

## FDataflowInstance::GetPreviewBlueprintVariableOverrides

Source/Runtime/Dataflow/Engine/Public/Dataflow/DataflowInstance.h, строка 254 · function

```
FInstancedPropertyBag & FDataflowInstance::GetPreviewBlueprintVariableOverrides()
```

Границы Ctags · строки 254–257

```
256 Возвращает PreviewBlueprintVariableOverrides
```

<a id="sym-1273105"></a>

## FDataflowInstance::GetPreviewBlueprintVariableOverrides

Source/Runtime/Dataflow/Engine/Public/Dataflow/DataflowInstance.h, строка 259 · function

```
const FInstancedPropertyBag & FDataflowInstance::GetPreviewBlueprintVariableOverrides() const
```

Границы Ctags · строки 259–262

```
261 Возвращает PreviewBlueprintVariableOverrides
```

<a id="sym-1273106"></a>

## FDataflowInstance::UpdateOwnerAsset

Source/Runtime/Dataflow/Engine/Public/Dataflow/DataflowInstance.h, строка 269 · prototype

```
bool FDataflowInstance::UpdateOwnerAsset(bool bUpdateDependentAssets=false) const
```

[Разбор связанной реализации](symbols-1273.md#sym-1272579)

Комментарий исходника

```
Update the asset by re-evaluating the dataflow
return true if the dataflow has been properly evaluated and the asset updated
```

<a id="sym-1273107"></a>

## FDataflowInstance::PostLoad

Source/Runtime/Dataflow/Engine/Public/Dataflow/DataflowInstance.h, строка 272 · prototype

```
void FDataflowInstance::PostLoad()
```

[Разбор связанной реализации](symbols-1273.md#sym-1272561)

Комментарий исходника

```
Call as part of the PostLoad of any UObject containing a FDataflowInstance member
```

<a id="sym-1273108"></a>

## FDataflowInstance::MakeStructOnScope

Source/Runtime/Dataflow/Engine/Public/Dataflow/DataflowInstance.h, строка 275 · prototype

```
TSharedPtr<FStructOnScope> FDataflowInstance::MakeStructOnScope() const
```

[Разбор связанной реализации](symbols-1273.md#sym-1272566)

<a id="sym-1273109"></a>

## FDataflowInstance::BindEditorDelegates

Source/Runtime/Dataflow/Engine/Public/Dataflow/DataflowInstance.h, строка 303 · prototype

```
void FDataflowInstance::BindEditorDelegates()
```

[Разбор связанной реализации](symbols-1273.md#sym-1272562)

<a id="sym-1273110"></a>

## FDataflowInstance::UnbindEditorDelegates

Source/Runtime/Dataflow/Engine/Public/Dataflow/DataflowInstance.h, строка 304 · prototype

```
void FDataflowInstance::UnbindEditorDelegates()
```

[Разбор связанной реализации](symbols-1273.md#sym-1272564)

<a id="sym-1273111"></a>

## FDataflowInstance::OnOwnerPostEditChangeProperty

Source/Runtime/Dataflow/Engine/Public/Dataflow/DataflowInstance.h, строка 305 · prototype

```
void FDataflowInstance::OnOwnerPostEditChangeProperty(UObject * InObject,struct FPropertyChangedEvent & InPropertyChangedEvent)
```

[Разбор связанной реализации](symbols-1273.md#sym-1272565)

<a id="sym-1273112"></a>

## IDataflowInstanceInterface::GetDataflowInstance

Source/Runtime/Dataflow/Engine/Public/Dataflow/DataflowInstance.h, строка 329 · prototype

```
const FDataflowInstance & IDataflowInstanceInterface::GetDataflowInstance() const
```

Явное объявление · строки 329–329

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1273113"></a>

## IDataflowInstanceInterface::GetDataflowInstance

Source/Runtime/Dataflow/Engine/Public/Dataflow/DataflowInstance.h, строка 330 · prototype

```
FDataflowInstance & IDataflowInstanceInterface::GetDataflowInstance()
```

Явное объявление · строки 330–330

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1273114"></a>

## UE::Dataflow::InstanceUtils::HasValidDataflowAsset

Source/Runtime/Dataflow/Engine/Public/Dataflow/DataflowInstance.h, строка 336 · prototype

```
bool UE::Dataflow::InstanceUtils::HasValidDataflowAsset(UObject * Obj)
```

[Разбор связанной реализации](symbols-1273.md#sym-1272511)

Комментарий исходника

```
Weather or not a dataflow asset is assigned to an UObject
```

<a id="sym-1273115"></a>

## UE::Dataflow::InstanceUtils::GetDataflowAssetFromObject

Source/Runtime/Dataflow/Engine/Public/Dataflow/DataflowInstance.h, строка 339 · prototype

```
UDataflow * UE::Dataflow::InstanceUtils::GetDataflowAssetFromObject(UObject * Obj)
```

[Разбор связанной реализации](symbols-1273.md#sym-1272513)

Комментарий исходника

```
Get the Dataflow asset from a UObject if available
```

<a id="sym-1273116"></a>

## UE::Dataflow::InstanceUtils::GetDataflowAssetFromObject

Source/Runtime/Dataflow/Engine/Public/Dataflow/DataflowInstance.h, строка 342 · prototype

```
const UDataflow * UE::Dataflow::InstanceUtils::GetDataflowAssetFromObject(const UObject * Obj)
```

[Разбор связанной реализации](symbols-1273.md#sym-1272514)

Комментарий исходника

```
Get the Dataflow asset from a UObject if available (const version)
```

<a id="sym-1273117"></a>

## UE::Dataflow::InstanceUtils::GetDataflowInterfaceFromObject

Source/Runtime/Dataflow/Engine/Public/Dataflow/DataflowInstance.h, строка 345 · prototype

```
IDataflowInstanceInterface * UE::Dataflow::InstanceUtils::GetDataflowInterfaceFromObject(UObject * Obj)
```

[Разбор связанной реализации](symbols-1273.md#sym-1272509)

Комментарий исходника

```
Get the Dataflow instance interface from a UObject
```

<a id="sym-1273118"></a>

## UE::Dataflow::InstanceUtils::GetDataflowAttachmentFromObject

Source/Runtime/Dataflow/Engine/Public/Dataflow/DataflowInstance.h, строка 348 · prototype

```
UDataflowAttachment * UE::Dataflow::InstanceUtils::GetDataflowAttachmentFromObject(const UObject * Obj)
```

[Разбор связанной реализации](symbols-1273.md#sym-1272508)

Комментарий исходника

```
Get the Dataflow attachment from a UObject
```

<a id="sym-1273119"></a>

## UE::Dataflow::InstanceUtils::GetDataflowInterfaceFromObject

Source/Runtime/Dataflow/Engine/Public/Dataflow/DataflowInstance.h, строка 351 · prototype

```
const IDataflowInstanceInterface * UE::Dataflow::InstanceUtils::GetDataflowInterfaceFromObject(const UObject * Obj)
```

[Разбор связанной реализации](symbols-1273.md#sym-1272510)

Комментарий исходника

```
Get the Dataflow instance interface from a const UObject
```

<a id="sym-1273120"></a>

## UE::Dataflow::InstanceUtils::SetDataflowAssetOnObject

Source/Runtime/Dataflow/Engine/Public/Dataflow/DataflowInstance.h, строка 358 · prototype

```
bool UE::Dataflow::InstanceUtils::SetDataflowAssetOnObject(UDataflow * DataflowAsset,UObject * Obj)
```

[Разбор связанной реализации](symbols-1273.md#sym-1272515)

Комментарий исходника

```
Set a Dataflow asset/object on a specific object
The object type must be compatible with dataflow
Returns true if the dataflow object was set successfuly
```

<a id="sym-1273121"></a>

## UE::Dataflow::InstanceUtils::GetTerminalNodeNameFromObject

Source/Runtime/Dataflow/Engine/Public/Dataflow/DataflowInstance.h, строка 361 · prototype

```
FName UE::Dataflow::InstanceUtils::GetTerminalNodeNameFromObject(UObject * Obj)
```

[Разбор связанной реализации](symbols-1273.md#sym-1272516)

Комментарий исходника

```
Get the terminal node name from a UObject if available
```

<a id="sym-1273122"></a>

## UE::Dataflow::InstanceUtils::GetTerminalNodeNames

Source/Runtime/Dataflow/Engine/Public/Dataflow/DataflowInstance.h, строка 364 · prototype

```
TArray<FName> UE::Dataflow::InstanceUtils::GetTerminalNodeNames(const UDataflow * DataflowAsset)
```

[Разбор связанной реализации](symbols-1273.md#sym-1272517)

Комментарий исходника

```
get the list of terminal node names for a specific data flow asset
```

<a id="sym-1273123"></a>

## UE::Dataflow::InstanceUtils::GetAssetRegistryTags

Source/Runtime/Dataflow/Engine/Public/Dataflow/DataflowInstance.h, строка 367 · prototype

```
void UE::Dataflow::InstanceUtils::GetAssetRegistryTags(const UObject * BoundAsset,FAssetRegistryTagsContext & Context)
```

[Разбор связанной реализации](symbols-1273.md#sym-1272518)

Комментарий исходника

```
Register tags for an asset using Dataflow
```

<a id="sym-1273124"></a>

## UDataflowMesh::GetDynamicMesh

Source/Runtime/Dataflow/Engine/Public/Dataflow/DataflowMesh.h, строка 23 · prototype

```
UE_API const UE::Geometry::FDynamicMesh3 * UDataflowMesh::GetDynamicMesh() const
```

[Разбор связанной реализации](symbols-1273.md#sym-1272581)

<a id="sym-1273125"></a>

## UDataflowMesh::GetDynamicMeshRef

Source/Runtime/Dataflow/Engine/Public/Dataflow/DataflowMesh.h, строка 24 · prototype

```
UE_API const UE::Geometry::FDynamicMesh3 & UDataflowMesh::GetDynamicMeshRef() const
```

[Разбор связанной реализации](symbols-1273.md#sym-1272582)

<a id="sym-1273126"></a>

## UDataflowMesh::GetMaterials

Source/Runtime/Dataflow/Engine/Public/Dataflow/DataflowMesh.h, строка 26 · prototype

```
UE_API const TArray<TObjectPtr<UMaterialInterface>> & UDataflowMesh::GetMaterials() const
```

[Разбор связанной реализации](symbols-1273.md#sym-1272583)

<a id="sym-1273127"></a>

## UDataflowMesh::SetDynamicMesh

Source/Runtime/Dataflow/Engine/Public/Dataflow/DataflowMesh.h, строка 29 · function

```
void UDataflowMesh::SetDynamicMesh(MeshType && InMesh)
```

AST · строки 29–39

```
31 Если (!DynamicMesh)
33   Записывает в DynamicMesh значение MakeUnique<UE::Geometry::FDynamicMesh3>(Forward<MeshType>(InMesh))
35 Иначе
37   Записывает в *DynamicMesh значение Forward<MeshType>(InMesh)
```

<a id="sym-1273128"></a>

## UDataflowMesh::SetMaterials

Source/Runtime/Dataflow/Engine/Public/Dataflow/DataflowMesh.h, строка 42 · function

```
void UDataflowMesh::SetMaterials(MaterialArrayType && InMaterials)
```

AST · строки 42–45

```
44 Записывает в Materials значение Forward<MaterialArrayType>(InMaterials)
```

<a id="sym-1273129"></a>

## UDataflowMesh::AddMaterials

Source/Runtime/Dataflow/Engine/Public/Dataflow/DataflowMesh.h, строка 48 · function

```
void UDataflowMesh::AddMaterials(MaterialArrayType && InMaterials)
```

AST · строки 48–51

```
50 Вызывает Materials.Append(Forward<MaterialArrayType>(InMaterials))
```

<a id="sym-1273130"></a>

## UDataflowMesh::Serialize

Source/Runtime/Dataflow/Engine/Public/Dataflow/DataflowMesh.h, строка 60 · prototype

```
UE_API void UDataflowMesh::Serialize(FArchive & Archive)
```

[Разбор связанной реализации](symbols-1273.md#sym-1272584)

<a id="sym-1273131"></a>

## FDataflowAssetDelegates::DECLARE_MULTICAST_DELEGATE_TwoParams

Source/Runtime/Dataflow/Engine/Public/Dataflow/DataflowObject.h, строка 49 · prototype

```
FDataflowAssetDelegates::DECLARE_MULTICAST_DELEGATE_TwoParams(FOnVariablesChanged,const UDataflow *,FName)
```

Явное объявление · строки 49–49

```
Объявляет многоадресный делегат. Аргументы объявления — (FOnVariablesChanged,const UDataflow *,FName). Вызов макроса создаёт тип; выполнение привязанных обработчиков происходит при обращении к экземпляру делегата.
Source/Runtime/Core/Public/Delegates/DelegateCombinations.h:58  UE_PRIVATE_DECLARE_MULTICAST_DELEGATE(DelegateName, void(Param1Type, Param2Type))
```

<a id="sym-1273132"></a>

## FDataflowAssetDelegates::DECLARE_MULTICAST_DELEGATE_ThreeParams

Source/Runtime/Dataflow/Engine/Public/Dataflow/DataflowObject.h, строка 52 · prototype

```
FDataflowAssetDelegates::DECLARE_MULTICAST_DELEGATE_ThreeParams(FOnVariablesOverrideStateChanged,const UDataflow *,FName,bool)
```

Явное объявление · строки 52–52

```
Объявляет многоадресный делегат. Аргументы объявления — (FOnVariablesOverrideStateChanged,const UDataflow *,FName,bool). Вызов макроса создаёт тип; выполнение привязанных обработчиков происходит при обращении к экземпляру делегата.
Source/Runtime/Core/Public/Delegates/DelegateCombinations.h:67  UE_PRIVATE_DECLARE_MULTICAST_DELEGATE(DelegateName, void(Param1Type, Param2Type, Param3Type))
```

<a id="sym-1273133"></a>

## FDataflowAssetDelegates::DECLARE_MULTICAST_DELEGATE_ThreeParams

Source/Runtime/Dataflow/Engine/Public/Dataflow/DataflowObject.h, строка 56 · prototype

```
FDataflowAssetDelegates::DECLARE_MULTICAST_DELEGATE_ThreeParams(FOnSubGraphsChanged,const UDataflow *,const FGuid &,UE::Dataflow::ESubGraphChangedReason)
```

Явное объявление · строки 56–56

```
Объявляет многоадресный делегат. Аргументы объявления — (FOnSubGraphsChanged,const UDataflow *,const FGuid &,UE::Dataflow::ESubGraphChangedReason). Вызов макроса создаёт тип; выполнение привязанных обработчиков происходит при обращении к экземпляру делегата.
Source/Runtime/Core/Public/Delegates/DelegateCombinations.h:67  UE_PRIVATE_DECLARE_MULTICAST_DELEGATE(DelegateName, void(Param1Type, Param2Type, Param3Type))
```

<a id="sym-1273134"></a>

## FDataflowAssetDelegates::DECLARE_MULTICAST_DELEGATE_TwoParams

Source/Runtime/Dataflow/Engine/Public/Dataflow/DataflowObject.h, строка 59 · prototype

```
FDataflowAssetDelegates::DECLARE_MULTICAST_DELEGATE_TwoParams(FOnNodeInvalidated,UDataflow &,FDataflowNode &)
```

Явное объявление · строки 59–59

```
Объявляет многоадресный делегат. Аргументы объявления — (FOnNodeInvalidated,UDataflow &,FDataflowNode &). Вызов макроса создаёт тип; выполнение привязанных обработчиков происходит при обращении к экземпляру делегата.
Source/Runtime/Core/Public/Delegates/DelegateCombinations.h:58  UE_PRIVATE_DECLARE_MULTICAST_DELEGATE(DelegateName, void(Param1Type, Param2Type))
```

<a id="sym-1273135"></a>

## FDataflowAssetDelegates::DECLARE_MULTICAST_DELEGATE_OneParam

Source/Runtime/Dataflow/Engine/Public/Dataflow/DataflowObject.h, строка 63 · prototype

```
FDataflowAssetDelegates::DECLARE_MULTICAST_DELEGATE_OneParam(FOnDataflowPostEditUndo,UDataflow &)
```

Явное объявление · строки 63–63

```
Объявляет многоадресный делегат. Аргументы объявления — (FOnDataflowPostEditUndo,UDataflow &). Вызов макроса создаёт тип; выполнение привязанных обработчиков происходит при обращении к экземпляру делегата.
Source/Runtime/Core/Public/Delegates/DelegateCombinations.h:49  UE_PRIVATE_DECLARE_MULTICAST_DELEGATE(DelegateName, void(Param1Type))
```

<a id="sym-1273136"></a>

## FDataflowAssetEdit::FDataflowAssetEdit

Source/Runtime/Dataflow/Engine/Public/Dataflow/DataflowObject.h, строка 84 · prototype

```
FDataflowAssetEdit::FDataflowAssetEdit(UDataflow * InAsset,FPostEditFunctionCallback InCallable)
```

[Разбор связанной реализации](symbols-1273.md#sym-1272589)

Комментарий исходника

```
@param UDataflow				The "FAsset" to edit
```

<a id="sym-1273137"></a>

## FDataflowAssetEdit::~FDataflowAssetEdit

Source/Runtime/Dataflow/Engine/Public/Dataflow/DataflowObject.h, строка 85 · prototype

```
FDataflowAssetEdit::~FDataflowAssetEdit()
```

[Разбор связанной реализации](symbols-1273.md#sym-1272590)

<a id="sym-1273138"></a>

## FDataflowAssetEdit::GetGraph

Source/Runtime/Dataflow/Engine/Public/Dataflow/DataflowObject.h, строка 87 · prototype

```
UE::Dataflow::FGraph * FDataflowAssetEdit::GetGraph()
```

[Разбор связанной реализации](symbols-1273.md#sym-1272591)

<a id="sym-1273139"></a>

## UDataflow::PostEditCallback

Source/Runtime/Dataflow/Engine/Public/Dataflow/DataflowObject.h, строка 120 · prototype

```
void UDataflow::PostEditCallback()
```

[Разбор связанной реализации](symbols-1273.md#sym-1272595)

<a id="sym-1273140"></a>

## UDataflow::UDataflow

Source/Runtime/Dataflow/Engine/Public/Dataflow/DataflowObject.h, строка 123 · prototype

```
UDataflow::UDataflow(const FObjectInitializer & ObjectInitializer=FObjectInitializer::Get ())
```

[Разбор связанной реализации](symbols-1273.md#sym-1272592)

<a id="sym-1273141"></a>

## UDataflow::EvaluateTerminalNodeByName

Source/Runtime/Dataflow/Engine/Public/Dataflow/DataflowObject.h, строка 129 · prototype

```
void UDataflow::EvaluateTerminalNodeByName(FName NodeName,UObject * Asset)
```

[Разбор связанной реализации](symbols-1273.md#sym-1272594)

Комментарий исходника

```
Find all the node of a speific type and evaluate them using a specific UObject
```

<a id="sym-1273142"></a>

## UDataflow::IsEditorOnly

Source/Runtime/Dataflow/Engine/Public/Dataflow/DataflowObject.h, строка 131 · function

```
bool UDataflow::IsEditorOnly() const
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 131–131

```
131 Возвращает true
```

<a id="sym-1273143"></a>

## UDataflow::BeginDestroy

Source/Runtime/Dataflow/Engine/Public/Dataflow/DataflowObject.h, строка 137 · prototype

```
void UDataflow::BeginDestroy()
```

[Разбор связанной реализации](symbols-1273.md#sym-1272593)

Комментарий исходника

```
~ Begin UObject interface
```

<a id="sym-1273144"></a>

## UDataflow::OnBeginDestroy

Source/Runtime/Dataflow/Engine/Public/Dataflow/DataflowObject.h, строка 141 · function

```
FMeshDeformerBeginDestroyEvent & UDataflow::OnBeginDestroy()
```

Границы Ctags · строки 141–141

```
141 Возвращает BeginDestroyEvent
```

<a id="sym-1273145"></a>

## UDataflow::GetDataflowGraph

Source/Runtime/Dataflow/Engine/Public/Dataflow/DataflowObject.h, строка 145 · function

```
TSharedPtr<UE::Dataflow::FGraph> UDataflow::GetDataflowGraph() const
```

AST · строки 145–145

```
145 Возвращает Dataflow
```

<a id="sym-1273146"></a>

## UDataflow::AddReferencedObjects

Source/Runtime/Dataflow/Engine/Public/Dataflow/DataflowObject.h, строка 182 · prototype

```
void UDataflow::AddReferencedObjects(UObject * InThis,FReferenceCollector & Collector)
```

[Разбор связанной реализации](symbols-1273.md#sym-1272596)

Комментарий исходника

```
UObject Interface
```

<a id="sym-1273147"></a>

## UDataflow::CanEditChange

Source/Runtime/Dataflow/Engine/Public/Dataflow/DataflowObject.h, строка 185 · prototype

```
bool UDataflow::CanEditChange(const FProperty * InProperty) const
```

[Разбор связанной реализации](symbols-1273.md#sym-1272622)

<a id="sym-1273148"></a>

## UDataflow::PostEditChangeProperty

Source/Runtime/Dataflow/Engine/Public/Dataflow/DataflowObject.h, строка 186 · prototype

```
void UDataflow::PostEditChangeProperty(struct FPropertyChangedEvent & PropertyChangedEvent)
```

[Разбор связанной реализации](symbols-1273.md#sym-1272597)

<a id="sym-1273149"></a>

## UDataflow::PostEditUndo

Source/Runtime/Dataflow/Engine/Public/Dataflow/DataflowObject.h, строка 187 · prototype

```
void UDataflow::PostEditUndo()
```

[Разбор связанной реализации](symbols-1273.md#sym-1272598)

<a id="sym-1273150"></a>

## UDataflow::PostLoad

Source/Runtime/Dataflow/Engine/Public/Dataflow/DataflowObject.h, строка 189 · prototype

```
void UDataflow::PostLoad()
```

[Разбор связанной реализации](symbols-1273.md#sym-1272599)

<a id="sym-1273151"></a>

## UDataflow::Serialize

Source/Runtime/Dataflow/Engine/Public/Dataflow/DataflowObject.h, строка 192 · prototype

```
void UDataflow::Serialize(FArchive & Ar)
```

[Разбор связанной реализации](symbols-1273.md#sym-1272605)

<a id="sym-1273152"></a>

## UDataflow::GetDataflow

Source/Runtime/Dataflow/Engine/Public/Dataflow/DataflowObject.h, строка 195 · function

```
TSharedPtr<const UE::Dataflow::FGraph,ESPMode::ThreadSafe> UDataflow::GetDataflow() const
```

AST · строки 195–195

```
195 Возвращает Dataflow
```

<a id="sym-1273153"></a>

## UDataflow::GetDataflow

Source/Runtime/Dataflow/Engine/Public/Dataflow/DataflowObject.h, строка 196 · function

```
TSharedPtr<UE::Dataflow::FGraph,ESPMode::ThreadSafe> UDataflow::GetDataflow()
```

AST · строки 196–196

```
196 Возвращает Dataflow
```

<a id="sym-1273154"></a>

## UDataflow::EditDataflow

Source/Runtime/Dataflow/Engine/Public/Dataflow/DataflowObject.h, строка 199 · function

```
FDataflowAssetEdit UDataflow::EditDataflow() const
```

AST · строки 199–203

```
201 Объявляет — UDataflow* ThisNC = const_cast<UDataflow*>(this);
202 Возвращает FDataflowAssetEdit(ThisNC, [ThisNC]() {ThisNC->PostEditCallback(); })
```

<a id="sym-1273155"></a>

## UDataflow::EditDataflow::__anon0d29a40c0102

Source/Runtime/Dataflow/Engine/Public/Dataflow/DataflowObject.h, строка 202 · function

```
UDataflow::EditDataflow::__anon0d29a40c0102()
```

Лямбда AST · строки 202–202

```
202 Захват лямбды — [ThisNC]
202 Вызывает ThisNC->PostEditCallback()
```

<a id="sym-1273156"></a>

## UDataflow::FindEdNodeByDataflowNodeGuid

Source/Runtime/Dataflow/Engine/Public/Dataflow/DataflowObject.h, строка 205 · prototype

```
TObjectPtr<const UDataflowEdNode> UDataflow::FindEdNodeByDataflowNodeGuid(const FGuid & Guid) const
```

[Разбор связанной реализации](symbols-1273.md#sym-1272606)

<a id="sym-1273157"></a>

## UDataflow::FindEdNodeByDataflowNodeGuid

Source/Runtime/Dataflow/Engine/Public/Dataflow/DataflowObject.h, строка 206 · prototype

```
TObjectPtr<UDataflowEdNode> UDataflow::FindEdNodeByDataflowNodeGuid(const FGuid & Guid)
```

[Разбор связанной реализации](symbols-1273.md#sym-1272608)

<a id="sym-1273158"></a>

## UDataflow::AddRenderTarget

Source/Runtime/Dataflow/Engine/Public/Dataflow/DataflowObject.h, строка 211 · prototype

```
void UDataflow::AddRenderTarget(TObjectPtr<const UDataflowEdNode>)
```

[Разбор связанной реализации](symbols-1273.md#sym-1272601)

Комментарий исходника

```

Render Targets
```

<a id="sym-1273159"></a>

## UDataflow::RemoveRenderTarget

Source/Runtime/Dataflow/Engine/Public/Dataflow/DataflowObject.h, строка 212 · prototype

```
void UDataflow::RemoveRenderTarget(TObjectPtr<const UDataflowEdNode>)
```

[Разбор связанной реализации](symbols-1273.md#sym-1272602)

<a id="sym-1273160"></a>

## UDataflow::GetRenderTargets

Source/Runtime/Dataflow/Engine/Public/Dataflow/DataflowObject.h, строка 213 · function

```
const TArray<TObjectPtr<const UDataflowEdNode>> & UDataflow::GetRenderTargets() const
```

Границы Ctags · строки 213–213

```
213 Возвращает RenderTargets
```

<a id="sym-1273161"></a>

## UDataflow::AddWireframeRenderTarget

Source/Runtime/Dataflow/Engine/Public/Dataflow/DataflowObject.h, строка 215 · prototype

```
void UDataflow::AddWireframeRenderTarget(TObjectPtr<const UDataflowEdNode>)
```

[Разбор связанной реализации](symbols-1273.md#sym-1272603)

<a id="sym-1273162"></a>

## UDataflow::RemoveWireframeRenderTarget

Source/Runtime/Dataflow/Engine/Public/Dataflow/DataflowObject.h, строка 216 · prototype

```
void UDataflow::RemoveWireframeRenderTarget(TObjectPtr<const UDataflowEdNode>)
```

[Разбор связанной реализации](symbols-1273.md#sym-1272604)

<a id="sym-1273163"></a>

## UDataflow::GetWireframeRenderTargets

Source/Runtime/Dataflow/Engine/Public/Dataflow/DataflowObject.h, строка 217 · function

```
const TArray<TObjectPtr<const UDataflowEdNode>> & UDataflow::GetWireframeRenderTargets() const
```

Границы Ctags · строки 217–217

```
217 Возвращает WireframeRenderTargets
```

<a id="sym-1273164"></a>

## UDataflow::GetRenderingTimestamp

Source/Runtime/Dataflow/Engine/Public/Dataflow/DataflowObject.h, строка 219 · function

```
const UE::Dataflow::FTimestamp & UDataflow::GetRenderingTimestamp() const
```

Границы Ctags · строки 219–219

```
219 Возвращает LastModifiedRenderTarget
```

<a id="sym-1273165"></a>

## UDataflow::GetDataflowAssetFromEdGraph

Source/Runtime/Dataflow/Engine/Public/Dataflow/DataflowObject.h, строка 224 · prototype

```
UDataflow * UDataflow::GetDataflowAssetFromEdGraph(UEdGraph * EdGraph)
```

[Разбор связанной реализации](symbols-1273.md#sym-1272610)

Комментарий исходника

```
Find the Dataflow asset from a sepcific graph/subgraph
```

<a id="sym-1273166"></a>

## UDataflow::GetDataflowAssetFromEdGraph

Source/Runtime/Dataflow/Engine/Public/Dataflow/DataflowObject.h, строка 225 · prototype

```
const UDataflow * UDataflow::GetDataflowAssetFromEdGraph(const UEdGraph * EdGraph)
```

[Разбор связанной реализации](symbols-1273.md#sym-1272611)

<a id="sym-1273167"></a>

## UDataflow::FindSubGraphByName

Source/Runtime/Dataflow/Engine/Public/Dataflow/DataflowObject.h, строка 228 · prototype

```
const UDataflowSubGraph * UDataflow::FindSubGraphByName(FName Name) const
```

[Разбор связанной реализации](symbols-1273.md#sym-1272612)

Комментарий исходника

```
Find a SubGraph by name
```

<a id="sym-1273168"></a>

## UDataflow::FindSubGraphByName

Source/Runtime/Dataflow/Engine/Public/Dataflow/DataflowObject.h, строка 229 · prototype

```
UDataflowSubGraph * UDataflow::FindSubGraphByName(FName Name)
```

[Разбор связанной реализации](symbols-1273.md#sym-1272613)

<a id="sym-1273169"></a>

## UDataflow::FindSubGraphByGuid

Source/Runtime/Dataflow/Engine/Public/Dataflow/DataflowObject.h, строка 232 · prototype

```
const UDataflowSubGraph * UDataflow::FindSubGraphByGuid(const FGuid & SubGraphGuid) const
```

[Разбор связанной реализации](symbols-1273.md#sym-1272614)

Комментарий исходника

```
Find a SubGraph by its guid
```

<a id="sym-1273170"></a>

## UDataflow::FindSubGraphByGuid

Source/Runtime/Dataflow/Engine/Public/Dataflow/DataflowObject.h, строка 233 · prototype

```
UDataflowSubGraph * UDataflow::FindSubGraphByGuid(const FGuid & SubGraphGuid)
```

[Разбор связанной реализации](symbols-1273.md#sym-1272615)

<a id="sym-1273171"></a>

## UDataflow::AddSubGraph

Source/Runtime/Dataflow/Engine/Public/Dataflow/DataflowObject.h, строка 236 · prototype

```
void UDataflow::AddSubGraph(UDataflowSubGraph * SubGraph)
```

[Разбор связанной реализации](symbols-1273.md#sym-1272616)

Комментарий исходника

```
Add a SubGraph to the asset
```

<a id="sym-1273172"></a>

## UDataflow::RemoveSubGraph

Source/Runtime/Dataflow/Engine/Public/Dataflow/DataflowObject.h, строка 237 · prototype

```
void UDataflow::RemoveSubGraph(UDataflowSubGraph * SubGraph)
```

[Разбор связанной реализации](symbols-1273.md#sym-1272617)

<a id="sym-1273173"></a>

## UDataflow::GetSubGraphs

Source/Runtime/Dataflow/Engine/Public/Dataflow/DataflowObject.h, строка 239 · prototype

```
const TArray<TObjectPtr<UDataflowSubGraph>> & UDataflow::GetSubGraphs() const
```

[Разбор связанной реализации](symbols-1273.md#sym-1272618)

<a id="sym-1273174"></a>

## UDataflow::RefreshEdNode

Source/Runtime/Dataflow/Engine/Public/Dataflow/DataflowObject.h, строка 245 · prototype

```
void UDataflow::RefreshEdNode(TObjectPtr<UDataflowEdNode> EdNode)
```

[Разбор связанной реализации](symbols-1273.md#sym-1272620)

Комментарий исходника

```
Make sure EdNode gets refreshed from its dataflow node 
This is useful when connections are changed
```

<a id="sym-1273175"></a>

## UDataflow::RefreshEdNodeByGuid

Source/Runtime/Dataflow/Engine/Public/Dataflow/DataflowObject.h, строка 246 · prototype

```
void UDataflow::RefreshEdNodeByGuid(const FGuid NodeGuid)
```

[Разбор связанной реализации](symbols-1273.md#sym-1272619)

<a id="sym-1273176"></a>

## UDataflow::CompileGraphIfNeeded

Source/Runtime/Dataflow/Engine/Public/Dataflow/DataflowObject.h, строка 252 · prototype

```
TSharedPtr<const UE::Dataflow::FCompiledGraph> UDataflow::CompileGraphIfNeeded()
```

[Разбор связанной реализации](symbols-1273.md#sym-1272621)

Комментарий исходника

```
Compile the dataflow graph if it has not been compiled since last change to the graph 
returns a shared pointer to the compiled graph
```

<a id="sym-1273177"></a>

## UDataflow::IsPerNodeTransactionSerializationEnabled

Source/Runtime/Dataflow/Engine/Public/Dataflow/DataflowObject.h, строка 295 · function

```
bool UDataflow::IsPerNodeTransactionSerializationEnabled() const
```

AST · строки 295–295

```
295 Возвращает bEnablePerNodeTransactionSerialization
```

<a id="sym-1273178"></a>

## UE::Dataflow::Private::UpdateAssetFromTerminalNodes

Source/Runtime/Dataflow/Engine/Public/Dataflow/DataflowObjectInterface.h, строка 15 · prototype

```
void UE::Dataflow::Private::UpdateAssetFromTerminalNodes(FContext & Context,UObject * Asset,bool bUseAllTerminals)
```

Реализация для этой записи пока не установлена.

<a id="sym-1273179"></a>

## UE::Dataflow::Private::EvaluateGraphInternal

Source/Runtime/Dataflow/Engine/Public/Dataflow/DataflowObjectInterface.h, строка 16 · prototype

```
bool UE::Dataflow::Private::EvaluateGraphInternal(TSharedRef<IDataflowEvaluator> Evaluator,UObject * Owner,FOnPostEvaluationFunction OnPostEvaluation)
```

[Разбор связанной реализации](symbols-1273.md#sym-1272626)

<a id="sym-1273180"></a>

## UE::Dataflow::Private::EvaluateGraphInternal

Source/Runtime/Dataflow/Engine/Public/Dataflow/DataflowObjectInterface.h, строка 17 · prototype

```
bool UE::Dataflow::Private::EvaluateGraphInternal(TSharedRef<IDataflowEvaluator> Evaluator,UDataflow * DataflowObject,UObject * ObjectToUpdate,FOnPostEvaluationFunction OnPostEvaluation)
```

[Разбор связанной реализации](symbols-1273.md#sym-1272624)

<a id="sym-1273181"></a>

## UE::Dataflow::Private::FindBoundAsset

Source/Runtime/Dataflow/Engine/Public/Dataflow/DataflowObjectInterface.h, строка 18 · prototype

```
UObject * UE::Dataflow::Private::FindBoundAsset(UObject * Object)
```

[Разбор связанной реализации](symbols-1273.md#sym-1272627)

<a id="sym-1273182"></a>

## UE::Dataflow::TEngineContext::DATAFLOW_CONTEXT_INTERNAL

Source/Runtime/Dataflow/Engine/Public/Dataflow/DataflowObjectInterface.h, строка 25 · prototype

```
UE::Dataflow::TEngineContext::DATAFLOW_CONTEXT_INTERNAL(Base,TEngineContext)
```

[Одноимённые определения макроса](macros.md#macro-223)

<a id="sym-1273183"></a>

## UE::Dataflow::TEngineContext::TEngineContext

Source/Runtime/Dataflow/Engine/Public/Dataflow/DataflowObjectInterface.h, строка 27 · function

```
UE::Dataflow::TEngineContext::TEngineContext(const TObjectPtr<UObject> & InOwner)
```

AST · строки 27–30

```
28 Инициализирует — : Base() , Owner(InOwner)
30 Пустое тело функции.
```

<a id="sym-1273184"></a>

## UE::Dataflow::TEngineContext::GetBoundAsset

Source/Runtime/Dataflow/Engine/Public/Dataflow/DataflowObjectInterface.h, строка 38 · function

```
UObject * UE::Dataflow::TEngineContext::GetBoundAsset() const
```

Возвращает результат Private::FindBoundAsset с аргументами Owner. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 38–41

```
40 Возвращает Private::FindBoundAsset(Owner)
```

<a id="sym-1273185"></a>

## UE::Dataflow::TEngineContext::~TEngineContext

Source/Runtime/Dataflow/Engine/Public/Dataflow/DataflowObjectInterface.h, строка 43 · prototype

```
UE::Dataflow::TEngineContext::~TEngineContext()
```

Явное объявление · строки 43–43

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-1273186"></a>

## UE::Dataflow::TEngineContext::GetKeys

Source/Runtime/Dataflow/Engine/Public/Dataflow/DataflowObjectInterface.h, строка 45 · function

```
int32 UE::Dataflow::TEngineContext::GetKeys(TSet<FContextCacheKey> & InKeys) const
```

Возвращает результат Base::GetKeys с аргументами InKeys. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 45–45

```
45 Возвращает Base::GetKeys(InKeys)
```

<a id="sym-1273187"></a>

## UE::Dataflow::TEngineContext::GetBaseData

Source/Runtime/Dataflow/Engine/Public/Dataflow/DataflowObjectInterface.h, строка 47 · function

```
const TUniquePtr<FContextCacheElementBase> * UE::Dataflow::TEngineContext::GetBaseData(FContextCacheKey Key) const
```

Возвращает результат Base::GetDataImpl с аргументами Key. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 47–47

```
47 Возвращает Base::GetDataImpl(Key)
```

<a id="sym-1273188"></a>

## UE::Dataflow::TEngineContext::Serialize

Source/Runtime/Dataflow/Engine/Public/Dataflow/DataflowObjectInterface.h, строка 49 · function

```
void UE::Dataflow::TEngineContext::Serialize(FArchive & Ar)
```

Передаёт управление Base::Serialize с аргументами Ar. Сам вызов записан как отдельная инструкция.

AST · строки 49–49

```
49 Вызывает Base::Serialize(Ar)
```

<a id="sym-1273189"></a>

## UE::Dataflow::TEngineContext::EvaluateGraph

Source/Runtime/Dataflow/Engine/Public/Dataflow/DataflowObjectInterface.h, строка 57 · function

```
TSharedPtr<IDataflowEvaluator> UE::Dataflow::TEngineContext::EvaluateGraph(FOnPostEvaluationFunction OnPostEvaluation)
```

AST · строки 57–66

```
59 Объявляет — TSharedRef<IDataflowEvaluator> Evaluator = MakeShared<T>(*this);
60 Если (Private::EvaluateGraphInternal(Evaluator, Owner, OnPostEvaluation))
62   Возвращает Evaluator.ToSharedPtr()
64 Возвращает {}
```

<a id="sym-1273190"></a>

## UE::Dataflow::TEngineContext::EvaluateGraph

Source/Runtime/Dataflow/Engine/Public/Dataflow/DataflowObjectInterface.h, строка 74 · function

```
TSharedPtr<IDataflowEvaluator> UE::Dataflow::TEngineContext::EvaluateGraph(UDataflow * DataflowObject,FOnPostEvaluationFunction OnPostEvaluation)
```

AST · строки 74–82

```
76 Объявляет — TSharedRef<IDataflowEvaluator> Evaluator = MakeShared<T>(*this);
77 Если (Private::EvaluateGraphInternal(Evaluator, DataflowObject, Owner, OnPostEvaluation))
79   Возвращает Evaluator.ToSharedPtr()
81 Возвращает {}
```

<a id="sym-1273191"></a>

## UE::Dataflow::Overlay::BuildOverlayNodeInfoString

Source/Runtime/Dataflow/Engine/Public/Dataflow/DataflowOverlay.h, строка 13 · prototype

```
FString UE::Dataflow::Overlay::BuildOverlayNodeInfoString(const FDataflowNode * InNode)
```

[Разбор связанной реализации](symbols-1273.md#sym-1272628)

<a id="sym-1273192"></a>

## UE::Dataflow::Overlay::BuildOverlaySelectionEvaluateResultString

Source/Runtime/Dataflow/Engine/Public/Dataflow/DataflowOverlay.h, строка 14 · prototype

```
FString UE::Dataflow::Overlay::BuildOverlaySelectionEvaluateResultString(FDataflowSelection & InSelection)
```

[Разбор связанной реализации](symbols-1273.md#sym-1272629)

<a id="sym-1273193"></a>

## UE::Dataflow::Overlay::BuildOverlayCollectionInfoString

Source/Runtime/Dataflow/Engine/Public/Dataflow/DataflowOverlay.h, строка 15 · prototype

```
FString UE::Dataflow::Overlay::BuildOverlayCollectionInfoString(const FManagedArrayCollection & InCollection)
```

[Разбор связанной реализации](symbols-1273.md#sym-1272630)

<a id="sym-1273194"></a>

## UE::Dataflow::Overlay::BuildOverlayBoundsInfoString

Source/Runtime/Dataflow/Engine/Public/Dataflow/DataflowOverlay.h, строка 16 · prototype

```
FString UE::Dataflow::Overlay::BuildOverlayBoundsInfoString(const FManagedArrayCollection & InCollection)
```

[Разбор связанной реализации](symbols-1273.md#sym-1272631)

<a id="sym-1273195"></a>

## UE::Dataflow::Overlay::BuildOverlayMemInfoString

Source/Runtime/Dataflow/Engine/Public/Dataflow/DataflowOverlay.h, строка 17 · prototype

```
FString UE::Dataflow::Overlay::BuildOverlayMemInfoString(const FDataflowNode * InNode)
```

[Разбор связанной реализации](symbols-1273.md#sym-1272632)

<a id="sym-1273196"></a>

## UE::Dataflow::Overlay::BuildOverlayFinalString

Source/Runtime/Dataflow/Engine/Public/Dataflow/DataflowOverlay.h, строка 18 · prototype

```
FString UE::Dataflow::Overlay::BuildOverlayFinalString(const TArray<FString> & InStringArr)
```

[Разбор связанной реализации](symbols-1273.md#sym-1272633)

<a id="sym-1273197"></a>

## UDataflowSkeletalMeshAttachment::WriteDataflowContent

Source/Runtime/Dataflow/Engine/Public/Dataflow/DataflowSkeletalMeshAttachment.h, строка 16 · prototype

```
void UDataflowSkeletalMeshAttachment::WriteDataflowContent(const TObjectPtr<UDataflowBaseContent> & DataflowContent) const
```

[Разбор связанной реализации](symbols-1273.md#sym-1272634)

Комментарий исходника

```
IDataflowContentOwner
```

<a id="sym-1273198"></a>

## UDataflowSkeletalMeshAttachment::ReadDataflowContent

Source/Runtime/Dataflow/Engine/Public/Dataflow/DataflowSkeletalMeshAttachment.h, строка 17 · prototype

```
void UDataflowSkeletalMeshAttachment::ReadDataflowContent(const TObjectPtr<UDataflowBaseContent> & DataflowContent)
```

[Разбор связанной реализации](symbols-1273.md#sym-1272635)

<a id="sym-1273199"></a>

## UDataflowSkeletalMeshAttachment::CreateDataflowContent

Source/Runtime/Dataflow/Engine/Public/Dataflow/DataflowSkeletalMeshAttachment.h, строка 23 · prototype

```
TObjectPtr<UDataflowBaseContent> UDataflowSkeletalMeshAttachment::CreateDataflowContent()
```

[Разбор связанной реализации](symbols-1273.md#sym-1272636)

Комментарий исходника

```
IDataflowContentOwner
```

<a id="sym-1273200"></a>

## UDataflowSkeletalMeshAttachment::GetPreviewActorPath

Source/Runtime/Dataflow/Engine/Public/Dataflow/DataflowSkeletalMeshAttachment.h, строка 27 · prototype

```
FString UDataflowSkeletalMeshAttachment::GetPreviewActorPath() const
```

[Разбор связанной реализации](symbols-1273.md#sym-1272637)

Комментарий исходника

```
UDataflowAttachment
```

<a id="sym-1273201"></a>

## FDataflowSkeleton::GENERATED_USTRUCT_BODY

Source/Runtime/Dataflow/Engine/Public/Dataflow/DataflowSkeleton.h, строка 20 · prototype

```
FDataflowSkeleton::GENERATED_USTRUCT_BODY() const
```

[Одноимённые определения макроса](macros.md#macro-576)

<a id="sym-1273202"></a>

## FDataflowSkeleton::ModifySkeleton

Source/Runtime/Dataflow/Engine/Public/Dataflow/DataflowSkeleton.h, строка 25 · prototype

```
FReferenceSkeletonModifier FDataflowSkeleton::ModifySkeleton()
```

[Разбор связанной реализации](symbols-1273.md#sym-1272639)

<a id="sym-1273203"></a>

## FDataflowSkeleton::Empty

Source/Runtime/Dataflow/Engine/Public/Dataflow/DataflowSkeleton.h, строка 27 · prototype

```
void FDataflowSkeleton::Empty()
```

[Разбор связанной реализации](symbols-1273.md#sym-1272640)

<a id="sym-1273204"></a>

## FDataflowSkeleton::Copy

Source/Runtime/Dataflow/Engine/Public/Dataflow/DataflowSkeleton.h, строка 29 · prototype

```
void FDataflowSkeleton::Copy(const FReferenceSkeleton & ToCopy)
```

[Разбор связанной реализации](symbols-1273.md#sym-1272641)

<a id="sym-1273205"></a>

## FDataflowSkeleton::Serialize

Source/Runtime/Dataflow/Engine/Public/Dataflow/DataflowSkeleton.h, строка 31 · prototype

```
bool FDataflowSkeleton::Serialize(FArchive & Ar)
```

[Разбор связанной реализации](symbols-1273.md#sym-1272642)

<a id="sym-1273206"></a>

## FDataflowSubGraphDelegates::DECLARE_MULTICAST_DELEGATE_OneParam

Source/Runtime/Dataflow/Engine/Public/Dataflow/DataflowSubGraph.h, строка 22 · prototype

```
FDataflowSubGraphDelegates::DECLARE_MULTICAST_DELEGATE_OneParam(FOnDataflowSubGraphLoaded,const UDataflowSubGraph &)
```

Явное объявление · строки 22–22

```
Объявляет многоадресный делегат. Аргументы объявления — (FOnDataflowSubGraphLoaded,const UDataflowSubGraph &). Вызов макроса создаёт тип; выполнение привязанных обработчиков происходит при обращении к экземпляру делегата.
Source/Runtime/Core/Public/Delegates/DelegateCombinations.h:49  UE_PRIVATE_DECLARE_MULTICAST_DELEGATE(DelegateName, void(Param1Type))
```

<a id="sym-1273207"></a>

## UDataflowSubGraph::GetInputNode

Source/Runtime/Dataflow/Engine/Public/Dataflow/DataflowSubGraph.h, строка 32 · prototype

```
FDataflowSubGraphInputNode * UDataflowSubGraph::GetInputNode() const
```

[Разбор связанной реализации](symbols-1273.md#sym-1272652)

<a id="sym-1273208"></a>

## UDataflowSubGraph::GetOutputNode

Source/Runtime/Dataflow/Engine/Public/Dataflow/DataflowSubGraph.h, строка 33 · prototype

```
FDataflowSubGraphOutputNode * UDataflowSubGraph::GetOutputNode() const
```

[Разбор связанной реализации](symbols-1273.md#sym-1272653)

<a id="sym-1273209"></a>

## UDataflowSubGraph::IsForEachSubGraph

Source/Runtime/Dataflow/Engine/Public/Dataflow/DataflowSubGraph.h, строка 35 · prototype

```
bool UDataflowSubGraph::IsForEachSubGraph() const
```

[Разбор связанной реализации](symbols-1273.md#sym-1272654)

<a id="sym-1273210"></a>

## UDataflowSubGraph::SetForEachSubGraph

Source/Runtime/Dataflow/Engine/Public/Dataflow/DataflowSubGraph.h, строка 36 · prototype

```
void UDataflowSubGraph::SetForEachSubGraph(bool bValue)
```

[Разбор связанной реализации](symbols-1273.md#sym-1272655)

<a id="sym-1273211"></a>

## UDataflowSubGraph::IsLoaded

Source/Runtime/Dataflow/Engine/Public/Dataflow/DataflowSubGraph.h, строка 38 · function

```
bool UDataflowSubGraph::IsLoaded() const
```

AST · строки 38–38

```
38 Возвращает bIsLoaded
```

<a id="sym-1273212"></a>

## UDataflowSubGraph::GetSubGraphGuid

Source/Runtime/Dataflow/Engine/Public/Dataflow/DataflowSubGraph.h, строка 39 · function

```
const FGuid & UDataflowSubGraph::GetSubGraphGuid() const
```

Границы Ctags · строки 39–39

```
39 Возвращает SubGraphGuid
```

<a id="sym-1273213"></a>

## UDataflowSubGraph::PostLoad

Source/Runtime/Dataflow/Engine/Public/Dataflow/DataflowSubGraph.h, строка 42 · prototype

```
void UDataflowSubGraph::PostLoad()
```

[Разбор связанной реализации](symbols-1273.md#sym-1272656)

<a id="sym-1273214"></a>

## UDataflowSubGraph::PostEditUndo

Source/Runtime/Dataflow/Engine/Public/Dataflow/DataflowSubGraph.h, строка 44 · prototype

```
void UDataflowSubGraph::PostEditUndo()
```

[Разбор связанной реализации](symbols-1273.md#sym-1272657)

<a id="sym-1273215"></a>

## UDataflowSubGraph::SetSubGraphGuid

Source/Runtime/Dataflow/Engine/Public/Dataflow/DataflowSubGraph.h, строка 53 · function

```
void UDataflowSubGraph::SetSubGraphGuid(const FGuid & InGuid)
```

Выполняет присваивание SubGraphGuid из InGuid. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 53–53

```
53 Записывает в SubGraphGuid значение InGuid
```

<a id="sym-1273216"></a>

## UE::Dataflow::ISubGraphContextCallback::EvaluateParentContext

Source/Runtime/Dataflow/Engine/Public/Dataflow/DataflowSubGraphNodes.h, строка 24 · prototype

```
void UE::Dataflow::ISubGraphContextCallback::EvaluateParentContext(UE::Dataflow::FContext & Context,UE::Dataflow::FContext & SubGraphContext,const FDataflowOutput & SubGraphOutput) const
```

Явное объявление · строки 24–24

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1273217"></a>

## FDataflowSubGraphInputNode::FDataflowSubGraphInputNode

Source/Runtime/Dataflow/Engine/Public/Dataflow/DataflowSubGraphNodes.h, строка 45 · prototype

```
FDataflowSubGraphInputNode::FDataflowSubGraphInputNode(const UE::Dataflow::FNodeParameters & Param,FGuid InGuid=FGuid::NewGuid ())
```

[Разбор связанной реализации](symbols-1273.md#sym-1272677)

<a id="sym-1273218"></a>

## FDataflowSubGraphInputNode::GetOwner

Source/Runtime/Dataflow/Engine/Public/Dataflow/DataflowSubGraphNodes.h, строка 48 · function

```
FDataflowNode * FDataflowSubGraphInputNode::GetOwner(const FDataflowDynamicConnections * Caller)
```

Возвращает указатель на текущий экземпляр (this).

AST · строки 48–48

```
48 Возвращает this
```

<a id="sym-1273219"></a>

## FDataflowSubGraphInputNode::GetPropertyBag

Source/Runtime/Dataflow/Engine/Public/Dataflow/DataflowSubGraphNodes.h, строка 49 · function

```
const FInstancedPropertyBag & FDataflowSubGraphInputNode::GetPropertyBag(const FDataflowDynamicConnections * Caller)
```

Границы Ctags · строки 49–49

```
49 Возвращает PropertyBag
```

<a id="sym-1273220"></a>

## FDataflowSubGraphInputNode::AddConnectionsTo

Source/Runtime/Dataflow/Engine/Public/Dataflow/DataflowSubGraphNodes.h, строка 52 · prototype

```
void FDataflowSubGraphInputNode::AddConnectionsTo(TArrayView<FDataflowConnection * > Connections)
```

[Разбор связанной реализации](symbols-1273.md#sym-1272683)

<a id="sym-1273221"></a>

## FDataflowSubGraphInputNode::Evaluate

Source/Runtime/Dataflow/Engine/Public/Dataflow/DataflowSubGraphNodes.h, строка 55 · prototype

```
void FDataflowSubGraphInputNode::Evaluate(UE::Dataflow::FContext & Context,const FDataflowOutput * Out) const
```

[Разбор связанной реализации](symbols-1273.md#sym-1272678)

<a id="sym-1273222"></a>

## FDataflowSubGraphInputNode::PostSerialize

Source/Runtime/Dataflow/Engine/Public/Dataflow/DataflowSubGraphNodes.h, строка 56 · prototype

```
void FDataflowSubGraphInputNode::PostSerialize(const FArchive & Ar)
```

[Разбор связанной реализации](symbols-1273.md#sym-1272679)

<a id="sym-1273223"></a>

## FDataflowSubGraphInputNode::OnPropertyChanged

Source/Runtime/Dataflow/Engine/Public/Dataflow/DataflowSubGraphNodes.h, строка 57 · prototype

```
void FDataflowSubGraphInputNode::OnPropertyChanged(UE::Dataflow::FContext & Context,const FPropertyChangedEvent & InPropertyChangedEvent)
```

[Разбор связанной реализации](symbols-1273.md#sym-1272680)

<a id="sym-1273224"></a>

## FDataflowSubGraphInputNode::SupportsDropConnectionOnNode

Source/Runtime/Dataflow/Engine/Public/Dataflow/DataflowSubGraphNodes.h, строка 59 · prototype

```
bool FDataflowSubGraphInputNode::SupportsDropConnectionOnNode(FName TypeName,UE::Dataflow::FPin::EDirection Direction) const
```

[Разбор связанной реализации](symbols-1273.md#sym-1272681)

<a id="sym-1273225"></a>

## FDataflowSubGraphInputNode::OnDropConnectionOnNode

Source/Runtime/Dataflow/Engine/Public/Dataflow/DataflowSubGraphNodes.h, строка 60 · prototype

```
const FDataflowConnection * FDataflowSubGraphInputNode::OnDropConnectionOnNode(const FDataflowConnection & DroppedConnection)
```

[Разбор связанной реализации](symbols-1273.md#sym-1272682)

<a id="sym-1273226"></a>

## FDataflowSubGraphOutputNode::FDataflowSubGraphOutputNode

Source/Runtime/Dataflow/Engine/Public/Dataflow/DataflowSubGraphNodes.h, строка 85 · prototype

```
FDataflowSubGraphOutputNode::FDataflowSubGraphOutputNode(const UE::Dataflow::FNodeParameters & Param,FGuid InGuid=FGuid::NewGuid ())
```

[Разбор связанной реализации](symbols-1273.md#sym-1272684)

<a id="sym-1273227"></a>

## FDataflowSubGraphOutputNode::GetOwner

Source/Runtime/Dataflow/Engine/Public/Dataflow/DataflowSubGraphNodes.h, строка 89 · function

```
FDataflowNode * FDataflowSubGraphOutputNode::GetOwner(const FDataflowDynamicConnections * Caller)
```

Возвращает указатель на текущий экземпляр (this).

AST · строки 89–89

```
89 Возвращает this
```

<a id="sym-1273228"></a>

## FDataflowSubGraphOutputNode::GetPropertyBag

Source/Runtime/Dataflow/Engine/Public/Dataflow/DataflowSubGraphNodes.h, строка 90 · function

```
const FInstancedPropertyBag & FDataflowSubGraphOutputNode::GetPropertyBag(const FDataflowDynamicConnections * Caller)
```

Границы Ctags · строки 90–90

```
90 Возвращает PropertyBag
```

<a id="sym-1273229"></a>

## FDataflowSubGraphOutputNode::AddConnectionsTo

Source/Runtime/Dataflow/Engine/Public/Dataflow/DataflowSubGraphNodes.h, строка 93 · prototype

```
void FDataflowSubGraphOutputNode::AddConnectionsTo(TArrayView<FDataflowConnection * > Connections)
```

[Разбор связанной реализации](symbols-1273.md#sym-1272690)

<a id="sym-1273230"></a>

## FDataflowSubGraphOutputNode::IsTerminal

Source/Runtime/Dataflow/Engine/Public/Dataflow/DataflowSubGraphNodes.h, строка 97 · function

```
bool FDataflowSubGraphOutputNode::IsTerminal() const
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 97–100

```
99 Возвращает true
```

<a id="sym-1273231"></a>

## FDataflowSubGraphOutputNode::Evaluate

Source/Runtime/Dataflow/Engine/Public/Dataflow/DataflowSubGraphNodes.h, строка 102 · prototype

```
void FDataflowSubGraphOutputNode::Evaluate(UE::Dataflow::FContext & Context,const FDataflowOutput * Out) const
```

[Разбор связанной реализации](symbols-1273.md#sym-1272685)

<a id="sym-1273232"></a>

## FDataflowSubGraphOutputNode::PostSerialize

Source/Runtime/Dataflow/Engine/Public/Dataflow/DataflowSubGraphNodes.h, строка 103 · prototype

```
void FDataflowSubGraphOutputNode::PostSerialize(const FArchive & Ar)
```

[Разбор связанной реализации](symbols-1273.md#sym-1272686)

<a id="sym-1273233"></a>

## FDataflowSubGraphOutputNode::OnPropertyChanged

Source/Runtime/Dataflow/Engine/Public/Dataflow/DataflowSubGraphNodes.h, строка 104 · prototype

```
void FDataflowSubGraphOutputNode::OnPropertyChanged(UE::Dataflow::FContext & Context,const FPropertyChangedEvent & InPropertyChangedEvent)
```

[Разбор связанной реализации](symbols-1273.md#sym-1272687)

<a id="sym-1273234"></a>

## FDataflowSubGraphOutputNode::SupportsDropConnectionOnNode

Source/Runtime/Dataflow/Engine/Public/Dataflow/DataflowSubGraphNodes.h, строка 106 · prototype

```
bool FDataflowSubGraphOutputNode::SupportsDropConnectionOnNode(FName TypeName,UE::Dataflow::FPin::EDirection Direction) const
```

[Разбор связанной реализации](symbols-1273.md#sym-1272688)

<a id="sym-1273235"></a>

## FDataflowSubGraphOutputNode::OnDropConnectionOnNode

Source/Runtime/Dataflow/Engine/Public/Dataflow/DataflowSubGraphNodes.h, строка 107 · prototype

```
const FDataflowConnection * FDataflowSubGraphOutputNode::OnDropConnectionOnNode(const FDataflowConnection & DroppedConnection)
```

[Разбор связанной реализации](symbols-1273.md#sym-1272689)

<a id="sym-1273236"></a>

## FDataflowSubGraphOutputNode::MakeConnectedPropertiesReadOnly

Source/Runtime/Dataflow/Engine/Public/Dataflow/DataflowSubGraphNodes.h, строка 110 · function

```
bool FDataflowSubGraphOutputNode::MakeConnectedPropertiesReadOnly() const
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 110–110

```
110 Возвращает false
```

<a id="sym-1273237"></a>

## FDataflowSubGraphGetCurrentIndexNode::FDataflowSubGraphGetCurrentIndexNode

Source/Runtime/Dataflow/Engine/Public/Dataflow/DataflowSubGraphNodes.h, строка 133 · prototype

```
FDataflowSubGraphGetCurrentIndexNode::FDataflowSubGraphGetCurrentIndexNode(const UE::Dataflow::FNodeParameters & Param,FGuid InGuid=FGuid::NewGuid ())
```

[Разбор связанной реализации](symbols-1273.md#sym-1272691)

<a id="sym-1273238"></a>

## FDataflowSubGraphGetCurrentIndexNode::Evaluate

Source/Runtime/Dataflow/Engine/Public/Dataflow/DataflowSubGraphNodes.h, строка 136 · prototype

```
void FDataflowSubGraphGetCurrentIndexNode::Evaluate(UE::Dataflow::FContext & Context,const FDataflowOutput * Out) const
```

[Разбор связанной реализации](symbols-1273.md#sym-1272692)

<a id="sym-1273239"></a>

## FDataflowCallSubGraphNode::FDataflowCallSubGraphNode

Source/Runtime/Dataflow/Engine/Public/Dataflow/DataflowSubGraphNodes.h, строка 158 · prototype

```
FDataflowCallSubGraphNode::FDataflowCallSubGraphNode(const UE::Dataflow::FNodeParameters & Param,FGuid InGuid=FGuid::NewGuid ())
```

[Разбор связанной реализации](symbols-1273.md#sym-1272693)

<a id="sym-1273240"></a>

## FDataflowCallSubGraphNode::SetSubGraphGuid

Source/Runtime/Dataflow/Engine/Public/Dataflow/DataflowSubGraphNodes.h, строка 161 · prototype

```
void FDataflowCallSubGraphNode::SetSubGraphGuid(const FGuid & Guid)
```

[Разбор связанной реализации](symbols-1273.md#sym-1272698)

<a id="sym-1273241"></a>

## FDataflowCallSubGraphNode::GetSubGraphGuid

Source/Runtime/Dataflow/Engine/Public/Dataflow/DataflowSubGraphNodes.h, строка 162 · function

```
const FGuid & FDataflowCallSubGraphNode::GetSubGraphGuid() const
```

Границы Ctags · строки 162–162

```
162 Возвращает SubGraphGuid
```

<a id="sym-1273242"></a>

## FDataflowCallSubGraphNode::RefreshSubGraphName

Source/Runtime/Dataflow/Engine/Public/Dataflow/DataflowSubGraphNodes.h, строка 164 · prototype

```
void FDataflowCallSubGraphNode::RefreshSubGraphName()
```

[Разбор связанной реализации](symbols-1273.md#sym-1272699)

<a id="sym-1273243"></a>

## FDataflowCallSubGraphNode::Evaluate

Source/Runtime/Dataflow/Engine/Public/Dataflow/DataflowSubGraphNodes.h, строка 167 · prototype

```
void FDataflowCallSubGraphNode::Evaluate(UE::Dataflow::FContext & Context,const FDataflowOutput * Out) const
```

[Разбор связанной реализации](symbols-1273.md#sym-1272708)

<a id="sym-1273244"></a>

## FDataflowCallSubGraphNode::PostSerialize

Source/Runtime/Dataflow/Engine/Public/Dataflow/DataflowSubGraphNodes.h, строка 168 · prototype

```
void FDataflowCallSubGraphNode::PostSerialize(const FArchive & Ar)
```

[Разбор связанной реализации](symbols-1273.md#sym-1272697)

<a id="sym-1273245"></a>

## FDataflowCallSubGraphNode::EvaluateParentContext

Source/Runtime/Dataflow/Engine/Public/Dataflow/DataflowSubGraphNodes.h, строка 171 · prototype

```
void FDataflowCallSubGraphNode::EvaluateParentContext(UE::Dataflow::FContext & Context,UE::Dataflow::FContext & SubGraphContext,const FDataflowOutput & SubGraphOutput) const
```

[Разбор связанной реализации](symbols-1273.md#sym-1272707)

Комментарий исходника

```
Begin ISubGraphContextCallback
```

<a id="sym-1273246"></a>

## FDataflowCallSubGraphNode::GetOwner

Source/Runtime/Dataflow/Engine/Public/Dataflow/DataflowSubGraphNodes.h, строка 175 · function

```
FDataflowNode * FDataflowCallSubGraphNode::GetOwner(const FDataflowDynamicConnections * Caller)
```

Возвращает указатель на текущий экземпляр (this).

AST · строки 175–175

```
175 Возвращает this
```

<a id="sym-1273247"></a>

## FDataflowCallSubGraphNode::GetPropertyBag

Source/Runtime/Dataflow/Engine/Public/Dataflow/DataflowSubGraphNodes.h, строка 176 · prototype

```
const FInstancedPropertyBag & FDataflowCallSubGraphNode::GetPropertyBag(const FDataflowDynamicConnections * Caller)
```

[Разбор связанной реализации](symbols-1273.md#sym-1272706)

<a id="sym-1273248"></a>

## FDataflowCallSubGraphNode::UnregisterHandlers

Source/Runtime/Dataflow/Engine/Public/Dataflow/DataflowSubGraphNodes.h, строка 180 · prototype

```
void FDataflowCallSubGraphNode::UnregisterHandlers(UDataflowSubGraph * SubGraph)
```

[Разбор связанной реализации](symbols-1273.md#sym-1272696)

<a id="sym-1273249"></a>

## FDataflowCallSubGraphNode::RegisterHandlers

Source/Runtime/Dataflow/Engine/Public/Dataflow/DataflowSubGraphNodes.h, строка 181 · prototype

```
void FDataflowCallSubGraphNode::RegisterHandlers(UDataflowSubGraph * SubGraph)
```

[Разбор связанной реализации](symbols-1273.md#sym-1272695)

<a id="sym-1273250"></a>

## FDataflowCallSubGraphNode::OnSubGraphChanged

Source/Runtime/Dataflow/Engine/Public/Dataflow/DataflowSubGraphNodes.h, строка 182 · prototype

```
void FDataflowCallSubGraphNode::OnSubGraphChanged(const struct FEdGraphEditAction & InAction)
```

[Разбор связанной реализации](symbols-1273.md#sym-1272701)

<a id="sym-1273251"></a>

## FDataflowCallSubGraphNode::OnSomeSubGraphsChanged

Source/Runtime/Dataflow/Engine/Public/Dataflow/DataflowSubGraphNodes.h, строка 183 · prototype

```
void FDataflowCallSubGraphNode::OnSomeSubGraphsChanged(const UDataflow * InDataflowAsset,const FGuid & InSubGraphGuid,UE::Dataflow::ESubGraphChangedReason InReason)
```

[Разбор связанной реализации](symbols-1273.md#sym-1272702)

<a id="sym-1273252"></a>

## FDataflowCallSubGraphNode::OnSubGraphLoaded

Source/Runtime/Dataflow/Engine/Public/Dataflow/DataflowSubGraphNodes.h, строка 184 · prototype

```
void FDataflowCallSubGraphNode::OnSubGraphLoaded(const UDataflowSubGraph & InSubGraph)
```

[Разбор связанной реализации](symbols-1273.md#sym-1272703)

<a id="sym-1273253"></a>

## FDataflowCallSubGraphNode::SyncInputsPropertyBagWithSubGraph

Source/Runtime/Dataflow/Engine/Public/Dataflow/DataflowSubGraphNodes.h, строка 186 · prototype

```
void FDataflowCallSubGraphNode::SyncInputsPropertyBagWithSubGraph()
```

[Разбор связанной реализации](symbols-1273.md#sym-1272704)

<a id="sym-1273254"></a>

## FDataflowCallSubGraphNode::SyncOutputsPropertyBagWithSubGraph

Source/Runtime/Dataflow/Engine/Public/Dataflow/DataflowSubGraphNodes.h, строка 187 · prototype

```
void FDataflowCallSubGraphNode::SyncOutputsPropertyBagWithSubGraph()
```

[Разбор связанной реализации](symbols-1273.md#sym-1272705)

<a id="sym-1273255"></a>

## FDataflowCallSubGraphNode::IsValid

Source/Runtime/Dataflow/Engine/Public/Dataflow/DataflowSubGraphNodes.h, строка 189 · prototype

```
bool FDataflowCallSubGraphNode::IsValid() const
```

[Разбор связанной реализации](symbols-1273.md#sym-1272700)

<a id="sym-1273256"></a>

## UE::Dataflow::RegisterSubGraphNodes

Source/Runtime/Dataflow/Engine/Public/Dataflow/DataflowSubGraphNodes.h, строка 215 · prototype

```
void UE::Dataflow::RegisterSubGraphNodes()
```

[Разбор связанной реализации](symbols-1273.md#sym-1272676)

<a id="sym-1273257"></a>

## FGetDataflowVariableNode::~FGetDataflowVariableNode

Source/Runtime/Dataflow/Engine/Public/Dataflow/DataflowVariableNodes.h, строка 22 · prototype

```
FGetDataflowVariableNode::~FGetDataflowVariableNode()
```

[Разбор связанной реализации](symbols-1273.md#sym-1272750)

<a id="sym-1273258"></a>

## FGetDataflowVariableNode::SetVariable

Source/Runtime/Dataflow/Engine/Public/Dataflow/DataflowVariableNodes.h, строка 24 · prototype

```
void FGetDataflowVariableNode::SetVariable(UDataflow * DataflowAsset,FName VariableName)
```

[Разбор связанной реализации](symbols-1273.md#sym-1272757)

<a id="sym-1273259"></a>

## FGetDataflowVariableNode::TryAddVariableToDataflowAsset

Source/Runtime/Dataflow/Engine/Public/Dataflow/DataflowVariableNodes.h, строка 25 · prototype

```
bool FGetDataflowVariableNode::TryAddVariableToDataflowAsset(UDataflow & DataflowAsset)
```

[Разбор связанной реализации](symbols-1273.md#sym-1272756)

<a id="sym-1273260"></a>

## FGetDataflowVariableNode::GetVariableName

Source/Runtime/Dataflow/Engine/Public/Dataflow/DataflowVariableNodes.h, строка 27 · function

```
FName FGetDataflowVariableNode::GetVariableName() const
```

AST · строки 27–27

```
27 Возвращает VariableName
```

<a id="sym-1273261"></a>

## FGetDataflowVariableNode::OnPropertyChanged

Source/Runtime/Dataflow/Engine/Public/Dataflow/DataflowVariableNodes.h, строка 34 · prototype

```
void FGetDataflowVariableNode::OnPropertyChanged(UE::Dataflow::FContext & Context,const FPropertyChangedEvent & InPropertyChangedEvent)
```

[Разбор связанной реализации](symbols-1273.md#sym-1272763)

Комментарий исходника

```
Called when UPROPERTY members of the dataflow node have been changed in the editor
```

<a id="sym-1273262"></a>

## FGetDataflowVariableNode::PostSerialize

Source/Runtime/Dataflow/Engine/Public/Dataflow/DataflowVariableNodes.h, строка 37 · prototype

```
void FGetDataflowVariableNode::PostSerialize(const FArchive & Ar)
```

[Разбор связанной реализации](symbols-1273.md#sym-1272754)

Комментарий исходника

```
Override this method to provide custom post-serialization for this node. This method will be called after Serialize. It is also called after copy-paste with ArchiveState IsLoading.
```

<a id="sym-1273263"></a>

## FGetDataflowVariableNode::Evaluate

Source/Runtime/Dataflow/Engine/Public/Dataflow/DataflowVariableNodes.h, строка 39 · prototype

```
void FGetDataflowVariableNode::Evaluate(UE::Dataflow::FContext & Context,const FDataflowOutput * Out) const
```

[Разбор связанной реализации](symbols-1273.md#sym-1272764)

<a id="sym-1273264"></a>

## FGetDataflowVariableNode::EvaluateBool

Source/Runtime/Dataflow/Engine/Public/Dataflow/DataflowVariableNodes.h, строка 41 · prototype

```
void FGetDataflowVariableNode::EvaluateBool(const FGetDataflowVariableNode & Node,const FInstancedPropertyBag & Variables,UE::Dataflow::FContext & Context,const FDataflowOutput & Out)
```

[Разбор связанной реализации](symbols-1273.md#sym-1272765)

<a id="sym-1273265"></a>

## FGetDataflowVariableNode::EvaluateByte

Source/Runtime/Dataflow/Engine/Public/Dataflow/DataflowVariableNodes.h, строка 42 · prototype

```
void FGetDataflowVariableNode::EvaluateByte(const FGetDataflowVariableNode & Node,const FInstancedPropertyBag & Variables,UE::Dataflow::FContext & Context,const FDataflowOutput & Out)
```

[Разбор связанной реализации](symbols-1273.md#sym-1272766)

<a id="sym-1273266"></a>

## FGetDataflowVariableNode::EvaluateInt32

Source/Runtime/Dataflow/Engine/Public/Dataflow/DataflowVariableNodes.h, строка 43 · prototype

```
void FGetDataflowVariableNode::EvaluateInt32(const FGetDataflowVariableNode & Node,const FInstancedPropertyBag & Variables,UE::Dataflow::FContext & Context,const FDataflowOutput & Out)
```

[Разбор связанной реализации](symbols-1273.md#sym-1272767)

<a id="sym-1273267"></a>

## FGetDataflowVariableNode::EvaluateInt64

Source/Runtime/Dataflow/Engine/Public/Dataflow/DataflowVariableNodes.h, строка 44 · prototype

```
void FGetDataflowVariableNode::EvaluateInt64(const FGetDataflowVariableNode & Node,const FInstancedPropertyBag & Variables,UE::Dataflow::FContext & Context,const FDataflowOutput & Out)
```

[Разбор связанной реализации](symbols-1273.md#sym-1272768)

<a id="sym-1273268"></a>

## FGetDataflowVariableNode::EvaluateFloat

Source/Runtime/Dataflow/Engine/Public/Dataflow/DataflowVariableNodes.h, строка 45 · prototype

```
void FGetDataflowVariableNode::EvaluateFloat(const FGetDataflowVariableNode & Node,const FInstancedPropertyBag & Variables,UE::Dataflow::FContext & Context,const FDataflowOutput & Out)
```

[Разбор связанной реализации](symbols-1273.md#sym-1272769)

<a id="sym-1273269"></a>

## FGetDataflowVariableNode::EvaluateDouble

Source/Runtime/Dataflow/Engine/Public/Dataflow/DataflowVariableNodes.h, строка 46 · prototype

```
void FGetDataflowVariableNode::EvaluateDouble(const FGetDataflowVariableNode & Node,const FInstancedPropertyBag & Variables,UE::Dataflow::FContext & Context,const FDataflowOutput & Out)
```

[Разбор связанной реализации](symbols-1273.md#sym-1272770)

<a id="sym-1273270"></a>

## FGetDataflowVariableNode::EvaluateName

Source/Runtime/Dataflow/Engine/Public/Dataflow/DataflowVariableNodes.h, строка 47 · prototype

```
void FGetDataflowVariableNode::EvaluateName(const FGetDataflowVariableNode & Node,const FInstancedPropertyBag & Variables,UE::Dataflow::FContext & Context,const FDataflowOutput & Out)
```

[Разбор связанной реализации](symbols-1273.md#sym-1272771)

<a id="sym-1273271"></a>

## FGetDataflowVariableNode::EvaluateString

Source/Runtime/Dataflow/Engine/Public/Dataflow/DataflowVariableNodes.h, строка 48 · prototype

```
void FGetDataflowVariableNode::EvaluateString(const FGetDataflowVariableNode & Node,const FInstancedPropertyBag & Variables,UE::Dataflow::FContext & Context,const FDataflowOutput & Out)
```

[Разбор связанной реализации](symbols-1273.md#sym-1272772)

<a id="sym-1273272"></a>

## FGetDataflowVariableNode::EvaluateText

Source/Runtime/Dataflow/Engine/Public/Dataflow/DataflowVariableNodes.h, строка 49 · prototype

```
void FGetDataflowVariableNode::EvaluateText(const FGetDataflowVariableNode & Node,const FInstancedPropertyBag & Variables,UE::Dataflow::FContext & Context,const FDataflowOutput & Out)
```

[Разбор связанной реализации](symbols-1273.md#sym-1272773)

<a id="sym-1273273"></a>

## FGetDataflowVariableNode::EvaluateObject

Source/Runtime/Dataflow/Engine/Public/Dataflow/DataflowVariableNodes.h, строка 50 · prototype

```
void FGetDataflowVariableNode::EvaluateObject(const FGetDataflowVariableNode & Node,const FInstancedPropertyBag & Variables,UE::Dataflow::FContext & Context,const FDataflowOutput & Out)
```

[Разбор связанной реализации](symbols-1273.md#sym-1272774)

<a id="sym-1273274"></a>

## FGetDataflowVariableNode::EvaluateStruct

Source/Runtime/Dataflow/Engine/Public/Dataflow/DataflowVariableNodes.h, строка 51 · prototype

```
void FGetDataflowVariableNode::EvaluateStruct(const FGetDataflowVariableNode & Node,const FInstancedPropertyBag & Variables,UE::Dataflow::FContext & Context,const FDataflowOutput & Out)
```

[Разбор связанной реализации](symbols-1273.md#sym-1272775)

<a id="sym-1273275"></a>

## FGetDataflowVariableNode::UpdateOutputTypes

Source/Runtime/Dataflow/Engine/Public/Dataflow/DataflowVariableNodes.h, строка 53 · prototype

```
void FGetDataflowVariableNode::UpdateOutputTypes(const FPropertyBagPropertyDesc & Desc)
```

[Разбор связанной реализации](symbols-1273.md#sym-1272759)

<a id="sym-1273276"></a>

## FGetDataflowVariableNode::ChangeOutputType

Source/Runtime/Dataflow/Engine/Public/Dataflow/DataflowVariableNodes.h, строка 54 · prototype

```
void FGetDataflowVariableNode::ChangeOutputType(FDataflowOutput * Output,FName NewType)
```

[Разбор связанной реализации](symbols-1273.md#sym-1272758)

<a id="sym-1273277"></a>

## FGetDataflowVariableNode::RegisterHandlers

Source/Runtime/Dataflow/Engine/Public/Dataflow/DataflowVariableNodes.h, строка 71 · prototype

```
void FGetDataflowVariableNode::RegisterHandlers()
```

[Разбор связанной реализации](symbols-1273.md#sym-1272751)

<a id="sym-1273278"></a>

## FGetDataflowVariableNode::UnregisterHandlers

Source/Runtime/Dataflow/Engine/Public/Dataflow/DataflowVariableNodes.h, строка 72 · prototype

```
void FGetDataflowVariableNode::UnregisterHandlers()
```

[Разбор связанной реализации](symbols-1273.md#sym-1272753)

<a id="sym-1273279"></a>

## FGetDataflowVariableNode::OnObjectPropertyChanged

Source/Runtime/Dataflow/Engine/Public/Dataflow/DataflowVariableNodes.h, строка 79 · prototype

```
void FGetDataflowVariableNode::OnObjectPropertyChanged(UObject * InObject,FPropertyChangedEvent & InPropertyChangedEvent)
```

[Разбор связанной реализации](symbols-1273.md#sym-1272755)

<a id="sym-1273280"></a>

## FGetDataflowVariableNode::NotifyAssetVariablesChanged

Source/Runtime/Dataflow/Engine/Public/Dataflow/DataflowVariableNodes.h, строка 80 · prototype

```
void FGetDataflowVariableNode::NotifyAssetVariablesChanged(UDataflow * DataflowAsset)
```

[Разбор связанной реализации](symbols-1273.md#sym-1272760)

<a id="sym-1273281"></a>

## FGetDataflowVariableNode::SetVariableMetaData

Source/Runtime/Dataflow/Engine/Public/Dataflow/DataflowVariableNodes.h, строка 81 · prototype

```
void FGetDataflowVariableNode::SetVariableMetaData(FName MetaDataName,const FString & Value)
```

[Разбор связанной реализации](symbols-1273.md#sym-1272761)

<a id="sym-1273282"></a>

## UE::Dataflow::RegisterVariableNodes

Source/Runtime/Dataflow/Engine/Public/Dataflow/DataflowVariableNodes.h, строка 89 · prototype

```
void UE::Dataflow::RegisterVariableNodes()
```

[Разбор связанной реализации](symbols-1273.md#sym-1272748)

<a id="sym-1273283"></a>

## UE::Dataflow::TSimulationContext::GetSimulationProxies

Source/Runtime/Dataflow/Simulation/Private/Dataflow/DataflowSimulationContext.cpp, строка 11 · function

```
void UE::Dataflow::TSimulationContext::GetSimulationProxies(const FString & ProxyType,const TArray<FString> & SimulationGroups,TArray<FDataflowSimulationProxy * > & FilteredProxies) const
```

AST · строки 11–26

```
13 Объявляет — TBitArray<> ProxyGroups(false, GroupIndices.Num());
14 Вызывает BuildGroupBits(SimulationGroups, ProxyGroups)
16 Если (const TSet<FDataflowSimulationProxy*>* TypedProxies = SimulationProxies.Find(ProxyType))
18   Перебор — for(FDataflowSimulationProxy* SimulationProxy : *TypedProxies)
20     Если (SimulationProxy && SimulationProxy->HasGroupBit(ProxyGroups))
22       Вызывает FilteredProxies.Add(SimulationProxy)
```

<a id="sym-1273284"></a>

## UE::Dataflow::TSimulationContext::BuildGroupBits

Source/Runtime/Dataflow/Simulation/Private/Dataflow/DataflowSimulationContext.cpp, строка 29 · function

```
void UE::Dataflow::TSimulationContext::BuildGroupBits(const TArray<FString> & SimulationGroups,TBitArray<> & GroupBits) const
```

AST · строки 29–39

```
31 Вызывает GroupBits.Init(false, GroupIndices.Num())
32 Перебор — for(const FString& SimulationGroup : SimulationGroups)
34   Если (const uint32* GroupIndex = GroupIndices.Find(SimulationGroup))
36     Записывает в GroupBits[*GroupIndex] значение true
```

<a id="sym-1273285"></a>

## UE::Dataflow::TSimulationContext::RegisterProxyGroups

Source/Runtime/Dataflow/Simulation/Private/Dataflow/DataflowSimulationContext.cpp, строка 42 · function

```
void UE::Dataflow::TSimulationContext::RegisterProxyGroups()
```

AST · строки 42–68

```
44 Вызывает GroupIndices.Reset()
45 Объявляет — TArray<uint32> IndexArray;
47 Перебор — for(const TPair<FString, TSet<FDataflowSimulationProxy*>>& TypedProxies : SimulationProxies)
49   Перебор — for(FDataflowSimulationProxy* SimulationProxy : TypedProxies.Value)
51     Если (SimulationProxy)
53       Вызывает IndexArray.Reset(SimulationProxy->GetSimulationGroups().Num())
54       Перебор — for(const FString& SimulationGroup : SimulationProxy->GetSimulationGroups())
56         Объявляет — const uint32* IndexPtr = GroupIndices.Find(SimulationGroup);
57         Вызывает IndexArray.Add( (IndexPtr == nullptr) ? GroupIndices.Add(SimulationGroup, GroupIndices.Num()) : *IndexPtr)
60       Вызывает SimulationProxy->GroupBits.Init(false, GroupIndices.Num())
61       Перебор — for(const uint32& GroupIndex : IndexArray)
63         Записывает в SimulationProxy->GroupBits[GroupIndex] значение true
```

<a id="sym-1273286"></a>

## UE::Dataflow::TSimulationContext::AddSimulationProxy

Source/Runtime/Dataflow/Simulation/Private/Dataflow/DataflowSimulationContext.cpp, строка 71 · function

```
void UE::Dataflow::TSimulationContext::AddSimulationProxy(const FString & ProxyType,FDataflowSimulationProxy * SimulationProxy)
```

AST · строки 71–74

```
73 Вызывает SimulationProxies.FindOrAdd(ProxyType).Add(SimulationProxy)
```

<a id="sym-1273287"></a>

## UE::Dataflow::TSimulationContext::RemoveSimulationProxy

Source/Runtime/Dataflow/Simulation/Private/Dataflow/DataflowSimulationContext.cpp, строка 77 · function

```
void UE::Dataflow::TSimulationContext::RemoveSimulationProxy(const FString & ProxyType,const FDataflowSimulationProxy * SimulationProxy)
```

AST · строки 77–80

```
79 Вызывает SimulationProxies.FindOrAdd(ProxyType).Remove(SimulationProxy)
```

<a id="sym-1273288"></a>

## UE::Dataflow::TSimulationContext::ResetSimulationProxies

Source/Runtime/Dataflow/Simulation/Private/Dataflow/DataflowSimulationContext.cpp, строка 83 · function

```
void UE::Dataflow::TSimulationContext::ResetSimulationProxies()
```

Передаёт управление SimulationProxies.Reset без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 83–86

```
85 Вызывает SimulationProxies.Reset()
```

<a id="sym-1273289"></a>

## UE::Dataflow::TSimulationContext::NumSimulationProxies

Source/Runtime/Dataflow/Simulation/Private/Dataflow/DataflowSimulationContext.cpp, строка 89 · function

```
int32 UE::Dataflow::TSimulationContext::NumSimulationProxies(const FString & ProxyType) const
```

AST · строки 89–93

```
91 Объявляет — const TSet<FDataflowSimulationProxy*>* TypedProxies = SimulationProxies.Find(ProxyType);
92 Возвращает TypedProxies ? TypedProxies->Num() : 0
```

<a id="sym-1273290"></a>

## UE::Dataflow::TSimulationContext::GetRigidState

Source/Runtime/Dataflow/Simulation/Private/Dataflow/DataflowSimulationContext.cpp, строка 98 · function

```
FRigidPhysicsSceneDataflowState * UE::Dataflow::TSimulationContext::GetRigidState()
```

AST · строки 98–106

```
100 Если (!RigidState)
102   Записывает в RigidState значение MakePimpl<FRigidPhysicsSceneDataflowState>()
105 Возвращает RigidState.Get()
```

<a id="sym-1273291"></a>

## UE::Dataflow::TSimulationContext::SetRigidSceneName

Source/Runtime/Dataflow/Simulation/Private/Dataflow/DataflowSimulationContext.cpp, строка 109 · function

```
void UE::Dataflow::TSimulationContext::SetRigidSceneName(const FString & InSceneName)
```

Выполняет присваивание SceneName из InSceneName. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 109–112

```
111 Записывает в SceneName значение InSceneName
```

<a id="sym-1273292"></a>

## UE::Dataflow::TSimulationContext::GetRigidSceneName

Source/Runtime/Dataflow/Simulation/Private/Dataflow/DataflowSimulationContext.cpp, строка 115 · function

```
const FString & UE::Dataflow::TSimulationContext::GetRigidSceneName()
```

Границы Ctags · строки 115–118

```
117 Возвращает SceneName
```

<a id="sym-1273293"></a>

## IDataflowSimulationInterface::RegisterManagerInterface

Source/Runtime/Dataflow/Simulation/Private/Dataflow/DataflowSimulationInterface.cpp, строка 9 · function

```
void IDataflowSimulationInterface::RegisterManagerInterface(const TObjectPtr<UWorld> & SimulationWorld)
```

AST · строки 9–18

```
11 Если (SimulationWorld)
13   Если (UDataflowSimulationManager* SimulationManager = SimulationWorld->GetSubsystem<UDataflowSimulationManager>())
15     Вызывает SimulationManager->AddSimulationInterface(this)
```

<a id="sym-1273294"></a>

## IDataflowSimulationInterface::IsInterfaceRegistered

Source/Runtime/Dataflow/Simulation/Private/Dataflow/DataflowSimulationInterface.cpp, строка 20 · function

```
bool IDataflowSimulationInterface::IsInterfaceRegistered(const TObjectPtr<UWorld> & SimulationWorld) const
```

AST · строки 20–30

```
22 Если (SimulationWorld)
24   Если (const UDataflowSimulationManager* SimulationManager = SimulationWorld->GetSubsystem<UDataflowSimulationManager>())
26     Возвращает SimulationManager->HasSimulationInterface(this)
29 Возвращает false
```

<a id="sym-1273295"></a>

## IDataflowSimulationInterface::UnregisterManagerInterface

Source/Runtime/Dataflow/Simulation/Private/Dataflow/DataflowSimulationInterface.cpp, строка 32 · function

```
void IDataflowSimulationInterface::UnregisterManagerInterface(const TObjectPtr<UWorld> & SimulationWorld) const
```

AST · строки 32–41

```
34 Если (SimulationWorld)
36   Если (UDataflowSimulationManager* SimulationManager = SimulationWorld->GetSubsystem<UDataflowSimulationManager>())
38     Вызывает SimulationManager->RemoveSimulationInterface(this)
```

<a id="sym-1273296"></a>

## UE::Dataflow::Private::FDataflowSimulationTask::FDataflowSimulationTask

Source/Runtime/Dataflow/Simulation/Private/Dataflow/DataflowSimulationManager.cpp, строка 47 · function

```
UE::Dataflow::Private::FDataflowSimulationTask::FDataflowSimulationTask(const TObjectPtr<UDataflow> & InDataflowAsset,const TSharedPtr<FDataflowSimulationContext> & InSimulationContext,const float InDeltaTime,const float InSimulationTime,const ChaosDD::Private::FChaosDDTaskParentContext & InParentDDContext)
```

AST · строки 47–51

```
49 Инициализирует — : DataflowAsset(InDataflowAsset), SimulationContext(InSimulationContext), DeltaTime(InDeltaTime), SimulationTime(InSimulationTime), ParentDDContext(InParentDDContext)
50 Пустое тело функции.
```

<a id="sym-1273297"></a>

## UE::Dataflow::Private::FDataflowSimulationTask::GetStatId

Source/Runtime/Dataflow/Simulation/Private/Dataflow/DataflowSimulationManager.cpp, строка 60 · function

```
TStatId UE::Dataflow::Private::FDataflowSimulationTask::GetStatId() const
```

Передаёт управление RETURN_QUICK_DECLARE_CYCLE_STAT с аргументами FDataflowSimulationProxyParallelTask, STATGROUP_TaskGraphTasks. Сам вызов записан как отдельная инструкция.

AST · строки 60–63

```
62 Вызывает RETURN_QUICK_DECLARE_CYCLE_STAT(FDataflowSimulationProxyParallelTask, STATGROUP_TaskGraphTasks)
```

<a id="sym-1273298"></a>

## UE::Dataflow::Private::FDataflowSimulationTask::GetDesiredThread

Source/Runtime/Dataflow/Simulation/Private/Dataflow/DataflowSimulationManager.cpp, строка 65 · function

```
ENamedThreads::Type UE::Dataflow::Private::FDataflowSimulationTask::GetDesiredThread()
```

AST · строки 65–72

```
67 Если (CVarDataflowSimulationTaskPriority.Get() != 0)
69   Возвращает CVarDataflowSimulationTaskPriority.Get()
71 Возвращает ENamedThreads::GameThread
```

<a id="sym-1273299"></a>

## UE::Dataflow::Private::FDataflowSimulationTask::GetSubsequentsMode

Source/Runtime/Dataflow/Simulation/Private/Dataflow/DataflowSimulationManager.cpp, строка 74 · function

```
ESubsequentsMode::Type UE::Dataflow::Private::FDataflowSimulationTask::GetSubsequentsMode()
```

AST · строки 74–77

```
76 Возвращает ESubsequentsMode::TrackSubsequents
```

<a id="sym-1273300"></a>

## UE::Dataflow::Private::FDataflowSimulationTask::DoTask

Source/Runtime/Dataflow/Simulation/Private/Dataflow/DataflowSimulationManager.cpp, строка 79 · function

```
void UE::Dataflow::Private::FDataflowSimulationTask::DoTask(ENamedThreads::Type CurrentThread,const FGraphEventRef & MyCompletionGraphEvent)
```

AST · строки 79–85

```
81 Ветка препроцессора — #if CHAOS_DEBUG_DRAW
82   Объявляет — ChaosDD::Private::FChaosDDScopeTaskContext DDTaskContext(ParentDDContext);
84 Вызывает UE::Dataflow::EvaluateSimulationGraph(DataflowAsset, SimulationContext, DeltaTime, SimulationTime)
```

<a id="sym-1273301"></a>

## UE::Dataflow::Private::PreSimulationTick

Source/Runtime/Dataflow/Simulation/Private/Dataflow/DataflowSimulationManager.cpp, строка 106 · function

```
void UE::Dataflow::Private::PreSimulationTick(const TObjectPtr<UObject> & SimulationWorld,const float SimulationTime,const float DeltaTime)
```

AST · строки 106–118

```
108 Если (SimulationWorld)
110   Объявляет — TArray<AActor*> Actors;
111   Вызывает UGameplayStatics::GetAllActorsWithInterface(SimulationWorld, UDataflowSimulationActor::StaticClass(), Actors)
113   Перебор — for (AActor* CurrentActor : Actors)
115     Вызывает IDataflowSimulationActor::Execute_PreDataflowSimulationTick(CurrentActor, SimulationTime, DeltaTime)
```

<a id="sym-1273302"></a>

## UE::Dataflow::Private::PostSimulationTick

Source/Runtime/Dataflow/Simulation/Private/Dataflow/DataflowSimulationManager.cpp, строка 120 · function

```
void UE::Dataflow::Private::PostSimulationTick(const TObjectPtr<UObject> & SimulationWorld,const float SimulationTime,const float DeltaTime)
```

AST · строки 120–132

```
122 Если (SimulationWorld)
124   Объявляет — TArray<AActor*> Actors;
125   Вызывает UGameplayStatics::GetAllActorsWithInterface(SimulationWorld, UDataflowSimulationActor::StaticClass(), Actors)
127   Перебор — for (AActor* CurrentActor : Actors)
129     Вызывает IDataflowSimulationActor::Execute_PostDataflowSimulationTick(CurrentActor, SimulationTime, DeltaTime)
```

<a id="sym-1273303"></a>

## UE::Dataflow::Private::NotifySimulationEnabledChanged

Source/Runtime/Dataflow/Simulation/Private/Dataflow/DataflowSimulationManager.cpp, строка 134 · function

```
void UE::Dataflow::Private::NotifySimulationEnabledChanged(const TObjectPtr<UObject> & SimulationWorld,const bool bSimulationEnabled)
```

AST · строки 134–146

```
136 Если (SimulationWorld)
138   Объявляет — TArray<AActor*> Actors;
139   Вызывает UGameplayStatics::GetAllActorsWithInterface(SimulationWorld, UDataflowSimulationActor::StaticClass(), Actors)
141   Перебор — for (AActor* CurrentActor : Actors)
143     Вызывает IDataflowSimulationActor::Execute_OnDataflowSimulationEnabledChanged(CurrentActor, bSimulationEnabled)
```

<a id="sym-1273304"></a>

## UE::Dataflow::RegisterSimulationInterface

Source/Runtime/Dataflow/Simulation/Private/Dataflow/DataflowSimulationManager.cpp, строка 149 · function

```
void UE::Dataflow::RegisterSimulationInterface(const TObjectPtr<UObject> & SimulationObject)
```

AST · строки 149–167

```
151 Если (IDataflowSimulationInterface* SimulationInterface = Cast<IDataflowSimulationInterface>(SimulationObject))
153   Если (SimulationInterface->GetSimulationAsset().DataflowAsset)
155     Объявляет — FDataflowSimulationProxy* SimulationProxy = SimulationInterface->GetSimulationProxy();
157     Если (!SimulationProxy || (SimulationProxy && !SimulationProxy->IsValid()))
160       Вызывает SimulationInterface->BuildSimulationProxy()
164     Вызывает SimulationInterface->RegisterManagerInterface(SimulationObject->GetWorld())
```

<a id="sym-1273305"></a>

## UE::Dataflow::UnregisterSimulationInterface

Source/Runtime/Dataflow/Simulation/Private/Dataflow/DataflowSimulationManager.cpp, строка 169 · function

```
void UE::Dataflow::UnregisterSimulationInterface(const TObjectPtr<UObject> & SimulationObject)
```

AST · строки 169–187

```
171 Если (IDataflowSimulationInterface* SimulationInterface = Cast<IDataflowSimulationInterface>(SimulationObject))
173   Если (SimulationInterface->GetSimulationAsset().DataflowAsset)
175     Объявляет — FDataflowSimulationProxy* SimulationProxy = SimulationInterface->GetSimulationProxy();
177     Если (SimulationProxy && SimulationProxy->IsValid())
180       Вызывает SimulationInterface->ResetSimulationProxy()
184     Вызывает SimulationInterface->UnregisterManagerInterface(SimulationObject->GetWorld())
```

<a id="sym-1273306"></a>

## UDataflowSimulationManager::UDataflowSimulationManager

Source/Runtime/Dataflow/Simulation/Private/Dataflow/DataflowSimulationManager.cpp, строка 195 · function

```
UDataflowSimulationManager::UDataflowSimulationManager()
```

AST · строки 195–196

```
196 Пустое тело функции.
```

<a id="sym-1273307"></a>

## UDataflowSimulationManager::Tick

Source/Runtime/Dataflow/Simulation/Private/Dataflow/DataflowSimulationManager.cpp, строка 198 · function

```
void UDataflowSimulationManager::Tick(float DeltaTime)
```

AST · строки 198–236

```
200 Вызывает Super::Tick(DeltaTime)
202 Вызывает check(IsInGameThread())
205 Вызывает PreProcessSimulation(DeltaTime)
207 Если (bIsSimulationEnabled)
210   Вызывает ReadSimulationInterfaces(DeltaTime, false)
212   Если (UE::Dataflow::Private::DataflowSimulationThreadingMode == static_cast<uint8>(UE::Dataflow::Private::ESimulationThreadingMode::GameThread))
215     Вызывает AdvanceSimulationProxies(DeltaTime, GetWorld()->GetTimeSeconds())
218     Вызывает WriteSimulationInterfaces(DeltaTime, false)
220   Иначе
223     Вызывает StartSimulationTasks(DeltaTime, GetWorld()->GetTimeSeconds())
225     Если (UE::Dataflow::Private::DataflowSimulationThreadingMode == static_cast<uint8>(UE::Dataflow::Private::ESimulationThreadingMode::BlockingThread))
228       Вызывает CompleteSimulationTasks()
231       Вызывает WriteSimulationInterfaces(DeltaTime, false)
235 Вызывает PostProcessSimulation(DeltaTime)
```

<a id="sym-1273308"></a>

## UDataflowSimulationManager::SetSimulationEnabled

Source/Runtime/Dataflow/Simulation/Private/Dataflow/DataflowSimulationManager.cpp, строка 238 · function

```
void UDataflowSimulationManager::SetSimulationEnabled(const bool bSimulationEnabled)
```

AST · строки 238–245

```
240 Если (bIsSimulationEnabled != bSimulationEnabled)
242   Записывает в bIsSimulationEnabled значение bSimulationEnabled
243   Вызывает UE::Dataflow::Private::NotifySimulationEnabledChanged(GetWorld(), bSimulationEnabled)
```

<a id="sym-1273309"></a>

## UDataflowSimulationManager::NotifyActorOfCurrentSimulationEnabled

Source/Runtime/Dataflow/Simulation/Private/Dataflow/DataflowSimulationManager.cpp, строка 247 · function

```
void UDataflowSimulationManager::NotifyActorOfCurrentSimulationEnabled(AActor * PreviewActor) const
```

AST · строки 247–253

```
249 Если (PreviewActor && PreviewActor->Implements<UDataflowSimulationActor>())
251   Вызывает IDataflowSimulationActor::Execute_OnDataflowSimulationEnabledChanged(PreviewActor, bIsSimulationEnabled)
```

<a id="sym-1273310"></a>

## UDataflowSimulationManager::OnStartup

Source/Runtime/Dataflow/Simulation/Private/Dataflow/DataflowSimulationManager.cpp, строка 255 · function

```
void UDataflowSimulationManager::OnStartup()
```

AST с фрагментами · строки 255–308

```
257 Записывает в OnWorldPostActorTick значение FWorldDelegates::OnWorldPostActorTick.AddLambda( [](const UWorld* SimulationWorld, ELevelTick LevelTick, const float DeltaSeconds) { TRACE_CPUPROFILER_EVENT_SCOPE(UDataflowSimulationManager::OnWorldPostActorTick) if(SimulationWorld) { if (UDataflowSimulationManager* DataflowManager = SimulationWorld->GetSubsystem<UDataflowSimulationManager>()) { if(DataflowManager->bIsSimulationEnabled) { if(UE::Dataflow::Private::DataflowSimulationThreadingMode == static_cast<uint8>(UE::Dataflow::Private::ESimulationThreadingMode::AsyncThread)) { // Wait until all tasks are complete DataflowManager->CompleteSimulationTasks(); // Transfer data from PT -> GT DataflowManager->WriteSimulationInterfaces(DeltaSeconds, false); } } } } })
282 Записывает в OnCreatePhysicsStateHandle значение UActorComponent::GlobalCreatePhysicsDelegate.AddLambda([](UActorComponent* ActorComponent) { UE::Dataflow::RegisterSimulationInterface(ActorComponent); })
287 Записывает в OnDestroyPhysicsStateHandle значение UActorComponent::GlobalDestroyPhysicsDelegate.AddLambda([](UActorComponent* ActorComponent) { UE::Dataflow::UnregisterSimulationInterface(ActorComponent); })
292 Ветка препроцессора — #if WITH_EDITOR
293   Записывает в OnObjectPropertyChangedHandle значение FCoreUObjectDelegates::OnObjectPropertyChanged.AddLambda([](UObject* ModifiedObject, FPropertyChangedEvent& ChangedProperty) { if(IDataflowSimulationInterface* SimulationInterface = Cast<IDataflowSimulationInterface>(ModifiedObject)) { if(!SimulationInterface->IsInterfaceRegistered(ModifiedObject->GetWorld())) { // Unregister the simulation interface from the manager SimulationInterface->UnregisterManagerInterface(ModifiedObject->GetWorld()); // Register the simulation interface to the manager SimulationInterface->RegisterManagerInterface(ModifiedObject->GetWorld()); } } })
```

<a id="sym-1273311"></a>

## UDataflowSimulationManager::OnStartup::__anon603c1f1b0102

Source/Runtime/Dataflow/Simulation/Private/Dataflow/DataflowSimulationManager.cpp, строка 259 · function

```
UDataflowSimulationManager::OnStartup::__anon603c1f1b0102(const UWorld* SimulationWorld, ELevelTick LevelTick, const float DeltaSeconds)
```

Лямбда AST с фрагментами · строки 259–280

```
258 Захват лямбды — []
260 Вызывает TRACE_CPUPROFILER_EVENT_SCOPE(UDataflowSimulationManager::OnWorldPostActorTick)
262 Если (SimulationWorld)
264   Если (UDataflowSimulationManager* DataflowManager = SimulationWorld->GetSubsystem<UDataflowSimulationManager>())
266     Если (DataflowManager->bIsSimulationEnabled)
268       Если (UE::Dataflow::Private::DataflowSimulationThreadingMode == static_cast<uint8>(UE::Dataflow::Private::ESimulationThreadingMode::AsyncThread))
271         Вызывает DataflowManager->CompleteSimulationTasks()
274         Вызывает DataflowManager->WriteSimulationInterfaces(DeltaSeconds, false)
```

<a id="sym-1273312"></a>

## UDataflowSimulationManager::OnStartup::__anon603c1f1b0202

Source/Runtime/Dataflow/Simulation/Private/Dataflow/DataflowSimulationManager.cpp, строка 283 · function

```
UDataflowSimulationManager::OnStartup::__anon603c1f1b0202(UActorComponent* ActorComponent)
```

Лямбда AST · строки 283–285

```
282 Захват лямбды — []
284 Вызывает UE::Dataflow::RegisterSimulationInterface(ActorComponent)
```

<a id="sym-1273313"></a>

## UDataflowSimulationManager::OnStartup::__anon603c1f1b0302

Source/Runtime/Dataflow/Simulation/Private/Dataflow/DataflowSimulationManager.cpp, строка 288 · function

```
UDataflowSimulationManager::OnStartup::__anon603c1f1b0302(UActorComponent* ActorComponent)
```

Лямбда AST · строки 288–290

```
287 Захват лямбды — []
289 Вызывает UE::Dataflow::UnregisterSimulationInterface(ActorComponent)
```

<a id="sym-1273314"></a>

## UDataflowSimulationManager::OnStartup::__anon603c1f1b0402

Source/Runtime/Dataflow/Simulation/Private/Dataflow/DataflowSimulationManager.cpp, строка 294 · function

```
UDataflowSimulationManager::OnStartup::__anon603c1f1b0402(UObject* ModifiedObject, FPropertyChangedEvent& ChangedProperty)
```

Лямбда AST · строки 294–306

```
293 Захват лямбды — []
295 Если (IDataflowSimulationInterface* SimulationInterface = Cast<IDataflowSimulationInterface>(ModifiedObject))
297   Если (!SimulationInterface->IsInterfaceRegistered(ModifiedObject->GetWorld()))
300     Вызывает SimulationInterface->UnregisterManagerInterface(ModifiedObject->GetWorld())
303     Вызывает SimulationInterface->RegisterManagerInterface(ModifiedObject->GetWorld())
```

<a id="sym-1273315"></a>

## UDataflowSimulationManager::OnShutdown

Source/Runtime/Dataflow/Simulation/Private/Dataflow/DataflowSimulationManager.cpp, строка 310 · function

```
void UDataflowSimulationManager::OnShutdown()
```

AST · строки 310–318

```
312 Ветка препроцессора — #if WITH_EDITOR
313   Вызывает FCoreUObjectDelegates::OnObjectPropertyChanged.Remove(OnObjectPropertyChangedHandle)
315 Вызывает FWorldDelegates::OnWorldPostActorTick.Remove(OnWorldPostActorTick)
316 Вызывает UActorComponent::GlobalCreatePhysicsDelegate.Remove(OnCreatePhysicsStateHandle)
317 Вызывает UActorComponent::GlobalDestroyPhysicsDelegate.Remove(OnDestroyPhysicsStateHandle)
```

<a id="sym-1273316"></a>

## UDataflowSimulationManager::PreProcessSimulation

Source/Runtime/Dataflow/Simulation/Private/Dataflow/DataflowSimulationManager.cpp, строка 320 · function

```
void UDataflowSimulationManager::PreProcessSimulation(const float DeltaTime)
```

AST · строки 320–335

```
322 Перебор — for(const TPair<TObjectPtr<UDataflow>, UE::Dataflow::Private::FDataflowSimulationData>& DataflowData : SimulationData)
324   Перебор — for(const TPair<FString,TSet<IDataflowSimulationInterface*>>& SimulationInterfaces : DataflowData.Value.SimulationInterfaces)
326     Перебор — for(IDataflowSimulationInterface* SimulationInterface : SimulationInterfaces.Value)
328       Если (SimulationInterface)
330         Вызывает SimulationInterface->PreProcessSimulation(DeltaTime)
```

<a id="sym-1273317"></a>

## UDataflowSimulationManager::PostProcessSimulation

Source/Runtime/Dataflow/Simulation/Private/Dataflow/DataflowSimulationManager.cpp, строка 337 · function

```
void UDataflowSimulationManager::PostProcessSimulation(const float DeltaTime)
```

AST · строки 337–352

```
339 Перебор — for(const TPair<TObjectPtr<UDataflow>, UE::Dataflow::Private::FDataflowSimulationData>& DataflowData : SimulationData)
341   Перебор — for(const TPair<FString,TSet<IDataflowSimulationInterface*>>& SimulationInterfaces : DataflowData.Value.SimulationInterfaces)
343     Перебор — for(IDataflowSimulationInterface* SimulationInterface : SimulationInterfaces.Value)
345       Если (SimulationInterface)
347         Вызывает SimulationInterface->PostProcessSimulation(DeltaTime)
```

<a id="sym-1273318"></a>

## UDataflowSimulationManager::ReadSimulationInterfaces

Source/Runtime/Dataflow/Simulation/Private/Dataflow/DataflowSimulationManager.cpp, строка 354 · function

```
void UDataflowSimulationManager::ReadSimulationInterfaces(const float DeltaTime,const bool bAsyncTask)
```

AST · строки 354–373

```
359 Вызывает InitSimulationInterfaces()
360 Перебор — for(const TPair<TObjectPtr<UDataflow>, UE::Dataflow::Private::FDataflowSimulationData>& DataflowData : SimulationData)
362   Перебор — for(const TPair<FString,TSet<IDataflowSimulationInterface*>>& SimulationInterfaces : DataflowData.Value.SimulationInterfaces)
364     Перебор — for(IDataflowSimulationInterface* SimulationInterface : SimulationInterfaces.Value)
366       Если (SimulationInterface)
368         Вызывает SimulationInterface->WriteToSimulation(DeltaTime, bAsyncTask)
```

<a id="sym-1273319"></a>

## UDataflowSimulationManager::InitSimulationInterfaces

Source/Runtime/Dataflow/Simulation/Private/Dataflow/DataflowSimulationManager.cpp, строка 375 · function

```
void UDataflowSimulationManager::InitSimulationInterfaces()
```

AST · строки 375–409

```
377 Перебор — for(const TPair<TObjectPtr<UDataflow>, UE::Dataflow::Private::FDataflowSimulationData>& DataflowData : SimulationData)
379   Если (DataflowData.Value.SimulationContext.IsValid())
381     Вызывает DataflowData.Value.SimulationContext->ResetSimulationProxies()
383   Перебор — for(const TPair<FString,TSet<IDataflowSimulationInterface*>>& SimulationInterfaces : DataflowData.Value.SimulationInterfaces)
385     Перебор — for(IDataflowSimulationInterface* SimulationInterface : SimulationInterfaces.Value)
387       Если (SimulationInterface)
389         Если (!SimulationInterface->GetSimulationProxy())
391           Вызывает SimulationInterface->BuildSimulationProxy()
393         Если (SimulationInterface->GetSimulationProxy())
395           Вызывает SimulationInterface->GetSimulationProxy()->SetSimulationGroups(SimulationInterface->GetSimulationAsset().SimulationGroups)
396           Если (DataflowData.Value.SimulationContext.IsValid())
398             Вызывает DataflowData.Value.SimulationContext->AddSimulationProxy(SimulationInterfaces.Key, SimulationInterface->GetSimulationProxy())
404   Если (DataflowData.Value.SimulationContext.IsValid())
406     Вызывает DataflowData.Value.SimulationContext->RegisterProxyGroups()
```

<a id="sym-1273320"></a>

## UDataflowSimulationManager::ResetSimulationInterfaces

Source/Runtime/Dataflow/Simulation/Private/Dataflow/DataflowSimulationManager.cpp, строка 411 · function

```
void UDataflowSimulationManager::ResetSimulationInterfaces()
```

AST · строки 411–420

```
413 Перебор — for(const TPair<TObjectPtr<UDataflow>, UE::Dataflow::Private::FDataflowSimulationData>& DataflowData : SimulationData)
415   Если (DataflowData.Value.SimulationContext.IsValid())
417     Вызывает DataflowData.Value.SimulationContext->ResetSimulationProxies()
```

<a id="sym-1273321"></a>

## UDataflowSimulationManager::WriteSimulationInterfaces

Source/Runtime/Dataflow/Simulation/Private/Dataflow/DataflowSimulationManager.cpp, строка 422 · function

```
void UDataflowSimulationManager::WriteSimulationInterfaces(const float DeltaTime,const bool bAsyncTask)
```

AST · строки 422–445

```
424 Перебор — for(const TPair<TObjectPtr<UDataflow>, UE::Dataflow::Private::FDataflowSimulationData>& DataflowData : SimulationData)
426   Перебор — for(const TPair<FString,TSet<IDataflowSimulationInterface*>>& SimulationInterfaces : DataflowData.Value.SimulationInterfaces)
428     Перебор — for(IDataflowSimulationInterface* SimulationInterface : SimulationInterfaces.Value)
430       Если (SimulationInterface)
432         Вызывает SimulationInterface->ReadFromSimulation(DeltaTime, bAsyncTask)
437 Если (bStepSimulationScene)
439   Вызывает SetSimulationEnabled(false)
440   Записывает в bStepSimulationScene значение false
442 Вызывает ResetSimulationInterfaces()
```

<a id="sym-1273322"></a>

## UDataflowSimulationManager::ReadRestartData

Source/Runtime/Dataflow/Simulation/Private/Dataflow/DataflowSimulationManager.cpp, строка 447 · function

```
void UDataflowSimulationManager::ReadRestartData()
```

AST · строки 447–462

```
449 Перебор — for (const TPair<TObjectPtr<UDataflow>, UE::Dataflow::Private::FDataflowSimulationData>& DataflowData : SimulationData)
451   Перебор — for (const TPair<FString, TSet<IDataflowSimulationInterface*>>& SimulationInterfaces : DataflowData.Value.SimulationInterfaces)
453     Перебор — for (IDataflowSimulationInterface* SimulationInterface : SimulationInterfaces.Value)
455       Если (SimulationInterface)
457         Вызывает SimulationInterface->ReadRestartData()
```

<a id="sym-1273323"></a>

## UDataflowSimulationManager::AdvanceSimulationProxies

Source/Runtime/Dataflow/Simulation/Private/Dataflow/DataflowSimulationManager.cpp, строка 464 · function

```
void UDataflowSimulationManager::AdvanceSimulationProxies(const float DeltaTime,const float SimulationTime)
```

AST · строки 464–470

```
466 Перебор — for(TPair<TObjectPtr<UDataflow>, UE::Dataflow::Private::FDataflowSimulationData>& DataflowData : SimulationData)
468   Вызывает UE::Dataflow::EvaluateSimulationGraph(DataflowData.Key, DataflowData.Value.SimulationContext, DeltaTime, SimulationTime)
```

<a id="sym-1273324"></a>

## UDataflowSimulationManager::StartSimulationTasks

Source/Runtime/Dataflow/Simulation/Private/Dataflow/DataflowSimulationManager.cpp, строка 472 · function

```
void UDataflowSimulationManager::StartSimulationTasks(const float DeltaTime,const float SimulationTime)
```

AST · строки 472–500

```
474 Вызывает check(IsInGameThread())
477 Вызывает CompleteSimulationTasks()
479 Вызывает check(SimulationTasks.IsEmpty())
482 Ветка препроцессора — #if CHAOS_DEBUG_DRAW
483   Объявляет — const ChaosDD::Private::FChaosDDTaskParentContext ParentDDContext;
486 Перебор — for(TPair<TObjectPtr<UDataflow>, UE::Dataflow::Private::FDataflowSimulationData>& DataflowData : SimulationData)
488   Если (!DataflowData.Value.IsEmpty())
491     Ветка препроцессора — #if CHAOS_DEBUG_DRAW
492       Вызывает SimulationTasks.Add(TGraphTask<UE::Dataflow::Private::FDataflowSimulationTask>::CreateTask(nullptr, ENamedThreads::GameThread).ConstructAndDispatchWhenReady( DataflowData.Key, DataflowData.Value.SimulationContext, DeltaTime, SimulationTime, ParentDDContext))
494       Ветка препроцессора — #else
495         Вызывает SimulationTasks.Add(TGraphTask<UE::Dataflow::Private::FDataflowSimulationTask>::CreateTask(nullptr, ENamedThreads::GameThread).ConstructAndDispatchWhenReady( DataflowData.Key, DataflowData.Value.SimulationContext, DeltaTime, SimulationTime))
```

<a id="sym-1273325"></a>

## UDataflowSimulationManager::CompleteSimulationTasks

Source/Runtime/Dataflow/Simulation/Private/Dataflow/DataflowSimulationManager.cpp, строка 502 · function

```
void UDataflowSimulationManager::CompleteSimulationTasks()
```

AST · строки 502–518

```
504 Вызывает check(IsInGameThread())
506 Перебор — for(FGraphEventRef& SimulationTask : SimulationTasks)
508   Если (IsValidRef(SimulationTask))
511     Вызывает FTaskGraphInterface::Get().WaitUntilTaskCompletes(SimulationTask, ENamedThreads::GameThread)
514     Вызывает SimulationTask.SafeRelease()
517 Вызывает SimulationTasks.Reset()
```

<a id="sym-1273326"></a>

## UDataflowSimulationManager::GetSimulationContext

Source/Runtime/Dataflow/Simulation/Private/Dataflow/DataflowSimulationManager.cpp, строка 520 · function

```
TSharedPtr<UE::Dataflow::FDataflowSimulationContext> UDataflowSimulationManager::GetSimulationContext(const TObjectPtr<UDataflow> & DataflowAsset) const
```

AST · строки 520–530

```
522 Если (DataflowAsset)
524   Если (const UE::Dataflow::Private::FDataflowSimulationData* DataflowData = SimulationData.Find(DataflowAsset))
526     Возвращает DataflowData->SimulationContext
529 Возвращает nullptr
```

<a id="sym-1273327"></a>

## UDataflowSimulationManager::HasSimulationInterface

Source/Runtime/Dataflow/Simulation/Private/Dataflow/DataflowSimulationManager.cpp, строка 532 · function

```
bool UDataflowSimulationManager::HasSimulationInterface(const IDataflowSimulationInterface * SimulationInterface) const
```

AST · строки 532–549

```
534 Если (SimulationInterface)
536   Если (const TObjectPtr<UDataflow> DataflowAsset = SimulationInterface->GetSimulationAsset().DataflowAsset)
538     Если (const UE::Dataflow::Private::FDataflowSimulationData* DataflowData = SimulationData.Find(DataflowAsset))
540       Если (const TSet<IDataflowSimulationInterface*>* SimulationInterfaces = DataflowData->SimulationInterfaces.Find(SimulationInterface->GetSimulationType()))
543         Возвращает SimulationInterfaces->Find(SimulationInterface) != nullptr
548 Возвращает false
```

<a id="sym-1273328"></a>

## UDataflowSimulationManager::AddSimulationInterface

Source/Runtime/Dataflow/Simulation/Private/Dataflow/DataflowSimulationManager.cpp, строка 551 · function

```
void UDataflowSimulationManager::AddSimulationInterface(IDataflowSimulationInterface * SimulationInterface)
```

AST · строки 551–565

```
553 Если (SimulationInterface)
555   Если (TObjectPtr<UDataflow> DataflowAsset = SimulationInterface->GetSimulationAsset().DataflowAsset)
557     Объявляет — UE::Dataflow::Private::FDataflowSimulationData& DataflowData = SimulationData.FindOrAdd(DataflowAsset);
558     Если (!DataflowData.SimulationContext.IsValid())
560       Записывает в DataflowData.SimulationContext значение MakeShared<UE::Dataflow::FDataflowSimulationContext>(DataflowAsset)
562     Вызывает DataflowData.SimulationInterfaces.FindOrAdd(SimulationInterface->GetSimulationType()).Add(SimulationInterface)
```

<a id="sym-1273329"></a>

## UDataflowSimulationManager::RemoveSimulationInterface

Source/Runtime/Dataflow/Simulation/Private/Dataflow/DataflowSimulationManager.cpp, строка 567 · function

```
void UDataflowSimulationManager::RemoveSimulationInterface(const IDataflowSimulationInterface * SimulationInterface)
```

AST · строки 567–580

```
569 Если (SimulationInterface)
571   Перебор — for(TPair<TObjectPtr<UDataflow>, UE::Dataflow::Private::FDataflowSimulationData>& DataflowData : SimulationData)
573     Если (TSet<IDataflowSimulationInterface*>* SimulationInterfaces = DataflowData.Value.SimulationInterfaces.Find(SimulationInterface->GetSimulationType()))
576       Вызывает SimulationInterfaces->Remove(SimulationInterface)
```

<a id="sym-1273330"></a>

## UDataflowSimulationManager::GetTickableTickType

Source/Runtime/Dataflow/Simulation/Private/Dataflow/DataflowSimulationManager.cpp, строка 582 · function

```
ETickableTickType UDataflowSimulationManager::GetTickableTickType() const
```

AST · строки 582–585

```
584 Возвращает HasAnyFlags(RF_ClassDefaultObject) || !GetWorld() || GetWorld()->IsNetMode(NM_DedicatedServer) ? ETickableTickType::Never : ETickableTickType::Always
```

<a id="sym-1273331"></a>

## UDataflowSimulationManager::GetStatId

Source/Runtime/Dataflow/Simulation/Private/Dataflow/DataflowSimulationManager.cpp, строка 587 · function

```
TStatId UDataflowSimulationManager::GetStatId() const
```

Передаёт управление RETURN_QUICK_DECLARE_CYCLE_STAT с аргументами UDataflowSimulationManager, STATGROUP_Tickables. Сам вызов записан как отдельная инструкция.

AST · строки 587–590

```
589 Вызывает RETURN_QUICK_DECLARE_CYCLE_STAT(UDataflowSimulationManager, STATGROUP_Tickables)
```

<a id="sym-1273332"></a>

## UDataflowSimulationManager::DoesSupportWorldType

Source/Runtime/Dataflow/Simulation/Private/Dataflow/DataflowSimulationManager.cpp, строка 592 · function

```
bool UDataflowSimulationManager::DoesSupportWorldType(EWorldType::Type WorldType) const
```

AST · строки 592–595

```
594 Возвращает Super::DoesSupportWorldType(WorldType) || WorldType == EWorldType::EditorPreview || WorldType == EWorldType::GamePreview || WorldType == EWorldType::GameRPC
```

<a id="sym-1273333"></a>

## UDataflowSimulationManager::Initialize

Source/Runtime/Dataflow/Simulation/Private/Dataflow/DataflowSimulationManager.cpp, строка 597 · function

```
void UDataflowSimulationManager::Initialize(FSubsystemCollectionBase & Collection)
```

Передаёт управление Super::Initialize с аргументами Collection. Сам вызов записан как отдельная инструкция.

AST · строки 597–600

```
599 Вызывает Super::Initialize(Collection)
```

<a id="sym-1273334"></a>

## UDataflowSimulationManager::Deinitialize

Source/Runtime/Dataflow/Simulation/Private/Dataflow/DataflowSimulationManager.cpp, строка 602 · function

```
void UDataflowSimulationManager::Deinitialize()
```

AST · строки 602–607

```
604 Вызывает Super::Deinitialize()
606 Вызывает CompleteSimulationTasks()
```

<a id="sym-1273335"></a>

## UE::Dataflow::RegisterDataflowSimulationNodes

Source/Runtime/Dataflow/Simulation/Private/Dataflow/DataflowSimulationNodes.cpp, строка 17 · function

```
void UE::Dataflow::RegisterDataflowSimulationNodes()
```

AST · строки 17–44

```
20 Вызывает DATAFLOW_NODE_REGISTER_CREATION_FACTORY(FGetSimulationTimeDataflowNode)
23 Вызывает DATAFLOW_NODE_REGISTER_CREATION_FACTORY(FGetPhysicsSolversDataflowNode)
24 Вызывает DATAFLOW_NODE_REGISTER_CREATION_FACTORY(FAdvancePhysicsSolversDataflowNode)
27 Вызывает DATAFLOW_NODE_REGISTER_CREATION_FACTORY(FFilterSimulationProxiesDataflowNode)
28 Вызывает DATAFLOW_NODE_REGISTER_CREATION_FACTORY(FSimulationProxiesTerminalDataflowNode)
30 Ветка препроцессора — #if UE_RIGIDPHYSICS_API_ENABLED
32   Вызывает DATAFLOW_NODE_REGISTER_CREATION_FACTORY(FRigidSceneSetupTerminalDataflowNode)
34   Вызывает DATAFLOW_NODE_REGISTER_CREATION_FACTORY(FAdvanceRigidPhysicsSolverDataflowNode)
35   Вызывает DATAFLOW_NODE_REGISTER_CREATION_FACTORY(FSceneSimulationTerminalDataflowNode)
36   Вызывает RegisterRigidPhysicsDataflowSimulationNodes()
39 Объявляет — static constexpr FLinearColor CDefaultNodeBodyTintColor = FLinearColor(0.f, 0.f, 0.0f, 0.5f);
41 Вызывает DATAFLOW_NODE_REGISTER_CREATION_FACTORY_NODE_COLORS_BY_CATEGORY("Terminal", FLinearColor(1.0f, 0.0f, 0.0f), CDefaultNodeBodyTintColor)
42 Вызывает DATAFLOW_NODE_REGISTER_CREATION_FACTORY_NODE_COLORS_BY_CATEGORY("Setup", FLinearColor(1.0f, 1.0f, 0.0f), CDefaultNodeBodyTintColor)
43 Вызывает DATAFLOW_NODE_REGISTER_CREATION_FACTORY_NODE_COLORS_BY_CATEGORY("Physics", FLinearColor(0.577580f, 0.527115f, 0.215861f), CDefaultNodeBodyTintColor)
```

<a id="sym-1273336"></a>

## FGetSimulationTimeDataflowNode::EvaluateSimulation

Source/Runtime/Dataflow/Simulation/Private/Dataflow/DataflowSimulationNodes.cpp, строка 47 · function

```
void FGetSimulationTimeDataflowNode::EvaluateSimulation(UE::Dataflow::FDataflowSimulationContext & SimulationContext,const FDataflowOutput * Output) const
```

AST · строки 47–50

```
49 Вызывает SetValue(SimulationContext, FDataflowSimulationTime(SimulationContext.GetDeltaTime(), SimulationContext.GetSimulationTime()), &SimulationTime)
```

<a id="sym-1273337"></a>

## FAdvancePhysicsSolversDataflowNode::EvaluateSimulation

Source/Runtime/Dataflow/Simulation/Private/Dataflow/DataflowSimulationNodes.cpp, строка 52 · function

```
void FAdvancePhysicsSolversDataflowNode::EvaluateSimulation(UE::Dataflow::FDataflowSimulationContext & SimulationContext,const FDataflowOutput * Output) const
```

AST · строки 52–71

```
54 Объявляет — const TArray<FDataflowSimulationProperty> SolverProperties = GetValue(SimulationContext, &PhysicsSolvers);
55 Объявляет — const float SimulationDeltaTime = GetValue(SimulationContext, &SimulationTime).DeltaTime;
57 Если (!SolverProperties.IsEmpty())
59   Перебор — for(const FDataflowSimulationProperty& SolverProperty : SolverProperties)
61     Если (SolverProperty.SimulationProxy)
63       Если (FDataflowPhysicsSolverProxy* SolverProxy = SolverProperty.SimulationProxy->AsType<FDataflowPhysicsSolverProxy>())
65         Вызывает SolverProxy->AdvanceSolverDatas(SimulationDeltaTime)
70 Вызывает SetValue(SimulationContext, SolverProperties, &PhysicsSolvers)
```

<a id="sym-1273338"></a>

## FGetPhysicsSolversDataflowNode::EvaluateSimulation

Source/Runtime/Dataflow/Simulation/Private/Dataflow/DataflowSimulationNodes.cpp, строка 73 · function

```
void FGetPhysicsSolversDataflowNode::EvaluateSimulation(UE::Dataflow::FDataflowSimulationContext & SimulationContext,const FDataflowOutput * Output) const
```

AST · строки 73–85

```
75 Объявляет — TArray<FDataflowSimulationProxy*> SimulationProxies;
76 Вызывает SimulationContext.GetSimulationProxies(FDataflowPhysicsSolverProxy::StaticStruct()->GetName(), SimulationGroups, SimulationProxies)
78 Объявляет — TArray<FDataflowSimulationProperty> SolverProperties;
79 Перебор — for(FDataflowSimulationProxy* SimulationProxy : SimulationProxies)
81   Вызывает SolverProperties.Add({SimulationProxy})
84 Вызывает SetValue(SimulationContext, SolverProperties, &PhysicsSolvers)
```

<a id="sym-1273339"></a>

## FFilterSimulationProxiesDataflowNode::EvaluateSimulation

Source/Runtime/Dataflow/Simulation/Private/Dataflow/DataflowSimulationNodes.cpp, строка 87 · function

```
void FFilterSimulationProxiesDataflowNode::EvaluateSimulation(UE::Dataflow::FDataflowSimulationContext & SimulationContext,const FDataflowOutput * Output) const
```

AST · строки 87–107

```
89 Объявляет — const TArray<FDataflowSimulationProperty> SimulationProperties = GetValue(SimulationContext, &SimulationProxies);
91 Объявляет — TArray<FDataflowSimulationProperty> FilteredProperties;
92 Если (!SimulationProperties.IsEmpty())
94   Объявляет — TBitArray<> GroupBits;
95   Вызывает SimulationContext.BuildGroupBits(SimulationGroups, GroupBits)
97   Перебор — for(const FDataflowSimulationProperty& SimulationProperty : SimulationProperties)
99     Если (SimulationProperty.SimulationProxy && SimulationProperty.SimulationProxy->HasGroupBit(GroupBits))
101       Вызывает FilteredProperties.Add({SimulationProperty.SimulationProxy})
106 Вызывает SetValue(SimulationContext, FilteredProperties, &FilteredProxies)
```

<a id="sym-1273340"></a>

## FSimulationProxiesTerminalDataflowNode::EvaluateSimulation

Source/Runtime/Dataflow/Simulation/Private/Dataflow/DataflowSimulationNodes.cpp, строка 109 · function

```
void FSimulationProxiesTerminalDataflowNode::EvaluateSimulation(UE::Dataflow::FDataflowSimulationContext & SimulationContext,const FDataflowOutput * Output) const
```

AST · строки 109–112

```
111 Объявляет — const TArray<FDataflowSimulationProperty> SolverProperties = GetValue(SimulationContext, &SimulationProxies);
```

<a id="sym-1273341"></a>

## FAdvanceRigidPhysicsSolverDataflowNode::EvaluateSimulation

Source/Runtime/Dataflow/Simulation/Private/Dataflow/DataflowSimulationNodes.cpp, строка 114 · function

```
void FAdvanceRigidPhysicsSolverDataflowNode::EvaluateSimulation(UE::Dataflow::FDataflowSimulationContext & SimulationContext,const FDataflowOutput * Output) const
```

AST · строки 114–132

```
116 Ветка препроцессора — #if UE_RIGIDPHYSICS_API_ENABLED
117   Объявляет — const FRigidPhysicsSceneDataflowState InRigidState = GetValue(SimulationContext, &State);
119   Объявляет — const float SimulationDeltaTime = GetValue(SimulationContext, &SimulationTime).DeltaTime;
121   Если (FRigidPhysicsSceneDataflowState* RigidState = SimulationContext.GetRigidState())
123     Если (UE::Physics::FRigidContextGameRW Context = RigidState->Handle.LockRW())
125       Вызывает Context->StartTick(SimulationDeltaTime)
126       Вызывает Context->EndTick()
130   Вызывает SetValue(SimulationContext, InRigidState, &State)
```

<a id="sym-1273342"></a>

## FSceneSimulationTerminalDataflowNode::EvaluateSimulation

Source/Runtime/Dataflow/Simulation/Private/Dataflow/DataflowSimulationNodes.cpp, строка 134 · function

```
void FSceneSimulationTerminalDataflowNode::EvaluateSimulation(UE::Dataflow::FDataflowSimulationContext & SimulationContext,const FDataflowOutput * Output) const
```

AST · строки 134–139

```
136 Ветка препроцессора — #if UE_RIGIDPHYSICS_API_ENABLED
137   Объявляет — FRigidPhysicsSceneDataflowState InState = GetValue(SimulationContext, &State);
```

<a id="sym-1273343"></a>

## FRigidSceneSetupTerminalDataflowNode::EvaluateSimulation

Source/Runtime/Dataflow/Simulation/Private/Dataflow/DataflowSimulationNodes.cpp, строка 141 · function

```
void FRigidSceneSetupTerminalDataflowNode::EvaluateSimulation(UE::Dataflow::FDataflowSimulationContext & SimulationContext,const FDataflowOutput * Output) const
```

AST · строки 141–147

```
143 Ветка препроцессора — #if UE_RIGIDPHYSICS_API_ENABLED
144   Объявляет — FRigidPhysicsSceneDataflowState InState = GetValue(SimulationContext, &State);
145   Записывает в *SimulationContext.GetRigidState() значение InState
```

<a id="sym-1273344"></a>

## IDataflowSimulationPlugin::StartupModule

Source/Runtime/Dataflow/Simulation/Private/Dataflow/DataflowSimulationPlugin.cpp, строка 11 · function

```
void IDataflowSimulationPlugin::StartupModule()
```

AST · строки 11–25

```
13 Вызывает UE::Dataflow::RegisterDataflowSimulationNodes()
15 Вызывает UE::Dataflow::RegisterNodeFilter(FDataflowSimulationNode::StaticType())
16 Вызывает UE::Dataflow::RegisterNodeFilter(FDataflowInvalidNode::StaticType())
17 Вызывает UE::Dataflow::RegisterNodeFilter(FDataflowExecutionNode::StaticType())
19 Ветка препроцессора — #if UE_RIGIDPHYSICS_API_ENABLED
20   Вызывает UE::Dataflow::RegisterNodeFilter(FRigidSceneSetupTerminalDataflowNode::StaticType())
21   Вызывает UE::Dataflow::RegisterNodeFilter(FSceneSimulationTerminalDataflowNode::StaticType())
24 Вызывает UDataflowSimulationManager::OnStartup()
```

<a id="sym-1273345"></a>

## IDataflowSimulationPlugin::ShutdownModule

Source/Runtime/Dataflow/Simulation/Private/Dataflow/DataflowSimulationPlugin.cpp, строка 27 · function

```
void IDataflowSimulationPlugin::ShutdownModule()
```

Передаёт управление UDataflowSimulationManager::OnShutdown без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 27–30

```
29 Вызывает UDataflowSimulationManager::OnShutdown()
```

<a id="sym-1273346"></a>

## IDataflowSimulationPlugin::StartupModule

Source/Runtime/Dataflow/Simulation/Private/Dataflow/DataflowSimulationPlugin.h, строка 14 · prototype

```
void IDataflowSimulationPlugin::StartupModule()
```

[Разбор связанной реализации](symbols-1274.md#sym-1273344)

<a id="sym-1273347"></a>

## IDataflowSimulationPlugin::ShutdownModule

Source/Runtime/Dataflow/Simulation/Private/Dataflow/DataflowSimulationPlugin.h, строка 15 · prototype

```
void IDataflowSimulationPlugin::ShutdownModule()
```

[Разбор связанной реализации](symbols-1274.md#sym-1273345)

<a id="sym-1273348"></a>

## FDataflowSimulationProxy::SetSimulationGroups

Source/Runtime/Dataflow/Simulation/Private/Dataflow/DataflowSimulationProxy.cpp, строка 7 · function

```
void FDataflowSimulationProxy::SetSimulationGroups(const TSet<FString> & InSimulationGroups)
```

Выполняет присваивание SimulationGroups из InSimulationGroups. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 7–10

```
9 Записывает в SimulationGroups значение InSimulationGroups
```

<a id="sym-1273349"></a>

## FDataflowSimulationProxy::HasSimulationGroup

Source/Runtime/Dataflow/Simulation/Private/Dataflow/DataflowSimulationProxy.cpp, строка 12 · function

```
bool FDataflowSimulationProxy::HasSimulationGroup(const FString & SimulationGroup) const
```

AST · строки 12–15

```
14 Возвращает (SimulationGroups.Find(SimulationGroup) != nullptr)
```

<a id="sym-1273350"></a>

## FDataflowSimulationProxy::HasGroupBit

Source/Runtime/Dataflow/Simulation/Private/Dataflow/DataflowSimulationProxy.cpp, строка 17 · function

```
bool FDataflowSimulationProxy::HasGroupBit(const TBitArray<> & SimulationBits) const
```

AST · строки 17–21

```
19 Объявляет — const TBitArray<> CommonGroups = TBitArray<>::BitwiseAND(GroupBits, SimulationBits, EBitwiseOperatorFlags::MinSize);
20 Возвращает (CommonGroups.CountSetBits() != 0)
```

<a id="sym-1273351"></a>

## UE::Dataflow::EvaluateSimulationGraph

Source/Runtime/Dataflow/Simulation/Private/Dataflow/DataflowSimulationUtils.cpp, строка 12 · function

```
void UE::Dataflow::EvaluateSimulationGraph(const TObjectPtr<UDataflow> & SimulationGraph,const TSharedPtr<FDataflowSimulationContext> & SimulationContext,const float DeltaTime,const float SimulationTime)
```

AST · строки 12–37

```
15 Если (SimulationContext.IsValid())
17   Вызывает SimulationContext->SetTimingInfos(DeltaTime, SimulationTime)
19   Если (SimulationGraph)
21     Если (const TSharedPtr<UE::Dataflow::FGraph> DataflowGraph = SimulationGraph->GetDataflow())
24       Перебор — for(const TSharedPtr<FDataflowNode>& InvalidNode : DataflowGraph->GetFilteredNodes(FDataflowInvalidNode::StaticType()))
26         Вызывает InvalidNode->Invalidate()
30       Перебор — for(const TSharedPtr<FDataflowNode>& ExecutionNode : DataflowGraph->GetFilteredNodes(FDataflowExecutionNode::StaticType()))
32         Вызывает SimulationContext->Evaluate(ExecutionNode.Get(), nullptr)
```

<a id="sym-1273352"></a>

## FDataflowCollisionObjectProxy::FDataflowCollisionObjectProxy

Source/Runtime/Dataflow/Simulation/Private/Dataflow/Interfaces/DataflowCollisionObject.cpp, строка 7 · function

```
FDataflowCollisionObjectProxy::FDataflowCollisionObjectProxy()
```

AST · строки 7–8

```
8 Пустое тело функции.
```

<a id="sym-1273353"></a>

## IDataflowCollisionObjectInterface::IDataflowCollisionObjectInterface

Source/Runtime/Dataflow/Simulation/Private/Dataflow/Interfaces/DataflowCollisionObject.cpp, строка 10 · function

```
IDataflowCollisionObjectInterface::IDataflowCollisionObjectInterface()
```

AST · строки 10–11

```
11 Пустое тело функции.
```

<a id="sym-1273354"></a>

## FDataflowConstraintObjectProxy::FDataflowConstraintObjectProxy

Source/Runtime/Dataflow/Simulation/Private/Dataflow/Interfaces/DataflowConstraintObject.cpp, строка 7 · function

```
FDataflowConstraintObjectProxy::FDataflowConstraintObjectProxy()
```

AST · строки 7–8

```
8 Пустое тело функции.
```

<a id="sym-1273355"></a>

## IDataflowConstraintObjectInterface::IDataflowConstraintObjectInterface

Source/Runtime/Dataflow/Simulation/Private/Dataflow/Interfaces/DataflowConstraintObject.cpp, строка 10 · function

```
IDataflowConstraintObjectInterface::IDataflowConstraintObjectInterface()
```

AST · строки 10–11

```
11 Пустое тело функции.
```

<a id="sym-1273356"></a>

## FDataflowPhysicsObjectProxy::FDataflowPhysicsObjectProxy

Source/Runtime/Dataflow/Simulation/Private/Dataflow/Interfaces/DataflowPhysicsObject.cpp, строка 7 · function

```
FDataflowPhysicsObjectProxy::FDataflowPhysicsObjectProxy()
```

AST · строки 7–8

```
8 Пустое тело функции.
```

<a id="sym-1273357"></a>

## IDataflowPhysicsObjectInterface::IDataflowPhysicsObjectInterface

Source/Runtime/Dataflow/Simulation/Private/Dataflow/Interfaces/DataflowPhysicsObject.cpp, строка 10 · function

```
IDataflowPhysicsObjectInterface::IDataflowPhysicsObjectInterface()
```

AST · строки 10–11

```
11 Пустое тело функции.
```

<a id="sym-1273358"></a>

## FDataflowPhysicsSolverProxy::FDataflowPhysicsSolverProxy

Source/Runtime/Dataflow/Simulation/Private/Dataflow/Interfaces/DataflowPhysicsSolver.cpp, строка 7 · function

```
FDataflowPhysicsSolverProxy::FDataflowPhysicsSolverProxy()
```

AST · строки 7–8

```
8 Пустое тело функции.
```

<a id="sym-1273359"></a>

## IDataflowPhysicsSolverInterface::IDataflowPhysicsSolverInterface

Source/Runtime/Dataflow/Simulation/Private/Dataflow/Interfaces/DataflowPhysicsSolver.cpp, строка 10 · function

```
IDataflowPhysicsSolverInterface::IDataflowPhysicsSolverInterface()
```

AST · строки 10–11

```
11 Пустое тело функции.
```

<a id="sym-1273360"></a>

## RegisterRigidPhysicsDataflowSimulationNodes

Source/Runtime/Dataflow/Simulation/Private/Dataflow/RigidPhysicsDataflowNodes.cpp, строка 16 · function

```
void RegisterRigidPhysicsDataflowSimulationNodes()
```

AST · строки 16–21

```
18 Ветка препроцессора — #if UE_RIGIDPHYSICS_API_ENABLED
19   Вызывает DATAFLOW_NODE_REGISTER_CREATION_FACTORY(FRigidSceneSetupDataflowNode)
```

<a id="sym-1273361"></a>

## FRigidSceneSetupDataflowNode::Evaluate

Source/Runtime/Dataflow/Simulation/Private/Dataflow/RigidPhysicsDataflowNodes.cpp, строка 23 · function

```
void FRigidSceneSetupDataflowNode::Evaluate(UE::Dataflow::FContext & Context,const FDataflowOutput * Output) const
```

AST · строки 23–42

```
25 Ветка препроцессора — #if UE_RIGIDPHYSICS_API_ENABLED
26   Объявляет — using namespace Chaos;
27   Объявляет — using namespace Chaos::Rigids::Async;
28   Объявляет — using namespace UE::Physics;
30   Если (Context.IsA(UE::Dataflow::FDataflowSimulationContext::StaticType()))
32     Объявляет — UE::Dataflow::FDataflowSimulationContext& SimulationContext = StaticCast<UE::Dataflow::FDataflowSimulationContext&>(Context);
33     Если (Output->IsA(&State))
35       Объявляет — FRigidPhysicsSceneDataflowState InState;
36       Объявляет — FRigidPhysicsService& Service = FRigidPhysicsService::GetInstance();
37       Записывает в InState.Handle значение Service.CreateScene(FRigidDebugName(SimulationContext.GetRigidSceneName()))
38       Вызывает SetValue(SimulationContext, InState, &State)
```

<a id="sym-1273362"></a>

## UE::Dataflow::TSimulationContext::DATAFLOW_CONTEXT_INTERNAL

Source/Runtime/Dataflow/Simulation/Public/Dataflow/DataflowSimulationContext.h, строка 21 · prototype

```
UE::Dataflow::TSimulationContext::DATAFLOW_CONTEXT_INTERNAL(UE::Dataflow::TEngineContext<Base>,TSimulationContext)
```

[Одноимённые определения макроса](macros.md#macro-223)

<a id="sym-1273363"></a>

## UE::Dataflow::TSimulationContext::TSimulationContext

Source/Runtime/Dataflow/Simulation/Public/Dataflow/DataflowSimulationContext.h, строка 23 · function

```
UE::Dataflow::TSimulationContext::TSimulationContext(const TObjectPtr<UObject> & InOwner)
```

AST · строки 23–25

```
24 Инициализирует — : Super(InOwner)
25 Пустое тело функции.
```

<a id="sym-1273364"></a>

## UE::Dataflow::TSimulationContext::~TSimulationContext

Source/Runtime/Dataflow/Simulation/Public/Dataflow/DataflowSimulationContext.h, строка 27 · prototype

```
UE::Dataflow::TSimulationContext::~TSimulationContext()
```

Явное объявление · строки 27–27

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-1273365"></a>

## UE::Dataflow::TSimulationContext::SetTimingInfos

Source/Runtime/Dataflow/Simulation/Public/Dataflow/DataflowSimulationContext.h, строка 30 · function

```
void UE::Dataflow::TSimulationContext::SetTimingInfos(const float DeltaSeconds,const float TimeSeconds)
```

AST · строки 30–30

```
30 Записывает в DeltaTime значение DeltaSeconds
30 Записывает в SimulationTime значение TimeSeconds
```

<a id="sym-1273366"></a>

## UE::Dataflow::TSimulationContext::GetDeltaTime

Source/Runtime/Dataflow/Simulation/Public/Dataflow/DataflowSimulationContext.h, строка 33 · function

```
float UE::Dataflow::TSimulationContext::GetDeltaTime() const
```

AST · строки 33–33

```
33 Возвращает DeltaTime
```

<a id="sym-1273367"></a>

## UE::Dataflow::TSimulationContext::GetSimulationTime

Source/Runtime/Dataflow/Simulation/Public/Dataflow/DataflowSimulationContext.h, строка 36 · function

```
float UE::Dataflow::TSimulationContext::GetSimulationTime() const
```

AST · строки 36–36

```
36 Возвращает SimulationTime
```

<a id="sym-1273368"></a>

## UE::Dataflow::TSimulationContext::GetTypedProxies

Source/Runtime/Dataflow/Simulation/Public/Dataflow/DataflowSimulationContext.h, строка 40 · prototype

```
void UE::Dataflow::TSimulationContext::GetTypedProxies(TArray<ProxyType * > & FilteredProxies) const
```

[Разбор связанной реализации](symbols-1274.md#sym-1273383)

Комментарий исходника

```
Get the typed proxies
```

<a id="sym-1273369"></a>

## UE::Dataflow::TSimulationContext::GetSimulationProxies

Source/Runtime/Dataflow/Simulation/Public/Dataflow/DataflowSimulationContext.h, строка 43 · prototype

```
void UE::Dataflow::TSimulationContext::GetSimulationProxies(const FString & ProxyType,const TArray<FString> & SimulationGroups,TArray<FDataflowSimulationProxy * > & FilteredProxies) const
```

[Разбор связанной реализации](symbols-1274.md#sym-1273283)

Комментарий исходника

```
Filter the physics solvers matching the groups
```

<a id="sym-1273370"></a>

## UE::Dataflow::TSimulationContext::AddSimulationProxy

Source/Runtime/Dataflow/Simulation/Public/Dataflow/DataflowSimulationContext.h, строка 46 · prototype

```
void UE::Dataflow::TSimulationContext::AddSimulationProxy(const FString & ProxyType,FDataflowSimulationProxy * SimulationProxy)
```

[Разбор связанной реализации](symbols-1274.md#sym-1273286)

Комментарий исходника

```
Add simulation proxy to the context
```

<a id="sym-1273371"></a>

## UE::Dataflow::TSimulationContext::RemoveSimulationProxy

Source/Runtime/Dataflow/Simulation/Public/Dataflow/DataflowSimulationContext.h, строка 49 · prototype

```
void UE::Dataflow::TSimulationContext::RemoveSimulationProxy(const FString & ProxyType,const FDataflowSimulationProxy * SimulationProxy)
```

[Разбор связанной реализации](symbols-1274.md#sym-1273287)

Комментарий исходника

```
Remove simulation proxy from the context
```

<a id="sym-1273372"></a>

## UE::Dataflow::TSimulationContext::ResetSimulationProxies

Source/Runtime/Dataflow/Simulation/Public/Dataflow/DataflowSimulationContext.h, строка 52 · prototype

```
void UE::Dataflow::TSimulationContext::ResetSimulationProxies()
```

[Разбор связанной реализации](symbols-1274.md#sym-1273288)

Комментарий исходника

```
Reset all the simulation proxies
```

<a id="sym-1273373"></a>

## UE::Dataflow::TSimulationContext::NumSimulationProxies

Source/Runtime/Dataflow/Simulation/Public/Dataflow/DataflowSimulationContext.h, строка 55 · prototype

```
int32 UE::Dataflow::TSimulationContext::NumSimulationProxies(const FString & ProxyType) const
```

[Разбор связанной реализации](symbols-1274.md#sym-1273289)

Комментарий исходника

```
Return the number of physics solvers
```

<a id="sym-1273374"></a>

## UE::Dataflow::TSimulationContext::RegisterProxyGroups

Source/Runtime/Dataflow/Simulation/Public/Dataflow/DataflowSimulationContext.h, строка 58 · prototype

```
void UE::Dataflow::TSimulationContext::RegisterProxyGroups()
```

[Разбор связанной реализации](symbols-1274.md#sym-1273285)

Комментарий исходника

```
Register all the proxy groups used in the proxy
```

<a id="sym-1273375"></a>

## UE::Dataflow::TSimulationContext::BuildGroupBits

Source/Runtime/Dataflow/Simulation/Public/Dataflow/DataflowSimulationContext.h, строка 61 · prototype

```
void UE::Dataflow::TSimulationContext::BuildGroupBits(const TArray<FString> & SimulationGroups,TBitArray<> & GroupBits) const
```

[Разбор связанной реализации](symbols-1274.md#sym-1273284)

Комментарий исходника

```
Build group bits based on the string array
```

<a id="sym-1273376"></a>

## UE::Dataflow::TSimulationContext::GetRigidState

Source/Runtime/Dataflow/Simulation/Public/Dataflow/DataflowSimulationContext.h, строка 65 · prototype

```
UE_INTERNAL FRigidPhysicsSceneDataflowState * UE::Dataflow::TSimulationContext::GetRigidState()
```

Комментарий исходника

```
Return state associated with the rigids dataflow simulation
```

<a id="sym-1273377"></a>

## UE::Dataflow::TSimulationContext::SetRigidSceneName

Source/Runtime/Dataflow/Simulation/Public/Dataflow/DataflowSimulationContext.h, строка 68 · prototype

```
UE_INTERNAL void UE::Dataflow::TSimulationContext::SetRigidSceneName(const FString & InSceneName)
```

Комментарий исходника

```
Set the name of scene created through the rigids dataflow
```

<a id="sym-1273378"></a>

## UE::Dataflow::TSimulationContext::GetRigidSceneName

Source/Runtime/Dataflow/Simulation/Public/Dataflow/DataflowSimulationContext.h, строка 71 · prototype

```
UE_INTERNAL const FString & UE::Dataflow::TSimulationContext::GetRigidSceneName()
```

Комментарий исходника

```
Get the name of scene created through the rigids dataflow
```

<a id="sym-1273379"></a>

## UE::Dataflow::TSimulationContext::PushIterationIndex

Source/Runtime/Dataflow/Simulation/Public/Dataflow/DataflowSimulationContext.h, строка 75 · function

```
void UE::Dataflow::TSimulationContext::PushIterationIndex()
```

Передаёт управление IterationIndices.Push с аргументами 0. Сам вызов записан как отдельная инструкция.

AST · строки 75–78

```
77 Вызывает IterationIndices.Push(0)
```

<a id="sym-1273380"></a>

## UE::Dataflow::TSimulationContext::PopIterationIndex

Source/Runtime/Dataflow/Simulation/Public/Dataflow/DataflowSimulationContext.h, строка 81 · function

```
void UE::Dataflow::TSimulationContext::PopIterationIndex()
```

Передаёт управление IterationIndices.Pop без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 81–84

```
83 Вызывает IterationIndices.Pop()
```

<a id="sym-1273381"></a>

## UE::Dataflow::TSimulationContext::SetIterationIndex

Source/Runtime/Dataflow/Simulation/Public/Dataflow/DataflowSimulationContext.h, строка 87 · function

```
void UE::Dataflow::TSimulationContext::SetIterationIndex(const int32 IterationIndex)
```

AST · строки 87–90

```
89 Записывает в IterationIndices.Last() значение IterationIndex
```

<a id="sym-1273382"></a>

## UE::Dataflow::TSimulationContext::GetIterationIndex

Source/Runtime/Dataflow/Simulation/Public/Dataflow/DataflowSimulationContext.h, строка 93 · function

```
int32 UE::Dataflow::TSimulationContext::GetIterationIndex()
```

Возвращает результат IterationIndices.Last без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 93–96

```
95 Возвращает IterationIndices.Last()
```

<a id="sym-1273383"></a>

## UE::Dataflow::TSimulationContext::GetTypedProxies

Source/Runtime/Dataflow/Simulation/Public/Dataflow/DataflowSimulationContext.h, строка 123 · function

```
void UE::Dataflow::TSimulationContext::GetTypedProxies(TArray<ProxyType * > & FilteredProxies) const
```

AST · строки 123–135

```
125 Если (const TSet<FDataflowSimulationProxy*>* TypedProxies = SimulationProxies.Find(ProxyType::StaticStruct()->GetName()))
127   Перебор — for(FDataflowSimulationProxy* SimulationProxy : *TypedProxies)
129     Если (SimulationProxy)
131       Вызывает FilteredProxies.Add(SimulationProxy->AsType<ProxyType>())
```

<a id="sym-1273384"></a>

## IDataflowSimulationInterface::IDataflowSimulationInterface

Source/Runtime/Dataflow/Simulation/Public/Dataflow/DataflowSimulationInterface.h, строка 46 · function

```
IDataflowSimulationInterface::IDataflowSimulationInterface()
```

AST · строки 46–46

```
46 Пустое тело функции.
```

<a id="sym-1273385"></a>

## IDataflowSimulationInterface::GetSimulationAsset

Source/Runtime/Dataflow/Simulation/Public/Dataflow/DataflowSimulationInterface.h, строка 49 · prototype

```
FDataflowSimulationAsset & IDataflowSimulationInterface::GetSimulationAsset()
```

Явное объявление · строки 49–49

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1273386"></a>

## IDataflowSimulationInterface::GetSimulationAsset

Source/Runtime/Dataflow/Simulation/Public/Dataflow/DataflowSimulationInterface.h, строка 52 · prototype

```
const FDataflowSimulationAsset & IDataflowSimulationInterface::GetSimulationAsset() const
```

Явное объявление · строки 52–52

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1273387"></a>

## IDataflowSimulationInterface::BuildSimulationProxy

Source/Runtime/Dataflow/Simulation/Public/Dataflow/DataflowSimulationInterface.h, строка 55 · prototype

```
void IDataflowSimulationInterface::BuildSimulationProxy()
```

Явное объявление · строки 55–55

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1273388"></a>

## IDataflowSimulationInterface::ResetSimulationProxy

Source/Runtime/Dataflow/Simulation/Public/Dataflow/DataflowSimulationInterface.h, строка 58 · prototype

```
void IDataflowSimulationInterface::ResetSimulationProxy()
```

Явное объявление · строки 58–58

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1273389"></a>

## IDataflowSimulationInterface::GetSimulationProxy

Source/Runtime/Dataflow/Simulation/Public/Dataflow/DataflowSimulationInterface.h, строка 61 · prototype

```
const FDataflowSimulationProxy * IDataflowSimulationInterface::GetSimulationProxy() const
```

Явное объявление · строки 61–61

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1273390"></a>

## IDataflowSimulationInterface::GetSimulationProxy

Source/Runtime/Dataflow/Simulation/Public/Dataflow/DataflowSimulationInterface.h, строка 64 · prototype

```
FDataflowSimulationProxy * IDataflowSimulationInterface::GetSimulationProxy()
```

Явное объявление · строки 64–64

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1273391"></a>

## IDataflowSimulationInterface::GetSimulationName

Source/Runtime/Dataflow/Simulation/Public/Dataflow/DataflowSimulationInterface.h, строка 67 · prototype

```
FString IDataflowSimulationInterface::GetSimulationName() const
```

Явное объявление · строки 67–67

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1273392"></a>

## IDataflowSimulationInterface::PreProcessSimulation

Source/Runtime/Dataflow/Simulation/Public/Dataflow/DataflowSimulationInterface.h, строка 70 · function

```
void IDataflowSimulationInterface::PreProcessSimulation(const float DeltaTime)
```

Границы Ctags · строки 70–70

```
70 Пустое тело функции.
```

<a id="sym-1273393"></a>

## IDataflowSimulationInterface::WriteToSimulation

Source/Runtime/Dataflow/Simulation/Public/Dataflow/DataflowSimulationInterface.h, строка 73 · function

```
void IDataflowSimulationInterface::WriteToSimulation(const float DeltaTime,const bool bAsyncTask)
```

Границы Ctags · строки 73–73

```
73 Пустое тело функции.
```

<a id="sym-1273394"></a>

## IDataflowSimulationInterface::ReadFromSimulation

Source/Runtime/Dataflow/Simulation/Public/Dataflow/DataflowSimulationInterface.h, строка 76 · function

```
void IDataflowSimulationInterface::ReadFromSimulation(const float DeltaTime,const bool bAsyncTask)
```

Границы Ctags · строки 76–76

```
76 Пустое тело функции.
```

<a id="sym-1273395"></a>

## IDataflowSimulationInterface::ReadRestartData

Source/Runtime/Dataflow/Simulation/Public/Dataflow/DataflowSimulationInterface.h, строка 79 · function

```
void IDataflowSimulationInterface::ReadRestartData()
```

Границы Ctags · строки 79–79

```
79 Пустое тело функции.
```

<a id="sym-1273396"></a>

## IDataflowSimulationInterface::PostProcessSimulation

Source/Runtime/Dataflow/Simulation/Public/Dataflow/DataflowSimulationInterface.h, строка 82 · function

```
void IDataflowSimulationInterface::PostProcessSimulation(const float DeltaTime)
```

Границы Ctags · строки 82–82

```
82 Пустое тело функции.
```

<a id="sym-1273397"></a>

## IDataflowSimulationInterface::GetSimulationType

Source/Runtime/Dataflow/Simulation/Public/Dataflow/DataflowSimulationInterface.h, строка 85 · function

```
FString IDataflowSimulationInterface::GetSimulationType() const
```

Возвращает результат TEXT с аргументами "". Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 85–85

```
85 Возвращает TEXT("")
```

<a id="sym-1273398"></a>

## IDataflowSimulationInterface::RegisterManagerInterface

Source/Runtime/Dataflow/Simulation/Public/Dataflow/DataflowSimulationInterface.h, строка 88 · prototype

```
UE_API void IDataflowSimulationInterface::RegisterManagerInterface(const TObjectPtr<UWorld> & SimulationWorld)
```

[Разбор связанной реализации](symbols-1274.md#sym-1273293)

Комментарий исходника

```
Register simulation interface solver to manager
```

<a id="sym-1273399"></a>

## IDataflowSimulationInterface::UnregisterManagerInterface

Source/Runtime/Dataflow/Simulation/Public/Dataflow/DataflowSimulationInterface.h, строка 91 · prototype

```
UE_API void IDataflowSimulationInterface::UnregisterManagerInterface(const TObjectPtr<UWorld> & SimulationWorld) const
```

[Разбор связанной реализации](symbols-1274.md#sym-1273295)

Комментарий исходника

```
Unregister simulation interface from the manager
```

<a id="sym-1273400"></a>

## IDataflowSimulationInterface::IsInterfaceRegistered

Source/Runtime/Dataflow/Simulation/Public/Dataflow/DataflowSimulationInterface.h, строка 94 · prototype

```
UE_API bool IDataflowSimulationInterface::IsInterfaceRegistered(const TObjectPtr<UWorld> & SimulationWorld) const
```

[Разбор связанной реализации](symbols-1274.md#sym-1273294)

Комментарий исходника

```
Check if the interface has been registered to the manager
```

<a id="sym-1273401"></a>

## UE::Dataflow::Private::FDataflowSimulationData::IsEmpty

Source/Runtime/Dataflow/Simulation/Public/Dataflow/DataflowSimulationManager.h, строка 33 · function

```
bool UE::Dataflow::Private::FDataflowSimulationData::IsEmpty() const
```

AST · строки 33–43

```
35 Перебор — for(const TPair<FString, TSet<IDataflowSimulationInterface*>>& InterfacesPair : SimulationInterfaces)
37   Если (!InterfacesPair.Value.IsEmpty())
39     Возвращает false
42 Возвращает true
```

<a id="sym-1273402"></a>

## UE::Dataflow::RegisterSimulationInterface

Source/Runtime/Dataflow/Simulation/Public/Dataflow/DataflowSimulationManager.h, строка 46 · prototype

```
void UE::Dataflow::RegisterSimulationInterface(const TObjectPtr<UObject> & SimulationObject)
```

[Разбор связанной реализации](symbols-1274.md#sym-1273304)

<a id="sym-1273403"></a>

## UE::Dataflow::UnregisterSimulationInterface

Source/Runtime/Dataflow/Simulation/Public/Dataflow/DataflowSimulationManager.h, строка 47 · prototype

```
void UE::Dataflow::UnregisterSimulationInterface(const TObjectPtr<UObject> & SimulationObject)
```

[Разбор связанной реализации](symbols-1274.md#sym-1273305)

<a id="sym-1273404"></a>

## UDataflowSimulationManager::UDataflowSimulationManager

Source/Runtime/Dataflow/Simulation/Public/Dataflow/DataflowSimulationManager.h, строка 56 · prototype

```
UE_API UDataflowSimulationManager::UDataflowSimulationManager()
```

[Разбор связанной реализации](symbols-1274.md#sym-1273306)

<a id="sym-1273405"></a>

## UDataflowSimulationManager::~UDataflowSimulationManager

Source/Runtime/Dataflow/Simulation/Public/Dataflow/DataflowSimulationManager.h, строка 57 · prototype

```
UDataflowSimulationManager::~UDataflowSimulationManager()
```

Явное объявление · строки 57–57

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-1273406"></a>

## UDataflowSimulationManager::OnStartup

Source/Runtime/Dataflow/Simulation/Public/Dataflow/DataflowSimulationManager.h, строка 60 · prototype

```
UE_API void UDataflowSimulationManager::OnStartup()
```

[Разбор связанной реализации](symbols-1274.md#sym-1273310)

Комментарий исходника

```
Static function to add world delegates
```

<a id="sym-1273407"></a>

## UDataflowSimulationManager::OnShutdown

Source/Runtime/Dataflow/Simulation/Public/Dataflow/DataflowSimulationManager.h, строка 63 · prototype

```
UE_API void UDataflowSimulationManager::OnShutdown()
```

[Разбор связанной реализации](symbols-1274.md#sym-1273315)

Комментарий исходника

```
Static function to remove world delegates
```

<a id="sym-1273408"></a>

## UDataflowSimulationManager::Tick

Source/Runtime/Dataflow/Simulation/Public/Dataflow/DataflowSimulationManager.h, строка 66 · prototype

```
UE_API void UDataflowSimulationManager::Tick(float DeltaTime)
```

[Разбор связанной реализации](symbols-1274.md#sym-1273307)

Комментарий исходника

```
Begin FTickableGameObject overrides
```

<a id="sym-1273409"></a>

## UDataflowSimulationManager::IsTickableInEditor

Source/Runtime/Dataflow/Simulation/Public/Dataflow/DataflowSimulationManager.h, строка 67 · function

```
bool UDataflowSimulationManager::IsTickableInEditor() const
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 67–67

```
67 Возвращает true
```

<a id="sym-1273410"></a>

## UDataflowSimulationManager::GetTickableTickType

Source/Runtime/Dataflow/Simulation/Public/Dataflow/DataflowSimulationManager.h, строка 68 · prototype

```
UE_API ETickableTickType UDataflowSimulationManager::GetTickableTickType() const
```

[Разбор связанной реализации](symbols-1274.md#sym-1273330)

<a id="sym-1273411"></a>

## UDataflowSimulationManager::DoesSupportWorldType

Source/Runtime/Dataflow/Simulation/Public/Dataflow/DataflowSimulationManager.h, строка 69 · prototype

```
UE_API bool UDataflowSimulationManager::DoesSupportWorldType(const EWorldType::Type WorldType) const
```

[Разбор связанной реализации](symbols-1274.md#sym-1273332)

<a id="sym-1273412"></a>

## UDataflowSimulationManager::GetStatId

Source/Runtime/Dataflow/Simulation/Public/Dataflow/DataflowSimulationManager.h, строка 70 · prototype

```
UE_API TStatId UDataflowSimulationManager::GetStatId() const
```

[Разбор связанной реализации](symbols-1274.md#sym-1273331)

<a id="sym-1273413"></a>

## UDataflowSimulationManager::Initialize

Source/Runtime/Dataflow/Simulation/Public/Dataflow/DataflowSimulationManager.h, строка 74 · prototype

```
UE_API void UDataflowSimulationManager::Initialize(FSubsystemCollectionBase & Collection)
```

[Разбор связанной реализации](symbols-1274.md#sym-1273333)

Комментарий исходника

```
Begin USubsystem overrides
```

<a id="sym-1273414"></a>

## UDataflowSimulationManager::Deinitialize

Source/Runtime/Dataflow/Simulation/Public/Dataflow/DataflowSimulationManager.h, строка 75 · prototype

```
UE_API void UDataflowSimulationManager::Deinitialize()
```

[Разбор связанной реализации](symbols-1274.md#sym-1273334)

<a id="sym-1273415"></a>

## UDataflowSimulationManager::AdvanceSimulationProxies

Source/Runtime/Dataflow/Simulation/Public/Dataflow/DataflowSimulationManager.h, строка 79 · prototype

```
UE_API void UDataflowSimulationManager::AdvanceSimulationProxies(const float DeltaTime,const float SimulationTime)
```

[Разбор связанной реализации](symbols-1274.md#sym-1273323)

Комментарий исходника

```
Advance in time the registered simulation data (PT)
```

<a id="sym-1273416"></a>

## UDataflowSimulationManager::HasSimulationInterface

Source/Runtime/Dataflow/Simulation/Public/Dataflow/DataflowSimulationManager.h, строка 82 · prototype

```
UE_API bool UDataflowSimulationManager::HasSimulationInterface(const IDataflowSimulationInterface * SimulationInterface) const
```

[Разбор связанной реализации](symbols-1274.md#sym-1273327)

Комментарий исходника

```
Check if the manager has a simulation interface
```

<a id="sym-1273417"></a>

## UDataflowSimulationManager::AddSimulationInterface

Source/Runtime/Dataflow/Simulation/Public/Dataflow/DataflowSimulationManager.h, строка 85 · prototype

```
UE_API void UDataflowSimulationManager::AddSimulationInterface(IDataflowSimulationInterface * SimulationInterface)
```

[Разбор связанной реализации](symbols-1274.md#sym-1273328)

Комментарий исходника

```
Add a dataflow simulation interface to the manager
```

<a id="sym-1273418"></a>

## UDataflowSimulationManager::RemoveSimulationInterface

Source/Runtime/Dataflow/Simulation/Public/Dataflow/DataflowSimulationManager.h, строка 88 · prototype

```
UE_API void UDataflowSimulationManager::RemoveSimulationInterface(const IDataflowSimulationInterface * SimulationInterface)
```

[Разбор связанной реализации](symbols-1274.md#sym-1273329)

Комментарий исходника

```
Remove a dataflow simulation interface from the manager
```

<a id="sym-1273419"></a>

## UDataflowSimulationManager::ReadSimulationInterfaces

Source/Runtime/Dataflow/Simulation/Public/Dataflow/DataflowSimulationManager.h, строка 91 · prototype

```
UE_API void UDataflowSimulationManager::ReadSimulationInterfaces(const float DeltaTime,const bool bAsyncTask)
```

[Разбор связанной реализации](symbols-1274.md#sym-1273318)

Комментарий исходника

```
Read the simulation interfaces and Write all the data to the simulation proxies (to be send from GT->PT)
```

<a id="sym-1273420"></a>

## UDataflowSimulationManager::WriteSimulationInterfaces

Source/Runtime/Dataflow/Simulation/Public/Dataflow/DataflowSimulationManager.h, строка 94 · prototype

```
UE_API void UDataflowSimulationManager::WriteSimulationInterfaces(const float DeltaTime,const bool bAsyncTask)
```

[Разбор связанной реализации](symbols-1274.md#sym-1273321)

Комментарий исходника

```
Read all the data from the simulation proxies and write the result onto the interfaces (received from PT->GT)
```

<a id="sym-1273421"></a>

## UDataflowSimulationManager::ReadRestartData

Source/Runtime/Dataflow/Simulation/Public/Dataflow/DataflowSimulationManager.h, строка 97 · prototype

```
UE_API void UDataflowSimulationManager::ReadRestartData()
```

[Разбор связанной реализации](symbols-1274.md#sym-1273322)

Комментарий исходника

```
Read the restart data and Write it to the simulation proxies (to be send from GT->PT)
```

<a id="sym-1273422"></a>

## UDataflowSimulationManager::InitSimulationInterfaces

Source/Runtime/Dataflow/Simulation/Public/Dataflow/DataflowSimulationManager.h, строка 100 · prototype

```
UE_API void UDataflowSimulationManager::InitSimulationInterfaces()
```

[Разбор связанной реализации](symbols-1274.md#sym-1273319)

Комментарий исходника

```
Init all the simulation interfaces
```

<a id="sym-1273423"></a>

## UDataflowSimulationManager::ResetSimulationInterfaces

Source/Runtime/Dataflow/Simulation/Public/Dataflow/DataflowSimulationManager.h, строка 103 · prototype

```
UE_API void UDataflowSimulationManager::ResetSimulationInterfaces()
```

[Разбор связанной реализации](symbols-1274.md#sym-1273320)

Комментарий исходника

```
Reset all the simulation interfaces
```

<a id="sym-1273424"></a>

## UDataflowSimulationManager::CompleteSimulationTasks

Source/Runtime/Dataflow/Simulation/Public/Dataflow/DataflowSimulationManager.h, строка 106 · prototype

```
UE_API void UDataflowSimulationManager::CompleteSimulationTasks()
```

[Разбор связанной реализации](symbols-1274.md#sym-1273325)

Комментарий исходника

```
Complete all the simulation tasks
```

<a id="sym-1273425"></a>

## UDataflowSimulationManager::StartSimulationTasks

Source/Runtime/Dataflow/Simulation/Public/Dataflow/DataflowSimulationManager.h, строка 109 · prototype

```
UE_API void UDataflowSimulationManager::StartSimulationTasks(const float DeltaTime,const float SimulationTime)
```

[Разбор связанной реализации](symbols-1274.md#sym-1273324)

Комментарий исходника

```
Start the simulation tasks given a delta time
```

<a id="sym-1273426"></a>

## UDataflowSimulationManager::GetSimulationEnabled

Source/Runtime/Dataflow/Simulation/Public/Dataflow/DataflowSimulationManager.h, строка 112 · function

```
bool UDataflowSimulationManager::GetSimulationEnabled() const
```

AST · строки 112–112

```
112 Возвращает bIsSimulationEnabled
```

<a id="sym-1273427"></a>

## UDataflowSimulationManager::SetSimulationEnabled

Source/Runtime/Dataflow/Simulation/Public/Dataflow/DataflowSimulationManager.h, строка 115 · prototype

```
UE_API void UDataflowSimulationManager::SetSimulationEnabled(const bool bSimulationEnabled)
```

[Разбор связанной реализации](symbols-1274.md#sym-1273308)

Комментарий исходника

```
Set the simulation flag to enable/disable the simulation
```

<a id="sym-1273428"></a>

## UDataflowSimulationManager::NotifyActorOfCurrentSimulationEnabled

Source/Runtime/Dataflow/Simulation/Public/Dataflow/DataflowSimulationManager.h, строка 118 · prototype

```
UE_API void UDataflowSimulationManager::NotifyActorOfCurrentSimulationEnabled(class AActor * PreviewActor) const
```

[Разбор связанной реализации](symbols-1274.md#sym-1273309)

Комментарий исходника

```
Forward the current simulation enabled state to a freshly spawned preview actor
```

<a id="sym-1273429"></a>

## UDataflowSimulationManager::SetSimulationStepping

Source/Runtime/Dataflow/Simulation/Public/Dataflow/DataflowSimulationManager.h, строка 121 · function

```
void UDataflowSimulationManager::SetSimulationStepping(const bool bSimulationStepping)
```

Выполняет присваивание bStepSimulationScene из bSimulationStepping. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 121–121

```
121 Записывает в bStepSimulationScene значение bSimulationStepping
```

<a id="sym-1273430"></a>

## UDataflowSimulationManager::GetSimulationContext

Source/Runtime/Dataflow/Simulation/Public/Dataflow/DataflowSimulationManager.h, строка 124 · prototype

```
UE_API TSharedPtr<UE::Dataflow::FDataflowSimulationContext> UDataflowSimulationManager::GetSimulationContext(const TObjectPtr<UDataflow> & DataflowAsset) const
```

[Разбор связанной реализации](symbols-1274.md#sym-1273326)

Комментарий исходника

```
Get the simulation context for a given asset
```

<a id="sym-1273431"></a>

## UDataflowSimulationManager::PreProcessSimulation

Source/Runtime/Dataflow/Simulation/Public/Dataflow/DataflowSimulationManager.h, строка 129 · prototype

```
UE_API void UDataflowSimulationManager::PreProcessSimulation(const float DeltaTime)
```

[Разбор связанной реализации](symbols-1274.md#sym-1273316)

Комментарий исходника

```
Pre process before the simulation step
```

<a id="sym-1273432"></a>

## UDataflowSimulationManager::PostProcessSimulation

Source/Runtime/Dataflow/Simulation/Public/Dataflow/DataflowSimulationManager.h, строка 132 · prototype

```
UE_API void UDataflowSimulationManager::PostProcessSimulation(const float DeltaTime)
```

[Разбор связанной реализации](symbols-1274.md#sym-1273317)

Комментарий исходника

```
Post process after the simulation step
```

<a id="sym-1273433"></a>

## IDataflowSimulationActor::PreDataflowSimulationTick

Source/Runtime/Dataflow/Simulation/Public/Dataflow/DataflowSimulationManager.h, строка 173 · prototype

```
void IDataflowSimulationActor::PreDataflowSimulationTick(const float SimulationTime,const float DeltaTime)
```

Явное объявление · строки 173–173

```
173 Событие IDataflowSimulationActor::PreDataflowSimulationTick допускает переопределение в Blueprint. Нативная точка реализации — PreDataflowSimulationTick_Implementation. Переопределение в графе может явно вызвать родительское поведение.
```

<a id="sym-1273434"></a>

## IDataflowSimulationActor::PostDataflowSimulationTick

Source/Runtime/Dataflow/Simulation/Public/Dataflow/DataflowSimulationManager.h, строка 177 · prototype

```
void IDataflowSimulationActor::PostDataflowSimulationTick(const float SimulationTime,const float DeltaTime)
```

Явное объявление · строки 177–177

```
177 Событие IDataflowSimulationActor::PostDataflowSimulationTick допускает переопределение в Blueprint. Нативная точка реализации — PostDataflowSimulationTick_Implementation. Переопределение в графе может явно вызвать родительское поведение.
```

<a id="sym-1273435"></a>

## IDataflowSimulationActor::OnDataflowSimulationEnabledChanged

Source/Runtime/Dataflow/Simulation/Public/Dataflow/DataflowSimulationManager.h, строка 181 · prototype

```
void IDataflowSimulationActor::OnDataflowSimulationEnabledChanged(const bool bSimulationEnabled)
```

Явное объявление · строки 181–181

```
181 Событие IDataflowSimulationActor::OnDataflowSimulationEnabledChanged допускает переопределение в Blueprint. Нативная точка реализации — OnDataflowSimulationEnabledChanged_Implementation. Переопределение в графе может явно вызвать родительское поведение.
```

<a id="sym-1273436"></a>

## FDataflowSimulationNode::FDataflowSimulationNode

Source/Runtime/Dataflow/Simulation/Public/Dataflow/DataflowSimulationNodes.h, строка 37 · function

```
FDataflowSimulationNode::FDataflowSimulationNode()
```

AST · строки 37–38

```
38 Инициализирует — : Super()
38 Пустое тело функции.
```

<a id="sym-1273437"></a>

## FDataflowSimulationNode::FDataflowSimulationNode

Source/Runtime/Dataflow/Simulation/Public/Dataflow/DataflowSimulationNodes.h, строка 40 · function

```
FDataflowSimulationNode::FDataflowSimulationNode(const UE::Dataflow::FNodeParameters & Param,FGuid InGuid=FGuid::NewGuid ())
```

AST · строки 40–42

```
41 Инициализирует — : Super(Param,InGuid)
41 Пустое тело функции.
```

<a id="sym-1273438"></a>

## FDataflowSimulationNode::~FDataflowSimulationNode

Source/Runtime/Dataflow/Simulation/Public/Dataflow/DataflowSimulationNodes.h, строка 45 · prototype

```
FDataflowSimulationNode::~FDataflowSimulationNode()
```

Явное объявление · строки 45–45

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-1273439"></a>

## FDataflowSimulationNode::StaticType

Source/Runtime/Dataflow/Simulation/Public/Dataflow/DataflowSimulationNodes.h, строка 47 · function

```
FName FDataflowSimulationNode::StaticType()
```

Возвращает результат FName с аргументами "FDataflowSimulationNode". Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 47–47

```
47 Возвращает FName("FDataflowSimulationNode")
```

<a id="sym-1273440"></a>

## FDataflowSimulationNode::IsA

Source/Runtime/Dataflow/Simulation/Public/Dataflow/DataflowSimulationNodes.h, строка 49 · function

```
bool FDataflowSimulationNode::IsA(FName InType) const
```

AST · строки 49–53

```
51 Возвращает InType.ToString().Equals(StaticType().ToString()) || Super::IsA(InType)
```

<a id="sym-1273441"></a>

## FDataflowSimulationNode::Evaluate

Source/Runtime/Dataflow/Simulation/Public/Dataflow/DataflowSimulationNodes.h, строка 56 · function

```
void FDataflowSimulationNode::Evaluate(UE::Dataflow::FContext & Context,const FDataflowOutput * Output) const
```

AST · строки 56–64

```
58 Если (Context.IsA(UE::Dataflow::FDataflowSimulationContext::StaticType()))
60   Объявляет — UE::Dataflow::FDataflowSimulationContext& SimulationContext = StaticCast<UE::Dataflow::FDataflowSimulationContext&>(Context);
61   Вызывает EvaluateSimulation(SimulationContext, Output)
```

<a id="sym-1273442"></a>

## FDataflowSimulationNode::EvaluateSimulation

Source/Runtime/Dataflow/Simulation/Public/Dataflow/DataflowSimulationNodes.h, строка 69 · function

```
void FDataflowSimulationNode::EvaluateSimulation(UE::Dataflow::FDataflowSimulationContext & SimulationContext,const FDataflowOutput * Output) const
```

Границы Ctags · строки 69–69

```
69 Пустое тело функции.
```

<a id="sym-1273443"></a>

## FDataflowInvalidNode::FDataflowInvalidNode

Source/Runtime/Dataflow/Simulation/Public/Dataflow/DataflowSimulationNodes.h, строка 83 · function

```
FDataflowInvalidNode::FDataflowInvalidNode()
```

AST · строки 83–84

```
84 Инициализирует — : Super()
84 Пустое тело функции.
```

<a id="sym-1273444"></a>

## FDataflowInvalidNode::FDataflowInvalidNode

Source/Runtime/Dataflow/Simulation/Public/Dataflow/DataflowSimulationNodes.h, строка 86 · function

```
FDataflowInvalidNode::FDataflowInvalidNode(const UE::Dataflow::FNodeParameters & Param,FGuid InGuid=FGuid::NewGuid ())
```

AST · строки 86–88

```
87 Инициализирует — : Super(Param,InGuid)
87 Пустое тело функции.
```

<a id="sym-1273445"></a>

## FDataflowInvalidNode::~FDataflowInvalidNode

Source/Runtime/Dataflow/Simulation/Public/Dataflow/DataflowSimulationNodes.h, строка 91 · prototype

```
FDataflowInvalidNode::~FDataflowInvalidNode()
```

Явное объявление · строки 91–91

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-1273446"></a>

## FDataflowInvalidNode::StaticType

Source/Runtime/Dataflow/Simulation/Public/Dataflow/DataflowSimulationNodes.h, строка 93 · function

```
FName FDataflowInvalidNode::StaticType()
```

Возвращает результат FName с аргументами "FDataflowInvalidNode". Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 93–93

```
93 Возвращает FName("FDataflowInvalidNode")
```

<a id="sym-1273447"></a>

## FDataflowInvalidNode::IsA

Source/Runtime/Dataflow/Simulation/Public/Dataflow/DataflowSimulationNodes.h, строка 95 · function

```
bool FDataflowInvalidNode::IsA(FName InType) const
```

AST · строки 95–99

```
97 Возвращает InType.ToString().Equals(StaticType().ToString()) || Super::IsA(InType)
```

<a id="sym-1273448"></a>

## FDataflowExecutionNode::FDataflowExecutionNode

Source/Runtime/Dataflow/Simulation/Public/Dataflow/DataflowSimulationNodes.h, строка 113 · function

```
FDataflowExecutionNode::FDataflowExecutionNode()
```

AST · строки 113–114

```
114 Инициализирует — : Super()
114 Пустое тело функции.
```

<a id="sym-1273449"></a>

## FDataflowExecutionNode::FDataflowExecutionNode

Source/Runtime/Dataflow/Simulation/Public/Dataflow/DataflowSimulationNodes.h, строка 116 · function

```
FDataflowExecutionNode::FDataflowExecutionNode(const UE::Dataflow::FNodeParameters & Param,FGuid InGuid=FGuid::NewGuid ())
```

AST · строки 116–118

```
117 Инициализирует — : Super(Param,InGuid)
117 Пустое тело функции.
```

<a id="sym-1273450"></a>

## FDataflowExecutionNode::~FDataflowExecutionNode

Source/Runtime/Dataflow/Simulation/Public/Dataflow/DataflowSimulationNodes.h, строка 121 · prototype

```
FDataflowExecutionNode::~FDataflowExecutionNode()
```

Явное объявление · строки 121–121

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-1273451"></a>

## FDataflowExecutionNode::StaticType

Source/Runtime/Dataflow/Simulation/Public/Dataflow/DataflowSimulationNodes.h, строка 123 · function

```
FName FDataflowExecutionNode::StaticType()
```

Возвращает результат FName с аргументами "FDataflowExecutionNode". Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 123–123

```
123 Возвращает FName("FDataflowExecutionNode")
```

<a id="sym-1273452"></a>

## FDataflowExecutionNode::IsA

Source/Runtime/Dataflow/Simulation/Public/Dataflow/DataflowSimulationNodes.h, строка 125 · function

```
bool FDataflowExecutionNode::IsA(FName InType) const
```

AST · строки 125–129

```
127 Возвращает InType.ToString().Equals(StaticType().ToString()) || Super::IsA(InType)
```

<a id="sym-1273453"></a>

## FDataflowExecutionNode::IsTerminal

Source/Runtime/Dataflow/Simulation/Public/Dataflow/DataflowSimulationNodes.h, строка 131 · function

```
bool FDataflowExecutionNode::IsTerminal() const
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 131–134

```
133 Возвращает true
```

<a id="sym-1273454"></a>

## FDataflowSimulationTime::FDataflowSimulationTime

Source/Runtime/Dataflow/Simulation/Public/Dataflow/DataflowSimulationNodes.h, строка 144 · function

```
FDataflowSimulationTime::FDataflowSimulationTime()
```

AST · строки 144–145

```
144 Инициализирует — : DeltaTime(0.0f), CurrentTime(0.0f)
145 Пустое тело функции.
```

<a id="sym-1273455"></a>

## FDataflowSimulationTime::FDataflowSimulationTime

Source/Runtime/Dataflow/Simulation/Public/Dataflow/DataflowSimulationNodes.h, строка 147 · function

```
FDataflowSimulationTime::FDataflowSimulationTime(const float InDeltaTime,const float InCurrentTime)
```

AST · строки 147–148

```
147 Инициализирует — : DeltaTime(InDeltaTime), CurrentTime(InCurrentTime)
148 Пустое тело функции.
```

<a id="sym-1273456"></a>

## FGetSimulationTimeDataflowNode::FGetSimulationTimeDataflowNode

Source/Runtime/Dataflow/Simulation/Public/Dataflow/DataflowSimulationNodes.h, строка 172 · function

```
FGetSimulationTimeDataflowNode::FGetSimulationTimeDataflowNode(const UE::Dataflow::FNodeParameters & InParam,FGuid InGuid=FGuid::NewGuid ())
```

AST · строки 172–176

```
173 Инициализирует — : FDataflowInvalidNode(InParam, InGuid)
175 Вызывает RegisterOutputConnection(&SimulationTime)
```

<a id="sym-1273457"></a>

## FGetSimulationTimeDataflowNode::EvaluateSimulation

Source/Runtime/Dataflow/Simulation/Public/Dataflow/DataflowSimulationNodes.h, строка 183 · prototype

```
UE_API void FGetSimulationTimeDataflowNode::EvaluateSimulation(UE::Dataflow::FDataflowSimulationContext & SimulationContext,const FDataflowOutput * Output) const
```

[Разбор связанной реализации](symbols-1274.md#sym-1273336)

Комментарий исходника

```
Evaluate simulation node given a simulation context
```

<a id="sym-1273458"></a>

## FGetPhysicsSolversDataflowNode::FGetPhysicsSolversDataflowNode

Source/Runtime/Dataflow/Simulation/Public/Dataflow/DataflowSimulationNodes.h, строка 195 · function

```
FGetPhysicsSolversDataflowNode::FGetPhysicsSolversDataflowNode(const UE::Dataflow::FNodeParameters & InParam,FGuid InGuid=FGuid::NewGuid ())
```

AST · строки 195–199

```
196 Инициализирует — : FDataflowInvalidNode(InParam, InGuid)
198 Вызывает RegisterOutputConnection(&PhysicsSolvers)
```

<a id="sym-1273459"></a>

## FGetPhysicsSolversDataflowNode::EvaluateSimulation

Source/Runtime/Dataflow/Simulation/Public/Dataflow/DataflowSimulationNodes.h, строка 210 · prototype

```
void FGetPhysicsSolversDataflowNode::EvaluateSimulation(UE::Dataflow::FDataflowSimulationContext & SimulationContext,const FDataflowOutput * Output) const
```

[Разбор связанной реализации](symbols-1274.md#sym-1273338)

Комментарий исходника

```
Evaluate simulation node given a simulation context
```

<a id="sym-1273460"></a>

## FAdvancePhysicsSolversDataflowNode::FAdvancePhysicsSolversDataflowNode

Source/Runtime/Dataflow/Simulation/Public/Dataflow/DataflowSimulationNodes.h, строка 222 · function

```
FAdvancePhysicsSolversDataflowNode::FAdvancePhysicsSolversDataflowNode(const UE::Dataflow::FNodeParameters & InParam,FGuid InGuid=FGuid::NewGuid ())
```

AST · строки 222–228

```
223 Инициализирует — : FDataflowSimulationNode(InParam, InGuid)
225 Вызывает RegisterInputConnection(&SimulationTime)
226 Вызывает RegisterInputConnection(&PhysicsSolvers)
227 Вызывает RegisterOutputConnection(&PhysicsSolvers, &PhysicsSolvers)
```

<a id="sym-1273461"></a>

## FAdvancePhysicsSolversDataflowNode::EvaluateSimulation

Source/Runtime/Dataflow/Simulation/Public/Dataflow/DataflowSimulationNodes.h, строка 239 · prototype

```
void FAdvancePhysicsSolversDataflowNode::EvaluateSimulation(UE::Dataflow::FDataflowSimulationContext & SimulationContext,const FDataflowOutput * Output) const
```

[Разбор связанной реализации](symbols-1274.md#sym-1273337)

Комментарий исходника

```
Evaluate simulation node given a simulation context
```

<a id="sym-1273462"></a>

## FFilterSimulationProxiesDataflowNode::FFilterSimulationProxiesDataflowNode

Source/Runtime/Dataflow/Simulation/Public/Dataflow/DataflowSimulationNodes.h, строка 251 · function

```
FFilterSimulationProxiesDataflowNode::FFilterSimulationProxiesDataflowNode(const UE::Dataflow::FNodeParameters & InParam,FGuid InGuid=FGuid::NewGuid ())
```

AST · строки 251–256

```
252 Инициализирует — : FDataflowSimulationNode(InParam, InGuid)
254 Вызывает RegisterInputConnection(&SimulationProxies)
255 Вызывает RegisterOutputConnection(&FilteredProxies)
```

<a id="sym-1273463"></a>

## FFilterSimulationProxiesDataflowNode::EvaluateSimulation

Source/Runtime/Dataflow/Simulation/Public/Dataflow/DataflowSimulationNodes.h, строка 271 · prototype

```
void FFilterSimulationProxiesDataflowNode::EvaluateSimulation(UE::Dataflow::FDataflowSimulationContext & SimulationContext,const FDataflowOutput * Output) const
```

[Разбор связанной реализации](symbols-1274.md#sym-1273339)

Комментарий исходника

```
Evaluate simulation node given a simulation context
```

<a id="sym-1273464"></a>

## FSimulationProxiesTerminalDataflowNode::FSimulationProxiesTerminalDataflowNode

Source/Runtime/Dataflow/Simulation/Public/Dataflow/DataflowSimulationNodes.h, строка 283 · function

```
FSimulationProxiesTerminalDataflowNode::FSimulationProxiesTerminalDataflowNode(const UE::Dataflow::FNodeParameters & InParam,FGuid InGuid=FGuid::NewGuid ())
```

AST · строки 283–287

```
284 Инициализирует — : FDataflowExecutionNode(InParam, InGuid)
286 Вызывает RegisterInputConnection(&SimulationProxies)
```

<a id="sym-1273465"></a>

## FSimulationProxiesTerminalDataflowNode::EvaluateSimulation

Source/Runtime/Dataflow/Simulation/Public/Dataflow/DataflowSimulationNodes.h, строка 294 · prototype

```
void FSimulationProxiesTerminalDataflowNode::EvaluateSimulation(UE::Dataflow::FDataflowSimulationContext & SimulationContext,const FDataflowOutput * Output) const
```

[Разбор связанной реализации](symbols-1274.md#sym-1273340)

Комментарий исходника

```
Evaluate simulation node given a simulation context
```

<a id="sym-1273466"></a>

## FAdvanceRigidPhysicsSolverDataflowNode::FAdvanceRigidPhysicsSolverDataflowNode

Source/Runtime/Dataflow/Simulation/Public/Dataflow/DataflowSimulationNodes.h, строка 306 · function

```
FAdvanceRigidPhysicsSolverDataflowNode::FAdvanceRigidPhysicsSolverDataflowNode(const UE::Dataflow::FNodeParameters & InParam,FGuid InGuid=FGuid::NewGuid ())
```

AST · строки 306–312

```
307 Инициализирует — : FDataflowSimulationNode(InParam, InGuid)
309 Вызывает RegisterInputConnection(&SimulationTime)
310 Вызывает RegisterInputConnection(&State)
311 Вызывает RegisterOutputConnection(&State,&State)
```

<a id="sym-1273467"></a>

## FAdvanceRigidPhysicsSolverDataflowNode::EvaluateSimulation

Source/Runtime/Dataflow/Simulation/Public/Dataflow/DataflowSimulationNodes.h, строка 322 · prototype

```
void FAdvanceRigidPhysicsSolverDataflowNode::EvaluateSimulation(UE::Dataflow::FDataflowSimulationContext & SimulationContext,const FDataflowOutput * Output) const
```

[Разбор связанной реализации](symbols-1274.md#sym-1273341)

Комментарий исходника

```
Evaluate simulation node given a simulation context
```

<a id="sym-1273468"></a>

## FSceneSimulationTerminalDataflowNode::FSceneSimulationTerminalDataflowNode

Source/Runtime/Dataflow/Simulation/Public/Dataflow/DataflowSimulationNodes.h, строка 333 · function

```
FSceneSimulationTerminalDataflowNode::FSceneSimulationTerminalDataflowNode(const UE::Dataflow::FNodeParameters & InParam,FGuid InGuid=FGuid::NewGuid ())
```

AST · строки 333–337

```
334 Инициализирует — : FDataflowSimulationNode(InParam, InGuid)
336 Вызывает RegisterInputConnection(&State)
```

<a id="sym-1273469"></a>

## FSceneSimulationTerminalDataflowNode::EvaluateSimulation

Source/Runtime/Dataflow/Simulation/Public/Dataflow/DataflowSimulationNodes.h, строка 342 · prototype

```
void FSceneSimulationTerminalDataflowNode::EvaluateSimulation(UE::Dataflow::FDataflowSimulationContext & SimulationContext,const FDataflowOutput * Output) const
```

[Разбор связанной реализации](symbols-1274.md#sym-1273342)

Комментарий исходника

```
Evaluate simulation node given a simulation context
```

<a id="sym-1273470"></a>

## FRigidSceneSetupTerminalDataflowNode::FRigidSceneSetupTerminalDataflowNode

Source/Runtime/Dataflow/Simulation/Public/Dataflow/DataflowSimulationNodes.h, строка 353 · function

```
FRigidSceneSetupTerminalDataflowNode::FRigidSceneSetupTerminalDataflowNode(const UE::Dataflow::FNodeParameters & InParam,FGuid InGuid=FGuid::NewGuid ())
```

AST · строки 353–357

```
354 Инициализирует — : FDataflowSimulationNode(InParam, InGuid)
356 Вызывает RegisterInputConnection(&State)
```

<a id="sym-1273471"></a>

## FRigidSceneSetupTerminalDataflowNode::EvaluateSimulation

Source/Runtime/Dataflow/Simulation/Public/Dataflow/DataflowSimulationNodes.h, строка 362 · prototype

```
void FRigidSceneSetupTerminalDataflowNode::EvaluateSimulation(UE::Dataflow::FDataflowSimulationContext & SimulationContext,const FDataflowOutput * Output) const
```

[Разбор связанной реализации](symbols-1274.md#sym-1273343)

Комментарий исходника

```
Evaluate simulation node given a simulation context
```

<a id="sym-1273472"></a>

## UE::Dataflow::RegisterDataflowSimulationNodes

Source/Runtime/Dataflow/Simulation/Public/Dataflow/DataflowSimulationNodes.h, строка 367 · prototype

```
void UE::Dataflow::RegisterDataflowSimulationNodes()
```

[Разбор связанной реализации](symbols-1274.md#sym-1273335)

<a id="sym-1273473"></a>

## FDataflowSimulationProxy::FDataflowSimulationProxy

Source/Runtime/Dataflow/Simulation/Public/Dataflow/DataflowSimulationProxy.h, строка 18 · prototype

```
FDataflowSimulationProxy::FDataflowSimulationProxy()
```

Явное объявление · строки 18–18

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-1273474"></a>

## FDataflowSimulationProxy::~FDataflowSimulationProxy

Source/Runtime/Dataflow/Simulation/Public/Dataflow/DataflowSimulationProxy.h, строка 19 · prototype

```
FDataflowSimulationProxy::~FDataflowSimulationProxy()
```

Явное объявление · строки 19–19

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-1273475"></a>

## FDataflowSimulationProxy::IsValid

Source/Runtime/Dataflow/Simulation/Public/Dataflow/DataflowSimulationProxy.h, строка 22 · function

```
bool FDataflowSimulationProxy::IsValid() const
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 22–22

```
22 Возвращает true
```

<a id="sym-1273476"></a>

## FDataflowSimulationProxy::GetScriptStruct

Source/Runtime/Dataflow/Simulation/Public/Dataflow/DataflowSimulationProxy.h, строка 25 · function

```
const UScriptStruct * FDataflowSimulationProxy::GetScriptStruct() const
```

Возвращает результат StaticStruct без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 25–28

```
27 Возвращает StaticStruct()
```

<a id="sym-1273477"></a>

## FDataflowSimulationProxy::AsType

Source/Runtime/Dataflow/Simulation/Public/Dataflow/DataflowSimulationProxy.h, строка 32 · function

```
const T * FDataflowSimulationProxy::AsType() const
```

AST · строки 32–40

```
34 Объявляет — const UScriptStruct* ScriptStruct = GetScriptStruct();
35 Если (ScriptStruct && ScriptStruct->IsChildOf(T::StaticStruct()))
37   Возвращает static_cast<T*>(this)
39 Возвращает nullptr
```

<a id="sym-1273478"></a>

## FDataflowSimulationProxy::AsType

Source/Runtime/Dataflow/Simulation/Public/Dataflow/DataflowSimulationProxy.h, строка 44 · function

```
T * FDataflowSimulationProxy::AsType()
```

AST · строки 44–52

```
46 Объявляет — const UScriptStruct* ScriptStruct = GetScriptStruct();
47 Если (ScriptStruct && ScriptStruct->IsChildOf(T::StaticStruct()))
49   Возвращает static_cast<T*>(this)
51 Возвращает nullptr
```

<a id="sym-1273479"></a>

## FDataflowSimulationProxy::GetSimulationGroups

Source/Runtime/Dataflow/Simulation/Public/Dataflow/DataflowSimulationProxy.h, строка 55 · function

```
const TSet<FString> & FDataflowSimulationProxy::GetSimulationGroups() const
```

Границы Ctags · строки 55–55

```
55 Возвращает SimulationGroups
```

<a id="sym-1273480"></a>

## FDataflowSimulationProxy::SetSimulationGroups

Source/Runtime/Dataflow/Simulation/Public/Dataflow/DataflowSimulationProxy.h, строка 58 · prototype

```
UE_API void FDataflowSimulationProxy::SetSimulationGroups(const TSet<FString> & InSimulationGroups)
```

[Разбор связанной реализации](symbols-1274.md#sym-1273348)

Комментарий исходника

```
Set the simulation groups onto the proxy
```

<a id="sym-1273481"></a>

## FDataflowSimulationProxy::HasSimulationGroup

Source/Runtime/Dataflow/Simulation/Public/Dataflow/DataflowSimulationProxy.h, строка 61 · prototype

```
UE_API bool FDataflowSimulationProxy::HasSimulationGroup(const FString & SimulationGroup) const
```

[Разбор связанной реализации](symbols-1274.md#sym-1273349)

Комментарий исходника

```
Check if the given group is within the proxy simulation groups
```

<a id="sym-1273482"></a>

## FDataflowSimulationProxy::HasGroupBit

Source/Runtime/Dataflow/Simulation/Public/Dataflow/DataflowSimulationProxy.h, строка 64 · prototype

```
UE_API bool FDataflowSimulationProxy::HasGroupBit(const TBitArray<> & SimulationBits) const
```

[Разбор связанной реализации](symbols-1274.md#sym-1273350)

Комментарий исходника

```
Check if the proxy has at least one valid bit
```

<a id="sym-1273483"></a>

## UE::Dataflow::EvaluateSimulationGraph

Source/Runtime/Dataflow/Simulation/Public/Dataflow/DataflowSimulationUtils.h, строка 13 · prototype

```
void UE::Dataflow::EvaluateSimulationGraph(const TObjectPtr<UDataflow> & SimulationGraph,const TSharedPtr<UE::Dataflow::FDataflowSimulationContext> & SimulationContext,const float DeltaTime,const float SimulationTime)
```

Комментарий исходника

```
Evaluate the simulation graph given a simulation context and a simulation flag
```

<a id="sym-1273484"></a>

## FDataflowCollisionObjectProxy::FDataflowCollisionObjectProxy

Source/Runtime/Dataflow/Simulation/Public/Dataflow/Interfaces/DataflowCollisionObject.h, строка 18 · prototype

```
UE_API FDataflowCollisionObjectProxy::FDataflowCollisionObjectProxy()
```

[Разбор связанной реализации](symbols-1274.md#sym-1273352)

<a id="sym-1273485"></a>

## FDataflowCollisionObjectProxy::~FDataflowCollisionObjectProxy

Source/Runtime/Dataflow/Simulation/Public/Dataflow/Interfaces/DataflowCollisionObject.h, строка 19 · prototype

```
FDataflowCollisionObjectProxy::~FDataflowCollisionObjectProxy()
```

Явное объявление · строки 19–19

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-1273486"></a>

## FDataflowCollisionObjectProxy::GetScriptStruct

Source/Runtime/Dataflow/Simulation/Public/Dataflow/Interfaces/DataflowCollisionObject.h, строка 22 · function

```
const UScriptStruct * FDataflowCollisionObjectProxy::GetScriptStruct() const
```

Возвращает результат StaticStruct без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 22–25

```
24 Возвращает StaticStruct()
```

<a id="sym-1273487"></a>

## IDataflowCollisionObjectInterface::IDataflowCollisionObjectInterface

Source/Runtime/Dataflow/Simulation/Public/Dataflow/Interfaces/DataflowCollisionObject.h, строка 41 · prototype

```
UE_API IDataflowCollisionObjectInterface::IDataflowCollisionObjectInterface()
```

[Разбор связанной реализации](symbols-1274.md#sym-1273353)

<a id="sym-1273488"></a>

## IDataflowCollisionObjectInterface::GetSimulationType

Source/Runtime/Dataflow/Simulation/Public/Dataflow/Interfaces/DataflowCollisionObject.h, строка 44 · function

```
FString IDataflowCollisionObjectInterface::GetSimulationType() const
```

AST · строки 44–47

```
46 Возвращает FDataflowCollisionObjectProxy::StaticStruct()->GetName()
```

<a id="sym-1273489"></a>

## FDataflowConstraintObjectProxy::FDataflowConstraintObjectProxy

Source/Runtime/Dataflow/Simulation/Public/Dataflow/Interfaces/DataflowConstraintObject.h, строка 18 · prototype

```
UE_API FDataflowConstraintObjectProxy::FDataflowConstraintObjectProxy()
```

[Разбор связанной реализации](symbols-1274.md#sym-1273354)

<a id="sym-1273490"></a>

## FDataflowConstraintObjectProxy::~FDataflowConstraintObjectProxy

Source/Runtime/Dataflow/Simulation/Public/Dataflow/Interfaces/DataflowConstraintObject.h, строка 19 · prototype

```
FDataflowConstraintObjectProxy::~FDataflowConstraintObjectProxy()
```

Явное объявление · строки 19–19

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-1273491"></a>

## FDataflowConstraintObjectProxy::GetScriptStruct

Source/Runtime/Dataflow/Simulation/Public/Dataflow/Interfaces/DataflowConstraintObject.h, строка 22 · function

```
const UScriptStruct * FDataflowConstraintObjectProxy::GetScriptStruct() const
```

Возвращает результат StaticStruct без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 22–25

```
24 Возвращает StaticStruct()
```

<a id="sym-1273492"></a>

## IDataflowConstraintObjectInterface::IDataflowConstraintObjectInterface

Source/Runtime/Dataflow/Simulation/Public/Dataflow/Interfaces/DataflowConstraintObject.h, строка 42 · prototype

```
UE_API IDataflowConstraintObjectInterface::IDataflowConstraintObjectInterface()
```

[Разбор связанной реализации](symbols-1274.md#sym-1273355)

<a id="sym-1273493"></a>

## IDataflowConstraintObjectInterface::GetSimulationType

Source/Runtime/Dataflow/Simulation/Public/Dataflow/Interfaces/DataflowConstraintObject.h, строка 45 · function

```
FString IDataflowConstraintObjectInterface::GetSimulationType() const
```

AST · строки 45–48

```
47 Возвращает FDataflowConstraintObjectProxy::StaticStruct()->GetName()
```

<a id="sym-1273494"></a>

## IDataflowGeometryCachable::GetGeometryCachePositions

Source/Runtime/Dataflow/Simulation/Public/Dataflow/Interfaces/DataflowInterfaceGeometryCachable.h, строка 29 · prototype

```
TArray<FVector3f> IDataflowGeometryCachable::GetGeometryCachePositions(const USkeletalMesh * SkeletalMesh) const
```

Явное объявление · строки 29–29

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1273495"></a>

## IDataflowGeometryCachable::GetGeometryCachePositions

Source/Runtime/Dataflow/Simulation/Public/Dataflow/Interfaces/DataflowInterfaceGeometryCachable.h, строка 32 · prototype

```
TArray<FVector3f> IDataflowGeometryCachable::GetGeometryCachePositions(const UStaticMesh * StaticMesh) const
```

Явное объявление · строки 32–32

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1273496"></a>

## IDataflowGeometryCachable::GetMeshImportVertexMap

Source/Runtime/Dataflow/Simulation/Public/Dataflow/Interfaces/DataflowInterfaceGeometryCachable.h, строка 35 · prototype

```
TOptional<TArray<int32>> IDataflowGeometryCachable::GetMeshImportVertexMap(const USkinnedAsset & SkinnedMeshAsset) const
```

Явное объявление · строки 35–35

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1273497"></a>

## IDataflowGeometryCachable::IsSkeletalMeshAnimationCompatible

Source/Runtime/Dataflow/Simulation/Public/Dataflow/Interfaces/DataflowInterfaceGeometryCachable.h, строка 38 · function

```
bool IDataflowGeometryCachable::IsSkeletalMeshAnimationCompatible(const USkeletalMeshComponent * SkeletalMeshComponent) const
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 38–38

```
38 Возвращает true
```

<a id="sym-1273498"></a>

## FDataflowPhysicsObjectProxy::FDataflowPhysicsObjectProxy

Source/Runtime/Dataflow/Simulation/Public/Dataflow/Interfaces/DataflowPhysicsObject.h, строка 18 · prototype

```
UE_API FDataflowPhysicsObjectProxy::FDataflowPhysicsObjectProxy()
```

[Разбор связанной реализации](symbols-1274.md#sym-1273356)

<a id="sym-1273499"></a>

## FDataflowPhysicsObjectProxy::~FDataflowPhysicsObjectProxy

Source/Runtime/Dataflow/Simulation/Public/Dataflow/Interfaces/DataflowPhysicsObject.h, строка 19 · prototype

```
FDataflowPhysicsObjectProxy::~FDataflowPhysicsObjectProxy()
```

Явное объявление · строки 19–19

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-1273500"></a>

## FDataflowPhysicsObjectProxy::GetScriptStruct

Source/Runtime/Dataflow/Simulation/Public/Dataflow/Interfaces/DataflowPhysicsObject.h, строка 22 · function

```
const UScriptStruct * FDataflowPhysicsObjectProxy::GetScriptStruct() const
```

Возвращает результат StaticStruct без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 22–25

```
24 Возвращает StaticStruct()
```

<a id="sym-1273501"></a>

## IDataflowPhysicsObjectInterface::IDataflowPhysicsObjectInterface

Source/Runtime/Dataflow/Simulation/Public/Dataflow/Interfaces/DataflowPhysicsObject.h, строка 42 · prototype

```
UE_API IDataflowPhysicsObjectInterface::IDataflowPhysicsObjectInterface()
```

[Разбор связанной реализации](symbols-1274.md#sym-1273357)

<a id="sym-1273502"></a>

## IDataflowPhysicsObjectInterface::GetSimulationType

Source/Runtime/Dataflow/Simulation/Public/Dataflow/Interfaces/DataflowPhysicsObject.h, строка 45 · function

```
FString IDataflowPhysicsObjectInterface::GetSimulationType() const
```

AST · строки 45–48

```
47 Возвращает FDataflowPhysicsObjectProxy::StaticStruct()->GetName()
```

<a id="sym-1273503"></a>

## FDataflowPhysicsSolverProxy::FDataflowPhysicsSolverProxy

Source/Runtime/Dataflow/Simulation/Public/Dataflow/Interfaces/DataflowPhysicsSolver.h, строка 18 · prototype

```
UE_API FDataflowPhysicsSolverProxy::FDataflowPhysicsSolverProxy()
```

[Разбор связанной реализации](symbols-1274.md#sym-1273358)

<a id="sym-1273504"></a>

## FDataflowPhysicsSolverProxy::~FDataflowPhysicsSolverProxy

Source/Runtime/Dataflow/Simulation/Public/Dataflow/Interfaces/DataflowPhysicsSolver.h, строка 19 · prototype

```
FDataflowPhysicsSolverProxy::~FDataflowPhysicsSolverProxy()
```

Явное объявление · строки 19–19

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-1273505"></a>

## FDataflowPhysicsSolverProxy::GetScriptStruct

Source/Runtime/Dataflow/Simulation/Public/Dataflow/Interfaces/DataflowPhysicsSolver.h, строка 22 · function

```
const UScriptStruct * FDataflowPhysicsSolverProxy::GetScriptStruct() const
```

Возвращает результат StaticStruct без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 22–25

```
24 Возвращает StaticStruct()
```

<a id="sym-1273506"></a>

## FDataflowPhysicsSolverProxy::ReadRestartData

Source/Runtime/Dataflow/Simulation/Public/Dataflow/Interfaces/DataflowPhysicsSolver.h, строка 28 · function

```
void FDataflowPhysicsSolverProxy::ReadRestartData()
```

Границы Ctags · строки 28–28

```
28 Пустое тело функции.
```

<a id="sym-1273507"></a>

## FDataflowPhysicsSolverProxy::AdvanceSolverDatas

Source/Runtime/Dataflow/Simulation/Public/Dataflow/Interfaces/DataflowPhysicsSolver.h, строка 31 · function

```
void FDataflowPhysicsSolverProxy::AdvanceSolverDatas(const float DeltaTime)
```

AST · строки 31–31

```
31 Пустое тело функции.
```

<a id="sym-1273508"></a>

## FDataflowPhysicsSolverProxy::GetTimeStep

Source/Runtime/Dataflow/Simulation/Public/Dataflow/Interfaces/DataflowPhysicsSolver.h, строка 34 · function

```
float FDataflowPhysicsSolverProxy::GetTimeStep()
```

AST · строки 34–34

```
34 Возвращает 0.033f
```

<a id="sym-1273509"></a>

## IDataflowPhysicsSolverInterface::IDataflowPhysicsSolverInterface

Source/Runtime/Dataflow/Simulation/Public/Dataflow/Interfaces/DataflowPhysicsSolver.h, строка 51 · prototype

```
UE_API IDataflowPhysicsSolverInterface::IDataflowPhysicsSolverInterface()
```

[Разбор связанной реализации](symbols-1274.md#sym-1273359)

<a id="sym-1273510"></a>

## IDataflowPhysicsSolverInterface::GetSimulationType

Source/Runtime/Dataflow/Simulation/Public/Dataflow/Interfaces/DataflowPhysicsSolver.h, строка 54 · function

```
FString IDataflowPhysicsSolverInterface::GetSimulationType() const
```

AST · строки 54–57

```
56 Возвращает FDataflowPhysicsSolverProxy::StaticStruct()->GetName()
```

<a id="sym-1273511"></a>

## FRigidSceneSetupDataflowNode::Evaluate

Source/Runtime/Dataflow/Simulation/Public/Dataflow/RigidPhysicsDataflowNodes.h, строка 27 · prototype

```
void FRigidSceneSetupDataflowNode::Evaluate(UE::Dataflow::FContext & Context,const FDataflowOutput * Output) const
```

[Разбор связанной реализации](symbols-1274.md#sym-1273361)

<a id="sym-1273512"></a>

## RegisterRigidPhysicsDataflowSimulationNodes

Source/Runtime/Dataflow/Simulation/Public/Dataflow/RigidPhysicsDataflowNodes.h, строка 31 · prototype

```
void RegisterRigidPhysicsDataflowSimulationNodes()
```

[Разбор связанной реализации](symbols-1274.md#sym-1273360)

<a id="sym-1273513"></a>

## UE::CADKernel::FEntity::GetTypeName

Source/Runtime/Datasmith/CADKernel/Base/Private/Core/CADEntity.cpp, строка 52 · function

```
const TCHAR * UE::CADKernel::FEntity::GetTypeName(EEntity Type)
```

AST · строки 52–59

```
54 Если (Type > EEntity::None && Type < EEntity::EntityTypeEnd)
56   Возвращает TypesNames[(int32)Type]
58 Возвращает TypesNames[(int32)EEntity::None]
```

<a id="sym-1273514"></a>

## UE::CADKernel::FEntity::~FEntity

Source/Runtime/Datasmith/CADKernel/Base/Private/Core/CADEntity.cpp, строка 61 · function

```
UE::CADKernel::FEntity::~FEntity()
```

Передаёт управление TRACE_CPUPROFILER_EVENT_SCOPE с аргументами FEntity::~FEntity. Сам вызов записан как отдельная инструкция.

AST · строки 61–64

```
63 Вызывает TRACE_CPUPROFILER_EVENT_SCOPE(FEntity::~FEntity)
```

<a id="sym-1273515"></a>

## UE::CADKernel::FEntity::Deserialize

Source/Runtime/Datasmith/CADKernel/Base/Private/Core/CADEntity.cpp, строка 66 · function

```
TSharedPtr<FEntity> UE::CADKernel::FEntity::Deserialize(FCADKernelArchive & Archive)
```

AST · строки 66–124

```
68 Вызывает TRACE_CPUPROFILER_EVENT_SCOPE(FEntity::Deserialize)
70 Вызывает ensureCADKernel(Archive.IsLoading())
72 Объявляет — EEntity Type = EEntity::None;
73 Операция — Archive << Type
75 Объявляет — TSharedPtr<FEntity> Entity;
76 Выбор ветви — switch (Type)
78   Ветка EEntity::Body
79     Записывает в Entity значение FEntity::MakeShared<FBody>(Archive)
80     Выходит из ближайшего цикла или switch — break;
81   Ветка EEntity::Curve
82     Записывает в Entity значение FCurve::Deserialize(Archive)
83     Выходит из ближайшего цикла или switch — break;
84   Ветка EEntity::Criterion
85     Записывает в Entity значение FCriterion::Deserialize(Archive)
86     Выходит из ближайшего цикла или switch — break;
87   Ветка EEntity::EdgeLink
88     Записывает в Entity значение FEntity::MakeShared<FEdgeLink>(Archive)
89     Выходит из ближайшего цикла или switch — break;
90   Ветка EEntity::Model
91     Записывает в Entity значение FEntity::MakeShared<FModel>(Archive)
92     Выходит из ближайшего цикла или switch — break;
93   Ветка EEntity::Shell
94     Записывает в Entity значение FEntity::MakeShared<FShell>(Archive)
95     Выходит из ближайшего цикла или switch — break;
96   Ветка EEntity::Surface
97     Записывает в Entity значение FSurface::Deserialize(Archive)
98     Выходит из ближайшего цикла или switch — break;
99   Ветка EEntity::TopologicalEdge
100     Записывает в Entity значение FEntity::MakeShared<FTopologicalEdge>(Archive)
101     Выходит из ближайшего цикла или switch — break;
102   Ветка EEntity::TopologicalFace
103     Записывает в Entity значение FEntity::MakeShared<FTopologicalFace>(Archive)
104     Выходит из ближайшего цикла или switch — break;
105   Ветка EEntity::TopologicalLoop
106     Записывает в Entity значение FEntity::MakeShared<FTopologicalLoop>(Archive)
107     Выходит из ближайшего цикла или switch — break;
108   Ветка EEntity::TopologicalVertex
109     Записывает в Entity значение FEntity::MakeShared<FTopologicalVertex>(Archive)
110     Выходит из ближайшего цикла или switch — break;
111   Ветка EEntity::VertexLink
112     Записывает в Entity значение FEntity::MakeShared<FVertexLink>(Archive)
113     Выходит из ближайшего цикла или switch — break;
114   Ветка default
115     Выходит из ближайшего цикла или switch — break;
118 Если (Entity.IsValid())
120   Вызывает Entity->Serialize(Archive)
121   Вызывает Archive.AddEntityFromArchive(Entity)
123 Возвращает Entity
```

<a id="sym-1273516"></a>

## UE::CADKernel::FEntity::InfoEntity

Source/Runtime/Datasmith/CADKernel/Base/Private/Core/CADEntity.cpp, строка 128 · function

```
void UE::CADKernel::FEntity::InfoEntity() const
```

AST · строки 128–133

```
130 Объявляет — FInfoEntity Info;
131 Вызывает GetInfo(Info)
132 Вызывает Info.Display()
```

<a id="sym-1273517"></a>

## UE::CADKernel::FEntity::GetInfo

Source/Runtime/Datasmith/CADKernel/Base/Private/Core/CADEntity.cpp, строка 135 · function

```
FInfoEntity & UE::CADKernel::FEntity::GetInfo(FInfoEntity & Info) const
```

Границы Ctags · строки 135–141

```
137 Вызывает Info.Set(*this)
138 Вызывает Info.Add(TEXT("Id"), GetId()) .Add(TEXT("Type"), TypesNames[(uint32)GetEntityType()])
140 Возвращает Info
```

<a id="sym-1273518"></a>

## UE::CADKernel::FEntityGeom::GetInfo

Source/Runtime/Datasmith/CADKernel/Base/Private/Core/CADEntity.cpp, строка 143 · function

```
FInfoEntity & UE::CADKernel::FEntityGeom::GetInfo(FInfoEntity & Info) const
```

Границы Ctags · строки 143–147

```
145 Возвращает FEntity::GetInfo(Info) .Add(TEXT("Kio"), CtKioId)
```

<a id="sym-1273519"></a>

## UE::CADKernel::FEntity::AddEntityInDatabase

Source/Runtime/Datasmith/CADKernel/Base/Private/Core/CADEntity.cpp, строка 149 · function

```
void UE::CADKernel::FEntity::AddEntityInDatabase(TSharedRef<FEntity> Entity)
```

AST · строки 149–152

```
151 Вызывает FSession::Session.GetDatabase().AddEntity(Entity)
```

<a id="sym-1273520"></a>

## UE::CADKernel::FEntity::SerializeIdents

Source/Runtime/Datasmith/CADKernel/Base/Private/Core/CADEntity.cpp, строка 156 · function

```
void UE::CADKernel::FEntity::SerializeIdents(FCADKernelArchive & Ar,TArray<TOrientedEntity<FEntity>> & Array)
```

AST · строки 156–183

```
158 Если (Ar.IsLoading())
160   Объявляет — int32 ArrayNum = 0;
161   Операция — Ar << ArrayNum
162   Вызывает Array.Init(TOrientedEntity<FEntity>(), ArrayNum)
163   Перебор — for (TOrientedEntity<FEntity>& OrientedEntity : Array)
165     Объявляет — FIdent OldId = 0;
166     Операция — Ar << OldId
167     Вызывает Ar.SetReferencedEntityOrAddToWaitingList(OldId, OrientedEntity.Entity)
168     Вызывает Ar.Serialize(&OrientedEntity.Direction, sizeof(EOrientation))
171 Иначе
173   Объявляет — int32 ArrayNum = Array.Num();
174   Операция — Ar << ArrayNum
175   Перебор — for (TOrientedEntity<FEntity>& OrientedEntity : Array)
177     Объявляет — FIdent Id = OrientedEntity.Entity->GetId();
178     Операция — Ar << Id
179     Вызывает Ar.Serialize(&OrientedEntity.Direction, sizeof(EOrientation))
180     Вызывает Ar.AddEntityToSave(Id)
```

<a id="sym-1273521"></a>

## UE::CADKernel::FEntity::SerializeIdents

Source/Runtime/Datasmith/CADKernel/Base/Private/Core/CADEntity.cpp, строка 185 · function

```
void UE::CADKernel::FEntity::SerializeIdents(FCADKernelArchive & Ar,TArray<FEntity * > & EntityArray,bool bSaveSelection)
```

AST · строки 185–223

```
187 Если (Ar.IsLoading())
189   Объявляет — int32 ArrayNum = 0;
190   Операция — Ar << ArrayNum
191   Вызывает EntityArray.Init(nullptr, ArrayNum)
192   Перебор — for (FEntity*& Entity : EntityArray)
194     Объявляет — FIdent OldId = 0;
195     Операция — Ar << OldId
196     Вызывает Ar.SetReferencedEntityOrAddToWaitingList(OldId, &Entity)
199 Иначе
201   Объявляет — int32 ArrayNum = EntityArray.Num();
202   Операция — Ar << ArrayNum
203   Перебор — for (FEntity* Entity : EntityArray)
205     Если (Entity)
207       Объявляет — FIdent Id = Entity->GetId();
208       Операция — Ar << Id
212   Если (bSaveSelection)
214     Перебор — for (FEntity* Entity : EntityArray)
216       Если (Entity)
218         Вызывает Ar.AddEntityToSave(Entity->GetId())
```

<a id="sym-1273522"></a>

## UE::CADKernel::FEntity::SerializeIdents

Source/Runtime/Datasmith/CADKernel/Base/Private/Core/CADEntity.cpp, строка 225 · function

```
void UE::CADKernel::FEntity::SerializeIdents(FCADKernelArchive & Ar,TArray<TWeakPtr<FEntity>> & EntityArray,bool bSaveSelection)
```

AST · строки 225–263

```
227 Если (Ar.IsLoading())
229   Объявляет — int32 ArrayNum = 0;
230   Операция — Ar << ArrayNum
231   Вызывает EntityArray.Init(TSharedPtr<FEntity>(), ArrayNum)
232   Перебор — for (TWeakPtr<FEntity>& Entity : EntityArray)
234     Объявляет — FIdent OldId = 0;
235     Операция — Ar << OldId
236     Вызывает Ar.SetReferencedEntityOrAddToWaitingList(OldId, Entity)
239 Иначе
241   Объявляет — int32 ArrayNum = EntityArray.Num();
242   Операция — Ar << ArrayNum
243   Перебор — for (TWeakPtr<FEntity>& Entity : EntityArray)
245     Если (Entity.IsValid())
247       Объявляет — FIdent Id = Entity.Pin()->GetId();
248       Операция — Ar << Id
252   Если (bSaveSelection)
254     Перебор — for (TWeakPtr<FEntity>& Entity : EntityArray)
256       Если (Entity.IsValid())
258         Вызывает Ar.AddEntityToSave(Entity.Pin()->GetId())
```

<a id="sym-1273523"></a>

## UE::CADKernel::FEntity::SerializeIdents

Source/Runtime/Datasmith/CADKernel/Base/Private/Core/CADEntity.cpp, строка 265 · function

```
void UE::CADKernel::FEntity::SerializeIdents(FCADKernelArchive & Ar,TArray<TSharedPtr<FEntity>> & EntityArray,bool bSaveSelection)
```

AST · строки 265–308

```
267 Если (Ar.IsLoading())
269   Объявляет — int32 ArrayNum = 0;
270   Операция — Ar << ArrayNum
271   Вызывает EntityArray.Init(TSharedPtr<FEntity>(), ArrayNum)
272   Перебор — for (TSharedPtr<FEntity>& Entity : EntityArray)
274     Объявляет — FIdent OldId = 0;
275     Операция — Ar << OldId
276     Вызывает Ar.SetReferencedEntityOrAddToWaitingList(OldId, Entity)
279 Иначе
281   Объявляет — int32 ArrayNum = EntityArray.Num();
282   Операция — Ar << ArrayNum
283   Объявляет — FIdent Id = 0;
284   Перебор — for (TSharedPtr<FEntity>& Entity : EntityArray)
286     Если (Entity.IsValid() && !Entity->IsDeleted())
288       Записывает в Id значение Entity->GetId()
290     Иначе
292       Записывает в Id значение 0
294     Операция — Ar << Id
297   Если (bSaveSelection)
299     Перебор — for (TSharedPtr<FEntity>& Entity : EntityArray)
301       Если (Entity.IsValid() && !Entity->IsDeleted())
303         Вызывает Ar.AddEntityToSave(Entity->GetId())
```

<a id="sym-1273524"></a>

## UE::CADKernel::FEntity::SerializeIdent

Source/Runtime/Datasmith/CADKernel/Base/Private/Core/CADEntity.cpp, строка 310 · function

```
void UE::CADKernel::FEntity::SerializeIdent(FCADKernelArchive & Ar,TSharedPtr<FEntity> & Entity,bool bSaveSelection)
```

AST · строки 310–327

```
312 Если (Ar.IsLoading())
314   Объявляет — FIdent OldId = 0;
315   Операция — Ar << OldId
316   Вызывает Ar.SetReferencedEntityOrAddToWaitingList(OldId, Entity)
318 Иначе
320   Объявляет — FIdent Id = Entity.IsValid() ? Entity->GetId() : 0;
321   Операция — Ar << Id
322   Если (bSaveSelection && Id)
324     Вызывает Ar.AddEntityToSave(Id)
```

<a id="sym-1273525"></a>

## UE::CADKernel::FEntity::SerializeIdent

Source/Runtime/Datasmith/CADKernel/Base/Private/Core/CADEntity.cpp, строка 329 · function

```
void UE::CADKernel::FEntity::SerializeIdent(FCADKernelArchive & Ar,TWeakPtr<FEntity> & Entity,bool bSaveSelection)
```

AST · строки 329–346

```
331 Если (Ar.Archive.IsLoading())
333   Объявляет — FIdent OldId;
334   Операция — Ar.Archive << OldId
335   Вызывает Ar.SetReferencedEntityOrAddToWaitingList(OldId, Entity)
337 Иначе
339   Объявляет — FIdent Id = Entity.IsValid() ? Entity.Pin()->GetId() : 0;
340   Операция — Ar.Archive << Id
341   Если (bSaveSelection && Id)
343     Вызывает Ar.AddEntityToSave(Id)
```

<a id="sym-1273526"></a>

## UE::CADKernel::FEntity::SerializeIdent

Source/Runtime/Datasmith/CADKernel/Base/Private/Core/CADEntity.cpp, строка 348 · function

```
void UE::CADKernel::FEntity::SerializeIdent(FCADKernelArchive & Ar,FEntity ** Entity,bool bSaveSelection)
```

AST · строки 348–365

```
350 Если (Ar.Archive.IsLoading())
352   Объявляет — FIdent OldId;
353   Операция — Ar.Archive << OldId
354   Вызывает Ar.SetReferencedEntityOrAddToWaitingList(OldId, Entity)
356 Иначе
358   Объявляет — FIdent Id = *Entity ? (*Entity)->GetId() : 0;
359   Операция — Ar.Archive << Id
360   Если (bSaveSelection && Id)
362     Вызывает Ar.AddEntityToSave(Id)
```

<a id="sym-1273527"></a>

## UE::CADKernel::FEntity::SetId

Source/Runtime/Datasmith/CADKernel/Base/Private/Core/CADEntity.cpp, строка 367 · function

```
bool UE::CADKernel::FEntity::SetId(FDatabase & Database)
```

AST · строки 367–376

```
369 Если (Id < 1)
371   Вызывает Database.AddEntity(AsShared())
372   Операция — ++Database.EntityCount
373   Возвращает true
375 Возвращает Database.bForceSpawning || false
```

<a id="sym-1273528"></a>

## UE::CADKernel::FDatabase::FDatabase

Source/Runtime/Datasmith/CADKernel/Base/Private/Core/Database.cpp, строка 24 · function

```
UE::CADKernel::FDatabase::FDatabase()
```

AST · строки 24–33

```
26 Вызывает DatabaseEntities.Reserve(DataBaseInitialSize)
27 Вызывает AvailableIdents.Reserve(DataBaseInitialSize)
28 Вызывает DatabaseEntities.Add(TSharedPtr<FEntity>())
30 Записывает в Model значение FEntity::MakeShared<FModel>()
32 Вызывает AddEntity(Model.ToSharedRef())
```

<a id="sym-1273529"></a>

## UE::CADKernel::FDatabase::GetModelAsShared

Source/Runtime/Datasmith/CADKernel/Base/Private/Core/Database.cpp, строка 35 · function

```
TSharedPtr<FModel> UE::CADKernel::FDatabase::GetModelAsShared()
```

AST · строки 35–43

```
37 Если (!Model.IsValid())
39   Записывает в Model значение FEntity::MakeShared<FModel>()
40   Вызывает AddEntity(Model.ToSharedRef())
42 Возвращает Model
```

<a id="sym-1273530"></a>

## UE::CADKernel::FDatabase::CreateId

Source/Runtime/Datasmith/CADKernel/Base/Private/Core/Database.cpp, строка 45 · function

```
FIdent UE::CADKernel::FDatabase::CreateId()
```

AST · строки 45–57

```
47 Если (AvailableIdents.Num() > 0)
49   Возвращает AvailableIdents.Pop(EAllowShrinking::No)
51 Иначе
53   Объявляет — FIdent NewIdent = (FIdent)DatabaseEntities.Num();
54   Вызывает DatabaseEntities.Add(TSharedPtr<FEntity>())
55   Возвращает NewIdent
```

<a id="sym-1273531"></a>

## UE::CADKernel::FDatabase::RemoveEntity

Source/Runtime/Datasmith/CADKernel/Base/Private/Core/Database.cpp, строка 59 · function

```
void UE::CADKernel::FDatabase::RemoveEntity(FEntity & Entity)
```

AST · строки 59–84

```
61 Объявляет — FIdent EntityId = Entity.GetId();
62 Если (EntityId == 0)
64   Вызывает UE_LOGF(LogCADKernelBase, Verbose, "Warning in FDataBasse::RemoveEntity: the entity is not in the database.\n")
66 Иначе
66   Если (EntityId >= (FIdent)DatabaseEntities.Num())
68     Вызывает UE_LOGF(LogCADKernelBase, Verbose, "Warning in FDataBasse::RemoveEntity: the Id=%d is not yet defined, the entity has never exist.\n", EntityId)
70   Иначе
70     Если (DatabaseEntities[EntityId].IsValid())
72       Если (DatabaseEntities[EntityId].Get() != &Entity)
74         Вызывает UE_LOGF(LogCADKernelBase, Verbose, "Warning in FDataBasse::RemoveEntity: the entity with Id=%d is not in the database.\n", EntityId)
75         Завершает вызов без значения
77       Записывает в DatabaseEntities[EntityId] значение TSharedPtr<FEntity>()
78       Вызывает AvailableIdents.Add(EntityId)
80     Иначе
82       Вызывает UE_LOGF(LogCADKernelBase, Verbose, "Warning in FDataBasse::RemoveEntity: the entity with Id=%d is already deleted.\n", EntityId)
```

<a id="sym-1273532"></a>

## UE::CADKernel::FDatabase::RemoveEntity

Source/Runtime/Datasmith/CADKernel/Base/Private/Core/Database.cpp, строка 86 · function

```
void UE::CADKernel::FDatabase::RemoveEntity(FIdent EntityId)
```

AST · строки 86–101

```
88 Если (EntityId >= (FIdent)DatabaseEntities.Num())
90   Вызывает UE_LOGF(LogCADKernelBase, Verbose, "Warning in FDataBasse::RemoveEntity: the Id=%d is not yet defined, the entity has never exist.\n", EntityId)
92 Иначе
92   Если (DatabaseEntities[EntityId].IsValid())
94     Записывает в DatabaseEntities[EntityId] значение TSharedPtr<FEntity>()
95     Вызывает AvailableIdents.Add(EntityId)
97   Иначе
99     Вызывает UE_LOGF(LogCADKernelBase, Verbose, "Warning in FDataBasse::RemoveEntity: the entity with Id=%d is already deleted.\n", EntityId)
```

<a id="sym-1273533"></a>

## UE::CADKernel::FDatabase::GetEntity

Source/Runtime/Datasmith/CADKernel/Base/Private/Core/Database.cpp, строка 103 · function

```
TSharedPtr<FEntity> UE::CADKernel::FDatabase::GetEntity(FIdent EntityId) const
```

AST · строки 103–115

```
105 Если (EntityId >= (FIdent)DatabaseEntities.Num())
107   Вызывает UE_LOGF(LogCADKernelBase, Verbose, "Warning in FDataBasse::GetEntity: the Id=%d is not yet defined\n", EntityId)
108   Возвращает TSharedPtr<FEntity>()
110 Если (!DatabaseEntities[EntityId].IsValid())
112   Вызывает UE_LOGF(LogCADKernelBase, Verbose, "Warning in FDataBasse::GetEntity: the entity with Id=%d no longer exists.\n", EntityId)
114 Возвращает DatabaseEntities[EntityId]
```

<a id="sym-1273534"></a>

## UE::CADKernel::FDatabase::GetEntities

Source/Runtime/Datasmith/CADKernel/Base/Private/Core/Database.cpp, строка 117 · function

```
void UE::CADKernel::FDatabase::GetEntities(const TArray<FIdent> & EntityIds,TArray<TSharedPtr<FEntity>> & Entities) const
```

AST · строки 117–135

```
119 Вызывает Entities.Empty(EntityIds.Num())
121 Перебор — for (FIdent EntityId : EntityIds)
123   Объявляет — TSharedPtr<FEntity> Entity = GetEntity(EntityId);
124   Если (!Entity.IsValid() || Entity->IsDeleted() || Entity->IsProcessed())
126     Переходит к следующей итерации — continue;
128   Вызывает Entity->SetProcessedMarker()
129   Вызывает Entities.Add(Entity)
131 Перебор — for (TSharedPtr<FEntity>& Entity : Entities)
133   Вызывает Entity->ResetProcessedMarker()
```

<a id="sym-1273535"></a>

## UE::CADKernel::FDatabase::GetEntities

Source/Runtime/Datasmith/CADKernel/Base/Private/Core/Database.cpp, строка 137 · function

```
void UE::CADKernel::FDatabase::GetEntities(const TArray<FIdent> & EntityIds,TArray<FEntity * > & Entities) const
```

AST · строки 137–156

```
139 Вызывает Entities.Empty(EntityIds.Num())
141 Перебор — for (FIdent EntityId : EntityIds)
143   Объявляет — TSharedPtr<FEntity> Entity = GetEntity(EntityId);
144   Если (!Entity.IsValid() || Entity->IsDeleted() || Entity->IsProcessed())
146     Переходит к следующей итерации — continue;
149   Вызывает Entity->SetProcessedMarker()
150   Вызывает Entities.Add(Entity.Get())
152 Перебор — for (FEntity* Entity : Entities)
154   Вызывает Entity->ResetProcessedMarker()
```

<a id="sym-1273536"></a>

## UE::CADKernel::FDatabase::GetTopologicalEntities

Source/Runtime/Datasmith/CADKernel/Base/Private/Core/Database.cpp, строка 158 · function

```
void UE::CADKernel::FDatabase::GetTopologicalEntities(const TArray<FIdent> & EntityIds,TArray<FTopologicalEntity * > & Entities) const
```

AST · строки 158–180

```
160 Вызывает Entities.Empty(EntityIds.Num())
162 Перебор — for (FIdent EntityId : EntityIds)
164   Объявляет — TSharedPtr<FEntity> Entity = GetEntity(EntityId);
165   Если (!Entity.IsValid() || Entity->IsDeleted() || Entity->IsProcessed())
167     Переходит к следующей итерации — continue;
170   Если (Entity->IsTopologicalEntity())
172     Вызывает Entity->SetProcessedMarker()
173     Вызывает Entities.Add((FTopologicalEntity*) Entity.Get())
176 Перебор — for (FTopologicalEntity* Entity : Entities)
178   Вызывает Entity->ResetProcessedMarker()
```

<a id="sym-1273537"></a>

## UE::CADKernel::FDatabase::GetTopologicalShapeEntities

Source/Runtime/Datasmith/CADKernel/Base/Private/Core/Database.cpp, строка 182 · function

```
void UE::CADKernel::FDatabase::GetTopologicalShapeEntities(const TArray<FIdent> & EntityIds,TArray<FTopologicalShapeEntity * > & Entities) const
```

AST · строки 182–208

```
184 Вызывает Entities.Empty(EntityIds.Num())
187 Объявляет — TSet<FIdent> AddedComponents;
188 Вызывает AddedComponents.Reserve(EntityIds.Num())
190 Перебор — for (FIdent EntityId : EntityIds)
192   Объявляет — TSharedPtr<FEntity> Entity = GetEntity(EntityId);
193   Если (!Entity.IsValid() || Entity->IsDeleted())
195     Переходит к следующей итерации — continue;
198   Если (Entity->IsTopologicalShapeEntity())
200     Вызывает Entity->SetProcessedMarker()
201     Вызывает Entities.Add((FTopologicalShapeEntity*) Entity.Get())
204 Перебор — for (FTopologicalShapeEntity* Entity : Entities)
206   Вызывает Entity->ResetProcessedMarker()
```

<a id="sym-1273538"></a>

## UE::CADKernel::FCADKernelArchive::SetReferencedEntityOrAddToWaitingList

Source/Runtime/Datasmith/CADKernel/Base/Private/Core/Database.cpp, строка 210 · function

```
void UE::CADKernel::FCADKernelArchive::SetReferencedEntityOrAddToWaitingList(FIdent ArchiveId,FEntity ** Entity)
```

Передаёт управление Session.Database.SetReferencedEntityOrAddToWaitingList с аргументами ArchiveId, Entity. Сам вызов записан как отдельная инструкция.

AST · строки 210–213

```
212 Вызывает Session.Database.SetReferencedEntityOrAddToWaitingList(ArchiveId, Entity)
```

<a id="sym-1273539"></a>

## UE::CADKernel::FCADKernelArchive::SetReferencedEntityOrAddToWaitingList

Source/Runtime/Datasmith/CADKernel/Base/Private/Core/Database.cpp, строка 215 · function

```
void UE::CADKernel::FCADKernelArchive::SetReferencedEntityOrAddToWaitingList(FIdent ArchiveId,TWeakPtr<FEntity> & Entity)
```

Передаёт управление Session.Database.SetReferencedEntityOrAddToWaitingList с аргументами ArchiveId, Entity. Сам вызов записан как отдельная инструкция.

AST · строки 215–218

```
217 Вызывает Session.Database.SetReferencedEntityOrAddToWaitingList(ArchiveId, Entity)
```

<a id="sym-1273540"></a>

## UE::CADKernel::FCADKernelArchive::SetReferencedEntityOrAddToWaitingList

Source/Runtime/Datasmith/CADKernel/Base/Private/Core/Database.cpp, строка 220 · function

```
void UE::CADKernel::FCADKernelArchive::SetReferencedEntityOrAddToWaitingList(FIdent ArchiveId,TSharedPtr<FEntity> & Entity)
```

Передаёт управление Session.Database.SetReferencedEntityOrAddToWaitingList с аргументами ArchiveId, Entity. Сам вызов записан как отдельная инструкция.

AST · строки 220–223

```
222 Вызывает Session.Database.SetReferencedEntityOrAddToWaitingList(ArchiveId, Entity)
```

<a id="sym-1273541"></a>

## UE::CADKernel::FCADKernelArchive::AddEntityToSave

Source/Runtime/Datasmith/CADKernel/Base/Private/Core/Database.cpp, строка 225 · function

```
void UE::CADKernel::FCADKernelArchive::AddEntityToSave(FIdent Id)
```

Передаёт управление Session.Database.AddEntityToSave с аргументами Id. Сам вызов записан как отдельная инструкция.

AST · строки 225–228

```
227 Вызывает Session.Database.AddEntityToSave(Id)
```

<a id="sym-1273542"></a>

## UE::CADKernel::FCADKernelArchive::AddEntityFromArchive

Source/Runtime/Datasmith/CADKernel/Base/Private/Core/Database.cpp, строка 230 · function

```
void UE::CADKernel::FCADKernelArchive::AddEntityFromArchive(TSharedPtr<FEntity> & Entity)
```

Передаёт управление Session.Database.AddEntityFromArchive с аргументами Entity. Сам вызов записан как отдельная инструкция.

AST · строки 230–233

```
232 Вызывает Session.Database.AddEntityFromArchive(Entity)
```

<a id="sym-1273543"></a>

## UE::CADKernel::FDatabase::SerializeSelection

Source/Runtime/Datasmith/CADKernel/Base/Private/Core/Database.cpp, строка 235 · function

```
void UE::CADKernel::FDatabase::SerializeSelection(FCADKernelArchive & Ar,const TArray<FIdent> & SelectionIds)
```

AST · строки 235–299

```
237 Вызывает TRACE_CPUPROFILER_EVENT_SCOPE(FDatabase::Serialize)
239 Вызывает ensureCADKernel(Ar.IsSaving())
241 Записывает в bIsRecursiveSerialization значение true
243 Вызывает Ar.Session.Serialize(Ar)
245 Объявляет — int32 DatabaseSize = DatabaseEntities.Num();
246 Операция — Ar << DatabaseSize
248 Вызывает EntitiesToBeSerialized.Empty()
249 Вызывает NotYetSerialized.Empty()
252 Объявляет — TSharedRef<FModel> TmpModel = FEntity::MakeShared<FModel>();
253 Вызывает TmpModel->SpawnIdent(*this)
254 Вызывает AddEntityToSave(TmpModel->GetId())
256 Перебор — for (FIdent EntityId : SelectionIds)
258   Объявляет — TSharedPtr<FEntity> Entity = GetEntity(EntityId);
259   Если (!Entity.IsValid() || Entity->IsDeleted())
261     Переходит к следующей итерации — continue;
264   Выбор ветви — switch(Entity->GetEntityType())
266     Ветка EEntity::Model
267       Вызывает TmpModel->Copy(StaticCastSharedRef<FModel>(Entity.ToSharedRef()))
268       Выходит из ближайшего цикла или switch — break;
269     Ветка EEntity::Body
270       Вызывает TmpModel->Add(StaticCastSharedRef<FBody>(Entity.ToSharedRef()))
271       Выходит из ближайшего цикла или switch — break;
272     Ветка default
273       Вызывает AddEntityToSave(EntityId)
274       Выходит из ближайшего цикла или switch — break;
278 Объявляет — int32 Index = 0;
279 Объявляет — FIdent EntityIdToSave;
280 Цикл с условием — while(NotYetSerialized.Dequeue(EntityIdToSave))
282   Объявляет — TSharedPtr<FEntity> Entity = GetEntity(EntityIdToSave);
283   Если (!Entity.IsValid() || Entity->IsDeleted())
285     Переходит к следующей итерации — continue;
288   Объявляет — EEntity Type = Entity->GetEntityType();
289   Операция — Ar << Type
290   Вызывает Entity->Serialize(Ar)
291   Операция — Index++
294 Вызывает EntitiesToBeSerialized.Empty()
295 Вызывает NotYetSerialized.Empty()
296 Записывает в bIsRecursiveSerialization значение false
298 Вызывает RemoveEntity(TmpModel->GetId())
```

<a id="sym-1273544"></a>

## UE::CADKernel::FDatabase::Serialize

Source/Runtime/Datasmith/CADKernel/Base/Private/Core/Database.cpp, строка 301 · function

```
void UE::CADKernel::FDatabase::Serialize(FCADKernelArchive & Ar)
```

AST · строки 301–329

```
303 Вызывает TRACE_CPUPROFILER_EVENT_SCOPE(FDatabase::Serialize)
305 Вызывает ensureCADKernel(Ar.IsSaving())
307 Вызывает SpawnEntityIdent(GetModel(), true)
309 Вызывает Ar.Session.Serialize(Ar)
311 Объявляет — int32 DatabaseSize = DatabaseEntities.Num();
312 Операция — Ar << DatabaseSize
314 Объявляет — int32 Index = 0;
315 Перебор — for (TSharedPtr<FEntity> Entity : DatabaseEntities)
317   Если (!Entity.IsValid() || Entity->IsDeleted())
319     Объявляет — EEntity Type = EEntity::None;
320     Операция — Ar << Type
321     Переходит к следующей итерации — continue;
324   Объявляет — EEntity Type = Entity->GetEntityType();
325   Операция — Ar << Type
326   Вызывает Entity->Serialize(Ar)
327   Операция — Index++
```

<a id="sym-1273545"></a>

## UE::CADKernel::FDatabase::Deserialize

Source/Runtime/Datasmith/CADKernel/Base/Private/Core/Database.cpp, строка 331 · function

```
void UE::CADKernel::FDatabase::Deserialize(FCADKernelArchive & Ar)
```

AST · строки 331–363

```
333 Вызывает TRACE_CPUPROFILER_EVENT_SCOPE(FDatabase::Deserialize)
335 Вызывает ensureCADKernel(Ar.IsLoading())
337 Вызывает Ar.Session.Serialize(Ar)
339 Объявляет — int32 ArchiveSize = 0;
340 Операция — Ar << ArchiveSize
341 Вызывает DatabaseEntities.Reserve((int32)(DatabaseEntities.Num() + ArchiveSize * 1.5))
342 Обновляет ArchiveSize операцией += с 10
343 Вызывает ArchiveIdToWaitingSharedPointers.SetNum(ArchiveSize)
344 Вызывает ArchiveIdToWaitingWeakPointers.SetNum(ArchiveSize)
345 Вызывает ArchiveIdToWaitingPointers.SetNum(ArchiveSize)
346 Вызывает ArchiveEntities.Init(TSharedPtr<FEntity>(), ArchiveSize)
348 Объявляет — int64 TotalSize = Ar.TotalSize();
349 Объявляет — int32 Index = 0;
350 Цикл — for( ; Ar.Tell() < TotalSize; ++Index)
352   Объявляет — TSharedPtr<FEntity> Entity = FEntity::Deserialize(Ar);
356 Если (Index < ArchiveSize)
358   Вызывает CleanArchiveEntities()
361 Вызывает ArchiveIdToWaitingSharedPointers.Empty()
362 Вызывает ArchiveEntities.Empty()
```

<a id="sym-1273546"></a>

## UE::CADKernel::FDatabase::CleanArchiveEntities

Source/Runtime/Datasmith/CADKernel/Base/Private/Core/Database.cpp, строка 365 · function

```
void UE::CADKernel::FDatabase::CleanArchiveEntities()
```

AST · строки 365–470

```
368 Вызывает GetModel()
370 Объявляет — int32 FaceCount = 0;
371 Объявляет — int32 ShellCount = 0;
372 Перебор — for (TSharedPtr<FEntity> Entity : ArchiveEntities)
374   Если (Entity.IsValid() && !Entity->IsDeleted())
376     Выбор ветви — switch (Entity->GetEntityType())
378       Ветка EEntity::EdgeLink
380         Объявляет — TSharedPtr<FEdgeLink> EdgeLink = StaticCastSharedPtr<FEdgeLink>(Entity);
381         Вызывает EdgeLink->CleanLink()
382         Вызывает ensureCADKernel(EdgeLink->GetTwinEntityNum())
383         Выходит из ближайшего цикла или switch — break;
385       Ветка EEntity::VertexLink
387         Объявляет — TSharedPtr<FVertexLink> VertexLink = StaticCastSharedPtr<FVertexLink>(Entity);
388         Вызывает VertexLink->CleanLink()
389         Выходит из ближайшего цикла или switch — break;
391       Ветка EEntity::Body
393         Объявляет — TSharedPtr<FBody> Body = StaticCastSharedPtr<FBody>(Entity);
394         Перебор — for (const TSharedPtr<FShell>& Shell : Body->GetShells())
396           Вызывает Shell->SetMarker1()
398         Вызывает Model->Add(StaticCastSharedPtr<FBody>(Entity))
399         Выходит из ближайшего цикла или switch — break;
401       Ветка EEntity::Shell
403         Объявляет — TSharedPtr<FShell> Shell = StaticCastSharedPtr<FShell>(Entity);
404         Перебор — for (const FOrientedFace& Face : Shell->GetFaces())
406           Вызывает Face.Entity->SetMarker1()
408         Операция — ShellCount++
409         Выходит из ближайшего цикла или switch — break;
411       Ветка EEntity::TopologicalFace
413         Операция — FaceCount++
415       Ветка default
416         Выходит из ближайшего цикла или switch — break;
422 Объявляет — TArray<TSharedPtr<FTopologicalFace>> IndependantFaces;
423 Вызывает IndependantFaces.Reserve(FaceCount)
424 Объявляет — TArray<TSharedPtr<FBody>> NewBodies;
425 Вызывает NewBodies.Reserve(ShellCount)
428 Перебор — for (TSharedPtr<FEntity> Entity : ArchiveEntities)
430   Если (Entity.IsValid() && !Entity->IsDeleted())
432     Выбор ветви — switch (Entity->GetEntityType())
434       Ветка EEntity::Shell
436         Объявляет — TSharedPtr<FShell> Shell = StaticCastSharedPtr<FShell>(Entity);
437         Если (Shell->HasMarker1())
439           Вызывает Shell->ResetMarker1()
441         Иначе
444           Объявляет — TSharedRef<FBody> Body = FEntity::MakeShared<FBody>();
445           Вызывает Body->AddShell(Shell.ToSharedRef())
446           Вызывает NewBodies.Emplace(Body)
448         Выходит из ближайшего цикла или switch — break;
450       Ветка EEntity::TopologicalFace
452         Объявляет — TSharedPtr<FTopologicalFace> Face= StaticCastSharedPtr<FTopologicalFace>(Entity);
453         Если (Face->HasMarker1())
455           Вызывает Face->ResetMarker1()
457         Иначе
459           Вызывает IndependantFaces.Emplace(Face)
461         Выходит из ближайшего цикла или switch — break;
463       Ветка default
464         Выходит из ближайшего цикла или switch — break;
469 Вызывает Model->Append(NewBodies)
```

<a id="sym-1273547"></a>

## UE::CADKernel::FDatabase::Empty

Source/Runtime/Datasmith/CADKernel/Base/Private/Core/Database.cpp, строка 472 · function

```
void UE::CADKernel::FDatabase::Empty()
```

AST · строки 472–478

```
474 Вызывает Model.Reset()
475 Вызывает DatabaseEntities.Empty(DataBaseInitialSize)
476 Вызывает DatabaseEntities.Add(TSharedPtr<FEntity>())
477 Вызывает AvailableIdents.Empty(DataBaseInitialSize)
```

<a id="sym-1273548"></a>

## UE::CADKernel::FDatabase::SpawnEntityIdents

Source/Runtime/Datasmith/CADKernel/Base/Private/Core/Database.cpp, строка 480 · function

```
uint32 UE::CADKernel::FDatabase::SpawnEntityIdents(const TArray<TSharedPtr<FEntity>> & SelectedEntities,bool bInForceSpawning)
```

AST · строки 480–495

```
482 Записывает в bForceSpawning значение bInForceSpawning
483 Записывает в EntityCount значение 0
484 Перебор — for (TSharedPtr<FEntity> Entity : SelectedEntities)
486   Если (!Entity.IsValid() || Entity->IsDeleted())
488     Переходит к следующей итерации — continue;
491   Вызывает Entity->SpawnIdent(*this)
493 Записывает в bForceSpawning значение false
494 Возвращает EntityCount
```

<a id="sym-1273549"></a>

## UE::CADKernel::FDatabase::SpawnEntityIdents

Source/Runtime/Datasmith/CADKernel/Base/Private/Core/Database.cpp, строка 497 · function

```
uint32 UE::CADKernel::FDatabase::SpawnEntityIdents(const TArray<FEntity * > & SelectedEntities,bool bInForceSpawning)
```

AST · строки 497–512

```
499 Записывает в bForceSpawning значение bInForceSpawning
500 Записывает в EntityCount значение 0
501 Перебор — for (FEntity* Entity : SelectedEntities)
503   Если (Entity == nullptr || Entity->IsDeleted())
505     Переходит к следующей итерации — continue;
508   Вызывает Entity->SpawnIdent(*this)
510 Записывает в bForceSpawning значение false
511 Возвращает EntityCount
```

<a id="sym-1273550"></a>

## UE::CADKernel::FDatabase::SpawnEntityIdent

Source/Runtime/Datasmith/CADKernel/Base/Private/Core/Database.cpp, строка 514 · function

```
uint32 UE::CADKernel::FDatabase::SpawnEntityIdent(FEntity & Entity,bool bInForceSpawning)
```

AST · строки 514–526

```
516 Если (Entity.IsDeleted())
518   Возвращает 0
521 Записывает в bForceSpawning значение bInForceSpawning
522 Записывает в EntityCount значение 0
523 Вызывает Entity.SpawnIdent(*this)
524 Записывает в bForceSpawning значение false
525 Возвращает EntityCount
```

<a id="sym-1273551"></a>

## UE::CADKernel::FDatabase::ExpandSelection

Source/Runtime/Datasmith/CADKernel/Base/Private/Core/Database.cpp, строка 528 · function

```
void UE::CADKernel::FDatabase::ExpandSelection(const TArray<TSharedPtr<FEntity>> & Entities,const TSet<EEntity> & Filters,TArray<TSharedPtr<FEntity>> & Selection) const
```

AST · строки 528–541

```
530 Объявляет — TSet<TSharedPtr<FEntity>> EntitySet;
531 Вызывает ExpandSelection(Entities, Filters, EntitySet)
532 Перебор — for (TSharedPtr<FEntity> Entity : EntitySet)
534   Если (!Entity.IsValid() || Entity->IsDeleted())
536     Переходит к следующей итерации — continue;
539   Вызывает Selection.Add(Entity)
```

<a id="sym-1273552"></a>

## UE::CADKernel::FDatabase::ExpandSelection

Source/Runtime/Datasmith/CADKernel/Base/Private/Core/Database.cpp, строка 543 · function

```
void UE::CADKernel::FDatabase::ExpandSelection(const TArray<TSharedPtr<FEntity>> & Entities,const TSet<EEntity> & Filter,TSet<TSharedPtr<FEntity>> & Selection) const
```

AST · строки 543–554

```
545 Перебор — for (TSharedPtr<FEntity> Entity : Entities)
547   Если (!Entity.IsValid() || Entity->IsDeleted())
549     Переходит к следующей итерации — continue;
552   Вызывает ExpandSelection(Entity, Filter, Selection)
```

<a id="sym-1273553"></a>

## UE::CADKernel::FDatabase::ExpandSelection

Source/Runtime/Datasmith/CADKernel/Base/Private/Core/Database.cpp, строка 556 · function

```
void UE::CADKernel::FDatabase::ExpandSelection(TSharedPtr<FEntity> Entity,const TSet<EEntity> & Filter,TSet<TSharedPtr<FEntity>> & Selection) const
```

AST · строки 556–616

```
558 Если (!Entity.IsValid() || Entity->IsDeleted())
560   Завершает вызов без значения
563 Объявляет — EEntity Type = Entity->GetEntityType();
565 Если (Filter.Contains(Type))
567   Вызывает Selection.Add(Entity)
570 Выбор ветви — switch (Entity->GetEntityType())
573   Ветка EEntity::TopologicalEdge
575     Объявляет — TSharedPtr<FTopologicalEdge>Edge = StaticCastSharedPtr<FTopologicalEdge>(Entity);
576     Вызывает ExpandSelection(Edge->GetCurve(), Filter, Selection)
577     Выходит из ближайшего цикла или switch — break;
580   Ветка EEntity::Model
582     Объявляет — TSharedPtr<FModel> InModel = StaticCastSharedPtr<FModel>(Entity);
583     Перебор — for (const TSharedPtr<FBody>& Body : InModel->GetBodies())
585       Вызывает ExpandSelection(Body, Filter, Selection)
588     Выходит из ближайшего цикла или switch — break;
591   Ветка EEntity::Body
593     Объявляет — TSharedPtr<FBody> Body = StaticCastSharedPtr<FBody>(Entity);
594     Перебор — for (const TSharedPtr<FShell>& Shell : Body->GetShells())
596       Перебор — for (const FOrientedFace& Face : Shell->GetFaces())
598         Вызывает ExpandSelection(Face.Entity, Filter, Selection)
601     Выходит из ближайшего цикла или switch — break;
604   Ветка EEntity::MeshModel
606     Вызывает ensureCADKernel(false)
607     Выходит из ближайшего цикла или switch — break;
610   Ветка default
612     Выходит из ближайшего цикла или switch — break;
```

<a id="sym-1273554"></a>

## UE::CADKernel::FDatabase::TopologicalEntitiesSelection

Source/Runtime/Datasmith/CADKernel/Base/Private/Core/Database.cpp, строка 618 · function

```
void UE::CADKernel::FDatabase::TopologicalEntitiesSelection(const TArray<TSharedPtr<FEntity>> & Entities,TArray<TSharedPtr<FTopologicalEntity>> & OutTopoEntities,bool bFindSurfaces,bool bFindEdges,bool bFindVertices) const
```

AST · строки 618–627

```
620 Объявляет — TSet<EEntity> Filter;
621 Если (bFindSurfaces)
621   Вызывает Filter.Add(EEntity::TopologicalFace)
622 Если (bFindEdges)
622   Вызывает Filter.Add(EEntity::TopologicalEdge)
623 Если (bFindVertices)
623   Вызывает Filter.Add(EEntity::TopologicalVertex)
625 Вызывает OutTopoEntities.Empty(FMath::Max(Entities.Num(), (int32)100))
626 Вызывает ExpandSelection(Entities, Filter, (TArray<TSharedPtr<FEntity>>&) OutTopoEntities)
```

<a id="sym-1273555"></a>

## UE::CADKernel::FDatabase::CadEntitiesSelection

Source/Runtime/Datasmith/CADKernel/Base/Private/Core/Database.cpp, строка 629 · function

```
void UE::CADKernel::FDatabase::CadEntitiesSelection(const TArray<TSharedPtr<FEntity>> & Entities,TArray<TSharedPtr<FEntity>> & OutCADEntities) const
```

AST · строки 629–640

```
631 Объявляет — TSet<EEntity> Filter;
632 Вызывает Filter.Add(EEntity::TopologicalFace)
633 Вызывает Filter.Add(EEntity::TopologicalEdge)
634 Вызывает Filter.Add(EEntity::TopologicalVertex)
635 Вызывает Filter.Add(EEntity::Curve)
636 Вызывает Filter.Add(EEntity::Surface)
638 Вызывает OutCADEntities.Empty(FMath::Max(Entities.Num(), (int32)100))
639 Вызывает ExpandSelection(Entities, Filter, OutCADEntities)
```

<a id="sym-1273556"></a>

## UE::CADKernel::FDatabase::MeshEntitiesSelection

Source/Runtime/Datasmith/CADKernel/Base/Private/Core/Database.cpp, строка 642 · function

```
void UE::CADKernel::FDatabase::MeshEntitiesSelection(const TArray<TSharedPtr<FEntity>> & Entities,TArray<TSharedPtr<FEntity>> & OutMeshEntities) const
```

AST · строки 642–649

```
644 Объявляет — TSet<EEntity> Filter;
645 Вызывает Filter.Add(EEntity::Mesh)
647 Вызывает OutMeshEntities.Empty(FMath::Max(Entities.Num(), (int32)100))
648 Вызывает ExpandSelection(Entities, Filter, OutMeshEntities)
```

<a id="sym-1273557"></a>

## UE::CADKernel::FDatabase::GetEntitiesOfType

Source/Runtime/Datasmith/CADKernel/Base/Private/Core/Database.cpp, строка 651 · function

```
void UE::CADKernel::FDatabase::GetEntitiesOfType(EEntity Type,TArray<TSharedPtr<FEntity>> & OutEntities) const
```

AST · строки 651–657

```
653 Объявляет — TSet<EEntity> Filter;
654 Вызывает Filter.Add(Type)
656 Вызывает GetEntitiesOfTypes(Filter, OutEntities)
```

<a id="sym-1273558"></a>

## UE::CADKernel::FDatabase::GetEntitiesOfTypes

Source/Runtime/Datasmith/CADKernel/Base/Private/Core/Database.cpp, строка 659 · function

```
void UE::CADKernel::FDatabase::GetEntitiesOfTypes(const TSet<EEntity> & Filter,TArray<TSharedPtr<FEntity>> & OutEntities) const
```

AST · строки 659–674

```
661 Вызывает OutEntities.Empty(100)
662 Перебор — for (TSharedPtr<FEntity> Entity : DatabaseEntities)
664   Если (!Entity.IsValid() || Entity->IsDeleted())
666     Переходит к следующей итерации — continue;
669   Если (Filter.Contains(Entity->GetEntityType()))
671     Вызывает OutEntities.Add(Entity)
```

<a id="sym-1273559"></a>

## UE::CADKernel::FDatabase::GetFirstEntityOfType

Source/Runtime/Datasmith/CADKernel/Base/Private/Core/Database.cpp, строка 676 · function

```
TSharedPtr<FEntity> UE::CADKernel::FDatabase::GetFirstEntityOfType(EEntity Type) const
```

AST · строки 676–691

```
678 Перебор — for (TSharedPtr<FEntity> Entity : DatabaseEntities)
680   Если (!Entity.IsValid() || Entity->IsDeleted())
682     Переходит к следующей итерации — continue;
685   Если (Entity->GetEntityType() == Type)
687     Возвращает Entity
690 Возвращает nullptr
```

<a id="sym-1273560"></a>

## UE::CADKernel::TFactory::FillFreeEntityStack

Source/Runtime/Datasmith/CADKernel/Base/Private/Core/Factory.h, строка 28 · function

```
void UE::CADKernel::TFactory::FillFreeEntityStack()
```

AST · строки 28–40

```
30 Вызывает StackOfEntitySet.AddHead(TArray<ElementType>())
31 Объявляет — TArray<ElementType>& EntityPool = StackOfEntitySet.GetHead()->GetValue();
32 Вызывает EntityPool.SetNum(MaxSize)
33 Перебор — for (ElementType& Entity : EntityPool)
35   Вызывает FreeEntityStack.Add(&Entity)
37 Ветка препроцессора — #ifdef DEBUG_FACTORY
38   Обновляет AllocatedElementNum операцией += с MaxSize
```

<a id="sym-1273561"></a>

## UE::CADKernel::TFactory::TFactory

Source/Runtime/Datasmith/CADKernel/Base/Private/Core/Factory.h, строка 43 · function

```
UE::CADKernel::TFactory::TFactory()
```

Передаёт управление FreeEntityStack.Reserve с аргументами MaxSize. Сам вызов записан как отдельная инструкция.

AST · строки 43–46

```
45 Вызывает FreeEntityStack.Reserve(MaxSize)
```

<a id="sym-1273562"></a>

## UE::CADKernel::TFactory::DeleteEntity

Source/Runtime/Datasmith/CADKernel/Base/Private/Core/Factory.h, строка 48 · function

```
void UE::CADKernel::TFactory::DeleteEntity(ElementType * Entity)
```

AST · строки 48–56

```
50 Вызывает Entity->Clean()
51 Вызывает FreeEntityStack.Add(Entity)
52 Ветка препроцессора — #ifdef DEBUG_FACTORY
53   Операция — UsedElementNum--
54   Вызывает ensureCADKernel(UsedElementNum + FreeEntityStack.Num() == AllocatedElementNum)
```

<a id="sym-1273563"></a>

## UE::CADKernel::TFactory::New

Source/Runtime/Datasmith/CADKernel/Base/Private/Core/Factory.h, строка 58 · function

```
ElementType & UE::CADKernel::TFactory::New()
```

Границы Ctags · строки 58–71

```
60 Ветка препроцессора — #ifdef DEBUG_FACTORY
61   Вызывает ensureCADKernel(UsedElementNum + FreeEntityStack.Num() == AllocatedElementNum)
63 Если (FreeEntityStack.IsEmpty())
65   Вызывает FillFreeEntityStack()
67 Ветка препроцессора — #ifdef DEBUG_FACTORY
68   Операция — UsedElementNum++
70 Возвращает *FreeEntityStack.Pop(EAllowShrinking::No)
```

<a id="sym-1273564"></a>

## UE::CADKernel::FGroup::GetGroupType

Source/Runtime/Datasmith/CADKernel/Base/Private/Core/Group.cpp, строка 17 · function

```
EEntity UE::CADKernel::FGroup::GetGroupType() const
```

AST · строки 17–25

```
19 Если (Entities.Num() == 0)
21   Возвращает EEntity::None
24 Возвращает (*Entities.begin())->GetEntityType()
```

<a id="sym-1273565"></a>

## UE::CADKernel::FGroup::ReplaceEntitiesWithMap

Source/Runtime/Datasmith/CADKernel/Base/Private/Core/Group.cpp, строка 27 · function

```
void UE::CADKernel::FGroup::ReplaceEntitiesWithMap(const TMap<TSharedPtr<FEntity>,TSharedPtr<FEntity>> & Map)
```

AST · строки 27–37

```
29 Перебор — for (const TPair<TSharedPtr<FEntity>, TSharedPtr<FEntity>>& Pair : Map)
31   Если (Entities.Contains(Pair.Key))
33     Вызывает Entities.Remove(Pair.Key)
34     Вызывает Entities.Add(Pair.Value)
```

<a id="sym-1273566"></a>

## UE::CADKernel::FGroup::RemoveNonTopologicalEntities

Source/Runtime/Datasmith/CADKernel/Base/Private/Core/Group.cpp, строка 39 · function

```
void UE::CADKernel::FGroup::RemoveNonTopologicalEntities()
```

AST · строки 39–50

```
41 Цикл — for (auto It = Entities.CreateIterator(); It; ++It)
43   Объявляет — const TSharedPtr<FEntity>& Entity = *It;
44   Объявляет — EEntity Type = Entity->GetEntityType();
45   Если (Type != EEntity::TopologicalFace && Type != EEntity::TopologicalEdge && Type != EEntity::TopologicalVertex)
47     Вызывает It.RemoveCurrent()
```

<a id="sym-1273567"></a>

## UE::CADKernel::FGroup::GetInfo

Source/Runtime/Datasmith/CADKernel/Base/Private/Core/Group.cpp, строка 53 · function

```
FInfoEntity & UE::CADKernel::FGroup::GetInfo(FInfoEntity & Info) const
```

Границы Ctags · строки 53–58

```
55 Возвращает FEntity::GetInfo(Info) .Add(TEXT("Origin"), GroupOriginNames[(int8) GetOrigin()]) .Add(TEXT("Entities"), Entities)
```

<a id="sym-1273568"></a>

## UE::CADKernel::FGroup::SetName

Source/Runtime/Datasmith/CADKernel/Base/Private/Core/Group.cpp, строка 61 · function

```
void UE::CADKernel::FGroup::SetName(const FString & Name)
```

Выполняет присваивание GroupName из Name. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 61–64

```
63 Записывает в GroupName значение Name
```

<a id="sym-1273569"></a>

## UE::CADKernel::FGroup::FGroup

Source/Runtime/Datasmith/CADKernel/Base/Private/Core/Group.h, строка 28 · function

```
UE::CADKernel::FGroup::FGroup()
```

AST · строки 28–31

```
29 Инициализирует — : Origin(EGroupOrigin::Unknown)
30 Пустое тело функции.
```

<a id="sym-1273570"></a>

## UE::CADKernel::FGroup::FGroup

Source/Runtime/Datasmith/CADKernel/Base/Private/Core/Group.h, строка 33 · function

```
UE::CADKernel::FGroup::FGroup(TArray<TSharedPtr<FEntity>> & InEntities)
```

AST · строки 33–37

```
34 Инициализирует — : Origin(EGroupOrigin::Unknown)
36 Вызывает Entities.Append(InEntities)
```

<a id="sym-1273571"></a>

## UE::CADKernel::FGroup::Serialize

Source/Runtime/Datasmith/CADKernel/Base/Private/Core/Group.h, строка 41 · function

```
void UE::CADKernel::FGroup::Serialize(FCADKernelArchive & Ar)
```

AST · строки 41–47

```
43 Вызывает FEntity::Serialize(Ar)
44 Операция — Ar << Origin
45 Операция — Ar << GroupName
46 Вызывает SerializeIdents(Ar, (TArray<TSharedPtr<FEntity>>&) Entities)
```

<a id="sym-1273572"></a>

## UE::CADKernel::FGroup::SpawnIdent

Source/Runtime/Datasmith/CADKernel/Base/Private/Core/Group.h, строка 49 · function

```
void UE::CADKernel::FGroup::SpawnIdent(FDatabase & Database)
```

AST · строки 49–57

```
51 Если (!FEntity::SetId(Database))
53   Завершает вызов без значения
56 Вызывает SpawnIdentOnEntities(Entities, Database)
```

<a id="sym-1273573"></a>

## UE::CADKernel::FGroup::ResetMarkersRecursively

Source/Runtime/Datasmith/CADKernel/Base/Private/Core/Group.h, строка 59 · function

```
void UE::CADKernel::FGroup::ResetMarkersRecursively() const
```

AST · строки 59–63

```
61 Вызывает ResetMarkers()
62 Вызывает ResetMarkersRecursivelyOnEntities(Entities)
```

<a id="sym-1273574"></a>

## UE::CADKernel::FGroup::GetInfo

Source/Runtime/Datasmith/CADKernel/Base/Private/Core/Group.h, строка 66 · prototype

```
FInfoEntity & UE::CADKernel::FGroup::GetInfo(FInfoEntity &) const
```

[Разбор связанной реализации](symbols-1274.md#sym-1273567)

<a id="sym-1273575"></a>

## UE::CADKernel::FGroup::GetEntityType

Source/Runtime/Datasmith/CADKernel/Base/Private/Core/Group.h, строка 69 · function

```
EEntity UE::CADKernel::FGroup::GetEntityType() const
```

AST · строки 69–72

```
71 Возвращает EEntity::None
```

<a id="sym-1273576"></a>

## UE::CADKernel::FGroup::SetName

Source/Runtime/Datasmith/CADKernel/Base/Private/Core/Group.h, строка 74 · prototype

```
void UE::CADKernel::FGroup::SetName(const FString & Name)
```

[Разбор связанной реализации](symbols-1274.md#sym-1273568)

<a id="sym-1273577"></a>

## UE::CADKernel::FGroup::GetName

Source/Runtime/Datasmith/CADKernel/Base/Private/Core/Group.h, строка 76 · function

```
const FString & UE::CADKernel::FGroup::GetName() const
```

Границы Ctags · строки 76–79

```
78 Возвращает GroupName
```

<a id="sym-1273578"></a>

## UE::CADKernel::FGroup::AddEntity

Source/Runtime/Datasmith/CADKernel/Base/Private/Core/Group.h, строка 81 · function

```
void UE::CADKernel::FGroup::AddEntity(TSharedPtr<FEntity> Entity)
```

Передаёт управление Entities.AddUnique с аргументами Entity. Сам вызов записан как отдельная инструкция.

AST · строки 81–84

```
83 Вызывает Entities.AddUnique(Entity)
```

<a id="sym-1273579"></a>

## UE::CADKernel::FGroup::Empty

Source/Runtime/Datasmith/CADKernel/Base/Private/Core/Group.h, строка 86 · function

```
void UE::CADKernel::FGroup::Empty()
```

Передаёт управление Entities.Empty без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 86–89

```
88 Вызывает Entities.Empty()
```

<a id="sym-1273580"></a>

## UE::CADKernel::FGroup::RemoveEntity

Source/Runtime/Datasmith/CADKernel/Base/Private/Core/Group.h, строка 91 · function

```
void UE::CADKernel::FGroup::RemoveEntity(TSharedPtr<FEntity> Entity)
```

Передаёт управление Entities.Remove с аргументами Entity. Сам вызов записан как отдельная инструкция.

AST · строки 91–94

```
93 Вызывает Entities.Remove(Entity)
```

<a id="sym-1273581"></a>

## UE::CADKernel::FGroup::Contains

Source/Runtime/Datasmith/CADKernel/Base/Private/Core/Group.h, строка 96 · function

```
bool UE::CADKernel::FGroup::Contains(TSharedPtr<FEntity> Entity)
```

Возвращает результат Entities.Contains с аргументами Entity. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 96–99

```
98 Возвращает Entities.Contains(Entity)
```

<a id="sym-1273582"></a>

## UE::CADKernel::FGroup::GetOrigin

Source/Runtime/Datasmith/CADKernel/Base/Private/Core/Group.h, строка 101 · function

```
EGroupOrigin UE::CADKernel::FGroup::GetOrigin() const
```

AST · строки 101–104

```
103 Возвращает Origin
```

<a id="sym-1273583"></a>

## UE::CADKernel::FGroup::SetOrigin

Source/Runtime/Datasmith/CADKernel/Base/Private/Core/Group.h, строка 106 · function

```
void UE::CADKernel::FGroup::SetOrigin(EGroupOrigin InOrigin)
```

Выполняет присваивание Origin из InOrigin. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 106–109

```
108 Записывает в Origin значение InOrigin
```

<a id="sym-1273584"></a>

## UE::CADKernel::FGroup::GetGroupType

Source/Runtime/Datasmith/CADKernel/Base/Private/Core/Group.h, строка 111 · prototype

```
EEntity UE::CADKernel::FGroup::GetGroupType() const
```

[Разбор связанной реализации](symbols-1274.md#sym-1273564)

<a id="sym-1273585"></a>

## UE::CADKernel::FGroup::GetValidEntities

Source/Runtime/Datasmith/CADKernel/Base/Private/Core/Group.h, строка 113 · function

```
void UE::CADKernel::FGroup::GetValidEntities(TArray<TSharedPtr<FEntity>> & OutEntities) const
```

AST · строки 113–122

```
115 Перебор — for (TSharedPtr<FEntity> Entity : Entities)
117   Если (Entity.IsValid())
119     Вызывает OutEntities.Add(Entity)
```

<a id="sym-1273586"></a>

## UE::CADKernel::FGroup::GetEntities

Source/Runtime/Datasmith/CADKernel/Base/Private/Core/Group.h, строка 124 · function

```
const TArray<TSharedPtr<FEntity>> & UE::CADKernel::FGroup::GetEntities() const
```

Границы Ctags · строки 124–127

```
126 Возвращает Entities
```

<a id="sym-1273587"></a>

## UE::CADKernel::FGroup::IsEmpty

Source/Runtime/Datasmith/CADKernel/Base/Private/Core/Group.h, строка 129 · function

```
bool UE::CADKernel::FGroup::IsEmpty()
```

Возвращает результат Entities.IsEmpty без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 129–132

```
131 Возвращает Entities.IsEmpty()
```

<a id="sym-1273588"></a>

## UE::CADKernel::FGroup::ReplaceEntitiesWithMap

Source/Runtime/Datasmith/CADKernel/Base/Private/Core/Group.h, строка 134 · prototype

```
void UE::CADKernel::FGroup::ReplaceEntitiesWithMap(const TMap<TSharedPtr<FEntity>,TSharedPtr<FEntity>> & Map)
```

[Разбор связанной реализации](symbols-1274.md#sym-1273565)

<a id="sym-1273589"></a>

## UE::CADKernel::FGroup::RemoveNonTopologicalEntities

Source/Runtime/Datasmith/CADKernel/Base/Private/Core/Group.h, строка 136 · prototype

```
void UE::CADKernel::FGroup::RemoveNonTopologicalEntities()
```

[Разбор связанной реализации](symbols-1274.md#sym-1273566)

<a id="sym-1273590"></a>

## UE::CADKernel::FSession::SaveDatabase

Source/Runtime/Datasmith/CADKernel/Base/Private/Core/Session.cpp, строка 14 · function

```
bool UE::CADKernel::FSession::SaveDatabase(const TCHAR * FileName)
```

AST · строки 14–27

```
16 Объявляет — TSharedPtr<FCADKernelArchive> Archive = FCADKernelArchive::CreateArchiveWriter(*this, FileName);
17 Если (!Archive.IsValid())
19   Вызывает UE_LOGF(LogCADKernelBase, Warning, "The archive file %ls is corrupted\n", FileName)
20   Возвращает false
23 Вызывает Database.Serialize(*Archive)
24 Вызывает Archive->Close()
26 Возвращает true
```

<a id="sym-1273591"></a>

## UE::CADKernel::FSession::SaveDatabase

Source/Runtime/Datasmith/CADKernel/Base/Private/Core/Session.cpp, строка 29 · function

```
bool UE::CADKernel::FSession::SaveDatabase(TArray<uint8> & Bytes)
```

AST · строки 29–42

```
31 Объявляет — TSharedPtr<FCADKernelArchive> Archive = MakeShared<FCADKernelArchive>(*this, Bytes);
32 Если (!Archive.IsValid())
34   Вызывает UE_LOGF(LogCADKernelBase, Warning, "The archive is corrupted\n")
35   Возвращает false
38 Вызывает Database.Serialize(*Archive)
39 Вызывает Archive->Close()
41 Возвращает true
```

<a id="sym-1273592"></a>

## UE::CADKernel::FSession::GetModelAsShared

Source/Runtime/Datasmith/CADKernel/Base/Private/Core/Session.cpp, строка 44 · function

```
TSharedPtr<FModel> UE::CADKernel::FSession::GetModelAsShared()
```

Возвращает результат Database.GetModelAsShared без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 44–47

```
46 Возвращает Database.GetModelAsShared()
```

<a id="sym-1273593"></a>

## UE::CADKernel::FSession::SaveDatabase

Source/Runtime/Datasmith/CADKernel/Base/Private/Core/Session.cpp, строка 49 · function

```
void UE::CADKernel::FSession::SaveDatabase(const TCHAR * FileName,const TArray<FEntity * > & SelectedEntities)
```

AST · строки 49–65

```
51 Объявляет — TArray<FIdent> EntityIds;
52 Вызывает EntityIds.Reserve(SelectedEntities.Num())
54 Вызывает SpawnEntityIdents(SelectedEntities, true)
56 Перебор — for (const FEntity* Entity : SelectedEntities)
58   Вызывает EntityIds.Add(Entity->GetId())
61 Объявляет — TSharedPtr<FCADKernelArchive> Archive = FCADKernelArchive::CreateArchiveWriter(*this, FileName);
63 Вызывает Database.SerializeSelection(*Archive.Get(), EntityIds)
64 Вызывает Archive->Close()
```

<a id="sym-1273594"></a>

## UE::CADKernel::FSession::SaveDatabase

Source/Runtime/Datasmith/CADKernel/Base/Private/Core/Session.cpp, строка 67 · function

```
void UE::CADKernel::FSession::SaveDatabase(const TCHAR * FileName,const TArray<TSharedPtr<FEntity>> & SelectedEntities)
```

AST · строки 67–83

```
69 Объявляет — TArray<FIdent> EntityIds;
70 Вызывает EntityIds.Reserve(SelectedEntities.Num())
72 Вызывает SpawnEntityIdents(SelectedEntities, true)
74 Перебор — for (const TSharedPtr<FEntity>& Entity : SelectedEntities)
76   Вызывает EntityIds.Add(Entity->GetId())
79 Объявляет — TSharedPtr<FCADKernelArchive> Archive = FCADKernelArchive::CreateArchiveWriter(*this, FileName);
81 Вызывает Database.SerializeSelection(*Archive.Get(), EntityIds)
82 Вызывает Archive->Close()
```

<a id="sym-1273595"></a>

## UE::CADKernel::FSession::LoadDatabase

Source/Runtime/Datasmith/CADKernel/Base/Private/Core/Session.cpp, строка 85 · function

```
bool UE::CADKernel::FSession::LoadDatabase(const TCHAR * FilePath)
```

AST · строки 85–109

```
87 Объявляет — TGuardValue<double> GeometricToleranceGuard(GeometricTolerance, 0.01);
89 Объявляет — TSharedPtr<FCADKernelArchive> Archive = FCADKernelArchive::CreateArchiveReader(*this, FilePath);
90 Если (!Archive.IsValid())
92   Вызывает UE_LOGF(LogCADKernelBase, Warning, "The archive file %ls is corrupted\n", FilePath)
93   Возвращает false
96 Объявляет — FModel& Model = GetModel();
98 Вызывает Database.Deserialize(*Archive)
99 Объявляет — FModel* ArchiveModel = Archive->ArchiveModel;
101 Если (ArchiveModel != nullptr)
103   Вызывает ArchiveModel->Empty()
104   Вызывает Database.RemoveEntity(*ArchiveModel)
106 Вызывает Archive->Close()
108 Возвращает true
```

<a id="sym-1273596"></a>

## UE::CADKernel::FSession::LoadDatabase

Source/Runtime/Datasmith/CADKernel/Base/Private/Core/Session.cpp, строка 111 · function

```
bool UE::CADKernel::FSession::LoadDatabase(const TArray<uint8> & Bytes)
```

AST · строки 111–135

```
113 Объявляет — TGuardValue<double> GeometricToleranceGuard(GeometricTolerance, 0.01);
115 Объявляет — TSharedPtr<FCADKernelArchive> Archive = MakeShared<FCADKernelArchive>(*this, Bytes);
116 Если (!Archive.IsValid())
118   Вызывает UE_LOGF(LogCADKernelBase, Warning, "The archive buffer is corrupted\n")
119   Возвращает false
122 Объявляет — FModel& Model = GetModel();
124 Вызывает Database.Deserialize(*Archive)
125 Объявляет — FModel* ArchiveModel = Archive->ArchiveModel;
127 Если (ArchiveModel != nullptr)
129   Вызывает ArchiveModel->Empty()
130   Вызывает Database.RemoveEntity(*ArchiveModel)
132 Вызывает Archive->Close()
134 Возвращает true
```

<a id="sym-1273597"></a>

## UE::CADKernel::FSession::AddDatabase

Source/Runtime/Datasmith/CADKernel/Base/Private/Core/Session.cpp, строка 137 · function

```
void UE::CADKernel::FSession::AddDatabase(const TArray<uint8> & InRawData)
```

AST · строки 137–142

```
139 Объявляет — TGuardValue<double> GeometricToleranceGuard(GeometricTolerance, 0.01);
140 Объявляет — FCADKernelArchive Archive = FCADKernelArchive(*this, InRawData);
141 Вызывает Database.Deserialize(Archive)
```

<a id="sym-1273598"></a>

## UE::CADKernel::FSession::SetGeometricTolerance

Source/Runtime/Datasmith/CADKernel/Base/Private/Core/Session.cpp, строка 144 · function

```
void UE::CADKernel::FSession::SetGeometricTolerance(double NewTolerance)
```

AST · строки 144–149

```
146 Вызывает ensureCADKernel(Database.GetModel().EntityCount() == 0)
147 Записывает в GeometricTolerance значение NewTolerance
148 Вызывает IntersectionTool::SetTolerance(NewTolerance)
```

<a id="sym-1273599"></a>

## UE::CADKernel::FBezierCurve::IsBezier

Source/Runtime/Datasmith/CADKernel/Base/Private/Geo/Curves/BezierCurve.cpp, строка 11 · function

```
bool UE::CADKernel::FBezierCurve::IsBezier(const FNurbsCurveData & NurbsCurveData)
```

AST · строки 11–36

```
13 Объявляет — bool bIsBezier = ((NurbsCurveData.Poles.Num() - 1) % NurbsCurveData.Degree) == 0;
14 Обновляет bIsBezier операцией &= с ((NurbsCurveData.NodalVector.Num() - 2) % NurbsCurveData.Degree) == 0
16 Если (!bIsBezier)
18   Возвращает false
21 Объявляет — const int32 NumSegments = (NurbsCurveData.Poles.Num() - 1) / NurbsCurveData.Degree;
22 Цикл — for (int32 Index = 0, KnotIndex = 1; Index < NumSegments && bIsBezier; ++Index)
24   Объявляет — const double KValue = NurbsCurveData.NodalVector[KnotIndex++];
25   Цикл — for (int32 Jndex = 1; Jndex < NurbsCurveData.Degree; ++Jndex, ++KnotIndex)
27     Если (!FMath::IsNearlyEqual(KValue, NurbsCurveData.NodalVector[KnotIndex], UE_DOUBLE_SMALL_NUMBER))
29       Записывает в bIsBezier значение false
30       Выходит из ближайшего цикла или switch — break;
35 Возвращает bIsBezier
```

<a id="sym-1273600"></a>

## UE::CADKernel::FBezierCurve::FBezierCurve

Source/Runtime/Datasmith/CADKernel/Base/Private/Geo/Curves/BezierCurve.cpp, строка 38 · function

```
UE::CADKernel::FBezierCurve::FBezierCurve(const FNurbsCurveData & NurbsCurveData)
```

AST · строки 38–89

```
40 Вызывает ensureCADKernel(IsBezier(NurbsCurveData))
42 Записывает в Degree значение NurbsCurveData.Degree
43 Записывает в Dimension значение (int8)NurbsCurveData.Dimension
45 Записывает в NumSegments значение (NurbsCurveData.Poles.Num() - 1) / NurbsCurveData.Degree
47 Вызывает NodalVector.SetNum(NumSegments+1)
48 Цикл — for (int32 Index = 0, Offset = Degree; Index <= NumSegments; ++Index, Offset += Degree)
50   Записывает в NodalVector[Index] значение NurbsCurveData.NodalVector[Offset]
53 Записывает в Poles значение NurbsCurveData.Poles
54 Записывает в Weights значение NurbsCurveData.Weights
55 Если (Weights.Num() != Poles.Num())
57   Вызывает Weights.SetNum(Poles.Num())
58   Перебор — for (double& Weight : Weights)
60     Записывает в Weight значение 1.
65 Если (NurbsCurveData.bIsRational)
67   Объявляет — const double WeightRef = Weights[0];
68   Записывает в bIsRational значение false
69   Цикл — for (int32 Index = 1; Index < Weights.Num() && !bIsRational; ++Index)
71     Если (!FMath::IsNearlyEqual(WeightRef, Weights[Index], UE_DOUBLE_SMALL_NUMBER))
73       Записывает в bIsRational значение true
74       Выходит из ближайшего цикла или switch — break;
78   Если (!bIsRational && !FMath::IsNearlyEqual(WeightRef, 1., UE_DOUBLE_SMALL_NUMBER))
80     Объявляет — const double InvWeight = 1. / WeightRef;
81     Перебор — for (FVector& Pole : Poles)
83       Обновляет Pole операцией *= с InvWeight
88 Вызывает Boundary.Set(NodalVector[0], NodalVector[NumSegments])
```

<a id="sym-1273601"></a>

## UE::CADKernel::FBezierCurve::EvaluatePoint

Source/Runtime/Datasmith/CADKernel/Base/Private/Geo/Curves/BezierCurve.cpp, строка 91 · function

```
void UE::CADKernel::FBezierCurve::EvaluatePoint(double Coordinate,FCurvePoint & OutPoint,int32 DerivativeOrder) const
```

AST · строки 91–174

```
94 Если (!ensureCADKernel(Coordinate >= (NodalVector[0] - UE_DOUBLE_SMALL_NUMBER)))
96   Записывает в Coordinate значение NodalVector[0]
99 Если (!ensureCADKernel(Coordinate <= (NodalVector[NumSegments] + UE_DOUBLE_SMALL_NUMBER)))
101   Записывает в Coordinate значение NodalVector[NumSegments]
104 Объявляет — int32 SegmentIndex = 0;
105 Если (FMath::IsNearlyEqual(Coordinate, NodalVector[NumSegments], UE_DOUBLE_SMALL_NUMBER))
107   Записывает в SegmentIndex значение NumSegments - 1
109 Иначе
111   Цикл — for (; SegmentIndex < NumSegments + 1; ++SegmentIndex)
113     Если (Coordinate < NodalVector[SegmentIndex])
115       Операция — --SegmentIndex
116       Выходит из ближайшего цикла или switch — break;
120 Вызывает ensureCADKernel(SegmentIndex < NumSegments)
122 Записывает в OutPoint.DerivativeOrder значение DerivativeOrder
123 Вызывает OutPoint.Init()
126 Объявляет — double NormalizedValue = (Coordinate - NodalVector[SegmentIndex]) / (NodalVector[SegmentIndex + 1] - NodalVector[SegmentIndex]);
128 Если (Degree == 1)
131   Записывает в OutPoint.Point значение Poles[0] * (1. - NormalizedValue) + Poles[1] * NormalizedValue
133 Иначе
135   Объявляет — const int32 Order = Degree + 1;
137   Объявляет — TArray<double> BernsteinCoeffs;
138   Вызывает BernsteinCoeffs.SetNum(DerivativeOrder > 1 ? 3 * Order : (DerivativeOrder > 0 ? 2 * Order : Order))
139   Объявляет — double* Bernstein = BernsteinCoeffs.GetData();
140   Объявляет — double* BernsteinD1 = DerivativeOrder > 0 ? Bernstein + Order : nullptr;
141   Объявляет — double* BernsteinD2 = DerivativeOrder > 1 ? BernsteinD1 + Order : nullptr;
143   Вызывает BSpline::Bernstein(Degree, NormalizedValue, Bernstein, BernsteinD1, BernsteinD2)
145   Объявляет — double Weight = 0.;
146   Цикл — for (int32 Index = 0, PolesIndex = SegmentIndex * Degree; Index < Order; ++Index, ++PolesIndex)
148     Обновляет OutPoint.Point операцией += с Poles[PolesIndex] * Bernstein[Index]
149     Обновляет Weight операцией += с Weights[PolesIndex] * Bernstein[Index]
152   Если (bIsRational)
154     Объявляет — const double InvWeight = 1. / Weight;
155     Обновляет OutPoint.Point операцией *= с InvWeight
158   Если (BernsteinD1)
160     Цикл — for (int32 Index = 0, PolesIndex = SegmentIndex * Degree; Index < Order; ++Index, ++PolesIndex)
162       Обновляет OutPoint.Gradient операцией += с Poles[PolesIndex] * BernsteinD1[Index]
165     Если (BernsteinD2)
167       Цикл — for (int32 Index = 0, PolesIndex = SegmentIndex * Degree; Index < Order; ++Index, ++PolesIndex)
169         Обновляет OutPoint.Laplacian операцией += с Poles[PolesIndex] * BernsteinD2[Index]
```

<a id="sym-1273602"></a>

## UE::CADKernel::FBezierCurve::ApplyMatrix

Source/Runtime/Datasmith/CADKernel/Base/Private/Geo/Curves/BezierCurve.cpp, строка 176 · function

```
TSharedPtr<FEntityGeom> UE::CADKernel::FBezierCurve::ApplyMatrix(const FMatrixH & InMatrix) const
```

AST · строки 176–187

```
178 Объявляет — TArray<FVector> TransformedPoles;
179 Вызывает TransformedPoles.Reserve(Poles.Num())
181 Перебор — for (const FVector& Pole : Poles)
183   Вызывает TransformedPoles.Emplace(InMatrix.Multiply(Pole))
186 Возвращает FEntity::MakeShared<FBezierCurve>(TransformedPoles)
```

<a id="sym-1273603"></a>

## UE::CADKernel::FBezierCurve::Offset

Source/Runtime/Datasmith/CADKernel/Base/Private/Geo/Curves/BezierCurve.cpp, строка 189 · function

```
void UE::CADKernel::FBezierCurve::Offset(const FVector & OffsetDirection)
```

AST · строки 189–195

```
191 Перебор — for (FVector& Pole : Poles)
193   Обновляет Pole операцией += с OffsetDirection
```

<a id="sym-1273604"></a>

## UE::CADKernel::FBezierCurve::GetInfo

Source/Runtime/Datasmith/CADKernel/Base/Private/Geo/Curves/BezierCurve.cpp, строка 198 · function

```
FInfoEntity & UE::CADKernel::FBezierCurve::GetInfo(FInfoEntity & Info) const
```

Границы Ctags · строки 198–203

```
200 Возвращает FCurve::GetInfo(Info) .Add(TEXT("degre"), Poles.Num() - 1) .Add(TEXT("poles"), Poles)
```

<a id="sym-1273605"></a>

## UE::CADKernel::FBezierCurve::ExtendTo

Source/Runtime/Datasmith/CADKernel/Base/Private/Geo/Curves/BezierCurve.cpp, строка 206 · function

```
void UE::CADKernel::FBezierCurve::ExtendTo(const FVector & Point)
```

Передаёт управление PolylineTools::ExtendTo с аргументами Poles, Point. Сам вызов записан как отдельная инструкция.

AST · строки 206–209

```
208 Вызывает PolylineTools::ExtendTo(Poles, Point)
```

<a id="sym-1273606"></a>

## UE::CADKernel::FBezierCurve::FBezierCurve

Source/Runtime/Datasmith/CADKernel/Base/Private/Geo/Curves/BezierCurve.h, строка 24 · function

```
UE::CADKernel::FBezierCurve::FBezierCurve(const TArray<FVector> & InPoles)
```

AST · строки 24–36

```
25 Инициализирует — : Poles{ InPoles }
27 Записывает в Degree значение Poles.Num() - 1
28 Записывает в NumSegments значение 1
29 Вызывает NodalVector.Add(0.)
30 Вызывает NodalVector.Add(1.)
31 Вызывает Weights.SetNum(Poles.Num())
32 Перебор — for (double& Weight : Weights)
34   Записывает в Weight значение 1.
```

<a id="sym-1273607"></a>

## UE::CADKernel::FBezierCurve::FBezierCurve

Source/Runtime/Datasmith/CADKernel/Base/Private/Geo/Curves/BezierCurve.h, строка 38 · prototype

```
UE::CADKernel::FBezierCurve::FBezierCurve(const FNurbsCurveData & NurbsCurveData)
```

[Разбор связанной реализации](symbols-1274.md#sym-1273600)

<a id="sym-1273608"></a>

## UE::CADKernel::FBezierCurve::FBezierCurve

Source/Runtime/Datasmith/CADKernel/Base/Private/Geo/Curves/BezierCurve.h, строка 40 · prototype

```
UE::CADKernel::FBezierCurve::FBezierCurve()
```

Явное объявление · строки 40–40

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-1273609"></a>

## UE::CADKernel::FBezierCurve::IsBezier

Source/Runtime/Datasmith/CADKernel/Base/Private/Geo/Curves/BezierCurve.h, строка 44 · prototype

```
bool UE::CADKernel::FBezierCurve::IsBezier(const FNurbsCurveData & NurbsCurveData)
```

[Разбор связанной реализации](symbols-1274.md#sym-1273599)

<a id="sym-1273610"></a>

## UE::CADKernel::FBezierCurve::Serialize

Source/Runtime/Datasmith/CADKernel/Base/Private/Geo/Curves/BezierCurve.h, строка 46 · function

```
void UE::CADKernel::FBezierCurve::Serialize(FCADKernelArchive & Ar)
```

AST · строки 46–56

```
48 Вызывает FCurve::Serialize(Ar)
50 Вызывает Ar.Serialize(bIsRational)
51 Вызывает Ar.Serialize(Degree)
52 Вызывает Ar.Serialize(NumSegments)
53 Вызывает Ar.Serialize(NodalVector)
54 Вызывает Ar.Serialize(Poles)
55 Вызывает Ar.Serialize(Weights)
```

<a id="sym-1273611"></a>

## UE::CADKernel::FBezierCurve::GetInfo

Source/Runtime/Datasmith/CADKernel/Base/Private/Geo/Curves/BezierCurve.h, строка 59 · prototype

```
FInfoEntity & UE::CADKernel::FBezierCurve::GetInfo(FInfoEntity &) const
```

[Разбор связанной реализации](symbols-1274.md#sym-1273604)

<a id="sym-1273612"></a>

## UE::CADKernel::FBezierCurve::GetCurveType

Source/Runtime/Datasmith/CADKernel/Base/Private/Geo/Curves/BezierCurve.h, строка 62 · function

```
ECurve UE::CADKernel::FBezierCurve::GetCurveType() const
```

AST · строки 62–65

```
64 Возвращает ECurve::Bezier
```

<a id="sym-1273613"></a>

## UE::CADKernel::FBezierCurve::GetDegre

Source/Runtime/Datasmith/CADKernel/Base/Private/Geo/Curves/BezierCurve.h, строка 67 · function

```
int32 UE::CADKernel::FBezierCurve::GetDegre() const
```

AST · строки 67–70

```
69 Возвращает Degree
```

<a id="sym-1273614"></a>

## UE::CADKernel::FBezierCurve::GetPoles

Source/Runtime/Datasmith/CADKernel/Base/Private/Geo/Curves/BezierCurve.h, строка 72 · function

```
const TArray<FVector> & UE::CADKernel::FBezierCurve::GetPoles() const
```

Границы Ctags · строки 72–75

```
74 Возвращает Poles
```

<a id="sym-1273615"></a>

## UE::CADKernel::FBezierCurve::ApplyMatrix

Source/Runtime/Datasmith/CADKernel/Base/Private/Geo/Curves/BezierCurve.h, строка 77 · prototype

```
TSharedPtr<FEntityGeom> UE::CADKernel::FBezierCurve::ApplyMatrix(const FMatrixH & InMatrix) const
```

[Разбор связанной реализации](symbols-1274.md#sym-1273602)

<a id="sym-1273616"></a>

## UE::CADKernel::FBezierCurve::Offset

Source/Runtime/Datasmith/CADKernel/Base/Private/Geo/Curves/BezierCurve.h, строка 78 · prototype

```
void UE::CADKernel::FBezierCurve::Offset(const FVector & OffsetDirection)
```

[Разбор связанной реализации](symbols-1274.md#sym-1273603)

<a id="sym-1273617"></a>

## UE::CADKernel::FBezierCurve::EvaluatePoint

Source/Runtime/Datasmith/CADKernel/Base/Private/Geo/Curves/BezierCurve.h, строка 80 · prototype

```
void UE::CADKernel::FBezierCurve::EvaluatePoint(double Coordinate,FCurvePoint & OutPoint,int32 DerivativeOrder=0) const
```

[Разбор связанной реализации](symbols-1274.md#sym-1273601)

<a id="sym-1273618"></a>

## UE::CADKernel::FBezierCurve::Evaluate2DPoint

Source/Runtime/Datasmith/CADKernel/Base/Private/Geo/Curves/BezierCurve.h, строка 81 · function

```
void UE::CADKernel::FBezierCurve::Evaluate2DPoint(double Coordinate,FCurvePoint2D & OutPoint,int32 DerivativeOrder=0) const
```

AST · строки 81–99

```
83 Объявляет — FCurvePoint CurvePoint;
84 Вызывает EvaluatePoint(Coordinate, CurvePoint, DerivativeOrder)
85 Записывает в OutPoint.DerivativeOrder значение DerivativeOrder
86 Записывает в OutPoint.Point[0] значение CurvePoint.Point[0]
87 Записывает в OutPoint.Point[1] значение CurvePoint.Point[1]
88 Если (DerivativeOrder > 0)
90   Записывает в OutPoint.Gradient[0] значение CurvePoint.Gradient[0]
91   Записывает в OutPoint.Gradient[1] значение CurvePoint.Gradient[1]
93   Если (DerivativeOrder > 1)
95     Записывает в OutPoint.Laplacian[0] значение CurvePoint.Laplacian[0]
96     Записывает в OutPoint.Laplacian[1] значение CurvePoint.Laplacian[1]
```

<a id="sym-1273619"></a>

## UE::CADKernel::FBezierCurve::ExtendTo

Source/Runtime/Datasmith/CADKernel/Base/Private/Geo/Curves/BezierCurve.h, строка 101 · prototype

```
void UE::CADKernel::FBezierCurve::ExtendTo(const FVector & Point)
```

[Разбор связанной реализации](symbols-1274.md#sym-1273605)

<a id="sym-1273620"></a>

## UE::CADKernel::FBoundedCurve::EvaluatePoint

Source/Runtime/Datasmith/CADKernel/Base/Private/Geo/Curves/BoundedCurve.cpp, строка 7 · function

```
void UE::CADKernel::FBoundedCurve::EvaluatePoint(double Coordinate,FCurvePoint & OutPoint,int32 DerivativeOrder) const
```

AST · строки 7–11

```
9 Вызывает ensureCADKernel(Boundary.Contains(Coordinate))
10 Возвращает Curve->EvaluatePoint(Coordinate, OutPoint, DerivativeOrder)
```

<a id="sym-1273621"></a>

## UE::CADKernel::FBoundedCurve::Evaluate2DPoint

Source/Runtime/Datasmith/CADKernel/Base/Private/Geo/Curves/BoundedCurve.cpp, строка 13 · function

```
void UE::CADKernel::FBoundedCurve::Evaluate2DPoint(double Coordinate,FCurvePoint2D & OutPoint,int32 DerivativeOrder) const
```

AST · строки 13–17

```
15 Вызывает ensureCADKernel(Boundary.Contains(Coordinate))
16 Возвращает Curve->Evaluate2DPoint(Coordinate, OutPoint, DerivativeOrder)
```

<a id="sym-1273622"></a>

## UE::CADKernel::FBoundedCurve::FindNotDerivableCoordinates

Source/Runtime/Datasmith/CADKernel/Base/Private/Geo/Curves/BoundedCurve.cpp, строка 19 · function

```
void UE::CADKernel::FBoundedCurve::FindNotDerivableCoordinates(const FLinearBoundary & InBoundary,int32 DerivativeOrder,TArray<double> & OutNotDerivableCoordinates) const
```

Передаёт управление Curve->FindNotDerivableCoordinates с аргументами InBoundary, DerivativeOrder, OutNotDerivableCoordinates. Сам вызов записан как отдельная инструкция.

AST · строки 19–22

```
21 Вызывает Curve->FindNotDerivableCoordinates(InBoundary, DerivativeOrder, OutNotDerivableCoordinates)
```

<a id="sym-1273623"></a>

## UE::CADKernel::FBoundedCurve::MakeBoundedCurve

Source/Runtime/Datasmith/CADKernel/Base/Private/Geo/Curves/BoundedCurve.cpp, строка 24 · function

```
TSharedPtr<FCurve> UE::CADKernel::FBoundedCurve::MakeBoundedCurve(const FLinearBoundary & InBoundary)
```

AST · строки 24–49

```
26 Вызывает ensureCADKernel(Curve.IsValid())
28 Объявляет — FLinearBoundary NewBoundary = InBoundary;
30 Объявляет — double UMin = Curve->GetUMin();
31 Объявляет — double UMax = Curve->GetUMax();
33 Если (NewBoundary.Min <UMin)
35   Записывает в NewBoundary.Min значение UMin
38 Если (NewBoundary.Max >UMax)
40   Записывает в NewBoundary.Max значение UMax
43 Если ((NewBoundary.Min -DOUBLE_SMALL_NUMBER)<UMin && (NewBoundary.Max +DOUBLE_SMALL_NUMBER)>UMax)
45   Возвращает FEntity::MakeShared<FBoundedCurve>(*this)
48 Возвращает FEntity::MakeShared<FBoundedCurve>(Curve.ToSharedRef(), NewBoundary, Dimension)
```

<a id="sym-1273624"></a>

## UE::CADKernel::FBoundedCurve::ApplyMatrix

Source/Runtime/Datasmith/CADKernel/Base/Private/Geo/Curves/BoundedCurve.cpp, строка 51 · function

```
TSharedPtr<FEntityGeom> UE::CADKernel::FBoundedCurve::ApplyMatrix(const FMatrixH & InMatrix) const
```

AST · строки 51–60

```
53 Объявляет — TSharedPtr<FCurve> TransformedCurve = StaticCastSharedPtr<FCurve>(Curve->ApplyMatrix(InMatrix));
54 Если (!TransformedCurve.IsValid())
56   Возвращает TSharedPtr<FEntityGeom>()
59 Возвращает FEntity::MakeShared<FBoundedCurve>(TransformedCurve.ToSharedRef(), Boundary, Dimension)
```

<a id="sym-1273625"></a>

## UE::CADKernel::FBoundedCurve::Offset

Source/Runtime/Datasmith/CADKernel/Base/Private/Geo/Curves/BoundedCurve.cpp, строка 62 · function

```
void UE::CADKernel::FBoundedCurve::Offset(const FVector & OffsetDirection)
```

Передаёт управление Curve->Offset с аргументами OffsetDirection. Сам вызов записан как отдельная инструкция.

AST · строки 62–65

```
64 Вызывает Curve->Offset(OffsetDirection)
```

<a id="sym-1273626"></a>

## UE::CADKernel::FBoundedCurve::GetInfo

Source/Runtime/Datasmith/CADKernel/Base/Private/Geo/Curves/BoundedCurve.cpp, строка 68 · function

```
FInfoEntity & UE::CADKernel::FBoundedCurve::GetInfo(FInfoEntity & Info) const
```

Границы Ctags · строки 68–71

```
70 Возвращает FCurve::GetInfo(Info).Add(TEXT("base curve"), Curve)
```

<a id="sym-1273627"></a>

## UE::CADKernel::FBoundedCurve::FBoundedCurve

Source/Runtime/Datasmith/CADKernel/Base/Private/Geo/Curves/BoundedCurve.h, строка 17 · function

```
UE::CADKernel::FBoundedCurve::FBoundedCurve(TSharedRef<FCurve> InCurve,const FLinearBoundary & InBoundary,int8 InDimension)
```

AST · строки 17–21

```
18 Инициализирует — : FCurve(InBoundary, InDimension) , Curve(InCurve)
20 Пустое тело функции.
```

<a id="sym-1273628"></a>

## UE::CADKernel::FBoundedCurve::FBoundedCurve

Source/Runtime/Datasmith/CADKernel/Base/Private/Geo/Curves/BoundedCurve.h, строка 23 · prototype

```
UE::CADKernel::FBoundedCurve::FBoundedCurve()
```

Явное объявление · строки 23–23

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-1273629"></a>

## UE::CADKernel::FBoundedCurve::Serialize

Source/Runtime/Datasmith/CADKernel/Base/Private/Geo/Curves/BoundedCurve.h, строка 27 · function

```
void UE::CADKernel::FBoundedCurve::Serialize(FCADKernelArchive & Ar)
```

AST · строки 27–31

```
29 Вызывает FCurve::Serialize(Ar)
30 Вызывает SerializeIdent(Ar, Curve)
```

<a id="sym-1273630"></a>

## UE::CADKernel::FBoundedCurve::SpawnIdent

Source/Runtime/Datasmith/CADKernel/Base/Private/Geo/Curves/BoundedCurve.h, строка 33 · function

```
void UE::CADKernel::FBoundedCurve::SpawnIdent(FDatabase & Database)
```

AST · строки 33–41

```
35 Если (!FEntity::SetId(Database))
37   Завершает вызов без значения
40 Вызывает Curve->SpawnIdent(Database)
```

<a id="sym-1273631"></a>

## UE::CADKernel::FBoundedCurve::ResetMarkersRecursively

Source/Runtime/Datasmith/CADKernel/Base/Private/Geo/Curves/BoundedCurve.h, строка 43 · function

```
void UE::CADKernel::FBoundedCurve::ResetMarkersRecursively() const
```

AST · строки 43–47

```
45 Вызывает ResetMarkers()
46 Вызывает Curve->ResetMarkersRecursively()
```

<a id="sym-1273632"></a>

## UE::CADKernel::FBoundedCurve::GetInfo

Source/Runtime/Datasmith/CADKernel/Base/Private/Geo/Curves/BoundedCurve.h, строка 50 · prototype

```
FInfoEntity & UE::CADKernel::FBoundedCurve::GetInfo(FInfoEntity &) const
```

[Разбор связанной реализации](symbols-1274.md#sym-1273626)

<a id="sym-1273633"></a>

## UE::CADKernel::FBoundedCurve::GetCurveType

Source/Runtime/Datasmith/CADKernel/Base/Private/Geo/Curves/BoundedCurve.h, строка 53 · function

```
ECurve UE::CADKernel::FBoundedCurve::GetCurveType() const
```

AST · строки 53–56

```
55 Возвращает ECurve::BoundedCurve
```

<a id="sym-1273634"></a>

## UE::CADKernel::FBoundedCurve::GetBaseCurve

Source/Runtime/Datasmith/CADKernel/Base/Private/Geo/Curves/BoundedCurve.h, строка 58 · function

```
TSharedRef<const FCurve> UE::CADKernel::FBoundedCurve::GetBaseCurve()
```

Возвращает результат Curve.ToSharedRef без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 58–61

```
60 Возвращает Curve.ToSharedRef()
```

<a id="sym-1273635"></a>

## UE::CADKernel::FBoundedCurve::ApplyMatrix

Source/Runtime/Datasmith/CADKernel/Base/Private/Geo/Curves/BoundedCurve.h, строка 63 · prototype

```
TSharedPtr<FEntityGeom> UE::CADKernel::FBoundedCurve::ApplyMatrix(const FMatrixH & InMatrix) const
```

[Разбор связанной реализации](symbols-1274.md#sym-1273624)

<a id="sym-1273636"></a>

## UE::CADKernel::FBoundedCurve::Offset

Source/Runtime/Datasmith/CADKernel/Base/Private/Geo/Curves/BoundedCurve.h, строка 64 · prototype

```
void UE::CADKernel::FBoundedCurve::Offset(const FVector & OffsetDirection)
```

[Разбор связанной реализации](symbols-1274.md#sym-1273625)

<a id="sym-1273637"></a>

## UE::CADKernel::FBoundedCurve::EvaluatePoint

Source/Runtime/Datasmith/CADKernel/Base/Private/Geo/Curves/BoundedCurve.h, строка 66 · prototype

```
void UE::CADKernel::FBoundedCurve::EvaluatePoint(double Coordinate,FCurvePoint & OutPoint,int32 DerivativeOrder=0) const
```

[Разбор связанной реализации](symbols-1274.md#sym-1273620)

<a id="sym-1273638"></a>

## UE::CADKernel::FBoundedCurve::Evaluate2DPoint

Source/Runtime/Datasmith/CADKernel/Base/Private/Geo/Curves/BoundedCurve.h, строка 67 · prototype

```
void UE::CADKernel::FBoundedCurve::Evaluate2DPoint(double Coordinate,FCurvePoint2D & OutPoint,int32 DerivativeOrder=0) const
```

[Разбор связанной реализации](symbols-1274.md#sym-1273621)

<a id="sym-1273639"></a>

## UE::CADKernel::FBoundedCurve::FindNotDerivableCoordinates

Source/Runtime/Datasmith/CADKernel/Base/Private/Geo/Curves/BoundedCurve.h, строка 69 · prototype

```
void UE::CADKernel::FBoundedCurve::FindNotDerivableCoordinates(const FLinearBoundary & InBoundary,int32 DerivativeOrder,TArray<double> & OutNotDerivableCoordinates) const
```

[Разбор связанной реализации](symbols-1274.md#sym-1273622)

<a id="sym-1273640"></a>

## UE::CADKernel::FBoundedCurve::MakeBoundedCurve

Source/Runtime/Datasmith/CADKernel/Base/Private/Geo/Curves/BoundedCurve.h, строка 71 · prototype

```
TSharedPtr<FCurve> UE::CADKernel::FBoundedCurve::MakeBoundedCurve(const FLinearBoundary & InBoundary)
```

[Разбор связанной реализации](symbols-1274.md#sym-1273623)

<a id="sym-1273641"></a>

## UE::CADKernel::FCompositeCurve::LocalToGlobalCoordinate

Source/Runtime/Datasmith/CADKernel/Base/Private/Geo/Curves/CompositeCurve.cpp, строка 12 · function

```
double UE::CADKernel::FCompositeCurve::LocalToGlobalCoordinate(int32 CurveIndex,double Coordinate) const
```

AST · строки 12–33

```
14 Вызывает ensureCADKernel(Curves.IsValidIndex(CurveIndex))
16 Объявляет — double GlobalCoord = Coordinate;
17 Объявляет — const FLinearBoundary& CurveBoundary = Curves[CurveIndex].Entity->GetBoundary();
19 Если (Curves[CurveIndex].Direction)
21   Обновляет GlobalCoord операцией -= с CurveBoundary.Min
23 Иначе
25   Обновляет GlobalCoord операцией -= с CurveBoundary.Max
27 Записывает в GlobalCoord значение FMath::Abs(GlobalCoord)
28 Обновляет GlobalCoord операцией /= с CurveBoundary.Length()
30 Записывает в GlobalCoord значение Coordinates[CurveIndex] + GlobalCoord * (Coordinates[CurveIndex + 1] - Coordinates[CurveIndex])
32 Возвращает GlobalCoord
```

<a id="sym-1273642"></a>

## UE::CADKernel::FCompositeCurve::GlobalToLocalCoordinate

Source/Runtime/Datasmith/CADKernel/Base/Private/Geo/Curves/CompositeCurve.cpp, строка 35 · function

```
double UE::CADKernel::FCompositeCurve::GlobalToLocalCoordinate(int32 CurveIndex,double Coordinate) const
```

AST · строки 35–53

```
37 Вызывает ensureCADKernel(Curves.IsValidIndex(CurveIndex))
39 Объявляет — double LocalCoord = Coordinate - Coordinates[CurveIndex];
40 Обновляет LocalCoord операцией /= с (Coordinates[CurveIndex + 1] - Coordinates[CurveIndex])
42 Объявляет — const FLinearBoundary& CurveBoundary = Curves[CurveIndex].Entity->GetBoundary();
44 Если (Curves[CurveIndex].Direction == EOrientation::Front)
46   Записывает в LocalCoord значение CurveBoundary.Min + LocalCoord * CurveBoundary.Length()
48 Иначе
50   Записывает в LocalCoord значение CurveBoundary.Max - LocalCoord * CurveBoundary.Length()
52 Возвращает LocalCoord
```

<a id="sym-1273643"></a>

## UE::CADKernel::FCompositeCurve::EvaluatePoint

Source/Runtime/Datasmith/CADKernel/Base/Private/Geo/Curves/CompositeCurve.cpp, строка 55 · function

```
void UE::CADKernel::FCompositeCurve::EvaluatePoint(double Coordinate,FCurvePoint & OutPoint,int32 DerivativeOrder) const
```

AST · строки 55–86

```
57 Вызывает ensureCADKernel(Dimension == 3)
59 Записывает в OutPoint.DerivativeOrder значение DerivativeOrder
61 Вызывает Boundary.MoveInsideIfNot(Coordinate, 0.)
63 Объявляет — int32 CurveIndex = 0;
64 Цикл с условием — while (CurveIndex < Curves.Num() && Coordinate > Coordinates[CurveIndex + 1])
66   Операция — CurveIndex++
69 Объявляет — double LocalCoord = GlobalToLocalCoordinate(CurveIndex, Coordinate);
71 Вызывает Curves[CurveIndex].Entity->EvaluatePoint(LocalCoord, OutPoint, DerivativeOrder)
74 Если (DerivativeOrder > 0)
76   Объявляет — const FLinearBoundary& CurveBoundary = Curves[CurveIndex].Entity->GetBoundary();
77   Объявляет — double Coefficient = CurveBoundary.Length() / (Coordinates[CurveIndex + 1] - Coordinates[CurveIndex]);
79   Записывает в OutPoint.Gradient значение OutPoint.Gradient * Coefficient
81   Если (DerivativeOrder > 1)
83     Записывает в OutPoint.Laplacian значение OutPoint.Laplacian * Coefficient * Coefficient
```

<a id="sym-1273644"></a>

## UE::CADKernel::FCompositeCurve::Evaluate2DPoint

Source/Runtime/Datasmith/CADKernel/Base/Private/Geo/Curves/CompositeCurve.cpp, строка 88 · function

```
void UE::CADKernel::FCompositeCurve::Evaluate2DPoint(double Coordinate,FCurvePoint2D & OutPoint,int32 DerivativeOrder) const
```

AST · строки 88–119

```
90 Вызывает ensureCADKernel(Dimension == 2)
92 Записывает в OutPoint.DerivativeOrder значение DerivativeOrder
94 Вызывает Boundary.MoveInsideIfNot(Coordinate, 0.)
96 Объявляет — int32 CurveIndex = 0;
97 Цикл с условием — while (CurveIndex < Curves.Num() && Coordinate > Coordinates[CurveIndex + 1])
99   Операция — CurveIndex++
102 Объявляет — double LocalCoord = GlobalToLocalCoordinate(CurveIndex, Coordinate);
104 Вызывает Curves[CurveIndex].Entity->Evaluate2DPoint(LocalCoord, OutPoint, DerivativeOrder)
107 Если (DerivativeOrder > 0)
109   Объявляет — const FLinearBoundary& CurveBoundary = Curves[CurveIndex].Entity->GetBoundary();
110   Объявляет — double Coefficient = CurveBoundary.Length() / (Coordinates[CurveIndex + 1] - Coordinates[CurveIndex]);
112   Записывает в OutPoint.Gradient значение OutPoint.Gradient * Coefficient
114   Если (DerivativeOrder > 1)
116     Записывает в OutPoint.Laplacian значение OutPoint.Laplacian * Coefficient * Coefficient
```

<a id="sym-1273645"></a>

## UE::CADKernel::FCompositeCurve::FindNotDerivableCoordinates

Source/Runtime/Datasmith/CADKernel/Base/Private/Geo/Curves/CompositeCurve.cpp, строка 121 · function

```
void UE::CADKernel::FCompositeCurve::FindNotDerivableCoordinates(const FLinearBoundary & InBoundary,int32 DerivativeOrder,TArray<double> & OutNotDerivableCoordinates) const
```

AST · строки 121–161

```
123 Объявляет — TArray<double> NotDerivableCoordinates;
124 Вызывает OutNotDerivableCoordinates.Empty()
126 Цикл — for (int32 CurveIndex = 0; CurveIndex < Curves.Num(); CurveIndex++)
128   Если (Coordinates[CurveIndex + 1] <= InBoundary.Min)
130     Переходит к следующей итерации — continue;
132   Если (Coordinates[CurveIndex] >= InBoundary.Max)
134     Выходит из ближайшего цикла или switch — break;
137   Объявляет — const FLinearBoundary& CurveBoundary = Curves[CurveIndex].Entity->GetBoundary();
139   Вызывает NotDerivableCoordinates.Empty()
140   Вызывает Curves[CurveIndex].Entity->FindNotDerivableCoordinates(CurveBoundary, DerivativeOrder, NotDerivableCoordinates)
142   Цикл — for (int32 BreakIndex = 0; BreakIndex < NotDerivableCoordinates.Num(); BreakIndex++)
144     Объявляет — double GlobalCoord = LocalToGlobalCoordinate(CurveIndex, NotDerivableCoordinates[BreakIndex]);
145     Если (GlobalCoord < InBoundary.Min)
147       Переходит к следующей итерации — continue;
149     Если (GlobalCoord > InBoundary.Max)
151       Выходит из ближайшего цикла или switch — break;
153     Вызывает OutNotDerivableCoordinates.Add(GlobalCoord)
156   Если ((CurveIndex < Curves.Num() - 1) && (Coordinates[CurveIndex + 1] < InBoundary.Max))
158     Вызывает OutNotDerivableCoordinates.Add(Coordinates[CurveIndex + 1])
```

<a id="sym-1273646"></a>

## UE::CADKernel::FCompositeCurve::ApplyMatrix

Source/Runtime/Datasmith/CADKernel/Base/Private/Geo/Curves/CompositeCurve.cpp, строка 163 · function

```
TSharedPtr<FEntityGeom> UE::CADKernel::FCompositeCurve::ApplyMatrix(const FMatrixH & InMatrix) const
```

AST · строки 163–183

```
165 Объявляет — TArray<TSharedPtr<FCurve>> TransformedCurves;
167 Перебор — for (const FOrientedCurve& Curve : Curves)
169   Объявляет — TSharedPtr<FCurve> TransformedCurve = StaticCastSharedPtr<FCurve>(Curve.Entity->ApplyMatrix(InMatrix));
170   Если (!TransformedCurve.IsValid())
172     Возвращает TSharedPtr<FEntityGeom>()
174   Вызывает TransformedCurves.Add(TransformedCurve)
177 Если (TransformedCurves.Num() == 0)
179   Возвращает TSharedPtr<FEntityGeom>()
182 Возвращает FEntity::MakeShared<FCompositeCurve>(TransformedCurves)
```

<a id="sym-1273647"></a>

## UE::CADKernel::FCompositeCurve::Offset

Source/Runtime/Datasmith/CADKernel/Base/Private/Geo/Curves/CompositeCurve.cpp, строка 185 · function

```
void UE::CADKernel::FCompositeCurve::Offset(const FVector & OffsetDirection)
```

AST · строки 185–191

```
187 Перебор — for (FOrientedCurve& Curve : Curves)
189   Вызывает Curve.Entity->Offset(OffsetDirection)
```

<a id="sym-1273648"></a>

## UE::CADKernel::FCompositeCurve::GetInfo

Source/Runtime/Datasmith/CADKernel/Base/Private/Geo/Curves/CompositeCurve.cpp, строка 194 · function

```
FInfoEntity & UE::CADKernel::FCompositeCurve::GetInfo(FInfoEntity & Info) const
```

Границы Ctags · строки 194–199

```
196 Возвращает FCurve::GetInfo(Info).Add(TEXT("Nb curves"), (int32)Curves.Num()) .Add(TEXT("curves"), (TArray<TOrientedEntity<FEntity>>&) Curves) .Add(TEXT("parameters"), Coordinates)
```

<a id="sym-1273649"></a>

## UE::CADKernel::FCompositeCurve::FCompositeCurve

Source/Runtime/Datasmith/CADKernel/Base/Private/Geo/Curves/CompositeCurve.cpp, строка 215 · function

```
UE::CADKernel::FCompositeCurve::FCompositeCurve(const TArray<TSharedPtr<FCurve>> & CurveList,bool bDoInversions)
```

AST · строки 215–269

```
217 Вызывает ensureCADKernel(false)
219 Ветка препроцессора — #ifdef TODOOOOO
220   Объявляет — double GeometricalTolerance = FSystem::Get().GetParameters()->GeometricalTolerance;
222   Объявляет — double Perimeter = 0.0;
223   Вызывает Coordinates.Add(Perimeter)
225   Объявляет — FVector PreviousPoint1;
226   Объявляет — FVector PreviousPoint2;
228   Цикл — for (int32 ICurve = 0; ICurve < CurveList.Num(); ICurve++)
230     Объявляет — TSharedPtr<FCurve> Curve = CurveList[ICurve];
232     Объявляет — double UMin = Curve->GetUMin();
233     Объявляет — double UMax = Curve->GetUMax();
235     Обновляет Perimeter операцией += с FMath::Abs(UMax - UMin)
236     Вызывает Coordinates.Add(Perimeter)
238     Вызывает UMins.Add(UMin)
239     Вызывает UMaxs.Add(UMax)
241     Если (bDoInversions)
243       Если (ICurve > 0)
245         Объявляет — FVector Point1;
246         Объявляет — FVector Point2;
248         Вызывает Curve->GetExtremities(&Point1, &Point2)
249         Если (Point1.Distance(PreviousPoint2) > Point2.Distance(PreviousPoint2))
251           Записывает в Curve значение Curve->InvertCurve(GeometricalTolerance)
252           Записывает в PreviousPoint2 значение Point1
254         Иначе
256           Записывает в PreviousPoint2 значение Point2
259       Иначе
261         Вызывает Curve->GetExtremities(&PreviousPoint1, &PreviousPoint2)
264     Вызывает Curves.Add(Curve)
267   Вызывает Boundary.Set(Coordinates[0], Coordinates[Coordinates.Num() - 1])
```

<a id="sym-1273650"></a>

## UE::CADKernel::FOrientedCurve::FOrientedCurve

Source/Runtime/Datasmith/CADKernel/Base/Private/Geo/Curves/CompositeCurve.h, строка 14 · function

```
UE::CADKernel::FOrientedCurve::FOrientedCurve(TSharedPtr<FCurve> & InEntity,EOrientation InDirection)
```

AST · строки 14–17

```
15 Инициализирует — : TOrientedEntity(InEntity, InDirection)
16 Пустое тело функции.
```

<a id="sym-1273651"></a>

## UE::CADKernel::FOrientedCurve::FOrientedCurve

Source/Runtime/Datasmith/CADKernel/Base/Private/Geo/Curves/CompositeCurve.h, строка 19 · function

```
UE::CADKernel::FOrientedCurve::FOrientedCurve()
```

AST · строки 19–22

```
20 Инициализирует — : TOrientedEntity()
21 Пустое тело функции.
```

<a id="sym-1273652"></a>

## UE::CADKernel::FCompositeCurve::FCompositeCurve

Source/Runtime/Datasmith/CADKernel/Base/Private/Geo/Curves/CompositeCurve.h, строка 33 · prototype

```
UE::CADKernel::FCompositeCurve::FCompositeCurve(const TArray<TSharedPtr<FCurve>> & Curves,bool bDoInversions=false)
```

[Разбор связанной реализации](symbols-1274.md#sym-1273649)

<a id="sym-1273653"></a>

## UE::CADKernel::FCompositeCurve::FCompositeCurve

Source/Runtime/Datasmith/CADKernel/Base/Private/Geo/Curves/CompositeCurve.h, строка 35 · prototype

```
UE::CADKernel::FCompositeCurve::FCompositeCurve()
```

Явное объявление · строки 35–35

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-1273654"></a>

## UE::CADKernel::FCompositeCurve::Serialize

Source/Runtime/Datasmith/CADKernel/Base/Private/Geo/Curves/CompositeCurve.h, строка 39 · function

```
void UE::CADKernel::FCompositeCurve::Serialize(FCADKernelArchive & Ar)
```

AST · строки 39–44

```
41 Вызывает FCurve::Serialize(Ar)
42 Вызывает SerializeIdents(Ar, (TArray<TOrientedEntity<FEntity>>&) Curves)
43 Вызывает Ar.Serialize(Coordinates)
```

<a id="sym-1273655"></a>

## UE::CADKernel::FCompositeCurve::SpawnIdent

Source/Runtime/Datasmith/CADKernel/Base/Private/Geo/Curves/CompositeCurve.h, строка 46 · function

```
void UE::CADKernel::FCompositeCurve::SpawnIdent(FDatabase & Database)
```

AST · строки 46–54

```
48 Если (!FEntity::SetId(Database))
50   Завершает вызов без значения
53 Вызывает SpawnIdentOnEntities((TArray<TOrientedEntity<FEntity>>&) Curves, Database)
```

<a id="sym-1273656"></a>

## UE::CADKernel::FCompositeCurve::ResetMarkersRecursively

Source/Runtime/Datasmith/CADKernel/Base/Private/Geo/Curves/CompositeCurve.h, строка 56 · function

```
void UE::CADKernel::FCompositeCurve::ResetMarkersRecursively() const
```

AST · строки 56–60

```
58 Вызывает ResetMarkers()
59 Вызывает ResetMarkersRecursivelyOnEntities((TArray<TOrientedEntity<FEntity>>&) Curves)
```

<a id="sym-1273657"></a>

## UE::CADKernel::FCompositeCurve::GetInfo

Source/Runtime/Datasmith/CADKernel/Base/Private/Geo/Curves/CompositeCurve.h, строка 63 · prototype

```
FInfoEntity & UE::CADKernel::FCompositeCurve::GetInfo(FInfoEntity &) const
```

[Разбор связанной реализации](symbols-1274.md#sym-1273648)

<a id="sym-1273658"></a>

## UE::CADKernel::FCompositeCurve::GetCurveType

Source/Runtime/Datasmith/CADKernel/Base/Private/Geo/Curves/CompositeCurve.h, строка 66 · function

```
ECurve UE::CADKernel::FCompositeCurve::GetCurveType() const
```

AST · строки 66–69

```
68 Возвращает ECurve::Composite
```

<a id="sym-1273659"></a>

## UE::CADKernel::FCompositeCurve::ApplyMatrix

Source/Runtime/Datasmith/CADKernel/Base/Private/Geo/Curves/CompositeCurve.h, строка 71 · prototype

```
TSharedPtr<FEntityGeom> UE::CADKernel::FCompositeCurve::ApplyMatrix(const FMatrixH & InMatrix) const
```

[Разбор связанной реализации](symbols-1274.md#sym-1273646)

<a id="sym-1273660"></a>

## UE::CADKernel::FCompositeCurve::Offset

Source/Runtime/Datasmith/CADKernel/Base/Private/Geo/Curves/CompositeCurve.h, строка 72 · prototype

```
void UE::CADKernel::FCompositeCurve::Offset(const FVector & OffsetDirection)
```

[Разбор связанной реализации](symbols-1274.md#sym-1273647)

<a id="sym-1273661"></a>

## UE::CADKernel::FCompositeCurve::GetCurve

Source/Runtime/Datasmith/CADKernel/Base/Private/Geo/Curves/CompositeCurve.h, строка 74 · function

```
TSharedPtr<FCurve> UE::CADKernel::FCompositeCurve::GetCurve(int32 Index) const
```

AST · строки 74–77

```
76 Возвращает Curves[Index].Entity
```

<a id="sym-1273662"></a>

## UE::CADKernel::FCompositeCurve::EvaluatePoint

Source/Runtime/Datasmith/CADKernel/Base/Private/Geo/Curves/CompositeCurve.h, строка 79 · prototype

```
void UE::CADKernel::FCompositeCurve::EvaluatePoint(double Coordinate,FCurvePoint & OutPoint,int32 DerivativeOrder=0) const
```

[Разбор связанной реализации](symbols-1274.md#sym-1273643)

<a id="sym-1273663"></a>

## UE::CADKernel::FCompositeCurve::Evaluate2DPoint

Source/Runtime/Datasmith/CADKernel/Base/Private/Geo/Curves/CompositeCurve.h, строка 80 · prototype

```
void UE::CADKernel::FCompositeCurve::Evaluate2DPoint(double Coordinate,FCurvePoint2D & OutPoint,int32 DerivativeOrder=0) const
```

[Разбор связанной реализации](symbols-1274.md#sym-1273644)

<a id="sym-1273664"></a>

## UE::CADKernel::FCompositeCurve::FindNotDerivableCoordinates

Source/Runtime/Datasmith/CADKernel/Base/Private/Geo/Curves/CompositeCurve.h, строка 82 · prototype

```
void UE::CADKernel::FCompositeCurve::FindNotDerivableCoordinates(const FLinearBoundary & InBoundary,int32 DerivativeOrder,TArray<double> & OutNotDerivableCoordinates) const
```

[Разбор связанной реализации](symbols-1274.md#sym-1273645)

<a id="sym-1273665"></a>

## UE::CADKernel::FCompositeCurve::LocalToGlobalCoordinate

Source/Runtime/Datasmith/CADKernel/Base/Private/Geo/Curves/CompositeCurve.h, строка 84 · prototype

```
double UE::CADKernel::FCompositeCurve::LocalToGlobalCoordinate(int32 CurveIndex,double LocalCoordinate) const
```

[Разбор связанной реализации](symbols-1274.md#sym-1273641)

<a id="sym-1273666"></a>

## UE::CADKernel::FCompositeCurve::GlobalToLocalCoordinate

Source/Runtime/Datasmith/CADKernel/Base/Private/Geo/Curves/CompositeCurve.h, строка 85 · prototype

```
double UE::CADKernel::FCompositeCurve::GlobalToLocalCoordinate(int32 CurveIndex,double GlobalCoordinate) const
```

[Разбор связанной реализации](symbols-1274.md#sym-1273642)

<a id="sym-1273667"></a>

## UE::CADKernel::FCurve::GetLength

Source/Runtime/Datasmith/CADKernel/Base/Private/Geo/Curves/Curve.cpp, строка 13 · function

```
double UE::CADKernel::FCurve::GetLength(double Tolerance) const
```

AST · строки 13–31

```
15 Если (!GlobalLength.IsValid())
17   Выбор ветви — switch (Dimension)
19     Ветка 3
20       Записывает в GlobalLength значение ComputeLength(Boundary, Tolerance)
21       Выходит из ближайшего цикла или switch — break;
22     Ветка 2
23       Записывает в GlobalLength значение ComputeLength2D(Boundary, Tolerance)
24       Выходит из ближайшего цикла или switch — break;
25     Ветка default
26       Записывает в GlobalLength значение 0
27       Выходит из ближайшего цикла или switch — break;
30 Возвращает GlobalLength
```

<a id="sym-1273668"></a>

## UE::CADKernel::FCurve::EvaluatePoints

Source/Runtime/Datasmith/CADKernel/Base/Private/Geo/Curves/Curve.cpp, строка 33 · function

```
void UE::CADKernel::FCurve::EvaluatePoints(const TArray<double> & Coordinates,TArray<FCurvePoint> & OutPoints,int32 DerivativeOrder) const
```

AST · строки 33–40

```
35 Вызывает OutPoints.SetNum(Coordinates.Num())
36 Цикл — for (int32 iPoint = 0; iPoint < Coordinates.Num(); iPoint++)
38   Вызывает EvaluatePoint(Coordinates[iPoint], OutPoints[iPoint], DerivativeOrder)
```

<a id="sym-1273669"></a>

## UE::CADKernel::FCurve::EvaluatePoints

Source/Runtime/Datasmith/CADKernel/Base/Private/Geo/Curves/Curve.cpp, строка 42 · function

```
void UE::CADKernel::FCurve::EvaluatePoints(const TArray<double> & Coordinates,TArray<FVector> & OutPoints) const
```

AST · строки 42–51

```
44 Вызывает OutPoints.Empty(Coordinates.Num())
45 Перебор — for (double Coordinate : Coordinates)
47   Объявляет — FCurvePoint Point;
48   Вызывает EvaluatePoint(Coordinate, Point, 0)
49   Вызывает OutPoints.Emplace(Point.Point)
```

<a id="sym-1273670"></a>

## UE::CADKernel::FCurve::Evaluate2DPoints

Source/Runtime/Datasmith/CADKernel/Base/Private/Geo/Curves/Curve.cpp, строка 53 · function

```
void UE::CADKernel::FCurve::Evaluate2DPoints(const TArray<double> & Coordinates,TArray<FCurvePoint2D> & OutPoints,int32 DerivativeOrder) const
```

AST · строки 53–60

```
55 Вызывает OutPoints.SetNum(Coordinates.Num())
56 Цикл — for (int32 iPoint = 0; iPoint < Coordinates.Num(); iPoint++)
58   Вызывает Evaluate2DPoint(Coordinates[iPoint], OutPoints[iPoint], DerivativeOrder)
```

<a id="sym-1273671"></a>

## UE::CADKernel::FCurve::Evaluate2DPoints

Source/Runtime/Datasmith/CADKernel/Base/Private/Geo/Curves/Curve.cpp, строка 66 · function

```
void UE::CADKernel::FCurve::Evaluate2DPoints(const TArray<double> & Coordinates,TArray<FVector2d> & OutPoints) const
```

AST · строки 66–73

```
68 Вызывает OutPoints.SetNum(Coordinates.Num())
69 Цикл — for (int32 iPoint = 0; iPoint < Coordinates.Num(); iPoint++)
71   Вызывает Evaluate2DPoint(Coordinates[iPoint], OutPoints[iPoint])
```

<a id="sym-1273672"></a>

## UE::CADKernel::FCurve::FindNotDerivableCoordinates

Source/Runtime/Datasmith/CADKernel/Base/Private/Geo/Curves/Curve.cpp, строка 75 · function

```
void UE::CADKernel::FCurve::FindNotDerivableCoordinates(const FLinearBoundary & InBoundary,int32 DerivativeOrder,TArray<double> & OutNotDerivableCoordinates) const
```

AST · строки 75–77

```
76 Пустое тело функции.
```

<a id="sym-1273673"></a>

## UE::CADKernel::FCurve::Rebound

Source/Runtime/Datasmith/CADKernel/Base/Private/Geo/Curves/Curve.cpp, строка 79 · function

```
TSharedPtr<FCurve> UE::CADKernel::FCurve::Rebound(const FLinearBoundary & InBoundary)
```

AST · строки 79–90

```
81 Если (FMath::IsNearlyEqual(InBoundary.Min, GetUMin()) && FMath::IsNearlyEqual(InBoundary.Max, GetUMax()))
83   Вызывает UE_LOGF(LogCADKernelBase, Verbose, "Invalid rebound (UMin and UMax are nearly equal) on curve %d\n", GetId())
84   Объявляет — TSharedPtr<FEntity> Entity = AsShared();
85   Возвращает StaticCastSharedPtr<FCurve>(Entity)
88 Вызывает ensureCADKernel(false)
89 Возвращает TSharedPtr<FCurve>()
```

<a id="sym-1273674"></a>

## UE::CADKernel::FCurve::MakeBoundedCurve

Source/Runtime/Datasmith/CADKernel/Base/Private/Geo/Curves/Curve.cpp, строка 92 · function

```
TSharedPtr<FCurve> UE::CADKernel::FCurve::MakeBoundedCurve(const FLinearBoundary & InBoundary)
```

AST · строки 92–118

```
94 Объявляет — FLinearBoundary NewBoundary = InBoundary;
95 Если (NewBoundary.Min < GetUMin())
97   Записывает в NewBoundary.Min значение GetUMin()
100 Если (NewBoundary.Max > GetUMax())
102   Записывает в NewBoundary.Max значение GetUMax()
105 Если (NewBoundary.IsDegenerated())
107   Вызывает UE_LOGF(LogCADKernelBase, Warning, "Invalid bounds (u1=%f u2=%f) on curve %d\n", NewBoundary.Min, NewBoundary.Max, GetId())
108   Возвращает TSharedPtr<FCurve>()
111 Если (FMath::IsNearlyEqual(NewBoundary.Min, GetUMin()) && FMath::IsNearlyEqual(NewBoundary.Max, GetUMax()))
113   Вызывает UE_LOGF(LogCADKernelBase, Verbose, "Invalid rebound (UMin and UMax are nearly equal) on curve %d\n", GetId())
114   Возвращает TSharedPtr<FCurve>()
117 Возвращает FEntity::MakeShared<FBoundedCurve>(StaticCastSharedRef<FCurve>(AsShared()), NewBoundary, Dimension)
```

<a id="sym-1273675"></a>

## UE::CADKernel::FCurve::ComputeLength

Source/Runtime/Datasmith/CADKernel/Base/Private/Geo/Curves/Curve.cpp, строка 120 · function

```
double UE::CADKernel::FCurve::ComputeLength(const FLinearBoundary & InBoundary,double Tolerance) const
```

AST · строки 120–126

```
122 Объявляет — FPolyline3D Polyline;
123 Объявляет — FCurveSamplerOnChord Sampler(*this, Boundary, Tolerance, Polyline);
124 Вызывает Sampler.Sample()
125 Возвращает Polyline.GetLength(Boundary)
```

<a id="sym-1273676"></a>

## UE::CADKernel::FCurve::ComputeLength2D

Source/Runtime/Datasmith/CADKernel/Base/Private/Geo/Curves/Curve.cpp, строка 128 · function

```
double UE::CADKernel::FCurve::ComputeLength2D(const FLinearBoundary & InBoundary,double Tolerance) const
```

AST · строки 128–134

```
130 Объявляет — FPolyline2D Polyline;
131 Объявляет — FCurve2DSamplerOnChord Sampler(*this, Boundary, Tolerance, Polyline);
132 Вызывает Sampler.Sample()
133 Возвращает Polyline.GetLength(Boundary)
```

<a id="sym-1273677"></a>

## UE::CADKernel::FCurve::Presample

Source/Runtime/Datasmith/CADKernel/Base/Private/Geo/Curves/Curve.cpp, строка 136 · function

```
void UE::CADKernel::FCurve::Presample(const FLinearBoundary & InBoundary,double Tolerance,TArray<double> & OutSampling) const
```

AST · строки 136–143

```
138 Объявляет — FPolyline3D Presampling;
139 Объявляет — FCurveSamplerOnParam Sampler(*this, Boundary, Tolerance * 10., Tolerance, Presampling);
140 Вызывает Sampler.Sample()
142 Вызывает Presampling.SwapCoordinates(OutSampling)
```

<a id="sym-1273678"></a>

## UE::CADKernel::FCurve::MakeNurbsCurve

Source/Runtime/Datasmith/CADKernel/Base/Private/Geo/Curves/CurveMaker.cpp, строка 12 · function

```
TSharedPtr<FCurve> UE::CADKernel::FCurve::MakeNurbsCurve(FNurbsCurveData & InNurbsData)
```

AST · строки 12–83

```
14 Если (InNurbsData.Degree == 1)
16   Вызывает ensureCADKernel(InNurbsData.Dimension > 1)
17   Объявляет — TArray<double> Coordinates(InNurbsData.NodalVector.GetData() + 1, InNurbsData.NodalVector.Num() - 2);
18   Вызывает ensureCADKernel(Coordinates.Num() > 1)
21   Если (Coordinates.Num() == 2)
23     Если (!ensureCADKernel(Coordinates[0] < Coordinates[1]))
25       Записывает в Coordinates[1] значение Coordinates[0]
28   Иначе
30     Объявляет — double LastValue = Coordinates[0];
31     Цикл — for (int32 Index = 1; Index < Coordinates.Num(); ++Index)
33       Если (Coordinates[Index] < LastValue)
35         Записывает в Coordinates[Index] значение LastValue
37       Иначе
39         Записывает в LastValue значение Coordinates[Index]
44   Если (InNurbsData.Dimension == 2)
46     Объявляет — TArray<FVector2d> NewPoles;
47     Вызывает NewPoles.Reserve(InNurbsData.Poles.Num())
49     Если (InNurbsData.bIsRational && InNurbsData.Poles.Num() == InNurbsData.Weights.Num())
51       Цикл — for (int32 Index = 0; Index < InNurbsData.Poles.Num(); ++Index)
53         Вызывает NewPoles.Emplace(InNurbsData.Poles[Index].X, InNurbsData.Poles[Index].Y)
54         Обновляет NewPoles.Last() операцией /= с InNurbsData.Weights[Index]
57     Иначе
59       Перебор — for (const FVector& Pole : InNurbsData.Poles)
61         Вызывает NewPoles.Emplace(Pole.X, Pole.Y)
65     Возвращает FEntity::MakeShared<FPolyline2DCurve>(NewPoles, Coordinates)
68   Если (InNurbsData.bIsRational && InNurbsData.Poles.Num() == InNurbsData.Weights.Num())
70     Объявляет — TArray<FVector> NewPoles(InNurbsData.Poles);
71     Цикл — for (int32 Index = 0; Index < NewPoles.Num(); ++Index)
73       Обновляет NewPoles[Index] операцией /= с InNurbsData.Weights[Index]
76     Возвращает FEntity::MakeShared<FPolylineCurve>(NewPoles, Coordinates)
79   Возвращает FEntity::MakeShared<FPolylineCurve>(InNurbsData.Poles, Coordinates)
82 Возвращает FEntity::MakeShared<FNURBSCurve>(InNurbsData)
```

<a id="sym-1273679"></a>

## UE::CADKernel::FCurve::MakeBezierCurve

Source/Runtime/Datasmith/CADKernel/Base/Private/Geo/Curves/CurveMaker.cpp, строка 85 · function

```
TSharedPtr<FCurve> UE::CADKernel::FCurve::MakeBezierCurve(const TArray<FVector> & InPoles)
```

AST · строки 85–88

```
87 Возвращает FEntity::MakeShared<UE::CADKernel::FBezierCurve>(InPoles)
```

<a id="sym-1273680"></a>

## UE::CADKernel::FCurve::MakeSplineCurve

Source/Runtime/Datasmith/CADKernel/Base/Private/Geo/Curves/CurveMaker.cpp, строка 90 · function

```
TSharedPtr<FCurve> UE::CADKernel::FCurve::MakeSplineCurve(const TArray<FVector> & InPoles)
```

AST · строки 90–93

```
92 Возвращает FEntity::MakeShared<UE::CADKernel::FSplineCurve>(InPoles)
```

<a id="sym-1273681"></a>

## UE::CADKernel::FCurve::MakeSplineCurve

Source/Runtime/Datasmith/CADKernel/Base/Private/Geo/Curves/CurveMaker.cpp, строка 95 · function

```
TSharedPtr<FCurve> UE::CADKernel::FCurve::MakeSplineCurve(const TArray<FVector> & InPoles,const TArray<FVector> & InTangents)
```

AST · строки 95–98

```
97 Возвращает FEntity::MakeShared<UE::CADKernel::FSplineCurve>(InPoles, InTangents)
```

<a id="sym-1273682"></a>

## UE::CADKernel::FCurve::MakeSplineCurve

Source/Runtime/Datasmith/CADKernel/Base/Private/Geo/Curves/CurveMaker.cpp, строка 100 · function

```
TSharedPtr<FCurve> UE::CADKernel::FCurve::MakeSplineCurve(const TArray<FVector> & InPoles,const TArray<FVector> & InArriveTangents,const TArray<FVector> & InLeaveTangents)
```

AST · строки 100–103

```
102 Возвращает FEntity::MakeShared<UE::CADKernel::FSplineCurve>(InPoles, InArriveTangents, InLeaveTangents)
```

<a id="sym-1273683"></a>

## UE::CADKernel::FCurve::Deserialize

Source/Runtime/Datasmith/CADKernel/Base/Private/Geo/Curves/CurveSerialize.cpp, строка 19 · function

```
TSharedPtr<FEntity> UE::CADKernel::FCurve::Deserialize(FCADKernelArchive & Archive)
```

AST · строки 19–53

```
21 Объявляет — ECurve CurveType = ECurve::None;
22 Операция — Archive << CurveType
24 Выбор ветви — switch (CurveType)
26   Ветка ECurve::Bezier
27     Возвращает FEntity::MakeShared<FBezierCurve>(Archive)
28   Ветка ECurve::Segment
29     Возвращает FEntity::MakeShared<FSegmentCurve>(Archive)
30   Ветка ECurve::Nurbs
31     Возвращает FEntity::MakeShared<FNURBSCurve>(Archive)
32   Ветка ECurve::Composite
33     Возвращает FEntity::MakeShared<FCompositeCurve>(Archive)
34   Ветка ECurve::BoundedCurve
35     Возвращает FEntity::MakeShared<FBoundedCurve>(Archive)
36   Ветка ECurve::Ellipse
37     Возвращает FEntity::MakeShared<FEllipseCurve>(Archive)
38   Ветка ECurve::Hyperbola
39     Возвращает FEntity::MakeShared<FHyperbolaCurve>(Archive)
40   Ветка ECurve::Parabola
41     Возвращает FEntity::MakeShared<FParabolaCurve>(Archive)
42   Ветка ECurve::Polyline3D
43     Возвращает FEntity::MakeShared<FPolylineCurve>(Archive)
44   Ветка ECurve::Polyline2D
45     Возвращает FEntity::MakeShared<FPolyline2DCurve>(Archive)
46   Ветка ECurve::Restriction
47     Возвращает FEntity::MakeShared<FRestrictionCurve>(Archive)
48   Ветка ECurve::Surfacic
49     Возвращает FEntity::MakeShared<FSurfacicCurve>(Archive)
50   Ветка default
51     Возвращает TSharedPtr<FEntity>()
```

<a id="sym-1273684"></a>

## UE::CADKernel::FPolyline2DCurve::GetInfo

Source/Runtime/Datasmith/CADKernel/Base/Private/Geo/Curves/CurveSerialize.cpp, строка 56 · function

```
FInfoEntity & UE::CADKernel::FPolyline2DCurve::GetInfo(FInfoEntity & Info) const
```

Границы Ctags · строки 56–62

```
58 Возвращает FCurve::GetInfo(Info) .Add(TEXT("nbPoints"), this->Points.Num()) .Add(TEXT("points"), this->Points) .Add(TEXT("params"), this->Coordinates)
```

<a id="sym-1273685"></a>

## UE::CADKernel::FPolylineCurve::GetInfo

Source/Runtime/Datasmith/CADKernel/Base/Private/Geo/Curves/CurveSerialize.cpp, строка 64 · function

```
FInfoEntity & UE::CADKernel::FPolylineCurve::GetInfo(FInfoEntity & Info) const
```

Границы Ctags · строки 64–70

```
66 Возвращает FCurve::GetInfo(Info) .Add(TEXT("nbPoints"), this->Points.Num()) .Add(TEXT("points"), this->Points) .Add(TEXT("params"), this->Coordinates)
```

<a id="sym-1273686"></a>

## UE::CADKernel::CurveUtilities::GetCurvePoles

Source/Runtime/Datasmith/CADKernel/Base/Private/Geo/Curves/CurveUtilities.cpp, строка 16 · function

```
bool UE::CADKernel::CurveUtilities::GetCurvePoles(const T & Curve,TArray<FVector> & PolesOut)
```

AST · строки 16–41

```
18 Объявляет — const TArray<FVector>& Poles = Curve.GetPoles();
19 Объявляет — const int32 PoleCount = Poles.Num();
21 Вызывает PolesOut.Reserve(PoleCount)
23 Если (Curve.GetDimension() == 2)
25   Цикл — for (int32 Index = 0; Index < PoleCount; ++Index)
27     Объявляет — const FVector& Pole = Poles[Index];
28     Вызывает PolesOut.Add(FVector(Pole.X, Pole.Y, 0.f))
31 Иначе
33   Цикл — for (int32 Index = 0; Index < PoleCount; ++Index)
35     Объявляет — const FVector& Pole = Poles[Index];
36     Вызывает PolesOut.Add(FVector(Pole.X, Pole.Y, Pole.Z))
40 Возвращает PolesOut.Num() > 0
```

<a id="sym-1273687"></a>

## UE::CADKernel::CurveUtilities::GetPolylinePoints

Source/Runtime/Datasmith/CADKernel/Base/Private/Geo/Curves/CurveUtilities.cpp, строка 44 · function

```
bool UE::CADKernel::CurveUtilities::GetPolylinePoints(const TPolylineCurve<PointType,PointCurveType> & Curve,TArray<FVector> & Poles)
```

AST · строки 44–69

```
46 Объявляет — const TArray<PointType>& Points = Curve.GetPolylinePoints();
47 Объявляет — const int32 PointCount = Points.Num();
49 Вызывает Poles.Reserve(PointCount)
51 Если (Curve.GetDimension() == 2)
53   Цикл — for (int32 Index = 0; Index < PointCount; ++Index)
55     Объявляет — const PointType Point = Points[Index];
56     Вызывает Poles.Add(FVector(Point[0], Point[1], 0.f))
59 Иначе
61   Цикл — for (int32 Index = 0; Index < PointCount; ++Index)
63     Объявляет — const PointType Point = Points[Index];
64     Вызывает Poles.Add(FVector(Point[0], Point[1], Point[3]))
68 Возвращает Poles.Num() > 0
```

<a id="sym-1273688"></a>

## UE::CADKernel::CurveUtilities::GetPoles

Source/Runtime/Datasmith/CADKernel/Base/Private/Geo/Curves/CurveUtilities.cpp, строка 71 · function

```
TArray<FVector> UE::CADKernel::CurveUtilities::GetPoles(const UE::CADKernel::FCurve & Curve)
```

AST · строки 71–128

```
73 Объявляет — using namespace UE::CADKernel;
75 Объявляет — TArray<FVector> Poles;
77 Выбор ветви — switch (Curve.GetCurveType())
79   Ветка ECurve::Bezier
81     Вызывает GetCurvePoles(static_cast<const FBezierCurve&>(Curve), Poles)
83     Выходит из ближайшего цикла или switch — break;
85   Ветка ECurve::Nurbs
87     Вызывает GetCurvePoles(static_cast<const FNURBSCurve&>(Curve), Poles)
89     Выходит из ближайшего цикла или switch — break;
91   Ветка ECurve::Restriction
93     Возвращает GetPoles(*static_cast<const FRestrictionCurve&>(Curve).Get2DCurve())
96   Ветка ECurve::Segment
98     Объявляет — const FSegmentCurve& Segment = static_cast<const FSegmentCurve&>(Curve);
99     Вызывает Poles.Reserve(2)
101     Объявляет — const FVector& Point = Segment.GetStartPoint();
102     Вызывает Poles.Emplace(Point.X, Point.Y, Point.Z)
105     Объявляет — const FVector& Point = Segment.GetEndPoint();
106     Вызывает Poles.Emplace(Point.X, Point.Y, Point.Z)
109     Выходит из ближайшего цикла или switch — break;
111   Ветка ECurve::Polyline3D
113     Вызывает GetPolylinePoints<FVector, FCurvePoint>(static_cast<const TPolylineCurve<FVector, FCurvePoint>&>(Curve), Poles)
116   Ветка ECurve::Polyline2D
118     Вызывает GetPolylinePoints<FVector2d, FCurvePoint2D>(static_cast<const TPolylineCurve<FVector2d, FCurvePoint2D>&>(Curve), Poles)
120     Выходит из ближайшего цикла или switch — break;
122   Ветка default
123     Вызывает ensureCADKernel(false)
124     Выходит из ближайшего цикла или switch — break;
127 Возвращает Poles
```

<a id="sym-1273689"></a>

## UE::CADKernel::CurveUtilities::GetPoles

Source/Runtime/Datasmith/CADKernel/Base/Private/Geo/Curves/CurveUtilities.cpp, строка 130 · function

```
TArray<FVector2d> UE::CADKernel::CurveUtilities::GetPoles(const UE::CADKernel::FRestrictionCurve & Curve)
```

AST · строки 130–143

```
132 Объявляет — TArray<FVector> Poles = GetPoles(*Curve.Get2DCurve());
134 Объявляет — TArray<FVector2d> SurfacicPoints;
135 Вызывает SurfacicPoints.Reserve(Poles.Num())
137 Перебор — for (const FVector& Pole : Poles)
139   Вызывает SurfacicPoints.Emplace(Pole.X, Pole.Y)
142 Возвращает SurfacicPoints
```

<a id="sym-1273690"></a>

## UE::CADKernel::CurveUtilities::Get2DPolyline

Source/Runtime/Datasmith/CADKernel/Base/Private/Geo/Curves/CurveUtilities.cpp, строка 145 · function

```
TArray<FVector2d> UE::CADKernel::CurveUtilities::Get2DPolyline(const UE::CADKernel::FRestrictionCurve & Curve)
```

AST · строки 145–162

```
147 Объявляет — using namespace UE::CADKernel;
149 Объявляет — const FSurfacicPolyline& Polyline = Curve.GetPolyline();
151 Объявляет — const TArray<FVector2d>& Point2Ds = Polyline.Get2DPoints();
153 Объявляет — TArray<FVector2d> SurfacicPoints;
154 Вызывает SurfacicPoints.Reserve(Point2Ds.Num())
156 Перебор — for (const FVector2d& Point2D : Point2Ds)
158   Вызывает SurfacicPoints.Emplace(Point2D.X, Point2D.Y)
161 Возвращает SurfacicPoints
```

<a id="sym-1273691"></a>

## UE::CADKernel::CurveUtilities::Get3DPolyline

Source/Runtime/Datasmith/CADKernel/Base/Private/Geo/Curves/CurveUtilities.cpp, строка 164 · function

```
TArray<FVector> UE::CADKernel::CurveUtilities::Get3DPolyline(const UE::CADKernel::FRestrictionCurve & Curve)
```

AST · строки 164–181

```
166 Объявляет — using namespace UE::CADKernel;
168 Объявляет — const FSurfacicPolyline& Polyline = Curve.GetPolyline();
170 Объявляет — const TArray<FVector>& Point3Ds = Polyline.GetPoints();
172 Объявляет — TArray<FVector> Points;
173 Вызывает Points.Reserve(Point3Ds.Num())
175 Перебор — for (const FVector& Point : Point3Ds)
177   Вызывает Points.Emplace(Point.X, Point.Y, Point.Z)
180 Возвращает Points
```

<a id="sym-1273692"></a>

## UE::CADKernel::CurveUtilities::GetPoleCount

Source/Runtime/Datasmith/CADKernel/Base/Private/Geo/Curves/CurveUtilities.cpp, строка 183 · function

```
int32 UE::CADKernel::CurveUtilities::GetPoleCount(const UE::CADKernel::FCurve & Curve)
```

AST · строки 183–225

```
185 Объявляет — using namespace UE::CADKernel;
187 Выбор ветви — switch (Curve.GetCurveType())
189   Ветка ECurve::Bezier
191     Возвращает static_cast<const FBezierCurve&>(Curve).GetPoles().Num()
194   Ветка ECurve::Nurbs
196     Возвращает static_cast<const FNURBSCurve&>(Curve).GetPoles().Num()
199   Ветка ECurve::Restriction
201     Возвращает GetPoleCount(*static_cast<const FRestrictionCurve&>(Curve).Get2DCurve())
204   Ветка ECurve::Segment
206     Возвращает 2
209   Ветка ECurve::Polyline3D
211     Возвращает static_cast<const TPolylineCurve<FVector, FCurvePoint>&>(Curve).GetPolylinePoints().Num()
214   Ветка ECurve::Polyline2D
216     Возвращает static_cast<const TPolylineCurve<FVector2d, FCurvePoint2D>&>(Curve).GetPolylinePoints().Num()
219   Ветка default
220     Вызывает ensureCADKernel(false)
221     Выходит из ближайшего цикла или switch — break;
224 Возвращает 0
```

<a id="sym-1273693"></a>

## UE::CADKernel::CurveUtilities::GetPoleCount

Source/Runtime/Datasmith/CADKernel/Base/Private/Geo/Curves/CurveUtilities.cpp, строка 227 · function

```
int32 UE::CADKernel::CurveUtilities::GetPoleCount(const UE::CADKernel::FRestrictionCurve & Curve)
```

AST · строки 227–230

```
229 Возвращает GetPoleCount(*Curve.Get2DCurve())
```

<a id="sym-1273694"></a>

## UE::CADKernel::CurveUtilities::GetDegree

Source/Runtime/Datasmith/CADKernel/Base/Private/Geo/Curves/CurveUtilities.cpp, строка 232 · function

```
int32 UE::CADKernel::CurveUtilities::GetDegree(const UE::CADKernel::FCurve & Curve)
```

AST · строки 232–268

```
234 Объявляет — using namespace UE::CADKernel;
236 Объявляет — TArray<FVector> Poles;
238 Выбор ветви — switch (Curve.GetCurveType())
240   Ветка ECurve::Bezier
242     Возвращает static_cast<const FBezierCurve&>(Curve).GetDegre()
245   Ветка ECurve::Nurbs
247     Возвращает static_cast<const FNURBSCurve&>(Curve).GetDegree()
250   Ветка ECurve::Restriction
252     Возвращает GetDegree(*static_cast<const FRestrictionCurve&>(Curve).Get2DCurve())
255   Ветка ECurve::Polyline2D
256   Ветка ECurve::Polyline3D
257   Ветка ECurve::Segment
259     Возвращает 1
262   Ветка default
263     Вызывает ensureCADKernel(false)
264     Выходит из ближайшего цикла или switch — break;
267 Возвращает -1
```

<a id="sym-1273695"></a>

## UE::CADKernel::CurveUtilities::GetDegree

Source/Runtime/Datasmith/CADKernel/Base/Private/Geo/Curves/CurveUtilities.cpp, строка 270 · function

```
int32 UE::CADKernel::CurveUtilities::GetDegree(const UE::CADKernel::FRestrictionCurve & Curve)
```

AST · строки 270–273

```
272 Возвращает GetDegree(*Curve.Get2DCurve())
```

<a id="sym-1273696"></a>

## UE::CADKernel::FEllipseCurve::ApplyMatrix

Source/Runtime/Datasmith/CADKernel/Base/Private/Geo/Curves/EllipseCurve.cpp, строка 7 · function

```
TSharedPtr<FEntityGeom> UE::CADKernel::FEllipseCurve::ApplyMatrix(const FMatrixH & InMatrix) const
```

AST · строки 7–11

```
9 Объявляет — FMatrixH NewMatrix = InMatrix * Matrix;
10 Возвращает FEntity::MakeShared<FEllipseCurve>(NewMatrix, RadiusU, RadiusV, Boundary)
```

<a id="sym-1273697"></a>

## UE::CADKernel::FEllipseCurve::Offset

Source/Runtime/Datasmith/CADKernel/Base/Private/Geo/Curves/EllipseCurve.cpp, строка 13 · function

```
void UE::CADKernel::FEllipseCurve::Offset(const FVector & OffsetDirection)
```

AST · строки 13–17

```
15 Объявляет — FMatrixH Offset = FMatrixH::MakeTranslationMatrix(OffsetDirection);
16 Обновляет Matrix операцией *= с Offset
```

<a id="sym-1273698"></a>

## UE::CADKernel::FEllipseCurve::GetInfo

Source/Runtime/Datasmith/CADKernel/Base/Private/Geo/Curves/EllipseCurve.cpp, строка 20 · function

```
FInfoEntity & UE::CADKernel::FEllipseCurve::GetInfo(FInfoEntity & Info) const
```

Границы Ctags · строки 20–25

```
22 Возвращает FCurve::GetInfo(Info).Add(TEXT("Matrix"), Matrix) .Add(TEXT("radius U"), RadiusU) .Add(TEXT("radius V"), RadiusV)
```

<a id="sym-1273699"></a>

## UE::CADKernel::FEllipseCurve::FEllipseCurve

Source/Runtime/Datasmith/CADKernel/Base/Private/Geo/Curves/EllipseCurve.h, строка 20 · function

```
UE::CADKernel::FEllipseCurve::FEllipseCurve(const FMatrixH & InMatrix,double InRadiusU,double InRadiusV,int8 InDimension=3)
```

AST · строки 20–26

```
21 Инициализирует — : FCurve(FLinearBoundary(0, PI * 2.), InDimension) , Matrix(InMatrix) , RadiusU(InRadiusU) , RadiusV(InRadiusV)
25 Пустое тело функции.
```

<a id="sym-1273700"></a>

## UE::CADKernel::FEllipseCurve::FEllipseCurve

Source/Runtime/Datasmith/CADKernel/Base/Private/Geo/Curves/EllipseCurve.h, строка 28 · function

```
UE::CADKernel::FEllipseCurve::FEllipseCurve(const FMatrixH & InMatrix,double InRadiusU,double InRadiusV,const FLinearBoundary & InBounds,int8 InDimension=3)
```

AST · строки 28–34

```
29 Инициализирует — : FCurve(InBounds, InDimension) , Matrix(InMatrix) , RadiusU(InRadiusU) , RadiusV(InRadiusV)
33 Пустое тело функции.
```

<a id="sym-1273701"></a>

## UE::CADKernel::FEllipseCurve::FEllipseCurve

Source/Runtime/Datasmith/CADKernel/Base/Private/Geo/Curves/EllipseCurve.h, строка 36 · prototype

```
UE::CADKernel::FEllipseCurve::FEllipseCurve()
```

Явное объявление · строки 36–36

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-1273702"></a>

## UE::CADKernel::FEllipseCurve::Serialize

Source/Runtime/Datasmith/CADKernel/Base/Private/Geo/Curves/EllipseCurve.h, строка 40 · function

```
void UE::CADKernel::FEllipseCurve::Serialize(FCADKernelArchive & Ar)
```

AST · строки 40–46

```
42 Вызывает FCurve::Serialize(Ar)
43 Операция — Ar << Matrix
44 Операция — Ar << RadiusU
45 Операция — Ar << RadiusV
```

<a id="sym-1273703"></a>

## UE::CADKernel::FEllipseCurve::GetInfo

Source/Runtime/Datasmith/CADKernel/Base/Private/Geo/Curves/EllipseCurve.h, строка 49 · prototype

```
FInfoEntity & UE::CADKernel::FEllipseCurve::GetInfo(FInfoEntity &) const
```

[Разбор связанной реализации](symbols-1274.md#sym-1273698)

<a id="sym-1273704"></a>

## UE::CADKernel::FEllipseCurve::GetCurveType

Source/Runtime/Datasmith/CADKernel/Base/Private/Geo/Curves/EllipseCurve.h, строка 52 · function

```
ECurve UE::CADKernel::FEllipseCurve::GetCurveType() const
```

AST · строки 52–55

```
54 Возвращает ECurve::Ellipse
```

<a id="sym-1273705"></a>

## UE::CADKernel::FEllipseCurve::GetMatrix

Source/Runtime/Datasmith/CADKernel/Base/Private/Geo/Curves/EllipseCurve.h, строка 57 · function

```
const FMatrixH & UE::CADKernel::FEllipseCurve::GetMatrix() const
```

Границы Ctags · строки 57–60

```
59 Возвращает Matrix
```

<a id="sym-1273706"></a>

## UE::CADKernel::FEllipseCurve::IsCircular

Source/Runtime/Datasmith/CADKernel/Base/Private/Geo/Curves/EllipseCurve.h, строка 62 · function

```
bool UE::CADKernel::FEllipseCurve::IsCircular() const
```

Возвращает результат FMath::IsNearlyZero с аргументами RadiusU - RadiusV. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 62–65

```
64 Возвращает FMath::IsNearlyZero(RadiusU - RadiusV)
```

<a id="sym-1273707"></a>

## UE::CADKernel::FEllipseCurve::ApplyMatrix

Source/Runtime/Datasmith/CADKernel/Base/Private/Geo/Curves/EllipseCurve.h, строка 67 · prototype

```
TSharedPtr<FEntityGeom> UE::CADKernel::FEllipseCurve::ApplyMatrix(const FMatrixH & InMatrix) const
```

[Разбор связанной реализации](symbols-1274.md#sym-1273696)

<a id="sym-1273708"></a>

## UE::CADKernel::FEllipseCurve::Offset

Source/Runtime/Datasmith/CADKernel/Base/Private/Geo/Curves/EllipseCurve.h, строка 68 · prototype

```
void UE::CADKernel::FEllipseCurve::Offset(const FVector & OffsetDirection)
```

[Разбор связанной реализации](symbols-1274.md#sym-1273697)

<a id="sym-1273709"></a>

## UE::CADKernel::FEllipseCurve::EvaluatePoint

Source/Runtime/Datasmith/CADKernel/Base/Private/Geo/Curves/EllipseCurve.h, строка 70 · function

```
void UE::CADKernel::FEllipseCurve::EvaluatePoint(double Coordinate,FCurvePoint & OutPoint,int32 DerivativeOrder=0) const
```

AST · строки 70–90

```
72 Вызывает ensureCADKernel(Dimension == 3)
74 Записывает в OutPoint.DerivativeOrder значение DerivativeOrder
76 Объявляет — const double CosU = cos(Coordinate);
77 Объявляет — const double SinU = sin(Coordinate);
79 Записывает в OutPoint.Point значение Matrix.Multiply(FVector(RadiusU * CosU, RadiusV * SinU, 0.))
81 Если (DerivativeOrder > 0)
83   Записывает в OutPoint.Gradient значение Matrix.MultiplyVector(FVector(RadiusU * (-SinU), RadiusV * CosU, 0.))
85   Если (DerivativeOrder > 1)
87     Записывает в OutPoint.Laplacian значение Matrix.MultiplyVector(FVector(RadiusU * (-CosU), RadiusV * (-SinU), 0.))
```

<a id="sym-1273710"></a>

## UE::CADKernel::FEllipseCurve::Evaluate2DPoint

Source/Runtime/Datasmith/CADKernel/Base/Private/Geo/Curves/EllipseCurve.h, строка 92 · function

```
void UE::CADKernel::FEllipseCurve::Evaluate2DPoint(double Coordinate,FCurvePoint2D & OutPoint,int32 DerivativeOrder=0) const
```

AST · строки 92–112

```
94 Вызывает ensureCADKernel(Dimension == 2)
96 Записывает в OutPoint.DerivativeOrder значение DerivativeOrder
98 Объявляет — const double CosU = cos(Coordinate);
99 Объявляет — const double SinU = sin(Coordinate);
101 Записывает в OutPoint.Point значение Matrix.Multiply2D(FVector2d(RadiusU * CosU, RadiusV * SinU))
103 Если (DerivativeOrder > 0)
105   Записывает в OutPoint.Gradient значение Matrix.MultiplyVector2D(FVector2d(RadiusU * (-SinU), RadiusV * CosU))
107   Если (DerivativeOrder > 1)
109     Записывает в OutPoint.Laplacian значение Matrix.MultiplyVector2D(FVector2d(RadiusU * (-CosU), RadiusV * (-SinU)))
```

<a id="sym-1273711"></a>

## UE::CADKernel::FHyperbolaCurve::ApplyMatrix

Source/Runtime/Datasmith/CADKernel/Base/Private/Geo/Curves/HyperbolaCurve.cpp, строка 7 · function

```
TSharedPtr<FEntityGeom> UE::CADKernel::FHyperbolaCurve::ApplyMatrix(const FMatrixH & InMatrix) const
```

AST · строки 7–11

```
9 Объявляет — FMatrixH NewMatrix = InMatrix * Matrix;
10 Возвращает FEntity::MakeShared<FHyperbolaCurve>(NewMatrix, SemiMajorAxis, SemiImaginaryAxis, Boundary)
```

<a id="sym-1273712"></a>

## UE::CADKernel::FHyperbolaCurve::Offset

Source/Runtime/Datasmith/CADKernel/Base/Private/Geo/Curves/HyperbolaCurve.cpp, строка 13 · function

```
void UE::CADKernel::FHyperbolaCurve::Offset(const FVector & OffsetDirection)
```

AST · строки 13–17

```
15 Объявляет — FMatrixH Offset = FMatrixH::MakeTranslationMatrix(OffsetDirection);
16 Обновляет Matrix операцией *= с Offset
```

<a id="sym-1273713"></a>

## UE::CADKernel::FHyperbolaCurve::GetInfo

Source/Runtime/Datasmith/CADKernel/Base/Private/Geo/Curves/HyperbolaCurve.cpp, строка 20 · function

```
FInfoEntity & UE::CADKernel::FHyperbolaCurve::GetInfo(FInfoEntity & Info) const
```

Границы Ctags · строки 20–25

```
22 Возвращает FCurve::GetInfo(Info).Add(TEXT("Matrix"), Matrix) .Add(TEXT("semi axis"), SemiMajorAxis) .Add(TEXT("semi imag axis"), SemiImaginaryAxis)
```

<a id="sym-1273714"></a>

## UE::CADKernel::FHyperbolaCurve::FHyperbolaCurve

Source/Runtime/Datasmith/CADKernel/Base/Private/Geo/Curves/HyperbolaCurve.h, строка 20 · function

```
UE::CADKernel::FHyperbolaCurve::FHyperbolaCurve(const FMatrixH & InMatrix,double InSemiAxis,double InSemiImagAxis,const FLinearBoundary & InBounds,int8 InDimension=3)
```

AST · строки 20–26

```
21 Инициализирует — : FCurve(InBounds, InDimension) , Matrix(InMatrix) , SemiMajorAxis(InSemiAxis) , SemiImaginaryAxis(InSemiImagAxis)
25 Пустое тело функции.
```

<a id="sym-1273715"></a>

## UE::CADKernel::FHyperbolaCurve::FHyperbolaCurve

Source/Runtime/Datasmith/CADKernel/Base/Private/Geo/Curves/HyperbolaCurve.h, строка 28 · prototype

```
UE::CADKernel::FHyperbolaCurve::FHyperbolaCurve()
```

Явное объявление · строки 28–28

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-1273716"></a>

## UE::CADKernel::FHyperbolaCurve::Serialize

Source/Runtime/Datasmith/CADKernel/Base/Private/Geo/Curves/HyperbolaCurve.h, строка 32 · function

```
void UE::CADKernel::FHyperbolaCurve::Serialize(FCADKernelArchive & Ar)
```

AST · строки 32–38

```
34 Вызывает FCurve::Serialize(Ar)
35 Операция — Ar << Matrix
36 Операция — Ar << SemiMajorAxis
37 Операция — Ar << SemiImaginaryAxis
```

<a id="sym-1273717"></a>

## UE::CADKernel::FHyperbolaCurve::GetInfo

Source/Runtime/Datasmith/CADKernel/Base/Private/Geo/Curves/HyperbolaCurve.h, строка 41 · prototype

```
FInfoEntity & UE::CADKernel::FHyperbolaCurve::GetInfo(FInfoEntity &) const
```

[Разбор связанной реализации](symbols-1274.md#sym-1273713)

<a id="sym-1273718"></a>

## UE::CADKernel::FHyperbolaCurve::GetCurveType

Source/Runtime/Datasmith/CADKernel/Base/Private/Geo/Curves/HyperbolaCurve.h, строка 44 · function

```
ECurve UE::CADKernel::FHyperbolaCurve::GetCurveType() const
```

AST · строки 44–47

```
46 Возвращает ECurve::Hyperbola
```

<a id="sym-1273719"></a>

## UE::CADKernel::FHyperbolaCurve::GetMatrix

Source/Runtime/Datasmith/CADKernel/Base/Private/Geo/Curves/HyperbolaCurve.h, строка 49 · function

```
FMatrixH & UE::CADKernel::FHyperbolaCurve::GetMatrix()
```

Границы Ctags · строки 49–52

```
51 Возвращает Matrix
```

<a id="sym-1273720"></a>

## UE::CADKernel::FHyperbolaCurve::ApplyMatrix

Source/Runtime/Datasmith/CADKernel/Base/Private/Geo/Curves/HyperbolaCurve.h, строка 54 · prototype

```
TSharedPtr<FEntityGeom> UE::CADKernel::FHyperbolaCurve::ApplyMatrix(const FMatrixH & InMatrix) const
```

[Разбор связанной реализации](symbols-1274.md#sym-1273711)

<a id="sym-1273721"></a>

## UE::CADKernel::FHyperbolaCurve::Offset

Source/Runtime/Datasmith/CADKernel/Base/Private/Geo/Curves/HyperbolaCurve.h, строка 55 · prototype

```
void UE::CADKernel::FHyperbolaCurve::Offset(const FVector & OffsetDirection)
```

[Разбор связанной реализации](symbols-1274.md#sym-1273712)

<a id="sym-1273722"></a>

## UE::CADKernel::FHyperbolaCurve::EvaluatePoint

Source/Runtime/Datasmith/CADKernel/Base/Private/Geo/Curves/HyperbolaCurve.h, строка 58 · function

```
void UE::CADKernel::FHyperbolaCurve::EvaluatePoint(double Coordinate,FCurvePoint & OutPoint,int32 DerivativeOrder=0) const
```

AST · строки 58–78

```
60 Вызывает ensureCADKernel(Dimension == 3)
62 Записывает в OutPoint.DerivativeOrder значение DerivativeOrder
64 Объявляет — const double CosHUCoord = cosh(Coordinate);
65 Объявляет — const double SinHUCoord = sinh(Coordinate);
67 Записывает в OutPoint.Point значение Matrix.Multiply(FVector(SemiMajorAxis * CosHUCoord, SemiImaginaryAxis * SinHUCoord, 0.))
69 Если (DerivativeOrder > 0)
71   Записывает в OutPoint.Gradient значение Matrix.MultiplyVector(FVector(SemiMajorAxis * SinHUCoord, SemiImaginaryAxis * CosHUCoord, 0.))
73   Если (DerivativeOrder > 1)
75     Записывает в OutPoint.Laplacian значение Matrix.MultiplyVector(FVector(SemiMajorAxis * CosHUCoord, SemiImaginaryAxis * SinHUCoord, 0.))
```

<a id="sym-1273723"></a>

## UE::CADKernel::FHyperbolaCurve::Evaluate2DPoint

Source/Runtime/Datasmith/CADKernel/Base/Private/Geo/Curves/HyperbolaCurve.h, строка 80 · function

```
void UE::CADKernel::FHyperbolaCurve::Evaluate2DPoint(double Coordinate,FCurvePoint2D & OutPoint,int32 DerivativeOrder=0) const
```

AST · строки 80–100

```
82 Вызывает ensureCADKernel(Dimension == 2)
84 Записывает в OutPoint.DerivativeOrder значение DerivativeOrder
86 Объявляет — const double CosHUCoord = cosh(Coordinate);
87 Объявляет — const double SinHUCoord = sinh(Coordinate);
89 Записывает в OutPoint.Point значение Matrix.Multiply2D(FVector2d(SemiMajorAxis * CosHUCoord, SemiImaginaryAxis * SinHUCoord))
91 Если (DerivativeOrder > 0)
93   Записывает в OutPoint.Gradient значение Matrix.MultiplyVector2D(FVector2d(SemiMajorAxis * SinHUCoord, SemiImaginaryAxis * CosHUCoord))
95   Если (DerivativeOrder > 1)
97     Записывает в OutPoint.Laplacian значение Matrix.MultiplyVector2D(FVector2d(SemiMajorAxis * CosHUCoord, SemiImaginaryAxis * SinHUCoord))
```

<a id="sym-1273724"></a>

## UE::CADKernel::FNURBSCurve::FNURBSCurve

Source/Runtime/Datasmith/CADKernel/Base/Private/Geo/Curves/NURBSCurve.cpp, строка 16 · function

```
UE::CADKernel::FNURBSCurve::FNURBSCurve(int32 InDegre,const TArray<double> & InNodalVector,const TArray<FVector> & InPoles,const TArray<double> & InWeights,int8 InDimension)
```

AST · строки 16–25

```
17 Инициализирует — : FCurve(InDimension) , Degree(InDegre) , NodalVector(InNodalVector) , Weights(InWeights) , Poles(InPoles) , bIsRational(!InWeights.IsEmpty())
24 Вызывает Finalize()
```

<a id="sym-1273725"></a>

## UE::CADKernel::FNURBSCurve::FNURBSCurve

Source/Runtime/Datasmith/CADKernel/Base/Private/Geo/Curves/NURBSCurve.cpp, строка 27 · function

```
UE::CADKernel::FNURBSCurve::FNURBSCurve(FNurbsCurveData & NurbsCurveData)
```

AST · строки 27–36

```
28 Инициализирует — : FCurve(NurbsCurveData.Dimension) , Degree(NurbsCurveData.Degree) , NodalVector(NurbsCurveData.NodalVector) , Weights(NurbsCurveData.Weights) , Poles(NurbsCurveData.Poles) , bIsRational(NurbsCurveData.bIsRational)
35 Вызывает Finalize()
```

<a id="sym-1273726"></a>

## UE::CADKernel::FNURBSCurve::ApplyMatrix

Source/Runtime/Datasmith/CADKernel/Base/Private/Geo/Curves/NURBSCurve.cpp, строка 38 · function

```
TSharedPtr<FEntityGeom> UE::CADKernel::FNURBSCurve::ApplyMatrix(const FMatrixH & InMatrix) const
```

AST · строки 38–49

```
40 Объявляет — TArray<FVector> TransformedPoles;
42 Вызывает TransformedPoles.Reserve(Poles.Num())
43 Перебор — for (const FVector& Pole : Poles)
45   Вызывает TransformedPoles.Emplace(InMatrix.Multiply(Pole))
48 Возвращает FEntity::MakeShared<FNURBSCurve>(Degree, NodalVector, TransformedPoles, Weights, Dimension)
```

<a id="sym-1273727"></a>

## UE::CADKernel::FNURBSCurve::Offset

Source/Runtime/Datasmith/CADKernel/Base/Private/Geo/Curves/NURBSCurve.cpp, строка 51 · function

```
void UE::CADKernel::FNURBSCurve::Offset(const FVector & OffsetDirection)
```

AST · строки 51–58

```
53 Перебор — for (FVector& Pole : Poles)
55   Обновляет Pole операцией += с OffsetDirection
57 Вызывает Finalize()
```

<a id="sym-1273728"></a>

## UE::CADKernel::FNURBSCurve::GetInfo

Source/Runtime/Datasmith/CADKernel/Base/Private/Geo/Curves/NURBSCurve.cpp, строка 61 · function

```
FInfoEntity & UE::CADKernel::FNURBSCurve::GetInfo(FInfoEntity & Info) const
```

Границы Ctags · строки 61–67

```
63 Возвращает FCurve::GetInfo(Info).Add(TEXT("Degre"), Degree) .Add(TEXT("Nodal vector"), NodalVector) .Add(TEXT("Poles"), Poles) .Add(TEXT("Weights"), Weights)
```

<a id="sym-1273729"></a>

## UE::CADKernel::FNURBSCurve::Finalize

Source/Runtime/Datasmith/CADKernel/Base/Private/Geo/Curves/NURBSCurve.cpp, строка 70 · function

```
void UE::CADKernel::FNURBSCurve::Finalize()
```

AST · строки 70–143

```
73 Если (bIsRational)
75   Объявляет — const double FirstWeigth = Weights[0];
77   Объявляет — bool bIsReallyRational = false;
78   Перебор — for (const double& Weight : Weights)
80     Если (!FMath::IsNearlyEqual(Weight, FirstWeigth))
82       Записывает в bIsReallyRational значение true
83       Выходит из ближайшего цикла или switch — break;
87   Если (!bIsReallyRational)
89     Если (!FMath::IsNearlyEqual(1., FirstWeigth))
91       Перебор — for (FVector& Pole : Poles)
93         Обновляет Pole операцией /= с FirstWeigth
96     Записывает в bIsRational значение false
100 Записывает в PoleDimension значение Dimension + (bIsRational ? 1 : 0)
101 Вызывает HomogeneousPoles.SetNum(Poles.Num() * PoleDimension)
103 Если (bIsRational)
105   Если (Dimension == 2)
107     Цикл — for (int32 Index = 0, Jndex = 0; Index < Poles.Num(); Index++)
109       Записывает в HomogeneousPoles[Jndex++] значение Poles[Index].X * Weights[Index]
110       Записывает в HomogeneousPoles[Jndex++] значение Poles[Index].Y * Weights[Index]
111       Записывает в HomogeneousPoles[Jndex++] значение Weights[Index]
114   Иначе
116     Цикл — for (int32 Index = 0, Jndex = 0; Index < Poles.Num(); Index++)
118       Записывает в HomogeneousPoles[Jndex++] значение Poles[Index].X * Weights[Index]
119       Записывает в HomogeneousPoles[Jndex++] значение Poles[Index].Y * Weights[Index]
120       Записывает в HomogeneousPoles[Jndex++] значение Poles[Index].Z * Weights[Index]
121       Записывает в HomogeneousPoles[Jndex++] значение Weights[Index]
125 Иначе
127   Объявляет — int32 Jndex = 0;
128   Если (Dimension == 2)
130     Перебор — for (FVector& Pole : Poles)
132       Записывает в HomogeneousPoles[Jndex++] значение Pole.X
133       Записывает в HomogeneousPoles[Jndex++] значение Pole.Y
136   Иначе
138     Вызывает memcpy(HomogeneousPoles.GetData(), Poles.GetData(), sizeof(FVector) * Poles.Num())
142 Вызывает Boundary.Set(NodalVector[Degree], NodalVector[NodalVector.Num() - 1 - Degree])
```

<a id="sym-1273730"></a>

## UE::CADKernel::FNURBSCurve::ExtendTo

Source/Runtime/Datasmith/CADKernel/Base/Private/Geo/Curves/NURBSCurve.cpp, строка 145 · function

```
void UE::CADKernel::FNURBSCurve::ExtendTo(const FVector & Point)
```

AST · строки 145–149

```
147 Вызывает PolylineTools::ExtendTo(Poles, Point)
148 Вызывает Finalize()
```

<a id="sym-1273731"></a>

## UE::CADKernel::FNURBSCurve::SetStartNodalCoordinate

Source/Runtime/Datasmith/CADKernel/Base/Private/Geo/Curves/NURBSCurve.cpp, строка 152 · function

```
void UE::CADKernel::FNURBSCurve::SetStartNodalCoordinate(double NewStartBoundary)
```

AST · строки 152–161

```
154 Объявляет — double Offset = NewStartBoundary - NodalVector[0];
155 Перебор — for (double& NodalValue : NodalVector)
157   Обновляет NodalValue операцией += с Offset
160 Вызывает Boundary.Set(NodalVector[Degree], NodalVector[NodalVector.Num() - 1 - Degree])
```

<a id="sym-1273732"></a>

## UE::CADKernel::FNURBSCurve::Invert

Source/Runtime/Datasmith/CADKernel/Base/Private/Geo/Curves/NURBSCurve.cpp, строка 163 · function

```
void UE::CADKernel::FNURBSCurve::Invert()
```

AST · строки 163–199

```
166 Объявляет — TArray<FVector> NewPoles;
167 Вызывает NewPoles.Reserve(Poles.Num())
168 Цикл — for (int32 Index = Poles.Num() - 1; Index >= 0; --Index)
170   Вызывает NewPoles.Emplace(Poles[Index])
172 Вызывает Swap(Poles, NewPoles)
176 Объявляет — TArray<double> NewNodalVector;
177 Вызывает NewNodalVector.Reserve(NodalVector.Num())
178 Объявляет — double LastNodalValue = NodalVector.Last();
179 Цикл — for (int32 Index = NodalVector.Num() - 1; Index >= 0; --Index)
181   Вызывает NewNodalVector.Emplace(LastNodalValue - NodalVector[Index])
183 Вызывает Swap(NodalVector, NewNodalVector)
187 Если (IsRational())
189   Объявляет — TArray<double> NewWeights;
190   Вызывает NewWeights.Reserve(Weights.Num())
191   Цикл — for (int32 Index = Weights.Num() - 1; Index >= 0; --Index)
193     Вызывает NewWeights.Emplace(Weights[Index])
195   Вызывает Swap(Weights, NewWeights)
198 Вызывает Finalize()
```

<a id="sym-1273733"></a>

## UE::CADKernel::FNURBSCurve::FNURBSCurve

Source/Runtime/Datasmith/CADKernel/Base/Private/Geo/Curves/NURBSCurve.h, строка 42 · prototype

```
UE::CADKernel::FNURBSCurve::FNURBSCurve(int32 InDegree,const TArray<double> & InNodalVector,const TArray<FVector> & InPoles,const TArray<double> & InWeights,int8 InDimension=3)
```

[Разбор связанной реализации](symbols-1274.md#sym-1273724)

<a id="sym-1273734"></a>

## UE::CADKernel::FNURBSCurve::FNURBSCurve

Source/Runtime/Datasmith/CADKernel/Base/Private/Geo/Curves/NURBSCurve.h, строка 43 · prototype

```
UE::CADKernel::FNURBSCurve::FNURBSCurve(FNurbsCurveData & NurbsCurveData)
```

[Разбор связанной реализации](symbols-1274.md#sym-1273725)

<a id="sym-1273735"></a>

## UE::CADKernel::FNURBSCurve::FNURBSCurve

Source/Runtime/Datasmith/CADKernel/Base/Private/Geo/Curves/NURBSCurve.h, строка 45 · prototype

```
UE::CADKernel::FNURBSCurve::FNURBSCurve()
```

Явное объявление · строки 45–45

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-1273736"></a>

## UE::CADKernel::FNURBSCurve::Serialize

Source/Runtime/Datasmith/CADKernel/Base/Private/Geo/Curves/NURBSCurve.h, строка 49 · function

```
void UE::CADKernel::FNURBSCurve::Serialize(FCADKernelArchive & Ar)
```

AST · строки 49–62

```
51 Вызывает FCurve::Serialize(Ar)
52 Операция — Ar << Degree
53 Вызывает Ar.Serialize(NodalVector)
54 Вызывает Ar.Serialize(Weights)
55 Вызывает Ar.Serialize(Poles)
56 Операция — Ar << bIsRational
58 Если (Ar.IsLoading())
60   Вызывает Finalize()
```

<a id="sym-1273737"></a>

## UE::CADKernel::FNURBSCurve::GetInfo

Source/Runtime/Datasmith/CADKernel/Base/Private/Geo/Curves/NURBSCurve.h, строка 65 · prototype

```
FInfoEntity & UE::CADKernel::FNURBSCurve::GetInfo(FInfoEntity &) const
```

[Разбор связанной реализации](symbols-1274.md#sym-1273728)

<a id="sym-1273738"></a>

## UE::CADKernel::FNURBSCurve::GetCurveType

Source/Runtime/Datasmith/CADKernel/Base/Private/Geo/Curves/NURBSCurve.h, строка 68 · function

```
ECurve UE::CADKernel::FNURBSCurve::GetCurveType() const
```

AST · строки 68–71

```
70 Возвращает ECurve::Nurbs
```

<a id="sym-1273739"></a>

## UE::CADKernel::FNURBSCurve::GetDegree

Source/Runtime/Datasmith/CADKernel/Base/Private/Geo/Curves/NURBSCurve.h, строка 73 · function

```
int32 UE::CADKernel::FNURBSCurve::GetDegree() const
```

AST · строки 73–76

```
75 Возвращает Degree
```

<a id="sym-1273740"></a>

## UE::CADKernel::FNURBSCurve::GetPoleCount

Source/Runtime/Datasmith/CADKernel/Base/Private/Geo/Curves/NURBSCurve.h, строка 78 · function

```
const int32 UE::CADKernel::FNURBSCurve::GetPoleCount() const
```

Возвращает результат Poles.Num без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 78–81

```
80 Возвращает Poles.Num()
```

<a id="sym-1273741"></a>

## UE::CADKernel::FNURBSCurve::GetPoles

Source/Runtime/Datasmith/CADKernel/Base/Private/Geo/Curves/NURBSCurve.h, строка 83 · function

```
const TArray<FVector> & UE::CADKernel::FNURBSCurve::GetPoles() const
```

Границы Ctags · строки 83–86

```
85 Возвращает Poles
```

<a id="sym-1273742"></a>

## UE::CADKernel::FNURBSCurve::GetWeights

Source/Runtime/Datasmith/CADKernel/Base/Private/Geo/Curves/NURBSCurve.h, строка 88 · function

```
const TArray<double> & UE::CADKernel::FNURBSCurve::GetWeights() const
```

Границы Ctags · строки 88–91

```
90 Возвращает Weights
```

<a id="sym-1273743"></a>

## UE::CADKernel::FNURBSCurve::GetHPoles

Source/Runtime/Datasmith/CADKernel/Base/Private/Geo/Curves/NURBSCurve.h, строка 93 · function

```
const TArray<double> & UE::CADKernel::FNURBSCurve::GetHPoles() const
```

Границы Ctags · строки 93–96

```
95 Возвращает HomogeneousPoles
```

<a id="sym-1273744"></a>

## UE::CADKernel::FNURBSCurve::GetNodalVector

Source/Runtime/Datasmith/CADKernel/Base/Private/Geo/Curves/NURBSCurve.h, строка 98 · function

```
const TArray<double> & UE::CADKernel::FNURBSCurve::GetNodalVector() const
```

Границы Ctags · строки 98–101

```
100 Возвращает NodalVector
```

<a id="sym-1273745"></a>

## UE::CADKernel::FNURBSCurve::IsRational

Source/Runtime/Datasmith/CADKernel/Base/Private/Geo/Curves/NURBSCurve.h, строка 103 · function

```
bool UE::CADKernel::FNURBSCurve::IsRational() const
```

AST · строки 103–106

```
105 Возвращает bIsRational
```

<a id="sym-1273746"></a>

## UE::CADKernel::FNURBSCurve::ApplyMatrix

Source/Runtime/Datasmith/CADKernel/Base/Private/Geo/Curves/NURBSCurve.h, строка 108 · prototype

```
TSharedPtr<FEntityGeom> UE::CADKernel::FNURBSCurve::ApplyMatrix(const FMatrixH & InMatrix) const
```

[Разбор связанной реализации](symbols-1274.md#sym-1273726)

<a id="sym-1273747"></a>

## UE::CADKernel::FNURBSCurve::Offset

Source/Runtime/Datasmith/CADKernel/Base/Private/Geo/Curves/NURBSCurve.h, строка 109 · prototype

```
void UE::CADKernel::FNURBSCurve::Offset(const FVector & OffsetDirection)
```

[Разбор связанной реализации](symbols-1274.md#sym-1273727)

<a id="sym-1273748"></a>

## UE::CADKernel::FNURBSCurve::EvaluatePoint

Source/Runtime/Datasmith/CADKernel/Base/Private/Geo/Curves/NURBSCurve.h, строка 111 · function

```
void UE::CADKernel::FNURBSCurve::EvaluatePoint(double Coordinate,FCurvePoint & OutPoint,int32 DerivativeOrder=0) const
```

Передаёт управление BSpline::EvaluatePoint с аргументами *this, Coordinate, OutPoint, DerivativeOrder. Сам вызов записан как отдельная инструкция.

AST · строки 111–114

```
113 Вызывает BSpline::EvaluatePoint(*this, Coordinate, OutPoint, DerivativeOrder)
```

<a id="sym-1273749"></a>

## UE::CADKernel::FNURBSCurve::Evaluate2DPoint

Source/Runtime/Datasmith/CADKernel/Base/Private/Geo/Curves/NURBSCurve.h, строка 116 · function

```
void UE::CADKernel::FNURBSCurve::Evaluate2DPoint(double Coordinate,FCurvePoint2D & OutPoint,int32 DerivativeOrder=0) const
```

Передаёт управление BSpline::Evaluate2DPoint с аргументами *this, Coordinate, OutPoint, DerivativeOrder. Сам вызов записан как отдельная инструкция.

AST · строки 116–119

```
118 Вызывает BSpline::Evaluate2DPoint(*this, Coordinate, OutPoint, DerivativeOrder)
```

<a id="sym-1273750"></a>

## UE::CADKernel::FNURBSCurve::FindNotDerivableCoordinates

Source/Runtime/Datasmith/CADKernel/Base/Private/Geo/Curves/NURBSCurve.h, строка 121 · function

```
void UE::CADKernel::FNURBSCurve::FindNotDerivableCoordinates(const FLinearBoundary & InBoundary,int32 DerivativeOrder,TArray<double> & OutNotDerivableCoordinates) const
```

Передаёт управление BSpline::FindNotDerivableParameters с аргументами *this, DerivativeOrder, InBoundary, OutNotDerivableCoordinates. Сам вызов записан как отдельная инструкция.

AST · строки 121–124

```
123 Вызывает BSpline::FindNotDerivableParameters(*this, DerivativeOrder, InBoundary, OutNotDerivableCoordinates)
```

<a id="sym-1273751"></a>

## UE::CADKernel::FNURBSCurve::ExtendTo

Source/Runtime/Datasmith/CADKernel/Base/Private/Geo/Curves/NURBSCurve.h, строка 126 · prototype

```
void UE::CADKernel::FNURBSCurve::ExtendTo(const FVector & DesiredPosition)
```

[Разбор связанной реализации](symbols-1274.md#sym-1273730)

<a id="sym-1273752"></a>

## UE::CADKernel::FNURBSCurve::Invert

Source/Runtime/Datasmith/CADKernel/Base/Private/Geo/Curves/NURBSCurve.h, строка 128 · prototype

```
void UE::CADKernel::FNURBSCurve::Invert()
```

[Разбор связанной реализации](symbols-1274.md#sym-1273732)

<a id="sym-1273753"></a>

## UE::CADKernel::FNURBSCurve::SetStartNodalCoordinate

Source/Runtime/Datasmith/CADKernel/Base/Private/Geo/Curves/NURBSCurve.h, строка 129 · prototype

```
void UE::CADKernel::FNURBSCurve::SetStartNodalCoordinate(double NewStartBoundary)
```

[Разбор связанной реализации](symbols-1274.md#sym-1273731)

<a id="sym-1273754"></a>

## UE::CADKernel::FNURBSCurve::Finalize

Source/Runtime/Datasmith/CADKernel/Base/Private/Geo/Curves/NURBSCurve.h, строка 136 · prototype

```
void UE::CADKernel::FNURBSCurve::Finalize()
```

[Разбор связанной реализации](symbols-1274.md#sym-1273729)

Комментарий исходника

```
Fill homogeneous points and set bounds
```

<a id="sym-1273755"></a>

## UE::CADKernel::FParabolaCurve::ApplyMatrix

Source/Runtime/Datasmith/CADKernel/Base/Private/Geo/Curves/ParabolaCurve.cpp, строка 10 · function

```
TSharedPtr<FEntityGeom> UE::CADKernel::FParabolaCurve::ApplyMatrix(const FMatrixH & InMatrix) const
```

AST · строки 10–14

```
12 Объявляет — FMatrixH NewMatrix = InMatrix * Matrix;
13 Возвращает FEntity::MakeShared<FParabolaCurve>(NewMatrix, FocalDistance, Boundary, Dimension)
```

<a id="sym-1273756"></a>

## UE::CADKernel::FParabolaCurve::Offset

Source/Runtime/Datasmith/CADKernel/Base/Private/Geo/Curves/ParabolaCurve.cpp, строка 16 · function

```
void UE::CADKernel::FParabolaCurve::Offset(const FVector & OffsetDirection)
```

AST · строки 16–20

```
18 Объявляет — FMatrixH Offset = FMatrixH::MakeTranslationMatrix(OffsetDirection);
19 Обновляет Matrix операцией *= с Offset
```

<a id="sym-1273757"></a>

## UE::CADKernel::FParabolaCurve::GetInfo

Source/Runtime/Datasmith/CADKernel/Base/Private/Geo/Curves/ParabolaCurve.cpp, строка 24 · function

```
FInfoEntity & UE::CADKernel::FParabolaCurve::GetInfo(FInfoEntity & Info) const
```

Границы Ctags · строки 24–29

```
26 Возвращает FCurve::GetInfo(Info) .Add(TEXT("Matrix"), Matrix) .Add(TEXT("focal dist"), FocalDistance)
```

<a id="sym-1273758"></a>

## UE::CADKernel::FParabolaCurve::FParabolaCurve

Source/Runtime/Datasmith/CADKernel/Base/Private/Geo/Curves/ParabolaCurve.h, строка 18 · function

```
UE::CADKernel::FParabolaCurve::FParabolaCurve(const FMatrixH & InMatrix,double InFocalDistance,const FLinearBoundary & InBounds,int8 InDimension=3)
```

AST · строки 18–23

```
19 Инициализирует — : FCurve(InBounds, InDimension) , Matrix(InMatrix) , FocalDistance(InFocalDistance)
22 Пустое тело функции.
```

<a id="sym-1273759"></a>

## UE::CADKernel::FParabolaCurve::FParabolaCurve

Source/Runtime/Datasmith/CADKernel/Base/Private/Geo/Curves/ParabolaCurve.h, строка 25 · prototype

```
UE::CADKernel::FParabolaCurve::FParabolaCurve()
```

Явное объявление · строки 25–25

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-1273760"></a>

## UE::CADKernel::FParabolaCurve::Serialize

Source/Runtime/Datasmith/CADKernel/Base/Private/Geo/Curves/ParabolaCurve.h, строка 29 · function

```
void UE::CADKernel::FParabolaCurve::Serialize(FCADKernelArchive & Ar)
```

AST · строки 29–34

```
31 Вызывает FCurve::Serialize(Ar)
32 Операция — Ar << Matrix
33 Операция — Ar << FocalDistance
```

<a id="sym-1273761"></a>

## UE::CADKernel::FParabolaCurve::GetInfo

Source/Runtime/Datasmith/CADKernel/Base/Private/Geo/Curves/ParabolaCurve.h, строка 37 · prototype

```
FInfoEntity & UE::CADKernel::FParabolaCurve::GetInfo(FInfoEntity &) const
```

[Разбор связанной реализации](symbols-1274.md#sym-1273757)

<a id="sym-1273762"></a>

## UE::CADKernel::FParabolaCurve::GetCurveType

Source/Runtime/Datasmith/CADKernel/Base/Private/Geo/Curves/ParabolaCurve.h, строка 40 · function

```
ECurve UE::CADKernel::FParabolaCurve::GetCurveType() const
```

AST · строки 40–43

```
42 Возвращает ECurve::Parabola
```

<a id="sym-1273763"></a>

## UE::CADKernel::FParabolaCurve::ApplyMatrix

Source/Runtime/Datasmith/CADKernel/Base/Private/Geo/Curves/ParabolaCurve.h, строка 45 · prototype

```
TSharedPtr<FEntityGeom> UE::CADKernel::FParabolaCurve::ApplyMatrix(const FMatrixH & InMatrix) const
```

[Разбор связанной реализации](symbols-1274.md#sym-1273755)

<a id="sym-1273764"></a>

## UE::CADKernel::FParabolaCurve::Offset

Source/Runtime/Datasmith/CADKernel/Base/Private/Geo/Curves/ParabolaCurve.h, строка 46 · prototype

```
void UE::CADKernel::FParabolaCurve::Offset(const FVector & OffsetDirection)
```

[Разбор связанной реализации](symbols-1274.md#sym-1273756)

<a id="sym-1273765"></a>

## UE::CADKernel::FParabolaCurve::ExtendTo

Source/Runtime/Datasmith/CADKernel/Base/Private/Geo/Curves/ParabolaCurve.h, строка 48 · function

```
void UE::CADKernel::FParabolaCurve::ExtendTo(const FVector & Point)
```

Передаёт управление ensureCADKernel с аргументами false. Сам вызов записан как отдельная инструкция.

AST · строки 48–51

```
50 Вызывает ensureCADKernel(false)
```

<a id="sym-1273766"></a>

## UE::CADKernel::FParabolaCurve::EvaluatePoint

Source/Runtime/Datasmith/CADKernel/Base/Private/Geo/Curves/ParabolaCurve.h, строка 53 · function

```
void UE::CADKernel::FParabolaCurve::EvaluatePoint(double Coordinate,FCurvePoint & OutPoint,int32 DerivativeOrder=0) const
```

AST · строки 53–70

```
55 Вызывает ensureCADKernel(Dimension == 3)
57 Записывает в OutPoint.DerivativeOrder значение DerivativeOrder
59 Записывает в OutPoint.Point значение Matrix.Multiply(FVector(Coordinate * Coordinate * FocalDistance, Coordinate, 0.))
61 Если (DerivativeOrder > 0)
63   Записывает в OutPoint.Gradient значение Matrix.MultiplyVector(FVector(2.0 * Coordinate * FocalDistance, 1., 0.))
65   Если (DerivativeOrder > 1)
67     Записывает в OutPoint.Laplacian значение Matrix.MultiplyVector(FVector(2.0 * FocalDistance, 0., 0.))
```

<a id="sym-1273767"></a>

## UE::CADKernel::FParabolaCurve::Evaluate2DPoint

Source/Runtime/Datasmith/CADKernel/Base/Private/Geo/Curves/ParabolaCurve.h, строка 72 · function

```
void UE::CADKernel::FParabolaCurve::Evaluate2DPoint(double Coordinate,FCurvePoint2D & OutPoint,int32 DerivativeOrder=0) const
```

AST · строки 72–89

```
74 Вызывает ensureCADKernel(Dimension == 2)
76 Записывает в OutPoint.DerivativeOrder значение DerivativeOrder
78 Записывает в OutPoint.Point значение Matrix.Multiply2D(FVector2d(Coordinate * Coordinate * FocalDistance, Coordinate))
80 Если (DerivativeOrder > 0)
82   Записывает в OutPoint.Gradient значение Matrix.MultiplyVector2D(FVector2d(2.0 * Coordinate * FocalDistance, 1.))
84   Если (DerivativeOrder > 1)
86     Записывает в OutPoint.Laplacian значение Matrix.MultiplyVector2D(FVector2d(2.0 * FocalDistance, 0.))
```

<a id="sym-1273768"></a>

## UE::CADKernel::TPolylineCurve::TPolylineCurve

Source/Runtime/Datasmith/CADKernel/Base/Private/Geo/Curves/PolylineCurve.h, строка 23 · function

```
UE::CADKernel::TPolylineCurve::TPolylineCurve(const TArray<PointType> & InPoints,const TArray<double> & InCoordinates,int8 InDimension)
```

AST · строки 23–31

```
24 Инициализирует — : FCurve(InDimension) , Approximator(this->Coordinates, this->Points)
27 Записывает в this->Coordinates значение InCoordinates
28 Записывает в this->Points значение InPoints
29 Вызывает ensureCADKernel(this->Coordinates[0] < this->Coordinates.Last())
30 Вызывает Boundary.Set(this->Coordinates.HeapTop(), this->Coordinates.Last())
```

<a id="sym-1273769"></a>

## UE::CADKernel::TPolylineCurve::TPolylineCurve

Source/Runtime/Datasmith/CADKernel/Base/Private/Geo/Curves/PolylineCurve.h, строка 33 · function

```
UE::CADKernel::TPolylineCurve::TPolylineCurve(const TArray<PointType> & InPoints,int8 InDimension)
```

AST · строки 33–49

```
34 Инициализирует — : FCurve(InDimension) , TPolyline<PointType>(InPoints) , Approximator(this->Coordinates, this->Points)
38 Вызывает this->Coordinates.Reserve(InPoints.Num())
39 Вызывает this->Coordinates.Add(0.)
41 Объявляет — double CurvilineLength = 0;
42 Цикл — for (int32 iPoint = 1; iPoint < this->Points.Num(); iPoint++)
44   Обновляет CurvilineLength операцией += с PointType::Distance(this->Points[iPoint], this->Points[iPoint - 1])
45   Вызывает this->Coordinates.Add(CurvilineLength)
48 Вызывает Boundary.Set(0, CurvilineLength)
```

<a id="sym-1273770"></a>

## UE::CADKernel::TPolylineCurve::TPolylineCurve

Source/Runtime/Datasmith/CADKernel/Base/Private/Geo/Curves/PolylineCurve.h, строка 51 · function

```
UE::CADKernel::TPolylineCurve::TPolylineCurve()
```

AST · строки 51–54

```
52 Инициализирует — : Approximator(this->Coordinates, this->Points)
53 Пустое тело функции.
```

<a id="sym-1273771"></a>

## UE::CADKernel::TPolylineCurve::Serialize

Source/Runtime/Datasmith/CADKernel/Base/Private/Geo/Curves/PolylineCurve.h, строка 58 · function

```
void UE::CADKernel::TPolylineCurve::Serialize(FCADKernelArchive & Ar)
```

AST · строки 58–62

```
60 Вызывает FCurve::Serialize(Ar)
61 Вызывает TPolyline<PointType>::Serialize(Ar)
```

<a id="sym-1273772"></a>

## UE::CADKernel::TPolylineCurve::EvaluateCurvesPoint

Source/Runtime/Datasmith/CADKernel/Base/Private/Geo/Curves/PolylineCurve.h, строка 64 · function

```
void UE::CADKernel::TPolylineCurve::EvaluateCurvesPoint(double InCoordinate,PointCurveType & OutPoint,int32 InDerivativeOrder=0) const
```

Передаёт управление Approximator.ApproximatePoint с аргументами InCoordinate, OutPoint, InDerivativeOrder. Сам вызов записан как отдельная инструкция.

AST · строки 64–67

```
66 Вызывает Approximator.ApproximatePoint(InCoordinate, OutPoint, InDerivativeOrder)
```

<a id="sym-1273773"></a>

## UE::CADKernel::TPolylineCurve::EvaluatePointAt

Source/Runtime/Datasmith/CADKernel/Base/Private/Geo/Curves/PolylineCurve.h, строка 69 · function

```
PointType UE::CADKernel::TPolylineCurve::EvaluatePointAt(double InCoordinate) const
```

Возвращает результат Approximator.ApproximatePoint с аргументами InCoordinate. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 69–72

```
71 Возвращает Approximator.ApproximatePoint(InCoordinate)
```

<a id="sym-1273774"></a>

## UE::CADKernel::TPolylineCurve::EvaluateCurvesPoints

Source/Runtime/Datasmith/CADKernel/Base/Private/Geo/Curves/PolylineCurve.h, строка 74 · function

```
void UE::CADKernel::TPolylineCurve::EvaluateCurvesPoints(const TArray<double> & InCoordinates,TArray<PointCurveType> & OutPoints,int32 InDerivativeOrder=0) const
```

Передаёт управление Approximator.ApproximatePoints с аргументами InCoordinates, OutPoints, InDerivativeOrder. Сам вызов записан как отдельная инструкция.

AST · строки 74–77

```
76 Вызывает Approximator.ApproximatePoints(InCoordinates, OutPoints, InDerivativeOrder)
```

<a id="sym-1273775"></a>

## UE::CADKernel::TPolylineCurve::ComputeSubLength

Source/Runtime/Datasmith/CADKernel/Base/Private/Geo/Curves/PolylineCurve.h, строка 79 · function

```
double UE::CADKernel::TPolylineCurve::ComputeSubLength(const FLinearBoundary & InBoundary) const
```

Возвращает результат Approximator.ComputeLengthOfSubPolyline с аргументами InBoundary. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 79–82

```
81 Возвращает Approximator.ComputeLengthOfSubPolyline(InBoundary)
```

<a id="sym-1273776"></a>

## UE::CADKernel::TPolylineCurve::GetPolylinePoints

Source/Runtime/Datasmith/CADKernel/Base/Private/Geo/Curves/PolylineCurve.h, строка 84 · function

```
const TArray<PointType> & UE::CADKernel::TPolylineCurve::GetPolylinePoints() const
```

Границы Ctags · строки 84–87

```
86 Возвращает this->Points
```

<a id="sym-1273777"></a>

## UE::CADKernel::TPolylineCurve::GetPolylineParameters

Source/Runtime/Datasmith/CADKernel/Base/Private/Geo/Curves/PolylineCurve.h, строка 89 · function

```
const TArray<double> & UE::CADKernel::TPolylineCurve::GetPolylineParameters() const
```

Границы Ctags · строки 89–92

```
91 Возвращает this->Coordinates
```

<a id="sym-1273778"></a>

## UE::CADKernel::TPolylineCurve::FindNotDerivableCoordinates

Source/Runtime/Datasmith/CADKernel/Base/Private/Geo/Curves/PolylineCurve.h, строка 94 · function

```
void UE::CADKernel::TPolylineCurve::FindNotDerivableCoordinates(const FLinearBoundary & InBoundary,int32 DerivativeOrder,TArray<double> & OutNotDerivableCoordinates) const
```

AST · строки 94–108

```
96 Объявляет — const int32 CoordinateCount = this->Coordinates.Num();
97 Если (CoordinateCount > 2)
99   Вызывает OutNotDerivableCoordinates.Reserve(CoordinateCount - 2)
100   Объявляет — int32 Index = 1;
101   Цикл — for (; Index < CoordinateCount - 1 && this->Coordinates[Index] <= InBoundary.GetMin(); ++Index)
101     Операция — ;
103   Цикл — for (; Index < CoordinateCount - 1 && this->Coordinates[Index] <= InBoundary.GetMax(); ++Index)
105     Вызывает OutNotDerivableCoordinates.Emplace(this->Coordinates[Index])
```

<a id="sym-1273779"></a>

## UE::CADKernel::TPolylineCurve::SetPoints

Source/Runtime/Datasmith/CADKernel/Base/Private/Geo/Curves/PolylineCurve.h, строка 110 · function

```
void UE::CADKernel::TPolylineCurve::SetPoints(const TArray<PointType> & InPoints)
```

AST · строки 110–114

```
112 Записывает в this->Points значение InPoints
113 Вызывает GlobalLength.Empty()
```

<a id="sym-1273780"></a>

## UE::CADKernel::TPolylineCurve::ApplyMatrixImpl

Source/Runtime/Datasmith/CADKernel/Base/Private/Geo/Curves/PolylineCurve.h, строка 117 · function

```
TSharedPtr<FEntityGeom> UE::CADKernel::TPolylineCurve::ApplyMatrixImpl(const FMatrixH & InMatrix) const
```

AST · строки 117–128

```
119 Объявляет — TArray<PointType> NewPoints;
120 Вызывает NewPoints.Reserve(this->Points.Num())
122 Перебор — for (PointType Point : this->Points)
124   Вызывает NewPoints.Emplace(InMatrix.Multiply(Point))
127 Возвращает FEntity::MakeShared<PolylineType>(NewPoints, this->Coordinates)
```

<a id="sym-1273781"></a>

## UE::CADKernel::TPolylineCurve::Offset

Source/Runtime/Datasmith/CADKernel/Base/Private/Geo/Curves/PolylineCurve.h, строка 130 · function

```
void UE::CADKernel::TPolylineCurve::Offset(const FVector & OffsetDirection)
```

AST · строки 130–136

```
132 Перебор — for (PointType& Pole : this->Points)
134   Обновляет Pole операцией += с PointType(OffsetDirection)
```

<a id="sym-1273782"></a>

## UE::CADKernel::TPolylineCurve::ExtendTo

Source/Runtime/Datasmith/CADKernel/Base/Private/Geo/Curves/PolylineCurve.h, строка 138 · function

```
void UE::CADKernel::TPolylineCurve::ExtendTo(const FVector & DesiredPoint)
```

AST · строки 138–141

```
140 Вызывает PolylineTools::ExtendTo(this->Points, (PointType)DesiredPoint)
```

<a id="sym-1273783"></a>

## UE::CADKernel::FPolylineCurve::FPolylineCurve

Source/Runtime/Datasmith/CADKernel/Base/Private/Geo/Curves/PolylineCurve.h, строка 149 · function

```
UE::CADKernel::FPolylineCurve::FPolylineCurve(const TArray<FVector> & InPoints,const TArray<double> & InCoordinates)
```

AST · строки 149–152

```
150 Инициализирует — : TPolylineCurve<FVector, FCurvePoint>(InPoints, InCoordinates, 3)
151 Пустое тело функции.
```

<a id="sym-1273784"></a>

## UE::CADKernel::FPolylineCurve::FPolylineCurve

Source/Runtime/Datasmith/CADKernel/Base/Private/Geo/Curves/PolylineCurve.h, строка 154 · function

```
UE::CADKernel::FPolylineCurve::FPolylineCurve(const TArray<FVector> & InPoints)
```

AST · строки 154–157

```
155 Инициализирует — : TPolylineCurve<FVector, FCurvePoint>(InPoints, 3)
156 Пустое тело функции.
```

<a id="sym-1273785"></a>

## UE::CADKernel::FPolylineCurve::FPolylineCurve

Source/Runtime/Datasmith/CADKernel/Base/Private/Geo/Curves/PolylineCurve.h, строка 159 · prototype

```
UE::CADKernel::FPolylineCurve::FPolylineCurve()
```

Явное объявление · строки 159–159

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-1273786"></a>

## UE::CADKernel::FPolylineCurve::GetCurveType

Source/Runtime/Datasmith/CADKernel/Base/Private/Geo/Curves/PolylineCurve.h, строка 163 · function

```
ECurve UE::CADKernel::FPolylineCurve::GetCurveType() const
```

AST · строки 163–166

```
165 Возвращает ECurve::Polyline3D
```

<a id="sym-1273787"></a>

## UE::CADKernel::FPolylineCurve::ApplyMatrix

Source/Runtime/Datasmith/CADKernel/Base/Private/Geo/Curves/PolylineCurve.h, строка 168 · function

```
TSharedPtr<FEntityGeom> UE::CADKernel::FPolylineCurve::ApplyMatrix(const FMatrixH & InMatrix) const
```

AST · строки 168–171

```
170 Возвращает ApplyMatrixImpl<FPolylineCurve>(InMatrix)
```

<a id="sym-1273788"></a>

## UE::CADKernel::FPolylineCurve::EvaluatePoint

Source/Runtime/Datasmith/CADKernel/Base/Private/Geo/Curves/PolylineCurve.h, строка 173 · function

```
FVector UE::CADKernel::FPolylineCurve::EvaluatePoint(double InCoordinate) const
```

Возвращает результат EvaluatePointAt с аргументами InCoordinate. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 173–176

```
175 Возвращает EvaluatePointAt(InCoordinate)
```

<a id="sym-1273789"></a>

## UE::CADKernel::FPolylineCurve::GetInfo

Source/Runtime/Datasmith/CADKernel/Base/Private/Geo/Curves/PolylineCurve.h, строка 179 · prototype

```
FInfoEntity & UE::CADKernel::FPolylineCurve::GetInfo(FInfoEntity & Info) const
```

[Разбор связанной реализации](symbols-1274.md#sym-1273685)

<a id="sym-1273790"></a>

## UE::CADKernel::FPolyline2DCurve::FPolyline2DCurve

Source/Runtime/Datasmith/CADKernel/Base/Private/Geo/Curves/PolylineCurve.h, строка 189 · function

```
UE::CADKernel::FPolyline2DCurve::FPolyline2DCurve(const TArray<FVector2d> & InPoints,const TArray<double> & InCoordinates)
```

AST · строки 189–192

```
190 Инициализирует — : TPolylineCurve<FVector2d, FCurvePoint2D>(InPoints, InCoordinates, 2)
191 Пустое тело функции.
```

<a id="sym-1273791"></a>

## UE::CADKernel::FPolyline2DCurve::FPolyline2DCurve

Source/Runtime/Datasmith/CADKernel/Base/Private/Geo/Curves/PolylineCurve.h, строка 194 · function

```
UE::CADKernel::FPolyline2DCurve::FPolyline2DCurve(const TArray<FVector2d> & InPoints)
```

AST · строки 194–197

```
195 Инициализирует — : TPolylineCurve<FVector2d, FCurvePoint2D>(InPoints, 2)
196 Пустое тело функции.
```

<a id="sym-1273792"></a>

## UE::CADKernel::FPolyline2DCurve::FPolyline2DCurve

Source/Runtime/Datasmith/CADKernel/Base/Private/Geo/Curves/PolylineCurve.h, строка 199 · prototype

```
UE::CADKernel::FPolyline2DCurve::FPolyline2DCurve()
```

Явное объявление · строки 199–199

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-1273793"></a>

## UE::CADKernel::FPolyline2DCurve::GetCurveType

Source/Runtime/Datasmith/CADKernel/Base/Private/Geo/Curves/PolylineCurve.h, строка 203 · function

```
ECurve UE::CADKernel::FPolyline2DCurve::GetCurveType() const
```

AST · строки 203–206

```
205 Возвращает ECurve::Polyline2D
```

<a id="sym-1273794"></a>

## UE::CADKernel::FPolyline2DCurve::ApplyMatrix

Source/Runtime/Datasmith/CADKernel/Base/Private/Geo/Curves/PolylineCurve.h, строка 208 · function

```
TSharedPtr<FEntityGeom> UE::CADKernel::FPolyline2DCurve::ApplyMatrix(const FMatrixH & InMatrix) const
```

AST · строки 208–211

```
210 Возвращает ApplyMatrixImpl<FPolyline2DCurve>(InMatrix)
```

<a id="sym-1273795"></a>

## UE::CADKernel::FPolyline2DCurve::Evaluate2DPoint

Source/Runtime/Datasmith/CADKernel/Base/Private/Geo/Curves/PolylineCurve.h, строка 213 · function

```
void UE::CADKernel::FPolyline2DCurve::Evaluate2DPoint(double InCoordinate,FCurvePoint2D & OutPoint,int32 InDerivativeOrder=0) const
```

Передаёт управление EvaluateCurvesPoint с аргументами InCoordinate, OutPoint, InDerivativeOrder. Сам вызов записан как отдельная инструкция.

AST · строки 213–216

```
215 Вызывает EvaluateCurvesPoint(InCoordinate, OutPoint, InDerivativeOrder)
```

<a id="sym-1273796"></a>

## UE::CADKernel::FPolyline2DCurve::Evaluate2DPoint

Source/Runtime/Datasmith/CADKernel/Base/Private/Geo/Curves/PolylineCurve.h, строка 218 · function

```
FVector2d UE::CADKernel::FPolyline2DCurve::Evaluate2DPoint(double InCoordinate) const
```

Возвращает результат EvaluatePointAt с аргументами InCoordinate. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 218–221

```
220 Возвращает EvaluatePointAt(InCoordinate)
```

<a id="sym-1273797"></a>

## UE::CADKernel::FPolyline2DCurve::Evaluate2DPoints

Source/Runtime/Datasmith/CADKernel/Base/Private/Geo/Curves/PolylineCurve.h, строка 223 · function

```
void UE::CADKernel::FPolyline2DCurve::Evaluate2DPoints(const TArray<double> & InCoordinates,TArray<FCurvePoint2D> & OutPoints,int32 InDerivativeOrder=0) const
```

Передаёт управление EvaluateCurvesPoints с аргументами InCoordinates, OutPoints, InDerivativeOrder. Сам вызов записан как отдельная инструкция.

AST · строки 223–226

```
225 Вызывает EvaluateCurvesPoints(InCoordinates, OutPoints, InDerivativeOrder)
```

<a id="sym-1273798"></a>

## UE::CADKernel::FPolyline2DCurve::GetInfo

Source/Runtime/Datasmith/CADKernel/Base/Private/Geo/Curves/PolylineCurve.h, строка 229 · prototype

```
FInfoEntity & UE::CADKernel::FPolyline2DCurve::GetInfo(FInfoEntity & Info) const
```

[Разбор связанной реализации](symbols-1274.md#sym-1273684)

<a id="sym-1273799"></a>

## UE::CADKernel::FRestrictionCurve::ExtendTo

Source/Runtime/Datasmith/CADKernel/Base/Private/Geo/Curves/RestrictionCurve.cpp, строка 8 · function

```
void UE::CADKernel::FRestrictionCurve::ExtendTo(const FVector2d & Point)
```

AST · строки 8–12

```
10 Вызывает Curve2D->ExtendTo(Point)
11 Вызывает EvaluateSurfacicPolyline(Polyline)
```

<a id="sym-1273800"></a>

## UE::CADKernel::FRestrictionCurve::Offset2D

Source/Runtime/Datasmith/CADKernel/Base/Private/Geo/Curves/RestrictionCurve.cpp, строка 14 · function

```
void UE::CADKernel::FRestrictionCurve::Offset2D(const FVector2d & Offset)
```

AST · строки 14–18

```
16 Вызывает Curve2D->Offset(FVector(Offset, 0.))
17 Вызывает EvaluateSurfacicPolyline(Polyline)
```

<a id="sym-1273801"></a>

## UE::CADKernel::FRestrictionCurve::GetInfo

Source/Runtime/Datasmith/CADKernel/Base/Private/Geo/Curves/RestrictionCurve.cpp, строка 22 · function

```
FInfoEntity & UE::CADKernel::FRestrictionCurve::GetInfo(FInfoEntity & Info) const
```

Границы Ctags · строки 22–27

```
24 Возвращает FSurfacicCurve::GetInfo(Info) .Add(TEXT("2D polyline"), Polyline.Points2D) .Add(TEXT("3D polyline"), Polyline.Points3D)
```

<a id="sym-1273802"></a>

## UE::CADKernel::FSegmentCurve::ApplyMatrix

Source/Runtime/Datasmith/CADKernel/Base/Private/Geo/Curves/SegmentCurve.cpp, строка 8 · function

```
TSharedPtr<FEntityGeom> UE::CADKernel::FSegmentCurve::ApplyMatrix(const FMatrixH & InMatrix) const
```

AST · строки 8–14

```
10 Объявляет — FVector TransformedStartPoint = InMatrix.Multiply(StartPoint);
11 Объявляет — FVector TransformedEndPoint = InMatrix.Multiply(EndPoint);
13 Возвращает FEntity::MakeShared<FSegmentCurve>(TransformedStartPoint, TransformedEndPoint, Dimension)
```

<a id="sym-1273803"></a>

## UE::CADKernel::FSegmentCurve::Offset

Source/Runtime/Datasmith/CADKernel/Base/Private/Geo/Curves/SegmentCurve.cpp, строка 16 · function

```
void UE::CADKernel::FSegmentCurve::Offset(const FVector & OffsetDirection)
```

AST · строки 16–20

```
18 Обновляет StartPoint операцией += с OffsetDirection
19 Обновляет EndPoint операцией += с OffsetDirection
```

<a id="sym-1273804"></a>

## UE::CADKernel::FSegmentCurve::GetInfo

Source/Runtime/Datasmith/CADKernel/Base/Private/Geo/Curves/SegmentCurve.cpp, строка 23 · function

```
FInfoEntity & UE::CADKernel::FSegmentCurve::GetInfo(FInfoEntity & Info) const
```

Границы Ctags · строки 23–26

```
25 Возвращает FCurve::GetInfo(Info).Add(TEXT("StartPoint"), StartPoint).Add(TEXT("pt2"), EndPoint)
```

<a id="sym-1273805"></a>

## UE::CADKernel::FSegmentCurve::FSegmentCurve

Source/Runtime/Datasmith/CADKernel/Base/Private/Geo/Curves/SegmentCurve.h, строка 18 · function

```
UE::CADKernel::FSegmentCurve::FSegmentCurve(const FVector & InStartPoint,const FVector & InEndPoint,int8 InDimension=3)
```

AST · строки 18–23

```
19 Инициализирует — : FCurve(InDimension) , StartPoint(InStartPoint) , EndPoint(InEndPoint)
22 Пустое тело функции.
```

<a id="sym-1273806"></a>

## UE::CADKernel::FSegmentCurve::FSegmentCurve

Source/Runtime/Datasmith/CADKernel/Base/Private/Geo/Curves/SegmentCurve.h, строка 25 · function

```
UE::CADKernel::FSegmentCurve::FSegmentCurve(const FVector2d & InStartPoint,const FVector2d & InEndPoint,int8 InDimension=3)
```

AST · строки 25–30

```
26 Инициализирует — : FCurve(InDimension) , StartPoint(InStartPoint, 0.) , EndPoint(InEndPoint, 0.)
29 Пустое тело функции.
```

<a id="sym-1273807"></a>

## UE::CADKernel::FSegmentCurve::FSegmentCurve

Source/Runtime/Datasmith/CADKernel/Base/Private/Geo/Curves/SegmentCurve.h, строка 32 · prototype

```
UE::CADKernel::FSegmentCurve::FSegmentCurve()
```

Явное объявление · строки 32–32

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-1273808"></a>

## UE::CADKernel::FSegmentCurve::Serialize

Source/Runtime/Datasmith/CADKernel/Base/Private/Geo/Curves/SegmentCurve.h, строка 36 · function

```
void UE::CADKernel::FSegmentCurve::Serialize(FCADKernelArchive & Ar)
```

AST · строки 36–41

```
38 Вызывает FCurve::Serialize(Ar)
39 Операция — Ar << StartPoint
40 Операция — Ar << EndPoint
```

<a id="sym-1273809"></a>

## UE::CADKernel::FSegmentCurve::GetInfo

Source/Runtime/Datasmith/CADKernel/Base/Private/Geo/Curves/SegmentCurve.h, строка 44 · prototype

```
FInfoEntity & UE::CADKernel::FSegmentCurve::GetInfo(FInfoEntity &) const
```

[Разбор связанной реализации](symbols-1274.md#sym-1273804)

<a id="sym-1273810"></a>

## UE::CADKernel::FSegmentCurve::GetCurveType

Source/Runtime/Datasmith/CADKernel/Base/Private/Geo/Curves/SegmentCurve.h, строка 47 · function

```
ECurve UE::CADKernel::FSegmentCurve::GetCurveType() const
```

AST · строки 47–50

```
49 Возвращает ECurve::Segment
```

<a id="sym-1273811"></a>

## UE::CADKernel::FSegmentCurve::ApplyMatrix

Source/Runtime/Datasmith/CADKernel/Base/Private/Geo/Curves/SegmentCurve.h, строка 52 · prototype

```
TSharedPtr<FEntityGeom> UE::CADKernel::FSegmentCurve::ApplyMatrix(const FMatrixH & InMatrix) const
```

[Разбор связанной реализации](symbols-1274.md#sym-1273802)

<a id="sym-1273812"></a>

## UE::CADKernel::FSegmentCurve::Offset

Source/Runtime/Datasmith/CADKernel/Base/Private/Geo/Curves/SegmentCurve.h, строка 53 · prototype

```
void UE::CADKernel::FSegmentCurve::Offset(const FVector & OffsetDirection)
```

[Разбор связанной реализации](symbols-1274.md#sym-1273803)

<a id="sym-1273813"></a>

## UE::CADKernel::FSegmentCurve::EvaluatePoint

Source/Runtime/Datasmith/CADKernel/Base/Private/Geo/Curves/SegmentCurve.h, строка 55 · function

```
void UE::CADKernel::FSegmentCurve::EvaluatePoint(double Coordinate,FCurvePoint & OutPoint,int32 DerivativeOrder=0) const
```

AST · строки 55–59

```
57 Вызывает ensureCADKernel(Dimension == 3)
58 Вызывает Evaluate<FCurvePoint, FVector>(Coordinate, OutPoint, DerivativeOrder)
```

<a id="sym-1273814"></a>

## UE::CADKernel::FSegmentCurve::Evaluate2DPoint

Source/Runtime/Datasmith/CADKernel/Base/Private/Geo/Curves/SegmentCurve.h, строка 61 · function

```
void UE::CADKernel::FSegmentCurve::Evaluate2DPoint(double Coordinate,FCurvePoint2D & OutPoint,int32 DerivativeOrder=0) const
```

AST · строки 61–65

```
63 Вызывает ensureCADKernel(Dimension == 2)
64 Вызывает Evaluate<FCurvePoint2D, FVector2d>(Coordinate, OutPoint, DerivativeOrder)
```

<a id="sym-1273815"></a>

## UE::CADKernel::FSegmentCurve::GetStartPoint

Source/Runtime/Datasmith/CADKernel/Base/Private/Geo/Curves/SegmentCurve.h, строка 67 · function

```
const FVector & UE::CADKernel::FSegmentCurve::GetStartPoint() const
```

Границы Ctags · строки 67–70

```
69 Возвращает StartPoint
```

<a id="sym-1273816"></a>

## UE::CADKernel::FSegmentCurve::GetEndPoint

Source/Runtime/Datasmith/CADKernel/Base/Private/Geo/Curves/SegmentCurve.h, строка 72 · function

```
const FVector & UE::CADKernel::FSegmentCurve::GetEndPoint() const
```

Границы Ctags · строки 72–75

```
74 Возвращает EndPoint
```

<a id="sym-1273817"></a>

## UE::CADKernel::FSegmentCurve::ExtendTo

Source/Runtime/Datasmith/CADKernel/Base/Private/Geo/Curves/SegmentCurve.h, строка 77 · function

```
void UE::CADKernel::FSegmentCurve::ExtendTo(const FVector & DesiredPosition)
```

AST · строки 77–89

```
79 Объявляет — double DistanceToStartPoint = FVector::DistSquared(DesiredPosition, StartPoint);
80 Объявляет — double DistanceToEndPoint = FVector::DistSquared(DesiredPosition, EndPoint);
81 Если (DistanceToEndPoint < DistanceToStartPoint)
83   Записывает в EndPoint значение DesiredPosition
85 Иначе
87   Записывает в StartPoint значение DesiredPosition
```

<a id="sym-1273818"></a>

## UE::CADKernel::FSegmentCurve::GetTangent

Source/Runtime/Datasmith/CADKernel/Base/Private/Geo/Curves/SegmentCurve.h, строка 92 · function

```
void UE::CADKernel::FSegmentCurve::GetTangent(FVector & Tangent) const
```

AST · строки 92–95

```
94 Записывает в Tangent значение EndPoint - StartPoint
```

<a id="sym-1273819"></a>

## UE::CADKernel::FSegmentCurve::GetTangent

Source/Runtime/Datasmith/CADKernel/Base/Private/Geo/Curves/SegmentCurve.h, строка 97 · function

```
void UE::CADKernel::FSegmentCurve::GetTangent(FVector2d & Tangent) const
```

AST · строки 97–100

```
99 Записывает в Tangent значение FVector2d(EndPoint.X - StartPoint.X, EndPoint.Y - StartPoint.Y)
```

<a id="sym-1273820"></a>

## UE::CADKernel::FSegmentCurve::Evaluate

Source/Runtime/Datasmith/CADKernel/Base/Private/Geo/Curves/SegmentCurve.h, строка 103 · function

```
void UE::CADKernel::FSegmentCurve::Evaluate(double Coordinate,CurvePointType & OutPoint,int32 DerivativeOrder) const
```

AST · строки 103–116

```
105 Записывает в OutPoint.DerivativeOrder значение DerivativeOrder
107 Объявляет — PointType Tangent;
108 Вызывает GetTangent(Tangent)
110 Записывает в OutPoint.Point значение Tangent * Coordinate + PointType(StartPoint)
112 Если (DerivativeOrder > 0)
114   Записывает в OutPoint.Gradient значение MoveTemp(Tangent)
```

<a id="sym-1273821"></a>

## UE::CADKernel::FSplineCurve::ApplyMatrix

Source/Runtime/Datasmith/CADKernel/Base/Private/Geo/Curves/SplineCurve.cpp, строка 11 · function

```
TSharedPtr<FEntityGeom> UE::CADKernel::FSplineCurve::ApplyMatrix(const FMatrixH & InMatrix) const
```

AST · строки 11–23

```
13 Вызывает ensureCADKernel(false)
22 Возвращает FEntity::MakeShared<FSplineCurve>(/*TransformedPoles*/)
```

<a id="sym-1273822"></a>

## UE::CADKernel::FSplineCurve::Offset

Source/Runtime/Datasmith/CADKernel/Base/Private/Geo/Curves/SplineCurve.cpp, строка 25 · function

```
void UE::CADKernel::FSplineCurve::Offset(const FVector & OffsetDirection)
```

Передаёт управление ensureCADKernel с аргументами false. Сам вызов записан как отдельная инструкция.

AST · строки 25–32

```
27 Вызывает ensureCADKernel(false)
```

<a id="sym-1273823"></a>

## UE::CADKernel::FSplineCurve::GetInfo

Source/Runtime/Datasmith/CADKernel/Base/Private/Geo/Curves/SplineCurve.cpp, строка 35 · function

```
FInfoEntity & UE::CADKernel::FSplineCurve::GetInfo(FInfoEntity & Info) const
```

Возвращает результат FCurve::GetInfo с аргументами Info. Возвращаемый тип обёртки определяет возможное преобразование результата.

Границы Ctags · строки 35–40

```
37 Возвращает FCurve::GetInfo(Info)
```

<a id="sym-1273824"></a>

## UE::CADKernel::FSplineCurve::ExtendTo

Source/Runtime/Datasmith/CADKernel/Base/Private/Geo/Curves/SplineCurve.cpp, строка 43 · function

```
void UE::CADKernel::FSplineCurve::ExtendTo(const FVector & Point)
```

Передаёт управление ensureCADKernel с аргументами false. Сам вызов записан как отдельная инструкция.

AST · строки 43–47

```
45 Вызывает ensureCADKernel(false)
```

<a id="sym-1273825"></a>

## UE::CADKernel::FSplineCurve::SetSplinePoints

Source/Runtime/Datasmith/CADKernel/Base/Private/Geo/Curves/SplineCurve.cpp, строка 49 · function

```
void UE::CADKernel::FSplineCurve::SetSplinePoints(const TArray<FVector> & Points)
```

AST · строки 49–67

```
51 Объявляет — const int32 NumPoints = Points.Num();
52 Вызывает Position.Points.Reset(NumPoints)
56 Объявляет — double InputKey = 0.0;
57 Перебор — for (const FVector& Point : Points)
59   Вызывает Position.Points.Emplace(InputKey, Point, FVector::ZeroVector, FVector::ZeroVector, CIM_CurveAuto)
60   Обновляет InputKey операцией += с 1.0
63 Вызывает UpdateSpline()
65 Вызывает Boundary.SetMin(0.)
66 Вызывает Boundary.SetMax(InputKey)
```

<a id="sym-1273826"></a>

## UE::CADKernel::FSplineCurve::SetSplinePoints

Source/Runtime/Datasmith/CADKernel/Base/Private/Geo/Curves/SplineCurve.cpp, строка 69 · function

```
void UE::CADKernel::FSplineCurve::SetSplinePoints(const TArray<FVector> & Points,const TArray<FVector> & Tangents)
```

AST · строки 69–86

```
71 Объявляет — const int32 NumPoints = Points.Num();
72 Вызывает ensureCADKernel(Tangents.Num() == NumPoints)
74 Вызывает Position.Points.Reset(NumPoints)
76 Объявляет — double InputKey = 0.0;
77 Цикл — for (int32 Index = 0; Index < Points.Num(); ++Index)
79   Вызывает Position.Points.Emplace(InputKey, Points[Index], Tangents[Index], Tangents[Index], CIM_CurveAuto)
80   Обновляет InputKey операцией += с 1.0
84 Вызывает Boundary.SetMin(0.)
85 Вызывает Boundary.SetMax(InputKey)
```

<a id="sym-1273827"></a>

## UE::CADKernel::FSplineCurve::SetSplinePoints

Source/Runtime/Datasmith/CADKernel/Base/Private/Geo/Curves/SplineCurve.cpp, строка 88 · function

```
void UE::CADKernel::FSplineCurve::SetSplinePoints(const TArray<FVector> & Points,const TArray<FVector> & ArriveTangents,const TArray<FVector> & LeaveTangents)
```

AST · строки 88–104

```
90 Объявляет — const int32 NumPoints = Points.Num();
91 Вызывает Position.Points.Reset(NumPoints)
92 Вызывает ensureCADKernel(false)
94 Объявляет — double InputKey = 0.0;
95 Цикл — for (int32 Index = 0; Index < Points.Num(); ++Index)
98   Обновляет InputKey операцией += с 1.0
100 Вызывает UpdateSpline()
102 Вызывает Boundary.SetMin(0.)
103 Вызывает Boundary.SetMax(InputKey)
```

<a id="sym-1273828"></a>

## UE::CADKernel::FSplineCurve::UpdateSpline

Source/Runtime/Datasmith/CADKernel/Base/Private/Geo/Curves/SplineCurve.cpp, строка 108 · function

```
void UE::CADKernel::FSplineCurve::UpdateSpline(bool bInClosedLoop,bool bStationaryEndpoints,int32 ReparamStepsPerSegment)
```

AST · строки 108–159

```
110 Объявляет — const int32 NumPoints = Position.Points.Num();
114 Цикл — for (int32 Index = 1; Index < NumPoints; Index++)
116   Вызывает ensureAlways(Position.Points[Index - 1].InVal < Position.Points[Index].InVal)
120 Если (bInClosedLoop)
122   Объявляет — const double LastKey = Position.Points.Num() > 0 ? Position.Points.Last().InVal : 0.0;
123   Объявляет — const double LoopKey = /*bLoopPositionOverride ? LoopPosition :*/ LastKey + 1.0;
124   Вызывает Position.SetLoopKey(LoopKey)
128 Иначе
130   Вызывает Position.ClearLoopKey()
136 Вызывает Position.AutoSetTangents(0.0, bStationaryEndpoints)
141 Объявляет — const int32 NumSegments = bInClosedLoop ? NumPoints : FMath::Max(0, NumPoints - 1);
144 Вызывает ReparamTable.Points.Reset(NumSegments * ReparamStepsPerSegment + 1)
145 Объявляет — double AccumulatedLength = 0.0f;
146 Цикл — for (int32 SegmentIndex = 0; SegmentIndex < NumSegments; ++SegmentIndex)
148   Цикл — for (int32 Step = 0; Step < ReparamStepsPerSegment; ++Step)
150     Объявляет — const double Param = static_cast<double>(Step) / ReparamStepsPerSegment;
151     Объявляет — const double SegmentLength = (Step == 0) ? 0.0 : GetSegmentLength(SegmentIndex, Param, bInClosedLoop);
153     Вызывает ReparamTable.Points.Emplace(SegmentLength + AccumulatedLength, SegmentIndex + Param, 0.0, 0.0, CIM_Linear)
155   Обновляет AccumulatedLength операцией += с GetSegmentLength(SegmentIndex, 1.0, bInClosedLoop)
158 Вызывает ReparamTable.Points.Emplace(AccumulatedLength, static_cast<double>(NumSegments), 0.0, 0.0, CIM_Linear)
```

<a id="sym-1273829"></a>

## UE::CADKernel::FSplineCurve::GetLocationAtSplineInputKey

Source/Runtime/Datasmith/CADKernel/Base/Private/Geo/Curves/SplineCurve.cpp, строка 161 · function

```
FVector UE::CADKernel::FSplineCurve::GetLocationAtSplineInputKey(double Coordinate) const
```

AST · строки 161–164

```
163 Возвращает Position.Eval((float)Coordinate, FVector::ZeroVector)
```

<a id="sym-1273830"></a>

## UE::CADKernel::FSplineCurve::GetTangentAtSplineInputKey

Source/Runtime/Datasmith/CADKernel/Base/Private/Geo/Curves/SplineCurve.cpp, строка 166 · function

```
FVector UE::CADKernel::FSplineCurve::GetTangentAtSplineInputKey(double Coordinate) const
```

AST · строки 166–169

```
168 Возвращает Position.EvalDerivative((float)Coordinate, FVector::ZeroVector)
```

<a id="sym-1273831"></a>

## UE::CADKernel::FSplineCurve::GetDirectionAtSplineInputKey

Source/Runtime/Datasmith/CADKernel/Base/Private/Geo/Curves/SplineCurve.cpp, строка 171 · function

```
FVector UE::CADKernel::FSplineCurve::GetDirectionAtSplineInputKey(double Coordinate) const
```

AST · строки 171–174

```
173 Возвращает Position.EvalDerivative(Coordinate, FVector::ZeroVector).GetSafeNormal()
```

<a id="sym-1273832"></a>

## UE::CADKernel::FSplineCurve::EvaluatePoint

Source/Runtime/Datasmith/CADKernel/Base/Private/Geo/Curves/SplineCurve.cpp, строка 176 · function

```
void UE::CADKernel::FSplineCurve::EvaluatePoint(double Coordinate,FCurvePoint & OutPoint,int32 DerivativeOrder) const
```

AST · строки 176–185

```
180 Записывает в OutPoint.Point значение GetLocationAtSplineInputKey(Coordinate)
181 Если (DerivativeOrder > 0)
183   Записывает в OutPoint.Gradient значение GetTangentAtSplineInputKey(Coordinate)
```

<a id="sym-1273833"></a>

## UE::CADKernel::FSplineCurve::GetSplineLength

Source/Runtime/Datasmith/CADKernel/Base/Private/Geo/Curves/SplineCurve.cpp, строка 187 · function

```
double UE::CADKernel::FSplineCurve::GetSplineLength() const
```

AST · строки 187–195

```
189 Объявляет — const int32 NumPoints = ReparamTable.Points.Num();
190 Если (NumPoints > 0)
192   Возвращает ReparamTable.Points.Last().InVal
194 Возвращает 0.0f
```

<a id="sym-1273834"></a>

## UE::CADKernel::FSplineCurve::GetSegmentLength

Source/Runtime/Datasmith/CADKernel/Base/Private/Geo/Curves/SplineCurve.cpp, строка 197 · function

```
double UE::CADKernel::FSplineCurve::GetSegmentLength(const int32 Index,const double Param,bool bInClosedLoop) const
```

AST · строки 197–263

```
199 Объявляет — const int32 NumPoints = Position.Points.Num();
200 Объявляет — const int32 LastPoint = NumPoints - 1;
202 Вызывает check(Index >= 0 && ((bInClosedLoop && Index < NumPoints) || (!bInClosedLoop && Index < LastPoint)))
203 Вызывает check(Param >= 0.0 && Param <= 1.0)
211 Операция — struct FLegendreGaussCoefficient { double Abscissa; double Weight; }
217 Объявляет — static const FLegendreGaussCoefficient LegendreGaussCoefficients[] = { { 0.0f, 0.5688889f }, { -0.5384693f, 0.47862867f }, { 0.5384693f, 0.47862867f }, { -0.90617985f, 0.23692688f }, { 0.90617985f, 0.23692688f } };
226 Объявляет — const auto& StartPoint = Position.Points[Index];
227 Объявляет — const auto& EndPoint = Position.Points[Index == LastPoint ? 0 : Index + 1];
229 Объявляет — const auto& P0 = StartPoint.OutVal;
230 Объявляет — const auto& T0 = StartPoint.LeaveTangent;
231 Объявляет — const auto& P1 = EndPoint.OutVal;
232 Объявляет — const auto& T1 = EndPoint.ArriveTangent;
235 Если (StartPoint.InterpMode == CIM_Linear)
237   Возвращает (P1 - P0).Length() * Param
239 Иначе
239   Если (StartPoint.InterpMode == CIM_Constant)
242     Возвращает Param == 1. ? (P1 - P0).Length() : 0.0
246 Объявляет — const FVector Coeff1 = ((P0 - P1) * 2.0 + T0 + T1) * 3.0;
247 Объявляет — const FVector Coeff2 = (P1 - P0) * 6.0 - T0 * 4.0f - T1 * 2.0;
248 Объявляет — const FVector Coeff3 = T0;
250 Объявляет — const double HalfParam = Param * 0.5;
252 Объявляет — double Length = 0.0;
253 Перебор — for (const auto& LegendreGaussCoefficient : LegendreGaussCoefficients)
256   Объявляет — const double Alpha = HalfParam * (1.0 + LegendreGaussCoefficient.Abscissa);
257   Объявляет — const FVector Derivative = ((Coeff1 * Alpha + Coeff2) * Alpha + Coeff3);
258   Обновляет Length операцией += с Derivative.Length() * LegendreGaussCoefficient.Weight
260 Обновляет Length операцией *= с HalfParam
262 Возвращает Length
```

<a id="sym-1273835"></a>

## UE::CADKernel::FSplineCurve::FSplineCurve

Source/Runtime/Datasmith/CADKernel/Base/Private/Geo/Curves/SplineCurve.h, строка 41 · function

```
UE::CADKernel::FSplineCurve::FSplineCurve(const TArray<FVector> & InPoles)
```

Передаёт управление SetSplinePoints с аргументами InPoles. Сам вызов записан как отдельная инструкция.

AST · строки 41–44

```
43 Вызывает SetSplinePoints(InPoles)
```

<a id="sym-1273836"></a>

## UE::CADKernel::FSplineCurve::FSplineCurve

Source/Runtime/Datasmith/CADKernel/Base/Private/Geo/Curves/SplineCurve.h, строка 46 · function

```
UE::CADKernel::FSplineCurve::FSplineCurve(const TArray<FVector> & InPoles,const TArray<FVector> & InTangents)
```

Передаёт управление SetSplinePoints с аргументами InPoles, InTangents. Сам вызов записан как отдельная инструкция.

AST · строки 46–49

```
48 Вызывает SetSplinePoints(InPoles, InTangents)
```

<a id="sym-1273837"></a>

## UE::CADKernel::FSplineCurve::FSplineCurve

Source/Runtime/Datasmith/CADKernel/Base/Private/Geo/Curves/SplineCurve.h, строка 51 · function

```
UE::CADKernel::FSplineCurve::FSplineCurve(const TArray<FVector> & InPoles,const TArray<FVector> & InArriveTangents,const TArray<FVector> & InLeaveTangents)
```

Передаёт управление SetSplinePoints с аргументами InPoles, InArriveTangents, InLeaveTangents. Сам вызов записан как отдельная инструкция.

AST · строки 51–54

```
53 Вызывает SetSplinePoints(InPoles, InArriveTangents, InLeaveTangents)
```

<a id="sym-1273838"></a>

## UE::CADKernel::FSplineCurve::FSplineCurve

Source/Runtime/Datasmith/CADKernel/Base/Private/Geo/Curves/SplineCurve.h, строка 56 · prototype

```
UE::CADKernel::FSplineCurve::FSplineCurve()
```

Явное объявление · строки 56–56

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-1273839"></a>

## UE::CADKernel::FSplineCurve::GetLocationAtSplineInputKey

Source/Runtime/Datasmith/CADKernel/Base/Private/Geo/Curves/SplineCurve.h, строка 59 · prototype

```
FVector UE::CADKernel::FSplineCurve::GetLocationAtSplineInputKey(double InCoordinate) const
```

[Разбор связанной реализации](symbols-1274.md#sym-1273829)

Комментарий исходника

```
Get location along spline at the provided input coordinate value
```

<a id="sym-1273840"></a>

## UE::CADKernel::FSplineCurve::GetTangentAtSplineInputKey

Source/Runtime/Datasmith/CADKernel/Base/Private/Geo/Curves/SplineCurve.h, строка 62 · prototype

```
FVector UE::CADKernel::FSplineCurve::GetTangentAtSplineInputKey(double InCoordinate) const
```

[Разбор связанной реализации](symbols-1274.md#sym-1273830)

Комментарий исходника

```
Get tangent along spline at the provided input coordinate value
```

<a id="sym-1273841"></a>

## UE::CADKernel::FSplineCurve::GetDirectionAtSplineInputKey

Source/Runtime/Datasmith/CADKernel/Base/Private/Geo/Curves/SplineCurve.h, строка 65 · prototype

```
FVector UE::CADKernel::FSplineCurve::GetDirectionAtSplineInputKey(double InCoordinate) const
```

[Разбор связанной реализации](symbols-1274.md#sym-1273831)

Комментарий исходника

```
Get unit direction (normalized tangent) along spline at the provided input coordinate value
```

<a id="sym-1273842"></a>

## UE::CADKernel::FSplineCurve::Serialize

Source/Runtime/Datasmith/CADKernel/Base/Private/Geo/Curves/SplineCurve.h, строка 69 · function

```
void UE::CADKernel::FSplineCurve::Serialize(FCADKernelArchive & Ar)
```

AST · строки 69–75

```
71 Вызывает FCurve::Serialize(Ar)
72 Операция — Ar << Position
73 Операция — Ar << ReparamTable
74 Операция — Ar << bClosedLoop
```

<a id="sym-1273843"></a>

## UE::CADKernel::FSplineCurve::GetInfo

Source/Runtime/Datasmith/CADKernel/Base/Private/Geo/Curves/SplineCurve.h, строка 78 · prototype

```
FInfoEntity & UE::CADKernel::FSplineCurve::GetInfo(FInfoEntity &) const
```

[Разбор связанной реализации](symbols-1274.md#sym-1273823)

<a id="sym-1273844"></a>

## UE::CADKernel::FSplineCurve::GetCurveType

Source/Runtime/Datasmith/CADKernel/Base/Private/Geo/Curves/SplineCurve.h, строка 81 · function

```
ECurve UE::CADKernel::FSplineCurve::GetCurveType() const
```

AST · строки 81–84

```
83 Возвращает ECurve::Spline
```

<a id="sym-1273845"></a>

## UE::CADKernel::FSplineCurve::ApplyMatrix

Source/Runtime/Datasmith/CADKernel/Base/Private/Geo/Curves/SplineCurve.h, строка 86 · prototype

```
TSharedPtr<FEntityGeom> UE::CADKernel::FSplineCurve::ApplyMatrix(const FMatrixH & InMatrix) const
```

[Разбор связанной реализации](symbols-1274.md#sym-1273821)

<a id="sym-1273846"></a>

## UE::CADKernel::FSplineCurve::Offset

Source/Runtime/Datasmith/CADKernel/Base/Private/Geo/Curves/SplineCurve.h, строка 87 · prototype

```
void UE::CADKernel::FSplineCurve::Offset(const FVector & OffsetDirection)
```

[Разбор связанной реализации](symbols-1274.md#sym-1273822)

<a id="sym-1273847"></a>

## UE::CADKernel::FSplineCurve::EvaluatePoint

Source/Runtime/Datasmith/CADKernel/Base/Private/Geo/Curves/SplineCurve.h, строка 89 · prototype

```
void UE::CADKernel::FSplineCurve::EvaluatePoint(double Coordinate,FCurvePoint & OutPoint,int32 DerivativeOrder=0) const
```

[Разбор связанной реализации](symbols-1274.md#sym-1273832)

<a id="sym-1273848"></a>

## UE::CADKernel::FSplineCurve::ExtendTo

Source/Runtime/Datasmith/CADKernel/Base/Private/Geo/Curves/SplineCurve.h, строка 91 · prototype

```
void UE::CADKernel::FSplineCurve::ExtendTo(const FVector & Point)
```

[Разбор связанной реализации](symbols-1274.md#sym-1273824)

<a id="sym-1273849"></a>

## UE::CADKernel::FSplineCurve::UpdateSpline

Source/Runtime/Datasmith/CADKernel/Base/Private/Geo/Curves/SplineCurve.h, строка 99 · prototype

```
void UE::CADKernel::FSplineCurve::UpdateSpline(bool bClosedLoop=false,bool bStationaryEndpoints=false,int32 ReparamStepsPerSegment=10)
```

[Разбор связанной реализации](symbols-1274.md#sym-1273828)

Комментарий исходника

```
Update the spline's internal data according to the passed-in params
@param	bClosedLoop				Whether the spline is to be considered as a closed loop.
@param	bStationaryEndpoints	Whether the endpoints of the spline are considered stationary when traversing the spline at non-constant velocity.  Essentially this sets the endpoints' tangents to zero vectors.
@param	ReparamStepsPerSegment	Number of steps per spline segment to place in the re parameterization table
```

<a id="sym-1273850"></a>

## UE::CADKernel::FSplineCurve::GetSegmentLength

Source/Runtime/Datasmith/CADKernel/Base/Private/Geo/Curves/SplineCurve.h, строка 102 · prototype

```
double UE::CADKernel::FSplineCurve::GetSegmentLength(const int32 Index,const double Param,bool bClosedLoop=false) const
```

[Разбор связанной реализации](symbols-1274.md#sym-1273834)

Комментарий исходника

```
Returns the length of the specified spline segment up to the parametric value given
```

<a id="sym-1273851"></a>

## UE::CADKernel::FSplineCurve::GetSplineLength

Source/Runtime/Datasmith/CADKernel/Base/Private/Geo/Curves/SplineCurve.h, строка 105 · prototype

```
double UE::CADKernel::FSplineCurve::GetSplineLength() const
```

[Разбор связанной реализации](symbols-1274.md#sym-1273833)

Комментарий исходника

```
Returns total length along this spline
```

<a id="sym-1273852"></a>

## UE::CADKernel::FSplineCurve::SetSplinePoints

Source/Runtime/Datasmith/CADKernel/Base/Private/Geo/Curves/SplineCurve.h, строка 108 · prototype

```
void UE::CADKernel::FSplineCurve::SetSplinePoints(const TArray<FVector> & InPoints)
```

[Разбор связанной реализации](symbols-1274.md#sym-1273825)

Комментарий исходника

```
Sets the spline to an array of points
```

<a id="sym-1273853"></a>

## UE::CADKernel::FSplineCurve::SetSplinePoints

Source/Runtime/Datasmith/CADKernel/Base/Private/Geo/Curves/SplineCurve.h, строка 109 · prototype

```
void UE::CADKernel::FSplineCurve::SetSplinePoints(const TArray<FVector> & InPoints,const TArray<FVector> & InTangents)
```

[Разбор связанной реализации](symbols-1274.md#sym-1273826)

<a id="sym-1273854"></a>

## UE::CADKernel::FSplineCurve::SetSplinePoints

Source/Runtime/Datasmith/CADKernel/Base/Private/Geo/Curves/SplineCurve.h, строка 110 · prototype

```
void UE::CADKernel::FSplineCurve::SetSplinePoints(const TArray<FVector> & InPoints,const TArray<FVector> & InArriveTangents,const TArray<FVector> & InLeaveTangents)
```

[Разбор связанной реализации](symbols-1274.md#sym-1273827)

<a id="sym-1273855"></a>

## UE::CADKernel::FSplineCurve::GetSplinePointsPosition

Source/Runtime/Datasmith/CADKernel/Base/Private/Geo/Curves/SplineCurve.h, строка 112 · function

```
const FInterpCurveFVector & UE::CADKernel::FSplineCurve::GetSplinePointsPosition() const
```

Границы Ctags · строки 112–112

```
112 Возвращает Position
```

<a id="sym-1273856"></a>

## UE::CADKernel::FSurfacicCurve::EvaluatePoint

Source/Runtime/Datasmith/CADKernel/Base/Private/Geo/Curves/SurfacicCurve.cpp, строка 13 · function

```
void UE::CADKernel::FSurfacicCurve::EvaluatePoint(double InCoordinate,FCurvePoint & OutPoint,int32 InDerivativeOrder) const
```

AST · строки 13–22

```
15 Объявляет — FCurvePoint2D Point2D;
16 Вызывает Curve2D->Evaluate2DPoint(InCoordinate, Point2D, InDerivativeOrder)
18 Объявляет — FSurfacicPoint SurfacicPoint;
19 Вызывает CarrierSurface->EvaluatePoint(Point2D.Point, SurfacicPoint, InDerivativeOrder)
21 Вызывает OutPoint.Combine(Point2D, SurfacicPoint)
```

<a id="sym-1273857"></a>

## UE::CADKernel::FSurfacicCurve::EvaluatePoints

Source/Runtime/Datasmith/CADKernel/Base/Private/Geo/Curves/SurfacicCurve.cpp, строка 24 · function

```
void UE::CADKernel::FSurfacicCurve::EvaluatePoints(const TArray<double> & InCoordinates,TArray<FCurvePoint> & OutPoints,int32 InDerivativeOrder) const
```

AST · строки 24–37

```
26 Объявляет — TArray<FCurvePoint2D> SurfacicCoordinates;
27 Вызывает Curve2D->Evaluate2DPoints(InCoordinates, SurfacicCoordinates, InDerivativeOrder)
28 Объявляет — TArray<FSurfacicPoint> SurfacicPoints3D;
30 Вызывает CarrierSurface->EvaluatePoints(SurfacicCoordinates, SurfacicPoints3D, InDerivativeOrder)
32 Вызывает OutPoints.SetNum(InCoordinates.Num())
33 Цикл — for (int32 Index = 0; Index < SurfacicCoordinates.Num(); ++Index)
35   Вызывает OutPoints[Index].Combine(SurfacicCoordinates[Index], SurfacicPoints3D[Index])
```

<a id="sym-1273858"></a>

## UE::CADKernel::FSurfacicCurve::EvaluateSurfacicPolylineWithNormalAndTangent

Source/Runtime/Datasmith/CADKernel/Base/Private/Geo/Curves/SurfacicCurve.cpp, строка 39 · function

```
void UE::CADKernel::FSurfacicCurve::EvaluateSurfacicPolylineWithNormalAndTangent(FSurfacicPolyline & OutPolyline) const
```

AST · строки 39–46

```
41 Записывает в OutPolyline.bWithNormals значение true
43 Объявляет — TArray<FCurvePoint2D> Points2D;
44 Вызывает Curve2D->Evaluate2DPoints(OutPolyline.Coordinates, Points2D, 1)
45 Вызывает CarrierSurface->EvaluatePoints(Points2D, OutPolyline)
```

<a id="sym-1273859"></a>

## UE::CADKernel::FSurfacicCurve::EvaluateSurfacicPolyline

Source/Runtime/Datasmith/CADKernel/Base/Private/Geo/Curves/SurfacicCurve.cpp, строка 48 · function

```
void UE::CADKernel::FSurfacicCurve::EvaluateSurfacicPolyline(FSurfacicPolyline & OutPolyline) const
```

AST · строки 48–57

```
50 Если (OutPolyline.bWithTangent)
52   Возвращает EvaluateSurfacicPolylineWithNormalAndTangent(OutPolyline)
55 Вызывает Curve2D->Evaluate2DPoints(OutPolyline.Coordinates, OutPolyline.Points2D)
56 Вызывает CarrierSurface->EvaluatePoints(OutPolyline)
```

<a id="sym-1273860"></a>

## UE::CADKernel::FSurfacicCurve::ApplyMatrix

Source/Runtime/Datasmith/CADKernel/Base/Private/Geo/Curves/SurfacicCurve.cpp, строка 59 · function

```
TSharedPtr<FEntityGeom> UE::CADKernel::FSurfacicCurve::ApplyMatrix(const FMatrixH & InMatrix) const
```

AST · строки 59–67

```
61 Объявляет — TSharedPtr<FSurface> transformedSurface = StaticCastSharedPtr<FSurface>(CarrierSurface->ApplyMatrix(InMatrix));
62 Если (transformedSurface.IsValid())
64   Возвращает FEntity::MakeShared<FSurfacicCurve>(Curve2D.ToSharedRef(), transformedSurface.ToSharedRef())
66 Возвращает TSharedPtr<FEntityGeom>()
```

<a id="sym-1273861"></a>

## UE::CADKernel::FSurfacicCurve::GetInfo

Source/Runtime/Datasmith/CADKernel/Base/Private/Geo/Curves/SurfacicCurve.cpp, строка 70 · function

```
FInfoEntity & UE::CADKernel::FSurfacicCurve::GetInfo(FInfoEntity & Info) const
```

Границы Ctags · строки 70–75

```
72 Возвращает FCurve::GetInfo(Info) .Add(TEXT("Surface"), CarrierSurface) .Add(TEXT("2D curve"), Curve2D)
```

<a id="sym-1273862"></a>

## UE::CADKernel::FSurfacicCurve::FindNotDerivableCoordinates

Source/Runtime/Datasmith/CADKernel/Base/Private/Geo/Curves/SurfacicCurve.cpp, строка 78 · function

```
void UE::CADKernel::FSurfacicCurve::FindNotDerivableCoordinates(const FLinearBoundary & InBoundary,int32 DerivativeOrder,TArray<double> & OutNotDerivableCoordinates) const
```

AST · строки 78–109

```
80 Вызывает Curve2D->FindNotDerivableCoordinates(InBoundary, DerivativeOrder, OutNotDerivableCoordinates)
82 Объявляет — FCoordinateGrid SurfaceNotDerivableCoordinates;
83 Вызывает CarrierSurface->LinesNotDerivables(CarrierSurface->GetBoundary(), DerivativeOrder, SurfaceNotDerivableCoordinates)
85 Если (SurfaceNotDerivableCoordinates[EIso::IsoU].Num() == 0 && SurfaceNotDerivableCoordinates[EIso::IsoV].Num() == 0)
87   Завершает вызов без значения
90 Объявляет — double Tolerance = CarrierSurface->Get3DTolerance();
91 Объявляет — FSurfacicPolyline SurfacicPolyline(CarrierSurface.ToSharedRef(), Curve2D.ToSharedRef(), Tolerance, Tolerance, false, false);
93 Объявляет — FPolyline2D Polyline;
94 Вызывает Swap(Polyline.Coordinates, SurfacicPolyline.Coordinates)
95 Вызывает Swap(Polyline.Points, SurfacicPolyline.Points2D)
97 Объявляет — TArray<double> NotDerivableCurveCoordinates;
98 Цикл — for (int32 Iso = 0; Iso < EIso::UndefinedIso; ++Iso)
100   Перебор — for (const double& NotDerivableCoord : SurfaceNotDerivableCoordinates[(EIso) Iso])
102     Вызывает Polyline.FindIntersectionsWithIso((EIso) Iso, NotDerivableCoord, NotDerivableCurveCoordinates)
105 Вызывает Algo::Sort(NotDerivableCurveCoordinates)
107 Объявляет — double ToleranceGeoEdge = GetBoundary().ComputeMinimalTolerance();
108 Вызывает ArrayUtils::Complete(OutNotDerivableCoordinates, NotDerivableCurveCoordinates, ToleranceGeoEdge)
```

<a id="sym-1273863"></a>

## UE::CADKernel::TCurveSamplerAbstract::TSamplingPoint::TSamplingPoint

Source/Runtime/Datasmith/CADKernel/Base/Private/Geo/Sampler/SamplerAbstract.h, строка 29 · function

```
UE::CADKernel::TCurveSamplerAbstract::TSamplingPoint::TSamplingPoint(const PolylineType & InSampling)
```

AST · строки 29–32

```
30 Инициализирует — : Sampling(&InSampling)
31 Пустое тело функции.
```

<a id="sym-1273864"></a>

## UE::CADKernel::TCurveSamplerAbstract::TSamplingPoint::Set

Source/Runtime/Datasmith/CADKernel/Base/Private/Geo/Sampler/SamplerAbstract.h, строка 34 · function

```
void UE::CADKernel::TCurveSamplerAbstract::TSamplingPoint::Set(const PolylineType & InPolyline,int32 InIndex)
```

AST · строки 34–38

```
36 Записывает в Polyline значение &InPolyline
37 Записывает в Index значение InIndex
```

<a id="sym-1273865"></a>

## UE::CADKernel::TCurveSamplerAbstract::TSamplingPoint::IsCandidatePoint

Source/Runtime/Datasmith/CADKernel/Base/Private/Geo/Sampler/SamplerAbstract.h, строка 40 · function

```
bool UE::CADKernel::TCurveSamplerAbstract::TSamplingPoint::IsCandidatePoint()
```

Результат определяет оператор != для левого операнда Sampling и правого операнда Polyline.

AST · строки 40–43

```
42 Возвращает Sampling != Polyline
```

<a id="sym-1273866"></a>

## UE::CADKernel::TCurveSamplerAbstract::TSamplingPoint::IsSamplingPoint

Source/Runtime/Datasmith/CADKernel/Base/Private/Geo/Sampler/SamplerAbstract.h, строка 45 · function

```
bool UE::CADKernel::TCurveSamplerAbstract::TSamplingPoint::IsSamplingPoint()
```

Результат определяет оператор == для левого операнда Sampling и правого операнда Polyline.

AST · строки 45–48

```
47 Возвращает Sampling == Polyline
```

<a id="sym-1273867"></a>

## UE::CADKernel::TCurveSamplerAbstract::TCurveSamplerAbstract

Source/Runtime/Datasmith/CADKernel/Base/Private/Geo/Sampler/SamplerAbstract.h, строка 51 · function

```
UE::CADKernel::TCurveSamplerAbstract::TCurveSamplerAbstract(const FLinearBoundary & InBoundary,PolylineType & OutPolyline,double InDesiredChordError)
```

AST · строки 51–59

```
52 Инициализирует — : Boundary(InBoundary) , Sampling(OutPolyline) , TmpPolylineCoordinates(CandidatePoints.GetCoordinates()) , SamplingCoordinates(Sampling.GetCoordinates()) , EndStudySegment(OutPolyline) , DesiredChordError(InDesiredChordError)
58 Пустое тело функции.
```

<a id="sym-1273868"></a>

## UE::CADKernel::TCurveSamplerAbstract::~TCurveSamplerAbstract

Source/Runtime/Datasmith/CADKernel/Base/Private/Geo/Sampler/SamplerAbstract.h, строка 61 · prototype

```
UE::CADKernel::TCurveSamplerAbstract::~TCurveSamplerAbstract()
```

Явное объявление · строки 61–61

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-1273869"></a>

## UE::CADKernel::TCurveSamplerAbstract::Sample

Source/Runtime/Datasmith/CADKernel/Base/Private/Geo/Sampler/SamplerAbstract.h, строка 66 · function

```
void UE::CADKernel::TCurveSamplerAbstract::Sample()
```

AST · строки 66–70

```
68 Вызывает SamplingInitializing()
69 Вызывает RunSampling()
```

<a id="sym-1273870"></a>

## UE::CADKernel::TCurveSamplerAbstract::EvaluatesNewCandidatePoints

Source/Runtime/Datasmith/CADKernel/Base/Private/Geo/Sampler/SamplerAbstract.h, строка 75 · prototype

```
void UE::CADKernel::TCurveSamplerAbstract::EvaluatesNewCandidatePoints()
```

Явное объявление · строки 75–75

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1273871"></a>

## UE::CADKernel::TCurveSamplerAbstract::CheckSamplingError

Source/Runtime/Datasmith/CADKernel/Base/Private/Geo/Sampler/SamplerAbstract.h, строка 81 · prototype

```
int32 UE::CADKernel::TCurveSamplerAbstract::CheckSamplingError(int32 FirstIndex,int32 EndIndex)
```

Явное объявление · строки 81–81

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1273872"></a>

## UE::CADKernel::TCurveSamplerAbstract::GetNotDerivableCoordinates

Source/Runtime/Datasmith/CADKernel/Base/Private/Geo/Sampler/SamplerAbstract.h, строка 86 · function

```
void UE::CADKernel::TCurveSamplerAbstract::GetNotDerivableCoordinates(TArray<double> & OutNotDerivableCoordinates)
```

AST · строки 86–88

```
87 Пустое тело функции.
```

<a id="sym-1273873"></a>

## UE::CADKernel::TCurveSamplerAbstract::SamplingInitializing

Source/Runtime/Datasmith/CADKernel/Base/Private/Geo/Sampler/SamplerAbstract.h, строка 93 · function

```
void UE::CADKernel::TCurveSamplerAbstract::SamplingInitializing()
```

AST · строки 93–138

```
95 Вызывает IsOptimalSegments.Empty(100)
96 Вызывает Sampling.Empty(100)
98 Вызывает CandidatePoints.Empty(100)
101 Объявляет — int32 ComplementaryPointOffset = 0;
103 Объявляет — TArray<double> NotDerivableCoordinates;
104 Вызывает GetNotDerivableCoordinates(NotDerivableCoordinates)
106 Вызывает NotDerivableCoordinates.Insert(Boundary.Min, 0)
107 Вызывает NotDerivableCoordinates.Add(Boundary.Max)
109 Записывает в ComplementaryPointOffset значение NotDerivableCoordinates.Num() < 10 ? 10 : 1
111 Вызывает NextCoordinates.Empty(NotDerivableCoordinates.Num() * (ComplementaryPointOffset + 1))
112 Вызывает NextCoordinates.Add(Boundary.Min)
114 Цикл — for (int32 Index = 0; Index < NotDerivableCoordinates.Num() - 1; ++Index)
116   Если (AddIntermediateCoordinates(NotDerivableCoordinates[Index], NotDerivableCoordinates[Index + 1], ComplementaryPointOffset))
118     Вызывает NextCoordinates.Add(NotDerivableCoordinates[Index + 1])
124 Вызывает CandidatePoints.SwapCoordinates(NextCoordinates)
125 Вызывает EvaluatesNewCandidatePoints()
128 Операция — ComplementaryPointOffset++
129 Цикл — for (int32 Index = 0, ISampling = 0; Index < CandidatePoints.Size(); Index += ComplementaryPointOffset, ++ISampling)
131   Вызывает Sampling.EmplaceAt(ISampling, CandidatePoints, Index)
132   Вызывает IsOptimalSegments.Add(false)
135 Вызывает IsOptimalSegments.Pop()
137 Вызывает CandidatePoints.RemoveComplementaryPoints(ComplementaryPointOffset)
```

<a id="sym-1273874"></a>

## UE::CADKernel::TCurveSamplerAbstract::RunSampling

Source/Runtime/Datasmith/CADKernel/Base/Private/Geo/Sampler/SamplerAbstract.h, строка 143 · function

```
void UE::CADKernel::TCurveSamplerAbstract::RunSampling()
```

AST · строки 143–248

```
145 Если (IsOptimalSegments.Num() == 0)
149   Завершает вызов без значения
153 Объявляет — int32 CandidatePointsCount = CandidatePoints.Size();
154 Цикл с условием — while (CandidatePointsCount && Sampling.Coordinates.Num() < 100000)
156   Вызывает NextCoordinates.Empty()
158   Записывает в StartSamplingSegmentIndex значение 0
159   Записывает в EndStudySegment.Index значение 0
162   Объявляет — int32 FirstCandidateIndex = 0;
163   Объявляет — int32 LastCandidateIndex = 1;
165   Объявляет — int32 SegmentIndex = 0;
167   Тело цикла — do
169     Если (IsOptimalSegments[StartSamplingSegmentIndex])
171       Операция — StartSamplingSegmentIndex++
172       Переходит к следующей итерации — continue;
175     Записывает в EndSamplingSegmentIndex значение StartSamplingSegmentIndex + 1
177     Тело цикла — do
179       Если ((LastCandidateIndex < CandidatePointsCount && TmpPolylineCoordinates[LastCandidateIndex] < Sampling.Coordinates[EndSamplingSegmentIndex]))
181         Вызывает EndStudySegment.Set(CandidatePoints, LastCandidateIndex)
183       Иначе
185         Вызывает EndStudySegment.Set(Sampling, EndSamplingSegmentIndex)
191       Если ((FirstCandidateIndex >= CandidatePointsCount) || (FirstCandidateIndex < CandidatePointsCount && TmpPolylineCoordinates[FirstCandidateIndex] > EndStudySegment.Polyline->Coordinates[EndStudySegment.Index]))
193         Вызывает AddIntermediateCoordinates(Sampling.Coordinates[StartSamplingSegmentIndex], Sampling.Coordinates[EndSamplingSegmentIndex], 1)
194         Записывает в StartSamplingSegmentIndex значение EndSamplingSegmentIndex
195         Выходит из ближайшего цикла или switch — break;
198       Объявляет — int32 NeededPointNum = CheckSamplingError(FirstCandidateIndex, LastCandidateIndex);
199       Если (NeededPointNum == 0 || (NeededPointNum == 1 && ((LastCandidateIndex + 1) == CandidatePointsCount || (((LastCandidateIndex + 1) < CandidatePointsCount) && TmpPolylineCoordinates[LastCandidateIndex + 1] > Sampling.Coordinates[EndSamplingSegmentIndex]))))
201         Если (EndStudySegment.IsSamplingPoint())
203           Записывает в IsOptimalSegments[StartSamplingSegmentIndex] значение true
205         Иначе
207           Операция — LastCandidateIndex++
208           Переходит к следующей итерации — continue;
211       Иначе
213         Вызывает CompletesPolyline(NeededPointNum, LastCandidateIndex - 1)
217       Если (EndStudySegment.IsSamplingPoint())
219         Записывает в StartSamplingSegmentIndex значение EndSamplingSegmentIndex
220         Записывает в FirstCandidateIndex значение LastCandidateIndex
221         Операция — LastCandidateIndex++
223       Иначе
225         Записывает в StartSamplingSegmentIndex значение EndSamplingSegmentIndex - 1
226         Записывает в FirstCandidateIndex значение LastCandidateIndex + 1
227         Обновляет LastCandidateIndex операцией += с 2
177     Условие продолжения — (EndStudySegment.IsCandidatePoint())
167   Условие продолжения — (StartSamplingSegmentIndex < IsOptimalSegments.Num() && EndStudySegment.Index < Sampling.Coordinates.Num() - 1)
234   Вызывает CandidatePoints.SwapCoordinates(NextCoordinates)
235   Вызывает EvaluatesNewCandidatePoints()
237   Записывает в CandidatePointsCount значение CandidatePoints.Size()
239   Ветка препроцессора — #ifdef DEBUG_CURVE_SAMPLING
240     Вызывает DisplaySampling(CurveIndex == CurveToDisplay, 0)
244 Ветка препроцессора — #ifdef CHECK_RESULT_MAKE_ISO_POLYLINE
245   Вызывает CheckResult()
```

<a id="sym-1273875"></a>

## UE::CADKernel::TCurveSamplerAbstract::AddIntermediateCoordinates

Source/Runtime/Datasmith/CADKernel/Base/Private/Geo/Sampler/SamplerAbstract.h, строка 251 · function

```
bool UE::CADKernel::TCurveSamplerAbstract::AddIntermediateCoordinates(double UMin,double UMax,int32 PointNum)
```

AST · строки 251–266

```
253 Если (FMath::IsNearlyEqual(UMin, UMax, UE_DOUBLE_SMALL_NUMBER))
255   Возвращает false
257 Объявляет — double DeltaCoord = (UMax - UMin) / (PointNum + 1);
258 Объявляет — double UCoord = UMin;
259 Цикл — for (int32 Index = 0; Index < PointNum; Index++)
261   Обновляет UCoord операцией += с DeltaCoord
262   Вызывает NextCoordinates.Add(UCoord)
265 Возвращает true
```

<a id="sym-1273876"></a>

## UE::CADKernel::TCurveSamplerAbstract::CompletesPolyline

Source/Runtime/Datasmith/CADKernel/Base/Private/Geo/Sampler/SamplerAbstract.h, строка 276 · function

```
void UE::CADKernel::TCurveSamplerAbstract::CompletesPolyline(int32 NeededPointNumber,int32 IntermediateIndex)
```

AST · строки 276–313

```
278 Если (NeededPointNumber > 50)
280   Записывает в NeededPointNumber значение 50
283 Объявляет — const TArray<double>& CandidateCoordinates = CandidatePoints.GetCoordinates();
285 Если (NeededPointNumber > 1)
287   Вызывает Sampling.EmplaceAt(EndSamplingSegmentIndex, CandidatePoints, IntermediateIndex)
288   Вызывает IsOptimalSegments.EmplaceAt(EndSamplingSegmentIndex - 1, NeededPointNumber == 2 ? true : false)
289   Операция — EndSamplingSegmentIndex++
292 Если (EndStudySegment.IsCandidatePoint())
294   Вызывает Sampling.EmplaceAt(EndSamplingSegmentIndex, CandidatePoints, EndStudySegment.Index)
295   Вызывает IsOptimalSegments.EmplaceAt(EndSamplingSegmentIndex - 1, NeededPointNumber <= 2 ? true : false)
296   Операция — EndSamplingSegmentIndex++
298 Иначе
300   Записывает в EndStudySegment.Index значение EndSamplingSegmentIndex
301   Если (NeededPointNumber <= 2)
303     Записывает в IsOptimalSegments[EndSamplingSegmentIndex - 1] значение true
307 Если (NeededPointNumber > 2)
309   Обновляет NeededPointNumber операцией -= с 2
310   Вызывает AddIntermediateCoordinates(Sampling.Coordinates[StartSamplingSegmentIndex], CandidateCoordinates[IntermediateIndex], NeededPointNumber)
311   Вызывает AddIntermediateCoordinates(CandidateCoordinates[IntermediateIndex], EndStudySegment.Polyline->Coordinates[EndStudySegment.Index], NeededPointNumber)
```

<a id="sym-1273877"></a>

## UE::CADKernel::TCurveSamplerAbstract::GetFirstNeighbor

Source/Runtime/Datasmith/CADKernel/Base/Private/Geo/Sampler/SamplerAbstract.h, строка 315 · function

```
int32 UE::CADKernel::TCurveSamplerAbstract::GetFirstNeighbor(int32 NeighborIndex,const double StartCoordinate,const PolylineType & Points,const int32 Increment,double & NeighborCoordinate)
```

AST · строки 315–324

```
317 Записывает в NeighborCoordinate значение Points.Coordinates[NeighborIndex]
318 Если (FMath::IsNearlyEqual(NeighborCoordinate, StartCoordinate) && Points.Coordinates.IsValidIndex(NeighborIndex + Increment))
320   Обновляет NeighborIndex операцией += с Increment
321   Записывает в NeighborCoordinate значение Points.Coordinates[NeighborIndex]
321   Операция — ;
323 Возвращает NeighborIndex
```

<a id="sym-1273878"></a>

## UE::CADKernel::TCurveSamplerAbstract::CountOfNeededPointsToRespectChordError

Source/Runtime/Datasmith/CADKernel/Base/Private/Geo/Sampler/SamplerAbstract.h, строка 326 · function

```
int32 UE::CADKernel::TCurveSamplerAbstract::CountOfNeededPointsToRespectChordError(const PointType & PointA,const PointType & PointB,double ChordError)
```

AST · строки 326–332

```
328 Объявляет — double ABLength = PointType::Distance(PointA, PointB) / 2;
330 Объявляет — double LengthToHave = sqrt(FMath::Square(ABLength) * DesiredChordError / ChordError);
331 Возвращает (int32)(2 + (ABLength / LengthToHave + 0.5))
```

<a id="sym-1273879"></a>

## UE::CADKernel::TCurveSamplerAbstract::CheckTangentError

Source/Runtime/Datasmith/CADKernel/Base/Private/Geo/Sampler/SamplerAbstract.h, строка 334 · function

```
int32 UE::CADKernel::TCurveSamplerAbstract::CheckTangentError(const PointType & APoint,double ACoordinate,const PointType & BPoint,double BCoordinate,int32 FirstIndex,int32 EndIndex,int32 InStartSamplingSegmentIndex)
```

AST · строки 334–377

```
336 Объявляет — PointType Middle = CandidatePoints.GetPoints()[FirstIndex];
338 Объявляет — int32 CountOfNeededPoints = 2;
340 Если (FirstIndex > 0 && InStartSamplingSegmentIndex > 0)
343   Объявляет — double PreviousSampingCoordinate;
344   Объявляет — int32 PreviousSampingIndex = GetFirstNeighbor(InStartSamplingSegmentIndex - 1, ACoordinate, Sampling, -1, PreviousSampingCoordinate);
346   Объявляет — double PreviousCandidateCoordinate;
347   Объявляет — int32 PreviousCandidateIndex = GetFirstNeighbor(FirstIndex - 1, ACoordinate, CandidatePoints, -1, PreviousCandidateCoordinate);
349   Объявляет — const PointType& PreviousPoint = PreviousSampingCoordinate > PreviousCandidateCoordinate ? Sampling.GetPoints()[PreviousSampingIndex] : CandidatePoints.GetPoints()[PreviousCandidateIndex];
351   Объявляет — double ChordA = DistanceOfPointToSegment<PointType>(APoint, PreviousPoint, Middle);
352   Если (ChordA > 4 * DesiredChordError)
354     Записывает в CountOfNeededPoints значение CountOfNeededPointsToRespectChordError(APoint, PreviousPoint, ChordA)
358 Записывает в Middle значение CandidatePoints.GetPoints()[EndIndex - 1]
359 Если (EndIndex + 1 < CandidatePoints.Coordinates.Num())
361   Объявляет — double NextSampingCoordinate;
362   Объявляет — int32 NextSampingIndex = GetFirstNeighbor(StartSamplingSegmentIndex + 1, BCoordinate, Sampling, +1, NextSampingCoordinate);
364   Объявляет — double NextCandidateCoordinate;
365   Объявляет — int32 NextCandidateIndex = GetFirstNeighbor(EndIndex, BCoordinate, CandidatePoints, +1, NextCandidateCoordinate);
367   Объявляет — const PointType& NextPoint = NextSampingCoordinate < NextCandidateCoordinate ? Sampling.GetPoints()[NextSampingIndex] : CandidatePoints.GetPoints()[NextCandidateIndex];
369   Объявляет — double ChordB = DistanceOfPointToSegment<PointType>(BPoint, NextPoint, Middle);
370   Если (ChordB > 4 * DesiredChordError)
372     Записывает в CountOfNeededPoints значение FMath::Max(CountOfNeededPointsToRespectChordError(BPoint, NextPoint, ChordB), CountOfNeededPoints)
376 Возвращает CountOfNeededPoints
```

<a id="sym-1273880"></a>

## UE::CADKernel::TCurveSamplerAbstract::DisplaySampling

Source/Runtime/Datasmith/CADKernel/Base/Private/Geo/Sampler/SamplerAbstract.h, строка 421 · function

```
void UE::CADKernel::TCurveSamplerAbstract::DisplaySampling(bool bDisplay,int32 Step)
```

AST · строки 421–455

```
423 Если (bDisplay)
426   Объявляет — int32 Index = 0;
427   Объявляет — F3DDebugSession G(FString::Printf(TEXT("Curve %d"), Step));
428   Перебор — for (const FVector& Point : Sampling.GetPoints())
430     Вызывает UE::CADKernel::DisplayPoint(Point, EVisuProperty::BluePoint, Index++)
433   Цикл — for (int32 Index = 0; Index < Sampling.GetPoints().Num() - 1; ++Index)
435     Если (IsOptimalSegments[Index])
437       Вызывает DisplaySegment(Sampling.GetPoints()[Index], Sampling.GetPoints()[Index + 1], Index, EVisuProperty::BlueCurve)
439     Иначе
441       Вызывает DisplaySegment(Sampling.GetPoints()[Index], Sampling.GetPoints()[Index + 1], Index, EVisuProperty::YellowCurve)
446   Объявляет — int32 Index = 0;
447   Объявляет — F3DDebugSession G(FString::Printf(TEXT("Next Point Tmp %d"), Step));
448   Перебор — for (const FVector& Point : CandidatePoints.GetPoints())
450     Вызывает UE::CADKernel::DisplayPoint(Point, EVisuProperty::YellowPoint, Index++)
453   Вызывает Wait()
```

<a id="sym-1273881"></a>

## UE::CADKernel::TCurveSamplerAbstract::CheckResult

Source/Runtime/Datasmith/CADKernel/Base/Private/Geo/Sampler/SamplerAbstract.h, строка 459 · function

```
void UE::CADKernel::TCurveSamplerAbstract::CheckResult()
```

AST · строки 459–507

```
462 Вызывает NextCoordinates.Empty(Sampling.Coordinates.Num())
464 Цикл — for (int32 Index = 0; Index < Sampling.Coordinates.Num() - 1; ++Index)
466   Вызывает AddIntermediateCoordinates(Sampling.Coordinates[Index], Sampling.Coordinates[Index + 1], 1)
468 Вызывает CandidatePoints.SwapCoordinates(NextCoordinates)
469 Вызывает EvaluatesNewCandidatePoints()
471 Объявляет — double MinError[2] = { HUGE_VALUE, HUGE_VALUE };
472 Объявляет — double MaxError[2] = { 0., 0. };
473 Объявляет — double ErrorSum[2] = { 0., 0. };
474 Объявляет — double SquareErrorSum[2] = { 0., 0. };
476 Объявляет — int32 EvaluationCount = CandidatePoints.Coordinates.Num();
478 Цикл — for (int32 Index = 0; Index < EvaluationCount; ++Index)
480   Объявляет — double CurvilinearAbscise;
481   Объявляет — PointType ProjectedPoint = ProjectPointOnSegment<PointType>(CandidatePoints.GetPoints()[Index], Sampling.GetPoints()[Index], Sampling.GetPoints()[Index + 1], CurvilinearAbscise);
482   Объявляет — double ChordError = ProjectedPoint.Distance(CandidatePoints.GetPoints()[Index]);
484   Записывает в MinError[0] значение FMath::Min(MinError[0], ChordError)
485   Записывает в MaxError[0] значение FMath::Max(MaxError[0], ChordError)
486   Обновляет ErrorSum[0] операцией += с ChordError
487   Обновляет SquareErrorSum[0] операцией += с FMath::Square(ChordError)
489   Объявляет — double ABCoordinate = Sampling.Coordinates[Index + 1] - Sampling.Coordinates[Index];
490   Объявляет — double AMCoordinate = CandidatePoints.Coordinates[Index] - Sampling.Coordinates[Index];
491   Объявляет — PointType MApproximate = Sampling.GetPoints()[Index] + (AMCoordinate / ABCoordinate) * (Sampling.GetPoints()[Index + 1] - Sampling.GetPoints()[Index]);
492   Объявляет — double ParametrizationError = MApproximate.Distance(ProjectedPoint);
494   Записывает в MinError[1] значение FMath::Min(MinError[1], ParametrizationError)
495   Записывает в MaxError[1] значение FMath::Max(MaxError[1], ParametrizationError)
496   Обновляет ErrorSum[1] операцией += с ParametrizationError
497   Обновляет SquareErrorSum[1] операцией += с FMath::Square(ParametrizationError)
499 Объявляет — double ChordMed = ErrorSum[0] / EvaluationCount;
500 Объявляет — double ChordStandartDeviation = sqrt(SquareErrorSum[0] / EvaluationCount - FMath::Square(ChordMed));
502 Объявляет — double ParamMed = ErrorSum[1] / EvaluationCount;
503 Объявляет — double ParamStandartDeviation = sqrt(SquareErrorSum[1] / EvaluationCount - FMath::Square(ParamMed));
505 Вызывает UE_LOGF(LogCADKernelBase, Verbose, "Chord Desired Med Sd Min Max %f %f %f %f %f", MaxError, ChordMed, ChordStandartDeviation, MinError[0], MaxError[0])
506 Вызывает UE_LOGF(LogCADKernelBase, Verbose, "Param Desired Med Sd Min Max %f %f %f %f %f", MaxError, ParamMed, ParamStandartDeviation, MinError[1], MaxError[1])
```

<a id="sym-1273882"></a>

## UE::CADKernel::TSamplerBasedOnChordError::TSamplerBasedOnChordError

Source/Runtime/Datasmith/CADKernel/Base/Private/Geo/Sampler/SamplerOnChord.h, строка 24 · function

```
UE::CADKernel::TSamplerBasedOnChordError::TSamplerBasedOnChordError(const FLinearBoundary & InBoundary,double InMaxAllowedError,TPolyline<PointType> & OutPolyline)
```

AST · строки 24–27

```
25 Инициализирует — : TCurveSamplerAbstract<TPolyline<PointType>, PointType>(InBoundary, OutPolyline, InMaxAllowedError)
26 Пустое тело функции.
```

<a id="sym-1273883"></a>

## UE::CADKernel::TSamplerBasedOnChordError::CheckSamplingError

Source/Runtime/Datasmith/CADKernel/Base/Private/Geo/Sampler/SamplerOnChord.h, строка 49 · function

```
int32 UE::CADKernel::TSamplerBasedOnChordError::CheckSamplingError(int32 FirstIndex,int32 EndIndex)
```

AST · строки 49–123

```
51 Объявляет — const PointType& APoint = this->Sampling.Points[this->StartSamplingSegmentIndex];
52 Объявляет — double ACoordinate = this->Sampling.Coordinates[this->StartSamplingSegmentIndex];
54 Объявляет — const PointType& BPoint = this->EndStudySegment.Polyline->Points[this->EndStudySegment.Index];
55 Объявляет — double BCoordinate = this->EndStudySegment.Polyline->Coordinates[this->EndStudySegment.Index];
57 Объявляет — double MaxChord = 0;
58 Цикл — for (int32 Index = FirstIndex; Index < EndIndex; ++Index)
60   Объявляет — const PointType& Middle = this->CandidatePoints.GetPointAt(Index);
61   Объявляет — double Chord = DistanceOfPointToSegment<PointType>(Middle, APoint, BPoint);
62   Если (Chord > MaxChord)
64     Записывает в MaxChord значение Chord
67   Если (MaxChord > this->DesiredChordError)
69     Выходит из ближайшего цикла или switch — break;
73 Ветка препроцессора — #ifdef DEBUG_CHECKCHORDERROR
74   Если (bDisplay)
77     Объявляет — int32 Index = 0;
78     Объявляет — F3DDebugSession G(FString::Printf(TEXT("CheckChord %f %d"), MaxChord, FirstIndex));
80     Вызывает UE::CADKernel::Display(APoint, EVisuProperty::BluePoint)
81     Вызывает UE::CADKernel::Display(BPoint, EVisuProperty::BluePoint)
83     Цикл — for (int32 Index = FirstIndex; Index < EndIndex; ++Index)
85       Объявляет — const PointType& Middle = CandidatePoints.GetPoints()[Index];
86       Вызывает UE::CADKernel::Display(Middle, EVisuProperty::YellowPoint)
89     Вызывает DisplaySegment(APoint, BPoint, 0, EVisuProperty::BlueCurve)
90     Вызывает DisplaySegment(APoint, CandidatePoints.GetPoints()[FirstIndex], 0, EVisuProperty::YellowCurve)
91     Вызывает DisplaySegment(BPoint, CandidatePoints.GetPoints()[EndIndex - 1], 0, EVisuProperty::YellowCurve)
93     Цикл — for (int32 Index = FirstIndex; Index < EndIndex - 1; ++Index)
95       Вызывает DisplaySegment(CandidatePoints.GetPoints()[Index], CandidatePoints.GetPoints()[Index + 1], 0, EVisuProperty::YellowCurve)
101 Если (MaxChord < this->DesiredChordError / 4)
106   Возвращает 0
108 Иначе
108   Если (MaxChord < this->DesiredChordError)
111     Возвращает 1
113   Иначе
113     Если (MaxChord < 4 * this->DesiredChordError)
117       Возвращает this->CheckTangentError(APoint, ACoordinate, BPoint, BCoordinate, FirstIndex, EndIndex, this->StartSamplingSegmentIndex)
119     Иначе
121       Возвращает this->CountOfNeededPointsToRespectChordError(APoint, BPoint, MaxChord)
```

<a id="sym-1273884"></a>

## UE::CADKernel::FCurveSamplerOnChord::FCurveSamplerOnChord

Source/Runtime/Datasmith/CADKernel/Base/Private/Geo/Sampler/SamplerOnChord.h, строка 135 · function

```
UE::CADKernel::FCurveSamplerOnChord::FCurveSamplerOnChord(const FCurve & InCurve,const FLinearBoundary & InBoundary,double InMaxAllowedError,FPolyline3D & OutPolyline)
```

AST · строки 135–139

```
136 Инициализирует — : TSamplerBasedOnChordError<FVector>(InBoundary, InMaxAllowedError, OutPolyline) , Curve(InCurve)
138 Пустое тело функции.
```

<a id="sym-1273885"></a>

## UE::CADKernel::FCurveSamplerOnChord::EvaluatesNewCandidatePoints

Source/Runtime/Datasmith/CADKernel/Base/Private/Geo/Sampler/SamplerOnChord.h, строка 145 · function

```
void UE::CADKernel::FCurveSamplerOnChord::EvaluatesNewCandidatePoints()
```

Передаёт управление Curve.EvaluatePoints с аргументами CandidatePoints.Coordinates, CandidatePoints.Points. Сам вызов записан как отдельная инструкция.

AST · строки 145–148

```
147 Вызывает Curve.EvaluatePoints(CandidatePoints.Coordinates, CandidatePoints.Points)
```

<a id="sym-1273886"></a>

## UE::CADKernel::FCurveSamplerOnChord::GetNotDerivableCoordinates

Source/Runtime/Datasmith/CADKernel/Base/Private/Geo/Sampler/SamplerOnChord.h, строка 150 · function

```
void UE::CADKernel::FCurveSamplerOnChord::GetNotDerivableCoordinates(TArray<double> & OutNotDerivableCoordinates)
```

Передаёт управление Curve.FindNotDerivableCoordinates с аргументами Boundary, 2, OutNotDerivableCoordinates. Сам вызов записан как отдельная инструкция.

AST · строки 150–153

```
152 Вызывает Curve.FindNotDerivableCoordinates(Boundary, 2, OutNotDerivableCoordinates)
```

<a id="sym-1273887"></a>

## UE::CADKernel::FCurve2DSamplerOnChord::FCurve2DSamplerOnChord

Source/Runtime/Datasmith/CADKernel/Base/Private/Geo/Sampler/SamplerOnChord.h, строка 160 · function

```
UE::CADKernel::FCurve2DSamplerOnChord::FCurve2DSamplerOnChord(const FCurve & InCurve,const FLinearBoundary & InBoundary,double InMaxAllowedError,FPolyline2D & OutPolyline)
```

AST · строки 160–164

```
161 Инициализирует — : TSamplerBasedOnChordError<FVector2d>(InBoundary, InMaxAllowedError, OutPolyline) , Curve(InCurve)
163 Пустое тело функции.
```

<a id="sym-1273888"></a>

## UE::CADKernel::FCurve2DSamplerOnChord::EvaluatesNewCandidatePoints

Source/Runtime/Datasmith/CADKernel/Base/Private/Geo/Sampler/SamplerOnChord.h, строка 170 · function

```
void UE::CADKernel::FCurve2DSamplerOnChord::EvaluatesNewCandidatePoints()
```

Передаёт управление Curve.Evaluate2DPoints с аргументами CandidatePoints.Coordinates, CandidatePoints.Points. Сам вызов записан как отдельная инструкция.

AST · строки 170–173

```
172 Вызывает Curve.Evaluate2DPoints(CandidatePoints.Coordinates, CandidatePoints.Points)
```

<a id="sym-1273889"></a>

## UE::CADKernel::FCurve2DSamplerOnChord::GetNotDerivableCoordinates

Source/Runtime/Datasmith/CADKernel/Base/Private/Geo/Sampler/SamplerOnChord.h, строка 175 · function

```
void UE::CADKernel::FCurve2DSamplerOnChord::GetNotDerivableCoordinates(TArray<double> & OutNotDerivableCoordinates)
```

Передаёт управление Curve.FindNotDerivableCoordinates с аргументами Boundary, 2, OutNotDerivableCoordinates. Сам вызов записан как отдельная инструкция.

AST · строки 175–178

```
177 Вызывает Curve.FindNotDerivableCoordinates(Boundary, 2, OutNotDerivableCoordinates)
```

<a id="sym-1273890"></a>

## UE::CADKernel::FIsoCurve3DSamplerOnChord::FIsoCurve3DSamplerOnChord

Source/Runtime/Datasmith/CADKernel/Base/Private/Geo/Sampler/SamplerOnChord.h, строка 185 · function

```
UE::CADKernel::FIsoCurve3DSamplerOnChord::FIsoCurve3DSamplerOnChord(const FSurface & InSurface,double InMaxAllowedError,FPolyline3D & OutPolyline)
```

AST · строки 185–189

```
186 Инициализирует — : TSamplerBasedOnChordError<FVector>(FLinearBoundary(), InMaxAllowedError, OutPolyline) , Surface(InSurface)
188 Пустое тело функции.
```

<a id="sym-1273891"></a>

## UE::CADKernel::FIsoCurve3DSamplerOnChord::Set

Source/Runtime/Datasmith/CADKernel/Base/Private/Geo/Sampler/SamplerOnChord.h, строка 191 · function

```
void UE::CADKernel::FIsoCurve3DSamplerOnChord::Set(EIso InIsoType,double InIsoCoordinate,const FLinearBoundary & CurveBounds)
```

AST · строки 191–197

```
193 Записывает в IsoType значение InIsoType
194 Вызывает IsoCoordinate.Empty(1)
195 Вызывает IsoCoordinate.Add(InIsoCoordinate)
196 Записывает в Boundary значение CurveBounds
```

<a id="sym-1273892"></a>

## UE::CADKernel::FIsoCurve3DSamplerOnChord::GetNotDerivableCoordinates

Source/Runtime/Datasmith/CADKernel/Base/Private/Geo/Sampler/SamplerOnChord.h, строка 208 · function

```
void UE::CADKernel::FIsoCurve3DSamplerOnChord::GetNotDerivableCoordinates(TArray<double> & OutNotDerivableCoordinates)
```

AST · строки 208–220

```
210 Если (!bNotDerivableFound)
212   Вызывает Surface.LinesNotDerivables(Surface.GetBoundary(), 2, NotDerivableCoordinates)
213   Записывает в bNotDerivableFound значение true
216 Объявляет — EIso CurveIso = IsoType == EIso::IsoU ? EIso::IsoV : EIso::IsoU;
217 Объявляет — const TArray<double>& SurfaceIsoNotDerivableCoordinates = NotDerivableCoordinates[CurveIso];
218 Объявляет — double Tolerance = Surface.GetIsoTolerance(CurveIso);
219 Вызывает ArrayUtils::SubArrayWithoutBoundary(SurfaceIsoNotDerivableCoordinates, Boundary, Tolerance, OutNotDerivableCoordinates)
```

<a id="sym-1273893"></a>

## UE::CADKernel::FIsoCurve3DSamplerOnChord::EvaluatesNewCandidatePoints

Source/Runtime/Datasmith/CADKernel/Base/Private/Geo/Sampler/SamplerOnChord.h, строка 222 · function

```
void UE::CADKernel::FIsoCurve3DSamplerOnChord::EvaluatesNewCandidatePoints()
```

AST · строки 222–251

```
224 Объявляет — TFunction<void(TArray<double>&, TArray<double>&)> Evaluates = [&](TArray<double>& UCoordinates, TArray<double>& VCoordinates) { FSurfacicSampling PointGrid; FCoordinateGrid Grid; Grid.Swap(UCoordinates, VCoordinates); Surface.EvaluatePointGrid(Grid, PointGrid); Grid.Swap(UCoordinates, VCoordinates); Swap(CandidatePoints.Points, PointGrid.Points3D); };
236 Если (CandidatePoints.Coordinates.Num() > 0)
238   Если (IsoType == EIso::IsoU)
240     Вызывает Evaluates(IsoCoordinate, CandidatePoints.Coordinates)
242   Иначе
244     Вызывает Evaluates(CandidatePoints.Coordinates, IsoCoordinate)
247 Иначе
249   Вызывает CandidatePoints.Points.SetNum(0)
```

<a id="sym-1273894"></a>

## UE::CADKernel::FIsoCurve3DSamplerOnChord::EvaluatesNewCandidatePoints::__anon25d42a360102

Source/Runtime/Datasmith/CADKernel/Base/Private/Geo/Sampler/SamplerOnChord.h, строка 225 · function

```
UE::CADKernel::FIsoCurve3DSamplerOnChord::EvaluatesNewCandidatePoints::__anon25d42a360102(TArray<double>& UCoordinates, TArray<double>& VCoordinates)
```

Лямбда AST · строки 225–234

```
224 Захват лямбды — [&]
226 Объявляет — FSurfacicSampling PointGrid;
228 Объявляет — FCoordinateGrid Grid;
229 Вызывает Grid.Swap(UCoordinates, VCoordinates)
230 Вызывает Surface.EvaluatePointGrid(Grid, PointGrid)
231 Вызывает Grid.Swap(UCoordinates, VCoordinates)
233 Вызывает Swap(CandidatePoints.Points, PointGrid.Points3D)
```

<a id="sym-1273895"></a>

## UE::CADKernel::TSamplerBasedOnParametrizationAndChordError::TSamplerBasedOnParametrizationAndChordError

Source/Runtime/Datasmith/CADKernel/Base/Private/Geo/Sampler/SamplerOnParam.h, строка 24 · function

```
UE::CADKernel::TSamplerBasedOnParametrizationAndChordError::TSamplerBasedOnParametrizationAndChordError(const FLinearBoundary & InBoundary,double InMaxChordError,double InMaxParameterizationError,PolylineType & OutPolyline)
```

AST · строки 24–28

```
25 Инициализирует — : TCurveSamplerAbstract<PolylineType, PointType>(InBoundary, OutPolyline, InMaxChordError) , DesiredParameterizationError(InMaxParameterizationError)
27 Пустое тело функции.
```

<a id="sym-1273896"></a>

## UE::CADKernel::TSamplerBasedOnParametrizationAndChordError::CheckSamplingError

Source/Runtime/Datasmith/CADKernel/Base/Private/Geo/Sampler/SamplerOnParam.h, строка 59 · function

```
int32 UE::CADKernel::TSamplerBasedOnParametrizationAndChordError::CheckSamplingError(int32 FirstIndex,int32 EndIndex)
```

AST · строки 59–127

```
61 Объявляет — const FVector& APoint = this->Sampling.GetPointAt(this->StartSamplingSegmentIndex);
62 Объявляет — double ACoordinate = this->Sampling.Coordinates[this->StartSamplingSegmentIndex];
64 Объявляет — const FVector& BPoint = this->EndStudySegment.Polyline->GetPointAt(this->EndStudySegment.Index);
65 Объявляет — double BCoordinate = this->EndStudySegment.Polyline->Coordinates[this->EndStudySegment.Index];
67 Объявляет — double ABCoordinate = BCoordinate - ACoordinate;
68 Объявляет — FVector ABVector = BPoint - APoint;
70 Объявляет — double MaxChord = 0;
71 Объявляет — double MaxParametrizationError = 0;
73 Цикл — for (int32 Index = FirstIndex; Index < EndIndex; ++Index)
75   Объявляет — const FVector& PointM = this->CandidatePoints.GetPointAt(Index);
77   Объявляет — double CurvilinearAbscise;
78   Объявляет — FVector ProjectedPoint = ProjectPointOnSegment<FVector>(PointM, APoint, BPoint, CurvilinearAbscise, /*bRestrictCoodinateToInside*/ true);
80   Объявляет — double Chord = FVector::Distance(ProjectedPoint, PointM);
81   Объявляет — double AMCoordinate = this->CandidatePoints.Coordinates[Index] - ACoordinate;
82   Объявляет — FVector MApproximate = APoint + (AMCoordinate / ABCoordinate) * ABVector;
83   Объявляет — double ParametrizationError = FVector::Distance(MApproximate, ProjectedPoint);
85   Если (Chord > MaxChord)
87     Записывает в MaxChord значение Chord
90   Если (ParametrizationError > MaxParametrizationError)
92     Записывает в MaxParametrizationError значение ParametrizationError
96 Объявляет — int32 SegmentNumToRespectParametrizationError = (int32)(MaxParametrizationError / DesiredParameterizationError);
97 Если (SegmentNumToRespectParametrizationError > 2)
99   Записывает в SegmentNumToRespectParametrizationError значение (int32)((SegmentNumToRespectParametrizationError - 1) / 2) + 2
102 Объявляет — int32 SegmentNumToRespectChordError = 0;
103 Если (MaxChord < this->DesiredChordError / 4)
108   Возвращает 0
110 Иначе
110   Если (MaxChord < this->DesiredChordError)
113     Записывает в SegmentNumToRespectChordError значение 1
115   Иначе
115     Если (MaxChord < 4 * this->DesiredChordError)
119       Записывает в SegmentNumToRespectChordError значение this->CheckTangentError(APoint, ACoordinate, BPoint, BCoordinate, FirstIndex, EndIndex, this->StartSamplingSegmentIndex)
121     Иначе
123       Записывает в SegmentNumToRespectChordError значение this->CountOfNeededPointsToRespectChordError(APoint, BPoint, MaxChord)
126 Возвращает FMath::Max(SegmentNumToRespectChordError, SegmentNumToRespectParametrizationError)
```

<a id="sym-1273897"></a>

## UE::CADKernel::FSurfacicCurveSamplerOnParam::FSurfacicCurveSamplerOnParam

Source/Runtime/Datasmith/CADKernel/Base/Private/Geo/Sampler/SamplerOnParam.h, строка 136 · function

```
UE::CADKernel::FSurfacicCurveSamplerOnParam::FSurfacicCurveSamplerOnParam(const FRestrictionCurve & InCurve,const FLinearBoundary & InBoundary,double InMaxSagError,double InMaxParameterizationError,FSurfacicPolyline & OutPolyline)
```

AST · строки 136–141

```
137 Инициализирует — : TSamplerBasedOnParametrizationAndChordError<FSurfacicPolyline, FVector>(InBoundary, InMaxSagError, InMaxParameterizationError, OutPolyline) , Surface(*InCurve.GetCarrierSurface()) , Curve(*InCurve.Get2DCurve())
140 Пустое тело функции.
```

<a id="sym-1273898"></a>

## UE::CADKernel::FSurfacicCurveSamplerOnParam::FSurfacicCurveSamplerOnParam

Source/Runtime/Datasmith/CADKernel/Base/Private/Geo/Sampler/SamplerOnParam.h, строка 143 · function

```
UE::CADKernel::FSurfacicCurveSamplerOnParam::FSurfacicCurveSamplerOnParam(const FSurface & InSurface,const FCurve & InCurve,const FLinearBoundary & InBoundary,double InMaxSagError,double InMaxParameterizationError,FSurfacicPolyline & OutPolyline)
```

AST · строки 143–148

```
144 Инициализирует — : TSamplerBasedOnParametrizationAndChordError<FSurfacicPolyline, FVector>(InBoundary, InMaxSagError, InMaxParameterizationError, OutPolyline) , Surface(InSurface) , Curve(InCurve)
147 Пустое тело функции.
```

<a id="sym-1273899"></a>

## UE::CADKernel::FSurfacicCurveSamplerOnParam::EvaluatesNewCandidatePoints

Source/Runtime/Datasmith/CADKernel/Base/Private/Geo/Sampler/SamplerOnParam.h, строка 156 · function

```
void UE::CADKernel::FSurfacicCurveSamplerOnParam::EvaluatesNewCandidatePoints()
```

AST · строки 156–172

```
158 Записывает в CandidatePoints.bWithNormals значение Sampling.bWithNormals
159 Записывает в CandidatePoints.bWithTangent значение Sampling.bWithTangent
160 Если (CandidatePoints.bWithTangent)
162   Объявляет — TArray<FCurvePoint2D> OutPoints;
163   Вызывает Curve.Evaluate2DPoints(CandidatePoints.Coordinates, OutPoints, 1)
164   Вызывает Surface.EvaluatePoints(OutPoints, CandidatePoints)
166 Иначе
168   Вызывает Curve.Evaluate2DPoints(CandidatePoints.Coordinates, CandidatePoints.Points2D)
169   Вызывает Surface.ValidateUVPoints(CandidatePoints.Points2D)
170   Вызывает Surface.EvaluatePoints(CandidatePoints)
```

<a id="sym-1273900"></a>

## UE::CADKernel::FSurfacicCurveSamplerOnParam::GetNotDerivableCoordinates

Source/Runtime/Datasmith/CADKernel/Base/Private/Geo/Sampler/SamplerOnParam.h, строка 174 · function

```
void UE::CADKernel::FSurfacicCurveSamplerOnParam::GetNotDerivableCoordinates(TArray<double> & OutNotDerivableCoordinates)
```

Передаёт управление Curve.FindNotDerivableCoordinates с аргументами Boundary, 2, OutNotDerivableCoordinates. Сам вызов записан как отдельная инструкция.

AST · строки 174–177

```
176 Вызывает Curve.FindNotDerivableCoordinates(Boundary, 2, OutNotDerivableCoordinates)
```

<a id="sym-1273901"></a>

## UE::CADKernel::FCurveSamplerOnParam::FCurveSamplerOnParam

Source/Runtime/Datasmith/CADKernel/Base/Private/Geo/Sampler/SamplerOnParam.h, строка 187 · function

```
UE::CADKernel::FCurveSamplerOnParam::FCurveSamplerOnParam(const FCurve & InCurve,const FLinearBoundary & InBoundary,double InMaxSagError,double InMaxParameterizationError,FPolyline3D & OutPolyline)
```

AST · строки 187–191

```
188 Инициализирует — : TSamplerBasedOnParametrizationAndChordError<FPolyline3D, FVector>(InBoundary, InMaxSagError, InMaxParameterizationError, OutPolyline) , Curve(InCurve)
190 Пустое тело функции.
```

<a id="sym-1273902"></a>

## UE::CADKernel::FCurveSamplerOnParam::EvaluatesNewCandidatePoints

Source/Runtime/Datasmith/CADKernel/Base/Private/Geo/Sampler/SamplerOnParam.h, строка 198 · function

```
void UE::CADKernel::FCurveSamplerOnParam::EvaluatesNewCandidatePoints()
```

Передаёт управление Curve.EvaluatePoints с аргументами CandidatePoints.Coordinates, CandidatePoints.Points. Сам вызов записан как отдельная инструкция.

AST · строки 198–201

```
200 Вызывает Curve.EvaluatePoints(CandidatePoints.Coordinates, CandidatePoints.Points)
```

<a id="sym-1273903"></a>

## UE::CADKernel::FCurveSamplerOnParam::GetNotDerivableCoordinates

Source/Runtime/Datasmith/CADKernel/Base/Private/Geo/Sampler/SamplerOnParam.h, строка 203 · function

```
void UE::CADKernel::FCurveSamplerOnParam::GetNotDerivableCoordinates(TArray<double> & OutNotDerivableCoordinates)
```

Передаёт управление Curve.FindNotDerivableCoordinates с аргументами Boundary, 2, OutNotDerivableCoordinates. Сам вызов записан как отдельная инструкция.

AST · строки 203–206

```
205 Вызывает Curve.FindNotDerivableCoordinates(Boundary, 2, OutNotDerivableCoordinates)
```

<a id="sym-1273904"></a>

## UE::CADKernel::FSurfaceSamplerOnParam::FSurfaceSamplerOnParam

Source/Runtime/Datasmith/CADKernel/Base/Private/Geo/Sampler/SamplerOnParam.h, строка 216 · function

```
UE::CADKernel::FSurfaceSamplerOnParam::FSurfaceSamplerOnParam(const FSurface & InSurface,const FSurfacicBoundary & InBoundary,double InMaxSagError,double InMaxParameterizationError,FPolyline3D & TemporaryPolyline,FCoordinateGrid & OutSampling)
```

AST · строки 216–222

```
217 Инициализирует — : TSamplerBasedOnParametrizationAndChordError<FPolyline3D, FVector>(FLinearBoundary(), InMaxSagError, InMaxParameterizationError, TemporaryPolyline) , Surface(InSurface) , SurfaceBoundary(InBoundary) , SurfaceSampling(OutSampling)
221 Пустое тело функции.
```

<a id="sym-1273905"></a>

## UE::CADKernel::FSurfaceSamplerOnParam::Set

Source/Runtime/Datasmith/CADKernel/Base/Private/Geo/Sampler/SamplerOnParam.h, строка 224 · function

```
void UE::CADKernel::FSurfaceSamplerOnParam::Set(EIso InIsoType,double InIsoCoordinate,const FLinearBoundary & CurveBounds)
```

AST · строки 224–230

```
226 Записывает в IsoType значение InIsoType
227 Вызывает IsoCoordinate.Empty(1)
228 Вызывает IsoCoordinate.Add(InIsoCoordinate)
229 Записывает в Boundary значение CurveBounds
```

<a id="sym-1273906"></a>

## UE::CADKernel::FSurfaceSamplerOnParam::Sample

Source/Runtime/Datasmith/CADKernel/Base/Private/Geo/Sampler/SamplerOnParam.h, строка 232 · function

```
void UE::CADKernel::FSurfaceSamplerOnParam::Sample()
```

AST · строки 232–236

```
234 Вызывает Sample(EIso::IsoU)
235 Вызывает Sample(EIso::IsoV)
```

<a id="sym-1273907"></a>

## UE::CADKernel::FSurfaceSamplerOnParam::Sample

Source/Runtime/Datasmith/CADKernel/Base/Private/Geo/Sampler/SamplerOnParam.h, строка 238 · function

```
void UE::CADKernel::FSurfaceSamplerOnParam::Sample(EIso InIsoType)
```

AST · строки 238–286

```
240 Ветка препроцессора — #ifdef DEBUG_CURVE_SAMPLING
241   Записывает в CurveIndex значение CurveToDisplay - 1
244 Объявляет — double Middle = SurfaceBoundary[InIsoType].GetMiddle();
246 Вызывает Set(InIsoType, Middle, SurfaceBoundary[Other(InIsoType)])
248 Вызывает SamplingInitializing()
249 Вызывает RunSampling()
251 Объявляет — double Step = SurfaceBoundary[InIsoType].Length() / 6;
252 Записывает в IsoCoordinate[0] значение SurfaceBoundary[InIsoType].GetMin()
253 Цикл — for (int32 IsoIndex = 1; IsoIndex < 6; ++IsoIndex)
255   Обновляет IsoCoordinate[0] операцией += с Step
256   Если (IsoIndex == 3)
258     Переходит к следующей итерации — continue;
261   Вызывает Swap(CandidatePoints.Coordinates, Sampling.Coordinates)
262   Вызывает EvaluatesNewCandidatePoints()
263   Вызывает Swap(CandidatePoints.Coordinates, Sampling.Coordinates)
264   Вызывает Swap(CandidatePoints.Points, Sampling.Points)
267   Вызывает CandidatePoints.Coordinates.Empty(Sampling.Coordinates.Num())
269   Цикл — for (int32 Index = 0; Index < Sampling.Coordinates.Num() - 1; ++Index)
271     Объявляет — double UCoord = Sampling.Coordinates[Index] + (Sampling.Coordinates[Index + 1] - Sampling.Coordinates[Index]) * 0.5;
272     Вызывает CandidatePoints.Coordinates.Add(UCoord)
275   Вызывает EvaluatesNewCandidatePoints()
277   Ветка препроцессора — #ifdef DEBUG_CURVE_SAMPLING
278     Записывает в CurveToDisplay значение CurveIndex
279     Вызывает DisplaySampling(CurveIndex == CurveToDisplay, 0)
282   Вызывает RunSampling()
285 Вызывает Swap(SurfaceSampling[Other(InIsoType)], Sampling.Coordinates)
```

<a id="sym-1273908"></a>

## UE::CADKernel::FSurfaceSamplerOnParam::SamplingInitializing

Source/Runtime/Datasmith/CADKernel/Base/Private/Geo/Sampler/SamplerOnParam.h, строка 288 · function

```
void UE::CADKernel::FSurfaceSamplerOnParam::SamplingInitializing()
```

AST · строки 288–334

```
291 Ветка препроцессора — #ifdef DEBUG_CURVE_SAMPLING
292   Операция — ++CurveIndex
294 Вызывает IsOptimalSegments.Empty(100)
295 Вызывает Sampling.Empty(100)
297 Вызывает CandidatePoints.Empty(100)
300 Объявляет — int32 ComplementaryPointOffset = 0;
302 Объявляет — TArray<double> LocalNotDerivableCoordinates;
303 Вызывает GetNotDerivableCoordinates(LocalNotDerivableCoordinates)
304 Вызывает LocalNotDerivableCoordinates.Insert(Boundary.Min, 0)
305 Вызывает LocalNotDerivableCoordinates.Add(Boundary.Max)
307 Записывает в ComplementaryPointOffset значение LocalNotDerivableCoordinates.Num() < 5 ? 5 : 1
309 Вызывает NextCoordinates.Empty(LocalNotDerivableCoordinates.Num() * (ComplementaryPointOffset + 1))
310 Вызывает NextCoordinates.Add(Boundary.Min)
312 Цикл — for (int32 Index = 0; Index < LocalNotDerivableCoordinates.Num() - 1; ++Index)
314   Если (AddIntermediateCoordinates(LocalNotDerivableCoordinates[Index], LocalNotDerivableCoordinates[Index + 1], ComplementaryPointOffset))
316     Вызывает NextCoordinates.Add(LocalNotDerivableCoordinates[Index + 1])
321 Вызывает CandidatePoints.SwapCoordinates(NextCoordinates)
322 Вызывает EvaluatesNewCandidatePoints()
325 Операция — ComplementaryPointOffset++
326 Цикл — for (int32 Index = 0, ISampling = 0; Index < CandidatePoints.Size(); Index += ComplementaryPointOffset, ++ISampling)
328   Вызывает Sampling.EmplaceAt(ISampling, CandidatePoints, Index)
329   Вызывает IsOptimalSegments.Add(false)
331 Вызывает IsOptimalSegments.Pop()
333 Вызывает CandidatePoints.RemoveComplementaryPoints(ComplementaryPointOffset)
```

<a id="sym-1273909"></a>

## UE::CADKernel::FSurfaceSamplerOnParam::GetNotDerivableCoordinates

Source/Runtime/Datasmith/CADKernel/Base/Private/Geo/Sampler/SamplerOnParam.h, строка 350 · function

```
void UE::CADKernel::FSurfaceSamplerOnParam::GetNotDerivableCoordinates(TArray<double> & OutNotDerivableCoordinates)
```

AST · строки 350–362

```
352 Если (!bNotDerivableFound)
354   Вызывает Surface.LinesNotDerivables(Surface.GetBoundary(), 2, NotDerivableCoordinates)
355   Записывает в bNotDerivableFound значение true
358 Объявляет — EIso CurveIso = IsoType == EIso::IsoU ? EIso::IsoV : EIso::IsoU;
359 Объявляет — const TArray<double>& SurfaceIsoNotDerivableCoordinates = NotDerivableCoordinates[CurveIso];
360 Объявляет — double Tolerance = Surface.GetIsoTolerance(CurveIso);
361 Вызывает ArrayUtils::SubArrayWithoutBoundary(SurfaceIsoNotDerivableCoordinates, Boundary, Tolerance, OutNotDerivableCoordinates)
```

<a id="sym-1273910"></a>

## UE::CADKernel::FSurfaceSamplerOnParam::EvaluatesNewCandidatePoints

Source/Runtime/Datasmith/CADKernel/Base/Private/Geo/Sampler/SamplerOnParam.h, строка 364 · function

```
void UE::CADKernel::FSurfaceSamplerOnParam::EvaluatesNewCandidatePoints()
```

AST · строки 364–384

```
366 Если (CandidatePoints.Coordinates.Num() > 0)
368   Объявляет — TArray<double>& UCoordinates = IsoType == EIso::IsoU ? IsoCoordinate : CandidatePoints.Coordinates;
369   Объявляет — TArray<double>& VCoordinates = IsoType == EIso::IsoU ? CandidatePoints.Coordinates : IsoCoordinate;
371   Объявляет — FSurfacicSampling PointGrid;
372   Объявляет — FCoordinateGrid Grid;
374   Вызывает Grid.Swap(UCoordinates, VCoordinates)
375   Вызывает Surface.EvaluatePointGrid(Grid, PointGrid)
376   Вызывает Grid.Swap(UCoordinates, VCoordinates)
378   Вызывает Swap(CandidatePoints.Points, PointGrid.Points3D)
380 Иначе
382   Вызывает CandidatePoints.Points.SetNum(0)
```

<a id="sym-1273911"></a>

## UE::CADKernel::FSurfacicPolyline::FSurfacicPolyline

Source/Runtime/Datasmith/CADKernel/Base/Private/Geo/Sampling/SurfacicPolyline.cpp, строка 16 · function

```
UE::CADKernel::FSurfacicPolyline::FSurfacicPolyline(TSharedRef<FSurface> InCarrierSurface,TSharedRef<FCurve> Curve2D,const double InTolerance)
```

AST · строки 16–23

```
17 Инициализирует — : bWithNormals(true) , bWithTangent(false)
20 Объявляет — FSurfacicCurveSamplerOnParam Sampler(InCarrierSurface.Get(), Curve2D.Get(), Curve2D->GetBoundary(), InTolerance, InTolerance, *this);
21 Вызывает Sampler.Sample()
22 Вызывает BoundingBox.Set(Points2D)
```

<a id="sym-1273912"></a>

## UE::CADKernel::FSurfacicPolyline::FSurfacicPolyline

Source/Runtime/Datasmith/CADKernel/Base/Private/Geo/Sampling/SurfacicPolyline.cpp, строка 25 · function

```
UE::CADKernel::FSurfacicPolyline::FSurfacicPolyline(TSharedRef<FSurface> InCarrierSurface,TSharedRef<FCurve> Curve2D)
```

AST · строки 25–28

```
26 Инициализирует — : FSurfacicPolyline(InCarrierSurface, Curve2D, InCarrierSurface->Get3DTolerance())
27 Пустое тело функции.
```

<a id="sym-1273913"></a>

## UE::CADKernel::FSurfacicPolyline::FSurfacicPolyline

Source/Runtime/Datasmith/CADKernel/Base/Private/Geo/Sampling/SurfacicPolyline.cpp, строка 30 · function

```
UE::CADKernel::FSurfacicPolyline::FSurfacicPolyline(TSharedRef<FSurface> InCarrierSurface,TSharedRef<FCurve> Curve2D,const double ChordTolerance,const double ParamTolerance,bool bInWithNormals,bool bInWithTangents)
```

AST · строки 30–37

```
31 Инициализирует — : bWithNormals(bInWithNormals) , bWithTangent(bInWithTangents)
34 Объявляет — FSurfacicCurveSamplerOnParam Sampler(InCarrierSurface.Get(), Curve2D.Get(), Curve2D->GetBoundary(), ChordTolerance, ParamTolerance, *this);
35 Вызывает Sampler.Sample()
36 Вызывает BoundingBox.Set(Points2D)
```

<a id="sym-1273914"></a>

## UE::CADKernel::FSurfacicPolyline::CheckIfDegenerated

Source/Runtime/Datasmith/CADKernel/Base/Private/Geo/Sampling/SurfacicPolyline.cpp, строка 39 · function

```
void UE::CADKernel::FSurfacicPolyline::CheckIfDegenerated(const double Tolerance3D,const FSurfacicTolerance & ToleranceIso,const FLinearBoundary & Boudary,bool & bDegeneration2D,bool & bDegeneration3D,double & Length3D) const
```

AST · строки 39–68

```
41 Объявляет — TPolylineApproximator<FVector> Approximator(Coordinates, Points3D);
42 Объявляет — int32 BoundaryIndices[2];
43 Вызывает Approximator.GetStartEndIndex(Boudary, BoundaryIndices)
45 Объявляет — TPolylineApproximator<FVector> Approximator3D(Coordinates, Points3D);
46 Записывает в Length3D значение Approximator3D.ComputeLengthOfSubPolyline(BoundaryIndices, Boudary)
48 Если (!FMath::IsNearlyZero(Length3D, Tolerance3D))
50   Записывает в bDegeneration3D значение false
51   Записывает в bDegeneration2D значение false
52   Завершает вызов без значения
55 Записывает в bDegeneration3D значение true
56 Записывает в Length3D значение 0.
63 Объявляет — FAABB2D Aabb;
64 Объявляет — TPolylineApproximator<FVector2d> Approximator2D(Coordinates, Points2D);
65 Операция — Approximator2D.ComputeBoundingBox<2>(BoundaryIndices, Boudary, Aabb)
67 Записывает в bDegeneration2D значение (Aabb.GetSize(0) < ToleranceIso[EIso::IsoU] && Aabb.GetSize(1) < ToleranceIso[EIso::IsoV])
```

<a id="sym-1273915"></a>

## UE::CADKernel::FSurfacicPolyline::GetExtremities

Source/Runtime/Datasmith/CADKernel/Base/Private/Geo/Sampling/SurfacicPolyline.cpp, строка 70 · function

```
void UE::CADKernel::FSurfacicPolyline::GetExtremities(const FLinearBoundary & InBoundary,const double Tolerance3D,const FSurfacicTolerance & MinToleranceIso,FSurfacicCurveExtremities & Extremities) const
```

AST · строки 70–90

```
72 Объявляет — FDichotomyFinder Finder(Coordinates);
73 Объявляет — const int32 StartIndex = Finder.Find(InBoundary.Min);
74 Объявляет — const int32 EndIndex = Finder.Find(InBoundary.Max);
76 Записывает в Extremities[0].Point2D значение PolylineTools::ComputePoint(Coordinates, Points2D, StartIndex, InBoundary.Min)
77 Записывает в Extremities[0].Point значение PolylineTools::ComputePoint(Coordinates, Points3D, StartIndex, InBoundary.Min)
78 Записывает в Extremities[0].Tolerance значение ComputeTolerance(Tolerance3D, MinToleranceIso, StartIndex)
80 Записывает в Extremities[1].Point2D значение PolylineTools::ComputePoint(Coordinates, Points2D, EndIndex, InBoundary.Max)
81 Записывает в Extremities[1].Point значение PolylineTools::ComputePoint(Coordinates, Points3D, EndIndex, InBoundary.Max)
82 Если (EndIndex == StartIndex)
84   Записывает в Extremities[1].Tolerance значение Extremities[0].Tolerance
86 Иначе
88   Записывает в Extremities[1].Tolerance значение ComputeTolerance(Tolerance3D, MinToleranceIso, EndIndex)
```

<a id="sym-1273916"></a>

## UE::CADKernel::FSurfacicPolyline::ComputeIntersectionsWithIsos

Source/Runtime/Datasmith/CADKernel/Base/Private/Geo/Sampling/SurfacicPolyline.cpp, строка 92 · function

```
void UE::CADKernel::FSurfacicPolyline::ComputeIntersectionsWithIsos(const FLinearBoundary & InBoundary,const TArray<double> & IsoCoordinates,const EIso IsoType,const FSurfacicTolerance & ToleranceIso,TArray<double> & Intersection) const
```

AST с фрагментами · строки 92–219

```
94 Фрагмент с неоднозначным синтаксисом — TRACE_CPUPROFILER_EVENT_SCOPE(UE::CADKernel::FSurfacicPolyline::ComputeIntersectionsWithIsos) const
96 Объявляет — double SurfaceIsoTolerance = ToleranceIso[IsoType];
98 Если (BoundingBox.Length(IsoType) < SurfaceIsoTolerance)
101   Завершает вызов без значения
104 Объявляет — const int32 IsoCoordinateCount = IsoCoordinates.Num();
105 Вызывает Intersection.Reserve(IsoCoordinateCount + Coordinates.Num())
107 Объявляет — double LastIntersection = UE_MAX_FLT;
109 Объявляет — TFunction<void(double, double, int32, double)> InsertIntersection;
110 Записывает в InsertIntersection значение [this, &Intersection, &LastIntersection](double Start, double End, int32 SegmentIndex, double IsoCoordinate) -> void { const double LocalCoord = (IsoCoordinate - Start) / (End - Start); double EdgeCoord = this->Coordinates[SegmentIndex] + (LocalCoord * (this->Coordinates[SegmentIndex + 1] - this->Coordinates[SegmentIndex])); if (!FMath::IsNearlyEqual(EdgeCoord, LastIntersection)) { Intersection.Add(EdgeCoord); } }
123 Объявляет — TFunction<int32(double)> FindIsoCoordinateIndex;
124 Записывает в FindIsoCoordinateIndex значение [&IsoCoordinates, &SurfaceIsoTolerance, &IsoCoordinateCount](double Value) -> int32 { // #cad_kernel: Algo::LowerBound ??? int32 Index = 0; const double IsoValueStartMinusTol = Value - SurfaceIsoTolerance; for (; Index < IsoCoordinateCount - 1 && IsoValueStartMinusTol > IsoCoordinates[Index]; ++Index); return Index; }
134 Цикл — for (int32 Index = 0, NextIndex = 1; NextIndex < Points2D.Num(); ++NextIndex, ++Index)
140   Если (Coordinates[NextIndex] < InBoundary.GetMin())
142     Переходит к следующей итерации — continue;
146   Если (Coordinates[Index] > InBoundary.GetMax())
148     Выходит из ближайшего цикла или switch — break;
152   Объявляет — const double IsoValueStart = Points2D[Index][IsoType];
153   Объявляет — const double IsoValueEnd = Points2D[NextIndex][IsoType];
156   Если (FMath::IsNearlyEqual(IsoValueStart, IsoValueEnd, SurfaceIsoTolerance))
158     Переходит к следующей итерации — continue;
161   Объявляет — int32 IsoCoordinateIndex = FindIsoCoordinateIndex(IsoValueStart);
165   Если (FMath::IsNearlyEqual(IsoValueStart, IsoCoordinates[IsoCoordinateIndex], SurfaceIsoTolerance))
167     Вызывает Intersection.Add(Coordinates[Index])
168     Записывает в LastIntersection значение Intersection.Last()
172   Если (IsoValueStart < IsoValueEnd)
177     Объявляет — const double IsoValueEndMinusTol = IsoValueEnd - SurfaceIsoTolerance;
178     Цикл — for (++IsoCoordinateIndex; IsoCoordinateIndex < IsoCoordinateCount && IsoCoordinates[IsoCoordinateIndex] < IsoValueEndMinusTol; ++IsoCoordinateIndex)
180       Вызывает InsertIntersection(IsoValueStart, IsoValueEnd, Index, IsoCoordinates[IsoCoordinateIndex])
181       Записывает в LastIntersection значение Intersection.Last()
185   Иначе
185     Если (IsoCoordinateIndex > 0)
190       Объявляет — const double IsoValueEndMinusTol = IsoValueEnd + SurfaceIsoTolerance;
191       Цикл — for (--IsoCoordinateIndex; IsoCoordinateIndex >= 0 && IsoCoordinates[IsoCoordinateIndex] > IsoValueEndMinusTol; --IsoCoordinateIndex)
193         Вызывает InsertIntersection(IsoValueStart, IsoValueEnd, Index, IsoCoordinates[IsoCoordinateIndex])
194         Записывает в LastIntersection значение Intersection.Last()
199     Иначе
201       Вызывает InsertIntersection(IsoValueStart, IsoValueEnd, Index, IsoCoordinates[IsoCoordinateIndex])
202       Записывает в LastIntersection значение Intersection.Last()
208 Объявляет — const double IsoValue = Points2D.Last()[IsoType];
210 Объявляет — int32 IsoCoordinateIndex = FindIsoCoordinateIndex(IsoValue);
214 Если (FMath::IsNearlyEqual(IsoValue, IsoCoordinates[IsoCoordinateIndex], SurfaceIsoTolerance))
216   Вызывает Intersection.Add(Coordinates.Last())
```

<a id="sym-1273917"></a>

## UE::CADKernel::FSurfacicPolyline::ComputeIntersectionsWithIsos::__anon46f1cc730102

Source/Runtime/Datasmith/CADKernel/Base/Private/Geo/Sampling/SurfacicPolyline.cpp, строка 111 · function

```
void UE::CADKernel::FSurfacicPolyline::ComputeIntersectionsWithIsos::__anon46f1cc730102(double Start, double End, int32 SegmentIndex, double IsoCoordinate)
```

Лямбда AST · строки 111–119

```
110 Захват лямбды — [this, &Intersection, &LastIntersection]
112 Объявляет — const double LocalCoord = (IsoCoordinate - Start) / (End - Start);
113 Объявляет — double EdgeCoord = this->Coordinates[SegmentIndex] + (LocalCoord * (this->Coordinates[SegmentIndex + 1] - this->Coordinates[SegmentIndex]));
115 Если (!FMath::IsNearlyEqual(EdgeCoord, LastIntersection))
117   Вызывает Intersection.Add(EdgeCoord)
```

<a id="sym-1273918"></a>

## UE::CADKernel::FSurfacicPolyline::ComputeIntersectionsWithIsos::__anon46f1cc730202

Source/Runtime/Datasmith/CADKernel/Base/Private/Geo/Sampling/SurfacicPolyline.cpp, строка 125 · function

```
int32 UE::CADKernel::FSurfacicPolyline::ComputeIntersectionsWithIsos::__anon46f1cc730202(double Value)
```

Лямбда AST · строки 125–132

```
124 Захват лямбды — [&IsoCoordinates, &SurfaceIsoTolerance, &IsoCoordinateCount]
127 Объявляет — int32 Index = 0;
128 Объявляет — const double IsoValueStartMinusTol = Value - SurfaceIsoTolerance;
129 Цикл — for (; Index < IsoCoordinateCount - 1 && IsoValueStartMinusTol > IsoCoordinates[Index]; ++Index)
129   Операция — ;
131 Возвращает Index
```

<a id="sym-1273919"></a>

## UE::CADKernel::FSurfacicSampling::Count

Source/Runtime/Datasmith/CADKernel/Base/Private/Geo/Sampling/SurfacicSampling.h, строка 20 · function

```
int32 UE::CADKernel::FSurfacicSampling::Count()
```

Возвращает результат Points3D.Num без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 20–23

```
22 Возвращает Points3D.Num()
```

<a id="sym-1273920"></a>

## UE::CADKernel::FSurfacicSampling::SetNum

Source/Runtime/Datasmith/CADKernel/Base/Private/Geo/Sampling/SurfacicSampling.h, строка 25 · function

```
void UE::CADKernel::FSurfacicSampling::SetNum(int32 Number)
```

AST · строки 25–33

```
27 Вызывает Points2D.SetNum(Number)
28 Вызывает Points3D.SetNum(Number)
29 Если (bWithNormals)
31   Вызывает Normals.SetNum(Number)
```

<a id="sym-1273921"></a>

## UE::CADKernel::FSurfacicSampling::Reserve

Source/Runtime/Datasmith/CADKernel/Base/Private/Geo/Sampling/SurfacicSampling.h, строка 35 · function

```
void UE::CADKernel::FSurfacicSampling::Reserve(int32 Number)
```

AST · строки 35–43

```
37 Вызывает Points2D.Empty(Number)
38 Вызывает Points3D.Empty(Number)
39 Если (bWithNormals)
41   Вызывает Normals.Empty(Number)
```

<a id="sym-1273922"></a>

## UE::CADKernel::FSurfacicSampling::NormalizeNormals

Source/Runtime/Datasmith/CADKernel/Base/Private/Geo/Sampling/SurfacicSampling.h, строка 45 · function

```
void UE::CADKernel::FSurfacicSampling::NormalizeNormals()
```

AST · строки 45–51

```
47 Перебор — for (FVector3f& Normal : Normals)
49   Вызывает Normal.Normalize()
```

<a id="sym-1273923"></a>

## UE::CADKernel::FSurfacicSampling::Set2DCoordinates

Source/Runtime/Datasmith/CADKernel/Base/Private/Geo/Sampling/SurfacicSampling.h, строка 53 · function

```
void UE::CADKernel::FSurfacicSampling::Set2DCoordinates(const FCoordinateGrid & Coordinates)
```

AST · строки 53–63

```
55 Вызывает Reserve(Coordinates.Count())
56 Перебор — for (double VCoord : Coordinates[EIso::IsoV])
58   Перебор — for (double UCoord : Coordinates[EIso::IsoU])
60     Вызывает Points2D.Emplace(UCoord, VCoord)
```

<a id="sym-1273924"></a>

## UE::CADKernel::FBezierSurface::EvaluatePoint

Source/Runtime/Datasmith/CADKernel/Base/Private/Geo/Surfaces/BezierSurface.cpp, строка 12 · function

```
void UE::CADKernel::FBezierSurface::EvaluatePoint(const FVector2d & InPoint2D,FSurfacicPoint & OutPoint3D,int32 InDerivativeOrder) const
```

AST · строки 12–164

```
14 Объявляет — TArray<FVector> VCurvePoles;
15 Объявляет — TArray<FVector> VCurveUGradient;
16 Объявляет — TArray<FVector> VCurveULaplacian;
18 Вызывает VCurvePoles.SetNum(VPoleNum)
20 Записывает в OutPoint3D.DerivativeOrder значение InDerivativeOrder
22 Если (InDerivativeOrder > 0)
24   Вызывает VCurveUGradient.Init(FVector::ZeroVector, VPoleNum)
27 Если (InDerivativeOrder > 1)
29   Вызывает VCurveULaplacian.SetNum(VPoleNum)
33 Объявляет — double Coordinate = InPoint2D.X;
35 Объявляет — TArray<FVector> UAuxiliaryPoles;
36 Вызывает UAuxiliaryPoles.SetNum(UPoleNum)
38 Объявляет — TArray<FVector> UAuxiliaryGradient;
39 Объявляет — TArray<FVector> UAuxiliaryLaplacian;
42 Цикл — for (int32 Vndex = 0, PoleIndex = 0; Vndex < VPoleNum; Vndex++, PoleIndex += UPoleNum)
44   Вызывает UAuxiliaryPoles.Empty(UPoleNum)
45   Вызывает UAuxiliaryPoles.Append(Poles.GetData() + PoleIndex, UPoleNum)
47   Если (InDerivativeOrder > 0)
49     Вызывает UAuxiliaryGradient.Init(FVector::ZeroVector, UPoleNum)
51   Если (InDerivativeOrder > 1)
53     Вызывает UAuxiliaryLaplacian.Init(FVector::ZeroVector, UPoleNum)
57   Цикл — for (int32 Undex = UPoleNum - 2; Undex >= 0; Undex--)
59     Цикл — for (int32 Index = 0; Index <= Undex; Index++)
61       Объявляет — const FVector PointI = UAuxiliaryPoles[Index];
62       Объявляет — const FVector& PointB = UAuxiliaryPoles[Index + 1];
63       Объявляет — const FVector VectorIB = PointB - PointI;
65       Записывает в UAuxiliaryPoles[Index] значение PointI + VectorIB * Coordinate
66       Если (InDerivativeOrder > 0)
68         Объявляет — const FVector GradientI = UAuxiliaryGradient[Index];
69         Объявляет — const FVector& GradientB = UAuxiliaryGradient[Index + 1];
70         Объявляет — const FVector VectorGradientIB = GradientB - GradientI;
72         Записывает в UAuxiliaryGradient[Index] значение GradientI + VectorGradientIB * Coordinate + VectorIB
73         Если (InDerivativeOrder > 1)
76           Записывает в UAuxiliaryLaplacian[Index] значение PolylineTools::LinearInterpolation(UAuxiliaryLaplacian, Index, Coordinate) + 2.0 * VectorGradientIB
83   Записывает в VCurvePoles[Vndex] значение UAuxiliaryPoles[0]
84   Если (InDerivativeOrder > 0)
86     Записывает в VCurveUGradient[Vndex] значение UAuxiliaryGradient[0]
88     Если (InDerivativeOrder > 1)
90       Записывает в VCurveULaplacian[Vndex] значение UAuxiliaryLaplacian[0]
96 Объявляет — TArray<FVector> VAuxiliaryGradient;
97 Объявляет — TArray<FVector> UVAuxiliaryLaplacian;
98 Объявляет — TArray<FVector> VVAuxiliaryLaplacian;
99 Если (InDerivativeOrder > 0)
101   Вызывает VAuxiliaryGradient.Init(FVector::ZeroVector, VPoleNum)
102   Если (InDerivativeOrder > 1)
104     Вызывает VVAuxiliaryLaplacian.Init(FVector::ZeroVector, VPoleNum)
105     Вызывает UVAuxiliaryLaplacian.Init(FVector::ZeroVector, VPoleNum)
109 Объявляет — double Coordinate = InPoint2D.Y;
112 Цикл — for (int32 Vndex = VPoleNum - 2; Vndex >= 0; Vndex--)
114   Цикл — for (int32 Index = 0; Index <= Vndex; Index++)
116     Объявляет — const FVector PointI = VCurvePoles[Index];
117     Объявляет — const FVector& PointB = VCurvePoles[Index + 1];
118     Объявляет — const FVector VectorIB = PointB - PointI;
119     Записывает в VCurvePoles[Index] значение PointI + VectorIB * Coordinate
121     Если (InDerivativeOrder > 0)
123       Объявляет — const FVector UGradientI = VCurveUGradient[Index];
124       Объявляет — const FVector& UGradientB = VCurveUGradient[Index + 1];
125       Объявляет — const FVector VectorUGradientIB = UGradientB - UGradientI;
127       Записывает в VCurveUGradient[Index] значение UGradientI + VectorUGradientIB * Coordinate
129       Объявляет — const FVector VGradientI = VAuxiliaryGradient[Index];
130       Объявляет — const FVector& VGradientB = VAuxiliaryGradient[Index + 1];
131       Объявляет — const FVector VectorVGradientIB = VGradientB - VGradientI;
133       Записывает в VAuxiliaryGradient[Index] значение VGradientI + VectorVGradientIB * Coordinate + VectorIB
135       Если (InDerivativeOrder > 1)
138         Записывает в UVAuxiliaryLaplacian[Index] значение PolylineTools::LinearInterpolation(UVAuxiliaryLaplacian, Index, Coordinate) + VectorUGradientIB
141         Записывает в VCurveULaplacian[Index] значение PolylineTools::LinearInterpolation(VCurveULaplacian, Index, Coordinate)
144         Записывает в VVAuxiliaryLaplacian[Index] значение PolylineTools::LinearInterpolation(VVAuxiliaryLaplacian, Index, Coordinate) + 2.0 * VectorVGradientIB
144         Операция — ;
150 Записывает в OutPoint3D.Point значение VCurvePoles[0]
152 Если (InDerivativeOrder > 0)
154   Записывает в OutPoint3D.GradientU значение VCurveUGradient[0]
155   Записывает в OutPoint3D.GradientV значение VAuxiliaryGradient[0]
158 Если (InDerivativeOrder > 1)
160   Записывает в OutPoint3D.LaplacianU значение VCurveULaplacian[0]
161   Записывает в OutPoint3D.LaplacianV значение VVAuxiliaryLaplacian[0]
162   Записывает в OutPoint3D.LaplacianUV значение UVAuxiliaryLaplacian[0]
```

<a id="sym-1273925"></a>

## UE::CADKernel::FBezierSurface::Presample

Source/Runtime/Datasmith/CADKernel/Base/Private/Geo/Surfaces/BezierSurface.cpp, строка 166 · function

```
void UE::CADKernel::FBezierSurface::Presample(const FSurfacicBoundary & InBoundaries,FCoordinateGrid & Coordinates)
```

Передаёт управление ensureCADKernel с аргументами false. Сам вызов записан как отдельная инструкция.

AST · строки 166–169

```
168 Вызывает ensureCADKernel(false)
```

<a id="sym-1273926"></a>

## UE::CADKernel::FBezierSurface::ApplyMatrix

Source/Runtime/Datasmith/CADKernel/Base/Private/Geo/Surfaces/BezierSurface.cpp, строка 171 · function

```
TSharedPtr<FEntityGeom> UE::CADKernel::FBezierSurface::ApplyMatrix(const FMatrixH & InMatrix) const
```

AST · строки 171–180

```
173 Объявляет — TArray<FVector> TransformedPoles;
174 Вызывает TransformedPoles.Reserve(Poles.Num())
175 Перебор — for (const FVector& Pole : Poles)
177   Вызывает TransformedPoles.Emplace(InMatrix.Multiply(Pole))
179 Возвращает FEntity::MakeShared<FBezierSurface>(Tolerance3D, UDegre, VDegre, TransformedPoles)
```

<a id="sym-1273927"></a>

## UE::CADKernel::FBezierSurface::GetInfo

Source/Runtime/Datasmith/CADKernel/Base/Private/Geo/Surfaces/BezierSurface.cpp, строка 183 · function

```
FInfoEntity & UE::CADKernel::FBezierSurface::GetInfo(FInfoEntity & Info) const
```

Границы Ctags · строки 183–188

```
185 Возвращает FSurface::GetInfo(Info).Add(TEXT("degre U"), UDegre) .Add(TEXT("degre V"), VDegre) .Add(TEXT("poles"), Poles)
```

<a id="sym-1273928"></a>

## UE::CADKernel::FBezierSurface::FBezierSurface

Source/Runtime/Datasmith/CADKernel/Base/Private/Geo/Surfaces/BezierSurface.h, строка 24 · function

```
UE::CADKernel::FBezierSurface::FBezierSurface(const double InToleranceGeometric,int32 InUDegre,int32 InVDegre,const TArray<FVector> & InPoles)
```

AST · строки 24–34

```
25 Инициализирует — : FSurface(InToleranceGeometric) , UDegre(InUDegre) , VDegre(InVDegre) , UPoleNum(InUDegre + 1) , VPoleNum(InVDegre + 1) , Poles(InPoles)
32 Вызывает ensureCADKernel((UDegre + 1) * (VDegre + 1) == Poles.Num())
33 Вызывает ComputeDefaultMinToleranceIso()
```

<a id="sym-1273929"></a>

## UE::CADKernel::FBezierSurface::FBezierSurface

Source/Runtime/Datasmith/CADKernel/Base/Private/Geo/Surfaces/BezierSurface.h, строка 36 · prototype

```
UE::CADKernel::FBezierSurface::FBezierSurface()
```

Явное объявление · строки 36–36

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-1273930"></a>

## UE::CADKernel::FBezierSurface::Serialize

Source/Runtime/Datasmith/CADKernel/Base/Private/Geo/Surfaces/BezierSurface.h, строка 40 · function

```
void UE::CADKernel::FBezierSurface::Serialize(FCADKernelArchive & Ar)
```

AST · строки 40–48

```
42 Вызывает FSurface::Serialize(Ar)
43 Операция — Ar << UDegre
44 Операция — Ar << VDegre
45 Операция — Ar << UPoleNum
46 Операция — Ar << VPoleNum
47 Вызывает Ar.Serialize(Poles)
```

<a id="sym-1273931"></a>

## UE::CADKernel::FBezierSurface::GetSurfaceType

Source/Runtime/Datasmith/CADKernel/Base/Private/Geo/Surfaces/BezierSurface.h, строка 50 · function

```
ESurface UE::CADKernel::FBezierSurface::GetSurfaceType() const
```

AST · строки 50–53

```
52 Возвращает ESurface::Bezier
```

<a id="sym-1273932"></a>

## UE::CADKernel::FBezierSurface::GetUDegree

Source/Runtime/Datasmith/CADKernel/Base/Private/Geo/Surfaces/BezierSurface.h, строка 55 · function

```
int32 UE::CADKernel::FBezierSurface::GetUDegree() const
```

AST · строки 55–58

```
57 Возвращает UDegre
```

<a id="sym-1273933"></a>

## UE::CADKernel::FBezierSurface::GetVDegree

Source/Runtime/Datasmith/CADKernel/Base/Private/Geo/Surfaces/BezierSurface.h, строка 60 · function

```
int32 UE::CADKernel::FBezierSurface::GetVDegree() const
```

AST · строки 60–63

```
62 Возвращает VDegre
```

<a id="sym-1273934"></a>

## UE::CADKernel::FBezierSurface::GetPoles

Source/Runtime/Datasmith/CADKernel/Base/Private/Geo/Surfaces/BezierSurface.h, строка 65 · function

```
const TArray<FVector> & UE::CADKernel::FBezierSurface::GetPoles() const
```

Границы Ctags · строки 65–68

```
67 Возвращает Poles
```

<a id="sym-1273935"></a>

## UE::CADKernel::FBezierSurface::ApplyMatrix

Source/Runtime/Datasmith/CADKernel/Base/Private/Geo/Surfaces/BezierSurface.h, строка 70 · prototype

```
TSharedPtr<FEntityGeom> UE::CADKernel::FBezierSurface::ApplyMatrix(const FMatrixH & InMatrix) const
```

[Разбор связанной реализации](symbols-1274.md#sym-1273926)

<a id="sym-1273936"></a>

## UE::CADKernel::FBezierSurface::EvaluatePoint

Source/Runtime/Datasmith/CADKernel/Base/Private/Geo/Surfaces/BezierSurface.h, строка 72 · prototype

```
void UE::CADKernel::FBezierSurface::EvaluatePoint(const FVector2d & InSurfacicCoordinate,FSurfacicPoint & OutPoint3D,int32 InDerivativeOrder=0) const
```

[Разбор связанной реализации](symbols-1274.md#sym-1273924)

<a id="sym-1273937"></a>

## UE::CADKernel::FBezierSurface::Presample

Source/Runtime/Datasmith/CADKernel/Base/Private/Geo/Surfaces/BezierSurface.h, строка 74 · prototype

```
void UE::CADKernel::FBezierSurface::Presample(const FSurfacicBoundary & InBoundaries,FCoordinateGrid & OutCoordinates)
```

[Разбор связанной реализации](symbols-1274.md#sym-1273925)

<a id="sym-1273938"></a>

## UE::CADKernel::FBezierSurface::GetInfo

Source/Runtime/Datasmith/CADKernel/Base/Private/Geo/Surfaces/BezierSurface.h, строка 77 · prototype

```
FInfoEntity & UE::CADKernel::FBezierSurface::GetInfo(FInfoEntity &) const
```

[Разбор связанной реализации](symbols-1274.md#sym-1273927)

<a id="sym-1273939"></a>

## UE::CADKernel::FCompositeSurface::FCompositeSurface

Source/Runtime/Datasmith/CADKernel/Base/Private/Geo/Surfaces/CompositeSurface.cpp, строка 11 · function

```
UE::CADKernel::FCompositeSurface::FCompositeSurface(const double InToleranceGeometric,int32 USurfaceNum,int32 VSurfaceNum,const TArray<double> & UCoordinates,const TArray<double> & VCoordinates,const TArray<TSharedPtr<FSurface>> & InSurfaces)
```

AST · строки 11–28

```
12 Инициализирует — : FSurface(InToleranceGeometric) , Surfaces(InSurfaces)
15 Вызывает ensureCADKernel(USurfaceNum * VSurfaceNum == (int32)InSurfaces.Num())
17 Вызывает NativeUVBoundaries.Reserve(InSurfaces.Num())
19 Записывает в GlobalCoordinates[EIso::IsoU] значение UCoordinates
20 Записывает в GlobalCoordinates[EIso::IsoV] значение VCoordinates
22 Перебор — for (const TSharedPtr<FSurface>& Surface : InSurfaces)
24   Объявляет — const FSurfacicBoundary& Bounds = Surface->GetBoundary();
25   Вызывает NativeUVBoundaries.Emplace(Bounds)
27 Вызывает ComputeDefaultMinToleranceIso()
```

<a id="sym-1273940"></a>

## UE::CADKernel::FCompositeSurface::InitBoundary

Source/Runtime/Datasmith/CADKernel/Base/Private/Geo/Surfaces/CompositeSurface.cpp, строка 30 · function

```
void UE::CADKernel::FCompositeSurface::InitBoundary()
```

AST · строки 30–36

```
32 Записывает в Boundary[EIso::IsoU].Min значение GlobalCoordinates[EIso::IsoU][0]
33 Записывает в Boundary[EIso::IsoV].Min значение GlobalCoordinates[EIso::IsoV][0]
34 Записывает в Boundary[EIso::IsoU].Max значение GlobalCoordinates[EIso::IsoU][GetSurfNum(EIso::IsoU)]
35 Записывает в Boundary[EIso::IsoV].Max значение GlobalCoordinates[EIso::IsoV][GetSurfNum(EIso::IsoV)]
```

<a id="sym-1273941"></a>

## UE::CADKernel::FCompositeSurface::LinesNotDerivables

Source/Runtime/Datasmith/CADKernel/Base/Private/Geo/Surfaces/CompositeSurface.cpp, строка 39 · function

```
void UE::CADKernel::FCompositeSurface::LinesNotDerivables(const FSurfacicBoundary & Bounds,int32 InDerivativeOrder,FCoordinateGrid & OutNotDerivableCoordinates) const
```

AST · строки 39–71

```
41 Цикл — for (int32 Iso = EIso::IsoU; Iso <= EIso::IsoV; Iso++)
43   Цикл — for (int32 i = 0; i < GlobalCoordinates[Iso].Num(); i++)
45     Вызывает OutNotDerivableCoordinates[(EIso) Iso].Add(GlobalCoordinates[Iso][i])
49 Объявляет — int32 SurfaceIndex = 0;
50 Перебор — for (const TSharedPtr<FSurface>& Surface : Surfaces)
52   Объявляет — FCoordinateGrid SurfaceNotDerivableCoordinates;
53   Вызывает Surface->LinesNotDerivables(InDerivativeOrder, SurfaceNotDerivableCoordinates)
55   Цикл — for (int32 Iso = EIso::IsoU; Iso <= EIso::IsoV; Iso++)
57     Перебор — for (double Coord : SurfaceNotDerivableCoordinates[(EIso) Iso])
59       Вызывает OutNotDerivableCoordinates[(EIso) Iso].Add(LocalToGlobalCoordinate(SurfaceIndex, Coord, (EIso) Iso))
63   Операция — SurfaceIndex++
66 Цикл — for (int32 Iso = EIso::IsoU; Iso <= EIso::IsoV; Iso++)
68   Вызывает Algo::Sort(OutNotDerivableCoordinates[(EIso)Iso])
69   Вызывает ArrayUtils::RemoveDuplicates(OutNotDerivableCoordinates[(EIso)Iso], GetIsoTolerances()[Iso])
```

<a id="sym-1273942"></a>

## UE::CADKernel::FCompositeSurface::EvaluatePoint

Source/Runtime/Datasmith/CADKernel/Base/Private/Geo/Surfaces/CompositeSurface.cpp, строка 73 · function

```
void UE::CADKernel::FCompositeSurface::EvaluatePoint(const FVector2d & InSurfacicCoordinate,FSurfacicPoint & OutPoint3D,int32 InDerivativeOrder) const
```

AST · строки 73–96

```
75 Объявляет — FVector2d Coordinate = InSurfacicCoordinate;
77 Вызывает Boundary.MoveInsideIfNot(Coordinate)
79 Объявляет — FVector2d Point2DPatch;
80 Объявляет — FDichotomyFinder FinderU(GlobalCoordinates[EIso::IsoU]);
81 Объявляет — int32 PatchUIndex = FinderU.Find(Coordinate.X);
82 Записывает в Point2DPatch.X значение (Coordinate.X - GlobalCoordinates[EIso::IsoU][PatchUIndex]) / (GlobalCoordinates[EIso::IsoU][PatchUIndex + 1] - GlobalCoordinates[EIso::IsoU][PatchUIndex])
84 Объявляет — FDichotomyFinder FinderV(GlobalCoordinates[EIso::IsoV]);
85 Объявляет — int32 PatchVIndex = FinderV.Find(Coordinate.Y);
86 Записывает в Point2DPatch.Y значение (Coordinate.Y - GlobalCoordinates[EIso::IsoV][PatchVIndex]) / (GlobalCoordinates[EIso::IsoV][PatchVIndex + 1] - GlobalCoordinates[EIso::IsoV][PatchVIndex])
88 Объявляет — int32 SurfaceIndex = PatchVIndex * GetSurfNum(EIso::IsoU) + PatchUIndex;
90 Вызывает ensureCADKernel(SurfaceIndex == Surfaces.Num())
92 Записывает в Point2DPatch.X значение NativeUVBoundaries[SurfaceIndex][EIso::IsoU].GetAt(Point2DPatch.X)
93 Записывает в Point2DPatch.Y значение NativeUVBoundaries[SurfaceIndex][EIso::IsoV].GetAt(Point2DPatch.Y)
95 Вызывает Surfaces[SurfaceIndex]->EvaluatePoint(Point2DPatch, OutPoint3D, InDerivativeOrder)
```

<a id="sym-1273943"></a>

## UE::CADKernel::FCompositeSurface::Presample

Source/Runtime/Datasmith/CADKernel/Base/Private/Geo/Surfaces/CompositeSurface.cpp, строка 98 · function

```
void UE::CADKernel::FCompositeSurface::Presample(const FSurfacicBoundary & InBoundaries,FCoordinateGrid & Coordinates)
```

Передаёт управление ensureCADKernel с аргументами false. Сам вызов записан как отдельная инструкция.

AST · строки 98–101

```
100 Вызывает ensureCADKernel(false)
```

<a id="sym-1273944"></a>

## UE::CADKernel::FCompositeSurface::LocalToGlobalCoordinate

Source/Runtime/Datasmith/CADKernel/Base/Private/Geo/Surfaces/CompositeSurface.cpp, строка 103 · function

```
double UE::CADKernel::FCompositeSurface::LocalToGlobalCoordinate(int32 SurfaceIndex,double Coordinate,EIso Iso) const
```

AST · строки 103–114

```
105 Вызывает ensureCADKernel(!(RealCompare(Coordinate, NativeUVBoundaries[SurfaceIndex][Iso].Min) < 0 || RealCompare(Coordinate, NativeUVBoundaries[SurfaceIndex][Iso].Max) > 0))
107 Объявляет — double GlobalCoord = (Coordinate - NativeUVBoundaries[SurfaceIndex][Iso].Min);
108 Если (!FMath::IsNearlyZero(NativeUVBoundaries[SurfaceIndex][Iso].Max - NativeUVBoundaries[SurfaceIndex][Iso].Min))
110   Записывает в GlobalCoord значение GlobalCoord / (NativeUVBoundaries[SurfaceIndex][Iso].Max - NativeUVBoundaries[SurfaceIndex][Iso].Min)
112 Записывает в GlobalCoord значение GlobalCoordinates[Iso][SurfaceIndex] + GlobalCoord * (GlobalCoordinates[Iso][SurfaceIndex + 1] - GlobalCoordinates[Iso][SurfaceIndex])
113 Возвращает GlobalCoord
```

<a id="sym-1273945"></a>

## UE::CADKernel::FCompositeSurface::ApplyMatrix

Source/Runtime/Datasmith/CADKernel/Base/Private/Geo/Surfaces/CompositeSurface.cpp, строка 116 · function

```
TSharedPtr<FEntityGeom> UE::CADKernel::FCompositeSurface::ApplyMatrix(const FMatrixH & InMatrix) const
```

AST · строки 116–128

```
118 Объявляет — TSharedPtr<FSurface> TransformedSurface;
119 Объявляет — TArray<TSharedPtr<FSurface>> TransformedSurfaces;
120 Вызывает TransformedSurfaces.Reserve(Surfaces.Num())
121 Перебор — for (const TSharedPtr<FSurface>& Surface : Surfaces)
123   Записывает в TransformedSurface значение StaticCastSharedPtr<FSurface>(Surface->ApplyMatrix(InMatrix))
124   Вызывает TransformedSurfaces.Add(TransformedSurface)
127 Возвращает FEntity::MakeShared<FCompositeSurface>(Tolerance3D, GetSurfNum(EIso::IsoU), GetSurfNum(EIso::IsoV), GlobalCoordinates[EIso::IsoU], GlobalCoordinates[EIso::IsoV], TransformedSurfaces)
```

<a id="sym-1273946"></a>

## UE::CADKernel::FCompositeSurface::GetInfo

Source/Runtime/Datasmith/CADKernel/Base/Private/Geo/Surfaces/CompositeSurface.cpp, строка 131 · function

```
FInfoEntity & UE::CADKernel::FCompositeSurface::GetInfo(FInfoEntity & Info) const
```

Границы Ctags · строки 131–137

```
133 Возвращает FSurface::GetInfo(Info) .Add(TEXT("U Surf count"), GetSurfNum(EIso::IsoU)) .Add(TEXT("V Surf count"), GetSurfNum(EIso::IsoV)) .Add(TEXT("Surfaces"), Surfaces)
```

<a id="sym-1273947"></a>

## UE::CADKernel::FCompositeSurface::FCompositeSurface

Source/Runtime/Datasmith/CADKernel/Base/Private/Geo/Surfaces/CompositeSurface.h, строка 31 · prototype

```
UE::CADKernel::FCompositeSurface::FCompositeSurface(const double InToleranceGeometric,int32 USurfaceNum,int32 VSurfaceNum,const TArray<double> & UCoordinates,const TArray<double> & VCoordinates,const TArray<TSharedPtr<FSurface>> & Surfaces)
```

[Разбор связанной реализации](symbols-1274.md#sym-1273939)

<a id="sym-1273948"></a>

## UE::CADKernel::FCompositeSurface::FCompositeSurface

Source/Runtime/Datasmith/CADKernel/Base/Private/Geo/Surfaces/CompositeSurface.h, строка 33 · prototype

```
UE::CADKernel::FCompositeSurface::FCompositeSurface()
```

Явное объявление · строки 33–33

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-1273949"></a>

## UE::CADKernel::FCompositeSurface::Serialize

Source/Runtime/Datasmith/CADKernel/Base/Private/Geo/Surfaces/CompositeSurface.h, строка 37 · function

```
void UE::CADKernel::FCompositeSurface::Serialize(FCADKernelArchive & Ar)
```

AST · строки 37–44

```
39 Вызывает FSurface::Serialize(Ar)
40 Операция — Ar << GlobalCoordinates[EIso::IsoU]
41 Операция — Ar << GlobalCoordinates[EIso::IsoV]
42 Вызывает SerializeIdents(Ar, Surfaces)
43 Операция — Ar << NativeUVBoundaries
```

<a id="sym-1273950"></a>

## UE::CADKernel::FCompositeSurface::SpawnIdent

Source/Runtime/Datasmith/CADKernel/Base/Private/Geo/Surfaces/CompositeSurface.h, строка 46 · function

```
void UE::CADKernel::FCompositeSurface::SpawnIdent(FDatabase & Database)
```

AST · строки 46–54

```
48 Если (!FEntity::SetId(Database))
50   Завершает вызов без значения
53 Вызывает SpawnIdentOnEntities(Surfaces, Database)
```

<a id="sym-1273951"></a>

## UE::CADKernel::FCompositeSurface::ResetMarkersRecursively

Source/Runtime/Datasmith/CADKernel/Base/Private/Geo/Surfaces/CompositeSurface.h, строка 56 · function

```
void UE::CADKernel::FCompositeSurface::ResetMarkersRecursively() const
```

AST · строки 56–60

```
58 Вызывает ResetMarkers()
59 Вызывает ResetMarkersRecursivelyOnEntities(Surfaces)
```

<a id="sym-1273952"></a>

## UE::CADKernel::FCompositeSurface::GetSurfaceType

Source/Runtime/Datasmith/CADKernel/Base/Private/Geo/Surfaces/CompositeSurface.h, строка 62 · function

```
ESurface UE::CADKernel::FCompositeSurface::GetSurfaceType() const
```

AST · строки 62–65

```
64 Возвращает ESurface::Composite
```

<a id="sym-1273953"></a>

## UE::CADKernel::FCompositeSurface::GetInfo

Source/Runtime/Datasmith/CADKernel/Base/Private/Geo/Surfaces/CompositeSurface.h, строка 68 · prototype

```
FInfoEntity & UE::CADKernel::FCompositeSurface::GetInfo(FInfoEntity &) const
```

[Разбор связанной реализации](symbols-1274.md#sym-1273946)

<a id="sym-1273954"></a>

## UE::CADKernel::FCompositeSurface::ApplyMatrix

Source/Runtime/Datasmith/CADKernel/Base/Private/Geo/Surfaces/CompositeSurface.h, строка 71 · prototype

```
TSharedPtr<FEntityGeom> UE::CADKernel::FCompositeSurface::ApplyMatrix(const FMatrixH & InMatrix) const
```

[Разбор связанной реализации](symbols-1274.md#sym-1273945)

<a id="sym-1273955"></a>

## UE::CADKernel::FCompositeSurface::GetSurfNum

Source/Runtime/Datasmith/CADKernel/Base/Private/Geo/Surfaces/CompositeSurface.h, строка 73 · function

```
int32 UE::CADKernel::FCompositeSurface::GetSurfNum(EIso Iso) const
```

AST · строки 73–76

```
75 Возвращает GlobalCoordinates[Iso].Num() - 1
```

<a id="sym-1273956"></a>

## UE::CADKernel::FCompositeSurface::InitBoundary

Source/Runtime/Datasmith/CADKernel/Base/Private/Geo/Surfaces/CompositeSurface.h, строка 78 · prototype

```
void UE::CADKernel::FCompositeSurface::InitBoundary()
```

[Разбор связанной реализации](symbols-1274.md#sym-1273940)

<a id="sym-1273957"></a>

## UE::CADKernel::FCompositeSurface::LinesNotDerivables

Source/Runtime/Datasmith/CADKernel/Base/Private/Geo/Surfaces/CompositeSurface.h, строка 80 · prototype

```
void UE::CADKernel::FCompositeSurface::LinesNotDerivables(const FSurfacicBoundary & Bounds,int32 InDerivativeOrder,FCoordinateGrid & OutNotDerivableCoordinates) const
```

[Разбор связанной реализации](symbols-1274.md#sym-1273941)

<a id="sym-1273958"></a>

## UE::CADKernel::FCompositeSurface::EvaluatePoint

Source/Runtime/Datasmith/CADKernel/Base/Private/Geo/Surfaces/CompositeSurface.h, строка 82 · prototype

```
void UE::CADKernel::FCompositeSurface::EvaluatePoint(const FVector2d & InSurfacicCoordinate,FSurfacicPoint & OutPoint3D,int32 InDerivativeOrder=0) const
```

[Разбор связанной реализации](symbols-1274.md#sym-1273942)

<a id="sym-1273959"></a>

## UE::CADKernel::FCompositeSurface::Presample

Source/Runtime/Datasmith/CADKernel/Base/Private/Geo/Surfaces/CompositeSurface.h, строка 84 · prototype

```
void UE::CADKernel::FCompositeSurface::Presample(const FSurfacicBoundary & InBoundaries,FCoordinateGrid & OutCoordinates)
```

[Разбор связанной реализации](symbols-1274.md#sym-1273943)

<a id="sym-1273960"></a>

## UE::CADKernel::FCompositeSurface::LocalToGlobalCoordinate

Source/Runtime/Datasmith/CADKernel/Base/Private/Geo/Surfaces/CompositeSurface.h, строка 86 · prototype

```
double UE::CADKernel::FCompositeSurface::LocalToGlobalCoordinate(int32 SurfaceIndex,double CoordinateU,EIso Iso) const
```

[Разбор связанной реализации](symbols-1274.md#sym-1273944)

<a id="sym-1273961"></a>

## UE::CADKernel::FConeSurface::EvaluatePoint

Source/Runtime/Datasmith/CADKernel/Base/Private/Geo/Surfaces/ConeSurface.cpp, строка 12 · function

```
void UE::CADKernel::FConeSurface::EvaluatePoint(const FVector2d & InPoint2D,FSurfacicPoint & OutPoint3D,int32 InDerivativeOrder) const
```

AST · строки 12–44

```
14 Записывает в OutPoint3D.DerivativeOrder значение InDerivativeOrder
16 Объявляет — double DeltaVR = tan(ConeAngle);
17 Объявляет — double Radius = StartRadius + InPoint2D.Y * DeltaVR;
19 Вызывает OutPoint3D.Point.Set(Radius * cos(InPoint2D.X), Radius * sin(InPoint2D.X), InPoint2D.Y)
21 Записывает в OutPoint3D.Point значение Matrix.Multiply(OutPoint3D.Point)
23 Если (InDerivativeOrder > 0)
25   Записывает в OutPoint3D.GradientU значение FVector(-Radius * sin(InPoint2D.X), Radius * cos(InPoint2D.X), 0.)
26   Записывает в OutPoint3D.GradientV значение FVector(DeltaVR * cos(InPoint2D.X), DeltaVR * sin(InPoint2D.X), 1.0)
28   Записывает в OutPoint3D.GradientU значение Matrix.MultiplyVector(OutPoint3D.GradientU)
29   Записывает в OutPoint3D.GradientV значение Matrix.MultiplyVector(OutPoint3D.GradientV)
31   Если (InDerivativeOrder > 1)
33     Записывает в OutPoint3D.LaplacianU значение FVector(-Radius * cos(InPoint2D.X), -Radius * sin(InPoint2D.X), 0.)
34     Записывает в OutPoint3D.LaplacianV значение FVector(0., 0., 0.)
36     Записывает в OutPoint3D.LaplacianUV значение FVector(-DeltaVR * sin(InPoint2D.X), DeltaVR * cos(InPoint2D.X), 0.)
38     Записывает в OutPoint3D.LaplacianU значение Matrix.MultiplyVector(OutPoint3D.LaplacianU)
39     Записывает в OutPoint3D.LaplacianV значение Matrix.MultiplyVector(OutPoint3D.LaplacianV)
40     Записывает в OutPoint3D.LaplacianUV значение Matrix.MultiplyVector(OutPoint3D.LaplacianUV)
```

<a id="sym-1273962"></a>

## UE::CADKernel::FConeSurface::EvaluatePointGrid

Source/Runtime/Datasmith/CADKernel/Base/Private/Geo/Surfaces/ConeSurface.cpp, строка 46 · function

```
void UE::CADKernel::FConeSurface::EvaluatePointGrid(const FCoordinateGrid & Coordinates,FSurfacicSampling & OutPoints,bool bComputeNormals) const
```

AST · строки 46–104

```
48 Записывает в OutPoints.bWithNormals значение bComputeNormals
50 Объявляет — int32 PointNum = Coordinates.Count();
51 Вызывает OutPoints.Reserve(PointNum)
53 Вызывает OutPoints.Set2DCoordinates(Coordinates)
55 Объявляет — int32 UCount = Coordinates.IsoCount(EIso::IsoU);
56 Объявляет — int32 VCount = Coordinates.IsoCount(EIso::IsoV);
58 Объявляет — TArray<double> CosU;
59 Объявляет — TArray<double> SinU;
60 Вызывает CosU.Reserve(UCount)
61 Вызывает SinU.Reserve(UCount)
63 Объявляет — double DeltaVR = tan(ConeAngle);
65 Перебор — for (double Angle : Coordinates[EIso::IsoU])
67   Вызывает CosU.Emplace(cos(Angle))
70 Перебор — for (double Angle : Coordinates[EIso::IsoU])
72   Вызывает SinU.Emplace(sin(Angle))
75 Цикл — for (int32 Vndex = 0, Index = 0; Vndex < VCount; ++Vndex)
77   Объявляет — double Radius = StartRadius + Coordinates[EIso::IsoV][Vndex] * DeltaVR;
79   Цикл — for (int32 Undex = 0; Undex < UCount; Undex++)
81     Объявляет — FVector& Point = OutPoints.Points3D.Emplace_GetRef(Radius * CosU[Undex], Radius * SinU[Undex], Coordinates[EIso::IsoV][Vndex]);
82     Записывает в Point значение Matrix.Multiply(Point)
86 Если (bComputeNormals)
88   Цикл — for (int32 Vndex = 0, Index = 0; Vndex < VCount; ++Vndex)
90     Объявляет — double Radius = StartRadius + Vndex * DeltaVR;
91     Цикл — for (int32 Undex = 0; Undex < UCount; Undex++)
93       Объявляет — FVector GradientU(-Radius * SinU[Undex], Radius * CosU[Undex], 0.);
94       Объявляет — FVector GradientV(DeltaVR * CosU[Undex], DeltaVR * SinU[Undex], 1.0);
95       Записывает в GradientU значение Matrix.MultiplyVector(GradientU)
96       Записывает в GradientV значение Matrix.MultiplyVector(GradientV)
97       Объявляет — const FVector Normal = GradientU ^ GradientV;
98       Вызывает OutPoints.Normals.Emplace(Normal)
102   Вызывает OutPoints.NormalizeNormals()
```

<a id="sym-1273963"></a>

## UE::CADKernel::FConeSurface::ApplyMatrix

Source/Runtime/Datasmith/CADKernel/Base/Private/Geo/Surfaces/ConeSurface.cpp, строка 106 · function

```
TSharedPtr<FEntityGeom> UE::CADKernel::FConeSurface::ApplyMatrix(const FMatrixH & NewMatrix) const
```

AST · строки 106–110

```
108 Объявляет — FMatrixH Mat = NewMatrix * Matrix;
109 Возвращает FEntity::MakeShared<FConeSurface>(Tolerance3D, Mat, StartRadius, ConeAngle, Boundary[EIso::IsoU].Min, Boundary[EIso::IsoU].Max, Boundary[EIso::IsoV].Min, Boundary[EIso::IsoV].Max)
```

<a id="sym-1273964"></a>

## UE::CADKernel::FConeSurface::GetInfo

Source/Runtime/Datasmith/CADKernel/Base/Private/Geo/Surfaces/ConeSurface.cpp, строка 113 · function

```
FInfoEntity & UE::CADKernel::FConeSurface::GetInfo(FInfoEntity & Info) const
```

Границы Ctags · строки 113–123

```
115 Возвращает FSurface::GetInfo(Info) .Add(TEXT("Matrix"), Matrix) .Add(TEXT("StartRadius"), StartRadius) .Add(TEXT("ConeAngle"), ConeAngle) .Add(TEXT("StartAngle"), Boundary[EIso::IsoU].Min) .Add(TEXT("EndAngle"), Boundary[EIso::IsoU].Max) .Add(TEXT("StartRuleLength"), Boundary[EIso::IsoV].Min) .Add(TEXT("EndRuleLength"), Boundary[EIso::IsoV].Max)
```

<a id="sym-1273965"></a>

## UE::CADKernel::FConeSurface::FConeSurface

Source/Runtime/Datasmith/CADKernel/Base/Private/Geo/Surfaces/ConeSurface.h, строка 27 · function

```
UE::CADKernel::FConeSurface::FConeSurface(const double InToleranceGeometric,const FMatrixH & InMatrix,double InStartRadius,double InConeAngle,double InStartRuleLength=-HUGE_VALUE,double InEndRuleLength=HUGE_VALUE,double InStartAngle=0.0,double InEndAngle=DOUBLE_TWO_PI)
```

AST · строки 27–30

```
28 Инициализирует — : FConeSurface(InToleranceGeometric, InMatrix, InStartRadius, InConeAngle, FSurfacicBoundary(InStartAngle, InEndAngle, InStartRuleLength, InEndRuleLength))
29 Пустое тело функции.
```

<a id="sym-1273966"></a>

## UE::CADKernel::FConeSurface::FConeSurface

Source/Runtime/Datasmith/CADKernel/Base/Private/Geo/Surfaces/ConeSurface.h, строка 48 · function

```
UE::CADKernel::FConeSurface::FConeSurface(const double InToleranceGeometric,const FMatrixH & InMatrix,double InStartRadius,double InConeAngle,const FSurfacicBoundary & InBoundary)
```

AST · строки 48–55

```
49 Инициализирует — : FSurface(InToleranceGeometric, InBoundary) , Matrix(InMatrix) , StartRadius(InStartRadius) , ConeAngle(InConeAngle)
54 Вызывает ComputeMinToleranceIso()
```

<a id="sym-1273967"></a>

## UE::CADKernel::FConeSurface::FConeSurface

Source/Runtime/Datasmith/CADKernel/Base/Private/Geo/Surfaces/ConeSurface.h, строка 57 · prototype

```
UE::CADKernel::FConeSurface::FConeSurface()
```

Явное объявление · строки 57–57

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-1273968"></a>

## UE::CADKernel::FConeSurface::ComputeMinToleranceIso

Source/Runtime/Datasmith/CADKernel/Base/Private/Geo/Surfaces/ConeSurface.h, строка 59 · function

```
void UE::CADKernel::FConeSurface::ComputeMinToleranceIso()
```

AST · строки 59–79

```
61 Объявляет — FVector Origin = Matrix.Multiply(FVector::ZeroVector);
63 Объявляет — double DeltaVR = tan(ConeAngle);
64 Объявляет — double Radius1 = FMath::Abs(StartRadius + Boundary[EIso::IsoV].Max * DeltaVR);
65 Объявляет — double Radius2 = FMath::Abs(StartRadius + Boundary[EIso::IsoV].Min * DeltaVR);
66 Объявляет — double Radius = FMath::Max(Radius2, Radius1);
68 Объявляет — FVector Point2DU{ 1 , 0, 0 };
69 Объявляет — double ScaleU = ComputeScaleAlongAxis(Point2DU, Matrix, Origin);
70 Объявляет — double ToleranceU = Tolerance3D / Radius;
71 Обновляет ToleranceU операцией /= с ScaleU
73 Объявляет — FVector Point2DV{ 0, 1, 0 };
74 Объявляет — double ScaleV = ComputeScaleAlongAxis(Point2DV, Matrix, Origin);
75 Объявляет — double ToleranceV = Tolerance3D / FMath::Sqrt(FMath::Square(DeltaVR) + 1);
76 Обновляет ToleranceV операцией /= с ScaleV
78 Вызывает MinToleranceIso.Set(ToleranceU, ToleranceV)
```

<a id="sym-1273969"></a>

## UE::CADKernel::FConeSurface::Serialize

Source/Runtime/Datasmith/CADKernel/Base/Private/Geo/Surfaces/ConeSurface.h, строка 83 · function

```
void UE::CADKernel::FConeSurface::Serialize(FCADKernelArchive & Ar)
```

AST · строки 83–89

```
85 Вызывает FSurface::Serialize(Ar)
86 Операция — Ar << Matrix
87 Операция — Ar << StartRadius
88 Операция — Ar << ConeAngle
```

<a id="sym-1273970"></a>

## UE::CADKernel::FConeSurface::GetSurfaceType

Source/Runtime/Datasmith/CADKernel/Base/Private/Geo/Surfaces/ConeSurface.h, строка 92 · function

```
ESurface UE::CADKernel::FConeSurface::GetSurfaceType() const
```

AST · строки 92–95

```
94 Возвращает ESurface::Cone
```

<a id="sym-1273971"></a>

## UE::CADKernel::FConeSurface::GetInfo

Source/Runtime/Datasmith/CADKernel/Base/Private/Geo/Surfaces/ConeSurface.h, строка 98 · prototype

```
FInfoEntity & UE::CADKernel::FConeSurface::GetInfo(FInfoEntity &) const
```

[Разбор связанной реализации](symbols-1274.md#sym-1273964)

<a id="sym-1273972"></a>

## UE::CADKernel::FConeSurface::ApplyMatrix

Source/Runtime/Datasmith/CADKernel/Base/Private/Geo/Surfaces/ConeSurface.h, строка 101 · prototype

```
TSharedPtr<FEntityGeom> UE::CADKernel::FConeSurface::ApplyMatrix(const FMatrixH & InMatrix) const
```

[Разбор связанной реализации](symbols-1274.md#sym-1273963)

<a id="sym-1273973"></a>

## UE::CADKernel::FConeSurface::EvaluatePoint

Source/Runtime/Datasmith/CADKernel/Base/Private/Geo/Surfaces/ConeSurface.h, строка 103 · prototype

```
void UE::CADKernel::FConeSurface::EvaluatePoint(const FVector2d & InSurfacicCoordinate,FSurfacicPoint & OutPoint3D,int32 InDerivativeOrder=0) const
```

[Разбор связанной реализации](symbols-1274.md#sym-1273961)

<a id="sym-1273974"></a>

## UE::CADKernel::FConeSurface::EvaluatePointGrid

Source/Runtime/Datasmith/CADKernel/Base/Private/Geo/Surfaces/ConeSurface.h, строка 104 · prototype

```
void UE::CADKernel::FConeSurface::EvaluatePointGrid(const FCoordinateGrid & Coordinates,FSurfacicSampling & OutPoints,bool bComputeNormals=false) const
```

[Разбор связанной реализации](symbols-1274.md#sym-1273962)

<a id="sym-1273975"></a>

## UE::CADKernel::FConeSurface::Presample

Source/Runtime/Datasmith/CADKernel/Base/Private/Geo/Surfaces/ConeSurface.h, строка 106 · function

```
void UE::CADKernel::FConeSurface::Presample(const FSurfacicBoundary & InBoundaries,FCoordinateGrid & OutCoordinates)
```

AST · строки 106–114

```
108 Вызывает PresampleIsoCircle(InBoundaries, OutCoordinates, EIso::IsoU)
110 Вызывает OutCoordinates[EIso::IsoV].Empty(3)
111 Вызывает OutCoordinates[EIso::IsoV].Add(InBoundaries[EIso::IsoV].Min)
112 Вызывает OutCoordinates[EIso::IsoV].Add((InBoundaries[EIso::IsoV].Max + InBoundaries[EIso::IsoV].Min) / 2.0)
113 Вызывает OutCoordinates[EIso::IsoV].Add(InBoundaries[EIso::IsoV].Max)
```

<a id="sym-1273976"></a>

## UE::CADKernel::FCoonsSurface::FCoonsSurface

Source/Runtime/Datasmith/CADKernel/Base/Private/Geo/Surfaces/CoonsSurface.cpp, строка 11 · function

```
UE::CADKernel::FCoonsSurface::FCoonsSurface(const double InToleranceGeometric,TSharedPtr<FCurve> InCurves[4])
```

AST · строки 11–15

```
12 Инициализирует — : FCoonsSurface(InToleranceGeometric, InCurves[0], InCurves[1], InCurves[2], InCurves[3])
14 Вызывает ComputeDefaultMinToleranceIso()
```

<a id="sym-1273977"></a>

## UE::CADKernel::FCoonsSurface::FCoonsSurface

Source/Runtime/Datasmith/CADKernel/Base/Private/Geo/Surfaces/CoonsSurface.cpp, строка 17 · function

```
UE::CADKernel::FCoonsSurface::FCoonsSurface(const double InToleranceGeometric,TSharedPtr<FCurve> InCurve1,TSharedPtr<FCurve> InCurve2,TSharedPtr<FCurve> InCurve3,TSharedPtr<FCurve> InCurve4)
```

AST · строки 17–32

```
18 Инициализирует — : FSurface(InToleranceGeometric)
20 Записывает в Curves[0] значение InCurve1
21 Записывает в Curves[1] значение InCurve2
22 Записывает в Curves[2] значение InCurve3
23 Записывает в Curves[3] значение InCurve4
25 Вызывает Corners.SetNum(4)
26 Записывает в Corners[0] значение Curves[0]->EvaluatePoint(Curves[0]->GetUMin()) * 0.5 + Curves[2]->EvaluatePoint(Curves[2]->GetUMin()) * 0.5
27 Записывает в Corners[1] значение Curves[0]->EvaluatePoint(Curves[0]->GetUMax()) * 0.5 + Curves[3]->EvaluatePoint(Curves[3]->GetUMin()) * 0.5
28 Записывает в Corners[2] значение Curves[1]->EvaluatePoint(Curves[1]->GetUMin()) * 0.5 + Curves[2]->EvaluatePoint(Curves[2]->GetUMax()) * 0.5
29 Записывает в Corners[3] значение Curves[1]->EvaluatePoint(Curves[1]->GetUMax()) * 0.5 + Curves[3]->EvaluatePoint(Curves[3]->GetUMax()) * 0.5
31 Вызывает ComputeDefaultMinToleranceIso()
```

<a id="sym-1273978"></a>

## UE::CADKernel::FCoonsSurface::LinesNotDerivables

Source/Runtime/Datasmith/CADKernel/Base/Private/Geo/Surfaces/CoonsSurface.cpp, строка 34 · function

```
void UE::CADKernel::FCoonsSurface::LinesNotDerivables(const FSurfacicBoundary & Bounds,int32 InDerivativeOrder,FCoordinateGrid & OutNotDerivableCoordinates) const
```

AST · строки 34–57

```
36 Объявляет — TFunction<void(const TSharedPtr<FCurve>&, int32, TArray<double>&)> FindLinesNotDerivables = [&](const TSharedPtr<FCurve>& Curve, int32 CurveIndex, TArray<double>& NotDerivables) { TArray<double> TmpCoords; Curve->FindNotDerivableCoordinates(InDerivativeOrder, TmpCoords); double Length = Curve->GetUMax() - Curve->GetUMin(); for (int32 Index = 0; Index < TmpCoords.Num(); Index++) { NotDerivables.Add((TmpCoords[Index] - Curve->GetUMin()) / Length); } };
47 Вызывает FindLinesNotDerivables(Curves[0], 0, OutNotDerivableCoordinates[EIso::IsoU])
48 Вызывает FindLinesNotDerivables(Curves[1], 1, OutNotDerivableCoordinates[EIso::IsoU])
49 Вызывает FindLinesNotDerivables(Curves[2], 2, OutNotDerivableCoordinates[EIso::IsoV])
50 Вызывает FindLinesNotDerivables(Curves[3], 3, OutNotDerivableCoordinates[EIso::IsoV])
52 Цикл — for (int32 Iso = EIso::IsoU; Iso <= EIso::IsoV; Iso++)
54   Вызывает Algo::Sort(OutNotDerivableCoordinates[(EIso)Iso])
55   Вызывает ArrayUtils::RemoveDuplicates(OutNotDerivableCoordinates[(EIso)Iso], GetIsoTolerances()[Iso])
```

<a id="sym-1273979"></a>

## UE::CADKernel::FCoonsSurface::LinesNotDerivables::__anon44be2ec30102

Source/Runtime/Datasmith/CADKernel/Base/Private/Geo/Surfaces/CoonsSurface.cpp, строка 37 · function

```
UE::CADKernel::FCoonsSurface::LinesNotDerivables::__anon44be2ec30102(const TSharedPtr<FCurve>& Curve, int32 CurveIndex, TArray<double>& NotDerivables)
```

Лямбда AST · строки 37–45

```
36 Захват лямбды — [&]
38 Объявляет — TArray<double> TmpCoords;
39 Вызывает Curve->FindNotDerivableCoordinates(InDerivativeOrder, TmpCoords)
40 Объявляет — double Length = Curve->GetUMax() - Curve->GetUMin();
41 Цикл — for (int32 Index = 0; Index < TmpCoords.Num(); Index++)
43   Вызывает NotDerivables.Add((TmpCoords[Index] - Curve->GetUMin()) / Length)
```

<a id="sym-1273980"></a>

## UE::CADKernel::FCoonsSurface::EvaluatePoint

Source/Runtime/Datasmith/CADKernel/Base/Private/Geo/Surfaces/CoonsSurface.cpp, строка 59 · function

```
void UE::CADKernel::FCoonsSurface::EvaluatePoint(const FVector2d & InPoint2D,FSurfacicPoint & OutPoint3D,int32 InDerivativeOrder) const
```

AST · строки 59–130

```
61 Объявляет — TFunction<void(const TSharedPtr<FCurve>*, const FVector2d&, EIso, FVector&, FCurvePoint[])> \ ComputePointOnRuledSurface = [&](const TSharedPtr<FCurve>* InCurves, const FVector2d& Coord, EIso Iso, FVector& OutPoint, FCurvePoint OutCurvePoints[2]) { const int32 IndexCurve0 = Iso * 2; const int32 IndexCurve1 = Iso * 2 + 1; EIso OtherIso = Iso == EIso::IsoU ? EIso::IsoV : EIso::IsoU; double CoordinateCurve0 = InCurves[IndexCurve0]->GetUMin() + Coord[Iso] * (InCurves[IndexCurve0]->GetUMax() - InCurves[IndexCurve0]->GetUMin()); double CoordinateCurve1 = InCurves[IndexCurve1]->GetUMin() + Coord[Iso] * (InCurves[IndexCurve1]->GetUMax() - InCurves[IndexCurve1]->GetUMin()); InCurves[IndexCurve0]->EvaluatePoint(CoordinateCurve0, OutCurvePoints[0], InDerivativeOrder); InCurves[IndexCurve1]->EvaluatePoint(CoordinateCurve1, OutCurvePoints[1], InDerivativeOrder); OutPoint = OutCurvePoints[0].Point + (OutCurvePoints[1].Point - OutCurvePoints[0].Point) * Coord[OtherIso]; if (InDerivativeOrder > 0) { OutCurvePoints[0].Gradient *= (InCurves[IndexCurve0]->GetUMax() - InCurves[IndexCurve0]->GetUMin()); OutCurvePoints[1].Gradient *= (InCurves[IndexCurve1]->GetUMax() - InCurves[IndexCurve1]->GetUMin()); if (InDerivativeOrder > 1) { OutCurvePoints[0].Laplacian *= FMath::Square(InCurves[IndexCurve0]->GetUMax() - InCurves[IndexCurve0]->GetUMin()); OutCurvePoints[1].Laplacian *= FMath::Square(InCurves[IndexCurve1]->GetUMax() - Curves[IndexCurve1]->GetUMin()); } } };
90 Объявляет — FVector RuledPoint1;
91 Объявляет — FCurvePoint Curve12Points[2];
92 Вызывает ComputePointOnRuledSurface(Curves, InPoint2D, EIso::IsoU, RuledPoint1, Curve12Points)
95 Объявляет — FVector RuledPoint2;
96 Объявляет — FCurvePoint Curve34Points[2];
97 Вызывает ComputePointOnRuledSurface(Curves+2, InPoint2D, EIso::IsoV, RuledPoint2, Curve34Points)
100 Объявляет — FVector BilinearPoint = (Corners[0]*(1.0-InPoint2D.X) + Corners[1]*InPoint2D.X)*(1.0-InPoint2D.Y) + (Corners[2]*(1.0-InPoint2D.X) + Corners[3]*InPoint2D.X)*InPoint2D.Y;
102 Записывает в OutPoint3D.DerivativeOrder значение InDerivativeOrder
105 Записывает в OutPoint3D.Point значение RuledPoint1 + RuledPoint2 - BilinearPoint
107 Если (InDerivativeOrder > 0)
109   Объявляет — FVector DeltaU1 = Curve12Points[0].Gradient + InPoint2D.Y * (Curve12Points[1].Gradient - Curve12Points[0].Gradient);
110   Объявляет — FVector DeltaU2 = Curve34Points[1].Point - Curve34Points[0].Point;
111   Объявляет — FVector DeltaU3 = (Corners[1] * (1.0 - InPoint2D.Y) + Corners[3] * InPoint2D.Y) - (Corners[0] * (1.0 - InPoint2D.Y) + Corners[2] * InPoint2D.Y);
112   Записывает в OutPoint3D.GradientU значение DeltaU1 + DeltaU2 - DeltaU3
114   Объявляет — FVector DeltaV1 = Curve12Points[1].Point - Curve12Points[0].Point;
114   Операция — ;
115   Объявляет — FVector DeltaV2 = Curve34Points[0].Gradient + InPoint2D.X * (Curve34Points[1].Gradient - Curve34Points[0].Gradient);
116   Объявляет — FVector DeltaV3 = (Corners[2] * (1.0 - InPoint2D.X) + Corners[3] * InPoint2D.X) - (Corners[0] * (1.0 - InPoint2D.X) + Corners[1] * InPoint2D.X);
117   Записывает в OutPoint3D.GradientV значение DeltaV1 + DeltaV2 - DeltaV3
119   Если (InDerivativeOrder > 1)
121     Объявляет — FVector LaplacianUV1 = (Curve12Points[1].Laplacian - Curve12Points[0].Laplacian);
122     Объявляет — FVector LaplacianUV2 = (Curve34Points[1].Laplacian - Curve34Points[0].Laplacian);
124     Записывает в OutPoint3D.LaplacianU значение Curve12Points[0].Laplacian + InPoint2D.Y * LaplacianUV1
125     Записывает в OutPoint3D.LaplacianV значение Curve34Points[0].Laplacian + InPoint2D.X * LaplacianUV2
127     Записывает в OutPoint3D.LaplacianUV значение LaplacianUV1 + LaplacianUV2
```

<a id="sym-1273981"></a>

## UE::CADKernel::FCoonsSurface::EvaluatePoint::__anon44be2ec30202

Source/Runtime/Datasmith/CADKernel/Base/Private/Geo/Surfaces/CoonsSurface.cpp, строка 63 · function

```
UE::CADKernel::FCoonsSurface::EvaluatePoint::__anon44be2ec30202(const TSharedPtr<FCurve>* InCurves, const FVector2d& Coord, EIso Iso, FVector& OutPoint, FCurvePoint OutCurvePoints[2])
```

Лямбда AST · строки 63–87

```
62 Захват лямбды — [&]
64 Объявляет — const int32 IndexCurve0 = Iso * 2;
65 Объявляет — const int32 IndexCurve1 = Iso * 2 + 1;
67 Объявляет — EIso OtherIso = Iso == EIso::IsoU ? EIso::IsoV : EIso::IsoU;
69 Объявляет — double CoordinateCurve0 = InCurves[IndexCurve0]->GetUMin() + Coord[Iso] * (InCurves[IndexCurve0]->GetUMax() - InCurves[IndexCurve0]->GetUMin());
70 Объявляет — double CoordinateCurve1 = InCurves[IndexCurve1]->GetUMin() + Coord[Iso] * (InCurves[IndexCurve1]->GetUMax() - InCurves[IndexCurve1]->GetUMin());
72 Вызывает InCurves[IndexCurve0]->EvaluatePoint(CoordinateCurve0, OutCurvePoints[0], InDerivativeOrder)
73 Вызывает InCurves[IndexCurve1]->EvaluatePoint(CoordinateCurve1, OutCurvePoints[1], InDerivativeOrder)
75 Записывает в OutPoint значение OutCurvePoints[0].Point + (OutCurvePoints[1].Point - OutCurvePoints[0].Point) * Coord[OtherIso]
77 Если (InDerivativeOrder > 0)
79   Обновляет OutCurvePoints[0].Gradient операцией *= с (InCurves[IndexCurve0]->GetUMax() - InCurves[IndexCurve0]->GetUMin())
80   Обновляет OutCurvePoints[1].Gradient операцией *= с (InCurves[IndexCurve1]->GetUMax() - InCurves[IndexCurve1]->GetUMin())
81   Если (InDerivativeOrder > 1)
83     Обновляет OutCurvePoints[0].Laplacian операцией *= с FMath::Square(InCurves[IndexCurve0]->GetUMax() - InCurves[IndexCurve0]->GetUMin())
84     Обновляет OutCurvePoints[1].Laplacian операцией *= с FMath::Square(InCurves[IndexCurve1]->GetUMax() - Curves[IndexCurve1]->GetUMin())
```

<a id="sym-1273982"></a>

## UE::CADKernel::FCoonsSurface::ApplyMatrix

Source/Runtime/Datasmith/CADKernel/Base/Private/Geo/Surfaces/CoonsSurface.cpp, строка 132 · function

```
TSharedPtr<FEntityGeom> UE::CADKernel::FCoonsSurface::ApplyMatrix(const FMatrixH & InMatrix) const
```

AST · строки 132–146

```
134 Объявляет — TSharedPtr<FCurve> TransformedCurves[4];
136 Цикл — for (int32 Index = 0; Index < 4; ++Index)
138   Записывает в TransformedCurves[Index] значение StaticCastSharedPtr<FCurve>(Curves[Index]->ApplyMatrix(InMatrix))
139   Если (!TransformedCurves[Index].IsValid())
141     Возвращает TSharedPtr<FEntityGeom>()
145 Возвращает FEntity::MakeShared<FCoonsSurface>(Tolerance3D, TransformedCurves)
```

<a id="sym-1273983"></a>

## UE::CADKernel::FCoonsSurface::GetInfo

Source/Runtime/Datasmith/CADKernel/Base/Private/Geo/Surfaces/CoonsSurface.cpp, строка 149 · function

```
FInfoEntity & UE::CADKernel::FCoonsSurface::GetInfo(FInfoEntity & Info) const
```

Границы Ctags · строки 149–155

```
151 Возвращает FSurface::GetInfo(Info).Add(TEXT("curve 1"), Curves[0]) .Add(TEXT("curve 2"), Curves[1]) .Add(TEXT("curve 3"), Curves[2]) .Add(TEXT("curve 4"), Curves[3])
```

<a id="sym-1273984"></a>

## UE::CADKernel::FCoonsSurface::FCoonsSurface

Source/Runtime/Datasmith/CADKernel/Base/Private/Geo/Surfaces/CoonsSurface.h, строка 20 · prototype

```
UE::CADKernel::FCoonsSurface::FCoonsSurface(const double InToleranceGeometric,TSharedPtr<FCurve> InCurve1,TSharedPtr<FCurve> InCurve2,TSharedPtr<FCurve> InCurve3,TSharedPtr<FCurve> InCurve4)
```

[Разбор связанной реализации](symbols-1274.md#sym-1273977)

<a id="sym-1273985"></a>

## UE::CADKernel::FCoonsSurface::FCoonsSurface

Source/Runtime/Datasmith/CADKernel/Base/Private/Geo/Surfaces/CoonsSurface.h, строка 21 · prototype

```
UE::CADKernel::FCoonsSurface::FCoonsSurface(const double InToleranceGeometric,TSharedPtr<FCurve> InCurves[4])
```

[Разбор связанной реализации](symbols-1274.md#sym-1273976)

<a id="sym-1273986"></a>

## UE::CADKernel::FCoonsSurface::FCoonsSurface

Source/Runtime/Datasmith/CADKernel/Base/Private/Geo/Surfaces/CoonsSurface.h, строка 22 · prototype

```
UE::CADKernel::FCoonsSurface::FCoonsSurface()
```

Явное объявление · строки 22–22

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-1273987"></a>

## UE::CADKernel::FCoonsSurface::Serialize

Source/Runtime/Datasmith/CADKernel/Base/Private/Geo/Surfaces/CoonsSurface.h, строка 26 · function

```
void UE::CADKernel::FCoonsSurface::Serialize(FCADKernelArchive & Ar)
```

AST · строки 26–34

```
28 Вызывает FSurface::Serialize(Ar)
29 Вызывает SerializeIdent(Ar, Curves[0])
30 Вызывает SerializeIdent(Ar, Curves[1])
31 Вызывает SerializeIdent(Ar, Curves[2])
32 Вызывает SerializeIdent(Ar, Curves[3])
33 Операция — Ar << Corners
```

<a id="sym-1273988"></a>

## UE::CADKernel::FCoonsSurface::GetInfo

Source/Runtime/Datasmith/CADKernel/Base/Private/Geo/Surfaces/CoonsSurface.h, строка 38 · prototype

```
FInfoEntity & UE::CADKernel::FCoonsSurface::GetInfo(FInfoEntity &) const
```

[Разбор связанной реализации](symbols-1274.md#sym-1273983)

<a id="sym-1273989"></a>

## UE::CADKernel::FCoonsSurface::GetSurfaceType

Source/Runtime/Datasmith/CADKernel/Base/Private/Geo/Surfaces/CoonsSurface.h, строка 41 · function

```
ESurface UE::CADKernel::FCoonsSurface::GetSurfaceType() const
```

AST · строки 41–44

```
43 Возвращает ESurface::Coons
```

<a id="sym-1273990"></a>

## UE::CADKernel::FCoonsSurface::ApplyMatrix

Source/Runtime/Datasmith/CADKernel/Base/Private/Geo/Surfaces/CoonsSurface.h, строка 46 · prototype

```
TSharedPtr<FEntityGeom> UE::CADKernel::FCoonsSurface::ApplyMatrix(const FMatrixH & InMatrix) const
```

[Разбор связанной реализации](symbols-1274.md#sym-1273982)

<a id="sym-1273991"></a>

## UE::CADKernel::FCoonsSurface::EvaluatePoint

Source/Runtime/Datasmith/CADKernel/Base/Private/Geo/Surfaces/CoonsSurface.h, строка 48 · prototype

```
void UE::CADKernel::FCoonsSurface::EvaluatePoint(const FVector2d & InSurfacicCoordinate,FSurfacicPoint & OutPoint3D,int32 InDerivativeOrder=0) const
```

[Разбор связанной реализации](symbols-1274.md#sym-1273980)

<a id="sym-1273992"></a>

## UE::CADKernel::FCoonsSurface::LinesNotDerivables

Source/Runtime/Datasmith/CADKernel/Base/Private/Geo/Surfaces/CoonsSurface.h, строка 50 · prototype

```
void UE::CADKernel::FCoonsSurface::LinesNotDerivables(const FSurfacicBoundary & Bounds,int32 InDerivativeOrder,FCoordinateGrid & OutNotDerivableCoordinates) const
```

[Разбор связанной реализации](symbols-1274.md#sym-1273978)

<a id="sym-1273993"></a>

## UE::CADKernel::FCylinderSurface::FCylinderSurface

Source/Runtime/Datasmith/CADKernel/Base/Private/Geo/Surfaces/CylinderSurface.cpp, строка 11 · function

```
UE::CADKernel::FCylinderSurface::FCylinderSurface(const double InToleranceGeometric,const FMatrixH & InMatrix,double InRadius,double InStartLength,double InEndLength,double InStartAngle,double InEndAngle)
```

AST · строки 11–14

```
12 Инициализирует — : FCylinderSurface(InToleranceGeometric, InMatrix, InRadius, FSurfacicBoundary(InStartAngle, InEndAngle, InStartLength, InEndLength))
13 Пустое тело функции.
```

<a id="sym-1273994"></a>

## UE::CADKernel::FCylinderSurface::FCylinderSurface

Source/Runtime/Datasmith/CADKernel/Base/Private/Geo/Surfaces/CylinderSurface.cpp, строка 16 · function

```
UE::CADKernel::FCylinderSurface::FCylinderSurface(const double InToleranceGeometric,const FMatrixH & InMatrix,const double InRadius,const FSurfacicBoundary & InBoundary)
```

AST · строки 16–22

```
17 Инициализирует — : FSurface(InToleranceGeometric, InBoundary) , Matrix(InMatrix) , Radius(InRadius)
21 Вызывает ComputeMinToleranceIso()
```

<a id="sym-1273995"></a>

## UE::CADKernel::FCylinderSurface::InitBoundary

Source/Runtime/Datasmith/CADKernel/Base/Private/Geo/Surfaces/CylinderSurface.cpp, строка 24 · function

```
void UE::CADKernel::FCylinderSurface::InitBoundary()
```

AST · строки 24–26

```
25 Пустое тело функции.
```

<a id="sym-1273996"></a>

## UE::CADKernel::FCylinderSurface::EvaluatePoint

Source/Runtime/Datasmith/CADKernel/Base/Private/Geo/Surfaces/CylinderSurface.cpp, строка 28 · function

```
void UE::CADKernel::FCylinderSurface::EvaluatePoint(const FVector2d & InPoint2D,FSurfacicPoint & OutPoint3D,int32 InDerivativeOrder) const
```

AST · строки 28–52

```
30 Записывает в OutPoint3D.DerivativeOrder значение InDerivativeOrder
32 Вызывает OutPoint3D.Point.Set(Radius*(cos(InPoint2D.X)), Radius*(sin(InPoint2D.X)), InPoint2D.Y)
33 Записывает в OutPoint3D.Point значение Matrix.Multiply(OutPoint3D.Point)
35 Если (InDerivativeOrder>0)
37   Записывает в OutPoint3D.GradientU значение FVector(Radius*(-sin(InPoint2D.X)), Radius*(cos(InPoint2D.X)), 0.0)
38   Записывает в OutPoint3D.GradientV значение FVector(0.0, 0.0, 1.0)
40   Записывает в OutPoint3D.GradientU значение Matrix.MultiplyVector(OutPoint3D.GradientU)
41   Записывает в OutPoint3D.GradientV значение Matrix.MultiplyVector(OutPoint3D.GradientV)
43   Если (InDerivativeOrder > 1)
45     Записывает в OutPoint3D.LaplacianU значение FVector(Radius * (-cos(InPoint2D.X)), Radius * (-sin(InPoint2D.X)), 0.0)
46     Записывает в OutPoint3D.LaplacianU значение Matrix.MultiplyVector(OutPoint3D.LaplacianU)
48     Записывает в OutPoint3D.LaplacianV значение FVector(0.0, 0.0, 0.0)
49     Записывает в OutPoint3D.LaplacianUV значение FVector(0.0, 0.0, 0.0)
```

<a id="sym-1273997"></a>

## UE::CADKernel::FCylinderSurface::ApplyMatrix

Source/Runtime/Datasmith/CADKernel/Base/Private/Geo/Surfaces/CylinderSurface.cpp, строка 54 · function

```
TSharedPtr<FEntityGeom> UE::CADKernel::FCylinderSurface::ApplyMatrix(const FMatrixH & InMatrix) const
```

AST · строки 54–58

```
56 Объявляет — FMatrixH NewMatrix = InMatrix * Matrix;
57 Возвращает FEntity::MakeShared<FCylinderSurface>(Tolerance3D, NewMatrix, Radius, Boundary[EIso::IsoV].Min, Boundary[EIso::IsoU].Max, Boundary[EIso::IsoU].Min, Boundary[EIso::IsoU].Max)
```

<a id="sym-1273998"></a>

## UE::CADKernel::FCylinderSurface::GetInfo

Source/Runtime/Datasmith/CADKernel/Base/Private/Geo/Surfaces/CylinderSurface.cpp, строка 61 · function

```
FInfoEntity & UE::CADKernel::FCylinderSurface::GetInfo(FInfoEntity & Info) const
```

Границы Ctags · строки 61–69

```
63 Возвращает FSurface::GetInfo(Info).Add(TEXT("Matrix"), Matrix) .Add(TEXT("Radius"), Radius) .Add(TEXT("StartAngle"), Boundary[EIso::IsoU].Min) .Add(TEXT("EndAngle"), Boundary[EIso::IsoU].Max) .Add(TEXT("StartLength"), Boundary[EIso::IsoV].Min) .Add(TEXT("EndLength"), Boundary[EIso::IsoV].Max)
```

<a id="sym-1273999"></a>

## UE::CADKernel::FCylinderSurface::FCylinderSurface

Source/Runtime/Datasmith/CADKernel/Base/Private/Geo/Surfaces/CylinderSurface.h, строка 30 · prototype

```
UE::CADKernel::FCylinderSurface::FCylinderSurface(const double InToleranceGeometric,const FMatrixH & InMatrix,double InRadius,double InStartLength=-HUGE_VALUE,double InEndLength=HUGE_VALUE,double InStartAngle=0.0,double InEndAngle=DOUBLE_TWO_PI)
```

[Разбор связанной реализации](symbols-1274.md#sym-1273993)

Комментарий исходника

```
The Cylinder surface is a right circular cylinder surface starting at the axis origin and with z axis as the axis direction.
It is defined by its Radius and its bounds (StartAngle, EndAngle, StartLength, EndLength)

The surface is placed at its final position and orientation by the Matrix

The bounds of the cylinder are defined as follow:
Bounds[EIso::IsoU].Min = StartAngle;
Bounds[EIso::IsoU].Max = EndAngle;
Bounds[EIso::IsoV].Min = StartLength;
Bounds[EIso::IsoV].Max = EndLength;
```

<a id="sym-1274000"></a>

## UE::CADKernel::FCylinderSurface::FCylinderSurface

Source/Runtime/Datasmith/CADKernel/Base/Private/Geo/Surfaces/CylinderSurface.h, строка 31 · prototype

```
UE::CADKernel::FCylinderSurface::FCylinderSurface(const double InToleranceGeometric,const FMatrixH & InMatrix,const double InRadius,const FSurfacicBoundary & Boundary)
```

[Разбор связанной реализации](symbols-1274.md#sym-1273994)

