# Записи 1271001–1272000

[По модулям](README.md) · [Предыдущий том](symbols-1271.md) · [Следующий том](symbols-1273.md)

<a id="sym-1271001"></a>

## FDataflowPath::ToString

Source/Runtime/Dataflow/Core/Private/Dataflow/DataflowPath.cpp, строка 7 · function

```
FString FDataflowPath::ToString() const
```

AST · строки 7–32

```
9 Объявляет — FString OutString;
11 Если (Node.IsEmpty())
13   Записывает в OutString значение FString::Printf(TEXT("Graph=%s"), *Graph)
15 Иначе
17   Если (Input.IsEmpty() && Output.IsEmpty())
19     Записывает в OutString значение FString::Printf(TEXT("Graph=%s|Node=%s"), *Graph, *Node)
21   Иначе
21     Если (Output.IsEmpty())
23       Записывает в OutString значение FString::Printf(TEXT("Graph=%s|Node=%s|Input=%s"), *Graph, *Node, *Input)
25     Иначе
25       Если (Input.IsEmpty())
27         Записывает в OutString значение FString::Printf(TEXT("Graph=%s|Node=%s|Output=%s"), *Graph, *Node, *Output)
31 Возвращает OutString
```

<a id="sym-1271002"></a>

## FDataflowPath::PathHasInput

Source/Runtime/Dataflow/Core/Private/Dataflow/DataflowPath.cpp, строка 34 · function

```
bool FDataflowPath::PathHasInput() const
```

AST · строки 34–37

```
36 Возвращает !Input.IsEmpty()
```

<a id="sym-1271003"></a>

## FDataflowPath::PathHasOutput

Source/Runtime/Dataflow/Core/Private/Dataflow/DataflowPath.cpp, строка 39 · function

```
bool FDataflowPath::PathHasOutput() const
```

AST · строки 39–42

```
41 Возвращает !Output.IsEmpty()
```

<a id="sym-1271004"></a>

## FDataflowPath::DecodePath

Source/Runtime/Dataflow/Core/Private/Dataflow/DataflowPath.cpp, строка 44 · function

```
void FDataflowPath::DecodePath(const FString InPath)
```

AST · строки 44–83

```
46 Объявляет — TArray<FString> Tokens;
47 Объявляет — int32 NumElems = InPath.ParseIntoArray(Tokens, TEXT("|"));
49 Объявляет — FString StringA, StringB;
51 Записывает в Graph значение ""
52 Записывает в Node значение ""
53 Записывает в Input значение ""
54 Записывает в Output значение ""
57 Если (Tokens.Num() > 0)
59   Вызывает Tokens[0].Split(TEXT("="), &StringA, &StringB)
60   Записывает в Graph значение StringB
64 Если (Tokens.Num() > 1)
66   Вызывает Tokens[1].Split(TEXT("="), &StringA, &StringB)
67   Записывает в Node значение StringB
71 Если (Tokens.Num() > 1 && InPath.Contains("Input", ESearchCase::CaseSensitive, ESearchDir::FromStart))
73   Вызывает Tokens[2].Split(TEXT("="), &StringA, &StringB)
74   Записывает в Input значение StringB
78 Если (Tokens.Num() > 1 && InPath.Contains("Output", ESearchCase::CaseSensitive, ESearchDir::FromStart))
80   Вызывает Tokens[2].Split(TEXT("="), &StringA, &StringB)
81   Записывает в Output значение StringB
```

<a id="sym-1271005"></a>

## FDataflowPlane::FDataflowPlane

Source/Runtime/Dataflow/Core/Private/Dataflow/DataflowPlane.cpp, строка 8 · function

```
FDataflowPlane::FDataflowPlane(const FPlane & InPlane)
```

AST · строки 8–12

```
10 Записывает в Normal значение InPlane.GetNormal()
11 Записывает в Point значение InPlane.GetOrigin()
```

<a id="sym-1271006"></a>

## FDataflowPlane::AsPlane

Source/Runtime/Dataflow/Core/Private/Dataflow/DataflowPlane.cpp, строка 14 · function

```
FPlane FDataflowPlane::AsPlane() const
```

AST · строки 14–17

```
16 Возвращает FPlane(Point, Normal.GetSafeNormal())
```

<a id="sym-1271007"></a>

## FDataflowPlane::AsTransform

Source/Runtime/Dataflow/Core/Private/Dataflow/DataflowPlane.cpp, строка 19 · function

```
FTransform FDataflowPlane::AsTransform() const
```

AST · строки 19–31

```
21 Если (!Normal.IsNearlyZero() && Normal.IsNormalized())
23   Объявляет — const FQuat Quat = FQuat::FindBetweenVectors(FVector::UpVector, Normal);
24   Возвращает FTransform(Quat, Point)
26 Иначе
28   Возвращает FTransform::Identity
```

<a id="sym-1271008"></a>

## FDataflowPlane::DistanceFromPoint

Source/Runtime/Dataflow/Core/Private/Dataflow/DataflowPlane.cpp, строка 33 · function

```
double FDataflowPlane::DistanceFromPoint(const FVector & InPoint) const
```

AST · строки 33–36

```
35 Возвращает AsPlane().PlaneDot(InPoint)
```

<a id="sym-1271009"></a>

## FDataflowPlane::GetTransformed

Source/Runtime/Dataflow/Core/Private/Dataflow/DataflowPlane.cpp, строка 38 · function

```
FDataflowPlane FDataflowPlane::GetTransformed(const FTransform & InTransform) const
```

AST · строки 38–49

```
40 Объявляет — const FVector TransformedPoint = InTransform.TransformPosition(Point);
42 Объявляет — FMatrix TransformMatrix = InTransform.ToMatrixWithScale();
43 Объявляет — const float MulBy = TransformMatrix.Determinant() < 0.f ? -1.f : 1.f;
45 Объявляет — FMatrix NormalsTransform = TransformMatrix.TransposeAdjoint() * (double)MulBy;
46 Объявляет — const FVector TransformedNormal = NormalsTransform.TransformVector(Normal).GetSafeNormal();
48 Возвращает FDataflowPlane(TransformedPoint, TransformedNormal)
```

<a id="sym-1271010"></a>

## FDataflowPoints::GetPointsFacade

Source/Runtime/Dataflow/Core/Private/Dataflow/DataflowPoints.cpp, строка 8 · function

```
const GeometryCollection::Facades::FPointsFacade FDataflowPoints::GetPointsFacade() const
```

Возвращает результат GeometryCollection::Facades::FPointsFacade с аргументами Collection. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 8–11

```
10 Возвращает GeometryCollection::Facades::FPointsFacade(Collection)
```

<a id="sym-1271011"></a>

## FDataflowPoints::GetPointsFacade

Source/Runtime/Dataflow/Core/Private/Dataflow/DataflowPoints.cpp, строка 13 · function

```
GeometryCollection::Facades::FPointsFacade FDataflowPoints::GetPointsFacade()
```

Возвращает результат GeometryCollection::Facades::FPointsFacade с аргументами Collection. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 13–16

```
15 Возвращает GeometryCollection::Facades::FPointsFacade(Collection)
```

<a id="sym-1271012"></a>

## FDataflowPoints::Set

Source/Runtime/Dataflow/Core/Private/Dataflow/DataflowPoints.cpp, строка 18 · function

```
void FDataflowPoints::Set(FManagedArrayCollection & InCollection)
```

Передаёт управление InCollection.CopyTo с аргументами &Collection. Сам вызов записан как отдельная инструкция.

AST · строки 18–21

```
20 Вызывает InCollection.CopyTo(&Collection)
```

<a id="sym-1271013"></a>

## FDataflowPoints::Set

Source/Runtime/Dataflow/Core/Private/Dataflow/DataflowPoints.cpp, строка 23 · function

```
void FDataflowPoints::Set(const FManagedArrayCollection & InCollection)
```

Передаёт управление InCollection.CopyTo с аргументами &Collection. Сам вызов записан как отдельная инструкция.

AST · строки 23–26

```
25 Вызывает InCollection.CopyTo(&Collection)
```

<a id="sym-1271014"></a>

## UE::Dataflow::RegisterPrimitiveTypes

Source/Runtime/Dataflow/Core/Private/Dataflow/DataflowPrimitiveTypes.cpp, строка 12 · function

```
void UE::Dataflow::RegisterPrimitiveTypes()
```

AST · строки 12–21

```
14 Вызывает UE_DATAFLOW_REGISTER_ANYTYPE(FDataflowPrimitiveTypes)
15 Вызывает UE_DATAFLOW_REGISTER_ANYTYPE(FDataflowPrimitiveArrayTypes)
17 Объявляет — static const FLinearColor CDefaultNodeBodyTintColor = FLinearColor(0.f, 0.f, 0.f, 0.5f);
18 Объявляет — static const float CDefaultWireThickness = 2.f;
20 Вызывает DATAFLOW_NODE_REGISTER_CREATION_FACTORY_PIN_SETTINGS_BY_TYPE("FDataflowPrimitiveTypes", FLinearColor(0.6f, 0.f, 0.6f), CDefaultWireThickness)
```

<a id="sym-1271015"></a>

## FDataflowSelection::Initialize

Source/Runtime/Dataflow/Core/Private/Dataflow/DataflowSelection.cpp, строка 10 · function

```
void FDataflowSelection::Initialize(int32 NumBits,bool Value)
```

Передаёт управление SelectionArray.Init с аргументами Value, NumBits. Сам вызов записан как отдельная инструкция.

AST · строки 10–13

```
12 Вызывает SelectionArray.Init(Value, NumBits)
```

<a id="sym-1271016"></a>

## FDataflowSelection::Initialize

Source/Runtime/Dataflow/Core/Private/Dataflow/DataflowSelection.cpp, строка 15 · function

```
void FDataflowSelection::Initialize(const FDataflowSelection & Other)
```

Выполняет присваивание SelectionArray из Other.SelectionArray. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 15–18

```
17 Записывает в SelectionArray значение Other.SelectionArray
```

<a id="sym-1271017"></a>

## FDataflowSelection::Initialize

Source/Runtime/Dataflow/Core/Private/Dataflow/DataflowSelection.cpp, строка 20 · function

```
void FDataflowSelection::Initialize(const TBitArray<> & Other)
```

Выполняет присваивание SelectionArray из Other. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 20–23

```
22 Записывает в SelectionArray значение Other
```

<a id="sym-1271018"></a>

## FDataflowSelection::InitializeFromCollection

Source/Runtime/Dataflow/Core/Private/Dataflow/DataflowSelection.cpp, строка 25 · function

```
void FDataflowSelection::InitializeFromCollection(const FManagedArrayCollection & InCollection,bool Value)
```

AST · строки 25–28

```
27 Вызывает SelectionArray.Init(Value, InCollection.NumElements(GroupName))
```

<a id="sym-1271019"></a>

## FDataflowSelection::Clear

Source/Runtime/Dataflow/Core/Private/Dataflow/DataflowSelection.cpp, строка 30 · function

```
void FDataflowSelection::Clear()
```

AST · строки 30–33

```
32 Вызывает SelectionArray.Init(false, SelectionArray.Num())
```

<a id="sym-1271020"></a>

## FDataflowSelection::Num

Source/Runtime/Dataflow/Core/Private/Dataflow/DataflowSelection.cpp, строка 35 · function

```
int32 FDataflowSelection::Num() const
```

Возвращает результат SelectionArray.Num без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 35–38

```
37 Возвращает SelectionArray.Num()
```

<a id="sym-1271021"></a>

## FDataflowSelection::AsArrayValidated

Source/Runtime/Dataflow/Core/Private/Dataflow/DataflowSelection.cpp, строка 40 · function

```
void FDataflowSelection::AsArrayValidated(TArray<int32> & OutSelectionArr,const FManagedArrayCollection & InCollection) const
```

AST · строки 40–59

```
42 Если (IsValidForCollection(InCollection))
44   Вызывает AsArray(OutSelectionArr)
46 Иначе
48   Объявляет — int32 NumEl = InCollection.NumElements(GroupName);
49   Вызывает UE_LOGF(LogChaosDataflow, Warning, "Selection had mismatched element count vs array: %d vs %d", Num(), NumEl)
50   Объявляет — int32 ValidNum = FMath::Min(NumEl, Num());
51   Цикл — for (int32 Idx = 0; Idx < ValidNum; ++Idx)
53     Если (SelectionArray[Idx])
55       Вызывает OutSelectionArr.Add(Idx)
```

<a id="sym-1271022"></a>

## FDataflowSelection::AsArrayValidated

Source/Runtime/Dataflow/Core/Private/Dataflow/DataflowSelection.cpp, строка 61 · function

```
TArray<int32> FDataflowSelection::AsArrayValidated(const FManagedArrayCollection & InCollection) const
```

AST · строки 61–66

```
63 Объявляет — TArray<int32> SelectionArr;
64 Вызывает AsArrayValidated(SelectionArr, InCollection)
65 Возвращает SelectionArr
```

<a id="sym-1271023"></a>

## FDataflowSelection::AsArray

Source/Runtime/Dataflow/Core/Private/Dataflow/DataflowSelection.cpp, строка 68 · function

```
void FDataflowSelection::AsArray(TArray<int32> & SelectionArr) const
```

AST · строки 68–84

```
70 Вызывает SelectionArr.Reset(SelectionArray.Num())
72 Объявляет — TBitArray<>::FConstIterator It(SelectionArray);
73 Цикл с условием — while (It)
75   Объявляет — int32 Index = It.GetIndex();
77   Если (SelectionArray[Index])
79     Вызывает SelectionArr.Add(Index)
82   Операция — ++It
```

<a id="sym-1271024"></a>

## FDataflowSelection::AsArray

Source/Runtime/Dataflow/Core/Private/Dataflow/DataflowSelection.cpp, строка 86 · function

```
TArray<int32> FDataflowSelection::AsArray() const
```

AST · строки 86–104

```
88 Объявляет — TArray<int32> SelectionArr;
90 Объявляет — TBitArray<>::FConstIterator It(SelectionArray);
91 Цикл с условием — while (It)
93   Объявляет — int32 Index = It.GetIndex();
95   Если (SelectionArray[Index])
97     Вызывает SelectionArr.Add(Index)
100   Операция — ++It
103 Возвращает SelectionArr
```

<a id="sym-1271025"></a>

## FDataflowSelection::SetFromArray

Source/Runtime/Dataflow/Core/Private/Dataflow/DataflowSelection.cpp, строка 106 · function

```
bool FDataflowSelection::SetFromArray(const TArray<int32> & SelectionArr)
```

AST · строки 106–126

```
108 Вызывает SelectionArray.Init(false, SelectionArray.Num())
109 Объявляет — bool bSuccess = true;
110 Перебор — for (int32 Elem : SelectionArr)
112   Если (SelectionArray.IsValidIndex(Elem))
114     Записывает в SelectionArray[Elem] значение true
116   Иначе
118     Записывает в bSuccess значение false
121 Если (!bSuccess)
123   Вызывает UE_LOGF(LogChaosDataflow, Warning, "FDataflowSelection::SetFromArray failed to set invalid indices.")
125 Возвращает bSuccess
```

<a id="sym-1271026"></a>

## FDataflowSelection::SetFromBitArray

Source/Runtime/Dataflow/Core/Private/Dataflow/DataflowSelection.cpp, строка 128 · function

```
void FDataflowSelection::SetFromBitArray(TBitArray<> && Other)
```

AST · строки 128–131

```
130 Записывает в SelectionArray значение MoveTemp(Other)
```

<a id="sym-1271027"></a>

## FDataflowSelection::SetFromArray

Source/Runtime/Dataflow/Core/Private/Dataflow/DataflowSelection.cpp, строка 133 · function

```
void FDataflowSelection::SetFromArray(const TArray<bool> & SelectionArr)
```

AST · строки 133–144

```
135 Вызывает SelectionArray.Init(false, SelectionArray.Num())
137 Цикл — for (int32 Idx = 0; Idx < SelectionArr.Num(); ++Idx)
139   Если (SelectionArr[Idx])
141     Вызывает SetSelected(Idx)
```

<a id="sym-1271028"></a>

## FDataflowSelection::AND

Source/Runtime/Dataflow/Core/Private/Dataflow/DataflowSelection.cpp, строка 146 · function

```
void FDataflowSelection::AND(const FDataflowSelection & Other,FDataflowSelection & Result) const
```

AST · строки 146–149

```
148 Записывает в Result.SelectionArray значение TBitArray<>::BitwiseAND(SelectionArray, Other.SelectionArray, EBitwiseOperatorFlags::MaxSize)
```

<a id="sym-1271029"></a>

## FDataflowSelection::OR

Source/Runtime/Dataflow/Core/Private/Dataflow/DataflowSelection.cpp, строка 151 · function

```
void FDataflowSelection::OR(const FDataflowSelection & Other,FDataflowSelection & Result) const
```

AST · строки 151–154

```
153 Записывает в Result.SelectionArray значение TBitArray<>::BitwiseOR(SelectionArray, Other.SelectionArray, EBitwiseOperatorFlags::MaxSize)
```

<a id="sym-1271030"></a>

## FDataflowSelection::XOR

Source/Runtime/Dataflow/Core/Private/Dataflow/DataflowSelection.cpp, строка 156 · function

```
void FDataflowSelection::XOR(const FDataflowSelection & Other,FDataflowSelection & Result) const
```

AST · строки 156–159

```
158 Записывает в Result.SelectionArray значение TBitArray<>::BitwiseXOR(SelectionArray, Other.SelectionArray, EBitwiseOperatorFlags::MaxSize)
```

<a id="sym-1271031"></a>

## FDataflowSelection::Subtract

Source/Runtime/Dataflow/Core/Private/Dataflow/DataflowSelection.cpp, строка 161 · function

```
void FDataflowSelection::Subtract(const FDataflowSelection & Other,FDataflowSelection & Result) const
```

AST · строки 161–166

```
163 Объявляет — TBitArray<> InvSelectionArray = Other.SelectionArray;
164 Вызывает InvSelectionArray.BitwiseNOT()
165 Записывает в Result.SelectionArray значение TBitArray<>::BitwiseAND(SelectionArray, InvSelectionArray, EBitwiseOperatorFlags::MaxSize)
```

<a id="sym-1271032"></a>

## FDataflowSelection::IsValid

Source/Runtime/Dataflow/Core/Private/Dataflow/DataflowSelection.cpp, строка 168 · function

```
bool FDataflowSelection::IsValid() const
```

AST · строки 168–171

```
170 Возвращает (!GroupName.IsNone() && SelectionArray.Num() > 0)
```

<a id="sym-1271033"></a>

## FDataflowSelection::NumSelected

Source/Runtime/Dataflow/Core/Private/Dataflow/DataflowSelection.cpp, строка 173 · function

```
int32 FDataflowSelection::NumSelected() const
```

AST · строки 173–176

```
175 Возвращает SelectionArray.CountSetBits(0, SelectionArray.Num())
```

<a id="sym-1271034"></a>

## FDataflowSelection::AnySelected

Source/Runtime/Dataflow/Core/Private/Dataflow/DataflowSelection.cpp, строка 178 · function

```
bool FDataflowSelection::AnySelected() const
```

AST · строки 178–192

```
180 Объявляет — TBitArray<>::FConstIterator It(SelectionArray);
181 Цикл с условием — while (It)
183   Если (It.GetValue())
185     Возвращает true
188   Операция — ++It
191 Возвращает false
```

<a id="sym-1271035"></a>

## FDataflowSelection::SetWithMask

Source/Runtime/Dataflow/Core/Private/Dataflow/DataflowSelection.cpp, строка 194 · function

```
void FDataflowSelection::SetWithMask(const bool Value,const FDataflowSelection & Mask)
```

AST · строки 194–206

```
196 Если (SelectionArray.Num() == Mask.Num())
198   Цикл — for (int32 Idx = 0; Idx < SelectionArray.Num(); ++Idx)
200     Если (Mask.IsSelected(Idx))
202       Записывает в SelectionArray[Idx] значение Value
```

<a id="sym-1271036"></a>

## FDataflowSelection::SetSelected

Source/Runtime/Dataflow/Core/Private/Dataflow/DataflowSelection.cpp, строка 208 · function

```
void FDataflowSelection::SetSelected(const TArray<int32> & Indices)
```

AST · строки 208–217

```
210 Цикл — for (int32 Idx = 0; Idx < Indices.Num(); ++Idx)
212   Если (SelectionArray.IsValidIndex(Indices[Idx]))
214     Вызывает SetSelected(Indices[Idx])
```

<a id="sym-1271037"></a>

## FDataflowSelection::SetSelectedWithCheck

Source/Runtime/Dataflow/Core/Private/Dataflow/DataflowSelection.cpp, строка 219 · function

```
bool FDataflowSelection::SetSelectedWithCheck(const TArray<int32> & Indices)
```

AST · строки 219–234

```
221 Цикл — for (int32 Idx = 0; Idx < Indices.Num(); ++Idx)
223   Если (SelectionArray.IsValidIndex(Indices[Idx]))
225     Вызывает SetSelected(Indices[Idx])
227   Иначе
229     Возвращает false
233 Возвращает true
```

<a id="sym-1271038"></a>

## FDataflowSelection::IsValidForCollection

Source/Runtime/Dataflow/Core/Private/Dataflow/DataflowSelection.cpp, строка 236 · function

```
bool FDataflowSelection::IsValidForCollection(const FManagedArrayCollection & InCollection) const
```

AST · строки 236–239

```
238 Возвращает !GroupName.IsNone() && (Num() != 0) && Num() == InCollection.NumElements(GroupName)
```

<a id="sym-1271039"></a>

## FDataflowSelection::InitFromArray

Source/Runtime/Dataflow/Core/Private/Dataflow/DataflowSelection.cpp, строка 241 · function

```
bool FDataflowSelection::InitFromArray(const FManagedArrayCollection & InCollection,const TArray<int32> & InSelectionArr)
```

AST · строки 241–245

```
243 Вызывает InitializeFromCollection(InCollection, false)
244 Возвращает SetFromArray(InSelectionArr)
```

<a id="sym-1271040"></a>

## FDataflowSelection::ToString

Source/Runtime/Dataflow/Core/Private/Dataflow/DataflowSelection.cpp, строка 247 · function

```
FString FDataflowSelection::ToString()
```

AST · строки 247–256

```
249 Объявляет — const int32 NumSelectedElems = NumSelected();
250 Объявляет — const int32 NumElems = SelectionArray.Num();
251 Объявляет — FString OutString;
253 Записывает в OutString значение FString::Printf(TEXT("Selected %s: %s of %s"), *GroupName.ToString(), *FString::FromInt(NumSelected()), *FString::FromInt(NumElems))
255 Возвращает OutString
```

<a id="sym-1271041"></a>

## FDataflowSelection::GetSelectionTypeFromCollection

Source/Runtime/Dataflow/Core/Private/Dataflow/DataflowSelection.cpp, строка 258 · function

```
FName FDataflowSelection::GetSelectionTypeFromCollection(const FDataflowConnection & InConnection)
```

AST · строки 258–290

```
260 Если (InConnection.IsType<FDataflowTransformSelection>())
262   Возвращает FDataflowTransformSelection::TransformGroupName
264 Иначе
264   Если (InConnection.IsType<FDataflowVertexSelection>())
266     Возвращает FDataflowVertexSelection::VerticesGroupName
268   Иначе
268     Если (InConnection.IsType<FDataflowFaceSelection>())
270       Возвращает FDataflowFaceSelection::FacesGroupName
272     Иначе
272       Если (InConnection.IsType<FDataflowGeometrySelection>())
274         Возвращает FDataflowGeometrySelection::GeometryGroupName
276       Иначе
276         Если (InConnection.IsType<FDataflowCurveSelection>())
278           Возвращает FDataflowCurveSelection::CurveGroupName
280         Иначе
280           Если (InConnection.IsType<FDataflowPointsSelection>())
282             Возвращает FDataflowPointsSelection::PointsGroupName
284           Иначе
284             Если (InConnection.IsType<FDataflowMaterialSelection>())
286               Возвращает FDataflowMaterialSelection::MaterialGroupName
289 Возвращает NAME_None
```

<a id="sym-1271042"></a>

## UDataflowSettings::UDataflowSettings

Source/Runtime/Dataflow/Core/Private/Dataflow/DataflowSettings.cpp, строка 7 · function

```
UDataflowSettings::UDataflowSettings(const FObjectInitializer & ObjectInitlaizer)
```

AST · строки 7–23

```
8 Инициализирует — : Super(ObjectInitlaizer)
10 Вызывает TransformLevelColors.LevelColors.AddUninitialized(10)
11 Записывает в TransformLevelColors.LevelColors[0] значение FLinearColor(FColor(0, 255, 255))
12 Записывает в TransformLevelColors.LevelColors[1] значение FLinearColor(FColor(243, 156, 18))
13 Записывает в TransformLevelColors.LevelColors[2] значение FLinearColor(FColor(46, 204, 113))
14 Записывает в TransformLevelColors.LevelColors[3] значение FLinearColor(FColor(255, 255, 0))
15 Записывает в TransformLevelColors.LevelColors[4] значение FLinearColor(FColor(169, 7, 228))
16 Записывает в TransformLevelColors.LevelColors[5] значение FLinearColor(FColor(255, 0, 255))
17 Записывает в TransformLevelColors.LevelColors[6] значение FLinearColor(FColor(26, 188, 156))
18 Записывает в TransformLevelColors.LevelColors[7] значение FLinearColor(FColor(189, 195, 199))
19 Записывает в TransformLevelColors.LevelColors[8] значение FLinearColor(FColor(0, 0, 255))
20 Записывает в TransformLevelColors.LevelColors[9] значение FLinearColor(FColor(0, 255, 0))
22 Записывает в TransformLevelColors.BlankColor значение FLinearColor(255, 255, 255, 255)
```

<a id="sym-1271043"></a>

## UDataflowSettings::GetCategoryName

Source/Runtime/Dataflow/Core/Private/Dataflow/DataflowSettings.cpp, строка 25 · function

```
FName UDataflowSettings::GetCategoryName() const
```

Возвращает результат TEXT с аргументами "Plugins". Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 25–28

```
27 Возвращает TEXT("Plugins")
```

<a id="sym-1271044"></a>

## UDataflowSettings::GetSectionText

Source/Runtime/Dataflow/Core/Private/Dataflow/DataflowSettings.cpp, строка 32 · function

```
FText UDataflowSettings::GetSectionText() const
```

Возвращает результат NSLOCTEXT с аргументами "DataflowPlugin", "DataflowSettingsSection", "Dataflow". Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 32–35

```
34 Возвращает NSLOCTEXT("DataflowPlugin", "DataflowSettingsSection", "Dataflow")
```

<a id="sym-1271045"></a>

## UDataflowSettings::PostEditChangeProperty

Source/Runtime/Dataflow/Core/Private/Dataflow/DataflowSettings.cpp, строка 37 · function

```
void UDataflowSettings::PostEditChangeProperty(FPropertyChangedEvent & PropertyChangedEvent)
```

AST · строки 37–46

```
39 Если (PropertyChangedEvent.Property != nullptr)
41   Вызывает OnDataflowSettingsChangedDelegate.Broadcast(NodeColorsMap)
42   Вызывает OnDataflowSettingsChangedPinSettingsDelegate.Broadcast(PinSettingsMap)
45 Вызывает Super::PostEditChangeProperty(PropertyChangedEvent)
```

<a id="sym-1271046"></a>

## UDataflowSettings::RegisterColors

Source/Runtime/Dataflow/Core/Private/Dataflow/DataflowSettings.cpp, строка 50 · function

```
FNodeColors UDataflowSettings::RegisterColors(const FName & Category,const FNodeColors & Colors)
```

AST · строки 50–57

```
52 Если (!NodeColorsMap.Contains(Category))
54   Вызывает NodeColorsMap.Add(Category, Colors)
56 Возвращает NodeColorsMap[Category]
```

<a id="sym-1271047"></a>

## UDataflowSettings::RegisterPinSettings

Source/Runtime/Dataflow/Core/Private/Dataflow/DataflowSettings.cpp, строка 59 · function

```
FPinSettings UDataflowSettings::RegisterPinSettings(const FName & InPinType,const FPinSettings & InSettings)
```

AST · строки 59–66

```
61 Если (!PinSettingsMap.Contains(InPinType))
63   Вызывает PinSettingsMap.Add(InPinType, InSettings)
65 Возвращает PinSettingsMap[InPinType]
```

<a id="sym-1271048"></a>

## FSimpleDebugDrawMesh::GetMaxVertexIndex

Source/Runtime/Dataflow/Core/Private/Dataflow/DataflowSimpleDebugDrawMesh.cpp, строка 6 · function

```
int32 FSimpleDebugDrawMesh::GetMaxVertexIndex() const
```

Возвращает результат Vertices.Num без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 6–9

```
8 Возвращает Vertices.Num()
```

<a id="sym-1271049"></a>

## FSimpleDebugDrawMesh::IsValidVertex

Source/Runtime/Dataflow/Core/Private/Dataflow/DataflowSimpleDebugDrawMesh.cpp, строка 11 · function

```
bool FSimpleDebugDrawMesh::IsValidVertex(int32 VertexIndex) const
```

AST · строки 11–14

```
13 Возвращает VertexIndex >= 0 && VertexIndex < Vertices.Num()
```

<a id="sym-1271050"></a>

## FSimpleDebugDrawMesh::GetVertexPosition

Source/Runtime/Dataflow/Core/Private/Dataflow/DataflowSimpleDebugDrawMesh.cpp, строка 16 · function

```
FVector FSimpleDebugDrawMesh::GetVertexPosition(int32 VertexIndex) const
```

Возвращает результат индексирования Vertices значением VertexIndex. Проверка допустимости индекса внутри оператора [] зависит от типа Vertices.

AST · строки 16–19

```
18 Возвращает Vertices[VertexIndex]
```

<a id="sym-1271051"></a>

## FSimpleDebugDrawMesh::GetVertexNormal

Source/Runtime/Dataflow/Core/Private/Dataflow/DataflowSimpleDebugDrawMesh.cpp, строка 21 · function

```
FVector FSimpleDebugDrawMesh::GetVertexNormal(int32 VertexIndex) const
```

Возвращает результат индексирования VertexNormals значением VertexIndex. Проверка допустимости индекса внутри оператора [] зависит от типа VertexNormals.

AST · строки 21–24

```
23 Возвращает VertexNormals[VertexIndex]
```

<a id="sym-1271052"></a>

## FSimpleDebugDrawMesh::SetVertex

Source/Runtime/Dataflow/Core/Private/Dataflow/DataflowSimpleDebugDrawMesh.cpp, строка 26 · function

```
void FSimpleDebugDrawMesh::SetVertex(const int32 VertexIndex,const FVector & VertexPosition)
```

AST · строки 26–32

```
28 Если (IsValidVertex(VertexIndex))
30   Записывает в Vertices[VertexIndex] значение VertexPosition
```

<a id="sym-1271053"></a>

## FSimpleDebugDrawMesh::GetMaxTriangleIndex

Source/Runtime/Dataflow/Core/Private/Dataflow/DataflowSimpleDebugDrawMesh.cpp, строка 34 · function

```
int32 FSimpleDebugDrawMesh::GetMaxTriangleIndex() const
```

Возвращает результат Triangles.Num без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 34–37

```
36 Возвращает Triangles.Num()
```

<a id="sym-1271054"></a>

## FSimpleDebugDrawMesh::IsValidTriangle

Source/Runtime/Dataflow/Core/Private/Dataflow/DataflowSimpleDebugDrawMesh.cpp, строка 39 · function

```
bool FSimpleDebugDrawMesh::IsValidTriangle(int32 TriangleIndex) const
```

AST · строки 39–42

```
41 Возвращает TriangleIndex >= 0 && TriangleIndex < Triangles.Num()
```

<a id="sym-1271055"></a>

## FSimpleDebugDrawMesh::GetTriangle

Source/Runtime/Dataflow/Core/Private/Dataflow/DataflowSimpleDebugDrawMesh.cpp, строка 44 · function

```
FIntVector3 FSimpleDebugDrawMesh::GetTriangle(int32 TriangleIndex) const
```

Возвращает результат индексирования Triangles значением TriangleIndex. Проверка допустимости индекса внутри оператора [] зависит от типа Triangles.

AST · строки 44–47

```
46 Возвращает Triangles[TriangleIndex]
```

<a id="sym-1271056"></a>

## FSimpleDebugDrawMesh::SetTriangle

Source/Runtime/Dataflow/Core/Private/Dataflow/DataflowSimpleDebugDrawMesh.cpp, строка 49 · function

```
void FSimpleDebugDrawMesh::SetTriangle(const int32 TriangleIndex,const int32 VertexIndexA,const int32 VertexIndexB,const int32 VertexIndexC)
```

AST · строки 49–55

```
51 Если (IsValidTriangle(TriangleIndex))
53   Записывает в Triangles[TriangleIndex] значение FIntVector(VertexIndexA, VertexIndexB, VertexIndexC)
```

<a id="sym-1271057"></a>

## FSimpleDebugDrawMesh::TransformVertices

Source/Runtime/Dataflow/Core/Private/Dataflow/DataflowSimpleDebugDrawMesh.cpp, строка 57 · function

```
void FSimpleDebugDrawMesh::TransformVertices(const FTransform & Transform)
```

AST · строки 57–68

```
59 Перебор — for (FVector& Vertex : Vertices)
61   Записывает в Vertex значение Transform.TransformPosition(Vertex)
64 Перебор — for (FVector& Normal : VertexNormals)
66   Записывает в Normal значение Transform.TransformVector(Normal)
```

<a id="sym-1271058"></a>

## BilinearInterp

Source/Runtime/Dataflow/Core/Private/Dataflow/DataflowSimpleDebugDrawMesh.cpp, строка 70 · function

```
FVector BilinearInterp(const FVector & V00,const FVector & V10,const FVector & V11,const FVector & V01,double Tx,double Ty)
```

AST · строки 70–75

```
72 Объявляет — FVector A = UE::Geometry::Lerp(V00, V01, Ty);
73 Объявляет — FVector B = UE::Geometry::Lerp(V10, V11, Ty);
74 Возвращает UE::Geometry::Lerp(A, B, Tx)
```

<a id="sym-1271059"></a>

## FSimpleDebugDrawMesh::MakeRectangleMesh

Source/Runtime/Dataflow/Core/Private/Dataflow/DataflowSimpleDebugDrawMesh.cpp, строка 77 · function

```
void FSimpleDebugDrawMesh::MakeRectangleMesh(const FVector & Origin,const float Width,const float Height,const int32 WidthVertexCount,const int32 HeightVertexCount)
```

AST · строки 77–152

```
79 Объявляет — int32 WidthNV = (WidthVertexCount > 1) ? WidthVertexCount : 2;
80 Объявляет — int32 HeightNV = (HeightVertexCount > 1) ? HeightVertexCount : 2;
82 Объявляет — int32 TotalNumVertices = WidthNV * HeightNV;
83 Объявляет — int32 TotalNumTriangles = 2 * (WidthNV - 1) * (HeightNV - 1);
85 Вызывает Vertices.Empty()
86 Вызывает Triangles.Empty()
88 Если (TotalNumVertices > 0)
90   Вызывает Vertices.AddUninitialized(TotalNumVertices)
91   Вызывает VertexNormals.AddUninitialized(TotalNumVertices)
93 Если (TotalNumTriangles > 0)
95   Вызывает Triangles.AddUninitialized(TotalNumTriangles)
99 Объявляет — FVector V00 = Origin + FVector(-Width / 2.0f, -Height / 2.0f, 0.f);
100 Объявляет — FVector V01 = Origin + FVector( Width / 2.0f, -Height / 2.0f, 0.f);
101 Объявляет — FVector V11 = Origin + FVector( Width / 2.0f, Height / 2.0f, 0.f);
102 Объявляет — FVector V10 = Origin + FVector(-Width / 2.0f, Height / 2.0f, 0.f);
105 Объявляет — const FVector Edge1 = V01 - V00;
106 Объявляет — const FVector Edge2 = V10 - V00;
107 Объявляет — FVector Normal = FVector::CrossProduct(Edge1, Edge2);
108 Вызывает Normal.Normalize()
110 Объявляет — int32 Vi = 0;
111 Объявляет — int32 Ti = 0;
114 Объявляет — int32 Start_vi = Vi;
115 Цикл — for (int32 Yi = 0; Yi < HeightNV; ++Yi)
117   Объявляет — double Ty = (double)Yi / (double)(HeightNV - 1);
118   Цикл — for (int32 Xi = 0; Xi < WidthNV; ++Xi)
120     Объявляет — double Tx = (double)Xi / (double)(WidthNV - 1);
121     Вызывает SetVertex(Vi, BilinearInterp(V00, V01, V11, V10, Tx, Ty))
123     Операция — Vi++
128 Цикл — for (int32 Y0 = 0; Y0 < HeightNV - 1; ++Y0)
130   Цикл — for (int32 X0 = 0; X0 < WidthNV - 1; ++X0)
132     Объявляет — int32 I00 = Start_vi + Y0 * WidthNV + X0;
133     Объявляет — int32 I10 = Start_vi + (Y0 + 1) * WidthNV + X0;
134     Объявляет — int32 I01 = I00 + 1;
135     Объявляет — int32 I11 = I10 + 1;
137     Вызывает SetTriangle(Ti, I00, I11, I01)
139     Операция — Ti++
141     Вызывает SetTriangle(Ti, I00, I10, I11)
143     Операция — Ti++
148 Цикл — for (int32 Idx = 0; Idx < TotalNumVertices; ++Idx)
150   Записывает в VertexNormals[Idx] значение Normal
```

<a id="sym-1271060"></a>

## UE::Dataflow::FSystem::Get

Source/Runtime/Dataflow/Core/Private/Dataflow/DataflowSystem.cpp, строка 7 · function

```
Dataflow::FSystem & UE::Dataflow::FSystem::Get()
```

Границы Ctags · строки 7–11

```
9 Объявляет — static Dataflow::FSystem Instance;
10 Возвращает Instance
```

<a id="sym-1271061"></a>

## UE::Dataflow::FSystem::Get

Source/Runtime/Dataflow/Core/Private/Dataflow/DataflowSystem.h, строка 12 · prototype

```
Dataflow::FSystem & UE::Dataflow::FSystem::Get()
```

[Разбор связанной реализации](symbols-1272.md#sym-1271060)

<a id="sym-1271062"></a>

## DEFINE_LOG_CATEGORY_STATIC

Source/Runtime/Dataflow/Core/Private/Dataflow/DataflowTaskGraph.cpp, строка 8 · prototype

```
DEFINE_LOG_CATEGORY_STATIC(LogDataflowTaskGraph,Log,All)
```

[Одноимённые определения макроса](macros.md#macro-424)

<a id="sym-1271063"></a>

## UE::Dataflow::FTask::IsCompleted

Source/Runtime/Dataflow/Core/Private/Dataflow/DataflowTaskGraph.cpp, строка 12 · function

```
bool UE::Dataflow::FTask::IsCompleted() const
```

Возвращает результат Task.IsCompleted без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 12–15

```
14 Возвращает Task.IsCompleted()
```

<a id="sym-1271064"></a>

## UE::Dataflow::FTask::IsValid

Source/Runtime/Dataflow/Core/Private/Dataflow/DataflowTaskGraph.cpp, строка 17 · function

```
bool UE::Dataflow::FTask::IsValid() const
```

Возвращает результат Task.IsValid без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 17–20

```
19 Возвращает Task.IsValid()
```

<a id="sym-1271065"></a>

## UE::Dataflow::FTaskGraph::FGameThreadTask::CanExecute

Source/Runtime/Dataflow/Core/Private/Dataflow/DataflowTaskGraph.cpp, строка 22 · function

```
bool UE::Dataflow::FTaskGraph::FGameThreadTask::CanExecute() const
```

Границы Ctags · строки 22–32

```
24 Перебор — for (const FTask& Prerequisite : Prerequisites)
26   Если (!Prerequisite.Task.IsCompleted())
28     Возвращает false
31 Возвращает true
```

<a id="sym-1271066"></a>

## UE::Dataflow::FTaskGraph::FGameThreadTask::IsCancelled

Source/Runtime/Dataflow/Core/Private/Dataflow/DataflowTaskGraph.cpp, строка 34 · function

```
bool UE::Dataflow::FTaskGraph::FGameThreadTask::IsCancelled() const
```

Границы Ctags · строки 34–37

```
36 Возвращает CancellationToken && CancellationToken->IsCanceled()
```

<a id="sym-1271067"></a>

## UE::Dataflow::FTaskGraph::FGameThreadTask::TryExecute

Source/Runtime/Dataflow/Core/Private/Dataflow/DataflowTaskGraph.cpp, строка 39 · function

```
bool UE::Dataflow::FTaskGraph::FGameThreadTask::TryExecute()
```

Границы Ctags · строки 39–52

```
41 Если (CanExecute())
43   Объявляет — const bool bIsCancelled = IsCancelled();
44   Если (TaskBody && !bIsCancelled)
46     Вызывает TaskBody()
48   Вызывает CompletionTaskEvent.Trigger()
49   Возвращает true
51 Возвращает false
```

<a id="sym-1271068"></a>

## UE::Dataflow::FTaskGraph::FTaskGraph

Source/Runtime/Dataflow/Core/Private/Dataflow/DataflowTaskGraph.cpp, строка 56 · function

```
UE::Dataflow::FTaskGraph::FTaskGraph()
```

AST · строки 56–60

```
59 Записывает в TickDelegateHandle значение FTSTicker::GetCoreTicker().AddTicker(FTickerDelegate::CreateRaw(this, &FTaskGraph::OnTick))
```

<a id="sym-1271069"></a>

## UE::Dataflow::FTaskGraph::~FTaskGraph

Source/Runtime/Dataflow/Core/Private/Dataflow/DataflowTaskGraph.cpp, строка 62 · function

```
UE::Dataflow::FTaskGraph::~FTaskGraph()
```

AST · строки 62–66

```
64 Вызывает FTSTicker::GetCoreTicker().RemoveTicker(TickDelegateHandle)
65 Вызывает TickDelegateHandle.Reset()
```

<a id="sym-1271070"></a>

## UE::Dataflow::FTaskGraph::LaunchGameThreadTask

Source/Runtime/Dataflow/Core/Private/Dataflow/DataflowTaskGraph.cpp, строка 68 · function

```
FTask UE::Dataflow::FTaskGraph::LaunchGameThreadTask(const TCHAR * DebugName,TUniqueFunction<void ()> && TaskBody,const TArray<FTask> & Prerequisites,FCancellationTokenPtr CancellationToken)
```

AST · строки 68–82

```
70 Вызывает GameThreadTasks.Emplace( MakeShared<FGameThreadTask>(FGameThreadTask { .DebugName = DebugName, .TaskBody = MoveTemp(TaskBody), .Prerequisites = Prerequisites, .CancellationToken = CancellationToken, .CompletionTaskEvent = UE::Tasks::FTaskEvent{ DebugName }, }))
79 Объявляет — FTask ReturnTask;
80 Записывает в ReturnTask.Task значение GameThreadTasks.Last()->CompletionTaskEvent
81 Возвращает ReturnTask
```

<a id="sym-1271071"></a>

## UE::Dataflow::FTaskGraph::LaunchAnyThreadTask

Source/Runtime/Dataflow/Core/Private/Dataflow/DataflowTaskGraph.cpp, строка 84 · function

```
FTask UE::Dataflow::FTaskGraph::LaunchAnyThreadTask(const TCHAR * DebugName,TUniqueFunction<void ()> && TaskBody,const TArray<FTask> & Prerequisites,FCancellationTokenPtr CancellationToken)
```

AST · строки 84–91

```
86 Объявляет — TArray<UE::Tasks::FTask> UETasksPrerequisites;
87 Вызывает Algo::Transform(Prerequisites, UETasksPrerequisites, [](const FTask& Task) { return Task.Task; })
88 Объявляет — FTask ReturnTask;
89 Записывает в ReturnTask.Task значение UE::Tasks::Launch(DebugName, MoveTemp(TaskBody), UETasksPrerequisites)
90 Возвращает ReturnTask
```

<a id="sym-1271072"></a>

## UE::Dataflow::FTaskGraph::LaunchAnyThreadTask::__anonef6051440102

Source/Runtime/Dataflow/Core/Private/Dataflow/DataflowTaskGraph.cpp, строка 87 · function

```
UE::Dataflow::FTaskGraph::LaunchAnyThreadTask::__anonef6051440102(const FTask& Task)
```

Лямбда AST · строки 87–87

```
87 Захват лямбды — []
87 Возвращает Task.Task
```

<a id="sym-1271073"></a>

## UE::Dataflow::FTaskGraph::OnTick

Source/Runtime/Dataflow/Core/Private/Dataflow/DataflowTaskGraph.cpp, строка 93 · function

```
bool UE::Dataflow::FTaskGraph::OnTick(float DeltaTime)
```

AST · строки 93–137

```
95 Вызывает UE_LOGF(LogDataflowTaskGraph, Verbose, "FTaskGraph::Tick -- START")
98 Объявляет — constexpr double TickTimeBudget = 5.0;
100 Объявляет — const double StartTimeMs = FPlatformTime::ToMilliseconds64(FPlatformTime::Cycles64());
101 Объявляет — double CurrentTimeMs = StartTimeMs;
103 Объявляет — TArray<FGameThreadTaskRef> NonExecutedTasks;
105 Объявляет — const int32 NumTasks = GameThreadTasks.Num();
106 Вызывает NonExecutedTasks.Reserve(NumTasks)
108 Объявляет — bool bOverBudget = false;
109 Цикл — for (int32 TaskIndex = 0; TaskIndex < NumTasks; ++TaskIndex)
111   Если (bOverBudget)
113     Вызывает NonExecutedTasks.Add(GameThreadTasks[TaskIndex])
115   Иначе
115     Если (!GameThreadTasks[TaskIndex]->TryExecute())
117       Вызывает NonExecutedTasks.Add(GameThreadTasks[TaskIndex])
119     Иначе
123       Записывает в CurrentTimeMs значение FPlatformTime::ToMilliseconds64(FPlatformTime::Cycles64())
124       Если ((CurrentTimeMs - StartTimeMs) > TickTimeBudget)
126         Записывает в bOverBudget значение true
133 Записывает в GameThreadTasks значение MoveTemp(NonExecutedTasks)
135 Вызывает UE_LOGF(LogDataflowTaskGraph, Verbose, "FTaskGraph::Tick -- END : time = [%.3f ms]", (float)(CurrentTimeMs - StartTimeMs))
136 Возвращает true
```

<a id="sym-1271074"></a>

## UE::Dataflow::FTask::IsCompleted

Source/Runtime/Dataflow/Core/Private/Dataflow/DataflowTaskGraph.h, строка 15 · prototype

```
bool UE::Dataflow::FTask::IsCompleted() const
```

[Разбор связанной реализации](symbols-1272.md#sym-1271063)

<a id="sym-1271075"></a>

## UE::Dataflow::FTask::IsValid

Source/Runtime/Dataflow/Core/Private/Dataflow/DataflowTaskGraph.h, строка 16 · prototype

```
bool UE::Dataflow::FTask::IsValid() const
```

[Разбор связанной реализации](symbols-1272.md#sym-1271064)

<a id="sym-1271076"></a>

## UE::Dataflow::FTask::Wait

Source/Runtime/Dataflow/Core/Private/Dataflow/DataflowTaskGraph.h, строка 20 · prototype

```
void UE::Dataflow::FTask::Wait()
```

Явное объявление · строки 20–20

```
Функция явно удалена (= delete). Использование выбранной перегрузки недопустимо.
```

<a id="sym-1271077"></a>

## UE::Dataflow::FTaskGraph::FTaskGraph

Source/Runtime/Dataflow/Core/Private/Dataflow/DataflowTaskGraph.h, строка 30 · prototype

```
UE::Dataflow::FTaskGraph::FTaskGraph()
```

[Разбор связанной реализации](symbols-1272.md#sym-1271068)

<a id="sym-1271078"></a>

## UE::Dataflow::FTaskGraph::~FTaskGraph

Source/Runtime/Dataflow/Core/Private/Dataflow/DataflowTaskGraph.h, строка 31 · prototype

```
UE::Dataflow::FTaskGraph::~FTaskGraph()
```

[Разбор связанной реализации](symbols-1272.md#sym-1271069)

<a id="sym-1271079"></a>

## UE::Dataflow::FTaskGraph::LaunchGameThreadTask

Source/Runtime/Dataflow/Core/Private/Dataflow/DataflowTaskGraph.h, строка 39 · prototype

```
FTask UE::Dataflow::FTaskGraph::LaunchGameThreadTask(const TCHAR * DebugName,TUniqueFunction<void ()> && TaskBody,const TArray<FTask> & Prerequisites,FCancellationTokenPtr CancellationToken={})
```

[Разбор связанной реализации](symbols-1272.md#sym-1271070)

Комментарий исходника

```
Launch a task to run on the game thread 
Execution will happen during the next execution of tick method of the taskgraph when all dependent tasks have be completed
```

<a id="sym-1271080"></a>

## UE::Dataflow::FTaskGraph::LaunchAnyThreadTask

Source/Runtime/Dataflow/Core/Private/Dataflow/DataflowTaskGraph.h, строка 44 · prototype

```
FTask UE::Dataflow::FTaskGraph::LaunchAnyThreadTask(const TCHAR * DebugName,TUniqueFunction<void ()> && TaskBody,const TArray<FTask> & Prerequisites,FCancellationTokenPtr CancellationToken={})
```

[Разбор связанной реализации](symbols-1272.md#sym-1271071)

Комментарий исходника

```
Launch a task to run on any thread
```

<a id="sym-1271081"></a>

## UE::Dataflow::FTaskGraph::FGameThreadTask::CanExecute

Source/Runtime/Dataflow/Core/Private/Dataflow/DataflowTaskGraph.h, строка 64 · prototype

```
bool UE::Dataflow::FTaskGraph::FGameThreadTask::CanExecute() const
```

[Разбор связанной реализации](symbols-1272.md#sym-1271065)

<a id="sym-1271082"></a>

## UE::Dataflow::FTaskGraph::FGameThreadTask::IsCancelled

Source/Runtime/Dataflow/Core/Private/Dataflow/DataflowTaskGraph.h, строка 65 · prototype

```
bool UE::Dataflow::FTaskGraph::FGameThreadTask::IsCancelled() const
```

[Разбор связанной реализации](symbols-1272.md#sym-1271066)

<a id="sym-1271083"></a>

## UE::Dataflow::FTaskGraph::FGameThreadTask::TryExecute

Source/Runtime/Dataflow/Core/Private/Dataflow/DataflowTaskGraph.h, строка 66 · prototype

```
bool UE::Dataflow::FTaskGraph::FGameThreadTask::TryExecute()
```

[Разбор связанной реализации](symbols-1272.md#sym-1271067)

<a id="sym-1271084"></a>

## UE::Dataflow::FTaskGraph::OnTick

Source/Runtime/Dataflow/Core/Private/Dataflow/DataflowTaskGraph.h, строка 71 · prototype

```
bool UE::Dataflow::FTaskGraph::OnTick(float DeltaTime)
```

[Разбор связанной реализации](symbols-1272.md#sym-1271073)

<a id="sym-1271085"></a>

## FDataflowTerminalNode::GetAssetPath

Source/Runtime/Dataflow/Core/Private/Dataflow/DataflowTerminalNode.cpp, строка 16 · function

```
FString FDataflowTerminalNode::GetAssetPath(const FString & InputPath,UObject * BoundAsset)
```

AST · строки 16–34

```
18 Объявляет — static FString EmptyString;
20 Объявляет — FString OutPath = InputPath;
21 Если (!FPackageName::IsValidObjectPath(OutPath))
24   Если (BoundAsset)
26     Записывает в OutPath значение BoundAsset->GetPathName()
28   Если (!FPackageName::IsValidObjectPath(OutPath))
30     Записывает в OutPath значение EmptyString
33 Возвращает OutPath
```

<a id="sym-1271086"></a>

## FDataflowTerminalNode::GetOrCreateAsset

Source/Runtime/Dataflow/Core/Private/Dataflow/DataflowTerminalNode.cpp, строка 36 · function

```
UObject * FDataflowTerminalNode::GetOrCreateAsset(UE::Dataflow::FContext & Context,const FString & InAssetPath,const UClass * AssetClass) const
```

AST · строки 36–95

```
38 Ветка препроцессора — #if WITH_EDITOR
39   Если (!FPackageName::IsValidObjectPath(InAssetPath))
41     Вызывает Context.Error(FText::Format( LOCTEXT("InvalidAssetPath", "invalid asset path: Path = {0}"), FText::FromString(InAssetPath)), this)
44     Возвращает nullptr
48   Объявляет — const FString PackageName = FPackageName::ObjectPathToPackageName(InAssetPath);
49   Объявляет — UPackage* Package = Cast<UPackage>(FindPackage(nullptr, *PackageName));
50   Если (Package == nullptr)
52     Записывает в Package значение CreatePackage(*PackageName)
54   Если (Package == nullptr)
56     Вызывает Context.Error(FText::Format( LOCTEXT("InvalidPackage", "Failed to find or create package {0}"), FText::FromString(PackageName)), this)
59     Возвращает nullptr
63   Объявляет — const FName AssetName = FName(FPackageName::GetLongPackageAssetName(PackageName));
64   Объявляет — UObject* ExistingObject = StaticFindObjectFastInternal( /*Class=*/ NULL, Package, AssetName, EFindObjectFlags::ExactClass);
65   Если (ExistingObject && !ExistingObject->GetClass()->IsChildOf(AssetClass))
67     Вызывает Context.Error(FText::Format( LOCTEXT("IncompatibleType", "Asset {0} already exists but is not a {1} compatible type"), FText::FromString(InAssetPath), FText::FromName(AssetClass->GetFName())), this)
71     Возвращает nullptr
74   Объявляет — UObject* OutObject = ExistingObject;
75   Если (!OutObject)
77     Записывает в OutObject значение NewObject<UObject>(Package, AssetClass, AssetName, RF_Public | RF_Standalone | RF_Transactional)
78     Если (!OutObject)
80       Вызывает Context.Error(FText::Format( LOCTEXT("AssetCreationFailed", "Failed to create asset {0}"), FText::FromString(InAssetPath)), this)
83       Возвращает nullptr
87   Вызывает OutObject->MarkPackageDirty()
88   Вызывает FAssetRegistryModule::AssetCreated(OutObject)
90   Возвращает OutObject
91   Ветка препроцессора — #else
92     Вызывает Context.Error(LOCTEXT("AssetCreationOnlyEditor", "Creation of assets only supported in Editor"), this)
93     Возвращает nullptr
```

<a id="sym-1271087"></a>

## UE::Dataflow::Utils::ParseIndicesStr

Source/Runtime/Dataflow/Core/Private/Dataflow/DataflowUtils.cpp, строка 13 · function

```
EErrorCode UE::Dataflow::Utils::ParseIndicesStr(const FString & InFramesString,TArray<int32> & OutIndices)
```

AST · строки 13–81

```
15 Вызывает OutIndices.Empty()
17 Объявляет — static const FRegexPattern AllowedCharsPattern(TEXT("^[-,0-9\\s]+$"));
19 Если (!FRegexMatcher(AllowedCharsPattern, InFramesString).FindNext())
22   Возвращает EErrorCode::InvalidChars
25 Объявляет — static const FRegexPattern SingleNumberPattern(TEXT("^\\s*(\\d+)\\s*$"));
26 Объявляет — static const FRegexPattern RangePattern(TEXT("^\\s*(\\d+)\\s*-\\s*(\\d+)\\s*$"));
28 Объявляет — TArray<FString> Segments;
29 Вызывает InFramesString.ParseIntoArray(Segments, TEXT(","), true)
30 Перебор — for (const FString& Segment : Segments)
32   Объявляет — bool bSegmentValid = false;
34   Объявляет — FRegexMatcher SingleNumberMatcher(SingleNumberPattern, Segment);
35   Если (SingleNumberMatcher.FindNext())
37     Объявляет — const int32 SingleNumber = FCString::Atoi(*SingleNumberMatcher.GetCaptureGroup(1));
39     Если (SingleNumber < 0 || SingleNumber > 100000)
41       Возвращает EErrorCode::NumberInRangeTooBig
44     Вызывает OutIndices.Add(SingleNumber)
45     Записывает в bSegmentValid значение true
47   Иначе
49     Объявляет — FRegexMatcher RangeMatcher(RangePattern, Segment);
50     Если (RangeMatcher.FindNext())
52       Объявляет — const int32 RangeStart = FCString::Atoi(*RangeMatcher.GetCaptureGroup(1));
53       Объявляет — const int32 RangeEnd = FCString::Atoi(*RangeMatcher.GetCaptureGroup(2));
55       Если (RangeStart > RangeEnd)
57         Возвращает EErrorCode::InvalidRangeStartEnd
60       Если (RangeStart < 0 || RangeStart > 100000 || RangeEnd < 0 || RangeEnd > 100000)
62         Возвращает EErrorCode::NumberInRangeTooBig
65       Цикл — for (int32 i = RangeStart; i <= RangeEnd; ++i)
67         Вызывает OutIndices.Add(i)
69       Записывает в bSegmentValid значение true
73   Если (!bSegmentValid)
76     Возвращает EErrorCode::InvalidFormatInSegment
80 Возвращает EErrorCode::None
```

<a id="sym-1271088"></a>

## UE::Dataflow::Utils::GetMinMaxInArray

Source/Runtime/Dataflow/Core/Private/Dataflow/DataflowUtils.cpp, строка 84 · function

```
void UE::Dataflow::Utils::GetMinMaxInArray(const TArray<float> & InArray,float & OutMin,float & OutMax)
```

AST · строки 84–110

```
86 Записывает в OutMin значение FLT_MAX
87 Записывает в OutMax значение -FLT_MAX
89 Объявляет — const int32 NumElems = InArray.Num();
90 Если (NumElems > 0)
92   Цикл — for (int32 Idx = 0; Idx < NumElems; ++Idx)
94     Если (InArray[Idx] < OutMin)
96       Записывает в OutMin значение InArray[Idx]
99     Если (InArray[Idx] > OutMax)
101       Записывает в OutMax значение InArray[Idx]
105   Завершает вызов без значения
108 Записывает в OutMin значение 0.0
109 Записывает в OutMax значение 0.0
```

<a id="sym-1271089"></a>

## UE::Dataflow::RegisterDataflowVectorNodes

Source/Runtime/Dataflow/Core/Private/Dataflow/DataflowVectorNodes.cpp, строка 13 · function

```
void UE::Dataflow::RegisterDataflowVectorNodes()
```

AST · строки 13–33

```
15 Вызывает DATAFLOW_NODE_REGISTER_CREATION_FACTORY(FDataflowVectorMakeVec2Node)
16 Вызывает DATAFLOW_NODE_REGISTER_CREATION_FACTORY(FDataflowVectorMakeVec3Node)
17 Вызывает DATAFLOW_NODE_REGISTER_CREATION_FACTORY(FDataflowVectorMakeVec4Node)
18 Вызывает DATAFLOW_NODE_REGISTER_CREATION_FACTORY(FDataflowVectorBreakNode)
19 Вызывает DATAFLOW_NODE_REGISTER_CREATION_FACTORY(FDataflowVectorAddNode)
20 Вызывает DATAFLOW_NODE_REGISTER_CREATION_FACTORY(FDataflowVectorSubtractNode)
21 Вызывает DATAFLOW_NODE_REGISTER_CREATION_FACTORY(FDataflowVectorMultiplyNode)
22 Вызывает DATAFLOW_NODE_REGISTER_CREATION_FACTORY(FDataflowVectorDivideNode)
23 Вызывает DATAFLOW_NODE_REGISTER_CREATION_FACTORY(FDataflowVectorDotProductNode)
24 Вызывает DATAFLOW_NODE_REGISTER_CREATION_FACTORY(FDataflowVectorLengthNode)
25 Вызывает DATAFLOW_NODE_REGISTER_CREATION_FACTORY(FDataflowVectorSquaredLengthNode)
26 Вызывает DATAFLOW_NODE_REGISTER_CREATION_FACTORY(FDataflowVectorDistanceNode)
27 Вызывает DATAFLOW_NODE_REGISTER_CREATION_FACTORY(FDataflowVectorCrossProductNode)
28 Вызывает DATAFLOW_NODE_REGISTER_CREATION_FACTORY(FDataflowVectorScaleNode)
29 Вызывает DATAFLOW_NODE_REGISTER_CREATION_FACTORY(FDataflowVectorNormalize)
31 Вызывает UE_DATAFLOW_REGISTER_AUTOCONVERT(FDataflowVectorTypes, FDataflowNumericTypes, FDataflowVectorBreakNode)
32 Вызывает UE_DATAFLOW_REGISTER_AUTOCONVERT(FDataflowNumericTypes, FDataflowVectorTypes, FDataflowVectorMakeVec3Node)
```

<a id="sym-1271090"></a>

## FDataflowVectorMakeVec2Node::FDataflowVectorMakeVec2Node

Source/Runtime/Dataflow/Core/Private/Dataflow/DataflowVectorNodes.cpp, строка 38 · function

```
FDataflowVectorMakeVec2Node::FDataflowVectorMakeVec2Node(const UE::Dataflow::FNodeParameters & InParam,FGuid InGuid)
```

AST · строки 38–46

```
39 Инициализирует — : FDataflowNode(InParam, InGuid)
41 Вызывает RegisterInputConnection(&X)
42 Вызывает RegisterInputConnection(&Y)
43 Вызывает RegisterOutputConnection(&Vector2D)
45 Вызывает SetOutputConcreteType<FVector2D>(&Vector2D)
```

<a id="sym-1271091"></a>

## FDataflowVectorMakeVec2Node::Evaluate

Source/Runtime/Dataflow/Core/Private/Dataflow/DataflowVectorNodes.cpp, строка 48 · function

```
void FDataflowVectorMakeVec2Node::Evaluate(UE::Dataflow::FContext & Context,const FDataflowOutput * Out) const
```

AST · строки 48–56

```
50 Если (Out->IsA(&Vector2D))
52   Объявляет — const double InX = GetValue(Context, &X);
53   Объявляет — const double InY = GetValue(Context, &Y);
54   Вызывает SetValue(Context, FVector4(InX, InY, 0, 0), &Vector2D)
```

<a id="sym-1271092"></a>

## FDataflowVectorMakeVec3Node::FDataflowVectorMakeVec3Node

Source/Runtime/Dataflow/Core/Private/Dataflow/DataflowVectorNodes.cpp, строка 60 · function

```
FDataflowVectorMakeVec3Node::FDataflowVectorMakeVec3Node(const UE::Dataflow::FNodeParameters & InParam,FGuid InGuid)
```

AST · строки 60–69

```
61 Инициализирует — : FDataflowNode(InParam, InGuid)
63 Вызывает RegisterInputConnection(&X)
64 Вызывает RegisterInputConnection(&Y)
65 Вызывает RegisterInputConnection(&Z)
66 Вызывает RegisterOutputConnection(&Vector3D)
68 Вызывает SetOutputConcreteType<FVector>(&Vector3D)
```

<a id="sym-1271093"></a>

## FDataflowVectorMakeVec3Node::Evaluate

Source/Runtime/Dataflow/Core/Private/Dataflow/DataflowVectorNodes.cpp, строка 71 · function

```
void FDataflowVectorMakeVec3Node::Evaluate(UE::Dataflow::FContext & Context,const FDataflowOutput * Out) const
```

AST · строки 71–80

```
73 Если (Out->IsA(&Vector3D))
75   Объявляет — const double InX = GetValue(Context, &X);
76   Объявляет — const double InY = GetValue(Context, &Y);
77   Объявляет — const double InZ = GetValue(Context, &Z);
78   Вызывает SetValue(Context, FVector4(InX, InY, InZ, 0), &Vector3D)
```

<a id="sym-1271094"></a>

## FDataflowVectorMakeVec4Node::FDataflowVectorMakeVec4Node

Source/Runtime/Dataflow/Core/Private/Dataflow/DataflowVectorNodes.cpp, строка 84 · function

```
FDataflowVectorMakeVec4Node::FDataflowVectorMakeVec4Node(const UE::Dataflow::FNodeParameters & InParam,FGuid InGuid)
```

AST · строки 84–94

```
85 Инициализирует — : FDataflowNode(InParam, InGuid)
87 Вызывает RegisterInputConnection(&X)
88 Вызывает RegisterInputConnection(&Y)
89 Вызывает RegisterInputConnection(&Z)
90 Вызывает RegisterInputConnection(&W)
91 Вызывает RegisterOutputConnection(&Vector4D)
93 Вызывает SetOutputConcreteType<FVector4>(&Vector4D)
```

<a id="sym-1271095"></a>

## FDataflowVectorMakeVec4Node::Evaluate

Source/Runtime/Dataflow/Core/Private/Dataflow/DataflowVectorNodes.cpp, строка 96 · function

```
void FDataflowVectorMakeVec4Node::Evaluate(UE::Dataflow::FContext & Context,const FDataflowOutput * Out) const
```

AST · строки 96–106

```
98 Если (Out->IsA(&Vector4D))
100   Объявляет — const double InX = GetValue(Context, &X);
101   Объявляет — const double InY = GetValue(Context, &Y);
102   Объявляет — const double InZ = GetValue(Context, &Z);
103   Объявляет — const double InW = GetValue(Context, &W);
104   Вызывает SetValue(Context, FVector4(InX, InY, InZ, InW), &Vector4D)
```

<a id="sym-1271096"></a>

## FDataflowVectorBreakNode::FDataflowVectorBreakNode

Source/Runtime/Dataflow/Core/Private/Dataflow/DataflowVectorNodes.cpp, строка 110 · function

```
FDataflowVectorBreakNode::FDataflowVectorBreakNode(const UE::Dataflow::FNodeParameters & InParam,FGuid InGuid)
```

AST · строки 110–124

```
111 Инициализирует — : FDataflowNode(InParam, InGuid)
113 Вызывает RegisterInputConnection(&V)
114 Вызывает RegisterOutputConnection(&X)
115 Вызывает RegisterOutputConnection(&Y)
116 Вызывает RegisterOutputConnection(&Z)
117 Вызывает RegisterOutputConnection(&W)
120 Вызывает SetOutputConcreteType<double>(&X)
121 Вызывает SetOutputConcreteType<double>(&Y)
122 Вызывает SetOutputConcreteType<double>(&Z)
123 Вызывает SetOutputConcreteType<double>(&W)
```

<a id="sym-1271097"></a>

## FDataflowVectorBreakNode::Evaluate

Source/Runtime/Dataflow/Core/Private/Dataflow/DataflowVectorNodes.cpp, строка 126 · function

```
void FDataflowVectorBreakNode::Evaluate(UE::Dataflow::FContext & Context,const FDataflowOutput * Out) const
```

AST · строки 126–144

```
128 Если (Out->IsA(&X))
130   Вызывает SetValue(Context, GetValue(Context, &V).X, &X)
132 Иначе
132   Если (Out->IsA(&Y))
134     Вызывает SetValue(Context, GetValue(Context, &V).Y, &Y)
136   Иначе
136     Если (Out->IsA(&Z))
138       Вызывает SetValue(Context, GetValue(Context, &V).Z, &Z)
140     Иначе
140       Если (Out->IsA(&W))
142         Вызывает SetValue(Context, GetValue(Context, &V).W, &W)
```

<a id="sym-1271098"></a>

## FDataflowVectorAddNode::FDataflowVectorAddNode

Source/Runtime/Dataflow/Core/Private/Dataflow/DataflowVectorNodes.cpp, строка 148 · function

```
FDataflowVectorAddNode::FDataflowVectorAddNode(const UE::Dataflow::FNodeParameters & InParam,FGuid InGuid)
```

AST · строки 148–157

```
149 Инициализирует — : FDataflowNode(InParam, InGuid)
151 Вызывает RegisterInputConnection(&A)
152 Вызывает RegisterInputConnection(&B)
153 Вызывает RegisterOutputConnection(&V)
155 Вызывает SetOutputConcreteType<FVector4>(&V)
```

<a id="sym-1271099"></a>

## FDataflowVectorAddNode::Evaluate

Source/Runtime/Dataflow/Core/Private/Dataflow/DataflowVectorNodes.cpp, строка 159 · function

```
void FDataflowVectorAddNode::Evaluate(UE::Dataflow::FContext & Context,const FDataflowOutput * Out) const
```

AST · строки 159–167

```
161 Если (Out->IsA(&V))
163   Объявляет — const FVector4 InA = GetValue(Context, &A);
164   Объявляет — const FVector4 InB = GetValue(Context, &B);
165   Вызывает SetValue(Context, (InA + InB), &V)
```

<a id="sym-1271100"></a>

## FDataflowVectorSubtractNode::FDataflowVectorSubtractNode

Source/Runtime/Dataflow/Core/Private/Dataflow/DataflowVectorNodes.cpp, строка 171 · function

```
FDataflowVectorSubtractNode::FDataflowVectorSubtractNode(const UE::Dataflow::FNodeParameters & InParam,FGuid InGuid)
```

AST · строки 171–180

```
172 Инициализирует — : FDataflowNode(InParam, InGuid)
174 Вызывает RegisterInputConnection(&A)
175 Вызывает RegisterInputConnection(&B)
176 Вызывает RegisterOutputConnection(&V)
178 Вызывает SetOutputConcreteType<FVector4>(&V)
```

<a id="sym-1271101"></a>

## FDataflowVectorSubtractNode::Evaluate

Source/Runtime/Dataflow/Core/Private/Dataflow/DataflowVectorNodes.cpp, строка 182 · function

```
void FDataflowVectorSubtractNode::Evaluate(UE::Dataflow::FContext & Context,const FDataflowOutput * Out) const
```

AST · строки 182–190

```
184 Если (Out->IsA(&V))
186   Объявляет — const FVector4 InA = GetValue(Context, &A);
187   Объявляет — const FVector4 InB = GetValue(Context, &B);
188   Вызывает SetValue(Context, (InA - InB), &V)
```

<a id="sym-1271102"></a>

## FDataflowVectorMultiplyNode::FDataflowVectorMultiplyNode

Source/Runtime/Dataflow/Core/Private/Dataflow/DataflowVectorNodes.cpp, строка 194 · function

```
FDataflowVectorMultiplyNode::FDataflowVectorMultiplyNode(const UE::Dataflow::FNodeParameters & InParam,FGuid InGuid)
```

AST · строки 194–203

```
195 Инициализирует — : FDataflowNode(InParam, InGuid)
197 Вызывает RegisterInputConnection(&A)
198 Вызывает RegisterInputConnection(&B)
199 Вызывает RegisterOutputConnection(&V)
201 Вызывает SetOutputConcreteType<FVector4>(&V)
```

<a id="sym-1271103"></a>

## FDataflowVectorMultiplyNode::Evaluate

Source/Runtime/Dataflow/Core/Private/Dataflow/DataflowVectorNodes.cpp, строка 205 · function

```
void FDataflowVectorMultiplyNode::Evaluate(UE::Dataflow::FContext & Context,const FDataflowOutput * Out) const
```

AST · строки 205–213

```
207 Если (Out->IsA(&V))
209   Объявляет — const FVector4 InA = GetValue(Context, &A);
210   Объявляет — const FVector4 InB = GetValue(Context, &B);
211   Вызывает SetValue(Context, (InA * InB), &V)
```

<a id="sym-1271104"></a>

## FDataflowVectorDivideNode::FDataflowVectorDivideNode

Source/Runtime/Dataflow/Core/Private/Dataflow/DataflowVectorNodes.cpp, строка 217 · function

```
FDataflowVectorDivideNode::FDataflowVectorDivideNode(const UE::Dataflow::FNodeParameters & InParam,FGuid InGuid)
```

AST · строки 217–227

```
218 Инициализирует — : FDataflowNode(InParam, InGuid)
220 Вызывает RegisterInputConnection(&A)
221 Вызывает RegisterInputConnection(&B)
222 Вызывает RegisterInputConnection(&Fallback)
223 Вызывает RegisterOutputConnection(&V)
225 Вызывает SetOutputConcreteType<FVector4>(&V)
```

<a id="sym-1271105"></a>

## FDataflowVectorDivideNode::Evaluate

Source/Runtime/Dataflow/Core/Private/Dataflow/DataflowVectorNodes.cpp, строка 229 · function

```
void FDataflowVectorDivideNode::Evaluate(UE::Dataflow::FContext & Context,const FDataflowOutput * Out) const
```

AST · строки 229–243

```
231 Если (Out->IsA(&V))
233   Объявляет — const FVector4 InA = GetValue(Context, &A);
234   Объявляет — const FVector4 InB = GetValue(Context, &B);
235   Объявляет — const FVector4 InFallBack = GetValue(Context, &Fallback);
236   Объявляет — FVector4 OutV(0);
237   Записывает в OutV.X значение (InB.X == 0) ? InFallBack.X : (InA.X / InB.X)
238   Записывает в OutV.Y значение (InB.Y == 0) ? InFallBack.Y : (InA.Y / InB.Y)
239   Записывает в OutV.Z значение (InB.Z == 0) ? InFallBack.Z : (InA.Z / InB.Z)
240   Записывает в OutV.W значение (InB.W == 0) ? InFallBack.W : (InA.W / InB.W)
241   Вызывает SetValue(Context, OutV, &V)
```

<a id="sym-1271106"></a>

## FDataflowVectorDotProductNode::FDataflowVectorDotProductNode

Source/Runtime/Dataflow/Core/Private/Dataflow/DataflowVectorNodes.cpp, строка 247 · function

```
FDataflowVectorDotProductNode::FDataflowVectorDotProductNode(const UE::Dataflow::FNodeParameters & InParam,FGuid InGuid)
```

AST · строки 247–255

```
248 Инициализирует — : FDataflowNode(InParam, InGuid)
250 Вызывает RegisterInputConnection(&A)
251 Вызывает RegisterInputConnection(&B)
252 Вызывает RegisterOutputConnection(&DotProduct)
254 Вызывает SetOutputConcreteType<double>(&DotProduct)
```

<a id="sym-1271107"></a>

## FDataflowVectorDotProductNode::Evaluate

Source/Runtime/Dataflow/Core/Private/Dataflow/DataflowVectorNodes.cpp, строка 257 · function

```
void FDataflowVectorDotProductNode::Evaluate(UE::Dataflow::FContext & Context,const FDataflowOutput * Out) const
```

AST · строки 257–266

```
259 Если (Out->IsA(&DotProduct))
261   Объявляет — const FVector4 InA = GetValue(Context, &A);
262   Объявляет — const FVector4 InB = GetValue(Context, &B);
263   Объявляет — const double OutDotProduct = ((InA.X * InB.X) + (InA.Y * InB.Y) + (InA.Z * InB.Z) + (InA.W * InB.W));
264   Вызывает SetValue(Context, OutDotProduct, &DotProduct)
```

<a id="sym-1271108"></a>

## FDataflowVectorLengthNode::FDataflowVectorLengthNode

Source/Runtime/Dataflow/Core/Private/Dataflow/DataflowVectorNodes.cpp, строка 270 · function

```
FDataflowVectorLengthNode::FDataflowVectorLengthNode(const UE::Dataflow::FNodeParameters & InParam,FGuid InGuid)
```

AST · строки 270–277

```
271 Инициализирует — : FDataflowNode(InParam, InGuid)
273 Вызывает RegisterInputConnection(&V)
274 Вызывает RegisterOutputConnection(&Length)
276 Вызывает SetOutputConcreteType<double>(&Length)
```

<a id="sym-1271109"></a>

## FDataflowVectorLengthNode::Evaluate

Source/Runtime/Dataflow/Core/Private/Dataflow/DataflowVectorNodes.cpp, строка 279 · function

```
void FDataflowVectorLengthNode::Evaluate(UE::Dataflow::FContext & Context,const FDataflowOutput * Out) const
```

AST · строки 279–287

```
281 Если (Out->IsA(&Length))
283   Объявляет — const FVector4 InV = GetValue(Context, &V);
284   Объявляет — const double OutLength = FMath::Sqrt((InV.X * InV.X) + (InV.Y * InV.Y) + (InV.Z * InV.Z) + (InV.W * InV.W));
285   Вызывает SetValue(Context, OutLength, &Length)
```

<a id="sym-1271110"></a>

## FDataflowVectorSquaredLengthNode::FDataflowVectorSquaredLengthNode

Source/Runtime/Dataflow/Core/Private/Dataflow/DataflowVectorNodes.cpp, строка 291 · function

```
FDataflowVectorSquaredLengthNode::FDataflowVectorSquaredLengthNode(const UE::Dataflow::FNodeParameters & InParam,FGuid InGuid)
```

AST · строки 291–298

```
292 Инициализирует — : FDataflowNode(InParam, InGuid)
294 Вызывает RegisterInputConnection(&V)
295 Вызывает RegisterOutputConnection(&SquaredLength)
297 Вызывает SetOutputConcreteType<double>(&SquaredLength)
```

<a id="sym-1271111"></a>

## FDataflowVectorSquaredLengthNode::Evaluate

Source/Runtime/Dataflow/Core/Private/Dataflow/DataflowVectorNodes.cpp, строка 300 · function

```
void FDataflowVectorSquaredLengthNode::Evaluate(UE::Dataflow::FContext & Context,const FDataflowOutput * Out) const
```

AST · строки 300–308

```
302 Если (Out->IsA(&SquaredLength))
304   Объявляет — const FVector4 InV = GetValue(Context, &V);
305   Объявляет — const double OutSquaredLength = ((InV.X * InV.X) + (InV.Y * InV.Y) + (InV.Z * InV.Z) + (InV.W * InV.W));
306   Вызывает SetValue(Context, OutSquaredLength, &SquaredLength)
```

<a id="sym-1271112"></a>

## FDataflowVectorDistanceNode::FDataflowVectorDistanceNode

Source/Runtime/Dataflow/Core/Private/Dataflow/DataflowVectorNodes.cpp, строка 312 · function

```
FDataflowVectorDistanceNode::FDataflowVectorDistanceNode(const UE::Dataflow::FNodeParameters & InParam,FGuid InGuid)
```

AST · строки 312–320

```
313 Инициализирует — : FDataflowNode(InParam, InGuid)
315 Вызывает RegisterInputConnection(&A)
316 Вызывает RegisterInputConnection(&B)
317 Вызывает RegisterOutputConnection(&Distance)
319 Вызывает SetOutputConcreteType<double>(&Distance)
```

<a id="sym-1271113"></a>

## FDataflowVectorDistanceNode::Evaluate

Source/Runtime/Dataflow/Core/Private/Dataflow/DataflowVectorNodes.cpp, строка 322 · function

```
void FDataflowVectorDistanceNode::Evaluate(UE::Dataflow::FContext & Context,const FDataflowOutput * Out) const
```

AST · строки 322–332

```
324 Если (Out->IsA(&Distance))
326   Объявляет — const FVector4 InA = GetValue(Context, &A);
327   Объявляет — const FVector4 InB = GetValue(Context, &B);
328   Объявляет — const FVector4 Delta = (InB - InA);
329   Объявляет — const double OutDistance = FMath::Sqrt((Delta.X * Delta.X) + (Delta.Y * Delta.Y) + (Delta.Z * Delta.Z) + (Delta.W * Delta.W));
330   Вызывает SetValue(Context, OutDistance, &Distance)
```

<a id="sym-1271114"></a>

## FDataflowVectorCrossProductNode::FDataflowVectorCrossProductNode

Source/Runtime/Dataflow/Core/Private/Dataflow/DataflowVectorNodes.cpp, строка 336 · function

```
FDataflowVectorCrossProductNode::FDataflowVectorCrossProductNode(const UE::Dataflow::FNodeParameters & InParam,FGuid InGuid)
```

AST · строки 336–344

```
337 Инициализирует — : FDataflowNode(InParam, InGuid)
339 Вызывает RegisterInputConnection(&A)
340 Вызывает RegisterInputConnection(&B)
341 Вызывает RegisterOutputConnection(&CrossProduct)
343 Вызывает SetOutputConcreteType<FVector>(&CrossProduct)
```

<a id="sym-1271115"></a>

## FDataflowVectorCrossProductNode::Evaluate

Source/Runtime/Dataflow/Core/Private/Dataflow/DataflowVectorNodes.cpp, строка 346 · function

```
void FDataflowVectorCrossProductNode::Evaluate(UE::Dataflow::FContext & Context,const FDataflowOutput * Out) const
```

AST · строки 346–356

```
348 Если (Out->IsA(&CrossProduct))
351   Объявляет — const FVector InA(GetValue(Context, &A));
352   Объявляет — const FVector InB(GetValue(Context, &B));
353   Объявляет — const FVector OutCrossProduct = FVector::CrossProduct(InA, InB);
354   Вызывает SetValue(Context, OutCrossProduct, &CrossProduct)
```

<a id="sym-1271116"></a>

## FDataflowVectorScaleNode::FDataflowVectorScaleNode

Source/Runtime/Dataflow/Core/Private/Dataflow/DataflowVectorNodes.cpp, строка 360 · function

```
FDataflowVectorScaleNode::FDataflowVectorScaleNode(const UE::Dataflow::FNodeParameters & InParam,FGuid InGuid)
```

AST · строки 360–369

```
361 Инициализирует — : FDataflowNode(InParam, InGuid)
363 Записывает в Scale.Value значение 1.0
364 Вызывает RegisterInputConnection(&V)
365 Вызывает RegisterInputConnection(&Scale)
366 Вызывает RegisterOutputConnection(&Scaled)
368 Вызывает SetOutputConcreteType<FVector4>(&Scaled)
```

<a id="sym-1271117"></a>

## FDataflowVectorScaleNode::Evaluate

Source/Runtime/Dataflow/Core/Private/Dataflow/DataflowVectorNodes.cpp, строка 371 · function

```
void FDataflowVectorScaleNode::Evaluate(UE::Dataflow::FContext & Context,const FDataflowOutput * Out) const
```

AST · строки 371–380

```
373 Если (Out->IsA(&Scaled))
375   Объявляет — const FVector4 InV = GetValue(Context, &V);
376   Объявляет — const double InScale = GetValue(Context, &Scale);
377   Объявляет — const FVector4 OutResult = (InV * InScale);
378   Вызывает SetValue(Context, OutResult, &Scaled)
```

<a id="sym-1271118"></a>

## FDataflowVectorNormalize::FDataflowVectorNormalize

Source/Runtime/Dataflow/Core/Private/Dataflow/DataflowVectorNodes.cpp, строка 384 · function

```
FDataflowVectorNormalize::FDataflowVectorNormalize(const UE::Dataflow::FNodeParameters & InParam,FGuid InGuid)
```

AST · строки 384–392

```
385 Инициализирует — : FDataflowNode(InParam, InGuid)
387 Вызывает RegisterInputConnection(&V)
388 Вызывает RegisterOutputConnection(&Normalized)
390 Вызывает SetOutputConcreteType<FVector4>(&Normalized)
```

<a id="sym-1271119"></a>

## FDataflowVectorNormalize::Evaluate

Source/Runtime/Dataflow/Core/Private/Dataflow/DataflowVectorNodes.cpp, строка 394 · function

```
void FDataflowVectorNormalize::Evaluate(UE::Dataflow::FContext & Context,const FDataflowOutput * Out) const
```

AST · строки 394–402

```
396 Если (Out->IsA(&Normalized))
398   Объявляет — const FVector4 InV = GetValue(Context, &V);
399   Объявляет — const FVector4 OutResult = InV.GetSafeNormal();
400   Вызывает SetValue(Context, OutResult, &Normalized)
```

<a id="sym-1271120"></a>

## FDataflowVectorMakeVec2Node::Evaluate

Source/Runtime/Dataflow/Core/Private/Dataflow/DataflowVectorNodes.h, строка 34 · prototype

```
void FDataflowVectorMakeVec2Node::Evaluate(UE::Dataflow::FContext & Context,const FDataflowOutput * Out) const
```

[Разбор связанной реализации](symbols-1272.md#sym-1271091)

<a id="sym-1271121"></a>

## FDataflowVectorMakeVec3Node::FDataflowVectorMakeVec3Node

Source/Runtime/Dataflow/Core/Private/Dataflow/DataflowVectorNodes.h, строка 45 · prototype

```
FDataflowVectorMakeVec3Node::FDataflowVectorMakeVec3Node(const UE::Dataflow::FNodeParameters & InParam,FGuid InGuid=FGuid::NewGuid ())
```

[Разбор связанной реализации](symbols-1272.md#sym-1271092)

<a id="sym-1271122"></a>

## FDataflowVectorMakeVec3Node::Evaluate

Source/Runtime/Dataflow/Core/Private/Dataflow/DataflowVectorNodes.h, строка 64 · prototype

```
void FDataflowVectorMakeVec3Node::Evaluate(UE::Dataflow::FContext & Context,const FDataflowOutput * Out) const
```

[Разбор связанной реализации](symbols-1272.md#sym-1271093)

<a id="sym-1271123"></a>

## FDataflowVectorMakeVec4Node::FDataflowVectorMakeVec4Node

Source/Runtime/Dataflow/Core/Private/Dataflow/DataflowVectorNodes.h, строка 76 · prototype

```
FDataflowVectorMakeVec4Node::FDataflowVectorMakeVec4Node(const UE::Dataflow::FNodeParameters & InParam,FGuid InGuid=FGuid::NewGuid ())
```

[Разбор связанной реализации](symbols-1272.md#sym-1271094)

<a id="sym-1271124"></a>

## FDataflowVectorMakeVec4Node::Evaluate

Source/Runtime/Dataflow/Core/Private/Dataflow/DataflowVectorNodes.h, строка 99 · prototype

```
void FDataflowVectorMakeVec4Node::Evaluate(UE::Dataflow::FContext & Context,const FDataflowOutput * Out) const
```

[Разбор связанной реализации](symbols-1272.md#sym-1271095)

<a id="sym-1271125"></a>

## FDataflowVectorBreakNode::FDataflowVectorBreakNode

Source/Runtime/Dataflow/Core/Private/Dataflow/DataflowVectorNodes.h, строка 114 · prototype

```
FDataflowVectorBreakNode::FDataflowVectorBreakNode(const UE::Dataflow::FNodeParameters & InParam,FGuid InGuid=FGuid::NewGuid ())
```

[Разбор связанной реализации](symbols-1272.md#sym-1271096)

<a id="sym-1271126"></a>

## FDataflowVectorBreakNode::Evaluate

Source/Runtime/Dataflow/Core/Private/Dataflow/DataflowVectorNodes.h, строка 137 · prototype

```
void FDataflowVectorBreakNode::Evaluate(UE::Dataflow::FContext & Context,const FDataflowOutput * Out) const
```

[Разбор связанной реализации](symbols-1272.md#sym-1271097)

<a id="sym-1271127"></a>

## FDataflowVectorAddNode::FDataflowVectorAddNode

Source/Runtime/Dataflow/Core/Private/Dataflow/DataflowVectorNodes.h, строка 148 · prototype

```
FDataflowVectorAddNode::FDataflowVectorAddNode(const UE::Dataflow::FNodeParameters & InParam,FGuid InGuid=FGuid::NewGuid ())
```

[Разбор связанной реализации](symbols-1272.md#sym-1271098)

<a id="sym-1271128"></a>

## FDataflowVectorAddNode::Evaluate

Source/Runtime/Dataflow/Core/Private/Dataflow/DataflowVectorNodes.h, строка 163 · prototype

```
void FDataflowVectorAddNode::Evaluate(UE::Dataflow::FContext & Context,const FDataflowOutput * Out) const
```

[Разбор связанной реализации](symbols-1272.md#sym-1271099)

<a id="sym-1271129"></a>

## FDataflowVectorSubtractNode::FDataflowVectorSubtractNode

Source/Runtime/Dataflow/Core/Private/Dataflow/DataflowVectorNodes.h, строка 174 · prototype

```
FDataflowVectorSubtractNode::FDataflowVectorSubtractNode(const UE::Dataflow::FNodeParameters & InParam,FGuid InGuid=FGuid::NewGuid ())
```

[Разбор связанной реализации](symbols-1272.md#sym-1271100)

<a id="sym-1271130"></a>

## FDataflowVectorSubtractNode::Evaluate

Source/Runtime/Dataflow/Core/Private/Dataflow/DataflowVectorNodes.h, строка 189 · prototype

```
void FDataflowVectorSubtractNode::Evaluate(UE::Dataflow::FContext & Context,const FDataflowOutput * Out) const
```

[Разбор связанной реализации](symbols-1272.md#sym-1271101)

<a id="sym-1271131"></a>

## FDataflowVectorMultiplyNode::FDataflowVectorMultiplyNode

Source/Runtime/Dataflow/Core/Private/Dataflow/DataflowVectorNodes.h, строка 200 · prototype

```
FDataflowVectorMultiplyNode::FDataflowVectorMultiplyNode(const UE::Dataflow::FNodeParameters & InParam,FGuid InGuid=FGuid::NewGuid ())
```

[Разбор связанной реализации](symbols-1272.md#sym-1271102)

<a id="sym-1271132"></a>

## FDataflowVectorMultiplyNode::Evaluate

Source/Runtime/Dataflow/Core/Private/Dataflow/DataflowVectorNodes.h, строка 215 · prototype

```
void FDataflowVectorMultiplyNode::Evaluate(UE::Dataflow::FContext & Context,const FDataflowOutput * Out) const
```

[Разбор связанной реализации](symbols-1272.md#sym-1271103)

<a id="sym-1271133"></a>

## FDataflowVectorDivideNode::FDataflowVectorDivideNode

Source/Runtime/Dataflow/Core/Private/Dataflow/DataflowVectorNodes.h, строка 229 · prototype

```
FDataflowVectorDivideNode::FDataflowVectorDivideNode(const UE::Dataflow::FNodeParameters & InParam,FGuid InGuid=FGuid::NewGuid ())
```

[Разбор связанной реализации](symbols-1272.md#sym-1271104)

<a id="sym-1271134"></a>

## FDataflowVectorDivideNode::Evaluate

Source/Runtime/Dataflow/Core/Private/Dataflow/DataflowVectorNodes.h, строка 248 · prototype

```
void FDataflowVectorDivideNode::Evaluate(UE::Dataflow::FContext & Context,const FDataflowOutput * Out) const
```

[Разбор связанной реализации](symbols-1272.md#sym-1271105)

<a id="sym-1271135"></a>

## FDataflowVectorDotProductNode::FDataflowVectorDotProductNode

Source/Runtime/Dataflow/Core/Private/Dataflow/DataflowVectorNodes.h, строка 259 · prototype

```
FDataflowVectorDotProductNode::FDataflowVectorDotProductNode(const UE::Dataflow::FNodeParameters & InParam,FGuid InGuid=FGuid::NewGuid ())
```

[Разбор связанной реализации](symbols-1272.md#sym-1271106)

<a id="sym-1271136"></a>

## FDataflowVectorDotProductNode::Evaluate

Source/Runtime/Dataflow/Core/Private/Dataflow/DataflowVectorNodes.h, строка 274 · prototype

```
void FDataflowVectorDotProductNode::Evaluate(UE::Dataflow::FContext & Context,const FDataflowOutput * Out) const
```

[Разбор связанной реализации](symbols-1272.md#sym-1271107)

<a id="sym-1271137"></a>

## FDataflowVectorLengthNode::FDataflowVectorLengthNode

Source/Runtime/Dataflow/Core/Private/Dataflow/DataflowVectorNodes.h, строка 285 · prototype

```
FDataflowVectorLengthNode::FDataflowVectorLengthNode(const UE::Dataflow::FNodeParameters & InParam,FGuid InGuid=FGuid::NewGuid ())
```

[Разбор связанной реализации](symbols-1272.md#sym-1271108)

<a id="sym-1271138"></a>

## FDataflowVectorLengthNode::Evaluate

Source/Runtime/Dataflow/Core/Private/Dataflow/DataflowVectorNodes.h, строка 296 · prototype

```
void FDataflowVectorLengthNode::Evaluate(UE::Dataflow::FContext & Context,const FDataflowOutput * Out) const
```

[Разбор связанной реализации](symbols-1272.md#sym-1271109)

<a id="sym-1271139"></a>

## FDataflowVectorSquaredLengthNode::FDataflowVectorSquaredLengthNode

Source/Runtime/Dataflow/Core/Private/Dataflow/DataflowVectorNodes.h, строка 307 · prototype

```
FDataflowVectorSquaredLengthNode::FDataflowVectorSquaredLengthNode(const UE::Dataflow::FNodeParameters & InParam,FGuid InGuid=FGuid::NewGuid ())
```

[Разбор связанной реализации](symbols-1272.md#sym-1271110)

<a id="sym-1271140"></a>

## FDataflowVectorSquaredLengthNode::Evaluate

Source/Runtime/Dataflow/Core/Private/Dataflow/DataflowVectorNodes.h, строка 318 · prototype

```
void FDataflowVectorSquaredLengthNode::Evaluate(UE::Dataflow::FContext & Context,const FDataflowOutput * Out) const
```

[Разбор связанной реализации](symbols-1272.md#sym-1271111)

<a id="sym-1271141"></a>

## FDataflowVectorDistanceNode::FDataflowVectorDistanceNode

Source/Runtime/Dataflow/Core/Private/Dataflow/DataflowVectorNodes.h, строка 329 · prototype

```
FDataflowVectorDistanceNode::FDataflowVectorDistanceNode(const UE::Dataflow::FNodeParameters & InParam,FGuid InGuid=FGuid::NewGuid ())
```

[Разбор связанной реализации](symbols-1272.md#sym-1271112)

<a id="sym-1271142"></a>

## FDataflowVectorDistanceNode::Evaluate

Source/Runtime/Dataflow/Core/Private/Dataflow/DataflowVectorNodes.h, строка 344 · prototype

```
void FDataflowVectorDistanceNode::Evaluate(UE::Dataflow::FContext & Context,const FDataflowOutput * Out) const
```

[Разбор связанной реализации](symbols-1272.md#sym-1271113)

<a id="sym-1271143"></a>

## FDataflowVectorCrossProductNode::FDataflowVectorCrossProductNode

Source/Runtime/Dataflow/Core/Private/Dataflow/DataflowVectorNodes.h, строка 358 · prototype

```
FDataflowVectorCrossProductNode::FDataflowVectorCrossProductNode(const UE::Dataflow::FNodeParameters & InParam,FGuid InGuid=FGuid::NewGuid ())
```

[Разбор связанной реализации](symbols-1272.md#sym-1271114)

<a id="sym-1271144"></a>

## FDataflowVectorCrossProductNode::Evaluate

Source/Runtime/Dataflow/Core/Private/Dataflow/DataflowVectorNodes.h, строка 373 · prototype

```
void FDataflowVectorCrossProductNode::Evaluate(UE::Dataflow::FContext & Context,const FDataflowOutput * Out) const
```

[Разбор связанной реализации](symbols-1272.md#sym-1271115)

<a id="sym-1271145"></a>

## FDataflowVectorScaleNode::FDataflowVectorScaleNode

Source/Runtime/Dataflow/Core/Private/Dataflow/DataflowVectorNodes.h, строка 384 · prototype

```
FDataflowVectorScaleNode::FDataflowVectorScaleNode(const UE::Dataflow::FNodeParameters & InParam,FGuid InGuid=FGuid::NewGuid ())
```

[Разбор связанной реализации](symbols-1272.md#sym-1271116)

<a id="sym-1271146"></a>

## FDataflowVectorScaleNode::Evaluate

Source/Runtime/Dataflow/Core/Private/Dataflow/DataflowVectorNodes.h, строка 399 · prototype

```
void FDataflowVectorScaleNode::Evaluate(UE::Dataflow::FContext & Context,const FDataflowOutput * Out) const
```

[Разбор связанной реализации](symbols-1272.md#sym-1271117)

<a id="sym-1271147"></a>

## FDataflowVectorNormalize::FDataflowVectorNormalize

Source/Runtime/Dataflow/Core/Private/Dataflow/DataflowVectorNodes.h, строка 410 · prototype

```
FDataflowVectorNormalize::FDataflowVectorNormalize(const UE::Dataflow::FNodeParameters & InParam,FGuid InGuid=FGuid::NewGuid ())
```

[Разбор связанной реализации](symbols-1272.md#sym-1271118)

<a id="sym-1271148"></a>

## FDataflowVectorNormalize::Evaluate

Source/Runtime/Dataflow/Core/Private/Dataflow/DataflowVectorNodes.h, строка 421 · prototype

```
void FDataflowVectorNormalize::Evaluate(UE::Dataflow::FContext & Context,const FDataflowOutput * Out) const
```

[Разбор связанной реализации](symbols-1272.md#sym-1271119)

<a id="sym-1271149"></a>

## UE::Dataflow::RegisterDataflowVectorNodes

Source/Runtime/Dataflow/Core/Private/Dataflow/DataflowVectorNodes.h, строка 426 · prototype

```
void UE::Dataflow::RegisterDataflowVectorNodes()
```

[Разбор связанной реализации](symbols-1272.md#sym-1271089)

<a id="sym-1271150"></a>

## FDataflowSelectionTypes::GENERATED_USTRUCT_BODY

Source/Runtime/Dataflow/Core/Public/Dataflow/DataflowAnyType.h, строка 172 · prototype

```
FDataflowSelectionTypes::GENERATED_USTRUCT_BODY()
```

[Одноимённые определения макроса](macros.md#macro-576)

<a id="sym-1271151"></a>

## FDataflowRotationTypes::GENERATED_USTRUCT_BODY

Source/Runtime/Dataflow/Core/Public/Dataflow/DataflowAnyType.h, строка 250 · prototype

```
FDataflowRotationTypes::GENERATED_USTRUCT_BODY()
```

[Одноимённые определения макроса](macros.md#macro-576)

<a id="sym-1271152"></a>

## FDataflowMeshSelectionTypes::GENERATED_USTRUCT_BODY

Source/Runtime/Dataflow/Core/Public/Dataflow/DataflowAnyType.h, строка 263 · prototype

```
FDataflowMeshSelectionTypes::GENERATED_USTRUCT_BODY()
```

[Одноимённые определения макроса](macros.md#macro-576)

<a id="sym-1271153"></a>

## UE::Dataflow::AreTypesCompatible

Source/Runtime/Dataflow/Core/Public/Dataflow/DataflowAnyType.h, строка 271 · prototype

```
bool UE::Dataflow::AreTypesCompatible(FName TypeA,FName TypeB)
```

[Разбор связанной реализации](symbols-1271.md#sym-1270181)

<a id="sym-1271154"></a>

## UE::Dataflow::RegisterAnyTypes

Source/Runtime/Dataflow/Core/Public/Dataflow/DataflowAnyType.h, строка 273 · prototype

```
void UE::Dataflow::RegisterAnyTypes()
```

[Разбор связанной реализации](symbols-1271.md#sym-1270180)

<a id="sym-1271155"></a>

## UE::Dataflow::FAnyTypesRegistry::RegisterTypeStatic

Source/Runtime/Dataflow/Core/Public/Dataflow/DataflowAnyTypeRegistry.h, строка 17 · function

```
void UE::Dataflow::FAnyTypesRegistry::RegisterTypeStatic(FName TypeName)
```

AST · строки 17–20

```
19 Вызывает GetInstance().RegisterType<T>(TypeName)
```

<a id="sym-1271156"></a>

## UE::Dataflow::FAnyTypesRegistry::AreTypesCompatibleStatic

Source/Runtime/Dataflow/Core/Public/Dataflow/DataflowAnyTypeRegistry.h, строка 21 · prototype

```
bool UE::Dataflow::FAnyTypesRegistry::AreTypesCompatibleStatic(FName TypeA,FName TypeB)
```

[Разбор связанной реализации](symbols-1271.md#sym-1270182)

<a id="sym-1271157"></a>

## UE::Dataflow::FAnyTypesRegistry::GetStorageTypeStatic

Source/Runtime/Dataflow/Core/Public/Dataflow/DataflowAnyTypeRegistry.h, строка 22 · prototype

```
FName UE::Dataflow::FAnyTypesRegistry::GetStorageTypeStatic(FName Type)
```

[Разбор связанной реализации](symbols-1271.md#sym-1270183)

<a id="sym-1271158"></a>

## UE::Dataflow::FAnyTypesRegistry::RegisterAutoConvertNodeTypeStatic

Source/Runtime/Dataflow/Core/Public/Dataflow/DataflowAnyTypeRegistry.h, строка 24 · prototype

```
void UE::Dataflow::FAnyTypesRegistry::RegisterAutoConvertNodeTypeStatic(FName FromType,FName ToType,FName AutoConvertNode,FTypeFilterFunction TypeFilterFunction={})
```

[Разбор связанной реализации](symbols-1271.md#sym-1270184)

<a id="sym-1271159"></a>

## UE::Dataflow::FAnyTypesRegistry::GetAutoConvertNodeTypeStatic

Source/Runtime/Dataflow/Core/Public/Dataflow/DataflowAnyTypeRegistry.h, строка 25 · prototype

```
FName UE::Dataflow::FAnyTypesRegistry::GetAutoConvertNodeTypeStatic(FName FromType,FName ToType)
```

[Разбор связанной реализации](symbols-1271.md#sym-1270185)

<a id="sym-1271160"></a>

## UE::Dataflow::FAnyTypesRegistry::IsAnyTypeStatic

Source/Runtime/Dataflow/Core/Public/Dataflow/DataflowAnyTypeRegistry.h, строка 27 · prototype

```
bool UE::Dataflow::FAnyTypesRegistry::IsAnyTypeStatic(FName Type)
```

[Разбор связанной реализации](symbols-1271.md#sym-1270186)

<a id="sym-1271161"></a>

## UE::Dataflow::FAnyTypesRegistry::GetInstance

Source/Runtime/Dataflow/Core/Public/Dataflow/DataflowAnyTypeRegistry.h, строка 28 · prototype

```
FAnyTypesRegistry & UE::Dataflow::FAnyTypesRegistry::GetInstance()
```

[Разбор связанной реализации](symbols-1271.md#sym-1270187)

<a id="sym-1271162"></a>

## UE::Dataflow::FAnyTypesRegistry::FAnyTypesRegistry

Source/Runtime/Dataflow/Core/Public/Dataflow/DataflowAnyTypeRegistry.h, строка 47 · function

```
UE::Dataflow::FAnyTypesRegistry::FAnyTypesRegistry()
```

AST · строки 47–47

```
47 Пустое тело функции.
```

<a id="sym-1271163"></a>

## UE::Dataflow::FAnyTypesRegistry::RegisterType

Source/Runtime/Dataflow/Core/Public/Dataflow/DataflowAnyTypeRegistry.h, строка 50 · function

```
void UE::Dataflow::FAnyTypesRegistry::RegisterType(FName TypeName)
```

AST · строки 50–58

```
52 Объявляет — FTypeInfo TypeInfo { .SupportTypeFunction = &T::FPolicyType::SupportsTypeStatic, .StorageType = FName(TDataflowPolicyTypeName<typename T::FStorageType>::GetName()), };
57 Вызывает TypeInfosByName.Emplace(TypeName, TypeInfo)
```

<a id="sym-1271164"></a>

## UE::Dataflow::FAnyTypesRegistry::RegisterAutoConvertNodeType

Source/Runtime/Dataflow/Core/Public/Dataflow/DataflowAnyTypeRegistry.h, строка 60 · prototype

```
void UE::Dataflow::FAnyTypesRegistry::RegisterAutoConvertNodeType(FName FromType,FName ToType,FName AutoConvertNode,FTypeFilterFunction TypeFilterFunction)
```

[Разбор связанной реализации](symbols-1271.md#sym-1270190)

<a id="sym-1271165"></a>

## UE::Dataflow::FAnyTypesRegistry::AreTypesCompatible

Source/Runtime/Dataflow/Core/Public/Dataflow/DataflowAnyTypeRegistry.h, строка 62 · prototype

```
bool UE::Dataflow::FAnyTypesRegistry::AreTypesCompatible(FName TypeA,FName TypeB) const
```

[Разбор связанной реализации](symbols-1271.md#sym-1270188)

<a id="sym-1271166"></a>

## UE::Dataflow::FAnyTypesRegistry::GetStorageType

Source/Runtime/Dataflow/Core/Public/Dataflow/DataflowAnyTypeRegistry.h, строка 63 · prototype

```
FName UE::Dataflow::FAnyTypesRegistry::GetStorageType(FName Type) const
```

[Разбор связанной реализации](symbols-1271.md#sym-1270189)

<a id="sym-1271167"></a>

## UE::Dataflow::FAnyTypesRegistry::GetAutoConvertNodeType

Source/Runtime/Dataflow/Core/Public/Dataflow/DataflowAnyTypeRegistry.h, строка 64 · prototype

```
FName UE::Dataflow::FAnyTypesRegistry::GetAutoConvertNodeType(FName FromType,FName ToType) const
```

[Разбор связанной реализации](symbols-1271.md#sym-1270191)

<a id="sym-1271168"></a>

## UE::Dataflow::FAnyTypesRegistry::IsAnyType

Source/Runtime/Dataflow/Core/Public/Dataflow/DataflowAnyTypeRegistry.h, строка 65 · prototype

```
bool UE::Dataflow::FAnyTypesRegistry::IsAnyType(FName Type) const
```

[Разбор связанной реализации](symbols-1271.md#sym-1270192)

<a id="sym-1271169"></a>

## UE::Dataflow::FCategoryRegistry::Get

Source/Runtime/Dataflow/Core/Public/Dataflow/DataflowCategoryRegistry.h, строка 16 · prototype

```
FCategoryRegistry & UE::Dataflow::FCategoryRegistry::Get()
```

[Разбор связанной реализации](symbols-1271.md#sym-1270193)

<a id="sym-1271170"></a>

## UE::Dataflow::FCategoryRegistry::TearDown

Source/Runtime/Dataflow/Core/Public/Dataflow/DataflowCategoryRegistry.h, строка 17 · prototype

```
void UE::Dataflow::FCategoryRegistry::TearDown()
```

[Разбор связанной реализации](symbols-1271.md#sym-1270194)

<a id="sym-1271171"></a>

## UE::Dataflow::FCategoryRegistry::RegisterCategoryForAssetType

Source/Runtime/Dataflow/Core/Public/Dataflow/DataflowCategoryRegistry.h, строка 23 · prototype

```
void UE::Dataflow::FCategoryRegistry::RegisterCategoryForAssetType(const FCategoryName Category,const FAssetType AssetType)
```

[Разбор связанной реализации](symbols-1271.md#sym-1270195)

Комментарий исходника

```
register a category name for a specific type of asset
```

<a id="sym-1271172"></a>

## UE::Dataflow::FCategoryRegistry::IsCategoryForAssetType

Source/Runtime/Dataflow/Core/Public/Dataflow/DataflowCategoryRegistry.h, строка 24 · prototype

```
bool UE::Dataflow::FCategoryRegistry::IsCategoryForAssetType(const FCategoryName Category,const FAssetType AssetType) const
```

[Разбор связанной реализации](symbols-1271.md#sym-1270196)

<a id="sym-1271173"></a>

## UE::Dataflow::FCompiledGraph::FCompiledGraph

Source/Runtime/Dataflow/Core/Public/Dataflow/DataflowCompiledGraph.h, строка 30 · prototype

```
UE::Dataflow::FCompiledGraph::FCompiledGraph(TSharedRef<const FGraph> InSourceGraph)
```

[Разбор связанной реализации](symbols-1271.md#sym-1270197)

<a id="sym-1271174"></a>

## UE::Dataflow::FCompiledGraph::StartTask

Source/Runtime/Dataflow/Core/Public/Dataflow/DataflowCompiledGraph.h, строка 32 · prototype

```
int32 UE::Dataflow::FCompiledGraph::StartTask()
```

[Разбор связанной реализации](symbols-1271.md#sym-1270199)

<a id="sym-1271175"></a>

## UE::Dataflow::FCompiledGraph::AddNode

Source/Runtime/Dataflow/Core/Public/Dataflow/DataflowCompiledGraph.h, строка 41 · prototype

```
void UE::Dataflow::FCompiledGraph::AddNode(FGuid NodeId,TConstArrayView<FGuid> UpstreamNodeIds={},bool bIsTerminal=false)
```

[Разбор связанной реализации](symbols-1271.md#sym-1270200)

Комментарий исходника

```
Add a node to the current task.
UpstreamNodeIds : nodes whose outputs feed this node's inputs. Must already have been
                 added to the compiled graph (topological order is preserved by the compiler).
bIsTerminal    : true if Node->IsTerminal() — cached here so evaluators can enumerate
                 terminals without walking the source FGraph.
```

<a id="sym-1271176"></a>

## UE::Dataflow::FCompiledGraph::AddDependency

Source/Runtime/Dataflow/Core/Public/Dataflow/DataflowCompiledGraph.h, строка 43 · prototype

```
void UE::Dataflow::FCompiledGraph::AddDependency(int32 TaskId)
```

[Разбор связанной реализации](symbols-1271.md#sym-1270201)

<a id="sym-1271177"></a>

## UE::Dataflow::FCompiledGraph::EndTask

Source/Runtime/Dataflow/Core/Public/Dataflow/DataflowCompiledGraph.h, строка 44 · prototype

```
void UE::Dataflow::FCompiledGraph::EndTask()
```

[Разбор связанной реализации](symbols-1271.md#sym-1270202)

<a id="sym-1271178"></a>

## UE::Dataflow::FCompiledGraph::GetNumNodes

Source/Runtime/Dataflow/Core/Public/Dataflow/DataflowCompiledGraph.h, строка 46 · prototype

```
int32 UE::Dataflow::FCompiledGraph::GetNumNodes() const
```

[Разбор связанной реализации](symbols-1271.md#sym-1270203)

<a id="sym-1271179"></a>

## UE::Dataflow::FCompiledGraph::GetNextNodeId

Source/Runtime/Dataflow/Core/Public/Dataflow/DataflowCompiledGraph.h, строка 47 · prototype

```
FGuid UE::Dataflow::FCompiledGraph::GetNextNodeId(int32 NodeIndex) const
```

[Разбор связанной реализации](symbols-1271.md#sym-1270204)

<a id="sym-1271180"></a>

## UE::Dataflow::FCompiledGraph::GetNodeId

Source/Runtime/Dataflow/Core/Public/Dataflow/DataflowCompiledGraph.h, строка 50 · prototype

```
FGuid UE::Dataflow::FCompiledGraph::GetNodeId(int32 NodeIndex) const
```

[Разбор связанной реализации](symbols-1271.md#sym-1270206)

Комментарий исходника

```
O(1) lookup of a node's id by its index in the compiled graph. Returns invalid FGuid for out-of-range.
```

<a id="sym-1271181"></a>

## UE::Dataflow::FCompiledGraph::FindNodeIndex

Source/Runtime/Dataflow/Core/Public/Dataflow/DataflowCompiledGraph.h, строка 56 · prototype

```
int32 UE::Dataflow::FCompiledGraph::FindNodeIndex(const FGuid & NodeId) const
```

[Разбор связанной реализации](symbols-1271.md#sym-1270205)

Комментарий исходника

```
O(1) lookup of a node's index in the compiled graph by its FGuid.
Returns INDEX_NONE if the node is not part of this compiled graph.
```

<a id="sym-1271182"></a>

## UE::Dataflow::FCompiledGraph::GetUpstreamNodeIndices

Source/Runtime/Dataflow/Core/Public/Dataflow/DataflowCompiledGraph.h, строка 59 · prototype

```
TConstArrayView<int32> UE::Dataflow::FCompiledGraph::GetUpstreamNodeIndices(int32 NodeIndex) const
```

[Разбор связанной реализации](symbols-1271.md#sym-1270207)

Комментарий исходника

```
Indices (into Nodes) of nodes whose outputs feed the given node. Empty for source nodes.
```

<a id="sym-1271183"></a>

## UE::Dataflow::FCompiledGraph::GetTerminalNodeIndices

Source/Runtime/Dataflow/Core/Public/Dataflow/DataflowCompiledGraph.h, строка 62 · prototype

```
TConstArrayView<int32> UE::Dataflow::FCompiledGraph::GetTerminalNodeIndices() const
```

[Разбор связанной реализации](symbols-1271.md#sym-1270208)

Комментарий исходника

```
Indices of all terminal nodes (nodes with IsTerminal() == true) in the compiled graph.
```

<a id="sym-1271184"></a>

## UE::Dataflow::FCompiledGraph::GetNumTasks

Source/Runtime/Dataflow/Core/Public/Dataflow/DataflowCompiledGraph.h, строка 64 · prototype

```
int32 UE::Dataflow::FCompiledGraph::GetNumTasks() const
```

[Разбор связанной реализации](symbols-1271.md#sym-1270209)

<a id="sym-1271185"></a>

## UE::Dataflow::FCompiledGraph::GetTasksNodesAndDependencies

Source/Runtime/Dataflow/Core/Public/Dataflow/DataflowCompiledGraph.h, строка 65 · prototype

```
void UE::Dataflow::FCompiledGraph::GetTasksNodesAndDependencies(int32 TaskId,TArray<FGuid> & OutNodeIds,TArray<int32> & OutParentTaskIds) const
```

[Разбор связанной реализации](symbols-1271.md#sym-1270210)

<a id="sym-1271186"></a>

## UE::Dataflow::FCompiledGraph::GetSourceGraph

Source/Runtime/Dataflow/Core/Public/Dataflow/DataflowCompiledGraph.h, строка 67 · prototype

```
TSharedRef<const FGraph> UE::Dataflow::FCompiledGraph::GetSourceGraph() const
```

[Разбор связанной реализации](symbols-1271.md#sym-1270198)

<a id="sym-1271187"></a>

## UE::Dataflow::GraphConnectionTypeName

Source/Runtime/Dataflow/Core/Public/Dataflow/DataflowConnection.h, строка 24 · prototype

```
FName UE::Dataflow::GraphConnectionTypeName()
```

Реализация для этой записи пока не установлена.

<a id="sym-1271188"></a>

## UE::Dataflow::DeepCopy

Source/Runtime/Dataflow/Core/Public/Dataflow/DataflowConnection.h, строка 25 · prototype

```
T UE::Dataflow::DeepCopy(const T &)
```

Реализация для этой записи пока не установлена.

<a id="sym-1271189"></a>

## UE::Dataflow::FPin::operator ==

Source/Runtime/Dataflow/Core/Public/Dataflow/DataflowConnection.h, строка 39 · function

```
bool UE::Dataflow::FPin::operator ==(const FPin & Other) const
```

AST · строки 39–42

```
41 Возвращает Direction == Other.Direction && Type == Other.Type && Name == Other.Name && bHidden == Other.bHidden
```

<a id="sym-1271190"></a>

## UE::Dataflow::FConnectionParameters::FConnectionParameters

Source/Runtime/Dataflow/Core/Public/Dataflow/DataflowConnection.h, строка 49 · function

```
UE::Dataflow::FConnectionParameters::FConnectionParameters(FName InType=FName (),FName InName=FName (),FDataflowNode * InOwner=nullptr,const FProperty * InProperty=nullptr,uint32 InOffset=INDEX_NONE,FGuid InGuid=FGuid::NewGuid ())
```

AST · строки 49–56

```
50 Инициализирует — : Type(InType) , Name(InName) , Owner(InOwner) , Property(InProperty) , Offset(InOffset) , Guid(InGuid)
56 Пустое тело функции.
```

<a id="sym-1271191"></a>

## UE::Dataflow::FConnectionReference::FConnectionReference

Source/Runtime/Dataflow/Core/Public/Dataflow/DataflowConnection.h, строка 75 · function

```
UE::Dataflow::FConnectionReference::FConnectionReference(const void * InReference,int32 InIndex=INDEX_NONE,const void * InContainerReference=nullptr)
```

AST · строки 75–79

```
76 Инициализирует — : Reference(InReference) , Index(InIndex) , ContainerReference(InContainerReference)
79 Пустое тело функции.
```

<a id="sym-1271192"></a>

## UE::Dataflow::TConnectionReference::TConnectionReference

Source/Runtime/Dataflow/Core/Public/Dataflow/DataflowConnection.h, строка 85 · function

```
UE::Dataflow::TConnectionReference::TConnectionReference(const T * InReference,int32 InIndex=INDEX_NONE,const void * InContainerReference=nullptr)
```

AST · строки 85–87

```
86 Инициализирует — : FConnectionReference(InReference, InIndex, InContainerReference)
87 Пустое тело функции.
```

<a id="sym-1271193"></a>

## UE::Dataflow::FConnectionKey::FConnectionKey

Source/Runtime/Dataflow/Core/Public/Dataflow/DataflowConnection.h, строка 93 · prototype

```
UE::Dataflow::FConnectionKey::FConnectionKey()
```

Явное объявление · строки 93–93

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-1271194"></a>

## UE::Dataflow::FConnectionKey::operator ==

Source/Runtime/Dataflow/Core/Public/Dataflow/DataflowConnection.h, строка 95 · function

```
bool UE::Dataflow::FConnectionKey::operator ==(const FConnectionKey & Other) const
```

AST · строки 95–98

```
97 Возвращает Offset == Other.Offset && ContainerIndex == Other.ContainerIndex && ContainerElementOffset == Other.ContainerElementOffset
```

<a id="sym-1271195"></a>

## UE::Dataflow::GetTypeHash

Source/Runtime/Dataflow/Core/Public/Dataflow/DataflowConnection.h, строка 100 · function

```
uint32 UE::Dataflow::GetTypeHash(const FConnectionKey & Key)
```

AST · строки 100–103

```
102 Возвращает HashCombineFast(HashCombineFast(GetTypeHash(Key.Offset), GetTypeHash(Key.ContainerIndex)), GetTypeHash(Key.ContainerElementOffset))
```

<a id="sym-1271196"></a>

## UE::Dataflow::FConnectionKey::FConnectionKey

Source/Runtime/Dataflow/Core/Public/Dataflow/DataflowConnection.h, строка 112 · function

```
UE::Dataflow::FConnectionKey::FConnectionKey(uint32 InOffset,int32 InContainerIndex,uint32 InContainerElementOffset)
```

AST · строки 112–116

```
113 Инициализирует — : Offset(InOffset) , ContainerIndex(InContainerIndex) , ContainerElementOffset(InContainerElementOffset)
116 Пустое тело функции.
```

<a id="sym-1271197"></a>

## FDataflowConnection::SetTypeInternal

Source/Runtime/Dataflow/Core/Public/Dataflow/DataflowConnection.h, строка 163 · prototype

```
void FDataflowConnection::SetTypeInternal(FName NewType)
```

[Разбор связанной реализации](symbols-1271.md#sym-1270219)

<a id="sym-1271198"></a>

## FDataflowConnection::IsOwningNodeEnabled

Source/Runtime/Dataflow/Core/Public/Dataflow/DataflowConnection.h, строка 165 · prototype

```
bool FDataflowConnection::IsOwningNodeEnabled() const
```

[Разбор связанной реализации](symbols-1271.md#sym-1270214)

<a id="sym-1271199"></a>

## FDataflowConnection::SetAsAnyType

Source/Runtime/Dataflow/Core/Public/Dataflow/DataflowConnection.h, строка 168 · prototype

```
void FDataflowConnection::SetAsAnyType(bool bAnyType,const FName & ConcreteType)
```

[Разбор связанной реализации](symbols-1271.md#sym-1270220)

Комментарий исходника

```
this should only be used for serialization
```

<a id="sym-1271200"></a>

## FDataflowConnection::ForceSimpleType

Source/Runtime/Dataflow/Core/Public/Dataflow/DataflowConnection.h, строка 171 · prototype

```
void FDataflowConnection::ForceSimpleType(FName InType)
```

[Разбор связанной реализации](symbols-1271.md#sym-1270232)

Комментарий исходника

```
this should only be used for serialization - for support of old simple TArray types
```

<a id="sym-1271201"></a>

## FDataflowConnection::FixAndPropagateType

Source/Runtime/Dataflow/Core/Public/Dataflow/DataflowConnection.h, строка 172 · prototype

```
void FDataflowConnection::FixAndPropagateType()
```

[Разбор связанной реализации](symbols-1271.md#sym-1270233)

<a id="sym-1271202"></a>

## FDataflowConnection::FixAndPropagateType

Source/Runtime/Dataflow/Core/Public/Dataflow/DataflowConnection.h, строка 173 · function

```
void FDataflowConnection::FixAndPropagateType(FName InType)
```

Передаёт управление ensure с аргументами false. Сам вызов записан как отдельная инструкция.

AST · строки 173–173

```
173 Вызывает ensure(false)
```

<a id="sym-1271203"></a>

## FDataflowConnection::IsExtendedType

Source/Runtime/Dataflow/Core/Public/Dataflow/DataflowConnection.h, строка 179 · prototype

```
bool FDataflowConnection::IsExtendedType(FName InType) const
```

[Разбор связанной реализации](symbols-1271.md#sym-1270225)

Комментарий исходника

```
returns true is the parameter type is an extension of the current type 
TArray<int> from TArray for example
```

<a id="sym-1271204"></a>

## FDataflowConnection::ResetToOriginalType

Source/Runtime/Dataflow/Core/Public/Dataflow/DataflowConnection.h, строка 187 · prototype

```
bool FDataflowConnection::ResetToOriginalType()
```

[Разбор связанной реализации](symbols-1271.md#sym-1270227)

Комментарий исходника

```
reset the output to its original type 
no-op for non enytypes types
Anytypes connection will fail if it is already connected or has connected type dependencies
@return true if the change was made
```

<a id="sym-1271205"></a>

## FDataflowConnection::Rename

Source/Runtime/Dataflow/Core/Public/Dataflow/DataflowConnection.h, строка 190 · prototype

```
void FDataflowConnection::Rename(FName NewName)
```

[Разбор связанной реализации](symbols-1271.md#sym-1270228)

Комментарий исходника

```
Rename the connection
```

<a id="sym-1271206"></a>

## FDataflowConnection::ForceTypeDependencyGroup

Source/Runtime/Dataflow/Core/Public/Dataflow/DataflowConnection.h, строка 192 · prototype

```
void FDataflowConnection::ForceTypeDependencyGroup(FName InTypeDependencyGroup)
```

[Разбор связанной реализации](symbols-1271.md#sym-1270223)

<a id="sym-1271207"></a>

## FDataflowConnection::FDataflowConnection

Source/Runtime/Dataflow/Core/Public/Dataflow/DataflowConnection.h, строка 195 · function

```
FDataflowConnection::FDataflowConnection()
```

AST · строки 195–195

```
195 Пустое тело функции.
```

<a id="sym-1271208"></a>

## FDataflowConnection::FDataflowConnection

Source/Runtime/Dataflow/Core/Public/Dataflow/DataflowConnection.h, строка 196 · prototype

```
FDataflowConnection::FDataflowConnection(UE::Dataflow::FPin::EDirection Direction,const UE::Dataflow::FConnectionParameters & Params)
```

[Разбор связанной реализации](symbols-1271.md#sym-1270211)

<a id="sym-1271209"></a>

## FDataflowConnection::~FDataflowConnection

Source/Runtime/Dataflow/Core/Public/Dataflow/DataflowConnection.h, строка 197 · prototype

```
FDataflowConnection::~FDataflowConnection()
```

Явное объявление · строки 197–197

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-1271210"></a>

## FDataflowConnection::GetOwningNode

Source/Runtime/Dataflow/Core/Public/Dataflow/DataflowConnection.h, строка 199 · function

```
FDataflowNode * FDataflowConnection::GetOwningNode()
```

AST · строки 199–199

```
199 Возвращает OwningNode
```

<a id="sym-1271211"></a>

## FDataflowConnection::GetOwningNode

Source/Runtime/Dataflow/Core/Public/Dataflow/DataflowConnection.h, строка 200 · function

```
const FDataflowNode * FDataflowConnection::GetOwningNode() const
```

AST · строки 200–200

```
200 Возвращает OwningNode
```

<a id="sym-1271212"></a>

## FDataflowConnection::GetOwningNodeGuid

Source/Runtime/Dataflow/Core/Public/Dataflow/DataflowConnection.h, строка 202 · prototype

```
FGuid FDataflowConnection::GetOwningNodeGuid() const
```

[Разбор связанной реализации](symbols-1271.md#sym-1270215)

<a id="sym-1271213"></a>

## FDataflowConnection::GetOwningNodeValueHash

Source/Runtime/Dataflow/Core/Public/Dataflow/DataflowConnection.h, строка 203 · prototype

```
uint32 FDataflowConnection::GetOwningNodeValueHash() const
```

[Разбор связанной реализации](symbols-1271.md#sym-1270217)

<a id="sym-1271214"></a>

## FDataflowConnection::GetOwningNodeTimestamp

Source/Runtime/Dataflow/Core/Public/Dataflow/DataflowConnection.h, строка 204 · prototype

```
UE::Dataflow::FTimestamp FDataflowConnection::GetOwningNodeTimestamp() const
```

[Разбор связанной реализации](symbols-1271.md#sym-1270216)

<a id="sym-1271215"></a>

## FDataflowConnection::GetProperty

Source/Runtime/Dataflow/Core/Public/Dataflow/DataflowConnection.h, строка 206 · function

```
const FProperty * FDataflowConnection::GetProperty() const
```

AST · строки 206–206

```
206 Возвращает Property
```

<a id="sym-1271216"></a>

## FDataflowConnection::GetPropertyTooltip

Source/Runtime/Dataflow/Core/Public/Dataflow/DataflowConnection.h, строка 208 · prototype

```
FString FDataflowConnection::GetPropertyTooltip() const
```

[Разбор связанной реализации](symbols-1271.md#sym-1270234)

<a id="sym-1271217"></a>

## FDataflowConnection::GetPropertyTypeNameTooltip

Source/Runtime/Dataflow/Core/Public/Dataflow/DataflowConnection.h, строка 209 · prototype

```
FString FDataflowConnection::GetPropertyTypeNameTooltip() const
```

[Разбор связанной реализации](symbols-1271.md#sym-1270235)

<a id="sym-1271218"></a>

## FDataflowConnection::GetDirection

Source/Runtime/Dataflow/Core/Public/Dataflow/DataflowConnection.h, строка 211 · function

```
UE::Dataflow::FPin::EDirection FDataflowConnection::GetDirection() const
```

AST · строки 211–211

```
211 Возвращает Direction
```

<a id="sym-1271219"></a>

## FDataflowConnection::GetOffset

Source/Runtime/Dataflow/Core/Public/Dataflow/DataflowConnection.h, строка 212 · function

```
uint32 FDataflowConnection::GetOffset() const
```

AST · строки 212–212

```
212 Возвращает Offset
```

<a id="sym-1271220"></a>

## FDataflowConnection::GetContainerIndex

Source/Runtime/Dataflow/Core/Public/Dataflow/DataflowConnection.h, строка 213 · function

```
int32 FDataflowConnection::GetContainerIndex() const
```

AST · строки 213–213

```
213 Возвращает INDEX_NONE
```

<a id="sym-1271221"></a>

## FDataflowConnection::GetContainerElementOffset

Source/Runtime/Dataflow/Core/Public/Dataflow/DataflowConnection.h, строка 214 · function

```
uint32 FDataflowConnection::GetContainerElementOffset() const
```

AST · строки 214–214

```
214 Возвращает INDEX_NONE
```

<a id="sym-1271222"></a>

## FDataflowConnection::GetConnectionKey

Source/Runtime/Dataflow/Core/Public/Dataflow/DataflowConnection.h, строка 215 · function

```
UE::Dataflow::FConnectionKey FDataflowConnection::GetConnectionKey() const
```

AST · строки 215–218

```
217 Возвращает UE::Dataflow::FConnectionKey(GetOffset(), GetContainerIndex(), GetContainerElementOffset())
```

<a id="sym-1271223"></a>

## FDataflowConnection::SetConcreteType

Source/Runtime/Dataflow/Core/Public/Dataflow/DataflowConnection.h, строка 230 · prototype

```
bool FDataflowConnection::SetConcreteType(FName InType)
```

[Разбор связанной реализации](symbols-1271.md#sym-1270230)

Комментарий исходника

```
Set the concrete type of an anytype connection
Changing the type may fail or assert if :
- the connection is connected to another one, 
- the type is incompatible with the original type 
- the type has any type dependencies connected
- the type is locked ( see LockType() )
(see IsSafeToTryChangingType)
@return true if the type was effectivelly changed
```

<a id="sym-1271224"></a>

## FDataflowConnection::LockType

Source/Runtime/Dataflow/Core/Public/Dataflow/DataflowConnection.h, строка 232 · function

```
void FDataflowConnection::LockType()
```

Выполняет присваивание bLockType из true. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 232–232

```
232 Записывает в bLockType значение true
```

<a id="sym-1271225"></a>

## FDataflowConnection::UnlockType

Source/Runtime/Dataflow/Core/Public/Dataflow/DataflowConnection.h, строка 233 · function

```
void FDataflowConnection::UnlockType()
```

Выполняет присваивание bLockType из false. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 233–233

```
233 Записывает в bLockType значение false
```

<a id="sym-1271226"></a>

## FDataflowConnection::IsTypeLocked

Source/Runtime/Dataflow/Core/Public/Dataflow/DataflowConnection.h, строка 234 · function

```
bool FDataflowConnection::IsTypeLocked() const
```

AST · строки 234–234

```
234 Возвращает bLockType
```

<a id="sym-1271227"></a>

## FDataflowConnection::GetType

Source/Runtime/Dataflow/Core/Public/Dataflow/DataflowConnection.h, строка 236 · function

```
FName FDataflowConnection::GetType() const
```

AST · строки 236–236

```
236 Возвращает Type
```

<a id="sym-1271228"></a>

## FDataflowConnection::GetOriginalType

Source/Runtime/Dataflow/Core/Public/Dataflow/DataflowConnection.h, строка 237 · function

```
FName FDataflowConnection::GetOriginalType() const
```

AST · строки 237–237

```
237 Возвращает OriginalType
```

<a id="sym-1271229"></a>

## FDataflowConnection::IsType

Source/Runtime/Dataflow/Core/Public/Dataflow/DataflowConnection.h, строка 240 · function

```
bool FDataflowConnection::IsType() const
```

AST · строки 240–243

```
242 Возвращает Type == UE::Dataflow::GetTypeName<T>()
```

<a id="sym-1271230"></a>

## FDataflowConnection::GetGuid

Source/Runtime/Dataflow/Core/Public/Dataflow/DataflowConnection.h, строка 245 · function

```
FGuid FDataflowConnection::GetGuid() const
```

AST · строки 245–245

```
245 Возвращает Guid
```

<a id="sym-1271231"></a>

## FDataflowConnection::SetGuid

Source/Runtime/Dataflow/Core/Public/Dataflow/DataflowConnection.h, строка 246 · function

```
void FDataflowConnection::SetGuid(FGuid InGuid)
```

Выполняет присваивание Guid из InGuid. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 246–246

```
246 Записывает в Guid значение InGuid
```

<a id="sym-1271232"></a>

## FDataflowConnection::GetName

Source/Runtime/Dataflow/Core/Public/Dataflow/DataflowConnection.h, строка 248 · function

```
FName FDataflowConnection::GetName() const
```

AST · строки 248–248

```
248 Возвращает Name
```

<a id="sym-1271233"></a>

## FDataflowConnection::SetName

Source/Runtime/Dataflow/Core/Public/Dataflow/DataflowConnection.h, строка 249 · function

```
void FDataflowConnection::SetName(FName InName)
```

Выполняет присваивание Name из InName. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 249–249

```
249 Записывает в Name значение InName
```

<a id="sym-1271234"></a>

## FDataflowConnection::RealAddress

Source/Runtime/Dataflow/Core/Public/Dataflow/DataflowConnection.h, строка 251 · function

```
void * FDataflowConnection::RealAddress() const
```

AST · строки 251–251

```
251 Вызывает ensure(OwningNode)
251 Возвращает (void*)((size_t)OwningNode + (size_t)GetOffset())
```

<a id="sym-1271235"></a>

## FDataflowConnection::CacheKey

Source/Runtime/Dataflow/Core/Public/Dataflow/DataflowConnection.h, строка 252 · function

```
UE::Dataflow::FContextCacheKey FDataflowConnection::CacheKey() const
```

Возвращает результат GetTypeHash с аргументами Guid. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 252–252

```
252 Возвращает GetTypeHash(Guid)
```

<a id="sym-1271236"></a>

## FDataflowConnection::IsSafeToTryChangingType

Source/Runtime/Dataflow/Core/Public/Dataflow/DataflowConnection.h, строка 260 · prototype

```
bool FDataflowConnection::IsSafeToTryChangingType() const
```

[Разбор связанной реализации](symbols-1271.md#sym-1270226)

Комментарий исходника

```
check is this connection can chage type 
case where it cannot are : 
it is already connected
it has copnnected type dependencies
```

<a id="sym-1271237"></a>

## FDataflowConnection::IsConnected

Source/Runtime/Dataflow/Core/Public/Dataflow/DataflowConnection.h, строка 262 · function

```
bool FDataflowConnection::IsConnected() const
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 262–262

```
262 Возвращает false
```

<a id="sym-1271238"></a>

## FDataflowConnection::AddConnection

Source/Runtime/Dataflow/Core/Public/Dataflow/DataflowConnection.h, строка 263 · function

```
bool FDataflowConnection::AddConnection(FDataflowConnection * In)
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 263–263

```
263 Возвращает false
```

<a id="sym-1271239"></a>

## FDataflowConnection::RemoveConnection

Source/Runtime/Dataflow/Core/Public/Dataflow/DataflowConnection.h, строка 264 · function

```
bool FDataflowConnection::RemoveConnection(FDataflowConnection * In)
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 264–264

```
264 Возвращает false
```

<a id="sym-1271240"></a>

## FDataflowConnection::GetConnections

Source/Runtime/Dataflow/Core/Public/Dataflow/DataflowConnection.h, строка 265 · function

```
void FDataflowConnection::GetConnections(TArray<FDataflowConnection * > & OutConnections) const
```

Границы Ctags · строки 265–265

```
265 Пустое тело функции.
```

<a id="sym-1271241"></a>

## FDataflowConnection::IsAnyType

Source/Runtime/Dataflow/Core/Public/Dataflow/DataflowConnection.h, строка 267 · function

```
bool FDataflowConnection::IsAnyType() const
```

AST · строки 267–267

```
267 Возвращает bIsAnyType
```

<a id="sym-1271242"></a>

## FDataflowConnection::IsAnyType

Source/Runtime/Dataflow/Core/Public/Dataflow/DataflowConnection.h, строка 268 · prototype

```
bool FDataflowConnection::IsAnyType(const FName & InType)
```

[Разбор связанной реализации](symbols-1271.md#sym-1270218)

<a id="sym-1271243"></a>

## FDataflowConnection::HasConcreteType

Source/Runtime/Dataflow/Core/Public/Dataflow/DataflowConnection.h, строка 269 · function

```
bool FDataflowConnection::HasConcreteType() const
```

AST · строки 269–269

```
269 Возвращает bHasConcreteType
```

<a id="sym-1271244"></a>

## FDataflowConnection::SetTypePolicy

Source/Runtime/Dataflow/Core/Public/Dataflow/DataflowConnection.h, строка 270 · prototype

```
void FDataflowConnection::SetTypePolicy(IDataflowTypePolicy * InTypePolicy)
```

[Разбор связанной реализации](symbols-1271.md#sym-1270231)

<a id="sym-1271245"></a>

## FDataflowConnection::SupportsType

Source/Runtime/Dataflow/Core/Public/Dataflow/DataflowConnection.h, строка 271 · prototype

```
bool FDataflowConnection::SupportsType(FName InType) const
```

[Разбор связанной реализации](symbols-1271.md#sym-1270221)

<a id="sym-1271246"></a>

## FDataflowConnection::GetSupportedTypes

Source/Runtime/Dataflow/Core/Public/Dataflow/DataflowConnection.h, строка 277 · prototype

```
void FDataflowConnection::GetSupportedTypes(TArray<FName> & OutSupportedTypes) const
```

[Разбор связанной реализации](symbols-1271.md#sym-1270222)

Комментарий исходника

```
return the short list of supported types
if the type of the connection is a broad anytype and that the list of supported type is not finite, then nothing is returned
```

<a id="sym-1271247"></a>

## FDataflowConnection::SetTypeDependencyGroup

Source/Runtime/Dataflow/Core/Public/Dataflow/DataflowConnection.h, строка 280 · prototype

```
FDataflowConnection & FDataflowConnection::SetTypeDependencyGroup(FName DependencyGroupName)
```

[Разбор связанной реализации](symbols-1271.md#sym-1270224)

<a id="sym-1271248"></a>

## FDataflowConnection::GetTypeDependencyGroup

Source/Runtime/Dataflow/Core/Public/Dataflow/DataflowConnection.h, строка 281 · function

```
FName FDataflowConnection::GetTypeDependencyGroup() const
```

AST · строки 281–281

```
281 Возвращает TypeDependencyGroup
```

<a id="sym-1271249"></a>

## FDataflowConnection::IsAnytypeDependencyConnected

Source/Runtime/Dataflow/Core/Public/Dataflow/DataflowConnection.h, строка 283 · prototype

```
bool FDataflowConnection::IsAnytypeDependencyConnected() const
```

[Разбор связанной реализации](symbols-1271.md#sym-1270229)

<a id="sym-1271250"></a>

## FDataflowConnection::IsA

Source/Runtime/Dataflow/Core/Public/Dataflow/DataflowConnection.h, строка 286 · function

```
bool FDataflowConnection::IsA(const T * InVar) const
```

AST · строки 286–289

```
288 Возвращает (size_t)RealAddress() == (size_t)InVar
```

<a id="sym-1271251"></a>

## FDataflowConnection::Invalidate

Source/Runtime/Dataflow/Core/Public/Dataflow/DataflowConnection.h, строка 291 · function

```
void FDataflowConnection::Invalidate(const UE::Dataflow::FTimestamp & ModifiedTimestamp=UE::Dataflow::FTimestamp::Current ())
```

Границы Ctags · строки 291–291

```
291 Пустое тело функции.
```

<a id="sym-1271252"></a>

## FDataflowConnection::GetCanHidePin

Source/Runtime/Dataflow/Core/Public/Dataflow/DataflowConnection.h, строка 293 · function

```
bool FDataflowConnection::GetCanHidePin() const
```

AST · строки 293–293

```
293 Возвращает bCanHidePin
```

<a id="sym-1271253"></a>

## FDataflowConnection::GetPinIsHidden

Source/Runtime/Dataflow/Core/Public/Dataflow/DataflowConnection.h, строка 294 · function

```
bool FDataflowConnection::GetPinIsHidden() const
```

AST · строки 294–294

```
294 Возвращает bCanHidePin && bPinIsHidden
```

<a id="sym-1271254"></a>

## FDataflowConnection::SetCanHidePin

Source/Runtime/Dataflow/Core/Public/Dataflow/DataflowConnection.h, строка 295 · function

```
FDataflowConnection & FDataflowConnection::SetCanHidePin(bool bInCanHidePin)
```

Границы Ctags · строки 295–299

```
297 Записывает в bCanHidePin значение bInCanHidePin
298 Возвращает *this
```

<a id="sym-1271255"></a>

## FDataflowConnection::SetPinIsHidden

Source/Runtime/Dataflow/Core/Public/Dataflow/DataflowConnection.h, строка 300 · function

```
FDataflowConnection & FDataflowConnection::SetPinIsHidden(bool bInPinIsHidden)
```

Границы Ctags · строки 300–304

```
302 Записывает в bPinIsHidden значение bInPinIsHidden
303 Возвращает *this
```

<a id="sym-1271256"></a>

## FDataflowConnection::GetTypeNameFromProperty

Source/Runtime/Dataflow/Core/Public/Dataflow/DataflowConnection.h, строка 311 · prototype

```
FName FDataflowConnection::GetTypeNameFromProperty(const FProperty * Property)
```

[Разбор связанной реализации](symbols-1271.md#sym-1270213)

Комментарий исходника

```
extract the type name from a FProperty 
this method make sure the resulting typename is consistent with Dataflow standard where there's no space in the name
for example FProperty returns : "TArray<TObjectPtr<UObject> >" but dataflow compatible typename is "TArray<TObjectPtr<UObject>>"
```

<a id="sym-1271257"></a>

## FDataflowConnection::InitFromType

Source/Runtime/Dataflow/Core/Public/Dataflow/DataflowConnection.h, строка 314 · prototype

```
void FDataflowConnection::InitFromType()
```

[Разбор связанной реализации](symbols-1271.md#sym-1270212)

<a id="sym-1271258"></a>

## UE::Dataflow::IContextAssetStoreInterface::AddAssetTyped

Source/Runtime/Dataflow/Core/Public/Dataflow/DataflowContextAssetStore.h, строка 22 · function

```
T * UE::Dataflow::IContextAssetStoreInterface::AddAssetTyped(const FString & AssetPath)
```

AST · строки 22–25

```
24 Возвращает Cast<T>(AddAsset(AssetPath, T::StaticClass()))
```

<a id="sym-1271259"></a>

## UE::Dataflow::IContextAssetStoreInterface::AddAsset

Source/Runtime/Dataflow/Core/Public/Dataflow/DataflowContextAssetStore.h, строка 32 · prototype

```
UObject * UE::Dataflow::IContextAssetStoreInterface::AddAsset(const FString & PersistentAssetPath,const UClass * AssetClass)
```

Явное объявление · строки 32–32

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1271260"></a>

## UE::Dataflow::IContextAssetStoreInterface::CommitAsset

Source/Runtime/Dataflow/Core/Public/Dataflow/DataflowContextAssetStore.h, строка 39 · prototype

```
UObject * UE::Dataflow::IContextAssetStoreInterface::CommitAsset(const FString & TransientAssetPath)
```

Явное объявление · строки 39–39

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1271261"></a>

## UE::Dataflow::IContextAssetStoreInterface::ClearAssets

Source/Runtime/Dataflow/Core/Public/Dataflow/DataflowContextAssetStore.h, строка 44 · prototype

```
void UE::Dataflow::IContextAssetStoreInterface::ClearAssets()
```

Явное объявление · строки 44–44

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1271262"></a>

## UE::Dataflow::FContextAssetStore::AddAsset

Source/Runtime/Dataflow/Core/Public/Dataflow/DataflowContextAssetStore.h, строка 57 · prototype

```
UObject * UE::Dataflow::FContextAssetStore::AddAsset(const FString & PersistentAssetPath,const UClass * AssetClass)
```

[Разбор связанной реализации](symbols-1271.md#sym-1270236)

Комментарий исходника

```
Create an new asset to be commited later ( when the terminal nodes are evaluated )
When commited, the asset will be duplicated to a final package matching PersistentAssetPath
@return an UObject owned by the transient package
```

<a id="sym-1271263"></a>

## UE::Dataflow::FContextAssetStore::CommitAsset

Source/Runtime/Dataflow/Core/Public/Dataflow/DataflowContextAssetStore.h, строка 64 · prototype

```
UObject * UE::Dataflow::FContextAssetStore::CommitAsset(const FString & TransientAssetPath)
```

[Разбор связанной реализации](symbols-1271.md#sym-1270237)

Комментарий исходника

```
Commit the asset matching the TransientAssetPath 
If such asset was added previously this will duplicate it and save it to a persistent package
@return the newly created persistent UObject asset
```

<a id="sym-1271264"></a>

## UE::Dataflow::FContextAssetStore::CommitAsset

Source/Runtime/Dataflow/Core/Public/Dataflow/DataflowContextAssetStore.h, строка 71 · prototype

```
UObject * UE::Dataflow::FContextAssetStore::CommitAsset(const UObject * TransientAsset)
```

[Разбор связанной реализации](symbols-1271.md#sym-1270238)

Комментарий исходника

```
Commit the asset matching the TransientAsset
If such asset was added previously this will duplicate it and save it to a package matching AssetPath
@return the newly created persistent UObject asset
```

<a id="sym-1271265"></a>

## UE::Dataflow::FContextAssetStore::ClearAssets

Source/Runtime/Dataflow/Core/Public/Dataflow/DataflowContextAssetStore.h, строка 76 · prototype

```
void UE::Dataflow::FContextAssetStore::ClearAssets()
```

[Разбор связанной реализации](symbols-1271.md#sym-1270240)

Комментарий исходника

```
Clear all assets from the store
```

<a id="sym-1271266"></a>

## UE::Dataflow::FContextAssetStore::AddReferencedObjects

Source/Runtime/Dataflow/Core/Public/Dataflow/DataflowContextAssetStore.h, строка 79 · prototype

```
void UE::Dataflow::FContextAssetStore::AddReferencedObjects(FReferenceCollector & Collector)
```

[Разбор связанной реализации](symbols-1271.md#sym-1270245)

Комментарий исходника

```
~ Begin FGCObject interface
```

<a id="sym-1271267"></a>

## UE::Dataflow::FContextAssetStore::GetReferencerName

Source/Runtime/Dataflow/Core/Public/Dataflow/DataflowContextAssetStore.h, строка 80 · function

```
FString UE::Dataflow::FContextAssetStore::GetReferencerName() const
```

Возвращает результат TEXT с аргументами "FContextAssetStore". Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 80–80

```
80 Возвращает TEXT("FContextAssetStore")
```

<a id="sym-1271268"></a>

## UE::Dataflow::FContextAssetStore::FindByTransientPath

Source/Runtime/Dataflow/Core/Public/Dataflow/DataflowContextAssetStore.h, строка 91 · prototype

```
const FAssetData * UE::Dataflow::FContextAssetStore::FindByTransientPath(const FString & TransientAssetPath) const
```

Реализация для этой записи пока не установлена.

<a id="sym-1271269"></a>

## UE::Dataflow::FContextAssetStore::FindByTransientAsset

Source/Runtime/Dataflow/Core/Public/Dataflow/DataflowContextAssetStore.h, строка 92 · prototype

```
const FAssetData * UE::Dataflow::FContextAssetStore::FindByTransientAsset(const UObject * TransientAsset) const
```

Реализация для этой записи пока не установлена.

<a id="sym-1271270"></a>

## UE::Dataflow::FContextAssetStore::CommitAsset

Source/Runtime/Dataflow/Core/Public/Dataflow/DataflowContextAssetStore.h, строка 94 · prototype

```
UObject * UE::Dataflow::FContextAssetStore::CommitAsset(const FAssetData & AssetData)
```

[Разбор связанной реализации](symbols-1271.md#sym-1270239)

<a id="sym-1271271"></a>

## UE::Dataflow::Private::GetReflectedScriptStruct

Source/Runtime/Dataflow/Core/Public/Dataflow/DataflowContextCache.h, строка 69 · function

```
UScriptStruct * UE::Dataflow::Private::GetReflectedScriptStruct()
```

AST · строки 69–85

```
71 Операция — using FStruct = typename TDecay<T>::Type;
72 Если (THasTBaseStructureGet<FStruct>::Value)
74   Возвращает TBaseStructure<FStruct>::Get()
76 Иначе
76   Если (TIsReflectedCoreVariant<FStruct>::Value)
78     Возвращает TVariantStructure<FStruct>::Get()
80   Иначе
82     Операция — static_assert(sizeof(FStruct) == 0, "T is not reflected via TBaseStructure or TVariantStructure");
83     Возвращает nullptr
```

<a id="sym-1271272"></a>

## UE::Dataflow::FTimestamp::FTimestamp

Source/Runtime/Dataflow/Core/Public/Dataflow/DataflowContextCache.h, строка 102 · function

```
UE::Dataflow::FTimestamp::FTimestamp(Type InValue)
```

AST · строки 102–102

```
102 Инициализирует — : Value(InValue)
102 Пустое тело функции.
```

<a id="sym-1271273"></a>

## UE::Dataflow::FTimestamp::operator >=

Source/Runtime/Dataflow/Core/Public/Dataflow/DataflowContextCache.h, строка 103 · function

```
bool UE::Dataflow::FTimestamp::operator >=(const FTimestamp & InTimestamp) const
```

Результат определяет оператор >= для левого операнда Value и правого операнда InTimestamp.Value.

AST · строки 103–103

```
103 Возвращает Value >= InTimestamp.Value
```

<a id="sym-1271274"></a>

## UE::Dataflow::FTimestamp::operator <

Source/Runtime/Dataflow/Core/Public/Dataflow/DataflowContextCache.h, строка 104 · function

```
bool UE::Dataflow::FTimestamp::operator <(const FTimestamp & InTimestamp) const
```

Результат определяет оператор < для левого операнда Value и правого операнда InTimestamp.Value.

AST · строки 104–104

```
104 Возвращает Value < InTimestamp.Value
```

<a id="sym-1271275"></a>

## UE::Dataflow::FTimestamp::operator ==

Source/Runtime/Dataflow/Core/Public/Dataflow/DataflowContextCache.h, строка 105 · function

```
bool UE::Dataflow::FTimestamp::operator ==(const FTimestamp & InTimestamp) const
```

Результат определяет оператор == для левого операнда Value и правого операнда InTimestamp.Value.

AST · строки 105–105

```
105 Возвращает Value == InTimestamp.Value
```

<a id="sym-1271276"></a>

## UE::Dataflow::FTimestamp::IsInvalid

Source/Runtime/Dataflow/Core/Public/Dataflow/DataflowContextCache.h, строка 106 · function

```
bool UE::Dataflow::FTimestamp::IsInvalid()
```

Результат определяет оператор == для левого операнда Value и правого операнда Invalid.

AST · строки 106–106

```
106 Возвращает Value == Invalid
```

<a id="sym-1271277"></a>

## UE::Dataflow::FTimestamp::IsInvalid

Source/Runtime/Dataflow/Core/Public/Dataflow/DataflowContextCache.h, строка 107 · function

```
bool UE::Dataflow::FTimestamp::IsInvalid() const
```

Результат определяет оператор == для левого операнда Value и правого операнда Invalid.

AST · строки 107–107

```
107 Возвращает Value == Invalid
```

<a id="sym-1271278"></a>

## UE::Dataflow::FTimestamp::Current

Source/Runtime/Dataflow/Core/Public/Dataflow/DataflowContextCache.h, строка 109 · prototype

```
Type UE::Dataflow::FTimestamp::Current()
```

Реализация для этой записи пока не установлена.

<a id="sym-1271279"></a>

## UE::Dataflow::IContextCacheStore::FindCacheElement

Source/Runtime/Dataflow/Core/Public/Dataflow/DataflowContextCache.h, строка 115 · prototype

```
const TUniquePtr<FContextCacheElementBase> * UE::Dataflow::IContextCacheStore::FindCacheElement(FContextCacheKey Key) const
```

Явное объявление · строки 115–115

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1271280"></a>

## UE::Dataflow::IContextCacheStore::HasCacheElement

Source/Runtime/Dataflow/Core/Public/Dataflow/DataflowContextCache.h, строка 116 · prototype

```
bool UE::Dataflow::IContextCacheStore::HasCacheElement(FContextCacheKey Key,FTimestamp InTimestamp=FTimestamp::Invalid) const
```

Явное объявление · строки 116–116

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1271281"></a>

## UE::Dataflow::FContextCacheElementBase::FContextCacheElementBase

Source/Runtime/Dataflow/Core/Public/Dataflow/DataflowContextCache.h, строка 135 · function

```
UE::Dataflow::FContextCacheElementBase::FContextCacheElementBase(EType CacheElementType,FGuid InNodeGuid=FGuid (),const FProperty * InProperty=nullptr,uint32 InNodeHash=0,FTimestamp InTimestamp=FTimestamp::Invalid)
```

AST · строки 135–141

```
136 Инициализирует — : Type(CacheElementType) , NodeGuid(InNodeGuid) , Property(InProperty) , NodeHash(InNodeHash) , Timestamp(InTimestamp)
141 Пустое тело функции.
```

<a id="sym-1271282"></a>

## UE::Dataflow::FContextCacheElementBase::~FContextCacheElementBase

Source/Runtime/Dataflow/Core/Public/Dataflow/DataflowContextCache.h, строка 142 · prototype

```
UE::Dataflow::FContextCacheElementBase::~FContextCacheElementBase()
```

Явное объявление · строки 142–142

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-1271283"></a>

## UE::Dataflow::FContextCacheElementBase::CreateReference

Source/Runtime/Dataflow/Core/Public/Dataflow/DataflowContextCache.h, строка 145 · prototype

```
TUniquePtr<FContextCacheElementBase> UE::Dataflow::FContextCacheElementBase::CreateReference(FContextCacheKey InReferenceDataKey) const
```

[Разбор связанной реализации](symbols-1272.md#sym-1271412)

Комментарий исходника

```
InReferenceDataKey is the key of the cache element this function is called on
```

<a id="sym-1271284"></a>

## UE::Dataflow::FContextCacheElementBase::Clone

Source/Runtime/Dataflow/Core/Public/Dataflow/DataflowContextCache.h, строка 148 · prototype

```
TUniquePtr<FContextCacheElementBase> UE::Dataflow::FContextCacheElementBase::Clone(const IContextCacheStore & Context) const
```

Явное объявление · строки 148–148

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1271285"></a>

## UE::Dataflow::FContextCacheElementBase::GetTypedData

Source/Runtime/Dataflow/Core/Public/Dataflow/DataflowContextCache.h, строка 151 · prototype

```
const T & UE::Dataflow::FContextCacheElementBase::GetTypedData(const IContextCacheStore & Context,const FProperty * PropertyIn,const T & Default) const
```

[Разбор связанной реализации](symbols-1272.md#sym-1271410)

<a id="sym-1271286"></a>

## UE::Dataflow::FContextCacheElementBase::GetUntypedData

Source/Runtime/Dataflow/Core/Public/Dataflow/DataflowContextCache.h, строка 153 · prototype

```
const void * UE::Dataflow::FContextCacheElementBase::GetUntypedData(const IContextCacheStore & Context,const FProperty * PropertyIn) const
```

Явное объявление · строки 153–153

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1271287"></a>

## UE::Dataflow::FContextCacheElementBase::IsArray

Source/Runtime/Dataflow/Core/Public/Dataflow/DataflowContextCache.h, строка 155 · prototype

```
bool UE::Dataflow::FContextCacheElementBase::IsArray(const IContextCacheStore & Context) const
```

Явное объявление · строки 155–155

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1271288"></a>

## UE::Dataflow::FContextCacheElementBase::GetNumArrayElements

Source/Runtime/Dataflow/Core/Public/Dataflow/DataflowContextCache.h, строка 156 · prototype

```
int32 UE::Dataflow::FContextCacheElementBase::GetNumArrayElements(const IContextCacheStore & Context) const
```

Явное объявление · строки 156–156

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1271289"></a>

## UE::Dataflow::FContextCacheElementBase::CreateFromArrayElement

Source/Runtime/Dataflow/Core/Public/Dataflow/DataflowContextCache.h, строка 157 · prototype

```
TUniquePtr<FContextCacheElementBase> UE::Dataflow::FContextCacheElementBase::CreateFromArrayElement(const IContextCacheStore & Context,int32 Index,const FProperty * InProperty,const FGuid & InNodeGuid,uint32 InNodeHash,const FTimestamp & InTimestamp) const
```

Явное объявление · строки 157–157

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1271290"></a>

## UE::Dataflow::FContextCacheElementBase::CreateArrayFromElement

Source/Runtime/Dataflow/Core/Public/Dataflow/DataflowContextCache.h, строка 158 · prototype

```
TUniquePtr<FContextCacheElementBase> UE::Dataflow::FContextCacheElementBase::CreateArrayFromElement(const IContextCacheStore & Context,const FProperty * InProperty,const FGuid & InNodeGuid,uint32 InNodeHash,const FTimestamp & InTimestamp) const
```

Явное объявление · строки 158–158

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1271291"></a>

## UE::Dataflow::FContextCacheElementBase::CreateArrayFromElementAndAppend

Source/Runtime/Dataflow/Core/Public/Dataflow/DataflowContextCache.h, строка 160 · prototype

```
TUniquePtr<FContextCacheElementBase> UE::Dataflow::FContextCacheElementBase::CreateArrayFromElementAndAppend(const TArray<const FContextCacheElementBase * > & DereferencedElements,const IContextCacheStore & Context,const FProperty * InProperty,const FGuid & InNodeGuid,uint32 InNodeHash,const FTimestamp & InTimestamp) const
```

Явное объявление · строки 160–160

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1271292"></a>

## UE::Dataflow::FContextCacheElementBase::AppendArrayElements

Source/Runtime/Dataflow/Core/Public/Dataflow/DataflowContextCache.h, строка 162 · prototype

```
TUniquePtr<FContextCacheElementBase> UE::Dataflow::FContextCacheElementBase::AppendArrayElements(const TArray<const FContextCacheElementBase * > & DereferencedElements,const IContextCacheStore & Context,const FProperty * InProperty,const FGuid & InNodeGuid,uint32 InNodeHash,const FTimestamp & InTimestamp) const
```

Явное объявление · строки 162–162

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1271293"></a>

## UE::Dataflow::FContextCacheElementBase::GetConstStructView

Source/Runtime/Dataflow/Core/Public/Dataflow/DataflowContextCache.h, строка 165 · function

```
FConstStructView UE::Dataflow::FContextCacheElementBase::GetConstStructView(const IContextCacheStore & Context) const
```

AST · строки 165–165

```
165 Возвращает {}
```

<a id="sym-1271294"></a>

## UE::Dataflow::FContextCacheElementBase::GetType

Source/Runtime/Dataflow/Core/Public/Dataflow/DataflowContextCache.h, строка 167 · function

```
EType UE::Dataflow::FContextCacheElementBase::GetType() const
```

AST · строки 167–167

```
167 Возвращает Type
```

<a id="sym-1271295"></a>

## UE::Dataflow::FContextCacheElementBase::GetProperty

Source/Runtime/Dataflow/Core/Public/Dataflow/DataflowContextCache.h, строка 169 · function

```
const FProperty * UE::Dataflow::FContextCacheElementBase::GetProperty() const
```

AST · строки 169–169

```
169 Возвращает Property
```

<a id="sym-1271296"></a>

## UE::Dataflow::FContextCacheElementBase::GetTimestamp

Source/Runtime/Dataflow/Core/Public/Dataflow/DataflowContextCache.h, строка 170 · function

```
const FTimestamp & UE::Dataflow::FContextCacheElementBase::GetTimestamp() const
```

Границы Ctags · строки 170–170

```
170 Возвращает Timestamp
```

<a id="sym-1271297"></a>

## UE::Dataflow::FContextCacheElementBase::SetTimestamp

Source/Runtime/Dataflow/Core/Public/Dataflow/DataflowContextCache.h, строка 171 · function

```
void UE::Dataflow::FContextCacheElementBase::SetTimestamp(const FTimestamp & InTimestamp)
```

Выполняет присваивание Timestamp из InTimestamp. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 171–171

```
171 Записывает в Timestamp значение InTimestamp
```

<a id="sym-1271298"></a>

## UE::Dataflow::FContextCacheElementBase::GetNodeGuid

Source/Runtime/Dataflow/Core/Public/Dataflow/DataflowContextCache.h, строка 173 · function

```
const FGuid & UE::Dataflow::FContextCacheElementBase::GetNodeGuid() const
```

Границы Ctags · строки 173–173

```
173 Возвращает NodeGuid
```

<a id="sym-1271299"></a>

## UE::Dataflow::FContextCacheElementBase::GetNodeHash

Source/Runtime/Dataflow/Core/Public/Dataflow/DataflowContextCache.h, строка 174 · function

```
const uint32 UE::Dataflow::FContextCacheElementBase::GetNodeHash() const
```

AST · строки 174–174

```
174 Возвращает NodeHash
```

<a id="sym-1271300"></a>

## UE::Dataflow::FContextCacheElementBase::SetProperty

Source/Runtime/Dataflow/Core/Public/Dataflow/DataflowContextCache.h, строка 177 · function

```
void UE::Dataflow::FContextCacheElementBase::SetProperty(const FProperty * NewProperty)
```

Выполняет присваивание Property из NewProperty. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 177–177

```
177 Записывает в Property значение NewProperty
```

<a id="sym-1271301"></a>

## UE::Dataflow::FContextCacheElementBase::UpdatePropertyAndNodeData

Source/Runtime/Dataflow/Core/Public/Dataflow/DataflowContextCache.h, строка 180 · function

```
void UE::Dataflow::FContextCacheElementBase::UpdatePropertyAndNodeData(const FProperty * InProperty,const FGuid & InNodeGuid,uint32 InNodeHash,const FTimestamp & InTimestamp)
```

AST · строки 180–186

```
182 Записывает в Property значение InProperty
183 Записывает в NodeGuid значение InNodeGuid
184 Записывает в NodeHash значение InNodeHash
185 Записывает в Timestamp значение InTimestamp
```

<a id="sym-1271302"></a>

## UE::Dataflow::TContextCacheElement::TContextCacheElement

Source/Runtime/Dataflow/Core/Public/Dataflow/DataflowContextCache.h, строка 204 · function

```
UE::Dataflow::TContextCacheElement::TContextCacheElement(FGuid InNodeGuid,const FProperty * InProperty,T && InData,uint32 InNodeHash,FTimestamp Timestamp)
```

AST · строки 204–207

```
205 Инициализирует — : FContextCacheElementBase(EType::CacheElementTyped, InNodeGuid, InProperty, InNodeHash, Timestamp) , Data(Forward<T>(InData))
207 Пустое тело функции.
```

<a id="sym-1271303"></a>

## UE::Dataflow::TContextCacheElement::TContextCacheElement

Source/Runtime/Dataflow/Core/Public/Dataflow/DataflowContextCache.h, строка 209 · function

```
UE::Dataflow::TContextCacheElement::TContextCacheElement(const TContextCacheElement<T> & Other)
```

AST · строки 209–212

```
210 Инициализирует — : FContextCacheElementBase(EType::CacheElementTyped, Other.GetNodeGuid(), Other.GetProperty(), Other.GetNodeHash(), Other.GetTimestamp()) , Data(Other.Data)
212 Пустое тело функции.
```

<a id="sym-1271304"></a>

## UE::Dataflow::TContextCacheElement::GetData

Source/Runtime/Dataflow/Core/Public/Dataflow/DataflowContextCache.h, строка 214 · prototype

```
const T & UE::Dataflow::TContextCacheElement::GetData(const IContextCacheStore & Context,const FProperty * PropertyIn,const T & Default) const
```

[Разбор связанной реализации](symbols-1272.md#sym-1271413)

<a id="sym-1271305"></a>

## UE::Dataflow::TContextCacheElement::GetUntypedData

Source/Runtime/Dataflow/Core/Public/Dataflow/DataflowContextCache.h, строка 216 · function

```
const void * UE::Dataflow::TContextCacheElement::GetUntypedData(const IContextCacheStore & Context,const FProperty * PropertyIn) const
```

Применяет унарный оператор & к Data и возвращает результат.

AST · строки 216–219

```
218 Возвращает &Data
```

<a id="sym-1271306"></a>

## UE::Dataflow::TContextCacheElement::IsArray

Source/Runtime/Dataflow/Core/Public/Dataflow/DataflowContextCache.h, строка 221 · function

```
bool UE::Dataflow::TContextCacheElement::IsArray(const IContextCacheStore & Context) const
```

AST · строки 221–224

```
223 Возвращает (TIsTArray<FDataType>::Value)
```

<a id="sym-1271307"></a>

## UE::Dataflow::TContextCacheElement::GetNumArrayElements

Source/Runtime/Dataflow/Core/Public/Dataflow/DataflowContextCache.h, строка 226 · function

```
int32 UE::Dataflow::TContextCacheElement::GetNumArrayElements(const IContextCacheStore & Context) const
```

AST · строки 226–236

```
228 Если (TIsTArray<FDataType>::Value)
230   Возвращает Data.Num()
232 Иначе
234   Возвращает 0
```

<a id="sym-1271308"></a>

## UE::Dataflow::TContextCacheElement::CreateFromArrayElement

Source/Runtime/Dataflow/Core/Public/Dataflow/DataflowContextCache.h, строка 238 · function

```
TUniquePtr<FContextCacheElementBase> UE::Dataflow::TContextCacheElement::CreateFromArrayElement(const IContextCacheStore & Context,int32 Index,const FProperty * InProperty,const FGuid & InNodeGuid,uint32 InNodeHash,const FTimestamp & InTimestamp) const
```

AST · строки 238–252

```
240 Если (TIsTArray<FDataType>::Value)
242   Если (Data.IsValidIndex(Index))
244     Возвращает MakeUnique<TContextCacheElement<decltype(Data[Index])>>(InNodeGuid, InProperty, Data[Index], InNodeHash, InTimestamp)
246   Возвращает {}
248 Иначе
250   Возвращает {}
```

<a id="sym-1271309"></a>

## UE::Dataflow::TContextCacheElement::CreateArrayFromElement

Source/Runtime/Dataflow/Core/Public/Dataflow/DataflowContextCache.h, строка 254 · function

```
TUniquePtr<FContextCacheElementBase> UE::Dataflow::TContextCacheElement::CreateArrayFromElement(const IContextCacheStore & Context,const FProperty * InProperty,const FGuid & InNodeGuid,uint32 InNodeHash,const FTimestamp & InTimestamp) const
```

AST · строки 254–265

```
256 Если (TIsTArray<FDataType>::Value)
258   Возвращает {}
260 Иначе
262   Объявляет — TArray<FDataType> Array{ Data };
263   Возвращает MakeUnique<TContextCacheElement<TArray<FDataType>>>(InNodeGuid, InProperty, MoveTemp(Array), InNodeHash, InTimestamp)
```

<a id="sym-1271310"></a>

## UE::Dataflow::TContextCacheElement::CreateArrayFromElementAndAppend

Source/Runtime/Dataflow/Core/Public/Dataflow/DataflowContextCache.h, строка 267 · function

```
TUniquePtr<FContextCacheElementBase> UE::Dataflow::TContextCacheElement::CreateArrayFromElementAndAppend(const TArray<const FContextCacheElementBase * > & DereferencedElements,const IContextCacheStore & Context,const FProperty * InProperty,const FGuid & InNodeGuid,uint32 InNodeHash,const FTimestamp & InTimestamp) const
```

AST · строки 267–288

```
269 Если (TIsTArray<FDataType>::Value)
271   Возвращает {}
273 Иначе
275   Объявляет — TArray<FDataType> Result{ Data };
276   Вызывает Result.Reserve(DereferencedElements.Num() + 1)
277   Перебор — for (const FContextCacheElementBase* Element : DereferencedElements)
279     Вызывает check(Element)
280     Вызывает check(Element->GetType() == EType::CacheElementTyped)
281     Объявляет — const void* UntypedElementData = Element->GetUntypedData(Context, Element->GetProperty());
282     Вызывает check(UntypedElementData)
283     Вызывает Result.Emplace(*static_cast<const FDataType*>(UntypedElementData))
286   Возвращает MakeUnique<TContextCacheElement<TArray<FDataType>>>(InNodeGuid, InProperty, MoveTemp(Result), InNodeHash, InTimestamp)
```

<a id="sym-1271311"></a>

## UE::Dataflow::TContextCacheElement::AppendArrayElements

Source/Runtime/Dataflow/Core/Public/Dataflow/DataflowContextCache.h, строка 290 · function

```
TUniquePtr<FContextCacheElementBase> UE::Dataflow::TContextCacheElement::AppendArrayElements(const TArray<const FContextCacheElementBase * > & DereferencedElements,const IContextCacheStore & Context,const FProperty * InProperty,const FGuid & InNodeGuid,uint32 InNodeHash,const FTimestamp & InTimestamp) const
```

AST · строки 290–309

```
292 Если (TIsTArray<FDataType>::Value)
294   Объявляет — FDataType Result(Data);
295   Перебор — for (const FContextCacheElementBase* Element : DereferencedElements)
297     Вызывает check(Element)
298     Вызывает check(Element->GetType() == EType::CacheElementTyped)
299     Объявляет — const void* UntypedElementData = Element->GetUntypedData(Context, Element->GetProperty());
300     Вызывает check(UntypedElementData)
301     Вызывает Result.Append(*static_cast<const FDataType*>(UntypedElementData))
303   Возвращает MakeUnique<TContextCacheElement<FDataType>>(InNodeGuid, InProperty, MoveTemp(Result), InNodeHash, InTimestamp)
305 Иначе
307   Возвращает {}
```

<a id="sym-1271312"></a>

## UE::Dataflow::TContextCacheElement::GetDataDirect

Source/Runtime/Dataflow/Core/Public/Dataflow/DataflowContextCache.h, строка 311 · function

```
const T & UE::Dataflow::TContextCacheElement::GetDataDirect() const
```

Границы Ctags · строки 311–311

```
311 Возвращает Data
```

<a id="sym-1271313"></a>

## UE::Dataflow::TContextCacheElement::Clone

Source/Runtime/Dataflow/Core/Public/Dataflow/DataflowContextCache.h, строка 313 · prototype

```
TUniquePtr<FContextCacheElementBase> UE::Dataflow::TContextCacheElement::Clone(const IContextCacheStore & Context) const
```

[Разбор связанной реализации](symbols-1272.md#sym-1271414)

<a id="sym-1271314"></a>

## UE::Dataflow::FContextCacheElementReference::FContextCacheElementReference

Source/Runtime/Dataflow/Core/Public/Dataflow/DataflowContextCache.h, строка 325 · function

```
UE::Dataflow::FContextCacheElementReference::FContextCacheElementReference(FGuid InNodeGuid,const FProperty * InProperty,FContextCacheKey InDataKey,uint32 InNodeHash,FTimestamp Timestamp)
```

AST · строки 325–328

```
326 Инициализирует — : FContextCacheElementBase(EType::CacheElementReference, InNodeGuid, InProperty, InNodeHash, Timestamp) , DataKey(InDataKey)
328 Пустое тело функции.
```

<a id="sym-1271315"></a>

## UE::Dataflow::FContextCacheElementReference::GetData

Source/Runtime/Dataflow/Core/Public/Dataflow/DataflowContextCache.h, строка 332 · prototype

```
const T & UE::Dataflow::FContextCacheElementReference::GetData(const IContextCacheStore & Context,const FProperty * PropertyIn,const T & Default) const
```

[Разбор связанной реализации](symbols-1272.md#sym-1271415)

<a id="sym-1271316"></a>

## UE::Dataflow::FContextCacheElementReference::GetUntypedData

Source/Runtime/Dataflow/Core/Public/Dataflow/DataflowContextCache.h, строка 334 · prototype

```
const void * UE::Dataflow::FContextCacheElementReference::GetUntypedData(const IContextCacheStore & Context,const FProperty * PropertyIn) const
```

[Разбор связанной реализации](symbols-1271.md#sym-1270246)

<a id="sym-1271317"></a>

## UE::Dataflow::FContextCacheElementReference::IsArray

Source/Runtime/Dataflow/Core/Public/Dataflow/DataflowContextCache.h, строка 336 · prototype

```
bool UE::Dataflow::FContextCacheElementReference::IsArray(const IContextCacheStore & Context) const
```

[Разбор связанной реализации](symbols-1271.md#sym-1270247)

<a id="sym-1271318"></a>

## UE::Dataflow::FContextCacheElementReference::GetNumArrayElements

Source/Runtime/Dataflow/Core/Public/Dataflow/DataflowContextCache.h, строка 338 · prototype

```
int32 UE::Dataflow::FContextCacheElementReference::GetNumArrayElements(const IContextCacheStore & Context) const
```

[Разбор связанной реализации](symbols-1271.md#sym-1270248)

<a id="sym-1271319"></a>

## UE::Dataflow::FContextCacheElementReference::CreateFromArrayElement

Source/Runtime/Dataflow/Core/Public/Dataflow/DataflowContextCache.h, строка 340 · prototype

```
TUniquePtr<FContextCacheElementBase> UE::Dataflow::FContextCacheElementReference::CreateFromArrayElement(const IContextCacheStore & Context,int32 Index,const FProperty * InProperty,const FGuid & InNodeGuid,uint32 InNodeHash,const FTimestamp & InTimestamp) const
```

[Разбор связанной реализации](symbols-1271.md#sym-1270249)

<a id="sym-1271320"></a>

## UE::Dataflow::FContextCacheElementReference::CreateArrayFromElement

Source/Runtime/Dataflow/Core/Public/Dataflow/DataflowContextCache.h, строка 342 · prototype

```
TUniquePtr<FContextCacheElementBase> UE::Dataflow::FContextCacheElementReference::CreateArrayFromElement(const IContextCacheStore & Context,const FProperty * InProperty,const FGuid & InNodeGuid,uint32 InNodeHash,const FTimestamp & InTimestamp) const
```

[Разбор связанной реализации](symbols-1271.md#sym-1270250)

<a id="sym-1271321"></a>

## UE::Dataflow::FContextCacheElementReference::CreateArrayFromElementAndAppend

Source/Runtime/Dataflow/Core/Public/Dataflow/DataflowContextCache.h, строка 344 · prototype

```
TUniquePtr<FContextCacheElementBase> UE::Dataflow::FContextCacheElementReference::CreateArrayFromElementAndAppend(const TArray<const FContextCacheElementBase * > & DereferencedElements,const IContextCacheStore & Context,const FProperty * InProperty,const FGuid & InNodeGuid,uint32 InNodeHash,const FTimestamp & InTimestamp) const
```

[Разбор связанной реализации](symbols-1271.md#sym-1270251)

<a id="sym-1271322"></a>

## UE::Dataflow::FContextCacheElementReference::AppendArrayElements

Source/Runtime/Dataflow/Core/Public/Dataflow/DataflowContextCache.h, строка 346 · prototype

```
TUniquePtr<FContextCacheElementBase> UE::Dataflow::FContextCacheElementReference::AppendArrayElements(const TArray<const FContextCacheElementBase * > & DereferencedElements,const IContextCacheStore & Context,const FProperty * InProperty,const FGuid & InNodeGuid,uint32 InNodeHash,const FTimestamp & InTimestamp) const
```

[Разбор связанной реализации](symbols-1271.md#sym-1270252)

<a id="sym-1271323"></a>

## UE::Dataflow::FContextCacheElementReference::GetConstStructView

Source/Runtime/Dataflow/Core/Public/Dataflow/DataflowContextCache.h, строка 348 · prototype

```
FConstStructView UE::Dataflow::FContextCacheElementReference::GetConstStructView(const IContextCacheStore & Context) const
```

[Разбор связанной реализации](symbols-1271.md#sym-1270253)

<a id="sym-1271324"></a>

## UE::Dataflow::FContextCacheElementReference::Clone

Source/Runtime/Dataflow/Core/Public/Dataflow/DataflowContextCache.h, строка 350 · prototype

```
TUniquePtr<FContextCacheElementBase> UE::Dataflow::FContextCacheElementReference::Clone(const IContextCacheStore & Context) const
```

[Разбор связанной реализации](symbols-1271.md#sym-1270254)

<a id="sym-1271325"></a>

## UE::Dataflow::FContextCacheElementReference::GetReferencedElement

Source/Runtime/Dataflow/Core/Public/Dataflow/DataflowContextCache.h, строка 353 · prototype

```
const FContextCacheElementBase * UE::Dataflow::FContextCacheElementReference::GetReferencedElement(const IContextCacheStore & Context) const
```

[Разбор связанной реализации](symbols-1271.md#sym-1270255)

Комментарий исходника

```
Traverse references until the non-reference element is found.
```

<a id="sym-1271326"></a>

## UE::Dataflow::FContextCacheElementNull::FContextCacheElementNull

Source/Runtime/Dataflow/Core/Public/Dataflow/DataflowContextCache.h, строка 369 · function

```
UE::Dataflow::FContextCacheElementNull::FContextCacheElementNull(FGuid InNodeGuid,const FProperty * InProperty,FContextCacheKey InDataKey,uint32 InNodeHash,FTimestamp Timestamp)
```

AST · строки 369–371

```
370 Инициализирует — : FContextCacheElementBase(EType::CacheElementNull, InNodeGuid, InProperty, InNodeHash, FTimestamp((Timestamp.Value == 0)? 0: (Timestamp.Value - 1)))
371 Пустое тело функции.
```

<a id="sym-1271327"></a>

## UE::Dataflow::FContextCacheElementNull::FContextCacheElementNull

Source/Runtime/Dataflow/Core/Public/Dataflow/DataflowContextCache.h, строка 373 · function

```
UE::Dataflow::FContextCacheElementNull::FContextCacheElementNull(FGuid InNodeGuid,const FProperty * InProperty,uint32 InNodeHash,FTimestamp Timestamp)
```

AST · строки 373–375

```
374 Инициализирует — : FContextCacheElementBase(EType::CacheElementNull, InNodeGuid, InProperty, InNodeHash, FTimestamp((Timestamp.Value == 0) ? 0 : (Timestamp.Value - 1)))
375 Пустое тело функции.
```

<a id="sym-1271328"></a>

## UE::Dataflow::FContextCacheElementNull::GetUntypedData

Source/Runtime/Dataflow/Core/Public/Dataflow/DataflowContextCache.h, строка 377 · prototype

```
const void * UE::Dataflow::FContextCacheElementNull::GetUntypedData(const IContextCacheStore & Context,const FProperty * PropertyIn) const
```

[Разбор связанной реализации](symbols-1271.md#sym-1270256)

<a id="sym-1271329"></a>

## UE::Dataflow::FContextCacheElementNull::IsArray

Source/Runtime/Dataflow/Core/Public/Dataflow/DataflowContextCache.h, строка 379 · prototype

```
bool UE::Dataflow::FContextCacheElementNull::IsArray(const IContextCacheStore & Context) const
```

[Разбор связанной реализации](symbols-1271.md#sym-1270257)

<a id="sym-1271330"></a>

## UE::Dataflow::FContextCacheElementNull::GetNumArrayElements

Source/Runtime/Dataflow/Core/Public/Dataflow/DataflowContextCache.h, строка 380 · prototype

```
int32 UE::Dataflow::FContextCacheElementNull::GetNumArrayElements(const IContextCacheStore & Context) const
```

[Разбор связанной реализации](symbols-1271.md#sym-1270258)

<a id="sym-1271331"></a>

## UE::Dataflow::FContextCacheElementNull::CreateFromArrayElement

Source/Runtime/Dataflow/Core/Public/Dataflow/DataflowContextCache.h, строка 381 · prototype

```
TUniquePtr<FContextCacheElementBase> UE::Dataflow::FContextCacheElementNull::CreateFromArrayElement(const IContextCacheStore & Context,int32 Index,const FProperty * InProperty,const FGuid & InNodeGuid,uint32 InNodeHash,const FTimestamp & InTimestamp) const
```

[Разбор связанной реализации](symbols-1271.md#sym-1270259)

<a id="sym-1271332"></a>

## UE::Dataflow::FContextCacheElementNull::CreateArrayFromElement

Source/Runtime/Dataflow/Core/Public/Dataflow/DataflowContextCache.h, строка 382 · prototype

```
TUniquePtr<FContextCacheElementBase> UE::Dataflow::FContextCacheElementNull::CreateArrayFromElement(const IContextCacheStore & Context,const FProperty * InProperty,const FGuid & InNodeGuid,uint32 InNodeHash,const FTimestamp & InTimestamp) const
```

[Разбор связанной реализации](symbols-1271.md#sym-1270260)

<a id="sym-1271333"></a>

## UE::Dataflow::FContextCacheElementNull::CreateArrayFromElementAndAppend

Source/Runtime/Dataflow/Core/Public/Dataflow/DataflowContextCache.h, строка 383 · prototype

```
TUniquePtr<FContextCacheElementBase> UE::Dataflow::FContextCacheElementNull::CreateArrayFromElementAndAppend(const TArray<const FContextCacheElementBase * > & DereferencedElements,const IContextCacheStore & Context,const FProperty * InProperty,const FGuid & InNodeGuid,uint32 InNodeHash,const FTimestamp & InTimestamp) const
```

[Разбор связанной реализации](symbols-1271.md#sym-1270261)

<a id="sym-1271334"></a>

## UE::Dataflow::FContextCacheElementNull::AppendArrayElements

Source/Runtime/Dataflow/Core/Public/Dataflow/DataflowContextCache.h, строка 384 · prototype

```
TUniquePtr<FContextCacheElementBase> UE::Dataflow::FContextCacheElementNull::AppendArrayElements(const TArray<const FContextCacheElementBase * > & DereferencedElements,const IContextCacheStore & Context,const FProperty * InProperty,const FGuid & InNodeGuid,uint32 InNodeHash,const FTimestamp & InTimestamp) const
```

[Разбор связанной реализации](symbols-1271.md#sym-1270262)

<a id="sym-1271335"></a>

## UE::Dataflow::FContextCacheElementNull::Clone

Source/Runtime/Dataflow/Core/Public/Dataflow/DataflowContextCache.h, строка 386 · prototype

```
TUniquePtr<FContextCacheElementBase> UE::Dataflow::FContextCacheElementNull::Clone(const IContextCacheStore & Context) const
```

[Разбор связанной реализации](symbols-1271.md#sym-1270263)

<a id="sym-1271336"></a>

## UE::Dataflow::TContextCacheElementUObject::TContextCacheElementUObject

Source/Runtime/Dataflow/Core/Public/Dataflow/DataflowContextCache.h, строка 395 · function

```
UE::Dataflow::TContextCacheElementUObject::TContextCacheElementUObject(FGuid InNodeGuid,const FProperty * InProperty,T && InObjectPtr,uint32 InNodeHash,FTimestamp Timestamp)
```

AST · строки 395–398

```
396 Инициализирует — : FContextCacheElementBase(EType::CacheElementUObject, InNodeGuid, InProperty, InNodeHash, Timestamp) , ObjectPtr(InObjectPtr)
398 Пустое тело функции.
```

<a id="sym-1271337"></a>

## UE::Dataflow::TContextCacheElementUObject::TContextCacheElementUObject

Source/Runtime/Dataflow/Core/Public/Dataflow/DataflowContextCache.h, строка 400 · function

```
UE::Dataflow::TContextCacheElementUObject::TContextCacheElementUObject(const TContextCacheElementUObject<T> & Other)
```

AST · строки 400–403

```
401 Инициализирует — : FContextCacheElementBase(EType::CacheElementUObject, Other.GetNodeGuid(), Other.GetProperty(), Other.GetNodeHash(), Other.GetTimestamp()) , ObjectPtr(Other.ObjectPtr)
403 Пустое тело функции.
```

<a id="sym-1271338"></a>

## UE::Dataflow::TContextCacheElementUObject::GetData

Source/Runtime/Dataflow/Core/Public/Dataflow/DataflowContextCache.h, строка 405 · function

```
const T & UE::Dataflow::TContextCacheElementUObject::GetData(const IContextCacheStore &,const FProperty *,const T &) const
```

Границы Ctags · строки 405–408

```
407 Возвращает ObjectPtr
```

<a id="sym-1271339"></a>

## UE::Dataflow::TContextCacheElementUObject::GetUntypedData

Source/Runtime/Dataflow/Core/Public/Dataflow/DataflowContextCache.h, строка 410 · function

```
const void * UE::Dataflow::TContextCacheElementUObject::GetUntypedData(const IContextCacheStore &,const FProperty *) const
```

AST · строки 410–413

```
412 Возвращает (void*)ObjectPtr
```

<a id="sym-1271340"></a>

## UE::Dataflow::TContextCacheElementUObject::IsArray

Source/Runtime/Dataflow/Core/Public/Dataflow/DataflowContextCache.h, строка 415 · function

```
bool UE::Dataflow::TContextCacheElementUObject::IsArray(const IContextCacheStore & Context) const
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 415–418

```
417 Возвращает false
```

<a id="sym-1271341"></a>

## UE::Dataflow::TContextCacheElementUObject::GetNumArrayElements

Source/Runtime/Dataflow/Core/Public/Dataflow/DataflowContextCache.h, строка 420 · function

```
int32 UE::Dataflow::TContextCacheElementUObject::GetNumArrayElements(const IContextCacheStore & Context) const
```

AST · строки 420–423

```
422 Возвращает 0
```

<a id="sym-1271342"></a>

## UE::Dataflow::TContextCacheElementUObject::CreateFromArrayElement

Source/Runtime/Dataflow/Core/Public/Dataflow/DataflowContextCache.h, строка 425 · function

```
TUniquePtr<FContextCacheElementBase> UE::Dataflow::TContextCacheElementUObject::CreateFromArrayElement(const IContextCacheStore & Context,int32 Index,const FProperty * InProperty,const FGuid & InNodeGuid,uint32 InNodeHash,const FTimestamp & InTimestamp) const
```

AST · строки 425–428

```
427 Возвращает {}
```

<a id="sym-1271343"></a>

## UE::Dataflow::TContextCacheElementUObject::CreateArrayFromElement

Source/Runtime/Dataflow/Core/Public/Dataflow/DataflowContextCache.h, строка 430 · function

```
TUniquePtr<FContextCacheElementBase> UE::Dataflow::TContextCacheElementUObject::CreateArrayFromElement(const IContextCacheStore & Context,const FProperty * InProperty,const FGuid & InNodeGuid,uint32 InNodeHash,const FTimestamp & InTimestamp) const
```

AST · строки 430–434

```
432 Объявляет — TArray<FDataType> Array{ ObjectPtr };
433 Возвращает MakeUnique<TContextCacheElementUObjectArray<FDataType>>(InNodeGuid, InProperty, MoveTemp(Array), InNodeHash, InTimestamp)
```

<a id="sym-1271344"></a>

## UE::Dataflow::TContextCacheElementUObject::CreateArrayFromElementAndAppend

Source/Runtime/Dataflow/Core/Public/Dataflow/DataflowContextCache.h, строка 436 · function

```
TUniquePtr<FContextCacheElementBase> UE::Dataflow::TContextCacheElementUObject::CreateArrayFromElementAndAppend(const TArray<const FContextCacheElementBase * > & DereferencedElements,const IContextCacheStore & Context,const FProperty * InProperty,const FGuid & InNodeGuid,uint32 InNodeHash,const FTimestamp & InTimestamp) const
```

AST · строки 436–449

```
438 Объявляет — TArray<FDataType> Result{ ObjectPtr };
439 Вызывает Result.Reserve(DereferencedElements.Num() + 1)
440 Перебор — for (const FContextCacheElementBase* Element : DereferencedElements)
442   Вызывает check(Element)
443   Вызывает check(Element->GetType() == EType::CacheElementUObject)
444   Объявляет — const TContextCacheElementUObject<T>* TypedElement = static_cast<const TContextCacheElementUObject<T>*>(Element);
445   Вызывает Result.Emplace(TypedElement->ObjectPtr)
448 Возвращает MakeUnique<TContextCacheElementUObjectArray<FDataType>>(InNodeGuid, InProperty, MoveTemp(Result), InNodeHash, InTimestamp)
```

<a id="sym-1271345"></a>

## UE::Dataflow::TContextCacheElementUObject::AppendArrayElements

Source/Runtime/Dataflow/Core/Public/Dataflow/DataflowContextCache.h, строка 451 · function

```
TUniquePtr<FContextCacheElementBase> UE::Dataflow::TContextCacheElementUObject::AppendArrayElements(const TArray<const FContextCacheElementBase * > & DereferencedElements,const IContextCacheStore & Context,const FProperty * InProperty,const FGuid & InNodeGuid,uint32 InNodeHash,const FTimestamp & InTimestamp) const
```

AST · строки 451–454

```
453 Возвращает {}
```

<a id="sym-1271346"></a>

## UE::Dataflow::TContextCacheElementUObject::Clone

Source/Runtime/Dataflow/Core/Public/Dataflow/DataflowContextCache.h, строка 456 · prototype

```
TUniquePtr<FContextCacheElementBase> UE::Dataflow::TContextCacheElementUObject::Clone(const IContextCacheStore & Context) const
```

[Разбор связанной реализации](symbols-1272.md#sym-1271416)

<a id="sym-1271347"></a>

## UE::Dataflow::TContextCacheElementUObject::AddReferencedObjects

Source/Runtime/Dataflow/Core/Public/Dataflow/DataflowContextCache.h, строка 459 · function

```
void UE::Dataflow::TContextCacheElementUObject::AddReferencedObjects(FReferenceCollector & Collector)
```

Передаёт управление Collector.AddReferencedObject с аргументами ObjectPtr. Сам вызов записан как отдельная инструкция.

AST · строки 459–459

```
459 Вызывает Collector.AddReferencedObject(ObjectPtr)
```

<a id="sym-1271348"></a>

## UE::Dataflow::TContextCacheElementUObject::GetReferencerName

Source/Runtime/Dataflow/Core/Public/Dataflow/DataflowContextCache.h, строка 460 · function

```
FString UE::Dataflow::TContextCacheElementUObject::GetReferencerName() const
```

Возвращает результат TEXT с аргументами "TContextCacheElementUObject". Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 460–460

```
460 Возвращает TEXT("TContextCacheElementUObject")
```

<a id="sym-1271349"></a>

## UE::Dataflow::TContextCacheElementUObjectArray::TContextCacheElementUObjectArray

Source/Runtime/Dataflow/Core/Public/Dataflow/DataflowContextCache.h, строка 475 · function

```
UE::Dataflow::TContextCacheElementUObjectArray::TContextCacheElementUObjectArray(FGuid InNodeGuid,const FProperty * InProperty,ArrayT && InObjectPtrArray,uint32 InNodeHash,FTimestamp Timestamp)
```

AST · строки 475–478

```
476 Инициализирует — : FContextCacheElementBase(EType::CacheElementUObjectArray, InNodeGuid, InProperty, InNodeHash, Timestamp) , ObjectPtrArray(Forward<ArrayT>(InObjectPtrArray))
478 Пустое тело функции.
```

<a id="sym-1271350"></a>

## UE::Dataflow::TContextCacheElementUObjectArray::TContextCacheElementUObjectArray

Source/Runtime/Dataflow/Core/Public/Dataflow/DataflowContextCache.h, строка 481 · function

```
UE::Dataflow::TContextCacheElementUObjectArray::TContextCacheElementUObjectArray(const TContextCacheElementUObjectArray<T> & Other)
```

AST · строки 481–484

```
482 Инициализирует — : FContextCacheElementBase(EType::CacheElementUObjectArray, Other.GetNodeGuid(), Other.GetProperty(), Other.GetNodeHash(), Other.GetTimestamp()) , ObjectPtrArray(Other.ObjectPtrArray)
484 Пустое тело функции.
```

<a id="sym-1271351"></a>

## UE::Dataflow::TContextCacheElementUObjectArray::IsArray

Source/Runtime/Dataflow/Core/Public/Dataflow/DataflowContextCache.h, строка 486 · function

```
bool UE::Dataflow::TContextCacheElementUObjectArray::IsArray(const IContextCacheStore & Context) const
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 486–489

```
488 Возвращает true
```

<a id="sym-1271352"></a>

## UE::Dataflow::TContextCacheElementUObjectArray::GetData

Source/Runtime/Dataflow/Core/Public/Dataflow/DataflowContextCache.h, строка 491 · function

```
const TArray<T> & UE::Dataflow::TContextCacheElementUObjectArray::GetData(const IContextCacheStore &,const FProperty *,const TArray<T> &) const
```

Границы Ctags · строки 491–494

```
493 Возвращает ObjectPtrArray
```

<a id="sym-1271353"></a>

## UE::Dataflow::TContextCacheElementUObjectArray::GetUntypedData

Source/Runtime/Dataflow/Core/Public/Dataflow/DataflowContextCache.h, строка 496 · function

```
const void * UE::Dataflow::TContextCacheElementUObjectArray::GetUntypedData(const IContextCacheStore &,const FProperty *) const
```

Применяет унарный оператор & к ObjectPtrArray и возвращает результат.

AST · строки 496–499

```
498 Возвращает &ObjectPtrArray
```

<a id="sym-1271354"></a>

## UE::Dataflow::TContextCacheElementUObjectArray::GetNumArrayElements

Source/Runtime/Dataflow/Core/Public/Dataflow/DataflowContextCache.h, строка 501 · function

```
int32 UE::Dataflow::TContextCacheElementUObjectArray::GetNumArrayElements(const IContextCacheStore & Context) const
```

Возвращает результат ObjectPtrArray.Num без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 501–504

```
503 Возвращает ObjectPtrArray.Num()
```

<a id="sym-1271355"></a>

## UE::Dataflow::TContextCacheElementUObjectArray::CreateFromArrayElement

Source/Runtime/Dataflow/Core/Public/Dataflow/DataflowContextCache.h, строка 506 · function

```
TUniquePtr<FContextCacheElementBase> UE::Dataflow::TContextCacheElementUObjectArray::CreateFromArrayElement(const IContextCacheStore & Context,int32 Index,const FProperty * InProperty,const FGuid & InNodeGuid,uint32 InNodeHash,const FTimestamp & InTimestamp) const
```

AST · строки 506–514

```
508 Если (ObjectPtrArray.IsValidIndex(Index))
510   Объявляет — FDataType Element = ObjectPtrArray[Index];
511   Возвращает MakeUnique<TContextCacheElementUObject<FDataType>>(InNodeGuid, InProperty, MoveTemp(Element), InNodeHash, InTimestamp)
513 Возвращает {}
```

<a id="sym-1271356"></a>

## UE::Dataflow::TContextCacheElementUObjectArray::CreateArrayFromElement

Source/Runtime/Dataflow/Core/Public/Dataflow/DataflowContextCache.h, строка 516 · function

```
TUniquePtr<FContextCacheElementBase> UE::Dataflow::TContextCacheElementUObjectArray::CreateArrayFromElement(const IContextCacheStore & Context,const FProperty * InProperty,const FGuid & InNodeGuid,uint32 InNodeHash,const FTimestamp & InTimestamp) const
```

AST · строки 516–519

```
518 Возвращает {}
```

<a id="sym-1271357"></a>

## UE::Dataflow::TContextCacheElementUObjectArray::CreateArrayFromElementAndAppend

Source/Runtime/Dataflow/Core/Public/Dataflow/DataflowContextCache.h, строка 521 · function

```
TUniquePtr<FContextCacheElementBase> UE::Dataflow::TContextCacheElementUObjectArray::CreateArrayFromElementAndAppend(const TArray<const FContextCacheElementBase * > & DereferencedElements,const IContextCacheStore & Context,const FProperty * InProperty,const FGuid & InNodeGuid,uint32 InNodeHash,const FTimestamp & InTimestamp) const
```

AST · строки 521–524

```
523 Возвращает {}
```

<a id="sym-1271358"></a>

## UE::Dataflow::TContextCacheElementUObjectArray::AppendArrayElements

Source/Runtime/Dataflow/Core/Public/Dataflow/DataflowContextCache.h, строка 526 · function

```
TUniquePtr<FContextCacheElementBase> UE::Dataflow::TContextCacheElementUObjectArray::AppendArrayElements(const TArray<const FContextCacheElementBase * > & DereferencedElements,const IContextCacheStore & Context,const FProperty * InProperty,const FGuid & InNodeGuid,uint32 InNodeHash,const FTimestamp & InTimestamp) const
```

AST · строки 526–538

```
528 Объявляет — TArray<FDataType> Result(ObjectPtrArray);
529 Перебор — for (const FContextCacheElementBase* Element : DereferencedElements)
531   Вызывает check(Element)
532   Вызывает check(Element->GetType() == EType::CacheElementUObjectArray)
533   Объявляет — const void* UntypedElementData = Element->GetUntypedData(Context, Element->GetProperty());
534   Вызывает check(UntypedElementData)
535   Вызывает Result.Append(*static_cast<const TArray<FDataType>*>(UntypedElementData))
537 Возвращает MakeUnique< TContextCacheElementUObjectArray<FDataType>>(InNodeGuid, InProperty, MoveTemp(Result), InNodeHash, InTimestamp)
```

<a id="sym-1271359"></a>

## UE::Dataflow::TContextCacheElementUObjectArray::Clone

Source/Runtime/Dataflow/Core/Public/Dataflow/DataflowContextCache.h, строка 540 · prototype

```
TUniquePtr<FContextCacheElementBase> UE::Dataflow::TContextCacheElementUObjectArray::Clone(const IContextCacheStore & Context) const
```

[Разбор связанной реализации](symbols-1272.md#sym-1271417)

<a id="sym-1271360"></a>

## UE::Dataflow::TContextCacheElementUObjectArray::AddReferencedObjects

Source/Runtime/Dataflow/Core/Public/Dataflow/DataflowContextCache.h, строка 543 · function

```
void UE::Dataflow::TContextCacheElementUObjectArray::AddReferencedObjects(FReferenceCollector & Collector)
```

Передаёт управление Collector.AddReferencedObjects с аргументами ObjectPtrArray. Сам вызов записан как отдельная инструкция.

AST · строки 543–543

```
543 Вызывает Collector.AddReferencedObjects(ObjectPtrArray)
```

<a id="sym-1271361"></a>

## UE::Dataflow::TContextCacheElementUObjectArray::GetReferencerName

Source/Runtime/Dataflow/Core/Public/Dataflow/DataflowContextCache.h, строка 544 · function

```
FString UE::Dataflow::TContextCacheElementUObjectArray::GetReferencerName() const
```

Возвращает результат TEXT с аргументами "TContextCacheElementUObjectArray". Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 544–544

```
544 Возвращает TEXT("TContextCacheElementUObjectArray")
```

<a id="sym-1271362"></a>

## UE::Dataflow::FContextCacheElementUStruct::FContextCacheElementUStruct

Source/Runtime/Dataflow/Core/Public/Dataflow/DataflowContextCache.h, строка 557 · prototype

```
UE::Dataflow::FContextCacheElementUStruct::FContextCacheElementUStruct(FGuid InNodeGuid,const FProperty * InProperty,const FConstStructView & StructView,uint32 InNodeHash,FTimestamp Timestamp)
```

[Разбор связанной реализации](symbols-1271.md#sym-1270264)

<a id="sym-1271363"></a>

## UE::Dataflow::FContextCacheElementUStruct::FContextCacheElementUStruct

Source/Runtime/Dataflow/Core/Public/Dataflow/DataflowContextCache.h, строка 560 · function

```
UE::Dataflow::FContextCacheElementUStruct::FContextCacheElementUStruct(FGuid InNodeGuid,const FProperty * InProperty,T && InStruct,uint32 InNodeHash,FTimestamp Timestamp)
```

AST · строки 560–575

```
561 Инициализирует — : FContextCacheElementBase(EType::CacheElementUStruct, InNodeGuid, InProperty, InNodeHash, Timestamp)
563 Операция — using FStruct = typename TDecay<T>::Type;
564 Если (Private::THasTBaseStructureGet<FStruct>::Value)
566   Вызывает InstancedStruct.InitializeAs<FStruct>(Forward<T>(InStruct))
568 Иначе
572   Операция — static_assert(Private::TIsReflectedCoreVariant<FStruct>::Value, "T is not reflected via TBaseStructure or TVariantStructure");
573   Вызывает InstancedStruct.InitializeAs(TVariantStructure<FStruct>::Get(), reinterpret_cast<const uint8*>(&InStruct))
```

<a id="sym-1271364"></a>

## UE::Dataflow::FContextCacheElementUStruct::FContextCacheElementUStruct

Source/Runtime/Dataflow/Core/Public/Dataflow/DataflowContextCache.h, строка 577 · prototype

```
UE::Dataflow::FContextCacheElementUStruct::FContextCacheElementUStruct(const FContextCacheElementUStruct & Other)
```

[Разбор связанной реализации](symbols-1271.md#sym-1270265)

<a id="sym-1271365"></a>

## UE::Dataflow::FContextCacheElementUStruct::GetData

Source/Runtime/Dataflow/Core/Public/Dataflow/DataflowContextCache.h, строка 580 · function

```
const T & UE::Dataflow::FContextCacheElementUStruct::GetData(const IContextCacheStore &,const FProperty *,const T & Default) const
```

Границы Ctags · строки 580–595

```
582 Операция — using FStruct = typename TDecay<T>::Type;
583 Если (Private::THasTBaseStructureGet<FStruct>::Value)
585   Возвращает InstancedStruct.Get<T>()
587 Иначе
589   Если (ensure(InstancedStruct.GetScriptStruct() == TVariantStructure<FStruct>::Get()))
591     Возвращает *reinterpret_cast<const T*>(InstancedStruct.GetMemory())
593   Возвращает Default
```

<a id="sym-1271366"></a>

## UE::Dataflow::FContextCacheElementUStruct::GetUntypedData

Source/Runtime/Dataflow/Core/Public/Dataflow/DataflowContextCache.h, строка 597 · prototype

```
const void * UE::Dataflow::FContextCacheElementUStruct::GetUntypedData(const IContextCacheStore &,const FProperty *) const
```

[Разбор связанной реализации](symbols-1271.md#sym-1270266)

<a id="sym-1271367"></a>

## UE::Dataflow::FContextCacheElementUStruct::IsArray

Source/Runtime/Dataflow/Core/Public/Dataflow/DataflowContextCache.h, строка 599 · prototype

```
bool UE::Dataflow::FContextCacheElementUStruct::IsArray(const IContextCacheStore & Context) const
```

[Разбор связанной реализации](symbols-1271.md#sym-1270267)

<a id="sym-1271368"></a>

## UE::Dataflow::FContextCacheElementUStruct::GetNumArrayElements

Source/Runtime/Dataflow/Core/Public/Dataflow/DataflowContextCache.h, строка 600 · prototype

```
int32 UE::Dataflow::FContextCacheElementUStruct::GetNumArrayElements(const IContextCacheStore & Context) const
```

[Разбор связанной реализации](symbols-1271.md#sym-1270268)

<a id="sym-1271369"></a>

## UE::Dataflow::FContextCacheElementUStruct::CreateFromArrayElement

Source/Runtime/Dataflow/Core/Public/Dataflow/DataflowContextCache.h, строка 601 · prototype

```
TUniquePtr<FContextCacheElementBase> UE::Dataflow::FContextCacheElementUStruct::CreateFromArrayElement(const IContextCacheStore & Context,int32 Index,const FProperty * InProperty,const FGuid & InNodeGuid,uint32 InNodeHash,const FTimestamp & InTimestamp) const
```

[Разбор связанной реализации](symbols-1271.md#sym-1270269)

<a id="sym-1271370"></a>

## UE::Dataflow::FContextCacheElementUStruct::CreateArrayFromElement

Source/Runtime/Dataflow/Core/Public/Dataflow/DataflowContextCache.h, строка 602 · prototype

```
TUniquePtr<FContextCacheElementBase> UE::Dataflow::FContextCacheElementUStruct::CreateArrayFromElement(const IContextCacheStore & Context,const FProperty * InProperty,const FGuid & InNodeGuid,uint32 InNodeHash,const FTimestamp & InTimestamp) const
```

[Разбор связанной реализации](symbols-1271.md#sym-1270270)

<a id="sym-1271371"></a>

## UE::Dataflow::FContextCacheElementUStruct::CreateArrayFromElementAndAppend

Source/Runtime/Dataflow/Core/Public/Dataflow/DataflowContextCache.h, строка 603 · prototype

```
TUniquePtr<FContextCacheElementBase> UE::Dataflow::FContextCacheElementUStruct::CreateArrayFromElementAndAppend(const TArray<const FContextCacheElementBase * > & DereferencedElements,const IContextCacheStore & Context,const FProperty * InProperty,const FGuid & InNodeGuid,uint32 InNodeHash,const FTimestamp & InTimestamp) const
```

[Разбор связанной реализации](symbols-1271.md#sym-1270271)

<a id="sym-1271372"></a>

## UE::Dataflow::FContextCacheElementUStruct::AppendArrayElements

Source/Runtime/Dataflow/Core/Public/Dataflow/DataflowContextCache.h, строка 604 · prototype

```
TUniquePtr<FContextCacheElementBase> UE::Dataflow::FContextCacheElementUStruct::AppendArrayElements(const TArray<const FContextCacheElementBase * > & DereferencedElements,const IContextCacheStore & Context,const FProperty * InProperty,const FGuid & InNodeGuid,uint32 InNodeHash,const FTimestamp & InTimestamp) const
```

[Разбор связанной реализации](symbols-1271.md#sym-1270272)

<a id="sym-1271373"></a>

## UE::Dataflow::FContextCacheElementUStruct::GetConstStructView

Source/Runtime/Dataflow/Core/Public/Dataflow/DataflowContextCache.h, строка 607 · prototype

```
FConstStructView UE::Dataflow::FContextCacheElementUStruct::GetConstStructView(const IContextCacheStore & Context) const
```

[Разбор связанной реализации](symbols-1271.md#sym-1270273)

Комментарий исходника

```
Get the matching const struct view if available, otherwise return an invalid one
```

<a id="sym-1271374"></a>

## UE::Dataflow::FContextCacheElementUStruct::Clone

Source/Runtime/Dataflow/Core/Public/Dataflow/DataflowContextCache.h, строка 609 · prototype

```
TUniquePtr<FContextCacheElementBase> UE::Dataflow::FContextCacheElementUStruct::Clone(const IContextCacheStore & Context) const
```

[Разбор связанной реализации](symbols-1271.md#sym-1270274)

<a id="sym-1271375"></a>

## UE::Dataflow::FContextCacheElementUStruct::AddReferencedObjects

Source/Runtime/Dataflow/Core/Public/Dataflow/DataflowContextCache.h, строка 612 · prototype

```
void UE::Dataflow::FContextCacheElementUStruct::AddReferencedObjects(FReferenceCollector & Collector)
```

[Разбор связанной реализации](symbols-1271.md#sym-1270275)

Комментарий исходника

```
~ Begin FGCObject interface
```

<a id="sym-1271376"></a>

## UE::Dataflow::FContextCacheElementUStruct::GetReferencerName

Source/Runtime/Dataflow/Core/Public/Dataflow/DataflowContextCache.h, строка 613 · prototype

```
FString UE::Dataflow::FContextCacheElementUStruct::GetReferencerName() const
```

[Разбор связанной реализации](symbols-1271.md#sym-1270276)

<a id="sym-1271377"></a>

## UE::Dataflow::FContextCacheElementUStructArray::FContextCacheElementUStructArray

Source/Runtime/Dataflow/Core/Public/Dataflow/DataflowContextCache.h, строка 625 · function

```
UE::Dataflow::FContextCacheElementUStructArray::FContextCacheElementUStructArray(FGuid InNodeGuid,const FProperty * InProperty,const FConstStructArrayView & InStructArrayView,uint32 InNodeHash,FTimestamp Timestamp)
```

AST · строки 625–628

```
626 Инициализирует — : FContextCacheElementBase(EType::CacheElementUStructArray, InNodeGuid, InProperty, InNodeHash, Timestamp) , InstancedStructArray(InStructArrayView)
628 Пустое тело функции.
```

<a id="sym-1271378"></a>

## UE::Dataflow::FContextCacheElementUStructArray::FContextCacheElementUStructArray

Source/Runtime/Dataflow/Core/Public/Dataflow/DataflowContextCache.h, строка 631 · function

```
UE::Dataflow::FContextCacheElementUStructArray::FContextCacheElementUStructArray(FGuid InNodeGuid,const FProperty * InProperty,const FConstStructView & InStructView,uint32 InNodeHash,FTimestamp Timestamp)
```

AST · строки 631–634

```
632 Инициализирует — : FContextCacheElementBase(EType::CacheElementUStructArray, InNodeGuid, InProperty, InNodeHash, Timestamp) , InstancedStructArray(InStructView)
634 Пустое тело функции.
```

<a id="sym-1271379"></a>

## UE::Dataflow::FContextCacheElementUStructArray::FContextCacheElementUStructArray

Source/Runtime/Dataflow/Core/Public/Dataflow/DataflowContextCache.h, строка 635 · function

```
UE::Dataflow::FContextCacheElementUStructArray::FContextCacheElementUStructArray(FGuid InNodeGuid,const FProperty * InProperty,const TArray<FConstStructView> & InStructViews,uint32 InNodeHash,FTimestamp Timestamp)
```

AST · строки 635–638

```
636 Инициализирует — : FContextCacheElementBase(EType::CacheElementUStructArray, InNodeGuid, InProperty, InNodeHash, Timestamp) , InstancedStructArray(InStructViews)
638 Пустое тело функции.
```

<a id="sym-1271380"></a>

## UE::Dataflow::FContextCacheElementUStructArray::FContextCacheElementUStructArray

Source/Runtime/Dataflow/Core/Public/Dataflow/DataflowContextCache.h, строка 641 · function

```
UE::Dataflow::FContextCacheElementUStructArray::FContextCacheElementUStructArray(FGuid InNodeGuid,const FProperty * InProperty,TArray<T> && InStructArray,uint32 InNodeHash,FTimestamp Timestamp)
```

AST · строки 641–646

```
642 Инициализирует — : FContextCacheElementBase(EType::CacheElementUStructArray, InNodeGuid, InProperty, InNodeHash, Timestamp) , InstancedStructArray(Private::GetReflectedScriptStruct<T>())
645 Записывает в InstancedStructArray.Get<T>() значение Forward<TArray<T>>(InStructArray)
```

<a id="sym-1271381"></a>

## UE::Dataflow::FContextCacheElementUStructArray::FContextCacheElementUStructArray

Source/Runtime/Dataflow/Core/Public/Dataflow/DataflowContextCache.h, строка 648 · function

```
UE::Dataflow::FContextCacheElementUStructArray::FContextCacheElementUStructArray(const FContextCacheElementUStructArray & Other)
```

AST · строки 648–650

```
649 Инициализирует — : FContextCacheElementUStructArray(Other.GetNodeGuid(), Other.GetProperty(), Other.GetStructArrayView(), Other.GetNodeHash(), Other.GetTimestamp())
650 Пустое тело функции.
```

<a id="sym-1271382"></a>

## UE::Dataflow::FContextCacheElementUStructArray::~FContextCacheElementUStructArray

Source/Runtime/Dataflow/Core/Public/Dataflow/DataflowContextCache.h, строка 652 · prototype

```
UE::Dataflow::FContextCacheElementUStructArray::~FContextCacheElementUStructArray()
```

Явное объявление · строки 652–652

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-1271383"></a>

## UE::Dataflow::FContextCacheElementUStructArray::GetData

Source/Runtime/Dataflow/Core/Public/Dataflow/DataflowContextCache.h, строка 655 · function

```
const TArray<T> & UE::Dataflow::FContextCacheElementUStructArray::GetData(const IContextCacheStore &,const FProperty *,const TArray<T> &) const
```

Границы Ctags · строки 655–658

```
657 Возвращает InstancedStructArray.Get<T>()
```

<a id="sym-1271384"></a>

## UE::Dataflow::FContextCacheElementUStructArray::GetUntypedData

Source/Runtime/Dataflow/Core/Public/Dataflow/DataflowContextCache.h, строка 660 · prototype

```
const void * UE::Dataflow::FContextCacheElementUStructArray::GetUntypedData(const IContextCacheStore &,const FProperty *) const
```

[Разбор связанной реализации](symbols-1271.md#sym-1270277)

<a id="sym-1271385"></a>

## UE::Dataflow::FContextCacheElementUStructArray::IsArray

Source/Runtime/Dataflow/Core/Public/Dataflow/DataflowContextCache.h, строка 662 · prototype

```
bool UE::Dataflow::FContextCacheElementUStructArray::IsArray(const IContextCacheStore & Context) const
```

[Разбор связанной реализации](symbols-1271.md#sym-1270278)

<a id="sym-1271386"></a>

## UE::Dataflow::FContextCacheElementUStructArray::GetNumArrayElements

Source/Runtime/Dataflow/Core/Public/Dataflow/DataflowContextCache.h, строка 663 · prototype

```
int32 UE::Dataflow::FContextCacheElementUStructArray::GetNumArrayElements(const IContextCacheStore & Context) const
```

[Разбор связанной реализации](symbols-1271.md#sym-1270279)

<a id="sym-1271387"></a>

## UE::Dataflow::FContextCacheElementUStructArray::CreateFromArrayElement

Source/Runtime/Dataflow/Core/Public/Dataflow/DataflowContextCache.h, строка 664 · prototype

```
TUniquePtr<FContextCacheElementBase> UE::Dataflow::FContextCacheElementUStructArray::CreateFromArrayElement(const IContextCacheStore & Context,int32 Index,const FProperty * InProperty,const FGuid & InNodeGuid,uint32 InNodeHash,const FTimestamp & InTimestamp) const
```

[Разбор связанной реализации](symbols-1271.md#sym-1270280)

<a id="sym-1271388"></a>

## UE::Dataflow::FContextCacheElementUStructArray::CreateArrayFromElement

Source/Runtime/Dataflow/Core/Public/Dataflow/DataflowContextCache.h, строка 665 · prototype

```
TUniquePtr<FContextCacheElementBase> UE::Dataflow::FContextCacheElementUStructArray::CreateArrayFromElement(const IContextCacheStore & Context,const FProperty * InProperty,const FGuid & InNodeGuid,uint32 InNodeHash,const FTimestamp & InTimestamp) const
```

[Разбор связанной реализации](symbols-1271.md#sym-1270281)

<a id="sym-1271389"></a>

## UE::Dataflow::FContextCacheElementUStructArray::CreateArrayFromElementAndAppend

Source/Runtime/Dataflow/Core/Public/Dataflow/DataflowContextCache.h, строка 666 · prototype

```
TUniquePtr<FContextCacheElementBase> UE::Dataflow::FContextCacheElementUStructArray::CreateArrayFromElementAndAppend(const TArray<const FContextCacheElementBase * > & DereferencedElements,const IContextCacheStore & Context,const FProperty * InProperty,const FGuid & InNodeGuid,uint32 InNodeHash,const FTimestamp & InTimestamp) const
```

[Разбор связанной реализации](symbols-1271.md#sym-1270282)

<a id="sym-1271390"></a>

## UE::Dataflow::FContextCacheElementUStructArray::AppendArrayElements

Source/Runtime/Dataflow/Core/Public/Dataflow/DataflowContextCache.h, строка 667 · prototype

```
TUniquePtr<FContextCacheElementBase> UE::Dataflow::FContextCacheElementUStructArray::AppendArrayElements(const TArray<const FContextCacheElementBase * > & DereferencedElements,const IContextCacheStore & Context,const FProperty * InProperty,const FGuid & InNodeGuid,uint32 InNodeHash,const FTimestamp & InTimestamp) const
```

[Разбор связанной реализации](symbols-1271.md#sym-1270283)

<a id="sym-1271391"></a>

## UE::Dataflow::FContextCacheElementUStructArray::Clone

Source/Runtime/Dataflow/Core/Public/Dataflow/DataflowContextCache.h, строка 669 · prototype

```
TUniquePtr<FContextCacheElementBase> UE::Dataflow::FContextCacheElementUStructArray::Clone(const IContextCacheStore & Context) const
```

[Разбор связанной реализации](symbols-1271.md#sym-1270284)

<a id="sym-1271392"></a>

## UE::Dataflow::FContextCacheElementUStructArray::AddReferencedObjects

Source/Runtime/Dataflow/Core/Public/Dataflow/DataflowContextCache.h, строка 672 · prototype

```
void UE::Dataflow::FContextCacheElementUStructArray::AddReferencedObjects(FReferenceCollector & Collector)
```

[Разбор связанной реализации](symbols-1271.md#sym-1270285)

Комментарий исходника

```
~ Begin FGCObject interface
```

<a id="sym-1271393"></a>

## UE::Dataflow::FContextCacheElementUStructArray::GetReferencerName

Source/Runtime/Dataflow/Core/Public/Dataflow/DataflowContextCache.h, строка 673 · prototype

```
FString UE::Dataflow::FContextCacheElementUStructArray::GetReferencerName() const
```

[Разбор связанной реализации](symbols-1271.md#sym-1270286)

<a id="sym-1271394"></a>

## UE::Dataflow::FContextCacheElementUStructArray::GetStructArrayView

Source/Runtime/Dataflow/Core/Public/Dataflow/DataflowContextCache.h, строка 677 · prototype

```
FConstStructArrayView UE::Dataflow::FContextCacheElementUStructArray::GetStructArrayView() const
```

[Разбор связанной реализации](symbols-1271.md#sym-1270287)

<a id="sym-1271395"></a>

## UE::Dataflow::FContextCacheElementUStructArray::FInstancedStructArray::FInstancedStructArray

Source/Runtime/Dataflow/Core/Public/Dataflow/DataflowContextCache.h, строка 682 · prototype

```
UE::Dataflow::FContextCacheElementUStructArray::FInstancedStructArray::FInstancedStructArray(const UScriptStruct * const InScriptStruct)
```

[Разбор связанной реализации](symbols-1271.md#sym-1270288)

<a id="sym-1271396"></a>

## UE::Dataflow::FContextCacheElementUStructArray::FInstancedStructArray::FInstancedStructArray

Source/Runtime/Dataflow/Core/Public/Dataflow/DataflowContextCache.h, строка 683 · prototype

```
UE::Dataflow::FContextCacheElementUStructArray::FInstancedStructArray::FInstancedStructArray(const FConstStructView & StructView)
```

[Разбор связанной реализации](symbols-1271.md#sym-1270289)

<a id="sym-1271397"></a>

## UE::Dataflow::FContextCacheElementUStructArray::FInstancedStructArray::FInstancedStructArray

Source/Runtime/Dataflow/Core/Public/Dataflow/DataflowContextCache.h, строка 684 · prototype

```
UE::Dataflow::FContextCacheElementUStructArray::FInstancedStructArray::FInstancedStructArray(const TArray<FConstStructView> & StructViews)
```

[Разбор связанной реализации](symbols-1271.md#sym-1270290)

<a id="sym-1271398"></a>

## UE::Dataflow::FContextCacheElementUStructArray::FInstancedStructArray::FInstancedStructArray

Source/Runtime/Dataflow/Core/Public/Dataflow/DataflowContextCache.h, строка 685 · prototype

```
UE::Dataflow::FContextCacheElementUStructArray::FInstancedStructArray::FInstancedStructArray(const FConstStructArrayView & StructArrayView)
```

[Разбор связанной реализации](symbols-1271.md#sym-1270291)

<a id="sym-1271399"></a>

## UE::Dataflow::FContextCacheElementUStructArray::FInstancedStructArray::~FInstancedStructArray

Source/Runtime/Dataflow/Core/Public/Dataflow/DataflowContextCache.h, строка 686 · prototype

```
UE::Dataflow::FContextCacheElementUStructArray::FInstancedStructArray::~FInstancedStructArray()
```

[Разбор связанной реализации](symbols-1271.md#sym-1270292)

<a id="sym-1271400"></a>

## UE::Dataflow::FContextCacheElementUStructArray::FInstancedStructArray::GetStructureSize

Source/Runtime/Dataflow/Core/Public/Dataflow/DataflowContextCache.h, строка 694 · prototype

```
const int32 UE::Dataflow::FContextCacheElementUStructArray::FInstancedStructArray::GetStructureSize() const
```

[Разбор связанной реализации](symbols-1271.md#sym-1270293)

<a id="sym-1271401"></a>

## UE::Dataflow::FContextCacheElementUStructArray::FInstancedStructArray::GetScriptStruct

Source/Runtime/Dataflow/Core/Public/Dataflow/DataflowContextCache.h, строка 696 · prototype

```
const UScriptStruct * UE::Dataflow::FContextCacheElementUStructArray::FInstancedStructArray::GetScriptStruct() const
```

[Разбор связанной реализации](symbols-1271.md#sym-1270294)

<a id="sym-1271402"></a>

## UE::Dataflow::FContextCacheElementUStructArray::FInstancedStructArray::GetScriptViewAt

Source/Runtime/Dataflow/Core/Public/Dataflow/DataflowContextCache.h, строка 698 · prototype

```
FConstStructView UE::Dataflow::FContextCacheElementUStructArray::FInstancedStructArray::GetScriptViewAt(int32 Index) const
```

[Разбор связанной реализации](symbols-1271.md#sym-1270295)

<a id="sym-1271403"></a>

## UE::Dataflow::FContextCacheElementUStructArray::FInstancedStructArray::GetMemory

Source/Runtime/Dataflow/Core/Public/Dataflow/DataflowContextCache.h, строка 700 · prototype

```
const void * UE::Dataflow::FContextCacheElementUStructArray::FInstancedStructArray::GetMemory() const
```

[Разбор связанной реализации](symbols-1271.md#sym-1270296)

<a id="sym-1271404"></a>

## UE::Dataflow::FContextCacheElementUStructArray::FInstancedStructArray::AddReferencedObjects

Source/Runtime/Dataflow/Core/Public/Dataflow/DataflowContextCache.h, строка 702 · prototype

```
void UE::Dataflow::FContextCacheElementUStructArray::FInstancedStructArray::AddReferencedObjects(FReferenceCollector & Collector)
```

[Разбор связанной реализации](symbols-1271.md#sym-1270298)

<a id="sym-1271405"></a>

## UE::Dataflow::FContextCacheElementUStructArray::FInstancedStructArray::AddElements

Source/Runtime/Dataflow/Core/Public/Dataflow/DataflowContextCache.h, строка 705 · prototype

```
void UE::Dataflow::FContextCacheElementUStructArray::FInstancedStructArray::AddElements(const TArray<FConstStructView> & StructViews)
```

[Разбор связанной реализации](symbols-1271.md#sym-1270299)

Комментарий исходника

```
Add elements from other struct views.
```

<a id="sym-1271406"></a>

## UE::Dataflow::FContextCacheElementUStructArray::FInstancedStructArray::AppendElements

Source/Runtime/Dataflow/Core/Public/Dataflow/DataflowContextCache.h, строка 708 · prototype

```
void UE::Dataflow::FContextCacheElementUStructArray::FInstancedStructArray::AppendElements(const TArray<const FInstancedStructArray * > & OtherArrays)
```

[Разбор связанной реализации](symbols-1271.md#sym-1270300)

Комментарий исходника

```
Append arrays from other FInstancedStructArrays
```

<a id="sym-1271407"></a>

## UE::Dataflow::FContextCacheElementUStructArray::FInstancedStructArray::Get

Source/Runtime/Dataflow/Core/Public/Dataflow/DataflowContextCache.h, строка 711 · function

```
const TArray<T> & UE::Dataflow::FContextCacheElementUStructArray::FInstancedStructArray::Get() const
```

Границы Ctags · строки 711–715

```
713 Вызывает check(!ScriptStruct || Private::GetReflectedScriptStruct<T>() == ScriptStruct)
714 Возвращает reinterpret_cast<const TArray<T>&>(*this)
```

<a id="sym-1271408"></a>

## UE::Dataflow::FContextCacheElementUStructArray::FInstancedStructArray::Get

Source/Runtime/Dataflow/Core/Public/Dataflow/DataflowContextCache.h, строка 718 · function

```
TArray<T> & UE::Dataflow::FContextCacheElementUStructArray::FInstancedStructArray::Get()
```

Границы Ctags · строки 718–722

```
720 Вызывает check(!ScriptStruct || Private::GetReflectedScriptStruct<T>() == ScriptStruct)
721 Возвращает reinterpret_cast<TArray<T>&>(*this)
```

<a id="sym-1271409"></a>

## UE::Dataflow::FContextCacheElementUStructArray::FInstancedStructArray::InitFromRawData

Source/Runtime/Dataflow/Core/Public/Dataflow/DataflowContextCache.h, строка 724 · prototype

```
void UE::Dataflow::FContextCacheElementUStructArray::FInstancedStructArray::InitFromRawData(const void * Data,const int32 Num)
```

[Разбор связанной реализации](symbols-1271.md#sym-1270297)

<a id="sym-1271410"></a>

## UE::Dataflow::FContextCacheElementBase::GetTypedData

Source/Runtime/Dataflow/Core/Public/Dataflow/DataflowContextCache.h, строка 734 · function

```
const T & UE::Dataflow::FContextCacheElementBase::GetTypedData(const IContextCacheStore & Context,const FProperty * PropertyIn,const T & Default) const
```

Границы Ctags · строки 734–788

```
737 Если (Type == EType::CacheElementTyped)
739   Если (!TIsUObjectPtrElement<T>::Value)
741     Возвращает static_cast<const TContextCacheElement<T>&>(*this).GetData(Context, PropertyIn, Default)
744 Если (Type == EType::CacheElementReference)
746   Возвращает static_cast<const FContextCacheElementReference&>(*this).GetData(Context, PropertyIn, Default)
748 Если (Type == EType::CacheElementNull)
750   Возвращает Default
752 Если (Type == EType::CacheElementUObjectArray)
754   Если (TIsTArray<T>::Value)
756     Если (TIsUObjectPtrElement<typename T::ElementType>::Value)
758       Возвращает static_cast<const TContextCacheElementUObjectArray<typename T::ElementType>&>(*this).GetData(Context, PropertyIn, Default)
762 Если (Type == EType::CacheElementUObject)
764   Если (TIsUObjectPtrElement<T>::Value)
766     Возвращает static_cast<const TContextCacheElementUObject<T>&>(*this).GetData(Context, PropertyIn, Default)
769 Если (Type == EType::CacheElementUStructArray)
771   Если (TIsTArray<T>::Value)
773     Если (TIsReflectedStruct<typename T::ElementType>::Value)
775       Возвращает static_cast<const FContextCacheElementUStructArray&>(*this).GetData<typename T::ElementType>(Context, PropertyIn, Default)
779 Если (Type == EType::CacheElementUStruct)
781   Если (TIsReflectedStruct<T>::Value)
783     Возвращает static_cast<const FContextCacheElementUStruct&>(*this).GetData<T>(Context, PropertyIn, Default)
786 Вызывает check(false)
787 Возвращает Default
```

<a id="sym-1271411"></a>

## UE::Dataflow::FContextCache::Serialize

Source/Runtime/Dataflow/Core/Public/Dataflow/DataflowContextCache.h, строка 792 · prototype

```
void UE::Dataflow::FContextCache::Serialize(FArchive & Ar)
```

[Разбор связанной реализации](symbols-1271.md#sym-1270995)

<a id="sym-1271412"></a>

## UE::Dataflow::FContextCacheElementBase::CreateReference

Source/Runtime/Dataflow/Core/Public/Dataflow/DataflowContextCache.h, строка 798 · function

```
TUniquePtr<FContextCacheElementBase> UE::Dataflow::FContextCacheElementBase::CreateReference(FContextCacheKey InReferenceDataKey) const
```

AST · строки 798–801

```
800 Возвращает MakeUnique<FContextCacheElementReference>(GetNodeGuid(), GetProperty(), InReferenceDataKey, GetNodeHash(), GetTimestamp())
```

<a id="sym-1271413"></a>

## UE::Dataflow::TContextCacheElement::GetData

Source/Runtime/Dataflow/Core/Public/Dataflow/DataflowContextCache.h, строка 804 · function

```
const T & UE::Dataflow::TContextCacheElement::GetData(const IContextCacheStore & Context,const FProperty * PropertyIn,const T & Default) const
```

Границы Ctags · строки 804–807

```
806 Возвращает Data
```

<a id="sym-1271414"></a>

## UE::Dataflow::TContextCacheElement::Clone

Source/Runtime/Dataflow/Core/Public/Dataflow/DataflowContextCache.h, строка 810 · function

```
TUniquePtr<FContextCacheElementBase> UE::Dataflow::TContextCacheElement::Clone(const IContextCacheStore & Context) const
```

AST · строки 810–813

```
812 Возвращает MakeUnique<TContextCacheElement<T>>(*this)
```

<a id="sym-1271415"></a>

## UE::Dataflow::FContextCacheElementReference::GetData

Source/Runtime/Dataflow/Core/Public/Dataflow/DataflowContextCache.h, строка 816 · function

```
const T & UE::Dataflow::FContextCacheElementReference::GetData(const IContextCacheStore & Context,const FProperty * InProperty,const T & Default) const
```

Границы Ctags · строки 816–823

```
818 Если (const TUniquePtr<FContextCacheElementBase>* Cache = Context.FindCacheElement(DataKey))
820   Возвращает (*Cache)->GetTypedData<T>(Context, InProperty, Default)
822 Возвращает Default
```

<a id="sym-1271416"></a>

## UE::Dataflow::TContextCacheElementUObject::Clone

Source/Runtime/Dataflow/Core/Public/Dataflow/DataflowContextCache.h, строка 826 · function

```
TUniquePtr<FContextCacheElementBase> UE::Dataflow::TContextCacheElementUObject::Clone(const IContextCacheStore & Context) const
```

AST · строки 826–829

```
828 Возвращает MakeUnique<TContextCacheElementUObject<T>>(*this)
```

<a id="sym-1271417"></a>

## UE::Dataflow::TContextCacheElementUObjectArray::Clone

Source/Runtime/Dataflow/Core/Public/Dataflow/DataflowContextCache.h, строка 832 · function

```
TUniquePtr<FContextCacheElementBase> UE::Dataflow::TContextCacheElementUObjectArray::Clone(const IContextCacheStore & Context) const
```

AST · строки 832–835

```
834 Возвращает MakeUnique<TContextCacheElementUObjectArray<T>>(*this)
```

<a id="sym-1271418"></a>

## UE::Dataflow::FContextValue::FContextValue

Source/Runtime/Dataflow/Core/Public/Dataflow/DataflowContextCache.h, строка 842 · prototype

```
UE::Dataflow::FContextValue::FContextValue(IContextCacheStore & InContext,FContextCacheKey InCacheKey)
```

[Разбор связанной реализации](symbols-1271.md#sym-1270301)

<a id="sym-1271419"></a>

## UE::Dataflow::FContextValue::FContextValue

Source/Runtime/Dataflow/Core/Public/Dataflow/DataflowContextCache.h, строка 843 · prototype

```
UE::Dataflow::FContextValue::FContextValue(IContextCacheStore & InContext,TUniquePtr<FContextCacheElementBase> && InCacheElement)
```

[Разбор связанной реализации](symbols-1271.md#sym-1270302)

<a id="sym-1271420"></a>

## UE::Dataflow::FContextValue::Num

Source/Runtime/Dataflow/Core/Public/Dataflow/DataflowContextCache.h, строка 845 · prototype

```
int32 UE::Dataflow::FContextValue::Num() const
```

[Разбор связанной реализации](symbols-1271.md#sym-1270303)

<a id="sym-1271421"></a>

## UE::Dataflow::FContextValue::IsArray

Source/Runtime/Dataflow/Core/Public/Dataflow/DataflowContextCache.h, строка 846 · prototype

```
bool UE::Dataflow::FContextValue::IsArray() const
```

[Разбор связанной реализации](symbols-1271.md#sym-1270304)

<a id="sym-1271422"></a>

## UE::Dataflow::FContextValue::GetAt

Source/Runtime/Dataflow/Core/Public/Dataflow/DataflowContextCache.h, строка 847 · prototype

```
FContextValue UE::Dataflow::FContextValue::GetAt(int32 Index) const
```

[Разбор связанной реализации](symbols-1271.md#sym-1270305)

<a id="sym-1271423"></a>

## UE::Dataflow::FContextValue::ToArray

Source/Runtime/Dataflow/Core/Public/Dataflow/DataflowContextCache.h, строка 848 · prototype

```
FContextValue UE::Dataflow::FContextValue::ToArray() const
```

[Разбор связанной реализации](symbols-1271.md#sym-1270306)

<a id="sym-1271424"></a>

## UE::Dataflow::FContextValue::MakeArray

Source/Runtime/Dataflow/Core/Public/Dataflow/DataflowContextCache.h, строка 850 · prototype

```
FContextValue UE::Dataflow::FContextValue::MakeArray(IContextCacheStore & InContext,const TArray<const FContextValue> & Elements)
```

[Разбор связанной реализации](symbols-1271.md#sym-1270307)

Комментарий исходника

```
Warning: no checking will be done to verify that Elements can be appended to the array for strongly typed TContextCacheElement arrays and elements. It is assumed they can be cast to the correct type.
```

<a id="sym-1271425"></a>

## UE::Dataflow::FContextValue::AppendArrays

Source/Runtime/Dataflow/Core/Public/Dataflow/DataflowContextCache.h, строка 852 · prototype

```
FContextValue UE::Dataflow::FContextValue::AppendArrays(IContextCacheStore & InContext,const TArray<const FContextValue> & ArrayElements)
```

[Разбор связанной реализации](symbols-1271.md#sym-1270308)

Комментарий исходника

```
Warning: no checking will be done to verify that Elements can be appended to the array for strongly typed TContextCacheElement arrays and elements. It is assumed they can be cast to the correct type.
```

<a id="sym-1271426"></a>

## UE::Dataflow::FContextValue::GetConstStructView

Source/Runtime/Dataflow/Core/Public/Dataflow/DataflowContextCache.h, строка 854 · prototype

```
FConstStructView UE::Dataflow::FContextValue::GetConstStructView() const
```

[Разбор связанной реализации](symbols-1271.md#sym-1270309)

<a id="sym-1271427"></a>

## UE::Dataflow::FContextValue::GetInstancedStruct

Source/Runtime/Dataflow/Core/Public/Dataflow/DataflowContextCache.h, строка 855 · prototype

```
FInstancedStruct UE::Dataflow::FContextValue::GetInstancedStruct() const
```

[Разбор связанной реализации](symbols-1271.md#sym-1270310)

<a id="sym-1271428"></a>

## UE::Dataflow::FContextValue::GetTypedStructPtr

Source/Runtime/Dataflow/Core/Public/Dataflow/DataflowContextCache.h, строка 858 · function

```
const T * UE::Dataflow::FContextValue::GetTypedStructPtr() const
```

AST · строки 858–861

```
860 Возвращает GetConstStructView().GetPtr<T>()
```

<a id="sym-1271429"></a>

## UE::Dataflow::FContextValue::GetTypedInstancedStruct

Source/Runtime/Dataflow/Core/Public/Dataflow/DataflowContextCache.h, строка 864 · function

```
const TInstancedStruct<T> UE::Dataflow::FContextValue::GetTypedInstancedStruct() const
```

AST · строки 864–873

```
866 Объявляет — TInstancedStruct<T> OutInstancedStruct;
867 Объявляет — FConstStructView StructView = GetConstStructView();
868 Если (StructView.IsValid())
870   Вызывает OutInstancedStruct.InitializeAsScriptStruct(StructView.GetScriptStruct(), StructView.GetMemory())
872 Возвращает OutInstancedStruct
```

<a id="sym-1271430"></a>

## UE::Dataflow::FContextValue::GetCacheEntry

Source/Runtime/Dataflow/Core/Public/Dataflow/DataflowContextCache.h, строка 876 · prototype

```
const FContextCacheElementBase * UE::Dataflow::FContextValue::GetCacheEntry() const
```

[Разбор связанной реализации](symbols-1271.md#sym-1270311)

<a id="sym-1271431"></a>

## UE::Dataflow::FContextValue::GetCacheEntryPrivate

Source/Runtime/Dataflow/Core/Public/Dataflow/DataflowContextCache.h, строка 881 · prototype

```
const FContextCacheElementBase * UE::Dataflow::FContextValue::GetCacheEntryPrivate() const
```

[Разбор связанной реализации](symbols-1271.md#sym-1270312)

<a id="sym-1271432"></a>

## operator <<

Source/Runtime/Dataflow/Core/Public/Dataflow/DataflowContextCache.h, строка 889 · prototype

```
FArchive & operator <<(FArchive & Ar,UE::Dataflow::FTimestamp & ValueIn)
```

[Разбор связанной реализации](symbols-1271.md#sym-1270313)

<a id="sym-1271433"></a>

## operator <<

Source/Runtime/Dataflow/Core/Public/Dataflow/DataflowContextCache.h, строка 890 · prototype

```
FArchive & operator <<(FArchive & Ar,UE::Dataflow::FContextCache & ValueIn)
```

[Разбор связанной реализации](symbols-1271.md#sym-1270314)

<a id="sym-1271434"></a>

## UE::Dataflow::FContextCacheData::FContextCacheData

Source/Runtime/Dataflow/Core/Public/Dataflow/DataflowContextCachingFactory.h, строка 16 · function

```
UE::Dataflow::FContextCacheData::FContextCacheData(FName InType,FGuid InNodeGuid,FContextCacheElementBase * InData,uint32 InNodeHash,FTimestamp InTimestamp)
```

AST · строки 16–17

```
17 Инициализирует — : Type(InType), NodeGuid(InNodeGuid), Data(InData), NodeHash(InNodeHash), Timestamp(InTimestamp)
17 Пустое тело функции.
```

<a id="sym-1271435"></a>

## UE::Dataflow::FContextCachingFactory::FContextCachingFactory

Source/Runtime/Dataflow/Core/Public/Dataflow/DataflowContextCachingFactory.h, строка 36 · function

```
UE::Dataflow::FContextCachingFactory::FContextCachingFactory()
```

AST · строки 36–36

```
36 Пустое тело функции.
```

<a id="sym-1271436"></a>

## UE::Dataflow::FContextCachingFactory::~FContextCachingFactory

Source/Runtime/Dataflow/Core/Public/Dataflow/DataflowContextCachingFactory.h, строка 39 · function

```
UE::Dataflow::FContextCachingFactory::~FContextCachingFactory()
```

AST · строки 39–39

```
39 Операция — delete Instance
```

<a id="sym-1271437"></a>

## UE::Dataflow::FContextCachingFactory::GetInstance

Source/Runtime/Dataflow/Core/Public/Dataflow/DataflowContextCachingFactory.h, строка 41 · function

```
FContextCachingFactory * UE::Dataflow::FContextCachingFactory::GetInstance()
```

AST · строки 41–48

```
43 Если (!Instance)
45   Записывает в Instance значение new FContextCachingFactory()
47 Возвращает Instance
```

<a id="sym-1271438"></a>

## UE::Dataflow::FContextCachingFactory::RegisterSerializeFunction

Source/Runtime/Dataflow/Core/Public/Dataflow/DataflowContextCachingFactory.h, строка 50 · prototype

```
UE_API void UE::Dataflow::FContextCachingFactory::RegisterSerializeFunction(const FName & Type,FSerializeFunction InSerializeFunc)
```

[Разбор связанной реализации](symbols-1271.md#sym-1270316)

<a id="sym-1271439"></a>

## UE::Dataflow::FContextCachingFactory::GetTypedElement

Source/Runtime/Dataflow/Core/Public/Dataflow/DataflowContextCachingFactory.h, строка 53 · function

```
const T & UE::Dataflow::FContextCachingFactory::GetTypedElement(const FContextCacheElementBase * InElement,const T & Default)
```

Границы Ctags · строки 53–63

```
56 Если (InElement && InElement->GetType() == FContextCacheElementBase::EType::CacheElementTyped)
59   Объявляет — const TContextCacheElement<T>* TypedElement = static_cast<const TContextCacheElement<T>*>(InElement);
60   Возвращает TypedElement->GetDataDirect()
62 Возвращает Default
```

<a id="sym-1271440"></a>

## UE::Dataflow::FContextCachingFactory::NewTypedElement

Source/Runtime/Dataflow/Core/Public/Dataflow/DataflowContextCachingFactory.h, строка 66 · function

```
FContextCacheElementBase * UE::Dataflow::FContextCachingFactory::NewTypedElement(T && Data)
```

AST · строки 66–69

```
68 Возвращает new TContextCacheElement<T>(FGuid(), (FProperty*)nullptr, MoveTemp(Data), (uint32)0, FTimestamp::Invalid)
```

<a id="sym-1271441"></a>

## UE::Dataflow::FContextCachingFactory::Serialize

Source/Runtime/Dataflow/Core/Public/Dataflow/DataflowContextCachingFactory.h, строка 72 · prototype

```
UE_API FContextCacheElementBase * UE::Dataflow::FContextCachingFactory::Serialize(FArchive & Ar,FContextCacheData && Data)
```

[Разбор связанной реализации](symbols-1271.md#sym-1270317)

<a id="sym-1271442"></a>

## UE::Dataflow::FContextCachingFactory::Contains

Source/Runtime/Dataflow/Core/Public/Dataflow/DataflowContextCachingFactory.h, строка 74 · function

```
bool UE::Dataflow::FContextCachingFactory::Contains(FName InType) const
```

Возвращает результат CachingMap.Contains с аргументами InType. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 74–74

```
74 Возвращает CachingMap.Contains(InType)
```

<a id="sym-1271443"></a>

## UE::Dataflow::FContextEvaluator::FEvaluationEntry::operator ==

Source/Runtime/Dataflow/Core/Public/Dataflow/DataflowContextEvaluator.h, строка 45 · function

```
bool UE::Dataflow::FContextEvaluator::FEvaluationEntry::operator ==(const FEvaluationEntry & Other) const
```

Результат определяет оператор == для левого операнда Id и правого операнда Other.Id.

AST · строки 45–48

```
47 Возвращает Id == Other.Id
```

<a id="sym-1271444"></a>

## UE::Dataflow::FContextEvaluator::FEvaluationEntry::operator ==

Source/Runtime/Dataflow/Core/Public/Dataflow/DataflowContextEvaluator.h, строка 49 · function

```
bool UE::Dataflow::FContextEvaluator::FEvaluationEntry::operator ==(const FNodeId & Other) const
```

AST · строки 49–52

```
51 Возвращает (Id == Other)
```

<a id="sym-1271445"></a>

## UE::Dataflow::FContextEvaluator::FEvaluationEntry::ToString

Source/Runtime/Dataflow/Core/Public/Dataflow/DataflowContextEvaluator.h, строка 54 · prototype

```
FString UE::Dataflow::FContextEvaluator::FEvaluationEntry::ToString() const
```

[Разбор связанной реализации](symbols-1271.md#sym-1270333)

<a id="sym-1271446"></a>

## UE::Dataflow::FContextEvaluator::FContextEvaluator

Source/Runtime/Dataflow/Core/Public/Dataflow/DataflowContextEvaluator.h, строка 57 · function

```
UE::Dataflow::FContextEvaluator::FContextEvaluator(FContext & InOwningContext)
```

AST · строки 57–60

```
58 Инициализирует — : OwningContext(InOwningContext)
59 Пустое тело функции.
```

<a id="sym-1271447"></a>

## UE::Dataflow::FContextEvaluator::ScheduleNodeEvaluation

Source/Runtime/Dataflow/Core/Public/Dataflow/DataflowContextEvaluator.h, строка 62 · prototype

```
void UE::Dataflow::FContextEvaluator::ScheduleNodeEvaluation(const FDataflowNode & Node,FOnPostEvaluationFunction OnPostEvaluation)
```

[Разбор связанной реализации](symbols-1271.md#sym-1270319)

<a id="sym-1271448"></a>

## UE::Dataflow::FContextEvaluator::ScheduleOutputEvaluation

Source/Runtime/Dataflow/Core/Public/Dataflow/DataflowContextEvaluator.h, строка 63 · prototype

```
void UE::Dataflow::FContextEvaluator::ScheduleOutputEvaluation(const FDataflowOutput & Output,FOnPostEvaluationFunction OnPostEvaluation)
```

[Разбор связанной реализации](symbols-1271.md#sym-1270320)

<a id="sym-1271449"></a>

## UE::Dataflow::FContextEvaluator::Process

Source/Runtime/Dataflow/Core/Public/Dataflow/DataflowContextEvaluator.h, строка 65 · prototype

```
void UE::Dataflow::FContextEvaluator::Process()
```

[Разбор связанной реализации](symbols-1271.md#sym-1270328)

<a id="sym-1271450"></a>

## UE::Dataflow::FContextEvaluator::Cancel

Source/Runtime/Dataflow/Core/Public/Dataflow/DataflowContextEvaluator.h, строка 66 · prototype

```
void UE::Dataflow::FContextEvaluator::Cancel()
```

[Разбор связанной реализации](symbols-1271.md#sym-1270323)

<a id="sym-1271451"></a>

## UE::Dataflow::FContextEvaluator::GetStats

Source/Runtime/Dataflow/Core/Public/Dataflow/DataflowContextEvaluator.h, строка 67 · prototype

```
void UE::Dataflow::FContextEvaluator::GetStats(int32 & OutNumPendingTasks,int32 & OutNumRunningTasks,int32 & OutNumCompletedTasks) const
```

[Разбор связанной реализации](symbols-1271.md#sym-1270327)

<a id="sym-1271452"></a>

## UE::Dataflow::FContextEvaluator::GetNumPendingTasks

Source/Runtime/Dataflow/Core/Public/Dataflow/DataflowContextEvaluator.h, строка 69 · function

```
int32 UE::Dataflow::FContextEvaluator::GetNumPendingTasks() const
```

Возвращает результат PendingEvaluationEntries.Num без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 69–69

```
69 Возвращает PendingEvaluationEntries.Num()
```

<a id="sym-1271453"></a>

## UE::Dataflow::FContextEvaluator::GetNumRunningTasks

Source/Runtime/Dataflow/Core/Public/Dataflow/DataflowContextEvaluator.h, строка 70 · function

```
int32 UE::Dataflow::FContextEvaluator::GetNumRunningTasks() const
```

Возвращает результат RunningTasks.Num без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 70–70

```
70 Возвращает RunningTasks.Num()
```

<a id="sym-1271454"></a>

## UE::Dataflow::FContextEvaluator::GetNumCompletedTasks

Source/Runtime/Dataflow/Core/Public/Dataflow/DataflowContextEvaluator.h, строка 71 · function

```
int32 UE::Dataflow::FContextEvaluator::GetNumCompletedTasks() const
```

Возвращает результат CompletedTasks.Num без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 71–71

```
71 Возвращает CompletedTasks.Num()
```

<a id="sym-1271455"></a>

## UE::Dataflow::FContextEvaluator::IsScheduledOrRunning

Source/Runtime/Dataflow/Core/Public/Dataflow/DataflowContextEvaluator.h, строка 74 · prototype

```
bool UE::Dataflow::FContextEvaluator::IsScheduledOrRunning(const FNodeId & Id) const
```

[Разбор связанной реализации](symbols-1271.md#sym-1270322)

<a id="sym-1271456"></a>

## UE::Dataflow::FContextEvaluator::FindInvalidUpstreamNodes

Source/Runtime/Dataflow/Core/Public/Dataflow/DataflowContextEvaluator.h, строка 76 · prototype

```
void UE::Dataflow::FContextEvaluator::FindInvalidUpstreamNodes(const FDataflowNode & Node,TArray<const FDataflowNode * > & OutInvalidUpstreamNodes)
```

[Разбор связанной реализации](symbols-1271.md#sym-1270324)

<a id="sym-1271457"></a>

## UE::Dataflow::FContextEvaluator::ShouldRunOnGameThread

Source/Runtime/Dataflow/Core/Public/Dataflow/DataflowContextEvaluator.h, строка 77 · prototype

```
bool UE::Dataflow::FContextEvaluator::ShouldRunOnGameThread(const FDataflowNode & Node)
```

[Разбор связанной реализации](symbols-1271.md#sym-1270325)

<a id="sym-1271458"></a>

## UE::Dataflow::FContextEvaluator::ScheduleEvaluation

Source/Runtime/Dataflow/Core/Public/Dataflow/DataflowContextEvaluator.h, строка 78 · prototype

```
void UE::Dataflow::FContextEvaluator::ScheduleEvaluation(const FEvaluationEntry & Entry)
```

[Разбор связанной реализации](symbols-1271.md#sym-1270321)

<a id="sym-1271459"></a>

## UE::Dataflow::FContextEvaluator::TryScheduleTask

Source/Runtime/Dataflow/Core/Public/Dataflow/DataflowContextEvaluator.h, строка 80 · prototype

```
bool UE::Dataflow::FContextEvaluator::TryScheduleTask(const FEvaluationEntry & Entry)
```

[Разбор связанной реализации](symbols-1271.md#sym-1270326)

<a id="sym-1271460"></a>

## UE::Dataflow::FContextEvaluator::ScheduleTask

Source/Runtime/Dataflow/Core/Public/Dataflow/DataflowContextEvaluator.h, строка 81 · prototype

```
void UE::Dataflow::FContextEvaluator::ScheduleTask(const FEvaluationEntry & Entry)
```

[Разбор связанной реализации](symbols-1271.md#sym-1270330)

<a id="sym-1271461"></a>

## UE::Dataflow::FContextEvaluator::ClearCompletedTasks

Source/Runtime/Dataflow/Core/Public/Dataflow/DataflowContextEvaluator.h, строка 82 · prototype

```
void UE::Dataflow::FContextEvaluator::ClearCompletedTasks()
```

[Разбор связанной реализации](symbols-1271.md#sym-1270329)

<a id="sym-1271462"></a>

## UE::Dataflow::FDataflowEvaluatorParameters::FDataflowEvaluatorParameters

Source/Runtime/Dataflow/Core/Public/Dataflow/DataflowContextEvaluator.h, строка 92 · function

```
UE::Dataflow::FDataflowEvaluatorParameters::FDataflowEvaluatorParameters(TSharedRef<const FCompiledGraph> InCompiledGraph)
```

AST · строки 92–94

```
93 Инициализирует — : CompiledGraph(InCompiledGraph)
94 Пустое тело функции.
```

<a id="sym-1271463"></a>

## UE::Dataflow::IDataflowEvaluator::~IDataflowEvaluator

Source/Runtime/Dataflow/Core/Public/Dataflow/DataflowContextEvaluator.h, строка 121 · prototype

```
UE::Dataflow::IDataflowEvaluator::~IDataflowEvaluator()
```

Явное объявление · строки 121–121

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-1271464"></a>

## UE::Dataflow::IDataflowEvaluator::Start

Source/Runtime/Dataflow/Core/Public/Dataflow/DataflowContextEvaluator.h, строка 122 · prototype

```
void UE::Dataflow::IDataflowEvaluator::Start(const FDataflowEvaluatorParameters & InParams)
```

Явное объявление · строки 122–122

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1271465"></a>

## UE::Dataflow::IDataflowEvaluator::Cancel

Source/Runtime/Dataflow/Core/Public/Dataflow/DataflowContextEvaluator.h, строка 123 · prototype

```
void UE::Dataflow::IDataflowEvaluator::Cancel()
```

Явное объявление · строки 123–123

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1271466"></a>

## UE::Dataflow::IDataflowEvaluator::IsRunning

Source/Runtime/Dataflow/Core/Public/Dataflow/DataflowContextEvaluator.h, строка 125 · prototype

```
bool UE::Dataflow::IDataflowEvaluator::IsRunning() const
```

Явное объявление · строки 125–125

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1271467"></a>

## UE::Dataflow::IDataflowEvaluator::GetProgress

Source/Runtime/Dataflow/Core/Public/Dataflow/DataflowContextEvaluator.h, строка 126 · prototype

```
float UE::Dataflow::IDataflowEvaluator::GetProgress() const
```

Явное объявление · строки 126–126

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1271468"></a>

## UE::Dataflow::IDataflowEvaluator::GetProgressMessage

Source/Runtime/Dataflow/Core/Public/Dataflow/DataflowContextEvaluator.h, строка 127 · prototype

```
FText UE::Dataflow::IDataflowEvaluator::GetProgressMessage() const
```

Явное объявление · строки 127–127

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1271469"></a>

## UE::Dataflow::FThreadSafeProgressTracker::GetProgress

Source/Runtime/Dataflow/Core/Public/Dataflow/DataflowContextEvaluator.h, строка 138 · prototype

```
float UE::Dataflow::FThreadSafeProgressTracker::GetProgress() const
```

[Разбор связанной реализации](symbols-1271.md#sym-1270334)

<a id="sym-1271470"></a>

## UE::Dataflow::FThreadSafeProgressTracker::GetProgressMessage

Source/Runtime/Dataflow/Core/Public/Dataflow/DataflowContextEvaluator.h, строка 139 · prototype

```
FText UE::Dataflow::FThreadSafeProgressTracker::GetProgressMessage() const
```

[Разбор связанной реализации](symbols-1271.md#sym-1270335)

<a id="sym-1271471"></a>

## UE::Dataflow::FThreadSafeProgressTracker::SetProgress

Source/Runtime/Dataflow/Core/Public/Dataflow/DataflowContextEvaluator.h, строка 141 · prototype

```
void UE::Dataflow::FThreadSafeProgressTracker::SetProgress(float InCurrent,float InTotal,FName InNodeName)
```

[Разбор связанной реализации](symbols-1271.md#sym-1270336)

<a id="sym-1271472"></a>

## UE::Dataflow::FThreadSafeProgressTracker::SetProgress

Source/Runtime/Dataflow/Core/Public/Dataflow/DataflowContextEvaluator.h, строка 142 · prototype

```
void UE::Dataflow::FThreadSafeProgressTracker::SetProgress(float InProgress,FName InNodeName)
```

[Разбор связанной реализации](symbols-1271.md#sym-1270337)

<a id="sym-1271473"></a>

## UE::Dataflow::FThreadSafeProgressTracker::AddProgress

Source/Runtime/Dataflow/Core/Public/Dataflow/DataflowContextEvaluator.h, строка 143 · prototype

```
void UE::Dataflow::FThreadSafeProgressTracker::AddProgress(float InProgressDelta,FName InNodeName)
```

[Разбор связанной реализации](symbols-1271.md#sym-1270338)

<a id="sym-1271474"></a>

## UE::Dataflow::FDataflowDirectEvaluator::FDataflowDirectEvaluator

Source/Runtime/Dataflow/Core/Public/Dataflow/DataflowContextEvaluator.h, строка 159 · prototype

```
UE_API UE::Dataflow::FDataflowDirectEvaluator::FDataflowDirectEvaluator(FContext & InOwningContext)
```

[Разбор связанной реализации](symbols-1271.md#sym-1270339)

<a id="sym-1271475"></a>

## UE::Dataflow::FDataflowDirectEvaluator::~FDataflowDirectEvaluator

Source/Runtime/Dataflow/Core/Public/Dataflow/DataflowContextEvaluator.h, строка 160 · prototype

```
UE::Dataflow::FDataflowDirectEvaluator::~FDataflowDirectEvaluator()
```

Явное объявление · строки 160–160

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-1271476"></a>

## UE::Dataflow::FDataflowDirectEvaluator::Start

Source/Runtime/Dataflow/Core/Public/Dataflow/DataflowContextEvaluator.h, строка 163 · prototype

```
UE_API void UE::Dataflow::FDataflowDirectEvaluator::Start(const FDataflowEvaluatorParameters & StartParams)
```

[Разбор связанной реализации](symbols-1271.md#sym-1270340)

Комментарий исходника

```
~ Begin IDataflowEvaluator interface
```

<a id="sym-1271477"></a>

## UE::Dataflow::FDataflowDirectEvaluator::Cancel

Source/Runtime/Dataflow/Core/Public/Dataflow/DataflowContextEvaluator.h, строка 164 · prototype

```
UE_API void UE::Dataflow::FDataflowDirectEvaluator::Cancel()
```

[Разбор связанной реализации](symbols-1271.md#sym-1270341)

<a id="sym-1271478"></a>

## UE::Dataflow::FDataflowDirectEvaluator::IsRunning

Source/Runtime/Dataflow/Core/Public/Dataflow/DataflowContextEvaluator.h, строка 165 · prototype

```
UE_API bool UE::Dataflow::FDataflowDirectEvaluator::IsRunning() const
```

[Разбор связанной реализации](symbols-1271.md#sym-1270342)

<a id="sym-1271479"></a>

## UE::Dataflow::FDataflowDirectEvaluator::GetProgress

Source/Runtime/Dataflow/Core/Public/Dataflow/DataflowContextEvaluator.h, строка 166 · prototype

```
UE_API float UE::Dataflow::FDataflowDirectEvaluator::GetProgress() const
```

[Разбор связанной реализации](symbols-1271.md#sym-1270343)

<a id="sym-1271480"></a>

## UE::Dataflow::FDataflowDirectEvaluator::GetProgressMessage

Source/Runtime/Dataflow/Core/Public/Dataflow/DataflowContextEvaluator.h, строка 167 · prototype

```
UE_API FText UE::Dataflow::FDataflowDirectEvaluator::GetProgressMessage() const
```

[Разбор связанной реализации](symbols-1271.md#sym-1270344)

<a id="sym-1271481"></a>

## UE::Dataflow::FDataflowTickEvaluator::FDataflowTickEvaluator

Source/Runtime/Dataflow/Core/Public/Dataflow/DataflowContextEvaluator.h, строка 186 · prototype

```
UE_API UE::Dataflow::FDataflowTickEvaluator::FDataflowTickEvaluator(FContext & InOwningContext)
```

[Разбор связанной реализации](symbols-1271.md#sym-1270345)

<a id="sym-1271482"></a>

## UE::Dataflow::FDataflowTickEvaluator::~FDataflowTickEvaluator

Source/Runtime/Dataflow/Core/Public/Dataflow/DataflowContextEvaluator.h, строка 187 · prototype

```
UE_API UE::Dataflow::FDataflowTickEvaluator::~FDataflowTickEvaluator()
```

[Разбор связанной реализации](symbols-1271.md#sym-1270346)

<a id="sym-1271483"></a>

## UE::Dataflow::FDataflowTickEvaluator::Start

Source/Runtime/Dataflow/Core/Public/Dataflow/DataflowContextEvaluator.h, строка 190 · prototype

```
UE_API void UE::Dataflow::FDataflowTickEvaluator::Start(const FDataflowEvaluatorParameters & InParams)
```

[Разбор связанной реализации](symbols-1271.md#sym-1270348)

Комментарий исходника

```
~ Begin IDataflowEvaluator interface
```

<a id="sym-1271484"></a>

## UE::Dataflow::FDataflowTickEvaluator::Cancel

Source/Runtime/Dataflow/Core/Public/Dataflow/DataflowContextEvaluator.h, строка 191 · prototype

```
UE_API void UE::Dataflow::FDataflowTickEvaluator::Cancel()
```

[Разбор связанной реализации](symbols-1271.md#sym-1270349)

<a id="sym-1271485"></a>

## UE::Dataflow::FDataflowTickEvaluator::IsRunning

Source/Runtime/Dataflow/Core/Public/Dataflow/DataflowContextEvaluator.h, строка 192 · prototype

```
UE_API bool UE::Dataflow::FDataflowTickEvaluator::IsRunning() const
```

[Разбор связанной реализации](symbols-1271.md#sym-1270350)

<a id="sym-1271486"></a>

## UE::Dataflow::FDataflowTickEvaluator::GetProgress

Source/Runtime/Dataflow/Core/Public/Dataflow/DataflowContextEvaluator.h, строка 193 · prototype

```
UE_API float UE::Dataflow::FDataflowTickEvaluator::GetProgress() const
```

[Разбор связанной реализации](symbols-1271.md#sym-1270351)

<a id="sym-1271487"></a>

## UE::Dataflow::FDataflowTickEvaluator::GetProgressMessage

Source/Runtime/Dataflow/Core/Public/Dataflow/DataflowContextEvaluator.h, строка 194 · prototype

```
UE_API FText UE::Dataflow::FDataflowTickEvaluator::GetProgressMessage() const
```

[Разбор связанной реализации](symbols-1271.md#sym-1270352)

<a id="sym-1271488"></a>

## UE::Dataflow::FDataflowTickEvaluator::Reset

Source/Runtime/Dataflow/Core/Public/Dataflow/DataflowContextEvaluator.h, строка 198 · prototype

```
void UE::Dataflow::FDataflowTickEvaluator::Reset()
```

[Разбор связанной реализации](symbols-1271.md#sym-1270347)

<a id="sym-1271489"></a>

## UE::Dataflow::FDataflowTickEvaluator::Tick

Source/Runtime/Dataflow/Core/Public/Dataflow/DataflowContextEvaluator.h, строка 199 · prototype

```
bool UE::Dataflow::FDataflowTickEvaluator::Tick(float DeltaTime)
```

[Разбор связанной реализации](symbols-1271.md#sym-1270355)

<a id="sym-1271490"></a>

## UE::Dataflow::FDataflowTickEvaluator::OnEvaluationCompleted

Source/Runtime/Dataflow/Core/Public/Dataflow/DataflowContextEvaluator.h, строка 200 · prototype

```
void UE::Dataflow::FDataflowTickEvaluator::OnEvaluationCompleted()
```

[Разбор связанной реализации](symbols-1271.md#sym-1270353)

<a id="sym-1271491"></a>

## UE::Dataflow::FDataflowTickEvaluator::OnEvaluationCanceled

Source/Runtime/Dataflow/Core/Public/Dataflow/DataflowContextEvaluator.h, строка 201 · prototype

```
void UE::Dataflow::FDataflowTickEvaluator::OnEvaluationCanceled()
```

[Разбор связанной реализации](symbols-1271.md#sym-1270354)

<a id="sym-1271492"></a>

## UE::Dataflow::FDataflowTaskGraphEvaluator::FDataflowTaskGraphEvaluator

Source/Runtime/Dataflow/Core/Public/Dataflow/DataflowContextEvaluator.h, строка 237 · prototype

```
UE_API UE::Dataflow::FDataflowTaskGraphEvaluator::FDataflowTaskGraphEvaluator(FContext & InOwningContext)
```

[Разбор связанной реализации](symbols-1271.md#sym-1270356)

<a id="sym-1271493"></a>

## UE::Dataflow::FDataflowTaskGraphEvaluator::~FDataflowTaskGraphEvaluator

Source/Runtime/Dataflow/Core/Public/Dataflow/DataflowContextEvaluator.h, строка 238 · prototype

```
UE::Dataflow::FDataflowTaskGraphEvaluator::~FDataflowTaskGraphEvaluator()
```

Явное объявление · строки 238–238

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-1271494"></a>

## UE::Dataflow::FDataflowTaskGraphEvaluator::Start

Source/Runtime/Dataflow/Core/Public/Dataflow/DataflowContextEvaluator.h, строка 241 · prototype

```
UE_API void UE::Dataflow::FDataflowTaskGraphEvaluator::Start(const FDataflowEvaluatorParameters & InParams)
```

[Разбор связанной реализации](symbols-1271.md#sym-1270357)

Комментарий исходника

```
~ Begin IDataflowEvaluator interface
```

<a id="sym-1271495"></a>

## UE::Dataflow::FDataflowTaskGraphEvaluator::Cancel

Source/Runtime/Dataflow/Core/Public/Dataflow/DataflowContextEvaluator.h, строка 242 · prototype

```
UE_API void UE::Dataflow::FDataflowTaskGraphEvaluator::Cancel()
```

[Разбор связанной реализации](symbols-1271.md#sym-1270360)

<a id="sym-1271496"></a>

## UE::Dataflow::FDataflowTaskGraphEvaluator::IsRunning

Source/Runtime/Dataflow/Core/Public/Dataflow/DataflowContextEvaluator.h, строка 243 · prototype

```
UE_API bool UE::Dataflow::FDataflowTaskGraphEvaluator::IsRunning() const
```

[Разбор связанной реализации](symbols-1271.md#sym-1270361)

<a id="sym-1271497"></a>

## UE::Dataflow::FDataflowTaskGraphEvaluator::GetProgress

Source/Runtime/Dataflow/Core/Public/Dataflow/DataflowContextEvaluator.h, строка 244 · prototype

```
UE_API float UE::Dataflow::FDataflowTaskGraphEvaluator::GetProgress() const
```

[Разбор связанной реализации](symbols-1271.md#sym-1270362)

<a id="sym-1271498"></a>

## UE::Dataflow::FDataflowTaskGraphEvaluator::GetProgressMessage

Source/Runtime/Dataflow/Core/Public/Dataflow/DataflowContextEvaluator.h, строка 245 · prototype

```
UE_API FText UE::Dataflow::FDataflowTaskGraphEvaluator::GetProgressMessage() const
```

[Разбор связанной реализации](symbols-1271.md#sym-1270363)

<a id="sym-1271499"></a>

## FDataflowReRouteNode::Evaluate

Source/Runtime/Dataflow/Core/Public/Dataflow/DataflowCoreNodes.h, строка 24 · prototype

```
void FDataflowReRouteNode::Evaluate(UE::Dataflow::FContext & Context,const FDataflowOutput * Out) const
```

[Разбор связанной реализации](symbols-1271.md#sym-1270445)

<a id="sym-1271500"></a>

## FDataflowBranchNode::FDataflowBranchNode

Source/Runtime/Dataflow/Core/Public/Dataflow/DataflowCoreNodes.h, строка 40 · prototype

```
FDataflowBranchNode::FDataflowBranchNode(const UE::Dataflow::FNodeParameters & Param,FGuid InGuid=FGuid::NewGuid ())
```

[Разбор связанной реализации](symbols-1271.md#sym-1270446)

<a id="sym-1271501"></a>

## FDataflowBranchNode::Evaluate

Source/Runtime/Dataflow/Core/Public/Dataflow/DataflowCoreNodes.h, строка 41 · prototype

```
void FDataflowBranchNode::Evaluate(UE::Dataflow::FContext & Context,const FDataflowOutput * Out) const
```

[Разбор связанной реализации](symbols-1271.md#sym-1270447)

<a id="sym-1271502"></a>

## FDataflowSelectNode::FDataflowSelectNode

Source/Runtime/Dataflow/Core/Public/Dataflow/DataflowCoreNodes.h, строка 66 · prototype

```
FDataflowSelectNode::FDataflowSelectNode(const UE::Dataflow::FNodeParameters & Param,FGuid InGuid=FGuid::NewGuid ())
```

[Разбор связанной реализации](symbols-1271.md#sym-1270448)

<a id="sym-1271503"></a>

## FDataflowSelectNode::Evaluate

Source/Runtime/Dataflow/Core/Public/Dataflow/DataflowCoreNodes.h, строка 67 · prototype

```
void FDataflowSelectNode::Evaluate(UE::Dataflow::FContext & Context,const FDataflowOutput * Out) const
```

[Разбор связанной реализации](symbols-1271.md#sym-1270449)

<a id="sym-1271504"></a>

## FDataflowSelectNode::AddPins

Source/Runtime/Dataflow/Core/Public/Dataflow/DataflowCoreNodes.h, строка 80 · prototype

```
TArray<UE::Dataflow::FPin> FDataflowSelectNode::AddPins()
```

[Разбор связанной реализации](symbols-1271.md#sym-1270450)

<a id="sym-1271505"></a>

## FDataflowSelectNode::CanAddPin

Source/Runtime/Dataflow/Core/Public/Dataflow/DataflowCoreNodes.h, строка 81 · function

```
bool FDataflowSelectNode::CanAddPin() const
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 81–81

```
81 Возвращает true
```

<a id="sym-1271506"></a>

## FDataflowSelectNode::CanRemovePin

Source/Runtime/Dataflow/Core/Public/Dataflow/DataflowCoreNodes.h, строка 82 · function

```
bool FDataflowSelectNode::CanRemovePin() const
```

AST · строки 82–82

```
82 Возвращает Inputs.Num() > NumInitialInputs
```

<a id="sym-1271507"></a>

## FDataflowSelectNode::GetPinsToRemove

Source/Runtime/Dataflow/Core/Public/Dataflow/DataflowCoreNodes.h, строка 83 · prototype

```
TArray<UE::Dataflow::FPin> FDataflowSelectNode::GetPinsToRemove() const
```

[Разбор связанной реализации](symbols-1271.md#sym-1270451)

<a id="sym-1271508"></a>

## FDataflowSelectNode::OnPinRemoved

Source/Runtime/Dataflow/Core/Public/Dataflow/DataflowCoreNodes.h, строка 84 · prototype

```
void FDataflowSelectNode::OnPinRemoved(const UE::Dataflow::FPin & Pin)
```

[Разбор связанной реализации](symbols-1271.md#sym-1270452)

<a id="sym-1271509"></a>

## FDataflowSelectNode::PostSerialize

Source/Runtime/Dataflow/Core/Public/Dataflow/DataflowCoreNodes.h, строка 85 · prototype

```
void FDataflowSelectNode::PostSerialize(const FArchive & Ar)
```

[Разбор связанной реализации](symbols-1271.md#sym-1270453)

<a id="sym-1271510"></a>

## FDataflowSelectNode::GetConnectionReference

Source/Runtime/Dataflow/Core/Public/Dataflow/DataflowCoreNodes.h, строка 87 · prototype

```
UE::Dataflow::TConnectionReference<FDataflowAnyType> FDataflowSelectNode::GetConnectionReference(int32 Index) const
```

[Разбор связанной реализации](symbols-1271.md#sym-1270454)

<a id="sym-1271511"></a>

## FDataflowPrintNode::FDataflowPrintNode

Source/Runtime/Dataflow/Core/Public/Dataflow/DataflowCoreNodes.h, строка 106 · prototype

```
FDataflowPrintNode::FDataflowPrintNode(const UE::Dataflow::FNodeParameters & Param,FGuid InGuid=FGuid::NewGuid ())
```

[Разбор связанной реализации](symbols-1271.md#sym-1270455)

<a id="sym-1271512"></a>

## FDataflowPrintNode::Evaluate

Source/Runtime/Dataflow/Core/Public/Dataflow/DataflowCoreNodes.h, строка 107 · prototype

```
void FDataflowPrintNode::Evaluate(UE::Dataflow::FContext & Context,const FDataflowOutput * Out) const
```

[Разбор связанной реализации](symbols-1271.md#sym-1270456)

<a id="sym-1271513"></a>

## FDataflowForceDependencyNode::FDataflowForceDependencyNode

Source/Runtime/Dataflow/Core/Public/Dataflow/DataflowCoreNodes.h, строка 125 · prototype

```
FDataflowForceDependencyNode::FDataflowForceDependencyNode(const UE::Dataflow::FNodeParameters & Param,FGuid InGuid=FGuid::NewGuid ())
```

[Разбор связанной реализации](symbols-1271.md#sym-1270457)

<a id="sym-1271514"></a>

## FDataflowForceDependencyNode::Evaluate

Source/Runtime/Dataflow/Core/Public/Dataflow/DataflowCoreNodes.h, строка 126 · prototype

```
void FDataflowForceDependencyNode::Evaluate(UE::Dataflow::FContext & Context,const FDataflowOutput * Out) const
```

[Разбор связанной реализации](symbols-1271.md#sym-1270458)

<a id="sym-1271515"></a>

## UE::Dataflow::RegisterCoreNodes

Source/Runtime/Dataflow/Core/Public/Dataflow/DataflowCoreNodes.h, строка 142 · prototype

```
void UE::Dataflow::RegisterCoreNodes()
```

[Разбор связанной реализации](symbols-1271.md#sym-1270443)

<a id="sym-1271516"></a>

## IDataflowDebugDrawObject::~IDataflowDebugDrawObject

Source/Runtime/Dataflow/Core/Public/Dataflow/DataflowDebugDrawInterface.h, строка 15 · prototype

```
IDataflowDebugDrawObject::~IDataflowDebugDrawObject()
```

Явное объявление · строки 15–15

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-1271517"></a>

## IDataflowDebugDrawObject::StaticType

Source/Runtime/Dataflow/Core/Public/Dataflow/DataflowDebugDrawInterface.h, строка 17 · function

```
FName IDataflowDebugDrawObject::StaticType()
```

Возвращает результат FName с аргументами "IDataflowDebugDrawObject". Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 17–17

```
17 Возвращает FName("IDataflowDebugDrawObject")
```

<a id="sym-1271518"></a>

## IDataflowDebugDrawObject::IsA

Source/Runtime/Dataflow/Core/Public/Dataflow/DataflowDebugDrawInterface.h, строка 20 · function

```
bool IDataflowDebugDrawObject::IsA(FName InType) const
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 20–20

```
20 Возвращает false
```

<a id="sym-1271519"></a>

## IDataflowDebugDrawInterface::~IDataflowDebugDrawInterface

Source/Runtime/Dataflow/Core/Public/Dataflow/DataflowDebugDrawInterface.h, строка 28 · prototype

```
IDataflowDebugDrawInterface::~IDataflowDebugDrawInterface()
```

Явное объявление · строки 28–28

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-1271520"></a>

## IDataflowDebugDrawInterface::DrawObject

Source/Runtime/Dataflow/Core/Public/Dataflow/DataflowDebugDrawInterface.h, строка 31 · prototype

```
void IDataflowDebugDrawInterface::DrawObject(const TRefCountPtr<IDataflowDebugDrawObject> & Object)
```

Явное объявление · строки 31–31

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1271521"></a>

## IDataflowDebugDrawInterface::DrawOverlayText

Source/Runtime/Dataflow/Core/Public/Dataflow/DataflowDebugDrawInterface.h, строка 34 · prototype

```
void IDataflowDebugDrawInterface::DrawOverlayText(const FString & InString)
```

Явное объявление · строки 34–34

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1271522"></a>

## IDataflowDebugDrawInterface::GetOverlayText

Source/Runtime/Dataflow/Core/Public/Dataflow/DataflowDebugDrawInterface.h, строка 37 · prototype

```
FString IDataflowDebugDrawInterface::GetOverlayText() const
```

Явное объявление · строки 37–37

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1271523"></a>

## IDataflowDebugDrawInterface::ModifyDataflowElements

Source/Runtime/Dataflow/Core/Public/Dataflow/DataflowDebugDrawInterface.h, строка 40 · prototype

```
FDataflowElementsType & IDataflowDebugDrawInterface::ModifyDataflowElements()
```

Явное объявление · строки 40–40

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1271524"></a>

## IDataflowDebugDrawInterface::GetDataflowElements

Source/Runtime/Dataflow/Core/Public/Dataflow/DataflowDebugDrawInterface.h, строка 43 · prototype

```
const FDataflowElementsType & IDataflowDebugDrawInterface::GetDataflowElements() const
```

Явное объявление · строки 43–43

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1271525"></a>

## FDynamicMeshDebugDrawMesh::FDynamicMeshDebugDrawMesh

Source/Runtime/Dataflow/Core/Public/Dataflow/DataflowDynamicMeshDebugDrawMesh.h, строка 9 · prototype

```
FDynamicMeshDebugDrawMesh::FDynamicMeshDebugDrawMesh(const class UE::Geometry::FDynamicMesh3 * DynamicMesh)
```

[Разбор связанной реализации](symbols-1271.md#sym-1270463)

<a id="sym-1271526"></a>

## FDynamicMeshDebugDrawMesh::~FDynamicMeshDebugDrawMesh

Source/Runtime/Dataflow/Core/Public/Dataflow/DataflowDynamicMeshDebugDrawMesh.h, строка 11 · prototype

```
FDynamicMeshDebugDrawMesh::~FDynamicMeshDebugDrawMesh()
```

Явное объявление · строки 11–11

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-1271527"></a>

## FDynamicMeshDebugDrawMesh::GetMaxVertexIndex

Source/Runtime/Dataflow/Core/Public/Dataflow/DataflowDynamicMeshDebugDrawMesh.h, строка 13 · prototype

```
int32 FDynamicMeshDebugDrawMesh::GetMaxVertexIndex() const
```

[Разбор связанной реализации](symbols-1271.md#sym-1270464)

<a id="sym-1271528"></a>

## FDynamicMeshDebugDrawMesh::IsValidVertex

Source/Runtime/Dataflow/Core/Public/Dataflow/DataflowDynamicMeshDebugDrawMesh.h, строка 14 · prototype

```
bool FDynamicMeshDebugDrawMesh::IsValidVertex(int32 VertexIndex) const
```

[Разбор связанной реализации](symbols-1271.md#sym-1270465)

<a id="sym-1271529"></a>

## FDynamicMeshDebugDrawMesh::GetVertexPosition

Source/Runtime/Dataflow/Core/Public/Dataflow/DataflowDynamicMeshDebugDrawMesh.h, строка 15 · prototype

```
FVector FDynamicMeshDebugDrawMesh::GetVertexPosition(int32 VertexIndex) const
```

[Разбор связанной реализации](symbols-1271.md#sym-1270466)

<a id="sym-1271530"></a>

## FDynamicMeshDebugDrawMesh::GetVertexNormal

Source/Runtime/Dataflow/Core/Public/Dataflow/DataflowDynamicMeshDebugDrawMesh.h, строка 16 · prototype

```
FVector FDynamicMeshDebugDrawMesh::GetVertexNormal(int32 VertexIndex) const
```

[Разбор связанной реализации](symbols-1271.md#sym-1270467)

<a id="sym-1271531"></a>

## FDynamicMeshDebugDrawMesh::GetMaxTriangleIndex

Source/Runtime/Dataflow/Core/Public/Dataflow/DataflowDynamicMeshDebugDrawMesh.h, строка 18 · prototype

```
int32 FDynamicMeshDebugDrawMesh::GetMaxTriangleIndex() const
```

[Разбор связанной реализации](symbols-1271.md#sym-1270468)

<a id="sym-1271532"></a>

## FDynamicMeshDebugDrawMesh::IsValidTriangle

Source/Runtime/Dataflow/Core/Public/Dataflow/DataflowDynamicMeshDebugDrawMesh.h, строка 19 · prototype

```
bool FDynamicMeshDebugDrawMesh::IsValidTriangle(int32 VertexIndex) const
```

[Разбор связанной реализации](symbols-1271.md#sym-1270469)

<a id="sym-1271533"></a>

## FDynamicMeshDebugDrawMesh::GetTriangle

Source/Runtime/Dataflow/Core/Public/Dataflow/DataflowDynamicMeshDebugDrawMesh.h, строка 20 · prototype

```
FIntVector3 FDynamicMeshDebugDrawMesh::GetTriangle(int32 VertexIndex) const
```

[Разбор связанной реализации](symbols-1271.md#sym-1270470)

<a id="sym-1271534"></a>

## FDataflowBaseElement::FDataflowBaseElement

Source/Runtime/Dataflow/Core/Public/Dataflow/DataflowElement.h, строка 15 · function

```
FDataflowBaseElement::FDataflowBaseElement()
```

AST · строки 15–15

```
15 Пустое тело функции.
```

<a id="sym-1271535"></a>

## FDataflowBaseElement::FDataflowBaseElement

Source/Runtime/Dataflow/Core/Public/Dataflow/DataflowElement.h, строка 17 · function

```
FDataflowBaseElement::FDataflowBaseElement(const FString & InElementName,FDataflowBaseElement * InParentElement,const FBox & InBoundingBox,const bool bInIsConstruction)
```

AST · строки 17–18

```
17 Инициализирует — : ElementName(InElementName), ParentElement(InParentElement), BoundingBox(InBoundingBox), bIsConstruction(bInIsConstruction)
18 Пустое тело функции.
```

<a id="sym-1271536"></a>

## FDataflowBaseElement::~FDataflowBaseElement

Source/Runtime/Dataflow/Core/Public/Dataflow/DataflowElement.h, строка 20 · prototype

```
FDataflowBaseElement::~FDataflowBaseElement()
```

Явное объявление · строки 20–20

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-1271537"></a>

## FDataflowBaseElement::StaticType

Source/Runtime/Dataflow/Core/Public/Dataflow/DataflowElement.h, строка 22 · function

```
FName FDataflowBaseElement::StaticType()
```

Возвращает результат FName с аргументами "FDataflowBaseElement". Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 22–22

```
22 Возвращает FName("FDataflowBaseElement")
```

<a id="sym-1271538"></a>

## FDataflowBaseElement::IsA

Source/Runtime/Dataflow/Core/Public/Dataflow/DataflowElement.h, строка 25 · function

```
bool FDataflowBaseElement::IsA(FName InType) const
```

AST · строки 25–25

```
25 Возвращает InType.ToString().Equals(StaticType().ToString())
```

<a id="sym-1271539"></a>

## FDataflowFunctionProperty::DECLARE_DELEGATE_OneParam

Source/Runtime/Dataflow/Core/Public/Dataflow/DataflowFunctionProperty.h, строка 50 · prototype

```
FDataflowFunctionProperty::DECLARE_DELEGATE_OneParam(FDelegate,UE::Dataflow::FContext &)
```

Явное объявление · строки 50–50

```
Объявляет одноадресный делегат. Аргументы объявления — (FDelegate,UE::Dataflow::FContext &). Вызов макроса создаёт тип; выполнение привязанных обработчиков происходит при обращении к экземпляру делегата.
Source/Runtime/Core/Public/Delegates/DelegateCombinations.h:48  UE_PRIVATE_DECLARE_DELEGATE(DelegateName, void(Param1Type))
```

<a id="sym-1271540"></a>

## FDataflowFunctionProperty::FDataflowFunctionProperty

Source/Runtime/Dataflow/Core/Public/Dataflow/DataflowFunctionProperty.h, строка 52 · prototype

```
FDataflowFunctionProperty::FDataflowFunctionProperty()
```

Явное объявление · строки 52–52

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-1271541"></a>

## FDataflowFunctionProperty::FDataflowFunctionProperty

Source/Runtime/Dataflow/Core/Public/Dataflow/DataflowFunctionProperty.h, строка 54 · function

```
FDataflowFunctionProperty::FDataflowFunctionProperty(FDelegate && InDelegate)
```

AST · строки 54–54

```
54 Инициализирует — : Delegate(MoveTemp(InDelegate))
54 Пустое тело функции.
```

<a id="sym-1271542"></a>

## FDataflowFunctionProperty::Execute

Source/Runtime/Dataflow/Core/Public/Dataflow/DataflowFunctionProperty.h, строка 56 · function

```
void FDataflowFunctionProperty::Execute(UE::Dataflow::FContext & Context) const
```

Передаёт управление Delegate.ExecuteIfBound с аргументами Context. Сам вызов записан как отдельная инструкция.

AST · строки 56–56

```
56 Вызывает Delegate.ExecuteIfBound(Context)
```

<a id="sym-1271543"></a>

## IDataflowValueGenerator::GenerateValues

Source/Runtime/Dataflow/Core/Public/Dataflow/DataflowGeneratorNodes.h, строка 12 · prototype

```
void IDataflowValueGenerator::GenerateValues(TArray<double> & InOutValues) const
```

Явное объявление · строки 12–12

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1271544"></a>

## FDataflowValueGenerator::GENERATED_USTRUCT_BODY

Source/Runtime/Dataflow/Core/Public/Dataflow/DataflowGeneratorNodes.h, строка 18 · function

```
FDataflowValueGenerator::GENERATED_USTRUCT_BODY()
```

Границы Ctags · строки 18–23

```
23 Пустое тело функции.
```

<a id="sym-1271545"></a>

## FDataflowValueGenerator::GenerateValues

Source/Runtime/Dataflow/Core/Public/Dataflow/DataflowGeneratorNodes.h, строка 25 · prototype

```
void FDataflowValueGenerator::GenerateValues(TArray<double> & InOutValues) const
```

[Разбор связанной реализации](symbols-1271.md#sym-1270472)

<a id="sym-1271546"></a>

## FDataflowRandomGeneratorNode::FDataflowRandomGeneratorNode

Source/Runtime/Dataflow/Core/Public/Dataflow/DataflowGeneratorNodes.h, строка 43 · prototype

```
FDataflowRandomGeneratorNode::FDataflowRandomGeneratorNode(const UE::Dataflow::FNodeParameters & Param,FGuid InGuid=FGuid::NewGuid ())
```

[Разбор связанной реализации](symbols-1271.md#sym-1270475)

<a id="sym-1271547"></a>

## FDataflowRandomGeneratorNode::Evaluate

Source/Runtime/Dataflow/Core/Public/Dataflow/DataflowGeneratorNodes.h, строка 44 · prototype

```
void FDataflowRandomGeneratorNode::Evaluate(UE::Dataflow::FContext & Context,const FDataflowOutput * Out) const
```

[Разбор связанной реализации](symbols-1271.md#sym-1270476)

<a id="sym-1271548"></a>

## FDataflowLinearSequenceGeneratorNode::FDataflowLinearSequenceGeneratorNode

Source/Runtime/Dataflow/Core/Public/Dataflow/DataflowGeneratorNodes.h, строка 75 · prototype

```
FDataflowLinearSequenceGeneratorNode::FDataflowLinearSequenceGeneratorNode(const UE::Dataflow::FNodeParameters & Param,FGuid InGuid=FGuid::NewGuid ())
```

[Разбор связанной реализации](symbols-1271.md#sym-1270479)

<a id="sym-1271549"></a>

## FDataflowLinearSequenceGeneratorNode::Evaluate

Source/Runtime/Dataflow/Core/Public/Dataflow/DataflowGeneratorNodes.h, строка 76 · prototype

```
void FDataflowLinearSequenceGeneratorNode::Evaluate(UE::Dataflow::FContext & Context,const FDataflowOutput * Out) const
```

[Разбор связанной реализации](symbols-1271.md#sym-1270480)

<a id="sym-1271550"></a>

## FDataflowPerlinNoiseGeneratorNode::FDataflowPerlinNoiseGeneratorNode

Source/Runtime/Dataflow/Core/Public/Dataflow/DataflowGeneratorNodes.h, строка 104 · prototype

```
FDataflowPerlinNoiseGeneratorNode::FDataflowPerlinNoiseGeneratorNode(const UE::Dataflow::FNodeParameters & Param,FGuid InGuid=FGuid::NewGuid ())
```

[Разбор связанной реализации](symbols-1271.md#sym-1270484)

<a id="sym-1271551"></a>

## FDataflowPerlinNoiseGeneratorNode::Evaluate

Source/Runtime/Dataflow/Core/Public/Dataflow/DataflowGeneratorNodes.h, строка 105 · prototype

```
void FDataflowPerlinNoiseGeneratorNode::Evaluate(UE::Dataflow::FContext & Context,const FDataflowOutput * Out) const
```

[Разбор связанной реализации](symbols-1271.md#sym-1270485)

<a id="sym-1271552"></a>

## FDataflowSimpleRegexGeneratorNode::FDataflowSimpleRegexGeneratorNode

Source/Runtime/Dataflow/Core/Public/Dataflow/DataflowGeneratorNodes.h, строка 143 · prototype

```
FDataflowSimpleRegexGeneratorNode::FDataflowSimpleRegexGeneratorNode(const UE::Dataflow::FNodeParameters & Param,FGuid InGuid=FGuid::NewGuid ())
```

[Разбор связанной реализации](symbols-1271.md#sym-1270489)

<a id="sym-1271553"></a>

## FDataflowSimpleRegexGeneratorNode::Evaluate

Source/Runtime/Dataflow/Core/Public/Dataflow/DataflowGeneratorNodes.h, строка 144 · prototype

```
void FDataflowSimpleRegexGeneratorNode::Evaluate(UE::Dataflow::FContext & Context,const FDataflowOutput * Out) const
```

[Разбор связанной реализации](symbols-1271.md#sym-1270490)

<a id="sym-1271554"></a>

## UE::Dataflow::RegisterGeneratorNodes

Source/Runtime/Dataflow/Core/Public/Dataflow/DataflowGeneratorNodes.h, строка 161 · prototype

```
void UE::Dataflow::RegisterGeneratorNodes()
```

[Разбор связанной реализации](symbols-1271.md#sym-1270471)

<a id="sym-1271555"></a>

## IDataflowGraphInterface::GetDataflowGraph

Source/Runtime/Dataflow/Core/Public/Dataflow/DataflowGraph.h, строка 35 · prototype

```
TSharedPtr<UE::Dataflow::FGraph> IDataflowGraphInterface::GetDataflowGraph() const
```

Явное объявление · строки 35–35

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1271556"></a>

## UE::Dataflow::FLink::FLink

Source/Runtime/Dataflow/Core/Public/Dataflow/DataflowGraph.h, строка 51 · prototype

```
UE::Dataflow::FLink::FLink()
```

Явное объявление · строки 51–51

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-1271557"></a>

## UE::Dataflow::FLink::FLink

Source/Runtime/Dataflow/Core/Public/Dataflow/DataflowGraph.h, строка 53 · function

```
UE::Dataflow::FLink::FLink(FGuid InOutputNode,FGuid InOutput,FGuid InInputNode,FGuid InInput)
```

AST · строки 53–55

```
54 Инициализирует — : InputNode(InInputNode), Input(InInput) , OutputNode(InOutputNode), Output(InOutput)
55 Пустое тело функции.
```

<a id="sym-1271558"></a>

## UE::Dataflow::FLink::FLink

Source/Runtime/Dataflow/Core/Public/Dataflow/DataflowGraph.h, строка 57 · function

```
UE::Dataflow::FLink::FLink(const FLink & Other)
```

AST · строки 57–59

```
58 Инициализирует — : InputNode(Other.InputNode), Input(Other.Input) , OutputNode(Other.OutputNode), Output(Other.Output)
59 Пустое тело функции.
```

<a id="sym-1271559"></a>

## UE::Dataflow::FLink::operator ==

Source/Runtime/Dataflow/Core/Public/Dataflow/DataflowGraph.h, строка 61 · function

```
bool UE::Dataflow::FLink::operator ==(const FLink & Other) const
```

Возвращает результат Equals с аргументами Other. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 61–64

```
63 Возвращает Equals(Other)
```

<a id="sym-1271560"></a>

## UE::Dataflow::FLink::Equals

Source/Runtime/Dataflow/Core/Public/Dataflow/DataflowGraph.h, строка 66 · function

```
bool UE::Dataflow::FLink::Equals(const FLink & Other) const
```

AST · строки 66–70

```
68 Возвращает Input == Other.Input && InputNode == Other.InputNode && Output == Other.Output && OutputNode == Other.OutputNode
```

<a id="sym-1271561"></a>

## UE::Dataflow::FGraph::FGraph

Source/Runtime/Dataflow/Core/Public/Dataflow/DataflowGraph.h, строка 104 · prototype

```
UE_API UE::Dataflow::FGraph::FGraph(FGuid InGuid=FGuid::NewGuid ())
```

[Разбор связанной реализации](symbols-1271.md#sym-1270494)

<a id="sym-1271562"></a>

## UE::Dataflow::FGraph::~FGraph

Source/Runtime/Dataflow/Core/Public/Dataflow/DataflowGraph.h, строка 105 · prototype

```
UE::Dataflow::FGraph::~FGraph()
```

Явное объявление · строки 105–105

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-1271563"></a>

## UE::Dataflow::FGraph::GetFilteredNodes

Source/Runtime/Dataflow/Core/Public/Dataflow/DataflowGraph.h, строка 108 · prototype

```
UE_API const TArray<FNodeSharedPtr> & UE::Dataflow::FGraph::GetFilteredNodes(const FName & NodeFilter) const
```

Комментарий исходника

```
Get the list of node matching a specific named filter (@see RegisterNodeFilter)
```

<a id="sym-1271564"></a>

## UE::Dataflow::FGraph::GetNodes

Source/Runtime/Dataflow/Core/Public/Dataflow/DataflowGraph.h, строка 114 · function

```
const TArray<FNodeSharedPtr> & UE::Dataflow::FGraph::GetNodes() const
```

Границы Ctags · строки 114–114

```
114 Возвращает Nodes
```

<a id="sym-1271565"></a>

## UE::Dataflow::FGraph::GetNodes

Source/Runtime/Dataflow/Core/Public/Dataflow/DataflowGraph.h, строка 120 · function

```
TArray<FNodeSharedPtr> & UE::Dataflow::FGraph::GetNodes()
```

Границы Ctags · строки 120–120

```
120 Возвращает Nodes
```

<a id="sym-1271566"></a>

## UE::Dataflow::FGraph::NumNodes

Source/Runtime/Dataflow/Core/Public/Dataflow/DataflowGraph.h, строка 123 · function

```
int32 UE::Dataflow::FGraph::NumNodes()
```

Возвращает результат Nodes.Num без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 123–123

```
123 Возвращает Nodes.Num()
```

<a id="sym-1271567"></a>

## UE::Dataflow::FGraph::AddNode

Source/Runtime/Dataflow/Core/Public/Dataflow/DataflowGraph.h, строка 127 · function

```
TSharedPtr<T> UE::Dataflow::FGraph::AddNode(T * InNode)
```

AST · строки 127–132

```
129 Объявляет — TSharedPtr<T> NewNode(InNode);
130 Вызывает AddNode(NewNode)
131 Возвращает NewNode
```

<a id="sym-1271568"></a>

## UE::Dataflow::FGraph::AddNode

Source/Runtime/Dataflow/Core/Public/Dataflow/DataflowGraph.h, строка 136 · function

```
TSharedPtr<T> UE::Dataflow::FGraph::AddNode(TUniquePtr<T> && InNode)
```

AST · строки 136–141

```
138 Объявляет — TSharedPtr<T> NewNode(InNode.Release());
139 Вызывает AddNode(NewNode)
140 Возвращает NewNode
```

<a id="sym-1271569"></a>

## UE::Dataflow::FGraph::AddNode

Source/Runtime/Dataflow/Core/Public/Dataflow/DataflowGraph.h, строка 144 · prototype

```
UE_API FNodeSharedPtr UE::Dataflow::FGraph::AddNode(FNodeSharedPtr NewNode)
```

[Разбор связанной реализации](symbols-1271.md#sym-1270498)

Комментарий исходника

```
Add a new Dataflow node to the graph
```

<a id="sym-1271570"></a>

## UE::Dataflow::FGraph::FindBaseNode

Source/Runtime/Dataflow/Core/Public/Dataflow/DataflowGraph.h, строка 147 · prototype

```
UE_API FNodeSharedPtr UE::Dataflow::FGraph::FindBaseNode(FGuid InGuid)
```

[Разбор связанной реализации](symbols-1271.md#sym-1270499)

Комментарий исходника

```
Find a node by its unique identifier (non-const method)
```

<a id="sym-1271571"></a>

## UE::Dataflow::FGraph::FindBaseNode

Source/Runtime/Dataflow/Core/Public/Dataflow/DataflowGraph.h, строка 150 · prototype

```
UE_API FConstNodeSharedPtr UE::Dataflow::FGraph::FindBaseNode(FGuid InGuid) const
```

[Разбор связанной реализации](symbols-1271.md#sym-1270500)

Комментарий исходника

```
Find a node by its unique identifier (const method)
```

<a id="sym-1271572"></a>

## UE::Dataflow::FGraph::FindBaseNode

Source/Runtime/Dataflow/Core/Public/Dataflow/DataflowGraph.h, строка 153 · prototype

```
UE_API FNodeSharedPtr UE::Dataflow::FGraph::FindBaseNode(FName InName)
```

[Разбор связанной реализации](symbols-1271.md#sym-1270501)

Комментарий исходника

```
Find a node by its name (non-const method)
```

<a id="sym-1271573"></a>

## UE::Dataflow::FGraph::FindBaseNode

Source/Runtime/Dataflow/Core/Public/Dataflow/DataflowGraph.h, строка 156 · prototype

```
UE_API FConstNodeSharedPtr UE::Dataflow::FGraph::FindBaseNode(FName InName) const
```

[Разбор связанной реализации](symbols-1271.md#sym-1270502)

Комментарий исходника

```
Find a node by its name (const method)
```

<a id="sym-1271574"></a>

## UE::Dataflow::FGraph::FindFilteredNode

Source/Runtime/Dataflow/Core/Public/Dataflow/DataflowGraph.h, строка 159 · prototype

```
UE_API FNodeSharedPtr UE::Dataflow::FGraph::FindFilteredNode(const FName & NodeFilter,FName InName) const
```

[Разбор связанной реализации](symbols-1271.md#sym-1270503)

Комментарий исходника

```
Find a node by name from a named filter (@see RegisterNodeFilter method)
```

<a id="sym-1271575"></a>

## UE::Dataflow::FGraph::RemoveNode

Source/Runtime/Dataflow/Core/Public/Dataflow/DataflowGraph.h, строка 166 · prototype

```
UE_API void UE::Dataflow::FGraph::RemoveNode(FNodeSharedPtr Node)
```

Комментарий исходника

```
Remove a specific node from the graph
Removal of the node will automatically disconnect the inputs and outputs 
this will also remove the node from any filters it may be in
```

<a id="sym-1271576"></a>

## UE::Dataflow::FGraph::GetConnections

Source/Runtime/Dataflow/Core/Public/Dataflow/DataflowGraph.h, строка 172 · function

```
const TArray<FLink> & UE::Dataflow::FGraph::GetConnections() const
```

Границы Ctags · строки 172–172

```
172 Возвращает Connections
```

<a id="sym-1271577"></a>

## UE::Dataflow::FGraph::ClearConnections

Source/Runtime/Dataflow/Core/Public/Dataflow/DataflowGraph.h, строка 174 · prototype

```
UE_API void UE::Dataflow::FGraph::ClearConnections(FDataflowConnection * ConnectionBase)
```

[Разбор связанной реализации](symbols-1271.md#sym-1270505)

<a id="sym-1271578"></a>

## UE::Dataflow::FGraph::ClearConnections

Source/Runtime/Dataflow/Core/Public/Dataflow/DataflowGraph.h, строка 175 · prototype

```
UE_API void UE::Dataflow::FGraph::ClearConnections(FDataflowInput * Input)
```

[Разбор связанной реализации](symbols-1271.md#sym-1270506)

<a id="sym-1271579"></a>

## UE::Dataflow::FGraph::ClearConnections

Source/Runtime/Dataflow/Core/Public/Dataflow/DataflowGraph.h, строка 176 · prototype

```
UE_API void UE::Dataflow::FGraph::ClearConnections(FDataflowOutput * Output)
```

[Разбор связанной реализации](symbols-1271.md#sym-1270507)

<a id="sym-1271580"></a>

## UE::Dataflow::FGraph::CanConnect

Source/Runtime/Dataflow/Core/Public/Dataflow/DataflowGraph.h, строка 186 · prototype

```
UE_API bool UE::Dataflow::FGraph::CanConnect(const FDataflowOutput & Output,const FDataflowInput & Input) const
```

[Разбор связанной реализации](symbols-1271.md#sym-1270508)

<a id="sym-1271581"></a>

## UE::Dataflow::FGraph::GetConnectType

Source/Runtime/Dataflow/Core/Public/Dataflow/DataflowGraph.h, строка 187 · prototype

```
UE_API EConnectType UE::Dataflow::FGraph::GetConnectType(const FDataflowOutput & Output,const FDataflowInput & Input) const
```

[Разбор связанной реализации](symbols-1271.md#sym-1270509)

<a id="sym-1271582"></a>

## UE::Dataflow::FGraph::Connect

Source/Runtime/Dataflow/Core/Public/Dataflow/DataflowGraph.h, строка 188 · prototype

```
UE_API bool UE::Dataflow::FGraph::Connect(FDataflowOutput & Output,FDataflowInput & Input)
```

[Разбор связанной реализации](symbols-1271.md#sym-1270512)

<a id="sym-1271583"></a>

## UE::Dataflow::FGraph::Connect

Source/Runtime/Dataflow/Core/Public/Dataflow/DataflowGraph.h, строка 190 · prototype

```
UE_API bool UE::Dataflow::FGraph::Connect(FDataflowConnection * ConnectionA,FDataflowConnection * ConnectionB)
```

[Разбор связанной реализации](symbols-1271.md#sym-1270510)

<a id="sym-1271584"></a>

## UE::Dataflow::FGraph::Connect

Source/Runtime/Dataflow/Core/Public/Dataflow/DataflowGraph.h, строка 191 · prototype

```
UE_API void UE::Dataflow::FGraph::Connect(FDataflowOutput * OutputConnection,FDataflowInput * InputConnection)
```

[Разбор связанной реализации](symbols-1271.md#sym-1270511)

<a id="sym-1271585"></a>

## UE::Dataflow::FGraph::Disconnect

Source/Runtime/Dataflow/Core/Public/Dataflow/DataflowGraph.h, строка 192 · prototype

```
UE_API void UE::Dataflow::FGraph::Disconnect(FDataflowOutput * OutputConnection,FDataflowInput * InputConnection)
```

[Разбор связанной реализации](symbols-1271.md#sym-1270513)

<a id="sym-1271586"></a>

## UE::Dataflow::FGraph::AddReferencedObjects

Source/Runtime/Dataflow/Core/Public/Dataflow/DataflowGraph.h, строка 194 · prototype

```
UE_API void UE::Dataflow::FGraph::AddReferencedObjects(FReferenceCollector & Collector)
```

[Разбор связанной реализации](symbols-1271.md#sym-1270514)

<a id="sym-1271587"></a>

## UE::Dataflow::FGraph::Serialize

Source/Runtime/Dataflow/Core/Public/Dataflow/DataflowGraph.h, строка 196 · prototype

```
UE_API void UE::Dataflow::FGraph::Serialize(FArchive & Ar,UObject * OwningObject)
```

[Разбор связанной реализации](symbols-1271.md#sym-1270515)

<a id="sym-1271588"></a>

## UE::Dataflow::FGraph::GetDisabledNodes

Source/Runtime/Dataflow/Core/Public/Dataflow/DataflowGraph.h, строка 197 · function

```
const TSet<FName> & UE::Dataflow::FGraph::GetDisabledNodes() const
```

Границы Ctags · строки 197–197

```
197 Возвращает DisabledNodes
```

<a id="sym-1271589"></a>

## UE::Dataflow::FGraph::SerializeForSaving

Source/Runtime/Dataflow/Core/Public/Dataflow/DataflowGraph.h, строка 199 · prototype

```
UE_API void UE::Dataflow::FGraph::SerializeForSaving(FArchive & Ar,FGraph * InGraph,TArray<TSharedPtr<FDataflowNode>> & InNodes,TArray<FLink> & InConnections)
```

[Разбор связанной реализации](symbols-1271.md#sym-1270516)

<a id="sym-1271590"></a>

## UE::Dataflow::FGraph::SerializeForLoading

Source/Runtime/Dataflow/Core/Public/Dataflow/DataflowGraph.h, строка 200 · prototype

```
UE_API void UE::Dataflow::FGraph::SerializeForLoading(FArchive & Ar,FGraph * InGraph,UObject * OwningObject)
```

[Разбор связанной реализации](symbols-1271.md#sym-1270517)

<a id="sym-1271591"></a>

## UE::Dataflow::FGraph::GetGraphTopologyGuid

Source/Runtime/Dataflow/Core/Public/Dataflow/DataflowGraph.h, строка 202 · function

```
const FGuid & UE::Dataflow::FGraph::GetGraphTopologyGuid() const
```

Границы Ctags · строки 202–202

```
202 Возвращает GraphTopologyGuid
```

<a id="sym-1271592"></a>

## UE::Dataflow::FGraph::Reset

Source/Runtime/Dataflow/Core/Public/Dataflow/DataflowGraph.h, строка 205 · prototype

```
void UE::Dataflow::FGraph::Reset()
```

[Разбор связанной реализации](symbols-1271.md#sym-1270495)

<a id="sym-1271593"></a>

## UE::Dataflow::FGraph::OnChangeGraphTopology

Source/Runtime/Dataflow/Core/Public/Dataflow/DataflowGraph.h, строка 206 · prototype

```
void UE::Dataflow::FGraph::OnChangeGraphTopology()
```

[Разбор связанной реализации](symbols-1271.md#sym-1270496)

<a id="sym-1271594"></a>

## UE::Dataflow::RegisterNodeFilter

Source/Runtime/Dataflow/Core/Public/Dataflow/DataflowGraph.h, строка 209 · prototype

```
UE_API void UE::Dataflow::RegisterNodeFilter(const FName & NodeFilter)
```

[Разбор связанной реализации](symbols-1271.md#sym-1270519)

<a id="sym-1271595"></a>

## operator <<

Source/Runtime/Dataflow/Core/Public/Dataflow/DataflowGraph.h, строка 213 · function

```
FArchive & operator <<(FArchive & Ar,UE::Dataflow::FLink & Value)
```

Границы Ctags · строки 213–217

```
215 Операция — Ar << Value.InputNode << Value.OutputNode << Value.Input << Value.Output
216 Возвращает Ar
```

<a id="sym-1271596"></a>

## operator <<

Source/Runtime/Dataflow/Core/Public/Dataflow/DataflowGraph.h, строка 219 · function

```
FArchive & operator <<(Chaos::FChaosArchive & Ar,UE::Dataflow::FLink & Value)
```

Границы Ctags · строки 219–223

```
221 Операция — Ar << Value.InputNode << Value.OutputNode << Value.Input << Value.Output
222 Возвращает Ar
```

<a id="sym-1271597"></a>

## FDataflowImage::GENERATED_USTRUCT_BODY

Source/Runtime/Dataflow/Core/Public/Dataflow/DataflowImage.h, строка 40 · prototype

```
FDataflowImage::GENERATED_USTRUCT_BODY()
```

[Одноимённые определения макроса](macros.md#macro-576)

<a id="sym-1271598"></a>

## FDataflowImage::GetHeight

Source/Runtime/Dataflow/Core/Public/Dataflow/DataflowImage.h, строка 43 · prototype

```
int32 FDataflowImage::GetHeight() const
```

[Разбор связанной реализации](symbols-1271.md#sym-1270521)

<a id="sym-1271599"></a>

## FDataflowImage::GetImage

Source/Runtime/Dataflow/Core/Public/Dataflow/DataflowImage.h, строка 46 · prototype

```
const FImage & FDataflowImage::GetImage() const
```

[Разбор связанной реализации](symbols-1271.md#sym-1270522)

Комментарий исходника

```
get the readonly underlying image object
```

<a id="sym-1271600"></a>

## FDataflowImage::CreateR32F

Source/Runtime/Dataflow/Core/Public/Dataflow/DataflowImage.h, строка 49 · prototype

```
void FDataflowImage::CreateR32F(EDataflowImageResolution Resolution,TArrayView64<float> InPixels={})
```

[Разбор связанной реализации](symbols-1271.md#sym-1270523)

Комментарий исходника

```
Create a single channel float format image
```

<a id="sym-1271601"></a>

## FDataflowImage::CreateR32F

Source/Runtime/Dataflow/Core/Public/Dataflow/DataflowImage.h, строка 52 · prototype

```
void FDataflowImage::CreateR32F(int32 Width,int32 Height,TArrayView64<float> InPixels={})
```

[Разбор связанной реализации](symbols-1271.md#sym-1270524)

Комментарий исходника

```
Create a single channel float format image
```

<a id="sym-1271602"></a>

## FDataflowImage::CreateRGBA32F

Source/Runtime/Dataflow/Core/Public/Dataflow/DataflowImage.h, строка 55 · prototype

```
void FDataflowImage::CreateRGBA32F(EDataflowImageResolution Resolution,TArrayView64<FVector4f> InPixels={})
```

[Разбор связанной реализации](symbols-1271.md#sym-1270525)

Комментарий исходника

```
Create a four channels float format image
```

<a id="sym-1271603"></a>

## FDataflowImage::CreateRGBA32F

Source/Runtime/Dataflow/Core/Public/Dataflow/DataflowImage.h, строка 58 · prototype

```
void FDataflowImage::CreateRGBA32F(int32 Width,int32 Height,TArrayView64<FVector4f> InPixels={})
```

[Разбор связанной реализации](symbols-1271.md#sym-1270526)

Комментарий исходника

```
Create a four channels float format image
```

<a id="sym-1271604"></a>

## FDataflowImage::CreateFromColor

Source/Runtime/Dataflow/Core/Public/Dataflow/DataflowImage.h, строка 61 · prototype

```
void FDataflowImage::CreateFromColor(EDataflowImageResolution Resolution,FLinearColor Color)
```

[Разбор связанной реализации](symbols-1271.md#sym-1270527)

Комментарий исходника

```
Create a four channels float format image filled with a specific color
```

<a id="sym-1271605"></a>

## FDataflowImage::CreateFromColor

Source/Runtime/Dataflow/Core/Public/Dataflow/DataflowImage.h, строка 64 · prototype

```
void FDataflowImage::CreateFromColor(int32 Width,int32 Height,FLinearColor Color)
```

[Разбор связанной реализации](symbols-1271.md#sym-1270528)

Комментарий исходника

```
Create a four channels float format image filled with a specific color
```

<a id="sym-1271606"></a>

## FDataflowImage::CopyPixels

Source/Runtime/Dataflow/Core/Public/Dataflow/DataflowImage.h, строка 71 · prototype

```
bool FDataflowImage::CopyPixels(TArrayView64<float> Pixels)
```

[Разбор связанной реализации](symbols-1271.md#sym-1270529)

Комментарий исходника

```
Copy R32F pixels to the image
Number of pixels must match and format must be R32F
return false if the copy could not be done
```

<a id="sym-1271607"></a>

## FDataflowImage::CopyPixels

Source/Runtime/Dataflow/Core/Public/Dataflow/DataflowImage.h, строка 78 · prototype

```
bool FDataflowImage::CopyPixels(TArrayView64<FVector4f> Pixels)
```

[Разбор связанной реализации](symbols-1271.md#sym-1270530)

Комментарий исходника

```
Copy RGBA32F pixels to the image
Number of pixels must match and format must be RGBA32F
return false if the copy could not be done
```

<a id="sym-1271608"></a>

## FDataflowImage::CopyRGBAPixels

Source/Runtime/Dataflow/Core/Public/Dataflow/DataflowImage.h, строка 79 · prototype

```
bool FDataflowImage::CopyRGBAPixels(TArrayView64<FVector4f> Pixels)
```

[Разбор связанной реализации](symbols-1271.md#sym-1270531)

<a id="sym-1271609"></a>

## FDataflowImage::ConvertToRGBA32F

Source/Runtime/Dataflow/Core/Public/Dataflow/DataflowImage.h, строка 85 · prototype

```
void FDataflowImage::ConvertToRGBA32F()
```

[Разбор связанной реализации](symbols-1271.md#sym-1270532)

Комментарий исходника

```
Convert the current image to a 4 channel float pixel format 
previous data is kept
```

<a id="sym-1271610"></a>

## FDataflowImage::Serialize

Source/Runtime/Dataflow/Core/Public/Dataflow/DataflowImage.h, строка 87 · prototype

```
bool FDataflowImage::Serialize(FArchive & Ar)
```

[Разбор связанной реализации](symbols-1271.md#sym-1270535)

<a id="sym-1271611"></a>

## FDataflowImage::ReadChannel

Source/Runtime/Dataflow/Core/Public/Dataflow/DataflowImage.h, строка 93 · prototype

```
void FDataflowImage::ReadChannel(EDataflowImageChannel Channel,FDataflowImage & OutImage) const
```

[Разбор связанной реализации](symbols-1271.md#sym-1270533)

Комментарий исходника

```
Get a specific color channel and copy it to an image
Warning : the outImage will be resized to the size of the current image and any previously store data will be lost
```

<a id="sym-1271612"></a>

## FDataflowImage::WriteChannel

Source/Runtime/Dataflow/Core/Public/Dataflow/DataflowImage.h, строка 100 · prototype

```
void FDataflowImage::WriteChannel(EDataflowImageChannel Channel,const FDataflowImage & SrcImage)
```

[Разбор связанной реализации](symbols-1271.md#sym-1270534)

Комментарий исходника

```
write to a sepcific channel from an existing image
if the source image is not the same size it will be resized to adapt the size of the current image
if the source image is not a greyscale image it will be converted to greyscale before copy the data to the channel
```

<a id="sym-1271613"></a>

## UE::Dataflow::FInputParameters::FInputParameters

Source/Runtime/Dataflow/Core/Public/Dataflow/DataflowInputOutput.h, строка 25 · function

```
UE::Dataflow::FInputParameters::FInputParameters(FName InType=NAME_None,FName InName=NAME_None,FDataflowNode * InOwner=nullptr,const FProperty * InProperty=nullptr,uint32 InOffset=INDEX_NONE,FGuid InGuid=FGuid::NewGuid ())
```

AST · строки 25–27

```
26 Инициализирует — : FConnectionParameters(InType, InName, InOwner, InProperty, InOffset, InGuid)
27 Пустое тело функции.
```

<a id="sym-1271614"></a>

## UE::Dataflow::FArrayInputParameters::FArrayInputParameters

Source/Runtime/Dataflow/Core/Public/Dataflow/DataflowInputOutput.h, строка 32 · function

```
UE::Dataflow::FArrayInputParameters::FArrayInputParameters()
```

AST · строки 32–34

```
33 Инициализирует — : FInputParameters()
34 Пустое тело функции.
```

<a id="sym-1271615"></a>

## FDataflowInput::GENERATED_USTRUCT_BODY

Source/Runtime/Dataflow/Core/Public/Dataflow/DataflowInputOutput.h, строка 43 · prototype

```
FDataflowInput::GENERATED_USTRUCT_BODY()
```

[Одноимённые определения макроса](macros.md#macro-576)

<a id="sym-1271616"></a>

## FDataflowInput::FixAndPropagateType

Source/Runtime/Dataflow/Core/Public/Dataflow/DataflowInputOutput.h, строка 53 · prototype

```
void FDataflowInput::FixAndPropagateType(FName InType)
```

[Разбор связанной реализации](symbols-1271.md#sym-1270568)

<a id="sym-1271617"></a>

## FDataflowInput::CheckRequired

Source/Runtime/Dataflow/Core/Public/Dataflow/DataflowInputOutput.h, строка 58 · prototype

```
void FDataflowInput::CheckRequired(UE::Dataflow::FContext & Context) const
```

[Разбор связанной реализации](symbols-1271.md#sym-1270560)

<a id="sym-1271618"></a>

## FDataflowInput::FDataflowInput

Source/Runtime/Dataflow/Core/Public/Dataflow/DataflowInputOutput.h, строка 61 · prototype

```
FDataflowInput::FDataflowInput(const UE::Dataflow::FInputParameters & Param={})
```

[Разбор связанной реализации](symbols-1271.md#sym-1270558)

<a id="sym-1271619"></a>

## FDataflowInput::IsConnected

Source/Runtime/Dataflow/Core/Public/Dataflow/DataflowInputOutput.h, строка 63 · prototype

```
bool FDataflowInput::IsConnected() const
```

[Разбор связанной реализации](symbols-1271.md#sym-1270559)

<a id="sym-1271620"></a>

## FDataflowInput::AddConnection

Source/Runtime/Dataflow/Core/Public/Dataflow/DataflowInputOutput.h, строка 64 · prototype

```
bool FDataflowInput::AddConnection(FDataflowConnection * InOutput)
```

[Разбор связанной реализации](symbols-1271.md#sym-1270561)

<a id="sym-1271621"></a>

## FDataflowInput::RemoveConnection

Source/Runtime/Dataflow/Core/Public/Dataflow/DataflowInputOutput.h, строка 65 · prototype

```
bool FDataflowInput::RemoveConnection(FDataflowConnection * InOutput)
```

[Разбор связанной реализации](symbols-1271.md#sym-1270562)

<a id="sym-1271622"></a>

## FDataflowInput::GetConnections

Source/Runtime/Dataflow/Core/Public/Dataflow/DataflowInputOutput.h, строка 67 · prototype

```
void FDataflowInput::GetConnections(TArray<FDataflowConnection * > & OutConnections) const
```

[Разбор связанной реализации](symbols-1271.md#sym-1270563)

<a id="sym-1271623"></a>

## FDataflowInput::GetConnection

Source/Runtime/Dataflow/Core/Public/Dataflow/DataflowInputOutput.h, строка 69 · function

```
FDataflowOutput * FDataflowInput::GetConnection()
```

AST · строки 69–69

```
69 Возвращает Connection
```

<a id="sym-1271624"></a>

## FDataflowInput::GetConnection

Source/Runtime/Dataflow/Core/Public/Dataflow/DataflowInputOutput.h, строка 70 · function

```
const FDataflowOutput * FDataflowInput::GetConnection() const
```

AST · строки 70–70

```
70 Возвращает Connection
```

<a id="sym-1271625"></a>

## FDataflowInput::HasAnyConnections

Source/Runtime/Dataflow/Core/Public/Dataflow/DataflowInputOutput.h, строка 71 · function

```
bool FDataflowInput::HasAnyConnections() const
```

Результат определяет оператор != для левого операнда Connection и правого операнда nullptr.

AST · строки 71–71

```
71 Возвращает Connection != nullptr
```

<a id="sym-1271626"></a>

## FDataflowInput::GetConnectedOutputs

Source/Runtime/Dataflow/Core/Public/Dataflow/DataflowInputOutput.h, строка 73 · prototype

```
TArray<FDataflowOutput * > FDataflowInput::GetConnectedOutputs()
```

[Разбор связанной реализации](symbols-1271.md#sym-1270564)

<a id="sym-1271627"></a>

## FDataflowInput::GetConnectedOutputs

Source/Runtime/Dataflow/Core/Public/Dataflow/DataflowInputOutput.h, строка 74 · prototype

```
const TArray<const FDataflowOutput * > FDataflowInput::GetConnectedOutputs() const
```

[Разбор связанной реализации](symbols-1271.md#sym-1270565)

<a id="sym-1271628"></a>

## FDataflowInput::GetValue

Source/Runtime/Dataflow/Core/Public/Dataflow/DataflowInputOutput.h, строка 81 · prototype

```
const T & FDataflowInput::GetValue(UE::Dataflow::FContext & Context,const T & Default) const
```

[Разбор связанной реализации](symbols-1272.md#sym-1271689)

Комментарий исходника

```
Get the value of this input by evaluating the value of the connected output 
@return the typed value of the input
```

<a id="sym-1271629"></a>

## FDataflowInput::GetValueFromAnyType

Source/Runtime/Dataflow/Core/Public/Dataflow/DataflowInputOutput.h, строка 84 · prototype

```
TAnyType::FStorageType FDataflowInput::GetValueFromAnyType(UE::Dataflow::FContext & Context,const typename TAnyType::FStorageType & Default) const
```

[Разбор связанной реализации](symbols-1272.md#sym-1271690)

<a id="sym-1271630"></a>

## FDataflowInput::GetValueFromAnyType

Source/Runtime/Dataflow/Core/Public/Dataflow/DataflowInputOutput.h, строка 87 · prototype

```
UE::Dataflow::FContextValue FDataflowInput::GetValueFromAnyType(UE::Dataflow::FContext & Context) const
```

[Разбор связанной реализации](symbols-1272.md#sym-1271692)

<a id="sym-1271631"></a>

## FDataflowInput::PullValue

Source/Runtime/Dataflow/Core/Public/Dataflow/DataflowInputOutput.h, строка 93 · prototype

```
void FDataflowInput::PullValue(UE::Dataflow::FContext & Context) const
```

[Разбор связанной реализации](symbols-1271.md#sym-1270567)

Комментарий исходника

```
pull the value from the upstream connections
the upstream graph is evaluated if necessary and values are cached along the way
```

<a id="sym-1271632"></a>

## FDataflowInput::GetValueParallel

Source/Runtime/Dataflow/Core/Public/Dataflow/DataflowInputOutput.h, строка 97 · prototype

```
TFuture<const T &> FDataflowInput::GetValueParallel(UE::Dataflow::FContext & Context,const T & Default) const
```

[Разбор связанной реализации](symbols-1272.md#sym-1271693)

<a id="sym-1271633"></a>

## FDataflowInput::Invalidate

Source/Runtime/Dataflow/Core/Public/Dataflow/DataflowInputOutput.h, строка 99 · prototype

```
void FDataflowInput::Invalidate(const UE::Dataflow::FTimestamp & ModifiedTimestamp=UE::Dataflow::FTimestamp::Current ())
```

[Разбор связанной реализации](symbols-1271.md#sym-1270566)

<a id="sym-1271634"></a>

## FDataflowInput::IsRequired

Source/Runtime/Dataflow/Core/Public/Dataflow/DataflowInputOutput.h, строка 101 · function

```
bool FDataflowInput::IsRequired() const
```

AST · строки 101–101

```
101 Возвращает bIsRequired
```

<a id="sym-1271635"></a>

## FDataflowInput::SetIsRequired

Source/Runtime/Dataflow/Core/Public/Dataflow/DataflowInputOutput.h, строка 102 · function

```
void FDataflowInput::SetIsRequired(const bool bInIsRequired)
```

Выполняет присваивание bIsRequired из bInIsRequired. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 102–102

```
102 Записывает в bIsRequired значение bInIsRequired
```

<a id="sym-1271636"></a>

## FDataflowArrayInput::FDataflowArrayInput

Source/Runtime/Dataflow/Core/Public/Dataflow/DataflowInputOutput.h, строка 117 · prototype

```
FDataflowArrayInput::FDataflowArrayInput(int32 InIndex=INDEX_NONE,const UE::Dataflow::FArrayInputParameters & Param={})
```

[Разбор связанной реализации](symbols-1271.md#sym-1270569)

<a id="sym-1271637"></a>

## FDataflowArrayInput::RealAddress

Source/Runtime/Dataflow/Core/Public/Dataflow/DataflowInputOutput.h, строка 119 · prototype

```
void * FDataflowArrayInput::RealAddress() const
```

[Разбор связанной реализации](symbols-1271.md#sym-1270570)

<a id="sym-1271638"></a>

## FDataflowArrayInput::GetContainerIndex

Source/Runtime/Dataflow/Core/Public/Dataflow/DataflowInputOutput.h, строка 120 · function

```
int32 FDataflowArrayInput::GetContainerIndex() const
```

AST · строки 120–120

```
120 Возвращает Index
```

<a id="sym-1271639"></a>

## FDataflowArrayInput::GetContainerElementOffset

Source/Runtime/Dataflow/Core/Public/Dataflow/DataflowInputOutput.h, строка 121 · function

```
uint32 FDataflowArrayInput::GetContainerElementOffset() const
```

AST · строки 121–121

```
121 Возвращает ElementOffset
```

<a id="sym-1271640"></a>

## UE::Dataflow::FOutputParameters::FOutputParameters

Source/Runtime/Dataflow/Core/Public/Dataflow/DataflowInputOutput.h, строка 131 · function

```
UE::Dataflow::FOutputParameters::FOutputParameters(FName InType=NAME_None,FName InName=NAME_None,FDataflowNode * InOwner=nullptr,const FProperty * InProperty=nullptr,uint32 InOffset=INDEX_NONE,FGuid InGuid=FGuid::NewGuid ())
```

AST · строки 131–133

```
132 Инициализирует — : FConnectionParameters(InType, InName, InOwner, InProperty, InOffset, InGuid)
133 Пустое тело функции.
```

<a id="sym-1271641"></a>

## UE::Dataflow::FArrayOutputParameters::FArrayOutputParameters

Source/Runtime/Dataflow/Core/Public/Dataflow/DataflowInputOutput.h, строка 138 · function

```
UE::Dataflow::FArrayOutputParameters::FArrayOutputParameters()
```

AST · строки 138–140

```
139 Инициализирует — : FOutputParameters()
140 Пустое тело функции.
```

<a id="sym-1271642"></a>

## FDataflowOutput::FixAndPropagateType

Source/Runtime/Dataflow/Core/Public/Dataflow/DataflowInputOutput.h, строка 159 · prototype

```
void FDataflowOutput::FixAndPropagateType(FName InType)
```

[Разбор связанной реализации](symbols-1271.md#sym-1270594)

<a id="sym-1271643"></a>

## FDataflowOutput::FDataflowOutput

Source/Runtime/Dataflow/Core/Public/Dataflow/DataflowInputOutput.h, строка 166 · prototype

```
FDataflowOutput::FDataflowOutput(const UE::Dataflow::FOutputParameters & Param={})
```

[Разбор связанной реализации](symbols-1271.md#sym-1270571)

<a id="sym-1271644"></a>

## FDataflowOutput::~FDataflowOutput

Source/Runtime/Dataflow/Core/Public/Dataflow/DataflowInputOutput.h, строка 169 · prototype

```
PRAGMA_DISABLE_DEPRECATION_WARNINGS FDataflowOutput::~FDataflowOutput()
```

Явное объявление · строки 169–169

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-1271645"></a>

## FDataflowOutput::FDataflowOutput

Source/Runtime/Dataflow/Core/Public/Dataflow/DataflowInputOutput.h, строка 170 · prototype

```
FDataflowOutput::FDataflowOutput(const FDataflowOutput &)
```

Явное объявление · строки 170–170

```
Функция явно удалена (= delete). Использование выбранной перегрузки недопустимо.
```

<a id="sym-1271646"></a>

## FDataflowOutput::FDataflowOutput

Source/Runtime/Dataflow/Core/Public/Dataflow/DataflowInputOutput.h, строка 171 · prototype

```
FDataflowOutput::FDataflowOutput(FDataflowOutput &&)
```

Явное объявление · строки 171–171

```
Функция явно удалена (= delete). Использование выбранной перегрузки недопустимо.
```

<a id="sym-1271647"></a>

## FDataflowOutput::operator =

Source/Runtime/Dataflow/Core/Public/Dataflow/DataflowInputOutput.h, строка 172 · prototype

```
FDataflowOutput & FDataflowOutput::operator =(const FDataflowOutput &)
```

Явное объявление · строки 172–172

```
Оператор явно удалён. Выражение, для которого разрешение перегрузки выбирает этот оператор, недопустимо.
```

<a id="sym-1271648"></a>

## FDataflowOutput::operator =

Source/Runtime/Dataflow/Core/Public/Dataflow/DataflowInputOutput.h, строка 173 · prototype

```
FDataflowOutput & FDataflowOutput::operator =(FDataflowOutput &&)
```

Явное объявление · строки 173–173

```
Оператор явно удалён. Выражение, для которого разрешение перегрузки выбирает этот оператор, недопустимо.
```

<a id="sym-1271649"></a>

## FDataflowOutput::GetConnections

Source/Runtime/Dataflow/Core/Public/Dataflow/DataflowInputOutput.h, строка 176 · prototype

```
PRAGMA_ENABLE_DEPRECATION_WARNINGS TArray<FDataflowInput * > & FDataflowOutput::GetConnections()
```

[Разбор связанной реализации](symbols-1271.md#sym-1270573)

<a id="sym-1271650"></a>

## FDataflowOutput::GetConnections

Source/Runtime/Dataflow/Core/Public/Dataflow/DataflowInputOutput.h, строка 177 · prototype

```
const TArray<FDataflowInput * > & FDataflowOutput::GetConnections() const
```

[Разбор связанной реализации](symbols-1271.md#sym-1270572)

<a id="sym-1271651"></a>

## FDataflowOutput::HasAnyConnections

Source/Runtime/Dataflow/Core/Public/Dataflow/DataflowInputOutput.h, строка 178 · function

```
bool FDataflowOutput::HasAnyConnections() const
```

AST · строки 178–178

```
178 Возвращает !Connections.IsEmpty()
```

<a id="sym-1271652"></a>

## FDataflowOutput::IsConnected

Source/Runtime/Dataflow/Core/Public/Dataflow/DataflowInputOutput.h, строка 179 · function

```
bool FDataflowOutput::IsConnected() const
```

Возвращает результат HasAnyConnections без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 179–179

```
179 Возвращает HasAnyConnections()
```

<a id="sym-1271653"></a>

## FDataflowOutput::GetConnectedInputs

Source/Runtime/Dataflow/Core/Public/Dataflow/DataflowInputOutput.h, строка 181 · prototype

```
TArray<FDataflowInput * > FDataflowOutput::GetConnectedInputs()
```

[Разбор связанной реализации](symbols-1271.md#sym-1270575)

<a id="sym-1271654"></a>

## FDataflowOutput::GetConnectedInputs

Source/Runtime/Dataflow/Core/Public/Dataflow/DataflowInputOutput.h, строка 182 · prototype

```
const TArray<const FDataflowInput * > FDataflowOutput::GetConnectedInputs() const
```

[Разбор связанной реализации](symbols-1271.md#sym-1270574)

<a id="sym-1271655"></a>

## FDataflowOutput::AddConnection

Source/Runtime/Dataflow/Core/Public/Dataflow/DataflowInputOutput.h, строка 184 · prototype

```
bool FDataflowOutput::AddConnection(FDataflowConnection * InOutput)
```

[Разбор связанной реализации](symbols-1271.md#sym-1270576)

<a id="sym-1271656"></a>

## FDataflowOutput::RemoveConnection

Source/Runtime/Dataflow/Core/Public/Dataflow/DataflowInputOutput.h, строка 186 · prototype

```
bool FDataflowOutput::RemoveConnection(FDataflowConnection * InInput)
```

[Разбор связанной реализации](symbols-1271.md#sym-1270577)

<a id="sym-1271657"></a>

## FDataflowOutput::GetConnections

Source/Runtime/Dataflow/Core/Public/Dataflow/DataflowInputOutput.h, строка 188 · prototype

```
void FDataflowOutput::GetConnections(TArray<FDataflowConnection * > & OutConnections) const
```

[Разбор связанной реализации](symbols-1271.md#sym-1270578)

<a id="sym-1271658"></a>

## FDataflowOutput::SetPassthroughInput

Source/Runtime/Dataflow/Core/Public/Dataflow/DataflowInputOutput.h, строка 190 · prototype

```
FDataflowOutput & FDataflowOutput::SetPassthroughInput(const UE::Dataflow::FConnectionReference & Reference)
```

[Разбор связанной реализации](symbols-1271.md#sym-1270579)

<a id="sym-1271659"></a>

## FDataflowOutput::SetPassthroughInput

Source/Runtime/Dataflow/Core/Public/Dataflow/DataflowInputOutput.h, строка 191 · prototype

```
FDataflowOutput & FDataflowOutput::SetPassthroughInput(const UE::Dataflow::FConnectionKey & Key)
```

[Разбор связанной реализации](symbols-1271.md#sym-1270580)

<a id="sym-1271660"></a>

## FDataflowOutput::GetPassthroughInput

Source/Runtime/Dataflow/Core/Public/Dataflow/DataflowInputOutput.h, строка 193 · prototype

```
const FDataflowInput * FDataflowOutput::GetPassthroughInput() const
```

[Разбор связанной реализации](symbols-1271.md#sym-1270581)

<a id="sym-1271661"></a>

## FDataflowOutput::GetPassthroughRealAddress

Source/Runtime/Dataflow/Core/Public/Dataflow/DataflowInputOutput.h, строка 195 · function

```
void * FDataflowOutput::GetPassthroughRealAddress() const
```

AST · строки 195–202

```
197 Если (const FDataflowInput* const PassthroughInput = GetPassthroughInput())
199   Возвращает PassthroughInput->RealAddress()
201 Возвращает nullptr
```

<a id="sym-1271662"></a>

## FDataflowOutput::SetValue

Source/Runtime/Dataflow/Core/Public/Dataflow/DataflowInputOutput.h, строка 205 · function

```
void FDataflowOutput::SetValue(T && InVal,UE::Dataflow::FContext & Context) const
```

AST · строки 205–211

```
207 Если (Property)
209   Вызывает Context.SetData(CacheKey(), Property, Forward<T>(InVal), GetOwningNodeGuid(), GetOwningNodeValueHash(), GetOwningNodeTimestamp())
```

<a id="sym-1271663"></a>

## FDataflowOutput::SetValueFromStructView

Source/Runtime/Dataflow/Core/Public/Dataflow/DataflowInputOutput.h, строка 213 · function

```
void FDataflowOutput::SetValueFromStructView(const FConstStructView & StructView,UE::Dataflow::FContext & Context) const
```

AST · строки 213–219

```
215 Если (Property)
217   Вызывает Context.SetDataFromStructView(CacheKey(), Property, StructView, GetOwningNodeGuid(), GetOwningNodeValueHash(), GetOwningNodeTimestamp())
```

<a id="sym-1271664"></a>

## FDataflowOutput::SetValueFromStructArrayView

Source/Runtime/Dataflow/Core/Public/Dataflow/DataflowInputOutput.h, строка 221 · function

```
void FDataflowOutput::SetValueFromStructArrayView(const FConstStructArrayView & StructArrayView,UE::Dataflow::FContext & Context) const
```

AST · строки 221–227

```
223 Если (Property)
225   Вызывает Context.SetDataFromStructArrayView(CacheKey(), Property, StructArrayView, GetOwningNodeGuid(), GetOwningNodeValueHash(), GetOwningNodeTimestamp())
```

<a id="sym-1271665"></a>

## FDataflowOutput::SetValueFromAnyType

Source/Runtime/Dataflow/Core/Public/Dataflow/DataflowInputOutput.h, строка 230 · function

```
void FDataflowOutput::SetValueFromAnyType(const typename TAnyType::FStorageType & InVal,UE::Dataflow::FContext & Context) const
```

AST · строки 230–241

```
232 Вызывает TAnyType::FPolicyType::VisitPolicyByType(GetType(), [this, &Context, &InVal](auto SingleTypePolicy) { using FSingleType = typename decltype(SingleTypePolicy)::FType; FSingleType ValueToSet{}; FDataflowConverter<typename TAnyType::FStorageType>::To(InVal, ValueToSet); Context.SetData(CacheKey(), GetProperty(), Forward<FSingleType>(ValueToSet), GetOwningNodeGuid(), GetOwningNodeValueHash(), GetOwningNodeTimestamp()); })
```

<a id="sym-1271666"></a>

## FDataflowOutput::SetValueFromAnyType::__anon47b67c690102

Source/Runtime/Dataflow/Core/Public/Dataflow/DataflowInputOutput.h, строка 234 · function

```
FDataflowOutput::SetValueFromAnyType::__anon47b67c690102(auto SingleTypePolicy)
```

Лямбда AST · строки 234–240

```
233 Захват лямбды — [this, &Context, &InVal]
235 Операция — using FSingleType = typename decltype(SingleTypePolicy)::FType;
236 Объявляет — FSingleType ValueToSet{};
237 Вызывает FDataflowConverter<typename TAnyType::FStorageType>::To(InVal, ValueToSet)
239 Вызывает Context.SetData(CacheKey(), GetProperty(), Forward<FSingleType>(ValueToSet), GetOwningNodeGuid(), GetOwningNodeValueHash(), GetOwningNodeTimestamp())
```

<a id="sym-1271667"></a>

## FDataflowOutput::SetNullValue

Source/Runtime/Dataflow/Core/Public/Dataflow/DataflowInputOutput.h, строка 244 · prototype

```
void FDataflowOutput::SetNullValue(UE::Dataflow::FContext & Context) const
```

[Разбор связанной реализации](symbols-1271.md#sym-1270593)

Комментарий исходника

```
Set a null value : this means that the connected input will get a default value and that this output will not be set re-evaluate next time
```

<a id="sym-1271668"></a>

## FDataflowOutput::ReadValue

Source/Runtime/Dataflow/Core/Public/Dataflow/DataflowInputOutput.h, строка 253 · function

```
const T & FDataflowOutput::ReadValue(UE::Dataflow::FContext & Context,const T & Default) const
```

Границы Ctags · строки 253–264

```
255 Если (HasFrozenValue())
257   Возвращает GetFrozenValue(Default)
259 Если (Context.HasData(CacheKey()))
261   Возвращает Context.GetData(CacheKey(), Property, Default)
263 Возвращает Default
```

<a id="sym-1271669"></a>

## FDataflowOutput::ReadValue

Source/Runtime/Dataflow/Core/Public/Dataflow/DataflowInputOutput.h, строка 267 · function

```
TAnyType::FStorageType FDataflowOutput::ReadValue(UE::Dataflow::FContext & Context,const typename TAnyType::FStorageType & Default) const
```

AST · строки 267–290

```
269 Если (HasFrozenValue())
271   Возвращает GetFrozenValue(Default)
273 Если (const TUniquePtr<UE::Dataflow::FContextCacheElementBase>* CacheEntry = Context.GetDataImpl(CacheKey()))
275   Если (*CacheEntry)
277     Объявляет — typename TAnyType::FStorageType ReturnValue = Default;
278     Вызывает TAnyType::FPolicyType::VisitPolicyByType(GetType(), [this, &Context, &CacheEntry, &ReturnValue](auto SingleTypePolicy) { using FSingleType = typename decltype(SingleTypePolicy)::FType; FSingleType Default{}; const FSingleType& CachedValue = (*CacheEntry)->GetTypedData<FSingleType>(Context, nullptr, Default); FDataflowConverter<typename TAnyType::FStorageType>::From(CachedValue, ReturnValue); })
286     Возвращает ReturnValue
289 Возвращает Default
```

<a id="sym-1271670"></a>

## FDataflowOutput::ReadValue::__anon47b67c690202

Source/Runtime/Dataflow/Core/Public/Dataflow/DataflowInputOutput.h, строка 280 · function

```
FDataflowOutput::ReadValue::__anon47b67c690202(auto SingleTypePolicy)
```

Лямбда AST · строки 280–285

```
279 Захват лямбды — [this, &Context, &CacheEntry, &ReturnValue]
281 Операция — using FSingleType = typename decltype(SingleTypePolicy)::FType;
282 Объявляет — FSingleType Default{};
283 Объявляет — const FSingleType& CachedValue = (*CacheEntry)->GetTypedData<FSingleType>(Context, nullptr, Default);
284 Вызывает FDataflowConverter<typename TAnyType::FStorageType>::From(CachedValue, ReturnValue)
```

<a id="sym-1271671"></a>

## FDataflowOutput::GetValue

Source/Runtime/Dataflow/Core/Public/Dataflow/DataflowInputOutput.h, строка 298 · function

```
const T & FDataflowOutput::GetValue(UE::Dataflow::FContext & Context,const T & Default) const
```

Границы Ctags · строки 298–315

```
300 Если (HasFrozenValue())
302   Возвращает GetFrozenValue(Default)
304 Если (!this->Evaluate(Context))
306   Вызывает Context.SetData(CacheKey(), Property, Default, GetOwningNodeGuid(), GetOwningNodeValueHash(), GetOwningNodeTimestamp())
309 Если (Context.HasData(CacheKey()))
311   Возвращает Context.GetData(CacheKey(), Property, Default)
314 Возвращает Default
```

<a id="sym-1271672"></a>

## FDataflowOutput::GetFrozenValue

Source/Runtime/Dataflow/Core/Public/Dataflow/DataflowInputOutput.h, строка 319 · function

```
const T & FDataflowOutput::GetFrozenValue(const T & Default) const
```

Границы Ctags · строки 319–322

```
321 Возвращает *(const T*)GetFrozenPropertyValue((const uint8*)&Default)
```

<a id="sym-1271673"></a>

## FDataflowOutput::Freeze

Source/Runtime/Dataflow/Core/Public/Dataflow/DataflowInputOutput.h, строка 324 · prototype

```
void FDataflowOutput::Freeze(UE::Dataflow::FContext & Context,struct FInstancedPropertyBag & FrozenProperties)
```

[Разбор связанной реализации](symbols-1271.md#sym-1270588)

Комментарий исходника

```
Freeze the value of this output to the node property bag.
```

<a id="sym-1271674"></a>

## FDataflowOutput::HasFrozenValue

Source/Runtime/Dataflow/Core/Public/Dataflow/DataflowInputOutput.h, строка 326 · prototype

```
bool FDataflowOutput::HasFrozenValue() const
```

[Разбор связанной реализации](symbols-1271.md#sym-1270589)

Комментарий исходника

```
Return whether the output has a frozen value in its owner node.
```

<a id="sym-1271675"></a>

## FDataflowOutput::HasCachedValue

Source/Runtime/Dataflow/Core/Public/Dataflow/DataflowInputOutput.h, строка 328 · function

```
bool FDataflowOutput::HasCachedValue(const UE::Dataflow::FContext & Context) const
```

AST · строки 328–331

```
330 Возвращает Context.HasData(CacheKey(), GetOwningNodeTimestamp())
```

<a id="sym-1271676"></a>

## FDataflowOutput::ForwardInput

Source/Runtime/Dataflow/Core/Public/Dataflow/DataflowInputOutput.h, строка 335 · prototype

```
void FDataflowOutput::ForwardInput(const UE::Dataflow::FConnectionReference & InputReference,UE::Dataflow::FContext & Context) const
```

[Разбор связанной реализации](symbols-1271.md#sym-1270591)

Комментарий исходника

```
there's no need for a templatized version as the parameter will not be used
the method do check if the type of the input is the same as the output type though
```

<a id="sym-1271677"></a>

## FDataflowOutput::ForwardInput

Source/Runtime/Dataflow/Core/Public/Dataflow/DataflowInputOutput.h, строка 336 · prototype

```
void FDataflowOutput::ForwardInput(const FDataflowInput * Input,UE::Dataflow::FContext & Context) const
```

[Разбор связанной реализации](symbols-1271.md#sym-1270592)

<a id="sym-1271678"></a>

## FDataflowOutput::HasValidData

Source/Runtime/Dataflow/Core/Public/Dataflow/DataflowInputOutput.h, строка 338 · prototype

```
bool FDataflowOutput::HasValidData(UE::Dataflow::FContext & Context) const
```

[Разбор связанной реализации](symbols-1271.md#sym-1270583)

<a id="sym-1271679"></a>

## FDataflowOutput::EvaluateImpl

Source/Runtime/Dataflow/Core/Public/Dataflow/DataflowInputOutput.h, строка 340 · prototype

```
bool FDataflowOutput::EvaluateImpl(UE::Dataflow::FContext & Context) const
```

[Разбор связанной реализации](symbols-1271.md#sym-1270585)

<a id="sym-1271680"></a>

## FDataflowOutput::Evaluate

Source/Runtime/Dataflow/Core/Public/Dataflow/DataflowInputOutput.h, строка 342 · prototype

```
bool FDataflowOutput::Evaluate(UE::Dataflow::FContext & Context) const
```

[Разбор связанной реализации](symbols-1271.md#sym-1270584)

<a id="sym-1271681"></a>

## FDataflowOutput::EvaluateParallel

Source/Runtime/Dataflow/Core/Public/Dataflow/DataflowInputOutput.h, строка 345 · prototype

```
TFuture<bool> FDataflowOutput::EvaluateParallel(UE::Dataflow::FContext & Context) const
```

[Разбор связанной реализации](symbols-1271.md#sym-1270586)

<a id="sym-1271682"></a>

## FDataflowOutput::Invalidate

Source/Runtime/Dataflow/Core/Public/Dataflow/DataflowInputOutput.h, строка 347 · prototype

```
void FDataflowOutput::Invalidate(const UE::Dataflow::FTimestamp & ModifiedTimestamp=UE::Dataflow::FTimestamp::Current ())
```

[Разбор связанной реализации](symbols-1271.md#sym-1270582)

<a id="sym-1271683"></a>

## FDataflowOutput::HasNodeFailedOrErrored

Source/Runtime/Dataflow/Core/Public/Dataflow/DataflowInputOutput.h, строка 350 · prototype

```
bool FDataflowOutput::HasNodeFailedOrErrored(UE::Dataflow::FContext & Context) const
```

[Разбор связанной реализации](symbols-1271.md#sym-1270597)

<a id="sym-1271684"></a>

## FDataflowOutput::GetFrozenPropertyValue

Source/Runtime/Dataflow/Core/Public/Dataflow/DataflowInputOutput.h, строка 353 · prototype

```
const uint8 * FDataflowOutput::GetFrozenPropertyValue(const uint8 * Default) const
```

[Разбор связанной реализации](symbols-1271.md#sym-1270590)

<a id="sym-1271685"></a>

## FDataflowArrayOutput::FDataflowArrayOutput

Source/Runtime/Dataflow/Core/Public/Dataflow/DataflowInputOutput.h, строка 376 · prototype

```
FDataflowArrayOutput::FDataflowArrayOutput(int32 InIndex=INDEX_NONE,const UE::Dataflow::FArrayOutputParameters & Param={})
```

[Разбор связанной реализации](symbols-1271.md#sym-1270595)

<a id="sym-1271686"></a>

## FDataflowArrayOutput::RealAddress

Source/Runtime/Dataflow/Core/Public/Dataflow/DataflowInputOutput.h, строка 378 · prototype

```
void * FDataflowArrayOutput::RealAddress() const
```

[Разбор связанной реализации](symbols-1271.md#sym-1270596)

<a id="sym-1271687"></a>

## FDataflowArrayOutput::GetContainerIndex

Source/Runtime/Dataflow/Core/Public/Dataflow/DataflowInputOutput.h, строка 379 · function

```
int32 FDataflowArrayOutput::GetContainerIndex() const
```

AST · строки 379–379

```
379 Возвращает Index
```

<a id="sym-1271688"></a>

## FDataflowArrayOutput::GetContainerElementOffset

Source/Runtime/Dataflow/Core/Public/Dataflow/DataflowInputOutput.h, строка 380 · function

```
uint32 FDataflowArrayOutput::GetContainerElementOffset() const
```

AST · строки 380–380

```
380 Возвращает ElementOffset
```

<a id="sym-1271689"></a>

## FDataflowInput::GetValue

Source/Runtime/Dataflow/Core/Public/Dataflow/DataflowInputOutput.h, строка 393 · function

```
const T & FDataflowInput::GetValue(UE::Dataflow::FContext & Context,const T & Default) const
```

Границы Ctags · строки 393–413

```
395 Вызывает CheckRequired(Context)
396 Если (const FDataflowOutput* ConnectionOut = GetConnection())
398   Если (ConnectionOut->HasFrozenValue())
400     Возвращает ConnectionOut->GetFrozenValue(Default)
402   Если (!ConnectionOut->Evaluate(Context))
404     Вызывает Context.SetData(ConnectionOut->CacheKey(), Property, Default, GetOwningNodeGuid(), GetOwningNodeValueHash(), GetOwningNodeTimestamp())
406   Если (Context.HasData(ConnectionOut->CacheKey()))
408     Объявляет — const T& Data = Context.GetData(ConnectionOut->CacheKey(), Property, Default);
409     Возвращает Data
412 Возвращает Default
```

<a id="sym-1271690"></a>

## FDataflowInput::GetValueFromAnyType

Source/Runtime/Dataflow/Core/Public/Dataflow/DataflowInputOutput.h, строка 416 · function

```
TAnyType::FStorageType FDataflowInput::GetValueFromAnyType(UE::Dataflow::FContext & Context,const typename TAnyType::FStorageType & Default) const
```

AST · строки 416–445

```
418 Вызывает CheckRequired(Context)
419 Объявляет — typename TAnyType::FStorageType ReturnValue = Default;
420 Если (const FDataflowOutput* ConnectionOut = GetConnection())
422   Если (ConnectionOut->HasFrozenValue())
424     Возвращает ConnectionOut->GetFrozenValue(Default)
426   Если (ConnectionOut->Evaluate(Context))
428     Если (const TUniquePtr<UE::Dataflow::FContextCacheElementBase>* CacheEntry = Context.GetDataImpl(ConnectionOut->CacheKey()))
430       Если (*CacheEntry)
432         Вызывает TAnyType::FPolicyType::VisitPolicyByType(GetType(), [this, &Context, &CacheEntry, &ReturnValue](auto SingleTypePolicy) { using FSingleType = typename decltype(SingleTypePolicy)::FType; FSingleType Default{}; const FSingleType& CachedValue = (*CacheEntry)->GetTypedData<FSingleType>(Context, nullptr, Default); FDataflowConverter<typename TAnyType::FStorageType>::From(CachedValue, ReturnValue); })
444 Возвращает ReturnValue
```

<a id="sym-1271691"></a>

## FDataflowInput::GetValueFromAnyType::__anon47b67c690502

Source/Runtime/Dataflow/Core/Public/Dataflow/DataflowInputOutput.h, строка 434 · function

```
FDataflowInput::GetValueFromAnyType::__anon47b67c690502(auto SingleTypePolicy)
```

Лямбда AST · строки 434–439

```
433 Захват лямбды — [this, &Context, &CacheEntry, &ReturnValue]
435 Операция — using FSingleType = typename decltype(SingleTypePolicy)::FType;
436 Объявляет — FSingleType Default{};
437 Объявляет — const FSingleType& CachedValue = (*CacheEntry)->GetTypedData<FSingleType>(Context, nullptr, Default);
438 Вызывает FDataflowConverter<typename TAnyType::FStorageType>::From(CachedValue, ReturnValue)
```

<a id="sym-1271692"></a>

## FDataflowInput::GetValueFromAnyType

Source/Runtime/Dataflow/Core/Public/Dataflow/DataflowInputOutput.h, строка 448 · function

```
UE::Dataflow::FContextValue FDataflowInput::GetValueFromAnyType(UE::Dataflow::FContext & Context) const
```

AST · строки 448–465

```
450 Вызывает CheckRequired(Context)
451 Объявляет — UE::Dataflow::FContextCacheKey CacheKey = 0;
452 Если (const FDataflowOutput* ConnectionOut = GetConnection())
454   Если (ConnectionOut->HasFrozenValue())
457     Вызывает ensure(false)
459   Иначе
459     Если (ConnectionOut->Evaluate(Context))
461       Записывает в CacheKey значение ConnectionOut->CacheKey()
464 Возвращает UE::Dataflow::FContextValue(Context, CacheKey)
```

<a id="sym-1271693"></a>

## FDataflowInput::GetValueParallel

Source/Runtime/Dataflow/Core/Public/Dataflow/DataflowInputOutput.h, строка 469 · function

```
TFuture<const T &> FDataflowInput::GetValueParallel(UE::Dataflow::FContext & Context,const T & Default) const
```

AST · строки 469–472

```
471 Возвращает Async(EAsyncExecution::TaskGraph, [&]() -> const T& { return this->GetValue<T>(Context, Default); })
```

<a id="sym-1271694"></a>

## FDataflowInput::GetValueParallel::__anon47b67c690602

Source/Runtime/Dataflow/Core/Public/Dataflow/DataflowInputOutput.h, строка 471 · function

```
const T & FDataflowInput::GetValueParallel::__anon47b67c690602()
```

Лямбда AST · строки 471–471

```
471 Захват лямбды — [&]
471 Возвращает this->GetValue<T>(Context, Default)
```

<a id="sym-1271695"></a>

## FDataflowNodeDelegates::DECLARE_MULTICAST_DELEGATE_OneParam

Source/Runtime/Dataflow/Core/Public/Dataflow/DataflowNode.h, строка 36 · prototype

```
FDataflowNodeDelegates::DECLARE_MULTICAST_DELEGATE_OneParam(FOnNodeInvalidated,FDataflowNode &)
```

Явное объявление · строки 36–36

```
Объявляет многоадресный делегат. Аргументы объявления — (FOnNodeInvalidated,FDataflowNode &). Вызов макроса создаёт тип; выполнение привязанных обработчиков происходит при обращении к экземпляру делегата.
Source/Runtime/Core/Public/Delegates/DelegateCombinations.h:49  UE_PRIVATE_DECLARE_MULTICAST_DELEGATE(DelegateName, void(Param1Type))
```

<a id="sym-1271696"></a>

## FDataflowNode::FDataflowNode

Source/Runtime/Dataflow/Core/Public/Dataflow/DataflowNode.h, строка 77 · prototype

```
FDataflowNode::FDataflowNode()
```

[Разбор связанной реализации](symbols-1271.md#sym-1270801)

<a id="sym-1271697"></a>

## FDataflowNode::FDataflowNode

Source/Runtime/Dataflow/Core/Public/Dataflow/DataflowNode.h, строка 78 · prototype

```
FDataflowNode::FDataflowNode(const UE::Dataflow::FNodeParameters & Param,FGuid InGuid=FGuid::NewGuid ())
```

[Разбор связанной реализации](symbols-1271.md#sym-1270802)

<a id="sym-1271698"></a>

## FDataflowNode::~FDataflowNode

Source/Runtime/Dataflow/Core/Public/Dataflow/DataflowNode.h, строка 81 · function

```
PRAGMA_DISABLE_DEPRECATION_WARNINGS FDataflowNode::~FDataflowNode()
```

AST · строки 81–81

```
81 Вызывает ClearInputs()
81 Вызывает ClearOutputs()
```

<a id="sym-1271699"></a>

## FDataflowNode::operator =

Source/Runtime/Dataflow/Core/Public/Dataflow/DataflowNode.h, строка 86 · function

```
PRAGMA_ENABLE_DEPRECATION_WARNINGS FDataflowNode & FDataflowNode::operator =(const FDataflowNode & Other)
```

Границы Ctags · строки 86–90

```
88 Вызывает checkNoEntry()
89 Возвращает *this
```

<a id="sym-1271700"></a>

## FDataflowNode::GetGuid

Source/Runtime/Dataflow/Core/Public/Dataflow/DataflowNode.h, строка 92 · function

```
FGuid FDataflowNode::GetGuid() const
```

AST · строки 92–92

```
92 Возвращает Guid
```

<a id="sym-1271701"></a>

## FDataflowNode::GetName

Source/Runtime/Dataflow/Core/Public/Dataflow/DataflowNode.h, строка 93 · function

```
FName FDataflowNode::GetName() const
```

AST · строки 93–93

```
93 Возвращает Name
```

<a id="sym-1271702"></a>

## FDataflowNode::SetName

Source/Runtime/Dataflow/Core/Public/Dataflow/DataflowNode.h, строка 94 · function

```
void FDataflowNode::SetName(FName InName)
```

Выполняет присваивание Name из InName. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 94–94

```
94 Записывает в Name значение InName
```

<a id="sym-1271703"></a>

## FDataflowNode::GetTimestamp

Source/Runtime/Dataflow/Core/Public/Dataflow/DataflowNode.h, строка 95 · function

```
UE::Dataflow::FTimestamp FDataflowNode::GetTimestamp() const
```

AST · строки 95–95

```
95 Возвращает LastModifiedTimestamp
```

<a id="sym-1271704"></a>

## FDataflowNode::GetValueHash

Source/Runtime/Dataflow/Core/Public/Dataflow/DataflowNode.h, строка 96 · prototype

```
uint32 FDataflowNode::GetValueHash()
```

[Разбор связанной реализации](symbols-1271.md#sym-1270865)

<a id="sym-1271705"></a>

## FDataflowNode::StaticType

Source/Runtime/Dataflow/Core/Public/Dataflow/DataflowNode.h, строка 98 · function

```
FName FDataflowNode::StaticType()
```

Возвращает результат FName с аргументами "FDataflowNode". Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 98–98

```
98 Возвращает FName("FDataflowNode")
```

<a id="sym-1271706"></a>

## FDataflowNode::GetType

Source/Runtime/Dataflow/Core/Public/Dataflow/DataflowNode.h, строка 99 · function

```
FName FDataflowNode::GetType() const
```

Возвращает результат StaticType без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 99–99

```
99 Возвращает StaticType()
```

<a id="sym-1271707"></a>

## FDataflowNode::GetDisplayName

Source/Runtime/Dataflow/Core/Public/Dataflow/DataflowNode.h, строка 100 · function

```
FName FDataflowNode::GetDisplayName() const
```

AST · строки 100–100

```
100 Возвращает ""
```

<a id="sym-1271708"></a>

## FDataflowNode::GetCategory

Source/Runtime/Dataflow/Core/Public/Dataflow/DataflowNode.h, строка 101 · function

```
FName FDataflowNode::GetCategory() const
```

AST · строки 101–101

```
101 Возвращает ""
```

<a id="sym-1271709"></a>

## FDataflowNode::GetTags

Source/Runtime/Dataflow/Core/Public/Dataflow/DataflowNode.h, строка 102 · function

```
FString FDataflowNode::GetTags() const
```

AST · строки 102–102

```
102 Возвращает ""
```

<a id="sym-1271710"></a>

## FDataflowNode::GetToolTip

Source/Runtime/Dataflow/Core/Public/Dataflow/DataflowNode.h, строка 103 · prototype

```
FString FDataflowNode::GetToolTip() const
```

[Разбор связанной реализации](symbols-1271.md#sym-1270870)

<a id="sym-1271711"></a>

## FDataflowNode::GetPinToolTip

Source/Runtime/Dataflow/Core/Public/Dataflow/DataflowNode.h, строка 104 · prototype

```
FString FDataflowNode::GetPinToolTip(const FName & PropertyName,const UE::Dataflow::FPin::EDirection Direction=UE::Dataflow::FPin::EDirection::NONE) const
```

[Разбор связанной реализации](symbols-1271.md#sym-1270872)

<a id="sym-1271712"></a>

## FDataflowNode::GetPinDisplayName

Source/Runtime/Dataflow/Core/Public/Dataflow/DataflowNode.h, строка 105 · prototype

```
FText FDataflowNode::GetPinDisplayName(const FName & PropertyName,const UE::Dataflow::FPin::EDirection Direction=UE::Dataflow::FPin::EDirection::NONE) const
```

[Разбор связанной реализации](symbols-1271.md#sym-1270871)

<a id="sym-1271713"></a>

## FDataflowNode::GetPinMetaData

Source/Runtime/Dataflow/Core/Public/Dataflow/DataflowNode.h, строка 106 · prototype

```
TArray<FString> FDataflowNode::GetPinMetaData(const FName & PropertyName,const UE::Dataflow::FPin::EDirection Direction=UE::Dataflow::FPin::EDirection::NONE) const
```

[Разбор связанной реализации](symbols-1271.md#sym-1270873)

<a id="sym-1271714"></a>

## FDataflowNode::GetRenderParameters

Source/Runtime/Dataflow/Core/Public/Dataflow/DataflowNode.h, строка 107 · function

```
TArray<UE::Dataflow::FRenderingParameter> FDataflowNode::GetRenderParameters() const
```

Возвращает результат GetRenderParametersImpl без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 107–107

```
107 Возвращает GetRenderParametersImpl()
```

<a id="sym-1271715"></a>

## FDataflowNode::HasRenderCollectionPrimitives

Source/Runtime/Dataflow/Core/Public/Dataflow/DataflowNode.h, строка 110 · function

```
bool FDataflowNode::HasRenderCollectionPrimitives() const
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 110–113

```
112 Возвращает false
```

<a id="sym-1271716"></a>

## FDataflowNode::CanDebugDraw

Source/Runtime/Dataflow/Core/Public/Dataflow/DataflowNode.h, строка 129 · function

```
bool FDataflowNode::CanDebugDraw() const
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 129–132

```
131 Возвращает false
```

<a id="sym-1271717"></a>

## FDataflowNode::CanDebugDrawViewMode

Source/Runtime/Dataflow/Core/Public/Dataflow/DataflowNode.h, строка 134 · function

```
bool FDataflowNode::CanDebugDrawViewMode(const FName & ViewModeName) const
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 134–137

```
136 Возвращает false
```

<a id="sym-1271718"></a>

## FDataflowNode::DebugDraw

Source/Runtime/Dataflow/Core/Public/Dataflow/DataflowNode.h, строка 139 · function

```
void FDataflowNode::DebugDraw(UE::Dataflow::FContext & Context,IDataflowDebugDrawInterface & DataflowRenderingInterface,const FDebugDrawParameters & DebugDrawParameters) const
```

AST · строки 139–141

```
141 Пустое тело функции.
```

<a id="sym-1271719"></a>

## FDataflowNode::OnDoubleClicked

Source/Runtime/Dataflow/Core/Public/Dataflow/DataflowNode.h, строка 143 · function

```
void FDataflowNode::OnDoubleClicked(UE::Dataflow::FContext * Context) const
```

Границы Ctags · строки 143–143

```
143 Пустое тело функции.
```

<a id="sym-1271720"></a>

## FDataflowNode::GetPins

Source/Runtime/Dataflow/Core/Public/Dataflow/DataflowNode.h, строка 150 · prototype

```
TArray<UE::Dataflow::FPin> FDataflowNode::GetPins() const
```

[Разбор связанной реализации](symbols-1271.md#sym-1270840)

<a id="sym-1271721"></a>

## FDataflowNode::AddPins

Source/Runtime/Dataflow/Core/Public/Dataflow/DataflowNode.h, строка 153 · function

```
TArray<UE::Dataflow::FPin> FDataflowNode::AddPins()
```

AST · строки 153–156

```
155 Возвращает TArray<UE::Dataflow::FPin>()
```

<a id="sym-1271722"></a>

## FDataflowNode::CanAddPin

Source/Runtime/Dataflow/Core/Public/Dataflow/DataflowNode.h, строка 158 · function

```
bool FDataflowNode::CanAddPin() const
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 158–158

```
158 Возвращает false
```

<a id="sym-1271723"></a>

## FDataflowNode::GetPinsToRemove

Source/Runtime/Dataflow/Core/Public/Dataflow/DataflowNode.h, строка 160 · function

```
TArray<UE::Dataflow::FPin> FDataflowNode::GetPinsToRemove() const
```

AST · строки 160–163

```
162 Возвращает TArray<UE::Dataflow::FPin>()
```

<a id="sym-1271724"></a>

## FDataflowNode::OnPinRemoved

Source/Runtime/Dataflow/Core/Public/Dataflow/DataflowNode.h, строка 168 · function

```
void FDataflowNode::OnPinRemoved(const UE::Dataflow::FPin & Pin)
```

AST · строки 168–168

```
168 Пустое тело функции.
```

<a id="sym-1271725"></a>

## FDataflowNode::CanRemovePin

Source/Runtime/Dataflow/Core/Public/Dataflow/DataflowNode.h, строка 170 · function

```
bool FDataflowNode::CanRemovePin() const
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 170–170

```
170 Возвращает false
```

<a id="sym-1271726"></a>

## FDataflowNode::InputSupportsType

Source/Runtime/Dataflow/Core/Public/Dataflow/DataflowNode.h, строка 173 · prototype

```
bool FDataflowNode::InputSupportsType(FName Name,FName Type) const
```

[Разбор связанной реализации](symbols-1271.md#sym-1270807)

<a id="sym-1271727"></a>

## FDataflowNode::OutputSupportsType

Source/Runtime/Dataflow/Core/Public/Dataflow/DataflowNode.h, строка 174 · prototype

```
bool FDataflowNode::OutputSupportsType(FName Name,FName Type) const
```

[Разбор связанной реализации](symbols-1271.md#sym-1270806)

<a id="sym-1271728"></a>

## FDataflowNode::AddInput

Source/Runtime/Dataflow/Core/Public/Dataflow/DataflowNode.h, строка 176 · prototype

```
void FDataflowNode::AddInput(FDataflowInput * InPtr)
```

[Разбор связанной реализации](symbols-1271.md#sym-1270808)

<a id="sym-1271729"></a>

## FDataflowNode::GetNumInputs

Source/Runtime/Dataflow/Core/Public/Dataflow/DataflowNode.h, строка 177 · prototype

```
int32 FDataflowNode::GetNumInputs() const
```

[Разбор связанной реализации](symbols-1271.md#sym-1270809)

<a id="sym-1271730"></a>

## FDataflowNode::GetInputs

Source/Runtime/Dataflow/Core/Public/Dataflow/DataflowNode.h, строка 178 · prototype

```
TArray<FDataflowInput * > FDataflowNode::GetInputs() const
```

[Разбор связанной реализации](symbols-1271.md#sym-1270817)

<a id="sym-1271731"></a>

## FDataflowNode::ClearInputs

Source/Runtime/Dataflow/Core/Public/Dataflow/DataflowNode.h, строка 179 · prototype

```
void FDataflowNode::ClearInputs()
```

[Разбор связанной реализации](symbols-1271.md#sym-1270818)

<a id="sym-1271732"></a>

## FDataflowNode::HasHideableInputs

Source/Runtime/Dataflow/Core/Public/Dataflow/DataflowNode.h, строка 180 · prototype

```
bool FDataflowNode::HasHideableInputs() const
```

[Разбор связанной реализации](symbols-1271.md#sym-1270819)

<a id="sym-1271733"></a>

## FDataflowNode::HasHiddenInputs

Source/Runtime/Dataflow/Core/Public/Dataflow/DataflowNode.h, строка 181 · prototype

```
bool FDataflowNode::HasHiddenInputs() const
```

[Разбор связанной реализации](symbols-1271.md#sym-1270820)

<a id="sym-1271734"></a>

## FDataflowNode::FindConnection

Source/Runtime/Dataflow/Core/Public/Dataflow/DataflowNode.h, строка 183 · prototype

```
const FDataflowConnection * FDataflowNode::FindConnection(const UE::Dataflow::FConnectionKey & Key) const
```

[Разбор связанной реализации](symbols-1271.md#sym-1270804)

<a id="sym-1271735"></a>

## FDataflowNode::FindConnection

Source/Runtime/Dataflow/Core/Public/Dataflow/DataflowNode.h, строка 184 · prototype

```
FDataflowConnection * FDataflowNode::FindConnection(const UE::Dataflow::FConnectionKey & Key)
```

[Разбор связанной реализации](symbols-1271.md#sym-1270803)

<a id="sym-1271736"></a>

## FDataflowNode::FindConnection

Source/Runtime/Dataflow/Core/Public/Dataflow/DataflowNode.h, строка 185 · prototype

```
FDataflowConnection * FDataflowNode::FindConnection(const UE::Dataflow::FConnectionReference & Reference)
```

[Разбор связанной реализации](symbols-1271.md#sym-1270805)

<a id="sym-1271737"></a>

## FDataflowNode::FindInput

Source/Runtime/Dataflow/Core/Public/Dataflow/DataflowNode.h, строка 187 · prototype

```
FDataflowInput * FDataflowNode::FindInput(FName Name)
```

[Разбор связанной реализации](symbols-1271.md#sym-1270810)

<a id="sym-1271738"></a>

## FDataflowNode::FindInput

Source/Runtime/Dataflow/Core/Public/Dataflow/DataflowNode.h, строка 188 · prototype

```
FDataflowInput * FDataflowNode::FindInput(const UE::Dataflow::FConnectionKey & Key)
```

[Разбор связанной реализации](symbols-1271.md#sym-1270814)

<a id="sym-1271739"></a>

## FDataflowNode::FindInput

Source/Runtime/Dataflow/Core/Public/Dataflow/DataflowNode.h, строка 190 · prototype

```
FDataflowInput * FDataflowNode::FindInput(const UE::Dataflow::FConnectionReference & Reference)
```

[Разбор связанной реализации](symbols-1271.md#sym-1270815)

Комментарий исходника

```
This version can find array inputs if only the Reference is supplied by searching through all inputs
```

<a id="sym-1271740"></a>

## FDataflowNode::FindInput

Source/Runtime/Dataflow/Core/Public/Dataflow/DataflowNode.h, строка 191 · prototype

```
const FDataflowInput * FDataflowNode::FindInput(FName Name) const
```

[Разбор связанной реализации](symbols-1271.md#sym-1270811)

<a id="sym-1271741"></a>

## FDataflowNode::FindInput

Source/Runtime/Dataflow/Core/Public/Dataflow/DataflowNode.h, строка 192 · prototype

```
const FDataflowInput * FDataflowNode::FindInput(const UE::Dataflow::FConnectionKey & Key) const
```

[Разбор связанной реализации](symbols-1271.md#sym-1270812)

<a id="sym-1271742"></a>

## FDataflowNode::FindInput

Source/Runtime/Dataflow/Core/Public/Dataflow/DataflowNode.h, строка 194 · prototype

```
const FDataflowInput * FDataflowNode::FindInput(const UE::Dataflow::FConnectionReference & Reference) const
```

[Разбор связанной реализации](symbols-1271.md#sym-1270813)

Комментарий исходника

```
This version can find array inputs if only the Reference is supplied by searching through all inputs
```

<a id="sym-1271743"></a>

## FDataflowNode::FindInput

Source/Runtime/Dataflow/Core/Public/Dataflow/DataflowNode.h, строка 195 · prototype

```
const FDataflowInput * FDataflowNode::FindInput(const FGuid & InGuid) const
```

[Разбор связанной реализации](symbols-1271.md#sym-1270816)

<a id="sym-1271744"></a>

## FDataflowNode::AddOutput

Source/Runtime/Dataflow/Core/Public/Dataflow/DataflowNode.h, строка 197 · prototype

```
void FDataflowNode::AddOutput(FDataflowOutput * InPtr)
```

[Разбор связанной реализации](symbols-1271.md#sym-1270821)

<a id="sym-1271745"></a>

## FDataflowNode::NumOutputs

Source/Runtime/Dataflow/Core/Public/Dataflow/DataflowNode.h, строка 198 · prototype

```
int FDataflowNode::NumOutputs() const
```

Реализация для этой записи пока не установлена.

<a id="sym-1271746"></a>

## FDataflowNode::GetOutputs

Source/Runtime/Dataflow/Core/Public/Dataflow/DataflowNode.h, строка 199 · prototype

```
TArray<FDataflowOutput * > FDataflowNode::GetOutputs() const
```

[Разбор связанной реализации](symbols-1271.md#sym-1270832)

<a id="sym-1271747"></a>

## FDataflowNode::ClearOutputs

Source/Runtime/Dataflow/Core/Public/Dataflow/DataflowNode.h, строка 200 · prototype

```
void FDataflowNode::ClearOutputs()
```

[Разбор связанной реализации](symbols-1271.md#sym-1270833)

<a id="sym-1271748"></a>

## FDataflowNode::HasHideableOutputs

Source/Runtime/Dataflow/Core/Public/Dataflow/DataflowNode.h, строка 201 · prototype

```
bool FDataflowNode::HasHideableOutputs() const
```

[Разбор связанной реализации](symbols-1271.md#sym-1270834)

<a id="sym-1271749"></a>

## FDataflowNode::HasHiddenOutputs

Source/Runtime/Dataflow/Core/Public/Dataflow/DataflowNode.h, строка 202 · prototype

```
bool FDataflowNode::HasHiddenOutputs() const
```

[Разбор связанной реализации](symbols-1271.md#sym-1270835)

<a id="sym-1271750"></a>

## FDataflowNode::FindOutput

Source/Runtime/Dataflow/Core/Public/Dataflow/DataflowNode.h, строка 204 · prototype

```
FDataflowOutput * FDataflowNode::FindOutput(FName Name)
```

[Разбор связанной реализации](symbols-1271.md#sym-1270823)

<a id="sym-1271751"></a>

## FDataflowNode::FindOutput

Source/Runtime/Dataflow/Core/Public/Dataflow/DataflowNode.h, строка 205 · prototype

```
FDataflowOutput * FDataflowNode::FindOutput(uint32 GuidHash)
```

[Разбор связанной реализации](symbols-1271.md#sym-1270822)

<a id="sym-1271752"></a>

## FDataflowNode::FindOutput

Source/Runtime/Dataflow/Core/Public/Dataflow/DataflowNode.h, строка 206 · prototype

```
FDataflowOutput * FDataflowNode::FindOutput(const UE::Dataflow::FConnectionKey & Key)
```

[Разбор связанной реализации](symbols-1271.md#sym-1270828)

<a id="sym-1271753"></a>

## FDataflowNode::FindOutput

Source/Runtime/Dataflow/Core/Public/Dataflow/DataflowNode.h, строка 207 · prototype

```
FDataflowOutput * FDataflowNode::FindOutput(const UE::Dataflow::FConnectionReference & Reference)
```

[Разбор связанной реализации](symbols-1271.md#sym-1270829)

<a id="sym-1271754"></a>

## FDataflowNode::FindOutput

Source/Runtime/Dataflow/Core/Public/Dataflow/DataflowNode.h, строка 208 · prototype

```
const FDataflowOutput * FDataflowNode::FindOutput(FName Name) const
```

[Разбор связанной реализации](symbols-1271.md#sym-1270824)

<a id="sym-1271755"></a>

## FDataflowNode::FindOutput

Source/Runtime/Dataflow/Core/Public/Dataflow/DataflowNode.h, строка 209 · prototype

```
const FDataflowOutput * FDataflowNode::FindOutput(uint32 GuidHash) const
```

[Разбор связанной реализации](symbols-1271.md#sym-1270825)

<a id="sym-1271756"></a>

## FDataflowNode::FindOutput

Source/Runtime/Dataflow/Core/Public/Dataflow/DataflowNode.h, строка 210 · prototype

```
const FDataflowOutput * FDataflowNode::FindOutput(const UE::Dataflow::FConnectionKey & Key) const
```

[Разбор связанной реализации](symbols-1271.md#sym-1270826)

<a id="sym-1271757"></a>

## FDataflowNode::FindOutput

Source/Runtime/Dataflow/Core/Public/Dataflow/DataflowNode.h, строка 211 · prototype

```
const FDataflowOutput * FDataflowNode::FindOutput(const UE::Dataflow::FConnectionReference & Reference) const
```

[Разбор связанной реализации](symbols-1271.md#sym-1270827)

<a id="sym-1271758"></a>

## FDataflowNode::FindOutput

Source/Runtime/Dataflow/Core/Public/Dataflow/DataflowNode.h, строка 212 · prototype

```
const FDataflowOutput * FDataflowNode::FindOutput(const FGuid & InGuid) const
```

[Разбор связанной реализации](symbols-1271.md#sym-1270830)

<a id="sym-1271759"></a>

## FDataflowNode::TryRenameInput

Source/Runtime/Dataflow/Core/Public/Dataflow/DataflowNode.h, строка 214 · prototype

```
bool FDataflowNode::TryRenameInput(const UE::Dataflow::FConnectionReference & Reference,FName NewName)
```

[Разбор связанной реализации](symbols-1271.md#sym-1270836)

<a id="sym-1271760"></a>

## FDataflowNode::TryRenameInput

Source/Runtime/Dataflow/Core/Public/Dataflow/DataflowNode.h, строка 215 · prototype

```
bool FDataflowNode::TryRenameInput(FDataflowInput & InputToRename,FName NewName)
```

[Разбор связанной реализации](symbols-1271.md#sym-1270837)

<a id="sym-1271761"></a>

## FDataflowNode::TryRenameOutput

Source/Runtime/Dataflow/Core/Public/Dataflow/DataflowNode.h, строка 216 · prototype

```
bool FDataflowNode::TryRenameOutput(const UE::Dataflow::FConnectionReference & Reference,FName NewName)
```

[Разбор связанной реализации](symbols-1271.md#sym-1270838)

<a id="sym-1271762"></a>

## FDataflowNode::TryRenameOutput

Source/Runtime/Dataflow/Core/Public/Dataflow/DataflowNode.h, строка 217 · prototype

```
bool FDataflowNode::TryRenameOutput(FDataflowOutput & OutputToRename,FName NewName)
```

[Разбор связанной реализации](symbols-1271.md#sym-1270839)

<a id="sym-1271763"></a>

## FDataflowNode::GetPropertyOffset

Source/Runtime/Dataflow/Core/Public/Dataflow/DataflowNode.h, строка 220 · prototype

```
uint32 FDataflowNode::GetPropertyOffset(const FName & PropertyFullName) const
```

[Разбор связанной реализации](symbols-1271.md#sym-1270851)

Комментарий исходника

```
Return a property's byte offset from the dataflow base node address using the full property name (must includes its parent struct property names). Does not work with array properties.
```

<a id="sym-1271764"></a>

## FDataflowNode::Serialize

Source/Runtime/Dataflow/Core/Public/Dataflow/DataflowNode.h, строка 232 · function

```
void FDataflowNode::Serialize(FArchive & Ar)
```

AST · строки 232–232

```
232 Пустое тело функции.
```

<a id="sym-1271765"></a>

## FDataflowNode::PostSerialize

Source/Runtime/Dataflow/Core/Public/Dataflow/DataflowNode.h, строка 235 · function

```
void FDataflowNode::PostSerialize(const FArchive & Ar)
```

AST · строки 235–235

```
235 Пустое тело функции.
```

<a id="sym-1271766"></a>

## FDataflowNode::RedirectSerializedInput

Source/Runtime/Dataflow/Core/Public/Dataflow/DataflowNode.h, строка 238 · function

```
FDataflowInput * FDataflowNode::RedirectSerializedInput(const FName & MissingInputName)
```

Возвращает пустой указатель при каждом вызове этой реализации.

AST · строки 238–238

```
238 Возвращает nullptr
```

<a id="sym-1271767"></a>

## FDataflowNode::RedirectSerializedOutput

Source/Runtime/Dataflow/Core/Public/Dataflow/DataflowNode.h, строка 240 · function

```
FDataflowOutput * FDataflowNode::RedirectSerializedOutput(const FName & MissingOutputName)
```

Возвращает пустой указатель при каждом вызове этой реализации.

AST · строки 240–240

```
240 Возвращает nullptr
```

<a id="sym-1271768"></a>

## FDataflowNode::SerializeInternal

Source/Runtime/Dataflow/Core/Public/Dataflow/DataflowNode.h, строка 246 · function

```
void FDataflowNode::SerializeInternal(FArchive & Ar)
```

Передаёт управление check с аргументами false. Сам вызов записан как отдельная инструкция.

AST · строки 246–246

```
246 Вызывает check(false)
```

<a id="sym-1271769"></a>

## FDataflowNode::NewStructOnScope

Source/Runtime/Dataflow/Core/Public/Dataflow/DataflowNode.h, строка 247 · function

```
FStructOnScope * FDataflowNode::NewStructOnScope()
```

Возвращает пустой указатель при каждом вызове этой реализации.

AST · строки 247–247

```
247 Возвращает nullptr
```

<a id="sym-1271770"></a>

## FDataflowNode::TypedScriptStruct

Source/Runtime/Dataflow/Core/Public/Dataflow/DataflowNode.h, строка 248 · function

```
const UScriptStruct * FDataflowNode::TypedScriptStruct() const
```

Возвращает пустой указатель при каждом вызове этой реализации.

AST · строки 248–248

```
248 Возвращает nullptr
```

<a id="sym-1271771"></a>

## FDataflowNode::NewStructOnScopeConst

Source/Runtime/Dataflow/Core/Public/Dataflow/DataflowNode.h, строка 250 · prototype

```
TUniquePtr<const FStructOnScope> FDataflowNode::NewStructOnScopeConst() const
```

[Разбор связанной реализации](symbols-1271.md#sym-1270869)

<a id="sym-1271772"></a>

## FDataflowNode::RegisterInputConnection

Source/Runtime/Dataflow/Core/Public/Dataflow/DataflowNode.h, строка 254 · function

```
FDataflowInput & FDataflowNode::RegisterInputConnection(const UE::Dataflow::TConnectionReference<T> & Reference,const FName & PropertyName=NAME_None)
```

Границы Ctags · строки 254–262

```
256 Объявляет — FDataflowInput& Input = RegisterInputConnectionInternal(Reference, PropertyName);
257 Если (std::is_base_of_v<FDataflowAnyType, T>)
259   Вызывает Input.SetTypePolicy(T::FPolicyType::GetInterface())
261 Возвращает Input
```

<a id="sym-1271773"></a>

## FDataflowNode::RegisterInputConnection

Source/Runtime/Dataflow/Core/Public/Dataflow/DataflowNode.h, строка 265 · function

```
FDataflowInput & FDataflowNode::RegisterInputConnection(const T * Reference,const FName & PropertyName=NAME_None)
```

Границы Ctags · строки 265–268

```
267 Возвращает RegisterInputConnection(UE::Dataflow::TConnectionReference<T>(Reference), PropertyName)
```

<a id="sym-1271774"></a>

## FDataflowNode::RegisterOutputConnection

Source/Runtime/Dataflow/Core/Public/Dataflow/DataflowNode.h, строка 271 · function

```
FDataflowOutput & FDataflowNode::RegisterOutputConnection(const UE::Dataflow::TConnectionReference<T> & Reference,const UE::Dataflow::TConnectionReference<T> & Passthrough=UE::Dataflow::TConnectionReference<T> (nullptr),const FName & PropertyName=NAME_None)
```

Границы Ctags · строки 271–284

```
273 Объявляет — FDataflowOutput& Output = RegisterOutputConnectionInternal(Reference, PropertyName);
274 Если (std::is_base_of_v<FDataflowAnyType, T>)
276   Вызывает Output.SetTypePolicy(T::FPolicyType::GetInterface())
279 Если (Passthrough.Reference != nullptr)
281   Вызывает Output.SetPassthroughInput(Passthrough)
283 Возвращает Output
```

<a id="sym-1271775"></a>

## FDataflowNode::RegisterOutputConnection

Source/Runtime/Dataflow/Core/Public/Dataflow/DataflowNode.h, строка 287 · function

```
FDataflowOutput & FDataflowNode::RegisterOutputConnection(const T * Reference,const T * Passthrough=nullptr,const FName & PropertyName=NAME_None)
```

Границы Ctags · строки 287–290

```
289 Возвращает RegisterOutputConnection(UE::Dataflow::TConnectionReference<T>(Reference), UE::Dataflow::TConnectionReference<T>(Passthrough), PropertyName)
```

<a id="sym-1271776"></a>

## FDataflowNode::RegisterInputArrayConnection

Source/Runtime/Dataflow/Core/Public/Dataflow/DataflowNode.h, строка 293 · function

```
FDataflowInput & FDataflowNode::RegisterInputArrayConnection(const UE::Dataflow::TConnectionReference<T> & Reference,const FName & ElementPropertyName=NAME_None,const FName & ArrayPropertyName=NAME_None)
```

Границы Ctags · строки 293–302

```
296 Объявляет — FDataflowInput& Input = RegisterInputArrayConnectionInternal(Reference, ElementPropertyName, ArrayPropertyName);
297 Если (std::is_base_of_v<FDataflowAnyType, T>)
299   Вызывает Input.SetTypePolicy(T::FPolicyType::GetInterface())
301 Возвращает Input
```

<a id="sym-1271777"></a>

## FDataflowNode::FindOrRegisterInputArrayConnection

Source/Runtime/Dataflow/Core/Public/Dataflow/DataflowNode.h, строка 305 · function

```
FDataflowInput & FDataflowNode::FindOrRegisterInputArrayConnection(const UE::Dataflow::TConnectionReference<T> & Reference,const FName & ElementPropertyName=NAME_None,const FName & ArrayPropertyName=NAME_None)
```

Границы Ctags · строки 305–319

```
308 Если (FDataflowInput* const FoundInput = FindInput(Reference))
310   Возвращает *FoundInput
313 Объявляет — FDataflowInput& Input = RegisterInputArrayConnectionInternal(Reference, ElementPropertyName, ArrayPropertyName);
314 Если (std::is_base_of_v<FDataflowAnyType, T>)
316   Вызывает Input.SetTypePolicy(T::FPolicyType::GetInterface())
318 Возвращает Input
```

<a id="sym-1271778"></a>

## FDataflowNode::RegisterOutputArrayConnection

Source/Runtime/Dataflow/Core/Public/Dataflow/DataflowNode.h, строка 322 · function

```
FDataflowOutput & FDataflowNode::RegisterOutputArrayConnection(const UE::Dataflow::TConnectionReference<T> & Reference,const FName & ElementPropertyName=NAME_None,const FName & ArrayPropertyName=NAME_None)
```

Границы Ctags · строки 322–331

```
325 Объявляет — FDataflowOutput& Output = RegisterOutputArrayConnectionInternal(Reference, ElementPropertyName, ArrayPropertyName);
326 Если (std::is_base_of_v<FDataflowAnyType, T>)
328   Вызывает Output.SetTypePolicy(T::FPolicyType::GetInterface())
330 Возвращает Output
```

<a id="sym-1271779"></a>

## FDataflowNode::FindOrRegisterOutputArrayConnection

Source/Runtime/Dataflow/Core/Public/Dataflow/DataflowNode.h, строка 334 · function

```
FDataflowOutput & FDataflowNode::FindOrRegisterOutputArrayConnection(const UE::Dataflow::TConnectionReference<T> & Reference,const FName & ElementPropertyName=NAME_None,const FName & ArrayPropertyName=NAME_None)
```

Границы Ctags · строки 334–348

```
337 Если (FDataflowOutput* const FoundOutput = FindOutput(Reference))
339   Возвращает *FoundOutput
342 Объявляет — FDataflowOutput& Output = RegisterOutputArrayConnectionInternal(Reference, ElementPropertyName, ArrayPropertyName);
343 Если (std::is_base_of_v<FDataflowAnyType, T>)
345   Вызывает Output.SetTypePolicy(T::FPolicyType::GetInterface())
347 Возвращает Output
```

<a id="sym-1271780"></a>

## FDataflowNode::UnregisterInputConnection

Source/Runtime/Dataflow/Core/Public/Dataflow/DataflowNode.h, строка 351 · function

```
void FDataflowNode::UnregisterInputConnection(const UE::Dataflow::FConnectionReference & Reference)
```

AST · строки 351–354

```
353 Вызывает UnregisterInputConnection(GetKeyFromReference(Reference))
```

<a id="sym-1271781"></a>

## FDataflowNode::UnregisterInputConnection

Source/Runtime/Dataflow/Core/Public/Dataflow/DataflowNode.h, строка 355 · prototype

```
void FDataflowNode::UnregisterInputConnection(const UE::Dataflow::FConnectionKey & Key)
```

[Разбор связанной реализации](symbols-1271.md#sym-1270862)

<a id="sym-1271782"></a>

## FDataflowNode::UnregisterPinConnection

Source/Runtime/Dataflow/Core/Public/Dataflow/DataflowNode.h, строка 357 · prototype

```
void FDataflowNode::UnregisterPinConnection(const UE::Dataflow::FPin & Pin)
```

[Разбор связанной реализации](symbols-1271.md#sym-1270841)

Комментарий исходника

```
Unregister the connection if one exists matching this pin, then invalidate the graph.
```

<a id="sym-1271783"></a>

## FDataflowNode::UnregisterOutputConnection

Source/Runtime/Dataflow/Core/Public/Dataflow/DataflowNode.h, строка 359 · function

```
void FDataflowNode::UnregisterOutputConnection(const UE::Dataflow::FConnectionReference & Reference)
```

AST · строки 359–362

```
361 Вызывает UnregisterOutputConnection(GetKeyFromReference(Reference))
```

<a id="sym-1271784"></a>

## FDataflowNode::UnregisterOutputConnection

Source/Runtime/Dataflow/Core/Public/Dataflow/DataflowNode.h, строка 363 · prototype

```
void FDataflowNode::UnregisterOutputConnection(const UE::Dataflow::FConnectionKey & Key)
```

[Разбор связанной реализации](symbols-1271.md#sym-1270863)

<a id="sym-1271785"></a>

## FDataflowNode::EvaluateNode

Source/Runtime/Dataflow/Core/Public/Dataflow/DataflowNode.h, строка 375 · prototype

```
bool FDataflowNode::EvaluateNode(UE::Dataflow::FContext & Context) const
```

[Разбор связанной реализации](symbols-1271.md#sym-1270846)

Комментарий исходника

```
This evaluate the node based on the existing state of the outputs
if the node has no output then evaluate will be called with a null output 
otherwise Evaluate will be called for each connected output if it has an outdated cached value in the context
Return true if at least one output was evaluated or forwarded
```

<a id="sym-1271786"></a>

## FDataflowNode::Evaluate

Source/Runtime/Dataflow/Core/Public/Dataflow/DataflowNode.h, строка 377 · function

```
void FDataflowNode::Evaluate(UE::Dataflow::FContext & Context,const FDataflowOutput *) const
```

Передаёт управление ensure с аргументами false. Сам вызов записан как отдельная инструкция.

AST · строки 377–377

```
377 Вызывает ensure(false)
```

<a id="sym-1271787"></a>

## FDataflowNode::EvaluateOnGameThreadOnly

Source/Runtime/Dataflow/Core/Public/Dataflow/DataflowNode.h, строка 379 · function

```
bool FDataflowNode::EvaluateOnGameThreadOnly() const
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 379–379

```
379 Возвращает false
```

<a id="sym-1271788"></a>

## FDataflowNode::Freeze

Source/Runtime/Dataflow/Core/Public/Dataflow/DataflowNode.h, строка 382 · prototype

```
void FDataflowNode::Freeze(UE::Dataflow::FContext & Context)
```

[Разбор связанной реализации](symbols-1271.md#sym-1270842)

Комментарий исходника

```
Freeze the node's outputs.
```

<a id="sym-1271789"></a>

## FDataflowNode::Unfreeze

Source/Runtime/Dataflow/Core/Public/Dataflow/DataflowNode.h, строка 384 · prototype

```
void FDataflowNode::Unfreeze(UE::Dataflow::FContext & Context)
```

[Разбор связанной реализации](symbols-1271.md#sym-1270843)

Комментарий исходника

```
Unfreeze the node's outputs.
```

<a id="sym-1271790"></a>

## FDataflowNode::IsFrozen

Source/Runtime/Dataflow/Core/Public/Dataflow/DataflowNode.h, строка 386 · function

```
bool FDataflowNode::IsFrozen() const
```

AST · строки 386–389

```
388 Возвращает bIsFrozen
```

<a id="sym-1271791"></a>

## FDataflowNode::GetFrozenFroperties

Source/Runtime/Dataflow/Core/Public/Dataflow/DataflowNode.h, строка 391 · function

```
const FInstancedPropertyBag & FDataflowNode::GetFrozenFroperties() const
```

Границы Ctags · строки 391–394

```
393 Возвращает FrozenProperties
```

<a id="sym-1271792"></a>

## FDataflowNode::IsColorOverriden

Source/Runtime/Dataflow/Core/Public/Dataflow/DataflowNode.h, строка 396 · function

```
bool FDataflowNode::IsColorOverriden() const
```

AST с фрагментами · строки 396–401

```
398 Объявляет — PRAGMA_DISABLE_DEPRECATION_WARNINGS // UE_DEPRECATED(5.7, "Will be made private in 5.9, use IsColorOverriden() instead.") return bOverrideColor;
400 Операция — PRAGMA_ENABLE_DEPRECATION_WARNINGS
```

<a id="sym-1271793"></a>

## FDataflowNode::GetOverrideColor

Source/Runtime/Dataflow/Core/Public/Dataflow/DataflowNode.h, строка 403 · function

```
const FLinearColor & FDataflowNode::GetOverrideColor() const
```

Границы Ctags с фрагментами · строки 403–408

```
405 Объявляет — PRAGMA_DISABLE_DEPRECATION_WARNINGS // UE_DEPRECATED(5.7, "Will be made private in 5.9, use GetOverrideColor() instead.") return OverrideColor;
407 Операция — PRAGMA_ENABLE_DEPRECATION_WARNINGS
```

<a id="sym-1271794"></a>

## FDataflowNode::GetActivePropertyName

Source/Runtime/Dataflow/Core/Public/Dataflow/DataflowNode.h, строка 413 · function

```
const FName FDataflowNode::GetActivePropertyName()
```

Возвращает результат GET_MEMBER_NAME_CHECKED с аргументами FDataflowNode, bActive. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 413–416

```
415 Возвращает GET_MEMBER_NAME_CHECKED(FDataflowNode, bActive)
```

<a id="sym-1271795"></a>

## FDataflowNode::IsActive

Source/Runtime/Dataflow/Core/Public/Dataflow/DataflowNode.h, строка 422 · prototype

```
bool FDataflowNode::IsActive(bool bCheckFlagOnly=false) const
```

[Разбор связанной реализации](symbols-1271.md#sym-1270844)

Комментарий исходника

```
If bCheckFlagOnly is false, this function returns true if both the bActive property and the CVAR p.Dataflow.EnableGraphEval are true
If bCheckFlagOnly is true, this function returns true if the bActive property is true
```

<a id="sym-1271796"></a>

## FDataflowNode::GetValue

Source/Runtime/Dataflow/Core/Public/Dataflow/DataflowNode.h, строка 435 · function

```
const T & FDataflowNode::GetValue(UE::Dataflow::FContext & Context,const UE::Dataflow::TConnectionReference<T> & Reference) const
```

Границы Ctags · строки 435–439

```
437 Вызывает checkSlow(FindInput(Reference))
438 Возвращает FindInput(Reference)->template GetValue<T>(Context, *static_cast<const T*>(Reference.Reference))
```

<a id="sym-1271797"></a>

## FDataflowNode::GetValue

Source/Runtime/Dataflow/Core/Public/Dataflow/DataflowNode.h, строка 442 · function

```
TAnyType::FStorageType FDataflowNode::GetValue(UE::Dataflow::FContext & Context,const UE::Dataflow::TConnectionReference<TAnyType> & Reference) const
```

AST · строки 442–446

```
444 Вызывает checkSlow(Reference.Reference && FindInput(Reference))
445 Возвращает FindInput(Reference)->template GetValueFromAnyType<TAnyType>(Context, static_cast<const TAnyType*>(Reference.Reference)->Value)
```

<a id="sym-1271798"></a>

## FDataflowNode::GetValue

Source/Runtime/Dataflow/Core/Public/Dataflow/DataflowNode.h, строка 449 · function

```
UE::Dataflow::FContextValue FDataflowNode::GetValue(UE::Dataflow::FContext & Context,const UE::Dataflow::TConnectionReference<TAnyType> & Reference) const
```

AST · строки 449–453

```
451 Вызывает checkSlow(Reference.Reference && FindInput(Reference))
452 Возвращает FindInput(Reference)->template GetValueFromAnyType<TAnyType>(Context)
```

<a id="sym-1271799"></a>

## FDataflowNode::GetValue

Source/Runtime/Dataflow/Core/Public/Dataflow/DataflowNode.h, строка 456 · function

```
const T & FDataflowNode::GetValue(UE::Dataflow::FContext & Context,const T * Reference) const
```

Границы Ctags · строки 456–459

```
458 Возвращает GetValue(Context, UE::Dataflow::TConnectionReference<T>(Reference))
```

<a id="sym-1271800"></a>

## FDataflowNode::GetValue

Source/Runtime/Dataflow/Core/Public/Dataflow/DataflowNode.h, строка 462 · function

```
TAnyType::FStorageType FDataflowNode::GetValue(UE::Dataflow::FContext & Context,const TAnyType * Reference) const
```

AST · строки 462–465

```
464 Возвращает GetValue(Context, UE::Dataflow::TConnectionReference<TAnyType>(Reference))
```

<a id="sym-1271801"></a>

## FDataflowNode::GetValue

Source/Runtime/Dataflow/Core/Public/Dataflow/DataflowNode.h, строка 468 · function

```
UE::Dataflow::FContextValue FDataflowNode::GetValue(UE::Dataflow::FContext & Context,const TAnyType * Reference) const
```

AST · строки 468–471

```
470 Возвращает GetValue(Context, UE::Dataflow::TConnectionReference<TAnyType>(Reference))
```

<a id="sym-1271802"></a>

## FDataflowNode::GetValueParallel

Source/Runtime/Dataflow/Core/Public/Dataflow/DataflowNode.h, строка 475 · function

```
TFuture<const T &> FDataflowNode::GetValueParallel(UE::Dataflow::FContext & Context,const UE::Dataflow::TConnectionReference<T> & Reference) const
```

AST с фрагментами · строки 475–481

```
477 Объявляет — PRAGMA_DISABLE_DEPRECATION_WARNINGS checkSlow(FindInput(Reference));
479 Возвращает FindInput(Reference)->template GetValueParallel<T>(Context, *static_cast<const T*>(Reference.Reference))
480 Операция — PRAGMA_ENABLE_DEPRECATION_WARNINGS
```

<a id="sym-1271803"></a>

## FDataflowNode::GetValueParallel

Source/Runtime/Dataflow/Core/Public/Dataflow/DataflowNode.h, строка 485 · function

```
TFuture<const T &> FDataflowNode::GetValueParallel(UE::Dataflow::FContext & Context,const T * Reference) const
```

AST с фрагментами · строки 485–490

```
487 Объявляет — PRAGMA_DISABLE_DEPRECATION_WARNINGS return GetValueParallel(Context, UE::Dataflow::TConnectionReference<T>(Reference));
489 Операция — PRAGMA_ENABLE_DEPRECATION_WARNINGS
```

<a id="sym-1271804"></a>

## FDataflowNode::GetValue

Source/Runtime/Dataflow/Core/Public/Dataflow/DataflowNode.h, строка 502 · function

```
const T & FDataflowNode::GetValue(UE::Dataflow::FContext & Context,const UE::Dataflow::TConnectionReference<T> & Reference,const T & Default) const
```

Границы Ctags · строки 502–506

```
504 Вызывает checkSlow(FindInput(Reference))
505 Возвращает FindInput(Reference)->template GetValue<T>(Context, Default)
```

<a id="sym-1271805"></a>

## FDataflowNode::GetValue

Source/Runtime/Dataflow/Core/Public/Dataflow/DataflowNode.h, строка 508 · function

```
const T & FDataflowNode::GetValue(UE::Dataflow::FContext & Context,const T * Reference,const T & Default) const
```

Границы Ctags · строки 508–511

```
510 Возвращает GetValue(Context, UE::Dataflow::TConnectionReference<T>(Reference), Default)
```

<a id="sym-1271806"></a>

## FDataflowNode::GetOutputValue

Source/Runtime/Dataflow/Core/Public/Dataflow/DataflowNode.h, строка 513 · function

```
const T & FDataflowNode::GetOutputValue(UE::Dataflow::FContext & Context,const T * Reference,const T & Default) const
```

Границы Ctags · строки 513–520

```
515 Если (const FDataflowOutput* Output = FindOutput(Reference))
517   Возвращает Output->GetValue(Context, Default)
519 Возвращает Default
```

<a id="sym-1271807"></a>

## FDataflowNode::SetValue

Source/Runtime/Dataflow/Core/Public/Dataflow/DataflowNode.h, строка 538 · function

```
void FDataflowNode::SetValue(UE::Dataflow::FContext & Context,T && Value,const U * Reference) const
```

AST · строки 538–551

```
540 Операция — using FInValueType = typename TDecay<decltype(Value)>::Type;
541 Операция — using FInReferenceType = typename TDecay<decltype(*Reference)>::Type;
542 Операция — static_assert(std::is_same_v<FInValueType, FInReferenceType>);
543 Если (const FDataflowOutput* Output = FindOutput(Reference))
545   Вызывает Output->template SetValue<T>(Forward<T>(Value), Context)
547 Иначе
549   Вызывает ensureMsgf(false, TEXT("This output could not be found within this node, check this has been properly registered in the node constructor"))
```

<a id="sym-1271808"></a>

## FDataflowNode::SetValue

Source/Runtime/Dataflow/Core/Public/Dataflow/DataflowNode.h, строка 554 · function

```
void FDataflowNode::SetValue(UE::Dataflow::FContext & Context,const typename TAnyType::FStorageType & Value,const TAnyType * Reference) const
```

AST · строки 554–564

```
556 Если (const FDataflowOutput* Output = FindOutput(Reference))
558   Вызывает Output->template SetValueFromAnyType<TAnyType>(Value, Context)
560 Иначе
562   Вызывает ensureMsgf(false, TEXT("This output could not be found within this node, check this has been properly registered in the node constructor"))
```

<a id="sym-1271809"></a>

## FDataflowNode::SetValue

Source/Runtime/Dataflow/Core/Public/Dataflow/DataflowNode.h, строка 567 · function

```
void FDataflowNode::SetValue(UE::Dataflow::FContext & Context,UE::Dataflow::FContextValue && Value,const TAnyType * Reference) const
```

AST · строки 567–577

```
569 Если (const FDataflowOutput* Output = FindOutput(Reference))
571   Вызывает Output->SetValue(Forward<UE::Dataflow::FContextValue>(Value), Context)
573 Иначе
575   Вызывает ensureMsgf(false, TEXT("This output could not be found within this node, check this has been properly registered in the node constructor"))
```

<a id="sym-1271810"></a>

## FDataflowNode::SetError

Source/Runtime/Dataflow/Core/Public/Dataflow/DataflowNode.h, строка 579 · function

```
void FDataflowNode::SetError(UE::Dataflow::FContext & Context,const void * Reference,const FString & InError) const
```

AST · строки 579–582

```
581 Вызывает Context.Error(InError, this, FindOutput(Reference))
```

<a id="sym-1271811"></a>

## FDataflowNode::ForwardInput

Source/Runtime/Dataflow/Core/Public/Dataflow/DataflowNode.h, строка 597 · prototype

```
void FDataflowNode::ForwardInput(UE::Dataflow::FContext & Context,const UE::Dataflow::FConnectionReference & InputReference,const UE::Dataflow::FConnectionReference & Reference) const
```

[Разбор связанной реализации](symbols-1271.md#sym-1270875)

Комментарий исходника

```
ForwardInput(...)

  Forward an input to this output.
  This will not cache the value itself but cache a reference to the input connection cache entry.
  This is memory efficient and do not require a runtime copy of the data.
  Input and output references must match in type.
  Note that forwarding an input never sets a default value when no input is connected, use SafeForwardInput instead.

  @param Context : The evaluation context that holds the data store.
  @param InputReference : Pointer to a input member of this node that needs to be forwarded.
  @param Reference : Pointer to a member of this node that corresponds with the output to set.
```

<a id="sym-1271812"></a>

## FDataflowNode::SafeForwardInput

Source/Runtime/Dataflow/Core/Public/Dataflow/DataflowNode.h, строка 611 · function

```
void FDataflowNode::SafeForwardInput(UE::Dataflow::FContext & Context,const UE::Dataflow::FConnectionReference & InputReference,const T * Reference) const
```

AST · строки 611–625

```
613 Если (IsConnected(InputReference))
615   Вызывает ForwardInput(Context, InputReference, UE::Dataflow::TConnectionReference<T>(Reference))
617 Иначе
617   Если (std::is_base_of_v<FDataflowAnyType, T>)
619     Вызывает SetValue(Context, static_cast<const T*>(InputReference.Reference)->Value, Reference)
621   Иначе
623     Вызывает SetValue(Context, *static_cast<const T*>(InputReference.Reference), Reference)
```

<a id="sym-1271813"></a>

## FDataflowNode::SetArraySizeFromInput

Source/Runtime/Dataflow/Core/Public/Dataflow/DataflowNode.h, строка 633 · prototype

```
void FDataflowNode::SetArraySizeFromInput(UE::Dataflow::FContext & Context,const UE::Dataflow::FConnectionReference & InputReference,const int32 * OutputReference) const
```

[Разбор связанной реализации](symbols-1271.md#sym-1270876)

Комментарий исходника

```
This method infers the array size from an input and set it on the specified output.
When called, the input will be pulled as a result.
If the input is not an array, the value set on the output will be 0
```

<a id="sym-1271814"></a>

## FDataflowNode::SetArrayElementFromInput

Source/Runtime/Dataflow/Core/Public/Dataflow/DataflowNode.h, строка 641 · prototype

```
void FDataflowNode::SetArrayElementFromInput(UE::Dataflow::FContext & Context,const UE::Dataflow::FConnectionReference & InputReference,int32 Index,const void * OutputReference) const
```

[Разбор связанной реализации](symbols-1271.md#sym-1270877)

Комментарий исходника

```
This method extracts an element from the specified input at a specific index and set it as output to the specified output.
When called, the input will be pulled as a result.
If the input is not an array or if the index is out of bounds, a null value will be set on the output (which will result in a default value when read from)
```

<a id="sym-1271815"></a>

## FDataflowNode::ForEachConnection

Source/Runtime/Dataflow/Core/Public/Dataflow/DataflowNode.h, строка 648 · function

```
void FDataflowNode::ForEachConnection(TFunction Function) const
```

AST · строки 648–664

```
650 Перебор — for (const TPair<UE::Dataflow::FConnectionKey, FDataflowInput*>& Elem : ExpandedInputs)
652   Если (Function(Elem.Value) == false)
654     Завершает вызов без значения
657 Перебор — for (const TPair<UE::Dataflow::FConnectionKey, FDataflowOutput*>& Elem : ExpandedOutputs)
659   Если (Function(Elem.Value) == false)
661     Завершает вызов без значения
```

<a id="sym-1271816"></a>

## FDataflowNode::IsConnected

Source/Runtime/Dataflow/Core/Public/Dataflow/DataflowNode.h, строка 673 · function

```
bool FDataflowNode::IsConnected(const UE::Dataflow::FConnectionReference & Reference) const
```

AST · строки 673–677

```
675 Вызывает checkSlow(FindInput(Reference))
676 Возвращает (FindInput(Reference)->GetConnection() != nullptr)
```

<a id="sym-1271817"></a>

## FDataflowNode::IsConnected

Source/Runtime/Dataflow/Core/Public/Dataflow/DataflowNode.h, строка 680 · function

```
bool FDataflowNode::IsConnected(const T * Reference) const
```

AST · строки 680–683

```
682 Возвращает IsConnected(UE::Dataflow::FConnectionReference(Reference))
```

<a id="sym-1271818"></a>

## FDataflowNode::PauseInvalidations

Source/Runtime/Dataflow/Core/Public/Dataflow/DataflowNode.h, строка 685 · function

```
void FDataflowNode::PauseInvalidations()
```

AST · строки 685–692

```
687 Если (!bPauseInvalidations)
689   Записывает в bPauseInvalidations значение true
690   Записывает в PausedModifiedTimestamp значение UE::Dataflow::FTimestamp::Invalid
```

<a id="sym-1271819"></a>

## FDataflowNode::ResumeInvalidations

Source/Runtime/Dataflow/Core/Public/Dataflow/DataflowNode.h, строка 694 · function

```
void FDataflowNode::ResumeInvalidations()
```

AST · строки 694–701

```
696 Если (bPauseInvalidations)
698   Записывает в bPauseInvalidations значение false
699   Вызывает Invalidate(PausedModifiedTimestamp)
```

<a id="sym-1271820"></a>

## FDataflowNode::Invalidate

Source/Runtime/Dataflow/Core/Public/Dataflow/DataflowNode.h, строка 703 · prototype

```
void FDataflowNode::Invalidate(const UE::Dataflow::FTimestamp & ModifiedTimestamp=UE::Dataflow::FTimestamp::Current ())
```

[Разбор связанной реализации](symbols-1271.md#sym-1270845)

<a id="sym-1271821"></a>

## FDataflowNode::OnInvalidate

Source/Runtime/Dataflow/Core/Public/Dataflow/DataflowNode.h, строка 705 · function

```
void FDataflowNode::OnInvalidate()
```

AST · строки 705–705

```
705 Пустое тело функции.
```

<a id="sym-1271822"></a>

## FDataflowNode::ValidateConnections

Source/Runtime/Dataflow/Core/Public/Dataflow/DataflowNode.h, строка 707 · prototype

```
bool FDataflowNode::ValidateConnections()
```

[Разбор связанной реализации](symbols-1271.md#sym-1270867)

<a id="sym-1271823"></a>

## FDataflowNode::ValidateProperties

Source/Runtime/Dataflow/Core/Public/Dataflow/DataflowNode.h, строка 709 · prototype

```
void FDataflowNode::ValidateProperties()
```

[Разбор связанной реализации](symbols-1271.md#sym-1270866)

<a id="sym-1271824"></a>

## FDataflowNode::SupportsAssetProperty

Source/Runtime/Dataflow/Core/Public/Dataflow/DataflowNode.h, строка 712 · function

```
bool FDataflowNode::SupportsAssetProperty(UObject * Asset) const
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 712–712

```
712 Возвращает false
```

<a id="sym-1271825"></a>

## FDataflowNode::SetAssetProperty

Source/Runtime/Dataflow/Core/Public/Dataflow/DataflowNode.h, строка 715 · function

```
void FDataflowNode::SetAssetProperty(UObject * Asset)
```

Границы Ctags · строки 715–715

```
715 Пустое тело функции.
```

<a id="sym-1271826"></a>

## FDataflowNode::OnPropertyChanged

Source/Runtime/Dataflow/Core/Public/Dataflow/DataflowNode.h, строка 718 · function

```
void FDataflowNode::OnPropertyChanged(UE::Dataflow::FContext & Context,const FPropertyChangedEvent & InPropertyChangedEvent)
```

AST · строки 718–718

```
718 Пустое тело функции.
```

<a id="sym-1271827"></a>

## FDataflowNode::SupportsDropConnectionOnNode

Source/Runtime/Dataflow/Core/Public/Dataflow/DataflowNode.h, строка 721 · function

```
bool FDataflowNode::SupportsDropConnectionOnNode(FName TypeName,UE::Dataflow::FPin::EDirection Direction) const
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 721–721

```
721 Возвращает false
```

<a id="sym-1271828"></a>

## FDataflowNode::OnDropConnectionOnNode

Source/Runtime/Dataflow/Core/Public/Dataflow/DataflowNode.h, строка 725 · function

```
const FDataflowConnection * FDataflowNode::OnDropConnectionOnNode(const FDataflowConnection & DroppedConnection)
```

Возвращает пустой указатель при каждом вызове этой реализации.

AST · строки 725–725

```
725 Возвращает nullptr
```

<a id="sym-1271829"></a>

## FDataflowNode::ShouldInvalidateOnPropertyChanged

Source/Runtime/Dataflow/Core/Public/Dataflow/DataflowNode.h, строка 728 · prototype

```
bool FDataflowNode::ShouldInvalidateOnPropertyChanged(const FPropertyChangedEvent & InPropertyChangedEvent) const
```

[Разбор связанной реализации](symbols-1271.md#sym-1270868)

Комментарий исходника

```
Override when a property change musn't invalidate the node. Must return the base implementation when the property name isn't recognised.
```

<a id="sym-1271830"></a>

## FDataflowNode::MakeConnectedPropertiesReadOnly

Source/Runtime/Dataflow/Core/Public/Dataflow/DataflowNode.h, строка 731 · function

```
bool FDataflowNode::MakeConnectedPropertiesReadOnly() const
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 731–731

```
731 Возвращает true
```

<a id="sym-1271831"></a>

## FDataflowNode::GetVertexAttributeToVisualize

Source/Runtime/Dataflow/Core/Public/Dataflow/DataflowNode.h, строка 744 · function

```
FAttributeKey FDataflowNode::GetVertexAttributeToVisualize(UE::Dataflow::FContext & Context,const FName OutputName,const FName RenderGroup) const
```

AST · строки 744–744

```
744 Возвращает {}
```

<a id="sym-1271832"></a>

## FDataflowNode::GetSelectionToVisualize

Source/Runtime/Dataflow/Core/Public/Dataflow/DataflowNode.h, строка 749 · function

```
void FDataflowNode::GetSelectionToVisualize(UE::Dataflow::FContext & Context,const FName OutputName,const FName RenderGroup,FDataflowSelection & OutSelection) const
```

AST · строки 749–749

```
749 Пустое тело функции.
```

<a id="sym-1271833"></a>

## FDataflowNode::OnRenderOutput

Source/Runtime/Dataflow/Core/Public/Dataflow/DataflowNode.h, строка 753 · function

```
void FDataflowNode::OnRenderOutput(UE::Dataflow::FContext & Context,const FName OutputName,const FName RenderGroup,const TArray<UPrimitiveComponent * > & RenderComponents) const
```

Границы Ctags · строки 753–753

```
753 Пустое тело функции.
```

<a id="sym-1271834"></a>

## FDataflowNode::HasValidConnections

Source/Runtime/Dataflow/Core/Public/Dataflow/DataflowNode.h, строка 755 · function

```
bool FDataflowNode::HasValidConnections() const
```

AST · строки 755–755

```
755 Возвращает bHasValidConnections
```

<a id="sym-1271835"></a>

## FDataflowNode::IsTerminal

Source/Runtime/Dataflow/Core/Public/Dataflow/DataflowNode.h, строка 763 · function

```
bool FDataflowNode::IsTerminal() const
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 763–766

```
765 Возвращает false
```

<a id="sym-1271836"></a>

## FDataflowNode::IsA

Source/Runtime/Dataflow/Core/Public/Dataflow/DataflowNode.h, строка 768 · function

```
bool FDataflowNode::IsA(FName InType) const
```

AST · строки 768–771

```
770 Возвращает InType.ToString().Equals(StaticType().ToString())
```

<a id="sym-1271837"></a>

## FDataflowNode::AsType

Source/Runtime/Dataflow/Core/Public/Dataflow/DataflowNode.h, строка 774 · function

```
const T * FDataflowNode::AsType() const
```

AST · строки 774–782

```
776 Объявляет — FName TargetType = T::StaticType();
777 Если (IsA(TargetType))
779   Возвращает (T*)this
781 Возвращает nullptr
```

<a id="sym-1271838"></a>

## FDataflowNode::AsType

Source/Runtime/Dataflow/Core/Public/Dataflow/DataflowNode.h, строка 785 · function

```
T * FDataflowNode::AsType()
```

AST · строки 785–793

```
787 Объявляет — FName TargetType = T::StaticType();
788 Если (IsA(TargetType))
790   Возвращает (T*)this
792 Возвращает nullptr
```

<a id="sym-1271839"></a>

## FDataflowNode::DECLARE_MULTICAST_DELEGATE_OneParam

Source/Runtime/Dataflow/Core/Public/Dataflow/DataflowNode.h, строка 795 · prototype

```
FDataflowNode::DECLARE_MULTICAST_DELEGATE_OneParam(FOnNodeInvalidated,FDataflowNode *)
```

Явное объявление · строки 795–795

```
Объявляет многоадресный делегат. Аргументы объявления — (FOnNodeInvalidated,FDataflowNode *). Вызов макроса создаёт тип; выполнение привязанных обработчиков происходит при обращении к экземпляру делегата.
Source/Runtime/Core/Public/Delegates/DelegateCombinations.h:49  UE_PRIVATE_DECLARE_MULTICAST_DELEGATE(DelegateName, void(Param1Type))
```

<a id="sym-1271840"></a>

## FDataflowNode::GetOnNodeInvalidatedDelegate

Source/Runtime/Dataflow/Core/Public/Dataflow/DataflowNode.h, строка 796 · function

```
FOnNodeInvalidated & FDataflowNode::GetOnNodeInvalidatedDelegate()
```

Границы Ctags · строки 796–796

```
796 Возвращает OnNodeInvalidatedDelegate
```

<a id="sym-1271841"></a>

## FDataflowNode::TrySetConnectionType

Source/Runtime/Dataflow/Core/Public/Dataflow/DataflowNode.h, строка 800 · prototype

```
bool FDataflowNode::TrySetConnectionType(FDataflowConnection * Connection,FName NewType)
```

[Разбор связанной реализации](symbols-1271.md#sym-1270878)

Комментарий исходника

```
returns true if the type was changed successfully
only unset datatype connection will be set a new type
```

<a id="sym-1271842"></a>

## FDataflowNode::NotifyConnectionTypeChanged

Source/Runtime/Dataflow/Core/Public/Dataflow/DataflowNode.h, строка 803 · prototype

```
void FDataflowNode::NotifyConnectionTypeChanged(FDataflowConnection * Connection)
```

[Разбор связанной реализации](symbols-1271.md#sym-1270879)

Комментарий исходника

```
Only used when forcing types on connection in order to make sure the node properly refreshes the rest of its connection accordingly if there's any dependencies between their types
```

<a id="sym-1271843"></a>

## FDataflowNode::SetInputConcreteType

Source/Runtime/Dataflow/Core/Public/Dataflow/DataflowNode.h, строка 806 · prototype

```
bool FDataflowNode::SetInputConcreteType(const UE::Dataflow::FConnectionReference & InputReference,FName NewType)
```

[Разбор связанной реализации](symbols-1271.md#sym-1270884)

Комментарий исходника

```
returns true if the input type was changed successfully
```

<a id="sym-1271844"></a>

## FDataflowNode::SetOutputConcreteType

Source/Runtime/Dataflow/Core/Public/Dataflow/DataflowNode.h, строка 809 · prototype

```
bool FDataflowNode::SetOutputConcreteType(const UE::Dataflow::FConnectionReference & OutputReference,FName NewType)
```

[Разбор связанной реализации](symbols-1271.md#sym-1270885)

Комментарий исходника

```
returns true if the output type was changed successfully
```

<a id="sym-1271845"></a>

## FDataflowNode::SetOutputConnectionConcreteType

Source/Runtime/Dataflow/Core/Public/Dataflow/DataflowNode.h, строка 812 · prototype

```
bool FDataflowNode::SetOutputConnectionConcreteType(FDataflowConnection * Output,FName NewType)
```

[Разбор связанной реализации](symbols-1271.md#sym-1270886)

Комментарий исходника

```
returns true if the output type was changed successfully
```

<a id="sym-1271846"></a>

## FDataflowNode::IsAnytypeDependencyConnected

Source/Runtime/Dataflow/Core/Public/Dataflow/DataflowNode.h, строка 815 · prototype

```
bool FDataflowNode::IsAnytypeDependencyConnected(FName DependencyGroup,const FDataflowConnection * IgnoreConnection=nullptr) const
```

[Разбор связанной реализации](symbols-1271.md#sym-1270889)

Комментарий исходника

```
Check if any connection matching a specific type dependency group are connected
```

<a id="sym-1271847"></a>

## FDataflowNode::IsAsyncEvaluating

Source/Runtime/Dataflow/Core/Public/Dataflow/DataflowNode.h, строка 817 · function

```
bool FDataflowNode::IsAsyncEvaluating() const
```

AST · строки 817–817

```
817 Возвращает bIsAsyncEvaluating
```

<a id="sym-1271848"></a>

## FDataflowNode::SetAsyncEvaluating

Source/Runtime/Dataflow/Core/Public/Dataflow/DataflowNode.h, строка 818 · function

```
void FDataflowNode::SetAsyncEvaluating(bool bValue) const
```

Выполняет присваивание bIsAsyncEvaluating из bValue. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 818–818

```
818 Записывает в bIsAsyncEvaluating значение bValue
```

<a id="sym-1271849"></a>

## FDataflowNode::GetDataflowGraph

Source/Runtime/Dataflow/Core/Public/Dataflow/DataflowNode.h, строка 820 · prototype

```
TSharedPtr<UE::Dataflow::FGraph> FDataflowNode::GetDataflowGraph() const
```

[Разбор связанной реализации](symbols-1271.md#sym-1270874)

<a id="sym-1271850"></a>

## FDataflowNode::OnConnectionTypeChanged

Source/Runtime/Dataflow/Core/Public/Dataflow/DataflowNode.h, строка 823 · prototype

```
bool FDataflowNode::OnConnectionTypeChanged(const FDataflowConnection & Connection)
```

[Разбор связанной реализации](symbols-1271.md#sym-1270881)

<a id="sym-1271851"></a>

## FDataflowNode::GetDependentConnectionType

Source/Runtime/Dataflow/Core/Public/Dataflow/DataflowNode.h, строка 829 · prototype

```
FName FDataflowNode::GetDependentConnectionType(const FDataflowConnection & SourceConnection,const FDataflowConnection & DependentConnection) const
```

[Разбор связанной реализации](symbols-1271.md#sym-1270880)

Комментарий исходника

```
When enforcing type dependency returns the type of the target connection from a source one being changed
the default implementation returns the same type
```

<a id="sym-1271852"></a>

## FDataflowNode::SetInputConcreteType

Source/Runtime/Dataflow/Core/Public/Dataflow/DataflowNode.h, строка 832 · function

```
bool FDataflowNode::SetInputConcreteType(const UE::Dataflow::FConnectionReference & InputReference)
```

AST · строки 832–835

```
834 Возвращает SetInputConcreteType(InputReference, TDataflowPolicyTypeName<T>::GetName())
```

<a id="sym-1271853"></a>

## FDataflowNode::SetOutputConcreteType

Source/Runtime/Dataflow/Core/Public/Dataflow/DataflowNode.h, строка 838 · function

```
bool FDataflowNode::SetOutputConcreteType(const UE::Dataflow::FConnectionReference & OutputReference)
```

AST · строки 838–841

```
840 Возвращает SetOutputConcreteType(OutputReference, TDataflowPolicyTypeName<T>::GetName())
```

<a id="sym-1271854"></a>

## FDataflowNode::SetConnectionConcreteType

Source/Runtime/Dataflow/Core/Public/Dataflow/DataflowNode.h, строка 848 · prototype

```
bool FDataflowNode::SetConnectionConcreteType(const UE::Dataflow::FConnectionKey & ConnectionKey,FName NewType)
```

[Разбор связанной реализации](symbols-1271.md#sym-1270883)

Комментарий исходника

```
Set a connection identified by key to be of a specific type
If the connection is already connected, the method prevents the connection from changing and returns false
returns true if the connection has successfully changed type
```

<a id="sym-1271855"></a>

## FDataflowNode::SetConnectionConcreteType

Source/Runtime/Dataflow/Core/Public/Dataflow/DataflowNode.h, строка 856 · prototype

```
bool FDataflowNode::SetConnectionConcreteType(FDataflowConnection * Connection,FName NewType,FName InTypeDependencyGroup=NAME_None)
```

[Разбор связанной реализации](symbols-1271.md#sym-1270888)

Комментарий исходника

```
Set a connection to be of a specific type or optional set its type dependency group
If the connection is already connected, the method prevents the connection from changing and returns false
The type dependency group can only be set on anytype connections and only if the connecion does not have already a type depencency 
returns true if the connection has successfully changed type
```

<a id="sym-1271856"></a>

## FDataflowNode::SetAllConnectionConcreteType

Source/Runtime/Dataflow/Core/Public/Dataflow/DataflowNode.h, строка 859 · prototype

```
bool FDataflowNode::SetAllConnectionConcreteType(FName NewType)
```

[Разбор связанной реализации](symbols-1271.md#sym-1270887)

Комментарий исходника

```
returns true if any of the types was changed successfully
```

<a id="sym-1271857"></a>

## FDataflowNode::RegisterInputConnectionInternal

Source/Runtime/Dataflow/Core/Public/Dataflow/DataflowNode.h, строка 861 · prototype

```
FDataflowInput & FDataflowNode::RegisterInputConnectionInternal(const UE::Dataflow::FConnectionReference & Reference,const FName & PropertyName=NAME_None)
```

[Разбор связанной реализации](symbols-1271.md#sym-1270859)

<a id="sym-1271858"></a>

## FDataflowNode::RegisterOutputConnectionInternal

Source/Runtime/Dataflow/Core/Public/Dataflow/DataflowNode.h, строка 862 · prototype

```
FDataflowOutput & FDataflowNode::RegisterOutputConnectionInternal(const UE::Dataflow::FConnectionReference & Reference,const FName & PropertyName=NAME_None)
```

[Разбор связанной реализации](symbols-1271.md#sym-1270864)

<a id="sym-1271859"></a>

## FDataflowNode::RegisterInputArrayConnectionInternal

Source/Runtime/Dataflow/Core/Public/Dataflow/DataflowNode.h, строка 863 · prototype

```
FDataflowInput & FDataflowNode::RegisterInputArrayConnectionInternal(const UE::Dataflow::FConnectionReference & Reference,const FName & ElementPropertyName=NAME_None,const FName & ArrayPropertyName=NAME_None)
```

[Разбор связанной реализации](symbols-1271.md#sym-1270860)

<a id="sym-1271860"></a>

## FDataflowNode::RegisterOutputArrayConnectionInternal

Source/Runtime/Dataflow/Core/Public/Dataflow/DataflowNode.h, строка 864 · prototype

```
FDataflowOutput & FDataflowNode::RegisterOutputArrayConnectionInternal(const UE::Dataflow::FConnectionReference & Reference,const FName & ElementPropertyName=NAME_None,const FName & ArrayPropertyName=NAME_None)
```

[Разбор связанной реализации](symbols-1271.md#sym-1270861)

<a id="sym-1271861"></a>

## FDataflowNode::InitConnectionParametersFromPropertyReference

Source/Runtime/Dataflow/Core/Public/Dataflow/DataflowNode.h, строка 868 · prototype

```
void FDataflowNode::InitConnectionParametersFromPropertyReference(const FStructOnScope & StructOnScope,const void * PropertyRef,const FName & PropertyName,UE::Dataflow::FConnectionParameters & OutParams)
```

[Разбор связанной реализации](symbols-1271.md#sym-1270858)

<a id="sym-1271862"></a>

## FDataflowNode::GetPropertyFullNameString

Source/Runtime/Dataflow/Core/Public/Dataflow/DataflowNode.h, строка 870 · prototype

```
FString FDataflowNode::GetPropertyFullNameString(const TConstArrayView<const FProperty * > & PropertyChain,int32 ContainerIndex=INDEX_NONE)
```

[Разбор связанной реализации](symbols-1271.md#sym-1270854)

Комментарий исходника

```
This will add [ContainerIndex] to any array it finds unless ContainerIndex == INDEX_NONE.
```

<a id="sym-1271863"></a>

## FDataflowNode::GetPropertyFullName

Source/Runtime/Dataflow/Core/Public/Dataflow/DataflowNode.h, строка 871 · prototype

```
FName FDataflowNode::GetPropertyFullName(const TArray<const FProperty * > & PropertyChain,int32 ContainerIndex=INDEX_NONE)
```

[Разбор связанной реализации](symbols-1271.md#sym-1270855)

<a id="sym-1271864"></a>

## FDataflowNode::GetPropertyDisplayNameText

Source/Runtime/Dataflow/Core/Public/Dataflow/DataflowNode.h, строка 872 · prototype

```
FText FDataflowNode::GetPropertyDisplayNameText(const TArray<const FProperty * > & PropertyChain,int32 ContainerIndex=INDEX_NONE)
```

[Разбор связанной реализации](symbols-1271.md#sym-1270857)

<a id="sym-1271865"></a>

## FDataflowNode::StripContainerIndexFromPropertyFullName

Source/Runtime/Dataflow/Core/Public/Dataflow/DataflowNode.h, строка 873 · prototype

```
FString FDataflowNode::StripContainerIndexFromPropertyFullName(const FString & PropertyFullName)
```

[Разбор связанной реализации](symbols-1271.md#sym-1270856)

<a id="sym-1271866"></a>

## FDataflowNode::GetPropertyOffset

Source/Runtime/Dataflow/Core/Public/Dataflow/DataflowNode.h, строка 874 · prototype

```
uint32 FDataflowNode::GetPropertyOffset(const TArray<const FProperty * > & PropertyChain)
```

[Разбор связанной реализации](symbols-1271.md#sym-1270850)

<a id="sym-1271867"></a>

## FDataflowNode::GetConnectionOffsetFromReference

Source/Runtime/Dataflow/Core/Public/Dataflow/DataflowNode.h, строка 875 · prototype

```
uint32 FDataflowNode::GetConnectionOffsetFromReference(const void * Reference) const
```

[Разбор связанной реализации](symbols-1271.md#sym-1270852)

<a id="sym-1271868"></a>

## FDataflowNode::GetKeyFromReference

Source/Runtime/Dataflow/Core/Public/Dataflow/DataflowNode.h, строка 876 · prototype

```
UE::Dataflow::FConnectionKey FDataflowNode::GetKeyFromReference(const UE::Dataflow::FConnectionReference & Reference) const
```

[Разбор связанной реализации](symbols-1271.md#sym-1270853)

<a id="sym-1271869"></a>

## FDataflowNode::FindProperty

Source/Runtime/Dataflow/Core/Public/Dataflow/DataflowNode.h, строка 883 · prototype

```
const FProperty * FDataflowNode::FindProperty(const UStruct * Struct,const void * Property,const FName & PropertyName,TArray<const FProperty * > * OutPropertyChain=nullptr) const
```

[Разбор связанной реализации](symbols-1271.md#sym-1270847)

Комментарий исходника

```
Find a property using the property address and name (not including its parent struct property names).
If NAME_None is used as the name, and the same address is shared by a parent structure property and
its first child property, then the parent will be returned.
```

<a id="sym-1271870"></a>

## FDataflowNode::FindPropertyChecked

Source/Runtime/Dataflow/Core/Public/Dataflow/DataflowNode.h, строка 884 · prototype

```
const FProperty & FDataflowNode::FindPropertyChecked(const UStruct * Struct,const void * Property,const FName & PropertyName,TArray<const FProperty * > * OutPropertyChain=nullptr) const
```

[Разбор связанной реализации](symbols-1271.md#sym-1270848)

<a id="sym-1271871"></a>

## FDataflowNode::FindProperty

Source/Runtime/Dataflow/Core/Public/Dataflow/DataflowNode.h, строка 887 · prototype

```
const FProperty * FDataflowNode::FindProperty(const UStruct * Struct,const FName & PropertyFullName,TArray<const FProperty * > * OutPropertyChain=nullptr) const
```

[Разбор связанной реализации](symbols-1271.md#sym-1270849)

Комментарий исходника

```
Find a property using the property full name (must includes its parent struct property names).
```

<a id="sym-1271872"></a>

## FDataflowNode::GetRenderParametersImpl

Source/Runtime/Dataflow/Core/Public/Dataflow/DataflowNode.h, строка 889 · function

```
TArray<UE::Dataflow::FRenderingParameter> FDataflowNode::GetRenderParametersImpl() const
```

AST · строки 889–889

```
889 Возвращает TArray<UE::Dataflow::FRenderingParameter>()
```

<a id="sym-1271873"></a>

## UE::Dataflow::FDataflowNodePauseInvalidationScope::FDataflowNodePauseInvalidationScope

Source/Runtime/Dataflow/Core/Public/Dataflow/DataflowNode.h, строка 937 · function

```
UE::Dataflow::FDataflowNodePauseInvalidationScope::FDataflowNodePauseInvalidationScope(FDataflowNode * InNode)
```

AST · строки 937–944

```
938 Инициализирует — :Node(InNode)
940 Если (Node)
942   Вызывает Node->PauseInvalidations()
```

<a id="sym-1271874"></a>

## UE::Dataflow::FDataflowNodePauseInvalidationScope::~FDataflowNodePauseInvalidationScope

Source/Runtime/Dataflow/Core/Public/Dataflow/DataflowNode.h, строка 946 · function

```
UE::Dataflow::FDataflowNodePauseInvalidationScope::~FDataflowNodePauseInvalidationScope()
```

AST · строки 946–952

```
948 Если (Node)
950   Вызывает Node->ResumeInvalidations()
```

<a id="sym-1271875"></a>

## UE::Dataflow::FDataflowNodePauseInvalidationScope::FDataflowNodePauseInvalidationScope

Source/Runtime/Dataflow/Core/Public/Dataflow/DataflowNode.h, строка 954 · prototype

```
UE::Dataflow::FDataflowNodePauseInvalidationScope::FDataflowNodePauseInvalidationScope()
```

Явное объявление · строки 954–954

```
Функция явно удалена (= delete). Использование выбранной перегрузки недопустимо.
```

<a id="sym-1271876"></a>

## UE::Dataflow::FDataflowNodePauseInvalidationScope::FDataflowNodePauseInvalidationScope

Source/Runtime/Dataflow/Core/Public/Dataflow/DataflowNode.h, строка 955 · prototype

```
UE::Dataflow::FDataflowNodePauseInvalidationScope::FDataflowNodePauseInvalidationScope(const FDataflowNodePauseInvalidationScope &)
```

Явное объявление · строки 955–955

```
Функция явно удалена (= delete). Использование выбранной перегрузки недопустимо.
```

<a id="sym-1271877"></a>

## UE::Dataflow::FDataflowNodePauseInvalidationScope::FDataflowNodePauseInvalidationScope

Source/Runtime/Dataflow/Core/Public/Dataflow/DataflowNode.h, строка 956 · prototype

```
UE::Dataflow::FDataflowNodePauseInvalidationScope::FDataflowNodePauseInvalidationScope(FDataflowNodePauseInvalidationScope &&)
```

Явное объявление · строки 956–956

```
Функция явно удалена (= delete). Использование выбранной перегрузки недопустимо.
```

<a id="sym-1271878"></a>

## UE::Dataflow::FNodeColorsRegistry::Get

Source/Runtime/Dataflow/Core/Public/Dataflow/DataflowNodeColorsRegistry.h, строка 32 · prototype

```
FNodeColorsRegistry & UE::Dataflow::FNodeColorsRegistry::Get()
```

[Разбор связанной реализации](symbols-1271.md#sym-1270893)

<a id="sym-1271879"></a>

## UE::Dataflow::FNodeColorsRegistry::TearDown

Source/Runtime/Dataflow/Core/Public/Dataflow/DataflowNodeColorsRegistry.h, строка 33 · prototype

```
void UE::Dataflow::FNodeColorsRegistry::TearDown()
```

[Разбор связанной реализации](symbols-1271.md#sym-1270894)

<a id="sym-1271880"></a>

## UE::Dataflow::FNodeColorsRegistry::RegisterNodeColors

Source/Runtime/Dataflow/Core/Public/Dataflow/DataflowNodeColorsRegistry.h, строка 35 · prototype

```
void UE::Dataflow::FNodeColorsRegistry::RegisterNodeColors(const FName & Category,const FNodeColors & NodeColors)
```

[Разбор связанной реализации](symbols-1271.md#sym-1270895)

<a id="sym-1271881"></a>

## UE::Dataflow::FNodeColorsRegistry::GetNodeTitleColor

Source/Runtime/Dataflow/Core/Public/Dataflow/DataflowNodeColorsRegistry.h, строка 36 · prototype

```
FLinearColor UE::Dataflow::FNodeColorsRegistry::GetNodeTitleColor(const FName & Category) const
```

[Разбор связанной реализации](symbols-1271.md#sym-1270896)

<a id="sym-1271882"></a>

## UE::Dataflow::FNodeColorsRegistry::GetNodeBodyTintColor

Source/Runtime/Dataflow/Core/Public/Dataflow/DataflowNodeColorsRegistry.h, строка 37 · prototype

```
FLinearColor UE::Dataflow::FNodeColorsRegistry::GetNodeBodyTintColor(const FName & Category) const
```

[Разбор связанной реализации](symbols-1271.md#sym-1270897)

<a id="sym-1271883"></a>

## UE::Dataflow::FNodeColorsRegistry::NodeColorsChangedInSettings

Source/Runtime/Dataflow/Core/Public/Dataflow/DataflowNodeColorsRegistry.h, строка 38 · prototype

```
void UE::Dataflow::FNodeColorsRegistry::NodeColorsChangedInSettings(const FNodeColorsMap & NodeColorsMap)
```

[Разбор связанной реализации](symbols-1271.md#sym-1270898)

<a id="sym-1271884"></a>

## UE::Dataflow::FNodeColorsRegistry::FNodeColorsRegistry

Source/Runtime/Dataflow/Core/Public/Dataflow/DataflowNodeColorsRegistry.h, строка 41 · prototype

```
UE::Dataflow::FNodeColorsRegistry::FNodeColorsRegistry()
```

[Разбор связанной реализации](symbols-1271.md#sym-1270891)

<a id="sym-1271885"></a>

## UE::Dataflow::FNodeColorsRegistry::~FNodeColorsRegistry

Source/Runtime/Dataflow/Core/Public/Dataflow/DataflowNodeColorsRegistry.h, строка 42 · prototype

```
UE::Dataflow::FNodeColorsRegistry::~FNodeColorsRegistry()
```

[Разбор связанной реализации](symbols-1271.md#sym-1270892)

<a id="sym-1271886"></a>

## UE::Dataflow::FPinSettingsRegistry::Get

Source/Runtime/Dataflow/Core/Public/Dataflow/DataflowNodeColorsRegistry.h, строка 56 · prototype

```
FPinSettingsRegistry & UE::Dataflow::FPinSettingsRegistry::Get()
```

[Разбор связанной реализации](symbols-1271.md#sym-1270901)

<a id="sym-1271887"></a>

## UE::Dataflow::FPinSettingsRegistry::TearDown

Source/Runtime/Dataflow/Core/Public/Dataflow/DataflowNodeColorsRegistry.h, строка 57 · prototype

```
void UE::Dataflow::FPinSettingsRegistry::TearDown()
```

[Разбор связанной реализации](symbols-1271.md#sym-1270902)

<a id="sym-1271888"></a>

## UE::Dataflow::FPinSettingsRegistry::RegisterPinSettings

Source/Runtime/Dataflow/Core/Public/Dataflow/DataflowNodeColorsRegistry.h, строка 59 · prototype

```
void UE::Dataflow::FPinSettingsRegistry::RegisterPinSettings(const FName & PinType,const FPinSettings & InSettings)
```

[Разбор связанной реализации](symbols-1271.md#sym-1270903)

<a id="sym-1271889"></a>

## UE::Dataflow::FPinSettingsRegistry::GetPinColor

Source/Runtime/Dataflow/Core/Public/Dataflow/DataflowNodeColorsRegistry.h, строка 60 · prototype

```
FLinearColor UE::Dataflow::FPinSettingsRegistry::GetPinColor(const FName & PinType) const
```

[Разбор связанной реализации](symbols-1271.md#sym-1270904)

<a id="sym-1271890"></a>

## UE::Dataflow::FPinSettingsRegistry::GetPinWireThickness

Source/Runtime/Dataflow/Core/Public/Dataflow/DataflowNodeColorsRegistry.h, строка 61 · prototype

```
float UE::Dataflow::FPinSettingsRegistry::GetPinWireThickness(const FName & PinType) const
```

[Разбор связанной реализации](symbols-1271.md#sym-1270905)

<a id="sym-1271891"></a>

## UE::Dataflow::FPinSettingsRegistry::PinSettingsChangedInSettings

Source/Runtime/Dataflow/Core/Public/Dataflow/DataflowNodeColorsRegistry.h, строка 62 · prototype

```
void UE::Dataflow::FPinSettingsRegistry::PinSettingsChangedInSettings(const FPinSettingsMap & PinSettingsrMap)
```

[Разбор связанной реализации](symbols-1271.md#sym-1270906)

<a id="sym-1271892"></a>

## UE::Dataflow::FPinSettingsRegistry::IsPinTypeRegistered

Source/Runtime/Dataflow/Core/Public/Dataflow/DataflowNodeColorsRegistry.h, строка 63 · prototype

```
bool UE::Dataflow::FPinSettingsRegistry::IsPinTypeRegistered(const FName & PinType) const
```

[Разбор связанной реализации](symbols-1271.md#sym-1270907)

<a id="sym-1271893"></a>

## UE::Dataflow::FPinSettingsRegistry::FPinSettingsRegistry

Source/Runtime/Dataflow/Core/Public/Dataflow/DataflowNodeColorsRegistry.h, строка 66 · prototype

```
UE::Dataflow::FPinSettingsRegistry::FPinSettingsRegistry()
```

[Разбор связанной реализации](symbols-1271.md#sym-1270899)

<a id="sym-1271894"></a>

## UE::Dataflow::FPinSettingsRegistry::~FPinSettingsRegistry

Source/Runtime/Dataflow/Core/Public/Dataflow/DataflowNodeColorsRegistry.h, строка 67 · prototype

```
UE::Dataflow::FPinSettingsRegistry::~FPinSettingsRegistry()
```

[Разбор связанной реализации](symbols-1271.md#sym-1270900)

<a id="sym-1271895"></a>

## UE::Dataflow::FIconCategoryRegistry::Get

Source/Runtime/Dataflow/Core/Public/Dataflow/DataflowNodeColorsRegistry.h, строка 81 · prototype

```
FIconCategoryRegistry & UE::Dataflow::FIconCategoryRegistry::Get()
```

[Разбор связанной реализации](symbols-1271.md#sym-1270908)

<a id="sym-1271896"></a>

## UE::Dataflow::FIconCategoryRegistry::RegisterCategoryIcon

Source/Runtime/Dataflow/Core/Public/Dataflow/DataflowNodeColorsRegistry.h, строка 83 · prototype

```
void UE::Dataflow::FIconCategoryRegistry::RegisterCategoryIcon(const TCHAR * Category,const TCHAR * IconName,const TCHAR * StyleName=nullptr)
```

[Разбор связанной реализации](symbols-1271.md#sym-1270909)

<a id="sym-1271897"></a>

## UE::Dataflow::FIconCategoryRegistry::GetCategoryIcon

Source/Runtime/Dataflow/Core/Public/Dataflow/DataflowNodeColorsRegistry.h, строка 84 · prototype

```
FSlateIcon UE::Dataflow::FIconCategoryRegistry::GetCategoryIcon(const FName Category) const
```

[Разбор связанной реализации](symbols-1271.md#sym-1270910)

<a id="sym-1271898"></a>

## UE::Dataflow::FFactoryParameters::IsValid

Source/Runtime/Dataflow/Core/Public/Dataflow/DataflowNodeFactory.h, строка 34 · function

```
bool UE::Dataflow::FFactoryParameters::IsValid() const
```

AST · строки 34–37

```
36 Возвращает !TypeName.ToString().IsEmpty() && !DisplayName.ToString().IsEmpty()
```

<a id="sym-1271899"></a>

## UE::Dataflow::FFactoryParameters::IsDeprecated

Source/Runtime/Dataflow/Core/Public/Dataflow/DataflowNodeFactory.h, строка 39 · function

```
bool UE::Dataflow::FFactoryParameters::IsDeprecated() const
```

AST · строки 39–42

```
41 Возвращает bIsDeprecated
```

<a id="sym-1271900"></a>

## UE::Dataflow::FFactoryParameters::IsExperimental

Source/Runtime/Dataflow/Core/Public/Dataflow/DataflowNodeFactory.h, строка 44 · function

```
bool UE::Dataflow::FFactoryParameters::IsExperimental() const
```

AST · строки 44–47

```
46 Возвращает bIsExperimental
```

<a id="sym-1271901"></a>

## UE::Dataflow::FFactoryParameters::GetVersion

Source/Runtime/Dataflow/Core/Public/Dataflow/DataflowNodeFactory.h, строка 49 · function

```
FName UE::Dataflow::FFactoryParameters::GetVersion() const
```

AST · строки 49–52

```
51 Возвращает NodeVersion
```

<a id="sym-1271902"></a>

## UE::Dataflow::FNodeFactory::FNodeFactory

Source/Runtime/Dataflow/Core/Public/Dataflow/DataflowNodeFactory.h, строка 74 · prototype

```
UE::Dataflow::FNodeFactory::FNodeFactory()
```

[Разбор связанной реализации](symbols-1271.md#sym-1270912)

<a id="sym-1271903"></a>

## UE::Dataflow::FNodeFactory::RegisterNodeStaticInternal

Source/Runtime/Dataflow/Core/Public/Dataflow/DataflowNodeFactory.h, строка 76 · prototype

```
void UE::Dataflow::FNodeFactory::RegisterNodeStaticInternal(UScriptStruct * StaticStruct,FName StaticType,const char * StaticDisplay,const char * StaticCategory,const FString & StaticTags,FRawNewNodeFunction CreationFunction)
```

[Разбор связанной реализации](symbols-1271.md#sym-1270915)

<a id="sym-1271904"></a>

## UE::Dataflow::FNodeFactory::~FNodeFactory

Source/Runtime/Dataflow/Core/Public/Dataflow/DataflowNodeFactory.h, строка 82 · prototype

```
UE::Dataflow::FNodeFactory::~FNodeFactory()
```

[Разбор связанной реализации](symbols-1271.md#sym-1270913)

<a id="sym-1271905"></a>

## UE::Dataflow::FNodeFactory::GetInstance

Source/Runtime/Dataflow/Core/Public/Dataflow/DataflowNodeFactory.h, строка 84 · prototype

```
FNodeFactory * UE::Dataflow::FNodeFactory::GetInstance()
```

[Разбор связанной реализации](symbols-1271.md#sym-1270914)

<a id="sym-1271906"></a>

## UE::Dataflow::FNodeFactory::RegisterNodeFromType

Source/Runtime/Dataflow/Core/Public/Dataflow/DataflowNodeFactory.h, строка 87 · function

```
void UE::Dataflow::FNodeFactory::RegisterNodeFromType()
```

AST · строки 87–101

```
89 Объявляет — auto CreationFunction = [](const UE::Dataflow::FNewNodeParameters& InParam) { TUniquePtr<FDataflowNode> Val = MakeUnique<T>(FNodeParameters { InParam.Name, InParam.OwningObject }, InParam.Guid); Val->ValidateProperties(); Val->ValidateConnections(); return Val; };
97 Вызывает RegisterNodeStaticInternal( T::StaticStruct(), T::StaticType(), T::StaticDisplay(), T::StaticCategory(), T::StaticTags(), CreationFunction )
```

<a id="sym-1271907"></a>

## UE::Dataflow::FNodeFactory::RegisterNodeFromType::__anonc91c33e60102

Source/Runtime/Dataflow/Core/Public/Dataflow/DataflowNodeFactory.h, строка 90 · function

```
UE::Dataflow::FNodeFactory::RegisterNodeFromType::__anonc91c33e60102(const UE::Dataflow::FNewNodeParameters& InParam)
```

Лямбда AST · строки 90–95

```
89 Захват лямбды — []
91 Объявляет — TUniquePtr<FDataflowNode> Val = MakeUnique<T>(FNodeParameters { InParam.Name, InParam.OwningObject }, InParam.Guid);
92 Вызывает Val->ValidateProperties()
93 Вызывает Val->ValidateConnections()
94 Возвращает Val
```

<a id="sym-1271908"></a>

## UE::Dataflow::FNodeFactory::RegisterGetterNodeForAssetType

Source/Runtime/Dataflow/Core/Public/Dataflow/DataflowNodeFactory.h, строка 103 · prototype

```
void UE::Dataflow::FNodeFactory::RegisterGetterNodeForAssetType(FName AssetTypeName,FName NodeTypeName)
```

[Разбор связанной реализации](symbols-1271.md#sym-1270919)

<a id="sym-1271909"></a>

## UE::Dataflow::FNodeFactory::GetGetterNodeFromAssetClass

Source/Runtime/Dataflow/Core/Public/Dataflow/DataflowNodeFactory.h, строка 105 · prototype

```
FName UE::Dataflow::FNodeFactory::GetGetterNodeFromAssetClass(const UClass & AssetClass) const
```

[Разбор связанной реализации](symbols-1271.md#sym-1270920)

<a id="sym-1271910"></a>

## UE::Dataflow::FNodeFactory::GetParameters

Source/Runtime/Dataflow/Core/Public/Dataflow/DataflowNodeFactory.h, строка 107 · prototype

```
const FFactoryParameters & UE::Dataflow::FNodeFactory::GetParameters(FName InTypeName) const
```

[Разбор связанной реализации](symbols-1271.md#sym-1270927)

<a id="sym-1271911"></a>

## UE::Dataflow::FNodeFactory::NewNodeFromRegisteredType

Source/Runtime/Dataflow/Core/Public/Dataflow/DataflowNodeFactory.h, строка 109 · prototype

```
TSharedPtr<FDataflowNode> UE::Dataflow::FNodeFactory::NewNodeFromRegisteredType(FGraph & Graph,const FNewNodeParameters & Param)
```

[Разбор связанной реализации](symbols-1271.md#sym-1270917)

<a id="sym-1271912"></a>

## UE::Dataflow::FNodeFactory::RegisteredParameters

Source/Runtime/Dataflow/Core/Public/Dataflow/DataflowNodeFactory.h, строка 111 · prototype

```
TArray<FFactoryParameters> UE::Dataflow::FNodeFactory::RegisteredParameters() const
```

[Разбор связанной реализации](symbols-1271.md#sym-1270931)

<a id="sym-1271913"></a>

## UE::Dataflow::FNodeFactory::IsNodeDeprecated

Source/Runtime/Dataflow/Core/Public/Dataflow/DataflowNodeFactory.h, строка 113 · prototype

```
bool UE::Dataflow::FNodeFactory::IsNodeDeprecated(const FName NodeType)
```

[Разбор связанной реализации](symbols-1271.md#sym-1270923)

<a id="sym-1271914"></a>

## UE::Dataflow::FNodeFactory::IsNodeExperimental

Source/Runtime/Dataflow/Core/Public/Dataflow/DataflowNodeFactory.h, строка 115 · prototype

```
bool UE::Dataflow::FNodeFactory::IsNodeExperimental(const FName NodeType)
```

[Разбор связанной реализации](symbols-1271.md#sym-1270924)

<a id="sym-1271915"></a>

## UE::Dataflow::FNodeFactory::RegisterNode

Source/Runtime/Dataflow/Core/Public/Dataflow/DataflowNodeFactory.h, строка 118 · prototype

```
void UE::Dataflow::FNodeFactory::RegisterNode(const FFactoryParameters & Parameters,FNewNodeFunction NewFunction)
```

[Разбор связанной реализации](symbols-1271.md#sym-1270918)

<a id="sym-1271916"></a>

## UE::Dataflow::FNodeFactory::GetVersionFromTypeName

Source/Runtime/Dataflow/Core/Public/Dataflow/DataflowNodeFactory.h, строка 120 · prototype

```
FName UE::Dataflow::FNodeFactory::GetVersionFromTypeName(const FName & TypeName)
```

[Разбор связанной реализации](symbols-1271.md#sym-1270921)

<a id="sym-1271917"></a>

## UE::Dataflow::FNodeFactory::GetNumVersionFromVersion

Source/Runtime/Dataflow/Core/Public/Dataflow/DataflowNodeFactory.h, строка 122 · prototype

```
int32 UE::Dataflow::FNodeFactory::GetNumVersionFromVersion(const FName & Version)
```

[Разбор связанной реализации](symbols-1271.md#sym-1270922)

<a id="sym-1271918"></a>

## UE::Dataflow::FNodeFactory::IsNodeDeprecated

Source/Runtime/Dataflow/Core/Public/Dataflow/DataflowNodeFactory.h, строка 124 · prototype

```
bool UE::Dataflow::FNodeFactory::IsNodeDeprecated(const UStruct * Struct)
```

[Разбор связанной реализации](symbols-1271.md#sym-1270925)

<a id="sym-1271919"></a>

## UE::Dataflow::FNodeFactory::IsNodeExperimental

Source/Runtime/Dataflow/Core/Public/Dataflow/DataflowNodeFactory.h, строка 126 · prototype

```
bool UE::Dataflow::FNodeFactory::IsNodeExperimental(const UStruct * Struct)
```

[Разбор связанной реализации](symbols-1271.md#sym-1270926)

<a id="sym-1271920"></a>

## UE::Dataflow::FNodeFactory::GetTypeNameNoVersion

Source/Runtime/Dataflow/Core/Public/Dataflow/DataflowNodeFactory.h, строка 128 · prototype

```
FName UE::Dataflow::FNodeFactory::GetTypeNameNoVersion(const FName & TypeName)
```

[Разбор связанной реализации](symbols-1271.md#sym-1270928)

<a id="sym-1271921"></a>

## UE::Dataflow::FNodeFactory::GetDisplayNameNoVersion

Source/Runtime/Dataflow/Core/Public/Dataflow/DataflowNodeFactory.h, строка 130 · prototype

```
FName UE::Dataflow::FNodeFactory::GetDisplayNameNoVersion(const FName & DisplayName)
```

[Разбор связанной реализации](symbols-1271.md#sym-1270929)

<a id="sym-1271922"></a>

## UE::Dataflow::FNodeFactory::GetToolTipFromStruct

Source/Runtime/Dataflow/Core/Public/Dataflow/DataflowNodeFactory.h, строка 132 · prototype

```
FString UE::Dataflow::FNodeFactory::GetToolTipFromStruct(UScriptStruct * InStruct,const FName & InTypeName,const FName & InDisplayName)
```

[Разбор связанной реализации](symbols-1271.md#sym-1270930)

<a id="sym-1271923"></a>

## UE::Dataflow::FNodeFactory::NewNode

Source/Runtime/Dataflow/Core/Public/Dataflow/DataflowNodeFactory.h, строка 134 · function

```
TSharedPtr<T> UE::Dataflow::FNodeFactory::NewNode(FGraph & Graph,const FNewNodeParameters & Param)
```

AST · строки 134–137

```
136 Возвращает Graph.AddNode(MakeShared<T>(Param.Name, Param.Guid))
```

<a id="sym-1271924"></a>

## UE::Dataflow::FNodeFactory::RegisterDefaultNodes

Source/Runtime/Dataflow/Core/Public/Dataflow/DataflowNodeFactory.h, строка 139 · prototype

```
void UE::Dataflow::FNodeFactory::RegisterDefaultNodes()
```

[Разбор связанной реализации](symbols-1271.md#sym-1270916)

<a id="sym-1271925"></a>

## UE::Dataflow::FRenderingParameter::FRenderingParameter

Source/Runtime/Dataflow/Core/Public/Dataflow/DataflowNodeParameters.h, строка 28 · function

```
UE::Dataflow::FRenderingParameter::FRenderingParameter()
```

AST · строки 28–28

```
28 Пустое тело функции.
```

<a id="sym-1271926"></a>

## UE::Dataflow::FRenderingParameter::FRenderingParameter

Source/Runtime/Dataflow/Core/Public/Dataflow/DataflowNodeParameters.h, строка 29 · function

```
UE::Dataflow::FRenderingParameter::FRenderingParameter(FString InRenderName,FName InTypeName,const TArray<FName> & InOutputs,const FName & InViewMode=FName ("3DView"))
```

AST · строки 29–30

```
30 Инициализирует — : Name(InRenderName), Type(InTypeName), Outputs(InOutputs), ViewMode(InViewMode)
30 Пустое тело функции.
```

<a id="sym-1271927"></a>

## UE::Dataflow::FRenderingParameter::FRenderingParameter

Source/Runtime/Dataflow/Core/Public/Dataflow/DataflowNodeParameters.h, строка 31 · function

```
UE::Dataflow::FRenderingParameter::FRenderingParameter(FString InRenderName,FName InTypeName,TArray<FName> && InOutputs,const FName & InViewMode=FName ("3DView"))
```

AST · строки 31–32

```
32 Инициализирует — : Name(InRenderName), Type(InTypeName), Outputs(InOutputs), ViewMode(InViewMode)
32 Пустое тело функции.
```

<a id="sym-1271928"></a>

## UE::Dataflow::FRenderingParameter::operator ==

Source/Runtime/Dataflow/Core/Public/Dataflow/DataflowNodeParameters.h, строка 34 · prototype

```
bool UE::Dataflow::FRenderingParameter::operator ==(const FRenderingParameter & Other) const
```

Явное объявление · строки 34–34

```
Оператор задан по умолчанию. Компилятор формирует соответствующую специальную операцию для полей и базовых классов по правилам C++.
```

<a id="sym-1271929"></a>

## UE::Dataflow::FContextPerfData::Reset

Source/Runtime/Dataflow/Core/Public/Dataflow/DataflowNodeParameters.h, строка 49 · prototype

```
void UE::Dataflow::FContextPerfData::Reset()
```

[Разбор связанной реализации](symbols-1271.md#sym-1270932)

<a id="sym-1271930"></a>

## UE::Dataflow::FContextPerfData::Accumulate

Source/Runtime/Dataflow/Core/Public/Dataflow/DataflowNodeParameters.h, строка 50 · prototype

```
void UE::Dataflow::FContextPerfData::Accumulate(const FDataflowConnection * Connection,uint64 TotalTime,uint64 ExternalTime)
```

[Разбор связанной реализации](symbols-1271.md#sym-1270933)

<a id="sym-1271931"></a>

## UE::Dataflow::FContextPerfData::Append

Source/Runtime/Dataflow/Core/Public/Dataflow/DataflowNodeParameters.h, строка 51 · prototype

```
void UE::Dataflow::FContextPerfData::Append(const FContextPerfData & InPerfData)
```

[Разбор связанной реализации](symbols-1271.md#sym-1270934)

<a id="sym-1271932"></a>

## UE::Dataflow::FContextCallstack::Push

Source/Runtime/Dataflow/Core/Public/Dataflow/DataflowNodeParameters.h, строка 72 · prototype

```
void UE::Dataflow::FContextCallstack::Push(const FDataflowConnection * Connection)
```

[Разбор связанной реализации](symbols-1271.md#sym-1270935)

<a id="sym-1271933"></a>

## UE::Dataflow::FContextCallstack::Pop

Source/Runtime/Dataflow/Core/Public/Dataflow/DataflowNodeParameters.h, строка 73 · prototype

```
void UE::Dataflow::FContextCallstack::Pop(const FDataflowConnection * Connection,uint64 & OutTotalTime,uint64 & OutExternalTime)
```

[Разбор связанной реализации](symbols-1271.md#sym-1270936)

<a id="sym-1271934"></a>

## UE::Dataflow::FContextCallstack::Top

Source/Runtime/Dataflow/Core/Public/Dataflow/DataflowNodeParameters.h, строка 74 · prototype

```
const FDataflowConnection * UE::Dataflow::FContextCallstack::Top() const
```

[Разбор связанной реализации](symbols-1271.md#sym-1270937)

<a id="sym-1271935"></a>

## UE::Dataflow::FContextCallstack::Num

Source/Runtime/Dataflow/Core/Public/Dataflow/DataflowNodeParameters.h, строка 76 · prototype

```
int32 UE::Dataflow::FContextCallstack::Num() const
```

[Разбор связанной реализации](symbols-1271.md#sym-1270938)

<a id="sym-1271936"></a>

## UE::Dataflow::FContextCallstack::operator []

Source/Runtime/Dataflow/Core/Public/Dataflow/DataflowNodeParameters.h, строка 77 · prototype

```
const FDataflowConnection * UE::Dataflow::FContextCallstack::operator [](int32 Index)
```

[Разбор связанной реализации](symbols-1271.md#sym-1270939)

<a id="sym-1271937"></a>

## UE::Dataflow::FContextCallstack::Contains

Source/Runtime/Dataflow/Core/Public/Dataflow/DataflowNodeParameters.h, строка 78 · prototype

```
bool UE::Dataflow::FContextCallstack::Contains(const FDataflowConnection * Connection) const
```

[Разбор связанной реализации](symbols-1271.md#sym-1270940)

<a id="sym-1271938"></a>

## UE::Dataflow::FContextCallstack::FEntry::operator ==

Source/Runtime/Dataflow/Core/Public/Dataflow/DataflowNodeParameters.h, строка 86 · function

```
bool UE::Dataflow::FContextCallstack::FEntry::operator ==(const FDataflowConnection * OtherConnection) const
```

AST · строки 86–89

```
88 Возвращает (OtherConnection == Connection)
```

<a id="sym-1271939"></a>

## UE::Dataflow::FScopedOptionalLock::FScopedOptionalLock

Source/Runtime/Dataflow/Core/Public/Dataflow/DataflowNodeParameters.h, строка 98 · function

```
UE_NODISCARD_CTOR UE::Dataflow::FScopedOptionalLock::FScopedOptionalLock(FCriticalSection * InCriticalSection)
```

Границы Ctags · строки 98–105

```
101 Если (CriticalSection)
103   Вызывает CriticalSection->Lock()
```

<a id="sym-1271940"></a>

## UE::Dataflow::FScopedOptionalLock::~FScopedOptionalLock

Source/Runtime/Dataflow/Core/Public/Dataflow/DataflowNodeParameters.h, строка 107 · function

```
UE::Dataflow::FScopedOptionalLock::~FScopedOptionalLock()
```

Передаёт управление Unlock без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 107–110

```
109 Вызывает Unlock()
```

<a id="sym-1271941"></a>

## UE::Dataflow::FScopedOptionalLock::Unlock

Source/Runtime/Dataflow/Core/Public/Dataflow/DataflowNodeParameters.h, строка 112 · function

```
void UE::Dataflow::FScopedOptionalLock::Unlock()
```

AST · строки 112–119

```
114 Если (CriticalSection)
116   Вызывает CriticalSection->Unlock()
117   Записывает в CriticalSection значение nullptr
```

<a id="sym-1271942"></a>

## UE::Dataflow::FScopedOptionalLock::FScopedOptionalLock

Source/Runtime/Dataflow/Core/Public/Dataflow/DataflowNodeParameters.h, строка 122 · prototype

```
UE::Dataflow::FScopedOptionalLock::FScopedOptionalLock()
```

Явное объявление · строки 122–122

```
Функция явно удалена (= delete). Использование выбранной перегрузки недопустимо.
```

<a id="sym-1271943"></a>

## UE::Dataflow::FScopedOptionalLock::FScopedOptionalLock

Source/Runtime/Dataflow/Core/Public/Dataflow/DataflowNodeParameters.h, строка 123 · prototype

```
UE::Dataflow::FScopedOptionalLock::FScopedOptionalLock(const FScopedOptionalLock & InScopeLock)
```

Явное объявление · строки 123–123

```
Функция явно удалена (= delete). Использование выбранной перегрузки недопустимо.
```

<a id="sym-1271944"></a>

## UE::Dataflow::FScopedOptionalLock::operator =

Source/Runtime/Dataflow/Core/Public/Dataflow/DataflowNodeParameters.h, строка 124 · prototype

```
FScopedOptionalLock & UE::Dataflow::FScopedOptionalLock::operator =(const FScopedOptionalLock & InScopeLock)
```

Явное объявление · строки 124–124

```
Оператор явно удалён. Выражение, для которого разрешение перегрузки выбирает этот оператор, недопустимо.
```

<a id="sym-1271945"></a>

## UE::Dataflow::FContext::FContext

Source/Runtime/Dataflow/Core/Public/Dataflow/DataflowNodeParameters.h, строка 138 · prototype

```
UE::Dataflow::FContext::FContext(FContext &&)
```

Явное объявление · строки 138–138

```
Функция явно удалена (= delete). Использование выбранной перегрузки недопустимо.
```

<a id="sym-1271946"></a>

## UE::Dataflow::FContext::operator =

Source/Runtime/Dataflow/Core/Public/Dataflow/DataflowNodeParameters.h, строка 139 · prototype

```
FContext & UE::Dataflow::FContext::operator =(FContext &&)
```

Явное объявление · строки 139–139

```
Оператор явно удалён. Выражение, для которого разрешение перегрузки выбирает этот оператор, недопустимо.
```

<a id="sym-1271947"></a>

## UE::Dataflow::FContext::FContext

Source/Runtime/Dataflow/Core/Public/Dataflow/DataflowNodeParameters.h, строка 141 · prototype

```
UE::Dataflow::FContext::FContext(const FContext &)
```

Явное объявление · строки 141–141

```
Функция явно удалена (= delete). Использование выбранной перегрузки недопустимо.
```

<a id="sym-1271948"></a>

## UE::Dataflow::FContext::operator =

Source/Runtime/Dataflow/Core/Public/Dataflow/DataflowNodeParameters.h, строка 142 · prototype

```
FContext & UE::Dataflow::FContext::operator =(const FContext &)
```

Явное объявление · строки 142–142

```
Оператор явно удалён. Выражение, для которого разрешение перегрузки выбирает этот оператор, недопустимо.
```

<a id="sym-1271949"></a>

## UE::Dataflow::FContext::FContext

Source/Runtime/Dataflow/Core/Public/Dataflow/DataflowNodeParameters.h, строка 150 · prototype

```
UE::Dataflow::FContext::FContext()
```

[Разбор связанной реализации](symbols-1271.md#sym-1270984)

<a id="sym-1271950"></a>

## UE::Dataflow::FContext::~FContext

Source/Runtime/Dataflow/Core/Public/Dataflow/DataflowNodeParameters.h, строка 153 · prototype

```
PRAGMA_DISABLE_DEPRECATION_WARNINGS UE::Dataflow::FContext::~FContext()
```

Явное объявление · строки 153–153

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-1271951"></a>

## UE::Dataflow::FContext::StaticType

Source/Runtime/Dataflow/Core/Public/Dataflow/DataflowNodeParameters.h, строка 156 · function

```
PRAGMA_ENABLE_DEPRECATION_WARNINGS FName UE::Dataflow::FContext::StaticType()
```

Возвращает результат FName с аргументами "FContext". Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 156–156

```
156 Возвращает FName("FContext")
```

<a id="sym-1271952"></a>

## UE::Dataflow::FContext::IsA

Source/Runtime/Dataflow/Core/Public/Dataflow/DataflowNodeParameters.h, строка 158 · function

```
bool UE::Dataflow::FContext::IsA(FName InType) const
```

AST · строки 158–158

```
158 Возвращает InType==StaticType()
```

<a id="sym-1271953"></a>

## UE::Dataflow::FContext::GetType

Source/Runtime/Dataflow/Core/Public/Dataflow/DataflowNodeParameters.h, строка 160 · function

```
FName UE::Dataflow::FContext::GetType() const
```

Возвращает результат FContext::StaticType без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 160–160

```
160 Возвращает FContext::StaticType()
```

<a id="sym-1271954"></a>

## UE::Dataflow::FContext::AsType

Source/Runtime/Dataflow/Core/Public/Dataflow/DataflowNodeParameters.h, строка 163 · function

```
const T * UE::Dataflow::FContext::AsType() const
```

AST · строки 163–170

```
165 Если (IsA(T::StaticType()))
167   Возвращает static_cast<const T*>(this)
169 Возвращает nullptr
```

<a id="sym-1271955"></a>

## UE::Dataflow::FContext::AsType

Source/Runtime/Dataflow/Core/Public/Dataflow/DataflowNodeParameters.h, строка 173 · function

```
T * UE::Dataflow::FContext::AsType()
```

AST · строки 173–180

```
175 Если (IsA(T::StaticType()))
177   Возвращает static_cast<T*>(this)
179 Возвращает nullptr
```

<a id="sym-1271956"></a>

## UE::Dataflow::FContext::IsThreaded

Source/Runtime/Dataflow/Core/Public/Dataflow/DataflowNodeParameters.h, строка 182 · function

```
bool UE::Dataflow::FContext::IsThreaded() const
```

Возвращает результат DataLock.IsValid без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 182–182

```
182 Возвращает DataLock.IsValid()
```

<a id="sym-1271957"></a>

## UE::Dataflow::FContext::SetThreaded

Source/Runtime/Dataflow/Core/Public/Dataflow/DataflowNodeParameters.h, строка 183 · prototype

```
void UE::Dataflow::FContext::SetThreaded(bool bValue)
```

[Разбор связанной реализации](symbols-1271.md#sym-1270952)

<a id="sym-1271958"></a>

## UE::Dataflow::FContext::IsAsyncEvaluating

Source/Runtime/Dataflow/Core/Public/Dataflow/DataflowNodeParameters.h, строка 185 · prototype

```
bool UE::Dataflow::FContext::IsAsyncEvaluating() const
```

[Разбор связанной реализации](symbols-1271.md#sym-1270953)

<a id="sym-1271959"></a>

## UE::Dataflow::FContext::CancelAsyncEvaluation

Source/Runtime/Dataflow/Core/Public/Dataflow/DataflowNodeParameters.h, строка 186 · prototype

```
void UE::Dataflow::FContext::CancelAsyncEvaluation()
```

[Разбор связанной реализации](symbols-1271.md#sym-1270954)

<a id="sym-1271960"></a>

## UE::Dataflow::FContext::GetAsyncEvaluationStats

Source/Runtime/Dataflow/Core/Public/Dataflow/DataflowNodeParameters.h, строка 187 · prototype

```
void UE::Dataflow::FContext::GetAsyncEvaluationStats(int32 & OutNumPendingTasks,int32 & OutNumRunningTasks,int32 & OutNumCompletedTasks) const
```

[Разбор связанной реализации](symbols-1271.md#sym-1270955)

<a id="sym-1271961"></a>

## UE::Dataflow::FContext::SetDataImpl

Source/Runtime/Dataflow/Core/Public/Dataflow/DataflowNodeParameters.h, строка 189 · prototype

```
void UE::Dataflow::FContext::SetDataImpl(FContextCacheKey Key,TUniquePtr<FContextCacheElementBase> && DataStoreEntry)
```

[Разбор связанной реализации](symbols-1271.md#sym-1270957)

<a id="sym-1271962"></a>

## UE::Dataflow::FContext::GetDataImpl

Source/Runtime/Dataflow/Core/Public/Dataflow/DataflowNodeParameters.h, строка 190 · prototype

```
const TUniquePtr<FContextCacheElementBase> * UE::Dataflow::FContext::GetDataImpl(FContextCacheKey Key) const
```

[Разбор связанной реализации](symbols-1271.md#sym-1270958)

<a id="sym-1271963"></a>

## UE::Dataflow::FContext::HasDataImpl

Source/Runtime/Dataflow/Core/Public/Dataflow/DataflowNodeParameters.h, строка 191 · prototype

```
bool UE::Dataflow::FContext::HasDataImpl(FContextCacheKey Key,FTimestamp InTimestamp=FTimestamp::Invalid) const
```

[Разбор связанной реализации](symbols-1271.md#sym-1270959)

<a id="sym-1271964"></a>

## UE::Dataflow::FContext::IsEmptyImpl

Source/Runtime/Dataflow/Core/Public/Dataflow/DataflowNodeParameters.h, строка 192 · prototype

```
bool UE::Dataflow::FContext::IsEmptyImpl() const
```

[Разбор связанной реализации](symbols-1271.md#sym-1270960)

<a id="sym-1271965"></a>

## UE::Dataflow::FContext::GetKeys

Source/Runtime/Dataflow/Core/Public/Dataflow/DataflowNodeParameters.h, строка 193 · prototype

```
int32 UE::Dataflow::FContext::GetKeys(TSet<FContextCacheKey> & InKeys) const
```

[Разбор связанной реализации](symbols-1271.md#sym-1270956)

<a id="sym-1271966"></a>

## UE::Dataflow::FContext::Evaluate

Source/Runtime/Dataflow/Core/Public/Dataflow/DataflowNodeParameters.h, строка 195 · prototype

```
void UE::Dataflow::FContext::Evaluate(const FDataflowNode * Node,const FDataflowOutput * Output,FOnPostEvaluationFunction PostEvaluationFunction)
```

[Разбор связанной реализации](symbols-1271.md#sym-1270989)

<a id="sym-1271967"></a>

## UE::Dataflow::FContext::Evaluate

Source/Runtime/Dataflow/Core/Public/Dataflow/DataflowNodeParameters.h, строка 197 · prototype

```
void UE::Dataflow::FContext::Evaluate(const FDataflowNode * Node,const FDataflowOutput * Output)
```

[Разбор связанной реализации](symbols-1271.md#sym-1270990)

<a id="sym-1271968"></a>

## UE::Dataflow::FContext::Evaluate

Source/Runtime/Dataflow/Core/Public/Dataflow/DataflowNodeParameters.h, строка 198 · prototype

```
bool UE::Dataflow::FContext::Evaluate(const FDataflowOutput & Connection)
```

[Разбор связанной реализации](symbols-1271.md#sym-1270991)

<a id="sym-1271969"></a>

## UE::Dataflow::FContext::ClearAllData

Source/Runtime/Dataflow/Core/Public/Dataflow/DataflowNodeParameters.h, строка 200 · prototype

```
void UE::Dataflow::FContext::ClearAllData()
```

[Разбор связанной реализации](symbols-1271.md#sym-1270961)

<a id="sym-1271970"></a>

## UE::Dataflow::FContext::SetData

Source/Runtime/Dataflow/Core/Public/Dataflow/DataflowNodeParameters.h, строка 203 · function

```
void UE::Dataflow::FContext::SetData(FContextCacheKey InKey,const FProperty * InProperty,T && InValue,const FGuid & InNodeGuid,uint32 InNodeHash,const FTimestamp & InTimestamp)
```

AST · строки 203–259

```
205 Объявляет — TUniquePtr<FContextCacheElementBase> DataStoreEntry;
207 Если (std::is_same_v<T, FContextValue>)
209   Если (const FContextCacheElementBase* CacheEntryToClone = InValue.GetCacheEntryPrivate())
211     Записывает в DataStoreEntry значение CacheEntryToClone->Clone(*this)
212     Если (DataStoreEntry)
214       Вызывает DataStoreEntry->UpdatePropertyAndNodeData(InProperty, InNodeGuid, InNodeHash, InTimestamp)
218 Иначе
220   Объявляет — bool bMadeEntry = false;
221   Если (TIsTArray<typename TDecay<T>::Type>::Value)
223     Операция — typedef typename TDecay<T>::Type ArrayType;
224     Если (TIsUObjectPtrElement<typename ArrayType::ElementType>::Value)
226       Записывает в bMadeEntry значение true
227       Записывает в DataStoreEntry значение MakeUnique<TContextCacheElementUObjectArray<typename ArrayType::ElementType>>(InNodeGuid, InProperty, Forward<T>(InValue), InNodeHash, InTimestamp)
229     Иначе
229       Если (TIsReflectedStruct<ArrayType>::Value)
231         Записывает в DataStoreEntry значение MakeUnique<FContextCacheElementUStructArray>(InNodeGuid, InProperty, Forward<T>(InValue), InNodeHash, InTimestamp)
234   Если (!bMadeEntry)
236     Если (TIsUObjectPtrElement<T>::Value)
238       Записывает в DataStoreEntry значение MakeUnique<TContextCacheElementUObject<T>>(InNodeGuid, InProperty, Forward<T>(InValue), InNodeHash, InTimestamp)
240     Иначе
240       Если (TIsReflectedStruct<T>::Value)
242         Записывает в DataStoreEntry значение MakeUnique<FContextCacheElementUStruct>(InNodeGuid, InProperty, Forward<T>(InValue), InNodeHash, InTimestamp)
244       Иначе
246         Записывает в DataStoreEntry значение MakeUnique<TContextCacheElement<T>>(InNodeGuid, InProperty, Forward<T>(InValue), InNodeHash, InTimestamp)
251 Если (DataStoreEntry)
253   Вызывает SetDataImpl(InKey, MoveTemp(DataStoreEntry))
255 Иначе
257   Вызывает SetNullData(InKey, InProperty, InNodeGuid, InNodeHash, InTimestamp)
```

<a id="sym-1271971"></a>

## UE::Dataflow::FContext::SetDataFromStructView

Source/Runtime/Dataflow/Core/Public/Dataflow/DataflowNodeParameters.h, строка 261 · prototype

```
void UE::Dataflow::FContext::SetDataFromStructView(FContextCacheKey InKey,const FProperty * InProperty,const FConstStructView & StructView,const FGuid & InNodeGuid,uint32 InNodeHash,const FTimestamp & InTimestamp)
```

[Разбор связанной реализации](symbols-1271.md#sym-1270942)

<a id="sym-1271972"></a>

## UE::Dataflow::FContext::SetDataFromStructArrayView

Source/Runtime/Dataflow/Core/Public/Dataflow/DataflowNodeParameters.h, строка 263 · prototype

```
void UE::Dataflow::FContext::SetDataFromStructArrayView(FContextCacheKey InKey,const FProperty * InProperty,const FConstStructArrayView & StructArrayView,const FGuid & InNodeGuid,uint32 InNodeHash,const FTimestamp & InTimestamp)
```

[Разбор связанной реализации](symbols-1271.md#sym-1270943)

<a id="sym-1271973"></a>

## UE::Dataflow::FContext::SetDataReference

Source/Runtime/Dataflow/Core/Public/Dataflow/DataflowNodeParameters.h, строка 265 · prototype

```
void UE::Dataflow::FContext::SetDataReference(FContextCacheKey Key,const FProperty * Property,FContextCacheKey ReferenceKey,const FTimestamp & InTimestamp)
```

[Разбор связанной реализации](symbols-1271.md#sym-1270944)

<a id="sym-1271974"></a>

## UE::Dataflow::FContext::SetNullData

Source/Runtime/Dataflow/Core/Public/Dataflow/DataflowNodeParameters.h, строка 270 · prototype

```
void UE::Dataflow::FContext::SetNullData(FContextCacheKey InKey,const FProperty * InProperty,const FGuid & InNodeGuid,uint32 InNodeHash,const FTimestamp & InTimestamp)
```

[Разбор связанной реализации](symbols-1271.md#sym-1270945)

Комментарий исходника

```
this is useful when there's a need to have to have cache entry but  the type is not known and there no connected output
( like reroute nodes with unconnected input for example )
in that case posting an invalid reference, will allow the evaluatino to go through and the node reading it will get a default value instead
```

<a id="sym-1271975"></a>

## UE::Dataflow::FContext::CopyDataToAnotherContext

Source/Runtime/Dataflow/Core/Public/Dataflow/DataflowNodeParameters.h, строка 272 · prototype

```
bool UE::Dataflow::FContext::CopyDataToAnotherContext(const FContextCacheKey InSourceKey,FContext & TargetContext,const FContextCacheKey InTargetKey,const FProperty * InProperty,const FGuid & InNodeGuid,uint32 InNodeHash,const FTimestamp & InTimestamp) const
```

[Разбор связанной реализации](symbols-1271.md#sym-1270987)

<a id="sym-1271976"></a>

## UE::Dataflow::FContext::GetData

Source/Runtime/Dataflow/Core/Public/Dataflow/DataflowNodeParameters.h, строка 275 · function

```
const T & UE::Dataflow::FContext::GetData(FContextCacheKey Key,const FProperty * InProperty,const T & Default=T ()) const
```

Границы Ctags · строки 275–282

```
277 Если (const TUniquePtr<FContextCacheElementBase>* Cache = GetDataImpl(Key))
279   Возвращает (*Cache)->GetTypedData<T>(*this, InProperty, Default)
281 Возвращает Default
```

<a id="sym-1271977"></a>

## UE::Dataflow::FContext::GetUntypedData

Source/Runtime/Dataflow/Core/Public/Dataflow/DataflowNodeParameters.h, строка 284 · prototype

```
const void * UE::Dataflow::FContext::GetUntypedData(FContextCacheKey Key,const FProperty * InProperty) const
```

[Разбор связанной реализации](symbols-1271.md#sym-1270946)

<a id="sym-1271978"></a>

## UE::Dataflow::FContext::HasData

Source/Runtime/Dataflow/Core/Public/Dataflow/DataflowNodeParameters.h, строка 285 · prototype

```
bool UE::Dataflow::FContext::HasData(FContextCacheKey Key,FTimestamp InTimestamp=FTimestamp::Invalid) const
```

[Разбор связанной реализации](symbols-1271.md#sym-1270947)

<a id="sym-1271979"></a>

## UE::Dataflow::FContext::IsEmpty

Source/Runtime/Dataflow/Core/Public/Dataflow/DataflowNodeParameters.h, строка 286 · prototype

```
bool UE::Dataflow::FContext::IsEmpty() const
```

[Разбор связанной реализации](symbols-1271.md#sym-1270948)

<a id="sym-1271980"></a>

## UE::Dataflow::FContext::Serialize

Source/Runtime/Dataflow/Core/Public/Dataflow/DataflowNodeParameters.h, строка 287 · prototype

```
void UE::Dataflow::FContext::Serialize(FArchive & Ar)
```

[Разбор связанной реализации](symbols-1271.md#sym-1270949)

<a id="sym-1271981"></a>

## UE::Dataflow::FContext::FindCacheElement

Source/Runtime/Dataflow/Core/Public/Dataflow/DataflowNodeParameters.h, строка 290 · prototype

```
const TUniquePtr<FContextCacheElementBase> * UE::Dataflow::FContext::FindCacheElement(FContextCacheKey InKey) const
```

[Разбор связанной реализации](symbols-1271.md#sym-1270950)

Комментарий исходника

```
Begin - IContextCacheStore
```

<a id="sym-1271982"></a>

## UE::Dataflow::FContext::HasCacheElement

Source/Runtime/Dataflow/Core/Public/Dataflow/DataflowNodeParameters.h, строка 291 · prototype

```
bool UE::Dataflow::FContext::HasCacheElement(FContextCacheKey InKey,FTimestamp InTimestamp=FTimestamp::Invalid) const
```

[Разбор связанной реализации](symbols-1271.md#sym-1270951)

<a id="sym-1271983"></a>

## UE::Dataflow::FContext::AddAsset

Source/Runtime/Dataflow/Core/Public/Dataflow/DataflowNodeParameters.h, строка 295 · prototype

```
UObject * UE::Dataflow::FContext::AddAsset(const FString & AssetPath,const UClass * AssetClass)
```

[Разбор связанной реализации](symbols-1271.md#sym-1270992)

Комментарий исходника

```
Begin - IContextAssetStoreInterface
```

<a id="sym-1271984"></a>

## UE::Dataflow::FContext::CommitAsset

Source/Runtime/Dataflow/Core/Public/Dataflow/DataflowNodeParameters.h, строка 296 · prototype

```
UObject * UE::Dataflow::FContext::CommitAsset(const FString & AssetPath)
```

[Разбор связанной реализации](symbols-1271.md#sym-1270993)

<a id="sym-1271985"></a>

## UE::Dataflow::FContext::ClearAssets

Source/Runtime/Dataflow/Core/Public/Dataflow/DataflowNodeParameters.h, строка 297 · prototype

```
void UE::Dataflow::FContext::ClearAssets()
```

[Разбор связанной реализации](symbols-1271.md#sym-1270994)

<a id="sym-1271986"></a>

## UE::Dataflow::FContext::GetTimestamp

Source/Runtime/Dataflow/Core/Public/Dataflow/DataflowNodeParameters.h, строка 300 · prototype

```
FTimestamp UE::Dataflow::FContext::GetTimestamp(FContextCacheKey Key) const
```

[Разбор связанной реализации](symbols-1271.md#sym-1270962)

<a id="sym-1271987"></a>

## UE::Dataflow::FContext::PushToCallstack

Source/Runtime/Dataflow/Core/Public/Dataflow/DataflowNodeParameters.h, строка 302 · prototype

```
void UE::Dataflow::FContext::PushToCallstack(const FDataflowConnection * Connection)
```

[Разбор связанной реализации](symbols-1271.md#sym-1270970)

<a id="sym-1271988"></a>

## UE::Dataflow::FContext::PopFromCallstack

Source/Runtime/Dataflow/Core/Public/Dataflow/DataflowNodeParameters.h, строка 303 · prototype

```
void UE::Dataflow::FContext::PopFromCallstack(const FDataflowConnection * Connection)
```

[Разбор связанной реализации](symbols-1271.md#sym-1270971)

<a id="sym-1271989"></a>

## UE::Dataflow::FContext::IsInCallstack

Source/Runtime/Dataflow/Core/Public/Dataflow/DataflowNodeParameters.h, строка 304 · prototype

```
bool UE::Dataflow::FContext::IsInCallstack(const FDataflowConnection * Connection) const
```

[Разбор связанной реализации](symbols-1271.md#sym-1270972)

<a id="sym-1271990"></a>

## UE::Dataflow::FContext::GetPerfDataForNode

Source/Runtime/Dataflow/Core/Public/Dataflow/DataflowNodeParameters.h, строка 306 · prototype

```
FContextPerfData::FData UE::Dataflow::FContext::GetPerfDataForNode(const FDataflowNode & Node) const
```

[Разбор связанной реализации](symbols-1271.md#sym-1270964)

<a id="sym-1271991"></a>

## UE::Dataflow::FContext::ResetPerfDataForNode

Source/Runtime/Dataflow/Core/Public/Dataflow/DataflowNodeParameters.h, строка 307 · prototype

```
void UE::Dataflow::FContext::ResetPerfDataForNode(const FDataflowNode & Node)
```

[Разбор связанной реализации](symbols-1271.md#sym-1270965)

<a id="sym-1271992"></a>

## UE::Dataflow::FContext::AddExternalPerfData

Source/Runtime/Dataflow/Core/Public/Dataflow/DataflowNodeParameters.h, строка 308 · prototype

```
void UE::Dataflow::FContext::AddExternalPerfData(const FContextPerfData & InPerfData)
```

[Разбор связанной реализации](symbols-1271.md#sym-1270966)

<a id="sym-1271993"></a>

## UE::Dataflow::FContext::ClearAllPerfData

Source/Runtime/Dataflow/Core/Public/Dataflow/DataflowNodeParameters.h, строка 309 · prototype

```
void UE::Dataflow::FContext::ClearAllPerfData()
```

[Разбор связанной реализации](symbols-1271.md#sym-1270967)

<a id="sym-1271994"></a>

## UE::Dataflow::FContext::EnablePerfData

Source/Runtime/Dataflow/Core/Public/Dataflow/DataflowNodeParameters.h, строка 310 · prototype

```
void UE::Dataflow::FContext::EnablePerfData(bool bEnable)
```

[Разбор связанной реализации](symbols-1271.md#sym-1270968)

<a id="sym-1271995"></a>

## UE::Dataflow::FContext::IsPerfDataEnabled

Source/Runtime/Dataflow/Core/Public/Dataflow/DataflowNodeParameters.h, строка 311 · prototype

```
bool UE::Dataflow::FContext::IsPerfDataEnabled() const
```

[Разбор связанной реализации](symbols-1271.md#sym-1270969)

<a id="sym-1271996"></a>

## UE::Dataflow::FContext::IsCacheEntryAfterTimestamp

Source/Runtime/Dataflow/Core/Public/Dataflow/DataflowNodeParameters.h, строка 313 · prototype

```
bool UE::Dataflow::FContext::IsCacheEntryAfterTimestamp(FContextCacheKey InKey,const FTimestamp InTimestamp) const
```

[Разбор связанной реализации](symbols-1271.md#sym-1270973)

<a id="sym-1271997"></a>

## UE::Dataflow::FContext::Info

Source/Runtime/Dataflow/Core/Public/Dataflow/DataflowNodeParameters.h, строка 315 · prototype

```
void UE::Dataflow::FContext::Info(const FText & InInfo,const FDataflowNode * InNode=nullptr,const FDataflowOutput * InOutput=nullptr)
```

[Разбор связанной реализации](symbols-1271.md#sym-1270974)

<a id="sym-1271998"></a>

## UE::Dataflow::FContext::Info

Source/Runtime/Dataflow/Core/Public/Dataflow/DataflowNodeParameters.h, строка 316 · prototype

```
void UE::Dataflow::FContext::Info(const FString & InInfo,const FDataflowNode * InNode=nullptr,const FDataflowOutput * InOutput=nullptr)
```

[Разбор связанной реализации](symbols-1271.md#sym-1270975)

<a id="sym-1271999"></a>

## UE::Dataflow::FContext::Warning

Source/Runtime/Dataflow/Core/Public/Dataflow/DataflowNodeParameters.h, строка 318 · prototype

```
void UE::Dataflow::FContext::Warning(const FText & InWarning,const FDataflowNode * InNode=nullptr,const FDataflowOutput * InOutput=nullptr)
```

[Разбор связанной реализации](symbols-1271.md#sym-1270976)

<a id="sym-1272000"></a>

## UE::Dataflow::FContext::Warning

Source/Runtime/Dataflow/Core/Public/Dataflow/DataflowNodeParameters.h, строка 319 · prototype

```
void UE::Dataflow::FContext::Warning(const FString & InWarning,const FDataflowNode * InNode=nullptr,const FDataflowOutput * InOutput=nullptr)
```

[Разбор связанной реализации](symbols-1271.md#sym-1270977)

