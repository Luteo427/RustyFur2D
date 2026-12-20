# Записи 276001–277000

[По модулям](README.md) · [Предыдущий том](symbols-0276.md) · [Следующий том](symbols-0278.md)

<a id="sym-276001"></a>

## FMakeMutableParametersArrayBaseNode::EvaluateParameterNode

Plugins/Experimental/MutableDataflow/Source/MutableDataflowEditor/Public/Nodes/MakeMutableParametersArrayBaseNode.h, строка 79 · function

```
void FMakeMutableParametersArrayBaseNode::EvaluateParameterNode(const TArray<T> & InputParameters,const TArray<T> & OutputParameters,UE::Dataflow::FContext & Context,const FDataflowOutput * Out) const
```

AST · строки 79–94

```
82 Если (Out->IsA(&OutputParameters))
85   Объявляет — TArray<T> Output;
86   Перебор — for (const T& Parameter : InputParameters)
88     Вызывает Output.Add(GetValue(Context, &Parameter))
92   Вызывает SetValue(Context, Output, &OutputParameters)
```

<a id="sym-276002"></a>

## FMakeMutableParametersArrayBaseNode::GetConnectionReference

Plugins/Experimental/MutableDataflow/Source/MutableDataflowEditor/Public/Nodes/MakeMutableParametersArrayBaseNode.h, строка 98 · function

```
UE::Dataflow::TConnectionReference<T> FMakeMutableParametersArrayBaseNode::GetConnectionReference(const TArray<T> & ParametersArray,int32 Index) const
```

AST · строки 98–101

```
100 Возвращает { &ParametersArray[Index], Index, &ParametersArray }
```

<a id="sym-276003"></a>

## FMakeMutableParametersArrayBaseNode::AddParameterPin

Plugins/Experimental/MutableDataflow/Source/MutableDataflowEditor/Public/Nodes/MakeMutableParametersArrayBaseNode.h, строка 105 · function

```
TArray<UE::Dataflow::FPin> FMakeMutableParametersArrayBaseNode::AddParameterPin(TArray<T> & InOutParametersArray)
```

AST · строки 105–111

```
107 Объявляет — const int32 Index = InOutParametersArray.AddDefaulted();
108 Объявляет — UE::Dataflow::TConnectionReference<T> ConnectionRef = GetConnectionReference(InOutParametersArray, Index);
109 Объявляет — const FDataflowInput& Input = RegisterInputArrayConnection(ConnectionRef);
110 Возвращает { { UE::Dataflow::FPin::EDirection::INPUT, Input.GetType(), Input.GetName() } }
```

<a id="sym-276004"></a>

## FMakeMutableParametersArrayBaseNode::CanRemoveParameterPin

Plugins/Experimental/MutableDataflow/Source/MutableDataflowEditor/Public/Nodes/MakeMutableParametersArrayBaseNode.h, строка 115 · function

```
bool FMakeMutableParametersArrayBaseNode::CanRemoveParameterPin(const TArray<T> & ParametersArray) const
```

AST · строки 115–118

```
117 Возвращает ParametersArray.Num() > MinRequiredInputsCount
```

<a id="sym-276005"></a>

## FMakeMutableParametersArrayBaseNode::GetParameterPinsToRemove

Plugins/Experimental/MutableDataflow/Source/MutableDataflowEditor/Public/Nodes/MakeMutableParametersArrayBaseNode.h, строка 122 · function

```
TArray<UE::Dataflow::FPin> FMakeMutableParametersArrayBaseNode::GetParameterPinsToRemove(const TArray<T> & ParametersArray) const
```

AST · строки 122–131

```
124 Объявляет — const int32 Index = ParametersArray.Num() - 1;
125 Вызывает check(ParametersArray.IsValidIndex(Index))
126 Если (const FDataflowInput* const Input = FindInput(GetConnectionReference(ParametersArray, Index)))
128   Возвращает { { UE::Dataflow::FPin::EDirection::INPUT, Input->GetType(), Input->GetName() } }
130 Возвращает Super::GetPinsToRemove()
```

<a id="sym-276006"></a>

## FMakeMutableParametersArrayBaseNode::OnParameterPinRemoved

Plugins/Experimental/MutableDataflow/Source/MutableDataflowEditor/Public/Nodes/MakeMutableParametersArrayBaseNode.h, строка 135 · function

```
void FMakeMutableParametersArrayBaseNode::OnParameterPinRemoved(TArray<T> & InParametersArray,const UE::Dataflow::FPin & Pin)
```

AST · строки 135–146

```
137 Объявляет — const int32 Index = InParametersArray.Num() - 1;
138 Вызывает check(InParametersArray.IsValidIndex(Index))
139 Ветка препроцессора — #if DO_CHECK
140   Объявляет — const FDataflowInput* const Input = FindInput(GetConnectionReference(InParametersArray, Index));
141   Вызывает check(Input)
142   Вызывает check(Input->GetName() == Pin.Name)
143   Вызывает check(Input->GetType() == Pin.Type)
145 Вызывает InParametersArray.SetNum(Index)
```

<a id="sym-276007"></a>

## FMakeMutableParametersArrayBaseNode::PostNodeSerialize

Plugins/Experimental/MutableDataflow/Source/MutableDataflowEditor/Public/Nodes/MakeMutableParametersArrayBaseNode.h, строка 150 · function

```
void FMakeMutableParametersArrayBaseNode::PostNodeSerialize(const TArray<T> & ParametersArray,const FArchive & Ar)
```

AST · строки 150–160

```
152 Если (Ar.IsLoading())
155   Цикл — for (int32 Index = 0; Index < ParametersArray.Num(); ++Index)
157     Вызывает FindOrRegisterInputArrayConnection(GetConnectionReference(ParametersArray, Index))
```

<a id="sym-276008"></a>

## FMakeMutableProjectorParametersArrayNode::FMakeMutableProjectorParametersArrayNode

Plugins/Experimental/MutableDataflow/Source/MutableDataflowEditor/Public/Nodes/MakeMutableProjectorParametersArrayNode.h, строка 29 · prototype

```
FMakeMutableProjectorParametersArrayNode::FMakeMutableProjectorParametersArrayNode(const UE::Dataflow::FNodeParameters & InParam,FGuid InGuid=FGuid::NewGuid ())
```

[Разбор связанной реализации](symbols-0276.md#sym-275870)

<a id="sym-276009"></a>

## FMakeMutableProjectorParametersArrayNode::Evaluate

Plugins/Experimental/MutableDataflow/Source/MutableDataflowEditor/Public/Nodes/MakeMutableProjectorParametersArrayNode.h, строка 31 · prototype

```
void FMakeMutableProjectorParametersArrayNode::Evaluate(UE::Dataflow::FContext & Context,const FDataflowOutput * Out) const
```

[Разбор связанной реализации](symbols-0276.md#sym-275871)

<a id="sym-276010"></a>

## FMakeMutableProjectorParametersArrayNode::AddPins

Plugins/Experimental/MutableDataflow/Source/MutableDataflowEditor/Public/Nodes/MakeMutableProjectorParametersArrayNode.h, строка 34 · prototype

```
TArray<UE::Dataflow::FPin> FMakeMutableProjectorParametersArrayNode::AddPins()
```

[Разбор связанной реализации](symbols-0276.md#sym-275872)

Комментарий исходника

```
Overrides to allow the addition and removal of optional inputs
```

<a id="sym-276011"></a>

## FMakeMutableProjectorParametersArrayNode::CanRemovePin

Plugins/Experimental/MutableDataflow/Source/MutableDataflowEditor/Public/Nodes/MakeMutableProjectorParametersArrayNode.h, строка 35 · prototype

```
bool FMakeMutableProjectorParametersArrayNode::CanRemovePin() const
```

[Разбор связанной реализации](symbols-0276.md#sym-275873)

<a id="sym-276012"></a>

## FMakeMutableProjectorParametersArrayNode::GetPinsToRemove

Plugins/Experimental/MutableDataflow/Source/MutableDataflowEditor/Public/Nodes/MakeMutableProjectorParametersArrayNode.h, строка 36 · prototype

```
TArray<UE::Dataflow::FPin> FMakeMutableProjectorParametersArrayNode::GetPinsToRemove() const
```

[Разбор связанной реализации](symbols-0276.md#sym-275874)

<a id="sym-276013"></a>

## FMakeMutableProjectorParametersArrayNode::OnPinRemoved

Plugins/Experimental/MutableDataflow/Source/MutableDataflowEditor/Public/Nodes/MakeMutableProjectorParametersArrayNode.h, строка 37 · prototype

```
void FMakeMutableProjectorParametersArrayNode::OnPinRemoved(const UE::Dataflow::FPin & Pin)
```

[Разбор связанной реализации](symbols-0276.md#sym-275875)

<a id="sym-276014"></a>

## FMakeMutableProjectorParametersArrayNode::PostSerialize

Plugins/Experimental/MutableDataflow/Source/MutableDataflowEditor/Public/Nodes/MakeMutableProjectorParametersArrayNode.h, строка 38 · prototype

```
void FMakeMutableProjectorParametersArrayNode::PostSerialize(const FArchive & Ar)
```

[Разбор связанной реализации](symbols-0276.md#sym-275876)

<a id="sym-276015"></a>

## FMakeMutableSkeletalMeshParametersArrayNode::FMakeMutableSkeletalMeshParametersArrayNode

Plugins/Experimental/MutableDataflow/Source/MutableDataflowEditor/Public/Nodes/MakeMutableSkeletalMeshParametersArrayNode.h, строка 29 · prototype

```
FMakeMutableSkeletalMeshParametersArrayNode::FMakeMutableSkeletalMeshParametersArrayNode(const UE::Dataflow::FNodeParameters & InParam,FGuid InGuid=FGuid::NewGuid ())
```

[Разбор связанной реализации](symbols-0276.md#sym-275877)

<a id="sym-276016"></a>

## FMakeMutableSkeletalMeshParametersArrayNode::Evaluate

Plugins/Experimental/MutableDataflow/Source/MutableDataflowEditor/Public/Nodes/MakeMutableSkeletalMeshParametersArrayNode.h, строка 31 · prototype

```
void FMakeMutableSkeletalMeshParametersArrayNode::Evaluate(UE::Dataflow::FContext & Context,const FDataflowOutput * Out) const
```

[Разбор связанной реализации](symbols-0276.md#sym-275878)

<a id="sym-276017"></a>

## FMakeMutableSkeletalMeshParametersArrayNode::AddPins

Plugins/Experimental/MutableDataflow/Source/MutableDataflowEditor/Public/Nodes/MakeMutableSkeletalMeshParametersArrayNode.h, строка 34 · prototype

```
TArray<UE::Dataflow::FPin> FMakeMutableSkeletalMeshParametersArrayNode::AddPins()
```

[Разбор связанной реализации](symbols-0276.md#sym-275879)

Комментарий исходника

```
Overrides to allow the addition and removal of optional inputs
```

<a id="sym-276018"></a>

## FMakeMutableSkeletalMeshParametersArrayNode::CanRemovePin

Plugins/Experimental/MutableDataflow/Source/MutableDataflowEditor/Public/Nodes/MakeMutableSkeletalMeshParametersArrayNode.h, строка 35 · prototype

```
bool FMakeMutableSkeletalMeshParametersArrayNode::CanRemovePin() const
```

[Разбор связанной реализации](symbols-0276.md#sym-275880)

<a id="sym-276019"></a>

## FMakeMutableSkeletalMeshParametersArrayNode::GetPinsToRemove

Plugins/Experimental/MutableDataflow/Source/MutableDataflowEditor/Public/Nodes/MakeMutableSkeletalMeshParametersArrayNode.h, строка 36 · prototype

```
TArray<UE::Dataflow::FPin> FMakeMutableSkeletalMeshParametersArrayNode::GetPinsToRemove() const
```

[Разбор связанной реализации](symbols-0276.md#sym-275881)

<a id="sym-276020"></a>

## FMakeMutableSkeletalMeshParametersArrayNode::OnPinRemoved

Plugins/Experimental/MutableDataflow/Source/MutableDataflowEditor/Public/Nodes/MakeMutableSkeletalMeshParametersArrayNode.h, строка 37 · prototype

```
void FMakeMutableSkeletalMeshParametersArrayNode::OnPinRemoved(const UE::Dataflow::FPin & Pin)
```

[Разбор связанной реализации](symbols-0276.md#sym-275882)

<a id="sym-276021"></a>

## FMakeMutableSkeletalMeshParametersArrayNode::PostSerialize

Plugins/Experimental/MutableDataflow/Source/MutableDataflowEditor/Public/Nodes/MakeMutableSkeletalMeshParametersArrayNode.h, строка 38 · prototype

```
void FMakeMutableSkeletalMeshParametersArrayNode::PostSerialize(const FArchive & Ar)
```

[Разбор связанной реализации](symbols-0276.md#sym-275883)

<a id="sym-276022"></a>

## FMakeMutableTextureParametersArrayNode::FMakeMutableTextureParametersArrayNode

Plugins/Experimental/MutableDataflow/Source/MutableDataflowEditor/Public/Nodes/MakeMutableTextureParametersArrayNode.h, строка 29 · prototype

```
FMakeMutableTextureParametersArrayNode::FMakeMutableTextureParametersArrayNode(const UE::Dataflow::FNodeParameters & InParam,FGuid InGuid=FGuid::NewGuid ())
```

[Разбор связанной реализации](symbols-0276.md#sym-275884)

<a id="sym-276023"></a>

## FMakeMutableTextureParametersArrayNode::Evaluate

Plugins/Experimental/MutableDataflow/Source/MutableDataflowEditor/Public/Nodes/MakeMutableTextureParametersArrayNode.h, строка 31 · prototype

```
void FMakeMutableTextureParametersArrayNode::Evaluate(UE::Dataflow::FContext & Context,const FDataflowOutput * Out) const
```

[Разбор связанной реализации](symbols-0276.md#sym-275885)

<a id="sym-276024"></a>

## FMakeMutableTextureParametersArrayNode::AddPins

Plugins/Experimental/MutableDataflow/Source/MutableDataflowEditor/Public/Nodes/MakeMutableTextureParametersArrayNode.h, строка 34 · prototype

```
TArray<UE::Dataflow::FPin> FMakeMutableTextureParametersArrayNode::AddPins()
```

[Разбор связанной реализации](symbols-0276.md#sym-275886)

Комментарий исходника

```
Overrides to allow the addition and removal of optional inputs
```

<a id="sym-276025"></a>

## FMakeMutableTextureParametersArrayNode::CanRemovePin

Plugins/Experimental/MutableDataflow/Source/MutableDataflowEditor/Public/Nodes/MakeMutableTextureParametersArrayNode.h, строка 35 · prototype

```
bool FMakeMutableTextureParametersArrayNode::CanRemovePin() const
```

[Разбор связанной реализации](symbols-0276.md#sym-275887)

<a id="sym-276026"></a>

## FMakeMutableTextureParametersArrayNode::GetPinsToRemove

Plugins/Experimental/MutableDataflow/Source/MutableDataflowEditor/Public/Nodes/MakeMutableTextureParametersArrayNode.h, строка 36 · prototype

```
TArray<UE::Dataflow::FPin> FMakeMutableTextureParametersArrayNode::GetPinsToRemove() const
```

[Разбор связанной реализации](symbols-0276.md#sym-275888)

<a id="sym-276027"></a>

## FMakeMutableTextureParametersArrayNode::OnPinRemoved

Plugins/Experimental/MutableDataflow/Source/MutableDataflowEditor/Public/Nodes/MakeMutableTextureParametersArrayNode.h, строка 37 · prototype

```
void FMakeMutableTextureParametersArrayNode::OnPinRemoved(const UE::Dataflow::FPin & Pin)
```

[Разбор связанной реализации](symbols-0276.md#sym-275889)

<a id="sym-276028"></a>

## FMakeMutableTextureParametersArrayNode::PostSerialize

Plugins/Experimental/MutableDataflow/Source/MutableDataflowEditor/Public/Nodes/MakeMutableTextureParametersArrayNode.h, строка 38 · prototype

```
void FMakeMutableTextureParametersArrayNode::PostSerialize(const FArchive & Ar)
```

[Разбор связанной реализации](symbols-0276.md#sym-275890)

<a id="sym-276029"></a>

## FMakeMutableTransformParametersArrayNode::FMakeMutableTransformParametersArrayNode

Plugins/Experimental/MutableDataflow/Source/MutableDataflowEditor/Public/Nodes/MakeMutableTransformParametersArrayNode.h, строка 29 · prototype

```
FMakeMutableTransformParametersArrayNode::FMakeMutableTransformParametersArrayNode(const UE::Dataflow::FNodeParameters & InParam,FGuid InGuid=FGuid::NewGuid ())
```

[Разбор связанной реализации](symbols-0276.md#sym-275891)

<a id="sym-276030"></a>

## FMakeMutableTransformParametersArrayNode::Evaluate

Plugins/Experimental/MutableDataflow/Source/MutableDataflowEditor/Public/Nodes/MakeMutableTransformParametersArrayNode.h, строка 31 · prototype

```
void FMakeMutableTransformParametersArrayNode::Evaluate(UE::Dataflow::FContext & Context,const FDataflowOutput * Out) const
```

[Разбор связанной реализации](symbols-0276.md#sym-275892)

<a id="sym-276031"></a>

## FMakeMutableTransformParametersArrayNode::AddPins

Plugins/Experimental/MutableDataflow/Source/MutableDataflowEditor/Public/Nodes/MakeMutableTransformParametersArrayNode.h, строка 34 · prototype

```
TArray<UE::Dataflow::FPin> FMakeMutableTransformParametersArrayNode::AddPins()
```

[Разбор связанной реализации](symbols-0276.md#sym-275893)

Комментарий исходника

```
Overrides to allow the addition and removal of optional inputs
```

<a id="sym-276032"></a>

## FMakeMutableTransformParametersArrayNode::CanRemovePin

Plugins/Experimental/MutableDataflow/Source/MutableDataflowEditor/Public/Nodes/MakeMutableTransformParametersArrayNode.h, строка 35 · prototype

```
bool FMakeMutableTransformParametersArrayNode::CanRemovePin() const
```

[Разбор связанной реализации](symbols-0276.md#sym-275894)

<a id="sym-276033"></a>

## FMakeMutableTransformParametersArrayNode::GetPinsToRemove

Plugins/Experimental/MutableDataflow/Source/MutableDataflowEditor/Public/Nodes/MakeMutableTransformParametersArrayNode.h, строка 36 · prototype

```
TArray<UE::Dataflow::FPin> FMakeMutableTransformParametersArrayNode::GetPinsToRemove() const
```

[Разбор связанной реализации](symbols-0276.md#sym-275895)

<a id="sym-276034"></a>

## FMakeMutableTransformParametersArrayNode::OnPinRemoved

Plugins/Experimental/MutableDataflow/Source/MutableDataflowEditor/Public/Nodes/MakeMutableTransformParametersArrayNode.h, строка 37 · prototype

```
void FMakeMutableTransformParametersArrayNode::OnPinRemoved(const UE::Dataflow::FPin & Pin)
```

[Разбор связанной реализации](symbols-0276.md#sym-275896)

<a id="sym-276035"></a>

## FMakeMutableTransformParametersArrayNode::PostSerialize

Plugins/Experimental/MutableDataflow/Source/MutableDataflowEditor/Public/Nodes/MakeMutableTransformParametersArrayNode.h, строка 38 · prototype

```
void FMakeMutableTransformParametersArrayNode::PostSerialize(const FArchive & Ar)
```

[Разбор связанной реализации](symbols-0276.md#sym-275897)

<a id="sym-276036"></a>

## FMakeMutableVectorParametersArrayNode::FMakeMutableVectorParametersArrayNode

Plugins/Experimental/MutableDataflow/Source/MutableDataflowEditor/Public/Nodes/MakeMutableVectorParametersArrayNode.h, строка 29 · prototype

```
FMakeMutableVectorParametersArrayNode::FMakeMutableVectorParametersArrayNode(const UE::Dataflow::FNodeParameters & InParam,FGuid InGuid=FGuid::NewGuid ())
```

[Разбор связанной реализации](symbols-0276.md#sym-275898)

<a id="sym-276037"></a>

## FMakeMutableVectorParametersArrayNode::Evaluate

Plugins/Experimental/MutableDataflow/Source/MutableDataflowEditor/Public/Nodes/MakeMutableVectorParametersArrayNode.h, строка 31 · prototype

```
void FMakeMutableVectorParametersArrayNode::Evaluate(UE::Dataflow::FContext & Context,const FDataflowOutput * Out) const
```

[Разбор связанной реализации](symbols-0276.md#sym-275899)

<a id="sym-276038"></a>

## FMakeMutableVectorParametersArrayNode::AddPins

Plugins/Experimental/MutableDataflow/Source/MutableDataflowEditor/Public/Nodes/MakeMutableVectorParametersArrayNode.h, строка 34 · prototype

```
TArray<UE::Dataflow::FPin> FMakeMutableVectorParametersArrayNode::AddPins()
```

[Разбор связанной реализации](symbols-0276.md#sym-275900)

Комментарий исходника

```
Overrides to allow the addition and removal of optional inputs
```

<a id="sym-276039"></a>

## FMakeMutableVectorParametersArrayNode::CanRemovePin

Plugins/Experimental/MutableDataflow/Source/MutableDataflowEditor/Public/Nodes/MakeMutableVectorParametersArrayNode.h, строка 35 · prototype

```
bool FMakeMutableVectorParametersArrayNode::CanRemovePin() const
```

[Разбор связанной реализации](symbols-0276.md#sym-275901)

<a id="sym-276040"></a>

## FMakeMutableVectorParametersArrayNode::GetPinsToRemove

Plugins/Experimental/MutableDataflow/Source/MutableDataflowEditor/Public/Nodes/MakeMutableVectorParametersArrayNode.h, строка 36 · prototype

```
TArray<UE::Dataflow::FPin> FMakeMutableVectorParametersArrayNode::GetPinsToRemove() const
```

[Разбор связанной реализации](symbols-0276.md#sym-275902)

<a id="sym-276041"></a>

## FMakeMutableVectorParametersArrayNode::OnPinRemoved

Plugins/Experimental/MutableDataflow/Source/MutableDataflowEditor/Public/Nodes/MakeMutableVectorParametersArrayNode.h, строка 37 · prototype

```
void FMakeMutableVectorParametersArrayNode::OnPinRemoved(const UE::Dataflow::FPin & Pin)
```

[Разбор связанной реализации](symbols-0276.md#sym-275903)

<a id="sym-276042"></a>

## FMakeMutableVectorParametersArrayNode::PostSerialize

Plugins/Experimental/MutableDataflow/Source/MutableDataflowEditor/Public/Nodes/MakeMutableVectorParametersArrayNode.h, строка 38 · prototype

```
void FMakeMutableVectorParametersArrayNode::PostSerialize(const FArchive & Ar)
```

[Разбор связанной реализации](symbols-0276.md#sym-275904)

<a id="sym-276043"></a>

## FMutableBoolParameterNode::FMutableBoolParameterNode

Plugins/Experimental/MutableDataflow/Source/MutableDataflowEditor/Public/Nodes/MutableBoolParameterNode.h, строка 27 · prototype

```
FMutableBoolParameterNode::FMutableBoolParameterNode(const UE::Dataflow::FNodeParameters & InParam,FGuid InGuid=FGuid::NewGuid ())
```

[Разбор связанной реализации](symbols-0276.md#sym-275905)

<a id="sym-276044"></a>

## FMutableBoolParameterNode::Evaluate

Plugins/Experimental/MutableDataflow/Source/MutableDataflowEditor/Public/Nodes/MutableBoolParameterNode.h, строка 29 · prototype

```
void FMutableBoolParameterNode::Evaluate(UE::Dataflow::FContext & Context,const FDataflowOutput * Out) const
```

[Разбор связанной реализации](symbols-0276.md#sym-275906)

<a id="sym-276045"></a>

## FMutableEnumParameterNode::FMutableEnumParameterNode

Plugins/Experimental/MutableDataflow/Source/MutableDataflowEditor/Public/Nodes/MutableEnumParameterNode.h, строка 27 · prototype

```
FMutableEnumParameterNode::FMutableEnumParameterNode(const UE::Dataflow::FNodeParameters & InParam,FGuid InGuid=FGuid::NewGuid ())
```

[Разбор связанной реализации](symbols-0276.md#sym-275907)

<a id="sym-276046"></a>

## FMutableEnumParameterNode::Evaluate

Plugins/Experimental/MutableDataflow/Source/MutableDataflowEditor/Public/Nodes/MutableEnumParameterNode.h, строка 29 · prototype

```
void FMutableEnumParameterNode::Evaluate(UE::Dataflow::FContext & Context,const FDataflowOutput * Out) const
```

[Разбор связанной реализации](symbols-0276.md#sym-275908)

<a id="sym-276047"></a>

## FMutableFloatParameterNode::FMutableFloatParameterNode

Plugins/Experimental/MutableDataflow/Source/MutableDataflowEditor/Public/Nodes/MutableFloatParameterNode.h, строка 27 · prototype

```
FMutableFloatParameterNode::FMutableFloatParameterNode(const UE::Dataflow::FNodeParameters & InParam,FGuid InGuid=FGuid::NewGuid ())
```

[Разбор связанной реализации](symbols-0276.md#sym-275909)

<a id="sym-276048"></a>

## FMutableFloatParameterNode::Evaluate

Plugins/Experimental/MutableDataflow/Source/MutableDataflowEditor/Public/Nodes/MutableFloatParameterNode.h, строка 29 · prototype

```
void FMutableFloatParameterNode::Evaluate(UE::Dataflow::FContext & Context,const FDataflowOutput * Out) const
```

[Разбор связанной реализации](symbols-0276.md#sym-275910)

<a id="sym-276049"></a>

## FMutableInstancedStructParameterNode::FMutableInstancedStructParameterNode

Plugins/Experimental/MutableDataflow/Source/MutableDataflowEditor/Public/Nodes/MutableInstancedStructParameterNode.h, строка 28 · prototype

```
FMutableInstancedStructParameterNode::FMutableInstancedStructParameterNode(const UE::Dataflow::FNodeParameters & InParam,FGuid InGuid=FGuid::NewGuid ())
```

[Разбор связанной реализации](symbols-0276.md#sym-275911)

<a id="sym-276050"></a>

## FMutableInstancedStructParameterNode::Evaluate

Plugins/Experimental/MutableDataflow/Source/MutableDataflowEditor/Public/Nodes/MutableInstancedStructParameterNode.h, строка 30 · prototype

```
void FMutableInstancedStructParameterNode::Evaluate(UE::Dataflow::FContext & Context,const FDataflowOutput * Out) const
```

[Разбор связанной реализации](symbols-0276.md#sym-275912)

<a id="sym-276051"></a>

## FMutableMaterialParameterNode::FMutableMaterialParameterNode

Plugins/Experimental/MutableDataflow/Source/MutableDataflowEditor/Public/Nodes/MutableMaterialParameterNode.h, строка 26 · prototype

```
FMutableMaterialParameterNode::FMutableMaterialParameterNode(const UE::Dataflow::FNodeParameters & InParam,FGuid InGuid=FGuid::NewGuid ())
```

[Разбор связанной реализации](symbols-0276.md#sym-275913)

<a id="sym-276052"></a>

## FMutableMaterialParameterNode::Evaluate

Plugins/Experimental/MutableDataflow/Source/MutableDataflowEditor/Public/Nodes/MutableMaterialParameterNode.h, строка 28 · prototype

```
void FMutableMaterialParameterNode::Evaluate(UE::Dataflow::FContext & Context,const FDataflowOutput * Out) const
```

[Разбор связанной реализации](symbols-0276.md#sym-275914)

<a id="sym-276053"></a>

## FMutableParameterNode::FMutableParameterNode

Plugins/Experimental/MutableDataflow/Source/MutableDataflowEditor/Public/Nodes/MutableParameterNode.h, строка 22 · prototype

```
FMutableParameterNode::FMutableParameterNode(const UE::Dataflow::FNodeParameters & InParam,FGuid InGuid=FGuid::NewGuid ())
```

[Разбор связанной реализации](symbols-0276.md#sym-275915)

<a id="sym-276054"></a>

## FMutableParameterNode::GetParameterName

Plugins/Experimental/MutableDataflow/Source/MutableDataflowEditor/Public/Nodes/MutableParameterNode.h, строка 25 · prototype

```
FString FMutableParameterNode::GetParameterName(UE::Dataflow::FContext & Context) const
```

[Разбор связанной реализации](symbols-0276.md#sym-275916)

<a id="sym-276055"></a>

## FMutableProjectorParameterNode::FMutableProjectorParameterNode

Plugins/Experimental/MutableDataflow/Source/MutableDataflowEditor/Public/Nodes/MutableProjectorParameterNode.h, строка 26 · prototype

```
FMutableProjectorParameterNode::FMutableProjectorParameterNode(const UE::Dataflow::FNodeParameters & InParam,FGuid InGuid=FGuid::NewGuid ())
```

[Разбор связанной реализации](symbols-0276.md#sym-275917)

<a id="sym-276056"></a>

## FMutableProjectorParameterNode::Evaluate

Plugins/Experimental/MutableDataflow/Source/MutableDataflowEditor/Public/Nodes/MutableProjectorParameterNode.h, строка 28 · prototype

```
void FMutableProjectorParameterNode::Evaluate(UE::Dataflow::FContext & Context,const FDataflowOutput * Out) const
```

[Разбор связанной реализации](symbols-0276.md#sym-275918)

<a id="sym-276057"></a>

## FMutableSkeletalMeshParameterNode::FMutableSkeletalMeshParameterNode

Plugins/Experimental/MutableDataflow/Source/MutableDataflowEditor/Public/Nodes/MutableSkeletalMeshParameterNode.h, строка 27 · prototype

```
FMutableSkeletalMeshParameterNode::FMutableSkeletalMeshParameterNode(const UE::Dataflow::FNodeParameters & InParam,FGuid InGuid=FGuid::NewGuid ())
```

[Разбор связанной реализации](symbols-0276.md#sym-275919)

<a id="sym-276058"></a>

## FMutableSkeletalMeshParameterNode::Evaluate

Plugins/Experimental/MutableDataflow/Source/MutableDataflowEditor/Public/Nodes/MutableSkeletalMeshParameterNode.h, строка 29 · prototype

```
void FMutableSkeletalMeshParameterNode::Evaluate(UE::Dataflow::FContext & Context,const FDataflowOutput * Out) const
```

[Разбор связанной реализации](symbols-0276.md#sym-275920)

<a id="sym-276059"></a>

## FMutableTextureParameterNode::FMutableTextureParameterNode

Plugins/Experimental/MutableDataflow/Source/MutableDataflowEditor/Public/Nodes/MutableTextureParameterNode.h, строка 26 · prototype

```
FMutableTextureParameterNode::FMutableTextureParameterNode(const UE::Dataflow::FNodeParameters & InParam,FGuid InGuid=FGuid::NewGuid ())
```

[Разбор связанной реализации](symbols-0276.md#sym-275921)

<a id="sym-276060"></a>

## FMutableTextureParameterNode::Evaluate

Plugins/Experimental/MutableDataflow/Source/MutableDataflowEditor/Public/Nodes/MutableTextureParameterNode.h, строка 28 · prototype

```
void FMutableTextureParameterNode::Evaluate(UE::Dataflow::FContext & Context,const FDataflowOutput * Out) const
```

[Разбор связанной реализации](symbols-0276.md#sym-275922)

<a id="sym-276061"></a>

## FMutableTransformParameterNode::FMutableTransformParameterNode

Plugins/Experimental/MutableDataflow/Source/MutableDataflowEditor/Public/Nodes/MutableTransformParameterNode.h, строка 27 · prototype

```
FMutableTransformParameterNode::FMutableTransformParameterNode(const UE::Dataflow::FNodeParameters & InParam,FGuid InGuid=FGuid::NewGuid ())
```

[Разбор связанной реализации](symbols-0276.md#sym-275923)

<a id="sym-276062"></a>

## FMutableTransformParameterNode::Evaluate

Plugins/Experimental/MutableDataflow/Source/MutableDataflowEditor/Public/Nodes/MutableTransformParameterNode.h, строка 29 · prototype

```
void FMutableTransformParameterNode::Evaluate(UE::Dataflow::FContext & Context,const FDataflowOutput * Out) const
```

[Разбор связанной реализации](symbols-0276.md#sym-275924)

<a id="sym-276063"></a>

## FMutableVectorParameterNode::FMutableVectorParameterNode

Plugins/Experimental/MutableDataflow/Source/MutableDataflowEditor/Public/Nodes/MutableVectorParameterNode.h, строка 26 · prototype

```
FMutableVectorParameterNode::FMutableVectorParameterNode(const UE::Dataflow::FNodeParameters & InParam,FGuid InGuid=FGuid::NewGuid ())
```

[Разбор связанной реализации](symbols-0276.md#sym-275925)

<a id="sym-276064"></a>

## FMutableVectorParameterNode::Evaluate

Plugins/Experimental/MutableDataflow/Source/MutableDataflowEditor/Public/Nodes/MutableVectorParameterNode.h, строка 28 · prototype

```
void FMutableVectorParameterNode::Evaluate(UE::Dataflow::FContext & Context,const FDataflowOutput * Out) const
```

[Разбор связанной реализации](symbols-0276.md#sym-275926)

<a id="sym-276065"></a>

## FMeshClipSphere::GetInputs

Plugins/Experimental/MutableExtensionExample/Source/MutableExtensionExample/Private/MeshClipSphere.cpp, строка 16 · function

```
TArray<TPair<FText,const UScriptStruct * >> FMeshClipSphere::GetInputs() const
```

AST · строки 16–24

```
18 Объявляет — TArray<TPair<FText, const UScriptStruct*>> Inputs;
20 Вызывает Inputs.Emplace(TextInputMesh, UE::Mutable::FMeshAdapter::StaticStruct())
21 Вызывает Inputs.Emplace(TextInputPrimitiveSphere, FPrimitiveSphere::StaticStruct())
23 Возвращает Inputs
```

<a id="sym-276066"></a>

## FMeshClipSphere::GetOutput

Plugins/Experimental/MutableExtensionExample/Source/MutableExtensionExample/Private/MeshClipSphere.cpp, строка 27 · function

```
TPair<FText,const UScriptStruct * > FMeshClipSphere::GetOutput() const
```

AST · строки 27–30

```
29 Возвращает MakeTuple(LOCTEXT("Mesh", "Mesh"), UE::Mutable::FMeshAdapter::StaticStruct())
```

<a id="sym-276067"></a>

## FMeshClipSphere::Evaluate

Plugins/Experimental/MutableExtensionExample/Source/MutableExtensionExample/Private/MeshClipSphere.cpp, строка 33 · function

```
void FMeshClipSphere::Evaluate(UE::Mutable::FContext & Context) const
```

AST · строки 33–62

```
36 Объявляет — UE::Mutable::FValue InputMesh = UE::Mutable::CopyOrMove(Context.GetInput(TextInputMesh));
39 Объявляет — UE::Mutable::FMeshAdapter& Mesh = InputMesh.Get<UE::Mutable::FMeshAdapter>();
42 Объявляет — UE::Mutable::FValueConst InputSphere = Context.GetInput(TextInputPrimitiveSphere);
43 Объявляет — const FPrimitiveSphere& PrimitiveSphere = InputSphere.Get<FPrimitiveSphere>();
45 Объявляет — TBitArray<> VerticesToClip;
46 Вызывает VerticesToClip.Init(false, Mesh.GetNumVertices())
48 Цикл — for (int32 Index = 0; Index < Mesh.GetNumVertices(); ++Index)
50   Объявляет — FVector3f Vertex = Mesh.GetVertex(Index);
52   Если (PrimitiveSphere.Sphere.IsInside(static_cast<FVector>(Vertex)))
54     Записывает в VerticesToClip[Index] значение true
58 Вызывает Mesh.RemoveVertices(VerticesToClip)
61 Вызывает Context.SetOutput(MoveTemp(InputMesh))
```

<a id="sym-276068"></a>

## FMeshIdentity::GetInputs

Plugins/Experimental/MutableExtensionExample/Source/MutableExtensionExample/Private/MeshIdentity.cpp, строка 13 · function

```
TArray<TPair<FText,const UScriptStruct * >> FMeshIdentity::GetInputs() const
```

AST · строки 13–20

```
15 Объявляет — TArray<TPair<FText, const UScriptStruct*>> Inputs;
17 Вызывает Inputs.Emplace(TextInputMesh, UE::Mutable::FMeshAdapter::StaticStruct())
19 Возвращает Inputs
```

<a id="sym-276069"></a>

## FMeshIdentity::GetOutput

Plugins/Experimental/MutableExtensionExample/Source/MutableExtensionExample/Private/MeshIdentity.cpp, строка 23 · function

```
TPair<FText,const UScriptStruct * > FMeshIdentity::GetOutput() const
```

AST · строки 23–26

```
25 Возвращает MakeTuple(LOCTEXT("Mesh", "Mesh"), UE::Mutable::FMeshAdapter::StaticStruct())
```

<a id="sym-276070"></a>

## FMeshIdentity::Evaluate

Plugins/Experimental/MutableExtensionExample/Source/MutableExtensionExample/Private/MeshIdentity.cpp, строка 29 · function

```
void FMeshIdentity::Evaluate(UE::Mutable::FContext & Context) const
```

AST · строки 29–32

```
31 Вызывает Context.SetOutput(Context.GetInput(TextInputMesh))
```

<a id="sym-276071"></a>

## FMeshNoise::GetInputs

Plugins/Experimental/MutableExtensionExample/Source/MutableExtensionExample/Private/MeshNoise.cpp, строка 16 · function

```
TArray<TPair<FText,const UScriptStruct * >> FMeshNoise::GetInputs() const
```

AST · строки 16–24

```
18 Объявляет — TArray<TPair<FText, const UScriptStruct*>> Inputs;
20 Вызывает Inputs.Emplace(TextInputMesh, UE::Mutable::FMeshAdapter::StaticStruct())
21 Вызывает Inputs.Emplace(TextInputFactor, UE::Mutable::FFloatAdapter::StaticStruct())
23 Возвращает Inputs
```

<a id="sym-276072"></a>

## FMeshNoise::GetOutput

Plugins/Experimental/MutableExtensionExample/Source/MutableExtensionExample/Private/MeshNoise.cpp, строка 27 · function

```
TPair<FText,const UScriptStruct * > FMeshNoise::GetOutput() const
```

AST · строки 27–30

```
29 Возвращает MakeTuple(LOCTEXT("Mesh", "Mesh"), UE::Mutable::FMeshAdapter::StaticStruct())
```

<a id="sym-276073"></a>

## FMeshNoise::Evaluate

Plugins/Experimental/MutableExtensionExample/Source/MutableExtensionExample/Private/MeshNoise.cpp, строка 33 · function

```
void FMeshNoise::Evaluate(UE::Mutable::FContext & Context) const
```

AST · строки 33–58

```
36 Объявляет — UE::Mutable::FValue Input = UE::Mutable::CopyOrMove(Context.GetInput(TextInputMesh));
39 Объявляет — UE::Mutable::FMeshAdapter& Mesh = Input.Get<UE::Mutable::FMeshAdapter>();
42 Объявляет — const float Factor = Context.GetInput(TextInputFactor).Get<UE::Mutable::FFloatAdapter>().GetValue();
45 Объявляет — FRandomStream Random(Seed);
47 Цикл — for (int32 Index = 0; Index < Mesh.GetNumVertices(); ++Index)
49   Объявляет — FVector3f Vertex = Mesh.GetVertex(Index);
51   Обновляет Vertex операцией += с static_cast<FVector3f>(Random.GetUnitVector()) * Factor
53   Вызывает Mesh.SetVertex(Index, Vertex)
57 Вызывает Context.SetOutput(MoveTemp(Input))
```

<a id="sym-276074"></a>

## IMPLEMENT_MODULE

Plugins/Experimental/MutableExtensionExample/Source/MutableExtensionExample/Private/MutableExtensionExampleModule.cpp, строка 11 · prototype

```
IMPLEMENT_MODULE(FMutableExtensionExampleModule,MutableExtensionExample)
```

[Одноимённые определения макроса](macros.md#macro-656)

<a id="sym-276075"></a>

## FMutableExtensionExampleModule::StartupModule

Plugins/Experimental/MutableExtensionExample/Source/MutableExtensionExample/Private/MutableExtensionExampleModule.cpp, строка 14 · function

```
void FMutableExtensionExampleModule::StartupModule()
```

AST · строки 14–21

```
16 Объявляет — ICustomizableObjectModule& Module = ICustomizableObjectModule::Get();
18 Вызывает Module.RegisterExternalOperation(FMeshIdentity::StaticStruct())
19 Вызывает Module.RegisterExternalOperation(FMeshNoise::StaticStruct())
20 Вызывает Module.RegisterExternalOperation(FMeshClipSphere::StaticStruct())
```

<a id="sym-276076"></a>

## FMutableExtensionExampleModule::ShutdownModule

Plugins/Experimental/MutableExtensionExample/Source/MutableExtensionExample/Private/MutableExtensionExampleModule.cpp, строка 24 · function

```
void FMutableExtensionExampleModule::ShutdownModule()
```

AST · строки 24–31

```
26 Объявляет — ICustomizableObjectModule& Module = ICustomizableObjectModule::Get();
28 Вызывает Module.UnregisterExternalOperation(FMeshIdentity::StaticStruct())
29 Вызывает Module.UnregisterExternalOperation(FMeshNoise::StaticStruct())
30 Вызывает Module.UnregisterExternalOperation(FMeshClipSphere::StaticStruct())
```

<a id="sym-276077"></a>

## FMeshClipSphere::~FMeshClipSphere

Plugins/Experimental/MutableExtensionExample/Source/MutableExtensionExample/Public/MeshClipSphere.h, строка 15 · prototype

```
FMeshClipSphere::~FMeshClipSphere()
```

Явное объявление · строки 15–15

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-276078"></a>

## FMeshClipSphere::GetInputs

Plugins/Experimental/MutableExtensionExample/Source/MutableExtensionExample/Public/MeshClipSphere.h, строка 16 · prototype

```
TArray<TPair<FText,const UScriptStruct * >> FMeshClipSphere::GetInputs() const
```

[Разбор связанной реализации](symbols-0277.md#sym-276065)

<a id="sym-276079"></a>

## FMeshClipSphere::GetOutput

Plugins/Experimental/MutableExtensionExample/Source/MutableExtensionExample/Public/MeshClipSphere.h, строка 17 · prototype

```
TPair<FText,const UScriptStruct * > FMeshClipSphere::GetOutput() const
```

[Разбор связанной реализации](symbols-0277.md#sym-276066)

<a id="sym-276080"></a>

## FMeshClipSphere::Evaluate

Plugins/Experimental/MutableExtensionExample/Source/MutableExtensionExample/Public/MeshClipSphere.h, строка 18 · prototype

```
void FMeshClipSphere::Evaluate(UE::Mutable::FContext & Context) const
```

[Разбор связанной реализации](symbols-0277.md#sym-276067)

<a id="sym-276081"></a>

## FMeshIdentity::~FMeshIdentity

Plugins/Experimental/MutableExtensionExample/Source/MutableExtensionExample/Public/MeshIdentity.h, строка 15 · prototype

```
FMeshIdentity::~FMeshIdentity()
```

Явное объявление · строки 15–15

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-276082"></a>

## FMeshIdentity::GetInputs

Plugins/Experimental/MutableExtensionExample/Source/MutableExtensionExample/Public/MeshIdentity.h, строка 16 · prototype

```
TArray<TPair<FText,const UScriptStruct * >> FMeshIdentity::GetInputs() const
```

[Разбор связанной реализации](symbols-0277.md#sym-276068)

<a id="sym-276083"></a>

## FMeshIdentity::GetOutput

Plugins/Experimental/MutableExtensionExample/Source/MutableExtensionExample/Public/MeshIdentity.h, строка 17 · prototype

```
TPair<FText,const UScriptStruct * > FMeshIdentity::GetOutput() const
```

[Разбор связанной реализации](symbols-0277.md#sym-276069)

<a id="sym-276084"></a>

## FMeshIdentity::Evaluate

Plugins/Experimental/MutableExtensionExample/Source/MutableExtensionExample/Public/MeshIdentity.h, строка 18 · prototype

```
void FMeshIdentity::Evaluate(UE::Mutable::FContext & Context) const
```

[Разбор связанной реализации](symbols-0277.md#sym-276070)

<a id="sym-276085"></a>

## FMeshNoise::GetInputs

Plugins/Experimental/MutableExtensionExample/Source/MutableExtensionExample/Public/MeshNoise.h, строка 15 · prototype

```
TArray<TPair<FText,const UScriptStruct * >> FMeshNoise::GetInputs() const
```

[Разбор связанной реализации](symbols-0277.md#sym-276071)

<a id="sym-276086"></a>

## FMeshNoise::GetOutput

Plugins/Experimental/MutableExtensionExample/Source/MutableExtensionExample/Public/MeshNoise.h, строка 16 · prototype

```
TPair<FText,const UScriptStruct * > FMeshNoise::GetOutput() const
```

[Разбор связанной реализации](symbols-0277.md#sym-276072)

<a id="sym-276087"></a>

## FMeshNoise::Evaluate

Plugins/Experimental/MutableExtensionExample/Source/MutableExtensionExample/Public/MeshNoise.h, строка 17 · prototype

```
void FMeshNoise::Evaluate(UE::Mutable::FContext & Context) const
```

[Разбор связанной реализации](symbols-0277.md#sym-276073)

<a id="sym-276088"></a>

## FMutableExtensionExampleModule::StartupModule

Plugins/Experimental/MutableExtensionExample/Source/MutableExtensionExample/Public/MutableExtensionExampleModule.h, строка 10 · prototype

```
void FMutableExtensionExampleModule::StartupModule()
```

[Разбор связанной реализации](symbols-0277.md#sym-276075)

<a id="sym-276089"></a>

## FMutableExtensionExampleModule::ShutdownModule

Plugins/Experimental/MutableExtensionExample/Source/MutableExtensionExample/Public/MutableExtensionExampleModule.h, строка 11 · prototype

```
void FMutableExtensionExampleModule::ShutdownModule()
```

[Разбор связанной реализации](symbols-0277.md#sym-276076)

<a id="sym-276090"></a>

## FCustomizableObjectPopulationCharacteristic::GENERATED_USTRUCT_BODY

Plugins/Experimental/MutablePopulation/Source/CustomizableObjectPopulation/Internal/MuCOP/CustomizableObjectPopulationCharacteristic.h, строка 14 · prototype

```
FCustomizableObjectPopulationCharacteristic::GENERATED_USTRUCT_BODY()
```

[Одноимённые определения макроса](macros.md#macro-576)

<a id="sym-276091"></a>

## FConstraintRanges::FConstraintRanges

Plugins/Experimental/MutablePopulation/Source/CustomizableObjectPopulation/Internal/MuCOP/CustomizableObjectPopulationConstraint.h, строка 43 · function

```
GENERATED_USTRUCT_BODY () FConstraintRanges::FConstraintRanges()
```

AST · строки 43–47

```
43 Инициализирует — : MinimumValue(0.0f), MaximumValue(0.0f), RangeWeight(1)
47 Пустое тело функции.
```

<a id="sym-276092"></a>

## FCustomizableObjectPopulationConstraint::FCustomizableObjectPopulationConstraint

Plugins/Experimental/MutablePopulation/Source/CustomizableObjectPopulation/Internal/MuCOP/CustomizableObjectPopulationConstraint.h, строка 71 · function

```
GENERATED_USTRUCT_BODY () FCustomizableObjectPopulationConstraint::FCustomizableObjectPopulationConstraint()
```

AST · строки 71–80

```
71 Инициализирует — : Type(EPopulationConstraintType::NONE), ConstraintWeight(1), TrueWeight(1), FalseWeight(1), DiscreteValue(""), DiscreteColor(FLinearColor(EForceInit::ForceInit)), Curve(nullptr), CurveColor(ECurveColor::RED)
80 Пустое тело функции.
```

<a id="sym-276093"></a>

## UCustomizableObjectPopulation::UCustomizableObjectPopulation

Plugins/Experimental/MutablePopulation/Source/CustomizableObjectPopulation/Private/MuCOP/CustomizableObjectPopulation.cpp, строка 29 · function

```
UCustomizableObjectPopulation::UCustomizableObjectPopulation()
```

AST · строки 29–32

```
31 Записывает в Generator значение NewObject<UCustomizableObjectPopulationGenerator>()
```

<a id="sym-276094"></a>

## UCustomizableObjectPopulation::GeneratePopulation

Plugins/Experimental/MutablePopulation/Source/CustomizableObjectPopulation/Private/MuCOP/CustomizableObjectPopulation.cpp, строка 34 · function

```
int32 UCustomizableObjectPopulation::GeneratePopulation(TArray<UCustomizableObjectInstance * > & OutInstances,int32 NumInstancesToGenerate) const
```

AST · строки 34–42

```
36 Если (Generator)
38   Возвращает Generator->GeneratePopulation(OutInstances, NumInstancesToGenerate)
41 Возвращает -1
```

<a id="sym-276095"></a>

## UCustomizableObjectPopulation::RegeneratePopulation

Plugins/Experimental/MutablePopulation/Source/CustomizableObjectPopulation/Private/MuCOP/CustomizableObjectPopulation.cpp, строка 44 · function

```
bool UCustomizableObjectPopulation::RegeneratePopulation(int32 Seed,TArray<UCustomizableObjectInstance * > & OutInstances,int32 NumInstancesToGenerate) const
```

AST · строки 44–53

```
46 Если (Generator)
48   Вызывает Generator->RegeneratePopulation(Seed, OutInstances, NumInstancesToGenerate)
49   Возвращает true
52 Возвращает false
```

<a id="sym-276096"></a>

## UCustomizableObjectPopulation::IsValidPopulation

Plugins/Experimental/MutablePopulation/Source/CustomizableObjectPopulation/Private/MuCOP/CustomizableObjectPopulation.cpp, строка 55 · function

```
bool UCustomizableObjectPopulation::IsValidPopulation() const
```

AST · строки 55–66

```
57 Цикл — for (int32 i = 0; i < ClassWeights.Num(); ++i)
59   Если (ClassWeights[i].Class == nullptr)
61     Возвращает false
65 Возвращает true
```

<a id="sym-276097"></a>

## UCustomizableObjectPopulation::HasGenerator

Plugins/Experimental/MutablePopulation/Source/CustomizableObjectPopulation/Private/MuCOP/CustomizableObjectPopulation.cpp, строка 68 · function

```
bool UCustomizableObjectPopulation::HasGenerator() const
```

Результат определяет оператор != для левого операнда Generator и правого операнда nullptr.

AST · строки 68–71

```
70 Возвращает Generator!=nullptr
```

<a id="sym-276098"></a>

## CompilePopulationClass

Plugins/Experimental/MutablePopulation/Source/CustomizableObjectPopulation/Private/MuCOP/CustomizableObjectPopulation.cpp, строка 76 · prototype

```
FCustomizableObjectPopulationClassGenerator CompilePopulationClass(UCustomizableObjectPopulationClass * InPopulationClass)
```

[Разбор связанной реализации](symbols-0277.md#sym-276121)

<a id="sym-276099"></a>

## UCustomizableObjectPopulation::CompilePopulation

Plugins/Experimental/MutablePopulation/Source/CustomizableObjectPopulation/Private/MuCOP/CustomizableObjectPopulation.cpp, строка 78 · function

```
void UCustomizableObjectPopulation::CompilePopulation(UCustomizableObjectPopulationGenerator * NewGenerator)
```

AST · строки 78–86

```
80 Если (NewGenerator)
82   Записывает в Generator значение NewGenerator
85 Вызывает CompilePopulationInternal(this)
```

<a id="sym-276100"></a>

## UCustomizableObjectPopulation::BeginCacheForCookedPlatformData

Plugins/Experimental/MutablePopulation/Source/CustomizableObjectPopulation/Private/MuCOP/CustomizableObjectPopulation.cpp, строка 89 · function

```
void UCustomizableObjectPopulation::BeginCacheForCookedPlatformData(const ITargetPlatform * TargetPlatform)
```

AST · строки 89–100

```
91 Если (IsValidPopulation())
93   Цикл — for (int32 i = 0; i < ClassWeights.Num(); ++i)
95     Вызывает check(ClassWeights[i].Class->CustomizableObject->IsCompiled())
98   Вызывает CompilePopulation(Generator)
```

<a id="sym-276101"></a>

## UCustomizableObjectPopulation::IsCachedCookedPlatformDataLoaded

Plugins/Experimental/MutablePopulation/Source/CustomizableObjectPopulation/Private/MuCOP/CustomizableObjectPopulation.cpp, строка 102 · function

```
bool UCustomizableObjectPopulation::IsCachedCookedPlatformDataLoaded(const ITargetPlatform * TargetPlatform)
```

AST · строки 102–105

```
104 Возвращает Generator && Generator->IsCompiledForCook()
```

<a id="sym-276102"></a>

## UCustomizableObjectPopulation::CompilePopulationInternal

Plugins/Experimental/MutablePopulation/Source/CustomizableObjectPopulation/Private/MuCOP/CustomizableObjectPopulation.cpp, строка 107 · function

```
void UCustomizableObjectPopulation::CompilePopulationInternal(UCustomizableObjectPopulation * InPopulation)
```

AST · строки 107–147

```
109 Если (!Generator)
111   Завершает вызов без значения
114 Объявляет — TArray<FClassWeightPair> SortedClassWeights = InPopulation->ClassWeights;
117 Вызывает SortedClassWeights.Sort( [](const FClassWeightPair& A, const FClassWeightPair& B) { return A.Class->Name.Compare(B.Class->Name) < 0; })
121 Объявляет — TArray<UCustomizableObject*> PopulationObjects;
122 Объявляет — TSharedPtr<FCustomizableObjectPopulationGeneratorPrivate> Private = MakeShareable(new FCustomizableObjectPopulationGeneratorPrivate());
124 Вызывает PopulationObjects.SetNum(SortedClassWeights.Num())
125 Цикл — for (int32 I = 0; I < SortedClassWeights.Num(); ++I)
127   Записывает в PopulationObjects[I] значение SortedClassWeights[I].Class->CustomizableObject
130 Объявляет — TArray<int32> SamplerWeights;
131 Вызывает SamplerWeights.SetNum(SortedClassWeights.Num())
132 Цикл — for (int32 I = 0; I < SamplerWeights.Num(); ++I)
134   Записывает в SamplerWeights[I] значение SortedClassWeights[I].ClassWeight
137 Записывает в Private->ClassSampler значение FPopulationClassSampler(SamplerWeights)
139 Объявляет — const int32 NumClasses = SortedClassWeights.Num();
140 Вызывает Private->ClassGenerators.Empty(NumClasses)
141 Цикл — for (int32 I = 0; I < NumClasses; ++I)
143   Вызывает Private->ClassGenerators.Emplace(CompilePopulationClass(SortedClassWeights[I].Class))
146 Вызывает Generator->Init(PopulationObjects, Private)
```

<a id="sym-276103"></a>

## UCustomizableObjectPopulation::CompilePopulationInternal::__anonb77bfe7c0102

Plugins/Experimental/MutablePopulation/Source/CustomizableObjectPopulation/Private/MuCOP/CustomizableObjectPopulation.cpp, строка 119 · function

```
UCustomizableObjectPopulation::CompilePopulationInternal::__anonb77bfe7c0102(const FClassWeightPair& A, const FClassWeightPair& B)
```

Лямбда AST · строки 119–119

```
118 Захват лямбды — []
119 Возвращает A.Class->Name.Compare(B.Class->Name) < 0
```

<a id="sym-276104"></a>

## __anonb77bfe7c0211::IsAnyTagInList

Plugins/Experimental/MutablePopulation/Source/CustomizableObjectPopulation/Private/MuCOP/CustomizableObjectPopulation.cpp, строка 152 · function

```
bool __anonb77bfe7c0211::IsAnyTagInList(const TArray<FString> & Tags,const TArray<FString> & List)
```

AST · строки 152–163

```
154 Перебор — for (const FString& Tag : Tags)
156   Если (List.Contains(Tag))
158     Возвращает true
162 Возвращает false
```

<a id="sym-276105"></a>

## CompileBoolSamplers

Plugins/Experimental/MutablePopulation/Source/CustomizableObjectPopulation/Private/MuCOP/CustomizableObjectPopulation.cpp, строка 168 · function

```
void CompileBoolSamplers(TArray<FString> & InBoolParamNames,UCustomizableObjectPopulationClass * PopulationClass,FCustomizableObjectPopulationClassGenerator & InOutGenerator)
```

AST · строки 168–267

```
175 Вызывает InBoolParamNames.Sort([](const FString& A, const FString& B) { return A.Compare(B) < 0; })
177 Перебор — for (FString& BoolParamName : InBoolParamNames)
179   Объявляет — FParameterTags* ParamTagsFound = PopulationClass->CustomizableObject->GetPrivate()->GetCustomizableObjectParametersTags().Find(BoolParamName);
181   Объявляет — const TArray<FString> EmptyTagArray;
182   Объявляет — const TArray<FString>& ParamTags = ParamTagsFound ? ParamTagsFound->Tags : EmptyTagArray;
184   Объявляет — const bool bIsAllowlisted = IsAnyTagInList(ParamTags, PopulationClass->Allowlist);
185   Объявляет — const bool bIsBlocklisted = IsAnyTagInList(ParamTags, PopulationClass->Blocklist);
186   Объявляет — const bool bIsTagged = bIsAllowlisted || bIsBlocklisted;
189   Объявляет — int32 FalseParamWeight = static_cast<int32>(bIsBlocklisted || !bIsTagged);
190   Объявляет — int32 TrueParamWeight = static_cast<int32>((bIsAllowlisted && !bIsBlocklisted) || !bIsTagged);
192   Объявляет — FCustomizableObjectPopulationCharacteristic* CharacteristicFound = PopulationClass->Characteristics.FindByPredicate( [&BoolParamName](FCustomizableObjectPopulationCharacteristic& Char) { return Char.ParameterName == BoolParamName; });
195   Объявляет — int32 ValidConstraintsFound = 0;
196   Объявляет — int32 InvalidConstraintsFound = 0;
198   Объявляет — TArray<int32> ConstraintWeights;
199   Объявляет — TArray<FConstraintIndex> SamplerIDs;
201   Если (CharacteristicFound)
203     Перебор — for (FCustomizableObjectPopulationConstraint& C : CharacteristicFound->Constraints)
205       Объявляет — const bool bIsValidType = C.Type == EPopulationConstraintType::BOOL || C.Type == EPopulationConstraintType::TAG;
208       Если (!bIsValidType)
210         Операция — ++InvalidConstraintsFound
211         Переходит к следующей итерации — continue;
214       Операция — ++ValidConstraintsFound
216       Если (ValidConstraintsFound > 1)
218         Переходит к следующей итерации — continue;
222       Если (C.Type == EPopulationConstraintType::BOOL)
224         Записывает в TrueParamWeight значение FMath::Max(C.TrueWeight, 0)
225         Записывает в FalseParamWeight значение FMath::Max(C.FalseWeight, 0)
227         Если (C.TrueWeight + C.FalseWeight <= 0)
229           Операция — --ValidConstraintsFound
231         Иначе
233           Вызывает InOutGenerator.BoolSamplers.Emplace(TrueParamWeight, FalseParamWeight)
234           Вызывает SamplerIDs.Add(FConstraintIndex(InOutGenerator.BoolSamplers.Num() - 1, EPopulationSamplerType::BOOL))
235           Вызывает ConstraintWeights.Add(C.ConstraintWeight)
238       Иначе
238         Если (C.Type == EPopulationConstraintType::TAG)
240           Объявляет — const bool bConstraintBlocklisted = IsAnyTagInList(ParamTags, C.Blocklist);
241           Объявляет — const bool bConstraintAllowlisted = IsAnyTagInList(ParamTags, C.Allowlist);
242           Объявляет — const bool bIsConstraintTagged = bConstraintBlocklisted || bConstraintAllowlisted;
245           Если (bIsConstraintTagged)
247             Записывает в TrueParamWeight значение static_cast<int32>(bConstraintAllowlisted && !bConstraintBlocklisted)
248             Записывает в FalseParamWeight значение static_cast<int32>(bConstraintBlocklisted)
250             Вызывает InOutGenerator.BoolSamplers.Emplace(TrueParamWeight, FalseParamWeight)
251             Вызывает SamplerIDs.Add(FConstraintIndex(InOutGenerator.BoolSamplers.Num() - 1, EPopulationSamplerType::BOOL))
252             Вызывает ConstraintWeights.Add(C.ConstraintWeight)
258   Если (ValidConstraintsFound < 1)
260     Вызывает InOutGenerator.BoolSamplers.Emplace(1, 1)
261     Вызывает SamplerIDs.Add(FConstraintIndex(InOutGenerator.BoolSamplers.Num() - 1, EPopulationSamplerType::BOOL))
262     Вызывает ConstraintWeights.Add(1)
265   Вызывает InOutGenerator.ConstraintSamplers.Emplace(ConstraintWeights, BoolParamName, SamplerIDs)
```

<a id="sym-276106"></a>

## CompileBoolSamplers::__anonb77bfe7c0302

Plugins/Experimental/MutablePopulation/Source/CustomizableObjectPopulation/Private/MuCOP/CustomizableObjectPopulation.cpp, строка 175 · function

```
CompileBoolSamplers::__anonb77bfe7c0302(const FString& A, const FString& B)
```

Лямбда AST · строки 175–175

```
175 Захват лямбды — []
175 Возвращает A.Compare(B) < 0
```

<a id="sym-276107"></a>

## CompileBoolSamplers::__anonb77bfe7c0402

Plugins/Experimental/MutablePopulation/Source/CustomizableObjectPopulation/Private/MuCOP/CustomizableObjectPopulation.cpp, строка 193 · function

```
CompileBoolSamplers::__anonb77bfe7c0402(FCustomizableObjectPopulationCharacteristic& Char)
```

Лямбда AST · строки 193–193

```
193 Захват лямбды — [&BoolParamName]
193 Возвращает Char.ParameterName == BoolParamName
```

<a id="sym-276108"></a>

## CompileFloatSamplers

Plugins/Experimental/MutablePopulation/Source/CustomizableObjectPopulation/Private/MuCOP/CustomizableObjectPopulation.cpp, строка 270 · function

```
void CompileFloatSamplers(TArray<FString> & InFloatParamNames,UCustomizableObjectPopulationClass * PopulationClass,FCustomizableObjectPopulationClassGenerator & InOutGenerator)
```

AST · строки 270–373

```
277 Вызывает InFloatParamNames.Sort([](const FString& A, const FString& B) { return A.Compare(B) < 0; })
279 Перебор — for (FString& FloatParamName : InFloatParamNames)
281   Объявляет — TArray<int32> ConstraintWeights;
282   Объявляет — TArray<FConstraintIndex> SamplerIDs;
283   Объявляет — FCustomizableObjectPopulationCharacteristic* CharacteristicFound = PopulationClass->Characteristics.FindByPredicate( [&FloatParamName](FCustomizableObjectPopulationCharacteristic& C) { return C.ParameterName == FloatParamName; });
286   Если (!CharacteristicFound)
288     Вызывает InOutGenerator.UniformFloatSamplers.Emplace(FFloatUniformSampler())
289     Вызывает SamplerIDs.Add(FConstraintIndex(InOutGenerator.UniformFloatSamplers.Num() - 1, EPopulationSamplerType::UNIFORM_FLOAT))
290     Вызывает ConstraintWeights.Add(1)
291     Вызывает InOutGenerator.ConstraintSamplers.Emplace(ConstraintWeights, FloatParamName, SamplerIDs)
292     Переходит к следующей итерации — continue;
295   Объявляет — int32 ValidConstraintsFound = 0;
296   Объявляет — int32 InvalidConstraintsFound = 0;
298   Объявляет — TArray<FCustomizableObjectPopulationConstraint>& Constraints = CharacteristicFound->Constraints;
299   Цикл — for (int32 I = 0; I < Constraints.Num(); ++I)
301     Объявляет — FCustomizableObjectPopulationConstraint& C = Constraints[I];
303     Объявляет — const bool bIsValidType = C.Type == EPopulationConstraintType::CURVE || C.Type == EPopulationConstraintType::RANGE || C.Type == EPopulationConstraintType::DISCRETE_FLOAT;
307     Если (!bIsValidType)
309       Операция — ++InvalidConstraintsFound
310       Переходит к следующей итерации — continue;
313     Операция — ++ValidConstraintsFound
315     Если (C.Type == EPopulationConstraintType::CURVE)
317       Если (C.Curve)
319         Если (UCurveFloat* FloatCurve = Cast<UCurveFloat>(C.Curve))
321           Вызывает InOutGenerator.CurveSamplers.Emplace(FloatCurve->FloatCurve)
323         Иначе
323           Если (UCurveLinearColor* ColorCurve = Cast<UCurveLinearColor>(C.Curve))
325             Вызывает InOutGenerator.CurveSamplers.Emplace(ColorCurve->FloatCurves[(int32)C.CurveColor])
327           Иначе
327             Если (UCurveVector* VectorCurve = Cast<UCurveVector>(C.Curve))
329               Вызывает InOutGenerator.CurveSamplers.Emplace(VectorCurve->FloatCurves[(int32)C.CurveColor])
331         Вызывает SamplerIDs.Add(FConstraintIndex(InOutGenerator.CurveSamplers.Num() - 1, EPopulationSamplerType::CURVE))
332         Вызывает ConstraintWeights.Add(C.ConstraintWeight)
334       Иначе
336         Операция — --ValidConstraintsFound
339     Иначе
339       Если (C.Type == EPopulationConstraintType::RANGE || C.Type == EPopulationConstraintType::DISCRETE_FLOAT)
341         Если (C.Ranges.Num() == 0)
343           Операция — --ValidConstraintsFound
345         Иначе
347           Объявляет — TArray<TTuple<float, float>> SamplerRanges;
348           Объявляет — TArray<int32> SamplerWeights;
349           Вызывает SamplerRanges.SetNum(C.Ranges.Num())
350           Вызывает SamplerWeights.SetNum(C.Ranges.Num())
351           Цикл — for (int32 RangeIdx = 0; RangeIdx < C.Ranges.Num(); ++RangeIdx)
353             Объявляет — const FConstraintRanges& Range = C.Ranges[RangeIdx];
354             Записывает в SamplerRanges[RangeIdx] значение MakeTuple(Range.MinimumValue, Range.MaximumValue)
355             Записывает в SamplerWeights[RangeIdx] значение Range.RangeWeight
357           Вызывает InOutGenerator.RangesSamplers.Emplace(SamplerWeights, SamplerRanges)
358           Вызывает SamplerIDs.Add(FConstraintIndex(InOutGenerator.RangesSamplers.Num() - 1, EPopulationSamplerType::RANGE))
359           Вызывает ConstraintWeights.Add(C.ConstraintWeight)
364   Если (ValidConstraintsFound < 1)
366     Вызывает InOutGenerator.UniformFloatSamplers.Emplace(FFloatUniformSampler())
367     Вызывает SamplerIDs.Add(FConstraintIndex(InOutGenerator.UniformFloatSamplers.Num() - 1, EPopulationSamplerType::UNIFORM_FLOAT))
368     Вызывает ConstraintWeights.Add(1)
371   Вызывает InOutGenerator.ConstraintSamplers.Emplace(ConstraintWeights, FloatParamName, SamplerIDs)
```

<a id="sym-276109"></a>

## CompileFloatSamplers::__anonb77bfe7c0502

Plugins/Experimental/MutablePopulation/Source/CustomizableObjectPopulation/Private/MuCOP/CustomizableObjectPopulation.cpp, строка 277 · function

```
CompileFloatSamplers::__anonb77bfe7c0502(const FString& A, const FString& B)
```

Лямбда AST · строки 277–277

```
277 Захват лямбды — []
277 Возвращает A.Compare(B) < 0
```

<a id="sym-276110"></a>

## CompileFloatSamplers::__anonb77bfe7c0602

Plugins/Experimental/MutablePopulation/Source/CustomizableObjectPopulation/Private/MuCOP/CustomizableObjectPopulation.cpp, строка 284 · function

```
CompileFloatSamplers::__anonb77bfe7c0602(FCustomizableObjectPopulationCharacteristic& C)
```

Лямбда AST · строки 284–284

```
284 Захват лямбды — [&FloatParamName]
284 Возвращает C.ParameterName == FloatParamName
```

<a id="sym-276111"></a>

## CompileColorSamplers

Plugins/Experimental/MutablePopulation/Source/CustomizableObjectPopulation/Private/MuCOP/CustomizableObjectPopulation.cpp, строка 376 · function

```
void CompileColorSamplers(TArray<FString> & InColorParamNames,UCustomizableObjectPopulationClass * PopulationClass,FCustomizableObjectPopulationClassGenerator & InOutGenerator)
```

AST · строки 376–447

```
383 Вызывает InColorParamNames.Sort([](const FString& A, const FString& B) { return A.Compare(B) < 0; })
385 Перебор — for (FString& ColorParamName : InColorParamNames)
387   Объявляет — TArray<int32> ConstraintWeights;
388   Объявляет — TArray<FConstraintIndex> SamplerIDs;
389   Объявляет — FCustomizableObjectPopulationCharacteristic* CharacteristicFound = PopulationClass->Characteristics.FindByPredicate( [&ColorParamName](FCustomizableObjectPopulationCharacteristic& C) { return C.ParameterName == ColorParamName; });
392   Если (!CharacteristicFound)
395     Переходит к следующей итерации — continue;
398   Объявляет — int32 ValidConstraintsFound = 0;
399   Объявляет — int32 InvalidConstraintsFound = 0;
401   Объявляет — TArray<FCustomizableObjectPopulationConstraint>& Constraints = CharacteristicFound->Constraints;
402   Цикл — for (int32 I = 0; I < Constraints.Num(); ++I)
404     Объявляет — FCustomizableObjectPopulationConstraint& C = Constraints[I];
406     Объявляет — const bool bIsValidType = C.Type == EPopulationConstraintType::CURVE_COLOR || C.Type == EPopulationConstraintType::DISCRETE_COLOR;
409     Если (!bIsValidType)
411       Операция — ++InvalidConstraintsFound
412       Переходит к следующей итерации — continue;
416     Если (C.Type == EPopulationConstraintType::CURVE_COLOR)
418       Если (C.Curve)
420         Если (UCurveLinearColor* ColorCurve = Cast<UCurveLinearColor>(C.Curve))
422           Вызывает InOutGenerator.UniformColorSamplers.Emplace(*ColorCurve)
423           Вызывает SamplerIDs.Add(FConstraintIndex(InOutGenerator.UniformColorSamplers.Num() - 1, EPopulationSamplerType::UNIFORM_CURVE_COLOR))
424           Вызывает ConstraintWeights.Add(C.ConstraintWeight)
425           Операция — ++ValidConstraintsFound
429     Иначе
429       Если (C.Type == EPopulationConstraintType::DISCRETE_COLOR)
431         Вызывает InOutGenerator.ConstantColors.Emplace(C.DiscreteColor)
432         Вызывает SamplerIDs.Add(FConstraintIndex(InOutGenerator.ConstantColors.Num() - 1, EPopulationSamplerType::CONSTANT_COLOR))
433         Вызывает ConstraintWeights.Add(C.ConstraintWeight)
434         Операция — ++ValidConstraintsFound
438   Если (ValidConstraintsFound < 1)
442   Иначе
444     Вызывает InOutGenerator.ConstraintSamplers.Emplace(ConstraintWeights, ColorParamName, SamplerIDs)
```

<a id="sym-276112"></a>

## CompileColorSamplers::__anonb77bfe7c0702

Plugins/Experimental/MutablePopulation/Source/CustomizableObjectPopulation/Private/MuCOP/CustomizableObjectPopulation.cpp, строка 383 · function

```
CompileColorSamplers::__anonb77bfe7c0702(const FString& A, const FString& B)
```

Лямбда AST · строки 383–383

```
383 Захват лямбды — []
383 Возвращает A.Compare(B) < 0
```

<a id="sym-276113"></a>

## CompileColorSamplers::__anonb77bfe7c0802

Plugins/Experimental/MutablePopulation/Source/CustomizableObjectPopulation/Private/MuCOP/CustomizableObjectPopulation.cpp, строка 390 · function

```
CompileColorSamplers::__anonb77bfe7c0802(FCustomizableObjectPopulationCharacteristic& C)
```

Лямбда AST · строки 390–390

```
390 Захват лямбды — [&ColorParamName]
390 Возвращает C.ParameterName == ColorParamName
```

<a id="sym-276114"></a>

## __anonb77bfe7c0911::WeightParamOptionsTags

Plugins/Experimental/MutablePopulation/Source/CustomizableObjectPopulation/Private/MuCOP/CustomizableObjectPopulation.cpp, строка 452 · function

```
void __anonb77bfe7c0911::WeightParamOptionsTags(const TArray<FString> & Allowlist,const TArray<FString> & Blocklist,const TArray<TArray<FString>> & InOptionTags,TArray<int32> & InOutOptionWeights)
```

AST · строки 452–497

```
458 Объявляет — bool foundAnyTagRelevant = false;
459 Объявляет — const int32 NumOptions = InOptionTags.Num();
462 Объявляет — bool bSomeOptionHasSomeTagInAllowlist = false;
463 Цикл — for (int32 I = 0; I < NumOptions; ++I)
465   Если (IsAnyTagInList(InOptionTags[I], Allowlist))
467     Записывает в InOutOptionWeights[I] значение 1
468     Записывает в bSomeOptionHasSomeTagInAllowlist значение true
473 Объявляет — bool bSomeOptionHasSomeTagInBlocklist = false;
474 Цикл — for (int32 I = 0; I < NumOptions; ++I)
476   Если (IsAnyTagInList(InOptionTags[I], Blocklist))
478     Записывает в InOutOptionWeights[I] значение 0
479     Записывает в bSomeOptionHasSomeTagInBlocklist значение true
481   Иначе
481     Если (bSomeOptionHasSomeTagInAllowlist && !IsAnyTagInList(InOptionTags[I], Allowlist))
483       Записывает в InOutOptionWeights[I] значение 0
488 Если (!bSomeOptionHasSomeTagInAllowlist && bSomeOptionHasSomeTagInBlocklist)
489   Цикл — for (int32 I = 0; I < NumOptions; ++I)
491     Если (!IsAnyTagInList(InOptionTags[I], Blocklist))
493       Записывает в InOutOptionWeights[I] значение 1
```

<a id="sym-276115"></a>

## __anonb77bfe7c0911::WeightParamCharacteristicDiscreteOptions

Plugins/Experimental/MutablePopulation/Source/CustomizableObjectPopulation/Private/MuCOP/CustomizableObjectPopulation.cpp, строка 499 · function

```
void __anonb77bfe7c0911::WeightParamCharacteristicDiscreteOptions(const FCustomizableObjectPopulationConstraint & Constraint,TArray<int32> & InOutDiscreteWeights,TArray<FString> ParameterOptions)
```

AST · строки 499–520

```
504 Вызывает check(InOutDiscreteWeights.Num() == ParameterOptions.Num())
506 Объявляет — int32 OptionIndex = ParameterOptions.Find(Constraint.DiscreteValue);
508 Цикл — for (int32 I = 0; I < InOutDiscreteWeights.Num(); ++I)
510   Записывает в InOutDiscreteWeights[I] значение (I == OptionIndex ? FMath::Max(Constraint.ConstraintWeight, 0) : 0)
```

<a id="sym-276116"></a>

## CompileIntSamplers

Plugins/Experimental/MutablePopulation/Source/CustomizableObjectPopulation/Private/MuCOP/CustomizableObjectPopulation.cpp, строка 525 · function

```
void CompileIntSamplers(TArray<FString> & InIntParamNames,UCustomizableObjectPopulationClass * PopulationClass,FCustomizableObjectPopulationClassGenerator & InOutGenerator)
```

AST · строки 525–649

```
530 Вызывает InIntParamNames.Sort([](const FString& A, const FString& B) { return A.Compare(B) < 0; })
533 Перебор — for (FString& IntParamName : InIntParamNames)
535   Объявляет — FParameterTags* ParamTagsFound = PopulationClass->CustomizableObject->GetPrivate()->GetCustomizableObjectParametersTags().Find(IntParamName);
537   Объявляет — TArray<FString> ParamTags = ParamTagsFound ? ParamTagsFound->Tags : TArray<FString>();
540   Объявляет — const bool bIsBlocklisted = IsAnyTagInList(ParamTags, PopulationClass->Blocklist);
542   Объявляет — const int32 ParamIndex = PopulationClass->CustomizableObject->GetPrivate()->FindParameter(IntParamName);
543   Объявляет — const int32 NumOptions = PopulationClass->CustomizableObject->GetPrivate()->GetEnumParameterNumValues(ParamIndex);
545   Объявляет — TArray<FString> Options;
546   Объявляет — TArray<TArray<FString>> OptionTags;
548   Вызывает Options.SetNum(NumOptions)
549   Вызывает OptionTags.SetNum(NumOptions)
552   Цикл — for (int32 I = 0; I < NumOptions; ++I)
554     Объявляет — FString OptionName = PopulationClass->CustomizableObject->GetPrivate()->GetIntParameterAvailableOption(ParamIndex, I);
555     Записывает в Options[I] значение OptionName
557     Если (ParamTagsFound)
559       Объявляет — FFParameterOptionsTags* FoundOptionTags = ParamTagsFound->ParameterOptions.Find(OptionName);
561       Если (FoundOptionTags)
563         Записывает в OptionTags[I] значение FoundOptionTags->Tags
566       Вызывает OptionTags[I].Append(ParamTags)
576   Объявляет — TArray<int32> ConstraintWeights;
577   Объявляет — TArray<FConstraintIndex> SamplerIDs;
579   Объявляет — bool bValidFound = false;
582   Объявляет — FCustomizableObjectPopulationCharacteristic* CharacteristicFound = PopulationClass->Characteristics.FindByPredicate( [&IntParamName](FCustomizableObjectPopulationCharacteristic& C) { return C.ParameterName == IntParamName; });
585   Если (CharacteristicFound)
587     Перебор — for (const FCustomizableObjectPopulationConstraint& Constraint : CharacteristicFound->Constraints)
589       Объявляет — TArray<int32> TagWeights;
590       Вызывает TagWeights.Init(0, NumOptions)
593       Вызывает WeightParamOptionsTags(PopulationClass->Allowlist, PopulationClass->Blocklist, OptionTags, TagWeights)
595       Выбор ветви — switch (Constraint.Type)
597         Ветка EPopulationConstraintType::TAG
599           Вызывает WeightParamOptionsTags(Constraint.Allowlist, Constraint.Blocklist, OptionTags, TagWeights)
600           Выходит из ближайшего цикла или switch — break;
602         Ветка EPopulationConstraintType::DISCRETE
604           Вызывает WeightParamCharacteristicDiscreteOptions(Constraint, TagWeights, Options)
605           Выходит из ближайшего цикла или switch — break;
607         Ветка default
609           Выходит из ближайшего цикла или switch — break;
614       Объявляет — int32* ValidWeightFound = TagWeights.FindByPredicate([](int32 V) { return V > 0; });
615       Если (ValidWeightFound)
617         Записывает в bValidFound значение true
618         Вызывает InOutGenerator.IntSamplers.Emplace(TagWeights, Options)
619         Вызывает SamplerIDs.Add(FConstraintIndex(InOutGenerator.IntSamplers.Num() - 1, EPopulationSamplerType::OPTION))
620         Вызывает ConstraintWeights.Add(Constraint.ConstraintWeight)
625   Если (bValidFound)
629   Иначе
631     Объявляет — TArray<int32> TagWeights;
632     Вызывает TagWeights.Init(0, NumOptions)
635     Вызывает WeightParamOptionsTags(PopulationClass->Allowlist, PopulationClass->Blocklist, OptionTags, TagWeights)
636     Объявляет — int32* ValidWeightFound = TagWeights.FindByPredicate([](int32 V) { return V > 0; });
637     Если (!ValidWeightFound)
639       Вызывает TagWeights.Init(1, TagWeights.Num())
642     Вызывает InOutGenerator.IntSamplers.Emplace(TagWeights, Options)
643     Вызывает SamplerIDs.Add(FConstraintIndex(InOutGenerator.IntSamplers.Num() - 1, EPopulationSamplerType::OPTION))
644     Вызывает ConstraintWeights.Add(1)
647   Вызывает InOutGenerator.ConstraintSamplers.Emplace(ConstraintWeights, IntParamName, SamplerIDs)
```

<a id="sym-276117"></a>

## CompileIntSamplers::__anonb77bfe7c0a02

Plugins/Experimental/MutablePopulation/Source/CustomizableObjectPopulation/Private/MuCOP/CustomizableObjectPopulation.cpp, строка 530 · function

```
CompileIntSamplers::__anonb77bfe7c0a02(const FString& A, const FString& B)
```

Лямбда AST · строки 530–530

```
530 Захват лямбды — []
530 Возвращает A.Compare(B) < 0
```

<a id="sym-276118"></a>

## CompileIntSamplers::__anonb77bfe7c0b02

Plugins/Experimental/MutablePopulation/Source/CustomizableObjectPopulation/Private/MuCOP/CustomizableObjectPopulation.cpp, строка 583 · function

```
CompileIntSamplers::__anonb77bfe7c0b02(FCustomizableObjectPopulationCharacteristic& C)
```

Лямбда AST · строки 583–583

```
583 Захват лямбды — [&IntParamName]
583 Возвращает C.ParameterName == IntParamName
```

<a id="sym-276119"></a>

## CompileIntSamplers::__anonb77bfe7c0c02

Plugins/Experimental/MutablePopulation/Source/CustomizableObjectPopulation/Private/MuCOP/CustomizableObjectPopulation.cpp, строка 614 · function

```
CompileIntSamplers::__anonb77bfe7c0c02(int32 V)
```

Лямбда AST · строки 614–614

```
614 Захват лямбды — []
614 Возвращает V > 0
```

<a id="sym-276120"></a>

## CompileIntSamplers::__anonb77bfe7c0d02

Plugins/Experimental/MutablePopulation/Source/CustomizableObjectPopulation/Private/MuCOP/CustomizableObjectPopulation.cpp, строка 636 · function

```
CompileIntSamplers::__anonb77bfe7c0d02(int32 V)
```

Лямбда AST · строки 636–636

```
636 Захват лямбды — []
636 Возвращает V > 0
```

<a id="sym-276121"></a>

## CompilePopulationClass

Plugins/Experimental/MutablePopulation/Source/CustomizableObjectPopulation/Private/MuCOP/CustomizableObjectPopulation.cpp, строка 652 · function

```
FCustomizableObjectPopulationClassGenerator CompilePopulationClass(UCustomizableObjectPopulationClass * InPopulationClass)
```

AST · строки 652–710

```
654 Объявляет — FCustomizableObjectPopulationClassGenerator ClassGenerator;
656 Если (!InPopulationClass)
658   Возвращает ClassGenerator
661 Объявляет — UCustomizableObject* ClassObject = InPopulationClass->CustomizableObject;
663 Если (!ClassObject)
665   Возвращает ClassGenerator
668 Объявляет — const int32 NumParameters = ClassObject->GetParameterCount();
670 Объявляет — TArray<FString> BoolParamNames;
671 Объявляет — TArray<FString> IntParamNames;
672 Объявляет — TArray<FString> FloatParamNames;
673 Объявляет — TArray<FString> ColorParamNames;
675 Цикл — for (int32 I = 0; I < NumParameters; ++I)
677   Объявляет — const EMutableParameterType ParamType = ClassObject->GetPrivate()->GetParameterType(I);
679   Выбор ветви — switch (ParamType)
681     Ветка EMutableParameterType::Bool
683       Вызывает BoolParamNames.Add(ClassObject->GetParameterName(I))
684       Выходит из ближайшего цикла или switch — break;
686     Ветка EMutableParameterType::Int
688       Вызывает IntParamNames.Add(ClassObject->GetParameterName(I))
689       Выходит из ближайшего цикла или switch — break;
691     Ветка EMutableParameterType::Float
693       Вызывает FloatParamNames.Add(ClassObject->GetParameterName(I))
694       Выходит из ближайшего цикла или switch — break;
696     Ветка EMutableParameterType::Color
698       Вызывает ColorParamNames.Add(ClassObject->GetParameterName(I))
699       Выходит из ближайшего цикла или switch — break;
704 Вызывает CompileBoolSamplers(BoolParamNames, InPopulationClass, ClassGenerator)
705 Вызывает CompileIntSamplers(IntParamNames, InPopulationClass, ClassGenerator)
706 Вызывает CompileFloatSamplers(FloatParamNames, InPopulationClass, ClassGenerator)
707 Вызывает CompileColorSamplers(ColorParamNames, InPopulationClass, ClassGenerator)
709 Возвращает ClassGenerator
```

<a id="sym-276122"></a>

## UCustomizableObjectPopulationClass::Serialize

Plugins/Experimental/MutablePopulation/Source/CustomizableObjectPopulation/Private/MuCOP/CustomizableObjectPopulationClass.cpp, строка 14 · function

```
void UCustomizableObjectPopulationClass::Serialize(FArchive & Ar)
```

AST · строки 14–19

```
16 Вызывает Super::Serialize(Ar)
18 Вызывает Ar.UsingCustomVersion(FCustomizableObjectPopulationCustomVersion::GUID)
```

<a id="sym-276123"></a>

## FCustomizableObjectPopulationClassGenerator::GenerateParameters

Plugins/Experimental/MutablePopulation/Source/CustomizableObjectPopulation/Private/MuCOP/CustomizableObjectPopulationGenerator.cpp, строка 15 · function

```
void FCustomizableObjectPopulationClassGenerator::GenerateParameters(FRandomStream & Rand,UCustomizableObjectInstance * Instance)
```

AST · строки 15–124

```
19 Перебор — for (const FConstraintSampler& ConstraintSampler : ConstraintSamplers)
21   Объявляет — const FString& ParamName = ConstraintSampler.ParameterName;
23   Если (ConstraintSampler.IsValidSampler())
25     Объявляет — UCustomizableObject* CustomizableObject = Instance->GetCustomizableObject();
27     Если (!CustomizableObject)
29       Завершает вызов без значения
32     Объявляет — const FConstraintIndex& SamplerIndex = ConstraintSampler.GetSamplerID(ConstraintSampler.Sample(Rand));
33     Выбор ветви — switch (SamplerIndex.SamplerType)
35       Ветка EPopulationSamplerType::BOOL
37         Объявляет — const bool SampledValue = BoolSamplers[SamplerIndex.SamplerIndex].Sample(Rand);
39         Если (Instance->ContainsBoolParameter(ParamName))
41           Вызывает Instance->SetBoolParameterSelectedOption(ParamName, SampledValue)
44         Выходит из ближайшего цикла или switch — break;
46       Ветка EPopulationSamplerType::OPTION
48         Объявляет — const FOptionSampler& IntParamSampler = IntSamplers[SamplerIndex.SamplerIndex];
49         Если (IntParamSampler.IsValidSampler())
51           Объявляет — const FString& OptionName = IntParamSampler.GetOptionName(IntParamSampler.Sample(Rand));
52           Если (Instance->ContainsIntParameter(ParamName))
54             Если (!CustomizableObject->IsParameterMultidimensional(ParamName))
56               Вызывает Instance->SetIntParameterSelectedOption(ParamName, OptionName)
58             Иначе
64         Выходит из ближайшего цикла или switch — break;
66       Ветка EPopulationSamplerType::UNIFORM_FLOAT
68         Объявляет — const float SampledValue = UniformFloatSamplers[SamplerIndex.SamplerIndex].Sample(Rand);
69         Если (Instance->ContainsFloatParameter(ParamName))
71           Если (!CustomizableObject->IsParameterMultidimensional(ParamName))
73             Вызывает Instance->SetFloatParameterSelectedOption(ParamName, SampledValue)
75           Иначе
80         Выходит из ближайшего цикла или switch — break;
82       Ветка EPopulationSamplerType::CURVE
84         Объявляет — const float SampledValue = CurveSamplers[SamplerIndex.SamplerIndex].Sample(Rand);
85         Если (Instance->ContainsFloatParameter(ParamName))
87           Вызывает Instance->SetFloatParameterSelectedOption(ParamName, SampledValue)
89         Выходит из ближайшего цикла или switch — break;
91       Ветка EPopulationSamplerType::RANGE
93         Объявляет — const float SampledValue = RangesSamplers[SamplerIndex.SamplerIndex].Sample(Rand);
94         Если (Instance->ContainsFloatParameter(ParamName))
96           Вызывает Instance->SetFloatParameterSelectedOption(ParamName, SampledValue)
98         Выходит из ближайшего цикла или switch — break;
100       Ветка EPopulationSamplerType::UNIFORM_CURVE_COLOR
102         Объявляет — const FLinearColor SampledValue = UniformColorSamplers[SamplerIndex.SamplerIndex].Sample(Rand);
103         Если (Instance->ContainsVectorParameter(ParamName))
105           Вызывает Instance->SetVectorParameterSelectedOption(ParamName, SampledValue)
107         Выходит из ближайшего цикла или switch — break;
109       Ветка EPopulationSamplerType::CONSTANT_COLOR
111         Если (Instance->ContainsVectorParameter(ParamName))
113           Вызывает Instance->SetVectorParameterSelectedOption(ParamName, ConstantColors[SamplerIndex.SamplerIndex])
115         Выходит из ближайшего цикла или switch — break;
117       Ветка default
119         Выходит из ближайшего цикла или switch — break;
```

<a id="sym-276124"></a>

## operator <<

Plugins/Experimental/MutablePopulation/Source/CustomizableObjectPopulation/Private/MuCOP/CustomizableObjectPopulationGenerator.cpp, строка 126 · function

```
FArchive & operator <<(FArchive & Ar,FCustomizableObjectPopulationClassGenerator & ClassGenerator)
```

Границы Ctags · строки 126–138

```
128 Операция — Ar << ClassGenerator.BoolSamplers
129 Операция — Ar << ClassGenerator.IntSamplers
130 Операция — Ar << ClassGenerator.UniformFloatSamplers
131 Операция — Ar << ClassGenerator.RangesSamplers
132 Операция — Ar << ClassGenerator.CurveSamplers
133 Операция — Ar << ClassGenerator.UniformColorSamplers
134 Операция — Ar << ClassGenerator.ConstantColors
135 Операция — Ar << ClassGenerator.ConstraintSamplers
137 Возвращает Ar
```

<a id="sym-276125"></a>

## operator <<

Plugins/Experimental/MutablePopulation/Source/CustomizableObjectPopulation/Private/MuCOP/CustomizableObjectPopulationGenerator.cpp, строка 140 · function

```
FArchive & operator <<(FArchive & Ar,FCustomizableObjectPopulationGeneratorPrivate & Private)
```

Границы Ctags · строки 140–147

```
142 Операция — Ar << Private.ClassSampler
143 Операция — Ar << Private.bPopulationCompiledForCook
144 Операция — Ar << Private.ClassGenerators
146 Возвращает Ar
```

<a id="sym-276126"></a>

## UCustomizableObjectPopulationGenerator::UCustomizableObjectPopulationGenerator

Plugins/Experimental/MutablePopulation/Source/CustomizableObjectPopulation/Private/MuCOP/CustomizableObjectPopulationGenerator.cpp, строка 149 · function

```
UCustomizableObjectPopulationGenerator::UCustomizableObjectPopulationGenerator()
```

AST · строки 149–152

```
150 Инициализирует — : Private(MakeShareable(new FCustomizableObjectPopulationGeneratorPrivate()))
151 Пустое тело функции.
```

<a id="sym-276127"></a>

## UCustomizableObjectPopulationGenerator::Serialize

Plugins/Experimental/MutablePopulation/Source/CustomizableObjectPopulation/Private/MuCOP/CustomizableObjectPopulationGenerator.cpp, строка 154 · function

```
void UCustomizableObjectPopulationGenerator::Serialize(FArchive & Ar)
```

AST · строки 154–171

```
156 Вызывает Ar.UsingCustomVersion(FCustomizableObjectPopulationCustomVersion::GUID)
159 Если (Ar.CustomVer(FCustomizableObjectPopulationCustomVersion::GUID) < FCustomizableObjectPopulationCustomVersion::BeforeCustomVersionWasAdded)
161   Вызывает check(Private)
162   Операция — Ar << *Private
163   Операция — Ar << PopulationObjects
165 Иначе
167   Вызывает Super::Serialize(Ar)
168   Вызывает check(Private)
169   Операция — Ar << *Private
```

<a id="sym-276128"></a>

## UCustomizableObjectPopulationGenerator::GeneratePopulation

Plugins/Experimental/MutablePopulation/Source/CustomizableObjectPopulation/Private/MuCOP/CustomizableObjectPopulationGenerator.cpp, строка 173 · function

```
int32 UCustomizableObjectPopulationGenerator::GeneratePopulation(TArray<UCustomizableObjectInstance * > & OutInstances,int32 NumInstancesToGenerate) const
```

AST · строки 173–182

```
177 Объявляет — const int32 Seed = FPlatformTime::Cycles();
179 Вызывает Generate(Seed, OutInstances, NumInstancesToGenerate)
181 Возвращает Seed
```

<a id="sym-276129"></a>

## UCustomizableObjectPopulationGenerator::RegeneratePopulation

Plugins/Experimental/MutablePopulation/Source/CustomizableObjectPopulation/Private/MuCOP/CustomizableObjectPopulationGenerator.cpp, строка 184 · function

```
void UCustomizableObjectPopulationGenerator::RegeneratePopulation(int32 Seed,TArray<UCustomizableObjectInstance * > & OutInstances,int32 NumInstancesToGenerate) const
```

Передаёт управление Generate с аргументами Seed, OutInstances, NumInstancesToGenerate. Сам вызов записан как отдельная инструкция.

AST · строки 184–190

```
189 Вызывает Generate(Seed, OutInstances, NumInstancesToGenerate)
```

<a id="sym-276130"></a>

## UCustomizableObjectPopulationGenerator::Init

Plugins/Experimental/MutablePopulation/Source/CustomizableObjectPopulation/Private/MuCOP/CustomizableObjectPopulationGenerator.cpp, строка 193 · function

```
void UCustomizableObjectPopulationGenerator::Init(TArray<UCustomizableObject * > _PopulationObjects,TSharedPtr<FCustomizableObjectPopulationGeneratorPrivate> _Private)
```

AST · строки 193–202

```
195 Вызывает PopulationObjects.Empty()
197 Записывает в PopulationObjects значение _PopulationObjects
198 Записывает в Private значение _Private
199 Если (Private)
200   Записывает в Private->bPopulationCompiledForCook значение true
```

<a id="sym-276131"></a>

## UCustomizableObjectPopulationGenerator::IsCompiledForCook

Plugins/Experimental/MutablePopulation/Source/CustomizableObjectPopulation/Private/MuCOP/CustomizableObjectPopulationGenerator.cpp, строка 204 · function

```
bool UCustomizableObjectPopulationGenerator::IsCompiledForCook() const
```

AST · строки 204–207

```
206 Возвращает Private.IsValid() && Private->bPopulationCompiledForCook
```

<a id="sym-276132"></a>

## UCustomizableObjectPopulationGenerator::Generate

Plugins/Experimental/MutablePopulation/Source/CustomizableObjectPopulation/Private/MuCOP/CustomizableObjectPopulationGenerator.cpp, строка 210 · function

```
void UCustomizableObjectPopulationGenerator::Generate(int32 Seed,TArray<UCustomizableObjectInstance * > & OutPopulationInstances,int32 N) const
```

AST · строки 210–276

```
215 Вызывает check(Private)
217 Объявляет — const int32 NumClasses = PopulationObjects.Num();
219 Объявляет — TArray<int32> PopulationClassCount;
220 Вызывает PopulationClassCount.Init(0, NumClasses)
222 Объявляет — FRandomStream ClassRand(Seed);
225 Цикл — for (int32 I = 0; I < N; ++I)
227   Объявляет — const int32 ClassIndex = Private->ClassSampler.Sample(ClassRand);
228   Операция — ++PopulationClassCount[ClassIndex]
233 Если (OutPopulationInstances.Num() == 0)
235   Вызывает OutPopulationInstances.SetNum(N)
236   Перебор — for (UCustomizableObjectInstance*& Instance : OutPopulationInstances)
238     Записывает в Instance значение NewObject<UCustomizableObjectInstance>()
243 Объявляет — int InstanceIndex = 0;
246 Цикл — for (int32 I = 0; I < NumClasses; ++I)
248   Объявляет — UCustomizableObject* ClassObject = PopulationObjects[I];
250   Объявляет — const int32 NumClassInstances = PopulationClassCount[I];
251   Цикл — for (int32 C = 0; C < NumClassInstances; ++C)
253     Вызывает OutPopulationInstances[C + InstanceIndex]->SetObject(ClassObject)
256   Обновляет InstanceIndex операцией += с NumClassInstances
259 Объявляет — FRandomStream ParamRand(Seed);
261 Записывает в InstanceIndex значение 0
264 Цикл — for (int32 I = 0; I < NumClasses; ++I)
266   Объявляет — FCustomizableObjectPopulationClassGenerator& ClassGenerator = Private->ClassGenerators[I];
268   Объявляет — const int32 NumClassInstances = PopulationClassCount[I];
269   Цикл — for (int32 C = 0; C < NumClassInstances; ++C)
271     Вызывает ClassGenerator.GenerateParameters(ParamRand, OutPopulationInstances[C + InstanceIndex])
274   Обновляет InstanceIndex операцией += с NumClassInstances
```

<a id="sym-276133"></a>

## FCustomizableObjectPopulationModule::StartupModule

Plugins/Experimental/MutablePopulation/Source/CustomizableObjectPopulation/Private/MuCOP/CustomizableObjectPopulationModule.cpp, строка 31 · function

```
void FCustomizableObjectPopulationModule::StartupModule()
```

AST · строки 31–31

```
31 Пустое тело функции.
```

<a id="sym-276134"></a>

## FCustomizableObjectPopulationModule::ShutdownModule

Plugins/Experimental/MutablePopulation/Source/CustomizableObjectPopulation/Private/MuCOP/CustomizableObjectPopulationModule.cpp, строка 32 · function

```
void FCustomizableObjectPopulationModule::ShutdownModule()
```

AST · строки 32–32

```
32 Пустое тело функции.
```

<a id="sym-276135"></a>

## FCustomizableObjectPopulationModule::GetPluginVersion

Plugins/Experimental/MutablePopulation/Source/CustomizableObjectPopulation/Private/MuCOP/CustomizableObjectPopulationModule.cpp, строка 36 · prototype

```
FString FCustomizableObjectPopulationModule::GetPluginVersion() const
```

[Разбор связанной реализации](symbols-0277.md#sym-276138)

Комментарий исходника

```
ICustomizableObjectPopulationModule interface
```

<a id="sym-276136"></a>

## FCustomizableObjectPopulationModule::RecompilePopulations

Plugins/Experimental/MutablePopulation/Source/CustomizableObjectPopulation/Private/MuCOP/CustomizableObjectPopulationModule.cpp, строка 39 · prototype

```
void FCustomizableObjectPopulationModule::RecompilePopulations(UCustomizableObject * Object)
```

[Разбор связанной реализации](symbols-0277.md#sym-276139)

Комментарий исходника

```
Recompiles all the populations referenced in the Customizabled Object
```

<a id="sym-276137"></a>

## IMPLEMENT_MODULE

Plugins/Experimental/MutablePopulation/Source/CustomizableObjectPopulation/Private/MuCOP/CustomizableObjectPopulationModule.cpp, строка 44 · prototype

```
IMPLEMENT_MODULE(FCustomizableObjectPopulationModule,CustomizableObjectPopulation)
```

[Одноимённые определения макроса](macros.md#macro-656)

<a id="sym-276138"></a>

## FCustomizableObjectPopulationModule::GetPluginVersion

Plugins/Experimental/MutablePopulation/Source/CustomizableObjectPopulation/Private/MuCOP/CustomizableObjectPopulationModule.cpp, строка 49 · function

```
FString FCustomizableObjectPopulationModule::GetPluginVersion() const
```

AST · строки 49–58

```
51 Объявляет — FString Version = "x.x";
52 Объявляет — TSharedPtr<IPlugin> Plugin = IPluginManager::Get().FindPlugin("MutablePopulation");
53 Если (Plugin.IsValid() && Plugin->IsEnabled())
55   Записывает в Version значение Plugin->GetDescriptor().VersionName
57 Возвращает Version
```

<a id="sym-276139"></a>

## FCustomizableObjectPopulationModule::RecompilePopulations

Plugins/Experimental/MutablePopulation/Source/CustomizableObjectPopulation/Private/MuCOP/CustomizableObjectPopulationModule.cpp, строка 60 · function

```
void FCustomizableObjectPopulationModule::RecompilePopulations(UCustomizableObject * Object)
```

AST · строки 60–99

```
62 Если (!Object)
64   Завершает вызов без значения
67 Объявляет — FAssetRegistryModule& AssetRegistryModule = FModuleManager::LoadModuleChecked<FAssetRegistryModule>("AssetRegistry");
70 Объявляет — TArray<FName> COAssetNames;
71 Вызывает AssetRegistryModule.Get().GetReferencers(*Object->GetOuter()->GetPathName(), COAssetNames)
73 Если (COAssetNames.Num())
76   Объявляет — FARFilter COFilter;
77   Вызывает UE_MUTABLE_GET_CLASSPATHS(COFilter).Add(UE_MUTABLE_GET_CLASS_PATHNAME(UCustomizableObjectPopulation::StaticClass()))
79   Перебор — for (const FName AssetName : COAssetNames)
81     Вызывает COFilter.PackageNames.Add(AssetName)
85   Объявляет — TArray<FAssetData> PopulationAssetData;
86   Вызывает AssetRegistryModule.Get().GetAssets(COFilter, PopulationAssetData)
88   Цикл — for (int32 i = 0; i < PopulationAssetData.Num(); ++i)
90     Если (UCustomizableObjectPopulation* Population = Cast<UCustomizableObjectPopulation>(PopulationAssetData[i].GetAsset()))
92       Если (Population->IsValidPopulation())
94         Вызывает Population->CompilePopulation()
```

<a id="sym-276140"></a>

## __anonffdbe9c30111::ComputeCumulativeWeights

Plugins/Experimental/MutablePopulation/Source/CustomizableObjectPopulation/Private/MuCOP/CustomizableObjectPopulationSamplers.cpp, строка 12 · function

```
TArray<int32> __anonffdbe9c30111::ComputeCumulativeWeights(const TArray<int32> & Weights)
```

AST · строки 12–30

```
14 Объявляет — TArray<int32> CumulativeWeights;
16 Объявляет — const int32 NumWeights = Weights.Num();
17 Вызывает CumulativeWeights.SetNum(NumWeights + 1)
19 Записывает в CumulativeWeights[0] значение -1
21 Объявляет — int32 C = 0;
22 Цикл — for (int32 I = 0; I < NumWeights; ++I)
25   Обновляет C операцией += с FMath::Max(Weights[I], 0)
26   Записывает в CumulativeWeights[I + 1] значение C
29 Возвращает CumulativeWeights
```

<a id="sym-276141"></a>

## CustomizableObjectPopulation::FDiscreteImportanceSampler::FDiscreteImportanceSampler

Plugins/Experimental/MutablePopulation/Source/CustomizableObjectPopulation/Private/MuCOP/CustomizableObjectPopulationSamplers.cpp, строка 76 · function

```
CustomizableObjectPopulation::FDiscreteImportanceSampler::FDiscreteImportanceSampler(const TArray<int32> & Weights)
```

AST · строки 76–79

```
77 Инициализирует — : CumulativeWeights(ComputeCumulativeWeights(Weights))
78 Пустое тело функции.
```

<a id="sym-276142"></a>

## CustomizableObjectPopulation::FDiscreteImportanceSampler::Sample

Plugins/Experimental/MutablePopulation/Source/CustomizableObjectPopulation/Private/MuCOP/CustomizableObjectPopulationSamplers.cpp, строка 81 · function

```
int32 CustomizableObjectPopulation::FDiscreteImportanceSampler::Sample(FRandomStream & Rand) const
```

AST · строки 81–92

```
83 Вызывает check(IsValidSampler())
85 Объявляет — const int32 NumOptions = CumulativeWeights.Num() - 1;
86 Объявляет — int32 R = Rand.RandRange(0, CumulativeWeights[NumOptions] - 1);
88 Объявляет — int32 I = NumOptions;
89 Цикл с условием — while (CumulativeWeights[--I] > R)
89   Операция — ;
91 Возвращает I
```

<a id="sym-276143"></a>

## CustomizableObjectPopulation::FDiscreteImportanceSampler::IsValidSampler

Plugins/Experimental/MutablePopulation/Source/CustomizableObjectPopulation/Private/MuCOP/CustomizableObjectPopulationSamplers.cpp, строка 94 · function

```
bool CustomizableObjectPopulation::FDiscreteImportanceSampler::IsValidSampler() const
```

AST · строки 94–97

```
96 Возвращает CumulativeWeights.Num() > 1 && CumulativeWeights.Last() > 0
```

<a id="sym-276144"></a>

## CustomizableObjectPopulation::operator <<

Plugins/Experimental/MutablePopulation/Source/CustomizableObjectPopulation/Private/MuCOP/CustomizableObjectPopulationSamplers.cpp, строка 99 · function

```
FArchive & CustomizableObjectPopulation::operator <<(FArchive & Ar,FDiscreteImportanceSampler & Sampler)
```

Границы Ctags · строки 99–104

```
101 Операция — Ar << Sampler.CumulativeWeights
103 Возвращает Ar
```

<a id="sym-276145"></a>

## CustomizableObjectPopulation::FOptionSampler::FOptionSampler

Plugins/Experimental/MutablePopulation/Source/CustomizableObjectPopulation/Private/MuCOP/CustomizableObjectPopulationSamplers.cpp, строка 108 · function

```
CustomizableObjectPopulation::FOptionSampler::FOptionSampler(const TArray<int32> & OptionWeights,const TArray<FString> & OptionNames)
```

AST · строки 108–112

```
109 Инициализирует — : FDiscreteImportanceSampler(OptionWeights) , OptionNames(OptionNames)
111 Пустое тело функции.
```

<a id="sym-276146"></a>

## CustomizableObjectPopulation::FOptionSampler::GetOptionName

Plugins/Experimental/MutablePopulation/Source/CustomizableObjectPopulation/Private/MuCOP/CustomizableObjectPopulationSamplers.cpp, строка 114 · function

```
const FString & CustomizableObjectPopulation::FOptionSampler::GetOptionName(int32 OptionIndex) const
```

Возвращает результат индексирования OptionNames значением OptionIndex. Проверка допустимости индекса внутри оператора [] зависит от типа OptionNames.

Границы Ctags · строки 114–117

```
116 Возвращает OptionNames[OptionIndex]
```

<a id="sym-276147"></a>

## CustomizableObjectPopulation::operator <<

Plugins/Experimental/MutablePopulation/Source/CustomizableObjectPopulation/Private/MuCOP/CustomizableObjectPopulationSamplers.cpp, строка 119 · function

```
FArchive & CustomizableObjectPopulation::operator <<(FArchive & Ar,FOptionSampler & Sampler)
```

Границы Ctags · строки 119–125

```
121 Операция — Ar << static_cast<FDiscreteImportanceSampler&>(Sampler)
122 Операция — Ar << Sampler.OptionNames
124 Возвращает Ar
```

<a id="sym-276148"></a>

## CustomizableObjectPopulation::FBoolSampler::FBoolSampler

Plugins/Experimental/MutablePopulation/Source/CustomizableObjectPopulation/Private/MuCOP/CustomizableObjectPopulationSamplers.cpp, строка 130 · function

```
CustomizableObjectPopulation::FBoolSampler::FBoolSampler(int32 TrueWeight,int32 FalseWeight)
```

AST · строки 130–134

```
131 Инициализирует — : CumulativeValue(TrueWeight + FalseWeight) , TippingValue(TrueWeight)
133 Пустое тело функции.
```

<a id="sym-276149"></a>

## CustomizableObjectPopulation::FBoolSampler::Sample

Plugins/Experimental/MutablePopulation/Source/CustomizableObjectPopulation/Private/MuCOP/CustomizableObjectPopulationSamplers.cpp, строка 136 · function

```
bool CustomizableObjectPopulation::FBoolSampler::Sample(FRandomStream & Rand) const
```

AST · строки 136–141

```
138 Объявляет — const int32 R = Rand.RandRange(0, CumulativeValue - 1);
140 Возвращает R < TippingValue
```

<a id="sym-276150"></a>

## CustomizableObjectPopulation::FBoolSampler::IsValidSampler

Plugins/Experimental/MutablePopulation/Source/CustomizableObjectPopulation/Private/MuCOP/CustomizableObjectPopulationSamplers.cpp, строка 143 · function

```
bool CustomizableObjectPopulation::FBoolSampler::IsValidSampler() const
```

Результат определяет оператор > для левого операнда CumulativeValue и правого операнда 0.

AST · строки 143–146

```
145 Возвращает CumulativeValue > 0
```

<a id="sym-276151"></a>

## CustomizableObjectPopulation::operator <<

Plugins/Experimental/MutablePopulation/Source/CustomizableObjectPopulation/Private/MuCOP/CustomizableObjectPopulationSamplers.cpp, строка 148 · function

```
FArchive & CustomizableObjectPopulation::operator <<(FArchive & Ar,FBoolSampler & Sampler)
```

Границы Ctags · строки 148–154

```
150 Операция — Ar << Sampler.CumulativeValue
151 Операция — Ar << Sampler.TippingValue
153 Возвращает Ar
```

<a id="sym-276152"></a>

## CustomizableObjectPopulation::FRangesSampler::FRangesSampler

Plugins/Experimental/MutablePopulation/Source/CustomizableObjectPopulation/Private/MuCOP/CustomizableObjectPopulationSamplers.cpp, строка 160 · function

```
CustomizableObjectPopulation::FRangesSampler::FRangesSampler(const TArray<int32> & RangesWeights,const TArray<TTuple<float,float>> & RangesValues)
```

AST · строки 160–164

```
161 Инициализирует — : DiscreteSampler(RangesWeights) , RangeValues(RangesValues)
163 Пустое тело функции.
```

<a id="sym-276153"></a>

## CustomizableObjectPopulation::FRangesSampler::Sample

Plugins/Experimental/MutablePopulation/Source/CustomizableObjectPopulation/Private/MuCOP/CustomizableObjectPopulationSamplers.cpp, строка 166 · function

```
float CustomizableObjectPopulation::FRangesSampler::Sample(FRandomStream & Rand) const
```

AST · строки 166–173

```
168 Вызывает check(IsValidSampler())
170 Объявляет — int32 I = DiscreteSampler.Sample(Rand);
172 Возвращает Rand.FRandRange(RangeValues[I].Get<0>(), RangeValues[I].Get<1>())
```

<a id="sym-276154"></a>

## CustomizableObjectPopulation::FRangesSampler::IsValidSampler

Plugins/Experimental/MutablePopulation/Source/CustomizableObjectPopulation/Private/MuCOP/CustomizableObjectPopulationSamplers.cpp, строка 175 · function

```
bool CustomizableObjectPopulation::FRangesSampler::IsValidSampler() const
```

Возвращает результат DiscreteSampler.IsValidSampler без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 175–178

```
177 Возвращает DiscreteSampler.IsValidSampler()
```

<a id="sym-276155"></a>

## CustomizableObjectPopulation::operator <<

Plugins/Experimental/MutablePopulation/Source/CustomizableObjectPopulation/Private/MuCOP/CustomizableObjectPopulationSamplers.cpp, строка 180 · function

```
FArchive & CustomizableObjectPopulation::operator <<(FArchive & Ar,FRangesSampler & Sampler)
```

Границы Ctags · строки 180–186

```
182 Операция — Ar << Sampler.DiscreteSampler
183 Операция — Ar << Sampler.RangeValues
185 Возвращает Ar
```

<a id="sym-276156"></a>

## CustomizableObjectPopulation::FFloatUniformSampler::FFloatUniformSampler

Plugins/Experimental/MutablePopulation/Source/CustomizableObjectPopulation/Private/MuCOP/CustomizableObjectPopulationSamplers.cpp, строка 192 · function

```
CustomizableObjectPopulation::FFloatUniformSampler::FFloatUniformSampler(const float InMin,const float InMax)
```

AST · строки 192–195

```
193 Инициализирует — : MinValue(InMin), MaxValue(InMax)
194 Пустое тело функции.
```

<a id="sym-276157"></a>

## CustomizableObjectPopulation::FFloatUniformSampler::Sample

Plugins/Experimental/MutablePopulation/Source/CustomizableObjectPopulation/Private/MuCOP/CustomizableObjectPopulationSamplers.cpp, строка 197 · function

```
float CustomizableObjectPopulation::FFloatUniformSampler::Sample(FRandomStream & Rand) const
```

Возвращает результат Rand.FRandRange с аргументами MinValue, MaxValue. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 197–200

```
199 Возвращает Rand.FRandRange(MinValue, MaxValue)
```

<a id="sym-276158"></a>

## CustomizableObjectPopulation::FFloatUniformSampler::IsValidSampler

Plugins/Experimental/MutablePopulation/Source/CustomizableObjectPopulation/Private/MuCOP/CustomizableObjectPopulationSamplers.cpp, строка 202 · function

```
bool CustomizableObjectPopulation::FFloatUniformSampler::IsValidSampler() const
```

Результат определяет оператор < для левого операнда MinValue и правого операнда MaxValue.

AST · строки 202–205

```
204 Возвращает MinValue < MaxValue
```

<a id="sym-276159"></a>

## CustomizableObjectPopulation::operator <<

Plugins/Experimental/MutablePopulation/Source/CustomizableObjectPopulation/Private/MuCOP/CustomizableObjectPopulationSamplers.cpp, строка 207 · function

```
FArchive & CustomizableObjectPopulation::operator <<(FArchive & Ar,FFloatUniformSampler & Sampler)
```

Границы Ctags · строки 207–213

```
209 Операция — Ar << Sampler.MinValue
210 Операция — Ar << Sampler.MaxValue
212 Возвращает Ar
```

<a id="sym-276160"></a>

## CustomizableObjectPopulation::FCurveSampler::FCurveSampler

Plugins/Experimental/MutablePopulation/Source/CustomizableObjectPopulation/Private/MuCOP/CustomizableObjectPopulationSamplers.cpp, строка 218 · function

```
CustomizableObjectPopulation::FCurveSampler::FCurveSampler(const FRichCurve & InCurve,const int32 NumBins)
```

AST · строки 218–265

```
220 Вызывает InCurve.CompressCurve(Curve)
222 Объявляет — float MaxT;
223 Вызывает InCurve.GetTimeRange(MinT, MaxT)
225 Записывает в BinWidth значение (MaxT - MinT) / float(NumBins)
227 Объявляет — const float AreaSampleWidth = BinWidth / float(BinAreaSampleResolution);
229 Вызывает CumulativeBinWeights.SetNum(NumBins + 1)
230 Вызывает BinMaxHeights.SetNum(NumBins)
232 Записывает в CumulativeBinWeights[0] значение -SMALL_NUMBER
234 Объявляет — float AbsoluteMax = 0.0f;
236 Объявляет — float W = 0.0f;
237 Цикл — for (int32 B = 0; B < NumBins; ++B)
239   Объявляет — float T = MinT + BinWidth * float(B);
242   Объявляет — float MaxHeight = 0.0f;
243   Объявляет — float Default = 0.0f;
244   Цикл — for (int32 A = 0; A < BinAreaSampleResolution; ++A)
246     Объявляет — const float S = FMath::Max(Curve.Eval(T + AreaSampleWidth * 0.5f), 0.0f);
247     Если (S > MaxHeight)
249       Записывает в MaxHeight значение S
250       Записывает в Default значение T + AreaSampleWidth * 0.5f
252     Обновляет W операцией += с AreaSampleWidth * S
254     Обновляет T операцией += с AreaSampleWidth
257   Записывает в CumulativeBinWeights[B + 1] значение W
258   Записывает в BinMaxHeights[B] значение MaxHeight
259   Если (MaxHeight > AbsoluteMax)
261     Записывает в AbsoluteMax значение MaxHeight
262     Записывает в MaxDefault значение Default
```

<a id="sym-276161"></a>

## CustomizableObjectPopulation::FCurveSampler::Sample

Plugins/Experimental/MutablePopulation/Source/CustomizableObjectPopulation/Private/MuCOP/CustomizableObjectPopulationSamplers.cpp, строка 268 · function

```
float CustomizableObjectPopulation::FCurveSampler::Sample(FRandomStream & Rand) const
```

AST · строки 268–306

```
270 Вызывает check(IsValidSampler())
272 Объявляет — const int32 NumBins = CumulativeBinWeights.Num() - 1;
274 Объявляет — const float CumulativeWeight = CumulativeBinWeights[NumBins];
275 Объявляет — float R = Rand.FRandRange(0.0f, CumulativeWeight);
280 Объявляет — int32 I = NumBins;
281 Цикл с условием — while (CumulativeBinWeights[--I] > R)
281   Операция — ;
284 Объявляет — const float BinArea = I == 0 ? CumulativeBinWeights[I] : CumulativeBinWeights[I] - CumulativeBinWeights[I - 1];
285 Если (BinArea > 0.0001f)
287   Объявляет — const float BinMin = float(I) * BinWidth + MinT;
288   Объявляет — const float BinMax = BinMin + BinWidth;
289   Объявляет — const float BinHeight = BinMaxHeights[I];
291   Цикл — for (int tries = 0; tries < 1 << 16; tries++)
293     Объявляет — const float S = Rand.FRandRange(BinMin, BinMax);
294     Объявляет — const float T = Rand.FRand() * BinHeight;
296     Объявляет — const float V = Curve.Eval(S);
297     Если (V > T)
299       Возвращает S
305 Возвращает MaxDefault
```

<a id="sym-276162"></a>

## CustomizableObjectPopulation::FCurveSampler::IsValidSampler

Plugins/Experimental/MutablePopulation/Source/CustomizableObjectPopulation/Private/MuCOP/CustomizableObjectPopulationSamplers.cpp, строка 309 · function

```
bool CustomizableObjectPopulation::FCurveSampler::IsValidSampler() const
```

AST · строки 309–312

```
311 Возвращает CumulativeBinWeights.Num() > 1 && CumulativeBinWeights.Last() > 0.0f
```

<a id="sym-276163"></a>

## CustomizableObjectPopulation::operator <<

Plugins/Experimental/MutablePopulation/Source/CustomizableObjectPopulation/Private/MuCOP/CustomizableObjectPopulationSamplers.cpp, строка 314 · function

```
FArchive & CustomizableObjectPopulation::operator <<(FArchive & Ar,FCurveSampler & Sampler)
```

Границы Ctags · строки 314–324

```
316 Операция — Ar << Sampler.BinWidth
317 Операция — Ar << Sampler.MinT
318 Операция — Ar << Sampler.MaxDefault
319 Операция — Ar << Sampler.BinMaxHeights
320 Операция — Ar << Sampler.CumulativeBinWeights
321 Операция — Ar << Sampler.Curve
323 Возвращает Ar
```

<a id="sym-276164"></a>

## CustomizableObjectPopulation::FColorCurveUniformSampler::FColorCurveUniformSampler

Plugins/Experimental/MutablePopulation/Source/CustomizableObjectPopulation/Private/MuCOP/CustomizableObjectPopulationSamplers.cpp, строка 330 · function

```
CustomizableObjectPopulation::FColorCurveUniformSampler::FColorCurveUniformSampler(UCurveLinearColor & InCurve,const float InMin,const float InMax)
```

AST · строки 330–337

```
331 Инициализирует — : MinValue(InMin), MaxValue(InMax)
333 Цикл — for (uint8 i = 0; i < 4; ++i)
335   Вызывает InCurve.FloatCurves[i].CompressCurve(ColorCurves[i])
```

<a id="sym-276165"></a>

## CustomizableObjectPopulation::FColorCurveUniformSampler::Sample

Plugins/Experimental/MutablePopulation/Source/CustomizableObjectPopulation/Private/MuCOP/CustomizableObjectPopulationSamplers.cpp, строка 339 · function

```
FLinearColor CustomizableObjectPopulation::FColorCurveUniformSampler::Sample(FRandomStream & Rand) const
```

AST · строки 339–343

```
341 Объявляет — const float randomPoint = Rand.FRandRange(MinValue, MaxValue);
342 Возвращает FLinearColor(ColorCurves[0].Eval(randomPoint), ColorCurves[1].Eval(randomPoint), ColorCurves[2].Eval(randomPoint), ColorCurves[3].Eval(randomPoint))
```

<a id="sym-276166"></a>

## CustomizableObjectPopulation::FColorCurveUniformSampler::IsValidSampler

Plugins/Experimental/MutablePopulation/Source/CustomizableObjectPopulation/Private/MuCOP/CustomizableObjectPopulationSamplers.cpp, строка 345 · function

```
bool CustomizableObjectPopulation::FColorCurveUniformSampler::IsValidSampler() const
```

Результат определяет оператор < для левого операнда MinValue и правого операнда MaxValue.

AST · строки 345–348

```
347 Возвращает MinValue < MaxValue
```

<a id="sym-276167"></a>

## CustomizableObjectPopulation::operator <<

Plugins/Experimental/MutablePopulation/Source/CustomizableObjectPopulation/Private/MuCOP/CustomizableObjectPopulationSamplers.cpp, строка 350 · function

```
FArchive & CustomizableObjectPopulation::operator <<(FArchive & Ar,FColorCurveUniformSampler & Sampler)
```

Границы Ctags · строки 350–360

```
352 Операция — Ar << Sampler.MinValue
353 Операция — Ar << Sampler.MaxValue
354 Операция — Ar << Sampler.ColorCurves[0]
355 Операция — Ar << Sampler.ColorCurves[1]
356 Операция — Ar << Sampler.ColorCurves[2]
357 Операция — Ar << Sampler.ColorCurves[3]
359 Возвращает Ar
```

<a id="sym-276168"></a>

## CustomizableObjectPopulation::FPopulationClassSampler::FPopulationClassSampler

Plugins/Experimental/MutablePopulation/Source/CustomizableObjectPopulation/Private/MuCOP/CustomizableObjectPopulationSamplers.cpp, строка 434 · function

```
CustomizableObjectPopulation::FPopulationClassSampler::FPopulationClassSampler(const TArray<int32> & Weights)
```

AST · строки 434–437

```
435 Инициализирует — : FDiscreteImportanceSampler(Weights)
436 Пустое тело функции.
```

<a id="sym-276169"></a>

## CustomizableObjectPopulation::operator <<

Plugins/Experimental/MutablePopulation/Source/CustomizableObjectPopulation/Private/MuCOP/CustomizableObjectPopulationSamplers.cpp, строка 439 · function

```
FArchive & CustomizableObjectPopulation::operator <<(FArchive & Ar,FPopulationClassSampler & Sampler)
```

Границы Ctags · строки 439–444

```
441 Операция — Ar << static_cast<FDiscreteImportanceSampler&>(Sampler)
443 Возвращает Ar
```

<a id="sym-276170"></a>

## CustomizableObjectPopulation::operator <<

Plugins/Experimental/MutablePopulation/Source/CustomizableObjectPopulation/Private/MuCOP/CustomizableObjectPopulationSamplers.cpp, строка 446 · function

```
FArchive & CustomizableObjectPopulation::operator <<(FArchive & Ar,FConstraintIndex & SamplerIndexes)
```

Границы Ctags · строки 446–452

```
448 Операция — Ar << SamplerIndexes.SamplerIndex
449 Операция — Ar << SamplerIndexes.SamplerType
451 Возвращает Ar
```

<a id="sym-276171"></a>

## CustomizableObjectPopulation::FConstraintSampler::FConstraintSampler

Plugins/Experimental/MutablePopulation/Source/CustomizableObjectPopulation/Private/MuCOP/CustomizableObjectPopulationSamplers.cpp, строка 454 · function

```
CustomizableObjectPopulation::FConstraintSampler::FConstraintSampler(const TArray<int32> & OptionWeights,const FString & ParameterName,const TArray<FConstraintIndex> & Samplers)
```

AST · строки 454–459

```
455 Инициализирует — : FDiscreteImportanceSampler(OptionWeights) , ParameterName(ParameterName) , Samplers(Samplers)
458 Пустое тело функции.
```

<a id="sym-276172"></a>

## CustomizableObjectPopulation::FConstraintSampler::GetSamplerID

Plugins/Experimental/MutablePopulation/Source/CustomizableObjectPopulation/Private/MuCOP/CustomizableObjectPopulationSamplers.cpp, строка 461 · function

```
const FConstraintIndex & CustomizableObjectPopulation::FConstraintSampler::GetSamplerID(int32 SamplerIndex) const
```

Возвращает результат индексирования Samplers значением SamplerIndex. Проверка допустимости индекса внутри оператора [] зависит от типа Samplers.

Границы Ctags · строки 461–464

```
463 Возвращает Samplers[SamplerIndex]
```

<a id="sym-276173"></a>

## CustomizableObjectPopulation::operator <<

Plugins/Experimental/MutablePopulation/Source/CustomizableObjectPopulation/Private/MuCOP/CustomizableObjectPopulationSamplers.cpp, строка 466 · function

```
FArchive & CustomizableObjectPopulation::operator <<(FArchive & Ar,FConstraintSampler & Sampler)
```

Границы Ctags · строки 466–473

```
468 Операция — Ar << static_cast<FDiscreteImportanceSampler&>(Sampler)
469 Операция — Ar << Sampler.ParameterName
470 Операция — Ar << Sampler.Samplers
472 Возвращает Ar
```

<a id="sym-276174"></a>

## FClassWeightPair::FClassWeightPair

Plugins/Experimental/MutablePopulation/Source/CustomizableObjectPopulation/Public/MuCOP/CustomizableObjectPopulation.h, строка 22 · function

```
GENERATED_USTRUCT_BODY () FClassWeightPair::FClassWeightPair()
```

AST · строки 22–24

```
22 Инициализирует — : ClassWeight(1)
24 Пустое тело функции.
```

<a id="sym-276175"></a>

## operator <<

Plugins/Experimental/MutablePopulation/Source/CustomizableObjectPopulation/Public/MuCOP/CustomizableObjectPopulation.h, строка 33 · function

```
FArchive & operator <<(FArchive & Ar,FClassWeightPair & ClassWeights)
```

Границы Ctags · строки 33–39

```
35 Операция — Ar << ClassWeights.Class
36 Операция — Ar << ClassWeights.ClassWeight
38 Возвращает Ar
```

<a id="sym-276176"></a>

## UCustomizableObjectPopulation::UCustomizableObjectPopulation

Plugins/Experimental/MutablePopulation/Source/CustomizableObjectPopulation/Public/MuCOP/CustomizableObjectPopulation.h, строка 49 · prototype

```
UCustomizableObjectPopulation::UCustomizableObjectPopulation()
```

[Разбор связанной реализации](symbols-0277.md#sym-276093)

<a id="sym-276177"></a>

## UCustomizableObjectPopulation::GeneratePopulation

Plugins/Experimental/MutablePopulation/Source/CustomizableObjectPopulation/Public/MuCOP/CustomizableObjectPopulation.h, строка 63 · prototype

```
int32 UCustomizableObjectPopulation::GeneratePopulation(TArray<UCustomizableObjectInstance * > & OutInstances,int32 NumInstancesToGenerate=1) const
```

[Разбор связанной реализации](symbols-0277.md#sym-276094)

Комментарий исходника

```
Create a number of instances of the target population.
@return the seed that was used to create instances in this call of the GeneratePopulation. Returns -1 if there in an error with the population asset.
```

<a id="sym-276178"></a>

## UCustomizableObjectPopulation::RegeneratePopulation

Plugins/Experimental/MutablePopulation/Source/CustomizableObjectPopulation/Public/MuCOP/CustomizableObjectPopulation.h, строка 69 · prototype

```
bool UCustomizableObjectPopulation::RegeneratePopulation(int32 Seed,TArray<UCustomizableObjectInstance * > & OutInstances,int32 NumInstancesToGenerate=1) const
```

[Разбор связанной реализации](symbols-0277.md#sym-276095)

Комментарий исходника

```
Update the instances in the array with new parameter values for the target population.
@return false if there was an error with the population asset.
```

<a id="sym-276179"></a>

## UCustomizableObjectPopulation::IsValidPopulation

Plugins/Experimental/MutablePopulation/Source/CustomizableObjectPopulation/Public/MuCOP/CustomizableObjectPopulation.h, строка 72 · prototype

```
bool UCustomizableObjectPopulation::IsValidPopulation() const
```

[Разбор связанной реализации](symbols-0277.md#sym-276096)

Комментарий исходника

```
Allows the compilation of this population only if all its classes exist
```

<a id="sym-276180"></a>

## UCustomizableObjectPopulation::HasGenerator

Plugins/Experimental/MutablePopulation/Source/CustomizableObjectPopulation/Public/MuCOP/CustomizableObjectPopulation.h, строка 74 · prototype

```
bool UCustomizableObjectPopulation::HasGenerator() const
```

[Разбор связанной реализации](symbols-0277.md#sym-276097)

<a id="sym-276181"></a>

## UCustomizableObjectPopulation::BeginCacheForCookedPlatformData

Plugins/Experimental/MutablePopulation/Source/CustomizableObjectPopulation/Public/MuCOP/CustomizableObjectPopulation.h, строка 78 · prototype

```
void UCustomizableObjectPopulation::BeginCacheForCookedPlatformData(const ITargetPlatform * TargetPlatform)
```

[Разбор связанной реализации](symbols-0277.md#sym-276100)

<a id="sym-276182"></a>

## UCustomizableObjectPopulation::IsCachedCookedPlatformDataLoaded

Plugins/Experimental/MutablePopulation/Source/CustomizableObjectPopulation/Public/MuCOP/CustomizableObjectPopulation.h, строка 79 · prototype

```
bool UCustomizableObjectPopulation::IsCachedCookedPlatformDataLoaded(const ITargetPlatform * TargetPlatform)
```

[Разбор связанной реализации](symbols-0277.md#sym-276101)

<a id="sym-276183"></a>

## UCustomizableObjectPopulation::CompilePopulation

Plugins/Experimental/MutablePopulation/Source/CustomizableObjectPopulation/Public/MuCOP/CustomizableObjectPopulation.h, строка 81 · prototype

```
void UCustomizableObjectPopulation::CompilePopulation(UCustomizableObjectPopulationGenerator * NewGenerator=nullptr)
```

[Разбор связанной реализации](symbols-0277.md#sym-276099)

<a id="sym-276184"></a>

## UCustomizableObjectPopulation::CompilePopulationInternal

Plugins/Experimental/MutablePopulation/Source/CustomizableObjectPopulation/Public/MuCOP/CustomizableObjectPopulation.h, строка 85 · prototype

```
void UCustomizableObjectPopulation::CompilePopulationInternal(UCustomizableObjectPopulation * Population)
```

[Разбор связанной реализации](symbols-0277.md#sym-276102)

<a id="sym-276185"></a>

## FPopulationClassParameterOptions::GENERATED_USTRUCT_BODY

Plugins/Experimental/MutablePopulation/Source/CustomizableObjectPopulation/Public/MuCOP/CustomizableObjectPopulationClass.h, строка 15 · prototype

```
FPopulationClassParameterOptions::GENERATED_USTRUCT_BODY()
```

[Одноимённые определения макроса](macros.md#macro-576)

<a id="sym-276186"></a>

## FPopulationClassParameter::GENERATED_USTRUCT_BODY

Plugins/Experimental/MutablePopulation/Source/CustomizableObjectPopulation/Public/MuCOP/CustomizableObjectPopulationClass.h, строка 27 · prototype

```
FPopulationClassParameter::GENERATED_USTRUCT_BODY()
```

[Одноимённые определения макроса](macros.md#macro-576)

<a id="sym-276187"></a>

## UCustomizableObjectPopulationClass::Serialize

Plugins/Experimental/MutablePopulation/Source/CustomizableObjectPopulation/Public/MuCOP/CustomizableObjectPopulationClass.h, строка 45 · prototype

```
void UCustomizableObjectPopulationClass::Serialize(FArchive & Ar)
```

[Разбор связанной реализации](symbols-0277.md#sym-276122)

<a id="sym-276188"></a>

## CustomizableObjectPopulation::FCustomizableObjectPopulationCustomVersion::FCustomizableObjectPopulationCustomVersion

Plugins/Experimental/MutablePopulation/Source/CustomizableObjectPopulation/Public/MuCOP/CustomizableObjectPopulationCustomVersion.h, строка 28 · function

```
CustomizableObjectPopulation::FCustomizableObjectPopulationCustomVersion::FCustomizableObjectPopulationCustomVersion()
```

AST · строки 28–28

```
28 Пустое тело функции.
```

<a id="sym-276189"></a>

## UCustomizableObjectPopulationGenerator::UCustomizableObjectPopulationGenerator

Plugins/Experimental/MutablePopulation/Source/CustomizableObjectPopulation/Public/MuCOP/CustomizableObjectPopulationGenerator.h, строка 68 · prototype

```
UCustomizableObjectPopulationGenerator::UCustomizableObjectPopulationGenerator()
```

[Разбор связанной реализации](symbols-0277.md#sym-276126)

<a id="sym-276190"></a>

## UCustomizableObjectPopulationGenerator::GeneratePopulation

Plugins/Experimental/MutablePopulation/Source/CustomizableObjectPopulation/Public/MuCOP/CustomizableObjectPopulationGenerator.h, строка 70 · prototype

```
int32 UCustomizableObjectPopulationGenerator::GeneratePopulation(TArray<UCustomizableObjectInstance * > & OutInstances,int32 NumInstancesToGenerate=1) const
```

[Разбор связанной реализации](symbols-0277.md#sym-276128)

<a id="sym-276191"></a>

## UCustomizableObjectPopulationGenerator::RegeneratePopulation

Plugins/Experimental/MutablePopulation/Source/CustomizableObjectPopulation/Public/MuCOP/CustomizableObjectPopulationGenerator.h, строка 72 · prototype

```
void UCustomizableObjectPopulationGenerator::RegeneratePopulation(int32 Seed,TArray<UCustomizableObjectInstance * > & OutInstances,int32 NumInstancesToGenerate=1) const
```

[Разбор связанной реализации](symbols-0277.md#sym-276129)

<a id="sym-276192"></a>

## UCustomizableObjectPopulationGenerator::Serialize

Plugins/Experimental/MutablePopulation/Source/CustomizableObjectPopulation/Public/MuCOP/CustomizableObjectPopulationGenerator.h, строка 74 · prototype

```
void UCustomizableObjectPopulationGenerator::Serialize(FArchive & Ar)
```

[Разбор связанной реализации](symbols-0277.md#sym-276127)

<a id="sym-276193"></a>

## UCustomizableObjectPopulationGenerator::Init

Plugins/Experimental/MutablePopulation/Source/CustomizableObjectPopulation/Public/MuCOP/CustomizableObjectPopulationGenerator.h, строка 77 · prototype

```
void UCustomizableObjectPopulationGenerator::Init(TArray<UCustomizableObject * > _PopulationObjects,TSharedPtr<FCustomizableObjectPopulationGeneratorPrivate> _Private)
```

[Разбор связанной реализации](symbols-0277.md#sym-276130)

<a id="sym-276194"></a>

## UCustomizableObjectPopulationGenerator::IsCompiledForCook

Plugins/Experimental/MutablePopulation/Source/CustomizableObjectPopulation/Public/MuCOP/CustomizableObjectPopulationGenerator.h, строка 79 · prototype

```
bool UCustomizableObjectPopulationGenerator::IsCompiledForCook() const
```

[Разбор связанной реализации](symbols-0277.md#sym-276131)

<a id="sym-276195"></a>

## UCustomizableObjectPopulationGenerator::Generate

Plugins/Experimental/MutablePopulation/Source/CustomizableObjectPopulation/Public/MuCOP/CustomizableObjectPopulationGenerator.h, строка 89 · prototype

```
void UCustomizableObjectPopulationGenerator::Generate(int32 Seed,TArray<UCustomizableObjectInstance * > & OutPopulationInstances,int32 N) const
```

[Разбор связанной реализации](symbols-0277.md#sym-276132)

<a id="sym-276196"></a>

## FCustomizableObjectPopulationClassGenerator::GenerateParameters

Plugins/Experimental/MutablePopulation/Source/CustomizableObjectPopulation/Public/MuCOP/CustomizableObjectPopulationGeneratorPrivate.h, строка 32 · prototype

```
void FCustomizableObjectPopulationClassGenerator::GenerateParameters(FRandomStream & Rand,UCustomizableObjectInstance * Instance)
```

[Разбор связанной реализации](symbols-0277.md#sym-276123)

<a id="sym-276197"></a>

## CustomizableObjectPopulation::FDiscreteImportanceSampler::FDiscreteImportanceSampler

Plugins/Experimental/MutablePopulation/Source/CustomizableObjectPopulation/Public/MuCOP/CustomizableObjectPopulationSamplers.h, строка 19 · prototype

```
CustomizableObjectPopulation::FDiscreteImportanceSampler::FDiscreteImportanceSampler(const TArray<int32> & Weights)
```

[Разбор связанной реализации](symbols-0277.md#sym-276141)

<a id="sym-276198"></a>

## CustomizableObjectPopulation::FDiscreteImportanceSampler::FDiscreteImportanceSampler

Plugins/Experimental/MutablePopulation/Source/CustomizableObjectPopulation/Public/MuCOP/CustomizableObjectPopulationSamplers.h, строка 20 · prototype

```
CustomizableObjectPopulation::FDiscreteImportanceSampler::FDiscreteImportanceSampler()
```

Явное объявление · строки 20–20

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-276199"></a>

## CustomizableObjectPopulation::FDiscreteImportanceSampler::FDiscreteImportanceSampler

Plugins/Experimental/MutablePopulation/Source/CustomizableObjectPopulation/Public/MuCOP/CustomizableObjectPopulationSamplers.h, строка 21 · prototype

```
CustomizableObjectPopulation::FDiscreteImportanceSampler::FDiscreteImportanceSampler(FDiscreteImportanceSampler &&)
```

Явное объявление · строки 21–21

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-276200"></a>

## CustomizableObjectPopulation::FDiscreteImportanceSampler::operator =

Plugins/Experimental/MutablePopulation/Source/CustomizableObjectPopulation/Public/MuCOP/CustomizableObjectPopulationSamplers.h, строка 22 · prototype

```
FDiscreteImportanceSampler & CustomizableObjectPopulation::FDiscreteImportanceSampler::operator =(const FDiscreteImportanceSampler &)
```

Явное объявление · строки 22–22

```
Оператор задан по умолчанию. Компилятор формирует соответствующую специальную операцию для полей и базовых классов по правилам C++.
```

<a id="sym-276201"></a>

## CustomizableObjectPopulation::FDiscreteImportanceSampler::Sample

Plugins/Experimental/MutablePopulation/Source/CustomizableObjectPopulation/Public/MuCOP/CustomizableObjectPopulationSamplers.h, строка 24 · prototype

```
int32 CustomizableObjectPopulation::FDiscreteImportanceSampler::Sample(FRandomStream & Rand) const
```

[Разбор связанной реализации](symbols-0277.md#sym-276142)

<a id="sym-276202"></a>

## CustomizableObjectPopulation::FDiscreteImportanceSampler::IsValidSampler

Plugins/Experimental/MutablePopulation/Source/CustomizableObjectPopulation/Public/MuCOP/CustomizableObjectPopulationSamplers.h, строка 25 · prototype

```
bool CustomizableObjectPopulation::FDiscreteImportanceSampler::IsValidSampler() const
```

[Разбор связанной реализации](symbols-0277.md#sym-276143)

<a id="sym-276203"></a>

## CustomizableObjectPopulation::FOptionSampler::FOptionSampler

Plugins/Experimental/MutablePopulation/Source/CustomizableObjectPopulation/Public/MuCOP/CustomizableObjectPopulationSamplers.h, строка 35 · prototype

```
CustomizableObjectPopulation::FOptionSampler::FOptionSampler(const TArray<int32> & OptionWeights,const TArray<FString> & OptionNames)
```

[Разбор связанной реализации](symbols-0277.md#sym-276145)

<a id="sym-276204"></a>

## CustomizableObjectPopulation::FOptionSampler::FOptionSampler

Plugins/Experimental/MutablePopulation/Source/CustomizableObjectPopulation/Public/MuCOP/CustomizableObjectPopulationSamplers.h, строка 36 · prototype

```
CustomizableObjectPopulation::FOptionSampler::FOptionSampler()
```

Явное объявление · строки 36–36

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-276205"></a>

## CustomizableObjectPopulation::FOptionSampler::FOptionSampler

Plugins/Experimental/MutablePopulation/Source/CustomizableObjectPopulation/Public/MuCOP/CustomizableObjectPopulationSamplers.h, строка 37 · prototype

```
CustomizableObjectPopulation::FOptionSampler::FOptionSampler(FOptionSampler &&)
```

Явное объявление · строки 37–37

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-276206"></a>

## CustomizableObjectPopulation::FOptionSampler::GetOptionName

Plugins/Experimental/MutablePopulation/Source/CustomizableObjectPopulation/Public/MuCOP/CustomizableObjectPopulationSamplers.h, строка 39 · prototype

```
const FString & CustomizableObjectPopulation::FOptionSampler::GetOptionName(int32 OptionIndex) const
```

[Разбор связанной реализации](symbols-0277.md#sym-276146)

<a id="sym-276207"></a>

## CustomizableObjectPopulation::FBoolSampler::FBoolSampler

Plugins/Experimental/MutablePopulation/Source/CustomizableObjectPopulation/Public/MuCOP/CustomizableObjectPopulationSamplers.h, строка 50 · prototype

```
CustomizableObjectPopulation::FBoolSampler::FBoolSampler(int32 TrueWeight=1,int32 FalseWeight=1)
```

[Разбор связанной реализации](symbols-0277.md#sym-276148)

<a id="sym-276208"></a>

## CustomizableObjectPopulation::FBoolSampler::FBoolSampler

Plugins/Experimental/MutablePopulation/Source/CustomizableObjectPopulation/Public/MuCOP/CustomizableObjectPopulationSamplers.h, строка 51 · prototype

```
CustomizableObjectPopulation::FBoolSampler::FBoolSampler(FBoolSampler &&)
```

Явное объявление · строки 51–51

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-276209"></a>

## CustomizableObjectPopulation::FBoolSampler::Sample

Plugins/Experimental/MutablePopulation/Source/CustomizableObjectPopulation/Public/MuCOP/CustomizableObjectPopulationSamplers.h, строка 53 · prototype

```
bool CustomizableObjectPopulation::FBoolSampler::Sample(FRandomStream & Rand) const
```

[Разбор связанной реализации](symbols-0277.md#sym-276149)

<a id="sym-276210"></a>

## CustomizableObjectPopulation::FBoolSampler::IsValidSampler

Plugins/Experimental/MutablePopulation/Source/CustomizableObjectPopulation/Public/MuCOP/CustomizableObjectPopulationSamplers.h, строка 54 · prototype

```
bool CustomizableObjectPopulation::FBoolSampler::IsValidSampler() const
```

[Разбор связанной реализации](symbols-0277.md#sym-276150)

<a id="sym-276211"></a>

## CustomizableObjectPopulation::FRangesSampler::FRangesSampler

Plugins/Experimental/MutablePopulation/Source/CustomizableObjectPopulation/Public/MuCOP/CustomizableObjectPopulationSamplers.h, строка 65 · prototype

```
CustomizableObjectPopulation::FRangesSampler::FRangesSampler(const TArray<int32> & RangesWeights,const TArray<TTuple<float,float>> & RangesValues)
```

[Разбор связанной реализации](symbols-0277.md#sym-276152)

<a id="sym-276212"></a>

## CustomizableObjectPopulation::FRangesSampler::FRangesSampler

Plugins/Experimental/MutablePopulation/Source/CustomizableObjectPopulation/Public/MuCOP/CustomizableObjectPopulationSamplers.h, строка 66 · prototype

```
CustomizableObjectPopulation::FRangesSampler::FRangesSampler()
```

Явное объявление · строки 66–66

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-276213"></a>

## CustomizableObjectPopulation::FRangesSampler::FRangesSampler

Plugins/Experimental/MutablePopulation/Source/CustomizableObjectPopulation/Public/MuCOP/CustomizableObjectPopulationSamplers.h, строка 67 · prototype

```
CustomizableObjectPopulation::FRangesSampler::FRangesSampler(FRangesSampler &&)
```

Явное объявление · строки 67–67

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-276214"></a>

## CustomizableObjectPopulation::FRangesSampler::Sample

Plugins/Experimental/MutablePopulation/Source/CustomizableObjectPopulation/Public/MuCOP/CustomizableObjectPopulationSamplers.h, строка 69 · prototype

```
float CustomizableObjectPopulation::FRangesSampler::Sample(FRandomStream & Rand) const
```

[Разбор связанной реализации](symbols-0277.md#sym-276153)

<a id="sym-276215"></a>

## CustomizableObjectPopulation::FRangesSampler::IsValidSampler

Plugins/Experimental/MutablePopulation/Source/CustomizableObjectPopulation/Public/MuCOP/CustomizableObjectPopulationSamplers.h, строка 70 · prototype

```
bool CustomizableObjectPopulation::FRangesSampler::IsValidSampler() const
```

[Разбор связанной реализации](symbols-0277.md#sym-276154)

<a id="sym-276216"></a>

## CustomizableObjectPopulation::FCurveSampler::FCurveSampler

Plugins/Experimental/MutablePopulation/Source/CustomizableObjectPopulation/Public/MuCOP/CustomizableObjectPopulationSamplers.h, строка 85 · prototype

```
CustomizableObjectPopulation::FCurveSampler::FCurveSampler(const FRichCurve & InCurve,const int32 NumBins=BinAreaSampleResolution)
```

[Разбор связанной реализации](symbols-0277.md#sym-276160)

<a id="sym-276217"></a>

## CustomizableObjectPopulation::FCurveSampler::FCurveSampler

Plugins/Experimental/MutablePopulation/Source/CustomizableObjectPopulation/Public/MuCOP/CustomizableObjectPopulationSamplers.h, строка 86 · prototype

```
CustomizableObjectPopulation::FCurveSampler::FCurveSampler()
```

Явное объявление · строки 86–86

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-276218"></a>

## CustomizableObjectPopulation::FCurveSampler::FCurveSampler

Plugins/Experimental/MutablePopulation/Source/CustomizableObjectPopulation/Public/MuCOP/CustomizableObjectPopulationSamplers.h, строка 87 · prototype

```
CustomizableObjectPopulation::FCurveSampler::FCurveSampler(FCurveSampler &&)
```

Явное объявление · строки 87–87

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-276219"></a>

## CustomizableObjectPopulation::FCurveSampler::Sample

Plugins/Experimental/MutablePopulation/Source/CustomizableObjectPopulation/Public/MuCOP/CustomizableObjectPopulationSamplers.h, строка 89 · prototype

```
float CustomizableObjectPopulation::FCurveSampler::Sample(FRandomStream & Rand) const
```

[Разбор связанной реализации](symbols-0277.md#sym-276161)

<a id="sym-276220"></a>

## CustomizableObjectPopulation::FCurveSampler::IsValidSampler

Plugins/Experimental/MutablePopulation/Source/CustomizableObjectPopulation/Public/MuCOP/CustomizableObjectPopulationSamplers.h, строка 90 · prototype

```
bool CustomizableObjectPopulation::FCurveSampler::IsValidSampler() const
```

[Разбор связанной реализации](symbols-0277.md#sym-276162)

<a id="sym-276221"></a>

## CustomizableObjectPopulation::FFloatUniformSampler::FFloatUniformSampler

Plugins/Experimental/MutablePopulation/Source/CustomizableObjectPopulation/Public/MuCOP/CustomizableObjectPopulationSamplers.h, строка 100 · prototype

```
CustomizableObjectPopulation::FFloatUniformSampler::FFloatUniformSampler(const float InMin=0.0f,const float InMax=1.0f)
```

[Разбор связанной реализации](symbols-0277.md#sym-276156)

<a id="sym-276222"></a>

## CustomizableObjectPopulation::FFloatUniformSampler::FFloatUniformSampler

Plugins/Experimental/MutablePopulation/Source/CustomizableObjectPopulation/Public/MuCOP/CustomizableObjectPopulationSamplers.h, строка 101 · prototype

```
CustomizableObjectPopulation::FFloatUniformSampler::FFloatUniformSampler(FFloatUniformSampler &&)
```

Явное объявление · строки 101–101

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-276223"></a>

## CustomizableObjectPopulation::FFloatUniformSampler::Sample

Plugins/Experimental/MutablePopulation/Source/CustomizableObjectPopulation/Public/MuCOP/CustomizableObjectPopulationSamplers.h, строка 103 · prototype

```
float CustomizableObjectPopulation::FFloatUniformSampler::Sample(FRandomStream & Rand) const
```

[Разбор связанной реализации](symbols-0277.md#sym-276157)

<a id="sym-276224"></a>

## CustomizableObjectPopulation::FFloatUniformSampler::IsValidSampler

Plugins/Experimental/MutablePopulation/Source/CustomizableObjectPopulation/Public/MuCOP/CustomizableObjectPopulationSamplers.h, строка 104 · prototype

```
bool CustomizableObjectPopulation::FFloatUniformSampler::IsValidSampler() const
```

[Разбор связанной реализации](symbols-0277.md#sym-276158)

<a id="sym-276225"></a>

## CustomizableObjectPopulation::FColorCurveUniformSampler::FColorCurveUniformSampler

Plugins/Experimental/MutablePopulation/Source/CustomizableObjectPopulation/Public/MuCOP/CustomizableObjectPopulationSamplers.h, строка 115 · prototype

```
CustomizableObjectPopulation::FColorCurveUniformSampler::FColorCurveUniformSampler(UCurveLinearColor & InCurve,const float InMin=0.0f,const float InMax=1.0f)
```

[Разбор связанной реализации](symbols-0277.md#sym-276164)

<a id="sym-276226"></a>

## CustomizableObjectPopulation::FColorCurveUniformSampler::FColorCurveUniformSampler

Plugins/Experimental/MutablePopulation/Source/CustomizableObjectPopulation/Public/MuCOP/CustomizableObjectPopulationSamplers.h, строка 116 · prototype

```
CustomizableObjectPopulation::FColorCurveUniformSampler::FColorCurveUniformSampler()
```

Явное объявление · строки 116–116

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-276227"></a>

## CustomizableObjectPopulation::FColorCurveUniformSampler::FColorCurveUniformSampler

Plugins/Experimental/MutablePopulation/Source/CustomizableObjectPopulation/Public/MuCOP/CustomizableObjectPopulationSamplers.h, строка 117 · prototype

```
CustomizableObjectPopulation::FColorCurveUniformSampler::FColorCurveUniformSampler(FColorCurveUniformSampler &&)
```

Явное объявление · строки 117–117

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-276228"></a>

## CustomizableObjectPopulation::FColorCurveUniformSampler::Sample

Plugins/Experimental/MutablePopulation/Source/CustomizableObjectPopulation/Public/MuCOP/CustomizableObjectPopulationSamplers.h, строка 119 · prototype

```
FLinearColor CustomizableObjectPopulation::FColorCurveUniformSampler::Sample(FRandomStream & Rand) const
```

[Разбор связанной реализации](symbols-0277.md#sym-276165)

<a id="sym-276229"></a>

## CustomizableObjectPopulation::FColorCurveUniformSampler::IsValidSampler

Plugins/Experimental/MutablePopulation/Source/CustomizableObjectPopulation/Public/MuCOP/CustomizableObjectPopulationSamplers.h, строка 120 · prototype

```
bool CustomizableObjectPopulation::FColorCurveUniformSampler::IsValidSampler() const
```

[Разбор связанной реализации](symbols-0277.md#sym-276166)

<a id="sym-276230"></a>

## CustomizableObjectPopulation::FPopulationClassSampler::FPopulationClassSampler

Plugins/Experimental/MutablePopulation/Source/CustomizableObjectPopulation/Public/MuCOP/CustomizableObjectPopulationSamplers.h, строка 148 · prototype

```
CustomizableObjectPopulation::FPopulationClassSampler::FPopulationClassSampler(const TArray<int32> & Weights)
```

[Разбор связанной реализации](symbols-0277.md#sym-276168)

<a id="sym-276231"></a>

## CustomizableObjectPopulation::FPopulationClassSampler::FPopulationClassSampler

Plugins/Experimental/MutablePopulation/Source/CustomizableObjectPopulation/Public/MuCOP/CustomizableObjectPopulationSamplers.h, строка 149 · prototype

```
CustomizableObjectPopulation::FPopulationClassSampler::FPopulationClassSampler()
```

Явное объявление · строки 149–149

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-276232"></a>

## CustomizableObjectPopulation::FPopulationClassSampler::FPopulationClassSampler

Plugins/Experimental/MutablePopulation/Source/CustomizableObjectPopulation/Public/MuCOP/CustomizableObjectPopulationSamplers.h, строка 150 · prototype

```
CustomizableObjectPopulation::FPopulationClassSampler::FPopulationClassSampler(FPopulationClassSampler &&)
```

Явное объявление · строки 150–150

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-276233"></a>

## CustomizableObjectPopulation::FPopulationClassSampler::operator =

Plugins/Experimental/MutablePopulation/Source/CustomizableObjectPopulation/Public/MuCOP/CustomizableObjectPopulationSamplers.h, строка 151 · prototype

```
FPopulationClassSampler & CustomizableObjectPopulation::FPopulationClassSampler::operator =(const FPopulationClassSampler &)
```

Явное объявление · строки 151–151

```
Оператор задан по умолчанию. Компилятор формирует соответствующую специальную операцию для полей и базовых классов по правилам C++.
```

<a id="sym-276234"></a>

## CustomizableObjectPopulation::FConstraintIndex::FConstraintIndex

Plugins/Experimental/MutablePopulation/Source/CustomizableObjectPopulation/Public/MuCOP/CustomizableObjectPopulationSamplers.h, строка 171 · function

```
CustomizableObjectPopulation::FConstraintIndex::FConstraintIndex()
```

AST · строки 171–174

```
171 Инициализирует — : SamplerIndex(-1), SamplerType(EPopulationSamplerType::NONE)
174 Пустое тело функции.
```

<a id="sym-276235"></a>

## CustomizableObjectPopulation::FConstraintIndex::FConstraintIndex

Plugins/Experimental/MutablePopulation/Source/CustomizableObjectPopulation/Public/MuCOP/CustomizableObjectPopulationSamplers.h, строка 175 · function

```
CustomizableObjectPopulation::FConstraintIndex::FConstraintIndex(const int32 SamplerIndex,const EPopulationSamplerType SamplerType)
```

AST · строки 175–178

```
175 Инициализирует — : SamplerIndex(SamplerIndex), SamplerType(SamplerType)
178 Пустое тело функции.
```

<a id="sym-276236"></a>

## CustomizableObjectPopulation::FConstraintSampler::FConstraintSampler

Plugins/Experimental/MutablePopulation/Source/CustomizableObjectPopulation/Public/MuCOP/CustomizableObjectPopulationSamplers.h, строка 192 · prototype

```
CustomizableObjectPopulation::FConstraintSampler::FConstraintSampler(const TArray<int32> & OptionWeights,const FString & ParameterName,const TArray<FConstraintIndex> & Samplers)
```

[Разбор связанной реализации](symbols-0277.md#sym-276171)

<a id="sym-276237"></a>

## CustomizableObjectPopulation::FConstraintSampler::FConstraintSampler

Plugins/Experimental/MutablePopulation/Source/CustomizableObjectPopulation/Public/MuCOP/CustomizableObjectPopulationSamplers.h, строка 193 · prototype

```
CustomizableObjectPopulation::FConstraintSampler::FConstraintSampler()
```

Явное объявление · строки 193–193

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-276238"></a>

## CustomizableObjectPopulation::FConstraintSampler::FConstraintSampler

Plugins/Experimental/MutablePopulation/Source/CustomizableObjectPopulation/Public/MuCOP/CustomizableObjectPopulationSamplers.h, строка 194 · prototype

```
CustomizableObjectPopulation::FConstraintSampler::FConstraintSampler(FConstraintSampler &&)
```

Явное объявление · строки 194–194

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-276239"></a>

## CustomizableObjectPopulation::FConstraintSampler::GetSamplerID

Plugins/Experimental/MutablePopulation/Source/CustomizableObjectPopulation/Public/MuCOP/CustomizableObjectPopulationSamplers.h, строка 196 · prototype

```
const FConstraintIndex & CustomizableObjectPopulation::FConstraintSampler::GetSamplerID(int32 SamplerIndex) const
```

[Разбор связанной реализации](symbols-0277.md#sym-276172)

<a id="sym-276240"></a>

## UAssetDefinition_CustomizableObjectPopulation::GetAssetCategories

Plugins/Experimental/MutablePopulation/Source/CustomizableObjectPopulationEditor/Private/MuCOPE/AssetDefinition_CustomizableObjectPopulation.cpp, строка 17 · function

```
TConstArrayView<FAssetCategoryPath> UAssetDefinition_CustomizableObjectPopulation::GetAssetCategories() const
```

AST · строки 17–25

```
19 Объявляет — static const std::initializer_list<FAssetCategoryPath> Categories = { // Asset can be found inside the Mutable submenu NSLOCTEXT("AssetTypeActions", "Mutable", "Mutable") };
24 Возвращает Categories
```

<a id="sym-276241"></a>

## UAssetDefinition_CustomizableObjectPopulation::OpenAssets

Plugins/Experimental/MutablePopulation/Source/CustomizableObjectPopulationEditor/Private/MuCOPE/AssetDefinition_CustomizableObjectPopulation.cpp, строка 27 · function

```
EAssetCommandResult UAssetDefinition_CustomizableObjectPopulation::OpenAssets(const FAssetOpenArgs & OpenArgs) const
```

AST · строки 27–38

```
29 Объявляет — const EToolkitMode::Type Mode = OpenArgs.ToolkitHost.IsValid() ? EToolkitMode::WorldCentric : EToolkitMode::Standalone;
31 Перебор — for (UCustomizableObjectPopulation* Object : OpenArgs.LoadObjects<UCustomizableObjectPopulation>())
33   Объявляет — ICustomizableObjectPopulationEditorModule* CustomizableObjectPopulationEditorModule = &FModuleManager::LoadModuleChecked<ICustomizableObjectPopulationEditorModule>( "CustomizableObjectPopulationEditor" );
34   Вызывает CustomizableObjectPopulationEditorModule->CreateCustomizableObjectPopulationEditor(Mode, OpenArgs.ToolkitHost, Object)
37 Возвращает EAssetCommandResult::Handled
```

<a id="sym-276242"></a>

## MenuExtension_CustomizableObjectPopulation::ExecRecompilePopulations

Plugins/Experimental/MutablePopulation/Source/CustomizableObjectPopulationEditor/Private/MuCOPE/AssetDefinition_CustomizableObjectPopulation.cpp, строка 42 · function

```
void MenuExtension_CustomizableObjectPopulation::ExecRecompilePopulations(const FToolMenuContext & ToolMenuContext)
```

AST · строки 42–55

```
44 Объявляет — const UContentBrowserAssetContextMenuContext* Context = UContentBrowserAssetContextMenuContext::FindContextWithAssets(ToolMenuContext);
45 Вызывает check(Context)
48 Перебор — for (UCustomizableObjectPopulation* Population : Context->LoadSelectedObjects<UCustomizableObjectPopulation>())
50   Если (Population && Population->IsValidPopulation())
52     Вызывает Population->CompilePopulation()
```

<a id="sym-276243"></a>

## MenuExtension_CustomizableObjectPopulation::__anon01bf71500102

Plugins/Experimental/MutablePopulation/Source/CustomizableObjectPopulationEditor/Private/MuCOPE/AssetDefinition_CustomizableObjectPopulation.cpp, строка 59 · function

```
MenuExtension_CustomizableObjectPopulation::__anon01bf71500102
```

Лямбда AST · строки 59–83

```
59 Захват лямбды — []
60 Вызывает UToolMenus::RegisterStartupCallback(FSimpleMulticastDelegate::FDelegate::CreateLambda([]() { FToolMenuOwnerScoped OwnerScoped(UE_MODULE_NAME); UToolMenu* Menu = UE::ContentBrowser::ExtendToolMenu_AssetContextMenu(UCustomizableObjectPopulation::StaticClass()); FToolMenuSection& Section = Menu->FindOrAddSection("GetAssetActions"); Section.AddDynamicEntry(NAME_None, FNewToolMenuSectionDelegate::CreateLambda([](FToolMenuSection& InSection) { // Here add the actions you want to be able to perform // Recompile Populations { const TAttribute<FText> Label = NSLOCTEXT("UAssetDefinition_CustomizableObjectPopulation","CustomizableObjectPopulation_RecompilePopulations","Recompile Populations"); const TAttribute<FText> ToolTip = NSLOCTEXT("UAssetDefinition_CustomizableObjectPopulation", "CustomizableObjectPopulation_RecompilePopulationsToolTip", "Recompiles all the Mutable Populations Assets."); const FSlateIcon Icon = FSlateIcon(); FToolUIAction UIAction; UIAction.ExecuteAction = FToolMenuExecuteAction::CreateStatic(&ExecRecompilePopulations); InSection.AddMenuEntry("CustomizableObject_ExecuteEdit", Label, ToolTip, Icon, UIAction); } })); }))
```

<a id="sym-276244"></a>

## MenuExtension_CustomizableObjectPopulation::__anon01bf71500102::__anon01bf71500202

Plugins/Experimental/MutablePopulation/Source/CustomizableObjectPopulationEditor/Private/MuCOPE/AssetDefinition_CustomizableObjectPopulation.cpp, строка 61 · function

```
MenuExtension_CustomizableObjectPopulation::__anon01bf71500102::__anon01bf71500202()
```

Лямбда AST · строки 61–82

```
60 Захват лямбды — []
62 Объявляет — FToolMenuOwnerScoped OwnerScoped(UE_MODULE_NAME);
63 Объявляет — UToolMenu* Menu = UE::ContentBrowser::ExtendToolMenu_AssetContextMenu(UCustomizableObjectPopulation::StaticClass());
65 Объявляет — FToolMenuSection& Section = Menu->FindOrAddSection("GetAssetActions");
66 Вызывает Section.AddDynamicEntry(NAME_None, FNewToolMenuSectionDelegate::CreateLambda([](FToolMenuSection& InSection) { // Here add the actions you want to be able to perform // Recompile Populations { const TAttribute<FText> Label = NSLOCTEXT("UAssetDefinition_CustomizableObjectPopulation","CustomizableObjectPopulation_RecompilePopulations","Recompile Populations"); const TAttribute<FText> ToolTip = NSLOCTEXT("UAssetDefinition_CustomizableObjectPopulation", "CustomizableObjectPopulation_RecompilePopulationsToolTip", "Recompiles all the Mutable Populations Assets."); const FSlateIcon Icon = FSlateIcon(); FToolUIAction UIAction; UIAction.ExecuteAction = FToolMenuExecuteAction::CreateStatic(&ExecRecompilePopulations); InSection.AddMenuEntry("CustomizableObject_ExecuteEdit", Label, ToolTip, Icon, UIAction); } }))
```

<a id="sym-276245"></a>

## MenuExtension_CustomizableObjectPopulation::__anon01bf71500102::__anon01bf71500202::__anon01bf71500302

Plugins/Experimental/MutablePopulation/Source/CustomizableObjectPopulationEditor/Private/MuCOPE/AssetDefinition_CustomizableObjectPopulation.cpp, строка 67 · function

```
MenuExtension_CustomizableObjectPopulation::__anon01bf71500102::__anon01bf71500202::__anon01bf71500302(FToolMenuSection& InSection)
```

Лямбда AST · строки 67–81

```
66 Захват лямбды — []
72 Объявляет — const TAttribute<FText> Label = NSLOCTEXT("UAssetDefinition_CustomizableObjectPopulation","CustomizableObjectPopulation_RecompilePopulations","Recompile Populations");
73 Объявляет — const TAttribute<FText> ToolTip = NSLOCTEXT("UAssetDefinition_CustomizableObjectPopulation", "CustomizableObjectPopulation_RecompilePopulationsToolTip", "Recompiles all the Mutable Populations Assets.");
74 Объявляет — const FSlateIcon Icon = FSlateIcon();
76 Объявляет — FToolUIAction UIAction;
77 Записывает в UIAction.ExecuteAction значение FToolMenuExecuteAction::CreateStatic(&ExecRecompilePopulations)
78 Вызывает InSection.AddMenuEntry("CustomizableObject_ExecuteEdit", Label, ToolTip, Icon, UIAction)
```

<a id="sym-276246"></a>

## UAssetDefinition_CustomizableObjectPopulation::GetAssetDisplayName

Plugins/Experimental/MutablePopulation/Source/CustomizableObjectPopulationEditor/Private/MuCOPE/AssetDefinition_CustomizableObjectPopulation.h, строка 18 · function

```
FText UAssetDefinition_CustomizableObjectPopulation::GetAssetDisplayName() const
```

Возвращает результат NSLOCTEXT с аргументами "AssetTypeActions", "AssetTypeActions_CustomizableObjectPopulation", "Customizable Population". Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 18–18

```
18 Возвращает NSLOCTEXT("AssetTypeActions", "AssetTypeActions_CustomizableObjectPopulation", "Customizable Population")
```

<a id="sym-276247"></a>

## UAssetDefinition_CustomizableObjectPopulation::GetAssetColor

Plugins/Experimental/MutablePopulation/Source/CustomizableObjectPopulationEditor/Private/MuCOPE/AssetDefinition_CustomizableObjectPopulation.h, строка 20 · function

```
FLinearColor UAssetDefinition_CustomizableObjectPopulation::GetAssetColor() const
```

AST · строки 20–20

```
20 Возвращает FLinearColor(FColor(0, 0, 0))
```

<a id="sym-276248"></a>

## UAssetDefinition_CustomizableObjectPopulation::GetAssetClass

Plugins/Experimental/MutablePopulation/Source/CustomizableObjectPopulationEditor/Private/MuCOPE/AssetDefinition_CustomizableObjectPopulation.h, строка 22 · function

```
TSoftClassPtr<UObject> UAssetDefinition_CustomizableObjectPopulation::GetAssetClass() const
```

Возвращает результат UCustomizableObjectPopulation::StaticClass без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 22–22

```
22 Возвращает UCustomizableObjectPopulation::StaticClass()
```

<a id="sym-276249"></a>

## UAssetDefinition_CustomizableObjectPopulation::GetAssetCategories

Plugins/Experimental/MutablePopulation/Source/CustomizableObjectPopulationEditor/Private/MuCOPE/AssetDefinition_CustomizableObjectPopulation.h, строка 25 · prototype

```
TConstArrayView<FAssetCategoryPath> UAssetDefinition_CustomizableObjectPopulation::GetAssetCategories() const
```

[Разбор связанной реализации](symbols-0277.md#sym-276240)

<a id="sym-276250"></a>

## UAssetDefinition_CustomizableObjectPopulation::OpenAssets

Plugins/Experimental/MutablePopulation/Source/CustomizableObjectPopulationEditor/Private/MuCOPE/AssetDefinition_CustomizableObjectPopulation.h, строка 27 · prototype

```
EAssetCommandResult UAssetDefinition_CustomizableObjectPopulation::OpenAssets(const FAssetOpenArgs & OpenArgs) const
```

[Разбор связанной реализации](symbols-0277.md#sym-276241)

<a id="sym-276251"></a>

## UAssetDefinition_CustomizableObjectPopulationClass::GetAssetCategories

Plugins/Experimental/MutablePopulation/Source/CustomizableObjectPopulationEditor/Private/MuCOPE/AssetDefinition_CustomizableObjectPopulationClass.cpp, строка 14 · function

```
TConstArrayView<FAssetCategoryPath> UAssetDefinition_CustomizableObjectPopulationClass::GetAssetCategories() const
```

AST · строки 14–22

```
16 Объявляет — static const std::initializer_list<FAssetCategoryPath> Categories = { // Asset can be found inside the Mutable submenu NSLOCTEXT("AssetTypeActions", "Mutable", "Mutable") };
21 Возвращает Categories
```

<a id="sym-276252"></a>

## UAssetDefinition_CustomizableObjectPopulationClass::OpenAssets

Plugins/Experimental/MutablePopulation/Source/CustomizableObjectPopulationEditor/Private/MuCOPE/AssetDefinition_CustomizableObjectPopulationClass.cpp, строка 24 · function

```
EAssetCommandResult UAssetDefinition_CustomizableObjectPopulationClass::OpenAssets(const FAssetOpenArgs & OpenArgs) const
```

AST · строки 24–35

```
26 Объявляет — const EToolkitMode::Type Mode = OpenArgs.ToolkitHost.IsValid() ? EToolkitMode::WorldCentric : EToolkitMode::Standalone;
28 Перебор — for (UCustomizableObjectPopulationClass* Object : OpenArgs.LoadObjects<UCustomizableObjectPopulationClass>())
30   Объявляет — ICustomizableObjectPopulationEditorModule* CustomizableObjectPopulationEditorModule = &FModuleManager::LoadModuleChecked<ICustomizableObjectPopulationEditorModule>("CustomizableObjectPopulationEditor");
31   Вызывает CustomizableObjectPopulationEditorModule->CreateCustomizableObjectPopulationClassEditor(Mode, OpenArgs.ToolkitHost, Object)
34 Возвращает EAssetCommandResult::Handled
```

<a id="sym-276253"></a>

## UAssetDefinition_CustomizableObjectPopulationClass::GetAssetDisplayName

Plugins/Experimental/MutablePopulation/Source/CustomizableObjectPopulationEditor/Private/MuCOPE/AssetDefinition_CustomizableObjectPopulationClass.h, строка 18 · function

```
FText UAssetDefinition_CustomizableObjectPopulationClass::GetAssetDisplayName() const
```

Возвращает результат NSLOCTEXT с аргументами "AssetTypeActions", "AssetTypeActions_CustomizableObjectPopulationClass", "Customizable Population Class". Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 18–18

```
18 Возвращает NSLOCTEXT("AssetTypeActions", "AssetTypeActions_CustomizableObjectPopulationClass", "Customizable Population Class")
```

<a id="sym-276254"></a>

## UAssetDefinition_CustomizableObjectPopulationClass::GetAssetColor

Plugins/Experimental/MutablePopulation/Source/CustomizableObjectPopulationEditor/Private/MuCOPE/AssetDefinition_CustomizableObjectPopulationClass.h, строка 20 · function

```
FLinearColor UAssetDefinition_CustomizableObjectPopulationClass::GetAssetColor() const
```

AST · строки 20–20

```
20 Возвращает FLinearColor(FColor(255, 255, 255))
```

<a id="sym-276255"></a>

## UAssetDefinition_CustomizableObjectPopulationClass::GetAssetClass

Plugins/Experimental/MutablePopulation/Source/CustomizableObjectPopulationEditor/Private/MuCOPE/AssetDefinition_CustomizableObjectPopulationClass.h, строка 22 · function

```
TSoftClassPtr<UObject> UAssetDefinition_CustomizableObjectPopulationClass::GetAssetClass() const
```

Возвращает результат UCustomizableObjectPopulationClass::StaticClass без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 22–22

```
22 Возвращает UCustomizableObjectPopulationClass::StaticClass()
```

<a id="sym-276256"></a>

## UAssetDefinition_CustomizableObjectPopulationClass::GetAssetCategories

Plugins/Experimental/MutablePopulation/Source/CustomizableObjectPopulationEditor/Private/MuCOPE/AssetDefinition_CustomizableObjectPopulationClass.h, строка 25 · prototype

```
TConstArrayView<FAssetCategoryPath> UAssetDefinition_CustomizableObjectPopulationClass::GetAssetCategories() const
```

[Разбор связанной реализации](symbols-0277.md#sym-276251)

<a id="sym-276257"></a>

## UAssetDefinition_CustomizableObjectPopulationClass::OpenAssets

Plugins/Experimental/MutablePopulation/Source/CustomizableObjectPopulationEditor/Private/MuCOPE/AssetDefinition_CustomizableObjectPopulationClass.h, строка 27 · prototype

```
EAssetCommandResult UAssetDefinition_CustomizableObjectPopulationClass::OpenAssets(const FAssetOpenArgs & OpenArgs) const
```

[Разбор связанной реализации](symbols-0277.md#sym-276252)

<a id="sym-276258"></a>

## FCustomizableObjectPopulationClassDetails::MakeInstance

Plugins/Experimental/MutablePopulation/Source/CustomizableObjectPopulationEditor/Private/MuCOPE/CustomizableObjectPopulationClassDetails.cpp, строка 36 · function

```
TSharedRef<IDetailCustomization> FCustomizableObjectPopulationClassDetails::MakeInstance()
```

Возвращает результат MakeShareable с аргументами new FCustomizableObjectPopulationClassDetails. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 36–39

```
38 Возвращает MakeShareable(new FCustomizableObjectPopulationClassDetails)
```

<a id="sym-276259"></a>

## FCustomizableObjectPopulationClassDetails::CustomizeDetails

Plugins/Experimental/MutablePopulation/Source/CustomizableObjectPopulationEditor/Private/MuCOPE/CustomizableObjectPopulationClassDetails.cpp, строка 41 · function

```
void FCustomizableObjectPopulationClassDetails::CustomizeDetails(IDetailLayoutBuilder & DetailBuilder)
```

AST · строки 41–118

```
43 Записывает в PopulationClass значение nullptr
44 Записывает в DetailBuilderPtr значение &DetailBuilder
46 Объявляет — TSharedPtr<const IDetailsView> DetailsView = DetailBuilder.GetDetailsViewSharedPtr();
47 Если (DetailsView && DetailsView->GetSelectedObjects().Num())
49   Записывает в PopulationClass значение Cast<UCustomizableObjectPopulationClass>(DetailsView->GetSelectedObjects()[0].Get())
52 Объявляет — TSharedPtr<IPropertyHandle> CustomizableObjectProperty = DetailBuilder.GetProperty("CustomizableObject");
53 Вызывает CustomizableObjectProperty->SetOnPropertyValueChanged(FSimpleDelegate::CreateSP(this, &FCustomizableObjectPopulationClassDetails::OnCustomizableObjectPropertyChanged))
56 Вызывает DetailBuilder.HideProperty("CustomizableObjectParameterTags")
57 Вызывает DetailBuilder.HideProperty("Allowlist")
58 Вызывает DetailBuilder.HideProperty("Blocklist")
59 Вызывает DetailBuilder.HideProperty("Characteristics")
62 Объявляет — IDetailCategoryBuilder& ClassBasics = DetailBuilder.EditCategory("CustomizablePopulationClass");
63 Объявляет — IDetailCategoryBuilder& TagManagementCategory = DetailBuilder.EditCategory("Class-widePopulationTagLists");
64 Объявляет — IDetailCategoryBuilder& CharacteristicsCategory = DetailBuilder.EditCategory("ClassCharacteristics");
66 Если (PopulationClass && PopulationClass->CustomizableObject && PopulationClass->CustomizableObject->IsCompiled())
69   Записывает в TagManagementWidgets значение SNew(SPopulationClassTagManager) .PopulationClass(PopulationClass) .DetailBuilderPtr(DetailBuilderPtr) .AllowlistPtr(&PopulationClass->Allowlist) .BlocklistPtr(&PopulationClass->Blocklist)
75   Операция — TagManagementCategory.AddCustomRow(LOCTEXT("FCustomizableObjectPopulationClassDetails", "Blocks")) [ TagManagementWidgets.ToSharedRef() ]
81   Вызывает BuildCharacteristicsWidgets()
82   Операция — CharacteristicsCategory.AddCustomRow(LOCTEXT("FCustomizableObjectPopulationClassDetails", "Blocks")) [ CharacteristicsWidgets.ToSharedRef() ]
87 Иначе
89   Если (!PopulationClass || !PopulationClass->CustomizableObject)
91     Операция — TagManagementCategory.AddCustomRow(LOCTEXT("FCustomizableObjectPopulationClassDetails", "Blocks")) [ SNew(STextBlock) .Text(LOCTEXT("CustomizableObjectSelectionErrorTag","Select a Customizable Object")) ]
97     Операция — CharacteristicsCategory.AddCustomRow(LOCTEXT("FCustomizableObjectPopulationClassDetails", "Blocks")) [ SNew(STextBlock) .Text(LOCTEXT("CustomizableObjectSelectionErrorCharacteristic", "Select a Customizable Object")) ]
103   Иначе
105     Операция — TagManagementCategory.AddCustomRow(LOCTEXT("FCustomizableObjectPopulationClassDetails", "Blocks")) [ SNew(STextBlock) .Text(LOCTEXT("CustomizableObjectCompilationErrorTag", "Compile the Customizable Object and restart the Population Class Editor")) ]
111     Операция — CharacteristicsCategory.AddCustomRow(LOCTEXT("FCustomizableObjectPopulationClassDetails", "Blocks")) [ SNew(STextBlock) .Text(LOCTEXT("CustomizableObjectCompilationErrorCharacteristic", "Compile the Customizable Object and restart the Population Class Editor")) ]
```

<a id="sym-276260"></a>

## FCustomizableObjectPopulationClassDetails::OnCustomizableObjectPropertyChanged

Plugins/Experimental/MutablePopulation/Source/CustomizableObjectPopulationEditor/Private/MuCOPE/CustomizableObjectPopulationClassDetails.cpp, строка 121 · function

```
void FCustomizableObjectPopulationClassDetails::OnCustomizableObjectPropertyChanged()
```

AST · строки 121–133

```
123 Если (DetailBuilderPtr)
127   Вызывает PopulationClass->Tags.Empty()
128   Вызывает PopulationClass->Blocklist.Empty()
129   Вызывает PopulationClass->Allowlist.Empty()
130   Вызывает PopulationClass->Characteristics.Empty()
131   Вызывает DetailBuilderPtr->ForceRefreshDetails()
```

<a id="sym-276261"></a>

## FCustomizableObjectPopulationClassDetails::BuildCharacteristicsWidgets

Plugins/Experimental/MutablePopulation/Source/CustomizableObjectPopulationEditor/Private/MuCOPE/CustomizableObjectPopulationClassDetails.cpp, строка 136 · function

```
void FCustomizableObjectPopulationClassDetails::BuildCharacteristicsWidgets()
```

AST · строки 136–174

```
138 Записывает в CharacteristicsWidgets значение SNew(SVerticalBox)
140 Операция — CharacteristicsWidgets->AddSlot() .AutoHeight() .Padding(0.0f,5.0f,0.0f,0.0f) [ SNew(SHorizontalBox) +SHorizontalBox::Slot() .AutoWidth() [ SNew(SButton) .OnClicked(this, &FCustomizableObjectPopulationClassDetails::OnAddCharacteristicButtonPessed) .ToolTipText(LOCTEXT("AddCharacteristic", "Add a New Characteristic")) .ButtonStyle(FAppStyle::Get(), "FlatButton.Success") .ForegroundColor(FLinearColor::White) [ SNew(STextBlock) .Text(LOCTEXT("AddCharacteristicText", "+ Add Characteristic")) .TextStyle(FAppStyle::Get(), "ContentBrowser.TopBar.Font") ] ] ]
163 Цикл — for (int32 i = 0; i < PopulationClass->Characteristics.Num(); ++i)
165   Операция — CharacteristicsWidgets->AddSlot() .AutoHeight() [ SNew(SPopulationClassCharacteristic) .PopulationClass(PopulationClass) .DetailBuilderPtr(DetailBuilderPtr) .CharactericticIndex(i) ]
```

<a id="sym-276262"></a>

## FCustomizableObjectPopulationClassDetails::OnAddCharacteristicButtonPessed

Plugins/Experimental/MutablePopulation/Source/CustomizableObjectPopulationEditor/Private/MuCOPE/CustomizableObjectPopulationClassDetails.cpp, строка 177 · function

```
FReply FCustomizableObjectPopulationClassDetails::OnAddCharacteristicButtonPessed()
```

AST · строки 177–185

```
179 Вызывает PopulationClass->Characteristics.Add(FCustomizableObjectPopulationCharacteristic())
180 Вызывает PopulationClass->Characteristics.Last().Constraints.Add(FCustomizableObjectPopulationConstraint())
181 Вызывает PopulationClass->MarkPackageDirty()
182 Вызывает DetailBuilderPtr->ForceRefreshDetails()
184 Возвращает FReply::Handled()
```

<a id="sym-276263"></a>

## SPopulationClassTagManager::Construct

Plugins/Experimental/MutablePopulation/Source/CustomizableObjectPopulationEditor/Private/MuCOPE/CustomizableObjectPopulationClassDetails.cpp, строка 190 · function

```
void SPopulationClassTagManager::Construct(const FArguments & InArgs)
```

AST · строки 190–225

```
192 Записывает в PopulationClass значение InArgs._PopulationClass
193 Записывает в DetailBuilderPtr значение InArgs._DetailBuilderPtr
194 Записывает в AllowlistPtr значение InArgs._AllowlistPtr
195 Записывает в BlocklistPtr значение InArgs._BlocklistPtr
197 Вызывает BuildAllowlistWidget()
198 Вызывает BuildBlocklistWidget()
200 Операция — ChildSlot [ SNew(SHorizontalBox) + SHorizontalBox::Slot() .AutoWidth() .Padding(5.0f, 10.0f, 0.0f, 0.0f) [ AllowlistWidget.ToSharedRef() ] + SHorizontalBox::Slot() .AutoWidth() .Padding(15.0f, 0.0f, 15.0f, 0.0f) [ SNew(SCustomEditorLine) .Horizontal(false) ] + SHorizontalBox::Slot() .AutoWidth() .Padding(5.0f, 10.0f, 0.0f, 0.0f) [ BlocklistWidget.ToSharedRef() ] ]
```

<a id="sym-276264"></a>

## SPopulationClassTagManager::BuildAllowlistWidget

Plugins/Experimental/MutablePopulation/Source/CustomizableObjectPopulationEditor/Private/MuCOPE/CustomizableObjectPopulationClassDetails.cpp, строка 228 · function

```
void SPopulationClassTagManager::BuildAllowlistWidget()
```

AST · строки 228–282

```
230 Записывает в AllowlistWidget значение SNew(SVerticalBox)
232 Операция — AllowlistWidget->AddSlot() .AutoHeight() .Padding(0.0f,0.0f,0.0f,5.0f) [ SNew(SHorizontalBox) +SHorizontalBox::Slot() .AutoWidth() .Padding(0.0f, 3.0f, 0.0f, 0.0f) [ SNew(STextBlock) .Text(FText::FromString(FString::Printf(TEXT("Allow List - %d"), AllowlistPtr->Num()))) ] + SHorizontalBox::Slot() .AutoWidth() .Padding(20.0f,0.0f,0.0f,0.0f) [ SNew(SButton) .OnClicked(this, &SPopulationClassTagManager::OnAddTagButtonPressed, true) .ToolTipText(LOCTEXT("AddAllowlistTag", "Add Allow List Tag")) [ SNew(SImage) .Image(FAppStyle::GetBrush(TEXT("Plus"))) ] ] ]
259 Операция — AllowlistWidget->AddSlot() .AutoHeight() .Padding(-5.0f, 0.0f, 0.0f, 0.0f) [ SNew(SCustomEditorLine) .Length(120.0f) ]
268 Цикл — for (int32 i = 0; i < AllowlistPtr->Num(); ++i)
270   Операция — AllowlistWidget->AddSlot() .AutoHeight() .Padding(0.0f, 10.0f, 0.0f, 0.0f) [ SNew(SPopulationClassTagList) .PopulationClass(PopulationClass) .DetailBuilderPtr(DetailBuilderPtr) .TagIndex(i) .ListPtr(AllowlistPtr) ]
```

<a id="sym-276265"></a>

## SPopulationClassTagManager::BuildBlocklistWidget

Plugins/Experimental/MutablePopulation/Source/CustomizableObjectPopulationEditor/Private/MuCOPE/CustomizableObjectPopulationClassDetails.cpp, строка 285 · function

```
void SPopulationClassTagManager::BuildBlocklistWidget()
```

AST · строки 285–339

```
287 Записывает в BlocklistWidget значение SNew(SVerticalBox)
289 Операция — BlocklistWidget->AddSlot() .AutoHeight() .Padding(0.0f, 0.0f, 0.0f, 5.0f) [ SNew(SHorizontalBox) + SHorizontalBox::Slot() .AutoWidth() .Padding(0.0f, 3.0f, 0.0f, 0.0f) [ SNew(STextBlock) .Text(FText::FromString(FString::Printf(TEXT("Block List - %d"), BlocklistPtr->Num()))) ] + SHorizontalBox::Slot() .AutoWidth() .Padding(20.0f, 0.0f, 0.0f, 0.0f) [ SNew(SButton) .OnClicked(this, &SPopulationClassTagManager::OnAddTagButtonPressed, false) .ToolTipText(LOCTEXT("AddBlocklistTag", "Add Block List Tag")) [ SNew(SImage) .Image(FAppStyle::GetBrush(TEXT("Plus"))) ] ] ]
317 Операция — BlocklistWidget->AddSlot() .AutoHeight() .Padding(-5.0f, 0.0f, 0.0f, 0.0f) [ SNew(SCustomEditorLine) .Length(120.0f) ]
326 Цикл — for (int32 i = 0; i < BlocklistPtr->Num(); ++i)
328   Операция — BlocklistWidget->AddSlot() .AutoHeight() .Padding(0.0f, 10.0f, 0.0f, 5.0f) [ SNew(SPopulationClassTagList) .PopulationClass(PopulationClass) .DetailBuilderPtr(DetailBuilderPtr) .TagIndex(i) .ListPtr(BlocklistPtr) ]
```

<a id="sym-276266"></a>

## SPopulationClassTagManager::OnAddTagButtonPressed

Plugins/Experimental/MutablePopulation/Source/CustomizableObjectPopulationEditor/Private/MuCOPE/CustomizableObjectPopulationClassDetails.cpp, строка 342 · function

```
FReply SPopulationClassTagManager::OnAddTagButtonPressed(bool bIsAllowlist)
```

AST · строки 342–357

```
344 Если (bIsAllowlist)
346   Вызывает AllowlistPtr->Add("")
348 Иначе
350   Вызывает BlocklistPtr->Add("")
353 Вызывает PopulationClass->MarkPackageDirty()
354 Вызывает DetailBuilderPtr->ForceRefreshDetails()
356 Возвращает FReply::Handled()
```

<a id="sym-276267"></a>

## SPopulationClassTagList::Construct

Plugins/Experimental/MutablePopulation/Source/CustomizableObjectPopulationEditor/Private/MuCOPE/CustomizableObjectPopulationClassDetails.cpp, строка 362 · function

```
void SPopulationClassTagList::Construct(const FArguments & InArgs)
```

AST · строки 362–448

```
364 Записывает в PopulationClass значение InArgs._PopulationClass
365 Записывает в DetailBuilderPtr значение InArgs._DetailBuilderPtr
366 Записывает в TagIndex значение InArgs._TagIndex
367 Записывает в ListPtr значение InArgs._ListPtr
368 Записывает в TagValue значение (*ListPtr)[TagIndex]
370 Объявляет — TSharedPtr<FString> SelectedTag;
371 Вызывает AllTags.Empty()
373 Вызывает AllTags.Add(MakeShareable(new FString("None")))
374 Записывает в SelectedTag значение AllTags.Last()
377 Объявляет — bool bTagFound = false;
380 Цикл — for (int32 i = 0; i < PopulationClass->CustomizableObject->GetPrivate()->GetPopulationClassTags().Num(); ++i)
382   Вызывает AllTags.Add(MakeShareable(new FString(PopulationClass->CustomizableObject->GetPrivate()->GetPopulationClassTags()[i])))
384   Если (PopulationClass->CustomizableObject->GetPrivate()->GetPopulationClassTags()[i].Equals(TagValue))
386     Записывает в SelectedTag значение AllTags.Last()
387     Записывает в bTagFound значение true
392 Объявляет — TSharedPtr<SHorizontalBox> Content = SNew(SHorizontalBox);
394 Если (bTagFound)
396   Операция — Content->AddSlot() .Padding(10.0f, 0.0f, 0.0f, 0.0f) .AutoWidth() [ SAssignNew(TagsComboBox, STextComboBox) .OptionsSource(&AllTags) .InitiallySelectedItem(SelectedTag) .OnSelectionChanged(this, &SPopulationClassTagList::OnComboBoxSelectionChanged) ]
406 Иначе
408   Объявляет — FText TagToolTip = LOCTEXT("NoneTagWarning", "The None tag will be ignored.");
410   Если (!TagValue.IsEmpty() && !TagValue.Contains("None"))
413     Записывает в SelectedTag значение MakeShareable(new FString(TagValue))
414     Записывает в TagToolTip значение LOCTEXT("DeletedTagWarning", "This Tag will be ingored, it's None or maybe it has been removed from the CO.")
417   Операция — Content->AddSlot() .Padding(10.0f, 0.0f, 0.0f, 0.0f) .AutoWidth() [ SAssignNew(TagsComboBox, STextComboBox) .OptionsSource(&AllTags) .InitiallySelectedItem(SelectedTag) .OnSelectionChanged(this, &SPopulationClassTagList::OnComboBoxSelectionChanged) .ColorAndOpacity(FSlateColor(FLinearColor::Red)) .ToolTipText(TagToolTip) ]
430 Операция — Content->AddSlot() .AutoWidth() .Padding(5.0f, 0.0f, 0.0f, 0.0f) [ SNew(SButton) .OnClicked(this, &SPopulationClassTagList::OnRemoveTagButtonPressed, TagIndex) .ToolTipText(LOCTEXT("RemoveTag", "Remove Tag")) [ SNew(SImage) .Image(FAppStyle::GetBrush(TEXT("Cross"))) ] ]
444 Операция — ChildSlot [ Content.ToSharedRef() ]
```

<a id="sym-276268"></a>

## SPopulationClassTagList::OnComboBoxSelectionChanged

Plugins/Experimental/MutablePopulation/Source/CustomizableObjectPopulationEditor/Private/MuCOPE/CustomizableObjectPopulationClassDetails.cpp, строка 451 · function

```
void SPopulationClassTagList::OnComboBoxSelectionChanged(TSharedPtr<FString> Selection,ESelectInfo::Type SelectInfo)
```

AST · строки 451–467

```
453 Если (Selection.IsValid())
455   Если (*Selection == "None")
457     Вызывает (*ListPtr)[TagIndex].Empty()
459   Иначе
461     Записывает в (*ListPtr)[TagIndex] значение *Selection
464   Вызывает PopulationClass->MarkPackageDirty()
465   Вызывает DetailBuilderPtr->ForceRefreshDetails()
```

<a id="sym-276269"></a>

## SPopulationClassTagList::OnRemoveTagButtonPressed

Plugins/Experimental/MutablePopulation/Source/CustomizableObjectPopulationEditor/Private/MuCOPE/CustomizableObjectPopulationClassDetails.cpp, строка 470 · function

```
FReply SPopulationClassTagList::OnRemoveTagButtonPressed(int32 Index)
```

AST · строки 470–477

```
472 Вызывает ListPtr->RemoveAt(TagIndex)
473 Вызывает PopulationClass->MarkPackageDirty()
474 Вызывает DetailBuilderPtr->ForceRefreshDetails()
476 Возвращает FReply::Handled()
```

<a id="sym-276270"></a>

## SPopulationClassCharacteristic::Construct

Plugins/Experimental/MutablePopulation/Source/CustomizableObjectPopulationEditor/Private/MuCOPE/CustomizableObjectPopulationClassDetails.cpp, строка 482 · function

```
void SPopulationClassCharacteristic::Construct(const FArguments & InArgs)
```

AST · строки 482–729

```
484 Записывает в PopulationClass значение InArgs._PopulationClass
485 Записывает в DetailBuilderPtr значение InArgs._DetailBuilderPtr
486 Записывает в CharactericticIndex значение InArgs._CharactericticIndex
488 Объявляет — TSharedPtr<FString> SelectedParameter;
489 Вызывает CustomizableObjectParameters.Empty()
491 Вызывает CustomizableObjectParameters.Add(MakeShareable(new FString("None")))
492 Записывает в SelectedParameter значение CustomizableObjectParameters.Last()
494 Объявляет — int32 ParameterIndex = -1;
496 Объявляет — TSet<FString> UsedParameters;
499 Объявляет — bool bParameterDeleted = false;
501 Если (!PopulationClass || !PopulationClass->Characteristics.IsValidIndex(CharactericticIndex))
503   Завершает вызов без значения
507 Цикл — for (int32 i = 0; i < PopulationClass->Characteristics.Num(); ++i)
509   Вызывает UsedParameters.Add(PopulationClass->Characteristics[i].ParameterName)
513 Если (PopulationClass->CustomizableObject)
515   Цикл — for (int32 i = 0; i < PopulationClass->CustomizableObject->GetParameterCount(); ++i)
517     Объявляет — FString ParameterName = PopulationClass->CustomizableObject->GetParameterName(i);
520     Если (!UsedParameters.Contains(ParameterName))
522       Вызывает CustomizableObjectParameters.Add(MakeShareable(new FString(ParameterName)))
526     Если (PopulationClass->Characteristics[CharactericticIndex].ParameterName == ParameterName)
528       Вызывает CustomizableObjectParameters.Add(MakeShareable(new FString(ParameterName)))
529       Записывает в SelectedParameter значение CustomizableObjectParameters.Last()
532       Записывает в ParameterIndex значение i
538 Если (ParameterIndex == -1 && PopulationClass->Characteristics[CharactericticIndex].ParameterName.IsEmpty() == false)
540   Вызывает CustomizableObjectParameters.Add(MakeShareable(new FString(PopulationClass->Characteristics[CharactericticIndex].ParameterName)))
541   Записывает в SelectedParameter значение CustomizableObjectParameters.Last()
542   Записывает в bParameterDeleted значение true
546 Вызывает CustomizableObjectParameters.Sort ( [](const TSharedPtr<FString> A, const TSharedPtr<FString> B) { return (*A).Compare(*B) < 0; } )
555 Записывает в ConstraintsWidgets значение SNew(SVerticalBox)
557 Цикл — for (int32 i = 0; i < PopulationClass->Characteristics[CharactericticIndex].Constraints.Num(); ++i)
559   Операция — ConstraintsWidgets->AddSlot() .AutoHeight() .Padding(10.0f, 5.0f, 0.0f, 5.0f) [ SNew(SCustomEditorLine) .Length(300.0f) ]
567   Операция — ConstraintsWidgets->AddSlot() .AutoHeight() .Padding(0.0f, 0.0f, 0.0f, 5.0f) [ SNew(SPopulationClassConstraint) .PopulationClass(PopulationClass) .DetailBuilderPtr(DetailBuilderPtr) .CharactericticIndex(CharactericticIndex) .ConstraintIndex(i) .ParameterIndex(ParameterIndex) ]
581 Объявляет — TSharedPtr<SHorizontalBox> ConstraintsWidget = SNew(SHorizontalBox);
583 Если (ParameterIndex != -1)
585   Объявляет — bool bAcceptsMulticonstraints = false;
586   Если (PopulationClass->CustomizableObject)
587     Объявляет — const EMutableParameterType CharacteristicType = PopulationClass->CustomizableObject->GetParameterTypeByName(PopulationClass->Characteristics[CharactericticIndex].ParameterName);
588     Записывает в bAcceptsMulticonstraints значение CharacteristicType == EMutableParameterType::Int || CharacteristicType == EMutableParameterType::Float
591   Если (bAcceptsMulticonstraints)
593     Операция — ConstraintsWidget->AddSlot() .AutoWidth() .Padding(0.0f, 3.0f, 0.0f, 0.0f) [ SNew(STextBlock) .Text(FText::FromString(FString::Printf(TEXT("Constraints: %d"), PopulationClass->Characteristics[CharactericticIndex].Constraints.Num()))) .ColorAndOpacity(bParameterDeleted ? FSlateColor(FLinearColor::Red) : (CharactericticIndex % 2 == 0 ? EvenTextColor : OddTextColor)) ]
602     Операция — ConstraintsWidget->AddSlot() .AutoWidth() .Padding(10.0f, 0.0f, 0.0f, 0.0f) [ SNew(SButton) .OnClicked(this, &SPopulationClassCharacteristic::OnAddConstraintButtonPessed) .ToolTipText(LOCTEXT("AddConstraint", "Add a New Constraint")) [ SNew(SImage) .Image(FAppStyle::GetBrush(TEXT("Plus"))) ] ]
616 Иначе
618   Если (bParameterDeleted)
620     Операция — ConstraintsWidgets->AddSlot() .AutoHeight() .Padding(0.0f, 0.0f, 0.0f, 5.0f) [ SNew(STextBlock) .Text(FText::FromString(FString::Printf(TEXT("This Parameter has been deleted from the CO.")))) .ColorAndOpacity(FSlateColor(FLinearColor(0.9f, 0.2f, 0.2f, 1.0f))) ]
629   Иначе
632     Если (CustomizableObjectParameters.Num() == 1)
634       Операция — ConstraintsWidgets->AddSlot() .AutoHeight() .Padding(0.0f, 0.0f, 0.0f, 5.0f) [ SNew(STextBlock) .Text(FText::FromString(FString::Printf(TEXT("There are no more parameters to modify")))) .ColorAndOpacity(FSlateColor(FLinearColor(0.9f, 0.2f, 0.2f, 1.0f))) ]
643     Иначе
645       Операция — ConstraintsWidgets->AddSlot() .AutoHeight() .Padding(0.0f, 5.0f, 0.0f, 0.0f) [ SNew(STextBlock) .Text(LOCTEXT("NoParameterSelectedText", "Select a Parameter to add a Constraint")) ]
657 Операция — ChildSlot [ SNew(SVerticalBox) + SVerticalBox::Slot() .AutoHeight() .Padding(0.0f, 15.0f, 0.0f, 0.0f) [ SNew(SHorizontalBox) + SHorizontalBox::Slot() .AutoWidth() .Padding(0.0f, 3.0f, 0.0f, 0.0f) [ SNew(STextBlock) .Text(FText::FromString(FString::Printf(TEXT("Characteristic %d - Parameter:"), CharactericticIndex+1))) .ColorAndOpacity(bParameterDeleted ? FSlateColor(FLinearColor::Red) : (CharactericticIndex % 2 == 0 ? EvenTextColor : OddTextColor)) ] + SHorizontalBox::Slot() .AutoWidth() .Padding(5.0f, 0.0f, 0.0f, 0.0f) [ SNew(STextComboBox) .OptionsSource(&CustomizableObjectParameters) .InitiallySelectedItem(SelectedParameter) .OnSelectionChanged(this, &SPopulationClassCharacteristic::OnParameterSelectionChanged) ] + SHorizontalBox::Slot() .AutoWidth() .Padding(10.0f, 0.0f, 0.0f, 0.0f) [ SNew(SButton) .ToolTipText(LOCTEXT("RemoveCharacteristic", "Remove Characteristic")) .OnClicked(this, &SPopulationClassCharacteristic::OnRemoveCharacteristicButtonPressed) [ SNew(SImage) .Image(FAppStyle::GetBrush(TEXT("Cross"))) ] ] + SHorizontalBox::Slot() .Padding(10.0f, 8.0f, 0.0f, 0.0f) [ SNew(SCustomEditorLine) .LineColor(bParameterDeleted ? FColor::Red : (CharactericticIndex % 2 == 0 ? EvenLineColor : OddLineColor)) ] ] +SVerticalBox::Slot() .AutoHeight() .Padding(15.0f, 5.0f, 0.0f, 0.0f) [ ConstraintsWidget.ToSharedRef() ] + SVerticalBox::Slot() .Padding(30.0f, 5.0f, 0.0f, 5.0f) .AutoHeight() [ ConstraintsWidgets.ToSharedRef() ] + SVerticalBox::Slot() .Padding(0.0f, 0.0f, 0.0f, 5.0f) .AutoHeight() [ SNew(SCustomEditorLine) .LineColor(bParameterDeleted ? FColor::Red : (CharactericticIndex % 2 == 0 ? EvenLineColor : OddLineColor)) ] ]
```

<a id="sym-276271"></a>

## SPopulationClassCharacteristic::Construct::__anon4214f9c40102

Plugins/Experimental/MutablePopulation/Source/CustomizableObjectPopulationEditor/Private/MuCOPE/CustomizableObjectPopulationClassDetails.cpp, строка 549 · function

```
SPopulationClassCharacteristic::Construct::__anon4214f9c40102(const TSharedPtr<FString> A, const TSharedPtr<FString> B)
```

Лямбда AST · строки 549–551

```
548 Захват лямбды — []
550 Возвращает (*A).Compare(*B) < 0
```

<a id="sym-276272"></a>

## SPopulationClassCharacteristic::OnParameterSelectionChanged

Plugins/Experimental/MutablePopulation/Source/CustomizableObjectPopulationEditor/Private/MuCOPE/CustomizableObjectPopulationClassDetails.cpp, строка 732 · function

```
void SPopulationClassCharacteristic::OnParameterSelectionChanged(TSharedPtr<FString> Selection,ESelectInfo::Type SelectInfo)
```

AST · строки 732–744

```
734 Если (Selection.IsValid())
736   Записывает в PopulationClass->Characteristics[CharactericticIndex].ParameterName значение *Selection
739   Записывает в PopulationClass->Characteristics[CharactericticIndex].Constraints[0].Type значение EPopulationConstraintType::NONE
741   Вызывает PopulationClass->MarkPackageDirty()
742   Вызывает DetailBuilderPtr->ForceRefreshDetails()
```

<a id="sym-276273"></a>

## SPopulationClassCharacteristic::OnAddConstraintButtonPessed

Plugins/Experimental/MutablePopulation/Source/CustomizableObjectPopulationEditor/Private/MuCOPE/CustomizableObjectPopulationClassDetails.cpp, строка 747 · function

```
FReply SPopulationClassCharacteristic::OnAddConstraintButtonPessed()
```

AST · строки 747–754

```
749 Вызывает PopulationClass->Characteristics[CharactericticIndex].Constraints.Add(FCustomizableObjectPopulationConstraint())
750 Вызывает PopulationClass->MarkPackageDirty()
751 Вызывает DetailBuilderPtr->ForceRefreshDetails()
753 Возвращает FReply::Handled()
```

<a id="sym-276274"></a>

## SPopulationClassCharacteristic::OnRemoveCharacteristicButtonPressed

Plugins/Experimental/MutablePopulation/Source/CustomizableObjectPopulationEditor/Private/MuCOPE/CustomizableObjectPopulationClassDetails.cpp, строка 757 · function

```
FReply SPopulationClassCharacteristic::OnRemoveCharacteristicButtonPressed()
```

AST · строки 757–764

```
759 Вызывает PopulationClass->Characteristics.RemoveAt(CharactericticIndex)
760 Вызывает PopulationClass->MarkPackageDirty()
761 Вызывает DetailBuilderPtr->ForceRefreshDetails()
763 Возвращает FReply::Handled()
```

<a id="sym-276275"></a>

## SPopulationClassConstraint::Construct

Plugins/Experimental/MutablePopulation/Source/CustomizableObjectPopulationEditor/Private/MuCOPE/CustomizableObjectPopulationClassDetails.cpp, строка 769 · function

```
void SPopulationClassConstraint::Construct(const FArguments & InArgs)
```

AST · строки 769–917

```
771 Записывает в PopulationClass значение InArgs._PopulationClass
772 Записывает в DetailBuilderPtr значение InArgs._DetailBuilderPtr
773 Записывает в CharactericticIndex значение InArgs._CharactericticIndex
774 Записывает в ConstraintIndex значение InArgs._ConstraintIndex
775 Записывает в ParameterIndex значение InArgs._ParameterIndex
778 Вызывает BuildBoolWidget()
779 Вызывает BuildDiscreteWidget()
780 Вызывает BuildTagWidget()
781 Вызывает BuildRangeWidget()
782 Вызывает BuildCurveWidget()
783 Вызывает BuildDiscreteColorWidget()
785 Если (ParameterIndex > -1)
787   Объявляет — const bool multiConstraint = PopulationClass->Characteristics[CharactericticIndex].Constraints.Num() > 1;
788   Операция — ChildSlot [ SNew(SVerticalBox) + SVerticalBox::Slot() .AutoHeight() .Padding(10.0f, 5.0f, 0.0f, 0.0f) [ SNew(SHorizontalBox) + SHorizontalBox::Slot() .AutoWidth() .Padding(0.0f, 3.0f, 0.0f, 0.0f) [ SNew(STextBlock) .Text(LOCTEXT("ConstraintType", "Constraint Type: ")) .ColorAndOpacity(CharactericticIndex % 2 == 0 ? EvenTextColor : OddTextColor) .Visibility(multiConstraint ? EVisibility::Collapsed : EVisibility::Visible) ] + SHorizontalBox::Slot() .AutoWidth() .Padding(0.0f, 3.0f, 0.0f, 0.0f) [ SNew(STextBlock) .Text(FText::FromString(FString::Printf(TEXT("Constraint %d - Type: "), ConstraintIndex + 1))) .ColorAndOpacity(CharactericticIndex % 2 == 0 ? EvenTextColor : OddTextColor) .Visibility(multiConstraint ? EVisibility::Visible : EVisibility::Collapsed) ] + SHorizontalBox::Slot() .AutoWidth() .Padding(5.0f, 0.0f, 0.0f, 0.0f) [ SAssignNew(ConstraintTypesComboBox, SComboBox<TSharedPtr<EPopulationConstraintType>>) .OptionsSource(&ConstraintTypes) .OnGenerateWidget(this, &SPopulationClassConstraint::OnContraintTypeGenerateWidget) .OnSelectionChanged(this, &SPopulationClassConstraint::OnComboBoxSelectionChanged) [ SNew(STextBlock) .Text(this, &SPopulationClassConstraint::ComboBoxSelectionLabel) ] ] + SHorizontalBox::Slot() .AutoWidth() .Padding(0.0f, 3.0f, 0.0f, 0.0f) [ SNew(STextBlock) .Text(LOCTEXT("ConstraintWeight", " - Weight: ")) .ColorAndOpacity(CharactericticIndex % 2 == 0 ? EvenTextColor : OddTextColor) .Visibility(multiConstraint ? EVisibility::Visible : EVisibility::Collapsed) ] + SHorizontalBox::Slot() .AutoWidth() .Padding(5.0f, 0.0f, 0.0f, 0.0f) [ SNew(SSpinBox<int32>) .Value_Lambda([this]() { return PopulationClass->Characteristics[CharactericticIndex].Constraints[ConstraintIndex].ConstraintWeight; }) .OnValueCommitted_Lambda([this](int32 InValue, ETextCommit::Type InCommitType) { PopulationClass->Characteristics[CharactericticIndex].Constraints[ConstraintIndex].ConstraintWeight = InValue; PopulationClass->MarkPackageDirty(); }) .OnValueChanged_Lambda([this](int32 InValue) { PopulationClass->Characteristics[CharactericticIndex].Constraints[ConstraintIndex].ConstraintWeight = InValue; PopulationClass->MarkPackageDirty(); }) .MinValue(1) .MaxValue(100) .ClearKeyboardFocusOnCommit(true) .MinDesiredWidth(30.0f) .Visibility(multiConstraint ? EVisibility::Visible : EVisibility::Collapsed) ] + SHorizontalBox::Slot() .AutoWidth() .Padding(10.0f, 0.0f, 0.0f, 0.0f) [ SNew(SButton) .ToolTipText(LOCTEXT("RemoveConstraint", "Remove Constraint")) .OnClicked(this, &SPopulationClassConstraint::OnRemoveConstraintButtonPressed) .Visibility(multiConstraint ? EVisibility::Visible : EVisibility::Collapsed) [ SNew(SImage) .Image(FAppStyle::GetBrush(TEXT("Cross"))) ] ] ] + SVerticalBox::Slot() .AutoHeight() .Padding(10.0f, 5.0f, 0.0f, 5.0f) [ BoolWidget.ToSharedRef() ] + SVerticalBox::Slot() .AutoHeight() .Padding(10.0f, 5.0f, 0.0f, 5.0f) [ DiscreteWidget.ToSharedRef() ] + SVerticalBox::Slot() .AutoHeight() .Padding(10.0f, 5.0f, 0.0f, 5.0f) [ TagWidget.ToSharedRef() ] + SVerticalBox::Slot() .AutoHeight() .Padding(10.0f, 5.0f, 0.0f, 5.0f) [ RangeWidget.ToSharedRef() ] + SVerticalBox::Slot() .AutoHeight() .Padding(10.0f, 5.0f, 0.0f, 5.0f) [ CurveWidget.ToSharedRef() ] + SVerticalBox::Slot() .AutoHeight() .Padding(10.0f, 5.0f, 0.0f, 5.0f) [ DiscreteColorWidget.ToSharedRef() ] ]
913   Вызывает FillConstraintTypesOptions()
914   Вызывает FillConstraintTypesStringOptions()
915   Вызывает SetVisibilityCustom()
```

<a id="sym-276276"></a>

## SPopulationClassConstraint::Construct::__anon4214f9c40202

Plugins/Experimental/MutablePopulation/Source/CustomizableObjectPopulationEditor/Private/MuCOPE/CustomizableObjectPopulationClassDetails.cpp, строка 845 · function

```
SPopulationClassConstraint::Construct::__anon4214f9c40202()
```

Лямбда AST · строки 845–845

```
845 Захват лямбды — [this]
845 Возвращает PopulationClass->Characteristics[CharactericticIndex].Constraints[ConstraintIndex].ConstraintWeight
```

<a id="sym-276277"></a>

## SPopulationClassConstraint::Construct::__anon4214f9c40302

Plugins/Experimental/MutablePopulation/Source/CustomizableObjectPopulationEditor/Private/MuCOPE/CustomizableObjectPopulationClassDetails.cpp, строка 846 · function

```
SPopulationClassConstraint::Construct::__anon4214f9c40302(int32 InValue, ETextCommit::Type InCommitType)
```

Лямбда AST · строки 846–846

```
846 Захват лямбды — [this]
846 Записывает в PopulationClass->Characteristics[CharactericticIndex].Constraints[ConstraintIndex].ConstraintWeight значение InValue
846 Вызывает PopulationClass->MarkPackageDirty()
```

<a id="sym-276278"></a>

## SPopulationClassConstraint::Construct::__anon4214f9c40402

Plugins/Experimental/MutablePopulation/Source/CustomizableObjectPopulationEditor/Private/MuCOPE/CustomizableObjectPopulationClassDetails.cpp, строка 847 · function

```
SPopulationClassConstraint::Construct::__anon4214f9c40402(int32 InValue)
```

Лямбда AST · строки 847–847

```
847 Захват лямбды — [this]
847 Записывает в PopulationClass->Characteristics[CharactericticIndex].Constraints[ConstraintIndex].ConstraintWeight значение InValue
847 Вызывает PopulationClass->MarkPackageDirty()
```

<a id="sym-276279"></a>

## SPopulationClassConstraint::FillConstraintTypesOptions

Plugins/Experimental/MutablePopulation/Source/CustomizableObjectPopulationEditor/Private/MuCOPE/CustomizableObjectPopulationClassDetails.cpp, строка 920 · function

```
void SPopulationClassConstraint::FillConstraintTypesOptions()
```

AST · строки 920–932

```
922 Вызывает ConstraintTypes.Empty()
923 Объявляет — TArray<EPopulationConstraintType> Types = GetConstrinatTypes();
924 Перебор — for (EPopulationConstraintType Type : Types)
926   Вызывает ConstraintTypes.Add(MakeShareable(new EPopulationConstraintType(Type)))
927   Если (PopulationClass->Characteristics[CharactericticIndex].Constraints[ConstraintIndex].Type == Type)
929     Вызывает ConstraintTypesComboBox->SetSelectedItem(ConstraintTypes.Last())
```

<a id="sym-276280"></a>

## SPopulationClassConstraint::GetConstrinatTypes

Plugins/Experimental/MutablePopulation/Source/CustomizableObjectPopulationEditor/Private/MuCOPE/CustomizableObjectPopulationClassDetails.cpp, строка 935 · function

```
TArray<EPopulationConstraintType> SPopulationClassConstraint::GetConstrinatTypes()
```

AST · строки 935–958

```
937 Выбор ветви — switch (PopulationClass->CustomizableObject->GetPrivate()->GetParameterType(ParameterIndex))
939   Ветка EMutableParameterType::None
940     Выходит из ближайшего цикла или switch — break;
941   Ветка EMutableParameterType::Bool
942     Возвращает { EPopulationConstraintType::BOOL, EPopulationConstraintType::TAG }
943   Ветка EMutableParameterType::Int
944     Возвращает { EPopulationConstraintType::DISCRETE, EPopulationConstraintType::TAG }
945   Ветка EMutableParameterType::Float
946     Возвращает { EPopulationConstraintType::DISCRETE_FLOAT, EPopulationConstraintType::RANGE, EPopulationConstraintType::CURVE}
947   Ветка EMutableParameterType::Color
948     Возвращает { EPopulationConstraintType::CURVE_COLOR, EPopulationConstraintType::DISCRETE_COLOR }
949   Ветка EMutableParameterType::Projector
951   Ветка EMutableParameterType::Texture
953   Ветка default
954     Выходит из ближайшего цикла или switch — break;
957 Возвращает {}
```

<a id="sym-276281"></a>

## SPopulationClassConstraint::FillConstraintTypesStringOptions

Plugins/Experimental/MutablePopulation/Source/CustomizableObjectPopulationEditor/Private/MuCOPE/CustomizableObjectPopulationClassDetails.cpp, строка 961 · function

```
void SPopulationClassConstraint::FillConstraintTypesStringOptions()
```

AST · строки 961–973

```
963 Вызывает ConstraintTypesStrings.Empty()
964 Вызывает ConstraintTypesStrings.Add(EPopulationConstraintType::NONE, "None")
965 Вызывает ConstraintTypesStrings.Add(EPopulationConstraintType::BOOL, "Bool")
966 Вызывает ConstraintTypesStrings.Add(EPopulationConstraintType::DISCRETE, "Discrete")
967 Вызывает ConstraintTypesStrings.Add(EPopulationConstraintType::DISCRETE_FLOAT, "Discrete")
968 Вызывает ConstraintTypesStrings.Add(EPopulationConstraintType::DISCRETE_COLOR, "Discrete")
969 Вызывает ConstraintTypesStrings.Add(EPopulationConstraintType::TAG, "Tag")
970 Вызывает ConstraintTypesStrings.Add(EPopulationConstraintType::RANGE, "Range")
971 Вызывает ConstraintTypesStrings.Add(EPopulationConstraintType::CURVE, "Curve")
972 Вызывает ConstraintTypesStrings.Add(EPopulationConstraintType::CURVE_COLOR, "Curve")
```

<a id="sym-276282"></a>

## SPopulationClassConstraint::OnContraintTypeGenerateWidget

Plugins/Experimental/MutablePopulation/Source/CustomizableObjectPopulationEditor/Private/MuCOPE/CustomizableObjectPopulationClassDetails.cpp, строка 976 · function

```
TSharedRef<SWidget> SPopulationClassConstraint::OnContraintTypeGenerateWidget(const TSharedPtr<EPopulationConstraintType> InMode) const
```

AST · строки 976–979

```
978 Возвращает SNew(STextBlock).Text(FText::FromString(ConstraintTypesStrings[*InMode]))
```

<a id="sym-276283"></a>

## SPopulationClassConstraint::OnComboBoxSelectionChanged

Plugins/Experimental/MutablePopulation/Source/CustomizableObjectPopulationEditor/Private/MuCOPE/CustomizableObjectPopulationClassDetails.cpp, строка 982 · function

```
void SPopulationClassConstraint::OnComboBoxSelectionChanged(const TSharedPtr<EPopulationConstraintType> InSelectedMode,ESelectInfo::Type SelectInfo)
```

AST · строки 982–995

```
984 Если (InSelectedMode.IsValid())
986   Записывает в PopulationClass->Characteristics[CharactericticIndex].Constraints[ConstraintIndex].Type значение *InSelectedMode
987   Вызывает SetVisibilityCustom()
989   Если (SelectInfo == ESelectInfo::OnMouseClick)
991     Вызывает DetailBuilderPtr->ForceRefreshDetails()
992     Вызывает PopulationClass->MarkPackageDirty()
```

<a id="sym-276284"></a>

## SPopulationClassConstraint::ComboBoxSelectionLabel

Plugins/Experimental/MutablePopulation/Source/CustomizableObjectPopulationEditor/Private/MuCOPE/CustomizableObjectPopulationClassDetails.cpp, строка 998 · function

```
FText SPopulationClassConstraint::ComboBoxSelectionLabel() const
```

AST · строки 998–1006

```
1000 Если (ConstraintTypesComboBox->GetSelectedItem().IsValid())
1002   Возвращает FText::FromString(ConstraintTypesStrings[*ConstraintTypesComboBox->GetSelectedItem()])
1005 Возвращает FText()
```

<a id="sym-276285"></a>

## SPopulationClassConstraint::OnRemoveConstraintButtonPressed

Plugins/Experimental/MutablePopulation/Source/CustomizableObjectPopulationEditor/Private/MuCOPE/CustomizableObjectPopulationClassDetails.cpp, строка 1009 · function

```
FReply SPopulationClassConstraint::OnRemoveConstraintButtonPressed()
```

AST · строки 1009–1016

```
1011 Вызывает PopulationClass->Characteristics[CharactericticIndex].Constraints.RemoveAt(ConstraintIndex)
1012 Вызывает PopulationClass->MarkPackageDirty()
1013 Вызывает DetailBuilderPtr->ForceRefreshDetails()
1015 Возвращает FReply::Handled()
```

<a id="sym-276286"></a>

## SPopulationClassConstraint::BuildBoolWidget

Plugins/Experimental/MutablePopulation/Source/CustomizableObjectPopulationEditor/Private/MuCOPE/CustomizableObjectPopulationClassDetails.cpp, строка 1019 · function

```
void SPopulationClassConstraint::BuildBoolWidget()
```

AST · строки 1019–1087

```
1021 Записывает в BoolWidget значение SNew(SVerticalBox)
1022 Операция — BoolWidget->AddSlot() [ SNew(SHorizontalBox) + SHorizontalBox::Slot() .AutoWidth() .Padding(0.0f, 3.0f, 0.0f, 0.0f) [ SNew(STextBlock) .Text(LOCTEXT("BoolTrueWeight", "True Weight:")) .ColorAndOpacity(CharactericticIndex % 2 == 0 ? EvenTextColor : OddTextColor) ] + SHorizontalBox::Slot() .AutoWidth() .Padding(5.0f, 0.0f, 0.0f, 0.0f) [ SNew(SSpinBox<int32>) .Value_Lambda([this]() { return PopulationClass->Characteristics[CharactericticIndex].Constraints[ConstraintIndex].TrueWeight; }) .OnValueCommitted_Lambda([this](int32 InValue, ETextCommit::Type InCommitType) { PopulationClass->Characteristics[CharactericticIndex].Constraints[ConstraintIndex].TrueWeight = InValue; PopulationClass->MarkPackageDirty(); }) .OnValueChanged_Lambda([this](int32 InValue) { PopulationClass->Characteristics[CharactericticIndex].Constraints[ConstraintIndex].TrueWeight = InValue; PopulationClass->MarkPackageDirty(); }) .MinValue(0) .MaxValue(100) .ClearKeyboardFocusOnCommit(true) .MinDesiredWidth(50.0f) ] + SHorizontalBox::Slot() .AutoWidth() .Padding(5.0f, 3.0f, 0.0f, 0.0f) [ SNew(STextBlock) .Text(LOCTEXT("BoolFalseWeight", "False Weight:")) .ColorAndOpacity(CharactericticIndex % 2 == 0 ? EvenTextColor : OddTextColor) ] + SHorizontalBox::Slot() .AutoWidth() .Padding(5.0f, 0.0f, 0.0f, 0.0f) [ SNew(SSpinBox<int32>) .Value_Lambda([this]() { return PopulationClass->Characteristics[CharactericticIndex].Constraints[ConstraintIndex].FalseWeight; }) .OnValueCommitted_Lambda([this](int32 InValue, ETextCommit::Type InCommitType) { PopulationClass->Characteristics[CharactericticIndex].Constraints[ConstraintIndex].FalseWeight = InValue; PopulationClass->MarkPackageDirty(); }) .OnValueChanged_Lambda([this](int32 InValue) { PopulationClass->Characteristics[CharactericticIndex].Constraints[ConstraintIndex].FalseWeight = InValue; PopulationClass->MarkPackageDirty(); }) .MinValue(0) .MaxValue(100) .ClearKeyboardFocusOnCommit(true) .MinDesiredWidth(50.0f) ] ]
```

<a id="sym-276287"></a>

## SPopulationClassConstraint::BuildBoolWidget::__anon4214f9c40502

Plugins/Experimental/MutablePopulation/Source/CustomizableObjectPopulationEditor/Private/MuCOPE/CustomizableObjectPopulationClassDetails.cpp, строка 1039 · function

```
SPopulationClassConstraint::BuildBoolWidget::__anon4214f9c40502()
```

Лямбда AST · строки 1039–1039

```
1039 Захват лямбды — [this]
1039 Возвращает PopulationClass->Characteristics[CharactericticIndex].Constraints[ConstraintIndex].TrueWeight
```

<a id="sym-276288"></a>

## SPopulationClassConstraint::BuildBoolWidget::__anon4214f9c40602

Plugins/Experimental/MutablePopulation/Source/CustomizableObjectPopulationEditor/Private/MuCOPE/CustomizableObjectPopulationClassDetails.cpp, строка 1041 · function

```
SPopulationClassConstraint::BuildBoolWidget::__anon4214f9c40602(int32 InValue, ETextCommit::Type InCommitType)
```

Лямбда AST · строки 1041–1044

```
1040 Захват лямбды — [this]
1042 Записывает в PopulationClass->Characteristics[CharactericticIndex].Constraints[ConstraintIndex].TrueWeight значение InValue
1043 Вызывает PopulationClass->MarkPackageDirty()
```

<a id="sym-276289"></a>

## SPopulationClassConstraint::BuildBoolWidget::__anon4214f9c40702

Plugins/Experimental/MutablePopulation/Source/CustomizableObjectPopulationEditor/Private/MuCOPE/CustomizableObjectPopulationClassDetails.cpp, строка 1046 · function

```
SPopulationClassConstraint::BuildBoolWidget::__anon4214f9c40702(int32 InValue)
```

Лямбда AST · строки 1046–1049

```
1045 Захват лямбды — [this]
1047 Записывает в PopulationClass->Characteristics[CharactericticIndex].Constraints[ConstraintIndex].TrueWeight значение InValue
1048 Вызывает PopulationClass->MarkPackageDirty()
```

<a id="sym-276290"></a>

## SPopulationClassConstraint::BuildBoolWidget::__anon4214f9c40802

Plugins/Experimental/MutablePopulation/Source/CustomizableObjectPopulationEditor/Private/MuCOPE/CustomizableObjectPopulationClassDetails.cpp, строка 1070 · function

```
SPopulationClassConstraint::BuildBoolWidget::__anon4214f9c40802()
```

Лямбда AST · строки 1070–1070

```
1070 Захват лямбды — [this]
1070 Возвращает PopulationClass->Characteristics[CharactericticIndex].Constraints[ConstraintIndex].FalseWeight
```

<a id="sym-276291"></a>

## SPopulationClassConstraint::BuildBoolWidget::__anon4214f9c40902

Plugins/Experimental/MutablePopulation/Source/CustomizableObjectPopulationEditor/Private/MuCOPE/CustomizableObjectPopulationClassDetails.cpp, строка 1072 · function

```
SPopulationClassConstraint::BuildBoolWidget::__anon4214f9c40902(int32 InValue, ETextCommit::Type InCommitType)
```

Лямбда AST · строки 1072–1075

```
1071 Захват лямбды — [this]
1073 Записывает в PopulationClass->Characteristics[CharactericticIndex].Constraints[ConstraintIndex].FalseWeight значение InValue
1074 Вызывает PopulationClass->MarkPackageDirty()
```

<a id="sym-276292"></a>

## SPopulationClassConstraint::BuildBoolWidget::__anon4214f9c40a02

Plugins/Experimental/MutablePopulation/Source/CustomizableObjectPopulationEditor/Private/MuCOPE/CustomizableObjectPopulationClassDetails.cpp, строка 1077 · function

```
SPopulationClassConstraint::BuildBoolWidget::__anon4214f9c40a02(int32 InValue)
```

Лямбда AST · строки 1077–1080

```
1076 Захват лямбды — [this]
1078 Записывает в PopulationClass->Characteristics[CharactericticIndex].Constraints[ConstraintIndex].FalseWeight значение InValue
1079 Вызывает PopulationClass->MarkPackageDirty()
```

<a id="sym-276293"></a>

## SPopulationClassConstraint::BuildDiscreteWidget

Plugins/Experimental/MutablePopulation/Source/CustomizableObjectPopulationEditor/Private/MuCOPE/CustomizableObjectPopulationClassDetails.cpp, строка 1090 · function

```
void SPopulationClassConstraint::BuildDiscreteWidget()
```

AST · строки 1090–1171

```
1092 Записывает в DiscreteWidget значение SNew(SVerticalBox)
1132 Если (ParameterIndex > -1 && PopulationClass->CustomizableObject->GetPrivate()->GetEnumParameterNumValues(ParameterIndex) > 0)
1134   Вызывает ParameterOptions.Empty()
1136   Операция — DiscreteWidget->AddSlot() .AutoHeight() .Padding(0.0f, 5.0f, 0.0f, 0.0f) [ SNew(SHorizontalBox) + SHorizontalBox::Slot() .AutoWidth() .Padding(0.0f,3.0f,0.0f,0.0f) [ SNew(STextBlock) .Text(LOCTEXT("DiscreteValue", "Discrete Value")) .ColorAndOpacity(CharactericticIndex % 2 == 0 ? EvenTextColor : OddTextColor) ] + SHorizontalBox::Slot() .AutoWidth() .Padding(5.0f, 0.0f, 0.0f, 0.0f) [ SAssignNew(ParameterOptionsComboBox, STextComboBox) .OptionsSource(&ParameterOptions) .OnSelectionChanged(this,&SPopulationClassConstraint::OnParameterOptionComboBoxSelectionChanged) ] ]
1160   Цикл — for (int i = 0; i < PopulationClass->CustomizableObject->GetPrivate()->GetEnumParameterNumValues(ParameterIndex); ++i)
1162     Объявляет — FString ParameterOption = PopulationClass->CustomizableObject->GetPrivate()->GetIntParameterAvailableOption(ParameterIndex, i);
1164     Вызывает ParameterOptions.Add(MakeShareable(new FString(ParameterOption)))
1165     Если (ParameterOption == PopulationClass->Characteristics[CharactericticIndex].Constraints[ConstraintIndex].DiscreteValue)
1167       Вызывает ParameterOptionsComboBox->SetSelectedItem(ParameterOptions.Last())
```

<a id="sym-276294"></a>

## SPopulationClassConstraint::OnParameterOptionComboBoxSelectionChanged

Plugins/Experimental/MutablePopulation/Source/CustomizableObjectPopulationEditor/Private/MuCOPE/CustomizableObjectPopulationClassDetails.cpp, строка 1174 · function

```
void SPopulationClassConstraint::OnParameterOptionComboBoxSelectionChanged(TSharedPtr<FString> Selection,ESelectInfo::Type SelectInfo)
```

AST · строки 1174–1186

```
1176 Если (Selection.IsValid())
1178   Вызывает ParameterOptionsComboBox->SetSelectedItem(Selection)
1179   Записывает в PopulationClass->Characteristics[CharactericticIndex].Constraints[ConstraintIndex].DiscreteValue значение *Selection
1181   Если (SelectInfo == ESelectInfo::OnMouseClick)
1183     Вызывает PopulationClass->MarkPackageDirty()
```

<a id="sym-276295"></a>

## SPopulationClassConstraint::BuildTagWidget

Plugins/Experimental/MutablePopulation/Source/CustomizableObjectPopulationEditor/Private/MuCOPE/CustomizableObjectPopulationClassDetails.cpp, строка 1189 · function

```
void SPopulationClassConstraint::BuildTagWidget()
```

AST · строки 1189–1255

```
1191 Записывает в TagWidget значение SNew(SVerticalBox)
1194 Операция — TagWidget->AddSlot() .AutoHeight() [ SNew(SPopulationClassTagManager) .PopulationClass(PopulationClass) .DetailBuilderPtr(DetailBuilderPtr) .AllowlistPtr(&PopulationClass->Characteristics[CharactericticIndex].Constraints[ConstraintIndex].Allowlist) .BlocklistPtr(&PopulationClass->Characteristics[CharactericticIndex].Constraints[ConstraintIndex].Blocklist) ]
```

<a id="sym-276296"></a>

## SPopulationClassConstraint::BuildRangeWidget

Plugins/Experimental/MutablePopulation/Source/CustomizableObjectPopulationEditor/Private/MuCOPE/CustomizableObjectPopulationClassDetails.cpp, строка 1258 · function

```
void SPopulationClassConstraint::BuildRangeWidget()
```

AST · строки 1258–1324

```
1260 Записывает в RangeWidget значение SNew(SVerticalBox)
1262 Объявляет — bool bDiscrete = PopulationClass->Characteristics[CharactericticIndex].Constraints[ConstraintIndex].Type == EPopulationConstraintType::DISCRETE_FLOAT;
1265 Если (ParameterIndex >=0 && PopulationClass->CustomizableObject && PopulationClass->CustomizableObjectInstance)
1267   Операция — RangeWidget->AddSlot() .AutoHeight() .Padding(0.0f, 10.0f, 0.0f, 5.0f) [ SNew(SRangeSquare) .Ranges(&PopulationClass->Characteristics[CharactericticIndex].Constraints[ConstraintIndex].Ranges) .bDiscrete(bDiscrete) ]
1277 Если (!bDiscrete)
1279   Операция — RangeWidget->AddSlot() .AutoHeight() .Padding(0.0f, 10.0f, 0.0f, 0.0f) [ SNew(SHorizontalBox) + SHorizontalBox::Slot() .AutoWidth() [ SNew(SButton) .Text(LOCTEXT("AddRangeButtonText", "Add Range")) .OnClicked(this, &SPopulationClassConstraint::OnAddRangeButtonPressed) ] ]
1293   Цикл — for (int32 i = 0; i < PopulationClass->Characteristics[CharactericticIndex].Constraints[ConstraintIndex].Ranges.Num(); ++i)
1295     Операция — RangeWidget->AddSlot() .AutoHeight() .Padding(0.0f, 10.0f, 0.0f, 0.0f) [ SNew(SRangeWidget) .PopulationClass(PopulationClass) .DetailBuilderPtr(DetailBuilderPtr) .CharactericticIndex(CharactericticIndex) .ConstraintIndex(ConstraintIndex) .RangeIndex(i) ]
1309 Иначе
1309   Если (PopulationClass->Characteristics[CharactericticIndex].Constraints[ConstraintIndex].Type == EPopulationConstraintType::DISCRETE_FLOAT)
1311     Операция — RangeWidget->AddSlot() .AutoHeight() .Padding(0.0f, 10.0f, 0.0f, 0.0f) [ SNew(SRangeWidget) .PopulationClass(PopulationClass) .DetailBuilderPtr(DetailBuilderPtr) .CharactericticIndex(CharactericticIndex) .ConstraintIndex(ConstraintIndex) .RangeIndex(0) .bDiscrete(true) ]
```

<a id="sym-276297"></a>

## SPopulationClassConstraint::BuildCurveWidget

Plugins/Experimental/MutablePopulation/Source/CustomizableObjectPopulationEditor/Private/MuCOPE/CustomizableObjectPopulationClassDetails.cpp, строка 1327 · function

```
void SPopulationClassConstraint::BuildCurveWidget()
```

AST · строки 1327–1415

```
1329 Записывает в CurveWidget значение SNew(SVerticalBox)
1330 Операция — CurveWidget->AddSlot() [ SNew(SHorizontalBox) + SHorizontalBox::Slot() .AutoWidth() .Padding(0.0f, 5.0f, 0.0f, 0.0f) [ SNew(STextBlock) .Text(LOCTEXT("CurveAssetText", "Curve Asset:")) .ColorAndOpacity(CharactericticIndex % 2 == 0 ? EvenTextColor : OddTextColor) ] + SHorizontalBox::Slot() .AutoWidth() .Padding(5.0f, 0.0f, 0.0f, 0.0f) [ SNew(SObjectPropertyEntryBox) .AllowedClass(UCurveBase::StaticClass()) .OnObjectChanged(this, &SPopulationClassConstraint::OnSelectCurveAsset) .ObjectPath(PopulationClass->Characteristics[CharactericticIndex].Constraints[ConstraintIndex].Curve->GetPathName()) .ForceVolatile(true) .DisplayThumbnail(true) ] + SHorizontalBox::Slot() .AutoWidth() .Padding(0.0f, 3.0f, 0.0f, 0.0f) [ SNew(SButton) .Text(LOCTEXT("ShowCurveAsset", "Open in Editor")) .OnClicked_Lambda([this]() { if (PopulationClass->Characteristics[CharactericticIndex].Constraints[ConstraintIndex].Curve) { PopulationClass->EditorCurve = PopulationClass->Characteristics[CharactericticIndex].Constraints[ConstraintIndex].Curve; } return FReply::Handled(); } ) ] ]
1374 Если (ConstraintTypesComboBox.IsValid() && ConstraintTypesComboBox->GetSelectedItem().IsValid())
1376   Объявляет — EPopulationConstraintType type = *ConstraintTypesComboBox->GetSelectedItem();
1377   Объявляет — UCurveLinearColor* Curve = Cast<UCurveLinearColor>(PopulationClass->Characteristics[CharactericticIndex].Constraints[ConstraintIndex].Curve);
1378   Если (Curve && type == EPopulationConstraintType::CURVE)
1380     Вызывает ColorOptions.Empty()
1381     Вызывает ColorOptions.Add(MakeShareable(new FString("R")))
1382     Вызывает ColorOptions.Add(MakeShareable(new FString("G")))
1383     Вызывает ColorOptions.Add(MakeShareable(new FString("B")))
1384     Вызывает ColorOptions.Add(MakeShareable(new FString("A")))
1386     Объявляет — TSharedPtr<FString> SelectedCurve;
1388     Объявляет — int32 ColorIndex = (int32)PopulationClass->Characteristics[CharactericticIndex].Constraints[ConstraintIndex].CurveColor;
1389     Записывает в SelectedCurve значение ColorOptions[ColorIndex]
1391     Операция — CurveWidget->AddSlot() .Padding(0.0f, 5.0f, 0.0f, 0.0f) [ SNew(SHorizontalBox) + SHorizontalBox::Slot() .AutoWidth() .Padding(0.0f, 3.0f, 0.0f, 0.0f) [ SNew(STextBlock) .Text(LOCTEXT("SelectedCurveText", "Selected Curve:")) ] + SHorizontalBox::Slot() .AutoWidth() .Padding(5.0f, 0.0f, 0.0f, 0.0f) [ SAssignNew(ColorOptionsComboBox,STextComboBox) .OptionsSource(&ColorOptions) .InitiallySelectedItem(SelectedCurve) .OnSelectionChanged(this, &SPopulationClassConstraint::OnColorCurveSelectionChanged) ] ]
```

<a id="sym-276298"></a>

## SPopulationClassConstraint::BuildCurveWidget::__anon4214f9c40b02

Plugins/Experimental/MutablePopulation/Source/CustomizableObjectPopulationEditor/Private/MuCOPE/CustomizableObjectPopulationClassDetails.cpp, строка 1361 · function

```
SPopulationClassConstraint::BuildCurveWidget::__anon4214f9c40b02()
```

Лямбда AST · строки 1361–1368

```
1360 Захват лямбды — [this]
1362 Если (PopulationClass->Characteristics[CharactericticIndex].Constraints[ConstraintIndex].Curve)
1364   Записывает в PopulationClass->EditorCurve значение PopulationClass->Characteristics[CharactericticIndex].Constraints[ConstraintIndex].Curve
1367 Возвращает FReply::Handled()
```

<a id="sym-276299"></a>

## SPopulationClassConstraint::OnColorCurveSelectionChanged

Plugins/Experimental/MutablePopulation/Source/CustomizableObjectPopulationEditor/Private/MuCOPE/CustomizableObjectPopulationClassDetails.cpp, строка 1417 · function

```
void SPopulationClassConstraint::OnColorCurveSelectionChanged(TSharedPtr<FString> Selection,ESelectInfo::Type SelectInfo)
```

AST · строки 1417–1438

```
1419 Вызывает ColorOptionsComboBox->SetSelectedItem(Selection)
1421 Если (*Selection == "R")
1423   Записывает в PopulationClass->Characteristics[CharactericticIndex].Constraints[ConstraintIndex].CurveColor значение ECurveColor::RED
1425 Иначе
1425   Если (*Selection == "G")
1427     Записывает в PopulationClass->Characteristics[CharactericticIndex].Constraints[ConstraintIndex].CurveColor значение ECurveColor::GREEN
1429   Иначе
1429     Если (*Selection == "B")
1431       Записывает в PopulationClass->Characteristics[CharactericticIndex].Constraints[ConstraintIndex].CurveColor значение ECurveColor::BLUE
1433     Иначе
1435       Записывает в PopulationClass->Characteristics[CharactericticIndex].Constraints[ConstraintIndex].CurveColor значение ECurveColor::ALPHA
1437 Вызывает PopulationClass->MarkPackageDirty()
```

<a id="sym-276300"></a>

## SPopulationClassConstraint::BuildDiscreteColorWidget

Plugins/Experimental/MutablePopulation/Source/CustomizableObjectPopulationEditor/Private/MuCOPE/CustomizableObjectPopulationClassDetails.cpp, строка 1440 · function

```
void SPopulationClassConstraint::BuildDiscreteColorWidget()
```

AST · строки 1440–1478

```
1442 Записывает в DiscreteColorWidget значение SNew(SVerticalBox)
1443 Операция — DiscreteColorWidget->AddSlot() .AutoHeight() [ SNew(SHorizontalBox) + SHorizontalBox::Slot() .AutoWidth() .Padding(0.0f, 0.0f, 10.0f, 0.0f) [ SNew(STextBlock) .Text(LOCTEXT("DiscreteColorText", "Color constant:")) .ColorAndOpacity(CharactericticIndex % 2 == 0 ? EvenTextColor : OddTextColor) ] + SHorizontalBox::Slot() .AutoWidth() .Padding(0.0f, 0.0f, 0.0f, 0.0f) [ SNew(SColorBlock) .Color_Lambda([&]() { return PopulationClass->Characteristics[CharactericticIndex].Constraints[ConstraintIndex].DiscreteColor; }) .ShowBackgroundForAlpha(true) .AlphaDisplayMode(EColorBlockAlphaDisplayMode::Ignore) .Size(FVector2D(50.0f, 20.0f)) .OnMouseButtonDown(this, &SPopulationClassConstraint::OnColorPreviewClicked) ] + SHorizontalBox::Slot() .AutoWidth() .Padding(0.0f, 0.0f, 0.0f, 0.0f) [ SNew(SColorBlock) .Color_Lambda([&]() { return PopulationClass->Characteristics[CharactericticIndex].Constraints[ConstraintIndex].DiscreteColor; }) .ShowBackgroundForAlpha(true) .AlphaDisplayMode(EColorBlockAlphaDisplayMode::Ignore) .Size(FVector2D(50.0f, 20.0f)) .OnMouseButtonDown(this, &SPopulationClassConstraint::OnColorPreviewClicked) ] ]
```

<a id="sym-276301"></a>

## SPopulationClassConstraint::BuildDiscreteColorWidget::__anon4214f9c40c02

Plugins/Experimental/MutablePopulation/Source/CustomizableObjectPopulationEditor/Private/MuCOPE/CustomizableObjectPopulationClassDetails.cpp, строка 1460 · function

```
SPopulationClassConstraint::BuildDiscreteColorWidget::__anon4214f9c40c02()
```

Лямбда AST · строки 1460–1460

```
1460 Захват лямбды — [&]
1460 Возвращает PopulationClass->Characteristics[CharactericticIndex].Constraints[ConstraintIndex].DiscreteColor
```

<a id="sym-276302"></a>

## SPopulationClassConstraint::BuildDiscreteColorWidget::__anon4214f9c40d02

Plugins/Experimental/MutablePopulation/Source/CustomizableObjectPopulationEditor/Private/MuCOPE/CustomizableObjectPopulationClassDetails.cpp, строка 1471 · function

```
SPopulationClassConstraint::BuildDiscreteColorWidget::__anon4214f9c40d02()
```

Лямбда AST · строки 1471–1471

```
1471 Захват лямбды — [&]
1471 Возвращает PopulationClass->Characteristics[CharactericticIndex].Constraints[ConstraintIndex].DiscreteColor
```

<a id="sym-276303"></a>

## SPopulationClassConstraint::OnColorPreviewClicked

Plugins/Experimental/MutablePopulation/Source/CustomizableObjectPopulationEditor/Private/MuCOPE/CustomizableObjectPopulationClassDetails.cpp, строка 1480 · function

```
FReply SPopulationClassConstraint::OnColorPreviewClicked(const FGeometry & MyGeometry,const FPointerEvent & MouseEvent)
```

AST · строки 1480–1497

```
1482 Если (MouseEvent.GetEffectingButton() != EKeys::LeftMouseButton)
1484   Возвращает FReply::Unhandled()
1487 Объявляет — FColorPickerArgs args;
1488 Записывает в args.bIsModal значение true
1489 Записывает в args.bUseAlpha значение true
1490 Записывает в args.bOnlyRefreshOnMouseUp значение false
1491 Записывает в args.InitialColor значение PopulationClass->Characteristics[CharactericticIndex].Constraints[ConstraintIndex].DiscreteColor
1492 Записывает в args.OnColorCommitted значение FOnLinearColorValueChanged::CreateSP(this, &SPopulationClassConstraint::OnSetConstantColorFromColorPicker)
1494 Вызывает OpenColorPicker(args)
1496 Возвращает FReply::Handled()
```

<a id="sym-276304"></a>

## SPopulationClassConstraint::OnSetConstantColorFromColorPicker

Plugins/Experimental/MutablePopulation/Source/CustomizableObjectPopulationEditor/Private/MuCOPE/CustomizableObjectPopulationClassDetails.cpp, строка 1499 · function

```
void SPopulationClassConstraint::OnSetConstantColorFromColorPicker(FLinearColor InColor)
```

AST · строки 1499–1503

```
1501 Записывает в PopulationClass->Characteristics[CharactericticIndex].Constraints[ConstraintIndex].DiscreteColor значение InColor
1502 Вызывает PopulationClass->MarkPackageDirty()
```

<a id="sym-276305"></a>

## SPopulationClassConstraint::SetVisibilityCustom

Plugins/Experimental/MutablePopulation/Source/CustomizableObjectPopulationEditor/Private/MuCOPE/CustomizableObjectPopulationClassDetails.cpp, строка 1505 · function

```
void SPopulationClassConstraint::SetVisibilityCustom()
```

AST · строки 1505–1546

```
1507 Вызывает BoolWidget->SetVisibility(EVisibility::Collapsed)
1508 Вызывает DiscreteWidget->SetVisibility(EVisibility::Collapsed)
1509 Вызывает TagWidget->SetVisibility(EVisibility::Collapsed)
1510 Вызывает RangeWidget->SetVisibility(EVisibility::Collapsed)
1511 Вызывает CurveWidget->SetVisibility(EVisibility::Collapsed)
1512 Вызывает DiscreteColorWidget->SetVisibility(EVisibility::Collapsed)
1514 Если (ConstraintTypesComboBox.IsValid() && ConstraintTypesComboBox->GetSelectedItem().IsValid())
1516   Объявляет — EPopulationConstraintType type = *ConstraintTypesComboBox->GetSelectedItem();
1518   Выбор ветви — switch (type)
1520     Ветка EPopulationConstraintType::NONE
1521       Выходит из ближайшего цикла или switch — break;
1522     Ветка EPopulationConstraintType::BOOL
1523       Вызывает BoolWidget->SetVisibility(EVisibility::Visible)
1524       Выходит из ближайшего цикла или switch — break;
1525     Ветка EPopulationConstraintType::DISCRETE
1526       Вызывает DiscreteWidget->SetVisibility(EVisibility::Visible)
1527       Выходит из ближайшего цикла или switch — break;
1528     Ветка EPopulationConstraintType::TAG
1529       Вызывает TagWidget->SetVisibility(EVisibility::Visible)
1530       Выходит из ближайшего цикла или switch — break;
1531     Ветка EPopulationConstraintType::DISCRETE_FLOAT
1532     Ветка EPopulationConstraintType::RANGE
1533       Вызывает RangeWidget->SetVisibility(EVisibility::Visible)
1534       Выходит из ближайшего цикла или switch — break;
1535     Ветка EPopulationConstraintType::CURVE
1536     Ветка EPopulationConstraintType::CURVE_COLOR
1537       Вызывает CurveWidget->SetVisibility(EVisibility::Visible)
1538       Выходит из ближайшего цикла или switch — break;
1539     Ветка EPopulationConstraintType::DISCRETE_COLOR
1540       Вызывает DiscreteColorWidget->SetVisibility(EVisibility::Visible)
1541       Выходит из ближайшего цикла или switch — break;
1542     Ветка default
1543       Выходит из ближайшего цикла или switch — break;
```

<a id="sym-276306"></a>

## SPopulationClassConstraint::OnSelectCurveAsset

Plugins/Experimental/MutablePopulation/Source/CustomizableObjectPopulationEditor/Private/MuCOPE/CustomizableObjectPopulationClassDetails.cpp, строка 1549 · function

```
void SPopulationClassConstraint::OnSelectCurveAsset(const FAssetData & AssetData)
```

AST · строки 1549–1557

```
1551 Если (PopulationClass)
1553   Записывает в PopulationClass->Characteristics[CharactericticIndex].Constraints[ConstraintIndex].Curve значение Cast<UCurveBase>(AssetData.GetAsset())
1554   Вызывает PopulationClass->MarkPackageDirty()
1555   Вызывает DetailBuilderPtr->ForceRefreshDetails()
```

<a id="sym-276307"></a>

## SPopulationClassConstraint::OnAddRangeButtonPressed

Plugins/Experimental/MutablePopulation/Source/CustomizableObjectPopulationEditor/Private/MuCOPE/CustomizableObjectPopulationClassDetails.cpp, строка 1560 · function

```
FReply SPopulationClassConstraint::OnAddRangeButtonPressed()
```

AST · строки 1560–1570

```
1562 Если (PopulationClass && DetailBuilderPtr)
1564   Вызывает PopulationClass->Characteristics[CharactericticIndex].Constraints[ConstraintIndex].Ranges.Add(FConstraintRanges())
1565   Вызывает PopulationClass->MarkPackageDirty()
1566   Вызывает DetailBuilderPtr->ForceRefreshDetails()
1569 Возвращает FReply::Handled()
```

<a id="sym-276308"></a>

## SRangeWidget::Construct

Plugins/Experimental/MutablePopulation/Source/CustomizableObjectPopulationEditor/Private/MuCOPE/CustomizableObjectPopulationClassDetails.cpp, строка 1575 · function

```
void SRangeWidget::Construct(const FArguments & InArgs)
```

AST · строки 1575–1783

```
1577 Записывает в PopulationClass значение InArgs._PopulationClass
1578 Записывает в DetailBuilderPtr значение InArgs._DetailBuilderPtr
1579 Записывает в CharactericticIndex значение InArgs._CharactericticIndex
1580 Записывает в ConstraintIndex значение InArgs._ConstraintIndex
1581 Записывает в RangeIndex значение InArgs._RangeIndex
1582 Записывает в bDiscrete значение InArgs._bDiscrete
1584 Объявляет — int32 TotalNumRanges = PopulationClass->Characteristics[CharactericticIndex].Constraints[ConstraintIndex].Ranges.Num();
1586 Если (!bDiscrete)
1588   Операция — ChildSlot [ SNew(SVerticalBox) + SVerticalBox::Slot() .AutoHeight() [ SNew(SHorizontalBox) + SHorizontalBox::Slot() .AutoWidth() .Padding(0.0f, 2.0f, 0.0f, 0.0f) [ SNew(STextBlock) .Text(FText::FromString(FString::Printf(TEXT("Range %d - "), RangeIndex))) .ColorAndOpacity(CharactericticIndex % 2 == 0 ? EvenTextColor : OddTextColor) ] + SHorizontalBox::Slot() .AutoWidth() .Padding(5.0f, 2.0f, 0.0f, 0.0f) [ SNew(STextBlock) .Text(LOCTEXT("MinText", "Min: ")) .ColorAndOpacity(CharactericticIndex % 2 == 0 ? EvenTextColor : OddTextColor) ] + SHorizontalBox::Slot() .AutoWidth() .Padding(3.0f, 0.0f, 0.0f, 0.0f) [ SNew(SSpinBox<float>) .Value_Lambda([this]() { return PopulationClass->Characteristics[CharactericticIndex].Constraints[ConstraintIndex].Ranges[RangeIndex].MinimumValue; }) .OnValueCommitted(this, &SRangeWidget::OnMinValueCommited) .OnValueChanged(this, &SRangeWidget::OnMinValueChanged) .MinValue(0.0f) .MaxValue(1.0f) .ClearKeyboardFocusOnCommit(true) .MinDesiredWidth(30.0f) ] + SHorizontalBox::Slot() .AutoWidth() .Padding(8.0f, 2.0f, 0.0f, 0.0f) [ SNew(STextBlock) .Text(LOCTEXT("MaxText", "Max: ")) .ColorAndOpacity(CharactericticIndex % 2 == 0 ? EvenTextColor : OddTextColor) ] + SHorizontalBox::Slot() .AutoWidth() .Padding(3.0f, 0.0f, 0.0f, 0.0f) [ SNew(SSpinBox<float>) .Value_Lambda([this]() { return PopulationClass->Characteristics[CharactericticIndex].Constraints[ConstraintIndex].Ranges[RangeIndex].MaximumValue; }) .OnValueCommitted(this, &SRangeWidget::OnMaxValueCommited) .OnValueChanged(this, &SRangeWidget::OnMaxValueChanged) .MinValue(0.0f) .MaxValue(1.0f) .ClearKeyboardFocusOnCommit(true) .MinDesiredWidth(30.0f) ] + SHorizontalBox::Slot() .AutoWidth() .Padding(15.0f, 0.0f, 0.0f, 0.0f) [ SNew(SButton) .ToolTipText(LOCTEXT("RemoveRange", "Remove Range")) .OnClicked(this, &SRangeWidget::OnRemoveRangeButtonPressed) [ SNew(SImage) .Image(FAppStyle::GetBrush(TEXT("Cross"))) ] ] ] + SVerticalBox::Slot() .AutoHeight() .Padding(0.0f, 5.0f, 0.0f, 0.0f) [ SNew(SHorizontalBox) + SHorizontalBox::Slot() .AutoWidth() .Padding(0.0f, 2.0f, 0.0f, 0.0f) [ SNew(STextBlock) .Text(LOCTEXT("RangeWeightText", "Range Weight:")) .ColorAndOpacity(CharactericticIndex % 2 == 0 ? EvenTextColor : OddTextColor) .Visibility(TotalNumRanges > 1 ? EVisibility::Visible : EVisibility::Collapsed) ] + SHorizontalBox::Slot() .AutoWidth() .Padding(5.0f, 0.0f, 0.0f, 0.0f) [ SNew(SSpinBox<int32>) .Value_Lambda([this]() { return PopulationClass->Characteristics[CharactericticIndex].Constraints[ConstraintIndex].Ranges[RangeIndex].RangeWeight; }) .OnValueCommitted_Lambda([this](int32 InValue, ETextCommit::Type InCommitType) { PopulationClass->Characteristics[CharactericticIndex].Constraints[ConstraintIndex].Ranges[RangeIndex].RangeWeight = InValue; PopulationClass->MarkPackageDirty(); }) .OnValueChanged_Lambda([this](int32 InValue) { PopulationClass->Characteristics[CharactericticIndex].Constraints[ConstraintIndex].Ranges[RangeIndex].RangeWeight = InValue; PopulationClass->MarkPackageDirty(); }) .MinValue(1) .MaxValue(100) .ClearKeyboardFocusOnCommit(true) .MinDesiredWidth(30.0f) .Visibility(TotalNumRanges > 1 ? EVisibility::Visible : EVisibility::Collapsed) ] ] ]
1696 Иначе
1698   Если (TotalNumRanges > 0)
1700     Если (TotalNumRanges > 1)
1703       Вызывает PopulationClass->Characteristics[CharactericticIndex].Constraints[ConstraintIndex].Ranges.Empty()
1704       Вызывает PopulationClass->Characteristics[CharactericticIndex].Constraints[ConstraintIndex].Ranges.Add(FConstraintRanges())
1706     Иначе
1709       Записывает в PopulationClass->Characteristics[CharactericticIndex].Constraints[ConstraintIndex].Ranges[0].MaximumValue значение PopulationClass->Characteristics[CharactericticIndex].Constraints[ConstraintIndex].Ranges[0].MinimumValue
1713   Иначе
1716     Вызывает PopulationClass->Characteristics[CharactericticIndex].Constraints[ConstraintIndex].Ranges.Add(FConstraintRanges())
1719   Операция — ChildSlot [ SNew(SVerticalBox) + SVerticalBox::Slot() .AutoHeight() [ SNew(SHorizontalBox) + SHorizontalBox::Slot() .AutoWidth() .Padding(0.0f, 2.0f, 0.0f, 0.0f) [ SNew(STextBlock) .Text(LOCTEXT("FloatValue", "Discrete Value:")) .ColorAndOpacity(CharactericticIndex % 2 == 0 ? EvenTextColor : OddTextColor) ] + SHorizontalBox::Slot() .AutoWidth() .Padding(5.0f, 0.0f, 0.0f, 0.0f) [ SNew(SSpinBox<float>) .Value_Lambda([this]() { return PopulationClass->Characteristics[CharactericticIndex].Constraints[ConstraintIndex].Ranges[RangeIndex].MinimumValue; }) .OnValueCommitted(this, &SRangeWidget::OnMinValueCommited) .OnValueChanged(this, &SRangeWidget::OnMinValueChanged) .MinValue(0.0f) .MaxValue(1.0f) .ClearKeyboardFocusOnCommit(true) .MinDesiredWidth(50.0f) ] ] // TODO: Uncomment this slot when this begins useful /*+ SVerticalBox::Slot() .AutoHeight() .Padding(0.0f, 5.0f, 0.0f, 0.0f) [ SNew(SHorizontalBox) + SHorizontalBox::Slot() .AutoWidth() .Padding(0.0f, 2.0f, 0.0f, 0.0f) [ SNew(STextBlock) .Text(LOCTEXT("DiscreteFloatWeightText", "Discrete Weight:")) .ColorAndOpacity(CharactericticIndex % 2 == 0 ? EvenTextColor : OddTextColor) .Visibility(TotalNumRanges > 1 ? EVisibility::Visible : EVisibility::Collapsed) ] + SHorizontalBox::Slot() .AutoWidth() .Padding(5.0f, 0.0f, 0.0f, 0.0f) [ SNew(SSpinBox<int32>) .Value_Lambda([this]() { return PopulationClass->Characteristics[CharactericticIndex].Constraints[ConstraintIndex].Ranges[RangeIndex].RangeWeight; }) .OnValueCommitted_Lambda([this](int32 InValue, ETextCommit::Type InCommitType) { PopulationClass->Characteristics[CharactericticIndex].Constraints[ConstraintIndex].Ranges[RangeIndex].RangeWeight = InValue; PopulationClass->MarkPackageDirty(); }) .OnValueChanged_Lambda([this](int32 InValue) { PopulationClass->Characteristics[CharactericticIndex].Constraints[ConstraintIndex].Ranges[RangeIndex].RangeWeight = InValue; PopulationClass->MarkPackageDirty(); }) .MinValue(1) .MaxValue(100) .ClearKeyboardFocusOnCommit(true) .MinDesiredWidth(30.0f) .Visibility(TotalNumRanges > 1 ? EVisibility::Visible : EVisibility::Collapsed) ] ]*/ ]
```

<a id="sym-276309"></a>

## SRangeWidget::Construct::__anon4214f9c40e02

Plugins/Experimental/MutablePopulation/Source/CustomizableObjectPopulationEditor/Private/MuCOPE/CustomizableObjectPopulationClassDetails.cpp, строка 1618 · function

```
SRangeWidget::Construct::__anon4214f9c40e02()
```

Лямбда AST · строки 1618–1618

```
1618 Захват лямбды — [this]
1618 Возвращает PopulationClass->Characteristics[CharactericticIndex].Constraints[ConstraintIndex].Ranges[RangeIndex].MinimumValue
```

<a id="sym-276310"></a>

## SRangeWidget::Construct::__anon4214f9c40f02

Plugins/Experimental/MutablePopulation/Source/CustomizableObjectPopulationEditor/Private/MuCOPE/CustomizableObjectPopulationClassDetails.cpp, строка 1641 · function

```
SRangeWidget::Construct::__anon4214f9c40f02()
```

Лямбда AST · строки 1641–1641

```
1641 Захват лямбды — [this]
1641 Возвращает PopulationClass->Characteristics[CharactericticIndex].Constraints[ConstraintIndex].Ranges[RangeIndex].MaximumValue
```

<a id="sym-276311"></a>

## SRangeWidget::Construct::__anon4214f9c41002

Plugins/Experimental/MutablePopulation/Source/CustomizableObjectPopulationEditor/Private/MuCOPE/CustomizableObjectPopulationClassDetails.cpp, строка 1684 · function

```
SRangeWidget::Construct::__anon4214f9c41002()
```

Лямбда AST · строки 1684–1684

```
1684 Захват лямбды — [this]
1684 Возвращает PopulationClass->Characteristics[CharactericticIndex].Constraints[ConstraintIndex].Ranges[RangeIndex].RangeWeight
```

<a id="sym-276312"></a>

## SRangeWidget::Construct::__anon4214f9c41102

Plugins/Experimental/MutablePopulation/Source/CustomizableObjectPopulationEditor/Private/MuCOPE/CustomizableObjectPopulationClassDetails.cpp, строка 1685 · function

```
SRangeWidget::Construct::__anon4214f9c41102(int32 InValue, ETextCommit::Type InCommitType)
```

Лямбда AST · строки 1685–1685

```
1685 Захват лямбды — [this]
1685 Записывает в PopulationClass->Characteristics[CharactericticIndex].Constraints[ConstraintIndex].Ranges[RangeIndex].RangeWeight значение InValue
1685 Вызывает PopulationClass->MarkPackageDirty()
```

<a id="sym-276313"></a>

## SRangeWidget::Construct::__anon4214f9c41202

Plugins/Experimental/MutablePopulation/Source/CustomizableObjectPopulationEditor/Private/MuCOPE/CustomizableObjectPopulationClassDetails.cpp, строка 1686 · function

```
SRangeWidget::Construct::__anon4214f9c41202(int32 InValue)
```

Лямбда AST · строки 1686–1686

```
1686 Захват лямбды — [this]
1686 Записывает в PopulationClass->Characteristics[CharactericticIndex].Constraints[ConstraintIndex].Ranges[RangeIndex].RangeWeight значение InValue
1686 Вызывает PopulationClass->MarkPackageDirty()
```

<a id="sym-276314"></a>

## SRangeWidget::Construct::__anon4214f9c41302

Plugins/Experimental/MutablePopulation/Source/CustomizableObjectPopulationEditor/Private/MuCOPE/CustomizableObjectPopulationClassDetails.cpp, строка 1740 · function

```
SRangeWidget::Construct::__anon4214f9c41302()
```

Лямбда AST · строки 1740–1740

```
1740 Захват лямбды — [this]
1740 Возвращает PopulationClass->Characteristics[CharactericticIndex].Constraints[ConstraintIndex].Ranges[RangeIndex].MinimumValue
```

<a id="sym-276315"></a>

## SRangeWidget::OnRemoveRangeButtonPressed

Plugins/Experimental/MutablePopulation/Source/CustomizableObjectPopulationEditor/Private/MuCOPE/CustomizableObjectPopulationClassDetails.cpp, строка 1786 · function

```
FReply SRangeWidget::OnRemoveRangeButtonPressed()
```

AST · строки 1786–1796

```
1788 Если (PopulationClass && DetailBuilderPtr)
1790   Вызывает PopulationClass->Characteristics[CharactericticIndex].Constraints[ConstraintIndex].Ranges.RemoveAt(RangeIndex)
1791   Вызывает PopulationClass->MarkPackageDirty()
1792   Вызывает DetailBuilderPtr->ForceRefreshDetails()
1795 Возвращает FReply::Handled()
```

<a id="sym-276316"></a>

## SRangeWidget::OnMinValueCommited

Plugins/Experimental/MutablePopulation/Source/CustomizableObjectPopulationEditor/Private/MuCOPE/CustomizableObjectPopulationClassDetails.cpp, строка 1799 · function

```
void SRangeWidget::OnMinValueCommited(float InValue,ETextCommit::Type InCommitType)
```

AST · строки 1799–1815

```
1801 Если (bDiscrete)
1803   Записывает в PopulationClass->Characteristics[CharactericticIndex].Constraints[ConstraintIndex].Ranges[RangeIndex].MinimumValue значение PopulationClass->Characteristics[CharactericticIndex].Constraints[ConstraintIndex].Ranges[RangeIndex].MaximumValue = InValue
1806 Иначе
1808   Если (InValue <= PopulationClass->Characteristics[CharactericticIndex].Constraints[ConstraintIndex].Ranges[RangeIndex].MaximumValue)
1810     Записывает в PopulationClass->Characteristics[CharactericticIndex].Constraints[ConstraintIndex].Ranges[RangeIndex].MinimumValue значение InValue
1814 Вызывает PopulationClass->MarkPackageDirty()
```

<a id="sym-276317"></a>

## SRangeWidget::OnMaxValueCommited

Plugins/Experimental/MutablePopulation/Source/CustomizableObjectPopulationEditor/Private/MuCOPE/CustomizableObjectPopulationClassDetails.cpp, строка 1818 · function

```
void SRangeWidget::OnMaxValueCommited(float InValue,ETextCommit::Type InCommitType)
```

AST · строки 1818–1825

```
1820 Если (InValue >= PopulationClass->Characteristics[CharactericticIndex].Constraints[ConstraintIndex].Ranges[RangeIndex].MinimumValue)
1822   Записывает в PopulationClass->Characteristics[CharactericticIndex].Constraints[ConstraintIndex].Ranges[RangeIndex].MaximumValue значение InValue
1823   Вызывает PopulationClass->MarkPackageDirty()
```

<a id="sym-276318"></a>

## SRangeWidget::OnMinValueChanged

Plugins/Experimental/MutablePopulation/Source/CustomizableObjectPopulationEditor/Private/MuCOPE/CustomizableObjectPopulationClassDetails.cpp, строка 1828 · function

```
void SRangeWidget::OnMinValueChanged(float InValue)
```

AST · строки 1828–1844

```
1830 Если (bDiscrete)
1832   Записывает в PopulationClass->Characteristics[CharactericticIndex].Constraints[ConstraintIndex].Ranges[RangeIndex].MinimumValue значение PopulationClass->Characteristics[CharactericticIndex].Constraints[ConstraintIndex].Ranges[RangeIndex].MaximumValue = InValue
1835 Иначе
1837   Если (InValue <= PopulationClass->Characteristics[CharactericticIndex].Constraints[ConstraintIndex].Ranges[RangeIndex].MaximumValue)
1839     Записывает в PopulationClass->Characteristics[CharactericticIndex].Constraints[ConstraintIndex].Ranges[RangeIndex].MinimumValue значение InValue
1843 Вызывает PopulationClass->MarkPackageDirty()
```

<a id="sym-276319"></a>

## SRangeWidget::OnMaxValueChanged

Plugins/Experimental/MutablePopulation/Source/CustomizableObjectPopulationEditor/Private/MuCOPE/CustomizableObjectPopulationClassDetails.cpp, строка 1847 · function

```
void SRangeWidget::OnMaxValueChanged(float InValue)
```

AST · строки 1847–1854

```
1849 Если (InValue >= PopulationClass->Characteristics[CharactericticIndex].Constraints[ConstraintIndex].Ranges[RangeIndex].MinimumValue)
1851   Записывает в PopulationClass->Characteristics[CharactericticIndex].Constraints[ConstraintIndex].Ranges[RangeIndex].MaximumValue значение InValue
1852   Вызывает PopulationClass->MarkPackageDirty()
```

<a id="sym-276320"></a>

## SCustomEditorLine::Construct

Plugins/Experimental/MutablePopulation/Source/CustomizableObjectPopulationEditor/Private/MuCOPE/CustomizableObjectPopulationClassDetails.cpp, строка 1859 · function

```
void SCustomEditorLine::Construct(const FArguments & InArgs)
```

AST · строки 1859–1864

```
1861 Записывает в LineColor значение InArgs._LineColor
1862 Записывает в Length значение InArgs._Length
1863 Записывает в Horizontal значение InArgs._Horizontal
```

<a id="sym-276321"></a>

## SCustomEditorLine::OnPaint

Plugins/Experimental/MutablePopulation/Source/CustomizableObjectPopulationEditor/Private/MuCOPE/CustomizableObjectPopulationClassDetails.cpp, строка 1867 · function

```
int32 SCustomEditorLine::OnPaint(const FPaintArgs & Args,const FGeometry & AllottedGeometry,const FSlateRect & MyClippingRect,FSlateWindowElementList & OutDrawElements,int32 LayerId,const FWidgetStyle & InWidgetStyle,bool bParentEnabled) const
```

AST · строки 1867–1908

```
1870 Объявляет — int32 RetLayerId = SCompoundWidget::OnPaint(Args, AllottedGeometry, MyClippingRect, OutDrawElements, LayerId, InWidgetStyle, bParentEnabled);
1872 Объявляет — const FVector2D BorderPadding = FVector2D(2, 2);
1873 Объявляет — float LineLength;
1875 Если (Length > 0.0f)
1878   Записывает в LineLength значение Length
1880 Иначе
1883   Если (Horizontal)
1885     Записывает в LineLength значение AllottedGeometry.Size.X - 2.0f * BorderPadding.X
1887   Иначе
1889     Записывает в LineLength значение AllottedGeometry.Size.Y - 2.0f * BorderPadding.X
1893 Объявляет — TArray< FVector2D > LinePoints;
1894 Вызывает LinePoints.SetNum(2)
1896 Записывает в LinePoints[0] значение FVector2D(BorderPadding.X , BorderPadding.Y)
1897 Если (Horizontal)
1899   Записывает в LinePoints[1] значение FVector2D(BorderPadding.X + LineLength, BorderPadding.Y)
1901 Иначе
1903   Записывает в LinePoints[1] значение FVector2D(BorderPadding.X, BorderPadding.Y + LineLength)
1905 Вызывает FSlateDrawElement::MakeLines(OutDrawElements, ++RetLayerId, AllottedGeometry.ToPaintGeometry(), LinePoints, ESlateDrawEffect::None, LineColor, false, 2.0)
1907 Возвращает RetLayerId
```

<a id="sym-276322"></a>

## SRangeSquare::Construct

Plugins/Experimental/MutablePopulation/Source/CustomizableObjectPopulationEditor/Private/MuCOPE/CustomizableObjectPopulationClassDetails.cpp, строка 1913 · function

```
void SRangeSquare::Construct(const FArguments & InArgs)
```

AST · строки 1913–1937

```
1915 Записывает в SquareColor значение InArgs._SquareColor
1916 Записывает в Ranges значение InArgs._Ranges
1917 Записывает в bDiscrete значение InArgs._bDiscrete
1919 Записывает в Brush.TintColor значение FSlateColor(FLinearColor::Gray)
1920 Записывает в Brush.ImageSize.X значение 400.0f
1921 Записывает в Brush.ImageSize.Y значение 10.0f
1922 Записывает в Brush.DrawAs значение ESlateBrushDrawType::Image
1924 Операция — ChildSlot [ SNew(SHorizontalBox) + SHorizontalBox::Slot() .AutoWidth() [ SNew(SImage) .Image(&Brush) ] ]
1935 Записывает в bMouseDownMin значение bMouseDownMax = false
1936 Записывает в TextureRectangle значение Brush.ImageSize
```

<a id="sym-276323"></a>

## SRangeSquare::OnPaint

Plugins/Experimental/MutablePopulation/Source/CustomizableObjectPopulationEditor/Private/MuCOPE/CustomizableObjectPopulationClassDetails.cpp, строка 1940 · function

```
int32 SRangeSquare::OnPaint(const FPaintArgs & Args,const FGeometry & AllottedGeometry,const FSlateRect & MyClippingRect,FSlateWindowElementList & OutDrawElements,int32 LayerId,const FWidgetStyle & InWidgetStyle,bool bParentEnabled) const
```

AST · строки 1940–1982

```
1942 Объявляет — int32 RetLayerId = SCompoundWidget::OnPaint(Args, AllottedGeometry, MyClippingRect, OutDrawElements, LayerId, InWidgetStyle, bParentEnabled);
1945 Объявляет — const auto MakeSquareLine = [&](const TArray<FVector2D>& Points) { FSlateDrawElement::MakeLines ( OutDrawElements, ++RetLayerId, AllottedGeometry.ToPaintGeometry(), Points, ESlateDrawEffect::None, SquareColor, true,2.0 ); };
1954 Объявляет — float TopMargin = 3.0f;
1956 Объявляет — TArray<FVector2D> SquareLinePoints;
1957 Вызывает SquareLinePoints.SetNum(4)
1960 Цикл — for (int32 r = 0; r < Ranges->Num(); ++r)
1963   Записывает в SquareLinePoints[0] значение FVector2D(TextureRectangle.X*(*Ranges)[r].MaximumValue, TextureRectangle.Y + TopMargin)
1965   Записывает в SquareLinePoints[1] значение FVector2D(TextureRectangle.X*(*Ranges)[r].MinimumValue, TextureRectangle.Y + TopMargin)
1967   Записывает в SquareLinePoints[2] значение FVector2D(TextureRectangle.X*(*Ranges)[r].MinimumValue, -TopMargin )
1969   Записывает в SquareLinePoints[3] значение FVector2D(TextureRectangle.X*(*Ranges)[r].MaximumValue, -TopMargin )
1971   Цикл — for (int32 i = 0; i < SquareLinePoints.Num(); ++i)
1973     Объявляет — TArray<FVector2D> Line;
1974     Вызывает Line.Add(SquareLinePoints[i])
1975     Вызывает Line.Add(SquareLinePoints[(i + 1) % 4])
1977     Вызывает MakeSquareLine(Line)
1981 Возвращает RetLayerId
```

<a id="sym-276324"></a>

## SRangeSquare::OnPaint::__anon4214f9c41402

Plugins/Experimental/MutablePopulation/Source/CustomizableObjectPopulationEditor/Private/MuCOPE/CustomizableObjectPopulationClassDetails.cpp, строка 1946 · function

```
SRangeSquare::OnPaint::__anon4214f9c41402(const TArray<FVector2D>& Points)
```

Лямбда AST · строки 1946–1952

```
1945 Захват лямбды — [&]
1947 Вызывает FSlateDrawElement::MakeLines ( OutDrawElements, ++RetLayerId, AllottedGeometry.ToPaintGeometry(), Points, ESlateDrawEffect::None, SquareColor, true,2.0 )
```

<a id="sym-276325"></a>

## SRangeSquare::OnMouseButtonDown

Plugins/Experimental/MutablePopulation/Source/CustomizableObjectPopulationEditor/Private/MuCOPE/CustomizableObjectPopulationClassDetails.cpp, строка 1985 · function

```
FReply SRangeSquare::OnMouseButtonDown(const FGeometry & MyGeometry,const FPointerEvent & MouseEvent)
```

AST · строки 1985–2027

```
1987 Объявляет — float SelectionOffset = 0.015f;
1989 Записывает в SelectedRangeIndex значение -1
1991 Если (MouseEvent.GetEffectingButton() == EKeys::LeftMouseButton)
1993   Если (bDiscrete)
1995     Если (Ranges->Num() > 0)
1997       Записывает в bMouseDownMax значение true
1998       Записывает в SelectedRangeIndex значение 0
2001   Иначе
2003     Объявляет — float MousePos = MyGeometry.AbsoluteToLocal(MouseEvent.GetScreenSpacePosition()).X;
2004     Объявляет — float MouseToTexture = MousePos / TextureRectangle.X;
2006     Цикл — for (int32 i = Ranges->Num()-1; i >= 0; --i)
2008       Если (abs(MouseToTexture - (*Ranges)[i].MaximumValue) <= SelectionOffset)
2010         Записывает в bMouseDownMax значение true
2011         Записывает в SelectedRangeIndex значение i
2013         Выходит из ближайшего цикла или switch — break;
2016       Если (abs(MouseToTexture - (*Ranges)[i].MinimumValue) <= SelectionOffset)
2018         Записывает в bMouseDownMin значение true
2019         Записывает в SelectedRangeIndex значение i
2021         Выходит из ближайшего цикла или switch — break;
2026 Возвращает SCompoundWidget::OnMouseButtonDown(MyGeometry, MouseEvent)
```

<a id="sym-276326"></a>

## SRangeSquare::OnMouseButtonUp

Plugins/Experimental/MutablePopulation/Source/CustomizableObjectPopulationEditor/Private/MuCOPE/CustomizableObjectPopulationClassDetails.cpp, строка 2030 · function

```
FReply SRangeSquare::OnMouseButtonUp(const FGeometry & MyGeometry,const FPointerEvent & MouseEvent)
```

AST · строки 2030–2037

```
2032 Если (MouseEvent.GetEffectingButton() == EKeys::LeftMouseButton)
2034   Записывает в bMouseDownMin значение bMouseDownMax = false
2036 Возвращает SCompoundWidget::OnMouseButtonUp(MyGeometry, MouseEvent)
```

<a id="sym-276327"></a>

## SRangeSquare::OnMouseMove

Plugins/Experimental/MutablePopulation/Source/CustomizableObjectPopulationEditor/Private/MuCOPE/CustomizableObjectPopulationClassDetails.cpp, строка 2040 · function

```
FReply SRangeSquare::OnMouseMove(const FGeometry & MyGeometry,const FPointerEvent & MouseEvent)
```

AST · строки 2040–2068

```
2042 Объявляет — float MousePos = MyGeometry.AbsoluteToLocal(MouseEvent.GetScreenSpacePosition()).X;
2044 Если ((bMouseDownMin || bMouseDownMax) && MouseEvent.IsMouseButtonDown(EKeys::LeftMouseButton))
2046   Если (SelectedRangeIndex != -1 && MousePos <= TextureRectangle.X)
2048     Объявляет — float NewValue = MousePos / TextureRectangle.X;
2050     Если (bDiscrete)
2052       Записывает в (*Ranges)[SelectedRangeIndex].MinimumValue значение (*Ranges)[SelectedRangeIndex].MaximumValue = NewValue
2055     Если (bMouseDownMax && NewValue >= (*Ranges)[SelectedRangeIndex].MinimumValue)
2057       Записывает в (*Ranges)[SelectedRangeIndex].MaximumValue значение NewValue
2060     Если (bMouseDownMin && NewValue <= (*Ranges)[SelectedRangeIndex].MaximumValue)
2062       Записывает в (*Ranges)[SelectedRangeIndex].MinimumValue значение NewValue
2067 Возвращает SCompoundWidget::OnMouseMove(MyGeometry, MouseEvent)
```

<a id="sym-276328"></a>

## SRangeSquare::OnMouseLeave

Plugins/Experimental/MutablePopulation/Source/CustomizableObjectPopulationEditor/Private/MuCOPE/CustomizableObjectPopulationClassDetails.cpp, строка 2071 · function

```
void SRangeSquare::OnMouseLeave(const FPointerEvent & MouseEvent)
```

AST · строки 2071–2074

```
2073 Записывает в bMouseDownMin значение bMouseDownMax = false
```

<a id="sym-276329"></a>

## SRangeSquare::SLATE_BEGIN_ARGS

Plugins/Experimental/MutablePopulation/Source/CustomizableObjectPopulationEditor/Private/MuCOPE/CustomizableObjectPopulationClassDetails.h, строка 34 · function

```
SRangeSquare::SLATE_BEGIN_ARGS(SRangeSquare)
```

AST · строки 34–34

```
34 Инициализирует — : _SquareColor(FColor(255, 180, 180, 255)),_bDiscrete(false)
34 Пустое тело функции.
```

<a id="sym-276330"></a>

## SRangeSquare::SLATE_ARGUMENT

Plugins/Experimental/MutablePopulation/Source/CustomizableObjectPopulationEditor/Private/MuCOPE/CustomizableObjectPopulationClassDetails.h, строка 35 · prototype

```
SRangeSquare::SLATE_ARGUMENT(FColor,SquareColor)
```

[Одноимённые определения макроса](macros.md#macro-1803)

<a id="sym-276331"></a>

## SRangeSquare::OnPaint

Plugins/Experimental/MutablePopulation/Source/CustomizableObjectPopulationEditor/Private/MuCOPE/CustomizableObjectPopulationClassDetails.h, строка 41 · prototype

```
int32 SRangeSquare::OnPaint(const FPaintArgs & Args,const FGeometry & AllottedGeometry,const FSlateRect & MyClippingRect,FSlateWindowElementList & OutDrawElements,int32 LayerId,const FWidgetStyle & InWidgetStyle,bool bParentEnabled) const
```

[Разбор связанной реализации](symbols-0277.md#sym-276323)

<a id="sym-276332"></a>

## SRangeSquare::OnMouseButtonDown

Plugins/Experimental/MutablePopulation/Source/CustomizableObjectPopulationEditor/Private/MuCOPE/CustomizableObjectPopulationClassDetails.h, строка 44 · prototype

```
FReply SRangeSquare::OnMouseButtonDown(const FGeometry & MyGeometry,const FPointerEvent & MouseEvent)
```

[Разбор связанной реализации](symbols-0277.md#sym-276325)

Комментарий исходника

```
Allow mouse management
```

<a id="sym-276333"></a>

## SRangeSquare::OnMouseButtonUp

Plugins/Experimental/MutablePopulation/Source/CustomizableObjectPopulationEditor/Private/MuCOPE/CustomizableObjectPopulationClassDetails.h, строка 45 · prototype

```
FReply SRangeSquare::OnMouseButtonUp(const FGeometry & MyGeometry,const FPointerEvent & MouseEvent)
```

[Разбор связанной реализации](symbols-0277.md#sym-276326)

<a id="sym-276334"></a>

## SRangeSquare::OnMouseMove

Plugins/Experimental/MutablePopulation/Source/CustomizableObjectPopulationEditor/Private/MuCOPE/CustomizableObjectPopulationClassDetails.h, строка 46 · prototype

```
FReply SRangeSquare::OnMouseMove(const FGeometry & MyGeometry,const FPointerEvent & MouseEvent)
```

[Разбор связанной реализации](symbols-0277.md#sym-276327)

<a id="sym-276335"></a>

## SRangeSquare::OnMouseLeave

Plugins/Experimental/MutablePopulation/Source/CustomizableObjectPopulationEditor/Private/MuCOPE/CustomizableObjectPopulationClassDetails.h, строка 47 · prototype

```
void SRangeSquare::OnMouseLeave(const FPointerEvent & MouseEvent)
```

[Разбор связанной реализации](symbols-0277.md#sym-276328)

<a id="sym-276336"></a>

## SRangeWidget::SLATE_BEGIN_ARGS

Plugins/Experimental/MutablePopulation/Source/CustomizableObjectPopulationEditor/Private/MuCOPE/CustomizableObjectPopulationClassDetails.h, строка 81 · function

```
SRangeWidget::SLATE_BEGIN_ARGS(SRangeWidget)
```

AST · строки 81–81

```
81 Инициализирует — :_bDiscrete(false)
81 Пустое тело функции.
```

<a id="sym-276337"></a>

## SRangeWidget::SLATE_ARGUMENT

Plugins/Experimental/MutablePopulation/Source/CustomizableObjectPopulationEditor/Private/MuCOPE/CustomizableObjectPopulationClassDetails.h, строка 82 · prototype

```
SRangeWidget::SLATE_ARGUMENT(UCustomizableObjectPopulationClass *,PopulationClass)
```

[Одноимённые определения макроса](macros.md#macro-1803)

<a id="sym-276338"></a>

## SRangeWidget::OnRemoveRangeButtonPressed

Plugins/Experimental/MutablePopulation/Source/CustomizableObjectPopulationEditor/Private/MuCOPE/CustomizableObjectPopulationClassDetails.h, строка 94 · prototype

```
FReply SRangeWidget::OnRemoveRangeButtonPressed()
```

[Разбор связанной реализации](symbols-0277.md#sym-276315)

Комментарий исходника

```
Callback to remove a Range from the Ranges list of the contraint
```

<a id="sym-276339"></a>

## SRangeWidget::OnMinValueCommited

Plugins/Experimental/MutablePopulation/Source/CustomizableObjectPopulationEditor/Private/MuCOPE/CustomizableObjectPopulationClassDetails.h, строка 97 · prototype

```
void SRangeWidget::OnMinValueCommited(float InValue,ETextCommit::Type InCommitType)
```

[Разбор связанной реализации](symbols-0277.md#sym-276316)

Комментарий исходника

```
Callbacks for the commit of the value of the SpinBox
```

<a id="sym-276340"></a>

## SRangeWidget::OnMaxValueCommited

Plugins/Experimental/MutablePopulation/Source/CustomizableObjectPopulationEditor/Private/MuCOPE/CustomizableObjectPopulationClassDetails.h, строка 98 · prototype

```
void SRangeWidget::OnMaxValueCommited(float InValue,ETextCommit::Type InCommitType)
```

[Разбор связанной реализации](symbols-0277.md#sym-276317)

<a id="sym-276341"></a>

## SRangeWidget::OnMinValueChanged

Plugins/Experimental/MutablePopulation/Source/CustomizableObjectPopulationEditor/Private/MuCOPE/CustomizableObjectPopulationClassDetails.h, строка 101 · prototype

```
void SRangeWidget::OnMinValueChanged(float InValue)
```

[Разбор связанной реализации](symbols-0277.md#sym-276318)

Комментарий исходника

```
Callbacks for the change of the value of the SpinBox
```

<a id="sym-276342"></a>

## SRangeWidget::OnMaxValueChanged

Plugins/Experimental/MutablePopulation/Source/CustomizableObjectPopulationEditor/Private/MuCOPE/CustomizableObjectPopulationClassDetails.h, строка 102 · prototype

```
void SRangeWidget::OnMaxValueChanged(float InValue)
```

[Разбор связанной реализации](symbols-0277.md#sym-276319)

<a id="sym-276343"></a>

## SCustomEditorLine::SLATE_BEGIN_ARGS

Plugins/Experimental/MutablePopulation/Source/CustomizableObjectPopulationEditor/Private/MuCOPE/CustomizableObjectPopulationClassDetails.h, строка 132 · function

```
SCustomEditorLine::SLATE_BEGIN_ARGS(SCustomEditorLine)
```

AST · строки 132–132

```
132 Инициализирует — : _LineColor(FColor(50,50,50,255)), _Length(0.0f),_Horizontal(true)
132 Пустое тело функции.
```

<a id="sym-276344"></a>

## SCustomEditorLine::SLATE_ARGUMENT

Plugins/Experimental/MutablePopulation/Source/CustomizableObjectPopulationEditor/Private/MuCOPE/CustomizableObjectPopulationClassDetails.h, строка 133 · prototype

```
SCustomEditorLine::SLATE_ARGUMENT(FColor,LineColor)
```

[Одноимённые определения макроса](macros.md#macro-1803)

<a id="sym-276345"></a>

## SCustomEditorLine::OnPaint

Plugins/Experimental/MutablePopulation/Source/CustomizableObjectPopulationEditor/Private/MuCOPE/CustomizableObjectPopulationClassDetails.h, строка 139 · prototype

```
int32 SCustomEditorLine::OnPaint(const FPaintArgs & Args,const FGeometry & AllottedGeometry,const FSlateRect & MyClippingRect,FSlateWindowElementList & OutDrawElements,int32 LayerId,const FWidgetStyle & InWidgetStyle,bool bParentEnabled) const
```

[Разбор связанной реализации](symbols-0277.md#sym-276321)

<a id="sym-276346"></a>

## SPopulationClassConstraint::SLATE_BEGIN_ARGS

Plugins/Experimental/MutablePopulation/Source/CustomizableObjectPopulationEditor/Private/MuCOPE/CustomizableObjectPopulationClassDetails.h, строка 159 · function

```
SPopulationClassConstraint::SLATE_BEGIN_ARGS(SPopulationClassConstraint)
```

AST · строки 159–159

```
159 Пустое тело функции.
```

<a id="sym-276347"></a>

## SPopulationClassConstraint::SLATE_ARGUMENT

Plugins/Experimental/MutablePopulation/Source/CustomizableObjectPopulationEditor/Private/MuCOPE/CustomizableObjectPopulationClassDetails.h, строка 160 · prototype

```
SPopulationClassConstraint::SLATE_ARGUMENT(UCustomizableObjectPopulationClass *,PopulationClass)
```

[Одноимённые определения макроса](macros.md#macro-1803)

<a id="sym-276348"></a>

## SPopulationClassConstraint::FillConstraintTypesOptions

Plugins/Experimental/MutablePopulation/Source/CustomizableObjectPopulationEditor/Private/MuCOPE/CustomizableObjectPopulationClassDetails.h, строка 172 · prototype

```
void SPopulationClassConstraint::FillConstraintTypesOptions()
```

[Разбор связанной реализации](symbols-0277.md#sym-276279)

Комментарий исходника

```
Fills the combobox option source
```

<a id="sym-276349"></a>

## SPopulationClassConstraint::FillConstraintTypesStringOptions

Plugins/Experimental/MutablePopulation/Source/CustomizableObjectPopulationEditor/Private/MuCOPE/CustomizableObjectPopulationClassDetails.h, строка 175 · prototype

```
void SPopulationClassConstraint::FillConstraintTypesStringOptions()
```

[Разбор связанной реализации](symbols-0277.md#sym-276281)

Комментарий исходника

```
Fills the contraint types option map to get the strings from the enums
```

<a id="sym-276350"></a>

## SPopulationClassConstraint::GetConstrinatTypes

Plugins/Experimental/MutablePopulation/Source/CustomizableObjectPopulationEditor/Private/MuCOPE/CustomizableObjectPopulationClassDetails.h, строка 178 · prototype

```
TArray<EPopulationConstraintType> SPopulationClassConstraint::GetConstrinatTypes()
```

[Разбор связанной реализации](symbols-0277.md#sym-276280)

Комментарий исходника

```
Returns an array with all the contraint types
```

<a id="sym-276351"></a>

## SPopulationClassConstraint::OnContraintTypeGenerateWidget

Plugins/Experimental/MutablePopulation/Source/CustomizableObjectPopulationEditor/Private/MuCOPE/CustomizableObjectPopulationClassDetails.h, строка 181 · prototype

```
TSharedRef<SWidget> SPopulationClassConstraint::OnContraintTypeGenerateWidget(const TSharedPtr<EPopulationConstraintType> InMode) const
```

[Разбор связанной реализации](symbols-0277.md#sym-276282)

Комментарий исходника

```
Builds the contraint types combobox widget
```

<a id="sym-276352"></a>

## SPopulationClassConstraint::OnComboBoxSelectionChanged

Plugins/Experimental/MutablePopulation/Source/CustomizableObjectPopulationEditor/Private/MuCOPE/CustomizableObjectPopulationClassDetails.h, строка 184 · prototype

```
void SPopulationClassConstraint::OnComboBoxSelectionChanged(const TSharedPtr<EPopulationConstraintType> InSelectedMode,ESelectInfo::Type SelectInfo)
```

[Разбор связанной реализации](symbols-0277.md#sym-276283)

Комментарий исходника

```
Callback when the contraint type changes
```

<a id="sym-276353"></a>

## SPopulationClassConstraint::ComboBoxSelectionLabel

Plugins/Experimental/MutablePopulation/Source/CustomizableObjectPopulationEditor/Private/MuCOPE/CustomizableObjectPopulationClassDetails.h, строка 187 · prototype

```
FText SPopulationClassConstraint::ComboBoxSelectionLabel() const
```

[Разбор связанной реализации](symbols-0277.md#sym-276284)

Комментарий исходника

```
Builds the label of the contraints ComboBox
```

<a id="sym-276354"></a>

## SPopulationClassConstraint::OnRemoveConstraintButtonPressed

Plugins/Experimental/MutablePopulation/Source/CustomizableObjectPopulationEditor/Private/MuCOPE/CustomizableObjectPopulationClassDetails.h, строка 190 · prototype

```
FReply SPopulationClassConstraint::OnRemoveConstraintButtonPressed()
```

[Разбор связанной реализации](symbols-0277.md#sym-276285)

Комментарий исходника

```
Callback to remove the contraint
```

<a id="sym-276355"></a>

## SPopulationClassConstraint::OnSelectCurveAsset

Plugins/Experimental/MutablePopulation/Source/CustomizableObjectPopulationEditor/Private/MuCOPE/CustomizableObjectPopulationClassDetails.h, строка 193 · prototype

```
void SPopulationClassConstraint::OnSelectCurveAsset(const FAssetData & AssetData)
```

[Разбор связанной реализации](symbols-0277.md#sym-276306)

Комментарий исходника

```
Callback for the selection of the curve asset
```

<a id="sym-276356"></a>

## SPopulationClassConstraint::OnAddRangeButtonPressed

Plugins/Experimental/MutablePopulation/Source/CustomizableObjectPopulationEditor/Private/MuCOPE/CustomizableObjectPopulationClassDetails.h, строка 196 · prototype

```
FReply SPopulationClassConstraint::OnAddRangeButtonPressed()
```

[Разбор связанной реализации](symbols-0277.md#sym-276307)

Комментарий исходника

```
Callback that adds a range to the range contraint
```

<a id="sym-276357"></a>

## SPopulationClassConstraint::SetVisibilityCustom

Plugins/Experimental/MutablePopulation/Source/CustomizableObjectPopulationEditor/Private/MuCOPE/CustomizableObjectPopulationClassDetails.h, строка 199 · prototype

```
void SPopulationClassConstraint::SetVisibilityCustom()
```

[Разбор связанной реализации](symbols-0277.md#sym-276305)

Комментарий исходника

```
Shows a different widget in function of the type of the constraint
```

<a id="sym-276358"></a>

## SPopulationClassConstraint::BuildBoolWidget

Plugins/Experimental/MutablePopulation/Source/CustomizableObjectPopulationEditor/Private/MuCOPE/CustomizableObjectPopulationClassDetails.h, строка 202 · prototype

```
void SPopulationClassConstraint::BuildBoolWidget()
```

[Разбор связанной реализации](symbols-0277.md#sym-276286)

Комментарий исходника

```
Builders for the different types of contraint widgets
```

<a id="sym-276359"></a>

## SPopulationClassConstraint::BuildDiscreteWidget

Plugins/Experimental/MutablePopulation/Source/CustomizableObjectPopulationEditor/Private/MuCOPE/CustomizableObjectPopulationClassDetails.h, строка 203 · prototype

```
void SPopulationClassConstraint::BuildDiscreteWidget()
```

[Разбор связанной реализации](symbols-0277.md#sym-276293)

<a id="sym-276360"></a>

## SPopulationClassConstraint::BuildTagWidget

Plugins/Experimental/MutablePopulation/Source/CustomizableObjectPopulationEditor/Private/MuCOPE/CustomizableObjectPopulationClassDetails.h, строка 204 · prototype

```
void SPopulationClassConstraint::BuildTagWidget()
```

[Разбор связанной реализации](symbols-0277.md#sym-276295)

<a id="sym-276361"></a>

## SPopulationClassConstraint::BuildRangeWidget

Plugins/Experimental/MutablePopulation/Source/CustomizableObjectPopulationEditor/Private/MuCOPE/CustomizableObjectPopulationClassDetails.h, строка 205 · prototype

```
void SPopulationClassConstraint::BuildRangeWidget()
```

[Разбор связанной реализации](symbols-0277.md#sym-276296)

<a id="sym-276362"></a>

## SPopulationClassConstraint::BuildCurveWidget

Plugins/Experimental/MutablePopulation/Source/CustomizableObjectPopulationEditor/Private/MuCOPE/CustomizableObjectPopulationClassDetails.h, строка 206 · prototype

```
void SPopulationClassConstraint::BuildCurveWidget()
```

[Разбор связанной реализации](symbols-0277.md#sym-276297)

<a id="sym-276363"></a>

## SPopulationClassConstraint::BuildDiscreteColorWidget

Plugins/Experimental/MutablePopulation/Source/CustomizableObjectPopulationEditor/Private/MuCOPE/CustomizableObjectPopulationClassDetails.h, строка 207 · prototype

```
void SPopulationClassConstraint::BuildDiscreteColorWidget()
```

[Разбор связанной реализации](symbols-0277.md#sym-276300)

<a id="sym-276364"></a>

## SPopulationClassConstraint::OnParameterOptionComboBoxSelectionChanged

Plugins/Experimental/MutablePopulation/Source/CustomizableObjectPopulationEditor/Private/MuCOPE/CustomizableObjectPopulationClassDetails.h, строка 210 · prototype

```
void SPopulationClassConstraint::OnParameterOptionComboBoxSelectionChanged(TSharedPtr<FString> Selection,ESelectInfo::Type SelectInfo)
```

[Разбор связанной реализации](symbols-0277.md#sym-276294)

Комментарий исходника

```
Callbacks to select a parameter option
```

<a id="sym-276365"></a>

## SPopulationClassConstraint::OnColorCurveSelectionChanged

Plugins/Experimental/MutablePopulation/Source/CustomizableObjectPopulationEditor/Private/MuCOPE/CustomizableObjectPopulationClassDetails.h, строка 212 · prototype

```
void SPopulationClassConstraint::OnColorCurveSelectionChanged(TSharedPtr<FString> Selection,ESelectInfo::Type SelectInfo)
```

[Разбор связанной реализации](symbols-0277.md#sym-276299)

<a id="sym-276366"></a>

## SPopulationClassConstraint::OnColorPreviewClicked

Plugins/Experimental/MutablePopulation/Source/CustomizableObjectPopulationEditor/Private/MuCOPE/CustomizableObjectPopulationClassDetails.h, строка 214 · prototype

```
FReply SPopulationClassConstraint::OnColorPreviewClicked(const FGeometry & MyGeometry,const FPointerEvent & MouseEvent)
```

[Разбор связанной реализации](symbols-0277.md#sym-276303)

<a id="sym-276367"></a>

## SPopulationClassConstraint::OnSetConstantColorFromColorPicker

Plugins/Experimental/MutablePopulation/Source/CustomizableObjectPopulationEditor/Private/MuCOPE/CustomizableObjectPopulationClassDetails.h, строка 216 · prototype

```
void SPopulationClassConstraint::OnSetConstantColorFromColorPicker(FLinearColor InColor)
```

[Разбор связанной реализации](symbols-0277.md#sym-276304)

<a id="sym-276368"></a>

## SPopulationClassCharacteristic::SLATE_BEGIN_ARGS

Plugins/Experimental/MutablePopulation/Source/CustomizableObjectPopulationEditor/Private/MuCOPE/CustomizableObjectPopulationClassDetails.h, строка 277 · function

```
SPopulationClassCharacteristic::SLATE_BEGIN_ARGS(SPopulationClassCharacteristic)
```

AST · строки 277–277

```
277 Пустое тело функции.
```

<a id="sym-276369"></a>

## SPopulationClassCharacteristic::SLATE_ARGUMENT

Plugins/Experimental/MutablePopulation/Source/CustomizableObjectPopulationEditor/Private/MuCOPE/CustomizableObjectPopulationClassDetails.h, строка 278 · prototype

```
SPopulationClassCharacteristic::SLATE_ARGUMENT(UCustomizableObjectPopulationClass *,PopulationClass)
```

[Одноимённые определения макроса](macros.md#macro-1803)

<a id="sym-276370"></a>

## SPopulationClassCharacteristic::OnParameterSelectionChanged

Plugins/Experimental/MutablePopulation/Source/CustomizableObjectPopulationEditor/Private/MuCOPE/CustomizableObjectPopulationClassDetails.h, строка 286 · prototype

```
void SPopulationClassCharacteristic::OnParameterSelectionChanged(TSharedPtr<FString> Selection,ESelectInfo::Type SelectInfo)
```

[Разбор связанной реализации](symbols-0277.md#sym-276272)

Комментарий исходника

```
Callback that changes the parameter of the characteristic
```

<a id="sym-276371"></a>

## SPopulationClassCharacteristic::OnAddConstraintButtonPessed

Plugins/Experimental/MutablePopulation/Source/CustomizableObjectPopulationEditor/Private/MuCOPE/CustomizableObjectPopulationClassDetails.h, строка 289 · prototype

```
FReply SPopulationClassCharacteristic::OnAddConstraintButtonPessed()
```

[Разбор связанной реализации](symbols-0277.md#sym-276273)

Комментарий исходника

```
Callback for the button that adds a constraint to the characteristic
```

<a id="sym-276372"></a>

## SPopulationClassCharacteristic::OnRemoveCharacteristicButtonPressed

Plugins/Experimental/MutablePopulation/Source/CustomizableObjectPopulationEditor/Private/MuCOPE/CustomizableObjectPopulationClassDetails.h, строка 292 · prototype

```
FReply SPopulationClassCharacteristic::OnRemoveCharacteristicButtonPressed()
```

[Разбор связанной реализации](symbols-0277.md#sym-276274)

Комментарий исходника

```
Callback for the button that removes the characteristic from the population class
```

<a id="sym-276373"></a>

## SPopulationClassTagList::SLATE_BEGIN_ARGS

Plugins/Experimental/MutablePopulation/Source/CustomizableObjectPopulationEditor/Private/MuCOPE/CustomizableObjectPopulationClassDetails.h, строка 318 · function

```
SPopulationClassTagList::SLATE_BEGIN_ARGS(SPopulationClassTagList)
```

AST · строки 318–318

```
318 Пустое тело функции.
```

<a id="sym-276374"></a>

## SPopulationClassTagList::SLATE_ARGUMENT

Plugins/Experimental/MutablePopulation/Source/CustomizableObjectPopulationEditor/Private/MuCOPE/CustomizableObjectPopulationClassDetails.h, строка 319 · prototype

```
SPopulationClassTagList::SLATE_ARGUMENT(UCustomizableObjectPopulationClass *,PopulationClass)
```

[Одноимённые определения макроса](macros.md#macro-1803)

<a id="sym-276375"></a>

## SPopulationClassTagList::OnComboBoxSelectionChanged

Plugins/Experimental/MutablePopulation/Source/CustomizableObjectPopulationEditor/Private/MuCOPE/CustomizableObjectPopulationClassDetails.h, строка 330 · prototype

```
void SPopulationClassTagList::OnComboBoxSelectionChanged(TSharedPtr<FString> Selection,ESelectInfo::Type SelectInfo)
```

[Разбор связанной реализации](symbols-0277.md#sym-276268)

Комментарий исходника

```
Callback for the combobox selection changed
```

<a id="sym-276376"></a>

## SPopulationClassTagList::OnRemoveTagButtonPressed

Plugins/Experimental/MutablePopulation/Source/CustomizableObjectPopulationEditor/Private/MuCOPE/CustomizableObjectPopulationClassDetails.h, строка 333 · prototype

```
FReply SPopulationClassTagList::OnRemoveTagButtonPressed(int32 Index)
```

[Разбор связанной реализации](symbols-0277.md#sym-276269)

Комментарий исходника

```
Callback for the button that removes a tag from a list
```

<a id="sym-276377"></a>

## SPopulationClassTagManager::SLATE_BEGIN_ARGS

Plugins/Experimental/MutablePopulation/Source/CustomizableObjectPopulationEditor/Private/MuCOPE/CustomizableObjectPopulationClassDetails.h, строка 366 · function

```
SPopulationClassTagManager::SLATE_BEGIN_ARGS(SPopulationClassTagManager)
```

AST · строки 366–366

```
366 Пустое тело функции.
```

<a id="sym-276378"></a>

## SPopulationClassTagManager::SLATE_ARGUMENT

Plugins/Experimental/MutablePopulation/Source/CustomizableObjectPopulationEditor/Private/MuCOPE/CustomizableObjectPopulationClassDetails.h, строка 367 · prototype

```
SPopulationClassTagManager::SLATE_ARGUMENT(UCustomizableObjectPopulationClass *,PopulationClass)
```

[Одноимённые определения макроса](macros.md#macro-1803)

<a id="sym-276379"></a>

## SPopulationClassTagManager::OnAddTagButtonPressed

Plugins/Experimental/MutablePopulation/Source/CustomizableObjectPopulationEditor/Private/MuCOPE/CustomizableObjectPopulationClassDetails.h, строка 376 · prototype

```
FReply SPopulationClassTagManager::OnAddTagButtonPressed(bool bIsAllowlist)
```

[Разбор связанной реализации](symbols-0277.md#sym-276266)

Комментарий исходника

```
Callback to add a new tag to on of the lists
```

<a id="sym-276380"></a>

## SPopulationClassTagManager::BuildAllowlistWidget

Plugins/Experimental/MutablePopulation/Source/CustomizableObjectPopulationEditor/Private/MuCOPE/CustomizableObjectPopulationClassDetails.h, строка 379 · prototype

```
void SPopulationClassTagManager::BuildAllowlistWidget()
```

[Разбор связанной реализации](symbols-0277.md#sym-276264)

Комментарий исходника

```
List Widget Builders
```

<a id="sym-276381"></a>

## SPopulationClassTagManager::BuildBlocklistWidget

Plugins/Experimental/MutablePopulation/Source/CustomizableObjectPopulationEditor/Private/MuCOPE/CustomizableObjectPopulationClassDetails.h, строка 380 · prototype

```
void SPopulationClassTagManager::BuildBlocklistWidget()
```

[Разбор связанной реализации](symbols-0277.md#sym-276265)

<a id="sym-276382"></a>

## FCustomizableObjectPopulationClassDetails::MakeInstance

Plugins/Experimental/MutablePopulation/Source/CustomizableObjectPopulationEditor/Private/MuCOPE/CustomizableObjectPopulationClassDetails.h, строка 408 · prototype

```
TSharedRef<IDetailCustomization> FCustomizableObjectPopulationClassDetails::MakeInstance()
```

[Разбор связанной реализации](symbols-0277.md#sym-276258)

Комментарий исходника

```
Makes a new instance of this detail layout class for a specific detail view requesting it
```

<a id="sym-276383"></a>

## FCustomizableObjectPopulationClassDetails::CustomizeDetails

Plugins/Experimental/MutablePopulation/Source/CustomizableObjectPopulationEditor/Private/MuCOPE/CustomizableObjectPopulationClassDetails.h, строка 411 · prototype

```
void FCustomizableObjectPopulationClassDetails::CustomizeDetails(IDetailLayoutBuilder & DetailBuilder)
```

[Разбор связанной реализации](symbols-0277.md#sym-276259)

Комментарий исходника

```
ILayoutDetails interface
```

<a id="sym-276384"></a>

## FCustomizableObjectPopulationClassDetails::BuildCharacteristicsWidgets

Plugins/Experimental/MutablePopulation/Source/CustomizableObjectPopulationEditor/Private/MuCOPE/CustomizableObjectPopulationClassDetails.h, строка 414 · prototype

```
void FCustomizableObjectPopulationClassDetails::BuildCharacteristicsWidgets()
```

[Разбор связанной реализации](symbols-0277.md#sym-276261)

Комментарий исходника

```
Builds the Characteristics widget
```

<a id="sym-276385"></a>

## FCustomizableObjectPopulationClassDetails::OnAddCharacteristicButtonPessed

Plugins/Experimental/MutablePopulation/Source/CustomizableObjectPopulationEditor/Private/MuCOPE/CustomizableObjectPopulationClassDetails.h, строка 417 · prototype

```
FReply FCustomizableObjectPopulationClassDetails::OnAddCharacteristicButtonPessed()
```

[Разбор связанной реализации](symbols-0277.md#sym-276262)

Комментарий исходника

```
Button callback that adds a Characteristic to the Population Class
```

<a id="sym-276386"></a>

## FCustomizableObjectPopulationClassDetails::OnCustomizableObjectPropertyChanged

Plugins/Experimental/MutablePopulation/Source/CustomizableObjectPopulationEditor/Private/MuCOPE/CustomizableObjectPopulationClassDetails.h, строка 420 · prototype

```
void FCustomizableObjectPopulationClassDetails::OnCustomizableObjectPropertyChanged()
```

[Разбор связанной реализации](symbols-0277.md#sym-276260)

Комментарий исходника

```
Callback of the Customizable Object Property
```

<a id="sym-276387"></a>

## FCustomizableObjectPopulationClassEditor::RegisterTabSpawners

Plugins/Experimental/MutablePopulation/Source/CustomizableObjectPopulationEditor/Private/MuCOPE/CustomizableObjectPopulationClassEditor.cpp, строка 54 · function

```
void FCustomizableObjectPopulationClassEditor::RegisterTabSpawners(const TSharedRef<class FTabManager> & InTabManager)
```

AST · строки 54–73

```
56 Объявляет — const IWorkspaceMenuStructure& MenuStructure = WorkspaceMenu::GetMenuStructure();
58 Вызывает InTabManager->RegisterTabSpawner(PopulationClassPropertiesTabId, FOnSpawnTab::CreateSP(this, &FCustomizableObjectPopulationClassEditor::SpawnTab_PopulationClassProperties)) .SetDisplayName(LOCTEXT("PropertiesTab", "Properties")) .SetGroup(MenuStructure.GetToolsCategory())
62 Вызывает InTabManager->RegisterTabSpawner(PopulationClassTagsToolId, FOnSpawnTab::CreateSP(this, &FCustomizableObjectPopulationClassEditor::SpawnTab_PopulationClassTagsTool)) .SetDisplayName(LOCTEXT("TagsToolTab", "Tags Tool")) .SetGroup(MenuStructure.GetToolsCategory())
66 Вызывает InTabManager->RegisterTabSpawner(CurveEditorTabId, FOnSpawnTab::CreateSP(this, &FCustomizableObjectPopulationClassEditor::SpawnTab_CurveEditor)) .SetDisplayName(LOCTEXT("CurveEditorTab", "Curve Editor")) .SetGroup(MenuStructure.GetToolsCategory())
70 Вызывает InTabManager->RegisterTabSpawner(ViewportTabId, FOnSpawnTab::CreateSP(this, &FCustomizableObjectPopulationClassEditor::SpawnTab_Viewport)) .SetDisplayName(LOCTEXT("PopulationClassViewportTab", "Viewport")) .SetGroup(MenuStructure.GetToolsCategory())
```

<a id="sym-276388"></a>

## FCustomizableObjectPopulationClassEditor::UnregisterTabSpawners

Plugins/Experimental/MutablePopulation/Source/CustomizableObjectPopulationEditor/Private/MuCOPE/CustomizableObjectPopulationClassEditor.cpp, строка 76 · function

```
void FCustomizableObjectPopulationClassEditor::UnregisterTabSpawners(const TSharedRef<class FTabManager> & InTabManager)
```

AST · строки 76–82

```
78 Вызывает InTabManager->UnregisterTabSpawner(PopulationClassPropertiesTabId)
79 Вызывает InTabManager->UnregisterTabSpawner(PopulationClassTagsToolId)
80 Вызывает InTabManager->UnregisterTabSpawner(CurveEditorTabId)
81 Вызывает InTabManager->UnregisterTabSpawner(ViewportTabId)
```

<a id="sym-276389"></a>

## FCustomizableObjectPopulationClassEditor::FCustomizableObjectPopulationClassEditor

Plugins/Experimental/MutablePopulation/Source/CustomizableObjectPopulationEditor/Private/MuCOPE/CustomizableObjectPopulationClassEditor.cpp, строка 85 · function

```
FCustomizableObjectPopulationClassEditor::FCustomizableObjectPopulationClassEditor()
```

AST · строки 85–89

```
87 Записывает в PopulationClass значение nullptr
88 Записывает в CurrentEditorCurve значение nullptr
```

<a id="sym-276390"></a>

## FCustomizableObjectPopulationClassEditor::~FCustomizableObjectPopulationClassEditor

Plugins/Experimental/MutablePopulation/Source/CustomizableObjectPopulationEditor/Private/MuCOPE/CustomizableObjectPopulationClassEditor.cpp, строка 92 · function

```
FCustomizableObjectPopulationClassEditor::~FCustomizableObjectPopulationClassEditor()
```

AST · строки 92–116

```
94 Записывает в PopulationClass->CustomizableObjectInstance значение nullptr
95 Записывает в PopulationClass значение nullptr
96 Записывает в CurrentEditorCurve значение nullptr
98 Вызывает PreviewCustomizableSkeletalComponents.Empty()
99 Вызывает PreviewSkeletalMeshComponents.Empty()
100 Вызывает ViewportInstances.Empty()
```

<a id="sym-276391"></a>

## FCustomizableObjectPopulationClassEditor::InitCustomizableObjectPopulationClassEditor

Plugins/Experimental/MutablePopulation/Source/CustomizableObjectPopulationEditor/Private/MuCOPE/CustomizableObjectPopulationClassEditor.cpp, строка 119 · function

```
void FCustomizableObjectPopulationClassEditor::InitCustomizableObjectPopulationClassEditor(const EToolkitMode::Type Mode,const TSharedPtr<IToolkitHost> & InitToolkitHost,UCustomizableObjectPopulationClass * InObject)
```

AST · строки 119–221

```
121 Записывает в PopulationClass значение InObject
123 Вызывает FCustomizableObjectPopulationClassEditorCommands::Register()
125 Вызывает BindCommands()
126 Вызывает ExpandToolBar()
128 Если (PopulationClass->CustomizableObject)
130   Если (PopulationClass->CustomizableObject->IsCompiled() && !PopulationClass->CustomizableObjectInstance)
132     Записывает в PopulationClass->CustomizableObjectInstance значение PopulationClass->CustomizableObject->CreateInstance()
133     Вызывает PopulationClass->CustomizableObjectInstance->SetBuildParameterRelevancy(true)
134     Вызывает PopulationClass->CustomizableObjectInstance->UpdateSkeletalMeshAsync(true, true)
136     Записывает в bRefreshDetailsView значение true
141 Объявляет — FPropertyEditorModule& PropPlugin = FModuleManager::LoadModuleChecked<FPropertyEditorModule>("PropertyEditor");
143 Объявляет — FDetailsViewArgs DetailsViewArgs;
144 Записывает в DetailsViewArgs.NotifyHook значение this
145 Записывает в DetailsViewArgs.NameAreaSettings значение FDetailsViewArgs::ENameAreaSettings::HideNameArea
146 Записывает в DetailsViewArgs.bAllowSearch значение false
147 Записывает в DetailsViewArgs.bShowObjectLabel значение false
148 Записывает в DetailsViewArgs.bShowScrollBar значение false
150 Записывает в PopulationClassDetailsView значение PropPlugin.CreateDetailView(DetailsViewArgs)
151 Вызывает PopulationClassDetailsView->SetObject(PopulationClass)
154 Записывает в TagsTool значение SNew(SCustomizableObjectPopulationClassTagsTool).PopulationClass(PopulationClass)
157 Записывает в CurveEditor значение SNew(SCurveEditor) .ShowCurveSelector(true) .GridColor(FLinearColor(1.0f, 0.8f, 0.8f)) .ViewMinInput(-0.01f) .ViewMaxInput(1.01f) .ViewMinOutput(-0.01f) .ViewMaxOutput(1.01f) .TimelineLength(1.01f) .HideUI(false) .ZoomToFitVertical(false) .ZoomToFitHorizontal(false) .AlwaysDisplayColorCurves(true)
171 Записывает в Viewport значение SNew(SCustomizableObjectPopulationEditorViewport)
174 Записывает в TestPopulationInstancesNum значение 10
175 Записывает в PopulationClassAssetInstancesNum значение 1
176 Записывает в ViewportColumns значение 5
177 Записывает в InstanceSeparation значение 100
180 Объявляет — const TSharedRef<FTabManager::FLayout> StandaloneDefaultLayout = FTabManager::NewLayout("Standalone_CustomizableObjectPopulationClassEditor_Layout_v1") ->AddArea ( FTabManager::NewPrimaryArea()->SetOrientation(Orient_Vertical) ->Split ( FTabManager::NewSplitter()->SetOrientation(Orient_Horizontal)->SetSizeCoefficient(0.9f) ->Split ( FTabManager::NewStack() ->SetSizeCoefficient(0.33f) ->AddTab(PopulationClassPropertiesTabId, ETabState::OpenedTab)->SetHideTabWell(true) ) ->Split ( FTabManager::NewStack() ->SetSizeCoefficient(0.33f) ->AddTab(PopulationClassTagsToolId, ETabState::OpenedTab)->SetHideTabWell(true) ) ->Split ( FTabManager::NewSplitter()->SetOrientation(Orient_Vertical)->SetSizeCoefficient(0.33f) ->Split ( FTabManager::NewStack() ->SetSizeCoefficient(0.5f) ->AddTab(CurveEditorTabId, ETabState::OpenedTab)->SetHideTabWell(true) ) ->Split ( FTabManager::NewStack() ->SetSizeCoefficient(0.5f) ->AddTab(ViewportTabId, ETabState::OpenedTab)->SetHideTabWell(true) ) ) ) );
218 Объявляет — const bool bCreateDefaultStandaloneMenu = true;
219 Объявляет — const bool bCreateDefaultToolbar = true;
220 Вызывает FAssetEditorToolkit::InitAssetEditor(Mode, InitToolkitHost, CustomizableObjectPopulationClassEditorAppIdentifier, StandaloneDefaultLayout, bCreateDefaultStandaloneMenu, bCreateDefaultToolbar, InObject)
```

<a id="sym-276392"></a>

## FCustomizableObjectPopulationClassEditor::GetToolkitFName

Plugins/Experimental/MutablePopulation/Source/CustomizableObjectPopulationEditor/Private/MuCOPE/CustomizableObjectPopulationClassEditor.cpp, строка 223 · function

```
FName FCustomizableObjectPopulationClassEditor::GetToolkitFName() const
```

Возвращает результат FName с аргументами "CustomizableObjectPopulationClassEditor". Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 223–226

```
225 Возвращает FName("CustomizableObjectPopulationClassEditor")
```

<a id="sym-276393"></a>

## FCustomizableObjectPopulationClassEditor::GetBaseToolkitName

Plugins/Experimental/MutablePopulation/Source/CustomizableObjectPopulationEditor/Private/MuCOPE/CustomizableObjectPopulationClassEditor.cpp, строка 229 · function

```
FText FCustomizableObjectPopulationClassEditor::GetBaseToolkitName() const
```

Возвращает результат LOCTEXT с аргументами "ToolkitName", "Customizable Object Population Class Editor". Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 229–232

```
231 Возвращает LOCTEXT("ToolkitName", "Customizable Object Population Class Editor")
```

<a id="sym-276394"></a>

## FCustomizableObjectPopulationClassEditor::GetToolkitName

Plugins/Experimental/MutablePopulation/Source/CustomizableObjectPopulationEditor/Private/MuCOPE/CustomizableObjectPopulationClassEditor.cpp, строка 235 · function

```
FText FCustomizableObjectPopulationClassEditor::GetToolkitName() const
```

AST · строки 235–238

```
237 Возвращает FText::FromString(GetEditingObject()->GetName())
```

<a id="sym-276395"></a>

## FCustomizableObjectPopulationClassEditor::GetWorldCentricTabPrefix

Plugins/Experimental/MutablePopulation/Source/CustomizableObjectPopulationEditor/Private/MuCOPE/CustomizableObjectPopulationClassEditor.cpp, строка 241 · function

```
FString FCustomizableObjectPopulationClassEditor::GetWorldCentricTabPrefix() const
```

AST · строки 241–244

```
243 Возвращает LOCTEXT("WorldCentricTabPrefix", "CustomizableObjectPopulationClass").ToString()
```

<a id="sym-276396"></a>

## FCustomizableObjectPopulationClassEditor::GetWorldCentricTabColorScale

Plugins/Experimental/MutablePopulation/Source/CustomizableObjectPopulationEditor/Private/MuCOPE/CustomizableObjectPopulationClassEditor.cpp, строка 247 · function

```
FLinearColor FCustomizableObjectPopulationClassEditor::GetWorldCentricTabColorScale() const
```

Возвращает результат FLinearColor с аргументами 0.3f, 0.2f, 0.5f, 0.5f. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 247–250

```
249 Возвращает FLinearColor(0.3f, 0.2f, 0.5f, 0.5f)
```

<a id="sym-276397"></a>

## FCustomizableObjectPopulationClassEditor::IsTickable

Plugins/Experimental/MutablePopulation/Source/CustomizableObjectPopulationEditor/Private/MuCOPE/CustomizableObjectPopulationClassEditor.cpp, строка 253 · function

```
bool FCustomizableObjectPopulationClassEditor::IsTickable(void) const
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 253–256

```
255 Возвращает true
```

<a id="sym-276398"></a>

## FCustomizableObjectPopulationClassEditor::Tick

Plugins/Experimental/MutablePopulation/Source/CustomizableObjectPopulationEditor/Private/MuCOPE/CustomizableObjectPopulationClassEditor.cpp, строка 259 · function

```
void FCustomizableObjectPopulationClassEditor::Tick(float InDeltaTime)
```

AST · строки 259–295

```
262 Если (PopulationClass->CustomizableObject)
264   Если (PopulationClass->CustomizableObject->IsCompiled() && !PopulationClass->CustomizableObjectInstance)
266     Записывает в PopulationClass->CustomizableObjectInstance значение PopulationClass->CustomizableObject->CreateInstance()
267     Вызывает PopulationClass->CustomizableObjectInstance->SetBuildParameterRelevancy(true)
268     Вызывает PopulationClass->CustomizableObjectInstance->UpdateSkeletalMeshAsync(true, true)
270     Записывает в bRefreshDetailsView значение true
273   Если (PopulationClass->CustomizableObjectInstance)
275     Если (PopulationClass->CustomizableObjectInstance->GetCustomizableObject() != PopulationClass->CustomizableObject)
277       Записывает в PopulationClass->CustomizableObjectInstance значение nullptr
279     Иначе
279       Если (bRefreshDetailsView)
281         Вызывает PopulationClassDetailsView->ForceRefresh()
282         Записывает в bRefreshDetailsView значение false
287 Если (PopulationClass->EditorCurve)
289   Если (CurrentEditorCurve != PopulationClass->EditorCurve)
291     Записывает в CurrentEditorCurve значение PopulationClass->EditorCurve
292     Вызывает CurveEditor->SetCurveOwner(CurrentEditorCurve)
```

<a id="sym-276399"></a>

## FCustomizableObjectPopulationClassEditor::GetStatId

Plugins/Experimental/MutablePopulation/Source/CustomizableObjectPopulationEditor/Private/MuCOPE/CustomizableObjectPopulationClassEditor.cpp, строка 298 · function

```
TStatId FCustomizableObjectPopulationClassEditor::GetStatId() const
```

Передаёт управление RETURN_QUICK_DECLARE_CYCLE_STAT с аргументами FCustomizableObjectPopulationClassEditor, STATGROUP_Tickables. Сам вызов записан как отдельная инструкция.

AST · строки 298–301

```
300 Вызывает RETURN_QUICK_DECLARE_CYCLE_STAT(FCustomizableObjectPopulationClassEditor, STATGROUP_Tickables)
```

<a id="sym-276400"></a>

## FCustomizableObjectPopulationClassEditor::AddReferencedObjects

Plugins/Experimental/MutablePopulation/Source/CustomizableObjectPopulationEditor/Private/MuCOPE/CustomizableObjectPopulationClassEditor.cpp, строка 304 · function

```
void FCustomizableObjectPopulationClassEditor::AddReferencedObjects(FReferenceCollector & Collector)
```

AST · строки 304–340

```
306 Если (PopulationClass)
308   Вызывает Collector.AddReferencedObject(PopulationClass)
310   Если (PopulationClass->CustomizableObjectInstance)
312     Вызывает Collector.AddReferencedObject(PopulationClass->CustomizableObjectInstance)
315   Если (PopulationClass->EditorCurve)
317     Вызывает Collector.AddReferencedObject(PopulationClass->EditorCurve)
321 Если (CurrentEditorCurve)
323   Вызывает Collector.AddReferencedObject(CurrentEditorCurve)
326 Цикл — for (int32 i = 0; i < PreviewCustomizableSkeletalComponents.Num(); ++i)
328   Вызывает Collector.AddReferencedObject(PreviewCustomizableSkeletalComponents[i])
331 Цикл — for (int32 i = 0; i < PreviewSkeletalMeshComponents.Num(); ++i)
333   Вызывает Collector.AddReferencedObject(PreviewSkeletalMeshComponents[i])
336 Цикл — for (int32 i = 0; i < ViewportInstances.Num(); ++i)
338   Вызывает Collector.AddReferencedObject(ViewportInstances[i])
```

<a id="sym-276401"></a>

## FCustomizableObjectPopulationClassEditor::SetCustomAsset

Plugins/Experimental/MutablePopulation/Source/CustomizableObjectPopulationEditor/Private/MuCOPE/CustomizableObjectPopulationClassEditor.cpp, строка 343 · function

```
void FCustomizableObjectPopulationClassEditor::SetCustomAsset(UCustomizableObjectPopulationClass * InCustomAsset)
```

Выполняет присваивание PopulationClass из InCustomAsset. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 343–346

```
345 Записывает в PopulationClass значение InCustomAsset
```

<a id="sym-276402"></a>

## FCustomizableObjectPopulationClassEditor::SpawnTab_PopulationClassProperties

Plugins/Experimental/MutablePopulation/Source/CustomizableObjectPopulationEditor/Private/MuCOPE/CustomizableObjectPopulationClassEditor.cpp, строка 349 · function

```
TSharedRef<SDockTab> FCustomizableObjectPopulationClassEditor::SpawnTab_PopulationClassProperties(const FSpawnTabArgs & Args)
```

AST · строки 349–385

```
351 Вызывает check(Args.GetTabId() == PopulationClassPropertiesTabId)
353 Объявляет — TSharedRef<SScrollBar> ScrollBar = SNew(SScrollBar) .AlwaysShowScrollbar(false) .Thickness(FVector2D(12.0f, 12.0f)) .HideWhenNotInUse(true);
358 Возвращает SNew(SDockTab) .Label(FText::FromString(GetTabPrefix() + LOCTEXT("PopulationClassEditorProperties_TabTitle", "Population Class Properties").ToString())) [ SNew(SHorizontalBox) + SHorizontalBox::Slot() .FillWidth(1) [ SNew(SScrollBox) .ExternalScrollbar(ScrollBar) .ScrollBarAlwaysVisible(true) + SScrollBox::Slot() [ PopulationClassDetailsView.ToSharedRef() ] ] + SHorizontalBox::Slot() .AutoWidth() [ SNew(SBox) .WidthOverride(FOptionalSize(16)) [ ScrollBar ] ] ]
```

<a id="sym-276403"></a>

## FCustomizableObjectPopulationClassEditor::SpawnTab_PopulationClassTagsTool

Plugins/Experimental/MutablePopulation/Source/CustomizableObjectPopulationEditor/Private/MuCOPE/CustomizableObjectPopulationClassEditor.cpp, строка 388 · function

```
TSharedRef<SDockTab> FCustomizableObjectPopulationClassEditor::SpawnTab_PopulationClassTagsTool(const FSpawnTabArgs & Args)
```

AST · строки 388–397

```
390 Вызывает check(Args.GetTabId() == PopulationClassTagsToolId)
392 Возвращает SNew(SDockTab) .Label(FText::FromString(GetTabPrefix() + LOCTEXT("PopulationClassTagsTool_TagsTool", "Tags Tool").ToString())) [ TagsTool.ToSharedRef() ]
```

<a id="sym-276404"></a>

## FCustomizableObjectPopulationClassEditor::SpawnTab_CurveEditor

Plugins/Experimental/MutablePopulation/Source/CustomizableObjectPopulationEditor/Private/MuCOPE/CustomizableObjectPopulationClassEditor.cpp, строка 400 · function

```
TSharedRef<SDockTab> FCustomizableObjectPopulationClassEditor::SpawnTab_CurveEditor(const FSpawnTabArgs & Args)
```

AST · строки 400–409

```
402 Вызывает check(Args.GetTabId() == CurveEditorTabId)
404 Возвращает SNew(SDockTab) .Label(FText::FromString(GetTabPrefix() + LOCTEXT("PoClassCurveEditor_Tab", "Curve Editor").ToString())) [ CurveEditor.ToSharedRef() ]
```

<a id="sym-276405"></a>

## FCustomizableObjectPopulationClassEditor::SpawnTab_Viewport

Plugins/Experimental/MutablePopulation/Source/CustomizableObjectPopulationEditor/Private/MuCOPE/CustomizableObjectPopulationClassEditor.cpp, строка 411 · function

```
TSharedRef<SDockTab> FCustomizableObjectPopulationClassEditor::SpawnTab_Viewport(const FSpawnTabArgs & Args)
```

AST · строки 411–420

```
413 Вызывает check(Args.GetTabId() == ViewportTabId)
415 Возвращает SNew(SDockTab) .Label(FText::FromString(GetTabPrefix() + LOCTEXT("PopulationClassViewport_Tab", "Viewport").ToString())) [ Viewport.ToSharedRef() ]
```

<a id="sym-276406"></a>

## FCustomizableObjectPopulationClassEditor::BindCommands

Plugins/Experimental/MutablePopulation/Source/CustomizableObjectPopulationEditor/Private/MuCOPE/CustomizableObjectPopulationClassEditor.cpp, строка 423 · function

```
void FCustomizableObjectPopulationClassEditor::BindCommands()
```

AST · строки 423–469

```
425 Объявляет — const FCustomizableObjectPopulationClassEditorCommands& Commands = FCustomizableObjectPopulationClassEditorCommands::Get();
427 Объявляет — const TSharedRef<FUICommandList>& UICommandList = GetToolkitCommands();
429 Вызывает UICommandList->MapAction( Commands.SaveCustomizableObject, FExecuteAction::CreateSP(this, &FCustomizableObjectPopulationClassEditor::SaveCustomizableObject), FCanExecuteAction::CreateSP(this, &FCustomizableObjectPopulationClassEditor::CustomizableObjectCanBeSaved), FIsActionChecked())
435 Вызывает UICommandList->MapAction( Commands.OpenCustomizableObjectEditor, FExecuteAction::CreateSP(this, &FCustomizableObjectPopulationClassEditor::OpenCustomizableObjectInEditor), FCanExecuteAction::CreateSP(this, &FCustomizableObjectPopulationClassEditor::CanOpenCustomizableObjectEditor), FIsActionChecked())
441 Вызывает UICommandList->MapAction( Commands.SaveEditorCurve, FExecuteAction::CreateSP(this, &FCustomizableObjectPopulationClassEditor::SaveEditorCurve), FCanExecuteAction::CreateSP(this, &FCustomizableObjectPopulationClassEditor::EditorCurveCanBeSaved), FIsActionChecked())
447 Вызывает UICommandList->MapAction( Commands.TestPopulationClass, FExecuteAction::CreateSP(this, &FCustomizableObjectPopulationClassEditor::TestPopulationClass), FIsActionChecked())
452 Вызывает UICommandList->MapAction( Commands.GenerateInstances, FExecuteAction::CreateSP(this, &FCustomizableObjectPopulationClassEditor::GeneratePopulationClassInstances), FIsActionChecked())
457 Вызывает UICommandList->MapAction( Commands.InspectSelectedInstance, FExecuteAction::CreateSP(this, &FCustomizableObjectPopulationClassEditor::OpenInstance), FCanExecuteAction::CreateSP(this, &FCustomizableObjectPopulationClassEditor::CanOpenInstance), FIsActionChecked())
463 Вызывает UICommandList->MapAction( Commands.InspectSelectedSkeletalMesh, FExecuteAction::CreateSP(this, &FCustomizableObjectPopulationClassEditor::OpenSkeletalMesh), FCanExecuteAction::CreateSP(this, &FCustomizableObjectPopulationClassEditor::CanOpenInstance), FIsActionChecked())
```

<a id="sym-276407"></a>

## FCustomizableObjectPopulationClassEditor::SaveAsset_Execute

Plugins/Experimental/MutablePopulation/Source/CustomizableObjectPopulationEditor/Private/MuCOPE/CustomizableObjectPopulationClassEditor.cpp, строка 472 · function

```
void FCustomizableObjectPopulationClassEditor::SaveAsset_Execute()
```

AST · строки 472–485

```
474 Объявляет — UPackage* Package = PopulationClass->GetOutermost();
476 Если (Package)
478   Объявляет — TArray<UPackage*> PackagesToSave;
479   Вызывает PackagesToSave.Add(Package)
481   Вызывает FEditorFileUtils::PromptForCheckoutAndSave(PackagesToSave, false, false)
483   Вызывает RecompileAllPopulations()
```

<a id="sym-276408"></a>

## FCustomizableObjectPopulationClassEditor::CustomizableObjectCanBeSaved

Plugins/Experimental/MutablePopulation/Source/CustomizableObjectPopulationEditor/Private/MuCOPE/CustomizableObjectPopulationClassEditor.cpp, строка 488 · function

```
bool FCustomizableObjectPopulationClassEditor::CustomizableObjectCanBeSaved() const
```

AST · строки 488–500

```
490 Если (PopulationClass && PopulationClass->CustomizableObject)
492   Объявляет — UPackage* Package = PopulationClass->CustomizableObject->GetOutermost();
494   Если (Package)
496     Возвращает Package->IsDirty()
499 Возвращает false
```

<a id="sym-276409"></a>

## FCustomizableObjectPopulationClassEditor::SaveCustomizableObject

Plugins/Experimental/MutablePopulation/Source/CustomizableObjectPopulationEditor/Private/MuCOPE/CustomizableObjectPopulationClassEditor.cpp, строка 503 · function

```
void FCustomizableObjectPopulationClassEditor::SaveCustomizableObject()
```

AST · строки 503–516

```
505 Объявляет — UPackage* Package = PopulationClass->CustomizableObject->GetOutermost();
507 Если (Package)
509   Объявляет — TArray<UPackage*> PackagesToSave;
510   Вызывает PackagesToSave.Add(Package)
512   Вызывает FEditorFileUtils::PromptForCheckoutAndSave(PackagesToSave, false, false)
514   Вызывает RecompileAllPopulations()
```

<a id="sym-276410"></a>

## FCustomizableObjectPopulationClassEditor::RecompileAllPopulations

Plugins/Experimental/MutablePopulation/Source/CustomizableObjectPopulationEditor/Private/MuCOPE/CustomizableObjectPopulationClassEditor.cpp, строка 519 · function

```
void FCustomizableObjectPopulationClassEditor::RecompileAllPopulations()
```

AST · строки 519–558

```
521 Если (PopulationClass)
523   Объявляет — TArray<FName> ArrayReferenceNames;
525   Объявляет — FAssetRegistryModule& AssetRegistryModule = FModuleManager::LoadModuleChecked<FAssetRegistryModule>("AssetRegistry");
526   Вызывает AssetRegistryModule.Get().GetReferencers(*PopulationClass->GetOuter()->GetPathName(), ArrayReferenceNames)
528   Объявляет — FARFilter Filter;
529   Перебор — for (const FName& ReferenceName : ArrayReferenceNames)
531     Если (!ReferenceName.ToString().StartsWith(TEXT("/TempAutosave")))
533       Вызывает Filter.PackageNames.Add(ReferenceName)
537   Записывает в Filter.bIncludeOnlyOnDiskAssets значение false
539   Объявляет — TArray<FAssetData> ArrayAssets;
540   Вызывает AssetRegistryModule.Get().GetAssets(Filter, ArrayAssets)
542   Цикл — for (int32 i = 0; i < ArrayAssets.Num(); ++i)
544     Если (ArrayAssets[i].GetClass() == UCustomizableObjectPopulation::StaticClass())
546       Если (ArrayAssets[i] != nullptr)
548         Объявляет — UCustomizableObjectPopulation* Population = Cast<UCustomizableObjectPopulation>((&ArrayAssets[i])->GetAsset());
550         Если (Population && Population->IsValidPopulation())
552           Вызывает Population->CompilePopulation()
```

<a id="sym-276411"></a>

## FCustomizableObjectPopulationClassEditor::EditorCurveCanBeSaved

Plugins/Experimental/MutablePopulation/Source/CustomizableObjectPopulationEditor/Private/MuCOPE/CustomizableObjectPopulationClassEditor.cpp, строка 560 · function

```
bool FCustomizableObjectPopulationClassEditor::EditorCurveCanBeSaved() const
```

AST · строки 560–573

```
562 Если (PopulationClass->EditorCurve)
564   Объявляет — UPackage* Package = PopulationClass->EditorCurve->GetOutermost();
566   Если (Package)
568     Возвращает Package->IsDirty()
572 Возвращает false
```

<a id="sym-276412"></a>

## FCustomizableObjectPopulationClassEditor::SaveEditorCurve

Plugins/Experimental/MutablePopulation/Source/CustomizableObjectPopulationEditor/Private/MuCOPE/CustomizableObjectPopulationClassEditor.cpp, строка 576 · function

```
void FCustomizableObjectPopulationClassEditor::SaveEditorCurve()
```

AST · строки 576–590

```
578 Если (PopulationClass->EditorCurve)
580   Объявляет — UPackage* Package = PopulationClass->EditorCurve->GetOutermost();
582   Если (Package)
584     Объявляет — TArray<UPackage*> PackagesToSave;
585     Вызывает PackagesToSave.Add(Package)
587     Вызывает FEditorFileUtils::PromptForCheckoutAndSave(PackagesToSave, false, false)
```

<a id="sym-276413"></a>

## FCustomizableObjectPopulationClassEditor::ExpandToolBar

Plugins/Experimental/MutablePopulation/Source/CustomizableObjectPopulationEditor/Private/MuCOPE/CustomizableObjectPopulationClassEditor.cpp, строка 593 · function

```
void FCustomizableObjectPopulationClassEditor::ExpandToolBar()
```

AST · строки 593–669

```
595 Объявляет — TSharedPtr<FUICommandList> CommandList = GetToolkitCommands();
597 Операция — struct Local { static void FillToolbar(FToolBarBuilder& ToolbarBuilder, FCustomizableObjectPopulationClassEditor* Editor, TSharedPtr<FUICommandList> CommandList) { // Population actions // CUstomizable Object Management ToolbarBuilder.BeginSection("Customizable Object Management"); ToolbarBuilder.AddToolBarButton(FCustomizableObjectPopulationClassEditorCommands::Get().SaveCustomizableObject); ToolbarBuilder.AddToolBarButton(FCustomizableObjectPopulationClassEditorCommands::Get().OpenCustomizableObjectEditor); ToolbarBuilder.EndSection(); // Save Editor Curve ToolbarBuilder.BeginSection("Curve Editor"); ToolbarBuilder.AddToolBarButton(FCustomizableObjectPopulationClassEditorCommands::Get().SaveEditorCurve); ToolbarBuilder.EndSection(); // Test Population ToolbarBuilder.BeginSection("Test"); ToolbarBuilder.AddToolBarButton(FCustomizableObjectPopulationClassEditorCommands::Get().TestPopulationClass); ToolbarBuilder.AddComboButton( FUIAction(), FOnGetContent::CreateSP(Editor, &FCustomizableObjectPopulationClassEditor::GenerateTestPopulationMenuContent, CommandList.ToSharedRef()), LOCTEXT("Test_Population_Class_Label", "Population Class Test Options"), LOCTEXT("Test_Population_Class_Tooltip", "Change Population Class Options"), FSlateIcon(FAppStyle::GetAppStyleSetName(), "LevelEditor.RepeatLastPlay"), true ); // Generate Population Class Instances ToolbarBuilder.AddToolBarButton(FCustomizableObjectPopulationClassEditorCommands::Get().GenerateInstances); ToolbarBuilder.AddComboButton( FUIAction(), FOnGetContent::CreateSP(Editor, &FCustomizableObjectPopulationClassEditor::GeneratePopulationClassInstancesMenuContent, CommandList.ToSharedRef()), LOCTEXT("Instrances_Population_Class_Label", "Population Class Instance Options"), LOCTEXT("Instrances_Population_Class_Tooltip", "Change Population Class Options"), FSlateIcon(FAppStyle::GetAppStyleSetName(), "LevelEditor.RepeatLastPlay"), true ); ToolbarBuilder.EndSection(); ToolbarBuilder.BeginSection("Instance Inspector"); ToolbarBuilder.AddToolBarButton(FCustomizableObjectPopulationClassEditorCommands::Get().InspectSelectedInstance); ToolbarBuilder.AddToolBarButton(FCustomizableObjectPopulationClassEditorCommands::Get().InspectSelectedSkeletalMesh); ToolbarBuilder.EndSection(); } }
656 Объявляет — TSharedPtr<FExtender> ToolbarExtender = MakeShareable(new FExtender);
658 Вызывает ToolbarExtender->AddToolBarExtension( "Asset", EExtensionHook::After, GetToolkitCommands(), FToolBarExtensionDelegate::CreateStatic(&Local::FillToolbar, this, CommandList))
664 Вызывает AddToolbarExtender(ToolbarExtender)
666 Объявляет — ICustomizableObjectPopulationEditorModule* CustomizableObjectPopulationEditorModule = &FModuleManager::LoadModuleChecked<ICustomizableObjectPopulationEditorModule>("CustomizableObjectPopulationEditor");
667 Вызывает AddToolbarExtender(CustomizableObjectPopulationEditorModule->GetCustomizableObjectPopulationEditorToolBarExtensibilityManager()->GetAllExtenders())
```

<a id="sym-276414"></a>

## FCustomizableObjectPopulationClassEditor::ExpandToolBar::Local::FillToolbar

Plugins/Experimental/MutablePopulation/Source/CustomizableObjectPopulationEditor/Private/MuCOPE/CustomizableObjectPopulationClassEditor.cpp, строка 599 · function

```
void FCustomizableObjectPopulationClassEditor::ExpandToolBar::Local::FillToolbar(FToolBarBuilder & ToolbarBuilder,FCustomizableObjectPopulationClassEditor * Editor,TSharedPtr<FUICommandList> CommandList)
```

AST · строки 599–653

```
604 Вызывает ToolbarBuilder.BeginSection("Customizable Object Management")
606 Вызывает ToolbarBuilder.AddToolBarButton(FCustomizableObjectPopulationClassEditorCommands::Get().SaveCustomizableObject)
607 Вызывает ToolbarBuilder.AddToolBarButton(FCustomizableObjectPopulationClassEditorCommands::Get().OpenCustomizableObjectEditor)
609 Вызывает ToolbarBuilder.EndSection()
613 Вызывает ToolbarBuilder.BeginSection("Curve Editor")
615 Вызывает ToolbarBuilder.AddToolBarButton(FCustomizableObjectPopulationClassEditorCommands::Get().SaveEditorCurve)
617 Вызывает ToolbarBuilder.EndSection()
621 Вызывает ToolbarBuilder.BeginSection("Test")
623 Вызывает ToolbarBuilder.AddToolBarButton(FCustomizableObjectPopulationClassEditorCommands::Get().TestPopulationClass)
624 Вызывает ToolbarBuilder.AddComboButton( FUIAction(), FOnGetContent::CreateSP(Editor, &FCustomizableObjectPopulationClassEditor::GenerateTestPopulationMenuContent, CommandList.ToSharedRef()), LOCTEXT("Test_Population_Class_Label", "Population Class Test Options"), LOCTEXT("Test_Population_Class_Tooltip", "Change Population Class Options"), FSlateIcon(FAppStyle::GetAppStyleSetName(), "LevelEditor.RepeatLastPlay"), true )
634 Вызывает ToolbarBuilder.AddToolBarButton(FCustomizableObjectPopulationClassEditorCommands::Get().GenerateInstances)
635 Вызывает ToolbarBuilder.AddComboButton( FUIAction(), FOnGetContent::CreateSP(Editor, &FCustomizableObjectPopulationClassEditor::GeneratePopulationClassInstancesMenuContent, CommandList.ToSharedRef()), LOCTEXT("Instrances_Population_Class_Label", "Population Class Instance Options"), LOCTEXT("Instrances_Population_Class_Tooltip", "Change Population Class Options"), FSlateIcon(FAppStyle::GetAppStyleSetName(), "LevelEditor.RepeatLastPlay"), true )
644 Вызывает ToolbarBuilder.EndSection()
647 Вызывает ToolbarBuilder.BeginSection("Instance Inspector")
649 Вызывает ToolbarBuilder.AddToolBarButton(FCustomizableObjectPopulationClassEditorCommands::Get().InspectSelectedInstance)
650 Вызывает ToolbarBuilder.AddToolBarButton(FCustomizableObjectPopulationClassEditorCommands::Get().InspectSelectedSkeletalMesh)
652 Вызывает ToolbarBuilder.EndSection()
```

<a id="sym-276415"></a>

## FCustomizableObjectPopulationClassEditor::CanOpenCustomizableObjectEditor

Plugins/Experimental/MutablePopulation/Source/CustomizableObjectPopulationEditor/Private/MuCOPE/CustomizableObjectPopulationClassEditor.cpp, строка 672 · function

```
bool FCustomizableObjectPopulationClassEditor::CanOpenCustomizableObjectEditor()
```

Результат определяет оператор != для левого операнда PopulationClass->CustomizableObject и правого операнда nullptr.

AST · строки 672–675

```
674 Возвращает PopulationClass->CustomizableObject != nullptr
```

<a id="sym-276416"></a>

## FCustomizableObjectPopulationClassEditor::OpenCustomizableObjectInEditor

Plugins/Experimental/MutablePopulation/Source/CustomizableObjectPopulationEditor/Private/MuCOPE/CustomizableObjectPopulationClassEditor.cpp, строка 678 · function

```
void FCustomizableObjectPopulationClassEditor::OpenCustomizableObjectInEditor()
```

AST · строки 678–684

```
680 Если (PopulationClass && PopulationClass->CustomizableObject)
682   Вызывает GEditor->GetEditorSubsystem<UAssetEditorSubsystem>()->OpenEditorForAsset(PopulationClass->CustomizableObject)
```

<a id="sym-276417"></a>

## FCustomizableObjectPopulationClassEditor::GenerateTestPopulationMenuContent

Plugins/Experimental/MutablePopulation/Source/CustomizableObjectPopulationEditor/Private/MuCOPE/CustomizableObjectPopulationClassEditor.cpp, строка 687 · function

```
TSharedRef<SWidget> FCustomizableObjectPopulationClassEditor::GenerateTestPopulationMenuContent(TSharedRef<FUICommandList> InCommandList)
```

AST · строки 687–730

```
690 Объявляет — const bool bShouldCloseWindowAfterMenuSelection = false;
691 Объявляет — FMenuBuilder MenuBuilder(bShouldCloseWindowAfterMenuSelection, InCommandList);
694 Вызывает MenuBuilder.BeginSection("Options", LOCTEXT("PopulationClassTestOptions", "Options"))
696 Записывает в TestPopulationInstancesNumEntry значение SNew(SNumericEntryBox<int32>) .AllowSpin(true) .MinValue(1) .MaxValue(100) .MinSliderValue(1) .MaxSliderValue(100) .Value(this, &FCustomizableObjectPopulationClassEditor::GetTestPopulationInstancesNum) .OnValueChanged(this, &FCustomizableObjectPopulationClassEditor::OnTestPopulationInstancesNumChanged)
705 Вызывает MenuBuilder.AddWidget(TestPopulationInstancesNumEntry.ToSharedRef(), LOCTEXT("PopulationClassTestCount", "Instance Count"))
707 Вызывает MenuBuilder.EndSection()
709 Вызывает MenuBuilder.BeginSection("Viewport Settings", LOCTEXT("PopulationClassTestViewportSettingsOptions", "Viewport Settings"))
711 Записывает в ViewportColumnsEntry значение SNew(SNumericEntryBox<int32>).AllowSpin(true) .MinValue(1).MaxValue(100) .MinSliderValue(1).MaxSliderValue(100) .Value_Lambda([this]()->int32 {return ViewportColumns; }) .OnValueChanged_Lambda([this](int32 NewValue) {ViewportColumns = NewValue; })
717 Вызывает MenuBuilder.AddWidget(ViewportColumnsEntry.ToSharedRef(), LOCTEXT("PopulationClassColumns", "Population Columns:"))
719 Записывает в InstanceSeparationEntry значение SNew(SNumericEntryBox<int32>).AllowSpin(true) .MinValue(1).MaxValue(1000) .MinSliderValue(1).MaxSliderValue(1000) .Value_Lambda([this]()->int32 {return InstanceSeparation; }) .OnValueChanged_Lambda([this](int32 NewValue) {InstanceSeparation = NewValue; })
725 Вызывает MenuBuilder.AddWidget(InstanceSeparationEntry.ToSharedRef(), LOCTEXT("PopulationClassSeparation", "Instance separation:"))
727 Вызывает MenuBuilder.EndSection()
729 Возвращает MenuBuilder.MakeWidget()
```

<a id="sym-276418"></a>

## FCustomizableObjectPopulationClassEditor::GenerateTestPopulationMenuContent::__anonf1842f650102

Plugins/Experimental/MutablePopulation/Source/CustomizableObjectPopulationEditor/Private/MuCOPE/CustomizableObjectPopulationClassEditor.cpp, строка 714 · function

```
int32 FCustomizableObjectPopulationClassEditor::GenerateTestPopulationMenuContent::__anonf1842f650102()
```

Лямбда AST · строки 714–714

```
714 Захват лямбды — [this]
714 Возвращает ViewportColumns
```

<a id="sym-276419"></a>

## FCustomizableObjectPopulationClassEditor::GenerateTestPopulationMenuContent::__anonf1842f650202

Plugins/Experimental/MutablePopulation/Source/CustomizableObjectPopulationEditor/Private/MuCOPE/CustomizableObjectPopulationClassEditor.cpp, строка 715 · function

```
FCustomizableObjectPopulationClassEditor::GenerateTestPopulationMenuContent::__anonf1842f650202(int32 NewValue)
```

Лямбда AST · строки 715–715

```
715 Захват лямбды — [this]
715 Записывает в ViewportColumns значение NewValue
```

<a id="sym-276420"></a>

## FCustomizableObjectPopulationClassEditor::GenerateTestPopulationMenuContent::__anonf1842f650302

Plugins/Experimental/MutablePopulation/Source/CustomizableObjectPopulationEditor/Private/MuCOPE/CustomizableObjectPopulationClassEditor.cpp, строка 722 · function

```
int32 FCustomizableObjectPopulationClassEditor::GenerateTestPopulationMenuContent::__anonf1842f650302()
```

Лямбда AST · строки 722–722

```
722 Захват лямбды — [this]
722 Возвращает InstanceSeparation
```

<a id="sym-276421"></a>

## FCustomizableObjectPopulationClassEditor::GenerateTestPopulationMenuContent::__anonf1842f650402

Plugins/Experimental/MutablePopulation/Source/CustomizableObjectPopulationEditor/Private/MuCOPE/CustomizableObjectPopulationClassEditor.cpp, строка 723 · function

```
FCustomizableObjectPopulationClassEditor::GenerateTestPopulationMenuContent::__anonf1842f650402(int32 NewValue)
```

Лямбда AST · строки 723–723

```
723 Захват лямбды — [this]
723 Записывает в InstanceSeparation значение NewValue
```

<a id="sym-276422"></a>

## FCustomizableObjectPopulationClassEditor::GetTestPopulationInstancesNum

Plugins/Experimental/MutablePopulation/Source/CustomizableObjectPopulationEditor/Private/MuCOPE/CustomizableObjectPopulationClassEditor.cpp, строка 733 · function

```
TOptional<int32> FCustomizableObjectPopulationClassEditor::GetTestPopulationInstancesNum() const
```

AST · строки 733–736

```
735 Возвращает TestPopulationInstancesNum
```

<a id="sym-276423"></a>

## FCustomizableObjectPopulationClassEditor::OnTestPopulationInstancesNumChanged

Plugins/Experimental/MutablePopulation/Source/CustomizableObjectPopulationEditor/Private/MuCOPE/CustomizableObjectPopulationClassEditor.cpp, строка 739 · function

```
void FCustomizableObjectPopulationClassEditor::OnTestPopulationInstancesNumChanged(int32 Value)
```

Выполняет присваивание TestPopulationInstancesNum из Value. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 739–742

```
741 Записывает в TestPopulationInstancesNum значение Value
```

<a id="sym-276424"></a>

## FCustomizableObjectPopulationClassEditor::TestPopulationClass

Plugins/Experimental/MutablePopulation/Source/CustomizableObjectPopulationEditor/Private/MuCOPE/CustomizableObjectPopulationClassEditor.cpp, строка 745 · function

```
void FCustomizableObjectPopulationClassEditor::TestPopulationClass()
```

AST · строки 745–818

```
747 Если (PopulationClass && Viewport.IsValid())
749   Вызывает PreviewCustomizableSkeletalComponents.Empty()
750   Вызывает PreviewSkeletalMeshComponents.Empty()
751   Вызывает ViewportInstances.Empty()
752   Вызывает ColliderComponents.Empty()
755   Объявляет — UCustomizableObjectPopulation* Population = nullptr;
756   Записывает в Population значение NewObject<UCustomizableObjectPopulation>()
758   Если (Population)
760     Объявляет — FClassWeightPair ClassWeightPair;
761     Записывает в ClassWeightPair.Class значение PopulationClass
762     Записывает в ClassWeightPair.ClassWeight значение 1
764     Вызывает Population->ClassWeights.Emplace(ClassWeightPair)
765     Вызывает Population->CompilePopulation(NewObject<UCustomizableObjectPopulationGenerator>())
767     Если (Population->IsValidPopulation())
770       Вызывает Population->GeneratePopulation(MutableView(ViewportInstances), TestPopulationInstancesNum)
772       Если (ViewportInstances.Num() > 0)
774         Цикл — for (int32 i = 0; i < ViewportInstances.Num(); ++i)
776           Объявляет — const UCustomizableObject* CustomizableObject = ViewportInstances[i]->GetCustomizableObject();
777           Если (!CustomizableObject)
779             Переходит к следующей итерации — continue;
783           Объявляет — UCustomizableSkeletalComponent* PreviewCustomizableSkeletalComponent = nullptr;
784           Записывает в PreviewCustomizableSkeletalComponent значение NewObject<UCustomizableSkeletalComponent>(UCustomizableSkeletalComponent::StaticClass())
787           Объявляет — USkeletalMeshComponent* SkeletalMeshComponent = nullptr;
788           Записывает в SkeletalMeshComponent значение NewObject<USkeletalMeshComponent>(GetTransientPackage(), NAME_None, RF_Transient)
791           Объявляет — UCapsuleComponent* ColliderComponent = nullptr;
792           Записывает в ColliderComponent значение NewObject<UCapsuleComponent>(GetTransientPackage(), NAME_None, RF_Transient)
795           Если (PreviewCustomizableSkeletalComponent && SkeletalMeshComponent && ColliderComponent)
797             Вызывает ViewportInstances[i]->SetBuildParameterRelevancy(true)
798             Вызывает ViewportInstances[i]->UpdateSkeletalMeshAsync(true, true)
800             Вызывает PreviewCustomizableSkeletalComponent->SetCustomizableObjectInstance(ViewportInstances[i])
802             Вызывает PreviewCustomizableSkeletalComponent->SetComponentName(CustomizableObject->GetComponentName(0))
803             Вызывает PreviewCustomizableSkeletalComponent->AttachToComponent(SkeletalMeshComponent, FAttachmentTransformRules::KeepRelativeTransform)
805             Вызывает ColliderComponent->AttachToComponent(SkeletalMeshComponent, FAttachmentTransformRules::KeepRelativeTransform)
807             Вызывает PreviewCustomizableSkeletalComponents.Add(PreviewCustomizableSkeletalComponent)
808             Вызывает PreviewSkeletalMeshComponents.Add(SkeletalMeshComponent)
809             Вызывает ColliderComponents.Add(ColliderComponent)
813         Вызывает Viewport->SetPreviewComponents(PreviewSkeletalMeshComponents, ColliderComponents, ViewportColumns, InstanceSeparation)
```

<a id="sym-276425"></a>

## FCustomizableObjectPopulationClassEditor::GeneratePopulationClassInstancesMenuContent

Plugins/Experimental/MutablePopulation/Source/CustomizableObjectPopulationEditor/Private/MuCOPE/CustomizableObjectPopulationClassEditor.cpp, строка 821 · function

```
TSharedRef<SWidget> FCustomizableObjectPopulationClassEditor::GeneratePopulationClassInstancesMenuContent(TSharedRef<FUICommandList> InCommandList)
```

AST · строки 821–843

```
823 Объявляет — const bool bShouldCloseWindowAfterMenuSelection = false;
824 Объявляет — FMenuBuilder MenuBuilder(bShouldCloseWindowAfterMenuSelection, InCommandList);
827 Вызывает MenuBuilder.BeginSection("Options", LOCTEXT("CreateInstances", "Options"))
829 Записывает в PopulationClassAssetInstancesNumEntry значение SNew(SNumericEntryBox<int32>) .AllowSpin(true) .MinValue(1) .MaxValue(100) .MinSliderValue(1) .MaxSliderValue(100) .Value(this, &FCustomizableObjectPopulationClassEditor::GetPopulationClassAssetInstancesNum) .OnValueChanged(this, &FCustomizableObjectPopulationClassEditor::OnPopulationClassAssetInstancesNumChanged)
838 Вызывает MenuBuilder.AddWidget(PopulationClassAssetInstancesNumEntry.ToSharedRef(), LOCTEXT("PopulationAssetInstancesCount", "Instance Count"))
840 Вызывает MenuBuilder.EndSection()
842 Возвращает MenuBuilder.MakeWidget()
```

<a id="sym-276426"></a>

## FCustomizableObjectPopulationClassEditor::GetPopulationClassAssetInstancesNum

Plugins/Experimental/MutablePopulation/Source/CustomizableObjectPopulationEditor/Private/MuCOPE/CustomizableObjectPopulationClassEditor.cpp, строка 846 · function

```
TOptional<int32> FCustomizableObjectPopulationClassEditor::GetPopulationClassAssetInstancesNum() const
```

AST · строки 846–849

```
848 Возвращает PopulationClassAssetInstancesNum
```

<a id="sym-276427"></a>

## FCustomizableObjectPopulationClassEditor::OnPopulationClassAssetInstancesNumChanged

Plugins/Experimental/MutablePopulation/Source/CustomizableObjectPopulationEditor/Private/MuCOPE/CustomizableObjectPopulationClassEditor.cpp, строка 852 · function

```
void FCustomizableObjectPopulationClassEditor::OnPopulationClassAssetInstancesNumChanged(int32 Value)
```

Выполняет присваивание PopulationClassAssetInstancesNum из Value. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 852–855

```
854 Записывает в PopulationClassAssetInstancesNum значение Value
```

<a id="sym-276428"></a>

## FCustomizableObjectPopulationClassEditor::CanOpenInstance

Plugins/Experimental/MutablePopulation/Source/CustomizableObjectPopulationEditor/Private/MuCOPE/CustomizableObjectPopulationClassEditor.cpp, строка 858 · function

```
bool FCustomizableObjectPopulationClassEditor::CanOpenInstance()
```

AST · строки 858–867

```
860 Если (Viewport.IsValid())
862   Объявляет — int32 InstanceIndex = Viewport->GetSelectedInstance();
863   Возвращает ViewportInstances.IsValidIndex(InstanceIndex)
866 Возвращает false
```

<a id="sym-276429"></a>

## FCustomizableObjectPopulationClassEditor::OpenInstance

Plugins/Experimental/MutablePopulation/Source/CustomizableObjectPopulationEditor/Private/MuCOPE/CustomizableObjectPopulationClassEditor.cpp, строка 870 · function

```
void FCustomizableObjectPopulationClassEditor::OpenInstance()
```

AST · строки 870–878

```
872 Объявляет — int32 SelectedInstance = Viewport->GetSelectedInstance();
874 Если (ViewportInstances[SelectedInstance])
876   Вызывает GEditor->GetEditorSubsystem<UAssetEditorSubsystem>()->OpenEditorForAsset(ViewportInstances[SelectedInstance])
```

<a id="sym-276430"></a>

## FCustomizableObjectPopulationClassEditor::OpenSkeletalMesh

Plugins/Experimental/MutablePopulation/Source/CustomizableObjectPopulationEditor/Private/MuCOPE/CustomizableObjectPopulationClassEditor.cpp, строка 881 · function

```
void FCustomizableObjectPopulationClassEditor::OpenSkeletalMesh()
```

AST · строки 881–903

```
883 Объявляет — int32 SelectedInstance = Viewport->GetSelectedInstance();
885 Если (!ViewportInstances[SelectedInstance])
887   Завершает вызов без значения
890 Объявляет — TMap<FName, TObjectPtr<USkeletalMesh>>::TConstIterator It = ViewportInstances[SelectedInstance]->GetPrivate()->SkeletalMeshes.CreateConstIterator();
891 Если (!It)
893   Завершает вызов без значения
896 Объявляет — USkeletalMesh* SkeletalMesh = It->Value;
897 Если (!SkeletalMesh)
899   Завершает вызов без значения
902 Вызывает GEditor->GetEditorSubsystem<UAssetEditorSubsystem>()->OpenEditorForAsset(SkeletalMesh)
```

<a id="sym-276431"></a>

## SSelectPopulationClassFolderDlg::SLATE_BEGIN_ARGS

Plugins/Experimental/MutablePopulation/Source/CustomizableObjectPopulationEditor/Private/MuCOPE/CustomizableObjectPopulationClassEditor.cpp, строка 909 · function

```
SSelectPopulationClassFolderDlg::SLATE_BEGIN_ARGS(SSelectPopulationClassFolderDlg)
```

AST · строки 909–909

```
909 Пустое тело функции.
```

<a id="sym-276432"></a>

## SSelectPopulationClassFolderDlg::SLATE_ARGUMENT

Plugins/Experimental/MutablePopulation/Source/CustomizableObjectPopulationEditor/Private/MuCOPE/CustomizableObjectPopulationClassEditor.cpp, строка 910 · function

```
SSelectPopulationClassFolderDlg::SLATE_ARGUMENT(FText,DefaultAssetPath)
```

Границы Ctags · строки 910–914

```
914 Пустое тело функции.
```

<a id="sym-276433"></a>

## SSelectPopulationClassFolderDlg::Construct

Plugins/Experimental/MutablePopulation/Source/CustomizableObjectPopulationEditor/Private/MuCOPE/CustomizableObjectPopulationClassEditor.cpp, строка 916 · prototype

```
void SSelectPopulationClassFolderDlg::Construct(const FArguments & InArgs)
```

[Разбор связанной реализации](symbols-0277.md#sym-276441)

<a id="sym-276434"></a>

## SSelectPopulationClassFolderDlg::ShowModal

Plugins/Experimental/MutablePopulation/Source/CustomizableObjectPopulationEditor/Private/MuCOPE/CustomizableObjectPopulationClassEditor.cpp, строка 921 · prototype

```
EAppReturnType::Type SSelectPopulationClassFolderDlg::ShowModal()
```

[Разбор связанной реализации](symbols-0277.md#sym-276445)

Комментарий исходника

```
Displays the dialog in a blocking fashion
```

<a id="sym-276435"></a>

## SSelectPopulationClassFolderDlg::GetAssetPath

Plugins/Experimental/MutablePopulation/Source/CustomizableObjectPopulationEditor/Private/MuCOPE/CustomizableObjectPopulationClassEditor.cpp, строка 924 · prototype

```
FString SSelectPopulationClassFolderDlg::GetAssetPath()
```

[Разбор связанной реализации](symbols-0277.md#sym-276446)

Комментарий исходника

```
Gets the resulting asset path
```

<a id="sym-276436"></a>

## SSelectPopulationClassFolderDlg::GetFileName

Plugins/Experimental/MutablePopulation/Source/CustomizableObjectPopulationEditor/Private/MuCOPE/CustomizableObjectPopulationClassEditor.cpp, строка 927 · prototype

```
FString SSelectPopulationClassFolderDlg::GetFileName()
```

[Разбор связанной реализации](symbols-0277.md#sym-276447)

Комментарий исходника

```
FileName getter
```

<a id="sym-276437"></a>

## SSelectPopulationClassFolderDlg::OnPathChange

Plugins/Experimental/MutablePopulation/Source/CustomizableObjectPopulationEditor/Private/MuCOPE/CustomizableObjectPopulationClassEditor.cpp, строка 931 · prototype

```
void SSelectPopulationClassFolderDlg::OnPathChange(const FString & NewPath)
```

[Разбор связанной реализации](symbols-0277.md#sym-276442)

<a id="sym-276438"></a>

## SSelectPopulationClassFolderDlg::OnButtonClick

Plugins/Experimental/MutablePopulation/Source/CustomizableObjectPopulationEditor/Private/MuCOPE/CustomizableObjectPopulationClassEditor.cpp, строка 932 · prototype

```
FReply SSelectPopulationClassFolderDlg::OnButtonClick(EAppReturnType::Type ButtonID)
```

[Разбор связанной реализации](symbols-0277.md#sym-276443)

<a id="sym-276439"></a>

## SSelectPopulationClassFolderDlg::OnNameChange

Plugins/Experimental/MutablePopulation/Source/CustomizableObjectPopulationEditor/Private/MuCOPE/CustomizableObjectPopulationClassEditor.cpp, строка 933 · prototype

```
void SSelectPopulationClassFolderDlg::OnNameChange(const FText & NewName,ETextCommit::Type CommitInfo)
```

[Разбор связанной реализации](symbols-0277.md#sym-276444)

<a id="sym-276440"></a>

## FCustomizableObjectPopulationClassEditor::GeneratePopulationClassInstances

Plugins/Experimental/MutablePopulation/Source/CustomizableObjectPopulationEditor/Private/MuCOPE/CustomizableObjectPopulationClassEditor.cpp, строка 942 · function

```
void FCustomizableObjectPopulationClassEditor::GeneratePopulationClassInstances()
```

AST · строки 942–1081

```
944 Объявляет — UCustomizableObjectPopulation* Population = nullptr;
945 Записывает в Population значение NewObject<UCustomizableObjectPopulation>()
947 Если (!Population)
949   Завершает вызов без значения
953 Объявляет — FClassWeightPair ClassWeightPair;
954 Записывает в ClassWeightPair.Class значение PopulationClass
955 Записывает в ClassWeightPair.ClassWeight значение 1
957 Вызывает Population->ClassWeights.Emplace(ClassWeightPair)
958 Вызывает Population->CompilePopulation(NewObject<UCustomizableObjectPopulationGenerator>())
961 Объявляет — FString DefaultName = PopulationClass->Name;
962 Объявляет — FText DefaultFileName = FText::Format(LOCTEXT("DefaultPopulationClassFileName", "{0}_Inst"), FText::FromString(DefaultName));
965 Объявляет — TSharedRef<SSelectPopulationClassFolderDlg> FolderDlg = SNew(SSelectPopulationClassFolderDlg) .DefaultAssetPath(FText()) .DefaultFileName(DefaultFileName);
971 Если (FolderDlg->ShowModal() != EAppReturnType::Cancel)
973   Объявляет — FAssetRegistryModule& AssetRegistryModule = FModuleManager::Get().LoadModuleChecked<FAssetRegistryModule>(TEXT("AssetRegistry"));
976   Объявляет — EAppReturnType::Type RetType = EAppReturnType::No;
978   Объявляет — TArray<UCustomizableObjectInstance*> Instances;
979   Объявляет — TArray<UCustomizableObjectInstance*> ExistingInstances;
980   Объявляет — TArray<UObject*> ObjectsToSync;
981   Объявляет — TArray<UPackage*> PackagesToSave;
983   Цикл — for (int32 i = 0; i < PopulationClassAssetInstancesNum; ++i)
985     Объявляет — FString ObjectName = FolderDlg->GetFileName();
987     Если (i > 0)
989       Обновляет ObjectName операцией += с FString::Printf(TEXT("_%d"), i)
992     Объявляет — FString FilePath = FolderDlg->GetAssetPath() + FString("/") + ObjectName;
993     Объявляет — FAssetData AssetData;
995     Если (RetType == EAppReturnType::No || RetType == EAppReturnType::Yes || RetType == EAppReturnType::YesAll)
998       Объявляет — FString ObjectPath = FilePath + FString(".") + ObjectName;
999       Записывает в AssetData значение AssetRegistryModule.Get().GetAssetByObjectPath(FSoftObjectPath(ObjectPath))
1002       Если (AssetData.IsValid() && AssetData.GetClass() == UCustomizableObjectInstance::StaticClass() && RetType != EAppReturnType::YesAll)
1004         Объявляет — FText Msg = FText::Format(LOCTEXT("FCustomizablePopulationClassEditorViewportClient_CreateInstance_Overwrite", "There is already an instance with name: '{0}'. Do you want to overwrite it?"), FText::FromString(ObjectName));
1006         Записывает в RetType значение FMessageDialog::Open(EAppMsgType::YesNoYesAllNoAllCancel, Msg)
1010     Если (RetType == EAppReturnType::Cancel)
1012       Завершает вызов без значения
1015     Объявляет — UCustomizableObjectInstance* Instance = nullptr;
1017     Если (RetType == EAppReturnType::No || RetType == EAppReturnType::NoAll || !AssetData.IsValid())
1019       Если (AssetData.IsValid() && i == 0)
1021         Обновляет FilePath операцией += с "_0"
1024       Объявляет — FString PackageName;
1025       Объявляет — FString Name;
1028       Объявляет — FAssetToolsModule& AssetToolsModule = FModuleManager::Get().LoadModuleChecked<FAssetToolsModule>("AssetTools");
1029       Вызывает AssetToolsModule.Get().CreateUniqueAssetName(FilePath, "", PackageName, Name)
1031       Объявляет — UPackage* Pkg = CreatePackage(*PackageName);
1032       Вызывает PackagesToSave.Add(Pkg)
1033       Записывает в Instance значение NewObject<UCustomizableObjectInstance>(Pkg, FName(*Name), RF_Public | RF_Standalone)
1034       Вызывает Pkg->MarkPackageDirty()
1035       Вызывает ObjectsToSync.Add(Instance)
1037     Иначе
1039       Объявляет — UCustomizableObjectInstance* ExistingInstance = Cast<UCustomizableObjectInstance>(AssetData.GetAsset());
1040       Вызывает ExistingInstances.Add(ExistingInstance)
1042       Записывает в Instance значение NewObject<UCustomizableObjectInstance>(GetTransientPackage())
1045     Если (Instance)
1047       Вызывает Instances.Add(Instance)
1051   Если (Instances.Num() > 0)
1053     Вызывает Population->GeneratePopulation(Instances, PopulationClassAssetInstancesNum)
1054     Объявляет — int32 ExistingInstancesIndx = 0;
1056     Цикл — for (int32 i = 0; i < Instances.Num(); ++i)
1059       Если (Instances[i]->GetOutermost()->HasAnyFlags(EObjectFlags::RF_Transient))
1061         Записывает в ExistingInstances[ExistingInstancesIndx] значение Instances[i]->Clone()
1062         Вызывает PackagesToSave.Add(ExistingInstances[ExistingInstancesIndx]->GetPackage())
1063         Операция — ExistingInstancesIndx++
1065       Иначе
1068         Вызывает FAssetRegistryModule::AssetCreated(Instances[i])
1072     Если (ObjectsToSync.Num() > 0)
1074       Объявляет — FContentBrowserModule& ContentBrowserModule = FModuleManager::Get().LoadModuleChecked<FContentBrowserModule>("ContentBrowser");
1075       Вызывает ContentBrowserModule.Get().SyncBrowserToAssets(ObjectsToSync)
1078     Вызывает FEditorFileUtils::PromptForCheckoutAndSave(PackagesToSave, false, true)
```

<a id="sym-276441"></a>

## SSelectPopulationClassFolderDlg::Construct

Plugins/Experimental/MutablePopulation/Source/CustomizableObjectPopulationEditor/Private/MuCOPE/CustomizableObjectPopulationClassEditor.cpp, строка 1087 · function

```
void SSelectPopulationClassFolderDlg::Construct(const FArguments & InArgs)
```

AST · строки 1087–1184

```
1089 Записывает в AssetPath значение FText::FromString(FPackageName::GetLongPackagePath(InArgs._DefaultAssetPath.ToString()))
1090 Записывает в FileName значение InArgs._DefaultFileName
1092 Если (AssetPath.IsEmpty())
1094   Записывает в AssetPath значение FText::FromString(TEXT("/Game"))
1097 Объявляет — FPathPickerConfig PathPickerConfig;
1098 Записывает в PathPickerConfig.DefaultPath значение AssetPath.ToString()
1099 Записывает в PathPickerConfig.OnPathSelected значение FOnPathSelected::CreateSP(this, &SSelectPopulationClassFolderDlg::OnPathChange)
1100 Записывает в PathPickerConfig.bAddDefaultPath значение true
1102 Объявляет — FContentBrowserModule& ContentBrowserModule = FModuleManager::LoadModuleChecked<FContentBrowserModule>("ContentBrowser");
1104 Вызывает SWindow::Construct(SWindow::FArguments() .Title(LOCTEXT("SSelectFolderDlg_Title", "Select target folder to store the instances")) .SupportsMinimize(false) .SupportsMaximize(false) //.SizingRule( ESizingRule::Autosized ) .ClientSize(FVector2D(450, 450)) [ SNew(SVerticalBox) + SVerticalBox::Slot() // Add user input block .Padding(2) [ SNew(SBorder) .BorderImage(FAppStyle::GetBrush("ToolPanel.GroupBorder")) [ SNew(SVerticalBox) + SVerticalBox::Slot() .AutoHeight() [ SNew(STextBlock) .Text(LOCTEXT("SelectPath", "Select Path")) .Font(FSlateFontInfo(FCoreStyle::GetDefaultFont(), 14, "Regular")) ] + SVerticalBox::Slot() .FillHeight(1) .Padding(3) [ ContentBrowserModule.Get().CreatePathPicker(PathPickerConfig) ] + SVerticalBox::Slot() .AutoHeight() [ SNew(STextBlock) .Text(LOCTEXT("FileName", "File Name")) .Font(FSlateFontInfo(FCoreStyle::GetDefaultFont(), 14, "Regular")) ] + SVerticalBox::Slot() .AutoHeight() [ SNew(SEditableTextBox) .Text(InArgs._DefaultFileName) .OnTextCommitted(this, &SSelectPopulationClassFolderDlg::OnNameChange) .MinDesiredWidth(250) ] ] ] + SVerticalBox::Slot() .AutoHeight() .HAlign(HAlign_Right) .Padding(5) [ SNew(SUniformGridPanel) .SlotPadding(FAppStyle::GetMargin("StandardDialog.SlotPadding")) .MinDesiredSlotWidth(FAppStyle::GetFloat("StandardDialog.MinDesiredSlotWidth")) .MinDesiredSlotHeight(FAppStyle::GetFloat("StandardDialog.MinDesiredSlotHeight")) + SUniformGridPanel::Slot(0, 0) [ SNew(SButton) .HAlign(HAlign_Center) .ContentPadding(FAppStyle::GetMargin("StandardDialog.ContentPadding")) .Text(LOCTEXT("OK", "OK")) .OnClicked(this, &SSelectPopulationClassFolderDlg::OnButtonClick, EAppReturnType::Ok) ] + SUniformGridPanel::Slot(1, 0) [ SNew(SButton) .HAlign(HAlign_Center) .ContentPadding(FAppStyle::GetMargin("StandardDialog.ContentPadding")) .Text(LOCTEXT("Cancel", "Cancel")) .OnClicked(this, &SSelectPopulationClassFolderDlg::OnButtonClick, EAppReturnType::Cancel) ] ] ])
```

<a id="sym-276442"></a>

## SSelectPopulationClassFolderDlg::OnPathChange

Plugins/Experimental/MutablePopulation/Source/CustomizableObjectPopulationEditor/Private/MuCOPE/CustomizableObjectPopulationClassEditor.cpp, строка 1186 · function

```
void SSelectPopulationClassFolderDlg::OnPathChange(const FString & NewPath)
```

AST · строки 1186–1189

```
1188 Записывает в AssetPath значение FText::FromString(NewPath)
```

<a id="sym-276443"></a>

## SSelectPopulationClassFolderDlg::OnButtonClick

Plugins/Experimental/MutablePopulation/Source/CustomizableObjectPopulationEditor/Private/MuCOPE/CustomizableObjectPopulationClassEditor.cpp, строка 1191 · function

```
FReply SSelectPopulationClassFolderDlg::OnButtonClick(EAppReturnType::Type ButtonID)
```

AST · строки 1191–1198

```
1193 Записывает в UserResponse значение ButtonID
1195 Вызывает RequestDestroyWindow()
1197 Возвращает FReply::Handled()
```

<a id="sym-276444"></a>

## SSelectPopulationClassFolderDlg::OnNameChange

Plugins/Experimental/MutablePopulation/Source/CustomizableObjectPopulationEditor/Private/MuCOPE/CustomizableObjectPopulationClassEditor.cpp, строка 1201 · function

```
void SSelectPopulationClassFolderDlg::OnNameChange(const FText & NewName,ETextCommit::Type CommitInfo)
```

Выполняет присваивание FileName из NewName. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 1201–1204

```
1203 Записывает в FileName значение NewName
```

<a id="sym-276445"></a>

## SSelectPopulationClassFolderDlg::ShowModal

Plugins/Experimental/MutablePopulation/Source/CustomizableObjectPopulationEditor/Private/MuCOPE/CustomizableObjectPopulationClassEditor.cpp, строка 1207 · function

```
EAppReturnType::Type SSelectPopulationClassFolderDlg::ShowModal()
```

AST · строки 1207–1211

```
1209 Вызывает GEditor->EditorAddModalWindow(SharedThis(this))
1210 Возвращает UserResponse
```

<a id="sym-276446"></a>

## SSelectPopulationClassFolderDlg::GetAssetPath

Plugins/Experimental/MutablePopulation/Source/CustomizableObjectPopulationEditor/Private/MuCOPE/CustomizableObjectPopulationClassEditor.cpp, строка 1213 · function

```
FString SSelectPopulationClassFolderDlg::GetAssetPath()
```

Возвращает результат AssetPath.ToString без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 1213–1216

```
1215 Возвращает AssetPath.ToString()
```

<a id="sym-276447"></a>

## SSelectPopulationClassFolderDlg::GetFileName

Plugins/Experimental/MutablePopulation/Source/CustomizableObjectPopulationEditor/Private/MuCOPE/CustomizableObjectPopulationClassEditor.cpp, строка 1219 · function

```
FString SSelectPopulationClassFolderDlg::GetFileName()
```

Возвращает результат FileName.ToString без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 1219–1222

```
1221 Возвращает FileName.ToString()
```

<a id="sym-276448"></a>

## FCustomizableObjectPopulationClassEditor::FCustomizableObjectPopulationClassEditor

Plugins/Experimental/MutablePopulation/Source/CustomizableObjectPopulationEditor/Private/MuCOPE/CustomizableObjectPopulationClassEditor.h, строка 30 · prototype

```
FCustomizableObjectPopulationClassEditor::FCustomizableObjectPopulationClassEditor()
```

[Разбор связанной реализации](symbols-0277.md#sym-276389)

<a id="sym-276449"></a>

## FCustomizableObjectPopulationClassEditor::~FCustomizableObjectPopulationClassEditor

Plugins/Experimental/MutablePopulation/Source/CustomizableObjectPopulationEditor/Private/MuCOPE/CustomizableObjectPopulationClassEditor.h, строка 31 · prototype

```
FCustomizableObjectPopulationClassEditor::~FCustomizableObjectPopulationClassEditor()
```

[Разбор связанной реализации](symbols-0277.md#sym-276390)

<a id="sym-276450"></a>

## FCustomizableObjectPopulationClassEditor::RegisterTabSpawners

Plugins/Experimental/MutablePopulation/Source/CustomizableObjectPopulationEditor/Private/MuCOPE/CustomizableObjectPopulationClassEditor.h, строка 34 · prototype

```
void FCustomizableObjectPopulationClassEditor::RegisterTabSpawners(const TSharedRef<class FTabManager> & InTabManager)
```

[Разбор связанной реализации](symbols-0277.md#sym-276387)

Комментарий исходника

```
FGCObjet functions
```

<a id="sym-276451"></a>

## FCustomizableObjectPopulationClassEditor::UnregisterTabSpawners

Plugins/Experimental/MutablePopulation/Source/CustomizableObjectPopulationEditor/Private/MuCOPE/CustomizableObjectPopulationClassEditor.h, строка 35 · prototype

```
void FCustomizableObjectPopulationClassEditor::UnregisterTabSpawners(const TSharedRef<class FTabManager> & InTabManager)
```

[Разбор связанной реализации](symbols-0277.md#sym-276388)

<a id="sym-276452"></a>

## FCustomizableObjectPopulationClassEditor::InitCustomizableObjectPopulationClassEditor

Plugins/Experimental/MutablePopulation/Source/CustomizableObjectPopulationEditor/Private/MuCOPE/CustomizableObjectPopulationClassEditor.h, строка 38 · prototype

```
void FCustomizableObjectPopulationClassEditor::InitCustomizableObjectPopulationClassEditor(const EToolkitMode::Type Mode,const TSharedPtr<IToolkitHost> & InitToolkitHost,UCustomizableObjectPopulationClass * InObject)
```

[Разбор связанной реализации](symbols-0277.md#sym-276391)

Комментарий исходника

```
Editor init
```

<a id="sym-276453"></a>

## FCustomizableObjectPopulationClassEditor::GetToolkitFName

Plugins/Experimental/MutablePopulation/Source/CustomizableObjectPopulationEditor/Private/MuCOPE/CustomizableObjectPopulationClassEditor.h, строка 41 · prototype

```
FName FCustomizableObjectPopulationClassEditor::GetToolkitFName() const
```

[Разбор связанной реализации](symbols-0277.md#sym-276392)

Комментарий исходника

```
IToolkit interface
```

<a id="sym-276454"></a>

## FCustomizableObjectPopulationClassEditor::GetBaseToolkitName

Plugins/Experimental/MutablePopulation/Source/CustomizableObjectPopulationEditor/Private/MuCOPE/CustomizableObjectPopulationClassEditor.h, строка 42 · prototype

```
FText FCustomizableObjectPopulationClassEditor::GetBaseToolkitName() const
```

[Разбор связанной реализации](symbols-0277.md#sym-276393)

<a id="sym-276455"></a>

## FCustomizableObjectPopulationClassEditor::GetToolkitName

Plugins/Experimental/MutablePopulation/Source/CustomizableObjectPopulationEditor/Private/MuCOPE/CustomizableObjectPopulationClassEditor.h, строка 43 · prototype

```
FText FCustomizableObjectPopulationClassEditor::GetToolkitName() const
```

[Разбор связанной реализации](symbols-0277.md#sym-276394)

<a id="sym-276456"></a>

## FCustomizableObjectPopulationClassEditor::GetWorldCentricTabPrefix

Plugins/Experimental/MutablePopulation/Source/CustomizableObjectPopulationEditor/Private/MuCOPE/CustomizableObjectPopulationClassEditor.h, строка 44 · prototype

```
FString FCustomizableObjectPopulationClassEditor::GetWorldCentricTabPrefix() const
```

[Разбор связанной реализации](symbols-0277.md#sym-276395)

<a id="sym-276457"></a>

## FCustomizableObjectPopulationClassEditor::GetWorldCentricTabColorScale

Plugins/Experimental/MutablePopulation/Source/CustomizableObjectPopulationEditor/Private/MuCOPE/CustomizableObjectPopulationClassEditor.h, строка 45 · prototype

```
FLinearColor FCustomizableObjectPopulationClassEditor::GetWorldCentricTabColorScale() const
```

[Разбор связанной реализации](symbols-0277.md#sym-276396)

<a id="sym-276458"></a>

## FCustomizableObjectPopulationClassEditor::IsTickable

Plugins/Experimental/MutablePopulation/Source/CustomizableObjectPopulationEditor/Private/MuCOPE/CustomizableObjectPopulationClassEditor.h, строка 48 · prototype

```
bool FCustomizableObjectPopulationClassEditor::IsTickable(void) const
```

[Разбор связанной реализации](symbols-0277.md#sym-276397)

Комментарий исходника

```
FTickableGameObject interface
```

<a id="sym-276459"></a>

## FCustomizableObjectPopulationClassEditor::Tick

Plugins/Experimental/MutablePopulation/Source/CustomizableObjectPopulationEditor/Private/MuCOPE/CustomizableObjectPopulationClassEditor.h, строка 49 · prototype

```
void FCustomizableObjectPopulationClassEditor::Tick(float InDeltaTime)
```

[Разбор связанной реализации](symbols-0277.md#sym-276398)

<a id="sym-276460"></a>

## FCustomizableObjectPopulationClassEditor::GetStatId

Plugins/Experimental/MutablePopulation/Source/CustomizableObjectPopulationEditor/Private/MuCOPE/CustomizableObjectPopulationClassEditor.h, строка 50 · prototype

```
TStatId FCustomizableObjectPopulationClassEditor::GetStatId() const
```

[Разбор связанной реализации](symbols-0277.md#sym-276399)

<a id="sym-276461"></a>

## FCustomizableObjectPopulationClassEditor::AddReferencedObjects

Plugins/Experimental/MutablePopulation/Source/CustomizableObjectPopulationEditor/Private/MuCOPE/CustomizableObjectPopulationClassEditor.h, строка 53 · prototype

```
void FCustomizableObjectPopulationClassEditor::AddReferencedObjects(FReferenceCollector & Collector)
```

[Разбор связанной реализации](symbols-0277.md#sym-276400)

Комментарий исходника

```
FSerializableObject interface
```

<a id="sym-276462"></a>

## FCustomizableObjectPopulationClassEditor::GetCustomAsset

Plugins/Experimental/MutablePopulation/Source/CustomizableObjectPopulationEditor/Private/MuCOPE/CustomizableObjectPopulationClassEditor.h, строка 56 · function

```
UCustomizableObjectPopulationClass * FCustomizableObjectPopulationClassEditor::GetCustomAsset()
```

AST · строки 56–56

```
56 Возвращает PopulationClass
```

<a id="sym-276463"></a>

## FCustomizableObjectPopulationClassEditor::SetCustomAsset

Plugins/Experimental/MutablePopulation/Source/CustomizableObjectPopulationEditor/Private/MuCOPE/CustomizableObjectPopulationClassEditor.h, строка 57 · prototype

```
void FCustomizableObjectPopulationClassEditor::SetCustomAsset(UCustomizableObjectPopulationClass * InCustomAsset)
```

[Разбор связанной реализации](symbols-0277.md#sym-276401)

<a id="sym-276464"></a>

## FCustomizableObjectPopulationClassEditor::GetReferencerName

Plugins/Experimental/MutablePopulation/Source/CustomizableObjectPopulationEditor/Private/MuCOPE/CustomizableObjectPopulationClassEditor.h, строка 59 · function

```
FString FCustomizableObjectPopulationClassEditor::GetReferencerName() const
```

Возвращает результат TEXT с аргументами "FCustomizableObjectPopulationClassEditor". Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 59–62

```
61 Возвращает TEXT("FCustomizableObjectPopulationClassEditor")
```

<a id="sym-276465"></a>

## FCustomizableObjectPopulationClassEditor::SpawnTab_PopulationClassProperties

Plugins/Experimental/MutablePopulation/Source/CustomizableObjectPopulationEditor/Private/MuCOPE/CustomizableObjectPopulationClassEditor.h, строка 67 · prototype

```
TSharedRef<SDockTab> FCustomizableObjectPopulationClassEditor::SpawnTab_PopulationClassProperties(const FSpawnTabArgs & Args)
```

[Разбор связанной реализации](symbols-0277.md#sym-276402)

Комментарий исходника

```
Tab Spawners
```

<a id="sym-276466"></a>

## FCustomizableObjectPopulationClassEditor::SpawnTab_PopulationClassTagsTool

Plugins/Experimental/MutablePopulation/Source/CustomizableObjectPopulationEditor/Private/MuCOPE/CustomizableObjectPopulationClassEditor.h, строка 68 · prototype

```
TSharedRef<SDockTab> FCustomizableObjectPopulationClassEditor::SpawnTab_PopulationClassTagsTool(const FSpawnTabArgs & Args)
```

[Разбор связанной реализации](symbols-0277.md#sym-276403)

<a id="sym-276467"></a>

## FCustomizableObjectPopulationClassEditor::SpawnTab_CurveEditor

Plugins/Experimental/MutablePopulation/Source/CustomizableObjectPopulationEditor/Private/MuCOPE/CustomizableObjectPopulationClassEditor.h, строка 69 · prototype

```
TSharedRef<SDockTab> FCustomizableObjectPopulationClassEditor::SpawnTab_CurveEditor(const FSpawnTabArgs & Args)
```

[Разбор связанной реализации](symbols-0277.md#sym-276404)

<a id="sym-276468"></a>

## FCustomizableObjectPopulationClassEditor::SpawnTab_Viewport

Plugins/Experimental/MutablePopulation/Source/CustomizableObjectPopulationEditor/Private/MuCOPE/CustomizableObjectPopulationClassEditor.h, строка 70 · prototype

```
TSharedRef<SDockTab> FCustomizableObjectPopulationClassEditor::SpawnTab_Viewport(const FSpawnTabArgs & Args)
```

[Разбор связанной реализации](symbols-0277.md#sym-276405)

<a id="sym-276469"></a>

## FCustomizableObjectPopulationClassEditor::BindCommands

Plugins/Experimental/MutablePopulation/Source/CustomizableObjectPopulationEditor/Private/MuCOPE/CustomizableObjectPopulationClassEditor.h, строка 75 · prototype

```
void FCustomizableObjectPopulationClassEditor::BindCommands()
```

[Разбор связанной реализации](symbols-0277.md#sym-276406)

Комментарий исходника

```
Binds commands associated with the Static Mesh Editor.
```

<a id="sym-276470"></a>

## FCustomizableObjectPopulationClassEditor::ExpandToolBar

Plugins/Experimental/MutablePopulation/Source/CustomizableObjectPopulationEditor/Private/MuCOPE/CustomizableObjectPopulationClassEditor.h, строка 78 · prototype

```
void FCustomizableObjectPopulationClassEditor::ExpandToolBar()
```

[Разбор связанной реализации](symbols-0277.md#sym-276413)

Комментарий исходника

```
Adds the Customizable Object Population Editor commands to the default toolbar
```

<a id="sym-276471"></a>

## FCustomizableObjectPopulationClassEditor::SaveAsset_Execute

Plugins/Experimental/MutablePopulation/Source/CustomizableObjectPopulationEditor/Private/MuCOPE/CustomizableObjectPopulationClassEditor.h, строка 81 · prototype

```
void FCustomizableObjectPopulationClassEditor::SaveAsset_Execute()
```

[Разбор связанной реализации](symbols-0277.md#sym-276407)

Комментарий исходника

```
Save Customizable Object Population Class open in editor
```

<a id="sym-276472"></a>

## FCustomizableObjectPopulationClassEditor::CustomizableObjectCanBeSaved

Plugins/Experimental/MutablePopulation/Source/CustomizableObjectPopulationEditor/Private/MuCOPE/CustomizableObjectPopulationClassEditor.h, строка 83 · prototype

```
bool FCustomizableObjectPopulationClassEditor::CustomizableObjectCanBeSaved() const
```

[Разбор связанной реализации](symbols-0277.md#sym-276408)

<a id="sym-276473"></a>

## FCustomizableObjectPopulationClassEditor::SaveCustomizableObject

Plugins/Experimental/MutablePopulation/Source/CustomizableObjectPopulationEditor/Private/MuCOPE/CustomizableObjectPopulationClassEditor.h, строка 84 · prototype

```
void FCustomizableObjectPopulationClassEditor::SaveCustomizableObject()
```

[Разбор связанной реализации](symbols-0277.md#sym-276409)

<a id="sym-276474"></a>

## FCustomizableObjectPopulationClassEditor::EditorCurveCanBeSaved

Plugins/Experimental/MutablePopulation/Source/CustomizableObjectPopulationEditor/Private/MuCOPE/CustomizableObjectPopulationClassEditor.h, строка 85 · prototype

```
bool FCustomizableObjectPopulationClassEditor::EditorCurveCanBeSaved() const
```

[Разбор связанной реализации](symbols-0277.md#sym-276411)

<a id="sym-276475"></a>

## FCustomizableObjectPopulationClassEditor::SaveEditorCurve

Plugins/Experimental/MutablePopulation/Source/CustomizableObjectPopulationEditor/Private/MuCOPE/CustomizableObjectPopulationClassEditor.h, строка 86 · prototype

```
void FCustomizableObjectPopulationClassEditor::SaveEditorCurve()
```

[Разбор связанной реализации](symbols-0277.md#sym-276412)

<a id="sym-276476"></a>

## FCustomizableObjectPopulationClassEditor::CanOpenInstance

Plugins/Experimental/MutablePopulation/Source/CustomizableObjectPopulationEditor/Private/MuCOPE/CustomizableObjectPopulationClassEditor.h, строка 90 · prototype

```
bool FCustomizableObjectPopulationClassEditor::CanOpenInstance()
```

[Разбор связанной реализации](symbols-0277.md#sym-276428)

Комментарий исходника

```
Instance inspection functions
```

<a id="sym-276477"></a>

## FCustomizableObjectPopulationClassEditor::OpenInstance

Plugins/Experimental/MutablePopulation/Source/CustomizableObjectPopulationEditor/Private/MuCOPE/CustomizableObjectPopulationClassEditor.h, строка 91 · prototype

```
void FCustomizableObjectPopulationClassEditor::OpenInstance()
```

[Разбор связанной реализации](symbols-0277.md#sym-276429)

<a id="sym-276478"></a>

## FCustomizableObjectPopulationClassEditor::OpenSkeletalMesh

Plugins/Experimental/MutablePopulation/Source/CustomizableObjectPopulationEditor/Private/MuCOPE/CustomizableObjectPopulationClassEditor.h, строка 92 · prototype

```
void FCustomizableObjectPopulationClassEditor::OpenSkeletalMesh()
```

[Разбор связанной реализации](symbols-0277.md#sym-276430)

<a id="sym-276479"></a>

## FCustomizableObjectPopulationClassEditor::CanOpenCustomizableObjectEditor

Plugins/Experimental/MutablePopulation/Source/CustomizableObjectPopulationEditor/Private/MuCOPE/CustomizableObjectPopulationClassEditor.h, строка 96 · prototype

```
bool FCustomizableObjectPopulationClassEditor::CanOpenCustomizableObjectEditor()
```

[Разбор связанной реализации](symbols-0277.md#sym-276415)

Комментарий исходника

```
Opens the Customizable Object into an editor
```

<a id="sym-276480"></a>

## FCustomizableObjectPopulationClassEditor::OpenCustomizableObjectInEditor

Plugins/Experimental/MutablePopulation/Source/CustomizableObjectPopulationEditor/Private/MuCOPE/CustomizableObjectPopulationClassEditor.h, строка 97 · prototype

```
void FCustomizableObjectPopulationClassEditor::OpenCustomizableObjectInEditor()
```

[Разбор связанной реализации](symbols-0277.md#sym-276416)

<a id="sym-276481"></a>

## FCustomizableObjectPopulationClassEditor::TestPopulationClass

Plugins/Experimental/MutablePopulation/Source/CustomizableObjectPopulationEditor/Private/MuCOPE/CustomizableObjectPopulationClassEditor.h, строка 100 · prototype

```
void FCustomizableObjectPopulationClassEditor::TestPopulationClass()
```

[Разбор связанной реализации](symbols-0277.md#sym-276424)

Комментарий исходника

```
Generate instances in the viewport to test the population
```

<a id="sym-276482"></a>

## FCustomizableObjectPopulationClassEditor::GenerateTestPopulationMenuContent

Plugins/Experimental/MutablePopulation/Source/CustomizableObjectPopulationEditor/Private/MuCOPE/CustomizableObjectPopulationClassEditor.h, строка 102 · prototype

```
TSharedRef<SWidget> FCustomizableObjectPopulationClassEditor::GenerateTestPopulationMenuContent(TSharedRef<FUICommandList> InCommandList)
```

[Разбор связанной реализации](symbols-0277.md#sym-276417)

<a id="sym-276483"></a>

## FCustomizableObjectPopulationClassEditor::GetTestPopulationInstancesNum

Plugins/Experimental/MutablePopulation/Source/CustomizableObjectPopulationEditor/Private/MuCOPE/CustomizableObjectPopulationClassEditor.h, строка 104 · prototype

```
TOptional<int32> FCustomizableObjectPopulationClassEditor::GetTestPopulationInstancesNum() const
```

[Разбор связанной реализации](symbols-0277.md#sym-276422)

<a id="sym-276484"></a>

## FCustomizableObjectPopulationClassEditor::OnTestPopulationInstancesNumChanged

Plugins/Experimental/MutablePopulation/Source/CustomizableObjectPopulationEditor/Private/MuCOPE/CustomizableObjectPopulationClassEditor.h, строка 105 · prototype

```
void FCustomizableObjectPopulationClassEditor::OnTestPopulationInstancesNumChanged(int32 Value)
```

[Разбор связанной реализации](symbols-0277.md#sym-276423)

<a id="sym-276485"></a>

## FCustomizableObjectPopulationClassEditor::GeneratePopulationClassInstancesMenuContent

Plugins/Experimental/MutablePopulation/Source/CustomizableObjectPopulationEditor/Private/MuCOPE/CustomizableObjectPopulationClassEditor.h, строка 107 · prototype

```
TSharedRef<SWidget> FCustomizableObjectPopulationClassEditor::GeneratePopulationClassInstancesMenuContent(TSharedRef<FUICommandList> InCommandList)
```

[Разбор связанной реализации](symbols-0277.md#sym-276425)

<a id="sym-276486"></a>

## FCustomizableObjectPopulationClassEditor::GetPopulationClassAssetInstancesNum

Plugins/Experimental/MutablePopulation/Source/CustomizableObjectPopulationEditor/Private/MuCOPE/CustomizableObjectPopulationClassEditor.h, строка 108 · prototype

```
TOptional<int32> FCustomizableObjectPopulationClassEditor::GetPopulationClassAssetInstancesNum() const
```

[Разбор связанной реализации](symbols-0277.md#sym-276426)

<a id="sym-276487"></a>

## FCustomizableObjectPopulationClassEditor::OnPopulationClassAssetInstancesNumChanged

Plugins/Experimental/MutablePopulation/Source/CustomizableObjectPopulationEditor/Private/MuCOPE/CustomizableObjectPopulationClassEditor.h, строка 109 · prototype

```
void FCustomizableObjectPopulationClassEditor::OnPopulationClassAssetInstancesNumChanged(int32 Value)
```

[Разбор связанной реализации](symbols-0277.md#sym-276427)

<a id="sym-276488"></a>

## FCustomizableObjectPopulationClassEditor::GeneratePopulationClassInstances

Plugins/Experimental/MutablePopulation/Source/CustomizableObjectPopulationEditor/Private/MuCOPE/CustomizableObjectPopulationClassEditor.h, строка 112 · prototype

```
void FCustomizableObjectPopulationClassEditor::GeneratePopulationClassInstances()
```

[Разбор связанной реализации](symbols-0277.md#sym-276440)

Комментарий исходника

```
Generates instance assets of the population
```

<a id="sym-276489"></a>

## FCustomizableObjectPopulationClassEditor::RecompileAllPopulations

Plugins/Experimental/MutablePopulation/Source/CustomizableObjectPopulationEditor/Private/MuCOPE/CustomizableObjectPopulationClassEditor.h, строка 115 · prototype

```
void FCustomizableObjectPopulationClassEditor::RecompileAllPopulations()
```

[Разбор связанной реализации](symbols-0277.md#sym-276410)

Комментарий исходника

```
Recompile all the populations where this class is referenced
```

<a id="sym-276490"></a>

## FCustomizableObjectPopulationClassEditorCommands::FCustomizableObjectPopulationClassEditorCommands

Plugins/Experimental/MutablePopulation/Source/CustomizableObjectPopulationEditor/Private/MuCOPE/CustomizableObjectPopulationClassEditorActions.cpp, строка 9 · function

```
FCustomizableObjectPopulationClassEditorCommands::FCustomizableObjectPopulationClassEditorCommands()
```

AST · строки 9–18

```
9 Инициализирует — : TCommands<FCustomizableObjectPopulationClassEditorCommands> ( "CustomizableObjectPopulationClassEditor", // Context name for fast lookup NSLOCTEXT("Contexts", "CustomizableObjectPopulationClassEditor", "CustomizableObject Population Class Editor"), // Localized context name for displaying NAME_None, // Parent FCustomizableObjectPopulationEditorStyle::GetStyleSetName() )
16 Пустое тело функции.
```

<a id="sym-276491"></a>

## FCustomizableObjectPopulationClassEditorCommands::RegisterCommands

Plugins/Experimental/MutablePopulation/Source/CustomizableObjectPopulationEditor/Private/MuCOPE/CustomizableObjectPopulationClassEditorActions.cpp, строка 20 · function

```
void FCustomizableObjectPopulationClassEditorCommands::RegisterCommands()
```

AST · строки 20–30

```
22 Вызывает UI_COMMAND(Save, "Save", "Save the Population Class.", EUserInterfaceActionType::Button, FInputChord())
23 Вызывает UI_COMMAND(SaveCustomizableObject, "Save CO", "Save the Customizable Object of the Population Class", EUserInterfaceActionType::Button, FInputChord())
24 Вызывает UI_COMMAND(OpenCustomizableObjectEditor, "Open Editor", "Open the Customizable Object Editor", EUserInterfaceActionType::Button, FInputChord())
25 Вызывает UI_COMMAND(SaveEditorCurve, "Save Editor Curve", "Save the Curve Asset Open in the Editor", EUserInterfaceActionType::Button, FInputChord())
26 Вызывает UI_COMMAND(TestPopulationClass, "Test Population Class", "Generate intances in the viewport to test the Population Class", EUserInterfaceActionType::Button, FInputChord())
27 Вызывает UI_COMMAND(GenerateInstances, "Generate Instances", "Generate random instances generated by this Population Class", EUserInterfaceActionType::Button, FInputChord())
28 Вызывает UI_COMMAND(InspectSelectedInstance, "Inspect Instance", "Open the Customizable Object Instance Editor to inspect the selected instance in the preview viewport", EUserInterfaceActionType::Button, FInputChord())
29 Вызывает UI_COMMAND(InspectSelectedSkeletalMesh, "Inspect Skeletal Mesh", "Open the skeletal mesh editor to inspect the selected instance in the preview viewport", EUserInterfaceActionType::Button, FInputChord())
```

<a id="sym-276492"></a>

## UCustomizableObjectPopulationClassFactory::UCustomizableObjectPopulationClassFactory

Plugins/Experimental/MutablePopulation/Source/CustomizableObjectPopulationEditor/Private/MuCOPE/CustomizableObjectPopulationClassFactory.cpp, строка 14 · function

```
UCustomizableObjectPopulationClassFactory::UCustomizableObjectPopulationClassFactory()
```

AST · строки 14–20

```
14 Инициализирует — : Super()
17 Записывает в bCreateNew значение true
18 Записывает в SupportedClass значение UCustomizableObjectPopulationClass::StaticClass()
19 Записывает в bEditAfterNew значение true
```

<a id="sym-276493"></a>

## UCustomizableObjectPopulationClassFactory::FactoryCreateNew

Plugins/Experimental/MutablePopulation/Source/CustomizableObjectPopulationEditor/Private/MuCOPE/CustomizableObjectPopulationClassFactory.cpp, строка 22 · function

```
UObject * UCustomizableObjectPopulationClassFactory::FactoryCreateNew(UClass * Class,UObject * InParent,FName Name,EObjectFlags Flags,UObject * Context,FFeedbackContext * Warn)
```

AST · строки 22–27

```
24 Объявляет — UCustomizableObjectPopulationClass* CustomizableObjectPopulation = NewObject<UCustomizableObjectPopulationClass>(InParent, Class, Name, Flags);
26 Возвращает CustomizableObjectPopulation
```

<a id="sym-276494"></a>

## UCustomizableObjectPopulationClassFactory::ShouldShowInNewMenu

Plugins/Experimental/MutablePopulation/Source/CustomizableObjectPopulationEditor/Private/MuCOPE/CustomizableObjectPopulationClassFactory.cpp, строка 29 · function

```
bool UCustomizableObjectPopulationClassFactory::ShouldShowInNewMenu() const
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 29–32

```
31 Возвращает true
```

<a id="sym-276495"></a>

## FCustomizableObjectPopulationEditor::RegisterTabSpawners

Plugins/Experimental/MutablePopulation/Source/CustomizableObjectPopulationEditor/Private/MuCOPE/CustomizableObjectPopulationEditor.cpp, строка 49 · function

```
void FCustomizableObjectPopulationEditor::RegisterTabSpawners(const TSharedRef<class FTabManager> & InTabManager)
```

AST · строки 49–60

```
51 Объявляет — const IWorkspaceMenuStructure& MenuStructure = WorkspaceMenu::GetMenuStructure();
53 Вызывает InTabManager->RegisterTabSpawner(PopulationPropertiesTabId, FOnSpawnTab::CreateSP(this, &FCustomizableObjectPopulationEditor::SpawnTab_PopulationProperties)) .SetDisplayName(LOCTEXT("PropertiesTab", "Properties")) .SetGroup(MenuStructure.GetToolsCategory())
57 Вызывает InTabManager->RegisterTabSpawner(PopulationViewportTabId, FOnSpawnTab::CreateSP(this, &FCustomizableObjectPopulationEditor::SpawnTab_Viewport)) .SetDisplayName(LOCTEXT("ViewportTab", "Viewport")) .SetGroup(MenuStructure.GetToolsCategory())
```

<a id="sym-276496"></a>

## FCustomizableObjectPopulationEditor::UnregisterTabSpawners

Plugins/Experimental/MutablePopulation/Source/CustomizableObjectPopulationEditor/Private/MuCOPE/CustomizableObjectPopulationEditor.cpp, строка 63 · function

```
void FCustomizableObjectPopulationEditor::UnregisterTabSpawners(const TSharedRef<class FTabManager> & InTabManager)
```

AST · строки 63–67

```
65 Вызывает InTabManager->UnregisterTabSpawner(PopulationPropertiesTabId)
66 Вызывает InTabManager->UnregisterTabSpawner(PopulationViewportTabId)
```

<a id="sym-276497"></a>

## FCustomizableObjectPopulationEditor::FCustomizableObjectPopulationEditor

Plugins/Experimental/MutablePopulation/Source/CustomizableObjectPopulationEditor/Private/MuCOPE/CustomizableObjectPopulationEditor.cpp, строка 70 · function

```
FCustomizableObjectPopulationEditor::FCustomizableObjectPopulationEditor()
```

Выполняет присваивание Population из nullptr. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 70–73

```
72 Записывает в Population значение nullptr
```

<a id="sym-276498"></a>

## FCustomizableObjectPopulationEditor::~FCustomizableObjectPopulationEditor

Plugins/Experimental/MutablePopulation/Source/CustomizableObjectPopulationEditor/Private/MuCOPE/CustomizableObjectPopulationEditor.cpp, строка 76 · function

```
FCustomizableObjectPopulationEditor::~FCustomizableObjectPopulationEditor()
```

Выполняет присваивание Population из nullptr. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 76–79

```
78 Записывает в Population значение nullptr
```

<a id="sym-276499"></a>

## FCustomizableObjectPopulationEditor::InitCustomizableObjectPopulationEditor

Plugins/Experimental/MutablePopulation/Source/CustomizableObjectPopulationEditor/Private/MuCOPE/CustomizableObjectPopulationEditor.cpp, строка 82 · function

```
void FCustomizableObjectPopulationEditor::InitCustomizableObjectPopulationEditor(const EToolkitMode::Type Mode,const TSharedPtr<IToolkitHost> & InitToolkitHost,UCustomizableObjectPopulation * InObject)
```

AST · строки 82–137

```
84 Записывает в Population значение InObject
86 Вызывает FCustomizableObjectPopulationEditorCommands::Register()
87 Вызывает BindCommands()
90 Объявляет — FPropertyEditorModule& PropPlugin = FModuleManager::LoadModuleChecked<FPropertyEditorModule>("PropertyEditor");
92 Объявляет — FDetailsViewArgs DetailsViewArgs;
93 Записывает в DetailsViewArgs.NotifyHook значение this
94 Записывает в DetailsViewArgs.NameAreaSettings значение FDetailsViewArgs::ENameAreaSettings::HideNameArea
95 Записывает в DetailsViewArgs.bAllowSearch значение false
96 Записывает в DetailsViewArgs.bShowObjectLabel значение false
98 Записывает в PopulationDetailsView значение PropPlugin.CreateDetailView(DetailsViewArgs)
99 Вызывает PopulationDetailsView->SetObject(Population)
101 Записывает в Viewport значение SNew(SCustomizableObjectPopulationEditorViewport)
104 Записывает в TestPopulationInstancesNum значение 10
105 Записывает в PopulationAssetInstancesNum значение 1
106 Записывает в ViewportColumns значение 5
107 Записывает в InstanceSeparation значение 100
110 Объявляет — const TSharedRef<FTabManager::FLayout> StandaloneDefaultLayout = FTabManager::NewLayout("Standalone_CustomizableObjectPopulationEditor_Layout_v1") ->AddArea ( FTabManager::NewPrimaryArea()->SetOrientation(Orient_Vertical) ->Split ( FTabManager::NewSplitter()->SetOrientation(Orient_Horizontal)->SetSizeCoefficient(0.9f) ->Split ( FTabManager::NewStack() ->SetSizeCoefficient(0.5f) ->AddTab(PopulationPropertiesTabId, ETabState::OpenedTab)->SetHideTabWell(true) ) ->Split ( FTabManager::NewStack() ->SetSizeCoefficient(0.5f) ->AddTab(PopulationViewportTabId, ETabState::OpenedTab)->SetHideTabWell(true) ) ) );
132 Вызывает ExtendToolbar()
134 Объявляет — const bool bCreateDefaultStandaloneMenu = true;
135 Объявляет — const bool bCreateDefaultToolbar = true;
136 Вызывает FAssetEditorToolkit::InitAssetEditor(Mode, InitToolkitHost, CustomizableObjectPopulationEditorAppIdentifier, StandaloneDefaultLayout, bCreateDefaultStandaloneMenu, bCreateDefaultToolbar, InObject)
```

<a id="sym-276500"></a>

## FCustomizableObjectPopulationEditor::GetToolkitFName

Plugins/Experimental/MutablePopulation/Source/CustomizableObjectPopulationEditor/Private/MuCOPE/CustomizableObjectPopulationEditor.cpp, строка 139 · function

```
FName FCustomizableObjectPopulationEditor::GetToolkitFName() const
```

Возвращает результат FName с аргументами "CustomizableObjectPopulationEditor". Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 139–142

```
141 Возвращает FName("CustomizableObjectPopulationEditor")
```

<a id="sym-276501"></a>

## FCustomizableObjectPopulationEditor::GetBaseToolkitName

Plugins/Experimental/MutablePopulation/Source/CustomizableObjectPopulationEditor/Private/MuCOPE/CustomizableObjectPopulationEditor.cpp, строка 145 · function

```
FText FCustomizableObjectPopulationEditor::GetBaseToolkitName() const
```

Возвращает результат LOCTEXT с аргументами "ToolkitName", "Customizable Object Population Editor". Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 145–148

```
147 Возвращает LOCTEXT("ToolkitName", "Customizable Object Population Editor")
```

<a id="sym-276502"></a>

## FCustomizableObjectPopulationEditor::GetToolkitName

Plugins/Experimental/MutablePopulation/Source/CustomizableObjectPopulationEditor/Private/MuCOPE/CustomizableObjectPopulationEditor.cpp, строка 151 · function

```
FText FCustomizableObjectPopulationEditor::GetToolkitName() const
```

AST · строки 151–154

```
153 Возвращает FText::FromString(GetEditingObject()->GetName())
```

<a id="sym-276503"></a>

## FCustomizableObjectPopulationEditor::GetWorldCentricTabPrefix

Plugins/Experimental/MutablePopulation/Source/CustomizableObjectPopulationEditor/Private/MuCOPE/CustomizableObjectPopulationEditor.cpp, строка 157 · function

```
FString FCustomizableObjectPopulationEditor::GetWorldCentricTabPrefix() const
```

AST · строки 157–160

```
159 Возвращает LOCTEXT("WorldCentricTabPrefix", "CustomizableObjectPopulation").ToString()
```

<a id="sym-276504"></a>

## FCustomizableObjectPopulationEditor::GetWorldCentricTabColorScale

Plugins/Experimental/MutablePopulation/Source/CustomizableObjectPopulationEditor/Private/MuCOPE/CustomizableObjectPopulationEditor.cpp, строка 163 · function

```
FLinearColor FCustomizableObjectPopulationEditor::GetWorldCentricTabColorScale() const
```

Возвращает результат FLinearColor с аргументами 0.3f, 0.2f, 0.5f, 0.5f. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 163–166

```
165 Возвращает FLinearColor(0.3f, 0.2f, 0.5f, 0.5f)
```

<a id="sym-276505"></a>

## FCustomizableObjectPopulationEditor::IsTickable

Plugins/Experimental/MutablePopulation/Source/CustomizableObjectPopulationEditor/Private/MuCOPE/CustomizableObjectPopulationEditor.cpp, строка 169 · function

```
bool FCustomizableObjectPopulationEditor::IsTickable(void) const
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 169–172

```
171 Возвращает true
```

<a id="sym-276506"></a>

## FCustomizableObjectPopulationEditor::Tick

Plugins/Experimental/MutablePopulation/Source/CustomizableObjectPopulationEditor/Private/MuCOPE/CustomizableObjectPopulationEditor.cpp, строка 175 · function

```
void FCustomizableObjectPopulationEditor::Tick(float InDeltaTime)
```

AST · строки 175–178

```
176 Пустое тело функции.
```

<a id="sym-276507"></a>

## FCustomizableObjectPopulationEditor::GetStatId

Plugins/Experimental/MutablePopulation/Source/CustomizableObjectPopulationEditor/Private/MuCOPE/CustomizableObjectPopulationEditor.cpp, строка 181 · function

```
TStatId FCustomizableObjectPopulationEditor::GetStatId() const
```

Передаёт управление RETURN_QUICK_DECLARE_CYCLE_STAT с аргументами FCustomizableObjectPopulationEditor, STATGROUP_Tickables. Сам вызов записан как отдельная инструкция.

AST · строки 181–184

```
183 Вызывает RETURN_QUICK_DECLARE_CYCLE_STAT(FCustomizableObjectPopulationEditor, STATGROUP_Tickables)
```

<a id="sym-276508"></a>

## FCustomizableObjectPopulationEditor::AddReferencedObjects

Plugins/Experimental/MutablePopulation/Source/CustomizableObjectPopulationEditor/Private/MuCOPE/CustomizableObjectPopulationEditor.cpp, строка 187 · function

```
void FCustomizableObjectPopulationEditor::AddReferencedObjects(FReferenceCollector & Collector)
```

Передаёт управление Collector.AddReferencedObject с аргументами Population. Сам вызов записан как отдельная инструкция.

AST · строки 187–190

```
189 Вызывает Collector.AddReferencedObject(Population)
```

<a id="sym-276509"></a>

## FCustomizableObjectPopulationEditor::SetCustomAsset

Plugins/Experimental/MutablePopulation/Source/CustomizableObjectPopulationEditor/Private/MuCOPE/CustomizableObjectPopulationEditor.cpp, строка 193 · function

```
void FCustomizableObjectPopulationEditor::SetCustomAsset(UCustomizableObjectPopulation * InCustomAsset)
```

Выполняет присваивание Population из InCustomAsset. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 193–196

```
195 Записывает в Population значение InCustomAsset
```

<a id="sym-276510"></a>

## FCustomizableObjectPopulationEditor::SpawnTab_PopulationProperties

Plugins/Experimental/MutablePopulation/Source/CustomizableObjectPopulationEditor/Private/MuCOPE/CustomizableObjectPopulationEditor.cpp, строка 199 · function

```
TSharedRef<SDockTab> FCustomizableObjectPopulationEditor::SpawnTab_PopulationProperties(const FSpawnTabArgs & Args)
```

AST · строки 199–208

```
201 Вызывает check(Args.GetTabId() == PopulationPropertiesTabId)
203 Возвращает SNew(SDockTab) .Label(FText::FromString(GetTabPrefix() + LOCTEXT("PopulationEditorProperties_TabTitle", "Population Properties").ToString())) [ PopulationDetailsView.ToSharedRef() ]
```

<a id="sym-276511"></a>

## FCustomizableObjectPopulationEditor::SpawnTab_Viewport

Plugins/Experimental/MutablePopulation/Source/CustomizableObjectPopulationEditor/Private/MuCOPE/CustomizableObjectPopulationEditor.cpp, строка 211 · function

```
TSharedRef<SDockTab> FCustomizableObjectPopulationEditor::SpawnTab_Viewport(const FSpawnTabArgs & Args)
```

AST · строки 211–220

```
213 Вызывает check(Args.GetTabId() == PopulationViewportTabId)
215 Возвращает SNew(SDockTab) .Label(FText::FromString(GetTabPrefix() + LOCTEXT("PopulationEditorViewport_TabTitle", "Population Viewport").ToString())) [ Viewport.ToSharedRef() ]
```

<a id="sym-276512"></a>

## FCustomizableObjectPopulationEditor::BindCommands

Plugins/Experimental/MutablePopulation/Source/CustomizableObjectPopulationEditor/Private/MuCOPE/CustomizableObjectPopulationEditor.cpp, строка 223 · function

```
void FCustomizableObjectPopulationEditor::BindCommands()
```

AST · строки 223–251

```
225 Объявляет — const FCustomizableObjectPopulationEditorCommands& Commands = FCustomizableObjectPopulationEditorCommands::Get();
227 Объявляет — const TSharedRef<FUICommandList>& UICommandList = GetToolkitCommands();
230 Вызывает UICommandList->MapAction( Commands.TestPopulation, FExecuteAction::CreateSP(this, &FCustomizableObjectPopulationEditor::TestPopulation), FIsActionChecked())
235 Вызывает UICommandList->MapAction( Commands.GenerateInstances, FExecuteAction::CreateSP(this, &FCustomizableObjectPopulationEditor::GeneratePopulationInstances), FIsActionChecked())
240 Вызывает UICommandList->MapAction( Commands.InspectSelectedInstance, FExecuteAction::CreateSP(this, &FCustomizableObjectPopulationEditor::OpenInstance), FCanExecuteAction::CreateSP(this, &FCustomizableObjectPopulationEditor::CanOpenInstance), FIsActionChecked())
246 Вызывает UICommandList->MapAction( Commands.InspectSelectedSkeletalMesh, FExecuteAction::CreateSP(this, &FCustomizableObjectPopulationEditor::OpenSkeletalMesh), FCanExecuteAction::CreateSP(this, &FCustomizableObjectPopulationEditor::CanOpenInstance), FIsActionChecked())
```

<a id="sym-276513"></a>

## FCustomizableObjectPopulationEditor::SaveAsset_Execute

Plugins/Experimental/MutablePopulation/Source/CustomizableObjectPopulationEditor/Private/MuCOPE/CustomizableObjectPopulationEditor.cpp, строка 254 · function

```
void FCustomizableObjectPopulationEditor::SaveAsset_Execute()
```

AST · строки 254–270

```
256 Если (Population && Population->IsValidPopulation())
258   Если (UPackage* Package = Population->GetOutermost())
260     Вызывает Population->CompilePopulation(NewObject<UCustomizableObjectPopulationGenerator>(Package, FName("PopulationGenerator")))
262     Объявляет — TArray<UPackage*> PackagesToSave;
263     Вызывает PackagesToSave.Add(Package)
265     Вызывает Population->MarkPackageDirty()
267     Вызывает FEditorFileUtils::PromptForCheckoutAndSave(PackagesToSave, false, false)
```

<a id="sym-276514"></a>

## FCustomizableObjectPopulationEditor::ExtendToolbar

Plugins/Experimental/MutablePopulation/Source/CustomizableObjectPopulationEditor/Private/MuCOPE/CustomizableObjectPopulationEditor.cpp, строка 273 · function

```
void FCustomizableObjectPopulationEditor::ExtendToolbar()
```

AST · строки 273–330

```
275 Объявляет — TSharedPtr<FUICommandList> CommandList = GetToolkitCommands();
277 Операция — struct Local { static void FillToolbar(FToolBarBuilder& ToolbarBuilder, FCustomizableObjectPopulationEditor* Editor, TSharedPtr<FUICommandList> CommandList) { // Population actions // Test Population ToolbarBuilder.BeginSection("Test"); ToolbarBuilder.AddToolBarButton(FCustomizableObjectPopulationEditorCommands::Get().TestPopulation); ToolbarBuilder.AddComboButton( FUIAction(), FOnGetContent::CreateSP(Editor, &FCustomizableObjectPopulationEditor::GenerateTestPopulationMenuContent, CommandList.ToSharedRef()), LOCTEXT("Test_Population_Label", "Population Test Options"), LOCTEXT("Test_Population_Tooltip", "Change Population Options"), FSlateIcon(FAppStyle::GetAppStyleSetName(), "LevelEditor.RepeatLastPlay"), true ); // Generate Instances ToolbarBuilder.AddToolBarButton(FCustomizableObjectPopulationEditorCommands::Get().GenerateInstances); ToolbarBuilder.AddComboButton( FUIAction(), FOnGetContent::CreateSP(Editor, &FCustomizableObjectPopulationEditor::GeneratePopulationInstancesMenuContent, CommandList.ToSharedRef()), LOCTEXT("Population_Assets_Label", "Population Assets Options"), LOCTEXT("Population_Assets_Tooltip", "Change Population Options"), FSlateIcon(FAppStyle::GetAppStyleSetName(), "LevelEditor.RepeatLastPlay"), true ); ToolbarBuilder.EndSection(); ToolbarBuilder.BeginSection("Instance Inspector"); ToolbarBuilder.AddToolBarButton(FCustomizableObjectPopulationEditorCommands::Get().InspectSelectedInstance); ToolbarBuilder.AddToolBarButton(FCustomizableObjectPopulationEditorCommands::Get().InspectSelectedSkeletalMesh); ToolbarBuilder.EndSection(); } }
318 Объявляет — TSharedPtr<FExtender> ToolbarExtender = MakeShareable(new FExtender);
320 Вызывает ToolbarExtender->AddToolBarExtension( "Asset", EExtensionHook::After, GetToolkitCommands(), FToolBarExtensionDelegate::CreateStatic(&Local::FillToolbar, this, CommandList))
326 Вызывает AddToolbarExtender(ToolbarExtender)
328 Объявляет — ICustomizableObjectPopulationEditorModule* CustomizableObjectPopulationEditorModule = &FModuleManager::LoadModuleChecked<ICustomizableObjectPopulationEditorModule>("CustomizableObjectPopulationEditor");
329 Вызывает AddToolbarExtender(CustomizableObjectPopulationEditorModule->GetCustomizableObjectPopulationEditorToolBarExtensibilityManager()->GetAllExtenders())
```

<a id="sym-276515"></a>

## FCustomizableObjectPopulationEditor::ExtendToolbar::Local::FillToolbar

Plugins/Experimental/MutablePopulation/Source/CustomizableObjectPopulationEditor/Private/MuCOPE/CustomizableObjectPopulationEditor.cpp, строка 279 · function

```
void FCustomizableObjectPopulationEditor::ExtendToolbar::Local::FillToolbar(FToolBarBuilder & ToolbarBuilder,FCustomizableObjectPopulationEditor * Editor,TSharedPtr<FUICommandList> CommandList)
```

AST · строки 279–315

```
283 Вызывает ToolbarBuilder.BeginSection("Test")
285 Вызывает ToolbarBuilder.AddToolBarButton(FCustomizableObjectPopulationEditorCommands::Get().TestPopulation)
286 Вызывает ToolbarBuilder.AddComboButton( FUIAction(), FOnGetContent::CreateSP(Editor, &FCustomizableObjectPopulationEditor::GenerateTestPopulationMenuContent, CommandList.ToSharedRef()), LOCTEXT("Test_Population_Label", "Population Test Options"), LOCTEXT("Test_Population_Tooltip", "Change Population Options"), FSlateIcon(FAppStyle::GetAppStyleSetName(), "LevelEditor.RepeatLastPlay"), true )
296 Вызывает ToolbarBuilder.AddToolBarButton(FCustomizableObjectPopulationEditorCommands::Get().GenerateInstances)
297 Вызывает ToolbarBuilder.AddComboButton( FUIAction(), FOnGetContent::CreateSP(Editor, &FCustomizableObjectPopulationEditor::GeneratePopulationInstancesMenuContent, CommandList.ToSharedRef()), LOCTEXT("Population_Assets_Label", "Population Assets Options"), LOCTEXT("Population_Assets_Tooltip", "Change Population Options"), FSlateIcon(FAppStyle::GetAppStyleSetName(), "LevelEditor.RepeatLastPlay"), true )
306 Вызывает ToolbarBuilder.EndSection()
309 Вызывает ToolbarBuilder.BeginSection("Instance Inspector")
311 Вызывает ToolbarBuilder.AddToolBarButton(FCustomizableObjectPopulationEditorCommands::Get().InspectSelectedInstance)
312 Вызывает ToolbarBuilder.AddToolBarButton(FCustomizableObjectPopulationEditorCommands::Get().InspectSelectedSkeletalMesh)
314 Вызывает ToolbarBuilder.EndSection()
```

<a id="sym-276516"></a>

## FCustomizableObjectPopulationEditor::GenerateTestPopulationMenuContent

Plugins/Experimental/MutablePopulation/Source/CustomizableObjectPopulationEditor/Private/MuCOPE/CustomizableObjectPopulationEditor.cpp, строка 333 · function

```
TSharedRef<SWidget> FCustomizableObjectPopulationEditor::GenerateTestPopulationMenuContent(TSharedRef<FUICommandList> InCommandList)
```

AST · строки 333–375

```
335 Объявляет — const bool bShouldCloseWindowAfterMenuSelection = false;
336 Объявляет — FMenuBuilder MenuBuilder(bShouldCloseWindowAfterMenuSelection, InCommandList);
339 Вызывает MenuBuilder.BeginSection("Options", LOCTEXT("TestPopulation", "Options"))
341 Записывает в TestPopulationInstancesNumEntry значение SNew(SNumericEntryBox<int32>) .AllowSpin(true) .MinValue(1) .MaxValue(100) .MinSliderValue(1) .MaxSliderValue(100) .Value(this, &FCustomizableObjectPopulationEditor::GetTestPopulationInstancesNum) .OnValueChanged(this, &FCustomizableObjectPopulationEditor::OnTestPopulationInstancesNumChanged)
350 Вызывает MenuBuilder.AddWidget(TestPopulationInstancesNumEntry.ToSharedRef(), LOCTEXT("MutableStressTestInstanceCount", "Instance Count"))
352 Вызывает MenuBuilder.EndSection()
354 Вызывает MenuBuilder.BeginSection("Viewport Settings", LOCTEXT("PopulationClassTestViewportSettingsOptions", "Viewport Settings"))
356 Записывает в ViewportColumnsEntry значение SNew(SNumericEntryBox<int32>).AllowSpin(true) .MinValue(1).MaxValue(100) .MinSliderValue(1).MaxSliderValue(100) .Value_Lambda([this]()->int32 {return ViewportColumns; }) .OnValueChanged_Lambda([this](int32 NewValue) {ViewportColumns = NewValue; })
362 Вызывает MenuBuilder.AddWidget(ViewportColumnsEntry.ToSharedRef(), LOCTEXT("PopulationClassColumns", "Population Columns:"))
364 Записывает в InstanceSeparationEntry значение SNew(SNumericEntryBox<int32>).AllowSpin(true) .MinValue(1).MaxValue(1000) .MinSliderValue(1).MaxSliderValue(1000) .Value_Lambda([this]()->int32 {return InstanceSeparation; }) .OnValueChanged_Lambda([this](int32 NewValue) {InstanceSeparation = NewValue; })
370 Вызывает MenuBuilder.AddWidget(InstanceSeparationEntry.ToSharedRef(), LOCTEXT("PopulationClassSeparation", "Instance separation:"))
372 Вызывает MenuBuilder.EndSection()
374 Возвращает MenuBuilder.MakeWidget()
```

<a id="sym-276517"></a>

## FCustomizableObjectPopulationEditor::GenerateTestPopulationMenuContent::__anon7e74f2ef0102

Plugins/Experimental/MutablePopulation/Source/CustomizableObjectPopulationEditor/Private/MuCOPE/CustomizableObjectPopulationEditor.cpp, строка 359 · function

```
int32 FCustomizableObjectPopulationEditor::GenerateTestPopulationMenuContent::__anon7e74f2ef0102()
```

Лямбда AST · строки 359–359

```
359 Захват лямбды — [this]
359 Возвращает ViewportColumns
```

<a id="sym-276518"></a>

## FCustomizableObjectPopulationEditor::GenerateTestPopulationMenuContent::__anon7e74f2ef0202

Plugins/Experimental/MutablePopulation/Source/CustomizableObjectPopulationEditor/Private/MuCOPE/CustomizableObjectPopulationEditor.cpp, строка 360 · function

```
FCustomizableObjectPopulationEditor::GenerateTestPopulationMenuContent::__anon7e74f2ef0202(int32 NewValue)
```

Лямбда AST · строки 360–360

```
360 Захват лямбды — [this]
360 Записывает в ViewportColumns значение NewValue
```

<a id="sym-276519"></a>

## FCustomizableObjectPopulationEditor::GenerateTestPopulationMenuContent::__anon7e74f2ef0302

Plugins/Experimental/MutablePopulation/Source/CustomizableObjectPopulationEditor/Private/MuCOPE/CustomizableObjectPopulationEditor.cpp, строка 367 · function

```
int32 FCustomizableObjectPopulationEditor::GenerateTestPopulationMenuContent::__anon7e74f2ef0302()
```

Лямбда AST · строки 367–367

```
367 Захват лямбды — [this]
367 Возвращает InstanceSeparation
```

<a id="sym-276520"></a>

## FCustomizableObjectPopulationEditor::GenerateTestPopulationMenuContent::__anon7e74f2ef0402

Plugins/Experimental/MutablePopulation/Source/CustomizableObjectPopulationEditor/Private/MuCOPE/CustomizableObjectPopulationEditor.cpp, строка 368 · function

```
FCustomizableObjectPopulationEditor::GenerateTestPopulationMenuContent::__anon7e74f2ef0402(int32 NewValue)
```

Лямбда AST · строки 368–368

```
368 Захват лямбды — [this]
368 Записывает в InstanceSeparation значение NewValue
```

<a id="sym-276521"></a>

## FCustomizableObjectPopulationEditor::GetTestPopulationInstancesNum

Plugins/Experimental/MutablePopulation/Source/CustomizableObjectPopulationEditor/Private/MuCOPE/CustomizableObjectPopulationEditor.cpp, строка 378 · function

```
TOptional<int32> FCustomizableObjectPopulationEditor::GetTestPopulationInstancesNum() const
```

AST · строки 378–381

```
380 Возвращает TestPopulationInstancesNum
```

<a id="sym-276522"></a>

## FCustomizableObjectPopulationEditor::OnTestPopulationInstancesNumChanged

Plugins/Experimental/MutablePopulation/Source/CustomizableObjectPopulationEditor/Private/MuCOPE/CustomizableObjectPopulationEditor.cpp, строка 384 · function

```
void FCustomizableObjectPopulationEditor::OnTestPopulationInstancesNumChanged(int32 Value)
```

Выполняет присваивание TestPopulationInstancesNum из Value. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 384–387

```
386 Записывает в TestPopulationInstancesNum значение Value
```

<a id="sym-276523"></a>

## FCustomizableObjectPopulationEditor::GeneratePopulationInstancesMenuContent

Plugins/Experimental/MutablePopulation/Source/CustomizableObjectPopulationEditor/Private/MuCOPE/CustomizableObjectPopulationEditor.cpp, строка 390 · function

```
TSharedRef<SWidget> FCustomizableObjectPopulationEditor::GeneratePopulationInstancesMenuContent(TSharedRef<FUICommandList> InCommandList)
```

AST · строки 390–412

```
392 Объявляет — const bool bShouldCloseWindowAfterMenuSelection = false;
393 Объявляет — FMenuBuilder MenuBuilder(bShouldCloseWindowAfterMenuSelection, InCommandList);
396 Вызывает MenuBuilder.BeginSection("Options", LOCTEXT("CreateInstances", "Options"))
398 Записывает в PopulationAssetInstancesNumEntry значение SNew(SNumericEntryBox<int32>) .AllowSpin(true) .MinValue(1) .MaxValue(100) .MinSliderValue(1) .MaxSliderValue(100) .Value(this, &FCustomizableObjectPopulationEditor::GetPopulationAssetInstancesNum) .OnValueChanged(this, &FCustomizableObjectPopulationEditor::OnPopulationAssetInstancesNumChanged)
407 Вызывает MenuBuilder.AddWidget(PopulationAssetInstancesNumEntry.ToSharedRef(), LOCTEXT("PopulationAssetInstancesCount", "Instance Count"))
409 Вызывает MenuBuilder.EndSection()
411 Возвращает MenuBuilder.MakeWidget()
```

<a id="sym-276524"></a>

## FCustomizableObjectPopulationEditor::GetPopulationAssetInstancesNum

Plugins/Experimental/MutablePopulation/Source/CustomizableObjectPopulationEditor/Private/MuCOPE/CustomizableObjectPopulationEditor.cpp, строка 415 · function

```
TOptional<int32> FCustomizableObjectPopulationEditor::GetPopulationAssetInstancesNum() const
```

AST · строки 415–418

```
417 Возвращает PopulationAssetInstancesNum
```

<a id="sym-276525"></a>

## FCustomizableObjectPopulationEditor::OnPopulationAssetInstancesNumChanged

Plugins/Experimental/MutablePopulation/Source/CustomizableObjectPopulationEditor/Private/MuCOPE/CustomizableObjectPopulationEditor.cpp, строка 421 · function

```
void FCustomizableObjectPopulationEditor::OnPopulationAssetInstancesNumChanged(int32 Value)
```

Выполняет присваивание PopulationAssetInstancesNum из Value. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 421–424

```
423 Записывает в PopulationAssetInstancesNum значение Value
```

<a id="sym-276526"></a>

## FCustomizableObjectPopulationEditor::TestPopulation

Plugins/Experimental/MutablePopulation/Source/CustomizableObjectPopulationEditor/Private/MuCOPE/CustomizableObjectPopulationEditor.cpp, строка 427 · function

```
void FCustomizableObjectPopulationEditor::TestPopulation()
```

AST · строки 427–498

```
429 Вызывает PreviewCustomizableSkeletalComponents.Empty()
430 Вызывает PreviewSkeletalMeshComponents.Empty()
431 Вызывает ViewportInstances.Empty()
432 Вызывает ColliderComponents.Empty()
434 Если (Population && Viewport.IsValid())
436   Если (!Population->IsValidPopulation())
438     Вызывает UE_LOGF(LogMutable, Warning, "There are one or more unassigned Population Classes. Please review your %ls Population.", *(Population->Name))
439     Завершает вызов без значения
442   Если (!Population->HasGenerator())
444     Вызывает UE_LOGF(LogMutable, Warning, "Save the population before testing it.")
445     Завершает вызов без значения
448   Вызывает Population->CompilePopulation()
451   Вызывает Population->GeneratePopulation(ViewportInstances, TestPopulationInstancesNum)
453   Если (ViewportInstances.Num() > 0)
455     Цикл — for (int32 i = 0; i < ViewportInstances.Num(); ++i)
457       Объявляет — const UCustomizableObject* CustomizableObject = ViewportInstances[i]->GetCustomizableObject();
458       Если (!CustomizableObject)
460         Переходит к следующей итерации — continue;
464       Объявляет — UCustomizableSkeletalComponent* PreviewCustomizableSkeletalComponent = nullptr;
465       Записывает в PreviewCustomizableSkeletalComponent значение NewObject<UCustomizableSkeletalComponent>(UCustomizableSkeletalComponent::StaticClass())
468       Объявляет — USkeletalMeshComponent* PreviewSkeletalMeshComponent = nullptr;
469       Записывает в PreviewSkeletalMeshComponent значение NewObject<USkeletalMeshComponent>(GetTransientPackage(), NAME_None, RF_Transient)
472       Объявляет — UCapsuleComponent* ColliderComponent = nullptr;
473       Записывает в ColliderComponent значение NewObject<UCapsuleComponent>(GetTransientPackage(), NAME_None, RF_Transient)
476       Если (PreviewCustomizableSkeletalComponent && PreviewSkeletalMeshComponent && ColliderComponent)
478         Вызывает ViewportInstances[i]->SetBuildParameterRelevancy(true)
479         Вызывает ViewportInstances[i]->UpdateSkeletalMeshAsync(true, true)
481         Вызывает PreviewCustomizableSkeletalComponent->SetCustomizableObjectInstance(ViewportInstances[i])
483         Вызывает PreviewCustomizableSkeletalComponent->SetComponentName(CustomizableObject->GetComponentName(0))
484         Вызывает PreviewCustomizableSkeletalComponent->AttachToComponent(PreviewSkeletalMeshComponent, FAttachmentTransformRules::KeepRelativeTransform)
486         Вызывает ColliderComponent->AttachToComponent(PreviewSkeletalMeshComponent, FAttachmentTransformRules::KeepRelativeTransform)
488         Вызывает PreviewCustomizableSkeletalComponents.Add(PreviewCustomizableSkeletalComponent)
489         Вызывает PreviewSkeletalMeshComponents.Add(PreviewSkeletalMeshComponent)
490         Вызывает ColliderComponents.Add(ColliderComponent)
495     Вызывает Viewport->SetPreviewComponents(PreviewSkeletalMeshComponents, ColliderComponents, ViewportColumns, InstanceSeparation)
```

<a id="sym-276527"></a>

## FCustomizableObjectPopulationEditor::CanOpenInstance

Plugins/Experimental/MutablePopulation/Source/CustomizableObjectPopulationEditor/Private/MuCOPE/CustomizableObjectPopulationEditor.cpp, строка 501 · function

```
bool FCustomizableObjectPopulationEditor::CanOpenInstance()
```

AST · строки 501–510

```
503 Если (Viewport.IsValid())
505   Объявляет — int32 InstanceIndex = Viewport->GetSelectedInstance();
506   Возвращает ViewportInstances.IsValidIndex(InstanceIndex)
509 Возвращает false
```

<a id="sym-276528"></a>

## FCustomizableObjectPopulationEditor::OpenInstance

Plugins/Experimental/MutablePopulation/Source/CustomizableObjectPopulationEditor/Private/MuCOPE/CustomizableObjectPopulationEditor.cpp, строка 513 · function

```
void FCustomizableObjectPopulationEditor::OpenInstance()
```

AST · строки 513–521

```
515 Объявляет — int32 SelectedInstance = Viewport->GetSelectedInstance();
517 Если (ViewportInstances[SelectedInstance])
519   Вызывает GEditor->GetEditorSubsystem<UAssetEditorSubsystem>()->OpenEditorForAsset(ViewportInstances[SelectedInstance])
```

<a id="sym-276529"></a>

## FCustomizableObjectPopulationEditor::OpenSkeletalMesh

Plugins/Experimental/MutablePopulation/Source/CustomizableObjectPopulationEditor/Private/MuCOPE/CustomizableObjectPopulationEditor.cpp, строка 524 · function

```
void FCustomizableObjectPopulationEditor::OpenSkeletalMesh()
```

AST · строки 524–546

```
526 Объявляет — int32 SelectedInstance = Viewport->GetSelectedInstance();
528 Если (!ViewportInstances[SelectedInstance])
530   Завершает вызов без значения
533 Объявляет — TMap<FName, TObjectPtr<USkeletalMesh>>::TConstIterator It = ViewportInstances[SelectedInstance]->GetPrivate()->SkeletalMeshes.CreateConstIterator();
534 Если (!It)
536   Завершает вызов без значения
539 Объявляет — USkeletalMesh* SkeletalMesh = It->Value;
540 Если (!SkeletalMesh)
542   Завершает вызов без значения
545 Вызывает GEditor->GetEditorSubsystem<UAssetEditorSubsystem>()->OpenEditorForAsset(SkeletalMesh)
```

<a id="sym-276530"></a>

## SSelectPopulationFolderDlg::SLATE_BEGIN_ARGS

Plugins/Experimental/MutablePopulation/Source/CustomizableObjectPopulationEditor/Private/MuCOPE/CustomizableObjectPopulationEditor.cpp, строка 552 · function

```
SSelectPopulationFolderDlg::SLATE_BEGIN_ARGS(SSelectPopulationFolderDlg)
```

AST · строки 552–552

```
552 Пустое тело функции.
```

<a id="sym-276531"></a>

## SSelectPopulationFolderDlg::SLATE_ARGUMENT

Plugins/Experimental/MutablePopulation/Source/CustomizableObjectPopulationEditor/Private/MuCOPE/CustomizableObjectPopulationEditor.cpp, строка 553 · function

```
SSelectPopulationFolderDlg::SLATE_ARGUMENT(FText,DefaultAssetPath)
```

Границы Ctags · строки 553–557

```
557 Пустое тело функции.
```

<a id="sym-276532"></a>

## SSelectPopulationFolderDlg::Construct

Plugins/Experimental/MutablePopulation/Source/CustomizableObjectPopulationEditor/Private/MuCOPE/CustomizableObjectPopulationEditor.cpp, строка 559 · prototype

```
void SSelectPopulationFolderDlg::Construct(const FArguments & InArgs)
```

[Разбор связанной реализации](symbols-0277.md#sym-276540)

<a id="sym-276533"></a>

## SSelectPopulationFolderDlg::ShowModal

Plugins/Experimental/MutablePopulation/Source/CustomizableObjectPopulationEditor/Private/MuCOPE/CustomizableObjectPopulationEditor.cpp, строка 563 · prototype

```
EAppReturnType::Type SSelectPopulationFolderDlg::ShowModal()
```

[Разбор связанной реализации](symbols-0277.md#sym-276544)

Комментарий исходника

```
Displays the dialog in a blocking fashion
```

<a id="sym-276534"></a>

## SSelectPopulationFolderDlg::GetAssetPath

Plugins/Experimental/MutablePopulation/Source/CustomizableObjectPopulationEditor/Private/MuCOPE/CustomizableObjectPopulationEditor.cpp, строка 566 · prototype

```
FString SSelectPopulationFolderDlg::GetAssetPath()
```

[Разбор связанной реализации](symbols-0277.md#sym-276545)

Комментарий исходника

```
Gets the resulting asset path
```

<a id="sym-276535"></a>

## SSelectPopulationFolderDlg::GetFileName

Plugins/Experimental/MutablePopulation/Source/CustomizableObjectPopulationEditor/Private/MuCOPE/CustomizableObjectPopulationEditor.cpp, строка 569 · prototype

```
FString SSelectPopulationFolderDlg::GetFileName()
```

[Разбор связанной реализации](symbols-0277.md#sym-276546)

Комментарий исходника

```
FileName getter
```

<a id="sym-276536"></a>

## SSelectPopulationFolderDlg::OnPathChange

Plugins/Experimental/MutablePopulation/Source/CustomizableObjectPopulationEditor/Private/MuCOPE/CustomizableObjectPopulationEditor.cpp, строка 572 · prototype

```
void SSelectPopulationFolderDlg::OnPathChange(const FString & NewPath)
```

[Разбор связанной реализации](symbols-0277.md#sym-276541)

<a id="sym-276537"></a>

## SSelectPopulationFolderDlg::OnButtonClick

Plugins/Experimental/MutablePopulation/Source/CustomizableObjectPopulationEditor/Private/MuCOPE/CustomizableObjectPopulationEditor.cpp, строка 573 · prototype

```
FReply SSelectPopulationFolderDlg::OnButtonClick(EAppReturnType::Type ButtonID)
```

[Разбор связанной реализации](symbols-0277.md#sym-276542)

<a id="sym-276538"></a>

## SSelectPopulationFolderDlg::OnNameChange

Plugins/Experimental/MutablePopulation/Source/CustomizableObjectPopulationEditor/Private/MuCOPE/CustomizableObjectPopulationEditor.cpp, строка 574 · prototype

```
void SSelectPopulationFolderDlg::OnNameChange(const FText & NewName,ETextCommit::Type CommitInfo)
```

[Разбор связанной реализации](symbols-0277.md#sym-276543)

<a id="sym-276539"></a>

## FCustomizableObjectPopulationEditor::GeneratePopulationInstances

Plugins/Experimental/MutablePopulation/Source/CustomizableObjectPopulationEditor/Private/MuCOPE/CustomizableObjectPopulationEditor.cpp, строка 581 · function

```
void FCustomizableObjectPopulationEditor::GeneratePopulationInstances()
```

AST · строки 581–717

```
583 Если (!Population || !Population->IsValidPopulation())
585   Вызывает UE_LOGF(LogMutable, Warning, "Unable to create customizable object instance assets from invalid population")
586   Завершает вызов без значения
589 Если (!Population->HasGenerator())
591   Вызывает UE_LOGF(LogMutable, Warning, "Save the population before generating instances")
592   Завершает вызов без значения
595 Объявляет — FString DefaultName = Population->Name;
596 Объявляет — FText DefaultFileName = FText::Format(LOCTEXT("DefaultPopulationFileName", "{0}_Inst"), FText::FromString(DefaultName));
599 Объявляет — TSharedRef<SSelectPopulationFolderDlg> FolderDlg = SNew(SSelectPopulationFolderDlg) .DefaultAssetPath(FText()) .DefaultFileName(DefaultFileName);
604 Если (FolderDlg->ShowModal() != EAppReturnType::Cancel)
606   Объявляет — FAssetRegistryModule& AssetRegistryModule = FModuleManager::Get().LoadModuleChecked<FAssetRegistryModule>(TEXT("AssetRegistry"));
608   Вызывает Population->CompilePopulation()
611   Объявляет — EAppReturnType::Type RetType = EAppReturnType::No;
613   Объявляет — TArray<UCustomizableObjectInstance*> Instances;
614   Объявляет — TArray<UCustomizableObjectInstance*> ExistingInstances;
615   Объявляет — TArray<UObject*> ObjectsToSync;
616   Объявляет — TArray<UPackage*> PackagesToSave;
618   Цикл — for (int32 i = 0; i < PopulationAssetInstancesNum; ++i)
620     Объявляет — FString ObjectName = FolderDlg->GetFileName();
622     Если (i > 0)
624       Обновляет ObjectName операцией += с FString::Printf(TEXT("_%d"), i)
627     Объявляет — FString FilePath = FolderDlg->GetAssetPath() + FString("/") + ObjectName;
628     Объявляет — FAssetData AssetData;
630     Если (RetType == EAppReturnType::No || RetType == EAppReturnType::Yes || RetType == EAppReturnType::YesAll)
633       Объявляет — FString ObjectPath = FilePath + FString(".") + ObjectName;
634       Записывает в AssetData значение AssetRegistryModule.Get().GetAssetByObjectPath(FSoftObjectPath(ObjectPath))
637       Если (AssetData.IsValid() && AssetData.GetClass() == UCustomizableObjectInstance::StaticClass() && RetType != EAppReturnType::YesAll)
639         Объявляет — FText Msg = FText::Format(LOCTEXT("FCustomizablePopulationEditorViewportClient_CreateInstance_Overwrite", "There is already an instance with name: '{0}'. Do you want to overwrite it?"), FText::FromString(ObjectName));
641         Записывает в RetType значение FMessageDialog::Open(EAppMsgType::YesNoYesAllNoAllCancel, Msg)
645     Если (RetType == EAppReturnType::Cancel)
647       Завершает вызов без значения
650     Объявляет — UCustomizableObjectInstance* Instance = nullptr;
652     Если (RetType == EAppReturnType::No || RetType == EAppReturnType::NoAll || !AssetData.IsValid())
654       Если (AssetData.IsValid() && i == 0)
656         Обновляет FilePath операцией += с "_0"
659       Объявляет — FString PackageName;
660       Объявляет — FString Name;
663       Объявляет — FAssetToolsModule& AssetToolsModule = FModuleManager::Get().LoadModuleChecked<FAssetToolsModule>("AssetTools");
664       Вызывает AssetToolsModule.Get().CreateUniqueAssetName(FilePath, "", PackageName, Name)
666       Объявляет — UPackage* Pkg = CreatePackage(*PackageName);
667       Вызывает PackagesToSave.Add(Pkg)
668       Записывает в Instance значение NewObject<UCustomizableObjectInstance>(Pkg, FName(*Name), RF_Public | RF_Standalone)
669       Вызывает Pkg->MarkPackageDirty()
670       Вызывает ObjectsToSync.Add(Instance)
672     Иначе
674       Объявляет — UCustomizableObjectInstance* ExistingInstance = Cast<UCustomizableObjectInstance>(AssetData.GetAsset());
675       Вызывает ExistingInstances.Add(ExistingInstance)
677       Записывает в Instance значение NewObject<UCustomizableObjectInstance>(GetTransientPackage())
680     Если (Instance)
682       Вызывает Instances.Add(Instance)
686   Если (Instances.Num() > 0)
688     Вызывает Population->GeneratePopulation(Instances, PopulationAssetInstancesNum)
690     Объявляет — int32 ExistingInstancesIndx = 0;
692     Цикл — for (int32 i = 0; i < Instances.Num(); ++i)
695       Если (Instances[i]->GetOutermost()->HasAnyFlags(EObjectFlags::RF_Transient))
697         Записывает в ExistingInstances[ExistingInstancesIndx] значение Instances[i]->Clone()
698         Вызывает PackagesToSave.Add(ExistingInstances[ExistingInstancesIndx]->GetPackage())
699         Операция — ExistingInstancesIndx++
701       Иначе
704         Вызывает FAssetRegistryModule::AssetCreated(Instances[i])
708     Если (ObjectsToSync.Num() > 0)
710       Объявляет — FContentBrowserModule& ContentBrowserModule = FModuleManager::Get().LoadModuleChecked<FContentBrowserModule>("ContentBrowser");
711       Вызывает ContentBrowserModule.Get().SyncBrowserToAssets(ObjectsToSync)
714     Вызывает FEditorFileUtils::PromptForCheckoutAndSave(PackagesToSave, false, true)
```

<a id="sym-276540"></a>

## SSelectPopulationFolderDlg::Construct

Plugins/Experimental/MutablePopulation/Source/CustomizableObjectPopulationEditor/Private/MuCOPE/CustomizableObjectPopulationEditor.cpp, строка 724 · function

```
void SSelectPopulationFolderDlg::Construct(const FArguments & InArgs)
```

AST · строки 724–821

```
726 Записывает в AssetPath значение FText::FromString(FPackageName::GetLongPackagePath(InArgs._DefaultAssetPath.ToString()))
727 Записывает в FileName значение InArgs._DefaultFileName
729 Если (AssetPath.IsEmpty())
731   Записывает в AssetPath значение FText::FromString(TEXT("/Game"))
734 Объявляет — FPathPickerConfig PathPickerConfig;
735 Записывает в PathPickerConfig.DefaultPath значение AssetPath.ToString()
736 Записывает в PathPickerConfig.OnPathSelected значение FOnPathSelected::CreateSP(this, &SSelectPopulationFolderDlg::OnPathChange)
737 Записывает в PathPickerConfig.bAddDefaultPath значение true
739 Объявляет — FContentBrowserModule& ContentBrowserModule = FModuleManager::LoadModuleChecked<FContentBrowserModule>("ContentBrowser");
741 Вызывает SWindow::Construct(SWindow::FArguments() .Title(LOCTEXT("SSelectFolderDlg_Title", "Select target folder to store the instances")) .SupportsMinimize(false) .SupportsMaximize(false) //.SizingRule( ESizingRule::Autosized ) .ClientSize(FVector2D(450, 450)) [ SNew(SVerticalBox) + SVerticalBox::Slot() // Add user input block .Padding(2) [ SNew(SBorder) .BorderImage(FAppStyle::GetBrush("ToolPanel.GroupBorder")) [ SNew(SVerticalBox) + SVerticalBox::Slot() .AutoHeight() [ SNew(STextBlock) .Text(LOCTEXT("SelectPath", "Select Path")) .Font(FSlateFontInfo(FCoreStyle::GetDefaultFont(), 14, "Regular")) ] + SVerticalBox::Slot() .FillHeight(1) .Padding(3) [ ContentBrowserModule.Get().CreatePathPicker(PathPickerConfig) ] + SVerticalBox::Slot() .AutoHeight() [ SNew(STextBlock) .Text(LOCTEXT("FileName", "File Name")) .Font(FSlateFontInfo(FCoreStyle::GetDefaultFont(), 14, "Regular")) ] + SVerticalBox::Slot() .AutoHeight() [ SNew(SEditableTextBox) .Text(InArgs._DefaultFileName) .OnTextCommitted(this, &SSelectPopulationFolderDlg::OnNameChange) .MinDesiredWidth(250) ] ] ] + SVerticalBox::Slot() .AutoHeight() .HAlign(HAlign_Right) .Padding(5) [ SNew(SUniformGridPanel) .SlotPadding(FAppStyle::GetMargin("StandardDialog.SlotPadding")) .MinDesiredSlotWidth(FAppStyle::GetFloat("StandardDialog.MinDesiredSlotWidth")) .MinDesiredSlotHeight(FAppStyle::GetFloat("StandardDialog.MinDesiredSlotHeight")) + SUniformGridPanel::Slot(0, 0) [ SNew(SButton) .HAlign(HAlign_Center) .ContentPadding(FAppStyle::GetMargin("StandardDialog.ContentPadding")) .Text(LOCTEXT("OK", "OK")) .OnClicked(this, &SSelectPopulationFolderDlg::OnButtonClick, EAppReturnType::Ok) ] + SUniformGridPanel::Slot(1, 0) [ SNew(SButton) .HAlign(HAlign_Center) .ContentPadding(FAppStyle::GetMargin("StandardDialog.ContentPadding")) .Text(LOCTEXT("Cancel", "Cancel")) .OnClicked(this, &SSelectPopulationFolderDlg::OnButtonClick, EAppReturnType::Cancel) ] ] ])
```

<a id="sym-276541"></a>

## SSelectPopulationFolderDlg::OnPathChange

Plugins/Experimental/MutablePopulation/Source/CustomizableObjectPopulationEditor/Private/MuCOPE/CustomizableObjectPopulationEditor.cpp, строка 823 · function

```
void SSelectPopulationFolderDlg::OnPathChange(const FString & NewPath)
```

AST · строки 823–826

```
825 Записывает в AssetPath значение FText::FromString(NewPath)
```

<a id="sym-276542"></a>

## SSelectPopulationFolderDlg::OnButtonClick

Plugins/Experimental/MutablePopulation/Source/CustomizableObjectPopulationEditor/Private/MuCOPE/CustomizableObjectPopulationEditor.cpp, строка 828 · function

```
FReply SSelectPopulationFolderDlg::OnButtonClick(EAppReturnType::Type ButtonID)
```

AST · строки 828–835

```
830 Записывает в UserResponse значение ButtonID
832 Вызывает RequestDestroyWindow()
834 Возвращает FReply::Handled()
```

<a id="sym-276543"></a>

## SSelectPopulationFolderDlg::OnNameChange

Plugins/Experimental/MutablePopulation/Source/CustomizableObjectPopulationEditor/Private/MuCOPE/CustomizableObjectPopulationEditor.cpp, строка 838 · function

```
void SSelectPopulationFolderDlg::OnNameChange(const FText & NewName,ETextCommit::Type CommitInfo)
```

Выполняет присваивание FileName из NewName. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 838–841

```
840 Записывает в FileName значение NewName
```

<a id="sym-276544"></a>

## SSelectPopulationFolderDlg::ShowModal

Plugins/Experimental/MutablePopulation/Source/CustomizableObjectPopulationEditor/Private/MuCOPE/CustomizableObjectPopulationEditor.cpp, строка 844 · function

```
EAppReturnType::Type SSelectPopulationFolderDlg::ShowModal()
```

AST · строки 844–848

```
846 Вызывает GEditor->EditorAddModalWindow(SharedThis(this))
847 Возвращает UserResponse
```

<a id="sym-276545"></a>

## SSelectPopulationFolderDlg::GetAssetPath

Plugins/Experimental/MutablePopulation/Source/CustomizableObjectPopulationEditor/Private/MuCOPE/CustomizableObjectPopulationEditor.cpp, строка 850 · function

```
FString SSelectPopulationFolderDlg::GetAssetPath()
```

Возвращает результат AssetPath.ToString без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 850–853

```
852 Возвращает AssetPath.ToString()
```

<a id="sym-276546"></a>

## SSelectPopulationFolderDlg::GetFileName

Plugins/Experimental/MutablePopulation/Source/CustomizableObjectPopulationEditor/Private/MuCOPE/CustomizableObjectPopulationEditor.cpp, строка 856 · function

```
FString SSelectPopulationFolderDlg::GetFileName()
```

Возвращает результат FileName.ToString без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 856–859

```
858 Возвращает FileName.ToString()
```

<a id="sym-276547"></a>

## FCustomizableObjectPopulationEditor::FCustomizableObjectPopulationEditor

Plugins/Experimental/MutablePopulation/Source/CustomizableObjectPopulationEditor/Private/MuCOPE/CustomizableObjectPopulationEditor.h, строка 29 · prototype

```
FCustomizableObjectPopulationEditor::FCustomizableObjectPopulationEditor()
```

[Разбор связанной реализации](symbols-0277.md#sym-276497)

<a id="sym-276548"></a>

## FCustomizableObjectPopulationEditor::~FCustomizableObjectPopulationEditor

Plugins/Experimental/MutablePopulation/Source/CustomizableObjectPopulationEditor/Private/MuCOPE/CustomizableObjectPopulationEditor.h, строка 30 · prototype

```
FCustomizableObjectPopulationEditor::~FCustomizableObjectPopulationEditor()
```

[Разбор связанной реализации](symbols-0277.md#sym-276498)

<a id="sym-276549"></a>

## FCustomizableObjectPopulationEditor::RegisterTabSpawners

Plugins/Experimental/MutablePopulation/Source/CustomizableObjectPopulationEditor/Private/MuCOPE/CustomizableObjectPopulationEditor.h, строка 33 · prototype

```
void FCustomizableObjectPopulationEditor::RegisterTabSpawners(const TSharedRef<class FTabManager> & InTabManager)
```

[Разбор связанной реализации](symbols-0277.md#sym-276495)

Комментарий исходника

```
FGCObjet functions
```

<a id="sym-276550"></a>

## FCustomizableObjectPopulationEditor::UnregisterTabSpawners

Plugins/Experimental/MutablePopulation/Source/CustomizableObjectPopulationEditor/Private/MuCOPE/CustomizableObjectPopulationEditor.h, строка 34 · prototype

```
void FCustomizableObjectPopulationEditor::UnregisterTabSpawners(const TSharedRef<class FTabManager> & InTabManager)
```

[Разбор связанной реализации](symbols-0277.md#sym-276496)

<a id="sym-276551"></a>

## FCustomizableObjectPopulationEditor::InitCustomizableObjectPopulationEditor

Plugins/Experimental/MutablePopulation/Source/CustomizableObjectPopulationEditor/Private/MuCOPE/CustomizableObjectPopulationEditor.h, строка 37 · prototype

```
void FCustomizableObjectPopulationEditor::InitCustomizableObjectPopulationEditor(const EToolkitMode::Type Mode,const TSharedPtr<IToolkitHost> & InitToolkitHost,UCustomizableObjectPopulation * InObject)
```

[Разбор связанной реализации](symbols-0277.md#sym-276499)

Комментарий исходника

```
Editor init
```

<a id="sym-276552"></a>

## FCustomizableObjectPopulationEditor::GetToolkitFName

Plugins/Experimental/MutablePopulation/Source/CustomizableObjectPopulationEditor/Private/MuCOPE/CustomizableObjectPopulationEditor.h, строка 40 · prototype

```
FName FCustomizableObjectPopulationEditor::GetToolkitFName() const
```

[Разбор связанной реализации](symbols-0277.md#sym-276500)

Комментарий исходника

```
IToolkit interface
```

<a id="sym-276553"></a>

## FCustomizableObjectPopulationEditor::GetBaseToolkitName

Plugins/Experimental/MutablePopulation/Source/CustomizableObjectPopulationEditor/Private/MuCOPE/CustomizableObjectPopulationEditor.h, строка 41 · prototype

```
FText FCustomizableObjectPopulationEditor::GetBaseToolkitName() const
```

[Разбор связанной реализации](symbols-0277.md#sym-276501)

<a id="sym-276554"></a>

## FCustomizableObjectPopulationEditor::GetToolkitName

Plugins/Experimental/MutablePopulation/Source/CustomizableObjectPopulationEditor/Private/MuCOPE/CustomizableObjectPopulationEditor.h, строка 42 · prototype

```
FText FCustomizableObjectPopulationEditor::GetToolkitName() const
```

[Разбор связанной реализации](symbols-0277.md#sym-276502)

<a id="sym-276555"></a>

## FCustomizableObjectPopulationEditor::GetWorldCentricTabPrefix

Plugins/Experimental/MutablePopulation/Source/CustomizableObjectPopulationEditor/Private/MuCOPE/CustomizableObjectPopulationEditor.h, строка 43 · prototype

```
FString FCustomizableObjectPopulationEditor::GetWorldCentricTabPrefix() const
```

[Разбор связанной реализации](symbols-0277.md#sym-276503)

<a id="sym-276556"></a>

## FCustomizableObjectPopulationEditor::GetWorldCentricTabColorScale

Plugins/Experimental/MutablePopulation/Source/CustomizableObjectPopulationEditor/Private/MuCOPE/CustomizableObjectPopulationEditor.h, строка 44 · prototype

```
FLinearColor FCustomizableObjectPopulationEditor::GetWorldCentricTabColorScale() const
```

[Разбор связанной реализации](symbols-0277.md#sym-276504)

<a id="sym-276557"></a>

## FCustomizableObjectPopulationEditor::IsTickable

Plugins/Experimental/MutablePopulation/Source/CustomizableObjectPopulationEditor/Private/MuCOPE/CustomizableObjectPopulationEditor.h, строка 47 · prototype

```
bool FCustomizableObjectPopulationEditor::IsTickable(void) const
```

[Разбор связанной реализации](symbols-0277.md#sym-276505)

Комментарий исходника

```
FTickableGameObject interface
```

<a id="sym-276558"></a>

## FCustomizableObjectPopulationEditor::Tick

Plugins/Experimental/MutablePopulation/Source/CustomizableObjectPopulationEditor/Private/MuCOPE/CustomizableObjectPopulationEditor.h, строка 48 · prototype

```
void FCustomizableObjectPopulationEditor::Tick(float InDeltaTime)
```

[Разбор связанной реализации](symbols-0277.md#sym-276506)

<a id="sym-276559"></a>

## FCustomizableObjectPopulationEditor::GetStatId

Plugins/Experimental/MutablePopulation/Source/CustomizableObjectPopulationEditor/Private/MuCOPE/CustomizableObjectPopulationEditor.h, строка 49 · prototype

```
TStatId FCustomizableObjectPopulationEditor::GetStatId() const
```

[Разбор связанной реализации](symbols-0277.md#sym-276507)

<a id="sym-276560"></a>

## FCustomizableObjectPopulationEditor::AddReferencedObjects

Plugins/Experimental/MutablePopulation/Source/CustomizableObjectPopulationEditor/Private/MuCOPE/CustomizableObjectPopulationEditor.h, строка 52 · prototype

```
void FCustomizableObjectPopulationEditor::AddReferencedObjects(FReferenceCollector & Collector)
```

[Разбор связанной реализации](symbols-0277.md#sym-276508)

Комментарий исходника

```
FSerializableObject interface
```

<a id="sym-276561"></a>

## FCustomizableObjectPopulationEditor::GetCustomAsset

Plugins/Experimental/MutablePopulation/Source/CustomizableObjectPopulationEditor/Private/MuCOPE/CustomizableObjectPopulationEditor.h, строка 55 · function

```
UCustomizableObjectPopulation * FCustomizableObjectPopulationEditor::GetCustomAsset()
```

AST · строки 55–55

```
55 Возвращает Population
```

<a id="sym-276562"></a>

## FCustomizableObjectPopulationEditor::SetCustomAsset

Plugins/Experimental/MutablePopulation/Source/CustomizableObjectPopulationEditor/Private/MuCOPE/CustomizableObjectPopulationEditor.h, строка 56 · prototype

```
void FCustomizableObjectPopulationEditor::SetCustomAsset(UCustomizableObjectPopulation * InCustomAsset)
```

[Разбор связанной реализации](symbols-0277.md#sym-276509)

<a id="sym-276563"></a>

## FCustomizableObjectPopulationEditor::GetReferencerName

Plugins/Experimental/MutablePopulation/Source/CustomizableObjectPopulationEditor/Private/MuCOPE/CustomizableObjectPopulationEditor.h, строка 58 · function

```
FString FCustomizableObjectPopulationEditor::GetReferencerName() const
```

Возвращает результат TEXT с аргументами "FCustomizableObjectPopulationEditor". Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 58–61

```
60 Возвращает TEXT("FCustomizableObjectPopulationEditor")
```

<a id="sym-276564"></a>

## FCustomizableObjectPopulationEditor::SpawnTab_PopulationProperties

Plugins/Experimental/MutablePopulation/Source/CustomizableObjectPopulationEditor/Private/MuCOPE/CustomizableObjectPopulationEditor.h, строка 66 · prototype

```
TSharedRef<SDockTab> FCustomizableObjectPopulationEditor::SpawnTab_PopulationProperties(const FSpawnTabArgs & Args)
```

[Разбор связанной реализации](symbols-0277.md#sym-276510)

Комментарий исходника

```
Tab Spawners
```

<a id="sym-276565"></a>

## FCustomizableObjectPopulationEditor::SpawnTab_Viewport

Plugins/Experimental/MutablePopulation/Source/CustomizableObjectPopulationEditor/Private/MuCOPE/CustomizableObjectPopulationEditor.h, строка 67 · prototype

```
TSharedRef<SDockTab> FCustomizableObjectPopulationEditor::SpawnTab_Viewport(const FSpawnTabArgs & Args)
```

[Разбор связанной реализации](symbols-0277.md#sym-276511)

<a id="sym-276566"></a>

## FCustomizableObjectPopulationEditor::ExtendToolbar

Plugins/Experimental/MutablePopulation/Source/CustomizableObjectPopulationEditor/Private/MuCOPE/CustomizableObjectPopulationEditor.h, строка 72 · prototype

```
void FCustomizableObjectPopulationEditor::ExtendToolbar()
```

[Разбор связанной реализации](symbols-0277.md#sym-276514)

Комментарий исходника

```
Adds the Customizable Object Population Editor commands to the default toolbar
```

<a id="sym-276567"></a>

## FCustomizableObjectPopulationEditor::BindCommands

Plugins/Experimental/MutablePopulation/Source/CustomizableObjectPopulationEditor/Private/MuCOPE/CustomizableObjectPopulationEditor.h, строка 75 · prototype

```
void FCustomizableObjectPopulationEditor::BindCommands()
```

[Разбор связанной реализации](symbols-0277.md#sym-276512)

Комментарий исходника

```
Binds commands associated with the Static Mesh Editor.
```

<a id="sym-276568"></a>

## FCustomizableObjectPopulationEditor::SaveAsset_Execute

Plugins/Experimental/MutablePopulation/Source/CustomizableObjectPopulationEditor/Private/MuCOPE/CustomizableObjectPopulationEditor.h, строка 78 · prototype

```
void FCustomizableObjectPopulationEditor::SaveAsset_Execute()
```

[Разбор связанной реализации](symbols-0277.md#sym-276513)

Комментарий исходника

```
Save Customizable Object Population open in editor
```

<a id="sym-276569"></a>

## FCustomizableObjectPopulationEditor::CanOpenInstance

Plugins/Experimental/MutablePopulation/Source/CustomizableObjectPopulationEditor/Private/MuCOPE/CustomizableObjectPopulationEditor.h, строка 79 · prototype

```
bool FCustomizableObjectPopulationEditor::CanOpenInstance()
```

[Разбор связанной реализации](symbols-0277.md#sym-276527)

<a id="sym-276570"></a>

## FCustomizableObjectPopulationEditor::OpenInstance

Plugins/Experimental/MutablePopulation/Source/CustomizableObjectPopulationEditor/Private/MuCOPE/CustomizableObjectPopulationEditor.h, строка 83 · prototype

```
void FCustomizableObjectPopulationEditor::OpenInstance()
```

[Разбор связанной реализации](symbols-0277.md#sym-276528)

Комментарий исходника

```
Inspect instances functions
```

<a id="sym-276571"></a>

## FCustomizableObjectPopulationEditor::OpenSkeletalMesh

Plugins/Experimental/MutablePopulation/Source/CustomizableObjectPopulationEditor/Private/MuCOPE/CustomizableObjectPopulationEditor.h, строка 84 · prototype

```
void FCustomizableObjectPopulationEditor::OpenSkeletalMesh()
```

[Разбор связанной реализации](symbols-0277.md#sym-276529)

<a id="sym-276572"></a>

## FCustomizableObjectPopulationEditor::GenerateTestPopulationMenuContent

Plugins/Experimental/MutablePopulation/Source/CustomizableObjectPopulationEditor/Private/MuCOPE/CustomizableObjectPopulationEditor.h, строка 87 · prototype

```
TSharedRef<SWidget> FCustomizableObjectPopulationEditor::GenerateTestPopulationMenuContent(TSharedRef<FUICommandList> InCommandList)
```

[Разбор связанной реализации](symbols-0277.md#sym-276516)

<a id="sym-276573"></a>

## FCustomizableObjectPopulationEditor::GetTestPopulationInstancesNum

Plugins/Experimental/MutablePopulation/Source/CustomizableObjectPopulationEditor/Private/MuCOPE/CustomizableObjectPopulationEditor.h, строка 88 · prototype

```
TOptional<int32> FCustomizableObjectPopulationEditor::GetTestPopulationInstancesNum() const
```

[Разбор связанной реализации](symbols-0277.md#sym-276521)

<a id="sym-276574"></a>

## FCustomizableObjectPopulationEditor::OnTestPopulationInstancesNumChanged

Plugins/Experimental/MutablePopulation/Source/CustomizableObjectPopulationEditor/Private/MuCOPE/CustomizableObjectPopulationEditor.h, строка 89 · prototype

```
void FCustomizableObjectPopulationEditor::OnTestPopulationInstancesNumChanged(int32 Value)
```

[Разбор связанной реализации](symbols-0277.md#sym-276522)

<a id="sym-276575"></a>

## FCustomizableObjectPopulationEditor::GeneratePopulationInstancesMenuContent

Plugins/Experimental/MutablePopulation/Source/CustomizableObjectPopulationEditor/Private/MuCOPE/CustomizableObjectPopulationEditor.h, строка 91 · prototype

```
TSharedRef<SWidget> FCustomizableObjectPopulationEditor::GeneratePopulationInstancesMenuContent(TSharedRef<FUICommandList> InCommandList)
```

[Разбор связанной реализации](symbols-0277.md#sym-276523)

<a id="sym-276576"></a>

## FCustomizableObjectPopulationEditor::GetPopulationAssetInstancesNum

Plugins/Experimental/MutablePopulation/Source/CustomizableObjectPopulationEditor/Private/MuCOPE/CustomizableObjectPopulationEditor.h, строка 92 · prototype

```
TOptional<int32> FCustomizableObjectPopulationEditor::GetPopulationAssetInstancesNum() const
```

[Разбор связанной реализации](symbols-0277.md#sym-276524)

<a id="sym-276577"></a>

## FCustomizableObjectPopulationEditor::OnPopulationAssetInstancesNumChanged

Plugins/Experimental/MutablePopulation/Source/CustomizableObjectPopulationEditor/Private/MuCOPE/CustomizableObjectPopulationEditor.h, строка 93 · prototype

```
void FCustomizableObjectPopulationEditor::OnPopulationAssetInstancesNumChanged(int32 Value)
```

[Разбор связанной реализации](symbols-0277.md#sym-276525)

<a id="sym-276578"></a>

## FCustomizableObjectPopulationEditor::TestPopulation

Plugins/Experimental/MutablePopulation/Source/CustomizableObjectPopulationEditor/Private/MuCOPE/CustomizableObjectPopulationEditor.h, строка 96 · prototype

```
void FCustomizableObjectPopulationEditor::TestPopulation()
```

[Разбор связанной реализации](symbols-0277.md#sym-276526)

Комментарий исходника

```
Generate instances in the viewport to test the population
```

<a id="sym-276579"></a>

## FCustomizableObjectPopulationEditor::GeneratePopulationInstances

Plugins/Experimental/MutablePopulation/Source/CustomizableObjectPopulationEditor/Private/MuCOPE/CustomizableObjectPopulationEditor.h, строка 99 · prototype

```
void FCustomizableObjectPopulationEditor::GeneratePopulationInstances()
```

[Разбор связанной реализации](symbols-0277.md#sym-276539)

Комментарий исходника

```
Generates instance assets of the population
```

<a id="sym-276580"></a>

## FCustomizableObjectPopulationEditorCommands::FCustomizableObjectPopulationEditorCommands

Plugins/Experimental/MutablePopulation/Source/CustomizableObjectPopulationEditor/Private/MuCOPE/CustomizableObjectPopulationEditorActions.cpp, строка 9 · function

```
FCustomizableObjectPopulationEditorCommands::FCustomizableObjectPopulationEditorCommands()
```

AST · строки 9–18

```
9 Инициализирует — : TCommands<FCustomizableObjectPopulationEditorCommands> ( "CustomizableObjectPopulationEditor", // Context name for fast lookup NSLOCTEXT("Contexts", "CustomizableObjectPopulationEditor", "CustomizableObject Population Editor"), // Localized context name for displaying NAME_None, // Parent FCustomizableObjectPopulationEditorStyle::GetStyleSetName() )
16 Пустое тело функции.
```

<a id="sym-276581"></a>

## FCustomizableObjectPopulationEditorCommands::RegisterCommands

Plugins/Experimental/MutablePopulation/Source/CustomizableObjectPopulationEditor/Private/MuCOPE/CustomizableObjectPopulationEditorActions.cpp, строка 20 · function

```
void FCustomizableObjectPopulationEditorCommands::RegisterCommands()
```

AST · строки 20–27

```
22 Вызывает UI_COMMAND(Save, "Save", "Save the Population.", EUserInterfaceActionType::Button, FInputChord())
23 Вызывает UI_COMMAND(TestPopulation, "Test Population", "Generate intances in the viewport to test the Population", EUserInterfaceActionType::Button, FInputChord())
24 Вызывает UI_COMMAND(GenerateInstances, "Generate Instances", "Generate random instances generated by this Population", EUserInterfaceActionType::Button, FInputChord())
25 Вызывает UI_COMMAND(InspectSelectedInstance, "Inspect Instance", "Open the Customizable Object Instance Editor to inspect the selected instance in the preview viewport", EUserInterfaceActionType::Button, FInputChord())
26 Вызывает UI_COMMAND(InspectSelectedSkeletalMesh, "Inspect Skeletal Mesh", "Open the skeletal mesh editor to inspect the selected instance in the preview viewport", EUserInterfaceActionType::Button, FInputChord())
```

<a id="sym-276582"></a>

## FCustomizableObjectPopulationEditorModule::StartupModule

Plugins/Experimental/MutablePopulation/Source/CustomizableObjectPopulationEditor/Private/MuCOPE/CustomizableObjectPopulationEditorModule.cpp, строка 32 · prototype

```
void FCustomizableObjectPopulationEditorModule::StartupModule()
```

[Разбор связанной реализации](symbols-0277.md#sym-276592)

Комментарий исходника

```
IModuleInterface interface
```

<a id="sym-276583"></a>

## FCustomizableObjectPopulationEditorModule::ShutdownModule

Plugins/Experimental/MutablePopulation/Source/CustomizableObjectPopulationEditor/Private/MuCOPE/CustomizableObjectPopulationEditorModule.cpp, строка 33 · prototype

```
void FCustomizableObjectPopulationEditorModule::ShutdownModule()
```

[Разбор связанной реализации](symbols-0277.md#sym-276593)

<a id="sym-276584"></a>

## FCustomizableObjectPopulationEditorModule::CreateCustomizableObjectPopulationEditor

Plugins/Experimental/MutablePopulation/Source/CustomizableObjectPopulationEditor/Private/MuCOPE/CustomizableObjectPopulationEditorModule.cpp, строка 36 · prototype

```
TSharedRef<ICustomizableObjectPopulationEditor> FCustomizableObjectPopulationEditorModule::CreateCustomizableObjectPopulationEditor(const EToolkitMode::Type Mode,const TSharedPtr<IToolkitHost> & InitToolkitHost,UCustomizableObjectPopulation * CustomizablePopulation)
```

[Разбор связанной реализации](symbols-0277.md#sym-276594)

Комментарий исходника

```
ICustomizableObjectEditorModule interface
```

<a id="sym-276585"></a>

## FCustomizableObjectPopulationEditorModule::CreateCustomizableObjectPopulationClassEditor

Plugins/Experimental/MutablePopulation/Source/CustomizableObjectPopulationEditor/Private/MuCOPE/CustomizableObjectPopulationEditorModule.cpp, строка 37 · prototype

```
TSharedRef<ICustomizableObjectPopulationClassEditor> FCustomizableObjectPopulationEditorModule::CreateCustomizableObjectPopulationClassEditor(const EToolkitMode::Type Mode,const TSharedPtr<IToolkitHost> & InitToolkitHost,UCustomizableObjectPopulationClass * CustomizablePopulationClass)
```

[Разбор связанной реализации](symbols-0277.md#sym-276595)

<a id="sym-276586"></a>

## FCustomizableObjectPopulationEditorModule::GetCustomizableObjectPopulationEditorToolBarExtensibilityManager

Plugins/Experimental/MutablePopulation/Source/CustomizableObjectPopulationEditor/Private/MuCOPE/CustomizableObjectPopulationEditorModule.cpp, строка 39 · function

```
TSharedPtr<FExtensibilityManager> FCustomizableObjectPopulationEditorModule::GetCustomizableObjectPopulationEditorToolBarExtensibilityManager()
```

AST · строки 39–39

```
39 Возвращает CustomizableObjectPopulationEditor_ToolBarExtensibilityManager
```

<a id="sym-276587"></a>

## IMPLEMENT_MODULE

Plugins/Experimental/MutablePopulation/Source/CustomizableObjectPopulationEditor/Private/MuCOPE/CustomizableObjectPopulationEditorModule.cpp, строка 47 · prototype

```
IMPLEMENT_MODULE(FCustomizableObjectPopulationEditorModule,CustomizableObjectPopulationEditor)
```

[Одноимённые определения макроса](macros.md#macro-656)

<a id="sym-276588"></a>

## LogWarning

Plugins/Experimental/MutablePopulation/Source/CustomizableObjectPopulationEditor/Private/MuCOPE/CustomizableObjectPopulationEditorModule.cpp, строка 49 · function

```
void LogWarning(const char * msg)
```

AST · строки 49–53

```
52 Вызывает UE_LOGF(LogMutable, Warning, "%ls", StringCast<TCHAR>(msg).Get() )
```

<a id="sym-276589"></a>

## LogError

Plugins/Experimental/MutablePopulation/Source/CustomizableObjectPopulationEditor/Private/MuCOPE/CustomizableObjectPopulationEditorModule.cpp, строка 56 · function

```
void LogError(const char * msg)
```

AST · строки 56–60

```
59 Вызывает UE_LOGF(LogMutable, Error, "%ls", StringCast<TCHAR>(msg).Get())
```

<a id="sym-276590"></a>

## CustomMalloc

Plugins/Experimental/MutablePopulation/Source/CustomizableObjectPopulationEditor/Private/MuCOPE/CustomizableObjectPopulationEditorModule.cpp, строка 63 · function

```
void * CustomMalloc(std::size_t Size_t,uint32_t Alignment)
```

Возвращает результат FMemory::Malloc с аргументами Size_t, Alignment. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 63–66

```
65 Возвращает FMemory::Malloc(Size_t, Alignment)
```

<a id="sym-276591"></a>

## CustomFree

Plugins/Experimental/MutablePopulation/Source/CustomizableObjectPopulationEditor/Private/MuCOPE/CustomizableObjectPopulationEditorModule.cpp, строка 69 · function

```
void CustomFree(void * mem)
```

Возвращает результат FMemory::Free с аргументами mem. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 69–72

```
71 Возвращает FMemory::Free(mem)
```

<a id="sym-276592"></a>

## FCustomizableObjectPopulationEditorModule::StartupModule

Plugins/Experimental/MutablePopulation/Source/CustomizableObjectPopulationEditor/Private/MuCOPE/CustomizableObjectPopulationEditorModule.cpp, строка 75 · function

```
void FCustomizableObjectPopulationEditorModule::StartupModule()
```

AST · строки 75–86

```
78 Объявляет — FPropertyEditorModule& PropertyModule = FModuleManager::LoadModuleChecked<FPropertyEditorModule>("PropertyEditor");
80 Вызывает PropertyModule.RegisterCustomClassLayout("CustomizableObjectPopulationClass", FOnGetDetailCustomizationInstance::CreateStatic(&FCustomizableObjectPopulationClassDetails::MakeInstance))
83 Вызывает FCustomizableObjectPopulationEditorStyle::Initialize()
85 Записывает в CustomizableObjectPopulationEditor_ToolBarExtensibilityManager значение MakeShareable(new FExtensibilityManager)
```

<a id="sym-276593"></a>

## FCustomizableObjectPopulationEditorModule::ShutdownModule

Plugins/Experimental/MutablePopulation/Source/CustomizableObjectPopulationEditor/Private/MuCOPE/CustomizableObjectPopulationEditorModule.cpp, строка 89 · function

```
void FCustomizableObjectPopulationEditorModule::ShutdownModule()
```

AST · строки 89–100

```
91 Если (FModuleManager::Get().IsModuleLoaded("PropertyEditor"))
93   Объявляет — FPropertyEditorModule& PropertyModule = FModuleManager::GetModuleChecked<FPropertyEditorModule>("PropertyEditor");
94   Вызывает PropertyModule.UnregisterCustomClassLayout("CustomizableObjectPopulationClass")
97 Вызывает CustomizableObjectPopulationEditor_ToolBarExtensibilityManager.Reset()
99 Вызывает FCustomizableObjectPopulationEditorStyle::Shutdown()
```

<a id="sym-276594"></a>

## FCustomizableObjectPopulationEditorModule::CreateCustomizableObjectPopulationEditor

Plugins/Experimental/MutablePopulation/Source/CustomizableObjectPopulationEditor/Private/MuCOPE/CustomizableObjectPopulationEditorModule.cpp, строка 103 · function

```
TSharedRef<ICustomizableObjectPopulationEditor> FCustomizableObjectPopulationEditorModule::CreateCustomizableObjectPopulationEditor(const EToolkitMode::Type Mode,const TSharedPtr<IToolkitHost> & InitToolkitHost,UCustomizableObjectPopulation * CustomizablePopulation)
```

AST · строки 103–108

```
105 Объявляет — TSharedRef<FCustomizableObjectPopulationEditor> NewCustomizableObjectPopulationEditor(new FCustomizableObjectPopulationEditor());
106 Вызывает NewCustomizableObjectPopulationEditor->InitCustomizableObjectPopulationEditor(Mode, InitToolkitHost, CustomizablePopulation)
107 Возвращает NewCustomizableObjectPopulationEditor
```

<a id="sym-276595"></a>

## FCustomizableObjectPopulationEditorModule::CreateCustomizableObjectPopulationClassEditor

Plugins/Experimental/MutablePopulation/Source/CustomizableObjectPopulationEditor/Private/MuCOPE/CustomizableObjectPopulationEditorModule.cpp, строка 111 · function

```
TSharedRef<ICustomizableObjectPopulationClassEditor> FCustomizableObjectPopulationEditorModule::CreateCustomizableObjectPopulationClassEditor(const EToolkitMode::Type Mode,const TSharedPtr<IToolkitHost> & InitToolkitHost,UCustomizableObjectPopulationClass * CustomizablePopulationClass)
```

AST · строки 111–116

```
113 Объявляет — TSharedRef<FCustomizableObjectPopulationClassEditor> NewCustomizableObjectPopulationClassEditor(new FCustomizableObjectPopulationClassEditor());
114 Вызывает NewCustomizableObjectPopulationClassEditor->InitCustomizableObjectPopulationClassEditor(Mode, InitToolkitHost, CustomizablePopulationClass)
115 Возвращает NewCustomizableObjectPopulationClassEditor
```

<a id="sym-276596"></a>

## FCustomizableObjectPopulationEditorStyle::Initialize

Plugins/Experimental/MutablePopulation/Source/CustomizableObjectPopulationEditor/Private/MuCOPE/CustomizableObjectPopulationEditorStyle.cpp, строка 15 · function

```
void FCustomizableObjectPopulationEditorStyle::Initialize()
```

AST · строки 15–23

```
18 Если (!CustomizableObjectPopulationEditorStyleInstance.IsValid())
20   Записывает в CustomizableObjectPopulationEditorStyleInstance значение Create()
21   Вызывает FSlateStyleRegistry::RegisterSlateStyle(*CustomizableObjectPopulationEditorStyleInstance)
```

<a id="sym-276597"></a>

## FCustomizableObjectPopulationEditorStyle::Shutdown

Plugins/Experimental/MutablePopulation/Source/CustomizableObjectPopulationEditor/Private/MuCOPE/CustomizableObjectPopulationEditorStyle.cpp, строка 26 · function

```
void FCustomizableObjectPopulationEditorStyle::Shutdown()
```

AST · строки 26–34

```
28 Если (CustomizableObjectPopulationEditorStyleInstance.IsValid())
30   Вызывает FSlateStyleRegistry::UnRegisterSlateStyle(*CustomizableObjectPopulationEditorStyleInstance.Get())
31   Вызывает ensure(CustomizableObjectPopulationEditorStyleInstance.IsUnique())
32   Вызывает CustomizableObjectPopulationEditorStyleInstance.Reset()
```

<a id="sym-276598"></a>

## FCustomizableObjectPopulationEditorStyle::Get

Plugins/Experimental/MutablePopulation/Source/CustomizableObjectPopulationEditor/Private/MuCOPE/CustomizableObjectPopulationEditorStyle.cpp, строка 37 · function

```
const ISlateStyle & FCustomizableObjectPopulationEditorStyle::Get()
```

Границы Ctags · строки 37–40

```
39 Возвращает *CustomizableObjectPopulationEditorStyleInstance
```

<a id="sym-276599"></a>

## FCustomizableObjectPopulationEditorStyle::GetStyleSetName

Plugins/Experimental/MutablePopulation/Source/CustomizableObjectPopulationEditor/Private/MuCOPE/CustomizableObjectPopulationEditorStyle.cpp, строка 43 · function

```
FName FCustomizableObjectPopulationEditorStyle::GetStyleSetName()
```

AST · строки 43–47

```
45 Объявляет — static FName StyleSetName(TEXT("CustomizableObjectPopulationEditorStyle"));
46 Возвращает StyleSetName
```

<a id="sym-276600"></a>

## FCustomizableObjectPopulationEditorStyle::RelativePathToPluginPath

Plugins/Experimental/MutablePopulation/Source/CustomizableObjectPopulationEditor/Private/MuCOPE/CustomizableObjectPopulationEditorStyle.cpp, строка 50 · function

```
FString FCustomizableObjectPopulationEditorStyle::RelativePathToPluginPath(const FString & RelativePath,const ANSICHAR * Extension)
```

AST · строки 50–54

```
52 Объявляет — static FString ContentDir = IPluginManager::Get().FindPlugin(TEXT("Mutable"))->GetContentDir();
53 Возвращает (ContentDir / RelativePath) + Extension
```

<a id="sym-276601"></a>

## FCustomizableObjectPopulationEditorStyle::Create

Plugins/Experimental/MutablePopulation/Source/CustomizableObjectPopulationEditor/Private/MuCOPE/CustomizableObjectPopulationEditorStyle.cpp, строка 61 · function

```
TSharedRef<FSlateStyleSet> FCustomizableObjectPopulationEditorStyle::Create()
```

AST · строки 61–88

```
63 Объявляет — const FVector2D Icon20x20(20.0f, 20.0f);
69 Объявляет — TSharedRef< FSlateStyleSet > Style = MakeShareable(new FSlateStyleSet("CustomizableObjectPopulationEditorStyle"));
70 Вызывает Style->SetContentRoot(FPaths::EngineContentDir() / TEXT("Editor/Slate"))
73 Вызывает Style->Set("CustomizableObjectPopulationClassEditor.SaveCustomizableObject", new IMAGE_BRUSH_SVG(Style, "Starship/Common/SaveCurrent", Icon20x20))
74 Вызывает Style->Set("CustomizableObjectPopulationClassEditor.OpenCustomizableObjectEditor", new IMAGE_BRUSH_SVG(Style, "Starship/Common/blueprint", Icon20x20))
75 Вызывает Style->Set("CustomizableObjectPopulationClassEditor.SaveEditorCurve", new IMAGE_BRUSH_SVG(Style, "Starship/Common/SaveCurrent", Icon20x20))
76 Вызывает Style->Set("CustomizableObjectPopulationClassEditor.TestPopulationClass", new IMAGE_BRUSH_SVG(Style, "Starship/Common/play", Icon20x20))
77 Вызывает Style->Set("CustomizableObjectPopulationClassEditor.GenerateInstances", new IMAGE_BRUSH_SVG(Style, "Starship/Persona/PersonaCreateAsset", Icon20x20))
78 Вызывает Style->Set("CustomizableObjectPopulationClassEditor.InspectSelectedInstance", new IMAGE_BRUSH_SVG(Style, "Starship/Persona/SkeletalMesh", Icon20x20))
79 Вызывает Style->Set("CustomizableObjectPopulationClassEditor.InspectSelectedSkeletalMesh", new IMAGE_BRUSH_SVG(Style, "Starship/Common/SkeletalMesh", Icon20x20))
82 Вызывает Style->Set("CustomizableObjectPopulationEditor.TestPopulation", new IMAGE_BRUSH_SVG(Style, "Starship/Common/play", Icon20x20))
83 Вызывает Style->Set("CustomizableObjectPopulationEditor.GenerateInstances", new IMAGE_BRUSH_SVG(Style, "Starship/Persona/PersonaCreateAsset", Icon20x20))
84 Вызывает Style->Set("CustomizableObjectPopulationEditor.InspectSelectedInstance", new IMAGE_BRUSH_SVG(Style, "Starship/Persona/SkeletalMesh", Icon20x20))
85 Вызывает Style->Set("CustomizableObjectPopulationEditor.InspectSelectedSkeletalMesh", new IMAGE_BRUSH_SVG(Style, "Starship/Common/SkeletalMesh", Icon20x20))
87 Возвращает Style
```

<a id="sym-276602"></a>

## FCustomizableObjectPopulationEditorStyle::Initialize

Plugins/Experimental/MutablePopulation/Source/CustomizableObjectPopulationEditor/Private/MuCOPE/CustomizableObjectPopulationEditorStyle.h, строка 15 · prototype

```
void FCustomizableObjectPopulationEditorStyle::Initialize()
```

[Разбор связанной реализации](symbols-0277.md#sym-276596)

Комментарий исходника

```
Creates and Registers the plugin SlateStyle
```

<a id="sym-276603"></a>

## FCustomizableObjectPopulationEditorStyle::Shutdown

Plugins/Experimental/MutablePopulation/Source/CustomizableObjectPopulationEditor/Private/MuCOPE/CustomizableObjectPopulationEditorStyle.h, строка 18 · prototype

```
void FCustomizableObjectPopulationEditorStyle::Shutdown()
```

[Разбор связанной реализации](symbols-0277.md#sym-276597)

Комментарий исходника

```
Unregisters the plugin SlateStyle
```

<a id="sym-276604"></a>

## FCustomizableObjectPopulationEditorStyle::Get

Plugins/Experimental/MutablePopulation/Source/CustomizableObjectPopulationEditor/Private/MuCOPE/CustomizableObjectPopulationEditorStyle.h, строка 21 · prototype

```
const ISlateStyle & FCustomizableObjectPopulationEditorStyle::Get()
```

[Разбор связанной реализации](symbols-0277.md#sym-276598)

Комментарий исходника

```
@return The Slate style set for niagara editor widgets
```

<a id="sym-276605"></a>

## FCustomizableObjectPopulationEditorStyle::GetStyleSetName

Plugins/Experimental/MutablePopulation/Source/CustomizableObjectPopulationEditor/Private/MuCOPE/CustomizableObjectPopulationEditorStyle.h, строка 23 · prototype

```
FName FCustomizableObjectPopulationEditorStyle::GetStyleSetName()
```

[Разбор связанной реализации](symbols-0277.md#sym-276599)

<a id="sym-276606"></a>

## FCustomizableObjectPopulationEditorStyle::RelativePathToPluginPath

Plugins/Experimental/MutablePopulation/Source/CustomizableObjectPopulationEditor/Private/MuCOPE/CustomizableObjectPopulationEditorStyle.h, строка 24 · prototype

```
FString FCustomizableObjectPopulationEditorStyle::RelativePathToPluginPath(const FString & RelativePath,const ANSICHAR * Extension)
```

[Разбор связанной реализации](symbols-0277.md#sym-276600)

<a id="sym-276607"></a>

## FCustomizableObjectPopulationEditorStyle::Create

Plugins/Experimental/MutablePopulation/Source/CustomizableObjectPopulationEditor/Private/MuCOPE/CustomizableObjectPopulationEditorStyle.h, строка 30 · prototype

```
TSharedRef<class FSlateStyleSet> FCustomizableObjectPopulationEditorStyle::Create()
```

[Разбор связанной реализации](symbols-0277.md#sym-276601)

Комментарий исходника

```
Creates the plugin style
```

<a id="sym-276608"></a>

## FCustomizableObjectPopulationEditorViewportClient::FCustomizableObjectPopulationEditorViewportClient

Plugins/Experimental/MutablePopulation/Source/CustomizableObjectPopulationEditor/Private/MuCOPE/CustomizableObjectPopulationEditorViewportClient.cpp, строка 15 · function

```
FCustomizableObjectPopulationEditorViewportClient::FCustomizableObjectPopulationEditorViewportClient(const TSharedRef<FAdvancedPreviewScene> & InPreviewScene)
```

AST · строки 15–25

```
16 Инициализирует — : FEditorViewportClient(nullptr, &InPreviewScene.Get())
19 Вызывает Widget->SetDefaultVisibility(false)
21 Объявляет — FAdvancedPreviewScene* PreviewSceneCasted = static_cast<FAdvancedPreviewScene*>(PreviewScene);
22 Вызывает PreviewSceneCasted->SetEnvironmentVisibility(false)
24 Записывает в SelectedInstance значение -1
```

<a id="sym-276609"></a>

## FCustomizableObjectPopulationEditorViewportClient::~FCustomizableObjectPopulationEditorViewportClient

Plugins/Experimental/MutablePopulation/Source/CustomizableObjectPopulationEditor/Private/MuCOPE/CustomizableObjectPopulationEditorViewportClient.cpp, строка 28 · function

```
FCustomizableObjectPopulationEditorViewportClient::~FCustomizableObjectPopulationEditorViewportClient()
```

AST · строки 28–30

```
29 Пустое тело функции.
```

<a id="sym-276610"></a>

## FCustomizableObjectPopulationEditorViewportClient::Tick

Plugins/Experimental/MutablePopulation/Source/CustomizableObjectPopulationEditor/Private/MuCOPE/CustomizableObjectPopulationEditorViewportClient.cpp, строка 33 · function

```
void FCustomizableObjectPopulationEditorViewportClient::Tick(float DeltaSeconds)
```

AST · строки 33–39

```
35 Вызывает FEditorViewportClient::Tick(DeltaSeconds)
38 Вызывает PreviewScene->GetWorld()->Tick(LEVELTICK_All, DeltaSeconds)
```

<a id="sym-276611"></a>

## FCustomizableObjectPopulationEditorViewportClient::SetPreviewComponent

Plugins/Experimental/MutablePopulation/Source/CustomizableObjectPopulationEditor/Private/MuCOPE/CustomizableObjectPopulationEditorViewportClient.cpp, строка 42 · function

```
void FCustomizableObjectPopulationEditorViewportClient::SetPreviewComponent(TArray<USkeletalMeshComponent * > InSkeletalMeshComponent,TArray<UCapsuleComponent * > InColliderComponents)
```

AST · строки 42–63

```
44 Если (InSkeletalMeshComponent.Num() > 0)
47   Вызывает SkeletalMeshComponents.Empty()
48   Вызывает ColliderComponents.Empty()
51   Записывает в SkeletalMeshComponents значение ObjectPtrWrap(InSkeletalMeshComponent)
52   Записывает в ColliderComponents значение ObjectPtrWrap(InColliderComponents)
54   Записывает в SelectedInstance значение -1
57   Цикл — for (int32 i = 0; i < ColliderComponents.Num(); ++i)
59     Вызывает ColliderComponents[i]->SetVisibility(false)
60     Записывает в ColliderComponents[i]->ShapeColor значение FColor(0,255,0,255)
```

<a id="sym-276612"></a>

## FCustomizableObjectPopulationEditorViewportClient::AddReferencedObjects

Plugins/Experimental/MutablePopulation/Source/CustomizableObjectPopulationEditor/Private/MuCOPE/CustomizableObjectPopulationEditorViewportClient.cpp, строка 66 · function

```
void FCustomizableObjectPopulationEditorViewportClient::AddReferencedObjects(FReferenceCollector & Collector)
```

AST · строки 66–73

```
68 Цикл — for (int32 i = 0; i < SkeletalMeshComponents.Num(); ++i)
70   Вызывает Collector.AddReferencedObject(SkeletalMeshComponents[i])
71   Вызывает Collector.AddReferencedObject(ColliderComponents[i])
```

<a id="sym-276613"></a>

## FCustomizableObjectPopulationEditorViewportClient::ProcessClick

Plugins/Experimental/MutablePopulation/Source/CustomizableObjectPopulationEditor/Private/MuCOPE/CustomizableObjectPopulationEditorViewportClient.cpp, строка 76 · function

```
void FCustomizableObjectPopulationEditorViewportClient::ProcessClick(FSceneView & View,HHitProxy * HitProxy,FKey Key,EInputEvent Event,uint32 HitX,uint32 HitY)
```

AST · строки 76–122

```
79 Объявляет — FViewportCursorLocation MouseViewportRay(&View, this, HitX, HitY);
80 Объявляет — FHitResult HitResult(1.0f);
81 Объявляет — const FVector RayInit(MouseViewportRay.GetOrigin());
82 Объявляет — const FVector RayEnd(MouseViewportRay.GetOrigin() + MouseViewportRay.GetDirection()*10000.0f);
84 Объявляет — FVector ViewLocation = GetViewLocation();
85 Объявляет — FVector SelectionHit(HALF_WORLD_MAX);
86 Записывает в SelectedInstance значение -1
89 Цикл — for (int32 i = 0; i < ColliderComponents.Num(); ++i)
91   Если (SkeletalMeshComponents[i] && SkeletalMeshComponents[i]->GetSkinnedAsset())
93     Объявляет — FVector BoxExtent = SkeletalMeshComponents[i]->Bounds.BoxExtent;
94     Вызывает ColliderComponents[i]->SetVisibility(false)
97     Если (BoxExtent.Z != ColliderComponents[i]->GetUnscaledCapsuleHalfHeight())
99       Объявляет — FVector Location = ColliderComponents[i]->GetRelativeLocation();
100       Обновляет Location.Z операцией += с BoxExtent.Z
102       Вызывает ColliderComponents[i]->SetRelativeLocation(Location)
103       Вызывает ColliderComponents[i]->SetCapsuleSize(BoxExtent.X > BoxExtent.Y ? BoxExtent.Y : BoxExtent.X, BoxExtent.Z)
107     Если (ColliderComponents[i]->LineTraceComponent(HitResult, RayInit, RayEnd, FCollisionQueryParams(FName(TEXT("trace")), true)))
109       Если (FVector::DistSquared(ViewLocation, HitResult.Location) < FVector::DistSquared(ViewLocation, SelectionHit))
111         Записывает в SelectionHit значение HitResult.Location
112         Записывает в SelectedInstance значение i
118 Если (SelectedInstance != -1)
120   Вызывает ColliderComponents[SelectedInstance]->SetVisibility(true)
```

<a id="sym-276614"></a>

## FCustomizableObjectPopulationEditorViewportClient::FCustomizableObjectPopulationEditorViewportClient

Plugins/Experimental/MutablePopulation/Source/CustomizableObjectPopulationEditor/Private/MuCOPE/CustomizableObjectPopulationEditorViewportClient.h, строка 18 · prototype

```
FCustomizableObjectPopulationEditorViewportClient::FCustomizableObjectPopulationEditorViewportClient(const TSharedRef<FAdvancedPreviewScene> & InPreviewScene)
```

[Разбор связанной реализации](symbols-0277.md#sym-276608)

<a id="sym-276615"></a>

## FCustomizableObjectPopulationEditorViewportClient::~FCustomizableObjectPopulationEditorViewportClient

Plugins/Experimental/MutablePopulation/Source/CustomizableObjectPopulationEditor/Private/MuCOPE/CustomizableObjectPopulationEditorViewportClient.h, строка 19 · prototype

```
FCustomizableObjectPopulationEditorViewportClient::~FCustomizableObjectPopulationEditorViewportClient()
```

[Разбор связанной реализации](symbols-0277.md#sym-276609)

<a id="sym-276616"></a>

## FCustomizableObjectPopulationEditorViewportClient::Tick

Plugins/Experimental/MutablePopulation/Source/CustomizableObjectPopulationEditor/Private/MuCOPE/CustomizableObjectPopulationEditorViewportClient.h, строка 21 · prototype

```
void FCustomizableObjectPopulationEditorViewportClient::Tick(float DeltaSeconds)
```

[Разбор связанной реализации](symbols-0277.md#sym-276610)

<a id="sym-276617"></a>

## FCustomizableObjectPopulationEditorViewportClient::SetPreviewComponent

Plugins/Experimental/MutablePopulation/Source/CustomizableObjectPopulationEditor/Private/MuCOPE/CustomizableObjectPopulationEditorViewportClient.h, строка 23 · prototype

```
void FCustomizableObjectPopulationEditorViewportClient::SetPreviewComponent(TArray<USkeletalMeshComponent * > InSkeletalMeshComponent,TArray<class UCapsuleComponent * > InColliderComponents)
```

[Разбор связанной реализации](symbols-0277.md#sym-276611)

<a id="sym-276618"></a>

## FCustomizableObjectPopulationEditorViewportClient::AddReferencedObjects

Plugins/Experimental/MutablePopulation/Source/CustomizableObjectPopulationEditor/Private/MuCOPE/CustomizableObjectPopulationEditorViewportClient.h, строка 26 · prototype

```
void FCustomizableObjectPopulationEditorViewportClient::AddReferencedObjects(FReferenceCollector & Collector)
```

[Разбор связанной реализации](symbols-0277.md#sym-276612)

Комментарий исходника

```
FSerializableObject interface
```

<a id="sym-276619"></a>

## FCustomizableObjectPopulationEditorViewportClient::ProcessClick

Plugins/Experimental/MutablePopulation/Source/CustomizableObjectPopulationEditor/Private/MuCOPE/CustomizableObjectPopulationEditorViewportClient.h, строка 30 · prototype

```
void FCustomizableObjectPopulationEditorViewportClient::ProcessClick(FSceneView & View,HHitProxy * HitProxy,FKey Key,EInputEvent Event,uint32 HitX,uint32 HitY)
```

[Разбор связанной реализации](symbols-0277.md#sym-276613)

Комментарий исходника

```
Select an instance of the viewport
```

<a id="sym-276620"></a>

## FCustomizableObjectPopulationEditorViewportClient::GetSelectedInstance

Plugins/Experimental/MutablePopulation/Source/CustomizableObjectPopulationEditor/Private/MuCOPE/CustomizableObjectPopulationEditorViewportClient.h, строка 32 · function

```
int32 FCustomizableObjectPopulationEditorViewportClient::GetSelectedInstance()
```

AST · строки 32–32

```
32 Возвращает SelectedInstance
```

<a id="sym-276621"></a>

## UCustomizableObjectPopulationFactory::UCustomizableObjectPopulationFactory

Plugins/Experimental/MutablePopulation/Source/CustomizableObjectPopulationEditor/Private/MuCOPE/CustomizableObjectPopulationFactory.cpp, строка 14 · function

```
UCustomizableObjectPopulationFactory::UCustomizableObjectPopulationFactory()
```

AST · строки 14–20

```
14 Инициализирует — : Super()
17 Записывает в bCreateNew значение true
18 Записывает в SupportedClass значение UCustomizableObjectPopulation::StaticClass()
19 Записывает в bEditAfterNew значение true
```

<a id="sym-276622"></a>

## UCustomizableObjectPopulationFactory::FactoryCreateNew

Plugins/Experimental/MutablePopulation/Source/CustomizableObjectPopulationEditor/Private/MuCOPE/CustomizableObjectPopulationFactory.cpp, строка 22 · function

```
UObject * UCustomizableObjectPopulationFactory::FactoryCreateNew(UClass * Class,UObject * InParent,FName Name,EObjectFlags Flags,UObject * Context,FFeedbackContext * Warn)
```

AST · строки 22–27

```
24 Объявляет — UCustomizableObjectPopulation* CustomizableObjectPopulation = NewObject<UCustomizableObjectPopulation>(InParent, Class, Name, Flags);
26 Возвращает CustomizableObjectPopulation
```

<a id="sym-276623"></a>

## UCustomizableObjectPopulationFactory::ShouldShowInNewMenu

Plugins/Experimental/MutablePopulation/Source/CustomizableObjectPopulationEditor/Private/MuCOPE/CustomizableObjectPopulationFactory.cpp, строка 29 · function

```
bool UCustomizableObjectPopulationFactory::ShouldShowInNewMenu() const
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 29–32

```
31 Возвращает true
```

<a id="sym-276624"></a>

## SCustomizableObjectPopulationClassTagsManager::Construct

Plugins/Experimental/MutablePopulation/Source/CustomizableObjectPopulationEditor/Private/MuCOPE/SCustomizableObjectPopulationClassTagManager.cpp, строка 14 · function

```
void SCustomizableObjectPopulationClassTagsManager::Construct(const FArguments & InArgs)
```

AST · строки 14–20

```
16 Записывает в CustomizableObject значение InArgs._CustomizableObject
17 Записывает в RootObject значение InArgs._RootObject
19 Вызывает RebuildWidget()
```

<a id="sym-276625"></a>

## SCustomizableObjectPopulationClassTagsManager::RebuildWidget

Plugins/Experimental/MutablePopulation/Source/CustomizableObjectPopulationEditor/Private/MuCOPE/SCustomizableObjectPopulationClassTagManager.cpp, строка 22 · function

```
void SCustomizableObjectPopulationClassTagsManager::RebuildWidget()
```

AST · строки 22–67

```
25 Вызывает BuildTagSelector()
26 Вызывает BuildTagManager()
28 Объявляет — TSharedRef<SScrollBar> ScrollBar = SNew(SScrollBar).AlwaysShowScrollbar(true);
31 Объявляет — float OldScrollOffset = 0.0f;
32 Если (ScrollBox.IsValid())
34   Записывает в OldScrollOffset значение ScrollBox->GetScrollOffset()
37 Операция — ChildSlot [ SAssignNew(ScrollBox, SScrollBox) .ExternalScrollbar(ScrollBar) .ScrollBarAlwaysVisible(true) + SScrollBox::Slot() [ SNew(SVerticalBox) + SVerticalBox::Slot() .AutoHeight() .Padding(0.0f, 10.0f, 0.0f, 0.0f) [ TagSelector.ToSharedRef() ] + SVerticalBox::Slot() .AutoHeight() .Padding(0.0f,10.0f,0.0f,0.0f) [ TagManager.ToSharedRef() ] ] ]
63 Если (ScrollBox.IsValid())
65   Вызывает ScrollBox->SetScrollOffset(OldScrollOffset)
```

<a id="sym-276626"></a>

## SCustomizableObjectPopulationClassTagsManager::BuildTagSelector

Plugins/Experimental/MutablePopulation/Source/CustomizableObjectPopulationEditor/Private/MuCOPE/SCustomizableObjectPopulationClassTagManager.cpp, строка 69 · function

```
void SCustomizableObjectPopulationClassTagsManager::BuildTagSelector()
```

AST · строки 69–159

```
71 Вызывает TagOptions.Empty()
73 Записывает в TagSelector значение SNew(SVerticalBox)
75 Операция — TagSelector->AddSlot() .AutoHeight() [ SNew(STextBlock) .Text(LOCTEXT("TagSelector","Tag Selector:")) .Font(FCoreStyle::GetDefaultFontStyle("Regular", 14)) ]
83 Операция — TagSelector->AddSlot() .AutoHeight() .Padding(5.0f,10.0f,0.0f,0.0f) [ SNew(SHorizontalBox) +SHorizontalBox::Slot() .AutoWidth() .Padding(0.0f, 3.0f, 0.0f, 0.0f) [ SNew(STextBlock) .Text(FText::FromString(FString::Printf(TEXT("%d Tags"),CustomizableObject->GetPrivate()->GetCustomizableObjectClassTags().Num()))) ] + SHorizontalBox::Slot() .AutoWidth() .Padding(5.0f, 0.0f, 0.0f, 0.0f) [ SNew(SButton) .OnClicked(this, &SCustomizableObjectPopulationClassTagsManager::OnAddTagSelectorButtonPressed) .ToolTipText(LOCTEXT("AddTagSelector", "Add a Tag to the Customizable Object")) [ SNew(SImage) .Image(FAppStyle::GetBrush(TEXT("Plus"))) ] ] ]
110 Цикл — for (int32 i = 0; i < RootObject->GetPrivate()->GetPopulationClassTags().Num(); ++i)
112   Вызывает TagOptions.Add(MakeShareable(new FString(RootObject->GetPrivate()->GetPopulationClassTags()[i])))
115 Вызывает TagOptions.Add(MakeShareable(new FString("None")))
117 Цикл — for (int32 i = 0; i < CustomizableObject->GetPrivate()->GetCustomizableObjectClassTags().Num(); ++i)
119   Объявляет — int32 TagIndex = TagOptions.Num()-1;
120   Объявляет — TSharedPtr<FString > SelectedOption;
122   Цикл — for (int32 j = 0; j < RootObject->GetPrivate()->GetPopulationClassTags().Num(); ++j)
124     Если (CustomizableObject->GetPrivate()->GetCustomizableObjectClassTags()[i] == RootObject->GetPrivate()->GetPopulationClassTags()[j])
126       Записывает в TagIndex значение j
130   Записывает в SelectedOption значение TagOptions[TagIndex]
132   Операция — TagSelector->AddSlot() .AutoHeight() .Padding(15.0f, 5.0f, 0.0f, 0.0f) [ SNew(SHorizontalBox) +SHorizontalBox::Slot() .AutoWidth() [ SNew(STextComboBox) .OptionsSource(&TagOptions) .InitiallySelectedItem(SelectedOption) .OnSelectionChanged(this,&SCustomizableObjectPopulationClassTagsManager::OnComboBoxSelectionChanged, i) ] + SHorizontalBox::Slot() .AutoWidth() [ SNew(SButton) .OnClicked(this, &SCustomizableObjectPopulationClassTagsManager::OnRemoveTagSelectorClicked, i) .ToolTipText(LOCTEXT("RemoveTag", "Remove Tag")) [ SNew(SImage) .Image(FAppStyle::GetBrush(TEXT("Cross"))) ] ] ]
```

<a id="sym-276627"></a>

## SCustomizableObjectPopulationClassTagsManager::OnAddTagSelectorButtonPressed

Plugins/Experimental/MutablePopulation/Source/CustomizableObjectPopulationEditor/Private/MuCOPE/SCustomizableObjectPopulationClassTagManager.cpp, строка 162 · function

```
FReply SCustomizableObjectPopulationClassTagsManager::OnAddTagSelectorButtonPressed()
```

AST · строки 162–170

```
164 Вызывает CustomizableObject->GetPrivate()->GetCustomizableObjectClassTags().Add("")
165 Вызывает CustomizableObject->MarkPackageDirty()
167 Вызывает RebuildWidget()
169 Возвращает FReply::Handled()
```

<a id="sym-276628"></a>

## SCustomizableObjectPopulationClassTagsManager::OnComboBoxSelectionChanged

Plugins/Experimental/MutablePopulation/Source/CustomizableObjectPopulationEditor/Private/MuCOPE/SCustomizableObjectPopulationClassTagManager.cpp, строка 173 · function

```
void SCustomizableObjectPopulationClassTagsManager::OnComboBoxSelectionChanged(TSharedPtr<FString> Selection,ESelectInfo::Type SelectInfo,int32 Index)
```

AST · строки 173–180

```
175 Если (Selection.IsValid())
177   Записывает в CustomizableObject->GetPrivate()->GetCustomizableObjectClassTags()[Index] значение *Selection
178   Вызывает CustomizableObject->MarkPackageDirty()
```

<a id="sym-276629"></a>

## SCustomizableObjectPopulationClassTagsManager::OnRemoveTagSelectorClicked

Plugins/Experimental/MutablePopulation/Source/CustomizableObjectPopulationEditor/Private/MuCOPE/SCustomizableObjectPopulationClassTagManager.cpp, строка 182 · function

```
FReply SCustomizableObjectPopulationClassTagsManager::OnRemoveTagSelectorClicked(int32 Index)
```

AST · строки 182–190

```
184 Вызывает CustomizableObject->GetPrivate()->GetCustomizableObjectClassTags().RemoveAt(Index)
185 Вызывает CustomizableObject->MarkPackageDirty()
187 Вызывает RebuildWidget()
189 Возвращает FReply::Handled()
```

<a id="sym-276630"></a>

## SCustomizableObjectPopulationClassTagsManager::BuildTagManager

Plugins/Experimental/MutablePopulation/Source/CustomizableObjectPopulationEditor/Private/MuCOPE/SCustomizableObjectPopulationClassTagManager.cpp, строка 193 · function

```
void SCustomizableObjectPopulationClassTagsManager::BuildTagManager()
```

AST · строки 193–270

```
195 Записывает в TagManager значение SNew(SVerticalBox)
197 Операция — TagManager->AddSlot() .AutoHeight() [ SNew(STextBlock) .Text(LOCTEXT("TagManager", "Tag Manager:")) .Font(FCoreStyle::GetDefaultFontStyle("Regular", 14)) ]
205 Операция — TagManager->AddSlot() .AutoHeight() .Padding(5.0f, 10.0f, 0.0f, 0.0f) [ SNew(SHorizontalBox) + SHorizontalBox::Slot() .AutoWidth() .Padding(0.0f, 3.0f, 0.0f, 0.0f) [ SNew(STextBlock) .Text(FText::FromString(FString::Printf(TEXT("%d Tags"), RootObject->GetPrivate()->GetPopulationClassTags().Num()))) ] + SHorizontalBox::Slot() .AutoWidth() .Padding(5.0f, 0.0f, 0.0f, 0.0f) [ SNew(SButton) .OnClicked(this, &SCustomizableObjectPopulationClassTagsManager::OnAddTagButtonPressed) .ToolTipText(LOCTEXT("AddTag", "Add a Tag to the Root Object")) [ SNew(SImage) .Image(FAppStyle::GetBrush(TEXT("Plus"))) ] ] ]
232 Цикл — for (int32 i = 0; i < RootObject->GetPrivate()->GetPopulationClassTags().Num(); ++i)
234   Операция — TagManager->AddSlot() .AutoHeight() .Padding(15.0f, 10.0f, 0.0f, 0.0f) [ SNew(SHorizontalBox) + SHorizontalBox::Slot() .AutoWidth() .Padding(0.0f, 3.0f, 0.0f, 0.0f) [ SNew(STextBlock) .Text(FText::FromString(FString::Printf(TEXT("%d."), i+1))) ] + SHorizontalBox::Slot() .AutoWidth() .Padding(10.0f, 0.0f, 0.0f, 0.0f) [ SNew(SEditableTextBox) .Text(FText::FromString(RootObject->GetPrivate()->GetPopulationClassTags()[i])) .OnTextCommitted(this, &SCustomizableObjectPopulationClassTagsManager::OnTextCommited, i) ] + SHorizontalBox::Slot() .AutoWidth() .Padding(10.0f, 0.0f, 0.0f, 0.0f) [ SNew(SButton) .OnClicked(this, &SCustomizableObjectPopulationClassTagsManager::OnRemoveTagClicked, i) .ToolTipText(LOCTEXT("RemoveTag", "Remove Tag")) [ SNew(SImage) .Image(FAppStyle::GetBrush(TEXT("Cross"))) ] ] ]
```

<a id="sym-276631"></a>

## SCustomizableObjectPopulationClassTagsManager::OnAddTagButtonPressed

Plugins/Experimental/MutablePopulation/Source/CustomizableObjectPopulationEditor/Private/MuCOPE/SCustomizableObjectPopulationClassTagManager.cpp, строка 273 · function

```
FReply SCustomizableObjectPopulationClassTagsManager::OnAddTagButtonPressed()
```

AST · строки 273–281

```
275 Вызывает RootObject->GetPrivate()->GetPopulationClassTags().Add("")
276 Вызывает RootObject->MarkPackageDirty()
278 Вызывает RebuildWidget()
280 Возвращает FReply::Handled()
```

<a id="sym-276632"></a>

## SCustomizableObjectPopulationClassTagsManager::OnRemoveTagClicked

Plugins/Experimental/MutablePopulation/Source/CustomizableObjectPopulationEditor/Private/MuCOPE/SCustomizableObjectPopulationClassTagManager.cpp, строка 284 · function

```
FReply SCustomizableObjectPopulationClassTagsManager::OnRemoveTagClicked(int32 Index)
```

AST · строки 284–292

```
286 Вызывает RootObject->GetPrivate()->GetPopulationClassTags().RemoveAt(Index)
287 Вызывает RootObject->MarkPackageDirty()
289 Вызывает RebuildWidget()
291 Возвращает FReply::Handled()
```

<a id="sym-276633"></a>

## SCustomizableObjectPopulationClassTagsManager::OnTextCommited

Plugins/Experimental/MutablePopulation/Source/CustomizableObjectPopulationEditor/Private/MuCOPE/SCustomizableObjectPopulationClassTagManager.cpp, строка 295 · function

```
void SCustomizableObjectPopulationClassTagsManager::OnTextCommited(const FText & NewText,ETextCommit::Type InTextCommit,int32 Index)
```

AST · строки 295–304

```
297 Если (InTextCommit == ETextCommit::OnEnter || InTextCommit == ETextCommit::OnUserMovedFocus)
299   Записывает в RootObject->GetPrivate()->GetPopulationClassTags()[Index] значение NewText.ToString()
300   Вызывает RootObject->MarkPackageDirty()
302   Вызывает RebuildWidget()
```

<a id="sym-276634"></a>

## SCustomizableObjectPopulationClassTagsManager::SLATE_BEGIN_ARGS

Plugins/Experimental/MutablePopulation/Source/CustomizableObjectPopulationEditor/Private/MuCOPE/SCustomizableObjectPopulationClassTagManager.h, строка 20 · function

```
SCustomizableObjectPopulationClassTagsManager::SLATE_BEGIN_ARGS(SCustomizableObjectPopulationClassTagsManager)
```

AST · строки 20–20

```
20 Пустое тело функции.
```

<a id="sym-276635"></a>

## SCustomizableObjectPopulationClassTagsManager::SLATE_ARGUMENT

Plugins/Experimental/MutablePopulation/Source/CustomizableObjectPopulationEditor/Private/MuCOPE/SCustomizableObjectPopulationClassTagManager.h, строка 21 · prototype

```
SCustomizableObjectPopulationClassTagsManager::SLATE_ARGUMENT(UCustomizableObject *,CustomizableObject)
```

[Одноимённые определения макроса](macros.md#macro-1803)

<a id="sym-276636"></a>

## SCustomizableObjectPopulationClassTagsManager::RebuildWidget

Plugins/Experimental/MutablePopulation/Source/CustomizableObjectPopulationEditor/Private/MuCOPE/SCustomizableObjectPopulationClassTagManager.h, строка 27 · prototype

```
void SCustomizableObjectPopulationClassTagsManager::RebuildWidget()
```

[Разбор связанной реализации](symbols-0277.md#sym-276625)

<a id="sym-276637"></a>

## SCustomizableObjectPopulationClassTagsManager::BuildTagSelector

Plugins/Experimental/MutablePopulation/Source/CustomizableObjectPopulationEditor/Private/MuCOPE/SCustomizableObjectPopulationClassTagManager.h, строка 29 · prototype

```
void SCustomizableObjectPopulationClassTagsManager::BuildTagSelector()
```

[Разбор связанной реализации](symbols-0277.md#sym-276626)

<a id="sym-276638"></a>

## SCustomizableObjectPopulationClassTagsManager::BuildTagManager

Plugins/Experimental/MutablePopulation/Source/CustomizableObjectPopulationEditor/Private/MuCOPE/SCustomizableObjectPopulationClassTagManager.h, строка 30 · prototype

```
void SCustomizableObjectPopulationClassTagsManager::BuildTagManager()
```

[Разбор связанной реализации](symbols-0277.md#sym-276630)

<a id="sym-276639"></a>

## SCustomizableObjectPopulationClassTagsManager::OnAddTagSelectorButtonPressed

Plugins/Experimental/MutablePopulation/Source/CustomizableObjectPopulationEditor/Private/MuCOPE/SCustomizableObjectPopulationClassTagManager.h, строка 32 · prototype

```
FReply SCustomizableObjectPopulationClassTagsManager::OnAddTagSelectorButtonPressed()
```

[Разбор связанной реализации](symbols-0277.md#sym-276627)

<a id="sym-276640"></a>

## SCustomizableObjectPopulationClassTagsManager::OnAddTagButtonPressed

Plugins/Experimental/MutablePopulation/Source/CustomizableObjectPopulationEditor/Private/MuCOPE/SCustomizableObjectPopulationClassTagManager.h, строка 33 · prototype

```
FReply SCustomizableObjectPopulationClassTagsManager::OnAddTagButtonPressed()
```

[Разбор связанной реализации](symbols-0277.md#sym-276631)

<a id="sym-276641"></a>

## SCustomizableObjectPopulationClassTagsManager::OnComboBoxSelectionChanged

Plugins/Experimental/MutablePopulation/Source/CustomizableObjectPopulationEditor/Private/MuCOPE/SCustomizableObjectPopulationClassTagManager.h, строка 34 · prototype

```
void SCustomizableObjectPopulationClassTagsManager::OnComboBoxSelectionChanged(TSharedPtr<FString> Selection,ESelectInfo::Type SelectInfo,int32 Index)
```

[Разбор связанной реализации](symbols-0277.md#sym-276628)

<a id="sym-276642"></a>

## SCustomizableObjectPopulationClassTagsManager::OnRemoveTagSelectorClicked

Plugins/Experimental/MutablePopulation/Source/CustomizableObjectPopulationEditor/Private/MuCOPE/SCustomizableObjectPopulationClassTagManager.h, строка 35 · prototype

```
FReply SCustomizableObjectPopulationClassTagsManager::OnRemoveTagSelectorClicked(int32 Index)
```

[Разбор связанной реализации](symbols-0277.md#sym-276629)

<a id="sym-276643"></a>

## SCustomizableObjectPopulationClassTagsManager::OnRemoveTagClicked

Plugins/Experimental/MutablePopulation/Source/CustomizableObjectPopulationEditor/Private/MuCOPE/SCustomizableObjectPopulationClassTagManager.h, строка 36 · prototype

```
FReply SCustomizableObjectPopulationClassTagsManager::OnRemoveTagClicked(int32 Index)
```

[Разбор связанной реализации](symbols-0277.md#sym-276632)

<a id="sym-276644"></a>

## SCustomizableObjectPopulationClassTagsManager::OnTextCommited

Plugins/Experimental/MutablePopulation/Source/CustomizableObjectPopulationEditor/Private/MuCOPE/SCustomizableObjectPopulationClassTagManager.h, строка 37 · prototype

```
void SCustomizableObjectPopulationClassTagsManager::OnTextCommited(const FText & NewText,ETextCommit::Type InTextCommit,int32 Index)
```

[Разбор связанной реализации](symbols-0277.md#sym-276633)

<a id="sym-276645"></a>

## SCustomizableObjectPopulationClassTagsTool::Construct

Plugins/Experimental/MutablePopulation/Source/CustomizableObjectPopulationEditor/Private/MuCOPE/SCustomizableObjectPopulationClassTagsTool.cpp, строка 22 · function

```
void SCustomizableObjectPopulationClassTagsTool::Construct(const FArguments & InArgs)
```

AST · строки 22–27

```
24 Записывает в PopulationClass значение InArgs._PopulationClass
26 Вызывает GenerateChildSlot()
```

<a id="sym-276646"></a>

## SCustomizableObjectPopulationClassTagsTool::Tick

Plugins/Experimental/MutablePopulation/Source/CustomizableObjectPopulationEditor/Private/MuCOPE/SCustomizableObjectPopulationClassTagsTool.cpp, строка 30 · function

```
void SCustomizableObjectPopulationClassTagsTool::Tick(const FGeometry & AllottedGeometry,const double InCurrentTime,const float InDeltaTime)
```

AST · строки 30–53

```
33 Если (PopulationClass)
36   Если (bNeedsUpdate && PopulationClass->CustomizableObject)
38     Вызывает GenerateChildSlot()
42   Если (!bNeedsUpdate && !PopulationClass->CustomizableObject)
44     Вызывает GenerateChildSlot()
48   Если (SelectedCustomizableObject != PopulationClass->CustomizableObject)
50     Вызывает GenerateChildSlot()
```

<a id="sym-276647"></a>

## SCustomizableObjectPopulationClassTagsTool::GenerateChildSlot

Plugins/Experimental/MutablePopulation/Source/CustomizableObjectPopulationEditor/Private/MuCOPE/SCustomizableObjectPopulationClassTagsTool.cpp, строка 56 · function

```
void SCustomizableObjectPopulationClassTagsTool::GenerateChildSlot()
```

AST · строки 56–205

```
58 Если (PopulationClass->CustomizableObject)
60   Записывает в bNeedsUpdate значение false
61   Записывает в SelectedCustomizableObject значение PopulationClass->CustomizableObject
63   Объявляет — float OldScrollOffset = 0.0f;
64   Если (ScrollBox.IsValid())
66     Записывает в OldScrollOffset значение ScrollBox->GetScrollOffset()
69   Записывает в TagsViewer значение SNew(SVerticalBox)
72   Вызывает GenerateTagsManager()
73   Вызывает GenerateTagsViewer()
74   Вызывает GenerateParameterManager()
75   Вызывает GenerateParameterOptionsManager()
77   Объявляет — TSharedRef<SScrollBar> ScrollBar = SNew(SScrollBar).AlwaysShowScrollbar(true).Thickness(FVector2D(12.0f, 12.0f));
78   Объявляет — TSharedRef<SScrollBar> TagsScrollBar = SNew(SScrollBar).AlwaysShowScrollbar(false).Thickness(FVector2D(12.0f, 12.0f));
80   Операция — ChildSlot [ SAssignNew(ScrollBox,SScrollBox) .ExternalScrollbar(ScrollBar) .ScrollBarAlwaysVisible(true) + SScrollBox::Slot() [ SNew(SVerticalBox) + SVerticalBox::Slot() .AutoHeight() [ SAssignNew(TagsManagerExpandableArea, SExpandableArea) .InitiallyCollapsed(false) .BorderBackgroundColor(FLinearColor(0.6f, 0.6f, 0.6f, 1.0f)) .BorderImage_Lambda([this]() { return GetExpandableAreaBorderImage(*TagsManagerExpandableArea); }) .BodyBorderImage(FAppStyle::GetBrush("ToolPanel.GroupBorder")) .BodyBorderBackgroundColor(FLinearColor::White) .HeaderContent() [ SNew(STextBlock) .Margin(FMargin(0.0f,5.0f)) .Text(LOCTEXT("ClassTagManagementText", "Population Tag Management for the current Customizable Object")) .Font(FAppStyle::GetFontStyle("DetailsView.CategoryFontStyle")) .ShadowOffset(FVector2D(1.0f, 1.0f)) ] .BodyContent() [ SNew(SVerticalBox) +SVerticalBox::Slot() .AutoHeight() [ TagsManager.ToSharedRef() ] + SVerticalBox::Slot() .AutoHeight() .MaxHeight(150.0f) .Padding(10.0f, 10.0f, 0.0f, 0.0f) [ SNew(SHorizontalBox) + SHorizontalBox::Slot() .FillWidth(1.0) [ SAssignNew(TagsScrollBox, SScrollBox) .ExternalScrollbar(TagsScrollBar) .ScrollBarAlwaysVisible(false) + SScrollBox::Slot() [ TagsViewer.ToSharedRef() ] ] + SHorizontalBox::Slot() .AutoWidth() [ SNew(SBox) .WidthOverride(FOptionalSize(16)) [ TagsScrollBar ] ] ] ] ] + SVerticalBox::Slot() .AutoHeight() .Padding(0.0f,10.0f,0.0f,0.0f) [ SAssignNew(ParameterOptionsManagerExpandableArea, SExpandableArea) .InitiallyCollapsed(false) .BorderBackgroundColor(FLinearColor(0.6f, 0.6f, 0.6f, 1.0f)) .BorderImage_Lambda([this]() { return GetExpandableAreaBorderImage(*ParameterOptionsManagerExpandableArea); }) .BodyBorderImage(FAppStyle::GetBrush("ToolPanel.GroupBorder")) .BodyBorderBackgroundColor(FLinearColor::White) .HeaderContent() [ SNew(STextBlock) .Margin(FMargin(0.0f, 5.0f)) .Text(LOCTEXT("ParameterOptionsManagerText", "Parameter Option Population Tags")) .Font(FAppStyle::GetFontStyle("DetailsView.CategoryFontStyle")) .ShadowOffset(FVector2D(1.0f, 1.0f)) ] .BodyContent() [ SNew(SVerticalBox) + SVerticalBox::Slot() .AutoHeight() .Padding(5.0f, 10.0f, 0.0f, 0.0f) [ ParametersManager.ToSharedRef() ] + SVerticalBox::Slot() .Padding(5.0f, 10.0f, 0.0f, 0.0f) .AutoHeight() [ ParameterOptionsManager.ToSharedRef() ] ] ] ] ]
185   Если (ScrollBox.IsValid())
187     Вызывает ScrollBox->SetScrollOffset(OldScrollOffset)
190 Иначе
192   Записывает в bNeedsUpdate значение true
194   Операция — ChildSlot [ SNew(SHorizontalBox) + SHorizontalBox::Slot() .Padding(10.0f, 10.0f, 0.0f, 0.0f) [ SNew(STextBlock) .Text(LOCTEXT("Warning Message", "Select a Customizable object for this Population class")) ] ]
```

<a id="sym-276648"></a>

## SCustomizableObjectPopulationClassTagsTool::GenerateChildSlot::__anon90fcc3de0102

Plugins/Experimental/MutablePopulation/Source/CustomizableObjectPopulationEditor/Private/MuCOPE/SCustomizableObjectPopulationClassTagsTool.cpp, строка 95 · function

```
SCustomizableObjectPopulationClassTagsTool::GenerateChildSlot::__anon90fcc3de0102()
```

Лямбда AST · строки 95–95

```
95 Захват лямбды — [this]
95 Возвращает GetExpandableAreaBorderImage(*TagsManagerExpandableArea)
```

<a id="sym-276649"></a>

## SCustomizableObjectPopulationClassTagsTool::GenerateChildSlot::__anon90fcc3de0202

Plugins/Experimental/MutablePopulation/Source/CustomizableObjectPopulationEditor/Private/MuCOPE/SCustomizableObjectPopulationClassTagsTool.cpp, строка 153 · function

```
SCustomizableObjectPopulationClassTagsTool::GenerateChildSlot::__anon90fcc3de0202()
```

Лямбда AST · строки 153–153

```
153 Захват лямбды — [this]
153 Возвращает GetExpandableAreaBorderImage(*ParameterOptionsManagerExpandableArea)
```

<a id="sym-276650"></a>

## SCustomizableObjectPopulationClassTagsTool::GenerateTagsManager

Plugins/Experimental/MutablePopulation/Source/CustomizableObjectPopulationEditor/Private/MuCOPE/SCustomizableObjectPopulationClassTagsTool.cpp, строка 208 · function

```
void SCustomizableObjectPopulationClassTagsTool::GenerateTagsManager()
```

AST · строки 208–243

```
210 Записывает в TagsManager значение SNew(SVerticalBox)
212 Операция — TagsManager->AddSlot() .Padding(5.0f, 10.0f, 0.0f, 0.0f) .AutoHeight() [ SNew(SHorizontalBox) + SHorizontalBox::Slot() .AutoWidth() .Padding(3.0f, 0.0f, 0.0f, 0.0f) [ SAssignNew(SearchBoxWidget, SSearchBox) .HintText(LOCTEXT("HintTextTag","Search/New Tag...")) .OnTextCommitted(this, &SCustomizableObjectPopulationClassTagsTool::OnSearchBoxTextCommitted) .OnTextChanged(this, &SCustomizableObjectPopulationClassTagsTool::OnSearchBoxFilterTextChanged) ] + SHorizontalBox::Slot() .AutoWidth() .Padding(10.0f, 0.0f, 0.0f, 0.0f) [ SNew(SButton) .ToolTipText(FText::FromString("Adds a new tag to the Customizable Object of the Population Class")) .OnClicked(this, &SCustomizableObjectPopulationClassTagsTool::OnAddTagButtonPressed) .ButtonStyle(FAppStyle::Get(), "FlatButton.Success") .ForegroundColor(FLinearColor::White) [ SNew(STextBlock) .Text(LOCTEXT("AddTagText","+ Add Tag")) .TextStyle(FAppStyle::Get(), "ContentBrowser.TopBar.Font") ] ] ]
```

<a id="sym-276651"></a>

## SCustomizableObjectPopulationClassTagsTool::GenerateTagsViewer

Plugins/Experimental/MutablePopulation/Source/CustomizableObjectPopulationEditor/Private/MuCOPE/SCustomizableObjectPopulationClassTagsTool.cpp, строка 246 · function

```
void SCustomizableObjectPopulationClassTagsTool::GenerateTagsViewer()
```

AST · строки 246–315

```
248 Вызывает TagsViewer->ClearChildren()
250 Цикл — for (int32 i = 0; i < PopulationClass->CustomizableObject->GetPrivate()->GetPopulationClassTags().Num(); ++i)
252   Объявляет — FString TagValue = PopulationClass->CustomizableObject->GetPrivate()->GetPopulationClassTags()[i];
254   Если (SearchItem.IsEmpty())
256     Операция — TagsViewer->AddSlot() .AutoHeight() .Padding(0.0f,7.0f,0.0f,0.0f) [ SNew(SHorizontalBox) +SHorizontalBox::Slot() .AutoWidth() .Padding(0.0f,2.0f,5.0f,0.0f) [ SNew(STextBlock) .Text(FText::FromString("- " + TagValue)) ] + SHorizontalBox::Slot() .AutoWidth() [ SNew(SButton) .ToolTipText(FText::FromString("Delete the selected tag in the CommboBox")) .OnClicked(this, &SCustomizableObjectPopulationClassTagsTool::OnRemoveTagButtonPressed,i) .ButtonColorAndOpacity(FSlateColor(FLinearColor(1.0f,0.2f,0.2f))) [ SNew(SImage) .Image(FAppStyle::GetBrush(TEXT("Cross"))) ] ] ]
283   Иначе
285     Если (TagValue.Contains(SearchItem))
287       Операция — TagsViewer->AddSlot() .AutoHeight() .Padding(0.0f, 7.0f, 0.0f, 0.0f) [ SNew(SHorizontalBox) + SHorizontalBox::Slot() .AutoWidth() .Padding(0.0f, 2.0f, 5.0f, 0.0f) [ SNew(STextBlock) .Text(FText::FromString("- "+TagValue)) ] + SHorizontalBox::Slot() .AutoWidth() [ SNew(SButton) .ToolTipText(FText::FromString("Delete the selected tag in the CommboBox")) .OnClicked(this, &SCustomizableObjectPopulationClassTagsTool::OnRemoveTagButtonPressed,i) [ SNew(SImage) .Image(FAppStyle::GetBrush(TEXT("Cross"))) ] ] ]
```

<a id="sym-276652"></a>

## SCustomizableObjectPopulationClassTagsTool::GenerateParameterManager

Plugins/Experimental/MutablePopulation/Source/CustomizableObjectPopulationEditor/Private/MuCOPE/SCustomizableObjectPopulationClassTagsTool.cpp, строка 318 · function

```
void SCustomizableObjectPopulationClassTagsTool::GenerateParameterManager()
```

AST · строки 318–416

```
320 Записывает в ParametersManager значение SNew(SHorizontalBox)
322 Операция — ParametersManager->AddSlot() .AutoWidth() .Padding(5.0f, 5.0f, 0.0f, 0.0f) [ SNew(SHorizontalBox) + SHorizontalBox::Slot() .AutoWidth() .Padding(0.0f, 3.0f, 0.0f, 0.0f) [ SNew(STextBlock) .Text(LOCTEXT("ParameterText","Parameter Selected:")) ] + SHorizontalBox::Slot() .AutoWidth() .Padding(5.0f, 0.0f, 0.0f, 0.0f) [ SAssignNew(ParameterComboBox, STextComboBox) .OptionsSource(&ParameterComboBoxOptions) .OnSelectionChanged(this, &SCustomizableObjectPopulationClassTagsTool::OnParameterComboBoxSelectionChanged) ] //+ SVerticalBox::Slot() //.AutoHeight() //[ // SNew(SHorizontalBox) // +SHorizontalBox::Slot() // .AutoWidth() // [ // SNew(SButton) // .Text(LOCTEXT("AddTagButtonText","Add Tag")) // .OnClicked(this, &SCustomizableObjectPopulationClassTagsTool::OnParameterAddTagButtonPressed) // ] //] ]
359 Вызывает ParameterComboBoxOptions.Empty()
360 Цикл — for (int32 i = 0; i < PopulationClass->CustomizableObject->GetParameterCount(); ++i)
362   Вызывает ParameterComboBoxOptions.Add(MakeShareable(new FString(PopulationClass->CustomizableObject->GetParameterName(i))))
363   Если (LastSelectedParameter == PopulationClass->CustomizableObject->GetParameterName(i))
365     Вызывает ParameterComboBox->SetSelectedItem(ParameterComboBoxOptions.Last())
370 Вызывает ParameterComboBoxOptions.Sort ( [](const TSharedPtr<FString> A, const TSharedPtr<FString> B) { return (*A).Compare(*B) < 0; } )
```

<a id="sym-276653"></a>

## SCustomizableObjectPopulationClassTagsTool::GenerateParameterManager::__anon90fcc3de0302

Plugins/Experimental/MutablePopulation/Source/CustomizableObjectPopulationEditor/Private/MuCOPE/SCustomizableObjectPopulationClassTagsTool.cpp, строка 373 · function

```
SCustomizableObjectPopulationClassTagsTool::GenerateParameterManager::__anon90fcc3de0302(const TSharedPtr<FString> A, const TSharedPtr<FString> B)
```

Лямбда AST · строки 373–375

```
372 Захват лямбды — []
374 Возвращает (*A).Compare(*B) < 0
```

<a id="sym-276654"></a>

## SCustomizableObjectPopulationClassTagsTool::GenerateParameterOptionsManager

Plugins/Experimental/MutablePopulation/Source/CustomizableObjectPopulationEditor/Private/MuCOPE/SCustomizableObjectPopulationClassTagsTool.cpp, строка 419 · function

```
void SCustomizableObjectPopulationClassTagsTool::GenerateParameterOptionsManager()
```

AST · строки 419–538

```
421 Вызывает ParameterOptionsManager.Reset()
422 Записывает в ParameterOptionsManager значение SNew(SVerticalBox)
424 Если (ParameterComboBox->GetSelectedItem().IsValid())
426   Объявляет — FString SelectedParameter = *ParameterComboBox->GetSelectedItem();
428   Операция — ParameterOptionsManager->AddSlot() .AutoHeight() .Padding(5.0f, 5.0f, 0.0f, 0.0f) [ SNew(STextBlock) .Text(LOCTEXT("ParameterOptionsTextTitle", "Parameter Options:")) .Font(FCoreStyle::GetDefaultFontStyle("Regular", 10)) ]
438   Цикл — for (int32 i = 0; i < PopulationClass->CustomizableObject->GetParameterCount(); ++i)
440     Если (SelectedParameter == PopulationClass->CustomizableObject->GetParameterName(i))
442       Если (PopulationClass->CustomizableObject->GetPrivate()->GetEnumParameterNumValues(i) > 0)
444         Цикл — for (int32 j = 0; j < PopulationClass->CustomizableObject->GetPrivate()->GetEnumParameterNumValues(i); ++j)
446           Объявляет — TSharedPtr<SHorizontalBox> VerticalWidget = SNew(SHorizontalBox);
447           Объявляет — FString ParameterOptionName = PopulationClass->CustomizableObject->GetPrivate()->GetIntParameterAvailableOption(i, j);
449           Операция — VerticalWidget->AddSlot() .AutoWidth() [ SNew(SVerticalBox) +SVerticalBox::Slot() .Padding(5.0f, 0.0f, 0.0f, 0.0f) .AutoHeight() [ SNew(STextBlock) .Text(FText::FromString(ParameterOptionName + ":")) ] + SVerticalBox::Slot() .AutoHeight() .Padding(5.0f,0.0f,0.0f,0.0f) [ SNew(SButton) .Text(LOCTEXT("AddTagButtonText", "Add Tag")) .OnClicked(this, &SCustomizableObjectPopulationClassTagsTool::OnParameterOptionAddTagButtonPressed, ParameterOptionName) ] ]
471           Если (PopulationClass->CustomizableObject->GetPrivate()->GetCustomizableObjectParametersTags().Find(SelectedParameter))
473             Если (PopulationClass->CustomizableObject->GetPrivate()->GetCustomizableObjectParametersTags()[SelectedParameter].ParameterOptions.Find(ParameterOptionName))
475               Объявляет — float LineLength = 40.0f;
477               Обновляет LineLength операцией += с 40.0f * (int)((PopulationClass->CustomizableObject->GetPrivate()->GetCustomizableObjectParametersTags()[SelectedParameter].ParameterOptions[ParameterOptionName].Tags.Num() - 1) / 4)
479               Операция — VerticalWidget->AddSlot() .AutoWidth() .Padding(20.0f, 0.0f, 0.0f, 0.0f) [ SNew(SCustomEditorLine) .Horizontal(false) .Length(LineLength) ]
489               Если (PopulationClass->CustomizableObject->GetPrivate()->GetCustomizableObjectParametersTags()[SelectedParameter].ParameterOptions[ParameterOptionName].Tags.Num() == 0)
491                 Вызывает PopulationClass->CustomizableObject->GetPrivate()->GetCustomizableObjectParametersTags()[SelectedParameter].ParameterOptions.Remove(ParameterOptionName)
494                 Если (PopulationClass->CustomizableObject->GetPrivate()->GetCustomizableObjectParametersTags()[SelectedParameter].Tags.Num() == 0 && PopulationClass->CustomizableObject->GetPrivate()->GetCustomizableObjectParametersTags()[SelectedParameter].ParameterOptions.Num() == 0)
497                   Вызывает PopulationClass->CustomizableObject->GetPrivate()->GetCustomizableObjectParametersTags().Remove(SelectedParameter)
500               Иначе
502                 Операция — VerticalWidget->AddSlot() .AutoWidth() .Padding(20.0f, 0.0f, 0.0f, 0.0f) [ SNew(SParameterTagWidget) .PopulationClass(PopulationClass) .TagsList(&PopulationClass->CustomizableObject->GetPrivate()->GetCustomizableObjectParametersTags()[SelectedParameter].ParameterOptions[ParameterOptionName].Tags) .TagsToolPtr(this) ]
515           Операция — ParameterOptionsManager->AddSlot() .AutoHeight() .Padding(5.0f, 10.0f, 0.0f, 30.0f) [ VerticalWidget.ToSharedRef() ]
523       Иначе
525         Операция — ParameterOptionsManager->AddSlot() .AutoHeight() .Padding(5.0f, 10.0f, 0.0f, 0.0f) [ SNew(STextBlock) .Text(FText::FromString(FString::Printf(TEXT("The parameter %s doesn't have any option"),*SelectedParameter))) ]
534       Выходит из ближайшего цикла или switch — break;
```

<a id="sym-276655"></a>

## SCustomizableObjectPopulationClassTagsTool::OnAddTagButtonPressed

Plugins/Experimental/MutablePopulation/Source/CustomizableObjectPopulationEditor/Private/MuCOPE/SCustomizableObjectPopulationClassTagsTool.cpp, строка 541 · function

```
FReply SCustomizableObjectPopulationClassTagsTool::OnAddTagButtonPressed()
```

AST · строки 541–554

```
543 Объявляет — FString NewTag = SearchBoxWidget->GetText().ToString();
545 Если (!NewTag.IsEmpty() && PopulationClass->CustomizableObject->GetPrivate()->GetPopulationClassTags().Find(NewTag) == INDEX_NONE)
547   Вызывает PopulationClass->CustomizableObject->GetPrivate()->GetPopulationClassTags().Add(NewTag)
548   Вызывает PopulationClass->CustomizableObject->MarkPackageDirty()
549   Вызывает SearchItem.Empty()
550   Вызывает GenerateChildSlot()
553 Возвращает FReply::Handled()
```

<a id="sym-276656"></a>

## SCustomizableObjectPopulationClassTagsTool::OnRemoveTagButtonPressed

Plugins/Experimental/MutablePopulation/Source/CustomizableObjectPopulationEditor/Private/MuCOPE/SCustomizableObjectPopulationClassTagsTool.cpp, строка 557 · function

```
FReply SCustomizableObjectPopulationClassTagsTool::OnRemoveTagButtonPressed(int32 Index)
```

AST · строки 557–564

```
559 Вызывает PopulationClass->CustomizableObject->MarkPackageDirty()
560 Вызывает PopulationClass->CustomizableObject->GetPrivate()->GetPopulationClassTags().RemoveAt(Index)
561 Вызывает GenerateChildSlot()
563 Возвращает FReply::Unhandled()
```

<a id="sym-276657"></a>

## SCustomizableObjectPopulationClassTagsTool::OnSearchBoxFilterTextChanged

Plugins/Experimental/MutablePopulation/Source/CustomizableObjectPopulationEditor/Private/MuCOPE/SCustomizableObjectPopulationClassTagsTool.cpp, строка 567 · function

```
void SCustomizableObjectPopulationClassTagsTool::OnSearchBoxFilterTextChanged(const FText & InText)
```

AST · строки 567–571

```
569 Записывает в SearchItem значение InText.ToString()
570 Вызывает GenerateTagsViewer()
```

<a id="sym-276658"></a>

## SCustomizableObjectPopulationClassTagsTool::OnSearchBoxTextCommitted

Plugins/Experimental/MutablePopulation/Source/CustomizableObjectPopulationEditor/Private/MuCOPE/SCustomizableObjectPopulationClassTagsTool.cpp, строка 574 · function

```
void SCustomizableObjectPopulationClassTagsTool::OnSearchBoxTextCommitted(const FText & InText,ETextCommit::Type CommitInfo)
```

AST · строки 574–589

```
576 Если (CommitInfo == ETextCommit::OnEnter)
578   Объявляет — FString NewTag = InText.ToString();
581   Если (!NewTag.IsEmpty() && PopulationClass->CustomizableObject->GetPrivate()->GetPopulationClassTags().Find(NewTag) == INDEX_NONE)
583     Вызывает PopulationClass->CustomizableObject->GetPrivate()->GetPopulationClassTags().Add(InText.ToString())
584     Вызывает PopulationClass->CustomizableObject->MarkPackageDirty()
585     Вызывает SearchItem.Empty()
586     Вызывает GenerateChildSlot()
```

<a id="sym-276659"></a>

## SCustomizableObjectPopulationClassTagsTool::OnParameterComboBoxSelectionChanged

Plugins/Experimental/MutablePopulation/Source/CustomizableObjectPopulationEditor/Private/MuCOPE/SCustomizableObjectPopulationClassTagsTool.cpp, строка 592 · function

```
void SCustomizableObjectPopulationClassTagsTool::OnParameterComboBoxSelectionChanged(TSharedPtr<FString> Selection,ESelectInfo::Type SelectInfo)
```

AST · строки 592–601

```
594 Если (Selection.IsValid() && SelectInfo == ESelectInfo::OnMouseClick)
596   Вызывает ParameterComboBox->SetSelectedItem(Selection)
597   Записывает в LastSelectedParameter значение *Selection
599   Вызывает GenerateChildSlot()
```

<a id="sym-276660"></a>

## SCustomizableObjectPopulationClassTagsTool::OnParameterAddTagButtonPressed

Plugins/Experimental/MutablePopulation/Source/CustomizableObjectPopulationEditor/Private/MuCOPE/SCustomizableObjectPopulationClassTagsTool.cpp, строка 604 · function

```
FReply SCustomizableObjectPopulationClassTagsTool::OnParameterAddTagButtonPressed()
```

AST · строки 604–627

```
606 Если (ParameterComboBox->GetSelectedItem().IsValid())
608   Объявляет — FString SelectedParameter = *ParameterComboBox->GetSelectedItem();
610   Если (PopulationClass->CustomizableObject->GetPrivate()->GetCustomizableObjectParametersTags().Find(SelectedParameter))
612     Вызывает PopulationClass->CustomizableObject->GetPrivate()->GetCustomizableObjectParametersTags()[SelectedParameter].Tags.Add("")
613     Вызывает GenerateChildSlot()
615   Иначе
617     Вызывает PopulationClass->CustomizableObject->GetPrivate()->GetCustomizableObjectParametersTags().Add(SelectedParameter)
618     Вызывает PopulationClass->CustomizableObject->GetPrivate()->GetCustomizableObjectParametersTags()[SelectedParameter].Tags.Add("")
619     Вызывает GenerateChildSlot()
622   Вызывает PopulationClass->MarkPackageDirty()
623   Возвращает FReply::Handled()
626 Возвращает FReply::Unhandled()
```

<a id="sym-276661"></a>

## SCustomizableObjectPopulationClassTagsTool::OnParameterOptionAddTagButtonPressed

Plugins/Experimental/MutablePopulation/Source/CustomizableObjectPopulationEditor/Private/MuCOPE/SCustomizableObjectPopulationClassTagsTool.cpp, строка 630 · function

```
FReply SCustomizableObjectPopulationClassTagsTool::OnParameterOptionAddTagButtonPressed(FString ParameterOptionName)
```

AST · строки 630–659

```
632 Если (ParameterComboBox->GetSelectedItem().IsValid())
634   Объявляет — FString SelectedParameter = *ParameterComboBox->GetSelectedItem();
636   Если (!PopulationClass->CustomizableObject->GetPrivate()->GetCustomizableObjectParametersTags().Find(SelectedParameter))
638     Вызывает PopulationClass->CustomizableObject->GetPrivate()->GetCustomizableObjectParametersTags().Add(SelectedParameter)
641   Если (PopulationClass->CustomizableObject->GetPrivate()->GetCustomizableObjectParametersTags()[SelectedParameter].ParameterOptions.Find(ParameterOptionName))
643     Вызывает PopulationClass->CustomizableObject->GetPrivate()->GetCustomizableObjectParametersTags()[SelectedParameter].ParameterOptions[ParameterOptionName].Tags.Add("")
644     Вызывает GenerateChildSlot()
646   Иначе
648     Вызывает PopulationClass->CustomizableObject->GetPrivate()->GetCustomizableObjectParametersTags()[SelectedParameter].ParameterOptions.Add(ParameterOptionName)
649     Вызывает PopulationClass->CustomizableObject->GetPrivate()->GetCustomizableObjectParametersTags()[SelectedParameter].ParameterOptions[ParameterOptionName].Tags.Add("")
650     Вызывает GenerateChildSlot()
653   Вызывает PopulationClass->CustomizableObject->MarkPackageDirty()
655   Возвращает FReply::Handled()
658 Возвращает FReply::Unhandled()
```

<a id="sym-276662"></a>

## SCustomizableObjectPopulationClassTagsTool::GetExpandableAreaBorderImage

Plugins/Experimental/MutablePopulation/Source/CustomizableObjectPopulationEditor/Private/MuCOPE/SCustomizableObjectPopulationClassTagsTool.cpp, строка 661 · function

```
const FSlateBrush * SCustomizableObjectPopulationClassTagsTool::GetExpandableAreaBorderImage(const SExpandableArea & Area)
```

AST · строки 661–668

```
663 Если (Area.IsTitleHovered())
665   Возвращает Area.IsExpanded() ? FAppStyle::GetBrush("DetailsView.CategoryTop_Hovered") : FAppStyle::GetBrush("DetailsView.CollapsedCategory_Hovered")
667 Возвращает Area.IsExpanded() ? FAppStyle::GetBrush("DetailsView.CategoryTop") : FAppStyle::GetBrush("DetailsView.CollapsedCategory")
```

<a id="sym-276663"></a>

## SParameterTagWidget::Construct

Plugins/Experimental/MutablePopulation/Source/CustomizableObjectPopulationEditor/Private/MuCOPE/SCustomizableObjectPopulationClassTagsTool.cpp, строка 673 · function

```
void SParameterTagWidget::Construct(const FArguments & InArgs)
```

AST · строки 673–710

```
675 Записывает в PopulationClass значение InArgs._PopulationClass
676 Записывает в TagsList значение InArgs._TagsList
677 Записывает в TagsToolPtr значение InArgs._TagsToolPtr
679 Записывает в Rows значение SNew(SVerticalBox)
681 Цикл — for (int32 i = 0; i < TagsList->Num(); i+=4)
683   Объявляет — TSharedPtr< SHorizontalBox> Row = SNew(SHorizontalBox);
685   Цикл — for (int32 j = i; j < i+4 && j < TagsList->Num(); ++j)
687     Операция — Row->AddSlot() .AutoWidth() [ SNew(SSingleTagWidget) .PopulationClass(PopulationClass) .TagIndex(j) .TagsList(TagsList) .TagsToolPtr(TagsToolPtr) ]
698   Операция — Rows->AddSlot() .AutoHeight() .Padding(5.0f,0.0f,0.0f,0.0f) [ Row.ToSharedRef() ]
706 Операция — ChildSlot [ Rows.ToSharedRef() ]
```

<a id="sym-276664"></a>

## SSingleTagWidget::Construct

Plugins/Experimental/MutablePopulation/Source/CustomizableObjectPopulationEditor/Private/MuCOPE/SCustomizableObjectPopulationClassTagsTool.cpp, строка 715 · function

```
void SSingleTagWidget::Construct(const FArguments & InArgs)
```

AST · строки 715–773

```
717 Записывает в PopulationClass значение InArgs._PopulationClass
718 Записывает в TagIndex значение InArgs._TagIndex
719 Записывает в TagsList значение InArgs._TagsList
720 Записывает в TagsToolPtr значение InArgs._TagsToolPtr
722 Операция — ChildSlot .Padding(0.0f,0.0f,10.0f,0.0f) [ SNew(SVerticalBox) + SVerticalBox::Slot() .AutoHeight() [ SNew(STextBlock) .Text(FText::FromString(FString::Printf(TEXT("Tag %d:"), TagIndex))) ] + SVerticalBox::Slot() .AutoHeight() [ SNew(SHorizontalBox) +SHorizontalBox::Slot() .AutoWidth() [ SAssignNew(TagsComboBox, STextComboBox) .OptionsSource(&ComboBoxTagsOptions) .OnSelectionChanged(this, &SSingleTagWidget::OnTagsComboBoxSelectionChanged) ] + SHorizontalBox::Slot() .AutoWidth() [ SNew(SButton) .ToolTipText(FText::FromString("Delete the selected tag in the CommboBox")) .OnClicked(this, &SSingleTagWidget::OnRemoveTagButtonPressed) [ SNew(SImage) .Image(FAppStyle::GetBrush(TEXT("Cross"))) ] ] ] ]
759 Вызывает ComboBoxTagsOptions.Empty()
760 Вызывает ComboBoxTagsOptions.Add(MakeShareable(new FString("None")))
761 Вызывает TagsComboBox->SetSelectedItem(ComboBoxTagsOptions.Last())
763 Цикл — for (int32 i = 0; i < PopulationClass->CustomizableObject->GetPrivate()->GetPopulationClassTags().Num(); ++i)
765   Вызывает ComboBoxTagsOptions.Add(MakeShareable(new FString(PopulationClass->CustomizableObject->GetPrivate()->GetPopulationClassTags()[i])))
767   Если ((*TagsList)[TagIndex] == PopulationClass->CustomizableObject->GetPrivate()->GetPopulationClassTags()[i])
769     Вызывает TagsComboBox->SetSelectedItem(ComboBoxTagsOptions.Last())
```

<a id="sym-276665"></a>

## SSingleTagWidget::OnTagsComboBoxSelectionChanged

Plugins/Experimental/MutablePopulation/Source/CustomizableObjectPopulationEditor/Private/MuCOPE/SCustomizableObjectPopulationClassTagsTool.cpp, строка 776 · function

```
void SSingleTagWidget::OnTagsComboBoxSelectionChanged(TSharedPtr<FString> Selection,ESelectInfo::Type SelectInfo)
```

AST · строки 776–784

```
778 Если (Selection.IsValid() && SelectInfo == ESelectInfo::OnMouseClick)
780   Вызывает TagsComboBox->SetSelectedItem(Selection)
781   Записывает в (*TagsList)[TagIndex] значение *Selection
782   Вызывает PopulationClass->CustomizableObject->MarkPackageDirty()
```

<a id="sym-276666"></a>

## SSingleTagWidget::OnRemoveTagButtonPressed

Plugins/Experimental/MutablePopulation/Source/CustomizableObjectPopulationEditor/Private/MuCOPE/SCustomizableObjectPopulationClassTagsTool.cpp, строка 787 · function

```
FReply SSingleTagWidget::OnRemoveTagButtonPressed()
```

AST · строки 787–794

```
789 Вызывает TagsList->RemoveAt(TagIndex)
790 Вызывает TagsToolPtr->GenerateChildSlot()
791 Вызывает PopulationClass->CustomizableObject->MarkPackageDirty()
793 Возвращает FReply::Handled()
```

<a id="sym-276667"></a>

## SSingleTagWidget::SLATE_BEGIN_ARGS

Plugins/Experimental/MutablePopulation/Source/CustomizableObjectPopulationEditor/Private/MuCOPE/SCustomizableObjectPopulationClassTagsTool.h, строка 26 · function

```
SSingleTagWidget::SLATE_BEGIN_ARGS(SSingleTagWidget)
```

AST · строки 26–26

```
26 Пустое тело функции.
```

<a id="sym-276668"></a>

## SSingleTagWidget::SLATE_ARGUMENT

Plugins/Experimental/MutablePopulation/Source/CustomizableObjectPopulationEditor/Private/MuCOPE/SCustomizableObjectPopulationClassTagsTool.h, строка 27 · prototype

```
SSingleTagWidget::SLATE_ARGUMENT(UCustomizableObjectPopulationClass *,PopulationClass)
```

[Одноимённые определения макроса](macros.md#macro-1803)

<a id="sym-276669"></a>

## SSingleTagWidget::OnTagsComboBoxSelectionChanged

Plugins/Experimental/MutablePopulation/Source/CustomizableObjectPopulationEditor/Private/MuCOPE/SCustomizableObjectPopulationClassTagsTool.h, строка 36 · prototype

```
void SSingleTagWidget::OnTagsComboBoxSelectionChanged(TSharedPtr<FString> Selection,ESelectInfo::Type SelectInfo)
```

[Разбор связанной реализации](symbols-0277.md#sym-276665)

Комментарий исходника

```
Callback for OnSelectionchanged of the tags ComboBox
```

<a id="sym-276670"></a>

## SSingleTagWidget::OnRemoveTagButtonPressed

Plugins/Experimental/MutablePopulation/Source/CustomizableObjectPopulationEditor/Private/MuCOPE/SCustomizableObjectPopulationClassTagsTool.h, строка 39 · prototype

```
FReply SSingleTagWidget::OnRemoveTagButtonPressed()
```

[Разбор связанной реализации](symbols-0277.md#sym-276666)

Комментарий исходника

```
Callback for OnClicked of the remove tag button
```

<a id="sym-276671"></a>

## SParameterTagWidget::SLATE_BEGIN_ARGS

Plugins/Experimental/MutablePopulation/Source/CustomizableObjectPopulationEditor/Private/MuCOPE/SCustomizableObjectPopulationClassTagsTool.h, строка 68 · function

```
SParameterTagWidget::SLATE_BEGIN_ARGS(SParameterTagWidget)
```

AST · строки 68–68

```
68 Пустое тело функции.
```

<a id="sym-276672"></a>

## SParameterTagWidget::SLATE_ARGUMENT

Plugins/Experimental/MutablePopulation/Source/CustomizableObjectPopulationEditor/Private/MuCOPE/SCustomizableObjectPopulationClassTagsTool.h, строка 69 · prototype

```
SParameterTagWidget::SLATE_ARGUMENT(UCustomizableObjectPopulationClass *,PopulationClass)
```

[Одноимённые определения макроса](macros.md#macro-1803)

<a id="sym-276673"></a>

## SCustomizableObjectPopulationClassTagsTool::SLATE_BEGIN_ARGS

Plugins/Experimental/MutablePopulation/Source/CustomizableObjectPopulationEditor/Private/MuCOPE/SCustomizableObjectPopulationClassTagsTool.h, строка 97 · function

```
SCustomizableObjectPopulationClassTagsTool::SLATE_BEGIN_ARGS(SCustomizableObjectPopulationClassTagsTool)
```

AST · строки 97–97

```
97 Пустое тело функции.
```

<a id="sym-276674"></a>

## SCustomizableObjectPopulationClassTagsTool::SLATE_ARGUMENT

Plugins/Experimental/MutablePopulation/Source/CustomizableObjectPopulationEditor/Private/MuCOPE/SCustomizableObjectPopulationClassTagsTool.h, строка 98 · prototype

```
SCustomizableObjectPopulationClassTagsTool::SLATE_ARGUMENT(UCustomizableObjectPopulationClass *,PopulationClass)
```

[Одноимённые определения макроса](macros.md#macro-1803)

<a id="sym-276675"></a>

## SCustomizableObjectPopulationClassTagsTool::Tick

Plugins/Experimental/MutablePopulation/Source/CustomizableObjectPopulationEditor/Private/MuCOPE/SCustomizableObjectPopulationClassTagsTool.h, строка 102 · prototype

```
void SCustomizableObjectPopulationClassTagsTool::Tick(const FGeometry & AllottedGeometry,const double InCurrentTime,const float InDeltaTime)
```

[Разбор связанной реализации](symbols-0277.md#sym-276646)

<a id="sym-276676"></a>

## SCustomizableObjectPopulationClassTagsTool::GenerateTagsManager

Plugins/Experimental/MutablePopulation/Source/CustomizableObjectPopulationEditor/Private/MuCOPE/SCustomizableObjectPopulationClassTagsTool.h, строка 105 · prototype

```
void SCustomizableObjectPopulationClassTagsTool::GenerateTagsManager()
```

[Разбор связанной реализации](symbols-0277.md#sym-276650)

Комментарий исходника

```
Widget Generators
```

<a id="sym-276677"></a>

## SCustomizableObjectPopulationClassTagsTool::GenerateTagsViewer

Plugins/Experimental/MutablePopulation/Source/CustomizableObjectPopulationEditor/Private/MuCOPE/SCustomizableObjectPopulationClassTagsTool.h, строка 106 · prototype

```
void SCustomizableObjectPopulationClassTagsTool::GenerateTagsViewer()
```

[Разбор связанной реализации](symbols-0277.md#sym-276651)

<a id="sym-276678"></a>

## SCustomizableObjectPopulationClassTagsTool::GenerateParameterManager

Plugins/Experimental/MutablePopulation/Source/CustomizableObjectPopulationEditor/Private/MuCOPE/SCustomizableObjectPopulationClassTagsTool.h, строка 107 · prototype

```
void SCustomizableObjectPopulationClassTagsTool::GenerateParameterManager()
```

[Разбор связанной реализации](symbols-0277.md#sym-276652)

<a id="sym-276679"></a>

## SCustomizableObjectPopulationClassTagsTool::GenerateParameterOptionsManager

Plugins/Experimental/MutablePopulation/Source/CustomizableObjectPopulationEditor/Private/MuCOPE/SCustomizableObjectPopulationClassTagsTool.h, строка 108 · prototype

```
void SCustomizableObjectPopulationClassTagsTool::GenerateParameterOptionsManager()
```

[Разбор связанной реализации](symbols-0277.md#sym-276654)

<a id="sym-276680"></a>

## SCustomizableObjectPopulationClassTagsTool::GenerateChildSlot

Plugins/Experimental/MutablePopulation/Source/CustomizableObjectPopulationEditor/Private/MuCOPE/SCustomizableObjectPopulationClassTagsTool.h, строка 109 · prototype

```
void SCustomizableObjectPopulationClassTagsTool::GenerateChildSlot()
```

[Разбор связанной реализации](symbols-0277.md#sym-276647)

<a id="sym-276681"></a>

## SCustomizableObjectPopulationClassTagsTool::OnRemoveTagButtonPressed

Plugins/Experimental/MutablePopulation/Source/CustomizableObjectPopulationEditor/Private/MuCOPE/SCustomizableObjectPopulationClassTagsTool.h, строка 112 · prototype

```
FReply SCustomizableObjectPopulationClassTagsTool::OnRemoveTagButtonPressed(int32 Index)
```

[Разбор связанной реализации](symbols-0277.md#sym-276656)

Комментарий исходника

```
Callback for the OnClicked of the RemoveTag button
```

<a id="sym-276682"></a>

## SCustomizableObjectPopulationClassTagsTool::OnAddTagButtonPressed

Plugins/Experimental/MutablePopulation/Source/CustomizableObjectPopulationEditor/Private/MuCOPE/SCustomizableObjectPopulationClassTagsTool.h, строка 115 · prototype

```
FReply SCustomizableObjectPopulationClassTagsTool::OnAddTagButtonPressed()
```

[Разбор связанной реализации](symbols-0277.md#sym-276655)

Комментарий исходника

```
Callback for the OnClicked of the RemoveTag button
```

<a id="sym-276683"></a>

## SCustomizableObjectPopulationClassTagsTool::OnSearchBoxFilterTextChanged

Plugins/Experimental/MutablePopulation/Source/CustomizableObjectPopulationEditor/Private/MuCOPE/SCustomizableObjectPopulationClassTagsTool.h, строка 118 · prototype

```
void SCustomizableObjectPopulationClassTagsTool::OnSearchBoxFilterTextChanged(const FText & InText)
```

[Разбор связанной реализации](symbols-0277.md#sym-276657)

Комментарий исходника

```
Callback for the OnTextChanged of the Searchbox
```

<a id="sym-276684"></a>

## SCustomizableObjectPopulationClassTagsTool::OnSearchBoxTextCommitted

Plugins/Experimental/MutablePopulation/Source/CustomizableObjectPopulationEditor/Private/MuCOPE/SCustomizableObjectPopulationClassTagsTool.h, строка 121 · prototype

```
void SCustomizableObjectPopulationClassTagsTool::OnSearchBoxTextCommitted(const FText & InText,ETextCommit::Type CommitInfo)
```

[Разбор связанной реализации](symbols-0277.md#sym-276658)

Комментарий исходника

```
Callback for the OnTextCommited of the Searchbox
```

<a id="sym-276685"></a>

## SCustomizableObjectPopulationClassTagsTool::OnParameterComboBoxSelectionChanged

Plugins/Experimental/MutablePopulation/Source/CustomizableObjectPopulationEditor/Private/MuCOPE/SCustomizableObjectPopulationClassTagsTool.h, строка 124 · prototype

```
void SCustomizableObjectPopulationClassTagsTool::OnParameterComboBoxSelectionChanged(TSharedPtr<FString> Selection,ESelectInfo::Type SelectInfo)
```

[Разбор связанной реализации](symbols-0277.md#sym-276659)

Комментарий исходника

```
Callback for the OnSelectionChanged of parameters ComboBox
```

<a id="sym-276686"></a>

## SCustomizableObjectPopulationClassTagsTool::OnParameterAddTagButtonPressed

Plugins/Experimental/MutablePopulation/Source/CustomizableObjectPopulationEditor/Private/MuCOPE/SCustomizableObjectPopulationClassTagsTool.h, строка 127 · prototype

```
FReply SCustomizableObjectPopulationClassTagsTool::OnParameterAddTagButtonPressed()
```

[Разбор связанной реализации](symbols-0277.md#sym-276660)

Комментарий исходника

```
Callback for the OnClicked AddTag button of a parameter
```

<a id="sym-276687"></a>

## SCustomizableObjectPopulationClassTagsTool::OnParameterOptionAddTagButtonPressed

Plugins/Experimental/MutablePopulation/Source/CustomizableObjectPopulationEditor/Private/MuCOPE/SCustomizableObjectPopulationClassTagsTool.h, строка 130 · prototype

```
FReply SCustomizableObjectPopulationClassTagsTool::OnParameterOptionAddTagButtonPressed(FString ParameterOptionName)
```

[Разбор связанной реализации](symbols-0277.md#sym-276661)

Комментарий исходника

```
Callback for the OnClicked AddTag button of a parameter optiion
```

<a id="sym-276688"></a>

## SCustomizableObjectPopulationClassTagsTool::GetExpandableAreaBorderImage

Plugins/Experimental/MutablePopulation/Source/CustomizableObjectPopulationEditor/Private/MuCOPE/SCustomizableObjectPopulationClassTagsTool.h, строка 133 · prototype

```
const FSlateBrush * SCustomizableObjectPopulationClassTagsTool::GetExpandableAreaBorderImage(const SExpandableArea & Area)
```

[Разбор связанной реализации](symbols-0277.md#sym-276662)

Комментарий исходника

```
Returns the image used to render the expandable area title bar with respect to its hover/expand state.
```

<a id="sym-276689"></a>

## SCustomizableObjectPopulationEditorViewport::Construct

Plugins/Experimental/MutablePopulation/Source/CustomizableObjectPopulationEditor/Private/MuCOPE/SCustomizableObjectPopulationEditorViewport.cpp, строка 21 · function

```
void SCustomizableObjectPopulationEditorViewport::Construct(const FArguments & InArgs)
```

AST · строки 21–24

```
23 Вызывает SEditorViewport::Construct(SEditorViewport::FArguments())
```

<a id="sym-276690"></a>

## SCustomizableObjectPopulationEditorViewport::Tick

Plugins/Experimental/MutablePopulation/Source/CustomizableObjectPopulationEditor/Private/MuCOPE/SCustomizableObjectPopulationEditorViewport.cpp, строка 27 · function

```
void SCustomizableObjectPopulationEditorViewport::Tick(const FGeometry & AllottedGeometry,const double InCurrentTime,const float InDeltaTime)
```

Передаёт управление SEditorViewport::Tick с аргументами AllottedGeometry, InCurrentTime, InDeltaTime. Сам вызов записан как отдельная инструкция.

AST · строки 27–30

```
29 Вызывает SEditorViewport::Tick(AllottedGeometry, InCurrentTime, InDeltaTime)
```

<a id="sym-276691"></a>

## SCustomizableObjectPopulationEditorViewport::MakeEditorViewportClient

Plugins/Experimental/MutablePopulation/Source/CustomizableObjectPopulationEditor/Private/MuCOPE/SCustomizableObjectPopulationEditorViewport.cpp, строка 33 · function

```
TSharedRef<FEditorViewportClient> SCustomizableObjectPopulationEditorViewport::MakeEditorViewportClient()
```

AST · строки 33–45

```
35 Записывает в PreviewScene значение MakeShareable(new FAdvancedPreviewScene(FPreviewScene::ConstructionValues()))
37 Записывает в EditorViewportClient значение MakeShareable(new FCustomizableObjectPopulationEditorViewportClient(PreviewScene.ToSharedRef()))
38 Записывает в EditorViewportClient->ViewportType значение LVT_Perspective
39 Записывает в EditorViewportClient->bSetListenerPosition значение false
40 Вызывает EditorViewportClient->SetViewLocation(EditorViewportDefs::DefaultPerspectiveViewLocation)
41 Вызывает EditorViewportClient->SetViewRotation(EditorViewportDefs::DefaultPerspectiveViewRotation)
42 Вызывает EditorViewportClient->SetRealtime(true)
44 Возвращает EditorViewportClient.ToSharedRef()
```

<a id="sym-276692"></a>

## SCustomizableObjectPopulationEditorViewport::SetPreviewComponents

Plugins/Experimental/MutablePopulation/Source/CustomizableObjectPopulationEditor/Private/MuCOPE/SCustomizableObjectPopulationEditorViewport.cpp, строка 48 · function

```
void SCustomizableObjectPopulationEditorViewport::SetPreviewComponents(const TArray<USkeletalMeshComponent * > & SkeletalMeshes,const TArray<UCapsuleComponent * > & ColliderComponents,int32 Columns,int32 Separation)
```

AST · строки 48–92

```
51 Объявляет — int32 Rows = 0;
54 Цикл — for (int32 i = 0; i < PreviewSkeletalMeshes.Num(); ++i)
56   Вызывает PreviewScene->RemoveComponent(PreviewSkeletalMeshes[i])
57   Вызывает PreviewScene->RemoveComponent(PreviewCollisionComponents[i])
60 Вызывает PreviewSkeletalMeshes.Empty()
61 Вызывает PreviewCollisionComponents.Empty()
63 Если (SkeletalMeshes.Num() > 0)
66   Записывает в PreviewSkeletalMeshes значение ObjectPtrWrap(SkeletalMeshes)
67   Записывает в PreviewCollisionComponents значение ColliderComponents
69   Цикл — for (int32 i = 0; i < PreviewSkeletalMeshes.Num(); ++i)
71     Если (SkeletalMeshes[i])
74       Объявляет — FTransform Transform = FTransform::Identity;
75       Вызывает Transform.SetLocation(FVector(i% Columns * Separation , Rows * -Separation, 0.0f))
78       Вызывает PreviewScene->AddComponent(SkeletalMeshes[i], Transform)
79       Вызывает PreviewScene->AddComponent(ColliderComponents[i], Transform)
80       Вызывает PreviewSkeletalMeshes[i]->MarkRenderStateDirty()
82       Если ((i + 1) % Columns == 0)
84         Операция — Rows++
90   Вызывает EditorViewportClient->SetPreviewComponent(SkeletalMeshes, ColliderComponents)
```

<a id="sym-276693"></a>

## SCustomizableObjectPopulationEditorViewport::RefreshViewport

Plugins/Experimental/MutablePopulation/Source/CustomizableObjectPopulationEditor/Private/MuCOPE/SCustomizableObjectPopulationEditorViewport.cpp, строка 95 · function

```
void SCustomizableObjectPopulationEditorViewport::RefreshViewport()
```

AST · строки 95–104

```
98 Цикл — for (int32 i = 0; i < PreviewSkeletalMeshes.Num(); ++i)
100   Вызывает PreviewSkeletalMeshes[i]->MarkRenderStateDirty()
103 Вызывает EditorViewportClient->Invalidate()
```

<a id="sym-276694"></a>

## SCustomizableObjectPopulationEditorViewport::AddReferencedObjects

Plugins/Experimental/MutablePopulation/Source/CustomizableObjectPopulationEditor/Private/MuCOPE/SCustomizableObjectPopulationEditorViewport.cpp, строка 107 · function

```
void SCustomizableObjectPopulationEditorViewport::AddReferencedObjects(FReferenceCollector & Collector)
```

AST · строки 107–113

```
109 Цикл — for (int32 i = 0; i < PreviewSkeletalMeshes.Num(); ++i)
111   Вызывает Collector.AddReferencedObject(PreviewSkeletalMeshes[i])
```

<a id="sym-276695"></a>

## SCustomizableObjectPopulationEditorViewport::PopulateViewportOverlays

Plugins/Experimental/MutablePopulation/Source/CustomizableObjectPopulationEditor/Private/MuCOPE/SCustomizableObjectPopulationEditorViewport.cpp, строка 115 · function

```
void SCustomizableObjectPopulationEditorViewport::PopulateViewportOverlays(TSharedRef<SOverlay> Overlay)
```

AST · строки 115–123

```
117 Операция — Overlay->AddSlot() .VAlign(VAlign_Top) [ SNew(SCustomizableObjectPopulationEditorViewportToolBar,/* TabBodyPtr.Pin(),*/ SharedThis(this)) .Cursor(EMouseCursor::Default) ]
```

<a id="sym-276696"></a>

## SCustomizableObjectPopulationEditorViewport::GetSelectedInstance

Plugins/Experimental/MutablePopulation/Source/CustomizableObjectPopulationEditor/Private/MuCOPE/SCustomizableObjectPopulationEditorViewport.cpp, строка 125 · function

```
int32 SCustomizableObjectPopulationEditorViewport::GetSelectedInstance()
```

AST · строки 125–135

```
127 Если (EditorViewportClient.IsValid())
129   Возвращает EditorViewportClient->GetSelectedInstance()
131 Иначе
133   Возвращает -1
```

<a id="sym-276697"></a>

## SCustomizableObjectPopulationEditorViewport::SLATE_BEGIN_ARGS

Plugins/Experimental/MutablePopulation/Source/CustomizableObjectPopulationEditor/Private/MuCOPE/SCustomizableObjectPopulationEditorViewport.h, строка 21 · function

```
SCustomizableObjectPopulationEditorViewport::SLATE_BEGIN_ARGS(SCustomizableObjectPopulationEditorViewport)
```

AST · строки 21–21

```
21 Пустое тело функции.
```

<a id="sym-276698"></a>

## SCustomizableObjectPopulationEditorViewport::SLATE_END_ARGS

Plugins/Experimental/MutablePopulation/Source/CustomizableObjectPopulationEditor/Private/MuCOPE/SCustomizableObjectPopulationEditorViewport.h, строка 22 · prototype

```
SCustomizableObjectPopulationEditorViewport::SLATE_END_ARGS()
```

[Одноимённые определения макроса](macros.md#macro-1809)

<a id="sym-276699"></a>

## SCustomizableObjectPopulationEditorViewport::Tick

Plugins/Experimental/MutablePopulation/Source/CustomizableObjectPopulationEditor/Private/MuCOPE/SCustomizableObjectPopulationEditorViewport.h, строка 25 · prototype

```
void SCustomizableObjectPopulationEditorViewport::Tick(const FGeometry & AllottedGeometry,const double InCurrentTime,const float InDeltaTime)
```

[Разбор связанной реализации](symbols-0277.md#sym-276690)

<a id="sym-276700"></a>

## SCustomizableObjectPopulationEditorViewport::MakeEditorViewportClient

Plugins/Experimental/MutablePopulation/Source/CustomizableObjectPopulationEditor/Private/MuCOPE/SCustomizableObjectPopulationEditorViewport.h, строка 29 · prototype

```
TSharedRef<FEditorViewportClient> SCustomizableObjectPopulationEditorViewport::MakeEditorViewportClient()
```

[Разбор связанной реализации](symbols-0277.md#sym-276691)

Комментарий исходника

```
SEditorViewport interface
```

<a id="sym-276701"></a>

## SCustomizableObjectPopulationEditorViewport::SetPreviewComponents

Plugins/Experimental/MutablePopulation/Source/CustomizableObjectPopulationEditor/Private/MuCOPE/SCustomizableObjectPopulationEditorViewport.h, строка 31 · prototype

```
void SCustomizableObjectPopulationEditorViewport::SetPreviewComponents(const TArray<USkeletalMeshComponent * > & SkeletalMeshes,const TArray<class UCapsuleComponent * > & ColliderComponents,int32 Columns,int32 Separation)
```

[Разбор связанной реализации](symbols-0277.md#sym-276692)

<a id="sym-276702"></a>

## SCustomizableObjectPopulationEditorViewport::RefreshViewport

Plugins/Experimental/MutablePopulation/Source/CustomizableObjectPopulationEditor/Private/MuCOPE/SCustomizableObjectPopulationEditorViewport.h, строка 36 · prototype

```
void SCustomizableObjectPopulationEditorViewport::RefreshViewport()
```

[Разбор связанной реализации](symbols-0277.md#sym-276693)

<a id="sym-276703"></a>

## SCustomizableObjectPopulationEditorViewport::AddReferencedObjects

Plugins/Experimental/MutablePopulation/Source/CustomizableObjectPopulationEditor/Private/MuCOPE/SCustomizableObjectPopulationEditorViewport.h, строка 38 · prototype

```
void SCustomizableObjectPopulationEditorViewport::AddReferencedObjects(FReferenceCollector & Collector)
```

[Разбор связанной реализации](symbols-0277.md#sym-276694)

<a id="sym-276704"></a>

## SCustomizableObjectPopulationEditorViewport::GetSelectedInstance

Plugins/Experimental/MutablePopulation/Source/CustomizableObjectPopulationEditor/Private/MuCOPE/SCustomizableObjectPopulationEditorViewport.h, строка 41 · prototype

```
int32 SCustomizableObjectPopulationEditorViewport::GetSelectedInstance()
```

[Разбор связанной реализации](symbols-0277.md#sym-276696)

Комментарий исходника

```
Returns the index of the selected instance in the viewport
```

<a id="sym-276705"></a>

## SCustomizableObjectPopulationEditorViewport::GetReferencerName

Plugins/Experimental/MutablePopulation/Source/CustomizableObjectPopulationEditor/Private/MuCOPE/SCustomizableObjectPopulationEditorViewport.h, строка 43 · function

```
FString SCustomizableObjectPopulationEditorViewport::GetReferencerName() const
```

Возвращает результат TEXT с аргументами "SCustomizableObjectPopulationEditorViewport". Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 43–46

```
45 Возвращает TEXT("SCustomizableObjectPopulationEditorViewport")
```

<a id="sym-276706"></a>

## SCustomizableObjectPopulationEditorViewport::PopulateViewportOverlays

Plugins/Experimental/MutablePopulation/Source/CustomizableObjectPopulationEditor/Private/MuCOPE/SCustomizableObjectPopulationEditorViewport.h, строка 62 · prototype

```
void SCustomizableObjectPopulationEditorViewport::PopulateViewportOverlays(TSharedRef<SOverlay> Overlay)
```

[Разбор связанной реализации](symbols-0277.md#sym-276695)

<a id="sym-276707"></a>

## SCustomizableObjectPopulationEditorViewportToolBar::Construct

Plugins/Experimental/MutablePopulation/Source/CustomizableObjectPopulationEditor/Private/MuCOPE/SCustomizableObjectPopulationEditorViewportToolBar.cpp, строка 24 · function

```
void SCustomizableObjectPopulationEditorViewportToolBar::Construct(const FArguments & InArgs,TSharedPtr<class SCustomizableObjectPopulationEditorViewport> InViewport)
```

AST · строки 24–91

```
26 Записывает в Viewport значение InViewport
28 Объявляет — TSharedRef<SCustomizableObjectPopulationEditorViewport> ViewportRef = Viewport.Pin().ToSharedRef();
30 Объявляет — TSharedRef<SHorizontalBox> LeftToolbar = SNew(SHorizontalBox) + SHorizontalBox::Slot() .AutoWidth() .Padding(FMargin(2.0f, 2.0f)) [ SNew(SEditorViewportToolbarMenu) .ParentToolBar(SharedThis(this)) .Cursor(EMouseCursor::Default) .Image("EditorViewportToolBar.MenuDropdown") .AddMetaData<FTagMetaData>(FTagMetaData(TEXT("EditorViewportToolBar.MenuDropdown"))) .OnGetMenuContent(this, &SCustomizableObjectPopulationEditorViewportToolBar::GenerateOptionsMenu) ] // View menu (lit, unlit, etc...) + SHorizontalBox::Slot() .AutoWidth() .Padding(2.0f, 2.0f) [ SNew(SEditorViewportViewMenu, InViewport.ToSharedRef(), SharedThis(this)) ];
52 Объявляет — static const FName DefaultForegroundName("DefaultForeground");
54 Объявляет — FLinearColor ButtonColor1 = FLinearColor(0.1f, 0.1f, 0.1f, 1.0f);
55 Объявляет — FLinearColor ButtonColor2 = FLinearColor(0.2f, 0.2f, 0.2f, 0.75f);
56 Объявляет — FLinearColor TextColor1 = FLinearColor(1.0f, 1.0f, 1.0f, 1.0f);
57 Объявляет — FLinearColor TextColor2 = FLinearColor(0.8f, 0.8f, 0.8f, 0.8f);
58 Объявляет — FSlateFontInfo Info = FAppStyle::GetFontStyle("BoldFont");
59 Обновляет Info.Size операцией += с 26
61 Операция — ChildSlot [ SNew(SVerticalBox) + SVerticalBox::Slot() .VAlign(VAlign_Top) [ SNew(SBorder) .BorderImage(FAppStyle::GetBrush("NoBorder")) //// Color and opacity is changed based on whether or not the mouse cursor is hovering over the toolbar area //.ColorAndOpacity(this, &SViewportToolBar::OnGetColorAndOpacity) .ForegroundColor(FAppStyle::GetSlateColor(DefaultForegroundName)) [ SNew(SVerticalBox) + SVerticalBox::Slot() .AutoHeight() [ SNew(SHorizontalBox) + SHorizontalBox::Slot() .HAlign(HAlign_Left) [ LeftToolbar ] ] ] ] ]
88 Вызывает SViewportToolBar::Construct(SViewportToolBar::FArguments())
```

<a id="sym-276708"></a>

## SCustomizableObjectPopulationEditorViewportToolBar::GenerateViewMenu

Plugins/Experimental/MutablePopulation/Source/CustomizableObjectPopulationEditor/Private/MuCOPE/SCustomizableObjectPopulationEditorViewportToolBar.cpp, строка 93 · function

```
TSharedRef<SWidget> SCustomizableObjectPopulationEditorViewportToolBar::GenerateViewMenu() const
```

AST · строки 93–99

```
95 Объявляет — const bool bInShouldCloseWindowAfterMenuSelection = true;
96 Объявляет — FMenuBuilder ViewMenuBuilder(bInShouldCloseWindowAfterMenuSelection, Viewport.Pin()->GetCommandList());
98 Возвращает ViewMenuBuilder.MakeWidget()
```

<a id="sym-276709"></a>

## SCustomizableObjectPopulationEditorViewportToolBar::GenerateViewportTypeMenu

Plugins/Experimental/MutablePopulation/Source/CustomizableObjectPopulationEditor/Private/MuCOPE/SCustomizableObjectPopulationEditorViewportToolBar.cpp, строка 101 · function

```
TSharedRef<SWidget> SCustomizableObjectPopulationEditorViewportToolBar::GenerateViewportTypeMenu() const
```

AST · строки 101–119

```
103 Объявляет — const bool bInShouldCloseWindowAfterMenuSelection = true;
104 Объявляет — FMenuBuilder CameraMenuBuilder(bInShouldCloseWindowAfterMenuSelection, Viewport.Pin()->GetCommandList());
107 Вызывает CameraMenuBuilder.AddMenuEntry(FEditorViewportCommands::Get().Perspective)
109 Вызывает CameraMenuBuilder.BeginSection("LevelViewportCameraType_Ortho", LOCTEXT("CameraTypeHeader_Ortho", "Orthographic"))
110 Вызывает CameraMenuBuilder.AddMenuEntry(FEditorViewportCommands::Get().Top)
111 Вызывает CameraMenuBuilder.AddMenuEntry(FEditorViewportCommands::Get().Bottom)
112 Вызывает CameraMenuBuilder.AddMenuEntry(FEditorViewportCommands::Get().Left)
113 Вызывает CameraMenuBuilder.AddMenuEntry(FEditorViewportCommands::Get().Right)
114 Вызывает CameraMenuBuilder.AddMenuEntry(FEditorViewportCommands::Get().Front)
115 Вызывает CameraMenuBuilder.AddMenuEntry(FEditorViewportCommands::Get().Back)
116 Вызывает CameraMenuBuilder.EndSection()
118 Возвращает CameraMenuBuilder.MakeWidget()
```

<a id="sym-276710"></a>

## SCustomizableObjectPopulationEditorViewportToolBar::GetFontColor

Plugins/Experimental/MutablePopulation/Source/CustomizableObjectPopulationEditor/Private/MuCOPE/SCustomizableObjectPopulationEditorViewportToolBar.cpp, строка 121 · function

```
FSlateColor SCustomizableObjectPopulationEditorViewportToolBar::GetFontColor() const
```

AST · строки 121–124

```
123 Возвращает FLinearColor::White
```

<a id="sym-276711"></a>

## SCustomizableObjectPopulationEditorViewportToolBar::OnGetFOVValue

Plugins/Experimental/MutablePopulation/Source/CustomizableObjectPopulationEditor/Private/MuCOPE/SCustomizableObjectPopulationEditorViewportToolBar.cpp, строка 126 · function

```
float SCustomizableObjectPopulationEditorViewportToolBar::OnGetFOVValue() const
```

AST · строки 126–129

```
128 Возвращает Viewport.Pin()->GetViewportClient()->ViewFOV
```

<a id="sym-276712"></a>

## SCustomizableObjectPopulationEditorViewportToolBar::OnFOVValueChanged

Plugins/Experimental/MutablePopulation/Source/CustomizableObjectPopulationEditor/Private/MuCOPE/SCustomizableObjectPopulationEditorViewportToolBar.cpp, строка 131 · function

```
void SCustomizableObjectPopulationEditorViewportToolBar::OnFOVValueChanged(float NewValue) const
```

AST · строки 131–136

```
133 Объявляет — TSharedPtr<FEditorViewportClient> ViewportClient = Viewport.Pin()->GetViewportClient();
134 Записывает в ViewportClient->ViewFOV значение NewValue
135 Вызывает ViewportClient->Invalidate()
```

<a id="sym-276713"></a>

## SCustomizableObjectPopulationEditorViewportToolBar::OnMenuClicked

Plugins/Experimental/MutablePopulation/Source/CustomizableObjectPopulationEditor/Private/MuCOPE/SCustomizableObjectPopulationEditorViewportToolBar.cpp, строка 138 · function

```
FReply SCustomizableObjectPopulationEditorViewportToolBar::OnMenuClicked()
```

AST · строки 138–154

```
141 Если (MenuAnchor->ShouldOpenDueToClick())
143   Вызывает MenuAnchor->SetIsOpen(true)
144   Вызывает this->SetOpenMenu(MenuAnchor)
146 Иначе
148   Вызывает MenuAnchor->SetIsOpen(false)
149   Объявляет — TSharedPtr<SMenuAnchor> NullAnchor;
150   Вызывает this->SetOpenMenu(MenuAnchor)
153 Возвращает FReply::Handled()
```

<a id="sym-276714"></a>

## SCustomizableObjectPopulationEditorViewportToolBar::GenerateOptionsMenu

Plugins/Experimental/MutablePopulation/Source/CustomizableObjectPopulationEditor/Private/MuCOPE/SCustomizableObjectPopulationEditorViewportToolBar.cpp, строка 156 · function

```
TSharedRef<SWidget> SCustomizableObjectPopulationEditorViewportToolBar::GenerateOptionsMenu() const
```

AST · строки 156–180

```
159 Объявляет — FLevelEditorModule& LevelEditorModule = FModuleManager::GetModuleChecked<FLevelEditorModule>(TEXT("LevelEditor"));
160 Объявляет — TArray<FLevelEditorModule::FLevelEditorMenuExtender> MenuExtenderDelegates = LevelEditorModule.GetAllLevelViewportOptionsMenuExtenders();
162 Объявляет — TArray<TSharedPtr<FExtender>> Extenders;
163 Цикл — for (int32 i = 0; i < MenuExtenderDelegates.Num(); ++i)
165   Если (MenuExtenderDelegates[i].IsBound())
167     Вызывает Extenders.Add(MenuExtenderDelegates[i].Execute(Viewport.Pin()->GetCommandList().ToSharedRef()))
170 Объявляет — TSharedPtr<FExtender> MenuExtender = FExtender::Combine(Extenders);
172 Объявляет — const bool bIsPerspective = Viewport.Pin()->GetViewportClient()->IsPerspective();
173 Объявляет — const bool bInShouldCloseWindowAfterMenuSelection = true;
174 Объявляет — FMenuBuilder OptionsMenuBuilder(bInShouldCloseWindowAfterMenuSelection, Viewport.Pin()->GetCommandList(), MenuExtender);
176 Вызывает OptionsMenuBuilder.AddWidget(GenerateFOVMenu(), LOCTEXT("FOVAngle", "Field of View (H)"))
179 Возвращает OptionsMenuBuilder.MakeWidget()
```

<a id="sym-276715"></a>

## SCustomizableObjectPopulationEditorViewportToolBar::GenerateFOVMenu

Plugins/Experimental/MutablePopulation/Source/CustomizableObjectPopulationEditor/Private/MuCOPE/SCustomizableObjectPopulationEditorViewportToolBar.cpp, строка 182 · function

```
TSharedRef<SWidget> SCustomizableObjectPopulationEditorViewportToolBar::GenerateFOVMenu() const
```

AST · строки 182–203

```
184 Объявляет — const float FOVMin = 5.f;
185 Объявляет — const float FOVMax = 170.f;
187 Возвращает SNew(SBox) .HAlign(HAlign_Right) [ SNew(SBox) .Padding(FMargin(4.0f, 0.0f, 0.0f, 0.0f)) .WidthOverride(100.0f) [ SNew(SSpinBox<float>) .Font(FAppStyle::GetFontStyle(TEXT("MenuItem.Font"))) .MinValue(FOVMin) .MaxValue(FOVMax) .Value(this, &SCustomizableObjectPopulationEditorViewportToolBar::OnGetFOVValue) .OnValueChanged(this, &SCustomizableObjectPopulationEditorViewportToolBar::OnFOVValueChanged) ] ]
```

<a id="sym-276716"></a>

## SCustomizableObjectPopulationEditorViewportToolBar::SLATE_BEGIN_ARGS

Plugins/Experimental/MutablePopulation/Source/CustomizableObjectPopulationEditor/Private/MuCOPE/SCustomizableObjectPopulationEditorViewportToolBar.h, строка 19 · function

```
SCustomizableObjectPopulationEditorViewportToolBar::SLATE_BEGIN_ARGS(SCustomizableObjectPopulationEditorViewportToolBar)
```

AST · строки 19–19

```
19 Пустое тело функции.
```

<a id="sym-276717"></a>

## SCustomizableObjectPopulationEditorViewportToolBar::SLATE_END_ARGS

Plugins/Experimental/MutablePopulation/Source/CustomizableObjectPopulationEditor/Private/MuCOPE/SCustomizableObjectPopulationEditorViewportToolBar.h, строка 20 · prototype

```
SCustomizableObjectPopulationEditorViewportToolBar::SLATE_END_ARGS()
```

[Одноимённые определения макроса](macros.md#macro-1809)

<a id="sym-276718"></a>

## SCustomizableObjectPopulationEditorViewportToolBar::GenerateViewMenu

Plugins/Experimental/MutablePopulation/Source/CustomizableObjectPopulationEditor/Private/MuCOPE/SCustomizableObjectPopulationEditorViewportToolBar.h, строка 30 · prototype

```
TSharedRef<SWidget> SCustomizableObjectPopulationEditorViewportToolBar::GenerateViewMenu() const
```

[Разбор связанной реализации](symbols-0277.md#sym-276708)

Комментарий исходника

```
Generates the toolbar view menu content

@return The widget containing the view menu content
```

<a id="sym-276719"></a>

## SCustomizableObjectPopulationEditorViewportToolBar::GenerateViewportTypeMenu

Plugins/Experimental/MutablePopulation/Source/CustomizableObjectPopulationEditor/Private/MuCOPE/SCustomizableObjectPopulationEditorViewportToolBar.h, строка 37 · prototype

```
TSharedRef<SWidget> SCustomizableObjectPopulationEditorViewportToolBar::GenerateViewportTypeMenu() const
```

[Разбор связанной реализации](symbols-0277.md#sym-276709)

Комментарий исходника

```
Generates the toolbar viewport type menu content

@return The widget containing the viewport type menu content
```

<a id="sym-276720"></a>

## SCustomizableObjectPopulationEditorViewportToolBar::GetFontColor

Plugins/Experimental/MutablePopulation/Source/CustomizableObjectPopulationEditor/Private/MuCOPE/SCustomizableObjectPopulationEditorViewportToolBar.h, строка 42 · prototype

```
FSlateColor SCustomizableObjectPopulationEditorViewportToolBar::GetFontColor() const
```

[Разбор связанной реализации](symbols-0277.md#sym-276710)

Комментарий исходника

```
Generate color of the text on the top
```

<a id="sym-276721"></a>

## SCustomizableObjectPopulationEditorViewportToolBar::OnGetFOVValue

Plugins/Experimental/MutablePopulation/Source/CustomizableObjectPopulationEditor/Private/MuCOPE/SCustomizableObjectPopulationEditorViewportToolBar.h, строка 45 · prototype

```
float SCustomizableObjectPopulationEditorViewportToolBar::OnGetFOVValue() const
```

[Разбор связанной реализации](symbols-0277.md#sym-276711)

Комментарий исходника

```
Called by the FOV slider in the perspective viewport to get the FOV value
```

<a id="sym-276722"></a>

## SCustomizableObjectPopulationEditorViewportToolBar::OnFOVValueChanged

Plugins/Experimental/MutablePopulation/Source/CustomizableObjectPopulationEditor/Private/MuCOPE/SCustomizableObjectPopulationEditorViewportToolBar.h, строка 47 · prototype

```
void SCustomizableObjectPopulationEditorViewportToolBar::OnFOVValueChanged(float NewValue) const
```

[Разбор связанной реализации](symbols-0277.md#sym-276712)

Комментарий исходника

```
Called when the FOV slider is adjusted in the perspective viewport
```

<a id="sym-276723"></a>

## SCustomizableObjectPopulationEditorViewportToolBar::OnFOVValueCommitted

Plugins/Experimental/MutablePopulation/Source/CustomizableObjectPopulationEditor/Private/MuCOPE/SCustomizableObjectPopulationEditorViewportToolBar.h, строка 49 · function

```
void SCustomizableObjectPopulationEditorViewportToolBar::OnFOVValueCommitted(float NewValue,ETextCommit::Type CommitInfo)
```

AST · строки 49–49

```
49 Пустое тело функции.
```

<a id="sym-276724"></a>

## SCustomizableObjectPopulationEditorViewportToolBar::OnMenuClicked

Plugins/Experimental/MutablePopulation/Source/CustomizableObjectPopulationEditor/Private/MuCOPE/SCustomizableObjectPopulationEditorViewportToolBar.h, строка 52 · prototype

```
FReply SCustomizableObjectPopulationEditorViewportToolBar::OnMenuClicked()
```

[Разбор связанной реализации](symbols-0277.md#sym-276713)

Комментарий исходника

```
Callback for drop-down menu with FOV and high resolution screenshot options currently
```

<a id="sym-276725"></a>

## SCustomizableObjectPopulationEditorViewportToolBar::GenerateOptionsMenu

Plugins/Experimental/MutablePopulation/Source/CustomizableObjectPopulationEditor/Private/MuCOPE/SCustomizableObjectPopulationEditorViewportToolBar.h, строка 55 · prototype

```
TSharedRef<SWidget> SCustomizableObjectPopulationEditorViewportToolBar::GenerateOptionsMenu() const
```

[Разбор связанной реализации](symbols-0277.md#sym-276714)

Комментарий исходника

```
Generates drop-down menu with FOV and high resolution screenshot options currently
```

<a id="sym-276726"></a>

## SCustomizableObjectPopulationEditorViewportToolBar::GenerateFOVMenu

Plugins/Experimental/MutablePopulation/Source/CustomizableObjectPopulationEditor/Private/MuCOPE/SCustomizableObjectPopulationEditorViewportToolBar.h, строка 58 · prototype

```
TSharedRef<SWidget> SCustomizableObjectPopulationEditorViewportToolBar::GenerateFOVMenu() const
```

[Разбор связанной реализации](symbols-0277.md#sym-276715)

Комментарий исходника

```
Generates widgets for viewport camera FOV control
```

<a id="sym-276727"></a>

## FCustomizableObjectPopulationClassEditorCommands::FCustomizableObjectPopulationClassEditorCommands

Plugins/Experimental/MutablePopulation/Source/CustomizableObjectPopulationEditor/Public/MuCOPE/CustomizableObjectPopulationClassEditorActions.h, строка 13 · prototype

```
FCustomizableObjectPopulationClassEditorCommands::FCustomizableObjectPopulationClassEditorCommands()
```

[Разбор связанной реализации](symbols-0277.md#sym-276490)

<a id="sym-276728"></a>

## FCustomizableObjectPopulationClassEditorCommands::RegisterCommands

Plugins/Experimental/MutablePopulation/Source/CustomizableObjectPopulationEditor/Public/MuCOPE/CustomizableObjectPopulationClassEditorActions.h, строка 27 · prototype

```
void FCustomizableObjectPopulationClassEditorCommands::RegisterCommands()
```

[Разбор связанной реализации](symbols-0277.md#sym-276491)

Комментарий исходника

```
Initialize commands
```

<a id="sym-276729"></a>

## UCustomizableObjectPopulationClassFactory::UCustomizableObjectPopulationClassFactory

Plugins/Experimental/MutablePopulation/Source/CustomizableObjectPopulationEditor/Public/MuCOPE/CustomizableObjectPopulationClassFactory.h, строка 19 · prototype

```
UCustomizableObjectPopulationClassFactory::UCustomizableObjectPopulationClassFactory()
```

[Разбор связанной реализации](symbols-0277.md#sym-276492)

<a id="sym-276730"></a>

## UCustomizableObjectPopulationClassFactory::FactoryCreateNew

Plugins/Experimental/MutablePopulation/Source/CustomizableObjectPopulationEditor/Public/MuCOPE/CustomizableObjectPopulationClassFactory.h, строка 22 · prototype

```
UObject * UCustomizableObjectPopulationClassFactory::FactoryCreateNew(UClass * Class,UObject * InParent,FName Name,EObjectFlags Flags,UObject * Context,FFeedbackContext * Warn)
```

[Разбор связанной реализации](symbols-0277.md#sym-276493)

Комментарий исходника

```
Begin UFactory Interface
```

<a id="sym-276731"></a>

## UCustomizableObjectPopulationClassFactory::ShouldShowInNewMenu

Plugins/Experimental/MutablePopulation/Source/CustomizableObjectPopulationEditor/Public/MuCOPE/CustomizableObjectPopulationClassFactory.h, строка 23 · prototype

```
bool UCustomizableObjectPopulationClassFactory::ShouldShowInNewMenu() const
```

[Разбор связанной реализации](symbols-0277.md#sym-276494)

<a id="sym-276732"></a>

## FCustomizableObjectPopulationEditorCommands::FCustomizableObjectPopulationEditorCommands

Plugins/Experimental/MutablePopulation/Source/CustomizableObjectPopulationEditor/Public/MuCOPE/CustomizableObjectPopulationEditorActions.h, строка 13 · prototype

```
FCustomizableObjectPopulationEditorCommands::FCustomizableObjectPopulationEditorCommands()
```

[Разбор связанной реализации](symbols-0277.md#sym-276580)

<a id="sym-276733"></a>

## FCustomizableObjectPopulationEditorCommands::RegisterCommands

Plugins/Experimental/MutablePopulation/Source/CustomizableObjectPopulationEditor/Public/MuCOPE/CustomizableObjectPopulationEditorActions.h, строка 24 · prototype

```
void FCustomizableObjectPopulationEditorCommands::RegisterCommands()
```

[Разбор связанной реализации](symbols-0277.md#sym-276581)

Комментарий исходника

```
Initialize commands
```

<a id="sym-276734"></a>

## ICustomizableObjectPopulationEditorModule::Get

Plugins/Experimental/MutablePopulation/Source/CustomizableObjectPopulationEditor/Public/MuCOPE/CustomizableObjectPopulationEditorModule.h, строка 27 · function

```
ICustomizableObjectPopulationEditorModule & ICustomizableObjectPopulationEditorModule::Get()
```

Границы Ctags · строки 27–30

```
29 Возвращает FModuleManager::LoadModuleChecked< ICustomizableObjectPopulationEditorModule >("CustomizableObjectPopulationEditor")
```

<a id="sym-276735"></a>

## ICustomizableObjectPopulationEditorModule::CreateCustomizableObjectPopulationEditor

Plugins/Experimental/MutablePopulation/Source/CustomizableObjectPopulationEditor/Public/MuCOPE/CustomizableObjectPopulationEditorModule.h, строка 35 · prototype

```
TSharedRef<ICustomizableObjectPopulationEditor> ICustomizableObjectPopulationEditorModule::CreateCustomizableObjectPopulationEditor(const EToolkitMode::Type Mode,const TSharedPtr<IToolkitHost> & InitToolkitHost,UCustomizableObjectPopulation * CustomizablePopulation)
```

Явное объявление · строки 35–35

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-276736"></a>

## ICustomizableObjectPopulationEditorModule::CreateCustomizableObjectPopulationClassEditor

Plugins/Experimental/MutablePopulation/Source/CustomizableObjectPopulationEditor/Public/MuCOPE/CustomizableObjectPopulationEditorModule.h, строка 36 · prototype

```
TSharedRef<ICustomizableObjectPopulationClassEditor> ICustomizableObjectPopulationEditorModule::CreateCustomizableObjectPopulationClassEditor(const EToolkitMode::Type Mode,const TSharedPtr<IToolkitHost> & InitToolkitHost,UCustomizableObjectPopulationClass * CustomizablePopulationClass)
```

Явное объявление · строки 36–36

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-276737"></a>

## ICustomizableObjectPopulationEditorModule::GetCustomizableObjectPopulationEditorToolBarExtensibilityManager

Plugins/Experimental/MutablePopulation/Source/CustomizableObjectPopulationEditor/Public/MuCOPE/CustomizableObjectPopulationEditorModule.h, строка 37 · function

```
TSharedPtr<class FExtensibilityManager> ICustomizableObjectPopulationEditorModule::GetCustomizableObjectPopulationEditorToolBarExtensibilityManager()
```

Возвращает пустой указатель при каждом вызове этой реализации.

AST · строки 37–37

```
37 Возвращает nullptr
```

<a id="sym-276738"></a>

## UCustomizableObjectPopulationFactory::UCustomizableObjectPopulationFactory

Plugins/Experimental/MutablePopulation/Source/CustomizableObjectPopulationEditor/Public/MuCOPE/CustomizableObjectPopulationFactory.h, строка 19 · prototype

```
UCustomizableObjectPopulationFactory::UCustomizableObjectPopulationFactory()
```

[Разбор связанной реализации](symbols-0277.md#sym-276621)

<a id="sym-276739"></a>

## UCustomizableObjectPopulationFactory::FactoryCreateNew

Plugins/Experimental/MutablePopulation/Source/CustomizableObjectPopulationEditor/Public/MuCOPE/CustomizableObjectPopulationFactory.h, строка 22 · prototype

```
UObject * UCustomizableObjectPopulationFactory::FactoryCreateNew(UClass * Class,UObject * InParent,FName Name,EObjectFlags Flags,UObject * Context,FFeedbackContext * Warn)
```

[Разбор связанной реализации](symbols-0277.md#sym-276622)

Комментарий исходника

```
Begin UFactory Interface
```

<a id="sym-276740"></a>

## UCustomizableObjectPopulationFactory::ShouldShowInNewMenu

Plugins/Experimental/MutablePopulation/Source/CustomizableObjectPopulationEditor/Public/MuCOPE/CustomizableObjectPopulationFactory.h, строка 23 · prototype

```
bool UCustomizableObjectPopulationFactory::ShouldShowInNewMenu() const
```

[Разбор связанной реализации](symbols-0277.md#sym-276623)

<a id="sym-276741"></a>

## ICustomizableObjectPopulationClassEditor::GetCustomAsset

Plugins/Experimental/MutablePopulation/Source/CustomizableObjectPopulationEditor/Public/MuCOPE/ICustomizableObjectPopulationClassEditor.h, строка 16 · prototype

```
UCustomizableObjectPopulationClass * ICustomizableObjectPopulationClassEditor::GetCustomAsset()
```

Явное объявление · строки 16–16

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-276742"></a>

## ICustomizableObjectPopulationClassEditor::SetCustomAsset

Plugins/Experimental/MutablePopulation/Source/CustomizableObjectPopulationEditor/Public/MuCOPE/ICustomizableObjectPopulationClassEditor.h, строка 19 · function

```
void ICustomizableObjectPopulationClassEditor::SetCustomAsset(UCustomizableObjectPopulationClass * InCustomAsset)
```

Границы Ctags · строки 19–19

```
19 Пустое тело функции.
```

<a id="sym-276743"></a>

## ICustomizableObjectPopulationEditor::GetCustomAsset

Plugins/Experimental/MutablePopulation/Source/CustomizableObjectPopulationEditor/Public/MuCOPE/ICustomizableObjectPopulationEditor.h, строка 16 · prototype

```
UCustomizableObjectPopulation * ICustomizableObjectPopulationEditor::GetCustomAsset()
```

Явное объявление · строки 16–16

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-276744"></a>

## ICustomizableObjectPopulationEditor::SetCustomAsset

Plugins/Experimental/MutablePopulation/Source/CustomizableObjectPopulationEditor/Public/MuCOPE/ICustomizableObjectPopulationEditor.h, строка 19 · function

```
void ICustomizableObjectPopulationEditor::SetCustomAsset(UCustomizableObjectPopulation * InCustomAsset)
```

Границы Ctags · строки 19–19

```
19 Пустое тело функции.
```

<a id="sym-276745"></a>

## Length2

Plugins/Experimental/NFORDenoise/Shaders/NFORDenoise.usf, строка 174 · function

```
float Length2(TPixelValue Value)
```

AST · строки 174–183

```
176 Ветка препроцессора — #if SOURCE_CHANNEL_COUNT == 1
177   Возвращает Value * Value
178   Ветка препроцессора — #elif SOURCE_CHANNEL_COUNT == 4
179     Возвращает length2(Value.rgb)
180     Ветка препроцессора — #else
181       Возвращает length2(Value)
```

<a id="sym-276746"></a>

## GetImageValue

Plugins/Experimental/NFORDenoise/Shaders/NFORDenoise.usf, строка 185 · function

```
TPixelValue GetImageValue(int2 P,Texture2D<TPixelValue> inImage)
```

AST · строки 185–188

```
187 Возвращает inImage.Load(int3(P, 0))
```

<a id="sym-276747"></a>

## GetMirroredPosition

Plugins/Experimental/NFORDenoise/Shaders/NFORDenoise.usf, строка 190 · function

```
int2 GetMirroredPosition(int2 P,int2 inTextureSize)
```

AST · строки 190–195

```
192 Объявляет — int2 TextureSizeMax = inTextureSize - 1;
193 Записывает в P значение abs(TextureSizeMax - abs(P - TextureSizeMax))
194 Возвращает P
```

<a id="sym-276748"></a>

## LoadSource

Plugins/Experimental/NFORDenoise/Shaders/NFORDenoise.usf, строка 208 · function

```
float4 LoadSource(uint2 Position)
```

AST · строки 208–222

```
210 Объявляет — float4 SourceValue = 0;
212 Ветка препроцессора — #if SOURCE_CHANNEL_COUNT == 1
213   Записывает в SourceValue.x значение Source.Load(uint3(Position, 0))
214   Ветка препроцессора — #elif SOURCE_CHANNEL_COUNT == 2
215     Записывает в SourceValue.xy значение Source.Load(uint3(Position, 0))
216     Ветка препроцессора — #elif SOURCE_CHANNEL_COUNT == 3
217       Записывает в SourceValue.xyz значение Source.Load(uint3(Position, 0))
218       Ветка препроцессора — #elif SOURCE_CHANNEL_COUNT == 4
219         Записывает в SourceValue значение Source.Load(uint3(Position, 0))
221 Возвращает SourceValue
```

<a id="sym-276749"></a>

## GetImageVariance

Plugins/Experimental/NFORDenoise/Shaders/NFORDenoise.usf, строка 308 · function

```
float GetImageVariance(int2 P,Texture2D inVariance,int inVarianceChannelOffset)
```

AST · строки 308–325

```
310 Объявляет — float Var = 0;
311 Ветка препроцессора — #if (IMAGE_VARIANCE_TYPE == IMAGE_VARIANCE_NORMAL) | (IMAGE_VARIANCE_TYPE == IMAGE_VARIANCE_GREYSCALE)
313   Объявляет — float Std = inVariance.Load(int3(P, 0))[inVarianceChannelOffset];
314   Записывает в Var значение Pow2(Std)
315   Ветка препроцессора — #elif IMAGE_VARIANCE_TYPE == IMAGE_VARIANCE_COLORED
318     Объявляет — const float3 Constants = float3(0.09, 0.3481, 0.0121);
319     Объявляет — float3 StdRGB = inVariance.Load(int3(P, 0)).rgb;
320     Записывает в Var значение dot(Pow2(StdRGB), Constants)
321     Ветка препроцессора — #else
322       Операция — #error IMAGE_VARIANCE_TYPE not supported
324 Возвращает Var
```

<a id="sym-276750"></a>

## GetImageContext

Plugins/Experimental/NFORDenoise/Shaders/NFORDenoise.usf, строка 444 · function

```
FImageContext GetImageContext(int2 Position,Texture2D<TPixelValue> inImage,Texture2D inVariance,float VarianceScale=1.0f)
```

AST · строки 444–455

```
446 Объявляет — FImageContext ImageContext = (FImageContext)0;
449 Записывает в Position значение GetMirroredPosition(Position, TextureSize)
451 Записывает в ImageContext.Value значение GetImageValue(Position, inImage)
452 Записывает в ImageContext.Variance значение GetImageVariance(Position, inVariance, VarianceChannelOffset) * VarianceScale
454 Возвращает ImageContext
```

<a id="sym-276751"></a>

## GetSquaredDistance

Plugins/Experimental/NFORDenoise/Shaders/NFORDenoise.usf, строка 458 · function

```
float GetSquaredDistance(TPixelValue Cp,float VarP,TPixelValue Cq,float VarQ)
```

AST · строки 458–468

```
460 Объявляет — const float Epsilon = 1e-8f;
462 Объявляет — float dpq = (Length2(Cp - Cq) - (VarP + min(VarP, VarQ))) / (Epsilon + Pow2(Bandwidth) * (VarP + VarQ));
464 Объявляет — const float MaxDistance = 10000;
465 Записывает в dpq значение min(dpq, MaxDistance)
467 Возвращает dpq
```

<a id="sym-276752"></a>

## GetSymmetricSquaredDistance

Plugins/Experimental/NFORDenoise/Shaders/NFORDenoise.usf, строка 471 · function

```
float2 GetSymmetricSquaredDistance(TPixelValue Cp,float VarP,TPixelValue Cq,float VarQ)
```

AST · строки 471–484

```
473 Объявляет — const float Epsilon = 1e-8f;
475 Объявляет — float VarPQMin = min(VarP, VarQ);
476 Объявляет — float2 VarPQ = float2((VarP + VarPQMin), (VarQ + VarPQMin));
478 Объявляет — float2 dpq = (Length2(Cp - Cq) - VarPQ) / (Epsilon + Pow2(Bandwidth) * (VarP + VarQ));
480 Объявляет — const float MaxDistance = 10000;
481 Записывает в dpq значение min(dpq, MaxDistance)
483 Возвращает dpq
```

<a id="sym-276753"></a>

## GetSquaredDistance

Plugins/Experimental/NFORDenoise/Shaders/NFORDenoise.usf, строка 486 · function

```
float GetSquaredDistance(FImageContext PCtx,FImageContext QCtx)
```

Возвращает результат GetSquaredDistance с аргументами PCtx.Value, PCtx.Variance, QCtx.Value, QCtx.Variance. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 486–489

```
488 Возвращает GetSquaredDistance(PCtx.Value, PCtx.Variance, QCtx.Value, QCtx.Variance)
```

<a id="sym-276754"></a>

## GetSquaredDistance

Plugins/Experimental/NFORDenoise/Shaders/NFORDenoise.usf, строка 491 · function

```
float GetSquaredDistance(int2 P,int2 Q,float VarianceScale=1.0f)
```

AST · строки 491–497

```
493 Объявляет — FImageContext PCtx = GetImageContext(P, Image, Variance, VarianceScale);
494 Объявляет — FImageContext QCtx = GetImageContext(Q, TargetImage, TargetVariance, VarianceScale);
495 Объявляет — float dpq = GetSquaredDistance(PCtx, QCtx);
496 Возвращает dpq
```

<a id="sym-276755"></a>

## GetSymmetricSquaredDistance

Plugins/Experimental/NFORDenoise/Shaders/NFORDenoise.usf, строка 499 · function

```
float2 GetSymmetricSquaredDistance(FImageContext PCtx,FImageContext QCtx)
```

Возвращает результат GetSymmetricSquaredDistance с аргументами PCtx.Value, PCtx.Variance, QCtx.Value, QCtx.Variance. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 499–502

```
501 Возвращает GetSymmetricSquaredDistance(PCtx.Value, PCtx.Variance, QCtx.Value, QCtx.Variance)
```

<a id="sym-276756"></a>

## GetSymmetricSquaredDistance

Plugins/Experimental/NFORDenoise/Shaders/NFORDenoise.usf, строка 504 · function

```
float2 GetSymmetricSquaredDistance(int2 P,int2 Q,float VarianceScale=1.0f)
```

AST · строки 504–510

```
506 Объявляет — FImageContext PCtx = GetImageContext(P, Image, Variance, VarianceScale);
507 Объявляет — FImageContext QCtx = GetImageContext(Q, TargetImage, TargetVariance, VarianceScale);
508 Объявляет — float2 dpq = GetSymmetricSquaredDistance(PCtx, QCtx);
509 Возвращает dpq
```

<a id="sym-276757"></a>

## GetPatchSquaredDistance

Plugins/Experimental/NFORDenoise/Shaders/NFORDenoise.usf, строка 512 · function

```
float GetPatchSquaredDistance(int2 P,int2 Q)
```

AST · строки 512–531

```
514 Объявляет — const float VarianceScale = 1.0f;
517 Объявляет — float Sum = 0;
518 Цикл — for (int y = -PatchSize; y <= PatchSize; ++y)
520   Цикл — for (int x = -PatchSize; x <= PatchSize; ++x)
522     Объявляет — int2 Pij = P + int2(x, y);
523     Объявляет — int2 Qij = Q + int2(x, y);
524     Обновляет Sum операцией += с GetSquaredDistance(Pij, Qij, VarianceScale)
529 Объявляет — float PathSquareDistance = max(0, Sum / Pow2(2 * PatchSize + 1));
530 Возвращает PathSquareDistance
```

<a id="sym-276758"></a>

## GetNonLocalMeanWeight

Plugins/Experimental/NFORDenoise/Shaders/NFORDenoise.usf, строка 533 · function

```
TAtlasValueType GetNonLocalMeanWeight(int2 P,int2 Q,TAtlasValueType PatchPQSqaureDistance)
```

AST · строки 533–550

```
535 Объявляет — TAtlasValueType NonLocalMeanWeight = (TAtlasValueType)0;
536 Ветка препроцессора — #if NONLOCALMEAN_WEIGHT_TYPE == NONLOCALMEAN_PATCHONLY
537   Записывает в NonLocalMeanWeight значение FastExp(-PatchPQSqaureDistance)
538   Ветка препроцессора — #elif NONLOCALMEAN_WEIGHT_TYPE == NONLOCALMEAN_DISTACNE_PATCH
539     Операция — #error not implemented
540     Объявляет — const float SigmaS = 2.0f;
541     Записывает в NonLocalMeanWeight значение FastExp(-length2(P - Q) / (2 * Pow2(SigmaS))) * FastExp(-PatchPQSqaureDistance)
544 Ветка препроцессора — #if PRE_ALBEDO_DIVIDE == PRE_ALBEDO_DIVIDE_DISABLED
545   Объявляет — const TAtlasValueType kMinFloat16 = (TAtlasValueType)0.000000059604645f;
547   Записывает в NonLocalMeanWeight значение max(kMinFloat16, NonLocalMeanWeight)
549 Возвращает NonLocalMeanWeight
```

<a id="sym-276759"></a>

## GetNonLocalMeanWeight

Plugins/Experimental/NFORDenoise/Shaders/NFORDenoise.usf, строка 553 · function

```
float GetNonLocalMeanWeight(int2 P,int2 Q)
```

AST · строки 553–572

```
556 Объявляет — float PatchpqSqaure = GetPatchSquaredDistance(P,Q);
558 Объявляет — float NonLocalMeanWeight = 1.0f;
559 Ветка препроцессора — #if NONLOCALMEAN_WEIGHT_TYPE == NONLOCALMEAN_PATCHONLY
560   Записывает в NonLocalMeanWeight значение FastExp(-PatchpqSqaure)
561   Ветка препроцессора — #elif NONLOCALMEAN_WEIGHT_TYPE == NONLOCALMEAN_DISTACNE_PATCH
562     Объявляет — const float SigmaS = 2.0f;
563     Записывает в NonLocalMeanWeight значение FastExp(-length2(P - Q) / (2 * Pow2(SigmaS))) * FastExp(-PatchpqSqaure)
566 Ветка препроцессора — #if PRE_ALBEDO_DIVIDE == PRE_ALBEDO_DIVIDE_DISABLED
567   Объявляет — const float kMinFloat16 = 0.000000059604645f;
569   Записывает в NonLocalMeanWeight значение max(kMinFloat16, NonLocalMeanWeight)
571 Возвращает NonLocalMeanWeight
```

<a id="sym-276760"></a>

## GetWeightBufferIndex

Plugins/Experimental/NFORDenoise/Shaders/NFORDenoise.usf, строка 579 · function

```
uint GetWeightBufferIndex(uint2 LocalPositionInRegion,uint WeightIndex,uint2 RegionSize)
```

AST · строки 579–598

```
581 Ветка препроцессора — #if (NLM_WEIGHTLAYOUT == NLM_WEIGHTLAYOUT_NONE) \
583   Объявляет — const uint PatchWidth = PatchDistance * 2 + 1;
584   Объявляет — const uint NumOfWeightsPerPixel = Pow2(PatchWidth);
585   Объявляет — uint BufferIndex = WeightIndex + NumOfWeightsPerPixel * (LocalPositionInRegion.x + RegionSize.x * LocalPositionInRegion.y);
586   Ветка препроцессора — #elif NLM_WEIGHTLAYOUT == NLM_WEIGHTLAYOUT_WxHxNUM_OF_WEIGHTS_PER_PIXEL
588     Объявляет — uint BufferIndex = LocalPositionInRegion.x + RegionSize.x * (LocalPositionInRegion.y + RegionSize.y * WeightIndex);
589     Ветка препроцессора — #elif NLM_WEIGHTLAYOUT == NLM_WEIGHTLAYOUT_4xWxHxNUM_OF_WEIGHTS_BY_4
591       Объявляет — uint StartIndex = WeightIndex / 4;
592       Объявляет — uint WeightOffset = WeightIndex % 4;
593       Объявляет — uint BufferIndex = WeightOffset + 4 *(LocalPositionInRegion.x + RegionSize.x * (LocalPositionInRegion.y + RegionSize.y * StartIndex));
594       Ветка препроцессора — #else
595         Операция — #error not implemented
597 Возвращает BufferIndex
```

<a id="sym-276761"></a>

## GetAtlasPosition

Plugins/Experimental/NFORDenoise/Shaders/NFORDenoise.usf, строка 696 · function

```
uint2 GetAtlasPosition(uint3 DispatchThreadID,uint2 TileRegionSize,uint2 Offset=0)
```

AST · строки 696–703

```
698 Объявляет — uint2 TileId = uint2(DispatchThreadID.z % DispatchTileSize.x, DispatchThreadID.z / DispatchTileSize.x);
699 Объявляет — uint2 TileOffset = TileId * TileRegionSize;
700 Объявляет — uint2 AtlasPosition = TileOffset + DispatchThreadID.xy + Offset;
702 Возвращает AtlasPosition
```

<a id="sym-276762"></a>

## GetInputFromBuffer

Plugins/Experimental/NFORDenoise/Shaders/NFORDenoise.usf, строка 822 · function

```
float2 GetInputFromBuffer(uint x,uint y,uint w)
```

AST · строки 822–834

```
824 Объявляет — const uint B = SourceBufferDim.x;
825 Объявляет — const uint X = SourceBufferDim.y;
826 Объявляет — const uint Y = SourceBufferDim.z;
827 Объявляет — const uint Wb = SourceBufferDim.w;
829 Объявляет — const uint b = w % B;
830 Объявляет — const uint wb = w / B;
832 Объявляет — const uint InputIndex = b + B * (x + X * (y + Y * wb));
833 Возвращает SourceBuffer[InputIndex]
```

<a id="sym-276763"></a>

## WriteWeight

Plugins/Experimental/NFORDenoise/Shaders/NFORDenoise.usf, строка 836 · function

```
void WriteWeight(uint2 PixelPosition,uint2 WeightPosition,float Weight)
```

AST · строки 836–852

```
838 Объявляет — const uint PatchDiemeter = 2 * PatchDistance + 1;
839 Объявляет — uint WeightIndex = WeightPosition.x + WeightPosition.y * PatchDiemeter;
841 Ветка препроцессора — #if (NLM_WEIGHTLAYOUT == NLM_WEIGHTLAYOUT_NONE) \
843   Объявляет — uint OutputIndex = WeightIndex + PixelPosition.x * TargetBufferDim.x + PixelPosition.y * TargetBufferDim.x * TargetBufferDim.y;
844   Ветка препроцессора — #elif NLM_WEIGHTLAYOUT == NLM_WEIGHTLAYOUT_WxHxNUM_OF_WEIGHTS_PER_PIXEL
845     Объявляет — uint OutputIndex = PixelPosition.x + TargetBufferDim.y * (PixelPosition.y + TargetBufferDim.z * WeightIndex);
846     Ветка препроцессора — #elif NLM_WEIGHTLAYOUT == NLM_WEIGHTLAYOUT_4xWxHxNUM_OF_WEIGHTS_BY_4
847       Объявляет — uint StartIndex = WeightIndex / 4;
848       Объявляет — uint WeightOffset = WeightIndex % 4;
849       Объявляет — uint OutputIndex = WeightOffset + 4 * (PixelPosition.x + TargetBufferDim.y * (PixelPosition.y + TargetBufferDim.z * StartIndex));
851 Записывает в RWTargetBuffer[OutputIndex] значение Weight
```

<a id="sym-276764"></a>

## WriteWeight

Plugins/Experimental/NFORDenoise/Shaders/NFORDenoise.usf, строка 886 · prototype

```
WriteWeight(CoordinateXY,WeightCoordinateP,PatchWeights[i])
```

Вхождение вызова · строки 886–886

```
886 В теле другой функции вызывается WriteWeight(CoordinateXY, WeightCoordinateP, PatchWeights[i]). Эта запись индексатора указывает на место использования имени.
```

<a id="sym-276765"></a>

## GetX

Plugins/Experimental/NFORDenoise/Shaders/NFORDenoise.usf, строка 1001 · function

```
float GetX(uint2 Position,uint f)
```

AST · строки 1001–1008

```
1003 Объявляет — const uint Width = TextureSize.x + 2 * PatchDistance;
1004 Объявляет — const uint F = XDim.y;
1006 Объявляет — const uint Index = (Position.y * Width + Position.x) * (F * NumOfTemporalFrames) + f;
1007 Возвращает X[Index]
```

<a id="sym-276766"></a>

## GetX

Plugins/Experimental/NFORDenoise/Shaders/NFORDenoise.usf, строка 1010 · function

```
float GetX(uint2 Position,uint Db,uint FrameIndex)
```

AST · строки 1010–1014

```
1012 Объявляет — const uint F = XDim.y;
1013 Возвращает GetX(Position, FrameIndex * F + Db)
```

<a id="sym-276767"></a>

## GetY

Plugins/Experimental/NFORDenoise/Shaders/NFORDenoise.usf, строка 1016 · function

```
float GetY(int2 Position,int f)
```

AST · строки 1016–1027

```
1018 Ветка препроцессора — #if WEIGHTED_MULTIPLICATION_TYPE == WEIGHTED_MULTIPLICATION_GENERALIZED
1019   Объявляет — const float Width = TextureSize.x + 2 * PatchDistance;
1020   Объявляет — const float F = YDim.y;
1022   Объявляет — const int Index = (Position.y * Width + Position.x) * (F * NumOfTemporalFrames) + f;
1023   Возвращает Y[Index]
1024   Ветка препроцессора — #else
1025     Возвращает GetX(Position, f)
```

<a id="sym-276768"></a>

## GetW

Plugins/Experimental/NFORDenoise/Shaders/NFORDenoise.usf, строка 1029 · function

```
TWeightReadType GetW(int2 Position,int WeightIndex,int FrameIndex)
```

AST · строки 1029–1051

```
1031 Объявляет — const int NumberOfPixels = TextureSize.x * TextureSize.y;
1033 Ветка препроцессора — #if (NLM_WEIGHTLAYOUT == NLM_WEIGHTLAYOUT_NONE) \
1035   Объявляет — const int Index = NumOfWeigthsPerPixelPerFrame *(NumberOfPixels * FrameIndex + (Position.y * TextureSize.x + Position.x)) + WeightIndex;
1037   Ветка препроцессора — #elif NLM_WEIGHTLAYOUT == NLM_WEIGHTLAYOUT_WxHxNUM_OF_WEIGHTS_PER_PIXEL
1038     Объявляет — const int Index = NumOfWeigthsPerPixelPerFrame * NumberOfPixels * FrameIndex + Position.x + TextureSize.x * (Position.y + TextureSize.y * WeightIndex);
1041     Ветка препроцессора — #elif NLM_WEIGHTLAYOUT == NLM_WEIGHTLAYOUT_4xWxHxNUM_OF_WEIGHTS_BY_4
1042       Объявляет — const uint FrameOffset = NumberOfPixels * (NumOfWeigthsPerPixelPerFrame + 4 - 1) / 4;
1043       Объявляет — uint StartIndex = WeightIndex / 4;
1044       Объявляет — uint WeightOffset = WeightIndex % 4;
1045       Объявляет — const uint Index = FrameOffset * FrameIndex + (Position.x + TextureSize.x * (Position.y + TextureSize.y * StartIndex));
1047       Ветка препроцессора — #else
1048         Операция — #error not implemented
1050 Возвращает W[Index]
```

<a id="sym-276769"></a>

## GetModifiedXyYyDimension

Plugins/Experimental/NFORDenoise/Shaders/NFORDenoise.usf, строка 1053 · function

```
int2 GetModifiedXyYyDimension()
```

AST · строки 1053–1063

```
1055 Объявляет — const int ModifiedXyDim = XDim.y + APPEND_CONSTANT_DIMENSION_TO_X;
1056 Ветка препроцессора — #if WEIGHTED_MULTIPLICATION_TYPE == WEIGHTED_MULTIPLICATION_GENERALIZED
1057   Объявляет — const int ModifiedYyDim = YDim.y;
1058   Ветка препроцессора — #else
1059     Объявляет — const int ModifiedYyDim = YDim.y + APPEND_CONSTANT_DIMENSION_TO_X;
1062 Возвращает int2(ModifiedXyDim, ModifiedYyDim)
```

<a id="sym-276770"></a>

## WriteResult

Plugins/Experimental/NFORDenoise/Shaders/NFORDenoise.usf, строка 1065 · function

```
void WriteResult(int2 Position,int f,float Value)
```

AST · строки 1065–1070

```
1067 Объявляет — const int2 ModifiedXyYyDim = GetModifiedXyYyDimension();
1068 Объявляет — const int Index = (Position.y * TextureSize.x + Position.x) * (ModifiedXyYyDim.x * ModifiedXyYyDim.y) + f;
1069 Записывает в Result[Index] значение Value
```

<a id="sym-276771"></a>

## SolveMatrixMultiplicationPerMatrixItem

Plugins/Experimental/NFORDenoise/Shaders/NFORDenoise.usf, строка 1076 · function

```
void SolveMatrixMultiplicationPerMatrixItem(int2 Position,int2 ModifiedXyYyDim,int PatchWidth,int SingleFrameDataCount)
```

AST с фрагментами · строки 1076–1130

```
1078 Ветка препроцессора — #if NLM_WEIGHTLAYOUT != NLM_WEIGHTLAYOUT_4xWxHxNUM_OF_WEIGHTS_BY_4
1079   Цикл — for (int i = 0; i < ModifiedXyYyDim.x; ++i)
1081     Ветка препроцессора — #if WEIGHTED_MULTIPLICATION_TYPE == WEIGHTED_MULTIPLICATION_QUADRATIC
1082       Цикл — for (int k = i; k < ModifiedXyYyDim.y; ++k) #else
1084         Цикл — for (int k = 0; k < ModifiedXyYyDim.y; ++k) #endif
1087           Объявляет — FDFScalar R = (FDFScalar)0;
1088           Цикл — for (int j = 0; j < XDim.x; ++j)
1091             Объявляет — int IndexWithinFrame = j % SingleFrameDataCount;
1092             Объявляет — int2 Offset = int2(IndexWithinFrame % PatchWidth, IndexWithinFrame / PatchWidth);
1093             Объявляет — int frame_index = j / SingleFrameDataCount;
1095             Объявляет — float w = GetW(Position, IndexWithinFrame, frame_index);
1097             Объявляет — int2 TargetPosition = Position + Offset;
1099             Ветка препроцессора — #if APPEND_CONSTANT_DIMENSION_TO_X
1100               Объявляет — float x = 1.0f;
1101               Объявляет — float y = 1.0f;
1103               Объявляет — BRANCH if (i < XDim.y)
1106               Записывает в x значение GetX(TargetPosition, XDim.y * frame_index + i)
1109               Объявляет — BRANCH if (k < YDim.y)
1112               Записывает в y значение GetY(TargetPosition, YDim.y * frame_index + k)
1114               Ветка препроцессора — #else
1115                 Объявляет — float x = GetX(TargetPosition, XDim.y * frame_index + i);
1116                 Объявляет — float y = GetY(TargetPosition, YDim.y * frame_index + k);
1118             Записывает в R значение DFAdd(R, DFMultiply(DFTwoSum(x, 0.0f), DFMultiply(DFTwoSum(sqrt(w), 0.0f), DFTwoSum(y, 0.0f))))
1121           Объявляет — float RResolved = DFDemote(R);
1122           Вызывает WriteResult(Position, i * ModifiedXyYyDim.y + k, RResolved)
1124           Ветка препроцессора — #if WEIGHTED_MULTIPLICATION_TYPE == WEIGHTED_MULTIPLICATION_QUADRATIC
1125             Вызывает WriteResult(Position, k * ModifiedXyYyDim.y + i, RResolved)
```

<a id="sym-276772"></a>

## FillFeatureXCache

Plugins/Experimental/NFORDenoise/Shaders/NFORDenoise.usf, строка 1157 · function

```
void FillFeatureXCache(out FFeatureXCache FeatureCache,uint2 Position,int2 ModifiedXyYyDim,uint FrameFeatureOffset)
```

AST · строки 1157–1167

```
1159 Цикл — for (int i = 0; i < XDim.y; ++i)
1161   Записывает в FeatureCache.Data[i] значение GetX(Position, FrameFeatureOffset + i)
1164 Ветка препроцессора — #if APPEND_CONSTANT_DIMENSION_TO_X
1165   Записывает в FeatureCache.Data[ModifiedXyYyDim.x - 1] значение 1.0f
```

<a id="sym-276773"></a>

## FillFeatureYCache

Plugins/Experimental/NFORDenoise/Shaders/NFORDenoise.usf, строка 1169 · function

```
void FillFeatureYCache(out FFeatureYCache FeatureCache,uint2 Position,int2 ModifiedXyYyDim,uint FrameFeatureOffset)
```

AST · строки 1169–1175

```
1171 Цикл — for (int i = 0; i < YDim.y; ++i)
1173   Записывает в FeatureCache.Data[i] значение GetY(Position, FrameFeatureOffset + i)
```

<a id="sym-276774"></a>

## MatrixMultiplicationSmallMatrixOptimization

Plugins/Experimental/NFORDenoise/Shaders/NFORDenoise.usf, строка 1179 · function

```
void MatrixMultiplicationSmallMatrixOptimization(int2 Position,int2 ModifiedXyYyDim,int PatchWidth,int SingleFrameDataCount)
```

Текст тела в диапазоне Ctags · строки 1179–1299

```
1181 Строка реализации — FMatrixCache MatrixCache = (FMatrixCache)0;
1183 Строка реализации — int NumOfFrames = XDim.x / SingleFrameDataCount;
1184 Строка реализации — int Index = 0;
1186 Директива препроцессора — #if USE_SAMPLING_STEP && (NLM_WEIGHTLAYOUT != NLM_WEIGHTLAYOUT_4xWxHxNUM_OF_WEIGHTS_BY_4)
1187 Директива препроцессора — #if SAMPLING_TYPE == SAMPLING_TYPE_INCREMENTAL
1191 Цикл — for (int step = 0; step < XDim.x; step+=SamplingStep)
1193 Строка реализации — int IndexWithinFrame = step / NumOfFrames;
1194 Строка реализации — int2 Offset = int2(IndexWithinFrame % PatchWidth, IndexWithinFrame / PatchWidth);
1195 Строка реализации — int2 TargetPosition = Position + Offset;
1197 Строка реализации — int t = step % NumOfFrames;
1198 Директива препроцессора — #elif SAMPLING_TYPE == SAMPLING_TYPE_FOCUS_CURRENT_FRAME
1200 Строка реализации — const int SourceFrame = SourceFrameIndex;
1202 Строка реализации — int PreviousSamplingFrame = NumOfFrames - 1;
1203 Строка реализации — int IndexWithinFrame = 0;
1204 Цикл — for (int step = 0; step < XDim.x && IndexWithinFrame < SingleFrameDataCount-1; step += SamplingStep)
1206 Строка реализации — int t = step % NumOfFrames;
1207 Условие в исходнике — if (t < PreviousSamplingFrame && NumOfFrames > 1)
1209 Строка реализации — PreviousSamplingFrame = t;
1210 Строка реализации — t = SourceFrame;
1211 Строка реализации — IndexWithinFrame += 1;
1213 Альтернативная ветвь — else
1215 Строка реализации — int Tmp = t;
1216 Строка реализации — t = SourceFrame;
1217 Строка реализации — PreviousSamplingFrame = Tmp;
1220 Строка реализации — int2 Offset = int2(IndexWithinFrame % PatchWidth, IndexWithinFrame / PatchWidth);
1221 Строка реализации — int2 TargetPosition = Position + Offset;
1222 Директива препроцессора — #endif
1223 Директива препроцессора — #else
1224 Цикл — for (int j = 0; j < SingleFrameDataCount; j += WEIGHT_PIXEL_INCREMENT)
1226 Строка реализации — int IndexWithinFrame = j;
1227 Строка реализации — int2 Offset = int2(IndexWithinFrame % PatchWidth, IndexWithinFrame / PatchWidth);
1228 Строка реализации — int2 TargetPosition = Position + Offset;
1230 Цикл — for (int t = 0; t < NumOfFrames; ++t)
1231 Директива препроцессора — #endif
1233 Строка реализации — int frame_index = t;
1234 Строка реализации — TWeightReadType sqrtw = sqrt(GetW(Position, IndexWithinFrame, frame_index)); // get w.
1236 Строка реализации — UNROLL
1237 Цикл — for (int WeightStrideIndex = 0; WeightStrideIndex < WEIGHT_PIXEL_INCREMENT; ++WeightStrideIndex)
1239 Директива препроцессора — #if	WEIGHT_PIXEL_INCREMENT == 1
1240 Строка реализации — float LocalWeight = sqrtw;
1241 Директива препроцессора — #else
1242 Строка реализации — IndexWithinFrame = j + WeightStrideIndex;
1243 Строка реализации — Offset = int2(IndexWithinFrame % PatchWidth, IndexWithinFrame / PatchWidth);
1244 Строка реализации — TargetPosition = Position + Offset;
1245 Строка реализации — float LocalWeight = sqrtw[WeightStrideIndex];
1247 Условие в исходнике — if (IndexWithinFrame < SingleFrameDataCount)
1248 Директива препроцессора — #endif
1250 Директива препроцессора — #if WEIGHTED_MULTIPLICATION_TYPE == WEIGHTED_MULTIPLICATION_GENERALIZED
1251 Строка реализации — FFeatureYCache Y;
1252 Строка реализации — FillFeatureYCache(Y, TargetPosition, ModifiedXyYyDim, YDim.y * frame_index);
1253 Директива препроцессора — #endif
1254 Строка реализации — FFeatureXCache X;
1255 Строка реализации — FillFeatureXCache(X, TargetPosition, ModifiedXyYyDim, XDim.y * frame_index);
1257 Строка реализации — Index = 0;
1258 Цикл — for (int i = 0; i < ModifiedXyYyDim.x; ++i)
1260 Директива препроцессора — #if WEIGHTED_MULTIPLICATION_TYPE == WEIGHTED_MULTIPLICATION_QUADRATIC
1261 Цикл — for (int k = i; k < ModifiedXyYyDim.y; ++k)
1262 Директива препроцессора — #else
1263 Цикл — for (int k = 0; k < ModifiedXyYyDim.y; ++k)
1264 Директива препроцессора — #endif
1266 Строка реализации — float x = X.Data[i];
1268 Директива препроцессора — #if WEIGHTED_MULTIPLICATION_TYPE == WEIGHTED_MULTIPLICATION_GENERALIZED
1269 Строка реализации — float y = Y.Data[k];
1270 Директива препроцессора — #else
1271 Строка реализации — float y = X.Data[k];
1272 Директива препроцессора — #endif
1273 Строка реализации — MatrixCache.Data[Index] += x * LocalWeight * y;
1274 Строка реализации — ++Index;
1282 Строка реализации — Index = 0;
1283 Цикл — for (int i = 0; i < ModifiedXyYyDim.x; ++i)
1285 Директива препроцессора — #if WEIGHTED_MULTIPLICATION_TYPE == WEIGHTED_MULTIPLICATION_QUADRATIC
1286 Цикл — for (int k = i; k < ModifiedXyYyDim.y; ++k)
1287 Директива препроцессора — #else
1288 Цикл — for (int k = 0; k < ModifiedXyYyDim.y; ++k)
1289 Директива препроцессора — #endif
1291 Строка реализации — float RResolved = MatrixCache.Data[Index++];
1292 Строка реализации — WriteResult(Position, i * ModifiedXyYyDim.y + k, RResolved);
1294 Директива препроцессора — #if (WEIGHTED_MULTIPLICATION_TYPE == WEIGHTED_MULTIPLICATION_QUADRATIC)
1295 Строка реализации — WriteResult(Position, k * ModifiedXyYyDim.y + i, RResolved);
1296 Директива препроцессора — #endif
```

<a id="sym-276775"></a>

## MatrixMultiplicationSmallMatrixOptimization

Plugins/Experimental/NFORDenoise/Shaders/NFORDenoise.usf, строка 1326 · prototype

```
MatrixMultiplicationSmallMatrixOptimization(Position,ModifiedXyYyDim,PatchWidth,SingleFrameDataCount)
```

Вхождение вызова · строки 1326–1326

```
1326 В теле другой функции вызывается MatrixMultiplicationSmallMatrixOptimization(Position, ModifiedXyYyDim, PatchWidth, SingleFrameDataCount). Эта запись индексатора указывает на место использования имени.
```

<a id="sym-276776"></a>

## SolveMatrixMultiplicationPerMatrixItem

Plugins/Experimental/NFORDenoise/Shaders/NFORDenoise.usf, строка 1328 · prototype

```
SolveMatrixMultiplicationPerMatrixItem(Position,ModifiedXyYyDim,PatchWidth,SingleFrameDataCount)
```

Вхождение вызова · строки 1328–1328

```
1328 В теле другой функции вызывается SolveMatrixMultiplicationPerMatrixItem(Position, ModifiedXyYyDim, PatchWidth, SingleFrameDataCount). Эта запись индексатора указывает на место использования имени.
```

<a id="sym-276777"></a>

## LinearSolveEntry

Plugins/Experimental/NFORDenoise/Shaders/NFORDenoise.usf, строка 1353 · function

```
void LinearSolveEntry(uint AOffset,uint ASize,uint BOffset,uint MatrixIndex)
```

AST · строки 1353–1372

```
1356 Ветка препроцессора — #if (LINEAR_SOLVER_TYPE == LINEAR_SOLVER_TYPE_NEWTON_SCHULZ || \
1358   Объявляет — bool bComplete = NewtonIterativeSolve(AOffset, ASize, BOffset, Lambda, Result);
1359   Ветка препроцессора — #elif LINEAR_SOLVER_TYPE == LINEAR_SOLVER_TYPE_CHOLESKY
1360     Объявляет — bool bComplete = CholeskeySolve(AOffset, ASize, BOffset, Lambda, Result);
1363 Ветка препроцессора — #if OUTPUT_INDICES
1364   Объявляет — bool WriteCountIndexLocation = bComplete ? OUTPUT_MATRIX_TYPE_SUCCESS : OUTPUT_MATRIX_TYPE_FAIL;
1366   Объявляет — uint IndexToStore = 0;
1367   Вызывает InterlockedAdd(RWSuccessAndFailIndexBuffer[WriteCountIndexLocation], 1, IndexToStore)
1368   Записывает в IndexToStore значение lerp(IndexToStore, (NumOfElements - IndexToStore - 1), WriteCountIndexLocation)
1369   Записывает в RWSuccessAndFailIndexBuffer[IndexToStore + 2] значение MatrixIndex
```

<a id="sym-276778"></a>

## LinearSolveEntry

Plugins/Experimental/NFORDenoise/Shaders/NFORDenoise.usf, строка 1387 · prototype

```
LinearSolveEntry(AOffset,ASize,BOffset,MatrixIndex)
```

Вхождение вызова · строки 1387–1387

```
1387 В теле другой функции вызывается LinearSolveEntry(AOffset, ASize, BOffset, MatrixIndex). Эта запись индексатора указывает на место использования имени.
```

<a id="sym-276779"></a>

## GroupMemoryBarrierWithGroupSync

Plugins/Experimental/NFORDenoise/Shaders/NFORDenoise.usf, строка 1420 · prototype

```
GroupMemoryBarrierWithGroupSync()
```

[Одноимённые определения макроса](macros.md#macro-613)

<a id="sym-276780"></a>

## LinearSolveEntry

Plugins/Experimental/NFORDenoise/Shaders/NFORDenoise.usf, строка 1436 · prototype

```
LinearSolveEntry(AOffset,ASize,BOffset,MatrixIndex)
```

Вхождение вызова · строки 1436–1436

```
1436 В теле другой функции вызывается LinearSolveEntry(AOffset, ASize, BOffset, MatrixIndex). Эта запись индексатора указывает на место использования имени.
```

<a id="sym-276781"></a>

## GetB

Plugins/Experimental/NFORDenoise/Shaders/NFORDenoise.usf, строка 1447 · function

```
float GetB(int2 Position,int f)
```

AST · строки 1447–1451

```
1449 Объявляет — const int Index = (Position.y * TextureSize.x + Position.x) * (BDim.x*BDim.y) + f;
1450 Возвращает B[Index]
```

<a id="sym-276782"></a>

## EncodeFloat4

Plugins/Experimental/NFORDenoise/Shaders/NFORDenoise.usf, строка 1453 · function

```
uint4 EncodeFloat4(float4 Value)
```

AST · строки 1453–1458

```
1455 Объявляет — uint4 fractions = frac(max(Value,0.0f))*0xffff;
1456 Объявляет — uint4 Integers = uint4(max(Value, 0.0f));
1457 Возвращает Integers<<16 | (fractions & 0xffff)
```

<a id="sym-276783"></a>

## DecodeFloat4

Plugins/Experimental/NFORDenoise/Shaders/NFORDenoise.usf, строка 1460 · function

```
float4 DecodeFloat4(uint4 Value)
```

AST · строки 1460–1464

```
1462 Объявляет — float4 Decoded = float4(Value>>16) + float4(Value & 0xffff)/65536;
1463 Возвращает Decoded
```

<a id="sym-276784"></a>

## SaveFloat4ToBufferOrTexture

Plugins/Experimental/NFORDenoise/Shaders/NFORDenoise.usf, строка 1466 · function

```
void SaveFloat4ToBufferOrTexture(uint2 Position,float4 Value,uint NumOfScattering)
```

AST · строки 1466–1499

```
1468 Записывает в Value значение max(Value, 0)
1469 Ветка препроцессора — #if COMPILER_SUPPORTS_UINT64_IMAGE_ATOMICS
1470   Объявляет — float4 XBWFraction = frac(Value);
1471   Объявляет — uint4 XBWInteger = Value - XBWFraction;
1472   Записывает в XBWInteger значение min(XBWInteger, 0xffffffff / NumOfScattering)
1474   Объявляет — uint4 XBWFractionAsInteger = uint4(XBWFraction * 0xffffffff);
1476   Объявляет — const UlongType R = PackUlongType(uint2(XBWFractionAsInteger.r, XBWInteger.r));
1477   Вызывает ImageInterlockedAddUInt64(RWReconstructBuffer64, uint2(Position.x * 4 + 0, Position.y), R)
1479   Объявляет — const UlongType G = PackUlongType(uint2(XBWFractionAsInteger.g, XBWInteger.g));
1480   Вызывает ImageInterlockedAddUInt64(RWReconstructBuffer64, uint2(Position.x * 4 + 1, Position.y), G)
1482   Объявляет — const UlongType B = PackUlongType(uint2(XBWFractionAsInteger.b, XBWInteger.b));
1483   Вызывает ImageInterlockedAddUInt64(RWReconstructBuffer64, uint2(Position.x * 4 + 2, Position.y), B)
1485   Объявляет — const UlongType A = PackUlongType(uint2(XBWFractionAsInteger.a, XBWInteger.a));
1486   Вызывает ImageInterlockedAddUInt64(RWReconstructBuffer64, uint2(Position.x * 4 + 3, Position.y), A)
1489   Ветка препроцессора — #else
1490     Объявляет — int IntermediateBufferIndex = Position.x + Position.y * (TextureSize.x + 2 * PatchDistance);
1491     Объявляет — uint4 XBWEncoded = EncodeFloat4(Value);
1492     Объявляет — float4 OldValue = 0;
1493     Вызывает InterlockedAdd(RWReconstructBuffer[IntermediateBufferIndex].x, XBWEncoded.x, OldValue.x)
1494     Вызывает InterlockedAdd(RWReconstructBuffer[IntermediateBufferIndex].y, XBWEncoded.y, OldValue.y)
1495     Вызывает InterlockedAdd(RWReconstructBuffer[IntermediateBufferIndex].z, XBWEncoded.z, OldValue.z)
1496     Вызывает InterlockedAdd(RWReconstructBuffer[IntermediateBufferIndex].w, XBWEncoded.w, OldValue.w)
```

<a id="sym-276785"></a>

## SaveFloat4ToBufferOrTexture

Plugins/Experimental/NFORDenoise/Shaders/NFORDenoise.usf, строка 1589 · prototype

```
SaveFloat4ToBufferOrTexture(TargetPosition,XBW,WeightStride)
```

Вхождение вызова · строки 1589–1589

```
1589 В теле другой функции вызывается SaveFloat4ToBufferOrTexture(TargetPosition, XBW, WeightStride). Эта запись индексатора указывает на место использования имени.
```

<a id="sym-276786"></a>

## DecodeUint64ToFloat

Plugins/Experimental/NFORDenoise/Shaders/NFORDenoise.usf, строка 1611 · function

```
float DecodeUint64ToFloat(Texture2D<UlongType> inTexture,uint2 Position)
```

AST · строки 1611–1615

```
1613 Объявляет — const uint2 REncoded = UnpackUlongType(inTexture[Position]);
1614 Возвращает REncoded.y + float(REncoded.x) / 0xffffffff
```

<a id="sym-276787"></a>

## DecodeFloat4FromBufferOrTexture

Plugins/Experimental/NFORDenoise/Shaders/NFORDenoise.usf, строка 1617 · function

```
float4 DecodeFloat4FromBufferOrTexture(uint2 Position)
```

AST · строки 1617–1642

```
1619 Объявляет — float4 DecodedValue = 0;
1620 Ветка препроцессора — #if COMPILER_SUPPORTS_UINT64_IMAGE_ATOMICS
1621   Объявляет — float R = DecodeUint64ToFloat(ReconstructBuffer64, uint2(Position.x * 4 + 0, Position.y));
1622   Объявляет — float G = DecodeUint64ToFloat(ReconstructBuffer64, uint2(Position.x * 4 + 1, Position.y));
1623   Объявляет — float B = DecodeUint64ToFloat(ReconstructBuffer64, uint2(Position.x * 4 + 2, Position.y));
1624   Объявляет — float A = DecodeUint64ToFloat(ReconstructBuffer64, uint2(Position.x * 4 + 3, Position.y));
1626   Записывает в DecodedValue значение float4(R,G,B,A)
1628   Ветка препроцессора — #if PRE_ALBEDO_DIVIDE != PRE_ALBEDO_DIVIDE_DISABLED
1629     Обновляет DecodedValue.rgb операцией *= с RADIANCE_POSTPROCESS_INVERSE_SCALE_FACTOR
1632   Ветка препроцессора — #else
1633     Объявляет — int BufferIndex = Position.x + Position.y * TextureSize.x;
1634     Записывает в DecodedValue значение DecodeFloat4(StructuredBufferSource[BufferIndex])
1639 Записывает в DecodedValue значение lerp(0, DecodedValue, DecodedValue.a > 0)
1641 Возвращает DecodedValue
```

<a id="sym-276788"></a>

## LMatrixNegate

Plugins/Experimental/NFORDenoise/Shaders/NFORRegression.ush, строка 70 · function

```
void LMatrixNegate(inout FLMatrix A)
```

AST · строки 70–79

```
72 Цикл — for (int y = 0; y < MATRIX_DIM; ++y)
74   Цикл — for (int x = 0; x <= y; ++x)
76     Записывает в LMatrix(A, y, x) значение DFNegate(LMatrix(A, y, x))
```

<a id="sym-276789"></a>

## LMatrixMultiply

Plugins/Experimental/NFORDenoise/Shaders/NFORRegression.ush, строка 83 · function

```
FMatrix LMatrixMultiply(in FLMatrix A,in FLMatrix B)
```

AST · строки 83–104

```
85 Объявляет — FMatrix Ret = (FMatrix)0;
87 Цикл — for (int y = 0; y < MATRIX_DIM; ++y)
89   Цикл — for (int x = 0; x < MATRIX_DIM; ++x)
91     Объявляет — FDFScalar Sum = (FDFScalar)0;
92     Цикл — for (int k = 0; k < MATRIX_DIM; ++k)
94       Объявляет — int2 yk = LMatrixIndex2D(y,k);
95       Объявляет — int2 kx = LMatrixIndex2D(k,x);
96       Записывает в Sum значение DFAdd(Sum, DFMultiply(LMatrix(A, yk.y, yk.x), LMatrix(B, kx.y, kx.x)))
99     Записывает в MATRIX(Ret, y, x) значение Sum
103 Возвращает Ret
```

<a id="sym-276790"></a>

## LMatrixMaxAbsValue

Plugins/Experimental/NFORDenoise/Shaders/NFORRegression.ush, строка 106 · function

```
float LMatrixMaxAbsValue(in FLMatrix A)
```

AST · строки 106–114

```
108 Объявляет — float MaxAbsValue = 0;
109 Цикл — for (int i = 0; i < SYMMETRIC_MATRIX_SIZE; ++i)
111   Записывает в MaxAbsValue значение max(MaxAbsValue, abs(DFDemote(A.M[i])))
113 Возвращает MaxAbsValue
```

<a id="sym-276791"></a>

## ToLMatrixMultiply

Plugins/Experimental/NFORDenoise/Shaders/NFORRegression.ush, строка 117 · function

```
FLMatrix ToLMatrixMultiply(in FLMatrix A,in FMatrix B)
```

AST · строки 117–137

```
119 Объявляет — FLMatrix Ret = (FLMatrix)0;
121 Цикл — for (int y = 0; y < MATRIX_DIM; ++y)
123   Цикл — for (int x = 0; x <= y; ++x)
125     Объявляет — FDFScalar Sum = (FDFScalar)0;
126     Цикл — for (int k = 0; k < MATRIX_DIM; ++k)
128       Объявляет — int2 yk = LMatrixIndex2D(y,k);
129       Записывает в Sum значение DFAdd(Sum, DFMultiply(LMatrix(A, yk.y, yk.x), MATRIX(B, k, x)))
132     Записывает в LMatrix(Ret, y, x) значение Sum
136 Возвращает Ret
```

<a id="sym-276792"></a>

## Identity

Plugins/Experimental/NFORDenoise/Shaders/NFORRegression.ush, строка 139 · function

```
void Identity(out FMatrix M)
```

AST · строки 139–147

```
141 Записывает в M значение (FMatrix)0
143 Цикл — for (int i = 0; i < MATRIX_DIM; ++i)
145   Записывает в MATRIX(M, i, i) значение DFPromote(1.0f)
```

<a id="sym-276793"></a>

## LMatrixEuclideanNorm

Plugins/Experimental/NFORDenoise/Shaders/NFORRegression.ush, строка 149 · function

```
void LMatrixEuclideanNorm(in FLMatrix A,out float EuclideanNorm)
```

AST · строки 149–159

```
151 Записывает в EuclideanNorm значение 0.0f
153 Цикл — for (int i = 0; i < FULL_MATRIX_SIZE; ++i)
155   Объявляет — int2 Index2D = LMatrixIndex1D(i);
156   Обновляет EuclideanNorm операцией += с Pow2(DFDemote(LMatrix(A, Index2D.y, Index2D.x)))
158 Записывает в EuclideanNorm значение sqrt(EuclideanNorm)
```

<a id="sym-276794"></a>

## MatrixConvergence

Plugins/Experimental/NFORDenoise/Shaders/NFORRegression.ush, строка 162 · function

```
void MatrixConvergence(in FMatrix A,out float ConvergenceCriteria)
```

AST · строки 162–174

```
164 Записывает в ConvergenceCriteria значение 0.0f
166 Цикл — for (int i = 0; i < MATRIX_DIM; ++i)
168   Цикл — for (int j = 0; j < MATRIX_DIM; ++j)
170     Обновляет ConvergenceCriteria операцией += с Pow2(DFDemote(MATRIX(A,i,j))-select(i==j, 1.0f, 0.0f))
173 Записывает в ConvergenceCriteria значение sqrt(ConvergenceCriteria)
```

<a id="sym-276795"></a>

## MatrixNegate

Plugins/Experimental/NFORDenoise/Shaders/NFORRegression.ush, строка 177 · function

```
void MatrixNegate(inout FMatrix Matrix)
```

AST · строки 177–183

```
179 Цикл — for (int i = 0; i < FULL_MATRIX_SIZE; ++i)
181   Записывает в Matrix.M[i] значение DFNegate(Matrix.M[i])
```

<a id="sym-276796"></a>

## Copy

Plugins/Experimental/NFORDenoise/Shaders/NFORRegression.ush, строка 185 · function

```
FMatrix Copy(in FMatrix Matrix)
```

AST · строки 185–195

```
187 Объявляет — FMatrix Out;
189 Цикл — for (int i = 0; i < FULL_MATRIX_SIZE; ++i)
191   Записывает в Out.M[i] значение Matrix.M[i]
194 Возвращает Out
```

<a id="sym-276797"></a>

## MatrixMultiply

Plugins/Experimental/NFORDenoise/Shaders/NFORRegression.ush, строка 197 · function

```
FMatrix MatrixMultiply(in FMatrix A,in FMatrix B)
```

AST · строки 197–215

```
199 Объявляет — FMatrix Ret;
200 Цикл — for (int i = 0; i < MATRIX_DIM; ++i)
202   Цикл — for (int k = 0; k < MATRIX_DIM; ++k)
204     Объявляет — FDFScalar Sum = (FDFScalar)0;
205     Цикл — for (int j = 0; j < MATRIX_DIM; ++j)
207       Объявляет — const FDFScalar DFMultiplyScalar = DFMultiply(A.M[i * MATRIX_DIM + j], B.M[j * MATRIX_DIM + k]);
208       Записывает в Sum значение DFAdd(Sum, DFMultiplyScalar)
210     Записывает в Ret.M[i * MATRIX_DIM + k] значение Sum
214 Возвращает Ret
```

<a id="sym-276798"></a>

## GetNFORVectorNorm2

Plugins/Experimental/NFORDenoise/Shaders/NFORRegression.ush, строка 217 · function

```
FDFScalar GetNFORVectorNorm2(in FDFScalar V[MATRIX_DIM],int N)
```

AST · строки 217–229

```
219 Объявляет — FDFScalar L2Norm = (FDFScalar)0;
221 Цикл — for (int i = 0; i < N; ++i)
223   Записывает в L2Norm значение DFAdd(L2Norm, DFMultiply(V[i], V[i]))
226 Записывает в L2Norm значение DFSqrt(L2Norm)
228 Возвращает L2Norm
```

<a id="sym-276799"></a>

## SwapIntVector

Plugins/Experimental/NFORDenoise/Shaders/NFORRegression.ush, строка 231 · function

```
void SwapIntVector(inout int V[MATRIX_DIM],int i,int j)
```

AST · строки 231–236

```
233 Объявляет — int Tmp = V[i];
234 Записывает в V[i] значение V[j]
235 Записывает в V[j] значение Tmp
```

<a id="sym-276800"></a>

## SwampColumn

Plugins/Experimental/NFORDenoise/Shaders/NFORRegression.ush, строка 238 · function

```
void SwampColumn(inout FMatrix Matrix,int i,int j)
```

AST · строки 238–247

```
240 Объявляет — FDFScalar Tmp;
241 Цикл — for (int row = 0; row < MATRIX_DIM; ++row)
243   Записывает в Tmp значение Matrix.M[row * MATRIX_DIM + i]
244   Записывает в Matrix.M[row * MATRIX_DIM + i] значение Matrix.M[row * MATRIX_DIM + j]
245   Записывает в Matrix.M[row * MATRIX_DIM + j] значение Tmp
```

<a id="sym-276801"></a>

## SelectSubMatrix

Plugins/Experimental/NFORDenoise/Shaders/NFORRegression.ush, строка 249 · function

```
FMatrix SelectSubMatrix(in FMatrix Matrix,int StartRowColumnIndex)
```

AST · строки 249–260

```
251 Объявляет — FMatrix Ret;
252 Цикл — for (int j = StartRowColumnIndex; j < MATRIX_DIM; ++j)
254   Цикл — for (int k = StartRowColumnIndex; k < MATRIX_DIM; ++k)
256     Записывает в Ret.M[(j - StartRowColumnIndex) * MATRIX_DIM + (k - StartRowColumnIndex)] значение Matrix.M[j * MATRIX_DIM + k]
259 Возвращает Ret
```

<a id="sym-276802"></a>

## GetPivot

Plugins/Experimental/NFORDenoise/Shaders/NFORRegression.ush, строка 262 · function

```
int GetPivot(in FMatrix Matrix,int N)
```

AST · строки 262–284

```
264 Объявляет — FNFORVector Vector;
266 Объявляет — FDFScalar MaxNorm = DFPromote(-1.0f);
267 Объявляет — int MaxIndex = 0;
269 Цикл — for (int column = 0; column < N; ++column)
271   Цикл — for (int row = 0; row < N; ++row)
273     Записывает в Vector.V[row] значение Matrix.M[row * MATRIX_DIM + column]
275   Объявляет — FDFScalar L2Norm = GetNFORVectorNorm2(Vector.V, N);
276   Если (DFGreater(L2Norm, MaxNorm))
278     Записывает в MaxNorm значение L2Norm
279     Записывает в MaxIndex значение column
283 Возвращает MaxIndex + (MATRIX_DIM - N)
```

<a id="sym-276803"></a>

## HouseHoldReflection

Plugins/Experimental/NFORDenoise/Shaders/NFORRegression.ush, строка 286 · function

```
void HouseHoldReflection(in FDFScalar A[MATRIX_DIM],out FMatrix O,int N)
```

AST · строки 286–315

```
288 Объявляет — FDFScalar V[MATRIX_DIM];
290 Цикл — for (int i = 0; i < N; ++i)
292   Записывает в V[i] значение A[i]
295 Объявляет — FDFScalar L2Norm = GetNFORVectorNorm2(V, N);
297 Записывает в V[0] значение DFAdd(V[0], DFMultiply(DFSign(A[0]), L2Norm))
299 Записывает в L2Norm значение GetNFORVectorNorm2(V, N)
301 Объявляет — FDFScalar InvL2Norm = DFDivide(1.0f, L2Norm);
302 Цикл — for (int i = 0; i < N; ++i)
304   Записывает в V[i] значение DFMultiply(V[i], InvL2Norm)
308 Цикл — for (int i = 0; i < N; ++i)
310   Цикл — for (int j = 0; j < N; ++j)
312     Записывает в O.M[i * MATRIX_DIM + j] значение DFSubtract(lerp(0, 1, i == j), DFMultiply(2, DFMultiply(V[i], V[j])))
```

<a id="sym-276804"></a>

## QRDecomposition

Plugins/Experimental/NFORDenoise/Shaders/NFORRegression.ush, строка 319 · function

```
void QRDecomposition(in FMatrix A,out FMatrix Q,out FMatrix R,out int PivotIndices[MATRIX_DIM])
```

AST · строки 319–361

```
325 Вызывает Identity(Q)
326 Записывает в R значение Copy(A)
328 Объявляет — FMatrix H;
329 Объявляет — FMatrix Reflection;
330 Цикл — for (int i = 0; i < MATRIX_DIM; ++i)
333   Ветка препроцессора — #if QR_DECOMPOSITION_TYPE == QR_DECOMPOSITION_TYPE_COLUMN_PIVOT
334     Записывает в H значение SelectSubMatrix(R, i)
335     Объявляет — int Pivot = GetPivot(H, MATRIX_DIM - i);
336     Вызывает SwapIntVector(PivotIndices, i, Pivot)
337     Вызывает SwampColumn(R, i, Pivot)
340   Вызывает Identity(H)
342   Объявляет — FDFScalar Selection[MATRIX_DIM];
343   Цикл — for (int j = i; j < MATRIX_DIM; ++j)
345     Записывает в Selection[j - i] значение R.M[j * MATRIX_DIM + i]
348   Вызывает HouseHoldReflection(Selection, Reflection, MATRIX_DIM - i)
350   Цикл — for (int j = i; j < MATRIX_DIM; ++j)
352     Цикл — for (int k = i; k < MATRIX_DIM; ++k)
354       Записывает в H.M[j * MATRIX_DIM + k] значение Reflection.M[(j - i) * MATRIX_DIM + (k - i)]
358   Записывает в Q значение MatrixMultiply(Q, H)
359   Записывает в R значение MatrixMultiply(H, R)
```

<a id="sym-276805"></a>

## QR_Solve

Plugins/Experimental/NFORDenoise/Shaders/NFORRegression.ush, строка 363 · function

```
void QR_Solve(int AOffset,int ASize,int BOffset)
```

AST с фрагментами · строки 363–452

```
365 Объявляет — FMatrix NA;
366 Объявляет — FMatrix NQ;
367 Объявляет — FMatrix NR;
369 Ветка препроцессора — #if QR_DECOMPOSITION_TYPE == QR_DECOMPOSITION_TYPE_COLUMN_PIVOT
370   Объявляет — int PivotIndices[MATRIX_DIM];
372   Цикл — for (int i = 0; i < MATRIX_DIM; ++i)
374     Записывает в PivotIndices[i] значение i
379 Цикл — for (int i = 0; i < FULL_MATRIX_SIZE; ++i)
381   Записывает в NA.M[i] значение DFPromote(A[AOffset + i])
384 Вызывает QRDecomposition(NA, NQ, NR #if QR_DECOMPOSITION_TYPE == QR_DECOMPOSITION_TYPE_COLUMN_PIVOT , PivotIndices #endif )
391 Объявляет — FDFScalar Y[MATRIX_DIM * 3];
392 Цикл — for (int i = 0; i < MATRIX_DIM; ++i)
394   Цикл — for (int k = 0; k < 3; ++k)
396     Объявляет — FDFScalar Sum = (FDFScalar)0;
397     Цикл — for (int j = 0; j < MATRIX_DIM; ++j)
399       Записывает в Sum значение DFAdd(Sum, DFMultiply(NQ.M[j * MATRIX_DIM + i], B[BOffset + j * 3 + k]))
402     Записывает в Y[i * 3 + k] значение Sum
408 Объявляет — FDFScalar X[MATRIX_DIM * 3];
410 Цикл — for (int i = 0; i < (MATRIX_DIM * 3); ++i)
412   Записывает в X[i] значение DFPromote(0.0f)
415 Цикл — for (int c = 0; c < 3; ++c)
417   Цикл — for (int i = MATRIX_DIM - 1; i >= 0; --i)
419     Объявляет — FDFScalar Ri = NR.M[i * MATRIX_DIM + i];
420     Если (DFEquals(Ri, 0.0f))
422       Выходит из ближайшего цикла или switch — break;
425     Объявляет — FDFScalar Xc = Y[i * 3 + c];
427     Цикл — for (int j = i + 1; j < MATRIX_DIM; ++j)
429       Записывает в Xc значение DFSubtract(Xc, DFMultiply(NR.M[i * MATRIX_DIM + j], X[j * 3 + c]))
432     Записывает в X[i * 3 + c] значение DFDivide(Xc, Ri)
437 Ветка препроцессора — #if QR_DECOMPOSITION_TYPE == QR_DECOMPOSITION_TYPE_COLUMN_PIVOT
438   Цикл — for (int i = 0; i < MATRIX_DIM; ++i)
440     Цикл — for (int j = 0; j < 3; ++j)
442       Записывает в Result[BOffset + PivotIndices[i] * 3 + j] значение DFDemote(X[i * 3 + j])
445   Ветка препроцессора — #else
446     Цикл — for (int i = 0; i < (MATRIX_DIM * 3); ++i)
448       Записывает в Result[BOffset + i] значение DFDemote(X[i])
```

<a id="sym-276806"></a>

## CholeskeyDecomposition

Plugins/Experimental/NFORDenoise/Shaders/NFORRegression.ush, строка 454 · function

```
bool CholeskeyDecomposition(inout FLMatrix L,FLMatrix AMatrix,float lambda)
```

AST · строки 454–494

```
456 Объявляет — bool bComplete = true;
457 Записывает в L значение (FLMatrix)0
462 Обновляет lambda операцией *= с LMatrixMaxAbsValue(AMatrix)
465 Записывает в lambda значение max(lambda, MinLambda)
467 Цикл — for (int i = 0; i < MATRIX_DIM; ++i)
469   Цикл — for (int j = 0; j <= i; ++j)
471     Объявляет — FDFScalar Sum = (FDFScalar)0;
472     Цикл — for (int k = 0; k < j; ++k)
474       Записывает в Sum значение DFAdd(Sum, DFMultiply(LMatrix(L, i, k), LMatrix(L, j, k)))
477     Если (i == j)
480       Объявляет — FDFScalar Delta = DFAdd(LMatrix(AMatrix,i,i), DFSubtract(lambda, Sum));
481       Обновляет bComplete операцией &= с DFGreater(Delta, 0) ? true : false
482       Записывает в LMatrix(L, i, j) значение DFSqrt(Delta)
484     Иначе
487       Объявляет — FDFScalar Ljj = LMatrix(L, j, j);
488       Обновляет bComplete операцией &= с DFEquals(Ljj, 0) ? false : true
489       Записывает в LMatrix(L, i, j) значение DFDivide(DFSubtract(LMatrix(AMatrix,i,j), Sum), Ljj)
493 Возвращает bComplete
```

<a id="sym-276807"></a>

## CholeskyFactorInverse

Plugins/Experimental/NFORDenoise/Shaders/NFORRegression.ush, строка 496 · function

```
FLMatrix CholeskyFactorInverse(FLMatrix L)
```

AST · строки 496–534

```
498 Объявляет — FMatrix Y;
501 Цикл — for (int c = 0; c < MATRIX_DIM; ++c)
503   Цикл — for (int i = 0; i < MATRIX_DIM; ++i)
505     Объявляет — FDFScalar Sum = (FDFScalar)0;
506     Цикл — for (int j = 0; j < i; ++j)
508       Записывает в Sum значение DFAdd(Sum, DFMultiply(MATRIX(Y,j,c), LMatrix(L, i, j)))
511     Записывает в MATRIX(Y,i,c) значение DFDivide(DFSubtract(lerp(0.0f, 1.0f, i==c), Sum), LMatrix(L, i, i))
515 Объявляет — FLMatrix X = (FLMatrix)0;
518 Цикл — for (int c = 0; c < MATRIX_DIM; ++c)
520   Цикл — for (int i = MATRIX_DIM - 1; i >= c; --i)
522     Объявляет — FDFScalar Sum = (FDFScalar)0;
523     Цикл — for (int j = i + 1; j < MATRIX_DIM; ++j)
525       Объявляет — int2 jc = TLMatrixIndex2D(j,c);
526       Записывает в Sum значение DFAdd(Sum, DFMultiply(TLMatrix(X, jc.y, jc.x), TLMatrix(L, i, j)))
529     Записывает в TLMatrix(X,c,i) значение DFDivide(DFSubtract(MATRIX(Y,i,c), Sum), TLMatrix(L, i, i))
533 Возвращает X
```

<a id="sym-276808"></a>

## CholeskeySolve

Plugins/Experimental/NFORDenoise/Shaders/NFORRegression.ush, строка 536 · function

```
bool CholeskeySolve(int AOffset,int ASize,int BOffset,float lambda,RWBuffer<float> Result)
```

AST · строки 536–622

```
541 Объявляет — FLMatrix L = (FLMatrix)0;
542 Объявляет — bool bComplete = true;
544 Цикл — for (int i = 0; i < MATRIX_DIM; ++i)
546   Цикл — for (int j = 0; j <= i; ++j)
548     Объявляет — FDFScalar Sum = (FDFScalar)0;
549     Цикл — for (int k = 0; k < j; ++k)
551       Записывает в Sum значение DFAdd(Sum, DFMultiply(LMatrix(L, i, k),LMatrix(L, j, k)))
554     Если (i == j)
557       Объявляет — FDFScalar Delta = DFAdd(A[AOffset + i * MATRIX_DIM + i], DFSubtract(lambda, Sum));
558       Обновляет bComplete операцией &= с DFGreater(Delta, 0) ? true : false
559       Записывает в LMatrix(L, i, j) значение DFSqrt(Delta)
561     Иначе
564       Объявляет — FDFScalar Ljj = LMatrix(L, j, j);
565       Обновляет bComplete операцией &= с DFEquals(Ljj, 0) ? false : true
566       Записывает в LMatrix(L, i, j) значение DFDivide(DFSubtract(A[AOffset + i * MATRIX_DIM + j], Sum), Ljj)
571 Объявляет — FDFScalar Y[MATRIX_DIM * 3];
574 Цикл — for (int c = 0; c < 3; ++c)
576   Цикл — for (int i = 0; i < MATRIX_DIM; ++i)
578     Объявляет — FDFScalar Sum = (FDFScalar)0;
579     Цикл — for (int j = 0; j < i; ++j)
581       Записывает в Sum значение DFAdd(Sum, DFMultiply(Y[j * 3 + c], LMatrix(L, i, j)))
584     Записывает в Y[i * 3 + c] значение DFDivide(DFSubtract(B[BOffset + i * 3 + c], Sum), LMatrix(L, i, i))
588 Объявляет — FDFScalar X[MATRIX_DIM * 3];
591 Цикл — for (int c = 0; c < 3; ++c)
593   Цикл — for (int i = MATRIX_DIM-1; i >= 0; --i)
595     Объявляет — FDFScalar Sum = (FDFScalar)0;
596     Цикл — for (int j = i + 1; j < MATRIX_DIM; ++j)
598       Записывает в Sum значение DFAdd(Sum, DFMultiply(X[j * 3 + c], TLMatrix(L, i, j)))
601     Записывает в X[i * 3 + c] значение DFDivide(DFSubtract(Y[i * 3 + c], Sum), TLMatrix(L, i, i))
605 Цикл — for (int i = 0; i < (MATRIX_DIM * 3); ++i)
607   Если (isnan(DFDemote(X[i])))
609     Записывает в bComplete значение false
613 Если (bComplete)
615   Цикл — for (int i = 0; i < (MATRIX_DIM * 3); ++i)
617     Записывает в Result[BOffset + i] значение DFDemote(X[i])
621 Возвращает bComplete
```

<a id="sym-276809"></a>

## InitializeGuess

Plugins/Experimental/NFORDenoise/Shaders/NFORRegression.ush, строка 624 · function

```
bool InitializeGuess(inout FLMatrix L,FLMatrix AMatrix,float inLambda)
```

AST · строки 624–651

```
626 Объявляет — bool bComplete = true;
627 Ветка препроцессора — #if NEWTON_INITIAL_GUESS_TYPE == INITIAL_GUESS_INVERSE_CHOLESKY_DECOMPOSITION
628   Записывает в bComplete значение CholeskeyDecomposition(L, AMatrix, inLambda)
630   Если (bComplete)
632     Записывает в L значение CholeskyFactorInverse(L)
635   Ветка препроцессора — #elif NEWTON_INITIAL_GUESS_TYPE == INITIAL_GUESS_EUCLIDEAN_NORM
636     Объявляет — float EuclideanNorm = 0;
637     Вызывает LMatrixEuclideanNorm(AMatrix, EuclideanNorm)
640     Записывает в L значение (FLMatrix)0
642     Цикл — for (int x = 0; x < MATRIX_DIM; ++x)
644       Записывает в LMatrix(L, x, x) значение DFPromote(1 / EuclideanNorm)
646     Ветка препроцессора — #else
647       Операция — #error not implemented
650 Возвращает bComplete
```

<a id="sym-276810"></a>

## MatrixInverse

Plugins/Experimental/NFORDenoise/Shaders/NFORRegression.ush, строка 653 · function

```
FLMatrix MatrixInverse(FLMatrix AMatrix,float inLambda,inout bool bComplete)
```

AST · строки 653–699

```
655 Объявляет — FLMatrix X;
658 Записывает в bComplete значение InitializeGuess(X, AMatrix, inLambda)
661 Операция — #define NUM_INVERSE_ITERATIONS_DOUBLE NUM_NEWTON_SCHULTZ_ITERATIONS
663 Объявляет — FMatrix AX = (FMatrix)0;
665 Ветка препроцессора — #if LINEAR_SOLVER_TYPE == LINEAR_SOLVER_TYPE_NEWTON_CHOLESKY
666   Объявляет — float MaxTolerance = 1000;
667   Объявляет — float CurrentTolerance = 0.0f;
670 Цикл — for (int Step = 0; Step < NUM_INVERSE_ITERATIONS_DOUBLE; ++Step)
673   Записывает в AX значение LMatrixMultiply(AMatrix, X)
677   Ветка препроцессора — #if LINEAR_SOLVER_TYPE == LINEAR_SOLVER_TYPE_NEWTON_CHOLESKY && NEWTON_SCHULZ_EARLY_STOP
678     Вызывает MatrixConvergence(AX, CurrentTolerance)
679     Если (CurrentTolerance > MaxTolerance)
681       Выходит из ближайшего цикла или switch — break;
683     Записывает в MaxTolerance значение min(CurrentTolerance, MaxTolerance)
686   Вызывает MatrixNegate(AX)
689   Цикл — for (int x = 0; x < MATRIX_DIM; ++x)
691     Записывает в MATRIX(AX, x, x) значение DFAdd(2.0f, MATRIX(AX, x, x))
695   Записывает в X значение ToLMatrixMultiply(X, AX)
698 Возвращает X
```

<a id="sym-276811"></a>

## NewtonIterativeSolve

Plugins/Experimental/NFORDenoise/Shaders/NFORRegression.ush, строка 701 · function

```
bool NewtonIterativeSolve(int AOffset,int ASize,int BOffset,float inLambda,RWBuffer<float> Result)
```

AST · строки 701–740

```
703 Объявляет — FLMatrix AMatrix = (FLMatrix)0;
705 Цикл — for (int y = 0; y < MATRIX_DIM; ++y)
707   Цикл — for (int x = 0; x <= y; ++x)
709     Записывает в LMatrix(AMatrix, y, x) значение DFPromote(A[AOffset + y * MATRIX_DIM + x])
713 Объявляет — bool bComplete = false;
715 Записывает в AMatrix значение MatrixInverse(AMatrix, inLambda, bComplete)
717 Если (!bComplete)
719   Возвращает bComplete
724 Цикл — for (int i = 0; i < MATRIX_DIM; ++i)
726   Цикл — for (int k = 0; k < BDim.y; ++k)
728     Объявляет — FDFScalar Sum = DFPromote(0.0f);
729     Цикл — for (int j = 0; j < MATRIX_DIM; ++j)
731       Объявляет — int2 ij = TLMatrixIndex2D(i,j);
732       Записывает в Sum значение DFAdd(Sum, DFMultiply(TLMatrix(AMatrix, ij.y, ij.x), DFPromote(B[BOffset + j * BDim.y + k])))
735     Записывает в Result[BOffset + i * BDim.y + k] значение DFDemote(Sum)
739 Возвращает bComplete
```

<a id="sym-276812"></a>

## UseLowMemoryMode

Plugins/Experimental/NFORDenoise/Source/NFORDenoise/Private/NFORDenoise.cpp, строка 33 · function

```
bool UseLowMemoryMode()
```

AST · строки 33–36

```
35 Возвращает CVarNFORMemoryMode.GetValueOnRenderThread() == 0
```

<a id="sym-276813"></a>

## ApplyMemoryMode

Plugins/Experimental/NFORDenoise/Source/NFORDenoise/Private/NFORDenoise.cpp, строка 38 · function

```
FRDGTextureDesc ApplyMemoryMode(const FRDGTextureDesc & Desc)
```

AST · строки 38–54

```
41 Если (!UseLowMemoryMode())
43   Возвращает Desc
46 Объявляет — FRDGTextureDesc TmpDesc = Desc;
48 Если (Desc.Format == PF_A32B32G32R32F)
50   Записывает в TmpDesc.Format значение PF_FloatRGBA
53 Возвращает TmpDesc
```

<a id="sym-276814"></a>

## IsFeatureDepthEnabled

Plugins/Experimental/NFORDenoise/Source/NFORDenoise/Private/NFORDenoise.cpp, строка 56 · function

```
bool IsFeatureDepthEnabled()
```

Возвращает результат CVarNFORFeatureDepth.GetValueOnRenderThread без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 56–59

```
58 Возвращает CVarNFORFeatureDepth.GetValueOnRenderThread()
```

<a id="sym-276815"></a>

## FRDGFrameCache::ToExternalResource

Plugins/Experimental/NFORDenoise/Source/NFORDenoise/Private/NFORDenoise.cpp, строка 71 · prototype

```
FExternalFrameCache FRDGFrameCache::ToExternalResource(FRDGBuilder & GraphBuilder,const FSceneView & View)
```

[Разбор связанной реализации](symbols-0277.md#sym-276818)

<a id="sym-276816"></a>

## FRDGFrameCache::AppendToNFORBuffer

Plugins/Experimental/NFORDenoise/Source/NFORDenoise/Private/NFORDenoise.cpp, строка 72 · prototype

```
void FRDGFrameCache::AppendToNFORBuffer(TArray<NFORDenoise::FRadianceDesc> & Radiances,TArray<NFORDenoise::FFeatureDesc> & Features)
```

[Разбор связанной реализации](symbols-0277.md#sym-276819)

<a id="sym-276817"></a>

## FExternalFrameCache::ToRGDResource

Plugins/Experimental/NFORDenoise/Source/NFORDenoise/Private/NFORDenoise.cpp, строка 83 · prototype

```
FRDGFrameCache FExternalFrameCache::ToRGDResource(FRDGBuilder & GraphBuilder,const FSceneView & View)
```

[Разбор связанной реализации](symbols-0277.md#sym-276820)

<a id="sym-276818"></a>

## FRDGFrameCache::ToExternalResource

Plugins/Experimental/NFORDenoise/Source/NFORDenoise/Private/NFORDenoise.cpp, строка 86 · function

```
FExternalFrameCache FRDGFrameCache::ToExternalResource(FRDGBuilder & GraphBuilder,const FSceneView & View)
```

AST · строки 86–96

```
88 Объявляет — FExternalFrameCache ExternalFrameCache;
89 Записывает в ExternalFrameCache.Radiance значение GraphBuilder.ConvertToExternalTexture(Radiance)
90 Записывает в ExternalFrameCache.RadianceVariance значение GraphBuilder.ConvertToExternalTexture(RadianceVariance)
91 Записывает в ExternalFrameCache.Albedo значение GraphBuilder.ConvertToExternalTexture(Albedo)
92 Записывает в ExternalFrameCache.Normal значение GraphBuilder.ConvertToExternalTexture(Normal)
93 Записывает в ExternalFrameCache.Depth значение GraphBuilder.ConvertToExternalTexture(Depth)
95 Возвращает ExternalFrameCache
```

<a id="sym-276819"></a>

## FRDGFrameCache::AppendToNFORBuffer

Plugins/Experimental/NFORDenoise/Source/NFORDenoise/Private/NFORDenoise.cpp, строка 98 · function

```
void FRDGFrameCache::AppendToNFORBuffer(TArray<NFORDenoise::FRadianceDesc> & Radiances,TArray<NFORDenoise::FFeatureDesc> & Features)
```

AST · строки 98–125

```
103 Объявляет — NFORDenoise::FNFORTextureDesc RadianceTex(Radiance, 0, 3, 4);
104 Объявляет — NFORDenoise::FNFORTextureDesc RadianceVarianceTex(RadianceVariance, 0, 1, 4);
105 Вызывает Radiances.Add(NFORDenoise::FRadianceDesc(RadianceTex, RadianceVarianceTex, NFORDenoise::EVarianceType::GreyScale))
109 Объявляет — NFORDenoise::FNFORTextureDesc AlbedoTex(Albedo, 0, 3, 4);
110 Объявляет — NFORDenoise::FNFORTextureDesc AlbedoVarianceTex(RadianceVariance, 1, 1, 4);
112 Объявляет — NFORDenoise::FNFORTextureDesc NormalTex(Normal, 0, 3, 4);
113 Объявляет — NFORDenoise::FNFORTextureDesc NormalVarianceTex(RadianceVariance, 2, 1, 4);
115 Вызывает Features.Add(NFORDenoise::FFeatureDesc(AlbedoTex, AlbedoVarianceTex, NFORDenoise::EVarianceType::GreyScale))
116 Вызывает Features.Add(NFORDenoise::FFeatureDesc(NormalTex, NormalVarianceTex, NFORDenoise::EVarianceType::Normal))
118 Если (IsFeatureDepthEnabled())
120   Объявляет — NFORDenoise::FNFORTextureDesc DepthTex(Depth, 0, 1, 1);
121   Объявляет — NFORDenoise::FNFORTextureDesc DepthVarianceTex(nullptr);
122   Вызывает Features.Add(NFORDenoise::FFeatureDesc(DepthTex, DepthVarianceTex, NFORDenoise::EVarianceType::GreyScale, true))
```

<a id="sym-276820"></a>

## FExternalFrameCache::ToRGDResource

Plugins/Experimental/NFORDenoise/Source/NFORDenoise/Private/NFORDenoise.cpp, строка 127 · function

```
FRDGFrameCache FExternalFrameCache::ToRGDResource(FRDGBuilder & GraphBuilder,const FSceneView & View)
```

AST · строки 127–137

```
129 Объявляет — FRDGFrameCache RDGFrameCache;
130 Записывает в RDGFrameCache.Radiance значение GraphBuilder.RegisterExternalTexture(Radiance)
131 Записывает в RDGFrameCache.RadianceVariance значение GraphBuilder.RegisterExternalTexture(RadianceVariance)
132 Записывает в RDGFrameCache.Albedo значение GraphBuilder.RegisterExternalTexture(Albedo)
133 Записывает в RDGFrameCache.Normal значение GraphBuilder.RegisterExternalTexture(Normal)
134 Записывает в RDGFrameCache.Depth значение GraphBuilder.RegisterExternalTexture(Depth)
136 Возвращает RDGFrameCache
```

<a id="sym-276821"></a>

## FNFORDenoiser::FHistory::FHistory

Plugins/Experimental/NFORDenoise/Source/NFORDenoise/Private/NFORDenoise.cpp, строка 146 · function

```
FNFORDenoiser::FHistory::FHistory(const TCHAR * DebugName)
```

AST · строки 146–146

```
146 Инициализирует — : DebugName(DebugName)
146 Пустое тело функции.
```

<a id="sym-276822"></a>

## FNFORDenoiser::FHistory::~FHistory

Plugins/Experimental/NFORDenoise/Source/NFORDenoise/Private/NFORDenoise.cpp, строка 148 · function

```
FNFORDenoiser::FHistory::~FHistory()
```

AST · строки 148–150

```
149 Пустое тело функции.
```

<a id="sym-276823"></a>

## FNFORDenoiser::FHistory::GetDebugName

Plugins/Experimental/NFORDenoise/Source/NFORDenoise/Private/NFORDenoise.cpp, строка 152 · function

```
const TCHAR * FNFORDenoiser::FHistory::GetDebugName() const
```

AST · строки 152–152

```
152 Возвращает DebugName
```

<a id="sym-276824"></a>

## FNFORDenoiser::FHistory::AddFrame

Plugins/Experimental/NFORDenoise/Source/NFORDenoise/Private/NFORDenoise.cpp, строка 155 · function

```
void FNFORDenoiser::FHistory::AddFrame(FRDGBuilder & GraphBuilder,const FSceneView & View,const FInputs & Inputs)
```

AST · строки 155–214

```
157 Объявляет — const int NumFrames = NFORDenoise::GetFrameCount(View);
158 Если (NumFrames <= 0)
160   Завершает вызов без значения
163 Вызывает RDG_EVENT_SCOPE(GraphBuilder, "AddFrame")
165 Объявляет — FRDGFrameCache RDGFrameCache;
167 Если (FrameCaches.Num() < NumFrames)
169   Записывает в RDGFrameCache.Radiance значение GraphBuilder.CreateTexture( ApplyMemoryMode(Inputs.ColorTex->Desc), TEXT("NFOR.Radiance"), ERDGTextureFlags::MultiFrame)
171   Записывает в RDGFrameCache.RadianceVariance значение GraphBuilder.CreateTexture( ApplyMemoryMode(Inputs.VarianceTex->Desc), TEXT("NFOR.RadianceVariance"), ERDGTextureFlags::MultiFrame)
174   Записывает в RDGFrameCache.Albedo значение GraphBuilder.CreateTexture(Inputs.AlbedoTex->Desc, TEXT("NFOR.Albedo"), ERDGTextureFlags::MultiFrame)
175   Записывает в RDGFrameCache.Normal значение GraphBuilder.CreateTexture(Inputs.NormalTex->Desc, TEXT("NFOR.Normal"), ERDGTextureFlags::MultiFrame)
176   Записывает в RDGFrameCache.Depth значение GraphBuilder.CreateTexture(Inputs.DepthTex->Desc, TEXT("NFOR.Depth"), ERDGTextureFlags::MultiFrame)
178 Иначе
181   Цикл с условием — while (FrameCaches.Num() > NumFrames)
183     Вызывает FrameCaches.RemoveAt(0)
187   Объявляет — auto First = MoveTemp(FrameCaches[0]);
188   Вызывает FrameCaches.RemoveAt(0, 1, EAllowShrinking::No)
189   Вызывает FrameCaches.Add(MoveTemp(First))
190   Записывает в RDGFrameCache значение FrameCaches[NumFrames - 1].ToRGDResource(GraphBuilder, View)
193 Если (UseLowMemoryMode())
196   Вызывает NFORDenoise::AddCopyMirroredTexturePass(GraphBuilder, Inputs.ColorTex, RDGFrameCache.Radiance)
197   Вызывает NFORDenoise::AddCopyMirroredTexturePass(GraphBuilder, Inputs.VarianceTex, RDGFrameCache.RadianceVariance)
199 Иначе
201   Вызывает AddCopyTexturePass(GraphBuilder, Inputs.ColorTex, RDGFrameCache.Radiance)
202   Вызывает AddCopyTexturePass(GraphBuilder, Inputs.VarianceTex, RDGFrameCache.RadianceVariance)
205 Вызывает AddCopyTexturePass(GraphBuilder, Inputs.AlbedoTex, RDGFrameCache.Albedo)
206 Вызывает AddCopyTexturePass(GraphBuilder, Inputs.NormalTex, RDGFrameCache.Normal)
207 Вызывает AddCopyTexturePass(GraphBuilder, Inputs.DepthTex, RDGFrameCache.Depth)
209 Если (FrameCaches.Num() < NumFrames)
211   Объявляет — FExternalFrameCache FrameCache = RDGFrameCache.ToExternalResource(GraphBuilder, View);
212   Вызывает FrameCaches.Add(MoveTemp(FrameCache))
```

<a id="sym-276825"></a>

## FNFORDenoiser::FHistory::FetchFrames

Plugins/Experimental/NFORDenoise/Source/NFORDenoise/Private/NFORDenoise.cpp, строка 216 · function

```
void FNFORDenoiser::FHistory::FetchFrames(FRDGBuilder & GraphBuilder,const FSceneView & View,TArray<NFORDenoise::FRadianceDesc> & Radiances,TArray<NFORDenoise::FFeatureDesc> & FeatureDescs,bool bReverseOrder=true)
```

AST · строки 216–229

```
221 Объявляет — const int TotalCachedFrames = FrameCaches.Num();
222 Цикл — for (int i = 0; i < TotalCachedFrames; ++i)
224   Объявляет — int Index = bReverseOrder ? (TotalCachedFrames - i - 1) : i;
225   Объявляет — FExternalFrameCache& FrameCache = FrameCaches[Index];
226   Объявляет — FRDGFrameCache RDGFrameCache = FrameCache.ToRGDResource(GraphBuilder, View);
227   Вызывает RDGFrameCache.AppendToNFORBuffer(Radiances, FeatureDescs)
```

<a id="sym-276826"></a>

## FNFORDenoiser::FHistory::GetDepth

Plugins/Experimental/NFORDenoise/Source/NFORDenoise/Private/NFORDenoise.cpp, строка 231 · function

```
FRDGTextureRef FNFORDenoiser::FHistory::GetDepth(FRDGBuilder & GraphBuilder,int32 FrameIndex)
```

AST · строки 231–236

```
233 Вызывает check(FrameIndex >=0 && FrameIndex < Num())
234 Объявляет — TRefCountPtr<IPooledRenderTarget> Depth = FrameCaches[FrameIndex].Depth;
235 Возвращает Depth ? GraphBuilder.RegisterExternalTexture(Depth) : nullptr
```

<a id="sym-276827"></a>

## FNFORDenoiser::FHistory::Num

Plugins/Experimental/NFORDenoise/Source/NFORDenoise/Private/NFORDenoise.cpp, строка 238 · function

```
int32 FNFORDenoiser::FHistory::Num() const
```

Возвращает результат FrameCaches.Num без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 238–238

```
238 Возвращает FrameCaches.Num()
```

<a id="sym-276828"></a>

## FNFORDenoiser::~FNFORDenoiser

Plugins/Experimental/NFORDenoise/Source/NFORDenoise/Private/NFORDenoise.cpp, строка 246 · function

```
FNFORDenoiser::~FNFORDenoiser()
```

AST · строки 246–246

```
246 Пустое тело функции.
```

<a id="sym-276829"></a>

## FNFORDenoiser::GetDebugName

Plugins/Experimental/NFORDenoise/Source/NFORDenoise/Private/NFORDenoise.cpp, строка 248 · function

```
const TCHAR * FNFORDenoiser::GetDebugName() const
```

AST · строки 248–248

```
248 Возвращает *DebugName
```

<a id="sym-276830"></a>

## FNFORDenoiser::NeedVarianceTexture

Plugins/Experimental/NFORDenoise/Source/NFORDenoise/Private/NFORDenoise.cpp, строка 250 · function

```
bool FNFORDenoiser::NeedVarianceTexture() const
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 250–250

```
250 Возвращает true
```

<a id="sym-276831"></a>

## FNFORDenoiser::AddPasses

Plugins/Experimental/NFORDenoise/Source/NFORDenoise/Private/NFORDenoise.cpp, строка 252 · function

```
FOutputs FNFORDenoiser::AddPasses(FRDGBuilder & GraphBuilder,const FSceneView & View,const FInputs & Inputs) const
```

AST · строки 252–307

```
254 Вызывает AddCopyTexturePass(GraphBuilder,Inputs.ColorTex, Inputs.OutputTex)
256 Объявляет — FHistory* History = Inputs.PrevHistory.IsValid() ? reinterpret_cast<FHistory*>(Inputs.PrevHistory.GetReference()) : nullptr;
258 Если (!Inputs.VarianceTex)
260   Возвращает { History }
263 Объявляет — TUniquePtr<FHistory> CurHistory = MakeUnique<FHistory>(*DebugName);
264 Если (History)
266   Вызывает CurHistory.Reset(History)
269 Вызывает CurHistory->AddFrame(GraphBuilder, View, Inputs)
272 Объявляет — TArray<NFORDenoise::FFeatureDesc> Features;
273 Объявляет — TArray<NFORDenoise::FRadianceDesc> Radiances;
275 Вызывает CurHistory->FetchFrames(GraphBuilder, View, Radiances, Features)
278 Объявляет — const bool bDenoised = NFORDenoise::FilterMain( GraphBuilder, View, Radiances, Features, Inputs.OutputTex);
285 Вызывает UE_LOGF(LogNFORDenoise, Log, "Frame %d: %ls NumOfHistory = %d", Inputs.DenoisingFrameId, bDenoised ? TEXT("Denoised") : TEXT("Accumulating history"), CurHistory ? CurHistory->Num() : 0)
287 Объявляет — int32 NumberOfHistory = CurHistory->Num();
291 Объявляет — const bool bNeedToUpdateDepth = bDenoised && (NFORDenoise::GetFrameCount(View) > 1) && NFORDenoise::GetDenoisingFrameIndex(View, NumberOfHistory) > 0;
292 Если (bNeedToUpdateDepth)
295   Объявляет — int32 DenoisingDepthFrameIndex = NumberOfHistory - NFORDenoise::GetDenoisingFrameIndex(View,NumberOfHistory) - 1;
296   Если (DenoisingDepthFrameIndex >= 0)
298     Объявляет — const bool bAlphaOnly = true;
299     Объявляет — FRDGTextureRef DenoisingDepth = CurHistory->GetDepth(GraphBuilder, DenoisingDepthFrameIndex);
301     Вызывает AddCopyTexturePass(GraphBuilder, DenoisingDepth, Inputs.DepthTex)
306 Возвращает { CurHistory.Release() }
```

<a id="sym-276832"></a>

## FNFORDenoiser::AddMotionVectorPass

Plugins/Experimental/NFORDenoise/Source/NFORDenoise/Private/NFORDenoise.cpp, строка 309 · function

```
void FNFORDenoiser::AddMotionVectorPass(FRDGBuilder & GraphBuilder,const FSceneView & View,const FMotionVectorInputs & Inputs) const
```

Передаёт управление AddClearRenderTargetPass с аргументами GraphBuilder, Inputs.OutputTex, FLinearColor::Black. Сам вызов записан как отдельная инструкция.

AST · строки 309–312

```
311 Вызывает AddClearRenderTargetPass(GraphBuilder, Inputs.OutputTex, FLinearColor::Black)
```

<a id="sym-276833"></a>

## FNFORDenoiseModule::StartupModule

Plugins/Experimental/NFORDenoise/Source/NFORDenoise/Private/NFORDenoise.cpp, строка 318 · function

```
void FNFORDenoiseModule::StartupModule()
```

AST · строки 318–334

```
320 Вызывает UE_LOGF(LogNFORDenoise, Log, "NFORDenoise function starting up")
322 Объявляет — const TSharedPtr<IPlugin> Plugin = IPluginManager::Get().FindPlugin(TEXT("NFORDenoise"));
323 Если (Plugin.IsValid())
325   Объявляет — FString ModuleDir = Plugin->GetBaseDir();
326   Вызывает AddShaderSourceDirectoryMapping(TEXT("/NFORDenoise"), FPaths::Combine(ModuleDir, TEXT("/Shaders")))
328   Вызывает RegisterSpatialTemporalDenoiser(MakeUnique<FNFORDenoiser>(), TEXT("NFOR"))
330 Иначе
332   Вызывает UE_LOGF(LogNFORDenoise, Error, "Shaders directory not added. Failed to find NFORDenoise plugin")
```

<a id="sym-276834"></a>

## FNFORDenoiseModule::ShutdownModule

Plugins/Experimental/NFORDenoise/Source/NFORDenoise/Private/NFORDenoise.cpp, строка 336 · function

```
void FNFORDenoiseModule::ShutdownModule()
```

AST · строки 336–340

```
338 Вызывает UE_LOGF(LogNFORDenoise, Log, "NFORDenoise function shutting down")
339 Вызывает UnregisterDenoiser(TEXT("NFOR"))
```

<a id="sym-276835"></a>

## NFORDenoise::ShouldCompileNFORShadersForProject

Plugins/Experimental/NFORDenoise/Source/NFORDenoise/Private/NFORDenoiseCS.cpp, строка 276 · function

```
bool NFORDenoise::ShouldCompileNFORShadersForProject(EShaderPlatform ShaderPlatform)
```

AST · строки 276–285

```
278 Объявляет — static const IConsoleVariable* CVarPathTracing = IConsoleManager::Get().FindConsoleVariable(TEXT("r.PathTracing"));
279 Объявляет — const bool bSupportsPathTracing = CVarPathTracing ? CVarPathTracing->GetInt() != 0 : false;
281 Возвращает ShouldCompileRayTracingShadersForProject(ShaderPlatform) && FDataDrivenShaderPlatformInfo::GetSupportsPathTracing(ShaderPlatform) && bSupportsPathTracing && !IsMetalPlatform(ShaderPlatform)
```

<a id="sym-276836"></a>

## NFORDenoise::ShouldFeatureAddConstant

Plugins/Experimental/NFORDenoise/Source/NFORDenoise/Private/NFORDenoiseCS.cpp, строка 287 · function

```
bool NFORDenoise::ShouldFeatureAddConstant()
```

Возвращает результат CVarNFORFeatureAddConstant.GetValueOnRenderThread без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 287–290

```
289 Возвращает CVarNFORFeatureAddConstant.GetValueOnRenderThread()
```

<a id="sym-276837"></a>

## NFORDenoise::GetFeatureMaxAlbedoGrayscale

Plugins/Experimental/NFORDenoise/Source/NFORDenoise/Private/NFORDenoiseCS.cpp, строка 292 · function

```
float NFORDenoise::GetFeatureMaxAlbedoGrayscale()
```

Возвращает результат CVarNFORFeatureMaxAlbedoGreyscale.GetValueOnRenderThread без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 292–295

```
294 Возвращает CVarNFORFeatureMaxAlbedoGreyscale.GetValueOnRenderThread()
```

<a id="sym-276838"></a>

## NFORDenoise::GetFeatureMaxNormalLength

Plugins/Experimental/NFORDenoise/Source/NFORDenoise/Private/NFORDenoiseCS.cpp, строка 297 · function

```
float NFORDenoise::GetFeatureMaxNormalLength()
```

Возвращает результат CVarNFORFeatureMaxNormalLength.GetValueOnRenderThread без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 297–300

```
299 Возвращает CVarNFORFeatureMaxNormalLength.GetValueOnRenderThread()
```

<a id="sym-276839"></a>

## NFORDenoise::ShouldApplyFeatureFiltering

Plugins/Experimental/NFORDenoise/Source/NFORDenoise/Private/NFORDenoiseCS.cpp, строка 302 · function

```
bool NFORDenoise::ShouldApplyFeatureFiltering()
```

Возвращает результат CVarNFORFeatureFiltering.GetValueOnRenderThread без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 302–305

```
304 Возвращает CVarNFORFeatureFiltering.GetValueOnRenderThread()
```

<a id="sym-276840"></a>

## NFORDenoise::IsPreAlbedoDivideEnabled

Plugins/Experimental/NFORDenoise/Source/NFORDenoise/Private/NFORDenoiseCS.cpp, строка 307 · function

```
bool NFORDenoise::IsPreAlbedoDivideEnabled()
```

AST · строки 307–311

```
309 Объявляет — const bool bPredivideAlbedo = CVarNFORPredivideAlbedo.GetValueOnRenderThread() != 0;
310 Возвращает bPredivideAlbedo
```

<a id="sym-276841"></a>

## NFORDenoise::GetPreAlbedoDivideAlbedoOffset

Plugins/Experimental/NFORDenoise/Source/NFORDenoise/Private/NFORDenoiseCS.cpp, строка 313 · function

```
FLinearColor NFORDenoise::GetPreAlbedoDivideAlbedoOffset()
```

AST · строки 313–318

```
315 Объявляет — const float Offset = FMath::Max(1e-8, CVarNFORPredivideAlbedoOffset.GetValueOnRenderThread());
316 Объявляет — const float OffsetSky = FMath::Max(1e-8, CVarNFORPredivideAlbedoOffsetSky.GetValueOnRenderThread());
317 Возвращает FLinearColor(Offset, OffsetSky, 0.0f)
```

<a id="sym-276842"></a>

## NFORDenoise::GetFrameCount

Plugins/Experimental/NFORDenoise/Source/NFORDenoise/Private/NFORDenoiseCS.cpp, строка 320 · function

```
int32 NFORDenoise::GetFrameCount(const FSceneView & View)
```

AST · строки 320–328

```
322 Объявляет — int32 NumFrames = FMath::Clamp(1 + 2 * CVarNFORFrameCount.GetValueOnRenderThread(), 1, 7);
323 Если (!View.bIsOfflineRender)
325   Записывает в NumFrames значение 1
327 Возвращает NumFrames
```

<a id="sym-276843"></a>

## NFORDenoise::GetFrameCountCoundition

Plugins/Experimental/NFORDenoise/Source/NFORDenoise/Private/NFORDenoiseCS.cpp, строка 337 · function

```
EDenoiseFrameCountCondition NFORDenoise::GetFrameCountCoundition()
```

AST · строки 337–346

```
339 Объявляет — uint32 ConditionValue = CVarNFORFrameCountCondition.GetValueOnRenderThread();
340 Объявляет — EDenoiseFrameCountCondition Condition = EDenoiseFrameCountCondition::Any;
341 Если (ConditionValue != 0)
343   Записывает в Condition значение EDenoiseFrameCountCondition::Equal
345 Возвращает Condition
```

<a id="sym-276844"></a>

## NFORDenoise::GetDenoisingFrameIndex

Plugins/Experimental/NFORDenoise/Source/NFORDenoise/Private/NFORDenoiseCS.cpp, строка 348 · function

```
int32 NFORDenoise::GetDenoisingFrameIndex(const FSceneView & View,int32 NumberOfFrameInBuffer)
```

AST · строки 348–376

```
350 Объявляет — int32 TargetFrameCount = GetFrameCount(View);
351 Объявляет — int32 DenoisingFrameIndex = CVarNFORDenoisingFrameIndex.GetValueOnRenderThread();
352 Объявляет — int32 ResolvedSourceFrameIndex = INDEX_NONE;
353 Если (DenoisingFrameIndex < 0)
356   Если (NumberOfFrameInBuffer >= 0)
358     Записывает в ResolvedSourceFrameIndex значение (NumberOfFrameInBuffer > TargetFrameCount / 2) ? (TargetFrameCount / 2) : INDEX_NONE
360   Иначе
362     Записывает в ResolvedSourceFrameIndex значение TargetFrameCount / 2
365 Иначе
368   Записывает в ResolvedSourceFrameIndex значение FMath::Clamp(DenoisingFrameIndex, 0, TargetFrameCount - 1)
369   Если (NumberOfFrameInBuffer - 1 < ResolvedSourceFrameIndex)
371     Записывает в ResolvedSourceFrameIndex значение INDEX_NONE
375 Возвращает ResolvedSourceFrameIndex
```

<a id="sym-276845"></a>

## NFORDenoise::GetNumOfTiles

Plugins/Experimental/NFORDenoise/Source/NFORDenoise/Private/NFORDenoiseCS.cpp, строка 378 · function

```
int32 NFORDenoise::GetNumOfTiles(FIntPoint TextureSize)
```

AST · строки 378–391

```
380 Объявляет — int32 NumOfTile = CVarNFORNumOfTile.GetValueOnRenderThread();
381 Если (NumOfTile < 0)
385   Объявляет — const int32 MaxTextureSize = TextureSize.GetMax();
386   Объявляет — const int32 TileSize = FMath::Max(CVarNFORTileSize.GetValueOnRenderThread(), 100);
388   Записывает в NumOfTile значение MaxTextureSize / TileSize
390 Возвращает FMath::Clamp(NumOfTile, 1, 32)
```

<a id="sym-276846"></a>

## NFORDenoise::GetFeatureTileSizeDownScale

Plugins/Experimental/NFORDenoise/Source/NFORDenoise/Private/NFORDenoiseCS.cpp, строка 393 · function

```
int32 NFORDenoise::GetFeatureTileSizeDownScale()
```

AST · строки 393–396

```
395 Возвращает FMath::Max(CVarNFORTileFeatureTileCountDownScale.GetValueOnRenderThread(), 1)
```

<a id="sym-276847"></a>

## NFORDenoise::IsTileDebugEnabled

Plugins/Experimental/NFORDenoise/Source/NFORDenoise/Private/NFORDenoiseCS.cpp, строка 398 · function

```
bool NFORDenoise::IsTileDebugEnabled()
```

AST · строки 398–401

```
400 Возвращает CVarNFORTileDebug.GetValueOnRenderThread() > 0
```

<a id="sym-276848"></a>

## NFORDenoise::GetTileDebugIndex

Plugins/Experimental/NFORDenoise/Source/NFORDenoise/Private/NFORDenoiseCS.cpp, строка 403 · function

```
int32 NFORDenoise::GetTileDebugIndex()
```

Возвращает результат CVarNFORTileDebugIndex.GetValueOnRenderThread без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 403–406

```
405 Возвращает CVarNFORTileDebugIndex.GetValueOnRenderThread()
```

<a id="sym-276849"></a>

## NFORDenoise::GetRegressionDevice

Plugins/Experimental/NFORDenoise/Source/NFORDenoise/Private/NFORDenoiseCS.cpp, строка 415 · function

```
ERegressionDevice NFORDenoise::GetRegressionDevice()
```

AST · строки 415–421

```
417 Объявляет — const int32 RegressionDevice = FMath::Clamp(CVarNFORRegressionDevice.GetValueOnRenderThread(), static_cast<int32>(ERegressionDevice::CPU), static_cast<int32>(ERegressionDevice::MAX) - 1);
420 Возвращает static_cast<ERegressionDevice>(RegressionDevice)
```

<a id="sym-276850"></a>

## NFORDenoise::GetSamplingStep

Plugins/Experimental/NFORDenoise/Source/NFORDenoise/Private/NFORDenoiseCS.cpp, строка 423 · function

```
int32 NFORDenoise::GetSamplingStep(int32 NumberOfParameters,int32 TotalDataRecords)
```

AST · строки 423–431

```
425 Объявляет — int32 DataRatioToParameters = CVarNFORRegressionDataRatioToParameters.GetValueOnRenderThread();
426 Если (DataRatioToParameters < 1)
428   Возвращает 1
430 Возвращает FMath::Max(1, TotalDataRecords / (NumberOfParameters * DataRatioToParameters))
```

<a id="sym-276851"></a>

## NFORDenoise::GetLinearSolverDevice

Plugins/Experimental/NFORDenoise/Source/NFORDenoise/Private/NFORDenoiseCS.cpp, строка 440 · function

```
ELinearSolverDevice NFORDenoise::GetLinearSolverDevice()
```

AST · строки 440–446

```
442 Объявляет — const int32 LinearSolverDevice = FMath::Clamp(CVarNFORLinearSolverDevice.GetValueOnRenderThread(), static_cast<int32>(ELinearSolverDevice::CPU), static_cast<int32>(ELinearSolverDevice::MAX) - 1);
445 Возвращает static_cast<ELinearSolverDevice>(LinearSolverDevice)
```

<a id="sym-276852"></a>

## NFORDenoise::GetLinearSolverType

Plugins/Experimental/NFORDenoise/Source/NFORDenoise/Private/NFORDenoiseCS.cpp, строка 448 · function

```
RegressionKernel::FLinearSolverCS::ESolverType NFORDenoise::GetLinearSolverType()
```

AST · строки 448–455

```
450 Объявляет — const int32 LinearSolverType = FMath::Clamp(CVarNFORLinearSolverType.GetValueOnRenderThread(), 0, static_cast<int32>(RegressionKernel::FLinearSolverCS::ESolverType::MAX));
454 Возвращает static_cast<RegressionKernel::FLinearSolverCS::ESolverType>(LinearSolverType)
```

<a id="sym-276853"></a>

## NFORDenoise::GetLinearSolverTypeName

Plugins/Experimental/NFORDenoise/Source/NFORDenoise/Private/NFORDenoiseCS.cpp, строка 457 · function

```
const TCHAR * NFORDenoise::GetLinearSolverTypeName(RegressionKernel::FLinearSolverCS::ESolverType & SolverType)
```

AST · строки 457–467

```
459 Объявляет — static const TCHAR* const kEventNames[] = { TEXT("NewtonSchulz"), TEXT("Cholesky"), TEXT("NewtonCholesky"), TEXT("Fusion") };
465 Операция — static_assert(UE_ARRAY_COUNT(kEventNames) == (int32(RegressionKernel::FLinearSolverCS::ESolverType::MAX)+1), "Fix me");
466 Возвращает kEventNames[int32(SolverType)]
```

<a id="sym-276854"></a>

## NFORDenoise::GetLinearSolverCholeskyLambda

Plugins/Experimental/NFORDenoise/Source/NFORDenoise/Private/NFORDenoiseCS.cpp, строка 469 · function

```
float NFORDenoise::GetLinearSolverCholeskyLambda()
```

AST · строки 469–472

```
471 Возвращает FMath::Max(CVarNFORLinearSolverCholeskyLambda.GetValueOnRenderThread(),0)
```

<a id="sym-276855"></a>

## NFORDenoise::GetReconstructionType

Plugins/Experimental/NFORDenoise/Source/NFORDenoise/Private/NFORDenoiseCS.cpp, строка 475 · function

```
RegressionKernel::FReconstructSpatialTemporalImage::EReconstructionType NFORDenoise::GetReconstructionType(int32 CurrentFrameIndex,int32 DenoisingFrameIndex)
```

AST · строки 475–491

```
477 Объявляет — RegressionKernel::FReconstructSpatialTemporalImage::EReconstructionType ReconstructionType;
478 Записывает в ReconstructionType значение RegressionKernel::FReconstructSpatialTemporalImage::EReconstructionType::Gather
480 Если (CurrentFrameIndex == DenoisingFrameIndex)
482   Записывает в ReconstructionType значение RegressionKernel::FReconstructSpatialTemporalImage::EReconstructionType::Scatter
485 Если (CVarNFORReconstructionType.GetValueOnRenderThread() != 0)
487   Записывает в ReconstructionType значение RegressionKernel::FReconstructSpatialTemporalImage::EReconstructionType::Gather
490 Возвращает ReconstructionType
```

<a id="sym-276856"></a>

## NFORDenoise::GetReconstructionDebugFrameIndex

Plugins/Experimental/NFORDenoise/Source/NFORDenoise/Private/NFORDenoiseCS.cpp, строка 493 · function

```
int32 NFORDenoise::GetReconstructionDebugFrameIndex()
```

Возвращает результат CVarNFORReconstructionDebugFrameIndex.GetValueOnRenderThread без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 493–496

```
495 Возвращает CVarNFORReconstructionDebugFrameIndex.GetValueOnRenderThread()
```

<a id="sym-276857"></a>

## NFORDenoise::GetNonLocalMeanFeaturePatchSize

Plugins/Experimental/NFORDenoise/Source/NFORDenoise/Private/NFORDenoiseCS.cpp, строка 498 · function

```
int32 NFORDenoise::GetNonLocalMeanFeaturePatchSize()
```

AST · строки 498–501

```
500 Возвращает FMath::Clamp(CVarNFORNonLocalMeanFeaturePatchSize.GetValueOnRenderThread(), 0, 10)
```

<a id="sym-276858"></a>

## NFORDenoise::GetNonLocalMeanFeaturePatchDistance

Plugins/Experimental/NFORDenoise/Source/NFORDenoise/Private/NFORDenoiseCS.cpp, строка 503 · function

```
int32 NFORDenoise::GetNonLocalMeanFeaturePatchDistance()
```

AST · строки 503–506

```
505 Возвращает FMath::Clamp(CVarNFORNonLocalMeanFeaturePatchDistance.GetValueOnRenderThread(), 0, 30)
```

<a id="sym-276859"></a>

## NFORDenoise::GetNonLocalMeanRadiancePatchSize

Plugins/Experimental/NFORDenoise/Source/NFORDenoise/Private/NFORDenoiseCS.cpp, строка 508 · function

```
int32 NFORDenoise::GetNonLocalMeanRadiancePatchSize()
```

AST · строки 508–511

```
510 Возвращает FMath::Clamp(CVarNFORNonLocalMeanRadiancePatchSize.GetValueOnRenderThread(), 0, 10)
```

<a id="sym-276860"></a>

## NFORDenoise::GetNonLocalMeanRadiancePatchDistance

Plugins/Experimental/NFORDenoise/Source/NFORDenoise/Private/NFORDenoiseCS.cpp, строка 513 · function

```
int32 NFORDenoise::GetNonLocalMeanRadiancePatchDistance()
```

AST · строки 513–516

```
515 Возвращает FMath::Clamp(CVarNFORNonLocalMeanRadiancePatchDistance.GetValueOnRenderThread(), 0, 30)
```

<a id="sym-276861"></a>

## NFORDenoise::GetNonLocalMeanWeightLayout

Plugins/Experimental/NFORDenoise/Source/NFORDenoise/Private/NFORDenoiseCS.cpp, строка 518 · function

```
ENonLocalMeanWeightLayout NFORDenoise::GetNonLocalMeanWeightLayout()
```

AST · строки 518–526

```
520 Объявляет — const uint32 LayoutType = FMath::Clamp( CVarNFORNonLocalMeanWeightLayout.GetValueOnRenderThread(), 0, static_cast<uint32>(ENonLocalMeanWeightLayout::MAX) - 1 );
525 Возвращает static_cast<ENonLocalMeanWeightLayout>(LayoutType)
```

<a id="sym-276862"></a>

## NFORDenoise::GetNonLocalMeanSingleFrameWeightBufferSize

Plugins/Experimental/NFORDenoise/Source/NFORDenoise/Private/NFORDenoiseCS.cpp, строка 528 · function

```
int32 NFORDenoise::GetNonLocalMeanSingleFrameWeightBufferSize(FIntPoint Size,int32 NumOfWeightsPerPixel)
```

AST · строки 528–537

```
530 Объявляет — ENonLocalMeanWeightLayout NonLocalMeanWeightLayout = GetNonLocalMeanWeightLayout();
531 Объявляет — int32 NumOfElements = Size.X * Size.Y * NumOfWeightsPerPixel;
532 Если (NonLocalMeanWeightLayout == ENonLocalMeanWeightLayout::Float4xWxHxNumOfWeightsPerPixelByFloat4)
534   Записывает в NumOfElements значение Size.X * Size.Y * FMath::DivideAndRoundUp(NumOfWeightsPerPixel, 4) * 4
536 Возвращает NumOfElements
```

<a id="sym-276863"></a>

## NFORDenoise::GetNonLocalMeanWeightLayoutName

Plugins/Experimental/NFORDenoise/Source/NFORDenoise/Private/NFORDenoiseCS.cpp, строка 539 · function

```
const TCHAR * NFORDenoise::GetNonLocalMeanWeightLayoutName(ENonLocalMeanWeightLayout WeightLayout)
```

AST · строки 539–549

```
541 Объявляет — static const TCHAR* const kEventNames[] = { TEXT("Direct"), TEXT("Buffer(WeightxWxH)"), TEXT("Buffer(WxHxWeight)"), TEXT("Buffer(4xWxHx[Weight/4])") };
547 Операция — static_assert(UE_ARRAY_COUNT(kEventNames) == int32(ENonLocalMeanWeightLayout::MAX), "Fix me");
548 Возвращает kEventNames[int32(WeightLayout)]
```

<a id="sym-276864"></a>

## NFORDenoise::GetNonLocalMeanAtlasSize

Plugins/Experimental/NFORDenoise/Source/NFORDenoise/Private/NFORDenoiseCS.cpp, строка 551 · function

```
FIntPoint NFORDenoise::GetNonLocalMeanAtlasSize(FIntPoint Extent)
```

AST · строки 551–563

```
553 Объявляет — int32 AtlasSize = CVarNFORNonLocalMeanAtlasSize.GetValueOnRenderThread();
554 Если (AtlasSize <= 0)
556   Возвращает Extent
558 Иначе
560   Записывает в AtlasSize значение FMath::Max(Extent.GetMax(),AtlasSize)
561   Возвращает FIntPoint(AtlasSize,AtlasSize)
```

<a id="sym-276865"></a>

## NFORDenoise::ShouldNonLocalMeanUseAtlas

Plugins/Experimental/NFORDenoise/Source/NFORDenoise/Private/NFORDenoiseCS.cpp, строка 565 · function

```
bool NFORDenoise::ShouldNonLocalMeanUseAtlas()
```

Возвращает результат CVarNFORNonLocalMeanAtlas.GetValueOnRenderThread без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 565–568

```
567 Возвращает CVarNFORNonLocalMeanAtlas.GetValueOnRenderThread()
```

<a id="sym-276866"></a>

## NFORDenoise::GetNonLocalMeanAtlasType

Plugins/Experimental/NFORDenoise/Source/NFORDenoise/Private/NFORDenoiseCS.cpp, строка 570 · function

```
ENonLocalMeanAtlasType NFORDenoise::GetNonLocalMeanAtlasType()
```

AST · строки 570–584

```
572 Объявляет — const uint32 AtlasType = FMath::Clamp( CVarNFORNonLocalMeanAtlasType.GetValueOnRenderThread(), 0, static_cast<uint32>(ENonLocalMeanAtlasType::MAX)-1 );
577 Объявляет — ENonLocalMeanAtlasType NonLocalMeanAtlasType = static_cast<ENonLocalMeanAtlasType>(AtlasType);
579 Если (GetNonLocalMeanWeightLayout() == ENonLocalMeanWeightLayout::Float4xWxHxNumOfWeightsPerPixelByFloat4)
581   Записывает в NonLocalMeanAtlasType значение ENonLocalMeanAtlasType::TwoSymmetricPair
583 Возвращает NonLocalMeanAtlasType
```

<a id="sym-276867"></a>

## NFORDenoise::ShouldDenoiseAlpha

Plugins/Experimental/NFORDenoise/Source/NFORDenoise/Private/NFORDenoiseCS.cpp, строка 586 · function

```
bool NFORDenoise::ShouldDenoiseAlpha()
```

Возвращает результат CVarNFORDenoiseAlpha.GetValueOnRenderThread без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 586–589

```
588 Возвращает CVarNFORDenoiseAlpha.GetValueOnRenderThread()
```

<a id="sym-276868"></a>

## NFORDenoise::IsBandwidthSelectionEnabled

Plugins/Experimental/NFORDenoise/Source/NFORDenoise/Private/NFORDenoiseCS.cpp, строка 591 · function

```
bool NFORDenoise::IsBandwidthSelectionEnabled()
```

Возвращает результат CVarNFORBandwidthSelection.GetValueOnRenderThread без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 591–594

```
593 Возвращает CVarNFORBandwidthSelection.GetValueOnRenderThread()
```

<a id="sym-276869"></a>

## NFORDenoise::GetBandwidthsConfiguration

Plugins/Experimental/NFORDenoise/Source/NFORDenoise/Private/NFORDenoiseCS.cpp, строка 596 · function

```
TArray<float> NFORDenoise::GetBandwidthsConfiguration()
```

AST · строки 596–608

```
598 Объявляет — TArray<float> Bandwidths = { 0.5f, 1.0f };
600 Объявляет — float BandWidthOverride = FMath::Min(CVarNFORBandwidthSelectionBandwidth.GetValueOnRenderThread(), 1.0f);
601 Если (BandWidthOverride > 0)
603   Записывает в Bandwidths значение { BandWidthOverride }
607 Возвращает Bandwidths
```

<a id="sym-276870"></a>

## NFORDenoise::ShouldBandwidthSelectionMSEPreserveDetail

Plugins/Experimental/NFORDenoise/Source/NFORDenoise/Private/NFORDenoiseCS.cpp, строка 610 · function

```
bool NFORDenoise::ShouldBandwidthSelectionMSEPreserveDetail()
```

Возвращает результат CVarNFORBandwidthSelectionMSEPreserveDetail.GetValueOnRenderThread без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 610–613

```
612 Возвращает CVarNFORBandwidthSelectionMSEPreserveDetail.GetValueOnRenderThread()
```

<a id="sym-276871"></a>

## NFORDenoise::ShouldBandwidthSelectionMapPreserveDetail

Plugins/Experimental/NFORDenoise/Source/NFORDenoise/Private/NFORDenoiseCS.cpp, строка 615 · function

```
bool NFORDenoise::ShouldBandwidthSelectionMapPreserveDetail()
```

Возвращает результат CVarNFORBandwidthSelectionMapPreserveDetail.GetValueOnRenderThread без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 615–618

```
617 Возвращает CVarNFORBandwidthSelectionMapPreserveDetail.GetValueOnRenderThread()
```

<a id="sym-276872"></a>

## NFORDenoise::GetFeaturePixelFormat

Plugins/Experimental/NFORDenoise/Source/NFORDenoise/Private/NFORDenoiseCS.cpp, строка 621 · function

```
EPixelFormat NFORDenoise::GetFeaturePixelFormat()
```

AST · строки 621–633

```
623 Объявляет — EPixelFormat PixelFormat = PF_R32_FLOAT;
625 Если (GetRegressionDevice() != ERegressionDevice::CPU)
627   Если (CVarNFORNOnLocalMeanFeatureFormat.GetValueOnRenderThread() != 0)
629     Записывает в PixelFormat значение EPixelFormat::PF_R16F
632 Возвращает PixelFormat
```

<a id="sym-276873"></a>

## NFORDenoise::GetFeatureBytesPerElement

Plugins/Experimental/NFORDenoise/Source/NFORDenoise/Private/NFORDenoiseCS.cpp, строка 635 · function

```
uint32 NFORDenoise::GetFeatureBytesPerElement()
```

AST · строки 635–647

```
637 Объявляет — uint32 ByteSize = sizeof(float);
638 Если (GetRegressionDevice() != ERegressionDevice::CPU)
640   Если (CVarNFORNOnLocalMeanFeatureFormat.GetValueOnRenderThread() != 0)
642     Записывает в ByteSize значение sizeof(int16_t)
646 Возвращает ByteSize
```

<a id="sym-276874"></a>

## NFORDenoise::GetPreAlbedoDivideRecoverPhase

Plugins/Experimental/NFORDenoise/Source/NFORDenoise/Private/NFORDenoiseCS.cpp, строка 649 · function

```
EAlbedoDivideRecoverPhase NFORDenoise::GetPreAlbedoDivideRecoverPhase()
```

AST · строки 649–664

```
651 Объявляет — EAlbedoDivideRecoverPhase AlbedoDivideRecoverPhase = EAlbedoDivideRecoverPhase::Disabled;
652 Если (IsPreAlbedoDivideEnabled())
654   Если (CVarNFORAlbedoDivideRecoverPhase.GetValueOnRenderThread() == 0)
656     Записывает в AlbedoDivideRecoverPhase значение EAlbedoDivideRecoverPhase::Final
658   Иначе
660     Записывает в AlbedoDivideRecoverPhase значение EAlbedoDivideRecoverPhase::Each
663 Возвращает AlbedoDivideRecoverPhase
```

<a id="sym-276875"></a>

## NFORDenoise::AddMultiplyTextureRegionPass

Plugins/Experimental/NFORDenoise/Source/NFORDenoise/Private/NFORDenoiseCS.cpp, строка 719 · function

```
void NFORDenoise::AddMultiplyTextureRegionPass(FRDGBuilder & GraphBuilder,const FRDGTextureRef & SourceTexture,const FRDGTextureRef & TargetTexture,bool bForceMultiply,FIntPoint SourcePosition,FIntPoint TargetPosition,FIntPoint Size)
```

AST · строки 719–753

```
722 Записывает в Size значение Size == FIntPoint::ZeroValue ? SourceTexture->Desc.Extent : Size
723 Объявляет — FGlobalShaderMap* GlobalShaderMap = GetGlobalShaderMap(GMaxRHIFeatureLevel);
725 Операция — typedef FTextureMultiplyCS SHADER;
726 Объявляет — SHADER::FParameters* PassParameters = GraphBuilder.AllocParameters<SHADER::FParameters>();
728 Записывает в PassParameters->Source значение GraphBuilder.CreateSRV(FRDGTextureSRVDesc::Create(SourceTexture))
729 Записывает в PassParameters->RWTarget значение GraphBuilder.CreateUAV(TargetTexture)
730 Записывает в PassParameters->SourcePosition значение SourcePosition
731 Записывает в PassParameters->TargetPosition значение TargetPosition
732 Записывает в PassParameters->ForceOperation значение static_cast<int32>(bForceMultiply)
733 Записывает в PassParameters->Size значение Size
736 Объявляет — TShaderMapRef<SHADER> ComputeShader(GlobalShaderMap);
738 Вызывает FComputeShaderUtils::AddPass( GraphBuilder, RDG_EVENT_NAME("NFOR::AddMultiplyTextureRegionPass (%s [%d,%d] -> %s [%d,%d], size:%dx%d)", SourceTexture->Name, SourcePosition.X, SourcePosition.Y, TargetTexture->Name, TargetPosition.X, TargetPosition.Y, Size.X, Size.Y), ERDGPassFlags::Compute, ComputeShader, PassParameters, FComputeShaderUtils::GetGroupCount(Size, NON_LOCAL_MEAN_THREAD_GROUP_SIZE))
```

<a id="sym-276876"></a>

## NFORDenoise::AddDivideTextureRegionPass

Plugins/Experimental/NFORDenoise/Source/NFORDenoise/Private/NFORDenoiseCS.cpp, строка 755 · function

```
void NFORDenoise::AddDivideTextureRegionPass(FRDGBuilder & GraphBuilder,const FRDGTextureRef & SourceTexture,const FRDGTextureRef & TargetTexture,bool bForceDivide,FIntPoint SourcePosition,FIntPoint TargetPosition,FIntPoint Size)
```

AST · строки 755–789

```
758 Записывает в Size значение Size == FIntPoint::ZeroValue ? SourceTexture->Desc.Extent : Size
759 Объявляет — FGlobalShaderMap* GlobalShaderMap = GetGlobalShaderMap(GMaxRHIFeatureLevel);
761 Операция — typedef FTextureDivideCS SHADER;
762 Объявляет — SHADER::FParameters* PassParameters = GraphBuilder.AllocParameters<SHADER::FParameters>();
764 Записывает в PassParameters->Source значение GraphBuilder.CreateSRV(FRDGTextureSRVDesc::Create(SourceTexture))
765 Записывает в PassParameters->RWTarget значение GraphBuilder.CreateUAV(TargetTexture)
766 Записывает в PassParameters->SourcePosition значение SourcePosition
767 Записывает в PassParameters->TargetPosition значение TargetPosition
768 Записывает в PassParameters->ForceOperation значение static_cast<int32>(bForceDivide)
769 Записывает в PassParameters->Size значение Size
772 Объявляет — TShaderMapRef<SHADER> ComputeShader(GlobalShaderMap);
774 Вызывает FComputeShaderUtils::AddPass( GraphBuilder, RDG_EVENT_NAME("NFOR::AddDivideTextureRegionPass (%s [%d,%d] -> %s [%d,%d], size:%dx%d)", SourceTexture->Name, SourcePosition.X, SourcePosition.Y, TargetTexture->Name, TargetPosition.X, TargetPosition.Y, Size.X, Size.Y), ERDGPassFlags::Compute, ComputeShader, PassParameters, FComputeShaderUtils::GetGroupCount(Size, NON_LOCAL_MEAN_THREAD_GROUP_SIZE))
```

<a id="sym-276877"></a>

## NFORDenoise::AddAccumulateTextureRegionPass

Plugins/Experimental/NFORDenoise/Source/NFORDenoise/Private/NFORDenoiseCS.cpp, строка 791 · function

```
void NFORDenoise::AddAccumulateTextureRegionPass(FRDGBuilder & GraphBuilder,const FRDGTextureRef & SourceTexture,const FRDGTextureRef & TargetTexture,FIntPoint SourcePosition,FIntPoint TargetPosition,FIntPoint Size)
```

AST · строки 791–826

```
794 Записывает в Size значение Size == FIntPoint::ZeroValue ? SourceTexture->Desc.Extent : Size
795 Объявляет — FGlobalShaderMap* GlobalShaderMap = GetGlobalShaderMap(GMaxRHIFeatureLevel);
798 Операция — typedef FTextureAccumulateCS SHADER;
799 Объявляет — SHADER::FParameters* PassParameters = GraphBuilder.AllocParameters<SHADER::FParameters>();
801 Записывает в PassParameters->Source значение GraphBuilder.CreateSRV(FRDGTextureSRVDesc::Create(SourceTexture))
802 Записывает в PassParameters->RWTarget значение GraphBuilder.CreateUAV(TargetTexture)
803 Записывает в PassParameters->SourcePosition значение SourcePosition
804 Записывает в PassParameters->TargetPosition значение TargetPosition
805 Записывает в PassParameters->Size значение Size
808 Объявляет — TShaderMapRef<SHADER> ComputeShader(GlobalShaderMap);
810 Вызывает FComputeShaderUtils::AddPass( GraphBuilder, RDG_EVENT_NAME("NFOR::AddAccumulateTextureRegionPass (%s [%d,%d] -> %s [%d,%d], size:%dx%d)", SourceTexture->Name, SourcePosition.X, SourcePosition.Y, TargetTexture->Name, TargetPosition.X, TargetPosition.Y, Size.X, Size.Y), ERDGPassFlags::Compute, ComputeShader, PassParameters, FComputeShaderUtils::GetGroupCount(Size, NON_LOCAL_MEAN_THREAD_GROUP_SIZE))
```

<a id="sym-276878"></a>

## NFORDenoise::AddAccumulateConstantRegionPass

Plugins/Experimental/NFORDenoise/Source/NFORDenoise/Private/NFORDenoiseCS.cpp, строка 828 · function

```
void NFORDenoise::AddAccumulateConstantRegionPass(FRDGBuilder & GraphBuilder,const FLinearColor & ConstantValue,const FRDGTextureRef & TargetTexture,const FRDGTextureRef & Mask,FIntPoint SourcePosition,FIntPoint TargetPosition,FIntPoint Size)
```

AST · строки 828–866

```
831 Записывает в Size значение Size == FIntPoint::ZeroValue ? TargetTexture->Desc.Extent : Size
832 Объявляет — FGlobalShaderMap* GlobalShaderMap = GetGlobalShaderMap(GMaxRHIFeatureLevel);
833 Объявляет — const bool bUseMask = Mask != nullptr;
835 Операция — typedef FTextureAccumulateConstantCS SHADER;
836 Объявляет — SHADER::FParameters* PassParameters = GraphBuilder.AllocParameters<SHADER::FParameters>();
838 Записывает в PassParameters->RWTarget значение GraphBuilder.CreateUAV(TargetTexture)
839 Записывает в PassParameters->TargetPosition значение TargetPosition
840 Записывает в PassParameters->ConstantValue значение ConstantValue
841 Записывает в PassParameters->Size значение Size
842 Записывает в PassParameters->Mask значение bUseMask ? GraphBuilder.CreateSRV(Mask) : nullptr
845 Объявляет — SHADER::FPermutationDomain ComputeShaderPermutationVector;
846 Вызывает ComputeShaderPermutationVector.Set<SHADER::FDimensionAccumulateByMask>(bUseMask)
847 Объявляет — TShaderMapRef<SHADER> ComputeShader(GlobalShaderMap, ComputeShaderPermutationVector);
849 Вызывает FComputeShaderUtils::AddPass( GraphBuilder, RDG_EVENT_NAME("NFOR::AddAccumulateConstantRegionPass ([%.1f,%.1f,%.1f,%.1f] -> %s [%d,%d], size:%dx%d %s)", ConstantValue.R, ConstantValue.G, ConstantValue.B, ConstantValue.A, TargetTexture->Name, TargetPosition.X, TargetPosition.Y, Size.X, Size.Y, bUseMask ? TEXT("Masked") : TEXT("")), ERDGPassFlags::Compute, ComputeShader, PassParameters, FComputeShaderUtils::GetGroupCount(Size, NON_LOCAL_MEAN_THREAD_GROUP_SIZE))
```

<a id="sym-276879"></a>

## NFORDenoise::AddCopyMirroredTexturePass

Plugins/Experimental/NFORDenoise/Source/NFORDenoise/Private/NFORDenoiseCS.cpp, строка 868 · function

```
void NFORDenoise::AddCopyMirroredTexturePass(FRDGBuilder & GraphBuilder,const FRDGTextureRef & SourceTexture,const FRDGTextureRef & TargetTexture,FIntPoint SourcePosition,FIntPoint TargetPosition,FIntPoint Size,bool bAlphaOnly)
```

AST · строки 868–906

```
871 Объявляет — const FIntPoint CopySize = Size == FIntPoint::ZeroValue ? TargetTexture->Desc.Extent : Size;
873 Операция — typedef FCopyTexturePS SHADER;
875 Объявляет — SHADER::FParameters* PassParameters = GraphBuilder.AllocParameters<SHADER::FParameters>();
877 Записывает в PassParameters->Source значение GraphBuilder.CreateSRV(FRDGTextureSRVDesc::Create(SourceTexture))
878 Записывает в PassParameters->SourceOffset значение SourcePosition
879 Записывает в PassParameters->TextureSize значение SourceTexture->Desc.Extent
880 Записывает в PassParameters->RenderTargets[0] значение FRenderTargetBinding(TargetTexture, ERenderTargetLoadAction::ENoAction)
883 Объявляет — const FIntRect ViewRect(TargetPosition, TargetPosition + CopySize);
885 Объявляет — FGlobalShaderMap* ShaderMap = GetGlobalShaderMap(GMaxRHIFeatureLevel);
886 Объявляет — TShaderMapRef<FCopyTexturePS> PixelShader(ShaderMap);
888 Объявляет — FRHIBlendState* BlendState = TStaticBlendState<CW_RGBA, BO_Add, BF_One, BF_Zero, BO_Add, BF_One, BF_Zero>::GetRHI();
889 Если (bAlphaOnly)
891   Записывает в BlendState значение TStaticBlendState<CW_RGBA, BO_Add, BF_Zero, BF_One, BO_Add, BF_One, BF_Zero>::GetRHI()
894 Вызывает FPixelShaderUtils::AddFullscreenPass( GraphBuilder, ShaderMap, RDG_EVENT_NAME("CopyTexture (%s -> %s,Mirrored%s)", SourceTexture->Name, TargetTexture->Name, bAlphaOnly ? TEXT(" AlphaOnly") : TEXT("")), PixelShader, PassParameters, ViewRect, BlendState )
```

<a id="sym-276880"></a>

## NFORDenoise::AddCopyMirroredTexturePass

Plugins/Experimental/NFORDenoise/Source/NFORDenoise/Private/NFORDenoiseCS.cpp, строка 908 · function

```
void NFORDenoise::AddCopyMirroredTexturePass(FRDGBuilder & GraphBuilder,const FRDGTextureRef & SourceTexture,const FRDGTextureRef & TargetTexture,int32 Channel,ETextureCopyType CopyType,FIntPoint SourcePosition,FIntPoint TargetPosition,FIntPoint Size)
```

AST · строки 908–950

```
911 Объявляет — const FIntPoint CopySize = Size == FIntPoint::ZeroValue ? TargetTexture->Desc.Extent : Size;
913 Объявляет — FGlobalShaderMap* ShaderMap = GetGlobalShaderMap(GMaxRHIFeatureLevel);
915 Операция — typedef FCopyTextureSingleChannelCS SHADER;
916 Объявляет — SHADER::FParameters* PassParameters = GraphBuilder.AllocParameters<SHADER::FParameters>();
918 Записывает в PassParameters->CopySource значение GraphBuilder.CreateSRV(FRDGTextureSRVDesc::Create(SourceTexture))
919 Записывает в PassParameters->RWCopyTarget значение GraphBuilder.CreateUAV(TargetTexture)
920 Записывает в PassParameters->SourceOffset значение SourcePosition
921 Записывает в PassParameters->TargetOffset значение TargetPosition
922 Записывает в PassParameters->CopySize значение CopySize
923 Записывает в PassParameters->Channel значение Channel
924 Записывает в PassParameters->TextureSize значение SourceTexture->Desc.Extent
927 Объявляет — SHADER::FPermutationDomain PermutationDomainVector;
929 Вызывает PermutationDomainVector.Set<SHADER::FDimTextureCopyType>(CopyType)
932 Объявляет — TShaderMapRef<SHADER> ComputeShader(ShaderMap, PermutationDomainVector);
934 Вызывает FComputeShaderUtils::AddPass( GraphBuilder, RDG_EVENT_NAME("CopyTextureCS (%s [%d,%d] -> %s [%d,%d], size:%dx%d, c=%d)", SourceTexture->Name, SourcePosition.X, SourcePosition.Y, TargetTexture->Name, TargetPosition.X, TargetPosition.Y, CopySize.X, CopySize.Y, Channel), ERDGPassFlags::Compute, ComputeShader, PassParameters, FComputeShaderUtils::GetGroupCount(CopySize, NON_LOCAL_MEAN_THREAD_GROUP_SIZE))
```

<a id="sym-276881"></a>

## NFORDenoise::AddNormalizeRadianceVariancePass

Plugins/Experimental/NFORDenoise/Source/NFORDenoise/Private/NFORDenoiseCS.cpp, строка 952 · function

```
void NFORDenoise::AddNormalizeRadianceVariancePass(FRDGBuilder & GraphBuilder,const FRDGTextureRef & Albedo,const FRDGTextureRef & RadianceVariance)
```

AST · строки 952–976

```
954 Объявляет — FIntPoint Size = RadianceVariance->Desc.Extent;
955 Операция — typedef FNormalizeRadianceVarianceByAlbedoCS SHADER;
956 Объявляет — SHADER::FParameters* PassParameters = GraphBuilder.AllocParameters<SHADER::FParameters>();
958 Записывает в PassParameters->Albedo значение GraphBuilder.CreateSRV(FRDGTextureSRVDesc::Create(Albedo))
959 Записывает в PassParameters->RWRadianceVariance значение GraphBuilder.CreateUAV(RadianceVariance)
960 Записывает в PassParameters->Size значение Size
963 Объявляет — TShaderMapRef<SHADER> ComputeShader(GetGlobalShaderMap(GMaxRHIFeatureLevel));
965 Вызывает FComputeShaderUtils::AddPass( GraphBuilder, RDG_EVENT_NAME("NFOR::AddNormalizeRadianceVariancePass (%s.RadianceVariance / %s, size:%dx%d)", RadianceVariance->Name, Albedo->Name, Size.X, Size.Y), ERDGPassFlags::Compute, ComputeShader, PassParameters, FComputeShaderUtils::GetGroupCount(Size, NON_LOCAL_MEAN_THREAD_GROUP_SIZE))
```

<a id="sym-276882"></a>

## NFORDenoise::GetPreAlbedoDivideMask

Plugins/Experimental/NFORDenoise/Source/NFORDenoise/Private/NFORDenoiseCS.cpp, строка 980 · function

```
FRDGTextureRef NFORDenoise::GetPreAlbedoDivideMask(FRDGBuilder & GraphBuilder,const FSceneView & View,const FRDGTextureRef & Normal,const FRDGTextureRef & NormalVariance)
```

AST · строки 980–1009

```
982 Объявляет — FRDGTextureDesc Desc = Normal->Desc;
983 Записывает в Desc.Format значение PF_R8_UINT
984 Объявляет — FRDGTextureRef MaskTexture = GraphBuilder.CreateTexture(Desc, TEXT("NFOR.MaskTexture"));
986 Операция — typedef FClassifyPreAlbedoDivideMaskIdCS SHADER;
987 Объявляет — SHADER::FParameters* PassParameters = GraphBuilder.AllocParameters<SHADER::FParameters>();
989 Записывает в PassParameters->Normal значение GraphBuilder.CreateSRV(Normal)
990 Записывает в PassParameters->NormalVariance значение GraphBuilder.CreateSRV(NormalVariance)
991 Записывает в PassParameters->TextureSize значение Desc.Extent
992 Записывает в PassParameters->RWMask значение GraphBuilder.CreateUAV(MaskTexture)
995 Объявляет — TShaderMapRef<SHADER> ComputeShader(GetGlobalShaderMap(GMaxRHIFeatureLevel));
997 Вызывает FComputeShaderUtils::AddPass( GraphBuilder, RDG_EVENT_NAME("NFOR::ClassifyPreAlbedoDivideMaskIdCS (size:%dx%d)", Desc.Extent.X, Desc.Extent.Y), ERDGPassFlags::Compute, ComputeShader, PassParameters, FComputeShaderUtils::GetGroupCount(Desc.Extent, NON_LOCAL_MEAN_THREAD_GROUP_SIZE))
1008 Возвращает MaskTexture
```

<a id="sym-276883"></a>

## NFORDenoise::AddAdjustFeatureRangePass

Plugins/Experimental/NFORDenoise/Source/NFORDenoise/Private/NFORDenoiseCS.cpp, строка 1011 · function

```
void NFORDenoise::AddAdjustFeatureRangePass(FRDGBuilder & GraphBuilder,const FFeatureDesc & FeatureDesc,float MaxValue)
```

AST · строки 1011–1050

```
1013 Вызывает checkf(FeatureDesc.Data.NumOfChannel == 4, TEXT("Only feature with 4 channels can be adjusted"))
1014 Вызывает checkf(FeatureDesc.VarianceType != EVarianceType::Colored, TEXT("Feature variance of type EVarianceType::Colored cannot be adjusted"))
1016 Если (MaxValue <= 0)
1018   Завершает вызов без значения
1021 Объявляет — FIntPoint Size = FeatureDesc.Data.Image->Desc.Extent;
1022 Операция — typedef FAdjustFeatureRangeCS SHADER;
1023 Объявляет — SHADER::FParameters* PassParameters = GraphBuilder.AllocParameters<SHADER::FParameters>();
1025 Записывает в PassParameters->RWImage значение GraphBuilder.CreateUAV(FeatureDesc.Data.Image)
1026 Записывает в PassParameters->RWImageVariance значение GraphBuilder.CreateUAV(FeatureDesc.Variance.Image)
1027 Записывает в PassParameters->Size значение Size
1028 Записывает в PassParameters->VarianceChannelOffset значение FeatureDesc.Variance.ChannelOffset
1029 Записывает в PassParameters->MaxValue значение MaxValue
1032 Объявляет — SHADER::FPermutationDomain ComputeShaderPermutationVector;
1034 Вызывает ComputeShaderPermutationVector.Set<SHADER::FDimensionVarianceType>(FeatureDesc.VarianceType)
1037 Объявляет — TShaderMapRef<SHADER> ComputeShader(GetGlobalShaderMap(GMaxRHIFeatureLevel), ComputeShaderPermutationVector);
1039 Вызывает FComputeShaderUtils::AddPass( GraphBuilder, RDG_EVENT_NAME("NFOR::AddAdjustFeatureRangePass (%s, MaxValue=%.2f, size:%dx%d)", FeatureDesc.Data.Image->Name, MaxValue, Size.X, Size.Y), ERDGPassFlags::Compute, ComputeShader, PassParameters, FComputeShaderUtils::GetGroupCount(Size, NON_LOCAL_MEAN_THREAD_GROUP_SIZE))
```

<a id="sym-276884"></a>

## NFORDenoise::GetNonLocalMeanParameters

Plugins/Experimental/NFORDenoise/Source/NFORDenoise/Private/NFORDenoiseCS.cpp, строка 1054 · function

```
FNonLocalMeanParameters NFORDenoise::GetNonLocalMeanParameters(int32 PatchSize,int32 PatchDistance,float Bandwidth)
```

AST · строки 1054–1062

```
1056 Объявляет — FNonLocalMeanParameters NonLocalMeanParameters;
1057 Записывает в NonLocalMeanParameters.PatchSize значение PatchSize
1058 Записывает в NonLocalMeanParameters.PatchDistance значение PatchDistance
1059 Записывает в NonLocalMeanParameters.Bandwidth значение Bandwidth
1061 Возвращает NonLocalMeanParameters
```

<a id="sym-276885"></a>

## NFORDenoise::GetFeatureNonLocalMeanParameters

Plugins/Experimental/NFORDenoise/Source/NFORDenoise/Private/NFORDenoiseCS.cpp, строка 1064 · function

```
FNonLocalMeanParameters NFORDenoise::GetFeatureNonLocalMeanParameters(float Bandwidth)
```

AST · строки 1064–1070

```
1066 Объявляет — const int32 PatchSize = GetNonLocalMeanFeaturePatchSize();
1067 Объявляет — const int32 PatchDistance = GetNonLocalMeanFeaturePatchDistance();
1069 Возвращает GetNonLocalMeanParameters(PatchSize, PatchDistance, Bandwidth)
```

<a id="sym-276886"></a>

## NFORDenoise::GetWeightLayoutPixelFormat

Plugins/Experimental/NFORDenoise/Source/NFORDenoise/Private/NFORDenoiseCS.cpp, строка 1072 · function

```
EPixelFormat NFORDenoise::GetWeightLayoutPixelFormat(ENonLocalMeanWeightLayout WeightLayout)
```

AST · строки 1072–1081

```
1074 Объявляет — EPixelFormat DefaultFormat = PF_R32_FLOAT;
1075 Если (WeightLayout == ENonLocalMeanWeightLayout::Float4xWxHxNumOfWeightsPerPixelByFloat4)
1077   Записывает в DefaultFormat значение PF_A32B32G32R32F
1080 Возвращает DefaultFormat
```

<a id="sym-276887"></a>

## NFORDenoise::ApplyNonLocalMeanFilter

Plugins/Experimental/NFORDenoise/Source/NFORDenoise/Private/NFORDenoiseCS.cpp, строка 1083 · function

```
void NFORDenoise::ApplyNonLocalMeanFilter(FRDGBuilder & GraphBuilder,const FNonLocalMeanParameters & NonLocalMeanParameters,const FNFORTextureDesc & Texture,const FNFORTextureDesc & Variance,EVarianceType VarianceType,const FRDGTextureRef & FilteredTexture,const FNonLocalMeanWeightDesc & WeightBufferDesc)
```

AST · строки 1083–1143

```
1092 Объявляет — FGlobalShaderMap* GlobalShaderMap = GetGlobalShaderMap(GMaxRHIFeatureLevel);
1093 Объявляет — FIntPoint TextureSize = Texture.Image->Desc.Extent;
1094 Объявляет — const FRDGTextureRef VarianceTexture = Variance.Image ? Variance.Image : GSystemTextures.GetBlackDummy(GraphBuilder);
1095 Объявляет — bool bUseWeightBuffer = WeightBufferDesc.WeightBuffer && WeightBufferDesc.WeightLayout != ENonLocalMeanWeightLayout::None;
1096 Объявляет — ENonLocalMeanWeightLayout WeightLayout = bUseWeightBuffer ? WeightBufferDesc.WeightLayout : ENonLocalMeanWeightLayout::None;
1097 Объявляет — FIntRect FilteringRegion = bUseWeightBuffer ? WeightBufferDesc.Region : FIntRect(FIntPoint::ZeroValue, TextureSize);
1099 Операция — typedef FNonLocalMeanFilteringCS SHADER;
1101 Объявляет — SHADER::FParameters* PassParameters = GraphBuilder.AllocParameters<SHADER::FParameters>();
1103 Записывает в PassParameters->NLMParams значение NonLocalMeanParameters
1104 Записывает в PassParameters->Image значение GraphBuilder.CreateSRV(FRDGTextureSRVDesc::Create(Texture.Image))
1105 Записывает в PassParameters->Variance значение GraphBuilder.CreateSRV(FRDGTextureSRVDesc::Create(VarianceTexture))
1106 Записывает в PassParameters->TextureSize значение TextureSize
1107 Записывает в PassParameters->VarianceChannelOffset значение Variance.ChannelOffset
1108 Записывает в PassParameters->DenoisingChannelCount значение Texture.ChannelCount
1109 Записывает в PassParameters->DenoisedImage значение GraphBuilder.CreateUAV(FRDGTextureUAVDesc(FilteredTexture))
1110 Записывает в PassParameters->FilteringRegion значение FilteringRegion
1112 Если (bUseWeightBuffer)
1114   Записывает в PassParameters->NonLocalMeanWeights значение GraphBuilder.CreateSRV(FRDGBufferSRVDesc(WeightBufferDesc.WeightBuffer, GetWeightLayoutPixelFormat(WeightLayout)))
1119 Объявляет — SHADER::FPermutationDomain ComputeShaderPermutationVector;
1121 Вызывает ComputeShaderPermutationVector.Set<SHADER::FDimensionVarianceType>(VarianceType)
1122 Вызывает ComputeShaderPermutationVector.Set<SHADER::FDimensionUseGuide>(false)
1123 Вызывает ComputeShaderPermutationVector.Set<SHADER::FDimensionImageChannelCount>(Texture.NumOfChannel)
1124 Вызывает ComputeShaderPermutationVector.Set<SHADER::FDimPreAlbedoDivide>(GetPreAlbedoDivideRecoverPhase())
1125 Вызывает ComputeShaderPermutationVector.Set<SHADER::FDimWeightLayout>(WeightLayout)
1128 Объявляет — TShaderMapRef<SHADER> ComputeShader(GlobalShaderMap, ComputeShaderPermutationVector);
1130 Объявляет — FIntPoint FilteringSize = FilteringRegion.Size();
1132 Вызывает FComputeShaderUtils::AddPass( GraphBuilder, RDG_EVENT_NAME("NFOR::FeatureFiltering(%s, %s Dim=%d,%d)", Texture.Image->Name, GetNonLocalMeanWeightLayoutName(WeightLayout), FilteringSize.X, FilteringSize.Y), ERDGPassFlags::Compute, ComputeShader, PassParameters, FComputeShaderUtils::GetGroupCount(FilteringSize, NON_LOCAL_MEAN_THREAD_GROUP_SIZE))
```

<a id="sym-276888"></a>

## NFORDenoise::GetNLMWeigthsWithAtlas

Plugins/Experimental/NFORDenoise/Source/NFORDenoise/Private/NFORDenoiseCS.cpp, строка 1145 · function

```
void NFORDenoise::GetNLMWeigthsWithAtlas(FRDGBuilder & GraphBuilder,const FSceneView & View,const FRadianceDesc & SourceRadiance,const FRadianceDesc & TargetRadiance,const FNonLocalMeanWeightDesc & NonLocalMeanWeightDesc,const FNonLocalMeanParameters & NonLocalMeanParameters)
```

AST · строки 1145–1391

```
1153 Объявляет — const int32 SearchingPatchSize = (NonLocalMeanParameters.PatchDistance * 2 + 1);
1154 Объявляет — const int32 NumberOfWeightsPerPixel = SearchingPatchSize * SearchingPatchSize;
1155 Объявляет — const FIntPoint TextureSize = SourceRadiance.Data.Image->Desc.Extent;
1157 Объявляет — const bool bShouldUseLocalBuffer = NonLocalMeanWeightDesc.WeightLayout != ENonLocalMeanWeightLayout::Float4xWxHxNumOfWeightsPerPixelByFloat4;
1158 Объявляет — const bool bSeparateSourceTarget = (SourceRadiance.Data.Image != TargetRadiance.Data.Image)|| !bShouldUseLocalBuffer;
1160 Объявляет — const FIntRect SeparableFilteringRegion = NonLocalMeanWeightDesc.Region.Inner(-(NonLocalMeanParameters.PatchDistance + NonLocalMeanParameters.PatchSize));
1161 Объявляет — const FIntPoint SeparableFilteringExtent = SeparableFilteringRegion.Size();
1162 Объявляет — const FIntPoint WeightQueryRegionExtent = NonLocalMeanWeightDesc.Region.Inner(-(NonLocalMeanParameters.PatchDistance)).Size();
1165 Объявляет — const FIntPoint NLMWeightAtlasExtent = GetNonLocalMeanAtlasSize(SeparableFilteringExtent);
1166 Объявляет — const FIntVector DispatchTileVector = FIntVector( FMath::DivideAndRoundDown(NLMWeightAtlasExtent.X, SeparableFilteringExtent.X), FMath::DivideAndRoundDown(NLMWeightAtlasExtent.Y, SeparableFilteringExtent.Y), 1);
1170 Объявляет — const int32 HalfOffsetSearchCount = (NumberOfWeightsPerPixel / 2 + 1);
1171 Объявляет — const int32 DispatchTileCount = DispatchTileVector.X * DispatchTileVector.Y;
1173 Объявляет — const ENonLocalMeanAtlasType NonLocalMeanAtlasType = GetNonLocalMeanAtlasType();
1174 Объявляет — const int32 NumSymmetricPairsPerPixel = static_cast<int32>(NonLocalMeanAtlasType) + 1;
1175 Объявляет — const int32 SingleDispatchOffsetSearchCount = DispatchTileCount * NumSymmetricPairsPerPixel;
1176 Объявляет — const int32 NumOfDispatch = FMath::DivideAndRoundUp(HalfOffsetSearchCount, SingleDispatchOffsetSearchCount);
1179 Объявляет — FRDGTextureDesc NLMWeightAtlasDesc = SourceRadiance.Data.Image->Desc;
1180 Объявляет — int32 NonLocalMeanWeightsBytesPerElement = 0;
1182 Записывает в NLMWeightAtlasDesc.Extent значение NLMWeightAtlasExtent
1183 Выбор ветви — switch (NonLocalMeanAtlasType)
1185   Ветка ENonLocalMeanAtlasType::OneSymmetricPair
1186     Записывает в NLMWeightAtlasDesc.Format значение PF_G32R32F
1187     Записывает в NonLocalMeanWeightsBytesPerElement значение 2 * sizeof(float)
1188     Выходит из ближайшего цикла или switch — break;
1189   Ветка ENonLocalMeanAtlasType::TwoSymmetricPair
1190   Ветка default
1191     Записывает в NonLocalMeanWeightsBytesPerElement значение 4 * sizeof(float)
1192     Записывает в NLMWeightAtlasDesc.Format значение PF_A32B32G32R32F
1193     Выходит из ближайшего цикла или switch — break;
1197 Объявляет — FRDGTextureRef NLMWeightAtlas[2] = { GraphBuilder.CreateTexture(NLMWeightAtlasDesc, TEXT("NFOR.NLMWeightAtlas0")), GraphBuilder.CreateTexture(NLMWeightAtlasDesc, TEXT("NFOR.NLMWeightAtlas1")) };
1202 Объявляет — const int32 TotalNumTilesToFill = FMath::DivideAndRoundUp(HalfOffsetSearchCount, NumSymmetricPairsPerPixel);
1203 Объявляет — FRDGBufferRef NonLocalMeanWeights = nullptr;
1204 Если (bShouldUseLocalBuffer)
1206   Объявляет — size_t NonLocalMeanWeightsCount = NumSymmetricPairsPerPixel * (WeightQueryRegionExtent.X * WeightQueryRegionExtent.Y) * TotalNumTilesToFill;
1207   Объявляет — FRDGBufferDesc NonLocalMeanWeightsDesc = FRDGBufferDesc::CreateBufferDesc(NonLocalMeanWeightsBytesPerElement, NonLocalMeanWeightsCount);
1208   Записывает в NonLocalMeanWeights значение GraphBuilder.CreateBuffer(NonLocalMeanWeightsDesc, TEXT("NFOR.NonLocalMeanWeights"))
1210 Иначе
1212   Записывает в NonLocalMeanWeights значение NonLocalMeanWeightDesc.WeightBuffer
1222 Операция — struct FSeperableFilterPassInfo { const TCHAR* PassName; FRDGTextureRef Input; FRDGTextureRef Output; FIntPoint GroupCountXY; FNonLocalMeanSeperableFilterPatchSqauredDistanceCS::ESeperablePassType SeperablePassType; }
1231 Объявляет — const int NumOfSeperablePass = 2;
1235 Объявляет — const FSeperableFilterPassInfo SeperableFilterPassInfo[NumOfSeperablePass] = { { TEXT("NFOR::SeperableHorizontal"), NLMWeightAtlas[0], NLMWeightAtlas[1], FIntPoint(SeparableFilteringExtent.X, SeparableFilteringExtent.Y), FNonLocalMeanSeperableFilterPatchSqauredDistanceCS::ESeperablePassType::Horizontal}, //Separable horizontal { TEXT("NFOR::SeperableVertical"), NLMWeightAtlas[1], nullptr, FIntPoint(WeightQueryRegionExtent.X, WeightQueryRegionExtent.Y), FNonLocalMeanSeperableFilterPatchSqauredDistanceCS::ESeperablePassType::Vertical}, //Separable Vertical };
1243 Цикл — for (int32 DispatchId = 0; DispatchId < NumOfDispatch; ++DispatchId)
1245   Объявляет — const int32 NumSymmetricPairsPerDispatch = SingleDispatchOffsetSearchCount - FMath::Max((DispatchId + 1) * SingleDispatchOffsetSearchCount - HalfOffsetSearchCount, 0);
1246   Объявляет — const int32 NumOfTilesToFillThisDispatch = FMath::DivideAndRoundUp(NumSymmetricPairsPerDispatch, NumSymmetricPairsPerPixel);
1247   Объявляет — const FIntVector DispatchRegionSize = FIntVector(SeparableFilteringExtent.X, SeparableFilteringExtent.Y, NumOfTilesToFillThisDispatch);
1249   Объявляет — FNonLocalMeanWeightAtlasDispatchParameters NLMWeightAtlasDispatchParameters;
1251   Записывает в NLMWeightAtlasDispatchParameters.DispatchId значение DispatchId
1252   Записывает в NLMWeightAtlasDispatchParameters.DispatchTileSize значение FIntPoint(DispatchTileVector.X, DispatchTileVector.Y)
1253   Записывает в NLMWeightAtlasDispatchParameters.DispatchTileCount значение DispatchTileCount
1254   Записывает в NLMWeightAtlasDispatchParameters.SeparableFilteringRegion значение SeparableFilteringRegion
1255   Записывает в NLMWeightAtlasDispatchParameters.DispatchRegionSize значение DispatchRegionSize
1260   Операция — typedef FNonLocalMeanGetSqauredDistanceToAtlasCS SHADER;
1262   Объявляет — SHADER::FParameters* PassParameters = GraphBuilder.AllocParameters<SHADER::FParameters>();
1264   Записывает в PassParameters->CommonParameters.NLMParams значение NonLocalMeanParameters
1265   Записывает в PassParameters->NLMWeightAtlasDispatchParameters значение NLMWeightAtlasDispatchParameters
1266   Записывает в PassParameters->CommonParameters.Image значение GraphBuilder.CreateSRV(FRDGTextureSRVDesc::Create(SourceRadiance.Data.Image))
1267   Записывает в PassParameters->CommonParameters.Variance значение GraphBuilder.CreateSRV(FRDGTextureSRVDesc::Create(SourceRadiance.Variance.Image))
1268   Записывает в PassParameters->CommonParameters.TextureSize значение TextureSize
1269   Записывает в PassParameters->CommonParameters.VarianceChannelOffset значение SourceRadiance.Variance.ChannelOffset
1271   Если (bSeparateSourceTarget)
1273     Записывает в PassParameters->TargetImage значение GraphBuilder.CreateSRV(FRDGTextureSRVDesc::Create(TargetRadiance.Data.Image))
1274     Записывает в PassParameters->TargetVariance значение GraphBuilder.CreateSRV(FRDGTextureSRVDesc::Create(TargetRadiance.Variance.Image))
1276   Записывает в PassParameters->RWNLMWeightAtlas значение GraphBuilder.CreateUAV(NLMWeightAtlas[0])
1277   Записывает в PassParameters->NLMWeightAtlasSize значение NLMWeightAtlasExtent
1280   Объявляет — SHADER::FPermutationDomain ComputeShaderPermutationVector;
1282   Вызывает ComputeShaderPermutationVector.Set<SHADER::FDimensionVarianceType>(SourceRadiance.VarianceType)
1283   Вызывает ComputeShaderPermutationVector.Set<SHADER::FDimensionImageChannelCount>(SourceRadiance.Data.NumOfChannel)
1284   Вызывает ComputeShaderPermutationVector.Set<SHADER::FDimensionSeparateSourceTarget>(bSeparateSourceTarget)
1285   Вызывает ComputeShaderPermutationVector.Set<SHADER::FDimAtlasType>(NonLocalMeanAtlasType)
1286   Вызывает ComputeShaderPermutationVector.Set<SHADER::FDimPreAlbedoDivide>(GetPreAlbedoDivideRecoverPhase())
1289   Объявляет — TShaderMapRef<SHADER> ComputeShader(GetGlobalShaderMap(GMaxRHIFeatureLevel), ComputeShaderPermutationVector);
1291   Вызывает FComputeShaderUtils::AddPass( GraphBuilder, RDG_EVENT_NAME("NFOR::NonLocalMeanGetSqauredDistanceToAtlasCS (Rect=(%d,%d,%d,%d), pd=%d, DisaptchId,DispatchTileCount=%d,%d, GC=(%d,%d,%d))", SeparableFilteringRegion.Min.X, SeparableFilteringRegion.Min.Y, SeparableFilteringRegion.Max.X, SeparableFilteringRegion.Max.Y, NonLocalMeanParameters.PatchDistance, DispatchId, DispatchTileCount, DispatchRegionSize.X, DispatchRegionSize.Y, DispatchRegionSize.Z), ERDGPassFlags::Compute, ComputeShader, PassParameters, FComputeShaderUtils::GetGroupCount(DispatchRegionSize, NON_LOCAL_MEAN_THREAD_GROUP_SIZE))
1311   Цикл — for (int SeperableFilteringId = 0; SeperableFilteringId < NumOfSeperablePass; ++SeperableFilteringId)
1313     Объявляет — const FSeperableFilterPassInfo& PassInfo = SeperableFilterPassInfo[SeperableFilteringId];
1314     Объявляет — FIntVector SeperableRegionSize = FIntVector(PassInfo.GroupCountXY.X, PassInfo.GroupCountXY.Y, NumOfTilesToFillThisDispatch);
1316     Операция — typedef FNonLocalMeanSeperableFilterPatchSqauredDistanceCS SHADER;
1318     Объявляет — SHADER::FParameters* PassParameters = GraphBuilder.AllocParameters<SHADER::FParameters>();
1320     Записывает в PassParameters->NLMParams значение NonLocalMeanParameters
1321     Записывает в PassParameters->NLMWeightAtlasDispatchParameters значение NLMWeightAtlasDispatchParameters
1322     Записывает в PassParameters->NLMWeightAtlasSource значение GraphBuilder.CreateSRV(PassInfo.Input)
1324     Если (PassInfo.SeperablePassType == SHADER::ESeperablePassType::Horizontal)
1326       Записывает в PassParameters->RWNLMWeightAtlasTarget значение GraphBuilder.CreateUAV(PassInfo.Output)
1328     Иначе
1331       Записывает в PassParameters->RWNLMWeights значение GraphBuilder.CreateUAV(FRDGBufferUAVDesc(NonLocalMeanWeights, NLMWeightAtlasDesc.Format))
1333     Записывает в PassParameters->SeperableRegionSize значение SeperableRegionSize
1336     Объявляет — SHADER::FPermutationDomain ComputeShaderPermutationVector;
1338     Вызывает ComputeShaderPermutationVector.Set<SHADER::FDimensionSeperablePassType>(PassInfo.SeperablePassType)
1339     Вызывает ComputeShaderPermutationVector.Set<SHADER::FDimAtlasType>(NonLocalMeanAtlasType)
1340     Вызывает ComputeShaderPermutationVector.Set<SHADER::FDimPreAlbedoDivide>(GetPreAlbedoDivideRecoverPhase())
1341     Вызывает ComputeShaderPermutationVector.Set<SHADER::FDimBufferPassThrough>(!bShouldUseLocalBuffer)
1344     Объявляет — TShaderMapRef<SHADER> ComputeShader(GetGlobalShaderMap(GMaxRHIFeatureLevel), ComputeShaderPermutationVector);
1346     Вызывает FComputeShaderUtils::AddPass( GraphBuilder, RDG_EVENT_NAME("%s ps=%d)", PassInfo.PassName, NonLocalMeanParameters.PatchSize), ERDGPassFlags::Compute, ComputeShader, PassParameters, FComputeShaderUtils::GetGroupCount(SeperableRegionSize, NON_LOCAL_MEAN_THREAD_GROUP_SIZE))
1359 Если (bShouldUseLocalBuffer)
1361   Операция — typedef FNonLocalMeanReshapeBufferCS SHADER;
1362   Объявляет — SHADER::FParameters* PassParameters = GraphBuilder.AllocParameters<SHADER::FParameters>();
1364   Записывает в PassParameters->NLMParams значение NonLocalMeanParameters
1365   Записывает в PassParameters->SourceBuffer значение GraphBuilder.CreateSRV(FRDGBufferSRVDesc(NonLocalMeanWeights, PF_G32R32F))
1366   Записывает в PassParameters->RWTargetBuffer значение GraphBuilder.CreateUAV(NonLocalMeanWeightDesc.WeightBuffer, PF_R32_FLOAT)
1367   Записывает в PassParameters->SourceBufferDim значение FIntVector4(NumSymmetricPairsPerPixel, WeightQueryRegionExtent.X, WeightQueryRegionExtent.Y, TotalNumTilesToFill)
1368   Записывает в PassParameters->TargetBufferDim значение FIntVector(NumberOfWeightsPerPixel, NonLocalMeanWeightDesc.Region.Size().X, NonLocalMeanWeightDesc.Region.Size().Y)
1369   Записывает в PassParameters->HalfOffsetSearchCount значение HalfOffsetSearchCount
1372   Объявляет — SHADER::FPermutationDomain ComputeShaderPermutationVector;
1374   Вызывает ComputeShaderPermutationVector.Set<SHADER::FDimensionSeparateSourceTarget>(bSeparateSourceTarget)
1375   Вызывает ComputeShaderPermutationVector.Set<SHADER::FDimensionTargetWeightLayout>(NonLocalMeanWeightDesc.WeightLayout)
1378   Объявляет — TShaderMapRef<SHADER> ComputeShader(GetGlobalShaderMap(GMaxRHIFeatureLevel), ComputeShaderPermutationVector);
1380   Вызывает FComputeShaderUtils::AddPass( GraphBuilder, RDG_EVENT_NAME("NFOR::NonLocalMeanReshapeBufferCS (Size=(%d,%d), HalfOffsetSearchCount=%d)", WeightQueryRegionExtent.X, WeightQueryRegionExtent.Y, HalfOffsetSearchCount), ERDGPassFlags::Compute, ComputeShader, PassParameters, FComputeShaderUtils::GetGroupCount(FIntVector(WeightQueryRegionExtent.X, WeightQueryRegionExtent.Y, HalfOffsetSearchCount), NON_LOCAL_MEAN_THREAD_GROUP_SIZE))
```

<a id="sym-276889"></a>

## NFORDenoise::ApplyNonLocalMeanFilterIfRequired

Plugins/Experimental/NFORDenoise/Source/NFORDenoise/Private/NFORDenoiseCS.cpp, строка 1393 · function

```
void NFORDenoise::ApplyNonLocalMeanFilterIfRequired(FRDGBuilder & GraphBuilder,const FSceneView & View,const FNonLocalMeanParameters & NonLocalMeanParameters,const FNFORTextureDesc & Texture,const FNFORTextureDesc & Variance,EVarianceType VarianceType,const FRDGTextureRef & FilteredTexture,int32 TileDownScale=1)
```

AST · строки 1393–1488

```
1403 Вызывает RDG_EVENT_SCOPE(GraphBuilder, "NonLocalMeanFiltering (%s)", Texture.Image->Name)
1405 Если (ShouldApplyFeatureFiltering())
1407   Объявляет — const FIntPoint TextureSize = Texture.Image->Desc.Extent;
1409   Объявляет — ENonLocalMeanWeightLayout WeightLayout = GetNonLocalMeanWeightLayout();
1410   Объявляет — FNonLocalMeanWeightDesc NonLocalMeanWeightDesc;
1411   Записывает в NonLocalMeanWeightDesc.WeightLayout значение WeightLayout
1413   Объявляет — const bool bShouldApplyDirectFiltering = (WeightLayout == ENonLocalMeanWeightLayout::None) || !ShouldNonLocalMeanUseAtlas();
1417   Если (bShouldApplyDirectFiltering)
1419     Записывает в NonLocalMeanWeightDesc.Region значение FIntRect(FIntPoint(0), TextureSize)
1421     Вызывает ApplyNonLocalMeanFilter( GraphBuilder, NonLocalMeanParameters, Texture, Variance, VarianceType, FilteredTexture, NonLocalMeanWeightDesc)
1430   Иначе
1439     Объявляет — const int SearchingPatchSize = (NonLocalMeanParameters.PatchDistance * 2 + 1);
1440     Объявляет — const int NumberOfWeightsPerPixel = SearchingPatchSize * SearchingPatchSize;
1442     Объявляет — const int32 NumOfTilesOneSide = FMath::Max(GetNumOfTiles(TextureSize) / TileDownScale, 1);
1443     Объявляет — FIntPoint NumOfTiles = FIntPoint(NumOfTilesOneSide, NumOfTilesOneSide);
1444     Объявляет — const int32 TotalTileCount = NumOfTilesOneSide * NumOfTilesOneSide;
1446     Объявляет — FIntPoint TileSize = FMath::DivideAndRoundUp(TextureSize, NumOfTiles);
1448     Объявляет — const int32 NonLocalMeanSingleFrameWeightSize = GetNonLocalMeanSingleFrameWeightBufferSize(TileSize, NumberOfWeightsPerPixel);
1449     Объявляет — const int32 BytesPerElement = sizeof(float);
1450     Объявляет — FRDGBufferDesc NonLocalMeanSingleFrameWeightsBufferDesc = FRDGBufferDesc::CreateBufferDesc(BytesPerElement, NonLocalMeanSingleFrameWeightSize);
1452     Объявляет — FRDGBufferRef NonLocalMeanSingleFrameWeightsBuffer = GraphBuilder.CreateBuffer(NonLocalMeanSingleFrameWeightsBufferDesc, TEXT("NFOR.NLMFeatureFilteringWeightsBuffer"));
1454     Объявляет — FRadianceDesc ImageDesc(Texture, Variance, VarianceType);
1455     Записывает в NonLocalMeanWeightDesc.WeightBuffer значение NonLocalMeanSingleFrameWeightsBuffer
1457     Цикл — for (int i = 0; i < TotalTileCount; ++i)
1459       Объявляет — int32 TileIndex = i;
1460       Объявляет — FIntPoint TileStartPoint = FIntPoint(TileIndex % NumOfTiles.X, TileIndex / NumOfTiles.X) * TileSize;
1461       Объявляет — FIntRect TileRegion = FIntRect(FIntPoint(0), TileSize) + TileStartPoint;
1463       Записывает в NonLocalMeanWeightDesc.Region значение TileRegion
1465       Вызывает GetNLMWeigthsWithAtlas( GraphBuilder, View, ImageDesc, ImageDesc, NonLocalMeanWeightDesc, NonLocalMeanParameters)
1473       Вызывает ApplyNonLocalMeanFilter( GraphBuilder, NonLocalMeanParameters, Texture, Variance, VarianceType, FilteredTexture, NonLocalMeanWeightDesc)
1484 Иначе
1486   Вызывает AddCopyTexturePass(GraphBuilder, Texture.Image, FilteredTexture)
```

<a id="sym-276890"></a>

## NFORDenoise::GetNLMWeights

Plugins/Experimental/NFORDenoise/Source/NFORDenoise/Private/NFORDenoiseCS.cpp, строка 1490 · function

```
void NFORDenoise::GetNLMWeights(FRDGBuilder & GraphBuilder,const FSceneView & View,const FRadianceDesc & SourceRadiance,const FRadianceDesc & TargetRadiance,const FRDGBufferRef & NonLocalMeanWeightsBuffer,FIntRect Region,const FNonLocalMeanParameters & NonLocalMeanParameters)
```

AST · строки 1490–1565

```
1499 Объявляет — const int32 SearchingPatchSize = (NonLocalMeanParameters.PatchDistance * 2 + 1);
1500 Объявляет — const int32 NumberOfWeightsPerPixel = SearchingPatchSize * SearchingPatchSize;
1501 Объявляет — const FIntPoint TextureSize = SourceRadiance.Data.Image->Desc.Extent;
1502 Объявляет — const bool bSeparateSourceTarget = (SourceRadiance.Data.Image != TargetRadiance.Data.Image);
1503 Объявляет — const bool bShouldNonLocalMeanUseAtlas = ShouldNonLocalMeanUseAtlas();
1505 Вызывает RDG_EVENT_SCOPE(GraphBuilder, "NonLocalMeanGetWeights")
1507 Объявляет — FNonLocalMeanWeightDesc NonLocalMeanWeightDesc;
1508 Записывает в NonLocalMeanWeightDesc.Region значение Region
1509 Записывает в NonLocalMeanWeightDesc.WeightBuffer значение NonLocalMeanWeightsBuffer
1510 Записывает в NonLocalMeanWeightDesc.WeightLayout значение GetNonLocalMeanWeightLayout()
1513 Если (bShouldNonLocalMeanUseAtlas)
1515   Вызывает GetNLMWeigthsWithAtlas(GraphBuilder, View, SourceRadiance, TargetRadiance, NonLocalMeanWeightDesc, NonLocalMeanParameters)
1517 Иначе
1519   Операция — typedef FNonLocalMeanWeightsCS SHADER;
1520   Объявляет — SHADER::FParameters* PassParameters = GraphBuilder.AllocParameters<SHADER::FParameters>();
1522   Записывает в PassParameters->CommonParameters.NLMParams значение NonLocalMeanParameters
1523   Записывает в PassParameters->CommonParameters.Image значение GraphBuilder.CreateSRV(FRDGTextureSRVDesc::Create(SourceRadiance.Data.Image))
1524   Записывает в PassParameters->CommonParameters.Variance значение GraphBuilder.CreateSRV(FRDGTextureSRVDesc::Create(SourceRadiance.Variance.Image))
1525   Записывает в PassParameters->CommonParameters.TextureSize значение TextureSize
1526   Записывает в PassParameters->CommonParameters.VarianceChannelOffset значение SourceRadiance.Variance.ChannelOffset
1528   Записывает в PassParameters->RWNonLocalMeanWeights значение GraphBuilder.CreateUAV(NonLocalMeanWeightsBuffer, PF_R32_FLOAT)
1529   Записывает в PassParameters->Region значение Region
1531   Если (bSeparateSourceTarget)
1533     Записывает в PassParameters->TargetImage значение GraphBuilder.CreateSRV(FRDGTextureSRVDesc::Create(TargetRadiance.Data.Image))
1534     Записывает в PassParameters->TargetVariance значение GraphBuilder.CreateSRV(FRDGTextureSRVDesc::Create(TargetRadiance.Variance.Image))
1538   Объявляет — SHADER::FPermutationDomain ComputeShaderPermutationVector;
1540   Вызывает ComputeShaderPermutationVector.Set<SHADER::FDimensionVarianceType>(EVarianceType::GreyScale)
1541   Вызывает ComputeShaderPermutationVector.Set<SHADER::FDimensionUseGuide>(false)
1542   Вызывает ComputeShaderPermutationVector.Set<SHADER::FDimensionImageChannelCount>(SourceRadiance.Data.NumOfChannel)
1543   Вызывает ComputeShaderPermutationVector.Set<SHADER::FDimensionSeparateSourceTarget>(bSeparateSourceTarget)
1544   Вызывает ComputeShaderPermutationVector.Set<SHADER::FDimPreAlbedoDivide>(GetPreAlbedoDivideRecoverPhase())
1545   Вызывает ComputeShaderPermutationVector.Set<SHADER::FDimTargetWeightLayout>(NonLocalMeanWeightDesc.WeightLayout)
1548   Объявляет — TShaderMapRef<SHADER> ComputeShader(GetGlobalShaderMap(GMaxRHIFeatureLevel), ComputeShaderPermutationVector);
1550   Вызывает FComputeShaderUtils::AddPass( GraphBuilder, RDG_EVENT_NAME("NFOR::NonLocalMeanWeights (Rect=(%d,%d,%d,%d),ps=%d,pd=%d,bw=%.2f)", Region.Min.X, Region.Min.Y, Region.Max.X, Region.Max.Y, NonLocalMeanParameters.PatchSize, NonLocalMeanParameters.PatchDistance, NonLocalMeanParameters.Bandwidth), ERDGPassFlags::Compute, ComputeShader, PassParameters, FComputeShaderUtils::GetGroupCount(Region.Size(), NON_LOCAL_MEAN_THREAD_GROUP_SIZE))
```

<a id="sym-276891"></a>

## NFORDenoise::AddCopyTextureToBufferPass

Plugins/Experimental/NFORDenoise/Source/NFORDenoise/Private/NFORDenoiseCS.cpp, строка 1570 · function

```
void NFORDenoise::AddCopyTextureToBufferPass(FRDGBuilder & GraphBuilder,const FRDGTextureRef Source,const FRDGBufferRef Dest,int32 CopyChannelOffset,int32 CopyChannelCount,int32 NumberOfSourceChannel,int32 BufferChannelOffset,int32 BufferChannelSize,FIntRect CopyRegion)
```

AST · строки 1570–1616

```
1581 Объявляет — FGlobalShaderMap* GlobalShaderMap = GetGlobalShaderMap(GMaxRHIFeatureLevel);
1582 Объявляет — const int SourceChannelCount = NumberOfSourceChannel;
1583 Объявляет — FIntPoint TextureSize = Source->Desc.Extent;
1586 Операция — typedef FCopyTextureToBufferCS SHADER;
1587 Объявляет — SHADER::FParameters* PassParameters = GraphBuilder.AllocParameters<SHADER::FParameters>();
1589 Записывает в PassParameters->Source значение GraphBuilder.CreateSRV(FRDGTextureSRVDesc::Create(Source))
1590 Записывает в PassParameters->Dest значение GraphBuilder.CreateUAV(Dest, SHADER::GetDestFloatFormat(Dest->Desc.BytesPerElement))
1591 Записывает в PassParameters->TextureSize значение TextureSize
1592 Записывает в PassParameters->CopyChannelOffset значение CopyChannelOffset
1593 Записывает в PassParameters->CopyChannelCount значение CopyChannelCount
1594 Записывает в PassParameters->BufferChannelOffset значение BufferChannelOffset
1595 Записывает в PassParameters->BufferChannelSize значение BufferChannelSize
1596 Записывает в PassParameters->CopyRegion значение CopyRegion
1599 Объявляет — SHADER::FPermutationDomain ComputeShaderPermutationVector;
1600 Вызывает ComputeShaderPermutationVector.Set<SHADER::FDimensionSourceChannelCount>(SourceChannelCount)
1601 Объявляет — TShaderMapRef<SHADER> ComputeShader(GlobalShaderMap, ComputeShaderPermutationVector);
1603 Вызывает FComputeShaderUtils::AddPass( GraphBuilder, RDG_EVENT_NAME("NFOR::CopyTextureToBuffer (Dim=%dx%d,s:%d:%d -> b:%d)", TextureSize.X, TextureSize.Y, CopyChannelOffset, CopyChannelOffset + CopyChannelCount - 1, BufferChannelOffset), ERDGPassFlags::Compute, ComputeShader, PassParameters, FComputeShaderUtils::GetGroupCount(CopyRegion.Size(), NON_LOCAL_MEAN_THREAD_GROUP_SIZE))
```

<a id="sym-276892"></a>

## NFORDenoise::AddCopyTextureToBufferPass

Plugins/Experimental/NFORDenoise/Source/NFORDenoise/Private/NFORDenoiseCS.cpp, строка 1618 · function

```
void NFORDenoise::AddCopyTextureToBufferPass(FRDGBuilder & GraphBuilder,const FRDGTextureRef Source,const FRDGBufferRef Dest,int32 CopyChannelOffset,int32 CopyChannelCount,int32 NumberOfSourceChannel,int32 BufferChannelOffset,int32 BufferChannelSize)
```

AST · строки 1618–1638

```
1628 Вызывает AddCopyTextureToBufferPass( GraphBuilder, Source, Dest, CopyChannelOffset, CopyChannelCount, NumberOfSourceChannel, BufferChannelOffset, BufferChannelSize, FIntRect(FIntPoint(0, 0), Source->Desc.Extent))
```

<a id="sym-276893"></a>

## NFORDenoise::AddNormalizeTexturePass

Plugins/Experimental/NFORDenoise/Source/NFORDenoise/Private/NFORDenoiseCS.cpp, строка 1640 · function

```
void NFORDenoise::AddNormalizeTexturePass(FRDGBuilder & GraphBuilder,const FRDGTextureRef & InputTexture)
```

AST · строки 1640–1665

```
1642 Объявляет — FIntPoint TextureSize = InputTexture->Desc.Extent;
1643 Объявляет — FGlobalShaderMap* GlobalShaderMap = GetGlobalShaderMap(GMaxRHIFeatureLevel);
1646 Операция — typedef FNormalizeTextureCS SHADER;
1647 Объявляет — SHADER::FParameters* PassParameters = GraphBuilder.AllocParameters<SHADER::FParameters>();
1649 Записывает в PassParameters->RWSource значение GraphBuilder.CreateUAV(InputTexture)
1650 Записывает в PassParameters->TextureSize значение TextureSize
1653 Объявляет — TShaderMapRef<SHADER> ComputeShader(GlobalShaderMap);
1655 Вызывает FComputeShaderUtils::AddPass( GraphBuilder, RDG_EVENT_NAME("NFOR::AddNormalizeTexturePass (%dx%d)", TextureSize.X, TextureSize.Y), ERDGPassFlags::Compute, ComputeShader, PassParameters, FComputeShaderUtils::GetGroupCount(TextureSize, NON_LOCAL_MEAN_THREAD_GROUP_SIZE))
```

<a id="sym-276894"></a>

## NFORDenoise::RegressionKernel::AllocateMatrixfBuffer

Plugins/Experimental/NFORDenoise/Source/NFORDenoise/Private/NFORDenoiseCS.cpp, строка 1669 · function

```
FRDGBufferRef NFORDenoise::RegressionKernel::AllocateMatrixfBuffer(FRDGBuilder & GraphBuilder,int32 NumOfMatrices,int32 Dim0,int32 Dim1,const TCHAR * Name)
```

AST · строки 1669–1677

```
1671 Объявляет — const int32 BytesPerElement = sizeof(float);
1673 Объявляет — FRDGBufferDesc BufferDesc = FRDGBufferDesc::CreateBufferDesc(BytesPerElement, NumOfMatrices * Dim0 * Dim1);
1676 Возвращает GraphBuilder.CreateBuffer(BufferDesc, Name)
```

<a id="sym-276895"></a>

## NFORDenoise::RegressionKernel::FInPlaceBatchedMatrixMultiplicationCS::AllocateResultBuffer

Plugins/Experimental/NFORDenoise/Source/NFORDenoise/Private/NFORDenoiseCS.cpp, строка 1679 · function

```
FRDGBufferRef NFORDenoise::RegressionKernel::FInPlaceBatchedMatrixMultiplicationCS::AllocateResultBuffer(FRDGBuilder & GraphBuilder,FIntPoint Size,int32 F,int32 A)
```

Границы Ctags · строки 1679–1682

```
1681 Возвращает AllocateMatrixfBuffer(GraphBuilder, Size.X * Size.Y, F, A, TEXT("NFOR.Matrix.Result"))
```

<a id="sym-276896"></a>

## NFORDenoise::ApplyBatchedInPlaceMatrixMultiplication

Plugins/Experimental/NFORDenoise/Source/NFORDenoise/Private/NFORDenoiseCS.cpp, строка 1684 · function

```
FRDGBufferRef NFORDenoise::ApplyBatchedInPlaceMatrixMultiplication(FRDGBuilder & GraphBuilder,const FSceneView & View,FRDGBufferRef X,FIntPoint XDim,FRDGBufferRef W,int32 WDim,FIntPoint TextureSize,int PatchDistance,RegressionKernel::EWeightedMultiplicationType MultiplicationType=RegressionKernel::EWeightedMultiplicationType::Quadratic,FRDGBufferRef Y=nullptr,FIntPoint YDim=0)
```

AST с фрагментами · строки 1684–1763

```
1697 Объявляет — FRDGBufferRef ResultMatrix = nullptr;
1699 Операция — typedef RegressionKernel::FInPlaceBatchedMatrixMultiplicationCS SHADER;
1700 Объявляет — const bool GeneralizedMultiplication = MultiplicationType == RegressionKernel::EWeightedMultiplicationType::Generalized;
1701 Объявляет — const bool bFeatureAddConstant = ShouldFeatureAddConstant();
1702 Объявляет — const int BufferXDimWithConstant = XDim.Y + (bFeatureAddConstant ? 1 : 0);
1703 Объявляет — FIntPoint ResultMatrixDimension = FIntPoint(BufferXDimWithConstant, GeneralizedMultiplication ? YDim.Y : BufferXDimWithConstant);
1704 Объявляет — int32 SamplingStep = GetSamplingStep(WDim, ResultMatrixDimension.X * ResultMatrixDimension.Y);
1705 Объявляет — ENonLocalMeanWeightLayout NonLocalMeanWeightLayout = GetNonLocalMeanWeightLayout();
1707 Записывает в ResultMatrix значение SHADER::AllocateResultBuffer(GraphBuilder, TextureSize, ResultMatrixDimension.X, ResultMatrixDimension.Y)
1709 Объявляет — SHADER::FParameters* PassParameters = GraphBuilder.AllocParameters<SHADER::FParameters>();
1711 Записывает в PassParameters->X значение GraphBuilder.CreateSRV(FRDGBufferSRVDesc(X, SHADER::GetXYFloatFormat(X->Desc.BytesPerElement)))
1712 Записывает в PassParameters->XDim значение XDim
1714 Записывает в PassParameters->W значение GraphBuilder.CreateSRV(FRDGBufferSRVDesc(W, GetWeightLayoutPixelFormat(NonLocalMeanWeightLayout)))
1715 Записывает в PassParameters->WDim значение WDim
1718 Если (GeneralizedMultiplication)
1720   Записывает в PassParameters->Y значение GraphBuilder.CreateSRV(FRDGBufferSRVDesc(Y, SHADER::GetXYFloatFormat(Y->Desc.BytesPerElement)))
1721   Записывает в PassParameters->YDim значение YDim
1723 Иначе
1725   Записывает в PassParameters->Y значение GraphBuilder.CreateSRV(FRDGBufferSRVDesc(X, SHADER::GetXYFloatFormat(X->Desc.BytesPerElement)))
1726   Записывает в PassParameters->YDim значение XDim
1729 Записывает в PassParameters->TextureSize значение TextureSize
1730 Записывает в PassParameters->PatchDistance значение PatchDistance
1731 Записывает в PassParameters->NumOfWeigthsPerPixelPerFrame значение (PatchDistance * 2 + 1) * (PatchDistance * 2 + 1)
1732 Записывает в PassParameters->NumOfTemporalFrames значение WDim / PassParameters->NumOfWeigthsPerPixelPerFrame
1733 Записывает в PassParameters->SourceFrameIndex значение GetDenoisingFrameIndex(View, PassParameters->NumOfTemporalFrames)
1734 Записывает в PassParameters->SamplingStep значение SamplingStep
1735 Записывает в PassParameters->Result значение GraphBuilder.CreateUAV(FRDGBufferUAVDesc(ResultMatrix, PF_R32_FLOAT))
1739 Объявляет — SHADER::FPermutationDomain ComputeShaderPermutationVector;
1741 Вызывает ComputeShaderPermutationVector.Set<SHADER::FDimWeightedMultiplicationType>(MultiplicationType)
1742 Вызывает ComputeShaderPermutationVector.Set<SHADER::FDimAddConstantFeatureDim>(bFeatureAddConstant)
1743 Вызывает ComputeShaderPermutationVector.Set<SHADER::FDimOptimizeTargetMatrixMultiplication>(true)
1744 Вызывает ComputeShaderPermutationVector.Set<SHADER::FDimNumFeature>(BufferXDimWithConstant)
1745 Вызывает ComputeShaderPermutationVector.Set<SHADER::FDimUseSamplingStep>(SamplingStep > 1)
1746 Вызывает ComputeShaderPermutationVector.Set<SHADER::FDimensionWeightLayout>(NonLocalMeanWeightLayout)
1749 Объявляет — TShaderMapRef<SHADER> ComputeShader(GetGlobalShaderMap(GMaxRHIFeatureLevel), ComputeShaderPermutationVector);
1751 Операция — FComputeShaderUtils::AddPass( GraphBuilder, RDG_EVENT_NAME("NFOR::Matrix Multiplication (%s%s)", RegressionKernel::GetEventName(MultiplicationType), bFeatureAddConstant? TEXT(" +Const. Feature":TEXT(""))), ERDGPassFlags::Compute, ComputeShader, PassParameters, FComputeShaderUtils::GetGroupCount(TextureSize, SHADER::GetThreadGroupSize())
1762 Возвращает ResultMatrix
```

<a id="sym-276897"></a>

## NFORDenoise::ReconstructByFrame

Plugins/Experimental/NFORDenoise/Source/NFORDenoise/Private/NFORDenoiseCS.cpp, строка 1765 · function

```
void NFORDenoise::ReconstructByFrame(FRDGBuilder & GraphBuilder,FRDGBufferRef Feature,FRDGBufferRef ReconstructionWeights,FRDGBufferRef NonLocalMeanWeightsBuffer,FRDGTextureRef FilteredRadiance,FRDGTextureRef SourceAlbedo,FWeightedLSRDesc WeightedLSRDesc,int FrameIndex,RegressionKernel::FReconstructSpatialTemporalImage::EReconstructionType ReconstructionType=RegressionKernel::FReconstructSpatialTemporalImage::EReconstructionType::Scatter)
```

AST · строки 1765–1884

```
1778 Вызывает checkf(FrameIndex < WeightedLSRDesc.NumOfFrames, TEXT("FrameIndex should be less than total number of frames: %d < %d failed:"), FrameIndex, WeightedLSRDesc.NumOfFrames)
1781 Объявляет — FRDGTextureRef ReconstructionBuffer64 = nullptr;
1782 Объявляет — FRDGBufferRef ReconstructionBuffer = nullptr;
1784 Объявляет — FIntPoint TextureSize = FilteredRadiance->Desc.Extent;
1785 Объявляет — ENonLocalMeanWeightLayout NonLocalMeanWeightLayout = GetNonLocalMeanWeightLayout();
1788 Операция — typedef RegressionKernel::FReconstructSpatialTemporalImage SHADER;
1789 Если (ReconstructionType == SHADER::EReconstructionType::Scatter)
1791   Объявляет — FRDGBufferDesc BufferDesc = FRDGBufferDesc::CreateStructuredDesc(sizeof(FVector4f),TextureSize.X * TextureSize.Y);
1792   Записывает в ReconstructionBuffer значение GraphBuilder.CreateBuffer(BufferDesc, TEXT("NFOR.WeightedLSR.ReconstructionBuffer"))
1794   Объявляет — const EPixelFormat PixelFormat64 = GPixelFormats[PF_R64_UINT].Supported ? PF_R64_UINT : PF_R32G32_UINT;
1796   Объявляет — const FRDGTextureDesc ReconstructionBufferDesc = FRDGTextureDesc::Create2D( FIntPoint(TextureSize.X*4, TextureSize.Y), PixelFormat64, FClearValueBinding::None, TexCreate_RenderTargetable|TexCreate_ShaderResource | TexCreate_UAV | ETextureCreateFlags::Atomic64Compatible);
1802   Записывает в ReconstructionBuffer64 значение GraphBuilder.CreateTexture(ReconstructionBufferDesc, TEXT("NFOR.WeightedLSR.ReconstructionBuffer64"))
1804   Вызывает AddClearUAVPass(GraphBuilder, GraphBuilder.CreateUAV(ReconstructionBuffer), 0)
1805   Вызывает AddClearRenderTargetPass(GraphBuilder, ReconstructionBuffer64, FLinearColor::Transparent)
1808 Объявляет — const bool bFeatureAddConstant = ShouldFeatureAddConstant();
1809 Объявляет — const int32 NumOfAdditionalFeatures = (bFeatureAddConstant ? 1 : 0);
1811 Объявляет — FIntPoint XDimension = FIntPoint(WeightedLSRDesc.NumOfWeightsPerPixel, WeightedLSRDesc.NumOfFeatureChannelsPerFrame);
1812 Объявляет — const int PatchDistance = (FMath::Sqrt(float(WeightedLSRDesc.NumOfWeightsPerPixel / WeightedLSRDesc.NumOfFrames)) - 1) / 2;
1813 Объявляет — const int TotalNumOfFeaturesPerFrame = WeightedLSRDesc.NumOfFeatureChannelsPerFrame + NumOfAdditionalFeatures;
1814 Объявляет — FIntPoint BDim = FIntPoint(TotalNumOfFeaturesPerFrame, WeightedLSRDesc.NumOfRadianceChannelsPerFrame);
1816 Объявляет — SHADER::FParameters* PassParameters = GraphBuilder.AllocParameters<SHADER::FParameters>();
1818 Записывает в PassParameters->X значение GraphBuilder.CreateSRV(FRDGBufferSRVDesc(Feature, SHADER::GetXFloatFormat(Feature->Desc.BytesPerElement)))
1819 Записывает в PassParameters->W значение GraphBuilder.CreateSRV(FRDGBufferSRVDesc(NonLocalMeanWeightsBuffer, GetWeightLayoutPixelFormat(NonLocalMeanWeightLayout)))
1820 Записывает в PassParameters->B значение GraphBuilder.CreateSRV(FRDGBufferSRVDesc(ReconstructionWeights, PF_R32_FLOAT))
1821 Записывает в PassParameters->RWReconstruction значение GraphBuilder.CreateUAV(FilteredRadiance)
1822 Записывает в PassParameters->RWReconstructBuffer значение ReconstructionBuffer ? GraphBuilder.CreateUAV(ReconstructionBuffer) : nullptr
1823 Записывает в PassParameters->RWReconstructBuffer64 значение ReconstructionBuffer ? GraphBuilder.CreateUAV(ReconstructionBuffer64) : nullptr
1825 Записывает в PassParameters->XDim значение XDimension
1826 Записывает в PassParameters->WDim значение WeightedLSRDesc.NumOfWeightsPerPixel
1827 Записывает в PassParameters->BDim значение BDim
1829 Записывает в PassParameters->TextureSize значение FIntPoint(WeightedLSRDesc.Width, WeightedLSRDesc.Height)
1830 Записывает в PassParameters->PatchDistance значение PatchDistance
1831 Записывает в PassParameters->FrameIndex значение FrameIndex
1833 Записывает в PassParameters->NumOfTemporalFrames значение WeightedLSRDesc.NumOfFrames
1834 Записывает в PassParameters->NumOfWeigthsPerPixelPerFrame значение WeightedLSRDesc.NumOfWeightsPerPixel / WeightedLSRDesc.NumOfFrames
1837 Объявляет — SHADER::FPermutationDomain ComputeShaderPermutationVector;
1839 Вызывает ComputeShaderPermutationVector.Set<SHADER::FDimReconstructionType>(ReconstructionType)
1840 Вызывает ComputeShaderPermutationVector.Set<SHADER::FDimPreAlbedoDivide>(GetPreAlbedoDivideRecoverPhase())
1841 Вызывает ComputeShaderPermutationVector.Set<SHADER::FDimNumFeature>(BDim.X)
1842 Вызывает ComputeShaderPermutationVector.Set<SHADER::FDimensionWeightLayout>(NonLocalMeanWeightLayout)
1845 Объявляет — TShaderMapRef<SHADER> ComputeShader(GetGlobalShaderMap(GMaxRHIFeatureLevel), ComputeShaderPermutationVector);
1847 Вызывает FComputeShaderUtils::AddPass( GraphBuilder, RDG_EVENT_NAME("NFOR::Reconstruction(T=%d,%s)", FrameIndex, SHADER::GetEventName(ReconstructionType)), ERDGPassFlags::Compute, ComputeShader, PassParameters, FComputeShaderUtils::GetGroupCount(FIntPoint(WeightedLSRDesc.Width, WeightedLSRDesc.Height), NON_LOCAL_MEAN_THREAD_GROUP_SIZE))
1858 Если (ReconstructionBuffer)
1860   Операция — typedef FAccumulateBufferToTextureCS SHADER;
1861   Объявляет — SHADER::FParameters* PassParameters = GraphBuilder.AllocParameters<SHADER::FParameters>();
1863   Записывает в PassParameters->StructuredBufferSource значение GraphBuilder.CreateSRV(FRDGBufferSRVDesc(ReconstructionBuffer))
1864   Записывает в PassParameters->ReconstructBuffer64 значение GraphBuilder.CreateSRV(ReconstructionBuffer64)
1865   Записывает в PassParameters->RWTarget значение GraphBuilder.CreateUAV(FilteredRadiance)
1866   Записывает в PassParameters->TextureSize значение TextureSize
1869   Объявляет — SHADER::FPermutationDomain ComputeShaderPermutationVector;
1871   Вызывает ComputeShaderPermutationVector.Set<SHADER::FDimPreAlbedoDivide>(GetPreAlbedoDivideRecoverPhase())
1874   Объявляет — TShaderMapRef<SHADER> ComputeShader(GetGlobalShaderMap(GMaxRHIFeatureLevel), ComputeShaderPermutationVector);
1876   Вызывает FComputeShaderUtils::AddPass( GraphBuilder, RDG_EVENT_NAME("NFOR::AccumulateBufferToTexture(%dx%d)", TextureSize.X, TextureSize.Y), ERDGPassFlags::Compute, ComputeShader, PassParameters, FComputeShaderUtils::GetGroupCount(TextureSize, NON_LOCAL_MEAN_THREAD_GROUP_SIZE))
```

<a id="sym-276898"></a>

## NFORDenoise::ApplyLinearSolverGPU

Plugins/Experimental/NFORDenoise/Source/NFORDenoise/Private/NFORDenoiseCS.cpp, строка 1886 · function

```
void NFORDenoise::ApplyLinearSolverGPU(FRDGBuilder & GraphBuilder,FRDGBufferRef AMatrix,FRDGBufferRef BMatrix,FIntPoint BDim,FRDGBufferRef ReconstructionWeights,const FWeightedLSRDesc & WeightedLSRDesc,int32 TotalNumOfFeaturesPerFrame,int32 NumOfElements,int32 NumOfElementsPerRow)
```

AST · строки 1886–2192

```
1899 Вызывает RDG_EVENT_SCOPE(GraphBuilder, "BatchedLinearSolver")
1911 Объявляет — RegressionKernel::FLinearSolverCS::ESolverType SolverType = GetLinearSolverType();
1912 Объявляет — const bool bApproximateGroundTruthSolver = SolverType == RegressionKernel::FLinearSolverCS::ESolverType::MAX;
1913 Объявляет — const bool bUseSuccessAndFailIndexBuffer = bApproximateGroundTruthSolver || SolverType == RegressionKernel::FLinearSolverCS::ESolverType::NewtonCholesky;
1916 Объявляет — FRDGBufferRef SuccessAndFailIndexBuffer[2] = { nullptr, nullptr};
1917 Если (bUseSuccessAndFailIndexBuffer)
1919   Объявляет — const int32 BytesPerElement = sizeof(uint32);
1920   Объявляет — FRDGBufferDesc SuccessAndFailIndexBufferDesc = FRDGBufferDesc::CreateBufferDesc(BytesPerElement, NumOfElements + 2);
1921   Записывает в SuccessAndFailIndexBuffer[0] значение GraphBuilder.CreateBuffer(SuccessAndFailIndexBufferDesc, TEXT("NFOR.LinearSolver.SuccessAndFailIndexBuffer0"))
1924   Объявляет — FRDGBufferDesc IndicesHeadBufferDesc = FRDGBufferDesc::CreateBufferDesc(BytesPerElement, 2);
1926   Объявляет — FRDGBufferRef IndicesHeadBuffer = GraphBuilder.CreateBuffer(IndicesHeadBufferDesc, TEXT("NFOR.LinearSolver.IndexHeadBuffer"));
1928   Вызывает AddClearUAVPass(GraphBuilder, GraphBuilder.CreateUAV(IndicesHeadBuffer, PF_R32_UINT), 0)
1929   Вызывает AddCopyBufferPass(GraphBuilder, SuccessAndFailIndexBuffer[0], 0, IndicesHeadBuffer, 0, BytesPerElement * 2)
1931   Если (bApproximateGroundTruthSolver)
1933     Записывает в SuccessAndFailIndexBuffer[1] значение GraphBuilder.CreateBuffer(SuccessAndFailIndexBufferDesc, TEXT("NFOR.LinearSolver.SuccessAndFailIndexBuffer1"))
1934     Вызывает AddCopyBufferPass(GraphBuilder, SuccessAndFailIndexBuffer[1], 0, IndicesHeadBuffer, 0, BytesPerElement * 2)
1938 Объявляет — RegressionKernel::FLinearSolverCS::FParameters CommonPassParameters;
1940 Записывает в CommonPassParameters.A значение GraphBuilder.CreateSRV(FRDGBufferSRVDesc(AMatrix, PF_R32_FLOAT))
1941 Записывает в CommonPassParameters.ADim значение FIntPoint(TotalNumOfFeaturesPerFrame, TotalNumOfFeaturesPerFrame)
1942 Записывает в CommonPassParameters.B значение GraphBuilder.CreateSRV(FRDGBufferSRVDesc(BMatrix, PF_R32_FLOAT))
1943 Записывает в CommonPassParameters.BDim значение BDim
1944 Записывает в CommonPassParameters.Result значение GraphBuilder.CreateUAV(FRDGBufferUAVDesc(ReconstructionWeights, PF_R32_FLOAT))
1945 Записывает в CommonPassParameters.NumOfElements значение NumOfElements
1946 Записывает в CommonPassParameters.NumOfElementsPerRow значение NumOfElementsPerRow
1947 Записывает в CommonPassParameters.Lambda значение 0.0f
1948 Записывает в CommonPassParameters.MinLambda значение 0.0f
1953 Операция — typedef RegressionKernel::FLinearSolverCS SHADER;
1954 Объявляет — SHADER::ESolverType FirstPassSolverType = bApproximateGroundTruthSolver ? SHADER::ESolverType::Cholesky : SolverType;
1955 Объявляет — SHADER::FParameters* PassParameters = GraphBuilder.AllocParameters<SHADER::FParameters>();
1957 Записывает в *PassParameters значение CommonPassParameters
1960 Записывает в PassParameters->Lambda значение GetLinearSolverCholeskyLambda()
1961 Записывает в PassParameters->MinLambda значение 1e-3 * WeightedLSRDesc.NumOfFrames
1962 Если (bApproximateGroundTruthSolver)
1964   Записывает в PassParameters->RWSuccessAndFailIndexBuffer значение GraphBuilder.CreateUAV(FRDGBufferUAVDesc(SuccessAndFailIndexBuffer[0], PF_R32_UINT))
1965   Записывает в PassParameters->Lambda значение 0.0f
1966   Записывает в PassParameters->MinLambda значение 0.0f
1970 Объявляет — SHADER::FPermutationDomain ComputeShaderPermutationVector;
1972 Вызывает checkf(BDim.X >= 6 && BDim.X <= 8, TEXT("Number of features should be between 6 and 8"))
1973 Вызывает ComputeShaderPermutationVector.Set<SHADER::FDimNumFeature>(BDim.X)
1974 Вызывает ComputeShaderPermutationVector.Set<SHADER::FDimSolverType>(FirstPassSolverType)
1975 Вызывает ComputeShaderPermutationVector.Set<SHADER::FDimOutputIndices>(bApproximateGroundTruthSolver)
1978 Объявляет — TShaderMapRef<SHADER> ComputeShader(GetGlobalShaderMap(GMaxRHIFeatureLevel), ComputeShaderPermutationVector);
1980 Вызывает FComputeShaderUtils::AddPass( GraphBuilder, RDG_EVENT_NAME("NFOR::BatchedLinearSolver(F=%d, C=%d, %s)", BDim.X, BDim.Y, GetLinearSolverTypeName(SolverType)), ERDGPassFlags::Compute, ComputeShader, PassParameters, FComputeShaderUtils::GetGroupCount(FIntPoint(WeightedLSRDesc.Width, WeightedLSRDesc.Height), NON_LOCAL_MEAN_THREAD_GROUP_SIZE))
1992 Если (!bUseSuccessAndFailIndexBuffer)
1994   Завершает вызов без значения
1997 Объявляет — FRDGBufferRef IndirectDispatchArgsBuffer = GraphBuilder.CreateBuffer(FRDGBufferDesc::CreateIndirectDesc<FRHIDispatchIndirectParameters>(1), TEXT("NFOR.LinearSolver.IndirectDispatchBuffer"));
2003 Операция — typedef RegressionKernel::FLinearSolverBuildIndirectDispatchArgsCS SHADER;
2004 Объявляет — SHADER::FParameters* PassParameters = GraphBuilder.AllocParameters<SHADER::FParameters>();
2006 Записывает в PassParameters->SuccessAndFailIndexBuffer значение GraphBuilder.CreateSRV(FRDGBufferSRVDesc(SuccessAndFailIndexBuffer[0], PF_R32_UINT))
2007 Записывает в PassParameters->RWIndirectDispatchArgsBuffer значение GraphBuilder.CreateUAV(FRDGBufferUAVDesc(IndirectDispatchArgsBuffer, PF_R32_UINT))
2010 Объявляет — SHADER::FPermutationDomain ComputeShaderPermutationVector;
2012 Вызывает ComputeShaderPermutationVector.Set<SHADER::FDimInputMatrixType>(RegressionKernel::EInputMatrixType::Fail)
2015 Объявляет — TShaderMapRef<SHADER> ComputeShader(GetGlobalShaderMap(GMaxRHIFeatureLevel), ComputeShaderPermutationVector);
2017 Вызывает FComputeShaderUtils::AddPass( GraphBuilder, RDG_EVENT_NAME("NFOR::BuildIndirectDispatchCS"), ERDGPassFlags::Compute, ComputeShader, PassParameters, FIntVector(1, 1, 1))
2026 Операция — typedef RegressionKernel::FLinearSolverIndirectCS SHADER;
2027 Объявляет — RegressionKernel::FLinearSolverCS::ESolverType PassSolverType = bApproximateGroundTruthSolver ? RegressionKernel::FLinearSolverCS::ESolverType::Cholesky : RegressionKernel::FLinearSolverCS::ESolverType::NewtonSchulz;
2029 Объявляет — const float LambdaExponent = -6.0f;
2030 Объявляет — SHADER::FParameters* PassParameters = GraphBuilder.AllocParameters<SHADER::FParameters>();
2032 Записывает в PassParameters->CommonParameters значение CommonPassParameters
2033 Записывает в PassParameters->CommonParameters.Lambda значение FMath::Pow(10, LambdaExponent)
2034 Если (bApproximateGroundTruthSolver)
2036   Записывает в PassParameters->CommonParameters.RWSuccessAndFailIndexBuffer значение GraphBuilder.CreateUAV(FRDGBufferUAVDesc(SuccessAndFailIndexBuffer[1], PF_R32_UINT))
2038 Записывает в PassParameters->SuccessAndFailIndexBuffer значение GraphBuilder.CreateSRV(FRDGBufferSRVDesc(SuccessAndFailIndexBuffer[0], PF_R32_UINT))
2040 Записывает в PassParameters->IndirectDispatchArgsBuffer значение IndirectDispatchArgsBuffer
2043 Объявляет — SHADER::FPermutationDomain ComputeShaderPermutationVector;
2045 Вызывает checkf(BDim.X >= 6 && BDim.X <= 8, TEXT("Number of features should be between 6 and 8"))
2046 Вызывает ComputeShaderPermutationVector.Set<SHADER::FDimNumFeature>(BDim.X)
2047 Вызывает ComputeShaderPermutationVector.Set<SHADER::FDimSolverType>(PassSolverType)
2048 Вызывает ComputeShaderPermutationVector.Set<SHADER::FDimInputMatrixType>(RegressionKernel::EInputMatrixType::Fail)
2049 Вызывает ComputeShaderPermutationVector.Set<SHADER::FDimOutputIndices>(bApproximateGroundTruthSolver)
2052 Объявляет — TShaderMapRef<SHADER> ComputeShader(GetGlobalShaderMap(GMaxRHIFeatureLevel), ComputeShaderPermutationVector);
2054 Вызывает FComputeShaderUtils::AddPass( GraphBuilder, RDG_EVENT_NAME("NFOR::BatchedLinearSolverIndirect(%s, Lambda=1e%.1f)", GetLinearSolverTypeName(PassSolverType), LambdaExponent), ERDGPassFlags::Compute, ComputeShader, PassParameters, PassParameters->IndirectDispatchArgsBuffer, 0)
2067 Если (!bApproximateGroundTruthSolver)
2069   Завершает вызов без значения
2076 Операция — typedef RegressionKernel::FLinearSolverBuildIndirectDispatchArgsCS SHADER;
2077 Объявляет — SHADER::FParameters* PassParameters = GraphBuilder.AllocParameters<SHADER::FParameters>();
2079 Записывает в PassParameters->SuccessAndFailIndexBuffer значение GraphBuilder.CreateSRV(FRDGBufferSRVDesc(SuccessAndFailIndexBuffer[1], PF_R32_UINT))
2080 Записывает в PassParameters->RWIndirectDispatchArgsBuffer значение GraphBuilder.CreateUAV(FRDGBufferUAVDesc(IndirectDispatchArgsBuffer, PF_R32_UINT))
2083 Объявляет — SHADER::FPermutationDomain ComputeShaderPermutationVector;
2085 Вызывает ComputeShaderPermutationVector.Set<SHADER::FDimInputMatrixType>(RegressionKernel::EInputMatrixType::Fail)
2088 Объявляет — TShaderMapRef<SHADER> ComputeShader(GetGlobalShaderMap(GMaxRHIFeatureLevel), ComputeShaderPermutationVector);
2090 Вызывает FComputeShaderUtils::AddPass( GraphBuilder, RDG_EVENT_NAME("NFOR::BuildIndirectDispatchCS"), ERDGPassFlags::Compute, ComputeShader, PassParameters, FIntVector(1, 1, 1))
2099 Операция — typedef RegressionKernel::FLinearSolverIndirectCS SHADER;
2100 Объявляет — RegressionKernel::FLinearSolverCS::ESolverType PassSolverType = RegressionKernel::FLinearSolverCS::ESolverType::NewtonSchulz;
2101 Объявляет — SHADER::FParameters* PassParameters = GraphBuilder.AllocParameters<SHADER::FParameters>();
2103 Записывает в PassParameters->CommonParameters значение CommonPassParameters
2104 Записывает в PassParameters->SuccessAndFailIndexBuffer значение GraphBuilder.CreateSRV(FRDGBufferSRVDesc(SuccessAndFailIndexBuffer[1], PF_R32_UINT))
2106 Записывает в PassParameters->IndirectDispatchArgsBuffer значение IndirectDispatchArgsBuffer
2109 Объявляет — SHADER::FPermutationDomain ComputeShaderPermutationVector;
2111 Вызывает checkf(BDim.X >= 6 && BDim.X <= 8, TEXT("Number of features should be between 6 and 8"))
2112 Вызывает ComputeShaderPermutationVector.Set<SHADER::FDimNumFeature>(BDim.X)
2113 Вызывает ComputeShaderPermutationVector.Set<SHADER::FDimSolverType>(PassSolverType)
2114 Вызывает ComputeShaderPermutationVector.Set<SHADER::FDimInputMatrixType>(RegressionKernel::EInputMatrixType::Fail)
2115 Вызывает ComputeShaderPermutationVector.Set<SHADER::FDimOutputIndices>(false)
2118 Объявляет — TShaderMapRef<SHADER> ComputeShader(GetGlobalShaderMap(GMaxRHIFeatureLevel), ComputeShaderPermutationVector);
2120 Вызывает FComputeShaderUtils::AddPass( GraphBuilder, RDG_EVENT_NAME("NFOR::BatchedLinearSolverIndirect(%s on Failed)", GetLinearSolverTypeName(PassSolverType)), ERDGPassFlags::Compute, ComputeShader, PassParameters, PassParameters->IndirectDispatchArgsBuffer, 0)
2136 Операция — typedef RegressionKernel::FLinearSolverBuildIndirectDispatchArgsCS SHADER;
2137 Объявляет — SHADER::FParameters* PassParameters = GraphBuilder.AllocParameters<SHADER::FParameters>();
2139 Записывает в PassParameters->SuccessAndFailIndexBuffer значение GraphBuilder.CreateSRV(FRDGBufferSRVDesc(SuccessAndFailIndexBuffer[1], PF_R32_UINT))
2140 Записывает в PassParameters->RWIndirectDispatchArgsBuffer значение GraphBuilder.CreateUAV(FRDGBufferUAVDesc(IndirectDispatchArgsBuffer, PF_R32_UINT))
2143 Объявляет — SHADER::FPermutationDomain ComputeShaderPermutationVector;
2145 Вызывает ComputeShaderPermutationVector.Set<SHADER::FDimInputMatrixType>(RegressionKernel::EInputMatrixType::Success)
2148 Объявляет — TShaderMapRef<SHADER> ComputeShader(GetGlobalShaderMap(GMaxRHIFeatureLevel), ComputeShaderPermutationVector);
2150 Вызывает FComputeShaderUtils::AddPass( GraphBuilder, RDG_EVENT_NAME("NFOR::BuildIndirectDispatchCS"), ERDGPassFlags::Compute, ComputeShader, PassParameters, FIntVector(1, 1, 1))
2159 Объявляет — const float LambdaExponent = -7.0f;
2160 Операция — typedef RegressionKernel::FLinearSolverIndirectCS SHADER;
2161 Объявляет — RegressionKernel::FLinearSolverCS::ESolverType PassSolverType = RegressionKernel::FLinearSolverCS::ESolverType::Cholesky;
2162 Объявляет — SHADER::FParameters* PassParameters = GraphBuilder.AllocParameters<SHADER::FParameters>();
2164 Записывает в PassParameters->CommonParameters значение CommonPassParameters
2165 Записывает в PassParameters->SuccessAndFailIndexBuffer значение GraphBuilder.CreateSRV(FRDGBufferSRVDesc(SuccessAndFailIndexBuffer[1], PF_R32_UINT))
2166 Записывает в PassParameters->IndirectDispatchArgsBuffer значение IndirectDispatchArgsBuffer
2167 Записывает в PassParameters->CommonParameters.Lambda значение FMath::Pow(10, LambdaExponent)
2170 Объявляет — SHADER::FPermutationDomain ComputeShaderPermutationVector;
2172 Вызывает checkf(BDim.X >= 6 && BDim.X <= 8, TEXT("Number of features should be between 6 and 8"))
2173 Вызывает ComputeShaderPermutationVector.Set<SHADER::FDimNumFeature>(BDim.X)
2174 Вызывает ComputeShaderPermutationVector.Set<SHADER::FDimSolverType>(PassSolverType)
2175 Вызывает ComputeShaderPermutationVector.Set<SHADER::FDimInputMatrixType>(RegressionKernel::EInputMatrixType::Success)
2176 Вызывает ComputeShaderPermutationVector.Set<SHADER::FDimOutputIndices>(false)
2179 Объявляет — TShaderMapRef<SHADER> ComputeShader(GetGlobalShaderMap(GMaxRHIFeatureLevel), ComputeShaderPermutationVector);
2181 Вызывает FComputeShaderUtils::AddPass( GraphBuilder, RDG_EVENT_NAME("NFOR::BatchedLinearSolverIndirect(%s on Succeeded, Lambda=1e%.1f)", GetLinearSolverTypeName(PassSolverType), LambdaExponent), ERDGPassFlags::Compute, ComputeShader, PassParameters, PassParameters->IndirectDispatchArgsBuffer, 0)
```

<a id="sym-276899"></a>

## NFORDenoise::SolveWeightedLSR

Plugins/Experimental/NFORDenoise/Source/NFORDenoise/Private/NFORDenoiseCS.cpp, строка 2194 · function

```
void NFORDenoise::SolveWeightedLSR(FRDGBuilder & GraphBuilder,const FSceneView & View,const FRDGBufferRef & Feature,const FRDGTextureRef & Radiance,const FRDGBufferRef & NonLocalMeanWeightsBuffer,const FRDGTextureRef & FilteredRadiance,const FWeightedLSRDesc & WeightedLSRDesc,const FRDGBufferRef Radiances,const FRDGTextureRef & SourceAlbedo)
```

AST · строки 2194–2340

```
2207 Вызывает RDG_EVENT_SCOPE(GraphBuilder, "SolveWeightedLSR")
2209 Объявляет — FIntPoint TextureSize = Radiance->Desc.Extent;
2211 Если (GetRegressionDevice() == ERegressionDevice::CPU)
2213   Вызывает SolveWeightedLSRCPU( GraphBuilder, View, Feature, Radiance, NonLocalMeanWeightsBuffer, FilteredRadiance, WeightedLSRDesc, Radiances, SourceAlbedo)
2224   Завершает вызов без значения
2227 Вызывает checkf(WeightedLSRDesc.SolverType == EWeightedLSRSolverType::Tiled,TEXT("The weighted LSR solver should select tiled"))
2229 Объявляет — FIntPoint XDimension = FIntPoint(WeightedLSRDesc.NumOfWeightsPerPixel, WeightedLSRDesc.NumOfFeatureChannelsPerFrame);
2230 Объявляет — int PatchDistance = (FMath::Sqrt(float(WeightedLSRDesc.NumOfWeightsPerPixel / WeightedLSRDesc.NumOfFrames)) - 1) / 2;
2233 Объявляет — FRDGBufferRef AMatrix = nullptr;
2234 Объявляет — FRDGBufferRef BMatrix = nullptr;
2236 Записывает в AMatrix значение ApplyBatchedInPlaceMatrixMultiplication( GraphBuilder, View, Feature, XDimension, NonLocalMeanWeightsBuffer, WeightedLSRDesc.NumOfWeightsPerPixel, FIntPoint(WeightedLSRDesc.Width, WeightedLSRDesc.Height), PatchDistance, RegressionKernel::EWeightedMultiplicationType::Quadratic)
2247 Записывает в BMatrix значение ApplyBatchedInPlaceMatrixMultiplication( GraphBuilder, View, Feature, XDimension, NonLocalMeanWeightsBuffer, WeightedLSRDesc.NumOfWeightsPerPixel, FIntPoint(WeightedLSRDesc.Width, WeightedLSRDesc.Height), PatchDistance, RegressionKernel::EWeightedMultiplicationType::Generalized, Radiances, FIntPoint(WeightedLSRDesc.NumOfWeightsPerPixel, WeightedLSRDesc.NumOfRadianceChannelsPerFrame))
2262 Объявляет — const bool bFeatureAddConstant = ShouldFeatureAddConstant();
2263 Объявляет — const int32 NumOfAdditionalFeatures = bFeatureAddConstant ? 1 : 0;
2264 Объявляет — const int32 NumOfElementsPerRow = WeightedLSRDesc.Width;
2265 Объявляет — const int32 NumOfElements = WeightedLSRDesc.Width * WeightedLSRDesc.Height;
2266 Объявляет — const int32 TotalNumOfFeaturesPerFrame = WeightedLSRDesc.NumOfFeatureChannelsPerFrame + NumOfAdditionalFeatures;
2268 Объявляет — FIntPoint BDim = FIntPoint(TotalNumOfFeaturesPerFrame, WeightedLSRDesc.NumOfRadianceChannelsPerFrame);
2269 Объявляет — FRDGBufferRef ReconstructionWeights = RegressionKernel::AllocateMatrixfBuffer( GraphBuilder, NumOfElements, BDim.X, BDim.Y, TEXT("NFOR.WeightedLSR.ReconstructWeights"));
2275 Если (GetLinearSolverDevice() == ELinearSolverDevice::CPU)
2277   Вызывает SolveLinearEquationCPU( GraphBuilder, AMatrix, BMatrix, NumOfElements, BDim, ReconstructionWeights)
2285 Иначе
2287   Вызывает ApplyLinearSolverGPU( GraphBuilder, AMatrix, BMatrix, BDim, ReconstructionWeights, WeightedLSRDesc, TotalNumOfFeaturesPerFrame, NumOfElements, NumOfElementsPerRow)
2301 Вызывает AddClearUAVPass(GraphBuilder,GraphBuilder.CreateUAV(FilteredRadiance), 0.0f, ERDGPassFlags::Compute)
2303 Объявляет — const int32 ReconstructDebugFrameIndex = GetReconstructionDebugFrameIndex();
2304 Объявляет — const bool IsReconstructDebugEnabled = ReconstructDebugFrameIndex >= 0;
2306 Цикл — for (int32 FrameIndex = 0; FrameIndex < WeightedLSRDesc.NumOfFrames; ++FrameIndex)
2308   Если (IsReconstructDebugEnabled)
2310     Записывает в FrameIndex значение FMath::Min(ReconstructDebugFrameIndex, WeightedLSRDesc.NumOfFrames - 1)
2313   Объявляет — RegressionKernel::FReconstructSpatialTemporalImage::EReconstructionType ReconstructionType = GetReconstructionType(FrameIndex, GetDenoisingFrameIndex(View,WeightedLSRDesc.NumOfFrames));
2316   Вызывает ReconstructByFrame( GraphBuilder, Feature, ReconstructionWeights, NonLocalMeanWeightsBuffer, FilteredRadiance, SourceAlbedo, WeightedLSRDesc, FrameIndex, ReconstructionType)
2327   Если (IsReconstructDebugEnabled)
2329     Выходит из ближайшего цикла или switch — break;
2335 Если (GetPreAlbedoDivideRecoverPhase()== EAlbedoDivideRecoverPhase::Final)
2337   Объявляет — FIntPoint SourcePosition = WeightedLSRDesc.TileStartPosition - WeightedLSRDesc.Offset;
2338   Вызывает AddMultiplyTextureRegionPass(GraphBuilder, SourceAlbedo, FilteredRadiance, true, SourcePosition, FIntPoint::ZeroValue, WeightedLSRDesc.TextureSize)
```

<a id="sym-276900"></a>

## NFORDenoise::GetNumOfCombinedFeatureChannels

Plugins/Experimental/NFORDenoise/Source/NFORDenoise/Private/NFORDenoiseCS.cpp, строка 2342 · function

```
int32 NFORDenoise::GetNumOfCombinedFeatureChannels(const TArray<FFeatureDesc> & FeatureDescs)
```

AST · строки 2342–2352

```
2343 Объявляет — int NumOfChannels = 0;
2344 Перебор — for (FFeatureDesc FeatureDesc : FeatureDescs)
2346   Если (FeatureDesc.Feature.Image)
2348     Обновляет NumOfChannels операцией += с FeatureDesc.Feature.ChannelCount
2351 Возвращает NumOfChannels
```

<a id="sym-276901"></a>

## NFORDenoise::CollaborativeRegression

Plugins/Experimental/NFORDenoise/Source/NFORDenoise/Private/NFORDenoiseCS.cpp, строка 2354 · function

```
FRDGTextureRef NFORDenoise::CollaborativeRegression(FRDGBuilder & GraphBuilder,const FSceneView & View,const TArray<FRadianceDesc> & Radiances,const TArray<FFeatureDesc> & Features,const FNonLocalMeanParameters & RadianceNonLocalMeanParameters)
```

AST · строки 2354–2584

```
2361 Объявляет — const int32 NumOfFeatures = Features.Num();
2362 Объявляет — const int32 NumOfRadiances = Radiances.Num();
2363 Объявляет — const int32 SourceIndex = GetDenoisingFrameIndex(View,NumOfRadiances);
2365 Объявляет — const int SearchingPatchSize = (RadianceNonLocalMeanParameters.PatchDistance * 2 + 1);
2366 Объявляет — const int NumberOfWeightsPerPixel = SearchingPatchSize * SearchingPatchSize;
2369 Объявляет — FIntPoint TextureSize = Radiances[0].Data.Image->Desc.Extent;
2370 Объявляет — const int32 NumOfTilesOneSide = GetNumOfTiles(TextureSize);
2371 Объявляет — FIntPoint NumOfTiles = FIntPoint(NumOfTilesOneSide, NumOfTilesOneSide);
2372 Объявляет — const int32 TotalTileCount = NumOfTilesOneSide * NumOfTilesOneSide;
2374 Объявляет — FIntPoint TileSize = FMath::DivideAndRoundUp(TextureSize, NumOfTiles);
2375 Объявляет — FIntPoint PaddingTileOffset = RadianceNonLocalMeanParameters.PatchDistance;
2376 Объявляет — FIntPoint PaddedTileSize = TileSize + PaddingTileOffset * 2;
2377 Объявляет — FIntRect PaddedTileRect = FIntRect(FIntPoint(0,0), PaddedTileSize);
2378 Объявляет — const int NumOfCombinedFeatureChannels = GetNumOfCombinedFeatureChannels(Features);
2380 Объявляет — const int32 NonLocalMeanSingleFrameWeightSize = GetNonLocalMeanSingleFrameWeightBufferSize(TileSize, NumberOfWeightsPerPixel);
2381 Объявляет — const int32 BytesPerElement = sizeof(float);
2382 Объявляет — FRDGBufferDesc NonLocalMeanSingleFrameWeightsBufferDesc = FRDGBufferDesc::CreateBufferDesc(BytesPerElement, NonLocalMeanSingleFrameWeightSize);
2384 Объявляет — FRDGBufferRef NonLocalMeanSingleFrameWeightsBuffer = GraphBuilder.CreateBuffer(NonLocalMeanSingleFrameWeightsBufferDesc, TEXT("NFOR.NLMSingleFrameWeightsBuffer"));
2386 Объявляет — FRDGBufferRef NonLocalMeanWeightsBuffer = nullptr;
2387 Если (NumOfRadiances > 1)
2389   Объявляет — FRDGBufferDesc NonLocalFrameWeightsBufferDesc = FRDGBufferDesc::CreateBufferDesc(BytesPerElement, NonLocalMeanSingleFrameWeightSize * NumOfRadiances);
2391   Записывает в NonLocalMeanWeightsBuffer значение GraphBuilder.CreateBuffer(NonLocalFrameWeightsBufferDesc, TEXT("NFOR.NLMWeightsBuffer"))
2393 Иначе
2395   Записывает в NonLocalMeanWeightsBuffer значение NonLocalMeanSingleFrameWeightsBuffer
2398 Объявляет — FRDGBufferDesc CombinedFeatureDesc = FRDGBufferDesc::CreateBufferDesc(GetFeatureBytesPerElement(), PaddedTileSize.X * PaddedTileSize.Y * NumOfCombinedFeatureChannels);
2399 Объявляет — FRDGBufferRef CombinedFeatures = GraphBuilder.CreateBuffer(CombinedFeatureDesc, TEXT("NFOR.CombinedFeatures"));
2401 Объявляет — const int32 NumOfCombinedRadianceChannels = GetNumOfCombinedFeatureChannels(Radiances);
2402 Объявляет — FRDGBufferDesc CombinedRadianceDesc = FRDGBufferDesc::CreateBufferDesc(BytesPerElement * 4, PaddedTileSize.X * PaddedTileSize.Y * NumOfRadiances);
2403 Объявляет — FRDGBufferRef CombinedRadiances = GraphBuilder.CreateBuffer(CombinedRadianceDesc, TEXT("NFOR.CombinedRadiances"));
2405 Объявляет — FRDGTextureDesc FilteredRadianceDesc = Radiances[SourceIndex].Data.Image->Desc;
2407 Обновляет FilteredRadianceDesc.Flags операцией |= с TexCreate_RenderTargetable
2409 Если (FilteredRadianceDesc.Format == EPixelFormat::PF_FloatRGBA)
2411   Записывает в FilteredRadianceDesc.Format значение EPixelFormat::PF_A32B32G32R32F
2414 Объявляет — FRDGTextureRef FilteredRadiance = GraphBuilder.CreateTexture(FilteredRadianceDesc, TEXT("NFOR.FilteredRadiance"));
2416 Объявляет — FRDGTextureDesc RadianceTileDesc = FilteredRadianceDesc;
2417 Записывает в RadianceTileDesc.Extent значение PaddedTileSize
2418 Объявляет — FRDGTextureRef RadianceTileTexture = GraphBuilder.CreateTexture(RadianceTileDesc, TEXT("NFOR.RadianceTile"));
2419 Объявляет — FRDGTextureRef DenoisedTileTexture = GraphBuilder.CreateTexture(RadianceTileDesc, TEXT("NFOR.DenoisedRadianceTile"));
2421 Вызывает RDG_EVENT_SCOPE(GraphBuilder, "CollaborativeRegression (bandwidth=%.2f)", RadianceNonLocalMeanParameters.Bandwidth)
2423 Вызывает AddClearUAVPass(GraphBuilder, GraphBuilder.CreateUAV(FilteredRadiance), FLinearColor::Transparent, ERDGPassFlags::Compute)
2425 Объявляет — auto GetTileIndex = [TotalTileCount, NumOfTilesOneSide](int32 Index) { // TODO: generate tiles first and then iterate on tiles? if (IsTileDebugEnabled()) { if (GetTileDebugIndex() < 0) { Index = TotalTileCount / 2 - NumOfTilesOneSide / 2; } else { Index = GetTileDebugIndex(); } } return Index; };
2443 Цикл — for (int32 i = 0; i < TotalTileCount; ++i)
2445   Объявляет — int32 TileIndex = GetTileIndex(i);
2447   Объявляет — FIntPoint TileStartPoint = FIntPoint(TileIndex % NumOfTiles.X, TileIndex / NumOfTiles.X) * TileSize;
2448   Объявляет — FIntRect TileRegion = FIntRect(FIntPoint(0), TileSize) + TileStartPoint;
2449   Объявляет — FIntRect PaddedTileRegion = PaddedTileRect + TileStartPoint - PaddingTileOffset;
2451   Вызывает RDG_EVENT_SCOPE(GraphBuilder, "Tile (Index=%d)", TileIndex)
2455   Вызывает RDG_EVENT_SCOPE(GraphBuilder, "GetNLMWeights (T=%d)", NumOfRadiances)
2457   Цикл — for (int32 RadianceId = 0; RadianceId < NumOfRadiances; ++RadianceId)
2459     Вызывает GetNLMWeights( GraphBuilder, View, Radiances[SourceIndex], Radiances[RadianceId], NonLocalMeanSingleFrameWeightsBuffer, TileRegion, RadianceNonLocalMeanParameters)
2468     Если (NumOfRadiances > 1)
2470       Вызывает AddCopyBufferPass(GraphBuilder, NonLocalMeanWeightsBuffer, NonLocalMeanSingleFrameWeightSize * BytesPerElement * RadianceId, NonLocalMeanSingleFrameWeightsBuffer, 0, NonLocalMeanSingleFrameWeightSize * BytesPerElement)
2478   Вызывает RDG_EVENT_SCOPE(GraphBuilder, "GetRadiances (T=%d)", NumOfRadiances)
2480   Объявляет — int32 BufferChannelOffset = 0;
2482   Цикл — for (int32 RadianceId = 0; RadianceId < NumOfRadiances; ++RadianceId)
2484     Вызывает AddCopyMirroredTexturePass(GraphBuilder, Radiances[RadianceId].Data.Image, RadianceTileTexture, PaddedTileRegion.Min, FIntPoint::ZeroValue, PaddedTileSize)
2486     Объявляет — FNFORTextureDesc Texture = Radiances[RadianceId].Data;
2488     Вызывает AddCopyTextureToBufferPass(GraphBuilder, Texture.Image, CombinedRadiances, Texture.ChannelOffset, Texture.ChannelCount, Texture.NumOfChannel, BufferChannelOffset, NumOfCombinedRadianceChannels, PaddedTileRegion)
2496     Обновляет BufferChannelOffset операцией += с Texture.ChannelCount
2499   Вызывает checkf(BufferChannelOffset == NumOfCombinedRadianceChannels, TEXT("Number of channels used by radiances does not match the channel count in the buffer."))
2504   Вызывает RDG_EVENT_SCOPE(GraphBuilder, "GetFeatureVectors (TxF=%dx%d)", NumOfRadiances, NumOfFeatures / NumOfRadiances)
2506   Объявляет — int32 BufferChannelOffset = 0;
2508   Цикл — for (int32 FeatureId = 0; FeatureId < NumOfFeatures; ++FeatureId)
2510     Объявляет — FNFORTextureDesc Texture = Features[FeatureId].Data;
2512     Вызывает AddCopyTextureToBufferPass(GraphBuilder, Texture.Image, CombinedFeatures, Texture.ChannelOffset, Texture.ChannelCount, Texture.NumOfChannel, BufferChannelOffset, NumOfCombinedFeatureChannels, PaddedTileRegion)
2520     Обновляет BufferChannelOffset операцией += с Texture.ChannelCount
2523   Вызывает checkf(BufferChannelOffset == NumOfCombinedFeatureChannels, TEXT("Number of channels used by feature does not match the channel count in the buffer."))
2528   Объявляет — FWeightedLSRDesc WeightedLSRDesc;
2530   Записывает в WeightedLSRDesc.NumOfFeatureChannels значение NumOfCombinedFeatureChannels
2531   Записывает в WeightedLSRDesc.NumOfFeatureChannelsPerFrame значение NumOfCombinedFeatureChannels / NumOfRadiances
2532   Записывает в WeightedLSRDesc.NumOfWeightsPerPixel значение NumberOfWeightsPerPixel * NumOfRadiances
2533   Записывает в WeightedLSRDesc.NumOfWeightsPerPixelPerFrame значение NumberOfWeightsPerPixel
2534   Записывает в WeightedLSRDesc.NumOfRadianceChannels значение NumOfCombinedRadianceChannels
2535   Записывает в WeightedLSRDesc.NumOfRadianceChannelsPerFrame значение NumOfCombinedRadianceChannels / NumOfRadiances
2537   Записывает в WeightedLSRDesc.Width значение TileSize.X
2538   Записывает в WeightedLSRDesc.Height значение TileSize.Y
2539   Записывает в WeightedLSRDesc.Offset значение PaddingTileOffset
2540   Записывает в WeightedLSRDesc.TileStartPosition значение TileStartPoint
2541   Записывает в WeightedLSRDesc.NumOfFrames значение NumOfRadiances
2542   Записывает в WeightedLSRDesc.TextureSize значение RadianceTileTexture->Desc.Extent
2543   Записывает в WeightedLSRDesc.SolverType значение EWeightedLSRSolverType::Tiled
2546   Объявляет — const int SourceAlbedoFeatureIndex = (NumOfFeatures / NumOfRadiances) * SourceIndex;
2548   Вызывает SolveWeightedLSR( GraphBuilder, View, CombinedFeatures, RadianceTileTexture, NonLocalMeanWeightsBuffer, DenoisedTileTexture, WeightedLSRDesc, CombinedRadiances, Features[SourceAlbedoFeatureIndex].Data.Image)
2561   Вызывает AddAccumulateTextureRegionPass(GraphBuilder, DenoisedTileTexture, FilteredRadiance, FIntPoint::ZeroValue, PaddedTileRegion.Min, PaddedTileSize)
2563   Если (IsTileDebugEnabled())
2565     Выходит из ближайшего цикла или switch — break;
2570 Вызывает AddNormalizeTexturePass(GraphBuilder, FilteredRadiance)
2574 Объявляет — FRDGTextureDesc FilteredRadianceOutputDesc = Radiances[SourceIndex].Data.Image->Desc;
2575 Если (FilteredRadianceOutputDesc.Format == EPixelFormat::PF_FloatRGBA)
2577   Объявляет — FRDGTextureRef FilteredRadianceOutputTexture = GraphBuilder.CreateTexture(FilteredRadianceOutputDesc, TEXT("NFOR.FilteredRadiance.Output"));
2578   Вызывает AddCopyMirroredTexturePass(GraphBuilder, FilteredRadiance, FilteredRadianceOutputTexture)
2579   Записывает в FilteredRadiance значение FilteredRadianceOutputTexture
2583 Возвращает FilteredRadiance
```

<a id="sym-276902"></a>

## NFORDenoise::CollaborativeRegression::__anonaa0ccff60102

Plugins/Experimental/NFORDenoise/Source/NFORDenoise/Private/NFORDenoiseCS.cpp, строка 2426 · function

```
NFORDenoise::CollaborativeRegression::__anonaa0ccff60102(int32 Index)
```

Лямбда AST · строки 2426–2440

```
2425 Захват лямбды — [TotalTileCount, NumOfTilesOneSide]
2428 Если (IsTileDebugEnabled())
2430   Если (GetTileDebugIndex() < 0)
2432     Записывает в Index значение TotalTileCount / 2 - NumOfTilesOneSide / 2
2434   Иначе
2436     Записывает в Index значение GetTileDebugIndex()
2439 Возвращает Index
```

<a id="sym-276903"></a>

## NFORDenoise::MSEEstimation

Plugins/Experimental/NFORDenoise/Source/NFORDenoise/Private/NFORDenoiseCS.cpp, строка 2589 · function

```
FNFORTextureDesc NFORDenoise::MSEEstimation(FRDGBuilder & GraphBuilder,const FSceneView & View,const FRadianceDesc & Radiance,const FRDGTextureRef FilteredImage)
```

AST · строки 2589–2626

```
2595 Объявляет — FIntPoint TextureSize = Radiance.Data.Image->Desc.Extent;
2596 Объявляет — FRDGTextureDesc Desc = Radiance.Variance.Image->Desc;
2597 Записывает в Desc.Format значение PF_R32_FLOAT
2598 Объявляет — FRDGTextureRef MSE = GraphBuilder.CreateTexture(Desc, TEXT("NFOR.MSE"));
2599 Объявляет — NFORDenoise::FNFORTextureDesc NFORMSETexture(MSE, 0, 1, 1);
2601 Операция — typedef FMSEEstimationCS SHADER;
2602 Объявляет — SHADER::FParameters* PassParameters = GraphBuilder.AllocParameters<SHADER::FParameters>();
2604 Записывает в PassParameters->Variance значение GraphBuilder.CreateSRV(FRDGTextureSRVDesc::Create(Radiance.Variance.Image))
2605 Записывает в PassParameters->Image значение GraphBuilder.CreateSRV(FRDGTextureSRVDesc::Create(Radiance.Data.Image))
2606 Записывает в PassParameters->FilteredImage значение GraphBuilder.CreateSRV(FRDGTextureSRVDesc::Create(FilteredImage))
2607 Записывает в PassParameters->TextureSize значение TextureSize
2608 Записывает в PassParameters->VarianceChannelOffset значение Radiance.Variance.ChannelOffset
2609 Записывает в PassParameters->MSE значение GraphBuilder.CreateUAV(NFORMSETexture.Image)
2612 Объявляет — SHADER::FPermutationDomain ComputeShaderPermutationVector;
2613 Вызывает ComputeShaderPermutationVector.Set<SHADER::FDimensionVarianceType>(Radiance.VarianceType)
2614 Объявляет — FGlobalShaderMap* GlobalShaderMap = GetGlobalShaderMap(GMaxRHIFeatureLevel);
2615 Объявляет — TShaderMapRef<SHADER> ComputeShader(GlobalShaderMap, ComputeShaderPermutationVector);
2617 Вызывает FComputeShaderUtils::AddPass( GraphBuilder, RDG_EVENT_NAME("NFOR::MSEEstimation (Dim=%d,%d)", TextureSize.X, TextureSize.Y), ERDGPassFlags::Compute, ComputeShader, PassParameters, FComputeShaderUtils::GetGroupCount(TextureSize, NON_LOCAL_MEAN_THREAD_GROUP_SIZE))
2625 Возвращает NFORMSETexture
```

<a id="sym-276904"></a>

## NFORDenoise::FilterFeatures

Plugins/Experimental/NFORDenoise/Source/NFORDenoise/Private/NFORDenoiseCS.cpp, строка 2631 · function

```
void NFORDenoise::FilterFeatures(FRDGBuilder & GraphBuilder,const FSceneView & View,const TArray<FFeatureDesc> & FeatureDescs)
```

AST · строки 2631–2666

```
2637 Объявляет — FNonLocalMeanParameters FeatureNonLocalMeanParameters = GetFeatureNonLocalMeanParameters(0.5f);
2639 Объявляет — const int NumOfFeatures = FeatureDescs.Num();
2641 Объявляет — int32 BufferChannelOffset = 0;
2642 Цикл — for (int i = 0; i < NumOfFeatures; ++i)
2644   Если (FeatureDescs[i].Feature.Image == nullptr || FeatureDescs[i].bCleanFeature)
2647     Переходит к следующей итерации — continue;
2650   Объявляет — const FFeatureDesc& FeatureDesc = FeatureDescs[i];
2651   Объявляет — FRDGTextureRef Feature = FeatureDesc.Feature.Image;
2652   Объявляет — FRDGTextureRef FilterdFeature = GraphBuilder.CreateTexture(Feature->Desc, TEXT("NFOR.FilteredFeature"));
2654   Вызывает ApplyNonLocalMeanFilterIfRequired( GraphBuilder, View, FeatureNonLocalMeanParameters, FeatureDesc.Feature, FeatureDesc.Variance, FeatureDesc.VarianceType, FilterdFeature, GetFeatureTileSizeDownScale())
2664   Вызывает AddCopyTexturePass(GraphBuilder, FilterdFeature, Feature)
```

<a id="sym-276905"></a>

## NFORDenoise::FilterMain

Plugins/Experimental/NFORDenoise/Source/NFORDenoise/Private/NFORDenoiseCS.cpp, строка 2668 · function

```
bool NFORDenoise::FilterMain(FRDGBuilder & GraphBuilder,const FSceneView & View,const TArray<FRadianceDesc> & Radiances,const TArray<FFeatureDesc> & FeatureDescs,const FRDGTextureRef & DenoisedRadiance)
```

AST · строки 2668–2919

```
2699 Объявляет — const int32 NumOfTemporalFrames = Radiances.Num();
2700 Объявляет — const int32 NumOfFeatures = FeatureDescs.Num();
2701 Объявляет — const int32 NumOfFeaturesPerFrame = NumOfFeatures / NumOfTemporalFrames;
2702 Объявляет — const int32 SourceRadianceIndex = GetDenoisingFrameIndex(View,NumOfTemporalFrames);
2707 Вызывает RDG_EVENT_SCOPE(GraphBuilder, "Preprocessing")
2710 Цикл — for (int i = 0; i < 1; ++i)
2712   Объявляет — const FFeatureDesc& Albedo = FeatureDescs[i * NumOfFeaturesPerFrame + 0];
2713   Объявляет — const FFeatureDesc& Normal = FeatureDescs[i * NumOfFeaturesPerFrame + 1];
2716   Вызывает AddAdjustFeatureRangePass(GraphBuilder, Albedo, GetFeatureMaxAlbedoGrayscale())
2717   Вызывает AddAdjustFeatureRangePass(GraphBuilder, Normal, GetFeatureMaxNormalLength())
2719   Если (IsPreAlbedoDivideEnabled())
2721     Объявляет — FRDGTextureRef AlbedoTex = Albedo.Feature.Image;
2722     Объявляет — FRDGTextureRef NormalTex = Normal.Feature.Image;
2723     Объявляет — FRDGTextureRef NormalVarianceTex = Normal.Variance.Image;
2724     Объявляет — FRDGTextureRef MaskTexture = NFORDenoise::GetPreAlbedoDivideMask(GraphBuilder, View, NormalTex, NormalVarianceTex);
2726     Объявляет — FLinearColor RGBOffset = NFORDenoise::GetPreAlbedoDivideAlbedoOffset();
2728     Вызывает NFORDenoise::AddAccumulateConstantRegionPass(GraphBuilder, RGBOffset, AlbedoTex, MaskTexture)
2730     Объявляет — FRDGTextureRef RadianceTexture = Radiances[i].Data.Image;
2731     Объявляет — FRDGTextureRef RadianceVarianceTexture = Radiances[i].Variance.Image;
2734     Вызывает NFORDenoise::AddDivideTextureRegionPass(GraphBuilder, AlbedoTex, RadianceTexture)
2735     Вызывает NFORDenoise::AddNormalizeRadianceVariancePass(GraphBuilder, AlbedoTex, RadianceVarianceTexture)
2739 Объявляет — TArray<FFeatureDesc> LatestFrameFeature = TArray<FFeatureDesc>(FeatureDescs.GetData(), NumOfFeaturesPerFrame);
2740 Вызывает NFORDenoise::FilterFeatures(GraphBuilder, View, LatestFrameFeature)
2744 Объявляет — EDenoiseFrameCountCondition Condition = GetFrameCountCoundition();
2746 Если (Condition == EDenoiseFrameCountCondition::Equal && SourceRadianceIndex == INDEX_NONE)
2749   Возвращает false
2753 Объявляет — TArray<FRDGTextureRef> FilteredImages = {};
2754 Объявляет — TArray<FNFORTextureDesc> FilteredMSEs = {};
2755 Объявляет — TArray<float> Bandwidths = GetBandwidthsConfiguration();
2757 Объявляет — const bool bPerformBandwidthSelection = IsBandwidthSelectionEnabled() && Bandwidths.Num() == 2;
2758 Объявляет — const FRadianceDesc& SourceRadiance = Radiances[SourceRadianceIndex];
2759 Объявляет — const int32 RadiancePatchSize = GetNonLocalMeanRadiancePatchSize();
2760 Объявляет — const int32 RadiancePatchDistance = GetNonLocalMeanRadiancePatchDistance();
2762 Цикл — for (int i = 0; i < Bandwidths.Num(); ++i)
2765   Объявляет — FNonLocalMeanParameters RadianceNonLocalMeanParameters = GetNonLocalMeanParameters(RadiancePatchSize, RadiancePatchDistance, Bandwidths[i]);
2766   Объявляет — FRDGTextureRef FilteredImage = CollaborativeRegression(GraphBuilder, View, Radiances, FeatureDescs, RadianceNonLocalMeanParameters);
2768   Вызывает FilteredImages.Add(FilteredImage)
2771   Если (bPerformBandwidthSelection)
2773     Объявляет — FNFORTextureDesc MSE = MSEEstimation(GraphBuilder, View, SourceRadiance, FilteredImage);
2776     Объявляет — FRDGTextureRef FilteredMSETexure = GraphBuilder.CreateTexture(MSE.Image->Desc, TEXT("NFOR.FilteredMSE"));
2777     Объявляет — FNonLocalMeanParameters MSENonLocalMeanParameters = GetNonLocalMeanParameters(1, RadiancePatchDistance, ShouldBandwidthSelectionMSEPreserveDetail() ? Bandwidths[i]: 1.0f);
2780     Вызывает ApplyNonLocalMeanFilterIfRequired( GraphBuilder, View, MSENonLocalMeanParameters, MSE, SourceRadiance.Variance, SourceRadiance.VarianceType, FilteredMSETexure)
2789     Объявляет — FNFORTextureDesc FilterdMSE = MSE;
2790     Записывает в FilterdMSE.Image значение FilteredMSETexure
2792     Вызывает FilteredMSEs.Add(FilterdMSE)
2796 Если (bPerformBandwidthSelection)
2798   Вызывает RDG_EVENT_SCOPE(GraphBuilder, "BandwidthSelection")
2800   Объявляет — FGlobalShaderMap* GlobalShaderMap = GetGlobalShaderMap(GMaxRHIFeatureLevel);
2801   Объявляет — FRDGTextureDesc Desc = FilteredMSEs[0].Image->Desc;
2802   Объявляет — FNFORTextureDesc NFORSelectionMap = FilteredMSEs[0];
2803   Записывает в NFORSelectionMap.Image значение GraphBuilder.CreateTexture(Desc, TEXT("NFOR.SelectionMap"))
2804   Объявляет — FIntPoint TextureSize = Desc.Extent;
2806   Операция — typedef FGenerateSelectionMapCS SHADER;
2807   Объявляет — SHADER::FParameters* PassParameters = GraphBuilder.AllocParameters<SHADER::FParameters>();
2809   Записывает в PassParameters->FilteredMSEs[0] значение GraphBuilder.CreateSRV(FRDGTextureSRVDesc::Create(FilteredMSEs[0].Image))
2810   Записывает в PassParameters->FilteredMSEs[1] значение GraphBuilder.CreateSRV(FRDGTextureSRVDesc::Create(FilteredMSEs[1].Image))
2811   Записывает в PassParameters->TextureSize значение TextureSize
2812   Записывает в PassParameters->RWSelectionMap значение GraphBuilder.CreateUAV(NFORSelectionMap.Image)
2815   Объявляет — TShaderMapRef<SHADER> ComputeShader(GlobalShaderMap);
2817   Вызывает FComputeShaderUtils::AddPass( GraphBuilder, RDG_EVENT_NAME("NFOR::GenerateSelectionMap (Dim=%d,%d)", TextureSize.X, TextureSize.Y), ERDGPassFlags::Compute, ComputeShader, PassParameters, FComputeShaderUtils::GetGroupCount(TextureSize, NON_LOCAL_MEAN_THREAD_GROUP_SIZE))
2827   Объявляет — FRDGTextureRef FilteredSelectionMap = GraphBuilder.CreateTexture(Desc, TEXT("NFOR.FilteredSelectionMap"));
2829   Объявляет — FNonLocalMeanParameters SelectionMapNonLocalMeanParameters = GetNonLocalMeanParameters(1, RadiancePatchDistance, ShouldBandwidthSelectionMapPreserveDetail() ? Bandwidths[0] : 1.0f);
2832   Вызывает ApplyNonLocalMeanFilterIfRequired( GraphBuilder, View, SelectionMapNonLocalMeanParameters, NFORSelectionMap, SourceRadiance.Variance, SourceRadiance.VarianceType, FilteredSelectionMap)
2843   Операция — typedef FCombineFilteredImageCS SHADER;
2844   Объявляет — SHADER::FParameters* PassParameters = GraphBuilder.AllocParameters<SHADER::FParameters>();
2846   Записывает в PassParameters->FilteredImages[0] значение GraphBuilder.CreateSRV(FRDGTextureSRVDesc::Create(FilteredImages[0]))
2847   Записывает в PassParameters->FilteredImages[1] значение GraphBuilder.CreateSRV(FRDGTextureSRVDesc::Create(FilteredImages[1]))
2848   Записывает в PassParameters->SelectionMap значение GraphBuilder.CreateSRV(FRDGTextureSRVDesc::Create(FilteredSelectionMap))
2849   Записывает в PassParameters->TextureSize значение TextureSize
2850   Записывает в PassParameters->RWFilteredImage значение GraphBuilder.CreateUAV(DenoisedRadiance)
2853   Объявляет — TShaderMapRef<SHADER> ComputeShader(GlobalShaderMap);
2855   Вызывает FComputeShaderUtils::AddPass( GraphBuilder, RDG_EVENT_NAME("NFOR::ApplySelectionMap (Dim=%d,%d)", TextureSize.X, TextureSize.Y), ERDGPassFlags::Compute, ComputeShader, PassParameters, FComputeShaderUtils::GetGroupCount(TextureSize, NON_LOCAL_MEAN_THREAD_GROUP_SIZE))
2867 Иначе
2870   Вызывает AddCopyMirroredTexturePass(GraphBuilder, FilteredImages[0], DenoisedRadiance)
2874 Вызывает RDG_EVENT_SCOPE(GraphBuilder, "Postprocessing")
2878 Объявляет — FRDGTextureRef RadianceAlpha = Radiances[SourceRadianceIndex].Data.Image;
2879 Если (ShouldDenoiseAlpha())
2882   Объявляет — FRDGTextureRef RadianceAlphaVariance = Radiances[SourceRadianceIndex].Variance.Image;
2883   Объявляет — EVarianceType VarianceType = Radiances[SourceRadianceIndex].VarianceType;
2884   Объявляет — FRDGTextureDesc AlphaTextureDesc = RadianceAlpha->Desc;
2885   Записывает в AlphaTextureDesc.Format значение PF_R32_FLOAT
2886   Объявляет — FRDGTextureRef RawAlphaTexture = GraphBuilder.CreateTexture(AlphaTextureDesc, TEXT("NFOR.RawAlphaTexture"));
2887   Объявляет — FRDGTextureRef FilteredAlphaTexture = GraphBuilder.CreateTexture(AlphaTextureDesc, TEXT("NFOR.DenoisedAlphaTexture"));
2890   Объявляет — const int32 AlphaChannelIndex = 3;
2892   Вызывает AddCopyMirroredTexturePass(GraphBuilder, RadianceAlpha, RawAlphaTexture, AlphaChannelIndex, ETextureCopyType::TargetSingleChannel)
2894   Объявляет — FNFORTextureDesc AlphaTexture = FNFORTextureDesc(RawAlphaTexture, 0, 1, 1);
2895   Объявляет — FNonLocalMeanParameters AlphaNLMParams = GetFeatureNonLocalMeanParameters(0.5f);
2896   Объявляет — FNFORTextureDesc AlphaVariance = FNFORTextureDesc(RadianceAlphaVariance, AlphaChannelIndex, 1, 4);
2898   Вызывает ApplyNonLocalMeanFilterIfRequired( GraphBuilder, View, AlphaNLMParams, AlphaTexture, AlphaVariance, VarianceType, FilteredAlphaTexture, GetFeatureTileSizeDownScale())
2908   Вызывает AddCopyMirroredTexturePass(GraphBuilder, FilteredAlphaTexture, DenoisedRadiance, AlphaChannelIndex, ETextureCopyType::SourceSingleChannel)
2910 Иначе
2913   Вызывает AddCopyMirroredTexturePass(GraphBuilder, RadianceAlpha, DenoisedRadiance, FIntPoint::ZeroValue, FIntPoint::ZeroValue, FIntPoint::ZeroValue, true/*bAlphaOnly*/)
2918 Возвращает true
```

<a id="sym-276906"></a>

## NFORDenoise::GetFrameCount

Plugins/Experimental/NFORDenoise/Source/NFORDenoise/Private/NFORDenoiseCS.h, строка 21 · prototype

```
int32 NFORDenoise::GetFrameCount(const FSceneView & View)
```

[Разбор связанной реализации](symbols-0277.md#sym-276842)

<a id="sym-276907"></a>

## NFORDenoise::GetDenoisingFrameIndex

Plugins/Experimental/NFORDenoise/Source/NFORDenoise/Private/NFORDenoiseCS.h, строка 22 · prototype

```
int32 NFORDenoise::GetDenoisingFrameIndex(const FSceneView & View,int32 NumberOfFrameInBuffer=-1)
```

[Разбор связанной реализации](symbols-0277.md#sym-276844)

<a id="sym-276908"></a>

## NFORDenoise::ShouldCompileNFORShadersForProject

Plugins/Experimental/NFORDenoise/Source/NFORDenoise/Private/NFORDenoiseCS.h, строка 60 · prototype

```
bool NFORDenoise::ShouldCompileNFORShadersForProject(EShaderPlatform ShaderPlatform)
```

[Разбор связанной реализации](symbols-0277.md#sym-276835)

<a id="sym-276909"></a>

## NFORDenoise::FTextureMultiplyCS::SHADER_PARAMETER_RDG_TEXTURE_SRV

Plugins/Experimental/NFORDenoise/Source/NFORDenoise/Private/NFORDenoiseCS.h, строка 68 · function

```
FParameters, NFORDenoise::FTextureMultiplyCS::SHADER_PARAMETER_RDG_TEXTURE_SRV(Texture2D,Source)
```

Границы Ctags · строки 68–82

```
78 Вызывает FGlobalShader::ModifyCompilationEnvironment(InParameters, OutEnvironment)
79 Вызывает OutEnvironment.SetDefine(TEXT("THREAD_GROUP_SIZE"), NON_LOCAL_MEAN_THREAD_GROUP_SIZE)
80 Вызывает OutEnvironment.SetDefine(TEXT("TEXTURE_OPS"), TEXTURE_OPS_MULTIPLY)
81 Вызывает OutEnvironment.CompilerFlags.Add(CFLAG_AllowTypedUAVLoads)
```

<a id="sym-276910"></a>

## NFORDenoise::FTextureMultiplyCS::ShouldCompilePermutation

Plugins/Experimental/NFORDenoise/Source/NFORDenoise/Private/NFORDenoiseCS.h, строка 84 · function

```
bool NFORDenoise::FTextureMultiplyCS::ShouldCompilePermutation(const FGlobalShaderPermutationParameters & Parameters)
```

Возвращает результат ShouldCompileNFORShadersForProject с аргументами Parameters.Platform. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 84–87

```
86 Возвращает ShouldCompileNFORShadersForProject(Parameters.Platform)
```

<a id="sym-276911"></a>

## NFORDenoise::FTextureDivideCS::SHADER_PARAMETER_RDG_TEXTURE_SRV

Plugins/Experimental/NFORDenoise/Source/NFORDenoise/Private/NFORDenoiseCS.h, строка 96 · function

```
FParameters, NFORDenoise::FTextureDivideCS::SHADER_PARAMETER_RDG_TEXTURE_SRV(Texture2D,Source)
```

Границы Ctags · строки 96–110

```
106 Вызывает FGlobalShader::ModifyCompilationEnvironment(InParameters, OutEnvironment)
107 Вызывает OutEnvironment.SetDefine(TEXT("THREAD_GROUP_SIZE"), NON_LOCAL_MEAN_THREAD_GROUP_SIZE)
108 Вызывает OutEnvironment.SetDefine(TEXT("TEXTURE_OPS"), TEXTURE_OPS_DIVIDE)
109 Вызывает OutEnvironment.CompilerFlags.Add(CFLAG_AllowTypedUAVLoads)
```

<a id="sym-276912"></a>

## NFORDenoise::FTextureDivideCS::ShouldCompilePermutation

Plugins/Experimental/NFORDenoise/Source/NFORDenoise/Private/NFORDenoiseCS.h, строка 112 · function

```
bool NFORDenoise::FTextureDivideCS::ShouldCompilePermutation(const FGlobalShaderPermutationParameters & Parameters)
```

Возвращает результат ShouldCompileNFORShadersForProject с аргументами Parameters.Platform. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 112–115

```
114 Возвращает ShouldCompileNFORShadersForProject(Parameters.Platform)
```

<a id="sym-276913"></a>

## NFORDenoise::FTextureAccumulateConstantCS::SHADER_PARAMETER_RDG_TEXTURE_UAV

Plugins/Experimental/NFORDenoise/Source/NFORDenoise/Private/NFORDenoiseCS.h, строка 124 · function

```
FParameters, NFORDenoise::FTextureAccumulateConstantCS::SHADER_PARAMETER_RDG_TEXTURE_UAV(RWTexture2D,RWTarget)
```

Границы Ctags · строки 124–137

```
133 Вызывает FGlobalShader::ModifyCompilationEnvironment(InParameters, OutEnvironment)
134 Вызывает OutEnvironment.SetDefine(TEXT("THREAD_GROUP_SIZE"), NON_LOCAL_MEAN_THREAD_GROUP_SIZE)
135 Вызывает OutEnvironment.SetDefine(TEXT("TEXTURE_OPS"), TEXTURE_OPS_ADD_CONSTANT)
136 Вызывает OutEnvironment.CompilerFlags.Add(CFLAG_AllowTypedUAVLoads)
```

<a id="sym-276914"></a>

## NFORDenoise::FTextureAccumulateConstantCS::ShouldCompilePermutation

Plugins/Experimental/NFORDenoise/Source/NFORDenoise/Private/NFORDenoiseCS.h, строка 139 · function

```
bool NFORDenoise::FTextureAccumulateConstantCS::ShouldCompilePermutation(const FGlobalShaderPermutationParameters & Parameters)
```

Возвращает результат ShouldCompileNFORShadersForProject с аргументами Parameters.Platform. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 139–142

```
141 Возвращает ShouldCompileNFORShadersForProject(Parameters.Platform)
```

<a id="sym-276915"></a>

## NFORDenoise::FTextureAccumulateCS::SHADER_PARAMETER_RDG_TEXTURE_SRV

Plugins/Experimental/NFORDenoise/Source/NFORDenoise/Private/NFORDenoiseCS.h, строка 155 · function

```
FParameters, NFORDenoise::FTextureAccumulateCS::SHADER_PARAMETER_RDG_TEXTURE_SRV(Texture2D,Source)
```

Границы Ctags · строки 155–168

```
164 Вызывает FGlobalShader::ModifyCompilationEnvironment(InParameters, OutEnvironment)
165 Вызывает OutEnvironment.SetDefine(TEXT("THREAD_GROUP_SIZE"), NON_LOCAL_MEAN_THREAD_GROUP_SIZE)
166 Вызывает OutEnvironment.SetDefine(TEXT("TEXTURE_OPS"), TEXTURE_OPS_ACCUMULATE)
167 Вызывает OutEnvironment.CompilerFlags.Add(CFLAG_AllowTypedUAVLoads)
```

<a id="sym-276916"></a>

## NFORDenoise::FTextureAccumulateCS::ShouldCompilePermutation

Plugins/Experimental/NFORDenoise/Source/NFORDenoise/Private/NFORDenoiseCS.h, строка 170 · function

```
bool NFORDenoise::FTextureAccumulateCS::ShouldCompilePermutation(const FGlobalShaderPermutationParameters & Parameters)
```

Возвращает результат ShouldCompileNFORShadersForProject с аргументами Parameters.Platform. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 170–173

```
172 Возвращает ShouldCompileNFORShadersForProject(Parameters.Platform)
```

<a id="sym-276917"></a>

## NFORDenoise::FCopyTexturePS::SHADER_PARAMETER_RDG_TEXTURE_SRV

Plugins/Experimental/NFORDenoise/Source/NFORDenoise/Private/NFORDenoiseCS.h, строка 182 · function

```
FParameters, NFORDenoise::FCopyTexturePS::SHADER_PARAMETER_RDG_TEXTURE_SRV(Texture2D,Source)
```

Возвращает результат ShouldCompileNFORShadersForProject с аргументами Parameters.Platform. Возвращаемый тип обёртки определяет возможное преобразование результата.

Границы Ctags · строки 182–191

```
190 Возвращает ShouldCompileNFORShadersForProject(Parameters.Platform)
```

<a id="sym-276918"></a>

## NFORDenoise::FCopyTextureSingleChannelCS::SHADER_PARAMETER_RDG_TEXTURE_SRV

Plugins/Experimental/NFORDenoise/Source/NFORDenoise/Private/NFORDenoiseCS.h, строка 207 · function

```
FParameters, NFORDenoise::FCopyTextureSingleChannelCS::SHADER_PARAMETER_RDG_TEXTURE_SRV(Texture2D,CopySource)
```

Границы Ctags · строки 207–220

```
218 Вызывает FGlobalShader::ModifyCompilationEnvironment(InParameters, OutEnvironment)
219 Вызывает OutEnvironment.SetDefine(TEXT("THREAD_GROUP_SIZE"), NON_LOCAL_MEAN_THREAD_GROUP_SIZE)
```

<a id="sym-276919"></a>

## NFORDenoise::FCopyTextureSingleChannelCS::ShouldCompilePermutation

Plugins/Experimental/NFORDenoise/Source/NFORDenoise/Private/NFORDenoiseCS.h, строка 222 · function

```
bool NFORDenoise::FCopyTextureSingleChannelCS::ShouldCompilePermutation(const FGlobalShaderPermutationParameters & Parameters)
```

Возвращает результат ShouldCompileNFORShadersForProject с аргументами Parameters.Platform. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 222–225

```
224 Возвращает ShouldCompileNFORShadersForProject(Parameters.Platform)
```

<a id="sym-276920"></a>

## NFORDenoise::AddMultiplyTextureRegionPass

Plugins/Experimental/NFORDenoise/Source/NFORDenoise/Private/NFORDenoiseCS.h, строка 232 · prototype

```
void NFORDenoise::AddMultiplyTextureRegionPass(FRDGBuilder & GraphBuilder,const FRDGTextureRef & SourceTexture,const FRDGTextureRef & TargetTexture,bool bForceMultiply=true,FIntPoint SourcePosition=FIntPoint::ZeroValue,FIntPoint TargetPosition=FIntPoint::ZeroValue,FIntPoint Size=FIntPoint::ZeroValue)
```

[Разбор связанной реализации](symbols-0277.md#sym-276875)

Комментарий исходника

```
TargetTexture.rgb = TargetTexture.rgb * lerp (1.0f,SourceTexture.rgb, (SourceTexture.rgb != 0 || bForceMultiply));
```

<a id="sym-276921"></a>

## NFORDenoise::AddDivideTextureRegionPass

Plugins/Experimental/NFORDenoise/Source/NFORDenoise/Private/NFORDenoiseCS.h, строка 236 · prototype

```
void NFORDenoise::AddDivideTextureRegionPass(FRDGBuilder & GraphBuilder,const FRDGTextureRef & SourceTexture,const FRDGTextureRef & TargetTexture,bool bForceDivide=true,FIntPoint SourcePosition=FIntPoint::ZeroValue,FIntPoint TargetPosition=FIntPoint::ZeroValue,FIntPoint Size=FIntPoint::ZeroValue)
```

[Разбор связанной реализации](symbols-0277.md#sym-276876)

Комментарий исходника

```
TargetTexture.rgb = TargetTexture.rgb / lerp (1.0f,SourceTexture.rgb, SourceTexture.rgb != 0 || bForceDivide);
```

<a id="sym-276922"></a>

## NFORDenoise::AddAccumulateTextureRegionPass

Plugins/Experimental/NFORDenoise/Source/NFORDenoise/Private/NFORDenoiseCS.h, строка 240 · prototype

```
void NFORDenoise::AddAccumulateTextureRegionPass(FRDGBuilder & GraphBuilder,const FRDGTextureRef & SourceTexture,const FRDGTextureRef & TargetTexture,FIntPoint SourcePosition=FIntPoint::ZeroValue,FIntPoint TargetPosition=FIntPoint::ZeroValue,FIntPoint Size=FIntPoint::ZeroValue)
```

[Разбор связанной реализации](symbols-0277.md#sym-276877)

Комментарий исходника

```
TargetTexture += SourceTexture;
```

<a id="sym-276923"></a>

## NFORDenoise::AddAccumulateConstantRegionPass

Plugins/Experimental/NFORDenoise/Source/NFORDenoise/Private/NFORDenoiseCS.h, строка 244 · prototype

```
void NFORDenoise::AddAccumulateConstantRegionPass(FRDGBuilder & GraphBuilder,const FLinearColor & ConstantValue,const FRDGTextureRef & TargetTexture,const FRDGTextureRef & Mask=nullptr,FIntPoint SourcePosition=FIntPoint::ZeroValue,FIntPoint TargetPosition=FIntPoint::ZeroValue,FIntPoint Size=FIntPoint::ZeroValue)
```

[Разбор связанной реализации](symbols-0277.md#sym-276878)

Комментарий исходника

```
TargetTexture.rgb = TargetTexture.rgb + lerp(ConstantValue, ConstantValue[mask], Mask != nullptr);
```

<a id="sym-276924"></a>

## NFORDenoise::AddCopyMirroredTexturePass

Plugins/Experimental/NFORDenoise/Source/NFORDenoise/Private/NFORDenoiseCS.h, строка 248 · prototype

```
void NFORDenoise::AddCopyMirroredTexturePass(FRDGBuilder & GraphBuilder,const FRDGTextureRef & SourceTexture,const FRDGTextureRef & TargetTexture,FIntPoint SourcePosition=FIntPoint::ZeroValue,FIntPoint TargetPosition=FIntPoint::ZeroValue,FIntPoint Size=FIntPoint::ZeroValue,bool bAlphaOnly=false)
```

[Разбор связанной реализации](symbols-0277.md#sym-276879)

Комментарий исходника

```
Copy texture with mirrored border of source texture;
```

<a id="sym-276925"></a>

## NFORDenoise::AddCopyMirroredTexturePass

Plugins/Experimental/NFORDenoise/Source/NFORDenoise/Private/NFORDenoiseCS.h, строка 252 · prototype

```
void NFORDenoise::AddCopyMirroredTexturePass(FRDGBuilder & GraphBuilder,const FRDGTextureRef & SourceTexture,const FRDGTextureRef & TargetTexture,int32 Channel,ETextureCopyType CopyType,FIntPoint SourcePosition=FIntPoint::ZeroValue,FIntPoint TargetPosition=FIntPoint::ZeroValue,FIntPoint Size=FIntPoint::ZeroValue)
```

[Разбор связанной реализации](symbols-0277.md#sym-276880)

Комментарий исходника

```
Copy a channel from the source image to the target image where ETextureCopyType indicates which image is single channel;
```

<a id="sym-276926"></a>

## NFORDenoise::FClassifyPreAlbedoDivideMaskIdCS::DECLARE_GLOBAL_SHADER

Plugins/Experimental/NFORDenoise/Source/NFORDenoise/Private/NFORDenoiseCS.h, строка 260 · prototype

```
NFORDenoise::FClassifyPreAlbedoDivideMaskIdCS::DECLARE_GLOBAL_SHADER(FClassifyPreAlbedoDivideMaskIdCS)
```

[Одноимённые определения макроса](macros.md#macro-315)

<a id="sym-276927"></a>

## NFORDenoise::FClassifyPreAlbedoDivideMaskIdCS::SHADER_USE_PARAMETER_STRUCT

Plugins/Experimental/NFORDenoise/Source/NFORDenoise/Private/NFORDenoiseCS.h, строка 261 · prototype

```
NFORDenoise::FClassifyPreAlbedoDivideMaskIdCS::SHADER_USE_PARAMETER_STRUCT(FClassifyPreAlbedoDivideMaskIdCS,FGlobalShader)
```

[Одноимённые определения макроса](macros.md#macro-1794)

<a id="sym-276928"></a>

## NFORDenoise::FClassifyPreAlbedoDivideMaskIdCS::SHADER_PARAMETER_RDG_TEXTURE_SRV

Plugins/Experimental/NFORDenoise/Source/NFORDenoise/Private/NFORDenoiseCS.h, строка 264 · function

```
FParameters, NFORDenoise::FClassifyPreAlbedoDivideMaskIdCS::SHADER_PARAMETER_RDG_TEXTURE_SRV(Texture2D,Normal)
```

Границы Ctags · строки 264–275

```
273 Вызывает FGlobalShader::ModifyCompilationEnvironment(InParameters, OutEnvironment)
274 Вызывает OutEnvironment.SetDefine(TEXT("THREAD_GROUP_SIZE"), NON_LOCAL_MEAN_THREAD_GROUP_SIZE)
```

<a id="sym-276929"></a>

## NFORDenoise::FClassifyPreAlbedoDivideMaskIdCS::ShouldCompilePermutation

Plugins/Experimental/NFORDenoise/Source/NFORDenoise/Private/NFORDenoiseCS.h, строка 277 · function

```
bool NFORDenoise::FClassifyPreAlbedoDivideMaskIdCS::ShouldCompilePermutation(const FGlobalShaderPermutationParameters & Parameters)
```

Возвращает результат ShouldCompileNFORShadersForProject с аргументами Parameters.Platform. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 277–280

```
279 Возвращает ShouldCompileNFORShadersForProject(Parameters.Platform)
```

<a id="sym-276930"></a>

## NFORDenoise::FNormalizeRadianceVarianceByAlbedoCS::SHADER_PARAMETER_RDG_TEXTURE_SRV

Plugins/Experimental/NFORDenoise/Source/NFORDenoise/Private/NFORDenoiseCS.h, строка 290 · function

```
FParameters, NFORDenoise::FNormalizeRadianceVarianceByAlbedoCS::SHADER_PARAMETER_RDG_TEXTURE_SRV(Texture2D<float4>,Albedo)
```

Границы Ctags · строки 290–300

```
297 Вызывает FGlobalShader::ModifyCompilationEnvironment(InParameters, OutEnvironment)
298 Вызывает OutEnvironment.SetDefine(TEXT("THREAD_GROUP_SIZE"), NON_LOCAL_MEAN_THREAD_GROUP_SIZE)
299 Вызывает OutEnvironment.CompilerFlags.Add(CFLAG_AllowTypedUAVLoads)
```

<a id="sym-276931"></a>

## NFORDenoise::FNormalizeRadianceVarianceByAlbedoCS::ShouldCompilePermutation

Plugins/Experimental/NFORDenoise/Source/NFORDenoise/Private/NFORDenoiseCS.h, строка 302 · function

```
bool NFORDenoise::FNormalizeRadianceVarianceByAlbedoCS::ShouldCompilePermutation(const FGlobalShaderPermutationParameters & Parameters)
```

Возвращает результат ShouldCompileNFORShadersForProject с аргументами Parameters.Platform. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 302–305

```
304 Возвращает ShouldCompileNFORShadersForProject(Parameters.Platform)
```

<a id="sym-276932"></a>

## NFORDenoise::FAdjustFeatureRangeCS::SHADER_PARAMETER_RDG_TEXTURE_UAV

Plugins/Experimental/NFORDenoise/Source/NFORDenoise/Private/NFORDenoiseCS.h, строка 318 · function

```
FParameters, NFORDenoise::FAdjustFeatureRangeCS::SHADER_PARAMETER_RDG_TEXTURE_UAV(RWTexture2D,RWImage)
```

Границы Ctags · строки 318–330

```
327 Вызывает FGlobalShader::ModifyCompilationEnvironment(InParameters, OutEnvironment)
328 Вызывает OutEnvironment.SetDefine(TEXT("THREAD_GROUP_SIZE"), NON_LOCAL_MEAN_THREAD_GROUP_SIZE)
329 Вызывает OutEnvironment.CompilerFlags.Add(CFLAG_AllowTypedUAVLoads)
```

<a id="sym-276933"></a>

## NFORDenoise::FAdjustFeatureRangeCS::ShouldCompilePermutation

Plugins/Experimental/NFORDenoise/Source/NFORDenoise/Private/NFORDenoiseCS.h, строка 332 · function

```
bool NFORDenoise::FAdjustFeatureRangeCS::ShouldCompilePermutation(const FGlobalShaderPermutationParameters & Parameters)
```

Возвращает результат ShouldCompileNFORShadersForProject с аргументами Parameters.Platform. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 332–335

```
334 Возвращает ShouldCompileNFORShadersForProject(Parameters.Platform)
```

<a id="sym-276934"></a>

## NFORDenoise::GetPreAlbedoDivideMask

Plugins/Experimental/NFORDenoise/Source/NFORDenoise/Private/NFORDenoiseCS.h, строка 341 · prototype

```
FRDGTextureRef NFORDenoise::GetPreAlbedoDivideMask(FRDGBuilder & GraphBuilder,const FSceneView & View,const FRDGTextureRef & Normal,const FRDGTextureRef & NormalVariance)
```

[Разбор связанной реализации](symbols-0277.md#sym-276882)

<a id="sym-276935"></a>

## NFORDenoise::AddNormalizeRadianceVariancePass

Plugins/Experimental/NFORDenoise/Source/NFORDenoise/Private/NFORDenoiseCS.h, строка 343 · prototype

```
void NFORDenoise::AddNormalizeRadianceVariancePass(FRDGBuilder & GraphBuilder,const FRDGTextureRef & Albedo,const FRDGTextureRef & RadianceVariance)
```

[Разбор связанной реализации](symbols-0277.md#sym-276881)

<a id="sym-276936"></a>

## NFORDenoise::AddAdjustFeatureRangePass

Plugins/Experimental/NFORDenoise/Source/NFORDenoise/Private/NFORDenoiseCS.h, строка 347 · prototype

```
void NFORDenoise::AddAdjustFeatureRangePass(FRDGBuilder & GraphBuilder,const FFeatureDesc & FeatureDesc,float MaxValue)
```

[Разбор связанной реализации](symbols-0277.md#sym-276883)

Комментарий исходника

```
Adjust feature and variance range based on MaxValue to suppress random specular noise.
NewValue = min(Value, MaxValue). Std = lerp(Std,(MaxValue/Value)*Std,Value > MaxValue).
```

<a id="sym-276937"></a>

## NFORDenoise::SHADER_PARAMETER

Plugins/Experimental/NFORDenoise/Source/NFORDenoise/Private/NFORDenoiseCS.h, строка 353 · prototype

```
FNonLocalMeanParameters, NFORDenoise::SHADER_PARAMETER(int32,PatchSize)
```

[Одноимённые определения макроса](macros.md#macro-1779)

<a id="sym-276938"></a>

## NFORDenoise::FNonLocalMeanFilteringCS::SHADER_PARAMETER_STRUCT_INCLUDE

Plugins/Experimental/NFORDenoise/Source/NFORDenoise/Private/NFORDenoiseCS.h, строка 402 · function

```
FParameters, NFORDenoise::FNonLocalMeanFilteringCS::SHADER_PARAMETER_STRUCT_INCLUDE(FNonLocalMeanParameters,NLMParams)
```

Границы Ctags · строки 402–422

```
419 Вызывает FGlobalShader::ModifyCompilationEnvironment(InParameters, OutEnvironment)
420 Вызывает OutEnvironment.SetDefine(TEXT("THREAD_GROUP_SIZE"), NON_LOCAL_MEAN_THREAD_GROUP_SIZE)
421 Вызывает OutEnvironment.SetDefine(TEXT("NONLOCALMEAN_SEPARATE_SOURCE"), 0)
```

<a id="sym-276939"></a>

## NFORDenoise::FNonLocalMeanFilteringCS::ShouldCompilePermutation

Plugins/Experimental/NFORDenoise/Source/NFORDenoise/Private/NFORDenoiseCS.h, строка 424 · function

```
bool NFORDenoise::FNonLocalMeanFilteringCS::ShouldCompilePermutation(const FGlobalShaderPermutationParameters & Parameters)
```

Возвращает результат ShouldCompileNFORShadersForProject с аргументами Parameters.Platform. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 424–427

```
426 Возвращает ShouldCompileNFORShadersForProject(Parameters.Platform)
```

<a id="sym-276940"></a>

## NFORDenoise::FNonLocalMeanWeightsCS::SHADER_PARAMETER_STRUCT_INCLUDE

Plugins/Experimental/NFORDenoise/Source/NFORDenoise/Private/NFORDenoiseCS.h, строка 450 · function

```
FParameters, NFORDenoise::FNonLocalMeanWeightsCS::SHADER_PARAMETER_STRUCT_INCLUDE(FNonLocalMeanFilteringCS::FParameters,CommonParameters)
```

Границы Ctags · строки 450–461

```
459 Вызывает FGlobalShader::ModifyCompilationEnvironment(InParameters, OutEnvironment)
460 Вызывает OutEnvironment.SetDefine(TEXT("THREAD_GROUP_SIZE"), NON_LOCAL_MEAN_THREAD_GROUP_SIZE)
```

<a id="sym-276941"></a>

## NFORDenoise::FNonLocalMeanWeightsCS::ShouldCompilePermutation

Plugins/Experimental/NFORDenoise/Source/NFORDenoise/Private/NFORDenoiseCS.h, строка 463 · function

```
bool NFORDenoise::FNonLocalMeanWeightsCS::ShouldCompilePermutation(const FGlobalShaderPermutationParameters & Parameters)
```

Возвращает результат ShouldCompileNFORShadersForProject с аргументами Parameters.Platform. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 463–466

```
465 Возвращает ShouldCompileNFORShadersForProject(Parameters.Platform)
```

<a id="sym-276942"></a>

## NFORDenoise::FNonLocalMeanGetSqauredDistanceToAtlasCS::SHADER_PARAMETER_STRUCT_INCLUDE

Plugins/Experimental/NFORDenoise/Source/NFORDenoise/Private/NFORDenoiseCS.h, строка 485 · function

```
FParameters, NFORDenoise::FNonLocalMeanGetSqauredDistanceToAtlasCS::SHADER_PARAMETER_STRUCT_INCLUDE(FNonLocalMeanFilteringCS::FParameters,CommonParameters)
```

Границы Ctags · строки 485–497

```
495 Вызывает FGlobalShader::ModifyCompilationEnvironment(InParameters, OutEnvironment)
496 Вызывает OutEnvironment.SetDefine(TEXT("THREAD_GROUP_SIZE"), NON_LOCAL_MEAN_THREAD_GROUP_SIZE)
```

<a id="sym-276943"></a>

## NFORDenoise::FNonLocalMeanGetSqauredDistanceToAtlasCS::ShouldCompilePermutation

Plugins/Experimental/NFORDenoise/Source/NFORDenoise/Private/NFORDenoiseCS.h, строка 499 · function

```
bool NFORDenoise::FNonLocalMeanGetSqauredDistanceToAtlasCS::ShouldCompilePermutation(const FGlobalShaderPermutationParameters & Parameters)
```

Возвращает результат ShouldCompileNFORShadersForProject с аргументами Parameters.Platform. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 499–502

```
501 Возвращает ShouldCompileNFORShadersForProject(Parameters.Platform)
```

<a id="sym-276944"></a>

## NFORDenoise::FNonLocalMeanSeperableFilterPatchSqauredDistanceCS::SHADER_PARAMETER_STRUCT_INCLUDE

Plugins/Experimental/NFORDenoise/Source/NFORDenoise/Private/NFORDenoiseCS.h, строка 518 · function

```
FParameters, NFORDenoise::FNonLocalMeanSeperableFilterPatchSqauredDistanceCS::SHADER_PARAMETER_STRUCT_INCLUDE(FNonLocalMeanParameters,NLMParams)
```

Границы Ctags · строки 518–530

```
528 Вызывает FGlobalShader::ModifyCompilationEnvironment(InParameters, OutEnvironment)
529 Вызывает OutEnvironment.SetDefine(TEXT("THREAD_GROUP_SIZE"), NON_LOCAL_MEAN_THREAD_GROUP_SIZE)
```

<a id="sym-276945"></a>

## NFORDenoise::FNonLocalMeanSeperableFilterPatchSqauredDistanceCS::ShouldCompilePermutation

Plugins/Experimental/NFORDenoise/Source/NFORDenoise/Private/NFORDenoiseCS.h, строка 532 · function

```
bool NFORDenoise::FNonLocalMeanSeperableFilterPatchSqauredDistanceCS::ShouldCompilePermutation(const FGlobalShaderPermutationParameters & Parameters)
```

Возвращает результат ShouldCompileNFORShadersForProject с аргументами Parameters.Platform. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 532–535

```
534 Возвращает ShouldCompileNFORShadersForProject(Parameters.Platform)
```

<a id="sym-276946"></a>

## NFORDenoise::FNonLocalMeanReshapeBufferCS::SHADER_PARAMETER_STRUCT_INCLUDE

Plugins/Experimental/NFORDenoise/Source/NFORDenoise/Private/NFORDenoiseCS.h, строка 559 · function

```
FParameters, NFORDenoise::FNonLocalMeanReshapeBufferCS::SHADER_PARAMETER_STRUCT_INCLUDE(FNonLocalMeanParameters,NLMParams)
```

Границы Ctags · строки 559–571

```
569 Вызывает FGlobalShader::ModifyCompilationEnvironment(InParameters, OutEnvironment)
570 Вызывает OutEnvironment.SetDefine(TEXT("THREAD_GROUP_SIZE"), NON_LOCAL_MEAN_THREAD_GROUP_SIZE)
```

<a id="sym-276947"></a>

## NFORDenoise::FNonLocalMeanReshapeBufferCS::ShouldCompilePermutation

Plugins/Experimental/NFORDenoise/Source/NFORDenoise/Private/NFORDenoiseCS.h, строка 573 · function

```
bool NFORDenoise::FNonLocalMeanReshapeBufferCS::ShouldCompilePermutation(const FGlobalShaderPermutationParameters & Parameters)
```

Возвращает результат ShouldCompileNFORShadersForProject с аргументами Parameters.Platform. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 573–576

```
575 Возвращает ShouldCompileNFORShadersForProject(Parameters.Platform)
```

<a id="sym-276948"></a>

## NFORDenoise::FCopyTextureToBufferCS::SHADER_PARAMETER_RDG_TEXTURE_SRV

Plugins/Experimental/NFORDenoise/Source/NFORDenoise/Private/NFORDenoiseCS.h, строка 598 · function

```
FParameters, NFORDenoise::FCopyTextureToBufferCS::SHADER_PARAMETER_RDG_TEXTURE_SRV(Texture2D,Source)
```

Границы Ctags · строки 598–612

```
610 Вызывает FGlobalShader::ModifyCompilationEnvironment(InParameters, OutEnvironment)
611 Вызывает OutEnvironment.SetDefine(TEXT("THREAD_GROUP_SIZE"), NON_LOCAL_MEAN_THREAD_GROUP_SIZE)
```

<a id="sym-276949"></a>

## NFORDenoise::FCopyTextureToBufferCS::ShouldCompilePermutation

Plugins/Experimental/NFORDenoise/Source/NFORDenoise/Private/NFORDenoiseCS.h, строка 614 · function

```
bool NFORDenoise::FCopyTextureToBufferCS::ShouldCompilePermutation(const FGlobalShaderPermutationParameters & Parameters)
```

Возвращает результат ShouldCompileNFORShadersForProject с аргументами Parameters.Platform. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 614–617

```
616 Возвращает ShouldCompileNFORShadersForProject(Parameters.Platform)
```

<a id="sym-276950"></a>

## NFORDenoise::FCopyTextureToBufferCS::GetDestFloatFormat

Plugins/Experimental/NFORDenoise/Source/NFORDenoise/Private/NFORDenoiseCS.h, строка 619 · function

```
EPixelFormat NFORDenoise::FCopyTextureToBufferCS::GetDestFloatFormat(uint32 BufferBytesPerElement)
```

AST · строки 619–628

```
622 Объявляет — EPixelFormat BufferFloatFormat = PF_R32_FLOAT;
623 Если (BufferBytesPerElement == sizeof(int16_t))
625   Записывает в BufferFloatFormat значение PF_R16F
627 Возвращает BufferFloatFormat
```

<a id="sym-276951"></a>

## NFORDenoise::FNormalizeTextureCS::SHADER_PARAMETER_RDG_TEXTURE_UAV

Plugins/Experimental/NFORDenoise/Source/NFORDenoise/Private/NFORDenoiseCS.h, строка 642 · function

```
FParameters, NFORDenoise::FNormalizeTextureCS::SHADER_PARAMETER_RDG_TEXTURE_UAV(RWTexture2D,RWSource)
```

Границы Ctags · строки 642–651

```
648 Вызывает FGlobalShader::ModifyCompilationEnvironment(InParameters, OutEnvironment)
649 Вызывает OutEnvironment.SetDefine(TEXT("THREAD_GROUP_SIZE"), NON_LOCAL_MEAN_THREAD_GROUP_SIZE)
650 Вызывает OutEnvironment.CompilerFlags.Add(CFLAG_AllowTypedUAVLoads)
```

<a id="sym-276952"></a>

## NFORDenoise::FNormalizeTextureCS::ShouldCompilePermutation

Plugins/Experimental/NFORDenoise/Source/NFORDenoise/Private/NFORDenoiseCS.h, строка 653 · function

```
bool NFORDenoise::FNormalizeTextureCS::ShouldCompilePermutation(const FGlobalShaderPermutationParameters & Parameters)
```

Возвращает результат ShouldCompileNFORShadersForProject с аргументами Parameters.Platform. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 653–656

```
655 Возвращает ShouldCompileNFORShadersForProject(Parameters.Platform)
```

<a id="sym-276953"></a>

## NFORDenoise::RegressionKernel::AllocateMatrixfBuffer

Plugins/Experimental/NFORDenoise/Source/NFORDenoise/Private/NFORDenoiseCS.h, строка 677 · prototype

```
FRDGBufferRef NFORDenoise::RegressionKernel::AllocateMatrixfBuffer(FRDGBuilder & GraphBuilder,int32 NumOfMatrices,int32 Dim0,int32 Dim1,const TCHAR * Name)
```

[Разбор связанной реализации](symbols-0277.md#sym-276894)

<a id="sym-276954"></a>

## NFORDenoise::RegressionKernel::GetEventName

Plugins/Experimental/NFORDenoise/Source/NFORDenoise/Private/NFORDenoiseCS.h, строка 686 · function

```
const TCHAR * NFORDenoise::RegressionKernel::GetEventName(EWeightedMultiplicationType WeightedMultiplicationType)
```

AST · строки 686–694

```
688 Объявляет — static const TCHAR* const kEventNames[] = { TEXT("X^TWX"), TEXT("X^TWY"), };
692 Операция — static_assert(UE_ARRAY_COUNT(kEventNames) == int32(EWeightedMultiplicationType::MAX), "Fix me");
693 Возвращает kEventNames[int32(WeightedMultiplicationType)]
```

<a id="sym-276955"></a>

## NFORDenoise::RegressionKernel::FInPlaceBatchedMatrixMultiplicationCS::DECLARE_GLOBAL_SHADER

Plugins/Experimental/NFORDenoise/Source/NFORDenoise/Private/NFORDenoiseCS.h, строка 703 · prototype

```
NFORDenoise::RegressionKernel::FInPlaceBatchedMatrixMultiplicationCS::DECLARE_GLOBAL_SHADER(FInPlaceBatchedMatrixMultiplicationCS)
```

[Одноимённые определения макроса](macros.md#macro-315)

<a id="sym-276956"></a>

## NFORDenoise::RegressionKernel::FInPlaceBatchedMatrixMultiplicationCS::SHADER_USE_PARAMETER_STRUCT

Plugins/Experimental/NFORDenoise/Source/NFORDenoise/Private/NFORDenoiseCS.h, строка 704 · prototype

```
NFORDenoise::RegressionKernel::FInPlaceBatchedMatrixMultiplicationCS::SHADER_USE_PARAMETER_STRUCT(FInPlaceBatchedMatrixMultiplicationCS,FGlobalShader)
```

[Одноимённые определения макроса](macros.md#macro-1794)

<a id="sym-276957"></a>

## NFORDenoise::RegressionKernel::FInPlaceBatchedMatrixMultiplicationCS::AllocateResultBuffer

Plugins/Experimental/NFORDenoise/Source/NFORDenoise/Private/NFORDenoiseCS.h, строка 707 · prototype

```
FRDGBufferRef NFORDenoise::RegressionKernel::FInPlaceBatchedMatrixMultiplicationCS::AllocateResultBuffer(FRDGBuilder & GraphBuilder,FIntPoint Size,int F,int A)
```

Реализация для этой записи пока не установлена.

<a id="sym-276958"></a>

## NFORDenoise::RegressionKernel::FInPlaceBatchedMatrixMultiplicationCS::SHADER_PARAMETER_RDG_BUFFER_SRV

Plugins/Experimental/NFORDenoise/Source/NFORDenoise/Private/NFORDenoiseCS.h, строка 710 · function

```
FParameters, NFORDenoise::RegressionKernel::FInPlaceBatchedMatrixMultiplicationCS::SHADER_PARAMETER_RDG_BUFFER_SRV(Buffer<float>,X)
```

Границы Ctags · строки 710–737

```
736 Возвращает NON_LOCAL_MEAN_THREAD_GROUP_SIZE
```

<a id="sym-276959"></a>

## NFORDenoise::RegressionKernel::FInPlaceBatchedMatrixMultiplicationCS::ModifyCompilationEnvironment

Plugins/Experimental/NFORDenoise/Source/NFORDenoise/Private/NFORDenoiseCS.h, строка 738 · function

```
void NFORDenoise::RegressionKernel::FInPlaceBatchedMatrixMultiplicationCS::ModifyCompilationEnvironment(const FGlobalShaderPermutationParameters & InParameters,FShaderCompilerEnvironment & OutEnvironment)
```

AST · строки 738–742

```
740 Вызывает FGlobalShader::ModifyCompilationEnvironment(InParameters, OutEnvironment)
741 Вызывает OutEnvironment.SetDefine(TEXT("THREAD_GROUP_SIZE"), GetThreadGroupSize())
```

<a id="sym-276960"></a>

## NFORDenoise::RegressionKernel::FInPlaceBatchedMatrixMultiplicationCS::ShouldCompilePermutation

Plugins/Experimental/NFORDenoise/Source/NFORDenoise/Private/NFORDenoiseCS.h, строка 744 · function

```
bool NFORDenoise::RegressionKernel::FInPlaceBatchedMatrixMultiplicationCS::ShouldCompilePermutation(const FGlobalShaderPermutationParameters & Parameters)
```

Возвращает результат ShouldCompileNFORShadersForProject с аргументами Parameters.Platform. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 744–747

```
746 Возвращает ShouldCompileNFORShadersForProject(Parameters.Platform)
```

<a id="sym-276961"></a>

## NFORDenoise::RegressionKernel::FInPlaceBatchedMatrixMultiplicationCS::GetXYFloatFormat

Plugins/Experimental/NFORDenoise/Source/NFORDenoise/Private/NFORDenoiseCS.h, строка 749 · function

```
EPixelFormat NFORDenoise::RegressionKernel::FInPlaceBatchedMatrixMultiplicationCS::GetXYFloatFormat(uint32 BufferBytesPerElement)
```

AST · строки 749–758

```
752 Объявляет — EPixelFormat BufferFloatFormat = PF_R32_FLOAT;
753 Если (BufferBytesPerElement == sizeof(int16_t))
755   Записывает в BufferFloatFormat значение PF_R16F
757 Возвращает BufferFloatFormat
```

<a id="sym-276962"></a>

## NFORDenoise::RegressionKernel::FLinearSolverCS::DECLARE_GLOBAL_SHADER

Plugins/Experimental/NFORDenoise/Source/NFORDenoise/Private/NFORDenoiseCS.h, строка 775 · prototype

```
NFORDenoise::RegressionKernel::FLinearSolverCS::DECLARE_GLOBAL_SHADER(FLinearSolverCS)
```

[Одноимённые определения макроса](macros.md#macro-315)

<a id="sym-276963"></a>

## NFORDenoise::RegressionKernel::FLinearSolverCS::SHADER_USE_PARAMETER_STRUCT

Plugins/Experimental/NFORDenoise/Source/NFORDenoise/Private/NFORDenoiseCS.h, строка 776 · prototype

```
NFORDenoise::RegressionKernel::FLinearSolverCS::SHADER_USE_PARAMETER_STRUCT(FLinearSolverCS,FGlobalShader)
```

[Одноимённые определения макроса](macros.md#macro-1794)

<a id="sym-276964"></a>

## NFORDenoise::RegressionKernel::FLinearSolverCS::ModifyCompilationEnvironment

Plugins/Experimental/NFORDenoise/Source/NFORDenoise/Private/NFORDenoiseCS.h, строка 803 · function

```
void NFORDenoise::RegressionKernel::FLinearSolverCS::ModifyCompilationEnvironment(const FGlobalShaderPermutationParameters & InParameters,FShaderCompilerEnvironment & OutEnvironment)
```

AST · строки 803–807

```
805 Вызывает FGlobalShader::ModifyCompilationEnvironment(InParameters, OutEnvironment)
806 Вызывает OutEnvironment.SetDefine(TEXT("THREAD_GROUP_SIZE"), NON_LOCAL_MEAN_THREAD_GROUP_SIZE)
```

<a id="sym-276965"></a>

## NFORDenoise::RegressionKernel::FLinearSolverCS::ShouldCompilePermutation

Plugins/Experimental/NFORDenoise/Source/NFORDenoise/Private/NFORDenoiseCS.h, строка 809 · function

```
bool NFORDenoise::RegressionKernel::FLinearSolverCS::ShouldCompilePermutation(const FGlobalShaderPermutationParameters & Parameters)
```

Возвращает результат ShouldCompileNFORShadersForProject с аргументами Parameters.Platform. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 809–812

```
811 Возвращает ShouldCompileNFORShadersForProject(Parameters.Platform)
```

<a id="sym-276966"></a>

## NFORDenoise::RegressionKernel::FLinearSolverBuildIndirectDispatchArgsCS::DECLARE_GLOBAL_SHADER

Plugins/Experimental/NFORDenoise/Source/NFORDenoise/Private/NFORDenoiseCS.h, строка 829 · prototype

```
NFORDenoise::RegressionKernel::FLinearSolverBuildIndirectDispatchArgsCS::DECLARE_GLOBAL_SHADER(FLinearSolverBuildIndirectDispatchArgsCS)
```

[Одноимённые определения макроса](macros.md#macro-315)

<a id="sym-276967"></a>

## NFORDenoise::RegressionKernel::FLinearSolverBuildIndirectDispatchArgsCS::SHADER_USE_PARAMETER_STRUCT

Plugins/Experimental/NFORDenoise/Source/NFORDenoise/Private/NFORDenoiseCS.h, строка 830 · prototype

```
NFORDenoise::RegressionKernel::FLinearSolverBuildIndirectDispatchArgsCS::SHADER_USE_PARAMETER_STRUCT(FLinearSolverBuildIndirectDispatchArgsCS,FGlobalShader)
```

[Одноимённые определения макроса](macros.md#macro-1794)

<a id="sym-276968"></a>

## NFORDenoise::RegressionKernel::FLinearSolverBuildIndirectDispatchArgsCS::SHADER_PARAMETER_RDG_BUFFER_SRV

Plugins/Experimental/NFORDenoise/Source/NFORDenoise/Private/NFORDenoiseCS.h, строка 834 · function

```
FParameters, NFORDenoise::RegressionKernel::FLinearSolverBuildIndirectDispatchArgsCS::SHADER_PARAMETER_RDG_BUFFER_SRV(Buffer<uint>,SuccessAndFailIndexBuffer)
```

Границы Ctags · строки 834–842

```
840 Вызывает FGlobalShader::ModifyCompilationEnvironment(InParameters, OutEnvironment)
841 Вызывает OutEnvironment.SetDefine(TEXT("THREAD_GROUP_SIZE"), NON_LOCAL_MEAN_THREAD_GROUP_SIZE)
```

<a id="sym-276969"></a>

## NFORDenoise::RegressionKernel::FLinearSolverBuildIndirectDispatchArgsCS::ShouldCompilePermutation

Plugins/Experimental/NFORDenoise/Source/NFORDenoise/Private/NFORDenoiseCS.h, строка 844 · function

```
bool NFORDenoise::RegressionKernel::FLinearSolverBuildIndirectDispatchArgsCS::ShouldCompilePermutation(const FGlobalShaderPermutationParameters & Parameters)
```

Возвращает результат ShouldCompileNFORShadersForProject с аргументами Parameters.Platform. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 844–847

```
846 Возвращает ShouldCompileNFORShadersForProject(Parameters.Platform)
```

<a id="sym-276970"></a>

## NFORDenoise::RegressionKernel::FLinearSolverIndirectCS::DECLARE_GLOBAL_SHADER

Plugins/Experimental/NFORDenoise/Source/NFORDenoise/Private/NFORDenoiseCS.h, строка 855 · prototype

```
NFORDenoise::RegressionKernel::FLinearSolverIndirectCS::DECLARE_GLOBAL_SHADER(FLinearSolverIndirectCS)
```

[Одноимённые определения макроса](macros.md#macro-315)

<a id="sym-276971"></a>

## NFORDenoise::RegressionKernel::FLinearSolverIndirectCS::SHADER_USE_PARAMETER_STRUCT

Plugins/Experimental/NFORDenoise/Source/NFORDenoise/Private/NFORDenoiseCS.h, строка 856 · prototype

```
NFORDenoise::RegressionKernel::FLinearSolverIndirectCS::SHADER_USE_PARAMETER_STRUCT(FLinearSolverIndirectCS,FGlobalShader)
```

[Одноимённые определения макроса](macros.md#macro-1794)

<a id="sym-276972"></a>

## NFORDenoise::RegressionKernel::FLinearSolverIndirectCS::SHADER_PARAMETER_STRUCT_INCLUDE

Plugins/Experimental/NFORDenoise/Source/NFORDenoise/Private/NFORDenoiseCS.h, строка 860 · function

```
FParameters, NFORDenoise::RegressionKernel::FLinearSolverIndirectCS::SHADER_PARAMETER_STRUCT_INCLUDE(FLinearSolverCS::FParameters,CommonParameters)
```

Границы Ctags · строки 860–869

```
867 Вызывает FGlobalShader::ModifyCompilationEnvironment(InParameters, OutEnvironment)
868 Вызывает OutEnvironment.SetDefine(TEXT("THREAD_GROUP_SIZE"), NON_LOCAL_MEAN_THREAD_GROUP_SIZE)
```

<a id="sym-276973"></a>

## NFORDenoise::RegressionKernel::FLinearSolverIndirectCS::ShouldCompilePermutation

Plugins/Experimental/NFORDenoise/Source/NFORDenoise/Private/NFORDenoiseCS.h, строка 871 · function

```
bool NFORDenoise::RegressionKernel::FLinearSolverIndirectCS::ShouldCompilePermutation(const FGlobalShaderPermutationParameters & Parameters)
```

Возвращает результат ShouldCompileNFORShadersForProject с аргументами Parameters.Platform. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 871–874

```
873 Возвращает ShouldCompileNFORShadersForProject(Parameters.Platform)
```

<a id="sym-276974"></a>

## NFORDenoise::RegressionKernel::FReconstructSpatialTemporalImage::DECLARE_GLOBAL_SHADER

Plugins/Experimental/NFORDenoise/Source/NFORDenoise/Private/NFORDenoiseCS.h, строка 891 · prototype

```
NFORDenoise::RegressionKernel::FReconstructSpatialTemporalImage::DECLARE_GLOBAL_SHADER(FReconstructSpatialTemporalImage)
```

[Одноимённые определения макроса](macros.md#macro-315)

<a id="sym-276975"></a>

## NFORDenoise::RegressionKernel::FReconstructSpatialTemporalImage::SHADER_USE_PARAMETER_STRUCT

Plugins/Experimental/NFORDenoise/Source/NFORDenoise/Private/NFORDenoiseCS.h, строка 892 · prototype

```
NFORDenoise::RegressionKernel::FReconstructSpatialTemporalImage::SHADER_USE_PARAMETER_STRUCT(FReconstructSpatialTemporalImage,FGlobalShader)
```

[Одноимённые определения макроса](macros.md#macro-1794)

<a id="sym-276976"></a>

## NFORDenoise::RegressionKernel::FReconstructSpatialTemporalImage::SHADER_PARAMETER_RDG_BUFFER_SRV

Plugins/Experimental/NFORDenoise/Source/NFORDenoise/Private/NFORDenoiseCS.h, строка 896 · function

```
FParameters, NFORDenoise::RegressionKernel::FReconstructSpatialTemporalImage::SHADER_PARAMETER_RDG_BUFFER_SRV(Buffer<float>,X)
```

Границы Ctags · строки 896–925

```
922 Вызывает FGlobalShader::ModifyCompilationEnvironment(InParameters, OutEnvironment)
923 Вызывает OutEnvironment.SetDefine(TEXT("THREAD_GROUP_SIZE"), NON_LOCAL_MEAN_THREAD_GROUP_SIZE)
924 Вызывает OutEnvironment.CompilerFlags.Add(CFLAG_AllowTypedUAVLoads)
```

<a id="sym-276977"></a>

## NFORDenoise::RegressionKernel::FReconstructSpatialTemporalImage::ShouldCompilePermutation

Plugins/Experimental/NFORDenoise/Source/NFORDenoise/Private/NFORDenoiseCS.h, строка 927 · function

```
bool NFORDenoise::RegressionKernel::FReconstructSpatialTemporalImage::ShouldCompilePermutation(const FGlobalShaderPermutationParameters & Parameters)
```

Возвращает результат ShouldCompileNFORShadersForProject с аргументами Parameters.Platform. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 927–930

```
929 Возвращает ShouldCompileNFORShadersForProject(Parameters.Platform)
```

<a id="sym-276978"></a>

## NFORDenoise::RegressionKernel::FReconstructSpatialTemporalImage::GetXFloatFormat

Plugins/Experimental/NFORDenoise/Source/NFORDenoise/Private/NFORDenoiseCS.h, строка 932 · function

```
EPixelFormat NFORDenoise::RegressionKernel::FReconstructSpatialTemporalImage::GetXFloatFormat(uint32 BufferBytesPerElement)
```

AST · строки 932–941

```
935 Объявляет — EPixelFormat BufferFloatFormat = PF_R32_FLOAT;
936 Если (BufferBytesPerElement == sizeof(int16_t))
938   Записывает в BufferFloatFormat значение PF_R16F
940 Возвращает BufferFloatFormat
```

<a id="sym-276979"></a>

## NFORDenoise::RegressionKernel::FReconstructSpatialTemporalImage::GetEventName

Plugins/Experimental/NFORDenoise/Source/NFORDenoise/Private/NFORDenoiseCS.h, строка 950 · function

```
const TCHAR * NFORDenoise::RegressionKernel::FReconstructSpatialTemporalImage::GetEventName(EReconstructionType ReconstructionType)
```

AST · строки 950–958

```
952 Объявляет — static const TCHAR* const kEventNames[] = { TEXT("Scatter"), TEXT("Gather"), };
956 Операция — static_assert(UE_ARRAY_COUNT(kEventNames) == int32(EWeightedMultiplicationType::MAX), "Fix me");
957 Возвращает kEventNames[int32(ReconstructionType)]
```

<a id="sym-276980"></a>

## NFORDenoise::FAccumulateBufferToTextureCS::DECLARE_GLOBAL_SHADER

Plugins/Experimental/NFORDenoise/Source/NFORDenoise/Private/NFORDenoiseCS.h, строка 970 · prototype

```
NFORDenoise::FAccumulateBufferToTextureCS::DECLARE_GLOBAL_SHADER(FAccumulateBufferToTextureCS)
```

[Одноимённые определения макроса](macros.md#macro-315)

<a id="sym-276981"></a>

## NFORDenoise::FAccumulateBufferToTextureCS::SHADER_USE_PARAMETER_STRUCT

Plugins/Experimental/NFORDenoise/Source/NFORDenoise/Private/NFORDenoiseCS.h, строка 971 · prototype

```
NFORDenoise::FAccumulateBufferToTextureCS::SHADER_USE_PARAMETER_STRUCT(FAccumulateBufferToTextureCS,FGlobalShader)
```

[Одноимённые определения макроса](macros.md#macro-1794)

<a id="sym-276982"></a>

## NFORDenoise::FAccumulateBufferToTextureCS::SHADER_PARAMETER_RDG_BUFFER_SRV

Plugins/Experimental/NFORDenoise/Source/NFORDenoise/Private/NFORDenoiseCS.h, строка 975 · function

```
FParameters, NFORDenoise::FAccumulateBufferToTextureCS::SHADER_PARAMETER_RDG_BUFFER_SRV(StructuredBuffer<uint4>,StructuredBufferSource)
```

Границы Ctags · строки 975–987

```
984 Вызывает FGlobalShader::ModifyCompilationEnvironment(InParameters, OutEnvironment)
985 Вызывает OutEnvironment.SetDefine(TEXT("THREAD_GROUP_SIZE"), NON_LOCAL_MEAN_THREAD_GROUP_SIZE)
986 Вызывает OutEnvironment.CompilerFlags.Add(CFLAG_AllowTypedUAVLoads)
```

<a id="sym-276983"></a>

## NFORDenoise::FAccumulateBufferToTextureCS::ShouldCompilePermutation

Plugins/Experimental/NFORDenoise/Source/NFORDenoise/Private/NFORDenoiseCS.h, строка 989 · function

```
bool NFORDenoise::FAccumulateBufferToTextureCS::ShouldCompilePermutation(const FGlobalShaderPermutationParameters & Parameters)
```

Возвращает результат ShouldCompileNFORShadersForProject с аргументами Parameters.Platform. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 989–992

```
991 Возвращает ShouldCompileNFORShadersForProject(Parameters.Platform)
```

<a id="sym-276984"></a>

## NFORDenoise::FMSEEstimationCS::SHADER_PARAMETER_RDG_TEXTURE_SRV

Plugins/Experimental/NFORDenoise/Source/NFORDenoise/Private/NFORDenoiseCS.h, строка 1009 · function

```
FParameters, NFORDenoise::FMSEEstimationCS::SHADER_PARAMETER_RDG_TEXTURE_SRV(Texture2D,Variance)
```

Границы Ctags · строки 1009–1022

```
1019 Вызывает FGlobalShader::ModifyCompilationEnvironment(InParameters, OutEnvironment)
1020 Вызывает OutEnvironment.SetDefine(TEXT("THREAD_GROUP_SIZE"), NON_LOCAL_MEAN_THREAD_GROUP_SIZE)
1021 Вызывает OutEnvironment.SetDefine(TEXT("SOURCE_CHANNEL_COUNT"), 4)
```

<a id="sym-276985"></a>

## NFORDenoise::FMSEEstimationCS::ShouldCompilePermutation

Plugins/Experimental/NFORDenoise/Source/NFORDenoise/Private/NFORDenoiseCS.h, строка 1024 · function

```
bool NFORDenoise::FMSEEstimationCS::ShouldCompilePermutation(const FGlobalShaderPermutationParameters & Parameters)
```

Возвращает результат ShouldCompileNFORShadersForProject с аргументами Parameters.Platform. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 1024–1027

```
1026 Возвращает ShouldCompileNFORShadersForProject(Parameters.Platform)
```

<a id="sym-276986"></a>

## NFORDenoise::FGenerateSelectionMapCS::SHADER_PARAMETER

Plugins/Experimental/NFORDenoise/Source/NFORDenoise/Private/NFORDenoiseCS.h, строка 1041 · function

```
NFORDenoise::FGenerateSelectionMapCS::SHADER_PARAMETER(FIntPoint,TextureSize)
```

Границы Ctags · строки 1041–1049

```
1047 Вызывает FGlobalShader::ModifyCompilationEnvironment(InParameters, OutEnvironment)
1048 Вызывает OutEnvironment.SetDefine(TEXT("THREAD_GROUP_SIZE"), NON_LOCAL_MEAN_THREAD_GROUP_SIZE)
```

<a id="sym-276987"></a>

## NFORDenoise::FGenerateSelectionMapCS::ShouldCompilePermutation

Plugins/Experimental/NFORDenoise/Source/NFORDenoise/Private/NFORDenoiseCS.h, строка 1051 · function

```
bool NFORDenoise::FGenerateSelectionMapCS::ShouldCompilePermutation(const FGlobalShaderPermutationParameters & Parameters)
```

Возвращает результат ShouldCompileNFORShadersForProject с аргументами Parameters.Platform. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 1051–1054

```
1053 Возвращает ShouldCompileNFORShadersForProject(Parameters.Platform)
```

<a id="sym-276988"></a>

## NFORDenoise::FCombineFilteredImageCS::SHADER_PARAMETER_RDG_TEXTURE_SRV

Plugins/Experimental/NFORDenoise/Source/NFORDenoise/Private/NFORDenoiseCS.h, строка 1065 · function

```
NFORDenoise::FCombineFilteredImageCS::SHADER_PARAMETER_RDG_TEXTURE_SRV(Texture2D,SelectionMap)
```

Границы Ctags · строки 1065–1074

```
1072 Вызывает FGlobalShader::ModifyCompilationEnvironment(InParameters, OutEnvironment)
1073 Вызывает OutEnvironment.SetDefine(TEXT("THREAD_GROUP_SIZE"), NON_LOCAL_MEAN_THREAD_GROUP_SIZE)
```

<a id="sym-276989"></a>

## NFORDenoise::FCombineFilteredImageCS::ShouldCompilePermutation

Plugins/Experimental/NFORDenoise/Source/NFORDenoise/Private/NFORDenoiseCS.h, строка 1076 · function

```
bool NFORDenoise::FCombineFilteredImageCS::ShouldCompilePermutation(const FGlobalShaderPermutationParameters & Parameters)
```

Возвращает результат ShouldCompileNFORShadersForProject с аргументами Parameters.Platform. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 1076–1079

```
1078 Возвращает ShouldCompileNFORShadersForProject(Parameters.Platform)
```

<a id="sym-276990"></a>

## NFORDenoise::FNFORTextureDesc::FNFORTextureDesc

Plugins/Experimental/NFORDenoise/Source/NFORDenoise/Private/NFORDenoiseCS.h, строка 1096 · function

```
NFORDenoise::FNFORTextureDesc::FNFORTextureDesc(FRDGTextureRef Image,int32 ChannelOffset=0,int32 ChannelCount=4,int32 NumOfChannel=4)
```

AST · строки 1096–1097

```
1096 Инициализирует — : Image(Image), ChannelOffset(ChannelOffset), ChannelCount(ChannelCount), NumOfChannel(NumOfChannel)
1097 Пустое тело функции.
```

<a id="sym-276991"></a>

## NFORDenoise::FFeatureDesc::FFeatureDesc

Plugins/Experimental/NFORDenoise/Source/NFORDenoise/Private/NFORDenoiseCS.h, строка 1117 · function

```
NFORDenoise::FFeatureDesc::FFeatureDesc(FNFORTextureDesc Feature,FNFORTextureDesc Variance,EVarianceType VarianceType=EVarianceType::GreyScale,bool bCleanFeature=false)
```

AST · строки 1117–1118

```
1118 Инициализирует — :Feature(Feature), Variance(Variance), VarianceType(VarianceType), bCleanFeature(bCleanFeature)
1118 Пустое тело функции.
```

<a id="sym-276992"></a>

## NFORDenoise::FilterFeatures

Plugins/Experimental/NFORDenoise/Source/NFORDenoise/Private/NFORDenoiseCS.h, строка 1124 · prototype

```
void NFORDenoise::FilterFeatures(FRDGBuilder & GraphBuilder,const FSceneView & View,const TArray<FFeatureDesc> & FeatureDescs)
```

[Разбор связанной реализации](symbols-0277.md#sym-276904)

Комментарий исходника

```
Denoise features based on non-local mean on its variance texture.
```

<a id="sym-276993"></a>

## NFORDenoise::FilterMain

Plugins/Experimental/NFORDenoise/Source/NFORDenoise/Private/NFORDenoiseCS.h, строка 1130 · prototype

```
bool NFORDenoise::FilterMain(FRDGBuilder & GraphBuilder,const FSceneView & View,const TArray<FRadianceDesc> & Radiances,const TArray<FFeatureDesc> & FeatureDescs,const FRDGTextureRef & DenoisedRadiance)
```

[Разбор связанной реализации](symbols-0277.md#sym-276905)

Комментарий исходника

```
Denoise the radiance based on spatial temporal features.
```

<a id="sym-276994"></a>

## NFORRegressionSolverCPU::GetRecombineType

Plugins/Experimental/NFORDenoise/Source/NFORDenoise/Private/NFORRegressionCPUSolver.cpp, строка 46 · function

```
ERecombineType NFORRegressionSolverCPU::GetRecombineType()
```

AST · строки 46–54

```
48 Объявляет — const int32 RecombineType = FMath::Clamp( CVarNFORRegressionRecombineType.GetValueOnAnyThread(), static_cast<int32>(ERecombineType::Auto), static_cast<int32>(ERecombineType::MAX)-1);
53 Возвращает static_cast<ERecombineType>(RecombineType)
```

<a id="sym-276995"></a>

## NFORRegressionSolverCPU::NFORFirstOrderRegressionState::Update

Plugins/Experimental/NFORDenoise/Source/NFORDenoise/Private/NFORRegressionCPUSolver.cpp, строка 72 · prototype

```
void NFORRegressionSolverCPU::NFORFirstOrderRegressionState::Update(FIntPoint TextureSize,int NumFeatureChannel,int NumWeights,int NumRadianceChannels)
```

[Разбор связанной реализации](symbols-0277.md#sym-277000)

Комментарий исходника

```
Size: Texture image size Y
```

<a id="sym-276996"></a>

## NFORRegressionSolverCPU::NFORFirstOrderRegressionState::Update

Plugins/Experimental/NFORDenoise/Source/NFORDenoise/Private/NFORRegressionCPUSolver.cpp, строка 73 · prototype

```
void NFORRegressionSolverCPU::NFORFirstOrderRegressionState::Update(const FWeightedLSRDesc & WeightedLSRDesc)
```

[Разбор связанной реализации](symbols-0278.md#sym-277002)

<a id="sym-276997"></a>

## NFORRegressionSolverCPU::Apply

Plugins/Experimental/NFORDenoise/Source/NFORDenoise/Private/NFORRegressionCPUSolver.cpp, строка 76 · prototype

```
void NFORRegressionSolverCPU::Apply(NFORFirstOrderRegressionState & FirstOrderRegressionState)
```

[Разбор связанной реализации](symbols-0278.md#sym-277004)

<a id="sym-276998"></a>

## NFORRegressionSolverCPU::FNFORLinearSolve::Update

Plugins/Experimental/NFORDenoise/Source/NFORDenoise/Private/NFORRegressionCPUSolver.cpp, строка 87 · prototype

```
void NFORRegressionSolverCPU::FNFORLinearSolve::Update(int NumOfElements,int NumFeatureChannel,int NumRadianceChannels)
```

[Разбор связанной реализации](symbols-0278.md#sym-277005)

<a id="sym-276999"></a>

## NFORRegressionSolverCPU::Solve

Plugins/Experimental/NFORDenoise/Source/NFORDenoise/Private/NFORRegressionCPUSolver.cpp, строка 90 · prototype

```
void NFORRegressionSolverCPU::Solve(FNFORLinearSolve & NFORLinearSolve)
```

[Разбор связанной реализации](symbols-0278.md#sym-277006)

<a id="sym-277000"></a>

## NFORRegressionSolverCPU::NFORFirstOrderRegressionState::Update

Plugins/Experimental/NFORDenoise/Source/NFORDenoise/Private/NFORRegressionCPUSolver.cpp, строка 92 · function

```
void NFORRegressionSolverCPU::NFORFirstOrderRegressionState::Update(FIntPoint Size,int NumFeatureChannel,int NumWeights,int NumRadianceChannels)
```

AST · строки 92–119

```
94 Объявляет — int NewSize = Size.X * Size.Y;
95 Объявляет — const bool bImageSizeChanged = Y.Num() != NewSize;
96 Объявляет — const bool bNumFeatureChannelChanged = CurrentNumChannels != NumFeatureChannel;
97 Объявляет — const bool bNumWeightsChanged = CurrentNumWeights != NumWeights;
99 Если (bImageSizeChanged)
101   Вызывает Y.SetNumUninitialized(NewSize)
102   Вызывает Buffer.SetNumUninitialized(NewSize)
105 Если (bImageSizeChanged || bNumFeatureChannelChanged)
107   Вызывает X.SetNumUninitialized(NewSize * NumFeatureChannel)
110 Если (bImageSizeChanged || bNumWeightsChanged)
112   Вызывает W.SetNumUninitialized(NewSize * NumWeights)
115 Записывает в CurrentSize значение Size
116 Записывает в CurrentNumChannels значение NumFeatureChannel
117 Записывает в CurrentNumWeights значение NumWeights
118 Записывает в CurrentNumRadianceChannels значение NumRadianceChannels
```

